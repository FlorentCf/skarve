// Optional browser integration test. Everything including the observations is local.
"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");
const { chromium } = require("playwright");

const file = process.argv[2] || path.join(__dirname, "..", "dashboard.html");
const content = fs.readFileSync(file, "utf8");

async function test(page) {
  const errors = [], external = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
  page.on("request", r => { if (/^https?:/.test(r.url())) external.push(r.url()); });
  await page.context().setOffline(true);
  await page.setContent(content);
  await page.addScriptTag({path: require.resolve("axe-core/axe.min.js")});
  const audit = async () => {
    const issues = await page.evaluate(async () =>
      (await axe.run(document)).violations.map(v => [v.id,v.nodes[0].target,v.nodes[0].failureSummary]));
    assert.deepEqual(issues, []);
  };
  const button = v => page.locator('nav [data-view="' + v + '"]');
  const select = (k,v) => page.selectOption('#filters [name="' + k + '"]', v);
  const search = v => page.fill("#find input", v);
  const csv = async selector => {
    const wait = page.waitForEvent("download");
    await page.click(selector);
    const download = await wait;
    assert.ok(/^skarve-[a-z]+-[a-f0-9]{7}\.csv$/.test(download.suggestedFilename()));
    const text = execFileSync("python", ["-c",
      "import csv,json,sys\nwith open(sys.argv[1], newline='') as f: print(json.dumps(list(csv.DictReader(f))))",
      await download.path()], {encoding:"utf8", maxBuffer:16*1024*1024});
    await download.delete();
    return JSON.parse(text);
  };
  const lengths = await page.evaluate(() => {
    const data = JSON.parse(document.getElementById("observations").textContent);
    return Object.fromEntries(["cells","pairs","costs","decisions"].map(k=>[k,data[k].rows.length]));
  });
  assert.equal(lengths.decisions, 306);
  const release = await page.evaluate(() => JSON.parse(document.getElementById("observations").textContent).release);
  const replacement=await page.evaluate(()=>JSON.parse(document.getElementById("observations").textContent).recheck);
  const primaryPage=replacement?"/RECHECK_PRIMARY.md#":"/PRIMARY.md#";
  if(replacement) {
    assert.match(await page.getAttribute("#notice a","href"),/RECHECK\.md$/);
    assert.match(await page.getAttribute("#sources","href"),/data\/recheck$/);
  }
  assert.equal(await page.isVisible("#accuracy"), release);
  if (release) {
    await page.click("#accuracy summary");
    assert.ok(await page.isVisible("#edge-test"));
    assert.match(await page.getAttribute("#edge-test","href"), /AUDIT\.md#a-larger-polygon/);
    assert.ok(await page.isVisible("#rank-test"));
    assert.match(await page.getAttribute("#rank-test","href"), /AUDIT\.md#a-balanced-diamond/);
    await audit();
    await page.click("#accuracy summary");
  }
  const replicas = await page.evaluate(() => {
    const data = JSON.parse(document.getElementById("observations").textContent);
    return Object.values(data.series).filter(s=>["temporal","full"].includes(s.study)).length;
  });
  assert.ok(replicas>0);
  await page.click(".strongest summary");
  assert.ok((await page.getAttribute(".strongest a","href")).includes(primaryPage+"the-strongest-eligible"));
  await page.click(".repeats summary");
  await audit();
  let total = 0;
  for (const target of ["skarve", "skarve-skv"]) {
    await page.click('[data-target="' + target + '"]');
    for (const cpus of [1,4]) {
      await page.click('[data-cpus="' + cpus + '"]');
      const decisions = await csv("#decision-export");
      assert.ok(decisions.every(d => d.cpus === String(cpus) && d.target === target));
      const tally = await page.evaluate(expected => {
        const counts = {};
        for (const b of document.querySelectorAll("#matrix td button")) {
          b.click();
          if (b.getAttribute("aria-pressed") !== "true") throw Error("Hidden selection");
          const pane = document.getElementById("explain");
          if (/\b(undefined|NaN|null)\b/.test(pane.textContent)) throw Error(pane.textContent);
          if (!!pane.querySelector("svg") === b.classList.contains("excluded")) throw Error(b.title);
          const matches = pane.querySelectorAll(".repeats[open] tbody tr");
          if (!pane.querySelector(".strongest[open]") || !pane.querySelector(".strongest p").textContent.includes("Simultaneous bounds"))
            throw Error("Missing external comparison "+b.title);
          if (expected===3 && !pane.querySelector(".consistency a[href]")) throw Error("Missing answer comparison");
          if (matches.length!==expected) throw Error("Missing replication for "+b.title);
          for (const tr of matches) {
            if (!tr.querySelector("a[href]") || !(tr.cells[1].textContent==="0" ?
              tr.cells.length===3 && tr.cells[2].colSpan===4 :
              tr.cells[1].textContent==="13" && tr.cells.length===6 && tr.cells[4].textContent.endsWith("×")
              && tr.cells[5].textContent.includes(" – "))) throw Error("Invalid repeat "+tr.textContent);
          }
          counts[b.className] = (counts[b.className] || 0) + 1;
        }
        return counts;
      }, replicas);
      assert.deepEqual(tally,decisions.reduce((m,p) => {
        m[p.verdict]=(m[p.verdict]||0)+1;
        return m;
      },{}));
      total += decisions.length;
    }
  }
  assert.equal(total,lengths.decisions);
  assert.equal(await page.isVisible("#version-study"),replacement);
  assert.equal(await page.isVisible("#version-jump"),replacement);
  if (replacement) {
    await page.click("#version-jump");
    await page.click("#version-study summary");
    const {versions,sha}=await page.evaluate(()=>{
      const data=JSON.parse(document.getElementById("observations").textContent);
      const {columns,rows}=data.controls.versions;
      return {sha:data.candidate,versions:rows.map(r=>Object.fromEntries(columns.map((k,i)=>[k,r[i]])))};
    });
    assert.equal(versions.length,12);
    assert.deepEqual(await page.locator("#version-host a").evaluateAll(links=>links.map(a=>a.href.split("/").pop())),
      [versions[0].original_sha,sha,String(versions[0].run)]);
    for (const cpus of [1,4]) {
      await page.selectOption("#version-cpu",String(cpus));
      const rows=versions.filter(v=>v.cpus===cpus);
      assert.equal(rows.length,6);
      const values=await csv("#version-export");
      assert.equal(values.length,6);
      for (const id of ["#version-table","#version-control"]) {
        assert.equal(await page.locator(id+" tbody tr").count(),6);
        assert.equal(await page.locator(id+" .missing").count(),rows.filter(r=>!r.n).length);
      }
      const dots=await page.locator("#version-table circle").evaluateAll(nodes=>
        nodes.map(n=>parseFloat(n.getAttribute("cx"))));
      assert.equal(dots.length,rows.filter(r=>r.n).length);
      let i=0;
      for (const [j,r] of rows.entries()) {
        const v=values[j];
        assert.equal(v.case,r.case);
        assert.equal(Number(v.cpus),cpus);
        assert.equal(v.replacement_sha,sha);
        assert.equal(v.original_sha,r.original_sha);
        assert.equal(Number(v.run),r.run);
        assert.deepEqual(JSON.parse(v.status),r.status);
        if (!r.n) {
          assert.equal(v.ratio||"","");
          continue;
        }
        const x=dots[i++];
        assert.ok(x>0 && x<100 && (Math.abs(x-50)<1e-10 || Math.sign(x-50)===Math.sign(r.ratio-1)));
        assert.equal(Number(v.identical),r.identical);
        assert.equal(Number(v.ratio),r.ratio);
        assert.equal(Number(v.paired_saving_ms),r.paired_saving_ms);
        assert.deepEqual(JSON.parse(v.pointwise),r.pointwise);
      }
    }
    await audit();
    for (const width of [344,768,1366]) {
      await page.setViewportSize({width,height:935});
      assert.ok(await page.evaluate(()=>{
        const section=document.getElementById("version-study");
        return section.scrollWidth===section.clientWidth &&
          (innerWidth>960 || Array.from(section.querySelectorAll(".scroll")).every(v=>v.scrollWidth===v.clientWidth)) &&
          !/\b(undefined|NaN|null|Infinity)\b/.test(section.textContent);
      }));
    }
    await page.click("#version-study summary");
  }
  await page.locator("#matrix td button").first().click();
  await page.getByText("See this group", {exact:true}).click();
  assert.equal(await page.locator("#results tr.row").count(), 10);
  assert.ok(await page.isVisible("#sort-label"));
  const unsorted=await csv("#download");
  assert.equal(unsorted.length,10);
  for (const metric of ["ms","p95_ms","cpu_ms","rss_mib"]) {
    await page.selectOption("#sort-cells",metric);
    const sorted=await csv("#download");
    const groups=new Map();
    for (const row of unsorted) {
      const key=[row.series,row.case,row.semantics,row.cpus,row.index].join("/");
      if (!groups.has(key)) groups.set(key,[]);
      groups.get(key).push(row);
    }
    const value=r=>r.eligible==="true" && r[metric]!=="" ? Number(r[metric]) : Infinity;
    const wanted=Array.from(groups.values()).flatMap(g=>g.sort((a,b)=>value(a)-value(b)));
    assert.deepEqual(sorted,wanted);
    assert.equal(await page.locator("#results .group").count(),groups.size);
    assert.ok(await page.isVisible("#order-note"));
    assert.match(await page.innerText("#results .group th >> nth=0"),/Direct|Preprocessed/);
  }
  await audit();
  await page.click("#reset");
  assert.equal(await page.inputValue("#sort-cells"),"");
  assert.ok(!(await page.isVisible("#order-note")));
  assert.ok(await page.locator("#prev").isDisabled());
  await page.click("#next");
  assert.match(await page.innerText("#count"), /^41–80/);
  await page.click("#prev");
  await audit();
  await select("execution",":disk");
  assert.ok((await csv("#download")).every(r=>r.cache==="cold"));
  await select("execution",":cold");
  const fresh=["cli","cli-geojson","cold","belgium-process","belgium-compute","http","http-tuned","live-s3"];
  const coldRows=await csv("#download");
  assert.ok(coldRows.length && coldRows.every(r=>fresh.includes(r.boundary)));
  await select("execution",":warm");
  const warmRows=await csv("#download");
  assert.ok(warmRows.length && warmRows.every(r=>!fresh.includes(r.boundary)));
  assert.equal(warmRows.length+coldRows.length,lengths.cells);
  await select("study","primary");
  await select("threads","1");
  const singleThread = await csv("#download");
  assert.equal(singleThread.length,90);
  assert.ok(singleThread.every(r=>r.configured_threads==="1" && r.thread_control && r.thread_note));
  await select("cpus","4");
  assert.ok(await page.locator("#empty").isVisible());
  await select("threads","4");
  const fourThreads = await csv("#download");
  assert.equal(fourThreads.length,90);
  assert.ok(fourThreads.every(r=>r.configured_threads==="4" && r.cpus==="4"));
  await select("threads","");
  await select("cpus","");
  await select("metrics","Sum, count, mean, min, max");
  const five = await csv("#download");
  assert.ok(five.length===40 && five.every(r=>r.profile==="standard5"));
  await select("metrics","Sum");
  await select("workload","three");
  await select("dataset","pop.tif");
  await select("semantics","Planar fractional");
  await select("cpus","4");
  await select("index","Preprocessed");
  await select("status","Passed");
  await search("SKARVE");
  const one = await csv("#download");
  assert.equal(one.length,1);
  assert.equal(one[0].engine,"skarve-skv");
  assert.equal(one[0].cpus,"4");
  assert.equal(one[0].case,"three");
  await search("not-a-real-configuration");
  assert.ok(await page.locator("#download").isDisabled());
  assert.ok(await page.locator("#empty").isVisible());
  await page.click("#empty-reset");
  assert.equal(await page.locator("#results tr.row").count(),40);
  await button("pairs").click();
  const expectedTriggers=await page.evaluate(()=>{
    const table=JSON.parse(document.getElementById("observations").textContent).decisions;
    return table.rows.filter(r=>r[table.columns.indexOf("triggered")]).length;
  });
  if (expectedTriggers) {
    await select("status","Rerun triggered");
    const triggered = await csv("#download");
    assert.equal(triggered.length,expectedTriggers);
    assert.ok(triggered.every(r=>r.stage==="primary" && r.triggered==="true"));
  } else {
    assert.equal(await page.locator('#filters [name="status"] option[value="Rerun triggered"]').count(),0);
  }
  await page.click("#reset");
  await audit();
  await button("costs").click();
  await select("study","primary");
  await select("workload","three");
  await select("cpus","4");
  await page.fill("#uses","21");
  const costs = await csv("#download");
  assert.ok(costs.length >= 2 && costs.every(c=> c.queries === "21"));
  for (const c of costs) {
    assert.ok(Math.abs(+c.indexed_total_ms - (+c.build_ms+21*c.indexed_ms)) < 1e-8);
    assert.ok(Math.abs(+c.saving_ms - (21*c.direct_ms-c.indexed_total_ms)) < 1e-8);
    assert.equal(+c.saving_ms>0, !!c.first && +c.first<=21);
    assert.ok(+c.priced_count>=3 && c.lowest_priced && c.lowest_non_skarve_alternative);
    assert.ok(+c.lowest_priced_total_ms<=Math.min(+c.direct_total_ms,+c.indexed_total_ms)+1e-8);
    assert.ok(+c.lowest_priced_total_ms<=+c.lowest_non_skarve_alternative_total_ms);
  }
  await page.locator("#results tr.row button").first().click();
  const graph=page.locator(".cost-plot");
  assert.match(await page.locator(".payback-note").innerText(),/fastest eligible direct reader/);
  assert.ok((await page.locator(".payback-note a").getAttribute("href")).includes(primaryPage+"how-uncertain-is-payback"));
  assert.match(await graph.innerText(),/21 queries per build/);
  assert.ok(await graph.locator(".price-line").count()>=2);
  await audit();
  await page.locator("#range").press("End");
  assert.equal(await page.inputValue("#uses"),"1000000000");
  assert.match(await graph.innerText(),/1,000,000,000 queries/);
  await page.locator("#range").press("Home");
  assert.equal(await page.inputValue("#uses"),"1");
  assert.match(await graph.innerText(),/1 query per build/);
  for (const width of [320,375,768,1280]) {
    await page.setViewportSize({width,height:840});
    assert.ok(await graph.evaluate(g=>g.scrollWidth<=g.clientWidth+1));
  }
  // Compare what the JavaScript cost calculator chooses at the four saved
  // counts with the independent Python envelopes in the offline export.
  await page.click("#reset");
  const checkpoints=await page.evaluate(()=>{
    const table=JSON.parse(document.getElementById("observations").textContent).all_in;
    return table.rows.map(r=>Object.fromEntries(table.columns.map((k,i)=>[k,r[i]])))
      .map(x=>[x.series,x.case,x.cpus,x.target,x.scenarios]);
  });
  const crosscheck=new Map(checkpoints.map(([series,k,n,t,items])=>[[series,k,n,t].join("/"),items]));
  for (const n of [1,10,100,1000]) {
    await page.fill("#uses",String(n));
    const exported=await csv("#download");
    const seen=new Set();
    for (const c of exported) {
      const key=[c.series,c.case,c.cpus,c.target].join("/");
      const check=crosscheck.get(key)?.find(x=>x.queries===n);
      if (!check) {
        assert.ok(!c.lowest_non_skarve_alternative);
        continue;
      }
      seen.add(key);
      assert.ok(c.lowest_non_skarve_alternative.split(" | ").includes(check.engine),key);
      assert.equal(+c.lowest_non_skarve_alternative_total_ms,check.total_ms);
      assert.equal(+c.indexed_total_ms,check.target_ms);
    }
    assert.equal(seen.size,crosscheck.size);
  }
  await page.click("#reset");
  await audit();
  for (const view of ["verdicts","cells","pairs","costs"]) {
    await button(view).click();
    assert.equal(await page.isVisible("#sort-label"),view==="cells");
    for (const width of [320,375,390,568,768,1280]) {
      await page.setViewportSize({width,height:840});
      const problem = await page.evaluate(() => {
        if (document.documentElement.scrollWidth > innerWidth) return "Page overflow";
        const nav = document.querySelector("nav");
        if (nav.scrollWidth > nav.clientWidth) return "Navigation overflow";
        const checks = document.querySelector(".repeats[open] .scroll");
        if (checks && checks.scrollWidth > checks.clientWidth) return "Replication overflow";
        for (const t of document.querySelectorAll("#results .row td")) {
          if (t.clientWidth && t.clientWidth < 61) return t.clientWidth+" px for "+t.textContent;
        }
        return null;
      });
      assert.equal(problem,null,view+" "+width+" "+problem);
    }
    if (view === "verdicts") continue;
    // Visit every detail, including unsupported configurations and failed workers.
    const count = await page.evaluate(() => {
      let seen=0;
      for (;;) {
        for (const b of document.querySelectorAll("#results .row button")) {
          b.click();
          const item=document.getElementById(b.getAttribute("aria-controls"));
          if (!item || /\b(?:undefined|NaN)\b/.test(item.querySelector("dl").textContent))
            throw Error("Invalid details "+b.textContent);
          b.click();
          seen++;
        }
        const next=document.getElementById("next");
        if (next.disabled) return seen;
        next.click();
      }
    });
    assert.equal(count,lengths[view]);
    await page.click("#reset");
  }
  const controls=await page.evaluate(()=>{
    const packed=JSON.parse(document.getElementById("observations").textContent).controls;
    return Object.fromEntries(Object.entries(packed).map(([k,t])=>[k,
      t.rows.map(row=>Object.fromEntries(t.columns.map((f,i)=>[f,row[i]])))]));
  });
  const sessions = await page.evaluate(() => JSON.parse(document.getElementById("observations").textContent).sessions);
  assert.equal(await button("sessions").isVisible(),Boolean(sessions.length));
  if (sessions.length) {
    await button("sessions").click();
    for (const group of sessions) {
      for (const [field,id] of [["file",group.series],["case",group.case],["cpu",String(group.cpus)]]) {
        if (await page.inputValue("#session-"+field)!==id) await page.selectOption("#session-"+field,id);
      }
      assert.equal(await page.locator("#session-table tbody tr").count(),group.horizon);
      for (const [target,peers] of Object.entries(group.plans)) {
        await page.selectOption("#session-target",target);
        const peer = peers["best-paid-per-round"]?"best-paid-per-round":Object.keys(peers)[0];
        await page.selectOption("#session-rival",peer);
        const info=peers[peer];
        // The precomputed trajectory and the visible shaded interval must
        // have one point for every measured prefix of this session.
        assert.deepEqual(await page.evaluate(() => {
          const count=sel=>document.querySelector("#session-chart "+sel).points.numberOfItems;
          return [count(".solid"),count(".band")];
        }),[group.horizon,2*group.horizon]);
        const records=await csv("#session-export");
        assert.equal(records.length,group.horizon);
        records.forEach((r,i)=>{
          assert.equal(r.case,group.case);
          assert.equal(r.target,target);
          assert.equal(r.rival,peer);
          assert.equal(+r.calls,i+1);
          assert.equal(+r.target_ms,group.totals[target][i]);
          assert.equal(+r.rival_ms,group.totals[info.total][i]);
          assert.equal(+r.ratio,info.ratio[i]);
          assert.deepEqual(JSON.parse(r.pointwise),[info.lo[i],info.hi[i]]);
        });
      }
    }
    await page.locator("#session-calls").press("Home");
    assert.equal(await page.textContent("#session-point"),"After 1 call");
    await page.locator("#session-calls").press("ArrowRight");
    assert.equal(await page.textContent("#session-point"),"After 2 calls");
    await page.click("#session-times");
    assert.equal(await page.locator("#session-chart polyline").count(),2);
    assert.ok((await page.getAttribute("#session-methods","href")).endsWith(replacement?
      "/RECHECK_SESSIONS.md":"/SESSIONS.md"));
    if (controls.reopens) {
      await page.click("#open-jump");
      for (const delay of ["20","0"]) for (const policy of ["http","http-tuned"]) {
        await page.selectOption("#open-delay",delay);
        await page.selectOption("#open-policy",policy);
        for(const clock of ["open_1_ms","open_2_ms","open_3_ms","queries_ms","process_ms"]) {
          await page.selectOption("#open-clock",clock);
          const records=await csv("#open-export");
          const matches=r=>r.delay===Number(delay) && r.boundary===policy;
          const expected=controls.reopens.filter(matches).sort((a,b)=>(a[clock]??Infinity)-(b[clock]??Infinity));
          assert.equal(records.length,10);
          assert.equal(await page.locator("#open-table tbody tr").count(),10);
          assert.equal(await page.locator("#open-table thead th").count(),clock.startsWith("open_")?7:6);
          for(const [i,r] of records.entries()) {
            assert.equal(r.engine,expected[i].engine);
            assert.equal(r.clock,clock);
            assert.equal(r[clock],expected[i].eligible?String(expected[i][clock]):"");
            const pair=controls.reopen_pairs.find(p=>matches(p)&&p.clock===clock&&p.target==="skarve"&&p.other===r.engine);
            assert.equal(r.reader_over_direct,pair?.ratio==null?"":String(pair.ratio));
            assert.equal(r.pointwise,pair?.pointwise==null?"":JSON.stringify(pair.pointwise));
          }
        }
      }
    }
    await page.click("#session-values summary");
    await audit();
    for (const width of [320,375,568,768,1024,1280]) {
      await page.setViewportSize({width,height:840});
      for(const chart of ["ratios","times"]) {
        await page.click("#session-"+chart);
        assert.equal(await page.evaluate(() => {
          const nav=document.querySelector("nav"), tab=document.getElementById("sessions");
          const names=Array.from(document.querySelectorAll("#open-table tbody th"));
          return document.documentElement.scrollWidth>innerWidth || nav.scrollWidth>nav.clientWidth ||
            names.some(t=>t.clientWidth<100 || t.clientHeight>82) ||
            tab.scrollWidth>tab.clientWidth || /\b(undefined|NaN|null)\b/.test(tab.textContent);
        }),false,"Session layout at "+width);
      }
    }
    await page.click("#session-ratios");
    await audit();
  }
  const scaling = await page.evaluate(() => {
    const table=JSON.parse(document.getElementById("observations").textContent).scaling;
    return table.rows.map(r=>Object.fromEntries(table.columns.map((k,i)=>[k,r[i]])));
  });
  assert.equal(await button("scaling").isVisible(),Boolean(scaling.length));
  if(scaling.length) {
    await page.setViewportSize({width:1280,height:840});
    await button("scaling").click();
    assert.equal(scaling.length,765);
    assert.equal(await page.locator("#scale-reader option").count(),15);
    assert.match(await page.getAttribute("#scale-method","href"), /#vary-cpu-budget/);
    assert.equal(await page.locator("#scale-table tbody tr").count(),9);
    for (const engine of new Set(scaling.map(r=>r.engine))) {
      await page.selectOption("#scale-reader",engine);
      const expected = scaling.filter(r=>r.engine===engine);
      assert.equal(await page.locator("#scale-chart circle").count(),27);
      const records=await csv("#scale-export");
      assert.equal(records.length,51);
      records.forEach((r,i)=>{
        assert.equal(r.engine,engine);
        assert.equal(r.comparison,expected[i].comparison);
        for(const k of ["zones_from","zones_to","cpus_from","cpus_to","initial_ms","final_ms",
                        "initial_zones_s","final_zones_s","throughput_ratio","faster_rounds"])
          assert.equal(+r[k],expected[i][k]);
        assert.deepEqual(JSON.parse(r.pointwise),expected[i].pointwise);
      });
    }
    for(const [key,n] of [["Home",1],["ArrowRight",2],["End",256]]) {
      await page.locator("#scale-size").press(key);
      assert.equal(await page.textContent("#scale-count"),String(n));
      assert.equal(await page.textContent("#scale-table tr.current th"),String(n));
      assert.match(await page.textContent("#scale-point"),new RegExp("^"+n+" store"));
    }
    if(controls.footprint) {
      await page.click("#foot-jump");
      assert.equal(await page.textContent("#foot-count"),"190");
      for(const pattern of ["prefix","single","cycle"]) for(const file of ["pop.tif","pop-cog.tif"]) {
        await page.selectOption("#foot-pattern",pattern);
        await page.selectOption("#foot-file",file);
        const records=await csv("#foot-export");
        assert.equal(records.length,32);
        const expected=controls.footprint_pairs.filter(r=>r.pattern===pattern && r.raster===file);
        for(const [i,r] of records.entries()) {
          const p=expected[i];
          assert.equal(+r.count,p.count);
          for(const k of ["ratio","logical_delta","logical_min","logical_max"])
            assert.equal(r[k],p.n?String(p[k]):"");
        }
        for(const metric of ["ms","cpu_ms","reads"]) {
          await page.selectOption("#foot-measure",metric);
          const count=metric==="reads"?expected.filter(r=>r.n).length:
            controls.footprint.filter(r=>r.pattern===pattern && r.raster===file && r.eligible).length;
          assert.equal(await page.locator("#foot-chart circle").count(),count);
        }
      }
      await page.click("#foot-study summary");
      for(const [key,n] of [["Home",16],["ArrowRight",32],["End",256]]) {
        await page.locator("#foot-size").press(key);
        assert.equal(await page.textContent("#foot-count"),String(n));
        assert.equal(await page.textContent("#foot-table .current th"),String(n));
      }
    }
    await audit();
    for(const width of [320,375,520,521,568,768,980,981,1024,1280]) {
      await page.setViewportSize({width,height:840});
      for (const mode of ["ms","rate"]) {
        await page.click("#scale-"+mode);
        assert.equal(await page.getAttribute("#scale-"+mode,"aria-pressed"),"true");
        assert.ok((await page.textContent("#scale-table tbody td")).endsWith(mode==="ms"?" ms":" / s"));
        assert.equal(await page.evaluate(() => {
          const nav=document.querySelector("nav"), tab=document.getElementById("scaling");
          return document.documentElement.scrollWidth>innerWidth || nav.scrollWidth>nav.clientWidth ||
            tab.scrollWidth>tab.clientWidth || /\b(undefined|NaN|null)\b/.test(tab.textContent);
        }),false,"Scaling layout at "+width);
      }
    }
    await audit();
  }
  const mixes = await page.evaluate(() => JSON.parse(document.getElementById("observations").textContent).mixes);
  assert.equal(await button("mix").isVisible(),Boolean(mixes.length));
  if (mixes.length) {
    const py = [
      "import json,sys",
      "from workload_mix import evaluate",
      "def prices(g):",
      "    n=len(g['cases'])",
      "    for counts in [[1]*n, [0]+[k*49 for k in range(1,n)], [1000000]*n]:",
      "        yield {r['engine']:{k:str(r[k]) if r[k] is not None else ''",
      "              for k in ('build_ns','queries_ns','total_ns','first_mix','last_mix','bytes')}",
      "              for r in evaluate(g,counts)}",
      "print(json.dumps([list(prices(g)) for g in json.load(sys.stdin)]))"
    ].join("\n");
    const expected = JSON.parse(execFileSync("python",["-BS","-c",py],{cwd:path.join(__dirname,".."),
      input:JSON.stringify(mixes),encoding:"utf8",maxBuffer:16*1024*1024}));
    await button("mix").click();
    await page.setViewportSize({width:1280,height:840});
    for (const [i,g] of mixes.entries()) {
      for (const [field,id] of [["file",g.raster],["run",g.series],["cpu",String(g.cpus)]]) {
        if (await page.inputValue("#mix-"+field)!==id) await page.selectOption("#mix-"+field,id);
      }
      const inputs = page.locator("#mix-inputs input");
      assert.equal(await inputs.count(),g.cases.length);
      for (const scenario of i===0 ? [0,1,2] : [0]) {
        if (scenario===0) await page.click("#mix-reset");
        else for (let k=0;k<g.cases.length;k++) await inputs.nth(k).fill(String(scenario===1?k*49:1000000));
        const values = await csv("#mix-export");
        assert.equal(values.length,g.readers.length);
        assert.equal(new Set(values.map(r=>r.engine)).size,values.length);
        for (const record of values) {
          assert.equal(record.series,g.series);
          assert.equal(record.raster,g.raster);
          assert.equal(+record.cpus,g.cpus);
          const match=expected[i][scenario][record.engine];
          for (const [k,v] of Object.entries(match)) assert.equal(record[k],v,g.series+" "+record.engine+" "+k);
        }
        assert.equal(await page.locator("#mix-table tbody tr").count(),values.filter(r=>r.available==="true").length);
      }
    }
    await page.click("#mix-rows summary");
    if (controls.band_cells) {
      await page.click("#band-jump");
      const groups=controls.band_cells.filter(r=>r.method==="direct");
      assert.equal(groups.length,48);
      assert.equal(controls.band_builds.length,64);
      assert.equal(controls.band_pairs.length,48*24);
      for (const [i,g] of groups.entries()) {
        const match=r=>r.case===g.case && r.selection===g.selection && r.cpus===g.cpus;
        const calls=[1,5,120,1000000][Math.floor(i/2)%4];
        await page.selectOption("#band-case",g.case);
        await page.selectOption("#band-selection",g.selection);
        await page.selectOption("#band-cpu",String(g.cpus));
        await page.fill("#band-uses",String(calls));
        const values=await csv("#band-export");
        const expected=controls.band_cells.filter(match);
        assert.equal(values.length,9);
        assert.equal(await page.locator("#band-table tbody tr").count(),9);
        assert.equal(await page.locator("#band-table .latency-bar").count(),expected.filter(r=>r.eligible).length);
        let last=0;
        for(const row of values) {
          const r=expected.find(v=>v.method===row.method);
          const direct=controls.band_pairs.find(v=>match(v) && v.other==="direct" && v.target===r.method);
          assert.equal(+row.calls,calls);
          assert.equal(row.case,g.case);
          assert.equal(row.selection,g.selection);
          assert.equal(+row.cpus,g.cpus);
          assert.equal(row.eligible,String(r.eligible));
          assert.equal(row.bands,r.bands==null?"":JSON.stringify(r.bands));
          assert.equal(row.direct_over_query,String(direct?.ratio??""));
          assert.equal(row.first_cheaper,String(direct?.first_cheaper??""));
          if(!r.eligible) {
            assert.equal(row.total_ms,"");
            last=Infinity;
            continue;
          }
          const total=calls*r.ms+(r.build_ms||0);
          assert.equal(+row.total_ms,total);
          assert.ok(total>=last);
          last=total;
        }
      }
      for (const invalid of ["","-2","0","2.1","1000001"]) {
        await page.fill("#band-uses",invalid);
        assert.ok(await page.isDisabled("#band-export"));
        assert.ok(await page.isHidden("#band-wrap"));
      }
      await page.fill("#band-uses","50");
      assert.ok(await page.isEnabled("#band-export"));
      assert.ok(await page.isVisible("#band-wrap"));
    }
    await audit();
    for (const width of [320,375,390,568,768,870,880,1280]) {
      await page.setViewportSize({width,height:840});
      const problem=await page.evaluate(()=>{
        const nav=document.querySelector("nav"), tab=document.getElementById("mix");
        if (nav.scrollWidth>nav.clientWidth) return "Navigation overflow";
        if (document.documentElement.scrollWidth>innerWidth || tab.scrollWidth>tab.clientWidth) return "Mix overflow";
        return null;
      });
      assert.equal(problem,null,"mix "+width+" "+problem);
    }
    for (const input of await page.locator("#mix-inputs input").all()) await input.fill("0");
    assert.ok(await page.isDisabled("#mix-export"));
    for (const invalid of ["","-2","1.2","1000001"]) {
      await page.locator("#mix-inputs input").first().fill(invalid);
      assert.ok(await page.isDisabled("#mix-export"));
    }
    await page.click("#mix-reset");
    assert.ok(await page.isEnabled("#mix-export"));
    await button("costs").click();
    assert.equal(await page.inputValue("#filters [name=workload]"),"");
  }
  assert.deepEqual(errors,[]);
  assert.deepEqual(external,[]);
  console.log("Offline dashboard passed",lengths);
}

(async () => {
  const browser = await chromium.launch({
    executablePath:process.env.CHROMIUM || "/usr/bin/chromium",headless:true,
    args:["--disable-dev-shm-usage"]
  });
  try {
    const page = await browser.newPage({viewport:{width:1366,height:935},acceptDownloads:true});
    await test(page);
  } finally { await browser.close(); }
})().catch(err => { console.error(err); process.exitCode = 1; });

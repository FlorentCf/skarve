// Optional browser regression tests. No server, local profile or network required.
"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

async function test(page) {
  const errors = [], requests = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("request", r => { if (/^https?:/.test(r.url())) requests.push(r.url()); });
  page.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
  await page.context().setOffline(true);
  await page.setContent(fs.readFileSync(path.join(__dirname, "skarve.html"), "utf8"));
  page.setDefaultTimeout(7000);
  const el = selector => page.locator(selector).first();
  const text = selector => el(selector).innerText();
  const click = selector => el(selector).click();
  const select = (selector, value) => el(selector).selectOption(value);
  const nav = view => click(`#nav a[href^="#${view}"]`);
  const version = async id => {
    await select("#version", id);
    await page.waitForFunction(v => document.title.endsWith(v), id);
  };
  const count = async n => {
    await page.waitForFunction(value => {
      const shown = document.querySelector("#count strong")?.textContent || "";
      return parseInt(shown.replaceAll(",",""),10) === value;
    },n);
  };
  const download = async (id, name, size) => {
    const [file] = await Promise.all([page.waitForEvent("download"), click(id)]);
    assert.equal(file.suggestedFilename(), "skarve-" + name + ".csv");
    const rows = fs.readFileSync(await file.path(), "utf8").trimEnd().split(/\r?\n/);
    assert.equal(rows.length, size + 1);
    assert.ok(rows.slice(1).every(row => row.startsWith('"' + name.slice(0,7))));
    return rows;
  };

  assert.deepEqual(errors, []);
  assert.equal(await page.inputValue("#version"), "8a91b07");
  assert.equal(await page.locator("#version option").count(), 8);
  assert.match(await text(".release"), /HOLD.*8a91b07.*of 9.*Rust pointer check/s);
  assert.match(await text(".report h2"), /23155a0/);
  assert.match(await text(".breakdown h3"), /302 of 302/);
  const recent=await el("#data").evaluate(node=>JSON.parse(node.textContent).release);
  assert.match(await text(".release .layoutLoss"),/another layout in 12 cases/);
  await click(".release .layoutLoss");
  await el("#layoutBody").waitFor();
  assert.equal(await page.inputValue("#f-ref"),"other");
  assert.equal(await page.inputValue("#f-slow"),"loss");
  assert.equal(await page.locator(".costGrid tbody tr").count(),recent.lossesSummary.alternative);
  await nav("overview");
  await nav("checks");
  assert.match(await text(".verify"), /pointer can advance.*All eight writes.*55,296 values/s);
  await nav("results");
  assert.match(await text("#content h1"), /Release targets.*8a91b07/);
  assert.equal(await page.locator("#storePanel tbody tr").count(),14);
  const exports=await download("#storeExport","8a91b07-targets",42);
  assert.ok(exports.slice(1).every(row=>row.includes('"c49fa75')));
  assert.equal(exports.slice(1).filter(row=>row.includes('"direct"')).length,18);
  await click('.viewStarts[data-target="1"]');
  assert.equal(await page.inputValue("#f-store"),"1");
  assert.equal(await page.locator("#launchPlot button").count(),63);
  const directStarts=await download("#launchExport","8a91b07-starts-byte-direct-last-1",63);
  assert.ok(directStarts.slice(1).every(row=>row.includes('"byte"') && row.includes('"direct"')));
  assert.match(page.url(),/target=1/);
  await select("#f-store","8");
  await download("#launchExport","8a91b07-starts-noise-default-last-4",63);
  await click('#storePanel tr:nth-child(2) summary');
  await click('#storePanel details[open] a.action');
  await el("#layoutBody").waitFor();
  assert.equal(await page.inputValue("#f-ref"),"rc-direct");
  assert.equal(await page.locator(".costGrid tbody tr").count(),1);
  await select("#f-ref","all");
  for (const key of ["bands","raster","cores"]) await select("#f-"+key,"");
  await click(".edgeDetails summary");
  const fixedEdge=await download("#edgeExport","8a91b07-both256",72);
  assert.equal(fixedEdge.slice(1).filter(row=>row.includes('"loss"')).length,3);
  await select("#f-slow","initialGate");
  const earlyGate=await download("#layoutExport","8a91b07-layouts",recent.stability.original);
  assert.ok(earlyGate[0].includes("control_b_change_pct"));
  await click("#layoutBody .costGrid tbody summary");
  assert.match(await text("#layoutBody .costGrid tbody details[open]"),/First-pass check A.*First-pass check B/s);
  await select("#f-slow","extra");
  await download("#layoutExport","8a91b07-layouts",48);
  await select("#f-slow","regressions");
  assert.equal(await page.locator(".costGrid tbody tr").count(),recent.lossesSummary.regressions);
  await select("#f-slow","repeated");
  await download("#layoutExport","8a91b07-layouts",recent.layout.filter(r=>r.repeat!=null).length);
  await click('.releaseTabs a[href*="view=http"]');
  await el("#f-trial").waitFor();
  for (const kind of ["remote","fixedRemote"]) {
    await select("#f-trial",kind);
    const http=await download("#httpExport","8a91b07-http",6);
    assert.ok(http.slice(1).every(row=>row.includes(`"${recent[kind].source}"`)));
    assert.equal(http.slice(1).filter(row=>row.includes(`"${recent[kind].edge}"`)).length,3);
  }
  await nav("overview");
  await version("516d5cc");
  assert.match(await text(".release"), /HOLD.*516d5cc.*3 of 4.*6 Direct and 2 SKV/s);
  await click('.release a[href*="regressions"]');
  await el("#layoutBody").waitFor();
  assert.equal(await page.locator(".costGrid tbody tr").count(),8);
  assert.equal(await page.inputValue("#f-slow"),"regressions");
  await nav("overview");
  await el(".release").waitFor();
  assert.match(await text(".releaseStrip"), /3 \/ 4.*3 \/ 3.*58 \/ 72.*0 requests/s);
  assert.match(await text(".report h2"), /23155a0/);
  assert.match(await text(".breakdown h3"), /302 of 302/);
  assert.equal(await page.locator(".breakdown .endRow a").count(), 1);
  assert.deepEqual(await page.locator(".breakRow strong").allTextContents(),
    ["124 / 124", "124 / 124", "42 / 42", "12 / 12"]);
  assert.deepEqual(await page.locator(".exception strong").allTextContents(),
    ["89 / 124", "7 / 98", "1 / 18"]);

  await nav("results");
  assert.match(await text("#content h1"), /Brussels stores.*516d5cc/);
  assert.equal(await page.locator("#storePanel tbody tr").count(),6);
  assert.equal(await page.locator("#storePanel tbody td.downside:nth-child(2)").count(),4);
  const stores=await download("#storeExport","516d5cc-stores",18);
  assert.ok(stores.slice(1).every(row=>row.includes('"c49fa75')));
  assert.equal(await page.locator("#launchPlot button").count(),63);
  await click('#launchPlot [data-start="0"]');
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowDown");
  assert.equal(await el("#launchPlot [aria-pressed=true]").getAttribute("data-start"),"22");
  assert.match(await text("#startReading"),/52735186674, start 2,/);
  const starts=await download("#launchExport","516d5cc-starts-last-1",63);
  assert.equal(starts.slice(1).filter(row=>row.includes('"52735193736"')).length,21);
  await select("#f-store","5");
  assert.equal(await page.locator("#launchPlot button").count(),63);
  await download("#launchExport","516d5cc-starts-all-4",63);
  await click("#storePanel details summary");
  assert.equal(await page.locator("details[open] .out").count(),3);
  await click('a[href*="mode=release"]');
  await el("#releaseHistory").waitFor();
  assert.equal(await page.locator(".chartRow").count(),8);
  assert.equal(await page.locator(".timeMark").count(),24);
  assert.equal(await page.locator(".timeMark.missing").count(),4);
  await select("#f-raster","");
  assert.equal(await page.locator(".chartRow").count(),72);
  await select("#f-sample","directFresh");
  assert.equal(await page.locator(".chartRow").count(),72);
  assert.equal(await page.locator(".chartRow a[href*='8a91b07']").count(),72);
  await select("#f-sample","initial");
  assert.equal(await page.locator(".chartRow").count(),72);
  await select("#f-sample","direct");
  await select("#f-cores","4");
  assert.equal(await page.locator(".chartRow").count(),36);
  await click(".chartRow .timeMark");
  await el("#layoutBody").waitFor();
  assert.equal(await page.inputValue("#version"),"6f90496");
  assert.equal(await page.inputValue("#f-ref"),"rc-direct");
  assert.equal(await page.locator(".costGrid tbody tr").count(),1);
  await version("516d5cc");
  await click('.releaseTabs a[href*="view=stores"]');
  await click("#storePanel details summary");
  await click("#storePanel details[open] a.action");
  await el("#layoutBody").waitFor();
  assert.equal(await page.locator(".costGrid tbody tr").count(),1);
  assert.equal(await page.inputValue("#f-bands"),"last");
  await version("6f90496");
  assert.equal(await page.locator(".costGrid tbody tr").count(),1);
  assert.equal(await page.inputValue("#f-raster"),"brussels_20_stores");
  assert.equal(await page.locator(".costGrid tbody td:nth-child(6).downside").count(),1);
  await version("516d5cc");
  await select("#f-bands","");
  await select("#f-cores","");
  await select("#f-raster","");
  await select("#f-slow","repeated");
  await download("#layoutExport","516d5cc-layouts",72);
  await select("#f-ref","all");
  assert.equal(await page.locator(".costGrid tbody tr").count(),101);
  const latestData=await page.locator("#data").evaluate(node=>JSON.parse(node.textContent).subset);
  const bothLost = r => ["a","b"].every(letter=>r["extra_"+letter+"_result"]==="loss");
  const regressions=latestData.layout.filter(r=>["rc-direct","rc-skv"].includes(r.reference) &&
    (r.repeat_result==="loss" || bothLost(r)));
  await select("#f-slow","regressions");
  assert.equal(await page.locator(".costGrid tbody tr").count(),regressions.length);
  if (regressions.length) {
    const slower=await download("#layoutExport","516d5cc-layouts",regressions.length);
    assert.ok(slower.slice(1).every(row=>/"rc-(direct|skv)"/.test(row)));
  }
  await select("#f-ref","rc-direct");
  await select("#f-slow","extra");
  const held=await download("#layoutExport","516d5cc-layouts",24);
  assert.match(held[0],/extra_a_change_pct.*extra_b_result/);
  assert.ok(held.slice(1).every(row=>row.includes('"52734624175"') && row.includes('"52734630971"')));
  assert.equal(held.slice(1).filter(row=>row.includes('"52736928251"') && row.includes('"52736936626"')).length,6);
  await click("#layoutBody table details summary");
  assert.match(await text("#layoutBody table details[open]"),/Extra A.*Extra B/s);
  await select("#f-slow","both");
  assert.equal(await page.locator(".costGrid tbody tr").count(),latestData.screen.both);
  await select("#f-slow","");
  await select("#f-ref","all");
  assert.equal(await page.locator(".costGrid tbody tr").count(),432);
  await click('.releaseTabs a[href*="view=http"]');
  await el("#httpBody").waitFor();
  assert.equal(await page.locator("#f-trial").count(),0);
  await select("#f-url","plain");
  const latestHttp=await download("#httpExport","516d5cc-http",6);
  assert.ok(latestHttp.slice(1).every(row=>row.includes('"52729180161"')));
  await nav("checks");
  assert.match(await text(".verify"), /98 changes refused.*236,640/s);
  await nav("results");
  await click('.releaseTabs a[href*="view=admin"]');
  await el("#spotExport").waitFor();
  await download("#spotExport","516d5cc-admin",3);
  await version("6f90496");
  assert.match(await text("#content h1"), /Speed check.*6f90496/);
  assert.match(await text(".timings"), /\+0.22%.*\+1.82%.*\+0.60%/s);
  await download("#spotExport","6f90496-admin",3);
  await click('.releaseTabs a[href*="view=layout"]');
  await el("#layoutBody").waitFor();
  assert.equal(await page.locator(".costGrid tbody tr").count(),72);
  await select("#f-ref","matched");
  await download("#layoutExport","6f90496-layouts",72);
  await select("#f-ref","all");
  assert.equal(await page.locator(".costGrid tbody tr").count(),432);
  await select("#f-slow","yes");
  const signals=await page.locator(".costGrid tbody tr").count();
  assert.equal(signals,25);
  assert.equal(signals,await page.locator(".costGrid tbody td:nth-child(4).warningTime").count());
  assert.equal(await page.locator(".costGrid tbody td:nth-child(4).downside").count(),0);
  await download("#layoutExport","6f90496-layouts",signals);
  await select("#f-slow","loss");
  const confirmed=await page.locator(".costGrid tbody tr").count();
  assert.ok(confirmed>0 && confirmed<signals);
  assert.equal(confirmed,await page.locator(".costGrid tbody td:nth-child(6).downside").count());
  await select("#f-slow","uncertain");
  assert.ok(await page.locator(".costGrid tbody tr").count()>0);
  await select("#f-slow","yes");
  await select("#f-raster","noise");
  await select("#f-cores","1");
  await select("#f-bands","spread");
  await select("#f-ref","rc-direct");
  assert.equal(await page.locator(".costGrid tbody tr").count(),1);
  assert.match(await text(".costGrid tbody tr"), /6\.89%/);
  await click(".costGrid summary");
  assert.equal(await page.locator("details[open] a").count(),2);
  await click('.releaseTabs a[href*="view=http"]');
  await el("#httpBody").waitFor();
  assert.equal(await page.locator(".costGrid tbody tr").count(),6);
  await select("#f-url","plain");
  await select("#f-trial","first");
  const traffic=await download("#httpExport","6f90496-http",6);
  assert.ok(traffic.slice(1).every(row=>row.includes('"52649642112"')));
  await nav("checks");
  assert.match(await text(".verify"), /91 two-way reads.*65 header/s);
  await nav("results");
  await version("c49fa75");
  assert.match(await text("#content h1"), /Speed check.*c49fa75/);
  assert.equal(await page.locator(".timing:not(.head)").count(),3);
  assert.match(await text(".timings"), /\+1.70%.*\+1.31%.*\+2.51%/s);
  await download("#spotExport","c49fa75-admin",3);
  await click(".switchStudy a");
  await count(302);
  assert.equal(await page.inputValue("#version"), "23155a0");
  assert.match(await text("#count"), /Win · 302/);
  const csv = await download("#export","23155a0-external",302);
  assert.ok(csv.slice(1).every(row=>row.includes('"Win"') && row.includes('"external"')));
  await click('[data-move="1"]');
  assert.match(await text(".pager"), /15–28/);
  await click('[data-move="-1"]');
  await select("#f-case","admin");
  await select("#f-cpus","1");
  await count(17);
  await page.fill("#q","terrio");
  await count(3);
  await page.fill("#q","no such setting");
  await count(0);
  assert.ok(await el("#export").isDisabled());
  await click("#clear");
  await count(302);
  await select("#sort","ratio");
  const ratios = (await page.locator(".ratio").allTextContents()).map(parseFloat);
  assert.deepEqual(ratios,[...ratios].sort((a,b)=>a-b));
  await click(".brand");
  await click(".exception:nth-child(1)");
  await count(89);
  const paid = await download("#export","23155a0-paid",89);
  assert.ok(paid.slice(1).every(row=>row.includes('"conversion"') && row.includes('"Slower >5%"')));
  await click(".openRow");
  assert.match(await text(".rowDetails:not([hidden])"), /Conversion .*query/);
  await click(".alternative");
  await count(1);
  assert.match(await text(".resultTag"), /Win/);
  assert.match(await text(".rowDetails:not([hidden])"), /excludes conversion/);
  await click(".brand");
  await click(".exception:nth-child(2)");
  await count(7);
  await select("#f-case","admin");
  await select("#f-cpus","1");
  await count(1);
  assert.match(await text(".rival"), /Terrio.ZonalReducer/);
  await click(".openRow");
  assert.match(await text(".details"), /1\.241862 ms.*1\.132807 ms/s);
  await click(".alternative");
  await count(1);
  assert.match(await text(".details"), /24\.256695 ms.*105\.202294 ms/s);
  await click(".brand");
  await click(".exception:nth-child(3)");
  await count(1);
  await el(".openRow").press("Enter");
  assert.match(await text(".details"), /26\.651073 ms.*21\.692212 ms/s);
  assert.equal(await page.locator(".historyLine a").count(),4);
  await click(".brand");
  await click(".exceptions .endRow a");
  await count(2089);
  await click(".advanced summary");
  await select("#f-kind","external");
  await count(673);
  await select("#f-kind","internal");
  await count(1228);
  await select("#f-kind","previous");
  await count(188);
  await select("#f-group","excluded");
  await count(40);
  await click(".openRow");
  assert.match(await text(".details"), /Terra|Cogzilla/);
  console.log("Verified matched clocks, all remaining gaps, exclusions and CSV downloads");

  await nav("overview");
  for (const [id,score,losses] of [
    ["63efb72","171 of 248",16],["3071aa4","201 of 248",26],["d4207ab","297 of 302",3]
  ]) {
    await version(id);
    assert.match(await text(".release"), /HOLD/);
    assert.ok((await text(".breakdown h3")).includes(score));
    await click(".breakdown .endRow a");
    await count(losses);
    await nav("overview");
  }
  await version("63efb72");
  await click(".breakdown .endRow a");
  await count(16);
  await click(".openRow");
  await click(".historyLine a:last-child");
  await count(1);
  assert.match(await text(".resultTag"), /Win/);
  await version("63efb72");
  await count(1);
  assert.match(await text(".resultTag"), /Loss/);
  await select("#f-outcome","loss");
  await version("23155a0");
  await count(0);
  assert.match(await text(".empty"),/No confirmed losses/);
  await nav("evolution");
  assert.equal(await page.locator(".heat").count(),72);
  await click("#onlyLosses");
  assert.ok(await page.locator(".heatTable tbody tr").count() < 18);
  await click('.modeBar a[href*="mode=specialist"]');
  assert.equal(await page.locator(".heatTable tbody tr").count(),1);
  await click(".hasLoss");
  await count(3);
  assert.match(await text("#count"), /Loss · 1/);
  await nav("checks");
  assert.match(await text(".decision"),/HOLD/);
  await version("c49fa75");
  assert.match(await text(".verify"), /9,504.*528.*132,480/s);
  console.log("Verified all versions, historical losses and row-by-row navigation");

  for (const width of [1440,1024,930,768,600,390,320]) {
    await page.setViewportSize({width,height:900});
    // Exercise every responsive structure without waiting on animation frames between visits.
    const overflow = await page.evaluate(() => {
      const bad = [];
      for (const view of ["overview","overview?v=63efb72","overview?v=d4207ab","checks","results",
        "results?view=layout&ref=all&slow=extra","results?view=http","results?view=admin","results?view=stores&target=8",
        "evolution?mode=release&sample=directFresh","results?v=516d5cc&view=stores",
        "results?v=516d5cc&view=admin","results?v=516d5cc&view=layout","results?v=516d5cc&view=http",
        "results?v=6f90496&view=layout","results?v=6f90496&view=http","results?v=c49fa75",
        "results?v=23155a0&group=signals","results?v=23155a0&group=paid&outcome=slower",
        "results?v=23155a0&group=internal&outcome=loss","evolution","evolution?mode=release","evolution?v=d4207ab&mode=specialist"]) {
        history.replaceState(null,"","#"+view);
        render();
        if (document.querySelector(".openRow")) document.querySelector(".openRow").click();
        const grid=document.querySelector(".costGrid");
        if (grid && innerWidth<=700) {
          const details=grid.querySelector("details");
          if (details) details.open=true;
          if (grid.scrollWidth>grid.clientWidth) bad.push([view,"horizontal scroll inside table"]);
          const label=getComputedStyle(grid.querySelector("tbody td"),"::before").content;
          if (label==="none" || !label) bad.push([view,"missing column label"]);
        }
        const extra = document.documentElement.scrollWidth - innerWidth;
        if (extra>0) bad.push([view,extra]);
      }
      return bad;
    });
    assert.deepEqual(overflow,[],`Overflow at ${width}px`);
  }
  await click(".brand");
  await click(".miniRow");
  await count(1);
  assert.match(await text(".resultTag"),/Win/);
  await click(".brand");
  await click(".miniRow:last-child");
  await count(1);
  assert.match(await text(".resultTag"),/Slower/);
  assert.deepEqual(errors,[]);
  assert.deepEqual(requests,[]);
  console.log("Verified seven desktop and mobile widths without network requests");
}

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM || "/usr/bin/chromium"});
  try {
    await test(await browser.newPage({viewport:{width:1370,height:910}}));
  } finally {
    await browser.close();
  }
})().catch(err => {console.error(err); process.exitCode = 1;});

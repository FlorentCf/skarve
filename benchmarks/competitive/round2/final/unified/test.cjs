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
  assert.equal(await page.inputValue("#version"), "6f90496");
  assert.equal(await page.locator("#version option").count(), 6);
  assert.match(await text(".release"), /(GO|HOLD).*6f90496/s);
  assert.match(await text(".releaseStrip"), /3 \/ 3.*72.*0 requests/s);
  assert.match(await text(".report h2"), /23155a0/);
  assert.match(await text(".breakdown h3"), /302 of 302/);
  assert.equal(await page.locator(".breakdown .endRow a").count(), 1);
  assert.deepEqual(await page.locator(".breakRow strong").allTextContents(),
    ["124 / 124", "124 / 124", "42 / 42", "12 / 12"]);
  assert.deepEqual(await page.locator(".exception strong").allTextContents(),
    ["89 / 124", "7 / 98", "1 / 18"]);

  await nav("results");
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
  assert.equal(signals,await page.locator(".costGrid tbody td:nth-child(4).downside").count());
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
        "results?v=6f90496&view=layout","results?v=6f90496&view=http","results?v=c49fa75",
        "results?v=23155a0&group=signals","results?v=23155a0&group=paid&outcome=slower",
        "results?v=23155a0&group=internal&outcome=loss","evolution","evolution?v=d4207ab&mode=specialist"]) {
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

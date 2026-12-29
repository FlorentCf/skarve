// Optional local tests. No network traffic or access to a user's browser.
"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");
const { chromium } = require("playwright");

async function test(page) {
  const file = process.argv[2] || path.join(__dirname, "..", "explore.html");
  const errors = [], external = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
  page.on("request", r => { if (/^https?:/.test(r.url())) external.push(r.url()); });
  await page.context().setOffline(true);
  await page.setContent(fs.readFileSync(file, "utf8"));
  page.setDefaultTimeout(5000);
  const items = selector => page.locator(selector).allTextContents();
  const select = (k,v) => page.selectOption("#"+k,v);
  const tab = v => page.click('nav [data-view="'+v+'"]');
  const fit = () => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth);
  const totals = () => items("#kpis strong");
  assert.deepEqual(errors,[]);
  assert.ok(await fit());
  assert.equal(await page.textContent("#range"),"1–25 of 288");
  await page.click("#forward");
  assert.equal(await page.textContent("#range"),"26–50 of 288");
  await page.click("#back");
  await page.fill("#find","exactextract Python");
  assert.equal(await page.textContent("#range"),"1–25 of 72");
  await page.click(".ratio");
  assert.match(await page.textContent("#info"),/exactextract Python/);
  await page.keyboard.press("Escape");
  await page.fill("#find","");
  await select("focus","excluded");
  await page.click(".ratio");
  assert.ok(await page.isVisible("dialog"));
  assert.match(await page.textContent("#info"),/Exclusion/);
  await page.keyboard.press("Escape");
  await page.click("#reset");
  await select("panel","versions");
  assert.ok(await page.isDisabled("#kind"));
  assert.equal(await page.inputValue("#kind"),"previous");
  assert.ok((await items("#results td:nth-child(5)")).every(r => ["rc-direct","rc-skv","rc-direct-cog"].includes(r)));
  await select("panel","specialist");
  assert.deepEqual(await totals(),["54","53","1","0","0","0","1"]);
  await page.fill("#find","Terrio.ZonalReducer");
  assert.equal(await page.textContent("#range"),"1–18 of 18");
  await page.fill("#find","");
  await select("focus","flagged");
  assert.equal(await page.locator("#results tr").count(),1);
  assert.match(await page.textContent("#results"),/extractrs-ram/);
  await page.click(".ratio");
  assert.match(await page.textContent("#info"),/0.846615819/);
  assert.match(await page.textContent("#info"),/Simultaneous/);
  await page.click("dialog button");
  const saved = page.waitForEvent("download");
  await page.click("#csv");
  const csv = await saved;
  const rows = JSON.parse(execFileSync("python",["-BS","-c",
    "import csv,json,sys\nwith open(sys.argv[1], newline='') as f: print(json.dumps(list(csv.DictReader(f))))",
    await csv.path()],{encoding:"utf8"}));
  assert.equal(rows.length,1);
  assert.equal(rows[0].case,"admin");
  assert.equal(rows[0].project,"extractrs");
  assert.equal(rows[0].cpus,"1");
  assert.equal(rows[0].target_ms,"35.64151");
  assert.equal(rows[0].loss_over_5,"true");
  await csv.delete();
  await page.fill("#find","no_match");
  assert.ok(await page.isDisabled("#csv"));
  await page.click("#reset");
  await select("panel","*");
  await select("kind","*");
  await select("focus","flagged");
  const count = await page.evaluate(() => JSON.parse(document.getElementById("record").textContent).pairs.filter(r => r[18]).length);
  assert.equal(Number((await totals())[0].replaceAll(",","")),count);
  await select("panel","fixed");
  await select("target","plan");
  await select("cpus","4");
  await select("clock","reuse");
  await page.fill("#find","admin terrio-reducer");
  assert.equal(await page.locator("#results .ratio").count(),1);
  await tab("long");
  for (const cpu of ["1","4"]) {
    await select("longcpu",cpu);
    const rivals = await page.locator("#longrival option").count();
    assert.equal(rivals,5);
    for (let i=0;i<rivals;i++) {
      await select("longrival",{index:i});
      await page.fill("#step","1024");
      assert.equal(await page.inputValue("#scrub"),"1024");
      assert.equal((await items("#prefixes tr.selected td"))[0],"1,024");
      assert.equal(await page.locator("#trend polyline").count(),1);
      await page.focus("#scrub");
      await page.keyboard.press("ArrowLeft");
      assert.equal(await page.inputValue("#step"),"1023");
    }
  }
  await tab("cost");
  const hasWindows = await page.evaluate(() => JSON.parse(document.getElementById("record").textContent).windows.length);
  if (hasWindows) {
    await select("costcase","brussels_20_three");
    await select("costcpu","1");
    await select("costsel","all");
    assert.equal(await page.locator("#steps button").count(),2);
    await page.locator("#steps button").nth(1).click();
    assert.equal(await page.inputValue("#quantity"),"162");
    assert.equal((await items("#costkpis strong"))[3],"band64");
    await page.fill("#quantity","161");
    assert.equal((await items("#costkpis strong"))[3],"direct");
  }
  const types = await page.locator("#costcase option").count();
  assert.equal(types,9);
  for (let i=0;i<types;i++) {
    await select("costcase",{index:i});
    for (const cpu of ["1","4"]) {
      await select("costcpu",cpu);
      for (const shape of ["all","last","first","spread"]) {
        await select("costsel",shape);
        await page.fill("#quantity",shape === "last" ? "1" : "100");
        const values = await items("#recipes tr.selected td");
        assert.match(values[0],/^auto/);
        assert.equal(await page.locator("#recipes tr").count(),11);
        const n = Number(await page.inputValue("#quantity"));
        const b = Number(values[4]), q = Number(values[5]), t = Number(values[6]);
        assert.ok(Math.abs((b+n*q)-t)<(n+2)*.00051);
      }
    }
  }
  await page.setViewportSize({width:360,height:720});
  for (const view of ["pairs","long","cost"]) {
    await tab(view);
    assert.ok(await fit(),view+" page overflows");
  }
  assert.deepEqual(external,[]);
  assert.deepEqual(errors,[]);
  console.log("Offline filters, CSV, full trajectories, 72 payback selections and mobile layout passed");
}

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM || "/usr/bin/chromium",
    headless:true,args:["--disable-dev-shm-usage"]});
  try { await test(await browser.newPage({viewport:{width:1366,height:935},acceptDownloads:true})); }
  finally { await browser.close(); }
})().catch(err => {console.error(err); process.exitCode = 1;});

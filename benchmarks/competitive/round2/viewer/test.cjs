// Optional offline UI regression test. The browser has no network access.
"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

async function test(page){
  const file=process.argv[2]||path.join(__dirname,"..","explore.html");
  const errors=[],network=[];
  page.on("pageerror",e=>errors.push(String(e)));
  page.on("request",r=>{if(/^https?:/.test(r.url())) network.push(r.url());});
  await page.context().setOffline(true);
  await page.setContent(fs.readFileSync(file,"utf8"));
  page.setDefaultTimeout(4500);
  const tab=s=>page.click('button[data-tab="'+s+'"]');
  const select=(id,value)=>page.selectOption("#"+id,value);
  const count=async()=>Number((await page.textContent("#count")).split(" ")[0]);
  const fit=()=>page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth);
  const shot=async label=>{
    if(process.env.EVALUATION_SCREENSHOTS){
      await page.screenshot({path:path.join(process.env.EVALUATION_SCREENSHOTS,label+".png")});
    }
  };
  assert.deepEqual(errors,[]);
  assert.equal(await count(),288);
  await shot("desktop");
  const summary=await page.locator("#summary strong").allTextContents();
  assert.equal(summary[2],"528 / 9,504");
  assert.equal(summary[3],"4 / 6");
  await select("kind","internal");
  assert.equal(await count(),18);
  await page.click("#next");
  assert.equal(await page.textContent("#range"),"15–18 of 18");
  await page.click("#back");
  await page.click("#clear");
  assert.equal(await count(),288);
  await select("decision","excluded");
  assert.equal(await count(),40);
  await page.click("#focus");
  assert.equal(await count(),16);
  await select("rival","gdal-raster");
  assert.equal(await count(),2);
  await select("target","skarve");
  assert.equal(await count(),1);
  assert.match(await page.textContent("#detail"),/Simultaneous limits/);
  const download=page.waitForEvent("download");
  await page.click("#csv");
  const csv=fs.readFileSync(await (await download).path(),"utf8").trim().split(/\r?\n/);
  assert.equal(csv.length,2);
  assert.ok(csv[1].includes('"admin","1","skarve","gdal-raster"'));
  await tab("specialist");
  assert.equal(await count(),54);
  await page.click("#focus");
  assert.equal(await count(),3);
  assert.equal(await page.locator("#detail .expense").first().locator("tbody tr").count(),4);
  await page.locator("#results tr").last().press("Enter");
  await tab("admin");
  assert.equal(await count(),1108);
  await page.click("#focus");
  await select("target","native-disk");
  await select("basis","total");
  await select("horizon","4");
  assert.equal(await count(),3);
  assert.match(await page.textContent("#detail"),/File bytes/);
  await tab("pointwise");
  assert.ok(await count()>7000);
  await select("target","skarve-skv");
  assert.equal(await count(),162);
  assert.match(await page.textContent("#detail"),/Paid ratio/);
  await tab("losses");
  assert.ok(await count()>0);
  await select("kind","external");
  const fast=await page.evaluate(()=>view.every(r=>r.loss_over_5&&r.ratio<20/21&&r.kind==="external"));
  assert.ok(fast);
  await tab("gates");
  assert.equal(await page.locator("#idTable .bad").count(),4);
  assert.match(await page.textContent("#idTable"),/9007199254740993/);
  assert.match(await page.textContent("#stepNote"),/changed/);
  await select("role","rank");
  await select("axis","south");
  assert.equal(await page.locator("#stepTable tbody tr").last().locator("td").last().textContent(),"7");
  await select("ulp","9");
  assert.match(await page.textContent("#stepNote"),/match/);
  await select("axis","west");
  await select("ulp","5");
  assert.match(await page.textContent("#stepNote"),/match/);
  await shot("gates");
  for(const width of [1240,1024,768,390,320]){
    await page.setViewportSize({width,height:900});
    for(const id of ["registered","specialist","pointwise","admin","losses","gates"]){
      await tab(id);
      assert.ok(await fit(),width+" "+id);
      if(width===390&&id==="registered")await shot("phone");
    }
  }
  assert.deepEqual(errors,[]);
  assert.deepEqual(network,[]);
  console.log("Verified offline filters, CSV, setup costs, matched rows, both blockers and five viewport sizes");
}
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM || "/usr/bin/chromium",headless:true});
  try {await test(await browser.newPage({viewport:{width:1370,height:910}}));}
  finally {await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});

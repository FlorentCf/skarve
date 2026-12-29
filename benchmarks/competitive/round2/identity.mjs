// Test the published API on Python files. Do not send wide IDs to JS in fixture JSON.
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
const dir = process.argv[2];
const path = name => join(dir,name);
const { Skarve } = await import(pathToFileURL(process.argv[3]));
const { zones, opts } = JSON.parse(await readFile(path('portable.json'), 'utf8'));
const tif = path('small.tif');
const engine = new Skarve();
const out = { version:process.version, before:await engine.stats(), fromPython:{}, budgets:[] };
const fields = ['sum','count'];
async function attempt(op) {
  try { return await op(); }
  catch (e) { return {error:e.name, reason:String(e.message).replaceAll(dir,'{test}').slice(0,140)}; }
}
async function inspect(plan, label) {
  try {
    const rows = await plan.zonalStats(tif, fields);
    const cols = await plan.zonalStats(tif, fields, {output:'columns'});
    const describe = key => ({text:String(key), type:typeof key, safe:Number.isSafeInteger(key)});
    // Check native record and column equality in JavaScript before exporting anything.
    const extra = label==='int64' ? {
      unique:new Set(rows.map(r => r.key)).size,
      records:rows.map(r=>describe(r.key)), columns:cols.columns.key.map(describe),
    } : {};
    return { names:plan.includedColumns, info:plan.info.included_columns, bytes:plan.retainedBytes,
      values:rows.map(r=>label==='int64'?{...r,key:String(r.key)}:r), ...extra };
  } finally { await plan.close(); }
}
try {
  for (const label of ['base','rename','reverse','decimal','int64']) {
    out.fromPython[label] = await attempt(async () => inspect(
      await engine.loadZonesPlan(path(label+'.skzp'), {maxBytes:33554432}), label));
  }
  out.fresh = await attempt(() => engine.zonalStats(zones, tif, fields, opts));
  out.memory = await attempt(async () => {
    const p = await engine.prepareZones(zones, tif, {...opts, maxBytes:33554432});
    try { await p.save(path('node.skzp')); }
    catch (e) { await p.close(); throw e; }
    return inspect(p,'base');
  });
  out.disk = await attempt(async () => inspect(await engine.loadZonesPlan(path('node.skzp')), 'base'));
  for (const op of ['make','load']) {
    for (const b of [0,1,-1,true,1.25,'4',33554432]) {
      const status = await attempt(async () => {
        const p = op==='make' ? await engine.prepareZones(zones,tif,{...opts,maxBytes:b}) :
          await engine.loadZonesPlan(path('base.skzp'),{maxBytes:b});
        try { return {bytes:p.retainedBytes}; } finally { await p.close(); }
      });
      out.budgets.push({op,b,status,after:await engine.stats()});
    }
  }
  out.after = await engine.stats();
} finally { await engine.close(); }
console.log(JSON.stringify(out));

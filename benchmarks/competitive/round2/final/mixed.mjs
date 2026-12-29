// Observe the binding's own JS types before serialising the diagnostic record.
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.argv[2];
const path = name => join(root, name);
const { Skarve } = await import(pathToFileURL(process.argv[3]));
const engine = new Skarve();
const tif = path("small.tif");
const opts = { crs:"EPSG:3857", include:["key","safe","text","nest"], threads:1 };
const fields = ["sum","count"];
const out = { version:process.version, views:{}, exports:{}, refusals:{} };
const encode = (_,v) => typeof v === "bigint" ? { bigIntText:String(v) } : v;
function fromText(value) {
  if (typeof value !== "string" || !/^-?\d+$/.test(value)) return value;
  const n = BigInt(value);
  return n >= -9007199254740991n && n <= 9007199254740991n ? Number(n) : n;
}
const file = path("zones.geojson");
// Do not parse an unsafe numeric token to construct the in-memory input.
const fc = JSON.parse(await readFile(path("inline.json"),"utf8"), (_,v) =>
  v && v.exactDecimal !== undefined ? fromText(v.exactDecimal) : v);
const attempt = async fn => {
  try { return await fn(); }
  catch(e) { return {error:e.name, reason:String(e.message).replaceAll(root,"{fixture}").slice(0,200)}; }
};
async function inspect(name, query, outlines=false) {
  out.views[name]=await attempt(async () => {
    const rows = await query("records");
    const {columns} = await query("columns");
    const ids = rows.map(r => r.key);
    const index = new Map(rows.map(r => [r.key, r.sum]));
    return { rows, columns, unique:new Set(ids).size, joined:ids.map(x=>index.get(x)) };
  });
  const formats=outlines ? ["json","jsonl","csv","geojson"] : ["json","jsonl","csv"];
  for (const ext of formats) {
    const key=name+"."+ext;
    out.exports[key]=await attempt(async()=>{
      await query(path(key));
      return await readFile(path(key),"utf8");
    });
  }
}
async function inspectPlan(name, make) {
  const p = await make();
  try {
    await p.save(path(name+".skzp"));
    await inspect(name, output=>p.zonalStats(tif,fields,{threads:1,output}));
    return { names:p.includedColumns, bytes:p.retainedBytes };
  } finally { await p.close(); }
}
try {
  out.before = await engine.stats();
  for (const [label,source] of [["inline",fc],["native",file]]) {
    await inspect(label, output=>engine.zonalStats(source,tif,fields,{...opts,output}),true);
    out[label+"Plan"]=await attempt(()=>inspectPlan(label+"Plan",()=>engine.prepareZones(source,tif,opts)));
    out[label+"Copy"]=await attempt(()=>inspectPlan(label+"Copy",()=>engine.loadZonesPlan(path(label+"Plan.skzp"))));
  }
  out.python=await attempt(()=>inspectPlan("pythonCopy",()=>engine.loadZonesPlan(path("python.skzp"))));
  for (const [name,n] of [["low",-9223372036854775809n],["high",18446744073709551616n]]) {
    for (const column of ["key","nest"]) {
      const bad=structuredClone(fc);
      bad.features[1].properties[column]=column==="key" ? n : { a:[null,{value:n}] };
      out.refusals[name+column]=await attempt(async()=>{
        const p=await engine.prepareZones(bad,tif,opts);
        await p.close();
        return "accepted";
      });
    }
  }
  for(const name of ["altered","truncated","wrongVersion"]) {
    out.refusals[name]=await attempt(async()=>{
      const p=await engine.loadZonesPlan(path(name+".skzp"));
      await p.close();
      return "accepted";
    });
  }
  out.retry=await attempt(async()=>{
    const p=await engine.loadZonesPlan(path("python.skzp"));
    try {return (await p.zonalStats(tif,fields)).map(row=>row.key);}
    finally {await p.close();}
  });
  out.after=await engine.stats();
} finally { await engine.close(); }
console.log(JSON.stringify(out,encode));

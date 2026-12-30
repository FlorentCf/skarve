// Public Node facade. All files are disposable local fixtures on the runner.
import fs from 'node:fs';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';

const cfg = JSON.parse(fs.readFileSync(0,'utf8'));
const {RasterEngine} = await import(pathToFileURL(cfg.engine).href);
const eng = new RasterEngine();
const path = cfg.copy;
const rows = [];
const image = fs.readFileSync(cfg.skv);
const reset = () => {
  fs.writeFileSync(path,image);
  fs.utimesSync(path,1700000000,1700000000);
};
function change(kind) {
  const before=fs.statSync(path,{bigint:true});
  if (kind==='overwrite') {
    const fd=fs.openSync(path,'r+');
    fs.writeSync(fd,Buffer.from([image.at(-1)^1]),0,1,image.length-1);
    fs.closeSync(fd);
    fs.utimesSync(path,1700000000,1700000000);
    const after=fs.statSync(path,{bigint:true});
    assert.equal(before.size,after.size);
    assert.equal(before.mtimeNs,after.mtimeNs);
    assert.notEqual(before.ctimeNs,after.ctimeNs);
  } else if (kind==='replace') {
    fs.writeFileSync(path+'.new',image);
    fs.utimesSync(path+'.new',1700000000,1700000000);
    fs.renameSync(path+'.new',path);
    assert.notEqual(before.ino,fs.statSync(path,{bigint:true}).ino);
  } else if (kind==='append') fs.appendFileSync(path,Buffer.alloc(1));
  else throw new Error('Unexpected change');
}
async function query(src,method) {
  if (method==='window') return src.readWindow({window:cfg.window,bands:[19,0,13,6]});
  if (method==='table') return src.zonalStats(Array(16).fill(cfg.zone),['sum'],
    {crs:'EPSG:3857',bands:[20,1,14,7],threads:4});
  return src.carve({zone:cfg.zone,metrics:['sum']});
}
function check(answer,method) {
  if (method==='window') assert.equal(answer.bands.length,4);
  else if (method==='table') {
    assert.equal(answer.length,16);
    for (const row of answer) {
      for (const b of [20,1,14,7]) assert.equal(row['band_'+b+'_sum'],cfg.expected[b-1]);
    }
  } else assert.deepEqual(answer.bands.map(b=>b.fractional_sum),cfg.expected);
}
async function refusal(fn) {
  try { await fn(); return 'accepted'; }
  catch (error) {
    if (/changed|invalidated|mismatch|no longer matches/i.test(error.message)) return 'changed';
    if (/closed|unknown source|not registered/i.test(error.message)) return 'closed';
    return 'unexpected';
  }
}
try {
  assert.ok(fs.readFileSync('/proc/self/maps','utf8').includes(process.env.SKARVE_LIBRARY));
  for (const kind of ['overwrite','replace','append']) {
    for (const method of ['window','table','carve','verified']) {
      reset();
      const src=await eng.infuse(path);
      let stage=false,failed,blocked,closed;
      const clean=method==='verified'?'window':method;
      try {
        check(await query(src,clean),clean);
        if (method==='verified') {
          const control=await src.withVerifiedQuery(async current=>query(current,'window'));
          check(control,'window');
          failed=await refusal(()=>src.withVerifiedQuery(async current=>{
            const result=await query(current,'window');
            check(result,'window');
            change(kind);
            stage=true;
            return result;
          }));
        } else {
          change(kind);
          stage=true;
          failed=await refusal(()=>query(src,method));
        }
        closed=src.closed;
        reset();
        blocked=await refusal(()=>query(src,'window'));
      } finally { await src.close(); }
      const fresh=await eng.infuse(path);
      try { check(await query(fresh,clean),clean); }
      finally { await fresh.close(); }
      rows.push({kind,method,stage,failed,blocked,closed});
    }
  }
} finally { await eng.close(); }
console.log(JSON.stringify({version:process.version,rows}));

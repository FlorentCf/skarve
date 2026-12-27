"""Post-hoc direct-reader study with growing batches over a fixed raster footprint."""
from __future__ import annotations

import argparse
from hashlib import sha256
from itertools import product
import json
import math
import os
from pathlib import Path
import random

from agreement import Check, MANIFEST, REG, ROOT
from evidence import must, read_json
from reproduce import check_revision
from run import Process, check_case, config, evaluate, select_cpus, sha, worker_cpus

COUNTS=(16,32,48,60,*range(62,67),70,72,80,96,112,*range(124,130),160,*range(188,192),224,*range(251,257))
PATTERNS=("prefix","single","cycle")
CYCLE=(1,6,0,10)
LAYOUTS=("pop.tif","pop-cog.tif")
BUDGETS=(1,4)
REFERENCE=read_json(ROOT/"data/definitions/nested.json")
BOUNDARY="warm-files"
REPS=REG["secondary"]["repetitions"]


def programs():
    return {f:sha(ROOT/f) for f in ("batch_probe.py","worker.py","run.py","agreement.py","access.py")}


def indices(pattern,n):
    if pattern=="prefix":
        return list(range(n))
    if pattern=="single":
        return [0]*n
    if pattern=="cycle":
        return [CYCLE[i%4] for i in range(n)]
    raise ValueError(pattern)


def schedule():
    for rep in range(REPS+1):
        rng=random.Random(f"{REG['seed']}/footprint/{rep}")
        inputs=list(product(PATTERNS,COUNTS))
        rng.shuffle(inputs)
        for i,(pattern,count) in enumerate(inputs):
            methods=list(product(LAYOUTS,BUDGETS))
            rng.shuffle(methods)
            for pos,(layout,cpu) in enumerate(methods):
                yield rep,i,pattern,count,pos,layout,cpu


def codes(rows):
    return json.dumps(rows,separators=(",",":"),allow_nan=False).encode()


def assignment(pattern,n):
    return sha256(codes(indices(pattern,n))).hexdigest()


def prepare(args,folder):
    import pyogrio
    import rasterio
    import shapely
    gate=check_case(args,"retail")
    truth=read_json(args.reference/"retail.json")
    must(sha(args.reference/"retail.json")==REFERENCE["answers"] and len(gate.keys)==256,
         "Changed original answers")
    frame=pyogrio.read_dataframe(args.work/"zones/retail.gpkg",layer="zones")
    with rasterio.open(args.work/MANIFEST["rasters"][LAYOUTS[0]]["path"]) as src:
        must(src.block_shapes==[(512,1976)],"Changed population strips")
        for strip,i in enumerate(CYCLE):
            coords=[~src.transform*(x,y) for x,y in frame.geometry.iloc[i].exterior.coords]
            must({int(y//512) for x,y in coords}=={strip} and
                 all(math.ceil(max(v))-math.floor(min(v))==67 for v in zip(*coords)),
                 "Changed strip assignment or footprint")
    paths={}
    manifest=[]
    for pattern,n in product(PATTERNS,COUNTS):
        ids=indices(pattern,n)
        part=frame.iloc[ids].copy().reset_index(drop=True)
        part["zone_id"]=gate.keys[:n]
        file=folder/f"{pattern}-{n}.gpkg"
        key=file.with_suffix(".json")
        pyogrio.write_dataframe(part,file,layer="zones",driver="GPKG")
        check=pyogrio.read_dataframe(file,layer="zones")
        must(list(check.zone_id)==gate.keys[:n] and check.crs==frame.crs and
             shapely.equals_exact(check.geometry.values,frame.geometry.values[ids],0).all(),
             "Changed coordinate or zone ID")
        key.write_bytes(codes({k:truth[gate.keys[i]] for k,i in zip(gate.keys[:n],ids,strict=True)}))
        answer=Check(key,["sum"])
        must(answer.keys==gate.keys[:n] and answer.expects==[gate.expects[i] for i in ids] and
             answer.empty==[gate.empty[i] for i in ids],"Wrong answer selection")
        paths[pattern,n]=(file,answer)
        manifest.append(dict(pattern=pattern,count=n,assignment=assignment(pattern,n),
                             zones=sha(file),reference=sha(key)))
    return manifest,paths


def collect(work):
    args=argparse.Namespace(work=work/"frozen",reference=work/"ref",output=work/"batch",
                            logs=work/"batch-log",r=work/"r",skv=work/"skv",bench=work/"gdal",
                            library=work/"engine/target/release/libraster_engine.so",
                            bindings=work/"engine/bindings/python",cache_mib=128,memory_mib=None)
    cpus=sorted(os.sched_getaffinity(0))
    candidate=check_revision((work/"engine.sha").read_text().strip())
    args.output.mkdir()
    args.logs.mkdir()
    alias=args.output/"current.gpkg"
    manifest,paths=prepare(args,args.output)
    files={k:args.work/MANIFEST["rasters"][k]["path"] for k in LAYOUTS}
    data=dict(cpus=cpus,candidate=candidate,library=sha(args.library),programs=programs(),
              inputs=manifest,files={k:sha(f) for k,f in files.items()},reference=REFERENCE["answers"],
              trials=[])
    workers={}
    for layout,cpu in product(LAYOUTS,BUDGETS):
        cfg=config(args,"skarve","retail",cpu,BOUNDARY)
        cfg.update(zones=str(alias),raster=str(files[layout]))
        workers[layout,cpu]=Process(args,cfg)
    try:
        for rep,i,pattern,n,pos,layout,cpu in schedule():
            file,gate=paths[pattern,n]
            if pos==0:
                os.link(file,args.output/"next.gpkg")
                os.replace(args.output/"next.gpkg",alias)
            must(file.samefile(alias) and not Path(str(files[layout])+".aux.xml").exists(),"Wrong inputs")
            select_cpus(cpus,cpu)
            w=workers[layout,cpu]
            out=evaluate(w.call(),gate,BOUNDARY)
            seen=[]
            if out.get("ok"):
                seen=worker_cpus(w.child.pid)
                must(seen and set(seen)<=set(cpus[:cpu]),"CPU budget exceeded")
            row=dict(rep=rep,block=i,pattern=pattern,count=n,order=pos,raster=layout,cpus=cpu,observed=seen)
            fields=("status","ms","cpu_ms","logical_read","physical_read","rss_mib","open_inputs_after")
            row.update({k:out.get(k) for k in fields})
            check=out.get("check",{})
            row.update(error=check.get("max_scaled"),digest=check.get("answer_sha256"),slots=check.get("slots"))
            data["trials"].append(row)
            if i==0 and pos==0:
                print("Started round",rep,flush=True)
    finally:
        os.sched_setaffinity(0,cpus)
        for w in workers.values():
            w.close()
    return data


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("work",type=Path)
    p.add_argument("output",type=Path)
    args=p.parse_args()
    with args.output.open("x") as stream:
        print(json.dumps(collect(args.work),separators=(",",":"),allow_nan=False),file=stream)

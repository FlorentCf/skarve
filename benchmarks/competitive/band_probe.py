"""Separate, seeded layout transfer checks. Do not mix with the original all-band roster."""
from __future__ import annotations

import argparse
from hashlib import sha256
import io
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile

from agreement import Check, FIELDS, ROOT, REG
from evidence import must, read_json
import layouts
import population
from reproduce import check_revision
import run

BASE=ROOT/"data/rc/public/bands"
ORIGINAL=next(json.loads(n["message"]) for n in read_json(ROOT/"data/actions/52024124830.json")
              ["jobs"][0]["notices"] if n["title"]=="Belgian source files and answer keys")
MANIFEST=population.checked_manifest(ORIGINAL)
GRIDS={population.RASTERS[1]:tuple(layouts.WORKLOADS),
       "landsat.tif":("landsat",),"temperature.tif":("weather",),"stress.tif":("stack",)}
CASES=[k for group in GRIDS.values() for k in group]
REPS=REG["secondary"]["repetitions"]
BUILDS=REG["secondary"]["compile_reps"]
CPUS=(4,1)
BOUNDARY="warm-files"
SHAPES=("all","last","first","spread")
REFERENCE="band256"


def settings(count):
    return {"default":{},"band256":layouts.options(256),"band128":layouts.options(128),
            "band64":layouts.options(64),"delta256":layouts.options(256,True),
            "delta128":layouts.options(128,True),
            "row128":layouts.options(128,True,count,True,128),
            "row64":layouts.options(64,True,count,True,128)}


def selection(count,shape):
    must(count in (4,20),"Unexpected band dimension")
    return {"all":None,"last":[count],"first":[1,2,3,4] if count==20 else [1,2],
            "spread":[20,1,14,7] if count==20 else [4,1]}[shape]


def scripts():
    names=("band_probe.py","band_worker.py","worker.py","run.py","agreement.py","layouts.py",
           "population.py","population.json","oracle.py","access.py")
    return {f:run.sha(ROOT/f) for f in names}


def properties(name):
    job=MANIFEST["workloads"][name]
    raster=MANIFEST["rasters"][job["raster"]]
    return job,raster,FIELDS[job["stats"]]


def request(name,shape):
    return name+"-"+shape


def schedule(raster,cpu,rep):
    keys=list(settings(MANIFEST["rasters"][raster]["bands"]))
    random.Random(f"{REG['seed']}/builds/bands/{raster}/{cpu}/{rep}").shuffle(keys)
    return keys


def references():
    ref=read_json(ROOT/"data/definitions/planar.json")
    return {name:ORIGINAL["references"][name] if name in layouts.WORKLOADS else ref[name]["sha256"]
            for name in CASES}


def gate(directory,name,shape,full):
    spec,raster,fields=properties(name)
    count=raster["bands"]
    selected=selection(count,shape) or list(range(1,count+1))
    original=json.loads(full)
    must(len(original)==spec["count"] and all(len(v)==count for v in original.values()),
         "Missing reference rows or bands")
    reduced={k:[values[b-1] for b in selected] for k,values in original.items()}
    dst=directory/(request(name,shape)+".json")
    dst.write_text(json.dumps(reduced,allow_nan=False))
    return Check(dst,fields*len(selected))


class Record:
    def __init__(self,checker,tables):
        self.checker=checker
        self.tables=tables

    def check(self,table):
        check=self.checker.check(table)
        if "answer_sha256" in check:
            key=check["answer_sha256"]
            if key not in self.tables:
                raw=json.dumps(table,separators=(",",":"),allow_nan=False)
                must(sha256(raw.encode()).hexdigest()==key,"Output digest mismatch")
                self.tables[key]=raw
        return check


def verify_files(root,work):
    belgium=read_json(root/"population.json")
    must(belgium=={k:v for k,v in ORIGINAL.items() if k!="references"} and
         read_json(root/"frozen/holdout.json")==MANIFEST,"Belgian population input mismatch")
    expected=references()
    import geopandas as gpd
    import shapely as sh
    sources={}
    for name in CASES:
        spec,raster,_=properties(name)
        base=root if name in layouts.WORKLOADS else work
        zones=base/"frozen/zones"
        geo=zones/(name+".geojson")
        gpkg=zones/(name+".gpkg")
        src=base/"frozen"/raster["path"]
        truth=(base/"ref"/(name+".json")).read_text()
        must(sha256(truth.encode()).hexdigest()==expected[name] and
             run.sha(src)==raster["sha256"] and run.sha(geo)==spec["geojson_sha256"],"Changed band input")
        rows=read_json(geo)["features"]
        data=gpd.read_file(gpkg,layer="zones")
        must(list(json.loads(truth))==list(data.zone_id)==[f["properties"]["zone_id"] for f in rows]
             and data.crs==raster["crs"] and sh.equals_exact(data.geometry.values,
                 [sh.geometry.shape(r["geometry"]) for r in rows],0).all(),"Wrong zones or layer")
        sources[name]=(src,gpkg,truth)
    return sources


def launcher(args,cfg):
    cmd,env=run.runtime(args,cfg)
    must(cmd[1]==str(ROOT/"worker.py"),"Wrong reader")
    cmd[1]=str(ROOT/"band_worker.py")
    return cmd,env


def build(args,src,output,options,cpu):
    _,env=run.runtime(args,dict(engine="skarve",cpus=cpu,boundary=BOUNDARY))
    command=[sys.executable,str(ROOT/"band_worker.py"),"build",str(src),str(output),json.dumps(options)]
    try:
        job=subprocess.run(command,env=env,capture_output=True,timeout=240,text=True)
    except subprocess.TimeoutExpired:
        return dict(status="timeout")
    if job.returncode:
        last=job.stderr.strip().splitlines()[-1:] or ["No error text"]
        return dict(status="failed",error=run.safe(last[0],args),exit=job.returncode)
    return json.loads(job.stdout)


def measure(work):
    ids=sorted(os.sched_getaffinity(0))
    must(len(ids)>=max(CPUS),"Insufficient budget")
    sources=verify_files(work/"brussels",work)
    engine=work/"engine"
    library=engine/"target/release/libraster_engine.so"
    args=argparse.Namespace(work=work,reference=work/"ref",bench=work/"gdal",r=work/"r",
                       skv=work/"skv",logs=work/"band-logs",output=work/"band-results",
                       library=library,bindings=engine/"bindings/python",cache_mib=128,
                       launcher=launcher,memory_mib=None)
    args.logs.mkdir()
    args.output.mkdir()
    plans={raster:settings(MANIFEST["rasters"][raster]["bands"]) for raster in GRIDS}
    tables={}
    builds=[]
    trials=[]
    for raster,names in GRIDS.items():
        plan=plans[raster]
        source=sources[names[0]][0]
        for cpu in CPUS:
            run.select_cpus(ids,cpu)
            with tempfile.TemporaryDirectory(dir=work) as folder:
                directory=Path(folder)
                files={"direct":source}
                for rep in range(1,BUILDS+1):
                    for position,key in enumerate(schedule(raster,cpu,rep)):
                        with tempfile.TemporaryDirectory(dir=directory) as tmp:
                            path=Path(tmp)/"new.skv"
                            info=build(args,source,path,plan[key],cpu)
                            builds.append(dict(raster=raster,cpus=cpu,rep=rep,order=position,key=key,**info))
                            if info["status"]=="ok" and rep==BUILDS:
                                files[key]=path.rename(directory/(key+".skv"))
                                must(run.sha(files[key])==info["sha256"],"Retained index changed")
                            print("build",raster,cpu,rep,key,info["status"],flush=True)
                for name in names:
                    job,image,fields=properties(name)
                    src,gpkg,truth=sources[name]
                    must(src==source and job["raster"]==raster,"Unmatched input")
                    for shape in SHAPES:
                        chosen=selection(image["bands"],shape)
                        group={}
                        for key in ["direct",*plan]:
                            group[key]=dict(engine="skarve-"+key,fields=fields,cpus=cpu,boundary=BOUNDARY,
                                             bands=image["bands"],selected=chosen,zones=str(gpkg),
                                             raster=str(files.get(key,directory/"unavailable.skv")))
                        check=Record(gate(directory,name,shape,truth),tables)
                        stream=io.StringIO()
                        run.rounds(args,request(name,shape),cpu,BOUNDARY,group,REPS,stream,
                                   "secondary",gate=check)
                        trials.extend(json.loads(s) for s in stream.getvalue().splitlines())
            run.select_cpus(ids,len(ids))
    return dict(candidate=check_revision(os.environ["ENGINE_SHA"]),library=run.sha(library),
                scripts=scripts(),inputs={k:v[2] for k,v in sources.items()},plans=plans,
                selectors={n:{s:selection(properties(n)[1]["bands"],s) for s in SHAPES} for n in CASES},
                cpus=ids,boundary=BOUNDARY,reps=REPS,cache_mib=128,tables=tables,builds=builds,trials=trials)


if __name__=="__main__":
    with Path(sys.argv[2]).open("x") as f:
        print(json.dumps(measure(Path(sys.argv[1])),separators=(",",":"),allow_nan=False),file=f)

"""One-host, within-engine cost controls after the specialist decision."""
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import time

from contract import encode, SEED, stamps, digest
import design
import pairs
import run
import worker
from evidence import must

CASES=("admin","boxes")
BUDGETS=(1,4)
ROUNDS=13
SHIFT=12
SOURCES=("tiff","array","outside")
STEPS={"direct":SOURCES,"construct":SOURCES,"reuse":("tiff","array","open")}


def order(name,cpu,rep):
    sequence=[(op,k) for op,inputs in STEPS.items() for k in inputs]
    random.Random(f"{SEED}/factors/{name}/{cpu}/{rep}").shuffle(sequence)
    return sequence


def process(root,name,cpu):
    import numpy as np
    import rasterio
    import geopandas as gp
    import skarve
    args=pairs.init(root)
    src=pairs.standard_inputs(args,"primary",name)
    check=src.checks["all"]
    bounds=gp.read_file(src.zones).total_bounds.tolist()
    with rasterio.open(src.src) as ds:
        arr=ds.read(1)
        transform=ds.transform.to_gdal()
        nodata=ds.nodata
        raster=list(ds.bounds)
        must(ds.crs.to_epsg()==4326 and src.crs=="EPSG:4326" and arr.dtype.name=="float32"
             and ds.scales==(1.,) and ds.offsets==(0.,) and nodata==-99999 and
             raster[1]+SHIFT>bounds[3] and raster[3]+SHIFT<90 and
             np.array_equal(ds.read_masks(1)>0,arr!=nodata),"Unexpected scalar or affine contract")
    shifted=(*transform[:3],transform[3]+SHIFT,*transform[4:])
    inputs={"tiff":src.src,"array":arr,"outside":arr}
    options={"tiff":{},"open":{},"array":dict(transform=transform,raster_crs=src.crs),
             "outside":dict(transform=shifted,raster_crs=src.crs)}
    data=dict(case=name,cpus=cpu,zones=run.sha(src.zones),geometry=src.geometry,source=run.sha(src.src),
              reference=src.reference,array=digest(arr.tobytes()),shape=list(arr.shape),dtype=src.dtype,
              nodata=nodata,transform=transform,shifted=shifted,bounds=bounds,raster=raster,
              assigned=sorted(os.sched_getaffinity(0)),trials=[])
    named=dict(threads=cpu,include=["zone_id"])
    render=dict(threads=cpu,output="records")
    begin=time.perf_counter_ns()
    resident=skarve.prepare_zones(src.zones,src.src,**named)
    data["setup_ns"]=time.perf_counter_ns()-begin
    with resident:
        begin=time.perf_counter_ns()
        owned=resident.engine.infuse(src.src)
        data["open_ns"]=time.perf_counter_ns()-begin
        with owned:
            inputs["open"]=owned
            for rep in range(ROUNDS+1):
                for i,(op,k) in enumerate(order(name,cpu,rep)):
                    row=dict(rep=rep,position=i,op=op,source=k)
                    data["trials"].append(row)
                    target=inputs[k]
                    opts=options[k]
                    missing={"nodata":[nodata]} if k in ("array","outside") else {}
                    try:
                        t0=time.process_time_ns()
                        start=time.perf_counter_ns()
                        if op=="direct":
                            table=skarve.zonal_stats(src.zones,target,["sum"],include=["zone_id"],
                                                     **render,**opts,**missing)
                        elif op=="construct":
                            plan=skarve.prepare_zones(src.zones,target,**named,**opts)
                            row["setup_ns"]=time.perf_counter_ns()-start
                            with plan:
                                table=plan.zonal_stats(target,["sum"],**render,**opts,**missing)
                                row.update(native_ms=plan.build_ms,retained=plan.retained_bytes,touching=plan.touching)
                        else:
                            table=resident.zonal_stats(target,["sum"],**render,**opts,**missing)
                        ids,cols=worker.extract_columns(table,["sum"])
                        row.update(ns=time.perf_counter_ns()-start,cpu_ns=time.process_time_ns()-t0)
                        if k=="outside":
                            valid=(ids==check.keys and len(cols[0])==len(ids) and
                                   all(v is None or v==0 for v in cols[0]) and row.get("touching",0)==0)
                            row.update(valid=valid,slots=len(ids),nonzero=sum(v not in (0,None) for v in cols[0]),
                                       answer_sha256=digest([ids,cols]))
                        else:
                            row.update(check.check(dict(ids=ids,columns=cols)))
                    except Exception as exc:
                        row.update(valid=False,error=type(exc).__name__,reason=run.safe(exc,args))
    data.update(observed=run.worker_cpus(os.getpid()),
                mapped=any(line.endswith(" "+str(args.library.resolve()))
                           for line in Path("/proc/self/maps").read_text().splitlines()),
                open_after=worker.kept_open(dict(zones=str(src.zones),raster=str(src.src))))
    return data


def execute(root):
    cpus=sorted(os.sched_getaffinity(0))
    must(len(cpus)==4,"Wrong host")
    result=stamps(root,("factors.py","FACTORS.md",*pairs.FILES))
    result["observations"]=[]
    for name in CASES:
        for cpu in BUDGETS:
            run.select_cpus(cpus,cpu)
            trial=subprocess.run([sys.executable,"-B",__file__,"--child",str(root),name,str(cpu)],
                                 check=True,text=True,stdout=subprocess.PIPE)
            result["observations"].append(json.loads(trial.stdout))
    run.select_cpus(cpus,4)
    return result


if __name__=="__main__":
    if sys.argv[1]=="--child":
        print(encode(process(Path(sys.argv[2]),sys.argv[3],int(sys.argv[4]))))
    else:
        root,dest=map(Path,sys.argv[1:])
        dest.write_text(encode(execute(root))+"\n")

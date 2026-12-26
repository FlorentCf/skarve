"""Build the dense center-label grid, then check every pixel against independent GEOS."""
from __future__ import annotations

import argparse
import datetime
import json
import os
from pathlib import Path
import subprocess
import sys
import time

from agreement import CASES, MANIFEST, REG, ROOT
from run import emit, sha
from worker import counters, peak_mib


def rasterize(zones,shape,transform):
    import pyogrio
    import rasterio.features
    layer = pyogrio.read_dataframe(zones,columns=["zone_id"])
    if len(layer)>65535 or not layer.zone_id.is_unique:
        raise ValueError("This adapter needs at most 65535 distinct zones")
    data = rasterio.features.rasterize(zip(layer.geometry,range(1,len(layer)+1)),out_shape=shape,
                                       transform=transform,dtype="uint16")
    return layer.zone_id.tolist(),data


def build(work, name, reference, dest):
    import geopandas
    import numpy as np
    import rasterio
    import rasterio.features
    import pyogrio
    raster = work/MANIFEST["rasters"][CASES[name]["raster"]]["path"]
    zones = work/"zones"/(name+".gpkg")
    before = counters()
    cpu,start = time.process_time_ns(), time.perf_counter_ns()
    with rasterio.open(raster) as src:
        ids,labels = rasterize(zones,src.shape,src.transform)
        with rasterio.open(dest,"w",driver="GTiff",height=src.height,width=src.width,
                           count=1,dtype="uint16",transform=src.transform,crs=src.crs,nodata=0) as layer:
            layer.write(labels,1)
    sidecar = dest.with_suffix(".json")
    sidecar.write_text(json.dumps(ids,separators=(",",":"))+"\n")
    elapsed = (time.perf_counter_ns()-start)*1e-6
    used = (time.process_time_ns()-cpu)*1e-6
    after = counters()
    peak = peak_mib()
    with rasterio.open(dest) as layer:
        if not np.array_equal(layer.read(1),np.load(reference/f"{name}.npy",allow_pickle=False)):
            raise ValueError("Center-label map differs from independent center intersections")
    if json.loads(sidecar.read_text()) != list(json.loads((reference/f"{name}.json").read_text())):
        raise ValueError("Wrong ID order")
    row = dict(status="ok",ms=elapsed,cpu_ms=used,rss_mib=peak,bytes=dest.stat().st_size+sidecar.stat().st_size,
               original=zones.stat().st_size,sha256=sha(dest),meta_sha256=sha(sidecar))
    for k,out in {"rchar":"logical_read","read_bytes":"physical_read","write_bytes":"physical_write"}.items():
        row[out]=after[k]-before[k] if k in before and k in after else None
    print(json.dumps(row,allow_nan=False))


def prepare(args):
    from run import check_case
    args.reference = args.reference/"center"
    for name in REG["secondary"]["cases"]["label_map"]:
        check_case(args,name)
    ids = sorted(os.sched_getaffinity(0))
    if args.cpus>len(ids) or args.cpus<1:
        raise ValueError("Unavailable CPU count")
    os.sched_setaffinity(0,ids[:args.cpus])
    args.out.mkdir(exist_ok=True,parents=True)
    args.labels.mkdir(exist_ok=True,parents=True)
    with (args.out/"host.json").open("x") as info:
        print(json.dumps(dict(program=sha(__file__),holdout=sha(ROOT/"holdout.json"),cpu_ids=ids,
                              cpus=[args.cpus],started=datetime.datetime.now(datetime.timezone.utc).isoformat()),
                         indent=2),file=info)
    with (args.out/"builds.jsonl").open("x") as stream:
        for name in REG["secondary"]["cases"]["label_map"]:
            for i in range(1,REG["secondary"]["compile_reps"]+1):
                dest = args.labels/f"{name}-{i}.tif"
                result = subprocess.run([sys.executable,__file__,"build",args.work,name,args.reference,dest],
                                        capture_output=True,text=True,check=True,timeout=180)
                emit(stream,dict(cpus=args.cpus,rep=i,case=name,**json.loads(result.stdout)))


if __name__=="__main__":
    if sys.argv[1:2]==["build"]:
        build(Path(sys.argv[2]),sys.argv[3],Path(sys.argv[4]),Path(sys.argv[5]))
    else:
        p = argparse.ArgumentParser(description=__doc__)
        for key in ("work","reference","out","labels"):
            p.add_argument("--"+key,type=lambda x:Path(x).resolve(),required=True)
        p.add_argument("--cpus",type=int,default=4)
        prepare(p.parse_args())

"""Build a summed-area table for rectangles, or row prefixes for the polygon integral."""
from __future__ import annotations

import argparse
from contextlib import nullcontext
import datetime
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

import numpy as np
import pyogrio
import rasterio
import shapely as sh

from agreement import MANIFEST, REG, ROOT
from run import emit, sha
from worker import counters, peak_mib


def prefix(values):
    """Prefix at pixel corners. NoData contributes zero to a sum."""
    a = np.ma.getdata(values)
    dst = np.zeros((a.shape[0]+1,a.shape[1]+1),dtype=np.float64)
    inner = dst[1:,1:]
    inner[:] = np.where(np.ma.getmaskarray(values),0,a)
    if not np.isfinite(inner).all():
        raise ValueError("Nonfinite unmasked input")
    np.cumsum(inner,axis=1,out=inner)
    np.cumsum(inner,axis=0,out=inner)
    return dst


def at(table, u, v):
    """Bilinear interpolation of the *integral* includes exact fractions of edge cells."""
    h,w = table.shape
    x,y = np.clip(u,0,w-1),np.clip(v,0,h-1)
    i,j = np.minimum(x.astype(int),w-2),np.minimum(y.astype(int),h-2)
    a,b = x-i,y-j
    top = table[j,i]*(1-a)+table[j,i+1]*a
    bottom = table[j+1,i]*(1-a)+table[j+1,i+1]*a
    return top*(1-b)+bottom*b


def sums(table, affine, rects):
    if affine.b or affine.d or affine.a <= 0 or affine.e >= 0:
        raise ValueError("Only north-up unrotated grids")
    x0,y0,x1,y1 = rects.T
    left,top = ~affine @ (x0,y1)
    right,bottom = ~affine @ (x1,y0)
    return ((at(table,right,bottom)-at(table,left,bottom))
            -(at(table,right,top)-at(table,left,top)))


def polygons(path):
    meta,_,wkb,values = pyogrio.raw.read(path,columns=["zone_id"])
    geom = sh.from_wkb(wkb)
    bounds = sh.bounds(geom)
    if not (sh.is_valid(geom).all() and sh.equals(geom,sh.box(*bounds.T)).all()):
        raise ValueError("Unsupported non-rectangular geometry")
    return meta["crs"],values[0].tolist(),bounds


def read(path,transform=prefix):
    with rasterio.open(path) as src:
        if src.count != 1:
            raise ValueError("Single-band sum only")
        return src.crs.to_string(),src.transform,transform(src.read(1,masked=True))


def load_table(path):
    meta = json.loads(path.with_suffix(".json").read_bytes())
    return meta["crs"],rasterio.Affine(*meta["affine"]),np.load(path,mmap_mode="r",allow_pickle=False)


def numpy_api(cfg):
    name = cfg["engine"]
    read_table = load_table if name=="numpy-integral" else read
    path = Path(cfg["raster"])

    def run():
        crs,affine,table = read_table(path)
        vcrs,ids,rects = polygons(cfg["zones"])
        if crs != vcrs:
            raise ValueError("Grid and rectangles must have identical CRS")
        result = sums(table,affine,rects)
        return ids,[result.tolist()],[]

    return run


def build(src,dst,transform=prefix):
    meta = dst.with_suffix(".json")
    before = counters()
    cpu,start = time.process_time_ns(), time.perf_counter_ns()
    crs,affine,table = read(src,transform)
    np.save(dst,table,allow_pickle=False)
    meta.write_text(json.dumps(dict(crs=crs,affine=list(affine)[:6]))+"\n")
    elapsed = (time.perf_counter_ns()-start)*1e-6
    used = (time.process_time_ns()-cpu)*1e-6
    after = counters()
    peak = peak_mib()
    grid,transform,copy = load_table(dst)
    if (crs,affine)!=(grid,transform) or not np.array_equal(table,copy):
        raise ValueError("Index round trip")
    data = dict(status="ok",ms=elapsed,cpu_ms=used,rss_mib=peak,bytes=dst.stat().st_size+meta.stat().st_size,
                original=src.stat().st_size,sha256=sha(dst),meta_sha256=sha(meta))
    for k,out in {"rchar":"logical_read","read_bytes":"physical_read","write_bytes":"physical_write"}.items():
        data[out]=after[k]-before[k] if k in before and k in after else None
    print(json.dumps(data,allow_nan=False))


def prepare(args):
    grids = ["pop.tif","rwanda_pop.tif","night.tif"] if args.row_prefix else ["night.tif"]
    if args.rasters:
        if not args.row_prefix or len(set(args.rasters))!=len(args.rasters):
            raise ValueError("Only distinct row-prefix sources can be selected")
        grids = args.rasters
    mode = "rows" if args.row_prefix else "build"
    for name in grids:
        record = MANIFEST["rasters"][name]
        if sha(args.work/record["path"])!=record["sha256"]:
            raise ValueError("Unexpected grid")
    args.out.mkdir(exist_ok=True,parents=True)
    ids = sorted(os.sched_getaffinity(0))
    with (args.out/"host.json").open("x") as info:
        print(json.dumps(dict(holdout=sha(ROOT/"holdout.json"),cpu_ids=ids,cpus=args.cpus,
                              started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                              numpy=np.__version__,program=sha(__file__),mode=mode,grids=grids,
                              prefix_program=sha(ROOT/"boundary_sum.py") if args.row_prefix else None),
                         indent=2),file=info)
    with (args.out/"builds.jsonl").open("x") as stream:
        for n in args.cpus:
            if n>len(ids) or n<1:
                raise ValueError("Unavailable CPU count")
            os.sched_setaffinity(0,ids[:n])
            directory = args.index/str(n)
            directory.mkdir(exist_ok=True,parents=True)
            for name in grids:
                source = args.work/MANIFEST["rasters"][name]["path"]
                for i in range(1,REG["secondary"]["compile_reps"]+1):
                    # The country grids can each be hundreds of MiB. Keep every
                    # receipt and only the verified third file, like build_index.
                    scratch = args.rasters and i<REG["secondary"]["compile_reps"]
                    with (tempfile.TemporaryDirectory(dir=directory) if scratch else nullcontext(directory)) as parent:
                        dest = Path(parent)/f"{source.stem}-{i}.npy"
                        if dest.exists() or dest.with_suffix(".json").exists():
                            raise FileExistsError(dest)
                        result = subprocess.run([sys.executable,__file__,mode,source,dest],
                                                capture_output=True,text=True,check=True,timeout=180)
                        emit(stream,dict(cpus=n,rep=i,raster=name,**json.loads(result.stdout)))


if __name__=="__main__":
    if sys.argv[1:2]==["build"]:
        build(Path(sys.argv[2]),Path(sys.argv[3]))
    elif sys.argv[1:2]==["rows"]:
        from boundary_sum import row_prefix
        build(Path(sys.argv[2]),Path(sys.argv[3]),row_prefix)
    else:
        parser=argparse.ArgumentParser(description=__doc__)
        for key in ("work","out","index"):
            parser.add_argument("--"+key,type=lambda p:Path(p).resolve(),required=True)
        parser.add_argument("--cpus",type=int,nargs="+",default=[1,4])
        parser.add_argument("--row-prefix", action="store_true")
        parser.add_argument("--rasters", nargs="+", choices=list(MANIFEST["rasters"]))
        prepare(parser.parse_args())

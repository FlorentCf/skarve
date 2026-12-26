"""Lossless Zarr presentations of one locked population raster.

Conversion is common to all methods in a layout, measured separately. No SKV
created from another input gets a free ride into a Zarr-only comparison.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import random
import time

from agreement import MANIFEST, REG, ROOT

LAYOUTS = {"v2":(2,False),"v3":(3,False),"shard":(3,True)}
SOURCE = MANIFEST["rasters"]["pop.tif"]
READERS = ("skarve","terrio","gdal-feature","gdal-raster","exact-feature","exact-raster")
ARRAYS = ("skarve-xarray","skarve-dask","xarray-feature","xarray-raster","dask-feature","dask-raster")


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f,"sha256").hexdigest()


def inventory(root):
    root = Path(root)
    files = [p for p in sorted(root.rglob("*")) if p.is_file()]
    if not files:
        raise ValueError("Empty Zarr store")
    rows = [(str(p.relative_to(root)),p.stat().st_size,sha(p)) for p in files]
    return dict(sha256=hashlib.sha256(json.dumps(rows).encode()).hexdigest(),
                bytes=sum(row[1] for row in rows), files=len(files))


def convert(src,root,fmt,shard):
    import numpy as np
    import numcodecs
    import zarr
    t,c = src.transform,src.crs
    a = src.read(1)
    group = zarr.open_group(root,mode="w-",zarr_format=fmt)
    options = dict(compressors=[zarr.codecs.ZstdCodec(level=3)]) if fmt==3 else dict(compressor=numcodecs.Zstd(level=3))

    def create(name,values,dims,chunks,attrs,**extra):
        coords = dict(dimension_names=dims) if fmt==3 else {}
        array = group.create_array(name,shape=values.shape,dtype=values.dtype,chunks=chunks,
                                   attributes=dict(attrs,_ARRAY_DIMENSIONS=dims),**options,**coords,**extra)
        array[:] = values

    attrs = dict(crs=c.to_string(),_CRS=dict(wkt=c.to_wkt()),GeoTransform=" ".join(map(str,t.to_gdal())),
                 missing_value=src.nodata)
    attrs.update({"proj:transform":list(t)[:6],"proj:epsg":c.to_epsg()})
    create("data",a,["y","x"],(128,128),attrs,shards=(512,512) if shard else None,fill_value=src.nodata)
    for n,start,step,count,standard,unit in (("x",t.c,t.a,src.width,"longitude","degrees_east"),
                                          ("y",t.f,t.e,src.height,"latitude","degrees_north")):
        values = start+(np.arange(count)+.5)*step
        create(n,values,[n],(count,),dict(units=unit,standard_name=standard,axis=n.upper()),fill_value=None)
    # Also keep all individual metadata keys for clients without this optimization.
    zarr.consolidate_metadata(root,zarr_format=fmt)


def verify(src,path,layout):
    import numpy as np
    import zarr
    fmt,shard = LAYOUTS[layout]
    group = zarr.open_group(path,mode="r",zarr_format=fmt,use_consolidated=False)
    t = src.transform
    original = src.read(1)
    for reader in [group,zarr.open_group(path,mode="r",zarr_format=fmt,use_consolidated=True)]:
        data = reader["data"]
        if not (data.chunks==(128,128) and data.shards==((512,512) if shard else None)
                and data.fill_value==data.attrs["missing_value"]==src.nodata
                and data.attrs["crs"]==src.crs.to_string() and data.attrs["_CRS"]["wkt"]==src.crs.to_wkt()
                and data.attrs["proj:transform"]==list(t)[:6] and data.attrs["proj:epsg"]==src.crs.to_epsg()
                and [float(x) for x in data.attrs["GeoTransform"].split()]==list(t.to_gdal())):
            raise ValueError("Different metadata, chunk grid or fill")
        reread = data[:]
        if (reread.dtype!=original.dtype or not np.array_equal(reread,original)
                or not np.array_equal(src.read_masks(1)>0,reread!=src.nodata)
                or not np.array_equal(reader["x"][:],t.c+(np.arange(src.width)+.5)*t.a)
                or not np.array_equal(reader["y"][:],t.f+(np.arange(src.height)+.5)*t.e)):
            raise ValueError("Different grid, pixels or valid mask")
    return inventory(path)


def location(base,key,n=REG["secondary"]["compile_reps"]):
    return base/f"trial-{n}"/f"{key}.zarr"


def build(args):
    import numcodecs, rasterio, zarr
    source = args.work/SOURCE["path"]
    if sha(source)!=SOURCE["sha256"]:
        raise ValueError("Not the locked TIFF")
    ids = sorted(os.sched_getaffinity(0))
    if not 0<args.cpus<=len(ids):
        raise ValueError("Unknown budget")
    os.sched_setaffinity(0,ids[:args.cpus])
    args.output.mkdir(parents=True,exist_ok=False)
    meta = dict(source=SOURCE["sha256"],cpus=args.cpus,cpu_ids=ids,zarr=zarr.__version__,
                numcodecs=numcodecs.__version__,rasterio=rasterio.__version__,
                scripts={"zarr_store.py":sha(Path(__file__)),"agreement.py":sha(ROOT/"agreement.py")})
    (args.output/"host.json").write_text(json.dumps(meta,indent=2)+"\n")
    with (args.output/"builds.jsonl").open("x") as stream:
        for i in range(1,1+REG["secondary"]["compile_reps"]):
            order=list(LAYOUTS)
            random.Random(f"{REG['seed']}/arrays/{i}").shuffle(order)
            for k,layout in enumerate(order):
                path=location(args.store,layout,i)
                path.parent.mkdir(parents=True,exist_ok=True)
                cpu = time.process_time_ns()
                start = time.perf_counter_ns()
                with rasterio.open(source) as src:
                    convert(src,path,*LAYOUTS[layout])
                wall = (time.perf_counter_ns()-start)/1e6
                used = (time.process_time_ns()-cpu)/1e6
                with rasterio.open(source) as src:
                    info = verify(src,path,layout)
                record = dict(rep=i,order=k,layout=layout,ms=wall,cpu_ms=used,cpus=args.cpus,**info)
                print(json.dumps(record),file=stream,flush=True)
                print(record)


def array_api(config):
    """The same consolidated xarray source for both downstream reducers."""
    import dask
    import rioxarray  # noqa: F401   registers the accessor
    import xarray as xr
    key = config["engine"]
    use_dask = "dask" in key
    if use_dask:
        dask.config.set(num_workers=config["cpus"],scheduler="threads")
    if key.startswith("skarve"):
        import skarve
    else:
        import exactextract
        import geopandas as gpd
    version = LAYOUTS[config["layout"]][0]

    def run():
        with xr.open_zarr(config["raster"],zarr_format=version,consolidated=True,
                          mask_and_scale=False,chunks={} if use_dask else None) as ds:
            array = ds["data"]
            array.rio.write_crs(array.attrs["crs"],inplace=True)
            if key.startswith("skarve"):
                result = skarve.zonal_stats(config["zones"],array,["sum"],output="records",
                                            include=["zone_id"],threads=config["cpus"])
            else:
                strategy = key.split("-")[1]+"-sequential"
                features = exactextract.exact_extract(array,gpd.read_file(config["zones"]),["sum"],
                                                       include_cols=["zone_id"],strategy=strategy)
                result = [f["properties"] for f in features]
            return [str(r["zone_id"]) for r in result],[[r["sum"] for r in result]], []
    return run

def preparation(folder,meta):
    """Match the exact store read in the timed series to the last verified copy."""
    from statistics import median
    from agreement import finite_number
    from evidence import read_json, rows, must
    info = read_json(folder/"host.json")
    must(info["source"]==SOURCE["sha256"] and info["cpu_ids"]==meta["cpu_ids"] and
         meta["cpus"]==[info["cpus"]],"Different store build host or budget")
    records = list(rows(folder/"builds.jsonl"))
    n = REG["secondary"]["compile_reps"]
    must(len(records)==n*len(LAYOUTS),"Incomplete Zarr builds")
    group = []
    for i in range(1,n+1):
        order=list(LAYOUTS)
        random.Random(f"{REG['seed']}/arrays/{i}").shuffle(order)
        for k,layout in enumerate(order):
            row=records[(i-1)*len(order)+k]
            must((row["rep"],row["order"],row["layout"],row["cpus"])==(i,k,layout,info["cpus"]),
                 "Unscheduled Zarr build")
            must(all(finite_number(row[key]) and row[key]>0 for key in ("bytes","files","ms","cpu_ms")),
                 "Missing conversion price")
            if layout==meta["layout"]:
                group.append(row)
    must(len(group)==n and all(meta["store"]=={k:r[k] for k in ("bytes","files","sha256")} for r in group),
         "Store changed between builds or inputs")
    return dict(**meta["store"],layout=meta["layout"],ms=median(r["ms"] for r in group),
                original=SOURCE["bytes"],repetitions=n)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("work","store","output"):
        p.add_argument("--"+name,type=Path,required=True)
    p.add_argument("--cpus",type=int,required=True)
    build(p.parse_args())

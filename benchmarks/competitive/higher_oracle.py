"""Independent GEOS and full-precision summation references for extra metric bundles."""
from __future__ import annotations

import argparse
import hashlib
import json
import math
from pathlib import Path
import time

import numpy as np
import rasterio
import shapely as sh

from agreement import CASES, MANIFEST
from higher import CODES, DESIGN
from oracle import coverage


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream,"sha256").hexdigest()


def source(work,name):
    info = MANIFEST["rasters"][name]
    path = work/info["path"]
    if digest(path) != info["sha256"]:
        raise ValueError(f"{name} changed")
    return path


def make_weight(work,folder):
    night = source(work,"night.tif")
    buildings = source(work,"buildings.tif")
    output = folder/"weights.tif"
    cpu, start = time.process_time_ns(), time.perf_counter_ns()
    with rasterio.open(night) as grid, rasterio.open(buildings) as src:
        a,b = grid.transform,src.transform
        offset = [(a.c-b.c)/a.a,(a.f-b.f)/a.e]
        if (grid.shape != src.shape or grid.count!=1 or src.count!=1 or grid.crs != src.crs
                or a.b or a.d or (a.a,a.b,a.d,a.e)!=(b.a,b.b,b.d,b.e)
                or max(map(abs,offset))>=1e-9 or src.dtypes != ("float32",)):
            raise ValueError("Weight source has a different grid")
        raw = src.read(1,masked=True)
        weights = raw.filled(0)
        if not np.isfinite(weights).all() or weights.min()<0:
            raise ValueError("Bad auxiliary weight")
        with rasterio.open(output,"w",driver="GTiff",width=grid.width,height=grid.height,
                           count=1,dtype="float32",crs=grid.crs,transform=a,tiled=True,
                           blockxsize=256,blockysize=256,compress="deflate",num_threads=1) as out:
            out.write(weights,1)
    elapsed, used = time.perf_counter_ns()-start, time.process_time_ns()-cpu
    with rasterio.open(output) as final:
        if (final.crs!=grid.crs or final.transform!=a or final.nodata is not None
                or not np.array_equal(final.read(1),weights)):
            raise ValueError("Weight conversion changed a cell or its grid")
    receipt = dict(sha256=digest(output),bytes=output.stat().st_size,origin_delta_px=offset,
                   masked=int(np.ma.getmaskarray(raw).sum()),positive=int((weights>0).sum()))
    return dict(file=receipt,ms=elapsed*1e-6,cpu_ms=used*1e-6)


def aggregate(values, areas, profile, auxiliary=None):
    if (areas.shape!=values.shape or not np.isfinite(areas).all() or np.any(areas<0)
            or np.any(areas>1)):
        raise ValueError("Invalid coverage")
    keep = ~np.ma.getmaskarray(values) & (areas>0)
    if profile=="weighted":
        if (auxiliary is None or auxiliary.shape!=areas.shape or not np.isfinite(auxiliary).all()
                or np.any(auxiliary<0)):
            raise ValueError("Missing or invalid weights")
        areas = areas*auxiliary
        keep &= areas>0
    x = np.ma.getdata(values)[keep].astype("float64")
    if not np.isfinite(x).all():
        raise ValueError("Nonfinite sample")
    w = areas[keep].astype("float64")
    mass = math.fsum(w)
    total = math.fsum(w*x)
    mean = total/mass if mass else None
    if profile=="weighted":
        return dict(count=mass,weighted_sum=total,weighted_mean=mean)
    if profile=="moments":
        variance = math.fsum(w*(x-mean)**2)/mass if mass else None
        return dict(count=mass,mean=mean,variance=variance,
                    stdev=math.sqrt(variance) if mass else None)
    if profile not in ("classes","shares") or not mass or not set(np.unique(x)) <= set(CODES):
        raise ValueError("Unexpected empty polygon, code or profile")
    histogram = {int(c):math.fsum(w[x==c]) for c in np.unique(x)}
    if profile=="shares":
        return dict(count=mass,**{f"frac_{c}":histogram.get(c,0)/mass for c in CODES})
    largest = max(histogram,key=histogram.get)
    smallest = min(histogram,key=histogram.get)
    for code in (largest,smallest):
        if any(math.isclose(v,histogram[code],rel_tol=1e-10,abs_tol=1e-12)
               for k,v in histogram.items() if k!=code):
            raise ValueError("Ambiguous class identity")
    return dict(count=mass,majority=largest,minority=smallest,variety=len(histogram))


def measure(ds, geom, profile, weight):
    a = ds.transform
    if a.b or a.d or a.e>=0 or a.a<=0:
        raise ValueError("Expected a north-up grid")
    pixel = sh.transform(geom,lambda xy:(xy-(a.c,a.f))/(a.a,a.e))
    window, w = coverage(pixel,ds.width,ds.height)
    if window is None:
        empty = np.array([])
        return [aggregate(empty,empty,profile,empty) for _ in range(ds.count)]
    data = ds.read(masked=True,window=window)
    y,x = window.toslices()
    mask = weight[y,x] if profile=="weighted" else None
    return [aggregate(band,w,profile,mask) for band in data]


def run(work, output, receipt):
    (output/"ref").mkdir(parents=True,exist_ok=True)
    file = make_weight(work,output)["file"]
    # Re-read the original weights for the reference. Never use a competitor's converted file.
    with rasterio.open(source(work,"buildings.tif")) as src:
        weights = src.read(1,masked=True).filled(0).astype("float64")
    cases = {}
    for name,spec in DESIGN.items():
        geojson = work/"zones"/(spec["source"]+".geojson")
        if digest(geojson) != CASES[spec["source"]]["geojson_sha256"]:
            raise ValueError("Different geometry")
        rows = {}
        with rasterio.open(source(work,spec["raster"])) as grid:
            if spec["profile"]=="shares" and set(np.unique(grid.read(1)))!=set(CODES):
                raise ValueError("Class universe changed")
            for f in json.loads(geojson.read_bytes())["features"]:
                zone = f["properties"]["zone_id"]
                if zone in rows:
                    raise ValueError("Duplicate zone")
                rows[zone] = measure(grid,sh.geometry.shape(f["geometry"]),spec["profile"],weights)
        if len(rows)!=spec["count"]:
            raise ValueError("Different zone count")
        path = output/"ref"/(name+".json")
        path.write_text(json.dumps(rows,allow_nan=False,separators=(",",":"))+"\n")
        empty = sum(not b["count"] for row in rows.values() for b in row)
        cases[name] = dict(sha256=digest(path),empty=empty,slots=spec["count"]*spec["width"])
        print(name,len(rows),empty,cases[name]["sha256"],flush=True)
    receipt.write_text(json.dumps(dict(design=DESIGN,weight=file,cases=cases),
                                  ensure_ascii=False,indent=2,allow_nan=False)+"\n")


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("work","out","receipt"):
        p.add_argument("--"+key,type=Path,required=True)
    args = p.parse_args()
    run(args.work,args.out,args.receipt)

"""Independent GEOS footprint and center checks for the two label-map workloads."""
from __future__ import annotations

import argparse
import json
import math
from pathlib import Path

import numpy as np
import rasterio
import shapely

from agreement import CASES, MANIFEST
from run import sha


def footprint(geom,shape,touched=False):
    """The geometry is in continuous pixel coordinates. Count a closed-set touch."""
    left,top,right,bottom = geom.bounds
    y0,x0 = max(0,math.floor(top)-1),max(0,math.floor(left)-1)
    y1,x1 = min(shape[0],math.ceil(bottom)+1),min(shape[1],math.ceil(right)+1)
    if x0>=x1 or y0>=y1:
        return (np.empty(0,dtype=int),)*2
    y,x = np.mgrid[y0:y1,x0:x1]
    shapely.prepare(geom)
    if touched:
        included = shapely.intersects(geom,shapely.box(x,y,x+1,y+1))
    else:
        included = shapely.contains_xy(geom,x+.5,y+.5)
        if not np.array_equal(included,shapely.intersects_xy(geom,x+.5,y+.5)):
            raise ValueError("A center is on a boundary, so an explicit tie rule is required")
    return y[included],x[included]


def reference(work,name,out,fractional=None):
    info = CASES[name]
    source = MANIFEST["rasters"][info["raster"]]
    grid = work/source["path"]
    vector = work/"zones"/f"{name}.geojson"
    if sha(vector)!=info["geojson_sha256"] or sha(grid)!=source["sha256"]:
        raise ValueError("Different input")
    features = json.loads(vector.read_text())["features"]
    with rasterio.open(grid) as src:
        affine = ~src.transform
        data = src.read(1,masked=True)
    mask = np.ma.getmaskarray(data)
    for rule in ("center","touch"):
        labels = np.zeros(data.shape,dtype=np.int32)
        result = {}
        repeats = 0
        for i,f in enumerate(features,1):
            geom = shapely.geometry.shape(f["geometry"])
            xy = shapely.transform(geom,lambda p:p*np.array([affine.a,affine.e])+[affine.c,affine.f])
            y,x = footprint(xy,data.shape,touched=rule=="touch")
            repeats += int(np.count_nonzero(labels[y,x]))
            labels[y,x] = i
            k = f["properties"]["zone_id"]
            array = data.data[y,x][~mask[y,x]]
            result[k] = [dict(count=len(array),sum=math.fsum(array))]
        dest = out/rule
        dest.mkdir(exist_ok=True,parents=True)
        if repeats and rule=="center":
            raise ValueError(f"{name} requires more than one label at a pixel center")
        if rule=="center":
            np.save(dest/f"{name}.npy",labels,allow_pickle=False)
        path = dest/f"{name}.json"
        with path.open("x") as stream:
            print(json.dumps(result,separators=(",",":"),allow_nan=False),file=stream)
        print(name,rule,len(result),sum(v[0]["count"]==0 for v in result.values()),"overlap",repeats,sha(path),flush=True)
    if fractional:
        hybrid(out,fractional,name)


def hybrid(out,fractional,name):
    centers = json.loads((out/"center"/f"{name}.json").read_bytes())
    whole = json.loads((fractional/f"{name}.json").read_bytes())
    if list(centers)!=list(whole):
        raise ValueError("Mismatched geometry sets")
    result = {k:whole[k] if center[0]["count"]<=1 else center for k,center in centers.items()}
    folder = out/"hybrid"
    folder.mkdir(exist_ok=True,parents=True)
    with (folder/f"{name}.json").open("x") as f:
        print(json.dumps(result,separators=(",",":"),allow_nan=False),file=f)


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--out",type=Path,required=True)
    p.add_argument("--work",type=Path,required=True)
    p.add_argument("--fractional",type=Path)
    args = p.parse_args()
    for case in ("boxes","hex"):
        reference(args.work,case,args.out,args.fractional)

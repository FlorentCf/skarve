"""Audit tiny contacts in the published 10,000- and million-zone examples.

Read the actual GeoPackage coordinates. Screen every polygon against the GDAL
3.13.4 inward envelope tolerance, then clip every candidate against its cells
with rational arithmetic on the original binary64 coordinates.
"""
from __future__ import annotations

import argparse
from fractions import Fraction as F
import hashlib
import json
import math
from pathlib import Path

from agreement import ROOT
from evidence import must, read_json
from million import SIZES
from run import sha


def clip(ring, axis, bound, direction):
    if not ring:
        return []
    out = []
    a = ring[-1]
    for b in ring:
        inside = (b[axis]-bound)*direction >= 0
        if inside != ((a[axis]-bound)*direction >= 0):
            t = (bound-a[axis]) / (b[axis]-a[axis])
            out.append(tuple(x+t*(y-x) for x,y in zip(a,b)))
        if inside:
            out.append(b)
        a = b
    return out


def area(ring):
    return abs(sum(a[0]*b[1]-a[1]*b[0] for a,b in zip(ring,ring[1:]+ring[:1]))) * F(1,2)


def cells(points):
    ring = [((F(x)-500000)/10,(6000000-F(y))/10) for x,y in points]
    x,y = zip(*ring)
    bounds = min(x),min(y),max(x),max(y)
    def window(eps):
        l,t,r,b = bounds
        return [math.floor(l+eps),math.floor(t+eps),math.ceil(r-eps),math.ceil(b-eps)]
    whole,limited = window(0),window(F(1,100000))
    l,t,r,b = whole
    weights = {}
    for j in range(t,b):
        strip = clip(clip(ring,1,j,1),1,j+1,-1)
        for i in range(l,r):
            w = area(clip(clip(strip,0,i,1),0,i+1,-1))
            if w:
                weights[i,j] = w
    must(sum(weights.values())==area(ring) and all(0<w<=1 for w in weights.values()),
         "Exact clipping did not recover the polygon")
    return whole,limited,weights


def aggregate(samples):
    if not samples:
        return [None]*3
    mass = sum(a for a,v in samples)
    total = sum(a*F(v) for a,v in samples)
    return [float(total/mass), min(v for a,v in samples), max(v for a,v in samples)]


def inspect(feature,points,grid,reference):
    import shapely as sh
    whole,limited,weights = cells(points.tolist())
    must(whole!=limited,"Screen did not agree with the exact envelope")
    l,t,r,b = limited
    # Cross-check every candidate extremum with a separate GEOS overlay.
    poly = sh.Polygon(points)
    included,omitted,geos = [],[],[]
    for y in range(whole[1],whole[3]):
        for x in range(whole[0],whole[2]):
            value = float(grid[y,x])
            if value==-9999:
                continue
            left,bottom = 500000+10*x,6000000-10*(y+1)
            w = poly.intersection(sh.box(left,bottom,left+10,bottom+10)).area/100
            if w>0:
                geos.append((w,value))
            a = weights.get((x,y))
            if not a:
                continue
            if l<=x<r and t<=y<b:
                included.append((a,value))
            else:
                omitted.append(dict(column=x,row=y,weight=str(a),fraction=float(a),value=value))
    reduced = aggregate(included)
    expected = aggregate(included+[(F(q["weight"]),q["value"]) for q in omitted])
    def same(observed):
        return observed[1:]==expected[1:] and (observed[0]==expected[0] or
            math.isclose(observed[0],expected[0],rel_tol=1e-10,abs_tol=1e-10))
    ref = [float(x) if math.isfinite(x) else None for x in reference]
    must(same(ref) and same(aggregate(geos)),f"Conflicting independent answers for {feature}")
    changed = [key for j,key in ((1,"min"),(2,"max")) if expected[j]!=reduced[j]]
    return dict(id=feature,whole=whole,cropped=limited,omitted=omitted,
                expected=expected,restricted=reduced,changed=changed)


def screen(features,receipt):
    import numpy as np
    import pyogrio.raw
    import shapely as sh
    digest = hashlib.sha256()
    selected = {}
    start = 0
    with pyogrio.raw.open_arrow(features,columns=["id"],batch_size=16384,use_pyarrow=True) as (meta,reader):
        must(meta["crs"]=="EPSG:32631","Unexpected projection")
        for batch in reader:
            ids = batch["id"].to_numpy()
            geometries = sh.from_wkb(batch[meta["geometry_name"]].to_numpy(zero_copy_only=False))
            must(np.array_equal(ids,np.arange(start,start+len(ids))) and
                 np.all(sh.get_num_coordinates(geometries)==10),"Unexpected IDs or geometry")
            vertices = sh.get_coordinates(geometries).reshape(len(ids),10,2)[:,:9]
            digest.update(vertices.tobytes())
            l,b,r,t = sh.bounds(geometries).T
            left,top = (l-500000.)/10., (6000000.-t)/10.
            right,bottom = (r-500000.)/10., (6000000.-b)/10.
            # A second calculation uses the inverse affine as GDAL does.
            def cut(x,y,u,v):
                return ((np.floor(x+1e-5)>np.floor(x)) | (np.floor(y+1e-5)>np.floor(y)) |
                        (np.ceil(u-1e-5)<np.ceil(u)) | (np.ceil(v-1e-5)<np.ceil(v)))
            mask = cut(left,top,right,bottom)
            must(np.array_equal(mask,cut(-50000.+.1*l,600000.-.1*t,-50000.+.1*r,600000.-.1*b)),
                 "Envelope decision depends on coordinate conversion")
            for j in np.flatnonzero(mask):
                selected[int(ids[j])] = vertices[j].copy()
            start += len(ids)
    must(start==receipt["count"] and digest.hexdigest()==receipt["identity"]["polygons"],
         "Changed polygon set")
    return selected


def audit(work,reference):
    import numpy as np
    import rasterio
    result = {}
    with rasterio.open(work/"raster.tif") as src:
        must(src.crs.to_epsg()==32631 and src.nodata==-9999 and tuple(src.transform)[:6]==
             (10,0,500000,0,-10,6000000),"Changed grid")
        grid = src.read(1)
    digest = hashlib.sha256(grid.tobytes()).hexdigest()
    for name in SIZES:
        m = read_json(ROOT/f"data/scale/{name}.json")
        ref = reference/f"{name}.npy"
        must(digest==m["identity"]["grid"] and sha(ref)==m["reference"],"Different grid or answer key")
        expected = np.load(ref,allow_pickle=False)
        subset = screen(work/f"{name}.gpkg",m)
        details = [inspect(i,v,grid,expected[i]) for i,v in subset.items()]
        result[name] = dict(count=m["count"],grid=digest,polygons=m["identity"]["polygons"],
                            reference=m["reference"],affected=len(details),cases=details)
        print(name,len(details),[(x["id"],x["changed"]) for x in details if x["changed"]])
    return result


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("work","reference","out"):
        p.add_argument("--"+key,type=Path,required=True)
    args = p.parse_args()
    output = audit(args.work,args.reference)
    with args.out.open("x") as stream:
        print(json.dumps(output,indent=2,allow_nan=False),file=stream)

"""Independent, full-table reference for the published small-zone generator.

All zones here are simple nine-vertex polygons on the same square grid. Clip each
against the four half-planes of each candidate unit square, in local pixel
coordinates. Triangulate with signed areas, including for concave results.
A stratified subset also goes through GEOS. No zonal library supplies the oracle.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
from pathlib import Path
import sys

import numpy as np
from numba import njit

from agreement import ROOT
from run import sha


@njit(cache=True)
def clip(previous, result, n, axis, bound, sign):
    """Sutherland–Hodgman on a single half-plane. No coordinate epsilon."""
    count = 0
    for i in range(n):
        prior = i-1 if i else n-1
        a, b = previous[prior,axis], previous[i,axis]
        keep_a = (a-bound)*sign >= 0
        keep_b = (b-bound)*sign >= 0
        if keep_a != keep_b:
            j = 1-axis
            result[count,axis] = bound
            result[count,j] = previous[prior,j] + (bound-a)/(b-a)*(previous[i,j]-previous[prior,j])
            count += 1
        if keep_b:
            result[count,0] = previous[i,0]
            result[count,1] = previous[i,1]
            count += 1
    return count


@njit(cache=True)
def compute(grid, points, nodata):
    data = np.full((len(points),3),np.nan)
    smallest = np.full(len(points),np.inf)
    # A pass emits at most two vertices per incoming edge.
    a = np.empty((16*points.shape[1],2),dtype=np.float64)
    b = np.empty_like(a)
    for k in range(len(points)):
        polygon = points[k]
        x0, y0 = math.floor(polygon[:,0].min()), math.floor(polygon[:,1].min())
        x1, y1 = math.ceil(polygon[:,0].max()), math.ceil(polygon[:,1].max())
        mass = total = 0.
        low, high = np.inf, -np.inf
        for y in range(max(y0,0), min(y1,grid.shape[0])):
            for x in range(max(x0,0), min(x1,grid.shape[1])):
                v = float(grid[y,x])
                if v == nodata:
                    continue
                for j in range(len(polygon)):
                    a[j,0] = polygon[j,0]-x
                    a[j,1] = polygon[j,1]-y
                n = clip(a,b,len(polygon),0,0.,1)
                n = clip(b,a,n,0,1.,-1)
                n = clip(a,b,n,1,0.,1)
                n = clip(b,a,n,1,1.,-1)
                if n < 3:
                    continue
                area = 0.
                for j in range(2,n):
                    area += ((a[j-1,0]-a[0,0])*(a[j,1]-a[0,1])
                            -(a[j,0]-a[0,0])*(a[j-1,1]-a[0,1]))
                weight = abs(area)*.5
                if weight > 0.:
                    if weight > 1.000000000001:
                        raise ValueError("Invalid unit area")
                    mass += weight
                    total += v*weight
                    low, high = min(low,v), max(high,v)
                    smallest[k] = min(smallest[k],weight)
        if mass > 0:
            data[k,0], data[k,1], data[k,2] = total/mass, low, high
    return data, smallest


def verify(grid, points, nodata, reference, smallest):
    import shapely as sh
    selected = np.unique(np.concatenate([np.linspace(0,len(points)-1,1024).astype(int),
                                         np.argsort(smallest)[:512],
                                         np.flatnonzero(~np.isfinite(smallest))[:256],
                                         np.flatnonzero(smallest<1e-14)]))
    worst = 0.
    for i in selected:
        polygon = sh.Polygon(points[i])
        if not polygon.is_valid:
            raise ValueError("Invalid polygon")
        l,b,r,t = polygon.bounds
        ys,xs = np.mgrid[max(0,math.floor(b)):min(len(grid),math.ceil(t)),
                         max(0,math.floor(l)):min(grid.shape[1],math.ceil(r))]
        weights = sh.area(sh.intersection(sh.box(xs,ys,xs+1,ys+1),polygon))
        values = grid[ys,xs].astype(np.float64)
        valid = (weights>0)&(values!=nodata)
        if valid.any():
            v,w = values[valid],weights[valid]
            expected = math.fsum(v*w)/math.fsum(w)
            if reference[i,1]!=min(v) or reference[i,2]!=max(v) or not np.isfinite(reference[i,0]):
                raise ValueError(f"Conflicting extrema at {i}")
            worst = max(worst, abs(expected-reference[i,0])/max(abs(expected),1.0))
        elif not np.isnan(reference[i]).all():
            raise ValueError(f"Conflicting empty mask at {i}")
    if worst > 1e-10:
        raise ValueError("Conflicting means")
    return dict(geos_zones=len(selected), geos_max_scaled=float(worst))


def generate(work, name, out):
    import pyogrio
    import rasterio
    import shapely as sh

    sys.path.insert(0,str(ROOT.parent/"many-zones"))
    import compare
    work.mkdir(parents=True,exist_ok=True)
    out.mkdir(parents=True,exist_ok=True)
    count,radius = compare.ZONES[name]
    if radius != 3.5:
        raise ValueError("Expected the small-polygon generator")
    raster, zones = work/"raster.tif", work/f"{name}.gpkg"
    if not raster.exists():
        compare.make_raster(raster)
    if not zones.exists():
        compare.make_zones(zones,count,radius)
    with rasterio.open(raster) as src:
        grid = src.read(1)
        if ((src.width,src.height)!=(10000,10000) or src.crs.to_epsg()!=32631 or src.nodata != -9999
                or tuple(src.transform)[:6]!=(10.,0.,500000.,0.,-10.,6000000.)
                or grid.dtype != np.float32 or not np.isfinite(grid).all()):
            raise ValueError("Unexpected grid")
    meta,_,wkb,values = pyogrio.raw.read(zones,columns=["id"])
    if meta["crs"]!="EPSG:32631" or not np.array_equal(values[0],np.arange(count)):
        raise ValueError("Wrong order, count, IDs or CRS")
    polygons = sh.from_wkb(wkb)
    if (not np.all(sh.get_type_id(polygons)==3) or np.any(sh.get_num_interior_rings(polygons))
            or not np.all(sh.get_num_coordinates(polygons)==10) or not sh.is_valid(polygons).all()):
        raise ValueError("Unexpected polygons")
    coords = sh.get_coordinates(polygons).reshape(count,10,2)[:,:9].copy()
    identity = dict(grid=hashlib.sha256(grid.tobytes()).hexdigest(),
                    polygons=hashlib.sha256(coords.tobytes()).hexdigest())
    del wkb,polygons
    coords[:,:,0] = (coords[:,:,0]-500000.)/10.
    coords[:,:,1] = (6000000.-coords[:,:,1])/10.
    reference, smallest = compute(grid,coords,-9999.)
    checked = verify(grid,coords,-9999.,reference,smallest)
    path = out/f"{name}.npy"
    np.save(path, reference, allow_pickle=False)
    report = dict(oracle=sha(__file__),generator=sha(compare.__file__),count=count, radius=radius,
                  raster=sha(raster), zones=sha(zones), raster_bytes=raster.stat().st_size,
                  zones_bytes=zones.stat().st_size, reference=sha(path), identity=identity, **checked,
                  min_positive_overlap=float(np.min(smallest)),empty=int(np.isnan(reference[:,0]).sum()))
    (out/f"{name}.json").write_text(json.dumps(report,indent=2,allow_nan=False)+"\n")
    print(json.dumps(report,allow_nan=False))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--work",type=Path,required=True)
    p.add_argument("--out",type=Path,required=True)
    p.add_argument("--name",choices=("million","small"),required=True)
    args = p.parse_args()
    generate(args.work,args.name,args.out)

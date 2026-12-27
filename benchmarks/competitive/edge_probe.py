"""Untimed checks of represented geometry, support and cancellation on Float64 grids."""
from __future__ import annotations

import argparse
from fractions import Fraction
import json
import os
from pathlib import Path
import sys
import tempfile

from agreement import Check, FIELDS
from run import ALL, Process, sha

OPS = FIELDS["standard5"]
ENGINES = [*ALL, "terra-latest-grid"]
SIDE, EMPTY = 64, -9999
CRS = "EPSG:3857"
OFFSETS = (0, 4_000_000)
P = 10**16
# Sparse specification. Origin at bottom left, row numbers increasing to the north.
CELLS = {
    (4, 4): 7, (5, 4): 8192, (6, 4): -128,
    (4, 8): 8192, (4, 9): -128,
    **{(x,y): (8192 if x == y == 14 else 2) for x in range(13,16) for y in range(13,16)},
    (21, 20): 2**20, (22, 20): -(2**20),
    (31, 31): P, (32, 31): 1, (33, 31): -P,
    (31, 33): P, (32, 33): -P, (33, 33): 1,
    (47, 47): 2**24+1,
}
# Bounds specify one exterior rectangle, optionally followed by an interior rectangle.
# Every coordinate remains exactly representable even after adding either offset.
ZONES = {
    "contact": [(4,4,5,5)],
    "valid": [(4,4,6,5)],
    "missing": [(4,5,6,6)],
    "hole": [(13,13,16,16),(14,14,15,15)],
    "unequal": [(4.25,4,6.125,4.75)],
    "balanced": [(21.5,20,22.5,21)],
    "large_small_large": [(31,31,34,32)],
    "large_large_small": [(31,33,34,34)],
    "precision": [(47,47,48,48)],
}
for k in (10, 20, 24, 26, 28, 30):
    eps = 2.0**(-k)
    ZONES.update({
        f"before_{k}": [(4,4,5-eps,5)],
        f"after_{k}": [(4,4,5+eps,5)],
        f"north_{k}": [(4,8,5,9+eps)],
        f"thin_{k}": [(3,8,4+eps,9)],
        f"hole_{k}": [(13,13,16,16),(14,14,15-eps,15)],
        f"cancel_{k}": [(21.5,20,22.5+eps,21)],
    })


def overlap(bounds, x, y):
    x0,y0,x1,y1 = map(Fraction,bounds)
    return max(0,min(x1,x+1)-max(x0,x)) * max(0,min(y1,y+1)-max(y0,y))


def exact(rectangles):
    weighted = []
    for (x,y), value in CELLS.items():
        area = overlap(rectangles[0],x,y) - sum(overlap(h,x,y) for h in rectangles[1:])
        if not 0 <= area <= 1:
            raise ValueError("Invalid area in rational fixture")
        if area:
            weighted.append((value,area))
    if not weighted:
        return [0,0,None,None,None]
    mass = sum(a for _,a in weighted)
    total = sum(v*a for v,a in weighted)
    values = [v for v,_ in weighted]
    return [float(total),float(mass),float(Fraction(total,mass)),min(values),max(values)]


def fixture(root, shift):
    import numpy as np
    import pyogrio
    import rasterio
    from shapely import box, from_wkb, Polygon
    from skarve import Skarve

    image, zones, indexed = root/"test.tif", root/"zones.gpkg", root/"test.skv"
    grid = np.full((SIDE,SIDE), EMPTY, dtype="float64")
    for (x,y),value in CELLS.items():
        grid[SIDE-y-1,x] = value
        assert Fraction(float(grid[SIDE-y-1,x])) == value
    transform = rasterio.transform.from_origin(shift,shift+SIDE,1,1)
    with rasterio.open(image,"w",driver="GTiff",width=SIDE,height=SIDE,count=1,nodata=EMPTY,
                       transform=transform,crs=CRS,dtype="float64",tiled=True,
                       blockxsize=16,blockysize=16,compress="deflate") as ds:
        ds.write(grid,1)
    with rasterio.open(image) as ds:
        if ds.transform != transform or ds.nodata != EMPTY or not np.array_equal(grid,ds.read(1)):
            raise ValueError("Raster changed on disk")
    polygons = []
    for rectangles in ZONES.values():
        rings = [box(*(shift+t for t in bounds)).exterior for bounds in rectangles]
        poly = Polygon(rings[0],rings[1:])
        if not poly.is_valid:
            raise ValueError("Invalid probe polygon")
        polygons.append(poly)
    pyogrio.raw.write(zones,np.array([p.wkb for p in polygons],dtype=object),
                      [np.array(list(ZONES),dtype=object)],["zone_id"],driver="GPKG",layer="zones",
                      crs=CRS,geometry_type="Polygon")
    _,_,geom,cols = pyogrio.raw.read(zones)
    if list(cols[0]) != list(ZONES) or not all(p.equals_exact(from_wkb(w),0)
                                               for p,w in zip(polygons,geom,strict=True)):
        raise ValueError("Polygon changed on disk")
    with Skarve() as engine, engine.infuse(image) as layer:
        layer.compile(str(indexed),chunk_edge=256,summaries=True)
    return image,zones,indexed


def summarize(root, table):
    ref = root/"expected.json"
    ref.write_text(json.dumps({z:[dict(zip(OPS,exact(r),strict=True))] for z,r in ZONES.items()}))
    check = Check(ref,OPS).check(table)
    if "slots" not in check:
        raise ValueError(str(check))
    answers = {z:list(row) for z,*row in zip(table["ids"],*table["columns"],strict=True)}
    return dict(check=check, answers=answers)


def probe(args):
    os.environ["SKARVE_LIBRARY"] = str(args.library.resolve())
    sys.path.insert(0,str(args.bindings.resolve()))
    result = dict(operations=OPS,library=sha(args.library),
                  expected={z:exact(r) for z,r in ZONES.items()},offsets={})
    args.memory_mib, args.cache_mib = None, 128
    for shift in OFFSETS:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            args.work = args.logs = args.reference = args.skv = root
            image,zones,indexed = fixture(root,shift)
            observed = result["offsets"][str(shift)] = {}
            for method in ENGINES:
                cfg = dict(engine=method,fields=OPS,cpus=1,crs=CRS,bands=1,boundary="warm-files",
                           cache_mib=args.cache_mib,zones=str(zones),
                           raster=str(indexed if method=="skarve-skv" else image))
                worker = Process(args,cfg)
                try:
                    reply = worker.call()
                finally:
                    worker.close()
                if not reply.get("ok"):
                    print(shift,method,reply.get("error"),flush=True)
                    observed[method] = {"status":reply.get("status","failed"),"reason":reply.get("error")}
                    continue
                row = observed[method] = summarize(root,reply["table"])
                print(shift,method,row["check"]["mismatches"],row["check"]["first"],flush=True)
    with args.output.open("x") as out:
        json.dump(result,out,indent=2,allow_nan=False)
        out.write("\n")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("output","bench","r","r-extra","tbb","library","bindings"):
        p.add_argument("--"+key,type=Path,required=True)
    probe(p.parse_args())

"""Acquire and check the changing-value inputs and compute four aligned reference columns."""
from __future__ import annotations

import argparse
import hashlib
import json
import math
from pathlib import Path
import urllib.request

from agreement import CASES, MANIFEST, ROOT

FIELDS = ("count","perimeter","surface","volume")
FILES = json.loads((ROOT/"data/definitions/building_sources.json").read_bytes())
SHAPES = {"grid_admin":"admin","grid_boxes":"boxes"}
VALID = [840629,1058488,1003959,999912]


def digest(body):
    return hashlib.sha256(body).hexdigest()


def sources(folder):
    if (list(FILES)!=list(FIELDS) or
            FILES["count"]["sha256"]!=MANIFEST["rasters"]["buildings.tif"]["sha256"]):
        raise ValueError("Unexpected order or different building layer")
    for label,info in FILES.items():
        dest = folder/(label+".tif")
        if not dest.exists():
            if not info["url"].startswith("https://raw.githubusercontent.com/wpgp/QGIS-pypopRF/"):
                raise ValueError("Unexpected study source")
            with urllib.request.urlopen(info["url"],timeout=120) as conn:
                body = conn.read(info["bytes"]+1)
            if len(body)!=info["bytes"] or digest(body)!=info["sha256"]:
                raise ValueError("Changed download")
            with dest.open("xb") as file:
                file.write(body)
        if digest(dest.read_bytes())!=info["sha256"]:
            raise ValueError(f"{label} bytes changed")
        yield dest


def load(folder):
    import rasterio
    result = []
    for path in sources(folder):
        with rasterio.open(path) as ds:
            current = (ds.height,ds.width,ds.crs,ds.transform,ds.nodata,ds.dtypes)
            if result and current != key:
                raise ValueError("Inputs are not aligned")
            key = current
            result.append(ds.read(1,masked=True))
    h,w,crs,affine,nodata,dtypes = key
    if (affine.b or affine.d or affine.a<=0 or affine.e>=0 or crs!="EPSG:4326"
            or nodata!=-99999 or dtypes!=("float32",) or (w,h)!=(2444,2150)
            or [int(v.count()) for v in result]!=VALID):
        raise ValueError("Unexpected source grid or mask")
    return result,affine


def measure(grids,a,geom):
    import numpy as np
    import shapely as sh
    from oracle import coverage

    pixel = sh.transform(geom,lambda xy:(xy-(a.c,a.f))/(a.a,a.e))
    window,area = coverage(pixel,grids[0].shape[1],grids[0].shape[0])
    if window is None:
        return [dict(count=0.,sum=0.) for _ in grids]
    row = []
    for data in grids:
        region = data[window.toslices()]
        keep = (area>0) & ~np.ma.getmaskarray(region)
        x = np.ma.getdata(region)[keep].astype("float64")
        if not np.isfinite(x).all():
            raise ValueError("Nonfinite unmasked cell")
        row.append(dict(count=math.fsum(area[keep]),sum=math.fsum(x*area[keep])))
    return row


def generate(work,folder,receipt):
    import shapely as sh
    folder.mkdir(exist_ok=True,parents=True)
    grids,a = load(folder)
    answers = {}
    for case,zones in SHAPES.items():
        body = (work/"zones"/(zones+".geojson")).read_bytes()
        if digest(body)!=CASES[zones]["geojson_sha256"]:
            raise ValueError("Different geometry")
        table = {}
        for f in json.loads(body)["features"]:
            zone = f["properties"]["zone_id"]
            if zone in table:
                raise ValueError("Duplicate reference ID")
            table[zone] = measure(grids,a,sh.geometry.shape(f["geometry"]))
        if len(table)!=CASES[zones]["count"]:
            raise ValueError("Incorrect number of reference zones")
        encoded = (json.dumps(table,allow_nan=False,separators=(",",":"))+"\n").encode()
        (folder/(case+".json")).write_bytes(encoded)
        empty = [sum(b["count"]==0 for b in col) for col in zip(*table.values())]
        changing = sum(len({v["count"] for v in row})>1 for row in table.values())
        answers[case] = dict(sha256=digest(encoded),empty=empty,slots=len(table)*4,changing_support=changing)
        print(case,len(table),empty,changing,flush=True)
    receipt.write_text(json.dumps(dict(files=list(FIELDS),valid=VALID,affine=a[:6],answers=answers),
                                  indent=2,allow_nan=False)+"\n")


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("work","grid","receipt"):
        p.add_argument("--"+key,type=Path,required=True)
    args = p.parse_args()
    generate(args.work,args.grid,args.receipt)

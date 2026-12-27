"""Preservation of native-grid fractions under an invertible affine map."""
from __future__ import annotations

import argparse
from fractions import Fraction
import json
import os
from pathlib import Path
import sys
import tempfile

from agreement import Check
from edge_probe import EMPTY, ENGINES, OPS, SIDE, overlap
from edge_values import observe
from run import Process, sha

CRS = "EPSG:32631"
X, Y = 500_000, 5_600_000
# dx per column, dx per row, dy per column, dy per row
MAPS = {
    "north": (10, 0, 0, -10),
    "south": (10, 0, 0, 10),
    "west": (-10, 0, 0, -10),
    "rotation": (8, 6, 6, -8),
    "shear": (10, 3, -2, -12),
    "quarter_turn": (0, 10, 10, 0),
}
# Pixel edges. Coordinates increase rightward and downward in the array.
ZONES = {
    "one": [(4, 9, 5, 10)],
    "joint": [(3.5, 7.25, 5.75, 12.5)],
    "clipped": [(-1, 3.125, 1.5, 6.25)],
    "hole": [(7, 9, 28, 29), (10.25, 16, 20, 23.75)],
    "cross_blocks": [(30.125, 29.5, 38.25, 37)],
    "corner": [(62.5, 61.5, 64, 64)],
    "broad": [(0, 0, 64, 64)],
}


def sample(x, y):
    return EMPTY if (3*x + 5*y) % 29 == 0 else 1 + x + SIDE*y


def exact(rectangles):
    weighted = []
    for y in range(SIDE):
        for x in range(SIDE):
            v = sample(x,y)
            if v == EMPTY:
                continue
            part = overlap(rectangles[0],x,y)-sum(overlap(r,x,y) for r in rectangles[1:])
            if not 0 <= part <= 1:
                raise ValueError("Invalid intersection")
            if part:
                weighted.append((v,part))
    values = [v for v,_ in weighted]
    total = sum(v*a for v,a in weighted)
    count = sum(a for _,a in weighted)
    return [float(total),float(count),float(Fraction(total,count)),min(values),max(values)]


def position(coefficients, x, y):
    a,b,d,e = coefficients
    fx,fy = Fraction(x),Fraction(y)
    p,q = X+a*fx+b*fy,Y+d*fx+e*fy
    if Fraction(float(p)) != p or Fraction(float(q)) != q:
        raise ValueError("Unrepresentable position")
    return (float(p),float(q))


def ring(mapping, bounds):
    x,y,r,s = bounds
    return [position(mapping,p,q) for p,q in ((x,y),(r,y),(r,s),(x,s),(x,y))]


def fixture(root, mapping):
    import numpy as np
    import pyogrio
    import rasterio
    from shapely import Polygon, from_wkb
    image, zones = root/"test.tif", root/"zones.gpkg"
    data = np.array([[sample(x,y) for x in range(SIDE)] for y in range(SIDE)],dtype="int16")
    a,b,d,e = mapping
    transform = rasterio.Affine(a,b,X,d,e,Y)
    with rasterio.open(image,"w",driver="GTiff",width=SIDE,height=SIDE,count=1,nodata=EMPTY,
                       transform=transform,crs=CRS,dtype="int16",tiled=True,
                       blockxsize=16,blockysize=16,compress="deflate") as ds:
        ds.write(data,1)
    with rasterio.open(image) as ds:
        if (ds.transform != transform or ds.nodata != EMPTY or ds.crs.to_string() != CRS or
                not np.array_equal(data,ds.read(1))):
            raise ValueError("Changed native samples or orientation")
    shapes = {}
    for name,r in ZONES.items():
        poly = Polygon(ring(mapping,r[0]),[ring(mapping,bounds) for bounds in r[1:]])
        if not poly.is_valid or poly.area <= 0:
            raise ValueError("Invalid fixture")
        shapes[name] = poly
    pyogrio.raw.write(zones,np.array([p.wkb for p in shapes.values()],dtype=object),
                      [np.array(list(shapes),dtype=object)],["zone_id"],driver="GPKG",layer="zones",
                      crs=CRS,geometry_type="Polygon")
    meta,_,geom,cols = pyogrio.raw.read(zones)
    if meta["crs"] != CRS or list(cols[0]) != list(shapes) or not all(
            p.equals_exact(from_wkb(w),0) for p,w in zip(shapes.values(),geom,strict=True)):
        raise ValueError("Changed zone file")
    return image,zones,shapes


def answer(check, table):
    report = check.check(table)
    return dict(status="pass" if report["valid"] else "mismatch", check=report, table=table)


def audit_reader(image,zones,original):
    """Test the public binding's optional fall-back on the same file."""
    import rasterio
    import skarve
    from unittest.mock import patch
    with patch.object(rasterio,"open",wraps=rasterio.open) as reader:
        records = skarve.zonal_stats(str(zones), str(image), OPS, include=["zone_id"],
                                      threads=1, output="records")
    table = dict(ids=[r["zone_id"] for r in records],columns=[[r[k] for r in records] for k in OPS])
    if table != original:
        raise ValueError("Instrumented table changed")
    return sum(bool(c.args) and str(c.args[0])==str(image) for c in reader.call_args_list)


def native(image, shapes, check):
    import skarve
    out = image.with_suffix(".skv")
    spec = dict(location=str(image), allow_rotated=True)
    records = []
    with skarve.Skarve() as engine, engine.infuse(spec) as layer:
        for poly in shapes.values():
            band = layer.carve(poly.__geo_interface__,metrics=["sum","support","mean","min","max"])["bands"][0]
            records.append([band[k] for k in ("fractional_sum","covered_cell_equivalents",
                                              "coverage_weighted_mean","min","max")])
        try:
            layer.compile(str(out),chunk_edge=256,summaries=True)
        except skarve.EngineError as exc:
            built = dict(status="rejected",reason=str(exc).replace(str(image.parent),"<fixture>")[:240])
        else:
            built = dict(status="created")
    table = dict(ids=list(shapes),columns=[list(column) for column in zip(*records,strict=True)])
    return answer(check,table),built


def probe(args):
    os.environ["SKARVE_LIBRARY"] = str(args.library.resolve())
    sys.path.insert(0,str(args.bindings.resolve()))
    from skarve import EngineError
    expected = {name:exact(r) for name,r in ZONES.items()}
    result = dict(operations=OPS,library=sha(args.library),crs=CRS,origin=[X,Y],
                  matrices=MAPS,expected=expected,observed={})
    args.memory_mib, args.cache_mib = None, 128
    for case, mapping in MAPS.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            args.work = args.logs = args.reference = args.skv = root
            image,zones,shapes = fixture(root,mapping)
            ref = root/"reference.json"
            ref.write_text(json.dumps({z:[dict(zip(OPS,v,strict=True))] for z,v in expected.items()}))
            check = Check(ref,OPS)
            rows = result["observed"][case] = {}
            try:
                rows["skarve-carve"], rows["compile"] = native(image,shapes,check)
            except EngineError as exc:
                rows["skarve-carve"] = dict(status="rejected",reason=str(exc).replace(str(root),"<fixture>")[:240])
                rows["compile"] = dict(status="not attempted")
            print(case,rows["skarve-carve"]["status"],rows["compile"]["status"],flush=True)
            for method in ENGINES:
                if method=="skarve-skv" and rows["compile"]["status"]!="created":
                    rows[method] = dict(status="no snapshot")
                    continue
                path = image.with_suffix(".skv") if method=="skarve-skv" else image
                cfg = dict(engine=method,fields=OPS,cpus=1,crs=CRS,bands=1,boundary="warm-files",
                           cache_mib=args.cache_mib,zones=str(zones),raster=str(path))
                worker = Process(args,cfg)
                try:
                    reply = worker.call()
                finally:
                    worker.close()
                if not reply.get("ok"):
                    reason = str(reply.get("error","")).replace("<"+root.name+">","<fixture>")
                    rows[method] = dict(status=reply.get("status","failed"),reason=reason)
                    if "JSON compliant: nan" in reason or reason=="Nonfinite statistic":
                        table,notes = observe(args,cfg)
                        rows[method]["diagnostic"] = dict(**answer(check,table),nonfinite=notes)
                else:
                    rows[method] = answer(check,reply["table"])
                    if method=="skarve":
                        rows[method]["rasterio_open_calls"] = audit_reader(image,zones,reply["table"])
                print(case,method,rows[method]["status"],flush=True)
    content = json.dumps(result,indent=2,allow_nan=False)+"\n"
    with args.output.open("x") as out:
        out.write(content)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("output","bench","r","r-extra","tbb","library","bindings"):
        p.add_argument("--"+key,type=Path,required=True)
    probe(p.parse_args())

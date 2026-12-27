"""Untimed, analytic inverse-CDF checks at and beside exact quartile crossings."""
from __future__ import annotations

import argparse
from fractions import Fraction
from itertools import accumulate
import json
import os
from pathlib import Path
import sys
import tempfile

from percentiles import COLUMNS, ROSTER, configure
from rank_oracle import PERCENT
from run import Process, sha

VALUES = (1, 9, 500, 8192)  # SW, SE, NE, NW
SHAPES = ("box", "diamond", "reverse", "rotate", "short", "tall")
DELTA = Fraction(1, 4096)


def ring(shape, w, h):
    """Vertices in pixel coordinates with (8, 8) at the quadrant junction."""
    if shape not in SHAPES or w not in range(1, 8) or h not in range(1, 8):
        raise ValueError("Unexpected geometry")
    if shape == "box":
        vertices = [(-w,-h),(w,-h),(w,h),(-w,h)]
    else:
        above = h + {"short": -DELTA, "tall": DELTA}.get(shape, 0)
        vertices = [(-w,0),(0,-h),(w,0),(0,above)]
        if shape == "reverse":
            vertices.reverse()
        if shape == "rotate":
            vertices = vertices[1:] + vertices[:1]
    return [(x+8,y+8) for x,y in vertices]


def masses(shape, w, h):
    """Each quadrant contains one rectangle or one right triangle."""
    if shape == "box":
        return [Fraction(w*h)] * 4
    top = {"diamond": h, "reverse": h, "rotate": h, "short": h-DELTA, "tall": h+DELTA}
    return [Fraction(w*leg, 2) for leg in (h,h,top[shape],top[shape])]


def expected(shape, w, h):
    sums = list(accumulate(masses(shape,w,h)))
    return [next(x for x,total in zip(VALUES,sums,strict=True) if 100*total >= p*sums[-1])
            for p in PERCENT]


def cases():
    return {f"{s}_{w}_{h}": (s,w,h) for s in SHAPES for w in range(1,8) for h in range(1,8)}


def summarize(rows):
    if set(rows) != set(cases()):
        raise ValueError("Unexpected rank cases")
    result = {}
    for shape in SHAPES:
        errors = [0]*len(COLUMNS)
        for key,(s,w,h) in cases().items():
            if s != shape:
                continue
            for i,(answer,ref) in enumerate(zip(rows[key], expected(s,w,h), strict=True)):
                if answer != ref:
                    errors[i] += 1
        result[shape] = errors
    for shape in ("reverse","rotate"):
        result[shape+"_changes"] = sum(rows[f"{shape}_{w}_{h}"] != rows[f"diamond_{w}_{h}"]
                                      for w in range(1,8) for h in range(1,8))
    return result


def fixture(root):
    import numpy as np
    import pyogrio
    import rasterio
    from shapely import Polygon, from_wkb
    from skarve import Skarve

    image, zones, indexed = root/"test.tif", root/"zones.gpkg", root/"test.skv"
    a = np.repeat(np.repeat(np.array([[8192,500],[1,9]], dtype="int16"),8,0),8,1)
    transform = rasterio.transform.from_origin(0,16,1,1)
    with rasterio.open(image,"w", driver="GTiff", width=16, height=16, count=1, nodata=-9999,
                       transform=transform, crs="EPSG:3857", dtype="int16") as ds:
        ds.write(a,1)
    with rasterio.open(image) as ds:
        if ds.transform != transform or not np.array_equal(ds.read(1),a):
            raise ValueError("Data changed in transit")
    features = {key:Polygon(ring(*spec)) for key,spec in cases().items()}
    pyogrio.raw.write(zones, np.array([v.wkb for v in features.values()], dtype=object),
                      [np.array(list(features), dtype=object)], ["zone_id"], driver="GPKG",
                      layer="zones", crs="EPSG:3857", geometry_type="Polygon")
    _, _, raw, columns = pyogrio.raw.read(zones)
    if list(columns[0]) != list(features) or not all(
            f.is_valid and f.equals_exact(from_wkb(b),0) for f,b in zip(features.values(),raw,strict=True)):
        raise ValueError("Unexpected shape, ordering or orientation")
    with Skarve() as engine, engine.infuse(image) as layer:
        layer.compile(str(indexed),chunk_edge=256,summaries=True)
    return image,zones,indexed


def probe(args):
    os.environ["SKARVE_LIBRARY"] = str(args.library.resolve())
    sys.path.insert(0,str(args.bindings.resolve()))
    with tempfile.TemporaryDirectory() as tmp:
        args.work = args.logs = args.reference = args.skv = Path(tmp)
        args.memory_mib, args.cache_mib, args.reuse_index = None, 128, None
        image, zones, indexed = fixture(Path(tmp))
        result = dict(definition="Planar fractional lower CDF", columns=COLUMNS, quadrant_values=VALUES,
                      library=sha(args.library), geos=sha(args.geos_grid),
                      keys=list(cases()), expected=[expected(*spec) for spec in cases().values()],
                      mismatches={}, answers={})
        for method in ROSTER:
            cfg = configure(args, method,"ranks_three",1)
            cfg.update(raster=str(indexed if method=="skarve-skv" else image),zones=str(zones),crs="EPSG:3857")
            worker = Process(args,cfg)
            try:
                reply = worker.call()
            finally:
                worker.close()
            if not reply.get("ok"):
                raise RuntimeError(f"{method} failed: {reply.get('error')}")
            raw = reply["table"]
            if len(raw["columns"]) != len(COLUMNS) or sorted(raw["ids"]) != sorted(cases()):
                raise ValueError(f"{method} returned an inconsistent rank table")
            out = {k:list(row) for k,*row in zip(raw["ids"],*raw["columns"],strict=True)}
            summary = summarize(out)
            result["mismatches"][method] = summary
            result["answers"][method] = [out[k] for k in cases()]
            print(method, [sum(summary[s]) for s in SHAPES], summary["reverse_changes"],
                  summary["rotate_changes"], flush=True)
        args.output.write_text(json.dumps(result, allow_nan=False, separators=(",",":"))+"\n")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("output","bench","r","r-extra","tbb","geos-grid","library","bindings"):
        p.add_argument("--"+key,type=Path,required=True)
    probe(p.parse_args())

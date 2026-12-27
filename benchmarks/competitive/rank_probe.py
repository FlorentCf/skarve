"""Small definition probes outside the timing series, through each actual adapter."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import sys
import tempfile

from percentiles import COLUMNS, ROSTER, configure
from run import Process, sha

# Boxes on a one-degree grid whose upper left corner is (0, 80).
# Two adjacent columns have values 0 and 10. The next row starts at 10.
BOXES = {
    "two": ([0,79,2,80], [0,0,10,10]),
    "four": ([0,79,4,80], [0,10,20,30]),
    "parts": ([.75,79,2.25,80], [10,10,10,20]),
    "vertical": ([0,78.01,1,80], [0,0,10,10]),
    "missing": ([5,79,6,80], [None]*4),
}


def fixture(root):
    import numpy as np
    import pyogrio
    import rasterio
    from shapely import box
    from skarve import Skarve

    image, zones, indexed = root/"test.tif", root/"zones.gpkg", root/"test.skv"
    a = np.full((16,16),-9999,dtype="int16")
    a[:2,:4] = [[0,10,20,30],[10,20,30,40]]
    with rasterio.open(image,"w",driver="GTiff",width=16,height=16,count=1,nodata=-9999,
                       transform=rasterio.transform.from_origin(0,80,1,1), crs="EPSG:4326",
                       dtype="int16",tiled=True,blockxsize=16,blockysize=16,compress="deflate") as ds:
        ds.write(a,1)
    pyogrio.raw.write(zones, np.array([box(*bounds).wkb for bounds,_ in BOXES.values()],dtype=object),
                      [np.array(list(BOXES),dtype=object)], ["zone_id"], driver="GPKG", layer="zones",
                      crs="EPSG:4326", geometry_type="Polygon")
    with Skarve() as engine, engine.infuse(image) as layer:
        layer.compile(str(indexed),chunk_edge=256,summaries=True)
    return image,zones,indexed


def probe(args):
    os.environ["SKARVE_LIBRARY"] = str(args.library.resolve())
    sys.path.insert(0,str(args.bindings.resolve()))
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        args.work = args.logs = args.reference = args.skv = root
        args.memory_mib, args.cache_mib, args.reuse_index = None, 128, None
        image, zones, indexed = fixture(root)
        result = dict(definition="Native-grid lower weighted percentiles in the order p25, p50, p75, p95",
                      boxes=BOXES, library=sha(args.library), geos=sha(args.geos_grid), answers={})
        for method in ROSTER:
            cfg = configure(args, method,"ranks_three",1)
            cfg.update(raster=str(indexed if method=="skarve-skv" else image),zones=str(zones),crs="EPSG:4326")
            worker = Process(args,cfg)
            try:
                reply = worker.call()
            finally:
                worker.close()
            if not reply.get("ok"):
                raise RuntimeError(f"{method} failed: {reply.get('error')}")
            raw = reply["table"]
            if len(raw["columns"]) != len(COLUMNS) or sorted(raw["ids"]) != sorted(BOXES):
                raise ValueError(f"{method} returned an inconsistent table")
            out = {k:list(row) for k,*row in zip(raw["ids"],*raw["columns"],strict=True)}
            result["answers"][method] = out
            print(method, [k for k,(_,v) in BOXES.items() if v != out[k]], flush=True)
        args.output.write_text(json.dumps(result, indent=2, allow_nan=False)+"\n")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("output","bench","r","r-extra","tbb","geos-grid","library","bindings"):
        p.add_argument("--"+key,type=Path,required=True)
    probe(p.parse_args())

"""Find where positive contact first changes a maximum in each grid direction."""
from __future__ import annotations

import argparse
import json
import math
import os
from pathlib import Path
import sys
import tempfile

from edge_probe import CRS, EMPTY, OFFSETS, OPS
from run import sha


def probe(root, shift):
    import numpy as np
    import pyogrio
    import rasterio
    import skarve
    from shapely import box, from_wkb

    img, zones, idx = root/"symmetric.tif", root/"zones.gpkg", root/"symmetric.skv"
    grid = np.full((16,16),EMPTY,dtype="int16")
    grid[11,4] = 7
    grid[11,5] = grid[10,4] = 8192
    with rasterio.open(img,"w",driver="GTiff",width=16,height=16,count=1,nodata=EMPTY,
                       transform=rasterio.transform.from_origin(shift,shift+16,1,1),
                       crs=CRS,dtype="int16") as ds:
        ds.write(grid,1)
    with skarve.Skarve() as engine, engine.infuse(img) as layer:
        layer.compile(str(idx),chunk_edge=256,summaries=True)
    # Start with exactly one pixel. Extend either the east or north edge,
    # leaving every other corner and the raster fixed.
    width = math.ulp(OFFSETS[-1]+5)
    shapes = {}
    for direction in ("east","north"):
        for i in range(41):
            delta = i*width
            x = shift+5+(delta if direction=="east" else 0)
            y = shift+5+(delta if direction=="north" else 0)
            assert x-(shift+5)+(y-(shift+5)) == delta
            shapes[f"{direction}_{i}"] = box(shift+4,shift+4,x,y)
    pyogrio.raw.write(zones,np.array([p.wkb for p in shapes.values()],dtype=object),
                      [np.array(list(shapes),dtype=object)],["zone_id"],driver="GPKG",layer="zones",
                      crs=CRS,geometry_type="Polygon")
    _,_,geom,cols = pyogrio.raw.read(zones)
    assert list(cols[0])==list(shapes) and all(p.equals_exact(from_wkb(w),0)
                                               for p,w in zip(shapes.values(),geom,strict=True))
    out = {}
    for key,path in (("direct",img), ("skv",idx)):
        values = skarve.zonal_stats(str(zones), str(path), OPS, include=["zone_id"],
                                    output="records",threads=1)
        assert [row["zone_id"] for row in values] == list(shapes)
        out[key] = {r["zone_id"]:[r[k] for k in OPS] for r in values}
        singles = out[key+"-carve"] = {}
        with skarve.Skarve() as engine, engine.infuse(path) as layer:
            for name,poly in shapes.items():
                row = layer.carve(poly.__geo_interface__,metrics=["sum","max"])["bands"][0]
                singles[name] = [row["fractional_sum"],row["valid_cell_count"],row["max"]]
    return out


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("output","library","bindings"):
        p.add_argument("--"+key,type=Path,required=True)
    args = p.parse_args()
    os.environ["SKARVE_LIBRARY"] = str(args.library.resolve())
    sys.path.insert(0,str(args.bindings.resolve()))
    results = dict(operations=OPS,carve=["sum","valid_cell_count","max"],
                   library=sha(args.library),delta=math.ulp(OFFSETS[-1]+5),offsets={})
    for offset in OFFSETS:
        with tempfile.TemporaryDirectory() as tmp:
            got = results["offsets"][str(offset)] = probe(Path(tmp),offset)
            for name,rows in got.items():
                for direction in ("east","north"):
                    print(offset,name,direction,[i for i in range(41) if rows[f"{direction}_{i}"][-1] != 8192])
    with args.output.open("x") as out:
        json.dump(results,out,indent=2,allow_nan=False)
        out.write("\n")

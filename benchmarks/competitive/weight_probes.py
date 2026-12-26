"""Detect plausible but different definitions even when ordinary answers are close."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import tempfile

import geopandas as gpd
import numpy as np
from pyproj import Geod, Transformer
import rasterio
from rasterio.transform import from_origin
import shapely as sh

from run import ALL, Process, finite_number, sha


def fixture(work, epsg, x, y, d):
    from skarve import Skarve
    shape = sh.box(x+.2*d,y+.1*d,x+.8*d,y+.6*d)
    full = sh.box(x,y,x+d,y+d)
    frame = gpd.GeoDataFrame({"zone_id":["probe"]}, geometry=[shape], crs=epsg)
    zones = work/"zones.gpkg"
    frame.to_file(zones, layer="zones", driver="GPKG")
    data = work/"image.tif"
    # Central cell of a 3x3 raster to rule out clamping at the dataset edge.
    with rasterio.open(data,"w",driver="GTiff",width=3,height=3,count=1,crs=epsg,
                       transform=from_origin(x-d,y+2*d,d,d),dtype="float32",nodata=-9999,
                       tiled=True,blockxsize=16,blockysize=16) as out:
        out.write(np.ones((3,3), dtype="float32"),1)
    index = work/"image.skv"
    with Skarve() as engine, engine.infuse(data) as layer:
        layer.compile(str(index), chunk_edge=256, summaries=True)
    with Skarve() as engine:
        engine.verify_skv(index)
    return data, zones, index, weights(shape, full, epsg)


def weights(part, cell, epsg):
    tr = Transformer.from_crs(epsg,4326,always_xy=True).transform
    geod = Geod(ellps="WGS84")

    def area(g):
        return abs(geod.geometry_area_perimeter(sh.transform(g,tr,interleaved=False))[0])

    return {"planar":part.area/cell.area,"ellipsoid":area(part)/area(cell)}


def label(value, expected):
    if not finite_number(value):
        return "missing"
    hits = [rule for rule,z in expected.items() if abs(value-z) <= 1e-5]
    return hits[0] if len(hits) == 1 else "indeterminate"


def inspect_case(args, epsg, x, y, d):
    data,zones,index,expected = fixture(args.work,epsg,x,y,d)
    findings = dict(crs=f"EPSG:{epsg}", x=x, y=y, size=d, weights=expected, observed={})
    engines = ALL+["terra-grid"]
    if args.r_extra:
        engines += ["terra-latest","terra-latest-grid"]
    if args.burn:
        engines.append("controlledburn")
    for engine in engines:
        cfg = dict(engine=engine, raster=str(index if engine=="skarve-skv" else data), zones=str(zones),
                   geojson=str(zones.with_suffix(".geojson")),crs=f"EPSG:{epsg}",fields=["sum"],bands=1,
                   cpus=1, boundary="warm-files",cache_mib=128)
        worker = Process(args, cfg)
        try:
            result = worker.call()
        finally:
            worker.close()
        table = result.get("table",{})
        if not result.get("ok") or table.get("ids") != ["probe"]:
            entry = dict(rule="unresolved",error=result.get("error","invalid result"))
        else:
            (value,), = table["columns"]
            entry = dict(sum=value,rule=label(value,expected))
        findings["observed"][engine] = entry
        print(epsg,engine,entry,flush=True)
    return findings


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("r","bench","bindings","library","output","r-extra","tbb","burn"):
        parser.add_argument("--"+key,type=lambda p:Path(p).resolve(),required=key not in {"r-extra","tbb","burn"})
    parser.add_argument("--sha",required=True)
    args = parser.parse_args()
    args.cache_mib, args.memory_mib = 128,None
    os.environ.update(SKARVE_LIBRARY=str(args.library), RASTER_ENGINE_LIB=str(args.library))
    import sys
    sys.path.insert(0,str(args.bindings))
    cases = []
    for case in [(4326,4,60,10),(3857,400000,8000000,1000000)]:
        with tempfile.TemporaryDirectory() as tmp:
            args.work = args.logs = args.skv = args.reference = Path(tmp)
            cases.append(inspect_case(args,*case))
    report = dict(commit=args.sha, library_sha256=sha(args.library), program_sha256=sha(__file__),cases=cases)
    args.output.write_text(json.dumps(report,indent=2,allow_nan=False)+"\n")


if __name__ == "__main__":
    main()

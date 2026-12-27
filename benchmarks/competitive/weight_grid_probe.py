"""Exercise Terrio 0.15.0's grid agreement check without measuring speed."""
from __future__ import annotations

import argparse
import json
from pathlib import Path

from agreement import Check
from higher import COLUMNS
from run import sha


def probe(work):
    import terrio as te
    from importlib.metadata import version
    image = str(work/"frozen/inputs/night.tif")
    weights = str(work/"higher/weights.tif")
    zones = str(work/"frozen/zones/boxes.gpkg")
    gate = Check(work/"higher/ref/weighted_boxes.json",COLUMNS["weighted"])
    result = dict(terrio=version("terrio"),value=sha(image),weight=sha(weights),trials=[])
    for lazy in (True,False):
        a,b = (te.open_raster(path,lazy=lazy) for path in (image,weights))
        if a.transform!=b.transform or a.shape!=b.shape or a.crs!=b.crs:
            raise ValueError("Grid agreement failed")
        result["lazy" if lazy else "eager"] = {"crs":a.crs,"shape":a.shape,"transform":a.transform}
    for weight in (image,weights):
        for kind in ("path","lazy","eager"):
            item = dict(value_access=kind,same_path=weight==image)
            try:
                raster = image if kind=="path" else te.open_raster(image,lazy=kind=="lazy")
                columns = te.zonal_stats(zones,raster,stats=COLUMNS["weighted"],bands=[1],fractional=True,
                                         weights=weight).columns()
            except Exception as e:
                if "identical grids" not in str(e):
                    raise
                item["error"] = str(e)
            else:
                item["rows"] = len(columns["zone_id"])
                if weight!=image:
                    table = dict(ids=columns["zone_id"],columns=[columns["raster1_b1_"+name]
                                                              for name in COLUMNS["weighted"]])
                    item["check"] = gate.check(table)
            result["trials"].append(item)
    return result


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--work",type=Path,required=True)
    p.add_argument("--out",type=Path,required=True)
    a = p.parse_args()
    a.out.write_text(json.dumps(probe(a.work),indent=2,allow_nan=False)+"\n")

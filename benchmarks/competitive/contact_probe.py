"""Can a higher-valued extension lower the median or erase all valid support?

Untimed. Use represented axis-aligned coordinates and closed-form integer
masses. Translate an entire grid while retaining exactly the same widths.
"""
from __future__ import annotations

import argparse
from fractions import Fraction
import hashlib
import json
import math
import os
from pathlib import Path
import sys
import tempfile

NODATA = -9999
VALUES = {"extreme": (7, 7, 8192), "masked": (NODATA, NODATA, 8192), "rank": (7, 8192, 8192)}
FIELDS = ("sum", "count", "mean", "min", "max", "median")
# CRS, lower-left origin, pixel size, step in metres and last step.
GRIDS = {
    "zero": (3857, 0, 0, 1, 2.0**-31, 40),
    "shift": (3857, 4000000, 4000000, 1, 2.0**-31, 40),
    "equator": (32631, 500000, 0, 10, 2.0**-34, 300),
    "north": (32631, 500000, 5600000, 10, 2.0**-34, 300),
}


def reference(values, i, step, size):
    """Two half cells and one partial half cell. Lower weighted p50 at equality."""
    weights = (Fraction(1, 2), Fraction(1, 2), Fraction(step) * i / (2 * size))
    active = sorted((v, w) for v, w in zip(values, weights, strict=True) if v != NODATA and w > 0)
    if not active:
        return [0, 0, None, None, None, None]
    count = sum(w for _, w in active)
    total = sum(v * w for v, w in active)
    running = Fraction(0)
    for value, weight in active:
        running += weight
        if 2 * running >= count:
            return [float(total), float(count), float(total / count), active[0][0], active[-1][0], value]
    raise ValueError("Nonempty support must reach p50")


def encoded(data):
    return json.dumps(data, separators=(",", ":"), allow_nan=False).encode()


def digest(data):
    return hashlib.sha256(encoded(data)).hexdigest()


def transitions(outcomes, field):
    """First index of each run, including missing results."""
    j = FIELDS.index(field)
    return [[i, row[j]] for i, row in enumerate(outcomes)
            if i == 0 or row[j] != outcomes[i - 1][j]]


def build(root, crs, x, y, size, step, last):
    import numpy as np
    import pyogrio
    import rasterio
    import shapely
    import skarve

    tif, gpkg, skv = root / "grid.tif", root / "zones.gpkg", root / "grid.skv"
    grid = np.full((16, 16), NODATA, dtype="int16")
    zones = {}
    for j, (role, values) in enumerate(VALUES.items()):
        grid[11 - j, 4:7] = values
        bottom, right = y + (4 + j) * size, x + 6 * size
        for i in range(last + 1):
            end = right + step * i
            if end - right != step * i:
                raise ValueError("Unrepresentable width")
            zones[f"{role}_{i}"] = shapely.box(x + 4 * size, bottom, end, bottom + size / 2)
    transform = rasterio.transform.from_origin(x, y + 16 * size, size, size)
    with rasterio.open(tif, "w", driver="GTiff", width=16, height=16, count=1,
                       nodata=NODATA, dtype="int16", crs=crs, transform=transform) as dst:
        dst.write(grid, 1)
    with rasterio.open(tif) as src:
        if src.transform != transform or src.nodata != NODATA or not np.array_equal(grid, src.read(1)):
            raise ValueError("Raster changed on disk")
    pyogrio.raw.write(gpkg, np.array([geom.wkb for geom in zones.values()], dtype=object),
                      [np.array(list(zones), dtype=object)], ["zone_id"], driver="GPKG",
                      layer="zones", crs=f"EPSG:{crs}", geometry_type="Polygon")
    _, _, raw, columns = pyogrio.raw.read(gpkg)
    if (list(columns[0]) != list(zones)
            or not all(p.equals_exact(shapely.from_wkb(w), 0)
                       for p, w in zip(zones.values(), raw, strict=True))):
        raise ValueError("Polygon ID, order or coordinate changed on disk")
    with skarve.Skarve() as engine, engine.infuse(tif) as raster:
        raster.compile(str(skv), chunk_edge=256, summaries=True)
    return list(zones), gpkg, tif, skv


def check(grid, root):
    import skarve

    cfg = GRIDS[grid]
    _, _, _, size, step, last = cfg
    keys, zones, tif, skv = build(root, *cfg)
    ref = {role: [reference(values, i, step, size) for i in range(last + 1)]
           for role, values in VALUES.items()}
    out = dict(grid=cfg, reference_sha256=digest(ref), checks={})
    for path in (tif, skv):
        for fields in (FIELDS, FIELDS[:5], FIELDS[5:]):
            result = skarve.zonal_stats(str(zones), str(path), list(fields), threads=1,
                                        include=["zone_id"], output="records")
            if [r["zone_id"] for r in result] != keys:
                raise ValueError("Missing or reordered IDs")
            values = [[r[f] for f in fields] for r in result]
            if "rows" not in out:
                out["rows"] = {role: values[j * (last + 1):(j + 1) * (last + 1)]
                               for j, role in enumerate(VALUES)}
            expected = [[r[FIELDS.index(f)] for f in fields] for role in VALUES for r in out["rows"][role]]
            check = dict(sha256=digest(values), same_as_direct_bundle=values == expected)
            if values != expected:
                check.update(rows=values)
            out["checks"][path.suffix[1:] + "-" + str(len(fields))] = check
    return out


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("library", "bindings", "output"):
        p.add_argument("--" + key, type=Path, required=True)
    a = p.parse_args()
    os.environ["SKARVE_LIBRARY"] = str(a.library.resolve())
    sys.path.insert(0, str(a.bindings.resolve()))
    evidence = dict(library=hashlib.sha256(a.library.read_bytes()).hexdigest(),
                    fields=FIELDS, nodata=NODATA, values=VALUES, fixtures={})
    for name in GRIDS:
        with tempfile.TemporaryDirectory() as tmp:
            d = evidence["fixtures"][name] = check(name, Path(tmp))
        for kind, stat in [("extreme", "max"), ("masked", "mean"), ("rank", "median")]:
            print(name, kind, stat, transitions(d["rows"][kind], stat)[:10])
    with a.output.open("xb") as file:
        file.write(encoded(evidence) + b"\n")

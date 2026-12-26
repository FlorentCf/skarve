"""An independent reference on the source pixel grid. Uses no competing zonal library."""

from __future__ import annotations

import argparse
from fractions import Fraction
import hashlib
import json
import math
from pathlib import Path

import numpy as np
import rasterio
from rasterio.windows import Window
import shapely as sh

HERE = Path(__file__).resolve().parent
FIELDS = {
    "sum": ["sum"], "standard5": ["sum", "count", "mean", "min", "max"],
    "range": ["count", "min", "max"], "median": ["median"],
}


def lower_median(v, w):
    # For this single rank workload, compare cumulative IEEE masses as exact rationals.
    order = np.argsort(v, kind="stable")
    values, weight = v[order], w[order]
    mass = [Fraction.from_float(float(x)) for x in weight]
    target = sum(mass, Fraction()) / 2
    running = Fraction()
    for x, m in zip(values, mass):
        running += m
        if running >= target:
            return float(x)
    raise ValueError("No positive mass")


def aggregate(values, weights, median):
    keep = ~np.ma.getmaskarray(values)
    v = np.ma.getdata(values)[keep].astype("float64")
    w = weights[keep]
    if not np.isfinite(v).all():
        raise ValueError("Unexpected unmasked nonfinite holdout sample")
    total = math.fsum(v * w)
    count = math.fsum(w)
    return {
        "sum": total, "count": count, "mean": total / count if count else None,
        "min": float(v.min()) if count else None, "max": float(v.max()) if count else None,
        "median": lower_median(v, w) if median and count else None,
    }


def coverage(polygon, width, height, block=32):
    """Return cell areas in the clipped bounding box, with the grid origin at top left.

    Only rectangles completely covered by the polygon may bypass GEOS intersection.
    A stripe of boundary pixels and a polygon containing holes use the same test.
    """
    left, top, right, bottom = polygon.bounds
    x, y = max(0, math.floor(left)), max(0, math.floor(top))
    endx, endy = min(width, math.ceil(right)), min(height, math.ceil(bottom))
    if endx <= x or endy <= y:
        return None, None
    clipped = sh.intersection(polygon, sh.box(x, y, endx, endy))
    sh.prepare(clipped)
    weight = np.zeros((endy - y, endx - x), dtype=np.float64)
    for j in range(y, endy, block):
        for i in range(x, endx, block):
            a, b = min(i + block, endx), min(j + block, endy)
            box = sh.box(i, j, a, b)
            if sh.disjoint(clipped, box):
                continue
            dst = weight[j-y:b-y, i-x:a-x]
            if sh.covers(clipped, box):
                dst.fill(1)
                continue
            part = sh.intersection(clipped, box)
            xx, yy = np.arange(i, a), np.arange(j, b)[:, None]
            cells = sh.box(xx, yy, xx + 1, yy + 1)
            dst[:] = sh.area(sh.intersection(cells, part))
    if not math.isclose(math.fsum(weight.ravel()), clipped.area, rel_tol=2e-10, abs_tol=1e-8):
        raise ValueError("The sum of cell fractions disagrees with the clipped polygon area")
    if np.any((weight < 0) | (weight > 1 + 1e-12)):
        raise ValueError("Cell fraction out of range")
    return Window(x, y, endx - x, endy - y), np.minimum(1, weight)


def measure(ds, geom, median):
    a = ds.transform
    if a.b or a.d or a.e >= 0 or a.a <= 0:
        raise ValueError("This reference requires north-up axis-aligned pixels")
    pixel = sh.transform(geom, lambda xy: (xy - (a.c, a.f)) / (a.a, a.e))
    window, w = coverage(pixel, ds.width, ds.height)
    if window is None:
        return [aggregate(np.array([]), np.array([]), median) for _ in range(ds.count)]
    selected = w > 0
    data = ds.read(window=window, masked=True)
    return [aggregate(band[selected], w[selected], median) for band in data]


def run(work, output, cases=()):
    output.mkdir(exist_ok=True, parents=True)
    manifest = json.loads((HERE / "holdout.json").read_text())
    for name, spec in manifest["workloads"].items():
        if cases and name not in cases:
            continue
        meta = manifest["rasters"][spec["raster"]]
        with (work / meta["path"]).open("rb") as f:
            if hashlib.file_digest(f, "sha256").hexdigest() != meta["sha256"]:
                raise ValueError(f"{name} raster changed")
        encoded = (work / "zones" / f"{name}.geojson").read_bytes()
        if hashlib.sha256(encoded).hexdigest() != spec["geojson_sha256"]:
            raise ValueError(f"{name} geometry changed")
        rows = {}
        with rasterio.open(work / meta["path"]) as ds:
            for feature in json.loads(encoded)["features"]:
                zone = feature["properties"]["zone_id"]
                if zone in rows:
                    raise ValueError(f"Duplicate ID {zone}")
                rows[zone] = measure(ds, sh.geometry.shape(feature["geometry"]), spec["stats"] == "median")
        data = (json.dumps(rows, separators=(",", ":"), allow_nan=False) + "\n").encode()
        (output / f"{name}.json").write_bytes(data)
        print(name, len(rows), sum(not band["count"] for row in rows.values() for band in row),
              hashlib.sha256(data).hexdigest(), flush=True)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--work", type=Path, required=True)
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--cases", nargs="*")
    args = p.parse_args()
    run(args.work, args.output, args.cases)

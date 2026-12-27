"""Independent lower weighted percentiles on the original, one-band holdout grids."""
from __future__ import annotations

import argparse
import hashlib
import json
import math
from pathlib import Path

from agreement import CASES, MANIFEST


PERCENT = (25, 50, 75, 95)
COLUMNS = [f"p{p}" for p in PERCENT]
SOURCES = ("three", "thirty", "drive", "retail", "hex", "admin", "boxes", "coast")
DESIGN = {
    f"ranks_{s}": dict(count=CASES[s]["count"], raster=CASES[s]["raster"], profile="percentiles",
                       source=s, width=len(COLUMNS), bands=1, mode=CASES[s]["mode"],
                       label=CASES[s]["label"])
    for s in SOURCES
}


def inverted(values, weights):
    """Treat binary64 fractions as exact, group ties, then compare integer masses."""
    if len(values) != len(weights):
        raise ValueError("Mismatched value and weight arrays")
    if len(values) == 0:
        return dict(count=0, **dict.fromkeys(COLUMNS)), None
    smallest = float(min(weights))
    if not (0 < smallest <= 1):
        raise ValueError("Expected positive cell coverage")
    # Every float in [smallest, 1] has denominator dividing this power of two.
    denominator = 1 << (53 - math.frexp(smallest)[1])
    histogram = {}
    for value, weight in zip(values, weights, strict=True):
        x, w = float(value), float(weight)
        if not (math.isfinite(x) and 0 < w <= 1):
            raise ValueError("Invalid sample or weight")
        num, den = w.as_integer_ratio()
        if denominator % den:
            raise ValueError("Unexpected binary denominator")
        histogram[x] = histogram.get(x, 0) + num * (denominator // den)
    total = sum(histogram.values())
    result = {"count": total / denominator}
    gap = total * 100
    cumulative = i = 0
    for value, weight in sorted(histogram.items()):
        before = cumulative
        cumulative += 100 * weight
        while i < len(PERCENT) and cumulative >= PERCENT[i] * total:
            target = PERCENT[i] * total
            result[COLUMNS[i]] = value
            gap = min(gap, cumulative - target, target - before)
            i += 1
        if i == len(PERCENT):
            return result, gap / (100 * total)
    raise ValueError("The histogram did not reach all four thresholds")


def measure(src, geom, block):
    import numpy as np
    import shapely as sh
    from oracle import coverage

    t = src.transform
    if src.count != 1 or t.a <= 0 or t.e >= 0 or t.b or t.d:
        raise ValueError("Expected a single, north-up band")
    grid = sh.transform(geom, lambda xy: (xy - (t.c, t.f)) / (t.a, t.e))
    window, w = coverage(grid, src.width, src.height, block=block)
    if window is None:
        return inverted([], [])
    samples = src.read(1, window=window, masked=True)
    keep = (w > 0) & ~np.ma.getmaskarray(samples)
    return inverted(samples.data[keep], w[keep])


def build(work, output, block=32):
    import rasterio
    import shapely as sh

    output.mkdir(exist_ok=True, parents=True)
    records = {}
    for name, spec in DESIGN.items():
        key = spec["source"]
        meta = MANIFEST["rasters"][spec["raster"]]
        with (work / meta["path"]).open("rb") as f:
            if hashlib.file_digest(f, "sha256").hexdigest() != meta["sha256"]:
                raise ValueError("Changed source raster")
        raw = (work / "zones" / f"{key}.geojson").read_bytes()
        if hashlib.sha256(raw).hexdigest() != CASES[key]["geojson_sha256"]:
            raise ValueError("Changed geometry or ID")
        rows, gaps = {}, []
        with rasterio.open(work / meta["path"]) as src:
            for feature in json.loads(raw)["features"]:
                zone = feature["properties"]["zone_id"]
                if zone in rows:
                    raise ValueError("Repeated zone ID")
                row, gap = measure(src, sh.geometry.shape(feature["geometry"]), block)
                rows[zone] = [row]
                if gap is not None:
                    gaps.append(gap)
        if len(rows) != spec["count"] or not gaps:
            raise ValueError("Unexpected number of zones")
        encoded = (json.dumps(rows, separators=(",", ":"), allow_nan=False) + "\n").encode()
        (output / (name + ".json")).write_bytes(encoded)
        records[name] = dict(sha256=hashlib.sha256(encoded).hexdigest(), rows=len(rows),
                             empty=len(rows)-len(gaps), smallest_relative_margin=min(gaps),
                             near_threshold=sum(x <= 1e-10 for x in gaps))
        print(name, len(rows), len(rows)-len(gaps), min(gaps), flush=True)
    return dict(design=DESIGN, percentiles=list(PERCENT), block=block, cases=records)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--work", type=Path, required=True)
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--manifest", type=Path, required=True)
    p.add_argument("--block", type=int, default=32)
    a = p.parse_args()
    receipt = build(a.work, a.output, a.block)
    a.manifest.write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")

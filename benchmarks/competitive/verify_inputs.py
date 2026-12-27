"""Verify rebuilt inputs and reference answers against the committed receipts."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

from agreement import CASES, MANIFEST, ROOT

DEFINITIONS = ROOT/"data/definitions"


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def check(path, expected):
    actual = digest(path)
    if actual != expected:
        raise ValueError(f"{path} differs from receipt, expected {expected}, got {actual}")


def check_grid(folder):
    """Validate existing sources without invoking the downloader."""
    from grid_reference import FILES, FIELDS, SHAPES, VALID
    expected=json.loads((DEFINITIONS/"grid.json").read_bytes())
    answers=expected["answers"]
    if (expected["files"]!=list(FIELDS) or list(FILES)!=list(FIELDS) or expected["valid"]!=VALID
            or set(answers)!=set(SHAPES) or FILES["count"]["sha256"]!=MANIFEST["rasters"]["buildings.tif"]["sha256"]):
        raise ValueError("Unexpected changing raster schedule")
    for name in FIELDS:
        check(folder/(name+".tif"),FILES[name]["sha256"])
    for name in SHAPES:
        check(folder/(name+".json"),answers[name]["sha256"])


def verify(work, discrete=False, scale=False, higher=False, percentiles=False, grid=False):
    from pyproj import CRS
    import pyogrio
    import shapely as sh

    frozen = work/"frozen"
    check(frozen/"holdout.json", digest(ROOT/"holdout.json"))
    for info in MANIFEST["rasters"].values():
        check(frozen / info["path"], info["sha256"])
    refs = json.loads((DEFINITIONS/"planar.json").read_text())
    if set(refs) != set(CASES):
        raise ValueError("Unexpected planar reference roster")
    for name, spec in CASES.items():
        check(work/"ref"/(name+".json"), refs[name]["sha256"])
        path = frozen/"zones"/(name+".geojson")
        check(path, spec["geojson_sha256"])
        # GPKG timestamps can differ. The exact coordinates, IDs and CRS cannot.
        features = json.loads(path.read_bytes())["features"]
        expected = [sh.geometry.shape(f["geometry"]) for f in features]
        ids = [f["properties"]["zone_id"] for f in features]
        meta, _, wkb, columns = pyogrio.raw.read(path.with_suffix(".gpkg"), columns=["zone_id"])
        crs = MANIFEST["rasters"][spec["raster"]]["crs"]
        if (len(ids) != spec["count"] or list(columns[0]) != ids or CRS(meta["crs"]) != CRS(crs)
                or not sh.equals_exact(sh.from_wkb(wkb), expected, 0).all()):
            raise ValueError(f"Geometry or ID drift in {name}")
    print("Verified", len(MANIFEST["rasters"]), "rasters and", len(refs), "geometry and answer sets")
    if higher:
        from higher import DESIGN, RECEIPT
        receipt = json.loads(RECEIPT.read_bytes())
        if receipt["design"] != DESIGN or set(receipt["cases"]) != set(DESIGN):
            raise ValueError("Unexpected additional metric plan")
        for case, info in receipt["cases"].items():
            check(work/"higher"/"ref"/(case+".json"),info["sha256"])
        check(work/"higher"/"weights.tif",receipt["weight"]["sha256"])
        print("Verified",len(DESIGN),"additional metric references and their common weight raster")
    if percentiles:
        from percentiles import DESIGN, RECEIPT, PERCENT
        receipt = json.loads(RECEIPT.read_bytes())
        if (receipt["design"] != DESIGN or set(receipt["cases"]) != set(DESIGN)
                or receipt["percentiles"] != list(PERCENT)):
            raise ValueError("Unexpected percentile plan")
        for case, info in receipt["cases"].items():
            check(work/"ranks"/"ref"/(case+".json"),info["sha256"])
        print("Verified",len(DESIGN),"lower percentile references")
    if grid:
        check_grid(work/"changing")
        print("Verified four aligned building rasters and two changing-support references")
    if discrete:
        rules = json.loads((DEFINITIONS/"discrete.json").read_text())
        for rule, cases in rules.items():
            for case, sha in cases.items():
                check(work/"discrete"/rule/(case+".json"), sha)
        print("Verified", sum(map(len, rules.values())), "discrete references")
    if scale:
        for name in ("small", "million"):
            f = work/"scale-ref"/(name+".json")
            meta = json.loads(f.read_text())
            receipt = json.loads((ROOT/"data/scale"/f.name).read_text())
            for key in ("oracle", "generator", "count", "identity", "radius", "empty", "reference"):
                if meta[key] != receipt[key]:
                    raise ValueError(f"Unexpected {key} in {f}")
            check(f.with_suffix(".npy"), receipt["reference"])
        print("Verified both scaling reference files and decoded input receipts")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--work", type=Path, required=True)
    p.add_argument("--discrete", action="store_true")
    p.add_argument("--scale", action="store_true")
    p.add_argument("--higher", action="store_true")
    p.add_argument("--percentiles", action="store_true")
    p.add_argument("--grid", action="store_true")
    args = p.parse_args()
    verify(args.work, args.discrete, args.scale, args.higher, args.percentiles, args.grid)

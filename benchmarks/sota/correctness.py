#!/usr/bin/env python3
"""Mandatory numerical correctness gate for the Skarve SOTA benchmark.

Part 1: Independent Shapely + math.fsum float64 oracle on 9 pathological synthetic
        geometries (grid-aligned, sub-pixel 0.05px, hole, MultiPolygon, negative
        values, mixed valid + NoData + NaN, thin sliver, outside/empty, large floats).
Part 2: Cross-engine validation on real public datasets (ESA WorldCover 10m COG,
        Copernicus DEM 30m UTM, WorldPop Belgium 100m, WorldPop 20-band demographics),
        including quantifying exact numerical discrepancy of Class 2 discrete engines
        relative to Class 1 exact fractional truth.

Any Class 1 engine failing pre-declared correctness thresholds on a workload is
marked disqualified for that workload in correctness.json.
"""
from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
import sys

from dispatch import ENGINE_META, RuntimeConfig, run_engine


def run_synthetic_oracle(work: Path, rt: RuntimeConfig) -> dict:
    """Create a controlled 64x64 Float32 GeoTIFF + SKV and compute independent
    exact Shapely+fsum reference values across 9 pathological polygon cases.
    """
    helper_code = r"""
import json, math, sys
from fractions import Fraction
from pathlib import Path
import numpy as np
import rasterio
from rasterio.transform import from_origin
import shapely
from shapely.geometry import MultiPolygon, Polygon, box, mapping

out_dir = Path(sys.argv[1])
out_dir.mkdir(parents=True, exist_ok=True)
W, H = 64, 64
yy, xx = np.indices((H, W))
# Mix negative, positive, fractional, large-magnitude values, NoData (-9999), and NaN
b0 = ((xx * 13.25 - yy * 7.5 + 123.456) * np.where((xx + yy) % 5 == 0, -1.0, 1.0)).astype(np.float32)
b0[(xx + yy * 3) % 11 == 0] = -9999.0
b0[(xx == 17) & (yy == 17)] = np.nan
b1 = (1e5 + xx * 0.125 + yy * 0.25).astype(np.float32)
b1[(xx * 2 + yy) % 13 == 0] = -9999.0

tif = out_dir / "oracle.tif"
with rasterio.open(
    tif, "w", driver="GTiff", width=W, height=H, count=2, dtype="float32",
    crs="EPSG:32631", transform=from_origin(500000.0, 5600064.0, 1.0, 1.0),
    nodata=-9999.0, tiled=True, blockxsize=32, blockysize=32, compress="deflate",
) as ds:
    ds.write(b0, 1)
    ds.write(b1, 2)

x0, y0 = 500000.0, 5600000.0
cases = [
    ("aligned_box", box(x0 + 4.0, y0 + 4.0, x0 + 16.0, y0 + 16.0)),
    ("fractional_box", box(x0 + 5.25, y0 + 6.75, x0 + 19.6, y0 + 21.3)),
    ("subpixel_tiny", box(x0 + 10.2, y0 + 10.3, x0 + 10.45, y0 + 10.55)),
    ("thin_sliver", box(x0 + 20.1, y0 + 5.0, x0 + 20.12, y0 + 45.0)),
    ("polygon_with_hole", box(x0 + 8.3, y0 + 8.3, x0 + 30.7, y0 + 30.7).difference(box(x0 + 14.1, y0 + 14.1, x0 + 22.9, y0 + 22.9))),
    ("multipolygon", MultiPolygon([box(x0 + 2.2, y0 + 2.2, x0 + 9.8, y0 + 9.8), box(x0 + 40.4, y0 + 40.4, x0 + 52.6, y0 + 52.6)])),
    ("nan_and_nodata", box(x0 + 15.0, y0 + 44.0, x0 + 21.0, y0 + 50.0)),
    ("partial_edge", box(x0 - 3.5, y0 + 20.0, x0 + 4.5, y0 + 30.0)),
    ("outside_empty", box(x0 + 70.0, y0 + 70.0, x0 + 75.0, y0 + 75.0)),
]

fc = {
    "type": "FeatureCollection",
    "features": [
        {"type": "Feature", "properties": {"zone_id": name}, "geometry": mapping(g)}
        for name, g in cases
    ],
}
gj = out_dir / "oracle_zones.geojson"
gj.write_text(json.dumps(fc))

import subprocess
gpkg = out_dir / "oracle_zones.gpkg"
if gpkg.exists():
    gpkg.unlink()
subprocess.run(["ogr2ogr", "-f", "GPKG", "-a_srs", "EPSG:32631", "-nln", "zones", str(gpkg), str(gj)], check=True)

# Independent Shapely + math.fsum float64 oracle
def quartiles(vals, weights):
    # Inverted CDF with exact sums of the binary64 intersection areas.
    pairs = sorted((float(v), Fraction(float(w))) for v, w in zip(vals, weights))
    total = sum(w for _, w in pairs)
    found = []
    cumulative = 0
    for value, weight in pairs:
        cumulative += weight
        while len(found) < 3 and 4 * cumulative >= (len(found) + 1) * total:
            found.append(value)
    return dict(q25=found[0], median=found[1], q50=found[1], q75=found[2])

empty = dict(sum=0.0, support=0.0, mean=None, min=None, max=None, q25=None, median=None, q50=None, q75=None)
bands_arr = [b0.astype(np.float64), b1.astype(np.float64)]
oracle_rows = []
for name, poly in cases:
    minx, miny, maxx, maxy = poly.bounds
    c0 = max(0, math.floor(minx - x0))
    c1 = min(W, math.ceil(maxx - x0))
    r0 = max(0, math.floor((y0 + H) - maxy))
    r1 = min(H, math.ceil((y0 + H) - miny))
    if c1 <= c0 or r1 <= r0:
        frac = np.zeros((0, 0), dtype=np.float64)
    else:
        rr, cc = np.mgrid[r0:r1, c0:c1]
        cells = shapely.box(x0 + cc, y0 + H - rr - 1.0, x0 + cc + 1.0, y0 + H - rr)
        frac = shapely.area(shapely.intersection(poly, cells))
    b_out = []
    for arr in bands_arr:
        if frac.size == 0:
            b_out.append(empty)
            continue
        sub = arr[r0:r1, c0:c1]
        valid = (sub != -9999.0) & np.isfinite(sub) & (frac > 0.0)
        vals = sub[valid]
        wts = frac[valid]
        if vals.size == 0:
            b_out.append(empty)
        else:
            s = math.fsum(float(v) * float(w) for v, w in zip(vals, wts))
            sup = math.fsum(float(w) for w in wts)
            b_out.append({
                "sum": s,
                "support": sup,
                "mean": s / sup,
                "min": float(vals.min()),
                "max": float(vals.max()),
                **quartiles(vals, wts),
            })
    oracle_rows.append({"zone_id": name, "bands": b_out})

print(json.dumps({"tif": str(tif), "geojson": str(gj), "gpkg": str(gpkg), "oracle_rows": oracle_rows}))
"""
    import subprocess

    oracle_dir = work / "oracle"
    proc = subprocess.run(
        [rt.competitor_python, "-c", helper_code, str(oracle_dir)],
        env=rt.competitor_env(),
        capture_output=True,
        text=True,
        check=True,
    )
    info = json.loads(proc.stdout.strip().splitlines()[-1])

    # Compile oracle SKV
    skv_path = oracle_dir / "oracle.skv"
    if skv_path.exists():
        skv_path.unlink()
    subprocess.run(
        [
            rt.skarve_python,
            str(Path(__file__).resolve().parent / "prepare_skv.py"),
            "--worker",
            "--source", info["tif"],
            "--output", str(skv_path),
            "--chunk-edge", "64",
            "--band-group", "2",
            "--payload-layout", "band",
            "--predictor", "byte_delta_v1",
        ],
        env=rt.skarve_env(),
        capture_output=True,
        text=True,
        check=True,
    )

    oracle_rows = info["oracle_rows"]
    engines = [
        ("skarve-native", info["tif"], 1e-8, 1e-10),
        ("skarve-skv", str(skv_path), 1e-9, 1e-11),
        ("skarve-skv-nosum", str(skv_path), 1e-9, 1e-11),
        ("exactextract-feature", info["tif"], 1e-5, 1e-5),
        ("exactextract-raster", info["tif"], 1e-5, 1e-5),
        ("gdal-zonal-frac-feature", info["tif"], 1e-5, 1e-5),
        ("gdal-zonal-frac-raster", info["tif"], 1e-5, 1e-5),
        ("terra-exact", info["tif"], 1e-5, 1e-5),
        ("gdal-zonal-default", info["tif"], None, None),
        ("rasterstats-center", info["tif"], None, None),
        ("rasterio-mask", info["tif"], None, None),
    ]

    results = {}
    native_rows = None
    for eng, rpath, abs_tol, rel_tol in engines:
        def measure(profile):
            return run_engine(
                rt, engine=eng, raster=rpath, zones_geojson=info["geojson"], zones_gpkg=info["gpkg"],
                crs="EPSG:32631", mode="batch", stat_profile=profile, bands="all", band_count=2,
                return_rows=True,
            )

        res = measure("standard5")
        if not res.get("ok"):
            results[eng] = {"ok": False, "passed": False, "error": res.get("error") or res.get("reason")}
            continue
        # Section 3 of the protocol tests SKV against the verified native
        # result. If native failed, still compare SKV to the independent oracle.
        reference = native_rows if eng.startswith("skarve-skv") and native_rows else oracle_rows
        cmp = compare_rows(res.get("rows", []), reference, abs_tol=abs_tol, rel_tol=rel_tol,
                           additive=eng.startswith("skarve-"))
        if eng == "skarve-native" and cmp["passed"]:
            native_rows = res["rows"]
        results[eng] = {
            "ok": True,
            "accuracy_class": ENGINE_META[eng]["accuracy_class"],
            **cmp,
        }
        # A match for sums and means does not establish that the engines use
        # the same definition of a quartile. Keep this check profile-specific.
        if eng.startswith(("skarve-", "exactextract-")):
            ranks = measure("quantile")
            check = compare_rows(ranks.get("rows", []), oracle_rows, abs_tol=0, rel_tol=0,
                                 fields=("median", "q25", "q50", "q75"))
            if not ranks.get("ok"):
                check["error"] = ranks.get("error") or ranks.get("reason")
                check["passed"] = False
            results[eng]["quartiles"] = check
            if eng.startswith("skarve-"):
                results[eng]["passed"] = cmp["passed"] and check["passed"]
    return {"cases": [r["zone_id"] for r in oracle_rows], "engines": results}


def finite_number(value) -> bool:
    try:
        return type(value) in (int, float) and math.isfinite(value)
    except OverflowError:  # an integer outside the float64 range
        return False


def compare_rows(
    actual_rows: list[dict],
    ref_rows: list[dict],
    *,
    abs_tol: float | None,
    rel_tol: float | None,
    additive: bool = False,
    fields: tuple[str, ...] = ("sum", "support", "mean", "min", "max"),
) -> dict:
    """Compare every zone, band and statistic. Keep only a sample of the errors."""
    if (abs_tol is None) != (rel_tol is None) or any(
        v is not None and (not finite_number(v) or v < 0) for v in (abs_tol, rel_tol)
    ):
        raise ValueError("Supply both nonnegative finite tolerances or neither")
    max_abs = dict.fromkeys(fields, 0.0)
    max_rel = dict.fromkeys(fields, 0.0)
    samples = []
    compared_slots = null_mismatches = mismatch_count = 0

    def mismatch(**details):
        nonlocal mismatch_count
        mismatch_count += 1
        if len(samples) < 10:
            samples.append(details)

    def index(rows, side):
        result = {}
        if not isinstance(rows, list):
            mismatch(error="invalid_rows", side=side)
            return result
        for row in rows:
            zid = row.get("zone_id") if isinstance(row, dict) else None
            if not isinstance(zid, str) or not zid:
                mismatch(error="invalid_zone_id", side=side)
            elif zid in result:
                mismatch(error="duplicate_zone", side=side, zone_id=zid)
            else:
                result[zid] = row.get("bands")
        return result

    ref_map = index(ref_rows, "reference")
    act_map = index(actual_rows, "actual")
    if not ref_map:
        mismatch(error="empty_reference")
    for zid in act_map:
        if zid not in ref_map:
            mismatch(error="unexpected_zone", zone_id=zid)
    for zid, rbanks in ref_map.items():
        abanks = act_map.get(zid)
        if (not isinstance(rbanks, list) or not rbanks or not isinstance(abanks, list)
                or len(abanks) != len(rbanks)):
            mismatch(zone_id=zid, error="missing_zone_or_band_count")
            continue
        for bi, (ab, rb) in enumerate(zip(abanks, rbanks)):
            if not isinstance(ab, dict) or not isinstance(rb, dict):
                mismatch(zone_id=zid, band=bi, error="invalid_band")
                continue
            for field in fields:
                where = dict(zone_id=zid, band=bi, field=field)
                if field not in rb or field not in ab:
                    mismatch(**where, error="missing_field")
                    continue
                av, rv = ab[field], rb[field]
                compared_slots += 1
                if any(v is not None and not finite_number(v)
                       for v in (av, rv)):
                    mismatch(**where, error="invalid_number")
                    continue
                if field == "support" and any(v is not None and v < 0 for v in (av, rv)):
                    mismatch(**where, error="negative_support")
                    continue
                if av is None or rv is None:
                    if "support" not in fields and av is rv is None:
                        continue
                    # Some engines give an empty sum as null. A valid sum can
                    # also be zero, so require zero support on both sides.
                    if ab.get("support") == rb.get("support") == 0:
                        if field == "sum" and av in (None, 0) and rv in (None, 0):
                            continue
                        if field in ("mean", "min", "max") and av is rv is None:
                            continue
                    null_mismatches += 1
                    mismatch(**where, actual=av, ref=rv)
                    continue
                ae = abs(av - rv)
                re = ae / abs(rv) if finite_number(ae) and abs(rv) > 1e-12 else ae
                if not finite_number(ae) or not finite_number(re):
                    mismatch(**where, error="nonfinite_error")
                    continue
                max_abs[field] = max(max_abs[field], ae)
                max_rel[field] = max(max_rel[field], re)
                if abs_tol is not None and rel_tol is not None:
                    relative = rel_tol * abs(rv)
                    limit = abs_tol + relative if additive else max(abs_tol, relative)
                    if ae > limit:
                        mismatch(**where, actual=av, ref=rv, abs_err=ae, rel_err=re)

    # Discrete engines can miss pixels that have a fractional overlap.
    # Missing rows, broken schemas and nonfinite numbers are still failures.
    passed = mismatch_count == 0
    if abs_tol is None and mismatch_count == null_mismatches:
        passed = None
    return {
        "passed": passed,
        "compared_slots": compared_slots,
        "null_mismatches": null_mismatches,
        "mismatch_count": mismatch_count,
        "max_abs_err": max_abs,
        "max_rel_err": max_rel,
        "sample_mismatches": samples,
    }


def run_real_checks(work: Path, out: Path, rt: RuntimeConfig) -> dict:
    manifest = json.loads((out / "dataset_manifest.json").read_text())
    skv_prep = json.loads((out / "skv_preparation.json").read_text())["artifacts"]
    rasters = manifest["rasters"]
    workloads = manifest["workloads"]

    checks = [
        ("worldcover_10m_scale10km", "worldcover_10m_cog", "wc_scale_10km", "worldcover_10m_cog", "all", 1, "single", "standard5"),
        ("copernicus_dem_medium12km", "copernicus_dem_30m_utm", "dem_single_medium_12km", "copernicus_dem_30m_utm", "all", 1, "single", "standard5"),
        ("copernicus_dem_admin_batch", "copernicus_dem_30m_utm", "dem_batch_admin", "copernicus_dem_30m_utm", "all", 1, "batch", "standard5"),
        ("worldpop_100m_medium15km", "worldpop_bel_100m", "wp_single_medium_15km", "worldpop_bel_100m", "all", 1, "single", "standard5"),
        ("worldpop_20band_medium15km", "worldpop_bel_20band", "wp_single_medium_15km", "worldpop_bel_20band_band", "all", 20, "single", "standard5"),
        ("worldpop_20band_rowgroup", "worldpop_bel_20band", "wp_single_medium_15km", "worldpop_bel_20band_rowgroup", "all", 20, "single", "standard5"),
    ]

    report = {}
    for cid, dsid, wid, skv_key, bands, bcount, mode, stat_profile in checks:
        rmeta = rasters[dsid]
        wmeta = workloads[wid]
        print(f"[correctness] Real check {cid} ({dsid} / {wid})...", flush=True)
        skv_path = skv_prep[skv_key]["output"]
        expected = set(wmeta["zone_ids"])
        eng_out = report[cid] = {}

        def measure(engine, raster):
            return run_engine(
                rt, engine=engine, raster=raster, zones_geojson=wmeta["geojson"],
                zones_gpkg=wmeta["gpkg"], crs=rmeta["crs"], mode=mode,
                stat_profile=stat_profile, bands=bands, band_count=bcount, return_rows=True,
            )

        # A fallback lets us diagnose other engines, but cannot clear a failed reference.
        for ref_engine, path in [("skarve-native", rmeta["path"]), ("skarve-skv-nosum", skv_path)]:
            result = measure(ref_engine, path)
            ref_rows = result.get("rows") or []
            error = result.get("error") or result.get("reason")
            if result.get("ok"):
                check = compare_rows(ref_rows, ref_rows, abs_tol=0, rel_tol=0)
                if (check["passed"] and {r["zone_id"] for r in ref_rows} == expected
                        and len(ref_rows) == wmeta["count"] and all(len(r["bands"]) == bcount for r in ref_rows)):
                    eng_out[ref_engine] = {"ok": True, "passed": True, "role": "reference"}
                    break
                error = "Reference has invalid zones, bands or statistics"
            eng_out[ref_engine] = {"ok": False, "passed": False, "error": error}
        else:
            continue
        if cid == "worldpop_20band_rowgroup":
            eng_specs = [
                ("skarve-skv-rowgroup", skv_path, 1e-9, 1e-9),
            ]
        else:
            eng_specs = [
                ("skarve-native-mt", rmeta["path"], 1e-12, 1e-12),
                ("skarve-skv", skv_path, 1e-9, 1e-9),
                ("skarve-skv-mt", skv_path, 1e-12, 1e-12),
                ("skarve-skv-nosum", skv_path, 1e-9, 1e-9),
                ("exactextract-feature", rmeta["path"], 1e-4, 1e-4),
                ("exactextract-raster", rmeta["path"], 1e-4, 1e-4),
                ("gdal-zonal-frac-feature", rmeta["path"], 1e-4, 1e-4),
                ("gdal-zonal-frac-raster", rmeta["path"], 1e-4, 1e-4),
                ("gdal-zonal-frac-mt", rmeta["path"], 1e-4, 1e-4),
                ("gdal-zonal-default", rmeta["path"], None, None),
                ("rasterstats-center", rmeta["path"], None, None),
                ("rasterio-mask", rmeta["path"], None, None),
            ]
            if mode == "single":
                eng_specs.append(("terra-exact", rmeta["path"], 1e-4, 1e-4))

        for eng, rpath, atol, rtol in eng_specs:
            if eng in eng_out:
                continue
            res = measure(eng, rpath)
            if not res.get("ok"):
                eng_out[eng] = {"ok": False, "passed": False, "error": res.get("error") or res.get("reason")}
                continue
            cmp = compare_rows(res.get("rows", []), ref_rows, abs_tol=atol, rel_tol=rtol)
            eng_out[eng] = {"ok": True, "accuracy_class": ENGINE_META[eng]["accuracy_class"], **cmp}
            status = "PASS" if cmp["passed"] else ("CLASS2-MEASURED" if cmp["passed"] is None else "FAIL")
            print(f"  {eng:26s} -> {status} (max_rel_sum={cmp['max_rel_err']['sum']:.2e}, max_rel_mean={cmp['max_rel_err']['mean']:.2e})", flush=True)
    return report


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--skarve-python", default=sys.executable)
    parser.add_argument("--competitor-python", required=True)
    parser.add_argument("--competitor-gdal", default="gdal")
    parser.add_argument("--competitor-rscript", default=None)
    args = parser.parse_args()

    rt = RuntimeConfig(
        skarve_python=args.skarve_python,
        competitor_python=args.competitor_python,
        competitor_gdal=args.competitor_gdal,
        competitor_rscript=args.competitor_rscript,
    )

    print("[correctness] Running independent Shapely float64 oracle on 9 pathological cases...", flush=True)
    oracle = run_synthetic_oracle(args.work.resolve(), rt)
    for eng, info in oracle["engines"].items():
        status = "PASS" if info.get("passed") else ("CLASS2" if info.get("passed") is None and info.get("ok") else "FAIL")
        max_rel = (info.get("max_rel_err") or {}).get("sum", "n/a")
        print(f"  [oracle] {eng:26s} -> {status} (max_rel_sum={max_rel})", flush=True)

    real = run_real_checks(args.work.resolve(), args.out.resolve(), rt)

    # Report external tools' failures, but only stop the run for Skarve failures.
    disqualified: dict[str, list[str]] = {}
    for cid, engines in [("synthetic_oracle", oracle["engines"]), *real.items()]:
        for eng, info in engines.items():
            if ENGINE_META[eng]["accuracy_class"].startswith("class1_") and not info.get("passed"):
                disqualified.setdefault(eng, []).append(cid)

    payload = {
        "schema": "skarve_sota_correctness_v1",
        "synthetic_oracle": oracle,
        "real_checks": real,
        "class1_disqualified": disqualified,
        "all_class1_passed": len(disqualified) == 0,
    }
    (args.out.resolve() / "correctness.json").write_text(json.dumps(payload, indent=2, allow_nan=False) + "\n")
    print(f"[correctness] Complete. all_class1_passed={payload['all_class1_passed']}, disqualified={disqualified}", flush=True)
    failed = [eng for eng in disqualified if ENGINE_META[eng]["family"] == "skarve"]
    for engine in failed:
        print(f"::error::{engine} failed the numerical checks for {', '.join(disqualified[engine])}")
    return int(bool(failed))


if __name__ == "__main__":
    raise SystemExit(main())

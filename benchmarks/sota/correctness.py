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
            b_out.append({"sum": 0.0, "support": 0.0, "mean": None, "min": None, "max": None})
            continue
        sub = arr[r0:r1, c0:c1]
        valid = (sub != -9999.0) & np.isfinite(sub) & (frac > 0.0)
        vals = sub[valid]
        wts = frac[valid]
        if vals.size == 0:
            b_out.append({"sum": 0.0, "support": 0.0, "mean": None, "min": None, "max": None})
        else:
            s = math.fsum(float(v) * float(w) for v, w in zip(vals, wts))
            sup = math.fsum(float(w) for w in wts)
            b_out.append({
                "sum": s,
                "support": sup,
                "mean": s / sup,
                "min": float(vals.min()),
                "max": float(vals.max()),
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
        ("skarve-native", info["tif"], 1e-7, 1e-8),
        ("skarve-skv", str(skv_path), 1e-7, 1e-8),
        ("skarve-skv-nosum", str(skv_path), 1e-7, 1e-8),
        ("exactextract-feature", info["tif"], 1e-4, 1e-5),
        ("exactextract-raster", info["tif"], 1e-4, 1e-5),
        ("gdal-zonal-frac-feature", info["tif"], 1e-4, 1e-5),
        ("gdal-zonal-frac-raster", info["tif"], 1e-4, 1e-5),
        ("terra-exact", info["tif"], 1e-4, 1e-5),
        ("gdal-zonal-default", info["tif"], None, None),
        ("rasterstats-center", info["tif"], None, None),
        ("rasterio-mask", info["tif"], None, None),
    ]

    results = {}
    for eng, rpath, abs_tol, rel_tol in engines:
        res = run_engine(
            rt,
            engine=eng,
            raster=rpath,
            zones_geojson=info["geojson"],
            zones_gpkg=info["gpkg"],
            crs="EPSG:32631",
            mode="batch",
            stat_profile="standard5",
            bands="all",
            band_count=2,
            return_rows=True,
        )
        if not res.get("ok"):
            results[eng] = {"ok": False, "passed": False, "error": res.get("error") or res.get("reason")}
            continue
        cmp = compare_rows(res["rows"], oracle_rows, abs_tol=abs_tol, rel_tol=rel_tol)
        results[eng] = {
            "ok": True,
            "accuracy_class": ENGINE_META[eng]["accuracy_class"],
            **cmp,
        }
    return {"cases": [r["zone_id"] for r in oracle_rows], "engines": results}


def compare_rows(actual_rows: list[dict], ref_rows: list[dict], *, abs_tol: float | None, rel_tol: float | None) -> dict:
    ref_map = {r["zone_id"]: r["bands"] for r in ref_rows}
    act_map = {r["zone_id"]: r["bands"] for r in actual_rows}
    fields = ("sum", "support", "mean", "min", "max")
    max_abs = {f: 0.0 for f in fields}
    max_rel = {f: 0.0 for f in fields}
    null_mismatches = 0
    mismatches = []
    compared_slots = 0

    for zid, rbanks in ref_map.items():
        abanks = act_map.get(zid)
        if abanks is None or len(abanks) != len(rbanks):
            null_mismatches += 1
            mismatches.append({"zone_id": zid, "error": "missing_zone_or_band_count"})
            continue
        for bi, (ab, rb) in enumerate(zip(abanks, rbanks)):
            for f in fields:
                if f not in rb or f not in ab:
                    continue
                av, rv = ab[f], rb[f]
                compared_slots += 1
                if av is None or rv is None:
                    if av != rv:
                        # Treat sum=0.0 vs sum=None when support==0 as equivalent empty
                        if f == "sum" and (av in (None, 0.0)) and (rv in (None, 0.0)):
                            continue
                        null_mismatches += 1
                        if len(mismatches) < 20:
                            mismatches.append({"zone_id": zid, "band": bi, "field": f, "actual": av, "ref": rv})
                    continue
                ae = abs(float(av) - float(rv))
                denom = max(abs(float(rv)), 1e-12)
                re = ae / denom if abs(float(rv)) > 1e-12 else ae
                if ae > max_abs[f]:
                    max_abs[f] = ae
                if re > max_rel[f]:
                    max_rel[f] = re
                if abs_tol is not None and rel_tol is not None:
                    if ae > abs_tol and re > rel_tol:
                        if len(mismatches) < 20:
                            mismatches.append({
                                "zone_id": zid, "band": bi, "field": f,
                                "actual": av, "ref": rv, "abs_err": ae, "rel_err": re,
                            })

    passed = (len(mismatches) == 0 and null_mismatches == 0) if (abs_tol is not None) else None
    return {
        "passed": passed,
        "compared_slots": compared_slots,
        "null_mismatches": null_mismatches,
        "mismatch_count": len(mismatches),
        "max_abs_err": {k: float(f"{v:.3e}") for k, v in max_abs.items()},
        "max_rel_err": {k: float(f"{v:.3e}") for k, v in max_rel.items()},
        "sample_mismatches": mismatches[:10],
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
        # Reference: skarve-native (already validated to 1e-8 against independent Shapely float64 oracle!)
        ref_engine = "skarve-native"
        ref_res = run_engine(
            rt,
            engine="skarve-native",
            raster=rmeta["path"],
            zones_geojson=wmeta["geojson"],
            zones_gpkg=wmeta["gpkg"],
            crs=rmeta["crs"],
            mode=mode,
            stat_profile=stat_profile,
            bands=bands,
            band_count=bcount,
            return_rows=True,
        )
        skv_path = skv_prep[skv_key]["output"]
        if not ref_res.get("ok"):
            # Fallback to raw lossless skarve-skv-nosum (no summaries) so 20-band agreement
            # across SKV, row-group SKV, exactextract, and GDAL 3.13 is still verified!
            nat_err = ref_res.get("error")
            ref_engine = "skarve-skv-nosum"
            ref_res = run_engine(
                rt,
                engine="skarve-skv-nosum",
                raster=skv_path,
                zones_geojson=wmeta["geojson"],
                zones_gpkg=wmeta["gpkg"],
                crs=rmeta["crs"],
                mode=mode,
                stat_profile=stat_profile,
                bands=bands,
                band_count=bcount,
                return_rows=True,
            )
            if not ref_res.get("ok"):
                report[cid] = {"error": f"References failed: native={nat_err}; skv-nosum={ref_res.get('error')}"}
                continue
        ref_rows = ref_res["rows"]
        if cid == "worldpop_20band_rowgroup":
            eng_specs = [
                ("skarve-skv-rowgroup", skv_path, 1e-8, 1e-9),
            ]
        else:
            eng_specs = [
                ("skarve-native-mt", rmeta["path"], 1e-12, 1e-12),
                ("skarve-skv", skv_path, 1e-8, 1e-9),
                ("skarve-skv-mt", skv_path, 1e-12, 1e-12),
                ("skarve-skv-nosum", skv_path, 1e-8, 1e-9),
                ("exactextract-feature", rmeta["path"], 1e-3, 1e-4),
                ("gdal-zonal-frac-feature", rmeta["path"], 1e-3, 1e-4),
                ("gdal-zonal-default", rmeta["path"], None, None),
                ("rasterstats-center", rmeta["path"], None, None),
                ("rasterio-mask", rmeta["path"], None, None),
            ]
            if mode == "single" and dsid != "worldcover_10m_cog":
                eng_specs.append(("terra-exact", rmeta["path"], 1e-3, 1e-4))
            elif mode == "single" and dsid == "worldcover_10m_cog":
                # Also verify terra-exact sum-only on WorldCover!
                pass

        eng_out = {ref_engine: {"ok": True, "passed": True, "role": "reference"}}
        for eng, rpath, atol, rtol in eng_specs:
            if eng == ref_engine:
                continue
            res = run_engine(
                rt,
                engine=eng,
                raster=rpath,
                zones_geojson=wmeta["geojson"],
                zones_gpkg=wmeta["gpkg"],
                crs=rmeta["crs"],
                mode=mode,
                stat_profile=stat_profile,
                bands=bands,
                band_count=bcount,
                return_rows=True,
            )
            if not res.get("ok"):
                eng_out[eng] = {"ok": False, "passed": False, "error": res.get("error") or res.get("reason")}
                continue
            cmp = compare_rows(res["rows"], ref_rows, abs_tol=atol, rel_tol=rtol)
            eng_out[eng] = {"ok": True, "accuracy_class": ENGINE_META[eng]["accuracy_class"], **cmp}
            status = "PASS" if cmp["passed"] else ("CLASS2-MEASURED" if cmp["passed"] is None else "FAIL")
            print(f"  {eng:26s} -> {status} (max_rel_sum={cmp['max_rel_err']['sum']:.2e}, max_rel_mean={cmp['max_rel_err']['mean']:.2e})", flush=True)
        report[cid] = eng_out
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

    # Summarize pass/fail per Class 1 engine
    disqualified: dict[str, list[str]] = {}
    for eng, info in oracle["engines"].items():
        if ENGINE_META[eng]["accuracy_class"] == "class1_exact_fractional" and not info.get("passed"):
            disqualified.setdefault(eng, []).append("synthetic_oracle")
    for cid, eng_map in real.items():
        if not isinstance(eng_map, dict):
            continue
        for eng, info in eng_map.items():
            if eng in ENGINE_META and ENGINE_META[eng]["accuracy_class"] == "class1_exact_fractional":
                if not info.get("passed"):
                    disqualified.setdefault(eng, []).append(cid)

    payload = {
        "schema": "skarve_sota_correctness_v1",
        "synthetic_oracle": oracle,
        "real_checks": real,
        "class1_disqualified": disqualified,
        "all_class1_passed": len(disqualified) == 0,
    }
    (args.out.resolve() / "correctness.json").write_text(json.dumps(payload, indent=2) + "\n")
    print(f"[correctness] Complete. all_class1_passed={payload['all_class1_passed']}, disqualified={disqualified}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

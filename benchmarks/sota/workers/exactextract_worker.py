#!/usr/bin/env python3
"""Process-isolated upstream exactextract (C++ core via Python) benchmark worker.

Supports feature-sequential and raster-sequential strategies, single/repeated/batch
modes, single and multi-band rasters, local files and /vsicurl/ remote COGs.
"""
from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
import sys
import time


def read_vmhwm_kb() -> int:
    try:
        for line in Path("/proc/self/status").read_text().splitlines():
            if line.startswith("VmHWM:"):
                return int(line.split()[1])
    except Exception:
        pass
    import resource
    return int(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)


def clean_num(v):
    if v is None:
        return None
    if isinstance(v, (int, float)):
        if math.isnan(v) or not math.isfinite(v):
            return None
        return float(v)
    return v


def ordered_properties(results: list, zone_ids: list[str]) -> list[dict]:
    """Keep the caller's order without discarding duplicate or unexpected answers."""
    by_id = {}
    for result in results:
        props = result["properties"]
        zid = str(props["zone_id"])
        if zid in by_id:
            raise ValueError(f"duplicate exactextract zone {zid!r}")
        by_id[zid] = props
    if len(by_id) != len(zone_ids) or by_id.keys() != set(zone_ids):
        raise ValueError("exactextract did not return one result per input zone")
    return [by_id[zid] for zid in zone_ids]


def extract_band_dict(props: dict, prefix: str, stat_profile: str) -> dict:
    def g(name: str):
        key = f"{prefix}{name}"
        if key in props:
            return clean_num(props[key])
        raise ValueError(f"exactextract omitted {key!r}")

    if stat_profile == "sum_only":
        return {"sum": g("sum")}
    if stat_profile == "quantile":
        # exactextract names quantile(q=0.25) as 'quantile_25' or 'quantile(q=0.25)'
        def quantile(p):
            names = (f"q{p}", f"quantile_{p}", f"quantile(q=0.{p})")
            for name in names:
                if f"{prefix}{name}" in props:
                    return g(name)
            raise ValueError(f"exactextract omitted {prefix}q{p}")

        med = g("median")
        return {"median": med, "q25": quantile(25), "q50": med, "q75": quantile(75)}
    sup = g("count")
    mean_v = g("mean")
    min_v = g("min")
    max_v = g("max")
    if sup == 0.0:
        mean_v = None
        min_v = None
        max_v = None
    return {
        "sum": g("sum"),
        "support": sup,
        "mean": mean_v,
        "min": min_v,
        "max": max_v,
    }


def main() -> int:
    t_proc_start = time.perf_counter()
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", required=True)
    parser.add_argument("--raster", required=True)
    parser.add_argument("--zones-geojson", required=True)
    parser.add_argument("--crs", required=True)
    parser.add_argument("--mode", choices=["single", "repeated", "batch"], required=True)
    parser.add_argument("--strategy", choices=["feature-sequential", "raster-sequential"], default="feature-sequential")
    parser.add_argument("--stat-profile", choices=["standard5", "sum_only", "quantile"], default="standard5")
    parser.add_argument("--bands", default="all")
    parser.add_argument("--return-rows", action="store_true")
    args = parser.parse_args()

    import exactextract
    from exactextract.feature import JSONFeatureSource
    from exactextract.raster import RasterioRasterSource
    import rasterio

    fc = json.loads(Path(args.zones_geojson).read_text())
    features_raw = fc["features"][:1] if args.mode == "single" else fc["features"]
    for f in features_raw:
        f["properties"]["zone_id"] = str(f["properties"]["zone_id"])

    if args.stat_profile == "sum_only":
        ops = ["sum"]
    elif args.stat_profile == "quantile":
        # exactextract appends the percentile itself. Explicit names become
        # q25_25 etc. and collide across bands.
        ops = ["median", "quantile(q=0.25)", "quantile(q=0.75)"]
    else:
        ops = ["sum", "count", "mean", "min", "max"]

    raster_loc = args.raster
    if raster_loc.startswith("http://") or raster_loc.startswith("https://"):
        raster_loc = "/vsicurl/" + raster_loc

    rows = []
    per_query_ms = []
    extra: dict = {"strategy": args.strategy}

    t0 = time.perf_counter()
    c0 = time.process_time()

    env_opts = {
        "GDAL_CACHEMAX": 64 << 20,
        "GDAL_NUM_THREADS": "1",
        "GDAL_DISABLE_READDIR_ON_OPEN": "EMPTY_DIR",
        "CPL_VSIL_CURL_ALLOWED_EXTENSIONS": ".tif,.TIF",
        "VSI_CACHE": "TRUE",
    }

    with rasterio.Env(**env_opts), rasterio.open(raster_loc) as ds:
        if args.bands == "all":
            band_indices = list(range(ds.count))
        else:
            band_indices = [int(x) for x in args.bands.split(",") if x.strip()]
        srs_wkt = ds.crs.wkt if ds.crs else args.crs

        if len(band_indices) == 1:
            readers = RasterioRasterSource(ds, band_indices[0] + 1)
            prefixes = [""]
        else:
            readers = [
                RasterioRasterSource(ds, b + 1, name=f"b{i}")
                for i, b in enumerate(band_indices)
            ]
            prefixes = [f"b{i}_" for i in range(len(band_indices))]

        if args.mode == "single":
            fsrc = JSONFeatureSource([features_raw[0]], srs_wkt=srs_wkt)
            res = exactextract.exact_extract(
                readers,
                fsrc,
                ops,
                strategy=args.strategy,
                include_cols=["zone_id"],
                max_cells_in_memory=16_000_000,
            )
            [props] = ordered_properties(res, [features_raw[0]["properties"]["zone_id"]])
            rows.append({
                "zone_id": str(props["zone_id"]),
                "bands": [extract_band_dict(props, pref, args.stat_profile) for pref in prefixes],
            })
        elif args.mode == "repeated":
            extra["open_ms"] = round((time.perf_counter() - t0) * 1000.0, 3)
            for feat in features_raw:
                tq0 = time.perf_counter()
                fsrc = JSONFeatureSource([feat], srs_wkt=srs_wkt)
                res = exactextract.exact_extract(
                    readers,
                    fsrc,
                    ops,
                    strategy=args.strategy,
                    include_cols=["zone_id"],
                    max_cells_in_memory=16_000_000,
                )
                per_query_ms.append(round((time.perf_counter() - tq0) * 1000.0, 4))
                [props] = ordered_properties(res, [feat["properties"]["zone_id"]])
                if args.return_rows:
                    rows.append({
                        "zone_id": str(props["zone_id"]),
                        "bands": [extract_band_dict(props, pref, args.stat_profile) for pref in prefixes],
                    })
        elif args.mode == "batch":
            fsrc = JSONFeatureSource(features_raw, srs_wkt=srs_wkt)
            res = exactextract.exact_extract(
                readers,
                fsrc,
                ops,
                strategy=args.strategy,
                include_cols=["zone_id"],
                max_cells_in_memory=16_000_000,
            )
            zone_ids = [feat["properties"]["zone_id"] for feat in features_raw]
            for props in ordered_properties(res, zone_ids):
                rows.append({
                    "zone_id": str(props["zone_id"]),
                    "bands": [extract_band_dict(props, pref, args.stat_profile) for pref in prefixes],
                })

    compute_wall_ms = (time.perf_counter() - t0) * 1000.0
    cpu_ms = (time.process_time() - c0) * 1000.0
    total_wall_ms = (time.perf_counter() - t_proc_start) * 1000.0
    peak_rss_mib = read_vmhwm_kb() / 1024.0

    out = {
        "engine": args.engine,
        "ok": True,
        "compute_wall_ms": round(compute_wall_ms, 4),
        "total_wall_ms": round(total_wall_ms, 4),
        "cpu_ms": round(cpu_ms, 4),
        "peak_rss_mib": round(peak_rss_mib, 2),
        "zone_count": len(features_raw),
        "per_query_ms": per_query_ms,
        "extra": extra,
    }
    if args.return_rows:
        out["rows"] = rows
    print(json.dumps(out, allow_nan=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

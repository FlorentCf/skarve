#!/usr/bin/env python3
"""Process-isolated Class 2 (discrete center-pixel) benchmark worker:
- rasterstats-center: rasterstats.zonal_stats(..., all_touched=False)
- rasterio-mask: rasterio.mask.mask + NumPy vector reduction (reads all bands at once)
"""
from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
import resource
import sys
import time


def read_vmhwm_kb() -> int:
    try:
        for line in Path("/proc/self/status").read_text().splitlines():
            if line.startswith("VmHWM:"):
                return int(line.split()[1])
    except Exception:
        pass
    return int(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)


def clean_num(v):
    if v is None:
        return None
    f = float(v)
    return None if (math.isnan(f) or not math.isfinite(f)) else f


def reduce_masked_band(arr, nodata, stat_profile: str) -> dict:
    import numpy as np

    # arr is a numpy MaskedArray of shape (H, W)
    valid = ~np.ma.getmaskarray(arr)
    data = np.asarray(arr.data, dtype=np.float64)
    if nodata is not None and math.isfinite(float(nodata)):
        valid &= data != float(nodata)
    valid &= np.isfinite(data)
    vals = data[valid]
    cnt = int(vals.size)
    if stat_profile == "sum_only":
        return {"sum": float(np.sum(vals)) if cnt else 0.0}
    if stat_profile == "quantile":
        if cnt == 0:
            return {"median": None, "q25": None, "q50": None, "q75": None}
        q25, q50, q75 = np.percentile(vals, [25.0, 50.0, 75.0])
        return {"median": float(q50), "q25": float(q25), "q50": float(q50), "q75": float(q75)}
    if cnt == 0:
        return {"sum": 0.0, "support": 0.0, "mean": None, "min": None, "max": None}
    s = float(np.sum(vals))
    return {
        "sum": s,
        "support": float(cnt),
        "mean": s / cnt,
        "min": float(np.min(vals)),
        "max": float(np.max(vals)),
    }


def main() -> int:
    t_proc_start = time.perf_counter()
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", choices=["rasterstats-center", "rasterio-mask"], required=True)
    parser.add_argument("--raster", required=True)
    parser.add_argument("--zones-geojson", required=True)
    parser.add_argument("--crs", required=True)
    parser.add_argument("--mode", choices=["single", "repeated", "batch"], required=True)
    parser.add_argument("--stat-profile", choices=["standard5", "sum_only", "quantile"], default="standard5")
    parser.add_argument("--bands", default="all")
    parser.add_argument("--return-rows", action="store_true")
    args = parser.parse_args()

    import numpy as np
    import rasterio
    from rasterio.mask import mask as rio_mask

    if args.engine == "rasterstats-center":
        from rasterstats import zonal_stats
    t0 = time.perf_counter()
    c0 = time.process_time()
    fc = json.loads(Path(args.zones_geojson).read_text())
    features_raw = fc["features"]
    geoms = [f["geometry"] for f in features_raw]
    zone_ids = [str(f["properties"]["zone_id"]) for f in features_raw]
    if args.mode == "single":
        geoms = geoms[:1]
        zone_ids = zone_ids[:1]

    raster_loc = args.raster
    if raster_loc.startswith("http://") or raster_loc.startswith("https://"):
        raster_loc = "/vsicurl/" + raster_loc

    env_opts = {
        "GDAL_CACHEMAX": 64 << 20,
        "GDAL_NUM_THREADS": "1",
        "GDAL_DISABLE_READDIR_ON_OPEN": "EMPTY_DIR",
        "CPL_VSIL_CURL_ALLOWED_EXTENSIONS": ".tif,.TIF",
        "VSI_CACHE": "TRUE",
    }

    rows = []
    per_query_ms = []
    if args.engine == "rasterstats-center":
        if args.stat_profile == "sum_only":
            rs_stats = ["sum"]
        elif args.stat_profile == "quantile":
            rs_stats = ["median", "percentile_25", "percentile_75"]
        else:
            rs_stats = ["sum", "count", "mean", "min", "max"]

        with rasterio.Env(**env_opts):
            with rasterio.open(raster_loc) as ds:
                band_indices = list(range(ds.count)) if args.bands == "all" else [int(x) for x in args.bands.split(",") if x.strip()]
            if args.mode == "repeated":
                for zid, geom in zip(zone_ids, geoms):
                    tq0 = time.perf_counter()
                    b_out = []
                    for b in band_indices:
                        r = zonal_stats([geom], raster_loc, band=b + 1, stats=rs_stats, all_touched=False)[0]
                        if args.stat_profile == "sum_only":
                            b_out.append({"sum": clean_num(r.get("sum")) or 0.0})
                        elif args.stat_profile == "quantile":
                            b_out.append({
                                "median": clean_num(r.get("median")),
                                "q25": clean_num(r.get("percentile_25")),
                                "q50": clean_num(r.get("median")),
                                "q75": clean_num(r.get("percentile_75")),
                            })
                        else:
                            cnt = clean_num(r.get("count")) or 0.0
                            b_out.append({
                                "sum": clean_num(r.get("sum")) if cnt > 0 else 0.0,
                                "support": cnt,
                                "mean": clean_num(r.get("mean")) if cnt > 0 else None,
                                "min": clean_num(r.get("min")) if cnt > 0 else None,
                                "max": clean_num(r.get("max")) if cnt > 0 else None,
                            })
                    per_query_ms.append(round((time.perf_counter() - tq0) * 1000.0, 4))
                    if args.return_rows:
                        rows.append({"zone_id": zid, "bands": b_out})
            else:
                per_band_results = [
                    zonal_stats(geoms, raster_loc, band=b + 1, stats=rs_stats, all_touched=False)
                    for b in band_indices
                ]
                for zi, zid in enumerate(zone_ids):
                    b_out = []
                    for bi in range(len(band_indices)):
                        r = per_band_results[bi][zi]
                        if args.stat_profile == "sum_only":
                            b_out.append({"sum": clean_num(r.get("sum")) or 0.0})
                        elif args.stat_profile == "quantile":
                            b_out.append({
                                "median": clean_num(r.get("median")),
                                "q25": clean_num(r.get("percentile_25")),
                                "q50": clean_num(r.get("median")),
                                "q75": clean_num(r.get("percentile_75")),
                            })
                        else:
                            cnt = clean_num(r.get("count")) or 0.0
                            b_out.append({
                                "sum": clean_num(r.get("sum")) if cnt > 0 else 0.0,
                                "support": cnt,
                                "mean": clean_num(r.get("mean")) if cnt > 0 else None,
                                "min": clean_num(r.get("min")) if cnt > 0 else None,
                                "max": clean_num(r.get("max")) if cnt > 0 else None,
                            })
                    rows.append({"zone_id": zid, "bands": b_out})
    else:
        # rasterio-mask: opens raster once, crops per zone across selected bands in one call
        with rasterio.Env(**env_opts), rasterio.open(raster_loc) as ds:
            band_indices = list(range(ds.count)) if args.bands == "all" else [int(x) for x in args.bands.split(",") if x.strip()]
            nodata = ds.nodata
            for zid, geom in zip(zone_ids, geoms):
                tq0 = time.perf_counter()
                try:
                    out_arr, _ = rio_mask(ds, [geom], crop=True, filled=False, all_touched=False, indexes=[b + 1 for b in band_indices])
                    b_out = [reduce_masked_band(out_arr[i], nodata, args.stat_profile) for i in range(len(band_indices))]
                except ValueError:
                    # Polygon does not overlap raster
                    empty = (
                        {"sum": 0.0} if args.stat_profile == "sum_only"
                        else {"median": None, "q25": None, "q50": None, "q75": None} if args.stat_profile == "quantile"
                        else {"sum": 0.0, "support": 0.0, "mean": None, "min": None, "max": None}
                    )
                    b_out = [dict(empty) for _ in band_indices]
                if args.mode == "repeated":
                    per_query_ms.append(round((time.perf_counter() - tq0) * 1000.0, 4))
                if args.return_rows or args.mode != "repeated":
                    rows.append({"zone_id": zid, "bands": b_out})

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
        "zone_count": len(zone_ids),
        "per_query_ms": per_query_ms,
        "extra": {},
    }
    if args.return_rows:
        out["rows"] = rows
    print(json.dumps(out, allow_nan=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Process-isolated GDAL 3.12+ `gdal raster zonal-stats` benchmark worker.

Supports:
- `--pixels fractional` (Class 1 exact fractional coverage, requires GEOS >= 3.14)
- `--pixels default` (Class 2 discrete center-pixel inclusion)
- `--strategy feature` and `--strategy raster`
- Single, repeated (in-process `gdal.Run` when available to avoid 25x CLI spawn!),
  and batch modes
- Local rasters and `/vsicurl/` remote COGs
"""
from __future__ import annotations

import argparse
import csv
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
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


def parse_float(v):
    if v is None or v == "":
        return None
    number = float(v)
    return number if math.isfinite(number) else None


def parse_zonal_csv(csv_path: Path, n_bands: int, stat_profile: str, zone_ids_order: list[str]) -> list[dict]:
    with csv_path.open("r", newline="") as f:
        reader = csv.DictReader(f)
        fieldnames = reader.fieldnames or []
        if "zone_id" not in fieldnames or len(set(fieldnames)) != len(fieldnames):
            raise ValueError("GDAL must return zone_id and distinct statistic columns")
        raw_rows = list(reader)

    # Detect band column naming convention in GDAL 3.12+/3.13+
    # Single band: "sum", "count", "mean", "min", "max"
    # Multi-band: "band_1_sum" or "sum_1" or "b1_sum" or "1_sum"
    def find_val(row: dict, band_idx_1based: int, stat_name: str):
        if n_bands == 1 and stat_name in row:
            return parse_float(row[stat_name])
        candidates = [
            f"band_{band_idx_1based}_{stat_name}",
            f"band{band_idx_1based}_{stat_name}",
            f"b{band_idx_1based}_{stat_name}",
            f"{stat_name}_band_{band_idx_1based}",
            f"{stat_name}_{band_idx_1based}",
            f"{band_idx_1based}_{stat_name}",
        ]
        for c in candidates:
            if c in row:
                return parse_float(row[c])
        # Fallback regex match
        pat = re.compile(rf"(?:^|[_b]){band_idx_1based}[_]?{re.escape(stat_name)}$|^{re.escape(stat_name)}[_]?{band_idx_1based}$", re.I)
        for k in fieldnames:
            if pat.search(k):
                return parse_float(row[k])
        raise ValueError(f"GDAL omitted {stat_name} for band {band_idx_1based}")

    by_id = {}
    for row in raw_rows:
        zid = row["zone_id"]
        if not zid or zid in by_id or None in row or None in row.values():
            raise ValueError(f"malformed or duplicate GDAL row for zone {zid!r}")
        bands = []
        for b1 in range(1, n_bands + 1):
            if stat_profile == "sum_only":
                bands.append({"sum": find_val(row, b1, "sum")})
            elif stat_profile == "quantile":
                med = find_val(row, b1, "median")
                bands.append({"median": med, "q25": None, "q50": med, "q75": None})
            else:
                sup = find_val(row, b1, "count")
                mean_v = find_val(row, b1, "mean")
                min_v = find_val(row, b1, "min")
                max_v = find_val(row, b1, "max")
                if sup == 0.0:
                    mean_v = None
                    min_v = None
                    max_v = None
                bands.append({
                    "sum": find_val(row, b1, "sum"),
                    "support": sup,
                    "mean": mean_v,
                    "min": min_v,
                    "max": max_v,
                })
        by_id[zid] = bands

    if len(by_id) != len(zone_ids_order) or by_id.keys() != set(zone_ids_order):
        raise ValueError("GDAL did not return one row per input zone")
    return [{"zone_id": zid, "bands": by_id[zid]} for zid in zone_ids_order]


def run_gdal_inproc(
    raster_loc: str,
    zones_path: str,
    out_csv: Path,
    *,
    pixels: str,
    strategy: str,
    stats: list[str],
    bands_1based: list[int] | None,
) -> bool:
    """Use GDAL 3.12+ Python gdal.Run('raster', 'zonal-stats', ...) directly in-process."""
    from osgeo import gdal

    if not hasattr(gdal, "Run"):
        raise NotImplementedError("GDAL Python bindings have no Run method")
    kwargs = {
        "input": raster_loc,
        "zones": zones_path,
        "output": str(out_csv),
        "output-format": "CSV",
        "overwrite": True,
        "pixels": pixels,
        "strategy": strategy,
        "stat": stats,
        "include-field": ["zone_id"],
    }
    if bands_1based is not None:
        kwargs["band"] = bands_1based
    alg = gdal.Run("raster", "zonal-stats", **kwargs)
    if alg is None:
        raise RuntimeError("gdal.Run('raster', 'zonal-stats') returned None")
    alg.Finalize()
    return True


def run_gdal_cli(
    gdal_bin: str,
    raster_loc: str,
    zones_path: str,
    out_csv: Path,
    *,
    pixels: str,
    strategy: str,
    stats: list[str],
    bands_1based: list[int] | None,
) -> None:
    cmd = [
        gdal_bin, "raster", "zonal-stats",
        "--zones", zones_path,
        "--pixels", pixels,
        "--strategy", strategy,
        "--include-field", "zone_id",
        "--output-format", "CSV",
        "--overwrite",
    ]
    for st in stats:
        cmd.extend(["--stat", st])
    if bands_1based is not None:
        for b in bands_1based:
            cmd.extend(["--band", str(b)])
    cmd.extend([raster_loc, str(out_csv)])
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"gdal raster zonal-stats failed ({proc.returncode}): {proc.stderr.strip()}")


def main() -> int:
    t_proc_start = time.perf_counter()
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", required=True)
    parser.add_argument("--raster", required=True)
    parser.add_argument("--zones-geojson", required=True)
    parser.add_argument("--zones-gpkg", default=None)
    parser.add_argument("--crs", required=True)
    parser.add_argument("--mode", choices=["single", "repeated", "batch"], required=True)
    parser.add_argument("--pixels", choices=["fractional", "default", "all-touched"], default="fractional")
    parser.add_argument("--strategy", choices=["feature", "raster"], default="feature")
    parser.add_argument("--stat-profile", choices=["standard5", "sum_only", "quantile"], default="standard5")
    parser.add_argument("--bands", default="all")
    parser.add_argument("--band-count", type=int, default=1)
    parser.add_argument("--gdal-bin", default="gdal")
    parser.add_argument("--return-rows", action="store_true")
    args = parser.parse_args()

    from osgeo import gdal

    gdal_threads = os.environ.get("GDAL_NUM_THREADS", "1")
    gdal.UseExceptions()
    gdal.SetConfigOption("GDAL_CACHEMAX", "64")
    gdal.SetConfigOption("GDAL_NUM_THREADS", gdal_threads)
    gdal.SetConfigOption("GDAL_DISABLE_READDIR_ON_OPEN", "EMPTY_DIR")
    gdal.SetConfigOption("CPL_VSIL_CURL_ALLOWED_EXTENSIONS", ".tif,.TIF")
    gdal.SetConfigOption("VSI_CACHE", "TRUE")

    os.environ["GDAL_CACHEMAX"] = "64"
    os.environ["GDAL_NUM_THREADS"] = gdal_threads
    os.environ["GDAL_DISABLE_READDIR_ON_OPEN"] = "EMPTY_DIR"
    os.environ["CPL_VSIL_CURL_ALLOWED_EXTENSIONS"] = ".tif,.TIF"
    os.environ["VSI_CACHE"] = "TRUE"

    fc = json.loads(Path(args.zones_geojson).read_text())
    zone_ids = [str(f["properties"]["zone_id"]) for f in fc["features"]]

    if args.stat_profile == "sum_only":
        stats = ["sum"]
    elif args.stat_profile == "quantile":
        stats = ["median"]
    else:
        stats = ["sum", "count", "mean", "min", "max"]

    raster_loc = args.raster
    if raster_loc.startswith("http://") or raster_loc.startswith("https://"):
        raster_loc = "/vsicurl/" + raster_loc

    # Determine band list without touching the raster before timing starts
    if args.bands == "all":
        n_bands = max(1, args.band_count)
        bands_1based = list(range(1, n_bands + 1))
    else:
        bands_1based = [int(x) + 1 for x in args.bands.split(",") if x.strip()]
        n_bands = len(bands_1based)

    zones_input = args.zones_gpkg if (args.zones_gpkg and Path(args.zones_gpkg).exists()) else args.zones_geojson

    rows = []
    per_query_ms = []
    used_inproc = False

    with tempfile.TemporaryDirectory(prefix="gdal_zonal_") as tmpdir:
        tmp = Path(tmpdir)
        # In repeated mode, prepare per-zone GeoJSON files outside the timed loop
        single_files = []
        if args.mode == "repeated":
            for idx, feat in enumerate(fc["features"]):
                p = tmp / f"z_{idx:03d}.geojson"
                p.write_text(json.dumps({"type": "FeatureCollection", "features": [feat]}))
                single_files.append(p)

        t0 = time.perf_counter()
        c0 = time.process_time()

        try:
            if args.mode in ("single", "batch"):
                out_csv = tmp / "out.csv"
                try:
                    used_inproc = run_gdal_inproc(
                        raster_loc, zones_input, out_csv,
                        pixels=args.pixels, strategy=args.strategy,
                        stats=stats, bands_1based=bands_1based,
                    )
                except Exception as exc:
                    if args.stat_profile == "quantile" and ("invalid" in str(exc).lower() or "stat" in str(exc).lower()):
                        print(json.dumps({"engine": args.engine, "ok": False, "unsupported": True, "reason": str(exc)}))
                        return 0
                    run_gdal_cli(
                        args.gdal_bin, raster_loc, zones_input, out_csv,
                        pixels=args.pixels, strategy=args.strategy,
                        stats=stats, bands_1based=bands_1based,
                    )
                parsed = parse_zonal_csv(out_csv, n_bands, args.stat_profile, zone_ids)
                if args.return_rows:
                    rows = parsed
            elif args.mode == "repeated":
                open_ds = gdal.Open(raster_loc)
                for idx, zpath in enumerate(single_files):
                    out_csv = tmp / f"out_{idx:03d}.csv"
                    tq0 = time.perf_counter()
                    try:
                        used_inproc = run_gdal_inproc(
                            open_ds, str(zpath), out_csv,
                            pixels=args.pixels, strategy=args.strategy,
                            stats=stats, bands_1based=bands_1based,
                        )
                    except Exception:
                        try:
                            used_inproc = run_gdal_inproc(
                                raster_loc, str(zpath), out_csv,
                                pixels=args.pixels, strategy=args.strategy,
                                stats=stats, bands_1based=bands_1based,
                            )
                        except Exception:
                            run_gdal_cli(
                                args.gdal_bin, raster_loc, str(zpath), out_csv,
                                pixels=args.pixels, strategy=args.strategy,
                                stats=stats, bands_1based=bands_1based,
                            )
                    parsed = parse_zonal_csv(out_csv, n_bands, args.stat_profile, [zone_ids[idx]])
                    per_query_ms.append(round((time.perf_counter() - tq0) * 1000.0, 4))
                    if args.return_rows:
                        rows.extend(parsed)
                open_ds = None
        except Exception as exc:
            if args.stat_profile == "quantile":
                print(json.dumps({"engine": args.engine, "ok": False, "unsupported": True, "reason": str(exc)}))
                return 0
            raise

        compute_wall_ms = (time.perf_counter() - t0) * 1000.0
        # Combine self + any child CLI CPU / RSS cleanly
        import resource
        ru_child = resource.getrusage(resource.RUSAGE_CHILDREN)
        cpu_ms = ((time.process_time() - c0) + (ru_child.ru_utime + ru_child.ru_stime)) * 1000.0
        peak_rss_kb = max(read_vmhwm_kb(), int(ru_child.ru_maxrss))

    total_wall_ms = (time.perf_counter() - t_proc_start) * 1000.0
    out = {
        "engine": args.engine,
        "ok": True,
        "compute_wall_ms": round(compute_wall_ms, 4),
        "total_wall_ms": round(total_wall_ms, 4),
        "cpu_ms": round(cpu_ms, 4),
        "peak_rss_mib": round(peak_rss_kb / 1024.0, 2),
        "zone_count": len(zone_ids),
        "per_query_ms": per_query_ms,
        "extra": {"inproc_gdal_run": used_inproc, "pixels": args.pixels, "strategy": args.strategy},
    }
    if args.return_rows:
        out["rows"] = rows
    print(json.dumps(out, allow_nan=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

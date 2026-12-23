#!/usr/bin/env python3
"""Process-isolated Skarve benchmark worker.

Supports native GeoTIFF/COG, SKV (summaries on/off, band & row_group_v1),
local files, and HTTP/HTTPS range sources (default & cold-start tuned).
"""
from __future__ import annotations

import argparse
import base64
import json
import os
from pathlib import Path
import resource
import struct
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


def _pack_polygon_wkb(rings: list) -> bytes:
    parts = [struct.pack("<BII", 1, 3, len(rings))]
    for ring in rings:
        n = len(ring)
        parts.append(struct.pack("<I", n))
        coords = []
        for pt in ring:
            coords.append(float(pt[0]))
            coords.append(float(pt[1]))
        parts.append(struct.pack(f"<{2 * n}d", *coords))
    return b"".join(parts)


def geojson_to_wkb_b64(geom: dict) -> dict:
    """Pre-encode 2D Polygon/MultiPolygon GeoJSON into compact ISO WKB base64.

    Performed during workload loading before t0, matching exactextract's GEOS
    pre-parsing and GDAL/terra's binary GeoPackage WKB input.
    """
    gtype = geom.get("type")
    if gtype == "Polygon":
        raw = _pack_polygon_wkb(geom["coordinates"])
        return {"type": "WKB", "base64": base64.b64encode(raw).decode("ascii")}
    if gtype == "MultiPolygon":
        polys = geom["coordinates"]
        parts = [struct.pack("<BII", 1, 6, len(polys))]
        for rings in polys:
            parts.append(_pack_polygon_wkb(rings))
        return {"type": "WKB", "base64": base64.b64encode(b"".join(parts)).decode("ascii")}
    return geom


def load_zones(geojson_path: str) -> list[dict]:
    fc = json.loads(Path(geojson_path).read_text())
    return [
        {
            "zone_id": str(f["properties"]["zone_id"]),
            "geometry": geojson_to_wkb_b64(f["geometry"]),
        }
        for f in fc["features"]
    ]


def normalize_band(b: dict, stat_profile: str) -> dict:
    if stat_profile == "sum_only":
        return {"sum": b.get("fractional_sum")}
    if stat_profile == "quantile":
        qvals = (b.get("quantiles") or {}).get("values") or [None, None, None]
        return {
            "median": b.get("median"),
            "q25": qvals[0] if len(qvals) > 0 else None,
            "q50": qvals[1] if len(qvals) > 1 else None,
            "q75": qvals[2] if len(qvals) > 2 else None,
        }
    return {
        "sum": b.get("fractional_sum"),
        "support": b.get("covered_cell_equivalents"),
        "mean": b.get("coverage_weighted_mean"),
        "min": b.get("min"),
        "max": b.get("max"),
        "valid_count": b.get("valid_cell_count"),
    }


def build_source_spec(args) -> dict:
    loc = args.raster
    is_http = loc.startswith("http://") or loc.startswith("https://")
    spec: dict = {"location": loc}
    if args.format:
        spec["format"] = args.format
    if args.use_summaries is not None:
        spec["use_summaries"] = args.use_summaries
    if is_http:
        http_opts: dict = {
            "max_requests": 4096,
            "max_download_bytes": 128 << 20,
            "timeout_seconds": 30,
        }
        if loc.startswith("http://"):
            http_opts["allow_http"] = True
        if args.http_tuned:
            http_opts["max_concurrency"] = args.http_concurrency
            if args.format == "skv":
                http_opts["cache_bytes"] = 8 << 20
                http_opts["boundary_read_ahead"] = True
                http_opts["fused_open"] = True
            else:
                http_opts["cache_bytes"] = 16 << 20
                http_opts["metadata_prefetch_bytes"] = 32768
                http_opts["small_read_page_bytes"] = 32768
                http_opts["max_range_bytes"] = 8 << 20
                http_opts["fused_open"] = True
        else:
            http_opts["max_concurrency"] = 1
        spec["http"] = http_opts
    return spec


def metrics_and_opts(stat_profile: str) -> tuple[list[str], dict]:
    if stat_profile == "sum_only":
        return ["sum"], {}
    if stat_profile == "quantile":
        return ["median", "quantiles"], {
            "quantiles": [0.25, 0.5, 0.75],
            "quantile_max_samples": 1_000_000,
        }
    return ["sum", "support", "mean", "min", "max"], {}


def main() -> int:
    t_proc_start = time.perf_counter()
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", required=True)
    parser.add_argument("--raster", required=True)
    parser.add_argument("--zones-geojson", required=True)
    parser.add_argument("--crs", required=True)
    parser.add_argument("--mode", choices=["single", "repeated", "batch"], required=True)
    parser.add_argument("--stat-profile", choices=["standard5", "sum_only", "quantile"], default="standard5")
    parser.add_argument("--bands", default="all", help="Comma-separated 0-based band indices or 'all'")
    parser.add_argument("--format", default=None, choices=[None, "geotiff", "skv"])
    parser.add_argument("--use-summaries", default=None, choices=[None, "true", "false"])
    parser.add_argument("--http-tuned", action="store_true")
    parser.add_argument("--http-concurrency", type=int, default=8)
    parser.add_argument("--return-rows", action="store_true")
    args = parser.parse_args()

    if args.use_summaries is not None:
        args.use_summaries = args.use_summaries == "true"

    from skarve import Skarve, load_library

    load_library()

    zones = load_zones(args.zones_geojson)
    bands = None if args.bands == "all" else [int(x) for x in args.bands.split(",") if x.strip()]
    metrics, extra_opts = metrics_and_opts(args.stat_profile)
    spec = build_source_spec(args)

    rows = []
    per_query_ms = []
    extra: dict = {}

    t0 = time.perf_counter()
    c0 = time.process_time()

    with Skarve() as engine:
        if args.mode == "single":
            with engine.infuse(spec) as source:
                z = zones[0]
                res = source.carve(
                    zone=z["geometry"],
                    crs=args.crs,
                    bands=bands,
                    metrics=metrics,
                    backend="native",
                    **extra_opts,
                )
                rows.append({
                    "zone_id": z["zone_id"],
                    "bands": [normalize_band(b, args.stat_profile) for b in res["bands"]],
                })
                extra["streaming"] = res.get("streaming")
                extra["timing_ms"] = res.get("timing_ms")
                extra["source_access"] = res.get("source_access")
        elif args.mode == "repeated":
            with engine.infuse(spec) as source:
                t_open_ms = (time.perf_counter() - t0) * 1000.0
                extra["open_ms"] = round(t_open_ms, 3)
                for z in zones:
                    tq0 = time.perf_counter()
                    res = source.carve(
                        zone=z["geometry"],
                        crs=args.crs,
                        bands=bands,
                        metrics=metrics,
                        backend="native",
                        **extra_opts,
                    )
                    per_query_ms.append(round((time.perf_counter() - tq0) * 1000.0, 4))
                    if args.return_rows:
                        rows.append({
                            "zone_id": z["zone_id"],
                            "bands": [normalize_band(b, args.stat_profile) for b in res["bands"]],
                        })
        elif args.mode == "batch":
            with engine.infuse(spec) as source:
                n_total_bands = len(source.metadata["metadata"]["bands"])
                sel_bands = list(range(n_total_bands)) if bands is None else bands
                if args.stat_profile == "standard5":
                    batch_metrics_list = ["sum", "support", "mean", "min", "max", "count"]
                    output_mode = "numeric"
                else:
                    batch_metrics_list = metrics
                    output_mode = "full"

                # Keep each slice under Skarve's 32 MiB output_bytes cap while sharing
                # the open source handle and single compiled geometry pass across slices.
                max_bands_per_slice = 32 if output_mode == "numeric" else 4
                if len(sel_bands) > max_bands_per_slice and len(zones) > 150:
                    slices = [
                        {
                            "id": f"s{i}",
                            "source": source.id,
                            "bands": sel_bands[i : i + max_bands_per_slice],
                        }
                        for i in range(0, len(sel_bands), max_bands_per_slice)
                    ]
                else:
                    s0: dict = {"id": "s0", "source": source.id}
                    if bands is not None:
                        s0["bands"] = bands
                    slices = [s0]

                job = {
                    "zones": [
                        {"id": z["zone_id"], "version": "1", "geometry": z["geometry"]}
                        for z in zones
                    ],
                    "slices": slices,
                    "crs": args.crs,
                    "window_policy": "source_layout",
                    "output_mode": output_mode,
                    "budget": {
                        "working_bytes": 960 << 20,
                        "geometry_bytes": 512 << 20,
                        "tile_bytes": 256 << 20,
                        "output_bytes": 32 << 20,
                        "max_windows": 500000,
                        "decoded_bytes": 8 << 30,
                        "max_contributions": 4_000_000_000,
                        "workers": 1,
                    },
                    "options": {"statistics": batch_metrics_list, **extra_opts},
                }
                by_id: dict[str, list[dict]] = {z["zone_id"]: [] for z in zones}
                batch_metrics = None
                for page in engine.cleave(job, max_rows=1024, checkpoint_interval=100000):
                    for r in page["rows"]:
                        by_id[r["zone_id"]].extend(
                            normalize_band(b, args.stat_profile) for b in r["bands"]
                        )
                    batch_metrics = page.get("metrics")
                for z in zones:
                    rows.append({"zone_id": z["zone_id"], "bands": by_id[z["zone_id"]]})
                extra["batch_metrics"] = batch_metrics
                extra["slice_count"] = len(slices)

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
        "zone_count": len(zones),
        "per_query_ms": per_query_ms,
        "extra": extra,
    }
    if args.return_rows:
        out["rows"] = rows
    print(json.dumps(out, allow_nan=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

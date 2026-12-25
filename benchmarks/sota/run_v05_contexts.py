#!/usr/bin/env python3
"""Reproducible within-host benchmark for Skarve v0.5.0 multi-zone & new-context workloads:

1. Four rasters with the same pixels in one call vs 4 sequential calls.
2. External weights raster (`weights=weights.tif`) vs in-raster band weights.
3. Ellipsoidal ground-area weighting (`weights="area"`) on geographic EPSG:4326 grid.
4. Curved edge reprojection (`reproject=True`, EPSG:4326 zones -> EPSG:32631 raster).
5. Large-zone `cleave` exact median/quantiles via `quantile_select` Pass 2 (>262k cells).
6. Zero-copy pinned `infuse_array(copy=False)` single-pass parallel BLAKE3 registration.

Optionally compares against installed `exactextract` / `rasterstats` on the same host when present.
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import tempfile
import time
import warnings

import geopandas as gpd
import numpy as np
import rasterio
from rasterio.transform import Affine
import shapely

import skarve
from skarve import Skarve, zonal_stats


def _write_cog(path: Path, data: np.ndarray, *, crs: str, transform: Affine, nodata: float = -9999.0) -> Path:
    if data.ndim == 2:
        data = data[np.newaxis, :, :]
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", rasterio.errors.NotGeoreferencedWarning)
        with rasterio.open(
            path,
            "w",
            driver="GTiff",
            width=data.shape[2],
            height=data.shape[1],
            count=data.shape[0],
            dtype=data.dtype,
            nodata=nodata,
            crs=crs,
            transform=transform,
            tiled=True,
            blockxsize=256,
            blockysize=256,
            compress="deflate",
        ) as ds:
            ds.write(data)
    return path


def _time_paired(fn, *, warmups: int, reps: int) -> dict[str, float]:
    for _ in range(warmups):
        fn()
    samples_ms: list[float] = []
    for _ in range(reps):
        t0 = time.perf_counter()
        fn()
        samples_ms.append((time.perf_counter() - t0) * 1000.0)
    samples_ms.sort()
    return {
        "median_ms": round(statistics.median(samples_ms), 3),
        "mean_ms": round(statistics.mean(samples_ms), 3),
        "min_ms": round(samples_ms[0], 3),
        "max_ms": round(samples_ms[-1], 3),
        "reps": reps,
    }


def _git_head() -> str:
    try:
        return subprocess.check_output(
            ["git", "rev-parse", "--short", "HEAD"],
            cwd=Path(__file__).resolve().parents[2],
            text=True,
        ).strip()
    except Exception:
        return "unknown"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--size", type=int, default=2048, help="Square raster edge length (default: 2048)")
    parser.add_argument("--zones", type=int, default=2000, help="Number of polygon zones (default: 2000)")
    parser.add_argument("--warmups", type=int, default=2)
    parser.add_argument("--reps", type=int, default=7)
    parser.add_argument("--output", type=Path, default=None, help="Optional JSON output path")
    args = parser.parse_args()

    n = args.size
    rng = np.random.default_rng(20260501)
    utm_crs = "EPSG:32631"
    utm_tf = Affine(10.0, 0.0, 500_000.0, 0.0, -10.0, 6_000_000.0)
    geo_crs = "EPSG:4326"
    geo_tf = Affine(0.01, 0.0, 2.0, 0.0, -0.01, 55.0)

    # Synthetic realistic float32 layers (4M pixels at default 2048x2048)
    layers = [rng.normal(50.0 + 10.0 * i, 15.0, (n, n)).astype("f4") for i in range(4)]
    weights_arr = np.abs(rng.normal(10.0, 4.0, (n, n)).astype("f4")) + 0.5

    # Generate deterministic circular polygons distributed across the raster
    xs = rng.uniform(500_000.0 + 300.0, 500_000.0 + 10.0 * n - 300.0, args.zones)
    ys = rng.uniform(6_000_000.0 - 10.0 * n + 300.0, 6_000_000.0 - 300.0, args.zones)
    radii = rng.uniform(40.0, 220.0, args.zones)
    utm_geoms = [shapely.Point(x, y).buffer(r, quad_segs=8) for x, y, r in zip(xs, ys, radii)]
    gdf_utm = gpd.GeoDataFrame({"id": np.arange(args.zones)}, geometry=utm_geoms, crs=utm_crs)
    gdf_4326 = gdf_utm.to_crs(geo_crs)

    # Geographic zones for EPSG:4326 ground-area test
    gxs = rng.uniform(2.5, 2.0 + 0.01 * n - 0.5, min(args.zones, 500))
    gys = rng.uniform(55.0 - 0.01 * n + 0.5, 54.5, min(args.zones, 500))
    geo_geoms = [shapely.Point(x, y).buffer(0.08, quad_segs=8) for x, y in zip(gxs, gys)]
    gdf_geo = gpd.GeoDataFrame({"id": np.arange(len(geo_geoms))}, geometry=geo_geoms, crs=geo_crs)

    results: dict[str, object] = {
        "schema": "skarve_v05_contexts_benchmark_v1",
        "git_head": _git_head(),
        "skarve_version": skarve.__version__,
        "host": {
            "platform": platform.platform(),
            "machine": platform.machine(),
            "cpu_count": os.cpu_count(),
            "python": platform.python_version(),
        },
        "config": {"raster_edge": n, "pixels": n * n, "zones": args.zones, "reps": args.reps},
        "workloads": {},
    }

    with tempfile.TemporaryDirectory(prefix="skarve-v05-ctx-") as tmp:
        root = Path(tmp)
        stack_paths = [_write_cog(root / f"layer_{i}.tif", arr, crs=utm_crs, transform=utm_tf) for i, arr in enumerate(layers)]
        w_path = _write_cog(root / "weights.tif", weights_arr, crs=utm_crs, transform=utm_tf)
        geo_path = _write_cog(root / "geo_temp.tif", layers[0], crs=geo_crs, transform=geo_tf)

        # 1. Aligned 4-file stack vs 4 separate passes
        t_stack = _time_paired(
            lambda: zonal_stats(gdf_utm, stack_paths, ["count", "mean", "std"]),
            warmups=args.warmups,
            reps=args.reps,
        )
        t_seq = _time_paired(
            lambda: [zonal_stats(gdf_utm, p, ["count", "mean", "std"]) for p in stack_paths],
            warmups=args.warmups,
            reps=args.reps,
        )
        results["workloads"]["aligned_4file_stack"] = {
            "stacked": t_stack,
            "four_separate_calls": t_seq,
            "speedup": round(t_seq["median_ms"] / t_stack["median_ms"], 3),
        }

        # 2. External weights raster + weighted_cv
        t_ext_w = _time_paired(
            lambda: zonal_stats(gdf_utm, stack_paths[0], ["weighted_mean", "weighted_cv"], weights=w_path),
            warmups=args.warmups,
            reps=args.reps,
        )
        results["workloads"]["external_weights_raster"] = {"skarve": t_ext_w}

        # Optional exactextract paired comparison on same host if installed
        try:
            from exactextract import exact_extract  # type: ignore

            t_ee_w = _time_paired(
                lambda: exact_extract(
                    str(stack_paths[0]),
                    gdf_utm,
                    ["weighted_mean", "weighted_stdev"],
                    weights=str(w_path),
                    output="pandas",
                ),
                warmups=args.warmups,
                reps=args.reps,
            )
            results["workloads"]["external_weights_raster"]["exactextract"] = t_ee_w
            results["workloads"]["external_weights_raster"]["speedup_vs_exactextract"] = round(
                t_ee_w["median_ms"] / t_ext_w["median_ms"], 3
            )
        except Exception:
            pass

        # 3. Ellipsoidal area weights on geographic EPSG:4326 raster
        t_area = _time_paired(
            lambda: zonal_stats(gdf_geo, geo_path, ["area", "weighted_mean"], weights="area"),
            warmups=args.warmups,
            reps=args.reps,
        )
        results["workloads"]["geodesic_area_weights"] = {"skarve": t_area}

        # 4. Curved reprojection (EPSG:4326 zones -> EPSG:32631 raster)
        t_reproj = _time_paired(
            lambda: zonal_stats(gdf_4326, stack_paths[0], ["count", "mean"], reproject=True),
            warmups=args.warmups,
            reps=args.reps,
        )
        results["workloads"]["reproject_4326_to_utm"] = {"skarve": t_reproj}

        # 5. Large-zone cleave exact median via quantile_select (>262k cells)
        large_poly = shapely.box(
            500_000.0 + 100.0,
            6_000_000.0 - 10.0 * n + 100.0,
            500_000.0 + 10.0 * n - 100.0,
            6_000_000.0 - 100.0,
        )
        with Skarve() as eng:
            src = eng.infuse(str(stack_paths[0]))
            cleave_job = {
                "crs": utm_crs,
                "zones": [{"id": "big", "version": "v1", "geometry": shapely.geometry.mapping(large_poly)}],
                "slices": [{"id": "s0", "source": src.id}],
                "options": {"bands": [0], "statistics": ["mean", "median", "quantiles"], "quantiles": [0.1, 0.5, 0.9]},
            }
            t_cleave_med = _time_paired(
                lambda: list(eng.cleave(cleave_job)),
                warmups=1,
                reps=max(3, args.reps // 2),
            )
        results["workloads"]["large_zone_cleave_median"] = {
            "pixels": (n - 20) * (n - 20),
            "skarve": t_cleave_med,
        }

        # 6. Zero-copy pinned infuse_array(copy=False) parallel BLAKE3 registration (16 MiB @ 2048^2 f32)
        big_arr = layers[0]

        def _pin_once() -> None:
            with Skarve() as eng:
                src = eng.infuse_array(big_arr, transform=utm_tf, crs=utm_crs, copy=False)
                src.close()

        t_pin = _time_paired(_pin_once, warmups=args.warmups, reps=args.reps)
        mb = big_arr.nbytes / (1024 * 1024)
        results["workloads"]["pinned_memory_register"] = {
            "megabytes": round(mb, 2),
            "skarve": t_pin,
            "gb_per_sec": round((big_arr.nbytes / 1e9) / (t_pin["median_ms"] / 1000.0), 3),
        }

        # 7. Mixed-resolution external weights (10 m raster + 20 m weights raster, alignment.rs)
        coarse_n = n // 2
        coarse_w = np.abs(rng.normal(20.0, 5.0, (coarse_n, coarse_n)).astype("f4")) + 1.0
        coarse_w_tf = Affine(20.0, 0.0, 500_000.0, 0.0, -20.0, 6_000_000.0)
        coarse_w_path = _write_cog(root / "weights_20m.tif", coarse_w, crs=utm_crs, transform=coarse_w_tf)
        t_mixed_w = _time_paired(
            lambda: zonal_stats(gdf_utm, stack_paths[0], ["weighted_mean", "weighted_sum"], weights=coarse_w_path),
            warmups=args.warmups,
            reps=args.reps,
        )
        results["workloads"]["mixed_resolution_weights"] = {"skarve": t_mixed_w}
        try:
            from exactextract import exact_extract  # type: ignore

            t_ee_mixed = _time_paired(
                lambda: exact_extract(
                    str(stack_paths[0]),
                    gdf_utm,
                    ["weighted_mean", "weighted_sum"],
                    weights=str(coarse_w_path),
                    output="pandas",
                ),
                warmups=args.warmups,
                reps=args.reps,
            )
            results["workloads"]["mixed_resolution_weights"]["exactextract"] = t_ee_mixed
            results["workloads"]["mixed_resolution_weights"]["speedup_vs_exactextract"] = round(
                t_ee_mixed["median_ms"] / t_mixed_w["median_ms"], 3
            )
        except Exception:
            pass

        # 8. 4x4 (16-shard) virtual mosaic in one call (mosaic_source.rs + Together)
        shard_dir = root / "mosaic"
        shard_dir.mkdir()
        tile_px = n // 4
        for gy in range(4):
            for gx in range(4):
                sub = layers[0][gy * tile_px : (gy + 1) * tile_px, gx * tile_px : (gx + 1) * tile_px]
                sub_tf = Affine(
                    10.0,
                    0.0,
                    500_000.0 + gx * tile_px * 10.0,
                    0.0,
                    -10.0,
                    6_000_000.0 - gy * tile_px * 10.0,
                )
                _write_cog(shard_dir / f"tile_{gy}_{gx}.tif", sub, crs=utm_crs, transform=sub_tf)
        mosaic_glob = str(shard_dir / "tile_*.tif")
        t_mosaic = _time_paired(
            lambda: zonal_stats(gdf_utm, mosaic_glob, ["count", "mean", "min", "max"]),
            warmups=args.warmups,
            reps=args.reps,
        )
        results["workloads"]["virtual_mosaic_16_shards"] = {"skarve": t_mosaic}

        # 9. Native Rust GeoJSON file reading + zonal_stats end-to-end (features/geojson.rs)
        geojson_path = root / "zones.geojson"
        gdf_utm.to_file(geojson_path, driver="GeoJSON")
        t_gj_skarve = _time_paired(
            lambda: zonal_stats(geojson_path, stack_paths[0], ["count", "mean"], include=True),
            warmups=args.warmups,
            reps=args.reps,
        )
        results["workloads"]["geojson_file_end_to_end"] = {
            "geojson_mb": round(geojson_path.stat().st_size / (1024 * 1024), 3),
            "skarve": t_gj_skarve,
        }
        try:
            from exactextract import exact_extract  # type: ignore

            t_gj_ee = _time_paired(
                lambda: exact_extract(
                    str(stack_paths[0]),
                    gpd.read_file(geojson_path),
                    ["count", "mean"],
                    include_cols=["id"],
                    output="pandas",
                ),
                warmups=args.warmups,
                reps=args.reps,
            )
            results["workloads"]["geojson_file_end_to_end"]["gpd_plus_exactextract"] = t_gj_ee
            results["workloads"]["geojson_file_end_to_end"]["speedup_vs_gpd_exactextract"] = round(
                t_gj_ee["median_ms"] / t_gj_skarve["median_ms"], 3
            )
        except Exception:
            pass

    text = json.dumps(results, indent=2)
    if args.output is not None:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(text + "\n", encoding="utf-8")
    print(text)


if __name__ == "__main__":
    main()

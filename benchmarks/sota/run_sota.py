#!/usr/bin/env python3
"""Main randomized, paired, within-runner SOTA zonal statistics benchmark runner.

Executes Categories A-H sequentially on the same host with deterministic
per-repetition randomized engine ordering, recording wall time, compute time,
CPU time, kernel peak RSS (VmHWM), and metered HTTP request/byte counters into
raw_results.jsonl.
"""
from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import random
import shutil
import subprocess
import sys
import time

from dispatch import ENGINE_META, REPO_ROOT, RuntimeConfig, available_cpus, run_engine
from range_proxy import metered_range_server
from trial_gate import check_round

SEED = 20261221


def run_cmd_out(cmd: list[str], env: dict[str, str] | None = None) -> str:
    try:
        proc = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=15)
        return (proc.stdout or proc.stderr).strip()
    except Exception as exc:
        return f"unavailable ({exc})"


def collect_host_info(rt: RuntimeConfig, work: Path, *, allow_drop_caches=False) -> dict:
    cpu_model = "unavailable"
    try:
        for ln in Path("/proc/cpuinfo").read_text().splitlines():
            if ln.startswith("model name"):
                cpu_model = ln.split(":", 1)[1].strip()
                break
    except Exception:
        pass

    mem_total_gib = None
    try:
        for ln in Path("/proc/meminfo").read_text().splitlines():
            if ln.startswith("MemTotal:"):
                mem_total_gib = round(int(ln.split()[1]) / (1024.0 * 1024.0), 2)
                break
    except Exception:
        pass

    du = shutil.disk_usage(work)
    git_sha = run_cmd_out(["git", "-C", str(REPO_ROOT), "rev-parse", "HEAD"])
    git_dirty = bool(run_cmd_out(["git", "-C", str(REPO_ROOT), "status", "--porcelain"]))
    rustc_ver = run_cmd_out(["rustc", "--version"])
    lscpu_out = run_cmd_out(["lscpu"])

    comp_versions_raw = run_cmd_out(
        [
            rt.competitor_python,
            "-c",
            (
                "import json, importlib.metadata as m, numpy, rasterio, shapely; "
                "from osgeo import gdal; "
                "v = {'python': __import__('platform').python_version(), "
                "'gdal': gdal.__version__, 'rasterio': rasterio.__version__, "
                "'rasterio_gdal': rasterio.__gdal_version__, 'shapely': shapely.__version__, "
                "'geos': shapely.geos_version_string, 'numpy': numpy.__version__}; "
                "[v.update({p: m.version(p)}) for p in ('exactextract','rasterstats','pyproj')]; "
                "print(json.dumps(v))"
            ),
        ],
        env=rt.competitor_env(),
    )
    try:
        comp_versions = json.loads(comp_versions_raw.splitlines()[-1])
    except Exception:
        comp_versions = {"raw": comp_versions_raw}

    skarve_gdal = run_cmd_out(
        [
            rt.skarve_python,
            "-c",
            (
                "import ctypes; from skarve import resolve_library; "
                "lib = ctypes.CDLL(str(resolve_library())); "
                "fn = lib.GDALVersionInfo; fn.argtypes=[ctypes.c_char_p]; fn.restype=ctypes.c_char_p; "
                "print(fn(b'RELEASE_NAME').decode())"
            ),
        ],
        env=rt.skarve_env(),
    )
    terra_ver = (
        run_cmd_out([rt.competitor_rscript, "-e", "cat(as.character(packageVersion('terra')))"], env=rt.competitor_env())
        if rt.competitor_rscript
        else "unavailable"
    )
    r_ver = (
        run_cmd_out([rt.competitor_rscript, "--version"], env=rt.competitor_env()).splitlines()[0]
        if rt.competitor_rscript
        else "unavailable"
    )

    # A probe itself evicts caches for the entire machine. Explicit opt-in only.
    drop_caches_ok = allow_drop_caches and try_drop_caches()

    return {
        "schema": "skarve_sota_host_v1",
        "recorded_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "skarve_git_sha": git_sha,
        "skarve_git_dirty": git_dirty,
        "driver_git_sha": os.environ.get("GITHUB_SHA"),
        "driver_sha256": {str(src.relative_to(REPO_ROOT)): hashlib.sha256(src.read_bytes()).hexdigest()
                          for sub in ("", "workers") for ext in ("*.py", "*.R")
                          for src in sorted((REPO_ROOT / "benchmarks" / "sota" / sub).glob(ext))},
        "rustc": rustc_ver,
        "skarve_linked_gdal": skarve_gdal,
        "competitor_versions": {**comp_versions, "r": r_ver, "r_terra": terra_ver},
        "host": {
            "system": platform.system(),
            "release": platform.release(),
            "machine": platform.machine(),
            "cpu_model": cpu_model,
            "logical_cpus": os.cpu_count(),
            "mem_total_gib": mem_total_gib,
            "disk_free_gib": round(du.free / (1024.0 ** 3), 2),
            "runner_os": os.environ.get("RUNNER_OS"),
            "runner_arch": os.environ.get("RUNNER_ARCH"),
            "image_os": os.environ.get("ImageOS"),
            "image_version": os.environ.get("ImageVersion"),
            "github_run_id": os.environ.get("GITHUB_RUN_ID"),
            "github_run_url": (
                f"{os.environ.get('GITHUB_SERVER_URL')}/{os.environ.get('GITHUB_REPOSITORY')}/actions/runs/{os.environ.get('GITHUB_RUN_ID')}"
                if os.environ.get("GITHUB_RUN_ID")
                else None
            ),
            "drop_caches_supported": drop_caches_ok,
            "drop_caches_requested": allow_drop_caches,
            "affinity": available_cpus(),
            "single_core_pinned": hasattr(os, "sched_getaffinity") and bool(shutil.which("taskset")),
            "lscpu_summary": [
                ln.strip() for ln in lscpu_out.splitlines()
                if any(ln.startswith(k) for k in ("Model name", "CPU(s):", "Thread(s)", "Core(s)", "L1d", "L2", "L3", "Hypervisor"))
            ],
        },
        "thread_policy": {
            "OMP_NUM_THREADS": "1",
            "OPENBLAS_NUM_THREADS": "1",
            "MKL_NUM_THREADS": "1",
            "GDAL_NUM_THREADS": "1",
            "GDAL_CACHEMAX": "64 MiB",
            "skarve_http_tuned_concurrency": 8,
        },
    }


def try_drop_caches() -> bool:
    try:
        p = subprocess.run(["sudo", "-n", "sh", "-c", "sync && echo 3 > /proc/sys/vm/drop_caches"], capture_output=True, timeout=15)
        return p.returncode == 0
    except Exception:
        return False


def stable_seed(label: str, rep: int) -> int:
    h = hashlib.sha256(f"{SEED}:{label}:{rep}".encode()).digest()
    return int.from_bytes(h[:8], "little")


def build_benchmark_plan(
    manifest: dict,
    skv_prep: dict,
    *,
    intensity: str,
    drop_caches_ok: bool,
) -> list[dict]:
    rasters = manifest["rasters"]
    workloads = manifest["workloads"]

    reps_fast = 2 if intensity == "quick" else 7
    reps_med = 2 if intensity == "quick" else 5
    reps_heavy = 2 if intensity == "quick" else 3
    reps_remote = 2 if intensity == "quick" else 5
    if intensity == "rigorous":
        reps_fast = reps_med = reps_heavy = reps_remote = 13
    elif intensity not in ("quick", "standard"):
        raise ValueError(f"Unknown intensity {intensity!r}")
    warmups = 1

    def skv(key: str) -> str:
        return skv_prep[key]["output"]

    plan: list[dict] = []

    def add(
        bench_id: str,
        *,
        category: str,
        title: str,
        dataset_id: str,
        workload_id: str,
        mode: str,
        stat_profile: str = "standard5",
        bands: str = "all",
        engines: list[tuple[str, str]],
        reps: int,
        os_cache: str = "warm",
        transport: str = "local",
        emulated_rtt_ms: float = 0.0,
        remote_files: dict[str, Path] | None = None,
        timeout_s: int = 240,
        notes: str = "",
    ):
        rmeta = rasters[dataset_id]
        wmeta = workloads[workload_id]
        plan.append({
            "bench_id": bench_id,
            "category": category,
            "title": title,
            "dataset_id": dataset_id,
            "workload_id": workload_id,
            "mode": mode,
            "stat_profile": stat_profile,
            "bands": bands,
            "band_count": rmeta["bands"] if bands == "all" else len(bands.split(",")),
            "crs": wmeta["crs"],
            "zones_geojson": wmeta["geojson"],
            "zones_gpkg": wmeta["gpkg"],
            "zone_count": wmeta["count"],
            "zone_ids": wmeta["zone_ids"],
            "estimated_cells_total": wmeta["estimated_cells_total"],
            "engines": engines,  # list of (engine_id, raster_location_or_key)
            "reps": reps,
            "warmups": 0 if (os_cache == "cold" or transport != "local") else warmups,
            "os_cache": os_cache,
            "transport": transport,
            "emulated_rtt_ms": emulated_rtt_ms,
            "remote_files": remote_files,
            "timeout_s": timeout_s,
            "notes": notes,
        })

    dem_tif = rasters["copernicus_dem_30m_utm"]["path"]
    dem_skv = skv("copernicus_dem_30m_utm")
    wc_tif = rasters["worldcover_10m_cog"]["path"]
    wc_skv = skv("worldcover_10m_cog")
    wp1_tif = rasters["worldpop_bel_100m"]["path"]
    wp1_skv = skv("worldpop_bel_100m")
    wp20_tif = rasters["worldpop_bel_20band"]["path"]
    wp20_skv = skv("worldpop_bel_20band_band")
    wp20_rg_skv = skv("worldpop_bel_20band_rowgroup")

    # =========================================================================
    # CATEGORY A & B — Single Interactive Polygons (Native COG vs SKV vs SOTA)
    # =========================================================================
    add(
        "catAB_dem_single_small",
        category="A_B_interactive_single",
        title="Copernicus DEM 30m — Small catchment (2 km radius)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_single_small_2km",
        mode="single",
        reps=reps_fast,
        engines=[
            ("skarve-native", dem_tif),
            ("skarve-skv", dem_skv),
            ("skarve-skv-nosum", dem_skv),
            ("exactextract-feature", dem_tif),
            ("gdal-zonal-frac-feature", dem_tif),
            ("terra-exact", dem_tif),
            ("gdal-zonal-default", dem_tif),
            ("rasterstats-center", dem_tif),
            ("rasterio-mask", dem_tif),
        ],
    )
    add(
        "catAB_dem_single_medium",
        category="A_B_interactive_single",
        title="Copernicus DEM 30m — Medium catchment (12 km radius)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_single_medium_12km",
        mode="single",
        reps=reps_fast,
        engines=[
            ("skarve-native", dem_tif),
            ("skarve-skv", dem_skv),
            ("skarve-skv-nosum", dem_skv),
            ("exactextract-feature", dem_tif),
            ("gdal-zonal-frac-feature", dem_tif),
            ("terra-exact", dem_tif),
            ("gdal-zonal-default", dem_tif),
            ("rasterstats-center", dem_tif),
            ("rasterio-mask", dem_tif),
        ],
    )
    add(
        "catAB_dem_single_large",
        category="A_B_interactive_single",
        title="Copernicus DEM 30m — Large catchment (35 km radius, ~4.3M cells)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_single_large_35km",
        mode="single",
        reps=reps_med,
        engines=[
            ("skarve-native", dem_tif),
            ("skarve-skv", dem_skv),
            ("skarve-skv-nosum", dem_skv),
            ("exactextract-feature", dem_tif),
            ("gdal-zonal-frac-feature", dem_tif),
            ("gdal-zonal-default", dem_tif),
            ("rasterstats-center", dem_tif),
            ("rasterio-mask", dem_tif),
        ],
    )
    if drop_caches_ok:
        add(
            "catAB_dem_single_large_cold_os",
            category="A_B_interactive_single",
            title="Copernicus DEM 30m — Large 35 km (Verified Cold OS Page Cache)",
            dataset_id="copernicus_dem_30m_utm",
            workload_id="dem_single_large_35km",
            mode="single",
            reps=reps_heavy,
            os_cache="cold",
            engines=[
                ("skarve-native", dem_tif),
                ("skarve-skv", dem_skv),
                ("exactextract-feature", dem_tif),
                ("gdal-zonal-frac-feature", dem_tif),
                ("gdal-zonal-default", dem_tif),
            ],
            notes="Verified sync + /proc/sys/vm/drop_caches=3 executed before every engine run.",
        )

    add(
        "catAB_wp1_single_medium",
        category="A_B_interactive_single",
        title="WorldPop 100m Belgium — Medium catchment (15 km radius, 1 band)",
        dataset_id="worldpop_bel_100m",
        workload_id="wp_single_medium_15km",
        mode="single",
        reps=reps_fast,
        engines=[
            ("skarve-native", wp1_tif),
            ("skarve-skv", wp1_skv),
            ("skarve-skv-nosum", wp1_skv),
            ("exactextract-feature", wp1_tif),
            ("gdal-zonal-frac-feature", wp1_tif),
            ("terra-exact", wp1_tif),
            ("gdal-zonal-default", wp1_tif),
            ("rasterstats-center", wp1_tif),
            ("rasterio-mask", wp1_tif),
        ],
    )
    add(
        "catAB_wc_single_complex_real",
        category="A_B_interactive_single",
        title="ESA WorldCover 10m (1.3B px) — Highest-vertex real municipality",
        dataset_id="worldcover_10m_cog",
        workload_id="wc_single_complex_real",
        mode="single",
        reps=reps_med,
        engines=[
            ("skarve-native", wc_tif),
            ("skarve-skv", wc_skv),
            ("skarve-skv-nosum", wc_skv),
            ("exactextract-feature", wc_tif),
            ("gdal-zonal-frac-feature", wc_tif),
            ("gdal-zonal-default", wc_tif),
            ("rasterstats-center", wc_tif),
            ("rasterio-mask", wc_tif),
        ],
    )
    # 20-band Demographics Interactive Single
    add(
        "catAB_wp20_single_small",
        category="A_B_interactive_multiband",
        title="WorldPop 20-Band Demographics — Small 3 km catchment (all 20 bands)",
        dataset_id="worldpop_bel_20band",
        workload_id="wp_single_small_3km",
        mode="single",
        reps=reps_fast,
        engines=[
            ("skarve-native", wp20_tif),
            ("skarve-skv", wp20_skv),
            ("skarve-skv-nosum", wp20_skv),
            ("skarve-skv-rowgroup", wp20_rg_skv),
            ("exactextract-feature", wp20_tif),
            ("gdal-zonal-frac-feature", wp20_tif),
            ("terra-exact", wp20_tif),
            ("gdal-zonal-default", wp20_tif),
            ("rasterstats-center", wp20_tif),
            ("rasterio-mask", wp20_tif),
        ],
    )
    add(
        "catAB_wp20_single_medium",
        category="A_B_interactive_multiband",
        title="WorldPop 20-Band Demographics — Medium 15 km catchment (all 20 bands)",
        dataset_id="worldpop_bel_20band",
        workload_id="wp_single_medium_15km",
        mode="single",
        reps=reps_med,
        engines=[
            ("skarve-native", wp20_tif),
            ("skarve-skv", wp20_skv),
            ("skarve-skv-nosum", wp20_skv),
            ("skarve-skv-rowgroup", wp20_rg_skv),
            ("exactextract-feature", wp20_tif),
            ("gdal-zonal-frac-feature", wp20_tif),
            ("terra-exact", wp20_tif),
            ("gdal-zonal-default", wp20_tif),
            ("rasterstats-center", wp20_tif),
            ("rasterio-mask", wp20_tif),
        ],
    )
    add(
        "catAB_wp20_single_large",
        category="A_B_interactive_multiband",
        title="WorldPop 20-Band Demographics — Large 45 km catchment (all 20 bands)",
        dataset_id="worldpop_bel_20band",
        workload_id="wp_single_large_45km",
        mode="single",
        reps=reps_med,
        engines=[
            ("skarve-native", wp20_tif),
            ("skarve-skv", wp20_skv),
            ("skarve-skv-nosum", wp20_skv),
            ("skarve-skv-rowgroup", wp20_rg_skv),
            ("exactextract-feature", wp20_tif),
            ("gdal-zonal-frac-feature", wp20_tif),
            ("gdal-zonal-default", wp20_tif),
            ("rasterio-mask", wp20_tif),
        ],
    )

    # =========================================================================
    # CATEGORY D — Persistent Repeated Interactive Queries (25 queries/session)
    # =========================================================================
    add(
        "catD_dem_repeated_25",
        category="D_repeated_persistent",
        title="Copernicus DEM 30m — 25 repeated interactive catchments (persistent session)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_repeated_25",
        mode="repeated",
        reps=reps_med,
        engines=[
            ("skarve-native", dem_tif),
            ("skarve-skv", dem_skv),
            ("skarve-skv-nosum", dem_skv),
            ("exactextract-feature", dem_tif),
            ("gdal-zonal-frac-feature", dem_tif),
            ("gdal-zonal-default", dem_tif),
            ("rasterio-mask", dem_tif),
        ],
    )
    add(
        "catD_wc_repeated_25",
        category="D_repeated_persistent",
        title="ESA WorldCover 10m (1.3B px) — 25 repeated catchments (persistent session)",
        dataset_id="worldcover_10m_cog",
        workload_id="wc_repeated_25",
        mode="repeated",
        reps=reps_heavy,
        engines=[
            ("skarve-native", wc_tif),
            ("skarve-skv", wc_skv),
            ("skarve-skv-nosum", wc_skv),
            ("exactextract-feature", wc_tif),
            ("gdal-zonal-frac-feature", wc_tif),
            ("gdal-zonal-default", wc_tif),
            ("rasterio-mask", wc_tif),
        ],
    )
    add(
        "catD_wp20_repeated_25",
        category="D_repeated_persistent",
        title="WorldPop 20-Band Demographics — 25 repeated catchments (all 20 bands, persistent)",
        dataset_id="worldpop_bel_20band",
        workload_id="wp_repeated_25",
        mode="repeated",
        reps=reps_med,
        engines=[
            ("skarve-native", wp20_tif),
            ("skarve-skv", wp20_skv),
            ("skarve-skv-rowgroup", wp20_rg_skv),
            ("exactextract-feature", wp20_tif),
            ("gdal-zonal-frac-feature", wp20_tif),
            ("gdal-zonal-default", wp20_tif),
            ("rasterio-mask", wp20_tif),
        ],
    )

    # =========================================================================
    # CATEGORY E — High-Throughput Batch (Real Municipalities & 1,000 Hex Grid)
    # =========================================================================
    add(
        "catE_dem_batch_admin",
        category="E_batch_throughput",
        title="Copernicus DEM 30m — All Belgian Municipalities Batch",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_batch_admin",
        mode="batch",
        reps=reps_heavy,
        engines=[
            ("skarve-native", dem_tif),
            ("skarve-skv", dem_skv),
            ("skarve-skv-nosum", dem_skv),
            ("exactextract-feature", dem_tif),
            ("exactextract-raster", dem_tif),
            ("gdal-zonal-frac-feature", dem_tif),
            ("gdal-zonal-frac-raster", dem_tif),
            ("gdal-zonal-default", dem_tif),
            ("rasterstats-center", dem_tif),
            ("rasterio-mask", dem_tif),
        ],
    )
    add(
        "catE_wp20_batch_admin",
        category="E_batch_throughput",
        title="WorldPop 20-Band Demographics — All Belgian Municipalities (20 bands)",
        dataset_id="worldpop_bel_20band",
        workload_id="wp_batch_admin",
        mode="batch",
        reps=reps_heavy,
        engines=[
            ("skarve-native", wp20_tif),
            ("skarve-skv", wp20_skv),
            ("skarve-skv-rowgroup", wp20_rg_skv),
            ("exactextract-feature", wp20_tif),
            ("exactextract-raster", wp20_tif),
            ("gdal-zonal-frac-feature", wp20_tif),
            ("gdal-zonal-frac-raster", wp20_tif),
            ("gdal-zonal-default", wp20_tif),
            ("rasterio-mask", wp20_tif),
        ],
    )
    add(
        "catE_wc_batch_hex_1000",
        category="E_batch_throughput",
        title="ESA WorldCover 10m (1.3B px) — 1,000 Contiguous Hex Grid Batch",
        dataset_id="worldcover_10m_cog",
        workload_id="wc_batch_hex_1000",
        mode="batch",
        reps=reps_heavy,
        engines=[
            ("skarve-native", wc_tif),
            ("skarve-skv", wc_skv),
            ("exactextract-feature", wc_tif),
            ("exactextract-raster", wc_tif),
            ("gdal-zonal-frac-feature", wc_tif),
            ("gdal-zonal-frac-raster", wc_tif),
            ("gdal-zonal-default", wc_tif),
        ],
    )
    add(
        "catE_wp20_batch_hex_1000",
        category="E_batch_throughput",
        title="WorldPop 20-Band Demographics — 1,000 Contiguous Hex Grid (20 bands)",
        dataset_id="worldpop_bel_20band",
        workload_id="wp_batch_hex_1000",
        mode="batch",
        reps=reps_heavy,
        engines=[
            ("skarve-native", wp20_tif),
            ("skarve-skv", wp20_skv),
            ("skarve-skv-rowgroup", wp20_rg_skv),
            ("exactextract-feature", wp20_tif),
            ("exactextract-raster", wp20_tif),
            ("gdal-zonal-frac-feature", wp20_tif),
            ("gdal-zonal-frac-raster", wp20_tif),
            ("gdal-zonal-default", wp20_tif),
        ],
    )

    # =========================================================================
    # CATEGORY F — Scaling Law (Boundary Complexity vs. Interior Area on 10m COG)
    # =========================================================================
    for r_km in [1, 3, 10, 25, 48]:
        add(
            f"catF_wc_scale_{r_km:02d}km",
            category="F_scaling_boundary_vs_area",
            title=f"ESA WorldCover 10m — Concentric Circle Scaling r={r_km} km",
            dataset_id="worldcover_10m_cog",
            workload_id=f"wc_scale_{r_km:02d}km",
            mode="single",
            reps=reps_med if r_km <= 25 else reps_heavy,
            engines=[
                ("skarve-native", wc_tif),
                ("skarve-skv", wc_skv),
                ("skarve-skv-nosum", wc_skv),
                ("exactextract-feature", wc_tif),
                ("gdal-zonal-frac-feature", wc_tif),
                ("gdal-zonal-default", wc_tif),
            ],
        )

    # =========================================================================
    # CATEGORY G — Remote Object Storage (Loopback 0ms, WAN 35ms, Live AWS S3)
    # =========================================================================
    wp20_remote_files = {
        "worldpop_bel_20band.tif": Path(wp20_tif),
        "worldpop_bel_20band_band.skv": Path(wp20_skv),
        "worldpop_bel_20band_rowgroup.skv": Path(wp20_rg_skv),
    }
    dem_remote_files = {
        "copernicus_dem_30m_utm.tif": Path(dem_tif),
        "copernicus_dem_30m_utm.skv": Path(dem_skv),
    }

    for rtt_tag, rtt_val in [("http0ms", 0.0), ("http35ms", 35.0)]:
        add(
            f"catG_{rtt_tag}_wp20_medium",
            category="G1_remote_http_metered",
            title=f"Metered HTTP ({int(rtt_val)} ms RTT) — WorldPop 20-Band Medium 15 km",
            dataset_id="worldpop_bel_20band",
            workload_id="wp_single_medium_15km",
            mode="single",
            reps=reps_remote if rtt_val == 0.0 else reps_heavy,
            transport="metered_http",
            emulated_rtt_ms=rtt_val,
            remote_files=wp20_remote_files,
            engines=[
                ("skarve-native-http-default", "worldpop_bel_20band.tif"),
                ("skarve-native-http-tuned", "worldpop_bel_20band.tif"),
                ("skarve-skv-http", "worldpop_bel_20band_band.skv"),
                ("skarve-skv-rowgroup-http", "worldpop_bel_20band_rowgroup.skv"),
                ("exactextract-feature", "worldpop_bel_20band.tif"),
                ("gdal-zonal-frac-feature", "worldpop_bel_20band.tif"),
                ("rasterio-mask", "worldpop_bel_20band.tif"),
            ],
            notes=f"Local metered HTTP/1.1 range server with {rtt_val:.0f} ms per-request RTT.",
        )

    add(
        "catG_http35ms_dem_large",
        category="G1_remote_http_metered",
        title="Metered HTTP (35 ms WAN RTT) — Copernicus DEM 30m Large 35 km",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_single_large_35km",
        mode="single",
        reps=reps_heavy,
        transport="metered_http",
        emulated_rtt_ms=35.0,
        remote_files=dem_remote_files,
        engines=[
            ("skarve-native-http-default", "copernicus_dem_30m_utm.tif"),
            ("skarve-native-http-tuned", "copernicus_dem_30m_utm.tif"),
            ("skarve-skv-http", "copernicus_dem_30m_utm.skv"),
            ("exactextract-feature", "copernicus_dem_30m_utm.tif"),
            ("gdal-zonal-frac-feature", "copernicus_dem_30m_utm.tif"),
            ("rasterio-mask", "copernicus_dem_30m_utm.tif"),
        ],
        notes="Local metered HTTP/1.1 range server with 35 ms per-request RTT simulating cloud object storage.",
    )

    # Category G2: Live Public AWS S3 HTTPS (strictly separated from loopback!)
    add(
        "catG2_live_s3_worldcover",
        category="G2_remote_live_s3",
        title="Live AWS S3 HTTPS — ESA WorldCover 10m COG (Antwerp 10 km)",
        dataset_id="worldcover_10m_cog",
        workload_id="wc_remote_s3",
        mode="single",
        reps=reps_remote,
        transport="live_s3_https",
        engines=[
            ("skarve-native-http-default", rasters["worldcover_10m_cog"]["source_url"]),
            ("skarve-native-http-tuned", rasters["worldcover_10m_cog"]["source_url"]),
            ("exactextract-feature", rasters["worldcover_10m_cog"]["source_url"]),
            ("gdal-zonal-frac-feature", rasters["worldcover_10m_cog"]["source_url"]),
            ("rasterio-mask", rasters["worldcover_10m_cog"]["source_url"]),
        ],
        notes="Genuine live internet HTTPS range queries against AWS S3 eu-central-1.",
    )
    add(
        "catG2_live_s3_dem",
        category="G2_remote_live_s3",
        title="Live AWS S3 HTTPS — Copernicus DEM GLO-30 COG (Namur 12 km)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_remote_s3",
        mode="single",
        reps=reps_remote,
        transport="live_s3_https",
        engines=[
            ("skarve-native-http-default", rasters["copernicus_dem_30m_utm"]["live_s3_tile_url"]),
            ("skarve-native-http-tuned", rasters["copernicus_dem_30m_utm"]["live_s3_tile_url"]),
            ("exactextract-feature", rasters["copernicus_dem_30m_utm"]["live_s3_tile_url"]),
            ("gdal-zonal-frac-feature", rasters["copernicus_dem_30m_utm"]["live_s3_tile_url"]),
            ("rasterio-mask", rasters["copernicus_dem_30m_utm"]["live_s3_tile_url"]),
        ],
        notes="Genuine live internet HTTPS range queries against AWS S3 copernicus-dem-30m.",
    )

    # =========================================================================
    # CATEGORY H — Adversarial Suite (Actively Probing Where Skarve Loses)
    # =========================================================================
    add(
        "catH_adv_tiny_subpixel_100",
        category="H_adversarial",
        title="Adversarial: 100 Tiny Sub-Pixel Polygons (0.36 px each, DEM 30m)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_adv_tiny_100",
        mode="batch",
        reps=reps_fast,
        engines=[
            ("skarve-native", dem_tif),
            ("skarve-skv", dem_skv),
            ("exactextract-feature", dem_tif),
            ("exactextract-raster", dem_tif),
            ("gdal-zonal-frac-feature", dem_tif),
            ("gdal-zonal-default", dem_tif),
            ("rasterstats-center", dem_tif),
            ("rasterio-mask", dem_tif),
        ],
        notes="Zero interior summary tiles; stresses per-polygon fixed overhead.",
    )
    add(
        "catH_adv_median_quantile",
        category="H_adversarial",
        title="Adversarial: Exact Median & Quartiles (Non-Summarizable, ~349k DEM cells)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_adv_quantile",
        mode="single",
        stat_profile="quantile",
        reps=reps_med,
        engines=[
            ("skarve-native", dem_tif),
            ("skarve-skv", dem_skv),
            ("exactextract-feature", dem_tif),
            ("gdal-zonal-frac-feature", dem_tif),
            ("rasterio-mask", dem_tif),
        ],
        notes="Hierarchical summaries cannot accelerate exact median/quantiles; forces raw pixel collection.",
    )
    add(
        "catH_adv_high_vertex_dem",
        category="H_adversarial",
        title="Adversarial: High-Vertex 6,000-pt Jagged Polygon (DEM 30m)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_adv_high_vertex",
        mode="single",
        reps=reps_med,
        engines=[
            ("skarve-native", dem_tif),
            ("skarve-skv", dem_skv),
            ("skarve-skv-nosum", dem_skv),
            ("exactextract-feature", dem_tif),
            ("gdal-zonal-frac-feature", dem_tif),
        ],
        notes="Boundary-heavy jagged geometry stressing scanline/coverage intersection.",
    )
    add(
        "catH_adv_high_vertex_wc",
        category="H_adversarial",
        title="Adversarial: High-Vertex 6,000-pt Jagged Polygon (WorldCover 10m)",
        dataset_id="worldcover_10m_cog",
        workload_id="wc_adv_high_vertex",
        mode="single",
        reps=reps_med,
        engines=[
            ("skarve-native", wc_tif),
            ("skarve-skv", wc_skv),
            ("skarve-skv-nosum", wc_skv),
            ("exactextract-feature", wc_tif),
            ("gdal-zonal-frac-feature", wc_tif),
        ],
    )
    add(
        "catH_adv_single_band_rowgroup",
        category="H_adversarial",
        title="Adversarial: Single-Band Query on 20-Band Row-Group SKV (Over-Read Penalty)",
        dataset_id="worldpop_bel_20band",
        workload_id="wp_single_medium_15km",
        mode="single",
        bands="0",
        reps=reps_fast,
        engines=[
            ("skarve-native", wp20_tif),
            ("skarve-skv", wp20_skv),
            ("skarve-skv-rowgroup", wp20_rg_skv),
            ("exactextract-feature", wp20_tif),
            ("gdal-zonal-frac-feature", wp20_tif),
        ],
        notes="Selecting 1 band on row_group_v1 decodes all 20 grouped bands on boundary tiles.",
    )
    add(
        "catH_sum_only_vs_terra_single_dem",
        category="H_sum_only_vs_terra",
        title="Sum-Only Fast Path — Copernicus DEM 30m Medium 12 km (incl. R terra)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_single_medium_12km",
        mode="single",
        stat_profile="sum_only",
        reps=reps_fast,
        engines=[
            ("skarve-native", dem_tif),
            ("skarve-skv", dem_skv),
            ("exactextract-feature", dem_tif),
            ("gdal-zonal-frac-feature", dem_tif),
            ("terra-exact", dem_tif),
        ],
        notes="Single catchment sum-only head-to-head with R terra::extract(..., fun='sum', exact=TRUE).",
    )
    add(
        "catH_sum_only_vs_terra_dem",
        category="H_sum_only_vs_terra",
        title="Sum-Only Fast Path — Copernicus DEM 30m Belgian Municipalities (incl. R terra)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_batch_admin",
        mode="batch",
        stat_profile="sum_only",
        reps=reps_heavy,
        timeout_s=90,
        engines=[
            ("skarve-native", dem_tif),
            ("skarve-skv", dem_skv),
            ("exactextract-feature", dem_tif),
            ("exactextract-raster", dem_tif),
            ("gdal-zonal-frac-feature", dem_tif),
            ("gdal-zonal-frac-raster", dem_tif),
            ("terra-exact", dem_tif),
        ],
        notes="Head-to-head sum-only allowing R terra::extract(..., fun='sum', exact=TRUE) native C++ streaming.",
    )
    add(
        "catH_sum_only_vs_terra_wp20",
        category="H_sum_only_vs_terra",
        title="Sum-Only Fast Path — WorldPop 20-Band Belgian Municipalities (incl. R terra)",
        dataset_id="worldpop_bel_20band",
        workload_id="wp_batch_admin",
        mode="batch",
        stat_profile="sum_only",
        reps=reps_heavy,
        timeout_s=90,
        engines=[
            ("skarve-native", wp20_tif),
            ("skarve-skv", wp20_skv),
            ("skarve-skv-rowgroup", wp20_rg_skv),
            ("exactextract-feature", wp20_tif),
            ("exactextract-raster", wp20_tif),
            ("gdal-zonal-frac-feature", wp20_tif),
            ("gdal-zonal-frac-raster", wp20_tif),
            ("terra-exact", wp20_tif),
        ],
    )

    # =========================================================================
    # CATEGORY I — Explicit Multi-Core Hardware Scaling (All Runner CPUs)
    # Strictly separated from the 1-core Category A-H leaderboards.
    # =========================================================================
    add(
        "catI_mt_wc_48km",
        category="I_multicore_scaling",
        title="Multi-Core Scaling — ESA WorldCover 10m 48 km Catchment (~116M cells)",
        dataset_id="worldcover_10m_cog",
        workload_id="wc_scale_48km",
        mode="single",
        reps=reps_med,
        engines=[
            ("skarve-native-mt", wc_tif),
            ("skarve-skv-mt", wc_skv),
            ("gdal-zonal-frac-mt", wc_tif),
            ("skarve-native", wc_tif),
            ("exactextract-feature", wc_tif),
        ],
        notes="All available runner CPUs for *-mt engines vs 1-core baselines on the same runner.",
    )
    add(
        "catI_mt_wc_batch_hex_1000",
        category="I_multicore_scaling",
        title="Multi-Core Scaling — ESA WorldCover 10m 1,000 Hex Grid Batch",
        dataset_id="worldcover_10m_cog",
        workload_id="wc_batch_hex_1000",
        mode="batch",
        reps=reps_heavy,
        engines=[
            ("skarve-native-mt", wc_tif),
            ("skarve-skv-mt", wc_skv),
            ("gdal-zonal-frac-mt", wc_tif),
            ("skarve-native", wc_tif),
            ("exactextract-raster", wc_tif),
        ],
        notes="All available runner CPUs for *-mt engines vs 1-core baselines on the same runner.",
    )
    add(
        "catI_mt_dem_large_35km",
        category="I_multicore_scaling",
        title="Multi-Core Scaling — Copernicus DEM 30m Large 35 km (~4.3M cells)",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_single_large_35km",
        mode="single",
        reps=reps_med,
        engines=[
            ("skarve-native-mt", dem_tif),
            ("skarve-skv-mt", dem_skv),
            ("gdal-zonal-frac-mt", dem_tif),
            ("skarve-native", dem_tif),
            ("exactextract-feature", dem_tif),
        ],
        notes="All available runner CPUs for *-mt engines vs 1-core baselines on the same runner.",
    )
    add(
        "catI_mt_dem_batch_admin",
        category="I_multicore_scaling",
        title="Multi-Core Scaling — Copernicus DEM 30m Belgian Municipalities Batch",
        dataset_id="copernicus_dem_30m_utm",
        workload_id="dem_batch_admin",
        mode="batch",
        reps=reps_heavy,
        engines=[
            ("skarve-native-mt", dem_tif),
            ("skarve-skv-mt", dem_skv),
            ("gdal-zonal-frac-mt", dem_tif),
            ("skarve-native", dem_tif),
            ("exactextract-raster", dem_tif),
        ],
        notes="All available runner CPUs for *-mt engines vs 1-core baselines on the same runner.",
    )
    add(
        "catI_mt_wp20_large_45km",
        category="I_multicore_scaling",
        title="Multi-Core Scaling — WorldPop 20-Band Large 45 km Catchment",
        dataset_id="worldpop_bel_20band",
        workload_id="wp_single_large_45km",
        mode="single",
        reps=reps_med,
        engines=[
            ("skarve-native-mt", wp20_tif),
            ("skarve-skv-mt", wp20_skv),
            ("gdal-zonal-frac-mt", wp20_tif),
            ("skarve-native", wp20_tif),
            ("exactextract-feature", wp20_tif),
        ],
        notes="All available runner CPUs for *-mt engines vs 1-core baselines on the same runner.",
    )
    add(
        "catI_mt_wp20_batch_admin",
        category="I_multicore_scaling",
        title="Multi-Core Scaling — WorldPop 20-Band Belgian Municipalities Batch",
        dataset_id="worldpop_bel_20band",
        workload_id="wp_batch_admin",
        mode="batch",
        reps=reps_heavy,
        engines=[
            ("skarve-native-mt", wp20_tif),
            ("skarve-skv-mt", wp20_skv),
            ("gdal-zonal-frac-mt", wp20_tif),
            ("skarve-native", wp20_tif),
            ("exactextract-raster", wp20_tif),
        ],
        notes="All available runner CPUs for *-mt engines vs 1-core baselines on the same runner.",
    )

    if intensity == "rigorous":
        for radius, tag in [(3, "small_3km"), (30, "horizon_30km")]:
            for count, tif, index in [(1, wp1_tif, wp1_skv), (20, wp20_tif, wp20_skv)]:
                add(
                    f"horizon_wp{count}_sum_{radius:02d}km", category="Horizon_population",
                    title=f"Brussels {radius} km population, {count} band(s), sum only",
                    dataset_id="worldpop_bel_100m" if count == 1 else "worldpop_bel_20band",
                    workload_id=f"wp_single_{tag}", mode="single", stat_profile="sum_only", reps=reps_med,
                    engines=[
                        ("skarve-native", tif), ("skarve-skv", index),
                        ("exactextract-feature", tif), ("exactextract-raster", tif),
                        ("gdal-zonal-frac-feature", tif), ("gdal-zonal-frac-raster", tif),
                        ("terra-exact", tif),
                    ],
                )
    return plan


def execute_item(item: dict, rt: RuntimeConfig, raw_fp, warm_fp=None) -> None:
    bid = item["bench_id"]
    print(f"\n[bench] === {bid}: {item['title']} (reps={item['reps']}, mode={item['mode']}) ===", flush=True)

    bad_warmups = set()

    def run_pass(rep_idx: int, is_warmup: bool, server=None):
        order = list(item["engines"])
        rng = random.Random(stable_seed(bid, rep_idx if not is_warmup else -1))
        rng.shuffle(order)

        records = []
        for position, (eng_id, rspec) in enumerate(order):
            cache_ok = item["os_cache"] != "cold" or try_drop_caches()
            raster_arg = server.url_for(rspec) if server is not None else rspec
            if server is not None:
                server.reset_metrics()
            res = run_engine(
                rt,
                engine=eng_id,
                raster=raster_arg,
                zones_geojson=item["zones_geojson"],
                zones_gpkg=item["zones_gpkg"],
                crs=item["crs"],
                mode=item["mode"],
                stat_profile=item["stat_profile"],
                bands=item["bands"],
                band_count=item["band_count"],
                return_rows=True,
                timeout_s=item["timeout_s"],
            ) if cache_ok else {"ok": False, "error": "Could not verify per-call OS cache eviction"}
            http_metrics = server.snapshot_metrics() if server is not None else None

            rec = {
                "bench_id": bid,
                "category": item["category"],
                "title": item["title"],
                "dataset_id": item["dataset_id"],
                "workload_id": item["workload_id"],
                "mode": item["mode"],
                "stat_profile": item["stat_profile"],
                "bands": item["bands"],
                "band_count": item["band_count"],
                "zone_count": item["zone_count"],
                "estimated_cells_total": item["estimated_cells_total"],
                "os_cache": item["os_cache"] if cache_ok else "unverified",
                "os_cache_requested": item["os_cache"],
                "order": position,
                "rows": res.get("rows"),
                "transport": item["transport"],
                "emulated_rtt_ms": item["emulated_rtt_ms"],
                "rep": rep_idx,
                "planned_reps": item["reps"],
                "engine": eng_id,
                "accuracy_class": ENGINE_META[eng_id]["accuracy_class"],
                "preprocessed": ENGINE_META[eng_id]["preprocessed"],
                "ok": bool(res.get("ok")),
                "unsupported": bool(res.get("unsupported")),
                "timeout": bool(res.get("timeout")),
                "error": res.get("error") or res.get("reason"),
                "compute_wall_ms": res.get("compute_wall_ms"),
                "total_wall_ms": res.get("total_wall_ms"),
                "process_wall_ms": res.get("process_wall_ms"),
                "cpu_ms": res.get("cpu_ms"),
                "peak_rss_mib": res.get("peak_rss_mib"),
                "per_query_ms": res.get("per_query_ms") or [],
                "http_metrics": http_metrics,
                "extra": res.get("extra"),
                "notes": item["notes"],
            }
            records.append(rec)

        check_round(item, records)
        for rec in records:
            eng_id = rec["engine"]
            if is_warmup and not rec["gate"]["accepted"]:
                bad_warmups.add(eng_id)
            if not is_warmup and eng_id in bad_warmups:
                rec["warmup_failed"] = True
            stream = warm_fp if is_warmup else raw_fp
            if stream is not None:
                stream.write(json.dumps(rec, allow_nan=False) + "\n")
                stream.flush()
            http_metrics = rec["http_metrics"]
            if rec["ok"]:
                http_str = ""
                if http_metrics:
                    http_str = f" | reqs={http_metrics['total_requests']} ({http_metrics['body_bytes']/1024:.1f} KiB)"
                rss = rec.get("peak_rss_mib")
                rss_text = f"{rss:6.1f}" if isinstance(rss, (float, int)) else "n/a"
                print(
                    f"  rep={rep_idx} {eng_id:27s} compute={rec['compute_wall_ms']:9.2f} ms  "
                    f"proc={rec['process_wall_ms']:9.2f} ms  rss={rss_text} MiB{http_str} "
                    f"output_ok={rec['gate']['accepted']}",
                    flush=True,
                )
            else:
                print(
                    f"  rep={rep_idx} {eng_id:27s} FAILED/SKIP: {rec['error']}",
                    flush=True,
                )

    if item["transport"] == "metered_http":
        with metered_range_server(item["remote_files"], rtt_ms=item["emulated_rtt_ms"]) as srv:
            for r in range(item["reps"]):
                run_pass(r, is_warmup=False, server=srv)
    else:
        for _ in range(item["warmups"]):
            run_pass(-1, is_warmup=True)
        for r in range(item["reps"]):
            run_pass(r, is_warmup=False)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--intensity", choices=["quick", "standard", "rigorous"], default="standard")
    parser.add_argument("--shard-index", type=int, default=0)
    parser.add_argument("--shard-count", type=int, default=1)
    parser.add_argument("--allow-drop-caches", action="store_true",
                        help="Allow system-wide cache eviction on a disposable, dedicated Linux runner")
    parser.add_argument("--filter", default="", help="Optional substring filter on bench_id")
    parser.add_argument("--skarve-python", default=sys.executable)
    parser.add_argument("--competitor-python", required=True)
    parser.add_argument("--competitor-gdal", default="gdal")
    parser.add_argument("--competitor-rscript", default=None)
    args = parser.parse_args()

    work = args.work.resolve()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)

    rt = RuntimeConfig(
        skarve_python=args.skarve_python,
        competitor_python=args.competitor_python,
        competitor_gdal=args.competitor_gdal,
        competitor_rscript=args.competitor_rscript,
    )

    if not 0 <= args.shard_index < args.shard_count:
        parser.error("Use a zero-based shard index less than the shard count")
    host_info = collect_host_info(rt, work, allow_drop_caches=args.allow_drop_caches)
    host_info.update(intensity=args.intensity, shard_index=args.shard_index, shard_count=args.shard_count)
    (out / "host_info.json").write_text(json.dumps(host_info, indent=2) + "\n")
    print(f"[bench] Host: {host_info['host']['cpu_model']} ({host_info['host']['logical_cpus']} vCPU, {host_info['host']['mem_total_gib']} GiB RAM, drop_caches={host_info['host']['drop_caches_supported']})", flush=True)
    print(f"[bench] Skarve commit: {host_info['skarve_git_sha']} (GDAL {host_info['skarve_linked_gdal']})", flush=True)
    print(f"[bench] Competitors: {host_info['competitor_versions']}", flush=True)

    manifest = json.loads((out / "dataset_manifest.json").read_text())
    skv_prep = json.loads((out / "skv_preparation.json").read_text())["artifacts"]

    plan = build_benchmark_plan(
        manifest,
        skv_prep,
        intensity=args.intensity,
        # Preserve the requested cell even when the probe fails. Each real
        # call must independently verify eviction or log an explicit failure.
        drop_caches_ok=args.allow_drop_caches,
    )
    if args.filter:
        plan = [p for p in plan if args.filter in p["bench_id"]]
        if not plan:
            parser.error("Filter matched no workloads")
    # Hash IDs so optional cache support cannot change the shard of another workload.
    # Seed -5 spreads the slow batches in the archived report across four runners.
    plan = [p for p in plan if stable_seed(p["bench_id"], -5) % args.shard_count == args.shard_index]
    (out / "plan.json").write_text(json.dumps(plan, default=str, indent=2) + "\n")

    raw_path = out / "raw_results.jsonl"
    t_all = time.perf_counter()
    with raw_path.open("w") as raw_fp, (out / "warmups.jsonl").open("w") as warm_fp:
        for idx, item in enumerate(plan, 1):
            print(f"[bench] Progress {idx}/{len(plan)}", flush=True)
            execute_item(item, rt, raw_fp, warm_fp)

    print(f"\n[bench] Finished {len(plan)} workloads in {(time.perf_counter() - t_all)/60.0:.2f} min -> {raw_path}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

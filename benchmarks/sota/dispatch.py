#!/usr/bin/env python3
"""Unified process-isolated engine dispatcher for correctness and timed runs.

Guarantees runtime isolation between Skarve (system GDAL 3.8+ / libdeflate)
and competitor engines (isolated conda-forge GDAL 3.12+ / GEOS 3.14 / R terra).
"""
from __future__ import annotations

import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import time

WORKERS_DIR = Path(__file__).resolve().parent / "workers"
REPO_ROOT = Path(__file__).resolve().parents[2]

ENGINE_META: dict[str, dict] = {
    "skarve-native": {
        "label": "Skarve Native (COG/TIFF)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": False,
        "family": "skarve",
        "color": "#0f766e",
    },
    "skarve-skv": {
        "label": "Skarve SKV (Summaries)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": True,
        "family": "skarve",
        "color": "#0d9488",
    },
    "skarve-skv-nosum": {
        "label": "Skarve SKV (No-Summary Ablation)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": True,
        "family": "skarve",
        "color": "#14b8a6",
    },
    "skarve-skv-rowgroup": {
        "label": "Skarve SKV (Row-Group 20b)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": True,
        "family": "skarve",
        "color": "#065f46",
    },
    "skarve-native-http-default": {
        "label": "Skarve COG HTTP (Default, c=1)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": False,
        "family": "skarve",
        "color": "#0f766e",
    },
    "skarve-native-http-tuned": {
        "label": "Skarve COG HTTP (Cold-Start Tuned, c=8)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": False,
        "family": "skarve",
        "color": "#0284c7",
    },
    "skarve-skv-http": {
        "label": "Skarve SKV HTTP (Summaries, c=8)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": True,
        "family": "skarve",
        "color": "#0d9488",
    },
    "skarve-skv-rowgroup-http": {
        "label": "Skarve SKV Row-Group HTTP (c=8)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": True,
        "family": "skarve",
        "color": "#065f46",
    },
    "exactextract-feature": {
        "label": "exactextract (feature-seq)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": False,
        "family": "exactextract",
        "color": "#2563eb",
    },
    "exactextract-raster": {
        "label": "exactextract (raster-seq)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": False,
        "family": "exactextract",
        "color": "#1d4ed8",
    },
    "gdal-zonal-frac-feature": {
        "label": "GDAL 3.12+ zonal-stats (frac/feature)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": False,
        "family": "gdal",
        "color": "#7c3aed",
    },
    "gdal-zonal-frac-raster": {
        "label": "GDAL 3.12+ zonal-stats (frac/raster)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": False,
        "family": "gdal",
        "color": "#6d28d9",
    },
    "skarve-native-mt": {
        "label": "Skarve Native (COG/TIFF, Multi-Core)",
        "accuracy_class": "class1_multicore",
        "preprocessed": False,
        "family": "skarve",
        "color": "#047857",
    },
    "skarve-skv-mt": {
        "label": "Skarve SKV (Summaries, Multi-Core)",
        "accuracy_class": "class1_multicore",
        "preprocessed": True,
        "family": "skarve",
        "color": "#059669",
    },
    "gdal-zonal-frac-mt": {
        "label": "GDAL 3.12+ zonal-stats (frac, Multi-Core)",
        "accuracy_class": "class1_multicore",
        "preprocessed": False,
        "family": "gdal",
        "color": "#5b21b6",
    },
    "terra-exact": {
        "label": "R terra (exact=TRUE)",
        "accuracy_class": "class1_exact_fractional",
        "preprocessed": False,
        "family": "terra",
        "color": "#d97706",
    },
    "gdal-zonal-default": {
        "label": "GDAL 3.12+ zonal-stats (center/default)",
        "accuracy_class": "class2_discrete_center",
        "preprocessed": False,
        "family": "gdal",
        "color": "#64748b",
    },
    "rasterstats-center": {
        "label": "rasterstats (center-pixel)",
        "accuracy_class": "class2_discrete_center",
        "preprocessed": False,
        "family": "rasterstats",
        "color": "#94a3b8",
    },
    "rasterio-mask": {
        "label": "rasterio.mask + NumPy (center-pixel)",
        "accuracy_class": "class2_discrete_center",
        "preprocessed": False,
        "family": "rasterio",
        "color": "#475569",
    },
}


class RuntimeConfig:
    def __init__(
        self,
        *,
        skarve_python: str,
        competitor_python: str,
        competitor_gdal: str,
        competitor_rscript: str | None = None,
        skarve_library: str | None = None,
    ):
        self.skarve_python = skarve_python
        self.competitor_python = competitor_python
        self.competitor_gdal = competitor_gdal
        self.competitor_rscript = competitor_rscript
        self.skarve_library = skarve_library
        # Derive conda env prefix if competitor_python lives in <prefix>/bin/python
        comp_bin = Path(competitor_python).resolve().parent
        self.competitor_prefix = comp_bin.parent if comp_bin.name == "bin" else None

    def base_env(self) -> dict[str, str]:
        env = {}
        for k in ("HOME", "USER", "TMPDIR", "TEMP", "TMP", "LANG", "LC_ALL", "TZ", "SSL_CERT_FILE", "SSL_CERT_DIR"):
            if k in os.environ:
                env[k] = os.environ[k]
        env["PATH"] = "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
        env["OMP_NUM_THREADS"] = "1"
        env["OPENBLAS_NUM_THREADS"] = "1"
        env["MKL_NUM_THREADS"] = "1"
        env["GDAL_NUM_THREADS"] = "1"
        env["GDAL_CACHEMAX"] = "64"
        env["PROJ_NETWORK"] = "OFF"
        return env

    def skarve_env(self) -> dict[str, str]:
        env = self.base_env()
        env["PYTHONPATH"] = str(REPO_ROOT / "bindings" / "python")
        if self.skarve_library:
            env["SKARVE_LIBRARY"] = self.skarve_library
        env["SKARVE_THREADS"] = "1"
        return env

    def competitor_env(self) -> dict[str, str]:
        env = self.base_env()
        if self.competitor_prefix is not None:
            bin_dir = str(self.competitor_prefix / "bin")
            lib_dir = str(self.competitor_prefix / "lib")
            env["PATH"] = f"{bin_dir}:{env.get('PATH', '/usr/bin:/bin')}"
            env["LD_LIBRARY_PATH"] = lib_dir
            gdal_data = self.competitor_prefix / "share" / "gdal"
            proj_data = self.competitor_prefix / "share" / "proj"
            if gdal_data.is_dir():
                env["GDAL_DATA"] = str(gdal_data)
            if proj_data.is_dir():
                env["PROJ_DATA"] = str(proj_data)
                env["PROJ_LIB"] = str(proj_data)
        return env


def parse_response(line: str, engine: str) -> dict:
    data = json.loads(line)
    if not isinstance(data, dict) or data.get("engine") != engine or type(data.get("ok")) is not bool:
        raise ValueError("Missing or incorrect engine/status")
    # json.loads accepts NaN, Infinity and overflowing exponents.
    json.dumps(data, allow_nan=False)
    if data["ok"]:
        elapsed = data.get("compute_wall_ms")
        if type(elapsed) not in (int, float) or not math.isfinite(elapsed) or elapsed <= 0:
            raise ValueError("Invalid compute time")
    return data


def available_cpus() -> list[int]:
    if hasattr(os, "sched_getaffinity"):
        return sorted(os.sched_getaffinity(0))
    return list(range(os.cpu_count() or 1))


def run_engine(
    rt: RuntimeConfig,
    *,
    engine: str,
    raster: str,
    zones_geojson: str,
    zones_gpkg: str | None,
    crs: str,
    mode: str,
    stat_profile: str = "standard5",
    bands: str = "all",
    band_count: int = 1,
    return_rows: bool = False,
    timeout_s: int = 300,
) -> dict:
    if engine.startswith("skarve-"):
        cmd = [
            rt.skarve_python,
            str(WORKERS_DIR / "skarve_worker.py"),
            "--engine", engine,
            "--raster", raster,
            "--zones-geojson", zones_geojson,
            "--crs", crs,
            "--mode", mode,
            "--stat-profile", stat_profile,
            "--bands", bands,
        ]
        if engine in ("skarve-skv", "skarve-skv-mt", "skarve-skv-rowgroup", "skarve-skv-http", "skarve-skv-rowgroup-http"):
            cmd.extend(["--format", "skv", "--use-summaries", "true"])
        elif engine == "skarve-skv-nosum":
            cmd.extend(["--format", "skv", "--use-summaries", "false"])
        elif engine in ("skarve-native-http-default", "skarve-native-http-tuned"):
            cmd.extend(["--format", "geotiff"])
        if engine in ("skarve-native-http-tuned", "skarve-skv-http", "skarve-skv-rowgroup-http"):
            cmd.extend(["--http-tuned", "--http-concurrency", "8"])
        if return_rows:
            cmd.append("--return-rows")
        env = rt.skarve_env()
        if engine.endswith("-mt"):
            env["SKARVE_THREADS"] = str(len(available_cpus()))
    elif engine.startswith("exactextract-"):
        strategy = "feature-sequential" if engine.endswith("feature") else "raster-sequential"
        cmd = [
            rt.competitor_python,
            str(WORKERS_DIR / "exactextract_worker.py"),
            "--engine", engine,
            "--raster", raster,
            "--zones-geojson", zones_geojson,
            "--crs", crs,
            "--mode", mode,
            "--strategy", strategy,
            "--stat-profile", stat_profile,
            "--bands", bands,
        ]
        if return_rows:
            cmd.append("--return-rows")
        env = rt.competitor_env()
    elif engine.startswith("gdal-zonal-"):
        if engine == "gdal-zonal-default":
            pixels, strategy = "default", "feature"
        elif engine == "gdal-zonal-frac-raster":
            pixels, strategy = "fractional", "raster"
        elif engine == "gdal-zonal-frac-mt":
            pixels, strategy = "fractional", "raster" if mode == "batch" else "feature"
        else:
            pixels, strategy = "fractional", "feature"
        cmd = [
            rt.competitor_python,
            str(WORKERS_DIR / "gdal_zonal_worker.py"),
            "--engine", engine,
            "--raster", raster,
            "--zones-geojson", zones_geojson,
            "--crs", crs,
            "--mode", mode,
            "--pixels", pixels,
            "--strategy", strategy,
            "--stat-profile", stat_profile,
            "--bands", bands,
            "--band-count", str(band_count),
            "--gdal-bin", rt.competitor_gdal,
        ]
        if zones_gpkg:
            cmd.extend(["--zones-gpkg", zones_gpkg])
        if return_rows:
            cmd.append("--return-rows")
        env = rt.competitor_env()
        if engine == "gdal-zonal-frac-mt":
            env["GDAL_NUM_THREADS"] = "ALL_CPUS"
            env["OMP_NUM_THREADS"] = str(len(available_cpus()))
    elif engine in ("rasterstats-center", "rasterio-mask"):
        cmd = [
            rt.competitor_python,
            str(WORKERS_DIR / "rasterstats_worker.py"),
            "--engine", engine,
            "--raster", raster,
            "--zones-geojson", zones_geojson,
            "--crs", crs,
            "--mode", mode,
            "--stat-profile", stat_profile,
            "--bands", bands,
        ]
        if return_rows:
            cmd.append("--return-rows")
        env = rt.competitor_env()
    elif engine == "terra-exact":
        if not rt.competitor_rscript:
            return {"engine": engine, "ok": False, "unsupported": True, "reason": "Rscript not configured"}
        cmd = [
            rt.competitor_rscript,
            str(WORKERS_DIR / "terra_worker.R"),
            "--engine", engine,
            "--raster", raster,
            "--zones-geojson", zones_geojson,
            "--mode", mode,
            "--stat-profile", stat_profile,
            "--bands", bands,
        ]
        if zones_gpkg:
            cmd.extend(["--zones-gpkg", zones_gpkg])
        if return_rows:
            cmd.append("--return-rows")
        env = rt.competitor_env()
    else:
        raise ValueError(f"Unknown engine: {engine}")

    taskset = shutil.which("taskset") if hasattr(os, "sched_getaffinity") else None
    if taskset and not engine.endswith("-mt"):
        cmd = [taskset, "--cpu-list", str(available_cpus()[0]), *cmd]
    t0 = time.perf_counter()
    try:
        proc = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=timeout_s)
    except subprocess.TimeoutExpired:
        return {
            "engine": engine,
            "ok": False,
            "timeout": True,
            "process_wall_ms": round((time.perf_counter() - t0) * 1000.0, 3),
            "error": f"Timed out after {timeout_s}s",
        }
    except (OSError, UnicodeError) as error:
        return {"engine": engine, "ok": False, "error": str(error)[:240]}
    wall_ms = (time.perf_counter() - t0) * 1000.0
    if proc.returncode != 0:
        raw_err = (proc.stderr or proc.stdout).strip()
        lines = [text.strip() for text in raw_err.splitlines() if text.strip() and text.strip() != "Execution halted"]
        last_line = next((line for line in reversed(lines) if line.startswith("Error")),
                         lines[-1] if lines else f"exit {proc.returncode}")
        return {
            "engine": engine,
            "ok": False,
            "process_wall_ms": round(wall_ms, 3),
            "returncode": proc.returncode,
            "error": last_line[:240],
        }
    lines = [ln for ln in proc.stdout.splitlines() if ln.strip().startswith("{")]
    if not lines:
        raw_err = proc.stderr.strip()
        last_line = raw_err.splitlines()[-1].strip() if raw_err else "no stdout JSON"
        return {
            "engine": engine,
            "ok": False,
            "process_wall_ms": round(wall_ms, 3),
            "error": f"No JSON output: {last_line[:200]}",
        }
    try:
        data = parse_response(lines[-1], engine)
    except (ValueError, OverflowError) as error:
        return {"engine": engine, "ok": False, "process_wall_ms": round(wall_ms, 4),
                "error": "Invalid worker JSON: " + str(error)[:180]}
    data["process_wall_ms"] = round(wall_ms, 4)
    return data

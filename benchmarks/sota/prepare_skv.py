#!/usr/bin/env python3
"""Compile lossless SKV v0 snapshots for all benchmark datasets, verifying
each snapshot and recording exact compilation time, CPU time, peak RSS,
and storage amplification.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import time


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def read_vmhwm_kb() -> int:
    try:
        for line in Path("/proc/self/status").read_text().splitlines():
            if line.startswith("VmHWM:"):
                return int(line.split()[1])
    except Exception:
        pass
    return int(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)


def worker_compile(args) -> int:
    from skarve import Skarve

    src = Path(args.source)
    dst = Path(args.output)
    if dst.exists():
        dst.unlink()
    dst.parent.mkdir(parents=True, exist_ok=True)

    opts = {
        "chunk_edge": args.chunk_edge,
        "codec": args.codec,
        "predictor": args.predictor,
        "payload_layout": args.payload_layout,
        "band_group": args.band_group,
        "summaries": True,
        "working_bytes": args.working_bytes,
    }
    t0 = time.perf_counter()
    c0 = time.process_time()
    with Skarve() as engine:
        with engine.infuse(src) as source:
            compilation = source.compile(dst, **opts)
        compile_wall_ms = (time.perf_counter() - t0) * 1000.0
        compile_cpu_ms = (time.process_time() - c0) * 1000.0
        tv0 = time.perf_counter()
        verified = engine.verify_skv(dst)
        verify_wall_ms = (time.perf_counter() - tv0) * 1000.0

    peak_rss_kb = read_vmhwm_kb()
    orig_bytes = src.stat().st_size
    skv_bytes = dst.stat().st_size
    result = {
        "source": str(src),
        "output": str(dst),
        "options": opts,
        "compile_wall_ms": round(compile_wall_ms, 3),
        "compile_cpu_ms": round(compile_cpu_ms, 3),
        "verify_wall_ms": round(verify_wall_ms, 3),
        "peak_rss_mib": round(peak_rss_kb / 1024.0, 2),
        "original_bytes": orig_bytes,
        "skv_bytes": skv_bytes,
        "storage_ratio": round(skv_bytes / orig_bytes, 4) if orig_bytes else None,
        "skv_sha256": sha256_file(dst),
        "summaries_enabled": bool(compilation.get("summaries", True)),
        "compilation": compilation,
        "verified_ok": bool(verified),
    }
    print(json.dumps(result))
    return 0


def run_isolated_compile(
    skarve_python: str,
    repo_root: Path,
    source: Path,
    output: Path,
    *,
    chunk_edge: int,
    band_group: int,
    payload_layout: str,
    predictor: str = "byte_delta_v1",
    codec: str = "deflate",
    working_bytes: int = 128 << 20,
) -> dict:
    env = os.environ.copy()
    env["PYTHONPATH"] = str(repo_root / "bindings" / "python")
    env["GDAL_CACHEMAX"] = "64"
    env["OMP_NUM_THREADS"] = "1"
    env["GDAL_NUM_THREADS"] = "1"
    cmd = [
        skarve_python,
        str(Path(__file__).resolve()),
        "--worker",
        "--source", str(source),
        "--output", str(output),
        "--chunk-edge", str(chunk_edge),
        "--band-group", str(band_group),
        "--payload-layout", payload_layout,
        "--predictor", predictor,
        "--codec", codec,
        "--working-bytes", str(working_bytes),
    ]
    proc = subprocess.run(cmd, env=env, capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(
            f"SKV compile failed for {source} -> {output}:\nSTDOUT:\n{proc.stdout}\nSTDERR:\n{proc.stderr}"
        )
    return json.loads(proc.stdout.strip().splitlines()[-1])


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--skarve-python", default=sys.executable)
    # Worker mode flags
    parser.add_argument("--worker", action="store_true")
    parser.add_argument("--source", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--chunk-edge", type=int, default=128)
    parser.add_argument("--band-group", type=int, default=4)
    parser.add_argument("--payload-layout", default="band")
    parser.add_argument("--predictor", default="byte_delta_v1")
    parser.add_argument("--codec", default="deflate")
    parser.add_argument("--working-bytes", type=int, default=128 << 20)
    args = parser.parse_args()

    if args.worker:
        return worker_compile(args)

    repo_root = Path(__file__).resolve().parents[2]
    work = args.work.resolve()
    out = args.out.resolve()
    skv_dir = work / "skv"
    skv_dir.mkdir(parents=True, exist_ok=True)
    manifest = json.loads((out / "dataset_manifest.json").read_text())
    rasters = manifest["rasters"]

    specs = [
        ("worldcover_10m_cog", "worldcover_10m_cog.skv", 256, 1, "band"),
        ("copernicus_dem_30m_utm", "copernicus_dem_30m_utm.skv", 128, 1, "band"),
        ("worldpop_bel_100m", "worldpop_bel_100m.skv", 128, 1, "band"),
        ("worldpop_bel_20band", "worldpop_bel_20band_band.skv", 128, 1, "band"),
        ("worldpop_bel_20band", "worldpop_bel_20band_rowgroup.skv", 128, 20, "row_group_v1"),
    ]

    results = {}
    for dataset_id, out_name, edge, bg, layout in specs:
        src = Path(rasters[dataset_id]["path"])
        dst = skv_dir / out_name
        key = out_name.replace(".skv", "")
        print(f"[prepare_skv] Compiling {dataset_id} -> {out_name} (edge={edge}, bg={bg}, layout={layout})...", flush=True)
        info = run_isolated_compile(
            args.skarve_python,
            repo_root,
            src,
            dst,
            chunk_edge=edge,
            band_group=bg,
            payload_layout=layout,
        )
        info["dataset_id"] = dataset_id
        results[key] = info
        print(
            f"  -> {info['compile_wall_ms']/1000:.2f}s wall, {info['peak_rss_mib']:.1f} MiB RSS, "
            f"{info['original_bytes']/1e6:.2f} MB -> {info['skv_bytes']/1e6:.2f} MB ({info['storage_ratio']:.2f}x)",
            flush=True,
        )

    payload = {
        "schema": "skarve_sota_skv_prep_v1",
        "artifacts": results,
    }
    (out / "skv_preparation.json").write_text(json.dumps(payload, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

"""Build fresh SKVs with measured cost. Retain the last verified index per raster and CPU budget."""
from __future__ import annotations

import argparse
import datetime
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

from agreement import CASES, MANIFEST, REG, ROOT
from run import emit, sha
from worker import counters, peak_mib


def one(src, dst, kind, options=None):
    from skarve import Skarve
    before = counters()
    cpu = time.process_time_ns()
    started = time.perf_counter_ns()
    with Skarve() as engine, engine.infuse(src) as layer:
        if kind == "rsi":
            built = layer.ward(dst, boundary_source="original", tile_edge=16)
        else:
            layer.compile(str(dst), **(options or dict(chunk_edge=256, summaries=True)))
    elapsed = (time.perf_counter_ns() - started) * 1e-6
    used = (time.process_time_ns() - cpu) * 1e-6
    after = counters()
    rss = peak_mib()

    def delta(k):
        return after[k] - before[k] if k in before and k in after else None
    extra = {}
    if kind == "rsi":
        if sorted(p.relative_to(dst).as_posix() for p in dst.rglob("*") if p.is_file()) != ["summary.rsi"]:
            raise ValueError("Expected a single summary file")
        dst = dst/"summary.rsi"
        extra["build_id"] = built["build_id"]
        with Skarve() as engine, engine.infuse(src) as layer:
            with layer.open_index(dst, expected_build_id=built["build_id"]) as handle:
                handle.inspect()
    else:
        with Skarve() as engine:
            engine.verify_skv(dst)
    print(json.dumps(dict(ms=elapsed, cpu_ms=used, rss_mib=rss, logical_read=delta("rchar"),
                          physical_read=delta("read_bytes"), logical_write=delta("wchar"),
                          physical_write=delta("write_bytes"), bytes=dst.stat().st_size,
                          sha256=sha(dst), status="ok", **extra), allow_nan=False))


def build(args, report, cpus, name):
    spec = MANIFEST["rasters"][name]
    src = args.work / spec["path"]
    if sha(src) != spec["sha256"]:
        raise ValueError(f"{name} differs from holdout")
    source = {}
    if args.cog:
        from retile import check_copy
        cog = args.cog/str(cpus)/name
        check_copy(src,cog)
        src = cog
        source = dict(source=sha(src),source_bytes=src.stat().st_size)
    parent = (args.skv or args.rsi) / str(cpus)
    parent.mkdir(exist_ok=True, parents=True)
    kind = "rsi" if args.rsi else "skv"
    retained = parent / (name + "." + kind)
    if retained.exists():
        raise FileExistsError(retained)
    env = dict(os.environ, SKARVE_THREADS=str(cpus), RAYON_NUM_THREADS=str(cpus), OMP_NUM_THREADS=str(cpus))
    reps = REG["secondary"]["compile_reps"]
    for i in range(1, reps+1):
        with tempfile.TemporaryDirectory(dir=parent) as tmp:
            dst = Path(tmp) / ("new." + kind)
            try:
                p = subprocess.run([sys.executable, __file__, "worker", str(src), str(dst), kind],
                                   timeout=180, env=env, capture_output=True, text=True)
                if p.stderr:
                    print(p.stderr[-500:], file=sys.stderr)
                result = json.loads(p.stdout) if p.returncode == 0 else dict(status="failed", exit=p.returncode)
            except subprocess.TimeoutExpired:
                result = dict(status="timeout")
            if result["status"] == "ok" and i == reps:
                (dst/"summary.rsi" if args.rsi else dst).rename(retained)
            print(name, cpus, i, result["status"], result.get("bytes"), flush=True)
            emit(report, dict(cpus=cpus, raster=name, rep=i, **source, **result))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("work", "report"):
        parser.add_argument("--"+key, type=Path, required=True)
    index = parser.add_mutually_exclusive_group(required=True)
    index.add_argument("--skv", type=Path)
    index.add_argument("--rsi", type=Path)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--cog", type=Path, help="Build from verified existing COGs in the per-budget directories")
    parser.add_argument("--cpus", type=int, nargs="+", default=[1, 4])
    parser.add_argument("--rasters", nargs="+", choices=list(MANIFEST["rasters"]))
    args = parser.parse_args()
    if not re.fullmatch(r"[a-f0-9]{40}", args.sha):
        parser.error("Supply full engine commit")
    args.report.mkdir(exist_ok=True, parents=True)
    primary = [CASES[key]["raster"] for key in REG["primary"]["workloads"]]
    names = args.rasters or list(dict.fromkeys(primary + list(MANIFEST["rasters"])))
    if args.cog:
        from retile import GRIDS
        if not args.skv or set(names)!=set(GRIDS):
            parser.error("The already tiled comparison requires all three COGs and SKV")
    ids = sorted(os.sched_getaffinity(0))
    settings = (dict(kind="rsi", boundary_source="original", tile_edge=16) if args.rsi
                else dict(kind="skv", chunk_edge=256, summaries=True))
    if args.cog:
        settings["owned_cog"] = True
    with (args.report / "host.json").open("x") as info:
        print(json.dumps(dict(commit=args.sha, holdout=sha(ROOT / "holdout.json"),
                              library_sha256=sha(os.environ["SKARVE_LIBRARY"]), cpu_ids=ids,
                              started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                              cpus=args.cpus, rasters=names, program=sha(__file__),
                              **settings), indent=2), file=info)
    with (args.report / "builds.jsonl").open("x") as report:
        for name in names:
            for n in args.cpus:
                if n < 1 or n > len(ids):
                    parser.error("Unavailable CPU count")
                os.sched_setaffinity(0, ids[:n])
                build(args, report, n, name)


if __name__ == "__main__":
    if sys.argv[1:2] == ["worker"]:
        one(Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4])
    else:
        main()

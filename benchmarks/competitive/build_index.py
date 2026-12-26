"""Build fresh SKVs with measured cost. Retain the last verified index per raster and CPU budget."""
from __future__ import annotations

import argparse
import datetime
import json
import os
from pathlib import Path
import re
import resource
import subprocess
import sys
import tempfile
import time

from agreement import CASES, MANIFEST, REG, ROOT
from run import emit, sha
from worker import counters


def one(src, dst):
    from skarve import Skarve
    before = counters()
    cpu = time.process_time_ns()
    started = time.perf_counter_ns()
    with Skarve() as engine, engine.infuse(src) as layer:
        layer.compile(str(dst), chunk_edge=256, summaries=True)
    elapsed = (time.perf_counter_ns() - started) * 1e-6
    used = (time.process_time_ns() - cpu) * 1e-6
    rss = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024
    after = counters()

    def delta(k):
        return after[k] - before[k] if k in before and k in after else None
    with Skarve() as engine:
        engine.verify_skv(dst)
    print(json.dumps(dict(ms=elapsed, cpu_ms=used, rss_mib=rss, logical_read=delta("rchar"),
                          physical_read=delta("read_bytes"), logical_write=delta("wchar"),
                          physical_write=delta("write_bytes"), bytes=dst.stat().st_size,
                          sha256=sha(dst), status="ok"), allow_nan=False))


def build(args, report, cpus, name):
    spec = MANIFEST["rasters"][name]
    src = args.work / spec["path"]
    if sha(src) != spec["sha256"]:
        raise ValueError(f"{name} differs from holdout")
    parent = args.skv / str(cpus)
    parent.mkdir(exist_ok=True, parents=True)
    retained = parent / (name + ".skv")
    if retained.exists():
        raise FileExistsError(retained)
    env = dict(os.environ, SKARVE_THREADS=str(cpus), RAYON_NUM_THREADS=str(cpus), OMP_NUM_THREADS=str(cpus))
    reps = REG["secondary"]["compile_reps"]
    for i in range(1, reps+1):
        with tempfile.TemporaryDirectory(dir=parent) as tmp:
            dst = Path(tmp) / "new.skv"
            try:
                p = subprocess.run([sys.executable, __file__, "worker", str(src), str(dst)],
                                   timeout=180, env=env, capture_output=True, text=True)
                if p.stderr:
                    print(p.stderr[-500:], file=sys.stderr)
                result = json.loads(p.stdout) if p.returncode == 0 else dict(status="failed", exit=p.returncode)
            except subprocess.TimeoutExpired:
                result = dict(status="timeout")
            if result["status"] == "ok" and i == reps:
                dst.rename(retained)
            print(name, cpus, i, result["status"], result.get("bytes"), flush=True)
            emit(report, dict(cpus=cpus, raster=name, rep=i, **result))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("work", "report", "skv"):
        parser.add_argument("--"+key, type=Path, required=True)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--cpus", type=int, nargs="+", default=[1, 4])
    parser.add_argument("--rasters", nargs="+", choices=list(MANIFEST["rasters"]))
    args = parser.parse_args()
    if not re.fullmatch(r"[a-f0-9]{40}", args.sha):
        parser.error("Supply full engine commit")
    args.report.mkdir(exist_ok=True, parents=True)
    primary = [CASES[key]["raster"] for key in REG["primary"]["workloads"]]
    names = args.rasters or list(dict.fromkeys(primary + list(MANIFEST["rasters"])))
    ids = sorted(os.sched_getaffinity(0))
    with (args.report / "host.json").open("x") as info:
        print(json.dumps(dict(commit=args.sha, holdout=sha(ROOT / "holdout.json"),
                              library_sha256=sha(os.environ["SKARVE_LIBRARY"]), cpu_ids=ids,
                              started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                              cpus=args.cpus, rasters=names, program=sha(__file__),
                              chunk_edge=256, summaries=True), indent=2), file=info)
    with (args.report / "builds.jsonl").open("x") as report:
        for name in names:
            for n in args.cpus:
                if n < 1 or n > len(ids):
                    parser.error("Unavailable CPU count")
                os.sched_setaffinity(0, ids[:n])
                build(args, report, n, name)


if __name__ == "__main__":
    if sys.argv[1:2] == ["worker"]:
        one(Path(sys.argv[2]), Path(sys.argv[3]))
    else:
        main()

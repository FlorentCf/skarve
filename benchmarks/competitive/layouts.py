"""Measure SKV representations on a fixed twenty-band query boundary.

This script executes in population.stage's private copy. Only the benchmark
driver changes. No engine build flags, source code or answers are modified.
"""
from __future__ import annotations

import argparse
import datetime
import json
import os
from pathlib import Path
import platform
import random
import re
import subprocess
import sys
import tempfile

from agreement import MANIFEST, REG, ROOT
from build_index import one
from evidence import must, read_json, rows, summarize, validate
from population import CASES, RASTERS, digest, encode
from run import config, emit, rounds, sha
from runner_review import notice, value

RASTER = RASTERS[-1]
WORKLOADS = [k for k in CASES if "_20_" in k]
BUDGETS = [4,1]


def options(edge, delta=False, group=4, rows=False, memory=64):
    return dict(chunk_edge=edge, band_group=group, payload_layout="row_group_v1" if rows else "band",
                codec="deflate", compression_level=3, predictor="byte_delta_v1" if delta else "none",
                summaries=True, working_bytes=memory << 20)


LAYOUTS = {
    "skarve-skv": options(256),
    "skarve-skv-128": options(128),
    "skarve-skv-64": options(64),
    "skarve-skv-256d": options(256, True),
    "skarve-skv-128d": options(128, True),
    "skarve-skv-128d1": options(128, True, 1, memory=128),
    "skarve-skv-128d20": options(128, True, 20, memory=128),
    "skarve-skv-128r20": options(128, True, 20, rows=True, memory=128),
    "skarve-skv-64r20": options(64, True, 20, rows=True, memory=128),
}
OTHERS = ["terrio", "exact-feature", "gdal-feature"]
ENGINES = ["skarve", *LAYOUTS, *OTHERS]
TITLE = "Matched SKV layout trials"


def schedule(cpus, rep):
    entries = list(LAYOUTS)
    random.Random(f"{REG['seed']}/builds/layouts/{cpus}/{rep}").shuffle(entries)
    return entries


def publish(title, msg):
    must(len(msg.encode()) < 4000, "Review table could be truncated")
    notice(title, msg)


def compile_all(args, info):
    grid = MANIFEST["rasters"][RASTER]
    src = args.work/grid["path"]
    must(sha(src) == grid["sha256"], "Input grid changed")
    ids = info["cpu_ids"]
    count = 1 if args.diagnostic else REG["secondary"]["compile_reps"]
    with (args.output/"builds.jsonl").open("x") as stream:
        for n in info["cpus"]:
            os.sched_setaffinity(0, ids[:n])
            target = args.skv/str(n)
            target.mkdir(parents=True)
            env = dict(os.environ, SKARVE_THREADS=str(n), RAYON_NUM_THREADS=str(n), OMP_NUM_THREADS=str(n))
            for rep in range(1, count+1):
                for pos, engine in enumerate(schedule(n, rep)):
                    with tempfile.TemporaryDirectory(dir=target) as scratch:
                        file = Path(scratch)/"new.skv"
                        command = [sys.executable, __file__, "worker", str(src), str(file), engine]
                        try:
                            result = subprocess.run(command, timeout=180, env=env, text=True, capture_output=True)
                            doc = json.loads(result.stdout) if result.returncode == 0 else dict(status="failed")
                        except subprocess.TimeoutExpired:
                            doc = dict(status="timeout")
                        if doc["status"] == "ok" and rep == count:
                            file.rename(target/(engine+".skv"))
                        emit(stream, dict(cpus=n, rep=rep, order=pos, engine=engine, **doc))
                        print(n, rep, engine, doc["status"], flush=True)
                        must(doc["status"] == "ok", "Failed to verify index")


def query(args, info):
    indices = {}
    for n in info["cpus"]:
        for engine in LAYOUTS:
            path = f"{n}/{engine}.skv"
            indices[path] = sha(args.skv/path)
    builds = list(rows(args.output/"builds.jsonl"))
    must(len(builds) == len(indices)*(1 if args.diagnostic else REG["secondary"]["compile_reps"]),
         "Missing build attempt")
    for record in builds:
        key = str(record["cpus"])+"/"+record["engine"]+".skv"
        if args.diagnostic or record["rep"] == REG["secondary"]["compile_reps"]:
            must(indices[key] == record["sha256"], "Different index at query")
    info["indexes"] = indices
    with (args.output/"host.json").open("x") as f:
        print(json.dumps(info, indent=2), file=f)
    with (args.output/"trials.jsonl").open("x") as stream:
        for name in info["cases"]:
            for n in info["cpus"]:
                os.sched_setaffinity(0, info["cpu_ids"][:n])
                base = config(args, "skarve", name, n, info["boundary"])
                configs = {k:dict(base, engine=k) for k in ENGINES}
                for key in LAYOUTS:
                    configs[key]["raster"] = str(args.skv/str(n)/(key+".skv"))
                rounds(args, name, n, info["boundary"], configs, info["pairs"], stream, info["stage"])


def output(folder, meta):
    """Emit complete, paired clocks in small tables for durable audit."""
    validate(meta)
    info = {k:meta[k] for k in ("commit","library_sha256","holdout","cpu_ids","cpu_model","reference")}
    info.update(builds=sha(folder/"builds.jsonl"), trials=sha(folder/"trials.jsonl"),
                plan=digest(encode(meta["settings"])), program=meta["scripts"]["layouts.py"])
    publish(TITLE, json.dumps(info, separators=(",",":")))
    for n in BUDGETS:
        items = [r for r in rows(folder/"builds.jsonl") if r["cpus"] == n]
        doc = [[r["rep"],r["engine"],r["ms"],r["bytes"],r["sha256"]] for r in items]
        publish(f"SKV builds · {n} CPU", json.dumps(doc, separators=(",",":")))
    trials = list(rows(folder/"trials.jsonl"))
    for name in WORKLOADS:
        for n in BUDGETS:
            lines = ["CPUs | configuration | median ms | max RSS MiB | median CPU ms | "
                     "max scaled error | individual paired ms in round order"]
            for engine in ENGINES:
                entries = [r for r in trials if (r["workload"],r["cpus"],r["engine"]) == (name,n,engine)]
                c,times = summarize(folder.name, meta, name, n, engine, entries)
                prefix = f"{n} | {engine} | "
                if c["eligible"]:
                    seq = " ".join(value(times[i]) for i in range(1,c["planned"]+1))
                    summary = " | ".join(value(c[k]) for k in ("ms","rss_mib","cpu_ms","max_scaled"))
                    lines.append(prefix+summary+" | "+seq)
                else:
                    lines.append(prefix+f"excluded | {c['completed']}/{c['planned']} | {str(c['reason'])[:130]}")
            publish(f"Holdout replication · {name} · {n} CPU", "\n".join(lines))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("work","reference","library","bindings","bench","logs","output","skv"):
        parser.add_argument("--"+key, type=Path, required=True)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--diagnostic", action="store_true")
    args = parser.parse_args()
    args.cache_mib, args.memory_mib, args.r = 128, None, args.bench
    if not re.fullmatch("[a-f0-9]{40}", args.sha):
        parser.error("Supply full engine commit")
    must(sha(args.library) == sha(os.environ["SKARVE_LIBRARY"]), "Library mismatch")
    ids = sorted(os.sched_getaffinity(0))
    meta = dict(commit=args.sha, holdout=sha(ROOT/"holdout.json"), registration=sha(ROOT/"registration.json"),
                scripts={s:sha(ROOT/s) for s in ("layouts.py","build_index.py","run.py","worker.py","access.py",
                                                 "agreement.py","evidence.py","runner_review.py","population.py")},
                library_sha256=sha(args.library), reference={s:sha(args.reference/f"{s}.json") for s in WORKLOADS},
                cpu_ids=ids, cpu_model=next(x.split(":")[-1].strip()
                            for x in Path("/proc/cpuinfo").read_text().splitlines() if x.startswith("model name")),
                started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                platform=platform.platform(), python=platform.python_version(), settings=LAYOUTS,
                stage="secondary", pairs=REG["secondary"]["repetitions"], boundary="warm-files",
                engines=ENGINES, cases=WORKLOADS, cpus=BUDGETS, cache_mib=args.cache_mib)
    if args.diagnostic:
        meta.update(stage="diagnostic", pairs=0, cpus=[1])
    must(max(meta["cpus"]) <= len(ids), "Insufficient CPU budget")
    args.logs.mkdir(exist_ok=True, parents=True)
    args.output.mkdir(parents=True)
    (args.output/"plan.json").write_bytes(encode(meta))
    compile_all(args, meta)
    query(args, meta)
    if not args.diagnostic:
        output(args.output, meta)


if __name__ == "__main__":
    if len(sys.argv) == 5 and sys.argv[1] == "worker":
        one(Path(sys.argv[2]), Path(sys.argv[3]), "skv", LAYOUTS[sys.argv[4]])
    else:
        main()

"""Independent application sessions. Rebuild a fresh index, then charge each file query.

The application clock excludes the integrity check that *follows* the last
query and the cost of the harness. No materialized index, handle or answer
survives the session. See DECISIONS.md for the two different repeated designs.
"""
from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import re
import sys
import tempfile
import time

from agreement import CASES, REG, ROOT
from evidence import expected_order, must
from run import Process, check_case, config, emit, runtime, sha
from worker import counters, kept_open, once, peak_mib, setup

HORIZON = dict(three=64, thirty=18, drive=16, retail=12, visit=75)
ENGINES = ["skarve", "skarve-skv", "exact-feature", "exact-raster", "gdal-feature", "gdal-raster",
           "gdal-feature-rows", "terrio", "cogzilla", "geos-grid", "prefix-direct", "prefix-map"]
PREPARED = {"skarve-skv", "prefix-map"}
SCRIPTS = ("sessions.py", "run.py", "worker.py", "agreement.py", "access.py", "evidence.py",
           "sparse_trials.py", "boundary_sum.py", "rectangles.py", "planar.py", "geos_grid.cpp")


def build(src, dst):
    """Match the normal index builders up to close. No post-write verification yet."""
    if dst.suffix == ".skv":
        import skarve
        with skarve.Skarve() as engine, engine.infuse(src) as layer:
            layer.compile(str(dst), chunk_edge=256, summaries=True)
    else:
        import numpy as np
        from boundary_sum import row_prefix
        from rectangles import read

        crs, affine, table = read(src, row_prefix)
        np.save(dst, table, allow_pickle=False)
        meta = dict(crs=crs, affine=list(affine)[:6])
        dst.with_suffix(".json").write_text(json.dumps(meta)+"\n")


def verify(src, dst):
    if dst.suffix == ".skv":
        import skarve
        with skarve.Skarve() as engine:
            engine.verify_skv(dst)
    else:
        import numpy as np
        import rasterio
        from rectangles import load_table

        crs, affine, table = load_table(dst)
        with rasterio.open(src) as source:
            must(source.crs.to_string() == crs and source.transform == affine, "Different grid")
            values = source.read(1, masked=True).filled(0)
            must(np.array_equal(table[:, 0], np.zeros(values.shape[0]))
                 and np.array_equal(table[:, 1:], np.cumsum(values, axis=1, dtype="float64")),
                 "Prefix verification failed")


def timed(function, *args):
    before = counters()
    cpu = time.process_time_ns()
    start = time.perf_counter_ns()
    function(*args)
    ms = (time.perf_counter_ns()-start)*1e-6
    used = (time.process_time_ns()-cpu)*1e-6
    after = counters()

    def delta(k):
        return after[k]-before[k] if k in before and k in after else None
    return dict(ms=ms, cpu_ms=used, logical_read=delta("rchar"), physical_read=delta("read_bytes"))


def session(cfg):
    name, engine = cfg["case"], cfg["engine"]
    source = Path(cfg["raster"])
    with tempfile.TemporaryDirectory() as work:
        index = engine in PREPARED
        if index:
            suffix = ".skv" if engine == "skarve-skv" else ".npy"
            dst = Path(work)/("grid"+suffix)
            cfg = dict(cfg, raster=str(dst))
        plans = [dict(cfg, zones=z) for z in cfg["files"]]
        functions = [setup(p) for p in plans]  # No input handles in the file-to-table adapters.
        init = timed(build, source, dst) if index else None
        if init:
            init["bytes"] = sum(f.stat().st_size for f in Path(work).iterdir())
            must(kept_open(cfg) == kept_open(dict(cfg, raster=str(source))) == 0, "Build leaked a handle")

        replies, opened = [], []
        for i in range(cfg["length"]):
            j = i % len(plans)
            answer = once(functions[j])
            opened.append(kept_open(plans[j]))
            replies.append(answer)
        rss = peak_mib()
        if init:
            init["verification_ms"] = timed(verify, source, dst)["ms"]
            init["sha256"] = sha(dst)
            if engine == "prefix-map":
                init["metadata_sha256"] = sha(dst.with_suffix(".json"))

        def total(k):
            values = [r[k] for r in ([init] if init else [])+replies]
            return math.fsum(values) if None not in values else None
        return dict(ok=True, case=name, tables=[r["table"] for r in replies], query_ms=[r["ms"] for r in replies],
                    open_inputs_after=max(opened), preparation=init, rss_mib=rss, ms=total("ms"),
                    cpu_ms=total("cpu_ms"), logical_read=total("logical_read"), physical_read=total("physical_read"))


def child(cfg):
    for _ in sys.stdin:
        try:
            emit(sys.stdout, session(cfg))
        except Exception as error:
            emit(sys.stdout, dict(ok=False, error=f"{type(error).__name__} {error}"))


def group_answers(name, tables):
    """The visit oracle has one ordered table of 25 distinct stores per cycle."""
    if name != "visit":
        return tables
    count = CASES[name]["count"]
    must(len(tables) % count == 0, "Partial visit cycle")
    must(all(isinstance(t.get("ids"), list) and len(t["ids"]) == 1
             and isinstance(t.get("columns"), list) and len(t["columns"]) == 1
             and isinstance(t["columns"][0], list) and len(t["columns"][0]) == 1 for t in tables),
         "Expected one complete sum for each visit")
    groups = []
    for i in range(0, len(tables), count):
        batch = tables[i:i+count]
        groups.append(dict(ids=[t["ids"][0] for t in batch], columns=[[t["columns"][0][0] for t in batch]]))
    return groups


def assess(reply, name, length, gate):
    tables = reply.pop("tables", None)
    if not reply.get("ok"):
        reply.setdefault("status", "failed")
        return reply
    try:
        must(reply.pop("case") == name and len(tables) == length and len(reply["query_ms"]) == length,
             "Unexpected schedule or reply length")
        must(reply["open_inputs_after"] == 0, "Input retained within a session")
        checks = [gate.check(t) for t in group_answers(name, tables)]
        missing = next((c for c in checks if not c.get("valid")), None)
        if missing:
            return dict(reply, check=missing, status="invalid")
        digests = [c["answer_sha256"] for c in checks]
        aggregate = hashlib.sha256("".join(digests).encode("ascii")).hexdigest()
        result = dict(valid=True, mismatches=0, null_mismatches=0, groups=len(checks),
                      slots=checks[0]["slots"], checked=sum(c["slots"] for c in checks),
                      answer_sha256=aggregate, different_answers=len(set(digests)),
                      max_scaled=max(c["max_scaled"] for c in checks),
                      max_abs=max(c["max_abs"] for c in checks), tighter=sum(c["tighter"] for c in checks))
        return dict(reply, check=result, status="ok", time_ms=reply["ms"])
    except (ValueError, KeyError, TypeError) as err:
        return dict(reply, status="invalid", error=str(err))


def launch(args, cfg):
    command, env = runtime(args, cfg)
    must(command[1] == str(ROOT/"worker.py"), "Expected the Python worker interface")
    return [command[0], str(ROOT/"sessions.py"), "child", command[-1]], env


def split_visits(args, temporary):
    import geopandas as gpd
    import shapely

    original = gpd.read_file(args.work/"zones/visit.gpkg", layer="zones")
    result = []
    for i in range(len(original)):
        single = original.iloc[i:i+1]
        path = temporary/f"visit-{i}.gpkg"
        single.to_file(path, layer="zones", driver="GPKG")
        read = gpd.read_file(path, layer="zones")
        must(list(read.zone_id) == list(single.zone_id) and read.crs == single.crs
             and shapely.equals_exact(read.geometry.iloc[0], single.geometry.iloc[0], 0),
             "Single-store file changed a visit")
        result.append(str(path))
    return result


def trials(args, meta, name, cpu, stream):
    gate = check_case(args, name)
    with tempfile.TemporaryDirectory() as work:
        source = config(args, "skarve", name, cpu, "warm-files")
        files = split_visits(args, Path(work)) if name == "visit" else [source["zones"]]
        length = meta["horizon"][name]
        workers = {}
        for engine in meta["engines"]:
            cfg = dict(source, engine=engine, case=name, files=files, length=length)
            if engine == "geos-grid":
                cfg["grid_so"] = str(args.geos_grid)
            workers[engine] = Process(args, cfg)
        print(name, cpu, "CPUs", length, "queries", flush=True)
        try:
            for i in range(meta["pairs"]+1):
                for pos, engine in enumerate(expected_order(meta, name, cpu, i)):
                    worker = workers[engine]
                    reply = assess(worker.call(), name, length, gate)
                    emit(stream, dict(workload=name, cpus=cpu, boundary=meta["boundary"], engine=engine,
                                      stage=meta["stage"], planned=meta["pairs"], rep=i, order=pos, **reply))
                    if i == 0 or reply["status"] != "ok":
                        print(i, engine, reply["status"], reply.get("error", "")[:120], flush=True)
                    if i == 0 and not reply.get("ok"):
                        worker.problem = reply.get("error", "Failed warm-up")
        finally:
            for worker in workers.values():
                worker.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("work","reference","bench","library","bindings","geos-grid","output","logs"):
        parser.add_argument("--"+key, type=Path, required=True)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--diagnostic", action="store_true", help="Shortened unmeasured adapter check on one CPU")
    parser.add_argument("--cases", choices=list(HORIZON), nargs="+", default=list(HORIZON))
    args = parser.parse_args()
    args.launcher, args.memory_mib, args.cache_mib = launch, None, 128
    args.skv = args.r = args.output
    if not re.fullmatch("[a-f0-9]{40}", args.sha):
        parser.error("Supply full engine commit")
    if not args.diagnostic and args.cases != list(HORIZON):
        parser.error("The full session design is required")
    cpu_ids = sorted(os.sched_getaffinity(0))
    limits = Path("/sys/fs/cgroup")
    meta = dict(commit=args.sha, holdout=sha(ROOT/"holdout.json"), registration=sha(ROOT/"registration.json"),
                scripts={p:sha(ROOT/p) for p in SCRIPTS}, library_sha256=sha(args.library),
                grid_sha256=sha(args.geos_grid), reference={s:sha(args.reference/f"{s}.json") for s in args.cases},
                cpu_ids=cpu_ids, cpu_model=next(x.split(":")[-1].strip()
                            for x in Path("/proc/cpuinfo").read_text().splitlines() if x.startswith("model name")),
                started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                limits={p:(limits/p).read_text().strip() for p in ("cpu.max","memory.max") if (limits/p).exists()},
                platform=platform.platform(), python=platform.python_version(), category="sessions",
                stage="secondary", pairs=REG["secondary"]["repetitions"], boundary="reuse", engines=ENGINES,
                cases=args.cases, horizon=HORIZON, cpus=[1,4], cache_mib=args.cache_mib)
    if args.diagnostic:
        meta.update(stage="diagnostic", pairs=0, cpus=[1],
                    horizon={name:25 if name == "visit" else 2 for name in args.cases})
    args.logs.mkdir(exist_ok=True, parents=True)
    args.output.mkdir(exist_ok=True, parents=True)
    with (args.output/"host.json").open("x") as f:
        print(json.dumps(meta, indent=2), file=f)
    with (args.output/"trials.jsonl").open("x") as f:
        for name in meta["cases"]:
            for cpu in meta["cpus"]:
                must(cpu <= len(cpu_ids), "Insufficient CPUs")
                os.sched_setaffinity(0, cpu_ids[:cpu])
                trials(args, meta, name, cpu, f)


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "child":
        child(json.loads(sys.argv[2]))
    else:
        main()

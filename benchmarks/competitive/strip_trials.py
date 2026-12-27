"""Compare native WorldPop strips, paid tiled copies, SKV and mapped row sums."""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import platform
import re

from agreement import MANIFEST, REG, ROOT
from evidence import cog_builds, must, read_json, rows
from retile import SETTINGS, register
from run import config, select_cpus, sha, trial
from transfer import CASES, PROGRAM, SOURCES

DIRECT = ("skarve", "exact-feature", "exact-raster", "gdal-feature", "gdal-raster",
          "terrio", "cogzilla", "prefix-direct")
TILED = tuple(k+"-cog" for k in DIRECT)
ENGINES = ["skarve", "skarve-skv", *DIRECT[1:], "prefix-map", *TILED]
SCRIPTS = ("run.py", "worker.py", "worker.R", "oracle.py", "access.py", "agreement.py",
           "boundary_sum.py", "sparse_trials.py", "rectangles.py", "retile.py", "strip_trials.py")
CPU = 4
CONVERSION = "WorldPop grid conversions"


def measure(base, report, engine):
    args = argparse.Namespace(work=base/"frozen", reference=base/"ref", skv=base/"skv",
                              row_prefix=base/"rows", cog=base/"cog", library=Path(os.environ["SKARVE_LIBRARY"]),
                              bindings=Path(os.environ["PYTHONPATH"]), bench=base/"gdal", r=base/"unused",
                              output=report/"paired", logs=base/"logs", stage="secondary", cache_mib=128,
                              memory_mib=None, reuse_index=None, rtt_ms=None, boundary="warm-files",
                              cases=list(CASES), cpus=[CPU], engines=ENGINES)
    must(re.fullmatch("[a-f0-9]{40}", engine) and set(SOURCES) <= set(MANIFEST["rasters"])
         and (args.work/"holdout.json").read_bytes() == (ROOT/"holdout.json").read_bytes(),
         "Unexpected WorldPop inputs or candidate")
    pairs = REG["secondary"]["repetitions"]
    prefixes = {}
    for case in CASES:
        grid = MANIFEST["workloads"][case]["raster"]
        label = f"{CPU}/{grid}"
        if label not in prefixes:
            path = Path(config(args, "prefix-map", case, CPU, args.boundary)["raster"])
            prefixes[label] = dict(sha256=sha(path), meta_sha256=sha(path.with_suffix(".json")))
    indexes = [f"{CPU}/{grid}.skv" for grid in SOURCES]
    meta = dict(commit=engine, library_sha256=sha(args.library), holdout=sha(ROOT/"holdout.json"),
                scripts={p: sha(ROOT/p) for p in SCRIPTS}, indexes={k:sha(args.skv/k) for k in indexes},
                prefixes=prefixes, registration=sha(ROOT/"registration.json"),
                reference={k:sha(args.reference/(k+".json")) for k in CASES},
                started=datetime.now(timezone.utc).isoformat(), cpu_ids=sorted(os.sched_getaffinity(0)),
                cpu_model=next(x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                               if x.startswith("model name")),
                platform=platform.platform(), python=platform.python_version(), stage=args.stage,
                boundary=args.boundary, cases=args.cases, engines=ENGINES, cpus=args.cpus,
                pairs=pairs, cache_mib=args.cache_mib, memory_mib=None, reuse_index=None)
    register(args, meta)
    cog_builds(report/"tiles", meta, settings=SETTINGS)
    args.output.mkdir()
    args.logs.mkdir(exist_ok=True)
    with (args.output/"host.json").open("x") as stream:
        print(json.dumps(meta, indent=2), file=stream)
    with (args.output/"trials.jsonl").open("x") as stream:
        for case in CASES:
            select_cpus(meta["cpu_ids"], CPU)
            trial(args, case, CPU, args.boundary, ENGINES, pairs, stream, args.stage)


def receipts(report, emit, package_info):
    """Emit provenance separately so there are at most ten notices per step."""
    folder = report/"paired"
    meta = read_json(folder/"host.json")
    must(meta["cpus"] == [CPU] and meta["cases"] == list(CASES) and meta["engines"] == ENGINES,
         "Different grid comparison plan")
    for row in rows(folder/"trials.jsonl"):
        if row.get("ok"):
            mask = meta["cpu_ids"][:CPU]
            must(row.get("assigned_cpus") == mask and row.get("observed_cpus")
                 and set(row["observed_cpus"]) <= set(mask), "Unexpected CPU assignment")
    info = package_info(meta)
    info.pop("r_lock")
    info.update(prefix_builds=sha(report/"rows/builds.jsonl"), skv_builds=sha(report/"indexes/builds.jsonl"))
    converted = report/"tiles"
    cog_builds(converted, meta, settings=SETTINGS)
    prices = [[r[k] for k in ("rep", "cpus", "raster", "ms", "bytes", "status", "cpu_ms", "rss_mib",
                               "logical_read", "physical_read")] for r in rows(converted/"builds.jsonl")]
    conversion = dict(files=meta["cog_files"], builds=sha(converted/"builds.jsonl"),
                      conversion=read_json(converted/"host.json"), prices=prices)
    for title, obj in ((PROGRAM, info), (CONVERSION, conversion)):
        payload = json.dumps(obj, separators=(",", ":"), allow_nan=False)
        must(len(payload.encode()) <= 3900, "Conversion receipt too large")
        emit(title, payload)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("measure", "receipts"))
    parser.add_argument("--base", type=Path, required=True)
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    from runner_review import full_receipt, notice, replication
    if args.step == "measure":
        measure(args.base, args.report, os.environ["ENGINE_SHA"])
        replication(args.report)
    else:
        receipts(args.report, notice, full_receipt)


if __name__ == "__main__":
    main()

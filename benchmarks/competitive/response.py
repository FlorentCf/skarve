"""Time one open raster from acquisition through 25 delivered answers and close."""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import platform
import re

from agreement import CASES, REG, ROOT, finite_number
from run import config, runtime, select_cpus, sha, trial

SEQUENCES = ["visit", "return"]
TARGETS = ["skarve", "skarve-skv", "skarve-memory"]
ENGINES = [*TARGETS, "terrio", "terrio-lazy", "exact-feature", "exact-raster",
           "gdal-feature-rows", "gdal-raster-rows", "cogzilla", "prefix-ram", "prefix-map"]
SCRIPTS = ("response.py", "response_worker.py", "run.py", "worker.py", "sparse_trials.py",
           "rectangles.py", "boundary_sum.py", "access.py", "agreement.py", "oracle.py")
# The retained files are from the pinned planar study. The reader is unchanged.
# Its newer CLI also supports a subset of grids and temporary build outputs.
PREFIX_BUILDER = "69a71edebaf12b42679ff210bfe5ce7e45fa792bef9cecf0421ce06d270a7b62"


def launch(args, cfg):
    command, env = runtime(args, cfg)
    command[1] = str(ROOT / "response_worker.py")
    return command, env


def verify(meta):
    if (meta["category"] != "response" or meta["stage"] != "secondary"
            or meta["boundary"] != "persistent" or meta["cache_mib"] != 128
            or meta["cpus"] != [1, 4] or meta["cases"] != SEQUENCES or meta["engines"] != ENGINES
            or meta["pairs"] != REG["secondary"]["repetitions"] or meta["reuse_index"] is not None
            or meta["memory_mib"] is not None or set(meta["scripts"]) != set(SCRIPTS)):
        raise ValueError("Unexpected response-time study")
    if (set(meta["indexes"]) != {f"{n}/pop.tif.skv" for n in meta["cpus"]}
            or set(meta["prefixes"]) != {f"{n}/pop.tif" for n in meta["cpus"]}):
        raise ValueError("Different prepared source set")


def inspect(row):
    """The per-query timer must fit inside the corresponding delivery interval."""
    if (row.get("open_inputs_after") != 0 or not finite_number(row.get("setup_rss_mib"))
            or row["setup_rss_mib"] <= 0):
        return "Retained source or missing memory measurement"
    if any(not finite_number(row.get(key)) or row[key] <= 0 for key in ("opened_ms", "ms")):
        return "Missing or invalid opening or session clock"
    count = CASES[row["workload"]]["count"]
    for key in ("delivery_ms", "query_ms"):
        values = row.get(key)
        if (not isinstance(values, list) or len(values) != count
                or not all(finite_number(t) and t > 0 for t in values)):
            return "Missing or invalid response timings"
    last = row["opened_ms"]
    for duration, delivered in zip(row["query_ms"], row["delivery_ms"]):
        if last + duration > delivered + 1e-6 or delivered <= last or delivered > row["ms"]:
            return "Response clocks disagree"
        last = delivered
    return None


def results(folder):
    """Keep opening on all 25 prefix clocks. Disk builds are priced separately."""
    from evidence import analyze, rows, read_json
    from session_review import compare
    from statistics import median
    verify(read_json(folder / "host.json"))
    report = analyze(folder)
    samples = {(c["case"], c["cpus"], c["engine"]): {} for c in report["cells"] if c["eligible"]}
    for row in rows(folder / "trials.jsonl"):
        key = (row["workload"], row["cpus"], row["engine"])
        if row["rep"] and key in samples:
            samples[key][row["rep"]] = row["delivery_ms"]
    for name in SEQUENCES:
        for cpu in (1, 4):
            ledger = {engine: [d[i] for i in sorted(d)] for (case, n, engine), d in samples.items()
                      if (case, n) == (name, cpu)}
            direct = [e for e in ledger if e not in TARGETS and e != "prefix-map"]
            best = min(direct, key=lambda e: median(a[-1] for a in ledger[e]), default=None)
            for target in TARGETS:
                if target not in ledger:
                    continue
                for other in ledger:
                    if other != target:
                        for item in compare(ledger[target], ledger[other]):
                            yield dict(series=folder.name, case=name, cpus=cpu, target=target,
                                       rival=other, best_direct=best, **item)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("work", "reference", "library", "bindings", "r", "bench", "skv", "row-prefix",
                 "output", "logs"):
        parser.add_argument("--" + name, type=lambda s: Path(s).resolve(), required=True)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--stage", choices=("diagnostic", "secondary"), required=True)
    args = parser.parse_args()
    args.launcher, args.memory_mib, args.cache_mib = launch, None, 128
    args.reuse_index, args.rtt_ms = None, None
    if (not re.fullmatch("[0-9a-f]{40}", args.sha)
            or (args.work / "holdout.json").read_bytes() != (ROOT / "holdout.json").read_bytes()):
        parser.error("Expected the frozen inputs and a full engine revision")
    measured = args.stage == "secondary"
    cpus = [1, 4] if measured else [1]
    pairs = REG["secondary"]["repetitions"] if measured else 0
    limits = Path("/sys/fs/cgroup")
    prefixes = {}
    for n in cpus:
        path = Path(config(args, "prefix-map", "visit", n, "persistent")["raster"])
        prefixes[f"{n}/pop.tif"] = dict(sha256=sha(path), meta_sha256=sha(path.with_suffix(".json")))
    indexes = [f"{n}/pop.tif.skv" for n in cpus]
    meta = dict(commit=args.sha, library_sha256=sha(args.library), category="response",
                holdout=sha(ROOT / "holdout.json"), scripts={p: sha(ROOT / p) for p in SCRIPTS},
                registration=sha(ROOT / "registration.json"), cpu_ids=sorted(os.sched_getaffinity(0)),
                reference={k: sha(args.reference / (k + ".json")) for k in SEQUENCES},
                indexes={key: sha(args.skv / key) for key in indexes}, prefixes=prefixes,
                started=datetime.now(timezone.utc).isoformat(),
                limits={k: (limits / k).read_text().strip() for k in ("cpu.max", "memory.max")
                        if (limits / k).exists()},
                cpu_model=next(x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                               if x.startswith("model name")),
                platform=platform.platform(), python=platform.python_version(), stage=args.stage,
                boundary="persistent", cases=SEQUENCES, engines=ENGINES, cpus=cpus,
                pairs=pairs, cache_mib=args.cache_mib, memory_mib=None, reuse_index=None)
    if measured:
        verify(meta)
    args.output.mkdir(parents=True, exist_ok=True)
    args.logs.mkdir(parents=True, exist_ok=True)
    with (args.output / "host.json").open("x") as f:
        print(json.dumps(meta, indent=2), file=f)
    with (args.output / "trials.jsonl").open("x") as stream:
        for name in SEQUENCES:
            for n in cpus:
                select_cpus(meta["cpu_ids"], n)
                trial(args, name, n, meta["boundary"], ENGINES, pairs, stream, args.stage)


if __name__ == "__main__":
    main()

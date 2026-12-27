"""A four-CPU file-to-table comparison with warm GDAL and exactextract pools."""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import platform
import re

from agreement import CASES, REG, ROOT, finite_number
from pool_reader import BASE, COUNT, POOLED
from run import runtime, select_cpus, sha, trial

BATCHES = ["drive", "admin", "retail", "hex", "boxes"]
ENGINES = ["skarve", "skarve-skv", "terrio", *BASE, *POOLED]
SCRIPTS = ("batch_readers.py", "pool_reader.py", "run.py", "worker.py", "access.py",
           "agreement.py", "oracle.py")


def launch(args, cfg):
    command, env = runtime(args, cfg)
    if cfg["engine"] in POOLED:
        command[1] = str(ROOT / "pool_reader.py")
        env.update(GDAL_NUM_THREADS="1", OMP_NUM_THREADS="1")
        if cfg["engine"].endswith("-processes"):
            env["GDAL_CACHEMAX"] = str(args.cache_mib // COUNT)
    return command, env


def verify(meta):
    if (meta["category"] != "batch-readers" or meta["stage"] != "secondary"
            or meta["boundary"] != "warm-files" or meta["cache_mib"] != 128
            or meta["cpus"] != [4] or meta["cases"] != BATCHES or meta["engines"] != ENGINES
            or meta["pairs"] != REG["secondary"]["repetitions"] or meta["reuse_index"] is not None
            or meta["memory_mib"] is not None or set(meta["scripts"]) != set(SCRIPTS)):
        raise ValueError("Unexpected reader pool schedule")
    if set(meta["indexes"]) != {f"4/{CASES[k]['raster']}.skv" for k in BATCHES}:
        raise ValueError("Different prepared source set")


def inspect(row):
    """Check all additional workers, independently of the coordinator's mask."""
    if row["engine"] not in POOLED:
        return None
    if (row.get("pool_size") != COUNT or row.get("open_inputs_after") != 0
            or not finite_number(row.get("pool_start_ms")) or row["pool_start_ms"] <= 0):
        return "Missing pool or retained input"
    if row["engine"].endswith("-threads"):
        if row.get("child_affinity") != [] or row.get("child_peaks_mib") != []:
            return "Unexpected helper processes for the thread pool"
        return None
    seen = row.get("child_affinity")
    if (not isinstance(seen, list) or not seen or any(type(c) is not int or c not in row["assigned_cpus"]
                                                       for c in seen)):
        return "Missing or out-of-budget child CPU evidence"
    peaks = row.get("child_peaks_mib")
    if (not isinstance(peaks, list) or len(peaks) != COUNT or not all(finite_number(p) and p > 0 for p in peaks)
            or not finite_number(row.get("rss_mib")) or row["rss_mib"] <= 0
            or row.get("pool_upper_mib") != row["rss_mib"] + sum(peaks)):
        return "Missing or inconsistent group memory bound"
    for key in ("cpu_ms", "logical_read", "physical_read"):
        c, p = row.get("child_" + key), row.get("coordinator_" + key)
        if (not all(finite_number(v) and v >= 0 for v in (c, p)) or row.get(key) != c + p
                or (key == "cpu_ms" and c <= 0)):
            return f"Inconsistent worker group {key}"
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("work", "reference", "library", "bindings", "r", "bench", "skv", "output", "logs"):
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
    n = 4 if measured else 1
    args.engines = ENGINES if measured else POOLED
    pairs = REG["secondary"]["repetitions"] if measured else 0
    limits = Path("/sys/fs/cgroup")
    indexes = sorted({f"{n}/{CASES[k]['raster']}.skv" for k in BATCHES}) if measured else []
    meta = dict(commit=args.sha, library_sha256=sha(args.library), category="batch-readers",
                holdout=sha(ROOT / "holdout.json"), scripts={p: sha(ROOT / p) for p in SCRIPTS},
                registration=sha(ROOT / "registration.json"), cpu_ids=sorted(os.sched_getaffinity(0)),
                reference={k: sha(args.reference / (k + ".json")) for k in BATCHES},
                indexes={key: sha(args.skv / key) for key in indexes},
                started=datetime.now(timezone.utc).isoformat(),
                limits={k: (limits / k).read_text().strip() for k in ("cpu.max", "memory.max")
                        if (limits / k).exists()},
                cpu_model=next(x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                               if x.startswith("model name")),
                platform=platform.platform(), python=platform.python_version(), stage=args.stage,
                boundary="warm-files", cases=BATCHES, engines=args.engines, cpus=[n],
                pairs=pairs, cache_mib=args.cache_mib, memory_mib=None, reuse_index=None)
    if measured:
        verify(meta)
    args.output.mkdir(parents=True, exist_ok=True)
    args.logs.mkdir(parents=True, exist_ok=True)
    with (args.output / "host.json").open("x") as f:
        print(json.dumps(meta, indent=2), file=f)
    with (args.output / "trials.jsonl").open("x") as stream:
        for name in BATCHES:
            select_cpus(meta["cpu_ids"], n)
            trial(args, name, n, meta["boundary"], args.engines, pairs, stream, args.stage)


if __name__ == "__main__":
    main()

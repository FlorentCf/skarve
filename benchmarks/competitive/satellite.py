"""Compare native full-resolution workarounds for a source block limit."""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import platform
import re

from agreement import CASES, REG, ROOT
from cogzilla_blocks import CASES as IMAGES
from run import runtime, select_cpus, sha, trial

ENGINES = ["skarve", "skarve-skv", "exact-feature", "exact-raster", "gdal-feature", "gdal-raster",
           "exactextractr", "terrio", "cogzilla", "cogzilla-blocks"]
SCRIPTS = ("satellite.py", "cogzilla_blocks.py", "cogzilla_parts.py", "run.py", "worker.py",
           "worker.R", "oracle.py", "access.py", "agreement.py")
CALLS = {"landsat": (3, 3), "fragments": (2, 8), "stack": (1, 2)}


def launch(args, cfg):
    command, env = runtime(args, cfg)
    if cfg["engine"] == "cogzilla-blocks":
        command[1] = str(ROOT / "cogzilla_blocks.py")
    return command, env


def verify(meta):
    if (meta["category"] != "satellite" or meta["stage"] != "secondary"
            or meta["boundary"] != "warm-files" or meta["cache_mib"] != 128
            or meta["cpus"] != [1, 4] or meta["cases"] != list(IMAGES)
            or meta["engines"] != ENGINES or meta["pairs"] != REG["secondary"]["repetitions"]
            or meta["reuse_index"] is not None or meta["memory_mib"] is not None
            or set(meta["scripts"]) != set(SCRIPTS)):
        raise ValueError("Unexpected satellite schedule")
    expected = {f"{cpu}/{CASES[case]['raster']}.skv" for case in IMAGES for cpu in meta["cpus"]}
    if set(meta["indexes"]) != expected:
        raise ValueError("Missing or repeated satellite index")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("work", "reference", "library", "bindings", "r", "bench", "skv", "output", "logs"):
        parser.add_argument("--" + name, type=lambda s: Path(s).resolve(), required=True)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--stage", choices=("diagnostic", "secondary"), required=True)
    args = parser.parse_args()
    args.launcher, args.memory_mib, args.cache_mib = launch, None, 128
    args.reuse_index, args.rtt_ms, args.engines = None, None, ENGINES
    if not re.fullmatch("[0-9a-f]{40}", args.sha):
        parser.error("Expected a complete engine revision")
    if (args.work / "holdout.json").read_bytes() != (ROOT / "holdout.json").read_bytes():
        parser.error("Different satellite inputs")
    measured = args.stage == "secondary"
    budgets = [1, 4] if measured else [1]
    engines = ENGINES if measured else ["cogzilla", "cogzilla-blocks"]
    pairs = REG["secondary"]["repetitions"] if measured else 0
    limits = Path("/sys/fs/cgroup")
    indexes = [f"{n}/{CASES[k]['raster']}.skv" for k in IMAGES for n in budgets] if measured else []
    meta = dict(commit=args.sha, library_sha256=sha(args.library), category="satellite",
                holdout=sha(ROOT / "holdout.json"), scripts={p: sha(ROOT / p) for p in SCRIPTS},
                registration=sha(ROOT / "registration.json"), cpu_ids=sorted(os.sched_getaffinity(0)),
                reference={k: sha(args.reference / (k + ".json")) for k in IMAGES},
                indexes={key: sha(args.skv / key) for key in indexes},
                started=datetime.now(timezone.utc).isoformat(),
                limits={k: (limits / k).read_text().strip() for k in ("cpu.max", "memory.max")
                        if (limits / k).exists()},
                cpu_model=next(x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                               if x.startswith("model name")),
                platform=platform.platform(), python=platform.python_version(), stage=args.stage,
                boundary="warm-files", cases=list(IMAGES), engines=engines, cpus=budgets,
                pairs=pairs, cache_mib=args.cache_mib, memory_mib=None, reuse_index=None)
    if measured:
        verify(meta)
    args.output.mkdir(parents=True, exist_ok=True)
    args.logs.mkdir(parents=True, exist_ok=True)
    with (args.output / "host.json").open("x") as f:
        print(json.dumps(meta, indent=2), file=f)
    with (args.output / "trials.jsonl").open("x") as stream:
        for name in IMAGES:
            for n in budgets:
                select_cpus(meta["cpu_ids"], n)
                trial(args, name, n, meta["boundary"], engines, pairs, stream, args.stage)


if __name__ == "__main__":
    main()

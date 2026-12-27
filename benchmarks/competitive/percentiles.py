"""Paired supplemental comparison of four weighted lower percentiles per feature."""
from __future__ import annotations

import argparse
import datetime
import json
import os
from pathlib import Path
import platform
import re

from agreement import Check, REG, ROOT
from rank_oracle import COLUMNS, DESIGN, PERCENT

ARRAYS = [f"{lib}-{order}-{method}"
          for lib in ("exact","gdal") for order in ("feature","raster") for method in ("pixels","shares")]
ROSTER = ["skarve", "skarve-skv", "cogzilla", *ARRAYS, "exactextractr-cdf", "terra-latest-grid-cdf", "geos-cdf"]
RECEIPT = ROOT / "data/definitions/percentiles.json"
SCRIPTS = ("percentiles.py", "rank_api.py", "rank_api.R", "geos_percentiles.cpp",
           "rank_oracle.py", "run.py", "worker.py", "worker.R", "agreement.py", "access.py",
           "oracle.py", "data/definitions/percentiles.json")


def verify(meta):
    info = json.loads(RECEIPT.read_bytes())
    if (meta["category"] != "percentiles" or meta["engines"] != ROSTER or meta["cases"] != list(DESIGN)
            or meta["boundary"] != "warm-files" or meta["stage"] != "secondary" or meta["cpus"] != [1,4]
            or meta["cache_mib"] != 128 or meta.get("reuse_index") or info["design"] != DESIGN
            or info["percentiles"] != list(PERCENT) or info["block"] != 32
            or meta["reference"] != {k:v["sha256"] for k,v in info["cases"].items()}
            or set(meta["reference"]) != set(DESIGN) or set(meta["scripts"]) != set(SCRIPTS)
            or any(t["near_threshold"] or t["smallest_relative_margin"] <= 1e-10
                   for t in info["cases"].values())):
        raise ValueError("Invalid rank inputs, thresholds or study plan")


def configure(args, recipe, name, cpus):
    from run import config
    engine = "geos-grid" if recipe == "geos-cdf" else recipe.removesuffix("-cdf")
    cfg = config(args, engine, DESIGN[name]["source"], cpus, "warm-files")
    cfg["fields"] = COLUMNS
    if not recipe.startswith("skarve"):
        cfg["rank_recipe"] = recipe
    return cfg


def main(args):
    from run import check_case, rounds, select_cpus, sha
    diagnostic = args.stage == "diagnostic"
    if not re.fullmatch(r"[a-f0-9]{40}",args.sha) or sha(args.work/"holdout.json") != sha(ROOT/"holdout.json"):
        raise ValueError("Unexpected engine identity or inputs")
    args.cache_mib, args.memory_mib, args.reuse_index = 128,None,None
    args.logs.mkdir(exist_ok=True,parents=True)
    args.output.mkdir(exist_ok=True,parents=True)
    indexes = {}
    for case in args.cases:
        for cpu in args.cpus:
            key = f"{cpu}/{DESIGN[case]['raster']}.skv"
            if key not in indexes:
                indexes[key] = sha(args.skv/key)
    pairs = 0 if diagnostic else REG["secondary"]["repetitions"]
    meta = dict(category="percentiles", commit=args.sha, library_sha256=sha(args.library),
                holdout=sha(ROOT/"holdout.json"), registration=sha(ROOT/"registration.json"),
                scripts={p:sha(ROOT/p) for p in SCRIPTS}, indexes=indexes, cpu_ids=sorted(os.sched_getaffinity(0)),
                reference={name:sha(args.ranks/"ref"/(name+".json")) for name in args.cases},
                rank_grid_sha256=sha(args.geos_grid), terra_current_sha256=sha(args.r_extra/"terra/libs/terra.so"),
                started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                platform=platform.platform(), python=platform.python_version(),
                cpu_model=next((x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                                if x.startswith("model name")), None),
                stage=args.stage, boundary="warm-files", cases=args.cases, engines=args.engines,
                cpus=args.cpus, pairs=pairs, cache_mib=args.cache_mib)
    if not diagnostic:
        verify(meta)
    with (args.output/"host.json").open("x") as stream:
        json.dump(meta, stream, indent=2)
        print(file=stream)
    with (args.output/"trials.jsonl").open("x") as stream:
        for name in args.cases:
            original = check_case(args,DESIGN[name]["source"])
            gate = Check(args.ranks/"ref"/(name+".json"), COLUMNS)
            if gate.keys != original.keys:
                raise ValueError("Rank reference and original IDs differ")
            for n in args.cpus:
                select_cpus(meta["cpu_ids"], n)
                configs = {k:configure(args,k,name,n) for k in args.engines}
                rounds(args,name,n,"warm-files",configs,pairs,stream,args.stage,gate=gate)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("work","reference","output","skv","ranks","logs","bench","r","r-extra","tbb",
                "geos-grid","bindings","library"):
        p.add_argument("--"+key,type=Path,required=True)
    p.add_argument("--sha",required=True)
    p.add_argument("--cases",nargs="+",choices=list(DESIGN),default=list(DESIGN))
    p.add_argument("--engines",nargs="+",choices=ROSTER,default=ROSTER)
    p.add_argument("--stage",choices=["secondary","diagnostic"],default="secondary")
    p.add_argument("--cpus",nargs="+",type=int,default=[1,4])
    main(p.parse_args())

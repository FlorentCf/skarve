"""Separate full-array comparison without compressed data handles or coverage plans."""
from __future__ import annotations

import argparse
import datetime
import json
import os
from pathlib import Path
import platform
import re

from agreement import REG, ROOT
from evidence import must, read_json
from run import config, rounds, runtime, select_cpus, sha

FIVE = ["coast","landsat"]
SINGLE = ["three","thirty","drive","retail","hex","admin","boxes"]
SKARVE = ["skarve-array","skarve-array-frame","skarve-array-xr"]
BASE = [*SKARVE,"terrio","exact-feature","exact-raster","exact-feature-array","exact-raster-array",
        "gdal-feature","gdal-raster","gdal-feature-rows","gdal-raster-rows",
        "xvec-feature","xvec-raster","exactextractr","terra-latest-grid"]
R_LEGACY = ("stars-exact","raster-exact")
R_LANG = ("exactextractr","terra-latest-grid",*R_LEGACY)
ROSTERS = {
    # This series predates the separate matched Rust version comparison.
    "decoded":(SINGLE,[*BASE,"controlledburn-rs","burnscars","exactcover","rasterix-feature","rasterix-raster"]),
    "decoded-five":(FIVE,BASE),
    "decoded-r":(SINGLE[:3],["skarve-array","terrio","exact-feature","exact-raster",
                            "gdal-feature","gdal-raster","exactextractr","terra-latest-grid",*R_LEGACY]),
}
SCRIPTS = ("decoded.py","decoded_api.py","decoded.R","worker.py","run.py","access.py","agreement.py",
           "oracle.py","sparse_trials.py","env/wheels/arrays.lock","coverage_trials/src/lib.rs",
           "coverage_trials/Cargo.toml","coverage_trials/Cargo.lock")


def launch(args,cfg):
    engine = cfg["engine"]
    # Reuse the pinned runtimes and thread caps, but load native arrays before the clock.
    alias = "exactextractr" if engine in R_LEGACY else engine
    command, env = runtime(args,dict(cfg,engine=alias))
    command[-1] = json.dumps(cfg,separators=(",",":"))
    if engine in R_LANG:
        command[-2] = str(ROOT/"decoded.R")
    else:
        command[1] = str(ROOT/"decoded_api.py")
    if engine.startswith(("xvec-","rasterix-")):
        env["PYTHONPATH"]=str(args.arrays)
    return command,env


def verify(meta):
    roster = meta["roster"]
    cases,engines = ROSTERS[roster]
    budgets = [4] if roster=="decoded-r" else [1,4]
    must(meta["category"]=="decoded" and meta["boundary"]=="decoded"
         and meta["stage"]=="secondary" and meta["cpus"]==budgets and meta["cases"]==cases
         and meta["engines"]==engines and meta["cache_mib"]==128
         and meta["pairs"]==REG["secondary"]["repetitions"],"Unexpected array schedule")
    must(set(meta["scripts"])==set(SCRIPTS) and meta["scripts"]["env/wheels/arrays.lock"]==sha(ROOT/"env/wheels/arrays.lock"),
         "Missing or unexpected decoded driver")
    groups=read_json(ROOT/"data/definitions/planar.json")
    must(meta["reference"]=={k:groups[k]["sha256"] for k in cases},"Wrong decoded answer keys")


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ("work","reference","library","bindings","r","r-extra","tbb","bench","arrays",
                 "coverage-trials","output","logs"):
        parser.add_argument("--"+name,type=lambda s:Path(s).resolve(),required=True)
    parser.add_argument("--sha",required=True)
    parser.add_argument("--roster",required=True,choices=ROSTERS)
    parser.add_argument("--cpus",nargs="+",type=int,required=True)
    parser.add_argument("--stage",choices=("diagnostic","secondary"),required=True)
    parser.add_argument("--cases",nargs="+",help="Subset only for untimed diagnostics")
    parser.add_argument("--engines",nargs="+",help="Subset only for untimed diagnostics")
    args=parser.parse_args()
    args.launcher, args.memory_mib, args.cache_mib = launch, None, 128
    args.skv, args.reuse_index, args.rtt_ms = args.work,None,None
    must(re.fullmatch("[0-9a-f]{40}",args.sha),"Unexpected commit")
    must((args.work/"holdout.json").read_bytes()==(ROOT/"holdout.json").read_bytes(),"Changed holdout")
    cases, engines = ROSTERS[args.roster]
    if args.cases or args.engines:
        must(args.stage=="diagnostic" and set(args.cases or [])<=set(cases)
             and set(args.engines or [])<=set(engines),"Unexpected partial design")
    cases = args.cases or cases
    engines = args.engines or engines
    args.engines=engines
    args.logs.mkdir(exist_ok=True,parents=True)
    args.output.mkdir(exist_ok=True,parents=True)
    limits=Path("/sys/fs/cgroup")
    pairs=0 if args.stage=="diagnostic" else REG["secondary"]["repetitions"]
    meta = dict(commit=args.sha,library_sha256=sha(args.library),roster=args.roster,category="decoded",
                coverage_sha256=sha(args.coverage_trials/"coverage_trials.so"),
                terra_current_sha256=sha(args.r_extra/"terra/libs/terra.so"),
                holdout=sha(ROOT/"holdout.json"),scripts={p:sha(ROOT/p) for p in SCRIPTS},
                registration=sha(ROOT/"registration.json"),reference={k:sha(args.reference/(k+".json")) for k in cases},
                cpu_ids=sorted(os.sched_getaffinity(0)),platform=platform.platform(),python=platform.python_version(),
                started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                limits={k:(limits/k).read_text().strip() for k in ("cpu.max","memory.max") if (limits/k).exists()},
                cpu_model=next(x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                               if x.startswith("model name")),
                stage=args.stage,boundary="decoded",cases=cases,engines=engines,cpus=args.cpus,
                pairs=pairs,cache_mib=args.cache_mib)
    if pairs:
        verify(meta)
    with (args.output/"host.json").open("x") as f:
        print(json.dumps(meta,indent=2),file=f)
    with (args.output/"trials.jsonl").open("x") as stream:
        for name in cases:
            for n in args.cpus:
                select_cpus(meta["cpu_ids"],n)
                configs={e:config(args,e,name,n,"decoded") for e in engines}
                for cfg in configs.values():
                    cfg["assigned_cpus"] = sorted(os.sched_getaffinity(0))
                rounds(args,name,n,"decoded",configs,pairs,stream,args.stage)


if __name__=="__main__":
    main()

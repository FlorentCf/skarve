"""Four changing sources, without assuming previous investment in a raster or zone index."""
from __future__ import annotations

import argparse
import datetime
import json
import os
from pathlib import Path
import platform
import re
from statistics import median

from agreement import CASES, REG, ROOT, Check, finite_number
from grid_reference import FIELDS, FILES, SHAPES

OPERATORS = ("terrio-reducer","geohalo","extractrs")
ENGINES = ["skarve","terrio","exact-feature","exact-raster","gdal-feature","gdal-raster",
           "exactextractr",*OPERATORS]
DESIGN = {
    k:dict(count=CASES[s]["count"],width=4,raster="building-grid",profile="sum",bands=4,mode="batch",
           label="Four building layers, "+("416 reporting areas" if s=="admin" else "4,096 rectangles"))
    for k,s in SHAPES.items()
}
SCRIPTS = ("changing.py","grid_api.py","grid_reference.py","operators.py","sparse_trials.py",
           "run.py","worker.py","worker.R","oracle.py","access.py","agreement.py",
           "data/definitions/grid.json","data/definitions/building_sources.json")


def verify(meta):
    info = json.loads((ROOT/"data/definitions/grid.json").read_bytes())
    if (meta["category"]!="grid" or meta["cases"]!=list(DESIGN) or meta["engines"]!=ENGINES
            or meta["cpus"]!=[1,4] or meta["stage"]!="secondary" or meta["boundary"] not in ("bundle","arrivals")
            or meta["cache_mib"]!=128 or info["files"]!=list(FIELDS) or meta["files"]!=FILES
            or meta["reference"]!={k:v["sha256"] for k,v in info["answers"].items()}
            or any(not re.fullmatch(r"[a-f0-9]{64}",meta["operators"].get(k,""))
                   for k in ("geohalo","extractrs"))
            or set(meta["scripts"])!=set(SCRIPTS)):
        raise ValueError("Unexpected grid plan, source, answer or operator")


def prefix_times(record):
    through = record.get("query_ms")
    if (not isinstance(through,list) or len(through)!=3
            or any(not finite_number(t) or t<=0 for t in through)
            or not through[0]<through[1]<through[2]<record["ms"]):
        raise ValueError("Missing or invalid cumulative arrival clocks")
    return [*through,record["ms"]]


def prefix_results(folder):
    """Report each of the four observed horizons. No interpolated or future crossings."""
    from evidence import analyze, rows
    from session_review import compare
    report = analyze(folder)
    if {r["boundary"] for r in report["cells"]}!={"arrivals"}:
        raise ValueError("Expected arrival observations")
    samples = {(c["case"],c["cpus"],c["engine"]):{} for c in report["cells"] if c["eligible"]}
    for r in rows(folder/"trials.jsonl"):
        key = (r["workload"],r["cpus"],r["engine"])
        if r["rep"] and key in samples:
            samples[key][r["rep"]] = prefix_times(r)
    for name in DESIGN:
        for cpu in (1,4):
            ledger = {engine:[d[i] for i in sorted(d)] for (case,n,engine),d in samples.items()
                      if (case,n)==(name,cpu)}
            best = min((k for k in ledger if k not in OPERATORS and k!="skarve"),
                       key=lambda k:median(a[-1] for a in ledger[k]),default=None)
            for target in (*OPERATORS,"skarve"):
                if target not in ledger:
                    continue
                for other in ledger:
                    if target==other:
                        continue
                    for result in compare(ledger[target],ledger[other]):
                        yield dict(series=folder.name,case=name,cpus=cpu,target=target,rival=other,
                                   best_direct=best,layer=FIELDS[result["calls"]-1],**result)


def main(args):
    from operators import fingerprint
    from run import check_case, config, rounds, select_cpus, sha
    if (not re.fullmatch(r"[a-f0-9]{40}",args.sha) or
            sha(args.work/"holdout.json")!=sha(ROOT/"holdout.json")):
        raise ValueError("Unexpected engine identity or input")
    args.cache_mib, args.memory_mib, args.reuse_index = 128,None,None
    args.logs.mkdir(exist_ok=True,parents=True)
    args.output.mkdir(exist_ok=True,parents=True)
    paths = [str(args.grid/(k+".tif")) for k in FIELDS]
    for k,path in zip(FIELDS,paths):
        if sha(path)!=FILES[k]["sha256"]:
            raise ValueError("Changed source")
    pairs = 0 if args.stage=="diagnostic" else REG["secondary"]["repetitions"]
    meta = dict(commit=args.sha,library_sha256=sha(args.library),category="grid",files=FILES,
                operators=fingerprint(args.operators),holdout=sha(ROOT/"holdout.json"),
                registration=sha(ROOT/"registration.json"),scripts={p:sha(ROOT/p) for p in SCRIPTS},
                reference={k:sha(args.grid/(k+".json")) for k in DESIGN},
                python=platform.python_version(),platform=platform.platform(),
                cpu_ids=sorted(os.sched_getaffinity(0)),engine_order="paired",
                cpu_model=next((x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                                if x.startswith("model name")),None),
                started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                stage=args.stage, boundary=args.boundary, cases=list(DESIGN), engines=args.engines,
                cpus=args.cpus,pairs=pairs,cache_mib=args.cache_mib)
    if pairs:
        verify(meta)
    with (args.output/"host.json").open("x") as f:
        json.dump(meta,f,indent=2)
        print(file=f)
    with (args.output/"trials.jsonl").open("x") as stream:
        for name,source in SHAPES.items():
            original = check_case(args,source)
            gate = Check(args.grid/(name+".json"),["sum"]*len(paths))
            if gate.keys!=original.keys:
                raise ValueError("Zone IDs differ")
            for n in args.cpus:
                select_cpus(meta["cpu_ids"], n)
                configs = {k:dict(config(args,k,source,n,args.boundary),raster=paths[0],grid_files=paths)
                           for k in args.engines}
                rounds(args,name,n,args.boundary,configs,pairs,stream,args.stage,gate=gate)


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("work","reference","output","grid","skv","logs","bench","r","bindings","library","operators"):
        p.add_argument("--"+key,type=Path,required=True)
    p.add_argument("--sha",required=True)
    p.add_argument("--boundary",required=True,choices=["bundle","arrivals"])
    p.add_argument("--stage",choices=["secondary","diagnostic"],default="secondary")
    p.add_argument("--engines",nargs="+",choices=ENGINES,default=ENGINES)
    p.add_argument("--cpus",nargs="+",type=int,default=[1,4])
    main(p.parse_args())

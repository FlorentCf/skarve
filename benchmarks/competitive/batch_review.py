"""Reconstruct fixed-footprint curves without changing the registered scaling study."""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
from itertools import product
import json
from pathlib import Path
import re
from statistics import median

from agreement import MANIFEST, ROOT, finite_number
from batch_probe import (BUDGETS, COUNTS, LAYOUTS, PATTERNS, REFERENCE, REPS, assignment,
                         programs, schedule)
from evidence import must, read_json
from inference import bounds, paired
from public_ledger import validate
from reproduce import CANDIDATE

BASE=ROOT/"data/rc/public/footprint"
NUMERIC=("ms","cpu_ms","logical_read","physical_read","rss_mib","error")
PLAN=read_json(ROOT/"data/definitions/footprint.json")


def inputs(records):
    for item,plan,(p,n) in zip(records,PLAN,product(PATTERNS,COUNTS),strict=True):
        must(plan["pattern"]==p and plan["count"]==n and plan["assignment"]==assignment(p,n) and
             {k:v for k,v in item.items() if k!="zones"}==plan and re.fullmatch("[a-f0-9]{64}",item["zones"]),
             "Wrong reference or geometry index")
        name=f"stores_{n}"
        if p=="prefix" and name in REFERENCE["sizes"]:
            must(plan["reference"]==REFERENCE["sizes"][name]["answers"],"Wrong original prefix")


def curve(rows,cpus):
    groups=defaultdict(list)
    for r,key in zip(rows,schedule(),strict=True):
        must(tuple(r[k] for k in ("rep","block","pattern","count","order","raster","cpus"))==key,
             "Unexpected order or missing trial")
        _,_,p,n,_,file,c=key
        if r["status"]=="ok":
            must(r["open_inputs_after"]==0 and r["observed"] and set(r["observed"])<=set(cpus[:c]) and
                 all(finite_number(r[k]) and r[k]>=0 for k in NUMERIC) and r["ms"]>0 and
                 r["error"]<=1e-5 and r["slots"]==n and re.fullmatch("[a-f0-9]{64}",r["digest"]),
                 "Unverified budget, answer or clock")
        groups[p,n,file,c].append(r)
    samples={}
    cells=[]
    pairs=[]
    for p,n,file,c in product(PATTERNS,COUNTS,LAYOUTS,BUDGETS):
        group=groups[p,n,file,c]
        status=Counter(r["status"] for r in group)
        info=dict(pattern=p,count=n,raster=file,cpus=c,counts=dict(status),eligible=status=={"ok":REPS+1})
        values={}
        if info["eligible"]:
            measured=group[1:]
            values={r["rep"]:r["ms"] for r in measured}
            for k in NUMERIC:
                info[k]=median(r[k] for r in measured)
            info.update(wall_pointwise=bounds(list(values.values())),
                        cpu_per_wall=median(r["cpu_ms"]/r["ms"] for r in measured),
                        digests=len({r["digest"] for r in group}),max_error=max(r["error"] for r in group))
        samples[p,n,file,c]=values
        cells.append(info)
        def contrast(label,start,first,budget):
            prices=samples[p,start,first,budget]
            result=paired(prices,values,"secondary",REPS)
            pairs.append(dict(pattern=p,count=n,raster=file,cpus=c,comparison=label,
                              denominator_count=start,denominator_raster=first,denominator_cpus=budget,
                              **result))
        if c==4:
            contrast("four_over_one",n,file,1)
        if file==LAYOUTS[1]:
            contrast("cog_over_strip",n,LAYOUTS[0],c)
        if n!=COUNTS[0]:
            contrast("current_over_previous",COUNTS[COUNTS.index(n)-1],file,c)
    return cells,pairs


def analyze(folder=BASE,candidate=CANDIDATE):
    meta=validate(folder,candidate)
    report=read_json(folder/"probes.json")
    must(meta["study"]=="footprint" and meta["series"]==[] and report["cpus"]==meta["cpu_ids"] and
         candidate==report["candidate"] and meta["binaries"]["libraster_engine.so"]==report["library"] and
         report["reference"]==REFERENCE["answers"] and report["programs"]==programs() and
         report["files"]=={k:MANIFEST["rasters"][k]["sha256"] for k in LAYOUTS},
         "Different candidate, machine, program, raster or reference")
    inputs(report["inputs"])
    cells,pairs=curve(report["trials"],meta["cpu_ids"])
    return dict(candidate=candidate,run=meta["run"],host=meta["cpu_model"],reps=REPS,
                cells=cells,pairs=pairs)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--folder",type=Path,default=BASE)
    p.add_argument("--sha",default=CANDIDATE)
    p.add_argument("--out",type=Path)
    args=p.parse_args()
    result=analyze(args.folder,args.sha)
    if args.out:
        with args.out.open("x") as stream:
            print(json.dumps(result,sort_keys=True,allow_nan=False,indent=2),file=stream)
    print(result["run"],sum(r["eligible"] for r in result["cells"]),"complete cells",
          len(result["pairs"]),"contrasts")

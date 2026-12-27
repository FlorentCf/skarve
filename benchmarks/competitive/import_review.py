"""Rebuild interpreter controls from fresh processes without reassigning startup costs."""
from __future__ import annotations

import argparse
from collections import Counter
from itertools import product
import json
from pathlib import Path
import re
from statistics import median

from agreement import CASES, MANIFEST, ROOT, finite_number
from evidence import must, read_json
from import_probe import BUDGET, INPUTS, REPS, STATES, schedule, scripts
from import_worker import MODULES
from inference import bounds, paired
from public_ledger import validate
from reopens_review import network
from reproduce import CANDIDATE

BASE=ROOT/"data/rc/public/imports"
CLOCKS=("process_ms","ms")
NUMERIC=("ms","cpu_ms","rss_mib","logical_read","physical_read",
         "preparation_ns","process_ns","envelope_ns")
LOADS=("starting","prepared","finished")


def inspect(r,cpus):
    must(r["status"] in ("failed","timeout","invalid","ok","no-request"),"Unknown import status")
    if r["status"]!="ok":
        return False
    state=r["state"]
    check=r["check"]
    must(r["exit"]==0 and r["ok"] and r["open_after"]==0 and
         r["cpus"]==cpus[:BUDGET] and r["site"]==(state!="minimal") and
         all(finite_number(r[k]) and r[k]>=0 for k in NUMERIC) and
         0<r["ms"]<=r["envelope_ns"]/1e6+1e-6 and r["rss_mib"]>0 and
         r["process_ns"]>=r["envelope_ns"]+r["preparation_ns"] and check["valid"] and
         check["slots"]==CASES[r["case"]]["count"] and check["mismatches"]==check["null_mismatches"]==0 and
         re.fullmatch("[a-f0-9]{64}",check["answer_sha256"]) and
         finite_number(check["max_scaled"]) and 0<=check["max_scaled"]<=1e-5,
         "Contradictory status, environment, clock or answer")
    must(all(r[k].keys()<=set(MODULES) and all(isinstance(v,str) and v for v in r[k].values())
             for k in LOADS) and r["starting"].items()<=r["prepared"].items()<=r["finished"].items() and
         (state not in MODULES or state in r["prepared"]) and (state!="minimal" or not r["finished"]),
         "Unverified module control")
    if r["case"]=="http":
        network(r["network"],0,True)
        must(r["method"] in ("HEAD","GET") and 0<=r["to_first_ns"]<=r["envelope_ns"] and
             r["to_first_ns"]+r["remaining_ns"]==r["envelope_ns"],"Unverified server clock")
    else:
        must("network" not in r and "to_first_ns" not in r,"Unexpected network")
    return True


def summarize(rows,cpus):
    groups={(name,state):[] for name,state in product(INPUTS,STATES)}
    expected=((k,*seq) for k in INPUTS for seq in schedule(k))
    for r,key in zip(rows,expected,strict=True):
        must(tuple(r[k] for k in ("case","rep","order","state"))==key,"Reordered worker")
        inspect(r,cpus)
        groups[key[0],key[-1]].append(r)
    metrics={}
    for (name,state),group in groups.items():
        statuses=Counter(r["status"] for r in group)
        result=dict(case=name,state=state,counts=dict(statuses),eligible=statuses=={"ok":REPS+1})
        values={}
        if result["eligible"]:
            result["max_error"]=max(r["check"]["max_scaled"] for r in group)
            result["digests"]=len({r["check"]["answer_sha256"] for r in group})
            result["same_as_plain"]=sum(r["check"]["answer_sha256"]==
                a.get("check",{}).get("answer_sha256") for r,a in
                zip(group[1:],groups[name,"plain"][1:],strict=True))
            for k in LOADS:
                result[k]=[json.loads(s) for s in sorted({json.dumps(r[k],sort_keys=True) for r in group})]
            if name=="http":
                result["requests"]=sorted({r["network"]["total_requests"] for r in group})
                result["bodies"]=sorted({r["network"]["body_bytes"] for r in group})
            for k in (*NUMERIC,*(("to_first_ns","remaining_ns") if name=="http" else ())):
                field=k.removesuffix("_ns")+"_ms" if k.endswith("_ns") else k
                sample={r["rep"]:r[k]/1e6 if k.endswith("_ns") else r[k] for r in group[1:]}
                values[field]=sample
                result[field]=median(sample.values())
                result[field+"_pointwise"]=bounds(list(sample.values()))
        metrics[name,state]=(result,values)
    comparisons=[]
    for name,state,clock in product(INPUTS,STATES[1:],CLOCKS):
        a,b=(metrics[name,s][1].get(clock,{}) for s in ("plain",state))
        comparisons.append(dict(case=name,state=state,clock=clock,**paired(a,b,"secondary",REPS)))
    return [v[0] for v in metrics.values()],comparisons


def analyze(folder=BASE,candidate=CANDIDATE):
    meta=validate(folder,candidate)
    report=read_json(folder/"probes.json")
    original=read_json(ROOT/"data/rc/measured/closed-63efb72/host.json")["reference"]
    refs={k:original["thirty" if k=="http" else k] for k in INPUTS}
    must(meta["study"]=="imports" and meta["series"]==[] and report["cpus"]==meta["cpu_ids"] and
         candidate==report["candidate"] and meta["binaries"]["libraster_engine.so"]==report["library"] and
         report["reference"]==refs and report["programs"]==scripts() and
         report["files"]=={k:MANIFEST["rasters"][CASES[k]["raster"]]["sha256"] for k in INPUTS},
         "Different candidate, machine, program, raster or reference")
    cells,pairs=summarize(report["trials"],meta["cpu_ids"])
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

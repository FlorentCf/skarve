"""Verify three-open sessions and first-process controls independent of fresh-client clocks."""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
from itertools import product
import json
from pathlib import Path
import re
from statistics import median

from agreement import MANIFEST, ROOT
from effects_review import references
from evidence import must, read_json, verified_builds
from inference import bounds, paired, finite_number
from public_ledger import validate
from reopens import BLOCKS, BUDGET, METHODS, REOPEN, REPS, STATES, order, scripts
from reproduce import CANDIDATE

BASE=ROOT/"data/rc/public/reopens"
TIMERS=("process_ms","queries_ms",*(f"open_{i}_ms" for i in range(1,REOPEN+1)))
RATE=("total_requests","body_bytes","get_requests","head_requests")


def network(row,delay,require):
    must(all(type(row[k]) is int and row[k]>=0 for k in RATE) and row["emulated_rtt_ms"]==delay
         and (row["total_requests"]==row["get_requests"]+row["head_requests"]
              ==sum(row["status_counts"].values()))
         and all(type(v) is int and v>=0 for v in row["status_counts"].values())
         and ((row["get_requests"]>0 and row["body_bytes"]>0) if require else True)
         and (not row["body_bytes"] or row["get_requests"]),"Inconsistent server counters")


def answer(check):
    if not check.get("valid"):
        return False
    must(check["slots"]==1 and check["mismatches"]==check["null_mismatches"]==0 and
         re.fullmatch("[a-f0-9]{64}",check["answer_sha256"]) and
         finite_number(check["max_scaled"]) and 0<=check["max_scaled"]<=1e-5,
         "Unchecked HTTP answer")
    return True


def schedule():
    for delay,boundary in BLOCKS:
        for i in range(REPS+1):
            for j,engine in enumerate(order(boundary,i)):
                yield delay,boundary,i,j,engine


def session(row):
    """Retain missing positions and count failures. Never re-pair surviving calls."""
    calls=row["calls"]
    must([c["position"] for c in calls]==list(range(1,REOPEN+1)),"Unexpected call count or order")
    passed=row["failed"] is None and row["exit"]==0
    for call in calls:
        status=call["status"]
        good=status=="ok"
        must(status in ("ok","unsupported","invalid","failed","unavailable"),"Unexpected call status")
        if status!="unavailable":
            network(call["network"],row["delay"],good and call["position"]==1)
        if good:
            must(call["open_inputs_after"]==0 and answer(call["check"]) and
                 all(finite_number(call[k]) and call[k]>=0
                     for k in ("ms","cpu_ms","rss_mib","logical_read","physical_read")) and
                 call["ms"]>0 and call["rss_mib"]>0,"Invalid query or retained input")
        passed &= good
    if not passed:
        return None
    ms=sum(c["ms"] for c in calls)
    must(finite_number(row["process_ms"]) and row["process_ms"]>=ms,"Inconsistent process clock")
    result=dict(process_ms=row["process_ms"],queries_ms=ms,rss_mib=max(r["rss_mib"] for r in calls),
                worst=max(r["check"]["max_scaled"] for r in calls))
    for k in ("cpu_ms","logical_read","physical_read"):
        result[k]=sum(c[k] for c in calls)
    for k in RATE:
        result[k]=sum(c["network"][k] for c in calls)
    for c in calls:
        key=f"open_{c['position']}_"
        result[key+"ms"]=c["ms"]
        for k in RATE:
            result[key+k]=c["network"][k]
    return result


def compare(rows):
    groups=defaultdict(dict)
    for key,row in zip(schedule(),rows,strict=True):
        must(tuple(row[k] for k in ("delay","boundary","rep","order","engine"))==key,
             "Unexpected process pairing")
        delay,b,rep,_,engine=key
        groups[delay,b,engine][rep]=(row,session(row))
    summaries=[]
    pairs=[]
    for delay,b in BLOCKS:
        samples={}
        for eng in METHODS:
            group=groups[delay,b,eng]
            values=[a for r,a in group.values() if a is not None]
            calls=[c for r,a in group.values() for c in r["calls"]]
            summary=dict(delay=delay,boundary=b,engine=eng,passed=len(values),
                         counts=dict(Counter(c["status"] for c in calls)),
                         eligible=len(values)==REPS+1)
            summaries.append(summary)
            samples[eng]={}
            if not summary["eligible"]:
                continue
            measured={i:a for i,(r,a) in group.items() if i}
            samples[eng]=measured
            for k in values[0]:
                observations=[v[k] for v in measured.values()]
                summary[k]=median(observations)
                if k in TIMERS:
                    summary[k+"_pointwise"]=bounds(observations)
            for i in range(1,REOPEN+1):
                k=f"open_{i}_"
                summary[k+"zero_requests"]=sum(v[k+"total_requests"]==0 for v in measured.values())
                summary[k+"zero_bytes"]=sum(v[k+"body_bytes"]==0 for v in measured.values())
            summary["max_error"]=max(v["worst"] for v in values)
            summary["digests"]=len({c["check"]["answer_sha256"] for c in calls})
        for target,other,clock in product(("skarve","skarve-skv"),METHODS,TIMERS):
            if target==other or other=="skarve":
                continue
            a,z=({i:v[clock] for i,v in samples[eng].items()} for eng in (target,other))
            pairs.append(dict(delay=delay,boundary=b,target=target,other=other,clock=clock,
                              **paired(a,z,"secondary",REPS)))
    return summaries,pairs


def controls(rows):
    plan=((i,j,state) for i in range(REPS+1) for j,state in enumerate(order("prelude",i)))
    samples=defaultdict(dict)
    for key,row in zip(plan,rows,strict=True):
        i,j,state=key
        must((row["rep"],row["order"],row["state"])==key and
             (row["local"] is not None)==(state=="local"),"Unexpected launch state")
        network(row["network"],0,True)
        must(row["preparation_ns"]>=0 and 0<=row["to_first_ns"]<=row["envelope_ns"] and
             row["envelope_ns"]==row["to_first_ns"]+row["remaining_ns"] and
             0<row["ms"]<=row["envelope_ns"]/1e6+1e-6 and row["cpu_ms"]>=0 and
             row["method"] in ("GET","HEAD"),"Invalid startup clock")
        if answer(row["check"]) and (state!="local" or answer(row["local"])):
            samples[state][i]=row
    for state in STATES:
        group=samples[state]
        result=dict(state=state,passed=len(group))
        if len(group)==REPS+1:
            sample=[v for i,v in group.items() if i]
            for k in ("ms","cpu_ms","preparation_ns","to_first_ns","remaining_ns","envelope_ns"):
                values=[r[k]/1e6 if k.endswith("_ns") else r[k] for r in sample]
                key=k.removesuffix("_ns")+"_ms" if k.endswith("_ns") else k
                result[key]=median(values)
                result[key+"_pointwise"]=bounds(values)
            result.update(digests=len({r["check"]["answer_sha256"] for r in sample}),
                          bodies=sorted({r["network"]["body_bytes"] for r in sample}),
                          requests=sorted({r["network"]["total_requests"] for r in sample}))
        yield result


def analyze(folder=BASE,candidate=CANDIDATE):
    meta=validate(folder,candidate)
    report=read_json(folder/"probes.json")
    raster="pop-cog.tif"
    index=raster+".skv"
    files=report["files"]
    must(meta["study"]=="reopens" and meta["series"]==["compile"] and report["cpus"]==meta["cpu_ids"] and
         report["candidate"]==candidate and meta["binaries"]["libraster_engine.so"]==report["library"] and
         report["programs"]==scripts() and set(files)=={raster,index} and
         files[raster]==MANIFEST["rasters"][raster]["sha256"] and
         report["reference"]==references()["http"],"Wrong launcher, raster, shared library or reference")
    build=folder/"build"/("build-"+candidate[:7])
    info=dict(indexes={f"{BUDGET}/{index}":files[index]},commit=candidate,holdout=meta["holdout"],
              cpu_ids=meta["cpu_ids"],library_sha256=report["library"])
    price=verified_builds(build,info)[BUDGET,raster]
    cells,pairs=compare(report["sessions"])
    return dict(candidate=candidate,run=meta["run"],host=meta["cpu_model"],reps=REPS,skv=price,
                cells=cells,pairs=pairs,controls=list(controls(report["controls"])))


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
    print(result["run"],sum(r["passed"] for r in result["cells"]),"complete sessions",
          sum(r["passed"] for r in result["controls"]),"verified startup controls")

"""Verify the paired sidecar control and split first-request latency from later work."""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
from itertools import product
import json
from pathlib import Path
import re
from statistics import median

import effects
from agreement import ROOT
from evidence import must, read_json
from inference import bounds, finite_number, paired
import public_ledger
from reproduce import CANDIDATE
from run import sha

BASE=ROOT/"data/rc/public/effects"
BUDGETS=(1,4)
DELAYS=(0,20)
CALLS=(1,2,3)


def references():
    primary=read_json(ROOT/"data/rc/measured/closed-63efb72/host.json")["reference"]
    http=read_json(ROOT/"data/rc/public/http/measured/http-0/host.json")["reference"]["http"]
    must(primary["thirty"]==http,"Inconsistent population reference")
    return dict({name:primary[name] for name in effects.CASES},http=http)


def check_answer(row):
    must(all(finite_number(row[k]) and row[k]>=0 for k in ("ms","cpu_ms","error"))
         and row["ms"]>0 and row["error"]<=1e-5 and re.fullmatch("[a-f0-9]{64}",row["digest"]),
         "Unverified observation")


def schedule():
    for i,name in enumerate(effects.CASES):
        for j,cpu in enumerate(BUDGETS):
            for rep in range(effects.REPS+1):
                for position,(eng,state) in enumerate(effects.auxiliary_order(name,cpu,rep)):
                    yield name,cpu,rep,position,eng,state,effects.STATES.index(state)^((i+j)%2)


def sidecars(records):
    groups=defaultdict(dict)
    for expected,row in zip(schedule(),records,strict=True):
        must(tuple(row[k] for k in ("case","cpus","rep","order","engine","state","path"))==expected,
             "Unexpected sidecar order, path or budget")
        key=(row["case"],row["cpus"],row["engine"])
        if row["status"]=="ok":
            check_answer(row)
        groups[key][row["state"],row["rep"]]=row
    for name,cpu,eng in product(effects.CASES,BUDGETS,effects.METHODS):
        group=groups[name,cpu,eng]
        counts=Counter(r["status"] for r in group.values())
        result=dict(case=name,cpus=cpu,engine=eng,counts=dict(counts),paired=None)
        if set(counts)=={"ok"}:
            measured=range(1,effects.REPS+1)
            a,b=effects.STATES
            plain,stats=({i:group[s,i]["ms"] for i in measured} for s in effects.STATES)
            result.update(plain_ms=median(plain.values()),statistics_ms=median(stats.values()),
                          paired=paired(plain,stats,"secondary",effects.REPS),
                          identical=sum(group[a,i]["digest"]==group[b,i]["digest"] for i in measured),
                          worst=max(t["error"] for t in group.values()))
            for field in ("logical_read","physical_read","cpu_ms"):
                values=[row[field] for row in group.values()]
                result[field+"_difference"]=(median(group[b,i][field]-group[a,i][field] for i in measured)
                    if all(finite_number(v) and v>=0 for v in values) else None)
        yield result


def sequence():
    for delay in DELAYS:
        for i in range(effects.REPS+1):
            for pos,policy in enumerate(effects.order(effects.POLICIES,"http",delay,i)):
                for call in CALLS:
                    yield delay,i,pos,policy,call


def lifecycle(rows):
    groups=defaultdict(dict)
    for row,wanted in zip(rows,sequence(),strict=True):
        must(tuple(row[k] for k in ("delay","rep","order","policy","call"))==wanted,
             "Unexpected HTTP process order")
        must(0<=row["to_first_ns"]<=row["envelope_ns"] and
             row["envelope_ns"]==row["to_first_ns"]+row["remaining_ns"] and
             0<row["ms"]<=row["envelope_ns"]/1e6+1e-6 and row["first_method"] in ("GET","HEAD") and
             row["gets"]>0 and row["heads"]>=0 and row["body"]>0,"Invalid split clock or transfer")
        if row["valid"]:
            check_answer(row)
        groups[row["delay"],row["policy"],row["call"]][row["rep"]]=row
    output=[]
    for delay,policy,call in product(DELAYS,effects.POLICIES,CALLS):
        group=groups[delay,policy,call]
        count=sum(row["valid"] for row in group.values())
        item=dict(delay=delay,policy=policy,call=call,valid=count)
        if count==effects.REPS+1:
            sample=[v for i,v in group.items() if i]
            for k in ("ms","cpu_ms","logical_read","to_first_ns","remaining_ns","envelope_ns"):
                values=[r[k]/1e6 if k.endswith("_ns") else r[k] for r in sample]
                key=k.removesuffix("_ns")+"_ms" if k.endswith("_ns") else k
                if all(finite_number(v) for v in values):
                    item[key]=median(values)
                    item[key+"_pointwise"]=bounds(values)
            item.update(heads=sorted({r["heads"] for r in sample}),gets=sorted({r["gets"] for r in sample}),
                        body=sorted({r["body"] for r in sample}),first=sorted({r["first_method"] for r in sample}),
                        digests=len({r["digest"] for r in sample}))
        output.append(item)
    comparisons=[]
    for delay,call in product(DELAYS,CALLS):
        sample=[]
        for policy in effects.POLICIES:
            group=groups[delay,policy,call]
            sample.append({i:r["ms"] for i,r in group.items() if i and r["valid"]}
                          if group[0]["valid"] else {})
        comparisons.append(dict(delay=delay,call=call,**paired(*sample,"secondary",effects.REPS)))
    return dict(calls=output,new_over_default=comparisons,answers=len({r["digest"] for r in rows if r["valid"]}))


def analyze(folder=BASE,candidate=CANDIDATE):
    meta=public_ledger.validate(folder,candidate)
    report=read_json(folder/"probes.json")
    must(meta["study"]=="effects" and meta["series"]==[] and report["cpus"]==meta["cpu_ids"] and
         meta["binaries"]["libraster_engine.so"]==report["library"] and report["sidecar"]==effects.PAM and
         report["programs"]=={k:sha(ROOT/k) for k in effects.PROGRAMS} and
         report["references"]==references(),"Wrong process, program or reference answers")
    return dict(candidate=candidate,run=meta["run"],host=meta["cpu_model"],reps=effects.REPS,
                sidecars=list(sidecars(report["metadata"])),http=lifecycle(report["http"]))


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
    print(result["run"],len(result["sidecars"]),"metadata pairs of settings",
          len(result["http"]["calls"]),"positions and policies")

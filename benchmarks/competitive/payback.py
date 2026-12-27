"""Simultaneous sensitivity for stage-one payback against the fastest eligible median."""
from __future__ import annotations

from collections import defaultdict
from fractions import Fraction
from itertools import product
from statistics import median

from agreement import ROOT
from evidence import must, rows
from inference import PLAN, bounds, first_cheaper, index

DIRECT,INDEX=PLAN["targets"]
ROSTER=[DIRECT,INDEX,*PLAN["comparators"]]
GROUPS={"direct":[DIRECT],"external":PLAN["comparators"],"all":[DIRECT,*PLAN["comparators"]]}
SIZE=len(ROSTER)*len(PLAN["workloads"])*len(PLAN["cpu_budgets"])
ALPHA=Fraction(1,20*SIZE)


def project(builds,target,alternatives):
    """Project a simultaneous set. The minimizing reader may differ at each endpoint."""
    must(len(builds)==3 and min(builds)>0 and alternatives,"Need three builds and an eligible alternative")
    price=median(builds)
    must(all(len(s)==3 and 0<s[0]<=s[1]<=s[2] for s in [target,*alternatives.values()]),
         "Expected positive ordered endpoints")
    low,point,high=[min(s[k] for s in alternatives.values()) for k in range(3)]
    def at(k,limit):
        return sorted(e for e,s in alternatives.items() if s[k]==limit)

    # Convert the endpoints separately before subtraction. An integer break-even
    # requires one additional call even if floating subtraction rounds upward.
    result=dict(minimum_at=at(1,point),low_at=at(0,low),high_at=at(2,high),
                possible=sorted(k for k,s in alternatives.items() if s[0]<=high),
                build_ms=price,build_low_ms=min(builds),build_high_ms=max(builds),
                indexed_ms=target[1],indexed_low_ms=target[0],indexed_high_ms=target[2],
                best_ms=point,best_low_ms=low,best_high_ms=high,
                saving_low_ms=float(Fraction(str(low))-Fraction(str(target[2]))),
                saving_high_ms=float(Fraction(str(high))-Fraction(str(target[0]))),
                first=first_cheaper(price,target[1],point),
                earliest=first_cheaper(price,target[0],high),
                latest=first_cheaper(price,target[2],low),
                earliest_with_builds=first_cheaper(min(builds),target[0],high),
                latest_with_builds=first_cheaper(max(builds),target[2],low))
    result["crossing"]=("none" if result["earliest"] is None else
                        "uncertain" if result["latest"] is None else "finite")
    return result


def summarize(report):
    """Eligibility comes from the registered checks. Confirmation never changes these inputs."""
    must(report["study"]=="primary","Use the original 21-round stage")
    expected=set(product(PLAN["workloads"],PLAN["cpu_budgets"],ROSTER))
    cells={(c["case"],c["cpus"],c["engine"]):c for c in report["cells"]}
    must(set(cells)==expected and len(report["cells"])==SIZE,"Incomplete sensitivity family")
    series=report["name"]
    costs=defaultdict(dict)
    for c in report["costs"]:
        if c["target"]!=INDEX:
            continue
        key=c["case"],c["cpus"]
        must(c["alternative"] not in costs[key] and c["series"]==series,"Repeated or foreign cost")
        costs[key][c["alternative"]]=c
    times=defaultdict(dict)
    n=PLAN["repetitions"]
    for raw in rows(ROOT/report["source"]/"trials.jsonl"):
        key=raw["workload"],raw["cpus"],raw["engine"]
        must(key in cells and raw["stage"]=="primary" and raw["planned"]==n,"Different stage or roster")
        i=raw["rep"]
        if not i or not cells[key]["eligible"]:
            continue
        must(raw["status"]=="ok" and i not in times[key] and raw["time_ms"]==raw["ms"]>0,
             "Unexpected replicate or timing boundary")
        times[key][i]=raw["time_ms"]

    for case,cpu in product(PLAN["workloads"],PLAN["cpu_budgets"]):
        intervals={}
        for reader in ROSTER:
            key=case,cpu,reader
            if not cells[key]["eligible"]:
                continue
            values=times[key]
            must(set(values)==set(range(1,n+1)) and median(values.values())==cells[key]["ms"],
                 "Missing replicate or inconsistent median")
            lo,hi=bounds(list(values.values()),ALPHA)
            intervals[reader]=[lo,cells[key]["ms"],hi]
        price=costs[case,cpu]
        for group,methods in GROUPS.items():
            rivals={e:intervals[e] for e in methods if e in intervals}
            common=dict(series=series,case=case,cpus=cpu,target=INDEX,against=group,
                        eligible=sorted(rivals),excluded=sorted(set(methods)-rivals.keys()),
                        n=n,rank=index(n,ALPHA),family=SIZE)
            if INDEX not in intervals or not rivals:
                yield dict(**common,crossing="unavailable")
                continue
            # The original cost report retains direct and one lowest-median
            # external reader. Every eligible reader contributes to the bounds.
            must(price and set(price)<=intervals.keys(),"No matched build")
            builds=next(iter(price.values()))["build_samples_ms"]
            must(all(c["build_samples_ms"]==builds and c["indexed_ms"]==intervals[INDEX][1]
                     and c["direct_ms"]==intervals[e][1] for e,c in price.items()),
                 "Mixed builds or stages")
            result=project(builds,intervals[INDEX],rivals)
            matched=price.keys() & set(result["minimum_at"])
            must(matched and all(result["first"]==price[e]["first"] for e in matched),
                 "Inconsistent cost envelope")
            yield dict(**common,**result)


def payback(data):
    primary=[s for s in data["series"] if s["study"]=="primary"]
    if not primary:
        return []
    report,=primary
    return list(summarize(report))

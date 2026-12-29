"""Recompute paired results directly from recorded decimals. No imports from the drivers."""
from collections import defaultdict, Counter
import csv
from fractions import Fraction
from itertools import product
import json
from math import comb,isclose
from pathlib import Path
import sys

ROOT=Path(__file__).resolve().parent
LIMIT=Fraction(20,21)
UPPER=1/LIMIT
RIVALS=("geohalo-ram","extractrs-ram","terrio-reducer")
SETS=("fixed","arrivals","primary","coverage","startup","sparse","known","unseen","belgium","positions","indexes","blocks")
STACKS=("known","unseen","belgium","positions","blocks")
HORIZONS=("fixed","arrivals")


def require(ok,context):
    if not ok:
        raise ValueError(f"Independent count failed for {context}")


def decision(low,high):
    if low>UPPER:
        return "win"
    if high<LIMIT:
        return "loss"
    if low>=LIMIT and high<=UPPER:
        return "equivalent"
    return "inconclusive"


def interval(ratios,divisor):
    n=len(ratios)
    k=0
    count=0
    for i in range(n//2):
        count+=comb(n,i)
        if count*40*divisor>2**n:
            break
        k+=1
    require(k>0,n)
    return ratios[k-1],ratios[-k]


def mid(seq):
    require(len(seq)%2==1,"odd sample count")
    return sorted(seq)[len(seq)//2]


def readings(panel):
    file=ROOT/"public"/("next-"+panel)/"probes.json"
    detail=json.loads(file.read_bytes(),parse_float=Fraction)
    fee=defaultdict(list)
    for rec in detail["builds"]+detail["operators"]:
        key=(rec.get("source",rec.get("case")),rec["cpus"],rec.get("key",rec.get("engine")))
        fee[key].append(rec["ms"] if rec["status"]=="ok" else None)
    batches=defaultdict(dict)
    for rec in detail["trials"]:
        group=rec["stage"].split("/")[-1]
        name=rec["workload"]
        selection="all"
        if panel in STACKS:
            name,selection=name.rsplit("-",1)
        key=(group,name,selection,rec["cpus"],rec["engine"])
        require(rec["rep"] not in batches[key],key)
        batches[key][rec["rep"]]=rec
    result={}
    for key,rows in batches.items():
        group,name,selection,cpu,engine=key
        count=21 if group in HORIZONS else 13
        require(set(rows)==set(range(count+1)),key)
        if any(v["status"]!="ok" or not v.get("ok") or not v["check"]["valid"] or
               v["check"]["mismatches"] or v["check"]["null_mismatches"] or
               v["check"]["max_scaled"]>Fraction(1,100000) for v in rows.values()):
            result[key]=None
            continue
        src=name if engine=="burn-parquet-index" else detail["sources"][name]["source"]
        recipe="auto" if engine in ("plan-skv","skarve-preload-skv") else engine
        if engine.endswith("-cog"):
            recipe="cog"
        entry=fee[src,cpu,recipe]
        if None in entry:
            result[key]=None
            continue
        require(not entry or len(entry)==3,"three conversions")
        build=mid(entry) if entry else 0
        data=[]
        for i in range(1,count+1):
            t=rows[i]
            last=t["client_ms" if panel=="startup" else "ms"]
            clocks=[*t["query_ms"],last] if group in HORIZONS else [last]
            require(len(clocks)==(4 if group in HORIZONS else 1) and
                    all(b>a for a,b in zip([0]+clocks,clocks)),key)
            data.append(clocks)
        result[key]=data,build
    return result


def view(entry,clock,horizon):
    data,build=entry
    if clock=="reuse":
        return [mid([a[1]-a[0],a[2]-a[1],a[3]-a[2]]) for a in data]
    if clock=="increment":
        return [a[horizon-1]-a[horizon-2] for a in data]
    return [a[(horizon-1) if len(a)>1 else 0]+(build if clock=="all-in" else 0) for a in data]


def equivalent(x,y):
    return isclose(float(x),float(y),rel_tol=1e-10,abs_tol=1e-12)


def check(csv_file,panels=SETS):
    with open(csv_file,newline="") as stream:
        all_rows=list(csv.DictReader(stream))
    decisions=Counter()
    for panel in panels:
        samples=readings(panel)
        order=defaultdict(set)
        for key in samples:
            order[key[:-1]].add(key[-1])
        actual=set()
        jobs={panel,"bundle"} if panel=="arrivals" else {panel}
        for row in all_rows:
            group=row["panel"]
            if group not in jobs:
                continue
            prefix=(group,row["case"],row["selection"],int(row["cpus"]))
            target,rival=row["target"],row["rival"]
            left,right=samples[(*prefix,target)],samples[(*prefix,rival)]
            h=int(row["horizon"] or 0)
            key=(*prefix,target,rival,row["clock"],h)
            require(key not in actual,key)
            actual.add(key)
            formal=group in HORIZONS and target=="plan" and rival in RIVALS and h==4 and row["clock"]=="total"
            require(row["scope"]==("specialist" if formal else "pointwise"),key)
            decisions["specialist"]+=int(formal)
            if left is None or right is None:
                require(row["verdict"]=="excluded" and row["loss_over_5"]=="False" and
                        row["n"]=="0" and not row["ratio"],key)
                decisions["excluded"]+=1
                continue
            a,b=(view(v,row["clock"],h) for v in (left,right))
            ratios=sorted(Fraction(y)/Fraction(x) for x,y in zip(a,b,strict=True))
            require(int(row["n"])==len(ratios) and equivalent(row["target_ms"],mid(a)) and
                    equivalent(row["rival_ms"],mid(b)) and equivalent(row["ratio"],mid(ratios)) and
                    (row["loss_over_5"]=="True")==(mid(ratios)<LIMIT),key)
            for column,mult in [("pointwise",1)]+([("simultaneous",54)] if formal else []):
                lo,hi=interval(ratios,mult)
                u,v=json.loads(row[column])
                require(equivalent(u,lo) and equivalent(v,hi) and
                        decision(lo,hi)==row["verdict" if mult>1 else "pointwise_direction"],key)
            require(formal or row["verdict"]=="descriptive",key)
            decisions["eligible"]+=1
            decisions["losses"]+=int(mid(ratios)<LIMIT)
        expected=set()
        for prefix,roster in order.items():
            group=prefix[0]
            paths=["direct","plan"]
            if group in ("bundle",*HORIZONS):
                paths.append("plan-disk")
            if group not in ("arrivals","bundle"):
                paths+=["auto","plan-skv"]
            if "direct-cog" in roster:
                paths+=["direct-cog","plan-cog"]
            for target,rival in product(paths,roster):
                if target==rival:
                    continue
                left,right=samples[(*prefix,target)],samples[(*prefix,rival)]
                pair=(*prefix,target,rival)
                if left is None or right is None:
                    formal=group in HORIZONS and target=="plan" and rival in RIVALS
                    expected.add((*pair,"total",4) if formal else (*pair,"unavailable",0))
                    continue
                bases=("query","all-in") if left[1] or right[1] else ("total",)
                indexes=range(1,5) if group in HORIZONS else [4 if group=="bundle" else 1]
                for basis,h in product(bases,indexes):
                    expected.add((*pair,basis,h))
                if group=="fixed":
                    expected.add((*pair,"reuse",0))
                if group=="arrivals":
                    expected.update((*pair,"increment",h) for h in range(2,5))
        require(actual==expected,(len(actual),len(expected),list(actual^expected)[:2]))
    require(sum(decisions[k] for k in ("excluded","eligible"))==len(all_rows),"unexpected rows")
    require(decisions["specialist"]==42*("fixed" in panels)+12*("arrivals" in panels),"specialist slots")
    return dict(decisions)


if __name__=="__main__":
    print(check(Path(sys.argv[1]) if len(sys.argv)>1 else ROOT/"export/comparisons.csv",sys.argv[2:] or SETS))

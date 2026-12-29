"""Recompute the 306 published decisions without importing the benchmark or any package.

Use exact rational arithmetic on the recorded decimal times. Trust only the original
clock and gate records, the registered design and the two documented exclusions.
The independent geometry oracle and its inputs must be checked separately.
"""
import argparse
from collections import Counter
import csv
from fractions import Fraction
import gzip
import hashlib
from itertools import product
import json
from math import comb, isclose
from pathlib import Path
import random

HERE = Path(__file__).resolve().parent
EARLY = "0d5a4f5fad666730b296c27f612582a77b472988"
ENGINE = "63efb72361b9f4abd6b102a4292ac45da09c148b"
REGISTRATION = HERE/"registration.json"
DESIGN = json.loads(REGISTRATION.read_bytes())
PLAN = DESIGN["primary"]


def require(condition, context):
    if not condition:
        raise ValueError(f"Inconsistent evidence: {context}")


def location(revision):
    if revision in (ENGINE,EARLY):
        return HERE/("data/rc" if revision==ENGINE else "data")
    # Keep this reader independent of the study code, including freeze.py.
    experiments={
        "d4207abdd091f4b67aad7f8b9edd692af6289c0a":("v06","exp/v0.6-dominant"),
        "23155a0104652c80d4603c5bdca6d126e077a106":("round2","exp/v0.6-round2"),
    }
    folder,branch=experiments.get(revision,("data/recheck","rc/v0.5.0"))
    path=HERE/folder/("handoff.json" if revision in experiments else "freeze.json")
    require(path.is_file(),"Unknown evaluation object")
    receipt=json.loads(path.read_bytes())
    require(revision==receipt["branch_commit"]==receipt["engine"]["commit"]==receipt["handoff"]["commit"]
            and len(revision)==40 and all(c in "0123456789abcdef" for c in revision)
            and receipt["branch"]==branch and len(receipt["workflows"])==2 and
            all(w["head_sha"]==revision and w["conclusion"]=="success" for w in receipt["workflows"]),
            "Inconsistent replacement identity")
    return HERE/folder/"public/family"


def clocks(directory, stage, names, cpus, n, revision):
    root = location(revision)
    path = root/"measured"/(directory+"-"+revision[:7])
    h = json.loads((path/"host.json").read_bytes())
    engines = PLAN["targets"] + PLAN["comparators"]
    require(h["commit"] == revision and h["stage"] == stage and h["pairs"] == n and
            h["engines"] == engines and set(h["cases"]) == names and set(h["cpus"]) == cpus and
            h["registration"] == hashlib.sha256(REGISTRATION.read_bytes()).hexdigest(), directory)
    result = {}
    with gzip.open(path/"trials.jsonl.gz") as stream:
        for case, budget in product(h["cases"], h["cpus"]):
            for i in range(n+1):
                order = engines.copy()
                random.Random(f"{DESIGN['seed']}/{case}/warm-files/{budget}/{stage}/{i}").shuffle(order)
                for pos, engine in enumerate(order):
                    raw = stream.readline()
                    require(raw, f"Missing round {case}/{budget}/{i}/{engine}")
                    r = json.loads(raw, parse_float=Fraction)
                    key = case, budget, engine, i
                    require(key == (r["workload"],r["cpus"],r["engine"],r["rep"]) and key not in result
                            and r["boundary"]=="warm-files" and r["stage"]==stage
                            and r["planned"]==n and r["order"]==pos, key)
                    if case=="landsat" and engine=="cogzilla":
                        require(not r["ok"] and r["status"]==("unavailable" if i else "failed")
                                and "1060 source blocks" in r["error"], key)
                    else:
                        gate = r["check"]
                        require(r["ok"] and r["status"]=="ok" and gate["valid"] and
                                gate["mismatches"]==gate["null_mismatches"]==r["open_inputs_after"]==0 and
                                0<=gate["max_scaled"]<=Fraction(1,100000) and r["time_ms"]==r["ms"]>0, key)
                    # terra 1.9-50 with the supplied CRS weights by ellipsoidal cell area.
                    result[key] = r.get("ms") if engine!="terra" else None
        require(not stream.read(), "Unexpected rows")
    return result


def interval(ordered, alpha):
    n = len(ordered)
    # Count the number of the 2**n equally probable sign outcomes in each tail.
    tails = [sum(comb(n,j) for j in range(k)) for k in range(1,n//2+1)]
    k = sum(2 * count <= alpha * 2**n for count in tails)
    require(k>0, f"Insufficient sample of {n}")
    return ordered[k-1], ordered[-k]


def decide(t, case, cpu, target, rival, n):
    a,b = [[t[case,cpu,e,i] for i in range(1,n+1)] for e in (target,rival)]
    if None in a+b:
        return {"verdict":"excluded","n":0}
    ordered = sorted(y/x for x,y in zip(a,b))
    lo, hi = interval(ordered, Fraction(1,40*306))
    if lo > Fraction(21,20):
        status = "win"
    elif hi < Fraction(20,21):
        status = "loss"
    elif lo>=Fraction(20,21) and hi<=Fraction(21,20):
        status = "equivalent"
    else:
        status = "inconclusive"
    return dict(n=n, verdict=status, ratio=ordered[n//2], pointwise=interval(ordered,Fraction(1,20)),
                simultaneous=(lo,hi), lower_time_pairs=sum(x>1 for x in ordered))


def recalculate(revision=ENGINE):
    cases, cpus = set(PLAN["workloads"]), set(PLAN["cpu_budgets"])
    primary = clocks("closed","primary",cases,cpus,21,revision)
    first = {}
    for case, cpu, target in product(sorted(cases),sorted(cpus),PLAN["targets"]):
        rivals = PLAN["comparators"] + (["skarve"] if target=="skarve-skv" else [])
        for rival in rivals:
            key = case,cpu,target,rival
            first[key] = decide(primary,*key,21)
    require(len(first)==PLAN["family_size"]==306, "Family size")
    triggers = {k for k,r in first.items() if k[0] in ("three","thirty","retail") and k[1]==4
                and r["verdict"]=="inconclusive" and Fraction(4,5)<=r["ratio"]<=Fraction(5,4)}
    blocks = {k[0] for k in triggers}
    second = clocks("confirm","confirmation",blocks,{4},31,revision) if triggers else {}
    for k,row in first.items():
        repeated = decide(second,*k,31) if k[0] in blocks and k[1]==4 else None
        active = k in triggers and repeated["n"]>0
        selected = repeated if active else row
        stable = {"win","loss","equivalent"}
        new = repeated["verdict"] if repeated else ""
        conflict = row["verdict"] in stable and new in stable and new!=row["verdict"]
        yield k, dict(selected, triggered=k in triggers, first_verdict=row["verdict"],
                      repeat_verdict=new, conflict=conflict,
                      series=("confirm-" if active else "closed-")+revision[:7],
                      stage="confirmation" if active else "primary")


def verify(rows, file):
    left = dict(rows)
    with file.open(encoding="utf-8",newline="") as stream:
        for row in csv.DictReader(stream):
            k = row["case"], int(row["cpus"]), row["target"], row["rival"]
            require(k in left, f"Extra or duplicate decision {k}")
            expected = left.pop(k)
            for name in ("n","verdict","triggered","first_verdict","repeat_verdict","conflict","series","stage"):
                require(str(expected[name])==row[name],(k,name))
            for name in ("pointwise","simultaneous","ratio","lower_time_pairs"):
                if not expected["n"]:
                    require(not row[name],(k,name))
                    continue
                actual = json.loads(row[name])
                if isinstance(expected[name],tuple):
                    require(isinstance(actual,list) and len(actual)==2 and all(
                            type(x) in (float,int) and isclose(x,y,rel_tol=1e-14)
                            for x,y in zip(actual,expected[name])),(k,name))
                else:
                    require(type(actual) in (float,int) and isclose(actual,expected[name],rel_tol=1e-14),(k,name))
    require(not left,f"Missing {len(left)} decisions")


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--csv",type=Path)
    parser.add_argument("--replacement",action="store_true")
    args = parser.parse_args()
    revision=ENGINE
    dest=HERE/"data/export/decisions.csv"
    if args.replacement:
        revision=json.loads((HERE/"data/recheck/freeze.json").read_bytes())["engine"]["commit"]
        require(revision not in (ENGINE,EARLY),"Replacement must be a different commit")
        dest=HERE/"data/recheck/export/decisions.csv"
    outcomes = list(recalculate(revision))
    verify(outcomes,args.csv or dest)
    for group in ("direct vs others","SKV vs others","SKV vs direct"):
        selected = [r for (_,_,a,b),r in outcomes if group==(
            "direct vs others" if a=="skarve" else "SKV vs direct" if b=="skarve" else "SKV vs others")]
        print(group, dict(Counter(r["verdict"] for r in selected)))
    print("Verified",len(outcomes),"decisions including",sum(r["triggered"] for _,r in outcomes),"triggers")

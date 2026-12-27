"""Reconstruct every affine reference from rational masses and audit all response tables."""
from __future__ import annotations

import argparse
from collections import Counter
from fractions import Fraction
from functools import lru_cache
import json
from pathlib import Path
import re

import affine_oracle as ref
import affine_probe as plan
from agreement import ROOT,finite_number
from evidence import must,read_json
from public_ledger import validate
from reproduce import CANDIDATE
from run import sha

BASE=ROOT/"data/rc/public/affine"
ORDER=("grid","palette","file","request","threads","rep")


def truth():
    for g in ref.GRIDS:
        for p in ref.PALETTES:
            for name,parts in ref.footprints():
                fields,classes=ref.expected(g,p,ref.fractions(parts))
                yield (g,p,name),(fields,{k:str(classes[k]) for k in sorted(classes)})


def mismatch(field,value,expected):
    if not finite_number(value):
        return True
    if field in ref.ARITHMETIC:
        return (abs(expected-value)>1e-5*max(1.,abs(expected)) or
                field=="count" and value<=0)
    return value!=expected


def boundary(field,expected,actual,mass):
    """Describe the exact decision that failed. Do not forgive or round any mistake."""
    m={int(k):Fraction(v) for k,v in mass.items()}
    if field in ("majority","minority"):
        if actual in m and expected in m and actual!=expected and m[actual]==m[expected]:
            return "equal class masses"
        return "other class decision"
    if field=="median" or field in {f"p{q}" for q in ref.RANKS}:
        p=50 if field=="median" else int(field[1:])
        lower=sum(n for v,n in m.items() if v<=expected)
        larger=sorted(v for v in m if v>expected)
        if larger and actual==larger[0] and 100*lower==p*sum(m.values()):
            return "next value at exact CDF crossing"
        return "other rank decision"
    return "outside distribution"


@lru_cache(maxsize=5)
def labels(grid):
    return [k for k,_ in plan.shapes(grid)]


def score(tag,table,reference):
    grid,palette,fmt,request,threads,rep=tag
    keys=labels(grid)
    fields=ref.REQUESTS[request]
    errors=Counter()
    examples=[]
    maximum=0.
    failures=set()
    orientation=Counter()
    original={}
    for key,row in zip(keys,table,strict=True):
        name,turn=key.rsplit("_",1)
        expected,mass=reference[grid,palette,name]
        if turn=="original":
            original[name]=row
        for field,value,before in zip(fields,row,original[name],strict=True):
            if field in ref.ARITHMETIC and finite_number(value):
                maximum=max(maximum,abs(value-expected[field])/max(1.,abs(expected[field])))
            if field not in ref.ARITHMETIC and value!=before:
                orientation[field]+=1
            if mismatch(field,value,expected[field]):
                errors[field]+=1
                failures.add(key)
                examples.append(dict(zone=key,footprint=name,order=turn,field=field,
                                     expected=expected[field],actual=value,masses=mass,
                                     decision=boundary(field,expected[field],value,mass)))
    return dict(rows=len(keys),fields=len(fields),mismatches=dict(errors),wrong_rows=len(failures),
                max_scaled=maximum,representation_changes=dict(orientation)),examples


def review(report):
    must(report["reference"]==sha(ref.LOCK) and ref.receipt()==read_json(ref.LOCK),
         "Different expected cell masses")
    must(report["geometry"]=={g:ref.digest(list(plan.shapes(g))) for g in ref.GRIDS},
         "Different rings, affine or orientation")
    images=read_json(ref.LOCK)["images"]
    must(set(report["inputs"])=={g+"-"+p for g in ref.GRIDS for p in ref.PALETTES},
         "Unexpected image roster")
    for g in ref.GRIDS:
        for p in ref.PALETTES:
            image=report["inputs"][g+"-"+p]
            must(image["image"]==images[p] and re.fullmatch("[a-f0-9]{64}",image["sha256"]) and
                 sum(k in image for k in ("skv","compile_failure"))==int(g in ref.INDEXABLE),
                 "Incorrect value, mask or index path")
    tables=report["tables"]
    must(all(ref.digest(v)==k for k,v in tables.items()),"Changed raw answers")
    used=set()
    reference=dict(truth())
    summaries=[]
    examples=[]
    first={}
    for tag,record in zip(plan.jobs(),report["attempts"],strict=True):
        must(tuple(record[k] for k in ORDER)==tag and ("table" in record)!=("error" in record),
             "Unexpected attempt, input, budget or order")
        observed=record.get("table")
        result=dict(record)
        if tag[-1]==1:
            first[tag[:-1]]=record
        else:
            result["repeat_change"]={k:v for k,v in first[tag[:-1]].items() if k!="rep"}!={
                                     k:v for k,v in record.items() if k!="rep"}
        if observed is not None:
            checked,details=score(tag,tables[observed],reference)
            used.add(observed)
            result.update(**checked,status="invalid" if details else "ok")
            examples.extend(dict(zip(ORDER,tag),**item) for item in details)
        else:
            result["status"]="failed"
        summaries.append(result)
    must(used==set(tables),"Unclaimed table")
    return summaries,examples


def analyze(folder=BASE,candidate=CANDIDATE):
    meta=validate(folder,candidate)
    report=read_json(folder/"probes.json")
    must(meta["study"]=="affine" and meta["series"]==[] and report["cpus"]==meta["cpu_ids"][:4]
         and candidate==report["candidate"] and meta["binaries"]["libraster_engine.so"]==report["library"]
         and report["programs"]==plan.scripts(),"Different engine, budget or driver")
    cells,errors=review(report)
    return dict(candidate=candidate,run=meta["run"],checks=cells,disagreements=errors)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--folder",type=Path,default=BASE)
    p.add_argument("--sha",default=CANDIDATE)
    p.add_argument("--out",type=Path)
    args=p.parse_args()
    result=analyze(args.folder,args.sha)
    if args.out:
        with args.out.open("x") as stream:
            print(json.dumps(result,sort_keys=True,allow_nan=False),file=stream)
    print(result["run"],dict(Counter(r["status"] for r in result["checks"])),
          len(result["disagreements"]),"field mismatches")

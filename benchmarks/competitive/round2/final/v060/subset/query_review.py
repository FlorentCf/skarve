"""Verify the additional query controls without invoking either release."""
from hashlib import sha256
from itertools import product
import re

from candidate516 import BASE, HERE, ROOT, SHA
from review516 import must, rec, read_json
import query516


def sums(kind,edge):
    result = []
    for b in range(20):
        total = 0
        for y in range(edge-17,edge+15):
            for x in range(edge-17,edge+15):
                missing = (x+y*3+11*b)%29==0 if kind=="nodata" else (3*x+y)%17==0
                if not missing:
                    total += (x*11+y*7+b*19)%241-120
        result.append(total)
    return result


def bindings():
    tag = "query516"
    meta = rec.validated(tag)
    raw = read_json(rec.PUBLIC/tag/"probes.json")
    must(raw["sha"]==SHA and raw["base"]==BASE and raw["seed"]==rec.contract.SEED and
         raw["binaries"]=={SHA:meta["binaries"]["libraster_engine.so"],BASE:meta["binaries"]["previous.so"]}
         and raw["files"]=={"contract.py":sha256((ROOT/"v06/contract.py").read_bytes()).hexdigest()}
         and raw["drivers"]=={f:sha256((HERE/f).read_bytes()).hexdigest() for f in query516.FILES},
         "Wrong binding study")
    errors = []
    result = dict(source=meta["run"],errors=errors)
    for name,obj in [("current",SHA),("previous",BASE)]:
        summary = result[name] = dict(python=0,node=0,transactions=0,blocked=0)
        for (kind,edge),panel in zip(product(["nodata","mask"],[128,256]),raw[obj],strict=True):
            must((panel["kind"],panel["edge"])==(kind,edge) and panel["expected"]==sums(kind,edge),
                 "Unexpected query or reference")
            for binding in ["python","node"]:
                methods = ["window","table","carve"]
                rows = panel[binding]
                if binding=="node":
                    methods.append("verified")
                    must(re.fullmatch(r"v\d+\.\d+\.\d+",rows["version"]),"Unidentified Node")
                    rows = rows["rows"]
                cases = product(["overwrite","replace","append"],methods)
                for (change,method),row in zip(cases,rows,strict=True):
                    must((row["kind"],row["method"])==(change,method) and
                         (binding=="python" or row["stage"]),"Missing mutation")
                    summary[binding] += 1
                    label = f"{name} {kind} {edge} {binding} {change} {method}"
                    if row["failed"]!="changed":
                        errors.append(label+" initial "+row["failed"])
                    if row["blocked"] not in ("changed","closed"):
                        errors.append(label+" restored "+row["blocked"])
                    else:
                        summary["blocked"] += 1
                    if method=="verified":
                        summary["transactions"] += 1
                        if not row["closed"] or row["blocked"]!="closed":
                            errors.append(label+" handle still open")
    return result


if __name__=="__main__":
    report = bindings()
    print(report)
    raise SystemExit(int(bool(report["errors"])))

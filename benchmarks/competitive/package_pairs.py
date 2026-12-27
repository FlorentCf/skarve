"""Pair exactextract builds only within the public development experiment."""
from __future__ import annotations

from collections import defaultdict
from statistics import median

from agreement import ROOT
from evidence import must,rows
from inference import paired

SETTINGS=(("exact-feature","exact-feature-local"),("exact-raster","exact-raster-local"),
          ("exact-feature-local","exact-feature-dev"),("exact-raster-local","exact-raster-dev"),
          ("exactextractr","exactextractr-dev"))


def contrasts(report):
    must(report["study"]=="dev" and report["worker_receipt"],"Unknown development study")
    cells={(c["case"],c["engine"]):c for c in report["cells"]}
    trials=defaultdict(dict)
    for r in rows(ROOT/report["source"]/"trials.jsonl"):
        key=r["workload"],r["engine"]
        must(key in cells and r["cpus"]==4 and r["rep"] not in trials[key] and r["planned"]==13,
             "Unexpected development trial")
        trials[key][r["rep"]]=r
    for case in sorted({c for c,_ in cells}):
        for target,rival in SETTINGS:
            times=[]
            for key in ((case,target),(case,rival)):
                got=trials[key]
                c=cells[key]
                must(set(got)==set(range(14)),"Missing development attempt")
                sample={}
                if c["eligible"]:
                    must(all(r["status"]=="ok" and r["check"]["valid"] for r in got.values()),"Failed call")
                    sample={i:r["time_ms"] for i,r in got.items() if i}
                    must(median(sample.values())==c["ms"],"Unmatched development median")
                times.append(sample)
            yield dict(series=report["name"],run=report["run"],case=case,cpus=4,target=target,rival=rival,
                       **paired(*times,"secondary",13))

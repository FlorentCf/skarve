"""Post-hoc sensitivity checks, never a new decision or a denominator change."""
from __future__ import annotations

from collections import Counter, defaultdict
from statistics import median

from evidence import must, rows
from inference import HIGH, LOW, PLAN
from study import ROOT
from tradeoffs import skarve


def within_direction(samples,verdict):
    if not samples or verdict not in ("win","loss"):
        return None
    return median(samples)>HIGH if verdict=="win" else median(samples)<LOW


def diagnostics(data):
    """Check order and timing of complete pairs and normalized result digests."""
    replies = {}
    counts = defaultdict(Counter)
    scripts = {s["study"]:s for s in data["series"]}
    for tag in ("primary","confirm","imports-warm"):
        if tag not in scripts:
            continue
        s = scripts[tag]
        for r in rows(ROOT/s["source"]/"trials.jsonl"):
            if not r["rep"] or r["status"]!="ok":
                continue
            key = s["name"],r["workload"],r["cpus"],r["engine"],r["rep"]
            must(key not in replies,"Duplicate trial in sensitivity check")
            replies[key] = r
            if skarve(r["engine"]):
                counts[r["workload"]][r["check"]["answer_sha256"]]+=1
    summary = []
    for case in PLAN["workloads"]:
        summary.append(dict(case=case,answers=sum(counts[case].values()),
                            unique=len(counts[case]),digests=dict(counts[case])))
    splits = []
    for p in data["decisions"]:
        if p["n"]==0:
            continue
        key = p["series"],p["case"],p["cpus"]
        n=p["n"]
        ratios={"early":[],"late":[],"target_first":[],"rival_first":[]}
        ordered=[]
        for i in range(1,n+1):
            a,b = (replies[key+(p[k],i)] for k in ("target","rival"))
            value = b["time_ms"]/a["time_ms"]
            ordered.append(value)
            if i<=n//2:
                ratios["early"].append(value)
            elif i>n-n//2:
                ratios["late"].append(value)
            ratios["target_first" if a["order"]<b["order"] else "rival_first"].append(value)
        must(median(ordered)==p["ratio"],"Different clocks or stage in sensitivity check")
        result = {k:p[k] for k in ("series","case","cpus","target","rival","n","verdict","ratio")}
        for label,samples in ratios.items():
            result[label+"_n"] = len(samples)
            result[label+"_ratio"] = median(samples) if samples else None
        directions=[within_direction(v,p["verdict"]) for v in ratios.values()]
        result["kept_margin_in_all_splits"] = all(directions) if None not in directions else None
        splits.append(result)
    return dict(answers=summary,pairs=splits)

def replication_checks(data):
    """Report each of the 306 original slots separately for each applicable replication."""
    from study import key
    original = {key(p):p for p in data["decisions"]}
    for report in data["series"]:
        if report["study"] not in ("temporal","remaining","replica","full"):
            continue
        measured = {key(p):p for p in report["pairs"]}
        must(set(measured) <= set(original) and len(measured)==len(report["pairs"]), "Unmatched replica")
        cases = {c["case"] for c in report["cells"]}
        for k, row in original.items():
            if k[0] not in cases:
                continue
            check = measured.get(k,{})
            verdict = row["verdict"]
            ratio = check.get("ratio")
            result = "original inconclusive"
            pointwise = None
            if not check:
                result = "not in roster"
            elif not check["n"]:
                result = "excluded replication"
            elif verdict=="excluded":
                result = "excluded original"
            elif verdict=="equivalent":
                lo,hi = check["pointwise"]
                pointwise = lo>=LOW and hi<=HIGH
                result = "inside margins" if LOW <= ratio <= HIGH else "outside margins"
            elif verdict in ("win","loss"):
                lo,hi = check["pointwise"]
                pointwise = lo>HIGH if verdict=="win" else hi<LOW
                if within_direction([ratio],verdict):
                    result = "same margin"
                elif ratio < LOW or ratio > HIGH:
                    result = "opposite margin"
                else:
                    result = "inside margins"
            yield dict(case=k[0],cpus=k[1],target=k[2],rival=k[3],stage=row["stage"],
                       original_series=row["series"],verdict=verdict,original_ratio=row.get("ratio"),
                       study=report["study"],series=report["name"],status=result,n=check.get("n",0),
                       ratio=ratio,pointwise=check.get("pointwise"),interval_kept_margin=pointwise,
                       reason=check.get("reason"),
                       original_reason=row.get("reason"))

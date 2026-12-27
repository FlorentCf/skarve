"""Post-hoc sensitivity checks, never a new decision or a denominator change."""
from __future__ import annotations

from collections import Counter, defaultdict
from itertools import product
from statistics import median

from evidence import must, rows
from inference import HIGH, LOW, PLAN
from study import ROOT
from tradeoffs import skarve


def within_direction(samples,verdict):
    if not samples or verdict not in ("win","loss"):
        return None
    return median(samples)>HIGH if verdict=="win" else median(samples)<LOW


def host_checks(data):
    """Compare complete rosters, including failed and ineligible settings.

    The confirmation has a selected set of cases at one CPU budget only.
    Its answers appear in diagnostics instead of changing this denominator.
    """
    from public_calls import export_rows
    from public_integrity import HASH
    local = [s for s in data["series"] if s["study"] in ("primary", "temporal")]
    remote = [s for s in data["series"] if s["study"] == "full"]
    if not remote or not any("environment" in s for s in remote) or len(local) < 2:
        return []
    samples = local + remote
    must(len({s["name"] for s in samples}) == 4 and len(remote) == 2 and
         {s["study"] for s in local} == {"primary", "temporal"} and len(local) == 2 and
         all("environment" in s for s in remote) and
         all(s["commit"] == data["candidate"] for s in samples), "Incomplete host panel")
    methods = PLAN["targets"] + PLAN["comparators"]
    keys = list(product(PLAN["workloads"], methods))
    expected = {(case, method, cpu) for case, method in keys for cpu in PLAN["cpu_budgets"]}
    settings = defaultdict(Counter)
    outcomes = defaultdict(Counter)
    digests = defaultdict(Counter)
    scheduled = set()
    for s in samples:
        n = PLAN["repetitions"] if s["study"] == "primary" else 13
        roster = {(c["case"], c["engine"], c["cpus"]) for c in s["cells"]}
        must(len(s["cells"]) == len(roster) and roster == expected, "Unmatched host roster")
        for c in s["cells"]:
            key = c["case"], c["engine"]
            must(c["planned"] == n, "Unexpected host panel size")
            settings[key][c["status"]] += 1
            must(c["eligible"] == (c["status"] == "ok"), "Mislabeled eligibility")
            scheduled.update((s["name"], *key, c["cpus"], i) for i in range(1, n+1))

    def observe(series, case, record, digest):
        i = record["rep"]
        if not i:
            return
        key = case, record["engine"]
        slot = series, *key, record["cpus"], i
        must(slot in scheduled, "Unexpected or duplicated host round")
        scheduled.remove(slot)
        outcomes[key][record["status"]] += 1
        if record["status"] == "ok":
            must(HASH.fullmatch(digest or ""), "Successful call without fingerprint")
            digests[key][digest] += 1

    for s in local:
        for r in rows(ROOT/s["source"]/"trials.jsonl"):
            observe(s["name"], r["workload"], r, (r.get("check") or {}).get("answer_sha256"))
    for r in export_rows(dict(series=remote)):
        observe(r["series"], r["case"], r, r["answer_sha256"])
    must(not scheduled, "Missing host rounds")
    result = []
    for key in keys:
        hashes = digests[key]
        total = outcomes[key].total()
        eligible = set(settings[key]) == {"ok"}
        must(not eligible or hashes.total() == total, "Eligible panel with missing answers")
        stable = len(hashes) == 1 if eligible else None
        result.append(dict(case=key[0], engine=key[1], samples=len(samples), slots=total,
                           successful=hashes.total(), distinct=len(hashes), eligible=eligible,
                           identical=stable, common_sha256=next(iter(hashes)) if stable else None,
                           settings=dict(settings[key]), statuses=dict(outcomes[key]), digests=dict(hashes)))
    return result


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

"""Reconcile loss decisions across workers without combining timing samples."""
from collections import Counter

from review516 import must
from select516 import key, entry


def loss(r):
    return r is not None and r["result"]=="loss"


def compare(rows, family):
    result = {}
    for r in rows:
        k = key(r)
        must(k not in result, "Repeated "+family+" comparison")
        result[k] = r
    return result


def score(layouts,direct,signals,additional,supplemental,jobs):
    """Report one row for each of the 432 initial comparisons, preserving missing observations."""
    runs = {r["study"]:r["source"] for r in jobs}
    split = dict(a="fresh-direct-a",b="fresh-direct-b",c="unseen-check-a",d="unseen-check-b")
    pools = {"main":compare(signals,"main")}
    for label,tag in split.items():
        data = additional if label in ("a","b") else supplemental
        pools[label] = compare([r for r in data if r["run"]==runs[tag]],tag)
        must(len(pools[label])==(24 if label in ("a","b") else 36),"Missing supplemental rows")
    settings = {(r["case"],r["shape"],r["cpus"]):r["selected"] for r in layouts}
    result = []
    for initial in layouts+direct:
        item = entry(initial)
        k = key(item)
        trials = {label:data.pop(k,None) for label,data in pools.items()}
        prior = item["reference"].startswith("rc-")
        same = item["reference"] in ("auto",initial.get("target"))
        confirm = loss(trials["main"])
        both = loss(trials["a"]) and loss(trials["b"])
        family = "baseline" if prior else "matching" if same else "alternative"
        rule = "main + A/B" if confirm and both else "main" if confirm else "A/B" if both else ""
        row = dict(panel=initial["panel"],**item,bands=settings[k[:3]],category=family,
                   initial_run=runs["layout-"+initial["panel"]],
                   initial_change=initial["change_pct"],initial_result=initial["result"],
                   confirmed_by=rule,regression=prior and bool(rule),
                   blocks=(prior or same) and bool(rule))
        for name,t in trials.items():
            for field in ("run","change_pct","result","current_ms","reference_ms","lower","upper"):
                row[name+"_"+field] = t[field] if t else None
        result.append(row)
    must(all(not records for records in pools.values()) and len(result)==432,"Unmatched repeats")
    def count(k):
        return sum(r[k] for r in result)
    totals = Counter(r["method"] for r in result if r["regression"])
    merged = dict(confirmed=sum(bool(r["confirmed_by"]) for r in result),
                  regressions=count("regression"),blocking_comparisons=count("blocks"),
                  direct=totals["direct"],skv=totals["default"],
                  matching=sum(r["blocks"] and r["category"]=="matching" for r in result),
                  alternative=sum(bool(r["confirmed_by"]) and r["category"]=="alternative" for r in result),
                  confirmed_main=sum(r["main_result"]=="loss" for r in result),
                  extra_only=sum(r["confirmed_by"]=="A/B" for r in result),
                  overlap=sum(r["confirmed_by"]=="main + A/B" for r in result))
    must(merged["confirmed"]==merged["confirmed_main"]+merged["extra_only"]==
         merged["regressions"]+merged["matching"]+merged["alternative"],
         "Confirmed comparisons do not reconcile")
    return merged,result

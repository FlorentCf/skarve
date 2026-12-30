"""Reproduce the 61-pair screen, all three panels and the two primary margin families."""
from collections import Counter
from fractions import Fraction
from statistics import median
from unittest.mock import patch

from revision import HERE,PREV,SHA,BASE
from gates import must,rec,read_json
from receipts import DIRECT,GRID,STORES,TAGS_MAIN,followup
from select_retest import selection,layout,targets,grids,store_rows,key,entry
import repeats516 as repeated
from repeats516 import LAUNCHES,PAIRS,LIMIT,recount,inference
import diagnose516


def worker(tag,entries,family):
    """Use the verified original scheduler, never the older records."""
    panel,rel = followup(tag)
    must(read_json(HERE/rel)==entries,"Unregistered repeat "+tag)
    folder = HERE/"grid" if tag in GRID else HERE
    with patch.multiple(repeated,HERE=folder,REPLICATION=GRID,verified=rec.validated,
                        folder_for=lambda study:rec.PUBLIC/study):
        return repeated.worker(tag,entries,family)


def margin(item, workers, family):
    draws,splits = [],[]
    for name,(rows,_,observed) in workers.items():
        row, = (r for r in rows if key(r)==key(item))
        ratios = observed[key(item)]
        must(len(ratios)==LAUNCHES and all(r>0 for r in ratios),"Missing launches")
        value = median(ratios)
        lo,hi = recount.interval(sorted(ratios),family)
        splits.append(dict(worker=name,run=row["run"],current_ms=row["current_ms"],
                     reference_ms=row["reference_ms"],ratio=float(value),lower=float(lo),upper=float(hi),
                     change_pct=float((1/value-1)*100),result=recount.decision(lo,hi),
                     over=sum(r<LIMIT for r in ratios),passes=value>LIMIT))
        draws.extend(ratios)
    must(len(draws)==63 and len({r["run"] for r in splits})==3,"Missing worker")
    draws.sort()
    mid = median(draws)
    lo,hi = recount.interval(draws,family)
    must(inference.bounds(list(map(float,draws)),Fraction(1,20*family))==[float(lo),float(hi)],
         "Independent sign interval disagreement")
    return dict(**item,cleared=lo>LIMIT and all(r["passes"] for r in splits),
                result=recount.decision(lo,hi),ratio=float(mid),lower=float(lo),upper=float(hi),
                change_pct=float((1/mid-1)*100),over=sum(r<LIMIT for r in draws),workers=splits)


def summarize_worker_set(rows,blocks):
    grouped = {run:{key(r) for r in rows if r["run"]==run and r["result"]=="loss"}
               for run in sorted({r["run"] for r in rows})}
    a,b = grouped.values()
    must(len(rows)==48 and len(blocks)==LAUNCHES*48,"Incomplete replication")
    return dict(launches=len(blocks),pairs=len(blocks)*PAIRS,workers=list(map(len,grouped.values())),
                result=dict(Counter(r["result"] for r in rows)),both=len(a&b),one=len(a^b),
                issues=["Both extra workers confirm "+"/".join(map(str,k)) for k in sorted(a&b)])


def samples(layouts,direct):
    inputs = layouts+direct
    lookup = {key(entry(row)):row for row in inputs}
    must(len(lookup)==432,"Incomplete comparison index")
    groups = {panel:selection(panel,inputs) for panel in layout.d.BANDS}
    family = sum(map(len,groups.values()))
    runs = {"fresh-"+panel:worker("fresh-"+panel,items,family) for panel,items in groups.items()}
    for tag in STORES:
        runs[tag] = worker(tag,store_rows(),4)
    for tags,items in zip((DIRECT,GRID),grids(),strict=True):
        for tag in tags:
            runs[tag] = worker(tag,items,24)
    signals,launches,issues = [],[],[]
    for tag in TAGS_MAIN:
        tests,blocks,_ = runs[tag]
        launches.extend(blocks)
        for t in tests:
            before = lookup[key(t)]
            same = t["reference"] in ("auto",before.get("target"))
            prior = t["reference"].startswith("rc-")
            signals.append(dict(**t,initial_ms=before["default_ms"],initial_reference_ms=before["reference_ms"],
                             initial_change=before["change_pct"],initial_result=before["result"],
                             previous=prior,same_layout=same))
            if t["result"]=="loss" and (same or prior):
                issues.append("Repeat loss "+"/".join(map(str,key(t))))
    must(len(signals)==family and len(launches)==LAUNCHES*family and
         sum(r["previous"] for r in signals)==144 and
         sum(r["initial_change"]>5 for r in signals)==sum(r["slower_5"] for r in inputs),
         "Incomplete main repeat")
    summary = dict(signals=family,launches=len(launches),pairs=len(launches)*PAIRS,
                   result=dict(Counter(r["result"] for r in signals)),
                   ranks=[inference.index(LAUNCHES,Fraction(1,20*n)) for n in (1,family)],
                   over_5=sum(r["slower_5"] for r in signals),issues=issues,
                   selected_by_panel={k:len(v) for k,v in groups.items()})
    for k in ("rc-skv","rc-direct"):
        rows = [r for r in signals if r["reference"]==k]
        must(len(rows)==72,"Incomplete version comparisons")
        summary[k] = dict(result=dict(Counter(r["result"] for r in rows)),
                    median_change=median(r["change_pct"] for r in rows),
                    excludes_5=sum(r["lower"]>LIMIT for r in rows))
    supplements = {key:([r for tag in tags for r in runs[tag][0]],[r for tag in tags for r in runs[tag][1]])
                   for key,tags in (("stores",STORES),("direct",DIRECT),("grid",GRID))}
    summary["supplemental"] = dict(contrasts=108,launches=108*LAUNCHES,pairs=108*LAUNCHES*PAIRS)
    must(len(supplements["stores"][0])==12,"Missing supplemental store controls")
    stores = repeated.primary(runs)
    for item,actual in zip(store_rows(),stores["rows"],strict=True):
        wanted = margin(item,{t:runs[t] for t in ("fresh-belgium",*STORES)},4)
        must(actual==dict(wanted,primary=actual["primary"]),"Brussels implementation disagreement")
    checks = []
    for item in targets():
        pair = DIRECT if item["method"]=="direct" else GRID
        checks.append(margin(item,{t:runs[t] for t in ("fresh-unseen",*pair)},8))
    must(checks and [key(r) for r in checks]==[key(r) for r in read_json(HERE/"targets.json")],
         "Missing release target")
    prior_losses = dict(rows=checks,n=63,rank=inference.index(63,Fraction(1,160)),
            cleared=sum(r["cleared"] for r in checks),issues=[
                "Prior margin unresolved on "+"/".join(map(str,key(r))) for r in checks if not r["cleared"]])
    screens = {k:summarize_worker_set(*supplements[k]) for k in ("direct","grid")}
    return summary,signals,launches,supplements,stores,prior_losses,screens


def ledger(layouts,direct,signals,supplements,jobs):
    """Count a comparison only once, including losses on both extra workers."""
    from losses516 import compare,loss
    runs = {r["study"]:r["source"] for r in jobs}
    pools = {"main":compare(signals,"main")}
    for label,reads,stores in zip(("a","b"),DIRECT,GRID,strict=True):
        more = [t for name in ("direct","grid") for t in supplements[name][0]
                if t["run"] in (runs[reads],runs[stores])]
        pools[label] = compare(more,label)
        must(len(pools[label])==48,"Missing extra settings")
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
        category = "baseline" if prior else "matching" if same else "alternative"
        rule = "main + A/B" if confirm and both else "main" if confirm else "A/B" if both else ""
        if prior or initial["slower_5"]:
            must(trials["main"] is not None,"Missing scheduled follow-up")
        must(all((trials[v] is not None)==(prior and initial["panel"]=="unseen") for v in ("a","b")),
             "Unexpected extra pair")
        row = dict(panel=initial["panel"],**item,bands=settings[k[:3]],category=category,
                   initial_run=runs["layout-"+initial["panel"]],initial_change=initial["change_pct"],
                   initial_result=initial["result"],confirmed_by=rule,regression=prior and bool(rule),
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


def counters(blocks):
    grouped = {}
    for t in blocks:
        grouped.setdefault((t["run"],*key(t)),[]).append(t)
    rows = []
    for group in grouped.values():
        must([t["launch"] for t in group]==list(range(LAUNCHES)),"Missing launch counter")
        row = {k:group[0][k] for k in ("panel","case","shape","cpus","method","reference","run")}
        for side in ("current","reference"):
            for name in ("ms","cpu_ms","logical_read","physical_read"):
                field = side+"_"+name
                row[field] = median(t[field] for t in group)
        rows.append(row)
    return rows

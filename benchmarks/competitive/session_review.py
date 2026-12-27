"""Verify whole sessions and derive finite cost curves without extrapolation."""
from __future__ import annotations

from collections import defaultdict
from itertools import groupby
import math
import re
from statistics import median

from agreement import CASES, MANIFEST, ROOT, finite_number
from evidence import contrast, must, read_json, rows, summarize, validate
from inference import bounds
from sessions import COG_SHA, DESIGNS, HORIZON, POP, PREPARED, SETTINGS, TO_COG


def check_cost(r,horizon=HORIZON):
    if r.get("status") != "ok":
        return
    name = r["workload"]
    n = horizon[name]
    seq = r["query_ms"]
    must(len(seq) == n and all(finite_number(value) and value > 0 for value in seq), "Invalid call clock")
    must(r["open_inputs_after"] == 0, "Session retained a file")
    groups = n // CASES[name]["count"] if name == "visit" else n
    check = r["check"]
    must(check["groups"] == groups and check["checked"] == groups*CASES[name]["count"]
         and 1 <= check["different_answers"] <= groups, "Missing query evidence")
    prep = r["preparation"]
    if r["engine"] in PREPARED:
        must(prep and all(finite_number(prep[key]) and prep[key] > 0 for key in ("bytes","ms","verification_ms"))
             and re.fullmatch("[0-9a-f]{64}", prep["sha256"]), "Missing build receipt")
        if r["engine"] == "prefix-map":
            must(re.fullmatch("[0-9a-f]{64}", prep["metadata_sha256"]), "Missing metadata digest")
        if r["engine"] in TO_COG:
            must(prep["sha256"]==COG_SHA,"Different COG contents")
    else:
        must(prep is None, "Unexpected build cost on direct query")
    total = math.fsum([prep["ms"] if prep else 0, *seq])
    must(total == r["ms"] == r["time_ms"], "Unreconciled session clock")


def trajectory(record):
    b = record.get("preparation")
    queries = record["query_ms"]
    return [math.fsum([b["ms"] if b else 0, *queries[:i+1]]) for i in range(len(queries))]


def design(meta):
    tag=meta["design"]
    must(tag in DESIGNS,"Unknown session design")
    horizon,engines,cpus=DESIGNS[tag]
    source=COG_SHA if tag=="repeat-owned" else MANIFEST["rasters"][POP]["sha256"]
    must(meta["category"] == "sessions" and meta["boundary"] == "reuse" and meta["stage"] == "secondary"
         and meta["engines"] == engines and meta["horizon"] == horizon and meta["cases"] == list(horizon)
         and meta["cpus"] == cpus and meta["cache_mib"] == 128 and meta["source"]==source
         and meta["conversion"]==(SETTINGS if tag=="repeat-tiles" else None),"Unexpected session protocol")
    return horizon,engines


def eligible_sessions(folder, meta):
    validate(meta)
    horizon,engines=design(meta)
    batches = defaultdict(list)
    for r in rows(folder/"trials.jsonl"):
        key = r["workload"],r["cpus"],r["engine"]
        must(key[0] in horizon and key[1] in meta["cpus"] and key[2] in engines, "Unexpected session")
        check_cost(r,horizon)
        batches[key].append(r)

    for name, length in horizon.items():
        for cpu in meta["cpus"]:
            results, ledger = {}, {}
            for engine in engines:
                data = batches[name,cpu,engine]
                cell, ts = summarize(folder.name, meta, name, cpu, engine, data)
                cell["calls"] = length
                if meta["design"]=="repeat-owned":
                    cell["raster"]="pop-cog.tif"
                must(cell["index"]==(engine in PREPARED),"Incorrect session preparation label")
                cell["zones"] = length if name == "visit" else length*CASES[name]["count"]
                if cell.get("ms"):
                    cell.update(throughput=cell["zones"]*1000/cell["ms"], slots=cell["zones"])
                if ts:
                    trials = {r["rep"]:r for r in data if r["rep"]}
                    ledger[engine] = [trajectory(trials[i]) for i in range(1,meta["pairs"]+1)]
                    builds = [r["preparation"] for r in trials.values()]
                    if engine in PREPARED:
                        cell.update(build_ms=median(x["ms"] for x in builds),
                                    verification_ms=median(x["verification_ms"] for x in builds),
                                    built_bytes=median(x["bytes"] for x in builds))
                    cell["first_total_ms"] = median(curve[0] for curve in ledger[engine])
                results[engine] = cell, ts
            yield name, cpu, results, ledger


def analyze_sessions(folder, meta):
    cells, pairs = [], []
    for _, _, group, _ in eligible_sessions(folder, meta):
        cells.extend(c for c, _ in group.values())
        targets = [name for name in group if name.startswith("skarve")]
        for i,target in enumerate(targets):
            alternatives = [name for name in group if name not in targets]+targets[:i]
            for rival in alternatives:
                pairs.append(contrast(group[target], group[rival], meta["stage"]))
    return dict(name=folder.name, commit=meta["commit"], cells=cells, pairs=pairs, costs=[], confirmation=[])


def crossings(cheaper):
    """1-based first crossing and first cheaper prefix with no later reversal."""
    first = next((i for i, yes in enumerate(cheaper,1) if yes), None)
    if not cheaper or not cheaper[-1]:
        return first, None
    last_miss = max((i for i, yes in enumerate(cheaper,1) if not yes), default=0)
    return first, last_miss+1


def compare(target, rival):
    must(len(target) == len(rival) and target and len({len(a) for a in target+rival}) == 1 and target[0],
         "Unmatched sessions")
    recs = []
    for i, (left,right) in enumerate(zip(zip(*target),zip(*rival)), 1):
        ratios = [b/a for a,b in zip(left,right)]
        recs.append(dict(calls=i, target_ms=median(left), rival_ms=median(right),
                         n=len(ratios), cheaper=sum(r > 1 for r in ratios),
                         ratio=median(ratios), pointwise=bounds(ratios)))
    first, sustained = crossings([c["ratio"] > 1 for c in recs])
    return [dict(c, first=first, sustained=sustained) for c in recs]


def curves(folder, meta):
    for name, cpu, _, ledger in eligible_sessions(folder, meta):
        direct = {e:v for e,v in ledger.items() if e != "skarve" and e not in PREPARED}
        best = min(direct, key=lambda e:median(a[-1] for a in direct[e]), default=None)
        for target in ("skarve-skv","prefix-map",*TO_COG):
            if target not in ledger:
                continue
            choices = {k:v for k,v in ledger.items() if k != target}
            if direct:
                # Best single rival over the full prefix, with retrospective
                # selection in each round. No switching within the prefix.
                choices["best-per-round"] = [[min(vals) for vals in zip(*seq)] for seq in zip(*direct.values())]
            external={k:v for k,v in ledger.items() if not k.startswith("skarve") and k!=target}
            if external:
                # Include alternatives with their actual conversion or build.
                choices["best-paid-per-round"] = [[min(vals) for vals in zip(*seq)] for seq in zip(*external.values())]
            for rival, other in choices.items():
                for rec in compare(ledger[target], other):
                    yield dict(series=folder.name, case=name, cpus=cpu, target=target, rival=rival,
                               horizon=meta["horizon"][name], best_direct=best, **rec)


def recorded_prefixes(data):
    for report in data["series"]:
        tag=report["study"]
        if tag in DESIGNS:
            folder=ROOT/report["source"]
            meta=read_json(folder/"host.json")
            must(report["name"]==meta["design"]==tag,"Mismatched session records")
            yield from curves(folder,meta)


def chart_groups(prefixes):
    """Pack each full trajectory once. Hindsight choices can depend on the target."""
    seen = set()
    def key(r):
        return (r["series"],r["case"],r["cpus"],r["target"],r["rival"])
    batches = {}
    for pair,values in groupby(prefixes,key):
        tag,case,cpus,target,rival = pair
        rows = list(values)
        first = rows[0]
        horizon = first["horizon"]
        must(pair not in seen and len(rows)==horizon and [r["calls"] for r in rows]==list(range(1,horizon+1)),
             "Incomplete or repeated session trajectory")
        seen.add(pair)
        common = ("series","case","cpus","n","horizon","best_direct")
        batch = batches.setdefault(pair[:3],dict(totals={},plans={},**{k:first[k] for k in common}))
        must(all(all(r[k]==batch[k] for k in common) and r["first"]==first["first"]
                 and r["sustained"]==first["sustained"] and r["pointwise"] for r in rows),
             "Mismatched session trajectory")
        total_id = rival+"@"+target if rival=="best-paid-per-round" else rival
        for field,engine in (("target_ms",target),("rival_ms",total_id)):
            totals = [r[field] for r in rows]
            must(batch["totals"].setdefault(engine,totals)==totals,"Different totals for the same reader")
        batch["plans"].setdefault(target,{})[rival] = dict(
            total=total_id,first=first["first"],sustained=first["sustained"],
            ratio=[r["ratio"] for r in rows],cheaper=[r["cheaper"] for r in rows],
            lo=[r["pointwise"][0] for r in rows],hi=[r["pointwise"][1] for r in rows])
    return list(batches.values())

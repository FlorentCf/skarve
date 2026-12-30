"""Follow-up uses launches as units. Retain the original estimates and every fresh block."""
from collections import Counter, defaultdict
from fractions import Fraction
import json
import random
from statistics import median

from candidate060 import BASE, HERE, SHA
from controls060 import must, read_json, rec
from review060 import load
from layout_score060 import RECIPES, c, d, pairs, inference, recount, LIMIT
from replicate060 import LAUNCHES, PAIRS
from signals060 import selected


def plan(panel,entries,tracked):
    """Independently reconstruct the build roster and order for the selected settings."""
    for cpu in d.cpu_order(panel):
        seen = set()
        for case in d.BANDS[panel]:
            file = tracked[case]["source"]
            if file in seen:
                continue
            seen.add(file)
            methods = {r[key] for r in entries if r["cpus"]==cpu and tracked[r["case"]]["source"]==file
                       for key in ("method","reference")}
            for rep in range(1,4):
                order = [k for k in RECIPES if k in methods]
                random.Random(f"{c.SEED}/builds/{panel}/{file}/{cpu}/{rep}").shuffle(order)
                for pos,key in enumerate(order):
                    yield file,cpu,rep,pos,key


def schedule(panel,entries):
    """Alternate launch order. Later shuffle draws are independent of launch order."""
    for cpu in d.cpu_order(panel):
        for launch in range(LAUNCHES):
            indices = [i for i,r in enumerate(entries) if r["cpus"]==cpu]
            random.Random(f"{c.SEED}/{panel}/fresh/{launch}/{cpu}/order").shuffle(indices)
            for i in indices:
                e = entries[i]
                stage = f"{c.SEED}/{panel}/fresh/{launch}/{i}"
                label = e["case"]+"-"+e["shape"]
                seed = f"{pairs.run.REG['seed']}/{label}/warm-files/{cpu}/{stage}"
                warm = [e["method"],e["reference"]][::(-1 if (launch+i)%2 else 1)]
                original = list(warm)
                random.Random(seed+"/0").shuffle(original)
                for rep in range(PAIRS+1):
                    order = list(original)
                    random.Random(seed+"/"+str(rep)).shuffle(order)
                    must(rep or order==warm,"Unbalanced warm-up order")
                    for pos,key in enumerate(order):
                        yield i,launch,label,cpu,stage,rep,pos,key


def inspect(panel, entries):
    name = "signals-"+panel+".json"
    tag = "fresh-"+panel
    meta,raw = load(tag)
    first = read_json(rec.PUBLIC/("layout-"+panel)/"probes.json")
    must(entries==read_json(HERE/name)==raw["entries"] and raw["panel"]==panel
         and (raw["launches"],raw["pairs"])==(LAUNCHES,PAIRS)==(21,9)
         and raw["dimensions"]==first["dimensions"] and raw["files"]==first["files"]
         and set(raw["release_files"])=={"layout060.py","candidate060.py","replicate060.py",name},
         "Changed signal selection, order or code")
    for case,src in first["sources"].items():
        now = raw["sources"][case]
        must(now==dict(src,zones=now["zones"]), "Changed grid or answer")
    original = {(r["source"],r["cpus"],r["rep"],r["key"]):r for r in first["builds"]}
    hashes = {r["sha256"] for r in first["builds"]}
    for expected,r in zip(plan(panel,entries,raw["sources"]),raw["builds"],strict=True):
        file,cpu,rep,pos,k = expected
        before = original[file,cpu,rep,k]
        must((r["source"],r["cpus"],r["rep"],r["order"],r["key"])==expected and r["ms"]>0
             and r["sha256"] not in hashes and all(before[key]==r[key] for key in
             ("bytes","actual","fields","options","status")), "Changed repeat layout")
        hashes.add(r["sha256"])
    old = {(r["workload"],r["cpus"],r["engine"]):r["check"] for r in first["trials"]}
    times = defaultdict(dict)
    for expected,r in zip(schedule(panel,entries),raw["trials"],strict=True):
        i,launch,label,cpu,stage,rep,pos,key = expected
        must((r["idx"],r["launch"],r["workload"],r["cpus"],r["stage"],r["rep"],r["order"],r["engine"])==
             expected and r["planned"]==PAIRS and r["boundary"]=="warm-files" and r["ok"] and
             r["status"]=="ok" and r["open_inputs_after"]==0 and 0<r["ms"]==r["time_ms"]
             and r["assigned_cpus"]==list(range(cpu)) and r["observed_cpus"] and
             set(r["observed_cpus"])<=set(range(cpu)) and
             r["mapped"]==(BASE if key.startswith("rc-") else SHA), "Changed repeat schedule or binary")
        must(r["check"]["valid"] and r["check"]["mismatches"]==r["check"]["null_mismatches"]==0 and
             all(r["check"][k]==old[label,cpu,key][k] for k in ("answer_sha256","slots")),
             "Changed repeat answer")
        if rep:
            times[i,launch,rep][key] = r["ms"]
    return times,meta["run"]


def followup(panel, entries, family):
    times,run = inspect(panel,entries)
    rows,blocks = [],[]
    for idx,entry in enumerate(entries):
        method,ref = entry["method"],entry["reference"]
        ratios = []
        current,opponent = [],[]
        for launch in range(LAUNCHES):
            trials = [times[idx,launch,rep] for rep in range(1,PAIRS+1)]
            a,b = [[t[k] for t in trials] for k in (method,ref)]
            value = median(Fraction(str(y))/Fraction(str(x)) for x,y in zip(a,b,strict=True))
            ratios.append(value)
            current.append(median(a))
            opponent.append(median(b))
            blocks.append(dict(panel=panel,**entry,run=run,launch=launch,first=ref if (launch+idx)%2 else method,
                               current_ms=current[-1],reference_ms=opponent[-1],ratio=float(value)))
        ordered = sorted(ratios)
        mid = median(ordered)
        lo,hi = recount.interval(ordered,family)
        low,high = recount.interval(ordered,1)
        must(inference.bounds(list(map(float,ordered)),Fraction(1,20*family))==[float(lo),float(hi)],
             "Launch interval disagreement")
        # Order cuts are descriptive. Keep all 21 launches together for inference.
        def change(parity):
            subset = [v for i,v in enumerate(ratios) if (i+idx)%2==parity]
            return float((1/median(subset)-1)*100)
        rows.append(dict(panel=panel,**entry,run=run,current_ms=median(current),reference_ms=median(opponent),
                         current_first_pct=change(0),reference_first_pct=change(1),
                         ratio=float(mid),change_pct=float((1/mid-1)*100),lower=float(lo),upper=float(hi),
                         point_lower=float(low),point_upper=float(high),point_result=recount.decision(low,high),
                         result=recount.decision(lo,hi),slower_5=mid<LIMIT,
                         launches_over_5=sum(v<LIMIT for v in ratios)))
    return rows,blocks


def score(layouts, direct):
    initial = {}
    selections = {}
    for panel in d.BANDS:
        selection = selections[panel] = []
        for r in layouts+direct:
            if r["panel"]==panel and r["slower_5"]:
                key = dict(case=r["case"],shape=r["shape"],cpus=r["cpus"],
                           method="default" if "reference" in r else "direct",
                           reference=r.get("reference","rc-direct"))
                initial[panel,*key.values()] = r
                selection.append(key)
        must(read_json(HERE/("signals-"+panel+".json"))==selection, "Unexpected selection "+panel)
    family = len(initial)
    rows,blocks,findings = [],[],[]
    for panel,entries in selections.items():
        if not entries:
            continue
        tests,launches = followup(panel,entries,family)
        blocks.extend(launches)
        for t in tests:
            key = tuple(t[k] for k in ("panel","case","shape","cpus","method","reference"))
            before = initial[key]
            same = t["reference"] in ("auto",before.get("target"))
            previous = t["reference"].startswith("rc-")
            rows.append(dict(**t,initial_ms=before["default_ms"],initial_reference_ms=before["reference_ms"],
                             initial_change=before["change_pct"],initial_result=before["result"],
                             previous=previous,same_layout=same))
            if t["result"]=="loss" and (same or previous):
                findings.append("Repeat loss "+"/".join(map(str,key)))
    must(len(rows)==family and len(blocks)==LAUNCHES*family, "Missing repeat")
    summary = dict(signals=family,launches=len(blocks),pairs=len(blocks)*PAIRS,
                   result=dict(Counter(r["result"] for r in rows)),
                   ranks=[inference.index(LAUNCHES,Fraction(1,20*n)) for n in (1,family)],
                   over_5=sum(r["slower_5"] for r in rows),issues=findings)
    return summary,rows,blocks


if __name__=="__main__":
    import sys
    for p in sys.argv[1:]:
        group = selected(p)
        print(p, "launch medians only, final simultaneous bounds await the complete roster")
        for r in followup(p,group,1)[0]:
            print(r["case"],r["shape"],r["cpus"],r["reference"],round(r["change_pct"],3),
                  r["launches_over_5"],r["point_result"])

"""Fresh-process selection, three-worker release rule and within-worker timing records."""
from collections import Counter, defaultdict
from fractions import Fraction
from hashlib import sha256
from statistics import median
from unittest.mock import patch

from candidate516 import BASE, HERE, OLD, ROOT, SHA
from review516 import rec, read_json, must
from select516 import selection, entry, key, PRIMARY, REPLICAS, STORES, store_rows
from provenance516 import REPLICATION,verified,folder_for
import fresh_score as f
from fresh_score import LAUNCHES, PAIRS, LIMIT, d, inference, recount


DIRECT = ("fresh-direct-a","fresh-direct-b")


def worker(tag,entries,family):
    """Reuse the original independent schedule and all file, clock and answer checks."""
    extra = tag in REPLICAS
    panel = "belgium" if extra else "unseen" if tag in DIRECT or tag in REPLICATION else tag[6:]
    folder = HERE/"stores" if extra else HERE/"direct" if tag in DIRECT else HERE
    observed = {}
    resources = defaultdict(list)

    def load(label):
        must(label=="fresh-"+panel,"Wrong follow-up")
        meta = verified(tag)
        raw = read_json(folder_for(tag)/"probes.json")
        must(raw["sha"]==SHA and raw["base"]==BASE and raw["seed"]==rec.contract.SEED and
             raw["binaries"]=={SHA:meta["binaries"]["libraster_engine.so"],
                               BASE:meta["binaries"]["previous.so"]},"Wrong repeat target")
        for group,location in [("release_files",OLD),("files",ROOT/"v06")]:
            for name,digest in raw[group].items():
                directory = folder if name=="signals-"+panel+".json" else location
                path = (directory/name).resolve()
                must(path.is_relative_to(ROOT) and sha256(path.read_bytes()).hexdigest()==digest,
                     "Changed driver or selection "+name)
        for t in raw["trials"]:
            if t["rep"]:
                resources[t["idx"],t["launch"],t["engine"]].append(t)
        return meta,raw

    inspect = f.inspect
    def capture(p,items):
        times,run = inspect(p,items)
        for i,item in enumerate(items):
            ratios = []
            for n in range(LAUNCHES):
                pairs = [times[i,n,k] for k in range(1,PAIRS+1)]
                ratios.append(median(Fraction(str(r[item["reference"]]))/
                                     Fraction(str(r[item["method"]])) for r in pairs))
            observed[key(item)] = ratios
        return times,run

    with patch.multiple(f,HERE=folder,load=load,inspect=capture):
        rows,blocks = f.followup(panel,entries,family)
    for idx,row in enumerate(rows):
        ratios = observed[key(row)]
        must(len(ratios)==21 and float(median(ratios))==row["ratio"],"Changed launch estimate")
        for launch,b in enumerate(block for block in blocks if key(block)==key(row)):
            must(b["launch"]==launch and float(ratios[launch])==b["ratio"],"Changed launch record")
            for side,name in (("current","method"),("reference","reference")):
                trials = resources.pop((idx,launch,row[name]))
                must(len(trials)==PAIRS and median(t["ms"] for t in trials)==b[side+"_ms"],
                     "Incomplete process counters")
                for k in ("cpu_ms","logical_read","physical_read"):
                    must(all(t[k]>=0 for t in trials),"Invalid process counters")
                    b[side+"_"+k] = median(t[k] for t in trials)
    must(not resources,"Unreported process counters")
    return rows,blocks,observed


def primary(measurements):
    """Exact order statistics on ratios, with a second per-worker median requirement."""
    result = []
    issues = []
    for item in store_rows():
        samples = []
        splits = []
        for tag in ("fresh-belgium",*REPLICAS):
            rows,blocks,observed = measurements[tag]
            row, = (r for r in rows if key(r)==key(item))
            values = observed[key(item)]
            must(len(values)==LAUNCHES and all(r>0 for r in values),"Missing primary launches")
            mid = median(values)
            lo,hi = recount.interval(sorted(values),4)
            splits.append(dict(worker=tag,run=row["run"],current_ms=row["current_ms"],
                         reference_ms=row["reference_ms"],ratio=float(mid),lower=float(lo),upper=float(hi),
                         change_pct=float((1/mid-1)*100),result=recount.decision(lo,hi),
                         over=sum(r<LIMIT for r in values),passes=mid>LIMIT))
            samples.extend(values)
        must(len(samples)==63 and len({r["run"] for r in splits})==3,"Missing worker")
        samples.sort()
        mid = median(samples)
        lo,hi = recount.interval(samples,4)
        must(inference.bounds(list(map(float,samples)),Fraction(1,80))==[float(lo),float(hi)],
             "Primary interval disagreement")
        designated = (item["shape"],item["cpus"]) in PRIMARY
        clear = lo>LIMIT and all(r["passes"] for r in splits)
        name = f'{item["shape"]} {item["cpus"]}c'
        if designated and not clear:
            issues.append("Brussels 5% margin unresolved on "+name)
        if not designated and hi<LIMIT:
            issues.append("Brussels all-band regression on "+name)
        result.append(dict(**item,primary=designated,cleared=clear,result=recount.decision(lo,hi),
                           ratio=float(mid),lower=float(lo),upper=float(hi),
                           change_pct=float((1/mid-1)*100),over=sum(r<LIMIT for r in samples),
                           workers=splits))
    return dict(rows=result,cleared=sum(t["primary"] and t["cleared"] for t in result),
                n=63,rank=inference.index(63,Fraction(1,80)),issues=issues)


def score(layouts,direct):
    inputs = layouts+direct
    lookup = {key(entry(row)):row for row in inputs}
    must(len(lookup)==432,"Incomplete comparison index")
    groups = {panel:selection(panel,inputs) for panel in d.BANDS}
    family = sum(map(len,groups.values()))
    runs = {"fresh-"+panel:worker("fresh-"+panel,items,family) for panel,items in groups.items()}
    for tag in REPLICAS:
        runs[tag] = worker(tag,store_rows(),4)
    rows,blocks,extra,extra_blocks,issues = [],[],[],[],[]
    for tag,(tests,launches,_) in runs.items():
        if tag in REPLICAS:
            extra.extend(tests)
            extra_blocks.extend(launches)
            continue
        blocks.extend(launches)
        for t in tests:
            before = lookup[key(t)]
            same = t["reference"] in ("auto",before.get("target"))
            previous = t["reference"].startswith("rc-")
            rows.append(dict(**t,initial_ms=before["default_ms"],initial_reference_ms=before["reference_ms"],
                             initial_change=before["change_pct"],initial_result=before["result"],
                             previous=previous,same_layout=same))
            if t["result"]=="loss" and (same or previous):
                issues.append("Repeat loss "+"/".join(map(str,key(t))))
    must(len(rows)==family and len(extra)==12 and len(blocks)==LAUNCHES*family and
         len(extra_blocks)==LAUNCHES*12 and sum(r["reference"]=="rc-skv" for r in rows)==72 and
         sum(r["initial_change"]>5 for r in rows)==sum(r["slower_5"] for r in inputs),"Incomplete repeat")
    summary = dict(signals=family,launches=len(blocks),pairs=len(blocks)*PAIRS,
                   result=dict(Counter(r["result"] for r in rows)),
                   ranks=[inference.index(LAUNCHES,Fraction(1,20*n)) for n in (1,family)],
                   over_5=sum(r["slower_5"] for r in rows),issues=issues,
                   selected_by_panel={k:len(v) for k,v in groups.items()},
                   supplemental=dict(contrasts=len(extra),launches=len(extra_blocks),pairs=len(extra_blocks)*PAIRS))
    return summary,rows,blocks,extra,extra_blocks,primary(runs)

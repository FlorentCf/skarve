"""Verify the repeated 72 settings, and recompute every ratio from same-VM matched rounds."""
from collections import Counter, defaultdict
from fractions import Fraction
import json
import math
import random
import re
from statistics import median

from candidate060 import BASE, HERE, RC, ROOT, SHA
from controls060 import must, read_json, rec
from review060 import automatic, load
from layout060 import METHODS, RECIPES, ROUNDS, c, d, pairs, recipes
import inference
import recount

rec.contract.BASE = RC
BUDGET = 72 * (len(RECIPES)-1)
LIMIT = Fraction(20,21)
UPPER = 1/LIMIT


def build_audit(panel, raw, old):
    """Match the exact schedule, plus every physical layout to an independent explicit build."""
    rows = iter(raw["builds"])
    result, hashes = {}, set()
    for cpu in d.cpu_order(panel):
        sources = {}
        for case in d.BANDS[panel]:
            meta = raw["sources"][case]
            file, n = meta["source"], meta["bands"]
            w,h = raw["dimensions"][case]
            want = old["sources"][case]
            must(meta==dict(want,zones=meta["zones"]) and re.fullmatch("[0-9a-f]{64}",meta["zones"])
                 and w>0 and h>0, "Different zones, raster or answers")
            if file in sources:
                must((n, w, h, meta["dtype"])==sources[file], "Inconsistent source dimensions")
                continue
            sources[file] = (n, w, h, meta["dtype"])
            opts = recipes(panel,n)
            samples = defaultdict(list)
            for rep in range(1,4):
                order = list(RECIPES)
                random.Random(f"{c.SEED}/builds/{panel}/{file}/{cpu}/{rep}").shuffle(order)
                for pos, k in enumerate(order):
                    r = next(rows)
                    must((r["source"],r["cpus"],r["key"],r["rep"],r["order"],r["options"])==
                         (file,cpu,k,rep,pos,opts[k]) and r["status"]=="ok", "Missing or shuffled build")
                    edge,pred = automatic(w,h,n,meta["dtype"],old=(k=="rc-skv"))
                    edge, pred = opts[k].get("chunk_edge",edge), opts[k].get("predictor",pred)
                    if pred=="auto":
                        pred = automatic(w,h,n,meta["dtype"])[1]
                    layout = dict(chunk_edge=edge, predictor=pred, payload_layout="band",
                                  band_group=4, codec="deflate", summaries_available=True)
                    fields = r["fields"]
                    count = math.ceil(w/edge)*math.ceil(h/edge)*n
                    must(r["actual"]==layout and r["bytes"]==fields["byte_length"]
                         and fields["bands"]==n and fields["leaf_chunks"]==fields["physical_payloads"]==count
                         and r["ms"]>0 and r["sha256"] not in hashes and re.fullmatch("[a-f0-9]{64}",r["sha256"]),
                         "Wrong physical recipe or reused file")
                    hashes.add(r["sha256"])
                    samples[k].append(r)
            for k, records in samples.items():
                ref = records[-1]
                layout = ref["actual"]
                explicit = ("band" if layout["predictor"]=="none" else "delta")+str(layout["chunk_edge"])
                reference = samples[explicit][-1]
                prior = [r for r in old["builds"] if r["source"]==file and
                         r["key"]==explicit and r["cpus"]==cpu]
                must(len(prior)==3 and all(r["fields"]==reference["fields"] and r["actual"]==reference["actual"]
                     and r["bytes"]==reference["bytes"] for r in records+prior), "Physical layout mismatch")
                result[file,cpu,k] = dict(panel=panel, source=file, cpus=cpu, method=k, explicit=explicit,
                    width=w,height=h,bands=n,dtype=meta["dtype"],edge=layout["chunk_edge"],
                    predictor=layout["predictor"], file_bytes=ref["bytes"], payload=ref["fields"]["encoded_payload_bytes"],
                    chunks=ref["fields"]["leaf_chunks"], logical=ref["fields"]["logical_digest"],
                    build_ms=median(r["ms"] for r in records), samples_ms=[r["ms"] for r in records],
                    read_file=ref["sha256"])
    must(next(rows,None) is None and len(hashes)==3*len(result),"Extra conversion")
    return result


def compare(left, right, family):
    must(len(left)==len(right)==ROUNDS, "Missing repeated measurements")
    ordered = sorted(Fraction(str(b))/Fraction(str(a)) for a,b in zip(left,right,strict=True))
    mid = median(ordered)
    lo, hi = recount.interval(ordered,family)
    low, high = recount.interval(ordered,1)
    must(inference.bounds(list(map(float,ordered)),Fraction(1,20*family))==[float(lo),float(hi)],
         "Sign rank disagreement")
    return dict(default_ms=median(left), reference_ms=median(right), ratio=float(mid),
                change_pct=float((1/mid-1)*100), lower=float(lo), upper=float(hi),
                point_lower=float(low), point_upper=float(high), slower_5=mid<LIMIT,
                excludes_5=lo>LIMIT, point_result=recount.decision(low,high), result=recount.decision(lo,hi))


def panel_score(panel):
    meta, raw = load("layout-"+panel)
    old = read_json(ROOT/"v06/public"/("next-"+panel)/"probes.json")
    must(raw["panel"]==panel and set(raw["sources"])==set(raw["dimensions"])==set(d.BANDS[panel]) and
         raw["files"]==old["files"] and set(raw["release_files"])=={"layout060.py","candidate060.py"},
         "Unexpected layout study")
    builds = build_audit(panel,raw,old)
    trials = iter(raw["trials"])
    archive = defaultdict(set)
    for row in old["trials"]:
        if row["engine"] in ("auto","direct","delta128","band256"):
            archive[row["workload"]].add(row["check"]["answer_sha256"])
    seen = fields = 0
    worst = 0
    cells, direct = [], []
    for cpu in d.cpu_order(panel):
        for case in d.BANDS[panel]:
            src = raw["sources"][case]
            file = src["source"]
            default = builds[file,cpu,"default"]
            for shape in d.shapes(panel):
                label = d.label(panel,case,shape)
                selected = c.select(src["bands"],shape)
                seed = f"{pairs.run.REG['seed']}/{label}/warm-files/{cpu}/{d.series(panel)}"
                slots = src["count"]*len(selected)*len(src["fields"])
                times = defaultdict(list)
                for rep in range(ROUNDS+1):
                    order = list(METHODS)
                    random.Random(f"{seed}/{rep}").shuffle(order)
                    for pos,method in enumerate(order):
                        r = next(trials)
                        seen += 1
                        must((r["workload"],r["cpus"],r["rep"],r["order"],r["engine"],r["planned"])==
                             (label,cpu,rep,pos,method,ROUNDS) and r["stage"]==d.series(panel) and
                             r["boundary"]=="warm-files" and r["status"]=="ok" and r["ok"] and
                             r["open_inputs_after"]==0 and 0<r["ms"]==r["time_ms"],"Unexpected query")
                        must(r["mapped"]==(BASE if method.startswith("rc-") else SHA) and
                             r["assigned_cpus"]==list(range(cpu)) and r["observed_cpus"] and
                             set(r["observed_cpus"])<=set(range(cpu)), "Mapping or CPU mismatch")
                        answer = r["check"]
                        must(answer["valid"] and answer["slots"]==slots and
                             answer["null_mismatches"]==answer["mismatches"]==0 and
                             archive[label]=={answer["answer_sha256"]}, "Independent or archived answer mismatch")
                        fields += slots
                        worst = max(worst,answer["max_scaled"])
                        if rep:
                            times[method].append(r["time_ms"])
                for key in RECIPES[1:]:
                    ref = builds[file,cpu,key]
                    cells.append(dict(panel=panel,case=case,shape=shape,cpus=cpu,selected=selected,
                        target=default["explicit"],reference=key,default_build_ms=default["build_ms"],
                        reference_build_ms=ref["build_ms"],bytes=default["file_bytes"],
                        reference_bytes=ref["file_bytes"],**compare(times["default"],times[key],BUDGET)))
                direct.append(dict(panel=panel,case=case,shape=shape,cpus=cpu,
                      **compare(times["direct"],times["rc-direct"],72)))
    must(next(trials,None) is None and seen==24*(ROUNDS+1)*len(METHODS), "Extra queries")
    return dict(source=meta["run"],queries=seen,fields=fields,worst=worst,
                cells=cells,builds=list(builds.values()),direct=direct)


def summarize(rows):
    return dict(n=len(rows),median_change=median(r["change_pct"] for r in rows),
                over_5=sum(r["slower_5"] for r in rows),
                excludes_5=sum(r["excludes_5"] for r in rows),
                individual=dict(Counter(r["point_result"] for r in rows)),
                simultaneous=dict(Counter(r["result"] for r in rows)))


def score():
    data = [panel_score(panel) for panel in d.BANDS]
    cells, builds, direct = [[r for group in data for r in group[k]] for k in ("cells","builds","direct")]
    must(len(cells)==BUDGET and len(direct)==72 and len(builds)==84, "Missing stack sample")
    same = [r for r in cells if r["reference"]==r["target"]]
    selected = [r for r in same if r["target"]=="delta128"]
    previous = [r for r in cells if r["reference"]=="rc-skv"]
    require = [r for r in previous if r["target"]=="band256"]
    report = dict(queries=sum(r["queries"] for r in data), fields=sum(r["fields"] for r in data),
                  worst=max(r["worst"] for r in data),conversions=len(builds)*3,
                  ranks=[inference.index(ROUNDS,Fraction(1,20*i)) for i in (1, BUDGET)],
                  chosen=dict(Counter(r["target"] for r in same)), matched=summarize(same),
                  delta128=summarize(selected),old_auto=summarize(previous),byte=summarize(require),
                  direct=summarize(direct),all_fixed=summarize(cells),
                  signal_count=sum(r["slower_5"] for r in cells+direct))
    return report, cells, builds, direct


if __name__=="__main__":
    import sys
    for name in sys.argv[1:]:
        data = panel_score(name)
        print(name,data["queries"],data["fields"],summarize(data["cells"]))
    if len(sys.argv)==1:
        print(json.dumps(score()[0],indent=2))

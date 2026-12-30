"""Independent held-out Direct screens and I/O counts for each worker."""
from collections import defaultdict, Counter
import csv
from statistics import median

from candidate516 import BASE,HERE,OLD,PARENT
from review516 import rec,read_json,must
from repeats516 import DIRECT,worker
from select516 import key,entry


def diagnostics(tag,estimates,folder=rec.PUBLIC):
    """For repeats, give each launch one vote even for costs outside the elapsed-time gate."""
    raw = read_json(folder/tag/"probes.json")
    groups = defaultdict(lambda:defaultdict(lambda:defaultdict(list)))
    for row in raw["trials"]:
        method = row["engine"]
        if not row["rep"] or method not in ("direct","rc-direct"):
            continue
        name,shape = row["workload"].rsplit("-",1)
        records = groups[name,shape,row["cpus"]][row.get("launch",0)][method]
        must(row["rep"]==len(records)+1 and row["cpu_ms"]>0 and row["logical_read"]>0
             and row["physical_read"]>=0,"Missing Direct process counts")
        records.append(row)
    result = []
    for r in estimates:
        ind = (r["case"],r["shape"],r["cpus"])
        blocks = groups.pop(ind)
        repeat = tag.startswith("fresh-")
        n,m = (21,9) if repeat else (1,61)
        must(set(blocks)==set(range(n)) and
             all(set(b)=={"direct","rc-direct"} and all(len(q)==m for q in b.values()) for b in blocks.values()),
             "Missing Direct launch")
        data = dict(worker=tag,case=ind[0],shape=ind[1],cpus=ind[2],run=r["run"],
                    change_pct=r["change_pct"],result=r["result"])
        for method,name in [("direct","current"),("rc-direct","reference")]:
            for field in ("ms","cpu_ms","logical_read","physical_read","rss_mib"):
                value = median(median(t[field] for t in b[method]) for b in blocks.values())
                data[name+"_"+field] = value
        must(data["current_ms"]==r["current_ms"] and data["reference_ms"]==r["reference_ms"],
             "Mismatched reader timing")
        result.append(data)
    must(not groups,"Unreported Direct observations")
    return result


def parent():
    """Verify that the parent used the same reference version, settings and input digests."""
    tag = "layout-unseen"
    prior,first = [read_json(folder/tag/"probes.json") for folder in (OLD/"public",rec.PUBLIC)]
    must(prior["sha"]==PARENT and prior["base"]==first["base"]==BASE and
         prior["binaries"][BASE]==first["binaries"][BASE] and
         all(prior[k]==first[k] for k in ("panel","seed","files","release_files","operators","dimensions")),
         "Incompatible prior study")
    for case,src in prior["sources"].items():
        now = first["sources"][case]
        must(now==dict(src,zones=now["zones"]),"Changed input, geometry or independent reference")
    run, = (r["source"] for r in read_json(OLD/"runs.json") if r["study"]==tag)
    with (OLD/"direct.csv").open(newline="") as src:
        items = [dict(case=r["case"],shape=r["shape"],cpus=int(r["cpus"]),run=run,
                      current_ms=float(r["default_ms"]),reference_ms=float(r["reference_ms"]),
                      result=r["result"],change_pct=float(r["change_pct"])) for r in csv.DictReader(src)
                 if r["panel"]=="unseen"]
    must(len(items)==24,"Missing held-out control")
    return diagnostics(tag,items,OLD/"public")


def score(direct,main):
    original = [row for row in direct if row["panel"]=="unseen"]
    expected = [entry(row) for row in original]
    must(len(expected)==24 and read_json(HERE/"direct/signals-unseen.json")==expected,
         "Incomplete Direct selection")
    run = rec.validated("layout-unseen")["run"]
    observations = diagnostics("layout-unseen",[dict(**r,current_ms=r["default_ms"],run=run) for r in original])
    selected = [r for r in main if r["panel"]=="unseen" and r["method"]=="direct"]
    observations.extend(diagnostics("fresh-unseen",selected))
    results,blocks,losses = [],[],[]
    for tag in DIRECT:
        rows,draws,_ = worker(tag,expected,24)
        results.extend(rows)
        blocks.extend(draws)
        losses.append({key(r) for r in rows if r["result"]=="loss"})
        observations.extend(diagnostics(tag,rows))
    must(len(results)==48 and len(blocks)==1008 and len(observations)==72+len(selected),
         "Incomplete Direct repeats")
    consistent = sorted(losses[0]&losses[1])
    messages = ["Both additional workers confirm "+"/".join(map(str,k)) for k in consistent]
    report = dict(issues=messages,observations=len(observations),launches=len(blocks),pairs=len(blocks)*9,
                  result=dict(Counter(r["result"] for r in results)),workers=[len(g) for g in losses],
                  both=len(consistent),one=len(losses[0]^losses[1]))
    return report,results,blocks,observations

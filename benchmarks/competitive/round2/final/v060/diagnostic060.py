"""Exploratory decomposition on the same initial rounds. Never used as confirmation."""
from collections import defaultdict
from statistics import median

from controls060 import must
from layout_score060 import METHODS, ROUNDS, compare, d, load, summarize


def describe(panel, builds):
    meta, raw = load("layout-"+panel)
    files = {(r["source"],r["cpus"],r["method"]):r for r in builds if r["panel"]==panel}
    groups = defaultdict(lambda: defaultdict(list))
    for row in raw["trials"]:
        if row["rep"]:
            groups[row["workload"],row["cpus"]][row["engine"]].append(row)
    readers, equal_edge = [], []
    for case in d.BANDS[panel]:
        src = raw["sources"][case]
        for cpu in (1,4):
            previous = files[src["source"],cpu,"rc-skv"]
            control = previous["explicit"]
            chosen = files[src["source"],cpu,"default"]
            explicit = files[src["source"],cpu,control]
            must(previous["edge"]==256 and control in ("delta256","band256")
                 and (previous["file_bytes"],previous["logical"])==(explicit["file_bytes"],explicit["logical"]),
                 "Unmatched previous recipe")
            for shape in d.shapes(panel):
                measures = groups[d.label(panel,case,shape),cpu]
                header = dict(panel=panel,case=case,shape=shape,cpus=cpu,run=meta["run"])
                for key in METHODS:
                    sample = measures[key]
                    must([r["rep"] for r in sample]==list(range(1,ROUNDS+1)) and all(
                         r["cpu_ms"]>0 and r["rss_mib"]>0 and r["logical_read"]>=0 and r["physical_read"]>=0
                         for r in sample), "Missing reader diagnostics")
                    readers.append(dict(**header,method=key,features=src["count"],source=src["source"],
                        recipe=files.get((src["source"],cpu,key),{}).get("explicit","direct"),
                        **{k:median(r[k] for r in sample)
                           for k in ("ms","cpu_ms","logical_read","physical_read","rss_mib")},
                        physical_reads=sum(r["physical_read"]>0 for r in sample)))
                # Comparing current fixed edge 256 with the previous automatic edge 256
                # keeps the format and the clocks fixed on the very same VM.
                fixed, baseline = [[r["ms"] for r in measures[k]] for k in (control,"rc-skv")]
                diagnostic = compare(fixed,baseline,72)
                current = diagnostic.pop("default_ms")
                equal_edge.append(dict(**header,previous=control,chosen=chosen["explicit"],
                                       fixed_ms=current,**diagnostic))
    return readers,equal_edge


def score(builds):
    readers, fixed = [], []
    for panel in d.BANDS:
        a,b = describe(panel,builds)
        readers.extend(a)
        fixed.extend(b)
    must(len(readers)==576 and len(fixed)==72, "Incomplete diagnostic")
    return summarize(fixed),readers,fixed


if __name__=="__main__":
    import layout_score060
    print(score(layout_score060.score()[2])[0])

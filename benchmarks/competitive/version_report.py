"""Display the predeclared two-library experiment without mixing competitive clocks."""
from __future__ import annotations

from evidence import must, read_json
from freeze import RECHECK, frozen
from reproduce import CANDIDATE
import version_pairs


def rows(data):
    """Tie every public summary and downloadable row to its original measurement."""
    current=data["candidate"]
    must(data.get("recheck") and current!=CANDIDATE and current==frozen(),
         "The revision comparison needs two distinct frozen builds")
    folder=RECHECK/"public/versions"
    checked=version_pairs.analyze(folder,current)
    must(checked==data["diagnostics"]["versions"],"Revision data differ from the measured pairs")
    source=read_json(folder/"receipt.json")
    return [dict(r,original_sha=CANDIDATE,replacement_sha=current,run=source["run"],
                 processor=source["cpu_model"],reps=version_pairs.REPS) for r in checked]


def comparison(data):
    from export_study import SHORT
    from reporting import DASH,number,interval,table
    records=rows(data)
    run=records[0]["run"]
    current=records[0]["replacement_sha"]
    base="https://github.com/FlorentCf/skarve/"
    yield "# How did the direct GeoTIFF reader change?"
    yield ("[Report](../RECHECK.md) · [Paired summaries](../data/recheck/export/versions.csv) · "
           "[Every invocation](../data/recheck/public/versions/probes.json) · "
           f"[Public worker {run}]({base}actions/runs/{run})")
    yield (f"Both [original `{CANDIDATE[:7]}`]({base}commit/{CANDIDATE}) and "
           f"[replacement `{current[:7]}`]({base}commit/{current}) ran on the same "
           f"{records[0]['processor']} worker. Each revision has its own warm Python process. "
           "Each call reopens the same original files. The harness checks the loaded library, "
           "CPU affinity, released file handles and numeric answers. The main clock runs inside "
           "the process. Client time also includes the worker exchange.")
    yield ("Each row uses 13 randomized pairs after one warm-up per build. A ratio above 1 "
           "favors the replacement. Saved milliseconds are original minus replacement. "
           "Both use the median of within-round comparisons, which can differ from comparing "
           "the medians. Brackets give pointwise 95% sign intervals. These separate diagnostics "
           "carry no competitive verdict. A failed gate anywhere in a row excludes that comparison.")
    def key(r):
        return [SHORT[r["case"]],r["cpus"]]
    def speed(r):
        if not r["n"]:
            return [*key(r),*([DASH]*5),"Excluded"]
        return [*key(r),number(r["original_ms"]),number(r["replacement_ms"]),
                number(r["ratio"],3)+" "+interval(r["pointwise"]),
                number(r["paired_saving_ms"],3)+" "+interval(r["saving_pointwise"]),
                f"{r['lower_time_pairs']}/{r['n']}",f"{r['identical']}/{r['n']}"]
    yield table(["Workload","CPUs","Original ms","New ms","Original / new","Saved ms",
                 "New faster","Same digest"],map(speed,records))
    yield ("Same digest counts measured pairs with identical answer hashes. A difference can "
           "occur within the numerical tolerance. See the raw gate results for each call. "
           "Status counts below include warm-ups.")
    yield "## Does the order matter?"
    def order(r):
        def status(k):
            return ", ".join(f"{n} {s}" for s,n in sorted(r["status"][k].items()))
        return [*key(r),r["original_first"],number(r.get("original_first_ratio"),3),
                r["reps"]-r["original_first"],number(r.get("replacement_first_ratio"),3),
                *(status(k) for k in version_pairs.METHODS)]
    yield ("Split the same ratio by the first reader in a pair. The counts show the planned "
           "measured rounds in each order. Small subsets can be noisy.")
    yield table(["Workload","CPUs","Original first","Ratio","New first","Ratio",
                 "Original calls","New calls"],map(order,records))
    yield "## Resource counters"
    yield ("In every column the original comes first, then the replacement. RSS gives the largest "
           "resident set observed in the measured rounds. Other figures are medians. Logical reads "
           "can include repeated access to cached data. A zero in physical reads is possible with a "
           "warm OS cache. A dash means no usable measurement.")
    def resources(r):
        def both(k):
            scale=1024**2 if k in ("physical_read","logical_read") else 1
            def value(which):
                v=r.get(which+"_"+k)
                return number(v/scale) if v is not None else DASH
            return " / ".join(map(value,version_pairs.METHODS)) if r["n"] else DASH
        return [*key(r),*map(both,("client_ms","cpu_ms","rss_mib","logical_read","physical_read"))]
    yield table(["Workload","CPUs","Client ms","CPU ms","Peak RSS MiB","Logical MiB","Physical MiB"],
                map(resources,records))

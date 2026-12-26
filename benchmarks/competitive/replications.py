"""Replay the eight-significant-figure paired readings emitted in GitHub review tables."""
from __future__ import annotations

from collections import defaultdict
import re
from statistics import median

from agreement import CASES, MANIFEST, REG, ROOT, finite_number
from evidence import contrast, must, percentile, read_json
from inference import bounds, crossover
from run import sha


ENGINES = ("skarve", "skarve-skv", "exact-feature", "exact-raster", "gdal-feature", "gdal-raster", "terrio")
WORKLOADS = ("three", "thirty", "drive", "retail", "admin")
REMAINING = ("hex", "boxes", "coast", "landsat")
BUDGETS = (4,1)


def parse_host(text, commit, workloads=WORKLOADS):
    first, library, locked, trials, header, *builds = text.splitlines()
    must(first.startswith(f"Engine {commit} • "), "Engine mismatch")
    must(locked == "Holdout SHA-256 "+sha(ROOT/"holdout.json"), "Input mismatch")
    must(re.fullmatch("Library SHA-256 [0-9a-f]{64}",library) and
         re.fullmatch("Trials SHA-256 [0-9a-f]{64}",trials), "Missing binary or raw data digest")
    must(header.startswith("Index build"),"Expected index builds")
    stats = defaultdict(dict)
    for row in builds:
        rep, cpus, name, ms, size, state = row.split()
        record = stats[int(cpus),name]
        must(state=="ok" and rep not in record and int(size)>0 and finite_number(float(ms))
             and float(ms)>0, "Invalid build record")
        record[rep] = (float(ms),int(size))
    expected = {(n,CASES[k]["raster"]) for n in BUDGETS for k in workloads}
    must(set(stats)==expected,"Unexpected or missing builds")
    must(all(set(schedule)=={"1","2","3"} for schedule in stats.values()), "Missing build")
    return first, stats


def cell(series, name, entry):
    n = REG["secondary"]["repetitions"]
    cpu, engine, ms, *rest = entry.split(" | ")
    cpu = int(cpu)
    must(cpu in BUDGETS and engine in ENGINES,"Unknown configuration")
    info = dict(series=series,case=name,cpus=cpu,engine=engine,stage="replication",boundary="warm-files",
                planned=n,index=engine=="skarve-skv",raster=CASES[name]["raster"],semantics="Planar fractional")
    if ms=="excluded":
        done, planned = map(int,rest[0].split("/"))
        must(planned==n and 0<=done<=n,"Invalid replication count")
        return dict(**info,eligible=False,status="excluded",reason=" ".join(rest[1:]),completed=done,
                    failed=planned-done), {}
    rss, cpu_ms, error, raw = rest
    ms, rss, cpu_ms, error = map(float,(ms,rss,cpu_ms,error))
    times = list(map(float,raw.split()))
    must(len(times)==n and median(times)==ms and all(finite_number(x) and x>0 for x in [rss,ms,*times])
         and finite_number(cpu_ms) and cpu_ms >= 0 and 0 <= error <= 1e-5, "Invalid timing or accuracy record")
    return dict(**info, eligible=True, status="ok", reason=None, completed=n, failed=0,
                ms=ms,compute_ms=ms,median_interval=bounds(times),cpu_ms=cpu_ms,rss_mib=rss,
                max_scaled=error, p95_ms=percentile(times,.95),throughput=1000*CASES[name]["count"]/ms), \
        dict(enumerate(times,1))


def review(job, run_id, commit, workloads=WORKLOADS):
    must(workloads in (WORKLOADS, REMAINING),"Unknown replication set")
    series = f"gha-{run_id}-{job['id']}"
    must(job["conclusion"]=="success","Incomplete replication")
    notes = job["notices"]
    tables = {a["title"]:a["message"] for a in notes}
    host = "Replication host and build costs"
    expected = {"Holdout replication · "+name for name in workloads}
    must(len(tables)==len(notes) and set(tables)=={*expected,host},"Missing, duplicate or unplanned table")
    machine, builds = parse_host(tables[host],commit,workloads)
    cells,pairs,costs = [],[],[]
    for name in workloads:
        header,*entries = tables["Holdout replication · "+name].splitlines()
        must(header.startswith("CPUs | configuration"),"Expected trial table")
        results = [cell(series,name,r) for r in entries]
        group = {(r["cpus"],r["engine"]):(r,t) for r,t in results}
        must(len(results)==len(group) and set(group)=={(n,k) for n in BUDGETS for k in ENGINES},
             "Incomplete replication roster")
        cells.extend(r for r,_ in results)
        for n in BUDGETS:
            for target in ENGINES[:2]:
                for other in (*ENGINES[2:],"skarve"):
                    if target!=other:
                        pairs.append(contrast(group[n,target],group[n,other],"replication"))
            indexed = group[n,"skarve-skv"][1]
            raster = CASES[name]["raster"]
            b = builds[n,raster]
            eligible = [k for k in ENGINES[2:] if group[n,k][1]]
            if indexed:
                best = min(eligible,key=lambda k:group[n,k][0]["ms"]) if eligible else None
                for other in ("skarve",best):
                    if other and group[n,other][1]:
                        costs.append(dict(series=series,case=name,cpus=n,stage="replication",boundary="warm-files",
                                          alternative=other,bytes=b["3"][1],original=MANIFEST["rasters"][raster]["bytes"],
                                          cost_scope="local build, replicated",
                                          **crossover([b[k][0] for k in ("1","2","3")],indexed,group[n,other][1])))
    return dict(name=series,commit=commit,machine=machine,cells=cells,pairs=pairs,costs=costs,
                confirmation=[],source=f"https://github.com/FlorentCf/skarve/actions/runs/{run_id}/job/{job['id']}")


def load(path,commit,workloads=WORKLOADS):
    data = read_json(path)
    must(data["conclusion"]=="success" and len(data["jobs"])==2 and
         len({j["id"] for j in data["jobs"]})==2,"Expected two runners")
    reports = [review(job,data["id"],commit,workloads) for job in data["jobs"]]
    return reports

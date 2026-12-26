"""Import verified, rounded or full-precision discrete time vectors from public runs."""
from __future__ import annotations

import re
from statistics import median

from agreement import CASES, REG, ROOT, finite_number
from discrete import SEMANTICS
from evidence import contrast, must, percentile, read_json
from inference import bounds
from run import sha


def entry(series, rule, name, line):
    engine, status, done, peak, cpu, logical, err, vector = line.split(" | ")
    n = REG["secondary"]["repetitions"]
    done = int(done)
    must(0 <= done <= n and len(vector.split()) == n, "Incomplete discrete vector")
    row = dict(series=series, case=name, cpus=4, engine=engine, stage="discrete",
               boundary="discrete-"+rule, planned=n, completed=done, failed=n-done,
               raster=CASES[name]["raster"], semantics=SEMANTICS[rule], index=False)
    if status != "ok":
        category, _, reason = status.partition(" ")
        return dict(**row, status=category, reason=reason, eligible=False), {}
    raw = list(map(float, vector.split()))
    peak,cpu,logical,err = map(float,(peak,cpu,logical,err))
    must(done == n and all(finite_number(x) and x > 0 for x in [peak,*raw])
         and all(finite_number(x) and x >= 0 for x in [cpu,logical,err]) and err <= 1e-5,
         "Invalid discrete timing")
    ms = median(raw)
    return dict(**row, status="ok", reason=None, eligible=True, ms=ms, compute_ms=ms,
                median_interval=bounds(raw), cpu_ms=cpu, rss_mib=peak, logical_read=logical,
                max_scaled=err, p95_ms=percentile(raw, .95), throughput=1000*CASES[name]["count"]/ms), \
        dict(enumerate(raw,1))


def review(data, reference=None):
    if reference is None:
        reference = read_json(ROOT/"data/definitions/discrete.json")
    must(data["conclusion"]=="success" and len(data["jobs"])==1,"Expected a completed job")
    job, = data["jobs"]
    must(job["conclusion"]=="success" and job["name"] in ("signed-duckdb-raster","discrete-julia"),
         "Unexpected job")
    sql = job["name"] == "signed-duckdb-raster"
    roster = ("rasterio","rasterstats","sedonadb","duck-raster") if sql else ("rasterio","sedonadb","julia")
    notes = {n["title"]:n["message"] for n in job["notices"]}
    must(len(notes)==len(job["notices"]),"Duplicate table")
    if sql:
        must("default signature enforcement" in notes.get("Extension check",""),"Missing extension receipt")
    else:
        must("Rasters " in notes.get("Julia environment","") and
             re.fullmatch("[a-f0-9]{64}",notes.get("Manifest digest","")),"Missing Julia receipt")
    results = []
    for rule in (["touch"] if sql else ["center","touch"]):
        label = SEMANTICS[rule]
        header = label+" reference and host"
        if header not in notes and rule=="touch":
            header = "All-touched reference and host"  # Earlier SQL receipts
        must(header in notes,"Missing host receipt")
        machine, digest, raw, *refs = notes[header].splitlines()
        must(machine.startswith("Host ") and machine.endswith(" • CPU IDs [0, 1, 2, 3]"),"Unexpected host")
        must(digest=="Holdout "+sha(ROOT/"holdout.json") and re.fullmatch("Raw trials [a-f0-9]{64}",raw),
             "Input or result digest")
        names = REG["secondary"]["cases"]["label_map"]
        must(sorted(refs)==sorted(f"{name} GEOS {reference[rule][name]}" for name in names),
             "Discrete reference mismatch")
        series = f"gha-{data['id']}-{rule}"
        cells,pairs = [],[]
        for name in names:
            title = label+" · "+name
            must(title in notes,"Missing table")
            columns,*lines = notes[title].splitlines()
            must(columns.startswith("Engine | status | valid") and len(lines)==len(roster),"Unexpected table")
            rows = [entry(series,rule,name,line) for line in lines]
            must([r["engine"] for r,_ in rows]==list(roster),"Unexpected roster")
            if sql and rows[-1][0]["eligible"]:
                check = notes["Extension check"]
                must(all(re.search(rf"(?m)^{ext} \S+ [0-9a-f]{{64}}",check) for ext in ("spatial","raster")),
                     "Missing signed extension digest")
            cells.extend(row for row,_ in rows)
            # Same anchor as the local discrete replay, plus a direct pair for
            # the two native alternatives running in the same round.
            pairs.extend(contrast(rows[0], row, "discrete") for row in rows[1:])
            pairs.append(contrast(rows[-2], rows[-1], "discrete"))
        results.append(dict(name=series, rule=rule, machine=machine, commit=None, cells=cells,
                            pairs=pairs, costs=[], confirmation=[],
                            source=data["html_url"]+"/job/"+str(job["id"])))
    return results


def load(path):
    return review(read_json(path))

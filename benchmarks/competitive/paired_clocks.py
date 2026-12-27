"""Two timing boundaries from the same fresh worker. Do not count the calls twice."""
from __future__ import annotations

from collections import defaultdict
import json
from statistics import median
from tempfile import TemporaryDirectory
from pathlib import Path

from agreement import Check, ROOT, finite_number
from evidence import must, read_json, rows
from inference import paired
from live_review import (BANDS, DESIGN, ENGINES, INPUTS, PROGRAM, encode, title, unpack,
                         validate)


def live_calls(report):
    """Expand the actual job instead of reconstructing timings from the medians."""
    run = read_json(ROOT/"data/actions"/f"{report['run']}.json")
    job, = [j for j in run["jobs"] if f"gha-{run['id']}-{j['id']}"==report["name"]]
    must(run["id"]==report["run"] and run["conclusion"]==job["conclusion"]=="success",
         "Wrong live measurement job")
    notes = job["notices"]
    tables = {n["title"]:json.loads(n["message"]) for n in notes}
    must(len(notes)==len(tables),"Repeated live table")
    replay = validate(tables,report["commit"],report["name"])
    must(replay["pairs"]==report["pairs"] and replay["cells"]==report["cells"],
         "Changed live trial summary")
    meta = tables[PROGRAM]
    with TemporaryDirectory() as work:
        for case in DESIGN:
            ref = Path(work)/"reference.json"
            inputs = tables[INPUTS][case]
            ref.write_bytes(encode(inputs["reference"]))
            gate = Check(ref,BANDS)
            block = []
            for i,engine in enumerate(ENGINES):
                group = tables[title(case,i//2)][engine]
                for r,raw in zip(unpack(group,case,engine,gate,meta),group["runs"],strict=True):
                    check = r.pop("check",{})
                    if r["ok"]:
                        answer = group["values"][raw[3]]
                        # Include the observed array even when its gate failed.
                        r["answer"] = answer
                        r.update(max_abs=check.get("max_abs"),max_scaled=check.get("max_scaled"),
                                 mismatches=check.get("mismatches"))
                    block.append(dict(series=report["name"],run=run["id"],job=job["id"],
                                      trials_sha256=meta["trials"],source_sha256=inputs["sha256"],
                                      workload=case,engine=engine,cpus=1,**r))
            yield from sorted(block,key=lambda r:(r["rep"],r["order"]))


def contrasts(report,attempts):
    """Compare query (ms) and launch through exit (client_ms) on identical repetitions."""
    cells = {(c["case"],c["cpus"],c["engine"]):c for c in report["cells"]}
    must(len(report["cells"])==len(cells),"Repeated clock setting")
    groups = defaultdict(dict)
    for r in attempts:
        key = r["workload"],r["cpus"],r["engine"]
        must(key in cells and r["boundary"]==cells[key]["boundary"] and
             r["rep"] not in groups[key], "Unexpected or repeated clock observation")
        groups[key][r["rep"]] = r

    for key,c in cells.items():
        samples = groups[key]
        must(set(samples)==set(range(c["planned"]+1)), "Incomplete worker schedule")
        if not c["eligible"]:
            continue
        for obs in samples.values():
            must(obs["ok"] and obs["status"]=="ok" and finite_number(obs["ms"]) and
                 finite_number(obs["client_ms"]) and 0<obs["ms"]<=obs["client_ms"],
                 "Invalid paired worker clocks")
        for field,display in [("ms","compute_ms"),("client_ms","client_ms")]:
            must(median(r[field] for i,r in samples.items() if i)==c[display],
                 "Worker medians disagree with summary")

    def clock_samples(key,field):
        return {rep:r[field] for rep,r in groups[key].items() if rep}

    for p in report["pairs"]:
        a,b = [(p["case"],p["cpus"],p[side]) for side in ("target","rival")]
        x,y = cells[a],cells[b]
        eligible = x["eligible"] and y["eligible"]
        must(p["series"]==report["name"] and p["boundary"]==x["boundary"]==y["boundary"]
             and (p["n"]>0)==eligible and x["planned"]==y["planned"]==13,
             "Unexpected clock comparison")
        primary_clock = "process" if p["boundary"]=="cold" else "query"
        row = dict(series=p["series"],case=p["case"],cpus=p["cpus"],target=p["target"],
                   rival=p["rival"],boundary=p["boundary"],n=p["n"],eligible=eligible,
                   target_status=x["status"],rival_status=y["status"],main_clock=primary_clock)
        if eligible:
            for name,field in [("process","client_ms"),("query","ms")]:
                target,rival = clock_samples(a,field),clock_samples(b,field)
                result = paired(target,rival,"secondary",p["n"])
                must(result["n"]==p["n"],"Unpaired worker clocks")
                row[name+"_target_ms"] = median(target.values())
                row[name+"_rival_ms"] = median(rival.values())
                for k in ("ratio","pointwise","lower_time_pairs","paired_saving_ms","saving_pointwise"):
                    row[name+"_"+k] = result[k]
            for k in ("ratio","pointwise"):
                must(row[primary_clock+"_"+k]==p[k],"Different reported time contrast")
            for name,key in [("target",a),("rival",b)]:
                row[name+"_outside_query_ms"] = median(
                    r["client_ms"]-r["ms"] for rep,r in groups[key].items() if rep)
            row["opposite_directions"] = (row["process_ratio"]-1)*(row["query_ratio"]-1)<0
        yield row


def compare(data):
    calls, comparisons = [],[]
    for report in data["series"]:
        if report["study"]=="live":
            trials = list(live_calls(report))
            calls.extend(trials)
        elif report["study"]=="cold" or ((report["location"]=="Local" or "worker_receipt" in report) and
             any(c.get("boundary") in ("http","http-tuned") for c in report["cells"])):
            trials = rows(ROOT/report["source"]/"trials.jsonl")
        else:
            continue
        comparisons.extend(contrasts(report,trials))
    return calls,comparisons

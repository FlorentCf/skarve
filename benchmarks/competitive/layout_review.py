"""Replay and check the matched Belgian SKV setting trials, including all build costs."""
from __future__ import annotations

from collections import defaultdict
import json
import re

from agreement import REG, ROOT, finite_number
from evidence import contrast, must, read_json
from inference import crossover
from layouts import BUDGETS, ENGINES, LAYOUTS, OTHERS, RASTER, TITLE, WORKLOADS, schedule
from population import checked_manifest, digest, encode
from replications import cell
from run import sha

SOURCE = "Belgian source files and answer keys"


def builds(text, n):
    results = json.loads(text)
    count = REG["secondary"]["compile_reps"]
    expected = [(i,e) for i in range(1,count+1) for e in schedule(n,i)]
    must(len(results) == len(expected), "Wrong build count")
    ledger = defaultdict(list)
    for (i,engine),(rep,key,ms,size,check) in zip(expected,results):
        must((rep,key)==(i,engine) and finite_number(ms) and ms>0 and type(size) is int and size>0
             and re.fullmatch("[0-9a-f]{64}",check), "Different build order or missing receipt")
        ledger[key].append((ms,size,check))
    return ledger


def parse(job,run_id,commit,reference):
    notes = job["notices"]
    tables = {r["title"]:r["message"] for r in notes}
    expected = {TITLE, SOURCE, *(f"SKV builds · {n} CPU" for n in BUDGETS),
                *(f"Holdout replication · {key} · {n} CPU" for key in WORKLOADS for n in BUDGETS)}
    must(job["conclusion"]=="success" and len(tables)==len(notes) and set(tables)==expected,
         "Incomplete layout series")
    recipe = json.loads(tables[SOURCE])
    must(recipe == reference, "Public grids or answer keys changed")
    manifest = checked_manifest(recipe)
    host = json.loads(tables[TITLE])
    must(host["commit"]==commit and len(set(host["cpu_ids"]))>=4
         and host["reference"]=={k:recipe["references"][k] for k in WORKLOADS}
         and host["plan"]==digest(encode(LAYOUTS)) and host["holdout"]==digest(encode(manifest))
         and host["program"]==sha(ROOT/"layouts.py"), "Different layout study")
    must(all(re.fullmatch("[0-9a-f]{64}", host[k]) for k in ("library_sha256","trials","builds")),
         "Missing data or library digest")
    series = f"gha-{run_id}-{job['id']}"
    cells, pairs, costs = [], [], []
    for n in BUDGETS:
        ledger = builds(tables[f"SKV builds · {n} CPU"],n)
        for key in WORKLOADS:
            header,*lines = tables[f"Holdout replication · {key} · {n} CPU"].splitlines()
            must(header.startswith("CPUs | configuration") and len(lines)==len(ENGINES), "Missing trial")
            group = {}
            for line, engine in zip(lines,ENGINES):
                summary, times = cell(series,key,line,ENGINES,manifest)
                must(summary["cpus"]==n and summary["engine"]==engine, "Unscheduled setting or budget")
                summary["index"] = engine in LAYOUTS
                cells.append(summary)
                group[engine] = summary,times

            def trial(target,rival):
                pairs.append(contrast(group[target],group[rival],"replication"))

            for e in OTHERS:
                trial("skarve",e)
            fastest = min((k for k in OTHERS if group[k][1]),key=lambda k:group[k][0]["ms"],default=None)
            for i, engine in enumerate(LAYOUTS):
                for rival in [*OTHERS,"skarve",*list(LAYOUTS)[:i]]:
                    trial(engine,rival)
                if not group[engine][1]:
                    continue
                recipe_builds = ledger[engine]
                for alternative in ["skarve",fastest]:
                    if not alternative or not group[alternative][1]:
                        continue
                    costs.append(dict(series=series,case=key,cpus=n,target=engine,stage="replication",
                                      boundary="warm-files",alternative=alternative,bytes=recipe_builds[-1][1],
                                      original=manifest["rasters"][RASTER]["bytes"],
                                      cost_scope="local build, replicated",
                                      **crossover([b[0] for b in recipe_builds],group[engine][1],group[alternative][1])))
    return dict(name=series,commit=commit,machine=host["cpu_model"],cells=cells,pairs=pairs,costs=costs,
                confirmation=[],source=f"https://github.com/FlorentCf/skarve/actions/runs/{run_id}/job/{job['id']}")


def load(path,commit):
    original=read_json(ROOT/"data/actions/52024124830.json")
    reference = next(json.loads(a["message"]) for a in original["jobs"][0]["notices"] if a["title"]==SOURCE)
    data = read_json(path)
    must(data["conclusion"]=="success" and len(data["jobs"])==2 and
         len({j["id"] for j in data["jobs"]})==2,"Expected two runners")
    return [parse(job,data["id"],commit,reference) for job in data["jobs"]]

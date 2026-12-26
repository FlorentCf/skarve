"""Separate scaling experiment on the two published 3.5-pixel-radius datasets.

Fresh native processes and CSVs, all IDs verified. The inputs have previously
been used in Skarve development. No holdout verdict is derived here.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile

from agreement import REG, ROOT, finite_number
from evidence import contrast, crossovers, expected_order, must, read_json, rows, summarize
from native_commands import ROSTER, measure, native_args
from run import emit, sha


SIZES = {"small":10_000, "million":1_000_000}
GRID = "many-zones/raster.tif"
METRICS = ["mean", "min", "max"]
LIMIT = 600
CORES = 4
CACHE = 512


def check_csv(path, expected):
    import numpy as np
    import pyarrow as pa
    from pyarrow import csv

    types = dict(id=pa.int64(), **{op:pa.float64() for op in METRICS})
    table = csv.read_csv(path, read_options=csv.ReadOptions(use_threads=False),
                         convert_options=csv.ConvertOptions(column_types=types, null_values=["","nan","NaN"]))
    if sorted(table.column_names)!=sorted(types) or len(table)!=len(expected) or table["id"].null_count:
        raise ValueError("Unexpected columns, rows or null ID")
    ids = table["id"].to_numpy()
    if not np.array_equal(np.sort(ids),np.arange(len(expected))):
        raise ValueError("Missing or repeated ID")
    data = np.empty_like(expected)
    for j,key in enumerate(METRICS):
        data[ids,j] = table[key].to_numpy()
    if np.isinf(data).any() or np.isinf(expected).any() or expected.shape!=(len(expected),3):
        raise ValueError("Invalid reference or result")
    missing = np.isnan(data)!=np.isnan(expected)
    diff = np.abs(data-expected)
    error = diff/np.maximum(np.abs(expected),1.)
    bad = missing | (error>1e-5)
    # The source pixels are Float32. GDAL's CSV decimal representation has
    # fewer than 17 significant figures. Require an exact Float32 round trip.
    bad[:,1:] |= ((data[:,1:].astype(np.float32)!=expected[:,1:].astype(np.float32))
                  & np.isfinite(expected[:,1:]))
    digest = hashlib.sha256(data.tobytes()).hexdigest()
    stats = dict(valid=not bad.any(), slots=int(data.size), max_abs=float(np.nanmax(diff)),
                 max_scaled=float(np.nanmax(error)), tighter=int(np.sum(error>1e-9)),
                 mismatches=int(bad.sum()), null_mismatches=int(missing.sum()), answer_sha256=digest)
    if bad.any():
        i,j = np.unravel_index(int(np.argmax(bad)),bad.shape)
        def item(x):
            return float(x) if np.isfinite(x) else None
        stats["first"] = [int(i), METRICS[j], item(data[i,j]), item(expected[i,j])]
    return stats


def launch(args, engine, name, n, dest):
    raster = args.skv if engine=="skarve-skv" else args.work/"raster.tif"
    return native_args(args,engine,raster,args.work/f"{name}.gpkg",n,dest,"id",METRICS,CACHE)


def build(args):
    env = dict(os.environ, SKARVE_LIBRARY=str(args.library), PYTHONPATH=str(args.bindings),
               SKARVE_THREADS=str(CORES), OMP_NUM_THREADS=str(CORES))
    if args.skv.exists():
        raise FileExistsError(args.skv)
    args.skv.parent.mkdir(parents=True,exist_ok=True)
    records = []
    for i in range(1, REG["secondary"]["compile_reps"]+1):
        with tempfile.TemporaryDirectory(dir=args.skv.parent) as temp:
            path = Path(temp)/"raster.tif.skv"
            cmd = [sys.executable, ROOT/"build_index.py","worker",args.work/"raster.tif",path,"skv"]
            row = json.loads(subprocess.check_output(cmd,env=env,text=True,timeout=LIMIT))
            must(row["status"]=="ok" and row["sha256"]==sha(path), "Unverified SKV")
            records.append(dict(row,rep=i,cpus=CORES))
            if i==REG["secondary"]["compile_reps"]:
                path.rename(args.skv)
    return records


def manifest(args):
    result = {}
    for name in SIZES:
        m = read_json(args.reference/f"{name}.json")
        frozen = read_json(ROOT/f"data/scale/{name}.json")
        # A GPKG can carry a creation timestamp. Bind to the actual bytes
        # on this host and compare decoded content to the published source.
        must(m["identity"]==frozen["identity"] and m["reference"]==frozen["reference"]
             and m["count"]==SIZES[name] and m["raster"]==sha(args.work/"raster.tif")
             and m["zones"]==sha(args.work/f"{name}.gpkg")
             and m["reference"]==sha(args.reference/f"{name}.npy"), "Unverified inputs")
        result[name] = m
    return result


def main():
    import numpy as np

    p = argparse.ArgumentParser(description=__doc__)
    for key in ("work","skv","reference","output","logs","meter","bench","tbb","binary","exact","library","bindings"):
        p.add_argument("--"+key,type=lambda x:Path(x).resolve(),required=True)
    p.add_argument("--sha", required=True)
    args = p.parse_args()
    args.output.mkdir(parents=True,exist_ok=False)
    args.logs.mkdir(parents=True,exist_ok=True)
    cpus = sorted(os.sched_getaffinity(0))
    must(len(cpus)>=CORES, "Four logical CPUs required")
    os.sched_setaffinity(0,cpus[:CORES])
    packs = manifest(args)
    n = REG["secondary"]["repetitions"]
    meta = dict(commit=args.sha,cpus=[CORES],cpu_ids=cpus,stage="scale",category="many-zones",cases=list(SIZES),
                pairs=n,boundary="cli",engines=ROSTER,cache_mib=CACHE,inputs=packs,timeout=LIMIT,
                library_sha256=sha(args.library), binary_sha256=sha(args.binary), exact_sha256=sha(args.exact),
                gdal_sha256=sha(args.bench/"bin/gdal"),meter_sha256=sha(args.meter),
                scripts={s:sha(ROOT/s) for s in ("million.py","native_commands.py","cli_meter.c","build_index.py")},
                registration=sha(ROOT/"registration.json"),platform=platform.platform(),
                started=datetime.datetime.now(datetime.timezone.utc).isoformat())
    meta["builds"] = build(args)
    meta["index_sha256"] = sha(args.skv)
    with (args.output/"host.json").open("x") as stream:
        print(json.dumps(meta,indent=2),file=stream)
    with (args.output/"trials.jsonl").open("x") as stream:
        for name in SIZES:
            expected = np.load(args.reference/f"{name}.npy",allow_pickle=False)
            must(expected.shape==(SIZES[name],3) and np.isfinite(expected).any(), "Invalid reference")
            unavailable = {}
            for rep in range(n+1):
                for j,engine in enumerate(expected_order(meta,name,CORES,rep)):
                    row = unavailable.get(engine) or measure(args,engine,name,CORES,launch,
                                                             lambda csv:check_csv(csv,expected),LIMIT)
                    emit(stream,dict(workload=name,engine=engine,cpus=CORES,stage="scale",boundary="cli",
                                     planned=n,rep=rep,order=j,**row))
                    print(name,rep,engine,row["status"],round(row.get("time_ms",0)),flush=True)
                    if not row["ok"] and rep==0:
                        unavailable[engine] = dict(ok=False,status="unavailable",error="No successful warm-up")

def analyze_scale(folder,meta):
    n = REG["secondary"]["repetitions"]
    must(meta["registration"]==sha(ROOT/"registration.json") and meta["stage"]=="scale"
         and meta["cases"]==list(SIZES) and meta["engines"]==ROSTER and meta["pairs"]==n
         and meta["cpus"]==[CORES] and meta["timeout"]==LIMIT and meta["boundary"]=="cli"
         and meta["cache_mib"]==CACHE, "Unexpected scale design")
    ledger = meta["builds"]
    must([r["rep"] for r in ledger]==list(range(1,REG["secondary"]["compile_reps"]+1))
         and all(r["cpus"]==CORES and r["status"]=="ok" and finite_number(r["ms"]) and r["ms"]>0 for r in ledger)
         and ledger[-1]["sha256"]==meta["index_sha256"],"Inconsistent SKV ledger")
    by_key = defaultdict(list)
    for r in rows(folder/"trials.jsonl"):
        must(r["cpus"]==CORES and r["workload"] in SIZES and r["engine"] in ROSTER,
             "Unexpected trial")
        by_key[r["workload"],r["engine"]].append(r)
    cells,pairs,costs = [],[],[]
    for name,count in SIZES.items():
        m = meta["inputs"][name]
        original = read_json(ROOT/f"data/scale/{name}.json")
        must(m["identity"]==original["identity"] and m["reference"]==original["reference"]
             and m["count"]==count and m["raster"]==meta["inputs"]["small"]["raster"],
             "Mismatched dataset or answer key")
        batch = dict(raster=GRID,count=count)
        group = {k:summarize(folder.name,meta,name,CORES,k,by_key[name,k],batch=batch) for k in ROSTER}
        cells.extend(r for r,_ in group.values())
        others = [k for k in ROSTER if k not in ("skarve","skarve-skv")]
        for target in ("skarve","skarve-skv"):
            rivals = others + (["skarve"] if target=="skarve-skv" else [])
            pairs.extend(contrast(group[target],group[r],"scale") for r in rivals)
        builds = {"skarve-skv":{(CORES,GRID):dict(costs=[r["ms"] for r in ledger], bytes=ledger[-1]["bytes"],
                                                    original=m["raster_bytes"])}}
        costs.extend(crossovers(group,others,builds,folder,name,CORES,meta,raster=GRID))
    return dict(name=folder.name, commit=meta["commit"], cells=cells, pairs=pairs, costs=costs, confirmation=[])


if __name__=="__main__":
    main()

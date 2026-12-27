"""Identify the changed extrema by reproducing both *complete* GDAL outputs.

This untimed audit is separate from the workers. Match the replay's ordered
output to every original trial by digest before attributing any differences.
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from agreement import ROOT
from evidence import must, read_json, rows
from million import CORES, LIMIT, METRICS, SIZES, check_csv, launch, manifest
from run import sha


def confirm(path,expected,screen):
    import numpy as np
    import pyarrow as pa
    from pyarrow import csv
    rows = csv.read_csv(path,read_options=csv.ReadOptions(use_threads=False),
                        convert_options=csv.ConvertOptions(
                            column_types=dict(id=pa.int64(),**{k:pa.float64() for k in METRICS}),
                            null_values=["","nan","NaN"]))
    ids = rows["id"].to_numpy()
    must(np.array_equal(np.sort(ids),np.arange(len(expected))),"Missing or duplicated replay ID")
    failed = []
    maxima = {}
    changed = {x["id"]:x for x in screen["cases"] if x["changed"]}
    for j,key in enumerate(METRICS):
        actual = np.empty(len(expected))
        actual[ids] = rows[key].to_numpy()
        original = expected[:,j]
        must(np.array_equal(np.isnan(actual),np.isnan(original)) and not np.isinf(actual).any(),
             "Different missing or finite values")
        scaled = np.abs(actual-original)/np.maximum(np.abs(original),1.)
        maxima[key] = float(np.nanmax(scaled))
        bad = scaled>1e-5
        if key!="mean":
            bad |= (actual.astype(np.float32)!=original.astype(np.float32)) & np.isfinite(original)
        for i in np.flatnonzero(bad):
            x = changed.get(int(i))
            must(x is not None and key in x["changed"] and
                 x["expected"][j]==original[i] and np.float32(actual[i])==x["restricted"][j],
                 f"Unexplained {key} mismatch in zone {i}")
            failed.append(dict(id=int(i),field=key,reported=float(actual[i]),
                               reference=float(original[i]),cropped=x["restricted"][j]))
    predicted = {(i,k) for i,x in changed.items() for k in x["changed"]}
    must({(r["id"],r["field"]) for r in failed}==predicted,"Different set of cropped extrema")
    return dict(max_scaled=maxima,mismatches=failed)


def replay(args):
    import numpy as np
    args.work = args.base/"many"
    args.reference = args.base/"scale-ref"
    args.meter = args.base/"meter600"
    args.tbb = args.base/"cpp/tbb"
    meta = read_json(args.series/"host.json")
    must(meta["category"]=="many-zones" and meta["gdal_sha256"]==sha(args.bench/"bin/gdal")
         and meta["meter_sha256"]==sha(args.meter) and meta["inputs"]==manifest(args),
         "Replay binary or input changed")
    allowed = sorted(os.sched_getaffinity(0))
    must(len(allowed)>=CORES,"Four CPUs required")
    os.sched_setaffinity(0,allowed[:CORES])
    audit = ROOT/"data/definitions/scale_contacts.json"
    screen = read_json(audit)["million"]
    must(screen["count"]==SIZES["million"] and screen["reference"]==meta["inputs"]["million"]["reference"],
         "Wrong scale screen")
    expected = np.load(args.reference/"million.npy",allow_pickle=False)
    trials = list(rows(args.series/"trials.jsonl"))
    report = dict(gdal=meta["gdal_sha256"],meter=meta["meter_sha256"],screen=sha(audit),runs={})
    for engine in ("gdal-feature","gdal-raster"):
        group = [r for r in trials if r["engine"]==engine and r["workload"]=="million"]
        must([r["rep"] for r in group]==list(range(meta["pairs"]+1)),"Incomplete trial ledger")
        with tempfile.TemporaryDirectory(dir=args.base/"tmp") as temp:
            path = Path(temp)/"values.csv"
            cmd,env = launch(args,engine,"million",CORES,path)
            status = subprocess.check_output(cmd,env=env,text=True,timeout=LIMIT+15)
            must(status.split()[0]=="0","GDAL command failed")
            check = check_csv(path,expected)
            must(all(r["check"]==check for r in group),"Replay differs from a measured answer")
            result = confirm(path,expected,screen)
            report["runs"][engine] = dict(matches=len(group),answer=check["answer_sha256"],**result)
            print(engine,len(group),result["mismatches"],flush=True)
    return report


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("base","series","bench","out"):
        p.add_argument("--"+key,type=lambda v:Path(v).resolve(),required=True)
    args = p.parse_args()
    output = replay(args)
    with args.out.open("x") as stream:
        print(json.dumps(output,indent=2,allow_nan=False),file=stream)

"""Join the two CPU budgets' fixed-zone preparations with their own paired trial tables."""
from __future__ import annotations

import json
import re

from agreement import ROOT, finite_number
from evidence import must, read_json
from operator_builds import checked
from run import sha

CASES = ("admin","drive","retail","hex","three","thirty","boxes")
FRESH = ("geohalo","extractrs")
CACHED = ("geohalo-ram","extractrs-ram","geohalo-npz")
HEADER = "Fixed zones, programs and verified CPU assignments"
COSTS = "Fixed-zone construction clocks"
DRIVER = "be94c7a74ae13d087f8307ecc245fa0193dba116"


def receipt(meta, directory):
    keys = ("scripts","reference","engines","cases","cpus","pairs","stage","boundary","cache_mib",
            "registration","python","operators")
    return dict(**{k:meta[k] for k in keys},
                build_digest=sha(directory/"builds.jsonl"), lock=sha(ROOT/"env/wheels/operators.lock"),
                gdal_lock=sha(ROOT/"env/gdal-linux-64.lock"))


def bill(table, n):
    # Names are explicit. Multiple workloads share a raster but always use different plans.
    rows = []
    for key in CACHED:
        for name in CASES:
            item = table[key][n,name]
            rows.append([name,key,item["original"],item["bytes"],*item["costs"]])
    return rows


def emit(meta, directory, n, notice):
    if n == 1:
        notice(HEADER,json.dumps(receipt(meta,directory),separators=(",",":")))
    costs = bill(checked(directory,meta), n)
    raw = json.dumps(costs,separators=(",",":"))
    must(len(raw.encode()) <= 4060, "Split build records before emission")
    notice(f"{COSTS} · {n} CPU",raw)


def verify(tables, engines, budgets):
    info = json.loads(tables[HEADER])
    expected = read_json(ROOT/"data/definitions/public_drivers.json")[DRIVER]
    original = read_json(ROOT/"data/measured/operators/host.json")
    must(info["scripts"] == expected
         and info["reference"] == {k:original["reference"][k] for k in CASES}
         and info["operators"] == {k:original["operators"][k] for k in FRESH}
         and info["engines"] == list(engines) and info["cases"] == list(CASES)
         and info["cpus"] == list(budgets) and info["python"].startswith("3.12.")
         and re.fullmatch("[0-9a-f]{64}",info["build_digest"])
         and info["lock"] == sha(ROOT/"env/wheels/operators.lock")
         and info["gdal_lock"] == sha(ROOT/"env/gdal-linux-64.lock")
         and all(info[k]==original[k] for k in ("pairs","stage","boundary","cache_mib","registration")),
         "Fixed-zone inputs, code, package or setting changed")
    ledgers = {key:{} for key in CACHED}
    original_size = {}
    for n in budgets:
        for name,key,size,storage,*clocks in json.loads(tables[f"{COSTS} · {n} CPU"]):
            must(key in CACHED and name in CASES and (n,name) not in ledgers[key]
                 and len(clocks)==3 and all(finite_number(x) and x>0 for x in clocks)
                 and type(storage) is int and (storage>0 if key=="geohalo-npz" else storage==0)
                 and type(size) is int and size>0 and original_size.setdefault(name,size)==size,
                 "Fixed-zone construction does not match the experiment")
            ledgers[key][n,name] = {str(i+1):(x,storage) for i,x in enumerate(clocks)}
    must(all(len(l)==len(budgets)*len(CASES) for l in ledgers.values()), "Missing fixed-zone construction")
    return ledgers,original_size

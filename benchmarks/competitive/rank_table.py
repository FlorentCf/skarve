"""Untimed cross-check of Skarve's table and single-polygon APIs at geometric ties."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import tempfile

from rank_symmetry import cases, expected, fixture, masses, VALUES
from run import sha

RANKS = ["p25", "p50", "p75", "p95", "median"]
CLASSES = ["majority","minority"]
FRACTIONS = [f"frac_{v}" for v in VALUES]


def reference(spec):
    mass = masses(*spec)
    ranks = expected(*spec)
    return [*ranks,ranks[1],VALUES[mass.index(max(mass))],VALUES[mass.index(min(mass))]]


def settings():
    for path in ("tif","skv"):
        for prefix in ("","weighted_"):
            for name in ("combined","classes"):
                yield path,prefix,name


def name_of(key):
    path,prefix,name = key
    return path+"_"+prefix+name


def verify(result):
    keys = list(cases())
    if (result["keys"]!=keys or result["columns"]!=RANKS+CLASSES+FRACTIONS or
            set(result["tables"])!={name_of(k) for k in settings()}):
        raise ValueError("Incomplete table controls")
    summary = {}
    for key in settings():
        label = name_of(key)
        responses = result["tables"][label]
        if len(responses)!=len(keys):
            raise ValueError("Missing or duplicate zones")
        errors = {}
        for (s,w,h),row in zip(cases().values(),responses,strict=True):
            oracle = reference((s,w,h))
            if key[2]=="classes":
                oracle = oracle[-2:]
            else:
                share = row[-4:]
                if (len(row)!=len(result["columns"]) or any(not 0<x<1 for x in share)
                        or abs(sum(share)-1)>1e-12):
                    raise ValueError("Invalid shares")
                row = row[:-4]
            counts = errors.setdefault(s,[0]*len(oracle))
            for i,(wanted,actual) in enumerate(zip(oracle,row,strict=True)):
                if actual not in VALUES:
                    raise ValueError("Unexpected value or null")
                if wanted!=actual:
                    counts[i]+=1
        summary[label] = errors
    return summary


def probe(output):
    import numpy as np
    import rasterio
    import skarve
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        image,zones,indexed = fixture(root)
        ones = root/"weights.tif"
        with rasterio.open(image) as ds:
            profile = ds.profile
        with rasterio.open(ones,"w",**profile) as ds:
            ds.write(np.ones((16,16),dtype="int16"),1)
        with rasterio.open(ones) as ds:
            if ds.transform != profile["transform"] or not np.all(ds.read(1)==1):
                raise ValueError("Weights do not match")
        result = dict(library=sha(Path(os.environ["SKARVE_LIBRARY"])),
                      columns=RANKS+CLASSES+FRACTIONS,keys=list(cases()),tables={})
        for path,prefix,name in settings():
            fields = CLASSES if name=="classes" else RANKS+CLASSES+["frac"]
            returned = CLASSES if name=="classes" else result["columns"]
            rows = skarve.zonal_stats(str(zones),str(image if path=="tif" else indexed),
                    [prefix+c for c in fields],weights=str(ones) if prefix else None,
                    threads=1,include=["zone_id"],output="records")
            if [r["zone_id"] for r in rows] != result["keys"]:
                raise ValueError("Unexpected zone order or IDs")
            result["tables"][name_of((path,prefix,name))] = [
                    [r[prefix+c] for c in returned] for r in rows]
        result["mismatches"] = verify(result)
        output.write_text(json.dumps(result,allow_nan=False,separators=(",",":"))+"\n")
        print(result["mismatches"]["tif_combined"])


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--output",type=Path,required=True)
    probe(p.parse_args().output)

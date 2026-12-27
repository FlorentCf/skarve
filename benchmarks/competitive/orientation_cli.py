"""Cross-check GDAL fractional orientation behavior without Python bindings."""
from __future__ import annotations

import argparse
import csv
import json
import math
import os
from pathlib import Path
import subprocess
import tempfile

from agreement import Check
from orientation_probe import MAPS, OPS, ZONES, exact, fixture


def parse(text):
    if not text:
        return None
    value = float(text)
    # Keep a nonfinite CSV token visibly invalid and distinguish it from NULL.
    return value if math.isfinite(value) else text


def probe(bench):
    expected = {key:exact(spec) for key,spec in ZONES.items()}
    source = {key:[dict(zip(OPS,w,strict=True))] for key,w in expected.items()}
    results = {}
    env = dict(PATH=str(bench/"bin")+":/usr/bin", LD_LIBRARY_PATH=str(bench/"lib"),
               GDAL_DATA=str(bench/"share/gdal"), PROJ_DATA=str(bench/"share/proj"),
               PROJ_NETWORK="OFF",GDAL_NUM_THREADS="1",GDAL_CACHEMAX="128",OPENBLAS_NUM_THREADS="1")
    if "HOME" in os.environ:
        env["HOME"] = os.environ["HOME"]
    command = bench/"bin/gdal"
    release = subprocess.check_output([command,"--version"],env=env,text=True).strip()
    for case, mapping in MAPS.items():
        results[case] = {}
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            ref = folder/"expected.json"
            ref.write_text(json.dumps(source))
            oracle = Check(ref,OPS)
            image,zones,_ = fixture(folder,mapping)
            for traversal in ("feature","raster"):
                csv_file = folder/(traversal+".csv")
                cmd = [command,"raster","zonal-stats","--zones",zones,"--pixels","fractional",
                       "--strategy",traversal,"--include-field","zone_id",
                       *(word for op in OPS for word in ("--stat",op)),
                       "--output-format","CSV","--quiet",image,csv_file]
                completed = subprocess.run(cmd,env=env,capture_output=True,text=True,timeout=60)
                notice = completed.stderr.replace(str(folder),"<fixture>").strip()[:280]
                row = results[case]["gdal-"+traversal] = dict(exit=completed.returncode,diagnostic=notice)
                if completed.returncode:
                    continue
                ids,columns = [], [[] for _ in OPS]
                with csv_file.open(newline="") as stream:
                    records = csv.DictReader(stream)
                    if set(records.fieldnames) != set(OPS).union({"zone_id"}):
                        raise ValueError("Unexpected columns")
                    for item in records:
                        ids.append(item["zone_id"])
                        for name,col in zip(OPS,columns,strict=True):
                            col.append(parse(item[name]))
                table = dict(ids=ids,columns=columns)
                row.update(table=table,check=oracle.check(table))
    return dict(release=release,results=results)


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bench",required=True,type=Path)
    parser.add_argument("--output",required=True,type=Path)
    args = parser.parse_args()
    evidence = probe(args.bench.resolve())
    content = json.dumps(evidence,indent=2,allow_nan=False)+"\n"
    with args.output.open("x") as stream:
        stream.write(content)

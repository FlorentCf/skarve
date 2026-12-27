"""Verify the additional paired Rust coverage versions and the separate cbr binding."""
from __future__ import annotations

import json
import re

from agreement import REG, ROOT
from evidence import must, read_json
from run import sha

DRIVER="954f5c2295dda0a148ba14ec708132ae625461ca"
CASES=("three","thirty","retail","hex","drive","boxes","admin")
EXTRA=("exactextractr","controlledburn-rs","controlledburn-033","burnscars","exactcover","cbr")
HEADER="Controlledburn versions, adapter and CPU assignments"
PROGRAMS=("agreement.py","run.py","worker.py","worker.R","oracle.py","access.py","sparse_trials.py",
          "coverage_trials/Cargo.toml","coverage_trials/Cargo.lock","coverage_trials/src/lib.rs",
          "coverage_current/Cargo.toml","coverage_current/Cargo.lock","burn.R")
BINARIES=("coverage_sha256","current_sha256","cbr_sha256")


def locks():
    """Only one dependency, and the same Rust sources."""
    import tomllib
    def read(directory,file):
        return tomllib.loads((ROOT/directory/file).read_text())
    old,new="coverage_trials","coverage_current"
    a,b=read(old,"Cargo.toml"),read(new,"Cargo.toml")
    must(b["lib"].pop("path")=="../coverage_trials/src/lib.rs"
         and a["dependencies"].pop("controlledburn")=="=0.3.2"
         and b["dependencies"].pop("controlledburn")=="=0.3.3" and a==b, "Different extension manifests")
    for folder,version in zip((old,new),("0.3.2","0.3.3"),strict=True):
        records=read(folder,"Cargo.lock")["package"]
        item,=[p for p in records if p["name"]=="controlledburn"]
        must(item.pop("version")==version and re.fullmatch("[0-9a-f]{64}",item.pop("checksum")),
             "Different controlledburn version")
        if folder==old:
            original=records
        else:
            must(original==records,"An unrelated Cargo dependency changed")


def receipt(meta):
    names=("reference","engines","cases","cpus","stage","pairs","registration","boundary",
           "scripts","cache_mib","python",*BINARIES)
    doc={k:meta[k] for k in names}
    doc.update(cbr_install=sha(ROOT/"env/cbr.sh"),r_lock=sha(ROOT/"env/r-linux-64.lock"),
               gdal_lock=sha(ROOT/"env/gdal-linux-64.lock"))
    raw=json.dumps(doc,separators=(",",":"))
    must(len(raw.encode())<=3900,"Split the Rust receipt")
    return raw


def verify(doc,engines,budgets):
    expected=read_json(ROOT/"data/definitions/public_drivers.json")[DRIVER]
    refs=read_json(ROOT/"data/definitions/planar.json")
    must(doc["reference"]=={k:refs[k]["sha256"] for k in CASES}
         and doc["cases"]==list(CASES) and doc["engines"]==list(engines)
         and doc["cpus"]==list(budgets) and doc["boundary"]=="warm-files" and doc["stage"]=="secondary"
         and doc["pairs"]==REG["secondary"]["repetitions"] and doc["cache_mib"]==128
         and doc["registration"]==sha(ROOT/"registration.json") and doc["python"].startswith("3.12.")
         and doc["scripts"]=={k:expected[k] for k in PROGRAMS}
         and all(re.fullmatch("[0-9a-f]{64}",doc[k]) for k in BINARIES)
         and len({doc[k] for k in BINARIES})==len(BINARIES)
         and doc["cbr_install"]==sha(ROOT/"env/cbr.sh") and doc["r_lock"]==sha(ROOT/"env/r-linux-64.lock")
         and doc["gdal_lock"]==sha(ROOT/"env/gdal-linux-64.lock"),"Mismatched version comparison")
    locks()

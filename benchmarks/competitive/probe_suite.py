"""Run independent correctness checks twice with no speed selection or engine edits."""
from __future__ import annotations

import argparse
import gzip
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from agreement import ROOT
from evidence import must
from run import sha


def plans(work,root):
    library = work/"engine/target/release/libraster_engine.so"
    bindings = work/"engine/bindings/python"
    products = ["--library",library,"--bindings",bindings]
    for name in ("edge_sweep","contact_probe"):
        yield name,[*products,"--output",root/(name+".json")]
    for name in ("rank_classes","rank_table"):
        yield name,["--output",root/(name+".json")]
    yield "check_candidate",[work/"engine/target/release/skarve","--out",root/"check_candidate.json"]
    yield "open_policy",[*products,"--work",work/"frozen","--reference",work/"ref",
                         "--output",root/"open_policy.json","--ranges",root/"open_ranges.json.gz"]
    for name in ("shard_access","shard_operations"):
        yield name,["--out",root/(name+".json")]


def one(work,root,cpu):
    env = dict(os.environ,PYTHONPATH=str(work/"engine/bindings/python"),
               SKARVE_LIBRARY=str(work/"engine/target/release/libraster_engine.so"),
               SKARVE_THREADS="1",RAYON_NUM_THREADS="1",OMP_NUM_THREADS="1",
               OPENBLAS_NUM_THREADS="1",PROJ_NETWORK="OFF")
    results = {}
    for key,args in plans(work,root):
        path = ROOT/(key+".py")
        cmd = ["taskset","-c",str(cpu),sys.executable,"-B",path,*args]
        worker = dict(env)
        if key=="shard_access":
            worker["PYTHONPATH"] += os.pathsep+str(work/"za/libs")
        result = dict(script=sha(path))
        try:
            proc = subprocess.run(cmd,env=worker,capture_output=True,timeout=420)
            result["exit"] = proc.returncode
            dest = root/(key+".json")
            if dest.is_file():
                result["data"] = json.loads(dest.read_bytes())
                if key=="open_policy":
                    result["ranges"] = json.loads(gzip.decompress((root/"open_ranges.json.gz").read_bytes()))
            must(proc.returncode==0 or (key=="check_candidate" and proc.returncode==1 and
                 result.get("data",{}).get("failures")), "Diagnostic did not complete")
            must("data" in result,"Missing diagnostic results")
        except (ValueError, OSError, subprocess.TimeoutExpired) as exc:
            result["error"] = type(exc).__name__
        results[key] = result
        print("Checked",key,result.get("exit"),result.get("error",""),flush=True)
    return results


def run(work):
    cpu=min(os.sched_getaffinity(0))
    with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
        first = one(work,Path(a),cpu)
        second = one(work,Path(b),cpu)
    repeats = {k:v for k,v in second.items() if first[k]!=v}
    return dict(cpu=cpu,attempts=2,first=first,changed_repeats=repeats,
                complete=not any("error" in r for f in (first,second) for r in f.values()))


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("work",type=Path)
    p.add_argument("output",type=Path)
    args=p.parse_args()
    with args.output.open("x") as stream:
        print(json.dumps(run(args.work),allow_nan=False,separators=(",",":")),file=stream)

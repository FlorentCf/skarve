"""Expose nonfinite adapter results without changing the registered worker or its gate."""
from __future__ import annotations

import argparse
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from edge_probe import CRS, ENGINES, OFFSETS, OPS, fixture, summarize
from run import ROOT, runtime, sha


def record_python(config):
    from worker import setup
    ids, values, _ = setup(config)()
    def token(v):
        if v is None or math.isfinite(v):
            return v
        return "NaN" if math.isnan(v) else ("Infinity" if v>0 else "-Infinity")
    print(json.dumps(dict(ids=ids,columns=[[token(x) for x in col] for col in values]),allow_nan=False))


def normalize(table):
    """Recognize undefined statistics only for a reported coverage count of zero."""
    raw = table["columns"]
    converted, notes = [], []
    for field,col in zip(OPS,raw,strict=True):
        values = []
        for zone,count,x in zip(table["ids"],raw[1],col,strict=True):
            if isinstance(x,str):
                if x not in ("NaN","Infinity","-Infinity"):
                    raise ValueError("Unexpected value from numerical probe")
                notes.append([zone,field,x])
                if x=="NaN" and field in ("mean","min","max") and count==0:
                    x = None
            values.append(x)
        converted.append(values)
    return dict(ids=table["ids"],columns=converted),notes


def observe(args,cfg):
    command,env = runtime(args,cfg)
    if command[-2].endswith("worker.R"):
        command[-2] = str(ROOT/"edge_values.R")
    else:
        command[-2:-1] = [str(ROOT/"edge_values.py"),"--worker"]
    reply = subprocess.run(command,env=env,stdin=subprocess.DEVNULL,
                           stdout=subprocess.PIPE,check=True)
    return normalize(json.loads(reply.stdout))


def rerun(args):
    os.environ["SKARVE_LIBRARY"] = str(args.library.resolve())
    sys.path.insert(0,str(args.bindings.resolve()))
    original = json.loads((ROOT/"data/definitions/edges.json").read_text())
    result = dict(operations=OPS,library=sha(args.library),offsets={})
    args.cache_mib = 128
    for shift in OFFSETS:
        with tempfile.TemporaryDirectory() as tmp:
            image,zones,_ = fixture(Path(tmp),shift)
            observed = result["offsets"][str(shift)] = {}
            for method in ENGINES:
                first = original["offsets"][str(shift)][method]
                if "reason" not in first:
                    continue
                cfg = dict(engine=method,fields=OPS,cpus=1,crs=CRS,bands=1,boundary="warm-files",
                           cache_mib=args.cache_mib,zones=str(zones),raster=str(image))
                table,notes = observe(args,cfg)
                row = observed[method] = dict(nonfinite=notes,**summarize(Path(tmp),table))
                print(shift,method,len(notes),notes[:2],row["check"]["mismatches"],flush=True)
    with args.output.open("x") as out:
        json.dump(result,out,indent=2,allow_nan=False)
        out.write("\n")


if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="--worker":
        record_python(json.loads(sys.argv[2]))
    else:
        p = argparse.ArgumentParser(description=__doc__)
        for key in ("output","bench","r","library","bindings"):
            p.add_argument("--"+key,type=Path,required=True)
        rerun(p.parse_args())

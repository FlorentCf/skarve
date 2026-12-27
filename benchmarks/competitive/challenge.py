"""Extra untimed tests for the candidate's codec, vector and rank paths."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import sys
import tempfile
import traceback

from agreement import ROOT
import codec_cases
from evidence import must, read_json
import gpkg_cases
import rank_offsets
from run import sha


def plans():
    for spec in codec_cases.FILES:
        for codec in ("LZW","DEFLATE"):
            yield codec+"-"+spec[0],codec_cases.exercise,(spec[0],codec)
    yield "batch",gpkg_cases.exercise,()
    for kind in ("weights","geometry"):
        yield kind,rank_offsets.exercise,(kind,)


def repeat():
    results={}
    for name,exercise,params in plans():
        with tempfile.TemporaryDirectory() as d:
            try:
                results[name]=exercise(Path(d),*params)
                print("Recorded",name,flush=True)
            except Exception as exc:
                # A reader exception is itself an observation. Keep the error class
                # and the last benchmark source line without any local paths.
                frames=[(Path(t.filename).name,t.lineno) for t in traceback.extract_tb(exc.__traceback__)
                        if Path(t.filename).parent==ROOT]
                results[name]=dict(error=type(exc).__name__,frames=frames)
                print("Incomplete",name,type(exc).__name__,frames,flush=True)
    return results


def scripts():
    return {f:sha(ROOT/f) for f in ("codec_cases.py","rank_offsets.py","gpkg_cases.py","challenge.py")}


def collect(work):
    lib=work/"engine/target/release/libraster_engine.so"
    sys.path.insert(0,str(work/"engine/bindings/python"))
    os.environ.update(SKARVE_LIBRARY=str(lib),RASTER_ENGINE_LIB=str(lib),
                      SKARVE_THREADS="4",RAYON_NUM_THREADS="4")
    cpus=sorted(os.sched_getaffinity(0))[:4]
    must(len(cpus)==4,"Expected four cores")
    os.sched_setaffinity(0,cpus)
    first,second=repeat(),repeat()
    return dict(cpu_ids=cpus,attempts=2,library=sha(lib),scripts=scripts(),first=first,
                changed_repeats={k:v for k,v in second.items() if first[k]!=v})


def read(folder,candidate):
    from public_ledger import validate
    meta=validate(folder,candidate)
    report=read_json(folder/"probes.json")
    must(meta["study"]=="challenge" and not meta["series"] and report["attempts"]==2
         and report["library"]==meta["binaries"]["libraster_engine.so"] and report["scripts"]==scripts()
         and report["cpu_ids"]==meta["cpu_ids"][:4]
         and set(report["first"])=={k for k,_,_ in plans()}
         and report["changed_repeats"].keys()<=report["first"].keys(),"Unexpected challenge records")
    return [report["first"],{**report["first"],**report["changed_repeats"]}]


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("work",type=Path)
    p.add_argument("output",type=Path)
    args=p.parse_args()
    with args.output.open("x") as stream:
        print(json.dumps(collect(args.work),separators=(",",":"),allow_nan=False),file=stream)

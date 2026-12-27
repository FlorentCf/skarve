"""Separate interpreter cost, optional dependencies, first network request and query work."""
from __future__ import annotations

import argparse
from contextlib import nullcontext
import json
import os
from pathlib import Path
import random
import subprocess
import time

from access import serve
from agreement import REG, ROOT
from effects import server_clock
from evidence import must
from reopens import arguments
from reproduce import check_revision
from run import check_case, config, runtime, select_cpus, sha

INPUTS=("http","three","admin")
STATES=("plain","numpy","pyproj","pandas","minimal")
BUDGET=4
REPS=REG["secondary"]["repetitions"]


def scripts():
    names=("import_worker.py","import_probe.py","worker.py","run.py","agreement.py","access.py",
           "reopens.py","effects.py","../sota/range_proxy.py")
    return {f:sha(ROOT/f) for f in names}


def schedule(name):
    for rep in range(REPS+1):
        states=list(STATES)
        random.Random(f"{REG['seed']}/optional/{name}/{rep}").shuffle(states)
        for pos,state in enumerate(states):
            yield rep,pos,state


def command(args,cfg,state):
    cmd,env=runtime(args,cfg)
    flags=["-S"] if state=="minimal" else []
    return [cmd[0],"-B",*flags,str(ROOT/"import_worker.py"),state,cmd[-1]],env


def trial(args,cfg,state,server,times,gate):
    cmd,env=command(args,cfg,state)
    if server:
        server.reset_metrics()
        times.clear()
    started=time.perf_counter_ns()
    try:
        child=subprocess.run(cmd,cwd=args.logs,env=env,capture_output=True,timeout=180)
    except subprocess.TimeoutExpired:
        return dict(status="timeout")
    elapsed=time.perf_counter_ns()-started
    row=dict(process_ns=elapsed,exit=child.returncode)
    if server:
        row["network"]=server.snapshot_metrics()
    if child.returncode:
        return dict(row,status="failed")
    result=json.loads(child.stdout)
    if not result["ok"]:
        return dict(row,status="failed",error_type=result["error_type"])
    answer=gate.check(result.pop("table"))
    start,end=result.pop("before_ns"),result.pop("after_ns")
    if server:
        if not times:
            return dict(row,status="no-request",check=answer)
        first,method=times[0]
        must(start<=first<=end and len(times)==row["network"]["total_requests"],
             "Inconsistent first request clock")
        row.update(to_first_ns=first-start,remaining_ns=end-first,method=method)
    return dict(row,**result,envelope_ns=end-start,check=answer,
                status="ok" if answer["valid"] and result["open_after"]==0 else "invalid")


def collect(work):
    cpus=sorted(os.sched_getaffinity(0))
    candidate=check_revision((work/"engine.sha").read_text().strip())
    args=arguments(work,candidate)
    args.logs.mkdir()
    data=dict(cpus=cpus,programs=scripts(),candidate=candidate,library=sha(args.library),
              files={},reference={},trials=[])
    try:
        select_cpus(cpus,BUDGET)
        for name in INPUTS:
            gate=check_case(args,name)
            cfg=config(args,"skarve",name,BUDGET,"http" if name=="http" else "warm-files")
            raster=Path(cfg["raster"])
            data["files"][name]=sha(raster)
            data["reference"][name]=sha(args.reference/(name+".json"))
            with (serve({raster.name:raster},0) if name=="http" else nullcontext()) as server:
                times=[]
                if server:
                    cfg.update(raster=server.url_for(raster.name))
                    times=server_clock(server)
                for rep,pos,state in schedule(name):
                    row=trial(args,cfg,state,server,times,gate)
                    data["trials"].append(dict(rep=rep,order=pos,state=state,case=name,**row))
    finally:
        os.sched_setaffinity(0,cpus)
    return data


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("work",type=Path)
    p.add_argument("output",type=Path)
    args=p.parse_args()
    with args.output.open("x") as stream:
        print(json.dumps(collect(args.work),separators=(",",":"),allow_nan=False),file=stream)

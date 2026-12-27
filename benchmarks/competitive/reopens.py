"""Post-hoc HTTP session control. Open identical paths three times per fresh worker."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import time

from access import read_reply, serve
from agreement import REG, ROOT
from effects import server_clock
from evidence import must
from reproduce import check_revision
from run import check_case, config, evaluate, runtime, select_cpus, sha

METHODS=("skarve","skarve-skv","exact-feature","exact-raster","gdal-feature","gdal-raster",
         "exactextractr","terra-latest-grid","terrio","cogzilla")
BLOCKS=[(n,b) for n in (0,20) for b in ("http","http-tuned")]
STATES=("fresh","library","local")
REPS=REG["secondary"]["repetitions"]
BUDGET=4
REOPEN=3


def scripts():
    names=("reopens.py","effects.py","worker.py","worker.R","run.py","agreement.py","access.py",
           "../sota/range_proxy.py")
    return {f:sha(ROOT/f) for f in names}


def order(boundary,i):
    group=list(STATES if boundary=="prelude" else METHODS)
    random.Random(f"{REG['seed']}/http/{boundary}/{BUDGET}/secondary/{i}").shuffle(group)
    return group


def arguments(work,candidate):
    return argparse.Namespace(work=work/"frozen",reference=work/"ref",bench=work/"gdal",r=work/"r",
                              library=work/"engine/target/release/libraster_engine.so",
                              bindings=work/"engine/bindings/python",logs=work/"reopen-logs",
                              skv=work/("skv-"+candidate[:7]),cache_mib=128,memory_mib=None,reuse_index=None,
                              r_extra=work/"r-current",tbb=work/"cpp/tbb",burn=work/"r-extra")


def prelude(payload):
    from worker import setup, once
    import skarve
    cfg=payload["remote"]
    run=setup(cfg)
    preparation=payload["state"]
    start=time.perf_counter_ns()
    result=None
    if preparation=="local":
        result=once(setup(payload["disk"]))
    elif preparation=="library":
        with skarve.Skarve():
            pass
    elif preparation!="fresh":
        raise ValueError("Unexpected client state")
    before=time.perf_counter_ns()
    remote=once(run)
    end=time.perf_counter_ns()
    print(json.dumps(dict(preparation_ns=before-start,local=result,remote=remote,before=before,end=end),
                     allow_nan=False),flush=True)


def control(args,server,times,state,gate):
    cfg=config(args,"skarve","http",BUDGET,"http")
    disk=dict(cfg,boundary="warm-files")
    cfg.update(raster=server.url_for(Path(cfg["raster"]).name))
    cmd,env=runtime(args,cfg)
    payload=json.dumps(dict(remote=cfg,disk=disk,state=state))
    server.reset_metrics()
    times.clear()
    record=json.loads(subprocess.check_output([cmd[0],"-B",__file__,"prelude",payload],
                                              env=env,cwd=args.logs,timeout=180))
    network=server.snapshot_metrics()
    start,end=record["before"],record["end"]
    first,method=times[0]
    must(start<=first<=end and network["total_requests"]==len(times) and network["body_bytes"]>0,
         "Incomplete startup control")
    remote=record["remote"]
    check=gate.check(remote["table"])
    local=gate.check(record["local"]["table"]) if record["local"] else None
    return dict(preparation_ns=record["preparation_ns"],to_first_ns=first-start,remaining_ns=end-first,
                envelope_ns=end-start,method=method,check=check,local=local,network=network,
                cpu_ms=remote["cpu_ms"],ms=remote["ms"])


def close(proc):
    try:
        proc.stdin.close()
    except BrokenPipeError:
        pass
    try:
        return proc.wait(timeout=30)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.wait()
        return -1


def session(args,server,cfg,gate):
    command,env=runtime(args,cfg)
    responses=[]
    failed=None
    with (args.logs/(cfg["engine"]+".stderr")).open("a") as log:
        begin=time.perf_counter_ns()
        with subprocess.Popen(command,env=env,cwd=args.logs,stdin=subprocess.PIPE,stdout=subprocess.PIPE,
                              stderr=log) as proc:
            try:
                for _ in range(REOPEN):
                    server.reset_metrics()
                    proc.stdin.write(b"run\n")
                    proc.stdin.flush()
                    reply=read_reply(proc,None)
                    responses.append((reply,server.snapshot_metrics()))
            except (OSError,RuntimeError,TimeoutError) as error:
                failed=type(error).__name__
            finally:
                code=close(proc)
        client_ms=(time.perf_counter_ns()-begin)/1e6
    calls=[]
    for i,(reply,network) in enumerate(responses):
        try:
            row=evaluate(dict(json.loads(reply),client_ms=client_ms),gate,cfg["boundary"])
        except (ValueError,TypeError):
            row=dict(status="failed")
        fields=("ms","cpu_ms","rss_mib","logical_read","physical_read","check","open_inputs_after")
        attempt={k:row.get(k) for k in fields}
        status=row["status"]
        if status=="ok" and (attempt["open_inputs_after"]!=0 or (i==0 and network["body_bytes"]<=0)):
            status="invalid"
        calls.append(dict(position=i+1,network=network,status=status,**attempt))
    while len(calls)<REOPEN:
        calls.append(dict(position=len(calls)+1,status="unavailable"))
    return dict(process_ms=client_ms,exit=code,failed=failed,calls=calls)


def collect(work):
    cpus=sorted(os.sched_getaffinity(0))
    candidate=check_revision((work/"engine.sha").read_text().strip())
    args=arguments(work,candidate)
    args.logs.mkdir()
    gate=check_case(args,"http")
    sources={m:Path(config(args,m,"http",BUDGET,"http")["raster"]) for m in METHODS}
    image,index=sources["skarve"],sources["skarve-skv"]
    must(set(sources.values())=={image,index} and image!=index,"Different remote objects")
    data=dict(cpus=cpus,programs=scripts(),candidate=candidate,library=sha(args.library),
              files={p.name:sha(p) for p in (image,index)},
              reference=sha(args.reference/"http.json"),sessions=[],controls=[])
    try:
        select_cpus(cpus,BUDGET)
        with serve({image.name:image},0) as server:
            times=server_clock(server)
            for i in range(REPS+1):
                for pos,state in enumerate(order("prelude",i)):
                    row=control(args,server,times,state,gate)
                    data["controls"].append(dict(rep=i,order=pos,state=state,**row))
        print("Startup controls recorded",flush=True)
        for delay,boundary in BLOCKS:
            with serve({image.name:image,index.name:index},delay) as server:
                for i in range(REPS+1):
                    for position,engine in enumerate(order(boundary,i)):
                        cfg=config(args,engine,"http",BUDGET,boundary)
                        must(cfg["raster"]==str(sources[engine]),"Input changed")
                        cfg.update(raster=server.url_for(sources[engine].name))
                        result=session(args,server,cfg,gate)
                        data["sessions"].append(dict(rep=i,order=position,delay=delay,boundary=boundary,
                                                     engine=engine,**result))
                print("Recorded",delay,boundary,flush=True)
    finally:
        os.sched_setaffinity(0,cpus)
    return data


if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="prelude":
        prelude(json.loads(sys.argv[2]))
    else:
        p=argparse.ArgumentParser(description=__doc__)
        p.add_argument("work",type=Path)
        p.add_argument("output",type=Path)
        args=p.parse_args()
        with args.output.open("x") as stream:
            print(json.dumps(collect(args.work),separators=(",",":"),allow_nan=False),file=stream)

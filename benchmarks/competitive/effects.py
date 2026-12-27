"""A paired GDAL sidecar diagnostic and a process/connection lifetime diagnostic.

These observations never replace the registered timings. The server and
client share the Linux monotonic clock. No wall timestamps are compared.
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile
import time

from access import read_reply, serve
from agreement import MANIFEST, REG, ROOT
from evidence import must, read_json
from run import Process, check_case, config, evaluate, runtime, select_cpus, sha, worker_cpus
from session_inputs import PAM, POP, SIDE

METHODS=("skarve","exact-feature","exact-raster","gdal-feature","gdal-raster",
         "exactextractr","terrio","cogzilla")
CASES=("three","thirty","retail","hex","drive")
STATES=("plain","statistics")
POLICIES=("default","new-client")
REPS=REG["secondary"]["repetitions"]
PROGRAMS=("effects.py","session_inputs.py","run.py","worker.py","worker.R","access.py",
          "agreement.py","../sota/range_proxy.py")


def order(settings,name,cpu,i):
    result=list(settings)
    random.Random(f"{REG['seed']}/{name}/effects/{cpu}/{i}").shuffle(result)
    return result


def auxiliary_order(name,cpu,i):
    return order([(k,s) for k in METHODS for s in STATES],name,cpu,i)


def sidecar(args,cpu,name,flip):
    gate=check_case(args,name)
    source=args.work/MANIFEST["rasters"][POP]["path"]
    workers={}
    with tempfile.TemporaryDirectory() as temp:
        targets={}
        for i,key in enumerate(STATES):
            path=Path(temp)/str(i^flip)/source.name
            path.parent.mkdir()
            path.hardlink_to(source)
            if key=="statistics":
                Path(str(path)+".aux.xml").write_bytes(SIDE.read_bytes())
            targets[key]=path
        must(os.path.samefile(*targets.values()),"Expected the same inode")
        try:
            for engine,state in auxiliary_order(name,cpu,0):
                cfg=config(args,engine,name,cpu,"warm-files")
                must(cfg["raster"]==str(source),"Expected the single population layer")
                cfg.update(raster=str(targets[state]))
                workers[engine,state]=Process(args,cfg)
            for i in range(REPS+1):
                for position,(engine,state) in enumerate(auxiliary_order(name,cpu,i)):
                    worker=workers[engine,state]
                    answer=evaluate(worker.call(),gate,"warm-files")
                    check=answer.get("check",{})
                    record=dict(case=name,cpus=cpu,rep=i,order=position,engine=engine,state=state,
                                path=int(targets[state].parent.name),status=answer["status"],
                                digest=check.get("answer_sha256"),error=check.get("max_scaled"))
                    for k in ("ms","cpu_ms","logical_read","physical_read"):
                        record[k]=answer.get(k)
                    if answer.get("ok"):
                        used=worker_cpus(worker.child.pid)
                        must(used and set(used)<=os.sched_getaffinity(0),"Unbounded CPU allocation")
                    yield record
            must(sha(source)==MANIFEST["rasters"][POP]["sha256"],"Changed population values")
            for key,path in targets.items():
                companion=Path(str(path)+".aux.xml")
                must((sha(companion)==PAM) if key=="statistics" else not companion.exists(),
                     "Statistics changed during measurement")
        finally:
            for worker in workers.values():
                worker.close()


def child(cfg):
    """Reuse the library and process, but open the raster and vectors on each call."""
    from worker import setup, once
    run=setup(cfg)
    for line in sys.stdin:
        if line.strip()!="run":
            raise ValueError("Unexpected client message")
        started=time.perf_counter_ns()
        result=once(run)
        result.update(before_ns=started,after_ns=time.perf_counter_ns())
        print(json.dumps(result,allow_nan=False),flush=True)


def server_clock(server):
    log=[]
    class Timed(server.RequestHandlerClass):
        def _sleep_rtt(self):
            with self.server.lock:
                log.append((time.perf_counter_ns(),self.command))
            super()._sleep_rtt()
    server.RequestHandlerClass=Timed
    return log


def lifecycle(args,delay):
    cfg=config(args,"skarve","http",4,"http")
    gate=check_case(args,"http")
    image=Path(cfg["raster"])
    with serve({image.name:image},delay) as server:
        times=server_clock(server)
        cfg["raster"]=server.url_for(image.name)
        for i in range(REPS+1):
            for position,policy in enumerate(order(POLICIES,"http",delay,i)):
                command,env=runtime(args,cfg)
                if policy=="new-client":
                    env["SKARVE_HTTP_SHARED_POOL"]="0"
                must(command[1]==str(ROOT/"worker.py"),"Unexpected client")
                command=[command[0],"-B",__file__,"child",command[-1]]
                with subprocess.Popen(command,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,
                                      cwd=args.logs) as proc:
                    try:
                        for call in range(1,4):
                            server.reset_metrics()
                            times.clear()
                            proc.stdin.write(b"run\n")
                            proc.stdin.flush()
                            result=json.loads(read_reply(proc,None))
                            metrics=server.snapshot_metrics()
                            first,method=times[0]
                            start,end=result["before_ns"],result["after_ns"]
                            check=gate.check(result.pop("table"))
                            must(start<=first<=end and len(times)==metrics["total_requests"]
                                 and metrics["body_bytes"]>0,"Incomplete transfer")
                            yield dict(delay=delay,rep=i,order=position,policy=policy,call=call,
                                       valid=check["valid"],error=check["max_scaled"],
                                       digest=check["answer_sha256"],first_method=method,
                                       to_first_ns=first-start,remaining_ns=end-first,envelope_ns=end-start,
                                       ms=result["ms"],cpu_ms=result["cpu_ms"],logical_read=result["logical_read"],
                                       heads=metrics["head_requests"],gets=metrics["get_requests"],
                                       body=metrics["body_bytes"])
                    finally:
                        proc.stdin.close()
                        try:
                            code=proc.wait(timeout=10)
                        except subprocess.TimeoutExpired:
                            proc.kill()
                            raise
                        must(code==0,"Unexpected client exit")


def run(work):
    cpus=sorted(os.sched_getaffinity(0))
    must(len(cpus)>=4 and sha(SIDE)==PAM,"Wrong resources or sidecar")
    args=argparse.Namespace(work=work/"frozen",reference=work/"ref",bench=work/"gdal",r=work/"r",
                            library=work/"engine/target/release/libraster_engine.so",
                            bindings=work/"engine/bindings/python",logs=work/"effects-logs",
                            cache_mib=128,memory_mib=None,reuse_index=None)
    args.logs.mkdir()
    raw=dict(programs={k:sha(ROOT/k) for k in PROGRAMS},library=sha(args.library),
             references={k:sha(args.reference/(k+".json")) for k in (*CASES,"http")},
             sidecar=PAM,cpus=cpus,metadata=[],http=[])
    try:
        for i,name in enumerate(CASES):
            for j,cpu in enumerate((1,4)):
                select_cpus(cpus,cpu)
                raw["metadata"].extend(sidecar(args,cpu,name,(i+j)%2))
                print("Verified sidecar inputs",name,cpu,flush=True)
        for delay in (0,20):
            raw["http"].extend(lifecycle(args,delay))
            print("Recorded process lifecycle",delay,flush=True)
    finally:
        os.sched_setaffinity(0,cpus)
    return raw


if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="child":
        child(json.loads(sys.argv[2]))
    else:
        p=argparse.ArgumentParser(description=__doc__)
        p.add_argument("work",type=Path)
        p.add_argument("output",type=Path)
        args=p.parse_args()
        with args.output.open("x") as stream:
            print(json.dumps(run(args.work),separators=(",",":"),allow_nan=False),file=stream)

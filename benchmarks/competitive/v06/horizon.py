"""Descriptive 1,024-request control, independently scheduled after fixed-zone timings."""
from pathlib import Path
import json
import os
import random
import sys
import time

from contract import encode, HERE, SEED, stamps
import design as d
import pairs
import run
import operators
from evidence import must

COUNT=1024
REPS=13


def order(cpu,rep):
    names=list(d.REUSE)
    random.Random(f"{SEED}/horizon/admin/{cpu}/{rep}").shuffle(names)
    return names


def serve(cfg):
    import lifecycle
    import worker
    from agreement import Check
    key=cfg["method"]
    book=Check(cfg["answer"],["sum"])
    prepare=(lifecycle.skarve_plan if key.startswith("plan") else
             lifecycle.reducer if key=="terrio-reducer" else lifecycle.stencil)(cfg)
    for rep,_ in enumerate(sys.stdin):
        try:
            path=None
            files=dict(cfg)
            if key in ("plan-disk","geohalo-npz"):
                path=Path(cfg["folder"])/(str(rep)+(".npz" if key=="geohalo-npz" else ".skzp"))
                files["operator"]=str(path)
            outputs=[]
            times=[]
            extra={}
            cpu=time.process_time_ns()
            begin=time.perf_counter_ns()
            one,close=prepare(extra,path)
            try:
                for _ in range(COUNT):
                    ids,cols=one(cfg["raster"])
                    outputs.append((ids,cols))
                    times.append(time.perf_counter_ns()-begin)
            finally:
                if close:
                    close()
            del one,close
            times[-1]=time.perf_counter_ns()-begin
            used=time.process_time_ns()-cpu
            peak=worker.peak_mib()
            checks=[book.check(dict(ids=ids,columns=cols)) for ids,cols in outputs]
            must(all(c["valid"] and c["slots"]==len(book.keys) for c in checks),"Incorrect sums")
            result=dict(ok=True,rep=rep,times_ns=times,cpu_ns=used,rss_mib=peak,
                        calls=len(checks),slots=sum(t["slots"] for t in checks),
                        digests=sorted({c["answer_sha256"] for c in checks}),
                        worst=max(c["max_scaled"] for c in checks),open_inputs_after=worker.kept_open(files),**extra)
            if path:
                result["file_sha256"]=lifecycle.hash_file(path)
                result["side_sha256"]=lifecycle.hash_file(path.with_suffix(".json"))
            print(encode(result),flush=True)
        except Exception as e:
            print(encode(dict(ok=False,error=f"{type(e).__name__} {e}")),flush=True)


def launch(args,cfg):
    cmd,env=pairs.launcher(args,cfg)
    must(cmd[1]==str(HERE/"lifecycle.py"),"Wrong adapter")
    cmd[1]=__file__
    return cmd,env


def execute(work):
    args=pairs.init(work)
    args.output.mkdir()
    args.logs.mkdir()
    args.launcher=launch
    inp=pairs.standard_inputs(args,"fixed","admin")
    ids=sorted(os.sched_getaffinity(0))
    must(len(ids)>=4 and len(inp.checks["all"].keys)==416,"Wrong processor or input")
    raw=stamps(work,("horizon.py","HORIZON.md",*pairs.FILES))
    raw.update(extensions=operators.fingerprint(args.operators),trials=[],raster=run.sha(inp.src),
               reference=inp.reference,geometry=inp.geometry,zones=run.sha(inp.zones))
    for cpu in d.cpu_order("fixed"):
        run.select_cpus(ids,cpu)
        jobs={}
        for name in d.REUSE:
            cfg=pairs.setup(args,"fixed",cpu,name,"admin",inp,{},"all")
            cfg["answer"]=str(args.reference/"admin.json")
            jobs[name]=run.Process(args,cfg)
        try:
            for rep in range(REPS+1):
                print("Long reuse",cpu,rep,flush=True)
                for pos,name in enumerate(order(cpu,rep)):
                    job=jobs[name]
                    row=job.call()
                    if row.get("ok"):
                        pid=job.child.pid
                        row["observed"]=run.worker_cpus(pid)
                        if name.startswith("plan"):
                            maps=Path(f"/proc/{pid}/maps").read_text().splitlines()
                            row["mapped"]=any(line.endswith(" "+str(args.library.resolve())) for line in maps)
                    raw["trials"].append(dict(engine=name,cpus=cpu,position=pos,round=rep,**row))
        finally:
            for job in jobs.values():
                job.close()
        run.select_cpus(ids,len(ids))
    return raw


if __name__=="__main__":
    if len(sys.argv)==2:
        serve(json.loads(sys.argv[1]))
    else:
        folder,dest=map(Path,sys.argv[1:])
        dest.write_text(encode(execute(folder))+"\n")

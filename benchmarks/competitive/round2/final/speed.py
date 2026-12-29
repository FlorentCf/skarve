"""One-CPU admin regression study. Only the API calls and plan lifecycle are timed."""
import json
import os
from pathlib import Path
import sys
import traceback

from target import HERE, ROOT, SHA, PREVIOUS
from schedule import schedule, OBJECTS, PATHS, ROUNDS, SEED

sys.path[:0]=[str(ROOT),str(ROOT/"v06")]
import contract
contract.HEAD,contract.BASE=SHA,PREVIOUS
import pairs
from pairs import run
from evidence import must

FILES=("speed.py","target.py","schedule.py")


def build(args,source,rows):
    """Three conversions per binary, outside the existing-file query clock."""
    folder=args[SHA].skv
    folder.mkdir()
    files={}
    for i in range(1,4):
        for pos,rev in enumerate(OBJECTS if i%2 else OBJECTS[::-1]):
            path=folder/f"{rev}-{i}.skv"
            opts={"predictor":"auto"}
            result=pairs.band_probe.build(args[rev],source.src,path,opts,1)
            must(result["status"]=="ok","Failed conversion")
            rows.append(dict(revision=rev,rep=i,order=pos,options=opts,**result))
            files[rev]={"auto":path}
    return files


def measure(work):
    ids=sorted(os.sched_getaffinity(0))
    must(ids==list(range(4)),"Expected standard worker")
    args={rev:pairs.init(work,old=rev==PREVIOUS) for rev in OBJECTS}
    current=args[SHA]
    current.output.mkdir()
    current.logs.mkdir()
    inputs={k:pairs.standard_inputs(current,k,"admin") for k in ("primary","fixed")}
    source=inputs["primary"]
    raw=pairs.identity(current,"primary",{"admin":source})
    raw.update(protocol=SEED,rounds=ROUNDS,reference=(current.reference/"admin.json").read_text(),
               tables={},extra_files={f:run.sha(HERE/f) for f in FILES})
    workers={}
    run.select_cpus(ids,1)
    try:
        paths=build(args,source,raw["builds"])
        for method in PATHS:
            panel="fixed" if method=="plan" else "primary"
            for rev in OBJECTS:
                job=args[rev]
                cfg=pairs.setup(job,panel,1,method,"admin",inputs[panel],paths[rev],"all")
                workers[method,rev]=run.Process(job,cfg)
        for rep,order,method,rev in schedule():
            proc=workers[method,rev]
            result=proc.call()
            table=result.get("table")
            gate=inputs[proc.cfg["panel"]].checks["all"]
            reply=run.evaluate(result,gate,"warm-files")
            if reply.get("ok"):
                pid=proc.child.pid
                observed=run.worker_cpus(pid)
                loaded={s.split(maxsplit=5)[-1] for s in Path(f"/proc/{pid}/maps").read_text().splitlines()
                        if s.endswith("/libraster_engine.so")}
                must(loaded=={str(args[rev].library.resolve())},"Unidentified library")
                must(observed==[ids[0]],"Worker outside budget")
                reply.update(mapped=rev,observed_cpus=observed)
                raw["tables"][reply["check"]["answer_sha256"]]=table
            raw["trials"].append(dict(rep=rep,order=order,method=method,revision=rev,**reply))
    finally:
        for proc in workers.values():
            proc.close()
        run.select_cpus(ids,len(ids))
    return raw


if __name__=="__main__":
    work,dest=map(Path,sys.argv[1:])
    try:
        raw=measure(work)
        dest.write_text(json.dumps(raw,separators=(",",":"),allow_nan=False)+"\n")
    except Exception as exc:
        last=traceback.extract_tb(exc.__traceback__)[-1]
        detail=run.safe(exc,pairs.init(work)).replace("%","%25")
        print(f"::error title=Admin parity::{type(exc).__name__} {Path(last.filename).name} {last.lineno} {detail[:180]}")
        raise

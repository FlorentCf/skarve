"""Separate same-VM direct-reader comparison of two immutable release objects."""
from __future__ import annotations

import argparse
from collections import Counter
import json
import os
from pathlib import Path
import random
import re
from statistics import median

from agreement import REG, ROOT, finite_number
from evidence import must, read_json
from inference import paired
from reproduce import CANDIDATE, check_revision
from run import Process, check_case, config, evaluate, select_cpus, sha, worker_cpus

CASES=("three","thirty","drive","hex","admin","retail")
BUDGETS=(4,1)
METHODS=("original","replacement")
REPS=REG["secondary"]["repetitions"]
BOUNDARY="warm-files"


def schedule(name,cpu):
    for i in range(REPS+1):
        order=list(METHODS)
        random.Random(f"{REG['seed']}/{name}/{BOUNDARY}/{cpu}/versions/{i}").shuffle(order)
        for pos,version in enumerate(order):
            yield i,pos,version


def programs():
    return {f:sha(ROOT/f) for f in ("agreement.py","worker.py","run.py","version_pairs.py","access.py")}


def settings(work,root):
    return argparse.Namespace(work=work/"frozen",reference=work/"ref",bench=work/"gdal",r=work/"r",
                              library=root/"engine/target/release/libraster_engine.so",
                              bindings=root/"engine/bindings/python",logs=root/"version-logs",
                              output=root/"version-results",skv=work/"skv",
                              cache_mib=128,memory_mib=None,reuse_index=None)


def assert_input(paths):
    must(len(set(paths))==1 and not Path(paths[0]+".aux.xml").exists(),
         "The two revisions must share the same TIFF without an auxiliary file")


def measure(name,cpu,args):
    gate=check_case(args[METHODS[0]],name)
    workers={k:Process(a,config(a,"skarve",name,cpu,BOUNDARY)) for k,a in args.items()}
    try:
        paths=[w.cfg["raster"] for w in workers.values()]
        assert_input(paths)
        must(workers[METHODS[0]].cfg==workers[METHODS[1]].cfg,"Different query")
        for i,pos,k in schedule(name,cpu):
            worker=workers[k]
            result=evaluate(worker.call(),gate,BOUNDARY)
            seen=[]
            if result.get("ok"):
                pid=worker.child.pid
                seen=worker_cpus(pid)
                must(seen and set(seen)<=os.sched_getaffinity(0),"Unbounded CPU allocation")
                mappings=Path(f"/proc/{pid}/maps").read_text().splitlines()
                loaded={line.split(maxsplit=5)[-1] for line in mappings if line.endswith("/libraster_engine.so")}
                must(loaded=={str(args[k].library.resolve())},"Different library loaded")
            row=dict(case=name,cpus=cpu,rep=i,order=pos,version=k,observed_cpus=seen)
            keys=("ok","status","ms","cpu_ms","rss_mib","logical_read","physical_read",
                  "client_ms","open_inputs_after","check")
            row.update({field:result.get(field) for field in keys})
            if result.get("error"):
                row["error"]=result["error"]
            yield row
        assert_input(paths)
    finally:
        for w in workers.values():
            w.close()


def run(work):
    from freeze import frozen
    roots=dict(zip(METHODS,(work/"previous",work),strict=True))
    cpus=sorted(os.sched_getaffinity(0))
    commits={k:check_revision((v/"engine.sha").read_text().strip()) for k,v in roots.items()}
    must(commits==dict(original=CANDIDATE,replacement=frozen()),"Unverified release objects")
    args={k:settings(work,v) for k,v in roots.items()}
    output=dict(commits=commits,libraries={k:sha(a.library) for k,a in args.items()},cpus=cpus,
                programs=programs(),references={n:sha(work/"ref"/(n+".json")) for n in CASES},
                boundary=BOUNDARY,cache_mib=128,trials=[])
    for a in args.values():
        a.logs.mkdir()
    try:
        for n in BUDGETS:
            select_cpus(cpus,n)
            for name in CASES:
                output["trials"].extend(measure(name,n,args))
                print("Recorded",name,n,flush=True)
    finally:
        os.sched_setaffinity(0,cpus)
    return output


def recount(trials,cpus):
    rows=iter(trials)
    for n in BUDGETS:
        for name in CASES:
            times={m:{} for m in METHODS}
            by_version={m:{} for m in METHODS}
            order={}
            for info in schedule(name,n):
                row=next(rows,None)
                must(row and (row["case"],row["cpus"])==(name,n)
                     and (row["rep"],row["order"],row["version"])==info,"Different paired schedule")
                i,position,k=info
                by_version[k][i]=row
                must(row["status"] in ("ok","invalid","failed","unavailable","timeout","unsupported"),
                     "Undeclared comparison status")
                if position==0 and i:
                    order[i]=k
                if row["status"]=="ok":
                    check=row["check"]
                    must(row["ok"] and check["valid"] and row["open_inputs_after"]==check["mismatches"]==0
                         and 0<=check["max_scaled"]<=1e-5 and re.fullmatch("[a-f0-9]{64}",check["answer_sha256"])
                         and row["observed_cpus"] and set(row["observed_cpus"])<=set(cpus[:n])
                         and all(finite_number(row[f]) and row[f]>0 for f in ("ms","rss_mib","client_ms")),
                         "Unverified observation")
                    if i:
                        times[k][i]=row["ms"]
            before,after=METHODS
            counts={k:dict(Counter(r["status"] for r in v.values())) for k,v in by_version.items()}
            out=dict(case=name,cpus=n,status=counts,original_first=list(order.values()).count(before))
            if all(group.get("ok")==REPS+1 for group in counts.values()):
                out.update(paired(times[after],times[before],"diagnostic",REPS))
                out["identical"]=sum(by_version[before][i]["check"]["answer_sha256"]==
                                     by_version[after][i]["check"]["answer_sha256"] for i in order)
                for k,group in by_version.items():
                    for field in ("ms","client_ms","cpu_ms","rss_mib","logical_read","physical_read"):
                        values=[group[i][field] for i in order]
                        fun=max if field=="rss_mib" else median
                        out[k+"_"+field]=fun(values) if all(finite_number(v) and v>=0 for v in values) else None
                    out[k+"_first_ratio"]=median(times[before][i]/times[after][i]
                                                 for i,v in order.items() if v==k)
            else:
                out.update(n=0,verdict="excluded")
            yield out
    must(next(rows,None) is None,"Extra paired observations")


def analyze(folder,candidate):
    from public_ledger import validate
    meta=validate(folder,candidate)
    report=read_json(folder/"probes.json")
    old=read_json(ROOT/"data/rc/measured/closed-63efb72/host.json")["reference"]
    must(candidate!=CANDIDATE and meta["study"]=="versions" and not meta["series"] and
         report["commits"]==dict(original=CANDIDATE,replacement=candidate)
         and report["programs"]==programs() and report["cpus"]==meta["cpu_ids"] and
         report["libraries"]==dict(original=meta["binaries"]["previous.so"],
                                   replacement=meta["binaries"]["libraster_engine.so"]) and
         report["references"]=={k:old[k] for k in CASES} and
         report["boundary"]==BOUNDARY and report["cache_mib"]==128,"Unmatched comparison")
    return list(recount(report["trials"],meta["cpu_ids"]))


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("work",type=Path)
    p.add_argument("output",type=Path)
    opts=p.parse_args()
    with opts.output.open("x") as stream:
        print(json.dumps(run(opts.work),separators=(",",":"),allow_nan=False),file=stream)

"""Verified cold and resident input pages for the nine native GeoJSON commands.

Two ordinary ledgers preserve the existing warm-up, reader order and result
gates. Each pair is adjacent. Operate only on new, private copies of inputs.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
from contextlib import ExitStack
import ctypes
import datetime
import json
import mmap
import os
from pathlib import Path
import platform
import random
import shutil
from statistics import median
import subprocess
import tempfile

from agreement import CASES, MANIFEST, REG, ROOT
from cli_io import CONTROL
from evidence import expected_order, must, read_json, rows
from inference import bounds
from native_commands import CASES_SUM, GEOMETRY_ROSTER, TERRIO_DIGEST, once, polygons
from run import check_case, emit, sha


CPUS = 4
REPS = 13
STATES = ("cold","warm")


def paired_order(case,engine,rep):
    rng = random.Random(f"{REG['seed']}/input-pages/{case}/{engine}")
    first = [*STATES]*6+[rng.choice(STATES)]
    rng.shuffle(first)
    initial = rng.choice(STATES) if rep==0 else first[rep-1]
    return (initial,"warm" if initial=="cold" else "cold")


def resident(path):
    """Query mincore without touching the pages of the private mapping."""
    size = path.stat().st_size
    pages = (size+mmap.PAGESIZE-1)//mmap.PAGESIZE
    values = (ctypes.c_ubyte*pages)()
    call = ctypes.CDLL(None,use_errno=True).mincore
    call.argtypes = [ctypes.c_void_p,ctypes.c_size_t,ctypes.POINTER(ctypes.c_ubyte)]
    call.restype = ctypes.c_int
    with path.open("rb") as f, mmap.mmap(f.fileno(),size,access=mmap.ACCESS_COPY) as mapping:
        address = ctypes.addressof(ctypes.c_char.from_buffer(mapping))
        if call(address,size,values):
            raise OSError(ctypes.get_errno(),"mincore")
    return sum(v&1 for v in values)


def prepare(paths,state,root):
    must(state in STATES,"Unknown page state")
    for path in paths:
        must(root in path.resolve().parents and path.stat().st_nlink==1,
             "Only advise the private input copies")
        with path.open("rb") as f:
            os.fsync(f.fileno())
            for _ in range(10):
                os.posix_fadvise(f.fileno(),0,0,os.POSIX_FADV_DONTNEED)
                if resident(path)==0:
                    break
            else:
                raise RuntimeError("Unable to evict all file pages")
            if state=="warm":
                while f.read(1<<20):
                    pass
    observed = [resident(p) for p in paths]
    required = [(p.stat().st_size+mmap.PAGESIZE-1)//mmap.PAGESIZE if state=="warm" else 0
                for p in paths]
    must(observed==required,"Initial page state not established")
    return observed


def names(case,engine):
    raster = CASES[case]["raster"]
    return [f"zones/{case}.gpkg",f"4/{raster}.skv" if engine=="skarve-skv"
            else MANIFEST["rasters"][raster]["path"]]


def private_inputs(args,root):
    files = {}
    for case in CASES_SUM:
        for engine in ("skarve","skarve-skv"):
            for name in names(case,engine):
                if name in files:
                    continue
                src = (args.skv if name.endswith(".skv") else args.work)/name
                dest = root/name
                dest.parent.mkdir(parents=True,exist_ok=True)
                with src.open("rb") as inp, dest.open("xb") as out:
                    shutil.copyfileobj(inp,out)
                    out.flush()
                    os.fsync(out.fileno())
                must(not dest.samefile(src) and sha(dest)==sha(src),"Different private input")
                files[name] = dict(bytes=dest.stat().st_size,sha256=sha(dest))
    return files


def verify(meta):
    must(meta["category"]=="page-cache" and meta["boundary"]=="cli-geojson"
         and meta["cpus"]==[CPUS] and meta["engines"]==GEOMETRY_ROSTER
         and meta["cases"]==CASES_SUM and meta["cache_mib"]==128
         and meta["terrio_sha256"]==TERRIO_DIGEST and meta["input_cache"] in STATES
         and tuple(meta["control"])==CONTROL and meta["page_bytes"]>=4096
         and meta["pairs"]==REPS and meta["stage"]=="secondary","Wrong page experiment")
    expected = {p for case in CASES_SUM for e in GEOMETRY_ROSTER for p in names(case,e)}
    must(set(meta["files"])==expected and all(r["bytes"]>0 for r in meta["files"].values()),
         "Missing private inputs")
    for case in CASES_SUM:
        key = CASES[case]["raster"]
        for e,wanted in (("skarve",MANIFEST["rasters"][key]["sha256"]),
                         ("skarve-skv",meta["indexes"][f"4/{key}.skv"])):
            must(meta["files"][names(case,e)[1]]["sha256"]==wanted,"Different private raster")


def verify_pages(meta,row):
    case,engine,state = row["workload"],row["engine"],meta["input_cache"]
    unit = meta["page_bytes"]
    total = [(meta["files"][p]["bytes"]+unit-1)//unit for p in names(case,engine)]
    must(row["input_cache"]==state and
         row["within_pair"]==paired_order(case,engine,row["rep"]).index(state),
         "Changed cache condition or execution order")
    must(row["before"]==([0,0] if state=="cold" else total)
         and all(type(n) is int and 0<=n<=limit for n,limit in zip(row["after"],total,strict=True)),
         "Incorrect input page state")
    if row["ok"]:
        must(row["logical_read"]>0 and row["physical_read"]>=0,"Missing native I/O counters")


def paired_trials(cold,warm):
    left,right = [read_json(p/"host.json") for p in (cold,warm)]
    verify(left)
    verify(right)
    must(left["input_cache"]=="cold" and right==dict(left,input_cache="warm"),
         "Different host, inputs or setup for file cache pairs")
    plan = ((w,rep,i,e) for w in CASES_SUM for rep in range(REPS+1)
            for i,e in enumerate(expected_order(left,w,CPUS,rep)))
    for key,a,b in zip(plan,rows(cold/"trials.jsonl"),rows(warm/"trials.jsonl"),strict=True):
        for m,r in ((left,a),(right,b)):
            must((r["workload"],r["rep"],r["order"],r["engine"])==key
                 and r["cpus"]==CPUS,"Incomplete or misordered file cache experiment")
            verify_pages(m,r)
        yield a,b


def changes(cold,warm):
    groups = defaultdict(list)
    for a,b in paired_trials(cold,warm):
        groups[a["workload"],a["engine"]].append((a,b))
    for (case,engine),pairs in groups.items():
        valid = all(r["ok"] and r["status"]=="ok" and r["check"]["valid"] for p in pairs for r in p)
        first = [a["within_pair"]==0 for a,b in pairs[1:]]
        row = dict(cold=cold.name,warm=warm.name,case=case,engine=engine,cpus=CPUS,
                   eligible=valid,cold_first=sum(first),warm_first=REPS-sum(first))
        if valid:
            samples = pairs[1:]
            values = [a["time_ms"]/b["time_ms"] for a,b in samples]
            row.update(ratio=median(values),pointwise=bounds(values),
                       ratio_cold_first=median(x for x,t in zip(values,first) if t),
                       ratio_warm_first=median(x for x,t in zip(values,first) if not t),
                       identical=sum(a["check"]["answer_sha256"]==b["check"]["answer_sha256"]
                                     for a,b in samples))
            for j,state in enumerate(STATES):
                for field in ("time_ms","physical_read","logical_read"):
                    row[state+"_"+field] = median(p[j][field] for p in samples)
                for k,kind in enumerate(("zones","raster")):
                    row[state+"_"+kind+"_pages_after"] = median(p[j]["after"][k] for p in samples)
        yield row


def measure(args,root):
    allowed = sorted(os.sched_getaffinity(0))
    must(len(allowed)>=CPUS,"Four CPUs required")
    os.sched_setaffinity(0,allowed[:CPUS])
    files = private_inputs(args,root)
    control = list(map(int,subprocess.check_output([args.meter,"--control"],text=True).split()))
    meta = dict(commit=args.sha,cpus=[CPUS],cpu_ids=allowed,stage="secondary",cases=CASES_SUM,
                boundary="cli-geojson",category="page-cache",engines=GEOMETRY_ROSTER,cache_mib=128,
                pairs=REPS,files=files,control=control,page_bytes=mmap.PAGESIZE,
                library_sha256=sha(args.library),binary_sha256=sha(args.binary),
                exact_sha256=sha(args.exact),terrio_sha256=sha(args.terrio),
                gdal_sha256=sha(args.bench/"bin/gdal"),meter_sha256=sha(args.meter),
                registration=sha(ROOT/"registration.json"),holdout=sha(ROOT/"holdout.json"),
                scripts={s:sha(ROOT/s) for s in ("page_cache.py","native_commands.py","cli_io.c","cli_io.py")},
                reference={w:sha(args.reference/f"{w}.json") for w in CASES_SUM},
                indexes={p:v["sha256"] for p,v in files.items() if p.endswith(".skv")},
                cpu_model=next(s.split(":")[-1].strip() for s in Path("/proc/cpuinfo").read_text().splitlines()
                               if s.startswith("model name")),platform=platform.platform(),
                started=datetime.datetime.now(datetime.timezone.utc).isoformat())
    run = argparse.Namespace(**{**vars(args),"work":root,"skv":root})
    args.logs.mkdir(parents=True,exist_ok=True)
    with ExitStack() as stack:
        streams = {}
        for state,path in zip(STATES,(args.output,args.companion)):
            info = dict(meta,input_cache=state)
            verify(info)
            path.mkdir(parents=True,exist_ok=False)
            (path/"host.json").write_text(json.dumps(info,indent=2)+"\n")
            streams[state] = stack.enter_context((path/"trials.jsonl").open("x"))
        for case in CASES_SUM:
            gate = check_case(args,case)
            shape = polygons(args.work/"zones"/f"{case}.geojson")[1]
            unavailable = {}
            for rep in range(REPS+1):
                for i,engine in enumerate(expected_order(meta,case,CPUS,rep)):
                    paths = [root/name for name in names(case,engine)]
                    for position,state in enumerate(paired_order(case,engine,rep)):
                        before = prepare(paths,state,root)
                        result = unavailable.get((engine,state)) or once(run,engine,case,CPUS,gate,shape)
                        after = [resident(p) for p in paths]
                        r = dict(workload=case,engine=engine,cpus=CPUS,rep=rep,order=i,planned=REPS,
                                 stage=meta["stage"],boundary=meta["boundary"],input_cache=state,
                                 within_pair=position,before=before,after=after,**result)
                        verify_pages(dict(meta,input_cache=state),r)
                        emit(streams[state],r)
                        if rep==0 and not result["ok"]:
                            unavailable[engine,state] = dict(ok=False,status="unavailable",
                                                            error="No successful warm-up")
                print(case,rep,"complete",flush=True)
    must(all(sha(root/k)==v["sha256"] for k,v in files.items()),"Input changed during measurement")


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--check",action="store_true")
    p.add_argument("--sha")
    for key in ("work","skv","reference","output","companion","logs","meter","bench","tbb",
                "binary","exact","terrio","library"):
        p.add_argument("--"+key,type=lambda x:Path(x).resolve(),required=key in ("output","companion"))
    args = p.parse_args()
    if args.check:
        result = list(changes(args.companion,args.output))
        print(len(result),"configurations,",sum(r["eligible"] for r in result),"paired and valid")
    else:
        with tempfile.TemporaryDirectory() as tmp:
            measure(args,Path(tmp).resolve())

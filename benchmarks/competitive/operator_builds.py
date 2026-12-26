"""Independent fixed-grid and fixed-zone construction prices, charged once per plan."""
from __future__ import annotations

import argparse
import datetime
import json
import os
from pathlib import Path
import subprocess
import sys
import time

from agreement import CASES, REG, ROOT, fields
from operators import CACHED, apply, fingerprint, imports, load_npz, prepare, store_npz
from run import check_case, config, emit, runtime, sha
from worker import counters, peak_mib


def destination(folder, n, name, rep=None):
    return folder/str(n)/f"{name}-{rep or REG['secondary']['compile_reps']}.npz"


def resident_mib():
    for line in Path("/proc/self/status").read_text().splitlines():
        if line.startswith("VmRSS:"):
            return int(line.split()[1])/1024
    raise RuntimeError("Linux memory counters required")


def measure(cfg, dest):
    import rasterio
    engine = cfg["engine"]
    imports(engine)
    disk = engine.endswith("-npz")
    before = counters()
    rss = resident_mib()
    cpu, start = time.process_time_ns(), time.perf_counter_ns()
    with rasterio.open(cfg["raster"]) as src:
        plan = prepare(cfg, src)
    size = store_npz(plan, dest) if disk else 0
    elapsed = (time.perf_counter_ns()-start)/1e6
    used = (time.process_time_ns()-cpu)/1e6
    after = counters()
    metrics = dict(bytes=size, ms=elapsed, cpu_ms=used, rss_mib=peak_mib(),
                   rss_before_mib=rss, rss_after_mib=resident_mib())
    for k,out in {"rchar":"logical_read", "read_bytes":"physical_read", "write_bytes":"physical_write"}.items():
        metrics[out] = after[k]-before[k] if k in before and k in after else None
    if disk:
        plan = load_npz(dest)
        metrics.update(sha256=sha(dest), meta_sha256=sha(dest.with_suffix(".json")))
    with rasterio.open(cfg["raster"]) as src:
        ids, columns, _ = apply(plan, src, engine)
    metrics["table"] = dict(ids=ids, columns=columns)
    emit(sys.stdout, metrics)


def register(args, meta):
    meta["operators"] = fingerprint(args.operators)
    for k in ("operators.py","operator_builds.py","sparse_trials.py"):
        meta["scripts"][k] = sha(ROOT/k)
    if "geohalo-npz" in args.engines:
        files = {}
        for case in args.cases:
            for n in args.cpus:
                path = destination(args.operator_data, n, case)
                if path.exists() and path.with_suffix(".json").exists():
                    files[f"{n}/{case}"] = [sha(path), sha(path.with_suffix(".json"))]
        meta["operator_files"] = files


def checked(folder, meta):
    from evidence import must, read_json, rows

    if not folder:
        return {}
    host = read_json(folder/"host.json")
    for key in ("holdout", "cpu_ids", "operators"):
        must(meta[key] == host[key], f"Operator build {key} mismatch")
    for script in ("operators.py", "operator_builds.py", "sparse_trials.py"):
        must(host["scripts"][script] == meta["scripts"][script], f"Changed script {script}")
    for case in meta["cases"]:
        must(host["reference"][case] == meta["reference"][case], f"Changed reference for {case}")
    items = list(rows(folder/"builds.jsonl"))
    costs = {}
    for key in set(CACHED).intersection(meta["engines"]):
        costs[key] = {}
        for name in meta["cases"]:
            for cpu in meta["cpus"]:
                group = sorted((r for r in items if (r["engine"],r["cpus"],r["case"]) == (key,cpu,name)),
                               key=lambda r:r["rep"])
                must([r["rep"] for r in group] == list(range(1, REG["secondary"]["compile_reps"]+1)),
                     f"Operator build schedule {key} {cpu} {name}")
                if not all(r["status"] == "ok" and r["check"]["valid"] for r in group):
                    continue
                last = group[-1]
                if key == "geohalo-npz":
                    must(meta["operator_files"][f"{cpu}/{name}"] == [last["sha256"],last["meta_sha256"]],
                         f"Operator file {cpu} {name} has changed")
                costs[key][cpu,name] = dict(costs=[r["ms"] for r in group], bytes=last["bytes"],
                                             original=last["original"])
    return costs


def build(args):
    ids = sorted(os.sched_getaffinity(0))
    if len(set(args.cases)) != len(args.cases) or len(set(args.cpus)) != len(args.cpus):
        raise ValueError("Duplicate schedule")
    if min(args.cpus) < 1 or max(args.cpus)>len(ids):
        raise ValueError("Unavailable budget")
    if any(fields(name)!=["sum"] for name in args.cases):
        raise ValueError("Only one-band sums")
    args.cache_mib = 128
    args.engines = list(CACHED)
    args.output.mkdir(exist_ok=True, parents=True)
    gates = {name:check_case(args,name) for name in args.cases}
    meta = dict(holdout=sha(ROOT/"holdout.json"), cpu_ids=ids, cpus=args.cpus, cases=args.cases,
                engines=args.engines, started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                reference={name:sha(args.reference/f"{name}.json") for name in args.cases}, scripts={})
    register(args, meta)
    meta.pop("operator_files",None)
    with (args.output/"host.json").open("x") as stream:
        print(json.dumps(meta,indent=2),file=stream)
    with (args.output/"builds.jsonl").open("x") as out:
        for name in args.cases:
            for n in args.cpus:
                os.sched_setaffinity(0,ids[:n])
                for i in range(1,REG["secondary"]["compile_reps"]+1):
                    for key in args.engines:
                        path = destination(args.operator_data,n,name,i)
                        path.parent.mkdir(exist_ok=True,parents=True)
                        cfg = config(args,key,name,n,"warm-files")
                        _,env = runtime(args,cfg)
                        command = [sys.executable,__file__,"measure",json.dumps(cfg),path]
                        try:
                            result = subprocess.run(command, env=env, capture_output=True, check=True, timeout=180)
                            record = json.loads(result.stdout)
                            check = gates[name].check(record.pop("table"))
                            record.update(status="ok" if check["valid"] else "invalid", check=check)
                        except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as exc:
                            record = dict(status="timeout" if isinstance(exc,subprocess.TimeoutExpired) else "failed")
                            print((exc.stderr or b"")[-500:],file=sys.stderr)
                        print(key,name,n,i,record["status"],flush=True)
                        emit(out,dict(case=name,cpus=n,engine=key,rep=i,original=Path(cfg["zones"]).stat().st_size,
                                      raster=CASES[name]["raster"],**record))


if __name__=="__main__":
    if sys.argv[1:2]==["measure"]:
        measure(json.loads(sys.argv[2]),Path(sys.argv[3]))
    else:
        parser = argparse.ArgumentParser(description=__doc__)
        for field in ("operators","operator-data","work","output","reference"):
            parser.add_argument("--"+field,type=lambda v:Path(v).resolve(),required=True)
        parser.add_argument("--cases",choices=CASES,nargs="+",required=True)
        parser.add_argument("--cpus",type=int,nargs="+",default=[4])
        build(parser.parse_args())

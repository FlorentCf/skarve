"""Nested store catchments, balancing CPU order within each batch size.

One open-to-table call per setting and round. The same worker keeps the
same CPU set throughout. All open file handles must be released every time.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
from datetime import datetime, timezone
import hashlib
from itertools import permutations
import json
import os
from pathlib import Path
import platform
import random
from statistics import median
import tempfile

from agreement import CASES, MANIFEST, REG, ROOT, Check
from evidence import expected_order, must, read_json, rows
from inference import bounds
from run import Process, check_case, config, emit, evaluate, select_cpus, sha, worker_cpus


BUDGETS = [1,2,4]
READERS = ["skarve","exact-feature","exact-raster","gdal-feature","gdal-raster","terrio","cogzilla"]
ENGINES = [*READERS,"skarve-skv",*(e+"-cog" for e in READERS)]
DESIGN = {f"stores_{n}": dict(label=f"First {n} proxy store"+("s" if n>1 else ""),
             profile="sum",mode="batch",bands=1,count=n,width=1,raster="pop.tif")
          for n in (1,2,4,8,16,32,64,128,256)}
SCRIPTS = ("nested.py","run.py","worker.py","retile.py","agreement.py","evidence.py","access.py")
RECEIPT = ROOT/"data/definitions/nested.json"
# Reuse the exact artifact of `tiles` and its build ledger. The driver
# revision 63fdf0a predates the addition of more optional COG recipes.
COG_BUILDER = "8ce8ad13b8a509e641fa3e18e6c51417383c5253a02224a086ce8d596201c35b"


def encoded(value):
    return json.dumps(value,allow_nan=False,separators=(",",":")).encode()


def setup(args,root):
    """Reuse the original answer rows. Verify every ID and every vertex."""
    import pyogrio
    import shapely
    gate = check_case(args,"retail")
    source = read_json(args.work/"zones/retail.geojson")["features"]
    original = args.reference/"retail.json"
    truth = read_json(original)
    must(gate.keys==list(truth) and len(source)==len(truth)==256,"Unexpected retail source")
    frame = pyogrio.read_dataframe(args.work/"zones/retail.gpkg",layer="zones")
    receipt = dict(geometry=CASES["retail"]["geojson_sha256"],answers=sha(original),sizes={})
    gates = {}
    for case,spec in DESIGN.items():
        n = spec["count"]
        zone = root/(case+".gpkg")
        table = root/(case+".json")
        pyogrio.write_dataframe(frame.iloc[:n],zone,layer="zones",driver="GPKG")
        check = pyogrio.read_dataframe(zone,layer="zones")
        keys = gate.keys[:n]
        must(list(check.zone_id)==keys and check.crs==frame.crs and
             shapely.equals_exact(check.geometry.values,frame.geometry.values[:n],0).all(),
             "Changed zone after writing nested input")
        table.write_bytes(encoded({k:truth[k] for k in keys}))
        gates[case] = Check(table,["sum"])
        must(gates[case].keys==keys and gates[case].expects==gate.expects[:n] and
             gates[case].empty==gate.empty[:n],"Wrong answer subset")
        receipt["sizes"][case] = dict(count=n,answers=sha(table),
                         features=hashlib.sha256(encoded(source[:n])).hexdigest())
    return gates,receipt


def orders(case,rep):
    rng = random.Random(f"{REG['seed']}/nested/{case}/budgets")
    choices = list(permutations(BUDGETS))
    plan = choices*2+[rng.choice(choices)]
    rng.shuffle(plan)
    return plan[rep-1] if rep else rng.choice(choices)


def blocks(meta):
    for rep in range(meta["pairs"]+1):
        order = list(meta["cases"])
        random.Random(f"{REG['seed']}/nested/{rep}/sizes").shuffle(order)
        for size_order,case in enumerate(order):
            for cpu_order,cpu in enumerate(orders(case,rep)):
                if cpu in meta["cpus"]:
                    yield rep,case,size_order,cpu,cpu_order


def verify(meta):
    must(meta["category"]=="nested" and meta["cases"]==list(DESIGN)
         and meta["boundary"]=="warm-files" and meta["engines"]==ENGINES
         and meta["cpus"]==BUDGETS and meta["cache_mib"]==128
         and meta["reuse_index"]==4 and set(meta["indexes"])=={"4/pop.tif.skv"}
         and meta["cog_builder"]==COG_BUILDER and set(meta["cog_files"])=={"4/pop.tif"} and meta["pairs"]==13
         and meta["stage"]=="secondary","Unexpected nested retail experiment")
    reference = read_json(RECEIPT)
    must(meta["nested"]==reference and reference["geometry"]==CASES["retail"]["geojson_sha256"]
         and meta["reference"]=={"retail":reference["answers"]}
         and set(meta["inputs"])==set(DESIGN)
         and all(r["bytes"]>0 and len(r["sha256"])==64 for r in meta["inputs"].values()),
         "Unverified nested batch inputs")


def check_schedule(meta,records):
    """Check all levels of randomization, including missing or extra trials."""
    verify(meta)
    plan = ((i,w,j,n,k,l,e)for i,w,j,n,k in blocks(meta)
            for l,e in enumerate(expected_order(meta,w,n,i)))
    for scheduled,r in zip(plan,records,strict=True):
        observed = tuple(r[k] for k in ("rep","workload","size_order","cpus","cpu_order","order","engine"))
        must(scheduled==observed,"Incorrect store batch order")
        if r["ok"]:
            must(r["assigned_cpus"]==meta["cpu_ids"][:r["cpus"]] and r["observed_cpus"]
                 and set(r["observed_cpus"])<=set(r["assigned_cpus"]),"Unexpected CPU assignment")
        yield r


def contrasts(report,folder):
    """Paired throughput change for additional cores or a doubled batch."""
    meta = read_json(folder/"host.json")
    readings = defaultdict(dict)
    for r in check_schedule(meta,rows(folder/"trials.jsonl")):
        if r["rep"]:
            readings[r["engine"],r["workload"],r["cpus"]][r["rep"]] = r
    cells = {(c["engine"],c["case"],c["cpus"]):c for c in report["cells"]}
    must(len(readings)==len(cells)==len(report["cells"]) and set(readings)==set(cells),
         "Incomplete batch scaling comparison")

    def compare(engine,w1,n1,w2,n2):
        x,y = (engine,w1,n1),(engine,w2,n2)
        first,second = cells[x],cells[y]
        counts = [DESIGN[w]["count"] for w in (w1,w2)]
        row = dict(series=report["name"],engine=engine,comparison="cpus" if w1==w2 else "batch",
                   cpus_from=n1,cpus_to=n2,zones_from=counts[0],zones_to=counts[1],
                   initial_status=first["status"],final_status=second["status"],
                   eligible=first["eligible"] and second["eligible"])
        if row["eligible"]:
            a,b = readings[x],readings[y]
            factor = counts[1]/counts[0]
            must(set(a)==set(b)==set(range(1,14)),"Missing round in scaling data")
            ratios = [factor*a[i]["time_ms"]/b[i]["time_ms"] for i in a]
            row.update(throughput_ratio=median(ratios),pointwise=bounds(ratios),
                       initial_ms=first["ms"],final_ms=second["ms"],
                       initial_cpu_ms=first["cpu_ms"],final_cpu_ms=second["cpu_ms"],
                       initial_zones_s=1000*counts[0]/first["ms"],final_zones_s=1000*counts[1]/second["ms"],
                       faster_rounds=sum(v>1 for v in ratios))
        return row
    for engine in ENGINES:
        for case in DESIGN:
            for a,b in ((1,2),(1,4),(2,4)):
                yield compare(engine,case,a,case,b)
        for n in BUDGETS:
            for a,b in zip(DESIGN,list(DESIGN)[1:]):
                yield compare(engine,a,n,b,n)


def run(args,root,gates,receipt):
    ids = sorted(os.sched_getaffinity(0))
    diagnostic = args.stage=="diagnostic"
    cpus = [1] if diagnostic else BUDGETS
    info = dict(category="nested",commit=args.sha,cpus=cpus,cpu_ids=ids,engines=ENGINES,
                cases=list(DESIGN),cache_mib=128,stage=args.stage,boundary="warm-files",
                pairs=0 if diagnostic else REG["secondary"]["repetitions"],reuse_index=4,
                started=datetime.now(timezone.utc).isoformat(),platform=platform.platform(),
                cpu_model=next(s.split(":")[-1].strip() for s in Path("/proc/cpuinfo").read_text().splitlines()
                               if s.startswith("model name")),library_sha256=sha(args.library),
                holdout=sha(ROOT/"holdout.json"),registration=sha(ROOT/"registration.json"),
                scripts={s:sha(ROOT/s) for s in SCRIPTS},reference={"retail":receipt["answers"]},
                indexes={"4/pop.tif.skv":sha(args.skv/"4/pop.tif.skv")},
                cog_builder=read_json(args.cog_build/"host.json")["program"],
                cog_files={"4/pop.tif":sha(args.cog/"4/pop.tif")},nested=receipt,
                inputs={k:dict(bytes=p.stat().st_size,sha256=sha(p)) for k in DESIGN
                        for p in (root/(k+".gpkg"),)})
    must(receipt==read_json(RECEIPT),"Different nested retail inputs")
    if not diagnostic:
        verify(info)
    args.output.mkdir(parents=True,exist_ok=False)
    args.logs.mkdir(parents=True,exist_ok=True)
    (args.output/"host.json").write_text(json.dumps(info,indent=2)+"\n")
    args.cache_mib,args.memory_mib,args.reuse_index,args.rtt_ms = 128,None,4,None
    workers,unavailable = {},{}
    alias = root/"current.gpkg"
    for cpu in cpus:
        for engine in ENGINES:
            cfg = config(args,engine,"retail",cpu,info["boundary"])
            if engine.endswith("-cog"):
                cfg["raster"] = str(args.cog/"4/pop.tif")
            cfg["zones"] = str(alias)
            workers[cpu,engine] = Process(args,cfg)
    try:
        with (args.output/"trials.jsonl").open("x") as stream:
            for rep,case,size_order,cpu,cpu_order in blocks(info):
                select_cpus(ids,cpu)
                source = root/(case+".gpkg")
                # Only private inputs are linked. The alias opens a new inode
                # at a size change. All prior workers have closed the file.
                if not alias.exists() or not source.samefile(alias):
                    os.link(source,root/"next.gpkg")
                    os.replace(root/"next.gpkg",alias)
                must(source.samefile(alias),"Different GeoPackage")
                for i,engine in enumerate(expected_order(info,case,cpu,rep)):
                    worker = workers[cpu,engine]
                    reply = unavailable.get((cpu,case,engine))
                    if reply is None:
                        reply = evaluate(worker.call(),gates[case],info["boundary"])
                    if reply.get("ok"):
                        observed = worker_cpus(worker.child.pid)
                        must(observed and set(observed)<=set(ids[:cpu]),"Worker outside CPU budget")
                        reply.update(assigned_cpus=ids[:cpu],observed_cpus=observed)
                    emit(stream,dict(workload=case,rep=rep,cpus=cpu,engine=engine,order=i,
                                     size_order=size_order,cpu_order=cpu_order,planned=info["pairs"],
                                     stage=args.stage,boundary=info["boundary"],**reply))
                    if rep==0 and not reply["ok"]:
                        unavailable[cpu,case,engine] = dict(ok=False,status="unavailable",
                                                            error="No successful warm-up")
                print(rep,case,cpu,"complete",flush=True)
    finally:
        for w in workers.values():
            w.close()
        os.sched_setaffinity(0,ids)
    must(all(sha(root/(k+".gpkg"))==v["sha256"] for k,v in info["inputs"].items()),
         "Nested input changed during experiment")


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for name in ("work","skv","cog","reference","library","bindings","bench","output","logs"):
        p.add_argument("--"+name,type=lambda s:Path(s).resolve(),required=name in ("work","reference","output"))
    p.add_argument("--stage",choices=("diagnostic","inputs","secondary"),required=True)
    p.add_argument("--cog-build",type=Path)
    p.add_argument("--sha")
    args = p.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        gates,receipt = setup(args,root)
        if args.stage=="inputs":
            with args.output.open("x") as stream:
                print(json.dumps(receipt,indent=2),file=stream)
        else:
            run(args,root,gates,receipt)

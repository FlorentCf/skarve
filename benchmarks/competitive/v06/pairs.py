"""Public supplementary blocks for d4207ab and 3071aa4. No engine process in the monitor."""
from argparse import Namespace
import copy
import random
import json
import os
from pathlib import Path
import sys
import traceback

from contract import HEAD, BASE, HERE, encode, stamps, digest
import design as d
from agreement import CASES, FIELDS, MANIFEST, ROOT, Check
from evidence import must, read_json
import band_probe
import changing
import grid_reference
import operator_builds
import operators
import run

FILES = ("pairs.py", "contract.py", "design.py", "lifecycle.py", "../agreement.py",
         "../access.py", "../run.py", "../worker.py", "../worker.R", "../operators.py",
         "../band_worker.py", "../band_probe.py", "../changing.py", "../grid_api.py",
         "../grid_reference.py", "../sparse_trials.py", "../gdal_burn.py", "../operator_builds.py")


def init(work, old=False):
    base = work/"previous" if old else work
    engine = base/"engine"
    return Namespace(work=work/"frozen", reference=work/"ref", output=work/"out",
                     library=engine/"target/release/libraster_engine.so", bindings=engine/"bindings/python",
                     r=work/"r", bench=work/"gdal", skv=work/"skv", logs=work/"experiment-logs",
                     memory_mib=None, cache_mib=128, reuse_index=None, launcher=launcher, root=work,
                     coverage_trials=work/"rust-extensions", coverage_current=work/"new-burn",
                     operators=work/"weights/libs", operator_data=work/"operator-data",
                     burn_prefix=work/"burn-env", burn_plugin=work/"gdal-burn",
                     r_extra=work/"r-current", tbb=work/"cpp/tbb", cbr=work/"cbr-R",
                     gridburn=work/"r-grid", burn=work/"r-extra", geos_grid=work/"geos_grid.so",
                     duck_spatial=work/"dds/libs", zonal_root=work)


def launcher(args, cfg):
    method, panel = cfg["method"], cfg["panel"]
    version = init(args.root, old=True) if method.startswith("rc-") else args
    if method=="zonal-r":
        return changing.zonal_launcher(args,cfg)
    cmd, env = run.runtime(version, cfg)
    if panel in d.BANDS and method not in d.PLANS:
        from stacks import launch
        return launch(cmd, env, cfg)
    if method.startswith("plan") or panel=="fixed" or method in d.REUSE:
        must(cmd[1]==str(ROOT/"worker.py"), "Expected the Python driver")
        cmd[1] = str(HERE/"lifecycle.py")
        env["PYTHONPATH"] = str(ROOT)+(":"+env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
    return cmd, env


def standard_inputs(args, panel, name):
    source = d.GRIDS[name] if panel=="arrivals" else name
    gate = run.check_case(args, source)
    spec = CASES[source]
    doc = MANIFEST["rasters"][spec["raster"]]
    data = args.work/doc["path"]
    f = args.reference/(source+".json")
    must(run.sha(f)==read_json(ROOT/"data/definitions/planar.json")[source]["sha256"], "Wrong reference")
    paths = []
    if panel=="arrivals":
        base=args.root/"changing"
        paths=[base/(k+".tif") for k in grid_reference.FIELDS]
        for k,path in zip(grid_reference.FIELDS, paths, strict=True):
            must(run.sha(path)==grid_reference.FILES[k]["sha256"], "Changed layer")
        data = paths[0]
        f = base/(name+".json")
        must(run.sha(f)==read_json(ROOT/"data/definitions/grid.json")["answers"][name]["sha256"],
             "Changing reference changed")
        combined = Check(f, ["sum"]*len(paths))
        must(gate.keys==combined.keys, "Changing features differ")
        gate=combined
    if panel=="fixed":
        combined = args.output/(source+".json")
        combined.write_text(json.dumps({k:v*4 for k,v in read_json(f).items()}, allow_nan=False))
        gate=Check(combined, ["sum"]*4)
    import rasterio
    with rasterio.open(data) as fsrc:
        dtype=fsrc.dtypes[0]
    return Namespace(src=data, zones=args.work/"zones"/(source+".gpkg"), source=source,
                     key=spec["raster"], dtype=dtype, n=doc["bands"], paths=list(map(str, paths)),
                     fields=FIELDS[spec["stats"]], crs=doc["crs"], checks={"all":gate},
                     reference=run.sha(f), geometry=spec["geojson_sha256"])


def prepare_files(args, panel, inp, cpu, builds):
    by_key = {}
    out = args.skv/str(cpu)/inp.key
    out.mkdir(parents=True)
    for rep in range(1, d.BUILDS+1):
        for pos, key in enumerate(d.order(panel,inp.key,inp.n,cpu,rep)):
            config = d.recipes(panel,inp.n)[key]
            path = out/(key+str(rep)+".skv")
            reader = init(args.root, old=True) if key=="rc-skv" else args
            result = band_probe.build(reader, inp.src, path, config, cpu)
            builds.append(dict(key=key, cpus=cpu, source=inp.key, rep=rep, order=pos,
                               options=config, **result))
            if rep==d.BUILDS:
                by_key[key]=path
            elif path.exists():
                path.unlink()
    return by_key


def setup(args, panel, cpu, method, name, inp, paths, shape):
    layout = panel in d.BANDS
    if method in ("direct","rc-direct",*d.PLANS,"plan-disk"):
        driver = "skarve"
    elif method in paths:
        driver = "skarve-skv"
    else:
        driver = method
    if layout:
        from stacks import config
        cfg = config(method,driver,cpu,shape,inp)
    else:
        # run.config normally looks up a conventional SKV file or NPZ.
        # This block supplies its own verified build or creates NPZ on the clock.
        key = "skarve" if driver in ("skarve-skv","skarve-preload-skv") else driver
        cfg = run.config(args,key,inp.source,cpu,d.boundary(panel))
        cfg.update(engine=driver, raster=str(inp.src))
        if driver=="geohalo-npz":
            cfg.pop("operator",None)
        if inp.paths:
            cfg.update(grid_files=inp.paths)
    entry = "auto" if method in ("plan-skv","skarve-preload-skv") else method
    if entry in paths:
        cfg["raster"] = str(paths[entry])
    if method in ("geohalo-npz","plan-disk"):
        target = args.output/f"{panel}-{name}-{cpu}-{method}"
        target.mkdir()
        cfg["folder"] = str(target)
    return dict(cfg, method=method, panel=panel)


def inputs(args, panel):
    if panel in d.BANDS:
        import stacks
        return stacks.prepare(args,panel)
    return {name:standard_inputs(args, panel, name) for name in d.CASES_BY_GROUP[panel]}


def identity(args, panel, items):
    files = FILES
    if panel in d.BANDS:
        files += ("stacks.py", "selections.py", "fixtures.py")
    raw = stamps(args.root,files)
    raw.update(panel=panel, sources={}, extensions=operators.fingerprint(args.operators),
               trials=[], builds=[], operators=[])
    for name,i in items.items():
        raw["sources"][name]=dict(source=i.key, raster=run.sha(i.src), geometry=i.geometry,
                                  zones=run.sha(i.zones), reference=i.reference, bands=i.n,
                                  dtype=i.dtype, fields=i.fields, crs=i.crs,
                                  count=len(i.checks["all"].keys))
    if panel=="primary":
        from session_inputs import PAM, POP
        path=args.work/MANIFEST["rasters"][POP]["path"]
        raw["auxiliary"]=run.sha(str(path)+".aux.xml")
        must(raw["auxiliary"]==PAM,"Wrong population sidecar")
    if panel=="arrivals":
        raw["zonal"]=dict(source=run.sha(args.root/"zonal.tar.gz"),
                          installed=run.sha(args.root/"zonal-lib/zonal/R/zonal.rdb"))
        must(raw["zonal"]["source"]==changing.ZONAL_SOURCE, "Unverified zonal")
        raw["layers"]={k:v["sha256"] for k,v in grid_reference.FILES.items()}
    for key,path in {"cbr":args.cbr/"cbr/libs/cbr.so",
                     "current":args.coverage_current/"coverage_trials.so",
                     "original":args.coverage_trials/"coverage_trials.so",
                     "burn":args.burn_plugin/"gdal_BURN.so",
                     "parquet":args.burn_prefix/"lib/gdalplugins/ogr_Parquet.so"}.items():
        if path.is_file():
            raw["extensions"][key] = run.sha(path)
    return raw


def block(args, group, workload, cpu, configs, gate):
    """Same Process, evaluate and clock as run.rounds. Also check live binary mappings."""
    assigned = sorted(os.sched_getaffinity(0))
    must(len(assigned)==cpu, "Wrong parent affinity")
    workers = {key: run.Process(args,cfg) for key,cfg in configs.items()}
    plan, stage, boundary = d.reps(group), d.series(group), d.boundary(group)
    seed = f"{run.REG['seed']}/{workload}/{boundary}/{cpu}/{stage}"
    print(group,workload,cpu,flush=True)
    try:
        for i in range(plan+1):
            order=list(workers)
            random.Random(f"{seed}/{i}").shuffle(order)
            for pos,method in enumerate(order):
                worker=workers[method]
                reply=run.evaluate(worker.call(),gate,boundary)
                if boundary!="cold" and reply.get("ok"):
                    pid=worker.child.pid
                    observed=run.worker_cpus(pid)
                    must(observed and set(observed)<=set(assigned), "Unexpected thread affinity")
                    reply.update(assigned_cpus=assigned, observed_cpus=observed)
                    if configs[method]["engine"].startswith("skarve"):
                        previous=method.startswith("rc-")
                        intended=init(args.root, old=previous).library
                        mapping=Path(f"/proc/{pid}/maps").read_text().splitlines()
                        loaded={s.split(maxsplit=5)[-1] for s in mapping if s.endswith("/libraster_engine.so")}
                        must(loaded=={str(intended.resolve())}, "Inconsistent library mapping")
                        reply["mapped"]=BASE if previous else HEAD
                yield dict(workload=workload, cpus=cpu, boundary=boundary, engine=method,
                           stage=stage, planned=plan, rep=i, order=pos, **reply)
                if i==0 and not reply.get("ok"):
                    worker.problem=reply.get("error","warm-up failed")
    finally:
        for worker in workers.values():
            worker.close()


def execute(work, panel):
    ids=sorted(os.sched_getaffinity(0))
    must(len(ids)>=4 and run.sha(work/"frozen/holdout.json")==run.sha(ROOT/"holdout.json"),
         "Expected registered holdout and 4 CPUs")
    args = init(work)
    args.output.mkdir()
    args.logs.mkdir()
    items = inputs(args, panel)
    must(tuple(items)==d.CASES_BY_GROUP[panel], "Wrong cases")
    raw = identity(args, panel, items)
    if panel=="sparse":
        burn = copy.copy(args)
        burn.operators, burn.cases, burn.cpus = None, list(items), list(d.cpu_order(panel))
        burn.output = work/"burn-index"
        operator_builds.build(burn)
        raw["operators"]=[json.loads(line) for line in (burn.output/"builds.jsonl").read_text().splitlines()]
        run.select_cpus(ids,len(ids))
    for cpu in d.cpu_order(panel):
        run.select_cpus(ids,cpu)
        files={}
        for name, inp in items.items():
            if panel=="arrivals":
                paths={}
            else:
                if inp.key not in files:
                    files[inp.key]=prepare_files(args,panel,inp,cpu,raw["builds"])
                paths=files[inp.key]
            for group in d.jobs(panel):
                for shape in d.shapes(panel):
                    configs={key:setup(args,group,cpu,key,name,inp,paths,shape) for key in d.readers(group,inp.n)}
                    raw["trials"].extend(block(args,group,d.label(group,name,shape),cpu,configs,inp.checks[shape]))
        run.select_cpus(ids,len(ids))
    return raw


if __name__=="__main__":
    work, dest = map(Path, sys.argv[1:])
    try:
        results=execute(work,os.environ["STUDY"].removeprefix("next-"))
        dest.write_text(encode(results)+"\n")
    except Exception as exc:
        # Public checks can be read even if the build log itself is unavailable.
        last=traceback.extract_tb(exc.__traceback__)[-1]
        msg=run.safe(exc,init(work)).replace("%","%25")
        print(f"::error title=Panel stopped::{type(exc).__name__} {Path(last.filename).name} {last.lineno} {msg[:170]}")
        raise

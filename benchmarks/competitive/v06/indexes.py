"""Price COG, one- and two-dimensional integral controls and six Rasterio adapters."""
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import traceback

from contract import encode, SEED, stamps
import design as d
import pairs
import run
import band_probe
from agreement import ROOT
from evidence import must
import pip_readers
import retile
import session_inputs

PANEL="indexes"
CASES=d.PRIMARY
FILES=("indexes.py","INDEXES.md","../retile.py","../boundary_sum.py","../rectangles.py",
       "../session_inputs.py","../pip_readers.py","../env/wheels/py.lock","../env/wheels/fiona.lock",*pairs.FILES)
PREPARED=("prefix-map","numpy-integral")
COG_READERS=("direct","rc-direct","plan",*d.STANDARD,*d.ROWS,"prefix-direct")


def readers(name):
    common=(*d.CONTROLS,*d.PLANS,"exact-feature","exact-raster",*pip_readers.PIP)
    if name not in d.SUMS:
        return common
    rectangles=run.RECTANGLES if name=="boxes" else ()
    return (*common,*run.PREFIX,*rectangles,*(key+"-cog" for key in COG_READERS))


def recipes(src):
    result=d.recipes(PANEL,1)
    if src in retile.GRIDS:
        result.update({"cog":retile.SETTINGS,"prefix-map":{"mode":"rows"}})
        if src=="night.tif":
            result["numpy-integral"]={"mode":"build"}
    return result


def order(src,cpu,rep):
    keys=list(recipes(src))
    random.Random(f"{SEED}/builds/{PANEL}/{src}/{cpu}/{rep}").shuffle(keys)
    return keys


def build(args,cpu,item,method,directory,rep):
    cfg=recipes(item.key)[method]
    if method in ("auto","rc-skv"):
        version=args if method=="auto" else pairs.init(args.root,old=True)
        path=directory/(method+".skv")
        result=band_probe.build(version,item.src,path,cfg,cpu)
        return path,result
    if method in PREPARED:
        path=directory/(method+".npy")
        cmd=[sys.executable,ROOT/"rectangles.py",cfg["mode"],item.src,path]
    else:
        must(method=="cog","Invalid conversion")
        path=directory/str(cpu)/item.key
        cmd=[sys.executable,ROOT/"retile.py","--one",item.key,"--cpus",str(cpu),"--rep",str(rep),
             "--work",args.work,"--cog",directory]
    _,env=run.runtime(args,dict(engine="numpy-direct",cpus=cpu,boundary="warm-files"))
    job=subprocess.run(cmd,capture_output=True,env=env,text=True,timeout=240)
    if job.returncode:
        last=job.stderr.strip().splitlines()[-1:] or ["No error text"]
        return path,dict(status="failed",error=run.safe(last[0],args),exit=job.returncode)
    data=json.loads(job.stdout)
    if method=="cog":
        must(data.pop("source")==run.sha(item.src) and data.pop("raster")==item.key and
             data.pop("cpus")==cpu and data.pop("rep")==rep,"Different COG source")
    must(run.sha(path)==data["sha256"],"Wrong index bytes")
    if method in PREPARED:
        must(run.sha(path.with_suffix(".json"))==data["meta_sha256"],"Wrong index metadata")
    return path,data


def prepare(args,cpu,item,builds):
    root=args.skv/str(cpu)/item.key
    outputs={}
    for rep in range(1,d.BUILDS+1):
        output=root/str(rep)
        output.mkdir(parents=True)
        for pos,method in enumerate(order(item.key,cpu,rep)):
            file,row=build(args,cpu,item,method,output,rep)
            builds.append(dict(source=item.key,key=method,cpus=cpu,rep=rep,order=pos,
                               options=recipes(item.key)[method],**row))
            if rep==d.BUILDS:
                outputs[method]=file
            elif file.exists():
                file.unlink()
                if method in PREPARED:
                    file.with_suffix(".json").unlink()
    return outputs


def config(args,cpu,method,name,src,paths):
    if method in PREPARED:
        cfg=run.config(args,method,name,cpu,"warm-files")
        return dict(cfg,method=method,panel=PANEL,raster=str(paths[method]))
    key=method.removesuffix("-cog")
    skv={k:paths[k] for k in ("auto","rc-skv")}
    cfg=pairs.setup(args,PANEL,cpu,key,name,src,skv,"all")
    if key!=method:
        cfg.update(raster=str(paths["cog"]),method=method)
    return cfg


def launcher(args,cfg):
    if cfg["engine"] in pip_readers.PIP:
        return pip_readers.launch(args,cfg)
    return pairs.launcher(args,cfg)


def execute(work):
    ids=sorted(os.sched_getaffinity(0))
    must(len(ids)==4 and run.sha(work/"frozen/holdout.json")==run.sha(ROOT/"holdout.json"),"Changed holdout")
    args=pairs.init(work)
    args.output.mkdir()
    args.logs.mkdir()
    args.fiona=work/"pip-rasterio"
    args.launcher=launcher
    # run.config sets the historical default before we supply the exact retained third copy.
    args.integral=args.row_prefix=args.skv
    items=pairs.inputs(args,"primary")
    must(tuple(items)==CASES,"Wrong case set")
    raw=pairs.identity(args,"primary",items)
    raw.update(panel=PANEL,**stamps(work,FILES))
    for cpu in d.cpu_order(PANEL):
        run.select_cpus(ids,cpu)
        indexed={}
        for name,item in items.items():
            if item.key not in indexed:
                indexed[item.key]=prepare(args,cpu,item,raw["builds"])
            paths=indexed[item.key]
            cfgs={key:config(args,cpu,key,name,item,paths) for key in readers(name)}
            raw["trials"].extend(pairs.block(args,PANEL,name,cpu,cfgs,item.checks["all"]))
        run.select_cpus(ids,len(ids))
    return raw


if __name__=="__main__":
    work,dest=map(Path,sys.argv[1:])
    try:
        dest.write_text(encode(execute(work))+"\n")
    except Exception as exc:
        last=traceback.extract_tb(exc.__traceback__)[-1]
        msg=run.safe(exc,pairs.init(work)).replace("%","%25")
        print(f"::error title=Panel stopped::{type(exc).__name__} {Path(last.filename).name} {last.lineno} {msg[:170]}")
        raise

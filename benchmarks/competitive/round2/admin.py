"""Paired Rwanda admin control. Keep the prior object's clocks on this worker only."""
import os
from pathlib import Path
import sys
import traceback

from runner import HERE, measure, sha, SHA
from round2.handoff import BASE
from admin_spec import ORDER
import contract

# Reuse the archived randomized blocks, extension bindings, affinity and clock checks.
# On this one diagnostic rc-* denotes the prior experimental object, d4207ab.
contract.HEAD, contract.BASE = SHA, BASE
import pairs
from evidence import must

FILES = ("admin.py","admin_spec.py","native.py",*("../v06/"+f for f in pairs.FILES))


def launcher(args,cfg):
    selected = pairs.init(args.root,old=True) if cfg["prior_plan"] else args
    cmd,env = pairs.launcher(selected,cfg)
    if "native_disk" in cfg:
        must(Path(cmd[1]).name=="lifecycle.py","Wrong plan adapter")
        cmd[1] = str(HERE/"native.py")
    return cmd,env


def run(work):
    cpus=sorted(os.sched_getaffinity(0))
    must(cpus==list(range(4)),"Expected standard worker")
    args=pairs.init(work)
    args.output.mkdir()
    args.logs.mkdir()
    args.launcher=launcher
    case="admin"
    items={panel:pairs.standard_inputs(args,panel,case) for panel in ORDER}
    source=items["primary"]
    raw=pairs.identity(args,"primary",{case:source})
    must(raw["base"]==BASE and raw["sha"]==SHA,"Mixed pairing")
    for cpu in (4,1):
        pairs.run.select_cpus(cpus,cpu)
        files=pairs.prepare_files(args,"primary",source,cpu,raw["builds"])
        for panel,methods in ORDER.items():
            configs={}
            for name in methods:
                key=name.removeprefix("rc-") if name.startswith("rc-plan") else name
                if key=="native-disk":
                    key="plan"
                cfg=pairs.setup(args,panel,cpu,key,case,items[panel],files,"all")
                cfg.update(prior_plan=name.startswith("rc-plan"))
                if name=="rc-plan-skv":
                    cfg["raster"]=str(files["rc-skv"])
                if name=="native-disk":
                    cfg["native_disk"]=str(args.output/"measured.skzp")
                configs[name]=cfg
            raw["trials"].extend(pairs.block(args,panel,case,cpu,configs,items[panel].checks["all"]))
        pairs.run.select_cpus(cpus,len(cpus))
    return raw


if __name__=="__main__":
    work,dest = map(Path,sys.argv[1:])
    try:
        measure(work,dest,FILES,run)
    except Exception as exc:
        last=traceback.extract_tb(exc.__traceback__)[-1]
        msg=pairs.run.safe(exc,pairs.init(work)).replace("%","%25")
        print(f"::error title=Admin panel::{type(exc).__name__} {Path(last.filename).name} {last.lineno} {msg[:170]}")
        raise

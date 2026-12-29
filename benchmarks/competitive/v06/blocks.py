"""Recheck the over-budget images with the historical native partition adapter."""
import os
from pathlib import Path
import sys

from contract import encode, HERE, SHAPES, stamps
import design as d
import pairs
import run
import stacks
from agreement import ROOT
from evidence import must

CASES=("landsat","stack")
METHOD="cogzilla-blocks"
READERS=(*d.CONTROLS,*d.PLANS,METHOD)
FILES=("blocks.py","block_subsets.py","BLOCKS.md","stacks.py","selections.py","fixtures.py",
       "positional_worker.py","../cogzilla_blocks.py","../cogzilla_parts.py",*pairs.FILES)


def launcher(args,cfg):
    if cfg["method"]!=METHOD:
        return pairs.launcher(args,cfg)
    command,env=run.runtime(args,cfg)
    must(command[1]==str(ROOT/"worker.py") and cfg["engine"]==METHOD,"Unexpected block worker")
    command[1]=str(ROOT/"cogzilla_blocks.py" if cfg["selected"] is None else HERE/"block_subsets.py")
    env["PYTHONPATH"]=str(ROOT)
    return command,env


def execute(work):
    ids=sorted(os.sched_getaffinity(0))
    must(len(ids)==4 and run.sha(work/"frozen/holdout.json")==run.sha(ROOT/"holdout.json"),"Changed holdout")
    args=pairs.init(work)
    args.output.mkdir()
    args.logs.mkdir()
    args.launcher=launcher
    known=stacks.prepare(args,"known")
    items={name:known[name] for name in CASES}
    raw=pairs.identity(args,"blocks",items)
    raw.update(stamps(work,FILES))
    for cpu in d.cpu_order("blocks"):
        run.select_cpus(ids,cpu)
        for name,src in items.items():
            paths=pairs.prepare_files(args,"blocks",src,cpu,raw["builds"])
            for shape in SHAPES:
                configs={m:pairs.setup(args,"known",cpu,m,name,src,paths,shape) for m in READERS}
                raw["trials"].extend(pairs.block(args,"blocks",d.label("known",name,shape),
                                                  cpu,configs,src.checks[shape]))
        run.select_cpus(ids,len(ids))
    return raw


if __name__=="__main__":
    work,dest=map(Path,sys.argv[1:])
    dest.write_text(encode(execute(work))+"\n")

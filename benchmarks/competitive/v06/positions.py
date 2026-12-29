"""Separate Cogzilla control, same host for both engines and the two column recipes."""
import os
from pathlib import Path
import sys

from contract import encode, HERE, stamps
import design as d
import pairs
import run
import stacks
from agreement import ROOT
from evidence import must

CASES=tuple(case for group in d.BANDS.values() for case in group)
OTHERS=("cogzilla-columns","cogzilla-per-band")
READERS=(*d.CONTROLS,*d.PLANS,*OTHERS)
SHAPE="spread"
FILES=("positions.py","positional_worker.py","POSITIONS.md","stacks.py","selections.py","fixtures.py",*pairs.FILES)


def launcher(args,cfg):
    if cfg["method"] in OTHERS:
        command,env=run.runtime(args,cfg)
        must(command[1]==str(ROOT/"worker.py") and cfg["engine"]=="cogzilla","Unexpected Cogzilla path")
        command[1]=str(HERE/"positional_worker.py")
        env["PYTHONPATH"]=str(ROOT)
        return command,env
    return pairs.launcher(args,cfg)


def execute(work):
    ids=sorted(os.sched_getaffinity(0))
    must(len(ids)==4 and run.sha(work/"frozen/holdout.json")==run.sha(ROOT/"holdout.json"),"Changed holdout")
    args=pairs.init(work)
    args.output.mkdir()
    args.logs.mkdir()
    args.launcher=launcher
    items={}
    for panel in d.BANDS:
        items.update(stacks.prepare(args,panel))
    must(tuple(items)==CASES,"Wrong case set")
    raw=pairs.identity(args,"positions",items)
    raw.update(stamps(work,FILES))
    for cpu in d.cpu_order("positions"):
        run.select_cpus(ids,cpu)
        files={}
        for panel,names in d.BANDS.items():
            for name in names:
                src=items[name]
                if src.key not in files:
                    files[src.key]=pairs.prepare_files(args,"positions",src,cpu,raw["builds"])
                paths=files[src.key]
                configs={}
                for method in READERS:
                    driver="cogzilla" if method in OTHERS else method
                    cfg=pairs.setup(args,panel,cpu,driver,name,src,paths,SHAPE)
                    configs[method]=dict(cfg,method=method)
                raw["trials"].extend(pairs.block(args,"positions",d.label(panel,name,SHAPE),cpu,
                                                  configs,src.checks[SHAPE]))
        run.select_cpus(ids,len(ids))
    return raw


if __name__=="__main__":
    work,dest=map(Path,sys.argv[1:])
    dest.write_text(encode(execute(work))+"\n")

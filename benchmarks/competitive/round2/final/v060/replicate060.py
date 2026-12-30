"""Independent process pairs for all original signals above the 5% time margin."""
import json
import os
from pathlib import Path
import random
import sys
import traceback

from candidate060 import BASE, HERE, SHA
from layout060 import c, d, pairs, recipes, identity, must, RECIPES

LAUNCHES, PAIRS = 21, 9


def stage(panel, launch, idx):
    return f"{c.SEED}/{panel}/fresh/{launch}/{idx}"


def order(panel, entries, launch, cpu):
    keys = [idx for idx,e in enumerate(entries) if e["cpus"]==cpu]
    random.Random(f"{c.SEED}/{panel}/fresh/{launch}/{cpu}/order").shuffle(keys)
    return keys


def methods(panel, launch, idx, entry):
    # Process creation is lazy. Set the order before the driver's seeded warm-up shuffle.
    pair = [entry["method"],entry["reference"]]
    if (launch+idx)%2:
        pair.reverse()
    label = d.label(panel, entry["case"], entry["shape"])
    seed = f"{pairs.run.REG['seed']}/{label}/warm-files/{entry['cpus']}/{stage(panel,launch,idx)}"
    random.Random(f"{seed}/0").shuffle(pair)
    return pair


def execute(work):
    panel = os.environ["STUDY"].removeprefix("fresh-")
    must(panel in d.BANDS and os.environ["ENGINE_SHA"]==SHA,"Wrong study")
    for p, sha in ((work,SHA),(work/"previous",BASE)):
        must((p/"engine.sha").read_text().strip()==sha,"Wrong engine")
    plan = "signals-"+panel+".json"
    entries = json.loads((HERE/plan).read_text())
    ids = sorted(os.sched_getaffinity(0))
    must(ids==[0,1,2,3] and pairs.run.sha(work/"frozen/holdout.json")==pairs.run.sha(
         pairs.ROOT/"holdout.json"),"Changed public CPU roster or holdout")
    args = pairs.init(work)
    args.output.mkdir()
    args.logs.mkdir()
    items = pairs.inputs(args,panel)
    raw = identity(args,panel,items)
    raw["release_files"].update({f:c.digest((HERE/f).read_bytes()) for f in ("replicate060.py",plan)})
    raw.update(entries=entries,launches=LAUNCHES,pairs=PAIRS)
    d.reps = lambda _: PAIRS
    for cpu in d.cpu_order(panel):
        pairs.run.select_cpus(ids,cpu)
        files = {}
        for case,inp in items.items():
            if inp.key in files:
                continue
            used = {method for r in entries if r["cpus"]==cpu and items[r["case"]].key==inp.key
                    for method in (r["method"],r["reference"]) if method in RECIPES}
            if not used:
                continue
            d.recipes = lambda p,n: {k:v for k,v in recipes(p,n).items() if k in used}
            files[inp.key] = pairs.prepare_files(args,panel,inp,cpu,raw["builds"])
        for launch in range(LAUNCHES):
            for idx in order(panel,entries,launch,cpu):
                entry = entries[idx]
                name, shape = entry["case"], entry["shape"]
                inp = items[name]
                configs = {k:pairs.setup(args,panel,cpu,k,name,inp,files.get(inp.key,{}),shape)
                           for k in methods(panel,launch,idx,entry)}
                d.series = lambda _: stage(panel,launch,idx)
                for r in pairs.block(args,panel,d.label(panel,name,shape),cpu,configs,inp.checks[shape]):
                    raw["trials"].append(dict(launch=launch,idx=idx,**r))
        pairs.run.select_cpus(ids,len(ids))
    return raw


if __name__=="__main__":
    work, dest = map(Path, sys.argv[1:])
    try:
        dest.write_text(c.encode(execute(work))+"\n")
    except Exception as exc:
        last = traceback.extract_tb(exc.__traceback__)[-1]
        msg = pairs.run.safe(exc,pairs.init(work)).replace("%","%25")
        print(f"::error title=Follow-up::{type(exc).__name__} {Path(last.filename).name} {last.lineno} {msg[:170]}")
        raise

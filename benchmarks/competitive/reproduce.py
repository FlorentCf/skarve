"""Replay a selected local series from the pinned benchmark code in this Git history.

See REPRODUCE.md for environment layout. This launcher never modifies the engine.
"""
from __future__ import annotations

import argparse
import io
import json
import os
from pathlib import Path
import re
import shlex
from string import Template
import subprocess
import sys
import tarfile
import tempfile

from agreement import ROOT

PRELIMINARY = "0d5a4f5fad666730b296c27f612582a77b472988"
CANDIDATE = "63efb72361b9f4abd6b102a4292ac45da09c148b"
SERIES = json.loads((ROOT/"series.json").read_bytes())
SUPPLEMENTS = json.loads((ROOT/"supplements.json").read_bytes())
if SERIES.keys() & SUPPLEMENTS.keys():
    raise ValueError("A supplemental series cannot replace a frozen one")
SERIES.update(SUPPLEMENTS)
PROGRAMS = {"run.py","native_commands.py","discrete.py","build_index.py","rectangles.py","labels.py",
            "operator_builds.py","million.py","retile.py","postgis.py","zarr_store.py","sessions.py","higher.py",
            "changing.py","percentiles.py","decoded.py","satellite.py","batch_readers.py","response.py",
            "pip_readers.py","page_cache.py","nested.py"}
REPO = ROOT.parent.parent


def raw_path(step, rev=CANDIDATE[:7]):
    match = re.search(r"--(?:report|out|output) \$work/raw/([a-z0-9$-]+)(?: |$)", step)
    if not match:
        raise ValueError(f"No output in {step}")
    name = Template(match[1]).substitute(rev=rev)
    return ("build" if name.startswith("build-") else "measured"), name


def check_revision(rev):
    if not re.fullmatch("[0-9a-f]{40}",rev):
        raise ValueError("Supply the full 40-character object name")
    return rev


def archive(revision, dest):
    """Use only the pinned benchmark subtree and its loopback range server."""
    archive_bytes = subprocess.check_output(["git","archive",check_revision(revision),
                                         "benchmarks/competitive","benchmarks/sota/range_proxy.py"],cwd=REPO)
    with tarfile.open(fileobj=io.BytesIO(archive_bytes)) as files:
        files.extractall(dest,filter="data")
    return dest/"benchmarks/competitive"


def paths(work,sha,args):
    engine = (args.engine or work/"engine").resolve()
    products = engine/"target/release"
    return dict(work=work, engine=engine, sha=sha, rev=sha[:7],
                library=(args.library or products/"libraster_engine.so").resolve(),
                binary=(args.binary or products/"skarve").resolve(),
                gdal=(args.gdal or work/"gdal").resolve(), r=(args.r or work/"r").resolve(),
                socket=os.environ.get("BENCH_DB_SOCKET","<private socket>"))


def commands(plan,driver,bindings):
    for step in plan["steps"]:
        program,*args = shlex.split(step)
        if program not in PROGRAMS:
            raise ValueError("Unexpected benchmark program")
        yield [sys.executable,"-u",str(driver/program),*(Template(word).substitute(bindings) for word in args)]


def restrict_confirmation(command,folder,sha):
    from evidence import analyze, read_json
    if read_json(folder/"host.json")["commit"] != sha:
        raise ValueError("Different candidate from the primary study")
    result = analyze(folder)
    if len(result["pairs"])!=306 or any(r["recorded"]!=22 for r in result["cells"]):
        raise ValueError("Primary series incomplete")
    start = command.index("--cases")+1
    return (command[:start]+[s for s in command[start:] if s in result["confirmation"]]
            if result["confirmation"] else None)


def run(args):
    work = args.work.resolve()
    sha = check_revision(args.sha)
    config = paths(work,sha,args)
    plan = SERIES[args.series]
    if args.show:
        print(f"Driver at {plan['driver']}")
        for command in commands(plan,Path("benchmarks/competitive"), config):
            print(shlex.join(command))
        return
    for subdir in ("raw","logs","tmp","numba","errors"):
        (work/subdir).mkdir(parents=True,exist_ok=True)
    env = dict(os.environ,SKARVE_LIBRARY=str(config["library"]),RASTER_ENGINE_LIB=str(config["library"]),
               PYTHONPATH=str(config["engine"]/"bindings/python"),TMPDIR=str(work/"tmp"),
               NUMBA_CACHE_DIR=str(work/"numba"), PROJ_NETWORK="OFF", OPENBLAS_NUM_THREADS="1",
               OMP_NUM_THREADS="1", MKL_NUM_THREADS="1", NUMEXPR_NUM_THREADS="1")
    for key in ("GDAL_HOME","GDAL_DATA","GDAL_DRIVER_PATH","GDAL_CONFIG","PROJ_LIB","PROJ_DATA","LD_LIBRARY_PATH"):
        env.pop(key,None)
    with tempfile.TemporaryDirectory(dir=work/"tmp") as temp:
        driver = archive(plan["driver"], Path(temp))
        if plan.get("postgis") and not args.in_cluster:
            cmd = ["bash",str(driver/"postgres.sh"),str(work/"postgis"),str(work/("sql-"+sha[:7]+"-pg")),
                   sys.executable,str(ROOT/"reproduce.py"),*sys.argv[1:],"--in-cluster"]
            subprocess.run(cmd,check=True,env=env)
            return
        for command in commands(plan,driver,config):
            if args.series=="confirm":
                command = restrict_confirmation(command,work/"raw"/("closed-"+sha[:7]),sha)
                if not command:
                    print("No confirmation blocks triggered")
                    return
            print(shlex.join(command),flush=True)
            subprocess.run(command,check=True,env=env)


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("series",choices=list(SERIES))
    p.add_argument("--work",type=Path,required=True)
    p.add_argument("--sha",default=CANDIDATE)
    p.add_argument("--show",action="store_true",help="Print the original commands without execution")
    p.add_argument("--in-cluster",action="store_true",help=argparse.SUPPRESS)
    for name in ("engine","library","binary","r","gdal"):
        p.add_argument("--"+name,type=Path)
    run(p.parse_args())

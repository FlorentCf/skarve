"""Run one exactextract wheel with GDAL Python, or Rasterio plus three vector readers."""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
from importlib.util import find_spec
import json
import os
from pathlib import Path
import platform
import re
import sys

from agreement import CASES, REG, ROOT
from run import runtime, select_cpus, sha, trial

WORKLOADS = REG["primary"]["workloads"]
READERS = ("fiona", "pyogrio", "arrow")
PIP = [f"rio-{reader}-{order}" for reader in READERS for order in ("feature","raster")]
ENGINES = ["skarve", "skarve-skv", "exact-feature", "exact-raster", *PIP]
SCRIPTS = ("pip_readers.py", "run.py", "worker.py", "access.py", "agreement.py", "oracle.py",
           "env/wheels/py.lock", "env/wheels/fiona.lock")


def launch(args,cfg):
    command,env = runtime(args,cfg)
    if cfg["engine"] in PIP:
        command[1:2] = [str(ROOT/"pip_readers.py"),"--worker"]
        if cfg["engine"].startswith("rio-fiona-"):
            env["PYTHONPATH"] = str(args.fiona)
    return command,env


def expected(reader):
    base = dict(exactextract="0.3.0",rasterio="1.5.2",raster_gdal="3.12.2")
    if reader=="fiona":
        return dict(base,fiona="1.10.1",vector_gdal="3.9.2")
    if reader not in ("pyogrio","arrow"):
        raise ValueError("Unexpected vector reader")
    return dict(base,geopandas="1.2.1",pyogrio="0.13.0",vector_gdal="3.12.4",arrow=reader=="arrow")


def setup(cfg):
    import exactextract
    import rasterio
    from worker import extract_columns

    _,reader,strategy = cfg["engine"].split("-")
    if find_spec("osgeo") is not None or (find_spec("fiona") is not None)!=(reader=="fiona"):
        raise RuntimeError("Unexpected GDAL Python or Fiona fallback")
    versions = dict(exactextract=exactextract.__version__,rasterio=rasterio.__version__,
                    raster_gdal=rasterio.__gdal_version__)
    if reader=="fiona":
        import fiona
        versions.update(fiona=fiona.__version__,vector_gdal=fiona.__gdal_version__)
    else:
        import geopandas as gpd
        import pyogrio
        versions.update(geopandas=gpd.__version__,pyogrio=pyogrio.__version__,
                        vector_gdal=pyogrio.__gdal_version_string__,arrow=reader=="arrow")
    if versions!=expected(reader):
        raise RuntimeError("Reader stack differs from locked Linux wheels")
    fields,n = cfg["fields"],cfg["bands"]
    keys = [f"band_{i+1}_{s}" if n>1 else s for i in range(n) for s in fields]
    options = dict(include_cols=["zone_id"],strategy=strategy+"-sequential")

    def query():
        with rasterio.open(cfg["raster"]) as src:
            if reader=="fiona":
                with fiona.open(cfg["zones"]) as zones:
                    rows = exactextract.exact_extract(src,zones,fields,**options)
            else:
                zones = gpd.read_file(cfg["zones"],engine="pyogrio",use_arrow=reader=="arrow")
                rows = exactextract.exact_extract(src,zones,fields,**options)
        return *extract_columns([f["properties"] for f in rows],keys), []
    query.extra = dict(reader_versions=versions)
    return query


def worker(cfg):
    from worker import kept_open, once, peak_mib
    query = None
    for _ in sys.stdin:
        try:
            if query is None:
                query = setup(cfg)
                rss = peak_mib()
            reply = once(query)
            reply.update(setup_rss_mib=rss,open_inputs_after=kept_open(cfg),
                         pandas_loaded="pandas" in sys.modules,numpy_loaded="numpy" in sys.modules)
            line = json.dumps(reply,separators=(",",":"),allow_nan=False)
        except Exception as exc:
            line = json.dumps(dict(ok=False,error=f"{type(exc).__name__} {exc}"))
        print(line,flush=True)


def verify(meta):
    if (meta["category"]!="pip-readers" or meta["stage"]!="secondary"
            or meta["boundary"]!="warm-files" or meta["cache_mib"]!=128 or meta["cpus"]!=[4]
            or meta["cases"]!=WORKLOADS or meta["engines"]!=ENGINES
            or meta["pairs"]!=REG["secondary"]["repetitions"] or meta["reuse_index"] is not None
            or meta["memory_mib"] is not None or set(meta["scripts"])!=set(SCRIPTS)
            or set(meta["indexes"])!={f"4/{CASES[c]['raster']}.skv" for c in WORKLOADS}):
        raise ValueError("Different Python reader comparison")


def inspect(row):
    if row["engine"] in PIP:
        reader = row["engine"].split("-")[1]
        if row.get("reader_versions")!=expected(reader):
            return "Unexpected or unrecorded Rasterio reader stack"
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("work","reference","library","bindings","bench","skv","fiona","output","logs"):
        parser.add_argument("--"+key,type=lambda p:Path(p).resolve(),required=True)
    parser.add_argument("--sha",required=True)
    parser.add_argument("--stage",choices=("diagnostic","secondary"),required=True)
    args = parser.parse_args()
    args.launcher,args.memory_mib,args.cache_mib = launch,None,128
    args.reuse_index,args.rtt_ms = None,None
    if (not re.fullmatch("[0-9a-f]{40}",args.sha)
            or (args.work/"holdout.json").read_bytes()!=(ROOT/"holdout.json").read_bytes()):
        parser.error("Expected frozen inputs and a full engine revision")
    measured = args.stage=="secondary"
    n = 4 if measured else 1
    engines = ENGINES if measured else PIP
    pairs = REG["secondary"]["repetitions"] if measured else 0
    indexes = sorted({f"{n}/{CASES[k]['raster']}.skv" for k in WORKLOADS}) if measured else []
    limits = Path("/sys/fs/cgroup")
    meta = dict(commit=args.sha,library_sha256=sha(args.library),category="pip-readers",
                holdout=sha(ROOT/"holdout.json"),scripts={p:sha(ROOT/p) for p in SCRIPTS},
                registration=sha(ROOT/"registration.json"),cpu_ids=sorted(os.sched_getaffinity(0)),
                reference={k:sha(args.reference/(k+".json")) for k in WORKLOADS},
                indexes={key:sha(args.skv/key) for key in indexes},
                started=datetime.now(timezone.utc).isoformat(),
                limits={k:(limits/k).read_text().strip() for k in ("cpu.max","memory.max")
                        if (limits/k).exists()},
                cpu_model=next(x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                               if x.startswith("model name")),
                platform=platform.platform(),python=platform.python_version(),stage=args.stage,
                boundary="warm-files",cases=WORKLOADS,engines=engines,cpus=[n],
                pairs=pairs,cache_mib=args.cache_mib,memory_mib=None,reuse_index=None)
    if measured:
        verify(meta)
    args.output.mkdir(parents=True,exist_ok=False)
    args.logs.mkdir(parents=True,exist_ok=True)
    with (args.output/"host.json").open("x") as f:
        print(json.dumps(meta,indent=2),file=f)
    with (args.output/"trials.jsonl").open("x") as stream:
        for name in WORKLOADS:
            select_cpus(meta["cpu_ids"],n)
            trial(args,name,n,meta["boundary"],engines,pairs,stream,args.stage)


if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="--worker":
        worker(json.loads(sys.argv[2]))
    else:
        main()

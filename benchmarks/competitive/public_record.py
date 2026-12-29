"""Preserve only validated benchmark records from one manually dispatched public VM."""
from __future__ import annotations

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import subprocess

from action_data import check_public
from collect import publish
from evidence import must, read_json
from public_review import DIAGNOSTICS, EXPERIMENTS
from reproduce import SERIES, ROOT, check_revision, raw_path
from run import sha


def record(work,out,series):
    cpu = next(l.split(":",1)[1].strip() for l in Path("/proc/cpuinfo").read_text().splitlines()
               if l.startswith("model name"))
    candidate = check_revision(os.environ["ENGINE_SHA"])
    driver = check_revision(os.environ["GITHUB_SHA"])
    must(subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip()==driver and
         (work/"engine.sha").read_text().strip()==candidate,"Wrong revision")
    meta = dict(cpu_model=cpu,cpu_ids=sorted(os.sched_getaffinity(0)),kernel=platform.release(),
                python=platform.python_version(),rust=subprocess.check_output(["rustc","-V"],text=True).strip(),
                candidate=candidate,driver=driver,series=series,study=os.environ["STUDY"],
                run=int(os.environ["GITHUB_RUN_ID"]),attempt=int(os.environ["GITHUB_RUN_ATTEMPT"]),
                holdout=sha(ROOT/"holdout.json"),registration=sha(ROOT/"registration.json"),
                programs={s:SERIES[s]["driver"] for s in series},files={},binaries={})
    for key,path in {"libraster_engine.so":"engine/target/release/libraster_engine.so",
                     "skarve":"engine/target/release/skarve","gdal":"gdal/bin/gdal",
                     "geos_grid.so":"geos_grid.so","exactextract":"cpp/build/exactextract",
                     "cli_meter":"meter","cli_io":"cli_io","page_meter":"page-meter",
                     "geos_percentiles.so":"geos_percentiles.so",
                     "coverage_trials.so":"rust-extensions/coverage_trials.so",
                     "sabre-server":"sabre-target/release/sabre-server",
                     "saga_cmd":"debian/root/usr/bin/saga_cmd",
                     "libshapes_grid.so":"debian/root/usr/lib/x86_64-linux-gnu/saga/libshapes_grid.so",
                     "r-extra/controlledburn/libs/controlledburn.so":"r-extra/controlledburn/libs/controlledburn.so",
                     "r-grid/gridburn/libs/gridburn.so":"r-grid/gridburn/libs/gridburn.so",
                     "r-grid/libgeos/libs/libgeos.so":"r-grid/libgeos/libs/libgeos.so",
                     "r-exact-dev/exactextractr/libs/exactextractr.so":"r-exact-dev/exactextractr/libs/exactextractr.so",
                     "r-current/terra/libs/terra.so":"r-current/terra/libs/terra.so"}.items():
        if (work/path).is_file():
            meta["binaries"][key]=sha(work/path)
    must("libraster_engine.so" in meta["binaries"] and "skarve" in meta["binaries"],
         "Missing engine binaries")
    if meta["study"]=="saga":
        meta["runtime"]=dict(line.split(" ",1) for line in subprocess.check_output(
            ["dpkg-query","-W","-f=${Package} ${Version}\\n","libgdal36","libproj25",
             "libwxbase3.2-1t64","libwxgtk3.2-1t64"],text=True).splitlines())
        must({"saga_cmd","libshapes_grid.so","cli_meter"}<=meta["binaries"].keys(),"Missing SAGA components")
    if meta["study"]=="dev":
        meta["toolchains"]={}
        for variant in ("cpp-local","cpp-dev"):
            lines=(work/variant/"build/CMakeCache.txt").read_text().splitlines()
            compiler,=[Path(s.split("=",1)[1]) for s in lines if s.startswith("CMAKE_CXX_COMPILER:FILEPATH=")]
            library,=(work/variant/"python/exactextract").glob("_exactextract*.so")
            meta["binaries"][variant]=sha(library)
            must(compiler.name=="g++-14","Unexpected development compiler")
            meta["toolchains"][variant]=subprocess.check_output([compiler,"-dumpfullversion"],text=True).strip()
    if meta["study"]=="versions" or meta["study"] in EXPERIMENTS:
        meta["binaries"]["previous.so"]=sha(work/"previous/engine/target/release/libraster_engine.so")
    if meta["study"] in DIAGNOSTICS + EXPERIMENTS:
        content = (work/"probes.json").read_bytes()
        check_public(content.decode())
        out.mkdir(parents=True,exist_ok=True)
        meta["probes"]=sha256(content).hexdigest()
        (out/"probes.json").write_bytes(content)
    if meta["study"]=="formats":
        from session_inputs import verify
        meta["session_inputs"]=verify(work/"frozen",work/"tiles/4/pop.tif")
    if meta["study"] in ("family","sessions"):
        from session_inputs import MANIFEST, POP, PAM
        src=work/"frozen"/MANIFEST["rasters"][POP]["path"]
        meta["auxiliary"]=sha(Path(str(src)+".aux.xml"))
        must(meta["auxiliary"]==PAM,"Changed statistics sidecar")
    if meta["study"]=="commands":
        meta["io"]={}
        out.mkdir(parents=True,exist_ok=True)
        for key in ("native-cli","features-cli"):
            path = work/f"io_{key}.json"
            content=path.read_bytes()
            check_public(content.decode())
            meta["io"][path.name]=sha256(content).hexdigest()
            (out/path.name).write_bytes(content)
    for tag in series:
        for step in SERIES[tag]["steps"]:
            area,name=raw_path(step,candidate[:7])
            folder=work/"raw"/name
            if tag=="confirm" and not folder.exists():
                continue
            host=read_json(folder/"host.json")
            if host.get("commit"):
                must(host["commit"]==candidate, "Mixed candidate revisions")
            if host.get("library_sha256"):
                must(host["library_sha256"]==meta["binaries"]["libraster_engine.so"], "Mixed libraries")
            digest=publish(folder,out,area)
            digest.update(host=sha(folder/"host.json"),tag=tag)
            meta["files"][f"{area}/{name}"]=digest
            print(name,digest)
    text=json.dumps(meta,sort_keys=True,indent=2,allow_nan=False)+"\n"
    check_public(text)
    (out/"receipt.json").write_text(text)
    print("::notice title=Verified study::"+meta["study"]+" "+candidate+" "+sha256(text.encode()).hexdigest())
    from public_review import read_artifact, encode, SPLITS, PER_JOB
    tables=read_artifact(out,meta["run"],candidate)
    try:
        _,pages=encode(tables,meta["run"],candidate,max(SPLITS))
    except ValueError:
        # A transport limit cannot invalidate a measurement or prevent its upload.
        print("::warning title=Study size::Use a larger review capacity")
    else:
        parts=next(k for k in SPLITS if len(pages)<=PER_JOB*k)
        print(f"::notice title=Review parts::{parts} for {len(pages)} pages")


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("work",type=Path)
    p.add_argument("output",type=Path)
    p.add_argument("series",nargs="*")
    args=p.parse_args()
    must(args.series or os.environ["STUDY"] in DIAGNOSTICS + EXPERIMENTS,"Missing test series")
    record(args.work,args.output,args.series)

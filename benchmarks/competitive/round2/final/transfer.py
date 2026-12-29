"""Public-worker transfer tests for the two changed paths. No engine edits."""
import base64
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import types

from target import HERE, ROUND, ROOT, SHA, PREVIOUS
from cases import mixed, shapes, NAMES
import check_step
import plan_cases
import skarve
import step

FILES=("transfer.py","target.py","cases.py","mixed.mjs","../runner.py","../step.py",
       "../plan_cases.py","../check_keys.py","../identity.mjs","../check_step.py",
       "../public/round-identity/probes.json","../../check_candidate.py")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def old_witness(work):
    base=work/"previous"
    root=base/"engine"
    lib=root/"target/release/libraster_engine.so"
    env=dict(os.environ,SKARVE_LIBRARY=str(lib),PYTHONPATH=f"{ROOT}:{root}/bindings/python")
    observed={}
    for name,args in [("check_step",[]),("check_keys",[root/"bindings/node/index.mjs"])]:
        call=subprocess.run([sys.executable,"-BS",ROUND/(name+".py"),*args],
                            env=env,capture_output=True,text=True,timeout=120)
        observed[name]=dict(exit=call.returncode,stdout=call.stdout.splitlines())
    return observed


def encoded(values):
    if type(values) is int and abs(values)>=2**53:
        return {"exactDecimal":str(values)}
    if isinstance(values,dict):
        return {k:encoded(x) for k,x in values.items()}
    if isinstance(values,(list,tuple)):
        return [encoded(x) for x in values]
    return values


def binding(work,exe):
    root=work/"transfer"
    root.mkdir(exist_ok=True)
    # No output file from a different Node runtime may be re-used.
    version=subprocess.check_output([exe,"--version"],text=True).strip()
    folder=root/version
    folder.mkdir()
    tif=folder/"small.tif"
    tif.write_bytes(plan_cases.image())
    zones=mixed()
    (folder/"zones.geojson").write_text(json.dumps(zones,ensure_ascii=False))
    (folder/"inline.json").write_text(json.dumps(encoded(zones),ensure_ascii=False))
    with skarve.prepare_zones(zones,tif,include=NAMES,crs=plan_cases.CRS,threads=1) as p:
        p.save(folder/"python.skzp")
    data=(folder/"python.skzp").read_bytes()
    (folder/"altered.skzp").write_bytes(data[:-1]+bytes([data[-1]^1]))
    (folder/"truncated.skzp").write_bytes(data[:-28])
    (folder/"wrongVersion.skzp").write_bytes(data[:4]+(1).to_bytes(4,"little")+data[8:])
    proc=subprocess.run([exe,HERE/"mixed.mjs",folder,work/"engine/bindings/node/index.mjs"],
                        capture_output=True,text=True,timeout=180)
    report=dict(node=version,exit=proc.returncode,binary=digest(exe),files={},from_node={})
    if proc.returncode:
        report["error"]=proc.stderr.replace(str(work),"{fixture}").replace(str(ROOT),"{root}")[:360]
        return report
    report["observed"]=json.loads(proc.stdout)
    for name in ("python","pythonCopy","inlinePlan","inlineCopy","nativePlan","nativeCopy"):
        path=folder/(name+".skzp")
        if not path.is_file():
            continue
        report["files"][name]=dict(sha256=digest(path),file=base64.b64encode(path.read_bytes()).decode())
        with skarve.load_zones_plan(path) as plan:
            report["from_node"][name]=plan.zonal_stats(tif,["sum","count"],output="records")
    return report


def transfer(work):
    # Reuse the original 22 query paths and budgets. Replace only the in-memory feature source.
    custom=types.SimpleNamespace(**vars(check_step))
    custom.fixture=lambda axis,role,steps:shapes(axis,role)
    step.fixture=custom
    geometry=step.run(work)
    programs=[Path(shutil.which("node"))]
    for major in (20,22,24):
        cached=sorted((Path(os.environ["RUNNER_TOOL_CACHE"])/"node").glob(f"{major}.*/x64/bin/node"))
        if cached:
            programs.append(cached[-1])
    tested={}
    for path in programs:
        version=subprocess.check_output([path,"--version"],text=True).strip()
        if version not in tested:
            tested[version]=binding(work,path)
    return dict(control=old_witness(work),geometry=geometry,mixed=tested)


if __name__=="__main__":
    work,dest=map(Path,sys.argv[1:])
    out=dict(sha=SHA,base=PREVIOUS,binaries={},files={f:digest(HERE/f) for f in FILES})
    for base,key in ((work,SHA),(work/"previous",PREVIOUS)):
        assert (base/"engine.sha").read_text().strip()==key
        lib=base/"engine/target/release/libraster_engine.so"
        if key==SHA:
            assert os.environ["SKARVE_LIBRARY"]==str(lib)
        out["binaries"][key]=digest(lib)
    out.update(transfer(work))
    dest.write_text(json.dumps(out,allow_nan=False,separators=(",",":"))+"\n")

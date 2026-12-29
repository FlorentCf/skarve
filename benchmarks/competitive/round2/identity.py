"""Exercise both bindings on native plans, with no synthetic identity sidecar."""
import base64
import json
from pathlib import Path
import subprocess
import sys

from runner import HERE, measure, sha
from plan_cases import CASES, CAP, CRS, STATS, columns, fixture, image, plain
import skarve

FILES = ("identity.py", "identity.mjs", "plan_cases.py", "../check_candidate.py")


def attempt(fn):
    try:
        return fn()
    except Exception as exc:
        return dict(error=type(exc).__name__,reason=str(exc).replace(str(WORK),"{test}")[:220])


def inspect(plan, tif):
    rows = plan.zonal_stats(tif, STATS, output="records")
    return dict(names=list(plan.included_columns), info=plan.info["included_columns"],
                bytes=plan.retained_bytes, values=plain(rows), keys=[list(r) for r in rows])


def identity(root, tif, name, engine):
    zones = fixture(name)
    opts = dict(crs=CRS,include=columns(zones),threads=1)
    path = root/(name+".skzp")
    out = dict(fresh=plain(skarve.zonal_stats(zones,tif,STATS,output="records",**opts)))
    with skarve.prepare_zones(zones,tif,engine=engine,max_bytes=CAP,**opts) as p:
        out["memory"] = inspect(p,tif)
        p.save(path)
    out["sha256"] = sha(path)
    out["file"] = base64.b64encode(path.read_bytes()).decode()
    for key,load in (("disk",skarve.load_zones_plan),("classmethod",skarve.ZonalPlan.load)):
        with load(path,engine=engine,max_bytes=CAP) as p:
            out[key] = inspect(p,tif)
            p.save(root/"copy.skzp")
            out[key]["resaved"] = sha(root/"copy.skzp")
    return out


def budgets(root, tif, engine):
    zones = fixture("rich")
    opts = dict(crs=CRS, include=columns(zones), engine=engine, threads=1)
    path = root/"rich.skzp"
    def call(op, limit):
        if op=="prepare":
            p = skarve.prepare_zones(zones,tif,max_bytes=limit,**opts)
        elif op=="native":
            data = engine.call(dict(op="load_zonal_plan",id="check",path=str(path),max_bytes=limit))
            engine.call(dict(op="close_zonal_plan",plan="check"))
            return dict(bytes=data["retained_bytes"])
        else:
            load = skarve.load_zones_plan if op=="load" else skarve.ZonalPlan.load
            p = load(path,max_bytes=limit,engine=engine)
        with p:
            return dict(bytes=p.retained_bytes)
    trials = []
    for op in ("prepare","load","classmethod","native"):
        ceiling = call(op,CAP)["bytes"]
        for limit in (0,1,ceiling-1,ceiling,CAP,-1,True,0.5,"1"):
            trials.append(dict(op=op,limit=limit,ceiling=ceiling,reply=attempt(lambda:call(op,limit)),
                               after=engine.call(dict(op="stats"))))
    # A large included attribute must count even when the stencil alone would fit.
    allowance = 64 << 10
    for row in zones["features"]:
        row["properties"]["note"] = "x" * (32 << 10)
    path = root/"large.skzp"
    with skarve.prepare_zones(zones,tif,max_bytes=CAP,**opts) as p:
        p.save(path)
    for op in ("prepare","load","classmethod","native"):
        trials.append(dict(op=op,limit=allowance,ceiling=call(op,CAP)["bytes"],
                           reply=attempt(lambda:call(op,allowance)),after=engine.call(dict(op="stats"))))
    return trials


def damage(root,engine):
    def load(path, limit):
        with skarve.load_zones_plan(path,engine=engine,max_bytes=limit) as p:
            return dict(bytes=p.retained_bytes)
    raw = (root/"base.skzp").read_bytes()
    marker = raw.index(b"North",40)
    path = root/"damage.skzp"
    tests = {}
    for kind,idx in (("checksum",8),("attribute",marker),("last",len(raw)-1)):
        path.write_bytes(raw[:idx]+bytes([raw[idx]^1])+raw[idx+1:])
        tests[kind] = attempt(lambda:load(path,CAP))
    path.write_bytes(raw[:4]+(1).to_bytes(4,"little")+raw[8:])
    tests["version"] = attempt(lambda:load(path,CAP))
    session = engine.call({"op":"stats"})["max_bytes"]
    with path.open("wb") as stream:
        stream.truncate(2*session+1)
    tests["session"] = attempt(lambda:load(path,4*session))
    path.unlink()
    return tests


def run(work):
    root = work/"identity"
    root.mkdir()
    tif = root/"small.tif"
    tif.write_bytes(image())
    out = dict(image=sha(tif))
    with skarve.Skarve() as engine:
        out["before"] = engine.call(dict(op="stats"))
        out["cases"] = {name:attempt(lambda:identity(root,tif,name,engine)) for name in CASES}
        out["limits"] = attempt(lambda:budgets(root,tif,engine))
        out["damage"] = attempt(lambda:damage(root,engine))
        out["after"] = engine.call(dict(op="stats"))
        with skarve.load_zones_plan(root/"base.skzp",engine=engine) as p:
            out["retry"] = inspect(p,tif)
    zones = fixture("base")
    opts = dict(include=columns(zones),crs=CRS,threads=1)
    (root/"portable.json").write_text(json.dumps(dict(zones=zones,opts=opts)))
    entry = work/"engine/bindings/node/index.mjs"
    js = subprocess.run(["node",HERE/"identity.mjs",root,entry],capture_output=True,text=True,timeout=120)
    out["node"] = json.loads(js.stdout) if not js.returncode else dict(exit=js.returncode,
        error=js.stderr.replace(str(work),"{test}").replace(str(HERE),"{evaluation}")[:380])
    def reload():
        with skarve.load_zones_plan(root/"node.skzp") as p:
            return inspect(p,tif)
    out["from_node"] = attempt(reload)
    return out


if __name__=="__main__":
    WORK,dest = map(Path,sys.argv[1:])
    measure(WORK,dest,FILES,run)

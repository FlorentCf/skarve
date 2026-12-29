"""Reflected row-local support controls on unchanged samples, including split tiles."""
from pathlib import Path
import json
import subprocess
import sys

from runner import HERE, measure, sha
import check_step as fixture
import skarve

FILES = ("step.py","check_step.py","../check_candidate.py")
TILES = ((4,4),(16,16))


def attempt(fn, work):
    try:
        return fn()
    except Exception as exc:
        return dict(error=type(exc).__name__,reason=str(exc).replace(str(work),"{test}")[:220])


def run(work):
    trial = subprocess.run([sys.executable,"-BS",HERE/"check_step.py"],text=True,capture_output=True,timeout=120)
    out = dict(exit=trial.returncode,stdout=trial.stdout.splitlines(),cases={})
    for axis in fixture.AXES:
        for role in fixture.LEVELS:
            name = axis+"-"+role
            image,zones = fixture.fixture(axis,role,fixture.STEPS)
            tif,skv = [work/(name+"."+suffix) for suffix in ("tif","skv")]
            tif.write_bytes(image)
            tests = {}
            out["cases"][name] = dict(tiff=sha(tif),trials=tests)
            with skarve.Skarve() as engine:
                with engine.infuse(tif) as src:
                    src.compile(str(skv),predictor="auto")
                engine.verify_skv(str(skv))
                for path in (tif,skv):
                    with engine.infuse(path) as src:
                        def carve():
                            rows=[]
                            for f in zones["features"]:
                                band = src.carve(f["geometry"],metrics=["sum","max"])["bands"][0]
                                rows.append(dict(key=f["properties"]["key"],sum=band.get("fractional_sum"),
                                                 max=band.get("max")))
                            return rows
                        tests[path.suffix[1:]+"/carve"] = attempt(carve,work)
            for threads in (1,4):
                opts = dict(threads=threads,output="records")
                for path in (tif,skv):
                    label = f"{path.suffix[1:]}/{threads}/fresh"
                    tests[label] = attempt(lambda:skarve.zonal_stats(
                        zones,path,fixture.FIELDS,**fixture.OPTS,**opts),work)
                for tile in TILES:
                    dest = work/f"{name}-{tile[0]}-{threads}.skzp"
                    with skarve.prepare_zones(zones,tif,threads=threads,tile_size=tile,**fixture.OPTS) as plan:
                        plan.save(dest)
                        with skarve.load_zones_plan(dest) as disk:
                            for key,p in (("ram",plan),("disk",disk)):
                                for path in (tif,skv):
                                    label = f"{path.suffix[1:]}/{threads}/{key}/{tile[0]}"
                                    tests[label] = attempt(lambda:p.zonal_stats(path,fixture.FIELDS,**opts),work)
    return out


if __name__=="__main__":
    work,dest = map(Path,sys.argv[1:])
    measure(work,dest,FILES,run)

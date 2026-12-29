"""Small independent release repro. Run with the Python binding and its native library.

    python -B benchmarks/competitive/v06/check_release.py

No raster or vector packages. Uses ../check_candidate.py to write a 16×16
single-strip GeoTIFF. Exit 1 for a numerical or feature-identity disagreement.
This spot check cannot certify the release. Use the full gates for sign-off.
"""
import argparse
import copy
import hashlib
import json
import math
from pathlib import Path
import sys
import tempfile

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from check_candidate import NODATA, raster, polygon

STEPS=(0,4,5,6,7,8,9,22,23)
ORIGINS=(4_000_002,4_194_294)
FIELDS=("count","sum","mean","min","max","median")
OPTS=dict(crs="EPSG:3857",include=["key"],threads=1)


def fixture(origin):
    cells=[NODATA]*256
    zones=[]
    for j,(role,samples) in enumerate([("mask",[8192,NODATA,NODATA]),("rank",[8192,8192,7])]):
        i=16*(10-j)+3
        cells[i:i+3]=samples
        y=origin+5+j
        edge=origin+4
        for extent in (2,10):
            for k in STEPS:
                left,right=edge-k*math.ulp(edge),edge+extent
                if edge-left!=k*2.0**-31:
                    raise ArithmeticError("Unexpected coordinate spacing")
                zones.append(polygon(f"{role}-{extent}-{k}",
                                     [(left,y),(right,y),(right,y+.5),(left,y+.5)]))
    return raster(cells,origin),dict(type="FeatureCollection",features=zones)


def expected(name):
    role,extent,k=name.split("-")
    k=int(k)
    mass=0 if k<=4 else k*2.0**-32
    if role=="mask":
        value=8192 if mass else None
        return dict(count=mass,sum=mass*8192,mean=value,min=value,max=value,median=value)
    return dict(count=1+mass,sum=4099.5+mass*8192,min=7,max=8192,median=8192 if mass else 7)


def exercise(root,origin):
    import skarve
    data,zones=fixture(origin)
    tif,skv,plan_file=[root/f"case{origin}.{suffix}" for suffix in ("tif","skv","skzp")]
    tif.write_bytes(data)
    with skarve.Skarve() as engine, engine.infuse(tif) as src:
        src.compile(str(skv),predictor="auto")
        engine.verify_skv(str(skv))
    trials={}
    with skarve.prepare_zones(zones,tif,**OPTS) as plan:
        plan.save(plan_file)
        with skarve.load_zones_plan(plan_file) as loaded:
            for path in (tif,skv):
                trials[path.suffix]={
                    "fresh":skarve.zonal_stats(zones,path,FIELDS,output="records",**OPTS),
                    "RAM":plan.zonal_stats(path,FIELDS,output="records",threads=1),
                    "disk":loaded.zonal_stats(path,FIELDS,output="records",threads=1)}
    # Swap two feature IDs only. No positional answer can detect a wrong join here.
    renamed=copy.deepcopy(zones)
    a,b=renamed["features"][0],renamed["features"][-1]
    a["properties"],b["properties"]=b["properties"],a["properties"]
    other=plan_file.with_suffix(".other.skzp")
    with skarve.prepare_zones(renamed,tif,**OPTS) as swapped:
        swapped.save(other)
        with skarve.load_zones_plan(other) as disk:
            identities=[p.zonal_stats(tif,["sum"],output="records",threads=1) for p in (swapped,disk)]
    return dict(trials=trials,renamed=identities,
                files=[hashlib.sha256(p.read_bytes()).hexdigest() for p in (plan_file,other)])


def inspect_trial(origin,result):
    raw,zones=fixture(origin)
    names=[z["properties"]["key"] for z in zones["features"]]
    if set(result["trials"])!={".tif",".skv"}:
        raise ValueError("Incomplete raster comparison")
    bad=[]
    id_failures=[]
    for suffix,methods in result["trials"].items():
        if set(methods)!={"fresh","RAM","disk"}:
            raise ValueError("Incomplete plan comparison")
        for method,rows in methods.items():
            label=f"{suffix}/{method}"
            if [r.get("key") for r in rows]!=names:
                id_failures.append(label)
            for name,row in zip(names,rows,strict=True):
                want=expected(name)
                if any(k not in row or row[k]!=v for k,v in want.items()):
                    bad.append(dict(path=label,zone=name,expected=want,got=row))
    names[0],names[-1]=names[-1],names[0]
    for tag,rows in zip(("RAM","disk"),result["renamed"],strict=True):
        if [r.get("key") for r in rows]!=names:
            id_failures.append("swapped/"+tag)
        for key,row in zip(names,rows,strict=True):
            original={names[0]:names[-1],names[-1]:names[0]}.get(key,key)
            if row["sum"]!=expected(original)["sum"]:
                bad.append(dict(path="swapped/"+tag,zone=key,expected=expected(original)["sum"],got=row))
    return dict(origin=origin,numerical=len(bad),first=bad[:1],missing_ids=id_failures,
                same_file=result["files"][0]==result["files"][1])


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json",action="store_true")
    args=parser.parse_args()
    with tempfile.TemporaryDirectory() as working:
        data={str(o):exercise(Path(working),o) for o in ORIGINS}
    checks=[inspect_trial(o,data[str(o)]) for o in ORIGINS]
    failed=any(c["numerical"] or c["missing_ids"] or c["same_file"] for c in checks)
    if args.json:
        print(json.dumps(data,allow_nan=False))
    else:
        print(json.dumps(checks,indent=2,allow_nan=False))
        print("HOLD" if failed else "Spot checks passed")
    return int(failed)


if __name__=="__main__":
    sys.exit(main())

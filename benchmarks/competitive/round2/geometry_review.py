"""Recompute lower-CDF and category ties, area and ULP controls from literal inputs."""
from collections import Counter
import json
from hashlib import sha256
from itertools import product
import math
import struct
import sys

import records as rec
from evidence import must
import ortho_cases as c
import check_step as st


def compare(rows,wanted,*,ulp=False):
    if not isinstance(rows,list) or len(rows)!=len(wanted):
        return [dict(size=len(wanted),error=rows if isinstance(rows,dict) else "missing rows")]
    errors = []
    for r,w in zip(rows,wanted,strict=True):
        failures = []
        if r.keys()!=w.keys():
            failures.append("schema")
        for key,v in w.items():
            if key not in r:
                continue
            got = r[key]
            if got==v:
                continue
            if key=="sum" and got is None and v==0 and not ulp:
                continue  # established empty-output convention for the larger suite
            if key=="mean" and got is not None and v is not None and math.isclose(got,v,rel_tol=1e-14):
                continue
            failures.append(key)
        if failures:
            errors.append(dict(expected=w,actual=r,fields=failures))
    return errors


def steps():
    meta,raw=rec.extra("round-step")
    result=raw["results"]
    expect = {(axis,role) for axis in st.AXES for role in st.LEVELS}
    must(set(result["cases"])=={a+"-"+r for a,r in expect},"Missing step or orientation")
    must(result["exit"] in (0,1) and result["stdout"][-1]==("HOLD" if result["exit"] else "Step checks passed"),
         "Standalone step reproducer error")
    trials = {f"{ext}/{cpu}/fresh" for ext,cpu in product(("tif","skv"),(1,4))}
    trials.update(f"{ext}/{cpu}/{path}/{tile}" for ext,cpu,path,tile in
                  product(("tif","skv"),(1,4),("ram","disk"),(4,16)))
    trials.update(("tif/carve","skv/carve"))
    rows = 0
    issues = []
    for axis,role in sorted(expect):
        spec = result["cases"][axis+"-"+role]
        image,zones = st.fixture(axis,role,st.STEPS)
        must(spec["tiff"]==sha256(image).hexdigest() and set(spec["trials"])==trials,"Wrong controls")
        wanted = [st.expected(role,m,n) for m in st.MODES for n in st.STEPS]
        must([r["key"] for r in wanted]==[f["properties"]["key"] for f in zones["features"]],"Order")
        for name,table in sorted(spec["trials"].items()):
            ref = wanted
            if name.endswith("/carve"):
                ref = [{k:r[k] for k in ("key","sum","max")} for r in ref]
            for bad in compare(table,ref,ulp=True):
                issues.append(dict(axis=axis,role=role,path=name,**bad))
            rows += len(ref)
    return dict(source=meta["run"],exit=result["exit"],checked=rows,issues=issues)


def block_oracle():
    expected = c.oracle()
    for layer in c.LAYERS:
        lookup={r["zone_id"]:r for r in expected[layer]}
        for k in ("cut","narrow","stairs","stripes","holes"):
            must(all(lookup[k][f]==lookup[k+"-cw"][f] for f in c.FIELDS),"Reference changed on reversal")
        must(all(lookup["repeat"][f]==lookup["cut"][f] for f in c.FIELDS),"Repeated vertex")
    return expected


def orthogonal():
    meta,raw = rec.extra("round-orthogonal")
    result = raw["results"]
    shapes = c.cases()
    features = [c.feature(k,parts) for k,parts in shapes.items()]
    digest = rec.contract.digest
    must(result["zones"]==digest(dict(type="FeatureCollection",features=features)),"Geometry mismatch")
    expected = block_oracle()
    must(result["areas"]=={r["zone_id"]:r["count"] for r in expected["all"]},"GEOS disagrees on clipped area")
    plans = {f"{x}x{y}/{n}":(x,y) for (x,y),n in product(c.TILES,(1,4))}
    must(set(result["plans"])==set(plans) and all(k==digest(t) for k,t in result["tables"].items()),
         "Incomplete multi-block controls")
    trials = {}
    stats = {}
    issues = {}
    for key,plan in result["plans"].items():
        if "error" in plan:
            issues[key]=plan
            continue
        info = plan["info"]
        must(info["rows"]==len(shapes) and info["tile_size"]==[min(a,b) for a,b in zip(plans[key],(c.W,c.H))]
             and info["included_columns"]==["zone_id"],"Unexpected plan")
        stats[key]=info
    for layer,inp in result["inputs"].items():
        values = [c.cell(x,y,layer) for y in range(c.H) for x in range(c.W)]
        must(inp["raw"]==digest(struct.pack(f"<{len(values)}h",*values)) and all(
             inp[f"skv{edge}"]["chunk"]==edge and inp[f"skv{edge}"]["predictor"]=="byte_delta_v1"
             for edge in (64,256)),"Different scalar grid or recipe")
        for kind,n in product(("array","tile","strip","skv64","skv256"),(1,4)):
            label = f"{layer}/{kind}/{n}"
            trials[label+"/sum/fresh"] = [dict(zone_id=r["zone_id"],sum=r["sum"]) for r in expected[layer]]
            trials[label+"/full/fresh"] = expected[layer]
            for key,mode in product(stats,("memory","disk")):
                trials[f"{label}/full/{mode}/{key}"] = expected[layer]
    must(set(result["inputs"])==set(c.LAYERS) and result["calls"].keys()==trials.keys(),"Missing block calls")
    variants = {}
    for name,want in trials.items():
        key = result["calls"][name]
        layer,kind,n,mode,*_ = name.split("/")
        if (layer,mode,key) not in variants:
            variants[layer,mode,key]=compare(result["tables"][key],want)
        differences = variants[layer,mode,key]
        if differences:
            issues[name] = dict(count=len(differences),first=differences[0])
    must(set(result["invalid"])==set(c.invalid()),"Missing ambiguous examples")
    for name,item in result["invalid"].items():
        for op in ("fresh","prepare"):
            val = item[op]
            if not isinstance(val,dict) or val.get("error")!="EngineError" or not ("1 zone is not valid" in val["reason"] and
                 {"cross":"outline crosses itself","overlap":"parts overlap","escaped":"hole reaches outside",
                  "holes":"holes overlap"}[name] in val["reason"]):
                issues[name+"/"+op]=val
    return dict(source=meta["run"],issues=issues,cases=len(shapes),queries=len(trials),plans=stats,
                tables=len(result["tables"]),checked=sum(map(len,trials.values())),invalid=result["invalid"])


if __name__=="__main__":
    for key,score in (("round-step",steps),("round-orthogonal",orthogonal)):
        if (rec.PUBLIC/key).is_dir():
            data=score()
            print(key,data["checked"],len(data["issues"]))
            if key=="round-step":
                print(Counter((r["axis"],r["role"]) for r in data["issues"]))
                print(data["issues"][:1])
            else:
                print(list(data["issues"].items())[:3])

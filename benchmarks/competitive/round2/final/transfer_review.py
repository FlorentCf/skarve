"""Score extra geometry using exact clipped areas and audit each JS value before and after export."""
import base64
import csv
from hashlib import sha256
import io
import json
import re

import controls
from controls import rec, must, geometry_review
import cases
from target import SHA, PREVIOUS, HERE

VIEWS=("inline","native","inlinePlan","inlineCopy","nativePlan","nativeCopy","pythonCopy")
SAVED=("python","pythonCopy","inlinePlan","inlineCopy","nativePlan","nativeCopy")
FORMATS=("json","jsonl","csv")
OUTPUTS={"sum","count"}


def js(v):
    if type(v) is int and abs(v)>2**53-1:
        return {"bigIntText":str(v)}
    if isinstance(v,dict):
        return {k:js(t) for k,t in v.items()}
    if isinstance(v,list):
        return [js(t) for t in v]
    return v


def same(got,want):
    if isinstance(want,dict):
        return isinstance(got,dict) and set(got)==set(want) and all(same(got[k],v) for k,v in want.items())
    if isinstance(want,list):
        return isinstance(got,list) and len(got)==len(want) and all(
            same(a,b) for a,b in zip(got,want,strict=True))
    return got==want and type(got) is type(want)


def table_ok(got,want):
    # The metric columns are binary64 in Python. Require exact integer types
    # only in the ID and metadata columns, where JSON number kinds matter.
    if not isinstance(got,list) or len(got)!=len(want):
        return False
    for row,target in zip(got,want,strict=True):
        if not isinstance(row,dict) or list(row)!=list(target):
            return False
        for k,b in target.items():
            a=row[k]
            if k in OUTPUTS:
                if type(a) not in (int,float) or a!=b:
                    return False
            elif not same(a,b):
                return False
    return True


def columns_ok(cols,expected):
    # JSON.stringify saves typed numeric arrays as objects indexed by the
    # zero-based decimal position. Only metrics use this representation.
    if not isinstance(cols,dict) or list(cols)!=list(expected[0]):
        return False
    indices=list(map(str,range(len(expected))))
    columns=[]
    for name,values in cols.items():
        if name in OUTPUTS and isinstance(values,dict):
            if list(values)!=indices:
                return False
            values=[values[i] for i in indices]
        if not isinstance(values,list) or len(values)!=len(expected):
            return False
        columns.append(values)
    observed=[dict(zip(cols,row,strict=True)) for row in zip(*columns,strict=True)]
    return table_ok(observed,expected)


def exported(text,fmt):
    if fmt=="csv":
        reader=csv.DictReader(io.StringIO(text))
        rows=list(reader)
        if reader.fieldnames!=[*cases.NAMES,"sum","count"]:
            return []
        for r in rows:
            for k in ("key","safe","nest","sum","count"):
                r[k]=json.loads(r[k])
        return rows
    if fmt=="jsonl":
        return [json.loads(row) for row in text.splitlines()]
    result=json.loads(text)
    if fmt=="geojson":
        return [f["properties"] for f in result["features"]]
    return result


def binding(v,report):
    issues=[]
    def expect(ok,label):
        if not ok:
            issues.append(label)
    must(report["node"]==v and re.fullmatch(r"v\d+\.\d+\.\d+",v) and
         re.fullmatch("[0-9a-f]{64}",report["binary"]),"Invalid Node receipt")
    if report["exit"]:
        return dict(version=v,issues=[report.get("error","Node failed")])
    data=report["observed"]
    want=[dict(**f["properties"],sum=16+i,count=1) for i,f in enumerate(cases.mixed()["features"])]
    typed=js(want)
    expect(data["version"]==v and data["before"]==data["after"],"Session balance")
    expect(set(data["views"])==set(VIEWS),"Missing or additional views")
    checks=0
    for name in VIEWS:
        obj=data["views"].get(name,{})
        rows=obj.get("rows",[])
        cols=obj.get("columns",{})
        expect(table_ok(rows,typed),name+" records")
        expect(columns_ok(cols,typed),name+" columns")
        expect(obj.get("unique")==len(want) and obj.get("joined")==[r["sum"] for r in want],
               name+" Map and Set")
        for fmt in FORMATS+(("geojson",) if name in ("inline","native") else ()):
            key=name+"."+fmt
            text=data["exports"].get(key)
            try:
                valid=isinstance(text,str) and table_ok(exported(text,fmt),want)
            except (ValueError,TypeError,KeyError,csv.Error):
                valid=False
            expect(valid,key)
            checks+=1
    expect(len(data["exports"])==checks,"Unexpected export count")
    for key in ("inlinePlan","nativePlan","inlineCopy","nativeCopy","python"):
        details=data[key]
        expect(details.get("names")==cases.NAMES and details.get("bytes",0)>0,key+" plan fields")
    for bound in ("low","high"):
        for field in ("key","nest"):
            k=bound+field
            expect(data["refusals"][k].get("error")=="RangeError" if
                   isinstance(data["refusals"][k],dict) else False,"Unrepresentable "+k)
    for k in ("altered","truncated","wrongVersion"):
        refusal=data["refusals"][k]
        expected_reason="version" if k=="wrongVersion" else "checksum"
        expect(isinstance(refusal,dict) and refusal.get("error")=="RasterEngineError" and
               expected_reason in refusal.get("reason",""),"Damage "+k)
    expect(same(data["retry"],js(cases.KEYS)),"Recovery")
    files=report["files"]
    expect(set(files)==set(report["from_node"])==set(SAVED),"Missing plan")
    for name,record in files.items():
        b=base64.b64decode(record["file"],validate=True)
        must(b[:8]==b"SKZP\x02\0\0\0" and sha256(b).hexdigest()==record["sha256"],
             "Corrupt recorded file")
        expect(table_ok(report["from_node"].get(name),want),name+" Python reload")
    for first,copy in (("inlinePlan","inlineCopy"),("nativePlan","nativeCopy"),("python","pythonCopy")):
        expect(first in files and files.get(first)==files.get(copy),"Byte stability "+first)
    return dict(version=v,ids=len(want),bigints=sum(abs(x)>=2**53 for x in cases.KEYS),
                js_tables=len(data["views"])*2,exports=len(data["exports"]),python_reads=len(files),
                files=len(set(item["sha256"] for item in files.values())),
                refusals=len(data["refusals"]),issues=issues)


def geometry(result):
    expected=cases.expect()
    must(result["cases"].keys()==expected.keys() and result["exit"]==0 and
         result["stdout"]==["Step checks passed"],"Incomplete extra geometry control")
    _,original=rec.extra("round-step")
    rows=0
    problems=[]
    for case,data in result["cases"].items():
        old=original["results"]["cases"][case]
        must(data["tiff"]==old["tiff"] and data["trials"].keys()==old["trials"].keys(),
             "Different TIFF or path coverage")
        for key,table in data["trials"].items():
            want=expected[case]
            if key.endswith("/carve"):
                want=[dict(key=r["key"],sum=r["sum"],max=r["max"]) for r in want]
            for error in geometry_review.compare(table,want,ulp=True):
                problems.append(dict(case=case,path=key,**error))
            rows+=len(want)
    must(rows==15840,"Slanted/stepped row denominator")
    return dict(geometries=sum(map(len,expected.values())),checked=rows,issues=problems)


def score():
    meta=rec.validated("final-transfer")
    raw=rec.read_json(rec.PUBLIC/"final-transfer/probes.json")
    must(raw["sha"]==SHA and raw["base"]==PREVIOUS and raw["binaries"]=={
        SHA:meta["binaries"]["libraster_engine.so"],PREVIOUS:meta["binaries"]["previous.so"]},
        "Wrong paired binaries")
    must(set(raw["files"])=={"transfer.py","target.py","cases.py","mixed.mjs","../runner.py",
         "../step.py","../plan_cases.py","../check_keys.py","../identity.mjs","../check_step.py",
         "../public/round-identity/probes.json","../../check_candidate.py"},"Incomplete driver history")
    for name,digest in raw["files"].items():
        path=(HERE/name).resolve()
        must(path.is_relative_to(rec.ROOT) and sha256(path.read_bytes()).hexdigest()==digest,
             "Changed control script "+name)
    step=raw["control"]["check_step"]
    keys=raw["control"]["check_keys"]
    must(step["exit"]==keys["exit"]==1 and step["stdout"][-1]=="HOLD"
         and "4 unique keys in 6 rows" in keys["stdout"][0],"Parent did not reproduce both failures")
    reports=[json.loads(line) for line in step["stdout"][:-1]]
    must(len(reports)==6 and {(r["axis"],r["role"]) for r in reports}==
         {(axis,role) for axis in ("north","south") for role in ("mask","rank","extreme")} and
         all(r["expected"][:2]==r["actual"][:2] and
             r["expected"][-1]["key"]==r["actual"][-1]["key"]=="far-5" and
             r["expected"][-1]["sum"]!=r["actual"][-1]["sum"] for r in reports),
         "Different parent numerical failures")
    must(keys["stdout"][2:4]==["9007199254740992 | 9007199254740992 | 16",
         "9007199254740993 | 9007199254740992 | 18"],"Different parent collisions")
    shapes=geometry(raw["geometry"])
    nodes=[binding(version,item) for version,item in sorted(raw["mixed"].items())]
    must({n["version"].split(".")[0] for n in nodes}>={"v22","v24"},"Missing Node versions")
    hashes={z["sha256"] for entry in raw["mixed"].values() for z in entry["files"].values()}
    must(len(hashes)==1,"Different mixed plan bytes across bindings or versions")
    return dict(source=meta["run"],controls={"check_step":step["exit"],"check_keys":keys["exit"]},
                geometry=shapes,nodes=nodes,mixed_sha256=hashes.pop())


if __name__=="__main__":
    print(json.dumps(score(),indent=2)[:2600])

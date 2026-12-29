"""Rescore padding, projection, ground area and multi-chunk stencil observations."""
import json
import math
import struct

from contract import CPUS, digest
from gate_review import authenticate, BUDGETS, CONTROLS, cross, group
from evidence import must
import partition_probe as pp
import contact_probe as contact


def padding(label, actual, tables):
    checks=group()
    edge=2**22-6.
    roles=contact.VALUES
    keys=[f"{role}_{k}" for role in roles for k in range(25)]
    must(edge==actual["edge"] and actual["step"]==math.ulp(edge)==2**-31 and keys==actual["ids"],
         "Changed coordinate scale")
    checks.update(onsets={},missed_above_four={},controls={})
    for length in (8,16):
        image=actual["images"][str(length)]
        tr=[4e6,1.,0.,edge-6+length,0.,-1.] if label=="north" else [-edge+6-length,1.,0.,4e6+16,0.,-1.]
        h,w=(length,16) if label=="north" else (16,length)
        raw=[[contact.NODATA]*w for _ in range(h)]
        for j,values in enumerate(roles.values()):
            for p,v in enumerate(values):
                if label=="north":
                    raw[length-5-p][4+j]=v
                else:
                    raw[11-j][length-5-p]=v
        must(image["tr"]==tr and image["shape"]==[h,w] and set(image["trials"])==BUDGETS
             and image["raw"]==digest(b"".join(struct.pack("<h",i) for row in raw for i in row)),
             "Changed samples, padding or affine")
        results={}
        for tag,methods in image["trials"].items():
            must(set(methods)==CONTROLS,"Missing path")
            for mode,key in methods.items():
                results[tag+"/"+mode]=tables[key]
        for tag,key in image["carve"].items():
            results[tag+"/carve"]=tables[key]
        must(len(results)==14,"Unexpected count of support tests")
        for path,rows in results.items():
            tag=f"{length}/{path}"
            carve=path.endswith("/carve")
            expected=[]
            for role,values in roles.items():
                for k in range(25):
                    full=contact.reference(values,k if k>4 else 0,actual["step"],1)
                    row=dict(zip(contact.FIELDS,full,strict=True),zone_id=f"{role}_{k}")
                    expected.append({s:row[s] for s in ("zone_id","sum","max")} if carve else row)
            cross(checks,tag,rows,expected,disk=path.endswith("/disk"))
            if not isinstance(rows,list):
                continue
            onset, missed = {}, {}
            for j,role in enumerate(roles):
                field=("max","max","median")[j]
                if carve and role=="rank":
                    continue
                kept = [k for k in range(25) if rows[25*j+k][field]==8192]
                onset[role]=min(kept,default=None)
                missed[role]=[k for k in range(5,25) if k not in kept]
            checks["onsets"][tag]=onset
            checks["missed_above_four"][tag]=missed
            checks["controls"][tag]={str(k):rows[25+k] for k in (4,5,8,9,22,23)}
    return checks


def partition(actual,tables):
    out=group()
    out["fresh_differences"]=[]
    must(len(actual["cases"])==3*6*2*2,"Wrong multi-chunk design")
    for tag,entries in actual["cases"].items():
        wanted=[]
        for key,spec in pp.cases():
            r=pp.truth(spec)
            a=dict(zone_id=key,sum=r["sum"],count=r["count"])
            if tag.endswith("/simple"):
                a.update(min=pp.LEVELS[0],max=pp.LEVELS[-1])
            else:
                a.update(median=r["median"],majority=r["majority"])
                a.update(zip([f"p{i}" for i in pp.PERCENT],r["ranks"],strict=True))
            wanted.append(a)
        must(set(entries)==CONTROLS,"Lost reader")
        for method,k in entries.items():
            rows=tables[k]
            cross(out,tag+"/"+method,rows,wanted,disk=method=="disk")
            if method!="fresh":
                numeric=lambda t:[{k:v for k,v in row.items() if k!="zone_id"} for row in t]
                if isinstance(rows,list) and numeric(rows)!=numeric(tables[entries["fresh"]]):
                    out["fresh_differences"].append(tag+"/"+method)
    return out


def projection(data,tables):
    out=group()
    out["binding"]=[data["ram"],data["disk"]]
    out["reject"]=data["reject"]
    must(set(data["trials"])==BUDGETS,"Incomplete projection probe")
    for name, entries in data["trials"].items():
        for method,k in entries.items():
            cross(out,name+"/"+method,tables[k],tables[data["oracle"]],disk=method=="disk")
    return out


def area(data,tables):
    out=group()
    out["worst_scaled"]=0.
    must(len(data["observed"])==8,"Incomplete area test")
    for name,entries in data["observed"].items():
        expected=tables[data["refs"][name.split(".")[0]]]
        for method,k in entries.items():
            actual=tables[k]
            cross(out,name+"/"+method,actual,expected,disk=method=="disk")
            if isinstance(actual,list):
                for row,wanted in zip(actual,expected,strict=True):
                    for key,v in row.items():
                        if key!="zone_id":
                            out["worst_scaled"]=max(out["worst_scaled"],abs(v-wanted[key])/max(1.,abs(wanted[key])))
    return out


def score():
    meta,raw=authenticate("next-depth")
    tables=raw["tables"]
    must(all(k==digest(t) for k,t in tables.items()),"Changed raw responses")
    results=raw["results"]
    out=dict(source=meta["run"])
    for name,data in results.items():
        must("error" not in data, f"Panel error {name} {str(data)[:260]}")
        if name in ("north","west"):
            out[name]=padding(name,data,tables)
        else:
            out[name]={"multi":partition,"area":area,"projection":projection}[name](data,tables)
    return out


if __name__=="__main__":
    print(json.dumps(score(),indent=2,sort_keys=True,allow_nan=False))

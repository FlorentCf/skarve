"""Rebuild literal scalar bytes and integer reference areas without a reader."""
import json
import math
import struct

from contract import LAYOUT_KEYS, options, digest, resolved
from gate_review import authenticate, BUDGETS, CONTROLS, cross, group
from evidence import must
from metadata_review import f64
from contact_probe import VALUES, FIELDS, NODATA, reference

KINDS={"int8":"b","uint16":"H","int32":"i","uint32":"I"}


def opposing(axis, spec, tables):
    checks=group()
    edge=2**22-6.
    tr=[edge-4,1.,0.,4e6+16,0.,-1.] if axis=="east" else [4e6,1.,0.,-edge+4,0.,-1.]
    grid=[[NODATA]*16 for _ in range(16)]
    expected=[]
    for j,(role,values) in enumerate(VALUES.items()):
        for i,v in enumerate(values):
            r,c=(11-j,5-i) if axis=="east" else (5-i,4+j)
            grid[r][c]=v
        for width in (2,10):
            for k in range(25):
                ans=reference(values,k if k>4 else 0,math.ulp(edge),1)
                expected.append(dict(zip(FIELDS,ans,strict=True),zone_id=f"{role}_{width}_{k}"))
    must(spec["tr"]==tr and spec["edge"]==edge and spec["step"]==math.ulp(edge)
         and spec["ids"]==[x["zone_id"] for x in expected] and
         spec["raw"]==digest(struct.pack("<256h",*(n for row in grid for n in row)))
         and set(spec["trials"])==BUDGETS, "Changed far-edge probe")
    checks.update(onsets={},missed_above_four={})
    for key,methods in spec["trials"].items():
        must(set(methods)==CONTROLS,"Missing path")
        for method,idx in methods.items():
            label=key+"/"+method
            rows=tables[idx]
            cross(checks,label,rows,expected,disk=method=="disk")
            if not isinstance(rows,list):
                continue
            for j,role in enumerate(VALUES):
                field=("max","mean","median")[j]
                for i,width in enumerate((2,10)):
                    tag=f"{width}/{role}/{label}"
                    seen=[n for n in range(25) if rows[50*j+25*i+n][field]==8192]
                    checks["onsets"][tag]=min(seen,default=None)
                    checks["missed_above_four"][tag]=[n for n in range(5,25) if n not in seen]
    return checks


def oracle(kind):
    n,h,w=5,73,137
    fmt=KINDS[kind]
    size=struct.calcsize("<"+fmt)
    signed=kind.startswith("int")
    limit=1<<(8*size)
    least=-limit//2 if signed else 0
    highest=least+limit-1
    nd=least if signed else highest
    expected=[dict(zone_id=key) for key in ("frame","edge")]
    samples=[]
    bands=[]
    for b in reversed(range(n)):
        a=[]
        mask=[]
        total,weights=[0,0],[0,0]
        low,high=[highest]*2,[least]*2
        for y in range(h):
            for x in range(w):
                v=least+1+(1187*x+10007*y+83*b)%(limit-2)
                if y==0 and x<=1:
                    v=least if x==0 else highest
                if (x+y*7+b*11)%31==0:
                    v=nd
                a.append(v)
                mask.append(255 if v!=nd else 0)
                if v==nd:
                    continue
                for j,u in enumerate((16,max(0,min(4,10-4*x))*max(0,min(4,9-4*y)))):
                    if u:
                        weights[j]+=u
                        total[j]+=u*v
                        low[j]=min(v,low[j])
                        high[j]=max(v,high[j])
        for i,row in enumerate(expected):
            desc=dict(sum=total[i]/16,count=weights[i]/16,min=low[i],max=high[i],mean=total[i]/weights[i])
            row.update({f"band_{b+1}_{k}":v for k,v in desc.items()})
        samples.append(dict(samples=digest(struct.pack(f"<{w*h}{fmt}",*a)),mask=digest(bytes(mask))))
        bands.append(dict(scalarType=kind,nodataBits=f64(nd),maskFlags=8,scaleBits=f64(1),offsetBits=f64(0),
                          originalBandIndex=b,description="",unit=None))
    return samples,bands,expected


def scalar(kind,spec):
    out=group()
    out.update(verified=0,scalars=0)
    samples,bands,expected=oracle(kind)
    must(spec["shape"]==[5,73,137] and samples==spec["raw"] and expected==spec["expected"]
         and set(spec["outputs"])==set(options(5)),"Independent scalar check failed")
    for label,entry in {"source":dict(answer=spec["source"]),**spec["outputs"]}.items():
        data=entry["answer"]
        if not data or "error" in data:
            out["issues"][label]=data or entry["receipt"]
            continue
        if label!="source":
            opts=options(5)[label]
            must(entry["options"]==opts,"Different parameters")
            out["verified"]+=1
            header=resolved(kind,opts)
            receipt={k:entry["receipt"].get(k) for k in LAYOUT_KEYS}
            if receipt!=header or data["layout"]!=header:
                out["issues"][label+"/header"]=[receipt,data["layout"],header]
        if data["metadata"]["bands"]!=bands[::-1]:
            out["issues"][label+"/source"]=data["metadata"]["bands"][0]
        if isinstance(data["reads"],list):
            parts=[b for r in data["reads"] for b in r["bands"]]
            must(len(parts)==5,"Missing channel")
            for j,b in enumerate(parts):
                if (b["sourceBand"]!=4-j or b["metadata"]!=bands[j] or
                        samples[j]!={k:b[k] for k in ("samples","mask")}):
                    out["issues"][f"{label}/band-{4-j}"]=b
                else:
                    out["scalars"]+=73*137
        else:
            out["issues"][label+"/window"]=data["reads"]
        cross(out,label+"/query",data["queries"],expected)
    return out


def score():
    meta,raw=authenticate("next-extent")
    tables=raw["tables"]
    must(all(k==digest(t) for k,t in tables.items()),"Changed raw responses")
    results=raw["results"]
    out=dict(source=meta["run"])
    must(set(results)=={"east","south",*KINDS},"Missing supplementary group")
    for name,data in results.items():
        must("error" not in data,f"Panel error {name} {str(data)[:260]}")
        out[name]=scalar(name,data) if name in KINDS else opposing(name,data,tables)
    return out


if __name__=="__main__":
    print(json.dumps(score(),indent=2,sort_keys=True,allow_nan=False))

"""Verify every prefix, mask and small zonal answer from integer coordinates alone."""
from __future__ import annotations

import argparse
from collections import Counter
from functools import lru_cache
from hashlib import sha256
import json
from pathlib import Path
import re
from struct import pack

from agreement import ROOT
from evidence import must,read_json
from reproduce import CANDIDATE
import strip_windows as sw

BASE=ROOT/"data/rc/public/prefixes"
TYPES=dict(uint8="B",uint16="H",uint32="I",int16="h",float32="f",float64="d")
NATIVE="skarve_native_geotiff"


def sample(s,b,x,y):
    if s.name=="run":
        v=(1+x//389)*32771+8191*(y//13)
    else:
        a=(17*y*x)%65521 + ((y+1)*(x+1))%1177
        a+=373*y+181*x+173*b
        if s.dtype in ("float32","float64"):
            v=((a%2097151)-1048575)/128
        elif s.dtype=="int16":
            v=(a&65535)-32768
        else:
            v=a&((1<<s.bits)-1)
    if s.mask:
        return v,(x+3*y)%7!=0
    if (7*y+x+b)%61==0:
        return 0,False
    return v,v!=0


def cells(s,b,box):
    x,y,w,h=box
    for j in range(y,y+h):
        for i in range(x,x+w):
            yield sample(s,b,i,j)


def plane(s,b,box):
    values=bytearray()
    mask=bytearray()
    fmt="<"+TYPES[s.dtype]
    for v,valid in cells(s,b,box):
        values.extend(pack(fmt,v))
        mask.append(255 if valid else 0)
    return dict(samples=sha256(values).hexdigest(),mask=sha256(mask).hexdigest(),
                size=len(values),count=len(mask))


@lru_cache(maxsize=None)
def raw_reference(s):
    return [dict(parts=[plane(s,b,box) for b in bands]) for box,bands in sw.windows(s)]


@lru_cache(maxsize=None)
def answers(s,case):
    def one(b,box):
        vs=[v for v,valid in cells(s,b,box) if valid]
        return [sum(vs),len(vs),min(vs,default=None),max(vs,default=None)]
    return [[one(b,box) for b in range(s.bands-1,-1,-1)] for box in sw.regions(s,case)]


def compare_rows(observed,truth):
    errors=[]
    for i,(group,reference) in enumerate(zip(observed,truth,strict=True)):
        for b,(row,wanted) in enumerate(zip(group,reference,strict=True)):
            # An empty sum can be null or zero. Preserve the actual answer in the ledger.
            actual=list(row)
            if actual[0] is None and wanted[1]==0:
                actual[0]=0
            if actual!=wanted:
                errors.append([i,len(group)-b])
    return errors


def summarize(s,group,records,used):
    totals=Counter()
    problems=[]
    raw=group["raw"]
    if "error" in raw or raw.get("reader")!=NATIVE:
        problems.append(["read_window",raw.get("error","other reader")])
        totals["failed_handles"]+=1
    else:
        for i,(actual,wanted) in enumerate(zip(raw["values"],raw_reference(s),strict=True)):
            if "error" in actual:
                problems.append(["window",i,actual["error"]])
                totals["failed_windows"]+=1
                continue
            totals["windows"]+=1
            if len(actual["parts"])!=len(wanted["parts"]):
                totals["wrong_windows"]+=1
                problems.append(["window",i,"wrong number of bands"])
                continue
            totals["samples"]+=sum(item["count"] for item in wanted["parts"])
            if actual!=wanted:
                totals["wrong_windows"]+=1
                for j,(a,b) in enumerate(zip(actual["parts"],wanted["parts"],strict=True)):
                    bad=[k for k in b if a.get(k)!=b[k]]
                    if bad:
                        problems.append(["window",i,j,bad])
    ids=[(k,t,m) for k in sw.CASES for t,m in sw.ORDERS]
    measured=group["tables"]
    must([(v["case"],v["threads"],v["order"]) for v in measured]==ids,"Changed table order")
    seen={}
    for r in measured:
        case=r["case"]
        idx=[case,r["threads"],r["order"]]
        if "answer" in r:
            key=r["answer"]
            used.add(key)
            must(key in records and "error" not in r,"Missing or inconsistent record")
        if "error" in r or r.get("reader")!=NATIVE:
            totals["failed_tables"]+=1
            problems.append([*idx,r.get("error","other reader")])
            continue
        key=r["answer"]
        if seen.setdefault(case,key)!=key:
            totals["changed_order"]+=1
        errors=compare_rows(records[key],answers(s,case))
        totals["tables"]+=1
        totals["rows"]+=sw.N
        totals["bands"]+=sw.N*s.bands
        if errors:
            totals["wrong_tables"]+=1
            totals["wrong_bands"]+=len(errors)
            problems.append([*idx,errors])
    return dict(counts=dict(totals),problems=problems)


def replay(doc):
    names={s.name for s in sw.IMAGES}
    must(doc["programs"]==sw.programs() and doc["plan"]==sw.plan() and
         set(doc["results"])==set(doc["inputs"])==names,"Different native window protocol")
    archive=doc["answers"]
    must(all(sw.signature(v)==k for k,v in archive.items()),"Different recorded answers")
    used=set()
    changed=[]
    details={}
    counts=[Counter() for _ in range(sw.ATTEMPTS)]
    for s in sw.IMAGES:
        rec=doc["inputs"][s.name]
        magic=bytes.fromhex(rec["header"])
        codebook=rec["first_block"]
        must(len(magic)==4 and magic[:2]==(b"MM" if s.big else b"II")
             and int.from_bytes(magic[2:],"big" if s.big else "little")==(43 if s.large else 42)
             and re.fullmatch("[a-f0-9]{64}",rec["sha256"]) and rec["bytes"]>0
             and len(codebook["counts"])==4 and codebook["clears"]>=1,"Unverified input")
        passes=doc["results"][s.name]
        must(len(passes)==sw.ATTEMPTS,"Missing repeat")
        if any(group!=passes[0] for group in passes[1:]):
            changed.append(s.name)
        checks=[]
        for i,group in enumerate(passes):
            item=summarize(s,group,archive,used)
            counts[i].update(item["counts"])
            checks.append(item)
        details[s.name]=checks
    must(set(archive)==used,"Unclaimed table")
    return dict(changed=changed,details=details,inputs=doc["inputs"],passes=[dict(c) for c in counts])


def analyze(folder=BASE,candidate=CANDIDATE):
    from public_ledger import validate
    meta=validate(folder,candidate)
    doc=read_json(folder/"probes.json")
    must(meta["study"]=="prefixes" and doc["library"]==meta["binaries"]["libraster_engine.so"]
         and meta["cpu_ids"][:4]==doc["cpu_ids"] and not meta["series"],"Unmatched native worker")
    return dict(run=meta["run"],candidate=candidate,**replay(doc))


if __name__=="__main__":
    cmd=argparse.ArgumentParser(description=__doc__)
    cmd.add_argument("--folder",type=Path,default=BASE)
    cmd.add_argument("--candidate",default=CANDIDATE)
    cmd.add_argument("--out",type=Path)
    args=cmd.parse_args()
    result=analyze(args.folder,args.candidate)
    if args.out:
        args.out.write_text(json.dumps(result,indent=2,sort_keys=True,allow_nan=False)+"\n")
    print(json.dumps({k:v for k,v in result.items() if k not in ("inputs","details")}))

"""Verify the independent geometry, strided fields, layout and cross-reader matrix."""
from collections import Counter
import itertools
import math
import re

from revision import BASE, HERE, ROOT, SHA, automatic
import review516 as previous
from review516 import must, rec, read_json
import review060
import spans as s
import span_oracle as oracle


def compare(rows, image, expected):
    digest, worst, errors, count = {}, 0., [], 0
    table = Counter()
    plan = itertools.product(oracle.METHODS,(1,4),oracle.METRICS)
    for (method,cpu,stats),(k,n,fields,got) in zip(plan,rows,strict=True):
        must((k,n,tuple(fields))==(method,cpu,stats),"Unexpected span method")
        indexes = [(6*i+oracle.METRICS[0].index(f),f) for i in range(image[1]) for f in stats]
        must(len(got)==len(expected),"Missing shape")
        digest[method,cpu,stats] = s.c.digest(got)
        table[method] += len(got)*len(indexes)
        for pos,(row,want) in enumerate(zip(got,expected,strict=True)):
            for v,(j,f) in zip(row,indexes,strict=True):
                count += 1
                must(type(v) in (float,int) and math.isfinite(v),"Missing or non-finite result")
                err = abs(v-want[j])
                worst = max(worst,err)
                limit = 0 if f in ("min","max","pixels") else 1e-10 + 1e-12*abs(want[j])
                if err>limit:
                    errors.append([method,cpu,f,pos,j,v,want[j]])
    cpu_diffs = sum(digest[m,1,t]!=digest[m,4,t] for m in oracle.METHODS for t in oracle.METRICS)
    return dict(calls=len(rows),fields=count,by_path=dict(table),worst=worst,wrong=len(errors),
                examples=errors[:4],by_cpu=cpu_diffs),digest


def score():
    meta, raw = rec.validated("spans-check"),read_json(rec.PUBLIC/"spans-check/probes.json")
    must(raw["sha"]==SHA and raw["base"]==BASE and raw["seed"]==rec.contract.SEED and
         raw["binaries"]=={SHA:meta["binaries"]["libraster_engine.so"],BASE:meta["binaries"]["previous.so"]}
         and raw["files"]=={f:s.c.digest((ROOT/"v06"/f).read_bytes()) for f in ("contract.py","fixtures.py")}
         and raw["drivers"]=={f:s.c.digest((HERE/f).read_bytes()) for f in s.FILES}
         and raw["shapes"]==s.c.digest(list(s.geometry())),"Different span study")
    errors,grid,spans = [],[],[]
    for spec,item,other in zip(s.CASES,raw[SHA]["edges"],raw[BASE]["edges"],strict=True):
        w,h,n,dtype = spec[:4]
        edge,pred = automatic(w,h,n,dtype)
        values = review060.regenerate(*spec)
        must(item["expected"]==values and item["case"]==list(spec),"Changed threshold input")
        builds = item["builds"]
        for j,(b,read,size) in enumerate(zip(builds,other,(edge,edge,128,256),strict=True)):
            receipt = b.get("receipt",{})
            layout = dict(chunk_edge=size,predictor=pred,codec="deflate",payload_layout="band",band_group=4)
            count = n*math.ceil(w/size)*math.ceil(h/size)
            if (read!=dict(layout=layout,pixels=values) or b.get("read")!=read or not receipt or
                    receipt.get("bands")!=n or receipt.get("predictor")!=pred or
                    receipt.get("chunk_edge")!=size or receipt.get("byte_length")!=b.get("length") or
                    receipt.get("leaf_chunks")!=count or receipt.get("physical_payloads")!=count):
                errors.append(f"{spec} build {j}")
        fixed = builds[2 if edge==128 else 3]
        if not (builds[0]==builds[1]==fixed):
            errors.append(f"{spec} default vs explicit")
        grid.append(dict(case=spec,edge=edge,predictor=pred,bytes=fixed.get("length")))
    for image,a,b in zip(oracle.IMAGES,raw[SHA]["spans"],raw[BASE]["spans"],strict=True):
        must(a["image"]==b["image"]==list(image) and re.fullmatch("[a-f0-9]{64}",a["tif"])
             and a["tif"]==b["tif"],"Changed interleaved TIFF")
        want = oracle.expected(image)
        new,left = compare(a["rows"],image,want)
        old,right = compare(b["rows"],image,want)
        if any(s["wrong"] or s["by_cpu"] for s in (new,old)):
            errors.append(f"{image} span result or concurrency")
        spans.append(dict(image=image,current=new,previous=old,by_version=sum(left[k]!=right[k] for k in left)))
    return dict(source=meta["run"],edge_cases=grid,spans=spans,errors=errors,
                fields=sum(r["current"]["fields"] for r in spans),cross_reads=4*len(grid),
                cells=sum(map(len,oracle.weights())),shapes=len(oracle.weights()))

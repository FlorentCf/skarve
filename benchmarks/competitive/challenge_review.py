"""Recount codec, mixed-vector and exact-rank controls without loading Skarve."""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import json
import math
from pathlib import Path
import re

from agreement import ROOT
import challenge
import codec_cases as codec
from evidence import must
import gpkg_cases as batch
import rank_offsets as ranks
from reproduce import CANDIDATE

BASE=ROOT/"data/rc/public/challenge"
THREADS=[1,4,4]


def quarter_grid():
    """Enumerate subpixel centres. No GEOS, cell clipping or polygon code."""
    rows=[]
    for parts in batch.zones():
        counts=Counter()
        for sign,(x0,y0,x1,y1) in parts:
            for u in range(max(0,x0),min(4*batch.W,x1)):
                for v in range(max(0,y0),min(4*batch.H,y1)):
                    counts[u//4,v//4]+=sign
        valid=[(batch.value(*k),n) for k,n in counts.items() if n and batch.value(*k) is not None]
        if not valid:
            rows.append([0.,0.,None,None,None])
        else:
            samples=[v for v,n in valid for _ in range(n)]
            rows.append([sum(samples)/16,len(samples)/16,float(min(samples)),float(max(samples)),
                         sum(samples)/len(samples)])
    return rows


def regenerate():
    """Optional NumPy check. Recreate samples, masks and statistics without any raster reader."""
    expected={}
    for spec in codec.FILES:
        name,_,_,bands,w,h,block,_=spec
        pixels,mask=codec.generate(spec)
        raw=hashlib.sha256()
        for x,y,dx,dy in codec.windows(w,h,block):
            for band in dict.fromkeys((bands-1,0,bands//2)):
                for a in (pixels,mask):
                    raw.update(a[band,y:y+dy,x:x+dx].tobytes())
        table=[]
        for x,y,dx,dy in codec.regions(w,h,block):
            # Masked cells never contribute. All planted values are dyadic.
            values=pixels[0,y:y+dy,x:x+dx][mask[0,y:y+dy,x:x+dx]>0]
            table.append([math.fsum(values),len(values),float(values.min()) if values.size else None,
                          float(values.max()) if values.size else None])
        expected[name]=(raw.hexdigest(),codec.digest(table))
    return expected


def check_images(results,base,expected=None):
    rows={}
    for spec in codec.FILES:
        name,dtype,predictor,bands,w,h,block,layout=spec
        windows=list(codec.windows(w,h,block))
        selection=list(dict.fromkeys((bands-1,0,bands//2)))
        n=sum(dx*dy for _,_,dx,dy in windows)*len(selection)
        for method in ("LZW","DEFLATE"):
            key=method+"-"+name
            first=base[key]
            if "error" in results[key]:
                continue
            item=results[key]
            data=item["windows"]
            stats=item["tables"]
            must(item["shape"]==[bands,h,w] and item["dtype"]==dtype and item["block"]==block
                 and item["codec"]==method and item["layout"]==layout and item["predictor"]==predictor
                 and item["size"]>0 and re.fullmatch("[0-9a-f]{64}",item["image"])
                 and all(item[k]==first[k] for k in ("size","image","first_block")),"Changed TIFF "+key)
            wanted=(data["expected"],stats["expected"])
            must(wanted==(first["windows"]["expected"],first["tables"]["expected"])
                 and (expected is None or expected[name]==wanted),"Changed reference for "+key)
            if name in rows:
                must(wanted==rows[name],"Reference differs by codec")
            rows[name]=wanted
            must(data["windows"]==len(windows) and data["samples"]==n and data["bands"]==selection
                 and stats["zones"]==len(list(codec.regions(w,h,block)))
                 and [x["threads"] for x in stats["trials"]]==THREADS,"Incomplete TIFF coverage")
            for part,truth in [(data,wanted[0])]+[(trial,wanted[1]) for trial in stats["trials"]]:
                must(bool(part["differences"])==(part["actual"]!=truth),"Inconsistent difference list")
            codes=item["first_block"]
            must((method=="DEFLATE" and codes is None) or
                 (method=="LZW" and len(codes["counts"])==4 and codes["counts"][0]>0
                  and min(codes["counts"])>=0 and codes["clears"]>=1 and codes["next_slot"]>=0),
                 "Invalid block inspection")
            yield dict(case=key,windows=len(windows),samples=n,rows=stats["zones"]*len(THREADS),
                       reader=data["reader"],window_differences=len(data["differences"]),
                       table_differences=sum(len(t["differences"]) for t in stats["trials"]),
                       all_widths=bool(codes and all(codes["counts"])),resets=bool(codes and codes["clears"]>1),
                       special=bool(codes and codes["next_slot"]))


def summarize(results,base,ref,expected=None):
    errors={k:v for k,v in results.items() if "error" in v}
    images=list(check_images(results,base,expected))
    keys=("windows","samples","rows","window_differences","table_differences","all_widths","resets","special")
    totals={k:sum(item[k] for item in images) for k in keys}
    totals.update(images=len(images),readers=dict(Counter(i["reader"] for i in images)))
    vector={}
    if "batch" not in errors:
        b=results["batch"]
        must(b["truth"]==codec.digest(ref) and b["geometry"]==base["batch"]["geometry"]
             and b["records"]==len(ref)==batch.COUNT and b["empty"]==sum(not row[1] for row in ref)
             and [t["threads"] for t in b["trials"]]==THREADS,"Changed mixed GeoPackage control")
        vector=dict(records=len(ref),empty=b["empty"],trials=len(THREADS),
                    invalid_rejections=sum(t["rejected"] in ("EngineError","ValueError") for t in b["trials"]),
                    ordered=sum(t["ordered"] for t in b["trials"]),
                    differences=sum(len(t["differences"]) for t in b["trials"]),
                    exact_digests=sum(t["digest"]==b["truth"] for t in b["trials"]))
    rank={}
    for kind in ("geometry","weights"):
        if kind in errors:
            continue
        r=results[kind]
        prefix="weighted_" if kind=="weights" else ""
        must(r["fields"]==[prefix+k for k in ranks.FIELDS] and r["inputs"]==base[kind]["inputs"]
             and set(r["records"])=={"tif-1","tif-4","skv-1","skv-4"},"Changed rank controls")
        reconstructed=ranks.summarize(kind,r["records"])
        must(reconstructed==r["failures"],"Wrong list of rank failures")
        rank[kind]=dict(plans=len(ranks.plans(kind)),rows=sum(map(len,r["records"].values())),
                        wrong_rows={k:len(v) for k,v in reconstructed.items()},
                        wrong_fields=sum(len(s["errors"]) for cases in reconstructed.values() for s in cases))
    return dict(exceptions=errors,codec=totals,images=images,vector=vector,rank=rank)


def analyze(folder=BASE,candidate=CANDIDATE,*,arrays=False):
    first,second=challenge.read(folder,candidate)
    base=first if candidate==CANDIDATE and folder==BASE else challenge.read(BASE,CANDIDATE)[0]
    ref=quarter_grid()
    expected=regenerate() if arrays else None
    return dict(candidate=candidate,changes=[k for k in first if first[k]!=second[k]],
                passes=[summarize(r,base,ref,expected) for r in (first,second)])


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--folder",type=Path,default=BASE)
    p.add_argument("--sha",default=CANDIDATE)
    p.add_argument("--arrays",action="store_true",help="Reconstruct all numerical references with NumPy")
    p.add_argument("--out",type=Path)
    args=p.parse_args()
    result=analyze(args.folder,args.sha,arrays=args.arrays)
    if args.out:
        with args.out.open("x") as stream:
            print(json.dumps(result,indent=2,sort_keys=True,allow_nan=False),file=stream)
    for entry in result["passes"]:
        print(json.dumps({k:v for k,v in entry.items() if k!="images"},sort_keys=True))
    print("Different repetitions",result["changes"])

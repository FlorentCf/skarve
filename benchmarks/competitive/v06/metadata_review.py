"""Recompute field identities, budget accounting and reverse-order reads from public data."""
import json
import struct

from contract import DIMS, TYPES, LAYOUT_KEYS, options, resolved
from gate_review import authenticate, cross, group
from evidence import must

TYPED = {**TYPES, "scaled":("int16",21)}
WIDTH = {"uint8":1,"int16":2,"float32":4,"float64":8}


def f64(v):
    return struct.pack(">d",v).hex() if v is not None else None


def reference(kind, index):
    dtype,n = TYPED[kind]
    scaled = kind=="scaled"
    nd = {"byte":0,"scaled":-9999,"noise":-65536}.get(kind)
    return dict(scalarType="byte" if kind=="byte" else dtype, nodataBits=f64(nd),
                scaleBits=f64((index+1)/8 if scaled else 1),offsetBits=f64(index-7.5 if scaled else 0),
                maskFlags=2 if nd is None else 8, originalBandIndex=index,
                description=f"field {index}" if scaled else "",unit=("m" if index%2 else "ft") if scaled else "")


def score():
    meta,raw=authenticate("next-metadata")
    tests=raw["results"]
    out=group()
    out.update(run=meta["run"],verified=0,legacy=0,bands=0,windows=0,scalars=0,limits=0,peaks={},
               by_kind={},controls={})
    must(set(tests)==set(TYPED),"Incomplete preservation panel")
    for kind,(dtype,n) in TYPED.items():
        spec=tests[kind]
        must("error" not in spec, "Missing input "+kind+" "+str(spec)[:220])
        h,w=(131,265) if kind=="scaled" else DIMS
        must(spec["shape"]==[n,h,w] and len(spec["raw"])==n,"Changed stack")
        rasterio=[reference(kind,i) for i in range(n)]
        must(spec["metadata"]==rasterio and len(spec["expected"])==2 and
             all(len(r)==5*n+1 for r in spec["expected"]),"Unexpected independent metadata "+kind)
        # metadata.build records missing Rasterio units as "". The raw reader
        # represents absent optional units as null on both TIFF and SKV. Require
        # that precise representation on both sides, including window descriptors.
        expected=[dict(b,unit=b["unit"] or None) for b in rasterio]
        chosen={**options(n),"uncompressed":{"codec":"none","predictor":"auto"},
                "override":{"codec":"none","predictor":"byte_delta_v1"},
                "legacy":{},"legacy_delta":{"predictor":"byte_delta_v1"}}
        must(spec["outputs"].keys()==chosen.keys(),"Incomplete selector roster")
        limit=spec["limit"]
        if limit["created"] or "error" not in limit["result"]:
            out["issues"][kind+"/output"]=limit
        else:
            out["limits"]+=1
        out["by_kind"][kind]=dict(bands=n, masks=expected[0]["maskFlags"], dtype=dtype, nodata=expected[0]["nodataBits"])
        for label,entry in {"source":{"answer":spec["source"]},**spec["outputs"]}.items():
            name=kind+"/"+label
            def check(ok,field,details):
                if not ok:
                    out["issues"][name+"/"+field]=details
            def peak(key,value):
                out["peaks"][key]=max(out["peaks"].get(key,0),value)
            data=entry["answer"]
            if data is None or "error" in data:
                out["issues"][name]=data or entry["receipt"]
                continue
            bands=data["metadata"]["bands"]
            check(bands==expected,"raw",next(([i,x,y] for i,(x,y) in enumerate(zip(bands,expected)) if x!=y),
                                           [len(bands),len(expected)]))
            check(data["metadata"]["sourceBandCount"]==n, "count", data["metadata"]["sourceBandCount"])
            if label!="source":
                old=label.startswith("legacy")
                out["legacy"]+=int(old)
                out["verified"]+=1
                opts=chosen[label]
                must(entry["options"]==opts,"Changed compilation settings")
                layout=resolved(dtype,opts,previous=old)
                receipt=entry["receipt"]
                # The RC receipt predates the two fields added at d4207ab. The
                # resolved header read by the new binary must still match in full.
                stamp=dict(layout,chunk_edge=None,band_group=None) if old else layout
                check(data["layout"]==layout and {k:receipt[k] for k in LAYOUT_KEYS}==stamp,
                      "selected",[data["layout"],receipt,layout])
                ceiling=layout["chunk_edge"]**2*WIDTH[dtype] if layout["predictor"]!="none" else 0
                scratch=data["peaks"].get("predictor_scratch_peak_bytes")
                check(scratch is not None and 0<=scratch<=ceiling,"read_scratch",[scratch,ceiling])
                if scratch is not None:
                    peak("read_predictor",scratch)
                summary=dict(predictor=layout["predictor"],read_scratch=scratch,bound=ceiling)
                if not old:
                    peak("write_predictor",receipt["predictor_scratch_peak_bytes"])
                    peak("write_memory_bound",receipt["working_bound_bytes"])
                    peak("scratch_file",receipt["peak_scratch_file_bytes"])
                    check(receipt["sample_bytes"]==h*w*n*WIDTH[dtype] and receipt["mask_bytes"]==h*w*n
                          and receipt["bands"]==n and receipt["byte_length"]==data["bytes"],"bytes",receipt)
                    check(0<=receipt["predictor_scratch_peak_bytes"]<=ceiling and
                          0<receipt["working_bound_bytes"]<=opts.get("working_bytes",64<<20),"write_scratch",receipt)
                    summary.update(write_scratch=receipt["predictor_scratch_peak_bytes"],
                                   memory=receipt["working_bound_bytes"],budget=opts.get("working_bytes",64<<20))
                out["controls"][name]=summary
            for key,err in (("output","ValueError"),("work","EngineError")):
                value=data[key]
                check(value.get("error")==err and "budget" in value.get("reason","").lower(),key,value)
                out["limits"]+=int("error" in value)
            cross(out,name+"/results",data["queries"],spec["expected"])
            reads=data["reads"]
            if not isinstance(reads,list):
                out["issues"][name+"/reads"]=reads
                continue
            seen=0
            must(len(reads)==(n+2)//3,"Missing windows")
            for part in reads:
                out["windows"]+=1
                cost=part["reserved"]
                check(cost["working"]==cost["output"]+cost["reader"]+cost["control"]<=128<<20
                      and 0<cost["output"]<=64<<20 and part["groups"]>=1,"read_bound",cost)
                peak("window",cost["working"])
                for b in part["bands"]:
                    want=n-1-seen
                    check(b["sourceBand"]==want and b["metadata"]==expected[want],
                          "id-"+str(want),[b["sourceBand"],b["metadata"]])
                    check(spec["raw"][seen]=={k:b[k] for k in ("samples","mask")},"samples",want)
                    seen+=1
            must(seen==n,"Incomplete typed window order")
            out["bands"]+=seen
            out["scalars"]+=seen*h*w
    return out


if __name__=="__main__":
    print(json.dumps(score(),indent=2,sort_keys=True,allow_nan=False))

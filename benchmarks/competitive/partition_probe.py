"""Untimed checks of the documented single-raster partial-result merge."""
from __future__ import annotations

from fractions import Fraction as F
import hashlib
from itertools import accumulate, permutations, product
import json
import os
from pathlib import Path
import sys
import tempfile
import traceback

from agreement import ROOT
from evidence import must
from reproduce import check_revision
from run import sha


SIDE=512
MID=SIDE//2
LEVELS=(1,9,500,8192)  # SW, SE, NE, NW
PERCENT=(10,25,50,75,90)
SIZES=((2,5),(67,149),(225,215))
SHAPES=("rectangle","tenths","diamond","short","tall")
FORMATS=("strips","tiles","skv64","skv256")
CUTS=(MID,MID+1)
ORDERS=list(permutations(range(4)))
METRICS=["sum","count","median","quantiles","categories","majority"]
Q=[q/100 for q in PERCENT]
REPEATS=2


def digest(obj):
    raw=json.dumps(obj,sort_keys=True,separators=(",",":"),allow_nan=False)
    return hashlib.sha256(raw.encode()).hexdigest()


def cases():
    for (w,h),shape in product(SIZES,SHAPES):
        yield f"{shape}_{w}_{h}",(shape,w,h)


def fixture(spec):
    """Use rectangles or four right triangles, exactly representable even in world coordinates."""
    shape,w,h=spec
    must(shape in SHAPES and (w,h) in SIZES,"Unregistered size or shape")
    if shape in ("rectangle","tenths"):
        left=F(w,4 if shape=="tenths" else 1)
        ring=[(-left,-h),(w,-h),(w,h),(-left,h)]
        mass=[left*h,F(w*h),F(w*h),left*h]
    else:
        above=h+{"short":F(-1,4096),"tall":F(1,4096),"diamond":0}[shape]
        ring=[(-w,0),(0,-h),(w,0),(0,above)]
        mass=[F(w,2)*leg for leg in (h,h,above,above)]
    vertices=[[x+MID,y+MID] for x,y in ring]
    must(all(0<v<SIDE and v==float(v) for xy in vertices for v in xy),"Unrepresentable polygon")
    xy=[[float(x),float(y)] for x,y in vertices]
    return dict(type="Polygon",coordinates=[xy+xy[:1]]),mass


def truth(spec):
    _,mass=fixture(spec)
    total=sum(mass)
    ranks=[next(v for v,c in zip(LEVELS,accumulate(mass),strict=True) if c*100>=q*total)
           for q in PERCENT]
    return dict(masses=[float(v) for v in mass],count=float(total),
                sum=float(sum(v*m for v,m in zip(LEVELS,mass,strict=True))),
                majority=LEVELS[mass.index(max(mass))],median=ranks[2],ranks=ranks)


def windows(cut):
    # Raster rows start at the top. Window order NW, NE, SW, SE.
    intervals=((0,cut),(cut,SIDE-cut))
    return [[x,y,width,height] for (y,height),(x,width) in product(intervals,repeat=2)]


def plan():
    return dict(cases={k:dict(zone=fixture(spec)[0],truth=truth(spec)) for k,spec in cases()},
                windows=[windows(c) for c in CUTS],orders=[list(x) for x in ORDERS],
                metrics=METRICS,values=list(LEVELS),probabilities=Q,formats=list(FORMATS),repeats=REPEATS)


def failure(exc):
    frames=[[Path(t.filename).name,t.lineno] for t in traceback.extract_tb(exc.__traceback__)
            if Path(t.filename).parent==ROOT]
    return dict(error=type(exc).__name__,frames=frames)


def rasters(root,engine):
    import numpy as np
    import rasterio
    tiles=root/"tiles.tif"
    files={}
    inputs={}
    a,b,c,d=LEVELS
    values=np.repeat(np.repeat(np.array([[d,c],[a,b]],dtype="int16"),MID,axis=0),MID,axis=1)
    transform=rasterio.transform.from_origin(0,SIDE,1,1)
    for name in FORMATS[:2]:
        path=root/(name+".tif")
        options=dict(blockysize=128)
        if name=="tiles":
            options.update(tiled=True,blockxsize=128)
        with rasterio.open(path,"w",driver="GTiff",width=SIDE,height=SIDE,count=1,dtype="int16",
                           transform=transform,crs="EPSG:3857",compress="lzw",predictor=2,**options) as dst:
            dst.write(values,1)
        with rasterio.open(path) as src:
            block=(128,128 if name=="tiles" else SIDE)
            must(src.block_shapes==[block] and src.compression.value=="LZW" and src.transform==transform
                 and src.crs.to_epsg()==3857 and src.nodata is None and np.array_equal(src.read(1),values),
                 "Wrong raster or block layout")
        files[name]=path
        inputs[name]=dict(sha256=sha(path),block=list(block))
    for edge in (64,256):
        name=f"skv{edge}"
        path=root/(name+".skv")
        try:
            with engine.infuse(tiles) as src:
                src.compile(str(path),chunk_edge=edge,summaries=True,predictor="none",
                            codec="deflate",compression_level=3,payload_layout="band")
            engine.verify_skv(str(path))
            files[name]=path
            inputs[name]=dict(sha256=sha(path),edge=edge)
        except Exception as exc:
            inputs[name]=failure(exc)
    return files,inputs


def measure(engine,src,poly,answers):
    def record(fn):
        try:
            result=fn()
            bands=result["bands"]
            must(len(bands)==1,"Unexpected number of bands")
            response={"band":bands[0]}
            if "complete" in result:
                response["complete"]=result["complete"]
            key=digest(response)
            answers[key]=response
            return dict(answer=key)
        except Exception as exc:
            return failure(exc)

    opts=dict(metrics=METRICS,quantiles=Q,category_values=list(LEVELS))
    outcome=dict(whole=record(lambda:src.carve(poly,**opts)),
                 ranks=record(lambda:src.carve(poly,metrics=["median","quantiles"],quantiles=Q)),
                 splits=[])
    for cut in CUTS:
        parts=[]
        split={"cut":cut,"parts":[]}
        outcome["splits"].append(split)
        for window in windows(cut):
            try:
                part=src.carve_partial(poly,shard_window=window,**opts)
                parts.append(part)
                split["parts"].append("ok")
            except Exception as exc:
                split["parts"].append(failure(exc))
        if len(parts)!=4:
            continue
        def combine(indices):
            return record(lambda:engine.merge_partials([parts[i] for i in indices]))
        split["ordered"]=[combine(order) for order in ORDERS]
        split["omitted"]=combine((0,1,2))
        split["duplicate"]=combine((0,1,2,3,3))
    return outcome


def collect(work):
    library=work/"engine/target/release/libraster_engine.so"
    sys.path.insert(0,str(work/"engine/bindings/python"))
    os.environ.update(SKARVE_LIBRARY=str(library),RASTER_ENGINE_LIB=str(library),
                      SKARVE_THREADS="1",RAYON_NUM_THREADS="1")
    ids=sorted(os.sched_getaffinity(0))
    candidate=check_revision((work/"engine.sha").read_text().strip())
    os.sched_setaffinity(0,ids[:1])
    try:
        import skarve
        output=dict(candidate=candidate,library=sha(library),cpu=ids[0],driver=sha(Path(__file__)),
                    plan=plan(),answers={},passes=[])
        with tempfile.TemporaryDirectory() as tmp,skarve.Skarve() as engine:
            files,output["inputs"]=rasters(Path(tmp),engine)
            for i in range(REPEATS):
                batch={}
                output["passes"].append(batch)
                for name in FORMATS:
                    if name not in files:
                        batch[name]=dict(error="Unavailable")
                        continue
                    try:
                        with engine.infuse(files[name]) as src:
                            batch[name]={k:measure(engine,src,fixture(spec)[0],output["answers"])
                                         for k,spec in cases()}
                    except Exception as exc:
                        batch[name]=failure(exc)
                    print("Partial results",i+1,name,flush=True)
        return output
    finally:
        os.sched_setaffinity(0,ids)


if __name__=="__main__":
    with Path(sys.argv[2]).open("x") as stream:
        print(json.dumps(collect(Path(sys.argv[1])),allow_nan=False,separators=(",",":")),file=stream)

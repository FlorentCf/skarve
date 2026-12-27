"""Untimed, valid TIFFs. Vary how much of a block a native call can need."""
from __future__ import annotations

import argparse
from hashlib import sha256
import json
import math
import os
from pathlib import Path
import sys
import tempfile
import traceback
from typing import NamedTuple

from agreement import ROOT
from codec_cases import code_widths
from evidence import must
from run import sha


class Spec(NamedTuple):
    name: str
    dtype: str
    bits: int
    bands: int
    width: int
    predictor: int = 1
    big: bool = False
    pixel: bool = False
    large: bool = True
    mask: bool = False
    tile: int = 0

    @property
    def rows(self):
        return self.tile or 512

    @property
    def height(self):
        return self.rows+17


IMAGES=(
    Spec("binary","uint8",1,1,8195,large=False),
    Spec("seven","uint8",7,3,2051,pixel=True,big=True),
    Spec("twelve","uint16",12,3,1367,pixel=True),
    Spec("fifteen","uint16",15,1,4099,big=True,mask=True),
    Spec("run","uint32",32,1,2048,2,large=False),
    Spec("population","float32",32,1,2048,3,large=False),
    Spec("bands","int16",16,3,1367,2,big=True,pixel=True,mask=True),
    Spec("double","float64",64,1,1025,3,big=True),
    Spec("tiled","float32",32,1,1073,3,mask=True,tile=1024),
)
ATTEMPTS=2
CASES=("shallow","mixed")
ORDERS=((1,"forward"),(4,"forward"),(4,"reverse"),(4,"interleaved"))
FIELDS=("sum","count","min","max")
N=129


def plan():
    return dict(images=[s._asdict() for s in IMAGES],attempts=ATTEMPTS,
                cases=list(CASES),orders=[list(x) for x in ORDERS],zones=N,fields=list(FIELDS))


def signature(v):
    encoded=json.dumps(v,allow_nan=False,sort_keys=True,separators=(",",":")).encode()
    return sha256(encoded).hexdigest()


def programs():
    return {f:sha(ROOT/f) for f in ("strip_windows.py","codec_cases.py")}


def windows(s):
    # Raw buffers take zero-based bands. The table separately takes one-based bands.
    w,b,h=s.width,s.rows,s.height
    orders=[list(range(s.bands-1,-1,-1)),[0],[s.bands-1]]
    for i,y in enumerate((0,1,2,7,8,15,16,31,32,63,64,127,128,255,256,b-2,b-1)):
        width=(1,3,13,39)[i%4]
        yield (0 if i%2 else w-width,y,width,1),orders[i%3]
    for i,box in enumerate(((w-1,0,1,1),(0,b-1,w,2),(0,h-1,w,1),(0,b,17,17),
                            (min(w,b)-3,b-3,6,6),(0,0,w,1),(w-1,0,1,1))):
        yield box,orders[i%3]


def regions(s,case):
    """No zone spans the entire block. Together the deep zones require the last row."""
    must(case in CASES,"Unknown row pattern")
    w,b=s.width,s.rows
    heads=(0,1,3,31,32,61)
    tails=(b-1,b-2,b,b+1,b+16,b//4,b//2,b-33,b-17)
    for i in range(N):
        dx,dy=1+(i*13)%31,1+(i*11)%4
        if case=="shallow" or i%2==0:
            y=heads[(i//2 if case=="mixed" else i)%len(heads)]
            dy=min(dy,64-y)
        else:
            y=tails[(i//2)%len(tails)]
            dy=min(dy,s.height-y)
        x=(0,w-dx,(i*151)%(w-dx+1),min(w-dx,b-1))[i%4]
        yield x,y,dx,dy


def order(tag):
    if tag=="forward":
        return list(range(N))
    if tag=="reverse":
        return list(reversed(range(N)))
    must(tag=="interleaved","Unexpected zone order")
    return [*range(0,N,2),*range(1,N,2)]


def arrays(s):
    """Build the raster with NumPy. The independent replay uses scalar expressions."""
    import numpy as np
    y,x=np.ogrid[:s.height,:s.width]
    output=[]
    for band in range(s.bands):
        t=(x*181 + y*373 + (x*y*17)%65521 + 173*band + ((x+1)*(y+1))%1177)
        if s.name=="run":
            # Long runs with small and large jumps in the row differences.
            pixels=(x//389+1)*32771 + (y//13)*8191
        elif s.dtype.startswith("float"):
            pixels=(t%2097151 - 1048575)/128
        elif s.dtype=="int16":
            pixels=t%65536-32768
        else:
            pixels=t%(2**s.bits)
        if not s.mask:
            pixels[(x+7*y+band)%61==0]=0
        output.append(pixels)
    a=np.stack(output).astype(s.dtype)
    mask=np.broadcast_to((x+3*y)%7!=0,a.shape) if s.mask else a!=0
    return a,mask.astype("uint8")*255


def encode(s,path):
    import numpy as np
    import rasterio
    values,mask=arrays(s)
    options=dict(driver="GTiff",width=s.width,height=s.height,count=s.bands,dtype=s.dtype,
                 crs="EPSG:3857",transform=rasterio.transform.from_origin(0,s.height,1,1),
                 tiled=bool(s.tile),blockysize=s.rows,interleave="pixel" if s.pixel else "band",
                 endianness="BIG" if s.big else "LITTLE",bigtiff="YES" if s.large else "NO",
                 compress="LZW",predictor=s.predictor,alpha="NO")
    if s.bits%8:
        options["nbits"]=s.bits
    if not s.mask:
        options["nodata"]=0
    if s.tile:
        options["blockxsize"]=s.tile
    with rasterio.Env(GDAL_TIFF_INTERNAL_MASK=True),rasterio.open(path,"w",**options) as dst:
        dst.write(values)
        if s.mask:
            dst.write_mask(mask[0])
    with rasterio.open(path) as src:
        must(src.compression.value.upper()=="LZW" and
             all(b==(s.rows,s.tile or s.width) for b in src.block_shapes) and
             all(t==s.dtype for t in src.dtypes),"Different TIFF encoding")
        tags=src.tags(ns="IMAGE_STRUCTURE")
        must(int(tags.get("PREDICTOR","1"))==s.predictor and
             (s.bands==1 or tags["INTERLEAVE"]==("PIXEL" if s.pixel else "BAND")),"Different layout")
        for i in range(1,s.bands+1):
            bits=src.tags(i,ns="IMAGE_STRUCTURE").get("NBITS")
            must(int(bits or 8*values.dtype.itemsize)==s.bits,"Different sample size")
        must(np.array_equal(values,src.read()) and np.array_equal(mask,src.read_masks()) and
             len(src.files)==1,"Input changed during independent TIFF round trip")
        offset,size=(int(src.get_tag_item("BLOCK_"+k+"_0_0","TIFF",bidx=1)) for k in ("OFFSET","SIZE"))
    with path.open("rb") as stream:
        magic=stream.read(4)
        must(magic[:2]==(b"MM" if s.big else b"II") and
             int.from_bytes(magic[2:],"big" if s.big else "little")==(43 if s.large else 42),
             "Different TIFF header")
        stream.seek(offset)
        stats=code_widths(stream.read(size))
    return dict(sha256=sha(path),bytes=path.stat().st_size,header=magic.hex(),first_block=stats)

def raw(s,source):
    out=[]
    for box,bands in windows(s):
        try:
            got=source.read_window(list(box),bands)
            parts=[]
            for item in got["bands"]:
                values,mask=bytes(item["values"]),bytes(item["mask"])
                parts.append(dict(samples=sha256(values).hexdigest(),mask=sha256(mask).hexdigest(),
                                  size=len(values),count=len(mask)))
            out.append(dict(parts=parts))
        except Exception as exc:
            out.append(problem(exc))
    return out


def number(v):
    if v is None:
        return None
    n=float(v)
    return n if math.isfinite(n) else str(n)


def table(s,source,case,threads,mode):
    import shapely
    import skarve
    regions_in_file=list(regions(s,case))
    ids=order(mode)
    boxes=[]
    for i in ids:
        x,y,w,h=regions_in_file[i]
        boxes.append(shapely.box(x,s.height-y-h,x+w,s.height-y))
    bands=list(range(s.bands,0,-1))
    records=skarve.zonal_stats(boxes,source,list(FIELDS),bands=bands,threads=threads,output="records")
    ordered=[None]*N
    for i,r in zip(ids,records,strict=True):
        ordered[i]=[[number(r[key if s.bands==1 and key in r else f"band_{b}_{key}"])
                     for key in FIELDS] for b in bands]
    return ordered


def problem(exc):
    frames=[(Path(t.filename).name,t.lineno) for t in traceback.extract_tb(exc.__traceback__)
            if Path(t.filename).parent==ROOT]
    return dict(error=type(exc).__name__,frames=frames)


def call(path,func,*params):
    import skarve
    try:
        # A fresh native session for each table. No earlier whole-image query.
        with skarve.Skarve() as engine, engine.infuse(path) as src:
            reader=src.inspect()["diagnostics"].get("reader")
            values=func(params[0],src,*params[1:])
            return dict(reader=reader,values=values)
    except Exception as exc:
        return problem(exc)


def repeat(path,s,answers):
    raw_result=call(path,raw,s)
    tables=[]
    for case in CASES:
        for threads,mode in ORDERS:
            item=call(path,table,s,case,threads,mode)
            if "values" in item:
                v=item.pop("values")
                item["answer"]=signature(v)
                answers[item["answer"]]=v
            tables.append(dict(case=case,threads=threads,order=mode,**item))
    return dict(raw=raw_result,tables=tables)


def collect(work):
    lib=work/"engine/target/release/libraster_engine.so"
    sys.path.insert(0,str(work/"engine/bindings/python"))
    os.environ.update(SKARVE_LIBRARY=str(lib),RASTER_ENGINE_LIB=str(lib),
                      SKARVE_THREADS="4",RAYON_NUM_THREADS="4")
    cpus=sorted(os.sched_getaffinity(0))[:4]
    must(len(cpus)==4,"Expected four cores")
    os.sched_setaffinity(0,cpus)
    inputs={}
    answers={}
    images={}
    with tempfile.TemporaryDirectory() as d:
        for s in IMAGES:
            path=Path(d)/(s.name+".tif")
            inputs[s.name]=encode(s,path)
            images[s.name]=[repeat(path,s,answers) for _ in range(ATTEMPTS)]
            must(sha(path)==inputs[s.name]["sha256"],"Changed TIFF")
            print("Recorded",s.name,flush=True)
    return dict(plan=plan(),cpu_ids=cpus,inputs=inputs,library=sha(lib),
                programs=programs(),results=images,answers=answers)


if __name__=="__main__":
    cmd=argparse.ArgumentParser(description=__doc__)
    cmd.add_argument("work",type=Path)
    cmd.add_argument("out",type=Path)
    args=cmd.parse_args()
    with args.out.open("x") as stream:
        print(json.dumps(collect(args.work),allow_nan=False,separators=(",",":")),file=stream)

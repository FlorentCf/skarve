"""Exercise native TIFF reads with valid, independently encoded LZW files."""
from __future__ import annotations

from hashlib import sha256
import json

from evidence import must
from run import sha

# name / type / predictor / bands / width / height / rows per strip or tile / mode
# Opposite byte orders, incomplete last tiles, band order and an internal mask.
FILES=[
    ("run","uint8",1,1,3079,307,103,"band"),
    ("noise","uint8",1,1,8191,133,67,"band"),
    ("delta","uint16",2,3,601,259,59,"pixel"),
    ("signed","int16",2,3,601,259,59,"band"),
    ("msb","uint16",2,1,257,513,128,"tile-big"),
    ("float","float32",3,1,4099,269,256,"band"),
    ("ocean","float32",3,1,4096,513,256,"band"),
    ("height","float32",2,1,2049,265,231,"band"),
    ("age","float32",3,20,263,259,128,"tile"),
    ("pixel","float32",3,5,129,195,64,"tile-pixel"),
    ("big","float32",3,1,259,139,17,"big"),
    ("double","float64",3,2,257,135,31,"band"),
    ("mask","uint16",2,1,525,391,128,"tile-mask"),
    ("city","uint32",2,1,1024,1027,1024,"band"),
    ("byte","uint8",2,3,327,269,64,"tile-pixel"),
    ("narrow","uint8",1,1,19,17,1,"band"),
]


def code(name):
    return next(s for s in FILES if s[0]==name)


def windows(w,h,block):
    """Short prefixes, strip tails and full reads, followed by another short read."""
    must(block<=h and w>16,"Invalid fixture dimensions")
    yield 0,0,1,1
    yield w-1,0,1,1
    yield w-7,0,7,min(h,3)
    yield 0,min(h-1,block-1),min(w,13),min(2,h-block+1)
    yield max(0,min(w-2,block-1)),min(h-2,block-1),2,2
    yield w-1,h-1,1,1
    yield 0,h-2,w,2
    yield 1,1,w-2,h-2
    yield 0,0,w,h
    yield 0,0,1,1


def generate(spec):
    import numpy as np
    name,dtype,_,count,w,h,_,_=spec
    rng=np.random.default_rng(108292+FILES.index(spec))
    hi={"uint8":256,"uint16":65536,"int16":2**15,"uint32":2**32,"float32":2**20,"float64":2**24}
    arr=rng.integers(1,hi[dtype],size=(count,h,w),dtype="uint32").astype(dtype)
    if dtype.startswith("float"):
        arr=(arr-hi[dtype]//2)/128
    if name=="signed":
        arr[:,::3,:]*=-1
    if name=="run":
        arr[:]=np.arange(w,dtype="uint32")//1009+1
    if name=="ocean":
        arr[:,:,:w-27]=0
    if name!="mask":
        arr[:,0,0]=0
        arr[:,::27,::9]=0
        arr[:,-1,-1]=2
        validity=np.where(arr,255,0).astype("uint8")
    else:
        validity=np.full(arr.shape,255,dtype="uint8")
        validity[:,::3,::2]=0
    must(arr.dtype.name==dtype,"Wrong source type")
    return arr,validity


def code_widths(payload,limit=16384):
    """Audit the first TIFF code widths with no dictionary expansion or sample decoding."""
    cursor=0
    width=9
    slot=258
    started=False
    clears=0
    special=0
    counts=[0]*4
    for i in range(limit):
        byte,bit=divmod(cursor,8)
        buf=payload[byte:byte+3]
        shift=len(buf)*8-bit-width
        must(shift>=0,"Missing TIFF code")
        code=(int.from_bytes(buf,"big")>>shift)&((1<<width)-1)
        counts[width-9]+=1
        cursor+=width
        if code==256:
            clears+=1
            width,slot,started=9,258,False
        elif code==257:
            break
        elif not started:
            must(code<256 and clears,"Expected a literal after TIFF clear")
            started=True
        else:
            must(code<=slot,"Unexpected code in reference TIFF")
            special+=code==slot
            slot+=1
            if width<12 and slot==(1<<width)-1:
                width+=1
    return dict(counts=counts,clears=clears,next_slot=special)


def encode(spec,values,mask,path,codec):
    import numpy as np
    import rasterio
    name,dtype,predictor,count,w,h,block,mode=spec
    options=dict(driver="GTiff",width=w,height=h,count=count,dtype=dtype,
                 crs="EPSG:3857",transform=rasterio.transform.from_origin(0,h,1,1),
                 tiled="tile" in mode,blockysize=block,interleave="pixel" if "pixel" in mode else "band",
                 endianness="BIG" if "big" in mode else "LITTLE",compress=codec,predictor=predictor)
    if options["tiled"]:
        options["blockxsize"]=block
    if name!="mask":
        options["nodata"]=0
    with rasterio.Env(GDAL_TIFF_INTERNAL_MASK=True),rasterio.open(path,"w",**options) as output:
        output.write(values)
        if name=="mask":
            output.write_mask(mask[0])
    with path.open("rb") as source:
        must(source.read(2)==(b"MM" if "big" in mode else b"II"),"Byte order changed")
    with rasterio.open(path) as source:
        must(source.compression.value.upper()==codec and
             all(b==(block,block if options["tiled"] else w) for b in source.block_shapes),
             "Different compression or blocks")
        must(np.array_equal(source.read(),values) and np.array_equal(source.read_masks(),mask),
             "Reference did not round-trip")
        info=source.tags(ns="IMAGE_STRUCTURE")
        must(int(info.get("PREDICTOR","1"))==predictor,"Requested predictor not encoded")
        audit=None
        if codec=="LZW":
            offset,size=(int(source.get_tag_item("BLOCK_"+k+"_0_0","TIFF",bidx=1)) for k in ("OFFSET","SIZE"))
            with path.open("rb") as stream:
                stream.seek(offset)
                audit=code_widths(stream.read(size))
    return dict(image=sha(path),size=path.stat().st_size,shape=list(values.shape),codec=codec,
                predictor=predictor,block=block,layout=mode,dtype=dtype,first_block=audit)


def check_windows(path,spec,values,mask):
    import skarve
    _,_,_,count,w,h,block,_=spec
    order=list(dict.fromkeys([count-1,0,count//2]))
    expected,actual=sha256(),sha256()
    errors=[]
    samples=0
    with skarve.Skarve() as engine, engine.infuse(path) as src:
        reader=src.inspect()["diagnostics"].get("reader")
        for i,window in enumerate(windows(w,h,block)):
            x,y,width,height=window
            output=src.read_window(list(window),order)
            for index,band in zip(order,output["bands"],strict=True):
                for key,matrix in (("values",values),("mask",mask)):
                    wanted=matrix[index,y:y+height,x:x+width].tobytes()
                    got=bytes(band[key])
                    expected.update(wanted)
                    actual.update(got)
                    if wanted!=got:
                        errors.append([i,index,key,sha256(wanted).hexdigest(),sha256(got).hexdigest()])
                samples+=width*height
    return dict(expected=expected.hexdigest(),actual=actual.hexdigest(),reader=reader,
                bands=order,windows=i+1,samples=samples,differences=errors)


def regions(w,h,block):
    """Many small queries in shared strips, with cross-block and end-of-image controls."""
    yield (0,0,w,h)
    yield (w-1,h-1,1,1)
    for i in range(64):
        x=(i*79+2)%(w-7)
        y=((i*3)%min(block,17)) if i<32 else (i*37)%(h-2)
        yield x,y,min(w-x,7+(i*11)%97),min(h-y,2+i%19)


def answer(zones,valid,values):
    import numpy as np
    for x,y,w,h in zones:
        mask=valid[0,y:y+h,x:x+w]!=0
        active=values[0,y:y+h,x:x+w][mask]
        yield [float(np.sum(active,dtype="float64")),int(mask.sum()),
               float(active.min()) if active.size else None,float(active.max()) if active.size else None]


def digest(table):
    return sha256(json.dumps(table,separators=(",",":"),allow_nan=False).encode()).hexdigest()


def check_tables(path,spec,values,mask):
    import shapely
    import skarve
    name,_,_,_,w,h,block,_=spec
    boxes=list(regions(w,h,block))
    geoms=[shapely.box(x,h-y-height,x+width,h-y) for x,y,width,height in boxes]
    truth=list(answer(boxes,mask,values))
    keys=["sum","count","min","max"]
    rows=[]
    for threads in (1,4,4):
        # A fresh file handle for each roster. The two 4-thread runs check stability.
        results=skarve.zonal_stats(geoms,str(path),keys,bands=[1],threads=threads,output="records")
        observed=[]
        errors=[]
        for i,(r,ref) in enumerate(zip(results,truth,strict=True)):
            fields=[r[key if key in r else "band_1_"+key] for key in keys]
            if not ref[1] and fields[0] is None:
                fields[0]=0.
            fields=[float(fields[0]),int(fields[1]) if fields[1]==ref[1] else fields[1],*fields[2:]]
            observed.append(fields)
            if fields!=ref:
                errors.append([i,ref,fields])
        rows.append(dict(threads=threads,actual=digest(observed),differences=errors))
    return dict(zones=len(truth),expected=digest(truth),trials=rows)


def exercise(root,name,codec):
    spec=code(name)
    values,mask=generate(spec)
    path=root/(name+".tif")
    meta=encode(spec,values,mask,path,codec)
    return dict(**meta,windows=check_windows(path,spec,values,mask),
                tables=check_tables(path,spec,values,mask))

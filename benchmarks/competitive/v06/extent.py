"""Isolate the opposite endpoint from the grid origin, then exercise remaining scalar widths."""
import math
from pathlib import Path
import sys
import numpy as np
import shapely

import gate as g
import metadata as md
from contract import CRS, digest, encode, stamps, options
from fixtures import collection, coverage, image, truth

FILES=("extent.py","contract.py","fixtures.py","gate.py","metadata.py","../contact_probe.py")
TYPES={"int8":-128, "uint16":65535, "int32":-2147483648, "uint32":4294967295}


def length(folder,axis):
    edge=2**22-6.
    step=math.ulp(edge)
    shapes={}
    values=g.contact_probe.VALUES
    grid=np.full((16,16),-9999,dtype="int16")
    # The origin never crosses 2**22. Only extend the opposite side into invalid cells.
    x=axis=="east"
    tr=(edge-4,1.,0.,4e6+16,0.,-1.) if x else (4e6,1.,0.,-edge+4,0.,-1.)
    for j,(role,samples) in enumerate(values.items()):
        offset=4e6+4+j
        if x:
            grid[11-j,3:6]=samples[::-1]
        else:
            grid[3:6,4+j]=samples[::-1]
        for extent in (2,10):
            for k in range(25):
                lo=edge-k*step
                assert edge-lo==k*step
                shape=(shapely.box(lo,offset,edge+extent,offset+.5) if x else
                       shapely.box(offset,-edge-extent,offset+.5,-lo))
                shapes[f"{role}_{extent}_{k}"]=shape
    src=image(folder/"opposite.tif",grid,tr,nodata=-9999)
    skv=src.with_suffix(".skv")
    g.compile_tif(src,skv,predictor="auto")
    return dict(tr=tr,edge=edge,step=step,ids=list(shapes),raw=digest(grid.tobytes()),
                trials=g.matrix(folder,src,skv,collection(shapes),list(g.contact_probe.FIELDS),crs=CRS))


def widths(folder,kind):
    n,h,w=5,73,137
    b,y,x=np.ogrid[:n,:h,:w]
    info=np.iinfo(kind)
    span=info.max-info.min-1
    a=(info.min+1+(x*1187+y*10007+b*83)%span).astype(kind)
    a[:,0,0]=info.min
    a[:,0,1]=info.max
    a[(x+7*y+11*b)%31==0]=TYPES[kind]
    valid=a!=TYPES[kind]
    src=image(folder/"values.tif",a,(0.,1.,0.,float(h),0.,-1.),nodata=TYPES[kind],tiled=True)
    shapes={"frame":shapely.box(0,0,w,h),"edge":shapely.box(0,h-2.25,2.5,h)}
    zones=collection(shapes)
    cells=coverage(shapes,w,h,0,h)
    expected=[dict(zone_id=k) for k in shapes]
    for j in reversed(range(n)):
        answer=truth(cells,a[j],valid[j])
        for row,v in zip(expected,answer,strict=True):
            row.update({f"band_{j+1}_{k}":v[k] for k in ("count","sum","mean","max","min")})
    data=dict(shape=a.shape, raw=g.sample_proof(a[::-1],valid[::-1]),expected=expected,
              source=g.observe(md.check,src,a.shape,zones),outputs={})
    for key,opts in options(n).items():
        target=folder/(key+".skv")
        receipt=g.observe(md.convert,src,target,opts)
        data["outputs"][key]=dict(receipt=receipt,options=opts,
                                  answer=g.observe(md.check,target,a.shape,zones) if target.exists() else None)
    return data


if __name__=="__main__":
    g.WORK,dest=map(Path,sys.argv[1:])
    g.TABLES={}
    out={}
    for key in ("east","south",*TYPES):
        folder=g.WORK/"extent"/key
        folder.mkdir(parents=True)
        out[key]=g.observe(widths if key in TYPES else length,folder,key)
    dest.write_text(encode(g.sanitize(dict(**stamps(g.WORK,FILES),tables=g.TABLES,results=out)))+"\n")

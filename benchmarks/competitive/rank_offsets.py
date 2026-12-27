"""Strictly different masses around exact cutoffs. No timing and no tolerance on labels."""
from __future__ import annotations

from fractions import Fraction
import math

from evidence import must
from run import sha

STEPS=(0,-1,1,-2,2,-4,4,-16,16,-256,256,-65536,65536,-2**21,2**21,-2**30,2**30)
CUTS=(25,50,75)
FIELDS=("p25","p50","p75","median","majority","minority")
VALUES=(1,8192)


def scenario(kind,reverse,p,n):
    """Two side-by-side unit cells, split at x=3. All inputs are exactly representable."""
    a,b=p/100,1-p/100
    if reverse:
        a,b=b,a
    if kind=="geometry":
        x=3+b+n*math.ulp(3+b)
        edges=(3-a,x)
        weights=(1.,1.)
    else:
        must(kind=="weights","Unknown perturbation")
        edges=(2.,4.)
        weights=(a,b+n*math.ulp(b))
    left=(3-Fraction(edges[0]))*Fraction(weights[0])
    right=(Fraction(edges[1])-3)*Fraction(weights[1])
    small,large=(right,left) if reverse else (left,right)
    def rank(q):
        return VALUES[0] if 100*small>=q*(small+large) else VALUES[1]
    truth=[rank(q) for q in (*CUTS,50)]+[VALUES[small<large],VALUES[small>large]]
    return dict(case=f"{kind}-{int(reverse)}-{p}-{n}",cut=p,steps=n,reverse=reverse,
                interval=list(edges),weights=list(weights),truth=truth)


def plans(kind):
    return [scenario(kind,r,p,n) for r in (False,True) for p in CUTS for n in STEPS]


def summarize(kind,records):
    """Reconstruct geometry and weights from the submitted binary64 values."""
    tests=plans(kind)
    scores={}
    for name,rows in records.items():
        bad=[]
        for i,(row,test) in enumerate(zip(rows,tests,strict=True)):
            must(len(row)==len(FIELDS),"Missing rank or class")
            if test["truth"]!=row:
                bad.append(dict(index=i,case=test["case"],
                                errors=[f for f,x,y in zip(FIELDS,test["truth"],row,strict=True) if x!=y]))
        scores[name]=bad
    return scores


def exercise(root,kind):
    import numpy as np
    import pyogrio
    import rasterio
    import shapely
    import skarve
    tests=plans(kind)
    h,w=len(tests),16
    values=np.full((h,w),-9999,dtype="int16")
    weights=np.ones((h,w),dtype="float64")
    keys,polygons=[],[]
    for i,test in enumerate(tests):
        values[i,2:4]=VALUES[::-1] if test["reverse"] else VALUES
        weights[i,2:4]=test["weights"]
        left,right=test["interval"]
        keys.append(test["case"])
        polygons.append(shapely.box(left,h-i-1,right,h-i))
    profile=dict(driver="GTiff",width=w,height=h,count=1,crs="EPSG:3857",
                 transform=rasterio.transform.from_origin(0,h,1,1))
    tif,weight,skv,source=[root/name for name in ("values.tif","weights.tif","values.skv","zones.gpkg")]
    for path,grid in ((tif,values),(weight,weights)):
        with rasterio.open(path,"w",dtype=grid.dtype.name,nodata=-9999,**profile) as output:
            output.write(grid,1)
        with rasterio.open(path) as check:
            must(np.array_equal(grid,check.read(1)),"Values changed during write")
    pyogrio.raw.write(source,np.asarray([x.wkb for x in polygons],dtype=object),
                      [np.asarray(keys,dtype=object)],["zone_id"],driver="GPKG",layer="zones",
                      crs=profile["crs"],geometry_type="Polygon")
    _,_,geom,names=pyogrio.raw.read(source)
    must(list(names[0])==keys and all(a.equals_exact(shapely.from_wkb(b),0)
         for a,b in zip(polygons,geom,strict=True)),"Coordinate changed")
    with skarve.Skarve() as engine, engine.infuse(tif) as image:
        image.compile(str(skv),chunk_edge=256,summaries=True)
    opt=dict(weights=str(weight)) if kind=="weights" else {}
    fields=[("weighted_" if opt else "")+k for k in FIELDS]
    results={}
    for path in (tif,skv):
        for threads in (1,4):
            answer=skarve.zonal_stats(str(source),str(path),fields,include=["zone_id"],
                                      threads=threads,output="records",**opt)
            must([r["zone_id"] for r in answer]==keys,"Geometry order changed")
            results[f"{path.suffix[1:]}-{threads}"]=[[r[f] for f in fields] for r in answer]
    return dict(inputs=[sha(tif),sha(weight)],fields=fields,records=results,
                failures=summarize(kind,results))

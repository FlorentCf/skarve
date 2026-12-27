"""Independent quarter-pixel arithmetic for a 416-feature mixed GeoPackage batch."""
from __future__ import annotations

from collections import defaultdict
from fractions import Fraction
import math
import random

from codec_cases import digest
from evidence import must

W,H=103,83
SHIFT=4000000
COUNT=416
FIELDS=["sum","count","min","max","mean"]


def zones():
    """A signed rectangle sum. Each feature is independently valid."""
    source=random.Random(1316773)
    for i in range(COUNT):
        x,y=source.randrange(-12,4*W+1),source.randrange(-16,4*H+1)
        w,h=source.randrange(15,77),source.randrange(15,61)
        if i%4==0:
            # Flush to the pixel grid, with an edge on a strip or tile boundary.
            x=4*(i%W)
            y=4*(i%H)
        outer=(x,y,x+w,y+h)
        if i%4==2:
            yield [(1,outer),(-1,(x+6,y+5,x+w-5,y+h-4))]
        elif i%4==3:
            yield [(1,outer),(1,(x+w+1,y+1,x+w+16,y+11))]
        else:
            yield [(1,outer)]


def value(x,y):
    # y increases north from the lower left, row zero in the array is the north side.
    return None if (x+y*17)%19==0 else (361*y+11*x)%1123-564


def stats(rectangles):
    area=defaultdict(int)
    for sign,(x0,y0,x1,y1) in rectangles:
        for x in range(max(0,x0//4),min(W,(x1+3)//4)):
            dx=min(x*4+4,x1)-max(x*4,x0)
            for y in range(max(0,y0//4),min(H,(y1+3)//4)):
                dy=min(y*4+4,y1)-max(y*4,y0)
                area[x,y]+=sign*dx*dy
    must(all(0<=a<=16 for a in area.values()),"Illegal overlap")
    cells=[(value(x,y),a) for (x,y),a in area.items() if a and value(x,y) is not None]
    if not cells:
        return [0.,0.,None,None,None]
    numerator=sum(v*a for v,a in cells)
    support=sum(a for v,a in cells)
    return [numerator/16,support/16,float(min(v for v,a in cells)),float(max(v for v,a in cells)),
            float(Fraction(numerator,support))]


def geometry(parts,reverse):
    import shapely
    def corners(bounds):
        return [(SHIFT+x/4,SHIFT+y/4) for x,y in bounds]
    def ring(bounds):
        x0,y0,x1,y1=bounds
        coords=corners(((x0,y0),(x1,y0),(x1,y1),(x0,y1)))
        return coords[::-1] if reverse else coords
    holes=[ring(bounds)[::-1] for sign,bounds in parts if sign<0]
    polygons=[shapely.Polygon(ring(bounds),holes if i==0 else [])
              for i,(sign,bounds) in enumerate(parts) if sign>0]
    return shapely.MultiPolygon(polygons)


def write(path,shapes,keys):
    import numpy as np
    import pyogrio
    import shapely
    pyogrio.raw.write(path,np.asarray([x.wkb for x in shapes],dtype=object),
                      [np.asarray(keys,dtype=object)],["code"],driver="GPKG",layer="districts",
                      crs="EPSG:3857",geometry_type="MultiPolygon")
    _,_,geom,names=pyogrio.raw.read(path)
    must(list(names[0])==keys and all(a.equals_exact(shapely.from_wkb(b),0)
         for a,b in zip(shapes,geom,strict=True)),"Feature changed on disk")


def compare(row,ref):
    values=[row[k] for k in FIELDS]
    if not ref[1] and values[0] is None:
        values[0]=0.
    failures=[]
    for field,x,y in zip(FIELDS,values,ref,strict=True):
        if field in ("min","max") or x is None or y is None:
            ok=x==y
        else:
            ok=math.isclose(x,y,rel_tol=1e-5,abs_tol=1e-5) and (field!="count" or (x==0)==(y==0))
        if not ok:
            failures.append([field,x,y])
    return values,failures


def exercise(root):
    import numpy as np
    import shapely
    import rasterio
    import skarve
    tif,source,invalid=[root/name for name in ("grid.tif","batch.gpkg","invalid.gpkg")]
    values=np.asarray([[value(x,y) if value(x,y) is not None else -9999 for x in range(W)]
                       for y in reversed(range(H))],dtype="int16")
    with rasterio.open(tif,"w",driver="GTiff",width=W,height=H,count=1,nodata=-9999,
                       transform=rasterio.transform.from_origin(SHIFT,SHIFT+H,1,1),
                       crs="EPSG:3857",dtype="int16") as out:
        out.write(values,1)
    shapes=[geometry(parts,(i//4)%2) for i,parts in enumerate(zones())]
    keys=[f"Région {i:03d} · {i%7}" for i in range(COUNT)]
    must(all(p.is_valid and not p.is_empty for p in shapes),"Invalid control")
    write(source,shapes,keys)
    mixed=list(shapes)
    mixed[-2]=shapely.MultiPolygon([shapely.Polygon([(SHIFT+x,SHIFT+y)
            for x,y in [(13,13),(17,17),(13,17),(17,13)]])])
    must(not mixed[-2].is_valid,"Invalid-path control must intersect itself")
    write(invalid,mixed,keys)
    expected=list(map(stats,zones()))
    entries=[]
    for threads in (1,4,4):
        # Put the bow tie near the end so a partial validation pass cannot miss it.
        rejected=None
        try:
            skarve.zonal_stats(str(invalid),str(tif),FIELDS,include=["code"],output="records",
                               threads=threads,invalid="error")
        except (ValueError,skarve.EngineError) as exc:
            rejected=type(exc).__name__
        rows=skarve.zonal_stats(str(source),str(tif),FIELDS,include=["code"],output="records",
                                threads=threads,invalid="error")
        ids=[r["code"] for r in rows]
        errors=[]
        got=[]
        for i,(row,ref) in enumerate(zip(rows,expected,strict=True)):
            fields,issues=compare(row,ref)
            if issues:
                errors.append([i,issues])
            got.append(fields)
        entries.append(dict(threads=threads,rejected=rejected,ordered=ids==keys,
                            digest=digest(got),differences=errors))
    return dict(records=COUNT,empty=sum(not r[1] for r in expected),truth=digest(expected),
                geometry=digest([s.wkb_hex for s in shapes]),trials=entries)

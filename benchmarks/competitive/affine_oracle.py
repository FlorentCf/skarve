"""An exact pixel-by-pixel reference in index coordinates, independent of Skarve and GEOS."""
from __future__ import annotations

import argparse
from collections import defaultdict
from fractions import Fraction as Q
from functools import lru_cache
import hashlib
from itertools import product
import json

from agreement import ROOT
from evidence import must

SIZE=24
MID=SIZE//2
NODATA=-9999
GRIDS={
    "north":("EPSG:3857",(1,0,0,0,-1,SIZE)),
    "translated":("EPSG:32631",(10,0,500000,0,-10,5600000)),
    "rotated":("EPSG:32631",(8,6,500000,6,-8,5600000)),
    "sheared":("EPSG:32631",(10,3,500000,-1,-10,5600000)),
    "south":("EPSG:32631",(10,0,500000,0,10,5600000)),
}
INDEXABLE=("north","translated")
PALETTES=("halves","quarters","signed")
RANKS=(0,10,25,50,75,90,100)
BASIC=("count","pixels","sum","mean","min","max","min_center_x","min_center_y",
       "max_center_x","max_center_y")
FULL=(*BASIC,*(f"p{q}" for q in RANKS),"median","majority","minority","variety")
REQUESTS={"basic":BASIC,"all":FULL}
ARITHMETIC=("count","sum","mean")
TURN=("original","reverse","cycle")
LOCK=ROOT/"data/definitions/affine.json"


def digest(data):
    raw=json.dumps(data,sort_keys=True,allow_nan=False,separators=(",",":")).encode()
    return hashlib.sha256(raw).hexdigest()


def transform(grid,x,y):
    a,b,c,d,e,f=GRIDS[grid][1]
    return a*x+b*y+c,d*x+e*y+f


def value_mask(name,x,y):
    if name=="halves":
        return (1 if x<MID else 8192),True
    if name=="quarters":
        return ((8192,500),(1,9))[y>=MID][x>=MID],True
    must(name=="signed","Unknown palette")
    n=(-53,-4,0,17,8192)[(7*x+3*y+x*y)%5]
    return (NODATA if (x+2*y)%7==0 else n),(x+3*y)%11!=1


def corners(l,t,r,b):
    return [(l,t),(r,t),(r,b),(l,b)]


def drawings():
    # Coordinates relative to the grid center. No self-intersections or touching components.
    def one(*rings):
        return [list(rings)]
    yield "tenth",one(corners(-1,-6,9,6))
    yield "quarter",one(corners(-3,-8,9,8))
    yield "rectangle",one(corners(-7,-5,7,5))
    yield "kite",one([(-5,0),(0,-9),(5,0),(0,9)])
    yield "hexagon",one([(-10,0),(-6,-7),(6,-7),(10,0),(6,7),(-6,7)])
    yield "notches",one([(-10,-8),(-2,-6),(0,-2),(2,-6),(10,-8),(8,0),
                         (10,8),(2,6),(0,2),(-2,6),(-10,8),(-8,0)])
    yield "frame",one([(-11,0),(0,-10),(11,0),(0,10)],corners(-4,-3,4,3))
    yield "inner",one(corners(-10,-9,10,9),[(-4,0),(0,7),(4,0),(0,-7)])
    left=[(-10,-7),(-3,-3),(-1,5),(-8,9)]
    yield "twins",[[left],[[(-x,-y) for x,y in left]]]
    yield "clipped",one([(-16,-3),(-5,-15),(15,-4),(14,10),(0,13),(-17,5)])
    yield "asymmetric",one([(-11,1),(-6,-8),(7,-9),(10,1),(3,6),(-6,9)])
    yield "triangle",one([(-11,-9),(11,-9),(0,10)])


def footprints():
    for name,rings in drawings():
        # Move just the rightmost vertex of the rightmost exterior.
        _,part,index=max((x,j,i) for j,p in enumerate(rings) for i,(x,y) in enumerate(p[0]))
        for delta in (0,-1,1):
            shape=tuple(tuple(tuple((Q(x+MID)+(Q(delta,64) if (a,b,c)==(part,0,index) else 0),Q(y+MID))
                                    for c,(x,y) in enumerate(r)) for b,r in enumerate(p))
                        for a,p in enumerate(rings))
            yield f"{name}_{delta}",shape


def reorder(ring,turn):
    if turn=="original":
        return ring
    if turn=="reverse":
        return ring[::-1]
    must(turn=="cycle","Unknown orientation")
    return ring[1:]+ring[:1]


def clip(points,axis,at,greater):
    """Clip an oriented ring against a closed half-plane."""
    if not points:
        return []
    def inside(vertex):
        return vertex[axis]>=at if greater else vertex[axis]<=at
    out=[]
    prev=points[-1]
    for v in points:
        if inside(v)!=inside(prev):
            t=(at-prev[axis])/(v[axis]-prev[axis])
            out.append(tuple(a+t*(b-a) for a,b in zip(prev,v)))
        if inside(v):
            out.append(v)
        prev=v
    return out


def area(ring,x,y,width=1,height=1):
    xs,ys=zip(*ring)
    if max(xs)<=x or max(ys)<=y or min(xs)>=x+width or min(ys)>=y+height:
        return Q(0)
    pts=ring
    for axis,at,greater in ((0,x,True),(1,y,True),(0,x+width,False),(1,y+height,False)):
        pts=clip(pts,axis,at,greater)
        if len(pts)<3:
            return Q(0)
    return abs(sum((a*d-b*c for (a,b),(c,d) in zip(pts,pts[1:]+pts[:1])),Q(0)))/2


def covered(parts,*box):
    return sum((area(r,*box)*(1 if i==0 else -1) for p in parts for i,r in enumerate(p)),Q(0))


@lru_cache(maxsize=48)
def fractions(parts):
    cells={}
    for y,x in product(range(SIZE),repeat=2):
        mass=covered(parts,x,y)
        must(type(mass)==Q and 0<=mass<=1,"Invalid rational coverage")
        if mass:
            cells[y,x]=mass
    must(sum(cells.values())==covered(parts,0,0,SIZE,SIZE)>0,"Lost support")
    return cells


def expected(grid,palette,cells):
    mass=defaultdict(Q)
    first={}
    for (row,col),fraction in sorted(cells.items()):
        value,valid=value_mask(palette,col,row)
        if valid and value!=NODATA and fraction>0:
            mass[value]+=fraction
            first.setdefault(value,(row,col))
    count=sum(mass.values(),Q(0))
    total=sum((v*f for v,f in mass.items()),Q(0))
    must(count>0,"Empty reference")
    distinct=sorted(mass)
    def quantile(p):
        seen=Q(0)
        for v in distinct:
            seen+=mass[v]
            if 100*seen>=p*count:
                return v
        raise AssertionError
    def center(v):
        row,col=first[v]
        return transform(grid,Q(2*col+1,2),Q(2*row+1,2))
    positions=sum(1 for (row,col),fraction in cells.items() if fraction>0 and
                  value_mask(palette,col,row)[1] and value_mask(palette,col,row)[0]!=NODATA)
    low,high=distinct[0],distinct[-1]
    values=[count,positions,total,total/count,low,high,*center(low),*center(high),
            *(quantile(q) for q in RANKS),quantile(50),max(distinct,key=mass.get),
            min(distinct,key=mass.get),len(mass)]
    return dict(zip(FULL,map(float,values),strict=True)),mass


def receipt():
    samples={}
    for name,parts in footprints():
        cells=fractions(parts)
        shape=[[[[str(x),str(y)] for x,y in ring] for ring in p] for p in parts]
        samples[name]=dict(rings=shape,cells=len(cells),area=str(sum(cells.values())),
                           smallest=str(min(cells.values())),
                           coverage=digest([(y,x,str(v)) for (y,x),v in cells.items()]),
                           masses={p:{str(v):str(m) for v,m in expected("north",p,cells)[1].items()}
                                   for p in PALETTES})
    images={p:digest([value_mask(p,x,y) for y,x in product(range(SIZE),repeat=2)]) for p in PALETTES}
    return json.loads(json.dumps(dict(size=SIZE,images=images,grids=GRIDS,samples=samples,
                                     fields=REQUESTS,orders=TURN,indexable=INDEXABLE),sort_keys=True))


def compare_geos():
    """Optional independent reference cross-check in small, exact pixel coordinates."""
    import numpy as np
    import shapely as sh
    coords=list(product(range(SIZE),repeat=2))
    tiles=np.array([sh.box(x,y,x+1,y+1) for y,x in coords])
    worst=0.
    for name,parts in footprints():
        zone=sh.MultiPolygon([sh.Polygon(ext,holes) for ext,*holes in parts])
        must(zone.is_valid,"Invalid reference polygon "+name)
        exact=fractions(parts)
        areas=sh.area(sh.intersection(zone,tiles))
        worst=max(worst,max(abs(v-float(exact.get(k,0))) for k,v in zip(coords,areas,strict=True)))
    must(worst<1e-11,"GEOS cross-check disagrees")
    return worst


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--geos",action="store_true")
    p.add_argument("--record",action="store_true")
    args=p.parse_args()
    ref=receipt()
    if args.geos:
        print("Maximum GEOS difference",compare_geos())
    if args.record:
        with LOCK.open("x") as f:
            print(json.dumps(ref,sort_keys=True,indent=2),file=f)
    must(ref==json.loads(LOCK.read_bytes()),"Changed reference")
    print(len(ref["samples"]),"checked base footprints",digest(ref))

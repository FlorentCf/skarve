"""Rectilinear polygons on an eighth-cell lattice. All mass arithmetic uses integers."""
from collections import defaultdict
from itertools import pairwise
from math import ceil

W, H, Q = 517, 389, 8
TR = (2**22-256, 1, 0, 2**22+128, 0, -1)
NODATA = -9999
FIELDS = ["sum","count","mean","min","max","p25","median","p75","majority","minority"]
TILES = [(64,64),(127,67),(257,255),(1024,1024)]
LAYERS = ("all","masked")


def cell(x,y,layer):
    if layer=="masked" and (x*29+y*37+3)%13 in (1,3,7):
        return NODATA
    return ((x*13+y*23+x*y+int(layer=="masked")*17)%19)-8


def box(x,y,a,b):
    return [(x,y),(a,y),(a,b),(x,b)]


def scaled(ring):
    out = [(int(x*Q),int(y*Q)) for x,y in ring]
    assert all((u/Q,v/Q)==(x,y) for (u,v),(x,y) in zip(out,ring,strict=True))
    return out


def skyline(xs,heights,bottom):
    assert len(heights)+1==len(xs) and max(heights)<bottom
    ring = [(xs[0],bottom)]
    for left,right,h in zip(xs[:-1],xs[1:],heights,strict=True):
        ring.extend(((left,h),(right,h)))
    return ring+[(xs[-1],bottom)]


def cases():
    # A polygon is a list of rings. A feature is a list of such polygons.
    xs = [-3.75, .125, 63.875, 64, 127.5, 128, 128.375, 255.875, 256, 383, 384, 511.5, 518]
    heights = [64,63.875,-1.25,127.75,256,255.375,64,256.75,63.125,127.5,128,255.875]
    base = skyline(xs,heights,388.125)
    hole = [box(-8,-8,524,393),box(64,64,128,318),box(129.25,127.75,383.5,256.25),
            box(384.125,64.5,511.875,388.25)]
    stripes = [[box(i+.125, .5, i+.375, H+.25)] for i in range(-1,W,7)]
    stairs = skyline(list(range(513)),[64+(i*19%252)+(i%8)/8 for i in range(512)],384)
    narrow = [(0,0),(512,0),(512,.125),(256.125,.125),(256.125,388),(255.875,388),
              (255.875,.125),(0,.125)]
    shapes = dict(frame=[[box(0,0,W,H)]],wide=[[box(-30,-30,549,488)]],cut=[[base]],holes=[hole],
                  stripes=stripes,stairs=[[stairs]],narrow=[[narrow]],slit=[[box(-2,127.875,520,128.125)]],
                  split=[[box(0,0,64,61.75)],[box(385.5,252,W,H)]],
                  touch=[[box(0,0,128,255.75)],[box(128,0,256.125,255.75)]],
                  off=[[box(-300,-100,-2,500)]],only_edge=[[box(W,0,W+4,H)]],
                  clip=[[box(-2,-4,W+10,H+10),box(-1,-1,W-.125,H-.125)]])
    shapes["repeat"] = [[base[:3]+[base[2]]+base[3:]]]
    for key in ("cut","holes","stairs","stripes","narrow"):
        shapes[key+"-cw"] = [[list(reversed(r)) for r in part] for part in shapes[key]]
        shapes[key+"-flip"] = [[[(W-x,H-y) for x,y in r] for r in part] for part in shapes[key]]
    shapes["rotated-steps"] = [[[(y,x) for x,y in base]]]
    result = {k:[[scaled(r) for r in part] for part in geom] for k,geom in shapes.items()}
    for i in range(343):
        # Dense batches enter several parallel preparation groups. Small pieces
        # straddle block seams on either side of the final partial row and column.
        x = ((i*109)%536-19)*Q + (i*3)%8
        y = ((i*167)%397-15)*Q + (i*5)%8
        n = 8+i%17
        u = [x+j*(1+(i%13)) for j in range(n+1)]
        h = [y+((i*37+j*11+j*j*2)%97) for j in range(n)]
        ring = skyline(u,h,y+104)
        result[f"district-{i}"] = [[ring if i%2 else ring[::-1]]]
    return result


def invalid():
    return dict(cross=[[[ (8,8),(80,8),(80,64),(32,64),(32,0),(48,0),(48,96),(8,96) ]]],
                overlap=[[box(2,2,80,74)],[box(20,15,104,120)]],
                escaped=[[box(0,0,100,100),box(40,40,120,120)]],
                holes=[[box(0,0,128,128),box(8,8,90,90),box(70,70,100,100)]])


def feature(key,parts):
    def world(ring):
        return [(TR[0]+u/Q,TR[3]-v/Q) for u,v in ring+[ring[0]]]
    polygons = [[world(ring) for ring in part] for part in parts]
    if len(polygons)==1:
        shape = dict(type="Polygon",coordinates=polygons[0])
    else:
        shape = dict(type="MultiPolygon",coordinates=polygons)
    return dict(type="Feature",properties=dict(zone_id=key),geometry=shape)


def rectangles(parts):
    """Split at every distinct y, pair vertical intercepts by even-odd fill."""
    for poly in parts:
        edges = [(x,min(y,v),max(y,v)) for r in poly for (x,y),(u,v) in pairwise(r+[r[0]])
                 if x==u and y!=v]
        stops = sorted({h for _,a,b in edges for h in (a,b)})
        for y, high in pairwise(stops):
            xs = sorted(x for x,a,b in edges if a<=y and high<=b)
            assert len(xs)%2==0
            for x,right in zip(xs[::2],xs[1::2],strict=True):
                if x<right:
                    yield x,y,right,high


def masses(parts):
    by_layer = {layer:defaultdict(int) for layer in LAYERS}
    for l,t,r,b in rectangles(parts):
        for y in range(max(t//Q,0),min(ceil(b/Q),H)):
            h = min((y+1)*Q,b)-max(y*Q,t)
            for x in range(max(l//Q,0),min(ceil(r/Q),W)):
                u = h*(min((x+1)*Q,r)-max(x*Q,l))
                for layer,weights in by_layer.items():
                    value = cell(x,y,layer)
                    if value!=NODATA:
                        weights[value]+=u
    return by_layer


def statistics(name,weights):
    total = sum(v*mass for v,mass in weights.items())
    den = sum(weights.values())
    def rank(p):
        seen = 0
        for v in sorted(weights):
            seen+=weights[v]
            if 100*seen >= p*den:
                return v
    def category(sign):
        return min(weights,key=lambda v:(sign*weights[v],v),default=None)
    return dict(zone_id=name,sum=total/(Q*Q),count=den/(Q*Q),mean=total/den if den else None,
                min=min(weights,default=None),max=max(weights,default=None),p25=rank(25),
                median=rank(50),p75=rank(75),majority=category(-1),minority=category(1))


def oracle():
    out = {k:[] for k in LAYERS}
    for name,parts in cases().items():
        for layer,weights in masses(parts).items():
            out[layer].append(statistics(name,weights))
    return out

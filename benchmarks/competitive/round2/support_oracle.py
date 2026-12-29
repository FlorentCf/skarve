"""Cross-check the small step fixture using exact rational clipping of its valid TIFF pixels."""
from collections import defaultdict
from fractions import Fraction
from itertools import pairwise
from math import ulp
from struct import unpack_from

import check_step
from evidence import must


def valid_pixels(image):
    """Recover coordinates and samples from the literal one-strip GeoTIFF."""
    order,magic,ifd=unpack_from("<2sHI",image)
    must((order,magic,ifd)==(b"II",42,8),"Unexpected TIFF header")
    tags={}
    for i in range(unpack_from("<H",image,ifd)[0]):
        tag,kind,count,addr=unpack_from("<HHII",image,ifd+2+12*i)
        tags[tag]=addr
    sx,sy,_=unpack_from("<3d",image,tags[33550])
    i,j,_,x,y,_=unpack_from("<6d",image,tags[33922])
    width,height=tags[256],tags[257]
    must((sx,sy,i,j,width,height)==(1,1,0,0,16,16) and tags[258]==16 and
         tags[259]==1 and tags[339]==2,"Unexpected image geometry")
    missing=int(image[tags[42113]:].split(b"\0")[0])
    values=unpack_from("<256h",image,tags[273])
    return {(Fraction(x)+k%width,Fraction(y)-1-k//width):v
            for k,v in enumerate(values) if v!=missing}


def clip(points,axis,at,sign):
    out=[]
    for a,b in pairwise(points+points[:1]):
        start=sign*(a[axis]-at)>=0
        end=sign*(b[axis]-at)>=0
        if start:
            out.append(a)
        if start!=end:
            t=(at-a[axis])/(b[axis]-a[axis])
            out.append(tuple(x+(y-x)*t for x,y in zip(a,b,strict=True)))
    return out


def area(ring,x,y):
    points=[tuple(map(Fraction,p)) for p in ring[:-1]]
    for axis,corner in enumerate((x,y)):
        points=clip(points,axis,corner,1)
        points=clip(points,axis,corner+1,-1)
    return abs(sum((a*d-b*c for (a,b),(c,d) in pairwise(points+points[:1])),Fraction()))/2


def weights(ring,pixels):
    totals=defaultdict(Fraction)
    for (x,y),value in pixels.items():
        w=area(ring,x,y)
        if w>0:
            totals[value]+=w
    return dict(totals)


def evaluate():
    """Clip first, then apply the specified four-ULP snap only to full-width slivers."""
    count=0
    histories={}
    for axis in check_step.AXES:
        for role in check_step.LEVELS:
            tif,zones=check_step.fixture(axis,role,check_step.STEPS)
            pixels=valid_pixels(tif)
            for feature in zones["features"]:
                kind,step=feature["properties"]["key"].split("-")
                k=int(step)
                ring,=feature["geometry"]["coordinates"]
                raw=weights(ring,pixels)
                base=histories.setdefault((axis,role,k),raw)
                must(raw==base,"Moving an invalid step changed a valid area")
                unit=Fraction(ulp(2.**22-.25))
                must(raw.get(8192,0)==(role=="rank")+k*unit,"Altered sliver")
                snapped={v:w for v,w in raw.items()}
                if 0<k<=4:
                    snapped[8192]-=k*unit
                    if not snapped[8192]:
                        del snapped[8192]
                mass=sum(snapped.values())
                total=sum(v*w for v,w in snapped.items())
                med=next((v for v in sorted(snapped) if
                          2*sum(w for p,w in snapped.items() if p<=v)>=mass),None)
                want=check_step.expected(role,kind,k)
                must([want[f] for f in check_step.FIELDS]==[mass,total,min(snapped,default=None),
                     max(snapped,default=None),med],"Analytic and exact clipped weights disagree")
                count+=1
    must(count==432 and len(histories)==144,"Incomplete support oracle")
    return count


if __name__=="__main__":
    print(evaluate(),"analytic expectations confirmed by exact clipping")

"""Portable fixtures for slanted edges and mixed-width identifiers."""
from itertools import product
import sys

from target import ROUND, ROOT

sys.path[:0] = [str(ROUND),str(ROOT)]
import check_step as st
from check_candidate import polygon
from plan_cases import ORIGIN

KEYS = [-2**63,-2**63+1,-2**53-1,-2**53,-2**53+1,-1,0,1,2**53-1,
        2**53,2**53+1,2**63-1,2**63,2**63+1,2**64-2,2**64-1]
NAMES = ["key","safe","text","nest"]
K = (0,4,5,6,7,8,9,22,23)
MODES = ("stair","remote","rise","fall")


def mixed():
    """Different IDs have different sums. No JS conversion of the expected digits."""
    rows=[]
    for i,k in enumerate(KEYS):
        x,y=ORIGIN+i,ORIGIN+14
        f=polygon(k,[(x,y),(x+1,y),(x+1,y+1),(x,y+1)])
        # Include multiple wide IDs in each collection along with strings and nulls.
        f["properties"].update(safe=(-1)**i*(2**53-1),text=str(k),
            nest={"id":k,"a.0":[None,True,{"0":KEYS[-i-1],"wide_nested":[k,str(k)]}],
                  "line,é":[i,{"wide_integers":2**64-1}]})
        rows.append(f)
    return dict(type="FeatureCollection",features=rows)


def variants():
    for mode,k,direction in product(MODES,K,(1,-1)):
        if mode in ("rise","fall") and k<=5:
            continue  # Both ends of the sloped edge must be above the snap bound.
        yield mode,k,direction


def shapes(axis,role):
    """Reuse the original TIFF with a new collection of stepped and oblique rings."""
    image,_=st.fixture(axis,role,[5])
    reflected=axis in ("south","west")
    transposed=axis in ("east","west")
    origin=-st.EDGE-10 if reflected else st.EDGE-6
    def world(x,y):
        if transposed:
            x,y=y,x
        if reflected:
            x,y=16-x,16-y
        return origin+x,origin+y
    features=[]
    for mode,k,direction in variants():
        h=6+k*st.ULP
        ring=[(1,4),(12,4)]
        if mode=="stair":
            ring.extend([(12,6.875),(10,6.875),(10,6.125),(8,6.125),(8,6.625),(6,6.625),(6,h),(1,h)])
        elif mode=="remote":
            ring.extend([(12,6.75),(10,6.125),(8,6.875),(7,h),(1,h)])
        else:
            d=st.ULP*(1 if mode=="rise" else -1)
            # At the center of the valid column [3,4], the clipped height is exactly k ULPs.
            ring.extend([(12,6.75),(8,6.75),(7,h+d),(5,h+d),(2,h-d),(1,h-d)])
        name=f"{mode}/{k}/{direction}"
        features.append(polygon(name,[world(*p) for p in ring[::direction]]))
    return image,dict(type="FeatureCollection",features=features)


def expect():
    """Literal TIFF samples and rational area check independent of the candidate."""
    import support_oracle as oracle
    from fractions import Fraction
    rows={}
    for axis,role in product(st.AXES,st.LEVELS):
        image,zones=shapes(axis,role)
        pixels=oracle.valid_pixels(image)
        wanted=[]
        for f,(_,k,_) in zip(zones["features"],variants(),strict=True):
            ring,=f["geometry"]["coordinates"]
            weights=oracle.weights(ring,pixels)
            assert weights.get(8192,0)==(role=="rank")+k*Fraction(st.ULP)
            if 0<k<=4:
                weights[8192]-=k*Fraction(st.ULP)
                if weights[8192]==0:
                    del weights[8192]
            count=sum(weights.values())
            total=sum(value*mass for value,mass in weights.items())
            median=next((v for v in sorted(weights) if 2*sum(
                n for a,n in weights.items() if a<=v)>=count),None)
            wanted.append(dict(key=f["properties"]["key"],count=float(count),sum=float(total),
                               min=min(weights,default=None),max=max(weights,default=None),median=median))
        rows[axis+"-"+role]=wanted
    return rows

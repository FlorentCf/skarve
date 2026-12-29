"""Recompute the unseen stack answers offline from axis overlaps, without TIFF, GEOS or Skarve."""
from contract import TYPES, SEED, SHAPES, digest, select, HERE
from design import NEW_SHAPE, BANDS
import math
import json
import sys


def rectangles(w,h):
    return {"inner": [(1.25, 2.5, 632.25, 376.5)],
            "tiny": [(400.125, 27, 401, 27.5)],
            "edge": [(w-58.25, -5, w+3, 380.5)],
            "cut": [(100, 19, 527, 338), (173, 108, 431, 127)],
            **{f"box-{i}":[(2+i*19.5, 5+(i%6)*40.25, 45+i*19.5, 65.5+(i%6)*40.25)]
               for i in range(24)}}


def reference(kind):
    """Integer pixel origins and dyadic coordinates. Scalar sample rules except seeded PCG64."""
    import numpy as np
    h,w=NEW_SHAPE
    n=TYPES[kind][1]
    if kind=="noise":
        state=int(digest([SEED,kind,"transfer"])[:16],16)
        raw=np.random.Generator(np.random.PCG64(state)).integers(-4194304,4194304,(n,h,w))

    def sample(b,y,x):
        if kind=="smooth":
            if (x+3*y)%17:
                return (3*x+y-531*b)%24001-12000
        elif (x+3*y+11*b)%19:
            if kind=="byte":
                return (37*b+x//4+y//7)%253+1
            return int(raw[b,y,x])/128.

    def overlap(x,y,left,bottom,right,top):
        return max(0, min(right,x+1)-max(left,x))*max(0,min(top,y+1)-max(bottom,y))

    def cell_values(rings):
        left,bottom,right,top=rings[0]
        for j in range(max(0,math.floor(bottom)),min(h,math.ceil(top))):
            for x in range(max(0,math.floor(left)),min(w,math.ceil(right))):
                area=overlap(x,j,*rings[0])-sum(overlap(x,j,*r) for r in rings[1:])
                if area:
                    yield x,h-j-1,area

    def aggregate(cells,b):
        total=count=0.
        low=high=None
        for x,y,a in cells:
            value=sample(b,y,x)
            if value is not None:
                low=value if low is None or value<low else low
                high=value if high is None or value>high else high
                total+=a*value
                count+=a
        return dict(sum=total, count=count, mean=total/count if count else None,
                    min=None if low is None else float(low), max=None if high is None else float(high), median=None)
    answers={}
    for key,rings in rectangles(w,h).items():
        cells=list(cell_values(rings))
        answers[key]=[aggregate(cells,b) for b in range(n)]
    return dict(reference=digest(answers), subset={s:digest({k:[row[j-1] for j in select(n,s)]
                  for k,row in answers.items()}) for s in SHAPES})


def regenerate():
    return {k:reference(k) for k in BANDS["unseen"]}


if __name__=="__main__":
    result=regenerate()
    file=HERE/"transfer.json"
    if sys.argv[1:]==["--record"]:
        with file.open("x") as stream:
            print(json.dumps(result,indent=2,sort_keys=True),file=stream)
    if json.loads(file.read_text())!=result:
        raise ValueError("Held-out scalar reconstruction changed")
    print("Independently checked",len(result),"transfer stacks")

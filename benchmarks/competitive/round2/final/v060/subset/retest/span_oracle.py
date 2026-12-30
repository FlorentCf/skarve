"""Independent exact intersections with unit cells. All inputs are multiples of 1/8."""
from fractions import Fraction as Q
from functools import lru_cache

SIZE = 384
IMAGES = (("uint8",5,False),("uint8",5,True),("float32",7,False),("float32",7,True))
METRICS = (("count","pixels","sum","mean","min","max"), ("sum",), ("min",), ("max",))
METHODS = ("direct","skv128","skv256","plan")
LENGTHS = (1,2,3,4,5,7,8,9,15,16,17,31,32,63,64,127,128)
RINGS = (
    [(123,6),(110,61),(78,105),(33,131),(-18,134),(-66,115),(-103,75),(-121,22),
     (-119,-34),(-96,-85),(-57,-121),(-7,-136),(43,-127),(86,-97),(115,-50)],
    [(123,6),(111,57),(83,100),(42,128),(-5,136),(-52,123),(-91,92),(-116,47),
     (-123,-6),(-111,-57),(-83,-100),(-42,-128),(5,-136),(52,-123),(91,-92),(116,-47)],
    [(123,6),(113,54),(87,96),(50,124),(6,136),(-38,129),(-78,105),(-107,67),
     (-122,20),(-120,-30),(-102,-76),(-70,-112),(-29,-132),(16,-135),(59,-119),
     (94,-87),(116,-44)],
)


def shapes():
    """Lengths include both complete SIMD groups and tails. Rings straddle four tiles."""
    end = SIZE*8
    for length in LENGTHS:
        left, top = end-8*length,end-8*5
        yield [(left,top),(end,top),(end,end),(left,end)]
    yield [(0,0),(8*128,0),(8*128,8*128),(0,8*128)]
    for center in (128,256):
        for ring in RINGS:
            yield [(8*center+x,8*center+y) for x,y in ring]
            yield [(8*center-x,8*center+y) for x,y in ring]
    yield [(243,829),(2149,1027),(2407,1081)]
    yield [(2931,2936),(3072,2957),(3041,3072),(2891,3033)]


def cut(poly, axis, bound, above):
    if not poly:
        return []
    out = []
    a = poly[-1]
    for b in poly:
        p, q = a[axis]-bound, b[axis]-bound
        if p*q<0:
            t = Q(p,p-q)
            out.append(tuple(x+(y-x)*t for x,y in zip(a,b)))
        if q>=0 if above else q<=0:
            out.append(b)
        a = b
    return out


def area(poly):
    # Shoelace on coordinates scaled by eight.
    return Q(abs(sum(x*v-y*u for (x,y),(u,v) in zip(poly,poly[1:]+poly[:1]))),128)


def bounds(poly,axis):
    values = [p[axis] for p in poly]
    return range(min(values)//8,-(-max(values)//8))


@lru_cache(maxsize=1)
def weights():
    rows = []
    for shape in shapes():
        cells = []
        for y in bounds(shape,1):
            strip = cut(cut(shape,1,y*8,True),1,8*y+8,False)
            for x in bounds(strip,0):
                result = area(cut(cut(strip,0,x*8,True),0,8*x+8,False))
                if result:
                    if result>1 or not (0<=x<SIZE and 0<=y<SIZE):
                        raise ValueError("Invalid intersection")
                    cells.append((x,y,result))
        if sum(r[2] for r in cells)!=area(shape):
            raise ValueError("Area partition failed")
        rows.append(cells)
    return rows


def expected(image):
    dtype,n,missing = image
    data = []
    for cells in weights():
        row = []
        for b in reversed(range(n)):
            total = cover = Q(0)
            values = []
            for x,y,w in cells:
                if missing and (x+7*y+19*b)%31==0:
                    continue
                z = (17*x+13*y+43*b)%241
                v = z+1 if dtype=="uint8" else Q(z-120,8)
                cover += w
                total += w*v
                values.append(v)
            row.extend((float(cover),len(values),float(total),float(total/cover),
                        float(min(values)),float(max(values))))
        data.append(row)
    return data

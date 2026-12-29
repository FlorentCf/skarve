"""Small standalone test of a local five-ULP intersection in an orthogonal ring.

Run with a Python Skarve binding and its matching library. No other dependencies.
The three polygons differ only in invalid columns, outside the measured pixels.
"""
import json
import math
from pathlib import Path
import sys
import tempfile

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from check_candidate import NODATA, raster, polygon

EDGE = 2.**22 - .25
ULP = math.ulp(EDGE)
AXES = ("north", "south", "east", "west")
LEVELS = dict(mask=(NODATA,NODATA,8192), rank=(7,8192,8192), extreme=(7,7,8192))
STEPS = (0,1,3,4,5,6,7,8,9,10,22,23)
MODES = ("flat", "near", "far")
FIELDS = ("count","sum","min","max","median")
OPTS = dict(crs="EPSG:3857", include=["key"])


def fixture(axis, role, steps):
    reflected = axis in ("south","west")
    transposed = axis in ("east","west")
    origin = -EDGE-10 if reflected else EDGE-6
    def place(x,y):
        if transposed:
            x,y = y,x
        if reflected:
            x,y = 16-x,16-y
        return origin+x,origin+y
    cells = [NODATA]*256
    for i, v in enumerate(LEVELS[role]):
        x,y = place(3.5,4.5+i)
        cells[16*(15-int(y-origin))+int(x-origin)] = v
    zones = []
    for mode in MODES:
        for step in steps:
            top = 6+step*ULP
            assert abs(place(3,top)[int(not transposed)]) == EDGE+step*ULP
            ring = [(1,4),(12,4)]
            if mode=="flat":
                ring.append((12,top))
            else:
                h = 6.125 if mode=="near" else 6.75
                ring.extend([(12,h),(8,h),(8,top)])
            ring.append((1,top))
            zones.append(polygon(f"{mode}-{step}",[place(*p) for p in ring]))
    return raster(cells,origin),dict(type="FeatureCollection",features=zones)


def expected(role,mode,k):
    area = k*ULP if k>4 else 0
    v = [x for x in LEVELS[role][:2] if x!=NODATA]
    return dict(key=f"{mode}-{k}",count=len(v)+area,sum=sum(v)+8192*area,
                min=7 if v else 8192 if area else None,
                max=8192 if area else max(v,default=None),
                median=(8192 if area else None) if not v else (8192 if area and role=="rank" else 7))


def main():
    import skarve
    ok = True
    with tempfile.TemporaryDirectory() as d:
        path = Path(d)/"step.tif"
        for axis in AXES:
            for role in LEVELS:
                file,zones = fixture(axis,role,[5])
                path.write_bytes(file)
                got = skarve.zonal_stats(zones,path,FIELDS,threads=1,output="records",**OPTS)
                want = [expected(role,mode,5) for mode in MODES]
                if got!=want:
                    print(json.dumps(dict(axis=axis,role=role,expected=want,actual=got)))
                    ok = False
    print("Step checks passed" if ok else "HOLD")
    return int(not ok)


if __name__=="__main__":
    sys.exit(main())

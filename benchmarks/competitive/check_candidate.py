"""Exercise two numerical release blockers with one Skarve CLI and Python 3.10+.

    python -S check_candidate.py /path/to/skarve

No packages or downloads. Exit 1 for a numerical failure. The temporary
files use EPSG:3857, 1 m pixels and exactly representable vertices. This is
an untimed spot check. It cannot certify another build or a coverage policy.
"""
from __future__ import annotations

import argparse
import csv
from fractions import Fraction
import hashlib
import io
import json
import math
from pathlib import Path
import struct
import subprocess
import tempfile


NODATA = -9999
ORIGIN = 4_000_000
STEPS = (0,5,6,7,8,9,22,23,24,40)
CLASSES = (1,9,500,8192)  # SW, SE, NE, NW
RANKS = ("p25","p50","p75","p95","median","majority","minority")


def raster(values, origin):
    """16 by 16 signed Int16 little-endian GeoTIFF with one strip."""
    if len(values)!=256:
        raise ValueError("Wrong number of cells")
    # PixelIsArea, projected EPSG:3857. Upper-left corner is (o, o + 16).
    keys = [1,1,0,3,1024,0,1,1,1025,0,1,1,3072,0,1,3857]
    tags = [
        (256,4,[16]), (257,4,[16]), (258,3,[16]), (259,3,[1]), (262,3,[1]),
        (273,4,[0]), (277,3,[1]), (278,4,[16]), (279,4,[512]), (339,3,[2]),
        (33550,12,[1,1,0]), (33922,12,[0,0,0,origin,origin+16,0]),
        (34735,3,keys), (42113,2,b"-9999\0")]
    head = bytearray(struct.pack("<2sHIH",b"II",42,8,len(tags)))
    base = len(head)+12*len(tags)+4
    extra = bytearray()
    for tag,kind,items in tags:
        if tag==273:
            offset = len(head)+8
        data = (items if kind==2 else struct.pack("<"+{3:"H",4:"I",12:"d"}[kind]*len(items),*items))
        head.extend(struct.pack("<HHI",tag,kind,len(items)))
        if len(data)>4:
            head.extend(struct.pack("<I",base+len(extra)))
            extra.extend(data)
        else:
            head.extend(data.ljust(4,b"\0"))
    head.extend(b"\0"*4+extra)
    struct.pack_into("<I",head,offset,len(head))
    return bytes(head)+struct.pack("<256h",*values)


def polygon(key,ring):
    return dict(type="Feature",properties=dict(key=key),
                geometry=dict(type="Polygon",coordinates=[ring+[ring[0]]]))


def contact():
    # Identical width sequence in three rows. One row has only one
    # possibly valid cell, the other two control the maximum and median.
    cells = [NODATA]*256
    zones = []
    for j,triple in enumerate(((7,7,8192),(NODATA,NODATA,8192),(7,8192,8192))):
        start = (11-j)*16+4
        cells[start:start+3] = triple
        x,y = ORIGIN+4,ORIGIN+4+j
        for n in STEPS:
            right = x+2+n*2.0**-31
            if (right-x-2)*2**31!=n:
                raise ArithmeticError("Unrepresentable width")
            zones.append(polygon(f"r{j}_{n}",[(right,y),(right,y+0.5),(x,y+0.5),(x,y)]))
    return raster(cells,ORIGIN),zones,("sum","count","mean","min","max","median")


def diamonds():
    cells = [(8192 if x<8 else 500) if y<8 else (1 if x<8 else 9)
             for y in range(16) for x in range(16)]
    return raster(cells,0),[polygon(f"d{w}_{h}_{k}",
              [(8-w,8),(8,8-h),(8+w,8),(8,8+h+k/4096)])
              for w,h in ((2,5),(1,3)) for k in (0,-1,1)],RANKS


def diamond_answer(key):
    _,h,k = map(int,key[1:].split("_"))
    # Multiply all four triangle areas by 2/w without changing any ranks.
    weights = [h,h,h+Fraction(k,4096),h+Fraction(k,4096)]
    def rank(p):
        return next(v for i,v in enumerate(CLASSES,1) if 100*sum(weights[:i])>=p*sum(weights))
    return dict(zip(RANKS,[rank(p) for p in (25,50,75,95,50)]+
                    [CLASSES[weights.index(f(weights))] for f in (max,min)]))


def command(binary,*args):
    return subprocess.run([binary,*args],check=True,capture_output=True,text=True,timeout=60).stdout


def execute(binary, folder, test):
    image,zones,fields = test()
    tif,skv,source = (folder/(test.__name__+ext) for ext in (".tif",".skv",".geojson"))
    tif.write_bytes(image)
    source.write_text(json.dumps(dict(type="FeatureCollection",
                      crs=dict(type="name",properties=dict(name="EPSG:3857")),features=zones)))
    command(binary,"compile",tif,"--output",skv,"--chunk-edge","256")
    command(binary,"verify-skv",skv)
    results = {}
    for path in (tif,skv):
        text = command(binary,"zonal-stats",source,path,"--stats",",".join(fields),
                       "--include","key","--format","csv","--threads","1")
        rows = list(csv.DictReader(io.StringIO(text)))
        if [r["key"] for r in rows]!=[z["properties"]["key"] for z in zones]:
            raise ValueError("Missing or reordered results")
        results[path.suffix[1:]] = {r["key"]:{f:float(r[f]) if r[f] else None for f in fields}
                                    for r in rows}
    return results

def problems(checks):
    for fmt in ("tif","skv"):
        values = checks["contact"][fmt]
        for j,metric,initial in ((0,"max",7),(1,"mean",None),(2,"median",7)):
            trace = [values[f"r{j}_{n}"][metric] for n in STEPS]
            # Do not impose a cut-off for near-edge contact. The chosen rule
            # must be monotone, with known endpoints and possible values.
            if trace[0]!=initial or trace[-1]!=8192 or not set(trace)<={initial,8192}:
                yield f"{fmt} row {j} unexpected {metric} values {trace}"
            for i,(before,after) in enumerate(zip(trace,trace[1:])):
                if before==8192 and after!=8192:
                    yield f"{fmt} {metric} falls from 8192 to {after} at steps {STEPS[i]} to {STEPS[i+1]}"
            for k in ("sum","count"):
                amounts = [values[f"r{j}_{n}"][k] for n in STEPS]
                if any(v is None or not math.isfinite(v) for v in amounts):
                    yield f"{fmt} row {j} {k} is missing or nonfinite"
                elif amounts!=sorted(amounts):
                    yield f"{fmt} row {j} {k} decreases during expansion"
        for key,row in checks["diamonds"][fmt].items():
            for field,needed in diamond_answer(key).items():
                if row[field]!=needed:
                    yield f"{fmt} {key} {field} expected {needed}, got {row[field]}"


def check(binary):
    with tempfile.TemporaryDirectory() as root:
        checks = {fn.__name__:execute(binary,Path(root),fn) for fn in (contact,diamonds)}
    return dict(binary=hashlib.sha256(binary.read_bytes()).hexdigest(),
                steps=STEPS,observed=checks,failures=list(problems(checks)))


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("binary",type=Path)
    p.add_argument("--out",type=Path,help="Also write all returned rows to a new JSON file")
    args = p.parse_args()
    try:
        log = check(args.binary.resolve())
    except subprocess.CalledProcessError as e:
        p.error(f"CLI exited {e.returncode} {e.stderr}")
    if args.out:
        with args.out.open("x") as stream:
            print(json.dumps(log,indent=2,allow_nan=False),file=stream)
    print("Skarve SHA256",log["binary"])
    for message in log["failures"]:
        print(message)
    print(len(log["failures"]),"failed checks on the two small examples")
    raise SystemExit(int(bool(log["failures"])))

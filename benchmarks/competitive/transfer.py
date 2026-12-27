"""New, unwarped WorldPop sites. Freeze bytes and references independently of timing."""
from __future__ import annotations

import argparse
from copy import deepcopy
import json
import math
from pathlib import Path
import re
import subprocess

from agreement import MANIFEST, ROOT, finite_number
from population import digest, encode, sha
from terrain import stage

SITES = {
    # City label, longitude, latitude, local UTM CRS for drawing the rings.
    "cri": ("San José", -84.09, 9.93, 32616),
    "lka": ("Kandy", 80.63, 7.29, 32644),
    "mwi": ("Lilongwe", 33.78, -13.98, 32736),
}
QUERIES = {"three": "3 km radius", "thirty": "30 km radius", "stores": "256 overlapping 3 km zones"}
CASES = tuple(f"{code}_{kind}" for code in SITES for kind in QUERIES)
URL = "https://data.worldpop.org/GIS/Population/Global_2000_2020/2020/"
SOURCES = {f"{code}_ppp_2020_UNadj.tif": URL+code.upper()+"/"+code+"_ppp_2020_UNadj.tif" for code in SITES}
CRS = "EPSG:4326"
DEFINITION = ROOT/"transfer.json"
LOCK = ROOT/"data/definitions/transfer_inputs.json"
HEADER = "WorldPop transfer inputs and references"
PROGRAM = "WorldPop transfer program and CPU assignments"
PREFIX_COSTS = "Row prefix builds and storage"


def geometry(name):
    """Project the centers, draw the same 128-segment UTM rings, return to source CRS."""
    from pyproj import Transformer
    if name not in CASES:
        raise ValueError(f"Unknown zone set {name}")
    code, kind = name.split("_")
    _, lon, lat, epsg = SITES[code]
    x, y = Transformer.from_crs(CRS, epsg, always_xy=True).transform(lon, lat)
    back = Transformer.from_crs(epsg, CRS, always_xy=True)
    radius = 30_000 if kind == "thirty" else 3_000
    side = 16 if kind == "stores" else 1
    features = []
    for row in range(side):
        for col in range(side):
            cx = x+(col-(side-1)/2)*2000
            cy = y+(row-(side-1)/2)*2000
            ring = []
            for i in range(128):
                angle = 2*math.pi*i/128
                u,v = back.transform(cx+radius*math.cos(angle),cy+radius*math.sin(angle))
                ring.append([round(u,9),round(v,9)])
            ring.append(ring[0])
            features.append(dict(type="Feature",properties=dict(zone_id=f"z{len(features):06d}"),
                                 geometry=dict(type="Polygon",coordinates=[ring])))
    return dict(type="FeatureCollection",crs=dict(type="name",properties=dict(name=CRS)),features=features)


def definition():
    jobs = {}
    for name in CASES:
        code,kind = name.split("_")
        obj = geometry(name)
        jobs[name] = dict(raster=f"{code}_ppp_2020_UNadj.tif",count=len(obj["features"]),
                          label=f"{SITES[code][0]} · {QUERIES[kind]}", stats="sum",
                          mode="batch" if kind=="stores" else "single",geojson_sha256=digest(encode(obj)))
    return dict(workloads=jobs,sources=SOURCES,sites=SITES,crs=CRS)


def inspect(path):
    import rasterio
    with rasterio.open(path) as r:
        if r.transform.b or r.transform.d or r.transform.a<=0 or r.transform.e>=0:
            raise ValueError("Expected north-up WorldPop")
        return dict(crs=str(r.crs),bands=r.count,dtype=r.dtypes[0],rows=r.height,cols=r.width,
                    blocks=list(r.block_shapes[0]),compression=r.compression.value if r.compression else "none",
                    nodata=r.nodata,resolution=list(r.res),bounds=list(r.bounds),
                    bytes=path.stat().st_size,sha256=sha(path))


def validate_grids(rasters):
    if set(rasters)!=set(SOURCES) or len({r["sha256"] for r in rasters.values()})!=len(SITES):
        raise ValueError("Missing or repeated population grid")
    for name,r in rasters.items():
        _,x,y,_ = SITES[name[:3]]
        if (set(r)!={"crs","bands","dtype","rows","cols","blocks","compression","nodata",
                     "resolution","bounds","bytes","sha256"} or
                r["crs"]!=CRS or r["bands"]!=1 or r["dtype"]!="float32" or
                not finite_number(r["nodata"]) or r["nodata"]>=0 or
                not re.fullmatch("[0-9a-f]{64}",r["sha256"]) or len(r["blocks"])!=2 or
                not all(type(v) is int and v>0 for v in (r["bytes"],r["rows"],r["cols"],*r["blocks"])) or
                not r["compression"] or len(r["resolution"])!=2 or
                any(not math.isclose(v,1/1200,rel_tol=0,abs_tol=1e-8) for v in r["resolution"])):
            raise ValueError(f"Expected a single WorldPop grid in geographic coordinates for {name}")
        left,bottom,right,top = r["bounds"]
        if not (left<x<right and bottom<y<top and
                abs((right-left)/r["resolution"][0]-r["cols"])<1e-6 and
                abs((top-bottom)/r["resolution"][1]-r["rows"])<1e-6):
            raise ValueError(f"Grid extent is inconsistent for {name}")


def manifest(rasters):
    validate_grids(rasters)
    obj = json.loads(DEFINITION.read_bytes())
    if obj["sources"]!=SOURCES or set(obj["workloads"])!=set(CASES):
        raise ValueError("Unexpected WorldPop workloads")
    data = deepcopy(MANIFEST)
    data["workloads"].update(obj["workloads"])
    for name,r in rasters.items():
        data["rasters"][name] = dict(path="inputs/"+name, **r)
    return data


def checked_manifest(receipt, *, locked=True):
    if (set(receipt)!={"rasters","spec","references"} or receipt["spec"]!=sha(DEFINITION)
            or set(receipt["references"])!=set(CASES)
            or any(not re.fullmatch("[0-9a-f]{64}",v) for v in receipt["references"].values())):
        raise ValueError("Incomplete population source or reference information")
    if locked and LOCK.read_bytes()!=encode(receipt):
        raise ValueError("WorldPop inputs or oracle differ from the untimed acquisition")
    return manifest(receipt["rasters"])


def prepare(base,report, *, locked):
    if DEFINITION.read_bytes()!=encode(definition()):
        raise ValueError("Query geometry, source or site definitions changed")
    expected = json.loads(LOCK.read_bytes())["rasters"] if locked else None
    work = base/"frozen"
    inputs = work/"inputs"
    inputs.mkdir(parents=True)
    grids = {}
    for name,url in SOURCES.items():
        path = inputs/name
        subprocess.run(["curl","--proto","=https","--proto-redir","=https","-fsSL",
                        "--retry","3","--max-time","240","-o",path,url],check=True)
        if expected and sha(path)!=expected[name]["sha256"]:
            raise ValueError(f"Source changed for {name}")
        grids[name] = inspect(path)
    if expected and grids!=expected:
        raise ValueError("Different metadata or grid")
    stage(work,base/"driver",manifest(grids),cases=CASES,vectors=geometry,grids=grids)
    (report/"transfer.json").write_bytes(encode(dict(rasters=grids,spec=sha(DEFINITION))))


def emit(base,report, *, locked):
    from runner_review import notice
    obj = json.loads((report/"transfer.json").read_bytes())
    obj["references"] = {name:sha(base/"ref"/(name+".json")) for name in CASES}
    if (report/"holdout.json").read_bytes()!=encode(checked_manifest(obj,locked=locked)):
        raise ValueError("Inconsistent source information")
    body = json.dumps(obj,sort_keys=True,separators=(",",":"),allow_nan=False)
    if len(body.encode())>3900:
        raise ValueError("Input receipt too large")
    (report/"transfer.json").write_bytes(encode(obj))
    notice(HEADER,body)


def freeze(path):
    """Accept an input-only run only if both runner receipts match exactly."""
    data = json.loads(path.read_bytes())
    if (data["conclusion"]!="success" or len(data["jobs"])!=2 or
            len({job["id"] for job in data["jobs"]})!=2 or
            any(j["conclusion"]!="success" or [n["title"] for n in j["notices"]]!=[HEADER]
                for j in data["jobs"])):
        raise ValueError("Expected two independent input-only jobs")
    a,b = [j["notices"][0]["message"] for j in data["jobs"]]
    if a!=b:
        raise ValueError("Independent acquisitions differ")
    receipt = json.loads(a)
    checked_manifest(receipt,locked=False)
    return receipt


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(dest="action",required=True)
    sub.add_parser("freeze").add_argument("receipt",type=Path)
    for action in ("prepare","emit"):
        parser = sub.add_parser(action)
        parser.add_argument("--base",type=Path,required=True)
        parser.add_argument("--report",type=Path,required=True)
        parser.add_argument("--input-only",action="store_true")
    args = p.parse_args()
    if args.action=="freeze":
        raw = encode(freeze(args.receipt))
        with LOCK.open("xb") as file:
            file.write(raw)
    else:
        (prepare if args.action=="prepare" else emit)(args.base,args.report,locked=not args.input_only)

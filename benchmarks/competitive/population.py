"""Supplementary Belgian study. Reuse the standard WorldPop construction, add locked query geometries.

This is a replication on known population datasets, never part of the unseen
holdout. Generation and timing use a private scratch tree with its own manifest.
"""
from __future__ import annotations

import argparse
from copy import deepcopy
import hashlib
import json
import math
from pathlib import Path
import re
import shutil
import sys

from agreement import MANIFEST, ROOT

RASTERS = ("worldpop_bel_100m.tif","worldpop_bel_20band.tif")
SCENARIOS = ("three","thirty","stores")
CASES = tuple(f"brussels_{n}_{zone}" for zone in SCENARIOS for n in (1,20))
DEFINITION = ROOT/"population.json"
ORIGIN = (595032.2945567411,5634012.833495388)  # EPSG:32631, 4.35 E 50.85 N
CRS = "EPSG:32631"
SEXES = ("f","m")
BRACKETS = (0,10,15,1,20,25,30,35,40,45)  # existing suite's filename order
FILES = ("bel_ppp_2020_UNadj.tif",*(f"bel_{s}_{n}_2020.tif" for s in SEXES for n in BRACKETS))


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f,"sha256").hexdigest()


def encode(obj):
    return (json.dumps(obj,sort_keys=True,allow_nan=False,indent=2)+"\n").encode()


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def geometry(zone):
    if zone not in SCENARIOS:
        raise ValueError(zone)
    radius = 30000 if zone=="thirty" else 3000
    side = 16 if zone=="stores" else 1
    features=[]
    for row in range(side):
        for col in range(side):
            cx = ORIGIN[0]+(col-(side-1)/2)*2000
            cy = ORIGIN[1]+(row-(side-1)/2)*2000
            ring = [[round(cx+radius*math.cos(2*math.pi*i/128),6),
                     round(cy+radius*math.sin(2*math.pi*i/128),6)] for i in range(128)]
            ring.append(ring[0])
            features.append(dict(type="Feature",properties=dict(zone_id=f"z{len(features):06d}"),
                                 geometry=dict(type="Polygon",coordinates=[ring])))
    return dict(type="FeatureCollection",crs=dict(type="name",properties=dict(name=CRS)),features=features)


def definition():
    jobs={}
    for name in CASES:
        _,bands,zone=name.split("_")
        data = geometry(zone)
        title = {"three":"3 km radius","thirty":"30 km radius","stores":"256 overlapping 3 km zones"}[zone]
        jobs[name]=dict(raster=RASTERS[int(bands=="20")],label=f"Brussels · {title} · {bands} band"+
                        ("s" if bands!="1" else ""),count=len(data["features"]),
                        geojson_sha256=digest(encode(data)),mode="batch" if zone=="stores" else "single",stats="sum")
    return dict(source_files=FILES,workloads=jobs)


def checked_manifest(receipt):
    """The measured file digests are part of the experiment, never guessed from older builds."""
    spec = json.loads(DEFINITION.read_bytes())
    match=lambda x: isinstance(x,str) and re.fullmatch("[0-9a-f]{64}",x)
    rasters=receipt["rasters"]
    if not (set(rasters)==set(RASTERS) and len(receipt["raw"])==len(FILES)
            and all(match(x) for x in receipt["raw"]) and len(set(receipt["raw"]))==len(FILES)):
        raise ValueError("Incomplete source identity")
    manifest = deepcopy(MANIFEST)
    for name,n in zip(RASTERS,(1,20)):
        r=rasters[name]
        if not (match(r["sha256"]) and type(r["bytes"]) is int and r["bytes"]>0):
            raise ValueError("Missing or invalid prepared raster")
        manifest["rasters"][name] = dict(path="inputs/"+name,sha256=r["sha256"],bytes=r["bytes"],bands=n,
              rows=2286,cols=2796,crs=CRS,dtype="float32",blocks=[256,256],compression="deflate",nodata=-9999.)
    manifest["workloads"].update(spec["workloads"])
    return manifest


def validate_info(parts):
    if len(parts)!=2:
        raise ValueError("Need both WorldPop rasters")
    receipt={}
    for r,k,n in zip(parts,RASTERS,(1,20)):
        fields=(r["crs"],r["width"],r["height"],r["bands"],r["dtype"],r["interleave"],r["nodata"])
        if fields!=(CRS,2796,2286,n,"float32","band",-9999.):
            raise ValueError(f"Different source grid or bands {fields}")
        if (not r["tiled"] or not r["compression"].lower().endswith("deflate")
                or not all(b==[256,256] for b in r["block_shapes"])
                or r["resolution"]!=[100.,100.] or r["bounds"]!=parts[0]["bounds"]
                or tuple(round(x,3) for x in r["bounds"])!=(467143.161,5482753.869,746743.161,5711353.869)):
            raise ValueError("Different source layout or extent")
        receipt[k]=dict(bytes=r["bytes"],sha256=r["sha256"])
    names=[Path(parts[0]["source_url"]).name,*[Path(u).name for u in parts[1]["source_urls"]]]
    if tuple(names)!=FILES:
        raise ValueError("WorldPop filenames have changed")
    return receipt


def zones(work,manifest):
    import geopandas as gpd
    import shapely as sh
    layer=work/"zones"
    layer.mkdir()
    for name in CASES:
        geo=layer/(name+".geojson")
        obj=geometry(name.split("_")[-1])
        geo.write_bytes(encode(obj))
        if sha(geo)!=manifest["workloads"][name]["geojson_sha256"]:
            raise ValueError("Zone digest changed")
        frame = gpd.GeoDataFrame.from_features(obj["features"],crs=CRS)
        if not frame.is_valid.all():
            raise ValueError("Invalid zone")
        gpkg=layer/(name+".gpkg")
        frame.to_file(gpkg,layer="zones",driver="GPKG")
        check=gpd.read_file(gpkg,layer="zones")
        if (check.crs!=frame.crs or list(check.zone_id)!=list(frame.zone_id)
                or not sh.equals_exact(check.geometry.values,frame.geometry.values,0).all()):
            raise ValueError(f"Geometry or order changed for {name}")


def stage(work,driver,manifest):
    """Give the existing readers a private manifest. The historical holdout stays unchanged."""
    driver.mkdir()
    for file in [*ROOT.glob("*.py"),ROOT/"registration.json",ROOT/"worker.R"]:
        shutil.copyfile(file,driver/file.name)
    (work/"holdout.json").write_bytes(encode(manifest))
    shutil.copyfile(work/"holdout.json",driver/"holdout.json")
    zones(work,manifest)


def prepare(base,report):
    sys.path.insert(0,str(ROOT.parent/"sota"))
    from acquire_data import acquire_worldpop
    work=base/"frozen"
    raw,inputs=base/"raw",work/"inputs"
    raw.mkdir(parents=True)
    inputs.mkdir(parents=True)
    if DEFINITION.read_bytes()!=encode(definition()):
        raise ValueError("Belgian workload specification changed")
    parts=acquire_worldpop(raw,inputs)
    receipt=dict(rasters=validate_info(parts),raw=[sha(raw/files if i==0 else raw/"agesex"/files)
                                                for i,files in enumerate(FILES)])
    manifest=checked_manifest(receipt)
    stage(work,base/"driver",manifest)
    (report/"population.json").write_bytes(encode(receipt))
    print("Belgian supplement",digest(encode(manifest)))


def emit(base,report):
    from runner_review import notice
    obj=json.loads((report/"population.json").read_bytes())
    manifest=checked_manifest(obj)
    if (report/"holdout.json").read_bytes()!=encode(manifest):
        raise ValueError("Unrecognized study manifest")
    obj["references"]={k:sha(base/"ref"/(k+".json")) for k in CASES}
    body=json.dumps(obj,sort_keys=True,separators=(",",":"))
    if len(body)>3900:
        raise ValueError("Input receipt would be truncated")
    notice("Belgian source files and answer keys",body)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("operation",choices=["prepare","emit"])
    p.add_argument("--base",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True)
    a=p.parse_args()
    (prepare if a.operation=="prepare" else emit)(a.base,a.report)

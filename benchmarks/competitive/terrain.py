"""WorldCover and Copernicus at full resolution, with two traversal orders and extra readers."""
from __future__ import annotations

import argparse
from copy import deepcopy
import json
import math
from pathlib import Path
import re
import shutil
import sys

from agreement import MANIFEST, ROOT
from population import ORIGIN, digest, encode, sha

WC, DEM = "worldcover_10m_cog.tif", "copernicus_dem_30m_utm.tif"
TILES = ("N50_00_E003_00", "N50_00_E004_00", "N50_00_E005_00", "N51_00_E004_00")
CASES = ("cover_03", "cover_10", "cover_48", "cover_h3", "dem_02", "dem_12", "dem_35", "dem_tiny")
HEADER = "WorldCover and Copernicus inputs and references"
DEFINITION = ROOT/"terrain.json"
WORLD_DIGEST = "33190aed23427fede8bcb6b99d70aa423ba718644cf2c07453cb6ce09ff08464"
COVER_CENTER = (4.5, 51.5)
GRIDS = {
    WC: dict(cols=36000,rows=36000,crs="EPSG:4326",dtype="uint8",blocks=[1024,1024],nodata=0.,
             resolution=[1/12000]*2,bounds=[3.,51.,6.,54.]),
    DEM: dict(cols=7166,rows=7555,crs="EPSG:32631",dtype="float32",blocks=[256,256],nodata=-9999.,
              resolution=[30.,30.],bounds=[499985.069,5538653.107,714965.069,5765303.107]),
}


def geometry(case):
    import h3
    from pyproj import Transformer
    if case not in CASES:
        raise ValueError(case)
    cover = case.startswith("cover_")
    crs = GRIDS[WC if cover else DEM]["crs"]
    data = dict(type="FeatureCollection",crs=dict(type="name",properties=dict(name=crs)),features=[])

    def push(key, points):
        # Quantization is part of geometry selection. No rounding inside a timed adapter.
        places = 9 if cover else 6
        ring = [[round(x,places),round(y,places)] for x,y in points]
        ring.append(ring[0])
        data["features"].append(dict(type="Feature",properties=dict(zone_id=key),
                                     geometry=dict(type="Polygon",coordinates=[ring])))

    if case == "cover_h3":
        root = h3.latlng_to_cell(COVER_CENTER[1],COVER_CENTER[0],8)
        cells = sorted(h3.grid_disk(root,20),key=lambda cell:(h3.grid_distance(root,cell),cell))
        for cell in cells[:1000]:
            push(cell, [(x,y) for y,x in h3.cell_to_boundary(cell)])
    elif case == "dem_tiny":
        for i in range(100):
            x = ORIGIN[0]+((i%10)-4.5)*2000
            y = ORIGIN[1]+((i//10)-4.5)*2000
            push(f"z{i:04d}",[(x-9,y-9),(x+9,y-9),(x+9,y+9),(x-9,y+9)])
    else:
        radius = int(case.split("_")[1])*1000
        if cover:
            to_grid = Transformer.from_crs(4326,32631,always_xy=True)
            to_lonlat = Transformer.from_crs(32631,4326,always_xy=True)
            x,y = to_grid.transform(*COVER_CENTER)
        else:
            x,y = ORIGIN
        ring = [(x+radius*math.cos(2*math.pi*i/128),y+radius*math.sin(2*math.pi*i/128)) for i in range(128)]
        push("z0000",[to_lonlat.transform(a,b) for a,b in ring] if cover else ring)
    return data


def definition():
    jobs = {}
    for case in CASES:
        cover = case.startswith("cover_")
        obj = geometry(case)
        n = len(obj["features"])
        if case == "cover_h3":
            title = "1,000 H3 cells at resolution 8"
        elif case == "dem_tiny":
            title = "100 subpixel squares"
        else:
            title = f"{int(case.split('_')[1])} km radius"
        jobs[case] = dict(raster=WC if cover else DEM,count=n,label=("WorldCover" if cover else "Elevation")+" · "+title,
                          geojson_sha256=digest(encode(obj)), mode="single" if n==1 else "batch",
                          stats="range" if cover else "standard5")
    return dict(workloads=jobs,worldcover=WORLD_DIGEST,dem_tiles=list(TILES))


def checked_manifest(receipt):
    spec = json.loads(DEFINITION.read_bytes())
    valid = lambda x:isinstance(x,str) and re.fullmatch("[0-9a-f]{64}",x)
    raw = receipt["raw"]
    if (set(receipt["rasters"]) != {WC,DEM} or set(raw) != set(TILES) or len(set(raw.values())) != 4
            or not all(map(valid,raw.values())) or spec["dem_tiles"] != list(TILES)
            or receipt["rasters"][WC] != dict(bytes=54556617,sha256=WORLD_DIGEST)
            or spec["worldcover"] != WORLD_DIGEST):
        raise ValueError("Unexpected WorldCover or DEM input identity")
    manifest = deepcopy(MANIFEST)
    for name in (WC,DEM):
        r = receipt["rasters"][name]
        if (set(r) != {"bytes","sha256"} or not valid(r["sha256"])
                or type(r["bytes"]) is not int or r["bytes"]<=0):
            raise ValueError("Invalid raster receipt")
        props = {k:v for k,v in GRIDS[name].items() if k not in ("resolution","bounds")}
        manifest["rasters"][name] = dict(**props,**r,bands=1,path="inputs/"+name,compression="deflate")
    manifest["workloads"].update(spec["workloads"])
    return manifest


def validate_info(name,meta):
    grid = GRIDS[name]
    if (meta["crs"]!=grid["crs"] or meta["width"]!=grid["cols"] or meta["height"]!=grid["rows"]
            or meta["dtype"]!=grid["dtype"] or meta["bands"]!=1 or meta["nodata"]!=grid["nodata"]
            or not meta["tiled"] or meta["block_shapes"]!=[grid["blocks"]]
            or not meta["compression"].lower().endswith("deflate")
            or any(abs(a-b)>1e-12 for a,b in zip(meta["resolution"],grid["resolution"],strict=True))
            or [round(a,3) for a in meta["bounds"]]!=grid["bounds"]):
        raise ValueError(f"{name} has a different extent, format or grid")
    return dict(sha256=meta["sha256"],bytes=meta["bytes"])


def stage(work,driver,manifest,*,cases=CASES,vectors=geometry,grids=GRIDS):
    import geopandas as gpd
    import shapely as sh
    driver.mkdir()
    for path in [*ROOT.glob("*.py"),ROOT/"registration.json",ROOT/"worker.R"]:
        shutil.copyfile(path,driver/path.name)
    (driver/"env").mkdir()
    for file in ("sources.json","gdal-linux-64.lock","r-linux-64.lock"):
        shutil.copyfile(ROOT/"env"/file,driver/"env"/file)
    (work/"holdout.json").write_bytes(encode(manifest))
    shutil.copyfile(work/"holdout.json",driver/"holdout.json")
    zones = work/"zones"
    zones.mkdir()
    for name in cases:
        data = vectors(name)
        spec = manifest["workloads"][name]
        raw = encode(data)
        if digest(raw)!=spec["geojson_sha256"]:
            raise ValueError(f"Geometry changed for {name}")
        (zones/(name+".geojson")).write_bytes(raw)
        grid = grids[spec["raster"]]
        frame = gpd.GeoDataFrame.from_features(data["features"],crs=grid["crs"])
        if (not frame.is_valid.all() or not frame.zone_id.is_unique or len(frame)!=spec["count"]
                or not sh.box(*grid["bounds"]).covers(frame.union_all().envelope)):
            raise ValueError("Geometry or extent check failed")
        frame.to_file(zones/(name+".gpkg"),layer="zones",driver="GPKG")
        # run.check_case reopens each file and checks every ID, ordinate and CRS.


def prepare(base,report):
    sys.path.insert(0,str(ROOT.parent/"sota"))
    from acquire_data import acquire_copernicus_dem, acquire_worldcover
    work = base/"frozen"
    raw,inputs = base/"raw",work/"inputs"
    raw.mkdir(parents=True)
    inputs.mkdir(parents=True)
    if DEFINITION.read_bytes()!=encode(definition()):
        raise ValueError("Different workload definitions")
    wc = acquire_worldcover(raw,inputs)
    dem = acquire_copernicus_dem(raw,inputs)
    names = [f"Copernicus_DSM_COG_10_{k}_DEM.tif" for k in TILES]
    if [Path(s).name for s in dem["source_urls"]] != names:
        raise ValueError("Different elevation sources")
    receipt = dict(rasters={WC:validate_info(WC,wc),DEM:validate_info(DEM,dem)},
                   raw={k:sha(raw/key) for k,key in zip(TILES,names,strict=True)})
    manifest = checked_manifest(receipt)
    stage(work,base/"driver",manifest)
    (report/"terrain.json").write_bytes(encode(receipt))
    print("Terrain supplement",digest(encode(manifest)))


def emit(base,report):
    from runner_review import notice
    obj = json.loads((report/"terrain.json").read_bytes())
    if (report/"holdout.json").read_bytes() != encode(checked_manifest(obj)):
        raise ValueError("Source manifest changed")
    obj["references"] = {name:sha(base/"ref"/(name+".json")) for name in CASES}
    body = json.dumps(obj,sort_keys=True,separators=(",",":"))
    if len(body.encode())>3900:
        raise ValueError("Source receipt would be truncated")
    notice(HEADER,body)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("operation",choices=["prepare","emit"])
    p.add_argument("--base",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True)
    a=p.parse_args()
    (prepare if a.operation=="prepare" else emit)(a.base,a.report)

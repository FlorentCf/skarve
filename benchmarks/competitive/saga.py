"""Area-weighted SAGA GIS SUM. Optional change of units, without resampling."""
from __future__ import annotations

import math
from pathlib import Path
import subprocess
import tempfile

import numpy as np
import pyogrio
import rasterio
from rasterio.shutil import copy as rio_copy
import shapely

OPTIONS = ("-NAMING=0 -METHOD=3 -PARALLELIZED=1 -COUNT=0 -MIN=0 -MAX=0 -RANGE=0 "
           "-SUM=1 -MEAN=0 -VAR=0 -STDDEV=0 -GINI=0").split()


def components(shapes, affine):
    """Use a signed decomposition for the linear sum. It does not work for extrema."""
    if affine.b or affine.d or affine.a <= 0 or affine.e <= 0:
        raise ValueError("Unsupported grid conversion")
    shapes = shapely.transform(shapes,lambda x: x*np.array([affine.a,affine.e])+[affine.c,affine.f])
    parts,geoms = [],[]
    for k,g in enumerate(shapes):
        for p in shapely.get_parts(g):
            parts.append((k,1))
            geoms.append(shapely.Polygon(p.exterior))
            for h in p.interiors:
                parts.append((k,-1))
                geoms.append(shapely.Polygon(h))
    return parts,geoms


def convert(raster,zones,folder):
    # SAGA's integer clipping precision depends on the coordinate units.
    # Work in a local Cartesian grid with 1024 units per pixel. Leave all
    # source samples, validity bits and cell ordering untouched via a VRT.
    values,vector = folder/"raster.vrt",folder/"vector.gpkg"
    size = 1024
    with rasterio.open(raster) as src:
        affine = src.transform
        adjusted = rasterio.Affine(size,0,0,0,-size,src.height*size)
        rio_copy(src,values,driver="VRT")
    crs = 'LOCAL_CS["Image coordinates",UNIT["subpixel",1],AXIS["x",EAST],AXIS["y",NORTH]]'
    with rasterio.open(values,"r+") as dst:
        dst.transform = adjusted
        dst.crs = rasterio.crs.CRS.from_wkt(crs)
    _,_,wkb,fields = pyogrio.raw.read(zones,columns=["zone_id"])
    parts,geoms = components(shapely.from_wkb(wkb),adjusted*(~affine))
    pyogrio.raw.write(vector,shapely.to_wkb(geoms),[np.arange(len(parts),dtype=np.int32)],["zone_id"],
                      driver="GPKG",crs=crs,geometry_type="Polygon")
    return values,vector,size**2,fields[0].tolist(),parts


def decode(path,area,ids,parts):
    meta,_,_,cols = pyogrio.raw.read(path,columns=["zone_id","G01_SUM"],read_geometry=False)
    columns = dict(zip(meta["fields"],cols,strict=True))
    keys,values = columns["zone_id"],columns["G01_SUM"]
    # Confirmed empty-zone sentinel on these nonnegative input grids.
    # Never infer this convention for a signed grid with legitimate negative sums.
    cells = [None if np.isnan(v) or v==-99999 else float(v)/area for v in values]
    if parts is None:
        return keys.tolist(),[cells],[]
    if sorted(keys) != list(range(len(parts))):
        raise ValueError("Missing or repeated signed polygon ring")
    terms = [[] for _ in ids]
    for j,value in zip(keys,cells,strict=True):
        k,sign = parts[j]
        terms[k].append(sign*(value or 0.))
    return ids,[[math.fsum(t) for t in terms]],[]


def saga_api(cfg):
    root, meter = Path(cfg["saga"]),cfg["meter"]
    libs = root/"lib/x86_64-linux-gnu"
    tools = libs/"saga"
    env = dict(PATH=f"{root}/bin:/usr/bin:/bin",LD_LIBRARY_PATH=f"{libs}:{root}/lib",
               OMP_NUM_THREADS=str(cfg["cpus"]),SAGA_TLB=str(tools),SAGA_MLB=str(tools),PROJ_NETWORK="OFF")
    if (cfg["crs"]!="EPSG:4326" or cfg["fields"]!=["sum"] or cfg["bands"]!=1
            or Path(cfg["raster"]).name not in ("pop.tif","night.tif","rwanda_pop.tif")):
        raise ValueError("Unsupported SAGA comparison")

    def run():
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            dest = folder/"result.gpkg"
            env["HOME"] = temp
            if cfg["engine"]=="saga-grid":
                values,vector,area,ids,parts = convert(cfg["raster"],cfg["zones"],folder)
            else:
                values,vector = cfg["raster"],cfg["zones"]
                with rasterio.open(values) as src:
                    area = abs(src.transform.a*src.transform.e)
                ids = parts = None
            cmd = [meter,root/"bin/saga_cmd","shapes_grid","2",f"-GRIDS={values}",f"-POLYGONS={vector}",
                   f"-RESULT={dest}",*OPTIONS]
            proc = subprocess.run(cmd,env=env,capture_output=True,check=True,timeout=170)
            code,ns,cpu,rss,logical,physical = map(int,proc.stdout.split())
            if code:
                raise RuntimeError(f"SAGA exit {code}")
            run.extra = dict(command_ms=ns/1e6,command_cpu_ms=cpu/1000,command_rss_mib=rss/1024,
                             command_logical_read=logical if logical>=0 else None,
                             command_physical_read=physical if physical>=0 else None)
            return decode(dest,area,ids,parts)
    return run

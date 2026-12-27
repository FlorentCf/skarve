"""Cell totals and physical area are different quantities. No timings."""
from __future__ import annotations

import argparse
import json
import math
import os
from pathlib import Path
import sys
import tempfile

from agreement import CASES, MANIFEST
from run import sha

# Five-point Gauss-Legendre on [0,1], used for the triangle area integral.
QUAD = ((.046910077030668, .118463442528095), (.2307653449471585, .239314335249683),
        (.5, .28444444444444444), (.7692346550528415, .239314335249683),
        (.953089922969332, .118463442528095))
PROBES = ((60,10), (70,2.5), (0,2.5), (60,1/1200))
REQUESTS = ("three","thirty","drive")


def latitude_weight(y,dy):
    """Integral of cos(latitude) per unit of planar pixel area on a full row."""
    half = math.radians(dy)/2
    return math.cos(math.radians(y)+half)*math.sin(half)/half


def triangle(p,q,r,top,dy):
    """Signed double integration via the unit square. No boundary integrals."""
    ax,ay = p
    bx,by = q[0]-ax,q[1]-ay
    cx,cy = r[0]-ax,r[1]-ay
    cross = bx*cy-by*cx
    return cross*math.fsum(wu*wv*(1-u)*math.cos(math.radians(top+dy*(ay+u*by+(1-u)*v*cy)))
                           for u,wu in QUAD for v,wv in QUAD)


def ring(coords,top,dy):
    p,*other = coords
    return abs(math.fsum(triangle(p,q,r,top,dy) for q,r in zip(other,other[1:])))


def surface(geom,top,dy):
    if geom.is_empty or geom.area==0:
        return 0.
    if geom.geom_type=="Polygon":
        return ring(geom.exterior.coords,top,dy)-math.fsum(ring(h.coords,top,dy) for h in geom.interiors)
    return math.fsum(surface(part,top,dy) for part in geom.geoms)


def reference(ds,geom):
    import numpy as np
    import shapely as sh
    from oracle import coverage
    a = ds.transform
    if a.b or a.d or a.e>=0 or a.a<=0 or ds.crs.to_epsg()!=4326 or ds.count!=1:
        raise ValueError("Need one north-up geographic band")
    pixel = sh.transform(geom, lambda xy: (xy - (a.c, a.f)) / (a.a, a.e))
    window,planar = coverage(pixel,ds.width,ds.height)
    if window is None:
        raise ValueError("Grid missed")
    image = ds.read(1,window=window,masked=True)
    keep = ~np.ma.getmaskarray(image)
    if not (np.isfinite(image.data[keep]).all() and (image.data[keep]>=0).all()):
        raise ValueError("Negative or nonfinite observation")
    weights = planar.copy()
    # Full cells have fraction one under either measure. Re-intersect each
    # boundary cell directly to avoid relying on a planar area as its value.
    partial = (planar>0)&(planar<1)
    for i,j in zip(*np.where(partial),strict=True):
        x,y = int(window.col_off+j),int(window.row_off+i)
        fragment = sh.intersection(pixel,sh.box(x,y,x+1,y+1))
        value = surface(fragment,a.f,a.e)/latitude_weight(a.f+y*a.e,a.e)
        if not -1e-10 <= value <= 1+1e-10:
            raise ValueError("Invalid spherical fraction")
        weights[i,j] = max(0.,min(1.,value))
    v = image.data[keep].astype(float)
    return dict(planar=math.fsum(planar[keep]*v),spherical=math.fsum(weights[keep]*v),
                covered=math.fsum(weights.ravel()),valid=math.fsum(weights[keep]),
                partial=int(partial.sum()),max_cell_difference=float(abs(weights-planar).max()))


def measure(image,index,polygons):
    import rasterio
    from skarve import Skarve, EngineError
    results = {}
    with Skarve() as engine,rasterio.open(image) as ds:
        engine.register_source(dict(location=str(image)),id="grid")
        engine.prepare_source(index,source="grid",tile_edge=16,boundary_source="original")
        for key,poly in polygons.items():
            observation = results[key] = dict(reference=reference(ds,poly))
            shape = poly.__geo_interface__
            plane = engine.measure_source(shape,"EPSG:4326",source="grid",statistics=["sum"])
            observation["planar"] = plane["bands"][0]["fractional_sum"]
            for method,params in (("direct",{}),("summary",dict(index=str(index)))):
                try:
                    native = engine.measure_spherical(shape,source="grid",**params)
                except EngineError as exc:
                    observation[method] = dict(reason=str(exc).replace(str(image.parent),"<input>")
                                               .replace(str(index.parent),"<scratch>")[:240])
                    continue
                observation[method] = dict(mass=native["mass"],covered=native["coveredPixelEquivalent"],
                                           valid=native["validPixelEquivalent"],
                                           summaries=native["work"]["summary_records_used"])
    return results


def control(folder,y,d):
    import geopandas as gpd
    import geohalo
    import numpy as np
    from pyproj import Geod
    import rasterio
    from shapely import box
    x = 4.
    cell = box(x,y,x+d,y+d)
    zone = box(x+.2*d,y+.1*d,x+.8*d,y+.6*d)
    image = folder/"probe.tif"
    with rasterio.open(image,"w",driver="GTiff",width=3,height=3,count=1,crs="EPSG:4326",
                       transform=rasterio.transform.from_origin(x-d,y+2*d,d,d),dtype="float32",
                       nodata=-9999,tiled=True,blockxsize=16,blockysize=16) as ds:
        ds.write(np.ones((3,3), dtype="float32"),1)
    study = measure(image,folder/"index",{"inside":zone})["inside"]
    geod = Geod(ellps="WGS84")
    areas = [abs(geod.geometry_area_perimeter(geom)[0]) for geom in (zone,cell)]
    left,bottom,right,top = zone.bounds
    spherical = zone.area/cell.area*latitude_weight(bottom,top-bottom)/latitude_weight(y,d)
    # GeoHalo exposes physical area coefficients. Divide by the coefficient of
    # the whole cell solely to compare the fraction used within that cell.
    lons = x+(np.arange(3)-.5)*d
    lats = y+(np.arange(3)-.5)*d
    shapes = gpd.GeoSeries([cell,zone],index=["whole","part"],crs="EPSG:4326")
    values = {}
    for key,flag in (("physical",True),("planar",False)):
        stencil = geohalo.Stencil.compute(lats,lons,shapes,spherical_correction=flag)
        if stencil.keys.tolist()!=["whole","part"]:
            raise ValueError("Different shape IDs")
        a,b = map(float,stencil.occupancy_matrix.sum(axis=1).A1)
        values[key] = dict(whole=a,part=b,ratio=b/a)
    return dict(south=y,step=d,plane=zone.area/cell.area,sphere=spherical,
                ellipsoid=areas[0]/areas[1],geohalo=values,skarve=study)


def main(args):
    os.environ["SKARVE_LIBRARY"] = str(args.library.resolve())
    sys.path[:0] = [str(args.bindings.resolve()),str(args.operators.resolve())]
    from shapely.geometry import shape
    result = dict(library=sha(args.library),control=[],observed={})
    for y,d in PROBES:
        with tempfile.TemporaryDirectory() as tmp:
            row = control(Path(tmp),y,d)
            result["control"].append(row)
            print(y,d,row["sphere"],row["skarve"]["direct"],flush=True)
    meta = MANIFEST["rasters"]["pop.tif"]
    image = args.work/meta["path"]
    if sha(image)!=meta["sha256"]:
        raise ValueError("Raster changed")
    polygons = {}
    for case in REQUESTS:
        path = args.work/"zones"/(case+".geojson")
        if CASES[case]["raster"]!="pop.tif" or sha(path)!=CASES[case]["geojson_sha256"]:
            raise ValueError("Zones changed")
        for feature in json.loads(path.read_bytes())["features"]:
            polygons[case+"/"+feature["properties"]["zone_id"]] = shape(feature["geometry"])
    if len(polygons)!=sum(CASES[k]["count"] for k in REQUESTS):
        raise ValueError("Incomplete controls")
    with tempfile.TemporaryDirectory() as tmp:
        result["observed"] = measure(image,Path(tmp)/"index",polygons)
    content = json.dumps(result,indent=2,allow_nan=False)+"\n"
    with args.output.open("x") as stream:
        stream.write(content)


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("work","output","operators","library","bindings"):
        p.add_argument("--"+key,type=Path,required=True)
    main(p.parse_args())

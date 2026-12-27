"""Independent area models for the same 20 observed grids and 15 zones."""
from __future__ import annotations

import hashlib
import json
import math

from agreement import CASES, MANIFEST
from area_rules import surface

# All models use the same coordinates and values. The physical units of
# averaging weights cancel after division by their sum.
RADIUS = 6_371_000
MODELS = ("plane","lonlat_sphere","whole_cells","ease_north","great_circles")


def load(work):
    import numpy as np
    import rasterio
    from shapely.geometry import shape
    task = CASES["weather"]
    raster = MANIFEST["rasters"][task["raster"]]
    image = work/raster["path"]
    features = work/"zones/weather.geojson"
    for path,expected in [(image,raster["sha256"]),(features,task["geojson_sha256"])]:
        if hashlib.sha256(path.read_bytes()).hexdigest()!=expected:
            raise ValueError("Weather input changed")
    polygons = {f["properties"]["zone_id"]:shape(f["geometry"])
                for f in json.loads(features.read_bytes())["features"]}
    with rasterio.open(image) as reader:
        values = reader.read(masked=True)
        a = reader.transform
        if (reader.crs.to_epsg()!=4326 or (a.a,a.b,a.c,a.d,a.e,a.f)!=(2.5,0,-161.25,0,-2.5,76.25)
                or np.ma.getmaskarray(values).any() or not np.isfinite(values.data).all()
                or values.min()<0 or values.shape!=(20,25,53) or len(polygons)!=15):
            raise ValueError("Unexpected grid or masks")
    return values.data.astype(float), a, polygons


def geodesic_area(geod,shape):
    if shape.is_empty or shape.area==0:
        return 0.
    if shape.geom_type=="Polygon":
        def magnitude(ring):
            return abs(geod.polygon_area_perimeter(*ring.xy)[0])
        return magnitude(shape.exterior)-math.fsum(magnitude(hole) for hole in shape.interiors)
    return math.fsum(geodesic_area(geod,part) for part in shape.geoms)


def area_coefficients(a,polygon):
    from pyproj import Geod, Proj, Transformer
    from shapely import box,transform
    from shapely.geometry import Polygon
    geod = Geod(a=RADIUS,b=RADIUS)
    center = polygon.centroid
    chart = Proj(proj="gnom",R=RADIUS,lon_0=center.x,lat_0=center.y)
    equal = Transformer.from_crs(4326,6931,always_xy=True).transform

    def gn(shape):
        return transform(shape,chart,interleaved=False)

    def back(shape):
        return transform(shape,lambda x,y:chart(x,y,inverse=True),interleaved=False)

    def ease(shape):
        return transform(shape,equal,interleaved=False)

    if not isinstance(polygon,Polygon):
        raise ValueError("Expected single weather polygons")
    spherical,ease_zone = gn(polygon),ease(polygon)
    # Pad the coarse candidates by two cells for curved edges. Closure below
    # verifies completeness against the whole zone for each geometry.
    x0,y0,x1,y1 = polygon.bounds
    left,top = ~a*(x0,y1)
    right,bottom = ~a*(x1,y0)
    weights = {k:{} for k in MODELS}
    for i in range(max(0,math.floor(top)-2),min(25,math.ceil(bottom)+2)):
        for j in range(max(0,math.floor(left)-2),min(53,math.ceil(right)+2)):
            square = box(*(a*(j,i+1)),*(a*(j+1,i)))
            region = polygon.intersection(square)
            whole = surface(square,0,1)
            parts = (region.area,surface(region,0,1),region.area/square.area*whole,
                     ease_zone.intersection(ease(square)).area,
                     geodesic_area(geod,back(spherical.intersection(gn(square)))))
            for method,mass in zip(MODELS,parts,strict=True):
                if not math.isfinite(mass) or mass<0:
                    raise ValueError("Invalid area in "+method)
                if mass>0:
                    weights[method][i,j]=mass
    targets = dict(plane=polygon.area,lonlat_sphere=surface(polygon,0,1),
                   ease_north=ease_zone.area,great_circles=geodesic_area(geod,polygon))
    # Whole-cell correction approximates each partial area. It need not close.
    closure = {k:math.fsum(weights[k].values())/v-1 for k,v in targets.items()}
    if max(map(abs,closure.values()))>1e-10:
        raise ValueError(f"Area differs from the original polygon: {closure}")
    return weights,closure


def reference(values,a,polygons):
    results = {k:{} for k in MODELS}
    closure = {}
    for key,poly in polygons.items():
        areas,closure[key] = area_coefficients(a,poly)
        for k,weights in areas.items():
            total = math.fsum(weights.values())
            results[k][key] = [math.fsum(float(band[cell])*mass for cell,mass in weights.items())/total
                               for band in values]
    return dict(models=results,closure=closure)


def diagnostic(actual,models):
    names = list(models["plane"])
    if list(actual)!=names or any(len(row)!=20 for row in actual.values()):
        raise ValueError("Different weather regions, order or bands")
    result = {}
    for model,ref in models.items():
        errors = [(abs(float(value)-expect),name,band) for name in names
                  for band,(value,expect) in enumerate(zip(actual[name],ref[name],strict=True),1)]
        if len(errors)!=300 or any(not math.isfinite(e[0]) for e in errors):
            raise ValueError("Incomplete or nonfinite weather table")
        worst = max(errors)
        result[model] = dict(max_k=worst[0],zone=worst[1],band=worst[2],
                             mae_k=math.fsum(e[0] for e in errors)/len(errors))
    return result

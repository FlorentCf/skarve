"""Does an extra component entirely on NoData alter GDAL's fractional result?"""
import argparse
import json
from pathlib import Path
import tempfile

from definitions import gdal_raw


def collection():
    def ring(x,y,r,t):
        return [[x,y],[r,y],[r,t],[x,t],[x,y]]

    rows,expected = [],{}
    for k in (0,10,15,16,17,18,19,20,24,28,30):
        d = 2**-k if k else 0
        actual = dict(sum=7+8192*d,count=1+d,mean=(7+8192*d)/(1+d),min=7,max=8192 if d else 7)
        for extra in (False,True):
            # Always a MultiPolygon. Only the envelope differs over the valid data.
            tag = f"edge_{k}" if not extra else f"padded_{k}"
            polys = [[ring(0,0,1+d,1)]]
            if extra:
                polys.append([ring(3.25,.25,3.75,.75)])
            rows.append(dict(type="Feature",properties=dict(zone_id=tag),
                             geometry=dict(type="MultiPolygon",coordinates=polys)))
            expected[tag] = actual
    return dict(type="FeatureCollection",features=rows),expected


def observe(folder):
    import numpy as np
    import rasterio
    from osgeo import gdal, ogr
    gdal.UseExceptions()
    ogr.UseExceptions()
    shapes,expected = collection()
    path, zones = folder/"probe.tif",folder/"zones.geojson"
    with rasterio.open(path,"w",driver="GTiff",dtype="int16",width=4,height=1,count=1,
                       crs="EPSG:4326",transform=rasterio.transform.from_origin(0,1,1,1),
                       nodata=-9999) as dst:
        dst.write(np.array([[7,8192,-9999,-9999]],dtype="int16"),1)
    zones.write_text(json.dumps(shapes))
    with gdal.OpenEx(str(zones),gdal.OF_VECTOR) as source:
        for i,feature in enumerate(source.GetLayer(0)):
            ring = feature.GetGeometryRef().GetGeometryRef(0).GetGeometryRef(0)
            if ring.GetX(1)!=shapes["features"][i]["geometry"]["coordinates"][0][0][1][0]:
                raise ValueError("Geometry changed on read")
    results = {m:gdal_raw(gdal,path,zones,m) for m in ("feature","raster")}
    for m,answers in results.items():
        if set(answers)!=set(expected):
            raise ValueError("Incomplete result")
        print(m,[key for key,v in answers.items() if v!=expected[key]])
    return dict(gdal=gdal.VersionInfo("RELEASE_NAME"),geos=[ogr.GetGEOSVersionMajor(),
                ogr.GetGEOSVersionMinor(),ogr.GetGEOSVersionMicro()],expected=expected,**results)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--output",type=Path,required=True)
    args=p.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        result=observe(Path(tmp))
    with args.output.open("x") as out:
        json.dump(result,out,indent=2,allow_nan=False)
        out.write("\n")

"""Untimed full-resolution probe of Cogzilla polygon results with and without splitting."""
from __future__ import annotations

import argparse
from importlib.metadata import version
import json
import math
from pathlib import Path
import tempfile

from cogzilla_parts import EDGE, api, partition, window
from terrain import geometry
from worker import cogzilla_api


def run(folder, shape, grid, width, height, region):
    import geopandas as gpd
    import numpy as np
    import rasterio
    # All samples equal one, so even a resampled grid has the same mean and extrema.
    # No external files or existing raster summaries supply the expected count.
    file,vector=folder/"whole.tif",folder/"zones.gpkg"
    with rasterio.open(file,"w",driver="GTiff",dtype="uint8",count=1,width=width,height=height,
                       transform=grid,crs="EPSG:4326",nodata=0,tiled=True,
                       blockxsize=1024,blockysize=1024,compress="deflate") as ds:
        tile=np.ones((1024,1024),dtype="uint8")
        for _,w in ds.block_windows(1):
            ds.write(tile[:int(w.height),:int(w.width)],1,window=w)
    gpd.GeoDataFrame({"zone_id":["z0000"]},geometry=[shape],crs="EPSG:4326").to_file(vector,layer="zones")
    config=dict(raster=str(file),zones=str(vector),fields=["count","min","max"],
                boundary="warm-files",bands=1,cache_mib=128)
    expected=shape.area/(-grid.a*grid.e)
    x,y,a,b=window(shape.bounds,grid)
    m,n=min(width,a)-max(0,x),min(height,b)-max(0,y)
    if m<n:
        raise ValueError("This probe assumes the longer axis is horizontal")
    cols=min(4096,m)
    rows=math.ceil(n*cols/m)
    predicted=expected*(cols*rows)/(m*n)
    values={}
    for name,method in [("single",cogzilla_api),("partitioned",api)]:
        ids,result,_=method(config)()
        if ids!=["z0000"] or result[1:]!=[[1.],[1.]]:
            raise ValueError(f"Unexpected attributes in {region}")
        values[name]=result[0][0]
    if (not math.isclose(predicted,values["single"],rel_tol=1e-10)
            or not math.isclose(expected,values["partitioned"],rel_tol=1e-10)):
        raise ValueError((expected,predicted,values))
    return dict(name=region,grid=[width,height],window=[m,n],capped=[cols,rows],expected=expected,
                prediction=predicted,parts=len(list(partition(shape,grid))),observed=values)


def probe():
    from rasterio.transform import from_origin
    import shapely
    # A power-of-two resolution for the three synthetic threshold experiments.
    results=[]
    for w in (4096,4097,8200):
        grid=from_origin(4,52,1/16384,1/16384)
        shape=shapely.box(*(grid @ (0,64)),*(grid @ (w,0)))
        with tempfile.TemporaryDirectory() as tmp:
            results.append(run(Path(tmp),shape,grid,w,64,f"rectangle-{w}"))
    ring=shapely.geometry.shape(geometry("cover_48")["features"][0]["geometry"])
    grid=from_origin(3,54,1/12000,1/12000)
    with tempfile.TemporaryDirectory() as tmp:
        results.append(run(Path(tmp),ring,grid,36000,36000,"cover_48-on-constant-field"))
    return dict(cogzilla=version("cogzilla"),edge=EDGE,cases=results)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--out",type=Path,required=True)
    parsed=p.parse_args()
    parsed.out.write_text(json.dumps(probe(),indent=2,sort_keys=True,allow_nan=False)+"\n")

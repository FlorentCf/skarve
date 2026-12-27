"""An ordinary table call with the complete decoded raster and vector already in memory."""
from __future__ import annotations

import json
import os
import sys

from run import worker_cpus
from worker import exact_api, extract_columns, gdal_api, kept_open, once, peak_mib, terrio_api


def gdal_memory(cfg):
    """Use MEM for both inputs. Also try exactextract's NumPy source on the GDAL arrays."""
    from osgeo import gdal
    gdal.UseExceptions()
    zones = gdal.VectorTranslate("",cfg["zones"],format="MEM")
    image = gdal.Translate("",cfg["raster"],format="MEM")
    if image.GetFileList() or zones.GetFileList():
        raise ValueError("File-backed GDAL dataset")
    if cfg["engine"].endswith("-array"):
        from exactextract.raster import NumPyRasterSource
        x,dx,a,y,b,dy = image.GetGeoTransform()
        if a or b or dx<=0 or dy>=0:
            raise ValueError("Expected north-up")
        bounds = (x,y+dy*image.RasterYSize,x+dx*image.RasterXSize,y)
        rasters=[]
        for i in range(1,cfg["bands"]+1):
            band = image.GetRasterBand(i)
            pixels = band.ReadAsArray()
            rasters.append(NumPyRasterSource(pixels,*bounds,srs_wkt=image.GetProjection(),
                           nodata=typed_nodata(band.GetNoDataValue(),pixels.dtype.kind),
                           name=f"band_{i}" if cfg["bands"]>1 else None))
        image = rasters
    adapter = exact_api if cfg["engine"].startswith("exact-") else gdal_api
    return adapter(dict(cfg,raster=image,zones=zones))


def typed_nodata(value, kind):
    """GDAL may expose integer sentinels as doubles. Preserve their exact value."""
    if kind in ("i","u") and value is not None:
        if int(value)!=value:
            raise ValueError("Invalid integer NoData")
        return int(value)
    return value


def same_grid(image, shape, transform):
    """Allow constructor round-off smaller than 1e-10 pixels at all four corners."""
    import math
    expected=transform.to_gdal()
    actual=tuple(image.transform)
    if image.shape!=shape or len(actual)!=6 or actual[2]!=0. or actual[4]!=0.:
        return False
    for axis,step,n in ((0,1,shape[-1]),(3,5,shape[-2])):
        for i in (0,n):
            left=actual[axis]+i*actual[step]
            right=expected[axis]+i*expected[step]
            if not math.isclose(left,right,rel_tol=0.,abs_tol=1e-10*abs(expected[step])):
                return False
    return True


def load_raster(path):
    import rasterio
    with rasterio.open(path) as src:
        data = src.read()
        if any(b!=src.nodata for b in src.nodatavals):
            raise ValueError("Mixed NoData")
        if not (src.read_masks().astype(bool)==(data!=src.nodata)).all():
            raise ValueError("Array and GDAL masks disagree")
        return data, src.nodata, src.transform, src.crs.to_string()


def xarray_memory(cfg):
    import numpy as np
    import rioxarray
    with rioxarray.open_rasterio(cfg["raster"],masked=True) as src:
        data = src.load()
    if not isinstance(data.data,np.ndarray):
        raise ValueError("Deferred raster")
    return data if cfg["bands"]>1 else data.squeeze("band",drop=True)


def skarve_data(cfg):
    import skarve
    import pyogrio
    engine = cfg["engine"]
    bands, fields = cfg["bands"],cfg["fields"]
    if engine=="skarve-array-frame":
        import geopandas as gpd
        zones = gpd.read_file(cfg["zones"])
    else:
        zones = pyogrio.read_arrow(cfg["zones"],columns=["zone_id"])[1]
    settings = dict(threads=cfg["cpus"],output="records",include=["zone_id"])
    if engine=="skarve-array-xr":
        data = xarray_memory(cfg)
    else:
        data,nodata,transform,crs = load_raster(cfg["raster"])
        if bands==1:
            data=data[0]
        settings.update(transform=transform,raster_crs=crs,nodata=nodata)
    keys = [f"band_{i+1}_{s}" if bands>1 else s for i in range(bands) for s in fields]
    def run():
        table = skarve.zonal_stats(zones,data,fields,**settings)
        return *extract_columns(table,keys),[]
    return run


def identity(coords, expected):
    import shapely
    if len(coords)!=len(expected) or not shapely.equals_exact(coords,expected,0).all():
        raise ValueError("Result is missing or has reordered geometries")


def xarray_data(cfg):
    import numpy as np
    import geopandas as gpd
    import shapely

    data = xarray_memory(cfg)
    df = gpd.read_file(cfg["zones"])
    ids = df.zone_id.tolist()
    shapes = df.geometry.to_numpy()
    if len(set(shapely.to_wkb(shapes)))!=len(ids):
        raise ValueError("Geometry cannot identify a unique row")
    engine = cfg["engine"]
    strategy = engine.split("-")[1]+"-sequential"
    if engine.startswith("rasterix"):
        from rasterix.rasterize.exact import coverage
        geom = df[["geometry"]]
        values = data.values
        if data.ndim!=2 or cfg["fields"]!=["sum"]:
            raise ValueError("Only one-band sums for this adapter")
        def rasterix_run():
            arr = coverage(data,geom,strategy=strategy)
            identity(arr.geometry.values,shapes)
            weights = arr.transpose("geometry","y","x").data
            row,y,x = weights.coords
            v = values[y,x]
            support = np.where(np.isnan(v),0.,v)
            totals = np.bincount(row,weights=weights.data*support,minlength=len(ids))
            return ids,[totals.tolist()],[]
        return rasterix_run
    import xvec
    def run():
        arr = data.xvec.zonal_stats(df.geometry,"x","y",stats=cfg["fields"],method="exactextract",
                                   index=False,n_jobs=cfg["cpus"],strategy=strategy)
        identity(arr.geometry.values,shapes)
        if list(arr.zonal_statistics.values)!=cfg["fields"]:
            raise ValueError("Wrong statistics")
        if cfg["bands"]>1:
            if list(arr.band.values)!=list(range(1,cfg["bands"]+1)):
                raise ValueError("Bands are not in input order")
            arr = arr.transpose("band","zonal_statistics","geometry")
        else:
            arr = arr.transpose("zonal_statistics","geometry")
        values = arr.values.reshape((-1,len(ids)))
        return ids,values.tolist(),[]
    return run


def build(cfg):
    engine=cfg["engine"]
    if engine.startswith("skarve"):
        return skarve_data(cfg)
    if engine.startswith(("exact-","gdal-")):
        return gdal_memory(cfg)
    if engine.startswith(("xvec-","rasterix-")):
        return xarray_data(cfg)
    data,nodata,transform,crs = load_raster(cfg["raster"])
    if engine=="terrio":
        import terrio as te
        image = te.Raster.from_array(data, transform.to_gdal(),crs,nodata)
        zones = te.open_vector(cfg["zones"]).layers[0]
        if not same_grid(image,data.shape,transform):
            raise ValueError("Incorrect Terrio array grid")
        return terrio_api(dict(cfg,raster=image,zones=zones))
    import coverage_trials
    import numpy as np
    import pyogrio.raw
    import shapely
    from sparse_trials import polygons
    _,_,wkb,values = pyogrio.raw.read(cfg["zones"],columns=["zone_id"])
    ids = values[0].tolist()
    xy = polygons(shapely.from_wkb(wkb),transform)
    samples = np.ascontiguousarray(data[0],dtype=np.float64)
    samples[samples==nodata]=0
    def run():
        return ids,[coverage_trials.sums(engine,samples,*xy,cfg["cpus"])],[]
    return run


def start(config):
    function = None
    for _ in sys.stdin:
        try:
            if function is None:
                function = build(config)
                if kept_open(config)!=0:
                    raise ValueError("File still open after decoding")
                initial = peak_mib()
            reply = once(function)
            reply.update(open_inputs_after=kept_open(config),setup_rss_mib=initial,assigned_cpus=config["assigned_cpus"],
                         pandas_loaded="pandas" in sys.modules,numpy_loaded="numpy" in sys.modules,
                         observed_cpus=worker_cpus(os.getpid()))
            print(json.dumps(reply,allow_nan=False,separators=(",",":")),flush=True)
        except Exception as e:
            print(json.dumps(dict(ok=False,error=f"{type(e).__name__} {e}")),flush=True)


if __name__=="__main__":
    start(json.loads(sys.argv[1]))

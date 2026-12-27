"""Materialize all four sums, keeping only the geometry plan between different files."""
from __future__ import annotations

import math
import time

from grid_reference import FIELDS
from worker import extract_columns


def run_series(make,paths):
    """The first clock includes geometry setup. Final output assembly is on the outer clock."""
    start = time.perf_counter_ns()
    summarize = make()
    ids = None
    cols,times = [],[]
    for path in paths:
        keys,column = summarize(path)
        if ids is None:
            ids = keys
        if not ids or keys!=ids or len(column)!=len(ids):
            raise ValueError("Missing or reordered arrivals")
        cols.append(column)
        times.append((time.perf_counter_ns()-start)*1e-6)
    return ids,cols,times[:-1]


def skarve_api(cfg):
    import skarve
    if cfg["boundary"]=="arrivals":
        import pyogrio
    opts = dict(threads=cfg["cpus"],include=["zone_id"],output="records")

    def batch():
        rows = skarve.zonal_stats(cfg["zones"],dict(zip(FIELDS,cfg["grid_files"])),["sum"],**opts)
        return *extract_columns(rows,[k+"_sum" for k in FIELDS]),[]

    def prepare():
        table = pyogrio.read_arrow(cfg["zones"],columns=["zone_id"])[1]
        def one(path):
            rows = skarve.zonal_stats(table,path,["sum"],**opts)
            ids,(values,) = extract_columns(rows,["sum"])
            return ids,values
        return one
    return batch,prepare


def terrio_api(cfg):
    import terrio as te
    opts = dict(stats=["sum"],fractional=True)

    def batch():
        cols = te.zonal_stats(cfg["zones"],cfg["grid_files"],bands=[1],**opts).columns()
        return cols["zone_id"],[cols[f"raster{i}_b1_sum"] for i in range(1,len(FIELDS)+1)],[]

    def prepare():
        layer = te.open_vector(cfg["zones"]).layers[0]
        if cfg["engine"]=="terrio":
            def one(path):
                cols = te.zonal_stats(layer,path,bands=[1],**opts).columns()
                return cols["zone_id"],cols["raster1_b1_sum"]
            return one

        ids = layer.columns()["zone_id"]
        reducer = signature = None
        def reduce(path):
            nonlocal reducer, signature
            im = te.open_raster(path,lazy=True)
            key = (im.shape,im.crs,im.transform)
            if reducer is None:
                signature = key
                reducer = te.ZonalReducer(layer,im.shape[2],im.shape[1],im.transform,im.crs,
                                          strip_rows=512,**opts)
            if signature!=key or reducer.feature_count!=len(ids):
                raise ValueError("Grid or zones changed")
            stream = reducer.stream(im.nodata)
            for i,window in enumerate(reducer.windows()):
                stream.add(i,im.read(1,window=window))
            result = stream.finish()["sum"].tolist()
            return ids,[None if math.isnan(x) else x for x in result]
        return reduce
    return batch if cfg["engine"]=="terrio" else None,prepare


def sparse_api(cfg):
    from operators import apply, imports, prepare
    import rasterio
    imports(cfg["engine"])
    def setup():
        cache = None
        def one(path):
            nonlocal cache
            with rasterio.open(path) as src:
                if cache is None:
                    cache = prepare(cfg,src)
                ids,(values,),_ = apply(cache,src,cfg["engine"])
                return ids,values
        return one
    return None,setup


def exact_api(cfg):
    from osgeo import gdal, ogr
    import exactextract
    gdal.UseExceptions()
    ogr.UseExceptions()
    opts = dict(include_cols=["zone_id"],strategy=cfg["engine"].split("-")[1]+"-sequential")

    def result(raster,vector,names):
        rows = exactextract.exact_extract(raster,vector,["sum"],**opts)
        return extract_columns([r["properties"] for r in rows],names)

    def batch():
        return *result(cfg["grid_files"],cfg["zones"],[k+"_sum" for k in FIELDS]),[]

    def prepare():
        zones = gdal.VectorTranslate("",cfg["zones"],format="MEM")
        def one(path):
            ids,(col,) = result(path,zones,["sum"])
            return ids,col
        return one
    return batch,prepare


def gdal_api(cfg):
    import numpy as np
    from osgeo import gdal
    gdal.UseExceptions()
    opts = dict(output="",output_format="MEM",stat=["sum"],include_field=["zone_id"],
                pixels="fractional",strategy=cfg["engine"].split("-")[1])
    def result(raster,vector,names):
        with gdal.Run("raster","zonal-stats",input=raster,zones=vector,**opts) as operation:
            table = operation.Output()
            layer = table.GetLayer(0)
            stream = layer.GetArrowStreamAsNumPy(options=["INCLUDE_FID=NO","INCLUDE_GEOMETRY=NO"])
            ids,cols = [],[[] for _ in names]
            for batch in stream:
                ids.extend(batch["zone_id"].astype(str).tolist())
                for column,key in zip(cols,names):
                    column.extend(np.ma.asarray(batch[key]).tolist())
            del stream,layer,table
        return ids,cols

    def batch():
        with gdal.BuildVRT("",cfg["grid_files"],separate=True) as image:
            return *result(image,cfg["zones"],[f"sum_band_{i}" for i in range(1,len(FIELDS)+1)]),[]

    def prepare():
        zones = gdal.VectorTranslate("",cfg["zones"],format="MEM")
        def one(path):
            ids,(col,) = result(path,zones,["sum"])
            return ids,col
        return one
    return batch,prepare


def api(cfg):
    adapters = {"skarve":skarve_api,"exact":exact_api,"gdal":gdal_api,"terrio":terrio_api,
                "geohalo":sparse_api,"extractrs":sparse_api}
    batch,prepare = adapters[cfg["engine"].split("-")[0]](cfg)
    if cfg["boundary"]=="bundle" and batch is not None:
        return batch
    return lambda:run_series(prepare,cfg["grid_files"])

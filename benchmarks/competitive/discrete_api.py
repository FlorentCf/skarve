"""Separate discrete and hybrid adapters. None is a fractional performance comparator."""
from __future__ import annotations

import json
import math
import os
from pathlib import Path


def remap(ids,keys,sums,require_all=True):
    """Align the returned label values, including explicit nulls for empty zones."""
    result = [None]*len(ids)
    seen = set()
    for key,value in zip(keys,sums,strict=True):
        if key==0:
            continue
        if key in seen or int(key)!=key or not 1<=key<=len(ids):
            raise ValueError(f"Unknown or duplicate zone label {key}")
        seen.add(key)
        result[int(key)-1] = None if value is None or math.isnan(float(value)) else float(value)
    if require_all and len(seen)!=len(ids):
        raise ValueError("Incomplete label table")
    return ids,[result],[]


def mask_api(cfg):
    import numpy as np
    import pyogrio
    import rasterio.mask
    if cfg["engine"]=="rasterstats":
        import rasterstats
    touch = cfg["rule"]=="touch"

    def run():
        polygons = pyogrio.read_dataframe(cfg["zones"],columns=["zone_id"])
        if cfg["engine"]=="rasterstats":
            rows = rasterstats.zonal_stats(polygons,cfg["raster"],stats=["sum"],all_touched=touch,geojson_out=True)
            return [r["properties"]["zone_id"] for r in rows],[[r["properties"]["sum"] for r in rows]],[]
        sums = []
        with rasterio.open(cfg["raster"]) as src:
            for g in polygons.geometry:
                data,_ = rasterio.mask.mask(src,[g],indexes=1,crop=True,filled=False,all_touched=touch)
                x = data.sum(dtype=np.float64)
                sums.append(None if np.ma.is_masked(x) else float(x))
        return polygons.zone_id.tolist(),[sums],[]
    return run


def sedona_api(cfg):
    import sedonadb
    import geoarrow.pyarrow
    session = sedonadb.connect()

    def run():
        image = session.sql("SELECT RS_FromPath($1) AS rast",params=(cfg["raster"],)).to_arrow_table()
        session.create_data_frame(image).to_view("image",overwrite=True)
        session.read_pyogrio(cfg["zones"]).to_view("z",overwrite=True)
        flag = "true" if cfg["rule"]=="touch" else "false"
        query = (f"SELECT zone_id,RS_ZonalStats(rast,geom,1,'sum',{flag},true) AS total "
                 "FROM z CROSS JOIN image")
        table = session.sql(query).to_arrow_table()
        session.drop_view("z")
        session.drop_view("image")
        return table.column(0).to_pylist(),[table.column(1).to_pylist()],[]
    return run


def duck_raster(cfg):
    import duckdb
    db = duckdb.connect(config={"threads":cfg["cpus"]})
    db.execute("LOAD spatial")
    db.execute("LOAD raster")

    def run():
        query = "SELECT zone_id, (RT_Stats(?,0,geom)).sum FROM ST_Read(?)"
        pairs = db.execute(query,[cfg["raster"],cfg["zones"]]).fetchall()
        return [r[0] for r in pairs],[[r[1] for r in pairs]],[]
    return run


def qgis_api(cfg):
    from qgis.core import QgsApplication,Qgis,QgsRasterLayer,QgsVectorLayer
    from qgis.analysis import QgsZonalStatistics
    QgsApplication.setPrefixPath(os.environ.get("QGIS_PREFIX_PATH","/usr"),True)
    app = QgsApplication([],False)
    app.initQgis()

    def run():
        grid = QgsRasterLayer(cfg["raster"],"grid")
        shapes = QgsVectorLayer(cfg["zones"],"zones","ogr")
        if not (grid.isValid() and shapes.isValid()):
            raise ValueError("Cannot load grid or polygons")
        provider = grid.dataProvider()
        dx,dy = grid.rasterUnitsPerPixelX(),grid.rasterUnitsPerPixelY()
        ids,sums = [],[]
        for feature in shapes.getFeatures():
            row = QgsZonalStatistics.calculateStatistics(provider,feature.geometry(),dx,dy,1,Qgis.ZonalStatistic.Sum)
            ids.append(feature["zone_id"])
            key = Qgis.ZonalStatistic.Sum
            sums.append(row.get(int(getattr(key,"value",key))))
        return ids,[sums],[]
    run.app = app
    return run


def labels_api(cfg):
    import numpy as np
    import rasterio
    engine = cfg["engine"]
    if engine=="numpy-rasterize":
        import geopandas
        import rasterio.features
        import pyogrio
        from labels import rasterize
    elif engine=="duck-group":
        import duckdb
        import pyarrow as pa
        db = duckdb.connect(config={"threads":cfg["cpus"]})
    elif engine!="numpy-label":
        import xarray as xr
        if engine=="xrspatial":
            import xrspatial as xs
        else:
            import flox.xarray as fx
            if engine=="dask-flox":
                import dask
                import rioxarray
    direct = engine=="numpy-rasterize"

    def run():
        if not direct:
            ids = json.loads(Path(cfg["labels"]).with_suffix(".json").read_bytes())
        if engine=="dask-flox":
            layers = []
            try:
                opts = dict(chunks={"x":512,"y":512},cache=False)
                layers = [rioxarray.open_rasterio(cfg[k],**opts) for k in ("raster","labels")]
                data,labels = [layer.squeeze("band",drop=True) for layer in layers]
                values = data.astype("float64").where(data!=data.rio.nodata,0)
                bins = np.arange(len(ids)+1)
                result = fx.xarray_reduce(values,labels.rename("label"),func="sum",expected_groups=bins,
                                          method="map-reduce",fill_value=0,skipna=False)
                result = result.compute(scheduler="threads",num_workers=cfg["cpus"])
                return remap(ids,result.coords["label"].values,result.values)
            finally:
                for layer in layers:
                    layer.close()
        with rasterio.open(cfg["raster"]) as src:
            if direct:
                ids,z = rasterize(cfg["zones"],src.shape,src.transform)
            else:
                with rasterio.open(cfg["labels"]) as areas:
                    if areas.transform!=src.transform or areas.shape!=src.shape:
                        raise ValueError("Label grid changed")
                    z = areas.read(1)
            # Zero contribution for NoData is valid for this SUM only.
            values = src.read(1,masked=True).filled(0)
        if engine in ("numpy-rasterize","numpy-label"):
            sums = np.bincount(z.ravel(),weights=values.ravel(),minlength=len(ids)+1)
            return ids,[sums[1:].tolist()],[]
        if engine=="duck-group":
            cells = pa.table(dict(label=z.ravel(),sample=values.ravel()))
            db.register("cells",cells)
            try:
                rows = db.execute("SELECT label,sum(sample::DOUBLE) FROM cells GROUP BY label").fetchall()
            finally:
                db.unregister("cells")
            return remap(ids,[r[0] for r in rows],[r[1] for r in rows])
        zones = xr.DataArray(z,dims=["y","x"],name="label")
        data = xr.DataArray(values.astype("float64"),dims=zones.dims)
        if engine=="xrspatial":
            result = xs.zonal_stats(zones,data,stats_funcs=["sum"])
            return remap(ids,result["zone"],result["sum"])
        if engine=="flox":
            result = fx.xarray_reduce(data,zones,func="sum",expected_groups=np.arange(len(ids)+1),
                                      fill_value=0,skipna=False)
            return remap(ids,result.coords["label"].values,result.values)
        raise ValueError(engine)
    return run


def setup(cfg):
    key = cfg["engine"]
    if key.startswith("gdal-"):
        from worker import gdal_api
        return gdal_api(cfg)
    if key=="terrio-center":
        from worker import terrio_api
        return terrio_api(cfg)
    if key in ("rasterstats","rasterio"):
        return mask_api(cfg)
    if key=="sedonadb":
        return sedona_api(cfg)
    if key=="duck-raster":
        return duck_raster(cfg)
    if key in ("qgis","qgis4"):
        return qgis_api(cfg)
    if key in ("grass-label","whitebox-label"):
        from label_commands import label_command
        return label_command(cfg)
    return labels_api(cfg)

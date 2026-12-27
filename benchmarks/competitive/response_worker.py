"""Materialize successive sums on one open reader, including time to first answer."""
from __future__ import annotations

from contextlib import contextmanager, ExitStack
import json
import os
from pathlib import Path
import sys
import time

from run import worker_cpus
from worker import kept_open, once, peak_mib


def skarve_reader(cfg,features):
    import skarve
    if cfg["engine"]=="skarve-memory":
        import rasterio

    @contextmanager
    def open_session():
        with ExitStack() as stack:
            engine = stack.enter_context(skarve.Skarve())
            if cfg["engine"]=="skarve-memory":
                with rasterio.open(cfg["raster"]) as src:
                    data = src.read(1)
                    layer = engine.infuse_array(data,src.transform,src.crs.to_string(),nodata=src.nodata)
            else:
                layer = engine.infuse(cfg["raster"])
            layer = stack.enter_context(layer)

            def read(feature):
                answer = layer.carve(feature["geometry"],metrics=["sum"])
                return feature["properties"]["zone_id"],answer["bands"][0]["fractional_sum"]
            yield read

    return features, open_session


def terrio_reader(cfg,features):
    import terrio
    layers = [terrio.Layer.from_geojson(json.dumps(f)) for f in features]
    lazy = cfg["engine"]=="terrio-lazy"

    @contextmanager
    def open_session():
        image = terrio.open_raster(cfg["raster"],lazy=lazy)

        def read(layer):
            result = terrio.zonal_stats(layer,image,stats=["sum"],bands=[1],fractional=True)
            columns = result.columns()
            key, = columns["zone_id"]
            value, = columns["raster1_b1_sum"]
            return key,value
        yield read

    return layers,open_session


def gdal_reader(cfg,features):
    from osgeo import gdal, ogr
    gdal.UseExceptions()
    ogr.UseExceptions()
    strategy = cfg["engine"].split("-")[1]
    if cfg["engine"].startswith("exact"):
        from exactextract import exact_extract
        from exactextract.feature import JSONFeatureSource
        singles = [JSONFeatureSource([f]) for f in features]

        def query(source,zone):
            row, = exact_extract(source,zone,["sum"],strategy=strategy+"-sequential",include_cols=["zone_id"])
            return row["properties"]["zone_id"],row["properties"]["sum"]
    else:
        singles = [gdal.OpenEx(json.dumps(f),gdal.OF_VECTOR) for f in features]

        def query(source,zone):
            with gdal.Run("raster","zonal-stats",input=source,zones=zone,pixels="fractional",output="",
                          output_format="MEM",stat=["sum"],include_field=["zone_id"],strategy=strategy) as algo:
                output = algo.Output()
                layer = output.GetLayer(0)
                row, = layer
                return str(row["zone_id"]),row["sum"]

    @contextmanager
    def open_session():
        with gdal.Open(cfg["raster"]) as image:
            yield lambda zone:query(image,zone)

    return singles,open_session


def cog_reader(cfg,features):
    import cogzilla
    import pyogrio
    vectors = pyogrio.read_arrow(cfg["zones"])[1]
    if len(vectors)!=len(features):
        raise ValueError("Wrong number of polygons")
    singles = [vectors.slice(i,1) for i in range(len(vectors))]

    @contextmanager
    def open_session():
        reader = cogzilla.open_cog(cfg["raster"],ctx=cogzilla.Context(cache_mb=cfg["cache_mib"]))

        def read(zone):
            row, = reader.zonal_stats(zone,bands=[1],id_field="zone_id",stats=["sum"],
                                      max_size=0,exact=True).to_dicts()
            return row["id"],row["sum"]
        yield read
    return singles,open_session


def prefix_reader(cfg,features):
    import rasterio
    import shapely
    from boundary_sum import row_prefix, integrate
    from rectangles import load_table
    from sparse_trials import polygons
    singles = [(f["properties"]["zone_id"],[shapely.geometry.shape(f["geometry"])]) for f in features]

    @contextmanager
    def open_session():
        if cfg["engine"]=="prefix-map":
            crs,affine,table = load_table(Path(cfg["raster"]))
        else:
            with rasterio.open(cfg["raster"]) as src:
                crs,affine = src.crs.to_string(),src.transform
                table = row_prefix(src.read(1,masked=True))
        if crs!=cfg["crs"] or affine.b or affine.d or affine.a<=0 or affine.e>=0:
            raise ValueError("Unexpected grid")

        def read(item):
            key,shape = item
            value, = integrate(table,polygons(shape,affine))
            return key,float(value)
        yield read
    return singles,open_session


def setup(cfg):
    name = cfg["engine"].split("-")[0]
    reader = dict(skarve=skarve_reader,terrio=terrio_reader,exact=gdal_reader,
                  gdal=gdal_reader,cogzilla=cog_reader,prefix=prefix_reader)[name]
    features = json.loads(Path(cfg["geojson"]).read_bytes())["features"]
    singles, opener = reader(cfg,features)
    if len(singles)!=25 or cfg["bands"]!=1 or cfg["fields"]!=["sum"]:
        raise ValueError("Unexpected request")
    ids = [f["properties"]["zone_id"] for f in features]

    def run():
        start = time.perf_counter_ns()
        keys,answers,elapsed,delivered = [],[],[],[]
        with opener() as read:
            ready = time.perf_counter_ns()
            for item in singles:
                begin = time.perf_counter_ns()
                key,value = read(item)
                keys.append(key)
                answers.append(value)
                end = time.perf_counter_ns()
                elapsed.append((end-begin)*1e-6)
                delivered.append((end-start)*1e-6)
            # Release the closure's reference to the raster inside the measured call.
            del read
        if keys!=ids:
            raise ValueError("Response order changed")
        run.extra = dict(opened_ms=(ready-start)*1e-6,delivery_ms=delivered)
        return keys,[answers],elapsed
    return run


def main():
    cfg = json.loads(sys.argv[1])
    run = None
    assigned = sorted(os.sched_getaffinity(0))
    for _ in sys.stdin:
        try:
            if run is None:
                run = setup(cfg)
                rss = peak_mib()
            result = once(run)
            result.update(assigned_cpus=assigned, observed_cpus=worker_cpus(os.getpid()),
                          setup_rss_mib=rss,open_inputs_after=kept_open(cfg))
            message = json.dumps(result,allow_nan=False,separators=(",",":"))
        except Exception as exc:
            message = json.dumps(dict(ok=False,error=f"{type(exc).__name__} {exc}"))
        print(message,flush=True)


if __name__=="__main__":
    main()

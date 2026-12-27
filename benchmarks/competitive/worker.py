"""One resident process per engine and input. Read one request per line on stdin."""
from __future__ import annotations

import json
import os
from pathlib import Path
import resource
import sys
import time


def peak_mib():
    # On Linux ru_maxrss may include the parent process's pre-exec peak.
    # VmHWM describes the current process image. R uses this same counter.
    try:
        for line in Path("/proc/self/status").read_text().splitlines():
            if line.startswith("VmHWM:"):
                return int(line.split()[1])/1024
    except OSError:
        pass
    return resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (1024**2 if sys.platform == "darwin" else 1024)


def counters():
    try:
        return {k: int(v) for k, v in (s.split(":") for s in Path("/proc/self/io").read_text().splitlines())}
    except OSError:
        return {}


def kept_open(config):
    """Audit the file boundary outside the clock, including process-wide context caches."""
    directory = Path("/proc/self/fd")
    if not directory.exists():
        return None
    expected = {str(Path(config[key]).resolve()) for key in ("raster","zones","geojson","labels","operator","rsi","weight")
                if key in config and "://" not in config[key]}
    expected.update(str(Path(p).resolve()) for p in config.get("grid_files",[]))
    if "operator" in config:
        operator = Path(config["operator"]).resolve()
        expected.add(str(operator.with_suffix(".json")))
        if operator.is_dir():
            expected.update(str(p) for p in operator.rglob("*") if p.is_file())
    if config.get("engine") in ("prefix-map","numpy-integral"):
        expected.add(str(Path(config["raster"]).resolve().with_suffix(".json")))
    if "layout" in config and "://" not in config["raster"]:
        expected.update(str(p) for p in Path(config["raster"]).resolve().rglob("*") if p.is_file())
    count = 0
    for link in directory.iterdir():
        try:
            count += int(os.readlink(link) in expected)
        except FileNotFoundError:
            continue
    return count


def extract_columns(rows, keys, id_key="zone_id"):
    return [str(r[id_key]) for r in rows], [[r[key] for r in rows] for key in keys]


def loopback_source(config):
    """Same immutable server and work as the other adapters. Limit plain HTTP to this fixture."""
    location = config["raster"]
    if not location.startswith("http://127.0.0.1:"):
        raise ValueError("Only the metered loopback origin is allowed")
    options = dict(allow_http=True, timeout_seconds=30, max_requests=4096,
                   max_download_bytes=128 << 20)
    if config["boundary"] == "http-tuned":
        options.update(fused_open=True, max_concurrency=8)
        if "layout" in config:
            options.update(cache_bytes=16 << 20, coalesce_gap_bytes=32768, max_range_bytes=8 << 20)
        elif config["engine"] == "skarve-skv":
            options.update(cache_bytes=8 << 20, boundary_read_ahead=True)
        else:
            options.update(cache_bytes=16 << 20, metadata_prefetch_bytes=32768,
                           small_read_page_bytes=32768, max_range_bytes=8 << 20)
    return dict(location=location, http=options)


def skarve_api(config):
    import skarve
    from contextlib import ExitStack

    boundary = config["boundary"]
    if boundary == "default" or config["engine"].startswith("skarve-preload"):
        import pandas  # noqa: F401   default table or explicit import control
    n, fields = config["bands"], config["fields"]
    keys = [f"band_{i+1}_{s}" if n > 1 else s for i in range(n) for s in fields]
    path, zones = config["raster"], config["zones"]
    settings = {} if boundary == "default" else {"threads": config["cpus"]}
    if boundary.startswith("http"):
        path = loopback_source(config)
    if "layout" in config:
        if isinstance(path,str):
            path = {"location":path}
        path.update(format="zarr",variable="data")
    single_api = config["engine"] in ("skarve-carve","skarve-carve-skv","skarve-rsi")
    if boundary in ("prepared", "resident") and not single_api:
        import geopandas as gpd
        zones = gpd.read_file(zones)
    if boundary == "resident":
        engine = skarve.Skarve()
        path = engine.infuse(path)
    if boundary == "persistent" or single_api:
        features = json.loads(Path(config["geojson"]).read_text())["features"]
        # Use the open file for the session, while each call measures a distinct zone.
        ids = [f["properties"]["zone_id"] for f in features]
        outlines = [f["geometry"] for f in features]

        def run():
            with ExitStack() as stack:
                engine = stack.enter_context(skarve.Skarve())
                source = stack.enter_context(engine.infuse(path))
                index = stack.enter_context(source.open_index(config["rsi"])) if "rsi" in config else None
                sums, ms = [], []
                for polygon in outlines:
                    t0 = time.perf_counter_ns()
                    if index is None:
                        result = source.carve(polygon, metrics=["sum"])
                    else:
                        result = index.measure(polygon, config["crs"], bands=[0], statistics=["sum"])
                    sums.append(result["bands"][0]["fractional_sum"])
                    ms.append((time.perf_counter_ns() - t0) * 1e-6)
            return ids, [sums], ms if boundary == "persistent" else []
        return run

    def run():
        if boundary == "default":
            out = skarve.zonal_stats(zones, path, fields, include=["zone_id"])
            return out.zone_id.tolist(), [out[k].tolist() for k in keys], []
        table = skarve.zonal_stats(zones, path, fields, output="records", include=["zone_id"], **settings)
        return *extract_columns(table, keys), []
    return run


def exact_api(config):
    import exactextract
    expected = {"local": "0.3.0", "dev": "0.3.1.dev"}.get(config["engine"].split("-")[-1])
    if expected and exactextract.__version__ != expected:
        raise RuntimeError(f"Expected exactextract {expected}, found {exactextract.__version__}")
    from osgeo import gdal, ogr
    gdal.UseExceptions()
    ogr.UseExceptions()
    zones, raster = config["zones"], config["raster"]
    fields, n = config["fields"], config["bands"]
    keys = [f"band_{i+1}_{s}" if n > 1 else s for i in range(n) for s in fields]
    kwargs = {"include_cols": ["zone_id"]}
    if "weight" in config:
        kwargs["weights"] = config["weight"]
    if config["boundary"] != "default":
        kwargs["strategy"] = config["engine"].split("-")[1] + "-sequential"
    if config["boundary"] in ("prepared", "resident"):
        zones = gdal.VectorTranslate("", zones, format="MEM")
    if config["boundary"] == "resident":
        raster = gdal.Open(raster)
    if config["boundary"] == "persistent":
        from exactextract.feature import JSONFeatureSource
        features = json.loads(Path(config["geojson"]).read_text())["features"]
        single = [JSONFeatureSource([f]) for f in features]

        def run():
            with gdal.Open(raster) as source:
                out, ms = [], []
                for zone in single:
                    t0 = time.perf_counter_ns()
                    row, = exactextract.exact_extract(source, zone, fields, **kwargs)
                    out.append(row["properties"])
                    ms.append((time.perf_counter_ns() - t0) * 1e-6)
            return *extract_columns(out, keys), ms
        return run

    def run():
        rows = exactextract.exact_extract(raster, zones, fields, **kwargs)
        return *extract_columns([f["properties"] for f in rows], keys), []
    return run


def gdal_api(config):
    from osgeo import gdal
    by_row = config["engine"].endswith("-rows") or config.get("metrics_profile")=="shares"
    if not by_row:
        import numpy as np
    gdal.UseExceptions()
    fields, n = config["fields"], config["bands"]
    keys = [f"{s}_band_{i+1}" if n > 1 else s for i in range(n) for s in fields]
    if "median" in fields:
        raise NotImplementedError("No equivalent fractional quantile")
    kwargs = dict(output="", output_format="MEM", stat=fields, include_field=["zone_id"])
    if "weight" in config:
        kwargs["weights"] = config["weight"]
    if "rule" in config:
        kwargs["pixels"] = "all-touched" if config["rule"]=="touch" else "default"
    elif config["boundary"] != "default" or config["engine"] != "gdal-center":
        kwargs["pixels"] = "default" if config["engine"] == "gdal-center" else "fractional"
    if config["boundary"] != "default" and config["engine"] != "gdal-center":
        kwargs["strategy"] = config["engine"].split("-")[1]
    zones, raster = config["zones"], config["raster"]
    if config["boundary"] in ("prepared", "resident"):
        zones = gdal.VectorTranslate("", zones, format="MEM")
    if config["boundary"] == "resident":
        raster = gdal.Open(raster)

    def apply(path, vector):
        with gdal.Run("raster", "zonal-stats", input=path, zones=vector, **kwargs) as algo:
            output = algo.Output()  # The layer borrows the dataset.
            layer = output.GetLayer(0)
            if by_row:
                # Avoid Arrow stream setup for very short tables. Keep the
                # same ID and numeric columns, including missing values.
                ids, columns = [], [[] for _ in keys]
                for feature in layer:
                    ids.append(str(feature["zone_id"]))
                    for column, key in zip(columns,keys):
                        column.append(feature[key])
                del layer, output
                return ids, columns
            stream = layer.GetArrowStreamAsNumPy(options=["INCLUDE_FID=NO", "INCLUDE_GEOMETRY=NO"])
            ids, columns = [], [[] for _ in keys]
            for batch in stream:
                ids.extend(batch["zone_id"].astype(str).tolist())
                for dst, key in zip(columns, keys):
                    dst.extend(np.ma.asarray(batch[key]).tolist())
            del stream, layer, output
        return ids, columns

    if config["boundary"] == "persistent":
        features = json.loads(Path(config["geojson"]).read_text())["features"]
        singles = [gdal.OpenEx(json.dumps(f), gdal.OF_VECTOR) for f in features]

        def run():
            ids, values, ms = [], [], []
            with gdal.Open(raster) as source:
                for zone in singles:
                    t0 = time.perf_counter_ns()
                    keys_out, (sums,) = apply(source, zone)
                    ids.extend(keys_out)
                    values.extend(sums)
                    ms.append((time.perf_counter_ns() - t0) * 1e-6)
            return ids, [values], ms
        return run

    return lambda: (*apply(raster, zones), [])


def terrio_api(config):
    import terrio
    n, fields = config["bands"], config["fields"]
    keys = [f"raster1_b{i+1}_{s}" for i in range(n) for s in fields]
    zones, raster = config["zones"], config["raster"]
    fractional = config["engine"] == "terrio"
    if config["boundary"] in ("prepared", "resident"):
        zones = terrio.open_vector(zones).layers[0]
    if config["boundary"] == "resident":
        raster = terrio.open_raster(raster)

    def apply(layer, image):
        result = terrio.zonal_stats(layer, image, stats=fields, bands=list(range(1, n + 1)),
                                   fractional=fractional)
        cols = result.columns()
        return cols["zone_id"], [cols[key] for key in keys]

    if config["boundary"] == "persistent":
        features = json.loads(Path(config["geojson"]).read_text())["features"]
        singles = [terrio.Layer.from_geojson(json.dumps(f)) for f in features]

        def run():
            ids, values, ms = [], [], []
            src = terrio.open_raster(raster)
            for part in singles:
                t0 = time.perf_counter_ns()
                keys_out, (sums,) = apply(part, src)
                ids.extend(keys_out)
                values.extend(sums)
                ms.append((time.perf_counter_ns() - t0) * 1e-6)
            return ids, [values], ms
        return run
    return lambda: (*apply(zones, raster), [])


def coverage_mean(rows, bands):
    """Cogzilla defaults to ellipsoidal means. Its sum and count use coverage."""
    for row in rows:
        for i in range(bands):
            prefix = f"b{i+1}_" if bands > 1 else ""
            count = row[prefix + "count"]
            row[prefix + "mean"] = row[prefix + "sum"] / count if count else None
    return rows


def cogzilla_api(config):
    import cogzilla
    import pyogrio
    # Its Arrow stream accepts WKB and the CRS metadata from the same GeoPackage.
    path, zones = config["raster"], config["zones"]
    n, fields = config["bands"], config["fields"]
    keys = [f"b{i+1}_{s}" if n > 1 else s for i in range(n) for s in fields]
    opts = dict(stats=[field for field in fields if field != "mean"],
                id_field="zone_id", bands=list(range(1, n+1)))
    # Full resolution and coverage semantics are part of the task, even at defaults.
    opts.update(max_size=0, exact=True)
    ready = config["boundary"] in ("prepared", "persistent", "resident")
    if ready:
        vectors = pyogrio.read_arrow(zones)[1]
    resident = cogzilla.open_cog(path) if config["boundary"] == "resident" else None
    if config["boundary"] == "persistent":
        singles = [vectors.slice(i, 1) for i in range(len(vectors))]

        def run():
            reader = cogzilla.open_cog(path, ctx=cogzilla.Context(cache_mb=config.get("cache_mib", 128)))
            rows, ms = [], []
            for item in singles:
                t0 = time.perf_counter_ns()
                rows.extend(reader.zonal_stats(item, **opts).to_dicts())
                ms.append((time.perf_counter_ns() - t0) * 1e-6)
            return *extract_columns(rows, keys, "id"), ms
        return run

    def run():
        table = vectors if ready else pyogrio.read_arrow(zones)[1]
        # The default process-wide context keeps a file descriptor open
        # after dropping the reader. A private context also releases its blocks.
        if resident is not None:
            reader = resident
        elif config["boundary"] in ("default", "cold"):
            reader = cogzilla.open_cog(path)
        else:
            reader = cogzilla.open_cog(path, ctx=cogzilla.Context(cache_mb=config.get("cache_mib", 128)))
        rows = reader.zonal_stats(table, **opts).to_dicts()
        if "mean" in fields:
            coverage_mean(rows, n)
        return *extract_columns(rows, keys, "id"), []
    return run


def setup(config):
    engine = config["engine"]
    if engine=="cogzilla-parts":
        from cogzilla_parts import api
        return api(config)
    if "rank_recipe" in config:
        from rank_api import api
        return api(config)
    if "grid_files" in config:
        from grid_api import api
        return api(config)
    if "metrics_profile" in config:
        from higher_api import api
        return api(config)
    if "layout" in config:
        from zarr_store import ARRAYS, array_api
        if engine in ARRAYS:
            return array_api(config)
        if engine=="skarve":
            return skarve_api(config)
        path = config["raster"]
        if engine=="terrio":
            return terrio_api(dict(config,raster=f'ZARR:"{path}":/data'))
        if path.startswith("http://"):
            path = "/vsicurl/"+path
        api = gdal_api if engine.startswith("gdal-") else exact_api
        return api(dict(config,raster=f'ZARR:"{path}":/data'))
    if "rule" in config:
        from discrete_api import setup as discrete
        return discrete(config)
    if engine.startswith("sample-"):
        from sampling import api
        return api(config)
    if engine == "eider":
        from eider_query import api
        return api(config)
    if engine.startswith("numpy-"):
        from rectangles import numpy_api
        return numpy_api(config)
    if engine in ("prefix-map","prefix-direct"):
        from boundary_sum import api
        return api(config)
    if engine.startswith("postgis-"):
        from postgis import database_api
        return database_api(config)
    if engine=="sabre":
        from sabre import sabre_api
        return sabre_api(config)
    if engine.startswith("saga-"):
        from saga import saga_api
        return saga_api(config)
    if engine in ("controlledburn-rs", "burnscars", "exactcover"):
        from sparse_trials import coverage_api
        return coverage_api(config)
    if engine.startswith(("geohalo", "extractrs", "pixtract")):
        from operators import operator_api
        return operator_api(config)
    if engine.startswith("burn-parquet"):
        from gdal_burn import burn_api
        return burn_api(config)
    if engine in ("geos-grid", "duck-spatial"):
        from planar import duck_api, geos_api
        return (geos_api if engine=="geos-grid" else duck_api)(config)
    adapters = {
        "skarve": skarve_api, "exact": exact_api, "gdal": gdal_api,
        "terrio": terrio_api, "cogzilla": cogzilla_api,
    }
    if config["raster"].startswith("http://") and engine.startswith(("gdal-", "exact-")):
        config["raster"] = "/vsicurl/" + config["raster"]
    return adapters[engine.split("-")[0]](config)


def once(run):
    server_before = run.server_counters() if hasattr(run,"server_counters") else None
    io = counters()
    cpu = time.process_time_ns()
    started = time.perf_counter_ns()
    ids, values, inner = run()
    elapsed = (time.perf_counter_ns() - started) * 1e-6
    used = (time.process_time_ns() - cpu) * 1e-6
    after = counters()
    rss = peak_mib()
    extra = {}
    extra.update(getattr(run,"extra",{}))
    if "command_cpu_ms" in extra:
        extra["wrapper_cpu_ms"] = used
        used += extra["command_cpu_ms"]
    if server_before:
        server = run.server_counters()
        extra.update(getattr(run,"transfer",{}))
        extra["server_rss_mib"] = server["rss_mib"]
        for k in ("cpu_ms","logical_read","physical_read"):
            extra["server_"+k] = (server[k]-server_before[k] if server[k] is not None
                                  and server_before[k] is not None else None)
        extra["client_cpu_ms"] = used
        used += extra["server_cpu_ms"]

    def delta(k):
        return after[k] - io[k] if k in io and k in after else None
    return dict(ok=True, table=dict(ids=ids, columns=values), query_ms=inner,
                ms=elapsed, cpu_ms=used, rss_mib=rss, logical_read=delta("rchar"),
                physical_read=delta("read_bytes"), **extra)


def main():
    config = json.loads(sys.argv[1])
    run = None
    for _ in sys.stdin:
        try:
            if run is None:
                run = setup(config)
                setup_rss_mib = peak_mib()
            answer = once(run)
            answer.update(setup_rss_mib=setup_rss_mib, pandas_loaded="pandas" in sys.modules,
                          numpy_loaded="numpy" in sys.modules)
            answer["open_inputs_after"] = kept_open(config)
            reply = json.dumps(answer, separators=(",", ":"), allow_nan=False)
        except Exception as error:
            reply = json.dumps(dict(ok=False, error=f"{type(error).__name__} {error}"))
        print(reply, flush=True)


if __name__ == "__main__":
    main()

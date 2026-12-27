"""Alternative APIs for the same four planar lower weighted ranks."""
from __future__ import annotations

import ctypes as ct
import math
import os


def lower_ranks(values, masses):
    """Sort once, accumulate in binary64, and select the first sample reaching each target."""
    import numpy as np

    if values is None and masses is None:
        return (None,) * 4
    x = np.asarray(values, dtype=np.float64)
    w = np.asarray(masses, dtype=np.float64)
    if x.ndim != 1 or x.shape != w.shape or np.any(w < 0):
        raise ValueError("Invalid sample weights")
    if not (np.isfinite(x).all() and np.isfinite(w).all()):
        raise ValueError("Unexpected nonfinite array entry")
    ids = np.argsort(x, kind="stable")
    sums = np.cumsum(w[ids])
    if not sums.size or sums[-1] == 0:
        return (None,) * 4
    k = np.searchsorted(sums, sums[-1]*np.array([.25,.5,.75,.95]), side="left")
    return x[ids[k]].tolist()


def table(rows):
    ids, cols = [], [[], [], [], []]
    for key, x, w in rows:
        ids.append(str(key))
        for dst, value in zip(cols, lower_ranks(x,w), strict=True):
            dst.append(value)
    return ids, cols, []


def arrays(cfg):
    import numpy  # noqa: F401   outside the warm query clock
    from osgeo import gdal, ogr
    gdal.UseExceptions()
    ogr.UseExceptions()
    engine, strategy, form = cfg["rank_recipe"].split("-")
    x, w = {"pixels": ("values","coverage"), "shares": ("unique","frac")}[form]
    if engine == "exact":
        from exactextract import exact_extract

        def run():
            features = exact_extract(cfg["raster"], cfg["zones"], [x,w], include_cols=["zone_id"],
                                     strategy=strategy+"-sequential")
            props = (f["properties"] for f in features)
            return table((p["zone_id"],p[x],p[w]) for p in props)
    elif engine == "gdal":
        def run():
            with gdal.Run("raster", "zonal-stats", input=cfg["raster"], zones=cfg["zones"],
                          output="", output_format="MEM", stat=[x,w], include_field=["zone_id"],
                          pixels="fractional", strategy=strategy) as algo:
                output = algo.Output()
                layer = output.GetLayer(0)
                data = table((row["zone_id"], row[x], row[w]) for row in layer)
                del layer, output
                return data
    else:
        raise ValueError("Unknown weighted array provider")
    return run


def geos(cfg):
    lib = ct.CDLL(cfg["grid_so"])
    lib.grid_init.restype = None
    lib.grid_init.argtypes = []
    lib.grid_init()
    receive = ct.CFUNCTYPE(None,ct.c_char_p,ct.POINTER(ct.c_double))
    lib.grid_percentiles.argtypes = [ct.c_char_p, ct.c_char_p, ct.c_int, receive]
    lib.grid_percentiles.restype = ct.c_int

    def run():
        ids, cols = [], [[], [], [], []]

        def emit(key, ranks):
            ids.append(key)
            for i, dst in enumerate(cols):
                value = ranks[i]
                dst.append(None if math.isnan(value) else value)

        status = lib.grid_percentiles(os.fsencode(cfg["raster"]), os.fsencode(cfg["zones"]),
                                      cfg["cpus"], receive(emit))
        if status:
            raise ValueError(f"Native GEOS percentile control returned {status}")
        return [s.decode() for s in ids], cols, []
    return run


def cog(cfg):
    import cogzilla
    import pyogrio
    from worker import extract_columns
    columns = ["percentile_" + k[1:] for k in cfg["fields"]]

    def run():
        zones = pyogrio.read_arrow(cfg["zones"])[1]
        ctx = cogzilla.Context(cache_mb=cfg["cache_mib"])
        reader = cogzilla.open_cog(cfg["raster"], ctx=ctx)
        rows = reader.zonal_stats(zones, stats=cfg["fields"], id_field="zone_id", bands=[1],
                                  max_size=0, exact=True).to_dicts()
        return *extract_columns(rows, columns, "id"), []
    return run


def api(cfg):
    if cfg["rank_recipe"] == "geos-cdf":
        return geos(cfg)
    if cfg["rank_recipe"] == "cogzilla":
        return cog(cfg)
    return arrays(cfg)

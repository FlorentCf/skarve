"""Statistics of the pixels in many zones, with one call."""
from __future__ import annotations

import array
import contextlib
import ctypes
import itertools
import json
import operator

from skarve.common import warn
from skarve.engine import (
    _ARROW_RELEASE_CB,
    ArrowCResult,
    EngineError,
    RequestError,
    _ArrowArray,
    _ArrowSchema,
    _release_arrow_pair,
)
from skarve.outputs import Output
from skarve.rasters import LOCAL_CRS, Rasters, is_raster, is_weights_raster
from skarve.zones import read_zones


def zonal_stats(
    zones,
    raster,
    stats=("count", "min", "max", "mean"),
    *,
    bands=None,
    weights=None,
    weights_band=None,
    weights_transform=None,
    nodata=None,
    crs=None,
    reproject=False,
    invalid="error",
    include=None,
    output="pandas",
    layer=None,
    transform=None,
    raster_crs=None,
    threads=None,
):
    """Compute statistics of the pixels in every zone.

    A pixel that lies partly in a zone counts with exactly the part that does.

    >>> zonal_stats("counties.gpkg", "elevation.tif", ["mean", "max"], include="name")

    Parameters
    ----------
    zones
        A GeoDataFrame or GeoSeries, the path of a vector file, a list of Shapely or GeoJSON
        geometries or of WKB, a GeoJSON FeatureCollection, or an Arrow table or array with WKB.
    raster
        The path or URL of a GeoTIFF, Zarr array or SKV file, a source specification, a
        `skarve.Source`, an open rasterio dataset, an xarray DataArray, or a NumPy array together
        with `transform`. A path such as `"tiles/*.tif"` stands for all files that match, which
        together are one raster, like `skarve.mosaic(files)`.

        A list, a dictionary with names, or an xarray Dataset holds several rasters. Their columns
        begin with the names, or with those of the files, as in `elevation_mean`. The rasters can
        have different pixels. Those that have the same are read together.
    stats
        Names in a list, or in one text with spaces: count, pixels, coverage, area, sum, mean, min,
        max, min_center_x, min_center_y, max_center_x, max_center_y, range, median, std, var, cv,
        p0 to p100, majority, minority and variety. For rasters of classes also frac, class_count
        and class_area, with a column for each class such as `class_area_40`. Areas are square
        meters on the ground. With `weights` also weights and weighted_sum, weighted_mean,
        weighted_median, weighted_std, weighted_var, weighted_cv, weighted_p0 to weighted_p100,
        weighted_majority, weighted_minority, weighted_frac and class_weight.
    bands
        One or more numbers of bands, counted from 1. All of them by default. If there are several,
        columns are named like `band_2_mean`. For several rasters, this can also be a dictionary
        with the bands of each name.
    weights
        What the pixels weigh in weighted statistics: the number of a band of the raster, `"area"`
        for their area on the ground, or another raster in one of the forms above. Pixels where
        that has no value, or none above 0, are left out. Its pixels can have another size if there
        is a finer grid of which the pixels of both rasters have whole numbers of cells, as for 10
        and 15 m. No raster is resampled.
    weights_band
        Number of the band with the weights in another raster, which is needed if that has several.
    weights_transform
        Position of a NumPy array with weights. By default that of the raster.
    nodata
        One or more values that mark missing pixels, besides those that the raster itself names.
        They are compared with the values as stored, before any scale and offset. NaN always counts
        as missing.
    crs
        CRS of the zones, if they do not say it themselves. By default that of the raster.
    reproject
        Allow to move zones to the CRS of the raster if they have another one. Their edges keep
        the course that they have in their own CRS, and may be curves on the raster.
    invalid
        What to do about zones whose area is not clear, for example because their outline crosses
        itself: "error", "null" to leave their values empty, or "repair".
    include
        Names of columns of the zones to put before the statistics, or `True` for all.
    output
        "pandas", "geopandas" with the zones as geometry, "polars", "arrow", "numpy" for a
        dictionary of arrays, "records" for a list of dictionaries, "geojson" for a dictionary with
        a GeoJSON FeatureCollection, or the path of a file to write, which is then returned. That
        ends in `.csv`, `.json`, `.jsonl` or `.parquet`, or has the zones, too, if it ends in
        `.geojson`, `.geoparquet`, `.gpkg`, `.fgb` or `.shp`. In the last one names of columns can
        have up to 10 letters only.
    layer
        Layer of the file with the zones.
    transform
        Position of a NumPy array, as an `Affine` or a GDAL geotransform.
    raster_crs
        CRS of the raster, if it does not say it itself, as a NumPy array. By default that of the
        zones.
    threads
        Number of threads. All cores by default.
    """
    output = Output(output)
    if is_raster(zones) and not is_raster(raster):
        raise TypeError("the zones come first and then the raster: zonal_stats(zones, raster, stats)")
    stats = stats.replace(",", " ").split() if isinstance(stats, str) else list(stats)
    if include is None or include is False:
        include = []
    elif include is not True:
        include = [include] if isinstance(include, str) else list(include)
    nodata = [] if nodata is None else list(nodata) if hasattr(nodata, "__iter__") else [nodata]
    has_weights_raster = is_weights_raster(weights)
    if weights_band is not None and not has_weights_raster:
        raise ValueError("weights_band is for weights from another raster; `weights` can itself be a number")

    zones = read_zones(zones, layer, include)
    if crs is not None:
        zones.set_crs(crs)
    rasters = Rasters(raster_crs=raster_crs, zones_crs=zones.crs, missing=nodata, threads=threads)
    with contextlib.closing(rasters):
        rasters.open(raster, transform, weights if has_weights_raster else None, weights_transform)
        if has_weights_raster:
            band = None if weights_band is None else operator.index(weights_band)
            weights = {"source": rasters.weights.id, "band": band}
        elif weights is not None and weights != "area":
            weights = operator.index(weights)
        request = {
            "rasters": rasters.request(),
            "bands": _numbers(bands),
            "crs": rasters.zones_crs,
            "raster_crs": rasters.raster_crs,
            "statistics": stats,
            "weights": weights,
            # NaN and infinity cannot be written in JSON, and always count as missing.
            "nodata": [value for value in map(float, nodata) if value - value == 0],
            "reproject": bool(reproject),
            "invalid": invalid,
            "threads": threads,
            "include": [str(name) for name in zones.columns],
        }
        result = rasters.server.run(rasters.engine, lambda: _ask(rasters, request, zones))
    for warning in [*rasters.warnings, *result.info["warnings"]]:
        warn(warning)
    if zones.crs is None and rasters.all[0].grid["crs"] != LOCAL_CRS:
        zones.crs = rasters.all[0].grid["crs"]
    return output.make(result, zones)


def _numbers(bands):
    """Numbers of bands, which are the same for all rasters or belong to their names."""
    if bands is None:
        return None
    if isinstance(bands, dict):
        return {str(name): _numbers(some) for name, some in bands.items()}
    try:
        return operator.index(bands)
    except TypeError:
        return [operator.index(band) for band in bands]


_NOTHING = _ARROW_RELEASE_CB(lambda _: None)


def _wkb_array(items):
    """An Arrow array of WKB, and the objects that hold its memory."""
    missing, present = items.count(None), None
    if missing:
        present = (ctypes.c_uint8 * ((len(items) + 7) // 8))()
        for i, item in enumerate(items):
            if item is not None:
                present[i >> 3] |= 1 << (i & 7)
        items = [item or b"" for item in items]
    data = b"".join(items)
    offsets = array.array("q", itertools.accumulate(map(len, items), initial=0))
    buffers = (ctypes.c_void_p * 3)(
        ctypes.addressof(present) if present else None,
        offsets.buffer_info()[0],
        ctypes.cast(ctypes.c_char_p(data), ctypes.c_void_p).value,
    )
    pointers = ctypes.addressof(buffers)
    wkb = _ArrowArray(len(items), missing, 0, 3, 0, pointers, None, None, _NOTHING, None)
    schema = _ArrowSchema(b"Z", b"", None, 2, 0, None, None, _NOTHING, None)
    return (wkb, schema), (data, offsets, present, buffers)


def _ask(rasters, request, zones):
    """Returns an `ArrowCResult` with the statistics and what the engine says about them."""
    engine, given, held = rasters.engine, (None, None), None
    if zones.wkb is None:
        request["zones"] = zones.geojson
    elif hasattr(zones.wkb, "_export_to_c"):
        given = _ArrowArray(), _ArrowSchema()
        zones.wkb._export_to_c(*map(ctypes.addressof, given))
    else:
        given, held = _wkb_array(zones.wkb)
    table = _ArrowArray(), _ArrowSchema()
    pointers = [None if part is None else ctypes.addressof(part) for part in (*given, *table)]
    try:
        encoded = json.dumps(request).encode()
        function = engine._lib.re_zonal_stats
        function.argtypes = [ctypes.c_void_p, ctypes.c_char_p, *[ctypes.c_void_p] * 4]
        function.restype = ctypes.c_void_p
        if not engine._guard.acquire(blocking=False):
            raise EngineError("session busy; use separate bounded sessions")
        try:
            with engine._state:
                if not engine._handle:
                    raise EngineError("engine is closed")
                handle = engine._handle
            pointer = function(handle, encoded, *pointers)
            if not pointer:
                raise EngineError("native returned null")
            try:
                response = json.loads(ctypes.string_at(pointer))
            finally:
                engine._lib.re_free_string(pointer)
        finally:
            engine._guard.release()
    finally:
        if given[0] is not None:
            _release_arrow_pair(*given)
        del held
    if response["ok"]:
        return ArrowCResult(*table, response["result"])
    if rasters.server.error is not None:
        # What Python raised while it read the raster says more.
        raise rasters.server.error
    if "without GDAL and pyproj" in response["error"]:
        raise ImportError(response["error"])
    raise (RequestError if response["refused"] else EngineError)(response["error"])

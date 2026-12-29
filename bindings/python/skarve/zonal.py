"""Statistics of the pixels in many zones, with one call."""
from __future__ import annotations

import contextlib
import ctypes
import itertools
import operator

from skarve.common import warn
from skarve.engine import (
    _ARROW_RELEASE_CB,
    ArrowCResult,
    EngineError,
    _ArrowArray,
    _ArrowSchema,
)
from skarve.outputs import Output
from skarve.rasters import LOCAL_CRS, Rasters, is_raster, is_weights_raster
from skarve.zones import Outlines, read_zones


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
        A GeoDataFrame or GeoSeries, the path or address of a vector file, a list of Shapely or
        GeoJSON geometries or of WKB, a GeoJSON FeatureCollection, or an Arrow table or array with
        WKB.
    raster
        The path or address of a GeoTIFF, Zarr array or SKV file, a source specification, a
        `skarve.Source`, an open rasterio dataset, an xarray DataArray, or a NumPy array together
        with `transform`. An address is like `"https://example.com/dem.tif"` or
        `"s3://bucket/dem.tif"`. A path such as `"tiles/*.tif"` stands for all files that match,
        which together are one raster, like `skarve.mosaic(files)`.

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
        The default "pandas" needs pandas. Use "records" for a list of dictionaries without
        extra packages. Other options are "geopandas" with the zones as geometry, "polars",
        "arrow", "numpy" for a dictionary of arrays, "geojson" for a dictionary with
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
    if isinstance(zones, ZonalPlan):
        if crs is not None or reproject or invalid != "error" or include is not None or layer is not None:
            raise ValueError(
                "crs, reproject, invalid, include, and layer are fixed when prepare_zones() builds a ZonalPlan"
            )
        return zones.zonal_stats(
            raster,
            stats,
            bands=bands,
            weights=weights,
            weights_band=weights_band,
            weights_transform=weights_transform,
            nodata=nodata,
            output=output,
            transform=transform,
            raster_crs=raster_crs,
            threads=threads,
        )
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

    form = {"geojson": "geojson", "geopandas": "wkb"}.get(output.kind, "short")
    zones = read_zones(zones, layer, include, form=form, threads=threads)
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
        result = rasters.run_engine(lambda: _ask(rasters, request, zones))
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
    """An Arrow array of WKB."""
    import array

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
    wkb = ArrowCResult(
        _ArrowArray(len(items), missing, 0, 3, 0, pointers, None, None, _NOTHING, None),
        _ArrowSchema(b"Z", b"", None, 2, 0, None, None, _NOTHING, None),
        {},
    )
    # The memory to which it points.
    wkb.held = data, offsets, present, buffers
    return wkb


def _ask(rasters, request, zones):
    """Returns an `ArrowCResult` with the statistics and what the engine says about them."""
    given = None
    if zones.wkb is None:
        request["zones"] = zones.geojson
    elif isinstance(zones.wkb, Outlines):
        given = zones.wkb
    elif hasattr(zones.wkb, "_export_to_c"):
        given = ArrowCResult(_ArrowArray(), _ArrowSchema(), {})
        zones.wkb._export_to_c(given.array_address, given.schema_address)
    else:
        given = _wkb_array(zones.wkb)
    pointers = (given.array_address, given.schema_address) if given else (None, None)
    table = _ArrowArray(), _ArrowSchema()
    try:
        info = rasters.engine._ask("re_zonal_stats", request, *pointers, *map(ctypes.addressof, table))
    except EngineError as error:
        if rasters._server is not None and rasters._server.error is not None:
            # What Python raised while it read the raster says more.
            raise rasters._server.error from None
        if "needs pyproj, which is not installed" in str(error):
            raise ImportError(str(error)) from None
        raise
    return ArrowCResult(*table, info)


class ZonalPlan:
    """Reusable compiled polygon coverage stencil bound to an exact pixel grid.

    Created with :func:`prepare_zones` or :func:`load_zones_plan`. Calling :meth:`zonal_stats`
    reuses the pre-validated, pre-scanned, tile-grouped fractional weights across arbitrary
    rasters, bands, masks, NoData values, and statistics on the exact same pixel grid.
    """

    def __init__(self, engine, plan_id, info, zones, *, owns_engine=False):
        self._engine = engine
        self._id = plan_id
        self._info = info
        self._zones = zones
        self._owns_engine = owns_engine
        self._closed = False

    @property
    def id(self):
        return self._id

    @property
    def info(self):
        return dict(self._info)

    @property
    def grid(self):
        return dict(self._info["grid"])

    @property
    def tile_size(self):
        return tuple(self._info["tile_size"])

    @property
    def retained_bytes(self):
        return int(self._info["retained_bytes"])

    @property
    def build_ms(self):
        return float(self._info["build_ms"])

    @property
    def rows(self):
        return int(self._info["rows"])

    @property
    def touching(self):
        return int(self._info["touching"])

    @property
    def included_columns(self):
        return tuple(self._zones.columns)

    @property
    def engine(self):
        return self._engine

    @property
    def closed(self):
        return self._closed

    def _ensure_open(self):
        if self._closed:
            raise EngineError("This ZonalPlan is closed; prepare or load a new plan before use.")

    def zonal_stats(
        self,
        raster,
        stats=("count", "min", "max", "mean"),
        *,
        bands=None,
        weights=None,
        weights_band=None,
        weights_transform=None,
        nodata=None,
        output="pandas",
        transform=None,
        raster_crs=None,
        threads=None,
    ):
        """Evaluate statistics on `raster` using this pre-compiled coverage stencil."""
        self._ensure_open()
        output = Output(output)
        stats = stats.replace(",", " ").split() if isinstance(stats, str) else list(stats)
        nodata = [] if nodata is None else list(nodata) if hasattr(nodata, "__iter__") else [nodata]
        has_weights_raster = is_weights_raster(weights)
        if weights_band is not None and not has_weights_raster:
            raise ValueError(
                "weights_band is for weights from another raster; `weights` can itself be a number"
            )
        if output.kind == "geojson" and self._zones.geojson is None:
            raise ValueError(
                "output='geojson' on a ZonalPlan requires prepare_zones(..., geometries='geojson')"
            )
        if output.kind == "geopandas" and self._zones.wkb is None and self._zones.geojson is None:
            raise ValueError(
                "output='geopandas' on a ZonalPlan requires zones geometries (not available on a disk-loaded plan)"
            )

        rasters = Rasters(
            raster_crs=raster_crs,
            zones_crs=self._info.get("zones_crs") or self._info["grid"]["crs"],
            missing=nodata,
            threads=threads,
            engine=self._engine,
        )
        with contextlib.closing(rasters):
            rasters.open(raster, transform, weights if has_weights_raster else None, weights_transform)
            if has_weights_raster:
                band = None if weights_band is None else operator.index(weights_band)
                weights_req = {"source": rasters.weights.id, "band": band}
            elif weights is not None and weights != "area":
                weights_req = operator.index(weights)
            else:
                weights_req = weights
            request = {
                "plan": self._id,
                "rasters": rasters.request(),
                "bands": _numbers(bands),
                "raster_crs": rasters.raster_crs,
                "statistics": stats,
                "weights": weights_req,
                "nodata": [value for value in map(float, nodata) if value - value == 0],
                "threads": threads,
                "include": [str(name) for name in self._zones.columns],
            }
            table = _ArrowArray(), _ArrowSchema()
            try:
                info = rasters.run_engine(
                    lambda: self._engine._ask(
                        "re_zonal_stats_plan", request, *map(ctypes.addressof, table)
                    )
                )
            except EngineError as error:
                if rasters._server is not None and rasters._server.error is not None:
                    raise rasters._server.error from None
                raise
            result = ArrowCResult(*table, info)
        for warning in [*rasters.warnings, *result.info["warnings"]]:
            warn(warning)
        return output.make(result, self._zones)

    def save(self, path):
        """Persist this compiled plan (including ordered feature attributes) to an `SKZP` file."""
        import os

        self._ensure_open()
        return self._engine.call(
            {"op": "save_zonal_plan", "plan": self._id, "path": os.fspath(path)}
        )

    @classmethod
    def load(cls, path, *, max_bytes=None, engine=None):
        """Load and validate a persisted `SKZP` plan file."""
        return load_zones_plan(path, max_bytes=max_bytes, engine=engine)

    def close(self):
        if self._closed:
            return
        self._closed = True
        with contextlib.suppress(EngineError):
            self._engine.call({"op": "close_zonal_plan", "plan": self._id})
        if self._owns_engine:
            with contextlib.suppress(EngineError):
                self._engine.close()

    def __enter__(self):
        self._ensure_open()
        return self

    def __exit__(self, *_):
        self.close()

    def __del__(self):
        try:
            self.close()
        except Exception:
            pass


_PLAN_SEQUENCE = itertools.count(1)


class _EmptyZonesMeta:
    """Minimal zones metadata holder for plans loaded from disk."""

    def __init__(self, crs, columns=None):
        self.columns = {} if columns is None else columns
        self.crs = crs
        self.wkb = None
        self.geojson = None
        self.index = None


def _validate_max_bytes(max_bytes):
    if max_bytes is None:
        return None
    if isinstance(max_bytes, bool) or not isinstance(max_bytes, int) or max_bytes < 0:
        raise ValueError("max_bytes must be a non-negative integer")
    return max_bytes


def _plan_scalar(value, isfinite, plain):
    if value is None or isinstance(value, (bool, str)):
        return value
    if isinstance(value, int):
        return value
    if isinstance(value, float):
        return value if isfinite(value) else None
    if isinstance(value, list):
        return [_plan_scalar(item, isfinite, plain) for item in value]
    if isinstance(value, dict):
        return {str(k): _plan_scalar(v, isfinite, plain) for k, v in value.items()}
    if hasattr(value, "item"):
        try:
            return _plan_scalar(value.item(), isfinite, plain)
        except Exception:
            pass
    return plain(value)


def _plan_columns(columns):
    """Serialize ordered included feature columns for storage in a `ZonalPlan` / `SKZP` file."""
    if not columns:
        return []
    from datetime import date, datetime
    import math
    from skarve.outputs import _plain, _to_list

    isfinite = math.isfinite
    out = []
    for name, raw in columns.items():
        vals = _to_list(raw)
        kind = None
        first = next((v for v in vals if v is not None), None)
        if first is not None:
            if type(first) is date and all(v is None or type(v) is date for v in vals):
                kind = "date"
                vals = [None if v is None else v.isoformat() for v in vals]
            elif isinstance(first, datetime) and all(v is None or isinstance(v, datetime) for v in vals):
                kind = "datetime"
                vals = [None if v is None else _plain(v) for v in vals]
            else:
                vals = [_plan_scalar(v, isfinite, _plain) for v in vals]
        entry = {"name": str(name), "values": vals}
        if kind is not None:
            entry["kind"] = kind
        out.append(entry)
    return out


def prepare_zones(
    zones,
    raster,
    *,
    crs=None,
    reproject=False,
    invalid="error",
    include=None,
    layer=None,
    transform=None,
    raster_crs=None,
    tile_size=None,
    geometries="short",
    threads=None,
    max_bytes=None,
    engine=None,
):
    """Compile a reusable :class:`ZonalPlan` binding `zones` to the exact pixel grid of `raster`.

    Use `with prepare_zones(zones, raster) as plan:` and call `plan.zonal_stats(other_raster, ...)`
    for any number of layers on the same pixel grid without re-reading, re-validating, or
    re-scanning the polygons. Any columns named in `include` are retained in the plan and
    persisted verbatim inside saved `SKZP` files.
    """
    from skarve.engine import Engine, Source

    if is_raster(zones) and not is_raster(raster):
        raise TypeError("the zones come first and then the raster: prepare_zones(zones, raster)")
    if include is None or include is False:
        include = []
    elif include is not True:
        include = [include] if isinstance(include, str) else list(include)
    if geometries not in ("short", "wkb", "geojson"):
        raise ValueError("geometries must be 'short', 'wkb', or 'geojson'")
    if tile_size is not None:
        tile_size = [operator.index(tile_size[0]), operator.index(tile_size[1])]
    max_bytes = _validate_max_bytes(max_bytes)

    zones_obj = read_zones(zones, layer, include, form=geometries, threads=threads)
    if crs is not None:
        zones_obj.set_crs(crs)

    owns_engine = False
    if engine is None:
        if isinstance(raster, Source):
            raster._ensure_open()
            engine = raster.engine
        else:
            engine = Engine()
            owns_engine = True

    plan_id = f"__skarve_plan_{next(_PLAN_SEQUENCE)}"
    try:
        rasters = Rasters(
            raster_crs=raster_crs,
            zones_crs=zones_obj.crs,
            missing=[],
            threads=threads,
            engine=engine,
        )
        with contextlib.closing(rasters):
            rasters.open(raster, transform)
            if len(rasters.all) != 1:
                raise ValueError("prepare_zones expects a single reference raster")
            ref = rasters.all[0]
            request = {
                "id": plan_id,
                "raster": ref.id,
                "tile_size": tile_size,
                "crs": rasters.zones_crs,
                "reproject": bool(reproject),
                "invalid": invalid,
                "threads": threads,
            }
            if max_bytes is not None:
                request["max_bytes"] = max_bytes
            if zones_obj.columns:
                request["columns"] = _plan_columns(zones_obj.columns)
            given = None
            if zones_obj.wkb is None:
                request["zones"] = zones_obj.geojson
            elif isinstance(zones_obj.wkb, Outlines):
                given = zones_obj.wkb
            elif hasattr(zones_obj.wkb, "_export_to_c"):
                given = ArrowCResult(_ArrowArray(), _ArrowSchema(), {})
                zones_obj.wkb._export_to_c(given.array_address, given.schema_address)
            else:
                given = _wkb_array(zones_obj.wkb)
            pointers = (given.array_address, given.schema_address) if given else (None, None)
            try:
                info = rasters.run_engine(
                    lambda: engine._ask("re_prepare_zones", request, *pointers)
                )
            except EngineError as error:
                if "needs pyproj, which is not installed" in str(error):
                    raise ImportError(str(error)) from None
                raise
            if zones_obj.crs is None and ref.grid["crs"] != LOCAL_CRS:
                zones_obj.crs = ref.grid["crs"]
        for warning in rasters.warnings:
            warn(warning)
        return ZonalPlan(engine, plan_id, info, zones_obj, owns_engine=owns_engine)
    except BaseException:
        if owns_engine:
            with contextlib.suppress(EngineError):
                engine.close()
        raise


def load_zones_plan(path, *, max_bytes=None, engine=None):
    """Load and validate a persisted `SKZP` :class:`ZonalPlan` file."""
    import os
    from skarve.engine import Engine
    from skarve.zones import _typed

    max_bytes = _validate_max_bytes(max_bytes)
    owns_engine = False
    if engine is None:
        engine = Engine()
        owns_engine = True
    plan_id = f"__skarve_plan_{next(_PLAN_SEQUENCE)}"
    try:
        req = {"op": "load_zonal_plan", "id": plan_id, "path": os.fspath(path)}
        if max_bytes is not None:
            req["max_bytes"] = max_bytes
        info = engine.call(req)
        raw_columns = info.pop("columns", ())
        columns = {column["name"]: _typed(column) for column in raw_columns}
        crs = info["grid"]["crs"]
        zones_meta = _EmptyZonesMeta(None if crs == LOCAL_CRS else crs, columns=columns)
        return ZonalPlan(engine, plan_id, info, zones_meta, owns_engine=owns_engine)
    except BaseException:
        if owns_engine:
            with contextlib.suppress(EngineError):
                engine.close()
        raise


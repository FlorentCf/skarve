"""Statistics of the pixels in many zones, with one call."""
from __future__ import annotations

import array
import contextlib
import ctypes
import importlib
import itertools
import json
import math
import operator
import os
from pathlib import Path
import re
import sys
import threading
import warnings

from skarve import projection, reader
from skarve.engine import (
    _ARROW_RELEASE_CB,
    Engine,
    EngineError,
    Source,
    _ArrowArray,
    _ArrowSchema,
    _release_arrow_pair,
)

OUTPUTS = ("pandas", "geopandas", "polars", "arrow", "numpy", "records")
RASTER_SUFFIXES = {".tif", ".tiff", ".vrt", ".nc", ".skv", ".zarr", ".img", ".jp2", ".asc"}
PARQUET_SUFFIXES = {".parquet", ".geoparquet", ".pq"}
GEOMETRY_NAMES = ("geometry", "geom", "wkb_geometry", "wkb")
REMOTE = ("https://", "http://")
# What the engine calls a CRS that nobody knows. It equals only itself.
LOCAL_CRS = "LOCAL"
LONGITUDE_LATITUDE = "EPSG:4326"
# The usual limits are for a small query over HTTP, and not for reading a whole raster. Nobody uses
# the raster again after this one call, so it is enough that it stays the same for so long.
HTTP = {
    "max_concurrency": 16,
    "max_requests": 1 << 32,
    "max_download_bytes": 1 << 50,
    "max_range_bytes": 8 << 20,
    "cache_bytes": 16 << 20,
    "redirects": 5,
    "require_strong_etag": False,
    "fused_open": True,
}
# The first request for a file. It brings everything that has to be known about most of them.
FIRST_BYTES = 1 << 16
# What the engine says about rasters that it cannot read, but rasterio perhaps can.
OTHER_RASTERS = (
    "not a TIFF file",
    "needs a build of Skarve with GDAL",
    "missing codec",
    "unsupported source transport",
    "does not tell when the remote source changes",
    "sends only whole files",
)


def zonal_stats(
    zones,
    raster,
    stats=("count", "min", "max", "mean"),
    *,
    bands=None,
    weights=None,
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
        with `transform`.
    stats
        Names in a list, or in one text with spaces: count, pixels, coverage, area, sum, mean, min,
        max, range, median, std, var, cv, p0 to p100, majority, minority and variety. For rasters
        of classes also frac, class_count and class_area, with a column for each class such as
        `class_area_40`. Areas are square meters on the ground. With `weights` also weights and
        weighted_sum, weighted_mean, weighted_median, weighted_std, weighted_var, weighted_p0 to
        weighted_p100, weighted_majority, weighted_minority and weighted_frac.
    bands
        One or more numbers of bands, counted from 1. All of them by default. If there are several,
        columns are named like `band_2_mean`.
    weights
        Number of the band that holds the weights of the pixels, or "area" to weigh each pixel by its
        area on the ground. In a raster in degrees, pixels are smaller the farther they are from
        the equator.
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
        dictionary of arrays, or "records" for a list of dictionaries. A value that does not
        exist, such as the mean of a zone without data, is NaN, or null in "polars" and "arrow"
        and `None` in "records".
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
    if output not in OUTPUTS:
        raise ValueError(f"unknown output {output!r}; possible are {', '.join(OUTPUTS)}")
    if output not in ("numpy", "records"):
        # Better now than after the work is done.
        _need({"arrow": "pyarrow"}.get(output, output), f"output={output!r}")
    if _is_raster(zones) and not _is_raster(raster):
        raise TypeError("the zones come first and then the raster: zonal_stats(zones, raster, stats)")
    stats = stats.replace(",", " ").split() if isinstance(stats, str) else list(stats)
    if include is None or include is False:
        include = []
    elif include is not True:
        include = [include] if isinstance(include, str) else list(include)

    zones = _read_zones(zones, layer, include)
    if crs is not None:
        if zones.crs is not None and not projection.is_same(zones.crs, crs):
            raise ValueError(f"the zones are in {projection.name(zones.crs)}, and not in {projection.name(crs)}")
        zones.crs = crs
    if output == "geopandas":
        # They may be moved later.
        zones.geometry, geometry_crs = zones.shapes(), zones.crs
    nodata = [] if nodata is None else list(nodata) if hasattr(nodata, "__iter__") else [nodata]
    with _open_raster(raster, raster_crs, zones.crs, transform, nodata) as source:
        found_crs = source.metadata["metadata"]["grid"]["crs"]
        if raster_crs is not None and not _is_same_crs(source.engine, raster_crs, found_crs):
            raise ValueError(
                f"the raster is in {projection.name(found_crs)}, and not in {projection.name(raster_crs)}"
            )
        if bands is None:
            bands = range(1, len(source.metadata["metadata"]["bands"]) + 1)
        elif hasattr(bands, "__index__"):
            bands = [bands]
        bands = [operator.index(band) for band in bands]
        _check_names(zones.columns, stats, bands)
        request = {
            "source": source.id,
            "crs": _match_crs(source.engine, zones, found_crs, reproject),
            "statistics": stats,
            "bands": bands,
            "weights": weights if weights is None or isinstance(weights, str) else operator.index(weights),
            # NaN and infinity cannot be written in JSON, and always count as missing.
            "nodata": [value for value in map(float, nodata) if value - value == 0],
            "reproject": bool(reproject),
            "invalid": invalid,
            "threads": threads,
        }
        table, info = _query(source, request, zones)
    if info["invalid"]:
        reasons = "; ".join(f"zone {index}: {reason}" for index, reason in info["faults"])
        zones_are = "1 zone is not valid and has" if info["invalid"] == 1 else f"{info['invalid']} zones are not valid and have"
        _warn(f"{zones_are} no values; {reasons}")
    if info["rows"] > info["invalid"] and not info["touching"]:
        _warn(
            f"no zone touches the raster. The zones are in {projection.name(zones.crs or found_crs)}, "
            f"and the raster is in {projection.name(found_crs)}"
        )
    result = _convert(table, zones, output)
    if output == "geopandas":
        crs = None if geometry_crs is None else projection.known(geometry_crs)
        result = result.set_geometry(list(zones.geometry), crs=crs)
    return result


def _is_raster(value):
    """Whether something can only be a raster, and not zones."""
    if isinstance(value, (str, os.PathLike)):
        return Path(str(value).split("?")[0]).suffix.lower() in RASTER_SUFFIXES
    return (
        isinstance(value, Source)
        or hasattr(value, "nodatavals")
        or type(value).__name__ in ("DataArray", "Dataset")
        or (isinstance(value, dict) and "location" in value)
    )


def _need(module, purpose):
    try:
        return importlib.import_module(module)
    except ImportError as error:
        package = module.split(".")[0]
        raise ImportError(f"{purpose} needs {package}, which is not installed") from error


def _warn(message):
    """Warn about the line that called this package."""
    ours = {os.path.dirname(__file__), os.path.dirname(contextlib.__file__)}
    frame, level = sys._getframe(1), 2
    while frame.f_back and os.path.dirname(frame.f_code.co_filename) in ours:
        frame, level = frame.f_back, level + 1
    warnings.warn(message, stacklevel=level)


def _check_names(columns, stats, bands):
    """Find columns that would be there twice before the work is done."""
    names = [f"band_{band}_{stat}" for band in bands for stat in stats] if len(bands) > 1 else stats
    classes = tuple(f"{name}_" for name in names if name.endswith(("frac", "class_count", "class_area")))
    for column in map(str, columns):
        if column in names or column.startswith(classes):
            raise ValueError(f"the zones have a column {column}, which is also the name of a statistic")


# Zones


class _Zones:
    def __init__(self, wkb=None, geojson=None, crs=None, index=None, columns=None, geometry=None):
        # The outlines: an Arrow array or a list of WKB, or a list of GeoJSON geometries.
        self.wkb, self.geojson = wkb, geojson
        # A pyproj object or text, or `None` if the CRS is not known.
        self.crs = crs
        # What describes the rows of the result: a pandas index, columns by name, and geometries.
        self.index, self.columns, self.geometry = index, columns or {}, geometry

    def shapes(self):
        """The zones as Shapely geometries."""
        if self.geometry is not None:
            return self.geometry
        shapely = _need("shapely", "a geometry")
        if self.wkb is None:
            return [None if zone is None else shapely.geometry.shape(zone) for zone in self.geojson]
        return shapely.from_wkb(_to_list(self.wkb))


def _read_zones(zones, layer, include):
    if isinstance(zones, (str, os.PathLike)):
        zones = _read_file(os.fspath(zones), layer, include)
    elif layer is not None:
        raise TypeError("layer needs the path of a file with zones")
    if isinstance(zones, _Zones):
        return zones
    if hasattr(getattr(zones, "geometry", None), "to_wkb"):
        return _from_geopandas(zones, include)
    if any(hasattr(zones, name) for name in ("column_names", "__arrow_c_stream__", "__arrow_c_array__")):
        return _from_arrow(zones, include)
    return _from_geometries(zones, include)


def _from_geopandas(frame, include):
    geometry = frame.geometry
    if include and not hasattr(frame, "columns"):
        raise ValueError("a GeoSeries has no columns to include")
    if include is True:
        include = [name for name in frame.columns if name != geometry.name]
    shapely = _need("shapely", "GeoPandas")
    return _Zones(
        # Heights are not needed.
        wkb=shapely.to_wkb(geometry.values, output_dimension=2).tolist(),
        crs=geometry.crs,
        index=geometry.index,
        columns={name: frame[name] for name in include},
        geometry=geometry,
    )


def _from_geometries(zones, include):
    """Zones from GeoJSON, or from geometries in any kind of list."""
    crs, index = getattr(zones, "crs", None), None
    if isinstance(getattr(zones, "geom_type", None), str) or isinstance(zones, (bytes, bytearray)):
        zones = [zones]
    elif isinstance(zones, dict):
        crs = ((zones.get("crs") or {}).get("properties") or {}).get("name")
        zones = zones["features"] if zones.get("type") == "FeatureCollection" else [zones]
    zones = [_plain_zone(zone) for zone in zones]
    features = [zone if isinstance(zone, dict) and "geometry" in zone else {"geometry": zone} for zone in zones]
    properties = [feature.get("properties") or {} for feature in features]
    if include is True:
        include = list(dict.fromkeys(itertools.chain.from_iterable(properties)))
    for name in include:
        if properties and not any(name in row for row in properties):
            raise ValueError(f"the zones have no property {name}")
    columns = {name: [row.get(name) for row in properties] for name in include}
    zones = [feature["geometry"] for feature in features]
    if any(isinstance(zone, dict) for zone in zones):
        return _Zones(geojson=zones, crs=crs, columns=columns)
    return _Zones(wkb=zones, crs=crs, columns=columns)


def _plain_zone(zone):
    """A geometry as WKB, or a geometry or feature as GeoJSON."""
    if zone is None or isinstance(zone, (dict, bytes)):
        return zone
    if isinstance(zone, bytearray):
        return bytes(zone)
    if isinstance(zone, str):
        shapely = _need("shapely", "WKT")
        return shapely.to_wkb(shapely.from_wkt(zone))
    if hasattr(zone, "geom_type") and hasattr(zone, "wkb"):
        return zone.wkb
    if hasattr(zone, "__geo_interface__"):
        return zone.__geo_interface__
    raise TypeError(f"a zone cannot be a {type(zone).__name__}")


def _from_arrow(data, include):
    """Zones from an Arrow table or array with WKB, or from anything that can be one."""
    pa = _need("pyarrow", "an Arrow table")
    # A pandas DataFrame or Series also names its rows.
    index = data.index if hasattr(data, "iloc") else None
    table = data
    if not hasattr(data, "column_names"):
        try:
            table = pa.table(data)
        except (TypeError, ValueError):
            if include:
                raise ValueError("one column of zones has no others to include") from None
            column = data if hasattr(data, "to_pylist") else pa.chunked_array(data)
            return _Zones(wkb=_plain_wkb(column), index=index)
    geo = json.loads((table.schema.metadata or {}).get(b"geo", b"{}"))
    name = geo.get("primary_column")
    if name not in table.column_names:
        known = [n for n in GEOMETRY_NAMES if n in table.column_names]
        known += [field.name for field in table.schema if "binary" in str(field.type)]
        if not known:
            raise ValueError(f"the table has no column with WKB, such as {GEOMETRY_NAMES[0]}")
        name = known[0]
    column = geo.get("columns", {}).get(name, {})
    if column.get("encoding", "WKB") != "WKB":
        raise ValueError(f"the geometries are stored as {column['encoding']}, and not as WKB")
    # In GeoParquet a column without a CRS has longitudes and latitudes, and null means unknown.
    crs = column.get("crs", LONGITUDE_LATITUDE) if column else None
    extension = (table.schema.field(name).metadata or {}).get(b"ARROW:extension:metadata")
    if crs is None and extension:
        crs = json.loads(extension).get("crs")
    return _from_table(table, name, json.dumps(crs) if isinstance(crs, dict) else crs, include, index)


def _from_table(table, name, crs, include, index=None):
    if include is True:
        include = [n for n in table.column_names if n != name]
    columns = {n: table.column(n) for n in include}
    return _Zones(wkb=_plain_wkb(table.column(name)), crs=crs, index=index, columns=columns)


def _plain_wkb(column):
    """One Arrow array of type binary or large_binary."""
    pa = _need("pyarrow", "an Arrow array")
    chunks = column.chunks if isinstance(column, pa.ChunkedArray) else [column]
    chunks = [getattr(chunk, "storage", chunk) for chunk in chunks]
    if len(chunks) == 1 and chunks[0].type in (pa.binary(), pa.large_binary()):
        return chunks[0]
    if not chunks:
        return pa.array([], type=pa.binary())
    return pa.concat_arrays([chunk.cast(pa.large_binary()) for chunk in chunks])


def _read_file(path, layer, include):
    suffix = Path(path).suffix.lower()
    if suffix in PARQUET_SUFFIXES and layer is None:
        pq = _need("pyarrow.parquet", "a Parquet file")
        # Next to a GDAL with its own copy of Arrow, pyarrow may be unable to open files by name.
        with _need("pyarrow", "a Parquet file").OSFile(str(path)) as file:
            geo = json.loads((pq.read_schema(file).metadata or {}).get(b"geo", b"{}"))
            name = geo.get("primary_column")
            if name and geo["columns"][name].get("encoding") != "WKB":
                return _need("geopandas", "a Parquet file without WKB").read_parquet(file)
            columns = None if include is True or not name else [name, *include]
            return _from_arrow(pq.read_table(file, columns=columns), include)
    try:
        import pyogrio
    except ImportError:
        if suffix in (".geojson", ".json"):
            zones = _from_geometries(json.loads(Path(path).read_text(encoding="utf-8")), include)
            zones.crs = zones.crs or LONGITUDE_LATITUDE
            return zones
        return _need("geopandas", "a vector file").read_file(path, layer=layer)
    meta, table = pyogrio.read_arrow(path, layer=layer, columns=None if include is True else include)
    return _from_table(table, meta["geometry_name"] or "wkb_geometry", meta["crs"], include)


# Coordinate reference systems


def _is_same_crs(engine, crs, raster_crs):
    """`None` if the engine cannot move zones from one to the other."""
    if projection.is_same(crs, raster_crs):
        return True
    try:
        return engine.call({"op": "compare_crs", "from": projection.text(crs), "to": raster_crs})["same"]
    except EngineError:
        return None


def _match_crs(engine, zones, raster_crs, reproject):
    """The CRS of the zones as the engine should know it."""
    same = zones.crs is None or _is_same_crs(engine, zones.crs, raster_crs)
    if same:
        return raster_crs
    if not reproject:
        raise ValueError(
            f"the zones are in {projection.name(zones.crs)}, but the raster is in {projection.name(raster_crs)}; "
            "pass reproject=True to move the zones to the CRS of the raster"
        )
    if same is None:
        _need("pyproj", f"moving zones from {projection.name(zones.crs)} to {projection.name(raster_crs)}")
    return projection.text(zones.crs)


# Rasters


@contextlib.contextmanager
def _open_raster(raster, raster_crs, zones_crs, transform, nodata):
    def assumed_crs(guess=None, fault=None):
        """The CRS of a raster that does not say it itself."""
        if raster_crs is not None:
            return projection.text(raster_crs)
        if fault is not None:
            raise ValueError(fault)
        if guess is not None or zones_crs is None:
            return guess or LOCAL_CRS
        _warn(f"the raster does not say its CRS. It is taken to be that of the zones, {projection.name(zones_crs)}")
        return projection.text(zones_crs)

    if transform is not None and (hasattr(raster, "dims") or not hasattr(raster, "__array__")):
        raise TypeError("transform is only for a NumPy array")
    if isinstance(raster, Source):
        raster._ensure_open()
        yield raster
        return
    with Engine() as engine, contextlib.ExitStack() as opened:
        if hasattr(raster, "nodatavals") and hasattr(raster, "read"):
            yield _from_rasterio(engine, raster, assumed_crs, nodata)
        elif hasattr(raster, "data_vars"):
            names = ", ".join(map(str, raster.data_vars))
            raise TypeError(f"a Dataset can hold several rasters; choose one of its variables: {names}")
        elif hasattr(raster, "dims") and hasattr(raster, "coords"):
            found = _file_of(raster)
            if found is None:
                yield _from_xarray(engine, raster, assumed_crs, nodata)
            else:
                yield _from_rasterio(engine, found[0], assumed_crs, nodata, found[1])
        elif hasattr(raster, "__array__"):
            if transform is None:
                raise TypeError("a NumPy array needs a transform, which says where its pixels are")
            crs = assumed_crs(zones_crs and projection.text(zones_crs))
            values = raster if isinstance(raster, _need("numpy", "an array").ndarray) else raster.__array__()
            yield reader.from_array(values, _geotransform(transform), crs, missing=nodata).register(engine)
        else:
            if isinstance(raster, (str, os.PathLike)):
                raster = {"location": os.fspath(raster)}
            if not isinstance(raster, dict):
                raise TypeError(f"a raster cannot be a {type(raster).__name__}")
            yield _from_file(engine, opened, raster, assumed_crs, nodata)


def _from_file(engine, opened, spec, assumed_crs, missing):
    """The raster at a path or URL, which rasterio reads if Skarve itself cannot."""
    try:
        return _from_location(engine, spec, assumed_crs)
    except EngineError as error:
        dataset = opened.enter_context(_open_with_rasterio(spec, error))
    return _read_dataset(engine, dataset, assumed_crs, missing, spec.get("crs"), spec.get("bands"))


def _open_with_rasterio(spec, error):
    """Open a raster that the engine cannot read, which is what `error` says."""
    location = str(spec.get("location", ""))
    # A name such as netcdf:file.nc:variable, but not a path on another drive of Windows.
    has_driver = re.match(r"\w{2,}:(?!//)", location) or location.startswith("/vsi")
    if not has_driver and not any(reason in str(error) for reason in OTHER_RASTERS):
        raise error
    if not spec.keys() <= {"location", "crs", "format", "variable", "bands"}:
        raise error
    try:
        import rasterio
    except ImportError:
        raise EngineError(f"{error}. More kinds of rasters can be used if rasterio is installed") from None
    if "variable" in spec:
        location = f"{spec.get('format', 'netcdf')}:{location}:{spec['variable']}"
    try:
        dataset = rasterio.open(location)
    except rasterio.errors.RasterioError as other:
        raise EngineError(f"{error}, and rasterio cannot read it either: {other}") from other
    if not dataset.count:
        names = ", ".join(dataset.subdatasets) or "none"
        dataset.close()
        raise EngineError(f"{location} can hold several rasters; choose one of them: {names}")
    return dataset


def _from_location(engine, raster, assumed_crs):
    """The raster in a source specification, which can be just its path or URL."""
    spec = dict(raster)
    locations = list(map(str, spec.get("locations") or [spec.get("location", "")]))
    kind = spec.get("format", "geotiff")
    is_skv = kind == "skv" or locations[0].split("?")[0].lower().endswith(".skv")
    if any(location.startswith(REMOTE) for location in locations):
        http = {**HTTP, **spec.get("http", {})}
        # Whoever writes such an address wants a connection that is not encrypted.
        http.setdefault("allow_http", any(location.startswith("http://") for location in locations))
        if kind in ("geotiff", "mosaic") and min(http["max_range_bytes"], http["cache_bytes"]) > FIRST_BYTES:
            http.setdefault("metadata_prefetch_bytes", FIRST_BYTES)
        spec["http"] = http
    if not is_skv and kind != "mosaic":
        spec.setdefault("allow_rotated", True)
    try:
        return engine.infuse(spec)
    except EngineError as error:
        if "crs" in spec or "does not say its CRS" not in str(error):
            raise
    return engine.infuse({**spec, "crs": assumed_crs()})


def _geotransform(transform):
    values = transform.to_gdal() if hasattr(transform, "to_gdal") else transform
    values = [float(value) for value in values]
    if len(values) != 6:
        raise ValueError("a transform is an Affine or a GDAL geotransform of 6 numbers")
    return values


def _from_rasterio(engine, dataset, assumed_crs, missing, bands=None):
    """An open dataset of rasterio, or some of its bands, which are counted from 0."""
    source = _from_file_of(engine, dataset, assumed_crs, bands)
    return source or _read_dataset(engine, dataset, assumed_crs, missing, bands=bands)


def _from_file_of(engine, dataset, assumed_crs, bands):
    """The file of a dataset of rasterio, if Skarve can read it itself, which is faster."""
    name = dataset.name or ""
    if dataset.mode != "r" or type(dataset).__name__ != "DatasetReader":
        return None
    if not name.startswith(REMOTE) and not os.path.isfile(name):
        return None
    try:
        source = _from_location(engine, {"location": name, "bands": bands}, assumed_crs)
    except EngineError:
        return None
    # The dataset can also be an overview of the file, or be opened with other options.
    raster, crs = source.metadata["metadata"], dataset.crs
    grid = raster["grid"]
    is_same = (
        (grid["width"], grid["height"]) == (dataset.width, dataset.height)
        and len(raster["bands"]) == len(range(dataset.count) if bands is None else bands)
        and all(map(math.isclose, grid["transform"], _geotransform(dataset.transform)))
        and (crs is None or projection.is_same(crs.to_string(), grid["crs"]))
    )
    return source if is_same else None


def _read_dataset(engine, dataset, assumed_crs, missing, crs=None, bands=None):
    """A dataset of rasterio that rasterio has to read."""
    if crs is None and dataset.crs:
        crs = dataset.crs.to_string()
    if crs is None:
        # NetCDF files often say only this.
        is_known = "degrees_east" in dataset.tags().values()
        crs = assumed_crs(LONGITUDE_LATITUDE if is_known else None)
    return reader.from_dataset(dataset, _geotransform(dataset.transform), crs, missing, bands).register(engine)


# What rioxarray keeps about a file that it reads when its values are needed.
RIOXARRAY_FILE = {
    "manager", "lock", "masked", "mask_and_scale", "vrt_params", "_shape", "_dtype", "_fill_value", "_unsigned_dtype",
}


def _file_of(data):
    """The dataset of rasterio and the bands of it that are in a DataArray of rioxarray, or `None`.

    This has to know how xarray and rioxarray work inside. If they change, there is always the way
    of reading that works with every DataArray.
    """
    import numpy as np

    array, bands = getattr(data.variable, "_data", None), slice(None)
    while hasattr(array, "array"):
        key = getattr(getattr(array, "key", None), "tuple", None)
        if key is not None:
            bands, *window = key
            if not all(isinstance(part, slice) and part == slice(None) for part in window):
                return None
        array = array.array
    if type(array).__name__ != "RasterioArrayWrapper" or vars(array).keys() != RIOXARRAY_FILE or data.ndim < 2:
        return None
    if array.vrt_params or array._unsigned_dtype is not None:
        return None
    dataset = array.manager.acquire()
    bands = np.atleast_1d(np.arange(dataset.count)[bands]).tolist()

    # What the array says can have been changed since.
    affine, (y, x) = dataset.transform, data.dims[-2:]
    for dim, size, step, start in ((x, dataset.width, affine.a, affine.c), (y, dataset.height, affine.e, affine.f)):
        if data.sizes[dim] != size or dim not in data.coords:
            return None
        places = np.asarray(data.coords[dim].values, dtype="f8")
        if np.abs(places - start - step * (np.arange(size) + 0.5)).max() > 0.01 * abs(step):
            return None
    crs = _xarray_crs(data)
    if (crs is None) != (dataset.crs is None) or crs and not projection.is_same(crs, dataset.crs.to_wkt()):
        return None
    nodata, (scales, offsets) = _xarray_nodata(data), _xarray_scales(data)
    if len(scales) != len(bands):
        return None
    for band, *numbers in zip(bands, scales, offsets):
        if numbers != ([1, 0] if array.mask_and_scale else [dataset.scales[band], dataset.offsets[band]]):
            return None
        flags = {flag.name for flag in dataset.mask_flag_enums[band]}
        # As text, in which NaN is equal to NaN.
        missing = {None if value is None else str(float(value)) for value in (nodata, dataset.nodatavals[band])}
        if not array.masked and (len(missing) > 1 or flags not in ({"all_valid"}, {"nodata"})):
            return None
    return dataset, bands


def _xarray_nodata(data):
    """The value that marks missing pixels of a DataArray."""
    import numpy as np

    # What was set through rioxarray belongs to this object, and not to arrays made from it.
    rio = getattr(data, "rio", None)
    if rio is not None and rio.nodata is not None:
        values = [rio.nodata]
    else:
        values = [data.attrs[name] for name in ("_FillValue", "missing_value", "nodata") if name in data.attrs]
    return np.asarray(values[0]).ravel()[0].item() if values else None


def _xarray_scales(data):
    """Scale and offset of each band of a DataArray with the dimensions band, row and column."""
    import numpy as np

    count = data.shape[0] if data.ndim > 2 else 1

    def each(one, several, default):
        # rioxarray gives a number for each band of the file if they differ.
        numbers = data.attrs.get(several)
        if numbers is None:
            return [float(data.attrs.get(one, default))] * count
        if "band" in data.coords:
            bands = np.atleast_1d(data.coords["band"].values)
            return [float(numbers[int(band) - 1]) for band in bands]
        return list(map(float, numbers))

    return each("scale_factor", "scales", 1.0), each("add_offset", "offsets", 0.0)


def _from_xarray(engine, data, assumed_crs, missing):
    np = _need("numpy", "a DataArray")
    x = _find_dimension(data, "X", ("x", "lon", "longitude", "easting", "xc", "rlon"), "longitude", "degrees_east")
    y = _find_dimension(data, "Y", ("y", "lat", "latitude", "northing", "yc", "rlat"), "latitude", "degrees_north")
    others = [dim for dim in data.dims if dim not in (x, y)]
    crs, nodata = _xarray_crs(data), _xarray_nodata(data)
    data = data.squeeze([dim for dim in others if data.sizes[dim] == 1])
    if data.ndim > 3:
        raise ValueError(f"besides {y} and {x} a raster can have one more dimension, and not {others}")
    data = data.transpose(..., y, x)

    transform = []
    for dim in (x, y):
        places = np.asarray(data.coords[dim].values, dtype="f8")
        if places.ndim != 1 or len(places) < 2:
            raise ValueError(f"the raster needs two or more coordinates along {dim}")
        step = (places[-1] - places[0]) / (len(places) - 1)
        # Coordinates are often rounded to a few digits, or stored as Float32.
        even = places[0] + step * np.arange(len(places))
        if not step or np.abs(places - even).max() > 0.01 * abs(step):
            raise ValueError(f"the coordinates along {dim} are not evenly spaced")
        transform += [places[0] - step / 2, step if dim == x else 0.0, 0.0 if dim == x else step]
    if crs is not None:
        crs = projection.text(crs)
    elif str(x).lower() in ("lon", "longitude"):
        crs = assumed_crs(LONGITUDE_LATITUDE)
    elif (described := _grid_mapping(data)) in (None, *data.coords):
        crs = assumed_crs()
    else:
        crs = assumed_crs(fault=(
            f"the CRS of the raster is described in the variable {described}, which is not part of it; "
            'open the file with decode_coords="all", or name the CRS with raster_crs'
        ))

    scales, offsets = _xarray_scales(data)
    # Values that are not in memory are read when they are needed.
    is_loaded = getattr(data.variable, "_in_memory", False)
    values, read = (data.values, reader.from_array) if is_loaded else (data.variable, reader.from_variable)
    return read(values, transform, crs, nodata, scales, offsets, missing).register(engine)


def _find_dimension(data, axis, names, standard_name, units):
    """Follows the names in use, and the CF conventions."""
    standard_names = (standard_name, f"grid_{standard_name}", f"projection_{axis.lower()}_coordinate")
    for dim in data.dims:
        attributes = data.coords[dim].attrs if dim in data.coords else {}
        if (
            str(dim).lower() in names
            or attributes.get("axis") == axis
            or attributes.get("standard_name") in standard_names
            or attributes.get("units") == units
        ):
            if dim not in data.coords:
                raise ValueError(f"the raster has no coordinates along {dim}")
            return dim
    raise ValueError(f"cannot tell which dimension of the raster is {axis.lower()}: {', '.join(map(str, data.dims))}")


def _grid_mapping(data):
    """Name of the variable that describes the CRS."""
    return data.encoding.get("grid_mapping", data.attrs.get("grid_mapping"))


def _xarray_crs(data):
    rio = getattr(data, "rio", None)
    if rio is not None and rio.crs is not None:
        return rio.crs.to_wkt()
    holders = [data.attrs]
    mapping = _grid_mapping(data) or "spatial_ref"
    if mapping in data.coords:
        holders.append(data.coords[mapping].attrs)
    for holder in holders:
        for name in ("crs_wkt", "spatial_ref", "crs", "proj4"):
            if isinstance(holder.get(name), str) and holder[name].strip():
                return holder[name]
        if "grid_mapping_name" in holder:
            return _need("pyproj", f"the CRS in {mapping}").CRS.from_cf(holder)
    return None


# The query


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


def _query(source, request, zones):
    """Returns the table in Arrow structures, and what the engine says about it. Ctrl-C stops it."""
    engine, blocks = source.engine, source.reader
    is_served = blocks is not None and not blocks.is_shared
    if not is_served and threading.current_thread() is not threading.main_thread():
        return _ask(source, request, zones)
    answers, is_answered = [], threading.Lock()

    def work():
        # What the engine uses belongs to this thread, which may outlive an interrupted call.
        try:
            answers.append(_ask(source, request, zones))
        except BaseException as error:
            answers.append(error)
        is_answered.release()
        if is_served:
            blocks.finish()

    is_answered.acquire()
    threading.Thread(target=work, name="skarve", daemon=True).start()
    try:
        if is_served:
            blocks.helpers = (request["threads"] or os.cpu_count() or 1) - 1 if blocks.open_again else 0
            blocks.serve(lambda: answers)
            blocks.wait()
        # Not Thread.join(): up to Python 3.12, an interrupt makes it take the thread for finished.
        while not answers:
            is_answered.acquire(timeout=0.1)
    except BaseException:
        while not answers:
            with contextlib.suppress(KeyboardInterrupt):
                engine.cancel()
                if is_served:
                    blocks.stop()
                is_answered.acquire(timeout=0.02)
        if isinstance(answers[0], tuple):
            _release_arrow_pair(*answers[0][0])
        if is_served:
            blocks.wait()
        raise
    if isinstance(answers[0], BaseException):
        raise answers[0]
    return answers[0]


def _ask(source, request, zones):
    engine, given, held = source.engine, (None, None), None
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
    if not response["ok"]:
        # What Python raised while it read the raster says more.
        raise source.reader and source.reader.error or EngineError(response["error"])
    return table, response["result"]


# Results


def _convert(table, zones, output):
    if output == "arrow":
        import pyarrow as pa

        batch = pa.RecordBatch._import_from_c(*map(ctypes.addressof, table))
        columns = {name: c if hasattr(c, "to_pylist") else pa.array(c) for name, c in zones.columns.items()}
        return pa.table({**columns, **dict(zip(batch.schema.names, batch.columns))})
    try:
        if output == "records":
            columns = {name: _to_list(values) for name, values in zones.columns.items()}
            for name, values in _columns(table):
                columns[name] = [None if value != value else value for value in values]
            return [dict(zip(columns, row)) for row in zip(*columns.values())]
        np = _need("numpy", f"output={output!r}")
        # Copies, because the memory of the engine is given back.
        columns = {name: np.array(values) for name, values in _columns(table)}
    finally:
        _release_arrow_pair(*table)
    if output == "numpy":
        return {**{name: np.asarray(_to_list(values)) for name, values in zones.columns.items()}, **columns}
    if output == "polars":
        import polars as pl

        included = [pl.Series(name, _to_list(values)) for name, values in zones.columns.items()]
        return pl.DataFrame([*included, *(pl.Series(name, c, nan_to_null=True) for name, c in columns.items())])

    module = importlib.import_module(output)
    included = {name: c.to_pandas() if hasattr(c, "to_pandas") else c for name, c in zones.columns.items()}
    # Without their own index, so that rows are not looked up in another order.
    included = {name: getattr(c, "array", c) for name, c in included.items()}
    frame = module.GeoDataFrame if output == "geopandas" else module.DataFrame
    return frame({**included, **columns}, index=zones.index)


def _columns(table):
    """Name and values of each column. The values are in memory of the engine."""
    values, schema = table
    schemas = ctypes.cast(schema.children, ctypes.POINTER(ctypes.POINTER(_ArrowSchema)))
    children = ctypes.cast(values.children, ctypes.POINTER(ctypes.POINTER(_ArrowArray)))
    for i in range(schema.n_children):
        buffers = ctypes.cast(children[i].contents.buffers, ctypes.POINTER(ctypes.c_void_p))
        name = schemas[i].contents.name.decode()
        yield name, (ctypes.c_double * values.length).from_address(buffers[1] or 0)


def _to_list(values):
    return values.to_pylist() if hasattr(values, "to_pylist") else list(values)

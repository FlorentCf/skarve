"""Statistics of the pixels in many zones, with one call."""
from __future__ import annotations

import array
import contextlib
import csv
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

OUTPUTS = ("pandas", "geopandas", "polars", "arrow", "numpy", "records", "geojson")
FILE_OUTPUTS = {".csv", ".parquet", ".geoparquet", ".pq", ".geojson", ".json", ".gpkg", ".fgb", ".shp"}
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
        `skarve.Source`, an open rasterio dataset, an xarray DataArray or Dataset, a NumPy array
        together with `transform`, or a list/dict stack of multiple rasters. Aligned rasters in a
        stack share one polygon-coverage pass.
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
        columns are named like `band_2_mean`. For a named stack (dict or xarray Dataset), may also
        be a dict mapping raster name to band selection.
    weights
        Number of the band that holds the weights of the pixels, `"area"` to weigh each pixel by
        its area on the ground, or another aligned raster (path, URL, `skarve.Source`, rasterio
        dataset, xarray DataArray, or NumPy array).
    weights_band
        1-based band number inside an external multi-band weights raster (defaults to 1 on
        single-band weights rasters).
    weights_transform
        Affine or 6-element GDAL geotransform for a NumPy `weights` array (defaults to the value
        raster's transform).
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
        dictionary of arrays, "records" for a list of dictionaries, "geojson" for a GeoJSON
        FeatureCollection dict, or a file path ending in `.csv`, `.parquet`, `.geoparquet`,
        `.geojson`, `.gpkg`, `.fgb`, or `.shp` (writes the file and returns its `Path`).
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
    output_mode, output_path = _parse_output(output)
    _check_output_deps(output_mode, output_path)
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
    geometry_crs = zones.crs
    if output_mode == "geopandas":
        # They may be moved later.
        zones.geometry = zones.shapes()
    nodata = [] if nodata is None else list(nodata) if hasattr(nodata, "__iter__") else [nodata]

    stack_items = _as_raster_stack(raster)
    if stack_items is not None:
        result = _run_stack(
            zones=zones,
            items=stack_items,
            stats=stats,
            bands=bands,
            weights=weights,
            weights_band=weights_band,
            weights_transform=weights_transform,
            nodata=nodata,
            reproject=reproject,
            invalid=invalid,
            output_mode=output_mode,
            transform=transform,
            raster_crs=raster_crs,
            threads=threads,
            geometry_crs=geometry_crs,
        )
        return _write_output_file(result, output_path) if output_path is not None else result

    with _open_raster_and_weights(
        raster, raster_crs, zones.crs, transform, nodata, weights, weights_band, weights_transform
    ) as (source, weights_arg, weights_source):
        found_crs = source.metadata["metadata"]["grid"]["crs"]
        if raster_crs is not None and not _is_same_crs(source.engine, raster_crs, found_crs):
            raise ValueError(
                f"the raster is in {projection.name(found_crs)}, and not in {projection.name(raster_crs)}"
            )
        selected_bands = _normalize_bands(bands, len(source.metadata["metadata"]["bands"]))
        _check_names(zones.columns, stats, selected_bands)
        request = {
            "source": source.id,
            "crs": _match_crs(source.engine, zones, found_crs, reproject),
            "statistics": stats,
            "bands": selected_bands,
            "weights": weights_arg,
            # NaN and infinity cannot be written in JSON, and always count as missing.
            "nodata": [value for value in map(float, nodata) if value - value == 0],
            "reproject": bool(reproject),
            "invalid": invalid,
            "threads": threads,
        }
        readers = _collect_readers(source, weights_source)
        table, info = _query(source, request, zones, extra_readers=readers)
    _emit_warnings(info, zones, found_crs)
    result = _convert(table, zones, output_mode, geometry_crs=geometry_crs)
    return _write_output_file(result, output_path) if output_path is not None else result


def _parse_output(output):
    if isinstance(output, os.PathLike):
        path = Path(output)
        suffix = path.suffix.lower()
        if suffix not in FILE_OUTPUTS:
            raise ValueError(
                f"unknown output file format {suffix!r}; supported extensions are {', '.join(sorted(FILE_OUTPUTS))}"
            )
        return _file_output_mode(suffix), path
    if isinstance(output, str):
        if output in OUTPUTS:
            return output, None
        suffix = Path(output).suffix.lower()
        if suffix in FILE_OUTPUTS:
            return _file_output_mode(suffix), Path(output)
    raise ValueError(f"unknown output {output!r}; possible are {', '.join(OUTPUTS)}")


def _file_output_mode(suffix):
    if suffix == ".csv":
        return "records"
    if suffix in (".geojson", ".json"):
        return "geojson"
    if suffix in (".parquet", ".pq"):
        return "arrow"
    return "geopandas"


def _check_output_deps(output_mode, output_path):
    if output_mode not in ("numpy", "records", "geojson"):
        # Better now than after the work is done.
        _need({"arrow": "pyarrow"}.get(output_mode, output_mode), f"output={output_mode!r}")
    if output_path is not None and output_path.suffix.lower() in (".parquet", ".pq"):
        _need("pyarrow.parquet", f"output={str(output_path)!r}")


def _normalize_bands(bands, count):
    if bands is None:
        return list(range(1, count + 1))
    if hasattr(bands, "__index__"):
        return [operator.index(bands)]
    return [operator.index(band) for band in bands]


def _emit_warnings(info, zones, found_crs):
    if info["invalid"]:
        reasons = "; ".join(f"zone {index}: {reason}" for index, reason in info["faults"])
        zones_are = (
            "1 zone is not valid and has"
            if info["invalid"] == 1
            else f"{info['invalid']} zones are not valid and have"
        )
        _warn(f"{zones_are} no values; {reasons}")
    if info["rows"] > info["invalid"] and not info["touching"]:
        _warn(
            f"no zone touches the raster. The zones are in {projection.name(zones.crs or found_crs)}, "
            f"and the raster is in {projection.name(found_crs)}"
        )


def _is_raster(value):
    """Whether something can only be a raster, and not zones."""
    if isinstance(value, (str, os.PathLike)):
        return Path(str(value).split("?")[0]).suffix.lower() in RASTER_SUFFIXES
    if isinstance(value, (list, tuple)) and value:
        return _is_raster(value[0])
    if isinstance(value, dict):
        if "location" in value or "locations" in value:
            return True
        if value and "type" not in value and "coordinates" not in value:
            first = next(iter(value.values()))
            return _is_raster(first)
    return (
        isinstance(value, Source)
        or hasattr(value, "nodatavals")
        or type(value).__name__ in ("DataArray", "Dataset")
    )


def _as_raster_stack(raster):
    """Return a list of `(prefix, raster)` entries if `raster` is a multi-raster stack, else None."""
    if hasattr(raster, "data_vars"):
        spatial = [(str(name), raster[name]) for name in raster.data_vars if getattr(raster[name], "ndim", 0) >= 2]
        if not spatial:
            names = ", ".join(map(str, raster.data_vars))
            raise TypeError(f"a Dataset can hold several rasters; choose one of its variables: {names}")
        return spatial
    if isinstance(raster, dict):
        if "location" in raster or "locations" in raster:
            return None
        if not raster:
            raise ValueError("raster stack cannot be empty")
        return [(str(name), item) for name, item in raster.items()]
    if isinstance(raster, (list, tuple)):
        if not raster:
            raise ValueError("raster stack cannot be empty")
        names = []
        seen = {}
        for i, item in enumerate(raster):
            if isinstance(item, (str, os.PathLike)):
                raw_path = str(item).split("?")[0].rstrip("/\\")
                base = Path(raw_path).stem or f"raster_{i + 1}"
            elif isinstance(item, dict) and isinstance(item.get("location"), str):
                base = Path(item["location"].split("?")[0].rstrip("/\\")).stem or f"raster_{i + 1}"
            else:
                base = f"raster_{i + 1}"
            count = seen.get(base, 0) + 1
            seen[base] = count
            names.append(base if count == 1 else f"{base}_{count}")
        return list(zip(names, raster))
    return None


def _is_weights_raster(weights):
    if weights is None or (isinstance(weights, str) and weights == "area"):
        return False
    if isinstance(weights, bool):
        raise TypeError("weights cannot be a bool")
    if hasattr(weights, "__index__") and not hasattr(weights, "ndim"):
        return False
    if isinstance(weights, str):
        return bool(
            weights.startswith(REMOTE)
            or os.path.exists(weights)
            or Path(weights.split("?")[0]).suffix.lower() in RASTER_SUFFIXES
            or "/" in weights
            or os.sep in weights
            or re.match(r"\w{2,}:(?!//)", weights)
        )
    return True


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


def _check_names(columns, stats, bands, prefix=None):
    """Find columns that would be there twice before the work is done."""
    if prefix is not None:
        names = [f"{prefix}_band_{band}_{stat}" for band in bands for stat in stats] if len(bands) > 1 else [f"{prefix}_{stat}" for stat in stats]
    else:
        names = [f"band_{band}_{stat}" for band in bands for stat in stats] if len(bands) > 1 else stats
    classes = tuple(f"{name}_" for name in names if name.endswith(("frac", "class_count", "class_area", "class_weight")))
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


def _assumed_crs_fn(raster_crs, zones_crs):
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

    return assumed_crs


def _open_in_engine(engine, opened, raster, raster_crs, zones_crs, transform, nodata, *, default_transform=None):
    assumed_crs = _assumed_crs_fn(raster_crs, zones_crs)
    if transform is not None and (hasattr(raster, "dims") or not hasattr(raster, "__array__")):
        raise TypeError("transform is only for a NumPy array")
    if hasattr(raster, "nodatavals") and hasattr(raster, "read"):
        return _from_rasterio(engine, raster, assumed_crs, nodata)
    if hasattr(raster, "data_vars"):
        names = ", ".join(map(str, raster.data_vars))
        raise TypeError(f"a Dataset can hold several rasters; choose one of its variables: {names}")
    if hasattr(raster, "dims") and hasattr(raster, "coords"):
        found = _file_of(raster)
        if found is None:
            return _from_xarray(engine, raster, assumed_crs, nodata)
        return _from_rasterio(engine, found[0], assumed_crs, nodata, found[1])
    if hasattr(raster, "__array__"):
        used_transform = default_transform if transform is None else transform
        if used_transform is None:
            raise TypeError("a NumPy array needs a transform, which says where its pixels are")
        crs = assumed_crs(zones_crs and projection.text(zones_crs))
        values = raster if isinstance(raster, _need("numpy", "an array").ndarray) else raster.__array__()
        return reader.from_array(values, _geotransform(used_transform), crs, missing=nodata).register(engine)
    if isinstance(raster, (str, os.PathLike)):
        raster = {"location": os.fspath(raster)}
    if not isinstance(raster, dict):
        raise TypeError(f"a raster cannot be a {type(raster).__name__}")
    return _from_file(engine, opened, raster, assumed_crs, nodata)


def _open_weights_in_engine(
    engine, opened, weights, weights_band, weights_transform, value_source, raster_crs, zones_crs
):
    if not _is_weights_raster(weights):
        if weights_band is not None:
            raise ValueError("weights_band requires a weights raster")
        if weights_transform is not None:
            raise TypeError("weights_transform requires a NumPy weights array")
        return (weights if weights is None or isinstance(weights, str) else operator.index(weights)), None
    if isinstance(weights, Source):
        weights._ensure_open()
        if weights.engine is not engine:
            raise ValueError("weights Source must belong to the same Engine as raster")
        w_source = weights
    else:
        value_grid = value_source.metadata["metadata"]["grid"]
        w_crs = value_grid["crs"] if raster_crs is None else raster_crs
        w_source = _open_in_engine(
            engine,
            opened,
            weights,
            None,
            w_crs,
            weights_transform,
            [],
            default_transform=value_grid["transform"],
        )
    w_bands = len(w_source.metadata["metadata"]["bands"])
    if weights_band is None:
        if w_bands != 1:
            raise ValueError(f"the weights raster has {w_bands} bands; pass weights_band=1..{w_bands}")
        w_band = 1
    else:
        w_band = operator.index(weights_band)
    return {"source": w_source.id, "band": w_band}, w_source


@contextlib.contextmanager
def _open_raster_and_weights(
    raster, raster_crs, zones_crs, transform, nodata, weights, weights_band, weights_transform
):
    if isinstance(raster, Source):
        raster._ensure_open()
        with contextlib.ExitStack() as opened:
            weights_arg, weights_source = _open_weights_in_engine(
                raster.engine, opened, weights, weights_band, weights_transform, raster, raster_crs, zones_crs
            )
            owned_weights = weights_source is not None and weights_source is not weights
            try:
                yield raster, weights_arg, weights_source
            finally:
                if owned_weights:
                    with contextlib.suppress(Exception):
                        weights_source.close()
        return
    if isinstance(weights, Source):
        weights._ensure_open()
        engine = weights.engine
        with contextlib.ExitStack() as opened:
            source = _open_in_engine(engine, opened, raster, raster_crs, zones_crs, transform, nodata)
            try:
                weights_arg, weights_source = _open_weights_in_engine(
                    engine, opened, weights, weights_band, weights_transform, source, raster_crs, zones_crs
                )
                yield source, weights_arg, weights_source
            finally:
                with contextlib.suppress(Exception):
                    source.close()
        return
    with Engine() as engine, contextlib.ExitStack() as opened:
        source = _open_in_engine(engine, opened, raster, raster_crs, zones_crs, transform, nodata)
        weights_arg, weights_source = _open_weights_in_engine(
            engine, opened, weights, weights_band, weights_transform, source, raster_crs, zones_crs
        )
        yield source, weights_arg, weights_source


def _grid_alignment_key(engine, grid):
    return (
        int(grid["width"]),
        int(grid["height"]),
        tuple(round(float(v), 12) for v in grid["transform"]),
        str(grid["crs"]),
    )


def _same_grid(engine, a, b):
    if a["width"] != b["width"] or a["height"] != b["height"]:
        return False
    ta, tb = a["transform"], b["transform"]
    sx = math.hypot(ta[1], ta[4]) or 1e-300
    sy = math.hypot(ta[2], ta[5]) or 1e-300
    if (
        abs(tb[1] - ta[1]) > 1e-12 * sx
        or abs(tb[4] - ta[4]) > 1e-12 * sx
        or abs(tb[2] - ta[2]) > 1e-12 * sy
        or abs(tb[5] - ta[5]) > 1e-12 * sy
    ):
        return False
    det = ta[1] * ta[5] - ta[2] * ta[4]
    if not det:
        return False
    dx, dy = tb[0] - ta[0], tb[3] - ta[3]
    px = (ta[5] * dx - ta[2] * dy) / det
    py = (-ta[4] * dx + ta[1] * dy) / det
    if abs(px) > 1e-7 or abs(py) > 1e-7:
        return False
    return bool(_is_same_crs(engine, a["crs"], b["crs"]))


def _item_bands(bands, name, count):
    if isinstance(bands, dict):
        selected = bands.get(name)
    else:
        selected = bands
    return _normalize_bands(selected, count)


def _rename_stack_columns(raw_columns, group_items, global_bands):
    """Map engine column names (`band_k_stat` or `stat`) to `<prefix>_<stat>` / `<prefix>_band_<b>_<stat>`."""
    band_owner = {}
    for prefix, selected_local, global_indices in group_items:
        multi = len(selected_local) > 1
        for local_b, global_b in zip(selected_local, global_indices):
            band_owner[global_b] = (prefix, local_b, multi)
    single_global = len(global_bands) == 1
    out = []
    for col_name, col_values in raw_columns:
        if single_global:
            prefix, local_b, multi = band_owner[global_bands[0]]
            new_name = f"{prefix}_band_{local_b}_{col_name}" if multi else f"{prefix}_{col_name}"
        else:
            match = re.match(r"^band_(\d+)_(.+)$", col_name)
            if not match:
                raise EngineError(f"unexpected stacked column name {col_name!r}")
            g_band = int(match.group(1))
            rest = match.group(2)
            prefix, local_b, multi = band_owner[g_band]
            new_name = f"{prefix}_band_{local_b}_{rest}" if multi else f"{prefix}_{rest}"
        out.append((new_name, col_values))
    return out


def _register_stack(engine, sources, consume):
    engine._source_sequence += 1
    stack_id = f"__skarve_stack_{id(sources)}_{engine._source_sequence}"
    source_ids = [s.id for s in sources]
    meta = engine.call({"op": "register_stack", "id": stack_id, "sources": source_ids, "consume": bool(consume)})
    if consume:
        transferred = []
        for sid in dict.fromkeys(source_ids):
            transferred.extend(engine._pinned_arrays.pop(sid, []))
        if transferred:
            engine._pinned_arrays.setdefault(stack_id, []).extend(transferred)
    stacked = Source(engine, stack_id, meta)
    readers = [r for s in sources for r in _collect_readers(s)]
    if readers:
        stacked._stack_readers = readers
    return stacked


def _try_parallel_file_stack(engine, items, raster_crs, zones_crs):
    """Fast path: open all plain local/remote files in parallel via Rust `format='stack'`."""
    if len(items) < 2:
        return None
    paths = []
    for _, item in items:
        if not isinstance(item, (str, os.PathLike)):
            return None
        loc = os.fspath(item)
        if re.match(r"\w{2,}:(?!//)", loc) or loc.startswith("/vsi"):
            return None
        paths.append(loc)
    assumed_crs = _assumed_crs_fn(raster_crs, zones_crs)
    try:
        return _from_location(engine, {"format": "stack", "locations": paths}, assumed_crs)
    except EngineError:
        return None


def _run_stack(
    *,
    zones,
    items,
    stats,
    bands,
    weights,
    weights_band,
    weights_transform,
    nodata,
    reproject,
    invalid,
    output_mode,
    transform,
    raster_crs,
    threads,
    geometry_crs,
):
    if isinstance(bands, dict):
        unknown = set(bands) - {name for name, _ in items}
        if unknown:
            raise ValueError(f"bands names unknown rasters: {', '.join(sorted(unknown))}")
    if _is_weights_raster(weights) and isinstance(weights, Source):
        weights._ensure_open()

    # Check if caller supplied existing Source handles (possibly on one shared Engine or multiple).
    caller_engines = {
        item.engine for _, item in items if isinstance(item, Source)
    }
    if isinstance(weights, Source):
        caller_engines.add(weights.engine)
    shared_engine = next(iter(caller_engines)) if len(caller_engines) == 1 else None

    # Keep columns per original item index so output preserves caller's stack order.
    item_columns = {}
    nodata_json = [value for value in map(float, nodata) if value - value == 0]
    total_invalid = 0
    first_faults = []
    any_touching = False
    first_found_crs = None
    rows_count = 0

    with contextlib.ExitStack() as cleanup:
        engine = shared_engine if shared_engine is not None else cleanup.enter_context(Engine())
        opened_files = cleanup.enter_context(contextlib.ExitStack())
        temp_sources = []

        def close_temps():
            while temp_sources:
                src = temp_sources.pop()
                if shared_engine is not None:
                    with contextlib.suppress(Exception):
                        src.close()

        cleanup.callback(close_temps)

        # Fast path: all plain paths/URLs on the same grid opened in parallel inside Rust StackSource.
        parallel_stack = None
        if not caller_engines and transform is None:
            parallel_stack = _try_parallel_file_stack(engine, items, raster_crs, zones.crs)

        if parallel_stack is not None:
            found_crs = parallel_stack.metadata["metadata"]["grid"]["crs"]
            first_found_crs = found_crs
            if raster_crs is not None and not _is_same_crs(engine, raster_crs, found_crs):
                raise ValueError(
                    f"the raster is in {projection.name(found_crs)}, and not in {projection.name(raster_crs)}"
                )
            counts = parallel_stack.metadata["access_layout"]["member_band_counts"]
            group_items = []
            global_bands = []
            offset = 0
            for (prefix, _), count in zip(items, counts):
                sel = _item_bands(bands, prefix, count)
                _check_names(zones.columns, stats, sel, prefix=prefix)
                g_sel = [offset + b for b in sel]
                group_items.append((prefix, sel, g_sel))
                global_bands.extend(g_sel)
                offset += count
            weights_arg, weights_source = _open_weights_in_engine(
                engine, opened_files, weights, weights_band, weights_transform, parallel_stack, raster_crs, zones.crs
            )
            request = {
                "source": parallel_stack.id,
                "crs": _match_crs(engine, zones, found_crs, reproject),
                "statistics": stats,
                "bands": global_bands,
                "weights": weights_arg,
                "nodata": nodata_json,
                "reproject": bool(reproject),
                "invalid": invalid,
                "threads": threads,
            }
            table, info = _query(
                parallel_stack, request, zones, extra_readers=_collect_readers(parallel_stack, weights_source)
            )
            rows_count = info["rows"]
            total_invalid = info["invalid"]
            first_faults = info["faults"]
            any_touching = bool(info["touching"])
            try:
                raw_cols = _extract_arrow_columns(table, output_mode)
            finally:
                _release_arrow_pair(*table)
            renamed = _rename_stack_columns(raw_cols, group_items, global_bands)
            _emit_warnings(
                {"rows": rows_count, "invalid": total_invalid, "faults": first_faults, "touching": any_touching},
                zones,
                first_found_crs,
            )
            return _convert_named_columns(renamed, zones, output_mode, geometry_crs=geometry_crs)

        # General path: open items, fold aligned members into Rust StackSources (so coverage runs
        # once per distinct grid and session reader count stays bounded), and query each group.
        groups = []  # list of dicts: engine, grid, members [(idx, prefix, src, owned, sel_local)]
        for idx, (prefix, item) in enumerate(items):
            if isinstance(item, Source):
                item._ensure_open()
                src, owned = item, False
                item_engine = item.engine
            else:
                src = _open_in_engine(engine, opened_files, item, raster_crs, zones.crs, transform, nodata)
                owned = True
                temp_sources.append(src)
                item_engine = engine
            meta = src.metadata["metadata"]
            grid = meta["grid"]
            found_crs = grid["crs"]
            if raster_crs is not None and not _is_same_crs(item_engine, raster_crs, found_crs):
                raise ValueError(
                    f"the raster is in {projection.name(found_crs)}, and not in {projection.name(raster_crs)}"
                )
            sel = _item_bands(bands, prefix, len(meta["bands"]))
            _check_names(zones.columns, stats, sel, prefix=prefix)

            target_group = None
            for grp in groups:
                if grp["engine"] is item_engine and _same_grid(item_engine, grp["grid"], grid):
                    target_group = grp
                    break
            if target_group is None:
                target_group = {"engine": item_engine, "grid": grid, "members": []}
                groups.append(target_group)
            target_group["members"].append((idx, prefix, src, owned, sel))

            # Fold internally-owned aligned members early so >30 rasters never hit the 32-reader cap.
            owned_in_group = [m for m in target_group["members"] if m[3]]
            if len(owned_in_group) >= 16:
                _fold_owned_group(target_group, temp_sources)

        ordered_columns = []
        for grp in groups:
            grp_engine = grp["engine"]
            members = grp["members"]
            if len(members) == 1:
                _, prefix, src, _, sel = members[0]
                query_source = src
                if hasattr(src, "_folded_items"):
                    group_items = list(src._folded_items)
                    global_bands = [b for _, _, g_sel in group_items for b in g_sel]
                else:
                    group_items = [(prefix, sel, list(sel))]
                    global_bands = list(sel)
            else:
                all_owned = all(m[3] for m in members)
                query_source = _register_stack(grp_engine, [m[2] for m in members], consume=all_owned)
                if all_owned:
                    consumed = {m[2] for m in members}
                    temp_sources[:] = [s for s in temp_sources if s not in consumed]
                temp_sources.append(query_source)
                group_items = []
                global_bands = []
                offset = 0
                for _, prefix, src, _, sel in members:
                    if hasattr(src, "_folded_items"):
                        for f_prefix, f_sel, f_offsets in src._folded_items:
                            g_sel = [offset + b for b in f_offsets]
                            group_items.append((f_prefix, f_sel, g_sel))
                            global_bands.extend(g_sel)
                    else:
                        g_sel = [offset + b for b in sel]
                        group_items.append((prefix, sel, g_sel))
                        global_bands.extend(g_sel)
                    offset += len(src.metadata["metadata"]["bands"])

            found_crs = query_source.metadata["metadata"]["grid"]["crs"]
            if first_found_crs is None:
                first_found_crs = found_crs
            weights_arg, weights_source = _open_weights_in_engine(
                grp_engine, opened_files, weights, weights_band, weights_transform, query_source, raster_crs, zones.crs
            )
            if weights_source is not None and weights_source is not weights:
                temp_sources.append(weights_source)
            request = {
                "source": query_source.id,
                "crs": _match_crs(grp_engine, zones, found_crs, reproject),
                "statistics": stats,
                "bands": global_bands,
                "weights": weights_arg,
                "nodata": nodata_json,
                "reproject": bool(reproject),
                "invalid": invalid,
                "threads": threads,
            }
            table, info = _query(
                query_source, request, zones, extra_readers=_collect_readers(query_source, weights_source)
            )
            rows_count = info["rows"]
            total_invalid = max(total_invalid, info["invalid"])
            if not first_faults and info["faults"]:
                first_faults = info["faults"]
            any_touching = any_touching or bool(info["touching"])
            try:
                raw_cols = _extract_arrow_columns(table, output_mode)
            finally:
                _release_arrow_pair(*table)
            renamed = _rename_stack_columns(raw_cols, group_items, global_bands)
            by_prefix = {}
            for col_name, col_vals in renamed:
                # Match column back to its prefix (longest prefix wins if one is a prefix of another).
                owner_prefix = max(
                    (p for p, _, _ in group_items if col_name.startswith(f"{p}_")),
                    key=len,
                )
                by_prefix.setdefault(owner_prefix, []).append((col_name, col_vals))
            for prefix, _, _ in group_items:
                item_columns[prefix] = by_prefix.get(prefix, [])

        for prefix, _ in items:
            ordered_columns.extend(item_columns.get(prefix, []))

    _emit_warnings(
        {"rows": rows_count, "invalid": total_invalid, "faults": first_faults, "touching": any_touching},
        zones,
        first_found_crs or LOCAL_CRS,
    )
    return _convert_named_columns(ordered_columns, zones, output_mode, geometry_crs=geometry_crs)


def _fold_owned_group(group, temp_sources):
    """Collapse internally-owned members of an aligned group into one StackSource."""
    owned = [m for m in group["members"] if m[3]]
    borrowed = [m for m in group["members"] if not m[3]]
    if len(owned) < 2:
        return
    engine = group["engine"]
    sources = [m[2] for m in owned]
    folded = _register_stack(engine, sources, consume=True)
    consumed = set(sources)
    temp_sources[:] = [s for s in temp_sources if s not in consumed]
    temp_sources.append(folded)
    folded_items = []
    offset = 0
    for _, prefix, src, _, sel in owned:
        if hasattr(src, "_folded_items"):
            for f_prefix, f_sel, f_offsets in src._folded_items:
                folded_items.append((f_prefix, f_sel, [offset + b for b in f_offsets]))
        else:
            folded_items.append((prefix, sel, [offset + b for b in sel]))
        offset += len(src.metadata["metadata"]["bands"])
    folded._folded_items = folded_items
    first_idx, first_prefix = owned[0][0], owned[0][1]
    group["members"] = [*borrowed, (first_idx, first_prefix, folded, True, list(range(1, offset + 1)))]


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
        if kind in ("geotiff", "mosaic", "stack") and min(http["max_range_bytes"], http["cache_bytes"]) > FIRST_BYTES:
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


def _collect_readers(*sources):
    """Return all unique Python `Reader` objects owned by `sources` (including stacked members)."""
    found = []
    seen = set()
    for src in sources:
        if src is None:
            continue
        candidates = []
        if getattr(src, "reader", None) is not None:
            candidates.append(src.reader)
        if hasattr(src, "_stack_readers"):
            candidates.extend(src._stack_readers)
        for rdr in candidates:
            if id(rdr) not in seen:
                seen.add(id(rdr))
                found.append(rdr)
    return found


def _query(source, request, zones, *, extra_readers=None):
    """Returns the table in Arrow structures, and what the engine says about it. Ctrl-C stops it."""
    engine = source.engine
    readers = extra_readers if extra_readers is not None else _collect_readers(source)
    served = [rdr for rdr in readers if not rdr.is_shared]
    is_served = bool(served)
    if not is_served and threading.current_thread() is not threading.main_thread():
        return _ask(source, request, zones, readers)
    server = None
    if len(served) == 1:
        server = served[0]
    elif len(served) > 1:
        server = reader._MultiServer(served)
    answers, is_answered = [], threading.Lock()

    def work():
        # What the engine uses belongs to this thread, which may outlive an interrupted call.
        try:
            answers.append(_ask(source, request, zones, readers))
        except BaseException as error:
            answers.append(error)
        is_answered.release()
        if server is not None:
            server.finish()

    is_answered.acquire()
    threading.Thread(target=work, name="skarve", daemon=True).start()
    try:
        if server is not None:
            if len(served) == 1:
                server.helpers = (request["threads"] or os.cpu_count() or 1) - 1 if server.open_again else 0
            server.serve(lambda: answers)
            server.wait()
        # Not Thread.join(): up to Python 3.12, an interrupt makes it take the thread for finished.
        while not answers:
            is_answered.acquire(timeout=0.1)
    except BaseException:
        while not answers:
            with contextlib.suppress(KeyboardInterrupt):
                engine.cancel()
                if server is not None:
                    server.stop()
                is_answered.acquire(timeout=0.02)
        if isinstance(answers[0], tuple):
            _release_arrow_pair(*answers[0][0])
        if server is not None:
            server.wait()
        raise
    if isinstance(answers[0], BaseException):
        raise answers[0]
    return answers[0]


def _ask(source, request, zones, readers=()):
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
        reader_error = next((r.error for r in readers if r.error is not None), None)
        raise reader_error or EngineError(response["error"])
    return table, response["result"]


# Results


def _extract_arrow_columns(table, output_mode):
    """Copy Arrow C Data Interface columns out before releasing native buffers."""
    if output_mode in ("records", "geojson"):
        return [(name, [None if value != value else value for value in values]) for name, values in _columns(table)]
    np = _need("numpy", f"output={output_mode!r}")
    return [(name, np.array(values)) for name, values in _columns(table)]


def _geojson_geometries(zones):
    if zones.geojson is not None:
        return list(zones.geojson)
    shapely = _need("shapely", "output='geojson'")
    return [None if shape is None else shapely.geometry.mapping(shape) for shape in zones.shapes()]


def _convert_named_columns(named_columns, zones, output, *, geometry_crs=None):
    if output == "arrow":
        import pyarrow as pa

        columns = {name: c if hasattr(c, "to_pylist") else pa.array(c) for name, c in zones.columns.items()}
        for name, values in named_columns:
            columns[name] = pa.array(values, from_pandas=True)
        return pa.table(columns)
    if output == "records":
        columns = {name: _to_list(values) for name, values in zones.columns.items()}
        for name, values in named_columns:
            columns[name] = values if isinstance(values, list) else [None if v != v else float(v) for v in values]
        if not columns:
            return [{} for _ in range(len(zones.geojson or zones.wkb or []))]
        return [dict(zip(columns, row)) for row in zip(*columns.values())]
    if output == "geojson":
        geometries = _geojson_geometries(zones)
        columns = {name: _to_list(values) for name, values in zones.columns.items()}
        for name, values in named_columns:
            columns[name] = values if isinstance(values, list) else [None if v != v else float(v) for v in values]
        keys = list(columns)
        features = []
        for idx, geom in enumerate(geometries):
            props = {k: columns[k][idx] for k in keys}
            features.append({"type": "Feature", "geometry": geom, "properties": props})
        return {"type": "FeatureCollection", "features": features}
    np = _need("numpy", f"output={output!r}")
    stat_columns = {name: np.asarray(values, dtype="f8") for name, values in named_columns}
    if output == "numpy":
        return {**{name: np.asarray(_to_list(values)) for name, values in zones.columns.items()}, **stat_columns}
    if output == "polars":
        import polars as pl

        included = [pl.Series(name, _to_list(values)) for name, values in zones.columns.items()]
        return pl.DataFrame([*included, *(pl.Series(name, c, nan_to_null=True) for name, c in stat_columns.items())])

    module = importlib.import_module(output)
    included = {name: c.to_pandas() if hasattr(c, "to_pandas") else c for name, c in zones.columns.items()}
    # Without their own index, so that rows are not looked up in another order.
    included = {name: getattr(c, "array", c) for name, c in included.items()}
    frame = module.GeoDataFrame if output == "geopandas" else module.DataFrame
    result = frame({**included, **stat_columns}, index=zones.index)
    if output == "geopandas":
        crs = None if geometry_crs is None else projection.known(geometry_crs)
        result = result.set_geometry(list(zones.geometry), crs=crs)
    return result


def _convert(table, zones, output, *, geometry_crs=None):
    if output == "arrow":
        import pyarrow as pa

        batch = pa.RecordBatch._import_from_c(*map(ctypes.addressof, table))
        columns = {name: c if hasattr(c, "to_pylist") else pa.array(c) for name, c in zones.columns.items()}
        return pa.table({**columns, **dict(zip(batch.schema.names, batch.columns))})
    try:
        named = _extract_arrow_columns(table, output)
    finally:
        _release_arrow_pair(*table)
    return _convert_named_columns(named, zones, output, geometry_crs=geometry_crs)


def _write_output_file(result, path: Path):
    suffix = path.suffix.lower()
    if suffix == ".csv":
        fieldnames = list(result[0].keys()) if result else []
        with open(path, "w", encoding="utf-8", newline="") as file:
            writer = csv.DictWriter(file, fieldnames=fieldnames)
            if fieldnames:
                writer.writeheader()
                for row in result:
                    writer.writerow({k: ("" if v is None else v) for k, v in row.items()})
        return path
    if suffix in (".geojson", ".json"):
        path.write_text(json.dumps(result), encoding="utf-8")
        return path
    if suffix in (".parquet", ".pq"):
        pa = _need("pyarrow", f"output={str(path)!r}")
        pq = _need("pyarrow.parquet", f"output={str(path)!r}")
        with pa.OSFile(str(path), "wb") as file:
            pq.write_table(result, file)
        return path
    if suffix == ".geoparquet":
        with open(path, "wb") as file:
            result.to_parquet(file)
        return path
    result.to_file(path)
    return path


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

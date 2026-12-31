"""Zones in all usual forms, as the engine takes them."""
from __future__ import annotations

import contextlib
import ctypes
import errno
import itertools
import json
import os

from skarve import projection
from skarve.common import BUCKETS, SERVERS, is_installed, need, run_cancellable, suffix_of, warn
from skarve.engine import ArrowCResult, Engine, EngineError, _ArrowArray, _ArrowSchema

PARQUET_SUFFIXES = {".parquet", ".geoparquet", ".pq"}
# Files that the engine reads itself.
OWN_SUFFIXES = {".geojson", ".json", ".geojsonl", ".geojsons", ".ndjson", ".jsonl", ".wkb",
                ".gpkg", ".shp", ".fgb", ".zip", ".shz", ".gz", *PARQUET_SUFFIXES}
GEOMETRY_NAMES = ("geometry", "geom", "wkb_geometry", "wkb")
LONGITUDE_LATITUDE = "EPSG:4326"


class Outlines(ArrowCResult):
    """Outlines in memory of the engine, which has read them from a file."""

    def to_pylist(self):
        """Each of them as WKB or GeoJSON. `None` if it is missing."""
        _, offsets, data = (ctypes.c_void_p * 3).from_address(self._array.buffers)
        ends = (ctypes.c_int64 * (self.rows + 1)).from_address(offsets)[:]
        whole = (ctypes.c_char * ends[-1]).from_address(data)
        return [whole[start:end] or None for start, end in itertools.pairwise(ends)]


class Zones:
    def __init__(self, wkb=None, geojson=None, crs=None, index=None, columns=None, geometry=None, arrow_fields=None):
        # The outlines: `Outlines`, an Arrow array or a list of WKB, or a list of GeoJSON geometries.
        self.wkb, self.geojson = wkb, geojson
        # A pyproj object or text, or `None` if the CRS is not known.
        self.crs = crs
        # Whether that is only what GeoJSON should be in. There are many files in another one.
        self.is_crs_implied = False
        # What describes the rows of the result: a pandas index, columns by name, and geometries.
        self.index, self.columns, self.geometry = index, columns or {}, geometry
        # Original PyArrow Field descriptors (preserving extension & CRS metadata on Arrow output).
        self.arrow_fields = arrow_fields or {}

    def set_crs(self, crs):
        """Set the CRS that the caller names."""
        if self.crs is not None and not self.is_crs_implied and not _is_same(self.crs, crs):
            raise ValueError(f"the zones are in {projection.name(self.crs)}, and not in {projection.name(crs)}")
        self.crs = crs

    def to_shapely(self):
        """The zones as Shapely geometries."""
        if self.geometry is not None:
            return self.geometry
        shapely = need("shapely", "a geometry")
        if self.wkb is None:
            return [None if zone is None else shapely.geometry.shape(zone) for zone in self.geojson]
        items = self.wkb.to_pylist() if hasattr(self.wkb, "to_pylist") else list(self.wkb)
        if not isinstance(self.wkb, Outlines):
            return shapely.from_wkb(items)
        # Those with a fault are GeoJSON, as in their file.
        texts = {i: item for i, item in enumerate(items) if item is not None and item.startswith(b"{")}
        geometries = shapely.from_wkb([None if i in texts else item for i, item in enumerate(items)],
                                      on_invalid="ignore")
        for i, text in texts.items():
            geometries[i] = shapely.from_geojson(text, on_invalid="ignore")
        return geometries

    def to_geojson(self):
        """The zones as GeoJSON geometries."""
        if self.geojson is not None:
            return self.geojson
        if isinstance(self.wkb, Outlines):
            texts = self.wkb.to_pylist()
        else:
            texts = need("shapely", "output='geojson'").to_geojson(self.to_shapely())
        return [None if text is None else json.loads(text) for text in texts]


def read_zones(zones, layer, include, *, form="short", threads=None):
    """The zones, with the columns of them that are in `include`, or all if that is `True`.

    `form` says in which form the engine should keep the outlines: "short", or with everything that
    the file has as "wkb" or "geojson".
    """
    if isinstance(zones, (str, os.PathLike)):
        zones = _read_file(os.fspath(zones), layer, include, form, threads)
    elif layer is not None:
        raise TypeError("layer needs the path of a file with zones")
    if isinstance(zones, Zones):
        return zones
    if hasattr(getattr(zones, "geometry", None), "to_wkb"):
        return _from_geopandas(zones, include)
    if any(hasattr(zones, name) for name in ("column_names", "__arrow_c_stream__", "__arrow_c_array__")):
        return _from_arrow(zones, include)
    return _from_geometries(zones, include)


def _check_columns(include, columns):
    for name in include:
        if name not in columns:
            raise ValueError(f"the zones have no column {name}; there are {', '.join(map(str, columns)) or 'none'}")


def _from_geopandas(frame, include):
    geometry = frame.geometry
    if include and not hasattr(frame, "columns"):
        raise ValueError("a GeoSeries has no columns to include")
    if include is True:
        include = [name for name in frame.columns if name != geometry.name]
    elif include:
        _check_columns(include, frame.columns)
    shapely = need("shapely", "GeoPandas")
    return Zones(
        # Heights are not needed.
        wkb=shapely.to_wkb(geometry.values, output_dimension=2).tolist(),
        crs=geometry.crs,
        index=geometry.index,
        columns={name: frame[name] for name in include},
        geometry=geometry,
    )


def _is_same(one, other):
    """Whether two names mean the same CRS."""
    if projection.is_same(one, other):
        return True
    if is_installed("pyproj"):
        return False
    with contextlib.closing(Engine()) as engine:
        try:
            return engine.call({"op": "compare_crs", "from": str(one), "to": str(other)})["same"]
        except EngineError:
            # It does not know them.
            return False


def _name_of(crs):
    """The CRS in the member that GeoJSON had for it until 2016, and that programs still write.

    `None` if it is not known."""
    about = crs if isinstance(crs, dict) else {}
    properties = about.get("properties")
    if not isinstance(properties, dict):
        properties = {}
    for name in (crs, properties.get("name"), properties.get("urn")):
        if isinstance(name, str) and name:
            return name
    is_epsg = str(about.get("type")).upper() == "EPSG" and "code" in properties
    return f"EPSG:{properties['code']}" if is_epsg else None


def _find_crs(features, of_all):
    """The CRS that GeoJSON names for all zones, or for each of them, as PostGIS writes it."""
    # What is said about it, and the first zone for which that is so.
    found, places = [], []
    for i, feature in enumerate(features):
        geometry = feature["geometry"]
        if isinstance(geometry, dict):
            crs = geometry.get("crs") or feature.get("crs") or of_all
            if crs not in found:
                found.append(crs)
                places.append(i)
    names = [_name_of(crs) or json.dumps(crs)[:100] if crs else LONGITUDE_LATITUDE for crs in found]
    for i, name in enumerate(names):
        if not _is_same(names[0], name):
            says = [f"zone {places[k]} " + (f"is in {projection.name(names[k])}" if found[k] else "names no CRS")
                    for k in (0, i)]
            raise ValueError(", but ".join(says))
    crs = found[0] if found else of_all
    if crs and _name_of(crs) is None:
        warn(f"the zones name a CRS that is not known: {json.dumps(crs)[:100]}")
    return _name_of(crs)


def _from_geometries(zones, include):
    """Zones from GeoJSON, or from geometries in any kind of list."""
    crs = getattr(zones, "crs", None)
    of_all = None
    if isinstance(getattr(zones, "geom_type", None), str) or isinstance(zones, (bytes, bytearray)):
        zones = [zones]
    elif isinstance(zones, dict):
        of_all = zones.get("crs")
        zones = zones["features"] if zones.get("type") == "FeatureCollection" else [zones]
    zones = [_plain_zone(zone) for zone in zones]
    features = [zone if isinstance(zone, dict) and "geometry" in zone else {"geometry": zone} for zone in zones]
    if crs is None:
        crs = _find_crs(features, of_all)
    properties = [feature.get("properties") or {} for feature in features]
    names = list(dict.fromkeys(itertools.chain.from_iterable(properties))) if include else []
    if include is True:
        include = names
    elif properties:
        _check_columns(include, names)
    columns = {name: [row.get(name) for row in properties] for name in include}
    zones = [feature["geometry"] for feature in features]
    if any(isinstance(zone, dict) for zone in zones):
        return Zones(geojson=zones, crs=crs, columns=columns)
    return Zones(wkb=zones, crs=crs, columns=columns)


def _plain_zone(zone):
    """A geometry as WKB, or a geometry or feature as GeoJSON."""
    if zone is None or isinstance(zone, (dict, bytes)):
        return zone
    if isinstance(zone, bytearray):
        return bytes(zone)
    if isinstance(zone, str):
        shapely = need("shapely", "WKT")
        return shapely.to_wkb(shapely.from_wkt(zone))
    if hasattr(zone, "geom_type") and hasattr(zone, "wkb"):
        return zone.wkb
    if hasattr(zone, "__geo_interface__"):
        return zone.__geo_interface__
    raise TypeError(f"a zone cannot be a {type(zone).__name__}")


def _geoarrow_extension(field_or_type):
    """Extract `(extension_name, raw_metadata_bytes)` from a PyArrow Field or ExtensionType."""
    pa = need("pyarrow", "an Arrow table")
    dtype = field_or_type.type if isinstance(field_or_type, pa.Field) else field_or_type
    metadata = (field_or_type.metadata or {}) if isinstance(field_or_type, pa.Field) else {}
    if isinstance(dtype, pa.ExtensionType):
        ext_name = dtype.extension_name
        raw_meta = dtype.__arrow_ext_serialize__()
        return ext_name, raw_meta if isinstance(raw_meta, bytes) else bytes(raw_meta or b"")
    ext_name = metadata.get(b"ARROW:extension:name", b"").decode("utf-8", errors="replace")
    raw_meta = metadata.get(b"ARROW:extension:metadata", b"")
    return ext_name, raw_meta


def _parse_extension_meta(raw_meta):
    """Parse GeoArrow `ARROW:extension:metadata` JSON strictly."""
    if not raw_meta:
        return {}
    try:
        parsed = json.loads(raw_meta)
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ValueError(f"invalid GeoArrow extension metadata JSON: {exc}") from None
    if not isinstance(parsed, dict):
        raise ValueError("GeoArrow extension metadata must be a JSON object")
    return parsed


def _normalize_crs_value(crs, crs_type=None):
    """Normalize a GeoArrow / GeoParquet / DuckDB CRS definition into a Skarve CRS string or None."""
    if crs is None:
        return None
    ct = crs_type.strip().lower() if isinstance(crs_type, str) and crs_type.strip() else None
    if isinstance(crs, dict):
        if ct not in (None, "projjson"):
            raise ValueError(f"GeoArrow crs_type {crs_type!r} does not match PROJJSON object CRS")
        return json.dumps(crs)
    if isinstance(crs, int) and not isinstance(crs, bool):
        if ct not in (None, "srid", "epsg"):
            raise ValueError(f"GeoArrow crs_type {crs_type!r} does not match integer CRS {crs}")
        return None if crs == 0 else f"EPSG:{crs}"
    if isinstance(crs, str):
        text = crs.strip()
        if not text:
            return None
        lower = text.lower()
        if lower == "srid:0" or (ct == "srid" and text == "0"):
            return None
        if lower.startswith("srid:"):
            code = text[5:].strip()
            return None if code == "0" else f"EPSG:{code}"
        if ct == "srid" and text.isdigit():
            return f"EPSG:{text}"
        return text
    raise ValueError(f"unsupported CRS definition of type {type(crs).__name__}")


def _is_binary_type(dtype):
    """Whether a PyArrow type (or ExtensionType storage) stores variable binary WKB bytes."""
    storage = getattr(dtype, "storage_type", dtype)
    return str(storage) in ("binary", "large_binary", "binary_view")


def _resolve_arrow_crs_and_edges(column_meta, ext_meta, has_geo_column):
    """Resolve CRS and edge semantics across GeoParquet table metadata and GeoArrow field metadata.

    Fails explicitly when table-level and field-level definitions conflict or declare non-planar edges.
    """
    geo_edges = column_meta.get("edges") if has_geo_column else None
    field_edges = ext_meta.get("edges")
    if geo_edges is not None and field_edges is not None:
        if not isinstance(geo_edges, str) or not isinstance(field_edges, str) or geo_edges.lower() != field_edges.lower():
            raise ValueError(
                f"conflicting edge semantics between GeoParquet metadata ({geo_edges!r}) "
                f"and GeoArrow field metadata ({field_edges!r})"
            )
    edges = field_edges if field_edges is not None else (geo_edges if geo_edges is not None else "planar")
    if not isinstance(edges, str) or edges.lower() != "planar":
        raise ValueError(f"non-planar edge semantics ({edges!r}) are not supported in planar zonal statistics")

    field_has_crs = "crs" in ext_meta
    field_crs = _normalize_crs_value(ext_meta.get("crs"), ext_meta.get("crs_type")) if field_has_crs else None
    geo_crs = _normalize_crs_value(column_meta.get("crs", LONGITUDE_LATITUDE)) if has_geo_column else None

    if has_geo_column and field_has_crs:
        mismatch = (geo_crs is None) != (field_crs is None) or (
            geo_crs is not None and not _is_same(geo_crs, field_crs)
        )
        if mismatch:
            geo_label = projection.name(geo_crs) if geo_crs is not None else "unknown"
            field_label = projection.name(field_crs) if field_crs is not None else "unknown"
            raise ValueError(
                f"conflicting CRS definitions between GeoParquet metadata ({geo_label}) "
                f"and GeoArrow field metadata ({field_label})"
            )

    return field_crs if field_has_crs else geo_crs


def _from_arrow(data, include):
    """Zones from an Arrow table, RecordBatch, RecordBatchReader, DuckDB relation, or WKB array."""
    pa = need("pyarrow", "an Arrow table")
    # A pandas DataFrame or Series also names its rows.
    index = data.index if hasattr(data, "iloc") else None
    if isinstance(data, (pa.Array, pa.ChunkedArray)):
        if include:
            raise ValueError("one column of zones has no others to include")
        ext_name, raw_meta = _geoarrow_extension(data.type)
        if ext_name and ext_name not in ("geoarrow.wkb", "ogc.wkb"):
            raise ValueError(f"the geometries are stored as {ext_name}, and not as WKB")
        ext_meta = _parse_extension_meta(raw_meta) if ext_name else {}
        crs = _resolve_arrow_crs_and_edges({}, ext_meta, has_geo_column=False)
        return Zones(wkb=_plain_wkb(data), crs=crs, index=index)
    if isinstance(data, pa.RecordBatch):
        table = pa.Table.from_batches([data])
    elif isinstance(data, pa.Table):
        table = data
    elif not hasattr(data, "column_names"):
        try:
            table = pa.table(data)
        except (TypeError, ValueError):
            if include:
                raise ValueError("one column of zones has no others to include") from None
            column = data if hasattr(data, "to_pylist") else pa.chunked_array(data)
            ext_name, raw_meta = _geoarrow_extension(column.type) if hasattr(column, "type") else ("", b"")
            if ext_name and ext_name not in ("geoarrow.wkb", "ogc.wkb"):
                raise ValueError(f"the geometries are stored as {ext_name}, and not as WKB")
            ext_meta = _parse_extension_meta(raw_meta) if ext_name else {}
            crs = _resolve_arrow_crs_and_edges({}, ext_meta, has_geo_column=False)
            return Zones(wkb=_plain_wkb(column), crs=crs, index=index)
    else:
        table = data

    raw_geo = (table.schema.metadata or {}).get(b"geo", b"{}")
    try:
        geo = json.loads(raw_geo)
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ValueError(f"invalid GeoParquet 'geo' metadata JSON: {exc}") from None
    if not isinstance(geo, dict):
        geo = {}

    name = geo.get("primary_column")
    if not isinstance(name, str) or name not in table.column_names:
        # 1. Prefer columns explicitly tagged with GeoArrow / OGC extension metadata
        #    so unrelated preceding BLOB/binary columns are never misread as WKB.
        ext_cols = []
        for field in table.schema:
            ext_name, _ = _geoarrow_extension(field)
            if ext_name in ("geoarrow.wkb", "ogc.wkb") or ext_name.startswith("geoarrow."):
                ext_cols.append(field.name)
        if ext_cols:
            preferred = [n for n in GEOMETRY_NAMES if n in ext_cols]
            name = preferred[0] if preferred else ext_cols[0]
        else:
            known = [n for n in GEOMETRY_NAMES if n in table.column_names and _is_binary_type(table.schema.field(n).type)]
            known += [field.name for field in table.schema if _is_binary_type(field.type) and field.name not in known]
            if not known:
                raise ValueError(f"the table has no column with WKB, such as {GEOMETRY_NAMES[0]}")
            name = known[0]

    columns_meta = geo.get("columns")
    column = columns_meta.get(name) if isinstance(columns_meta, dict) else None
    has_geo_column = isinstance(column, dict)
    if not has_geo_column:
        column = {}

    field = table.schema.field(name)
    extension, raw_ext_meta = _geoarrow_extension(field)
    encoding = column.get("encoding", "WKB" if extension in ("", "geoarrow.wkb", "ogc.wkb") else extension)
    if not isinstance(encoding, str) or encoding.upper() != "WKB":
        raise ValueError(f"the geometries are stored as {encoding}, and not as WKB")
    if extension and extension not in ("geoarrow.wkb", "ogc.wkb"):
        raise ValueError(f"the geometries are stored as {extension}, and not as WKB")
    if not _is_binary_type(field.type):
        raise ValueError(f"the geometry column {name!r} has Arrow type {field.type}, expected binary, large_binary, or binary_view")

    ext_meta = _parse_extension_meta(raw_ext_meta) if (extension or raw_ext_meta) else {}
    crs = _resolve_arrow_crs_and_edges(column, ext_meta, has_geo_column=has_geo_column)

    covering = column.get("covering")
    bbox = covering.get("bbox") if isinstance(covering, dict) else None
    xmin = bbox.get("xmin") if isinstance(bbox, dict) else None
    boxes = xmin[0] if isinstance(xmin, list) and xmin else None
    if include is True and isinstance(boxes, str) and boxes in table.column_names:
        # A box around each zone, which only says where to look for it.
        table = table.drop_columns([boxes])
    return _from_table(table, name, crs, include, index)


def _from_table(table, name, crs, include, index=None):
    others = [n for n in table.column_names if n != name]
    if include is True:
        include = others
    else:
        missing = [n for n in include if n not in table.column_names]
        if missing:
            _check_columns(missing, others)
    columns = {n: table.column(n) for n in include}
    arrow_fields = {n: table.schema.field(n) for n in include}
    return Zones(
        wkb=_plain_wkb(table.column(name)),
        crs=crs,
        index=index,
        columns=columns,
        arrow_fields=arrow_fields,
    )


def _plain_wkb(column):
    """One Arrow array of type binary, large_binary, or binary_view with minimal copying."""
    pa = need("pyarrow", "an Arrow array")
    chunks = column.chunks if isinstance(column, pa.ChunkedArray) else [column]
    chunks = [getattr(chunk, "storage", chunk) for chunk in chunks]
    if not chunks:
        return pa.array([], type=pa.binary())
    if len(chunks) == 1 and chunks[0].type in (pa.binary(), pa.large_binary(), pa.binary_view()):
        return chunks[0]
    first_type = chunks[0].type
    if all(chunk.type == first_type for chunk in chunks):
        if first_type == pa.binary():
            # Stay in 32-bit binary unless total payload exceeds i32 offset capacity (avoid double copy).
            if sum(chunk.nbytes for chunk in chunks) < (1 << 31) - 1:
                return pa.concat_arrays(chunks)
        elif first_type in (pa.large_binary(), pa.binary_view()):
            return pa.concat_arrays(chunks)
    return pa.concat_arrays([chunk.cast(pa.large_binary()) for chunk in chunks])


def _read_file(path, layer, include, form, threads):
    is_url = path.startswith((*SERVERS, *BUCKETS))
    suffix = suffix_of(path)
    is_parquet = suffix in PARQUET_SUFFIXES
    # Others can be able to read files that the engine cannot.
    others = "pyarrow" if is_parquet else "geopandas"
    # Others are for GDAL, such as /vsizip/zones.zip/zones.geojson.
    if suffix in OWN_SUFFIXES and (is_url or "://" not in path and not path.startswith("/vsi")):
        if not is_url and not os.path.exists(path):
            raise FileNotFoundError(errno.ENOENT, os.strerror(errno.ENOENT), path)
        try:
            if is_parquet and include and not is_url and is_installed("pyarrow"):
                return _read_parquet(path, layer, include, form, threads)
            return _read_own_file(path, layer, include, form, threads)
        except EngineError as error:
            if not getattr(error, "is_unsupported", False) or not is_installed(others) or is_parquet and is_url:
                raise
    if is_parquet:
        return _from_arrow(_read_table(path), include)
    return _read_vector_file(path, layer, include)


def _read_table(path, columns=None):
    """Columns of a Parquet file, or all of them, by pyarrow."""
    pq = need("pyarrow.parquet", "a Parquet file")
    # Next to a GDAL with its own copy of Arrow, pyarrow may be unable to open files by name.
    with need("pyarrow", "a Parquet file").OSFile(path) as file:
        return pq.ParquetFile(file).read(columns=columns)


def _file_stamp(path):
    st = os.stat(path)
    return (st.st_dev, st.st_ino, st.st_size, st.st_mtime_ns)


def _read_parquet(path, layer, include, form, threads):
    """The outlines from the engine, and the columns from pyarrow, which keeps their types."""
    pa = need("pyarrow", "a Parquet file")
    before = _file_stamp(path)
    zones = _read_own_file(path, layer, include, form, threads, values=False)
    try:
        table = _read_table(path, list(zones.columns))
        columns = {name: _part_of(table, name, pa) for name in zones.columns}
    except (LookupError, OSError, pa.ArrowException):
        # The engine knows more ways to store values.
        return _read_own_file(path, layer, include, form, threads)
    if table.num_rows != zones.wkb.rows or _file_stamp(path) != before:
        raise RuntimeError(f"{path} changed while it was read")
    zones.columns = columns
    return zones


def _part_of(table, name, pa):
    """A column, or a member of one, such as names.primary."""
    if name in table.column_names:
        return table.column(name)
    # The first one that it can be in. Otherwise, this is a LookupError.
    parent = [part.name for part in table.schema
              if pa.types.is_struct(part.type) and name.startswith(f"{part.name}.")][0]
    return _part_of(table.select([parent]).flatten(), name, pa)


def _read_own_file(path, layer, include, form, threads, values=True):
    names = include if include is True else list(map(str, include))
    request = {"path": path, "layer": layer, "include": names, "values": values, "geometries": form,
               "threads": threads}
    outlines = _ArrowArray(), _ArrowSchema()
    with contextlib.closing(Engine()) as engine:
        ask = lambda: engine._ask("re_read_zones", request, *map(ctypes.addressof, outlines))
        found = run_cancellable(engine, ask)
    zones = Zones(
        wkb=Outlines(*outlines, found),
        crs=found["crs"] or found["implied_crs"],
        columns={column["name"]: _typed(column) for column in found["columns"]},
    )
    zones.is_crs_implied = found["crs"] is None
    for warning in found["warnings"]:
        warn(warning)
    return zones


def _typed(column):
    """The values of a column. Dates and times are texts in JSON, and stay that if Python does not know one."""
    values, kind = column["values"], column.get("kind")
    if kind is None:
        return values
    from datetime import date, datetime

    # Up to Python 3.10, Z is not known.
    read = date.fromisoformat if kind == "date" else lambda text: datetime.fromisoformat(text.replace("Z", "+00:00"))
    try:
        return [None if value is None else read(value) for value in values]
    except (AttributeError, TypeError, ValueError):
        # SQLite also stores numbers and any text in such columns.
        return values


def _read_vector_file(path, layer, include):
    # GeoPandas comes with pyogrio, but not with pyarrow.
    if is_installed("pyogrio") and is_installed("pyarrow"):
        import pyogrio

        if include and include is not True:
            # Those that do not exist are left out without a word.
            _check_columns(include, pyogrio.read_info(path, layer=layer)["fields"])
        meta, table = pyogrio.read_arrow(path, layer=layer, columns=None if include is True else include)
        return _from_table(table, meta["geometry_name"] or "wkb_geometry", meta["crs"], include)
    return need("geopandas", "a vector file").read_file(path, layer=layer)

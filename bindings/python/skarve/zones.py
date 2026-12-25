"""Zones in all usual forms, as the engine takes them."""
from __future__ import annotations

import itertools
import json
import os
from pathlib import Path

from skarve import projection
from skarve.common import need

GEOJSON_SUFFIXES = {".geojson", ".json"}
PARQUET_SUFFIXES = {".parquet", ".geoparquet", ".pq"}
GEOMETRY_NAMES = ("geometry", "geom", "wkb_geometry", "wkb")
LONGITUDE_LATITUDE = "EPSG:4326"


class Zones:
    def __init__(self, wkb=None, geojson=None, crs=None, index=None, columns=None, geometry=None):
        # The outlines: an Arrow array or a list of WKB, or a list of GeoJSON geometries.
        self.wkb, self.geojson = wkb, geojson
        # A pyproj object or text, or `None` if the CRS is not known.
        self.crs = crs
        # What describes the rows of the result: a pandas index, columns by name, and geometries.
        self.index, self.columns, self.geometry = index, columns or {}, geometry
        # A GeoJSON file, which perhaps does not say its CRS.
        self.geojson_file = None

    def set_crs(self, crs):
        """Set the CRS that the caller names."""
        if self.crs is not None and not projection.is_same(self.crs, crs) and self._says_its_crs():
            raise ValueError(f"the zones are in {projection.name(self.crs)}, and not in {projection.name(crs)}")
        self.crs = crs

    def _says_its_crs(self):
        if self.geojson_file is None:
            return True
        # Otherwise its coordinates are longitudes and latitudes, but there are many files with others.
        content = json.loads(Path(self.geojson_file).read_text(encoding="utf-8"))
        return bool(content.get("crs"))

    def shapes(self):
        """The zones as Shapely geometries."""
        if self.geometry is not None:
            return self.geometry
        shapely = need("shapely", "a geometry")
        if self.wkb is None:
            return [None if zone is None else shapely.geometry.shape(zone) for zone in self.geojson]
        return shapely.from_wkb(self.wkb.to_pylist() if hasattr(self.wkb, "to_pylist") else list(self.wkb))


def read_zones(zones, layer, include):
    """The zones, with the columns of them that are in `include`, or all if that is `True`."""
    if isinstance(zones, (str, os.PathLike)):
        zones = _read_file(os.fspath(zones), layer, include)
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


def _from_geometries(zones, include):
    """Zones from GeoJSON, or from geometries in any kind of list."""
    crs = getattr(zones, "crs", None)
    if isinstance(getattr(zones, "geom_type", None), str) or isinstance(zones, (bytes, bytearray)):
        zones = [zones]
    elif isinstance(zones, dict):
        named = (zones.get("crs") or {}).get("properties") or {}
        crs = named.get("name") or ("code" in named and f"EPSG:{named['code']}" or None)
        zones = zones["features"] if zones.get("type") == "FeatureCollection" else [zones]
    zones = [_plain_zone(zone) for zone in zones]
    features = [zone if isinstance(zone, dict) and "geometry" in zone else {"geometry": zone} for zone in zones]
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


def _from_arrow(data, include):
    """Zones from an Arrow table or array with WKB, or from anything that can be one."""
    pa = need("pyarrow", "an Arrow table")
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
            return Zones(wkb=_plain_wkb(column), index=index)
    geo = json.loads((table.schema.metadata or {}).get(b"geo", b"{}"))
    name = geo.get("primary_column")
    if name not in table.column_names:
        known = [n for n in GEOMETRY_NAMES if n in table.column_names]
        known += [field.name for field in table.schema if "binary" in str(field.type)]
        if not known:
            raise ValueError(f"the table has no column with WKB, such as {GEOMETRY_NAMES[0]}")
        name = known[0]
    column, metadata = geo.get("columns", {}).get(name, {}), table.schema.field(name).metadata or {}
    extension = metadata.get(b"ARROW:extension:name", b"").decode()
    encoding = column.get("encoding", "WKB" if extension in ("", "geoarrow.wkb", "ogc.wkb") else extension)
    if encoding != "WKB":
        raise ValueError(f"the geometries are stored as {encoding}, and not as WKB")
    # In GeoParquet a column without a CRS has longitudes and latitudes, and null means unknown.
    crs = column.get("crs", LONGITUDE_LATITUDE) if column else None
    if crs is None and extension:
        crs = json.loads(metadata.get(b"ARROW:extension:metadata") or b"{}").get("crs")
    return _from_table(table, name, json.dumps(crs) if isinstance(crs, dict) else crs, include, index)


def _from_table(table, name, crs, include, index=None):
    others = [n for n in table.column_names if n != name]
    if include is True:
        include = others
    _check_columns(include, others)
    columns = {n: table.column(n) for n in include}
    return Zones(wkb=_plain_wkb(table.column(name)), crs=crs, index=index, columns=columns)


def _plain_wkb(column):
    """One Arrow array of type binary or large_binary."""
    pa = need("pyarrow", "an Arrow array")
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
        pq = need("pyarrow.parquet", "a Parquet file")
        # Next to a GDAL with its own copy of Arrow, pyarrow may be unable to open files by name.
        with need("pyarrow", "a Parquet file").OSFile(str(path)) as file:
            schema = pq.read_schema(file)
            geo = json.loads((schema.metadata or {}).get(b"geo", b"{}"))
            name = geo.get("primary_column")
            if name and geo["columns"][name].get("encoding") != "WKB":
                return need("geopandas", "a Parquet file without WKB").read_parquet(file)
            columns = None
            if name and include is not True:
                _check_columns(include, [n for n in schema.names if n != name])
                columns = [name, *include]
            return _from_arrow(pq.read_table(file, columns=columns), include)
    zones = _read_vector_file(path, suffix, layer, include)
    if suffix in GEOJSON_SUFFIXES and isinstance(zones, Zones) and os.path.isfile(path):
        zones.geojson_file = path
    return zones


def _read_vector_file(path, suffix, layer, include):
    try:
        import pyogrio
    except ImportError:
        if suffix in GEOJSON_SUFFIXES:
            zones = _from_geometries(json.loads(Path(path).read_text(encoding="utf-8")), include)
            zones.crs = zones.crs or LONGITUDE_LATITUDE
            return zones
        return need("geopandas", "a vector file").read_file(path, layer=layer)
    if include and include is not True:
        # Those that do not exist are left out without a word.
        _check_columns(include, pyogrio.read_info(path, layer=layer)["fields"])
    meta, table = pyogrio.read_arrow(path, layer=layer, columns=None if include is True else include)
    return _from_table(table, meta["geometry_name"] or "wkb_geometry", meta["crs"], include)

"""Results in all forms, and written to files."""
from __future__ import annotations

import ctypes
import importlib
import json
import os

from skarve.common import need
from skarve.engine import _ArrowArray, _ArrowSchema

KINDS = ("pandas", "geopandas", "polars", "arrow", "numpy", "records", "geojson")
# What is written to files with these suffixes.
FILES = {
    ".csv": "columns",
    ".json": "records",
    ".jsonl": "records",
    ".ndjson": "records",
    ".geojson": "geojson",
    ".parquet": "arrow",
    ".pq": "arrow",
    ".geoparquet": "geopandas",
    ".gpkg": "geopandas",
    ".fgb": "geopandas",
    ".shp": "geopandas",
}
LONGITUDE_LATITUDE = ("EPSG:4326", "OGC:CRS84")


class Output:
    """What the caller wants the result to be, which is checked before the work begins."""

    def __init__(self, wanted):
        self.path = None
        if isinstance(wanted, str) and wanted in KINDS:
            self.kind = wanted
        else:
            from pathlib import Path

            self.path = Path(wanted) if isinstance(wanted, (str, os.PathLike)) else Path()
            self.kind = FILES.get(self.path.suffix.lower())
            if self.kind is None:
                raise ValueError(f"unknown output {str(wanted)!r}; possible are {', '.join(KINDS)}, "
                                 f"or a file that ends in {', '.join(FILES)}")
            if not self.path.parent.is_dir():
                raise FileNotFoundError(f"there is no folder {self.path.parent}")
        modules = {"arrow": ["pyarrow"], "columns": [], "records": [], "geojson": []}
        for module in modules.get(self.kind, [self.kind]):
            hint = None
            if module == "pandas":
                hint = ('Run `python -m pip install pandas` for a DataFrame or pass '
                        'output="records" for a list of dictionaries')
            need(module, f"output={str(wanted)!r}", hint=hint)
        if self.path and self.path.suffix.lower() in (".parquet", ".pq", ".geoparquet"):
            need("pyarrow.parquet", f"output={str(wanted)!r}")

    def make(self, result, zones):
        """The result, from the statistics in an `ArrowCResult`."""
        found = globals()[f"_{self.kind}"](result, zones)
        if self.path is None:
            return found
        self._write(found, zones)
        return self.path

    def _write(self, found, zones):
        path, suffix = self.path, self.path.suffix.lower()
        if suffix == ".csv":
            import csv

            with open(path, "w", encoding="utf-8", newline="") as file:
                writer = csv.writer(file, lineterminator="\n")
                writer.writerow(found)
                writer.writerows(zip(*(map(_field, values) for values in found.values())))
        elif suffix in (".jsonl", ".ndjson"):
            with open(path, "w", encoding="utf-8") as file:
                file.writelines(_json(row) + "\n" for row in found)
        elif suffix in (".json", ".geojson"):
            path.write_text(_json(found), encoding="utf-8")
        elif suffix in (".parquet", ".pq"):
            # Not by name: next to a GDAL with its own copy of Arrow, pyarrow may be unable to do that.
            with open(path, "wb") as file:
                need("pyarrow.parquet", "a Parquet file").write_table(found, file)
        elif suffix == ".geoparquet":
            for name in _objects(found):
                found[name] = _arrow_column(found[name]).to_pylist()
            with open(path, "wb") as file:
                found.to_parquet(file)
        else:
            for name in _objects(found):
                found[name] = _plain_column(_to_list(found[name]))
            # FlatGeobuf has no place for a missing outline in its index.
            has_all = suffix != ".fgb" or found.geometry.notna().all()
            found.to_file(path, **{} if has_all else {"SPATIAL_INDEX": "NO"})


def _plain(value):
    from datetime import datetime

    if isinstance(value, datetime) and not value.microsecond % 1000 and not getattr(value, "nanosecond", 0):
        # The same text as from the engine.
        text = value.isoformat(timespec="milliseconds" if value.microsecond else "seconds")
        return text.replace("+00:00", "Z")
    if hasattr(value, "isoformat"):
        return value.isoformat()
    return value.item() if hasattr(value, "item") else str(value)


def _json(value):
    return json.dumps(value, default=_plain, ensure_ascii=False)


def _texts(values):
    return [value if value is None or isinstance(value, str) else _json(value) for value in values]


def _plain_column(values):
    """Values that vector files can store in one column. Lists and those of several types become text."""
    kinds = {type(value) for value in values if value is not None}
    is_plain = not kinds & {list, dict} and (len(kinds) < 2 or kinds == {int, float})
    return values if is_plain else _texts(values)


def _arrow_column(values):
    """The same for Arrow, which can also store lists."""
    import pyarrow as pa

    if hasattr(values, "to_pylist"):
        return values
    try:
        return pa.array(values)
    except (pa.ArrowInvalid, pa.ArrowTypeError):
        return pa.array(_texts(_to_list(values)))


def _objects(frame):
    """The columns of a GeoDataFrame that can have values of any type."""
    return [name for name in frame.columns if name != frame.geometry.name and frame[name].dtype == object]


def _field(value):
    """A value in a CSV file."""
    if isinstance(value, (list, dict)):
        return _json(value)
    return value if value is None or isinstance(value, (str, int, float)) else _plain(value)


def _statistics(result, *, with_null_count=False):
    """Name and values of each column. The values are in memory of the engine, and NaN if there is none."""
    values = _ArrowArray.from_address(result.array_address)
    schema = _ArrowSchema.from_address(result.schema_address)
    schemas = ctypes.cast(schema.children, ctypes.POINTER(ctypes.POINTER(_ArrowSchema)))
    children = ctypes.cast(values.children, ctypes.POINTER(ctypes.POINTER(_ArrowArray)))
    for i in range(schema.n_children):
        child = children[i].contents
        buffers = ctypes.cast(child.buffers, ctypes.POINTER(ctypes.c_void_p))
        name = schemas[i].contents.name.decode()
        array = (ctypes.c_double * values.length).from_address(buffers[1] or 0)
        if with_null_count:
            yield name, array, child.null_count
        else:
            yield name, array


def _to_list(values):
    """The values of a column of the zones, with `None` for missing ones."""
    if type(values) is list:
        return values
    if hasattr(values, "to_pylist"):
        return values.to_pylist()
    if hasattr(values, "notna"):
        if getattr(values, "hasnans", True) is False:
            return values.tolist()
        return values.astype(object).where(values.notna(), None).tolist()
    return list(values)


def _columns(result, zones):
    columns = {name: _to_list(values) for name, values in zones.columns.items()}
    for name, values, null_count in _statistics(result, with_null_count=True):
        raw = values[:]
        columns[name] = raw if null_count == 0 else [None if value != value else value for value in raw]
    return columns


def _records(result, zones):
    columns = _columns(result, zones)
    n = len(columns)
    if n == 0:
        return [{} for _ in range(result.rows)]
    keys = tuple(columns)
    vals = tuple(columns.values())
    if n == 1:
        k0 = keys[0]
        return [{k0: a} for a in vals[0]]
    if n == 2:
        k0, k1 = keys
        return [{k0: a, k1: b} for a, b in zip(*vals)]
    if n == 3:
        k0, k1, k2 = keys
        return [{k0: a, k1: b, k2: c} for a, b, c in zip(*vals)]
    if n == 4:
        k0, k1, k2, k3 = keys
        return [{k0: a, k1: b, k2: c, k3: d} for a, b, c, d in zip(*vals)]
    if n == 5:
        k0, k1, k2, k3, k4 = keys
        return [{k0: a, k1: b, k2: c, k3: d, k4: e} for a, b, c, d, e in zip(*vals)]
    if n == 6:
        k0, k1, k2, k3, k4, k5 = keys
        return [{k0: a, k1: b, k2: c, k3: d, k4: e, k5: f} for a, b, c, d, e, f in zip(*vals)]
    if n == 7:
        k0, k1, k2, k3, k4, k5, k6 = keys
        return [{k0: a, k1: b, k2: c, k3: d, k4: e, k5: f, k6: g} for a, b, c, d, e, f, g in zip(*vals)]
    if n == 8:
        k0, k1, k2, k3, k4, k5, k6, k7 = keys
        return [{k0: a, k1: b, k2: c, k3: d, k4: e, k5: f, k6: g, k7: h} for a, b, c, d, e, f, g, h in zip(*vals)]
    return [dict(zip(keys, row)) for row in zip(*vals)]


def _geojson(result, zones):
    from skarve import projection

    features = [
        {"type": "Feature", "geometry": geometry, "properties": row}
        for geometry, row in zip(zones.to_geojson(), _records(result, zones), strict=True)
    ]
    collection = {"type": "FeatureCollection", "features": features}
    crs = None if zones.crs is None else projection.text(zones.crs)
    if crs is not None and crs not in LONGITUDE_LATITUDE:
        # The standard knows only longitudes and latitudes, but programs understand this.
        authority, _, code = crs.partition(":")
        name = f"urn:ogc:def:crs:{authority}::{code}" if code.isalnum() else crs
        collection = {"type": "FeatureCollection", "crs": {"type": "name", "properties": {"name": name}}, **collection}
    return collection


def _with_dates(values):
    """The same values, but dates as in NumPy, because pandas does not take them for dates otherwise."""
    if type(values) is not list:
        return values
    first = next((v for v in values if v is not None), None)
    if first is None or type(first).__name__ != "date":
        return values
    from datetime import date

    if type(first) is not date:
        return values
    import numpy as np

    has_others = any(type(value) is not date for value in values if value is not None)
    return values if has_others else np.array(values, dtype="datetime64[ms]")


def _numpy(result, zones):
    import numpy as np

    columns = {name: np.asarray(_with_dates(values)) for name, values in zones.columns.items()}
    return {**columns, **{name: np.array(values) for name, values in _statistics(result)}}


def _arrow(result, zones):
    import pyarrow as pa

    batch = pa.RecordBatch._import_from_c(result.array_address, result.schema_address)
    saved_fields = getattr(zones, "arrow_fields", None) or {}
    arrays, fields = [], []
    for name, values in zones.columns.items():
        col = _arrow_column(values)
        arrays.append(col)
        field = saved_fields.get(name)
        if field is not None and field.type == col.type:
            fields.append(field)
        else:
            fields.append(pa.field(name, col.type))
    for field, col in zip(batch.schema, batch.columns):
        arrays.append(col)
        fields.append(field)
    return pa.Table.from_arrays(arrays, schema=pa.schema(fields))


def _polars(result, zones):
    import numpy as np
    import polars as pl

    def column(name, values):
        values = _to_list(values)
        try:
            return pl.Series(name, values)
        except (TypeError, pl.exceptions.PolarsError):
            return pl.Series(name, _texts(values))

    columns = [column(name, values) for name, values in zones.columns.items()]
    columns += [pl.Series(name, np.array(values), nan_to_null=True) for name, values in _statistics(result)]
    return pl.DataFrame(columns)


def _pandas(result, zones, module="pandas"):
    import numpy as np

    columns = {name: c.to_pandas() if hasattr(c, "to_pandas") else c for name, c in zones.columns.items()}
    # Without their own index, so that rows are not looked up in another order.
    columns = {name: _with_dates(getattr(c, "array", c)) for name, c in columns.items()}
    columns.update((name, np.array(values)) for name, values in _statistics(result))
    module = importlib.import_module(module)
    frame = getattr(module, "GeoDataFrame", None) or module.DataFrame
    return frame(columns, index=zones.index)


def _geopandas(result, zones):
    import numpy as np
    from skarve import projection

    crs = None if zones.crs is None else projection.known(zones.crs)
    # Without their own index, as above.
    geometries = np.asarray(zones.to_shapely(), dtype=object)
    return _pandas(result, zones, "geopandas").set_geometry(geometries, crs=crs)

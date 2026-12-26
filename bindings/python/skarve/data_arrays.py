"""DataArrays and Datasets of xarray as rasters."""
from __future__ import annotations

import contextlib
import json

from skarve import projection, reader
from skarve.common import need
from skarve.zones import LONGITUDE_LATITUDE

# How the dimensions of a raster are called, and how the CF conventions describe them.
AXES = {
    "X": (("x", "lon", "longitude", "easting", "xc", "rlon"), "longitude", "degrees_east"),
    "Y": (("y", "lat", "latitude", "northing", "yc", "rlat"), "latitude", "degrees_north"),
}
# What rioxarray keeps about a file that it reads when its values are needed.
RIOXARRAY_FILE = {
    "manager", "lock", "masked", "mask_and_scale", "vrt_params", "_shape", "_dtype", "_fill_value", "_unsigned_dtype",
}


def rasters_of(dataset):
    """The variables of a Dataset that have both dimensions of a raster, with their names."""
    found = []
    for name in dataset.data_vars:
        data = dataset[name]
        if data.dtype.kind in "biuf" and all(_dimension(data, axis) is not None for axis in AXES):
            mapping = _grid_mapping(data)
            if mapping in dataset.data_vars:
                data = data.assign_coords({mapping: dataset[mapping].variable})
            found.append((str(name), data))
    return found


def _dimension(data, axis):
    """The name of a dimension, or `None`."""
    names, standard_name, units = AXES[axis]
    on_a_map = f"projection_{axis.lower()}_"
    said = {
        "standard_name": (
            standard_name, f"grid_{standard_name}", f"{on_a_map}coordinate", f"{on_a_map}angular_coordinate",
        ),
        "axis": (axis,),
        "name": names,
        "units": (units,),
    }
    for key, answers in said.items():
        for dim in data.dims:
            attributes = data.coords[dim].attrs if dim in data.coords else {}
            if (str(dim).lower() if key == "name" else attributes.get(key)) in answers:
                return dim
    return None


def file_of(data):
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
        if not np.all(np.isfinite(places)) or not (
            np.abs(places - start - step * (np.arange(size) + 0.5)).max() <= 0.01 * abs(step)
        ):
            return None
    crs = _crs_of(data)
    if isinstance(crs, dict) or (crs is None) != (dataset.crs is None):
        return None
    if crs and not projection.is_same(crs, dataset.crs.to_wkt()):
        return None
    nodata, (scales, offsets) = _nodata_of(data), _scales_of(data, data.shape[0] if data.ndim > 2 else 1)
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


def _nodata_of(data):
    """The value that marks missing pixels."""
    import numpy as np

    # What was set through rioxarray belongs to this object, and not to arrays made from it.
    rio = getattr(data, "rio", None)
    rio_nodata = None
    if rio is not None:
        with contextlib.suppress(Exception):
            rio_nodata = rio.nodata
    if rio_nodata is not None:
        values = [rio_nodata]
    else:
        values = [
            data.attrs[name]
            for name in ("_FillValue", "missing_value", "nodata")
            if data.attrs.get(name) is not None
        ]
    if not values:
        return None
    flat = np.asarray(values[0]).ravel()
    if flat.size == 0:
        return None
    value = flat[0].item()
    if value is None:
        return None
    if isinstance(value, str):
        try:
            return float(value)
        except ValueError:
            return None
    return value


def _scales_of(data, count):
    """Scale and offset of each of some bands."""
    import numpy as np

    def each(one, several, default):
        # rioxarray gives a number for each band of the file if they differ.
        numbers = data.attrs.get(several)
        if numbers is None:
            return [float(data.attrs.get(one, default))] * count
        numbers = list(numbers)
        if "band" in data.coords:
            bands = np.atleast_1d(data.coords["band"].values)
            if bands.dtype.kind in "iu":
                if all(1 <= int(band) <= len(numbers) for band in bands):
                    return [float(numbers[int(band) - 1]) for band in bands]
                if all(0 <= int(band) < len(numbers) for band in bands) and len(bands) == count:
                    return [float(numbers[int(band)]) for band in bands]
        return list(map(float, numbers))

    return each("scale_factor", "scales", 1.0), each("add_offset", "offsets", 0.0)


def read(data, assumed_crs, read_crs, missing):
    """A `reader.Reader` for a DataArray. `assumed_crs` gives the CRS if it does not say it, and
    `read_crs` asks the engine what a CRS and the units of coordinates mean."""
    np = need("numpy", "a DataArray")
    x, y = (_dimension(data, axis) for axis in AXES)
    for axis, dim in zip(AXES, (x, y)):
        if dim is None:
            names = ", ".join(map(str, data.dims))
            raise ValueError(f"cannot tell which dimension of the raster is {axis.lower()}: {names}")
        if dim not in data.coords:
            raise ValueError(f"the raster has no coordinates along {dim}")
    others = [dim for dim in data.dims if dim not in (x, y)]
    crs, nodata = _crs_of(data), _nodata_of(data)
    data = data.squeeze([dim for dim in others if data.sizes[dim] == 1])
    if data.ndim > 3:
        raise ValueError(f"besides {y} and {x} a raster can have one more dimension, and not {others}")
    data = data.transpose(..., y, x)

    if crs is not None:
        crs = crs if isinstance(crs, dict) else projection.text(crs)
    elif _are_global(data, x, y):
        crs = assumed_crs(LONGITUDE_LATITUDE)
    elif (described := _grid_mapping(data)) in (None, *data.coords):
        crs = assumed_crs()
    else:
        crs = assumed_crs(fault=(
            f"the CRS of the raster is described in the variable {described}, which is not part of it; "
            'open the file with decode_coords="all", or name the CRS with raster_crs'
        ))
    crs, transform = _place(data, x, y, crs, read_crs)

    scales, offsets = _scales_of(data, data.shape[0] if data.ndim > 2 else 1)
    # Values that are not in memory are read when they are needed.
    is_loaded = getattr(data.variable, "_in_memory", False)
    values, make = (data.values, reader.from_array) if is_loaded else (data.variable, reader.from_variable)
    return make(values, transform, crs, nodata, scales, offsets, missing)


def in_memory(data, read_crs):
    """What `Engine.infuse_array` needs for a DataArray."""
    np = need("numpy", "a DataArray")
    if len(data.dims) < 2:
        raise ValueError(f"a raster has rows and columns, and not only {data.dims}")
    y, x = _dimension(data, "Y"), _dimension(data, "X")
    if y is None and x is None:
        y, x = data.dims[-2], data.dims[-1]
    elif y is None:
        y = next(dim for dim in reversed(data.dims) if dim != x)
    elif x is None:
        x = next(dim for dim in reversed(data.dims) if dim != y)
    others = [dim for dim in data.dims if dim not in (x, y)]
    values = np.asarray(data.values)
    values = values.transpose([data.dims.index(dim) for dim in (*others, y, x)])
    if len(others) > 1:
        more = [size for size in values.shape[:-2] if size > 1]
        if len(more) > 1:
            raise ValueError(f"besides {y} and {x} a raster can have one more dimension, and not {others}")
        values = values.reshape(*more, *values.shape[-2:])
    crs = _crs_of(data)
    has_coordinates = all(dim in data.coords for dim in (x, y))
    if crs is None and has_coordinates and _are_global(data, x, y):
        crs = LONGITUDE_LATITUDE
    if crs is None:
        raise ValueError(
            "Could not determine explicit CRS from DataArray (.rio.crs, .attrs['crs'], or coords['spatial_ref'])"
        )
    crs = crs if isinstance(crs, dict) else projection.text(crs)

    stored = None
    if hasattr(data, "rio"):
        # It fails for names of dimensions that it does not know.
        with contextlib.suppress(Exception):
            stored = data.rio.transform()
    is_rotated = stored is not None and (stored.b or stored.d)
    if is_rotated or stored is not None and (not has_coordinates or 1 in values.shape[-2:]):
        (crs, _), transform = read_crs(crs), stored.to_gdal()
    elif has_coordinates:
        crs, transform = _place(data, x, y, crs, read_crs)
    else:
        raise ValueError(f"the raster has no coordinates along {y} and {x}")
    scale, offset = _scales_of(data, values.shape[0] if values.ndim > 2 else 1)
    return {
        "array": values, "transform": transform, "crs": crs, "nodata": _nodata_of(data),
        "scale": scale, "offset": offset, "unit": data.attrs.get("units"),
    }


def _grid_mapping(data):
    """Name of the variable that describes the CRS."""
    return getattr(data, "encoding", {}).get("grid_mapping", data.attrs.get("grid_mapping"))


def _are_global(data, x, y):
    """Whether the coordinates are longitudes and latitudes between the poles of the Earth. For
    Zarr, the engine finds it out in the same way."""
    names = ("longitude", "latitude", "lon", "lat")
    for dim in (x, y):
        attributes = data.coords[dim].attrs
        name, units = attributes.get("standard_name"), str(attributes.get("units", ""))
        if name not in names[:2] if name else not (
            units.startswith(("degrees_e", "degrees_n")) or str(dim).lower() in names
        ):
            return False
    return True


def _crs_of(data):
    """The CRS, or the attributes that describe it for climate data."""
    holders = [data.attrs]
    mapping = _grid_mapping(data) or "spatial_ref"
    if mapping in data.coords:
        holders.append(data.coords[mapping].attrs)
    described = None
    for holder in holders:
        for name in ("crs_wkt", "spatial_ref", "crs", "proj4", "proj4_string", "proj4text"):
            if isinstance(holder.get(name), str) and holder[name].strip():
                described = described or holder[name]
        if "grid_mapping_name" in holder:
            described = described or _plain(holder)
    rio = getattr(data, "rio", None)
    crs = None
    if rio is not None:
        with contextlib.suppress(Exception):
            crs = rio.crs
    # The engine knows attributes better than rioxarray does, but not what somebody has said since.
    if crs is None:
        return described
    if isinstance(described, dict):
        from_attrs = None
        with contextlib.suppress(Exception):
            from_attrs = data.copy(deep=False).rio.crs
        if from_attrs == crs:
            return described
    return crs.to_wkt()


def _plain(attributes):
    """Those that JSON can have."""
    found = {}
    for name, value in attributes.items():
        value = value.tolist() if hasattr(value, "tolist") else value
        with contextlib.suppress(TypeError, ValueError):
            json.dumps(value, allow_nan=False)
            found[str(name)] = value
    return found


def _place(data, x, y, crs, read_crs):
    """The CRS as text, and the transform of GDAL in its units."""
    import numpy as np

    crs, factors = read_crs(crs, [data.coords[dim].attrs.get("units") for dim in (x, y)])
    transform = []
    for dim, factor in zip((x, y), factors):
        places = np.asarray(data.coords[dim].values, dtype="f8")
        if places.ndim != 1 or len(places) < 2:
            raise ValueError(f"the raster needs two or more coordinates along {dim}")
        step = (places[-1] - places[0]) / (len(places) - 1)
        # Coordinates are often rounded to a few digits, or stored as Float32.
        even = places[0] + step * np.arange(len(places))
        if (
            not np.all(np.isfinite(places))
            or not step
            or not (np.abs(places - even).max() <= 0.01 * abs(step))
        ):
            raise ValueError(f"the coordinates along {dim} are not evenly spaced")
        start, step = (places[0] - 0.5 * step) * factor, step * factor
        transform += [start, step if dim == x else 0.0, 0.0 if dim == x else step]
    return crs, transform

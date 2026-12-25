"""DataArrays and Datasets of xarray as rasters."""
from __future__ import annotations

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
            found.append((str(name), data))
    return found


def _dimension(data, axis):
    """The name of a dimension, or `None`."""
    names, standard_name, units = AXES[axis]
    standard_names = (standard_name, f"grid_{standard_name}", f"projection_{axis.lower()}_coordinate")
    for dim in data.dims:
        attributes = data.coords[dim].attrs if dim in data.coords else {}
        if (
            str(dim).lower() in names
            or attributes.get("axis") == axis
            or attributes.get("standard_name") in standard_names
            or attributes.get("units") == units
        ):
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
        if np.abs(places - start - step * (np.arange(size) + 0.5)).max() > 0.01 * abs(step):
            return None
    crs = _crs_of(data)
    if (crs is None) != (dataset.crs is None) or crs and not projection.is_same(crs, dataset.crs.to_wkt()):
        return None
    nodata, (scales, offsets) = _nodata_of(data), _scales_of(data)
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
    if rio is not None and rio.nodata is not None:
        values = [rio.nodata]
    else:
        values = [data.attrs[name] for name in ("_FillValue", "missing_value", "nodata") if name in data.attrs]
    return np.asarray(values[0]).ravel()[0].item() if values else None


def _scales_of(data):
    """Scale and offset of each band of an array with the dimensions band, row and column."""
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


def read(data, assumed_crs, missing):
    """A `reader.Reader` for a DataArray. `assumed_crs` gives the CRS if it does not say it."""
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

    scales, offsets = _scales_of(data)
    # Values that are not in memory are read when they are needed.
    is_loaded = getattr(data.variable, "_in_memory", False)
    values, make = (data.values, reader.from_array) if is_loaded else (data.variable, reader.from_variable)
    return make(values, transform, crs, nodata, scales, offsets, missing)


def _grid_mapping(data):
    """Name of the variable that describes the CRS."""
    return data.encoding.get("grid_mapping", data.attrs.get("grid_mapping"))


def _crs_of(data):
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
            return need("pyproj", f"the CRS in {mapping}").CRS.from_cf(holder)
    return None

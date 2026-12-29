"""Rasters in all usual forms, and how the engine gets to their pixels."""
from __future__ import annotations

import contextlib
import math
import os
import sys

from skarve import projection
from skarve.common import BUCKETS, SERVERS, need, run_cancellable, suffix_of
from skarve.engine import Engine, EngineError, RequestError, Source, _normalize_source_spec
from skarve.zones import LONGITUDE_LATITUDE

SUFFIXES = {".tif", ".tiff", ".vrt", ".nc", ".skv", ".zarr", ".img", ".jp2", ".asc"}
# What the engine calls a CRS that nobody knows. It equals only itself.
LOCAL_CRS = "LOCAL"
# What the engine says about rasters that it cannot read, but rasterio perhaps can.
OTHER_RASTERS = (
    "not a TIFF file",
    "needs a build of Skarve with GDAL",
    "missing codec",
    "unsupported source transport",
    "does not tell when the remote source changes",
    "sends only whole files",
)
NO_CRS = "does not say its CRS"


def mosaic(files, **options):
    """Files that lie side by side, as one raster for `zonal_stats` or `Skarve.infuse`.

    >>> zonal_stats("counties.gpkg", mosaic(["north.tif", "south.tif"]))

    The pixels of all files have to be on the same grid. Where several files have a pixel, the
    first of them counts in which it is not missing. A path such as `"tiles/*.tif"` also stands for
    a mosaic, and needs no `mosaic`. `options` are other parts of a source specification, such as
    `crs`.
    """
    files = [files] if isinstance(files, (str, os.PathLike)) else files
    return {"locations": [os.fspath(file) for file in files], **options}


def is_raster(value):
    """Whether something can only be a raster, and not zones."""
    if isinstance(value, (str, os.PathLike)):
        return suffix_of(value) in SUFFIXES
    if isinstance(value, (list, tuple)):
        return bool(value) and is_raster(value[0])
    if isinstance(value, dict):
        is_geojson = "type" in value or "coordinates" in value
        return _is_specification(value) or bool(value) and not is_geojson and is_raster(next(iter(value.values())))
    return isinstance(value, Source) or _is_dataset(value) or hasattr(value, "data_vars") or _is_data_array(value)


def is_weights_raster(weights):
    """Whether weights come from another raster, and not from a band or the area of the pixels."""
    if weights is None or isinstance(weights, str) and weights == "area":
        return False
    if isinstance(weights, bool):
        raise TypeError("weights cannot be a bool")
    if isinstance(weights, str) and weights and all(c.isalnum() or c == "_" for c in weights) and not os.path.exists(weights):
        raise RequestError(f'weights are the number of a band, or "area", or another raster, and not {weights!r}')
    return not hasattr(weights, "__index__") or getattr(weights, "ndim", 0) > 0


def _is_specification(value):
    return isinstance(value, dict) and ("location" in value or "locations" in value)


def _is_dataset(value):
    """Whether something is an open dataset of rasterio."""
    return hasattr(value, "nodatavals") and hasattr(value, "read")


def _is_data_array(value):
    return hasattr(value, "dims") and hasattr(value, "coords")


def _is_array(value):
    """Whether something is a NumPy array, or can be one."""
    return hasattr(value, "__array__") and not _is_data_array(value)


class Raster:
    """One raster of a call. The engine opens it if it can. Otherwise Python code reads it."""

    def __init__(self, name=None, *, location=None, source=None, spec=None, is_right=None, read=None, borrow=None):
        # What names of columns begin with. The engine finds one for files.
        self.name, self.location = name, location
        # A source that is open already.
        self.source = source
        # What the engine can try to open, and whether the result is what the caller means.
        self.spec, self.is_right = spec, is_right
        # Gives a `reader.Reader`. The argument is why the engine cannot open it, if it has tried.
        self.read = read
        # Optional fast zero-copy native registration returning a Source, or None to fall back to `read`.
        self.borrow = borrow
        # Its id in the engine, and its size, transform and CRS, when it is open.
        self.id = self.grid = None
        self.error = None


class Rasters:
    """The rasters of one call, in one engine. What was not open before is closed at the end."""

    def __init__(self, *, raster_crs, zones_crs, missing, threads, engine=None):
        # As text, or `None` if the caller does not name them.
        self.raster_crs = None if raster_crs is None else projection.text(raster_crs)
        self.zones_crs = None if zones_crs is None else projection.text(zones_crs)
        # Values that mark missing pixels, besides those that a raster itself names.
        self.missing = missing
        self._threads = threads
        self._server = None
        self.engine, self.is_own_engine = engine, False
        self.all, self.weights = [], None
        # Whether there can be several, so that names of columns begin with that of the raster.
        self.have_names = False
        # What the caller should know.
        self.warnings = []
        # Sources that were not open before.
        self._opened = []

    @property
    def server(self):
        if self._server is None:
            from skarve import reader

            self._server = reader.Server(self._threads)
        return self._server

    def run_engine(self, work):
        if self._server is not None:
            return self._server.run(self.engine, work)
        return run_cancellable(self.engine, work)

    def open(self, raster, transform=None, weights=None, weights_transform=None):
        """Open the rasters of a call, and the one with the weights if there is one."""
        rasters, self.have_names = _all_of(raster)
        if transform is not None and not any(_is_array(item) for _, item in rasters):
            raise TypeError("transform is only for a NumPy array")
        if weights_transform is not None and not _is_array(weights):
            raise TypeError("weights_transform is only for a NumPy array")
        self.all = [self._find(name, item, transform) for name, item in rasters]
        if weights is not None and not _is_array(weights):
            self.weights = self._find(None, weights, are_weights=True)
        self._choose_engine()
        self._open(self.all, self.weights)
        for item in self.all:
            self._read(item)
        if weights is None:
            return
        first = self.all[0].grid
        if _is_array(weights):
            rows, columns = weights.shape[-2:]
            if weights_transform is None and (rows, columns) != (first["height"], first["width"]):
                raise ValueError(
                    f"weights with {rows} rows and {columns} columns need weights_transform, because the raster "
                    f"has {first['height']} rows and {first['width']} columns"
                )
            transform = first["transform"] if weights_transform is None else weights_transform
            crs = self._assumed_crs_of_weights()
            self.weights = Raster(read=lambda _: _from_array(weights, transform, crs, ()),
                                  borrow=lambda: self._borrow_array(weights, transform, crs))
        elif self.weights.error and NO_CRS in str(self.weights.error):
            # It is that of the raster, which was not open yet.
            self._open(self.all[:1], self.weights)
        self._read(self.weights)

    def close(self):
        if self.is_own_engine:
            self.engine.close()
        else:
            for id in self._opened:
                with contextlib.suppress(EngineError):
                    self.engine.close_source(id)
        if self._server is not None:
            self._server.close()

    def _choose_engine(self):
        sources = [raster.source for raster in (*self.all, self.weights) if raster and raster.source]
        for source in sources:
            source._ensure_open()
        engines = {id(source.engine): source.engine for source in sources}
        if self.engine is not None:
            engines[id(self.engine)] = self.engine
        if len(engines) > 1:
            raise ValueError("the sources of one call have to belong to the same Skarve object")
        self.engine = next(iter(engines.values()), None)
        if self.engine is None:
            self.engine, self.is_own_engine = Engine(), True

    def _open(self, rasters, weights):
        """Let the engine open rasters, which it does at the same time."""

        def describe(raster):
            if raster.source or raster.id:
                return {"id": raster.id or raster.source.id}
            self.engine._source_sequence += 1
            return {"id": f"__skarve_raster_{self.engine._source_sequence}", "spec": raster.spec}

        rasters = [raster for raster in rasters if raster.source or raster.id or raster.spec]
        weights = [weights] if weights and (weights.source or weights.spec) else []
        if not rasters and not weights:
            return
        # Fast path: when every raster/weights item is already an open Source handle, reuse its
        # metadata directly without a redundant `open_rasters` FFI round-trip.
        if all(
            r.source is not None and not r.source.closed and r.spec is None
            and isinstance(r.source.metadata, dict) and "metadata" in r.source.metadata
            for r in (*rasters, *weights)
        ):
            for raster in (*rasters, *weights):
                raster.id = raster.source.id
                raster.grid = raster.source.metadata["metadata"]["grid"]
            return
        wanted, wanted_weights = ([describe(raster) for raster in some] for some in (rasters, weights))
        request = {"op": "open_rasters", "rasters": wanted, "weights": next(iter(wanted_weights), None),
                   "crs": self.zones_crs, "raster_crs": self.raster_crs}
        # Before the work, which can be interrupted. To close what was not opened does no harm.
        self._opened += [asked["id"] for asked in (*wanted, *wanted_weights) if "spec" in asked]
        answer = self.run_engine(lambda: self.engine.call(request))
        self.warnings += answer["warnings"]
        answers = [*answer["rasters"], answer["weights"]]
        for raster, asked, found in zip([*rasters, *weights], [*wanted, *wanted_weights], answers):
            raster.name = raster.name or found["name"]
            raster.error = EngineError(found["error"]) if "error" in found else None
            if raster.error or raster.is_right and "spec" in asked and not raster.is_right(found):
                continue
            raster.id, raster.grid = asked["id"], found["grid"]

    def _borrow_array(self, values, transform, crs, nodata=None, scales=None, offsets=None):
        """Zero-copy single-call native memory source for eligible NumPy arrays, or None."""
        if hasattr(values, "dask"):
            return None
        np = need("numpy", "an array")
        arr = np.asanyarray(values)
        return self.engine._register_borrowed_array(
            arr, _geotransform(transform), crs, nodata=nodata, scale=scales, offset=offsets, allow_rotated=True
        )

    def _borrow_data_array(self, data, assumed_crs, missing):
        """Extract a DataArray once and use direct zero-copy memory when eligible, else a Reader."""
        from skarve import data_arrays, reader

        is_loaded, values, transform, crs, nodata, scales, offsets = data_arrays.extract(
            data, assumed_crs, self.engine._read_crs
        )
        if is_loaded:
            source = self.engine._register_borrowed_array(
                values, transform, crs, nodata=nodata, scale=scales, offset=offsets, allow_rotated=True
            )
            if source is not None:
                return source
            return self.server.register(
                reader.from_array(values, transform, crs, nodata, scales, offsets, missing), self.engine
            )
        return self.server.register(
            reader.from_variable(values, transform, crs, nodata, scales, offsets, missing), self.engine
        )

    def _read(self, raster):
        """Let Python read a raster that the engine cannot open."""
        if raster.id is not None:
            return
        try:
            source = raster.borrow() if raster.borrow is not None else None
            if source is None:
                if raster.read is None:
                    raise raster.error
                source = self.server.register(raster.read(raster.error), self.engine)
        except EngineError as error:
            if raster is self.weights:
                raise EngineError(f"the weights raster: {error}") from error
            if self.have_names:
                raise EngineError(f"raster {self._name_of(raster)}: {error}") from error
            raise
        self._opened.append(source.id)
        raster.id, raster.grid = source.id, source.metadata["metadata"]["grid"]

    def _name_of(self, raster):
        if not raster.name and raster.location:
            raster.name = self.engine.call({"op": "raster_name", "location": raster.location})["name"]
        return raster.name or f"raster_{self.all.index(raster) + 1}"

    def request(self):
        """The rasters as a request names them."""
        names = [self._name_of(raster) if self.have_names else None for raster in self.all]
        return [{"source": raster.id, "name": name} for raster, name in zip(self.all, names)]

    def _assumed_crs(self, guess=None, fault=None):
        """The CRS of a raster that does not say it itself."""
        if self.raster_crs is not None:
            return self.raster_crs
        if fault is not None:
            raise ValueError(fault)
        if guess is not None or self.zones_crs is None:
            return guess or LOCAL_CRS
        name = projection.name(self.zones_crs)
        warning = f"the raster does not say its CRS. It is taken to be that of the zones, {name}"
        if warning not in self.warnings:
            self.warnings.append(warning)
        return self.zones_crs

    def _assumed_crs_of_weights(self, guess=None, fault=None):
        """The same for the raster with the weights, which is on the pixels of the first one."""
        return self.raster_crs or guess or self.all[0].grid["crs"]

    def _find(self, name, raster, transform=None, are_weights=False):
        """Find out how a raster can be opened."""
        assumed_crs, missing = self._assumed_crs, self.missing
        if are_weights:
            assumed_crs, missing = self._assumed_crs_of_weights, ()
        if isinstance(raster, Source):
            return Raster(name, source=raster)
        if _is_dataset(raster):
            return _find_file(name, raster, None, assumed_crs, missing)
        if hasattr(raster, "data_vars"):
            raise _choose_one(raster)
        if _is_data_array(raster):
            from skarve import data_arrays

            name = name or raster.name and str(raster.name)
            found = data_arrays.file_of(raster)
            if found:
                return _find_file(name, *found, assumed_crs, missing)
            return Raster(name, borrow=lambda: self._borrow_data_array(raster, assumed_crs, missing))
        if _is_array(raster):
            if transform is None:
                raise TypeError("a NumPy array needs a transform, which says where its pixels are")
            crs = assumed_crs(self.zones_crs)
            return Raster(
                name,
                read=lambda _: _from_array(raster, transform, crs, missing),
                borrow=lambda: self._borrow_array(raster, transform, crs),
            )
        if isinstance(raster, (str, os.PathLike)):
            raster = {"location": os.fspath(raster)}
        elif isinstance(raster, (list, tuple)):
            # In a list or dictionary of several rasters.
            raster = mosaic(raster)
        if not _is_specification(raster):
            raise TypeError(f"a raster cannot be a {type(raster).__name__}")

        def read(error):
            dataset = _open_with_rasterio(raster, error)
            return _from_dataset(dataset, assumed_crs, missing, raster.get("crs"), raster.get("bands"), self.server)

        spec = _normalize_source_spec(raster)
        return Raster(name, spec=spec, read=read)


def _all_of(raster):
    """The rasters of a call with their names, if they have any, and whether there can be several."""
    if hasattr(raster, "data_vars"):
        from skarve import data_arrays

        found = data_arrays.rasters_of(raster)
        if not found:
            raise _choose_one(raster)
        return found, True
    if isinstance(raster, dict) and not _is_specification(raster):
        found = [(str(name), item) for name, item in raster.items()]
    elif isinstance(raster, (list, tuple)):
        found = [(None, item) for item in raster]
    else:
        return [(None, raster)], False
    if not found:
        raise ValueError("there are no rasters")
    return found, True


def _choose_one(dataset):
    names = ", ".join(map(str, dataset.data_vars))
    return TypeError(f"a Dataset can hold several rasters; choose one of its variables: {names}")


def _find_file(name, dataset, bands, assumed_crs, missing):
    """The file of a dataset of rasterio, if Skarve can read it itself, which is faster."""
    location = dataset.name or ""
    is_file = dataset.mode == "r" and type(dataset).__name__ == "DatasetReader" and (
        location.startswith((*SERVERS, *BUCKETS)) or os.path.isfile(location)
    )
    if "/vsimem/" in location:
        clean_location = None
    elif location.startswith("WarpedVRT(") and location.endswith(")"):
        clean_location = location[10:-1]
    else:
        clean_location = location
    return Raster(
        name,
        location=clean_location,
        spec={"location": location, "bands": bands} if is_file else None,
        is_right=lambda found: _is_the_same(dataset, bands, found),
        read=lambda _: _from_dataset(dataset, assumed_crs, missing, None, bands),
    )


def _is_the_same(dataset, bands, found):
    """Whether the engine has opened what a dataset of rasterio shows. This can also be an overview
    of the file, or have other options."""
    grid, crs = found["grid"], dataset.crs
    return (
        (grid["width"], grid["height"]) == (dataset.width, dataset.height)
        and found["bands"] == len(range(dataset.count) if bands is None else bands)
        and all(map(math.isclose, grid["transform"], _geotransform(dataset.transform)))
        and (crs is None or projection.is_same(crs.to_string(), grid["crs"]))
    )


def _geotransform(transform):
    values = transform.to_gdal() if hasattr(transform, "to_gdal") else transform
    values = [float(value) for value in values]
    if len(values) != 6:
        raise ValueError("a transform is an Affine or a GDAL geotransform of 6 numbers")
    return values


def _from_array(values, transform, crs, missing):
    from skarve import reader

    np, transform = need("numpy", "an array"), _geotransform(transform)
    if hasattr(values, "dask"):
        return reader.from_variable(values, transform, crs, missing=missing)
    # Also what only looks like an array of NumPy.
    return reader.from_array(np.asanyarray(values), transform, crs, missing=missing)


def _open_with_rasterio(spec, error):
    import re

    location = str(spec.get("location", ""))
    # A name such as netcdf:file.nc:variable, but not a path on another drive of Windows.
    has_driver = re.match(r"\w{2,}:(?!//)", location) or location.startswith("/vsi")
    # Keys that somebody has given to rasterio are unknown to the engine.
    env = sys.modules.get("rasterio.env")
    has_keys = env and env.hasenv() and location.startswith(BUCKETS)
    if not has_driver and not has_keys and not any(reason in str(error) for reason in OTHER_RASTERS):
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


def _from_dataset(dataset, assumed_crs, missing, crs=None, bands=None, server=None):
    """A dataset of rasterio that rasterio has to read. With a server, that closes it."""
    from skarve import reader

    if crs is None and dataset.crs:
        crs = dataset.crs.to_string()
    if crs is None:
        # NetCDF files often say only this.
        is_known = "degrees_east" in dataset.tags().values()
        crs = assumed_crs(LONGITUDE_LATITUDE if is_known else None)
    return reader.from_dataset(dataset, _geotransform(dataset.transform), crs, missing, bands, server)

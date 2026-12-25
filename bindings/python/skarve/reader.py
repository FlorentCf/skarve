"""Rasters that Python code reads, one block after the other, when the engine needs them."""
from __future__ import annotations

import contextlib
import ctypes
import json
import math
import queue
import sys
import threading

from skarve.engine import EngineError, Source


class _Block(ctypes.Structure):
    """SkarveBlock in skarve_v05.h."""

    _fields_ = [
        ("x", ctypes.c_size_t),
        ("y", ctypes.c_size_t),
        ("width", ctypes.c_size_t),
        ("height", ctypes.c_size_t),
        ("band", ctypes.c_size_t),
        ("bands", ctypes.c_size_t),
        ("values", ctypes.c_void_p),
        ("valid", ctypes.c_void_p),
        ("reason", ctypes.c_void_p),
        ("reason_bytes", ctypes.c_size_t),
    ]


_READ = ctypes.CFUNCTYPE(ctypes.c_int32, ctypes.c_void_p, ctypes.POINTER(_Block))
FILLED, MASKED, FAILED = 1, 2, 3

# The types of the engine, and those that it gets instead of others.
TYPES = {
    "u1": "byte",
    "i1": "int8",
    "u2": "uint16",
    "i2": "int16",
    "u4": "uint32",
    "i4": "int32",
    "f4": "float32",
    "f8": "float64",
}
INSTEAD = {"b1": "u1", "f2": "f4", "f12": "f8", "f16": "f8", "i8": "f8", "u8": "f8"}


class Band:
    """What the engine has to know about a band. `nodata` is compared with the values as stored."""

    def __init__(self, dtype, nodata=None, scale=1.0, offset=0.0):
        kind = dtype.kind + str(dtype.itemsize)
        self.type = INSTEAD.get(kind, kind)
        if self.type not in TYPES:
            raise TypeError(f"a raster cannot have values of type {dtype}")
        self.nodata, self.scale, self.offset = nodata, float(scale), float(offset)

    def describe(self):
        # NaN and infinity cannot be written in JSON, and always count as missing.
        nodata = None if self.nodata is None or self.nodata - self.nodata != 0 else float(self.nodata)
        return {"data_type": TYPES[self.type], "nodata": nodata, "scale": self.scale, "offset": self.offset}


class Reader:
    """A raster that is read block by block.

    `fetch` gets a list of blocks, each as slices of its bands, rows and columns. For each it gives
    an array of the values, and one that is true where they exist, or None if that is everywhere.
    """

    def __init__(self, shape, transform, crs, bands, fetch, *, block=(1, 1, 1), missing=()):
        self.height, self.width = shape
        self.transform, self.crs, self.bands = transform, crs, bands
        self.fetch = fetch
        # Columns, rows and bands of the blocks in which the raster is stored.
        self.block = block
        # More values that mark missing pixels.
        self.missing = missing
        # Whether every thread may read. Otherwise only the one that asks for the statistics.
        self.is_shared = False
        # Whether to read all blocks at once that threads of the engine wait for.
        self.reads_many = False
        # Gives a context manager for another `fetch`, with which one more thread can read.
        self.open_again = None
        self.helpers = 0
        # Why the raster cannot be read.
        self.error = None
        self._requests = queue.SimpleQueue()
        self._inbox = None
        self._open = set()
        self._threads = []
        self._is_over = False

    def register(self, engine):
        """Make this a source of the engine."""
        description = {
            "width": self.width,
            "height": self.height,
            "transform": self.transform,
            "crs": self.crs,
            "bands": [band.describe() for band in self.bands],
            "block": self.block,
        }
        function = _READ(self._read)
        name = f"reader{id(self)}"
        if not engine._guard.acquire(blocking=False):
            raise EngineError("session busy; use separate bounded sessions")
        try:
            with engine._state:
                if not engine._handle:
                    raise EngineError("engine is closed")
                handle = engine._handle
            register = engine._lib.re_register_reader
            register.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_char_p, _READ, ctypes.c_void_p]
            register.restype = ctypes.c_void_p
            # The engine can call it until it has closed the source.
            engine._pinned_arrays.setdefault(name, []).append(function)
            pointer = register(handle, name.encode(), json.dumps(description).encode(), function, None)
            if not pointer:
                raise EngineError("native returned null")
            try:
                response = json.loads(ctypes.string_at(pointer))
            finally:
                engine._lib.re_free_string(pointer)
        finally:
            engine._guard.release()
        if not response["ok"]:
            raise EngineError(response["error"])
        source = Source(engine, name, response["result"])
        source.reader = self
        return source

    def _read(self, _, block):
        """Called by the engine in any of its threads, which waits for the answer."""
        try:
            request = _Request(self, block.contents)
            if self.is_shared:
                self._answer([request], self.fetch)
                return request.answer
            self._open.add(request)
            if self._is_over:
                request.fail("the query is over")
            inbox = self._inbox
            if inbox is not None:
                inbox.put((self, request))
            else:
                self._requests.put(request)
            request.is_done.wait()
            self._open.discard(request)
            return request.answer
        except Exception as error:
            self.error = self.error or error
            return FAILED

    def _answer(self, requests, fetch):
        try:
            if self.error is None:
                places = [request.place for request in requests]
                for request, found in zip(requests, fetch(places), strict=True):
                    request.fill(*found)
        except Exception as error:
            self.error = self.error or error
        for request in requests:
            # This does nothing if it is filled.
            request.fail(f"{type(self.error).__name__}: {self.error}")

    def serve(self, is_done):
        """Read what the engine asks for, in this thread, until `is_done` returns true."""
        while not is_done():
            # Not longer, because on Windows nothing can interrupt this.
            with contextlib.suppress(queue.Empty):
                requests = [self._requests.get(timeout=0.1)]
                if self.reads_many:
                    with contextlib.suppress(queue.Empty):
                        while True:
                            requests.append(self._requests.get_nowait())
                elif len(self._threads) < self.helpers and not self._requests.empty():
                    helper = _Helper(self)
                    self._threads.append(helper)
                    helper.start()
                self._answer([request for request in requests if request is not None], self.fetch)

    def finish(self):
        """Say to all threads that read that the engine is done."""
        self._is_over = True
        inbox = self._inbox
        if inbox is not None:
            inbox.put(None)
        for _ in range(1 + len(self._threads)):
            self._requests.put(None)

    def stop(self):
        """Do not read any more. The engine gets no blocks from now on."""
        self.finish()
        for request in list(self._open):
            request.fail("the query is over")

    def wait(self):
        """Wait for the other threads that read, which is after [`finish`]."""
        for helper in self._threads:
            helper.is_finished.wait()


class _MultiServer:
    """Serve multiple non-shared Python readers on the calling thread without deadlock."""

    def __init__(self, readers):
        self.readers = list(readers)
        self.inbox = queue.SimpleQueue()
        for r in self.readers:
            r._is_over = False
            r._inbox = self.inbox

    def serve(self, is_done):
        while not is_done():
            with contextlib.suppress(queue.Empty):
                item = self.inbox.get(timeout=0.1)
                if item is None:
                    continue
                target, req = item
                grouped = {target: [req]}
                with contextlib.suppress(queue.Empty):
                    while True:
                        nxt = self.inbox.get_nowait()
                        if nxt is not None:
                            t, r = nxt
                            grouped.setdefault(t, []).append(r)
                for rdr, reqs in grouped.items():
                    if rdr.reads_many:
                        rdr._answer(reqs, rdr.fetch)
                    else:
                        for single in reqs:
                            rdr._answer([single], rdr.fetch)

    def finish(self):
        for r in self.readers:
            r.finish()

    def stop(self):
        for r in self.readers:
            r.stop()

    def wait(self):
        for r in self.readers:
            r.wait()
            r._inbox = None

    def first_error(self):
        for r in self.readers:
            if r.error is not None:
                return r.error
        return None


class _Helper(threading.Thread):
    """Another thread that reads blocks, with its own access to the raster."""

    def __init__(self, reader):
        super().__init__(name="skarve reader", daemon=True)
        self.reader = reader
        self.is_finished = threading.Event()

    def run(self):
        reader = self.reader
        try:
            with reader.open_again() as fetch:
                while not reader._is_over:
                    request = reader._requests.get()
                    if request is not None:
                        reader._answer([request], fetch)
        except Exception:
            # The other threads manage without this one.
            pass
        finally:
            self.is_finished.set()


class _Request:
    """A block that a thread of the engine waits for."""

    def __init__(self, reader, block):
        self.reader, self.block = reader, block
        self.place = (
            slice(block.band, block.band + block.bands),
            slice(block.y, block.y + block.height),
            slice(block.x, block.x + block.width),
        )
        self.answer = None
        self.lock = threading.Lock()
        self.is_done = threading.Event()

    def fill(self, values, present=None):
        import numpy as np

        block, shape = self.block, tuple(part.stop - part.start for part in self.place)
        if isinstance(values, np.ma.MaskedArray):
            present, values = ~np.ma.getmaskarray(values), values.data
        if values.shape != shape or present is not None and present.shape != shape:
            raise ValueError(f"a block of the raster has the shape {values.shape} instead of {shape}")
        if values.dtype.kind in "iu" and values.dtype.itemsize == 8:
            values, present = self._as_float(values, present)
        with self.lock:
            # Otherwise the engine does not wait any more, and the memory is gone.
            if self.answer is None:
                kind = self.reader.bands[block.band].type
                np.copyto(_memory(block.values, kind, shape), values, casting="same_kind")
                if present is not None:
                    np.copyto(_memory(block.valid, "?", shape), present, casting="unsafe")
                self.answer = FILLED if present is None else MASKED
        self.is_done.set()

    def _as_float(self, values, present):
        """The engine has no 64-bit integers. A Float64 holds whole numbers up to 2**53."""
        import numpy as np

        limits = np.iinfo(values.dtype)
        found, exists = np.empty(values.shape, "f8"), np.empty(values.shape, "?")
        for i, band in enumerate(values):
            nodata = self.reader.bands[self.place[0].start + i].nodata
            missing = [v for v in (nodata, *self.reader.missing) if v is not None and limits.min <= v <= limits.max]
            exists[i] = ~np.isin(band, np.array([v for v in missing if v == int(v)], values.dtype))
            if present is not None:
                exists[i] &= present[i].astype(bool)
            band = np.where(exists[i], band, 0)
            if max(int(band.max()), -int(band.min())) > 1 << 53:
                raise ValueError("64-bit integers beyond 2**53 are not supported")
            found[i] = band
        return found, exists

    def fail(self, reason):
        """Say that the block cannot be read, unless it is there."""
        with self.lock:
            if self.answer is None:
                text = reason.encode()[: self.block.reason_bytes - 1] + b"\0"
                ctypes.memmove(self.block.reason, text, len(text))
                self.answer = FAILED
        self.is_done.set()


def _memory(address, kind, shape):
    """An array in memory of the engine."""
    import numpy as np

    size = math.prod(shape) * np.dtype(kind).itemsize
    return np.frombuffer((ctypes.c_uint8 * size).from_address(address), kind).reshape(shape)


# What can be read


def from_array(values, transform, crs, nodata=None, scales=None, offsets=None, missing=()):
    """A NumPy array with the dimensions band, row and column, or just row and column."""
    if values.ndim not in (2, 3) or not values.size:
        raise ValueError(f"a raster is an array of two or three dimensions, and not of the shape {values.shape}")
    values = values if values.ndim == 3 else values[None]
    bands = _bands(values, nodata, scales, offsets)
    reader = Reader(
        values.shape[1:], transform, crs, bands, lambda places: [(values[place], None) for place in places],
        missing=missing,
    )
    reader.is_shared = True
    return reader


def _bands(values, nodata, scales, offsets):
    count = values.shape[0] if values.ndim == 3 else 1
    scales, offsets = scales or [1.0] * count, offsets or [0.0] * count
    return [Band(values.dtype, nodata, scale, offset) for scale, offset in zip(scales, offsets, strict=True)]


def from_dataset(dataset, transform, crs, missing=(), indexes=None):
    """An open dataset of rasterio, or some of its bands, which are counted from 0."""
    import numpy as np

    indexes = list(range(dataset.count)) if indexes is None else indexes
    # Whether pixels are missing for another reason than their value in this band.
    bands, has_mask = [], []
    for i in indexes:
        flags = {flag.name for flag in dataset.mask_flag_enums[i]}
        nodata = dataset.nodatavals[i] if flags == {"nodata"} else None
        bands.append(Band(np.dtype(dataset.dtypes[i]), nodata, dataset.scales[i], dataset.offsets[i]))
        has_mask.append(flags not in ({"all_valid"}, {"nodata"}))
    rows, columns = dataset.block_shapes[0]
    is_together = dataset.interleaving is not None and dataset.interleaving.name == "pixel"
    together = len(bands) if is_together and len({band.type for band in bands}) == 1 else 1

    def fetch_from(dataset):
        def fetch(places):
            for part, rows, columns in places:
                numbers = [i + 1 for i in indexes[part]]
                window = (rows.start, rows.stop), (columns.start, columns.stop)
                values = dataset.read(numbers, window=window)
                yield values, dataset.read_masks(numbers, window=window) if any(has_mask[part]) else None

        return fetch

    reader = Reader(
        dataset.shape, transform, crs, bands, fetch_from(dataset), block=(columns, rows, together), missing=missing
    )
    # The driver for JPEG 2000 uses all cores by itself.
    if type(dataset).__name__ == "DatasetReader" and not dataset.driver.startswith("JP2"):
        reader.open_again = _open_again(dataset, fetch_from)
    return reader


def _open_again(dataset, fetch_from):
    from rasterio import Env, env, open

    def describe(dataset):
        # As text, in which NaN is equal to NaN.
        return repr([
            dataset.shape, dataset.dtypes, dataset.nodatavals, dataset.transform, dataset.crs, dataset.block_shapes,
        ])

    # These belong to the thread.
    options = env.getenv() if env.hasenv() else {}
    description = describe(dataset)

    @contextlib.contextmanager
    def again():
        with Env():
            env.setenv(**options)
            options_when_opened = getattr(dataset, "options", {})
            with open(dataset.name, driver=dataset.driver, sharing=False, **options_when_opened) as other:
                if describe(other) != description:
                    raise EngineError("the raster has changed")
                yield fetch_from(other)

    return again


def from_variable(variable, transform, crs, nodata=None, scales=None, offsets=None, missing=()):
    """The same as an xarray variable whose values are not in memory."""
    import numpy as np

    has_bands = variable.ndim == 3
    chunks = variable.chunks
    if chunks is not None:
        block = [max(sizes) for sizes in chunks]
    else:
        stored = variable.encoding.get("preferred_chunks") or {}
        block = [stored.get(dim, 1) for dim in variable.dims]
    block = block if has_bands else [1, *block]

    def fetch(places):
        parts = [variable[place if has_bands else place[1:]].data if chunks else None for place in places]
        if chunks:
            import dask

            found = dask.compute(*parts)
        else:
            found = (variable[place if has_bands else place[1:]].values for place in places)
        for values in found:
            values = values if isinstance(values, np.ndarray) else np.asarray(values)
            yield values if has_bands else values[None], None

    bands = _bands(variable, nodata, scales, offsets)
    reader = Reader(
        variable.shape[-2:], transform, crs, bands, fetch, block=[*map(int, reversed(block))], missing=missing
    )
    reader.reads_many = chunks is not None
    return reader

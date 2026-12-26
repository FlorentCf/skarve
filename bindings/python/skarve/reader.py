"""Rasters that Python code reads, one block after the other, when the engine needs them."""
from __future__ import annotations

import contextlib
import ctypes
import json
import math
import os
import queue
import sys
import threading
import time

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

    def __init__(self, shape, transform, crs, bands, fetch=None, *, block=(1, 1, 1), missing=()):
        self.height, self.width = shape
        self.transform, self.crs, self.bands = transform, crs, bands
        # Only for the thread that asks for the statistics, unless `is_shared`.
        self.fetch = fetch
        # Columns, rows and bands of the blocks in which the raster is stored.
        self.block = block
        # More values that mark missing pixels.
        self.missing = missing
        # Whether the threads of the engine may read themselves.
        self.is_shared = False
        # Opens the raster once more: gives the dataset, and another `fetch` for one more thread.
        self.open_again = None
        # Whether it is faster if several threads read.
        self.has_helpers = False
        # Instead of `fetch`, gives a dask array for a block. Several are computed together.
        self.delay = None
        # Calls the functions above when the engine asks for blocks.
        self.server = None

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
        engine._source_sequence += 1
        name = f"__skarve_reader_{engine._source_sequence}"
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
                self.server.answer([request], self.fetch)
            else:
                self.server.ask(request)
            return request.answer
        except Exception as error:
            self.server.error = self.server.error or error
            return FAILED


class Server:
    """Runs calls of the engine, and reads the blocks of rasters that it asks for meanwhile.

    This is done in the thread of the caller, and by helpers where that is possible.
    """

    def __init__(self, threads=None):
        self.most_helpers = (threads or os.cpu_count() or 1) - 1
        # Why a raster cannot be read.
        self.error = None
        # The datasets that the thread of the caller has opened itself.
        self.datasets = _Datasets()
        self._readers = []
        self._begin()

    def _begin(self):
        """Forget what a query before has left."""
        # Requests that only the thread of the caller can answer, and those for everyone. The bell
        # tells it that there is a new one.
        self._for_caller, self._for_all, self._bell = queue.SimpleQueue(), queue.SimpleQueue(), queue.SimpleQueue()
        self._waiting = set()
        self._helpers = []
        self._is_over = False

    def register(self, reader, engine):
        """Make a raster a source of the engine, and read it for that."""
        reader.server = self
        if not reader.is_shared:
            self._readers.append(reader)
        return reader.register(engine)

    def run(self, engine, work):
        """The result of `work`, which calls the engine. Ctrl-C stops it."""
        if not self._readers and threading.current_thread() is not threading.main_thread():
            # Only the main thread hears of Ctrl-C.
            return work()
        results = []
        self._begin()
        bell = self._bell

        def run():
            # What the engine uses belongs to this thread, which may outlive an interrupted call.
            try:
                result = work(), None
            except BaseException as error:
                result = None, error
            # The caller can begin the next query as soon as it has the result, and this must not end that one.
            self._finish()
            results.append(result)
            bell.put(None)

        threading.Thread(target=run, name="skarve", daemon=True).start()
        try:
            # Not Thread.join(): up to Python 3.12, an interrupt makes it take the thread for finished.
            while not results:
                self._serve()
            self._wait_for_helpers()
        except BaseException:
            while not results:
                with contextlib.suppress(KeyboardInterrupt):
                    engine.cancel()
                    self._stop()
                    time.sleep(0.02)
            self._wait_for_helpers()
            raise
        result, error = results[0]
        if error is not None:
            raise error
        return result

    def ask(self, request):
        """Wait until a block is read. Called in threads of the engine."""
        self._waiting.add(request)
        if self._is_over:
            request.fail("the query is over")
        (self._for_all if request.reader.has_helpers else self._for_caller).put(request)
        self._bell.put(None)
        request.is_done.wait()
        self._waiting.discard(request)

    def answer(self, requests, fetch):
        """Fill blocks. After an error, nothing is read any more."""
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

    def close(self):
        self.datasets.close()

    def _serve(self):
        """Read what the engine asks for now, or wait for it a moment."""
        with contextlib.suppress(queue.Empty):
            # Not longer, because on Windows nothing can interrupt this.
            self._bell.get(timeout=0.1)
        # Nobody else can answer these.
        requests = _all_of(self._for_caller)
        if not requests:
            with contextlib.suppress(queue.Empty):
                requests = [self.next_for_all(wait=False)]
        if self._is_over:
            return
        self._call_helpers()
        delayed = [request for request in requests if request.reader.delay]
        if delayed:
            self.answer(delayed, lambda _: _compute(delayed))
        for request in requests:
            if request.reader.delay is None:
                self.answer([request], request.reader.fetch or self._fetch_again(request.reader))

    def _fetch_again(self, reader):
        return lambda places: self.datasets.fetch_of(reader)(places)

    def _call_helpers(self):
        """Start one for each request that still waits, because all others are busy then."""
        for _ in range(min(self._for_all.qsize(), self.most_helpers - len(self._helpers))):
            helper = _Helper(self, _settings_of_rasterio())
            self._helpers.append(helper)
            try:
                helper.start()
            except RuntimeError:
                # The system allows no more threads. It also works with those that there are.
                self._helpers.remove(helper)
                break

    def give_back(self, request):
        """Leave a request to the thread of the caller."""
        self._for_caller.put(request)
        self._bell.put(None)

    def next_for_all(self, wait=True):
        """A request that every thread can answer, or `None` at the end."""
        request = self._for_all.get(wait)
        if not self._is_over:
            return request
        # The other threads have to see this, too, and a helper can start even now.
        self._for_all.put(None)
        return None

    def _finish(self):
        """Say to all threads that read that the engine is done."""
        self._is_over = True
        self._for_all.put(None)
        self._bell.put(None)

    def _stop(self):
        """Do not read any more. The engine gets no blocks from now on."""
        self._finish()
        for request in list(self._waiting):
            request.fail("the query is over")

    def _wait_for_helpers(self):
        for helper in self._helpers:
            while not helper.is_finished.wait(0.1):
                pass


def _all_of(requests):
    """All requests that wait in a queue."""
    found = []
    with contextlib.suppress(queue.Empty):
        while True:
            found.append(requests.get_nowait())
    return found


def _compute(requests):
    """Blocks of dask arrays, for which dask uses its own threads."""
    import dask
    import numpy as np

    for values in dask.compute(*(request.reader.delay(request.place) for request in requests)):
        yield values if isinstance(values, np.ndarray) else np.asarray(values), None


class _Datasets:
    """Datasets that one thread has open. The one that was used the longest ago is closed first."""

    MOST = 16

    def __init__(self):
        self._open = {}

    def add(self, reader, dataset, fetch):
        self._open[reader] = dataset, fetch
        while len(self._open) > self.MOST:
            oldest = next(iter(self._open))
            self._open.pop(oldest)[0].close()

    def fetch_of(self, reader):
        """A function that reads a raster in this thread."""
        dataset, fetch = self._open.pop(reader, None) or reader.open_again()
        self.add(reader, dataset, fetch)
        return fetch

    def close(self):
        while self._open:
            self._open.popitem()[1][0].close()


def _settings_of_rasterio():
    """Gives a context manager for another thread, in which rasterio has the settings of this one."""
    if "rasterio" not in sys.modules:
        return contextlib.nullcontext
    from rasterio import Env, env

    # These belong to the thread.
    options = env.getenv() if env.hasenv() else {}

    @contextlib.contextmanager
    def settings():
        with Env():
            env.setenv(**options)
            yield

    return settings


class _Helper(threading.Thread):
    """Another thread that reads blocks, with its own access to the rasters."""

    def __init__(self, server, settings):
        super().__init__(name="skarve reader", daemon=True)
        self.server, self.settings = server, settings
        self.is_finished = threading.Event()

    def run(self):
        try:
            with self.settings(), contextlib.closing(_Datasets()) as datasets:
                while request := self.server.next_for_all():
                    self._answer(request, datasets)
        except Exception:
            # The thread of the caller manages without this one.
            pass
        finally:
            self.is_finished.set()

    def _answer(self, request, datasets):
        reader = request.reader
        try:
            fetch = datasets.fetch_of(reader)
        except Exception:
            reader.has_helpers = False
            self.server.give_back(request)
        else:
            self.server.answer([request], fetch)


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


def from_dataset(dataset, transform, crs, missing=(), indexes=None, server=None):
    """An open dataset of rasterio, or some of its bands, which are counted from 0. With a server
    the dataset belongs to that, which closes it."""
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

    reader = Reader(dataset.shape, transform, crs, bands, block=(columns, rows, together), missing=missing)
    if server is None:
        reader.fetch = fetch_from(dataset)
    else:
        server.datasets.add(reader, dataset, fetch_from(dataset))
    if type(dataset).__name__ == "DatasetReader":
        reader.open_again = _open_again(dataset, fetch_from)
        # The driver for JPEG 2000 uses all cores by itself.
        reader.has_helpers = not dataset.driver.startswith("JP2")
    return reader


def _open_again(dataset, fetch_from):
    from rasterio import open

    def describe(dataset):
        # As text, in which NaN is equal to NaN.
        return repr([
            dataset.shape, dataset.dtypes, dataset.nodatavals, dataset.transform, dataset.crs, dataset.block_shapes,
        ])

    name, driver, options = dataset.name, dataset.driver, getattr(dataset, "options", {})
    description = describe(dataset)

    def again():
        other = open(name, driver=driver, sharing=False, **options)
        if describe(other) != description:
            other.close()
            raise EngineError(f"the raster has changed: {name}")
        return other, fetch_from(other)

    return again


def from_variable(variable, transform, crs, nodata=None, scales=None, offsets=None, missing=()):
    """The same as an xarray variable whose values are not in memory, or as an array of dask."""
    has_bands = variable.ndim == 3
    chunks = variable.chunks
    if chunks is not None:
        block = [max(sizes) for sizes in chunks]
    else:
        stored = variable.encoding.get("preferred_chunks") or {}
        block = [stored.get(dim, 1) for dim in variable.dims]
    block = block if has_bands else [1, *block]

    def part_of(place):
        return variable[place if has_bands else place[1:]]

    def fetch(places):
        for place in places:
            values = part_of(place).values
            yield values if has_bands else values[None], None

    def delay(place):
        # An array of dask itself has no `data`.
        values = getattr(part_of(place), "data", part_of(place))
        return values if has_bands else values[None]

    bands = _bands(variable, nodata, scales, offsets)
    reader = Reader(
        variable.shape[-2:], transform, crs, bands, fetch, block=[*map(int, reversed(block))], missing=missing
    )
    if chunks is not None:
        reader.delay = delay
    return reader

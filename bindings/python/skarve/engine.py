"""Thin local ctypes binding. The CDLL releases the GIL during native calls.

One active call per session, no hidden request queue or internal thread pool.
Use await call_async() in event-loop applications. Large arrays are loaded once;
JSON registration and serialization/copy costs remain explicit.
"""
from __future__ import annotations

import ctypes
import json
import os
import sys
import threading
import time

from skarve import projection


class EngineError(RuntimeError):
    pass


class RequestError(EngineError, ValueError):
    """The request itself cannot be fulfilled, whatever the values of the pixels are."""


RUNTIME_HELP = ("If it was built with GDAL, it also needs GDAL 3.8 or later at run time (libgdal on Linux, "
                "`brew install gdal` on macOS, or the DLLs of GDAL on PATH on Windows).")


def _native_library_name():
    if sys.platform == "win32":
        return "raster_engine.dll"
    if sys.platform == "darwin":
        return "libraster_engine.dylib"
    return "libraster_engine.so"


def _resolve_library_path(library=None):
    selected = library or os.environ.get("SKARVE_LIBRARY") or os.environ.get("RASTER_ENGINE_LIB")
    if selected:
        return os.fspath(selected)
    lib_name = _native_library_name()
    here = os.path.dirname(os.path.realpath(__file__))
    installed = os.path.join(here, "_native", lib_name)
    if os.path.isfile(installed):
        return installed
    checkout = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(here))), "target", "release", lib_name)
    if os.path.isfile(checkout):
        return checkout
    raise EngineError("Skarve native core was not found. Build or install the native package. " + RUNTIME_HELP)


def resolve_library(library=None):
    from pathlib import Path

    return Path(_resolve_library_path(library))


_LOADED_LIBS: dict[str, ctypes.CDLL] = {}
_LOADED_LIBS_LOCK = threading.Lock()

# Most bands of one raster.
MAX_BANDS = 65_535
SKARVE_MEMORY_MODE_COPY = 0
SKARVE_MEMORY_MODE_PINNED = 1
SKARVE_MEMORY_MODE_BORROWED = 2
_MAX_MEMORY_BYTES = 2 << 30
_READ_CRS_CACHE: dict[tuple[str, tuple[str, ...]], tuple[str, tuple[float, ...]]] = {}

_NUMPY_KIND_SIZE_TO_SCALAR = {
    ("u", 1): 0,  # Byte
    ("i", 1): 1,  # Int8
    ("u", 2): 2,  # UInt16
    ("i", 2): 3,  # Int16
    ("u", 4): 4,  # UInt32
    ("i", 4): 5,  # Int32
    ("f", 4): 6,  # Float32
    ("f", 8): 7,  # Float64
}


class _SkarveMemoryBandC(ctypes.Structure):
    _fields_ = [
        ("data", ctypes.c_void_p),
        ("data_len", ctypes.c_size_t),
        ("row_stride_bytes", ctypes.c_size_t),
        ("mask", ctypes.c_void_p),
        ("mask_len", ctypes.c_size_t),
        ("mask_row_stride_bytes", ctypes.c_size_t),
        ("scalar_type", ctypes.c_uint32),
        ("has_nodata", ctypes.c_uint32),
        ("nodata", ctypes.c_double),
        ("scale", ctypes.c_double),
        ("offset", ctypes.c_double),
        ("unit", ctypes.c_char_p),
        ("description", ctypes.c_char_p),
    ]


class _SkarveMemoryRasterC(ctypes.Structure):
    _fields_ = [
        ("width", ctypes.c_size_t),
        ("height", ctypes.c_size_t),
        ("transform", ctypes.c_double * 6),
        ("crs", ctypes.c_char_p),
        ("bands", ctypes.POINTER(_SkarveMemoryBandC)),
        ("band_count", ctypes.c_size_t),
        ("mode", ctypes.c_uint32),
        ("allow_rotated", ctypes.c_uint32),
    ]


_ARROW_RELEASE_CB = ctypes.CFUNCTYPE(None, ctypes.c_void_p)


class _ArrowSchema(ctypes.Structure):
    _fields_ = [
        ("format", ctypes.c_char_p),
        ("name", ctypes.c_char_p),
        ("metadata", ctypes.c_void_p),
        ("flags", ctypes.c_int64),
        ("n_children", ctypes.c_int64),
        ("children", ctypes.c_void_p),
        ("dictionary", ctypes.c_void_p),
        ("release", _ARROW_RELEASE_CB),
        ("private_data", ctypes.c_void_p),
    ]


class _ArrowArray(ctypes.Structure):
    _fields_ = [
        ("length", ctypes.c_int64),
        ("null_count", ctypes.c_int64),
        ("offset", ctypes.c_int64),
        ("n_buffers", ctypes.c_int64),
        ("n_children", ctypes.c_int64),
        ("buffers", ctypes.c_void_p),
        ("children", ctypes.c_void_p),
        ("dictionary", ctypes.c_void_p),
        ("release", _ARROW_RELEASE_CB),
        ("private_data", ctypes.c_void_p),
    ]


def _release_arrow_pair(array: _ArrowArray, schema: _ArrowSchema):
    if ctypes.cast(array.release, ctypes.c_void_p).value:
        array.release(ctypes.addressof(array))
    if ctypes.cast(schema.release, ctypes.c_void_p).value:
        schema.release(ctypes.addressof(schema))


class ArrowCResult:
    """Zero-dependency holder for an unconsumed Arrow C Data Interface RecordBatch."""
    def __init__(self, array: _ArrowArray, schema: _ArrowSchema, info: dict):
        self._array = array
        self._schema = schema
        self.info = info
        self.rows = int(array.length)

    @property
    def array_address(self) -> int:
        return ctypes.addressof(self._array)

    @property
    def schema_address(self) -> int:
        return ctypes.addressof(self._schema)

    def close(self):
        _release_arrow_pair(self._array, self._schema)

    def __del__(self):
        try:
            self.close()
        except Exception:
            pass


_DEFAULT_LIB: ctypes.CDLL | None = None


def load_library(library=None):
    global _DEFAULT_LIB
    is_default = (
        library is None
        and not os.environ.get("SKARVE_LIBRARY")
        and not os.environ.get("RASTER_ENGINE_LIB")
    )
    if is_default and _DEFAULT_LIB is not None:
        return _DEFAULT_LIB
    path = _resolve_library_path(library)
    key = os.path.realpath(path) if os.path.exists(path) else path
    cached = _LOADED_LIBS.get(key)
    if cached is not None:
        if is_default:
            _DEFAULT_LIB = cached
        return cached
    with _LOADED_LIBS_LOCK:
        cached = _LOADED_LIBS.get(key)
        if cached is not None:
            if is_default:
                _DEFAULT_LIB = cached
            return cached
        try:
            lib = ctypes.CDLL(path)
        except OSError as error:
            if sys.platform == "win32":
                # Python 3.8+ restricts default DLL search on Windows and excludes PATH;
                # retry with standard search so GDAL runtime DLLs on PATH are resolved.
                try:
                    lib = ctypes.CDLL(str(path), winmode=0)
                except OSError as win_error:
                    error = win_error
                    raise EngineError(f"Skarve could not load its native runtime ({error}). {RUNTIME_HELP}") from error
            else:
                raise EngineError(f"Skarve could not load its native runtime ({error}). {RUNTIME_HELP}") from error
        projection.help_engine(lib)
        _LOADED_LIBS[key] = lib
        if is_default:
            _DEFAULT_LIB = lib
        return lib


class Source:
    """An explicitly owned registered reader; the containing Engine must stay open."""
    def __init__(self, engine, source_id, metadata):
        self.engine, self.id, self.metadata = engine, source_id, metadata
        # Reads the raster, if that is Python.
        self.reader = None
        self.closed = False

    def _ensure_open(self):
        if self.closed:
            raise EngineError("This handle is closed; open a new handle before use.")

    def inspect(self):
        self._ensure_open()
        return self.engine.inspect_source(self.id)

    def measure(self, geometry, crs, **options):
        self._ensure_open()
        return self.engine.measure_source(geometry, crs, source=self.id, **options)

    def _window_request(self, window, bands, max_bytes, working_bytes):
        import sys
        self._ensure_open()
        if sys.byteorder != "little":
            raise EngineError("Typed window binding requires a little-endian host")
        raw = self.metadata.get("rawMetadata")
        if not raw:
            raise EngineError("Source has no typed metadata; reopen with a compatible runtime")
        if len(window) != 4 or any(type(n) is not int or n < 0 for n in window) or not window[2] or not window[3]:
            raise ValueError("Invalid window")
        if not bands or len(bands) > raw.get("maxWindowBands", raw["maxReadBands"]) or any(type(n) is not int or n < 0 or n >= len(raw["bands"]) for n in bands):
            raise ValueError("Invalid bands")
        if type(max_bytes) is not int or not 0 < max_bytes <= 64 << 20 or type(working_bytes) is not int or not 0 < working_bytes <= 128 << 20:
            raise ValueError("Window budget exceeds cap")
        widths = dict(byte=1, int8=1, uint16=2, int16=2, uint32=4, int32=4, float32=4, float64=8)
        cells, size = window[2] * window[3], 0
        for i in bands:
            size = (size + 7) // 8 * 8 + cells * (widths[raw["bands"][i]["scalarType"]] + 1)
        if size > max_bytes:
            raise ValueError("Window output budget exceeded")
        return dict(source=self.id, window=list(window), bands=list(bands), working_bytes=working_bytes), size

    def read_window(self, window, bands, *, max_bytes=64 << 20, working_bytes=128 << 20):
        """Original scalar memoryviews and independent mask bytes; no normalization."""
        request, size = self._window_request(window, bands, max_bytes, working_bytes)
        return self.engine.call(request, _binary=size)

    async def read_window_async(self, window, bands, *, max_bytes=64 << 20, working_bytes=128 << 20):
        request, size = self._window_request(window, bands, max_bytes, working_bytes)
        return await self.engine.call_async(request, _binary=size)

    def sum_selected(self, request, *, numerical_policy):
        """Sum explicit ordered source selections under the declared policy.

        Selection indexes/runs address this source's exposed grid. This expert
        interface does not infer geometry, overviews or population scaling.
        """
        self._ensure_open()
        return self.engine.sum_selected_source(request, source=self.id,
                                               numerical_policy=numerical_policy)

    async def sum_selected_async(self, request, *, numerical_policy):
        self._ensure_open()
        return await self.engine.call_async(dict(op="measure_ordered_source", source=self.id,
                                                 request=request, numerical_policy=numerical_policy))

    def carve(self, zone, *, bands=None, metrics=None, backend=None, crs=None, reproject=False, **options):
        """Query a zone on this source; defaults to source CRS with no implicit reprojection.

        Pass ``crs=...`` with ``reproject=True`` to explicitly reproject the
        input zone into the source's native CRS. Band indices address the
        registered source mapping. The native engine validates backend
        eligibility and returns the executed policy/provenance.
        """
        self._ensure_open()
        if not isinstance(reproject, bool):
            raise TypeError("reproject must be a bool")
        if reproject and crs is None:
            raise ValueError("reproject=True requires an explicit crs for the input zone")
        opts = _carve_options(bands, metrics, backend, options)
        if reproject:
            opts["reproject"] = True
        return self.measure(zone, self._carve_crs(crs), **opts)

    async def carve_async(self, zone, *, bands=None, metrics=None, backend=None, crs=None, reproject=False, **options):
        """Off-thread carve; cancellation drains native work before returning."""
        self._ensure_open()
        if not isinstance(reproject, bool):
            raise TypeError("reproject must be a bool")
        if reproject and crs is None:
            raise ValueError("reproject=True requires an explicit crs for the input zone")
        opts = _carve_options(bands, metrics, backend, options)
        if reproject:
            opts["reproject"] = True
        return await self.engine.call_async(dict(
            op="measure_source", source=self.id, geometry=_normalize_geometry(zone),
            crs=self._carve_crs(crs), **opts))

    def zonal_stats(self, zones, stats=("count", "min", "max", "mean"), **options):
        """Statistics of the pixels in every zone; see `skarve.zonal_stats`."""
        from skarve.zonal import zonal_stats
        return zonal_stats(zones, self, stats, **options)

    def _carve_crs(self, crs):
        if crs is not None:
            return crs
        return self.metadata["metadata"]["grid"]["crs"]

    def carve_partial(self, zone, *, bands=None, metrics=None, crs=None, reproject=False,
                      shard_window=None, dataset_id=None, **options):
        """Measure one part of a zone; `Skarve.merge_partials` combines the parts.

        Give every worker the same zone and options, and either its own `shard_window`
        (`x, y, width, height` in pixels) or its own file. Workers that read separate copies of
        one raster must also pass the same `dataset_id`, a name of your choice.
        """
        self._ensure_open()
        if not isinstance(reproject, bool):
            raise TypeError("reproject must be a bool")
        if reproject and crs is None:
            raise ValueError("reproject=True requires an explicit crs for the input zone")
        opts = _carve_options(bands, metrics, None, options)
        if reproject:
            opts["reproject"] = True
        if shard_window is not None:
            opts["shard_window"] = list(shard_window)
        if dataset_id is not None:
            opts["dataset_id"] = dataset_id
        return self.engine.call(dict(
            op="carve_partial",
            source=self.id,
            geometry=_normalize_geometry(zone),
            crs=self._carve_crs(crs),
            **opts,
        ))

    def prepare(self, index, **options):
        self._ensure_open()
        return self.engine.prepare_source(index, source=self.id, **options)

    def ward(self, index, **options):
        """Build optional source-bound preparation; ordinary queries need none."""
        return self.prepare(index, **options)

    def compile(self, output, **options):
        """Compile this TIFF/COG snapshot into experimental self-contained SKV.

        Conversion preserves the registered band mapping and rejects overwrites.
        It is explicit preparation; ordinary TIFF/COG querying remains available.
        """
        self._ensure_open()
        return self.engine.compile_source(output, source=self.id, **options)

    async def compile_async(self, output, **options):
        """Off-thread compilation; cancellation drains and cleans partial output."""
        self._ensure_open()
        return await self.engine.call_async(dict(
            op="compile_source", source=self.id, output=str(output), options=options))

    def export_header(self, path=None, *, max_bytes=None, include_directory=True):
        """Export a checksummed, credential-free SKHD v1 metadata header snapshot.

        When ``path`` is omitted, returns the serialized ``bytes`` (suitable for
        in-memory, Redis, or KV caches). When ``path`` is provided, writes the
        ``.skhd`` file atomically and returns its metadata dict.
        """
        self._ensure_open()
        return self.engine.export_header(
            source=self.id,
            path=path,
            max_bytes=max_bytes,
            include_directory=include_directory,
        )

    async def export_header_async(self, path=None, *, max_bytes=None, include_directory=True):
        """Off-thread SKHD v1 metadata header snapshot export."""
        self._ensure_open()
        return await self.engine.export_header_async(
            source=self.id,
            path=path,
            max_bytes=max_bytes,
            include_directory=include_directory,
        )

    def open_index(self, index, *, id="index", **options):
        self._ensure_open()
        return self.engine.open_index(index, source=self.id, id=id, **options)

    def close(self):
        if not self.closed:
            self.engine.close_source(self.id)
            self.closed = True

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()


class Index:
    """An explicitly retained validated index handle, bound to its source reader."""
    def __init__(self, engine, source_id, index_id, metadata):
        self.engine, self.source_id, self.id, self.metadata = engine, source_id, index_id, metadata
        self.closed = False

    def _ensure_open(self):
        if self.closed:
            raise EngineError("This handle is closed; open a new handle before use.")

    def inspect(self):
        self._ensure_open()
        return self.engine.index_info(self.id)

    def measure(self, geometry, crs, **options):
        self._ensure_open()
        return self.engine.measure_source(geometry, crs, source=self.source_id, index_handle=self.id, **options)

    def close(self):
        if not self.closed:
            self.engine.close_index(self.id)
            self.closed = True

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()


class Engine:
    def __init__(self, library=None):
        self._lib = load_library(library)
        self._lib.re_new.restype = ctypes.c_void_p
        self._lib.re_call.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
        self._lib.re_call.restype = ctypes.c_void_p
        self._lib.re_cancel.argtypes = [ctypes.c_void_p]
        self._lib.re_free_string.argtypes = [ctypes.c_void_p]
        self._lib.re_drop.argtypes = [ctypes.c_void_p]
        self._handle = self._lib.re_new()
        self._guard = threading.Lock()
        self._state = threading.Lock()
        self._active_async_request = None
        self.last_call_profile = None
        self._source_sequence = 0
        self._ask_cache = {}
        self._reg_mem_fn = None
        # Arrays that native sources read in place, by source ID. The native engine keeps plain
        # pointers to them, so they stay here until it has closed the source or itself.
        self._pinned_arrays = {}
        if not self._handle:
            raise EngineError("native allocation failed")

    def call(self, request, *, _abort=None, _native_started=None, _binary=None):
        if not self._guard.acquire(blocking=False):
            raise EngineError("session busy; use separate bounded sessions")
        try:
            with self._state:
                if not self._handle:
                    raise EngineError("engine is closed")
                handle = self._handle
            if _abort is not None and _abort.is_set():
                raise EngineError("Request cancelled before native admission")
            call_start = time.perf_counter()
            encoded = json.dumps(request, separators=(",", ":"), allow_nan=False).encode()
            if len(encoded) > 64 * 1024 * 1024:
                raise EngineError("request exceeds 64 MiB")
            encode_end = time.perf_counter()
            if _abort is not None and _abort.is_set():
                raise EngineError("Request cancelled before native admission")
            if _native_started is not None:
                with self._state:
                    self._active_async_request = _native_started
                    _native_started.set()
            binary = None
            if _binary is not None:
                if type(_binary) is not int or not 0 < _binary <= 64 << 20:
                    raise EngineError("Window output capacity exceeds cap")
                binary = bytearray(_binary)
                function = self._lib.re_read_window
                function.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_void_p, ctypes.c_uint64]
                function.restype = ctypes.c_void_p
                storage = (ctypes.c_ubyte * len(binary)).from_buffer(binary)
                pointer = function(handle, encoded, storage, len(binary))
            else:
                pointer = self._lib.re_call(handle, encoded)
            native_end = time.perf_counter()
            if not pointer:
                raise EngineError("native returned null")
            try:
                raw = ctypes.string_at(pointer)
                transfer_end = time.perf_counter()
                response = json.loads(raw)
                parse_end = time.perf_counter()
            finally:
                self._lib.re_free_string(pointer)
            self.last_call_profile = dict(op=request.get("op"), request_encode_ms=(encode_end-call_start)*1000,
                native_call_ms=(native_end-encode_end)*1000, ffi_copy_ms=(transfer_end-native_end)*1000,
                binding_parse_ms=(parse_end-transfer_end)*1000, free_ms=(time.perf_counter()-parse_end)*1000,
                response_bytes=len(raw), native=response.get("native_timing"), native_request_ms=response.get("request_ms"))
            if not response["ok"]:
                raise EngineError(response["error"])
            if request.get("op") == "close_source":
                self._pinned_arrays.pop(request.get("source"), None)
            if binary is not None:
                formats = dict(byte="B", int8="b", uint16="H", int16="h", uint32="I", int32="i", float32="f", float64="d")
                for band in response["result"]["bands"]:
                    offset, size = band["byteOffset"], band["byteLength"]
                    band["values"] = memoryview(binary)[offset:offset+size].cast(formats[band["scalarType"]])
                    offset, size = band["maskOffset"], band["maskLength"]
                    band["mask"] = memoryview(binary)[offset:offset+size]
            return response["result"]
        finally:
            with self._state:
                self._active_async_request = None
            self._guard.release()

    def _ask(self, function, request, *pointers):
        """What a function answers that takes a request as JSON, and addresses of Arrow structures."""
        key = (function, len(pointers))
        cached = self._ask_cache.get(key)
        if cached is None:
            cached = getattr(self._lib, function)
            cached.argtypes = [ctypes.c_void_p, ctypes.c_char_p, *[ctypes.c_void_p] * len(pointers)]
            cached.restype = ctypes.c_void_p
            self._ask_cache[key] = cached
        encoded = json.dumps(request, separators=(",", ":")).encode()
        if not self._guard.acquire(blocking=False):
            raise EngineError("session busy; use separate bounded sessions")
        try:
            with self._state:
                if not self._handle:
                    raise EngineError("engine is closed")
                handle = self._handle
            pointer = cached(handle, encoded, *pointers)
            if not pointer:
                raise EngineError("native returned null")
            try:
                response = json.loads(ctypes.string_at(pointer))
            finally:
                self._lib.re_free_string(pointer)
        finally:
            self._guard.release()
        if not response["ok"]:
            error = (RequestError if response["refused"] else EngineError)(response["error"])
            # Whether other programs may be able to read a file that the engine cannot.
            error.is_unsupported = response["unsupported"]
            raise error
        return response["result"]

    async def call_async(self, request, *, _binary=None):
        # Loading it takes longer than all of Skarve, and most programs don't need it.
        import asyncio

        # Shield preserves the worker task so native work finishes before callers
        # can safely destroy its handle after a cancellation.
        abort, native_started = threading.Event(), threading.Event()
        pending = asyncio.create_task(asyncio.to_thread(
            self.call, request, _abort=abort, _native_started=native_started, _binary=_binary))
        try:
            return await asyncio.shield(pending)
        except asyncio.CancelledError:
            abort.set()
            # Drain even after repeated task cancellation. A queued or rejected
            # busy request must not cancel some other request using the session.
            while not pending.done():
                if native_started.is_set():
                    with self._state:
                        if self._active_async_request is native_started and self._handle:
                            self._lib.re_cancel(self._handle)
                try:
                    await asyncio.wait_for(asyncio.shield(pending), timeout=0.01)
                except (asyncio.TimeoutError, asyncio.CancelledError):
                    continue
                except Exception:
                    break
            if pending.done() and not pending.cancelled():
                pending.exception()
            raise

    def bulk_reduce(self, windows, *, policy="strict_selected_v1", reducers=("sum",),
                    max_payload_bytes=128*1024*1024, max_contributions=268435456):
        """Reduce typed selected windows with owned bounded NumPy snapshots."""
        from skarve.bulk import reduce
        return reduce(self, windows, policy=policy, reducers=reducers,
                      max_payload_bytes=max_payload_bytes, max_contributions=max_contributions)

    async def bulk_reduce_async(self, windows, **options):
        """Off-thread binary reduction; cancellation waits for native cleanup."""
        from skarve.bulk import reduce_async
        return await reduce_async(self, windows, **options)

    def cancel(self):
        with self._state:
            if self._handle:
                self._lib.re_cancel(self._handle)

    def close(self):
        if not self._guard.acquire(blocking=False):
            raise EngineError("cannot close while call is active; cancel and await it")
        try:
            with self._state:
                if self._handle:
                    self._lib.re_drop(self._handle)
                    self._handle = None
                self._pinned_arrays.clear()
        finally:
            self._guard.release()

    def open_raster(self, source, *, id="r"):
        return self.call({"op": "open", "id": id, **({"raster": source} if isinstance(source, dict) else {"path": str(source)})})

    def compile_polygon(self, geometry, crs, *, source="r", id="p", **options):
        return self.call(dict(op="compile", source=source, id=id, geometry=_normalize_geometry(geometry), crs=crs, **options))

    def measure(self, geometry=None, *, source="r", crs=None, plan=None, **options):
        selection = {"plan": plan} if plan is not None else {"geometry": _normalize_geometry(geometry), "crs": crs}
        return self.call(dict(op="measure", source=source, **selection, **options))

    def prepare(self, source="r", **options):
        return self.call(dict(op="prepare", source=source, **options))

    def prepare_file(self, path, index, **options):
        return self.call(dict(op="prepare_file", path=str(path), index=str(index), **options))

    def register_source(self, spec, *, id="source"):
        return self.call(dict(op="register_source", id=id, spec=_normalize_source_spec(spec)))

    def open_source(self, spec, *, id="source"):
        """Register a file/HTTPS/scientific source and return an owned reader handle."""
        if isinstance(spec, (str, os.PathLike)):
            spec = {"location": str(spec)}
        return Source(self, id, self.register_source(spec, id=id))

    def infuse(self, source, *, id=None):
        """Open a source with session ownership; an omitted ID is generated."""
        if id is None:
            self._source_sequence += 1
            id = f"__skarve_source_{self._source_sequence}"
        return self.open_source(source, id=id)

    def infuse_array(
        self,
        array,
        transform,
        crs,
        *,
        id=None,
        mask=None,
        nodata=None,
        scale=1.0,
        offset=0.0,
        unit=None,
        description="",
        allow_rotated=False,
        copy=False,
    ):
        """Register a 2D (H, W) or 3D (B, H, W) NumPy array directly as a native WindowSource.

        When ``copy=False`` (default), row-contiguous little-endian arrays are
        read in place with a BLAKE3 immutability guard. The engine keeps them
        alive until the source or the engine is closed, even if the returned
        ``Source`` handle is dropped. Accepts 6-tuple GDAL geotransforms
        ``(x0, dx, rx, y0, ry, dy)`` or ``rasterio.Affine`` objects.
        """
        import numpy as np

        if id is None:
            self._source_sequence += 1
            id = f"__skarve_mem_{self._source_sequence}"
        if hasattr(transform, "to_gdal"):
            transform = transform.to_gdal()
        transform_vals = [float(v) for v in transform]
        if len(transform_vals) != 6:
            raise ValueError("transform must be a 6-element GDAL geotransform or rasterio.Affine")
        if not isinstance(crs, str) or not crs.strip():
            raise ValueError("crs must be a non-empty string")
        if not isinstance(allow_rotated, bool) or not isinstance(copy, bool):
            raise TypeError("allow_rotated and copy must be booleans")

        arr = np.asarray(array)
        if arr.ndim == 2:
            band_arrays = [arr]
        elif arr.ndim == 3:
            band_arrays = [arr[b] for b in range(arr.shape[0])]
        else:
            raise ValueError("infuse_array requires a 2D (H, W) or 3D (B, H, W) array")
        if not (1 <= len(band_arrays) <= MAX_BANDS):
            raise ValueError(f"infuse_array supports 1..={MAX_BANDS} bands")
        height, width = int(band_arrays[0].shape[0]), int(band_arrays[0].shape[1])
        if height <= 0 or width <= 0:
            raise ValueError("array height and width must be positive")

        scalar_code = _NUMPY_KIND_SIZE_TO_SCALAR.get((arr.dtype.kind, arr.dtype.itemsize))
        if scalar_code is None:
            raise TypeError(f"Unsupported NumPy dtype {arr.dtype}; supported: uint8, int8, uint16, int16, uint32, int32, float32, float64")

        mask_bands = None
        if mask is not None:
            m_arr = np.asarray(mask, dtype=np.uint8)
            if m_arr.ndim == 2:
                if m_arr.shape != (height, width):
                    raise ValueError(f"2D mask shape {m_arr.shape} must match ({height}, {width})")
                mask_bands = [m_arr] * len(band_arrays)
            elif m_arr.ndim == 3:
                if m_arr.shape != (len(band_arrays), height, width):
                    raise ValueError(f"3D mask shape {m_arr.shape} must match ({len(band_arrays)}, {height}, {width})")
                mask_bands = [m_arr[b] for b in range(len(band_arrays))]
            else:
                raise ValueError("mask must be 2D (H, W) or 3D (B, H, W)")

        def _per_band(val, count, default):
            if val is None:
                return [default] * count
            if isinstance(val, (list, tuple)) and not isinstance(val, (str, bytes)):
                if len(val) != count:
                    raise ValueError(f"per-band sequence length {len(val)} does not match band count {count}")
                return list(val)
            return [val] * count

        nodata_list = _per_band(nodata, len(band_arrays), None)
        scale_list = [float(x) for x in _per_band(scale, len(band_arrays), 1.0)]
        offset_list = [float(x) for x in _per_band(offset, len(band_arrays), 0.0)]
        unit_list = _per_band(unit, len(band_arrays), None)
        desc_list = _per_band(description, len(band_arrays), "")

        pinned_refs = []
        c_bands = (_SkarveMemoryBandC * len(band_arrays))()
        for idx, b_arr in enumerate(band_arrays):
            itemsize = int(b_arr.dtype.itemsize)
            is_native_le = b_arr.dtype.byteorder in ("<", "|") or (
                b_arr.dtype.byteorder == "=" and sys.byteorder == "little"
            )
            if (
                not is_native_le
                or b_arr.strides[1] != itemsize
                or b_arr.strides[0] < width * itemsize
            ):
                b_arr = np.ascontiguousarray(b_arr, dtype=b_arr.dtype.newbyteorder("<"))
            pinned_refs.append(b_arr)
            row_stride = int(b_arr.strides[0])
            accessible_bytes = (height - 1) * row_stride + width * itemsize

            m_ptr = None
            m_len = 0
            m_stride = 0
            if mask_bands is not None:
                mb = mask_bands[idx]
                if mb.strides[1] != 1 or mb.strides[0] < width:
                    mb = np.ascontiguousarray(mb, dtype=np.uint8)
                pinned_refs.append(mb)
                m_ptr = int(mb.ctypes.data)
                m_stride = int(mb.strides[0])
                m_len = (height - 1) * m_stride + width

            unit_bytes = None if unit_list[idx] is None else str(unit_list[idx]).encode("utf-8")
            desc_bytes = str(desc_list[idx] or "").encode("utf-8")
            if unit_bytes is not None:
                pinned_refs.append(unit_bytes)
            pinned_refs.append(desc_bytes)

            nd = nodata_list[idx]
            c_bands[idx] = _SkarveMemoryBandC(
                data=int(b_arr.ctypes.data),
                data_len=accessible_bytes,
                row_stride_bytes=row_stride,
                mask=m_ptr,
                mask_len=m_len,
                mask_row_stride_bytes=m_stride,
                scalar_type=scalar_code,
                has_nodata=0 if nd is None else 1,
                nodata=0.0 if nd is None else float(nd),
                scale=scale_list[idx],
                offset=offset_list[idx],
                unit=unit_bytes,
                description=desc_bytes,
            )

        crs_bytes = crs.encode("utf-8")
        id_bytes = id.encode("utf-8")
        c_transform = (ctypes.c_double * 6)(*transform_vals)
        c_raster = _SkarveMemoryRasterC(
            width=width,
            height=height,
            transform=c_transform,
            crs=crs_bytes,
            bands=c_bands,
            band_count=len(band_arrays),
            mode=SKARVE_MEMORY_MODE_COPY if copy else SKARVE_MEMORY_MODE_PINNED,
            allow_rotated=1 if allow_rotated else 0,
        )

        if not self._guard.acquire(blocking=False):
            raise EngineError("session busy; use separate bounded sessions")
        try:
            with self._state:
                if not self._handle:
                    raise EngineError("engine is closed")
                handle = self._handle
            fn = self._reg_mem_fn
            if fn is None:
                fn = self._lib.re_register_memory_source
                fn.argtypes = [
                    ctypes.c_void_p,
                    ctypes.c_char_p,
                    ctypes.POINTER(_SkarveMemoryRasterC),
                ]
                fn.restype = ctypes.c_void_p
                self._reg_mem_fn = fn
            # Pin first: an interrupt can be raised as soon as the native call returns.
            pins = self._pinned_arrays.setdefault(id, [])
            if not copy:
                pins.append(pinned_refs)
            pointer = fn(handle, id_bytes, ctypes.byref(c_raster))
            if not pointer:
                raise EngineError("native returned null")
            try:
                response = json.loads(ctypes.string_at(pointer))
            finally:
                self._lib.re_free_string(pointer)
            if not response["ok"]:
                if not copy:
                    pins.pop()  # Another source may still use this ID and its own arrays.
                raise EngineError(response["error"])
            return Source(self, id, response["result"])
        finally:
            self._guard.release()

    def _register_borrowed_array(
        self,
        arr,
        transform,
        crs,
        *,
        nodata=None,
        scale=1.0,
        offset=0.0,
        allow_rotated=True,
    ):
        """Zero-copy single-call registration for synchronous `zonal_stats` / `prepare_zones`.

        Returns `None` when `arr` needs a Python fallback reader (e.g. MaskedArray, unsupported
        dtype, big-endian, column-strided/negative-strided layout, or >2 GiB span).
        """
        import numpy as np

        if not isinstance(arr, np.ndarray) or isinstance(arr, np.ma.MaskedArray):
            return None
        if not isinstance(crs, str) or not crs:
            return None
        if arr.ndim not in (2, 3) or arr.size == 0:
            return None
        scalar_code = _NUMPY_KIND_SIZE_TO_SCALAR.get((arr.dtype.kind, arr.dtype.itemsize))
        if scalar_code is None:
            return None
        byteorder = arr.dtype.byteorder
        if byteorder not in ("<", "|") and not (byteorder == "=" and sys.byteorder == "little"):
            return None

        itemsize = int(arr.dtype.itemsize)
        if arr.ndim == 2:
            height, width = int(arr.shape[0]), int(arr.shape[1])
            band_arrays = [arr]
        else:
            band_count, height, width = int(arr.shape[0]), int(arr.shape[1]), int(arr.shape[2])
            if not (1 <= band_count <= MAX_BANDS):
                return None
            band_arrays = [arr[b] for b in range(band_count)]
        if height <= 0 or width <= 0:
            return None

        band_count = len(band_arrays)
        row_bytes = width * itemsize
        total_bytes = 0
        for b_arr in band_arrays:
            if b_arr.strides[1] != itemsize or b_arr.strides[0] < row_bytes:
                return None
            total_bytes += (height - 1) * int(b_arr.strides[0]) + row_bytes
            if total_bytes > _MAX_MEMORY_BYTES:
                return None

        def _per_band(val, default):
            if val is None:
                return [default] * band_count
            if isinstance(val, (list, tuple)) and not isinstance(val, (str, bytes)):
                return list(val)
            return [val] * band_count

        nodata_list = _per_band(nodata, None)
        scale_list = [float(x) for x in _per_band(scale, 1.0)]
        offset_list = [float(x) for x in _per_band(offset, 0.0)]
        if len(nodata_list) != band_count or len(scale_list) != band_count or len(offset_list) != band_count:
            return None

        c_bands = (_SkarveMemoryBandC * band_count)()
        for idx, b_arr in enumerate(band_arrays):
            row_stride = int(b_arr.strides[0])
            accessible_bytes = (height - 1) * row_stride + row_bytes
            nd = nodata_list[idx]
            has_nd = 0
            nd_val = 0.0
            if nd is not None:
                nd_f = float(nd)
                # Non-finite values are always treated as missing in zonal_stats (matching reader.py).
                if nd_f - nd_f == 0.0:
                    has_nd = 1
                    nd_val = nd_f
            c_bands[idx] = _SkarveMemoryBandC(
                data=int(b_arr.ctypes.data),
                data_len=accessible_bytes,
                row_stride_bytes=row_stride,
                mask=None,
                mask_len=0,
                mask_row_stride_bytes=0,
                scalar_type=scalar_code,
                has_nodata=has_nd,
                nodata=nd_val,
                scale=scale_list[idx],
                offset=offset_list[idx],
                unit=None,
                description=None,
            )

        self._source_sequence += 1
        id = f"__skarve_mem_{self._source_sequence}"
        crs_bytes = crs.encode("utf-8")
        id_bytes = id.encode("utf-8")
        c_transform = (ctypes.c_double * 6)(*transform)
        c_raster = _SkarveMemoryRasterC(
            width=width,
            height=height,
            transform=c_transform,
            crs=crs_bytes,
            bands=c_bands,
            band_count=band_count,
            mode=SKARVE_MEMORY_MODE_BORROWED,
            allow_rotated=1 if allow_rotated else 0,
        )

        if not self._guard.acquire(blocking=False):
            raise EngineError("session busy; use separate bounded sessions")
        try:
            with self._state:
                if not self._handle:
                    raise EngineError("engine is closed")
                handle = self._handle
            fn = self._reg_mem_fn
            if fn is None:
                fn = self._lib.re_register_memory_source
                fn.argtypes = [
                    ctypes.c_void_p,
                    ctypes.c_char_p,
                    ctypes.POINTER(_SkarveMemoryRasterC),
                ]
                fn.restype = ctypes.c_void_p
                self._reg_mem_fn = fn
            pins = self._pinned_arrays.setdefault(id, [])
            pins.append((arr, band_arrays))
            pointer = fn(handle, id_bytes, ctypes.byref(c_raster))
            if not pointer:
                raise EngineError("native returned null")
            try:
                response = json.loads(ctypes.string_at(pointer))
            finally:
                self._lib.re_free_string(pointer)
            if not response["ok"]:
                pins.pop()
                raise EngineError(response["error"])
            return Source(self, id, response["result"])
        finally:
            self._guard.release()

    def infuse_xarray(self, data_array, *, id=None, allow_rotated=False, copy=False):
        """Register an ``xarray.DataArray`` directly in memory.

        It has rows and columns, and can have one more dimension for bands, in any order. The CRS is
        that of rioxarray, or what the attributes say in one of the usual ways.
        """
        from skarve import data_arrays

        raster = data_arrays.in_memory(data_array, self._read_crs)
        return self.infuse_array(**raster, id=id, allow_rotated=allow_rotated, copy=copy)

    def _read_crs(self, crs, units=()):
        """A CRS as the engine writes it, and by what coordinates in some units are to be multiplied.

        `crs` is a name, a definition, or a dictionary with the attributes of a CF grid mapping.
        """
        units_tuple = tuple(unit if isinstance(unit, str) else "" for unit in units)
        if isinstance(crs, str):
            cache_key = (crs, units_tuple)
            cached = _READ_CRS_CACHE.get(cache_key)
            if cached is not None:
                return cached[0], list(cached[1])
            found = self.call(dict(op="read_crs", crs=crs, units=list(units_tuple)))
            if len(_READ_CRS_CACHE) >= 64:
                _READ_CRS_CACHE.clear()
            _READ_CRS_CACHE[cache_key] = (found["crs"], tuple(found["factors"]))
            return found["crs"], found["factors"]
        found = self.call(dict(op="read_crs", crs=crs, units=list(units_tuple)))
        return found["crs"], found["factors"]

    def carve_partial(self, zone, *, source=None, spec=None, bands=None, metrics=None,
                      crs=None, reproject=False, shard_window=None, dataset_id=None, **options):
        """Measure one part of a zone on a registered `source` or a source `spec`.

        See `Source.carve_partial` for the arguments and `merge_partials` for the next step.
        """
        if (source is None) == (spec is None):
            raise ValueError("Provide exactly one of source or spec")
        if not isinstance(reproject, bool):
            raise TypeError("reproject must be a bool")
        opts = _carve_options(bands, metrics, None, options)
        if reproject:
            if crs is None:
                raise ValueError("reproject=True requires an explicit crs")
            opts["reproject"] = True
        if crs is not None:
            opts["crs"] = crs
        if shard_window is not None:
            opts["shard_window"] = list(shard_window)
        if dataset_id is not None:
            opts["dataset_id"] = dataset_id
        req = dict(op="carve_partial", geometry=_normalize_geometry(zone), **opts)
        if source is not None:
            req["source"] = source
        else:
            req["spec"] = {"location": str(spec)} if isinstance(spec, (str, os.PathLike)) else _normalize_source_spec(spec)
        return self.call(req)

    def merge_partials(self, partials):
        """Merge the `carve_partial` results of one zone into its measurement.

        The order of the partials does not matter. Partials of another zone, dataset or pixel
        grid are refused, and so are overlapping windows. `result["complete"]` is `False` if part
        of the zone was not measured, and `None` if part of it lies outside all of the rasters:
        that is either the edge of the dataset or a missing file.
        """
        return self.call(dict(op="merge_partials", partials=list(partials)))

    def cleave_columns(self, job):
        """Execute a shared-scan batch job and return compact columnar arrays."""
        return self.call(dict(op="cleave_columns", job=_normalize_job(_cleave_job(job))))

    def cleave_arrow(self, job, *, as_capsule=False):
        """Execute a shared-scan batch job directly into an Apache Arrow RecordBatch via C Data Interface.

        Returns a ``pyarrow.RecordBatch`` when ``pyarrow`` is installed and
        ``as_capsule=False``, or an ``ArrowCResult`` holder otherwise.
        With ``pyarrow``, ``job['zones']`` may also be a ``geopandas.GeoDataFrame``,
        whose CRS must be the job's ``crs``, or a ``pyarrow.Array`` of WKB binary
        geometries.

        The columns of sum, support, mean, min, max and count are always filled.
        Those of variance, stddev and median are null unless requested. Other
        statistics have no column and are refused: use ``cleave`` for them.
        """
        job_dict = dict(_cleave_job(job))
        zones = job_dict.get("zones")
        wkb_pa_array = None
        custom_zone_ids = None

        # Detect GeoDataFrame / GeoSeries / Arrow / GeoArrow / DuckDB relation for zero-JSON WKB import!
        if zones is not None and not isinstance(zones, list):
            try:
                import pyarrow as pa
            except ImportError:
                pa = None
            geom_series = getattr(zones, "geometry", None)
            zones_crs = getattr(geom_series, "crs", None)
            # GeoPandas always keeps x before y, so the axis order of a CRS is no difference.
            if zones_crs is not None and not zones_crs.equals(job_dict.get("crs"), ignore_axis_order=True):
                raise ValueError(
                    f"the zones use {zones_crs.to_string()}, but the job's crs is {job_dict.get('crs')!r}: "
                    "convert the zones with to_crs(), or set the job's crs to theirs"
                )
            if geom_series is not None and hasattr(geom_series, "to_wkb") and pa is not None:
                wkb_values = geom_series.to_wkb()
                wkb_pa_array = pa.array(wkb_values, type=pa.binary())
                if hasattr(zones, "columns") and "id" in zones.columns:
                    custom_zone_ids = [str(v) for v in zones["id"].tolist()]
                elif hasattr(zones, "index"):
                    custom_zone_ids = [str(v) for v in zones.index.tolist()]
                job_dict["zones"] = []
            elif pa is not None and (
                isinstance(zones, (pa.Array, pa.ChunkedArray, pa.RecordBatch, pa.Table, pa.RecordBatchReader))
                or hasattr(zones, "__arrow_c_stream__")
                or hasattr(zones, "__arrow_c_array__")
            ):
                from skarve.zones import _from_arrow, _is_same

                parsed = _from_arrow(zones, include=True if not isinstance(zones, (pa.Array, pa.ChunkedArray)) else [])
                job_crs = job_dict.get("crs")
                if parsed.crs is not None:
                    if job_crs is None:
                        job_dict["crs"] = parsed.crs
                    elif not _is_same(parsed.crs, job_crs):
                        raise ValueError(
                            f"the zones use {parsed.crs}, but the job's crs is {job_crs!r}: "
                            "set job['crs'] to match the zones (and pass reproject=True if reprojection is intended)"
                        )
                wkb_pa_array = parsed.wkb
                if "id" in parsed.columns:
                    custom_zone_ids = [str(v) for v in parsed.columns["id"].to_pylist()]
                job_dict["zones"] = []

        if wkb_pa_array is None:
            job_dict = _normalize_job(job_dict)

        encoded = json.dumps(job_dict, separators=(",", ":"), allow_nan=False).encode("utf-8")
        if len(encoded) > 64 * 1024 * 1024:
            raise EngineError("job exceeds 64 MiB")

        out_array = _ArrowArray()
        out_schema = _ArrowSchema()

        if not self._guard.acquire(blocking=False):
            raise EngineError("session busy; use separate bounded sessions")
        try:
            with self._state:
                if not self._handle:
                    raise EngineError("engine is closed")
                handle = self._handle
            if wkb_pa_array is not None:
                in_array = _ArrowArray()
                in_schema = _ArrowSchema()
                wkb_pa_array._export_to_c(ctypes.addressof(in_array), ctypes.addressof(in_schema))
                try:
                    fn = self._lib.re_cleave_arrow_wkb
                    fn.argtypes = [
                        ctypes.c_void_p,
                        ctypes.c_char_p,
                        ctypes.POINTER(_ArrowArray),
                        ctypes.POINTER(_ArrowSchema),
                        ctypes.c_char_p,
                        ctypes.POINTER(_ArrowArray),
                        ctypes.POINTER(_ArrowSchema),
                    ]
                    fn.restype = ctypes.c_void_p
                    pointer = fn(
                        handle,
                        encoded,
                        ctypes.byref(in_array),
                        ctypes.byref(in_schema),
                        b"z",
                        ctypes.byref(out_array),
                        ctypes.byref(out_schema),
                    )
                finally:
                    _release_arrow_pair(in_array, in_schema)
            else:
                fn = self._lib.re_cleave_arrow
                fn.argtypes = [
                    ctypes.c_void_p,
                    ctypes.c_char_p,
                    ctypes.POINTER(_ArrowArray),
                    ctypes.POINTER(_ArrowSchema),
                ]
                fn.restype = ctypes.c_void_p
                pointer = fn(handle, encoded, ctypes.byref(out_array), ctypes.byref(out_schema))

            if not pointer:
                _release_arrow_pair(out_array, out_schema)
                raise EngineError("native returned null")
            try:
                response = json.loads(ctypes.string_at(pointer))
            finally:
                self._lib.re_free_string(pointer)
            if not response["ok"]:
                _release_arrow_pair(out_array, out_schema)
                raise EngineError(response["error"])
        finally:
            self._guard.release()

        if as_capsule:
            return ArrowCResult(out_array, out_schema, response["result"])
        try:
            import pyarrow as pa
        except ImportError:
            return ArrowCResult(out_array, out_schema, response["result"])

        try:
            batch = pa.RecordBatch._import_from_c(
                ctypes.addressof(out_array), ctypes.addressof(out_schema)
            )
        except Exception:
            _release_arrow_pair(out_array, out_schema)
            raise

        if custom_zone_ids is not None and batch.num_rows > 0:
            # Map generated "z0".."z{k-1}" back to caller's GeoDataFrame IDs
            raw_ids = batch.column("zone_id").to_pylist()
            mapped = pa.array([custom_zone_ids[int(s[1:])] for s in raw_ids], type=pa.string())
            col_idx = batch.schema.get_field_index("zone_id")
            cols = [mapped if i == col_idx else batch.column(i) for i in range(batch.num_columns)]
            batch = pa.RecordBatch.from_arrays(cols, schema=batch.schema)
        return batch

    def cleave_dataframe(self, job, *, backend="auto"):
        """Execute a shared-scan batch job and return a ``pandas.DataFrame`` or ``polars.DataFrame``."""
        if backend not in ("auto", "pandas", "polars"):
            raise ValueError("backend must be 'auto', 'pandas', or 'polars'")
        try:
            import pyarrow  # noqa: F401
        except ImportError:
            pyarrow = None
        if pyarrow is not None:
            batch = self.cleave_arrow(job)
            if not isinstance(batch, ArrowCResult):
                if backend == "polars":
                    import polars as pl
                    return pl.from_arrow(batch)
                if backend == "pandas":
                    return batch.to_pandas()
                try:
                    return batch.to_pandas()
                except ImportError:
                    import polars as pl
                    return pl.from_arrow(batch)
            batch.close()
        # Fallback when pyarrow is not installed: construct DataFrame from cleave_columns
        cols = self.cleave_columns(job)["columns"]
        if backend == "polars":
            import polars as pl
            return pl.DataFrame(cols)
        if backend == "pandas":
            import pandas as pd
            return pd.DataFrame(cols)
        try:
            import pandas as pd
            return pd.DataFrame(cols)
        except ImportError:
            import polars as pl
            return pl.DataFrame(cols)

    def inspect_geoparquet(self, location):
        """Inspect a local or remote GeoParquet 2.0 / 1.x file without decoding data pages."""
        fn = self._lib.re_inspect_geoparquet
        fn.argtypes = [ctypes.c_char_p]
        fn.restype = ctypes.c_void_p
        pointer = fn(str(location).encode("utf-8"))
        if not pointer:
            raise EngineError("native returned null")
        try:
            response = json.loads(ctypes.string_at(pointer))
        finally:
            self._lib.re_free_string(pointer)
        if not response["ok"]:
            raise EngineError(response["error"])
        return response["result"]

    def cleave_geoparquet(
        self,
        raster,
        zones,
        *,
        id_column=None,
        geometry_column=None,
        passthrough=None,
        stats=None,
        metrics=None,
        bands=None,
        crs=None,
        reproject=False,
        allow_rotated=False,
        output=None,
        include_geometry=False,
        strategy="auto",
        batch_size=16384,
        prune_row_groups=True,
        prune_pages=True,
        coalesce_gap_bytes=None,
        zstd_level=3,
        output_row_group_size=65536,
        tile_cache_bytes=64 << 20,
        budget=None,
        return_type="arrow",
        return_metrics=False,
    ):
        """Compute zonal statistics directly from a GeoParquet 2.0 / 1.x file.

        When ``output`` is provided, streams results directly to Parquet/GeoParquet 2.0
        and returns execution metrics. Otherwise exports directly through the Apache
        Arrow C Data Interface (including passthrough attributes and ``geoarrow.wkb``
        geometry columns when requested) and returns a ``pyarrow.RecordBatch`` (or
        ``polars.DataFrame``, ``pandas.DataFrame``, or ``geopandas.GeoDataFrame``
        via ``return_type``).

        Note: ``strategy="hybrid_spatial"`` is experimental and never auto-selected
        by ``strategy="auto"``.
        """
        if stats is not None and metrics is not None:
            raise TypeError("Use stats or metrics, not both")
        selected_stats = list(stats if stats is not None else (metrics if metrics is not None else []))
        passthrough_cols = list(passthrough) if passthrough else []
        job = {
            "raster": str(raster),
            "zones": str(zones),
            "geometry_column": geometry_column,
            "id_column": id_column,
            "passthrough_columns": passthrough_cols,
            "statistics": selected_stats,
            "bands": list(bands) if bands is not None else [],
            "crs": crs,
            "reproject": bool(reproject),
            "allow_rotated": bool(allow_rotated),
            "output": str(output) if output is not None else None,
            "include_geometry": bool(include_geometry),
            "strategy": strategy,
            "batch_size": int(batch_size),
            "prune_row_groups": bool(prune_row_groups),
            "prune_pages": bool(prune_pages),
            "zstd_level": int(zstd_level),
            "output_row_group_size": int(output_row_group_size),
            "tile_cache_bytes": int(tile_cache_bytes),
        }
        if coalesce_gap_bytes is not None:
            job["coalesce_gap_bytes"] = int(coalesce_gap_bytes)
        if budget is not None:
            job["budget"] = dict(budget)

        encoded = json.dumps(job, separators=(",", ":"), allow_nan=False).encode("utf-8")
        want_arrow = job["output"] is None
        out_array = _ArrowArray() if want_arrow else None
        out_schema = _ArrowSchema() if want_arrow else None

        if not self._guard.acquire(blocking=False):
            raise EngineError("session busy; use separate bounded sessions")
        try:
            with self._state:
                if not self._handle:
                    raise EngineError("engine is closed")
                handle = self._handle
            fn = self._lib.re_cleave_geoparquet
            fn.argtypes = [
                ctypes.c_void_p,
                ctypes.c_char_p,
                ctypes.POINTER(_ArrowArray),
                ctypes.POINTER(_ArrowSchema),
            ]
            fn.restype = ctypes.c_void_p
            pointer = fn(
                handle,
                encoded,
                ctypes.byref(out_array) if want_arrow else None,
                ctypes.byref(out_schema) if want_arrow else None,
            )
            if not pointer:
                if want_arrow:
                    _release_arrow_pair(out_array, out_schema)
                raise EngineError("native returned null")
            try:
                response = json.loads(ctypes.string_at(pointer))
            finally:
                self._lib.re_free_string(pointer)
            if not response["ok"]:
                if want_arrow:
                    _release_arrow_pair(out_array, out_schema)
                raise EngineError(response["error"])
        finally:
            self._guard.release()

        exec_metrics = response["result"]["metrics"]
        if output is not None:
            return exec_metrics

        try:
            import pyarrow as pa
        except ImportError:
            holder = ArrowCResult(out_array, out_schema, exec_metrics)
            return (holder, exec_metrics) if return_metrics else holder

        try:
            batch = pa.RecordBatch._import_from_c(
                ctypes.addressof(out_array), ctypes.addressof(out_schema)
            )
        except Exception:
            _release_arrow_pair(out_array, out_schema)
            raise
        result = _convert_arrow_output(batch, return_type)
        return (result, exec_metrics) if return_metrics else result

    def query_geoparquet(
        self,
        source,
        *,
        bbox=None,
        polygon=None,
        columns=None,
        geometry_column=None,
        include_geometry=True,
        crs=None,
        filter_crs=None,
        reproject_filter=False,
        output=None,
        limit=None,
        batch_size=16384,
        prune_row_groups=True,
        prune_pages=True,
        coalesce_gap_bytes=None,
        zstd_level=3,
        output_row_group_size=65536,
        return_type="arrow",
        return_metrics=False,
    ):
        """Standalone spatial vector extraction from a local or remote GeoParquet 2.0 / 1.x dataset.

        Supports Points, MultiPoints, LineStrings, MultiLineStrings, Polygons, and
        MultiPolygons with planar 2D semantics, optional bbox and exact polygon
        filtering, attribute column projection, row-group + page-level pruning, and
        coalesced HTTP range reads. Operates independently of raster inputs.
        """
        query = {
            "source": str(source),
            "geometry_column": geometry_column,
            "columns": list(columns) if columns is not None else None,
            "include_geometry": bool(include_geometry),
            "bbox": [float(v) for v in bbox] if bbox is not None else None,
            "polygon": _normalize_geometry(polygon) if polygon is not None else None,
            "crs": crs,
            "filter_crs": filter_crs,
            "reproject_filter": bool(reproject_filter),
            "output": str(output) if output is not None else None,
            "limit": int(limit) if limit is not None else None,
            "batch_size": int(batch_size),
            "prune_row_groups": bool(prune_row_groups),
            "prune_pages": bool(prune_pages),
            "zstd_level": int(zstd_level),
            "output_row_group_size": int(output_row_group_size),
        }
        if coalesce_gap_bytes is not None:
            query["coalesce_gap_bytes"] = int(coalesce_gap_bytes)

        encoded = json.dumps(query, separators=(",", ":"), allow_nan=False).encode("utf-8")
        want_arrow = query["output"] is None
        out_array = _ArrowArray() if want_arrow else None
        out_schema = _ArrowSchema() if want_arrow else None

        if not self._guard.acquire(blocking=False):
            raise EngineError("session busy; use separate bounded sessions")
        try:
            with self._state:
                if not self._handle:
                    raise EngineError("engine is closed")
                handle = self._handle
            fn = self._lib.re_query_geoparquet
            fn.argtypes = [
                ctypes.c_void_p,
                ctypes.c_char_p,
                ctypes.POINTER(_ArrowArray),
                ctypes.POINTER(_ArrowSchema),
            ]
            fn.restype = ctypes.c_void_p
            pointer = fn(
                handle,
                encoded,
                ctypes.byref(out_array) if want_arrow else None,
                ctypes.byref(out_schema) if want_arrow else None,
            )
            if not pointer:
                if want_arrow:
                    _release_arrow_pair(out_array, out_schema)
                raise EngineError("native returned null")
            try:
                response = json.loads(ctypes.string_at(pointer))
            finally:
                self._lib.re_free_string(pointer)
            if not response["ok"]:
                if want_arrow:
                    _release_arrow_pair(out_array, out_schema)
                raise EngineError(response["error"])
        finally:
            self._guard.release()

        exec_metrics = response["result"]["metrics"]
        if output is not None:
            return exec_metrics

        try:
            import pyarrow as pa
        except ImportError:
            holder = ArrowCResult(out_array, out_schema, exec_metrics)
            return (holder, exec_metrics) if return_metrics else holder

        try:
            batch = pa.RecordBatch._import_from_c(
                ctypes.addressof(out_array), ctypes.addressof(out_schema)
            )
        except Exception:
            _release_arrow_pair(out_array, out_schema)
            raise
        result = _convert_arrow_output(batch, return_type)
        return (result, exec_metrics) if return_metrics else result

    def inspect_source(self, source="source"):
        return self.call(dict(op="source_info", source=source))

    def close_source(self, source="source"):
        return self.call(dict(op="close_source", source=source))

    def measure_source(self, geometry, crs, *, source="source", **options):
        return self.call(dict(op="measure_source", source=source, geometry=_normalize_geometry(geometry), crs=crs, **options))

    def sum_selected_source(self, request, *, source="source", numerical_policy):
        return self.call(dict(op="measure_ordered_source", source=source, request=request,
                              numerical_policy=numerical_policy))

    def sum_selected(self, profile, request, *, numerical_policy, view_id, access_class="unknown"):
        """Select one attested representation and execute an ordered request.

        The profile is an owner-provisioned equivalence and performance contract.
        Selection uses the actual request; unknown access conditions use its
        direct source. Identity or execution failures never retry another source.
        """
        return self.call(dict(op="measure_ordered_profile", profile=profile, request=request,
                              numerical_policy=numerical_policy, view_id=view_id,
                              access_class=access_class))

    async def sum_selected_async(self, profile, request, *, numerical_policy, view_id,
                                 access_class="unknown"):
        return await self.call_async(dict(op="measure_ordered_profile", profile=profile,
                                         request=request, numerical_policy=numerical_policy,
                                         view_id=view_id, access_class=access_class))

    def register_index(self, index, *, source="source", id="index", **options):
        return self.call(dict(op="register_index", source=source, id=id, index=str(index), **options))

    def open_index(self, index, *, source="source", id="index", **options):
        return Index(self, source, id, self.register_index(index, source=source, id=id, **options))

    def index_info(self, id="index"):
        return self.call(dict(op="index_info", id=id))

    def close_index(self, id="index"):
        return self.call(dict(op="close_index", id=id))

    def measure_spherical(self, geometry, *, source="source", **options):
        """Explicit spherical lon/lat surface-area policy, separate from ordinary planar measure."""
        return self.call(dict(op="measure_spherical", source=source, geometry=_normalize_geometry(geometry),
                              mode="spherical_lonlat_straight_v1", **options))

    def prepare_source(self, index, *, source="source", **options):
        return self.call(dict(op="prepare_source", source=source, index=str(index), **options))

    def compile_source(self, output, *, source="source", **options):
        return self.call(dict(op="compile_source", source=source, output=str(output), options=options))

    def export_header(self, source="source", *, path=None, max_bytes=None, include_directory=True):
        """Export an SKHD v1 metadata header snapshot for a registered remote source."""
        request = _export_header_request(source, path, max_bytes, include_directory)
        result = self.call(request)
        if path is None:
            import base64

            return base64.b64decode(result["header_base64"])
        return result

    async def export_header_async(self, source="source", *, path=None, max_bytes=None, include_directory=True):
        """Off-thread SKHD v1 metadata header snapshot export."""
        request = _export_header_request(source, path, max_bytes, include_directory)
        result = await self.call_async(request)
        if path is None:
            import base64

            return base64.b64decode(result["header_base64"])
        return result

    def verify_skv(self, source):
        """Read and validate every SKV payload under the declared source budgets."""
        if isinstance(source, (str, os.PathLike)):
            source = {"location": str(source), "format": "skv"}
        else:
            source = _normalize_source_spec({"format": "skv", **source})
        return self.call(dict(op="verify_skv", spec=source))

    async def verify_skv_async(self, source):
        if isinstance(source, (str, os.PathLike)):
            source = {"location": str(source), "format": "skv"}
        else:
            source = _normalize_source_spec({"format": "skv", **source})
        return await self.call_async(dict(op="verify_skv", spec=source))

    def batch_pages(self, job, *, id="batch", max_rows=128, checkpoint=None, checkpoint_interval=1):
        """Backpressured native pages. Persist page['checkpoint'] after consuming rows.

        Native jobs perform shared tile scans. Optional exactextract jobs stage
        a bounded complete upstream result before presenting pages. This iterator
        only requests pages; it never calls the single-polygon operation.
        With checkpoint_interval=N, intermediate pages may omit "checkpoint";
        every Nth page and the final page include one. job_info can snapshot the
        current checkpoint without reading sources or advancing the cursor.
        """
        if isinstance(checkpoint_interval, bool) or not isinstance(checkpoint_interval, int) or checkpoint_interval < 1:
            raise ValueError("checkpoint_interval must be a positive integer")
        request=dict(op="start_job", id=id, job=_normalize_job(job))
        if checkpoint is not None:
            request["checkpoint"]=checkpoint
        self.call(request)
        try:
            page_number=0
            while True:
                page_number+=1
                page=self.call(dict(op="next_job", id=id, max_rows=max_rows,
                                    include_checkpoint=page_number % checkpoint_interval == 0))
                yield page
                if page["complete"]:
                    break
        finally:
            self.call(dict(op="close_job", id=id))

    def batch(self, job, **options):
        for page in self.batch_pages(job, **options):
            yield from page["rows"]

    def cleave(self, job, **options):
        """Return bounded pages from the real shared batch engine.

        The job uses zones/slices/CRS and may use metrics as a short spelling of
        options.statistics. No geometry or pixel arrays are duplicated here.
        """
        return self.batch_pages(_cleave_job(job), **options)

    def measure_file(self, geometry, crs, *, path=None, index=None, **options):
        request=dict(op="measure_file", geometry=_normalize_geometry(geometry), crs=crs, **options)
        if path is not None:
            request["path"]=str(path)
        if index is not None:
            request["index"]=str(index)
        return self.call(request)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()


def _normalize_geometry(geometry):
    """Accept GeoJSON dicts, raw WKB bytes, or Shapely/GeoPandas geometry objects."""
    if isinstance(geometry, dict) or geometry is None:
        return geometry
    if isinstance(geometry, (bytes, bytearray, memoryview)):
        import base64

        return {"type": "WKB", "base64": base64.b64encode(geometry).decode("ascii")}
    wkb = getattr(geometry, "wkb", None)
    if isinstance(wkb, (bytes, bytearray, memoryview)):
        import base64

        return {"type": "WKB", "base64": base64.b64encode(wkb).decode("ascii")}
    geo = getattr(geometry, "__geo_interface__", None)
    if isinstance(geo, dict):
        return geo
    return geometry


def _normalize_source_spec(spec):
    """Translate user-friendly ``http.header_cache`` (bytes or path) into native fields."""
    if not isinstance(spec, dict):
        return spec
    http = spec.get("http")
    if not isinstance(http, dict) or "header_cache" not in http:
        return spec
    http = dict(http)
    header_cache = http.pop("header_cache")
    if header_cache is not None:
        if http.get("header_cache_base64") is not None or http.get("header_cache_path") is not None:
            raise ValueError(
                "specify at most one of http.header_cache, http.header_cache_base64, or http.header_cache_path"
            )
        if isinstance(header_cache, (bytes, bytearray, memoryview)):
            import base64

            http["header_cache_base64"] = base64.b64encode(bytes(header_cache)).decode("ascii")
        elif isinstance(header_cache, (str, os.PathLike)):
            http["header_cache_path"] = os.fspath(header_cache)
        else:
            raise TypeError("http.header_cache must be bytes or a file path")
    return {**spec, "http": http}


def _export_header_request(source, path, max_bytes, include_directory):
    if not isinstance(include_directory, bool):
        raise TypeError("include_directory must be a bool")
    request = {"op": "export_header", "source": source, "include_directory": include_directory}
    if path is not None:
        request["path"] = os.fspath(path)
    if max_bytes is not None:
        if isinstance(max_bytes, bool) or not isinstance(max_bytes, int) or max_bytes <= 0:
            raise ValueError("max_bytes must be a positive integer")
        request["max_bytes"] = max_bytes
    return request


def _normalize_job(job):
    if not isinstance(job, dict):
        return job
    zones = job.get("zones")
    normalized_zones = None
    if isinstance(zones, list):
        for idx, zone in enumerate(zones):
            if isinstance(zone, dict) and "geometry" in zone:
                geom = zone["geometry"]
                norm = _normalize_geometry(geom)
                if norm is not geom:
                    if normalized_zones is None:
                        normalized_zones = list(zones)
                    normalized_zones[idx] = {**zone, "geometry": norm}
    slices = job.get("slices")
    normalized_slices = None
    if isinstance(slices, list):
        for idx, sl in enumerate(slices):
            if isinstance(sl, dict) and isinstance(sl.get("spec"), dict):
                spec = sl["spec"]
                norm = _normalize_source_spec(spec)
                if norm is not spec:
                    if normalized_slices is None:
                        normalized_slices = list(slices)
                    normalized_slices[idx] = {**sl, "spec": norm}
    if normalized_zones is None and normalized_slices is None:
        return job
    out = dict(job)
    if normalized_zones is not None:
        out["zones"] = normalized_zones
    if normalized_slices is not None:
        out["slices"] = normalized_slices
    return out


def _carve_options(bands, metrics, backend, options):
    options = dict(options)
    if metrics is not None:
        if "statistics" in options:
            raise TypeError("Use metrics or statistics, not both")
        options["statistics"] = metrics
    if bands is not None:
        options["bands"] = bands
    if backend is not None:
        options["backend"] = backend
    return options


def _cleave_job(job):
    if "metrics" not in job and "bands" not in job:
        return job
    job = dict(job)
    options = dict(job.get("options", {}))
    if "metrics" in job:
        if "statistics" in options:
            raise TypeError("Use metrics or options.statistics, not both")
        options["statistics"] = job.pop("metrics")
    if "bands" in job:
        if "bands" in options:
            raise TypeError("Use bands or options.bands, not both")
        options["bands"] = job.pop("bands")
    job["options"] = options
    return job


Skarve = Engine


def _convert_arrow_output(obj, return_type):
    if return_type == "arrow":
        return obj
    if return_type == "polars":
        import polars as pl
        return pl.from_arrow(obj)
    if return_type == "pandas":
        return obj.to_pandas()
    if return_type == "geopandas":
        import geopandas as gpd
        import pyarrow as pa
        tbl = pa.Table.from_batches([obj]) if isinstance(obj, pa.RecordBatch) else obj
        return gpd.GeoDataFrame.from_arrow(tbl)
    raise ValueError("return_type must be 'arrow', 'polars', 'pandas', or 'geopandas'")


def inspect_geoparquet(zones, *, library=None):
    """Inspect a local or remote GeoParquet 2.0 / 1.x file."""
    with Engine(library=library) as engine:
        return engine.inspect_geoparquet(zones)


def query_geoparquet(
    source,
    *,
    bbox=None,
    polygon=None,
    columns=None,
    geometry_column=None,
    include_geometry=True,
    crs=None,
    filter_crs=None,
    reproject_filter=False,
    output=None,
    limit=None,
    batch_size=16384,
    prune_row_groups=True,
    prune_pages=True,
    coalesce_gap_bytes=None,
    zstd_level=3,
    output_row_group_size=65536,
    return_type="arrow",
    return_metrics=False,
    library=None,
):
    """One-call standalone GeoParquet spatial vector extraction helper."""
    with Engine(library=library) as engine:
        return engine.query_geoparquet(
            source=source,
            bbox=bbox,
            polygon=polygon,
            columns=columns,
            geometry_column=geometry_column,
            include_geometry=include_geometry,
            crs=crs,
            filter_crs=filter_crs,
            reproject_filter=reproject_filter,
            output=output,
            limit=limit,
            batch_size=batch_size,
            prune_row_groups=prune_row_groups,
            prune_pages=prune_pages,
            coalesce_gap_bytes=coalesce_gap_bytes,
            zstd_level=zstd_level,
            output_row_group_size=output_row_group_size,
            return_type=return_type,
            return_metrics=return_metrics,
        )


def cleave(
    raster,
    zones,
    *,
    id_column=None,
    geometry_column=None,
    passthrough=None,
    stats=None,
    metrics=None,
    bands=None,
    crs=None,
    reproject=False,
    allow_rotated=False,
    output=None,
    include_geometry=False,
    strategy="auto",
    batch_size=16384,
    prune_row_groups=True,
    prune_pages=True,
    coalesce_gap_bytes=None,
    budget=None,
    return_type="arrow",
    return_metrics=False,
    library=None,
):
    """One-call GeoParquet zonal statistics helper.

    Example:
        result = skarve.cleave(
            raster="population.tif",
            zones="zones.parquet",
            id_column="municipality_id",
            stats=["sum", "mean"],
        )
    """
    with Engine(library=library) as engine:
        return engine.cleave_geoparquet(
            raster=raster,
            zones=zones,
            id_column=id_column,
            geometry_column=geometry_column,
            passthrough=passthrough,
            stats=stats,
            metrics=metrics,
            bands=bands,
            crs=crs,
            reproject=reproject,
            allow_rotated=allow_rotated,
            output=output,
            include_geometry=include_geometry,
            strategy=strategy,
            batch_size=batch_size,
            prune_row_groups=prune_row_groups,
            prune_pages=prune_pages,
            coalesce_gap_bytes=coalesce_gap_bytes,
            budget=budget,
            return_type=return_type,
            return_metrics=return_metrics,
        )

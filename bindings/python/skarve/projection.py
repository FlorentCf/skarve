"""Coordinate reference systems (CRS), with the help of pyproj if it is installed."""
from __future__ import annotations

import ctypes
import functools
import json
import os
import sys
import threading
import warnings

from skarve.common import need

_LON_LAT_CODES = frozenset({"EPSG:4326", "OGC:CRS84", "CRS84"})


def _is_pyproj_crs(crs):
    """Whether `crs` is an instance of `pyproj.CRS`, without importing `pyproj`."""
    pyproj = sys.modules.get("pyproj")
    crs_type = getattr(pyproj, "CRS", None)
    return isinstance(crs_type, type) and isinstance(crs, crs_type)


def _strict_authority_code(crs):
    """Canonical authority code from a non-pyproj CRS supporting exact 100%-confidence lookup."""
    to_authority = getattr(crs, "to_authority", None)
    if not callable(to_authority):
        return None
    try:
        authority = to_authority(confidence_threshold=100)
    except TypeError:
        return None
    if isinstance(authority, (tuple, list)) and len(authority) == 2:
        auth, code = authority
        if isinstance(auth, str) and isinstance(code, str):
            return _fast_code(f"{auth}:{code}")
    return None


def _wkt_of(crs):
    """WKT definition from a CRS-like object exposing `.to_wkt()`, or `None`."""
    to_wkt = getattr(crs, "to_wkt", None)
    if not callable(to_wkt):
        return None
    wkt = to_wkt()
    return wkt if isinstance(wkt, str) and wkt.strip() else None


def _fast_code(crs):
    """Canonical authority code without importing pyproj when `crs` is already a standard code or URN."""
    if isinstance(crs, int) and not isinstance(crs, bool):
        return f"EPSG:{crs}" if crs > 0 else None
    if not isinstance(crs, str):
        return None
    s = crs.strip()
    if not s:
        return None
    upper = s.upper()
    if upper == "LOCAL":
        return "LOCAL"
    if upper == "CRS84":
        return "CRS84"
    if upper == "OGC:CRS84":
        return "OGC:CRS84"
    if upper == "WGS84":
        return "EPSG:4326"
    if upper.startswith(("EPSG:", "ESRI:")):
        code = upper[5:]
        if code and code.isascii() and code.isdigit():
            return f"{upper[:4]}:{code}"
        return None
    if upper.startswith("URN:OGC:DEF:CRS:"):
        parts = upper.split(":")
        if len(parts) == 7:
            auth, code = parts[4], parts[6]
            if auth == "OGC" and code == "CRS84":
                return "OGC:CRS84"
            if auth in ("EPSG", "ESRI") and code and code.isascii() and code.isdigit():
                return f"{auth}:{code}"
    return None


def _code_of(crs):
    """Canonical authority code without importing pyproj, including exact non-pyproj CRS objects."""
    code = _fast_code(crs)
    if code is not None:
        return code
    if not _is_pyproj_crs(crs):
        return _strict_authority_code(crs)
    return None


class _Points(ctypes.Structure):
    """SkarvePoints in skarve_v05.h."""

    _fields_ = [
        ("from_crs", ctypes.c_char_p),
        ("to_crs", ctypes.c_char_p),
        ("only_grids", ctypes.c_int32),
        ("count", ctypes.c_size_t),
        ("x", ctypes.c_void_p),
        ("y", ctypes.c_void_p),
        ("text", ctypes.c_void_p),
        ("text_bytes", ctypes.c_size_t),
    ]


_MOVE_POINTS = ctypes.CFUNCTYPE(ctypes.c_int32, ctypes.c_void_p, ctypes.POINTER(_Points))
FAILED, MOVED, SAME, NAMED = 0, 1, 2, 3


def known(crs):
    """The CRS as a pyproj object. `None` without pyproj, or if that does not know the CRS."""
    try:
        import pyproj
    except ImportError:
        return None
    try:
        return pyproj.CRS.from_user_input(crs)
    except pyproj.exceptions.CRSError:
        return None


def text(crs):
    """The CRS as text for the engine: its code if that means the same, or else its definition."""
    fast = _code_of(crs)
    if fast is not None:
        return fast
    if isinstance(crs, str):
        return _text_str(crs)
    if _is_pyproj_crs(crs):
        return _text(crs)
    wkt = _wkt_of(crs)
    if wkt is not None:
        return _text_str(wkt)
    if isinstance(crs, dict):
        found = known(crs)
        return json.dumps(crs, sort_keys=True) if found is None else _text(found)
    found = known(crs)
    if found is None:
        return f"EPSG:{crs}" if isinstance(crs, int) and not isinstance(crs, bool) else str(crs)
    return _text(found)


@functools.lru_cache(maxsize=64)
def _text_str(crs):
    found = known(crs)
    return crs if found is None else _text(found)


@functools.lru_cache(maxsize=64)
def _text(crs):
    authority = crs.to_authority()
    # The engine only knows the codes of these.
    if authority and authority[0] in ("EPSG", "ESRI", "OGC"):
        code = ":".join(authority)
        # Others are only likely, for example if the definition does not name its datum.
        if crs.to_authority(min_confidence=100):
            return code
        target = known(code)
        if target is not None and crs.equals(target, ignore_axis_order=True):
            return code
    return crs.to_wkt()


def name(crs):
    """The CRS in a message."""
    short = text(crs)
    found = known(crs) if len(short) > 40 else None
    return found.name if found else short[:80]


def is_same(one, other):
    if one is other:
        return True
    if isinstance(one, str) and isinstance(other, str) and one == other:
        return True
    c1, c2 = _code_of(one), _code_of(other)
    if c1 is not None and c2 is not None and (c1 == c2 or {c1, c2} <= _LON_LAT_CODES):
        return True
    p1, p2 = known(one), known(other)
    if p1 is None or p2 is None:
        t1, t2 = text(one), text(other)
        return bool(t1) and t1 == t2
    # Here x always comes before y, whatever the CRS says.
    if p1.equals(p2, ignore_axis_order=True):
        return True
    code = p1.to_epsg()
    if code is not None and code == p2.to_epsg():
        return True
    # Definitions of polar projections often disagree on where the axes point.
    if not (p1.is_projected and p2.is_projected):
        return False
    units = [[axis.unit_conversion_factor for axis in crs.axis_info] for crs in (p1, p2)]
    return (
        units[0] == units[1]
        and p1.coordinate_operation == p2.coordinate_operation
        and p1.geodetic_crs.equals(p2.geodetic_crs, ignore_axis_order=True)
    )


# Points that the engine asks for


def help_engine(library):
    """Let the engine ask pyproj about a CRS that it does not know itself, and for ways with grids."""
    # Libraries from before do not ask.
    if hasattr(library, "re_set_projection"):
        library.re_set_projection.argtypes = [_MOVE_POINTS, ctypes.c_void_p]
        library.re_set_projection.restype = None
        library.re_set_projection(_move_points, None)


@functools.lru_cache(maxsize=64)
def _way(from_crs, to_crs):
    """A pyproj transformer, or `None` if both are the same CRS."""
    pyproj = need("pyproj", "this")
    if is_same(from_crs, to_crs):
        return None
    return pyproj.Transformer.from_crs(from_crs, to_crs, always_xy=True)


_quiet = threading.Lock()


def _has_grids():
    """Whether pyproj has files with grids, or may load them. It comes without."""
    pyproj = need("pyproj", "this")
    if pyproj.network.is_network_enabled():
        return True
    folders = [*pyproj.datadir.get_data_dir().split(os.pathsep), pyproj.datadir.get_user_data_dir()]
    names = (name.lower() for folder in folders if os.path.isdir(folder) for name in os.listdir(folder))
    return any(name.endswith((".tif", ".gsb")) for name in names)


@functools.lru_cache(maxsize=64)
def _uses_grids(from_crs, to_crs):
    """Whether pyproj has grids for the way from one CRS to another."""
    from pyproj.transformer import TransformerGroup

    with _quiet, warnings.catch_warnings():
        # It names those that are missing.
        warnings.simplefilter("ignore")
        ways = TransformerGroup(from_crs, to_crs, always_xy=True).transformers
    return any("gridshift" in way.definition for way in ways)


def _base(crs):
    """The CRS with longitudes and latitudes that another one is based on."""
    crs = need("pyproj", "this").CRS.from_user_input(crs)
    while crs.is_compound or crs.is_bound or crs.is_derived:
        crs = crs.sub_crs_list[0] if crs.is_compound else crs.source_crs
    return crs.geodetic_crs.to_wkt()


def _write(text, points):
    text = text.encode() + b"\0"
    if len(text) > points.text_bytes:
        raise ValueError(f"the description of the CRS is longer than {points.text_bytes} bytes")
    ctypes.memmove(points.text, text, len(text))


def _answer(points):
    if points.to_crs is None:
        _write(_base(points.from_crs.decode()), points)
        return NAMED
    return _move(points.from_crs.decode(), points.to_crs.decode(), points)


def _move(from_crs, to_crs, points):
    if points.only_grids and not (_has_grids() and _uses_grids(from_crs, to_crs)):
        return FAILED
    way = _way(from_crs, to_crs)
    if way is None:
        return SAME
    if points.count:
        import array

        size = 8 * points.count
        given = [array.array("d", ctypes.string_at(address, size)) for address in (points.x, points.y)]
        for address, moved in zip((points.x, points.y), way.transform(*given), strict=True):
            ctypes.memmove(address, moved.buffer_info()[0], size)
    return MOVED


_threads = None
_threads_lock = threading.Lock()


def _forget_threads():
    global _quiet, _threads, _threads_lock
    _quiet, _threads, _threads_lock = threading.Lock(), None, threading.Lock()


if hasattr(os, "register_at_fork"):
    # They do not exist in the new process.
    os.register_at_fork(after_in_child=_forget_threads)


def _run(function, *arguments):
    """Run a function in one of a few threads that stay. In every other thread, pyproj has to set
    up a transformer again, and to Python a thread of the engine is a new one at each call."""
    global _threads
    from concurrent.futures import ThreadPoolExecutor

    with _threads_lock:
        if _threads is None:
            _threads = ThreadPoolExecutor(os.cpu_count(), thread_name_prefix="skarve pyproj")
        future = _threads.submit(function, *arguments)
    return future.result()


@_MOVE_POINTS
def _move_points(_, points):
    """Called by the engine in any of its threads."""
    points = points.contents
    try:
        return _run(_answer, points)
    except Exception as error:
        if points.text and points.text_bytes:
            raw = str(error).encode("utf-8", "replace")[: points.text_bytes - 1]
            while raw and (raw[-1] & 0xC0) == 0x80:
                raw = raw[:-1]
            if raw and raw[-1] >= 0xC0:
                raw = raw[:-1]
            ctypes.memmove(points.text, raw + b"\0", len(raw) + 1)
        return FAILED

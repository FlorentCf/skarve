"""A whole-file call using independent GDAL datasets on persistent Python workers.

The clock covers the FID partition, dispatch, fresh reads and returning the
complete concatenated table. No input path has been opened at pool creation.
"""
from __future__ import annotations

from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from contextlib import contextmanager
import ctypes
import json
import multiprocessing
import os
from pathlib import Path
import sys
import threading
import time

from worker import exact_api, gdal_api, kept_open, once, peak_mib

BASE = ("exact-feature", "exact-raster", "gdal-feature", "gdal-raster")
KINDS = ("threads", "processes")
COUNT = 4
POOLED = [f"{e}-{kind}" for kind in KINDS for e in BASE]


def bounds(n, partition):
    """The frozen GeoPackages have contiguous, one-based integer FIDs."""
    if n < COUNT or not 0 <= partition < COUNT:
        raise ValueError("Invalid partition or too few zones")
    return n * partition // COUNT + 1, n * (partition + 1) // COUNT


def init(cfg, gate):
    global config, start_gate
    config, start_gate = cfg, gate


def ready(_):
    from osgeo import gdal, ogr
    gdal.UseExceptions()
    ogr.UseExceptions()
    # Resolve Python imports before the first (discarded) warm-up.
    if config["engine"].startswith("exact-"):
        import exactextract
    else:
        import numpy
    # Block the first task on each worker until every worker has started.
    start_gate.wait(timeout=45)
    return os.getpid(), threading.get_native_id()


def cut(i):
    from osgeo import gdal
    op = exact_api if config["engine"].startswith("exact-") else gdal_api
    with gdal.OpenEx(config["zones"], gdal.OF_VECTOR | gdal.OF_READONLY) as db:
        layer = db.GetLayer(0)
        if db.GetLayerCount() != 1 or layer.GetFIDColumn() != "fid":
            raise ValueError("Different GeoPackage schema")
        n = layer.GetFeatureCount()
        lo, hi = bounds(n, i)
        if layer.SetAttributeFilter(f"fid BETWEEN {lo} AND {hi}"):
            raise ValueError("FID range filter not applied")
        # Use the same adapters as the unpartitioned worker, with the selected
        # vector dataset in place of its path. Every task has its own handles.
        ids, columns, _ = op(dict(config, zones=db))()
        if len(ids) != hi - lo + 1 or len(columns) != 1 or len(columns[0]) != len(ids):
            raise ValueError("Different FID layout or ignored range")
        del layer
    return n, ids, columns[0]


def join(parts):
    if len(parts) != COUNT:
        raise ValueError("Incomplete worker output")
    sizes = {n for n, _, _ in parts}
    ids = [key for _, group, _ in parts for key in group]
    values = [value for _, _, group in parts for value in group]
    if sizes != {len(ids)} or len(ids) != len(values):
        raise ValueError("Incomplete or inconsistent table")
    return ids, [values], []


def child_clock(pid):
    """Linux per-process CPU includes native threads and result serialization."""
    clock = ctypes.c_int()
    clock_id = ctypes.CDLL(None).clock_getcpuclockid
    clock_id.argtypes = [ctypes.c_int, ctypes.POINTER(ctypes.c_int)]
    clock_id.restype = ctypes.c_int
    if clock_id(pid, ctypes.byref(clock)) != 0:
        raise OSError("No worker CPU clock")
    return clock.value


def snapshot(pid, clock):
    data = dict(line.split(": ") for line in Path(f"/proc/{pid}/io").read_text().splitlines())
    return time.clock_gettime_ns(clock), int(data["rchar"]), int(data["read_bytes"])


def audit(pid, paths):
    """After the clock, check every process and its currently live thread masks."""
    root = Path("/proc") / str(pid)
    observed = set(os.sched_getaffinity(pid))
    retained = 0
    for folder in (root / "task").iterdir():
        try:
            observed.update(os.sched_getaffinity(int(folder.name)))
        except ProcessLookupError:
            continue
    for fd in (root / "fd").iterdir():
        try:
            retained += int(os.readlink(fd) in paths)
        except FileNotFoundError:
            continue
    hwm = next(line for line in (root / "status").read_text().splitlines() if line.startswith("VmHWM:"))
    return observed, retained, int(hwm.split()[1]) / 1024


@contextmanager
def readers(cfg):
    name, kind = cfg["engine"].rsplit("-", 1)
    if name not in BASE or kind not in KINDS or cfg["bands"] != 1 or cfg["fields"] != ["sum"]:
        raise ValueError("Unexpected pool configuration")
    if os.environ.get("GDAL_NUM_THREADS") != "1":
        raise ValueError("Nested GDAL parallelism")
    expected = cfg["cache_mib"] // (COUNT if kind == "processes" else 1)
    if int(os.environ["GDAL_CACHEMAX"]) != expected:
        raise ValueError("Different GDAL cache budget")
    cfg = dict(cfg, engine=name, cpus=1)
    initial = time.perf_counter_ns()
    if kind == "processes":
        ctx = multiprocessing.get_context("spawn")
        pool = ProcessPoolExecutor(COUNT, mp_context=ctx, initializer=init, initargs=(cfg, ctx.Barrier(COUNT)))
    else:
        pool = ThreadPoolExecutor(COUNT, initializer=init, initargs=(cfg, threading.Barrier(COUNT)))
    with pool:
        workers = set(pool.map(ready, range(COUNT)))
        setup_ms = (time.perf_counter_ns() - initial) / 1e6
        children = {pid: child_clock(pid) for pid, _ in workers if pid != os.getpid()}
        if len(workers) != COUNT or len(children) != (COUNT if kind == "processes" else 0):
            raise ValueError("Incorrect worker pool")
        yield lambda: join(list(pool.map(cut, range(COUNT)))), children, setup_ms


def timed(fn, cfg, children, setup_ms, initial):
    start = {pid: snapshot(pid, clock) for pid, clock in children.items()}
    row = once(fn)
    end = {pid: snapshot(pid, clock) for pid, clock in children.items()}
    paths = {str(Path(cfg[k]).resolve()) for k in ("zones", "raster", "geojson")}
    observed = set()
    hwm = []
    opened = kept_open(cfg)
    for pid in children:
        allowed, retained, peak = audit(pid, paths)
        observed.update(allowed)
        opened += retained
        hwm.append(peak)
    row.update(open_inputs_after=opened, pool_start_ms=setup_ms, setup_rss_mib=initial,
               pool_size=COUNT, child_affinity=sorted(observed), child_peaks_mib=sorted(hwm),
               pandas_loaded="pandas" in sys.modules, numpy_loaded="numpy" in sys.modules)
    if children:
        # Keep the coordinator counters separate. Summing process high-water
        # marks can double-count shared pages or peaks at different instants.
        row["pool_upper_mib"] = row["rss_mib"] + sum(hwm)
        for i, key in enumerate(("cpu_ms", "logical_read", "physical_read")):
            child = sum(end[p][i] - start[p][i] for p in children)
            row["child_" + key] = child / 1e6 if i == 0 else child
            row["coordinator_" + key] = row[key]
            row[key] += row["child_" + key]
    return row


if __name__ == "__main__":
    cfg = json.loads(sys.argv[1])
    try:
        with readers(cfg) as (fn, children, setup_ms):
            initial = peak_mib()
            for _ in sys.stdin:
                reply = timed(fn, cfg, children, setup_ms, initial)
                print(json.dumps(reply, allow_nan=False, separators=(",", ":")), flush=True)
    except Exception as error:
        print(json.dumps(dict(ok=False, error=f"{type(error).__name__} {error}")), flush=True)

"""What several modules of this package use."""
from __future__ import annotations

import contextlib
import importlib
import os
import sys
import threading
import time
import warnings


# How the addresses of files begin that the engine gets from a server.
SERVERS = ("https://", "http://")
# The same for buckets of Amazon, Google and Azure. In their names, `?` stands for itself.
BUCKETS = ("s3://", "s3a://", "gs://", "gcs://", "az://", "azure://", "abfs://", "abfss://", "wasb://", "wasbs://")
# What `pip install skarve-engine[geo]` installs, or what that needs.
GEO = {"geopandas", "numpy", "pandas", "pyarrow", "pyogrio", "pyproj", "rasterio", "shapely"}


def need(module, purpose, *, hint=None):
    """A module of another package, without which this package does all the rest."""
    found = sys.modules.get(module)
    if found is not None:
        return found
    try:
        return importlib.import_module(module)
    except ModuleNotFoundError as error:
        package = module.split(".")[0]
        if error.name != package:
            # The package was found but one of its imports failed.
            raise
        if hint is None and package in GEO:
            hint = '`pip install "skarve-engine[geo]"` installs it'
        message = f"{purpose} needs {package}, which is not installed"
        if hint:
            message += f". {hint}"
        raise ImportError(message) from error


def is_installed(module):
    try:
        importlib.import_module(module)
    except ImportError:
        return False
    return True


def suffix_of(path):
    """The suffix of a file, with small letters. Its path can also be an address."""
    path = str(path)
    if path.startswith(SERVERS):
        path = path.split("?", 1)[0]
    if os.name == "nt":
        path = path.replace("\\", "/")
    path = path.rstrip("/")
    name = path.rsplit("/", 1)[-1]
    dot = name.rfind(".")
    if dot <= 0 or dot == len(name) - 1:
        return ""
    return name[dot:].lower()


def warn(message):
    """Warn about the line that called this package."""
    ours = {os.path.dirname(__file__), os.path.dirname(contextlib.__file__)}
    frame, level = sys._getframe(1), 2
    while frame.f_back and os.path.dirname(frame.f_code.co_filename) in ours:
        frame, level = frame.f_back, level + 1
    warnings.warn(message, stacklevel=level)


class _CallWorker:
    """Single reusable daemon thread so main-thread native calls stay Ctrl-C cancellable without per-call thread spawns."""

    def __init__(self):
        self._lock = threading.Lock()
        self._has_work = threading.Event()
        self._done = threading.Event()
        self._work = None
        self._result = None
        self._error = None
        self._thread = threading.Thread(target=self._loop, name="skarve-call", daemon=True)
        self._thread.start()

    def _loop(self):
        while True:
            self._has_work.wait()
            self._has_work.clear()
            work = self._work
            self._work = None
            try:
                self._result, self._error = work(), None
            except BaseException as error:
                self._result, self._error = None, error
            self._done.set()

    def run(self, engine, work):
        with self._lock:
            self._done.clear()
            self._work = work
            self._has_work.set()
            try:
                # Poll briefly so Windows and Linux both deliver KeyboardInterrupt promptly.
                while not self._done.wait(0.1):
                    pass
            except BaseException:
                while not self._done.is_set():
                    with contextlib.suppress(KeyboardInterrupt):
                        engine.cancel()
                        self._done.wait(0.02)
                self._result = self._error = None
                raise
            result, error = self._result, self._error
            self._result = self._error = None
            if error is not None:
                raise error
            return result


_WORKERS_LOCK = threading.Lock()
_WORKERS: dict[int, _CallWorker] = {}


def run_cancellable(engine, work):
    """Run `work()` with Ctrl-C cancellation on the main thread, without spawning a thread per call."""
    if threading.current_thread() is not threading.main_thread():
        return work()
    pid = os.getpid()
    worker = _WORKERS.get(pid)
    if worker is None:
        with _WORKERS_LOCK:
            worker = _WORKERS.get(pid)
            if worker is None:
                worker = _CallWorker()
                _WORKERS[pid] = worker
    return worker.run(engine, work)

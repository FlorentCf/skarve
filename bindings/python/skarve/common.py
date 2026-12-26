"""What several modules of this package use."""
from __future__ import annotations

import contextlib
import importlib
import os
import sys
import warnings
from pathlib import PurePath


# How the addresses of files begin that the engine gets from a server.
SERVERS = ("https://", "http://")
# The same for buckets of Amazon, Google and Azure. In their names, `?` stands for itself.
BUCKETS = ("s3://", "s3a://", "gs://", "gcs://", "az://", "azure://", "abfs://", "abfss://", "wasb://", "wasbs://")
# What `pip install skarve-engine[geo]` installs, or what that needs.
GEO = {"geopandas", "numpy", "pandas", "pyarrow", "pyogrio", "pyproj", "rasterio", "shapely"}


def need(module, purpose, *, hint=None):
    """A module of another package, without which this package does all the rest."""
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
    return PurePath(path.split("?")[0] if path.startswith(SERVERS) else path).suffix.lower()


def warn(message):
    """Warn about the line that called this package."""
    ours = {os.path.dirname(__file__), os.path.dirname(contextlib.__file__)}
    frame, level = sys._getframe(1), 2
    while frame.f_back and os.path.dirname(frame.f_code.co_filename) in ours:
        frame, level = frame.f_back, level + 1
    warnings.warn(message, stacklevel=level)

"""What several modules of this package use."""
from __future__ import annotations

import contextlib
import importlib
import os
import sys
import warnings


def need(module, purpose):
    """A module of another package, without which this package does all the rest."""
    try:
        return importlib.import_module(module)
    except ImportError as error:
        package = module.split(".")[0]
        raise ImportError(f"{purpose} needs {package}, which is not installed") from error


def warn(message):
    """Warn about the line that called this package."""
    ours = {os.path.dirname(__file__), os.path.dirname(contextlib.__file__)}
    frame, level = sys._getframe(1), 2
    while frame.f_back and os.path.dirname(frame.f_code.co_filename) in ours:
        frame, level = frame.f_back, level + 1
    warnings.warn(message, stacklevel=level)

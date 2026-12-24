"""Skarve native-grid planar raster engine."""
from skarve.engine import (
    ArrowCResult,
    Skarve,
    Engine,
    EngineError,
    Source,
    Index,
    load_library,
    resolve_library,
)
from skarve.zonal import zonal_stats

__version__ = "0.5.0"
__all__ = [
    "ArrowCResult",
    "Skarve",
    "Engine",
    "EngineError",
    "Source",
    "Index",
    "load_library",
    "resolve_library",
    "zonal_stats",
    "__version__",
]

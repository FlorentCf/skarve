"""Skarve native-grid planar raster engine."""
from skarve.engine import (
    ArrowCResult,
    Skarve,
    Engine,
    EngineError,
    RequestError,
    Source,
    Index,
    load_library,
    resolve_library,
)
from skarve.rasters import mosaic
from skarve.zonal import zonal_stats

__version__ = "0.5.0"
__all__ = [
    "ArrowCResult",
    "Skarve",
    "Engine",
    "EngineError",
    "RequestError",
    "Source",
    "Index",
    "load_library",
    "resolve_library",
    "mosaic",
    "zonal_stats",
    "__version__",
]

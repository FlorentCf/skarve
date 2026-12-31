"""Skarve native-grid planar raster engine."""
__version__ = "0.6.0"
__all__ = [
    "ArrowCResult",
    "Skarve",
    "Engine",
    "EngineError",
    "RequestError",
    "Source",
    "Index",
    "cleave",
    "inspect_geoparquet",
    "query_geoparquet",
    "load_library",
    "resolve_library",
    "mosaic",
    "zonal_stats",
    "prepare_zones",
    "load_zones_plan",
    "ZonalPlan",
    "__version__",
]

_EXPORTS = {
    "ArrowCResult": "skarve.engine",
    "Skarve": "skarve.engine",
    "Engine": "skarve.engine",
    "EngineError": "skarve.engine",
    "RequestError": "skarve.engine",
    "Source": "skarve.engine",
    "Index": "skarve.engine",
    "cleave": "skarve.engine",
    "inspect_geoparquet": "skarve.engine",
    "query_geoparquet": "skarve.engine",
    "load_library": "skarve.engine",
    "resolve_library": "skarve.engine",
    "mosaic": "skarve.rasters",
    "zonal_stats": "skarve.zonal",
    "prepare_zones": "skarve.zonal",
    "load_zones_plan": "skarve.zonal",
    "ZonalPlan": "skarve.zonal",
}


def __getattr__(name):
    module_name = _EXPORTS.get(name)
    if module_name is None:
        raise AttributeError(f"module 'skarve' has no attribute {name!r}")
    import importlib

    value = getattr(importlib.import_module(module_name), name)
    globals()[name] = value
    return value


def __dir__():
    return sorted({*globals(), *__all__})

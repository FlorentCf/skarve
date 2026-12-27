"""Resolve requested thread settings separately from CPU affinity and actual utilization."""
from __future__ import annotations

from evidence import must


def requested(study, cell):
    """Describe the configured pool or thread control in the recorded launcher.

    An environment request can affect decoding only, or a library may ignore it.
    No OS thread counts are inferred from latency, observed CPU time or affinity.
    """
    engine, bound, n = cell["engine"], cell["boundary"], cell["cpus"]
    must(type(n) is int and n>0, "Invalid CPU budget")
    if bound.startswith("belgium-"):
        if engine=="gdal-zonal-frac-mt":
            return n, "OpenMP", "OpenMP limit. GDAL requested ALL_CPUS within the affinity mask."
        if engine.startswith("skarve"):
            return n if engine.endswith("-mt") else 1, "Environment", "SKARVE_THREADS in the established dispatcher."
        return 1, "Environment", "The established dispatcher sets OpenMP and GDAL to one."
    if bound=="default":
        return None, "Default", "Package defaults for query threads. BLAS pools stay at one."
    if study=="batch-readers":
        if engine.endswith("-processes"):
            return 1, "Per process", "One GDAL and OpenMP thread per process in a four-process reader pool."
        if engine.endswith("-threads"):
            return 4, "Reader pool", "Four reader threads with GDAL and OpenMP each set to one."
    if bound in ("cli","cli-geojson"):
        if engine.startswith("cpp-") or engine=="terrio-cli":
            return n, "CLI", "The command specifies --threads. A sequential strategy may use fewer."
        return n, "Environment", "Native command limit via SKARVE_THREADS, GDAL, Rayon and OpenMP."
    if engine=="julia":
        return n, "CLI", "Julia --threads for the default pool. No interactive threads."
    if engine=="sabre":
        return n, "Server", "Sabre --threads and Rayon on the loopback server."
    if engine.startswith("postgis-"):
        return None, "Database", "PostgreSQL disables parallel query workers. No common thread parameter."
    if engine.endswith("-label") and engine!="numpy-label":
        return None, "Other", "External command with its own worker controls."
    if engine.startswith(("duck-","eider")):
        return n, "API", "DuckDB connection thread setting."
    if engine=="cbr":
        return n, "API", "Thread argument in the cbr R call."
    if engine.startswith("dask-") or engine=="skarve-dask":
        return n, "Scheduler", "Dask threaded scheduler worker count."
    if engine.startswith("skarve") and bound=="http":
        return n, "API", "Skarve table thread argument. HTTP concurrency is a separate setting."
    if bound=="http":
        return None, "Default", "No general GDAL, OpenMP or Rayon override for this HTTP control."
    if engine in ("geotrellis","geotrellis-fractional","sedona-spark") or engine.startswith("raptor"):
        return None, "JVM", "JVM or local Spark processor budget. Several pools can coexist."
    if engine.startswith("saga"):
        return n, "OpenMP", "OpenMP limit in the SAGA command environment."
    if engine.startswith("skarve"):
        return n, "Environment", "SKARVE_THREADS in the worker. A single-zone API can use fewer."
    return n, "Environment", "OpenMP, GDAL and Rayon settings in the client worker. Actual use depends on the library."


def columns(study, cell):
    count, kind, note = requested(study,cell)
    return dict(configured_threads=count,thread_control=kind,thread_note=note)

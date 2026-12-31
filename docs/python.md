# Python

```python
from skarve import Skarve

with Skarve() as sk:
    with sk.infuse('example-data/original.tif') as source:
        result = source.carve(zone=polygon, bands=[0], metrics=['sum','mean'])
        print(result['bands'][0]['fractional_sum'])
```

`zone` accepts GeoJSON `Polygon`/`MultiPolygon` dicts, raw 2D WKB `bytes`, or
Shapely/GeoPandas geometry objects (`.wkb` / `.__geo_interface__`). By default,
coordinates must already use the source CRS: provide `crs='EPSG:3857'` to assert
a match, or pass `crs='EPSG:4326', reproject=True` to explicitly reproject the
polygon into the source's native CRS. `inspect()` exposes the registered mapping
and source identity. Retain the session/source for subsequent polygons; closing
the source releases its reader.

Synchronous methods release the GIL while native work runs. In an async service,
use `await source.carve_async(zone=..., ...)`. Only one active request is allowed
per session. Keep geometry/control objects unchanged until their async request
completes. Cancellation is cooperative and drains even if the task is cancelled
again while native code is finishing. Cancel and await an active request before
closing the session. Use bounded separate sessions for application concurrency.

`sk.cleave(job, max_rows=128)` streams [shared batch pages](batch.md).
`source.ward(index, boundary_source='original')` builds [optional preparation](preparation.md).
Advanced selected arrays use [bulk_reduce](TYPED_BUFFERS.md).

Run [python_source.py](../examples/python_source.py) for the complete installed
workflow. [API aliases](api.md) preserve `Engine`, `open_source`, `measure`,
`prepare` and `batch_pages` under the `skarve` package.

## GeoParquet 2.0 & Standalone Vector Extraction (`--features geoparquet`)

When built with `--features geoparquet` (or installed from source with
`SKARVE_GEOPARQUET=1`, optionally combined with `SKARVE_PURE_RUST=1`), call
`skarve.cleave(...)` for raster zonal statistics or `skarve.query_geoparquet(...)`
for standalone spatial vector extraction on local or remote HTTP(S) GeoParquet
2.0 / 1.x datasets:

```python
import skarve

batch = skarve.cleave(
    raster="population.tif",
    zones="zones.parquet",
    id_column="municipality_id",
    stats=["sum", "mean"],
)

gdf = skarve.query_geoparquet(
    "buildings.parquet",
    bbox=(4.36, 50.71, 4.41, 50.75),
    columns=["id", "class", "height"],
    return_type="geopandas",
)
```

See [GeoParquet Examples](geoparquet-examples.md) and [`examples/geoparquet_workflow.py`](../examples/geoparquet_workflow.py).

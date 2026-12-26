# Python

## Many zones at once

```python
from skarve import zonal_stats

table = zonal_stats("counties.gpkg", "elevation.tif", ["mean", "max", "p90"], include="name")
```

This returns a pandas DataFrame. For a list of dictionaries without pandas,
add `output="records"`. The call takes GeoDataFrames, vector files, Shapely
geometries, Arrow tables and more as zones, and files, rasterio, xarray and NumPy as
raster. Files can also be on a server or in a [bucket](sources-and-caching.md#files-in-buckets).
See [Statistics of many zones](zonal-stats.md).

## One zone, with all details

```python
from skarve import Skarve

with Skarve() as sk:
    with sk.infuse('example-data/original.tif') as source:
        result = source.carve(zone=polygon, bands=[0], metrics=['sum','mean'])
        print(result['bands'][0]['fractional_sum'])
```

`zone` accepts GeoJSON `Polygon`/`MultiPolygon` dicts, raw WKB `bytes`, or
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

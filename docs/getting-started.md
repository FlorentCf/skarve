# Getting started

[Install Skarve](INSTALL.md), then run `python -m skarve smoke` or `skarve smoke`.
This checks a query on built-in data. Look for `"ok":true` and a fractional sum of 2.

## Try it without data files

Give two pixels the values 2 and 8. The zone covers the first pixel and half
the second. Try it [in Node.js](node.md#rasters-in-typed-arrays) or with
Python and NumPy (`python -m pip install numpy`).

```python
import numpy as np
from skarve import zonal_stats

zone = {"type": "Polygon", "coordinates": [
    [[0, 0], [1.5, 0], [1.5, 1], [0, 1], [0, 0]]
]}
rows = zonal_stats(
    [zone], np.array([[2, 8]], dtype="float32"),
    ["count", "sum", "mean", "median"],
    transform=(0, 1, 0, 1, 0, -1), raster_crs="EPSG:3857",
    output="records",
)
print(rows)
# [{'count': 1.5, 'sum': 6.0, 'mean': 4.0, 'median': 2.0}]
```

The sum is `2 + 0.5 × 8 = 6`. Divide by the covered area in pixels, 1.5,
to get the mean of 4. The median is 2 because that value already accounts
for more than half of the covered area.

## Measure many zones with one call

```python
from skarve import zonal_stats

table = zonal_stats("counties.gpkg", "elevation.tif", ["mean", "max"], include="name")
```

This returns a pandas DataFrame. Add `output="records"` for a list of dictionaries
without pandas. See [Statistics of many zones](zonal-stats.md)
for the zones, rasters and statistics it takes. The rest of this page is about single
zones, with full control and all details in the result.

## 1. Query any GeoTIFF or Cloud Optimized GeoTIFF directly

You do **not** need to preprocess your rasters to use Skarve. Pass any local GeoTIFF/COG path or remote HTTP/HTTPS COG URL directly to `infuse`:

```python
from skarve import Skarve

# Works with GeoJSON dicts, Shapely geometries, or raw WKB bytes
polygon = {
    "type": "Polygon",
    "coordinates": [[[4.30, 50.80], [4.45, 50.80], [4.45, 50.90], [4.30, 50.90], [4.30, 50.80]]],
}

with Skarve() as engine:
    with engine.infuse("path/to/your_raster.tif") as source:
        # Strict CRS match by default; pass reproject=True to reproject polygon into raster CRS
        result = source.carve(
            zone=polygon,
            crs="EPSG:4326",
            reproject=True,
            metrics=["sum", "support", "mean", "min", "max"],
        )
        print(result["bands"][0])
```

For Cloud Optimized GeoTIFFs on a server or in a [bucket](sources-and-caching.md#files-in-buckets)
(e.g., S3, Cloudflare R2, GCS), some [HTTP options](sources-and-caching.md#rasters-on-a-server) make a
big difference:

```python
spec = {
    "location": "https://example.com/elevation_cog.tif",
    "http": {
        "max_concurrency": 16,
        "cache_bytes": 16 << 20,
        "fused_open": True,
        "metadata_prefetch_bytes": 1 << 16,
    },
}
with Skarve() as engine:
    with engine.infuse(spec) as source:
        result = source.carve(zone=polygon, crs="EPSG:4326", reproject=True)
```

## 2. Optional: compile a lossless SKV snapshot for repeated queries

When the same raster is queried repeatedly with different polygons (e.g., interactive apps or demographic enrichment), compile it once into a self-contained **SKV** file with hierarchical tile summaries:

```sh
skarve compile your_raster.tif --output your_raster.skv \
  --chunk-edge 64 --band-group 4 --codec deflate --predictor byte_delta_v1
skarve carve your_raster.skv polygon.json \
  --crs EPSG:4326 --reproject --metrics sum,support,mean,min,max
```

Serving an SKV snapshot requires neither the original GeoTIFF nor any sidecar file. Rebuild the snapshot whenever the upstream raster changes.

## 3. Try the self-contained generated examples

From a source checkout with Skarve installed (requires `numpy` and `rasterio` only to generate the synthetic test fixture; ordinary Skarve queries need neither):

```sh
python examples/generate_fixtures.py example-data
skarve carve example-data/original.tif example-data/polygon.json \
  --crs EPSG:3857 --bands 0 --metrics sum,support,mean,min,max,count
python examples/python_skv.py --fixture example-data/fixture.json --output example-data/python.skv
node examples/node_skv.mjs example-data/fixture.json example-data/node.skv
```

## Where to go next

- [API overview](api.md) · [Python](python.md) · [Node & TypeScript](node.md) · [Rust](rust.md) · [CLI](cli.md)
- [Batch execution (`cleave`)](batch.md) · [SKV snapshots](skv.md) · [Numerical contracts](NUMERICS.md) · [Limitations](limitations.md)
- [Reproducible SOTA benchmark suite](../benchmarks/sota/README.md) · [Contributor & AI agent guide](../AGENTS.md)

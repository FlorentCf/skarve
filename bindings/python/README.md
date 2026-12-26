# Skarve

Zonal statistics: what the pixels of a raster are like in each of your polygons. Exact at the edges, for
any number of zones, and fast.

```python
from skarve import zonal_stats

table = zonal_stats("counties.geojson", "elevation.tif", ["mean", "max", "p90"], include="name")
```

```text
      name        mean    max    p90
0  Ardenne  412.306817  694.0  563.0
1  Condroz  248.119402  352.0  301.0
```

The example returns a pandas DataFrame. Add `output="records"` for a list of dictionaries
with just Skarve installed, or `output="result.csv"` to write a file.

- **Exact.** A pixel that lies partly in a zone counts with exactly the part that does, and the number of
  threads doesn't change a digit.
- **Fast.** 10,000 zones on a raster of 100 million pixels take 0.3 seconds on 4 cores, and a million zones
  2.3 seconds.
- **Any size.** Skarve reads one group of blocks after the other, so a raster can be much larger than the
  memory. A zone can cover all of it.
- **Takes what you have.** Zones from a GeoDataFrame, a vector file, Shapely, WKB, Arrow or Polars. Rasters
  from GeoTIFF, COG and Zarr files, `"tiles/*.tif"`, NumPy, xarray, dask or rasterio. Files can be on a server or
  in a bucket, such as `"s3://bucket/dem.tif"`. The table comes as pandas, GeoPandas, Polars, Arrow, plain Python,
  or a file.
- **More than means.** Medians and other percentiles, the most common class, the share or area of each class,
  areas in m² on the ground, and weights from another raster, such as numbers of people.
- **Careful.** Zones and rasters in different coordinate systems are an error unless you allow to move the
  zones, and so are zones whose area isn't clear.

## Install

```sh
python -m pip install skarve-engine
python -m skarve smoke
```

The smoke test runs a query with built-in data. Look for `"ok":true` and a fractional sum of 2.
Install pandas with `python -m pip install pandas` to run the DataFrame example above.

On [systems with wheels](https://github.com/FlorentCf/skarve/blob/main/docs/INSTALL.md#finished-packages),
Python 3.10 or later is enough. Skarve reads GeoTIFF, COG and Zarr rasters, and zones from
GeoPackage, Shapefile, FlatGeobuf, GeoParquet and GeoJSON files.

```sh
pip install "skarve-engine[geo]"
```

also installs GeoPandas, PyArrow and rasterio. With them, Skarve reads every format of rasters and vector files
that GDAL knows.

## On the command line

```sh
skarve zonal-stats counties.geojson elevation.tif --stats mean,max,p90 --include name --output result.csv
```

## Documentation

- [Statistics of many zones](https://github.com/FlorentCf/skarve/blob/main/docs/zonal-stats.md): zones, rasters,
  statistics, weights and results
- [Rasters and servers](https://github.com/FlorentCf/skarve/blob/main/docs/sources-and-caching.md)
- [Python guide](https://github.com/FlorentCf/skarve/blob/main/docs/python.md): open rasters, single zones and
  batches
- [Numerical contracts](https://github.com/FlorentCf/skarve/blob/main/docs/NUMERICS.md)
- [Changes](https://github.com/FlorentCf/skarve/blob/main/CHANGELOG.md)

Skarve is written in Rust, and there are packages for
[Node.js](https://www.npmjs.com/package/@skarve/engine) and [Rust](https://crates.io/crates/skarve) as well. It
has the Apache-2.0 license. Libraries that are part of it keep their own licenses and notices.

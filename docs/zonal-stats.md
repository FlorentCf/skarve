# Statistics of many zones

`zonal_stats` measures the pixels in every zone with one call:

```python
from skarve import zonal_stats

table = zonal_stats("counties.gpkg", "elevation.tif", ["mean", "max", "p90"], include="name")
```

```text
        name         mean     max          p90
0    Ardenne   412.306817   694.0   563.000000
1  Condroz     248.119402   352.0   301.000000
```

The result has one row for each zone, in the order of the zones. A pixel that lies
partly in a zone counts with exactly the part that does.

There is no limit on the number of zones, and none on the size of the raster. A
query reads each block of pixels once, uses all cores, and keeps only the current
blocks in memory. Neither the number of threads nor the other zones change a digit
of a result.

## Zones

`zones` can be

- a GeoDataFrame or GeoSeries,
- the path of a vector file, such as a GeoPackage, Shapefile, FlatGeobuf, GeoJSON or
  GeoParquet file, with `layer` if the file has several layers,
- a list of Shapely geometries, GeoJSON geometries, WKB or WKT, or a single one,
- a GeoJSON FeatureCollection, or a list of features,
- an Arrow table or array with WKB, or anything that becomes one, such as a frame of
  Polars, DuckDB or pandas with WKB.

GeoJSON files and lists of WKB or GeoJSON need no other package. Files in other formats
need `pyogrio` or `geopandas`, and GeoParquet files `pyarrow`.

See [Polygons](polygons.md) for the outlines that Skarve accepts. A zone whose area is
not clear, for example because its outline crosses itself, is an error. Pass
`invalid="null"` to leave the values of such zones empty, or `invalid="repair"` to
resolve the crossings. A missing geometry gives a row with a count of 0.

## Rasters

`raster` can be

- the path or URL of a GeoTIFF, a Zarr array or an [SKV file](skv.md),
- if `rasterio` is installed, the path or URL of anything it can open, such as JPEG 2000,
  VRT or GRIB files, or `netcdf:file.nc:variable` for a file with several rasters,
- a [source specification](sources-and-caching.md) as a dictionary,
- a `skarve.Source` that is already open,
- an open rasterio dataset, including a `WarpedVRT` or a `MemoryFile`,
- an xarray DataArray with coordinates, for example from `rioxarray`,
- a NumPy array together with `transform`, an `Affine` or a GDAL geotransform, and
  `raster_crs` if the zones are in another CRS.

Skarve reads GeoTIFF, Zarr and SKV files itself, also if rasterio or rioxarray opened the
file. It asks rasterio, xarray or dask for the blocks of other rasters that touch a zone, one
after the other. So a DataArray does not have to be loaded or computed before, and can be
larger than the memory. A NumPy array is used where it is, without a copy.

The rows of a raster may go north or south, and the grid may be rotated. A raster can
have up to 65,535 bands. By default all of them are measured, and the columns are named
like `band_2_mean`. Choose some with `bands`, counted from 1.

Pixels with the NoData value of the raster, masked pixels, NaN and infinity count as
missing. Name more missing values with `nodata`. They are compared with the values as
stored in the file, before any scale and offset.

## Coordinate systems

Zones and raster must have the same CRS. If they don't, pass `reproject=True` to move
the zones to the CRS of the raster:

```text
ValueError: the zones are in EPSG:4326, but the raster is in EPSG:32631; pass reproject=True
to move the zones to the CRS of the raster
```

Long edges become curves then, as they should: [Zones in another CRS](polygons.md#zones-in-another-crs)
says what that means, and how it differs from `GeoDataFrame.to_crs`.

Zones without a CRS, such as a list of WKB, are taken to be in the CRS of the raster,
unless you pass `crs`. A raster without a CRS is taken to be in the CRS of the zones,
with a warning, unless you pass `raster_crs`.

## Statistics

Every statistic uses the covered part of a pixel, from 0 to 1, as its area.

| Name | Meaning |
|---|---|
| `count` | Area with data, in pixels. Ten pixels that are half covered count as 5. |
| `pixels` | Number of pixels with data that the zone touches |
| `coverage` | Share of the zone that has data, from 0 to 1. Below 1 if pixels are missing, or if the zone reaches beyond the raster. |
| `sum` | Sum of the values, each times the covered part of its pixel |
| `mean` | `sum` divided by `count` |
| `min`, `max`, `range` | Smallest value, largest value, and their difference, of all pixels that the zone touches |
| `median`, `p0` to `p100` | The smallest value for which this share of the area is not above it, as `numpy.quantile(values, p, weights=covered, method="inverted_cdf")`. It is always the value of a pixel. `p99.9` works too, and so do `percentile_90` and `quantile(0.9)`. |
| `std`, `var` | Standard deviation and variance of the population |
| `cv` | `std` divided by `mean` |
| `majority`, `minority` | The value with the largest area, and the one with the smallest. If several share it, the lowest value. |
| `variety` | Number of distinct values |
| `frac` | Share of the area that each distinct value has, in one column for each value, such as `frac_40` |

With `weights`, the number of the band that holds a weight for each pixel, there are also
`weights`, the sum of the weights, and `weighted_sum`, `weighted_mean`, `weighted_median`,
`weighted_std`, `weighted_var` and `weighted_p90`. They leave out pixels without a weight.

A statistic that does not exist, such as the mean of a zone without data, is NaN. The
default statistics are `count`, `min`, `max` and `mean`.

## Results

`output` chooses the form of the result:

| `output` | Result | Missing values |
|---|---|---|
| `"pandas"` | DataFrame with the index of the zones | NaN |
| `"geopandas"` | GeoDataFrame with the zones as its geometry | NaN |
| `"polars"` | DataFrame | null |
| `"arrow"` | `pyarrow.Table` | null |
| `"numpy"` | Dictionary of arrays | NaN |
| `"records"` | List of dictionaries. Needs no other package. | `None` |

`include` puts columns of the zones before the statistics: one name, several names, or
`True` for all.

## Several queries on one raster

Each call opens the raster anew. If you ask the same raster often, keep it open:

```python
from skarve import Skarve

with Skarve() as sk, sk.infuse("elevation.tif") as source:
    for name in names:
        table = source.zonal_stats(zones[name], ["mean", "max"])
```

## Coming from another library

| | rasterstats | exactextract | `skarve.zonal_stats` |
|---|---|---|---|
| Call | `zonal_stats(zones, raster, stats=…)` | `exact_extract(raster, zones, ops)` | `zonal_stats(zones, raster, stats)` |
| Pixels on the outline | in or out, by their center or `all_touched` | by the covered part | by the covered part |
| `count` | number of pixels | covered area in pixels | covered area in pixels; `pixels` is the number |
| Median, percentiles | between two values if needed | between two values if needed | always the value of a pixel |
| `std` | population | population | population |
| Majority, if tied | lowest value | highest value | lowest value |
| Zones in another CRS | not checked | warning | error, or moved with `reproject=True` |
| Default result | list of dictionaries | list of GeoJSON features | pandas DataFrame |

Statistics keep the names that these libraries use: `percentile_90`, `stdev`,
`variance`, `coefficient_of_variation`, `quantile(q=0.9)` and others work as well.

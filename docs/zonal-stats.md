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
  `raster_crs` if the zones are in another CRS,
- a **stack of several rasters**: a list or tuple of rasters, a named dictionary
  (`{"elevation": "dem.tif", "slope": "slope.tif"}`), or an `xarray.Dataset` with 2D/3D
  spatial variables. Aligned rasters share one geometry pass and parallel native tile scan
  (`StackSource`); rasters on different grids or projections are grouped by grid and merged
  into one result table. Column names are prefixed by raster name or file stem (for example
  `elevation_mean`, `slope_mean`).

Skarve reads GeoTIFF, Zarr and SKV files itself, also if rasterio or rioxarray opened the
file. It asks rasterio, xarray or dask for the blocks of other rasters that touch a zone, one
after the other. So a DataArray does not have to be loaded or computed before, and can be
larger than the memory. A NumPy array is used where it is, without a copy.

From a server, Skarve only downloads the tiles that touch a zone, up to 16 parts at the same time.
[Rasters on a server](sources-and-caching.md#rasters-on-a-server) has the options for logins and
proxies, and says what happens if a connection breaks.

The rows of a raster may go north or south, and the grid may be rotated. A raster can
have up to 65,535 bands. By default all of them are measured, and the columns are named
like `band_2_mean`. Choose some with `bands`, counted from 1 (or a dictionary mapping stack
keys to band numbers).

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

A pixel that lies partly in a zone counts with its covered part, from 0 to 1.

| Name | Meaning |
|---|---|
| `count` | Area with data, in pixels. Ten pixels that are half covered count as 5. |
| `area` | Area with data [on the ground](#areas-on-the-ground), in square meters |
| `pixels` | Number of pixels with data that the zone touches |
| `coverage` | Share of the zone that has data, from 0 to 1. Below 1 if pixels are missing, or if the zone reaches beyond the raster. |
| `sum` | Sum of the values, each times the covered part of its pixel |
| `mean` | `sum` divided by `count` |
| `min`, `max`, `range` | Smallest value, largest value, and their difference, of all pixels that the zone touches |
| `min_center_x`, `min_center_y`, `max_center_x`, `max_center_y` | Raster-CRS center coordinates of the touched pixel achieving `min` or `max` (ties broken deterministically by smallest `(row, col)`, including on rotated grids) |
| `median`, `p0` to `p100` | The smallest value for which this share of the area is not above it, as `numpy.quantile(values, p, weights=covered, method="inverted_cdf")`. It is always the value of a pixel. `p99.9` works too, and so do `percentile_90` and `quantile(0.9)`. |
| `std`, `var` | Standard deviation and variance of the population |
| `cv` | `std` divided by `mean` |
| `majority`, `minority` | The value that covers the most pixels, and the one that covers the fewest. If several cover as many, the lowest value. |
| `variety` | Number of distinct values |

Rasters of classes, such as land cover, have statistics with a column for each distinct
value, such as `class_area_40`:

| Name | Meaning |
|---|---|
| `class_area` | Area of the class on the ground, in square meters |
| `class_count` | Area of the class, in pixels |
| `frac` | Share of `count` that the class has, from 0 to 1 |

A statistic that does not exist, such as the mean of a zone without data, is NaN. The
default statistics are `count`, `min`, `max` and `mean`.

### Weights

`weights` is the number of a band that holds a weight for each pixel, `"area"` for the area
of each pixel [on the ground](#areas-on-the-ground), or **another aligned raster** (file path,
URL, `Source`, rasterio dataset, `xarray.DataArray`, or NumPy array sharing the value raster's
CRS and pixel resolution/orientation, with optional integer pixel origin shift; select its band
with `weights_band`, counted from 1). It adds these statistics:

| Name | Meaning |
|---|---|
| `weights` | Sum of the weights, each times the covered part of its pixel |
| `weighted_sum`, `weighted_mean` | Sum of the values, each times its weight, and that sum divided by `weights` |
| `weighted_median`, `weighted_p0` to `weighted_p100` | As `median` and `p0` to `p100`, by weight |
| `weighted_std`, `weighted_var` | Standard deviation and variance, by weight |
| `weighted_cv`, `weighted_coefficient_of_variation` | `weighted_std` divided by `weighted_mean` |
| `weighted_majority`, `weighted_minority` | The value whose pixels weigh the most together, and the one whose pixels weigh the least |
| `weighted_frac` | Share of the weight that each distinct value has, in one column for each value |
| `class_weight` | Sum of `fraction * weight` for each distinct class value, in one column per class |

They leave out pixels that miss a value or a weight, and those with a weight of 0 or less.

### Areas on the ground

Hardly any raster has pixels of the same size on the ground. In degrees, a pixel at 60° N
covers half as much as one at the equator, and in Web Mercator a quarter. A plain
mean counts both the same, so that the mean of a large zone is off: if the temperature
falls from 30° at the equator to −20° at the poles with the square of the sine of the
latitude, the plain mean of all pixels of a raster in degrees is 5.0°, although the mean
of the Earth is 13.3°.

```python
# The mean temperature of each country, with each pixel weighted by its area
zonal_stats("countries.gpkg", "temperature.tif", ["weighted_mean"], weights="area")

# Square meters of each kind of land cover
zonal_stats("counties.gpkg", "land_cover.tif", ["area", "class_area"])
```

This works in every coordinate system that is tied to the Earth or another planet: in
degrees, on any map, and with a turned grid. Skarve measures each pixel on the ellipsoid
that the CRS of the raster names, and finds the same area as a geodesic calculation with
PROJ to within one part in a million. An error says so if the raster has no CRS. A
NumPy array needs `raster_crs`.

- A pixel that lies partly in a zone counts with the covered part of its area. Where the
  scale changes within a pixel, this is not exact: the area of a country is off by up to
  1 part in 10,000 in a raster with pixels of 0.25°, and by 1 part in 750,000 with pixels
  of 0.05°.
- Some coordinate systems use a sphere, such as the sinusoidal grid of MODIS. Areas are then
  those on the sphere, on which the same land is up to 0.45 % larger near the equator and up
  to 0.9 % smaller near the poles.
- Pixels beyond the edge of a map of the world, or beyond a pole, have an area of 0.

## Results

`output` chooses the form of the result, or a destination file path to write directly:

| `output` | Result | Missing values |
|---|---|---|
| `"pandas"` | DataFrame with the index of the zones | NaN |
| `"geopandas"` | GeoDataFrame with the zones as its geometry | NaN |
| `"polars"` | DataFrame | null |
| `"arrow"` | `pyarrow.Table` | null |
| `"numpy"` | Dictionary of arrays | NaN |
| `"records"` | List of dictionaries. Needs no other package. | `None` |
| `"geojson"` | GeoJSON `FeatureCollection` dictionary with geometries and properties | `None` |
| `Path` / filename | Writes directly to `.csv`, `.parquet`, `.geoparquet`, `.geojson`, `.gpkg`, `.fgb`, or `.shp` and returns the path | format native |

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

## Several processes

One call uses all cores, or as many as `threads` says, so there is usually no need for `multiprocessing`. If your program uses it anyway, `threads=1` keeps the processes from competing for the cores.

Processes may be forked, as `multiprocessing` does on Linux up to Python 3.13, also after the first process has used Skarve. They can go on with a raster that it had opened. Only fork while no other thread runs a query: a lock that this thread holds at that moment would never be released in the new process. Python 3.12 and later warn about this for all programs with threads.

## Coming from another library

| | rasterstats | exactextract | `skarve.zonal_stats` |
|---|---|---|---|
| Call | `zonal_stats(zones, raster, stats=…)` | `exact_extract(raster, zones, ops)` | `zonal_stats(zones, raster, stats)` |
| Pixels on the outline | in or out, by their center or `all_touched` | by the covered part | by the covered part |
| `count` | number of pixels | covered area in pixels | covered area in pixels; `pixels` is the number |
| Median, percentiles | between two values if needed | between two values if needed | always the value of a pixel |
| `std` | population | population | population |
| Majority, if tied | lowest value | highest value | lowest value |
| Area on the ground | no | on a sphere, for rasters in degrees: `coverage_weight=area_spherical_m2` | on the ellipsoid, for any CRS: `area`, `class_area`, `weights="area"` |
| Zones in another CRS | not checked | warning | error, or moved with `reproject=True` |
| Default result | list of dictionaries | list of GeoJSON features | pandas DataFrame |

Statistics keep the names that these libraries use: `percentile_90`, `stdev`,
`variance`, `coefficient_of_variation`, `quantile(q=0.9)` and others work as well.

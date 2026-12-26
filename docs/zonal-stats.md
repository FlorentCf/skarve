# Statistics of many zones

`zonal_stats` measures the pixels in every zone with one call:

```python
from skarve import zonal_stats

table = zonal_stats("counties.gpkg", "elevation.tif", ["mean", "max", "p90"], include="name")
```

```text
      name        mean    max    p90
0  Ardenne  412.306817  694.0  563.0
1  Condroz  248.119402  352.0  301.0
```

The result has one row for each zone, in the order of the zones. A pixel that lies
partly in a zone counts with exactly the part that does.

The default table needs pandas. Add `output="records"` for a list of dictionaries
or `output="result.csv"` for a file. Both outputs work with just Skarve installed.

The raster can be much larger than memory. By default Skarve uses all cores,
reads blocks in groups and shares them across zones. Exact [medians and other
quantiles](NUMERICS.md#quantiles) can need another pass over some blocks.
Neither the number of threads nor the other zones change a digit of a result.

The same call exists [on the command line](cli.md#statistics-of-zones), in
[Node.js](node.md#statistics-of-many-zones) and in [Rust](rust.md#statistics-of-many-zones), with the
same names, results and messages.

## Zones

`zones` can be

- a GeoDataFrame or GeoSeries,
- the path or address of a [vector file](#files-with-zones), such as a GeoPackage, Shapefile,
  FlatGeobuf, GeoJSON or GeoParquet file, with `layer` if the file has several layers,
- a list of Shapely geometries, GeoJSON geometries, WKB or WKT, or a single one,
- a GeoJSON FeatureCollection, or a list of features,
- an Arrow table or array with WKB, or anything that becomes one, such as a frame of
  Polars, DuckDB or pandas with WKB.

See [Polygons](polygons.md) for the outlines that Skarve accepts. A zone whose area is
not clear, for example because its outline crosses itself, is an error. Pass
`invalid="null"` to leave the values of such zones empty, or `invalid="repair"` to
resolve the crossings. A missing geometry gives a row with a count of 0.

### Files with zones

Skarve reads these files itself, on all cores and without any other package:

| Format | Names | Notes |
|---|---|---|
| GeoPackage | `.gpkg` | Also if another program has it open |
| Shapefile | `.shp` | With the `.dbf`, `.prj`, `.cpg` and `.shx` files next to it. If the `.cpg` file is wrong, the variable `SHAPE_ENCODING` can name the encoding of the texts |
| FlatGeobuf | `.fgb` | |
| GeoParquet | `.parquet`, `.geoparquet`, `.pq` | Also other Parquet files with outlines as WKB. Members of nested columns have names such as `names.primary` |
| GeoJSON | `.geojson`, `.json` | One feature in each line if it ends in `.geojsonl`, `.ndjson` or `.jsonl` |
| WKB | `.wkb` | A single zone |

All of them can be in a ZIP file, and GeoJSON and FlatGeobuf files can be compressed with gzip, as in
`zones.geojson.gz`. A file can also be on a server or in a [bucket](sources-and-caching.md#files-in-buckets),
as in `s3://bucket/zones.gpkg`. It is downloaded completely then, except for a Parquet file, of which
Skarve only gets the columns that it needs.

Other formats, such as KML, and outlines with curves need `geopandas`, which
`pip install "skarve-engine[geo]"` installs. With `pyarrow`, columns of Parquet files keep their types,
such as decimal numbers and categories.

## Rasters

`raster` can be

- the path or address of a GeoTIFF, a Zarr array or an [SKV file](skv.md), such as
  `https://example.com/dem.tif` or `s3://bucket/dem.tif`,
- if `rasterio` is installed, the path or address of anything it can open, such as JPEG 2000,
  VRT or GRIB files, or `netcdf:file.nc:variable` for a file with several rasters,
- a [source specification](sources-and-caching.md) as a dictionary,
- a `skarve.Source` that is already open,
- an open rasterio dataset, including a `WarpedVRT` or a `MemoryFile`,
- an xarray DataArray with coordinates, for example from `rioxarray`, or climate and weather
  data by the CF conventions, with rotated poles, satellite grids and coordinates in kilometers,
- a NumPy array together with `transform`, an `Affine` or a GDAL geotransform, and
  `raster_crs` if the zones are in another CRS,
- [many files that together are one raster](#files-side-by-side), as in `"tiles/*.tif"`,
- [several rasters](#several-rasters) in a list or a dictionary, or an `xarray.Dataset`.

Skarve reads GeoTIFF, Zarr and SKV files itself, also if rasterio or rioxarray opened the
file. It asks rasterio, xarray or dask for the blocks of other rasters that touch a zone, one
after the other. So a DataArray does not have to be loaded or computed before, and can be
larger than the memory. A NumPy array is used where it is, without a copy.

From a server, Skarve only downloads the tiles that touch a zone, up to 16 parts at the same time.
[Rasters on a server](sources-and-caching.md#rasters-on-a-server) has the options for logins and
proxies, and says what happens if a connection breaks. [Files in buckets](sources-and-caching.md#files-in-buckets)
says which keys are used for private buckets of Amazon S3, Google Cloud Storage and Azure.

The rows of a raster may go north or south, and the grid may be rotated. A raster can
have up to 65,535 bands. By default all of them are measured, and the columns are named
like `band_2_mean`. Choose some with `bands`, counted from 1.

Pixels with the NoData value of the raster, masked pixels, NaN and infinity count as
missing. Name more missing values with `nodata`. They are compared with the values as
stored in the file, before any scale and offset.

### Files side by side

Large rasters often come as many files, each with a part of the area. A pattern names all of them:

```python
zonal_stats("counties.gpkg", "elevation/*.tif", "mean")
```

`*` stands for any part of a name, `?` for one character, and `**` for any folders. This also works in a
bucket, as in `s3://bucket/elevation/*.tif`. `mosaic` takes a list of files, which can also be on a server:

```python
from skarve import mosaic

zonal_stats("counties.gpkg", mosaic(["north.tif", "south.tif"]), "mean")
```

The result is the same as for one file with all the pixels, and a query is about as fast. Skarve needs
no VRT for this. It looks at the header of each file, 4,096 of them in 0.1 seconds, and then only
reads those that zones touch. There can be up to 65,536 files.

- The pixels of all files have to lie on one grid. An error names the file that does not fit.
- Where files overlap, the first of them counts in which a pixel is not missing. Files that match a
  pattern are sorted by name.
- The files may have different NoData values, types of numbers, scales and blocks, but need the same
  CRS and as many bands.

### Several rasters

Several rasters give one table. Their names begin the columns:

```python
zonal_stats("counties.gpkg", {"height": "dem.tif", "rain": "rain_2024.tif"}, ["mean", "max"])
```

```text
   height_mean  height_max  rain_mean  rain_max
0   412.306817       694.0  871.20144     913.0
```

In a list, a raster has the name of its file, as in `rain_2024_mean`. A list in the list, or a
pattern, stands for files side by side. `bands` can be a dictionary, such as `{"rain": [1, 2]}`.

The rasters may have pixels of different sizes and even different coordinate systems, if `reproject`
is allowed. Skarve reads those with the same pixels together, and finds only once which part of a
pixel a zone covers.

## Coordinate systems

Skarve knows [the coordinate systems](coordinate-systems.md) of EPSG and Esri. Zones and raster
must have the same CRS. If they don't, pass `reproject=True` to move the zones to the CRS of the
raster:

```text
ValueError: the zones are in EPSG:4326, but the raster is in EPSG:32631; pass reproject=True
to move the zones to the CRS of the raster
```

Long edges become curves then, as they should: [Zones in another CRS](polygons.md#zones-in-another-crs)
says what that means, and how it differs from `GeoDataFrame.to_crs`.

Zones without a CRS, such as a list of WKB, are taken to be in the CRS of the raster,
unless you pass `crs`. A raster without a CRS is taken to be in the CRS of the zones,
with a warning, unless you pass `raster_crs`.

A GeoJSON file has longitudes and latitudes (EPSG:4326), as the standard says, or it names another CRS
in a member `crs`: GDAL writes that once for all zones, and PostGIS into each geometry. Pass `crs` for a
file that has other coordinates and does not say so.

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

`weights` says how much each pixel counts: the number of a band of the raster, `"area"` for the area
of each pixel [on the ground](#areas-on-the-ground), or another raster in any of the forms above. For
example, this is the temperature that people live with, and not that of the land:

```python
zonal_stats("counties.gpkg", "temperature.tif", ["weighted_mean", "weights"], weights="population.tif")
```

It adds these statistics:

| Name | Meaning |
|---|---|
| `weights` | Sum of the weights, each times the covered part of its pixel. With numbers of people as weights, those in the zone. |
| `weighted_sum`, `weighted_mean` | Sum of the values, each times its weight, and that sum divided by `weights` |
| `weighted_median`, `weighted_p0` to `weighted_p100` | As `median` and `p0` to `p100`, by weight |
| `weighted_std`, `weighted_var` | Standard deviation and variance, by weight |
| `weighted_cv`, `weighted_coefficient_of_variation` | `weighted_std` divided by `weighted_mean` |
| `weighted_majority`, `weighted_minority` | The value whose pixels weigh the most together, and the one whose pixels weigh the least |
| `weighted_frac` | Share of the weight that each distinct value has, in one column for each value |
| `class_weight` | Sum of the weights of each distinct value, in one column for each, such as the people on each kind of land cover |

They leave out pixels that miss a value or a weight, and those with a weight of 0 or less.

The pixels of a raster with weights may be larger or smaller than those of the values, or begin
elsewhere. Both only have to consist of whole cells of a common finer grid. That is the case for 10 m and
100 m, for 10 m and 15 m with cells of 5 m, and for pixels of the same size that are half a pixel apart.
Where the pixels of one raster lie across those of the other, each part counts with the values of
both. No raster is ever resampled: if there is no such grid, or the coordinate systems differ, an error
says so. Where the raster with the weights ends, pixels have no weight.

`weights_band` chooses the band with the weights, if the other raster has several. `nodata` only holds
for the values.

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
| `"geojson"` | Dictionary with a GeoJSON FeatureCollection, with the zones as geometry | `None` |
| a path | Writes a file and returns its path | empty |

The end of the path says what is written:

| Ending | File |
|---|---|
| `.csv` | Text with a line for each zone |
| `.json` | A list of objects |
| `.jsonl`, `.ndjson` | An object in each line |
| `.parquet` | Parquet, which needs `pyarrow` |
| `.geojson` | GeoJSON with the zones |
| `.geoparquet`, `.gpkg`, `.fgb`, `.shp` | GeoParquet, GeoPackage, FlatGeobuf or Shapefile with the zones, which need `geopandas` |

`include` puts columns of the zones before the statistics: one name, several names, or
`True` for all.

Skarve warns if something is probably not meant that way, for example if no zone touches the raster, or
if a raster does not say its CRS.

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

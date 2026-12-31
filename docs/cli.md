# CLI

The packages for Python and Node.js and `cargo install skarve` [install](INSTALL.md) the command `skarve`.
It does the same everywhere, because it is a part of the library. Builds with `cargo` also have it by
its older name, `raster-engine`.

## Statistics of zones

`zonal-stats` measures the pixels in every zone of a file, and writes a table:

```sh
skarve zonal-stats counties.geojson elevation.tif --stats mean,max --include name
```

```text
name,mean,max
Ardenne,412.306817,694
Condroz,248.119402,352
```

It does the same as [`zonal_stats` in Python](zonal-stats.md), with the same statistics, checks and
warnings. `skarve zonal-stats --help` lists all options. Some examples:

```sh
# Files side by side are one raster. The quotes keep the shell from replacing the pattern.
skarve zonal-stats counties.geojson 'elevation/*.tif' --output heights.csv

# Several rasters in one table, with columns such as height_mean and rain_mean
skarve zonal-stats counties.gpkg dem.tif rain_2024.tif --names height,rain

# The temperature that people live with, and the number of people
skarve zonal-stats counties.shp temperature.tif --weights population.tif --stats weighted_mean,weights

# Files in private buckets, with a login of the program `aws`
AWS_PROFILE=work skarve zonal-stats s3://zones/counties.gpkg 's3://rasters/elevation/*.tif'

# Zones from another program, as GeoJSON with longitudes and latitudes
jq '.features[0]' counties.geojson | skarve zonal-stats - elevation.tif --reproject --format json
```

- **Zones** are the path or address of a GeoPackage, Shapefile, FlatGeobuf, GeoParquet, GeoJSON or WKB
  file, or of a ZIP file with one of these. See [Files with zones](zonal-stats.md#files-with-zones).
  `--layer` chooses one of several layers. Builds with GDAL also read all other vector formats of GDAL.
  Without it, `ogr2ogr zones.gpkg counties.kml` converts them.
- **Rasters** are paths or addresses of GeoTIFF, Zarr or SKV files, or
  [source specifications](sources-and-caching.md) such as `@SPEC.json`. Bands are counted from 1 in this
  command, and from 0 in the others.
- **The table** goes to the standard output as CSV, or as `--format` says: `csv`, `json`, `jsonl` or
  `geojson`. `--output` writes a file, whose name also decides the format. Missing values are empty in
  CSV and `null` in the other formats.
- **Coordinate systems** have to match, unless `--reproject` allows to move the zones. GeoJSON has
  longitudes and latitudes, but many files hold other coordinates: `--crs` says which, if the file
  itself does not.

Warnings and errors go to the standard error. If there is an error, the command ends with a status other
than 0.

## Other commands

```sh
skarve --version
skarve carve example-data/original.tif example-data/polygon.json \
  --crs EPSG:3857 --bands 0 --metrics sum,support,mean,min,max,count
skarve cleave job.json --max-rows 2
skarve backends
skarve compile example-data/original.tif --output example-data/snapshot.skv \
  --chunk-edge 64 --codec deflate --predictor none
skarve verify-skv example-data/snapshot.skv
```

`carve` accepts GeoJSON `.json`/`.geojson` files or raw binary WKB `.wkb`
files. CRS mismatches fail closed by default; pass `--reproject` alongside an
explicit `--crs` to opt into reprojecting the polygon into the raster's CRS.

`job.json` uses the [batch job schema](batch.md); `metrics` and the compatibility
`options: {statistics: [...]}` spelling are alternatives. Commands emit JSON envelopes;
check `ok`, then inspect `result`. Batch output is one envelope per line, with
completion at `result.complete`. Consume each page before accepting the next.
An error is not a partial successful scientific result.

`skarve --help` and subcommand help describe the flags available in the installed
build. [Generated workflows](getting-started.md) require no private credentials.
Backend policy names and cooperative execution limits are common to all callers;
see [Backends](backends.md).

Optional selection uses `--backend exactextract`,
`--numerical-policy exactextract_fractional_v030` or an explicit comma-separated
`--accepted-policies` list. `--execution-envelope embedded_cooperative` states the
execution requirement; `--backend-options` takes a JSON object. For example:

```sh
skarve carve example-data/original.tif example-data/polygon.json \
  --crs EPSG:3857 --bands 0 --metrics sum,support,mean,min,max \
  --backend exactextract --numerical-policy exactextract_fractional_v030
```

`infuse`, `carve`, `ward` and `cleave` have compatibility names `inspect`,
`measure`, `prepare` and `batch`. A one-shot CLI process cannot retain a source
handle after exit; use the Python/Node session for retained operations.

`compile` creates an experimental self-contained SKV; its output must be new.
The original source is unnecessary when serving the snapshot. See [SKV](skv.md)
for optional encoding, summaries, supported raw types and resource limits.

An explicit `--numerical-policy exactextract_rasterio_v030` selects the bounded
[unscaled Rasterio input contract](exactextract-rasterio.md) for the optional
backend. The omitted-policy default remains `exactextract_fractional_v030`.

## GeoParquet 2.0 & Standalone Vector Extraction (`--features geoparquet`)

Prebuilt zero-GDAL packages (and source builds with `--features geoparquet`)
directly inspect, query, and process local or HTTP-range GeoParquet 2.0 and 1.x
files without intermediate JSON:

```sh
skarve inspect-geoparquet zones.parquet
skarve cleave population.tif zones.parquet \
  --id municipality_id \
  --passthrough municipality_id,region \
  --stats sum,mean,min,max,count \
  --include-geometry \
  --output enriched.parquet
skarve query-geoparquet buildings.parquet \
  --bbox 4.36,50.71,4.41,50.75 \
  --columns id,class,height \
  --output brussels_subset.parquet
```

`--strategy auto` uses budget-aware planning to select `shared_scan` when active
zones safely fit in `--working-bytes` / `--geometry-bytes` or bounded `streaming`
with `TileCache` reuse otherwise. `--strategy hybrid_spatial` is **experimental**
and never selected automatically. See [GeoParquet Examples](geoparquet-examples.md).

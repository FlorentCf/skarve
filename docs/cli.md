# CLI

The installed `skarve` command uses the same native session/source contracts as
Python and Node. `raster-engine` is the native executable compatibility name.

## Whole-file zonal statistics (`zonal-stats` / `zonal`)

Compute statistics of any number of zones across one or more rasters in one command:

```sh
skarve zonal-stats counties.geojson elevation.tif \
  --stats count,min,max,mean,p90 --include name --reproject

# Stack aligned or mixed-grid rasters, weight by an external raster, write GeoJSON
skarve zonal zones.gpkg temp.tif precip.tif \
  --weights pop.tif --weights-band 1 \
  --stats weighted_mean,weighted_cv --include all \
  --output results.geojson
```

- **Zones**: `.geojson`/`.json`, `.geojsonl`/`.ndjson`, and `.wkb` in every build (including
  standalone zero-GDAL CLI archives), plus `.gpkg`, `.shp`, `.fgb`, and `.parquet` via GDAL/OGR
  when built with `--features gdal` (use `--layer` to select a layer).
- **Rasters**: one or more local/HTTPS GeoTIFF/COG/Zarr/SKV paths or `@SPEC.json` files. Multiple
  aligned rasters automatically run in one parallel `StackSource` pass; mixed grids fall back to
  grouped passes and merge columns prefixed by file stem. Band indices in `zonal-stats` are 1-based.
- **Weights**: `--weights <band>`, `--weights area` (ellipsoidal ground area), or
  `--weights <raster>` (with optional `--weights-band` and `--weights-crs`).
- **Output**: CSV to stdout by default, or `--format csv|json|jsonl|geojson` and `-o/--output FILE`
  (extension auto-detected for `.csv`, `.json`, `.jsonl`, `.geojson`).
- **CRS contract**: fails closed on CRS mismatch unless `--reproject` is explicitly passed.

## Session, single-polygon & SKV commands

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

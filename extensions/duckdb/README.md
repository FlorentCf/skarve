# Optional DuckDB Loadable Extension for Skarve (`skarve.duckdb_extension`)

> **Version:** `v0.1.0` (powered by Skarve `v0.6.0`), targeting DuckDB's stable C Extension API (`v1.5.6`, loadable in **DuckDB 1.5.6 and 2.0.x**).
> Skarve's core crate (`Cargo.toml`) remains **100% DuckDB-free** — this extension lives as an isolated sub-crate under `extensions/duckdb/` with **zero GDAL, zero PROJ, zero GEOS, zero C++, zero CMake, and zero GPL/LGPL dependencies**.

---

## Highlights

- **29 SQL functions** (17 vectorized scalar functions/sets + 12 table functions) and **6 DuckDB `SET skarve_*` session settings** covering the full Skarve engine directly inside SQL.
- **Native DuckDB 2.0 `GEOMETRY('<CRS>')` first-class support** — works **with or without `LOAD spatial`**, automatically inspects column-level CRS metadata via `duckdb_geometry_type_get_crs`, fails closed on CRS mismatch unless explicitly opted in, and rejects conflicting CRS overrides.
- **Exact fractional pixel coverage & exact numerics** — identical `i128` / Knuth TwoSum sums, compensated central moments, and IEEE-754 interval-certified exact quantiles/medians as Skarve core.
- **Zero-copy vectorized batching + warm reader pooling** — processes up to 2,048 polygons or points per DuckDB `DataChunk` directly into Skarve's Rust engine with reusable WKB scratch buffers and LRU-pooled immutable-verified `WindowSource` + `TileCache` handles.
- **Measured Pure-SQL Performance (Linux x86_64, DuckDB 2.0.1):** **29.06 ms median** (`min 27.24 ms`, `max 29.80 ms`) for **10,000 polygons** over a tiled DEFLATE `1000 × 1000` Float32 GeoTIFF via `SELECT unnest(skarve_zonal(geom, ...))` — **2.28× faster than GeoPandas** (66.25 ms) with zero Python glue.
- **Standalone 26.5 MiB binary** linking only standard C runtime libraries (`libc`, `libm`, `libgcc_s` on Linux).

---

## SQL Quickstart

```sql
-- Start DuckDB with unsigned local extensions enabled (e.g. `duckdb -unsigned`)
LOAD 'skarve.duckdb_extension';

-- 1. Inspect any local or remote GeoTIFF, BigTIFF, COG, SKV, or Zarr raster
SELECT band, width, height, crs, scalar_type, nodata
FROM skarve_raster_info('elevation.tif');

-- 2. Vectorized exact fractional coverage directly on DuckDB 2.0 native GEOMETRY columns
--    Works WITH or WITHOUT `LOAD spatial`!
SELECT
    id,
    name,
    unnest(skarve_zonal(geom, 'elevation.tif')),
    skarve_median(geom, 'elevation.tif') AS elev_median
FROM my_zones;

-- 3. Arbitrary statistics as a native MAP(VARCHAR, DOUBLE) or multi-band MAP(BIGINT, DOUBLE)
SELECT
    id,
    skarve_zonal_map(geom, 'landcover.tif', 'mean,median,p90,std,variety') AS stats_map,
    skarve_zonal_bands(geom, 'sentinel_12band.tif', 'mean', '2,3,4,8') AS spectral_means
FROM my_zones;

-- 4. Vectorized tile-grouped point-on-raster sampling
SELECT sensor_id, skarve_sample(pt, 'elevation.tif') AS elev
FROM sensors;

-- 5. Multi-core zonal stats from GeoParquet / GeoPackage / Shapefile / FlatGeobuf / GeoJSON
SELECT zone_index, name, count, mean, max, median, geometry
FROM skarve_zonal_stats(
    'counties.parquet',
    's3://bucket/elevation.tif',
    stats := 'count,mean,max,median',
    include := 'name',
    geometries := true
);

-- 6. Compile a lossless SKV snapshot & persistent SKZP v2 zone plan directly in SQL
SELECT * FROM skarve_compile_skv('population.tif', 'population.skv');
SELECT * FROM skarve_prepare_zones('counties.parquet', 'population.skv', 'counties.skzp', include := 'id,name');
SELECT id, name, sum AS total_pop FROM skarve_apply_plan('counties.skzp', 'population.skv', stats := 'sum');

-- 7. Standalone GeoParquet 2.0 spatial query piped directly into raster zonal stats
SELECT id, skarve_mean(geometry, 'elevation.tif') AS mean_elev
FROM skarve_query_geoparquet(
    'buildings.parquet',
    polygon := 'POLYGON ((480000 6590000, 485000 6590000, 485000 6595000, 480000 6595000, 480000 6590000))'
);
```

---

## Complete Function Reference (29 SQL Functions)

### A. Vectorized Zonal Statistics Scalars (11 Functions)

All zonal scalars accept DuckDB native `GEOMETRY` (including `GEOMETRY('<CRS>')`) or ISO WKB `BLOB` as argument 1, propagate SQL `NULL` cleanly, auto-detect column CRS, and share pooled warm `WindowSource` + `TileCache` handles across `DataChunk`s.

| Function | Signature | Return Type | Description |
|---|---|---|---|
| `skarve_zonal` | `(geom, raster [, reproject [, crs [, band]]])` | `STRUCT(count DOUBLE, coverage DOUBLE, sum DOUBLE, mean DOUBLE, min DOUBLE, max DOUBLE)` | Fast 6-stat exact fractional-coverage summary. |
| `skarve_zonal_map` | `(geom, raster, stats [, reproject [, crs [, band]]])` | `MAP(VARCHAR, DOUBLE)` | Arbitrary comma-separated Skarve statistics (`median`, `p90`, `std`, `variance`, `majority`, `variety`, `weighted_mean`, etc.). |
| `skarve_zonal_bands` | `(geom, raster, stat [, bands [, reproject [, crs]]])` | `MAP(BIGINT, DOUBLE)` | One statistic across all bands (default) or a 1-based CSV band subset (`'2,3,4,8'`). |
| `skarve_zonal_json` | `(geom, raster, stats [, reproject [, crs [, band]]])` | `VARCHAR` | Arbitrary Skarve statistics serialized as a JSON object per row. |
| `skarve_stat` | `(geom, raster, stat [, reproject [, crs [, band]]])` | `DOUBLE` | Single arbitrary statistic (e.g. `'p95'`, `'std'`, `'variety'`, `'majority'`). |
| `skarve_sum` | `(geom, raster [, reproject [, crs [, band]]])` | `DOUBLE` | Fractional-coverage weighted sum shorthand. |
| `skarve_mean` | `(geom, raster [, reproject [, crs [, band]]])` | `DOUBLE` | Exact area-fraction mean shorthand. |
| `skarve_min` | `(geom, raster [, reproject [, crs [, band]]])` | `DOUBLE` | Minimum valid pixel value touching the zone. |
| `skarve_max` | `(geom, raster [, reproject [, crs [, band]]])` | `DOUBLE` | Maximum valid pixel value touching the zone. |
| `skarve_count` | `(geom, raster [, reproject [, crs [, band]]])` | `DOUBLE` | Fractional valid pixel count. |
| `skarve_median` | `(geom, raster [, reproject [, crs [, band]]])` | `DOUBLE` | Exact IEEE-754 interval-certified inverted-CDF median. |

### B. Vectorized Point-on-Raster Sampling Scalars (2 Functions)

Groups input points by `256 × 256` pixel tile so all points in the same tile trigger a single bounded window read; applies exact NoData/mask/scale/offset normalization and fails closed on unmasked `NaN`/`±Inf`.

| Function | Signature | Return Type | Description |
|---|---|---|---|
| `skarve_sample` | `(point, raster [, reproject [, crs [, band]]])` | `DOUBLE` | Sample a single raster band at a `POINT` (`GEOMETRY` or WKB `BLOB`). Returns `NULL` for NoData or out-of-bounds points. |
| `skarve_sample_bands` | `(point, raster [, bands [, reproject [, crs]]])` | `MAP(BIGINT, DOUBLE)` | Sample all bands (or a 1-based CSV subset) at a `POINT`. |

### C. Utility, CRS & Cache Scalars (4 Functions)

| Function | Signature | Return Type | Description |
|---|---|---|---|
| `skarve_version` | `()` | `VARCHAR` | Returns Skarve engine, extension, C API version, and zero-GDAL build tag. |
| `skarve_crs_equal` | `(crs_a, crs_b)` | `BOOLEAN` | Pure-Rust CRS equivalence check (e.g. `EPSG:4326` vs `OGC:CRS84`, WKT2, PROJJSON). |
| `skarve_crs_normalize` | `(crs)` | `VARCHAR` | Pure-Rust CRS canonical normalization (no GDAL/PROJ required). |
| `skarve_cache_clear` | `()` | `BIGINT` | Evicts all pooled raster readers and returns the count evicted. |

### D. Inspection, Pixel & Diagnostics Table Functions (4 Functions)

| Function | Signature & Named Parameters | Description |
|---|---|---|
| `skarve_raster_info` | `(raster)` | Per-band grid metadata (`band`, `width`, `height`, `band_count`, `crs`, `pixel_width`, `pixel_height`, `min_x`, `min_y`, `max_x`, `max_y`, `scalar_type`, `nodata`, `scale`, `offset`, `unit`, `description`). |
| `skarve_read_pixels` | `(raster [, band, min_x, min_y, max_x, max_y, skip_nodata, max_pixels])` | Reads raster pixels (`row`, `col`, `x`, `y`, `value`, `valid`) in bounded stripes with a default `max_pixels := 2_000_000` OOM safety cap. |
| `skarve_stats_list` | `()` | Self-documenting catalog of every supported Skarve statistic, category, and description. |
| `skarve_cache_info` | `()` | Live inspection of pooled reader handles (`raster`, `cached_handles`, `hits`, `misses`). |

### E. Multi-Core Zonal Stats & Persistent `SKZP` v2 Plan Table Functions (3 Functions)

| Function | Signature & Named Parameters | Description |
|---|---|---|
| `skarve_zonal_stats` | `(zones, raster [, stats, bands, include, layer, crs, raster_crs, reproject, nodata, weights, invalid, threads, names, geometries])` | Bounded-memory multi-core zonal stats across vector files (GeoParquet 2.0/1.x, GeoPackage, Shapefile, FlatGeobuf, GeoJSON) and single rasters, glob mosaics, or JSON arrays of rasters (`'["a.tif", "b.tif"]'`). Set `geometries := true` to emit a native DuckDB `GEOMETRY` column. |
| `skarve_prepare_zones` | `(zones, raster, output_plan [, include, layer, crs, reproject, invalid, threads])` | Compiles zones into a BLAKE3-checksummed `SKZP` v2 coverage stencil file with lossless 64-bit integer feature ID preservation. |
| `skarve_apply_plan` | `(plan, raster [, stats, bands, weights, nodata, raster_crs, names, threads, max_bytes])` | Applies a saved `SKZP` v2 plan to any aligned raster or multi-raster JSON list without re-rasterizing polygons. |

### F. Lossless `SKV` Snapshots & 0-RTT Remote `SKHD` Header Table Functions (3 Functions)

| Function | Signature & Named Parameters | Description |
|---|---|---|
| `skarve_compile_skv` | `(source, output [, chunk_edge, band_group, payload_layout, codec, predictor, compression_level, summaries])` | Compiles a raster into a lossless, checksummed SKV v0 hierarchical snapshot (never overwrites existing output). |
| `skarve_verify_skv` | `(path)` | Verifies BLAKE3 integrity, format version, dimensions, and summary levels of an SKV file. |
| `skarve_export_header` | `(source, output [, include_directory])` | Exports a credential-free, checksummed `SKHD` v1 header cache for 0-RTT cold opens of remote COG/SKV files. Passing an existing directory as `output` auto-names `<dir>/skarve_<hash>.skhd` matching `SET skarve_header_cache_dir`. |

### G. Standalone GeoParquet 2.0 / 1.x Vector Engine Table Functions (2 Functions)

| Function | Signature & Named Parameters | Description |
|---|---|---|
| `skarve_geoparquet_info` | `(source)` | Inspects GeoParquet metadata (`geoparquet_version`, `native_geometry`, `geometry_column`, `crs`, `edges`, `total_rows`, `row_groups`, `has_bbox`, `bbox_*`, `columns`). |
| `skarve_query_geoparquet` | `(source [, geometry_column, columns, include_geometry, bbox, polygon, crs, filter_crs, reproject_filter, output, limit, prune_row_groups, prune_pages])` | Row-group + Page-Index pruned spatial query (exact `bbox` and WKT/GeoJSON `polygon` intersection) returning native DuckDB `GEOMETRY` columns directly, or writing a spec-conformant GeoParquet 2.0 file via `output := '...'`. |

---

## Session Configuration Options (`SET skarve_*`)

All 6 settings are registered via DuckDB's official `duckdb_config_option` API and discoverable via `SELECT * FROM duckdb_settings() WHERE name LIKE 'skarve_%'`:

| Setting | Type | Default | Behavior |
|---|---|---|---|
| `skarve_threads` | `BIGINT` | `0` (auto) | Default thread budget for multi-core table functions (`skarve_zonal_stats`, `skarve_prepare_zones`, `skarve_apply_plan`). `0` uses all available cores. |
| `skarve_reproject` | `BOOLEAN` | `false` | Session default for explicit CRS reprojection. Fails closed on CRS mismatch when `false`. |
| `skarve_invalid` | `VARCHAR` | `'error'` | Invalid-polygon policy: `'error'` (fail closed), `'null'` (emit `NULL`), or `'repair'` (exact self-intersection repair). |
| `skarve_cache_readers` | `BOOLEAN` | `true` | Enable/disable bounded LRU reader + `TileCache` pooling across interactive scalar queries. Every cached checkout verifies source immutability (`mtime`/size/fingerprint or strong `ETag`) before serving data. |
| `skarve_header_cache_dir` | `VARCHAR` | `''` (off) | Local directory containing exported `skarve_<hash>.skhd` files for 0-RTT cold opening of remote HTTP/HTTPS/S3/GCS/Azure/R2 COGs & SKVs. |
| `skarve_allow_http` | `BOOLEAN` | `false` | Allow cleartext `http://` URLs (e.g. local MinIO / intranet servers). `https://`, `s3://`, `gs://`, and `az://` are always permitted. |

---

## Architectural Guarantees

- **Zero DuckDB dependency in Skarve core**: `extensions/duckdb/Cargo.toml` defines an isolated `[workspace]` linking `skarve` with `--no-default-features --features fast-codecs,geoparquet` (zero GDAL/PROJ/GEOS, zero GPL/LGPL).
- **Zero side effects on `DESCRIBE` / `EXPLAIN` / double-bind**: All fixed-schema and file-writing table functions (`skarve_compile_skv`, `skarve_verify_skv`, `skarve_export_header`, `skarve_prepare_zones`, `skarve_read_pixels`, `skarve_raster_info`, `skarve_geoparquet_info`, `skarve_stats_list`, `skarve_cache_info`, and `skarve_query_geoparquet(..., output := ...)`) declare their output schema in `bind()` and execute strictly once inside `init()`.
- **No DuckDB × Skarve thread oversubscription**:
  - Table functions run `max_threads = 1` in DuckDB while Skarve's bounded Rayon pool parallelizes raster decoding across cores.
  - Vectorized scalar functions run `threads = 1` inside each DuckDB worker thread's `LocalState`, so `N` DuckDB threads use exactly `N` cores with zero nested thread pools.
- **Immutable reader-pool safety**: Every pooled `Skarve` / `Handle` checkout runs Skarve's `verify_immutable()` check before reuse; mutated local files or invalidated remote `ETag`s are immediately quarantined and reopened fresh.
- **Strict CRS & NoData semantics**: Auto-reads `GEOMETRY('<CRS>')`, fails closed on CRS mismatch or conflicting explicit CRS arguments, never propagates silent `NaN` in zonal aggregations, and fails closed on unmasked `NaN`/`±Inf` in `skarve_sample` and `skarve_read_pixels`.
- **Stable C Extension API (`v1.5.6`)**: Built against MIT-licensed DuckDB `v1.5.6` headers (`vendor/duckdb/`) with `--abi-type C_STRUCT --duckdb-version v1.5.6`, so one binary loads cleanly into both DuckDB `v1.5.6` and DuckDB `v2.0.x`.

---

## Build, Package & Test Locally

```sh
# Using Make (from extensions/duckdb/):
make -C extensions/duckdb test

# Or step by step from the repository root:
# 1. Compile the extension shared library (zero GDAL, zero C++, zero CMake)
cargo build --release --manifest-path extensions/duckdb/Cargo.toml

# 2. Strip local symbols & append the official DuckDB C_STRUCT v1.5.6 metadata footer
python3 extensions/duckdb/scripts/package_extension.py \
  --library extensions/duckdb/target/release/libskarve_duckdb.so \
  --output /tmp/skarve.duckdb_extension

# 3. Run the 19-test live DuckDB integration & oracle parity suite
SKARVE_DUCKDB_EXTENSION=/tmp/skarve.duckdb_extension \
  python3 -m pytest -v extensions/duckdb/tests/test_extension.py
```

On macOS replace `libskarve_duckdb.so` with `libskarve_duckdb.dylib`; on Windows replace with `skarve_duckdb.dll`.

---

## DuckDB Community Extensions Readiness

[`description.yml`](description.yml) and [`Makefile`](Makefile) prepare this extension for future submission to [`duckdb/community-extensions`](https://github.com/duckdb/community-extensions), after which users will be able to run:

```sql
INSTALL skarve FROM community;
LOAD skarve;
```

Until published to the Community Extensions repository, download the platform `.duckdb_extension` binary from CI artifacts (or build locally) and load it with `duckdb -unsigned` / `allow_unsigned_extensions = true`.

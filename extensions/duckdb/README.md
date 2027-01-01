# Optional DuckDB Loadable Extension for Skarve (`skarve.duckdb_extension`)

> **Status:** Experimental `v0.1.0` prototype targeting DuckDB's stable C Extension API (`v1.5.6`, compatible with **DuckDB 1.5.6 and 2.0.x**).
> Skarve's core crate (`Cargo.toml`) remains **100% DuckDB-free**; this extension lives as an isolated sub-crate under `extensions/duckdb/` with zero C++, zero CMake, and zero GDAL dependencies.

---

## SQL Quickstart

```sql
-- Start DuckDB with unsigned local extensions enabled (e.g. `duckdb -unsigned`)
LOAD 'skarve.duckdb_extension';

-- 1. Inspect any local or remote GeoTIFF, COG, SKV, or Zarr raster
SELECT band, width, height, crs, scalar_type, nodata
FROM skarve_raster_info('elevation.tif');

-- 2. Full multi-core shared-scan zonal stats from GeoParquet / GeoPackage / GeoJSON / Shapefile
SELECT zone_index, name, count, mean, max, median
FROM skarve_zonal_stats(
    'counties.parquet',
    's3://bucket/elevation.tif',
    stats := 'count,mean,max,median',
    include := 'name'
);

-- 3. Vectorized exact fractional coverage directly on DuckDB 2.0 native GEOMETRY columns
--    Works WITH or WITHOUT `LOAD spatial`!
SELECT
    id,
    name,
    unnest(skarve_zonal(geom, 'elevation.tif'))
FROM my_zones;

-- 4. Automatic CRS detection from GEOMETRY('OGC:CRS84') with explicit opt-in reprojection
SELECT
    id,
    unnest(skarve_zonal(geom, 'elevation_3857.tif', true))
FROM zones_crs84;

-- 5. Arbitrary Skarve statistics (exact median, quantiles, std, majority, ...) as JSON
SELECT
    id,
    skarve_zonal_json(geom, 'elevation.tif', 'median,p90,std,variety') AS stats_json
FROM my_zones;
```

---

## Registered SQL Functions

| Function | Kind | Description |
|---|---|---|
| `skarve_version()` | Scalar | Returns Skarve engine & extension version + target C API version. |
| `skarve_raster_info(raster)` | Table | Inspects dimensions, CRS, affine bounds, pixel size, and per-band metadata (`scalar_type`, `nodata`, `scale`, `offset`, `unit`, `description`). |
| `skarve_zonal_stats(zones, raster, ...)` | Table | Runs Skarve's bounded-memory multi-core `ZonalStats` over vector files (GeoParquet 2.0/1.x, GeoPackage, Shapefile, FlatGeobuf, GeoJSON) and rasters (GeoTIFF/COG, SKV, Zarr, glob mosaics, HTTP/S3/GCS/Azure/R2). Named options: `stats`, `bands` (1-based CSV), `include` (CSV or `'*'`), `crs`, `raster_crs`, `reproject`, `nodata`, `weights`, `invalid`, `threads`. |
| `skarve_zonal(geom, raster [, reproject [, crs [, band]]])` | Vectorized Scalar | Evaluates exact fractional coverage on any DuckDB `GEOMETRY` (including `GEOMETRY('<CRS>')`) or WKB `BLOB` column, returning `STRUCT(count DOUBLE, coverage DOUBLE, sum DOUBLE, mean DOUBLE, min DOUBLE, max DOUBLE)`. Opens the raster once per DuckDB worker thread and batches up to 2,048 rows per shared-tile scan. |
| `skarve_zonal_json(geom, raster, stats [, reproject [, crs [, band]]])` | Vectorized Scalar | Same vectorized batch engine + per-thread reader/cache reuse as `skarve_zonal`, returning any requested Skarve statistics (`median`, `p90`, `std`, `majority`, `variety`, etc.) as a JSON string per row. |

---

## Architectural Guarantees

- **Zero DuckDB dependency in Skarve core**: `extensions/duckdb/Cargo.toml` defines its own `[workspace]` linking `skarve` with `--no-default-features --features fast-codecs,geoparquet` (100% permissive licenses, zero GDAL/PROJ/GEOS).
- **No DuckDB × Skarve thread oversubscription**:
  - `skarve_zonal_stats` runs a single-threaded DuckDB scan (`max_threads = 1`) while Skarve's own bounded Rayon pool parallelizes tile decoding across cores.
  - `skarve_zonal` / `skarve_zonal_json` run `threads = 1` inside each DuckDB worker thread's persistent `LocalState`, so `N` DuckDB worker threads use exactly `N` CPU cores while sharing one open `WindowSource` + `TileCache` per worker across all 2,048-row `DataChunk`s.
- **Strict CRS safety**: Automatically reads `GEOMETRY('<CRS>')` metadata via `duckdb_geometry_type_get_crs`, fails closed on CRS mismatch unless `reproject = true`, and fails closed if `GEOMETRY('<CRS>')` conflicts with an explicit `crs` argument.
- **Stable C Extension API (`v1.5.6`)**: Built against official MIT-licensed DuckDB `v1.5.6` headers (`vendor/duckdb/`) and stamped `--abi-type C_STRUCT --duckdb-version v1.5.6`, so one binary loads cleanly into both DuckDB `v1.5.6` and DuckDB `v2.0.x`.

---

## Build & Test Locally

```sh
# 1. Compile the extension shared library (zero GDAL, zero C++, zero CMake)
cargo build --release --manifest-path extensions/duckdb/Cargo.toml

# 2. Append the official DuckDB C_STRUCT v1.5.6 metadata footer
python3 extensions/duckdb/scripts/package_extension.py \
  --library extensions/duckdb/target/release/libskarve_duckdb.so \
  --output /tmp/skarve.duckdb_extension

# 3. Run the live DuckDB 2.0 integration test suite
SKARVE_DUCKDB_EXTENSION=/tmp/skarve.duckdb_extension \
  python3 -m pytest -q extensions/duckdb/tests/test_extension.py
```

On macOS replace `libskarve_duckdb.so` with `libskarve_duckdb.dylib`; on Windows replace with `skarve_duckdb.dll`.

---

## Roadmap Toward DuckDB Community Extensions

- [ ] Wire cooperative cancellation polling (`ClientContext` interrupt -> `re_cancel`) for long-running remote COG/S3 scans.
- [ ] Add `skarve_query_geoparquet(...)` table function backed by Skarve's standalone vector engine (`src/vector_query.rs`) returning native DuckDB `GEOMETRY('<CRS>')` columns via DuckDB's Arrow C Data Interface (`duckdb_data_chunk_from_arrow`).
- [ ] Add `skarve_prepare_zones` / `SKZP` plan caching for repeated multi-layer queries inside persistent DuckDB sessions.
- [ ] Add cross-platform GitHub Actions matrix (`linux_amd64`, `linux_arm64`, `osx_arm64`, `osx_amd64`, `windows_amd64`) and submit descriptor to `duckdb/community-extensions`.

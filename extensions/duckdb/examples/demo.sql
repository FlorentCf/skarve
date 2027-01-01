-- Skarve DuckDB Extension (`skarve.duckdb_extension`) — Comprehensive SQL Demo
-- Run with: duckdb -unsigned < extensions/duckdb/examples/demo.sql
-- (Uncomment the dataset queries below and substitute your local/remote paths.)

LOAD 'skarve.duckdb_extension';

-- ============================================================================
-- 1. Version, Settings, Statistics Catalog & Pure-Rust CRS Utilities
-- ============================================================================
SELECT skarve_version() AS engine;

SELECT name, value, description
FROM duckdb_settings()
WHERE name LIKE 'skarve_%'
ORDER BY name;

SELECT name, category, description
FROM skarve_stats_list()
ORDER BY category, name;

SELECT
    skarve_crs_equal('EPSG:4326', 'OGC:CRS84') AS wgs84_equiv,
    skarve_crs_normalize('OGC:CRS84') AS normalized_crs;

-- ============================================================================
-- 2. Raster Inspection & Bounded Pixel Table Access
-- ============================================================================
-- Inspect any local or remote GeoTIFF, BigTIFF, COG, SKV, Zarr, or S3/GCS/Azure/R2 raster:
-- SELECT band, width, height, crs, pixel_width, min_x, max_x, min_y, max_y, scalar_type, nodata
-- FROM skarve_raster_info('elevation.tif');

-- Materialize pixels in a geographic bounding box as a standard SQL table:
-- SELECT row, col, x, y, value
-- FROM skarve_read_pixels(
--     'elevation.tif',
--     band := 1,
--     min_x := 475000, min_y := 6585000, max_x := 495000, max_y := 6605000,
--     skip_nodata := true,
--     max_pixels := 100000
-- );

-- ============================================================================
-- 3. Vectorized Exact Fractional Zonal Statistics on DuckDB GEOMETRY Columns
--    Works directly on DuckDB 2.0 native GEOMETRY('<CRS>') WITH or WITHOUT `LOAD spatial`!
-- ============================================================================
-- Full 6-stat STRUCT (count, coverage, sum, mean, min, max) + exact median:
-- SELECT
--     id,
--     name,
--     unnest(skarve_zonal(geom, 'elevation.tif')),
--     skarve_median(geom, 'elevation.tif') AS median_elev
-- FROM parcels;

-- Arbitrary statistics as a native DuckDB MAP(VARCHAR, DOUBLE):
-- SELECT
--     id,
--     s['mean'] AS mean_val,
--     s['median'] AS median_val,
--     s['p90'] AS p90_val,
--     s['std'] AS std_val,
--     s['variety'] AS distinct_classes
-- FROM (
--     SELECT id, skarve_zonal_map(geom, 'landcover.tif', 'mean,median,p90,std,variety') AS s
--     FROM parcels
-- );

-- Multi-band aggregation returning MAP(BIGINT, DOUBLE) (1-based band index -> stat):
-- SELECT
--     id,
--     skarve_zonal_bands(geom, 'sentinel_12band.tif', 'mean', '2,3,4,8') AS spectral_means
-- FROM fields;

-- Single-stat shorthands & generic skarve_stat():
-- SELECT
--     id,
--     skarve_sum(geom, 'population.tif') AS pop_total,
--     skarve_mean(geom, 'elevation.tif') AS elev_mean,
--     skarve_stat(geom, 'elevation.tif', 'p95') AS elev_p95
-- FROM municipalities;

-- Automatic CRS detection from GEOMETRY('OGC:CRS84') with explicit opt-in reprojection:
-- SET skarve_reproject = true;
-- SELECT id, unnest(skarve_zonal(geom_crs84, 'elevation_3857.tif'))
-- FROM parcels_crs84;
-- SET skarve_reproject = false;

-- ============================================================================
-- 4. Vectorized Tile-Grouped Point-on-Raster Sampling
-- ============================================================================
-- SELECT
--     sensor_id,
--     skarve_sample(pt, 'elevation.tif') AS elev,
--     skarve_sample_bands(pt, 'dem_and_slope.tif') AS all_bands
-- FROM sensors;

-- ============================================================================
-- 5. Multi-Core File-to-Table Zonal Stats, Multi-Raster & Native GEOMETRY Output
-- ============================================================================
-- Single raster, glob mosaic, or JSON array of rasters with optional native GEOMETRY column:
-- SELECT zone_index, name, elev_mean, pop_sum, geometry
-- FROM skarve_zonal_stats(
--     'counties.parquet',
--     '["elevation.tif", "population.tif"]',
--     names := 'elev,pop',
--     stats := 'mean,sum',
--     include := 'name',
--     geometries := true
-- );

-- ============================================================================
-- 6. Lossless SKV Hierarchical Snapshots & 0-RTT Remote SKHD Header Caches
-- ============================================================================
-- Compile a GeoTIFF into a lossless, checksummed SKV snapshot for 10x-100x faster repeated queries:
-- SELECT * FROM skarve_compile_skv('population.tif', 'population.skv');
-- SELECT * FROM skarve_verify_skv('population.skv');

-- Export a compact 0-RTT remote COG/SKV header cache into a directory:
-- SELECT * FROM skarve_export_header('https://example.org/dem.tif', '/tmp/skhd_cache', include_directory := true);
-- SET skarve_header_cache_dir = '/tmp/skhd_cache';

-- ============================================================================
-- 7. Persistent SKZP v2 Zone Plans (Compile Zones Once, Apply to Many Rasters)
-- ============================================================================
-- SELECT * FROM skarve_prepare_zones('counties.parquet', '2020_pop.tif', 'counties.skzp', include := 'id,name');
-- SELECT id, name, sum AS pop_2025 FROM skarve_apply_plan('counties.skzp', '2025_pop.tif', stats := 'sum');

-- ============================================================================
-- 8. Standalone GeoParquet 2.0 / 1.x Spatial Vector Engine (Row-Group + Page Pruning)
-- ============================================================================
-- SELECT geoparquet_version, geometry_column, crs, total_rows, row_groups
-- FROM skarve_geoparquet_info('buildings.parquet');
--
-- Filter a GeoParquet 2.0 file with exact polygon intersection and compute raster stats in one SQL query:
-- SELECT
--     id,
--     skarve_mean(geometry, 'elevation.tif') AS building_elev
-- FROM skarve_query_geoparquet(
--     'buildings.parquet',
--     polygon := 'POLYGON ((480000 6590000, 485000 6590000, 485000 6595000, 480000 6595000, 480000 6590000))'
-- );

-- ============================================================================
-- 9. Reader Pool Inspection & Manual Eviction
-- ============================================================================
SELECT * FROM skarve_cache_info();
SELECT skarve_cache_clear() AS evicted_readers;

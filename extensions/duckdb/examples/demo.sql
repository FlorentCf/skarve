-- Skarve DuckDB Extension SQL Demo
-- Run with: duckdb -unsigned < extensions/duckdb/examples/demo.sql
-- (adjust paths to your local raster and vector files)

LOAD 'skarve.duckdb_extension';

-- 1. Check loaded engine & C API version
SELECT skarve_version() AS version;

-- 2. Inspect a GeoTIFF, COG, SKV, or Zarr raster
-- SELECT band, width, height, crs, scalar_type, nodata
-- FROM skarve_raster_info('elevation.tif');

-- 3. Multi-core exact fractional zonal statistics from GeoParquet / GeoPackage / GeoJSON
-- SELECT zone_index, name, count, mean, max, median
-- FROM skarve_zonal_stats(
--     'counties.parquet',
--     'elevation.tif',
--     stats := 'count,mean,max,median',
--     include := 'name'
-- );

-- 4. Vectorized exact zonal stats directly on DuckDB 2.0 native GEOMETRY columns
-- SELECT
--     id,
--     unnest(skarve_zonal(geom, 'elevation.tif'))
-- FROM my_zones;

-- 5. Arbitrary Skarve statistics (median, quantiles, std, majority, variety) as JSON
-- SELECT
--     id,
--     skarve_zonal_json(geom, 'elevation.tif', 'median,p90,std,variety') AS stats
-- FROM my_zones;

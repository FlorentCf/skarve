# What ran, what failed and how to find it

[Report](COMPETITIVE_RESULTS.md) · [Inventory](COMPETITIVE_LANDSCAPE.md) · [Versions](ENVIRONMENT.md) · [Settings](DECISIONS.md) · [Complete ledger](data/export/status.csv)

**170 configuration IDs** appear in 9,108 settings. Use an ID in the [dashboard](dashboard.html) or the CSV engine column. An ID is a recipe. It can mean a project, traversal strategy, input layout, binding, or combination of tools. Use the execution boundary, study and CPU columns alongside it. The inventory describes projects, including options that were only investigated. The presence of one adapter here does not cover every mode of that project.

## Completion by study

A setting means one workload, CPU budget, configuration and series. The established Belgian suite has two clocks for the same executions. This ledger counts them once after checking that the records match. Separate confirmation and replication runs are distinct observations. The pilot, untimed diagnostics and abandoned setup jobs stay outside this denominator.

**Eligible** means the setting passed its own measurement and numerical gates, including center or touch experiments in their respective groups. **Other** means a different definition that cannot compete for the requested result. **Blocked** includes unsupported operations, wrong answers, resource limits and unavailable workers. A missing scheduled measurement counts against completion. A failed warm-up can block an entire schedule. The last column measures unfilled or unusable slots, not the probability of a crash per execution. Recorded 'unavailable' counts identify skipped slots explicitly. A dash means the counter was not recorded. A valid answer under another definition may fill a slot without ranking.

| Study | Where | Eligible | Other | Blocked | Slots | Missing | Unavailable | Missing % |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| primary | Local | 160 | 18 | 2 | 3780 | 42 | 42 | 1.11% |
| confirm | Local | 27 | 3 | 0 | 930 | 0 | 0 | 0.00% |
| defaults | GitHub | 21 | 6 | 0 | 351 | 0 | 0 | 0.00% |
| prepared | GitHub | 30 | 0 | 0 | 390 | 0 | 0 | 0.00% |
| resident | GitHub | 33 | 0 | 0 | 429 | 0 | 0 | 0.00% |
| interactive | GitHub | 22 | 0 | 0 | 286 | 0 | 0 | 0.00% |
| cold | GitHub | 30 | 0 | 0 | 390 | 0 | 0 | 0.00% |
| scale-cpu | GitHub | 40 | 0 | 0 | 520 | 0 | 0 | 0.00% |
| http-0 | GitHub | 10 | 0 | 0 | 130 | 0 | 0 | 0.00% |
| http-tuned-0 | GitHub | 10 | 0 | 0 | 130 | 0 | 0 | 0.00% |
| http-20 | GitHub | 10 | 0 | 0 | 130 | 0 | 0 | 0.00% |
| http-tuned-20 | GitHub | 10 | 0 | 0 | 130 | 0 | 0 | 0.00% |
| more-r | GitHub | 77 | 0 | 0 | 1001 | 0 | 0 | 0.00% |
| more-r-five | GitHub | 19 | 0 | 1 | 260 | 13 | 13 | 5.00% |
| environment | GitHub | 91 | 5 | 4 | 1300 | 52 | 52 | 4.00% |
| stress | GitHub | 9 | 0 | 1 | 130 | 13 | 13 | 10.00% |
| rss | GitHub | 36 | 0 | 6 | 546 | 78 | 77 | 14.29% |
| native-cli | GitHub | 112 | 0 | 0 | 1456 | 0 | 0 | 0.00% |
| rectangles | GitHub | 18 | 0 | 0 | 234 | 0 | 0 | 0.00% |
| sql | GitHub | 63 | 0 | 0 | 819 | 0 | 0 | 0.00% |
| saga-radius | GitHub | 18 | 0 | 0 | 234 | 0 | 0 | 0.00% |
| saga-batches | GitHub | 40 | 0 | 0 | 520 | 0 | 0 | 0.00% |
| service | GitHub | 18 | 0 | 0 | 234 | 0 | 0 | 0.00% |
| sparse | GitHub | 168 | 0 | 0 | 2184 | 0 | 0 | 0.00% |
| operators | GitHub | 126 | 0 | 0 | 1638 | 0 | 0 | 0.00% |
| geotrellis | GitHub | 56 | 0 | 0 | 728 | 0 | 0 | 0.00% |
| center | Local | 30 | 0 | 0 | 390 | 0 | 0 | 0.00% |
| touch | Local | 12 | 0 | 0 | 156 | 0 | 0 | 0.00% |
| hybrid | Local | 4 | 0 | 0 | 52 | 0 | 0 | 0.00% |
| carve | GitHub | 88 | 0 | 0 | 1144 | 0 | 0 | 0.00% |
| carve-interactive | GitHub | 36 | 0 | 0 | 468 | 0 | 0 | 0.00% |
| planar | GitHub | 196 | 0 | 0 | 2548 | 0 | 0 | 0.00% |
| sampling | GitHub | 12 | 15 | 0 | 351 | 0 | 0 | 0.00% |
| dev | GitHub | 117 | 0 | 0 | 1521 | 0 | 0 | 0.00% |
| cog | GitHub | 98 | 0 | 7 | 1365 | 91 | 91 | 6.67% |
| million | Local | 14 | 0 | 2 | 208 | 26 | 0 | 12.50% |
| spark-center | Local | 12 | 0 | 2 | 182 | 26 | 26 | 14.29% |
| spark-touch | Local | 6 | 0 | 0 | 78 | 0 | 0 | 0.00% |
| imports-cold | GitHub | 42 | 0 | 0 | 546 | 0 | 0 | 0.00% |
| imports-warm | GitHub | 214 | 0 | 2 | 2808 | 26 | 26 | 0.93% |
| zarr-v2 | Local | 36 | 0 | 0 | 468 | 0 | 0 | 0.00% |
| zarr-v3 | Local | 36 | 0 | 0 | 468 | 0 | 0 | 0.00% |
| zarr-shard | Local | 48 | 0 | 0 | 624 | 0 | 0 | 0.00% |
| zarr-http-v2 | Local | 24 | 0 | 0 | 312 | 0 | 0 | 0.00% |
| zarr-http-v3 | Local | 24 | 0 | 0 | 312 | 0 | 0 | 0.00% |
| zarr-http-shard | Local | 24 | 0 | 0 | 312 | 0 | 0 | 0.00% |
| zarr-default-shard | Local | 24 | 0 | 0 | 312 | 0 | 0 | 0.00% |
| sessions | Local | 120 | 0 | 0 | 1560 | 0 | 0 | 0.00% |
| features-cli | GitHub | 126 | 0 | 0 | 1638 | 0 | 0 | 0.00% |
| temporal | GitHub | 160 | 18 | 2 | 2340 | 26 | 26 | 1.11% |
| higher | GitHub | 174 | 0 | 2 | 2288 | 26 | 26 | 1.14% |
| bundle | GitHub | 40 | 0 | 0 | 520 | 0 | 0 | 0.00% |
| arrivals | GitHub | 40 | 0 | 0 | 520 | 0 | 0 | 0.00% |
| default-geo | GitHub | 35 | 0 | 0 | 455 | 0 | 0 | 0.00% |
| default-satellite | GitHub | 7 | 0 | 1 | 104 | 13 | 13 | 12.50% |
| tiles | GitHub | 210 | 0 | 0 | 2730 | 0 | 0 | 0.00% |
| owned | GitHub | 112 | 0 | 0 | 1456 | 0 | 0 | 0.00% |
| percentiles | GitHub | 208 | 16 | 0 | 2912 | 0 | 0 | 0.00% |
| decoded | GitHub | 294 | 0 | 0 | 3822 | 0 | 0 | 0.00% |
| decoded-five | GitHub | 64 | 0 | 0 | 832 | 0 | 0 | 0.00% |
| decoded-r | GitHub | 30 | 0 | 0 | 390 | 0 | 0 | 0.00% |
| repeat-tiles | GitHub | 95 | 0 | 0 | 1235 | 0 | 0 | 0.00% |
| repeat-owned | GitHub | 60 | 0 | 0 | 780 | 0 | 0 | 0.00% |
| nested | GitHub | 405 | 0 | 0 | 5265 | 0 | 0 | 0.00% |
| page-cache | GitHub | 126 | 0 | 0 | 1638 | 0 | 0 | 0.00% |
| pip-readers | GitHub | 90 | 0 | 0 | 1170 | 0 | 0 | 0.00% |
| satellite | Local | 54 | 0 | 6 | 780 | 78 | 78 | 10.00% |
| batch-readers | Local | 75 | 0 | 0 | 975 | 0 | 0 | 0.00% |
| zonal-bundle | GitHub | 16 | 0 | 0 | 208 | 0 | 0 | 0.00% |
| zonal-arrivals | GitHub | 16 | 0 | 0 | 208 | 0 | 0 | 0.00% |
| response | GitHub | 48 | 0 | 0 | 624 | 0 | 0 | 0.00% |
| full | GitHub | 320 | 36 | 4 | 4680 | 52 | — | 1.11% |
| retiled | GitHub | 420 | 0 | 0 | 5460 | 0 | — | 0.00% |
| recipes | GitHub | 392 | 0 | 0 | 5096 | 0 | — | 0.00% |
| native | GitHub | 224 | 0 | 0 | 2912 | 0 | — | 0.00% |
| features | GitHub | 252 | 0 | 0 | 3276 | 0 | — | 0.00% |
| population | GitHub | 168 | 0 | 0 | 2184 | 0 | — | 0.00% |
| layouts | GitHub | 156 | 0 | 0 | 2028 | 0 | — | 0.00% |
| terrain | GitHub | 284 | 0 | 4 | 3744 | 52 | — | 1.39% |
| transfer | GitHub | 360 | 0 | 0 | 4680 | 0 | — | 0.00% |
| strips | GitHub | 324 | 0 | 0 | 4212 | 0 | — | 0.00% |
| fixed | GitHub | 336 | 0 | 0 | 4368 | 0 | — | 0.00% |
| rust | GitHub | 364 | 0 | 0 | 4732 | 0 | — | 0.00% |
| live | GitHub | 32 | 0 | 0 | 416 | 0 | 0 | 0.00% |
| sql-first | GitHub | 6 | 0 | 2 | 104 | 26 | — | 25.00% |
| sql-touch | GitHub | 8 | 0 | 0 | 104 | 0 | — | 0.00% |
| julia | GitHub | 12 | 0 | 0 | 156 | 0 | — | 0.00% |
| belgium | GitHub | 232 | 61 | 4 | 3861 | 52 | — | 1.35% |
| scale | GitHub | 28 | 0 | 4 | 416 | 52 | 0 | 12.50% |

## Problems by configuration

For each incomplete or blocked result see the full [reason and status counts](data/export/status.csv). “Warm-up” counts settings with explicit first-round evidence. An absent marker cannot certify that warm-up succeeded. Different definitions have their own column above.

| ID | Study | Status | Affected settings | Warm-up | Workloads |
| --- | --- | --- | --- | --- | --- |
| cogzilla | default-satellite | failed | 1 | 1 | landsat |
| cogzilla | environment | failed | 1 | 1 | fragments |
| cogzilla | full | excluded | 4 | 4 | landsat |
| cogzilla | imports-warm | failed | 2 | 2 | landsat |
| cogzilla | more-r-five | failed | 1 | 1 | landsat |
| cogzilla | primary | failed | 2 | 2 | landsat |
| cogzilla | rss | failed | 2 | 2 | landsat, stack |
| cogzilla | satellite | failed | 6 | 6 | fragments, landsat, stack |
| cogzilla | stress | failed | 1 | 1 | stack |
| cogzilla | temporal | failed | 2 | 2 | landsat |
| cogzilla | terrain | excluded | 4 | 4 | cover_48 |
| duck-raster | sql-first | failed | 2 | 2 | boxes, hex |
| eider | cog | failed | 6 | 6 | boxes, drive, hex, retail, thirty, three |
| eider | cog | unsupported | 1 | 1 | admin |
| exact-raster | rss | over-budget | 1 | 1 | stack |
| exactextract-feature | belgium | excluded | 1 | 1 | catH_adv_median_quantile |
| exactextractr | rss | over-budget | 3 | 2 | landsat, stack, thirty |
| gdal-feature | environment | unsupported | 1 | 1 | ranks |
| gdal-feature | million | invalid | 1 | 1 | million |
| gdal-feature | scale | invalid | 2 | 2 | million |
| gdal-raster | environment | unsupported | 1 | 1 | ranks |
| gdal-raster | million | invalid | 1 | 1 | million |
| gdal-raster | scale | invalid | 2 | 2 | million |
| gdal-zonal-frac-feature | belgium | excluded | 1 | 1 | catH_adv_median_quantile |
| raptor | spark-center | failed | 2 | 2 | boxes, hex |
| terra-exact | belgium | timeout | 2 | 2 | catH_sum_only_vs_terra_dem, catH_sum_only_vs_terra_wp20 |
| terra-latest-grid | environment | unsupported | 1 | 1 | ranks |
| terrio | higher | unsupported | 2 | 2 | shares_cover |

## Configuration key

Use the name in the first column to look up release and source information. Multiple drivers can implement a recipe. The [series manifest](series.json) and [public job receipts](data/actions/) pin the actual versions and commands.

| Project or component | ID | Setting | Eligible | Other | Blocked |
| --- | --- | --- | --- | --- | --- |
| Apache Sedona on Spark | sedona-spark | Local Spark with four logical CPUs. | 4 | 0 | 0 |
| Apache SedonaDB | sedonadb | Single-node database on the original raster. | 16 | 0 | 0 |
| Apache SedonaDB | sedonadb-flat | Single-node database with a lossless tiled Deflate copy. | 2 | 0 | 0 |
| Beast Raptor | raptor | Java iterator reading the original image. | 0 | 0 | 2 |
| Beast Raptor | raptor-flat | Java iterator reading a tiled Deflate copy. | 2 | 0 | 0 |
| Boundary integral | prefix-direct | Sum-only boundary integration, form row prefixes during the call. | 116 | 0 | 0 |
| Boundary integral | prefix-direct-cog | Read the converted COG and form row prefixes inside each request. | 18 | 0 | 0 |
| Boundary integral | prefix-map | Sum-only boundary integration on a mapped row-prefix file. | 120 | 0 | 0 |
| Boundary integral | prefix-ram | Build fresh row prefixes in memory and reuse for 25 individual sums. | 4 | 0 | 0 |
| burnscars | burnscars | Rust coverage library in a common Python extension with identical window inputs. | 105 | 0 | 0 |
| cbr | cbr | R bindings using the 0.3.1 Rust core, wk input and the common R sum reducer. | 28 | 0 | 0 |
| Cogzilla | cogzilla | Exact intersections requested. The 4,096-pixel limit can reduce resolution. Planar mean from sum and count. Separate area-weighted ranks. | 337 | 17 | 26 |
| Cogzilla | cogzilla-blocks | Satellite control. Split on native block or band boundaries to fit 512 blocks. Charge all partitioning, reads and merging. | 6 | 0 | 0 |
| Cogzilla | cogzilla-cog | Full-resolution extraction on the converted COG using a private context. | 92 | 0 | 0 |
| Cogzilla | cogzilla-parts | Terrain control. Split on native pixel edges, process long pieces serially and recombine in the query clock. | 32 | 0 | 0 |
| controlledburn | controlledburn | R sparse fractional coverage and reduction. | 21 | 0 | 0 |
| controlledburn-rs | controlledburn-033 | 0.3.3 Rust coverage library in the same adapter with only the dependency version changed. | 28 | 0 | 0 |
| controlledburn-rs | controlledburn-rs | 0.3.2 Rust coverage library with a common Python window and reduction. | 105 | 0 | 0 |
| Dask Array | dask-flox | Threaded flox map-reduce on 512-pixel chunks of values and labels. | 2 | 0 | 0 |
| DuckDB | duck-group | GROUP BY on the source values and retained labels. | 2 | 0 | 0 |
| DuckDB Raster | duck-raster | Spatial and Raster extensions on the all-touched requests. | 2 | 0 | 2 |
| DuckDB Spatial | duck-spatial | Local geometric intersection SQL, independent of the Raster extension. | 42 | 0 | 0 |
| Eider | eider | Original TIFF with the DuckDB extension and a spatial join. | 0 | 0 | 7 |
| Eider | eider-cog | Same extension with losslessly retiled COGs. | 7 | 0 | 0 |
| exactcover | exactcover | Rust coverage library in a common Python extension with identical window inputs. | 105 | 0 | 0 |
| exactextract CLI and library | cpp-feature | Native C++ command, feature-sequential strategy. | 104 | 0 | 0 |
| exactextract CLI and library | cpp-parallel | Native C++ command, raster-parallel strategy with oneTBB. | 104 | 0 | 0 |
| exactextract CLI and library | cpp-parallel-small | Same parallel strategy with one million cells per chunk. | 104 | 0 | 0 |
| exactextract CLI and library | cpp-raster | Native C++ command, raster-sequential strategy. | 104 | 0 | 0 |
| exactextract Python | dask-feature | Chunked xarray input to Python, feature traversal via Dask. | 18 | 0 | 0 |
| exactextract Python | dask-raster | Chunked xarray input to Python, raster traversal via Dask. | 18 | 0 | 0 |
| exactextract Python | exact-feature | Python, feature-sequential strategy. Leave strategy unset in the defaults study. | 643 | 1 | 0 |
| exactextract Python | exact-feature-array | NumPyRasterSource and in-memory GDAL zones, feature traversal. | 18 | 0 | 0 |
| exactextract Python | exact-feature-cog | Converted COG, feature traversal. | 99 | 0 | 0 |
| exactextract Python | exact-feature-dev | Source build of 0.3.1.dev with feature traversal. | 9 | 0 | 0 |
| exactextract Python | exact-feature-local | Local source build of 0.3.0 with feature traversal. | 9 | 0 | 0 |
| exactextract Python | exact-feature-pixels | Feature traversal, sample and coverage arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| exactextract Python | exact-feature-processes | Four persistent processes, feature traversal. Pay for FID ranges, file reads and complete table assembly. | 5 | 0 | 0 |
| exactextract Python | exact-feature-shares | Feature traversal, value and frequency arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| exactextract Python | exact-feature-threads | Four persistent threads, feature traversal. Pay for FID ranges, file reads and complete table assembly. | 5 | 0 | 0 |
| exactextract Python | exact-raster | Python, raster-sequential strategy. Leave strategy unset in the defaults study. | 618 | 1 | 1 |
| exactextract Python | exact-raster-array | NumPyRasterSource and in-memory GDAL zones, raster traversal. | 18 | 0 | 0 |
| exactextract Python | exact-raster-cog | Converted COG, raster traversal. | 99 | 0 | 0 |
| exactextract Python | exact-raster-dev | Source build of 0.3.1.dev with raster traversal. | 9 | 0 | 0 |
| exactextract Python | exact-raster-local | Local source build of 0.3.0 with raster traversal. | 9 | 0 | 0 |
| exactextract Python | exact-raster-pixels | Raster traversal, sample and coverage arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| exactextract Python | exact-raster-processes | Four persistent processes, raster traversal. Pay for FID ranges, file reads and complete table assembly. | 5 | 0 | 0 |
| exactextract Python | exact-raster-shares | Raster traversal, value and frequency arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| exactextract Python | exact-raster-threads | Four persistent threads, raster traversal. Pay for FID ranges, file reads and complete table assembly. | 5 | 0 | 0 |
| exactextract Python | exactextract-feature | Established suite, feature-sequential Python strategy. | 40 | 0 | 1 |
| exactextract Python | exactextract-raster | Established suite, raster-sequential Python strategy. | 14 | 0 | 0 |
| exactextract Python | rio-arrow-feature | Rasterio and GeoPandas via pyogrio with Arrow, no osgeo bindings, feature traversal. | 9 | 0 | 0 |
| exactextract Python | rio-arrow-raster | Rasterio and GeoPandas via pyogrio with Arrow, no osgeo bindings, raster traversal. | 9 | 0 | 0 |
| exactextract Python | rio-fiona-feature | Rasterio and Fiona, no osgeo bindings, feature traversal. | 9 | 0 | 0 |
| exactextract Python | rio-fiona-raster | Rasterio and Fiona, no osgeo bindings, raster traversal. | 9 | 0 | 0 |
| exactextract Python | rio-pyogrio-feature | Rasterio and GeoPandas via pyogrio, no osgeo bindings, feature traversal. | 9 | 0 | 0 |
| exactextract Python | rio-pyogrio-raster | Rasterio and GeoPandas via pyogrio, no osgeo bindings, raster traversal. | 9 | 0 | 0 |
| exactextract Python | xarray-feature | Lazy xarray input to Python, feature traversal. | 18 | 0 | 0 |
| exactextract Python | xarray-raster | Lazy xarray input to Python, raster traversal. | 18 | 0 | 0 |
| exactextractr | exactextractr | R package 0.10.1 using compiled reductions. | 227 | 1 | 3 |
| exactextractr | exactextractr-cdf | Cell values and fractions, lower percentiles computed in R. | 16 | 0 | 0 |
| exactextractr | exactextractr-dev | Development version 0.11.0 using compiled reductions. | 9 | 0 | 0 |
| extractrs | extractrs | Build and apply a coverage cache inside the clock. | 43 | 0 | 0 |
| extractrs | extractrs-ram | Reuse the coverage cache in memory. | 35 | 0 | 0 |
| flox | flox | Grouped sum on xarray values and a retained label image. | 2 | 0 | 0 |
| GDAL burn | burn-parquet | Build a pixel intersection table and aggregate in the call. | 7 | 0 | 0 |
| GDAL burn | burn-parquet-index | Use a previously stored Parquet intersection table. | 7 | 0 | 0 |
| GDAL raster zonal-stats | gdal-feature | GDAL API or command, feature strategy. Leave strategy unset in the defaults study. | 735 | 0 | 4 |
| GDAL raster zonal-stats | gdal-feature-cog | Converted COG, feature strategy. | 99 | 0 | 0 |
| GDAL raster zonal-stats | gdal-feature-pixels | Feature traversal, sample and coverage arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| GDAL raster zonal-stats | gdal-feature-processes | Four persistent processes, feature traversal. Pay for FID ranges, file reads and complete table assembly. | 5 | 0 | 0 |
| GDAL raster zonal-stats | gdal-feature-rows | GDAL Python, feature strategy, iterate output features instead of Arrow. | 66 | 0 | 0 |
| GDAL raster zonal-stats | gdal-feature-shares | Feature traversal, value and frequency arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| GDAL raster zonal-stats | gdal-feature-threads | Four persistent threads, feature traversal. Pay for FID ranges, file reads and complete table assembly. | 5 | 0 | 0 |
| GDAL raster zonal-stats | gdal-raster | GDAL API or command, raster strategy. Leave strategy unset in the defaults study. | 711 | 0 | 4 |
| GDAL raster zonal-stats | gdal-raster-cog | Converted COG, raster strategy. | 99 | 0 | 0 |
| GDAL raster zonal-stats | gdal-raster-pixels | Raster traversal, sample and coverage arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| GDAL raster zonal-stats | gdal-raster-processes | Four persistent processes, raster traversal. Pay for FID ranges, file reads and complete table assembly. | 5 | 0 | 0 |
| GDAL raster zonal-stats | gdal-raster-rows | GDAL Python, raster strategy, iterate output features instead of Arrow. | 46 | 0 | 0 |
| GDAL raster zonal-stats | gdal-raster-shares | Raster traversal, value and frequency arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| GDAL raster zonal-stats | gdal-raster-threads | Four persistent threads, raster traversal. Pay for FID ranges, file reads and complete table assembly. | 5 | 0 | 0 |
| GDAL raster zonal-stats | gdal-zonal-default | Established suite with the default binary inclusion rule. | 0 | 22 | 0 |
| GDAL raster zonal-stats | gdal-zonal-frac-feature | Established suite, fractional pixels and feature strategy. | 37 | 0 | 1 |
| GDAL raster zonal-stats | gdal-zonal-frac-mt | Established suite with GDAL threads, raster for batches and feature for single zones. | 6 | 0 | 0 |
| GDAL raster zonal-stats | gdal-zonal-frac-raster | Established suite, fractional pixels and raster strategy. | 10 | 0 | 0 |
| GeoHalo | geohalo | Compute coverage and apply it to the input values inside the clock. | 51 | 0 | 0 |
| GeoHalo | geohalo-npz | Read a serialized NPZ operator for the same zones and grid. | 35 | 0 | 0 |
| GeoHalo | geohalo-ram | Reuse the in-memory operator for the same zones and grid. | 35 | 0 | 0 |
| GEOS GridIntersection | geos-cdf | C++ lower percentiles using GDAL and GEOS grid intersections. | 16 | 0 | 0 |
| GEOS GridIntersection | geos-grid | Custom C++ grid intersection recipe with GDAL input. | 62 | 0 | 0 |
| GeoTrellis | geotrellis | Scala rasterization using the named discrete membership rule. | 4 | 0 | 0 |
| GeoTrellis | geotrellis-fractional | Scala FractionalRasterizer with per-cell accumulation. | 7 | 0 | 0 |
| GRASS GIS | grass-label | GRASS command with a retained zone raster. | 2 | 0 | 0 |
| gridburn | gridburn | R sparse grid weighting and reduction. | 14 | 0 | 0 |
| NumPy bincount | numpy-label | Use a retained label image and NumPy bincount. | 2 | 0 | 0 |
| NumPy bincount | numpy-rasterize | Rasterize disjoint center labels and reduce in one call. | 2 | 0 | 0 |
| pixtract | pixtract | Python wrapper with controlledburn coverage. | 7 | 0 | 0 |
| PostGIS Raster | postgis-128 | Loaded 128-pixel tiles, interior sums and ST_IntersectionFractions on boundary tiles. | 7 | 0 | 0 |
| PostGIS Raster | postgis-64 | Loaded 64-pixel tiles, interior sums and ST_IntersectionFractions on boundary tiles. | 7 | 0 | 0 |
| QGIS QgsZonalStatistics | qgis | QGIS 3.40.6, native center test with a fractional fallback. | 2 | 0 | 0 |
| QGIS QgsZonalStatistics | qgis4 | QGIS 4.4.1, native center test with a fractional fallback. | 2 | 0 | 0 |
| raster | raster-exact | In-memory RasterLayer and SpatialPolygons, unnormalized exact weights. | 3 | 0 | 0 |
| Rasterio masks | rasterio | Windowed masks for the named discrete membership rule. | 16 | 0 | 0 |
| Rasterio masks | rasterio-flat | Same mask on a tiled Deflate copy with conversion charged separately. | 2 | 0 | 0 |
| Rasterio masks | rasterio-mask | Established suite, binary mask control. | 0 | 20 | 0 |
| Rasterio masks | sample-center-10 | Approximate fraction via 10 × 10 subpixel centers. | 0 | 3 | 0 |
| Rasterio masks | sample-center-4 | Approximate fraction via 4 × 4 subpixel centers. | 0 | 3 | 0 |
| rasterix | rasterix-feature | Sparse xarray coverage from exactextract, feature traversal, NumPy grouped sum. | 14 | 0 | 0 |
| rasterix | rasterix-raster | Sparse xarray coverage from exactextract, raster traversal, NumPy grouped sum. | 14 | 0 | 0 |
| Rasters.jl | julia | Rasters.jl with the named discrete inclusion rule. | 4 | 0 | 0 |
| rasterstats | rasterstats | Use the named binary inclusion rule. | 8 | 0 | 0 |
| rasterstats | rasterstats-center | Established suite, conventional center inclusion. | 0 | 9 | 0 |
| regionmask | sample-regionmask | Approximate fractions from the regionmask subgrid. | 0 | 3 | 0 |
| rio-tiler | sample-rio | 10 × 10 subgrid with all-touched inclusion on the finer grid. | 0 | 3 | 0 |
| Sabre | sabre | Local running service with serial loopback requests, one per geometry. | 7 | 0 | 0 |
| SAGA GIS | saga-grid | Method 3 on a scaled grid with signed ring decomposition and recombination. | 7 | 0 | 0 |
| SAGA GIS | saga-original | SAGA method 3 on the original radius geometry. Normalize by pixel area. | 2 | 0 | 0 |
| Skarve | skarve | Direct source. Use the named API or native command in the study. | 747 | 0 | 0 |
| Skarve | skarve-array | Decoded NumPy pixels with an Arrow geometry table. | 21 | 0 | 0 |
| Skarve | skarve-array-frame | Decoded NumPy pixels with a GeoDataFrame. | 18 | 0 | 0 |
| Skarve | skarve-array-xr | Eager xarray input with an Arrow geometry table. | 18 | 0 | 0 |
| Skarve | skarve-carve | Open one raster and call carve once per polygon. | 8 | 0 | 0 |
| Skarve | skarve-carve-skv | Call carve once per polygon on a compiled SKV. | 8 | 0 | 0 |
| Skarve | skarve-cog | Read the losslessly retiled COG. Charge conversion when starting from TIFF. | 99 | 0 | 0 |
| Skarve | skarve-dask | Read Zarr through xarray with Dask chunks. | 18 | 0 | 0 |
| Skarve | skarve-https-default | Fresh zonal_stats table over S3 HTTPS, up to 16 concurrent requests and a 64 KiB opening range. The adapter caps downloads and requests. | 4 | 0 | 0 |
| Skarve | skarve-https-tuned | Fresh zonal_stats table over S3 HTTPS, up to eight concurrent requests, 32 KiB opening range and small-read pages. | 4 | 0 | 0 |
| Skarve | skarve-memory | Read the TIFF with Rasterio and open a Skarve array on the session clock. | 4 | 0 | 0 |
| Skarve | skarve-native | Established suite, single-CPU direct source. | 39 | 0 | 0 |
| Skarve | skarve-native-http-default | Established suite, direct HTTP with concurrency one. | 5 | 0 | 0 |
| Skarve | skarve-native-http-tuned | Established suite, tuned direct HTTP with concurrency eight. | 5 | 0 | 0 |
| Skarve | skarve-native-mt | Established suite, direct source with the runner's CPU budget. | 6 | 0 | 0 |
| Skarve | skarve-preload | Direct records with pandas explicitly imported as a control. | 24 | 0 | 0 |
| Skarve | skarve-preload-skv | SKV records with pandas explicitly imported as a control. | 24 | 0 | 0 |
| Skarve | skarve-rsi | Build the RSI sidecar with ward, then open_index and measure. | 12 | 0 | 0 |
| Skarve | skarve-skv | Snapshot with summaries. The Belgian and local studies have separate builds. | 743 | 0 | 0 |
| Skarve | skarve-skv-128 | Brussels SKV with 128-pixel chunks, band layout, group 4, no predictor. | 12 | 0 | 0 |
| Skarve | skarve-skv-128d | Brussels SKV with 128-pixel chunks, band layout, group 4, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-128d1 | Brussels SKV with 128-pixel chunks, band layout, group 1, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-128d20 | Brussels SKV with 128-pixel chunks, band layout, group 20, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-128r20 | Brussels SKV with 128-pixel chunks, row groups, group 20, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-256d | Brussels SKV with 256-pixel chunks, band layout, group 4, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-64 | Brussels SKV with 64-pixel chunks, band layout, group 4, no predictor. | 12 | 0 | 0 |
| Skarve | skarve-skv-64r20 | Brussels SKV with 64-pixel chunks, row groups, group 20, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-http | Established suite, tuned SKV over HTTP. | 3 | 0 | 0 |
| Skarve | skarve-skv-mt | Established suite, summarized SKV with the runner's CPU budget. | 6 | 0 | 0 |
| Skarve | skarve-skv-nosum | Established suite, read SKV with summary use disabled. | 18 | 0 | 0 |
| Skarve | skarve-skv-rowgroup | Established suite, 20 bands grouped by row. | 8 | 0 | 0 |
| Skarve | skarve-skv-rowgroup-http | Established suite, tuned row-group SKV over HTTP. | 2 | 0 | 0 |
| Skarve | skarve-xarray | Read Zarr through an xarray client. | 18 | 0 | 0 |
| stars and sf | stars-exact | In-memory stars aggregation by sf geometry with exact weights. | 3 | 0 | 0 |
| Summed-area table | numpy-direct | Axis-aligned rectangles, form the integral image on demand. | 2 | 0 | 0 |
| Summed-area table | numpy-integral | Axis-aligned rectangles, read a saved integral image. | 2 | 0 | 0 |
| terra | terra | terra 1.9-50 with the supplied CRS and exact cell area weights. | 0 | 78 | 0 |
| terra | terra-exact | terra 1.9-50 with the supplied CRS and exact cell area weights. | 0 | 10 | 2 |
| terra | terra-latest | terra 1.9-67 on the projected Landsat source. | 1 | 3 | 0 |
| terra | terra-latest-grid | terra 1.9-67 with a planar grid on already aligned input coordinates. | 65 | 0 | 1 |
| terra | terra-latest-grid-cdf | Planar exact coverage, lower percentiles computed in R. | 16 | 0 | 0 |
| terra | terra-latest-weights-grid | terra 1.9-67, approximate weights on an aligned planar grid. | 0 | 3 | 0 |
| Terrio | terrio | Fractional zones, explicitly request all bands. | 632 | 1 | 2 |
| Terrio | terrio-center | Center inclusion on the discrete inputs. | 2 | 0 | 0 |
| Terrio | terrio-cli | Stand-alone musl command emitting features with geometry. | 56 | 0 | 0 |
| Terrio | terrio-cog | Fractional extraction on the converted COG. | 99 | 0 | 0 |
| Terrio | terrio-lazy | Open a lazy Terrio raster once for 25 separate one-zone queries. | 4 | 0 | 0 |
| Terrio | terrio-reducer | Construct a reusable ZonalReducer for the four aligned grids. | 8 | 0 | 0 |
| WhiteboxTools | whitebox-label | Core command on retained labels. Includes an uncompressed copy of the input. | 2 | 0 | 0 |
| xarray-spatial | xrspatial | Sum values under a retained label image. | 2 | 0 | 0 |
| xvec | xvec-feature | Eager xarray with exactextract, feature traversal. | 18 | 0 | 0 |
| xvec | xvec-raster | Eager xarray with exactextract, raster traversal. | 18 | 0 | 0 |
| zonal for R | zonal-r | Build exactextractr weights on the clock. Apply zone_by_weights to four building layers, jointly or in succession. | 8 | 0 | 0 |

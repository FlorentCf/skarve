# What ran, what failed and how to find it · `3071aa4`

[Report](RECHECK.md) · [Inventory](COMPETITIVE_LANDSCAPE.md) · [Versions](ENVIRONMENT.md) · [Settings](DECISIONS.md) · [Complete ledger](data/recheck/export/status.csv)

**108 configuration IDs** appear in 6,815 settings. Use an ID in the [dashboard](recheck.html) or the CSV engine column. An ID is a recipe. It can mean a project, traversal strategy, input layout, binding, or combination of tools. Use the execution boundary, study and CPU columns alongside it. The inventory describes projects, including options that were only investigated. The presence of one adapter here does not cover every mode of that project.

## Completion by study

A setting means one workload, CPU budget, configuration and series. The initial study's two Belgian clocks count once in the scope comparison below. Separate confirmation and replication runs are distinct observations. The pilot, untimed diagnostics and abandoned setup jobs stay outside this denominator.

**Eligible** means the setting passed its own measurement and numerical gates, including center or touch experiments in their respective groups. **Other** means a different definition that cannot compete for the requested result. **Blocked** includes unsupported operations, wrong answers, resource limits and unavailable workers. A missing scheduled measurement counts against completion. A failed warm-up can block an entire schedule. The last column measures unfilled or unusable slots, not the probability of a crash per execution. Recorded 'unavailable' counts identify skipped slots explicitly. A dash means the counter was not recorded. A valid answer under another definition may fill a slot without ranking.

| Study | Where | Eligible | Other | Blocked | Slots | Missing | Unavailable | Missing % |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| primary | GitHub | 160 | 18 | 2 | 3780 | 42 | 42 | 1.11% |
| confirm | GitHub | 27 | 3 | 0 | 930 | 0 | 0 | 0.00% |
| temporal | GitHub | 160 | 18 | 2 | 2340 | 26 | 26 | 1.11% |
| http-0 | GitHub | 10 | 0 | 0 | 130 | 0 | 0 | 0.00% |
| http-tuned-0 | GitHub | 10 | 0 | 0 | 130 | 0 | 0 | 0.00% |
| http-20 | GitHub | 10 | 0 | 0 | 130 | 0 | 0 | 0.00% |
| http-tuned-20 | GitHub | 10 | 0 | 0 | 130 | 0 | 0 | 0.00% |
| zarr-v2 | GitHub | 36 | 0 | 0 | 468 | 0 | 0 | 0.00% |
| zarr-v3 | GitHub | 36 | 0 | 0 | 468 | 0 | 0 | 0.00% |
| zarr-shard | GitHub | 48 | 0 | 0 | 624 | 0 | 0 | 0.00% |
| zarr-http-v2 | GitHub | 24 | 0 | 0 | 312 | 0 | 0 | 0.00% |
| zarr-http-v3 | GitHub | 24 | 0 | 0 | 312 | 0 | 0 | 0.00% |
| zarr-http-shard | GitHub | 24 | 0 | 0 | 312 | 0 | 0 | 0.00% |
| zarr-default-shard | GitHub | 24 | 0 | 0 | 312 | 0 | 0 | 0.00% |
| tiles | GitHub | 210 | 0 | 0 | 2730 | 0 | 0 | 0.00% |
| owned | GitHub | 112 | 0 | 0 | 1456 | 0 | 0 | 0.00% |
| nested | GitHub | 405 | 0 | 0 | 5265 | 0 | 0 | 0.00% |
| native-cli | GitHub | 112 | 0 | 0 | 1456 | 0 | 0 | 0.00% |
| features-cli | GitHub | 126 | 0 | 0 | 1638 | 0 | 0 | 0.00% |
| page-cache | GitHub | 126 | 0 | 0 | 1638 | 0 | 0 | 0.00% |
| sessions | GitHub | 120 | 0 | 0 | 1560 | 0 | 0 | 0.00% |
| repeat-tiles | GitHub | 95 | 0 | 0 | 1235 | 0 | 0 | 0.00% |
| repeat-owned | GitHub | 60 | 0 | 0 | 780 | 0 | 0 | 0.00% |
| higher | GitHub | 174 | 0 | 2 | 2288 | 26 | 26 | 1.14% |
| percentiles | GitHub | 208 | 16 | 0 | 2912 | 0 | 0 | 0.00% |
| planar | GitHub | 196 | 0 | 0 | 2548 | 0 | 0 | 0.00% |
| response | GitHub | 48 | 0 | 0 | 624 | 0 | 0 | 0.00% |
| carve | GitHub | 88 | 0 | 0 | 1144 | 0 | 0 | 0.00% |
| carve-interactive | GitHub | 36 | 0 | 0 | 468 | 0 | 0 | 0.00% |
| defaults | GitHub | 21 | 6 | 0 | 351 | 0 | 0 | 0.00% |
| default-geo | GitHub | 35 | 0 | 0 | 455 | 0 | 0 | 0.00% |
| default-satellite | GitHub | 7 | 0 | 1 | 104 | 13 | 13 | 12.50% |
| prepared | GitHub | 30 | 0 | 0 | 390 | 0 | 0 | 0.00% |
| cold | GitHub | 30 | 0 | 0 | 390 | 0 | 0 | 0.00% |
| scale-cpu | GitHub | 40 | 0 | 0 | 520 | 0 | 0 | 0.00% |
| imports-warm | GitHub | 214 | 0 | 2 | 2808 | 26 | 26 | 0.93% |
| imports-cold | GitHub | 42 | 0 | 0 | 546 | 0 | 0 | 0.00% |
| pip-readers | GitHub | 90 | 0 | 0 | 1170 | 0 | 0 | 0.00% |
| more-r | GitHub | 77 | 0 | 0 | 1001 | 0 | 0 | 0.00% |
| more-r-five | GitHub | 19 | 0 | 1 | 260 | 13 | 13 | 5.00% |
| resident | GitHub | 33 | 0 | 0 | 429 | 0 | 0 | 0.00% |
| interactive | GitHub | 22 | 0 | 0 | 286 | 0 | 0 | 0.00% |
| service | GitHub | 18 | 0 | 0 | 234 | 0 | 0 | 0.00% |
| environment | GitHub | 91 | 5 | 4 | 1300 | 52 | 52 | 4.00% |
| stress | GitHub | 9 | 0 | 1 | 130 | 13 | 13 | 10.00% |
| rss | GitHub | 36 | 0 | 6 | 546 | 78 | 77 | 14.29% |
| sampling | GitHub | 12 | 15 | 0 | 351 | 0 | 0 | 0.00% |
| rectangles | GitHub | 18 | 0 | 0 | 234 | 0 | 0 | 0.00% |
| bundle | GitHub | 40 | 0 | 0 | 520 | 0 | 0 | 0.00% |
| arrivals | GitHub | 40 | 0 | 0 | 520 | 0 | 0 | 0.00% |
| zonal-bundle | GitHub | 16 | 0 | 0 | 208 | 0 | 0 | 0.00% |
| zonal-arrivals | GitHub | 16 | 0 | 0 | 208 | 0 | 0 | 0.00% |
| sparse | GitHub | 168 | 0 | 0 | 2184 | 0 | 0 | 0.00% |
| decoded | GitHub | 294 | 0 | 0 | 3822 | 0 | 0 | 0.00% |
| decoded-five | GitHub | 64 | 0 | 0 | 832 | 0 | 0 | 0.00% |
| decoded-r | GitHub | 30 | 0 | 0 | 390 | 0 | 0 | 0.00% |
| operators | GitHub | 126 | 0 | 0 | 1638 | 0 | 0 | 0.00% |
| layouts | GitHub | 156 | 0 | 0 | 2028 | 0 | — | 0.00% |
| full | GitHub | 320 | 36 | 4 | 4680 | 52 | — | 1.11% |
| live | GitHub | 32 | 0 | 0 | 416 | 0 | 0 | 0.00% |
| population | GitHub | 168 | 0 | 0 | 2184 | 0 | — | 0.00% |
| native | GitHub | 224 | 0 | 0 | 2912 | 0 | — | 0.00% |
| transfer | GitHub | 360 | 0 | 0 | 4680 | 0 | — | 0.00% |
| strips | GitHub | 324 | 0 | 0 | 4212 | 0 | — | 0.00% |
| scale | GitHub | 28 | 0 | 4 | 416 | 52 | 0 | 12.50% |
| fixed | GitHub | 336 | 0 | 0 | 4368 | 0 | — | 0.00% |
| rust | GitHub | 364 | 0 | 0 | 4732 | 0 | — | 0.00% |

## Problems by configuration

For each incomplete or blocked result see the full [reason and status counts](data/recheck/export/status.csv). “Warm-up” counts settings with explicit first-round evidence. An absent marker cannot certify that warm-up succeeded. Different definitions have their own column above.

| ID | Study | Status | Affected settings | Warm-up | Workloads |
| --- | --- | --- | --- | --- | --- |
| cogzilla | default-satellite | failed | 1 | 1 | landsat |
| cogzilla | environment | failed | 1 | 1 | fragments |
| cogzilla | full | excluded | 4 | 4 | landsat |
| cogzilla | imports-warm | failed | 2 | 2 | landsat |
| cogzilla | more-r-five | failed | 1 | 1 | landsat |
| cogzilla | primary | failed | 2 | 2 | landsat |
| cogzilla | rss | failed | 2 | 2 | landsat, stack |
| cogzilla | stress | failed | 1 | 1 | stack |
| cogzilla | temporal | failed | 2 | 2 | landsat |
| exact-raster | rss | over-budget | 1 | 1 | stack |
| exactextractr | rss | over-budget | 3 | 2 | landsat, stack, thirty |
| gdal-feature | environment | unsupported | 1 | 1 | ranks |
| gdal-feature | scale | invalid | 2 | 2 | million |
| gdal-raster | environment | unsupported | 1 | 1 | ranks |
| gdal-raster | scale | invalid | 2 | 2 | million |
| terra-latest-grid | environment | unsupported | 1 | 1 | ranks |
| terrio | higher | unsupported | 2 | 2 | shares_cover |

## Configuration key

Use the name in the first column to look up release and source information. Multiple drivers can implement a recipe. The [series manifest](series.json) and [public job receipts](data/actions/) pin the actual versions and commands.

| Project or component | ID | Setting | Eligible | Other | Blocked |
| --- | --- | --- | --- | --- | --- |
| Boundary integral | prefix-direct | Sum-only boundary integration, form row prefixes during the call. | 88 | 0 | 0 |
| Boundary integral | prefix-direct-cog | Read the converted COG and form row prefixes inside each request. | 18 | 0 | 0 |
| Boundary integral | prefix-map | Sum-only boundary integration on a mapped row-prefix file. | 92 | 0 | 0 |
| Boundary integral | prefix-ram | Build fresh row prefixes in memory and reuse for 25 individual sums. | 4 | 0 | 0 |
| burnscars | burnscars | Rust coverage library in a common Python extension with identical window inputs. | 77 | 0 | 0 |
| cbr | cbr | R bindings using the 0.3.1 Rust core, wk input and the common R sum reducer. | 28 | 0 | 0 |
| Cogzilla | cogzilla | Exact intersections requested. The 4,096-pixel limit can reduce resolution. Planar mean from sum and count. Separate area-weighted ranks. | 281 | 17 | 16 |
| Cogzilla | cogzilla-cog | Full-resolution extraction on the converted COG using a private context. | 64 | 0 | 0 |
| controlledburn | controlledburn | R sparse fractional coverage and reduction. | 21 | 0 | 0 |
| controlledburn-rs | controlledburn-033 | 0.3.3 Rust coverage library in the same adapter with only the dependency version changed. | 28 | 0 | 0 |
| controlledburn-rs | controlledburn-rs | 0.3.2 Rust coverage library with a common Python window and reduction. | 77 | 0 | 0 |
| DuckDB Spatial | duck-spatial | Local geometric intersection SQL, independent of the Raster extension. | 14 | 0 | 0 |
| exactcover | exactcover | Rust coverage library in a common Python extension with identical window inputs. | 77 | 0 | 0 |
| exactextract CLI and library | cpp-feature | Native C++ command, feature-sequential strategy. | 74 | 0 | 0 |
| exactextract CLI and library | cpp-parallel | Native C++ command, raster-parallel strategy with oneTBB. | 74 | 0 | 0 |
| exactextract CLI and library | cpp-parallel-small | Same parallel strategy with one million cells per chunk. | 74 | 0 | 0 |
| exactextract CLI and library | cpp-raster | Native C++ command, raster-sequential strategy. | 74 | 0 | 0 |
| exactextract Python | dask-feature | Chunked xarray input to Python, feature traversal via Dask. | 18 | 0 | 0 |
| exactextract Python | dask-raster | Chunked xarray input to Python, raster traversal via Dask. | 18 | 0 | 0 |
| exactextract Python | exact-feature | Python, feature-sequential strategy. Leave strategy unset in the defaults study. | 507 | 1 | 0 |
| exactextract Python | exact-feature-array | NumPyRasterSource and in-memory GDAL zones, feature traversal. | 18 | 0 | 0 |
| exactextract Python | exact-feature-cog | Converted COG, feature traversal. | 64 | 0 | 0 |
| exactextract Python | exact-feature-pixels | Feature traversal, sample and coverage arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| exactextract Python | exact-feature-shares | Feature traversal, value and frequency arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| exactextract Python | exact-raster | Python, raster-sequential strategy. Leave strategy unset in the defaults study. | 482 | 1 | 1 |
| exactextract Python | exact-raster-array | NumPyRasterSource and in-memory GDAL zones, raster traversal. | 18 | 0 | 0 |
| exactextract Python | exact-raster-cog | Converted COG, raster traversal. | 64 | 0 | 0 |
| exactextract Python | exact-raster-pixels | Raster traversal, sample and coverage arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| exactextract Python | exact-raster-shares | Raster traversal, value and frequency arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| exactextract Python | rio-arrow-feature | Rasterio and GeoPandas via pyogrio with Arrow, no osgeo bindings, feature traversal. | 9 | 0 | 0 |
| exactextract Python | rio-arrow-raster | Rasterio and GeoPandas via pyogrio with Arrow, no osgeo bindings, raster traversal. | 9 | 0 | 0 |
| exactextract Python | rio-fiona-feature | Rasterio and Fiona, no osgeo bindings, feature traversal. | 9 | 0 | 0 |
| exactextract Python | rio-fiona-raster | Rasterio and Fiona, no osgeo bindings, raster traversal. | 9 | 0 | 0 |
| exactextract Python | rio-pyogrio-feature | Rasterio and GeoPandas via pyogrio, no osgeo bindings, feature traversal. | 9 | 0 | 0 |
| exactextract Python | rio-pyogrio-raster | Rasterio and GeoPandas via pyogrio, no osgeo bindings, raster traversal. | 9 | 0 | 0 |
| exactextract Python | xarray-feature | Lazy xarray input to Python, feature traversal. | 18 | 0 | 0 |
| exactextract Python | xarray-raster | Lazy xarray input to Python, raster traversal. | 18 | 0 | 0 |
| exactextractr | exactextractr | R package 0.10.1 using compiled reductions. | 212 | 1 | 3 |
| exactextractr | exactextractr-cdf | Cell values and fractions, lower percentiles computed in R. | 16 | 0 | 0 |
| extractrs | extractrs | Build and apply a coverage cache inside the clock. | 43 | 0 | 0 |
| extractrs | extractrs-ram | Reuse the coverage cache in memory. | 35 | 0 | 0 |
| GDAL burn | burn-parquet | Build a pixel intersection table and aggregate in the call. | 7 | 0 | 0 |
| GDAL burn | burn-parquet-index | Use a previously stored Parquet intersection table. | 7 | 0 | 0 |
| GDAL raster zonal-stats | gdal-feature | GDAL API or command, feature strategy. Leave strategy unset in the defaults study. | 566 | 0 | 3 |
| GDAL raster zonal-stats | gdal-feature-cog | Converted COG, feature strategy. | 64 | 0 | 0 |
| GDAL raster zonal-stats | gdal-feature-pixels | Feature traversal, sample and coverage arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| GDAL raster zonal-stats | gdal-feature-rows | GDAL Python, feature strategy, iterate output features instead of Arrow. | 66 | 0 | 0 |
| GDAL raster zonal-stats | gdal-feature-shares | Feature traversal, value and frequency arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| GDAL raster zonal-stats | gdal-raster | GDAL API or command, raster strategy. Leave strategy unset in the defaults study. | 542 | 0 | 3 |
| GDAL raster zonal-stats | gdal-raster-cog | Converted COG, raster strategy. | 64 | 0 | 0 |
| GDAL raster zonal-stats | gdal-raster-pixels | Raster traversal, sample and coverage arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| GDAL raster zonal-stats | gdal-raster-rows | GDAL Python, raster strategy, iterate output features instead of Arrow. | 46 | 0 | 0 |
| GDAL raster zonal-stats | gdal-raster-shares | Raster traversal, value and frequency arrays. Lower percentiles computed in NumPy. | 16 | 0 | 0 |
| GeoHalo | geohalo | Compute coverage and apply it to the input values inside the clock. | 51 | 0 | 0 |
| GeoHalo | geohalo-npz | Read a serialized NPZ operator for the same zones and grid. | 35 | 0 | 0 |
| GeoHalo | geohalo-ram | Reuse the in-memory operator for the same zones and grid. | 35 | 0 | 0 |
| GEOS GridIntersection | geos-cdf | C++ lower percentiles using GDAL and GEOS grid intersections. | 16 | 0 | 0 |
| GEOS GridIntersection | geos-grid | Custom C++ grid intersection recipe with GDAL input. | 34 | 0 | 0 |
| gridburn | gridburn | R sparse grid weighting and reduction. | 14 | 0 | 0 |
| pixtract | pixtract | Python wrapper with controlledburn coverage. | 7 | 0 | 0 |
| raster | raster-exact | In-memory RasterLayer and SpatialPolygons, unnormalized exact weights. | 3 | 0 | 0 |
| Rasterio masks | sample-center-10 | Approximate fraction via 10 × 10 subpixel centers. | 0 | 3 | 0 |
| Rasterio masks | sample-center-4 | Approximate fraction via 4 × 4 subpixel centers. | 0 | 3 | 0 |
| rasterix | rasterix-feature | Sparse xarray coverage from exactextract, feature traversal, NumPy grouped sum. | 14 | 0 | 0 |
| rasterix | rasterix-raster | Sparse xarray coverage from exactextract, raster traversal, NumPy grouped sum. | 14 | 0 | 0 |
| regionmask | sample-regionmask | Approximate fractions from the regionmask subgrid. | 0 | 3 | 0 |
| rio-tiler | sample-rio | 10 × 10 subgrid with all-touched inclusion on the finer grid. | 0 | 3 | 0 |
| Sabre | sabre | Local running service with serial loopback requests, one per geometry. | 7 | 0 | 0 |
| Skarve | skarve | Direct source. Use the named API or native command in the study. | 581 | 0 | 0 |
| Skarve | skarve-array | Decoded NumPy pixels with an Arrow geometry table. | 21 | 0 | 0 |
| Skarve | skarve-array-frame | Decoded NumPy pixels with a GeoDataFrame. | 18 | 0 | 0 |
| Skarve | skarve-array-xr | Eager xarray input with an Arrow geometry table. | 18 | 0 | 0 |
| Skarve | skarve-carve | Open one raster and call carve once per polygon. | 8 | 0 | 0 |
| Skarve | skarve-carve-skv | Call carve once per polygon on a compiled SKV. | 8 | 0 | 0 |
| Skarve | skarve-cog | Read the losslessly retiled COG. Charge conversion when starting from TIFF. | 64 | 0 | 0 |
| Skarve | skarve-dask | Read Zarr through xarray with Dask chunks. | 18 | 0 | 0 |
| Skarve | skarve-https-default | Fresh zonal_stats table over S3 HTTPS, up to 16 concurrent requests and a 64 KiB opening range. The adapter caps downloads and requests. | 4 | 0 | 0 |
| Skarve | skarve-https-tuned | Fresh zonal_stats table over S3 HTTPS, up to eight concurrent requests, 32 KiB opening range and small-read pages. | 4 | 0 | 0 |
| Skarve | skarve-memory | Read the TIFF with Rasterio and open a Skarve array on the session clock. | 4 | 0 | 0 |
| Skarve | skarve-preload | Direct records with pandas explicitly imported as a control. | 24 | 0 | 0 |
| Skarve | skarve-preload-skv | SKV records with pandas explicitly imported as a control. | 24 | 0 | 0 |
| Skarve | skarve-rsi | Build the RSI sidecar with ward, then open_index and measure. | 12 | 0 | 0 |
| Skarve | skarve-skv | Snapshot with summaries. The Belgian and local studies have separate builds. | 544 | 0 | 0 |
| Skarve | skarve-skv-128 | Brussels SKV with 128-pixel chunks, band layout, group 4, no predictor. | 12 | 0 | 0 |
| Skarve | skarve-skv-128d | Brussels SKV with 128-pixel chunks, band layout, group 4, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-128d1 | Brussels SKV with 128-pixel chunks, band layout, group 1, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-128d20 | Brussels SKV with 128-pixel chunks, band layout, group 20, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-128r20 | Brussels SKV with 128-pixel chunks, row groups, group 20, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-256d | Brussels SKV with 256-pixel chunks, band layout, group 4, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-skv-64 | Brussels SKV with 64-pixel chunks, band layout, group 4, no predictor. | 12 | 0 | 0 |
| Skarve | skarve-skv-64r20 | Brussels SKV with 64-pixel chunks, row groups, group 20, byte delta. | 12 | 0 | 0 |
| Skarve | skarve-xarray | Read Zarr through an xarray client. | 18 | 0 | 0 |
| stars and sf | stars-exact | In-memory stars aggregation by sf geometry with exact weights. | 3 | 0 | 0 |
| Summed-area table | numpy-direct | Axis-aligned rectangles, form the integral image on demand. | 2 | 0 | 0 |
| Summed-area table | numpy-integral | Axis-aligned rectangles, read a saved integral image. | 2 | 0 | 0 |
| terra | terra | terra 1.9-50 with the supplied CRS and exact cell area weights. | 0 | 78 | 0 |
| terra | terra-latest | terra 1.9-67 on the projected Landsat source. | 1 | 3 | 0 |
| terra | terra-latest-grid | terra 1.9-67 with a planar grid on already aligned input coordinates. | 65 | 0 | 1 |
| terra | terra-latest-grid-cdf | Planar exact coverage, lower percentiles computed in R. | 16 | 0 | 0 |
| terra | terra-latest-weights-grid | terra 1.9-67, approximate weights on an aligned planar grid. | 0 | 3 | 0 |
| Terrio | terrio | Fractional zones, explicitly request all bands. | 496 | 1 | 2 |
| Terrio | terrio-cli | Stand-alone musl command emitting features with geometry. | 28 | 0 | 0 |
| Terrio | terrio-cog | Fractional extraction on the converted COG. | 64 | 0 | 0 |
| Terrio | terrio-lazy | Open a lazy Terrio raster once for 25 separate one-zone queries. | 4 | 0 | 0 |
| Terrio | terrio-reducer | Construct a reusable ZonalReducer for the four aligned grids. | 8 | 0 | 0 |
| xvec | xvec-feature | Eager xarray with exactextract, feature traversal. | 18 | 0 | 0 |
| xvec | xvec-raster | Eager xarray with exactextract, raster traversal. | 18 | 0 | 0 |
| zonal for R | zonal-r | Build exactextractr weights on the clock. Apply zone_by_weights to four building layers, jointly or in succession. | 8 | 0 | 0 |

## Which comparisons still describe the earlier build?

This inventory counts scheduled settings in each study, including exclusions and repeats on different hosts. A zero in the new column means no new observation in this study. The initial observations remain visible in the [original inventory](METHODS.md). The list covers timed series. See [separate checks](tables/RECHECK_VALIDATION.md) and [selected bands](tables/RECHECK_BANDS.md) for additional diagnostics. Equal counts do not guarantee the same host, eligibility, or performance. Confirmation counts depend on the trigger for each build. No time from one object is paired with a time from the other in the competitive results.

| Study | Initial settings | New settings | Scope |
| --- | --- | --- | --- |
| batch-readers | 75 | 0 | Initial only |
| belgium | 297 | 0 | Initial only |
| center | 30 | 0 | Initial only |
| cog | 105 | 0 | Initial only |
| dev | 117 | 0 | Initial only |
| features | 252 | 0 | Initial only |
| geotrellis | 56 | 0 | Initial only |
| hybrid | 4 | 0 | Initial only |
| julia | 12 | 0 | Initial only |
| million | 16 | 0 | Initial only |
| recipes | 392 | 0 | Initial only |
| retiled | 420 | 0 | Initial only |
| saga-batches | 40 | 0 | Initial only |
| saga-radius | 18 | 0 | Initial only |
| satellite | 60 | 0 | Initial only |
| spark-center | 14 | 0 | Initial only |
| spark-touch | 6 | 0 | Initial only |
| sql | 63 | 0 | Initial only |
| sql-first | 8 | 0 | Initial only |
| sql-touch | 8 | 0 | Initial only |
| terrain | 288 | 0 | Initial only |
| touch | 12 | 0 | Initial only |
| arrivals | 40 | 40 | Both |
| bundle | 40 | 40 | Both |
| carve | 88 | 88 | Both |
| carve-interactive | 36 | 36 | Both |
| cold | 30 | 30 | Both |
| confirm | 30 | 30 | Both |
| decoded | 294 | 294 | Both |
| decoded-five | 64 | 64 | Both |
| decoded-r | 30 | 30 | Both |
| default-geo | 35 | 35 | Both |
| default-satellite | 8 | 8 | Both |
| defaults | 27 | 27 | Both |
| environment | 100 | 100 | Both |
| features-cli | 126 | 126 | Both |
| fixed | 336 | 336 | Both |
| full | 360 | 360 | Both |
| higher | 176 | 176 | Both |
| http-0 | 10 | 10 | Both |
| http-20 | 10 | 10 | Both |
| http-tuned-0 | 10 | 10 | Both |
| http-tuned-20 | 10 | 10 | Both |
| imports-cold | 42 | 42 | Both |
| imports-warm | 216 | 216 | Both |
| interactive | 22 | 22 | Both |
| layouts | 156 | 156 | Both |
| live | 32 | 32 | Both |
| more-r | 77 | 77 | Both |
| more-r-five | 20 | 20 | Both |
| native | 224 | 224 | Both |
| native-cli | 112 | 112 | Both |
| nested | 405 | 405 | Both |
| operators | 126 | 126 | Both |
| owned | 112 | 112 | Both |
| page-cache | 126 | 126 | Both |
| percentiles | 224 | 224 | Both |
| pip-readers | 90 | 90 | Both |
| planar | 196 | 196 | Both |
| population | 168 | 168 | Both |
| prepared | 30 | 30 | Both |
| primary | 180 | 180 | Both |
| rectangles | 18 | 18 | Both |
| repeat-owned | 60 | 60 | Both |
| repeat-tiles | 95 | 95 | Both |
| resident | 33 | 33 | Both |
| response | 48 | 48 | Both |
| rss | 42 | 42 | Both |
| rust | 364 | 364 | Both |
| sampling | 27 | 27 | Both |
| scale | 32 | 32 | Both |
| scale-cpu | 40 | 40 | Both |
| service | 18 | 18 | Both |
| sessions | 120 | 120 | Both |
| sparse | 168 | 168 | Both |
| stress | 10 | 10 | Both |
| strips | 324 | 324 | Both |
| temporal | 180 | 180 | Both |
| tiles | 210 | 210 | Both |
| transfer | 360 | 360 | Both |
| zarr-default-shard | 24 | 24 | Both |
| zarr-http-shard | 24 | 24 | Both |
| zarr-http-v2 | 24 | 24 | Both |
| zarr-http-v3 | 24 | 24 | Both |
| zarr-shard | 48 | 48 | Both |
| zarr-v2 | 36 | 36 | Both |
| zarr-v3 | 36 | 36 | Both |
| zonal-arrivals | 16 | 16 | Both |
| zonal-bundle | 16 | 16 | Both |

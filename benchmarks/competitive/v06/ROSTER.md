# Which reader ran?

[All decisions by reader and clock](export/by-rival.csv) · [Reader keys](export/readers.csv) · [Registered claims](REGISTERED.md) · [Setup included](SPECIALISTS.md) · [Detailed exclusions](ELIGIBILITY.md)

## Formal comparisons by rival

Wins and losses refer to Skarve. Each row uses the simultaneous bounds for its own family. The last column counts all paired medians where the rival was over 5% faster. It overlaps the verdict columns. The registered comparison uses the selected stage, with SKV conversion priced separately. Fixed and arrivals use the TIFF plan after four calls, including construction on both sides.

| Panel | Rival | Target | Slots | Eligible | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| arrivals | extractrs-ram | plan | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 |
| arrivals | geohalo-ram | plan | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 |
| arrivals | terrio-reducer | plan | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 |
| fixed | extractrs-ram | plan | 14 | 14 | 13 | 1 | 0 | 0 | 0 | 1 |
| fixed | geohalo-ram | plan | 14 | 14 | 14 | 0 | 0 | 0 | 0 | 0 |
| fixed | terrio-reducer | plan | 14 | 14 | 14 | 0 | 0 | 0 | 0 | 0 |
| registered | cogzilla | skarve | 18 | 16 | 16 | 0 | 0 | 0 | 2 | 0 |
| registered | cogzilla | skarve-skv | 18 | 16 | 16 | 0 | 0 | 0 | 2 | 0 |
| registered | exact-feature | skarve | 18 | 18 | 18 | 0 | 0 | 0 | 0 | 0 |
| registered | exact-feature | skarve-skv | 18 | 18 | 18 | 0 | 0 | 0 | 0 | 0 |
| registered | exact-raster | skarve | 18 | 18 | 18 | 0 | 0 | 0 | 0 | 0 |
| registered | exact-raster | skarve-skv | 18 | 18 | 18 | 0 | 0 | 0 | 0 | 0 |
| registered | exactextractr | skarve | 18 | 18 | 18 | 0 | 0 | 0 | 0 | 0 |
| registered | exactextractr | skarve-skv | 18 | 18 | 18 | 0 | 0 | 0 | 0 | 0 |
| registered | gdal-feature | skarve | 18 | 18 | 17 | 0 | 0 | 1 | 0 | 0 |
| registered | gdal-feature | skarve-skv | 18 | 18 | 17 | 0 | 0 | 1 | 0 | 0 |
| registered | gdal-raster | skarve | 18 | 18 | 17 | 1 | 0 | 0 | 0 | 1 |
| registered | gdal-raster | skarve-skv | 18 | 18 | 17 | 1 | 0 | 0 | 0 | 1 |
| registered | terra | skarve | 18 | 0 | 0 | 0 | 0 | 0 | 18 | 0 |
| registered | terra | skarve-skv | 18 | 0 | 0 | 0 | 0 | 0 | 18 | 0 |
| registered | terrio | skarve | 18 | 18 | 18 | 0 | 0 | 0 | 0 | 0 |
| registered | terrio | skarve-skv | 18 | 18 | 18 | 0 | 0 | 0 | 0 | 0 |

## All external settings

Each key identifies one implementation and input method. Several settings can use the same project. This inventory includes custom computation methods, prebuilt files and diagnostic adapters. The counts here include every configuration in both registered stages where applicable. One configuration can supply multiple paired contrasts. The separate [long diagnostic](LONG.md) reuses the same operator keys.

The [Python](../env/wheels/py.lock), [GDAL](../env/gdal-linux-64.lock), [R](../env/r-linux-64.lock) and [operator](../env/wheels/operators.lock) locks pin Terrio 0.15.0, exactextract 0.3.0, GDAL 3.13.4 for Python, exactextractr 0.10.1, GeoHalo 2.2.0 and extractrs 0.1.3. See the [archived sources](../env/sources.json), [Rust coverage versions](../coverage_trials/Cargo.toml), [second Rust build](../coverage_current/Cargo.toml), [cbr](../env/cbr.sh), [zonal](../env/zonal.sh), [Fiona](../env/wheels/fiona.lock) and [R worker](../worker.R) for the other builds and settings.

| Project | Reader key | Eligible / attempted | Panels | Method |
|---|---|---:|---|---|
| GDAL burn | burn-parquet | 14 / 14 | sparse | Build a pixel intersection table and aggregate in the call. |
| GDAL burn | burn-parquet-index | 14 / 14 | sparse | Use a previously stored Parquet intersection table. |
| burnscars | burnscars | 14 / 14 | coverage | Rust coverage library in a common Python extension with identical window inputs. |
| cbr | cbr | 14 / 14 | coverage | R bindings using the 0.3.1 Rust core, wk input and the common R sum reducer. |
| Cogzilla | cogzilla | 81 / 111 | belgium, known, primary, registered, startup, unseen | Native request with exact intersections and planar mean from sum and count. |
| Cogzilla | cogzilla-blocks | 16 / 16 | blocks | Plan native block partitions, read each piece and combine selected bands. |
| Cogzilla | cogzilla-cog | 14 / 14 | indexes | Full-resolution extraction on the converted COG using a private context. |
| Cogzilla | cogzilla-columns | 16 / 18 | positions | Multi-band request. Resolve column names by source band or request position. |
| Cogzilla | cogzilla-per-band | 16 / 18 | positions | Issue one request per band in order, preserving a single open reader. |
| controlledburn | controlledburn | 14 / 14 | coverage | R sparse fractional coverage and reduction. |
| controlledburn-rs | controlledburn-033 | 14 / 14 | coverage | 0.3.3 Rust coverage library in the same adapter with only the dependency version changed. |
| controlledburn-rs | controlledburn-rs | 14 / 14 | coverage | 0.3.2 Rust coverage library with a common Python window and reduction. |
| DuckDB Spatial | duck-spatial | 14 / 14 | sparse | Local geometric intersection SQL, independent of the Raster extension. |
| exactextract Python | exact-feature | 137 / 137 | arrivals, belgium, bundle, indexes, known, primary, registered, startup, unseen | Python API with GDAL inputs and feature-sequential traversal. |
| exactextract Python | exact-feature-cog | 14 / 14 | indexes | Converted COG, feature traversal. |
| exactextract Python | exact-raster | 129 / 137 | arrivals, belgium, bundle, indexes, known, primary, registered, startup, unseen | Python API with GDAL inputs and raster-sequential traversal. |
| exactextract Python | exact-raster-cog | 14 / 14 | indexes | Converted COG, raster traversal. |
| exactcover | exactcover | 14 / 14 | coverage | Rust coverage library in a common Python extension with identical window inputs. |
| exactextractr | exactextractr | 111 / 119 | arrivals, belgium, bundle, known, primary, registered, startup, unseen | R package 0.10.1 using compiled reductions. |
| exactextractr | exactextractr-cog | 14 / 14 | indexes | Converted COG. R package 0.10.1 using compiled reductions. |
| extractrs | extractrs | 28 / 28 | fixed, sparse | Build and apply a coverage cache inside the clock. |
| extractrs | extractrs-ram | 22 / 22 | arrivals, bundle, fixed | Reuse the coverage cache in memory. |
| GDAL raster zonal-stats | gdal-feature | 119 / 119 | arrivals, belgium, bundle, known, primary, registered, startup, unseen | Python API with GDAL inputs and feature-sequential traversal. |
| GDAL raster zonal-stats | gdal-feature-cog | 14 / 14 | indexes | Converted COG, feature strategy. |
| GDAL raster zonal-stats | gdal-feature-rows | 21 / 21 | primary, startup | GDAL Python, feature strategy, iterate output features instead of Arrow. |
| GDAL raster zonal-stats | gdal-feature-rows-cog | 14 / 14 | indexes | Converted COG. GDAL Python, feature strategy, iterate output features instead of Arrow. |
| GDAL raster zonal-stats | gdal-raster | 119 / 119 | arrivals, belgium, bundle, known, primary, registered, startup, unseen | Python API with GDAL inputs and raster-sequential traversal. |
| GDAL raster zonal-stats | gdal-raster-cog | 14 / 14 | indexes | Converted COG, raster strategy. |
| GDAL raster zonal-stats | gdal-raster-rows | 21 / 21 | primary, startup | GDAL Python, raster strategy, iterate output features instead of Arrow. |
| GDAL raster zonal-stats | gdal-raster-rows-cog | 14 / 14 | indexes | Converted COG. GDAL Python, raster strategy, iterate output features instead of Arrow. |
| GeoHalo | geohalo | 28 / 28 | fixed, sparse | Compute coverage and apply it to the input values inside the clock. |
| GeoHalo | geohalo-npz | 22 / 22 | arrivals, bundle, fixed | Build, serialize, reload and verify the sparse operator, then apply. |
| GeoHalo | geohalo-ram | 22 / 22 | arrivals, bundle, fixed | Reuse the in-memory operator for the same zones and grid. |
| GEOS GridIntersection | geos-grid | 14 / 14 | sparse | Custom C++ grid intersection recipe with GDAL input. |
| gridburn | gridburn | 14 / 14 | coverage | R sparse grid weighting and reduction. |
| Summed-area table | numpy-direct | 2 / 2 | indexes | Axis-aligned rectangles, form the integral image on demand. |
| Summed-area table | numpy-integral | 2 / 2 | indexes | Axis-aligned rectangles, read a saved integral image. |
| pixtract | pixtract | 14 / 14 | sparse | Python wrapper with controlledburn coverage. |
| Boundary integral | prefix-direct | 14 / 14 | indexes | Sum-only boundary integration, form row prefixes during the call. |
| Boundary integral | prefix-direct-cog | 14 / 14 | indexes | Read the converted COG and form row prefixes inside each request. |
| Boundary integral | prefix-map | 14 / 14 | indexes | Sum-only boundary integration on a mapped row-prefix file. |
| exactextract Python | rio-arrow-feature | 18 / 18 | indexes | Rasterio and GeoPandas via pyogrio with Arrow, no osgeo bindings, feature traversal. |
| exactextract Python | rio-arrow-raster | 18 / 18 | indexes | Rasterio and GeoPandas via pyogrio with Arrow, no osgeo bindings, raster traversal. |
| exactextract Python | rio-fiona-feature | 18 / 18 | indexes | Rasterio and Fiona, no osgeo bindings, feature traversal. |
| exactextract Python | rio-fiona-raster | 18 / 18 | indexes | Rasterio and Fiona, no osgeo bindings, raster traversal. |
| exactextract Python | rio-pyogrio-feature | 18 / 18 | indexes | Rasterio and GeoPandas via pyogrio, no osgeo bindings, feature traversal. |
| exactextract Python | rio-pyogrio-raster | 18 / 18 | indexes | Rasterio and GeoPandas via pyogrio, no osgeo bindings, raster traversal. |
| terra | terra | 0 / 18 | registered | terra 1.9-50 with the supplied CRS and exact cell area weights. |
| terra | terra-grid | 85 / 93 | belgium, known, primary, startup, unseen | terra 1.9-50 with a planar grid on aligned coordinates. |
| terra | terra-grid-cog | 14 / 14 | indexes | Converted COG. terra 1.9-50 with a planar grid on aligned coordinates. |
| terra | terra-latest-grid | 14 / 14 | coverage | terra 1.9-67 with a planar grid on already aligned input coordinates. |
| Terrio | terrio | 153 / 161 | arrivals, belgium, bundle, coverage, fixed, known, primary, registered, sparse, startup, unseen | Fractional zones with explicit band requests. |
| Terrio | terrio-cog | 14 / 14 | indexes | Fractional extraction on the converted COG. |
| Terrio | terrio-reducer | 22 / 22 | arrivals, bundle, fixed | Build ZonalReducer for the ordered zones and apply it to each raster. |
| zonal for R | zonal-r | 8 / 8 | arrivals, bundle | Build exactextractr weights on the clock. Apply zone_by_weights to four building layers, jointly or in succession. |

# When a specialized implementation is faster

A general-purpose reader must handle changing grids, geometries, cell values and requested statistics. Fixing some of those inputs can change which algorithm is competitive. This part of the [evaluation](COMPETITIVE_RESULTS.md) compares narrower methods on their supported calculations, including the cost and lifetime of reusable data. Timings refer to the [first v0.5.0 candidate](CANDIDATE.md). A result for one sum, API or pixel rule cannot establish a general lead.

All comparisons here are exploratory. Each reader must first pass the relevant answer gate. The [full setting tables](tables/ALTERNATIVES.md) retain unsupported calls, incorrect results and failed jobs as well as comparable times. The [separate pixel-rule review](PIXEL_RULES.md) covers center, touched and sampled approaches.

## A different index for population sums

When the samples stay fixed, we can integrate them along the edges of a new polygon. The [row-prefix implementation](boundary_sum.py) stores a running sum for each raster row. It splits each edge at the grid lines. The running sum varies linearly inside a piece. Multiplying its midpoint value by the signed change in height gives the integral for that piece. Traversing all the rings with their correct orientation then gives the planar fractional sum, including holes. Invalid cells contribute zero. The same calculation can build just the rows needed from an ordinary TIFF on demand.

This independent control passed all seven single-band sums on both [public runners](https://github.com/FlorentCf/skarve/actions/runs/52071282322). It has a narrower contract than SKV. Rebuilding is necessary when samples change. A running total in Float64 can lose precision when terms cancel, scratch arrays can grow with the number of grid crossings, and this implementation only answers sums.

The four-CPU comparison below used [A, AMD EPYC 9V45](https://github.com/FlorentCf/skarve/actions/runs/52071282322/job/161006476748) and [B, AMD EPYC 7763](https://github.com/FlorentCf/skarve/actions/runs/52071282322/job/161006477066). Times are milliseconds. The last column compares the **already built** row table with the **already built** SKV. The final user still pays both the build and the query when starting from scratch.

| Request | Runner | Direct Skarve | SKV | Mapped row table | Table / SKV |
|---|---|---:|---:|---:|---:|
| 30 km | A | 55.59 | 4.30 | 3.56 | 0.822 [0.793, 0.835] |
| 30 km | B | 96.16 | 6.07 | 4.15 | 0.682 [0.673, 0.705] |
| 12 road catchments | A | 59.41 | 9.87 | 7.28 | 0.737 [0.710, 0.906] |
| 12 road catchments | B | 101.56 | 14.22 | 9.33 | 0.657 [0.648, 0.676] |
| 256 stores | A | 48.15 | 20.97 | 18.06 | 0.861 [0.842, 0.882] |
| 256 stores | B | 82.15 | 32.46 | 24.38 | 0.750 [0.732, 0.764] |

**Cost to deploy.** The Djibouti table took 80.77 / 108.11 ms to build and occupied 32.44 MiB. SKV took 180.21 / 258.09 ms and occupied 8.50 MiB. At 30 km the process peaks were roughly 255 MiB for the mapped table and 51 MiB for SKV. Those peaks include the language runtime and imported libraries. The [total-cost model](data/export/all_in.csv) prices 14 methods within each job. The mapped table was cheapest from the sixth 30 km query on both machines, from road batch 8 / 6, and from store batch 7 / 6. SKV never had the lowest total for those three requests in this experiment.

**When that changes.** At 3 km SKV had a shorter query time. Including the two builds, the row table had the lowest cost only at calls 26–63 on A and 15–118 on B. SKV took over at call 64 / 119. For the H3 batch the long-run leader changed with CPU allowance. The mapped table led from batch 4 / 3 on one CPU, SKV from batch 12 / 10 on four. The [workload mix](HORIZON.md#several-kinds-of-request-before-the-next-raster-update) also matters. Other experiments assess [an already tiled input or a paid conversion](tables/FORMATS.md).

**Third worker.** An [independent 6975P-C](data/rc/public/geometry) put the same four-CPU row table ahead from use 6 for 30 km, 6 for roads and 6 for stores. Its query medians were 3.64, 7.79 and 19.61 ms against SKV at 4.77, 10.97 and 24.85 ms. The retail paired ratio was 0.797 [0.743, 0.819]. Building the table took 102.37 ms, versus 189.75 ms for SKV. For 3 km the row table led from use 15 through 86 and SKV thereafter. For H3 the row table led from use 3 on one CPU. On four CPUs SKV led from use 8. This same directional pattern across three machines supports a real advantage for a narrow population-sum contract. It does not answer which index wins on more statistics.

## When the polygons are fixed

A raster index is useful when the pixels are stable and locations change. A coverage matrix reverses that assumption. It stores which pixels contribute to each zone on a specific grid. An application can reuse it when samples change, provided it respects each raster's validity mask. It has a different lifetime and invalidation rule from SKV.

This [four-CPU Xeon 6973P-C study](https://github.com/FlorentCf/skarve/actions/runs/52092395055) compared 18 paths over seven requests. Each measured file query includes reading the raster. The [operator adapters](operators.py) use fractional cell coverage. GeoHalo's spherical correction was disabled. The reduction reads samples in the order expected by its stencil. We charged construction for each unprepared call and used [three separate builds](operator_builds.py) for the retained variants. The RAM plans occupy process memory. A zero-byte disk charge does not imply they are free.

**Rwanda, 416 areas.** All 1,764 calls across the seven tasks passed, including warm-ups. Here are the admin query medians and the extra build cost for prepared cases, in ms. The GeoHalo NPZ includes the window description. The burn reader is the Parquet-based GDAL path.

| Four CPUs | Construct on this call | Query with plan | Plan build | Stored bytes |
|---|---:|---:|---:|---:|
| Skarve direct / SKV | 23.10 | 22.78 | 6.22 | 121,705 |
| GeoHalo, RAM | 60.31 | **1.96** | 83.31 | In process |
| GeoHalo, NPZ | 60.31 | 4.81 | 87.46 | 492,149 |
| extractrs, RAM | 25.15 | 2.17 | 36.03 | In process |
| GDAL BURN, Parquet | 26.71 | 8.50 | 45.57 | 147,790 |
| pixtract | 36.86 | — | — | — |

The GeoHalo RAM / SKV paired query ratio was **0.085 [0.079, 0.088]**. Even with reopening, NPZ / SKV was 0.201 [0.190, 0.231]. The respective process peaks were 312, 290 and 61 MiB for RAM, NPZ and SKV. The cheapest admin totals among all 18 paths went from burnscars (16.25 ms per call) through use 2 to extractrs RAM at uses 3–225 and GeoHalo RAM beyond. A shift of a few tenths of a millisecond can move that last boundary far.

The administrative result is unusual. SKV outpaced the retained geometry plans by query median on every other case here. On the roads, extractrs RAM briefly led the all-in costs on use 7, GeoHalo RAM on 8–19 and SKV thereafter. Repeated identical calls are a pricing exercise. [Changing rasters](#four-different-rasters-on-one-grid) test a reason to run the operation again even when the polygons stay fixed.

### Does the result transfer to another CPU?

A [matched replication](https://github.com/FlorentCf/skarve/actions/runs/52058633079) added a Xeon 6973P-C and an EPYC 9V74. All 4,704 calls including warm-ups [passed](data/actions/52061436515.json). The same two distinctions matter on each machine.

* **One use.** Even constructing weights on the clock, extractrs completed the 416-area Rwanda task on one CPU in 27.59 and 26.29 ms. Direct Skarve took 44.16 and 43.79 ms respectively. The paired ratios were 0.626 [0.622, 0.635] and 0.600 [0.573, 0.611]. At four CPUs direct Skarve was faster by median on both machines. The paired ratios were 1.117 [1.079, 1.145] and 1.099 [1.004, 1.127].
* **Fixed weights.** On the same task at four CPUs an in-memory GeoHalo stencil took **2.15 and 1.66 ms** against SKV at 25.09 and 23.81 ms. The ratios to SKV were 0.092 [0.078, 0.097] and 0.067 [0.059, 0.075]. That is a large advantage on a valid but restricted problem. Four-CPU process peaks for GeoHalo were about 310 MiB versus 61 MiB for SKV. Reopening its 492,149-byte on-disk plan raised GeoHalo to 4.98 and 4.53 ms.

The fastest steady query did not buy the cheapest second answer. At four CPUs GeoHalo's in-memory construction cost 88.30 and 97.77 ms. The extractrs memory plan cost 35.70 and 37.59 ms, then 2.42 and 1.96 ms per query. [Pricing every alternative together](data/export/all_in.csv), extractrs in memory led from use 2 through 196 on Intel and 2 through 200 on AMD. The GeoHalo plan led beyond that. These thresholds extrapolate small differences between medians. A changed grid or changed polygons invalidates both plans. A changed raster invalidates SKV. With an identical request on identical data, caching the final answer is an additional option.

The outcome depends on geometry. At four CPUs SKV had a lower query median than either retained operator on **all six other workloads on both hosts**. On the road batch, however, extractrs in memory had the lowest modeled total on uses 3–7 on both machines, followed by GeoHalo through use 19 on Intel and 52 on AMD. A service that discards its weights on restart needs the rebuild or reopening cost. See [all settings](tables/REPLICAS.md).

## Four different rasters on one grid

**Terrio's incremental reducer is a strong choice when new values arrive.** Skarve had the lowest median for all four administrative layers provided together, but Terrio's ZonalReducer had the lowest median in every successive-delivery case. This is a more realistic test of geometry reuse than repeatedly asking for the same answer.

[Four Rwandan building layers](data/definitions/building_sources.json) share one grid. Count, perimeter, surface and volume have 840,629, 1,058,488, 1,003,959 and 999,912 valid samples. These are four variables from 2023 used to model changing values. Each engine must respect each layer's mask. The [public Xeon 6975P-C experiment](https://github.com/FlorentCf/skarve/actions/runs/52090227207) supplied the same files at the start of every trial. It charges the construction of any plan and every valid-sample reduction. A bundle can use all four files at once. In the successive case the previous answer must be materialized before the next file is opened. No plan survives to the next trial. All 1,568 calls across the two rosters passed.

| Zones and delivery | CPUs | Skarve | Terrio | Terrio reducer | GeoHalo | extractrs | Best of GDAL and exactextract |
|---|---:|---:|---:|---:|---:|---:|---|
| 416, bundle | 1 | 257.74 | 321.14 | 313.88 | 705.04 | 555.27 | exactextract raster 465.30 |
| 416, bundle | 4 | 121.30 | 138.71 | 153.11 | 639.66 | 478.21 | exactextract raster 368.37 |
| 416, successive | 1 | 376.09 | 823.19 | 320.63 | 689.38 | 550.55 | GDAL feature 892.79 |
| 416, successive | 4 | 212.00 | 351.54 | 152.74 | 666.22 | 482.02 | GDAL raster 863.43 |
| 4,096, bundle | 1 | 245.63 | 224.51 | 207.91 | 636.25 | 392.43 | GDAL feature 333.16 |
| 4,096, bundle | 4 | 135.21 | 103.52 | 128.29 | 539.35 | 264.29 | exactextract raster 312.04 |
| 4,096, successive | 1 | 287.47 | 411.07 | 212.91 | 644.80 | 396.91 | GDAL feature 249.22 |
| 4,096, successive | 4 | 156.90 | 194.81 | 132.10 | 542.47 | 266.62 | GDAL raster 285.09 |

These are median ms for **all four** layers, including the first answer. On four CPUs for the 416 areas, Terrio reducer / Skarve changed from 1.266 [1.260, 1.295] in the bundle to 0.722 [0.707, 0.734] on arrivals. The reciprocal cost of waiting is visible in the [cumulative observations](data/export/arrivals.csv). At successive deliveries, Skarve had taken 52.94, 106.62, 159.06 and 212.00 ms against 90.98, 111.70, 131.79 and 152.74 for the reducer. For boxes the corresponding clocks were 39.75, 79.37, 118.19 and 156.90 versus 57.39, 82.32, 106.70 and 132.10.

The reducer first undercut Skarve on the third layer for both four-CPU cases and for the one-CPU administrative case. For one-CPU boxes it did so on the second. It held each observed advantage through layer four. Against the fastest external reader without an operator at four files, the respective first cheaper layers were 2, 2, 1 and 3. Neither GeoHalo nor extractrs undercut Skarve in these observed prefixes. No projection past delivery four follows. Restricting the job to a single file can make the operator startup decisive.

For boxes on four CPUs **ordinary Terrio** won the bundle by median. Its paired ratio to Skarve was 0.758 [0.742, 0.780]. On successive one-CPU boxes even GDAL feature had an advantage over Skarve at 0.865 [0.856, 0.871]. The [R zonal control](zonal_grid.R) separately measured a workflow with a reusable in-memory weight grid. Four-CPU times were 3,507 / 5,625 ms for 416 areas and 8,336 / 10,096 ms for boxes, bundle / successive. In that block Skarve took 119 / 211 and 135 / 156 ms respectively. The [full comparison](tables/FILES.md) includes the direct exactextractr control and missing-data checks.

## Rectangles only

For 4,096 unrotated boxes the [summed-area method](rectangles.py) verifies the geometry and integrates a piecewise-constant surface using just four interpolated prefix values per box. This specialization cannot answer an arbitrary irregular boundary. The [public control](data/rc/public/methods/measured/rectangles) includes NumPy building on the fly and a memory-mapped integral built once. All 252 calls passed.

* On one CPU, **mapped NumPy led the steady queries** at 42.40 ms versus SKV 47.69, GDAL feature 57.99, direct Skarve 71.14 and NumPy on the fly 155.87. The paired mapped / SKV ratio was 0.889 [0.883, 0.894]. A 139.66 ms build made it cheapest among all nine tested settings from use 9. The integral occupied 42,073,803 bytes and its worker peak reached 257 MiB. SKV occupied 2,314,771 bytes and peaked at 57 MiB.
* On four CPUs SKV took 25.67 ms, direct 38.64, mapped 42.12 and NumPy on the fly 130.57. SKV cost 80.82 ms to build and led all totals from use 7. The 136.17 ms mapped build could never be repaid against direct Skarve at these medians.

A constant number of lookups per rectangle does not give a free first query.

## Integrating a coverage library

A team that controls the input reader and output format can assemble a sum-only reducer from a library. Each [public file comparison](https://github.com/FlorentCf/skarve/actions/runs/52071282322) includes file opening, reading the selected spatial window, geometry handling and the final reduction. All these exercises keep an imported runtime warm. The following comparisons use four CPUs.

**GEOS.** The [C++ adapter](geos_grid.cpp) opens both files, shares a union-window read, computes fractional coverage for each polygon with `GEOSGridIntersectionFractions_r` and divides independent polygons between OpenMP workers. At 416 reporting areas it took 10.80 / 17.29 ms on A / B, compared with direct Skarve at 18.59 / 29.47 ms and indexed at 18.59 / 29.06 ms. The ratios to direct were 0.580 [0.557, 0.597] and 0.582 [0.521, 0.599]. Against SKV they were 0.584 [0.570, 0.596] and 0.592 [0.522, 0.609]. On the road batch even the upper endpoints against direct were below 0.32. SKV had a shorter query there. This pattern gives an application developer a reason to test one union-window read on a dense batch. Widely separated zones can make that same read unnecessarily large.

**DuckDB Spatial.** The [SQL query](planar.py) spatially joins polygons to 8 × 8 blocks in grid coordinates. It takes the sum of each fully covered block and clips the boundary cells. File loading and Arrow block preparation count. The public jobs used DuckDB 2.0.1 with the installed Spatial extension and an open connection. All results matched the reference. Direct Skarve had the lower median in all 28 comparisons across seven cases, two budgets and two runners. The gap was much smaller at 3 km (22.61 / 30.37 ms for SQL against 16.57 / 29.07 for direct) than at 416 reporting areas (721.42 / 1,152.26 ms for SQL). A warehouse with preloaded blocks, different SQL or a native raster extension could have different costs. This query does not measure those systems.

**A third comparison.** The [Xeon 6975P-C measurements](https://github.com/FlorentCf/skarve/actions/runs/52090216991) kept the same warm file boundary. All 2,744 attempts in the 14-method group passed. On four CPUs the GEOS adapter took 12.58 ms on admin versus 25.85 direct and 22.82 indexed. GEOS / SKV was 0.547 [0.489, 0.561]. The road request took 26.47 ms, 0.373 [0.364, 0.379] of direct. Here the SQL formulation took 27.26 and 882.18 ms for 3 km and admin. See [the full roster](tables/ALTERNATIVES.md).

## Rust coverage libraries and the cbr R binding

The [version check](https://github.com/FlorentCf/skarve/actions/runs/52073626015) ran 13 methods on all seven single-band sums with one and four CPUs. [Every one of 5,096 planned slots](data/actions/52075303794.json) including warm-ups passed. GitHub listed controlledburn 0.3.2 as its latest formal release. The registry also had 0.3.3, so we measured both. The two locks differ only in that crate and its checksum. The [same extension source](coverage_trials/src/lib.rs) supplies the file adapters through [these Python calls](sparse_trials.py). [cbr](burn.R) takes a separate R path using its own locked 0.3.1 core. Its timings include different conversion and reduction work.

**Rwanda, 416 reporting areas.** These medians include input handling and one sum per feature. All five additional coverage paths had a lower median here than both direct and indexed Skarve at both budgets on both hosts. In all 40 paired comparisons the upper pointwise bound on the alternative / Skarve time ratio was below 0.914. In the rest of these seven workloads none of these five methods had a lower median than SKV. Preparation is outside this clock.

| Runner | CPUs | Direct | SKV | controlledburn 0.3.2 | 0.3.3 | burnscars | exactcover | cbr |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| [Intel 6975P-C](https://github.com/FlorentCf/skarve/actions/runs/52073626015/job/161013871782) | 1 | 40.59 | 42.02 | 18.23 | 19.57 | 19.71 | 22.14 | 22.01 |
| Intel | 4 | 23.24 | 22.86 | 16.86 | 15.55 | 15.70 | 16.36 | 19.73 |
| [AMD 7763](https://github.com/FlorentCf/skarve/actions/runs/52073626015/job/161013871994) | 1 | 52.32 | 54.39 | 23.13 | 23.41 | 25.26 | 27.29 | 27.29 |
| AMD | 4 | 33.66 | 33.00 | 19.81 | 19.89 | 17.95 | 18.38 | 25.00 |

On one CPU controlledburn 0.3.2 took 0.450 [0.441, 0.457] and 0.440 [0.439, 0.461] of direct Skarve's time. On four CPUs 0.3.3 took 0.654 [0.586, 0.675] and 0.603 [0.573, 0.674]. Across all seven tasks the two versions' marginal medians were within 5% of each other in 26 of 28 settings when measured relative to 0.3.2. That is a descriptive sensitivity check. Process peaks on this administrative workload at four CPUs were roughly 273–274 MiB with the Python coverage recipes, 267 MiB for cbr and 61 MiB for either Skarve path. The Python and R libraries contribute to those peaks.

The road batch shows a different trade-off. On four CPUs exactcover took 0.377 [0.370, 0.381] and 0.275 [0.272, 0.283] of direct Skarve's time. The same calls took 2.421 [2.367, 2.496] and 1.977 [1.944, 2.021] times the SKV query. A single-pass application and one with a prepared raster may rationally choose different readers.

### Separate R and Rust adapters

A [third public study](https://github.com/FlorentCf/skarve/actions/runs/52092389980) included R controlledburn and gridburn. These are independent R paths. The controlledburn-rs, burnscars and exactcover paths use the same Python extension boundary, a padded union window and valid samples, with the time to read, convert, calculate overlaps and reduce included. All 2,352 calls passed. Four-CPU median ms on a Xeon 6975P-C appear below.

| Case | Direct | SKV | controlledburn-rs | burnscars | exactcover | R controlledburn | R gridburn |
|---|---:|---:|---:|---:|---:|---:|---:|
| 3 km | 20.74 | 2.14 | 13.04 | 13.15 | 12.94 | 18.00 | 17.97 |
| 30 km | 67.61 | 4.86 | 24.41 | 23.70 | 26.33 | 32.72 | 37.30 |
| Roads | 72.67 | 11.15 | 29.23 | 28.02 | 27.28 | 46.81 | 49.72 |
| 256 stores | 58.48 | 25.09 | 50.01 | 49.67 | 48.56 | 216.18 | 244.09 |
| Admin | 24.00 | 23.85 | 16.82 | 17.12 | 16.38 | 29.34 | 42.34 |
| H3 | 110.96 | 19.92 | 75.01 | 73.47 | 66.71 | 335.01 | 370.83 |
| Boxes | 28.61 | 19.02 | 73.38 | 73.65 | 56.24 | 411.53 | 299.39 |

On one CPU the admin controlledburn-rs / direct ratio was 0.479 [0.470, 0.484] and R controlledburn / direct was 0.718 [0.707, 0.768]. At four CPUs exactcover / SKV was 0.690 [0.613, 0.713]. For 30 km, burnscars / direct was 0.353 [0.340, 0.359]. These comparisons include language and I/O costs and cannot isolate a polygon kernel.

## PostGIS Raster with an open connection

A team with rasters already loaded into PostGIS can have a very different starting point from a file user. The [one-CPU test](https://github.com/FlorentCf/skarve/actions/runs/52093718341) used PostgreSQL 19, PostGIS Raster 3.7.1 and GEOS 3.15.1 on a Xeon 6975P-C. The [SQL worker](postgis.py) reads the GeoPackage and provides geometry and IDs over a local connection to an already running database. The query can use prepared tile footprints, tile sums and a GiST index. The file readers use a warm process and open their data for each request. All 882 calls passed.

| One CPU, ms | Direct | SKV | PostGIS 64 | PostGIS 128 | Best external without a load |
|---|---:|---:|---:|---:|---|
| 3 km | 20.15 | 1.86 | 4.88 | 4.87 | Terrio 9.56 |
| 30 km | 65.97 | 4.68 | 16.67 | 31.58 | Terrio 33.83 |
| 12 drive times | 70.74 | 11.28 | 89.05 | 103.42 | GDAL feature 50.27 |
| 416 areas | 40.36 | 42.11 | 130.85 | 121.38 | GDAL feature 26.98 |
| 256 stores | 91.18 | 32.93 | 476.07 | 445.85 | Terrio 70.56 |
| H3 | 97.01 | 44.22 | 1,077.58 | 1,012.42 | Terrio 86.59 |
| Boxes | 53.00 | 35.96 | 1,028.20 | 1,030.87 | GDAL feature 44.01 |

**Where SQL has an advantage.** PostGIS with 64-pixel tiles took 0.246 [0.236, 0.260] and 0.252 [0.252, 0.262] of the time of unindexed Skarve on the two disks. Against SKV the SQL ratios were 2.819 [2.532, 2.913] and 3.609 [3.497, 3.747]. At 30 km PostGIS-64 recorded 13.25 ms of combined client and backend CPU, with client and server high-water marks of 221.22 and 89.31 MiB. The backend includes shared mappings and uses tick-resolution CPU counters. Adding the two memory peaks would double-count some pages.

The Djibouti import at 64 / 128 pixels cost 344.00 / 337.63 ms and occupied 11,976,704 / 10,977,280 bytes. This includes the [load and index](postgres.sh), whole-tile summaries and analysis. Server startup, maintenance and cluster logs are outside this model. Compared only to Terrio, the smaller tiles repay at 74 / 21 calls for 3 / 30 km. A 320.11 ms SKV build repays at 42 / 11. Neither SQL configuration reaches the lowest total across the full nine-method group. A separate [fractional clipping function](clip_probe.py) missed three of six [analytic rectangles](data/definitions/clip.json) when the envelope selection removed boundary pixels. That exclusion is specific to the function.

## Desktop GIS and JVM routes

### SAGA GIS 9.8

SAGA has two distinct results here. **With the original coordinate units only the two single catchments passed the [original preflight](data/diagnostic/preflight-saga).** Five failed batches remain outside the ranking. The [sum-only adapter](saga.py) changes units uniformly to 1,024 units per pixel, points a VRT at the same pixels, computes exterior sums and subtracts holes before reassembling each ID. The [precision and ring checks](DECISIONS.md) explain this choice. It does not repair or simplify geometry. Extrema and quantiles do not compose by subtraction. A passing sum in this adapter cannot validate those operations.

The [four-CPU runner](https://github.com/FlorentCf/skarve/actions/runs/52094263390) measured complete fresh processes in a Debian container on an EPYC 7763. The clock includes conversion, command, output and recombination. All 812 scheduled calls passed, using the original SAGA form only for the two passing single polygons. Terrio had the lowest median for all seven requests in this group.

| Median ms | Direct | SKV | Terrio | SAGA with scaled rings | SAGA original |
|---|---:|---:|---:|---:|---:|
| 3 km | 186.07 | 156.61 | 60.47 | 851.90 | 1,241.29 |
| 30 km | 247.12 | 158.82 | 80.01 | 1,186.42 | 1,579.75 |
| Drive | 251.27 | 165.12 | 101.12 | 3,391.05 | Failed preflight |
| 416 areas | 184.21 | 183.45 | 96.67 | 1,413.99 | Failed preflight |
| 256 stores | 239.03 | 185.40 | 111.76 | 2,190.62 | Failed preflight |
| H3 | 318.19 | 181.88 | 121.90 | 1,736.43 | Failed preflight |
| Boxes | 199.56 | 184.53 | 132.82 | 2,082.83 | Failed preflight |

At 3 km, 212.08 ms of the 851.90 ms median path was the median for the scaled SAGA command itself. Its process peak was 101.21 MiB. Wrapper imports and file translation matter. An embedded tool or an existing SAGA session has a different cost.

### GeoTrellis 3.8.1

The [local JVM experiment](https://github.com/FlorentCf/skarve/actions/runs/52093723152) used the library’s fractional rasterizer, JTS geometry input and in-memory array tile with parallel features. Each request includes loading. This is separate from the [distributed and discrete tests](PIXEL_RULES.md). We kept one warm-up per worker and the subsequent 13 paired rounds, including any remaining JIT time. Every one of 784 calls passed. The JVM measurements on four Xeon 8573C CPUs were 224.82 ms at 3 km, 261.69 at 30 km, 4,927.97 for the roads, 2,361.91 for retail, 23,677.94 for the administrative regions, 3,215.90 for H3 and 6,921.24 for boxes.

For the administrative request this path took 789× [698, 809] as long as direct Skarve (29.79 ms), and at 3 km 8.17× [7.20, 10.00] as long (26.81 ms). This measures one way to implement a precise fractional reduction. It cannot characterize the value of a distributed, previously tiled catalog. [Per-method comparisons](tables/ALTERNATIVES.md).

## Eider with DuckDB Spatial

The [Eider 0.34.0 path](eider_query.py) uses DuckDB 1.5.2, bounding-box pushdown plus a one-cell margin, and an in-memory spatial join with cell intersections. All seven original-file requests failed at binding, with six metadata errors and one BitsPerSample error. Those seven failures and 91 subsequent unavailable slots remain in the [raw records](data/rc/public/cog). None is a measured latency.

After a lossless conversion, [all seven COG requests passed](https://github.com/FlorentCf/skarve/actions/runs/52093727950) on four Xeon 6973P-C CPUs. Eider + Spatial took 24.68 ms at 3 km, 575.21 at 30 km, 4,413.70 for roads, 3,253.40 for retail, 1,155.81 for admin, 2,722.79 for H3 and 757.67 for boxes. Reading the same COG through Skarve took 2.28, 5.84, 12.27, 28.43, 26.16, 21.71 and 20.56 ms. Terrio took 2.48 ms for the 3 km COG query. The common Djibouti conversion cost 108.19 ms. These timings include building the SQL intermediate tables. Other DuckDB routes with different data preparation have separate results.

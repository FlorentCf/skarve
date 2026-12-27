# What the earlier benchmarks establish

This audit distinguishes three questions. Did a program finish? Did it produce the requested quantity? Was it given a comparable problem and clock? Only the third question supports a speed comparison, and it requires the first two.

## Baselines and review history

[Issue 10](https://github.com/FlorentCf/skarve/issues/10) documented failures that passed the previous test suite, including wrong quantiles, a Python crash and Zarr coordinate errors. [PR 11](https://github.com/FlorentCf/skarve/pull/11) changed both functionality and performance. A binary reporting version 0.5.0 is consequently insufficient provenance. Use the full Git SHA, features and binary digest. No engine work belongs on the evaluation branch.

| Review | Consequence for this study |
|---|---|
| [12](https://github.com/FlorentCf/skarve/pull/12) and [16](https://github.com/FlorentCf/skarve/pull/16) | Input parsing and installation can change what a user experiences. Benchmark file opening, prepared geometry and fresh processes separately. |
| [13](https://github.com/FlorentCf/skarve/pull/13), [15](https://github.com/FlorentCf/skarve/pull/15) and [18](https://github.com/FlorentCf/skarve/pull/18) | Budget accounting, quantile access and full tiles have changed. Check ranks independently and report memory and timeouts. |
| [14](https://github.com/FlorentCf/skarve/pull/14) and [19](https://github.com/FlorentCf/skarve/pull/19) | Keep complete paired samples, original failures, unique zone identifiers, full band dimensions, empty results and operation-specific accuracy gates. |
| [17](https://github.com/FlorentCf/skarve/pull/17) | The Zarr fixes deserve separate validation. GeoTIFF versus SKV comparisons do not establish Zarr performance. |
| [20](https://github.com/FlorentCf/skarve/pull/20) | Combined candidate includes the preceding changes and AGY work. The initial evaluation target is [0d5a4f5](https://github.com/FlorentCf/skarve/commit/0d5a4f5fad666730b296c27f612582a77b472988). |

The initial review of the ten PRs and issue included 42 discussion comments. The review and inline-comment endpoints returned no additional submissions at that snapshot. Development notes and performance examples informed the audit. They provide no independent timing evidence here.

## Historical artifacts

The [v1 protocol](../sota/PROTOCOL.md), [baseline](../sota/results/baseline_b4cc97f/), [0.2](../sota/results/v0.2.0_50930714621/), [0.3](../sota/results/v0.3.0_51243002369/), [0.4](../sota/results/v0.4.0_51301916462/) and [working snapshot](../sota/results/) are preserved. The scale list in the prose differs from the executable list. The executable Belgian WorldCover circles are 1, 3, 10, 25 and 48 km. The earlier hexagonal grids are distinct from the actual H3 keys in the holdout. Several configurations in the design are absent from some workloads. More recent artifacts supersede the checked-in snapshots for the investigations below.

[Read-only artifact review](https://github.com/FlorentCf/skarve/actions/runs/51993114785) downloaded the original outputs **inside GitHub Actions**, checked the engine SHA and read their recorded gates and trial rows. [Review notes and file digests](data/actions/51993114785.json) contain the resulting evidence. Downloads from the evaluation machine were denied at the artifact storage endpoint. Use the original linked archives within their retention period for complete historical records. Individual artifact identifiers and ZIP digests are recorded in [data/actions](data/actions/).

| Standard run | Engine | Measured rows | Mixed NoData probe | terra on WorldCover at 10 km |
|---|---|---:|---|---|
| [51825465538](https://github.com/FlorentCf/skarve/actions/runs/51825465538) | 19fda34 | 1,265 | GDAL fractional disagreed | No gate entry |
| [51947514038](https://github.com/FlorentCf/skarve/actions/runs/51947514038) | d93da3a | 1,265 | GDAL fractional disagreed | 300 s timeout |
| [51970071655](https://github.com/FlorentCf/skarve/actions/runs/51970071655) | c526752 | 1,265 | GDAL fractional disagreed | 300 s timeout |
| [51982597873](https://github.com/FlorentCf/skarve/actions/runs/51982597873) | 0d5a4f5 | 1,265 | GDAL fractional disagreed | 300 s timeout |

All four had 40 workloads and zero repeated trial keys. In each, five measured GDAL feature calls and six measured terra calls had runtime failures. These counts do not include the separate gate timeout. No original plan file was packaged, so the review cannot certify absence of missing entire configurations. None of the 1,265 rows per run has a per-call numerical gate. There is no basis for retrospectively certifying those historical timings. The additional 0d5a4f5 standard run uses the earlier driver and predates the independent corrections.

## Numerical findings

**GDAL fractional.** Both traversals count 33 instead of 32 units of support on the synthetic `nan_and_nodata` case. The reference sum is 4,208.2078857421875. Both sum and mean become missing. A [two-by-two direct GDAL API probe](definitions.py) reduces the case to two valid values, one declared sentinel and one additional undeclared NaN. GDAL 3.13.4 counts three and emits nonfinite sum and mean before any CSV or JSON conversion. Declaring NaN as the sentinel, using just the finite sentinel, using an explicit valid-pixel mask or using all finite inputs passes the corresponding controls. The discrepancy originates in handling the extra NaN in the algorithm, with a different missing-value convention from the study. A mixed-policy failure carries no verdict on ordinary finite or appropriately masked rasters. [Observed controls](data/definitions/policies.json) and [full synthetic gate](data/definitions/synthetic.json).

**terra WorldCover.** The three recent artifacts say “Timed out after 300s”. No numerical answer was available. Treating this as a wrong statistic would misstate the evidence. The [1.9-50 implementation](https://github.com/cran/terra/blob/a6f3c4f103f1f4cf926a6894ce3af3b069a75a4d/src/rasterize.cpp#L920-L953) creates touched cells, converts cells to polygons, calculates areas, clips them and calculates areas again. That makes high cost on a multi-million-cell disk plausible. The timeout alone cannot apportion the cost among these steps, memory pressure and the adapter. The later R worker reads raw numeric codes and requests native sum aggregation for sum-only work. Averaging categorical codes has little application meaning. The benchmark uses such outputs to diagnose alignment.

**terra area definition.** A separate [width × height control](weight_probes.py) uses a unit value and a rectangle covering exactly 60% of the width and 50% of the height of one cell. The grid answer is 0.3. With EPSG:4326 at high latitude, terra 1.9-50 reports 0.31773320119. With EPSG:3857 it reports 0.31236283058. Both agree with independently computed WGS84 geodesic areas divided by full-cell areas. The [area code](https://github.com/cran/terra/blob/a6f3c4f103f1f4cf926a6894ce3af3b069a75a4d/src/distVector.cpp#L1558-L1592) can transform projected coordinates. Removing the CRS labels on two already verified co-registered objects yields 0.3 in both probes. This adapter does no reprojection or sampling. The [1.9-67 implementation](https://github.com/cran/terra/blob/3159f59b80074889b3b3bbe388db7db510cd3d9e/src/rasterize.cpp#L953-L967) also has a GEOS planar path for non-geographic coordinates. Retain all original trials but exclude known ellipsoidal weights from planar rankings, even if ordinary small-cell values pass the tolerance.

**Quantiles.** For the lower weighted inverse CDF, report the smallest observed value whose cumulative mass reaches the requested mass. The [exactextract 0.3.0 implementation](https://github.com/isciences/exactextract/blob/94f5882ad6904d9d44d9199164d671fa48dc78eb/src/weighted_quantiles.cpp) interpolates. For sorted distinct values with masses $m_i$, its zero-based knots are $i m_i + (n-1)\sum_{j<i}m_j$. Interpolate at $q(n-1)\sum_i m_i$. The [independent rational calculation](definitions.py) matches both traversals within 1.17 × 10⁻⁷ scaled error across all 72 recorded slots per traversal. The exact equality check against the lower inverse CDF differs in 49 slots and the 10⁻⁵ test still differs in 26. The 72 slots include both a median and a 50th percentile and are not independent samples. This is a definition difference. It says nothing about sums, count, extrema and means.

**Tolerance.** At a reference sum of 10 million, the primary 10⁻⁵ bound permits 100 units. That is a numerical compatibility check, insufficient as a guarantee for every downstream use. The [gate](agreement.py) also tracks maximum absolute and scaled errors and counts outside 10⁻⁹. It requires the same keys, number of rows and bands, defined values and positive-support extrema. Nulls and zero are interchangeable only for sums on independently verified empty support. The independent [GEOS oracle](oracle.py) computes overlap in pixel coordinates and uses accurate summation. The exactextract family and the GEOS grid-fraction API share implementation lineage. The reference uses direct geometric intersections with each boundary cell. Shared geometry kernels can still share errors. Inspect the analytic probes and the small exhaustive checks in [test_protocol.py](test_protocol.py).

## An aggregate can hide local changes in coverage

The [membership comparison](membership.py) reads the independently verified reference tables for center, all-touched, hybrid and planar rules. The [full differences](data/definitions/membership.json) are between definitions, with no speed interpretation. The synthetic and real tests measure different ways that coverage can change a result.

* Across 2,048 H3 zones, the fractional sum is 312,958.46. Centers give 312,981.75, a 0.0074% increase after cancellation. Summing absolute zone differences instead gives 0.160% of the total absolute reference mass. The largest absolute change in one zone is 34.37 people. Touched-cell inclusion yields 346,213.17, an increase of 10.63%. The unmasked geometry grid records 49,090 assignments beyond a single label per touched pixel.
* In the 4,096-zone lights workload, 1,666 zones have no fractional support. Centers lose five further zones. A QGIS-style fallback to fractions when zero or one valid center is found restores their support. The normalized sum of absolute differences is still 1.9055% versus 1.9057% for centers. Touched-cell inclusion gives 7.0619%.

For the zone-level median, P95 and maximum divide each absolute change by the greater of one and the absolute fractional sum. Omit only zones that have no valid support under either rule. A zero sum on valid pixels remains an observation. A different definition can be the right choice for another purpose.

## What changed in the benchmark

* The [Belgian driver revision](../sota/RUNNER_CHANGES.md) retains the original inputs and strategies. It validates every timed result, keeps failed warm-ups, saves the plan, records random order and requires actual OS cache eviction where claimed. A per-call agreement check between direct Skarve and an independent traversal can detect discrepancies. It cannot determine which result is right. For ranks, the real workload check only establishes internal consistency when the synthetic definition gate passes. Discrete outputs get structural checks only in that suite.
* Formerly the wrappers could time different parts of a job. The updated workers bring data opening into the compute boundary, use a real in-memory GDAL output and return complete answers. The Belgian vectors can still use different equivalent serializations. The [separate holdout](BENCHMARK_METHODOLOGY.md) fixes the file representation and uses a resident process. Comparing the two suites' raw milliseconds would conflate hosts, builds, inputs and clocks.
* The [pilot audit](DECISIONS.md) found an open Cogzilla file in a nominal fresh-file test. All 883 attempted pilot records are quarantined. No timing from it can enter the analysis. Capturing the descriptor count after each query detects retained input handles. It does not rule out decoded caches detached from the file or a warm OS page cache.
* Both exactextract and GDAL traversal orders remain visible. Parallel native exactextract is an independent command-line comparison. The fastest eligible median is descriptive and never replaces an unflattering result. Direct and indexed Skarve are prespecified targets. A favorable row-group layout, cache setting or transport cannot retrospectively replace a primary path. A warmed index can save query time and still lose after preparation.
* Three, five and seven pairs from earlier reports are too few to settle most alternatives under the registered rule. The Belgian 13-pair experiment is descriptive. Its historical bootstrap is separate from the independent sign-interval replay. The nine-workload holdout reserves family error for both the 21-pair primary and 31-pair triggered confirmation. Treat no unresolved pair as a tie.

The audit is scoped to the tested builds and input definitions. It is independent of the project engineering verdict and does not authorize a release.

## A direct test of the requested percentile definition

An [independent four-rank reference](rank_oracle.py) adds the binary64 GEOS overlap weights as exact integer masses, grouping equal values. This protects the *selection* from floating-point accumulation error. It does not make the underlying geometric intersections exact. Repartitioning the same intersections into 47² blocks instead of 32² gave exactly the same 27,344 requested values or nulls, across 6,836 rows. The [smallest gap](data/definitions/percentiles.json) between a threshold and a neighboring cumulative weight was 6.15 × 10⁻⁸ of total coverage. The rank gate requires the actual selected sample, even when two adjacent values are inside the usual relative tolerance.

The [five tiny cases](rank_probe.py) separate three choices that real rasters can hide.

| Native-grid sample | Lower weighted p50 | Cogzilla p50 | Reason |
|---|---:|---:|---|
| Two neighboring pixels in one row, 0 and 10 | 0 | 5 | Midpoint at exact half-mass |
| Four equal pixels, 0, 10, 20 and 30 | 10 | 15 | Same convention at the middle pair |
| One full pixel at 79–80° N with value 0 and 99% of the pixel below it with value 10 | 0 | 10 | The lower pixel has greater ground area |

[Every recorded answer](data/definitions/rank_probe.json) includes a fractional three-pixel request and an empty region. Cogzilla selects [ground-area weights](https://github.com/moradology/cogzilla/blob/cb9955497ca4d1e70656db05845aee361d5ea7ef/crates/cogzilla-zonal/src/band_stats.rs#L74-L82) through its [Python adapter](https://github.com/moradology/cogzilla/blob/cb9955497ca4d1e70656db05845aee361d5ea7ef/crates/cogzilla-py/src/zonal.rs#L522-L558). Its [exactcover 0.3.4 reducer](https://github.com/moradology/exactcover/blob/933830ab8d88288363e89501ec29e8b6dbf7f38a/src/reducers.rs#L925-L945) returns a midpoint on a mass boundary. Raw mismatches against the lower planar rank remain visible. Even a coincidentally matching median is classified separately. This does not affect the planar coverage sums.

The other 13 settings matched all five examples, including exactextract and GDAL with both pixel arrays and distinct-value frequencies, and the [R](rank_api.R) and [GEOS](geos_percentiles.cpp) reductions. These are alternative ways to implement the same contract. They do not change the behavior of any library's native median. All extra reductions are charged inside the clock. [Scripts for reproducing the probes](REPRODUCE.md) use the local library and C++ digests for provenance. A rebuild should compare the `answers` object independently of those binary digests.

## A native-resolution request that changes the grid

Both [preliminary terrain jobs](data/actions/52046260027.json) found the same discrepancy for the 48 km WorldCover zone with Cogzilla 0.18.0. We requested `exact=True, max_size=0`. The unpartitioned Python call reported a coverage count of 8,223,525.228. The full-resolution planar reference gave 134,930,609.024.

The [Python path](https://github.com/moradology/cogzilla/blob/cb9955497ca4d1e70656db05845aee361d5ea7ef/crates/cogzilla-py/src/zonal.rs#L450-L456) calculates fractional coverage over the [chosen polygon grid](https://github.com/moradology/cogzilla/blob/cb9955497ca4d1e70656db05845aee361d5ea7ef/crates/cogzilla-tiler/src/polygon_stats.rs#L249-L305). Zero requests native resolution, but [a separate limit](https://github.com/moradology/cogzilla/blob/cb9955497ca4d1e70656db05845aee361d5ea7ef/crates/cogzilla-tiler/src/params.rs#L78-L103) still caps the long side at 4,096 pixels. For this zone a 16,594 × 10,356 window becomes 4,096 × 2,557. Multiplying the reference count by the ratio of these two pixel counts predicts 8,223,525.227916337. The observation differed by less than 10⁻⁸ cells. Scaling a result back this way would not recover lost values or extrema on arbitrary rasters.

[The independent probe](resolution_probe.py) uses a constant field with no missing cells. Both 4,096 × 64 and 4,097 × 64 rectangles gave 262,144, although the latter has 262,208 cells. The 48 km polygon reproduced the original discrepancy on this field. [Partitioning at pixel edges](cogzilla_parts.py) and combining counts and extrema from 15 smaller windows yielded 134,930,609.02415612. See the [complete controls](data/definitions/cogzilla_resolution.json). This is a grid-selection issue in that call path. The observation says nothing about unrelated windows or the precision of fractional clipping on the grid actually used.

## A larger polygon can produce a smaller maximum in Skarve

**Frozen candidate `63efb72`**. The first [Float64 control](data/definitions/edges.json) found a lost maximum after translating a grid. The follow-up [symmetric integer fixture](edge_sweep.py) removes input-value precision as an explanation. It uses 16 × 16 signed Int16 pixels of unit width, in EPSG:3857. The bottom left of the grid is (4,000,000, 4,000,000). A square from (4,000,004, 4,000,004) to (4,000,005, 4,000,005) contains the value 7. Both neighbors to the east and north are 8,192. All other pixels are NoData.

Move just the **east** edge outward in steps of one representable coordinate, 2⁻³¹ pixel. Each rectangle contains all earlier rectangles. For a positive expansion d the represented polygon has sum 7 + 8,192d and maximum 8,192. Even a policy that rounds nearby corners onto a pixel edge would normally preserve monotonicity.

| Steps from contact | Maximum after eastward expansion | Maximum after northward expansion |
|---:|---:|---:|
| 0–5 | 7 | 7 |
| 6–7 | 8,192 | 8,192 |
| 8–22 | 7 | 8,192 |
| 23–40 | 8,192 | 8,192 |

The eastward sum also falls, from 7.000026702880859 at seven steps to 7 at eight. The single-zone call reports two valid pixels, then one. Translating all coordinates back by 4,000,000 while retaining the same absolute steps yields the expected values at every width. Direct GeoTIFF and SKV, batch `zonal_stats` on a GeoPackage and separate `carve` calls on the original polygons agree. Two independent executions yielded identical [records](data/definitions/edge_sweep.json).

The [documented edge convention](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/docs/NUMERICS.md#native-grid-planar-fractional-coverage) anticipates some differences from strictly positive represented overlap. It does not explain the reversal as a user-facing rule. [Coordinate placement](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/src/shape.rs#L669-L689) uses four times machine epsilon times the coordinate scale. This amounts to about 7.63 coordinate steps here. [Precision selection](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/src/coverage.rs#L277-L303) includes displacement caused by rounding. At six or seven steps this displacement can select rational evaluation on the original coordinates. At eight steps the displacement vanishes. The [scanline area threshold](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/src/coverage.rs#L518-L545) for a vertical edge is about 22.89 steps here. This accounts for the observed transitions.

This is a numerical limitation at very small overlaps. It matters most for extrema, binary presence and valid counts, and can affect a mean when no other pixel has support. Its frequency in real data is unknown. A near-zero change to the fractional sum cannot certify the extrema. Keep the affected exactness claim qualified and retest after any change. No engine was modified in this study.

### The same effect can erase all support and lower a median

The [next experiment](contact_probe.py) changes one edge of a two-cell-wide rectangle, half a cell high. Its first two weights are exactly ½. Extend the east edge by d metres into a third pixel, with cell width w metres. The new weight is d / (2w). Test three separate rows of the same single-band Int16 grid.

| Row | First two values | Third | Statistic | At d = 0 | At every represented d > 0 |
|---|---|---:|---|---:|---:|
| Extreme | 7, 7 | 8,192 | Maximum | 7 | 8,192 |
| Masked | NoData, NoData | 8,192 | Mean | Null | 8,192 |
| Rank | 7, 8,192 | 8,192 | Lower weighted median | 7 | 8,192 |

On the rank row, the first value has exactly half of all mass at contact. **Any** positive new contribution from the third cell makes that share less than half. The [recorded inputs and outputs](data/definitions/contact.json) use exact rational masses as a reference. Within each grid, array indices 0 through the final index give successive eastward steps. The raster, GeoPackage coordinates and IDs round-trip unchanged. The table shows every range of steps where all three statistics reached 8,192. Elsewhere they returned the value at contact.

| CRS and lower-left origin in metres | Pixel width | Step in metres | Steps tested | Steps reporting the third pixel |
|---|---:|---:|---|---|
| EPSG:3857 at (0, 0) | 1 | 2⁻³¹ | 0–40 | 1–40 |
| EPSG:3857 at (4,000,000, 4,000,000) | 1 | 2⁻³¹ | 0–40 | 5–7, 23–40 |
| EPSG:32631 at (500,000, 0) | 10 | 2⁻³⁴ | 0–300 | 23–300 |
| EPSG:32631 at (500,000, 5,600,000) | 10 | 2⁻³⁴ | 0–300 | 257–300 |

The change from step 7 to 8 in the second row drops the median from 8,192 to 7. The masked row changes from a valid mean to null. The 10 m control holds the easting constant. Changing only the northing changes the first accepted step from 23 to 257. Even 256 steps amount to just 1.49 × 10⁻⁸ metres, or about 15 nanometres. This is a stress test of the stated edge convention. It gives no estimate of the prevalence of such contacts.

Both executions reproduced all 2,052 rectangles per request mode, on direct TIFF and SKV. Separate requests for the median and the other five summaries agreed with their corresponding columns in the combined request. The examples expose a coverage decision before rank selection. They do not establish that the selector chooses the wrong rank **given** the retained weights.

## Distinguishing arithmetic, support and missing results

In the [arithmetic control](edge_probe.py) each fixture contains 45 polygons on one Float64 band. The [expected answers](data/definitions/edges.json) start from the exact integer values and represented coordinates. Rational intersection widths and heights, area products, inclusion of holes and accumulated sums are rounded to binary64 only for the final answers. Each of the 225 fields per origin is checked against the ordinary five-field gate. These are selected difficult inputs. A failure count here cannot estimate a user's failure rate.

An adapter detail matters. Both GDAL traversals, both exactextract Python traversals and exactextractr return NaN for the mean when they find no valid pixels. Their original workers rejected the entire batch before comparison. The [diagnostic reader](edge_values.py) records the affected field and its raw token, accepting NaN as missing only for an undefined mean or extremum with reported count zero. A count of zero in place of positive support still fails. [The recovered values](data/definitions/edge_values.json) keep each such decision visible. No timed failure was restored to a speed ranking.

| Setting | Mismatched fields near zero | Mismatched fields after translation | Example |
|---|---:|---:|---|
| Skarve direct and SKV, each | 0 | 14 | Loss of tiny contacts in the translated grid |
| exactextract Python, each traversal | 11 | 11 | Residuals lost after opposing large values or near-equal coverage |
| exactextractr | 11 | 11 | The extrema retain 16,777,217, while the one-pixel sum and mean give 16,777,216 |
| GDAL, each traversal | 51 | 51 | The selected read window can end one column early |
| Terrio | 2 | 2 | Reordering the same three values changes the sum |
| Cogzilla | 30 | 30 | The one-pixel value 16,777,217 becomes 16,777,216 even in the extrema |
| terra 1.9-67 on co-registered grids without CRS tags | 9 | 9 | A small residual inside a hole can disappear |
| terra 1.9-50 with the CRS retained | 49 | 61 | Different area convention, included to show sensitivity only |

* **Accumulation.** An aligned rectangle contains 10¹⁶, 1, −10¹⁶. The sum is 1. GDAL, Terrio, exactextractr and exactextract Python give 0. With 10¹⁶, −10¹⁶, 1 they give 1. All three inputs are exactly representable. Neither the order nor fractional coverage changes the mathematical sum. A separate pair uses ±2²⁰ with weights 0.5 and 0.5 + 2⁻²⁶. The result is −0.015625. GDAL and the exactextract paths give 0. Both [GDAL](https://github.com/OSGeo/gdal/blob/8dc7720ed59676579af5726ebf2be28a2626c2ea/alg/zonal.cpp#L1937-L1944) and [exactextract](https://github.com/isciences/exactextract/blob/94f5882ad6904d9d44d9199164d671fa48dc78eb/src/raster_stats.h#L171-L190) use Float32 coverage arrays, which cannot distinguish these two weights.
* **Extrema.** Cogzilla can include a tiny part of a bright cell in the sum and omit it from the maximum. Its underlying [exactcover definition](https://github.com/moradology/exactcover/blob/933830ab8d88288363e89501ec29e8b6dbf7f38a/src/band_stats.rs#L544-L547) uses a 10⁻⁶ cutoff for pixel-set statistics with a fallback if no cell clears the cutoff. This affects the interpretation of exact extrema even when the ordinary workloads agree.
* **Precision.** A one-unit loss at 16,777,217 passes a 10⁻⁵ relative sum threshold. It fails the exact-extremum check if it affects the minimum or maximum. These field-specific differences are why we do not equate compatible sums with identical arithmetic.

### A GDAL envelope test

The [direct API test](envelope_probe.py) uses a one-row Int16 grid containing 7, 8,192 and two NoData cells. Start with the first pixel and extend by d into the second. At d = 2⁻¹⁶ both traversals include the neighbor. At d = 2⁻¹⁷, both return a sum and maximum of 7. Adding a disconnected piece **entirely over NoData** expands the read window and restores the correct sum of 7.0625 and maximum of 8,192. This intervention leaves all valid sample intersections unchanged. All 11 expanded-envelope cases through d = 2⁻³⁰, including exact contact at zero, have the [expected answer](data/definitions/envelope.json).

GDAL 3.13.4 applies an [inward tolerance of 10⁻⁵ pixels](https://github.com/OSGeo/gdal/blob/8dc7720ed59676579af5726ebf2be28a2626c2ea/gcore/gdal_misc.cpp#L5913-L5948) before rounding the input envelope out to whole cells. Both [feature](https://github.com/OSGeo/gdal/blob/8dc7720ed59676579af5726ebf2be28a2626c2ea/alg/zonal.cpp#L1707-L1719) and [raster](https://github.com/OSGeo/gdal/blob/8dc7720ed59676579af5726ebf2be28a2626c2ea/alg/zonal.cpp#L1540-L1565) paths use this conversion. Geometry clipping cannot recover cells outside the provided window. This is separate from the mixed NaN and sentinel policy.

### Four lost minima among a million zones

The envelope rule also predicts the failures of both GDAL 3.13.4 commands in the [large native experiment](data/rc/measured/million-63efb72). These are previously published synthetic workloads, separate from the registered holdout. The [screen](scale_contacts.py) reads every original vertex, checks the grid and polygon hashes, and calculates the pixel envelope with and without the inward tolerance. Two ways of inverting the affine identify the same candidates. One of the 10,000 smaller-batch envelopes and 35 of the million-zone envelopes shrink.

For these 36 cases we [recomputed positive overlap](data/definitions/scale_contacts.json) from the exact rational values of the stored binary64 coordinates. Independent GEOS intersections agree with the original reference extrema and means within the stated check. Cropping the envelope then changes exactly four extrema. Each lost cell has positive support.

| Zone ID | Side removed | Omitted fraction of a cell | Correct minimum | Reported minimum |
|---:|---|---:|---:|---:|
| 84,016 | West | 3.265 × 10⁻¹⁴ | 543.96735 | 545.21344 |
| 216,685 | East | 1.168 × 10⁻¹² | 727.62219 | 728.32910 |
| 425,010 | South | 1.651 × 10⁻¹¹ | 748.20959 | 748.37640 |
| 820,518 | South | 2.254 × 10⁻¹⁰ | 427.50992 | 429.48758 |

After timing, a [full output replay](scale_replay.py) of each GDAL traversal matched the ordered answer digest and numerical checks from **all 28 original local calls**, including warm-ups. [The returned rows](data/definitions/scale_replay.json) differ from the reference at precisely the four listed minima under the gate. Rounding the cropped predictions and the reported minima back to the source Float32 gives identical values. Missingness agrees throughout. The maximum scaled error in the means is 4.42 × 10⁻¹⁰ or less, versus 0.004626 for a minimum. This supports an input-window explanation. It would be inappropriate to reject an unrelated GDAL sum or to declare a competing command faster on a failed three-field comparison.

## Could small contacts have changed the holdout verdict?

This follow-up was designed after the controlled stress tests and is outside the timing experiment. It consists of a counterfactual and a measurement.

1. [Recreate every reference polygon](slivers.py) in the nine primary workloads and the other four holdout workloads that request extrema. First require the full per-band summaries to reproduce the frozen oracle exactly. Then remove all valid overlaps at or below a fixed area cutoff. Score both the extrema and the fields actually requested in each experiment. This is a sensitivity test. A library may round coordinates, apply a different threshold to each statistic or recover some small cells.
2. [Ask ten configurations](extrema_probe.py) for all five fields on the seven primary sum-only cases. These use the actual API adapters, original rasters and verified SKVs. Use the current co-registered planar build of terra. Record NaNs separately and apply the missing-value rule above. Keep this expanded request outside the original performance comparisons.

Across the nine primary workloads there were 5,914,161 valid band-cell contributions, counting overlap between zones. The following [counterfactuals](data/definitions/slivers.json) include 6,840 zone-band rows. A change to a field not requested in a timing trial cannot invalidate that trial.

| Remove positive weights ≤ | Contributions removed | Rows affected | Changed minima | Changed maxima | Rows failing on requested fields |
|---:|---:|---:|---:|---:|---:|
| 10⁻¹² | 1 | 1 | 0 | 0 | 0 |
| 10⁻¹⁰ | 3 | 3 | 0 | 0 | 0 |
| 10⁻⁸ | 17 | 17 | 0 | 0 | 0 |
| 10⁻⁶ | 208 | 190 | 2 | 6 | 0 |
| 10⁻⁵ | 696 | 547 | 6 | 11 | 0 |

No row lost all support. At the largest cutoff the maximum scaled sum change was 9.54 × 10⁻⁸. None of the four additional requests for extrema changed a minimum or maximum under these cutoffs. GEOS overlap weights are floating-point estimates. The smallest ones in particular can include intersection roundoff.

The [actual extended requests](data/definitions/extrema.json) covered 6,830 zones per setting. **Direct Skarve and SKV passed all five fields on all seven cases.** So did Terrio, exactextractr, both GDAL and both exactextract Python traversals, and planar terra 1.9-67. The recovery path handled 1,666 undefined means per GDAL or exactextract setting on the empty night-light zones. Every requested sum passed.

Cogzilla's converted table differed in eight extrema. One store and one H3 cell had a different minimum, and six H3 cells had a different maximum. The IDs and replacement values exactly match the 10⁻⁶ cutoff model. For example, the minimum for store `z000244` moved from 2.7028923 to 2.7196712. These are differences on real cells. They leave the registered sum comparisons intact.

The release-candidate reversal above therefore warrants a regression case and narrower numerical wording. There is no evidence here of a timing verdict changing because of that specific failure. This check covers the selected geometries and masks. It does not bound worst-case errors on other inputs.

## What if the rows run south to north?

A 64 × 64 Int16 terrain-like grid contains a different value in every valid cell and a periodic NoData mask. Seven polygons include a single cell, a clipped edge, a hole, a crossing of several TIFF blocks and the complete raster. [The probe](orientation_probe.py) moves **both** the pixels and the polygons by the same invertible affine map. All stored coordinates are exactly representable. The area multiplier cancels from each cell fraction. Without any resampling, the same rational pixel-coordinate calculation therefore gives the expected answers for each orientation. The [tables](data/definitions/orientations.json) retain the five fields and adapter outcomes. A separate [command-line check](orientation_cli.py) avoids the GDAL Python module and Arrow conversion. [Command results](data/definitions/orientation_cli.json)

Each number below counts discrepancies out of 35 fields. **Pass** means all fields agreed within the usual gates, **refused** means no usable table was returned, and **empty** means a separate inspection recovered zero support on all seven polygons, each of which should have support. In these empty cases the original worker rejected nonfinite results. The [inspection](edge_values.py) records such values without treating them as valid observations.

| File reader | North-up | South-up | Westward columns | Rotated | Sheared | Quarter turn |
|---|---|---|---|---|---|---|
| Skarve Python table API | Pass | Pass | Pass via Rasterio | Pass | Pass | Pass |
| Skarve native single polygon, opt-in | Pass | Pass | Refused | Pass | Pass | Pass |
| Cogzilla | Pass | Pass | Pass | Pass | Pass | Pass |
| Terrio | Pass | Pass | Pass | 2 | 4 | Pass |
| GDAL feature | Pass | 11 | 11 | Empty | Empty | Empty |
| GDAL raster | Pass | 11 | 11 | Refused | Refused | Refused |
| exactextract Python, either strategy | Pass | Empty | Refused | Refused | Refused | Refused |
| exactextractr | Pass | Pass | 27 | Refused | Refused | Empty |
| terra 1.9-50 and planar 1.9-67 | Pass | Pass | 27 | Refused | Refused | Refused |

**Skarve.** The public table call agreed with all reference numbers. In a separate instrumented pass the [binding](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/bindings/python/skarve/rasters.py#L349-L375) opened the westward file through Rasterio once. The other five tables required no Rasterio open. The standalone library's single-geometry reader rejected that westward file. It could only build SKV for north-up. The other four native calls explicitly rejected compilation, consistent with the [documented scope](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/docs/limitations.md). Only the north-up SKV had a query to verify.

**GDAL 3.13.4.** For the partly covered `joint` zone the answer is 7,152.375 with support 11.8125. Both strategies gave 7,332.375 on the south-up file and 7,149.75 when columns ran west, preserving the support on this particular zone. A [negative control](test_orientation_probe.py) clips each polygon to the raster and reflects **only the coverage** within that polygon's integer pixel window, vertically for the first file and horizontally for the second. It reproduces every returned field on both files in both traversals, including the masked hole. The [fractional call](https://github.com/OSGeo/gdal/blob/8dc7720ed59676579af5726ebf2be28a2626c2ea/alg/zonal.cpp#L1939-L1943) passes ordered bounds and dimensions to GEOS. Those arguments cannot encode the direction of either axis. The standalone command repeats both discrepancies. For the other three nonstandard transforms the feature command exited successfully with seven zero sums while the raster command exited with code 1.

**Other readers.** In the westward case both tested terra variants and exactextractr returned 636 for cell (4, 9), the value at column 59, instead of 581. Both R paths open through terra. The exactextract Python binding explicitly rejects rotation. In the rotated one-cell example Terrio returned a sum within 2 × 10⁻⁸ of 581 but a minimum of 517, the value one row away. The other five Terrio errors were also extrema. Cogzilla's largest scaled error was below 2 × 10⁻¹⁶.

These are compatibility checks on specific files. Rewriting the coordinates and running on a north-up pixel grid is a possible control for planar fractions, as the first column illustrates. Rectifying a raster by interpolation can change its samples. Neither approach was substituted in the timings. All registered grids are north-up.

## A geographic cell can have several defensible weights

For a **total per cell**, the sum allocates the cell value according to the fraction of that cell inside the polygon. For a **density per square metre**, a total instead needs the physical area in square metres inside the polygon. A mean of an intensive quantity over a surface needs both the weighted sum and the valid area. Applying an area multiplier to a count that already represents a whole cell can give the wrong units.

To isolate the area model, place a rectangle inside one cell on a longitude and latitude grid. Cover 60% of the width, and start 10% of the way north from the lower edge and finish at 60%. [The control](area_rules.py) compares coordinates on a plane, straight longitude and latitude edges on a sphere, geodesic edges on WGS84 and GeoHalo's ratio of the two area coefficients. [Measurements](data/definitions/area_rules.json) · [Analytic checks](test_area_rules.py)

| Cell latitude and side | Planar | Sphere, straight lon/lat | WGS84, geodesic | GeoHalo coefficient ratio |
|---|---:|---:|---:|---:|
| 60° N, 10° | 0.3 | 0.31703994 | 0.31773320 | 0.30000001 |
| 70° N, 2.5° | 0.3 | 0.30579600 | 0.30583335 | 0.30000001 |
| Equator, 2.5° | 0.3 | 0.30005427 | 0.30002222 | 0.30000001 |
| 60° N, 1/1200° | 0.3 | 0.30000113 | 0.30000113 | 0.30000001 |

A spherical rectangle's area is proportional to the longitude span times the difference of the sines of its limiting latitudes. [Skarve's separate spherical operation](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/src/spherical.rs#L307-L343) gives the third column. Its area policy is limited to one normalized EPSG:4326 band, a source extent within ±85° latitude and finite, unmasked, nonnegative observations. The WGS84 column uses pyproj Geod on the four corners, matching the first [geographic terra probe](data/definitions/weights.json). The change of edge paths matters as well as the change of Earth model. [GeoHalo](https://github.com/campiohe/geohalo/blob/3eb04482ea9798ac4c341ef4f06a8b98b7b65c22/src/geohalo/stencil.py#L149-L184) multiplies the planar fraction by the **whole** cell's spherical area. Dividing by that same cell's area here shows the within-cell fraction. The timed population controls explicitly disable the extra multiplier.

**Practical effect on this holdout.** For the two Djibouti radii and 12 road catchments, changing from the planar model to the spherical model moved each estimated population by less than 0.001 person. At 3 km the totals were 147,565.40675 and 147,565.40586. The extra digits illustrate the difference in calculations. They carry no demographic precision. Spherical mass with and without a source-bound RSI matched on all 14 zones. The 30 km calculation used 1,242 summary records. An independent check of each partial pixel intersected its polygon with GEOS and integrated the cosine of latitude numerically over signed triangles with five-point quadrature in each coordinate. Every mass agreed within 10⁻⁸ in absolute terms. This is a check of these geographic cases. It cannot certify equality of the models on coarse climate grids or at other latitudes.

### How much does that change an actual temperature?

On the [locked weather grid](holdout.json) the effect is visible in the first decimal place. We used the same 15 polygons, 20 noon slices, 2.5° cells and unmasked temperatures in kelvin throughout. Switching the area model alone, from planar to straight longitude and latitude edges on a sphere, changed the 300 daily regional means by **0.215 K on average in absolute value**. The largest change was **1.084 K** in zone `z000008` on band 15. A change of 1 K is a change of 1 °C.

| Calculation | Independent model | Largest difference from that model, K | Largest model shift from straight lon/lat on a sphere, K |
|---|---|---:|---:|
| Skarve ordinary mean | Planar | 1.14 × 10⁻¹³ | 1.08355 |
| GeoHalo with correction off | Planar | 6.15 × 10⁻⁸ or less | 1.08355 |
| Skarve, two spherical masses | Integrated spherical area of each intersection | 1.14 × 10⁻¹³ | 0 |
| GeoHalo with correction on | Planar fraction times whole spherical cell area | 5.82 × 10⁻⁸ or less | 0.04131 |
| xagg 0.3.3.1, loop, dot product and Numba | Straight segments between projected corners in EPSG:6931 | 1.71 × 10⁻¹³ or less | 0.01714 |
| xESMF 0.9.2 SpatialAverager, ESMPy 8.9.1 | Great-circle edges on a sphere | 1.39 × 10⁻⁶ or less | 0.01091 |

The [reference code](weather_models.py) intersects the polygons and cells in the coordinates appropriate to each model. For [xagg's projection](https://github.com/ks905383/xagg/blob/e49929d9a3aa77346b7b51f8bedbd7c0eaa19e20/xagg/core.py#L476-L501) these northern zones use EASE-Grid North. For [xESMF](https://pypi.org/project/xesmf/0.9.2/) we supplied explicit bounds and tested the great-circle model by intersecting in a local gnomonic chart and evaluating the resulting rings on the sphere. Summed cell intersections recovered each zone's area within 10⁻¹² relative error under each of the four geometric models. Whole-cell correction approximates partial areas and has no such identity.

The Skarve spherical result needs an explicit recipe. On this uniform angular grid, whole-cell areas are proportional to the cosine of latitude at each cell center. Compute the spherical mass of temperature times this coefficient and divide by the spherical mass of the coefficient alone. The shared denominator works here because all days have complete observations. Recompute valid support when masks change. This test exercises nonnegative temperatures in kelvin. It supplies **no speed ranking** across these definitions. [Procedure](weather_probe.py) · [All 2,400 outputs and 1,500 reference values](data/definitions/weather.json) · [Checks](test_weather_models.py)

## Why a remote default can appear to beat the tuned settings

The [new table trials](live_call.py) use `zonal_stats`. The [Belgian worker](../sota/workers/skarve_worker.py) calls `infuse` and `carve` for one zone. Both use a ceiling of 4,096 requests and 128 MiB downloaded. They inherit different settings for everything else. In particular, "tuned" reduces the table's outstanding request limit and increases the single-zone limit.

| HTTP option | Single-zone baseline | Table baseline | Tuned TIFF in both |
|---|---:|---:|---:|
| Maximum concurrent requests | 1 | 16 | 8 |
| Maximum range | 4 MiB | 8 MiB | 8 MiB |
| Download cache | 4 MiB | 16 MiB | 16 MiB |
| Metadata prefetch | 0 | 64 KiB | 32 KiB |
| Fused open | Off | On | On |

See [source defaults](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/src/source.rs#L1302-L1323), [table overrides](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/src/zonal/opening.rs#L94-L140) and the [published API distinction](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/docs/sources-and-caching.md#L178-L205). A bare table URL also permits much larger request and byte budgets. Its counters matched the capped table baseline on these five inputs. All fixtures supplied a strong ETag. Default policies for requiring one differ.

**Hold the options constant.** [The local probe](open_policy.py) uses one polygon and requests every band sum from an immutable, full-resolution TIFF. The fresh handle and table use the same explicit table policy, including concurrent request limit, cache and opening. On each row, both methods requested exactly the same union of byte positions, with one HEAD and no duplicated payload. GET counts still differed.

| Workload | Single-zone GETs | Table GETs | Disjoint intervals | Response bytes per method |
|---|---:|---:|---:|---:|
| Djibouti 3 km | 2 | 2 | 2 | 2,830,294 |
| Djibouti 30 km | 3 | 3 | 2 | 8,908,047 |
| Landsat, original | 10 | 5 | 2 | 8,773,476 |
| Landsat, 32 × 32 blocks | 145 | 217 | 145 | 3,753,099 |
| Synthetic 20 bands | 124 | 521 | 121 | 60,959,111 |

The table can be better on the original Landsat tile layout and worse on the same samples in small blocks. On the synthetic stack the request difference persisted even with a 256 KiB coalescing gap. A large gap is costly in a different way on fragmented Landsat. The **table** went from 217 GETs to 170 with a 32 KiB allowance, then 13 with 256 KiB. Payload grew from 3,753,099 to 5,042,068 then 12,095,797 bytes. The entire object is 11,032,769 bytes. At 256 KiB, 3,632,758 distinct positions were sent twice and 148,392 three times. The **single-zone** path with that allowance used 21 GETs, 8,166,255 bytes and no repeated positions.

Each of the 13 combinations of API and settings returned the same sums on each input. Two independent executions reproduced the same counters and sorted request lists. A separate [sweep over the range endpoints](test_open_policy.py) verifies total wire and unique body bytes. The estimates exclude headers. They cannot establish latency or explain all of the difference between public machines. [Results](data/definitions/open_policy.json) · [Sorted GET ranges](data/definitions/open_ranges.json.gz), keyed by digest, with inclusive start, exclusive end and the presence of If-Match.

## A balanced diamond changes the median and majority

This second release blocker needs only integer coordinates and ordinary partial cells. It is independent of the [small-contact reversal](#a-larger-polygon-can-produce-a-smaller-maximum-in-skarve). The [analytic test](rank_symmetry.py) uses a projected 16 × 16 raster with unit cells from (0, 0) to (16, 16). Fill the SW, SE, NE and NW quadrants with values 1, 9, 500 and 8,192. Draw a diamond through (6, 8), (8, 3), (10, 8), (8, 13) and back to the start. In each quadrant it covers a right triangle of area 2 × 5 / 2 = 5. The sum is 43,510 and all four classes occupy exactly one quarter of the polygon.

| Output | Exact geometry and lower CDF | `carve` on TIFF and SKV, `63efb72` |
|---|---:|---:|
| Total coverage | 20 | 20 |
| Sum | 43,510 | 43,510 |
| Reported class masses | 5, 5, 5, 5 | 5, 5, 5, 5 |
| p25 | 1 | 9 |
| Median and p50 | 9 | 500 |
| p75 | 500 | 8,192 |
| p95 | 8,192 | 8,192 |
| Majority under `smallest_numeric_value` tie rule | 1 | 9 |

Both paths return `exact_rank: true` and `method: inverted_cdf`. Asking for the median, the four ranks and the majority in separate calls gives the same choices as the combined call. Reversing the ring or cycling its vertices preserves the result.

**API scope.** The agreement between `zonal_stats` and `carve` is on the **ranks**. For this particular diamond the table API returns the correct majority of 1, while `carve` returns 9. Of 49 distinct balanced diamonds, majority differs between the APIs in 13. The [table check](rank_table.py) finds 8 majority and 6 minority errors against the [lowest-value tie rule](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/docs/zonal-stats.md#L193). For example, a diamond with vertices (7,8), (8,5), (9,8), (8,11) has four equal areas of 1.5. The table gives majority 9 and minority 500 instead of 1 for both. [All 294 table rows](data/definitions/rank_table.json) reproduced in two executions. TIFF and SKV agreed, as did explicit unit weights and ordinary calls, including a separate request for just majority and minority.

**Where the error enters.** Give every cell its own label, recover its covered area through the categories API and sum those binary64 values as exact fractions. The [pixel ledger](data/definitions/rank_classes.json) shows that the SW quadrant is short by **2⁻⁵³ of a cell**, while each other quadrant totals exactly five. The displayed SW mass still rounds to five. Exact rank selection on these recovered weights explains every observed choice in the test. Some identical geometric fractions are represented differently on opposite sides of the boundary. For example, cells 102 and 150 in zero-based row-major order both have area 2/5, but come back as 0.4 and 0.3999999999999999. The [independent calculation](rank_classes.py) also rounds each *analytic* cell area once to nearest binary64. For these cases that preserves the correct rank and tie decisions. The distinction is between exact selection given computed masses and a guarantee about the original geometry.

**How often in the constructed set?** The [predefined diagnostic](DECISIONS.md) varies both half-diagonals from 1 to 7. Of the 49 distinct balanced diamonds, **23** changed at least one requested rank on each Skarve path, with 16 changed p25s, 6 changed p50s and 13 changed p75s. The additional majority check selected a larger tied class in 21 diamonds. Moving the top vertex up or down by 1/4,096 of a cell breaks the quartile ties. All 98 shifted rank vectors then matched. A left-right tie still exists for the largest class, with 28 majority differences. All 49 aligned rectangular controls matched.

**Other readers.** In the [four-rank experiment](data/definitions/rank_symmetry.json), all eleven custom lower-CDF adapters over exactextract, GDAL, exactextractr, terra and GEOS matched on the 294 requests each, including the repeated ring representations. Cogzilla gave its own midpoint convention on the rectangular controls, with three differences per rectangle, and agreed on the diamonds. Its separate [definition probe](data/definitions/rank_probe.json) still matters. These observations concern the specific paths through each library. A lower-precision area can happen to preserve symmetry by rounding two nearby values together.

Both probes reproduced byte for byte in two independent executions. The [offline checks](test_rank_classes.py) repeat the rational calculations and verify the saved readback, including the witness above. The timing study uses [different inputs](data/definitions/percentiles.json) with measured distance from a rank crossing. A frequency among deliberately symmetric shapes cannot estimate real-world incidence. This result rules out an unqualified exact-geometry rank or majority guarantee on this candidate.

## Controls for a decoder, vector reader or tie-breaking change

The [public control run](https://github.com/FlorentCf/skarve/actions/runs/52091447525) on `63efb72` made two full passes. [The raw captures](data/rc/public/challenge/probes.json) agree throughout. [The offline reader](challenge_review.py) checks fixture identity, reruns the rank arithmetic and counts subpixel centres on a quarter-cell grid. Its optional NumPy pass independently reconstructs all window bytes and answer tables from seeded arrays without opening a TIFF. Every expected digest matched.

* **TIFF.** [Sixteen inputs](codec_cases.py) encoded as LZW and Deflate cover signed and unsigned integers, floating point, both byte orders, tiled and stripped data, one to 20 bands, internal masks, sparse values and predictors 1 to 3. Ten window reads per image include the first sample, small prefixes, block boundaries, final partial blocks, the full grid and a repeat of the first sample. All 32 files used the native reader. Per pass, all 34,987,546 sample and mask positions agreed byte for byte. Of 16 inspected first LZW blocks, 14 used all four code widths, 15 included another clear code and 11 used the next dictionary slot before it had been explicitly populated. The first-band sum, count, minimum and maximum agreed on all 6,336 rows across one thread and two runs at four threads. This test exercises overlapping reads. It cannot establish how many decodes were executed.
* **GeoPackage.** [The mixed batch](gpkg_cases.py) combines 416 zones with holes, multipart regions, off-grid extents, a wholly empty result, reversed rings and non-ASCII labels. It checks row order and all five fields. Each one- and four-thread table matched the exact digest. With a self-intersection substituted for the penultimate shape, all three calls raised `EngineError` on the explicit error policy.
* **Nearby unequal masses.** [These controls](rank_offsets.py) move a representable coordinate or nonnegative weight to either side of the 25th, 50th or 75th percentile boundary. Each family includes an exact-cut case and both value orders. TIFF and SKV at one and four threads returned the expected p25, p50, p75, median, majority and minority in all 816 rows per pass. These two-cell controls are sensitive to merging unequal masses with a tolerance. Passing them leaves the balanced-diamond counterexample open.

These are deliberately chosen correctness cases. They carry no performance ranking and no estimated population failure rate.

## Did the GDAL statistics file change the comparison?

**The session conversion depended on a file that the original input manifest missed.** A GDAL [statistics sidecar](data/definitions/pop_statistics.xml) of 439 bytes accompanied the original Djibouti TIFF during the first release study. The earlier preliminary study started before its timestamp. The origin of the sidecar is unknown. The TIFF itself always matched the [holdout](holdout.json). The auxiliary file contains summary metadata only.

The [first public reproduction of the COG sessions](data/actions/52088123054.json) stopped during the owned-file study. An independent clean conversion reproduced the registered COG byte for byte, which exposed two different valid COGs. With the metadata, the first tile starts 440 bytes later. The [input verifier](session_inputs.py) checks the source, both whole-file digests, the exact statistics tags, the decoded pixels and the digest from the first tile to EOF. It also checks the latter digest is identical in both objects.

| Starting file | COG bytes | SHA-256 |
|---|---:|---|
| Clean TIFF | 8,868,602 | `a5746b5b44285f014b67a0bbd972da34077d135c808aa277a30a6c4895cb72db` |
| TIFF plus statistics | 8,869,042 | `508eb8ceb253a387622a5f1197aa00b2466ad15fb474b515dd5e9c98519842d1` |

The registered HTTP and fresh public controls use the clean COG. The two finite COG session series use the second object, as specified by their original driver. For a replacement, the full primary block restores the same sidecar as the original release block. Independent clean public runs still serve as sensitivity checks. The [decision log](DECISIONS.md) preserves the discovery and exact scope. The conversion study includes the metadata difference. It cannot isolate compression alone.

**Direct reading control.** The [same-inode experiment](https://github.com/FlorentCf/skarve/actions/runs/52094294801) randomized path and engine order on one public Xeon 6975P-C. Each path referred to the very same TIFF, one with the metadata file and one without. Eight direct methods × five Djibouti workloads × two budgets × two paths × 14 rounds gave 2,240 calls, including a warm-up per setting. Every one of the 1,040 measured pairs produced the same answer digest on both paths. The median of the ten condition-specific median changes in logical bytes was +439 for direct Skarve and both traversals of GDAL and exactextract, +878 for Terrio and exactextractr, and zero for Cogzilla. All eight corresponding median changes in physical reads were zero.

Across the 80 comparisons, median paired time ratios with / without statistics ranged from 0.960 to 1.062. Five pointwise intervals excluded 1, three above and two below. None lay wholly beyond a 5% change in either direction. A single block and 80 unadjusted intervals cannot demonstrate equivalence or assign a particular timing difference to the sidecar. No correction has been applied to any recorded elapsed time. [Pairs](data/export/metadata.csv) · [Raw control](data/rc/public/effects) · [Calculation](effects_review.py).

## Which dependencies are inside the first call?

The registered query clock starts after worker setup. Libraries can defer loading a dependency until the first call. For a fresh remote worker that cost recurs in every process. A separate process clock captures the launch, imports, query, result delivery and shutdown. None of the following diagnostics changes the registered timer.

1. [Two client policies](data/rc/public/effects) bracketed the first request with one machine's monotonic clock. Most of the first call's extra time came **before** the server received the first request under both policies. Each open transferred the same number of bytes.
2. [Startup controls and matched HTTP sessions](data/rc/public/reopens) checked whether constructing an engine, making a local call or reading the URL again moved that delay. A prior local query sufficed. Creating and closing a Skarve engine left almost the whole cost in the remote call. The same-object results also show why releasing a file descriptor is insufficient evidence of an empty client cache.
3. [Optional imports](data/rc/public/imports) detected pyproj 3.8.0 appearing during the first records request in the ordinary environment. In this binding [the zone CRS is converted to text](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/bindings/python/skarve/rasters.py#L105-L109) and [the CRS lookup tries pyproj](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/bindings/python/skarve/projection.py#L33-L51). Preloading that module shifted about 76 ms from the query clock to preparation and left the HTTP process median within 2 ms of its original value. The [worker](import_worker.py) records the presence and version of six optional modules at three points and the [review](import_review.py) checks schedule, process, answer and server evidence separately.

The Python `-S` control used no site packages. Native-grid answers matched for the three checked inputs. This says nothing about transforming other coordinate systems or the effect of removing a specific module in isolation. Keep all [first-process ratios](data/export/import_pairs.csv), including the result that preloading pandas made process startup markedly more expensive. No competing times are substituted from other workers.

The [verification tables](tables/VALIDATION.md) reproduce both numerical and transport passes across these studies. They distinguish strict area disagreements from monotonicity errors, and different partitions of the same requested bytes from overfetch. [Machine-readable checks](data/export/verification.json)

## Which grid changes preserve the answer?

A [separate run](https://github.com/FlorentCf/skarve/actions/runs/52104399981) used 36 footprints from 12 designs including clipped, concave, multipart and holed geometries. Each had three ring representations and three raster value patterns. The five 24 × 24 grids were north-up, translated and scaled, rotated, sheared and south-up. TIFF ran on all five, SKV on the first two. Each trial used one or four CPUs, with two repetitions, once for the ten basic fields and once for the full 21 fields. The [driver](affine_probe.py) verified every affine coefficient, raster sample, mask, CRS and polygon vertex on readback.

[Exact clipping](affine_oracle.py) computes every covered cell in rational index coordinates. Clipping the polygon directly to the whole grid gives the same total. GEOS in pixel coordinates differed by at most 1.34 × 10⁻¹⁵ per cell. Even the smallest positive overlap in this set exceeds 7.64 × 10⁻⁶ cells. The [reference receipt](data/definitions/affine.json) fixes the rings, masses and per-cell digests. This panel probes discrete choices at ordinary scales, separately from the tiny-contact example.

* **Stable basic answers.** All 18,144 rows agreed on sum, mean and fractional count within the registered bound. The largest scaled error was 2.23 × 10⁻¹⁶ or less. Valid pixel count, minimum, maximum and all four extremum coordinates agreed exactly. All fields passed on the signed image with both a mask and NoData. Neither a reversed ring nor a different starting vertex changed any discrete answer within a setting. Every repeat matched. TIFF and SKV tables matched wherever both ran.
* **Unstable distribution decisions.** Of 108 distinct footprint and value-pattern pairs, ten failed at least one field on some grid. Of the 540 pairs of these inputs with grids, 42 failed. The [1,716 recorded field disagreements](data/export/affine_disagreements.csv) include repeated paths and the two names for the median. In 1,668 the answer advanced one class at an **exact cumulative crossing**. The remaining 48 chose a higher minority among equal masses. Every other discrete field agreed. The [complete check table](data/export/affine_checks.csv) includes successful cases. These counts describe the designed panel only.
* **The affine transform can change which decision fails.** In the two-value kite the two sides each cover 45 cells. The north-up raster returned 8,192 for the lower median instead of 1. On the rotated and sheared rasters the median passed but the minority changed to 8,192. An identity check on just one grid misses part of this failure.

### A median crossing with unequal classes

Use a one-metre north-up Int16 grid in EPSG:3857 spanning 0–24 on both axes. Fill four 12 × 12 blocks with northwest 8,192, northeast 500, southwest 1 and southeast 9. In the [GeoPackage](affine_probe.py) row `frame_1_original` is

```text
MULTIPOLYGON (((1 12,12 22,23.015625 12,12 2,1 12),(8 15,16 15,16 9,8 9,8 15)))
```

The west half contributes two classes of 43 each. The east half contributes two classes of 2,757/64 each. The sum through 9 is exactly 86.078125 of 172.15625. The inverse CDF reaches one half **at 9**. The [recorded tables](data/rc/public/affine/probes.json) gave 500 for both `p50` and `median` in the bundle on every grid, including both available SKV grids. The north-up table got the 214 participating pixels, total coverage and weighted sum of 374,225.765625 right. Reversing the small horizontal shift retained the failure. A repair specific to four equal classes or to polygons without holes would leave this case untested.

The [independent review](affine_review.py) classifies each wrong answer against the exact masses. The table API does not expose the unrounded intermediate masses here. The diagnostics establish an output failure at those boundaries. They cannot by themselves locate which numerical operation causes it.

## Does merging partials or crossing tiles cause the rank problem?

**The same discrete error occurs in a single call and after every merge order.** On [the original build](https://github.com/FlorentCf/skarve/actions/runs/52111913250), every one of the 2,880 full merges per pass returned the same tested values as the whole-polygon call. Changing the split point, part order or storage layout did not correct the ranks. All 120 omissions reported incomplete and all 120 duplicate-window submissions were rejected per pass. The two sets of [observations](data/rc/public/partitions/probes.json) match. This checks the [one-raster contract](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/docs/batch.md#one-zone-several-workers) on these inputs. It does not cover separate files.

The [fixture](partition_probe.py) divides a 512 × 512 one-metre grid with southwest corner at (0, 0) in EPSG:3857 into four quadrants. Use values 1, 9, 500 and 8,192 in SW, SE, NE and NW order. The larger witness is `POLYGON ((31 256, 256 41, 481 256, 256 471, 31 256))`. Each quadrant contributes 225 × 215 / 2 = 24,187.5 pixels. The coverage 96,750, sum 210,479,625 and the four returned masses were exact. The returned category fractions were all 0.25. The method reported an exact inverse CDF and a smallest-value class tie rule.

| Field | Exact | Ordinary call | Every complete merge |
|---|---:|---:|---:|
| p10 | 1 | 1 | 1 |
| p25 | 1 | 9 | 9 |
| p50 and median | 9 | 500 | 500 |
| p75 | 500 | 8,192 | 8,192 |
| p90 | 8,192 | 8,192 | 8,192 |
| Majority | 1 | 500 | 500 |

Reproduce with the [predeclared](DECISIONS.md#27-december--do-single-raster-partials-agree-across-storage-boundaries) `partitions` filter or inspect `diamond_225_215` in the [independent replay](partition_review.py). It uses LZW strips 128 rows high, LZW 128-pixel tiles and two verified SKVs with 64- and 256-pixel chunks. Every split covers the raster exactly. Rational clipping checks the covered area in each quadrant and window. Each merge uses all four parts from one source. Changing arrival order reuses the same four results.

Across all 15 polygons, two balanced diamonds gave wrong rank vectors. All three diamonds and three deliberately unbalanced polygons gave wrong majorities. Moving the upper vertex can break a median tie while preserving a tie between the two heaviest classes. Both rectangle families, including exact decimal tenths, passed throughout. This gives six distinct inputs with a wrong decision, 24 whole calls across representations and 1,152 complete merges per pass. The repeated errors measure reproducibility of the [known blocker](#a-balanced-diamond-changes-the-median-and-majority). They provide no estimate of real-world prevalence. [Results by shape and layout](tables/VALIDATION.md#splitting-a-polygon-across-four-windows)

## Can a short TIFF read spoil a later answer?

**No differences on the nine LZW fixtures tested on `63efb72`.** In each of two passes, all 216 raw windows matched the expected 100,382 samples and their masks. The 72 table calls returned 9,288 rows and 15,480 zone and band pairs. All sums, counts, minima and maxima matched. The answers also matched across the tested thread counts and zone orders. [Public job](https://github.com/FlorentCf/skarve/actions/runs/52115706948) · [Artifact review](https://github.com/FlorentCf/skarve/actions/runs/52116340585) · [Breakdown by file](tables/VALIDATION.md#small-windows-in-large-lzw-blocks).

The first TIFF check includes a whole-raster zone. A decoder that can return just the start of a strip has to distinguish a short result from a complete one. The [additional check](DECISIONS.md#27-december--what-if-the-first-read-needs-only-a-prefix) starts with one sample and never asks for the entire file. It revisits the first row after reaching the final row of the first block and again after reading across its boundary. Each native table starts on a fresh handle. The shallow batch has 129 small boxes in the first 64 rows. A second batch mixes shallow and deep boxes, including the last row of the 17-row tail. With four threads the same geometries run in forward, reverse and even-index-first order.

The [fixture generator](strip_windows.py) includes 1-, 7-, 12- and 15-bit samples with row padding, classic TIFF and BigTIFF, both byte orders, pixel interleaving, 4 MiB strips, a 1,024-square tile with partial edge tiles, NoData and internal masks. Rasterio checks the generated images against the original arrays. All nine inspected first blocks exercised 9- through 12-bit LZW codes and dictionary clears. Six also exercised the next-slot case, where the decoder has to construct the entry named by the current code.

The [independent replay](strip_review.py) uses scalar integer coordinates to derive every requested sample and mask. It reconstructs little-endian window bytes and compares their fingerprints with the [native results](data/rc/public/prefixes/probes.json). Values are integers or multiples of 1/128. Sums over the small boxes are representable exactly. The check compares all four returned fields per band. It allows a null or zero sum for an empty box only with zero count and no extrema. A repeat can miss a rare scheduling problem. These outputs also cannot tell us whether the implementation skipped work, decoded once or reused anything.

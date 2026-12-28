# v0.5.0 release evaluation · 3071aa4

**HOLD.** On [the frozen replacement](https://github.com/FlorentCf/skarve/commit/3071aa403975049a5a64cbc714c989d969875615), a small but exactly represented overlap beyond the published tolerance still gives an empty result. The previous reversals and exact-tie errors cleared. The [PR verdict](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8161845587) is specific to this object.

**Performance.** Direct Skarve beat every eligible external setting in 4 of 18 registered workload and CPU combinations. Prepared SKV did so in 12, before charging construction. Direct had 22 supported losses, SKV four. The clearest single-CPU weakness shared by both was the rectangle batch. For 4,096 boxes GDAL feature took about 44% of direct Skarve’s time and 49% of SKV’s. The strongest deployment case depends on how often the same grid, values or polygons can be reused.

[All registered decisions](data/recheck/export/decisions.csv) · [Losses and costs](RECHECK_LOSSES.md) · [Sprint targets](SPRINT.md) · [Study inventory](RECHECK_METHODS.md) · [Workers](tables/RECHECK_WORKERS.md) · [Download dashboard](https://raw.githubusercontent.com/FlorentCf/skarve/codex/competitive-evaluation/benchmarks/competitive/recheck.html)

Carbon’s [handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8149252897) matches the [archive and all 17 required CI jobs](data/recheck/freeze.json). The engine is `3071aa403975049a5a64cbc714c989d969875615`. The [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09) runs on standard public Ubuntu workers. The engine is separate from the PR head. No timings came from the experimental branch. The [original results](COMPETITIVE_RESULTS.md) stay with `63efb72`. These inputs were already known.

## Why sign-off is on hold

The replacement fixes the two original examples. Both runs of the standalone CLI check now have zero failures, down from 34. The expanding rectangles no longer lose a maximum or decrease in coverage or sum. The balanced diamonds, the polygon with a hole and the four-chunk ranks agree with the analytical answers. **A remaining boundary error changes whether a statistic exists.** I [reported the example on PR #20](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8158430691).

The [numerical contract](https://github.com/FlorentCf/skarve/blob/3071aa403975049a5a64cbc714c989d969875615/docs/NUMERICS.md#L23-L27) allows at most four units in the last place (ULPs) per edge for corner rounding. In the [translated grid](contact_probe.py), the rectangle extends **22 ULPs** into the only valid cell. Even adding four such allowances for all four sides would give only 16 ULPs. The binary64 coordinates survive a GeoPackage round trip exactly.

To reproduce, use the 16 × 16 EPSG:3857 fixture with unit cells, lower left at (4000000, 4000000), Int16 NoData −9999. In zero-based row 10, columns 4–6 contain −9999, −9999 and 8192. Take x from 4000004 to 4000006 + 22 × 2⁻³¹ and y from 4000005 to 4000005.5. The overlap is half a cell high. See `first.contact_probe.data.fixtures.shift.rows.masked` in the [raw records](data/recheck/public/probes/probes.json). Both passes agree, as do TIFF and SKV.

| Case | Expected valid support | Measured support | Mean, min, max and median |
| --- | ---: | ---: | --- |
| Translated, step 22 | 11 × 2⁻³¹ | 0 | All null |
| Translated, step 23 | 11.5 × 2⁻³¹ | 11.5 × 2⁻³¹ | All 8192 |
| Same step 22 shape and grid moved back to zero | 11 × 2⁻³¹ | 11 × 2⁻³¹ | All 8192 |

The neighboring rank fixture has values 7, 8192, 8192. At step 22 its median is 7 on the translated grid and 8192 at zero. The first two masses are both one half, so any positive third mass makes 8192 the correct lower median. The two UTM placements now agree with each other, both starting at step 23. Across the separate east and north sweep there were **176 maxima different from strict positive area per pass**, up from 100. That count includes steps inside the rounding allowance and repeated API paths. The step-22 example alone exceeds the stated bound. The [axis tolerance](https://github.com/FlorentCf/skarve/blob/3071aa4/src/shape.rs#L665-L681) multiplied by the [area test's factor of three](https://github.com/FlorentCf/skarve/blob/3071aa4/src/coverage.rs#L563-L579) is consistent with the observed cutoff. Recheck the documented bound, masked support and ordering together on any successor.

### What else the correctness tests establish

See the [validation tables](tables/RECHECK_VALIDATION.md) and [input and review receipts](tables/RECHECK_WORKERS.md). These are constructed regression cases. Counts include repeated paths and do not estimate how often users encounter an error.

* In each [original probe pass](data/recheck/public/probes), all 392 bundled rank vectors and 2,352 table rows agreed with exact class masses. Across both [affine passes](data/recheck/public/affine), 18,144 rows had zero wrong results, including the unequal-class hole and ring permutations. The largest scaled discrepancy was below 2 × 10⁻¹⁶.
* In each [partition pass](data/recheck/public/partitions), all 2,880 complete merges matched the ordinary call and the rational targets. All 120 omissions reported incomplete and all 120 duplicate submissions were rejected.
* The [codec and vector challenge](data/recheck/public/challenge) checked 320 windows, 34,987,546 samples and 6,336 table rows per pass without a discrepancy. All three invalid vector cases were rejected. Both the geometry and weight panels passed 408 rows each per pass. The [short-first LZW test](data/recheck/public/prefixes) also passed all 216 windows and 72 tables per pass, including the shallow-to-deep reads.
* No repeated bytes remained in the 20 explicit gap profiles per pass. Across the 25 matched explicit HTTP policy pairs, byte unions agreed but GET counts differed in 13. For example, on `fragments` at 256 KiB the table needed five GETs and `carve` needed 21, each transferring 8,166,255 body bytes. The source policy still reread small header ranges on some inputs. All 48 sharded-operation answers passed per probe run. Both Skarve APIs completed the two sharded sums under the 14-request cap, using ten requests then two.

## Registered comparison

The [registered comparison](tables/RECHECK_PRIMARY.md) on AMD EPYC 9V74 80-Core Processor paired all ten settings for 21 rounds after warm-up. The clock ran from opening the files through delivery of the numeric table, after importing each reader. Four comparisons triggered fresh 31-pair blocks on four CPUs for the 256 stores and the 30 km and 3 km radii. Only qualifying comparisons can use these new rounds. The samples stay separate. An independent [rational calculation](audit_decisions.py) checked all [306 decisions](data/recheck/export/decisions.csv).

| Target | Against | Wins | Losses | Equivalent | Inconclusive | Excluded |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Direct | External settings | 87 | 22 | 0 | 15 | 20 |
| SKV | External settings | 114 | 4 | 0 | 6 | 20 |
| SKV | Direct | 12 | 0 | 0 | 6 | 0 |

Each row counts settings. An engine can supply more than one setting. The SKV query clock starts after construction. The [build costs and payback](tables/RECHECK_PRIMARY.md#cost-of-building-skv) charge the build separately. Terra uses a different area rule here. Cogzilla could not handle the full Landsat block count.

Direct beat every eligible external setting in **4 of 18** workload and CPU combinations. The satellite workload qualified at both budgets. The administrative areas and rectangles qualified on four CPUs.

SKV beat every eligible external setting in **12 of 18** workload and CPU combinations. Both radii, stores, road catchments and satellite bands qualified at both budgets. The administrative areas and rectangles also qualified on four CPUs.

### Where Skarve lost

The median paired ratio divides the rival’s time by the target’s time. Values below one favor the rival. The simultaneous sign interval must lie entirely below 1/1.05 for a material loss or above 1.05 for a material win. The [loss ledger](RECHECK_LOSSES.md) also covers lower observed medians, resource advantages and build costs outside these decisions.

| Workload | CPUs | Target | Faster setting | Pairs | Ratio and simultaneous interval |
| --- | ---: | --- | --- | ---: | --- |
| 3 km radius | 4 | Direct | `terrio` | 31 | 0.887 [0.870, 0.943] <!-- cite decisions.csv 7 simultaneous --> |
| 3 km radius | 1 | Direct | `terrio` | 21 | 0.853 [0.802, 0.928] <!-- cite decisions.csv 24 simultaneous --> |
| 30 km radius | 4 | Direct | `exact-feature` | 21 | 0.531 [0.507, 0.562] <!-- cite decisions.csv 35 simultaneous --> |
| 30 km radius | 4 | Direct | `exact-raster` | 21 | 0.554 [0.539, 0.712] <!-- cite decisions.csv 36 simultaneous --> |
| 30 km radius | 4 | Direct | `gdal-feature` | 21 | 0.516 [0.502, 0.613] <!-- cite decisions.csv 37 simultaneous --> |
| 30 km radius | 4 | Direct | `terrio` | 21 | 0.574 [0.540, 0.696] <!-- cite decisions.csv 41 simultaneous --> |
| 30 km radius | 1 | Direct | `terrio` | 21 | 0.789 [0.751, 0.845] <!-- cite decisions.csv 58 simultaneous --> |
| 12 road catchments | 4 | Direct | `exact-feature` | 21 | 0.774 [0.761, 0.817] <!-- cite decisions.csv 69 simultaneous --> |
| 12 road catchments | 4 | Direct | `exact-raster` | 21 | 0.510 [0.498, 0.574] <!-- cite decisions.csv 70 simultaneous --> |
| 12 road catchments | 4 | Direct | `gdal-feature` | 21 | 0.720 [0.683, 0.807] <!-- cite decisions.csv 71 simultaneous --> |
| 12 road catchments | 4 | Direct | `gdal-raster` | 21 | 0.879 [0.866, 0.927] <!-- cite decisions.csv 72 simultaneous --> |
| 12 road catchments | 4 | Direct | `terrio` | 21 | 0.659 [0.628, 0.726] <!-- cite decisions.csv 75 simultaneous --> |
| 12 road catchments | 1 | Direct | `exact-feature` | 21 | 0.702 [0.690, 0.722] <!-- cite decisions.csv 86 simultaneous --> |
| 12 road catchments | 1 | Direct | `gdal-feature` | 21 | 0.752 [0.741, 0.786] <!-- cite decisions.csv 88 simultaneous --> |
| 12 road catchments | 1 | Direct | `terrio` | 21 | 0.900 [0.878, 0.927] <!-- cite decisions.csv 92 simultaneous --> |
| 416 reporting areas | 1 | Direct | `gdal-feature` | 21 | 0.651 [0.616, 0.693] <!-- cite decisions.csv 122 simultaneous --> |
| 416 reporting areas | 1 | Direct | `gdal-raster` | 21 | 0.654 [0.621, 0.689] <!-- cite decisions.csv 123 simultaneous --> |
| 416 reporting areas | 1 | SKV | `gdal-feature` | 21 | 0.646 [0.624, 0.667] <!-- cite decisions.csv 130 simultaneous --> |
| 416 reporting areas | 1 | SKV | `gdal-raster` | 21 | 0.650 [0.623, 0.675] <!-- cite decisions.csv 131 simultaneous --> |
| 4,096 rectangles | 1 | Direct | `gdal-feature` | 21 | 0.435 [0.413, 0.466] <!-- cite decisions.csv 190 simultaneous --> |
| 4,096 rectangles | 1 | Direct | `gdal-raster` | 21 | 0.874 [0.842, 0.896] <!-- cite decisions.csv 191 simultaneous --> |
| 4,096 rectangles | 1 | SKV | `gdal-feature` | 21 | 0.487 [0.446, 0.505] <!-- cite decisions.csv 198 simultaneous --> |
| 256 stores | 1 | Direct | `terrio` | 21 | 0.731 [0.694, 0.792] <!-- cite decisions.csv 228 simultaneous --> |
| 2,048 H3 cells | 4 | Direct | `terrio` | 21 | 0.633 [0.591, 0.767] <!-- cite decisions.csv 245 simultaneous --> |
| 2,048 H3 cells | 1 | Direct | `terrio` | 21 | 0.618 [0.595, 0.671] <!-- cite decisions.csv 262 simultaneous --> |
| 2,048 H3 cells | 1 | SKV | `terrio` | 21 | 0.846 [0.789, 0.916] <!-- cite decisions.csv 270 simultaneous --> |

## How the direct reader changed

Only the [two-library experiment](tables/RECHECK_VERSIONS.md) measured the revision effect on one machine. Each line uses 13 paired rounds with separate warm workers. The ratio divides the original time by the replacement time. A value above one favors the replacement. These pointwise 95% intervals are exploratory.

| Workload | CPUs | Original ms | Replacement ms | Ratio and pointwise interval | Identical digests |
| --- | ---: | ---: | ---: | --- | ---: |
| 3 km radius | 4 | 20.28 | 9.45 | 2.157 [2.124, 2.240] <!-- cite versions.csv 1 pointwise --> | 13/13 |
| 30 km radius | 4 | 69.17 | 39.38 | 1.755 [1.733, 1.793] <!-- cite versions.csv 2 pointwise --> | 13/13 |
| 12 road catchments | 4 | 73.77 | 55.55 | 1.321 [1.301, 1.345] <!-- cite versions.csv 3 pointwise --> | 0/13 |
| 2,048 H3 cells | 4 | 111.68 | 62.97 | 1.817 [1.712, 1.871] <!-- cite versions.csv 4 pointwise --> | 0/13 |
| 416 reporting areas | 4 | 25.92 | 23.82 | 1.094 [1.081, 1.107] <!-- cite versions.csv 5 pointwise --> | 0/13 |
| 256 stores | 4 | 57.96 | 46.14 | 1.364 [1.207, 1.486] <!-- cite versions.csv 6 pointwise --> | 0/13 |
| 3 km radius | 1 | 19.62 | 9.05 | 2.168 [2.068, 2.219] <!-- cite versions.csv 7 pointwise --> | 13/13 |
| 30 km radius | 1 | 65.96 | 35.94 | 1.835 [1.799, 1.850] <!-- cite versions.csv 8 pointwise --> | 13/13 |
| 12 road catchments | 1 | 70.07 | 52.70 | 1.320 [1.314, 1.344] <!-- cite versions.csv 9 pointwise --> | 0/13 |
| 2,048 H3 cells | 1 | 97.39 | 116.26 | 0.838 [0.837, 0.849] <!-- cite versions.csv 10 pointwise --> | 0/13 |
| 416 reporting areas | 1 | 40.31 | 37.70 | 1.081 [1.045, 1.114] <!-- cite versions.csv 11 pointwise --> | 0/13 |
| 256 stores | 1 | 90.97 | 77.93 | 1.155 [1.151, 1.170] <!-- cite versions.csv 12 pointwise --> | 0/13 |

The replacement was faster in 11 of the 12 same-host comparisons. The exception was one-CPU H3, about 19% slower. All 336 invocations including warm-ups passed with maximum scaled error below 7 × 10⁻¹⁴. Only the two radius cases kept identical hashes at both budgets. The other four workloads changed within tolerance. The separate [decision transitions](data/recheck/export/revisions.csv) compare outcomes on different hosts. Of 306 slots, 61 changed decision. Five losses became wins on 3 km. One win became a loss, one-CPU SKV against Terrio on H3. The other changes involved inconclusive results. Cross-host comparisons cannot isolate the effect of an engine change.

## What to profile first

[The sprint list](SPRINT.md) preserves every external pair over the 5% speed threshold in the selected stages and supplemental experiments. Four of the 30 registered targets remain statistically inconclusive. The [other clocks](sprint_clocks.csv) describe overlapping observations. Treat each proposed cause as a profiling hypothesis. The [design checks for Carbon](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8158553125) cover validity, grid identity, cancellation, limits, numerical parity and paid reuse.

* **Fixed polygons.** On the four-CPU operator worker, Rwanda admin took 21.089 ms direct and 24.871 ms with SKV. GeoHalo RAM cost 81.878 ms to prepare then 1.873 ms per query. Extractrs RAM cost 35.859 ms then 2.005 ms. Even building coverage inside the clock, burnscars took 15.660 ms. On the separate changing-grid worker, Terrio.ZonalReducer beat direct on all four successive-arrival cells including setup. For one-CPU boxes it took 274.988 ms versus 682.004 ms. Check [every prefix](data/recheck/export/arrivals.csv) before choosing a plan.
* **Cold Python.** All 42 four-CPU `imports-cold` settings passed. Without preloading, Terrio took 62.50 ms versus direct Skarve’s 71.71 ms for 30 km and 77.42 versus 85.92 ms for retail. Its paired advantage on 3 km fell short of the sprint threshold. Already prepared SKV was faster than Terrio on each. Keep the [process and query clocks](tables/RECHECK_CLOCKS.md) separate. File pages can remain warm.
* **Multiple bands.** Both Belgian layout replicas had the smallest 3 km median at plain 64 px and the smallest 30 km median at 128 px byte delta with band group 20, at both budgets. On the [separate subset worker](tables/RECHECK_BANDS.md), all 192 builds and 6,048 queries passed. Against actual no-options, 256 px byte delta with independent bands improved 44 of 48 paired medians. Forty pointwise intervals favored it, none wholly favored no-options. On four CPUs at 30 km, 128 and 256 delta took 28.12 and 60.04 ms for all bands. With bands 20, 1, 14 and 7 in that order the result reversed to 11.29 and 9.35 ms. Use selection, query size and construction cost when choosing. A universal default needs broader evidence.
* **Remote access.** All 40 loopback HTTP and 216 Zarr settings passed. On the ordinary four-CPU loopback COG at zero delay, Terrio took 11.71 ms and direct Skarve 12.35 ms. With 20 ms per request they took 72.43 and 73.63 ms. The [three-open controls](data/recheck/public/reopens) can benefit from retaining the same URL. Keep those separate from the fresh-process and live-object results.

## Replication limits

The [complete sprint CSV](sprint_targets.csv) contains **2,245** qualifying primary and descriptive pairs across **95** distinct workload and CPU combinations. For each match it gives the reader, worker, Skarve path, individual medians, within-pair ratio, uncertainty, costs where measured and a suggested profiling check. A separate [5,382 observations](sprint_clocks.csv) cover secondary clocks and prefixes. These reuse calls and should never be added to the main count.

Both [full-roster replicas](https://github.com/FlorentCf/skarve/actions/runs/52347855936) again favored GDAL feature over both Skarve paths for one-CPU boxes. Against direct the paired ratios were 0.491 and 0.478. On these separate workers rivals had a lower paired median in 18 and 30 of 124 eligible direct comparisons, respectively. Neither set of 13-pair results changes a decision from the registered worker.

* [Live public objects](https://github.com/FlorentCf/skarve/actions/runs/52375011340) passed on both hosts. On the elevation object, Terrio / default Skarve was 0.923 on one and 0.957 on the other. Only one crossed the sprint threshold. The two clocks include different amounts of setup.
* [Belgian population](https://github.com/FlorentCf/skarve/actions/runs/52363816878) showed a repeated direct loss on four-CPU stores with 20 bands. Terrio / direct was 0.707 and 0.635. For the same workload in the separate [layout study](https://github.com/FlorentCf/skarve/actions/runs/52344589593), plain 64 had the smallest marginal query median on both hosts. Buying that acceleration requires a build.
* [National inputs](https://github.com/FlorentCf/skarve/actions/runs/52368062723) and [priced conversions](https://github.com/FlorentCf/skarve/actions/runs/52371896197) expose the cost of small selections on wide strips. For Costa Rica 3 km on four CPUs, the mapped prefix query took 4.06 ms versus 91.11 ms direct on one transfer host. This prepared sum operator has a narrower scope. Check the [build and crossover tables](data/recheck/export/costs.csv) before using its steady-state time.
* In the [million-zone comparison](https://github.com/FlorentCf/skarve/actions/runs/52378880301), direct and SKV had medians of 4.480 and 4.665 s on one worker and 3.697 and 3.856 s on the other. Both GDAL traversals failed on both workers. The first minimum discrepancy was at 84016, with 545.213439941406 reported against 543.9673461914062 expected. Those settings remain excluded. See [the complete scale records](data/recheck/export/scale_calls.csv.gz).
* The [fixed-grid retest](https://github.com/FlorentCf/skarve/actions/runs/52389605944) found GeoHalo RAM / direct ratios of 0.040 and 0.048 for one-CPU admin. These times require an existing operator. Compare paid totals and retained bytes before adopting it.
* Both [Rust coverage replicas](https://github.com/FlorentCf/skarve/actions/runs/52387503463) passed every setting. On four-CPU roads, exactcover / direct was 0.495 and 0.433. On one-CPU admin, controlledburn-rs 0.3.2 / SKV was 0.498 and 0.443. These are sum-only implementations with their own input and reduction work. Test full-featured and sum-only paths separately.

[Reproduction instructions](REPRODUCE.md#preserve-a-replacement-candidate-separately) describe archive verification, driver revisions and independent arithmetic. The [attempt log](DECISIONS.md#28-december--frozen-replacement-and-additional-specialist-targets) preserves interrupted runs. All completed studies use only their own measured host and costs.

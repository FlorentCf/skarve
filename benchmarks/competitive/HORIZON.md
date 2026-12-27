# Horizon population planning

A 3 km request can mean a single search, one click in a long-lived application or one row of a retail portfolio. Which file you have and what you can reuse matter as much as the radius. The measurements below use [the frozen engine](CANDIDATE.md). Check the [very small overlap issue](AUDIT.md#a-larger-polygon-can-produce-a-smaller-maximum-in-skarve) before deploying it.

| If you need… | Where to start | What to check first |
|---|---|---|
| A quick answer on a new population file | Terrio, exactextract feature or GDAL feature | File layout and CPU budget. Several of the source grids have very wide compressed strips. |
| Many changing catchments over a stable population grid | SKV, plus a tiled TIFF control | Count full calls before the next raster update. For a single sum compare a mapped row prefix too. |
| Twenty demographic slices at once | Direct Skarve on the supplied 256-tiled Belgian stack | The exact band list, aggregation rule and whether compiling pays back. |
| The same hundreds of administrative areas each day | Compare a stored polygon weighting plan with a general-purpose raster reader | Rebuilding after boundary changes, memory and per-layer NoData. |
| A world-scale deployment | Reproduce on the actual source, store and client | A warm file benchmark omits much of the cost of a new process or a remote request. |

[Main report](COMPETITIVE_RESULTS.md) · [Registered decisions](tables/PRIMARY.md) · [Belgian inputs and experiments](tables/BELGIUM.md) · [Access patterns](tables/ACCESS.md) · [Preprocessing](tables/FORMATS.md) · [Observed sessions](tables/SESSIONS.md)

## 3 km, 30 km, drive times, stores, hexagons and regions

The following table covers an already running process on the local Xeon with **four CPUs**, reopening files each time. It uses stage-one medians in ms for one complete request. The two right columns give the first whole number of identical requests for which the cost of building and using SKV is strictly lower at those medians. A batch of 256 stores counts as one request. These estimates use the [three builds](data/rc/build/build-63efb72) and the [lowest external median](data/export/costs.csv) from the registered roster. A specialist or better starting file can move the crossover again.

| Request | Direct Skarve | Lowest external median | SKV after build | Payback vs direct | Vs listed external |
|---|---:|---|---:|---:|---:|
| One 3 km circle | 34.05 | Terrio 19.28 | 3.77 | 12 | 23 |
| One 30 km circle | 117.92 | exactextract feature 53.47 | 11.17 | 4 | 9 |
| 12 road catchments | 165.20 | exactextract raster 80.51 | 27.15 | 3 | 7 |
| 256 overlapping retail catchments | 124.60 | Terrio 126.22 | 46.84 | 5 | 5 |
| 2,048 H3 cells | 232.32 | Terrio 145.94 | 64.01 | 3 | 5 |
| 416 national reporting areas | 45.67 | GDAL feature 50.64 | 52.10 | Never | Never |

**3 km.** Terrio had the lowest external median at four CPUs. Its ratio to direct Skarve was 0.593 with a simultaneous interval of [0.363, 1.008], which is inconclusive. The feature traversals of exactextract and GDAL did beat direct. At one CPU Terrio took 16.16 ms, direct took 32.46 and SKV 3.28. Terrio’s advantage over direct cleared the threshold. On four CPUs the three measured SKV builds imply 22, 23 or 32 calls to beat Terrio. A service expecting only 20 calls should check other layouts and actual sequences before spending that time.

**30 km.** Four direct alternatives showed a supported advantage over direct Skarve at four CPUs. They were both exactextract traversals, GDAL feature and Terrio. The largest catchment costs more per call, so the same 343 ms SKV build can pay back sooner. Against exactextract feature, using the pointwise endpoints of paired savings gives 7 to 11 calls while holding the build price fixed. Vary just the build price and the three estimates are 8, 9 and 12. Neither calculation covers every source of uncertainty.

**Drive-time enrichment.** The 12 overlapping areas model travel for 12 minutes along an OpenStreetMap road snapshot, with interpolation on the last segment and 120 m corridors. Routing is outside the clock. The model omits traffic, direction restrictions and turns. On four CPUs exactextract raster and GDAL feature beat direct Skarve. On one CPU exactextract feature did. Every eligible registered rival lost to an already built SKV on this task.

**Hundreds of retail locations.** The sites are [population-weighted proxies](prepare.py) on the Djibouti grid. Their 3 km catchments can overlap. Do not add these results for a unique-person count. The local four-CPU medians for direct and Terrio were close. The [two public replications](https://github.com/FlorentCf/skarve/actions/runs/52049175449) were much less favorable to direct. Each returned Terrio medians near 36 ms, direct 63–66 ms and SKV near 27 ms.

**Thousands of H3 cells.** The sample uses actual resolution-7 identifiers and boundaries. The weights come from the planar overlap of each polygon with the native grid. The local median ordering of direct Skarve and Terrio reversed between CPU budgets. Both comparisons were inconclusive. Each of the two public machines favored Terrio over direct by median on both budgets. At four CPUs they reported 43.97 and 43.86 ms for Terrio, 120.37 and 120.48 ms direct, and 21.14 and 20.71 ms for SKV.

**Country batch.** The Rwanda example uses a 1 km 2020 grid overlaid with 416 reporting areas polygonized from later administrative identifiers. It tests software and cannot establish current local population. At one CPU GDAL raster beat both Skarve paths. At four CPUs the local median favored direct and no supported separation from GDAL was established. With the same boundaries on another date, the [fixed-zone comparison](SPECIALISTS.md) is particularly relevant. An in-memory GeoHalo plan took about 2 ms on each public runner, against 24–25 ms for SKV, in exchange for geometry-specific setup and higher process memory.

The first five rows all use one [Djibouti population file](holdout.json). A pooled payback calculation for a real deployment should add the expected savings across its actual request mix, once per raster version. Five formats or five new ingests can each require a new build.

## Is a standard tiled GeoTIFF enough?

**Often, especially if you own one already.** The [EPYC 9V45 experiment](https://github.com/FlorentCf/skarve/actions/runs/52089020135) measured the original TIFF, its [verified 256-pixel Deflate COG](retile.py) and SKV. Each block used the same file-opening boundary, 13 paired rounds and one warm-up, with one and four CPUs. All 2,940 calls starting from the original and 1,568 calls starting with the existing COG passed. All competitors eligible on the original were also offered the same COG.

**Start from the distributed TIFF.** In the first five rows a median build at four CPUs cost 99.94 ms for the 8,868,602-byte COG and 214.03 ms for the 8,909,257-byte SKV. Each starts from the same 10,512,682-byte file. The last column prices all 15 choices together. The number in parentheses is the first use at which that choice has the lowest total. The times in the previous columns are four-CPU query medians in ms.

| Request | Direct | Skarve COG | SKV | Lowest external, original | Lowest external, COG | Lowest total as calls accumulate |
|---|---:|---:|---:|---|---|---|
| 3 km | 19.82 | 2.22 | 2.47 | Terrio 8.81 | Terrio 2.52 | Terrio (1) → Skarve COG (16) |
| 30 km | 67.35 | 6.04 | 5.26 | GDAL feature 21.27 | Terrio 8.93 | GDAL feature (1) → Skarve COG (7) → SKV (147) |
| 12 drive times | 71.64 | 12.71 | 11.90 | exactextract raster 30.30 | GDAL feature 20.60 | exactextract raster (1) → Skarve COG (6) → SKV (142) |
| 256 stores | 56.48 | 28.16 | 24.99 | Terrio 33.34 | Terrio 26.67 | Terrio (1) → Terrio COG (15) → SKV (69) |
| 2,048 H3 cells | 103.07 | 21.10 | 18.60 | Terrio 36.71 | Terrio 35.94 | Terrio (1) → Skarve COG (7) → SKV (46) |
| 416 areas | 25.21 | 21.62 | 22.45 | GDAL feature 27.58 | GDAL feature 27.50 | Direct (1) → SKV (3) → Skarve COG (8) |
| 4,096 boxes | 26.71 | 18.02 | 17.88 | Terrio 45.99 | Terrio 47.66 | Direct (1) → SKV (7) |

The retail recommendation would be wrong if we considered only the two Skarve conversions. SKV first undercut Skarve on COG at use 37 but Terrio could read that same COG faster than Skarve at these medians. SKV first undercut **all** the priced choices at use 69. The 416-area example shows the converse risk of assuming a permanent crossover. SKV led only from use 3 through 7.

**Start with a ready-made COG.** A separate block assigned zero setup cost to every COG reader and measured new SKV builds from that COG. The four-CPU SKV build on Djibouti now cost 165.52 ms. Direct Skarve on the supplied COG had the lowest modeled first-use total in all seven cases at four CPUs. A close median need not establish a lead. For 256 stores, the paired Terrio / Skarve ratio was 1.030 [0.997, 1.062].

| Existing COG | Skarve 4 CPU, ms | SKV 4 CPU, ms | COG / SKV paired query ratio | First use SKV strictly cheapest, 1 / 4 CPUs |
|---|---:|---:|---|---:|
| 3 km | 2.19 | 2.21 | 1.031 [0.943, 1.115] | — / — |
| 30 km | 5.98 | 5.18 | 1.160 [1.117, 1.184] | 396 / 208 |
| Drive | 12.10 | 11.47 | 1.053 [1.038, 1.094] | 510 / 266 |
| Retail | 28.03 | 24.87 | 1.127 [1.111, 1.158] | 70 / 53 |
| H3 | 21.51 | 19.54 | 1.104 [1.045, 1.187] | 355 / 84 |
| Admin | 21.86 | 25.20 | 0.872 [0.856, 0.962] | — / — |
| Boxes | 19.06 | 18.21 | 1.049 [1.034, 1.077] | — / 67 |

A dash means no strictly cheapest positive horizon among these choices. At one CPU GDAL raster took 28.08 ms on the administrative polygons and GDAL feature took 33.90 ms on boxes, below both Skarve paths. Terrio reached 1.98 ms at 3 km against direct at 2.16 ms, a paired ratio of 0.935 [0.888, 1.018]. The 3 km paired median in the table points the other way from the marginal medians. The [format model](tables/FORMATS.md) uses the latter for total cost, retains both and shows the effect of using the endpoints of paired savings. At 30 km from an existing COG these endpoints suggest 176–274 uses against Skarve on COG at a fixed build price. A payback estimate based on such a small per-call difference needs local measurement.

### When a different GeoTIFF is an option on the public machines

We asked 15 settings to price the same seven single-band sums on two Xeon 6975P-C runners, [A](https://github.com/FlorentCf/skarve/actions/runs/52079575036/job/161032878672) and [B](https://github.com/FlorentCf/skarve/actions/runs/52079575036/job/161032878860). [All 5,880 calls](data/actions/52081776290.json) passed, counting warm-ups. On four CPUs a new Djibouti COG cost 104 / 102 ms and occupied 8.46 MiB, against 192 / 190 ms and 8.50 MiB for SKV. Both conversions start from the original TIFF.

**Which competitor matters for 30 km?** With four CPUs SKV would pay for itself against direct Skarve on the fourth call on both machines. Against the fastest external reader on the original, GDAL feature, the counts were 9 / 10. Letting external readers convert gives 28 / 29. Letting *Skarve* use the same converted COG pushes its own SKV crossover to **120 / 237**. Already at five calls Skarve on the COG had the lowest modeled bill of the 15 choices. These estimates omit specialists that were timed in [a separate experiment](SPECIALISTS.md#a-different-index-for-population-sums).

| Four CPUs | Skarve on COG A / B, ms | SKV A / B, ms | First cheapest prepared choice, including build | Subsequent change |
|---|---:|---:|---|---|
| 3 km | 2.02 / 1.89 | 2.25 / 1.97 | Skarve on COG at 13 / 13 | None |
| 30 km | 5.52 / 5.15 | 4.77 / 4.78 | Skarve on COG at 5 / 5 | SKV at 120 / 237 |
| 12 road zones | 11.69 / 11.49 | 11.14 / 10.98 | Skarve on COG at 5 / 5 | SKV at 161 / 173 |
| 256 stores | 27.03 / 26.58 | 25.02 / 24.73 | Skarve on COG at 8 / 8 | SKV at 44 / 48 |
| 2,048 H3 cells | 20.02 / 19.91 | 19.57 / 19.72 | Skarve on COG at 5 / 5 | SKV at 196 / 457 |
| 416 reporting areas | 22.97 / 25.15 | 23.99 / 23.31 | SKV at 3 / 6 | Skarve on COG at 6 on A only |
| 4,096 rectangles | 19.30 / 19.32 | 19.07 / 18.86 | Skarve on COG at 7 / 6 | SKV at 31 / 9 |

The table uses separate time medians. A call means the whole batch. In the 30 km row the 13 paired COG / SKV ratios gave medians and pointwise intervals of 1.135 [1.114, 1.176] and 1.081 [1.051, 1.107]. Pricing the median *paired difference* instead puts the SKV crossover against Skarve on COG at 140 / 219 calls. Varying that difference over its pointwise interval gives 106–153 / 174–371 with build times fixed. For H3 and the rectangles both ratio intervals span 1, so a permanent advantage is uncertain. [See the calculations for every row and budget](tables/FORMATS.md).

At **one CPU** both machines favored Terrio on COG from 25 calls at 3 km and GDAL feature on COG from 11 batches of the 4,096 rectangles. On both machines Skarve on COG stayed cheapest from five H3 batches onward. For further countries on different source layouts, see [the conversion check](HORIZON.md#let-all-readers-use-a-tiled-geotiff).

## How many stores per batch?

This [separate nested study](nested.py) used the first 1 through 256 of the same store proxies in the same order. Each call took paths to a normalized result. Sizes were shuffled each round and processor order balanced. All 5,670 calls passed on [the 9V45](data/rc/public/tiles). One, two and four CPUs read the exact same four-CPU builds. Conversion is priced only at four CPUs. This is a curve for these particular locations, including their overlap. A store count alone does not determine the I/O.

| Stores | Original direct | Lowest external, original | Skarve COG | Terrio COG | SKV | First prepared choice to lead on total cost | SKV first cheapest |
|---:|---:|---|---:|---:|---:|---|---:|
| 1 | 21.62 | Terrio 7.97 | 2.25 | 2.68 | 2.26 | Skarve COG at 18 | — |
| 2 | 34.79 | Terrio 13.17 | 2.91 | 3.68 | 2.85 | Skarve COG at 10 | 1,837 |
| 4 | 35.26 | Terrio 13.87 | 3.19 | 4.02 | 3.02 | Skarve COG at 10 | 692 |
| 8 | 57.12 | Terrio 15.52 | 4.20 | 6.10 | 4.03 | Skarve COG at 9 | 645 |
| 16 | 81.79 | exactextract raster 19.97 | 8.43 | 10.95 | 7.32 | Skarve COG at 9 | 103 |
| 32 | 81.45 | Terrio 19.76 | 13.38 | 12.93 | 11.17 | Terrio COG at 15 | 65 |
| 64 | 83.58 | Terrio 22.51 | 19.71 | 16.32 | 16.59 | Terrio COG at 17 | — |
| 128 | 48.78 | Terrio 26.58 | 23.35 | 19.54 | 20.54 | Terrio COG at 15 | — |
| 256 | 55.82 | Terrio 31.41 | 28.62 | 26.78 | 24.95 | Terrio COG at 22 | 63 |

Times are four-CPU medians in ms. The two right columns give the first count of repeated **whole batches** using the median cost model across all 15 readers. Dashes mean no SKV lead at any count. The four-CPU Terrio COG / SKV paired query ratios at 64, 128 and 256 stores were 0.974 [0.944, 1.018], 0.958 [0.899, 0.976] and 1.080 [1.045, 1.170]. A larger request can change the ranking and small differences can move a crossover by hundreds of uses.

**A larger batch actually finished earlier.** On original strips, doubling from 64 to 128 raised direct Skarve throughput by 3.394× [2.932, 3.736] at four CPUs. CPU consumption moved from 84.07 to 84.63 ms while wall time fell from 83.58 to 48.78 ms. On one CPU the same change increased wall time from 82.09 to 84.87 ms. The four-to-one throughput ratio was 0.985 [0.960, 1.023] with 64 stores and 1.716 [1.495, 1.916] with 128. See [the full schedule and clocks](data/export/scaling.csv).

**At 256 stores** Skarve direct moved from 90.38 to 55.82 ms at one and four CPUs, with median logical reads rising from 12.49 to 18.02 MB. That buys 1.61× [1.53, 1.65] throughput against 1.95× [1.80, 2.00] for Terrio. The four-CPU SKV median corresponds to about 10,259 zones/s, 1.37× [1.35, 1.41] its own one-CPU rate. Terrio reached 9,558 zones/s on the COG with 2.34× [2.19, 2.37] scaling. No reading includes index construction in its zones/s figure.

### Why 128 stores can finish sooner than 64

The [follow-up](https://github.com/FlorentCf/skarve/actions/runs/52098613948) held the raster footprint fixed in two additional sequences. The first repeats the same circle with different IDs. The second cycles four circles, each exclusively in a different strip. Both patterns and the original nested prefixes used two formats, 32 sizes, one and four CPUs, 13 measured rounds and a warm-up. [All 5,376 answers](data/rc/public/footprint) passed. Every measured physical read counter was zero. This isolates process work on a warm operating-system cache.

The first circle lies wholly in the third 1,976 × 512 float32 strip of the WorldPop TIFF. That strip occupies **2,764,758 encoded bytes**. Here are the one- and four-CPU medians on the public EPYC 7763. The last column is the difference of the logical read medians between four and one CPU. Logical bytes count what clients read through the operating system, including overhead, even when no storage device is involved.

| Rows over one circle | Wall ms, 1 CPU | Wall ms, 4 CPU | CPU ms with 4 CPUs | Extra logical bytes |
|---:|---:|---:|---:|---:|
| 63 | 34.62 | 34.98 | 35.38 | 5 |
| 64 | 32.16 | 32.69 | 60.43 | 2,764,763 |
| 126 | 37.55 | 33.88 | 63.18 | 2,764,763 |
| 127 | 37.73 | 44.72 | 112.50 | 5,529,521 |
| 189 | 40.56 | 47.33 | 117.83 | 5,529,521 |
| 190 | 40.45 | 47.23 | 166.71 | 8,294,279 |
| 253 | 43.67 | 49.12 | 170.01 | 8,294,279 |

I checked the strip lengths directly from the [BigTIFF directory](REPRODUCE.md#separate-parallel-reads-from-growth-in-the-raster-footprint). Across **all 416 within-round differences** for this one circle, subtracting 0, 1, 2 and 3 strip lengths over the respective 16–63, 64–126, 127–189 and 190–256 ranges left just 5 to 7 bytes. Each jump was one encoded strip. At 190 rows the four-CPU / one-CPU paired wall ratio was 1.227 [1.157, 1.250]. At 253 rows the excess stayed at three strips. The [predeclared task-size hypothesis](DECISIONS.md) fits the first three steps and the worker limit matters for interpreting the fourth. Counters do not count decoder invocations directly. They identify a way to test concurrent sharing without changing the coverage.

**The opposite effect appeared across four strips.** With those four circles cycling in place, the 64th to 65th row changed four-CPU latency from 117.86 to 78.64 ms, a ratio of 0.671 [0.656, 0.745]. One CPU stayed at 117.29 and 117.19 ms respectively. Excess logical reads stayed at five bytes. The original, naturally overlapping prefixes also accelerated on this second worker, from 120.16 ms at 64 stores to 82.89 at 66 and 70.44 at 128. A change that prevents duplicate reads should preserve parallelism across disjoint strips. [All medians](data/export/footprint.csv) · [Matched changes](data/export/footprint_pairs.csv) · [Reproducer](batch_probe.py).

## Do actual sessions repay a fresh build?

**Yes against direct readers on this population grid, with an important exception in the choice of index.** Over all ten workload and CPU combinations an SKV eventually saved time versus the fastest fixed external reader needing no preparation. A specialized [row-prefix sum](SPECIALISTS.md#a-different-index-for-population-sums) reached that point sooner in all ten. Its median cumulative time was below SKV at the end of every experiment.

The [original population file](holdout.json) stayed fixed throughout. Each of the 12 settings ran one warm-up and 13 complete sessions in randomized order on each budget. Each session that needed an index built it **from scratch**, closed it, then reopened the files on every request. The inclusive totals below are sums of the actual construction and query clocks. They exclude imports, harness overhead and the separate verification after the last result. All [1,680 sessions](data/rc/measured/sessions) passed the answer checks across 62,160 requests including warm-ups. These are pointwise follow-ups on the local Xeon.

| Workload | CPUs | Requests | Direct Skarve ms | Fastest external without build | Its ms | SKV ms | Prefix ms | SKV first cheaper vs direct / external | Prefix first cheaper vs direct / external |
|---|---:|---:|---:|---|---:|---:|---:|---:|---:|
| 3 km | 1 | 64 | 2,282 | Terrio | 898 | 702 | 545 | 17 / 45 | 9 / 25 |
| 3 km | 4 | 64 | 2,611 | Terrio | 1,369 | 658 | 539 | 14 / 26 | 8 / 15 |
| 30 km | 1 | 18 | 2,076 | Terrio | 1,142 | 676 | 410 | 6 / 11 | 4 / 6 |
| 30 km | 4 | 18 | 2,597 | GDAL feature rows | 1,039 | 615 | 344 | 4 / 10 | 2 / 4 |
| 12 road zones | 1 | 16 | 1,870 | exactextract feature | 1,265 | 849 | 400 | 6 / 9 | 3 / 4 |
| 12 road zones | 4 | 16 | 2,141 | GEOS grid | 736 | 652 | 303 | 4 / 13 | 2 / 5 |
| 256 stores | 1 | 12 | 1,732 | Terrio | 1,523 | 1,127 | 458 | 6 / 7 | 3 / 2 |
| 256 stores | 4 | 12 | 1,188 | GEOS grid | 892 | 835 | 383 | 7 / 11 | 3 / 3 |
| One store at a time | 1 | 75 | 2,534 | Terrio | 1,135 | 715 | 600 | 17 / 43 | 10 / 25 |
| One store at a time | 4 | 75 | 2,665 | exactextract feature | 1,487 | 605 | 451 | 12 / 22 | 6 / 9 |

The table shows marginal median totals at the given horizon. Crossings use the first request where the median **paired** cumulative ratio favors the index. The displayed crossings held through the last measured call. They do not predict the next call. The fixed external reader is chosen by its full-session median. Allowing the quickest direct external choice to vary retrospectively by round and prefix moves SKV’s four-CPU crossings to 28, 12, 13, 11 and 23 requests respectively. No implementation can know that choice in advance. [All 9,620 original-file prefixes and alternative pairings](data/export/sessions.csv) include these checks and the separate file-layout experiments.

For the four-CPU 256-store workload, the paired GEOS grid / SKV ratio after 12 batches was 1.069 with a pointwise 95% interval of [1.021, 1.256]. The prefix / SKV ratio was **0.434 [0.415, 0.509]**. Across the ten final horizons SKV was cheaper than the mapped prefix in 4 of 130 paired sessions. The prefix took **34.02 MB** on disk against **8.91 MB** for SKV. Its validation reads the full input again and took 117–230 ms across the four-CPU cell medians. SKV verification took 20–33 ms. The two verifiers do different work.

The retail batch repeats all 256 zones on every request. The single-store sequence cycles through 25 files three times. No requests reuse an open raster in this experiment. For a service that can retain state see the separate opening and response breakdown below.

### Let readers convert or start with an existing COG

The [independent four-CPU EPYC 9V74 block](https://github.com/FlorentCf/skarve/actions/runs/52094257783) measured full sessions, including construction on every repetition of every converted path. All 2,170 sessions containing 103,292 requests passed, including warm-ups. Each [trial](sessions.py) opens, computes and closes on each request. The 50 visits use two cycles of the same 25 individual sites. Each visit opens a separate vector file. This differs from a persistent handle. The [COG checks](AUDIT.md#did-the-gdal-statistics-file-change-the-comparison) verify the original session file's statistics metadata as well as the raster samples.

**From the distributed TIFF.** Median total ms across 13 randomized paired sessions, including all conversions. The new COG column uses Skarve on the new file and pays the entire conversion. The last column gives the first sustained cheaper prefix for SKV against original direct Skarve and against the external reader without preprocessing selected by lowest full-session median. That comparison still leaves out other indexes.

| Workload × requests | Original direct | Best external without build | New COG | New SKV | New row table | First cheaper SKV, own / external |
|---|---:|---|---:|---:|---:|---:|
| 3 km × 32 | 682.0 | Terrio 285.1 | **130.0** | 286.7 | 144.0 | 12 / — |
| 30 km × 128 | 9,536.5 | GDAL feature 2,875.1 | 589.8 | 798.7 | **392.5** | 4 / 15 |
| 12 roads × 16 | 1,265.5 | GEOS grid 428.4 | 248.4 | 411.9 | **147.6** | 4 / 15 |
| 256 stores × 12 | 752.7 | Terrio 463.7 | 381.9 | 542.9 | **200.7** | 7 / — |
| 50 separate visits | 1,193.6 | Terrio 450.0 | **165.8** | 312.4 | 187.4 | 11 / 32 |

The measured new COG plus Skarve took less time than a new SKV on **all 65** paired full sessions. There was no sustained SKV advantage over Skarve on the new COG at any measured prefix. At 128 requests of 30 km the paired new COG / new SKV time ratio was 0.749 [0.700, 0.759]. The sum-only row table was faster still. The COG thus offers a credible alternative even if a separate query-only test favors SKV. The measurements do not support extrapolating beyond these horizons.

**From an existing COG.** A second 12-reader block used the COG directly and charged fresh SKV and prefix construction from that COG. The horizon and timing rule were identical. The direct column now means Skarve on the ready-made COG.

| Workload × requests | Direct | Best external without build | New SKV | New row table | Row table first sustainably cheaper than direct |
|---|---:|---|---:|---:|---:|
| 3 km × 32 | **48.0** | Terrio 70.7 | 222.8 | 135.3 | — |
| 30 km × 128 | 706.6 | Terrio 1,106.2 | 717.0 | **383.3** | 21 |
| 12 roads × 16 | 204.2 | GEOS grid 242.0 | 362.6 | **145.7** | 9 |
| 256 stores × 12 | 350.0 | Terrio 372.0 | 486.6 | **202.1** | 4 |
| 50 separate visits | **89.6** | Terrio 114.0 | 264.5 | 180.7 | — |

SKV undercut Terrio by the 38th 30 km request. It did not undercut **own direct COG** at any measured prefix by paired median. At the final 128 calls, SKV was cheaper in just 2/13 rounds, with a paired direct / SKV ratio of 0.989 [0.960, 0.999]. No other workload reached a sustained SKV advantage against the selected external direct reader in this block. Dashes denote a crossover not observed within the measured horizon. Savings depend on reader choice, file layout, refresh frequency and the requested fields. [All prefixes and paired intervals](data/export/sessions.csv) · [Session totals](tables/SESSIONS.md).

## One polygon, one batch or 25 responses?

An application with geometry already loaded can choose between a table call and opening a Skarve source to call `carve` once per polygon. The [public API comparison](https://github.com/FlorentCf/skarve/actions/runs/52090216991) charges opening, the full loop and materializing the sums. Query medians on four Xeon 6975P-C CPUs are in ms. RSI is a summary index alongside the original. SKV is a compiled raster. Each has a separate build cost.

| Prepared geometry | Table direct | Single loop direct | Table SKV | Single loop SKV | RSI | Best external |
|---|---:|---:|---:|---:|---:|---|
| 3 km | 21.45 | 20.02 | 2.57 | 1.28 | 20.40 | Terrio 9.42 |
| 30 km | 69.10 | 29.87 | 5.14 | 2.14 | 63.96 | GDAL feature 24.42 |
| 12 road zones | 73.74 | 75.35 | 11.80 | 25.12 | 88.54 | exactextract raster 31.86 |
| 256 stores | 59.53 | 174.87 | 26.34 | 204.26 | 238.04 | Terrio 39.63 |

The one-shape interface helped at 30 km. Repeating it 256 times discarded a large batch advantage. Constructing the 1,677,112-byte RSI cost 245.20 ms, versus 189.75 ms for SKV. The lowest modeled total among all 11 choices first belonged to single-loop SKV at use 24 and 9 for the two radii, and table SKV at use 10 and 15 for roads and stores. The [original table results](tables/PRIMARY.md) keep their own API. No per-request substitution enters those scores.

### Time until an interactive answer

The [response study](response.py) delivers one checked result at a time. It covers the first 25 stores, then 25 visits to one store in a separate session. The user already has the polygons. Each round starts without a raster handle. Both session opening and any eager decoding are charged. A prebuilt disk index is priced separately. Columns below show elapsed ms through a numbered answer, then through closing. Each value is the median of 13 whole sessions with a four-CPU budget. Repeated visits deliberately bypass application-level answer caching.

| Reader | Different, #1 | #5 | #10 | #25 | Closed | Same, #1 | Same, closed |
|---|---:|---:|---:|---:|---:|---:|---:|
| Skarve direct | 19.74 | 33.85 | 77.30 | 83.50 | 83.58 | 19.90 | 26.56 |
| Skarve SKV | 1.23 | 4.06 | 7.92 | 20.50 | 20.57 | 1.22 | 15.97 |
| Terrio eager | 17.72 | 18.68 | 19.73 | 22.79 | 22.81 | 17.41 | 22.42 |
| Terrio lazy | 9.92 | 18.18 | 40.20 | 44.96 | 45.39 | 8.79 | 14.03 |
| exactextract feature | 11.14 | 20.53 | 46.50 | 55.93 | 56.40 | 11.20 | 23.82 |
| GDAL feature, rows | 12.89 | 22.94 | 50.51 | 58.73 | 59.40 | 10.95 | 20.63 |
| Row sums, mapped | 0.95 | 1.84 | 2.88 | 5.78 | 5.82 | 0.92 | 5.68 |
| Row sums, fresh RAM | 71.81 | 72.68 | 73.65 | 76.50 | 76.78 | 71.62 | 76.54 |

**Without preprocessing**, Terrio lazy gave an early answer, while eager loading paid off across 25 different sites. For repeated visits the lazy session was even shorter than a session on prebuilt SKV. Reading the whole raster through Rasterio and using Skarve's in-memory path cost 145.22 and 144.06 ms per session. **With preprocessing**, the [sum-only mapped table](SPECIALISTS.md#a-different-index-for-population-sums) had the lowest total cost from session 7 for different sites and 13 for one repeated site, including 102.37 ms for construction. These are counts of 25-response sessions. [Every response](data/export/responses.csv) · [Session totals](tables/ACCESS.md).

A narrower block with RSI illustrates why omissions matter. It measured 25 different sites at 84.41 ms direct, 20.77 SKV, 91.15 RSI and 22.60 Terrio. The repeated site took 26.34, 16.04, 33.07 and 22.43 ms respectively. SKV eventually led that nine-method block at 104 and 33 whole sessions. The broader response study also offered a lazy Terrio handle and both kinds of row sums. It gives a different recommendation.

## Age and sex breakdown across 20 observed bands

**For these 20 bands, start from the tiled TIFF.** Direct Skarve had the lowest median among all seven readers in each of the 12 combinations of request, CPU budget and host in the [matched experiment](https://github.com/FlorentCf/skarve/actions/runs/52065660922). This includes 256-pixel SKV and the faster of two traversals each for GDAL and exactextract. The small single-band case points the other way.

These [Belgian WorldPop 2020 files](population.py) use the [existing selection rule](../sota/acquire_data.py#L395-L436). The first ten filenames in lexical order for each sex cover age labels 0, 10, 15, 1, 20, 25, 30, 35, 40 and 45. Older groups are absent. Adding those results cannot reconstruct the single-band total. All files were bilinearly warped to the established 100 m projected grid. That can change population totals. Use this experiment for performance estimates only. The shifted Landsat stress grid and weather series provide no demographic evidence.

The circles are centered at 4.35° E, 50.85° N. The store scenario uses 16 by 16 circles at 2 km spacing, each with a 3 km radius. Read paired entries as **AMD EPYC 9V45 / Intel Xeon 6975P-C**, in milliseconds except the last column. Each machine ran 13 randomized rounds after a warm-up. These rows use four CPUs. Terrio was the fastest external reader by median in every row. Each pointwise interval compares Terrio to direct on the same host. [All 168 settings](tables/REPLICAS.md) · [2,352 calls including warm-ups](data/actions/52066925539.json)

| Request | Bands | Direct | 256 px SKV | Terrio | Terrio / direct, pointwise intervals |
|---|---:|---:|---:|---:|---|
| 3 km | 1 | 3.84 / 3.75 | 3.82 / 3.84 | 2.75 / 2.64 | 0.704 [0.647, 0.788] / 0.701 [0.657, 0.793] |
| 3 km | 20 | 14.45 / 16.23 | 21.94 / 24.31 | 20.49 / 22.79 | 1.433 [1.364, 1.534] / 1.388 [1.358, 1.421] |
| 30 km | 1 | 8.09 / 8.57 | 7.55 / 8.42 | 7.81 / 8.64 | 0.964 [0.944, 0.981] / 1.007 [0.962, 1.035] |
| 30 km | 20 | 33.78 / 40.96 | 57.12 / 67.35 | 59.56 / 77.07 | 1.758 [1.681, 1.829] / 1.867 [1.820, 2.011] |
| 256 locations | 1 | 7.44 / 9.22 | 8.23 / 9.73 | 12.52 / 15.61 | 1.683 [1.581, 1.745] / 1.735 [1.679, 1.774] |
| 256 locations | 20 | 35.65 / 45.34 | 59.92 / 73.09 | 47.98 / 62.45 | 1.329 [1.276, 1.378] / 1.374 [1.361, 1.402] |

On **one CPU** the closest alternative for the 20-band 3 km request was GDAL feature at 40.39 / 48.60 ms against 39.10 / 44.70 direct. The paired ratios were 1.046 [1.019, 1.054] and 1.086 [1.076, 1.121]. A large advantage on tiny multiband requests would be too strong a claim.

At four CPUs, compiling the 20-band input into 256-pixel SKV took 3.32 / 2.85 seconds. Storage increased from 195.32 to 222.98 MB. Each SKV query median was also higher than direct, so there is no modeled payback against direct in those rows. The single-band 30 km query would take an estimated 339 / 1,108 calls to amortize against direct. Neither machine recovered that investment within 13 rounds. The next comparison tests layout sensitivity separately.

### When smaller chunks pay for themselves

Changing only the layout question changes the practical advice. For recurring **20-band** queries on this particular grid, test 64-pixel chunks for localized requests and 128-pixel chunks with the byte-delta predictor for larger circles. Keep the existing tiled TIFF for a short job. The preparation clock and file size both matter.

The [separate comparison](https://github.com/FlorentCf/skarve/actions/runs/52069524111) paired all nine [SKV settings](layouts.py) with direct Skarve, Terrio, exactextract feature and GDAL feature. The baseline explicitly selects 256-pixel chunks, Deflate 3, independent bands, no prediction, summaries and build groups of four. The [selected-band test](tables/BANDS.md) below also invokes the compiler with no options. Both the single- and four-CPU budgets ran 13 measured rounds and a warm-up. All [2,184 calls](data/actions/52071313497.json) passed. This is exploratory tuning on a known input. The original population experiment remains the comparison with both GDAL and exactextract strategies.

Values below use **AMD EPYC 9V45 / Intel Xeon 6975P-C**, four CPUs. D denotes direct Skarve. The ratios are medians of D time divided by tuned SKV time for the listed profile. Columns give the same setting on both machines even where a different variant was marginally faster. The last column prices the complete build at its median cost against D.

| Request | D ms | 256 px SKV ms | Tested profile | Profile ms | D / profile [95% pointwise] | Payback vs D in calls |
|---|---:|---:|---|---:|---|---:|
| 3 km | 14.96 / 15.49 | 23.45 / 24.18 | 64, band | 3.67 / 3.51 | 3.974 [3.819, 4.891] / 4.415 [4.253, 4.656] | 289 / 207 |
| 30 km | 34.44 / 40.89 | 53.41 / 66.45 | 128, band, delta | 21.18 / 27.37 | 1.616 [1.566, 1.654] / 1.483 [1.458, 1.536] | 216 / 174 |
| 256 stores | 38.76 / 45.47 | 65.11 / 74.15 | 64, band | 33.21 / 38.98 | 1.163 [1.135, 1.174] / 1.165 [1.151, 1.186] | 587 / 381 |

For the small circle the direct, 256-pixel SKV and 64-pixel SKV readers used about 16.73, 19.09 and **1.37 MB** of logical reads on each machine. The paired 256-to-64 speed ratios were 6.18 and 6.86. The 64-pixel build took 3.26 / 2.47 seconds and required 228.0 MB. The 128-pixel delta profile took 2.86 / 2.35 seconds and occupied 192.1 MB. Even with fewer logical reads, 64-pixel SKV was slower on the 30 km circle than the 128-pixel delta profile. A count of bytes cannot price geometry, decompression or per-chunk work.

The **30 km** lowest medians came from different 128-pixel delta variants at 20.82 / 26.67 ms with build group settings 20 / 1. Both use [individually encoded bands](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/src/skv.rs#L4305-L4319). Neither means storing all twenty bands in one shared packet. The 128-pixel shared row-group variant took 65.88 / 82.09 ms. The nominally fastest variant first had the [lowest modeled total](data/export/all_in.csv) at 603 / 170 calls. At **one CPU**, the fastest median for the 256-store batch came from 64-pixel row groups. The lead over direct was small enough to require 1,276 / 4,788 batches for modeled payback. Do not select a single global default from these three queries.

### When only some bands are needed

**Keep the chunk-width choice explicit.** For these data I would start by trying `byte_delta_v1` on independently stored bands. Keeping 256 pixels per chunk and changing just the predictor was the most consistent single change. For Brussels I would also test 128 with that predictor, particularly when reading all twenty bands. The best median on every 3 km request was plain 64. One small change to a request could turn a useful layout into a poor one.

The [public follow-up](https://github.com/FlorentCf/skarve/actions/runs/52107013353) uses the Belgian stack, a four-band Landsat file, the small 20-slice weather file and a synthetic 20-band UInt16 stack. It pairs the direct reader with eight builds on each CPU budget. One [build](data/export/band_builds.csv) has no options. The other seven use the explicit recipes in the [predeclared design](DECISIONS.md#27-december--can-the-multiband-advice-transfer-to-a-subset). The 13 rounds, independent answer checks and opening boundaries match the other file trials. The other engines retain their original all-band comparisons. These exploratory cases cannot add registered wins.

All **192 builds** and **6,048 calls** passed on one AMD EPYC 9V74 worker. Across the 2,452,212 values checked, the largest error scaled by max(1, absolute reference) was 1.55 × 10⁻¹⁵. Every one of the 324 subset settings returned exactly the corresponding columns from the full-band query, including row order. Each request had one distinct answer across readers and CPU counts. The real no-options build used width 256, no prediction, Deflate, summaries, independent bands and a group of four. It agreed with explicit `band256` in inspected settings, logical digest and byte length. Different builds have distinct file digests. As a calibration check, 4 of the 48 pointwise intervals favored the explicit 256-pixel recipe over this matching no-options build. None favored the reverse. All 12 outputs of these two builds per raster had the same recorded build fields, including encoded payload size. The largest of those four ratios was 1.102 [1.004, 1.223] on the four-CPU synthetic first-four query. The two workers read separate files. Small differences deserve caution even with matched settings.

The next table compares the no-options time divided by the specified query time. Ratios above one favor the reader. Each row covers the same 48 settings. The counts summarize the designs on this machine. The 95% intervals are pointwise and share data, so they cannot establish a population win rate. Counts use the unrounded endpoints. An endpoint equal to one counts in the middle column.

| Reader | Paired median above 1 | Interval entirely above 1 | Includes 1 | Entirely below 1 |
|---|---:|---:|---:|---:|
| Plain 64 | 32 | 24 | 9 | 15 |
| 256 with byte delta | 43 | 39 | 9 | 0 |
| 128 with byte delta | 42 | 38 | 10 | 0 |
| Grouped rows 64 with byte delta | 9 | 8 | 1 | 39 |
| Grouped rows 128 with byte delta | 3 | 2 | 2 | 44 |

Here are four-CPU medians in ms on the **same Brussels file**. Spread selects bands 20, 1, 14 and 7, in that order. The last two columns give the paired direct TIFF / 128 delta query ratio and first modeled call with lower total cost than TIFF, including the 3,412 ms 128 delta build.

| Query | TIFF | No options | Plain 64 | 256 delta | 128 delta | TIFF / 128 delta [95%] | Calls |
|---|---:|---:|---:|---:|---:|---|---:|
| 3 km, all | 17.00 | 29.01 | 4.00 | 15.80 | 5.42 | 3.209 [3.036, 3.302] | 295 |
| 30 km, all | 43.06 | 71.07 | 41.41 | 54.58 | 27.18 | 1.582 [1.561, 1.618] | 215 |
| 30 km, spread | 9.97 | 11.74 | 18.04 | 7.91 | 9.67 | 1.018 [0.914, 1.119] | 11,119 |
| Stores, all | 48.71 | 81.89 | 41.85 | 68.39 | 44.41 | 1.097 [1.088, 1.106] | 794 |
| Stores, band 20 | 9.47 | 10.47 | 11.39 | 9.85 | 10.44 | 0.916 [0.878, 0.957] | never |

**One counterexample to switching to 64 by default.** The 30 km spread request took less time on the original file than with plain 64. TIFF / 64 was 0.589 [0.537, 0.642]. Even the no-options build was faster than plain 64 at 0.694 [0.626, 0.709]. The 256 delta reader gave TIFF / 256 delta of 1.254 [1.195, 1.409] here. Its estimated payback was 1,768 calls. The marginal medians for 128 delta imply a crossing too, but its interval spans parity. The resulting 11,119 is too unstable for capacity planning.

**A single band in a shared packet.** For band 20 on the synthetic grid with one CPU, grouped rows at 128 took 141.63 ms and read 45.92 MB logically. Independent bands at 128 with the same predictor took 8.73 ms and read 2.59 MB. The grouped version processed nearly as many logical bytes as for all bands. On one CPU in Brussels, 64-pixel grouped rows still had the lowest all-band store median at 93.08 ms. Against the 96.94 ms direct query the full build took a modeled 2,065 batches to recover.

**Limits of the default recommendation.** The 256 delta build was 14.5% smaller in Belgium, 12.9% smaller on Landsat and 13.6% smaller on the synthetic stack. The tiny weather file grew from 75,289 to 77,088 bytes. Its eight intervals against the no-options reader all included parity, with a lower bound as low as 0.895. Setup on that tiny file was noisy too. The no-options four-CPU builds took 113, 498 and 5 ms while using about 6 ms CPU each. Even two builds with matching parameters can differ. The two delta recipes each showed an observed first saving within 13 calls in only five settings, all on Landsat. This evidence supports testing the predictor. It leaves safety across other grids, distributions and reuse patterns open.

Use [every query and setup cost](tables/BANDS.md), the [paired ratios](data/export/band_pairs.csv) or **Workload mix → Compare selected bands** in the [dashboard](dashboard.html). The same disk and build costs apply to every selection from the same file. Each call processes every specified zone, including 256 stores for a batch. Estimates beyond the observed sequence assume the same query times at each repeat.

## Three more countries, original population files

**Test on the files you will serve.** A speed comparison in Brussels or Djibouti did not predict these results. Across three other countries, some direct alternative had a lower median than direct Skarve in **36 of 36** combinations of country, workload, CPU budget and runner. Once built, SKV had the lowest median of all ten implementations on every store batch. The mapped row-prefix implementation had the lowest on every 30 km circle.

The [plan](transfer.json) fixed the three countries, sites, geometry construction and sources before the [input-only job](https://github.com/FlorentCf/skarve/actions/runs/52057686946). Both machines agreed on [raster, geometry and reference hashes](data/definitions/transfer_inputs.json). These are native geographic WorldPop 2020 UN-adjusted grids with LZW compression and full-width, 512-row strips. Each circle has 128 segments and is drawn in local UTM. The 256 hypothetical stores use a 16 by 16 lattice with 2 km spacing. Each sum uses planar fractions of the original pixels. Real customer, census and traffic records play no part.

The [paired jobs](https://github.com/FlorentCf/skarve/actions/runs/52066906803) ran 13 rounds after one warm-up, one and four CPUs, with **5,040 of 5,040** [calls](data/actions/52069543175.json) passing including warm-ups. Read the pairs below as **Intel Xeon 6975P-C / 6973P-C**. Times are four-CPU medians in ms. The direct alternative is selected by median within each job. **P** reads the joint bounding window and [builds row prefixes during the call](boundary_sum.py). **M** maps full-raster prefixes prepared in advance. Both are sum-only algorithms.

| Location | Request | Direct Skarve | Lowest other direct | SKV | M | SKV cheapest after setup, calls |
|---|---|---:|---|---:|---:|---|
| San José, Costa Rica | 3 km | 96.96 / 104.71 | exactextract feature 28.19 / GDAL feature 30.52 | 4.41 / 4.78 | 3.62 / 4.02 | 28–62 / never |
| | 30 km | 97.91 / 104.45 | P 31.77 / 34.00 | 9.12 / 9.56 | 3.83 / 4.23 | never / never |
| | 256 stores | 57.55 / 60.99 | P 46.57 / 51.25 | 10.78 / 11.51 | 20.65 / 23.67 | 19+ / 21+ |
| Kandy, Sri Lanka | 3 km | 74.56 / 80.43 | exactextract feature 19.95 / 21.76 | 3.15 / 3.54 | 3.55 / 3.98 | 659+ / 924+ |
| | 30 km | 76.02 / 80.45 | P 26.71 / 29.00 | 9.01 / 9.40 | 3.82 / 4.12 | never / never |
| | 256 stores | 58.61 / 92.83 | P 36.47 / 40.75 | 10.69 / 11.42 | 19.96 / 23.22 | 29+ / 35+ |
| Lilongwe, Malawi | 3 km | 34.40 / 39.34 | Terrio 17.60 / 20.83 | 2.32 / 2.67 | 3.51 / 4.23 | 184+ / 236+ |
| | 30 km | 75.61 / 79.49 | P 24.33 / 26.37 | 8.25 / 8.54 | 3.80 / 4.13 | never / never |
| | 256 stores | 89.40 / 90.70 | P 37.53 / 40.39 | 11.26 / 11.58 | 20.00 / 22.92 | 36+ / 41+ |

The last column solves [build + calls × query](data/export/all_in.csv) against every priced line in this roster. Each build uses three attempts. A plus sign means every modeled count from there on. One call returns a complete table, including all 256 stores for a batch. Counts beyond 13 are extrapolations. Including only the [fastest external direct path](data/export/costs.csv) puts SKV payback between 19 and 112 calls across both CPU budgets. Including M materially raises the threshold. In Kandy at four CPUs, M took 292 / 324 ms to build, against 554 / 736 ms for SKV. Its file needed 96.0 MiB versus 26.6 MiB for SKV. The San José storage trade is even larger at 285.4 versus 21.2 MiB.

For the four-CPU **30 km** requests, the highest upper endpoint across all six pointwise M / SKV intervals was 0.504. For **256 stores** the smallest lower endpoint was 1.712. These replications are descriptive. No family-wide claim follows from selecting the fastest method after measurement. At **one CPU** Terrio led the direct methods for all 12 individual circles. P led for every 256-store batch. SKV led all-in on the batches only from 96 / 70 calls in Costa Rica, 303 / 174 in Sri Lanka and 334 / 181 in Malawi.

On the Costa Rica 3 km circle, direct Skarve and exactextract feature each recorded about 11.9 MB of logical reads on both machines. On the first machine Skarve used 97.3 ms of CPU in 97.0 ms elapsed and exactextract used 50.7 ms in 28.2 ms elapsed. This makes byte counts alone an inadequate explanation. Compare decoder work and available parallelism on wide strips. The input layout, country, hardware and geographic grid also differ from the Belgian study. [All settings and paired intervals](tables/REPLICAS.md)

### Let all readers use a tiled GeoTIFF

**The recommendation changes when everyone can convert.** In a separate [four-CPU replication](https://github.com/FlorentCf/skarve/actions/runs/52077568265), the 256-pixel SKV was never strictly cheapest at any positive number of identical calls across the 18 combinations of country, workload and host. This statement concerns the estimated **total** cost among 18 tested settings. It uses medians, assumes one request type between refreshes and gives no statistical guarantee at any individual crossing.

We added eight readers of a [standard COG](retile.py) built from each original strip file. Every COG reader pays for conversion once. Each COG uses 256-pixel Deflate tiles without overviews. Each grid and every sample is checked. SKV and the [mapped row table](SPECIALISTS.md) pay their own construction costs. The original direct paths start at zero. All [4,536 calls including warm-ups](data/actions/52079607680.json) passed. The two hosts were [A, Xeon 6973P-C](https://github.com/FlorentCf/skarve/actions/runs/52077568265/job/161026393707) and [B, Xeon 6975P-C](https://github.com/FlorentCf/skarve/actions/runs/52077568265/job/161026393997). Measurements from the preceding study stay separate.

| File | COG build A / B, ms | SKV build A / B, ms | Row table build A / B, ms | Disk MiB, original / COG / SKV / rows |
|---|---:|---:|---:|---:|
| Costa Rica | 447 / 412 | 773 / 640 | 777 / 689 | 24.3 / 20.6 / 21.2 / 285.4 |
| Sri Lanka | 294 / 272 | 679 / 539 | 330 / 283 | 31.8 / 26.4 / 26.6 / 96.0 |
| Malawi | 550 / 513 | 1,117 / 913 | 796 / 706 | 45.2 / 36.3 / 36.8 / 276.7 |

The next table shows query medians in ms on A / B. Terrio had the lowest external COG median in all 18 comparisons. **S** means Skarve on the COG, **T** Terrio on the COG and **M** the sum-only mapped row table. The last column gives the [lowest-cost prepared settings](data/export/all_in.csv) once they overtake every direct path, with the first call count on A / B. An arrow marks a later change of leader. Before the first crossing the cheapest path read the original file directly.

| Country | Request | SKV | S | T | M | Cheapest including preparation |
|---|---|---:|---:|---:|---:|---|
| Costa Rica | 3 km | 4.75 / 4.30 | 4.61 / 4.30 | 3.70 / 3.41 | 4.02 / 3.63 | T 17 / 18 |
| | 30 km | 9.64 / 9.01 | 9.88 / 9.17 | 10.56 / 9.25 | 4.18 / 3.67 | S 19 / 19 → M 58 / 51 |
| | 256 stores | 11.49 / 10.58 | 10.37 / 9.80 | 19.42 / 18.13 | 22.76 / 20.49 | S 12 / 12 |
| Sri Lanka | 3 km | 3.33 / 3.12 | 3.31 / 3.05 | 3.36 / 3.10 | 3.79 / 3.54 | S 17 / 17 |
| | 30 km | 9.35 / 8.90 | 9.59 / 9.10 | 9.90 / 9.10 | 4.06 / 3.88 | M 14 / 13 |
| | 256 stores | 11.95 / 10.91 | 11.16 / 10.26 | 19.65 / 18.33 | 22.52 / 20.02 | S 11 / 11 |
| Malawi | 3 km | 2.60 / 2.35 | 2.57 / 2.38 | 2.69 / 2.35 | 3.93 / 3.61 | S 32 on A, T 34 on B |
| | 30 km | 8.82 / 8.31 | 9.12 / 8.42 | 10.20 / 9.17 | 4.18 / 3.67 | S 32 / 27 → M 50 / 41 |
| | 256 stores | 12.43 / 11.17 | 11.43 / 10.29 | 20.69 / 18.83 | 23.40 / 20.48 | S 19 / 19 |

* **3 km.** In Costa Rica the T / S paired ratios were 0.794 [0.780, 0.900] and 0.776 [0.739, 0.835]. All four intervals in Sri Lanka and Malawi spanned parity. Do not select a vendor on hundredths of a millisecond.
* **30 km.** The SKV query median beat S in all six rows. Its higher preparation cost prevented that small difference from paying back before M became cheaper. M can make sense if sums are enough and the extra storage is acceptable.
* **256 stores.** S led the modeled totals after 11–19 batches. In Costa Rica its paired ratios against SKV were 0.898 [0.846, 0.942] and 0.913 [0.885, 0.968]. Skarve's logical reads fell from 13.75 MB on the original strips to 2.94 MB on the COG, against 3.67 MB on SKV. The other S / SKV intervals ranged up to 1.029. The two hosts agree on the **median** ordering across countries. These intervals are pointwise.

[All formats and matched comparisons](tables/FORMATS.md) · [Per-reader costs](data/export/formats.csv). Keep the original data when the application only needs one small answer. Price a standard tiled copy before choosing another persistent format. A different band count, compression, SKV layout, request mix or storage charge can change that choice.

## Several kinds of request before the next raster update

**Price the shared file once.** The **Workload mix** tab in the [offline dashboard](dashboard.html) lets you enter different numbers of calls against one population grid. These are models for planning. They assume the same reader handles every selected request and opens the file afresh. Different workloads may share a verified build of the file. A geometry-specific preprocessing cost cannot be shared across different polygons on that basis.

For an example, use the [one-of-each scenarios](data/export/mixes.csv) below. Each row describes a different set of four-CPU comparisons. The counts are **repetitions of the whole set** before updating the raster. The listed endpoints are exact consequences of the input medians in the [model](workload_mix.py). Variability in build or query times can move them considerably.

| Population file | One set of requests | Lowest modeled total at one set | When the least expensive option changes |
|---|---|---|---|
| Djibouti, registered experiment | Both radii, 12 road zones, 256 stores and 2,048 H3 cells | Terrio 461.03 ms. SKV including build 496.28 ms. Direct Skarve 674.08 ms. | SKV from set 2 locally, from set 3 or 4 in the [replications](https://github.com/FlorentCf/skarve/actions/runs/52049175449) |
| Djibouti, [14-method study](SPECIALISTS.md#a-different-index-for-population-sums) | The same five requests | Terrio 118.13 ms on A, exactcover 188.45 ms on B | Mapped row table from set 2 on both. SKV from set 7 / 15. |
| Brussels 20-band layout study | Both radii and 256 stores | Direct Skarve 88.16 / 101.85 ms | The 128-pixel delta family from set 101 / 85. The 64-pixel small-circle favorite never leads the mixed total. |
| Costa Rica, original transfer roster | Both radii and 256 stores | On-demand row prefixes 106.82 / 115.96 ms | SKV from set 8 / 9 |
| Sri Lanka, same roster | Both radii and 256 stores | On-demand row prefixes 83.64 / 91.82 ms | Mapped prefixes from set 6 on both. SKV from 59 / 60. |
| Malawi, same roster | Both radii and 256 stores | On-demand row prefixes 81.11 / 88.70 ms | Mapped prefixes from set 14 on both. SKV from 41 / 44. |
| Costa Rica, all 18 settings including COGs | Both radii and 256 stores | On-demand row prefixes 113.95 / 105.40 ms | Skarve on the COG from set 6 on both |
| Sri Lanka, all 18 settings | Both radii and 256 stores | On-demand row prefixes 90.76 / 83.44 ms | Skarve on the COG from set 5 on both |
| Malawi, all 18 settings | Both radii and 256 stores | On-demand row prefixes 89.29 / 86.94 ms | Skarve on the COG from set 9 / 8 |

The ordering of hosts is the same as in each experiment above. Each row only prices the readers present in that experiment. The registered Djibouti roster excludes the specialist and conversion arms by design. Add both in their respective follow-ups before choosing a storage format. If the application keeps the raster open across requests, use the interactive and session measurements instead.

### Can a different mix bring SKV back?

Yes in Malawi. In the 18-setting comparison, **four 3 km calls for each 30 km call, with no store batches**, makes SKV the cheapest single setting from 3,420 such sets on A and 1,827 on B. At 10,000 sets that would mean 193.44 / 178.12 seconds, compared with 194.54 / 179.91 on the COG. That small gap is an extrapolation from 13 rounds. We chose the example after seeing the results. It illustrates how a recommendation for repeated identical calls can change.

For Costa Rica and Sri Lanka the median model rules out an SKV lead over **any** request mix among these three tasks. We can check this without guessing how often a customer asks for each radius. Price the build and each of the three query types separately. The lower of two bills never exceeds their weighted average. If one fixed weighted average of the two readers' prices is below SKV on all four components, at least one of the two readers will cost less for any nonnegative combination of call counts. Each reader pays its own build once. Nobody has to buy both formats.

| Country | Weight on mapped row table A / B, remainder on Skarve reading the COG | Upper bound on best alternative time ÷ SKV time A / B | With build and round sensitivity |
|---|---:|---:|---:|
| Costa Rica | 7.31% / 6.37% | 0.9815 / 0.9905 | 0.9843 / 0.9984 |
| Sri Lanka | 4.50% / 5.54% | 0.9981 / 0.9899 | 1.0028 / 1.0060 |
| Malawi | 4.41% / 0.20% | 1.0098 / 1.0124 | 1.0124 / 1.0219 |

The [calculation](mix_bounds.py) uses [exact weights](data/export/mix_bounds.csv), rounded here. Even in Malawi the best competing bill can be at most 1.24% higher than SKV under those medians. To test fragility we kept the weights fixed, priced SKV at its fastest observed build and each alternative at its slowest, then let each workload omit any one paired round or retain all rounds. The conclusion survives this check for Costa Rica. The bound for Sri Lanka crosses 1, leaving the question open under those changes.

Even the identical-request result is sensitive. On Malawi B, omitting round 3, 5, 8 or 11 under those favorable build assumptions gave SKV a projected lead on the small circle after 536,729 calls. Do not design a deployment around such a crossing. Test the actual request distribution, cache policy and update schedule on the target machine.

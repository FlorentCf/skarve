# Skarve against other zonal statistics engines

**There is no general speed lead.** On original files, exactextract, GDAL, Terrio and Cogzilla each beat direct Skarve on at least one registered comparison. A compiled Skarve snapshot can change that ordering. Even when the snapshot already exists, GDAL beat it in a national batch. When zones stay fixed, another approach can be more than ten times faster. The right comparison depends on what must be computed and what can be reused.

**I recommend holding this revision.** A separate correctness test made a reported maximum fall from 8,192 to 7 by widening a polygon. Other cases erased the only valid observation or reversed the median. [Small-contact reproducer](AUDIT.md#a-larger-polygon-can-produce-a-smaller-maximum-in-skarve). In a second test with ordinary integer coordinates, [four equal areas](AUDIT.md#a-balanced-diamond-changes-the-median-and-majority) gave a median of 500 where the lower weighted median was 9. Both failures affect TIFF and SKV.

This report evaluates [`63efb72361b9f4abd6b102a4292ac45da09c148b`](CANDIDATE.md), the first frozen v0.5.0 release candidate. The original measurements on `0d5a4f5` are [preliminary](data/export/preliminary.csv). They have their own ledgers and never contribute a Skarve timing to this comparison. The first holdout preceded performance inspection. The release run used the same locked cases. A [three-country extension](HORIZON.md#three-more-countries-original-population-files) added fresh population workloads.

| Question | Where to check |
|---|---|
| Which correctness issues are reproducible? | [Numerical and HTTP checks](tables/VALIDATION.md), [rational controls](data/export/affine_checks.csv), [oracle audit](AUDIT.md) |
| Which results support a formal decision? | [Registered tables](tables/PRIMARY.md), [306 decisions](data/export/decisions.csv), [losses](LOSSES.md), [printed interval sources](data/intervals.csv) |
| What if my data, program or query sequence differs? | [Population planning](HORIZON.md), [access patterns](tables/ACCESS.md), [observed sessions](tables/SESSIONS.md), [format choices](tables/FORMATS.md) |
| How do other architectures fare? | [Specialized methods](SPECIALISTS.md), [alternative pixel rules](PIXEL_RULES.md), [design trade-offs](ARCHITECTURE.md) |
| Which tools and settings ran? | [Methods and outcomes](METHODS.md), [environment](ENVIRONMENT.md), [landscape](COMPETITIVE_LANDSCAPE.md) |
| Can I check the results? | [Run the audit](REPRODUCE.md), [protocol](BENCHMARK_METHODOLOGY.md), [decision log](DECISIONS.md), [offline dashboard](dashboard.html) |
| What conclusions are justified? | [Executive summary](EXECUTIVE_SUMMARY.md), [claim wording](CLAIMS.md), [priorities](BACKLOG.md) |

## What counts as a win here

The main comparison asks for **the fraction of each native cell covered by the polygon in grid coordinates**. A population sum adds the value of every valid pixel times that fraction. Cell centers, touched pixels and spherical or ellipsoidal fractions can give different answers. Each has a separate place in the [accuracy audit](AUDIT.md) and [method inventory](COMPETITIVE_LANDSCAPE.md).

A warm process opens the same GeoPackage and GeoTIFF, or the GeoPackage and a declared index, and produces a numeric table. Workers import packages before measurement and release input files after each call. The operating system can keep pages warm. The local Xeon Platinum 8573C offered a hard CPU affinity budget of one or four. These are elapsed times on a shared machine. [Environment and counters](ENVIRONMENT.md)

Two Skarve paths each faced eight external configurations, including both exactextract Python and GDAL strategies, exactextractr, terra, Terrio and Cogzilla. All consumed decision slots even if ineligible. Testing SKV against direct Skarve adds 18 more. An eligible reader must return a complete, correctly keyed table within tolerance with matching semantics. A missing, unsupported or incorrect setting has no speed verdict. No competitor inherits a failure on an unrelated statistic.

* **Intervals.** Divide rival time by Skarve time within each randomized round and take the median across rounds. Above one favors Skarve. The simultaneous sign intervals split 5% family error over 306 planned comparisons and two stages. A win needs the entire interval above 1.05. A loss needs it below 1/1.05. An interval wholly inside that band establishes practical equivalence. Anything else with eligible data is inconclusive.
* **Confirmation.** One warm-up and 21 measured rounds per setting gave [3,960 recorded slots](data/rc/measured/closed-63efb72). Six unresolved contrasts met the predefined conditions. They triggered a complete second block for 3 km, 30 km and retail on four CPUs, with one warm-up and 31 fresh rounds for every reader. Only the six specified comparisons could use that second decision. All six remained inconclusive. The [960 new slots](data/rc/measured/confirm-63efb72) add no wins, losses or equivalences. The stages are kept separate.
* **Scope.** Only this family supports formal wins and losses. The remaining comparisons use 13 randomized pairs and pointwise 95% intervals unless identified as diagnostics. Selecting the fastest configuration after measurement can inflate apparent performance. In particular, changing SKV tile size, comparing a new release, picking a GDAL strategy and choosing an API are separate observations.

## The registered result

| Target and comparison set | Win | Loss | Equivalent | Inconclusive | Excluded | Planned |
|---|---:|---:|---:|---:|---:|---:|
| Direct against external settings | 60 | 15 | 0 | 49 | 20 | 144 |
| Existing SKV against external settings | 111 | 1 | 0 | 12 | 20 | 144 |
| Existing SKV against direct | 11 | 0 | 0 | 7 | 0 | 18 |

Direct Skarve beat every eligible external configuration in **2 of 18** workload and CPU combinations. Both used four CPUs. An existing SKV did so in **11 of 18**, comprising all five Djibouti workloads on one and four CPUs, plus the 4,096 rectangles on four CPUs. These statements cover only the registered roster. The SKV counts describe the query after preparation. They cannot establish a saving on the first job.

The local four-CPU results below give stage-one medians in milliseconds per complete batch. The last column lists every external setting with a supported material advantage over direct Skarve after applying the decision rule. The lowest marginal median can belong to a different tool. See [both CPU budgets, paired intervals and exclusions](tables/PRIMARY.md).

| Workload | Direct | SKV | Lowest eligible external median | Supported advantage over direct |
|---|---:|---:|---|---|
| Population within 3 km | 34.05 | 3.77 | Terrio 19.28 | exactextract feature, GDAL feature |
| Population within 30 km | 117.92 | 11.17 | exactextract feature 53.47 | exactextract feature and raster, GDAL feature, Terrio |
| 12 road catchments | 165.20 | 27.15 | exactextract raster 80.51 | exactextract raster, GDAL feature |
| 256 overlapping stores | 124.60 | 46.84 | Terrio 126.22 | None established |
| 2,048 H3 cells | 232.32 | 64.01 | Terrio 145.94 | None established |
| 416 national reporting areas | 45.67 | 52.10 | GDAL feature 50.64 | None established |
| Six coastal districts, five statistics | 7.28 | 7.13 | Terrio 9.72 | None established |
| Four Landsat bands, five statistics | 38.13 | 37.79 | Terrio 63.58 | Direct beat all six eligible settings |
| 4,096 disjoint rectangles | 86.41 | 67.60 | Terrio 172.33 | Direct beat all seven eligible settings |

**The six confirmations.** Each compared direct Skarve on four CPUs. With 31 pairs, the final ratios and simultaneous intervals were 1.002 [0.862, 1.066] against exactextract raster at 3 km, 0.883 [0.724, 1.113] against GDAL raster, 1.062 [0.673, 2.010] against exactextractr and 0.821 [0.622, 1.244] against Cogzilla at 30 km. For retail they were 1.174 [0.992, 1.575] against exactextract raster and 0.956 [0.724, 1.335] against Terrio. Even the near-unity result at 3 km leaves room for a material difference.

**Single-CPU counterexamples.** On the 3 km request Terrio took 16.16 ms against 32.46 for direct Skarve. The paired ratio was 0.494 with simultaneous interval [0.393, 0.596]. On the national batch GDAL raster took 50.19 ms against direct at 71.43 and SKV at 72.34. The ratios were 0.703 [0.540, 0.793] and 0.684 [0.503, 0.808]. It beat both. The four-CPU comparison with GDAL on this same batch was inconclusive.

**Strongest direct evidence.** The 4,096 rectangles are axis-aligned with fractional boundaries on a masked Rwanda night-lights grid. Of those zones, 1,666 have no valid support. Against Terrio the interval was [1.272, 4.581], with a paired ratio of 1.819. Landsat is a different strength, requesting all five statistics across four original bands. Terrio relative to direct was 1.522 [1.069, 2.868]. The SKV median was a little lower than the direct median, yet Terrio relative to SKV was 1.529 [1.006, 2.752]. The adjusted interval reaches inside the practical margin. A slightly better sample median cannot substitute for stronger evidence.

**What can we say against the strongest reader?** For each of the 36 workload, CPU and target combinations take the lowest median paired ratio among the eligible external settings. The smallest lower endpoint and smallest upper endpoint across their simultaneous intervals bound this minimum. The [derived bounds](tables/PRIMARY.md#the-strongest-eligible-external-setting) use only the registered decisions. At 30 km on four CPUs, exactextract feature had the lowest competing time median. GDAL feature had the lowest paired ratio against direct Skarve at 0.4467, just below 0.4472 for exactextract feature. The bounds for the minimum were [0.323, 0.628] against direct and [2.887, 7.476] against an existing SKV. The direction is clear for each Skarve path even though the data leave several candidates for the strongest external setting.

Across the full 36, the bounds left more than one possible external leader in 35. In the exception, the four-CPU H3 comparison against direct Skarve, Terrio was the only possible external minimizer, yet its interval still included parity with Skarve. Knowing which rival to test first and having enough evidence to declare a loss are separate questions.

**Transfer limits.** The [population study](HORIZON.md) compares more countries, 20 age and sex layers, repeated calls, administrative enrichment and the full cost of using a prepared file. The [specialist study](SPECIALISTS.md) shows what changes if only a sum is needed or the same polygons recur. Neither comparison is in the decision counts above.

## When is building an index worth it?

On four CPUs with the original population strips, the 3 km request first costs less with a new SKV at **12 calls against direct Skarve** or **23 against Terrio**. The second estimate ranges from 15 to 36 calls under the [simultaneous timing sensitivity check](tables/PRIMARY.md#how-uncertain-is-payback). Allowing the build price to vary across the three actual builds widens that to 15–50. At 30 km the estimate against the fastest direct alternative is **9 calls**, with ranges of 6–16 and 6–23. A batch counts as a single call regardless of how many polygons it contains.

Against the fastest eligible reader that needs no build, **9 of 18** workload and CPU combinations had a finite crossing throughout these ranges. Eight admitted both a finite crossing and none at all. The one-CPU administrative batch had no crossing throughout. This matters even where the point estimate looks attractive. At four CPUs the 256-store estimate is 5 batches, yet the upper end with fixed build time is 10,164. Small differences between separately estimated query times can move a payback date by orders of magnitude.

These are scenarios based on the first-stage marginal medians. A single fixed implementation must supply all calls in each scenario. [Observed cumulative sessions](tables/SESSIONS.md) test a fresh build and real request sequence. They include additional competitors and may cross sooner, later or never. Revising a population file before the crossing erases the projected saving.

## Accuracy comes before timing

An [independent reference](oracle.py) intersects polygons with cell footprints using GEOS, takes shortcuts for fully covered or empty blocks and uses accurate summation. Weighted ranks also have [rational-mass controls](rank_oracle.py). The [gate](agreement.py) requires a complete set of IDs and statistics, agreement on missing values and an absolute discrepancy at most 10⁻⁵ × max(1, |reference|). For a sum of ten million this can permit 100 units. Minima, maxima and the requested discrete ranks must match exactly. A zero count cannot pass as a small positive one. For a known empty sum, missing and zero conventions are normalized.

* **Holdout.** Direct and indexed Skarve passed all 18 registered workload and CPU combinations. The worst scaled discrepancy for either path was 1.316 × 10⁻¹³. At a tighter 10⁻⁹ diagnostic bound, four settings per traversal of exactextract Python and GDAL and all 18 exactextractr settings had an exceedance. Terrio and Cogzilla stayed below that tighter bound wherever eligible. This check changes no registered decision.
* **Outside the sampled geometries.** The [translated-grid test](AUDIT.md#a-larger-polygon-can-produce-a-smaller-maximum-in-skarve) found a release-blocking counterexample shared by direct and indexed Skarve. On a one-metre grid at a four-million-metre origin, extending a polygon by one more representable coordinate step can lose a previously included cell. Changing the origin or direction can alter the result. How often real data encounter this case is unknown.
* **Exact ties.** On an [integer-coordinate diamond](AUDIT.md#a-balanced-diamond-changes-the-median-and-majority), both paths returned class shares 0.25, 0.25, 0.25, 0.25. One class lost 2⁻⁵³ of a cell in the underlying coverage. The median changed in both APIs. Among 49 deliberately balanced diamonds, 23 had a rank disagreement, 21 had a majority disagreement in `carve` and 8 had one in `zonal_stats`. A guarantee of the correct rank over computed masses alone would miss this failure.
* **Changing grids and geometry.** An [exact rational reference](AUDIT.md#which-grid-changes-preserve-the-answer) found incorrect ranks or minority classes on 10 of 108 combinations of geometry and raster values in at least one grid. Every failure involved an exact decision boundary. A polygon with a hole failed even with unequal class areas. All 18,144 rows passed on count, pixels, sum, mean, extrema and their locations.
* **Partitioning.** [The four-window test](AUDIT.md#does-merging-partials-or-crossing-tiles-cause-the-rank-problem) returned the same fields as a single call in all 2,880 complete merges per pass. That included 1,152 wrong decisions repeated across orders, splits and layouts. Six distinct polygons exposed the tie failure. Missing and duplicate windows were recognized throughout.
* **TIFF decoding.** On nine [short-read and shared-block checks](AUDIT.md#can-a-short-tiff-read-spoil-a-later-answer), all 216 windows and 15,480 zone and band pairs per pass matched an independent reference. The checks include both big-endian and little-endian BigTIFF files.
* **Does that explain the speed results?** Of 5,914,161 valid primary band-cell contributions, 696 had positive weights at most 10⁻⁵. [Removing all of those](AUDIT.md#could-small-contacts-have-changed-the-holdout-verdict) changed no pass decision on a requested field, even though 17 unrequested extrema changed. Direct and SKV also passed an additional five-field check on all 6,830 original sum-only rows. The small-contact defect remains a separate concern.
* **Versions, definitions and failures.** terra 1.9-50 with the supplied CRS used ellipsoidal cell fractions. All 18 comparisons per Skarve path therefore stay outside the planar verdicts. The older Belgian WorldCover exclusion was a timeout. The earlier GDAL NaN failure involved an undeclared NaN alongside a finite NoData sentinel. The original Landsat request exceeded Cogzilla’s 512-block limit. The [audit](AUDIT.md) gives individual causes and preserves failed attempts.
* **Choose the area and rank conventions first.** A geographic fraction based on cell area, a projected grid average and a spherical surface average need not be equal. The [weather comparison](AUDIT.md#how-much-does-that-change-an-actual-temperature) reproduced different, defensible conventions in xagg and xESMF. A weighted interpolated quantile is likewise different from selecting an observed value at a cumulative mass threshold. A failure to produce the requested definition says nothing about unrelated sums.

## How much weight to put on a result

Randomized pairing helps control order effects. It cannot remove shared cache, changing CPU frequency, host contention or correlation between adjacent rounds. The family correction limits false decisions under the [paired-sample assumptions](BENCHMARK_METHODOLOGY.md#statistical-decision). It supplies no probability that another dataset or computer will exhibit the same advantage.

An [independent calculation from raw clocks](audit_decisions.py) reproduced all 306 release decisions and all 306 preliminary decisions. On [comparing those decisions](data/export/revisions.csv), 277 matched. Fourteen earlier wins and four losses became inconclusive. Seven earlier inconclusive comparisons became wins and four became losses. None switched directly between a supported win and a supported loss. These were separate runs, so a change of verdict cannot identify a change of engine speed.

For each of the 198 supported decisions, the median paired ratio stayed beyond the same practical margin both early and late in its selected stage, and whether the Skarve target ran before or after its rival. [Split sizes and ratios](data/export/sensitivity.csv) are diagnostics. Small subsets alone would be weak evidence.

Two new public jobs repeated all 306 slots each with 13 paired rounds. Of 396 checks of the 198 supported decisions, 394 retained the margin in the median paired ratio. In 391 the entire pointwise interval retained it, including both repetitions of every loss. The five exceptions all involved direct Skarve against exactextractr. For the 3 km request on one CPU on both runners and four CPUs on the second, the lower endpoint fell below 1.05. [Replication checks](data/export/replications.csv)

The [complete public replications](https://github.com/FlorentCf/skarve/actions/runs/52049175449) use two AMD EPYC 9V74 runners. The single-CPU road catchments provide an important reversal. Locally, exactextractr took 220.19 ms against direct Skarve at 124.75 ms, a ratio of 1.586 [1.070, 4.084] after adjustment. On the first public machine the same medians were 70.50 and 76.99 ms. On the second they were 68.68 and 76.81 ms. The two paired ratios reversed to 0.913 [0.856, 1.030] and 0.899 [0.839, 1.003]. Both pointwise intervals include parity. Treat the local advantage as machine-specific.

[A third complete public job](https://github.com/FlorentCf/skarve/actions/runs/52093874659) repeated the 13-pair comparison later on another EPYC 9V74. It replaced a planned same-host time check when the study moved to public runners. It cannot isolate the effect of elapsed time. Of 198 supported decisions, 197 retained the margin in the median and 195 across the pointwise interval, including all 16 losses. The single-CPU road case again had an exactextractr advantage at the median, 72.53 ms vs 81.01 ms, ratio 0.903 [0.812, 1.048]. The other two intervals crossing the margin involved direct Skarve against exactextractr at 3 km and GDAL raster on roads, both on one CPU.

Of 90 combinations of method and workload, 80 passed in every setting of the initial sample and all three public jobs. All 80 returned a single [output fingerprint](data/export/host_answers.csv) apiece over 120 timed calls each, including both CPU budgets. On each of the nine workloads direct and indexed Skarve also matched each other. [Replication counts and exclusions](tables/PRIMARY.md#did-the-same-method-return-the-same-table-across-machines)

A stable output digest proves repeatability for that exact result representation. Independently checking the values matters because two paths can share a defect. The [program, environment and answer receipts](data/export/public_environments.json) bind each public replication to the source files used in that job. Compiler and library versions, input hashes, code and thresholds all matter for a re-run. See the [release revalidation rules](CANDIDATE.md) before applying a claim to another build.

## What a new user sees

The [package settings experiment](https://github.com/FlorentCf/skarve/actions/runs/52089783174) uses four CPUs on a Xeon Platinum 8370C, with one warm-up and 13 randomized paired rounds. A user asks explicitly for fractional pixels, full resolution, the right bands, IDs and columns, and otherwise leaves scheduling and traversal to each library. Skarve returns its default pandas table. Exactextract and GDAL use their normal strategies. The 3 km, 30 km and store requests also tried two terra versions. On this geographic grid those defaults use ellipsoidal cell fractions and stay separate. Default terra 1.9-67 on projected Landsat passed the same gate at 799.54 ms. Cogzilla could not open that requested extent under its 512-block limit.

| Warm defaults, median ms | Direct | Existing SKV | exactextract | GDAL | exactextractr | Terrio | Cogzilla |
|---|---:|---:|---:|---:|---:|---:|---:|
| 3 km | 26.49 | 3.25 | 15.09 | 15.26 | 29.40 | 13.89 | **4.00** |
| 30 km | 84.15 | 6.96 | 54.29 | 53.24 | 69.02 | 34.55 | **31.98** |
| Drive | 89.18 | 14.68 | 63.28 | 60.43 | 89.64 | **52.30** | 58.64 |
| Admin | **30.51** | 31.78 | 69.87 | 33.66 | 116.92 | 48.93 | 106.82 |
| Coast | 4.53 | 4.63 | 6.43 | 5.88 | 25.24 | **4.45** | 12.23 |
| Boxes | **41.45** | 27.71 | 357.59 | 56.68 | 684.99 | 71.38 | 660.81 |
| 256 stores | 82.74 | 32.39 | 137.59 | 114.56 | 203.80 | **54.17** | 241.46 |
| H3 | 167.67 | 28.45 | 375.73 | 208.76 | 512.00 | **62.27** | 567.58 |
| Landsat | **21.00** | 13.84 | 66.20 | 60.77 | 392.98 | 34.86 | Limit |

Bold identifies the lowest median **without a prebuilt raster index**. Direct Skarve achieved this on 3/9. An existing SKV had a lower median than the best eligible external reader on 8/9, with coast the exception. The paired GDAL / direct ratio on admin was 1.104 [1.070, 1.122] and Terrio / direct on Landsat was 1.643 [1.594, 1.701]. For coast the Terrio / direct ratio was 0.967 [0.899, 1.126]. That interval spans appreciable advantages in either direction.

**A default can include caching.** On all eight successful workloads Cogzilla kept an input descriptor open through its default context. Other eligible readers reported zero. The measured Cogzilla / direct ratios on the two radii were 0.151 [0.149, 0.155] and 0.379 [0.375, 0.390]. This is a legitimate steady-state advantage for a user with that lifetime. The registered warm-file test instead requires zero retained input handles, using a scoped Cogzilla context. No default time here replaces a fresh-file result.

**Prepared geometry and two CPUs.** Materializing the polygons before opening the raster gave four-CPU direct / SKV medians of 25.77 / 2.73, 83.05 / 6.00 and 84.44 / 33.28 ms for 3 km, 30 km and stores. The corresponding fastest external times were 12.51 (Terrio), 28.47 (GDAL feature) and 58.12 (Terrio). In a separate ordinary two-CPU file block the direct / SKV readings were 25.47 / 2.36, 82.38 / 5.63 and 99.23 / 35.28. For 416 administrative areas GDAL raster took 33.36 ms versus 43.04 direct and 43.79 SKV at two CPUs. That study reused the four-CPU index. Use the [balanced store-size study](HORIZON.md#how-many-stores-per-batch) to examine CPU scaling on the same artifacts.

### Fresh Python and R processes

**Terrio had the lowest elapsed median at all three sizes.** The [fresh-process controls](data/rc/public/defaults/measured/imports-cold) start the clock before spawn and stop after imports, the checked workload, delivery of the normalized table to the parent and teardown. Correctness checking happens outside the clock. Operating-system file caches can be warm. The worker requests records for Skarve and keeps the optional pandas import as an explicit control. Four-CPU times are in ms.

| Request | Direct | SKV | Direct with pandas | SKV with pandas | Terrio | Best exactextract traversal | Best GDAL adapter |
|---|---:|---:|---:|---:|---:|---|---|
| 3 km | 165.94 | 139.49 | 435.73 | 409.09 | 57.56 | Feature 145.48 | Feature rows 140.81 |
| 30 km | 219.49 | 144.32 | 491.05 | 417.13 | 79.32 | Feature 183.72 | Feature rows 178.19 |
| 256 stores | 224.69 | 171.66 | 499.00 | 442.32 | 108.24 | Raster 244.96 | Feature rows 246.82 |

The Terrio / direct ratios were 0.347 [0.344, 0.353], 0.359 [0.356, 0.367] and 0.457 [0.449, 0.511]. Native executable comparisons have different outputs and startup costs. The [R worker](worker.R) loads its own runtime and spatial dependencies. At 3 km exactextractr took 4,072.19 ms in this fresh-process study. A long-lived R user should consult the warm results instead.

**An import defect mattered.** The original worker preloaded pandas for all Skarve calls, even when returning records. In the archived [original cold block](data/rc/public/defaults/measured/cold), direct took 432.19 / 489.87 / 494.71 ms. The explicit control in the same randomization as the records path quantifies that choice. At 3 km direct without / with pandas was 0.381 [0.378, 0.386] in a fresh process, but 1.002 [0.995, 1.015] with imports off the clock. The corresponding warm high-water marks were 56.66 vs 158.83 MiB. Direct records at 3 km and 30 km were still slower than Python exactextract and GDAL in a fresh process. Dropping the import does not erase the remaining gap.

The same [warm import study](data/rc/public/defaults/measured/imports-warm) covered all nine cases at both budgets. At 30 km the four-CPU medians were 82.82 ms direct, 5.82 indexed and 30.67 for GDAL feature with row output. At 256 stores they were 83.31, 31.36 and 65.23 for the fastest external reader, Terrio. The pandas preloads remain in the original primary memory figures. Across **1,878** successful measured Skarve answers from the original primary, confirmation and warm import comparisons, one serialized digest per case appeared, including both CPU budgets and both raster paths. [Digests](data/export/answers.csv) · [Clocks and memory](tables/ACCESS.md).

#### How much of the first call is an optional dependency?

A [separate four-CPU control](https://github.com/FlorentCf/skarve/actions/runs/52101914700) identified a large one-time cost. In the full Python environment, the records adapter loaded **pyproj 3.8.0** after its callback had been set up. The same native-grid workloads were also executable with site packages disabled. The [210 trials](data/rc/public/imports) each used a fresh process. Results matched exactly across all five starting states within each workload. The largest scaled error against the independent reference was 4.11 × 10⁻¹⁵.

| Starting state | HTTP query / process ms | 3 km query / process ms | 416 regions query / process ms |
|---|---:|---:|---:|
| Ordinary environment | 93.93 / 194.23 | 112.71 / 211.90 | 112.53 / 212.61 |
| Preload NumPy | 82.88 / 242.29 | 100.45 / 257.94 | 100.88 / 258.31 |
| Preload pyproj | 17.81 / 193.08 | 35.60 / 208.98 | 35.20 / 209.89 |
| Preload pandas | 64.12 / 520.48 | 82.54 / 535.29 | 81.95 / 547.99 |
| Python with site packages disabled | 16.05 / 101.30 | 34.01 / 118.78 | 33.22 / 119.04 |

The loopback COG included zero artificial delay. Its server saw the first request 83.84 ms after starting the ordinary call and 7.69 ms after starting the preloaded one. Loading pyproj cost 75.64 ms. The paired preloaded / ordinary query ratio was 0.190 [0.187, 0.193]. Including process startup and the import gave 0.999 [0.979, 1.007]. The server delivered the same 982,492 bytes for each open. This explains why a faster first query can offer little end-to-end relief.

With site packages disabled, the three process ratios were 0.524 [0.520, 0.528], 0.563 [0.555, 0.565] and 0.561 [0.548, 0.574]. That control also changes interpreter startup and removes optional functionality. None of the three tasks required reprojection. [All starting states](data/export/imports.csv) · [Paired contrasts](data/export/import_pairs.csv) · [Interpretation](AUDIT.md#which-dependencies-are-inside-the-first-call).

### Does the Python reader disadvantage exactextract?

We tried one 0.3.0 wheel with [four pairs of readers](pip_readers.py) at four CPUs. The alternative environments used Rasterio and either Fiona or GeoPandas via Pyogrio, with and without Arrow. The package builds, conversions and GDAL libraries can differ together. The original osgeo route had the lowest exactextract median on all nine workloads even after letting each setup choose its faster traversal. The following table compares the best feature or raster timing for each setup. All 1,260 calls in the group passed. It gives no evidence that the registered reader stack systematically held exactextract back on these files.

| Median ms | osgeo | Rasterio + Fiona | Rasterio + Pyogrio | Rasterio + Pyogrio Arrow |
|---|---:|---:|---:|---:|
| 3 km | 15.08 | 16.42 | 20.28 | 22.51 |
| 30 km | 31.51 | 33.78 | 38.31 | 40.22 |
| 256 stores | 95.23 | 198.09 | 212.53 | 211.92 |
| H3 | 275.19 | 378.93 | 388.84 | 391.76 |
| Roads | 42.32 | 85.60 | 94.11 | 92.01 |
| Admin | 55.73 | 336.17 | 373.46 | 364.95 |
| Coast | 7.70 | 17.22 | 22.00 | 21.78 |
| Landsat | 84.56 | 97.42 | 98.12 | 103.24 |
| Boxes | 239.30 | 386.74 | 397.19 | 390.69 |

**The R extension.** Two other blocks on this worker let terra 1.9-67 use planar grid fractions. The [adapter](worker.R) first verifies the grid and uses matching coordinate values without geographic CRS labels. This changes the meaning of the requested fraction. On 3 km, 30 km and roads, the planar terra medians were 26.28, 140.75 and 214.03 ms. Exactextractr took 29.83, 52.06 and 68.93. R controlledburn gave the shortest R medians here at 21.44, 37.69 and 55.96 ms, below Skarve direct at 25.42, 82.45 and 87.99. That advantage did not extend to SKV at 2.45, 5.87 and 14.03.

On H3, terra took 26,807.85 ms against 534.55 for exactextractr, 361.11 for R controlledburn and 167.91 for direct Skarve. For the five-statistic coast and Landsat workloads, terra took 32.54 and 815.67 ms and exactextractr took 26.64 and 398.97. Skarve direct returned the same requested results in 3.64 and 19.17 ms. The [complete records](data/rc/public/defaults) retain the separate default-area readings and the Cogzilla Landsat limit.

### Does the version of exactextract change the choice?

[This four-CPU test](data/rc/public/dev) ran all 13 methods in the same randomization on an [EPYC 7763 worker](https://github.com/FlorentCf/skarve/actions/runs/52095473380). All 1,638 calls passed. The Python release wheel was 0.3.0. Both [release source](https://github.com/isciences/exactextract/tree/94f5882ad6904d9d44d9199164d671fa48dc78eb) and [development source](https://github.com/isciences/exactextract/tree/c41ab0f4741c25c5aa12676c8963242e0079f4c6) used the same compiler, GCC 14.2, and the same adapter. R compared 0.10.1 with the [0.11.0 development snapshot](https://github.com/isciences/exactextractr/tree/6e0226c30d6ba99755ceb536e796559b0667abd7). Entries are four-CPU median ms with paths reopened. F and R in the Python columns mean feature and raster traversal. The final column lets every external reader compete, including the development builds.

| Case | Direct | SKV | Python wheel F / R | Release source F / R | Development F / R | R stable / dev | Lowest external median |
|---|---:|---:|---:|---:|---:|---:|---|
| 3 km | 29.21 | 2.63 | 12.87 / 21.46 | 12.98 / 21.44 | 12.93 / 21.76 | 27.72 / 28.54 | Terrio 12.25 |
| 30 km | 96.02 | 6.19 | 28.38 / 29.18 | 29.02 / 29.19 | 28.64 / 29.36 | 48.15 / 48.46 | GDAL F 27.63 |
| Drive | 101.94 | 14.39 | 52.22 / 38.92 | 58.41 / 38.93 | 58.20 / 38.77 | 66.47 / 63.56 | Python dev R 38.77 |
| Admin | 30.36 | 28.77 | 83.63 / 61.34 | 83.43 / 61.66 | 82.80 / 61.06 | 139.14 / 134.97 | GDAL R 35.48 |
| Coast | 3.68 | 3.81 | 8.28 / 7.81 | 8.18 / 7.91 | 8.27 / 7.89 | 27.38 / 26.61 | Terrio 4.76 |
| Boxes | 40.09 | 25.71 | 467.03 / 276.69 | 464.06 / 270.06 | 468.30 / 270.64 | 798.81 / 800.42 | Terrio 64.65 |
| Retail | 84.29 | 32.91 | 140.27 / 95.84 | 139.61 / 96.20 | 137.20 / 96.31 | 189.07 / 183.64 | Terrio 46.04 |
| H3 | 156.85 | 25.47 | 435.11 / 292.82 | 436.00 / 293.14 | 438.01 / 293.29 | 610.77 / 599.80 | Terrio 53.71 |
| Landsat | 19.04 | 12.63 | 90.13 / 111.57 | 89.40 / 110.88 | 89.60 / 109.67 | 442.73 / 429.63 | Terrio 33.53 |

Across the nine cases, paired development / source-release medians ranged from 0.988 to 1.011 for Python F and 0.990 to 1.007 for Python R. For R's exactextractr the development / stable range was 0.969–1.006. The largest packaging effect appeared on drive-time feature traversal. The source-built release / wheel ratio was 1.119 [1.081, 1.129], compared with 0.993 [0.984, 1.007] for development / release built alike. A wheel-to-development comparison alone would give a misleading impression of a regression. [All 45 within-package contrasts](data/export/package_pairs.csv).

On those drive polygons the raster traversal of the development build achieved 0.382 [0.377, 0.395] of direct Skarve's elapsed time. The prebuilt SKV median was below every external median on all nine cases. Both claims are descriptive. No timing here includes making the SKV. The readings also illustrate the risk of predicting close results on another VM, particularly for admin.

### Four Python workers sharing four CPUs

What if an application already has a pool? The [four-worker test](batch_readers.py) partitions one GeoPackage by consecutive feature IDs. Each worker opens its own handles, selects its rows and returns IDs and results. The [adapter](pool_reader.py) reassembles them on the clock and audits closure, CPU affinity and child CPU time. Both GDAL and exactextract get both traversals, with either threads sharing a 128 MiB cache budget or processes with 32 MiB each. Each worker requests a single GDAL thread. Pool initialization is outside the repeated query clock.

All [1,050 calls and warm-ups](data/rc/measured/batch-readers-63efb72) passed. These are elapsed medians in ms. Lowest columns select among the indicated four settings. Every process result shown in the final column used GDAL feature traversal.

| Workload | Direct Skarve | Existing SKV | Terrio | Lowest unpartitioned GDAL or exactextract | Lowest thread pool | Lowest process pool |
|---|---:|---:|---:|---|---|---:|
| 12 road catchments | 119.16 | 21.86 | 68.92 | exactextract raster 58.45 | exactextract feature 87.86 | 79.73 |
| 416 reporting areas | 35.46 | 35.09 | 64.19 | GDAL raster 40.73 | GDAL raster 34.88 | 25.40 |
| 256 stores | 117.19 | 46.62 | 88.96 | exactextract raster 160.81 | GDAL feature 196.99 | 186.47 |
| 2,048 H3 cells | 217.46 | 46.81 | 122.33 | GDAL feature 343.93 | GDAL feature 229.33 | 217.78 |
| 4,096 rectangles | 49.21 | 36.95 | 90.81 | GDAL raster 89.75 | GDAL feature 59.60 | 52.74 |

**The regional batch changed the recommendation.** With an existing GDAL feature process pool the paired time ratios were 0.712 [0.649, 0.995] against direct Skarve and 0.734 [0.641, 0.950] against SKV. The cost of reaching four ready processes was 476 ms in this instance. Compare 87 ms of CPU during a query with 74 ms direct and 72 ms for SKV. The sum of the coordinator and child high-water marks was 336 MiB, an upper bound which can double-count shared pages. Skarve's single-process peaks were about 52 MiB. For exactextract the best regional setting was raster traversal on four processes, 37.14 ms.

On the rectangles the same GDAL pool closed much of the gap. Its ratio against direct was 1.130 [0.983, 1.238]. On the irregular road polygons and store circles the unpartitioned alternatives remained attractive. The [full comparison](tables/ACCESS.md) shows that the best way to use the CPU budget depends on geometry, read amplification and how long the client can retain the pool.

### When the service already holds the data

In the [resident control](data/rc/public/methods/measured/resident), inputs are prepared before timing. A handle may refer to a file. The engine can read on demand and cache data. In the 25-request control each in-process engine instead opens a raster in the timed session, reuses it and closes after the last result. **Sabre** is an already running [loopback service](sabre.py) using one request per polygon. Client and server share the four-CPU budget. We retained its full response, including the cost of extra statistics. The documented QUERY verb with a JSON body avoided a 414 response to a 66,603-byte GET. All 1,022 calls across the resident, service and interactive blocks passed.

| Four CPUs, median ms | Direct | SKV | Terrio | exactextract feature | GDAL feature | Cogzilla | Sabre |
|---|---:|---:|---:|---:|---:|---:|---:|
| Resident, 3 km | 2.15 | 2.69 | 0.54 | 1.03 | 1.05 | 0.99 | 34.67 |
| Resident, 30 km | 2.68 | 5.91 | 6.40 | 10.14 | 8.90 | 29.51 | 107.06 |
| Resident, 256 stores | 54.95 | 33.21 | 21.23 | 81.12 | 61.29 | 196.54 | 8,346.31 |
| Resident, 12 road zones | 7.99 | 14.35 | 24.47 | 19.53 | 18.78 | 49.41 | 432.20 |
| Resident, 416 areas | 33.37 | 34.72 | 44.98 | 57.90 | 31.18 | 96.69 | 744.06 |
| Session, 25 distinct visits | 110.14 | 27.42 | 30.52 | 76.09 | 76.25 | 68.72 | 859.16 |
| Session, 25 repeats | 34.56 | 21.27 | 28.94 | 31.18 | 29.29 | 30.16 | 844.28 |

Direct Skarve's resident result was faster than its SKV query by median on both radii, roads and admin. Terrio / direct ranged from 0.254 [0.229, 0.271] at 3 km to 2.391 [2.347, 2.521] at 30 km. On admin, GDAL feature / direct was 0.937 [0.822, 0.947]. Sabre's 256-store total includes 256 serial loopback requests. A batch endpoint or simultaneous clients could behave differently. Server high-water marks and protocol bytes are separate fields in the [data](data/export/cells.csv).

In the two persistent sessions the paired Terrio / SKV ratios were 1.112 [1.061, 1.138] and 1.358 [1.331, 1.440]. These omit SKV construction. The [broader response test](HORIZON.md#time-until-an-interactive-answer) adds a lazy Terrio handle and a sum-only alternative, changing the choice for repeated visits.

## Which route fits a 512 MiB worker?

[This four-CPU test](data/rc/public/methods/measured/rss) enforced a 512 MiB high-water budget, including imports. It set GDAL and scoped Cogzilla caches to 32 MiB. The monitor polls the process as often as every 10 ms and also checks the worker’s own reported peak. Overshoot is possible. Other workers, the parent and kernel file cache are outside the budget. The table shows the largest recorded process RSS in MiB across measured calls where available.

| Reader | 30 km | Four-band Landsat | 20-band stress |
|---|---:|---:|---:|
| Skarve records | 67.45 | 63.03 | 68.21 |
| Skarve SKV records | **50.81** | **53.16** | **59.16** |
| Skarve with pandas | 169.53 | 165.30 | 170.35 |
| SKV with pandas | 153.41 | 155.26 | 161.30 |
| Terrio | 112.14 | 99.82 | 175.97 |
| exactextract feature | 128.29 | 117.93 | 188.62 |
| exactextract raster | 151.53 | 123.93 | Exceeded |
| GDAL feature | 132.32 | 127.80 | 167.28 |
| GDAL raster | 180.16 | 138.89 | 278.30 |
| Cogzilla | 343.91 | Block limit | Block limit |
| exactextractr | Exceeded | Exceeded | Exceeded |
| Planar terra | 268.60 | 414.55 | 467.55 |

**The records paths used the least memory here.** That claim is conditional on the three requests, file boundary and Python environments. With pandas imported, Terrio used less than either Skarve path at 30 km and Landsat. The other available GDAL row conversions appear in [the full measurements](tables/ACCESS.md). Full-resolution Landsat and the stress raster exceeded a source-block limit in Cogzilla before the memory question could be answered.

The four crossings were 516.09 MiB at 30 km, 516.82 MiB on Landsat and 519.81 MiB on stress for exactextractr, and 514.93 MiB for exactextract raster on stress. The first occurred after a successful warm-up. Once a process was stopped, its subsequent attempts remain unavailable. Across the 588 scheduled slots there were 505 successes, four budget crossings, two block failures and 77 unavailable slots. A budget failure can be caused by the dependency stack even if the core algorithm itself would fit.

## When the raster is already an array

**Skarve was never the fastest sum-only implementation in this test.** On all 14 sum workload and budget pairs at least one of the three specialist coverage recipes had a lower median. This is a different starting point from both reopening a TIFF and holding a file handle open. The [decoded experiment](https://github.com/FlorentCf/skarve/actions/runs/52092384118) prepares each tool's own pixel and geometry representations once outside timing. No pixel weights or answers are precomputed. Query timing includes coverage, reduction and the returned table. Reported peak RSS includes setup and the runtime.

Each of the 388 settings passed on the same Xeon 6975P-C, including all 5,432 calls. The main sum comparison has 21 readers, including both exactextract traversals over GDAL MEM or NumPy, both GDAL traversals with two output paths, xvec, rasterix, exactextractr, terra and three [Skarve input types](decoded.py). For the specialists the ready-made inputs include packed pixel-coordinate vertices and zero for invalid samples. A caller starting with geographic coordinates or arbitrary masks must price that conversion.

| Sum, ms | Skarve array, 1 CPU | Skarve array, 4 CPU | GeoDataFrame, 4 CPU | Eager xarray, 4 CPU | Fastest external besides three Rust recipes, 4 CPU | Fastest Rust recipe, 4 CPU |
|---|---:|---:|---:|---:|---|---|
| 3 km | 1.73 | 1.81 | 2.04 | 2.70 | Terrio 0.46 | exactcover 0.077 |
| 30 km | 2.79 | 3.07 | 3.35 | 3.89 | Terrio 4.64 | burnscars 0.868 |
| Drive | 7.01 | 7.11 | 7.79 | 7.92 | exactextract NumPy raster 13.88 | exactcover 1.169 |
| 256 stores | 13.94 | 10.87 | 12.45 | 11.61 | Terrio 15.53 | exactcover 3.047 |
| H3 | 20.84 | 12.30 | 14.04 | 13.36 | Terrio 23.83 | exactcover 6.116 |
| 416 areas | 38.11 | 21.77 | 29.90 | 22.98 | GDAL feature 23.16 | burnscars 3.065 |
| Boxes | 30.18 | 17.33 | 20.16 | 18.12 | GDAL feature 20.31 | exactcover 5.672 |

At 3 km, exactcover / Skarve array was 0.042 [0.041, 0.046] on four CPUs. At 30 km burnscars / Skarve was 0.281 [0.271, 0.297], and at 416 areas 0.140 [0.123, 0.144]. Never advertise the first gap as a full-file speedup. At 3 km the additional rasterix paths took 3.85 and 3.78 ms with a grouped sum included. xvec took 7.26 and 17.70 ms. The Skarve array process had a 328 MiB high-water mark with the input already decoded.

**Five statistics.** A separate 16-method series requested sum, count, mean, minimum and maximum. At four CPUs the coast favored Terrio at 2.31 ms over Skarve array at 2.95, with Terrio / Skarve of 0.809 [0.751, 0.839]. Four-band Landsat reversed this. Terrio was fastest externally at 12.30 ms against Skarve's 4.98, ratio 2.487 [2.368, 2.576]. On one CPU GDAL feature narrowly led the coast by median (2.56 vs 2.59) and Skarve led Landsat (5.74 vs Terrio at 12.79).

**R controls.** In a separate four-CPU series, stars on 3 km, 30 km and roads took 662.20, 655.87 and 3,350.29 ms. The R raster adapter took 26.59, 54.65 and 273.39 ms, and direct Skarve on the supplied arrays took 2.18, 3.16 and 7.33. An estimated 65 GiB dense weight matrix for the H3 batch prevented that larger stars test within the available memory. Those untested comparisons have no ranking. [All three series](tables/ACCESS.md).

## Other rasters and batch sizes

On a [fresh public Xeon 8573C](https://github.com/FlorentCf/skarve/actions/runs/52089788624), the same four-CPU path-to-table boundary tested changes in format, missing data, layer count and geometry. Times below are query medians in ms. The last column prices the SKV build on this machine and reports the first strictly cheapest positive horizon against all eligible settings here. A dash means none. These thresholds assume an unchanged task and omit any separate, unmeasured alternatives.

| Request | Direct | SKV | Best eligible external | Build ms / use |
|---|---:|---:|---|---:|
| Rwanda buildings, 416 sums | 61.66 | 48.04 | Terrio 120.25 | 131.22 / 10 |
| Corine, 6 districts, count and range | 6.68 | 7.07 | Terrio 32.43 | 48.99 / — |
| São Miguel GPW, 6 sums | 3.26 | 3.22 | Terrio 3.76 | 3.80 / 99 |
| Sparse RGB, one polygon with 256 parts, five statistics | 5.46 | 7.15 | GDAL feature 15.77 | 27.06 / — |
| Landsat, 32 × 32 blocks, four bands and five statistics | 15.70 | 12.06 | Terrio 35.36 | 210.95 / 58 |
| 20 daily temperature layers, 15 zones and five statistics | 3.66 | 3.80 | Terrio 3.23 | 6.46 / — |
| First 16 store sums | 105.00 | 8.90 | exactextract raster 30.59 | 275.21 / 13 |
| First 64 store sums | 107.66 | 20.31 | Terrio 41.46 | 275.21 / 14 |
| Local file from the HTTP workload | 6.66 | 5.90 | Terrio 10.86 | 193.68 / 254 |
| Synthetic 20-band stress, one polygon | 102.81 | 94.91 | Terrio 193.29 | 11,788.18 / 1,492 |

**Temperature.** Terrio / direct was 0.887 [0.823, 0.924] and Terrio / SKV 0.839 [0.807, 0.868]. This is a 50,983-byte array stack with a small query, illustrating the cost of the API around the arithmetic. [Different definitions of geographic weights](AUDIT.md#how-much-does-that-change-an-actual-temperature) can change temperature estimates independently of performance.

**Stores.** Exactextract raster / direct was 0.291 [0.284, 0.301] for 16 and Terrio / direct was 0.380 [0.334, 0.398] for 64. Against a prebuilt SKV these ratios were 3.432 [3.318, 3.658] and 2.020 [1.775, 2.127]. See [the full batch-size experiment](HORIZON.md#how-many-stores-per-batch) before projecting to other counts.

**Synthetic stress.** This is a 4,096² raster with 20 bands, 556,592,860 compressed bytes, and a single polygon. Terrio / direct was 1.877 [1.799, 1.897] and Terrio / SKV was 2.061 [1.965, 2.127]. Direct reported 61.08 MB of logical reads, SKV 63.79 MB, Terrio 67.80 MB and exactextract raster 556.76 MB. The large build cost relative to the small query saving makes the indexed route a poor short-session choice. Cogzilla reported a 720-block extent over its 512 limit here and 3,536 blocks on fragmented Landsat. This stress test addresses locality. The [observed 20-band data](HORIZON.md#age-and-sex-breakdown-across-20-observed-bands) answer the demographic question.

**Native median.** A separate 30 km request took 88.31 ms direct and 7.41 indexed. No external native setting in that block shared the requested definition and passed. Python and R exactextract and Terrio interpolated. Cogzilla used another area convention and a midpoint at equal mass. The GDAL traversals and the tested terra route did not expose a matching operation. No competitive win follows. The [four-percentile study](#four-lower-weighted-percentiles) demonstrates a comparable implementation instead.

## Statistics beyond a sum

The [statistics study](https://github.com/FlorentCf/skarve/actions/runs/52090221855) ran 13 measured warm-file pairs per setting plus one warm-up on an EPYC 7763. The next tables give median ms after imports. Each method opens the inputs and returns a checked table. Every row below refers to a separate comparison. The fastest external time is selected from the eligible medians for that row. The [full tables](tables/FILES.md) include all alternatives and both CPU budgets.

### Moments, classes and additional weights

| Request | Direct, 4 CPU | SKV, 4 CPU | Lowest external, 4 CPU | Lowest external, 1 CPU |
|---|---:|---:|---|---|
| Moments, 3 km | 28.97 | 2.38 | Terrio 12.16 | Terrio 11.29 |
| Moments, 30 km | 96.59 | 6.85 | GDAL feature 27.74 | Terrio 37.72 |
| Moments, 256 stores | 82.48 | 33.79 | Terrio 45.93 | Terrio 85.04 |
| Moments, roads | 101.58 | 14.61 | exactextract raster 38.65 | GDAL feature 53.32 |
| Moments, 416 areas | 30.17 | 31.02 | GDAL raster 34.99 | GDAL raster 35.41 |
| Moments, coast | 3.74 | 3.97 | Terrio 4.71 | Terrio 5.00 |
| Moments, four Landsat bands | 23.01 | 14.90 | Terrio 39.88 | Terrio 64.92 |
| Corine majority, minority, variety | 8.85 | 8.63 | Terrio 36.91 | Terrio 51.98 |
| Corine shares of 23 classes | 9.35 | 8.71 | GDAL feature 110.70 | GDAL feature 98.10 |
| Weighted lights, 416 areas | 69.28 | 50.46 | Terrio 147.36 | GDAL feature 282.09 |
| Weighted lights, 4,096 boxes | 61.06 | 41.88 | Terrio 91.78 | GDAL feature 102.98 |

The [moments request](higher.py) includes the mean, population variance and population standard deviation. The [reference](higher_oracle.py) uses a second pass for squared deviations. **Processor budget matters.** For the 416-area moments, GDAL raster / direct was 0.673 [0.667, 0.680] on one CPU and 1.167 [1.031, 1.199] on four. On the weighted boxes, GDAL feature / direct went from 0.844 [0.834, 0.859] to 2.162 [2.108, 2.214].

The weighted requests compute both a sum and a mean using building weights on the Rwanda night-light grid. The [common weight preparation](higher_oracle.py) aligned a sub-billionth-pixel header difference, kept pixel order and zero-filled missing weights. Include 262.28 ms and 3,150,738 bytes if starting from the distributed inputs. This is common to every method. A separate four-CPU SKV build for the values cost 80.82 ms. For 416 areas the indexed path first undercut direct at five uses by medians.

All 2,436 attempted answers passed. Terrio's zonal API did not expose a full class-share table in the tested version. Two unsupported warm-ups and 26 unavailable calls stay in the [ledger](data/rc/public/metrics). Direct Skarve had the lowest median among paths without a prebuilt value index on 5/11 requests on one CPU and 7/11 on four CPUs. SKV query medians were below every external method on 10/11 and 11/11. The class results are for the observed polygons. The [balanced diamond counterexample](AUDIT.md#a-balanced-diamond-changes-the-median-and-majority) limits any claim about exact ties.

### Four lower weighted percentiles

Compute p25, p50, p75 and p95 in one call. The [reference](rank_oracle.py) groups equal values, sums binary64 coverage as integer masses and takes the first observed value reaching each threshold. All 27,344 requested values or nulls agreed when repartitioning the oracle. The [audit](AUDIT.md#a-direct-test-of-the-requested-percentile-definition) documents the choice of convention. We also let exactextract, GDAL and the R tools supply coverage arrays or frequencies and paid for the extra reduction in the timed call. Those custom routes can answer the request even when a native median uses a different rule.

| Four percentiles | Direct, 1 / 4 CPUs | SKV, 1 / 4 CPUs | GEOS reducer, 1 / 4 CPUs |
|---|---:|---:|---:|
| 3 km | 28.97 / 29.13 | 2.44 / 2.43 | 12.35 / 12.63 |
| 30 km | 95.67 / 97.50 | 7.94 / 8.02 | 55.43 / 38.34 |
| Roads | 102.26 / 103.52 | 17.12 / 16.45 | 60.01 / 30.51 |
| 256 stores | 142.57 / 88.25 | 58.99 / 37.78 | 149.93 / 69.08 |
| 2,048 H3 cells | 191.64 / 175.09 | 118.73 / 47.24 | 299.03 / 151.87 |
| 416 areas | 55.49 / 34.90 | 57.57 / 30.62 | 35.35 / 18.07 |
| 4,096 boxes | 122.11 / 60.81 | 102.55 / 47.42 | 127.73 / 76.10 |
| Coast | 4.25 / 4.23 | 4.17 / 4.27 | 6.24 / 5.56 |

The [custom GEOS reduction](geos_percentiles.cpp) gave the lowest external median in all 16 comparisons. **On the 416 areas it beat both Skarve paths at both budgets.** At four CPUs the GEOS / direct ratio was 0.517 [0.506, 0.591], and GEOS / SKV was 0.593 [0.569, 0.607]. On the other seven requests SKV had the lower median than every external method on both budgets. For the roads at four CPUs, exactextract raster plus a reduction over pixel arrays took 42.01 ms, and the same traversal with per-value shares took 49.91 ms. Both were well below direct Skarve.

All 13 settings targeting the same rank definition passed. Cogzilla disagreed on 30 km, roads, stores, H3 and coast at both budgets, leaving 140 raw invalid answers including warm-ups. Its ground-area weighting and midpoint convention remain a distinct calculation even on the three requests where values coincided. The classification applies to these ranks alone.

## Satellite bands and layout

For **the same four Landsat bands** we read an irregular polygon from the original strips and a second TIFF with 32 × 32 Deflate tiles. Both requests return sum, count, mean, minimum and maximum on each band. A third, **synthetic** input stresses locality on a 4,096 × 4,096 grid with 20 shifted bands, one circle and a sum per band. It cannot stand in for observed demographic data.

The [additional paired run](data/rc/measured/satellite-63efb72) gives the best external setting and an explicit workaround for a block-count limit. Times are milliseconds through numeric output in a warm process. All comparisons use 13 measured rounds and a warm-up. The ratio is Terrio / direct Skarve with a pointwise interval.

| Request | CPUs | Direct | Existing SKV | Terrio | Cogzilla in pieces | Paired ratio |
|---|---:|---:|---:|---:|---:|---:|
| Original bands | 1 | 55.95 | 47.03 | 68.70 | 368.56 | 1.199 [1.078, 1.491] |
| Original bands | 4 | 22.72 | 15.73 | 41.68 | 361.71 | 1.826 [1.715, 2.032] |
| Small tiles | 1 | 36.98 | 45.18 | 75.08 | 652.76 | 2.104 [1.852, 2.184] |
| Small tiles | 4 | 21.42 | 17.98 | 51.38 | 705.65 | 2.419 [2.215, 2.899] |
| Synthetic stack | 1 | 365.59 | 339.37 | 623.05 | 2,751.90 | 1.735 [1.358, 1.959] |
| Synthetic stack | 4 | 132.42 | 140.65 | 256.14 | 2,532.73 | 2.036 [1.825, 2.244] |

**The block limit matters.** Cogzilla refused the unmodified requests, which spanned 1,060, 3,536 and 720 source blocks against a 512-block limit. The [full-resolution adapter](cogzilla_blocks.py) includes splitting, reading and reassembly on the clock. It required 3, 8 and 2 calls respectively. Every split table passed. Both attempts remain visible in the [file tables](tables/FILES.md). At four CPUs the synthetic stack took 559 MiB peak for the split reader, 252 for Terrio, 58 for direct and 50 for SKV. That comparison includes each runtime.

**An existing index can lose.** With one CPU on small tiles the direct / SKV ratio was 0.805 [0.740, 0.836]. On the four-CPU stack the two paths had a ratio of 0.967 [0.836, 1.119]. With a 14.94 s build the stack had no modeled payback against direct at four CPUs. Against Terrio alone it reached payback at 130 calls, a poor reason to convert if direct Skarve is available. The [build scenarios](data/export/costs.csv) for the original bands on four CPUs put the first cheaper use of SKV at call 50 against direct and 14 against Terrio.

## Native commands from launch to closed output

A single-use command has a different cost from a call in an imported Python runtime. [One public Xeon 6973P-C](https://github.com/FlorentCf/skarve/actions/runs/52089007580) ran both studies and the input residency test below. Every command starts a process, reads its own inputs and writes the answer. Validation follows the clock. The CSV requires only IDs and sums. A separate GeoJSON experiment requires those plus all geometries. This allows Terrio to compete on equal terms because its CSV also writes geometry. [All 3,332 original commands](data/rc/public/commands/measured) in the two output studies passed, including warm-ups. [The 476 untimed checks of Linux I/O](data/export/cli_io.csv) also passed. Every replay matched the answer checksum and length of all 14 original calls for that configuration.

**The 30 km population sum is a counterexample to a general claim about command speed.** At four CPUs, GDAL feature and the C++ exactextract feature and tuned parallel strategies each beat direct Skarve in both output formats on the paired point estimates and pointwise intervals. With GeoJSON, Terrio beat direct Skarve with one CPU as well. At 3 km direct Skarve was faster than every other package in the two rosters at both budgets. On the 416-area job, serializing the features grew Skarve's output from 11,031 to 5,306,430 bytes, and the 4-CPU median from 24.38 to 55.90 ms.

Four-CPU medians in ms. The two timing columns in each group give Skarve and the fastest eligible **external median** for that output. C++ P means exactextract raster-parallel with `--max-cells 1`. GDAL F and R use its feature and raster traversals. The final column shows the first request count at which the SKV build plus queries is cheaper than every other priced option, including direct Skarve. It uses the library build on this worker and straight lines through individual medians.

| Request | CSV direct / SKV | Fastest external CSV | GeoJSON direct / SKV | Fastest external GeoJSON | SKV crossing CSV / GeoJSON |
|---|---:|---|---:|---|---:|
| 3 km | 22.51 / 2.73 | GDAL F 37.93 | 23.59 / 2.90 | Terrio 29.21 | 12 / 12 |
| 30 km | 66.35 / 5.45 | GDAL F 57.06 | 63.89 / 5.48 | Terrio 47.31 | 5 / 6 |
| 256 stores | 63.75 / 26.50 | C++ P 103.20 | 72.93 / 34.88 | C++ P 148.07 | 7 / 7 |
| 2,048 H3 cells | 114.11 / 20.34 | C++ P 128.54 | 122.70 / 25.78 | C++ P 160.39 | 3 / 3 |
| Road network | 67.47 / 11.79 | C++ P 58.98 | 75.28 / 16.49 | C++ P 76.52 | 5 / 4 |
| 416 areas | 24.38 / 24.42 | GDAL F 50.55 | 55.90 / 55.24 | GDAL R 210.67 | None / 10 |
| Disjoint boxes | 30.85 / 19.54 | C++ P 88.67 | 38.16 / 26.23 | C++ P 129.49 | 7 / 7 |

For roads the paired C++ P / direct ratio was 0.870 [0.848, 0.896] for CSV and 1.010 [0.951, 1.067] for GeoJSON. At one CPU the fastest external CSV command on that batch was GDAL feature, at 73.83 versus 67.56 ms direct. For 30 km GeoJSON the paired Terrio / direct ratios were 0.898 [0.881, 0.915] on one CPU and 0.726 [0.715, 0.750] on four. Across both CPU budgets, every pointwise interval comparing another package to existing SKV favored SKV in this experiment. [Both budgets and the other configurations](tables/FILES.md) include all the slower settings. These secondary results have no adjustment for selecting the fastest median.

### CSV on two more machines

[The native CSV replications](https://github.com/FlorentCf/skarve/actions/runs/52083187143) ran serially within each public job. A is the [Xeon Platinum 8573C](https://github.com/FlorentCf/skarve/actions/runs/52083187143/job/161044508229), B the [AMD EPYC 7763](https://github.com/FlorentCf/skarve/actions/runs/52083187143/job/161044508512). All eight settings passed on every workload. [All 3,136 calls](data/actions/52084464003.json) include one warm-up per setting. The output is a table with a feature ID and its population or light sum. Here are the four-CPU medians in milliseconds per complete command.

| Batch | Direct A / B | SKV A / B | Fastest external setting A / B | External ms A / B |
|---|---:|---:|---|---:|
| 3 km | 23.57 / 30.93 | 2.63 / 3.16 | GDAL feature | 36.98 / 43.21 |
| 30 km | 68.33 / 89.59 | 5.47 / 6.69 | GDAL feature | 55.24 / 65.40 |
| 12 road zones | 73.57 / 95.54 | 12.79 / 15.40 | Parallel exactextract, smaller blocks | 64.44 / 75.71 |
| 256 stores | 66.04 / 89.14 | 28.21 / 35.14 | Parallel exactextract, smaller blocks / exactextract raster | 108.23 / 128.72 |
| 2,048 H3 cells | 125.43 / 159.53 | 21.89 / 26.86 | Parallel exactextract, smaller blocks | 141.83 / 171.41 |
| 416 reporting areas | 26.62 / 31.04 | 26.47 / 31.29 | GDAL feature / GDAL raster | 52.85 / 64.41 |
| 4,096 rectangles | 32.39 / 41.02 | 20.84 / 25.94 | GDAL raster / parallel exactextract, smaller blocks | 91.46 / 110.74 |

Two losses for direct Skarve recur on four CPUs. GDAL feature / direct at 30 km was 0.812 [0.796, 0.824] and 0.730 [0.720, 0.734]. The parallel exactextract / direct ratios on road zones were 0.869 [0.831, 0.881] and 0.792 [0.756, 0.810]. With one CPU, GDAL feature had the lowest external median for both queries. It led direct Skarve on B and trailed on A. Across budgets and hosts the direct Skarve median beat every external command in 22 of 28 settings.

**An existing SKV** had the lower median in all 168 paired comparisons with external commands. Each 95% pointwise interval lay above 1 in the external / SKV direction. For a new index the four-CPU Djibouti builds cost 236 / 257 ms. At 30 km and for the road batch, the model puts the first cheaper call at four versus direct Skarve and five versus the fastest external command on both hosts. At 3 km the index pays back against the best external command on call seven but against direct Skarve only on call 12 / 10. Choosing a slower comparator can make preparation look more attractive. The [full tables](tables/REPLICAS.md) retain the slower settings too.

### Return the geometry as well

On [AMD EPYC 9V45](https://github.com/FlorentCf/skarve/actions/runs/52081747833/job/161039950897) and [Xeon Platinum 8573C](https://github.com/FlorentCf/skarve/actions/runs/52081747833/job/161039951436), all [3,528 commands](data/actions/52083210973.json) returned correct IDs, geometries and sums, including warm-ups. This is a separate native command experiment. Each executable starts afresh and writes a GeoJSON FeatureCollection. The [validator](native_commands.py) accepts a one-part MultiPolygon wrapper. It checks polygon rings and vertices. These jobs also include the native Terrio executable.

Direct Skarve had a lower median than every external reader in **23 of 28** workload, CPU and host combinations. SKV with construction already paid did so in **28 of 28**, although the original Skarve reader was faster on the 416-area file in all four comparisons. These are counts of observed medians. An unqualified speed claim still fails.

| Four CPUs, one new process per batch | Direct A / B, ms | SKV A / B, ms | Fastest external setting A / B, ms | Paired external / direct and pointwise interval A / B |
|---|---:|---:|---|---|
| 3 km | 20.83 / 23.03 | 3.12 / 2.52 | Terrio 25.18 / 25.38 | 1.194 [1.180, 1.253] / 1.086 [1.067, 1.122] |
| 30 km | 56.38 / 68.18 | 5.47 / 5.54 | Terrio 41.61 / 45.64 | 0.725 [0.721, 0.760] / 0.664 [0.645, 0.687] |
| 12 road zones | 65.55 / 77.45 | 14.89 / 16.75 | Parallel exactextract, smaller blocks 68.80 / 74.50 | 1.039 [1.019, 1.097] / 0.950 [0.925, 1.001] |
| 416 reporting areas | 46.72 / 60.71 | 47.38 / 61.11 | GDAL feature 185.47 / GDAL raster 232.45 | 3.956 [3.904, 4.050] / 3.820 [3.796, 3.835] |

The table shows AMD then Intel. Terrio led direct Skarve at 30 km on **both** CPU budgets on both hosts. On four CPUs the 201 / 240 ms median SKV builds would pay back on call four against direct Skarve or call six against Terrio. The price is per complete application invocation with its output. A service that keeps the reader open needs [different evidence](tables/SESSIONS.md).

### What happens if the files start outside the page cache?

[This four-CPU test](page_cache.py) makes a private copy of each required input. Linux `mincore` must show **zero** pages resident before the cold arm and **all** pages before the warm arm, for both the vector and the actual raster input. Each paired command writes GeoJSON with full geometries. Both arms still start a fresh executable. Filesystem metadata, programs, libraries and the storage layer below the guest OS can be warm.

| Request | Direct cold / warm ms | Paired cold / warm | Existing SKV cold / warm ms | Paired cold / warm |
|---|---:|---:|---:|---:|
| 3 km | 28.90 / 22.82 | 1.249 [1.218, 1.272] | 4.26 / 2.90 | 1.482 [1.318, 1.623] |
| 30 km | 80.49 / 66.34 | 1.223 [1.182, 1.238] | 8.53 / 5.34 | 1.592 [1.527, 1.631] |
| 256 stores | 84.70 / 71.95 | 1.189 [1.101, 1.221] | 48.15 / 35.71 | 1.356 [1.318, 1.372] |
| 2,048 H3 cells | 127.40 / 125.46 | 1.029 [0.984, 1.066] | 36.74 / 25.60 | 1.453 [1.383, 1.464] |
| Roads | 89.10 / 74.34 | 1.206 [1.188, 1.220] | 20.23 / 15.59 | 1.306 [1.273, 1.335] |
| 416 areas | 55.64 / 53.21 | 1.040 [1.025, 1.068] | 57.24 / 53.84 | 1.034 [1.010, 1.076] |
| Disjoint boxes | 41.20 / 37.91 | 1.118 [1.087, 1.146] | 29.51 / 25.85 | 1.148 [1.120, 1.191] |

All 1,764 scheduled calls passed. Each of the 819 measured pairs produced the same answer across cache states. In 58 of 63 settings the pointwise interval lay above one. In 62 the median penalty appeared in **both** order subsets. [The full cache ledger](data/export/input_cache.csv) also gives file pages after each command, read counters, pairing order and the other seven commands.

**Terrio's advantage at 30 km survived both states.** Its paired time relative to direct Skarve was 0.742 [0.726, 0.768] cold and 0.718 [0.685, 0.754] warm. SKV remained the fastest median of all methods for that request. Its median physical reads were 1,212,416 bytes cold compared with 9,129,984 for direct. Both warm medians were zero. For roads the tuned C++ / direct ratios were 1.010 [0.979, 1.032] cold and 1.006 [0.984, 1.043] warm. Neither resolves the faster command. An SKV compilation immediately before use can itself populate the cache, so the cold SKV result describes a previously built file.

## From 10,000 to one million zones

**For this native task, use direct Skarve first.** On the local four-CPU host it processed the million-zone file in a median 4.68 seconds, about 214,000 zones per second including input, mean, minimum, maximum, ID and CSV output. Parallel exactextract with the smaller cell budget took 24.22 seconds. The median paired time ratio was **4.678 [3.710, 5.424]** in the external / direct direction. The ratio of separate medians is different. These are pointwise intervals from 13 rounds on a [published synthetic workload](../many-zones/compare.py). It has been used in development. It is outside the independent holdout.

The GeoTIFF holds 100 million Float32 heights in 512² Deflate tiles. A small lake is NoData. Each polygon has nine vertices and a radius up to 3.5 pixels. The two batches use the same generator and grid. The [full reference](million_oracle.py) checks every output. There are 26 empty zones at 10,000 and 2,751 at one million, all counted in throughput. Independent GEOS checks covered [1,500](data/scale/small.json) and [1,790](data/scale/million.json) selected zones. Each command had four logical CPUs. GDAL's block cache allowance was 512 MiB. The smaller parallel configuration sets exactextract's `--max-cells` to 1 million instead of 30 million.

| Command | 10,000 elapsed s | Peak MiB | One million elapsed s | CPU seconds at one million | Peak MiB | Gate at one million |
|---|---:|---:|---:|---:|---:|---|
| Direct Skarve | 0.376 | 40 | 4.681 | 13.24 | 412 | Pass |
| Existing SKV | 0.519 | 17 | 5.508 | 15.42 | 376 | Pass |
| exactextract feature | 1.880 | 456 | 28.891 | 28.52 | 456 | Pass |
| exactextract raster | 1.117 | 547 | 34.021 | 36.45 | 2,050 | Pass |
| exactextract parallel | 1.204 | 755 | 26.565 | 50.77 | 2,599 | Pass |
| exactextract parallel, smaller blocks | 2.075 | 609 | 24.225 | 54.20 | 2,163 | Pass |
| GDAL feature | 1.819 | 454 | 28.312 | 27.79 | 454 | Four minima outside gate |
| GDAL raster | 1.250 | 574 | 26.177 | 28.96 | 1,469 | Four minima outside gate |

[The local records](data/rc/measured/million-63efb72) supply median elapsed and CPU times and the largest process high-water mark over measured commands. Warm-ups are separate. Both GDAL clocks at one million are shown for inspection only. The [independent replay](AUDIT.md#four-lost-minima-among-a-million-zones) matched all original tables and accounted for exactly the four failures in three million fields. Both strategies passed at 10,000. The largest scaled error from direct Skarve at one million was 1.50 × 10⁻¹⁴. Its measured runtimes ranged from 4.09 to 9.89 seconds.

At 10,000 zones exactextract raster was the fastest eligible external command. Its time / direct Skarve was 2.922 [2.467, 3.070]. Direct / SKV was 0.757 [0.570, 0.906] at 10,000 and 0.927 [0.801, 1.036] at one million. The 7.87 s median build would pay back against the fastest eligible external command on batch 14 at 10,000 or the first batch at one million. **Neither size gives a finite modeled crossover against direct Skarve.** The extra file occupied 314 MiB. The original needed 239 MiB.

[Two separate untimed replays](data/definitions/io_million.json) reproduced the answer digests of all 224 original commands including warm-ups. At one million, Linux reported 832–872 MB of logical reads for direct Skarve, 930 MB for SKV and 1,237 MB for exactextract parallel with smaller blocks, including the vector and runtime. All three had zero physical read bytes charged to their processes. This tests a warm filesystem. Logical read counts do not measure unique input or capture all memory-mapped access.

**Two fresh public machines.** [The independent repetitions](https://github.com/FlorentCf/skarve/actions/runs/52084436103) repeated all eight commands at both sizes on four CPUs. At one million, the smaller parallel exactextract setting was again the fastest eligible external command. It took 9.138 s against direct Skarve’s 1.987 s on AMD EPYC 9V45 and 9.921 s against 2.352 s on Intel Xeon 6975P-C. Paired external / direct ratios were 4.635 [4.588, 4.699] and 4.235 [4.188, 4.251]. Peak RSS was 2,179 / 2,176 MiB for that parallel method against 409 / 410 MiB for direct Skarve. For 10,000 zones the ordinary parallel exactextract command led the eligible external settings on both hosts at 530 / 563 ms. Its ratios against direct Skarve were 2.635 [2.620, 2.688] and 2.363 [2.343, 2.371].

The AMD million-zone comparison illustrates why a single payback number can mislead. The SKV median was 1.977 s, just below the direct median. Charging 4.42 s for preparation implies a crossover at **424 batches**. Yet direct / SKV within the same rounds was 0.992 [0.982, 1.007]. On Intel, SKV took 2.388 s and the ratio was 0.985 [0.978, 0.989], with no modeled crossover. There is little reason here to build an SKV to replace direct Skarve.

All 84 million-zone GDAL outputs across the three machines and both traversals, including warm-ups, matched the exact numerical digest of the local replay with the four missing minima. The [complete call table](data/export/scale_calls.csv.gz) keeps those 84 attempts alongside 588 passes. These results do not establish the same throughput on larger zones, different file layouts or geometries with many more vertices.

## What the established Belgian suite can show

**The original workloads flatter Skarve.** In [four public jobs](https://github.com/FlorentCf/skarve/actions/runs/52048207364), the baseline direct setting had a lower median than every eligible rival in 45 of 49 comparisons on the compute clock and 46 of 49 with startup included. All four compute exceptions involved network access. Picking the lower direct median after seeing the HTTP results yields 49 of 49 on both clocks. Its individual 95% intervals all cleared 1.05. That last count describes retrospective selection. It would overstate default performance.

There were 44 workloads. All had a single-CPU block and six added a four-CPU block. One quartile request had no eligible external peer. Of the 49 other blocks, 12 had just one eligible rival setting, including all six four-CPU comparisons against GDAL. These inputs were already familiar during optimization. The [established agreement checks](../sota/RUNNER_CHANGES.md) include cross-checks against exactextract. They are weaker than the independent holdout references.

The [review](data/actions/52056694846.json) verified 297 settings × 13 measured calls and 262 warm-ups, or [4,123 calls](data/export/belgian_calls.csv.gz). Each call supplies two clocks. There were 232 eligible settings, 61 using a different definition, two timeouts and two other exclusions. On two sum workloads terra exceeded 90 seconds in each attempt. The quartile check rejected exactextract's interpolation and GDAL lacked the equivalent request. Standard summaries for both remained eligible in their own comparisons.

These are one-CPU compute medians in milliseconds for sum, count, mean, minimum and maximum. The paired ratios use the named rival divided by direct Skarve, with pointwise 95% intervals. The WorldCover codes test numerical agreement. Interpret land cover with class proportions or a dominant class. The Belgian hexagons are generated polygons, distinct from the 2,048 H3 cells in the holdout.

| Request | Direct | SKV | Lowest rival median | Rival ms | Paired ratio [95%] |
|---|---:|---:|---|---:|---|
| WorldCover, highest-vertex municipality | 23.74 | 29.59 | GDAL feature | 396.93 | 16.66 [16.58, 16.76] |
| WorldCover, 48 km | 50.97 | 24.37 | GDAL feature | 2,219.47 | 43.24 [42.75, 44.23] |
| WorldCover, 1,000 hexagons | 408.12 | 575.13 | GDAL feature | 3,795.51 | 9.30 [9.22, 9.35] |
| DEM, 12 km | 8.85 | 4.27 | GDAL feature | 36.68 | 4.16 [4.11, 4.19] |
| DEM, 35 km after verified page-cache eviction | 67.77 | 35.22 | GDAL feature | 281.02 | 4.14 [4.11, 4.18] |
| DEM, 545 municipal areas in extent | 532.59 | 583.66 | GDAL raster | 1,480.67 | 2.78 [2.76, 2.79] |
| WorldPop, 25 successive requests on 20 bands | 675.58 | 424.85 | GDAL feature | 974.99 | 1.44 [1.44, 1.45] |
| WorldPop, 20 bands, 1,000 hexagons | 596.90 | 561.50 | exactextract raster | 1,777.90 | 2.98 [2.94, 3.00] |
| WorldPop, 20 bands, 589 municipal areas | 1,126.88 | 1,058.21 | exactextract raster | 2,931.04 | 2.60 [2.58, 2.61] |

**The clock changes the scale of the advantage.** For the 48 km WorldCover polygon, total process medians were 101.88 and 2,314.21 ms for direct Skarve and GDAL feature, a paired ratio of 22.70 [22.31, 23.26]. On the 35 km DEM after cache eviction, they were 336.28 and 545.02 ms, a ratio of 1.63 [1.60, 1.78]. Both differences persist including startup.

**An index does not always help.** On four CPUs the WorldCover hexagons took 182.66 ms direct and 258.58 on SKV, with GDAL at 3,432.85. On the four-CPU 20-band administrative block Skarve's two medians were close at 509.95 and 506.84. Neither result pays for compilation. See [every Belgian block](tables/BELGIUM.md), [fixed and selected settings](data/export/belgium.csv) and [Horizon population planning](HORIZON.md) for additional readers and layouts.

### Matched local files on separate public machines

Two [fresh jobs](data/actions/52059733106.json) timed eight Belgian workloads with the new readers on each machine, with 13 paired repetitions. [The independent replay](data/actions/52063423417.json) covers all 4,032 calls including warm-ups. Host A was an [AMD EPYC 9V74](https://github.com/FlorentCf/skarve/actions/runs/52059733106/job/160969771999) and B an [Intel Xeon 6975P-C](https://github.com/FlorentCf/skarve/actions/runs/52059733106/job/160969772260). Each cell below shows **A / B** medians in ms on four CPUs. Compare within each host. WorldCover requests use fractional count and the two extrema of the codes. Elevation requests use all five statistics. [Inputs and geometries](terrain.py) · [All CPUs and intervals](tables/REPLICAS.md)

| Request | Direct | SKV | Lowest eligible external median |
|---|---:|---:|---:|
| WorldCover 3 km | 4.42 / 4.09 | 3.38 / 3.22 | Terrio 9.61 / 9.80 |
| WorldCover 10 km | 6.93 / 6.49 | 6.11 / 5.80 | Terrio 62.06 / 63.01 |
| WorldCover 48 km | 24.85 / 24.89 | 66.39 / 57.28 | Terrio 1,282 / 1,333 |
| 1,000 WorldCover H3 cells | 21.33 / 19.38 | 23.12 / 21.19 | Terrio 93.26 / 88.02 |
| DEM 2 km | 3.13 / 2.91 | 2.94 / 2.84 | Terrio 3.80 / 3.36 |
| DEM 12 km | 11.71 / 10.25 | 10.97 / 9.74 | Terrio 13.35 / 11.79 |
| DEM 35 km | 21.72 / 20.72 | 23.81 / 21.63 | Terrio 66.83 / 63.39 |
| 100 squares of side 18 m on 30 m DEM | 9.96 / 8.93 | 9.34 / 8.34 | Terrio 7.79 / 6.62 |

* On the 48 km request, Terrio divided by direct was 51.52 [50.59, 52.37] and 53.60 [53.15, 54.44]. This is a narrow result on a particular compressed categorical raster. The direct workers read 9.70 MB logically and both reported zero median physical bytes. Direct CPU time was 89–90 ms and peak RSS 72–76 MiB, against about 1.4–1.5 s of CPU and 1,538–1,571 MiB for Terrio. A warm count and range on this raster says little about a population sum or a cold object fetch.
* The [single Cogzilla call](AUDIT.md#a-native-resolution-request-that-changes-the-grid) missed the full resolution on that extent in both budgets and jobs. All 56 recorded attempts, including the four warm-ups, failed. A [partitioned version](cogzilla_parts.py) instead processed 15 pixel-aligned pieces serially and merged the answers on the clock. It passed. At four CPUs it took 13.25 and 16.47 s. These times describe this workaround. A fused implementation or scheduling the pieces concurrently would be another experiment.
* **Terrio led on 100 subpixel squares at four CPUs.** Its paired ratios relative to direct were 0.785 [0.721, 0.836] and 0.742 [0.731, 0.808]. Against SKV they were 0.825 [0.789, 0.895] and 0.811 [0.763, 0.873]. Both one-CPU jobs instead had lower Skarve medians. Changing the resource budget can change the choice.
* **Leave these files alone for short sessions.** At four CPUs, SKV never caught direct on the largest circle of either dataset or on the H3 batch. On the other requests the model needed 2,416–18,839 uses to beat direct, with small differences in per-call medians. The tiny squares never recovered setup against Terrio. These cost estimates concern the specific layout in this experiment.

## Remote requests

A metered server counts requests and response bodies for the same object and imposes a specified delay per GET and HEAD. A live HTTPS run includes actual network and service behavior and lacks server-side counters. Neither measures a bandwidth or cloud-billing schedule. Worker CPU time excludes a separate server process.

**Belgian study, one CPU.** The 20-band request with 35 ms of delay per request took 1,851 ms under the baseline HTTP settings, 392 ms tuned and 889 ms with GDAL feature. The tuned path issued 42 requests versus 48 baseline. It moved 16.61 MB against 16.59 MB. Concurrency mattered more here than saving bytes. With almost the same transfer as tuned Skarve, GDAL took 2.268 [2.262, 2.275] times as long. Among existing SKVs the row-group file took 254 ms and seven requests versus 578 ms and 83 requests for the band layout. With zero added delay the band layout led 64.1 to 77.7 ms. On the 35 km DEM the SKV moved just 2.45 MB, yet took 772 ms over 77 requests versus 242 ms, 15.38 MB and 13 requests direct tuned.

Include process startup even when no network delay is added. In the 20-band case the GDAL feature compute median was 116 ms against 159 for baseline Skarve. Process medians were 246 versus 225 ms. The paired GDAL-to-Skarve ratio changed from 0.729 [0.717, 0.738] to 1.096 [1.086, 1.115].

For live WorldCover, baseline Skarve took 3,489 ms, exactextract feature 1,573 ms and tuned Skarve 1,146 ms. On the live elevation tile, baseline Skarve took 2,198 ms and exactextract feature 1,779 ms. The tuned path took 1,531 ms. The paired exactextract-to-tuned ratio was 1.172 [1.134, 1.225]. The [established suite](tables/BELGIUM.md) did not include Terrio or Cogzilla.

**Two fresh public runners, one CPU, real S3.** A separate [HTTPS study](https://github.com/FlorentCf/skarve/actions/runs/52063399169) includes both of those missing competitors. It reuses the 128-vertex circles and original geographic WorldCover and GLO-30 tiles. Each call opens a GeoPackage and the remote source, producing the same five ordinary statistics. It uses Skarve's table interface. The established Belgian study above uses its single-zone `carve` interface and a different worker. Both the machine and access path changed, so the gap cannot be attributed to either alone. [Measured pairs](tables/TRANSPORT.md) · [Request options](live_call.py) · [Receipt](data/actions/52063399169.json)

| Tile and host CPU | Skarve baseline | Tuned | Terrio | Next fastest other reader | Paired Terrio / baseline |
|---|---:|---:|---:|---|---:|
| WorldCover, Antwerp 10 km, EPYC 9V45 | 1,378 | 1,448 | 1,472 | exactextract feature 1,901 | 1.038 [0.997, 1.102] |
| WorldCover, EPYC 7763 | 1,154 | 1,176 | 1,192 | GDAL feature 1,580 | 1.028 [0.965, 1.128] |
| DEM, Namur 12 km, EPYC 9V45 | 1,458 | 1,564 | 1,430 | exactextract feature 1,790 | 0.995 [0.935, 1.012] |
| DEM, EPYC 7763 | 1,307 | 1,261 | 1,136 | exactextract feature 1,412 | 0.880 [0.833, 0.955] |

These are query milliseconds after import, with exploratory pointwise intervals on paired ratios. Both WorldCover intervals span one. Terrio had a lower DEM median on both runners. Its advantage against **tuned** Skarve on the DEM was clearer, with ratios 0.930 [0.899, 0.962] and 0.906 [0.881, 0.929]. Across both tiles, baseline Skarve peaked at 68–76 MiB across the four blocks versus 112–136 MiB for Terrio. The 416 measured calls and 32 warm-ups all returned valid answers. No result here establishes the lowest S3 bill. Object versions and lengths were checked around the trials, with no server access logs or metering of traffic to these public buckets.

**Including startup and exit.** Replaying [the clocks](tables/CLOCKS.md) from [the same 448 calls](data/export/live_calls.csv.gz) preserved the direction of all 52 median paired ratios. Terrio / baseline Skarve on the DEM was 0.981 [0.926, 0.999] and 0.876 [0.832, 0.944] across the two hosts. The first interval only just excludes one. The corresponding WorldCover ratios were 1.025 [0.985, 1.085] and 1.014 [0.954, 1.105]. There is no basis for declaring equivalence.

### Matched remote population query

On the [same public EPYC 7763 worker](https://github.com/FlorentCf/skarve/actions/runs/52088119569), **Terrio gave the fastest median answer in all four conditions**, including process overhead. Each method calculated the same 30 km sum with four CPUs. All 560 calls passed, including warm-ups. Each call started a new client process and read a GeoPackage and a remote raster. [The workload](holdout.json) uses an 8,868,602-byte COG, with a separate already-built SKV alternative. The loopback server charged each request 0 or 20 ms, with no TLS or bandwidth cap. These are medians in ms on the query clock after imports. The last columns count median HEAD plus GET requests and served body bytes at 20 ms. D and T are the baseline and fixed tuning from the [worker](worker.py) and [launcher](run.py).

| Reader | 0 ms D | 0 ms T | 20 ms D | 20 ms T | Requests D → T | Bytes D → T |
|---|---:|---:|---:|---:|---:|---:|
| Skarve direct | 92.79 | 92.87 | 154.08 | 152.80 | 6 → 6 | 982,492 → 949,724 |
| Skarve SKV | 94.44 | 95.92 | 175.56 | 174.75 | 7 → 7 | 954,089 → 954,089 |
| Terrio | 16.24 | 16.26 | 76.54 | 75.97 | 5 → 5 | 1,327,104 → 1,097,728 |
| Cogzilla | 50.79 | 52.26 | 91.91 | 90.48 | 5 → 5 | 1,339,573 → 1,339,573 |
| exactextract feature | 34.36 | 29.50 | 296.40 | 89.08 | 16 → 6 | 1,224,933 → 1,241,269 |
| exactextract raster | 88.84 | 55.88 | 352.53 | 114.63 | 13 → 3 | 8,868,602 → 8,900,192 |
| GDAL feature | 40.21 | 35.19 | 303.22 | 94.98 | 16 → 6 | 1,224,933 → 1,241,269 |
| GDAL raster | 122.26 | 105.38 | 387.75 | 184.81 | 13 → 4 | 8,868,602 → 17,767,616 |
| exactextractr | 111.07 | 109.54 | 415.54 | 169.01 | 18 → 6 | 1,224,933 → 1,241,269 |
| terra, current grid adapter | 365.23 | 383.69 | 802.71 | 565.01 | 21 → 9 | 1,622,016 → 1,835,008 |

**Request count alone fails to predict elapsed time.** At zero added delay, direct Skarve used 93.3 ms of CPU versus 26.8 for Terrio. The paired Terrio / direct ratio was 0.176 [0.169, 0.181]. At 20 ms it was 0.499 [0.492, 0.502]. Terrio transferred more bytes in both cases. The tuned GDAL raster traversal sent just four requests at 20 ms and received slightly more than twice the object's size. The [full request records](data/rc/public/http) distinguish request and byte budgets.

**A conclusion about GDAL depends on settings and clock.** When the producer guarantees a self-contained GeoTIFF, disabling sibling discovery, allowing multirange reads and selecting 32 KiB initial ranges can change the decision. At 20 ms the paired exactextract feature / direct ratio went from 1.925 [1.915, 1.940] to 0.584 [0.582, 0.589]. GDAL feature went from 1.968 [1.957, 1.988] to 0.622 [0.616, 0.626]. Those are two separate blocks of 13 pairs. With process start and table delivery included, tuned Skarve took 223.58 ms, exactextract feature 240.47, GDAL feature 239.42 and Terrio 118.92. A service that keeps the client library loaded should measure that lifetime explicitly. [Both clocks](tables/CLOCKS.md) · [Every profile](tables/TRANSPORT.md).

#### How much of the first call precedes any request?

On a [separate Xeon worker](https://github.com/FlorentCf/skarve/actions/runs/52094294801) we instrumented the server's first request before its artificial delay and bracketed the same direct query in each client. Every call reopened the files. Three consecutive opens shared a process, with either the default policy or `SKARVE_HTTP_SHARED_POOL=0`. There were 13 measured process pairs per delay plus warm-ups. Columns are medians in ms for opens 1 → 2 → 3. The last two columns include a small amount of wrapper work. Do not expect sums of medians to equal individual query times.

| Delay | Client | Query | Before first request | Remaining work |
|---|---|---|---|---|
| 0 | Default | 58.34 → 6.96 → 6.78 | 50.67 → 0.97 → 0.88 | 7.72 → 6.15 → 6.06 |
| 0 | New | 58.41 → 9.75 → 9.62 | 50.76 → 2.97 → 2.82 | 7.91 → 6.99 → 6.88 |
| 20 | Default | 119.08 → 68.18 → 68.02 | 51.02 → 1.14 → 1.11 | 68.44 → 67.13 → 67.14 |
| 20 | New | 119.48 → 70.86 → 70.73 | 50.99 → 3.19 → 3.15 | 68.77 → 67.84 → 67.77 |

All 168 calls produced the same answer digest, one HEAD, five GETs and 982,492 body bytes. The paired new / default time ratio for open 2 was 1.396 [1.372, 1.423] at zero delay and 1.040 [1.036, 1.045] at 20 ms. Removing pooling leaves the large first-use cost intact. This places most of the excess before the server sees any request, without identifying a specific library routine. [First-request clocks](data/export/first_request.csv) · [Paired policy results](data/export/client_pool_pairs.csv).

#### What if the process reads the same URL three times?

**Terrio had the lowest total medians for three queries and for the whole process in all four conditions.** One opening could give a different answer to the performance question. With zero added delay and baseline settings, the direct Skarve query took 86.0 → 9.1 → 8.8 ms and Terrio took 16.6 → 10.7 → 10.9 ms. The third-open Terrio / direct ratio was 1.218 [1.202, 1.247] while the three-query total ratio was 0.365 [0.358, 0.373]. Including process startup, delivery and shutdown it was 0.462 [0.458, 0.467].

The [separate study](https://github.com/FlorentCf/skarve/actions/runs/52097519325) used the same paths, settings and question as the fresh-client test. Each round launched ten workers in randomized order on one Xeon Platinum 8573C. Each worker ran three queries on the same immutable URL. These could share caches and client state. All 560 sessions passed with a single answer digest per setting, including warm-ups. Each position has 13 measured process pairs. Totals are medians of session totals. The three opens in one process are dependent.

| Tuned, 20 ms delay | Open 1 ms | Open 2 ms | Open 3 ms | All three ms | Process ms | Requests | Body bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| Skarve direct | 146.38 | 69.91 | 69.95 | 286.46 | 356.31 | 18 | 2,849,172 |
| Existing SKV | 168.78 | 91.64 | 91.28 | 351.80 | 421.60 | 21 | 2,862,267 |
| exactextract feature | 89.55 | 38.77 | 37.28 | 165.80 | 313.93 | 14 | 3,658,271 |
| GDAL feature | 95.51 | 38.66 | 35.53 | 169.87 | 312.00 | 14 | 3,658,271 |
| Terrio | 76.34 | 10.92 | 10.93 | 98.20 | 141.02 | 5 | 1,097,728 |
| Cogzilla | 95.44 | 81.63 | 79.08 | 256.02 | 765.24 | 15 | 4,018,719 |

* At 20 ms delay the tuned three-query ratios to direct were 0.341 [0.340, 0.345] for Terrio, 0.578 [0.570, 0.581] for exactextract feature and 0.591 [0.587, 0.598] for GDAL feature. The latter two also retained a lead on the process clock at 0.879 [0.865, 0.883] and 0.873 [0.869, 0.883]. Cogzilla’s query total was lower at 0.895 [0.881, 0.905] but the process took 2.140 [2.133, 2.157] times as long.
* Each additional direct Skarve open sent six requests. Terrio and the planar terra path sent **zero** on both later opens of every measured session. The raster traversals of exactextract and GDAL also sent none in the baseline. Under tuning, their later opens transferred one and two complete object lengths respectively. That trade-off matters under an egress budget. The test says nothing about whether a reader detects changes to the object.
* A [startup control](data/export/startup.csv) on the same worker measured time to first request after imports and callback setup at zero delay. With no preparation the median was 65.83 ms. Constructing and closing an engine cost 0.61 ms and left 65.06 ms. Running a complete local query first cost 68.32 ms and left 4.18 ms. All 42 controls passed. This shows a substantial cost shared with local reads.

[All ten settings and four conditions](data/export/reopens.csv) · [Paired process, session and individual query times](data/export/reopen_pairs.csv) · [Original observations](data/rc/public/reopens).

## Zarr stores, Xarray and Dask

The [conversion](zarr_store.py) preserves the native Djibouti grid, sample values and missing data. It writes Zstandard level 3 and 128 × 128 chunks. The third layout packs chunks into 512 × 512 shards. All readers for a given layout start with that same verified store. For someone starting with a TIFF, [three fresh conversions](data/rc/build/build-zarr) per layout include opening, reading, encoding, coordinates and consolidated metadata. Separate verification checks every value through both consolidated and ordinary metadata. Upload and durability costs depend on deployment.

| Layout | Files | Total bytes | Local conversion | 3 km | 30 km | Road batch |
|---|---:|---:|---:|---:|---:|---:|
| v2 | 211 | 8,862,477 | 327.95 | 4.25 / 4.92 | 6.93 / 12.80 | 16.39 / 35.12 |
| v3 | 206 | 8,866,391 | 386.62 | 4.70 / 4.50 | 8.99 / 16.71 | 17.42 / 37.32 |
| v3 sharded | 24 | 8,872,223 | 224.08 | 3.81 / 5.61 | 11.19 / 18.51 | 14.64 / 34.14 |

All times are local milliseconds on four CPUs. Query columns give native Skarve / lowest external median for that fixed store. Each layout is a separate trial series. The [full table](tables/TRANSPORT.md) includes all 12 settings per case and the [paired ratios](data/export/pairs.csv) retain each alternative separately. All 120 local settings passed, including the extra store batch on the sharded layout.

* **Small radius.** Terrio had the lowest external median across all three. Its paired ratios relative to Skarve were 0.912 [0.665, 1.291], 0.970 [0.851, 1.368] and 1.442 [1.192, 2.084]. The first two intervals span parity. In the first row the ordering even changes between marginal medians and the paired ratio.
* **Larger radius.** Terrio was the closest external reader on both unsharded stores, with paired ratios 1.879 [1.441, 1.973] and 1.869 [1.437, 2.330]. On the sharded store exactextract feature was closest at 1.654 [1.357, 2.690]. The store batch on that layout took 31.54 ms for Skarve and 49.52 for Terrio, ratio 1.452 [1.312, 2.010].
* **Array stacks.** On the sharded store at 30 km, opening consolidated Xarray and reducing with Skarve took 44.40 ms, or 61.87 with threaded Dask chunks. The same inputs through exactextract feature took 73.03 and 84.66 ms. Process peaks were about 218–222 MiB with the two Skarve array paths and 42 MiB on its native path. These file-to-results timings include the array and coordinate machinery. A program that already holds an array has a different starting point. The Dask worker budget was four threads on one host.

### The HTTP result depends on the store layout

A [metered loopback server](access.py) added 20 ms per request, including requests that could run concurrently. Four CPUs were available to every client. Each call includes opening the store. The table shows medians for Skarve / Terrio, then Terrio time divided by Skarve time with a pointwise interval. Traffic counts include all HTTP methods. Bytes are response bodies.

| Layout and policy | Radius | ms | Requests | Bytes | Paired ratio |
|---|---:|---:|---:|---:|---:|
| v2 tuned | 3 km | 171.49 / 74.44 | 7 / 6 | 67,837 / 67,837 | 0.422 [0.404, 0.447] |
| v2 tuned | 30 km | 247.31 / 1,347.93 | 37 / 46 | 715,802 / 888,235 | 5.622 [4.808, 6.492] |
| v3 tuned | 3 km | 207.25 / 77.90 | 7 / 6 | 70,436 / 70,436 | 0.380 [0.333, 0.412] |
| v3 tuned | 30 km | 260.19 / 1,385.14 | 37 / 46 | 718,401 / 890,834 | 5.326 [4.405, 6.158] |
| v3 sharded tuned | 3 km | 201.52 / 95.25 | 8 / 7 | 71,341 / 71,341 | 0.487 [0.408, 0.512] |
| v3 sharded tuned | 30 km | 202.84 / 152.62 | 17 / 21 | 720,346 / 893,039 | 0.746 [0.739, 0.789] |
| v3 sharded default | 3 km | 196.58 / 95.20 | 8 / 7 | 71,341 / 71,341 | 0.491 [0.458, 0.524] |
| v3 sharded default | 30 km | 207.52 / 148.36 | 17 / 21 | 720,346 / 893,039 | 0.722 [0.689, 0.810] |

In the two unsharded 30 km rows, **exactextract feature** was the faster external choice at 491.56 and 471.94 ms. Its ratios against Skarve were 2.019 [1.774, 2.133] and 1.863 [1.633, 1.936]. The much larger pairwise lead against Terrio would overstate the lead over the field. Terrio had the lowest external median in the other six rows. All 96 HTTP settings passed.

The [tuned Skarve reader](https://github.com/FlorentCf/skarve/blob/58cb5f603f25425b349784958c4b6770c14adb23/benchmarks/competitive/worker.py#L61-L78) requested a fused open, concurrency eight, a 16 MiB cache, a 32 KiB gap and an 8 MiB range ceiling. On the sharded 30 km default, Skarve used fewer bytes and requests yet took longer and consumed 105 ms of CPU versus Terrio's 37. Concurrency, opening and decode costs all matter. The server models latency only. It cannot predict authenticated object storage.

The release also changed remote reads in other APIs. In a separate [full-extent check](data/definitions/shard_access_release.json), single-geometry `carve` dropped from [68 GETs](data/definitions/shard_access.json) to eight with the same result and payload. The table API used nine. [Window and batch traces](ARCHITECTURE.md) show how coalescing can buy fewer requests with extra bytes. The paired trials above use the table API.

**A worker per job changes the array comparison.** On [the same HTTP attempts](tables/CLOCKS.md), all 72 comparisons targeting native Skarve kept the direction of the paired median when including launch through exit. For Skarve through Xarray or Dask, 39 of 160 changed sides. In 32 cases the query ratio favored Skarve and the process ratio favored the alternative. Eighteen had pointwise intervals entirely on opposite sides of one. In seven cases the direction changed the other way. For example, at 30 km on v2, Xarray with Skarve took 602 ms vs Terrio's 1,348 ms inside the worker, a ratio of 2.373 [1.926, 2.564]. Across the full worker lifetime the medians were 1,882 vs 1,431 ms and the ratio was 0.748 [0.642, 0.883]. Native Skarve's process median here was 360 ms. This compares the specified stacks and includes imports and shutdown. It does not isolate a language penalty.

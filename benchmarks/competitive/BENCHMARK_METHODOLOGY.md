# Protocol for the independent Skarve comparison

The question is how quickly a user can get **the same numerical answer**, and at what cost. A direct, full-resolution fractional calculation is the main comparison. Indexes, binary masks, approximate weights, stored labels, GPU services and distributed systems answer useful, different questions.

## Registration

This protocol and the accompanying [machine-readable registration](registration.json), [source digests](sources.json), [holdout manifest](holdout.json) and [input builder](prepare.py) precede performance inspection on these cases. Record any deviation in the results. Keep the original registration visible. No engine changes belong in this study. Give every candidate a commit, a binary digest and a build description. Record a revised candidate as a new series, even on the same host.

The holdout consists of data, zone coordinates and workload combinations selected independently of the Belgian suite and the earlier Skarve optimization examples. Several inputs come from other engines' published examples. They may be familiar to their authors. A subsequent run on revised software is a replication on locked inputs. It does not create another unseen holdout. The long-standing Belgian suite, the published many-zone generator and numerical probes are separate evidence.

## Primary experiment

Nine workloads use the same local GeoPackage polygons and GeoTIFF pixels for each engine. Measure the public call from file paths to materialized numeric output in an already running process. Include opening inputs, decoding, processing all requested statistics and producing an ordinary per-zone table. Include required conversions in this time. Exclude importing packages, computing reference answers, validation, allocation of the harness and printing logs. No engine may keep an open data handle between these calls. Ordinary process and operating system caches may remain warm. This is a practical latency measure, inclusive of input handling. No claim about cold disks follows from it.

| ID | Input | Request |
|---|---|---|
| three, thirty | WorldPop, Djibouti | Population within 3 and 30 km, one polygon per call |
| retail | Same grid | Sum for each of 256 overlapping store catchments |
| hex | Same grid | Sums for 2,048 actual H3 cells at resolution 7 |
| drive | Same grid | Sums for 12 irregular, overlapping road catchments |
| admin | WorldPop, Rwanda, 1 km | 416 reporting areas in one national batch |
| coast | EU DEM excerpt | Sum, coverage count, mean, minimum and maximum on six coastal districts |
| landsat | Four original satellite bands | The same five statistics for each band, one irregular polygon |
| boxes | Night lights, Rwanda | Sums for 4,096 disjoint rectangles |

Test each at one and four logical CPUs. Restrict processes to the same CPUs on a given host. Cap thread pools and record their settings. A higher thread limit can help decoding alone. It does not guarantee a parallel reducer. Single-threaded implementations also get the same budget. Never add, divide or compare raw latencies across hosts. A run with a different affinity or build has its own identity.

Test direct Skarve and a compiled SKV against both exactextract Python strategies, both GDAL fractional traversal strategies, exactextractr, terra exact, Terrio fractional and Cogzilla exact with no resolution reduction. Also compare SKV against direct Skarve. Keep both traversals visible, even for apparently easy cases. Record the fastest eligible competing median for orientation. Preselect no winner after observing timings. A claim of beating **all tested rivals** requires evidence against every eligible, completed rival. List exclusions beside the claim. A loss to just one eligible setting is evidence against an unqualified speed claim.

All engines read the same values. No overviews, unreported simplification, reprojection of raster samples, substitute sample density or automatically decimated read qualifies. Use the same input polygon, same order of bands and same area convention. Document any API with different output work. Use ordinary recommended release builds and stable packages available for the test platform. Distinguish package defaults from explicitly requested full-resolution semantics and tuning. Run processes sequentially during timed work. A separate fresh process serves each engine, workload, budget and stage. Interleave queries by randomized complete blocks with a published deterministic seed. Record order, paired round index, host, attempts and failures. Give each engine one untimed warm-up in randomized order before the measured rounds.

## Statistical decision

Let a pair be the competing time divided by the target time on the same machine and round. A ratio above one favors the target. Report the **median paired ratio** as well as both time medians. A ratio of marginal medians can differ. The unit of observation for a sequence or batch is the complete call sequence or batch. Its polygons do not create independent repetitions.

For positive paired measurements, sort the ratios. For each integer k from 1 through half the sample size, compute twice the probability that a fair binomial count with n trials is below k. Choose the largest k whose probability is at most the allowed error rate. The interval runs from the kth smallest to kth largest observation. If no such k exists, the verdict is inconclusive. This distribution-free, two-sided sign interval assumes independent, representative pairs with a common median. Shared runners, changing CPU frequency and cache carryover can violate those assumptions. Interleaving reduces temporal drift. It cannot establish independent hardware replication.

* Use 21 complete pairs in stage one. Show pointwise 95% intervals and a simultaneous interval for decisions. The family has 9 workloads × 2 CPU budgets × (8 rivals × 2 paths + 1 direct-versus-index comparison) = 306 slots. Allocate 0.025 family error to each of two stages, then divide by 306 within a stage. Bonferroni protects against choosing the best-looking configuration and does not require independent engines.
* A supported material win requires the **entire simultaneous interval** above 1.05. A loss requires it below 1/1.05. Containment in [1/1.05, 1.05] establishes practical equivalence. Any other complete result is inconclusive. No rounded value decides the verdict.
* For unresolved four-CPU pairs on three, thirty or retail with a point estimate from 0.8 through 1.25, schedule a fresh block of 31 pairs with the same roster. Retain the first stage. Only this independent second sample can resolve a triggered case. Show both series and flag conflicts. No pooling, optional stopping after a favorable round or reversal of established results. Both stages together spend at most 0.05 family error.
* Retain missing, incorrect, timeout and unsupported cases. A failed trial prevents that entire paired comparison from receiving a verdict. A missing rival remains unknown. Never count a dropped trial as a faster query.

Secondary experiments use 13 randomized pairs, with descriptive pointwise 95% intervals. They help locate trade-offs. They are outside the simultaneous family. The standard Belgian runs and previous reports keep their own repetition counts and protocols. They cannot be combined with these pairs.

## Numerical eligibility

The target weight of a pixel is its polygon overlap in the native two-dimensional raster plane, divided by its area. Coverage count is the sum of those weights over valid samples. Sum and mean use those weights. Extrema include each value with **positive** overlap. A boundary touch contributes nothing. NoData and masked pixels make no contribution. A declared finite sentinel and an additional undeclared NaN are a separate policy test. An interpolated quantile is distinct from the first value reaching the requested cumulative mass. A quartile discrepancy concerns the rank operation alone.

Use independent double-precision GEOS polygon intersections and accurate summation. Include partial pixels, holes, disconnected parts, empty support and masks. Cross-check the geometric oracle using analytic areas and small exhaustive cases. Keep an ambiguity unresolved if the oracle cannot distinguish positive area from roundoff. Check zone IDs or the documented row order, dimensions, band mapping, missingness and finite numbers before considering time. Empty support may encode its sum as null or zero. Defined extrema must match. Otherwise the common bound for each reported value is 1e-5 × max(1, |reference|). Publish errors and a tighter sensitivity check. The separate historical gates retain their own thresholds. Being within tolerance does not prove a calculation is exact. Establish inclusion semantics by examining the algorithm and adversarial examples too.

Validate each method on its own actual inputs. Reject partial output. Never treat a solver's agreement with itself as an independent accuracy pass. Report support for the requested fields individually. Keep center, all-touched, fractional approximations and indexed lookups labeled separately. An engine failing a relevant gate remains visible with the reason. Its unrelated operations remain eligible.

## Other access patterns

Separate default behavior, deliberate tuning, prepared in-memory inputs, fresh-process latency, persistent sessions, CPU scaling, constrained memory, direct local reads and versioned loopback HTTP. Fresh-process time includes interpreter or executable startup and result materialization. Explicitly identify any remaining warm OS caches. Record CPU time, resident high-water mark, throughput, operating-system I/O counters and metered requests and payload bytes where supported. A process high-water mark includes its runtimes and earlier allocations in that worker. Logical reads can count repeated page-cache hits. Zero physical bytes can reflect a warm file cache. Use missing values for unmeasured quantities.

Compile the index separately, reporting the median of three builds and disk bytes. Let B be its build time, I the indexed query time and D the direct alternative. The first integer query count with lower total cost is floor(B / (D − I)) + 1 when D > I. There is no finite crossover when D ≤ I. Use both direct Skarve and the fastest eligible direct rival, identical workload units and the same host. Include total cost as B + nI. Label a crossover computed from medians as a scenario estimate. Ratios alone do not measure preparation cost. Rebuilding for each raster update resets amortization.

The [retrospective sensitivity calculation](payback.py) uses a separate 5% budget across the 180 marginal medians of stage one, counting ineligible slots in the denominator. The third and nineteenth of 21 observations have two-sided miss probability at most 464 / 2²¹ under independent draws with a common median. The union bound is at most 3.99%. Hold eligibility fixed. Bound the minimum eligible time with the minimum lower and minimum upper bounds. Subtract the indexed upper and lower bounds respectively, then transform the resulting saving interval with the strict crossover formula. Also show the range using the smallest and largest observed build prices. No claim is made about future build times. This calculation changes no decisions.

## Geometry and data interpretation

The [input builder](prepare.py) records all parameters. The 3 km and 30 km rings are 128-segment circles in UTM 38N transformed to the population grid. The stores are deterministic, population-weighted proxies. The modeled trips traverse a snapshot of OpenStreetMap road vertices with class-specific speeds, bidirectional travel, a 12-minute cutoff, interpolated partial edges, 120 m corridors and 20 m simplification. They approximate accessibility and omit traffic, one-way and turn rules. Site names are unused. The country batch polygonizes the 416 positive reporting IDs from the Rwanda example. It excludes the background and unlabeled cells. A coarse 2020 population grid overlaid on later boundaries is a software test and should not be used to estimate current demographics.

The 20 observed climate layers are daily noon snapshots. The 4096² × 20 stress raster uses shifted copies of four Landsat bands. Neither is age/sex data. The separate Belgian workflow supplies the observed 20 age/sex layers. Categorical codes are only used for support and range diagnostics. Do not interpret degree-grid fractions as geodesic areas.

Only input recipes, source links, digests and aggregate diagnostics belong in the repository. Source owners' data terms remain in effect. Rebuild inputs locally from the pinned snapshots for permitted uses.

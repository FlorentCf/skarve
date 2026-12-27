# Which zonal statistics engine should I choose?

**Hold Skarve [`63efb72`](CANDIDATE.md).** It passed the numerical gate for every registered workload on both CPU budgets. Two independent tests still found wrong answers in both the direct and indexed paths. Widening a polygon could drop its maximum from 8,192 to 7. A four-way area tie on integer coordinates gave a weighted median of 500 instead of 9. [Evidence and reproducers](AUDIT.md).

**There is no overall speed winner.** The [survey](COMPETITIVE_LANDSCAPE.md) covers 114 tools, components and related approaches. Only comparable planar fractional requests enter the [registered decisions](tables/PRIMARY.md). The eight external configurations represent six projects, with distinct traversal settings counted separately.

| What can we claim? | Finding on this build |
|---|---|
| Fastest exact fractional engine tested? | No. Even the prepared reader lost to GDAL on a national batch. “Exact” identifies the requested inclusion rule. It cannot guarantee exact arithmetic. |
| Fastest without preprocessing? | Direct Skarve beat every eligible registered rival on **2 of 18** workload and CPU combinations. Both used four CPUs, on four-band Landsat and 4,096 disjoint rectangles. Across 144 comparisons there were 60 wins, 15 losses, 49 inconclusive and 20 exclusions. |
| Fastest with preprocessing? | An existing SKV beat every eligible registered rival on **11 of 18**, including all ten population cases. There were 111 wins, one loss, 12 inconclusive and 20 exclusions. Specialized [row sums and fixed weights](SPECIALISTS.md) can be faster. |
| Lowest memory? | In [three 512 MiB tests](COMPETITIVE_RESULTS.md#which-route-fits-a-512-mib-worker), SKV with records peaked at 51–59 MiB, lowest each time. With pandas imported, Terrio used less on two workloads. |
| Where does exactextract win? | Feature traversal beat direct Skarve at 3 and 30 km on both budgets, plus roads on one CPU. Raster traversal beat it at 30 km and on roads with four CPUs. |
| Where do others win? | GDAL raster beat both Skarve paths across 416 areas on one CPU. Terrio and Cogzilla beat direct at 3 km on one CPU. Geographic terra used a different fraction. In a separate planar test with prepared geometry, terra took about 83% of direct Skarve’s time at 3 km. [All disadvantages](LOSSES.md). |
| How competitive are the defaults? | Direct had the lowest unindexed median on 3 of 9 [warm workloads](COMPETITIVE_RESULTS.md#what-a-new-user-sees). Direct had a lower median on all 12 Brussels all-band tests against 256-pixel SKV. Plain 64 helped small circles. Byte prediction at 256 improved [43 of 48 paired medians](tables/BANDS.md) across the later multiband cases. No single new default is established. |
| Which advantages survive delivery? | Direct processed a [million synthetic zones](COMPETITIVE_RESULTS.md#from-10000-to-one-million-zones) through CSV in 4.68 seconds vs 24.22 for parallel exactextract. Terrio led the three fresh Python and R process tests. In [actual sessions](HORIZON.md#do-actual-sessions-repay-a-fresh-build), SKV recovered its cost against direct alternatives, but a sum-only index did so earlier. |
| How confident? | The 306 planned comparisons share a 5% family error budget, with 21 paired rounds and 31 fresh rounds where triggered. No pair established equivalence. On two more public machines all 16 supported losses kept the same margin across pointwise intervals. Follow-ups are exploratory. |
| What wording is defensible? | Name the revision, query, output, budget, readers, clock, file type and preparation cost. Show a counterexample. See the [README, website and announcement drafts](CLAIMS.md). |
| What would mislead? | “World’s fastest,” “always exact,” a fixed speed multiplier, counting unsupported requests as victories, or implying a paid preparation is free. GPU clusters, commercial services and [untested alternatives](COMPETITIVE_LANDSCAPE.md) have no defeat here. |

## Where to start

* **One population lookup on a supplied strip TIFF** — test exactextract feature, GDAL feature and Terrio first.
* **Recurring lookups on a stable raster** — price SKV against a tiled COG and a sum-only index. At four CPUs the modeled SKV crossing against the fastest unindexed alternative was 23 calls at 3 km and nine at 30 km. Workload changes move both. [Horizon planning](HORIZON.md).
* **Changing rasters on a fixed grid** — try reusable geometry weights or Terrio’s incremental reducer. For repeated reads of the same HTTP object check which clients need more network traffic.
* **Large native batches or multiband imagery** — benchmark direct Skarve alongside the best traversal for that data. Keep the two [correctness gates](BACKLOG.md#release-gates) in the acceptance test.

[Detailed results](COMPETITIVE_RESULTS.md) · [Interactive comparison](dashboard.html) · [Registered methodology](BENCHMARK_METHODOLOGY.md) · [Reproduction](REPRODUCE.md)

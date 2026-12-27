# Performance claims and proposed copy

**Draft for review only.** The measurements refer to [`63efb72`](CANDIDATE.md). The [small-overlap reversal](AUDIT.md#a-larger-polygon-can-produce-a-smaller-maximum-in-skarve) and a [balanced-class rank error](AUDIT.md#a-balanced-diamond-changes-the-median-and-majority) affect this build. Resolve both and revalidate the affected results before using this as release copy. Publication and release are separate decisions.

## README proposal

> Skarve computes fractional zonal statistics from rasters and polygons. It can read a source directly or compile a reusable SKV snapshot.
>
> On one four-CPU test of a 30 km population circle in Djibouti, direct Skarve took 117.9 ms at the median. Exactextract feature traversal took 53.5 ms. An existing SKV took 11.2 ms, after a median 343 ms build. That puts estimated payback against exactextract at nine identical calls. For other tasks a direct reader or a geometry-specific plan can be faster.
>
> See the [benchmark report](COMPETITIVE_RESULTS.md) for the frozen revision, comparisons on original files and the cost of preparation. The [dashboard](dashboard.html) lets you compare your workload and CPU budget.

[Check the displayed medians and crossover](tables/PRIMARY.md). Each timed call reopened local files in a warmed process. The comparison used 21 paired rounds with a single circle per call. The adjusted ratio for exactextract feature relative to direct Skarve was 0.447 [0.323, 0.722]. Relative to SKV it was 4.620 [2.986, 7.476]. The crossover is a scenario based on medians. A single observed order, file or host does not establish a general break-even count.

## Website proposal

> **Zonal statistics for one request or a recurring workload**
>
> Start with a GeoTIFF. Reuse an open reader, or price a prepared SKV for repeated queries. In our four-CPU tests on a masked Rwanda night-lights grid, direct Skarve returned 4,096 fractional rectangle sums in a median 86 ms. Terrio, the quickest eligible alternative by median in that registered comparison, took 172 ms. On a countrywide administrative batch with one CPU, GDAL was faster than both Skarve paths.
>
> [Compare results by workload](dashboard.html) · [See the trade-offs](LOSSES.md)

[Evidence](tables/PRIMARY.md) includes the 1,666 empty rectangle results, exact request shape and clock, the 1.819 [1.272, 4.581] adjusted ratio of Terrio to direct on rectangles and both GDAL comparisons. A rectangle-only summed-area implementation and precomputed polygon weights belong to the [specialist comparison](SPECIALISTS.md). They are outside this registered roster.

## Announcement proposal

> We evaluated Skarve’s v0.5.0 release candidate alongside other open-source zonal statistics tools. We tested the same inputs and requested outputs, timed one and four CPU budgets separately, and counted index construction. Results depend on the task. Repeated population queries benefited from SKV, while exactextract, GDAL, Terrio and Cogzilla each beat direct Skarve on at least one registered comparison. Reusing the same polygons can also favor a dedicated weight table.
>
> We found an edge case where a very small widening of a polygon changed which cells contributed, even dropping a previously included maximum. On an evenly divided diamond, the median and the winning class also disagreed with the areas of the four classes. The [audit](AUDIT.md) includes both reproducers. The [report](COMPETITIVE_RESULTS.md) includes unfavorable, unsupported and inconclusive results alongside the gains.

If either issue is fixed later, identify the new object and report its validation separately. The wording above describes the experiment on the frozen object. It makes no claim that a package has shipped.

## What to qualify in the existing materials

The following references are to the [candidate README](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/README.md) and its linked documents. No archived result changes here.

| Wording or implication | What the evidence supports |
|---|---|
| World’s fastest, most useful, or faster than every exact engine | No. There are direct and prepared counterexamples. A [survey](COMPETITIVE_LANDSCAPE.md) cannot time every system, and the study measures no general adoption score. |
| [Million-zone headline](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/README.md#L55-L69) as a typical speedup | The historical table takes the fastest of four in most cells, with one run for the large rivals. Keep its date, software, file and output boundary. A CLI-to-CSV result does not price a Python GeoDataFrame call. |
| [Zero losses, 5W/0L or 6/6 wins](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/README.md#L157-L188) with no qualification | Point to the exact archived job, roster and definition of a median lead. Historical settings, correctness exclusions, multi-core support and the choice among Skarve configurations matter. The [new Belgian evidence](tables/BELGIUM.md) separates the baseline, a tuned configuration and a retrospective choice. |
| [Lowest peak RSS](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/README.md#L190) | A median across selected configurations can support a statement about that particular run. Runtime imports, worker count and file access mode all change memory. Compare high-water marks within one scenario and show failed memory limits. |
| [One index payback or a statistical tie on live S3](https://github.com/FlorentCf/skarve/blob/63efb72361b9f4abd6b102a4292ac45da09c148b/README.md#L192-L195) | Name the raster, build options, both clocks and competing reader. A confidence interval crossing equality is usually inconclusive. An equivalence statement needs the full adjusted interval inside the practical margin. |
| Exact in every case, zero numerical error or universal agreement to nine digits | Name the test and statistic. Here exact fractional denotes an overlap algorithm, subject to finite precision and edge policies. The numerical tolerance, geometry model, support convention and quantile definition are material. |
| Every Belgian, population, or multiband run generalizes | The source file, storage layout, compression, selected bands and shape of each request all matter. The [national transfer comparisons](HORIZON.md) and [cloud comparisons](tables/TRANSPORT.md) have separate scopes. |
| Independent certification | The evaluation used a separate protocol, references and held-out data in the project repository. It is reproducible project research. Outside review is still valuable. |

For a public graph, show the file and request, median latencies for both readers, the paired interval with its correction status, CPU budget, startup boundary and setup bill together. Include the number of failed or untested settings. A chart of selected ratios alone can hide a costlier first request.

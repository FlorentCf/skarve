# Skarve competitive evaluation

**[Download the unified benchmark dashboard](https://raw.githubusercontent.com/FlorentCf/skarve/codex/competitive-evaluation/benchmarks/competitive/round2/final/unified/skarve.html)** · [File and instructions](round2/final/unified/README.md)

Save the HTML and open it in a browser. Start with the latest verification, select a build or open **Evolution** to follow the same matchups over time.

- **Latest check** · [HOLD for v0.6.0](round2/final/v060/subset/retest/cursor/README.md) on `755a6a7`. All 20 correctness studies passed and all nine performance targets cleared. The [six pointer advances](round2/final/v060/subset/retest/cursor/CHECKS.md) were removed. None of the 144 comparisons with `c49fa75` showed a confirmed regression. On the [smooth raster](round2/final/v060/subset/retest/cursor/READERS.md), default SKV took 32.90% longer than the same layout selected explicitly on one CPU. Fresh starts gave +0.37% with wide limits. The [first-pass rule](round2/final/v060/subset/retest/cursor/STABILITY.md) keeps the release on hold.
- **Latest full comparison** · `23155a0` won all 302 eligible matchups against other tools. Direct and existing SKV account for 248. Setup plus four calls accounts for 54.
- **Red results** · The default SKV layout lost 13 times to another layout on the same build. [See every loss](round2/final/v060/subset/retest/cursor/LOSSES.md). Earlier studies also found slower first calls when charging for conversion, slower follow-up calls and some losses to other tools on older versions.

**Offset fix `755a6a7` · [HOLD](round2/final/v060/subset/retest/cursor/README.md)** · [Correctness](round2/final/v060/subset/retest/cursor/CHECKS.md) · [Targets](round2/final/v060/subset/retest/cursor/TARGETS.md) · [Smooth and byte repeats](round2/final/v060/subset/retest/cursor/READERS.md) · [Supplementary checks](round2/final/v060/subset/retest/cursor/STABILITY_RESULTS.md) · [Layouts](round2/final/v060/subset/retest/cursor/LAYOUTS.md) · [All losses](round2/final/v060/subset/retest/cursor/LOSSES.md) · [Repeat workers](round2/final/v060/subset/retest/cursor/DIRECT_RESULTS.md) · [HTTP](round2/final/v060/subset/retest/cursor/REMOTE.md) · [Public jobs](round2/final/v060/subset/retest/cursor/RUNS.md) · [Reproduce](round2/final/v060/subset/retest/cursor/METHODS.md)

**Nine targets `8a91b07` · [HOLD](round2/final/v060/subset/retest/README.md)** · [Correctness](round2/final/v060/subset/retest/CHECKS.md) · [Layouts](round2/final/v060/subset/retest/LAYOUTS.md) · [All losses](round2/final/v060/subset/retest/LOSSES.md) · [Repeat workers](round2/final/v060/subset/retest/DIRECT_RESULTS.md) · [HTTP](round2/final/v060/subset/retest/REMOTE.md) · [Public jobs](round2/final/v060/subset/retest/RUNS.md) · [Reproduce](round2/final/v060/subset/retest/METHODS.md)

**Brussels recheck `516d5cc` · [HOLD](round2/final/v060/subset/README.md)** · [Correctness](round2/final/v060/subset/CHECKS.md) · [Layouts](round2/final/v060/subset/LAYOUTS.md) · [All losses](round2/final/v060/subset/LOSSES.md) · [Direct repeats](round2/final/v060/subset/DIRECT_RESULTS.md) · [HTTP](round2/final/v060/subset/REMOTE.md) · [Public jobs](round2/final/v060/subset/RUNS.md) · [Reproduce](round2/final/v060/subset/METHODS.md)

**v0.6.0 candidate `6f90496` · [HOLD](round2/final/v060/README.md)** · [Correctness](round2/final/v060/README.md#correctness) · [Layouts and losses](round2/final/v060/LAYOUTS.md) · [Remote cache](round2/final/v060/REMOTE.md) · [Public jobs](round2/final/v060/RUNS.md) · [Reproduce](round2/final/v060/METHODS.md)

**Targeted fix `c49fa75` · [GO](round2/final/README.md)** · [Correctness](round2/final/README.md#both-blockers-cleared) · [Admin at one CPU](round2/final/README.md#rwanda-admin--one-cpu) · [Public jobs](round2/final/RUNS.md) · [Reproduce](round2/final/METHODS.md)

**Experimental `23155a0` · [HOLD](round2/README.md)** · [Correctness gates](round2/GATES.md) · [Registered decisions](round2/REGISTERED.md) · [Four calls](round2/SPECIALISTS.md) · [Admin](round2/ADMIN.md) · [All losses](round2/LOSSES.md) · [Reproduce](round2/METHODS.md)

**Experimental `d4207ab` · [HOLD](v06/README.md)** · [Two reproducible failures](v06/GATES.md) · [Registered decisions](v06/REGISTERED.md) · [Losses over 5%](v06/TARGETS.md) · [Reproduce](v06/METHODS.md)

**Replacement `3071aa4` · [HOLD](RECHECK.md)** · [All measured losses](RECHECK_LOSSES.md) · [Sprint targets over 5%](SPRINT.md) · [Reproduce](REPRODUCE.md#preserve-a-replacement-candidate-separately)

## Original candidate `63efb72`

An independent comparison of raster zonal statistics on [the frozen v0.5.0 candidate](CANDIDATE.md). Every engine comparison is scoped to an inclusion rule, request, input representation, clock and CPU budget. The project’s historical benchmarks are preserved.

**Start with the [executive summary](EXECUTIVE_SUMMARY.md).** There is no universal speed winner. I recommend holding this build because of the [small-overlap reversal](AUDIT.md#a-larger-polygon-can-produce-a-smaller-maximum-in-skarve) and the [rank and majority errors at exact ties](AUDIT.md#a-balanced-diamond-changes-the-median-and-majority).

## Explore the original 63efb72 results

[Download the archived 63efb72 dashboard](https://raw.githubusercontent.com/FlorentCf/skarve/codex/competitive-evaluation/benchmarks/competitive/dashboard.html) and open the saved HTML in a browser with JavaScript enabled. The data and scripts are embedded. The application makes no requests. The source links are optional.

| Question | View |
|---|---|
| Which differences cleared the prespecified thresholds? | **Primary verdicts** compares the same workloads across engines. Select a cell to inspect evidence and replications. |
| How long does one request take? | **Measurements** filters settings by engine, workload, dataset, statistics, inclusion rule, CPU budget, thread setting, clock, preparation, runner and outcome. Order each group by time, CPU use or peak memory. |
| Is the lead consistent? | **Paired ratios** gives median within-round ratios and intervals. Values above one favor the named target. |
| How many calls until a build pays for itself? | **Build costs** includes storage and competing preparation options. Expand a row and vary the number of calls. |
| Did the investment actually pay back during a session? | **Sessions** shows cumulative timings including construction and any reversals. Below the chart, compare all three opens of the same HTTP object and the process total. |
| Should I add CPUs or batch more stores? | **Scaling** compares 1, 2 and 4 CPUs on the same nine batch sizes. Switch between latency and throughput. The second chart compares logical reads, CPU and wall time over repeated circles and growing store batches. |
| What if different requests share the same raster? | **Workload mix** models one build, your call counts and the cost until the next refresh. |
| Does the best layout change if I only select some bands? | **Workload mix → Compare selected bands** compares the source and eight SKV builds at your expected number of queries. |

The HTML is also available [in this directory](dashboard.html). GitHub’s source viewer can display raw HTML instead of opening the dashboard. For text and data alone, use the links below.

## Read the evidence

| Read | For |
|---|---|
| [Detailed results](COMPETITIVE_RESULTS.md) · [every measured disadvantage](LOSSES.md) | Workload-level conclusions and counterexamples |
| [Population planning](HORIZON.md) · [selected bands](tables/BANDS.md) | Radii, age and sex layers, drive-time enrichment, retail, H3, interactive use and administrative batches |
| [Specialists](SPECIALISTS.md) · [pixel rules](PIXEL_RULES.md) | Reuse, databases, compiled kernels, grid labels, center, touch and approximate coverage |
| [Competitive landscape](COMPETITIVE_LANDSCAPE.md) · [implementations tested](METHODS.md) | Projects, releases, licenses, supported operations and gaps |
| [Correctness audit](AUDIT.md) · [numerical and HTTP checks](tables/VALIDATION.md) · [decisions](DECISIONS.md) | Oracles, definitions, exclusions, failed attempts, repairs and follow-ups |
| [Protocol](BENCHMARK_METHODOLOGY.md) · [registration](registration.json) · [release plan](RELEASE_PLAN.md) | Holdout, pairing, inference and what the second stage can change |
| [Architecture](ARCHITECTURE.md) · [improvement backlog](BACKLOG.md) · [claims](CLAIMS.md) | What to preserve, what to investigate and proposed public wording |

## Inspect and reproduce

* [Machine-readable tables](data/export) give comparable times, intervals, errors, costs and statuses. The [appendices](tables) organize the detailed results by purpose.
* [Local calls and builds](data/rc), [public job records](data/actions), [input and diagnostic evidence](data/definitions) and [environment manifests](ENVIRONMENT.md) identify what ran. [Earlier local results](data/measured) retain the separate preliminary engine comparison and studies independent of Skarve.
* [Reproduction instructions](REPRODUCE.md) cover the offline audit, exact driver commits, input preparation, reruns and optional environments. The release tree remains separate from the benchmark code. For a later engine revision use the [revalidation guide](CANDIDATE.md#what-survives-a-change).

From this directory in a full checkout, run `python -BS verify_study.py` to verify the recorded study and regenerate the published tables in a temporary directory. This check uses the Python standard library. Repeating the measurements requires the listed tools, data and host resources.

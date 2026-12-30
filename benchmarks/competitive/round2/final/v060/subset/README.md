# HOLD for v0.6.0 · 516d5cc

**Correctness passed. Three of the four Brussels checks cleared.** On one CPU the last-band store query could still be more than 5% slower. Separately, six Direct queries and two SKV queries on smaller rasters were over 5% slower than the approved version under the registered rules. I recommend a targeted performance pass before release.

[Brussels results](LAYOUTS.md) · [Loss ledger](LOSSES.md) · [Correctness and admin](CHECKS.md) · [HTTP](REMOTE.md) · [Public jobs](RUNS.md) · [Replay](METHODS.md) · [Interactive dashboard](../../unified/README.md) · [Machine summary](summary.json)

This review covers [`516d5cc6d4847370806bf7aececb871689ce5e3e`](https://github.com/FlorentCf/skarve/commit/516d5cc6d4847370806bf7aececb871689ce5e3e) from [Neon’s handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8216772879). The paired reference throughout is the [approved `c49fa75`](../../README.md). The [previous HOLD](../README.md) remains intact. Each worker timed a candidate against its own copy of that reference. Use the paired changes to compare versions across workers.

## Brussels stores

The test reads sums for 256 areas from an existing 20-band SKV. Percentage changes use medians of paired ratios. Lower times are better. The first four rows were the release questions. The last two show what happened to full-stack performance.

| Bands | CPUs | Earlier `6f90496` | New `516d5cc` | Simultaneous time limits | Starts over +5% | Margin |
|---|---:|---:|---:|---:|---:|---|
| Last | 1 | +16.07% | **+4.48%** | −2.96% to +5.33% | 25/63 | **Unresolved** |
| Last | 4 | +15.56% | −6.67% | −8.36% to −6.28% | 0/63 | Pass |
| First four | 4 | +8.75% | −43.25% | −44.02% to −42.47% | 0/63 | Pass |
| Spread | 4 | +8.88% | −43.11% | −43.63% to −42.65% | 0/63 | Pass |
| All | 1 | No fresh repeat | −34.28% | −34.84% to −34.08% | 0/63 | Pass |
| All | 4 | No fresh repeat | −55.82% | −56.11% to −55.59% | 0/63 | Pass |

**Why the last band on one CPU stays open.** The [first pass](https://github.com/FlorentCf/skarve/actions/runs/52731750866) looked good at −5.03%. Across fresh starts the paired median was +4.48%. The [rule published before timing](FOLLOWUP.md) requires the upper time limit and every worker’s median to fall below +5%. The upper limit was +5.33% and the main worker measured +7.95%. Either observation leaves the gate open. The evidence also allows a speedup, so this setting is **separate from the eight confirmed regressions**.

| Fresh worker | `516d5cc` ms | `c49fa75` ms | Paired change | Starts over +5% |
|---|---:|---:|---:|---:|
| [AMD EPYC 9V45](https://github.com/FlorentCf/skarve/actions/runs/52735172142) | 12.840118 | 12.304529 | +7.95% | 14/21 |
| [Intel Xeon Platinum 8573C](https://github.com/FlorentCf/skarve/actions/runs/52735186674) | 18.275257 | 17.599533 | +1.54% | 3/21 |
| [AMD EPYC 9V74](https://github.com/FlorentCf/skarve/actions/runs/52735193736) | 16.817173 | 16.085355 | +4.89% | 8/21 |

Each start contributes the median of nine paired ratios after warm-up. The two time columns are separate medians, so dividing them may yield a different change. The 63 starts describe these three workers. [All six settings and worker intervals](LAYOUTS.md#separate-worker-medians) · [Main launches](launches.csv) · [Supplemental launches](extra-launches.csv)

**Single polygons.** All 16 settings on the 3 km and 30 km Brussels workloads were faster on the median, in both passes. Fifteen supported a win on repeat. The 3 km last band on four CPUs was 0.72% faster with an inconclusive interval.

## Release regressions on small rasters

The [main repeat](signals.csv) confirmed seven losses against `c49fa75`. [Two dedicated Direct workers](DIRECT_RESULTS.md) each repeated the entire held-out Direct grid. They confirmed the same five Direct losses and one further setting, bringing the number of unique regressions to **eight**. A and B use separate 24-comparison intervals. The main repeat adjusts over 101 comparisons. A dash means the setting was outside that worker’s schedule.

| Method | Raster | Requested bands | CPUs | Main | Direct A | Direct B |
|---|---|---|---:|---:|---:|---:|
| Direct | Byte | 5 | 1 | +15.21% | +12.26% | +11.99% |
| Direct | Byte | 5, 1, 4, 2 | 4 | — | +7.39% | +7.63% |
| Direct | Noise | All 7 | 1 | +11.01% | +9.15% | +9.01% |
| Direct | Noise | All 7 | 4 | +8.41% | +9.14% | +9.38% |
| Direct | Noise | 1, 2, 3, 4 | 4 | +11.66% | +10.67% | +10.43% |
| Direct | Noise | 7, 1, 6, 2 | 4 | +11.05% | +10.26% | +9.71% |
| Auto SKV | Smooth | 9 | 4 | +18.34% | — | — |
| Auto SKV | Noise | 7 | 4 | +11.17% | — | — |

[Exact worker medians and limits](LOSSES.md) · [All 432 first-pass comparisons and later observations](ledger.csv) · [Input definitions](../../../../v06/stacks.py) · [Generated TIFFs](../../../../v06/fixtures.py)

**How well did the losses reproduce?** Two [later checks of all 36 held-out comparisons](PORTABILITY.md) supported six of the original seven losses on both workers. The seventh, noise SKV last on four CPUs, was +12.74% on C and +9.53% on D. Only C’s simultaneous interval confirmed that loss. Both also found smooth last on four CPUs slower than the alternative `band256` on the same candidate. These later checks describe variation and do not change the count. Byte spread on four CPUs was outside this 36-comparison set. Its evidence comes from A and B.

## What to investigate

1. **Keep the Brussels gains and check the remaining one-CPU case across starts.** Preserve all three four-CPU gains and the all-band controls. Test multiple independent starts even when 61 rounds in one process look fast. On band 20 at one CPU, all 63 launch medians recorded 2,853,023 logical bytes on the candidate and 2,821,773 on the baseline, a 1.11% increase. Median physical read bytes were zero in every launch. The timing variation persists at a fixed logical volume. Compare CPU work across fast and slow launches.
2. **Trace tile reuse on Direct at four CPUs.** For the three noise queries above, the main repeat measured 10,186,345 vs 7,729,468 logical bytes, a 31.79% increase. Both dedicated workers showed the same proportional rise. The earlier parent had effectively no extra reads on these settings. Compare task grouping for pixel-interleaved LZW tiles, especially near compact zones crossing block boundaries. The [read counters](direct-costs.csv) include cache hits and process overhead. They cannot establish disk bottlenecks or isolate a Rust function.
3. **Profile one-CPU Direct separately.** Byte last and noise all took more CPU time on the main repeat with unchanged logical reads. Include the other noisy one-CPU results even where a simultaneous interval still overlaps the margin. The [loss ledger](LOSSES.md) includes those observations and the three warnings supported by only one of A and B.
4. **Separate small-grid SKV overhead from chunk choice.** Check the last band at four CPUs on the 647 × 389 grids with 28 zones. Compare automatic 128 and explicit 256 while holding the binary fixed, and repeat the same 256 recipe across versions. The initial [256-vs-256 comparison](edge256.csv) had no supported loss in any of 72 settings. That observation alone cannot identify the cause of the fresh losses.

## Wider checks

- **Default SKV versus the approved build.** Across 72 repeat settings there were 58 wins, two equivalent results, ten uncertain results and two losses. The median change across settings was −25.20%. The simultaneous limits excluded a slowdown above 5% in 64 settings. Landsat, weather and stack contributed 22 wins and two equivalent results. All 24 cleared the slowdown limit.
- **Other layouts on the same build.** The default lost four repeat comparisons with explicit `delta256` on Brussels stores. For spread bands at one and four CPUs, the cost was +6.81% and +12.80%. For all bands it was +11.14% and +10.59%. All four compare different storage recipes on the new binary. No repeated loss was against an identical recipe or explicit auto. [All alternatives and initial warnings](LAYOUTS.md)
- **Correctness and admin.** All 17 pre-timing studies passed before the first performance dispatch. On Rwanda admin at one CPU the paired changes were −0.43% Direct, +0.04% existing SKV and −1.50% plan construction plus four calls. All 309,504 fields agreed. All six single-band builds retained 256-pixel chunks and 117,938 bytes. [Controls and timings](CHECKS.md)
- **Local identity.** On each version all 98 changes present at entry were refused. On `516d5cc`, four Rust tile callbacks on a cache hit returned before a change inside the callback was detected. The final identity check rejected all eight callback changes. Rust consumers should verify the source after the scan before using results. Python and Node blocked all 84 changed-file calls per version. [Boundary and application checks](QUERY.md)
- **HTTP.** All 65 profiles matched `c49fa75` including nine with overlapping reads. The corrected SKHD, HTTP 412, signed-URL and invalid-option checks passed. Cached opens used zero requests. The explicit immutable option still requires immutable objects. [Request and mutation evidence](REMOTE.md)
- **Release records.** All 17 required platform jobs were green after the incomplete macOS npm assignment was retried. The archive audit checked 1,092 source locations with no findings. The review checked distribution metadata and digests, without inspecting the contents of the prebuilt packages. The [run ledger](RUNS.md) records 31 independent measurements, 31 accepted reviews and one rejected transport copy. Only standard public Ubuntu workers measured the engine.

The [302 wins](../../../README.md) belong to the full `23155a0` study against other tools. This release check adds no external matchups. A faster SKV default overall can coexist with regressions on specific inputs.

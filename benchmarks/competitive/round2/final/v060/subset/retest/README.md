# HOLD for v0.6.0 · `8a91b07`

[Source revision](https://github.com/FlorentCf/skarve/commit/8a91b079d5c5652b2430c2292e8ede65ce8dfb0c) · [Handoff on PR #20](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8226682483) · [Dashboard](../../../unified/README.md) · [Nine targets](TARGETS.md) · [All slower results](LOSSES.md) · [Jobs](RUNS.md) · [Reproduce](METHODS.md)

**Keep the release on hold.** All 20 executable correctness studies passed on `8a91b079d5c5652b2430c2292e8ede65ce8dfb0c`. The cached-write problem on [516d5cc](../README.md) is fixed. The release still has two independent concerns.

1. **Rust pointer arithmetic needs a source fix or a proof of sufficient space.** The new byte and AVX2 Float32 loops advance again after the last valid read. In a tightly allocated interleaved buffer a later band can put the resulting pointer beyond one past the allocation. The assertions cover the reads. No numerical failure was observed. See [the source review](CHECKS.md#remaining-source-question) and [PR #20](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8226600237).
2. **The original matching-layout check failed on the byte raster.** On one CPU, bands `[5, 1, 4, 2]`, automatic SKV took 3.255283 ms and explicit `band256` took 2.932342 ms. The median of 61 paired ratios gives **+11.55%**. The two files share the same logical digest, recipe, 136,565-byte size and 274,102-byte median logical read volume. Both use the same binary. A nominally identical layout can produce different timing in a pair of persistent processes. [The original rule](FOLLOWUP.md) keeps this failure separate from confirmed version regressions.

   The gap did **not** recur. Repeating the same 61-round design on two other machines gave **+0.47%** and **−0.31%**. The preselected main repeat gave **−0.45%** over 21 fresh process pairs. Each of the three intervals lies inside the equivalence band. [The stability report](STABILITY_RESULTS.md) retains the original failure, both additional worker records and the full process comparison. The evidence does not justify changing the selector for this byte query.

## What changed since 516d5cc

The approved baseline is `c49fa75d281e2b8d934fb5c1d5bd436eee02842f`. Each number below is a median of 63 matched time ratios on three workers, expressed as the percentage change in candidate time. Negative is faster. A passing margin requires every worker median and the simultaneous interval to rule out a slowdown of 5% or more. [All pairs and intervals](TARGETS.md) include the five other Brussels controls.

| Query | Change | Simultaneous limits | 5% check |
|---|---:|---|---|
| Brussels stores · Last · 1c · SKV | −19.12% | −19.44% to −18.12% | Pass |
| Byte · Last · 1c · Direct | −26.84% | −27.42% to −26.57% | Pass |
| Byte · Spread · 4c · Direct | −44.75% | −45.39% to −43.88% | Pass |
| Noise · All · 1c · Direct | −32.22% | −32.38% to −32.03% | Pass |
| Noise · All · 4c · Direct | −29.04% | −29.62% to −28.77% | Pass |
| Noise · First · 4c · Direct | −19.00% | −19.75% to −18.55% | Pass |
| Noise · Spread · 4c · Direct | −19.59% | −20.19% to −18.69% | Pass |
| Smooth · Last · 4c · SKV | −2.63% | −4.00% to −0.18% | Pass |
| Noise · Last · 4c · SKV | −0.46% | −2.11% to +0.75% | Pass |

All six Direct checks show gains over the approved version. On four CPUs the three affected noise selections now report 7,729,468 logical bytes on **both** builds, across all three workers. The prior 31.79% overhead disappeared. The two small-grid SKV targets now use 256-pixel chunks and meet the equivalence criterion. [Reader and CPU counters](DIRECT_RESULTS.md) show how the paths differ.

[Rwanda admin at one CPU](ADMIN.md) also cleared all three margins. Direct took 1.28% less time and existing SKV took 1.42% less. Plan construction plus four calls took 0.51% longer with an upper limit of +1.12%. The worker matched all 186 answer pairs and kept all six single-band SKV files at a 256-pixel edge.

## Wider release comparisons

The initial panel checked 35,712 queries, 16,319,392 output fields and 252 conversions. It covered nine stacks, four band selections and two CPU budgets. A different worker repeated each of the 178 selected comparisons, including all 144 version pairs and every initial slowdown over 5%. Two further workers per path repeated the 24 held-out settings. Timing ratios stay within workers. Percentages across versions should be compared against the common baseline.

[All 432 settings](ledger.csv) · [Layout report](LAYOUTS.md) · [Every loss and uncertain slowdown](LOSSES.md) · [Conversion times and storage](builds.csv)

**No version regression was confirmed.** There were 18 initial signals over +5%. Of these, one compared Skarve versions, one compared matching recipes and 16 compared different layouts. The version signal, default SKV on noise across all bands with four CPUs, went from +6.94% to +2.12% on the main repeat. All 144 fresh version medians were under +5%. That alone does not establish equivalence.

| Compared with `c49fa75` | Wins | Equivalent | Uncertain | Losses | 5% slowdown excluded |
|---|---:|---:|---:|---:|---:|
| Direct | 28 | 30 | 14 | 0 | 70 of 72 |
| Automatic SKV | 59 | 4 | 9 | 0 | 69 of 72 |

Five settings had a main interval that still allowed a 5% slowdown. All five used four CPUs. They were Direct last band on Brussels 3 km and smooth, and default SKV all, first and last on noise. Both additional workers excluded a 5% slowdown in all 48 of their Direct and SKV settings, including the four held-out cases in this list. The [63-launch last-band result](TARGETS.md) for noise excludes the slowdown under the eight-target rule. The 3 km query had no such supplemental test.

**The default lost to a different layout 12 times.** On this build, `delta256` beat the automatic choice for four Brussels stores queries by the study threshold. `delta128` did so for five noise and three smooth queries. Default time was 8.71% to 29.51% higher. Another four alternate-layout medians over +5% were inconclusive. The [loss report](LOSSES.md) lists the paired medians, simultaneous limits, CPU counts and selected bands for every case.

A separate [fixed-edge comparison](edge256.csv) forced 256 pixels on both versions. Landsat all bands, the 20-band stack first and the same stack spread took 9.81%, 10.48% and 10.37% longer respectively on one CPU. The default uses 128 for these data. Keep these exploratory findings separate from the 144 comparisons of default behavior.

## Correctness, identity and delivery

- [Correctness](CHECKS.md) covers the original numerical gates, transfer, SKZP v2, budgets, mutations, partitioning and codecs. The independent polygon and interleaving study matched 55,296 values per build. All eight writes during Rust callbacks are now detected before the call returns, including on cached tiles.
- [Remote checks](REMOTE.md) passed for automatic 256-pixel and explicit 128-pixel SKV files. Cached opens made zero requests. Nine of the 65 original HTTP profiles retain overlapping bytes, as on the approved baseline.
- [Release records](RUNS.md) verify 4 CI and 13 distribution jobs, including the zero-step macOS scheduling retry, 22 artifact records and the publication audit. Distribution verification inspected the metadata. It did not independently install the packages.
- [Replay](METHODS.md) verifies 33 primary studies and two supplementary measurements, each with a separate public artifact review. [A second arithmetic check](audit_pairs.py) recomputes 183 admin pairs, the 432 initial comparisons, 54,054 fresh timing pairs and 288 supplementary comparisons from their original trial records.

The historical [302 wins over other tools](../../../../README.md) belong to `23155a0`. This review compares Skarve versions and layouts. It adds no external wins. The [interactive dashboard](../../../unified/README.md) keeps these questions separate.

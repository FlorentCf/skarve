# HOLD for v0.6.0 · `755a6a7`

[Source commit](https://github.com/FlorentCf/skarve/commit/755a6a7d59b70385e6618553d69f1fdd4265665d) · [Neon’s handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8229853677) · [Plan](PLAN.md) · [Checks](CHECKS.md) · [Timings](TARGETS.md) · [Losses](LOSSES.md) · [Replay](METHODS.md)

**The pointer repair is verified. All 20 executable checks passed.** The decision applies to `755a6a7d59b70385e6618553d69f1fdd4265665d`. The approved comparison is `c49fa75d281e2b8d934fb5c1d5bd436eee02842f`.

**All nine targets cleared.** The Brussels last-band query on one CPU took 19.54% less time. Across all 144 fresh comparisons with the approved version, 88 were wins, 38 equivalent and 18 uncertain. There were **zero confirmed version losses**. The first-pass timing rule still blocks sign-off. Separately, another layout on this build won 13 times on the main repeat.

## Why the first-pass result matters

**Default SKV took 32.90% longer than the same layout selected explicitly** on the smooth 647 × 389 Int16 raster, all nine bands, one CPU. Both paths use the same release binary, 256-pixel chunks, byte delta and deflate. Both produced 158,050-byte files with the same logical digest. Query timing excludes construction. On the first worker, the candidate default also took **9.94% less time than the approved version**. These two comparisons have different opponents.

| Worker | Default ms | Explicit ms | Paired change | Simultaneous limits | Over 5% slower | Decision |
|---|---:|---:|---:|---|---:|---|
| [First](https://github.com/FlorentCf/skarve/actions/runs/52810908784) | 12.782777 | 9.621620 | +32.90% | +31.64% to +34.04% | 57 / 61 | Loss |
| [Repeat A](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 8.299677 | 8.291628 | −0.04% | −2.05% to +1.99% | 5 / 61 | Equivalent |
| [Repeat B](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 9.330598 | 8.334643 | +13.14% | +0.97% to +14.80% | 44 / 61 | Uncertain |
| [Fresh starts](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.004424 | 9.492456 | +0.37% | −1.86% to +19.19% | 7 / 21 | Uncertain |

Each of the first three workers kept two readers alive for 61 measured rounds. The main repeat started 21 fresh pairs and counts the median paired ratio from nine rounds once per launch. The main repeat did not establish equivalence. The [registered first-pass failure](STABILITY.md) stands regardless of the diagnostic outcomes.

[Reader-level evidence](READERS.md) · [Every paired observation](reader-pairs.csv) · [All supplementary results](STABILITY_RESULTS.md)

The first worker spent 12.7873 vs 9.5924 ms of CPU time. Both paths recorded a median 309,760 logical bytes and no physical reads. The paired change was +33.28% when the default ran first and +32.57% when it ran second. This points to time spent on CPU. It does not identify a particular operation or establish why performance varied between processes.

**The two supplementary runs have a binary identity caveat.** Both engine libraries used by the readers match byte for byte. The unmeasured standalone CLI has a different checksum on both extra workers, so the inherited three-file identity test failed. The [separate replay](BINARIES.md) preserves this failure, verifies both actual CLI hashes and checks the loaded library for every trial. These repeats provide supporting evidence only.

The [previous byte spread check](../STABILITY_RESULTS.md) on one CPU passed this time. The first paired estimate against explicit `band256` was +0.13% and the fresh estimate was +0.54%. Both simultaneous intervals fit inside the equivalence region.

**Suggested next check for Neon.** Keep the layout fixed. Cross the same two verified SKV files with both reader processes in both orders. Repeat with fresh processes and balance the file assignment. Record query wall time, CPU time and logical reads separately. This isolates whether the longer time follows a file or a reader. Keep the 61 rounds within one reader pair separate from independent starts. A change to automatic chunk selection alone would not explain a gap between identical layouts.

## Nine previously open comparisons

Each result combines 63 paired launch ratios from three public workers. Negative means the query took less time on `755a6a7`. The [registered margin](../FOLLOWUP.md) requires all three worker medians and the simultaneous interval to rule out a 5% slowdown. The [target report](TARGETS.md) includes the five other Brussels controls and per-worker times.

| Query | Paired change | Simultaneous limits | 5% check |
|---|---:|---|---|
| Brussels stores · last · 1c · SKV | −19.54% | −24.17% to −18.98% | Pass |
| Byte · last · 1c · Direct | −30.21% | −30.42% to −27.73% | Pass |
| Byte · spread · 4c · Direct | −43.53% | −44.37% to −42.85% | Pass |
| Noise · all · 1c · Direct | −35.55% | −36.53% to −32.32% | Pass |
| Noise · all · 4c · Direct | −29.86% | −30.42% to −29.36% | Pass |
| Noise · first · 4c · Direct | −18.72% | −19.52% to −18.32% | Pass |
| Noise · spread · 4c · Direct | −18.97% | −19.53% to −18.42% | Pass |
| Smooth · last · 4c · SKV | −0.76% | −3.20% to +0.98% | Pass |
| Noise · last · 4c · SKV | −0.63% | −2.00% to +0.80% | Pass |

All six Direct targets were faster. The two last-band SKV checks on four CPUs were equivalent to the approved version under the eight-setting rule. On the noise raster, all three workers recorded 7,729,468 logical bytes on **both** builds for the affected four-CPU Direct selections of all bands, first bands and spread bands. The earlier extra reads are gone. [Worker results](DIRECT_RESULTS.md) · [Counters](counters.csv)

## Wider comparisons

The first pass covered 35,712 queries, 16,319,392 output fields and 252 conversions. It compared nine stacks, four band selections and two CPU budgets. Each version comparison had 61 paired rounds. Of 432 comparisons, 25 were over 5% slower on the paired median. All compared settings within the candidate. Four compared matching layouts, including explicit auto, and 21 compared different layouts.

The main repeat used 186 comparisons. This includes all 178 earlier selections, every new slowdown over 5% and all 144 version comparisons. The additional workers repeated the six Brussels controls, 24 held-out Direct settings and 24 held-out automatic SKV settings twice each. All decisions use paired ratios from a common worker. A win requires the entire simultaneous interval to clear the speed threshold. Equivalence requires the whole interval to fit inside the equivalence region. An uncertain result can rule out a 5% slowdown while leaving the size of a gain open.

[All 432 comparisons](ledger.csv) · [Layouts](LAYOUTS.md) · [Repeat medians](signals.csv) · [Every loss and uncertain slowdown](LOSSES.md) · [Build times and sizes](builds.csv)

| Against `c49fa75` | Wins | Equivalent | Uncertain | Losses | 5% slowdown excluded |
|---|---:|---:|---:|---:|---:|
| Direct | 28 | 33 | 11 | 0 | 71 of 72 |
| Automatic SKV | 60 | 5 | 7 | 0 | 71 of 72 |
| Total | 88 | 38 | 18 | 0 | 142 of 144 |

**No version regression was confirmed.** All 144 main repeat medians were below +5%. The largest slowdown estimate was +2.09%. In two cases the joint intervals still allowed more than 5%. Both used the last band of the smooth grid on four CPUs. Direct was +0.32% with an upper limit of +5.66%. SKV was −0.63% with an upper limit of +8.41%. The two additional Direct workers excluded a 5% slowdown there. For SKV, the separate three-worker target test gave −0.76% with an upper limit of +0.98%.

**There were 13 confirmed losses to another storage layout on this build.** The default took 6.92% to 31.67% longer. The four Brussels store losses were to `delta256`. On the smaller grids, `delta128` beat the default in five noise and four smooth settings. The differences go in opposite directions across grids. A global switch of the chunk size would trade off these workloads. Construction time, storage and [query times](LAYOUTS.md) should be considered separately.

The following main repeat rows use the median of 21 per-launch time medians in each time column. The paired change comes from 21 per-launch median ratios. The intervals adjust for all 186 main comparisons. The [full ledger](LOSSES.md) also preserves the original measurements, other workers and all unresolved signals.

| Query | Reference | Default ms | Reference ms | Change | Simultaneous limits | Result |
|---|---|---:|---:|---:|---|---|
| Noise · all · 1c · SKV | `delta128` | 18.168427 | 13.810902 | +31.67% | +30.33% to +32.51% | loss |
| Smooth · all · 1c · SKV | `delta128` | 9.982712 | 8.064266 | +22.68% | +16.38% to +26.18% | loss |
| Noise · all · 4c · SKV | `delta128` | 9.299451 | 7.602396 | +20.76% | +14.06% to +25.09% | loss |
| Smooth · spread · 1c · SKV | `delta128` | 5.409579 | 4.533525 | +19.27% | +18.33% to +20.07% | loss |
| Smooth · first · 1c · SKV | `delta128` | 5.327878 | 4.466605 | +18.56% | +15.55% to +20.32% | loss |
| Noise · first · 4c · SKV | `delta128` | 5.777457 | 4.913625 | +17.31% | +11.67% to +20.21% | loss |
| Brussels stores · first · 4c · SKV | `delta256` | 13.807487 | 12.072997 | +14.58% | +11.58% to +16.38% | loss |
| Brussels stores · spread · 4c · SKV | `delta256` | 13.793644 | 12.028646 | +14.53% | +12.16% to +15.33% | loss |
| Noise · last · 1c · SKV | `delta128` | 3.919417 | 3.421575 | +14.44% | +11.05% to +16.16% | loss |
| Noise · spread · 4c · SKV | `delta128` | 5.839305 | 5.021185 | +14.07% | +9.79% to +19.80% | loss |
| Brussels stores · all · 4c · SKV | `delta256` | 36.053726 | 32.651852 | +10.04% | +8.27% to +11.71% | loss |
| Smooth · last · 1c · SKV | `delta128` | 2.629528 | 2.408171 | +9.11% | +6.91% to +11.12% | loss |
| Brussels stores · all · 1c · SKV | `delta256` | 75.879782 | 70.872356 | +6.92% | +5.39% to +7.84% | loss |

Five other main repeat medians were over +5% with inconclusive intervals. They were the first selection of the 20-band stack on one CPU against explicit auto, smooth all and first on four CPUs against `delta128`, and noise first and spread on one CPU against `delta128`.

A separate [exploratory control](edge256.csv) fixed both versions at 256 pixels. None of its 72 medians was over +5%. The control reuses the initial rounds, so it remains separate from the release ledger.

## Independent verification

[The public job list](RUNS.md) covers 33 measurements and their artifact reviews. Two further workers performed the prescribed diagnostic studies. The first readback of the known-raster repeat was incomplete. A fresh copy of the same artifact matched its original receipt and uncompressed checksum. No timings were replaced. [Replay instructions](METHODS.md) cover both the standard-library and array checks. [Independent arithmetic](arithmetic.py) reconstructs the 183 admin pairs, 432 initial comparisons, 55,566 fresh timing pairs and 288 additional diagnostic comparisons.

## Rwanda admin, one CPU

[All three clocks](ADMIN.md) cleared the margin. The 61 measured pairs for each method followed one warm-up pair. All 309,504 output fields matched, including the warm-ups. Each percentage comes from within-round ratios. It can differ from the ratio of the two time medians.

| Method | `755a6a7` ms | `c49fa75` ms | Paired change | Simultaneous limits |
|---|---:|---:|---:|---|
| Direct | 15.385448 | 15.290494 | +0.41% | +0.02% to +0.95% |
| Existing SKV | 15.370731 | 15.615848 | −1.73% | −2.08% to −1.24% |
| Build plan and make four calls | 18.883499 | 19.138091 | −1.09% | −1.82% to −0.54% |

The six single-band SKV files retained a 256-pixel edge, the byte delta predictor and a length of 117,938 bytes. The two versions produced 651,703-byte plans. The median setup cost was 14.889878 ms on this candidate and 15.127755 ms on the reference.

## Correctness and distribution

- [Independent checks](CHECKS.md) cleared the six pointer advances reported on the parent. The address model covered 14,352 final-row spans. Exact clipping and cross-version comparisons checked 55,296 values per build. All eight file changes inside Rust callbacks were detected before the call returned.
- [The 20 public controls](CONTROL_RUNS.md) passed before any timing. They cover boundary support, local blur, ties, padding, projection, orthogonal partitions, affine grids, codecs, wide IDs, SKZP v2, budgets, damage and remote behavior. The grid review covered 139 compatibility reads including both sides of 512 pixels.
- [HTTP checks](REMOTE.md) passed for automatic 256-pixel and explicit 128-pixel SKV files. Cached opens made zero requests. Nine of 65 original HTTP profiles still read overlapping bytes, as on the approved version.
- [Builds and receipts](RUNS.md) verify the four CI and 13 distribution jobs, including the same-SHA retry. The publication audit had zero findings at 1,092 locations. I checked the 22 artifact metadata records without installing or unpacking the distribution packages.

The [302 wins over other tools](../../../../../README.md) belong to `23155a0`. These release checks compare Skarve versions and settings. They add no external matchups. The [interactive dashboard](../../../../unified/README.md) keeps both studies available.

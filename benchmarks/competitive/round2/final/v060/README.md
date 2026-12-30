# HOLD for v0.6.0 · 6f90496

**Correctness passed. Four SKV queries regressed against the approved build.** On the Brussels store workload the new automatic layout took 8.75% to 16.07% longer than `c49fa75` for four band and CPU combinations. All 84 fresh process pairs across those four settings showed slowdowns over 5%. I recommend a targeted layout decision before release. There is no evidence here of a new numerical or identity failure.

[Neon’s handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8204965361) · [Test plan](PLAN.md) · [All layout timings and losses](LAYOUTS.md) · [HTTP](REMOTE.md) · [Run ledger](RUNS.md) · [Reproduce](METHODS.md) · [Dashboard](../unified/README.md) · [Machine summary](summary.json)

Candidate [`6f9049602db87bdf02b486204a801ac706319d21`](https://github.com/FlorentCf/skarve/commit/6f9049602db87bdf02b486204a801ac706319d21) on `exp/v0.6-final`. The paired baseline is [`c49fa75d281e2b8d934fb5c1d5bd436eee02842f`](../README.md). The two revisions between them include the header cache and the new SKV layout default. All 17 required platform jobs passed. The independent evaluation used 24 public measurements and 24 separate public artifact reviews on the evaluation branch.

## Four repeatable regressions

The same 256 store areas request sums on a Belgian 20-band Float32 raster. Each cell below uses 21 independently started process pairs on a second AMD EPYC 9V74 worker. Each launch contributes the median of nine paired ratios. The two time columns are separate medians in milliseconds. Changes use the reference / candidate timing ratio within pairs. Limits are simultaneous across **all 25** retested comparisons. An interval wholly below 20/21, about 0.9524, establishes a loss.

| One-based bands | CPUs | `6f90496` ms | `c49fa75` ms | Time change | Ratio limits | Launches >5% slower |
|---|---:|---:|---:|---:|---:|---:|
| 20 | 1 | 20.546866 | 17.666004 | +16.07% | 0.8538–0.8663 | 21/21 |
| 20 | 4 | 9.300857 | 8.028587 | +15.56% | 0.8554–0.8837 | 21/21 |
| 1, 2, 3, 4 | 4 | 24.118830 | 22.305302 | +8.75% | 0.9101–0.9277 | 21/21 |
| 20, 1, 14, 7 | 4 | 24.171578 | 22.228071 | +8.88% | 0.9075–0.9291 | 21/21 |

[First worker](https://github.com/FlorentCf/skarve/actions/runs/52649806162) · [Fresh worker](https://github.com/FlorentCf/skarve/actions/runs/52653554382) · [Every launch](launches.csv) · [Reproduction steps](METHODS.md#reproduce-the-brussels-trade-off)

**What to investigate.** The new default correctly selected 128-pixel chunks and byte delta. Holding the engine fixed, the same four settings also lost to explicit `delta256` on repeat. Holding the layout fixed in the initial rounds, the new binary with `delta256` came within 1.7% of the previous default on every store setting. The evidence points to chunk size and workload shape. The data do not isolate a particular engine function.

**Keep the all-band gains.** In the original 61 paired rounds on this same grid, the new default took 34.86% less time with all bands on one CPU and 38.15% less on four CPUs. For applications dominated by the affected subsets, `chunk_edge=256` with `predictor="byte_delta_v1"` is a measured alternative. A future pass should retest these four settings alongside all-band queries and the single-polygon cases. The maintainer can also choose to accept this trade-off explicitly.

## How to read the 72 settings

The [complete layout study](LAYOUTS.md) used the original nine layout workloads, four selections and two CPU budgets. Each initial comparison has 61 measured pairs. The new default produced the expected layout everywhere, chose `delta128` in 56 settings and kept 256 in 16. Every SKV file verified. All 35,712 calls passed the answer checks.

- **Against previous auto**, the median across 72 time changes was −23.09%. The initial simultaneous decisions were 47 wins, 10 equivalent, 11 uncertain and four losses. No one-byte setting regressed by over 5% against the previous default.
- **Against matching fixed layouts**, three initial single-process comparisons against `delta128` crossed the loss boundary. These are retained in the decision record. On repeat, all three medians were within 1%, one interval established equivalence and two remained uncertain. The initial result warrants caution about process variation. It does not establish a persistent cost to choosing the same recipe automatically.
- **Direct** on noise / spread / one CPU moved from +6.89% to −0.29% on repeat. Its interval is inconclusive. The weather and noise SKV signals against the previous build also did not establish losses on repeat.
- **Across all comparisons**, 25 of the original 432 paired medians were over 5% slower. Of these, 14 supported losses on repeat, three established equivalence and eight remained uncertain. Four losses were against the previous build. The other ten compared the new default with different fixed recipes on the same candidate, including some of those same store selections. These counts overlap by workload. [All 25](signals.csv)

## Correctness

**Pass.** The 14 locked studies and independent readbacks finished before the admin and multi-band timing studies. The positive control reproduced both historical failures on `23155a0`. The candidate passed both small reproducers and their larger matrices. See the [complete gate scores](gates.json) and [the origins of each public record](RUNS.md).

| Check | Result on `6f90496` |
|---|---|
| [Stepped boundary](public/round-step) | [check_step.py](../../check_step.py) exited 0. All 9,504 rows passed, including 528 historical failures and 8,976 previously correct rows. All 432 exact clips agreed. |
| [Additional geometries and bindings](public/final-transfer) | All 15,840 rows from 720 stepped or sloped geometries passed. Node 22.23.5 and 24.22.3 each preserved 16 mixed keys including 11 BigInts. Each passed 14 views, 23 exports, six Python reloads and seven refusals. |
| [SKZP v2](public/round-identity) | [check_keys.py](../../check_keys.py) exited 0. All six wide IDs remained distinct across Python and Node, including 2⁵³ and 2⁵³ + 1. Six regenerated files matched the original bytes. All 40 Python/native and 14 Node budget outcomes passed, including the 3,132-byte Python limit. Damage, version and session checks passed. |
| [Orthogonal partitions](public/round-orthogonal) | 132,480 rows passed across 360 queries and 368 zones, with 1, 6, 30 and 63 tiles at one and four threads. |
| [Release](public/next-smoke) and [original controls](public/probes) | `check_release.py` passed both origins and 576 total rows. `check_candidate.py` passed. The rank, edge and contact probes showed no recurrence. |
| [Positive support and ties](public/next-gate) | All 26,100 contact and 14,112 rank/class rows passed. This includes 4, 5, 22 and 23 ULPs across Direct, SKV and plans, plus separate identity and changing-layer checks. |
| [Padding](public/next-depth) and [far endpoints](public/next-extent) | All 7,800 directional rows passed, as did 48 area, 24 projection and 3,240 multi-chunk rows. |
| [Affine](public/affine) and [partitions](public/partitions) | All 18,144 affine rows matched. Each pass had 2,880 matching merges including the 512 × 512 diamond, with 120 duplicate and 120 incomplete controls. |
| [Rank, weights and codecs](public/challenge) | Per pass, 408 rows each for geometry and weights, 320 typed windows, 34,987,546 samples and 6,336 table rows passed. The separate NumPy replay checked the typed buffers. |
| [LZW strips, packed pixels and masks](public/prefixes) | Each pass checked 216 windows, 100,382 window samples and 72 tables. |
| [Stack compatibility](public/next-gate) and [metadata](public/next-metadata) | 1,792 query rows on 52 files, 80 additional integer-width rows and 22,855,602 scalar/mask positions on 65 files passed. All 145 metadata limits were enforced. The backward-read panels used `3071aa4`. |
| [HTTP](http.csv) | All 65 profiles matched `c49fa75`, including answer and range digests. Nine profiles still read overlapping bytes. Explicit-gap policies stayed free of overlap. All 48 shard operations passed with eight band-planar payload GETs on the cold call and zero on repeat. |

The [additional compatibility study](public/surface060) generated 13 rasters with 4,053,027 input samples and checked 91 SKV builds across the old and new binaries. All verified and all reverse-band sample and mask reads matched an independent scalar oracle. The tests include the 256/257 dimension threshold, one-byte samples, single-band files, explicit overrides, Rust consumer behavior and CLI/JSON refusals. [Scoring code](review060.py)

## Rwanda admin on one CPU

**Pass.** Both binaries ran on CPU 0 of one public Intel Xeon Platinum 8370C worker. Each method used one warm-up and 61 timed pairs. Times are marginal medians. Time changes use paired ratios and simultaneous 95% sign limits for three methods. Positive changes mean more time. The largest upper bound was 2.58%, below the 5% margin.

| Path | `c49fa75` ms | `6f90496` ms | Paired time change | Simultaneous limits |
|---|---:|---:|---:|---:|
| Direct TIFF | 19.083947 | 19.107542 | +0.22% | −0.21% to +0.48% |
| Existing SKV | 19.223454 | 19.581018 | +1.82% | +1.47% to +2.58% |
| ZonalPlan construction and four calls | 23.339475 | 23.452547 | +0.60% | −0.07% to +0.89% |

Existing SKV showed a small measurable slowdown. Across 416 areas, all 309,504 fields matched the reference within tolerance, the other build exactly and the archived answers. All six single-band builds used 256-pixel chunks, byte delta and 117,938 bytes. Both plans used 651,703 bytes. [Timing pairs](pairs.csv) · [Raw admin record](public/final-admin)

## Remote integrity

**Pass on the controlled fixtures.** [The full trace analysis](REMOTE.md) covers both remote studies and a [correction to the independent ETag parser](RECHECK.md). The corrected run verified the exact strong ETag and found no synthetic query keys, values or header credentials in the stored or inflated snapshots. All 65 invalid inputs failed before network access. The 28 mutation cases per run included 20 HTTP 412 cases. Every failed reader stayed quarantined after the original object returned.

Both COG and SKV opened from saved headers with **zero requests**. Fetching uncached pixels still contacted the server. In ordinary mode a query checked the version even on a cache hit. **Use `assume_immutable` only with genuinely immutable objects.** Four deliberately invalidated warm opt-in handles returned the cached answer until an uncached read detected the change. Explicit transactions required physical verification.

## Release hygiene

**Pass for source versions, audit and required jobs.** The Python, Node and Rust CLIs all reported 0.6.0. The manifests, lockfiles, consumer, citation, README, change log and runtime checks agreed. The unchanged publication audit on a clean Git archive reported **0 findings across 1,092 locations** and 884 unique contents. No native binary extensions were present.

The [4 CI and 13 distribution jobs](RUNS.md) passed on this candidate. We checked installation steps and 22 artifact records with GitHub-reported digests. GitHub denied direct download of the distribution ZIPs. The independent review does not certify their contents or Neon's separately reported registry archive hashes. No release, tag, merge, or package publication is part of this evaluation.

## Scope of the win count

The [302 wins](../../README.md) belong to `23155a0` against other engines. That study timed 248 Direct or already-converted SKV comparisons and 54 setup-plus-four-call comparisons. Charging conversion or measuring a later call alone produced [other slower timings](../../LOSSES.md) on that very same build. This review compares Skarve versions and layout choices. It adds no external wins or losses.

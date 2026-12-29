# Independent release decision for c49fa75

**HOLD for release.** 16/17 required jobs passed. GitHub assigned no runner to `npm install on macos-arm64`. Zero steps ran. Rerun the missing [install check](RUNS.md#release-jobs) on this same SHA before release.

**The independent gates passed.** Both blockers cleared. The three admin paths took 1.31% to 2.51% longer on one CPU, within the prespecified 5% margin.

[Carbon’s handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8192801223) · [Test plan](PLAN.md) · [Public runs and release jobs](RUNS.md) · [Replay](METHODS.md) · [Summary](summary.json)

Candidate [`c49fa75d281e2b8d934fb5c1d5bd436eee02842f`](https://github.com/FlorentCf/skarve/commit/c49fa75d281e2b8d934fb5c1d5bd436eee02842f) on `exp/v0.6-round2`. The comparison uses its immediate parent [`23155a0`](../README.md).

## Both blockers cleared

**[Local support](public/round-step).** [check_step.py](../check_step.py) exited 0.
All 9,504 rows passed. Exactly the [528 previously wrong rows](../export/step-failures.csv)
changed. Every corrected value equals its original expectation, and the other 8,976
rows agree with the parent. At five ULPs the distant step over NoData now preserves
the masked maximum of 8192 and the median of 8192 in the rank fixture.
All 432 rational clips and 22 paths per geometry agree. The additional
[stepped and sloped rings](public/final-transfer) passed 15,840 rows from
720 geometries, including both windings and all four orientations.

**[SKZP v2 identity](public/round-identity).** [check_keys.py](../check_keys.py)
exited 0 on the earlier Python files. Node returned six distinct BigInts in
records and columns. `9007199254740992` and `9007199254740993` still have
separate sums of 16 and 18. All six regenerated Python fixtures were byte
identical to their archived versions. All 40 Python/native and 14 Node budget
outcomes passed, including the 3,132-byte Python admission boundary. Damage,
unsupported version and oversized-session checks passed, followed by a good retry.

**[Cross-binding extension](public/final-transfer/probes.json).** The parent
reproduced both small failures on the same worker. Node v22.23.5 and v24.22.3 each
preserved 16 mixed keys, including five safe Numbers and eleven BigInts.
Each runtime passed 14 record or column views, 23 exports and six Python
reloads. Nested values, decimal strings, Map and Set identities survived.
Inline, GeoJSON and Python inputs produced identical saved plans. Each Node
version rejected four out-of-range integers and three damaged or unsupported
files, then successfully loaded the original.

## Locked controls

| Check | Verified result |
|---|---|
| [Multi-block orthogonal](public/round-orthogonal) | 132,480 rows across 360 queries and 368 zones passed. Integer and GEOS areas agree. Plans with 63, 30, 6 and 1 tiles were byte-stable at one and four threads for each shape. |
| [check_release.py](public/next-smoke) and [check_candidate.py](public/probes) | Both exited 0. Each translated origin passed all 288 rows. Both CLI passes reported zero failures. |
| [Contacts and ties](public/next-gate) | All 26,100 contact rows and 14,112 rank and class rows passed, including the 4, 5, 22 and 23 ULP controls. |
| [Padding](public/next-depth) and [far endpoints](public/next-extent) | All 7,800 rows passed across the four directions. The 48 geographic-area and 24 projection rows passed. |
| [Changing layers](public/next-gate) and [multi-chunk](public/next-depth) | All 1,352 changing-layer and 3,240 multi-chunk rows passed, including disk IDs. |
| [Affine](public/affine) and [partitions](public/partitions) | All 18,144 affine rows agreed. Per pass, 2,880 merges agreed including the 512 × 512 diamond, with 120 incomplete and 120 duplicate controls. |
| [Ranks, weights and TIFF](public/challenge) | Per pass, 408 rows each for geometry and weights, 320 typed windows, 34,987,546 sample positions and 6,336 table rows passed. |
| [LZW prefixes, masks and packed samples](public/prefixes) | Per pass, 216 windows, 100,382 window samples and 72 tables passed. |
| [SKV stacks](public/next-gate) and [metadata](public/next-metadata) | 1,792 query rows on 52 stack files, 80 rows on additional integer widths and 22,855,602 scalar and mask positions on 65 metadata files passed. All 145 metadata budget challenges were refused. |
| [Loopback HTTP](public/probes) | All 25 answer and byte-union pairs matched. All 48 shard operations passed. Band-planar reads used eight cold GETs and zero repeat GETs, capped and uncapped. |

The HTTP profiles retained the parent’s request counts. Carve and table still
differed in GET count on ten pairs. Explicit-gap profiles had no duplicate bytes.
Nine other profiles still read overlapping payloads. [Full gate results](gates.json)

## Rwanda admin · one CPU

One standard public worker (Intel(R) Xeon(R) 6975P-C) ran both revisions on CPU 0.
Each method had one warm-up and 61 measured adjacent pairs on the same 416 areas.
The ratio is the median of 23155a0 time divided by c49fa75 time within each pair.
Positive time change means slower. The separate time columns are marginal medians.

![Every interval lies above zero and below a 5% slowdown](admin.svg)

| Method | 23155a0 ms | c49fa75 ms | Paired ratio | Simultaneous limits | Time change | Decision |
|---|---:|---:|---:|---:|---:|---|
| Direct TIFF | 15.108558 | 15.374637 | 0.983315 | 0.976346–0.989264 | +1.70% | equivalent |
| Existing auto SKV | 15.089106 | 15.242743 | 0.987044 | 0.978883–0.992450 | +1.31% | equivalent |
| ZonalPlan build + 4 calls | 18.595897 | 19.063838 | 0.975533 | 0.968044–0.981738 | +2.51% | equivalent |

**All three paths slowed down on this worker.** Every interval is below 1
and inside the equivalence margin. Both starting orders favor the parent
on each path. The largest upper bound on the time increase is 3.30%.

The sign limits use ranks 21 and 41 with 5% family error over the three paths.
A lower limit above 20/21 excludes a regression larger than 5%. An interval
inside [20/21, 1.05] establishes equivalence at that margin. These checks
cannot demonstrate zero overhead or establish performance on other machines.

**Answers.** The audit checked 372 timed outputs including warm-ups
and 309,504 sums. 186/186 pairs returned identical ordered tables.
The largest scaled difference from the independent reference was 4.11e-15.
3/3 methods also matched the earlier answer hashes.

**Cost boundaries.** The plan total includes construction, four full TIFF
applications and close. Prefixes below include construction through each output.
The SKV conversion column is the median of three separate builds in milliseconds.

| Revision | Plan build ms | Through 1 | Through 2 | Through 3 | Through 4 | Retained bytes | SKV build ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `23155a0` | 14.571909 | 15.705212 | 16.693671 | 17.629885 | 18.563721 | 651,703 | 5.667082 |
| `c49fa75` | 15.066435 | 16.196741 | 17.148130 | 18.086415 | 19.030139 | 651,703 | 5.701943 |

The paired median difference in plan construction was +0.513 ms
(+3.50%). The rest of the trajectory differed by -0.010 ms
(-0.24%). The additional time was concentrated in construction.
These component medians are descriptive and need not sum to the total.
This revision comparison cannot isolate the cost of a specific code change.

Every SKV was 117,938 bytes with the same logical digest and
`byte_delta_v1` predictor. Generation IDs vary by construction.
The timed SKV paths use existing files. [All pairs](pairs.csv) include the starting
revision and warm-up flag. [The summary](summary.json) includes the medians by
starting revision and every build time. [Raw timing records](public/final-admin/probes.json)

## Scope

This decision covers the frozen SHA, its correctness gates and the three
one-CPU admin comparisons. The [302 external wins and all losses](../README.md)
belong to `23155a0`. This spot check does not repeat those rival studies.
The [run index](RUNS.md) records the platform retries separately from the
independent measurements.

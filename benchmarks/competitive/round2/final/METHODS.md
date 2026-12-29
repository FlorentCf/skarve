# How to verify c49fa75

[Decision](README.md) · [Plan recorded before timing](PLAN.md) · [Run index](RUNS.md) · [Paired clocks](pairs.csv) · [Prior protocol](../METHODS.md)

## Offline replay

Start with a full clone of the evaluation branch with Git history and the
candidate objects. A shallow or single-branch checkout may omit them. From
the root with Git and Python 3.12, run

```bash
git switch codex/competitive-evaluation
python -BS benchmarks/competitive/round2/final/test_final.py
python -BS benchmarks/competitive/round2/final/replay.py
```

[Replay](replay.py) works offline without an engine or third-party packages.
It checks the handoff, the sole parent, release jobs, frozen driver files,
input and answer digests, public study receipts, paired schedule, CPU
affinity and actual library mappings. It recomputes the verdict and rebuilds
the reports in a temporary directory, then compares them byte for byte.
Use `--emit /tmp/new-name` for a new copy outside the checkout.
The [full gate scores](gates.json) describe this standard-library pass.
The independent typed-buffer regeneration uses NumPy and is a separate
check. Run it and the archive checks with

```bash
python -B benchmarks/competitive/round2/final/controls.py --arrays
python -BS benchmarks/competitive/round2/replay.py
python -BS benchmarks/competitive/v06/verify.py
python -BS benchmarks/competitive/verify_study.py
```

## Source and gate order

[The handoff](handoff.json) binds the exact tree to the owner's
[PR comment](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8192801223).
[The CI check](release_gate.py) requires all four platform jobs and all
thirteen distribution jobs on this SHA. Dependency review is optional
on manual dispatch. The [queue record](queue.json) preserves earlier
failed attempts separately. It includes the zero-step jobs that GitHub
could not assign and the skipped dependent matrix.

The [workflow](../../../../.github/workflows/benchmark-sota.yml) guards both
study and readback with public visibility and selects standard GitHub-hosted
Ubuntu 24.04. Each source run built from the full engine object. The
evaluation branch supplied the drivers. The original five panels started
on the existing evaluation tip. The [plan](PLAN.md) was committed before
the following ten panels. The [timing schedule](schedule.py) was committed
before any performance dispatch. A separate public workflow
downloaded each artifact, checked its digest and reported hashes of the
recovered files. [Offline validation](../../public_ledger.py) checks
those hashes again. [Provenance](provenance_final.py) requires the last
correctness readback to precede the timing dispatch. The public study names
and driver revisions are recorded in [the run index](RUNS.md).
Earlier engine objects, matrices, scoring scripts and results are unchanged.

* [Locked replay](locked_final.py) sets the in-process target for the
  archived panels. It keeps the original seed and `3071aa4` backward-read
  control. [Scoring](controls.py) verifies the archived independent
  probes and rejects missing native IDs. In particular it joins the
  [528 original errors](../export/step-failures.csv) on axis, role, path and
  key, matching each old value and each corrected expectation.
* [The small integer reproducer](../check_keys.py) uses the **old** Python
  files and the **new** Node module. The full identity run independently
  writes all six fixtures. The [decoder](../identity_review.py) reads the
  signed and unsigned 64-bit tags and values directly. Comparing only the
  statistics would miss the collision.
* [Transfer controls](transfer.py) rebuild the parent and reproduce both
  earlier failures on the same host as the added cases. [The fixtures](cases.py)
  include several horizontal steps, oblique remote edges and slopes through
  the valid column. Both windings and all four orientations run on the
  original TIFF samples. The two locally sloped variants use k ≥ 6 so both
  endpoints exceed four ULPs. [Rational clipping](../support_oracle.py)
  supplies the area reference. The snap rule is applied only on the tested
  grid. These are exact checks for those geometries.
* [The Node probe](mixed.mjs) constructs wide in-memory keys from decimal
  digits without parsing them into doubles. The native file path instead
  reads GeoJSON with integer tokens. The diagnostic encodes each actual
  BigInt as an object holding its digits, leaving strings, safe Numbers
  and nulls distinct. Typed statistic arrays become indexed objects in
  the diagnostic JSON. [The verifier](transfer_review.py) checks their
  complete index set before reconstructing rows and checks every identity
  column by native type. It parses the actual output files with exact
  integer support including nested CSV cells. No ordinary JavaScript
  JSON parser is assumed to recover unsafe integer tokens losslessly.
  The independent mixed suite uses Node 22 and 24, the versions present on
  the worker. The separate [candidate CI](https://github.com/FlorentCf/skarve/blob/c49fa75d281e2b8d934fb5c1d5bd436eee02842f/.github/workflows/ci.yml#L31-L34)
  specifies Node 20 for its own [binding tests](https://github.com/FlorentCf/skarve/blob/c49fa75d281e2b8d934fb5c1d5bd436eee02842f/bindings/node/zonal.test.mjs#L840-L927).

## Cost and decision

[The timing driver](speed.py) uses the [archived worker](../../worker.py)
and [plan lifecycle](../../v06/lifecycle.py). Both revisions share a
Rwanda population TIFF, its auxiliary metadata, the ordered set of 416
admin features and the planar reference. The two processes per method
each load one shared library and run sequentially on CPU 0. The worker
records its live mapping and checks that input handles are closed. Imports
and conversion are outside the query times. File caches are warm after
one unscored round. Each plan trial includes reading the zones, preparation,
four sequential applications to the same TIFF, producing all four tables
and closing the plan. The four prefix times are cumulative. The last prefix
precedes cleanup. All output checks are outside the engine clock.

Both revisions build three automatic SKVs each. The third of each supplies
the query input. [The engine](https://github.com/FlorentCf/skarve/blob/c49fa75d281e2b8d934fb5c1d5bd436eee02842f/src/skv.rs#L4490-L4501)
mixes time, process ID and a sequence number into each SKV build ID.
Compare the logical digest, byte length, encoded size, chunking, predictor,
layout, codec and answers. Retain the distinct file hashes. SKZP v2 plan
files have separate byte-stability checks.

The [schedule](schedule.py) shuffles method order in each of 61 measured
rounds, keeping the two versions adjacent. For each method, one version
starts 30 times and the other 31. Replicate 0 is warm-up and remains in
the answer audit. The [scorer](speed_review.py) requires complete ordered
keys, a matching table digest and the registered sum tolerance against the
reference. We also compare both revisions directly, and with the archived
answer digests. No timing pair is removed or replaced.

Use the median of 61 within-round ratios of parent time divided by
candidate time. A ratio above 1 favors the candidate. A time change in
percent is 100 × (1 / ratio − 1). The two marginal medians need not yield
the paired estimate. The three two-sided sign intervals use a family
error budget of 0.05, with 0.05/3 per method. Exact binomial tails give
ranks 21 and 41 in sorted order. The [rational recount](../../v06/recount.py)
and [independent interval code](../../inference.py) must agree.
A lower limit above 20/21 excludes a regression larger than 5%. An upper
limit below 20/21 supports such a regression. Intervals wholly within
[20/21, 1.05] meet the equivalence criterion. These are within-run limits
on warm timing pairs, without an estimate of variation across machines.
Conversion, prefix times and the split by starting order are descriptive.
After observing the total timings we also split plan time into construction
and the remainder, including cleanup. Each change uses the median of
candidate minus parent milliseconds or of their relative changes inside
the original pairs. No component or CPU-time comparison changes the
decision. The two revisions differ in the coverage code and binding paths.
An end-to-end difference cannot be attributed to one function.

## Fresh collection

Use the [public collection procedure](../../v06/METHODS.md#collect-another-sample)
on `codex/competitive-evaluation` with
`object=c49fa75d281e2b8d934fb5c1d5bd436eee02842f`.
For every filter use `study`, then `review-study` with its source run ID
and the part count from the source notice. Keep new receipts in a separate
directory. Each dispatch has its own identity and a repeat cannot recreate
the original hardware allocation or elapsed times.

| Phase | Filters |
|---|---|
| Original | `probes`, `challenge`, `affine`, `partitions`, `prefixes` |
| Experimental controls | `next-gate`, `next-depth`, `next-extent`, `next-metadata`, `next-smoke` |
| Second round | `round-step`, `round-identity`, `round-orthogonal` |
| Additional paired controls | `final-transfer` |
| After all 14 readbacks | `final-admin` |

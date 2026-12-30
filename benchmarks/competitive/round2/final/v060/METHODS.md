# Reproduce the independent v0.6.0 verification

[Plan](PLAN.md) · [Follow-up rule](FOLLOWUP.md) · [Public evidence](RUNS.md) · [Results](README.md) · [HTTP](REMOTE.md) · [Layout comparisons](LAYOUTS.md)

## Audit the stored results offline

Use a full Git checkout of `codex/competitive-evaluation` with LF line endings and the candidate and ancestor objects available locally. Run the following in the repository root with Python 3.12 or later. A shallow checkout can lack the objects used to compare Git trees and driver revisions.

```sh
cd benchmarks/competitive/round2/final/v060
python -BS replay060.py
python -BS test_release060.py
python -BS provenance060.py
python -BS review060.py
python -BS remote_review.py
python -BS remote_review.py remote060
python -BS layout_score060.py
python -BS controls060.py --admin
python -BS signals060.py known belgium unseen
```

[Replay](replay060.py) checks the source archive, CI roster and driver history. It recovers the measurements, applies the original decision rules, regenerates 13 machine-readable reports and two Markdown reports in a temporary directory and compares them byte for byte. To inspect regenerated files use `python -BS replay060.py --emit /tmp/new-empty-location` with an unused path outside the repository. Neither command executes the candidate. A separate `python -B controls060.py --arrays` with NumPy regenerates typed buffers for the additional codec audit. The dashboard can be built and tested separately using the [dashboard instructions](../unified/README.md).

The original archive remains replayable. From the repository root use

```sh
python -BS benchmarks/competitive/round2/final/replay.py
python -BS benchmarks/competitive/round2/replay.py
python -BS benchmarks/competitive/v06/verify.py
python -BS benchmarks/competitive/verify_study.py
```

## What each record establishes

- [Pinned identities](candidate060.py) document the exact candidate, its parent, earlier approved control, failing control, original backward-read control, handoff and CI IDs. [Provenance](provenance060.py) checks the two-commit ancestry and compares the candidate archive to Git. It also recomputes the original holdout and registration digests and the targeted source publication audit.
- Every manual measurement used the repository's existing public-only `locked-study` workflow on a standard four-CPU GitHub-hosted Ubuntu runner. Each separate `study-review` job downloaded the corresponding artifact with digest checking. The [public ledger](../../../public_ledger.py) binds the source, candidate, receipt and all parts of the independent readback. The run IDs, archive digests, binary fingerprints and driver objects are in [runs.json](runs.json). All retained evidence comes from completed jobs. CPU budgets restrict the process and descendants. Each measured process checks its library mapping.
- [Controls](controls060.py) reuses the scoring code from the earlier signed-off study. The earlier `23155a0` failure remains a positive control for the two historical reproducers. The five compatibility panels read files from `3071aa4`. [HTTP cost replay](http.csv) compares all 65 first-pass open-policy records directly with `c49fa75`. [Complete gate scores](gates.json) include the additional geometries, nested integer bindings, admission and damage cases.
- [Version checks](version060.py) read the manifests, lockfiles, consumer dependency, citations, release notes, installation instructions and actual binary output. [Surface checks](surface060.py) use a separate [Rust caller](consumer.rs), a CLI matrix and 13 generated rasters. [The offline scalar oracle](review060.py) regenerates every sample and mask in reverse band order. A successful current read cannot hide a prior-reader failure. Each reader verifies SKV before reading.
- [Remote tests](REMOTE.md) run only against disposable loopback objects. The [parser correction](RECHECK.md) explains why both remote runs are retained.

The original HTTP measurements predate [the separate receipt entry point](record060.py). A compatibility test exposed that registering both release probes directly in the old single-library list changed its membership. This archive keeps the older list intact. The release recorder extends it only for these two studies and the shared reader checks the union. The [receipt tests](test_release060.py) read the original artifacts, round-trip a disposable fixture and reject unrelated studies. This registration change did not alter a measurement, receipt or historical decision.

## Timings and uncertainty

The signed-off predecessor is `c49fa75`. The intervening `c76e0bd` was never used as the timing baseline. Each worker builds both measured versions from their exact archives with the same locked Rust toolchain, release optimizations and `fast-codecs`. No time ratio crosses machines. A comparison uses **reference time divided by candidate time**, paired by round within a worker. Above 1 favors the candidate. The signed change in candidate time is `100 × (1 / median_ratio − 1)`. The displayed time columns are separate medians and may yield a different ratio.

**Admin.** Use the [prior schedule](../schedule.py) and [prior clock](../speed.py) on 416 areas, one discarded warm-up and 61 timed pairs. Swap the order of the adjacent engine calls in a seeded, balanced design. Include setup, four tables and cleanup in the plan result. Leave SKV conversion outside the existing-file query. Use two-sided exact sign intervals at family error 5% across three methods. Ranks 21 and 41 of the 61 ratios give the endpoints. Each lower bound must exceed 20/21. Each method must also match every independent and archived answer. [Pairs](pairs.csv) include the warm-ups, clearly marked.

**Stack layouts.** Reuse the [original zones and oracle](../../../v06/stacks.py), four band selections in requested order, the original one- and four-CPU budgets, and the same query clock. Three separately verified conversions per recipe and CPU budget supply a median build cost. Read the third file. SKV build IDs vary with the process and clock. Compare resolved layout, logical digest, encoded size, chunk counts and query answers. Measure 61 seeded rounds after one warm-up per worker process. The initial interval family contains 360 SKV comparisons. The 72 Direct controls form their own family. [The scorer](layout_score060.py) reports simultaneous and individual two-sided exact sign intervals. It validates every answer digest against the earlier stack study and the independent reference, with timestamps inside GeoPackage containers permitted to differ. The code names `rc-skv` and `rc-direct` identify `c49fa75` in this study.

**Fresh processes.** Selection uses all original paired medians below 20/21, including uncertain observations. Keep both records. [Recompute](fresh_score.py) one median per independently launched pair and treat launches as the units for the second interval. That analysis addresses sensitivity to which long-lived processes happened to start. A result on one Linux VM still cannot characterize all CPUs. The [follow-up protocol](FOLLOWUP.md) describes the denominator and escalation rule.

For each family of size `m` and sample count `n`, choose the largest one-based rank `k` with twice the lower binomial tail through `k − 1` no greater than `0.05 / m`. Use the ordered observations at `k` and `n + 1 − k`. A lower endpoint above 1.05 supports a win. An upper endpoint below 20/21 supports a loss. An interval wholly between the two bounds supports equivalence. The rest are inconclusive. For this archive the simultaneous endpoint ranks are 16 and 46 for SKV, 17 and 45 for Direct and 4 and 18 for the 25 comparisons repeated across 21 launches. The [sign calculations](../../../inference.py) are cross-checked against the separate [fraction-based recount](../../../v06/recount.py).

## Exploratory comparison

[Same edge as the previous build](diagnostic060.py) compares the new binary using the explicit prior recipe against the earlier automatic build on the same initial rounds. All 72 settings use the 256-pixel recipe that matches the previous file's byte count, predictor and logical digest. The intervals cover a separate family of 72 comparisons. This analysis was added after the initial results to investigate the Brussels store pattern. It cannot change a sign-off decision. [Per-reader measurements](readers.csv) summarize all eight readers including the two TIFF controls. CPU time is aggregate process time and logical reads can be satisfied by the file cache. A physical read count of zero does not mean zero data were needed.

## Remeasure on a public runner

Only the manually dispatched benchmark workflow is needed. A new measurement requires separate review and new receipts. Use each driver in [runs.json](runs.json) to reconstruct the environment. The current evaluation branch includes all these cases for future reruns. Dispatch the existing `benchmark-sota.yml` on that branch only, with `intensity=study`, `engine_sha=6f9049602db87bdf02b486204a801ac706319d21` and `filter` set to the study name. For example, from a checkout authorized for Actions in this public repository

```sh
gh workflow run benchmark-sota.yml --repo FlorentCf/skarve --ref codex/competitive-evaluation \
  -f intensity=study -f filter=surface060 \
  -f engine_sha=6f9049602db87bdf02b486204a801ac706319d21
```

Record the resulting run ID. Use the part count printed in the completed job's `Review parts` annotation as the review filter. Keep the same branch and engine SHA.

```sh
gh workflow run benchmark-sota.yml --repo FlorentCf/skarve --ref codex/competitive-evaluation \
  -f intensity=review-study -f filter="$PARTS" -f source_run="$SOURCE" \
  -f engine_sha=6f9049602db87bdf02b486204a801ac706319d21
python -BS benchmarks/competitive/public_ledger.py "$SOURCE" "$REVIEW" \
  6f9049602db87bdf02b486204a801ac706319d21 "$NEW_EVIDENCE_DIRECTORY"
```

Use the corrected study `remote-repeat` to verify the wire ETag field. The initial `remote060` artifacts remain tied to their original parser. To repeat the secondary analysis on the same initial signals, keep the published signal selections. To study a new set of signals, recompute and freeze a separate list first. Never overwrite this archive with another measurement.

## Reproduce the Brussels trade-off

Use the two [Belgian drivers](RUNS.md) and their published selections. For a fresh measurement start with `filter=layout-belgium`, then use `filter=fresh-belgium` for independent process pairs. Each job builds `c49fa75` and `6f90496` on the same worker. The [original source checks](../../../v06/stacks.py) enforce the byte hashes of the WorldPop 20-band image, GeoJSON and reference answer, the zone order and the CRS. The [study](layout060.py) calls the same table reader with the same metrics and band ordering as the earlier study.

1. Select `brussels_20_stores`, the 256-zone sum on the Belgian 2,796 × 2,286 Float32 grid. The one-based selections are `[20]`, `[1,2,3,4]`, `[20,1,14,7]` and all bands in order. Compare on one and four CPUs.
2. Contrast `default` and `rc-skv` in [layouts.csv](layouts.csv), then inspect the corresponding `delta256` rows. For the control that keeps the old physical recipe on the new binary, use [edge256.csv](edge256.csv). The full measurements are in [the initial record](public/layout-belgium/probes.json) and [the repetition](public/fresh-belgium/probes.json).
3. For the confirmed subset, keep the same-case and same-budget comparisons in [signals.csv](signals.csv). Look at both the repeat interval and the fraction of launches slower by over 5%. The other comparisons in that file include those with uncertain limits and those against different fixed choices.

To inspect the physical difference separately on an existing copy of the input, these two commands on the measured candidate create equivalent representations of the source samples. Use fresh output filenames. CLI compilation by itself does not reproduce the timing experiment.

```sh
skarve compile worldpop_bel_20band.tif --output automatic.skv
skarve compile worldpop_bel_20band.tif --output fixed256.skv \
  --chunk-edge 256 --predictor byte_delta_v1 --codec deflate --band-group 4 --payload-layout band
```

# Reproduce the 8a91b07 review

[Decision](README.md) · [Study plan](PLAN.md) · [Repeat rules](FOLLOWUP.md) · [Measurements and reviews](RUNS.md) · [Dashboard](../../../unified/README.md)

## Check the archived measurements offline

The [fixed-edge recorder](record_fixed.py) keeps `remote-128` separate from the two original HTTP probes on `6f90496`. The shared reader accepts all three studies. Archived measurements retain their original driver revisions and receipts. [The offline tests](test_retest.py) verify the fixed-edge receipt, isolated writer and restoration of the original probe list.

Use the full history of `codex/competitive-evaluation` with LF line endings and the candidate and ancestor Git objects present. Use Python 3.12 or later. These commands start in the repository root. They neither build nor call Skarve.

```sh
cd benchmarks/competitive/round2/final/v060/subset/retest
python -BS test_retest.py
python -BS receipts.py --audit
python -BS replay_retest.py
python -BS audit_pairs.py
```

[The replay](replay_retest.py) verifies the release records, extracts the actual source tree for its publication audit, checks the public jobs, recomputes answers and timing decisions from their receipts, and compares the rebuilt JSON, CSV and Markdown files byte for byte. With NumPy available, run `python -B replay_retest.py --arrays` as a separate check of the additional array and integer-overlap oracles. Only the console records this choice. To inspect regenerated data separately, append `--emit` and a **new directory outside the repository**. [The independent arithmetic check](audit_pairs.py) uses the standard library and the trial records directly. It accepts that directory as an optional positional argument and does not import the scoring code.

The [source review](CHECKS.md#remaining-source-question) is a human assessment. Replay binds it to the reviewed object and checks the six terminal advances still occur in the named functions. It does not infer a storage contract from returned numbers. A new source revision needs a new review. The [dashboard build](../../../unified/build.py) reads the archived decisions, checks the worker identities and independently recomputes the target distributions for display.

## Which versions ran

| Role | Object |
|---|---|
| [Candidate](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8226682483) | `8a91b079d5c5652b2430c2292e8ede65ce8dfb0c` |
| [Previous result](../README.md) and source parent | `516d5cc6d4847370806bf7aececb871689ce5e3e` |
| [Approved comparison build](../../../README.md) in every timing pair | `c49fa75d281e2b8d934fb5c1d5bd436eee02842f` |
| Starting evaluation branch | `d7a8b8e50c08a075c24ee6e57e5c707f4d3e63df` |
| [Correctness registration](https://github.com/FlorentCf/skarve/commit/b955b993f0312bbc521a58f22e11d08ac7fe9e38) | `b955b993f0312bbc521a58f22e11d08ac7fe9e38` |
| [Timing registration](https://github.com/FlorentCf/skarve/commit/5de68c0d442c094e88dd22407a345e7f7cd248ba) | `5de68c0d442c094e88dd22407a345e7f7cd248ba` |

[The run ledger](runs.json) identifies each measurement, its separate read-only review, both evaluation commits, CPU, binary digests, timestamps and original artifact digest. The first five diagnostics used the starting evaluation branch. [The driver](driver.py) imports the original studies in fresh interpreters and binds them to the new SHA. The controls retain the original backreads against `3071aa4` and both expected failures on `23155a0`. [The provenance check](receipts.py) verifies the CI and packaging histories, candidate ancestry, unchanged historical files, identical measurement workflow and binary mappings. The distribution review checks artifact names, sizes and digests reported by GitHub. It does not reinstall the packages or reproduce builds for the other operating systems.

The 20 correctness studies and their artifact reviews precede any timing study. [CHECKS.md](CHECKS.md) gives details. [The independent oracle](span_oracle.py) computes rational area weights, including on the last pixel of interleaved tiles. [The scorer](span_score.py) checks public outputs and both directions across the 512-pixel rule. [The HTTP comparison](REMOTE.md) uses the corrected parser on the same COG and two SKV layouts. Verified digests bind the public records even after the runner artifacts expire.

## Reconstruct the clocks

1. **Rwanda admin** uses [the locked schedule](../../../schedule.py) on one CPU over 416 areas. Each method gets one warm-up followed by 61 measured pairs. The Direct and existing SKV clocks end at the result table. Plan time includes construction, four calls and cleanup. Keep conversion times separate and check the six generated files. All calls, including the warm-ups, have answer checks.
2. **Screen** the [same nine stacks](../../../../../v06/stacks.py). Cross four band selections with one and four CPUs for each input. The Belgium raster is 2,796 × 2,286 Float32 with 20 bands, using 256 store areas or one polygon at each of two scales. Its selections are `[20]`, `[1,2,3,4]`, `[20,1,14,7]` and all bands in order. Other band lists are in [layouts.csv](layouts.csv). Use three conversions per recipe and the third verified file for timing. The [eight readers](../../layout060.py) include the two Direct paths, both SKV defaults, explicit auto and three fixed layouts on the candidate. Keep a warm-up and 61 measured rounds per reader. Check assigned CPUs, record order, identities, fields, masks, byte counts and physical layouts. The first pass conditions on one long-lived process per reader.
3. **Select the repeats** by running `python -BS select_retest.py controls belgium known unseen`. When the files exist this checks the selections without changing them. All 144 comparisons to the approved version, all 101 prior main repeats and every new initial slowdown over 5% enter the union. Record each [Belgium](signals-belgium.json), [known](signals-known.json) and [held-out](signals-unseen.json) list on the branch after reviewing that panel and before its repeat. The [store](stores/signals-belgium.json), [Direct](direct/signals-unseen.json) and [SKV](grid/signals-unseen.json) additional lists were fixed before any speed test.
4. **Restart the processes** on new public workers. [The original timing code](../../replicate060.py) alternates which build starts first and shuffles the rounds using the registered seed. Each of 21 process pairs discards one warm-up and contributes the median of nine paired ratios. [The scorer](paired.py) rechecks the order, assignments, answers and measurements. Separate milliseconds are medians, first within launches and then on each worker. The reported change uses matched ratios. The median of ratios can differ from the ratio of the two medians.
5. **Account for uncertainty.** Use reference time divided by candidate time. Convert the median ratio `r` to a time change of `100 × (1/r − 1)` percent. Reverse the ratio endpoints for a time interval. For `n` observations and `m` tests use the largest one-based rank `k` with twice the fair binomial lower tail through `k − 1` at most `0.05/m`. Take ranks `k` and `n + 1 − k`. The families are three admin paths, 360 initial SKV comparisons, 72 initial Direct comparisons and the entire main selection. Use 24 per extra held-out worker. Use `m = 1` for a pointwise interval. The equal-edge comparison in [edge256.csv](edge256.csv) is exploratory.
6. **Decide each target** from three workers with equal weight. Combine 63 launch ratios for the [Brussels checks](stores.csv) with ranks 22 and 42, or the [eight earlier losses](margins.csv) with ranks 21 and 43. The lower ratio bound and every worker median must exceed `20/21`. Report unresolved margins even where there is no confirmed loss. The [loss ledger](ledger.csv) also flags each setting confirmed by its main repeat or by both extra workers, counting the overlap once. A different fixed layout can win without showing a version regression. See [the full decision rules](FOLLOWUP.md).
7. **Inspect costs** in [counters.csv](counters.csv). Linux logical reads include cached bytes. CPU time and logical reads can suggest where a change occurred. They cannot establish its cause or dismiss a timed loss. Timing intervals apply to these inputs and runners. Shared infrastructure and worker-specific differences limit extrapolation to other machines.

## Replicate the initial layout gate

The first comparison to an explicit matching layout and the first one-byte version comparison retain their own release rule. [A supplementary plan](STABILITY.md) was fixed at `f7e98ddc0e10246efafc911b1a85e63cffd6c812` after observing the byte spread comparison. For each panel triggering a first-pass gate, use its unmodified `layout-` job and review twice more. Keep the two ledgers in `stability/a` and `stability/b`. [The stability check](stability_retest.py) validates their schedules, binary identity, driver code and measurement order. [Results](STABILITY_RESULTS.md) include all additional losses. They cannot change the primary decision.

## Run an independent public replication

Use the manual `benchmark-sota.yml` workflow in the public repository on standard GitHub-hosted Ubuntu. Start in the repository root for these commands. A new run supplies new evidence. Keep it separate from the archived files. Example for the Belgium measurement and review follows.

```sh
CANDIDATE=8a91b079d5c5652b2430c2292e8ede65ce8dfb0c
gh workflow run benchmark-sota.yml --repo FlorentCf/skarve --ref codex/competitive-evaluation \
  -f intensity=study -f filter=layout-belgium -f engine_sha="$CANDIDATE"
```

Set `SOURCE` to its run ID and `PARTS` to the completed job’s `Review parts` annotation. After the following review succeeds, set `REVIEW` to its ID and use an empty directory for `NEW_EVIDENCE_DIRECTORY`.

```sh
gh workflow run benchmark-sota.yml --repo FlorentCf/skarve --ref codex/competitive-evaluation \
  -f intensity=review-study -f filter="$PARTS" -f source_run="$SOURCE" -f engine_sha="$CANDIDATE"
python -BS benchmarks/competitive/public_ledger.py "$SOURCE" "$REVIEW" "$CANDIDATE" "$NEW_EVIDENCE_DIRECTORY"
```

Use the study names in [RUNS.md](RUNS.md) for the other jobs. The Brussels repeats use `fresh-belgium`, `fresh-stores-a` and `fresh-stores-b`. The held-out panel uses `fresh-unseen`, `fresh-direct-a`, `fresh-direct-b`, `fresh-grid-a` and `fresh-grid-b`. The known inputs use `fresh-known`. All nine repeat jobs have separate measurements and reviews. This selection replicates the frozen release questions. For a replacement SHA repeat the handoff, control checks and selection process separately.

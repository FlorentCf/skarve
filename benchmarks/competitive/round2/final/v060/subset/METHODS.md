# Reproduce the independent recheck

[Decision](README.md) · [Initial plan](PLAN.md) · [Fresh launch design](FOLLOWUP.md) · [Worker ledger](RUNS.md) · [Layout results](LAYOUTS.md) · [Dashboard](../../unified/README.md)

## Offline replay

Use the complete Git history of `codex/competitive-evaluation` with LF line endings and the candidate and ancestor objects available locally. From the repository root, with Python 3.12 or later, run the following.

```sh
cd benchmarks/competitive/round2/final/v060/subset
python -BS replay516.py
python -BS test_subset.py
```

[Replay](replay516.py) validates the handoff, distribution records, engine archive, CI history, study order, driver revisions and public review records. It rebuilds the measurements from the retained data, recomputes the verdict and byte-compares every machine export and the six generated reports. No engine execution or network connection is required. With NumPy available, also run `python -B replay516.py --arrays` to reconstruct the additional array and integer-overlap oracles. The console reports `array_replay` for that invocation. The gate export contains the same measurements in either mode. The verifier checks the run-mode flag before omitting it from that file. Use `--emit` with a new directory outside the checkout to inspect regenerated exports without writing the archive.

For individual checks use the following in the same directory.

```sh
python -BS provenance516.py --audit
python -BS review516.py
python -BS query_review.py
python -BS select516.py belgium known unseen stores
```

The original reviews have separate entry points. Run these from the repository root.

```sh
python -BS benchmarks/competitive/round2/final/v060/replay060.py
python -BS benchmarks/competitive/round2/final/replay.py
python -BS benchmarks/competitive/round2/replay.py
python -BS benchmarks/competitive/v06/verify.py
python -BS benchmarks/competitive/verify_study.py
```

## Controls

[The immutable objects](candidate516.py) are the supplied SHA, its held parent `6f90496` and the approved baseline `c49fa75`. The approved build sits two commits before that parent. [The release controls](../controls060.py) also compare backward reads with `3071aa4` and require both old reproducers to fail on `23155a0`. The first five measurements reuse the original diagnostics at the prior evaluation tip. The newer studies import the original drivers in a fresh interpreter, overriding the candidate ID without editing those files. Independent review checks both binary digests and raw measurement mappings.

[The 14 correctness controls](review516.py), the [surface checks](../surface060.py), the [corrected HTTP test](../RECHECK.md) and the [local-file study](LOCAL.md) completed before the initial measurements of speed. A separate [application check](QUERY.md) followed the observed difference inside a low-level Rust callback. The first panel retained the answers, control failures, mask and pixel checks and native budgets. The application check tests real Python and Node call boundaries. Both have veto power.

## Timings

- Reuse the [one-CPU admin schedule](../../schedule.py) and [clock](../../speed.py). For each of three methods, the two versions make adjacent calls on 416 areas in a seeded, balanced order. Keep the warm-up for answer checks. Use 61 measured paired ratios. The plan clock includes setup, four calls and cleanup. The SKV query clock starts with the file already built. Record conversion separately and verify all six single-band files.
- Reuse [the original stack references](../../../../v06/stacks.py) and [eight readers](../layout060.py). The 2,796 × 2,286 Belgian Float32 grid has 20 bands. Stores uses 256 areas. The 3 km and 30 km cases each use one. The one-based selections are `[20]`, `[1,2,3,4]`, `[20,1,14,7]` and all bands in order. Other panels use the registered band lists for that input. Use one and four CPUs, three builds per recipe, the third verified file for timing, one warm-up and 61 measured rounds per reader. Test Direct on both builds, the old auto SKV and the new default, explicit auto, delta128, delta256 and band256. Check each answer, order, CPU assignment, binary mapping, mask, physical recipe and byte count. One long-lived process per reader makes these initial intervals conditional on that process.
- Repeat on new workers, using [the original fresh-process clock](../replicate060.py) and [the new selection](select516.py). Each launch yields one median of nine paired ratios after one excluded warm-up. Alternate the first process. The [verifier](repeats516.py) reconstructs build order, files, process order, per-round shuffles, independently checked answer digests, CPU use and per-launch medians. Keep each worker's time columns separate. A shared physical edge and digest provide a layout control. Different SKV build IDs prevent full file hash equality.
- For each contrast, divide the reference time by the candidate time **within each pair**. The median is the speed ratio. Invert it, subtract one and multiply by 100 for the change in elapsed time. The two time columns are separate medians. Ratios above 1 favor the candidate. A supported win requires the lower bound above 1.05. A supported loss requires the upper bound below 20/21. Equivalence requires the whole interval inside the band. Everything else is uncertain. Excluding a 5% slowdown uses a strict lower bound above 20/21.
- For `n` ordered ratios and `m` comparisons, use the largest one-based rank `k` with twice the fair binomial lower tail through `k−1` no greater than `0.05/m`. Take observations `k` and `n+1−k`. Inspect both pointwise and simultaneous limits. The families are three admin paths, 360 initial SKV comparisons, 72 initial Direct comparisons and the complete main repeat selection. The separate exploratory comparison of both versions at edge 256 has 72 settings. The four primary Brussels gates have 63 launch pairs each, 21 per worker. They also require all three worker medians to clear the margin individually. See [the decision rule](FOLLOWUP.md).
- After the first held-out worker measured six Direct losses, the [additional Direct plan](DIRECT.md) registered two more workers before the main repeat completed. Both used all 24 Direct settings on those three images. [Diagnostics](diagnose516.py) also compare logical bytes, CPU, RSS and physical read counts on each process pair. The two additional screens can add a hold when both confirm the same loss. The [parent comparison](parent-direct.csv) replays the original worker’s process summaries after checking the common baseline binary, rasters, geometry and reference hashes. Logical reads come from Linux process `rchar` counters, which include data returned from the page cache. They cannot overturn a loss on the main repeat. See [the full Direct results](DIRECT_RESULTS.md).
- After reading the 36 main held-out results, [register](replication/registration.json) two more runs of that exact panel. Use `fresh-unseen`, preserving all 36 selections and the 101-comparison bounds. [Check both](portability516.py) separately. These descriptive results cannot remove or add a reason to hold the candidate. The [full report](PORTABILITY.md) lists every disagreement.
- The [loss ledger](LOSSES.md) joins the initial, main and four additional held-out worker results by method, reference, workload, band selection and CPU count. [Reconciliation](losses516.py) takes the union of main losses and agreements on both A and B. It keeps C and D visible without adding to that set. Alternative physical recipes have their own count.
- All panels concern Skarve versions and settings. Do not add them to the historical [302 comparisons with other tools](../../../README.md).

## Repeat a public measurement

The worker and review IDs and exact evaluation revisions are in [runs.json](runs.json). The only required workflow is the repository's manual public benchmark on ordinary GitHub-hosted Ubuntu. The branch now contains the complete selection. A rerun creates new observations and needs new receipts. Keep them separate from this archive.

```sh
gh workflow run benchmark-sota.yml --repo FlorentCf/skarve --ref codex/competitive-evaluation \
  -f intensity=study -f filter=layout-belgium \
  -f engine_sha=516d5cc6d4847370806bf7aececb871689ce5e3e
```

Use the new run ID as `SOURCE` and the completed job's `Review parts` annotation as `PARTS`. Dispatch the review. Then use its new run ID as `REVIEW` with a separate output directory.

```sh
gh workflow run benchmark-sota.yml --repo FlorentCf/skarve --ref codex/competitive-evaluation \
  -f intensity=review-study -f filter="$PARTS" -f source_run="$SOURCE" \
  -f engine_sha=516d5cc6d4847370806bf7aececb871689ce5e3e
python -BS benchmarks/competitive/public_ledger.py "$SOURCE" "$REVIEW" \
  516d5cc6d4847370806bf7aececb871689ce5e3e "$NEW_EVIDENCE_DIRECTORY"
```

Use the same steps with `fresh-belgium`, `fresh-stores-a` and `fresh-stores-b` after the initial worker and review. For a replication of these observations, use the committed [main selection](signals-belgium.json) and [two supplemental selections](stores/signals-belgium.json). A new investigation with a different candidate requires a separate handoff and recomputed selection.

Use `fresh-direct-a` and `fresh-direct-b` for the two [supplemental Direct panels](direct/signals-unseen.json) after `layout-unseen` and its review.

The two additional checks on the full held-out panel use the unchanged `fresh-unseen` command with separate ledger roots `replication/a` and `replication/b`. Each root contains the worker’s own `fresh-unseen` records. In the [run ledger](RUNS.md), `unseen-check-a` and `unseen-check-b` correspond to C and D in the reports. A and B in those reports are the earlier Direct-only workers `fresh-direct-a` and `fresh-direct-b`.

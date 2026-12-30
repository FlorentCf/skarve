# Reproduce the cursor review

[Decision](README.md) · [Plan](PLAN.md) · [Measurement and review IDs](RUNS.md) · [Worker records](runs.json) · [Original clocks and formulas](../METHODS.md)

## Offline checks

Use a complete, clean history of `codex/competitive-evaluation` with the candidate and ancestor Git objects present. Start at the repository root with LF line endings and Python 3.12 or later.

```sh
cd benchmarks/competitive/round2/final/v060/subset/retest/cursor
python -BS source_cursor.py
python -BS manifest_diff.py
python -BS test_cursor.py
python -BS cursor_receipts.py --audit
python -BS cursor_pairs.py controls belgium known unseen
python -BS cursor_replay.py
python -BS arithmetic.py
```

Run `python -BS reader_pairs.py` for an additional byte comparison of [the reader-level table](READERS.md) and [its series](reader-pairs.csv). This replays both the previous and current first-pass holds using the original trial files. The order and grouping of all samples must reproduce the published medians. To regenerate these two files separately, use `--emit` in a checkout with both outputs absent.

The [diagnostic receipt note](BINARIES.md) records two mismatches of the standalone CLI, which was outside the measured path. The replay reproduces those mismatches, then separately validates the two libraries, the live mappings and the exact records. It never substitutes the original CLI digest for the ones on the supplementary workers.

With NumPy installed, run `python -B cursor_replay.py --arrays` separately. Each replay writes the deterministic exports into a temporary directory, then byte-compares every generated file to the archive. Add `--emit` with a new directory outside the checkout to keep separate output. The arithmetic script checks the time pairs directly without importing the benchmark drivers. None of these commands build or run the engine.

[revision.py](revision.py) checks the source lineage and supplies the candidate and output directory for this process. [cursor_receipts.py](cursor_receipts.py) validates the handoff, the CI attempts, public metadata, recorded binary identities, order of measurement and review, the registered schedules and the workflow Git objects. [source_cursor.py](source_cursor.py) checks the reviewed source text and last-pixel offsets with a separate integer model. The model enumerates every nonempty span ending in the last pixel of four row lengths and two interleaved types. Each four-sample group must end within the last read. A residual sample must start at or before that read. Only an integer offset advances after the last sample. The model checks arithmetic on these fixtures. It does not instrument the compiled loops.

The [supplementary manifest comparison](manifest_diff.py) checks for dependency changes relative to the approved version, including external crate identities and checksums. This is a source comparison. It does not assess security advisories or inspect package archive contents.

## Unchanged controls and decisions

Keep the [20 correctness studies](../CHECKS.md) and [boundary oracle](../span_oracle.py) from the parent. Reuse the same instrumented workflows, answer checks, assigned CPUs and worker-local timings. The compatibility build is `c49fa75d281e2b8d934fb5c1d5bd436eee02842f`. The historical failures on `23155a0` and the backward reads with `3071aa4` keep their original role. Release tests use new records for this specific build.

The [original timing protocol](../METHODS.md#reconstruct-the-clocks) applies. [cursor_pairs.py](cursor_pairs.py) keeps all 178 earlier main comparisons plus the required version comparisons and newly observed first-pass slowdowns over 5%. The union is across the [Belgium](signals-belgium.json), [known](signals-known.json) and [held-out](signals-unseen.json) lists. Exact sign intervals adjust for the size of that union. Twenty-one launches of nine measured ratios each yield 21 observations, with one warm-up per process excluded. Construction and existing-file queries remain separate.

The three-worker margins use [the same simultaneous decision](../FOLLOWUP.md) on the same nine targets and five controls. All worker medians and the simultaneous interval must rule out a 5% slowdown. The initial gate, main repeat and two additional worker checks all retain their separate force. [STABILITY_RESULTS.md](STABILITY_RESULTS.md) follows the earlier first-pass failure. The [ledger](ledger.csv) preserves all 432 original contrasts, including any without a repeat. These are comparisons to another version or to another layout on the same candidate. External win counts stay with the [last full study](../../../../../README.md).

## Public remeasurement

Use the [manual workflow steps](../METHODS.md#run-an-independent-public-replication) and study names in [RUNS.md](RUNS.md). In both the measurement and review set `engine_sha` to `755a6a7d59b70385e6618553d69f1fdd4265665d`. Pass that same SHA to `public_ledger.py`. For example, from the repository root, initiate the original Belgium panel using the following command.

```sh
gh workflow run benchmark-sota.yml --repo FlorentCf/skarve --ref codex/competitive-evaluation \
  -f intensity=study -f filter=layout-belgium \
  -f engine_sha=755a6a7d59b70385e6618553d69f1fdd4265665d
```

Use a separate evidence directory for new runs. The committed lists reproduce these questions on a new worker. Preserve every attempt and each unpooled worker time.

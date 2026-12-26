# Which Skarve build was measured?

**The frozen evaluation target is [`0d5a4f5fad666730b296c27f612582a77b472988`](https://github.com/FlorentCf/skarve/commit/0d5a4f5fad666730b296c27f612582a77b472988).** Treat the measurements as preliminary for release decisions pending confirmation from the maintainer responsible for stabilization. The independent evaluation can fix a Git object and test it. It cannot confer release approval. A branch name, successful CI or a benchmark driver's revision cannot serve as that approval.

* [PR 20](https://github.com/FlorentCf/skarve/pull/20) pointed to this commit when the study began. [The handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8101014839) requested confirmation of the exact candidate. [Correctness and installed consumers](https://github.com/FlorentCf/skarve/actions/runs/51981378137) and [Wheels](https://github.com/FlorentCf/skarve/actions/runs/51981378104) passed. Their scope is separate from the competitive evidence.
* [Run 51970071655](https://github.com/FlorentCf/skarve/actions/runs/51970071655) is historical. The [difference from c526752](https://github.com/FlorentCf/skarve/compare/c5267523a764cad7b49e012fcf7677e799290418...0d5a4f5fad666730b296c27f612582a77b472988) touches the CRS, GeoTIFF, Zarr, in-memory, streaming and SKV paths. [51982597873](https://github.com/FlorentCf/skarve/actions/runs/51982597873) ran the old schedule on the evaluation target. [51988753607](https://github.com/FlorentCf/skarve/actions/runs/51988753607) has separate rigorous Belgian jobs.
* The [original registration](https://github.com/FlorentCf/skarve/tree/2f106f3738526b51fe4cb2eb767e5907008063b7/benchmarks/competitive) fixes the main workload definitions and protocol. [series.json](series.json) gives the individual driver commits. Public runner receipts record the workflow commit and the engine separately. [Decisions](DECISIONS.md) document subsequent diagnostic designs.
* The [local identity check](data/definitions/candidate.json) matched all 655 tracked files under the engine, native dependencies, headers, bindings and build inputs selected in [candidate.py](candidate.py) against the archive used to build the library and command. It matched their measured SHA-256 digests in [the local build manifest](env/local.json). The check covers tracked bytes in that inventory. External libraries, build directories, compiler state and extra files are outside it.
* The library and CLI use the normal release profile with `--locked --no-default-features --features fast-codecs`. A package build linked to GDAL, a locally optimized binary or a different Rust compiler can give different results. Do not expect a rebuild at another path to have identical binary digests.

## Verification

Run the following from the competitive benchmark directory in a Git clone containing the original objects. The last two commands check the then-current head of the candidate branch by full ID. They never check out that branch over the study.

```bash
python -S candidate.py
git fetch origin refs/heads/codex/combined-review
python -S candidate.py --against "$(git rev-parse FETCH_HEAD)"
```

For an extracted candidate tree use `--source /path/to/engine`. Use `--binary` and `--library` only with the original measured products. A new build needs a new binary receipt. Checking a new revision lists paths to review, including changes outside the engine inventory. For example, packaging scripts and dependency installation can change what users receive.

## What survives a change?

**If the release owner confirms the same SHA and build configuration**, the existing results apply to the identified candidate. Preserve the confirmation with its date and link. Revalidate installed artifacts before extending any statement to a released wheel, platform or package.

**If the SHA changes**, keep this archive intact. The survey, independent input checks, comparator-only diagnostics and observations on the original engine remain historical evidence. Old competing times cannot be paired with new Skarve times. Use a new series and fresh paired blocks with the same host, roster and settings on each side. Reusing the inputs is a locked replication. The geometry is no longer unseen. Do not copy the original verdicts to a new engine.

| Changed component | Minimum evidence to revisit before making the corresponding claim |
|---|---|
| Documentation, tests, build or dependency metadata | Review all paths. If source, flags, generated inputs, dependencies and installed products are unchanged, document equivalence. Rerun affected adapters and their gates if benchmark behavior changed. |
| Shared coverage, reducer, masks, affine or CRS logic | Independent full numerical suite, empty-support and geometry edge cases, every affected statistic and all direct, indexed, remote and batch consumers. |
| Rust build, codec, SIMD, scheduler or memory policy | Primary and triggered stages for fresh candidate-wide speed claims, native commands, resource budgets, scale, imports, and representative independent hosts. |
| GeoTIFF, COG, source planning or range cache | Local TIFF and fragmented files, direct calls, resident and prepared workloads, charge index reads and construction from source, HTTP counters and live Belgian sources. |
| Zarr, codecs or shard cache | All three local and remote stores, both APIs, request-cap and repeated-read probes. Include the common TIFF control if a shared reader changed. |
| SKV, RSI, index policy or format | Rebuild and verify from the original raster, validate old-format reads when supported, rerun paired direct controls, session and layout studies. Recalculate every crossover, size and cost window. |
| Python dispatch, materialization, package dependencies or imports | File, cold, prepared, resident and interactive APIs with the same output types. Check RSS, startup and table conversion. A CLI-only result cannot establish an installed Python result. |
| Command parsing, input readers or writers | Matched native CSV, geometry-preserving GeoJSON, many-zone commands, output identity and complete-call latency. |
| Zone or raster content, target definition, tolerance, clock or selection rule | Version the protocol and reference artifacts. Re-run every affected side and disclose any selection after seeing results. |

For a new **general** release comparison, rerun the entire primary family and its prospectively triggered second stage. The table helps scope individual diagnostic claims. It cannot waive untested interactions. See [REPRODUCE.md](REPRODUCE.md) for the actual commands and [AUDIT.md](AUDIT.md) for prior defects.

# Which Skarve build was measured?

**The release candidate is [`63efb72361b9f4abd6b102a4292ac45da09c148b`](https://github.com/FlorentCf/skarve/commit/63efb72361b9f4abd6b102a4292ac45da09c148b).** Carbon [fixed it on 27 December 2026](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8109886535). Both [correctness and installed consumers](https://github.com/FlorentCf/skarve/actions/runs/52038947395) and [distribution checks](https://github.com/FlorentCf/skarve/actions/runs/52038949954) passed on this object. Release approval is separate.

**Correctness finding on this revision.** In [the translated-grid test](AUDIT.md#a-larger-polygon-can-produce-a-smaller-maximum-in-skarve), enlarging a polygon by a few billionths of a pixel can remove a previously included cell. This affects both direct and SKV. It changes maxima, can reverse a median and can make a defined mean disappear. Treat this as a release blocker. The benchmark gates establish accuracy on specified inputs only.

**A second blocker also affects ordinary coordinates.** A [balanced four-class diamond](AUDIT.md#a-balanced-diamond-changes-the-median-and-majority) has four identical areas of five cells. Both paths display those exact areas and return median 500 where the lower weighted median is 9. For this example `carve` returns majority 9 and `zonal_stats` returns the correct tied value of 1. Other diamonds break both. Include the analytic class and rank tests when revalidating shared coverage or reduction code.

[The replication plan](RELEASE_PLAN.md) records the source review and the split between the preliminary study and the release experiment. The release tree is two commits ahead of PR 20. The benchmark branch deliberately contains no merge of that code. Every release build uses an independent archive or checkout pinned to the full object ID.

* The release [identity record](data/definitions/release.json) and [binary manifest](env/rc.json) accompany the [release measurements](data/rc). The decision table, dashboard and quantitative release claims use those measurements and the [public jobs named in this ledger](data/rc/runs.json). Standalone studies that do not execute Skarve retain their own identities.
* The preliminary engine was [`0d5a4f5fad666730b296c27f612582a77b472988`](https://github.com/FlorentCf/skarve/commit/0d5a4f5fad666730b296c27f612582a77b472988). [PR 20](https://github.com/FlorentCf/skarve/pull/20) pointed to this commit when the study began. [The handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8101014839) requested confirmation of the exact candidate. [Correctness and installed consumers](https://github.com/FlorentCf/skarve/actions/runs/51981378137) and [Wheels](https://github.com/FlorentCf/skarve/actions/runs/51981378104) passed. Their scope is separate from the competitive evidence.
* [Run 51970071655](https://github.com/FlorentCf/skarve/actions/runs/51970071655) is historical. The [difference from c526752](https://github.com/FlorentCf/skarve/compare/c5267523a764cad7b49e012fcf7677e799290418...0d5a4f5fad666730b296c27f612582a77b472988) touches the CRS, GeoTIFF, Zarr, in-memory, streaming and SKV paths. [51982597873](https://github.com/FlorentCf/skarve/actions/runs/51982597873) ran the old schedule on the preliminary build. [51988753607](https://github.com/FlorentCf/skarve/actions/runs/51988753607) contains the preliminary rigorous Belgian jobs.
* The [original registration](https://github.com/FlorentCf/skarve/tree/2f106f3738526b51fe4cb2eb767e5907008063b7/benchmarks/competitive) fixes the main workload definitions and protocol. [series.json](series.json) gives the individual driver commits. Public runner receipts record the workflow commit and the engine separately. [Decisions](DECISIONS.md) document subsequent diagnostic designs.
* The [initial identity check](data/definitions/candidate.json) and the release check each cover 655 tracked files under the engine, native dependencies, headers, bindings and build inputs selected in [candidate.py](candidate.py) in the archive used to build the library and command. Each check compares the measured SHA-256 digests against its own manifest. The [earlier manifest](env/local.json) is retained. The check covers tracked bytes in that inventory. External libraries, build directories, compiler state and extra files are outside it.
* The library and CLI use the normal release profile with `--locked --no-default-features --features fast-codecs`. A package build linked to GDAL, a locally optimized binary or a different Rust compiler can give different results. Do not expect a rebuild at another path to have identical binary digests.

The [affine controls](AUDIT.md#which-grid-changes-preserve-the-answer) extend the second example to other shapes and embeddings. On [a polygon with a hole](AUDIT.md#a-median-crossing-with-unequal-classes) two classes sum to precisely half of the covered area even though they have different masses. Median 500 instead of 9 occurred on all five grids.

## Check both numerical failures in one command

With the [standalone script](check_candidate.py), a local Skarve executable and Python 3.10 or later, from this directory run

```bash
python -S check_candidate.py /path/to/skarve
```

This needs no third-party packages, network, benchmark installation or input files. It writes two 16 × 16 signed Int16 GeoTIFFs in a temporary directory, creates projected GeoJSON polygons, compiles and verifies both snapshots and queries the TIFF and SKV. For each raster there are 30 expanding rectangles or six diamonds. All the coordinates are exactly representable. In the first example the maximum, valid support and lower median must not disappear as the edge advances. This checks monotonicity without requiring a specific threshold for tiny positive areas. In the second, each quadrant covers a right triangle. Their areas give the lower ranks and the smallest value in a class tie without calling any external geometry library.

On the frozen binary this **should exit 1**, reporting 34 failed checks, including a median change from 8,192 to 7 between steps seven and eight. Several checks reflect the same cause. The [complete returns](data/definitions/cli_check.json) matched the larger GeoPackage experiments on all common fields. [The offline tests](test_check_candidate.py) repeat that comparison. For a replacement executable add `--out new.json` to retain its SHA-256 and rows in a new file. An exit code of zero would clear these examples alone. Follow it with the wider [audit](AUDIT.md) and [revalidation plan](RELEASE_PLAN.md).

## Verification

Run the following from the competitive benchmark directory in a Git clone containing the original objects. The last command checks the then-current head of the candidate branch by full ID. They never check out that branch over the study.

```bash
git fetch origin refs/heads/codex/combined-review
git fetch origin refs/heads/rc/v0.5.0
python -S candidate.py --preliminary --against 63efb72361b9f4abd6b102a4292ac45da09c148b
python -S candidate.py
python -S candidate.py --against "$(git rev-parse FETCH_HEAD)"
```

For an extracted candidate tree use `--source /path/to/engine`. Use `--binary` and `--library` only with the original measured products. A new build needs a new binary receipt. Checking a new revision lists paths to review, including changes outside the engine inventory. For example, packaging scripts and dependency installation can change what users receive.

## What survives a change?

**If the SHA and build configuration remain the same**, the evidence applies to that identified candidate. Revalidate installed artifacts before extending any statement to a released wheel, platform or package.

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

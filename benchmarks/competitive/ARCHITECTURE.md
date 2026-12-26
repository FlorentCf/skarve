# Which advantages are hard to reproduce?

[Study report](COMPETITIVE_RESULTS.md) · [Measured trade-offs](LOSSES.md) · [Engine at the assessed revision](https://github.com/FlorentCf/skarve/tree/0d5a4f5fad666730b296c27f612582a77b472988)

The strongest reason to choose Skarve is that a project can start on original files and later prepare the **raster** while keeping the ability to change polygons, recover actual boundary pixels and use the same statistical definitions. An individual fast sum algorithm is much easier to reproduce. Four pieces of evidence set the limits of that conclusion.

| Capability worth retaining | Difficulty of matching the complete behavior | What this evaluation establishes |
|---|---|---|
| Summary acceleration with an independently usable raster | High | In the registered experiment SKV cleared every eligible external setting in 11 of 18 workload and CPU combinations. Compilation can reverse the recommendation. |
| Stable fractional results through changes in storage, threading and API setup | High | One digest per workload across 1,878 timed Skarve answers, with separate independent numerical verification. |
| Exact rank definition with bounded selection and failure policies | High | There is a genuine mathematical difference from interpolating estimators. There is no general speed verdict for ranks. |
| Native local and version-aware remote I/O under one API | Medium to high | Direct reads, preparation, working handle reuse and limits are practical features. Request count depends on API and layout. |
| Rust, SIMD, compression choices, single-pass reductions | Low in isolation | Several competitors use native kernels, warm handles, parallel decoding or more specialized data structures. The registered losses rule out a general implementation-language advantage. |

Difficulty is an engineering assessment. The same techniques are available to others. No development-time estimate or exclusivity claim follows from a benchmark.

## What stays useful when the polygon changes

**SKV stores the values needed at the edge.** A fully covered region can consume a compatible summary. A partial cell still needs its original sample and mask. The [format](../../docs/skv-format-v0.md) preserves these, the native grid, interpretation and provenance with paged access and checked records. [Construction and validation](../../src/skv.rs) and [stored states](../../src/stored_summary.rs) must agree with the live reducers. An out-of-range unrequested summary can disable acceleration without invalidating the underlying raster. The maintenance burden includes the file format, verification, old-file compatibility, both local and remote readers, and correct fallback for unsupported statistics.

A [source-bound summary](../../docs/preparation.md) makes another trade-off. RSI leaves original boundary reads in place and needs the matching source and index. Prepared access therefore has multiple meanings. Give users separate choices for a smaller auxiliary index and a self-contained snapshot. Invalidation frequency, format compatibility and failure recovery matter alongside the steady-state query time.

**The orientation of the cache matters.** A cached sparse coverage operator can excel when the polygons and grid stay fixed while values change. That is the transpose of the common request to query a stable population surface with a new outline. A zone-label raster is cheaper still for exclusive, binary membership. It cannot represent fractional edges and arbitrary overlaps with one integer per sample. PostGIS can keep values, tile summaries and a spatial index near a large geometry table. The comparison must include the costs of whichever side moves.

**Counterexample.** The [row-prefix experiment](boundary_sum.py) integrates the piecewise-constant surface along signed polygon rings. It needs no preselected polygons. On [public job 160817770343](https://github.com/FlorentCf/skarve/actions/runs/52012449064/job/160817770343), the four-CPU 30 km sum took 4.28 ms with mapped prefixes and 5.89 ms with SKV. Its build took 113 ms versus 264 ms. On [job 160817769994](https://github.com/FlorentCf/skarve/actions/runs/52012449064/job/160817769994), those four figures were 4.10, 5.75, 109 and 259 ms. The two jobs also favored prefixes at the median on the road and store sums. Both favored SKV on 3 km, H3, rectangles and reporting areas at four CPUs. These are exploratory observations on each host. Prefix storage was 32.44 MiB versus 8.50 MiB for SKV on the Djibouti grid. This prefix implementation addresses one-band sums, treats invalid values as zero, and provides neither rank selection nor extrema. It also needs care with subtraction and cancellation. The practical advantage of SKV is the wider set of operations and retained data.

## Reproducible results under a change of execution path

The difficult part of an exact zonal implementation is getting geometry, support and aggregation to agree. Examples include a narrow positive sliver that changes an extremum, an empty mask, NoData in the stored type, a large translation of a small polygon, or partial results merged in a different order. Skarve documents [grid-plane coverage, corner rounding and rational fallback](../../docs/NUMERICS.md), implements a [precise path](../../src/precise.rs), and has [native cross-codec and cross-thread tests](../../tests/hyper_native_determinism.rs). Compensated state has to survive summary creation and reuse.

The [stability check](data/export/answers.csv) uses all successful timed direct and SKV answers in the two registered stages and the warm import controls. It hashes the same serialized table, including output order, across paths. The [accuracy table](tables/PRIMARY.md) checks those primary answers separately against a GEOS intersection oracle. Identical digests do not prove numerical correctness. A different digest can also come from harmless numeric formatting or row ordering. The observed reproducibility is limited to the tested builds and inputs. [Partial reductions](../../src/partial.rs) have documented last-digit qualifications, particularly for separate files and moments. This evaluation did not time a cluster.

**Rival test.** Exactextract and GDAL already provide important overlapping capabilities. Many primary requests pass the common gate with both. Exactextract can interpret a weighted quantile by interpolation. Skarve [selects the first value reaching the requested mass](../../src/quantile_select.rs). Applications which require a real observed class or threshold benefit from that choice. Applications requiring interpolation may prefer a different result. Choosing a definition never proves speed superiority. The [targeted probes](AUDIT.md) separate definition, policy and actual validity.

For large unweighted ranks Skarve can narrow the range and revisit undecided tiles. This can spend additional reads to stay within memory. [The limits](../../docs/NUMERICS.md#quantiles) include a 256 MiB selector budget and a distinct-value cap on several paths. Histogram, median and percentile workloads need their own evidence. A successful sum query cannot establish their memory consumption or availability.

## Shared reads and deployment

The [tile planner](../../src/zonal/tiling.rs), [zone measurement](../../src/zonal/measure.rs) and [download scheduling](../../src/zonal/supply.rs) can coordinate work over many zones and bands. On the registered four-CPU disjoint rectangles the direct path was faster by the simultaneous criterion than every eligible external setting. That is evidence for this workload on this file. It cannot isolate how much came from the planner, decompressor, geometry engine or output adapter. GDAL's raster traversal, exactextract's raster strategy and engines with dedicated storage readers address the same problem.

A usable native distribution combines the readers, [version and cache rules](../../docs/sources-and-caching.md), [Python, Node and Rust interfaces](../../docs/INSTALL.md), [typed buffers](../../docs/TYPED_BUFFERS.md) and support for an optional GDAL build. The local release configuration used native codecs without linked GDAL. A Python user can request records without pandas. On the matched four-CPU 3 km warm study that path peaked at 46.45 MiB versus 130.55 MiB with pandas preloaded. This is a deployment advantage, and it depends on how the application is built. Native command and embedded-worker memory remain separate.

**A limit worth fixing.** In the [shard probe](data/definitions/shard_access.json) both open-handle interfaces read the same 1,801,839 body bytes for a full-extent sum. On a first request `carve` issued 68 GETs plus two HEADs. `zonal_stats` issued nine GETs plus two HEADs. With a 14-request cap only the latter finished. Both unrestricted paths reused cached data on a second request. The plain array reader could request four whole shards for this full read. That control performs no polygon calculation. These counts show why remote efficiency must specify the API, cache state, source organization and network cost.

## What to defend in review

1. Preserve independent answer checks across direct, prepared, chunked and multi-threaded paths. A fast estimate should carry an explicit different definition.
2. Keep the ability to open a source without preparing it. Measure the first answer as well as a long session. A fast indexed service depends on how often its data change.
3. Retain the original query semantics when changing a file layout or execution budget. State explicitly where an operation can fail or need more reads.
4. Distinguish general coverage from specialized reductions. A faster sum on a stable grid is an opportunity for a specialized path, provided other statistics and edge cases remain correct.

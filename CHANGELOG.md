# Changelog

## 0.2.0

First cross-platform public release (**Linux, macOS, and Windows** with GDAL 3.8+) across **Rust**, **Python (`skarve-engine`)**, **Node.js / TypeScript (`@skarve/engine`)**, **CLI (`skarve` / `raster-engine`)**, and the **C ABI**.

### Cross-platform & standalone ergonomics
- Full Linux (`x86_64`), macOS (`arm64`), and Windows (`x64`) source-build and CI coverage, with automatic pure-Rust `miniz_oxide` deflate fallback whenever Linux `libdeflate` is unavailable.
- Automatic GDAL 3.13+ ABI clamp (`GDAL_VERSION=3.12.0`) in `bindings/python/setup.py` and `bindings/node/install.mjs` for zero-config Homebrew builds.
- Direct 2D WKB/EWKB geometry support across Rust, Python (including Shapely/GeoPandas `.wkb` / `.__geo_interface__`), Node.js (`Uint8Array`/`Buffer`), and CLI (`.wkb`).
- Explicit opt-in polygon CRS reprojection (`reproject=True` / `reproject: true` / `--reproject`) via GDAL/PROJ while preserving fail-closed strict native-grid CRS matching by default.
- Removed project-specific compatibility shims; verified 0 findings under `scripts/audit_publication.py`.

### Performance & correctness fixes (verified on free GitHub Actions SOTA suite)
- **IEEE-754 interval-certified exact quantiles & median (`src/reducers.rs`)**: Uses Knuth TwoSum + FMA interval enclosures to prove bit-exact equivalence to `BigRational` with automatic rational fallback on near-ties, subnormals, or overflow — turning `catH_adv_median_quantile` from `0.22×` (`733 ms`) to **2.81× faster than `exactextract`** (`57.8 ms`).
- **Accurate stored-summary work budgets (`src/stored_summary.rs`, `src/hierarchy.rs`, `src/coverage.rs`) & `MAX_CELLS = 500_000_000` (`src/model.rs`)**: Replaced the overly conservative upfront `total_records * vertices <= 100M` and `width * height * vertices <= 100M` caps with actual quadtree traversal and row×vertex work budgets. Unlocks SKV hierarchical summaries on 10 m ESA WorldCover up to 48 km radius (`112.2 ms` vs `2.95 s` GDAL 3.13 = **26.25×**, empirical scaling exponent $\alpha_{\text{skv}} = 0.21$) and complex 1,000–6,000-vertex polygons.
- **Adaptive band-group splitting for all unweighted band counts (`src/streaming.rs`, `src/batch.rs`, `src/stored_summary.rs`)**: Removed the `> 20`-band gate so 16–20 band `256×256` GeoTIFFs/COGs split cleanly under `TILE_BYTES` locally and over HTTP (weighted queries retain strict co-resident admission).
- **Remote COG cold-start & SKV wave boundary prefetch (`src/io.rs`, `src/source_adapter.rs`, `src/skv_prefetch.rs`, `src/stored_summary.rs`)**: Expanded per-source HTTP `max_concurrency` up to 8, added opt-in `metadata_prefetch_bytes` + `small_read_page_bytes` (cutting live AWS S3 WorldCover cold start **2.91×**), and generalized remote SKV boundary prefetch from 2 horizontally adjacent leaves to bounded multi-leaf concurrent waves (zero gap bytes, cutting 20-band WAN HTTP latency to **427.8 ms / 11 reqs = 2.05× vs GDAL**, and cutting 64px single-band DEM SKV WAN latency **4.65×** while preserving **9.3×** less egress).
- **Reproducible SOTA benchmark suite & documentation**: Added `benchmarks/sota/` + `.github/workflows/benchmark-sota.yml` (`workflow_dispatch`, free `ubuntu-24.04` runners) with verified baseline (`b4cc97f`) and post-fix (`0.2.0`) reports and interactive HTML dashboard, plus `AGENTS.md` and refreshed cross-platform docs.

## 0.1.1-alpha.1 (private launch candidate)

Adds a safe Rust consumer facade and packaged external examples alongside Python, Node.js/TypeScript and CLI. Curates an independent source history, brand assets, dependency/distribution checklist, public synthetic reproduction commands and the final native benchmark report. Closes test-helper, virtualenv, crate-membership and CI prerequisite integration gaps. No numerical kernel, reader, SKV format/writer or optional exactextract kernel changed in this launch pass.

The benchmark remains the frozen d15 runtime, not a timing claim about this rebuilt interface candidate. Apache-2.0 source release, branding and binary/registry distribution remain separate owner gates.

## 0.1.1-alpha.0 (frozen private milestone)

Adds the self-contained lossless SKV v0 serving format and installed conversion/query workflows. Retains direct TIFF/COG sources, optional preparation and explicit backend/numerical policies. Includes the accepted native-window, bounded boundary-coalescing, shared-mask and narrow median-reuse work. The finite native comparison and all losses are preserved under evaluation 741e528; this milestone is not overwritten by alpha.1.

## 0.1.0-beta.2

Adds the optional pinned exactextract 0.3.0 C++ backend through ordinary source
queries and finite many-zone/many-slice jobs. Explicit selection declares its
fractional calculation policy and Skarve-normalized source interpretation;
native strict remains the default. Embedded execution retains bounded source
windows, typed output ownership, cooperative cancellation and explicit errors
for unsupported isolation/statistics/index combinations.

Adds `Skarve`, `infuse`, `carve`, `ward` and `cleave` product names while retaining
existing API/CLI aliases. Python asynchronous source requests now drain repeated
cancellation and cannot cancel another request before acquiring native ownership.
Node continues using bounded asynchronous native execution. Includes focused
backend examples, declarations, contract tests, installation and source notices.

The beta.1 artifacts remain immutable. This candidate has a separate identity;
its benchmark report distinguishes native, delegated and caller-interface costs.

## 0.1.0-beta.1

First standalone release candidate: native-grid polygon statistics; local and
bounded remote source readers; retained source sessions and byte-bounded decoded
cache; optional persistent summaries with original-source boundaries; shared
multi-polygon/multi-slice jobs with bounded output pages; CLI, Python and Node
interfaces; version 1 typed-buffer ABI with strict and explicit ordered policies.

Includes thin-geometry and cancellation safeguards, source/index identity
validation, generated standalone examples, dependency notices and reproducible
comparative evidence. Linux x86-64 on the documented Ubuntu/GDAL runtime is the
initial binary qualification. The release report records the source-path
regression disposition and workloads where existing engines remain faster.

The implementation combines independently authored systems engineering with
established geometric and aggregation methods.

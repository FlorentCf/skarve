# AGENTS.md — Contributor & AI Agent Guide for Skarve

This document gives human contributors and AI coding agents a fast, accurate map of the Skarve codebase, its non-negotiable invariants, and the exact commands to build, test, benchmark, and package changes safely.

## 1. What Skarve Is

Skarve (`skarve` crate / `raster_engine` library, `skarve-engine` on PyPI, `@skarve/engine` on npm, `skarve` / `raster-engine` CLI) is a cross-platform (Linux, macOS, Windows) raster zonal statistics engine written in Rust with bindings for Python, Node.js/TypeScript, Rust, and a C ABI.

Core capabilities:
- **Direct native-grid execution** via pure-Rust SIMD GeoTIFF/BigTIFF/COG (`src/geotiff_native.rs`), pure-Rust Zarr v2/v3 (`src/zarr_native.rs`), zero-copy/owned in-memory buffers (`src/memory_source.rs`), multi-file virtual mosaics (`src/mosaic_source.rs`), and optional GDAL 3.8+ fallback (`--features gdal`, default) for non-standard TIFFs and supported CF NetCDF grids, plus bounded remote HTTP/HTTPS transport, also of files in public and private buckets (`s3://`, `gs://`, `az://`) without GDAL (`src/buckets.rs`) (`fused_open`, multi-wave coalescing, up to 8 MiB range coalescing + opt-in `coalesce_gap_bytes` on COG/Zarr).
- **Deterministic multi-core (`src/parallel.rs`, `SKARVE_THREADS`) & distributed Map-Reduce (`src/partial.rs`)** with bounded per-worker scratch, checksummed partial accumulators (`carve_partial` + `merge_partials`), and canonical merge order (the same result in any arrival order).
- **Optional lossless SKV v0 snapshots** (`compile`): multi-core SIMD compilation into self-contained chunked raster + mask + hierarchical tile summaries (`sum`, `support`, `mean`, `min`, `max`, `count`), including spatial-interval order-statistic pruning (`measure_order_stats`) on unweighted `median`/`quantiles`.
- **Statistics of any number of zones in one call (`zonal_stats`, `src/zonal.rs`)** in bounded memory on all cores, with results that depend neither on the number of threads nor on the other zones.
- **Shared-scan batch execution (`cleave`) & zero-copy Apache Arrow C Data Interface (`src/arrow_abi.rs`)** across polygons and raster slices with physical-tile-grouped reduction, zero-recompile `rebucket_geometry`, GeoArrow WKB import, and Arrow `RecordBatch` export.
- **Exact fractional pixel coverage** (including opt-in analytical $2\times 2$ affine pullback `allow_rotated: true` for rotated/sheared/south-up grids) with exact `i128`/compensated `f64` summation, bounded rational fallback for central moments, and IEEE-754 interval-certified exact inverted-CDF quantiles/medians for zones of any size in bounded memory ([limits](docs/NUMERICS.md#quantiles)).
- **Two optional features, both on by default**: `gdal`, and `fast-codecs` with the C libraries libdeflate and zstd compiled in. The coordinate systems of EPSG and Esri and all common projections are pure Rust in every build (`src/crs.rs`). Wheels and standalone CLI archives (`scripts/package_wheel.py`) are built with `fast-codecs` only.

## 2. Repository Map

| Path | Role |
|---|---|
| `src/` | Rust core engine (`raster_engine` lib, which includes the command line + `skarve` program, also named `raster-engine`) |
| `include/` | Public C ABI headers (`skarve_v05.h`, `skarve_bulk.h`, `skarve_source_buffer.h`) |
| `bindings/python/` | `skarve-engine` Python package (`ctypes` wrapper + `setup.py` source/prebuilt builder) |
| `bindings/node/` | `@skarve/engine` Node.js/TypeScript package (`koffi` async FFI + `library.mjs`, which finds the library + `install.mjs`, which builds it if there is no finished one) |
| `tests/` | Rust integration tests (`tests/*.rs`) and Python test suites (`tests/test_*.py`, `tests/standalone_suite.py`) |
| `examples/` | Self-contained Rust, Python, Node, and fixture-generation examples (zero private data) |
| `scripts/` | Build (`build.py`), wheels and npm packages without GDAL (`package_wheel.py`, `npm_packages.py`) and their checks (`check_installed_wheel.py`, `check_npm_packages.py`), source/registry packaging (`package_registry_source.py`, `package_release.py`, `package_source.py`), and publication audit (`audit_publication.py`) |
| `benchmarks/sota/` | Reproducible SOTA zonal-statistics benchmark suite (GitHub Actions `benchmark-sota.yml` + local; Categories A–I) |
| `benchmarks/many-zones/` | Skarve, exactextract and GDAL on many zones in one call, for [How fast Skarve is](docs/performance.md) |
| `benchmarks/native-skv/` | Earlier native SKV benchmark archive (retained immutable for history) |
| `native/exactextract/` | Opt-in pinned upstream `exactextract` 0.3.0 C++ bridge (never required for native builds) |
| `docs/` | User guides, API specs, numerical contracts (`NUMERICS.md`), SKV format spec (`skv-format-v0.md`), and limitations |
| `release/` | Immutable historical release receipts and distribution policy (`DISTRIBUTION.md`) |

### Rust Module Architecture (`src/`)

```text
Input Geometry (GeoJSON / WKB / GeoArrow WKB; reproject.rs if in another CRS)
        │
        ▼
  shape.rs ──► shape_check.rs ──► coverage.rs (scanline) ──► precise.rs (exact scanline)
        │                                                            │
        ▼                                                            ▼
  hierarchy.rs (EdgeBox O(log E) Inside / Outside / Boundary)        │
        │                                                            │
        ├──► stored_summary.rs ──► skv.rs / skv_prefetch.rs          │ (SKV summary + order-stat pruning)
        ├──► streaming.rs      ──► geotiff_native / zarr / memory    │ (Pure-Rust SIMD + quantile_select.rs)
        ├──► partial.rs        ──► mosaic_source.rs                  │ (Distributed Map-Reduce & virtual mosaics)
        ├──► zonal.rs          ──► rasters / survey / tiling / measure (Any number of zones in one call)
        └──► batch.rs          ──► shared_rows / arrow_abi / parallel│ (Shared batch + Arrow RecordBatch ABI)
                                       │
                                       ▼
                typed_reduce.rs (AVX2/SSE2) + aggregate.rs + reducers.rs + spherical.rs
                                       │
                                       ▼
                     session.rs ──► api.rs (Rust) / lib.rs (C ABI) / cli.rs (CLI)
```

Key files by task:
- **Pure-Rust SIMD GeoTIFF/BigTIFF/COG reader, overviews, SIMD Predictor 2/3, tile cache & remote waves**: `src/geotiff_native.rs`
- **Pure-Rust Zarr v2/v3 reader (consolidated `.zmetadata`, `sharding_indexed`, Blosc v1, HTTP/S3/R2)**: `src/zarr_native.rs`
- **Zero-copy (`PinnedExternal` + BLAKE3 guard) & `Owned` in-memory rasters**: `src/memory_source.rs`
- **Many files that together are one raster**: `src/mosaic_source.rs`, `src/mosaic_source/`, `src/patterns.rs` (`tiles/*.tif`), `src/open_files.rs` (which stay open), `src/together.rs` (limits and caches that they share)
- **Several rasters as the bands of one, & how pixels of different sizes lie on each other**: `src/stack_source.rs`, `src/alignment.rs`
- **Distributed partial Map-Reduce**: `src/partial.rs`
- **Zero-dependency Apache Arrow C Data Interface (`RecordBatch` export & GeoArrow WKB import)**: `src/arrow_abi.rs`
- **Coordinate systems (CRSs), their projections and datums, without GDAL or PROJ**: `src/crs.rs`. In `src/crs/`, `tables.rs` finds systems in `projected.txt` and `geographic.txt`, `wkt.rs`, `projjson.rs`, `strings.rs` and `grid_mapping.rs` read definitions for `definition.rs`, `methods.rs` and `names.rs` know what they call things, `maps.rs` and `maps/` have the projections, and `datum.rs` moves points between datums with `shifts.txt`. `scripts/crs_tables.py` makes the tables, and `scripts/crs_checks.py` what the tests compare with. Never change the tables by hand
- **Direct typed AVX2/SSE2 span & boundary reducers (exact `i128` + 4-lane Knuth TwoSum)**: `src/typed_reduce.rs`
- **Bounded deterministic multi-core pool (`SKARVE_THREADS`)**: `src/parallel.rs`
- **Threads, connections and GDAL files in forked processes**: `src/per_process.rs`
- **Single-polygon streaming & band-group splitting**: `src/streaming.rs`
- **Exact quantiles of large zones, for native tiles, batch `cleave`, and SKV**: `src/quantile_select.rs`
- **Statistics of any number of zones**: `src/zonal.rs`, `src/zonal/`. `request.rs` reads the request of the bindings, `opening.rs` opens and names the rasters, `rasters.rs` brings those with the same pixels together
- **The same as a call for users**: Python `bindings/python/skarve/zonal.py` with `zones.py`, `rasters.py`, `data_arrays.py` and `outputs.py`, Node `bindings/node/zonal.mjs`, Rust `src/zonal/files.rs`, command line `src/cli/zonal.rs`. All four must have the same names, checks and messages
- **Zones in files & tables as CSV, JSON and GeoJSON**: `src/features.rs` chooses the reader and puts together what its threads read. `src/features/request.rs` answers the bindings, `bindings/python/skarve/zones.py` asks GeoPandas for formats that only GDAL reads, and pyarrow for the columns of Parquet files, `src/zonal/table.rs` writes tables
- **One reader for each format**: in `src/features/`, `geojson.rs`, `geopackage.rs` on `sqlite.rs`, `shapefile.rs` with `dbf.rs`, `encodings.rs` and `rings.rs`, `flatgeobuf.rs`, `parquet.rs`, and `ogr.rs` for what GDAL reads. In `src/features/parquet/`, `footer.rs` reads what a file says about itself with `thrift.rs`, `pages.rs` and `values.rs` read the columns, `nested.rs` puts lists and structures together, and `outlines.rs` finds the column with the zones. `input.rs` and `zip.rs` find the files. A damaged file must be an error, and must never take much memory or time
- **CRS of a GeoTIFF or a vector file, & its description without GDAL if it has no EPSG code**: `src/geotiff_crs.rs`, `src/geotiff_wkt.rs`
- **No lines of GDAL on the standard error**: `src/gdal_errors.rs`
- **What GDAL keeps about a TIFF file in tags or files next to it**: `src/gdal_metadata.rs`, `src/xml.rs`
- **TIFF samples of 1 to 15 bits, 16-bit floats and 64-bit integers**: `src/packed_samples.rs`
- **Decoded chunks that several tiles share**: `src/shared_chunks.rs`
- **DEFLATE and ZSTD, with C libraries or in Rust, Blosc, LZ4 & Snappy**: `src/decompress.rs`, `src/blosc.rs`, `src/lz.rs`
- **Rasters that the calling program reads block by block (rasterio, xarray, dask)**: `src/caller_source.rs`, `bindings/python/skarve/reader.py`
- **Multi-slice batch execution (`cleave`), `rebucket_geometry`, `ReadyRow::Numeric`**: `src/batch.rs`, `src/shared_rows.rs`, `src/expression.rs`
- **SKV format, multi-core SIMD writer/verifier, reader, deflate, row-groups, order-stat pruning**: `src/skv.rs`, `src/skv_group.rs`, `src/skv_deflate.rs`, `src/skv_native.rs`, `src/skv_prefetch.rs`, `src/stored_summary.rs`
- **Requests to servers: connections, proxies, certificates, redirects, retries, versions of files**: `src/http.rs`
- **Files in buckets (`s3://`, `gs://`, `az://`): addresses, regions, and what to do if a server refuses**: `src/buckets.rs`. In `src/buckets/`, `aws.rs`, `google.rs` and `azure.rs` find settings and keys, `keys.rs` asks programs and servers for them, `signature.rs` signs, and `listing.rs` finds the files for a pattern. `tests/clouds.py` plays the servers of all clouds and checks signatures
- **Many downloads at the same time, before they are needed**: `src/downloads.rs`, `src/zonal/supply.rs`
- **Local & remote HTTP/COG VSI transport, `fused_open`, coalescing, cold-start prefetch, caching**: `src/io.rs`, `src/source_adapter.rs`, `src/source_vsi.rs`, `src/range_schedule.rs`, `src/tile_cache.rs`
- **Checksummed, credential-free remote metadata header cache (`SKHD` v1, 0-RTT cold open for remote COG & SKV)**: `src/header_cache.rs`
- **Polygon parsing (GeoJSON, WKB/EWKB) & opt-in CRS reprojection**: `src/shape.rs`, `src/geometry.rs`
- **Exact check that the area of a polygon is clear, & its repair**: `src/shape_check.rs`
- **Longitudes that mean the same place, such as −10 and 350**: `src/longitudes.rs`
- **Zones in another CRS: long edges, poles, edges of a map**: `src/reproject.rs`, `src/reproject/`
- **Points in another CRS, by the engine itself, and by GDAL or the calling program (pyproj) if these have grids or know more**: `src/projection.rs`, `bindings/python/skarve/projection.py`
- **Areas of pixels on the ground**: `src/ground.rs`
- **Sums and classes by weight, or by area on the ground**: `src/zonal/tally.rs`, `src/zonal/weigh.rs`
- **Loops that are compiled for any processor and for AVX2, with the same digits**: `src/vectors.rs`
- **Fractional coverage (fast & exact scanlines, analytical affine pullback)**: `src/coverage.rs`, `src/precise.rs`, `src/hierarchy.rs`
- **Accumulators, central moments, categories, exact quantiles/median**: `src/aggregate.rs`, `src/reducers.rs`, `src/model.rs`
- **Mean and spread of many pixels at once, & the few of many values that can be a quantile**: `src/reducers/blocks.rs`, `src/reducers/whole.rs`
- **Sums and products that are certainly not too large or too small**: `src/rounding.rs`
- **Session resource accounting, C ABI, Rust facade**: `src/session.rs`, `src/api.rs`, `src/lib.rs`, `src/bulk.rs`
- **The command `skarve`**: `src/cli.rs`. The library has it as `re_main`, which the Python (`cli.py`) and npm (`cli.mjs`) packages call, so that they need no program of their own. `src/bin/skarve.rs` and `src/main.rs` are the programs
- **Optional native GeoParquet 2.0/1.x zonal stats & standalone spatial vector queries (`--features geoparquet`, enabled in prebuilt wheels)**: `src/geoparquet.rs`, `src/geoparquet_io.rs`, `src/vector_query.rs`
- **Optional `exactextract` backend**: `src/backend.rs`, `src/exactextract.rs`, `src/exactextract_job.rs`

## 3. Non-Negotiable Invariants

Never weaken or bypass any of these contracts when modifying Skarve:

1. **Exact native-grid fractional coverage**: Default execution computes exact planar cell-intersection fractions on north-up, axis-aligned grids without resampling. Thin/subpixel polygons trigger `src/precise.rs` exact rational coverage. Never silently substitute pixel-center or approximate rasterization.
2. **Numerical precision & NoData semantics**:
   - Sums use exact `i128` integer or compensated binary64 (`Sum` / Knuth TwoSum).
   - Central moments (`variance`, `stddev`, weighted variants) use compensated floating-point with bounded rational fallback (`ExactMoments`).
   - Exact inverted-CDF `median` and `quantiles` (`src/reducers.rs`) use an IEEE-754 interval-certified fast path that **proves** exact equivalence to `BigRational` and automatically falls back to `BigRational` whenever an interval straddles distinct sample values, subnormals, or overflow.
   - Non-finite valid samples (IEEE `NaN` / `±Inf` not masked by NoData/mask) must fail closed rather than silently corrupting aggregates.
3. **Explicit CRS contract**: CRS mismatches fail closed by default. Polygon reprojection happens **only** when the caller explicitly passes `reproject=True` (Python) / `reproject: true` (Node/Rust) / `--reproject` (CLI) with an explicit input CRS.
4. **Bounded resources & cooperative cancellation**: Respect `MAX_BYTES`, `TILE_BYTES`, `PLAN_BYTES`, HTTP request/download/cache budgets, and `check_cancel(cancel)?` checkpoints. Every allocation or read group must be pre-checked before allocating or issuing I/O.
5. **Immutable source identity & fail-closed transport**: Local fingerprint checks, remote strong `ETag` + conditional `If-Match` ranges (including post-query verification under `fused_open`), and SKV checksum/generation verification must fail closed and quarantine invalidated readers. A weaker mark of the version is only enough with `require_strong_etag: false`, and is compared in every answer. Only failures that can pass (`Trouble::Passing` in `src/http.rs`) are tried again, within the request budget. Remote boundary prefetch must never fetch unselected gap bytes or touch protected interior summary tiles. Keys for buckets must never be a part of a message, of an identity or of an address outside of `src/buckets.rs`, and only go to servers of their cloud or to one that the user has set. Tests must neither use the keys of the computer they run on nor ask servers of a cloud.
6. **Cross-platform portability**: Linux, macOS, and Windows must all compile and pass CI, with and without the features `gdal` and `fast-codecs`. Without `fast-codecs`, the Rust decoders `zlib-rs` (`flate2`) and `ruzstd` give the same results (`src/decompress.rs`, `src/skv_deflate.rs`). Never introduce Linux-only syscalls or path assumptions without `#[cfg(...)]` handling.
7. **Standalone OSS hygiene**: Keep the repository 100% generic and free of private credentials, internal URLs, or third-party application identifiers. `scripts/audit_publication.py` must report **0 findings**.

## 4. Build, Test, and Verification Commands

### Prerequisites
- Rust toolchain pinned in `rust-toolchain.toml` (`cargo`, `rustfmt`).
- GDAL 3.8+ development headers:
  - Ubuntu/Debian: `sudo apt-get install -y build-essential pkg-config libgdal-dev gdal-data`
  - macOS: `brew install gdal pkg-config` (`setup.py` and `install.mjs` auto-clamp `GDAL_VERSION=3.12.0` if Homebrew installs GDAL 3.13+; for direct `cargo` builds on GDAL 3.13+, export `GDAL_VERSION=3.12.0`)
  - Windows: conda-forge `libgdal>=3.8,<3.13` with `GDAL_HOME`, `GDAL_INCLUDE_DIR`, `GDAL_LIB_DIR`, `GDAL_VERSION`, `GDAL_DATA`, `GDAL_DRIVER_PATH`, `PROJ_DATA` set and `%GDAL_HOME%\bin` on `PATH` (see `.github/workflows/ci.yml`).

### Core Verification Commands
```sh
# Format check + full Rust unit/integration/doc test suite (locked Cargo.lock)
cargo fmt --all --check
cargo test --locked

# The same library with nothing but Rust: no GDAL, libdeflate or zstd
cargo test --locked --no-default-features --lib

# Release build (produces libraster_engine.{so,dylib,dll} + the programs skarve and raster-engine)
cargo build --locked --release

# Python tests (requires scripts/test-requirements.txt)
PYTHONPATH=bindings/python python3 -m pytest -q tests

# Those that also have to pass without GDAL, on macOS and Windows, and with installed wheels
PYTHONPATH=bindings/python python3 -m pytest -q @tests/portable.txt

# Node.js tests (after npm ci --ignore-scripts --prefix bindings/node)
node --test bindings/node/*.test.mjs bindings/node/test.mjs

# Standalone OSS hygiene / secret / path audit (must report 0 findings)
python3 scripts/audit_publication.py --output /tmp/skarve-audit.json

# Build source-only registry archives (Rust .crate, Python .tar.gz, npm .tgz)
python3 scripts/package_registry_source.py --output-dir /tmp/skarve-registry-check
```

## 5. Benchmarking Rules

- Primary reproducible benchmark suite lives in `benchmarks/sota/` and runs on free public GitHub Actions (`.github/workflows/benchmark-sota.yml`, `workflow_dispatch`) or locally.
- Always compare engines **within the same host/runner** using paired randomized repetitions; never compare raw timings across different VMs.
- Separate **Class 1 (exact fractional pixel coverage)** from **Class 2 (binary pixel-center / all-touched)** accuracy classes; never rank them on one leaderboard.
- Give any modified engine a distinct commit/benchmark identity; never overwrite frozen baseline evidence (`benchmarks/sota/results/baseline_b4cc97f/`). Retain all measured losses and adversarial cases verbatim.

## 6. Version Synchronization Checklist

When bumping the release version, keep all of these files synchronized in one commit and re-run `cargo check` so `Cargo.lock` matches:
1. `Cargo.toml` (`package.version`)
2. `Cargo.lock` (`skarve` package entry)
3. `bindings/python/pyproject.toml` (`project.version`)
4. `bindings/python/skarve/__init__.py` (`__version__`)
5. `bindings/node/package.json` (`version`)
6. `bindings/node/package-lock.json` (`version` + `packages[""].version`)
7. `examples/rust-consumer/Cargo.toml` (`skarve` dependency version)
8. `CITATION.cff` (`version`)
9. `CHANGELOG.md`, `docs/INSTALL.md`, `docs/REGISTRY_PACKAGES.md`, `bindings/node/README.md`

Validate tagged candidates with `.github/workflows/release.yml` (`workflow_dispatch`, input `tag: vX.Y.Z`). PyPI Trusted Publishing is owner-triggered via `.github/workflows/publish-pypi-source.yml`; crates.io and npm are published separately by the repository owner, see `docs/REGISTRY_PACKAGES.md`.

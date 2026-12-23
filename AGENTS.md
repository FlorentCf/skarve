# AGENTS.md — Contributor & AI Agent Guide for Skarve

This document gives human contributors and AI coding agents a fast, accurate map of the Skarve codebase, its non-negotiable invariants, and the exact commands to build, test, benchmark, and package changes safely.

## 1. What Skarve Is

Skarve (`skarve` crate / `raster_engine` library, `skarve-engine` on PyPI, `@skarve/engine` on npm, `skarve` / `raster-engine` CLI) is a cross-platform (Linux, macOS, Windows) raster zonal statistics engine written in Rust with bindings for Python, Node.js/TypeScript, Rust, and a C ABI.

Core capabilities:
- **Direct native-grid execution** via a pure-Rust SIMD GeoTIFF/BigTIFF/COG engine (`src/geotiff_native.rs`, `src/typed_reduce.rs`) with GDAL 3.8+ fallback for non-standard TIFFs and supported CF NetCDF grids, plus bounded remote HTTP/HTTPS COG transport (`fused_open`, multi-wave coalescing, up to 8 MiB range coalescing).
- **Deterministic multi-core scaling (`src/parallel.rs`, `SKARVE_THREADS`)** with bounded per-worker scratch and canonical merge order (`0.00e+00` parity between 1 thread and N threads).
- **Optional lossless SKV v0 snapshots** (`compile`): self-contained chunked raster + mask + optional hierarchical tile summaries (`sum`, `support`, `mean`, `min`, `max`, `count`). Serving SKV requires neither the original raster nor a sidecar.
- **Shared-scan batch execution (`cleave`)** across many polygons and raster slices with physical-tile-grouped reduction, zero-recompile `rebucket_geometry`, and compact typed `ReadyRow::Numeric` buffering under explicit memory/IO/output budgets.
- **Exact fractional pixel coverage** with exact `i128`/compensated `f64` summation, bounded rational fallback for central moments, and IEEE-754 interval-certified exact inverted-CDF quantiles/medians.

## 2. Repository Map

| Path | Role |
|---|---|
| `src/` | Rust core engine (`raster_engine` lib + `raster-engine` CLI binary) |
| `include/` | Public C ABI header (`raster_engine.h`) |
| `bindings/python/` | `skarve-engine` Python package (`ctypes` wrapper + `setup.py` source builder) |
| `bindings/node/` | `@skarve/engine` Node.js/TypeScript package (`koffi` async FFI + `install.mjs` source builder) |
| `tests/` | Rust integration tests (`tests/*.rs`) and Python test suites (`tests/test_*.py`, `tests/standalone_suite.py`) |
| `examples/` | Self-contained Rust, Python, Node, and fixture-generation examples (zero private data) |
| `scripts/` | Build (`build.py`), source/registry packaging (`package_registry_source.py`, `package_release.py`, `package_source.py`), and publication audit (`audit_publication.py`) |
| `benchmarks/sota/` | Reproducible SOTA zonal-statistics benchmark suite (GitHub Actions `benchmark-sota.yml` + local; Categories A–I) |
| `benchmarks/native-skv/` | Earlier native SKV benchmark archive (retained immutable for history) |
| `native/exactextract/` | Opt-in pinned upstream `exactextract` 0.3.0 C++ bridge (never required for native builds) |
| `docs/` | User guides, API specs, numerical contracts (`NUMERICS.md`), SKV format spec (`skv-format-v0.md`), and limitations |
| `release/` | Immutable historical release receipts and distribution policy (`DISTRIBUTION.md`) |

### Rust Module Architecture (`src/`)

```text
Input Geometry (GeoJSON / direct zero-DOM 2D WKB hex|base64 / optional GDAL reproject)
        │
        ▼
  geometry.rs ──► coverage.rs (IndexedRing scanline + clipper) ──► precise.rs (exact rational)
        │                                                            │
        ▼                                                            ▼
  hierarchy.rs (EdgeBox O(log E) Inside / Outside / Boundary)        │
        │                                                            │
        ├──► stored_summary.rs ──► skv.rs / skv_prefetch.rs          │ (SKV summary-accelerated)
        ├──► streaming.rs      ──► geotiff_native.rs / io.rs         │ (Pure-Rust SIMD GeoTIFF/COG)
        └──► batch.rs          ──► shared_rows.rs / parallel.rs      │ (Shared multi-zone / multi-core)
                                       │
                                       ▼
                typed_reduce.rs (AVX2/SSE2) + aggregate.rs + reducers.rs + spherical.rs
                                       │
                                       ▼
                     session.rs ──► api.rs (Rust) / lib.rs (C ABI) / main.rs (CLI)
```

Key files by task:
- **Pure-Rust SIMD GeoTIFF/BigTIFF/COG reader, SIMD Predictor 2/3, tile cache & remote waves**: `src/geotiff_native.rs`
- **Direct typed AVX2/SSE2 span & boundary reducers (exact `i128` + 4-lane Knuth TwoSum)**: `src/typed_reduce.rs`
- **Bounded deterministic multi-core pool (`SKARVE_THREADS`)**: `src/parallel.rs`
- **Single-polygon streaming & band-group splitting**: `src/streaming.rs`
- **Multi-zone / multi-slice batch execution (`cleave`), `rebucket_geometry`, `ReadyRow::Numeric`**: `src/batch.rs`, `src/shared_rows.rs`, `src/expression.rs`
- **SKV format, writer, reader, deflate, row-groups, HTTP wave prefetch**: `src/skv.rs`, `src/skv_group.rs`, `src/skv_deflate.rs`, `src/skv_native.rs`, `src/skv_prefetch.rs`, `src/stored_summary.rs`
- **Local & remote HTTP/COG VSI transport, `fused_open`, coalescing, cold-start prefetch, caching**: `src/io.rs`, `src/source_adapter.rs`, `src/source_vsi.rs`, `src/range_schedule.rs`, `src/tile_cache.rs`
- **Polygon parsing, direct zero-DOM WKB (hex/base64), opt-in CRS reprojection, exact fractional coverage**: `src/geometry.rs`, `src/coverage.rs`, `src/hierarchy.rs`, `src/precise.rs`
- **Accumulators, central moments, categories, exact quantiles/median**: `src/aggregate.rs`, `src/reducers.rs`, `src/model.rs`
- **Session resource accounting, C ABI, Rust facade, CLI**: `src/session.rs`, `src/api.rs`, `src/lib.rs`, `src/main.rs`, `src/bulk.rs`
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
5. **Immutable source identity & fail-closed transport**: Local fingerprint checks, remote strong `ETag` + conditional `If-Match` ranges (including post-query verification under `fused_open`), and SKV checksum/generation verification must fail closed and quarantine invalidated readers. Remote boundary prefetch must never fetch unselected gap bytes or touch protected interior summary tiles.
6. **Cross-platform portability**: Linux, macOS, and Windows must all compile and pass CI. `libdeflate` is optional and auto-detected on Linux with pure-Rust SIMD `zlib-rs` (`flate2`) fallback everywhere else (`build.rs`, `src/skv_deflate.rs`, `src/geotiff_native.rs`). Never introduce Linux-only syscalls or path assumptions without `#[cfg(...)]` handling.
7. **Standalone OSS hygiene**: Keep the repository 100% generic and free of private credentials, internal URLs, or third-party application identifiers. `scripts/audit_publication.py` must report **0 findings**.

## 4. Build, Test, and Verification Commands

### Prerequisites
- Rust toolchain pinned in `rust-toolchain.toml` (`cargo`, `rustfmt`).
- GDAL 3.8+ development headers:
  - Ubuntu/Debian: `sudo apt-get install -y build-essential pkg-config libgdal-dev gdal-data` (optional `libdeflate-dev`)
  - macOS: `brew install gdal pkg-config` (`setup.py` and `install.mjs` auto-clamp `GDAL_VERSION=3.12.0` if Homebrew installs GDAL 3.13+; for direct `cargo` builds on GDAL 3.13+, export `GDAL_VERSION=3.12.0`)
  - Windows: conda-forge `libgdal>=3.8,<3.13` with `GDAL_HOME`, `GDAL_INCLUDE_DIR`, `GDAL_LIB_DIR`, `GDAL_VERSION`, `GDAL_DATA`, `GDAL_DRIVER_PATH`, `PROJ_DATA` set and `%GDAL_HOME%\bin` on `PATH` (see `.github/workflows/ci.yml`).

### Core Verification Commands
```sh
# Format check + full Rust unit/integration/doc test suite (locked Cargo.lock)
cargo fmt --all --check
cargo test --locked

# Portable pure-Rust SIMD zlib-rs deflate fallback check (no libdeflate)
SKARVE_LIBDEFLATE=0 cargo test --locked --lib skv::

# Release build (produces libraster_engine.{so,dylib,dll} + raster-engine CLI)
cargo build --locked --release

# Python tests (requires scripts/test-requirements.txt)
PYTHONPATH=bindings/python python3 -m pytest -q tests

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

Validate tagged candidates with `.github/workflows/release.yml` (`workflow_dispatch`, input `tag: vX.Y.Z`). PyPI Trusted Publishing is owner-triggered via `.github/workflows/publish-pypi-source.yml`; crates.io and npm are published separately by the repository owner from verified clean archives produced by `scripts/package_registry_source.py`.

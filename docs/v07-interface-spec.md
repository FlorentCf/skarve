# Skarve v0.7 Shared Interface Specification & Swarm Ownership Contract

> **Branch:** `development/v0.7` (branched from `origin/main` @ `c8128b79832da62fce66a8568850e8a8bc391954`)  
> **Scope:** Canonical contract for all v0.7 engineering modules, C ABI extensions, Rust/Python/Node/CLI/DuckDB/Arrow bindings, numerical invariants, file ownership boundaries, build serialization, and benchmark gates.  
> **Rule:** **No worker may unilaterally alter a public signature in this spec.** Proposals for interface adjustments must be posted on the swarm board (`@api-bindings` + `@coordinator`) and ratified in this file before merging into `development/v0.7`.

---

## 1. Non-Negotiable Invariants (Carry Forward from `AGENTS.md` §3)

1. **Exact native-grid math**: Never weaken exact planar fractional polygon coverage, exact 1D intersection-length weighting for lines, exact `i128`/compensated binary64 sums & moments, or IEEE-754 interval-certified Type 1 quantiles.
2. **Explicit CRS contract**: CRS mismatches ALWAYS fail closed unless `reproject=True` is explicitly requested with a known input CRS. Geographic vs projected units for line lengths are ALWAYS explicit (never silently claim geodesic length on planar coordinates).
3. **Bounded memory & cooperative cancellation**: Every new module (`src/points.rs`, `src/lines.rs`, `src/raster_zonal.rs`, `src/skv_v1.rs`) MUST pre-check `MAX_BYTES` / `TILE_BYTES` / `PLAN_BYTES` and honor `check_cancel(cancel)?` checkpoints.
4. **Zero-GDAL & cross-platform portability**: Every v0.7 feature MUST compile and pass under BOTH `--locked` AND `--locked --no-default-features --lib` (pure Rust, no GDAL/libdeflate/zstd) on Linux, macOS, and Windows.
5. **Backward compatibility**: All v0.6.0 public APIs, C ABI symbols in `include/skarve_v05.h`, CLI subcommands, SKV v0 readers, and submitted DuckDB community-extension signatures (`skarve_zonal*`, `skarve_sample`, `skarve_sample_bands`, `skarve_crs_*`) MUST remain 100% backward compatible.
6. **Clean-room Apache-2.0**: Never copy GPL code (`terraflux-py`, `terra`, `PostGIS`, `GRASS`) into `FlorentCf/skarve`.

---

## 2. Canonical Public Operations & Composable API Surface

Keep the public API minimal, symmetric, and composable across Rust, Python, Node.js, C ABI, CLI, Arrow, and DuckDB:

### 2.1 Native Bulk Point Extraction (`RF-02`, owned by `points-core` + `duckdb-points` + `api-bindings`)
- **Rust core module:** `src/points.rs` (plus submodules `src/points/*.rs` as needed)
  - `pub enum SampleMethod { Nearest, Bilinear }`
  - `pub struct SamplePointsRequest` (`source_ids` / `bands` 1-based, `method: SampleMethod`, `crs: Option<String>`, `reproject: bool`, `nodata: Vec<f64>`, `allow_rotated: bool`, `threads: Option<usize>`, `max_bytes: Option<u64>`)
  - `pub fn sample_points_xy(session: &mut Session, req: &SamplePointsRequest, xs: &[f64], ys: &[f64], validity: Option<&[u8]>, cancel: &AtomicBool) -> Result<SamplePointsArrowResult>`
  - `pub fn sample_points_arrow(...)` — accepts Arrow `Struct<x: float64, y: float64>`, GeoArrow `geoarrow.point` (`Struct` or `FixedSizeList<float64>[2]`), or WKB `Binary`/`LargeBinary` (`Point` & `MultiPoint`; rejects `Polygon`/`LineString` fail-closed!)
  - **Semantics:**
    - `Nearest`: containing raster cell `(col, row) = floor(inv_affine * (x, y))`. Exact pixel boundaries follow half-open `[0, width) × [0, height)` convention (matching `coverage.rs`).
    - `Bilinear`: exact 2×2 pixel-center bilinear interpolation over centers `(c + 0.5, r + 0.5)`. If ANY of the contributing neighbor cells is NoData/masked or out-of-bounds: fail-null (return `null` / `NaN`) by default (documented clearly; border half-pixel centers clamp only when explicitly inside `[0, width) × [0, height)` with valid cell, or strictly require all non-zero-weight neighbors valid — document exact formula!).
    - Out-of-bounds, `NaN`/`Inf` coordinates, null coordinates, or NoData/masked cells → output `null` in Arrow (and `NaN` in float64 NumPy view) with explicit valid/missing counters in metadata JSON.
    - Non-finite valid raster samples (`NaN`/`Inf` not declared as NoData) → fail closed (consistent with `AGENTS.md` §3.2).
    - Input order is ALWAYS preserved deterministically regardless of thread count or Morton tile-sorting!
    - `MultiPoint` expands deterministically with `(feature_index, part_index)` or per-point row mapping documented clearly.
- **C ABI (`include/skarve_v05.h`):**
  - `char *re_sample_points_xy(struct Handle *handle, const char *request_json, const double *xs, const double *ys, const uint8_t *valid_mask, size_t count, struct ArrowArray *out_array, struct ArrowSchema *out_schema);`
  - `char *re_sample_points_arrow(struct Handle *handle, const char *request_json, const struct ArrowArray *points_array, const struct ArrowSchema *points_schema, struct ArrowArray *out_array, struct ArrowSchema *out_schema);`
- **Python (`skarve.sample_points`):**
  - `skarve.sample_points(points, rasters, *, bands=None, method="nearest", crs=None, raster_crs=None, reproject=False, nodata=None, allow_rotated=False, threads=None, max_bytes=None, include=None, output="pandas")`
  - Accepts: `(xs, ys)` tuple of 1D NumPy arrays, `(N, 2)` float64 NumPy array, GeoDataFrame/Shapely `Point`/`MultiPoint`, vector file path (`.gpkg`, `.parquet`, `.geojson`, `.shp`, `.fgb`), or Arrow/GeoArrow array.
  - Zero-copy fast path for NumPy `float64` contiguous `(xs, ys)` directly into `re_sample_points_xy`!
- **Node.js (`samplePoints`):** `samplePoints(points, rasters, options)` returning Arrow/JS columns.
- **CLI:** `skarve sample-points <points> <rasters...> [--method nearest|bilinear] [--bands ...] [--reproject] [--format csv|json|parquet]`
- **DuckDB (`extensions/duckdb/`):**
  - Preserve existing scalar `skarve_sample(geom, raster, ...)` & `skarve_sample_bands(geom, raster, ...)` signatures **vectorized per DuckDB DataChunk** (eliminating per-row opens, JSON serialization, and `14,400×` read amplification by routing the full chunk's coordinates directly through Rust `sample_points_xy` with query-local pooled source handles!).
  - Add table/batch function `skarve_sample_points(points_source, raster, ...)` for bulk file/table sampling.

### 2.2 Exact Length-Weighted Line Extraction (`RF-03`, owned by `lines-core` + `api-bindings`)
- **Rust core module:** `src/lines.rs` (plus `src/lines/*.rs`)
  - Exact binary64 Amanatides–Woo / analytical 1D segment–grid clipping with 106-bit `Dd` tie-breaking.
  - Supports `LineString` and `MultiLineString` (explicitly rejects mixed 1D+2D layers fail-closed unless caller separates dimensions).
  - **Coordinate-unit length contract:** Every cell weight $L_{ij} > 0$ is exact planar Euclidean intersection length inside cell $(i, j)$ in the raster's CRS units (or affine pullback when `allow_rotated=True`). Never silently claim geodesic length on geographic (`EPSG:4326`) grids — emit a clear warning or require explicit `unit="crs"` documentation.
  - **Edge & degeneracy rules (MUST be unit-tested):**
    - Horizontal (`y = const`) and vertical (`x = const`) lines: MUST NOT vanish (fixing `exactextract 0.3.0`'s `box.h:132` bug!).
    - Lines lying exactly on a pixel boundary (`x = col` or `y = row`): canonical half-open ownership (assign to upper/right interior cell `[col, col+1) × [row, row+1)`, clamping last grid line cleanly — exact single-count ownership, NEVER double-counted and NEVER dropped!).
    - Corner crossings, repeated vertices, zero-length segments (0 length), self-intersections & retraced segments (lengths are additive along the parameterized curve, matching mathematical line integral $\int_\gamma f\,ds$), MultiLineString overlapping parts (additive), reversed coordinate order (bit-for-bit identical summary stats!), subpixel segments, very long lines, non-square pixels, rotated transforms (`allow_rotated=True`), partial overlap.
  - **Supported statistics:**
    - `length` (total valid intersected length in CRS units, alias `valid_length`), `total_length` (all intersected raster-domain length incl. NoData), `nodata_length`, `count` (valid intersected cell count or length — **explicit naming rule:** `length` = $\sum_{\text{valid}} L_{ij}$, `valid_cell_count` = integer cell count, `sum` = $\sum L_{ij} v_{ij}$, `mean` = $\frac{\sum L_{ij} v_{ij}}{\sum L_{ij}}$, `min`, `max`, `std` / `variance` length-weighted, `median` / `pXX` length-weighted, `majority` / `class_length` categorical length histograms).
    - Per-cell / ordered profile extraction API: `extract_line_profile(line, raster, ...)` returning ordered `(segment_idx, start_dist, end_dist, col, row, length, band_values...)` along the line!
  - **Integration with `zonal_stats`:** `re_zonal_stats` / `skarve.zonal_stats` seamlessly dispatches pure 1D (`LineString`/`MultiLineString`) inputs to `src/lines.rs` when geometry type is linear (failing closed on mixed 1D+2D collections!). Also expose `skarve.line_profile(...)` / `re_line_profile(...)` for ordered per-cell line profiles.

### 2.3 Streaming 2D Raster-Defined Zones (`RF-04`, owned by `raster-zones` + `api-bindings`)
- **Rust core module:** `src/raster_zonal.rs` (plus `src/raster_zonal/*.rs`)
  - Direct streaming reduction of `(zone_raster, value_rasters...)` without polygonization.
  - Supports signed/unsigned integer label dtypes (`Byte`, `Int8`, `UInt16`, `Int16`, `UInt32`, `Int32`, plus `Int64` where applicable); rejects floating-point zone rasters fail-closed!
  - Supports: dense contiguous labels (fast `Vec<Acc>` direct indexing when span `<= 65,536`), sparse / negative / huge labels (`HashMap<i64, Acc>` / partitioned bounded-memory merge), explicit independent `zone_nodata` and `value_nodata`, background label exclusion, multiple value bands, deterministic ascending-label output across any thread count, tile-parallel reduction with bounded per-worker memory.
  - Grid alignment: exact aligned grids first, then exact integer-ratio nested grids via `src/alignment.rs`; incompatible grids/CRSs ALWAYS fail closed (never silently resample!).
  - Supports all core zonal stats (`count`, `sum`, `mean`, `min`, `max`, `std`, `variance`, `median`/`pXX`, `majority`, `class_count`) PLUS **`tabulate_area(zone_raster, class_raster, ...)`** (exact cross-tabulation of zone label × class value -> cell count & area).
- **C ABI (`include/skarve_v05.h`):**
  - `char *re_raster_zonal_stats(struct Handle *handle, const char *request_json, struct ArrowArray *out_array, struct ArrowSchema *out_schema);`
  - `char *re_tabulate_area(struct Handle *handle, const char *request_json, struct ArrowArray *out_array, struct ArrowSchema *out_schema);`
- **Python / Node / CLI:**
  - `skarve.zonal_stats(zone_raster, value_rasters, ...)` auto-detects when `zones` is a raster (`Source`, GeoTIFF/COG/SKV/Zarr path, or 2D integer NumPy array with grid/transform) OR explicit `skarve.raster_zonal_stats(...)` + `skarve.tabulate_area(...)`!
  - CLI: `skarve raster-zonal <zone_raster> <value_rasters...>` and `skarve tabulate-area <zone_raster> <class_raster>`.

### 2.4 Polygon Hot-Path Kernels & Memory Streaming (`RF-06a` + `RF-06b`, owned by `poly-kernels` + `poly-geom-mem`)
- **`poly-kernels` (`src/typed_reduce.rs`, `src/reducers/blocks.rs`):**
  - Fused single-pass AVX2 + ARM64 NEON + portable scalar `sum/min/max/count/M2` kernel using numerically stable Chan/Welford/shifted compensated accumulation with automatic fallback to `ExactMoments` on large cancellation / overflow / extreme dynamic range.
  - Monomorphized boundary-cell moment loops (eliminating dynamic dispatch & 4-pass `Moments` re-traversal).
  - Zero fast-math (`-ffast-math` forbidden).
- **`poly-geom-mem` (`src/coverage.rs`, `src/shape_check.rs`, `src/zonal/measure.rs`):**
  - Direct unbucketed streaming fast path for `MemoryRasterSource` (avoiding virtual 256×256 tile scatter when all pixels are contiguous in RAM!).
  - $O(V)$ convex polygon fast-check in `shape_check.rs` before general Bentley-Ottmann sweep.
  - Interval-certified fast binary64 single-edge boundary scanline that proves bit-exact/error-bounded equivalence to 106-bit `Dd` and falls back automatically to `Dd` / `precise.rs` whenever any edge approaches a pixel corner, thin sliver, or large-coordinate cancellation threshold.

### 2.5 Memory Architecture, Selective Validation & Multi-File Stack (`RF-09` + `RF-10` + `RF-08`, owned by `mem-ownership` + `skv-v0-ergo`)
- **Shared bounded local tile-cache pool (`src/together.rs`, `src/stack_source.rs`, `src/geotiff_native.rs`):**
  - `Together` enforces a unified bounded local decoded-tile cache across all member files of `StackSource` and `MosaicSource` so opening 10 Landsat GeoTIFFs does NOT multiply decoded-tile cache memory 10× (target: `<= 240 MiB` peak RSS on 10-band Landsat with `< 5%` throughput loss).
- **Per-band selective BLAKE3 verification & safe scoped borrowing (`src/memory_source.rs`):**
  - Store per-band BLAKE3 digests in `PinnedExternal` and hash ONLY the queried bands on `verify_before_query` / `verify_immutable` (471× less hashing on 1-band queries against a 471-band cube!).
  - Add safe scoped `with engine.borrow_array(arr) as src:` in Python (`SKARVE_MEMORY_MODE_BORROWED` strictly scoped to the context manager with read-only buffer enforcement / lock so buffers cannot mutate silently!).
- **Multi-file native stacking & streaming SKV compilation (`src/stack_source.rs`, `src/skv.rs`, `bindings/python/skarve/rasters.py`):**
  - `skarve.stack(files, *, band_names=None, crs=None, ...)` creates a native zero-GDAL `StackSource` preserving band names & metadata.
  - `skarve.compile_skv(source_or_stack, output_path, ...)` compiles directly tile-by-tile in `< 160 MiB` peak RSS without NumPy preloading or GDAL VRTs.
  - SKV v0 zero-format-change runtime optimizations: `SkvSource::scan_native_tile` override (eliminating `~800 stat()` calls/query) + constant-tile `min == max` $O(1)$ short-circuit for `class_count`/`std`/`median`.

### 2.6 Sparse Per-Zone Temporal Band Selection & Linear Quantiles (`RF-14` + `RF-05`, owned by `temporal-stats`)
- **`zone_bands` in `re_zonal_stats` / `re_zonal_stats_plan` / `skarve.zonal_stats`:**
  - Request JSON / Arrow supports `zone_bands`: per-zone list/range of 1-based band indices (e.g., `[[1,2,3], [10,11], ...]` or compact Arrow `List<uint32>` / `(offsets, band_ids)`).
  - Inside tile reduction, compute the union of bands needed by zones touching each tile, decode each `(tile, band)` ONCE, and accumulate ONLY into zones requesting that band. Returns sparse `(zone_index, band, stat...)` Arrow table deterministically.
- **Opt-in weighted linear quantiles (`quantile_method`):**
  - Default remains `"inverted_cdf"` (Skarve's exact Type 1 interval-certified weighted quantile — ZERO breaking change!).
  - Opt-in `quantile_method="linear"` (and/or `"exactextract"` if definitions differ after independent mathematical verification — worker MUST independently verify `exactextract` vs NumPy vs Hyndman-Fan Type 7 weighted formulas and document exact mathematical equations!).

### 2.7 Experimental SKV v1 Prototype (`RF-07b` + `RF-12` + `RF-13b`, owned by `skv-v1-exp` on branch `experimental/skv-v1`)
- Strictly gated behind Cargo feature `experimental-skv-v1` on dedicated branch `experimental/skv-v1`.
- Never breaks SKV v0 reading. Prototypes & measures >64 bands (up to 65,535), `M2` summaries, `FLAG_ALL_VALID_MASK`, ZSTD + adaptive uncompressed pass-through, and sparse categorical tile histograms across Lu 471-band, RaVeN WorldCover, Landsat 10-band, and Terraflux — ruthlessly rejecting any feature whose storage or complexity cost exceeds its measured benefit!

### 2.8 GeoArrow Zero-WKB Ingress & Cross-Platform Portability (owned by `geoarrow-port`)
- Extend `src/arrow_abi.rs` to ingest native GeoArrow arrays (`geoarrow.point`, `geoarrow.linestring`, `geoarrow.polygon`, `geoarrow.multipolygon`) directly without WKB serialization round-trips.
- Verify ARM64 NEON intrinsics (`#[cfg(target_arch = "aarch64")]`), Windows/macOS portability, `--no-default-features` builds, and `scripts/audit_publication.py` (0 findings) + `third_party/DEPENDENCIES.json` integrity.

---

## 3. Strict File Ownership Matrix (Zero Collisions!)

| Worker Name | Branch & Worktree | Exclusive File Ownership |
|---|---|---|
| `points-core` (A) | `v0.7/points-core` (`skarve-wt/points-core`) | `src/points.rs`, `src/points/*`, `tests/points_*.rs` |
| `duckdb-points` (B) | `v0.7/duckdb-points` (`skarve-wt/duckdb-points`) | `extensions/duckdb/src/{scalar_ops,raster_ops,cache,lib}.rs`, `extensions/duckdb/src/duckdb_bridge.c`, `extensions/duckdb/tests/*` |
| `lines-core` (C) | `v0.7/lines-core` (`skarve-wt/lines-core`) | `src/lines.rs`, `src/lines/*`, `tests/lines_*.rs` |
| `raster-zones` (D) | `v0.7/raster-zones` (`skarve-wt/raster-zones`) | `src/raster_zonal.rs`, `src/raster_zonal/*`, `tests/raster_zonal_*.rs` |
| `poly-kernels` (E) | `v0.7/poly-kernels` (`skarve-wt/poly-kernels`) | `src/typed_reduce.rs`, `src/reducers/blocks.rs`, `src/reducers/whole.rs`, `tests/kernel_moments.rs` |
| `poly-geom-mem` (F) | `v0.7/poly-geom-mem` (`skarve-wt/poly-geom-mem`) | `src/coverage.rs`, `src/coverage/*`, `src/shape_check.rs`, `src/zonal/measure.rs`, `tests/fast_coverage.rs` |
| `mem-ownership` (G) | `v0.7/mem-ownership` (`skarve-wt/mem-ownership`) | `src/together.rs`, `src/memory_source.rs`, `src/geotiff_native.rs` (cache pool only), `src/stack_source.rs` (cache pool), `tests/memory_ownership.rs` |
| `skv-v0-ergo` (H) | `v0.7/skv-v0-ergo` (`skarve-wt/skv-v0-ergo`) | `src/skv.rs`, `src/skv_group.rs`, `src/skv_prefetch.rs`, `docs/skv-format-v0.md`, `tests/skv_ergo.rs` |
| `skv-v1-exp` (I) | `experimental/skv-v1` (`skarve-wt/skv-v1`) | `src/skv_v1.rs`, `src/skv_v1/*`, `tests/skv_v1_exp.rs`, `Cargo.toml` (exp feature only) |
| `temporal-stats` (J) | `v0.7/temporal-stats` (`skarve-wt/temporal-stats`) | `src/zonal/request.rs`, `src/zonal/plan.rs`, `src/reducers.rs`, `src/quantile_select.rs`, `tests/temporal_and_quantiles.rs` |
| `compat-correct` (K) | `fix/v0.6.1-rasterio-crs` then `v0.7/correctness-suite` (`skarve-wt/compat-correct`) | `bindings/python/skarve/projection.py`, `tests/test_projection_crs.py`, `tests/nodata_margins.rs`, `tests/v07_property_tests.rs` |
| `api-bindings` (L) | `v0.7/api-bindings` (`skarve-wt/api-bindings`) | `include/skarve_v05.h`, `src/lib.rs`, `src/api.rs`, `src/cli/*`, `bindings/python/skarve/*` (except `projection.py` until merged), `bindings/node/*`, `docs/` |
| `perf-lab` (M) | `skarve-wt/perf-lab` (read-only on `skarve`) | `skarve-research/results/v07-lab/*`, `skarve-research/projects/v07-lab/*` (EXCLUSIVE OWNER of timed benchmarks!) |
| `adversarial-rev` (N) | `inherit` (read-only red-team auditor) | Reviews every worker branch, runs Miri/fuzz/differential audits, files blocking bug reports! |
| `geoarrow-port` (O) | `v0.7/geoarrow-port` (`skarve-wt/geoarrow-port`) | `src/arrow_abi.rs`, `src/vectors.rs`, `third_party/DEPENDENCIES.json`, cross-platform/NEON/packaging checks |

**Shared wiring files (`src/lib.rs`, `src/session.rs`, `Cargo.toml`, `include/skarve_v05.h`):** Workers may add minimal temporary module declarations in their own branch to compile & test independently, knowing `@coordinator` + `@api-bindings` cleanly reconcile `src/lib.rs`, `src/session.rs`, and `include/skarve_v05.h` during continuous integration merges onto `development/v0.7`!

---

## 4. Build, Hardware & Exclusive Benchmark Lock Protocol

This host has **2 vCPUs and 7.8 GiB RAM (+ 8 GiB swap)**:
1. **Shared Cargo target cache**: All `v0.7/*` worktrees MUST set `CARGO_TARGET_DIR=/home/antigravity/FlorentCf/skarve/target CARGO_BUILD_JOBS=2` (and `experimental/skv-v1` uses `CARGO_TARGET_DIR=/home/antigravity/FlorentCf/skarve-wt/target-skv-v1 CARGO_BUILD_JOBS=2`). Cargo's lockfile automatically serializes concurrent builds without OOM or duplicate 5 GB dependency caches!
2. **Exclusive timed-benchmark lock**: Before running ANY timed benchmark, check that `/home/antigravity/FlorentCf/skarve-wt/BENCHMARK_LOCK` does NOT exist. Only `@perf-lab` (or a worker explicitly granted the lock by `@coordinator` on the board) may run timed benchmarks, and `@coordinator` will announce `@all [BENCHMARK-LOCK]` when builds must pause for controlled timing runs!
3. **Never touch `/home/antigravity/FlorentCf/skarve-research/.venv`**: That venv holds the frozen `skarve-engine==0.6.0` baseline. Test v0.7 Python builds via `PYTHONPATH=/home/antigravity/FlorentCf/skarve/bindings/python SKARVE_LIB=/home/antigravity/FlorentCf/skarve/target/release/libraster_engine.so` (or worktree equivalents).
4. **Always run commands bounded under ~8 minutes** (VM enforces a 10-minute command timeout).

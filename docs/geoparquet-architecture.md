# Skarve GeoParquet 2.0 Architecture & Dependency Evaluation

*Date: 2026-12-30 | Target crate: `skarve` (`raster_engine`)*

---

## 1. GeoParquet 2.0 Specification Requirements

GeoParquet 2.0 (released November 2026) re-centers the format on Apache Parquet 2.11+ native geospatial primitives while retaining backward compatibility with GeoParquet 1.0/1.1:

| Capability | GeoParquet 1.0 / 1.1 | GeoParquet 2.0 | Skarve Requirement |
|---|---|---|---|
| Geometry column storage | Plain `BYTE_ARRAY` (WKB) + `geo` KV metadata | Native Parquet `LogicalType::Geometry` / `LogicalType::Geography` (`BYTE_ARRAY`, WKB) | Support **both** native logical types (with or without `geo` KV metadata) and 1.x `geo` metadata |
| Spatial statistics | Optional 1.1 `covering.bbox` struct column (`xmin/ymin/xmax/ymax`) | Native per-row-group `GeospatialStatistics` (`BoundingBox` + `geospatial_types`), plus optional `covering.bbox` | Read native `GeospatialStatistics` first, fall back to 1.1 `covering.bbox` row-group min/max stats; write native `GeospatialStatistics` |
| CRS representation | Inline PROJJSON in `geo.columns.<col>.crs` (absent = `OGC:CRS84`, `null` = unknown) | Native logical-type `crs` (absent = `OGC:CRS84`, inline PROJJSON, `<authority>:<code>`, `projjson:<key>`, `srid:<n>` with `srid:0` = unknown) + optional matching PROJJSON in `geo` metadata | Parse all Parquet CRS forms; validate consistency if both present; fail closed on unknown CRS or CRS mismatch unless `reproject = true` |
| Edge semantics | `edges`: `"planar"` (default) or `"spherical"` | Native `GEOGRAPHY` logical type (`EdgeInterpolationAlgorithm`: spherical, vincenty, thomas, andoyer, karney) or `geo` `edges` | **Fail closed** on `GEOGRAPHY` or non-planar `edges` instead of silently treating geodesic edges as planar |
| Axis order | Always `(x, y)` / `(lon, lat)` in WKB | Always `(x, y)` / `(lon, lat)` in WKB | Matches Skarve's `TraditionalGisOrder` |
| Output best practices | ZSTD compression, spatially ordered rows, 50k–150k row groups | Native `GEOMETRY` + `GeospatialStatistics` + ZSTD + `geo` v2.0.0 metadata for maximum compatibility | Write valid GeoParquet 2.0 (native `GEOMETRY` + `GeospatialStatistics` + `geo` metadata + ZSTD) and lightweight non-spatial Parquet |

---

## 2. Dependency Evaluation Matrix

We evaluated five candidate architectures against Skarve's strict portability, binary size, memory-boundedness, and zero-mandatory-runtime invariants:

| Criterion | `parquet` 60.3 (`arrow-rs`) directly (optional feature) | `geoparquet` 0.10 (`geoarrow-rs`) | Python `pyarrow` only | GDAL/OGR Parquet driver | Custom Parquet reader |
|---|---|---|---|---|---|
| GeoParquet 2.0 native `GEOMETRY`/`GEOGRAPHY` | **Full read + write** (Parquet 2.11 native logical types) | Partial / wraps `parquet` | Read/write (PyArrow >= 21) | GDAL >= 3.12 (Ubuntu 24.04 ships 3.8.4) | Huge maintenance burden |
| Native `GeospatialStatistics` access | **Full read + write** (`ColumnChunkMetaData::geo_statistics()`) | Indirect | Read/write | Not exposed cleanly | Huge effort |
| Zero-copy WKB buffer access | **Direct `&[u8]` slices** from `BinaryArray`/`LargeBinaryArray`/`BinaryViewArray` | Extra GeoArrow conversion layer | Copy across Python/C ABI | Copy via OGRFeature | Direct |
| Projection & row-group pushdown | **Native** (`ProjectionMask`, `with_row_groups`, `with_batch_size`) | Via `parquet` | Yes (Python only) | Limited | Manual |
| Synchronous streaming without `tokio` | **Yes** (`ParquetRecordBatchReaderBuilder` + `ChunkReader`) | Yes | Yes (Python only) | Yes | Yes |
| Remote HTTP range reading | **Yes** via `ChunkReader` on Skarve's existing `reqwest` blocking client | Requires `object_store` + `tokio` | Requires PyArrow fs | Requires `/vsicurl/` + GDAL | Manual |
| Default build impact (without feature) | **Zero** (optional Cargo feature `geoparquet`) | Zero if optional | Zero | Requires GDAL 3.12+ | Zero |
| Pure-Rust no-GDAL support | **Yes** (`--no-default-features --features geoparquet`) | Yes | Python only | No | Yes |
| License | Apache-2.0 (matches Skarve) | MIT / Apache-2.0 | Apache-2.0 | MIT/X | Apache-2.0 |

### Decision: Optional Cargo Feature `geoparquet` Built Directly on `parquet` 60.3.0

1. **Feature isolation**: `geoparquet = ["dep:parquet", "dep:arrow-array", "dep:arrow-schema", "dep:arrow-select", "dep:bytes"]` (with `arrow-array` `features = ["ffi"]`) is **not** in `default` features. Existing `cargo build` and `cargo build --no-default-features` users incur zero extra crates, compile time, or binary size.
2. **Modular consolidation (zero duplication)**:
   - `src/geoparquet_io.rs` — reusable GeoParquet 2.0 / 1.x vector engine core: metadata/CRS/edge-semantics discovery, bounded session footer cache (`GeoParquetMetadataCache`), coalesced version-consistent HTTP range reader (`CoalescedHttpChunkReader` + bounded `RangeStreamReader`), row-group & Parquet Page Index (`ColumnIndex`/`OffsetIndex`) bbox pruning, zero-allocation 2D WKB inspector (`wkb_fast_inspect_2d`) & `geo::Geometry<f64>` decoder, generic Arrow C Data Interface `RecordBatch` exporter (`export_batches_to_arrow`), and `GeoParquet2Writer`.
   - `src/geoparquet.rs` — raster-vector zonal statistics engine (`cleave_geoparquet`) with budget-aware execution planner (`plan_execution`), safe recursive adaptive fallback (`execute_zones_bounded`), and conservative per-zone bbox rejection.
   - `src/vector_query.rs` — minimal standalone spatial vector extraction engine (`query_geoparquet`) supporting Points, MultiPoints, LineStrings, MultiLineStrings, Polygons, MultiPolygons, and GeometryCollections with exact `geo::Intersects` filtering, independent of raster inputs.
3. **No `geoarrow` / `tokio` / `object_store` crate bloat**: Skarve already owns its exact, bounded, zero-DOM WKB parser (`src/geometry.rs`) and exact fractional coverage compiler (`src/coverage.rs`). Implementing `parquet::file::reader::ChunkReader` over Skarve's existing `reqwest::blocking::Client` delivers synchronous coalesced HTTP range reads with strong `ETag` + `If-Match` version consistency and zero async runtime overhead.
4. **Cross-binding reach & packaging**: Exposing `re_inspect_geoparquet`, `re_cleave_geoparquet`, and `re_query_geoparquet` in the C ABI (`src/lib.rs`, `include/skarve_v05.h`) gives Rust, CLI, Python, and Node.js identical native execution and direct Arrow C Data Interface `RecordBatch` export (preserving passthrough attributes and `geoarrow.wkb` extension metadata without temporary files). Source packages enable GeoParquet cleanly via `SKARVE_GEOPARQUET=1` (Python `setup.py`, Node `install.mjs`), `scripts/build.py --geoparquet`, or `scripts/package_wheel.py --geoparquet`.

---

## 3. Core Engine Optimizations Unlocked by This Architecture

### 3.1 Eliminating the Internal WKB Hex Round-Trip
Before this work, `Session::cleave_columnar` converted imported Arrow WKB `Vec<u8>` slices into hex-encoded JSON (`{"type": "WKB", "hex": "..."}`), which `batch.rs` then hex-decoded back to bytes. Adding an optional `#[serde(skip)] pub wkb: Option<Vec<u8>>` field on `batch::Zone` and `compile_for_batch_wkb(...)` in `src/coverage.rs` (backed by Skarve's exact `Shape::read_wkb`, `Checker`, full pure-Rust EPSG/Esri/WKT/PROJJSON `Reprojector`, `Longitudes`, and 106-bit exact coverage / rational fallback) eliminates:
- All hex encoding and decoding overhead,
- All intermediate `serde_json::Value` allocations (even during CRS reprojection),
- Memory doubling of WKB payloads in batch jobs.

### 3.2 Budget-Aware Joint Vector-Raster & Standalone Vector Architecture
```text
GeoParquet 2.0 / 1.x (Local file or Coalesced HTTP Range Reader with ETag/If-Match)
   │
   ├─► 1. Metadata & Schema Discovery (Session-cached footer reuse on validator match)
   │      • Detect geometry column (native GEOMETRY/GEOGRAPHY or geo metadata)
   │      • Reject GEOGRAPHY / non-planar edges (fail closed)
   │      • Resolve CRS (native logical type + geo metadata consistency check)
   │      • Discover optional 1.1 covering.bbox columns & Parquet Page Index presence
   │
   ├─► 2. Two-Level Conservative Spatial Pruning (CRS-aware)
   │      • Row-group pruning via native GeospatialStatistics (2.0) or covering.bbox stats (1.1)
   │      • Page-level pruning via selectively loaded ColumnIndex + OffsetIndex on covering.bbox
   │        (row-range intersection across all 4 bbox columns; skips pruned data pages on disk/HTTP)
   │      • Projected column-chunk / surviving-page range coalescing (adaptive gap merge <= 64 KiB,
   │        capped at 4 MiB per HTTP GET, bounded RangeStreamReader — never fetches start..EOF)
   │      • Batched coalesced ID/passthrough reads for pruned row groups
   │      • Conservative zero-allocation per-zone 2D WKB bbox rejection (while failing closed on
   │        non-2D / malformed / non-polygon WKB)
   │
   ├─► 3A. Raster-Vector Joint Planner (cleave_geoparquet)
   │      • Budget-aware planning accounting for Acc::retained_bytes, ReadyRow output charge,
   │        actual Parquet WKB & attribute uncompressed bytes, raster tile overlap, bands,
   │        and worker thread headroom against working_bytes / geometry_bytes / source_retained
   │      • Auto selects SharedScan (1x raster tile reads) whenever active zones safely fit,
   │        or bounded Streaming with clamped effective_batch_size + TileCache reuse otherwise
   │      • Safe recursive adaptive fallback splits unexpectedly dense batches in half down to
   │        1 zone if a pathological outlier triggers a runtime budget error (bit-exact parity)
   │      • HybridSpatial (Morton row-group order) remains explicitly experimental and opt-in
   │
   ├─► 3B. Standalone Vector Extraction (query_geoparquet)
   │      • Independent of raster inputs; supports Point/MultiPoint/LineString/MultiLineString/
   │        Polygon/MultiPolygon/GeometryCollection
   │      • Zero-alloc bbox fast-reject & containment fast-accept + exact geo::Intersects
   │
   └─► 4. Output Sinks
          • Enriched GeoParquet 2.0 (native GEOMETRY + GeospatialStatistics + geo v2.0.0 + ZSTD)
          • Lightweight Attribute Parquet (id + passthrough attrs + stats, no geometry)
          • Direct Apache Arrow C Data Interface RecordBatch (zero temp files; preserves
            passthrough attributes and geoarrow.wkb extension metadata for PyArrow/Polars/GeoPandas)
```

> **Note on `"empty"` vs `"outside"` status under Parquet metadata pruning**: For every geometry read from active row groups (including mixed batches and the all-skipped batch short-circuit), Skarve distinguishes null / empty polygons (`status = "empty"`) from non-empty polygons outside the raster (`status = "outside"`). When a row group or page reports non-zero `null_count` in Parquet column or covering-bbox statistics, pruning keeps it active so null rows emit `"empty"`. Parquet 2.11 `GeospatialStatistics` does not store per-row null or `POLYGON EMPTY` flags, so completely off-raster row groups pruned solely from `GeospatialStatistics` emit `status = "outside"` (with identical zero/null numerical aggregates); pass `prune_row_groups = false` if you need `"empty"` distinguished inside completely off-raster row groups.

---

## 4. Measured Compile-Time, Binary Size, and Dependency Footprint

Measured on Linux x86_64 (4-vCPU Intel Xeon @ 2.00 GHz, 15 GiB RAM, Rust 1.98.1, `lto = "thin"`, `codegen-units = 1`):

| Build Configuration | Unique Crates | Clean Release Build | `libraster_engine.so` | `raster-engine` CLI | GDAL Required? |
|---|---:|---:|---:|---:|---|
| `--no-default-features` (pure-Rust core) | 187 | 488.1 s (2 jobs) | **11 MiB** | **10 MiB** | No |
| Default (`--features gdal`) | 195 | ~495 s | ~12 MiB | ~11 MiB | Yes |
| `--no-default-features --features geoparquet` | 251 (+64) | ~510 s | ~21 MiB | ~21 MiB | **No** |
| `--features geoparquet` (`gdal` + `geoparquet`) | 256 (+61) | 520.7 s | **22 MiB** (+11 MiB) | **22 MiB** (+12 MiB) | Yes |

Key takeaways:
- Keeping `geoparquet` as an **optional Cargo feature** preserves the lightweight 10–11 MiB pure-Rust core and zero-extra-crate default build.
- Enabling `geoparquet` adds ~11 MiB to the release shared library and ~61–64 transitive crates (Apache Arrow/Parquet + Snappy/ZSTD/LZ4/Brotli), with **zero** `tokio` async runtime or `object_store` bloat and **zero** mandatory GDAL/PyArrow dependency. Enabling `arrow-array/ffi` adds **0** additional crates beyond the existing `arrow-data` and `arrow-schema` transitive graph.

---

## 5. Observed Ecosystem Interoperability Notes (December 2026)

Verified directly against installed releases on this host:
- **`geoparquet-validator` 0.4.0**: Skarve's enriched GeoParquet 2.0 outputs (`include_geometry=True`) pass `geoparquet-validator check` with exit code `0` (native `GEOMETRY` logical type + per-row-group `GeospatialStatistics` + `geo` v2.0.0 metadata + ZSTD).
- **PyArrow 27.0.0**: Full round-trip of native `GEOMETRY` and `GeospatialStatistics`.
- **GeoPandas 1.2.1**: Reads and writes GeoParquet 2.0 (`schema_version="2.0.0"`) with `geo` metadata; requires `geo` metadata when reading.
- **DuckDB 2.0.1 (`spatial`)**: Reads and writes both GeoParquet 2.0 and native-only Parquet 2.11 `GEOMETRY` (`GEOPARQUET_VERSION 'NONE'`), which Skarve auto-discovers and reads without `geo` metadata.
- **Polars 2.2.0**: Reads Skarve's attribute-only Parquet directly via `polars.read_parquet`, and consumes in-memory results zero-copy via `skarve.cleave(..., return_type="polars")`. However, Polars 2.2.0's own built-in Parquet Thrift reader currently fails on Parquet 2.11 `LogicalType::Geometry` (`LogicalType union has no variant set`); reading GeoParquet 2.0 files into Polars should go through `polars.from_arrow(pyarrow.parquet.read_table(path))`.

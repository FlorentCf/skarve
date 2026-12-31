# Skarve GeoParquet 2.0 Audit

*Audit date: 2026-12-30 | Repository: `skarve` v0.5.0*

This document audits Skarve's existing vector ingestion, WKB parsing, Apache Arrow / GeoArrow interoperability, shared-scan batch execution, CRS handling, remote I/O, and language bindings against the **GeoParquet 2.0** specification (released November 2026, built on Apache Parquet 2.11+ native `GEOMETRY` and `GEOGRAPHY` logical types and `GeospatialStatistics`).

---

## 1. Executive Summary

Prior to this work, Skarve had **zero direct Parquet or GeoParquet support** in its Rust core, CLI, C ABI, Python, or Node.js bindings. Users working with GeoParquet 1.x or 2.0 files had to:

1. Load the Parquet file externally using PyArrow, GeoPandas, Polars, DuckDB, or GDAL.
2. Materialize the full geometry column in memory (for GeoPandas, converting Shapely objects back into WKB via `.to_wkb()`).
3. Pass the materialized `pyarrow.Array` / `GeoDataFrame` to `Engine.cleave_arrow(...)` (or JSON-serialize zones for CLI/Node).
4. Re-join zonal statistics output back onto input attributes/geometries and write the output Parquet file externally.

Furthermore, the audit uncovered a **hidden serialization bottleneck inside Skarve's existing Arrow WKB path**: `Session::cleave_columnar` (`src/session.rs`) takes imported raw WKB `Vec<u8>` slices from `arrow_abi::import_wkb_zones_from_arrow` and **hex-encodes them into `serde_json::Value`** (`{"type": "WKB", "hex": "..."}`), which `batch.rs` then hex-decodes back to bytes before compiling polygons.

---

## 2. Detailed Subsystem Audit

### 2.1 Vector Ingestion Paths

| Path | Location | Input Format | Intermediate Representation | Direct Native Support? |
|---|---|---|---|---|
| Single-zone `carve` / `measure_source` | `src/session.rs`, `src/coverage.rs`, `src/geometry.rs` | GeoJSON `Value` or `{"type":"WKB","hex"\|"base64":...}` | Direct zero-DOM `try_parse_wkb_to_grid` when same CRS; GeoJSON `Value` if reprojecting | Yes (GeoJSON / JSON-wrapped WKB) |
| Batch `cleave` / `cleave_columns` | `src/batch.rs`, `src/session.rs` | JSON `JobSpec` with `zones: Vec<Zone>` | `Zone { id, version, geometry: Value }` | Yes (GeoJSON / JSON-wrapped WKB) |
| Arrow WKB `re_cleave_arrow_wkb` | `src/lib.rs`, `src/arrow_abi.rs`, `src/session.rs` | Arrow C Data Interface `Binary ("z")`, `LargeBinary ("Z")`, or `Struct ("+s")` with `geometry`/`wkb` + optional `id` | Copied to `Vec<(String, Vec<u8>)>`, then **hex-encoded into `serde_json::Value`** in `session.rs` | Partial (Arrow buffer in, but hex round-trip inside core) |
| Python `cleave_arrow` / `cleave_dataframe` | `bindings/python/skarve/engine.py` | `GeoDataFrame`, `GeoSeries`, `pyarrow.Array`, or list of dicts | `GeoDataFrame.geometry.to_wkb()` -> `pa.array(..., pa.binary())` -> C Data Interface | Via PyArrow/GeoPandas external materialization |
| CLI `skarve cleave` | `src/main.rs` | `JOB.json` (4 MiB command limit) | JSON-only; no `.parquet` or vector file path input | No |
| Node.js `cleave` / `cleaveColumns` | `bindings/node/index.mjs` | JS objects / GeoJSON / WKB base64 | JSON protocol over `koffi` FFI | No |

### 2.2 WKB Parsing and Geometry Ownership

- **Parser**: `WkbCursor` in `src/geometry.rs` parses ISO WKB and PostGIS EWKB (`Polygon = 3`, `MultiPolygon = 6`, little-endian NDR and big-endian XDR), enforces `MAX_WKB_BYTES` (16 MiB), `MAX_VERTICES` (10,000), `MAX_COMPONENTS` (128), `MAX_RINGS_PER_POLYGON` (129), `MAX_TOTAL_HOLES` (128), finite coordinates, explicit ring closure, non-zero ring area, and geographic `EPSG:4326` latitude/longitude bounds (`[-180, 180] x [-85, 85]`, no antimeridian wrap).
- **2D vs Z/M/ZM**: `WkbCursor::read_header` currently rejects 3D/measured WKB (`EWKB_Z_FLAG`, `EWKB_M_FLAG`, or ISO codes `>= 1000`).
- **Null / Empty Geometries**:
  - `WkbCursor::read_polygon_grid` returns `Ok(None)` for empty `Polygon` (`ring_count == 0`) or empty `MultiPolygon` (`part_count == 0`), which yields an empty `MultiPolygon` -> `"outside"` / zero-area result.
  - However, `import_wkb_zones_from_arrow` rejects null WKB entries with an error (`"Arrow WKB geometry at row ... is null"`). Real-world GeoParquet tables frequently contain nullable geometry columns where null rows must produce deterministic null/empty statistic rows rather than aborting the entire file.
- **Reprojection path**: `prepare_geometry` (`src/geometry.rs`) converts WKB to GeoJSON `Value` first, transforms coordinate arrays in 4,096-vertex chunks via GDAL (`CoordTransform`) or `proj_native` (pure-Rust Krüger 6th-order WGS84 ↔ UTM 1–60 / WebMercator), and returns a GeoJSON `Value`. A direct raw-WKB → grid-space path with in-place coordinate transformation avoids all JSON DOM allocation.

### 2.3 GeoArrow Interoperability and Arrow Output

- **Output (`src/arrow_abi.rs`)**: Zero-dependency implementation of the frozen Apache Arrow C Data Interface (`ArrowSchema` + `ArrowArray`, 64-byte aligned buffers, independent child release callbacks). Exports `ColumnarBatchTable` as a `"+s"` Struct / `RecordBatch` with 14 flat columns:
  `zone_id`, `slice_id`, `band`, `status`, `fractional_sum`, `covered_cell_equivalents`, `selected_cell_equivalents`, `valid_cell_count`, `coverage_weighted_mean`, `min`, `max`, `variance`, `stddev`, `median`.
- **Input (`import_wkb_zones_from_arrow`)**: Supports `Binary ("z")` and `LargeBinary ("Z")` (not `BinaryView ("vz")`), plus `Struct ("+s")` with `geometry`/`wkb` and optional `id` (`u`/`U`/`i`/`l`/`L`). Does not inspect GeoArrow extension metadata (`ARROW:extension:name = geoarrow.wkb`, `ARROW:extension:metadata`) for CRS or edge semantics.
- **Limitation**: `ColumnarBatchTable` only carries Skarve's statistics columns. It does not support passthrough of arbitrary input attributes or original WKB geometries for enriched GeoParquet output.

### 2.4 Batch Execution, Shared Scans, Zone Scheduling & Tile Reuse

- **`batch::Job` (`src/batch.rs`)**:
  - Compiles **all** zones in `spec.zones` up front (`compile_geometry`, parallelized via `crate::parallel::map_indexed` when `threads > 1` and `zones >= 16`) into `Geometry { zones: Vec<ZoneMeasure>, tiles: BTreeMap<(usize, usize), Tile> }`.
  - Buckets every zone's interior `Span`s and fractional boundary `Cell`s into `(ty, tx)` raster tiles (default `tile_edge = 256`, or aligned to physical tile / SKV summary layout via `WindowPolicy::SourceLayout`).
  - `run_slice` processes each physical tile **once** across all intersecting zones (`Schedule::Tile` / `Schedule::Mixed`), invoking `source.reduce_native_batch_tiles(...)` (direct AVX2/SSE2 typed reducers on GeoTIFF/COG/SKV/Zarr/Memory) and reusing SKV `stored_summaries` for `whole` tiles without pixel decoding.
  - `TileCache` (`src/tile_cache.rs`): Session-local LRU cache of decoded `Arc<Raster>` windows up to 128 MiB (`MAX_CACHE_BYTES`).
- **Implication for GeoParquet**:
  - Within a single `Job`, every touched raster tile is already read at most once (shared scan).
  - Across **streaming vector batches** (required when datasets exceed `budget.geometry_bytes` or RAM), `TileCache` and physical-tile locality determine whether raster tiles are reused or thrashed. Spatially ordered GeoParquet row groups maximize `TileCache` hit rates and minimize redundant tile reads across batches.
  - `Job` currently has no mechanism to **skip decoding** zones known to lie outside the raster extent via GeoParquet 2.0 `GeospatialStatistics` or 1.1 `bbox` covering columns.

### 2.5 CRS Handling and Reprojection

- **Strict fail-closed contract**: `spec.crs` must match `grid.crs` unless `reproject = true` is explicitly passed.
- **With `--features gdal` (default)**: Arbitrary CRS pairs via GDAL/PROJ (`SpatialRef::from_definition`, `AxisMappingStrategy::TraditionalGisOrder`).
- **With `--no-default-features` (pure Rust)**: `src/proj_native.rs` handles WGS84 (`EPSG:4326` / `OGC:CRS84`), WebMercator (`EPSG:3857`), and WGS84 UTM Zones 1–60 N/S (`EPSG:32601..32660`, `EPSG:32701..32760`), failing closed for unsupported CRSs.
- **GeoParquet 2.0 gap**: GeoParquet 2.0 expresses CRS on the native Parquet `GEOMETRY`/`GEOGRAPHY` logical type (absent = `OGC:CRS84`, `<authority>:<code>`, inline PROJJSON, `projjson:<key>`, `srid:<n>` where `srid:0` = unknown) and optionally in `geo` file metadata (inline PROJJSON or `null`). Skarve currently has no PROJJSON-to-CRS-string extractor or Parquet logical-type CRS parser, nor any guard against silently interpreting `GEOGRAPHY` / spherical / ellipsoidal edges as planar `GEOMETRY`.

### 2.6 Remote I/O and Caching

- `src/io.rs` and `src/source_vsi.rs` implement bounded HTTP/HTTPS range reads using blocking `reqwest` (`rustls-tls`), with strong `ETag` / `If-Match` verification, range coalescing, and bounded transfer caching.
- No remote Parquet range reader exists yet; however, `parquet::file::reader::ChunkReader` maps cleanly onto Skarve's blocking `reqwest` client for selective footer + row-group byte-range reads.

---

## 3. What Works Today vs. What Requires External Preprocessing

| Workflow | Works Today? | How | Limitations |
|---|---|---|---|
| Local/Remote GeoTIFF, COG, SKV, Zarr + GeoJSON/WKB | **Yes (Native)** | Rust, Python, Node, CLI, C ABI | No Parquet file I/O |
| GeoParquet -> PyArrow -> `cleave_arrow` -> PyArrow Parquet write | **Indirect (External)** | User reads Parquet with `pyarrow`/`geopandas`, extracts WKB, calls `cleave_arrow`, joins & writes Parquet | Full materialization in Python; `.to_wkb()` copy in GeoPandas; internal hex-encode/decode in `session.rs`; no row-group spatial pruning; no streaming out-of-core execution; no CLI/Rust/Node support |
| Direct GeoParquet 2.0 / 1.x read & write in Rust / CLI / Python | **No** | Not implemented | Target of Phases 3–4 |
| Native Parquet `GEOMETRY`/`GEOGRAPHY` without `geo` metadata | **No** | Not implemented | Required by GeoParquet 2.0 |
| `GeospatialStatistics` row-group spatial pruning | **No** | Not implemented | Target of Phase 4 |
| Joint spatially-ordered vector-raster scheduling | **No** | Not implemented | Target of Phase 4 |

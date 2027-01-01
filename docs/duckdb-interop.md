# DuckDB 1.5+ / 2.0+ & GeoArrow Interoperability

Skarve interoperates directly with DuckDB 1.5+ and 2.0+'s core `GEOMETRY` type over the Apache Arrow C Data Interface and GeoArrow (`geoarrow.wkb`) without introducing DuckDB as a mandatory dependency.

---

## 1. Zero-File Round-Trip Usage

Pass a DuckDB relation (`DuckDBPyRelation`), `pyarrow.Table`, `pyarrow.RecordBatch`, or `pyarrow.RecordBatchReader` directly to `skarve.zonal_stats`, `skarve.prepare_zones`, or `Skarve.cleave_arrow`:

```python
import duckdb
import skarve

con = duckdb.connect()  # Works with OR without `LOAD spatial`!
rel = con.sql("""
    SELECT
        id,
        name,
        geom
    FROM my_zones
""")

# Zero-copy Arrow C Stream -> Skarve -> Arrow Table (preserving geoarrow.wkb + CRS) -> DuckDB
enriched = skarve.zonal_stats(
    rel,
    "population.tif",
    stats=["sum", "mean", "min", "max"],
    include=["id", "name", "geom"],
    output="arrow",
)

con.register("enriched_zones", enriched)
con.sql("SELECT id, name, sum, mean FROM enriched_zones ORDER BY sum DESC").show()
```

See [`examples/duckdb_workflow.py`](../examples/duckdb_workflow.py) for a complete runnable script.

---

## 2. Verified Interoperability Matrix (DuckDB 2.0.1 / PyArrow 27.0)

| Capability | Without `LOAD spatial` | With `LOAD spatial` | Notes |
|---|---|---|---|
| Core `GEOMETRY` (unknown CRS) | Supported | Supported | Exports `geoarrow.wkb` with `{}` metadata; preserves `GEOMETRY` on round-trip |
| `GEOMETRY('OGC:CRS84')` | Supported | Supported | Exports full PROJJSON in `ARROW:extension:metadata`; preserved on round-trip |
| `GEOMETRY('<PROJJSON>')` | Supported | Supported | Parsed natively by Skarve's pure-Rust CRS engine (`src/crs.rs`) |
| `GEOMETRY('EPSG:4326')`, `GEOMETRY('EPSG:3857')`, `GEOMETRY('EPSG:31370')`, ... | Requires PROJJSON/WKT2 in DuckDB | Supported | DuckDB resolves authority codes when `spatial` is loaded; Skarve resolves all 11,500+ EPSG/Esri CRSs in pure Rust |
| `DuckDBPyRelation` (`__arrow_c_stream__`) | Supported | Supported | Consumed directly via Arrow C Stream |
| `RecordBatchReader` (`rel.to_arrow_reader()`) | Supported | Supported | Streams batches into Skarve without intermediate files |
| Arrow `binary` (`"z"`), `large_binary` (`"Z"`), `binary_view` (`"vz"`), `utf8_view` (`"vu"`) | Supported | Supported | Zero-copy single-chunk import directly into Rust (`src/arrow_abi.rs`, `src/zonal/input.rs`) |
| Multi-chunk `ChunkedArray` | Supported | Supported | Single-pass homogeneous concatenation (avoids double-copy casting to `large_binary` under 2 GiB) |
| `skarve.cleave(..., include_geometry=True)` -> DuckDB | Supported | Supported | Returns `geoarrow.wkb` + CRS metadata recognized natively as `GEOMETRY('<CRS>')` |

---

## 3. CRS, Axis Order, and Metadata Safety Rules

- **Column discovery priority**: GeoParquet `geo.primary_column` → columns tagged with `ARROW:extension:name` (`geoarrow.wkb`, `ogc.wkb`, or `geoarrow.*`) or a registered PyArrow `ExtensionType` → standard geometry names (`geometry`, `geom`, `wkb_geometry`, `wkb`) → first binary column. An unrelated `BLOB` column appearing before a `GEOMETRY` column is never misread as WKB.
- **Conflicting metadata fails closed**: If an Arrow table carries both table-level GeoParquet `geo` metadata and field-level `ARROW:extension:metadata` (or a registered `pa.ExtensionType`) with conflicting CRS or edge definitions, Skarve raises `ValueError` explicitly rather than guessing.
- **Non-planar edges fail closed**: GeoArrow or GeoParquet metadata declaring non-planar edges (`edges != "planar"`, e.g. `"spherical"`, `"vincenty"`, `"karney"`) fails closed on planar zonal statistics.
- **Axis order**: WKB in GeoArrow, GeoParquet, and DuckDB `GEOMETRY` always uses `(x, y)` / `(longitude, latitude)` GIS order regardless of CRS authority axis order (`EPSG:4326` vs `OGC:CRS84`), matching Skarve's `TraditionalGisOrder`.
- **Important warning about extracting raw arrays**: In PyArrow, when `geoarrow.wkb` is not registered as a `pa.ExtensionType`, calling `col = table.column("geom")` returns a plain `pa.ChunkedArray` that **drops field-level `ARROW:extension:metadata`** (including CRS). Pass the `DuckDBPyRelation`, `pa.Table`, `pa.RecordBatch`, or `pa.RecordBatchReader` directly to Skarve — or pass an explicit `crs=...` argument if you intentionally extract a raw binary array.

---

## 4. Measured Workflow Benchmark (Linux x86_64, DuckDB 2.0.1, 7 paired reps)

Workload: tiled DEFLATE `1000 × 1000` Float32 GeoTIFF (`EPSG:3857`), 4 stats (`sum`, `mean`, `min`, `max`), full round-trip starting and ending with a SQL aggregation inside DuckDB (`rel_tol = 1e-12` bit-exact parity across all 4 workflows):

| Workflow | 10,000 Polygons (median) | Relative | 2,000 × 32-Vertex Polygons (median) | Relative |
|---|---:|---:|---:|---:|
| **Direct `DuckDB → Skarve (Arrow + preserved GEOM) → DuckDB`** | **26.12 ms** | **1.00×** | **36.61 ms** | **1.00×** |
| Direct `DuckDB → Skarve (Arrow, IDs only) → DuckDB` | 26.88 ms | 1.03× | 35.83 ms | 0.98× |
| `DuckDB → Parquet temp file → Skarve → DuckDB` | 35.96 ms | 1.38× | 43.90 ms | 1.20× |
| `DuckDB → GeoPandas → Skarve → GeoPandas → DuckDB` | 66.25 ms | 2.54× | 67.00 ms | 1.83× |

Eliminating Shapely/GeoPandas object construction and temporary Parquet files cuts end-to-end round-trip latency by **1.20×–1.38×** vs temporary Parquet and **1.83×–2.54×** vs GeoPandas while preserving native DuckDB `GEOMETRY('<CRS>')` zero-copy.

---

## 5. Optional DuckDB Loadable Extension (`extensions/duckdb/`)

> **Update (`feat/duckdb-extension`):** An isolated optional loadable extension (`skarve.duckdb_extension`, `v0.1.0`) targeting DuckDB's stable C Extension API (`v1.5.6`, compatible with DuckDB `1.5.6` and `2.0.x`) lives under [`extensions/duckdb/`](../extensions/duckdb/README.md), exposing **29 SQL functions** (zonal stats table & vectorized `STRUCT`/`MAP`/multi-band/shorthand scalars, tile-grouped point sampling, pixel reads, lossless SKV compile/verify, persistent `SKZP` v2 zone plans, 0-RTT `SKHD` remote header caching, pure-Rust CRS utilities, and standalone GeoParquet 2.0 spatial queries) plus **6 `SET skarve_*` settings** with zero DuckDB dependency in Skarve core.

Skarve's C ABI (`include/skarve_v05.h`) and Rust core (`src/arrow_abi.rs`, `src/session.rs`, `src/zonal.rs`, `src/parallel.rs`) are designed to back this separate, optional DuckDB loadable extension (`skarve_duckdb`), without coupling Skarve's core crate to DuckDB:

| Dimension | Current Readiness in Skarve v0.6 | Design Requirements for Future Extension |
|---|---|---|
| **Session & reader reuse** | `re_new` / `re_free` session handles retain open `WindowSource` readers, `TileCache`, `SKHD` remote header caches, and compiled `ZonalPlan` stencils; each handle enforces single-flight mutation guard. | Bind one Skarve `Handle` per DuckDB table-function `BindData` or pool per `ClientContext` (with immutable raster/plan handles shared across threads or one lightweight handle per thread-local `LocalState`). |
| **Batch / `DataChunk` processing** | `re_zonal_stats`, `re_prepare_zones`, and `re_cleave_arrow_wkb` now natively accept zero-copy Arrow `Binary` (`"z"`), `LargeBinary` (`"Z"`), `BinaryView` (`"vz"`), and `Utf8View` (`"vu"`) via Arrow C Data Interface, and export `ArrowArray`/`ArrowSchema` results directly. | Map DuckDB's 2,048-row `DataChunk` (table-in-out operator) to Arrow C Data Interface or accumulate small chunks into spatially coherent batches (e.g., 8k–64k zones) before calling `re_zonal_stats` so shared raster tile reads stay amortized. |
| **Memory ownership** | Borrow-only input (`borrow_wkb_array` never takes ownership or mutates caller buffers); exported Arrow buffers carry explicit C ABI `release` callbacks (`release_array_callback`, `release_schema_callback`, leak-tested). | Keep DuckDB's input `DataChunk` pinned only for the duration of `re_zonal_stats`; hand exported `ArrowArray`/`ArrowSchema` ownership to DuckDB's Arrow scanner / custom buffer destructor, and respect DuckDB's `BufferManager` / `memory_limit` via Skarve's `max_bytes` / `Budget`. |
| **Cooperative cancellation** | Every Skarve C ABI entry point checks a shared `AtomicBool` (`re_cancel(handle)`), draining workers promptly without poisoning the session. | Wire a tiny poll/callback bridge from DuckDB's `ClientContext::interrupted` flag to `re_cancel(handle)` so SQL `CTRL+C` / query timeouts cancel native raster reads cleanly. |
| **Thread coordination** | Skarve's `zonal_stats` accepts an explicit `threads` budget (`src/parallel.rs` bounded pool). | Avoid DuckDB × Skarve thread oversubscription: when DuckDB runs parallel table-in-out pipelines (`N` DuckDB worker threads), pass `threads=1` per local worker state (or serialize table-function execution with `max_threads=1` and give Skarve the full `threads=N` budget so all cores share one raster tile scan). |
| **Packaging & ABI** | Prebuilt `libraster_engine` builds with zero GDAL/PROJ/GEOS and zero GPL/LGPL (`fast-codecs,geoparquet`). | Build the extension in a separate repo/crate linking `skarve` (or `libraster_engine`) against DuckDB's C Extension API (`duckdb_ext_api_v1`) so Skarve core stays 100% DuckDB-free. |

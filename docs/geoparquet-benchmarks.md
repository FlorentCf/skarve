# Skarve GeoParquet 2.0, Joint Vector-Raster & Standalone Vector Benchmarks

*Benchmark date: 2026-12-30 | Host: Linux 6.18.65 x86_64 (`glibc 2.39`), 4-vCPU Intel Xeon @ 2.00 GHz, 15 GiB RAM | Rust (`--release --features geoparquet`, `lto = "thin"`) | Python 3.12.16, PyArrow 27.0.0, GeoPandas 1.2.1, Polars 2.2.0, DuckDB 2.0.1, `exactextract` 0.3.0, Rasterio 1.5.2*

- **Primary Phase B Independent Validation Suite**: [`benchmarks/geoparquet_validation.py`](../benchmarks/geoparquet_validation.py) · Raw JSON receipt: [`benchmarks/geoparquet_validation_results.json`](../benchmarks/geoparquet_validation_results.json)
- **Phase A Supplementary Micro-Benchmarks (GeoJSON, SKV, Overlapping Catchments, Row-Group Sweep)**: [`benchmarks/geoparquet_benchmark.py`](../benchmarks/geoparquet_benchmark.py) · Raw JSON receipt: [`benchmarks/geoparquet_results.json`](../benchmarks/geoparquet_results.json)

> **Methodology & Unavailable Comparisons**:
> - All zonal statistics benchmarks compare **Class 1 (exact fractional pixel coverage)** engines under identical CRS, raster inputs, and statistics (`sum`, `mean`, `min`, `max`, `count`).
> - **GDAL zonal statistics**: Host ships GDAL `3.8.4` (2024/02/08); the `gdal raster zonal-stats` CLI requires GDAL `3.12+` and is unavailable on this runner.
> - **R `terra`**: R / `terra` is not installed on this runner and is omitted rather than extrapolated.
> - **Memory accounting**: Isolated single-engine peak RSS (`VmHWM` from `/proc/self/status` in a fresh Python subprocess) is reported separately from Skarve's conservative internal working-memory watermark (`peak_tracked_bytes`).
> - **Fairness**: Multi-trial comparisons (`n = 5`) create a fresh `skarve.Engine()` per trial so cold tile-cache conditions match `exactextract`, project only `["id", "geometry"]` for GeoPandas, and use DuckDB 2.0's zero-copy `con.sql(...).to_arrow_table()` API.

---

## 1. Cold Dependency Import Overhead (3-Trial Median, Isolated Subprocesses)

| Module | Cold Import Time | Relative to `skarve` |
|---|---:|---:|
| **`skarve`** | **94.7 ms** | **1.00×** |
| `exactextract` | 136.5 ms | 1.44× |
| `pyarrow` | 173.5 ms | 1.83× |
| `duckdb` | 188.1 ms | 1.99× |
| `pyarrow.parquet` | 195.8 ms | 2.07× |
| `rasterio` | 271.6 ms | 2.87× |
| `polars` | 297.5 ms | 3.14× |
| `geopandas` | 728.4 ms | 7.69× |

Direct GeoParquet file-to-file CLI (`skarve cleave` / `skarve query-geoparquet`) and Python (`output=...`) paths require **zero** `pyarrow`, `geopandas`, `polars`, or `duckdb` runtime imports.

---

## 2. Synthetic Scaling: 10k, 100k, and 1,000,000 Zones (`2048×2048` Tiled Deflate GeoTIFF, `EPSG:3857`)

**Independent numerical correctness (10,000 zones including NoData blocks, a polygon with interior hole, and duplicate ID `b_2`)**:
- Against `exactextract` 0.3.0: `max_sum_abs_diff = 3.04e-4`, **`max_sum_rel_diff = 1.07e-8`**, **`max_mean_abs_diff = 6.09e-7`** (**PASS**).

### 2.1 10,000 Zones — 5-Trial Median, Variation (IQR), CPU & Stage Breakdown (Fresh `Engine` per Trial)

| Layout | Engine / Strategy | Wall Median | Min–Max | IQR | CPU Median | Vector Read | Raster Exec | Tiles Read (Cache Hits) | Speedup vs `ee` raster-seq |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Sorted | **Skarve GeoParquet 2.0 `auto` (`shared_scan`)** | **139.7 ms** | 138.1–168.6 ms | 6.0 ms | 287.4 ms | **6.3 ms** | 127.9 ms | 64 (0) | **13.2×** |
| Sorted | Skarve GeoParquet 2.0 `shared_scan` | 141.1 ms | 136.5–151.1 ms | 6.7 ms | 287.8 ms | 5.9 ms | 140.0 ms | 64 (0) | 13.1× |
| Sorted | Skarve Arrow E2E (`pyarrow` + `cleave_arrow`) | 173.2 ms | 129.8–183.4 ms | 14.0 ms | 312.2 ms | 19.0 ms | 154.2 ms | — | 10.6× |
| Sorted | Skarve GeoParquet 2.0 `streaming` (2.5k batches) | 252.4 ms | 243.4–278.0 ms | 10.7 ms | 332.1 ms | 2.6 ms | 241.5 ms | 64 (16) | 7.3× |
| Sorted | Skarve GeoParquet 2.0 `hybrid_spatial` *(exp.)* | 276.7 ms | 251.1–294.0 ms | 28.1 ms | 349.4 ms | 2.9 ms | 239.9 ms | 64 (16) | 6.7× |
| Sorted | `exactextract` 0.3.0 `raster-sequential` | 1,841.7 ms | 1,827.9–1,850.2 ms | 9.0 ms | 1,842.9 ms | 73.2 ms | 1,771.9 ms | — | 1.0× |
| Sorted | `exactextract` 0.3.0 `feature-sequential` | 4,811.6 ms | 4,753.6–4,879.8 ms | 62.2 ms | 4,766.2 ms | 74.7 ms | 4,735.5 ms | — | 0.38× |
| Shuffled | **Skarve Arrow E2E (`pyarrow` + `cleave_arrow`)** | **139.5 ms** | 135.9–146.7 ms | 4.1 ms | 288.7 ms | 3.3 ms | 136.6 ms | — | **13.9×** |
| Shuffled | **Skarve GeoParquet 2.0 `auto` (`shared_scan`)** | **150.4 ms** | 145.8–161.2 ms | 2.9 ms | 303.6 ms | 6.0 ms | 138.7 ms | 64 (0) | **12.9×** |
| Shuffled | Skarve GeoParquet 2.0 `hybrid_spatial` *(exp.)* | 273.1 ms | 267.3–287.3 ms | 9.9 ms | 375.3 ms | 2.6 ms | 267.2 ms | 64 (192) | 7.1× |
| Shuffled | Skarve GeoParquet 2.0 `streaming` (2.5k batches) | 294.3 ms | 278.7–295.8 ms | 11.9 ms | 362.6 ms | 3.0 ms | 282.8 ms | 64 (192) | 6.6× |
| Shuffled | `exactextract` 0.3.0 `raster-sequential` | 1,943.2 ms | 1,890.5–2,051.9 ms | 49.4 ms | 1,916.8 ms | 63.5 ms | 1,879.7 ms | — | 1.0× |
| Shuffled | `exactextract` 0.3.0 `feature-sequential` | 5,077.9 ms | 4,942.2–5,408.7 ms | 291.4 ms | 4,951.7 ms | 62.1 ms | 5,009.5 ms | — | 0.38× |

All Skarve runs above recorded **`adaptive_fallbacks = 0`**. Single-pass `SharedScan` uses a zero-limit `TileCache`, unlocking Skarve's direct zero-copy multi-core SIMD `reduce_native_batch_tiles` fast path and cutting 10k latency from ~252 ms (`streaming`) to **139.7 ms**.

### 2.2 100,000 & 1,000,000 Zones — Isolated Peak RSS (`VmHWM`) vs Tracked Budget & Thread Scaling

| Scale | Engine / Config | Wall Time | Throughput | CPU Time | Isolated Peak RSS (`VmHWM`) | `peak_tracked_bytes` | Tiles Read (Hits) | Speedup vs `ee` raster-seq |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 100k | Skarve Arrow chunked E2E (`16,384`/batch, 4T) | **1,230.4 ms** | 81,272 z/s | 1,966.0 ms | 186.8 MiB | — | — | **14.2×** |
| 100k | **Skarve GeoParquet 2.0 `auto` (`streaming`, 4T)** | **1,451.4 ms** | **68,898 z/s** | 2,206.3 ms | **186.2 MiB** | 369.5 MiB | 64 (48) | **12.0×** |
| 100k | Skarve GeoParquet 2.0 `auto` (`streaming`, 1T) | 1,814.3 ms | 55,119 z/s | 2,123.0 ms | **185.1 MiB** | 369.5 MiB | 64 (48) | 9.6× |
| 100k | `exactextract` `raster-sequential` (GeoPandas) | 17,436.8 ms | 5,735 z/s | 17,238.4 ms | 481.4 MiB | — | — | 1.0× |
| 100k | `exactextract` `feature-sequential` (GeoPandas) | 47,221.1 ms | 2,118 z/s | 47,108.8 ms | 351.4 MiB | — | — | 0.37× |
| **1,000,000** | **Skarve GeoParquet `auto` → 51.4 MB Parquet (4T)** | **10,303.5 ms** | **97,055 z/s** | **13,292.1 ms** | **163.0 MiB** | **359.2 MiB** | **64 (486)** | *bounded stream* |

> **Honest Trade-off Note (100k Arrow vs `streaming`)**: Manual caller-chunked `cleave_arrow` (1,230 ms) is ~15% faster than `cleave_geoparquet` `streaming` (1,451 ms) on this small 64-tile local GeoTIFF because `cleave_arrow` keeps `TileCache` disabled (unlocking 4-core `reduce_native_batch_tiles`), whereas `cleave_geoparquet` `streaming` enables `TileCache` to avoid re-decompressing or re-downloading tiles across many batches (as seen in the **1,000,000-zone** run: **64 tiles read once + 486 cache hits**, **163.0 MiB** RSS end-to-end including writing a 51.4 MB Parquet output in 1,892 ms). Single-shot unchunked `cleave_arrow` fails with a budget error above ~20k zones under the default 512 MiB working budget, whereas `cleave_geoparquet` auto-streams seamlessly.

---

## 3. Remote HTTP Range Optimizations: Adaptive Coalescing, Footer Cache & Page-Level Pruning

### 3.1 50,000 Zones Across 10 Row Groups (`509,263` Bytes Total, 90% Outside Raster Extent)

All runs preserve exact 1-to-1 row ordering and read all 50,000 string IDs (`id_column="id"`).

| Mode | Wall Time | RGs Pruned | `HEAD` | `GET` (Raw Chunks → Coalesced) | Metadata Bytes (Cache Hits) | Total Server Bytes | Bytes vs Full File | Speedup |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Unpruned cold | 468.9 ms | 0 / 10 | 1 | 10 (18 → 9 data) | 65,536 (0) | 509,917 B | 100.1% | 1.00× |
| **RG-pruned cold** | **97.3 ms** | **9 / 10** | 1 | **8** (10 → 7 data) | 65,536 (0) | **248,708 B** | **48.8%** | **4.82×** |
| **RG-pruned warm footer** (`ETag` revalidated) | **90.8 ms** | **9 / 10** | 1 | **8** (11 → 8 data) | **0 B (1 hit)** | **194,372 B** | **38.2%** | **5.16×** |

Adaptive waste-bounded range merging (`merge_byte_ranges`, bridging gaps > 4 KiB only when skipped waste ≤ 50% of useful payload) cut transferred bytes on the pruned warm run from 455.6 KiB (naive 64 KiB gap bridging) down to **194.4 KiB** (**2.34× reduction**), and eliminated the Phase A `get_read(start..EOF)` over-download bug completely.

### 3.2 Page-Level Bbox Pruning Inside a Single Row Group (`20,000` Zones, 4 KiB Pages + Parquet Page Index, `303,553` Bytes, 90% Outside)

| Operation | `prune_pages` | Wall Time | Pages Pruned | Zones Page-Pruned | Per-Zone WKB Rejections | Data Bytes Fetched | Total Server Bytes | Speedup |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `cleave_geoparquet` | False | 121.0 ms | 0 | 0 | 17,951 | 175,929 B | 241,465 B | 1.00× |
| **`cleave_geoparquet`** | **True** | **48.8 ms** | **9 / 10** | **16,928** | 1,023 | **109,198 B** (-37.9%) | **174,734 B** (-27.6%) | **2.48×** |
| `query_geoparquet` | False | 11.6 ms | 0 | — | — | 175,929 B | 241,465 B | 1.00× |
| **`query_geoparquet`** | **True** | **7.3 ms** | **9 / 10** | — | — | **109,198 B** (-37.9%) | **174,734 B** (-27.6%) | **1.60×** |

---

## 4. Real-World Public Data: Overture Maps 2026-12-16 Buildings × Copernicus DEM 30m COG

- **Vector**: Real public Overture Maps `2026-12-16.0` building footprints in South Brussels / Waterloo (`25,000` subset & full `216,106` extract: `216,086` Polygons + `20` MultiPolygons, `OGC:CRS84`).
- **Raster**: Real public Copernicus DEM GLO-30 (`N50_00_E004_00_DEM.tif`, `2400×3600` Float32, `1024×1024` tiles, `31 MB`, `EPSG:4326`), tested both **locally** and **live over HTTPS from AWS S3**.
- **Correctness vs `exactextract` (25,000 real buildings)**: `max_sum_abs_diff = 8.11e-6`, **`max_sum_rel_diff = 1.14e-7`**, **`max_mean_abs_diff = 2.90e-7`** (**PASS**).

### 4.1 25,000 Real Brussels Buildings (5-Trial Median, Local COG + Live AWS S3 COG)

| Engine / Source | Wall Median | IQR | CPU Median | Vector Read | Raster Exec | Speedup vs `ee` raster-seq |
|---|---:|---:|---:|---:|---:|---:|
| Skarve Arrow chunked E2E (`16,384`/batch) | **272.0 ms** | 19.3 ms | 419.7 ms | 21.5 ms | 248.8 ms | **16.8×** |
| **Skarve GeoParquet 2.0 `auto` (`streaming`, 5 tiles, 3 hits)** | **295.6 ms** | **13.5 ms** | 432.8 ms | **10.0 ms** | 244.2 ms | **15.5×** |
| `exactextract` `raster-sequential` (GeoPandas `id+geom`) | 4,571.0 ms | 132.9 ms | 4,559.3 ms | 96.6 ms | 4,478.2 ms | 1.0× |
| `exactextract` `feature-sequential` (GeoPandas `id+geom`) | 10,242.8 ms | 106.0 ms | 10,191.5 ms | 109.2 ms | 10,113.6 ms | 0.45× |
| **Skarve GeoParquet → Live AWS S3 Copernicus DEM COG** | **994.9 ms** | — | — | — | *(12 HTTP reqs, 5.92 MB / 31 MB, bit-exact match)* | **4.59× vs local `ee`** |

### 4.2 All 216,106 Real Brussels Buildings (Isolated Subprocess Peak RSS)

| Engine / Config | Wall Time | Vector Read | Raster Exec | CPU Time | Isolated Peak RSS (`VmHWM`) | Speedup vs `ee` raster-seq | RAM Ratio vs Skarve GP |
|---|---:|---:|---:|---:|---:|---:|---:|
| Skarve Arrow chunked E2E (4T) | **2,456.4 ms** | 524.1 ms | 1,879.9 ms | 3,637.8 ms | 375.2 MiB | **16.4×** | 1.97× |
| **Skarve GeoParquet 2.0 `auto` (`streaming`, 4T)** | **3,494.3 ms** | **144.6 ms** | 2,738.6 ms | 4,817.7 ms | **190.7 MiB** | **11.5×** | **1.00×** |
| `exactextract` `raster-sequential` | 40,254.8 ms | 436.8 ms | 39,818.0 ms | 39,979.5 ms | 843.6 MiB | 1.0× | **4.42×** |
| `exactextract` `feature-sequential` | 88,239.5 ms | 605.0 ms | 87,634.5 ms | 88,126.3 ms | 531.6 MiB | 0.46× | 2.79× |

On 216k real buildings, Skarve GeoParquet reads vectors **3.62× faster** than PyArrow (`144.6 ms` vs `524.1 ms`) while cutting peak process RSS by **1.97×** vs chunked Arrow (`190.7 MiB` vs `375.2 MiB`) and **4.42×** vs `exactextract raster-sequential` (`843.6 MiB`).

---

## 5. Standalone Vector Extraction: Skarve `query_geoparquet` vs DuckDB 2.0.1 Spatial

All queries project `["id", "class", "height", "geometry"]` into Apache Arrow with **100% exact feature-ID parity** across every test (`11,982` bbox matches, `9,272` concave-polygon matches, `3,854` live S3 matches).

### 5.1 Local 216,106 Real Overture Buildings (5-Trial Median & Isolated Peak RSS)

| Dataset & Filter | Engine | Wall Median | IQR | CPU Median | Pruning | Isolated Peak RSS |
|---|---|---:|---:|---:|---|---:|
| GeoParquet 2.0 (`GEOMETRY` stats), **Bbox** (11,982 hits) | **Skarve `query_geoparquet`** | **58.2 ms** | 0.9 ms | **58.2 ms** | 8/14 RGs pruned | **80.4 MiB** *(cold 214.7 ms)* |
| GeoParquet 2.0, **Bbox** | DuckDB 2.0.1 Spatial (`ST_Intersects`) | 72.0 ms | 21.4 ms | 246.1 ms | auto | 185.5 MiB *(cold 425.2 ms)* |
| GeoParquet 2.0, **Concave Polygon** (9,272 hits) | **Skarve `query_geoparquet`** | **71.5 ms** | 3.6 ms | **73.8 ms** | 8/14 RGs, 2,710 exact rej. | — |
| GeoParquet 2.0, **Concave Polygon** | DuckDB 2.0.1 Spatial (`ST_Intersects`) | 71.6 ms | 0.7 ms | 250.7 ms | auto | — |
| GeoParquet 1.1 (`covering.bbox` + Page Index), **Bbox** | **Skarve `query_geoparquet`** | **30.3 ms** | 0.3 ms | **30.3 ms** | **9 RGs + 31/48 pages** | — |
| GeoParquet 1.1, **Bbox** | DuckDB Spatial (default `ST_Intersects`) | 75.1 ms | 2.3 ms | 253.8 ms | no bbox pushdown | — |
| GeoParquet 1.1, **Bbox** | DuckDB Spatial *(manual SQL `bbox` pushdown)* | **21.6 ms** | 0.1 ms | 49.6 ms | manual SQL pushdown | — |
| GeoParquet 1.1, **Concave Polygon** | **Skarve `query_geoparquet`** | **35.2 ms** | 1.7 ms | **35.2 ms** | **9 RGs + 31/48 pages** | — |
| GeoParquet 1.1, **Concave Polygon** | DuckDB Spatial (default `ST_Intersects`) | 75.7 ms | 1.6 ms | 254.4 ms | no bbox pushdown | — |
| GeoParquet 1.1, **Concave Polygon** | DuckDB Spatial *(manual SQL `bbox` pushdown)* | **22.2 ms** | 0.9 ms | 49.8 ms | manual SQL pushdown | — |

### 5.2 Live Remote AWS S3 Overture Maps File (`605.5 MB`, `5,010,079` Buildings, `256` Row Groups)

Query: Waterloo/Uccle bbox `(4.37, 50.80, 4.39, 50.82)`, columns `["id", "class", "height", "geometry"]`, **`exact_id_parity = True` (`3,854 / 3,854`)**.

| Engine | Wall Time | Row Groups Pruned | HTTP Requests | Bytes Fetched (% of 605.5 MB) |
|---|---:|---:|---|---:|
| **Skarve `query_geoparquet`** *(automatic `covering.bbox` pruning)* | **2,544.1 ms** | **254 / 256** | `1 HEAD + 1 meta GET + 5 data GETs` (8 chunks → 4 coalesced ranges) | **5.21 MB (`0.86%`)** *(64 KiB meta + 5.15 MB data)* |
| DuckDB 2.0.1 Spatial + `httpfs` *(manual SQL `WHERE bbox.xmin <= ...`)* | 3,396.2 ms | — | — | — |

Over live AWS S3, Skarve's standalone vector engine runs **1.34× faster** than DuckDB 2.0.1 Spatial even when DuckDB is given explicit manual SQL `bbox` filter clauses, while fetching only **0.86%** of the 605.5 MB remote file and using **2.31× less RAM** locally (`80.4 MiB` vs `185.5 MiB`).

---

## 6. Supplementary Phase A Findings (Spatial Ordering, SKV, GeoJSON & Row-Group Size Sweep)

From [`benchmarks/geoparquet_results.json`](../benchmarks/geoparquet_results.json) (`4096×4096` GeoTIFF, `256` tiles):
1. **GeoJSON vs GeoParquet 2.0 (10k zones)**: Direct GeoParquet 2.0 is **4.85× faster** than Skarve GeoJSON (`cleave_columns`). GeoParquet 2.0 (`539.2 KiB`) is **41.0% smaller** than GeoParquet 1.1 with `covering.bbox` (`913.7 KiB`).
2. **Spatial ordering under bounded `Streaming` (100k zones, 256 tiles)**: Morton-sorted GeoParquet runs **2.29× faster** than shuffled input (`2,901.8 ms` vs `6,649.0 ms`) and cuts raster tile reads by **9.24×** (`2,560` → `277` with `130` `TileCache` hits). When all zones fit inside `SharedScan`, spatial ordering has no effect because every tile is already read once (`256` tiles).
3. **`HybridSpatial` remains explicitly experimental**: On both already-sorted and globally shuffled inputs it adds buffering overhead without beating `SharedScan` or `Streaming`; it is never auto-selected by `Auto`.
4. **Overlapping catchments & SKV**: 5,000 overlapping catchments run **9.39× faster** than `exactextract` on GeoTIFF and **8.75× faster** on SKV; 1,000 complex 64+16-vertex polygons with holes run **6.53× faster** than `exactextract`.
5. **Optimal Parquet row-group size**: **10,000–50,000** spatially ordered rows balance compression, footer size, pruning granularity, and `TileCache` locality.

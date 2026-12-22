# Frozen Benchmark Protocol — Skarve SOTA Zonal Statistics Evaluation

- **Protocol version**: `sota-v1.0`
- **Frozen Skarve baseline commit**: `b4cc97f03ff81b158d1098b64a67436a4beeb0be` (no production engine modifications during the benchmark campaign)
- **Primary execution target**: Standard public-repository GitHub Actions runner (`ubuntu-24.04`, x86-64 Linux, free tier)
- **Random seed**: `20261221` (all synthetic catchment/hex generation and repetition ordering are deterministic)

---

## 1. Scientific Neutrality & Fairness Rules

1. **No cross-VM absolute comparisons**: All competing engines for a workload execute sequentially inside the *same* GitHub Actions VM job. Primary statistical claims use **paired within-runner ratios** (`competitor_ms / skarve_ms`) computed over matched repetition indices.
2. **Randomized execution order**: Within every repetition `r`, engine execution order is shuffled deterministically (`seed + sha256(workload_id) + r`) to neutralize drift, background load, and cache-ordering bias.
3. **Process & runtime isolation**:
   - Skarve links against Ubuntu 24.04 system `libgdal` (3.8.4) + `libdeflate` (1.19), matching its documented production build.
   - Competitors execute in a separate `conda-forge` environment (`GDAL >= 3.12`, `GEOS >= 3.14`, `exactextract`, `rasterio`, `rasterstats`, `r-terra`) with isolated `PATH` / `LD_LIBRARY_PATH` so no shared library or in-process cache leaks between engines.
   - Every timed measurement runs in its own isolated worker process so wall time, user+system CPU time, and exact kernel peak resident memory (`VmHWM` / `ru_maxrss`) are strictly attributed to that engine.
4. **Thread budget parity**: Single-threaded execution is enforced (`OMP_NUM_THREADS=1`, `OPENBLAS_NUM_THREADS=1`, `MKL_NUM_THREADS=1`, `GDAL_NUM_THREADS=1`, `GDAL_CACHEMAX=64`) on local CPU benchmarks so no engine gains unannounced multi-core parallelism over single-threaded Skarve. For remote HTTP benchmarks, Skarve's opt-in bounded parallel HTTP prefetch (`max_concurrency=4`) is explicitly labeled as a separate configuration alongside default `max_concurrency=1`.
5. **No hidden cache claims**: Filesystem cache state is explicitly disclosed. Where `sudo sh -c 'sync; echo 3 > /proc/sys/vm/drop_caches'` succeeds on the runner, cold-OS-cache runs are verified and labeled `os_cache=cold`; otherwise runs are strictly labeled `os_cache=warm` or `os_cache=uncontrolled`.
6. **Mandatory correctness gate**: Any engine failing declared numerical correctness thresholds on a workload is flagged and excluded from that workload's performance leaderboard (including Skarve).
7. **Mandatory adversarial reporting**: Workloads where Skarve loses (1-shot SKV compilation, tiny sub-pixel polygons, non-summarizable quantiles/medians, single-band read on row-grouped SKV, high-vertex boundary-only polygons) are included and reported verbatim.

---

## 2. Numerical Accuracy Classes (Never Combined in One Ranking)

### Class 1 — Exact Planar Fractional Pixel Coverage
Pixels partially intersected by a polygon are weighted by the exact fraction $c_i \in (0, 1]$ of pixel rectangle area inside the polygon in the raster's native CRS:
- `sum` $= \sum_i c_i v_i$
- `support` / `count` $= \sum_i c_i$
- `mean` $= (\sum_i c_i v_i) / (\sum_i c_i)$
- `min` $= \min_{c_i > 0} v_i$
- `max` $= \max_{c_i > 0} v_i$

Engines in Class 1:
| Engine ID | Implementation | Preprocessed? | Notes |
|---|---|---|---|
| `skarve-native` | Skarve Rust (`b4cc97f`) direct reader | No (original TIFF/COG) | Single `carve` and shared-tile-scan `cleave` batch |
| `skarve-skv` | Skarve Rust (`b4cc97f`) SKV v0 (`summaries=True`) | Yes (SKV compile) | Hierarchical summaries + byte-delta + libdeflate; compile cost reported separately & in Cat C/D |
| `skarve-skv-nosum` | Skarve Rust (`b4cc97f`) SKV v0 (`use_summaries=False`) | Yes (same SKV) | Ablation control isolating hierarchical summary gain from SKV layout/decode |
| `skarve-skv-rowgroup` | Skarve Rust (`b4cc97f`) SKV v0 (`payload_layout=row_group_v1`) | Yes (SKV compile) | Multi-band grouped layout (`band_group=20`) for 20-band demographics |
| `exactextract-feature` | `exactextract` C++ (via Python `exactextract` + `rasterio`) | No | `strategy="feature-sequential"` — strongest for single/sparse interactive queries |
| `exactextract-raster` | `exactextract` C++ (via Python `exactextract` + `rasterio`) | No | `strategy="raster-sequential"` — strongest for dense multi-polygon batch queries |
| `gdal-zonal-frac-feature` | GDAL 3.12+/3.13+ `gdal raster zonal-stats --pixels fractional --strategy feature` | No | Native C++ GDAL + GEOS 3.14 grid coverage (CLI & in-process `gdal.Run` where applicable) |
| `gdal-zonal-frac-raster` | GDAL 3.12+/3.13+ `gdal raster zonal-stats --pixels fractional --strategy raster` | No | Native C++ GDAL + GEOS 3.14 chunk-wise raster pass |
| `terra-exact` | R `terra::extract(..., exact=TRUE)` | No | C++ `terra` engine; tested on its fastest streaming `fun="sum"` path and 5-stat workloads |

### Class 2 — Discrete Pixel Inclusion (Center-Pixel / All-Touched)
Each pixel is assigned binary weight $c_i \in \{0, 1\}$. **Never ranked directly against Class 1**; reported in a separate leaderboard alongside its exact numerical error relative to Class 1 ground truth:
| Engine ID | Implementation | Inclusion Rule |
|---|---|---|
| `gdal-zonal-default` | GDAL 3.12+/3.13+ `gdal raster zonal-stats --pixels default` | GDAL default rasterization (center-pixel) |
| `rasterstats-center` | Python `rasterstats.zonal_stats(all_touched=False)` | Pixel center inside polygon |
| `rasterio-mask` | Python `rasterio.mask.mask` + NumPy | Pixel center inside polygon |

### Documented Competitor Exclusions (With Rationale)
- **`exactextractr` (R) / `exactextract` CLI**: Wraps the exact same C++ `libexactextract` engine already benchmarked via Python `exactextract`.
- **`PostGIS Raster`, `Apache Sedona`, `DuckDB` spatial/raster, `Dask`**: Database ingestion / JVM cluster / distributed scheduling architectures target cluster-scale ETL rather than embedded single-node file/object zonal statistics; requires separate Category H infrastructure outside a single 4-vCPU runner.
- **RAPIDS / `cuSpatial` / CUDA GPU implementations**: Standard free GitHub Actions runners (`ubuntu-24.04`) do not provide GPUs.
- **Google Earth Engine**: Proprietary hosted cloud SaaS with opaque multi-tenant backend scheduling and non-reproducible server hardware.
- **`QGIS`, `GRASS GIS`, `SAGA GIS`, `WhiteboxTools`, `PyGeoprocessing`, `GeoWombat`, `xarray-spatial`**: Either wrap GDAL/rasterio/NumPy under GUI/database-import overhead, lack exact fractional pixel coverage, or do not outperform direct C++ GDAL/exactextract kernels.

---

## 3. Correctness Thresholds

1. **Synthetic Pathological Oracle** (independent Shapely exact polygon–pixel intersection + `math.fsum` float64 accumulation on 8–10 pathological geometries: grid-aligned, sub-pixel `0.05 px`, hole, MultiPolygon, negative Float32, mixed NoData + NaN, outside/empty, thin sliver, large values):
   - `skarve-native` vs oracle: `abs_err <= 1e-8 + 1e-10 * |ref|` (strict native contract)
   - `skarve-skv` vs `skarve-native`: `abs_err <= 1e-9 + 1e-11 * |ref|` (lossless SKV contract)
   - Independent Class 1 engines (`exactextract`, `gdal-zonal-frac`, `terra-exact`) vs oracle: `abs_err <= 1e-5` OR `rel_err <= 1e-5`, exact null/empty agreement.
2. **Real-World Cross-Engine Validation**:
   - Every Class 1 engine is validated on real workload outputs against `skarve-native`: `rel_err <= 1e-4` (or `abs_err <= 1e-4` for near-zero values) on `sum`, `support`/`count`, `mean`, `min`, `max`, and `0` empty/non-empty mismatches.
   - Tighter `skarve-skv` vs `skarve-native` check: `rel_err <= 1e-9` (or `abs_err <= 1e-9`).

---

## 4. Real Public Datasets

All rasters and administrative polygons are downloaded automatically from official public URLs with SHA-256 checksums recorded in `dataset_manifest.json`:

1. **`worldcover_10m_cog`** — ESA WorldCover 10m 2021 v200 tile `N51E003` (CC BY 4.0, AWS S3 public COG). Untouched **36,000 × 36,000 = 1.296 billion pixels**, `uint8`, 1 band, DEFLATE, 1024×1024 tiles (~54.6 MB). Covers Antwerp, Ghent, coastal North Sea, Zeeland, Rotterdam.
2. **`copernicus_dem_30m_utm`** — Copernicus DEM GLO-30 2×2 tile mosaic over Belgium (`N50_00_E003_00`, `N50_00_E004_00`, `N50_00_E005_00`, `N51_00_E004_00`, Copernicus open license), projected to planar **EPSG:32631 (UTM 31N, 30 m)** Float32 tiled DEFLATE PREDICTOR=3 COG (~30–40M pixels; continuous terrain from coastal polders < 0 m to Ardennes highlands > 600 m).
3. **`worldpop_bel_100m`** — WorldPop 2020 Belgium 100m population counts (`bel_ppp_2020.tif`, CC BY 4.0), projected to planar **EPSG:32631 (100 m)** Float32 tiled DEFLATE COG (sparse coastal/border NoData, heterogeneous urban/rural population density).
4. **`worldpop_bel_20band`** — **20-band real demographic stack** built from 20 official WorldPop 2020 Belgium 100m age/sex Float32 GeoTIFFs (10 female + 10 male brackets, CC BY 4.0), stacked into a planar **EPSG:32631** 20-band tiled DEFLATE COG (`INTERLEAVE=BAND`, 256×256 tiles).
5. **Real Administrative Boundaries** — Official `geoBoundaries` gbOpen `BEL/ADM4` (Belgian municipalities) & `BEL/ADM3` (arrondissements) & `NLD/ADM2` (Dutch municipalities), plus fixed-seed deterministic catchment circles (1–60 km) and contiguous regular hexagonal grids (500–1,000 cells).

---

## 5. Benchmark Categories

- **Category A — Native GeoTIFF/COG Execution**: Untouched GeoTIFF/COG across all engines (single interactive polygons + multi-polygon batch, 1-band and 20-band).
- **Category B — Prepared SKV Execution & Summary Ablation**: `skarve-skv`, `skarve-skv-nosum`, and `skarve-skv-rowgroup` compared against all native competitors.
- **Category C — End-to-End One-Shot Execution**: Explicitly adds full SKV compilation wall time to `skarve-skv` single-query execution.
- **Category D — Persistent Repeated Queries & Break-Even Analysis**: 25 distinct catchments executed sequentially against an already-open dataset handle (`skarve-native`, `skarve-skv`, `exactextract`, `gdal`, `terra`, `rasterstats`), plus exact break-even query count $N^*$ where SKV compilation amortizes.
- **Category E — High-Throughput Batch Execution**: Full real municipal batch (~581 Belgian municipalities on 30m DEM & 20-band demographics) and 1,000-cell regular hex grid batch on 1.3B-pixel 10m WorldCover & 20-band demographics.
- **Category F — Architectural Scaling Law (Boundary vs. Interior Area)**: Concentric catchments of radius 1, 3, 10, 30, 60 km on 1.3B-pixel 10m WorldCover (~31k to ~113M pixels) measuring empirical scaling exponents vs area and perimeter.
- **Category G — Remote Object Storage (HTTP Range)**:
  - **G1a**: Metered loopback HTTP/1.1 range server (`0 ms` RTT) — exact HEAD/GET counts and body bytes read.
  - **G1b**: Metered WAN-emulated HTTP/1.1 range server (`35 ms` RTT) — testing default vs cold-start-tuned Skarve (`metadata_prefetch_bytes`, `small_read_page_bytes`, `max_concurrency=4`) and SKV against `/vsicurl/` (`exactextract`, `gdal-zonal-frac`, `rasterio`).
  - **G2**: Live public AWS S3 HTTPS directly against `esa-worldcover.s3.eu-central-1.amazonaws.com` and `copernicus-dem-30m.s3.amazonaws.com` (strictly separated from loopback results).
- **Category H — Adversarial Suite (Where Skarve Loses)**:
  1. `adv_tiny_subpixel`: 100 tiny sub-pixel polygons (< 1 pixel area each)
  2. `adv_one_shot_e2e`: 1-shot cold query charging full SKV compilation
  3. `adv_median_quantile`: Exact `median` + `quantiles (0.25, 0.50, 0.75)` where SKV summaries cannot skip interior tiles
  4. `adv_high_vertex_coastal`: High-vertex fragmented coastal MultiPolygon where almost every touched tile is a boundary tile
  5. `adv_single_band_rowgroup`: 1-band query against a 20-band `row_group_v1` SKV (exposing row-group over-read penalty)
  6. `adv_sum_only_vs_terra`: `sum`-only fast path comparing Skarve, `exactextract`, `gdal-zonal-frac`, and R `terra::extract(..., exact=TRUE, fun="sum")`

---

## 6. Statistical Analysis

- Primary effect size per workload pair: **median paired ratio** $\text{median}_r(t_{\text{comp}, r} / t_{\text{skarve}, r})$ with **10,000-resample paired bootstrap 95% confidence interval**.
- Aggregate summary across balanced workload families: **geometric mean of workload median speedups** (never an unweighted arithmetic average that hides regressions) alongside **win / loss / statistically inconclusive** counts (inconclusive if 95% CI includes `1.0×`).
- Every headline claim explicitly names the **strongest competing engine** on that workload and discloses worst-case losses.

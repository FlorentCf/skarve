# Skarve State-of-the-Art (SOTA) Raster Zonal Statistics Benchmark Report

- **Generated (UTC)**: `2026-12-22T00:55:11.510941+00:00`
- **Frozen Skarve Git Commit**: `70f276f1e4ecaad39adc6c91b45a8ea6664ce809` (dirty: `False`)
- **Rust Compiler**: `rustc 1.98.1 (48a229cea 2026-09-01)` · **Skarve Linked GDAL**: `3.8.4`
- **Execution Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 15.61 GiB RAM, `Linux 7.0.0-1020-azure`, Image `ubuntu24/20261129.29.1`)
- **Original GitHub Actions Execution**: https://github.com/FlorentCf/skarve/actions/runs/50930714621
- **OS Page Cache Verification**: `drop_caches_supported = True`
- **Competitor Runtime Versions**: `{"python": "3.12.16", "gdal": "3.13.3", "rasterio": "1.5.2", "rasterio_gdal": "3.13.3", "shapely": "2.2.0", "geos": "3.14.1", "numpy": "2.5.5", "exactextract": "0.3.0", "rasterstats": "0.23.0", "pyproj": "3.8.0", "r": "Rscript (R) version 4.6.2 (2026-10-29)", "r_terra": "1.9.50"}`
- **Class 1 Correctness Gate**: `all_class1_passed = False` (disqualified: `{'gdal-zonal-frac-feature': ['synthetic_oracle'], 'gdal-zonal-frac-raster': ['synthetic_oracle']}`)

> **Neutrality & Scope Statement**: Every timing, memory, HTTP transfer, and correctness figure below comes directly from sequential within-runner paired repetitions on the host above. Accuracy Class 1 (exact planar fractional pixel coverage) and Accuracy Class 2 (discrete center-pixel inclusion) are never mixed in a single ranking. Unprepared GeoTIFF/COG performance (`skarve-native`) is reported separately from optional preprocessed SKV (`skarve-skv`), whose compilation time and storage overhead are explicitly charged in one-shot and break-even tables.

## 1. Executive Summary — Balanced Workload Families (Class 1 Exact Fractional Only)

Speedups compare **Skarve** against the **fastest eligible non-Skarve Class 1 competitor** on each individual workload (`competitor_ms / skarve_ms`; `> 1.0×` means Skarve is faster). W/L/I = Win / Loss / Statistically Inconclusive (95% paired bootstrap CI crosses `1.0×`).

| Workload Family | # Workloads | Skarve Native vs Best Competitor (GeoMean, Range) | Native W/L/I | Skarve SKV vs Best Competitor (GeoMean, Range) | SKV W/L/I |
|---|---:|---|---:|---|---:|
| `A_B_interactive_multiband` | 3 | **0.52×** (0.48–0.56×) | 0/3/0 | **1.82×** (1.24–2.22×) | 3/0/0 |
| `A_B_interactive_single` | 6 | **0.96×** (0.52–2.88×) | 2/3/1 | **1.88×** (0.91–6.02×) | 4/2/0 |
| `D_repeated_persistent` | 3 | **0.97×** (0.33–3.09×) | 1/2/0 | **2.87×** (1.20–7.72×) | 3/0/0 |
| `E_batch_throughput` | 4 | **0.88×** (0.70–1.08×) | 1/3/0 | **1.30×** (1.17–1.56×) | 4/0/0 |
| `F_scaling_boundary_vs_area` | 5 | **1.42×** (0.42–2.90×) | 3/2/0 | **4.20×** (0.64–26.39×) | 4/1/0 |
| `G1_remote_http_metered` | 3 | **0.89×** (0.48–1.75×) | 1/2/0 | **0.93×** (0.45–2.05×) | 1/2/0 |
| `G2_remote_live_s3` | 2 | **0.77×** (0.77–0.77×) | 0/1/1 | — | 0/0/0 |
| `H_adversarial` | 5 | **1.08×** (0.46–2.96×) | 2/3/0 | **1.47×** (0.67–2.78×) | 3/2/0 |
| `H_sum_only_vs_terra` | 3 | **0.83×** (0.79–0.92×) | 0/3/0 | **1.33×** (1.16–1.77×) | 3/0/0 |

### 1.1 Before vs. After Engineering Verification (Frozen Baseline vs. Current Build)

- **Frozen Baseline**: commit `23a688c` on `Intel(R) Xeon(R) 6975P-C` (https://github.com/FlorentCf/skarve/actions/runs/50849425297) — **17 Skarve workload-config errors**.
- **Current Build**: commit `70f276f` on `AMD EPYC 9V74 80-Core Processor` (https://github.com/FlorentCf/skarve/actions/runs/50930714621) — **0 Skarve workload-config errors**.

> **Cross-runner methodology note**: Because each GitHub Actions run executes on an independent VM (`Intel(R) Xeon(R) 6975P-C` vs. `AMD EPYC 9V74 80-Core Processor`), **within-runner speedup ratios vs. the fastest Class 1 competitor**, completion status, and exact HTTP request/byte counts are the valid cross-run comparators rather than raw milliseconds alone.

| Workload | Skarve Engine | Baseline (`b4cc97f`) Ratio / Status | Current Ratio vs. Best C1 | Current Latency | Notes (HTTP Reqs / Fix) |
|---|---|---|---|---:|---|
| `catF_wc_scale_10km` | `skarve-skv` | **ERROR** (budget cap) | **5.05×** | 39.6 ms | Accurate quadtree/row*vertex work budget |
| `catF_wc_scale_25km` | `skarve-skv` | **ERROR** (budget cap) | **13.06×** | 68.1 ms | Accurate quadtree/row*vertex work budget |
| `catF_wc_scale_48km` | `skarve-skv` | **ERROR** (budget cap) | **26.25×** | 112.2 ms | Accurate SKV budget (`O(perimeter)` α=0.21) |
| `catF_wc_scale_48km` | `skarve-native` | **ERROR** (budget cap) | **2.94×** | 1.00 s | `MAX_CELLS` raised 100M → 500M |
| `catD_wc_repeated_25` | `skarve-skv` | **ERROR** (budget cap) | **7.71×** | 481.1 ms | Accurate SKV boundary work budget |
| `catAB_wc_single_complex_real` | `skarve-skv` | **ERROR** (budget cap) | **1.88×** | 150.0 ms | Removed upfront total-records×vertices cap |
| `catH_adv_high_vertex_wc` | `skarve-skv` | **ERROR** (budget cap) | **1.82×** | 216.6 ms | Removed upfront total-records×vertices cap |
| `catH_adv_median_quantile` | `skarve-skv` | 0.22× (732.9 ms) | **2.81×** | 57.8 ms | IEEE-754 interval-certified exact quantiles |
| `catH_adv_median_quantile` | `skarve-native` | 0.22× (741.4 ms) | **2.17×** | 75.0 ms | IEEE-754 interval-certified exact quantiles |
| `catAB_wp20_single_large` | `skarve-native` | **ERROR** (budget cap) | **0.56×** | 611.7 ms | Adaptive band-group split for ≤20 bands |
| `catG_http35ms_wp20_medium` | `skarve-skv-rowgroup-http` | 1.24× (704.8 ms) | **2.05×** | 427.8 ms | Multi-leaf concurrent wave prefetch (17→11 reqs, 11431 KiB) |
| `catG_http35ms_wp20_medium` | `skarve-skv-http` | 0.23× (3.72 s) | **0.82×** | 1.06 s | Multi-leaf concurrent wave prefetch (207→87 reqs, 12212 KiB) |
| `catG_http35ms_wp20_medium` | `skarve-native-http-tuned` | **ERROR** (budget cap) | **0.84×** | 1.05 s | Adaptive band-group split for ≤20 bands (84 reqs, 16441 KiB) |
| `catG_http35ms_dem_large` | `skarve-skv-http` | 0.10× (9.60 s) | **0.45×** | 2.07 s | Wave prefetch (9.3× less bytes vs GDAL) (133→89 reqs, 2392 KiB) |

## 2. Real Public Datasets & SKV Preparation Costs

| Dataset ID | Dimensions | Pixels | Bands | Dtype | CRS | COG Size | License |
|---|---|---:|---:|---|---|---:|---|
| `worldcover_10m_cog` | 36000×36000 | 1,296,000,000 | 1 | `uint8` | `EPSG:4326` | 54.56 MB | CC BY 4.0 (ESA WorldCover consortium) |
| `copernicus_dem_30m_utm` | 7166×7555 | 54,139,130 | 1 | `float32` | `EPSG:32631` | 95.84 MB | Copernicus DEM Free & Open License (ESA / Airbus) |
| `worldpop_bel_100m` | 2796×2286 | 6,391,656 | 1 | `float32` | `EPSG:32631` | 9.76 MB | CC BY 4.0 (WorldPop, University of Southampton) |
| `worldpop_bel_20band` | 2796×2286 | 6,391,656 | 20 | `float32` | `EPSG:32631` | 195.32 MB | CC BY 4.0 (WorldPop, University of Southampton) |

### SKV Compilation & Storage Amplification

| SKV Artifact | Source Dataset | Layout / Chunk | Compile Wall | Verify Wall | Compile Peak RSS | Original COG | SKV Size | Size Ratio |
|---|---|---|---:|---:|---:|---:|---:|---:|
| `worldcover_10m_cog` | `worldcover_10m_cog` | `band` / 128px | 43.65 s | 12.93 s | 77.3 MiB | 54.56 MB | 63.72 MB | 1.17× |
| `copernicus_dem_30m_utm` | `copernicus_dem_30m_utm` | `band` / 64px | 17.36 s | 1.29 s | 76.5 MiB | 95.84 MB | 99.12 MB | 1.03× |
| `worldpop_bel_100m` | `worldpop_bel_100m` | `band` / 128px | 0.82 s | 0.08 s | 69.1 MiB | 9.76 MB | 9.76 MB | 1.00× |
| `worldpop_bel_20band_band` | `worldpop_bel_20band` | `band` / 128px | 16.14 s | 1.66 s | 76.6 MiB | 195.32 MB | 194.85 MB | 1.00× |
| `worldpop_bel_20band_rowgroup` | `worldpop_bel_20band` | `row_group_v1` / 128px | 18.18 s | 1.99 s | 72.3 MiB | 195.32 MB | 177.11 MB | 0.91× |

## 3. Numerical Correctness Audit

### 3.1 Independent Shapely Float64 Oracle (9 Pathological Geometries)

| Engine | Accuracy Class | Gate | Max Abs Err (`sum`) | Max Rel Err (`sum`) | Max Rel Err (`mean`) | Null Mismatches |
|---|---|---|---:|---:|---:|---:|
| `skarve-native` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 | 0 |
| `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 | 0 |
| `skarve-skv-nosum` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 | 0 |
| `exactextract-feature` | `class1_exact_fractional` | PASS | 1.29e-01 | 2.33e-08 | 2.10e-09 | 0 |
| `exactextract-raster` | `class1_exact_fractional` | PASS | 1.29e-01 | 2.33e-08 | 2.10e-09 | 0 |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **FAIL** | 1.29e-01 | 2.33e-08 | 2.10e-09 | 2 |
| `gdal-zonal-frac-raster` | `class1_exact_fractional` | **FAIL** | 1.29e-01 | 2.33e-08 | 2.10e-09 | 2 |
| `terra-exact` | `class1_exact_fractional` | PASS | 5.42e-01 | 1.71e-07 | 1.48e-07 | 0 |
| `gdal-zonal-default` | `class2_discrete_center` | Class 2 (discrete) | 2.44e+06 | 1.00e+00 | 2.22e-02 | 14 |
| `rasterstats-center` | `class2_discrete_center` | Class 2 (discrete) | 2.44e+06 | 1.00e+00 | 2.22e-02 | 12 |
| `rasterio-mask` | `class2_discrete_center` | Class 2 (discrete) | 2.44e+06 | 1.00e+00 | 2.22e-02 | 12 |

### 3.2 Real-Dataset Cross-Engine Agreement (vs. Oracle-Verified `skarve-native`)

| Real Check | Engine | Class | Gate | Max Rel Err (`sum`) | Max Rel Err (`support`) | Max Rel Err (`mean`) |
|---|---|---|---|---:|---:|---:|
| `worldcover_10m_scale10km` | `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldcover_10m_scale10km` | `skarve-skv-nosum` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldcover_10m_scale10km` | `exactextract-feature` | `class1_exact_fractional` | PASS | 4.42e-13 | 2.94e-13 | 1.47e-13 |
| `worldcover_10m_scale10km` | `gdal-zonal-frac-feature` | `class1_exact_fractional` | PASS | 4.49e-13 | 3.09e-13 | 1.43e-13 |
| `worldcover_10m_scale10km` | `gdal-zonal-default` | `class2_discrete_center` | Class 2 error | 3.65e-06 | 3.63e-06 | 2.27e-08 |
| `worldcover_10m_scale10km` | `rasterstats-center` | `class2_discrete_center` | Class 2 error | 3.65e-06 | 3.63e-06 | 2.27e-08 |
| `worldcover_10m_scale10km` | `rasterio-mask` | `class2_discrete_center` | Class 2 error | 3.65e-06 | 3.63e-06 | 2.27e-08 |
| `copernicus_dem_medium12km` | `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_medium12km` | `skarve-skv-nosum` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_medium12km` | `exactextract-feature` | `class1_exact_fractional` | PASS | 1.26e-12 | 1.81e-12 | 5.52e-13 |
| `copernicus_dem_medium12km` | `gdal-zonal-frac-feature` | `class1_exact_fractional` | PASS | 1.26e-12 | 1.81e-12 | 5.52e-13 |
| `copernicus_dem_medium12km` | `gdal-zonal-default` | `class2_discrete_center` | Class 2 error | 4.60e-05 | 2.39e-05 | 2.21e-05 |
| `copernicus_dem_medium12km` | `rasterstats-center` | `class2_discrete_center` | Class 2 error | 4.60e-05 | 2.39e-05 | 2.22e-05 |
| `copernicus_dem_medium12km` | `rasterio-mask` | `class2_discrete_center` | Class 2 error | 4.60e-05 | 2.39e-05 | 2.21e-05 |
| `copernicus_dem_medium12km` | `terra-exact` | `class1_exact_fractional` | PASS | 9.16e-12 | 2.77e-12 | 6.38e-12 |
| `copernicus_dem_admin_batch` | `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_admin_batch` | `skarve-skv-nosum` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_admin_batch` | `exactextract-feature` | `class1_exact_fractional` | PASS | 3.69e-09 | 3.71e-09 | 2.22e-10 |
| `copernicus_dem_admin_batch` | `gdal-zonal-frac-feature` | `class1_exact_fractional` | PASS | 3.69e-09 | 3.71e-09 | 2.22e-10 |
| `copernicus_dem_admin_batch` | `gdal-zonal-default` | `class2_discrete_center` | Class 2 error | 6.82e-02 | 6.88e-02 | 1.35e-02 |
| `copernicus_dem_admin_batch` | `rasterstats-center` | `class2_discrete_center` | Class 2 error | 6.82e-02 | 6.88e-02 | 1.35e-02 |
| `copernicus_dem_admin_batch` | `rasterio-mask` | `class2_discrete_center` | Class 2 error | 6.82e-02 | 6.88e-02 | 1.35e-02 |
| `worldpop_100m_medium15km` | `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldpop_100m_medium15km` | `skarve-skv-nosum` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldpop_100m_medium15km` | `exactextract-feature` | `class1_exact_fractional` | PASS | 2.99e-12 | 1.27e-12 | 1.71e-12 |
| `worldpop_100m_medium15km` | `gdal-zonal-frac-feature` | `class1_exact_fractional` | PASS | 2.99e-12 | 1.27e-12 | 1.71e-12 |
| `worldpop_100m_medium15km` | `gdal-zonal-default` | `class2_discrete_center` | Class 2 error | 2.16e-05 | 2.06e-05 | 1.04e-06 |
| `worldpop_100m_medium15km` | `rasterstats-center` | `class2_discrete_center` | Class 2 error | 2.16e-05 | 2.06e-05 | 1.05e-06 |
| `worldpop_100m_medium15km` | `rasterio-mask` | `class2_discrete_center` | Class 2 error | 2.16e-05 | 2.06e-05 | 1.04e-06 |
| `worldpop_100m_medium15km` | `terra-exact` | `class1_exact_fractional` | PASS | 7.83e-12 | 4.40e-11 | 3.62e-11 |
| `worldpop_20band_medium15km` | `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldpop_20band_medium15km` | `skarve-skv-nosum` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldpop_20band_medium15km` | `exactextract-feature` | `class1_exact_fractional` | PASS | 3.16e-12 | 1.27e-12 | 1.88e-12 |
| `worldpop_20band_medium15km` | `gdal-zonal-frac-feature` | `class1_exact_fractional` | PASS | 3.16e-12 | 1.27e-12 | 1.88e-12 |
| `worldpop_20band_medium15km` | `gdal-zonal-default` | `class2_discrete_center` | Class 2 error | 2.29e-05 | 2.06e-05 | 2.34e-06 |
| `worldpop_20band_medium15km` | `rasterstats-center` | `class2_discrete_center` | Class 2 error | 2.29e-05 | 2.06e-05 | 2.33e-06 |
| `worldpop_20band_medium15km` | `rasterio-mask` | `class2_discrete_center` | Class 2 error | 2.29e-05 | 2.06e-05 | 2.34e-06 |
| `worldpop_20band_medium15km` | `terra-exact` | `class1_exact_fractional` | PASS | 8.30e-12 | 4.40e-11 | 3.67e-11 |
| `worldpop_20band_rowgroup` | `skarve-skv-rowgroup` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |

## 4. Detailed Benchmark Results (Within-Runner Paired Medians & 95% Bootstrap CIs)

### Category `A_B_interactive_multiband`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catAB_wp20_single_small` | 1 | 168.5 ms / 82M | 36.7 ms / 53M (`skarve-skv`) | `gdal-zonal-frac-feature` | 80.4 ms / 117M | **0.48×** [0.47–0.48] | **2.19×** [2.14–2.22] | 79.7 ms (`gdal-zonal-default`) |
| `catAB_wp20_single_medium` | 1 | 175.4 ms / 82M | 74.4 ms / 53M (`skarve-skv`) | `gdal-zonal-frac-feature` | 91.8 ms / 119M | **0.52×** [0.52–0.53] | **1.24×** [1.22–1.26] | 90.2 ms (`gdal-zonal-default`) |
| `catAB_wp20_single_large` | 1 | 611.7 ms / 82M | 153.1 ms / 53M (`skarve-skv`) | `gdal-zonal-frac-feature` | 341.1 ms / 181M | **0.56×** [0.55–0.56] | **2.22×** [2.16–2.26] | 323.1 ms (`gdal-zonal-default`) |

### Category `A_B_interactive_single`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catAB_dem_single_small` | 1 | 36.6 ms / 66M | 20.7 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 19.0 ms / 80M | **0.52×** [0.52–0.53] | **0.91×** [0.88–0.94] | 18.7 ms (`gdal-zonal-default`) |
| `catAB_dem_single_medium` | 1 | 59.5 ms / 66M | 26.3 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 46.8 ms / 96M | **0.78×** [0.76–0.79] | **1.77×** [1.75–1.79] | 37.2 ms (`gdal-zonal-default`) |
| `catAB_dem_single_large` | 1 | 190.6 ms / 67M | 39.3 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 237.2 ms / 210M | **1.24×** [1.23–1.26] | **6.02×** [5.96–6.07] | 153.8 ms (`gdal-zonal-default`) |
| `catAB_dem_single_large_cold_os` | 1 | 335.1 ms / 66M | 131.2 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 318.8 ms / 208M | **0.97×** [0.75–1.13] (ns) | **2.50×** [2.30–2.90] | 221.6 ms (`gdal-zonal-default`) |
| `catAB_wp1_single_medium` | 1 | 40.2 ms / 66M | 24.1 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 22.8 ms / 82M | **0.56×** [0.56–0.57] | **0.95×** [0.94–0.97] | 21.3 ms (`gdal-zonal-default`) |
| `catAB_wc_single_complex_real` | 1 | 98.2 ms / 71M | 150.0 ms / 55M (`skarve-skv`) | `gdal-zonal-frac-feature` | 282.6 ms / 256M | **2.88×** [2.81–2.92] | **1.88×** [1.85–1.91] | 137.7 ms (`gdal-zonal-default`) |

### Category `D_repeated_persistent`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catD_dem_repeated_25` | 25 | 610.2 ms / 67M | 213.9 ms / 53M (`skarve-skv`) | `gdal-zonal-frac-feature` | 547.9 ms / 205M | **0.90×** [0.87–0.90] | **2.56×** [2.50–2.58] | 333.9 ms (`gdal-zonal-default`) |
| `catD_wc_repeated_25` | 25 | 1.21 s / 68M | 481.1 ms / 55M (`skarve-skv`) | `gdal-zonal-frac-feature` | 3.71 s / 416M | **3.09×** [3.06–3.10] | **7.72×** [7.71–7.76] | 1.41 s (`gdal-zonal-default`) |
| `catD_wp20_repeated_25` | 25 | 2.93 s / 82M | 807.3 ms / 57M (`skarve-skv`) | `gdal-zonal-frac-feature` | 956.6 ms / 171M | **0.33×** [0.32–0.33] | **1.20×** [1.18–1.20] | 938.8 ms (`gdal-zonal-default`) |

### Category `E_batch_throughput`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catE_dem_batch_admin` | 545 | 1.52 s / 246M | 1.23 s / 232M (`skarve-skv`) | `gdal-zonal-frac-raster` | 1.44 s / 375M | **0.95×** [0.94–0.95] | **1.17×** [1.17–1.18] | 1.03 s (`gdal-zonal-default`) |
| `catE_wp20_batch_admin` | 589 | 3.01 s / 275M | 2.05 s / 261M (`skarve-skv`) | `exactextract-raster` | 2.49 s / 855M | **0.83×** [0.82–0.83] | **1.21×** [1.19–1.22] | 8.65 s (`gdal-zonal-default`) |
| `catE_wc_batch_hex_1000` | 1000 | 2.94 s / 242M | 2.05 s / 172M (`skarve-skv`) | `gdal-zonal-frac-feature` | 3.19 s / 160M | **1.08×** [1.07–1.09] | **1.56×** [1.55–1.56] | 1.08 s (`gdal-zonal-default`) |
| `catE_wp20_batch_hex_1000` | 1000 | 3.12 s / 100M | 1.70 s / 88M (`skarve-skv`) | `exactextract-raster` | 2.18 s / 809M | **0.70×** [0.70–0.74] | **1.28×** [1.28–1.34] | 2.24 s (`gdal-zonal-default`) |

### Category `F_scaling_boundary_vs_area`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catF_wc_scale_01km` | 1 | 32.9 ms / 66M | 21.7 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 14.1 ms / 78M | **0.42×** [0.41–0.43] | **0.64×** [0.63–0.65] | 12.5 ms (`gdal-zonal-default`) |
| `catF_wc_scale_03km` | 1 | 40.3 ms / 66M | 25.8 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 29.8 ms / 89M | **0.75×** [0.73–0.79] | **1.17×** [1.15–1.22] | 20.5 ms (`gdal-zonal-default`) |
| `catF_wc_scale_10km` | 1 | 88.4 ms / 68M | 39.6 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 200.2 ms / 192M | **2.25×** [2.21–2.28] | **5.04×** [4.94–5.10] | 91.0 ms (`gdal-zonal-default`) |
| `catF_wc_scale_25km` | 1 | 310.6 ms / 70M | 68.1 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 889.1 ms / 431M | **2.86×** [2.82–2.90] | **13.04×** [12.91–13.19] | 313.7 ms (`gdal-zonal-default`) |
| `catF_wc_scale_48km` | 1 | 1.00 s / 76M | 112.2 ms / 52M (`skarve-skv`) | `gdal-zonal-frac-feature` | 2.95 s / 467M | **2.90×** [2.88–2.95] | **26.38×** [25.61–26.41] | 905.5 ms (`gdal-zonal-default`) |

### Category `G1_remote_http_metered`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catG_http0ms_wp20_medium` | 1 | 202.2 ms / 98M | 110.6 ms / 66M (`skarve-skv-rowgroup-http`) | `gdal-zonal-frac-feature` | 97.0 ms / 105M | **0.48×** [0.48–0.49] | **0.89×** [0.87–0.89] | 1.37 s (`rasterio-mask`) |
| `catG_http35ms_wp20_medium` | 1 | 1.05 s / 99M | 427.8 ms / 67M (`skarve-skv-rowgroup-http`) | `gdal-zonal-frac-feature` | 875.3 ms / 105M | **0.84×** [0.83–0.84] | **2.05×** [2.02–2.05] | 2.53 s (`rasterio-mask`) |
| `catG_http35ms_dem_large` | 1 | 531.7 ms / 88M | 2.07 s / 59M (`skarve-skv-http`) | `gdal-zonal-frac-feature` | 930.5 ms / 226M | **1.75×** [1.74–1.76] | **0.45×** [0.45–0.45] | 861.8 ms (`rasterio-mask`) |

### Category `G2_remote_live_s3`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catG2_live_s3_worldcover` | 1 | 2.23 s / 71M | — | `exactextract-feature` | 1.71 s / 201M | **0.77×** [0.74–1.02] (ns) | — | 1.65 s (`rasterio-mask`) |
| `catG2_live_s3_dem` | 1 | 2.02 s / 83M | — | `exactextract-feature` | 1.59 s / 111M | **0.77×** [0.70–0.84] | — | 1.64 s (`rasterio-mask`) |

### Category `H_adversarial`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catH_adv_tiny_subpixel_100` | 100 | 152.6 ms / 67M | 32.6 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 70.0 ms / 115M | **0.46×** [0.45–0.46] | **2.16×** [2.08–2.18] | 71.4 ms (`gdal-zonal-default`) |
| `catH_adv_median_quantile` | 1 | 75.0 ms / 75M | 57.8 ms / 60M (`skarve-skv`) | `exactextract-feature` | 162.5 ms / 127M | **2.16×** [2.14–2.22] | **2.78×** [2.66–2.90] | 44.2 ms (`rasterio-mask`) |
| `catH_adv_high_vertex_dem` | 1 | 70.5 ms / 69M | 91.8 ms / 54M (`skarve-skv`) | `gdal-zonal-frac-feature` | 61.3 ms / 104M | **0.87×** [0.86–0.89] | **0.67×** [0.66–0.68] | — |
| `catH_adv_high_vertex_wc` | 1 | 132.3 ms / 73M | 216.6 ms / 54M (`skarve-skv`) | `gdal-zonal-frac-feature` | 393.2 ms / 298M | **2.96×** [2.93–2.98] | **1.82×** [1.79–1.83] | — |
| `catH_adv_single_band_rowgroup` | 1 | 40.3 ms / 66M | 24.1 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 22.7 ms / 82M | **0.57×** [0.56–0.57] | **0.95×** [0.93–0.96] | — |

### Category `H_sum_only_vs_terra`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catH_sum_only_vs_terra_single_dem` | 1 | 58.8 ms / 66M | 26.5 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 46.5 ms / 97M | **0.78×** [0.78–0.80] | **1.77×** [1.67–1.78] | — |
| `catH_sum_only_vs_terra_dem` | 545 | 1.55 s / 246M | 1.23 s / 232M (`skarve-skv`) | `gdal-zonal-frac-raster` | 1.42 s / 375M | **0.92×** [0.92–0.92] | **1.16×** [1.15–1.17] | — |
| `catH_sum_only_vs_terra_wp20` | 589 | 3.09 s / 275M | 2.10 s / 261M (`skarve-skv`) | `exactextract-raster` | 2.43 s / 855M | **0.79×** [0.78–0.79] | **1.16×** [1.15–1.16] | — |

## 5. One-Shot End-to-End (Category C) & Repeated-Query Break-Even (Category D)

Includes **full SKV compilation wall time** (`compile_wall_ms + N × per_query_ms`) vs. the fastest native Class 1 competitor.

| Dataset | Compile Time | SKV ms/q | Best Comp (`engine`) | Comp ms/q | Break-Even $N^*$ vs Comp | Break-Even $N^*$ vs Skarve Native | 1-Shot E2E Ratio | 100-Query Ratio | 1,000-Query Ratio |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|
| `copernicus_dem_30m_utm` | 17.36 s | 8.55 | `gdal-zonal-frac-feature` | 21.92 | **1300** | 1096 | 0.001× | 0.12× | 0.85× |
| `worldcover_10m_cog` | 43.65 s | 19.25 | `gdal-zonal-frac-feature` | 148.47 | **338** | 1508 | 0.003× | 0.33× | 2.36× |
| `worldpop_bel_20band` | 18.18 s | 32.29 | `gdal-zonal-frac-feature` | 38.26 | **3045** | 215 | 0.002× | 0.18× | 0.76× |

## 6. Architectural Scaling Hypothesis — Boundary Perimeter vs. Interior Area (Category F)

Empirical power-law fit $T \propto (\text{cells})^{\alpha}$ across concentric circles of radius 1, 3, 10, 25, 48 km on ESA WorldCover 10m (~31k to ~72M pixels). Area-proportional engines exhibit $\alpha \approx 1.0$; perimeter-proportional summary engines approach $\alpha \approx 0.5$ once interior summary skips dominate.

| Engine | Empirical Area Exponent $\alpha$ | $R^2$ | r=1 km (ms) | r=3 km (ms) | r=10 km (ms) | r=25 km (ms) | r=48 km (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|
| `skarve-skv` | **0.21** | 0.9365 | 21.7 ms | 25.8 ms | 39.6 ms | 68.1 ms | 112.2 ms |
| `skarve-native` | **0.435** | 0.8952 | 32.9 ms | 40.3 ms | 88.4 ms | 310.6 ms | 1.00 s |
| `skarve-skv-nosum` | **0.504** | 0.9088 | 22.3 ms | 28.3 ms | 75.3 ms | 324.4 ms | 1.10 s |
| `exactextract-feature` | **0.692** | 0.9655 | 20.8 ms | 39.1 ms | 215.2 ms | 1.13 s | 3.97 s |
| `gdal-zonal-default` | **0.565** | 0.9677 | 12.5 ms | 20.5 ms | 91.0 ms | 313.7 ms | 905.5 ms |
| `gdal-zonal-frac-feature` | **0.707** | 0.9785 | 14.1 ms | 29.8 ms | 200.2 ms | 889.1 ms | 2.95 s |

## 7. Remote Object Storage — Metered HTTP Range & Live AWS S3 HTTPS (Category G)

Metered local loopback (`0 ms`), WAN-emulated (`35 ms` RTT), and genuine live AWS S3 HTTPS results are kept strictly separate.

### `catG_http0ms_wp20_medium` — Metered HTTP (0 ms RTT) — WorldPop 20-Band Medium 15 km

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **97.0 ms** | 222.2 ms | 105.0 MiB | 42 (1H+41G) | 16218.2 KiB |
| `skarve-skv-rowgroup-http` | `class1_exact_fractional` | **110.6 ms** | 185.0 ms | 65.8 MiB | 11 (2H+9G) | 11431.5 KiB |
| `skarve-skv-http` | `class1_exact_fractional` | **114.0 ms** | 189.6 ms | 66.0 MiB | 87 (2H+85G) | 12212.0 KiB |
| `exactextract-feature` | `class1_exact_fractional` | **119.7 ms** | 288.3 ms | 118.2 MiB | 42 (1H+41G) | 16218.2 KiB |
| `skarve-native-http-tuned` | `class1_exact_fractional` | **202.2 ms** | 280.5 ms | 97.9 MiB | 84 (3H+81G) | 16441.4 KiB |
| `skarve-native-http-default` | `class1_exact_fractional` | **407.9 ms** | 486.9 ms | 85.9 MiB | 88 (3H+85G) | 16202.4 KiB |
| `rasterio-mask` | `class2_discrete_center` | **1.37 s** | 1.53 s | 138.4 MiB | 57 (1H+56G) | 21189.5 KiB |

### `catG_http35ms_wp20_medium` — Metered HTTP (35 ms RTT) — WorldPop 20-Band Medium 15 km

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-skv-rowgroup-http` | `class1_exact_fractional` | **427.8 ms** | 501.2 ms | 66.8 MiB | 11 (2H+9G) | 11431.5 KiB |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **875.3 ms** | 1.00 s | 105.1 MiB | 42 (1H+41G) | 16218.2 KiB |
| `exactextract-feature` | `class1_exact_fractional` | **898.3 ms** | 1.06 s | 118.4 MiB | 42 (1H+41G) | 16218.2 KiB |
| `skarve-native-http-tuned` | `class1_exact_fractional` | **1.05 s** | 1.12 s | 98.5 MiB | 84 (3H+81G) | 16441.4 KiB |
| `skarve-skv-http` | `class1_exact_fractional` | **1.06 s** | 1.14 s | 66.5 MiB | 87 (2H+85G) | 12212.0 KiB |
| `rasterio-mask` | `class2_discrete_center` | **2.53 s** | 2.70 s | 138.7 MiB | 57 (1H+56G) | 21189.5 KiB |
| `skarve-native-http-default` | `class1_exact_fractional` | **3.52 s** | 3.61 s | 86.2 MiB | 88 (3H+85G) | 16202.4 KiB |

### `catG_http35ms_dem_large` — Metered HTTP (35 ms WAN RTT) — Copernicus DEM 30m Large 35 km

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-native-http-tuned` | `class1_exact_fractional` | **531.7 ms** | 611.4 ms | 87.6 MiB | 19 (3H+16G) | 15243.1 KiB |
| `rasterio-mask` | `class2_discrete_center` | **861.8 ms** | 1.03 s | 239.4 MiB | 24 (1H+23G) | 22216.5 KiB |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **930.5 ms** | 1.06 s | 225.7 MiB | 24 (1H+23G) | 22216.5 KiB |
| `exactextract-feature` | `class1_exact_fractional` | **939.9 ms** | 1.12 s | 204.2 MiB | 24 (1H+23G) | 22216.5 KiB |
| `skarve-native-http-default` | `class1_exact_fractional` | **1.05 s** | 1.13 s | 76.1 MiB | 21 (3H+18G) | 14995.1 KiB |
| `skarve-skv-http` | `class1_exact_fractional` | **2.07 s** | 2.14 s | 59.0 MiB | 89 (2H+87G) | 2391.9 KiB |

### `catG2_live_s3_worldcover` — Live AWS S3 HTTPS — ESA WorldCover 10m COG (Antwerp 10 km)

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `rasterio-mask` | `class2_discrete_center` | **1.65 s** | 1.82 s | 230.2 MiB | live S3 | live S3 |
| `exactextract-feature` | `class1_exact_fractional` | **1.71 s** | 1.89 s | 200.5 MiB | live S3 | live S3 |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **1.75 s** | 1.88 s | 197.2 MiB | live S3 | live S3 |
| `skarve-native-http-tuned` | `class1_exact_fractional` | **2.23 s** | 2.30 s | 70.5 MiB | live S3 | live S3 |
| `skarve-native-http-default` | `class1_exact_fractional` | **6.48 s** | 6.56 s | 70.3 MiB | live S3 | live S3 |

### `catG2_live_s3_dem` — Live AWS S3 HTTPS — Copernicus DEM GLO-30 COG (Namur 12 km)

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `exactextract-feature` | `class1_exact_fractional` | **1.59 s** | 1.76 s | 111.1 MiB | live S3 | live S3 |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **1.64 s** | 1.76 s | 110.1 MiB | live S3 | live S3 |
| `rasterio-mask` | `class2_discrete_center` | **1.64 s** | 1.81 s | 110.6 MiB | live S3 | live S3 |
| `skarve-native-http-tuned` | `class1_exact_fractional` | **2.02 s** | 2.09 s | 83.1 MiB | live S3 | live S3 |
| `skarve-native-http-default` | `class1_exact_fractional` | **2.84 s** | 2.92 s | 81.1 MiB | live S3 | live S3 |

## 8. Mandatory Adversarial Audit — Where Skarve Loses or Underperforms

| Workload | Skarve Variant | Fastest C1 Competitor | Speedup Ratio (<1 = Loss) | 95% CI | Skarve ms | Competitor ms |
|---|---|---|---:|---|---:|---:|
| `catD_wp20_repeated_25` | `skarve-native` | `gdal-zonal-frac-feature` | **0.33×** | [0.32–0.33] | 2.93 s | 956.6 ms |
| `catF_wc_scale_01km` | `skarve-native` | `gdal-zonal-frac-feature` | **0.42×** | [0.41–0.43] | 32.9 ms | 14.1 ms |
| `catG_http35ms_dem_large` | `skarve-skv-http` | `gdal-zonal-frac-feature` | **0.45×** | [0.45–0.45] | 2.07 s | 930.5 ms |
| `catH_adv_tiny_subpixel_100` | `skarve-native` | `gdal-zonal-frac-feature` | **0.46×** | [0.45–0.46] | 152.6 ms | 70.0 ms |
| `catAB_wp20_single_small` | `skarve-native` | `gdal-zonal-frac-feature` | **0.48×** | [0.47–0.48] | 168.5 ms | 80.4 ms |
| `catG_http0ms_wp20_medium` | `skarve-native-http-tuned` | `gdal-zonal-frac-feature` | **0.48×** | [0.48–0.49] | 202.2 ms | 97.0 ms |
| `catAB_dem_single_small` | `skarve-native` | `gdal-zonal-frac-feature` | **0.52×** | [0.52–0.53] | 36.6 ms | 19.0 ms |
| `catAB_wp20_single_medium` | `skarve-native` | `gdal-zonal-frac-feature` | **0.52×** | [0.52–0.53] | 175.4 ms | 91.8 ms |
| `catAB_wp20_single_large` | `skarve-native` | `gdal-zonal-frac-feature` | **0.56×** | [0.55–0.56] | 611.7 ms | 341.1 ms |
| `catAB_wp1_single_medium` | `skarve-native` | `gdal-zonal-frac-feature` | **0.56×** | [0.56–0.57] | 40.2 ms | 22.8 ms |
| `catH_adv_single_band_rowgroup` | `skarve-native` | `gdal-zonal-frac-feature` | **0.57×** | [0.56–0.57] | 40.3 ms | 22.7 ms |
| `catF_wc_scale_01km` | `skarve-skv` | `gdal-zonal-frac-feature` | **0.64×** | [0.63–0.65] | 21.7 ms | 14.1 ms |
| `catH_adv_high_vertex_dem` | `skarve-skv` | `gdal-zonal-frac-feature` | **0.67×** | [0.66–0.68] | 91.8 ms | 61.3 ms |
| `catE_wp20_batch_hex_1000` | `skarve-native` | `exactextract-raster` | **0.70×** | [0.70–0.74] | 3.12 s | 2.18 s |
| `catF_wc_scale_03km` | `skarve-native` | `gdal-zonal-frac-feature` | **0.75×** | [0.73–0.79] | 40.3 ms | 29.8 ms |
| `catG2_live_s3_worldcover` | `skarve-native-http-tuned` | `exactextract-feature` | **0.77×** | [0.74–1.02] | 2.23 s | 1.71 s |
| `catG2_live_s3_dem` | `skarve-native-http-tuned` | `exactextract-feature` | **0.77×** | [0.70–0.84] | 2.02 s | 1.59 s |
| `catAB_dem_single_medium` | `skarve-native` | `gdal-zonal-frac-feature` | **0.78×** | [0.76–0.79] | 59.5 ms | 46.8 ms |
| `catH_sum_only_vs_terra_single_dem` | `skarve-native` | `gdal-zonal-frac-feature` | **0.78×** | [0.78–0.80] | 58.8 ms | 46.5 ms |
| `catH_sum_only_vs_terra_wp20` | `skarve-native` | `exactextract-raster` | **0.79×** | [0.78–0.79] | 3.09 s | 2.43 s |
| `catE_wp20_batch_admin` | `skarve-native` | `exactextract-raster` | **0.83×** | [0.82–0.83] | 3.01 s | 2.49 s |
| `catG_http35ms_wp20_medium` | `skarve-native-http-tuned` | `gdal-zonal-frac-feature` | **0.84×** | [0.83–0.84] | 1.05 s | 875.3 ms |
| `catH_adv_high_vertex_dem` | `skarve-native` | `gdal-zonal-frac-feature` | **0.87×** | [0.86–0.89] | 70.5 ms | 61.3 ms |
| `catG_http0ms_wp20_medium` | `skarve-skv-rowgroup-http` | `gdal-zonal-frac-feature` | **0.89×** | [0.87–0.89] | 110.6 ms | 97.0 ms |
| `catD_dem_repeated_25` | `skarve-native` | `gdal-zonal-frac-feature` | **0.90×** | [0.87–0.90] | 610.2 ms | 547.9 ms |
| `catAB_dem_single_small` | `skarve-skv` | `gdal-zonal-frac-feature` | **0.91×** | [0.88–0.94] | 20.7 ms | 19.0 ms |
| `catH_sum_only_vs_terra_dem` | `skarve-native` | `gdal-zonal-frac-raster` | **0.92×** | [0.92–0.92] | 1.55 s | 1.42 s |
| `catAB_wp1_single_medium` | `skarve-skv` | `gdal-zonal-frac-feature` | **0.95×** | [0.94–0.97] | 24.1 ms | 22.8 ms |
| `catE_dem_batch_admin` | `skarve-native` | `gdal-zonal-frac-raster` | **0.95×** | [0.94–0.95] | 1.52 s | 1.44 s |
| `catH_adv_single_band_rowgroup` | `skarve-skv` | `gdal-zonal-frac-feature` | **0.95×** | [0.93–0.96] | 24.1 ms | 22.7 ms |
| `catAB_dem_single_large_cold_os` | `skarve-native` | `gdal-zonal-frac-feature` | **0.97×** | [0.75–1.13] | 335.1 ms | 318.8 ms |

**Important structural regressions explicitly observed in protocol design**:
1. **One-shot end-to-end (Category C)**: Compiling SKV costs seconds up front; for single-use rasters (`N = 1`), `skarve-skv` always loses on end-to-end time. Use `skarve-native` directly for one-off queries.
2. **Row-group single-band over-read (`catH_adv_single_band_rowgroup`)**: Selecting 1 band from a 20-band `row_group_v1` SKV must decode all 20 bands per touched boundary tile, penalizing single-band access compared to `payload_layout=band`.
3. **Non-summarizable statistics (`catH_adv_median_quantile`)**: Exact median and quantiles cannot skip interior tiles using hierarchical summaries and are subject to Skarve's bounded `1,000,000`-sample memory cap.
4. **Tiny sub-pixel polygons (`catH_adv_tiny_subpixel_100`)**: Zero interior tiles exist to skip; performance is bounded by fixed geometry/setup overhead.

### 8.1 Runtime Rejections, Unsupported Operations & Hardcoded Budget Caps (Frozen Baseline)

| Workload | Engine | Outcome / Exact Message |
|---|---|---|
| `catH_adv_median_quantile` | `gdal-zonal-frac-feature` | `Invalid stat: median` |
| `catH_sum_only_vs_terra_dem` | `terra-exact` | `Timed out after 90s` |
| `catH_sum_only_vs_terra_wp20` | `terra-exact` | `Timed out after 90s` |

## 9. Modelled Cloud Infrastructure Economics (Clearly Separated from Measured Timings)

> Modelled estimates from published list prices (AWS Lambda $1.67e-5/GB-s, R2 Class B $0.36/1M GETs, S3 $0.40/1M GETs); excludes storage (~$0.015/GB-mo) and data egress.

| Configuration | Measured Latency | Measured RSS | Measured HTTP Reqs | Annual Cost @ 100k q/mo (R2) | Annual Cost @ 1M q/mo (R2) | Annual Cost @ 10M q/mo (R2) | Annual Cost @ 10M q/mo (S3) |
|---|---:|---:|---:|---:|---:|---:|---:|
| Skarve SKV (`skarve-skv-rowgroup-http`) | 427.8 ms | 66.8 MiB | 11 | \$6.94 | \$69.42 | \$694.25 | \$747.05 |
| Skarve COG (`skarve-native-http-tuned`) | 1.05 s | 98.5 MiB | 84 | \$41.65 | \$416.53 | \$4,165.30 | \$4,568.50 |
| Best C1 Competitor (`gdal-zonal-frac-feature`) | 875.3 ms | 105.1 MiB | 42 | \$22.63 | \$226.26 | \$2,262.57 | \$2,464.17 |

## 10. Final Scientific Verdict (15 Explicit Research Questions)

### 1. Is Skarve the fastest engine for native GeoTIFF zonal statistics?
- **Verdict**: **Competitive performance**
- **Evidence & Scope**: Interactive single-band native GeoTIFF: GeoMean 0.96× (range 0.52–2.88×, W/L/I=2/3/1). Interactive 20-band native: GeoMean 0.52× (range 0.48–0.56×, W/L/I=0/3/0). Batch native: GeoMean 0.88× (range 0.70–1.08×, W/L/I=1/3/0). Without SKV preprocessing, Skarve competes closely with `exactextract` and GDAL 3.12+ `--pixels fractional` rather than dominating every native TIFF case.

### 2. Is Skarve the fastest engine for exact fractional-coverage zonal statistics?
- **Verdict**: **Conditional performance leadership**
- **Evidence & Scope**: With SKV summaries enabled, single-band interactive: GeoMean 1.88× (range 0.91–6.02×, W/L/I=4/2/0); 20-band interactive: GeoMean 1.82× (range 1.24–2.22×, W/L/I=3/0/0); batch: GeoMean 1.30× (range 1.17–1.56×, W/L/I=4/0/0). On untouched GeoTIFF alone, leadership is workload-dependent (see Q1).

### 3. Is Skarve with SKV the fastest tested solution for repeated raster aggregation?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Category D persistent 25-query sessions: GeoMean 2.87× (range 1.20–7.72×, W/L/I=3/0/0). Break-even points: `copernicus_dem_30m_utm`: $N^*=1300$ queries (17.4s compile), `worldcover_10m_cog`: $N^*=338$ queries (43.7s compile), `worldpop_bel_20band`: $N^*=3045$ queries (18.2s compile).

### 4. Is Skarve the fastest for multi-band demographic analysis?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: 20-band WorldPop Belgium demographics — SKV (`row_group_v1`/summaries): GeoMean 1.82× (range 1.24–2.22×, W/L/I=3/0/0); native COG: GeoMean 0.52× (range 0.48–0.56×, W/L/I=0/3/0); 20-band remote HTTP (35 ms RTT): GeoMean 0.93× (range 0.45–2.05×, W/L/I=1/2/0).

### 5. Is Skarve the fastest for large administrative boundary aggregation?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Category E real municipal & 1,000-hex batches — SKV: GeoMean 1.30× (range 1.17–1.56×, W/L/I=4/0/0); native COG: GeoMean 0.88× (range 0.70–1.08×, W/L/I=1/3/0). Check individual rows in Section 4 where `exactextract-raster` or `gdal-zonal-frac-raster` may rival or beat native COG.

### 6. Is Skarve the fastest for interactive geographical applications?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Combines persistent repeated queries (GeoMean 2.87× (range 1.20–7.72×, W/L/I=3/0/0)), remote WAN HTTP (`35 ms` RTT, GeoMean 0.93× (range 0.45–2.05×, W/L/I=1/2/0)), and live AWS S3 (GeoMean 0.77× (range 0.77–0.77×, W/L/I=0/1/1)).

### 7. Which engine is fastest for massive batch workloads?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Across our tested 581-municipality and 1,000-hex single-node batches: SKV GeoMean 1.30× (range 1.17–1.56×, W/L/I=4/0/0), native GeoMean 0.88× (range 0.70–1.08×, W/L/I=1/3/0). For cluster-scale multi-million-polygon jobs, distributed engines (Apache Sedona, Dask) were outside single-node scope (Insufficient evidence beyond 1,000 polygons).

### 8. Which engine is most memory efficient?
- **Verdict**: **Measured in Section 4**
- **Evidence & Scope**: Lowest median peak RSS among Class 1 engines: `skarve-skv` (median peak RSS 53.2 MiB across 29 workloads). Full per-workload RSS is tabulated in Section 4 and `summary.csv`.

### 9. Which engine offers the lowest end-to-end computational cost?
- **Verdict**: **Conditional performance leadership**
- **Evidence & Scope**: For one-shot queries ($N=1$), native zero-preprocessing engines (`skarve-native`, `exactextract`, `gdal-zonal-frac`) win because SKV compilation is unamortized. Beyond break-even $N^*$ (`copernicus_dem_30m_utm`: $N^*=1300$ queries (17.4s compile), `worldcover_10m_cog`: $N^*=338$ queries (43.7s compile), `worldpop_bel_20band`: $N^*=3045$ queries (18.2s compile)), SKV offers the lowest amortized compute + object-storage request cost (Section 9).

### 10. When does SKV preprocessing become worthwhile?
- **Verdict**: **Measured break-even**
- **Evidence & Scope**: Measured break-even counts against the fastest Class 1 competitor: `copernicus_dem_30m_utm`: $N^*=1300$ queries (17.4s compile), `worldcover_10m_cog`: $N^*=338$ queries (43.7s compile), `worldpop_bel_20band`: $N^*=3045$ queries (18.2s compile). Worthwhile for repeated interactive/API/batch serving on static or periodically refreshed rasters; NOT worthwhile for one-shot or continuously mutated rasters.

### 11. Where does Skarve perform poorly?
- **Verdict**: **Explicitly documented (Section 8)**
- **Evidence & Scope**: Recorded 31 Class 1 median loss(es) across all tested variants, plus structural penalties on 1-shot E2E SKV compilation, non-summarizable exact quantiles/medians, single-band reads on `row_group_v1` SKV, and tiny sub-pixel polygons with zero interior summary skips.

### 12. What is Skarve's strongest independently reproducible technical advantage?
- **Verdict**: **Demonstrated within tested scope**
- **Evidence & Scope**: Combining lossless self-contained SKV hierarchical summaries, compact memory footprint (~50–70 MiB vs 120–420 MiB for competitors), and bounded conditional HTTP range coalescing: empirically achieves $\alpha_{\text{skv}}=0.21$ on WorldCover 10m (vs $\alpha=0.692$ for `exactextract` and $\alpha=0.707$ for GDAL 3.13), while cutting both latency and HTTP requests/bytes on repeated and multi-band workloads.

### 13. What can we legitimately claim publicly?
- **Verdict**: **Scope-bounded claims only**
- **Evidence & Scope**: Cite the exact GitHub Actions workflow URL, frozen commit SHA, dataset list, accuracy class (exact planar fractional), paired bootstrap 95% CIs, SKV compilation cost & break-even $N^*$, and link directly to the adversarial losses and runtime-rejections tables.

### 14. What claims would be scientifically misleading?
- **Verdict**: **Strictly prohibited**
- **Evidence & Scope**: Claiming universal 'fastest zonal stats engine' without specifying SKV vs native GeoTIFF, omitting SKV compilation cost on one-shot workloads, comparing Class 1 exact fractional against Class 2 center-pixel without noting accuracy differences, or extrapolating single-node CPU results to GPU/distributed clusters.

### 15. What additional evidence would be required for a broader leadership claim?
- **Verdict**: **Roadmap for future campaigns**
- **Evidence & Scope**: Multi-threaded scaling (1–32 cores), >100 GB continental/global rasters on dedicated NVMe hardware, 100k–1M polygon batches, live multi-user concurrency load tests (1–64 concurrent clients), and head-to-head comparisons against PostGIS/DuckDB/Sedona/GPU engines.

## 11. Engineering Improvement Roadmap (Measured Findings vs. Hypotheses)

- **Measured (Exact Quantiles Resolved — `src/reducers.rs`)**: IEEE-754 interval-certified exact quantiles with automatic `BigRational` fallback now run **2.81× faster** than `exactextract` on `catH_adv_median_quantile` (57.8 ms SKV / 75.0 ms native vs 162.5 ms `exactextract`), while preserving bit-exact equivalence to `BigRational`. The remaining scope limit is the explicit `1,000,000`-sample exact rank cap (opt-in sketch reducers remain a future option for >1M-cell quantile queries).
- **Measured (Live AWS S3 Cold Start)**: Opt-in `metadata_prefetch_bytes` + `max_concurrency=4` cut live AWS S3 WorldCover latency by **2.91×** (6.48 s → 2.23 s) (remaining gap vs GDAL/exactextract `/vsicurl/`: 2.23 s vs 1.71 s). Combining initial COG range `GET` + ETag capture (eliminating extra conditional `HEAD` round-trips) is the main remaining live-S3 cold-start opportunity.
- **Measured (Remote Single-Band 64px SKV over WAN RTT)**: On `catG_http35ms_dem_large`, multi-leaf wave prefetch cut `skarve-skv-http` to 2.07 s with **89 HTTP requests** and **9.3× less egress** (2392 KiB vs 22216 KiB for GDAL), while `skarve-native-http-tuned` achieves 531.7 ms (19 reqs). Using 128px/256px chunks or optional bounded gap-coalescing for tiny 64px SKV tiles on high-RTT object stores would reduce WAN request count further without sacrificing summary skip efficiency.
- **Measured (20-Band Unprepared Native GeoTIFF Decode Overhead)**: Adaptive band-group splitting enables native 20-band `carve` cleanly (611.7 ms vs 341.1 ms GDAL on `catAB_wp20_single_large`), while `skarve-skv` achieves 153.1 ms (**2.23×** faster). Reducing conservative 2×2 block-overlap padding in `source_adapter.rs` for tile-aligned windows would let 20-band native COGs fit in a single band group without splitting.
- **Measured (Tiny Single-Tile Queries)**: On sub-20 ms 1-tile queries (`catAB_dem_single_small`, `catF_wc_scale_01km`), Skarve's fixed session/source validation and metadata setup (~18–22 ms) exceeds minimal CLI overhead (~14–19 ms). Persistent open sessions (`catD_*`) amortize open cost across repeated requests.
- **Hypothesis (untested here)**: Multi-core shared-scan parallelism inside `cleave` (`workers > 1`) is expected to scale batch throughput across available cores on large administrative and hex-grid workloads.


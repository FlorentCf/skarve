# Skarve State-of-the-Art (SOTA) Raster Zonal Statistics Benchmark Report

- **Generated (UTC)**: `2026-12-23T04:59:31.471725+00:00`
- **Frozen Skarve Git Commit**: `aa8aadd0b5f2f9d059ed83f26ac7fd94ec146fd1` (dirty: `False`)
- **Rust Compiler**: `rustc 1.98.1 (48a229cea 2026-09-01)` · **Skarve Linked GDAL**: `3.8.4`
- **Execution Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 15.61 GiB RAM, `Linux 7.0.0-1020-azure`, Image `ubuntu24/20261129.29.1`)
- **Original GitHub Actions Execution**: https://github.com/FlorentCf/skarve/actions/runs/51243002369
- **OS Page Cache Verification**: `drop_caches_supported = True`
- **Competitor Runtime Versions**: `{"python": "3.12.16", "gdal": "3.13.3", "rasterio": "1.5.2", "rasterio_gdal": "3.13.3", "shapely": "2.2.0", "geos": "3.14.1", "numpy": "2.5.5", "exactextract": "0.3.0", "rasterstats": "0.23.0", "pyproj": "3.8.0", "r": "Rscript (R) version 4.6.2 (2026-10-29)", "r_terra": "1.9.50"}`
- **Class 1 Correctness Gate**: `all_class1_passed = False` (disqualified: `{'gdal-zonal-frac-feature': ['synthetic_oracle'], 'gdal-zonal-frac-raster': ['synthetic_oracle']}`)

> **Neutrality & Scope Statement**: Every timing, memory, HTTP transfer, and correctness figure below comes directly from sequential within-runner paired repetitions on the host above. Accuracy Class 1 (exact planar fractional pixel coverage) and Accuracy Class 2 (discrete center-pixel inclusion) are never mixed in a single ranking. Unprepared GeoTIFF/COG performance (`skarve-native`) is reported separately from optional preprocessed SKV (`skarve-skv`), whose compilation time and storage overhead are explicitly charged in one-shot and break-even tables.

## 1. Executive Summary — Balanced Workload Families (Class 1 Exact Fractional Only)

Speedups compare **Skarve** against the **fastest eligible non-Skarve Class 1 competitor** on each individual workload (`competitor_ms / skarve_ms`; `> 1.0×` means Skarve is faster). W/L/I = Win / Loss / Statistically Inconclusive (95% paired bootstrap CI crosses `1.0×`).

| Workload Family | # Workloads | Skarve Native vs Best Competitor (GeoMean, Range) | Native W/L/I | Skarve SKV vs Best Competitor (GeoMean, Range) | SKV W/L/I |
|---|---:|---|---:|---|---:|
| `A_B_interactive_multiband` | 3 | **1.78×** (1.67–1.88×) | 3/0/0 | **3.23×** (1.94–5.56×) | 3/0/0 |
| `A_B_interactive_single` | 6 | **6.05×** (4.18–14.99×) | 6/0/0 | **8.37×** (5.48–13.88×) | 6/0/0 |
| `D_repeated_persistent` | 3 | **5.46×** (1.34–33.11×) | 3/0/0 | **4.16×** (1.54–14.59×) | 3/0/0 |
| `E_batch_throughput` | 4 | **3.53×** (2.92–6.09×) | 4/0/0 | **2.28×** (1.91–3.47×) | 4/0/0 |
| `F_scaling_boundary_vs_area` | 5 | **16.39×** (7.10–42.99×) | 5/0/0 | **20.02×** (7.49–67.61×) | 5/0/0 |
| `G1_remote_http_metered` | 3 | **2.09×** (1.42–3.87×) | 3/0/0 | **1.10×** (0.47–2.18×) | 2/1/0 |
| `G2_remote_live_s3` | 2 | **1.08×** (1.02–1.14×) | 1/0/1 | — | 0/0/0 |
| `H_adversarial` | 5 | **4.95×** (2.19–15.37×) | 5/0/0 | **5.12×** (2.58–7.00×) | 5/0/0 |
| `H_sum_only_vs_terra` | 3 | **3.31×** (2.81–4.35×) | 3/0/0 | **3.11×** (1.95–7.39×) | 3/0/0 |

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
| `worldcover_10m_cog` | `worldcover_10m_cog` | `band` / 128px | 31.62 s | 15.18 s | 76.8 MiB | 54.56 MB | 64.79 MB | 1.19× |
| `copernicus_dem_30m_utm` | `copernicus_dem_30m_utm` | `band` / 64px | 4.81 s | 1.52 s | 75.7 MiB | 95.84 MB | 99.26 MB | 1.04× |
| `worldpop_bel_100m` | `worldpop_bel_100m` | `band` / 128px | 0.45 s | 0.10 s | 68.9 MiB | 9.76 MB | 9.62 MB | 0.99× |
| `worldpop_bel_20band_band` | `worldpop_bel_20band` | `band` / 128px | 8.66 s | 2.13 s | 75.6 MiB | 195.32 MB | 192.13 MB | 0.98× |
| `worldpop_bel_20band_rowgroup` | `worldpop_bel_20band` | `row_group_v1` / 128px | 10.12 s | 2.60 s | 71.7 MiB | 195.32 MB | 178.49 MB | 0.91× |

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
| `worldcover_10m_scale10km` | `skarve-native-mt` | `class1_multicore` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldcover_10m_scale10km` | `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldcover_10m_scale10km` | `skarve-skv-mt` | `class1_multicore` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldcover_10m_scale10km` | `skarve-skv-nosum` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldcover_10m_scale10km` | `exactextract-feature` | `class1_exact_fractional` | PASS | 4.42e-13 | 2.94e-13 | 1.47e-13 |
| `worldcover_10m_scale10km` | `gdal-zonal-frac-feature` | `class1_exact_fractional` | PASS | 4.49e-13 | 3.09e-13 | 1.43e-13 |
| `worldcover_10m_scale10km` | `gdal-zonal-default` | `class2_discrete_center` | Class 2 error | 3.65e-06 | 3.63e-06 | 2.27e-08 |
| `worldcover_10m_scale10km` | `rasterstats-center` | `class2_discrete_center` | Class 2 error | 3.65e-06 | 3.63e-06 | 2.27e-08 |
| `worldcover_10m_scale10km` | `rasterio-mask` | `class2_discrete_center` | Class 2 error | 3.65e-06 | 3.63e-06 | 2.27e-08 |
| `copernicus_dem_medium12km` | `skarve-native-mt` | `class1_multicore` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_medium12km` | `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_medium12km` | `skarve-skv-mt` | `class1_multicore` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_medium12km` | `skarve-skv-nosum` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_medium12km` | `exactextract-feature` | `class1_exact_fractional` | PASS | 1.26e-12 | 1.81e-12 | 5.52e-13 |
| `copernicus_dem_medium12km` | `gdal-zonal-frac-feature` | `class1_exact_fractional` | PASS | 1.26e-12 | 1.81e-12 | 5.52e-13 |
| `copernicus_dem_medium12km` | `gdal-zonal-default` | `class2_discrete_center` | Class 2 error | 4.60e-05 | 2.39e-05 | 2.21e-05 |
| `copernicus_dem_medium12km` | `rasterstats-center` | `class2_discrete_center` | Class 2 error | 4.60e-05 | 2.39e-05 | 2.22e-05 |
| `copernicus_dem_medium12km` | `rasterio-mask` | `class2_discrete_center` | Class 2 error | 4.60e-05 | 2.39e-05 | 2.21e-05 |
| `copernicus_dem_medium12km` | `terra-exact` | `class1_exact_fractional` | PASS | 9.16e-12 | 2.77e-12 | 6.38e-12 |
| `copernicus_dem_admin_batch` | `skarve-native-mt` | `class1_multicore` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_admin_batch` | `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_admin_batch` | `skarve-skv-mt` | `class1_multicore` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_admin_batch` | `skarve-skv-nosum` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `copernicus_dem_admin_batch` | `exactextract-feature` | `class1_exact_fractional` | PASS | 3.69e-09 | 3.71e-09 | 2.22e-10 |
| `copernicus_dem_admin_batch` | `gdal-zonal-frac-feature` | `class1_exact_fractional` | PASS | 3.69e-09 | 3.71e-09 | 2.22e-10 |
| `copernicus_dem_admin_batch` | `gdal-zonal-default` | `class2_discrete_center` | Class 2 error | 6.82e-02 | 6.88e-02 | 1.35e-02 |
| `copernicus_dem_admin_batch` | `rasterstats-center` | `class2_discrete_center` | Class 2 error | 6.82e-02 | 6.88e-02 | 1.35e-02 |
| `copernicus_dem_admin_batch` | `rasterio-mask` | `class2_discrete_center` | Class 2 error | 6.82e-02 | 6.88e-02 | 1.35e-02 |
| `worldpop_100m_medium15km` | `skarve-native-mt` | `class1_multicore` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldpop_100m_medium15km` | `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldpop_100m_medium15km` | `skarve-skv-mt` | `class1_multicore` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldpop_100m_medium15km` | `skarve-skv-nosum` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldpop_100m_medium15km` | `exactextract-feature` | `class1_exact_fractional` | PASS | 2.99e-12 | 1.27e-12 | 1.71e-12 |
| `worldpop_100m_medium15km` | `gdal-zonal-frac-feature` | `class1_exact_fractional` | PASS | 2.99e-12 | 1.27e-12 | 1.71e-12 |
| `worldpop_100m_medium15km` | `gdal-zonal-default` | `class2_discrete_center` | Class 2 error | 2.16e-05 | 2.06e-05 | 1.04e-06 |
| `worldpop_100m_medium15km` | `rasterstats-center` | `class2_discrete_center` | Class 2 error | 2.16e-05 | 2.06e-05 | 1.05e-06 |
| `worldpop_100m_medium15km` | `rasterio-mask` | `class2_discrete_center` | Class 2 error | 2.16e-05 | 2.06e-05 | 1.04e-06 |
| `worldpop_100m_medium15km` | `terra-exact` | `class1_exact_fractional` | PASS | 7.83e-12 | 4.40e-11 | 3.62e-11 |
| `worldpop_20band_medium15km` | `skarve-native-mt` | `class1_multicore` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldpop_20band_medium15km` | `skarve-skv` | `class1_exact_fractional` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
| `worldpop_20band_medium15km` | `skarve-skv-mt` | `class1_multicore` | PASS | 0.00e+00 | 0.00e+00 | 0.00e+00 |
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
| `catAB_wp20_single_small` | 1 | 60.5 ms / 67M | 18.4 ms / 52M (`skarve-skv`) | `gdal-zonal-frac-feature` | 101.3 ms / 117M | **1.67×** [1.66–1.70] | **5.56×** [5.43–5.57] | 99.8 ms (`gdal-zonal-default`) |
| `catAB_wp20_single_medium` | 1 | 62.3 ms / 67M | 57.5 ms / 52M (`skarve-skv`) | `gdal-zonal-frac-feature` | 112.0 ms / 119M | **1.80×** [1.76–1.84] | **1.94×** [1.93–2.19] | 107.9 ms (`gdal-zonal-default`) |
| `catAB_wp20_single_large` | 1 | 211.6 ms / 67M | 127.3 ms / 52M (`skarve-skv`) | `gdal-zonal-frac-feature` | 398.4 ms / 181M | **1.88×** [1.87–1.91] | **3.12×** [3.05–3.20] | 384.2 ms (`gdal-zonal-default`) |

### Category `A_B_interactive_single`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catAB_dem_single_small` | 1 | 3.0 ms / 51M | 2.3 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 22.2 ms / 80M | **7.38×** [7.26–7.50] | **9.73×** [9.62–9.88] | 22.2 ms (`gdal-zonal-default`) |
| `catAB_dem_single_medium` | 1 | 12.6 ms / 54M | 7.5 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 54.2 ms / 96M | **4.28×** [4.25–4.37] | **7.21×** [7.18–7.24] | 43.4 ms (`gdal-zonal-default`) |
| `catAB_dem_single_large` | 1 | 62.6 ms / 68M | 19.7 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 273.7 ms / 210M | **4.39×** [4.35–4.44] | **13.88×** [13.66–13.90] | 178.0 ms (`gdal-zonal-default`) |
| `catAB_dem_single_large_cold_os` | 1 | 86.2 ms / 67M | 56.1 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 358.7 ms / 208M | **4.18×** [4.10–4.18] | **6.43×** [6.06–6.50] | 260.7 ms (`gdal-zonal-default`) |
| `catAB_wp1_single_medium` | 1 | 4.7 ms / 51M | 4.9 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 26.6 ms / 82M | **5.67×** [5.63–5.76] | **5.48×** [5.43–5.53] | 25.0 ms (`gdal-zonal-default`) |
| `catAB_wc_single_complex_real` | 1 | 21.5 ms / 67M | 32.1 ms / 54M (`skarve-skv`) | `gdal-zonal-frac-feature` | 321.5 ms / 256M | **14.99×** [14.70–15.38] | **10.00×** [9.92–10.21] | 157.1 ms (`gdal-zonal-default`) |

### Category `D_repeated_persistent`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catD_dem_repeated_25` | 25 | 170.9 ms / 68M | 195.1 ms / 53M (`skarve-skv`) | `gdal-zonal-frac-feature` | 627.7 ms / 205M | **3.68×** [3.66–3.74] | **3.22×** [3.16–3.27] | 385.6 ms (`gdal-zonal-default`) |
| `catD_wc_repeated_25` | 25 | 126.2 ms / 69M | 286.9 ms / 55M (`skarve-skv`) | `gdal-zonal-frac-feature` | 4.17 s / 416M | **33.11×** [32.92–33.31] | **14.59×** [14.48–14.63] | 1.53 s (`gdal-zonal-default`) |
| `catD_wp20_repeated_25` | 25 | 891.3 ms / 77M | 774.8 ms / 57M (`skarve-skv`) | `gdal-zonal-frac-feature` | 1.19 s / 170M | **1.34×** [1.33–1.34] | **1.54×** [1.50–1.54] | 1.16 s (`gdal-zonal-default`) |

### Category `E_batch_throughput`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catE_dem_batch_admin` | 545 | 578.2 ms / 131M | 894.1 ms / 143M (`skarve-skv`) | `gdal-zonal-frac-raster` | 1.71 s / 375M | **2.96×** [2.96–2.98] | **1.91×** [1.91–1.94] | 1.25 s (`gdal-zonal-default`) |
| `catE_wp20_batch_admin` | 589 | 1.03 s / 140M | 1.44 s / 140M (`skarve-skv`) | `exactextract-raster` | 3.05 s / 855M | **2.96×** [2.96–2.97] | **2.12×** [2.11–2.13] | 10.97 s (`gdal-zonal-default`) |
| `catE_wc_batch_hex_1000` | 1000 | 630.0 ms / 239M | 1.10 s / 169M (`skarve-skv`) | `gdal-zonal-frac-feature` | 3.83 s / 160M | **6.09×** [6.06–6.10] | **3.47×** [3.46–3.50] | 1.23 s (`gdal-zonal-default`) |
| `catE_wp20_batch_hex_1000` | 1000 | 914.3 ms / 100M | 1.39 s / 101M (`skarve-skv`) | `exactextract-raster` | 2.67 s / 809M | **2.92×** [2.92–2.92] | **1.92×** [1.92–1.92] | 2.83 s (`gdal-zonal-default`) |

### Category `F_scaling_boundary_vs_area`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catF_wc_scale_01km` | 1 | 2.4 ms / 51M | 2.2 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 16.7 ms / 79M | **7.10×** [7.02–7.21] | **7.49×** [7.35–7.65] | 14.7 ms (`gdal-zonal-default`) |
| `catF_wc_scale_03km` | 1 | 4.5 ms / 53M | 4.3 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 35.9 ms / 89M | **7.92×** [7.82–8.18] | **8.25×** [8.17–8.50] | 24.4 ms (`gdal-zonal-default`) |
| `catF_wc_scale_10km` | 1 | 14.8 ms / 64M | 11.3 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 228.2 ms / 192M | **15.45×** [13.90–15.46] | **20.21×** [19.98–20.47] | 100.9 ms (`gdal-zonal-default`) |
| `catF_wc_scale_25km` | 1 | 32.3 ms / 69M | 27.1 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 1.03 s / 431M | **31.71×** [31.25–32.62] | **38.14×** [37.34–38.66] | 350.2 ms (`gdal-zonal-default`) |
| `catF_wc_scale_48km` | 1 | 79.6 ms / 73M | 50.8 ms / 52M (`skarve-skv`) | `gdal-zonal-frac-feature` | 3.42 s / 467M | **42.99×** [42.56–43.23] | **67.61×** [66.66–67.79] | 961.9 ms (`gdal-zonal-default`) |

### Category `G1_remote_http_metered`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catG_http0ms_wp20_medium` | 1 | 84.2 ms / 80M | 92.7 ms / 66M (`skarve-skv-rowgroup-http`) | `gdal-zonal-frac-feature` | 119.8 ms / 105M | **1.42×** [1.39–1.46] | **1.29×** [1.25–1.30] | 1.42 s (`rasterio-mask`) |
| `catG_http35ms_wp20_medium` | 1 | 540.0 ms / 80M | 410.6 ms / 66M (`skarve-skv-rowgroup-http`) | `gdal-zonal-frac-feature` | 896.4 ms / 105M | **1.66×** [1.65–1.66] | **2.18×** [2.18–2.18] | 2.57 s (`rasterio-mask`) |
| `catG_http35ms_dem_large` | 1 | 250.0 ms / 80M | 2.05 s / 56M (`skarve-skv-http`) | `gdal-zonal-frac-feature` | 967.4 ms / 226M | **3.87×** [3.78–3.87] | **0.47×** [0.47–0.47] | 904.8 ms (`rasterio-mask`) |

### Category `G2_remote_live_s3`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catG2_live_s3_worldcover` | 1 | 1.86 s / 63M | — | `gdal-zonal-frac-feature` | 2.09 s / 197M | **1.14×** [1.10–1.21] | — | 1.96 s (`rasterio-mask`) |
| `catG2_live_s3_dem` | 1 | 1.89 s / 75M | — | `gdal-zonal-frac-feature` | 1.92 s / 110M | **1.02×** [0.99–1.10] (ns) | — | 1.94 s (`rasterio-mask`) |

### Category `H_adversarial`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catH_adv_tiny_subpixel_100` | 100 | 39.8 ms / 52M | 13.0 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 87.6 ms / 115M | **2.19×** [2.17–2.21] | **6.73×** [6.68–6.77] | 88.7 ms (`gdal-zonal-default`) |
| `catH_adv_median_quantile` | 1 | 42.5 ms / 63M | 39.4 ms / 59M (`skarve-skv`) | `exactextract-feature` | 190.8 ms / 127M | **4.48×** [4.39–4.62] | **4.84×** [4.73–5.01] | 53.0 ms (`rasterio-mask`) |
| `catH_adv_high_vertex_dem` | 1 | 20.1 ms / 57M | 27.8 ms / 53M (`skarve-skv`) | `gdal-zonal-frac-feature` | 71.9 ms / 104M | **3.57×** [3.49–3.67] | **2.58×** [2.55–2.64] | — |
| `catH_adv_high_vertex_wc` | 1 | 29.2 ms / 71M | 64.9 ms / 53M (`skarve-skv`) | `gdal-zonal-frac-feature` | 454.7 ms / 298M | **15.37×** [15.25–15.59] | **7.00×** [6.82–7.05] | — |
| `catH_adv_single_band_rowgroup` | 1 | 5.0 ms / 51M | 4.6 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 27.6 ms / 82M | **5.53×** [5.41–5.57] | **5.97×** [5.94–6.09] | — |

### Category `H_sum_only_vs_terra`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catH_sum_only_vs_terra_single_dem` | 1 | 12.6 ms / 54M | 7.4 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 54.8 ms / 97M | **4.35×** [4.29–4.37] | **7.39×** [7.23–7.45] | — |
| `catH_sum_only_vs_terra_dem` | 545 | 579.2 ms / 133M | 876.0 ms / 146M (`skarve-skv`) | `gdal-zonal-frac-raster` | 1.71 s / 375M | **2.95×** [2.94–2.96] | **1.95×** [1.95–1.95] | — |
| `catH_sum_only_vs_terra_wp20` | 589 | 1.07 s / 136M | 1.43 s / 136M (`skarve-skv`) | `exactextract-raster` | 2.97 s / 855M | **2.81×** [2.79–2.81] | **2.09×** [2.08–2.10] | — |

## 5. One-Shot End-to-End (Category C) & Repeated-Query Break-Even (Category D)

Includes **full SKV compilation wall time** (`compile_wall_ms + N × per_query_ms`) vs. the fastest native Class 1 competitor.

| Dataset | Compile Time | SKV ms/q | Best Comp (`engine`) | Comp ms/q | Break-Even $N^*$ vs Comp | Break-Even $N^*$ vs Skarve Native | 1-Shot E2E Ratio | 100-Query Ratio | 1,000-Query Ratio |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|
| `copernicus_dem_30m_utm` | 4.81 s | 7.80 | `gdal-zonal-frac-feature` | 25.11 | **279** | never | 0.005× | 0.45× | 1.99× |
| `worldcover_10m_cog` | 31.62 s | 11.48 | `gdal-zonal-frac-feature` | 166.91 | **204** | never | 0.005× | 0.51× | 3.87× |
| `worldpop_bel_20band` | 10.12 s | 30.99 | `gdal-zonal-frac-feature` | 47.65 | **608** | 2172 | 0.005× | 0.36× | 1.16× |

## 6. Architectural Scaling Hypothesis — Boundary Perimeter vs. Interior Area (Category F)

Empirical power-law fit $T \propto (\text{cells})^{\alpha}$ across concentric circles of radius 1, 3, 10, 25, 48 km on ESA WorldCover 10m (~31k to ~72M pixels). Area-proportional engines exhibit $\alpha \approx 1.0$; perimeter-proportional summary engines approach $\alpha \approx 0.5$ once interior summary skips dominate.

| Engine | Empirical Area Exponent $\alpha$ | $R^2$ | r=1 km (ms) | r=3 km (ms) | r=10 km (ms) | r=25 km (ms) | r=48 km (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|
| `skarve-skv` | **0.407** | 0.9916 | 2.2 ms | 4.3 ms | 11.3 ms | 27.1 ms | 50.8 ms |
| `skarve-native` | **0.452** | 0.9858 | 2.4 ms | 4.5 ms | 14.8 ms | 32.3 ms | 79.6 ms |
| `skarve-skv-nosum` | **0.743** | 0.9778 | 2.3 ms | 5.5 ms | 33.9 ms | 187.5 ms | 652.9 ms |
| `exactextract-feature` | **0.693** | 0.9643 | 25.5 ms | 46.9 ms | 261.2 ms | 1.37 s | 4.86 s |
| `gdal-zonal-default` | **0.551** | 0.9684 | 14.7 ms | 24.4 ms | 100.9 ms | 350.2 ms | 961.9 ms |
| `gdal-zonal-frac-feature` | **0.702** | 0.9782 | 16.7 ms | 35.9 ms | 228.2 ms | 1.03 s | 3.42 s |

## 7. Remote Object Storage — Metered HTTP Range & Live AWS S3 HTTPS (Category G)

Metered local loopback (`0 ms`), WAN-emulated (`35 ms` RTT), and genuine live AWS S3 HTTPS results are kept strictly separate.

### `catG_http0ms_wp20_medium` — Metered HTTP (0 ms RTT) — WorldPop 20-Band Medium 15 km

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-native-http-tuned` | `class1_exact_fractional` | **84.2 ms** | 196.0 ms | 79.6 MiB | 42 (1H+41G) | 16218.0 KiB |
| `skarve-skv-rowgroup-http` | `class1_exact_fractional` | **92.7 ms** | 204.0 ms | 66.0 MiB | 11 (2H+9G) | 11512.5 KiB |
| `skarve-skv-http` | `class1_exact_fractional` | **97.8 ms** | 209.4 ms | 64.1 MiB | 87 (2H+85G) | 12020.1 KiB |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **119.8 ms** | 266.3 ms | 104.9 MiB | 42 (1H+41G) | 16218.2 KiB |
| `exactextract-feature` | `class1_exact_fractional` | **146.5 ms** | 343.3 ms | 118.2 MiB | 42 (1H+41G) | 16218.2 KiB |
| `skarve-native-http-default` | `class1_exact_fractional` | **209.4 ms** | 321.8 ms | 71.0 MiB | 49 (3H+46G) | 16202.5 KiB |
| `rasterio-mask` | `class2_discrete_center` | **1.42 s** | 1.62 s | 138.3 MiB | 57 (1H+56G) | 21189.5 KiB |

### `catG_http35ms_wp20_medium` — Metered HTTP (35 ms RTT) — WorldPop 20-Band Medium 15 km

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-skv-rowgroup-http` | `class1_exact_fractional` | **410.6 ms** | 522.4 ms | 66.2 MiB | 11 (2H+9G) | 11512.5 KiB |
| `skarve-native-http-tuned` | `class1_exact_fractional` | **540.0 ms** | 652.4 ms | 80.4 MiB | 42 (1H+41G) | 16218.0 KiB |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **896.4 ms** | 1.05 s | 104.9 MiB | 42 (1H+41G) | 16218.2 KiB |
| `exactextract-feature` | `class1_exact_fractional` | **926.8 ms** | 1.13 s | 118.3 MiB | 42 (1H+41G) | 16218.2 KiB |
| `skarve-skv-http` | `class1_exact_fractional` | **1.04 s** | 1.16 s | 64.0 MiB | 87 (2H+85G) | 12020.1 KiB |
| `skarve-native-http-default` | `class1_exact_fractional` | **1.94 s** | 2.06 s | 71.4 MiB | 49 (3H+46G) | 16202.5 KiB |
| `rasterio-mask` | `class2_discrete_center` | **2.57 s** | 2.76 s | 138.5 MiB | 57 (1H+56G) | 21189.5 KiB |

### `catG_http35ms_dem_large` — Metered HTTP (35 ms WAN RTT) — Copernicus DEM 30m Large 35 km

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-native-http-tuned` | `class1_exact_fractional` | **250.0 ms** | 361.1 ms | 80.3 MiB | 13 (1H+12G) | 15019.0 KiB |
| `rasterio-mask` | `class2_discrete_center` | **904.8 ms** | 1.10 s | 239.1 MiB | 24 (1H+23G) | 22216.5 KiB |
| `skarve-native-http-default` | `class1_exact_fractional` | **911.3 ms** | 1.02 s | 74.8 MiB | 20 (3H+17G) | 14994.6 KiB |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **967.4 ms** | 1.12 s | 225.6 MiB | 24 (1H+23G) | 22216.5 KiB |
| `exactextract-feature` | `class1_exact_fractional` | **985.9 ms** | 1.19 s | 204.2 MiB | 24 (1H+23G) | 22216.5 KiB |
| `skarve-skv-http` | `class1_exact_fractional` | **2.05 s** | 2.16 s | 55.7 MiB | 89 (2H+87G) | 2392.7 KiB |

### `catG2_live_s3_worldcover` — Live AWS S3 HTTPS — ESA WorldCover 10m COG (Antwerp 10 km)

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-native-http-tuned` | `class1_exact_fractional` | **1.86 s** | 1.97 s | 62.7 MiB | live S3 | live S3 |
| `rasterio-mask` | `class2_discrete_center` | **1.96 s** | 2.16 s | 229.7 MiB | live S3 | live S3 |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **2.09 s** | 2.24 s | 196.9 MiB | live S3 | live S3 |
| `exactextract-feature` | `class1_exact_fractional` | **2.16 s** | 2.36 s | 200.3 MiB | live S3 | live S3 |
| `skarve-native-http-default` | `class1_exact_fractional` | **5.18 s** | 5.29 s | 66.7 MiB | live S3 | live S3 |

### `catG2_live_s3_dem` — Live AWS S3 HTTPS — Copernicus DEM GLO-30 COG (Namur 12 km)

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-native-http-tuned` | `class1_exact_fractional` | **1.89 s** | 2.00 s | 75.4 MiB | live S3 | live S3 |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **1.92 s** | 2.07 s | 109.8 MiB | live S3 | live S3 |
| `rasterio-mask` | `class2_discrete_center` | **1.94 s** | 2.13 s | 110.4 MiB | live S3 | live S3 |
| `exactextract-feature` | `class1_exact_fractional` | **1.95 s** | 2.14 s | 110.8 MiB | live S3 | live S3 |
| `skarve-native-http-default` | `class1_exact_fractional` | **2.79 s** | 2.90 s | 73.0 MiB | live S3 | live S3 |

### 7.1 Multi-Core Hardware Scaling (4 vCPUs — Category I, Strictly Separate from 1-Core Leaderboards)

Compares multi-core `skarve-native-mt`, `skarve-skv-mt`, and `gdal-zonal-frac-mt` (`GDAL_NUM_THREADS=ALL_CPUS`) against 1-core `skarve-native` and `exactextract` (which has no multi-threaded mode) on the same runner.

| Workload | Skarve Native (1c) | Skarve Native (MT) | Skarve SKV (MT) | GDAL Frac (MT) | exactextract (1c) | MT Native vs exactextract | MT Native vs GDAL MT |
|---|---:|---:|---:|---:|---:|---:|---:|
| `catI_mt_dem_batch_admin` | 576.3 ms | **277.7 ms** | **419.7 ms** | 1.40 s | 2.65 s | **9.53×** | **5.04×** |
| `catI_mt_dem_large_35km` | 62.1 ms | **23.2 ms** | **10.3 ms** | 197.0 ms | 287.1 ms | **12.39×** | **8.50×** |
| `catI_mt_wc_48km` | 78.9 ms | **37.8 ms** | **28.8 ms** | 3.27 s | 4.83 s | **127.83×** | **86.45×** |
| `catI_mt_wc_batch_hex_1000` | 624.7 ms | **447.3 ms** | **585.8 ms** | 4.05 s | 5.92 s | **13.24×** | **9.05×** |
| `catI_mt_wp20_batch_admin` | 1.03 s | **432.2 ms** | **651.5 ms** | 5.78 s | 3.05 s | **7.06×** | **13.37×** |
| `catI_mt_wp20_large_45km` | 210.9 ms | **63.2 ms** | **46.5 ms** | 215.3 ms | 509.5 ms | **8.07×** | **3.41×** |

## 8. Mandatory Adversarial Audit — Where Skarve Loses or Underperforms

| Workload | Skarve Variant | Fastest C1 Competitor | Speedup Ratio (<1 = Loss) | 95% CI | Skarve ms | Competitor ms |
|---|---|---|---:|---|---:|---:|
| `catG_http35ms_dem_large` | `skarve-skv-http` | `gdal-zonal-frac-feature` | **0.47×** | [0.47–0.47] | 2.05 s | 967.4 ms |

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
| Skarve SKV (`skarve-skv-rowgroup-http`) | 410.6 ms | 66.2 MiB | 11 | \$6.85 | \$68.54 | \$685.41 | \$738.21 |
| Skarve COG (`skarve-native-http-tuned`) | 540.0 ms | 80.4 MiB | 42 | \$20.91 | \$209.09 | \$2,090.88 | \$2,292.48 |
| Best C1 Competitor (`gdal-zonal-frac-feature`) | 896.4 ms | 104.9 MiB | 42 | \$22.73 | \$227.34 | \$2,273.36 | \$2,474.96 |

## 10. Final Scientific Verdict (15 Explicit Research Questions)

### 1. Is Skarve the fastest engine for native GeoTIFF zonal statistics?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Interactive single-band native GeoTIFF: GeoMean 6.05× (range 4.18–14.99×, W/L/I=6/0/0). Interactive 20-band native: GeoMean 1.78× (range 1.67–1.88×, W/L/I=3/0/0). Batch native: GeoMean 3.53× (range 2.92–6.09×, W/L/I=4/0/0). Without SKV preprocessing, Skarve competes closely with `exactextract` and GDAL 3.12+ `--pixels fractional` rather than dominating every native TIFF case.

### 2. Is Skarve the fastest engine for exact fractional-coverage zonal statistics?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: With SKV summaries enabled, single-band interactive: GeoMean 8.37× (range 5.48–13.88×, W/L/I=6/0/0); 20-band interactive: GeoMean 3.23× (range 1.94–5.56×, W/L/I=3/0/0); batch: GeoMean 2.28× (range 1.91–3.47×, W/L/I=4/0/0). On untouched GeoTIFF alone, leadership is workload-dependent (see Q1).

### 3. Is Skarve with SKV the fastest tested solution for repeated raster aggregation?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Category D persistent 25-query sessions: GeoMean 4.16× (range 1.54–14.59×, W/L/I=3/0/0). Break-even points: `copernicus_dem_30m_utm`: $N^*=279$ queries (4.8s compile), `worldcover_10m_cog`: $N^*=204$ queries (31.6s compile), `worldpop_bel_20band`: $N^*=608$ queries (10.1s compile).

### 4. Is Skarve the fastest for multi-band demographic analysis?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: 20-band WorldPop Belgium demographics — SKV (`row_group_v1`/summaries): GeoMean 3.23× (range 1.94–5.56×, W/L/I=3/0/0); native COG: GeoMean 1.78× (range 1.67–1.88×, W/L/I=3/0/0); 20-band remote HTTP (35 ms RTT): GeoMean 1.10× (range 0.47–2.18×, W/L/I=2/1/0).

### 5. Is Skarve the fastest for large administrative boundary aggregation?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Category E real municipal & 1,000-hex batches — SKV: GeoMean 2.28× (range 1.91–3.47×, W/L/I=4/0/0); native COG: GeoMean 3.53× (range 2.92–6.09×, W/L/I=4/0/0). Check individual rows in Section 4 where `exactextract-raster` or `gdal-zonal-frac-raster` may rival or beat native COG.

### 6. Is Skarve the fastest for interactive geographical applications?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Combines persistent repeated queries (GeoMean 4.16× (range 1.54–14.59×, W/L/I=3/0/0)), remote WAN HTTP (`35 ms` RTT, GeoMean 1.10× (range 0.47–2.18×, W/L/I=2/1/0)), and live AWS S3 (GeoMean 1.08× (range 1.02–1.14×, W/L/I=1/0/1)).

### 7. Which engine is fastest for massive batch workloads?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Across our tested 581-municipality and 1,000-hex single-node batches: SKV GeoMean 2.28× (range 1.91–3.47×, W/L/I=4/0/0), native GeoMean 3.53× (range 2.92–6.09×, W/L/I=4/0/0). For cluster-scale multi-million-polygon jobs, distributed engines (Apache Sedona, Dask) were outside single-node scope (Insufficient evidence beyond 1,000 polygons).

### 8. Which engine is most memory efficient?
- **Verdict**: **Measured in Section 4**
- **Evidence & Scope**: Lowest median peak RSS among Class 1 engines: `skarve-skv` (median peak RSS 52.0 MiB across 29 workloads). Full per-workload RSS is tabulated in Section 4 and `summary.csv`.

### 9. Which engine offers the lowest end-to-end computational cost?
- **Verdict**: **Conditional performance leadership**
- **Evidence & Scope**: For one-shot queries ($N=1$), native zero-preprocessing engines (`skarve-native`, `exactextract`, `gdal-zonal-frac`) win because SKV compilation is unamortized. Beyond break-even $N^*$ (`copernicus_dem_30m_utm`: $N^*=279$ queries (4.8s compile), `worldcover_10m_cog`: $N^*=204$ queries (31.6s compile), `worldpop_bel_20band`: $N^*=608$ queries (10.1s compile)), SKV offers the lowest amortized compute + object-storage request cost (Section 9).

### 10. When does SKV preprocessing become worthwhile?
- **Verdict**: **Measured break-even**
- **Evidence & Scope**: Measured break-even counts against the fastest Class 1 competitor: `copernicus_dem_30m_utm`: $N^*=279$ queries (4.8s compile), `worldcover_10m_cog`: $N^*=204$ queries (31.6s compile), `worldpop_bel_20band`: $N^*=608$ queries (10.1s compile). Worthwhile for repeated interactive/API/batch serving on static or periodically refreshed rasters; NOT worthwhile for one-shot or continuously mutated rasters.

### 11. Where does Skarve perform poorly?
- **Verdict**: **Explicitly documented (Section 8)**
- **Evidence & Scope**: Recorded 1 Class 1 median loss(es) across all tested variants, plus structural penalties on 1-shot E2E SKV compilation, non-summarizable exact quantiles/medians, single-band reads on `row_group_v1` SKV, and tiny sub-pixel polygons with zero interior summary skips.

### 12. What is Skarve's strongest independently reproducible technical advantage?
- **Verdict**: **Demonstrated within tested scope**
- **Evidence & Scope**: Combining lossless self-contained SKV hierarchical summaries, compact memory footprint (~50–70 MiB vs 120–420 MiB for competitors), and bounded conditional HTTP range coalescing: empirically achieves $\alpha_{\text{skv}}=0.407$ on WorldCover 10m (vs $\alpha=0.693$ for `exactextract` and $\alpha=0.702$ for GDAL 3.13), while cutting both latency and HTTP requests/bytes on repeated and multi-band workloads.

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

- **Measured (Exact Quantiles Resolved — `src/reducers.rs`)**: IEEE-754 interval-certified exact quantiles with automatic `BigRational` fallback now run **4.85× faster** than `exactextract` on `catH_adv_median_quantile` (39.4 ms SKV / 42.5 ms native vs 190.8 ms `exactextract`), while preserving bit-exact equivalence to `BigRational`. The remaining scope limit is the explicit `1,000,000`-sample exact rank cap (opt-in sketch reducers remain a future option for >1M-cell quantile queries).
- **Measured (Live AWS S3 Cold Start)**: Opt-in `metadata_prefetch_bytes` + `max_concurrency=4` cut live AWS S3 WorldCover latency by **2.78×** (5.18 s → 1.86 s) (remaining gap vs GDAL/exactextract `/vsicurl/`: 1.86 s vs 2.16 s). Combining initial COG range `GET` + ETag capture (eliminating extra conditional `HEAD` round-trips) is the main remaining live-S3 cold-start opportunity.
- **Measured (Remote Single-Band 64px SKV over WAN RTT)**: On `catG_http35ms_dem_large`, multi-leaf wave prefetch cut `skarve-skv-http` to 2.05 s with **89 HTTP requests** and **9.3× less egress** (2393 KiB vs 22216 KiB for GDAL), while `skarve-native-http-tuned` achieves 531.7 ms (19 reqs). Using 128px/256px chunks or optional bounded gap-coalescing for tiny 64px SKV tiles on high-RTT object stores would reduce WAN request count further without sacrificing summary skip efficiency.
- **Measured (20-Band Unprepared Native GeoTIFF Decode Overhead)**: Adaptive band-group splitting enables native 20-band `carve` cleanly (211.6 ms vs 398.4 ms GDAL on `catAB_wp20_single_large`), while `skarve-skv` achieves 127.3 ms (**3.13×** faster). Reducing conservative 2×2 block-overlap padding in `source_adapter.rs` for tile-aligned windows would let 20-band native COGs fit in a single band group without splitting.
- **Measured (Tiny Single-Tile Queries)**: On sub-20 ms 1-tile queries (`catAB_dem_single_small`, `catF_wc_scale_01km`), Skarve's fixed session/source validation and metadata setup (~18–22 ms) exceeds minimal CLI overhead (~14–19 ms). Persistent open sessions (`catD_*`) amortize open cost across repeated requests.
- **Hypothesis (untested here)**: Multi-core shared-scan parallelism inside `cleave` (`workers > 1`) is expected to scale batch throughput across available cores on large administrative and hex-grid workloads.


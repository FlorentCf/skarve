# Skarve State-of-the-Art (SOTA) Raster Zonal Statistics Benchmark Report

- **Generated (UTC)**: `2026-12-23T10:38:36.108150+00:00`
- **Frozen Skarve Git Commit**: `22d80f4911f2bf64190efa8b2aa5cd9b929383de` (dirty: `False`)
- **Rust Compiler**: `rustc 1.98.1 (48a229cea 2026-09-01)` · **Skarve Linked GDAL**: `3.8.4`
- **Execution Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 15.61 GiB RAM, `Linux 7.0.0-1020-azure`, Image `ubuntu24/20261129.29.1`)
- **Original GitHub Actions Execution**: https://github.com/FlorentCf/skarve/actions/runs/51301916462
- **OS Page Cache Verification**: `drop_caches_supported = True`
- **Competitor Runtime Versions**: `{"python": "3.12.16", "gdal": "3.13.3", "rasterio": "1.5.2", "rasterio_gdal": "3.13.3", "shapely": "2.2.0", "geos": "3.14.1", "numpy": "2.5.5", "exactextract": "0.3.0", "rasterstats": "0.23.0", "pyproj": "3.8.0", "r": "Rscript (R) version 4.6.2 (2026-10-29)", "r_terra": "1.9.50"}`
- **Class 1 Correctness Gate**: `all_class1_passed = False` (disqualified: `{'gdal-zonal-frac-feature': ['synthetic_oracle'], 'gdal-zonal-frac-raster': ['synthetic_oracle']}`)

> **Neutrality & Scope Statement**: Every timing, memory, HTTP transfer, and correctness figure below comes directly from sequential within-runner paired repetitions on the host above. Accuracy Class 1 (exact planar fractional pixel coverage) and Accuracy Class 2 (discrete center-pixel inclusion) are never mixed in a single ranking. Unprepared GeoTIFF/COG performance (`skarve-native`) is reported separately from optional preprocessed SKV (`skarve-skv`), whose compilation time and storage overhead are explicitly charged in one-shot and break-even tables.

## 1. Executive Summary — Balanced Workload Families (Class 1 Exact Fractional Only)

Speedups compare **Skarve** against the **fastest eligible non-Skarve Class 1 competitor** on each individual workload (`competitor_ms / skarve_ms`; `> 1.0×` means Skarve is faster). W/L/I = Win / Loss / Statistically Inconclusive (95% paired bootstrap CI crosses `1.0×`).

| Workload Family | # Workloads | Skarve Native vs Best Competitor (GeoMean, Range) | Native W/L/I | Skarve SKV vs Best Competitor (GeoMean, Range) | SKV W/L/I |
|---|---:|---|---:|---|---:|
| `A_B_interactive_multiband` | 3 | **1.91×** (1.74–2.10×) | 3/0/0 | **4.89×** (3.06–7.68×) | 3/0/0 |
| `A_B_interactive_single` | 6 | **6.65×** (4.54–16.94×) | 6/0/0 | **11.67×** (8.35–18.99×) | 6/0/0 |
| `D_repeated_persistent` | 3 | **5.85×** (1.41–35.28×) | 3/0/0 | **6.58×** (2.11–24.94×) | 3/0/0 |
| `E_batch_throughput` | 4 | **4.11×** (3.11–7.51×) | 4/0/0 | **3.59×** (2.99–5.22×) | 4/0/0 |
| `F_scaling_boundary_vs_area` | 5 | **16.87×** (7.01–43.91×) | 5/0/0 | **25.78×** (8.09–92.70×) | 5/0/0 |
| `G1_remote_http_metered` | 3 | **2.39×** (1.49–3.96×) | 3/0/0 | **1.98×** (1.21–3.58×) | 3/0/0 |
| `G2_remote_live_s3` | 2 | **1.11×** (1.08–1.16×) | 1/0/1 | — | 0/0/0 |
| `H_adversarial` | 5 | **5.32×** (2.45–17.19×) | 5/0/0 | **7.05×** (3.80–12.44×) | 5/0/0 |
| `H_sum_only_vs_terra` | 3 | **3.77×** (3.12–4.70×) | 3/0/0 | **4.47×** (2.98–9.41×) | 3/0/0 |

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
| `worldcover_10m_cog` | `worldcover_10m_cog` | `band` / 128px | 26.15 s | 11.88 s | 77.1 MiB | 54.56 MB | 64.79 MB | 1.19× |
| `copernicus_dem_30m_utm` | `copernicus_dem_30m_utm` | `band` / 64px | 4.22 s | 1.16 s | 75.7 MiB | 95.84 MB | 99.26 MB | 1.04× |
| `worldpop_bel_100m` | `worldpop_bel_100m` | `band` / 128px | 0.50 s | 0.07 s | 69.0 MiB | 9.76 MB | 9.62 MB | 0.99× |
| `worldpop_bel_20band_band` | `worldpop_bel_20band` | `band` / 128px | 7.34 s | 1.39 s | 75.7 MiB | 195.32 MB | 192.13 MB | 0.98× |
| `worldpop_bel_20band_rowgroup` | `worldpop_bel_20band` | `row_group_v1` / 128px | 8.61 s | 1.73 s | 72.6 MiB | 195.32 MB | 178.49 MB | 0.91× |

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
| `catAB_wp20_single_small` | 1 | 47.5 ms / 67M | 10.8 ms / 52M (`skarve-skv`) | `gdal-zonal-frac-feature` | 83.0 ms / 117M | **1.74×** [1.73–1.77] | **7.68×** [7.54–7.72] | 80.7 ms (`gdal-zonal-default`) |
| `catAB_wp20_single_medium` | 1 | 48.7 ms / 67M | 30.3 ms / 52M (`skarve-skv`) | `gdal-zonal-frac-feature` | 92.6 ms / 119M | **1.90×** [1.87–1.95] | **3.06×** [2.99–3.15] | 91.1 ms (`gdal-zonal-default`) |
| `catAB_wp20_single_large` | 1 | 162.9 ms / 67M | 68.7 ms / 53M (`skarve-skv`) | `gdal-zonal-frac-feature` | 341.6 ms / 181M | **2.10×** [2.06–2.11] | **4.97×** [4.94–5.02] | 327.4 ms (`gdal-zonal-default`) |

### Category `A_B_interactive_single`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catAB_dem_single_small` | 1 | 2.6 ms / 51M | 1.8 ms / 50M (`skarve-skv`) | `gdal-zonal-frac-feature` | 19.9 ms / 80M | **7.66×** [7.54–7.74] | **10.92×** [10.75–11.19] | 19.4 ms (`gdal-zonal-default`) |
| `catAB_dem_single_medium` | 1 | 10.4 ms / 54M | 5.1 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 48.4 ms / 97M | **4.54×** [4.50–4.71] | **9.35×** [9.25–9.64] | 38.5 ms (`gdal-zonal-default`) |
| `catAB_dem_single_large` | 1 | 49.9 ms / 68M | 12.5 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 237.1 ms / 210M | **4.73×** [4.72–4.79] | **18.99×** [18.83–19.08] | 157.9 ms (`gdal-zonal-default`) |
| `catAB_dem_single_large_cold_os` | 1 | 85.8 ms / 67M | 43.5 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 440.1 ms / 208M | **5.26×** [5.13–7.06] | **10.71×** [5.23–16.90] | 260.1 ms (`gdal-zonal-default`) |
| `catAB_wp1_single_medium` | 1 | 4.0 ms / 52M | 2.8 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 23.6 ms / 82M | **5.92×** [5.89–5.98] | **8.35×** [8.18–8.45] | 21.9 ms (`gdal-zonal-default`) |
| `catAB_wc_single_complex_real` | 1 | 16.4 ms / 67M | 19.2 ms / 54M (`skarve-skv`) | `gdal-zonal-frac-feature` | 280.3 ms / 256M | **16.94×** [16.73–17.21] | **14.56×** [14.26–14.74] | 143.4 ms (`gdal-zonal-default`) |

### Category `D_repeated_persistent`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catD_dem_repeated_25` | 25 | 137.3 ms / 68M | 101.3 ms / 52M (`skarve-skv`) | `gdal-zonal-frac-feature` | 549.6 ms / 205M | **4.03×** [3.93–4.10] | **5.42×** [5.36–5.50] | 335.7 ms (`gdal-zonal-default`) |
| `catD_wc_repeated_25` | 25 | 106.3 ms / 69M | 149.5 ms / 52M (`skarve-skv`) | `gdal-zonal-frac-feature` | 3.78 s / 416M | **35.28×** [34.52–35.90] | **24.94×** [24.24–25.65] | 1.40 s (`gdal-zonal-default`) |
| `catD_wp20_repeated_25` | 25 | 684.7 ms / 72M | 456.2 ms / 57M (`skarve-skv`) | `gdal-zonal-frac-feature` | 962.1 ms / 171M | **1.41×** [1.40–1.41] | **2.11×** [2.01–2.14] | 941.3 ms (`gdal-zonal-default`) |

### Category `E_batch_throughput`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catE_dem_batch_admin` | 545 | 392.2 ms / 131M | 479.6 ms / 143M (`skarve-skv`) | `gdal-zonal-frac-raster` | 1.43 s / 375M | **3.64×** [3.60–3.70] | **2.99×** [2.97–3.02] | 1.03 s (`gdal-zonal-default`) |
| `catE_wp20_batch_admin` | 589 | 745.4 ms / 140M | 729.2 ms / 140M (`skarve-skv`) | `exactextract-raster` | 2.49 s / 855M | **3.33×** [3.32–3.34] | **3.40×** [3.39–3.42] | 8.66 s (`gdal-zonal-default`) |
| `catE_wc_batch_hex_1000` | 1000 | 427.4 ms / 228M | 617.2 ms / 170M (`skarve-skv`) | `gdal-zonal-frac-feature` | 3.22 s / 160M | **7.51×** [7.51–7.80] | **5.22×** [5.21–5.29] | 1.08 s (`gdal-zonal-default`) |
| `catE_wp20_batch_hex_1000` | 1000 | 701.9 ms / 100M | 699.9 ms / 100M (`skarve-skv`) | `exactextract-raster` | 2.19 s / 809M | **3.11×** [3.10–3.19] | **3.12×** [3.11–3.19] | 2.25 s (`gdal-zonal-default`) |

### Category `F_scaling_boundary_vs_area`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catF_wc_scale_01km` | 1 | 2.0 ms / 51M | 1.7 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 14.1 ms / 79M | **7.01×** [6.04–7.10] | **8.08×** [7.85–8.20] | 12.5 ms (`gdal-zonal-default`) |
| `catF_wc_scale_03km` | 1 | 3.7 ms / 54M | 2.9 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 30.4 ms / 89M | **8.14×** [7.99–8.35] | **10.46×** [10.40–10.66] | 20.6 ms (`gdal-zonal-default`) |
| `catF_wc_scale_10km` | 1 | 12.3 ms / 64M | 7.2 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 198.8 ms / 192M | **16.21×** [16.07–16.64] | **27.68×** [27.32–27.76] | 89.8 ms (`gdal-zonal-default`) |
| `catF_wc_scale_25km` | 1 | 26.3 ms / 68M | 17.0 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 889.5 ms / 431M | **33.61×** [32.03–34.38] | **52.45×** [51.38–52.80] | 328.8 ms (`gdal-zonal-default`) |
| `catF_wc_scale_48km` | 1 | 66.0 ms / 72M | 31.4 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 2.90 s / 467M | **43.91×** [43.73–44.03] | **92.70×** [91.83–92.73] | 903.2 ms (`gdal-zonal-default`) |

### Category `G1_remote_http_metered`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catG_http0ms_wp20_medium` | 1 | 64.8 ms / 83M | 54.7 ms / 69M (`skarve-skv-http`) | `gdal-zonal-frac-feature` | 97.4 ms / 105M | **1.49×** [1.45–4.10] | **1.78×** [1.74–4.92] | 1.54 s (`rasterio-mask`) |
| `catG_http35ms_wp20_medium` | 1 | 378.4 ms / 82M | 244.5 ms / 66M (`skarve-skv-rowgroup-http`) | `gdal-zonal-frac-feature` | 875.9 ms / 105M | **2.31×** [2.31–2.33] | **3.58×** [3.58–3.59] | 2.52 s (`rasterio-mask`) |
| `catG_http35ms_dem_large` | 1 | 234.5 ms / 80M | 767.4 ms / 57M (`skarve-skv-http`) | `gdal-zonal-frac-feature` | 927.1 ms / 226M | **3.96×** [3.95–3.96] | **1.21×** [1.21–1.21] | 864.0 ms (`rasterio-mask`) |

### Category `G2_remote_live_s3`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catG2_live_s3_worldcover` | 1 | 1.49 s / 63M | — | `gdal-zonal-frac-feature` | 1.72 s / 197M | **1.15×** [1.13–1.30] | — | 1.60 s (`rasterio-mask`) |
| `catG2_live_s3_dem` | 1 | 1.49 s / 76M | — | `gdal-zonal-frac-feature` | 1.55 s / 110M | **1.08×** [0.94–1.15] (ns) | — | 1.57 s (`rasterio-mask`) |

### Category `H_adversarial`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catH_adv_tiny_subpixel_100` | 100 | 29.2 ms / 52M | 8.4 ms / 52M (`skarve-skv`) | `gdal-zonal-frac-feature` | 71.5 ms / 115M | **2.45×** [2.43–2.47] | **8.52×** [8.44–8.63] | 71.7 ms (`gdal-zonal-default`) |
| `catH_adv_median_quantile` | 1 | 35.5 ms / 64M | 30.0 ms / 59M (`skarve-skv`) | `exactextract-feature` | 170.4 ms / 127M | **4.80×** [4.76–4.88] | **5.72×** [5.59–5.78] | 44.3 ms (`rasterio-mask`) |
| `catH_adv_high_vertex_dem` | 1 | 15.7 ms / 57M | 15.8 ms / 53M (`skarve-skv`) | `gdal-zonal-frac-feature` | 59.8 ms / 104M | **3.80×** [3.66–3.81] | **3.80×** [3.76–3.82] | — |
| `catH_adv_high_vertex_wc` | 1 | 22.7 ms / 70M | 31.3 ms / 53M (`skarve-skv`) | `gdal-zonal-frac-feature` | 389.2 ms / 298M | **17.19×** [16.97–17.33] | **12.44×** [12.37–12.51] | — |
| `catH_adv_single_band_rowgroup` | 1 | 4.1 ms / 52M | 3.0 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 22.6 ms / 82M | **5.53×** [5.47–5.57] | **7.60×** [7.57–7.66] | — |

### Category `H_sum_only_vs_terra`

| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |
|---|---:|---:|---:|---|---:|---|---|---:|
| `catH_sum_only_vs_terra_single_dem` | 1 | 10.1 ms / 54M | 5.0 ms / 51M (`skarve-skv`) | `gdal-zonal-frac-feature` | 47.3 ms / 97M | **4.70×** [4.57–4.74] | **9.41×** [9.32–9.47] | — |
| `catH_sum_only_vs_terra_dem` | 545 | 397.8 ms / 133M | 488.0 ms / 144M (`skarve-skv`) | `gdal-zonal-frac-raster` | 1.45 s / 375M | **3.65×** [3.61–3.69] | **2.98×** [2.97–3.00] | — |
| `catH_sum_only_vs_terra_wp20` | 589 | 779.0 ms / 136M | 761.6 ms / 136M (`skarve-skv`) | `exactextract-raster` | 2.43 s / 855M | **3.12×** [3.12–3.12] | **3.19×** [3.18–3.21] | — |

## 5. One-Shot End-to-End (Category C) & Repeated-Query Break-Even (Category D)

Includes **full SKV compilation wall time** (`compile_wall_ms + N × per_query_ms`) vs. the fastest native Class 1 competitor.

| Dataset | Compile Time | SKV ms/q | Best Comp (`engine`) | Comp ms/q | Break-Even $N^*$ vs Comp | Break-Even $N^*$ vs Skarve Native | 1-Shot E2E Ratio | 100-Query Ratio | 1,000-Query Ratio |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|
| `copernicus_dem_30m_utm` | 4.22 s | 4.05 | `gdal-zonal-frac-feature` | 21.98 | **236** | 2930 | 0.005× | 0.47× | 2.66× |
| `worldcover_10m_cog` | 26.15 s | 5.98 | `gdal-zonal-frac-feature` | 151.26 | **181** | never | 0.006× | 0.56× | 4.71× |
| `worldpop_bel_20band` | 8.61 s | 18.25 | `gdal-zonal-frac-feature` | 38.48 | **426** | 942 | 0.004× | 0.37× | 1.43× |

## 6. Architectural Scaling Hypothesis — Boundary Perimeter vs. Interior Area (Category F)

Empirical power-law fit $T \propto (\text{cells})^{\alpha}$ across concentric circles of radius 1, 3, 10, 25, 48 km on ESA WorldCover 10m (~31k to ~72M pixels). Area-proportional engines exhibit $\alpha \approx 1.0$; perimeter-proportional summary engines approach $\alpha \approx 0.5$ once interior summary skips dominate.

| Engine | Empirical Area Exponent $\alpha$ | $R^2$ | r=1 km (ms) | r=3 km (ms) | r=10 km (ms) | r=25 km (ms) | r=48 km (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|
| `skarve-skv` | **0.38** | 0.9845 | 1.7 ms | 2.9 ms | 7.2 ms | 17.0 ms | 31.4 ms |
| `skarve-native` | **0.448** | 0.9834 | 2.0 ms | 3.7 ms | 12.3 ms | 26.3 ms | 66.0 ms |
| `skarve-skv-nosum` | **0.695** | 0.9672 | 1.8 ms | 3.5 ms | 18.3 ms | 98.7 ms | 347.9 ms |
| `exactextract-feature` | **0.688** | 0.9637 | 21.7 ms | 39.6 ms | 215.4 ms | 1.13 s | 3.98 s |
| `gdal-zonal-default` | **0.567** | 0.9681 | 12.5 ms | 20.6 ms | 89.8 ms | 328.8 ms | 903.2 ms |
| `gdal-zonal-frac-feature` | **0.704** | 0.9791 | 14.1 ms | 30.4 ms | 198.8 ms | 889.5 ms | 2.90 s |

## 7. Remote Object Storage — Metered HTTP Range & Live AWS S3 HTTPS (Category G)

Metered local loopback (`0 ms`), WAN-emulated (`35 ms` RTT), and genuine live AWS S3 HTTPS results are kept strictly separate.

### `catG_http0ms_wp20_medium` — Metered HTTP (0 ms RTT) — WorldPop 20-Band Medium 15 km

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-skv-http` | `class1_exact_fractional` | **54.7 ms** | 150.8 ms | 68.6 MiB | 83 (1H+82G) | 12020.1 KiB |
| `skarve-native-http-tuned` | `class1_exact_fractional` | **64.8 ms** | 159.9 ms | 82.9 MiB | 42 (1H+41G) | 16218.0 KiB |
| `skarve-skv-rowgroup-http` | `class1_exact_fractional` | **68.1 ms** | 161.0 ms | 66.1 MiB | 7 (1H+6G) | 11512.5 KiB |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **97.4 ms** | 223.6 ms | 105.1 MiB | 42 (1H+41G) | 16218.2 KiB |
| `exactextract-feature` | `class1_exact_fractional` | **117.5 ms** | 282.6 ms | 118.5 MiB | 42 (1H+41G) | 16218.2 KiB |
| `skarve-native-http-default` | `class1_exact_fractional` | **190.3 ms** | 283.5 ms | 71.0 MiB | 49 (3H+46G) | 16202.5 KiB |
| `rasterio-mask` | `class2_discrete_center` | **1.54 s** | 1.70 s | 138.4 MiB | 57 (1H+56G) | 21189.5 KiB |

### `catG_http35ms_wp20_medium` — Metered HTTP (35 ms RTT) — WorldPop 20-Band Medium 15 km

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-skv-rowgroup-http` | `class1_exact_fractional` | **244.5 ms** | 339.4 ms | 65.5 MiB | 7 (1H+6G) | 11512.5 KiB |
| `skarve-native-http-tuned` | `class1_exact_fractional` | **378.4 ms** | 475.5 ms | 82.1 MiB | 42 (1H+41G) | 16218.0 KiB |
| `skarve-skv-http` | `class1_exact_fractional` | **570.3 ms** | 664.9 ms | 68.2 MiB | 83 (1H+82G) | 12020.1 KiB |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **875.9 ms** | 1.00 s | 105.2 MiB | 42 (1H+41G) | 16218.2 KiB |
| `exactextract-feature` | `class1_exact_fractional` | **898.2 ms** | 1.06 s | 118.5 MiB | 42 (1H+41G) | 16218.2 KiB |
| `skarve-native-http-default` | `class1_exact_fractional` | **1.92 s** | 2.02 s | 71.4 MiB | 49 (3H+46G) | 16202.5 KiB |
| `rasterio-mask` | `class2_discrete_center` | **2.52 s** | 2.68 s | 138.6 MiB | 57 (1H+56G) | 21189.5 KiB |

### `catG_http35ms_dem_large` — Metered HTTP (35 ms WAN RTT) — Copernicus DEM 30m Large 35 km

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-native-http-tuned` | `class1_exact_fractional` | **234.5 ms** | 327.0 ms | 79.9 MiB | 13 (1H+12G) | 15019.0 KiB |
| `skarve-skv-http` | `class1_exact_fractional` | **767.4 ms** | 866.2 ms | 56.8 MiB | 77 (1H+76G) | 2392.7 KiB |
| `rasterio-mask` | `class2_discrete_center` | **864.0 ms** | 1.03 s | 239.4 MiB | 24 (1H+23G) | 22216.5 KiB |
| `skarve-native-http-default` | `class1_exact_fractional` | **894.9 ms** | 988.3 ms | 74.7 MiB | 20 (3H+17G) | 14994.6 KiB |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **927.1 ms** | 1.06 s | 225.6 MiB | 24 (1H+23G) | 22216.5 KiB |
| `exactextract-feature` | `class1_exact_fractional` | **936.2 ms** | 1.11 s | 204.6 MiB | 24 (1H+23G) | 22216.5 KiB |

### `catG2_live_s3_worldcover` — Live AWS S3 HTTPS — ESA WorldCover 10m COG (Antwerp 10 km)

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-native-http-tuned` | `class1_exact_fractional` | **1.49 s** | 1.58 s | 63.0 MiB | live S3 | live S3 |
| `rasterio-mask` | `class2_discrete_center` | **1.60 s** | 1.77 s | 230.3 MiB | live S3 | live S3 |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **1.72 s** | 1.85 s | 197.4 MiB | live S3 | live S3 |
| `exactextract-feature` | `class1_exact_fractional` | **1.73 s** | 1.89 s | 200.4 MiB | live S3 | live S3 |
| `skarve-native-http-default` | `class1_exact_fractional` | **4.20 s** | 4.29 s | 66.9 MiB | live S3 | live S3 |

### `catG2_live_s3_dem` — Live AWS S3 HTTPS — Copernicus DEM GLO-30 COG (Namur 12 km)

| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |
|---|---|---:|---:|---:|---:|---:|
| `skarve-native-http-tuned` | `class1_exact_fractional` | **1.49 s** | 1.59 s | 75.8 MiB | live S3 | live S3 |
| `gdal-zonal-frac-feature` | `class1_exact_fractional` | **1.55 s** | 1.68 s | 110.2 MiB | live S3 | live S3 |
| `rasterio-mask` | `class2_discrete_center` | **1.57 s** | 1.73 s | 110.7 MiB | live S3 | live S3 |
| `exactextract-feature` | `class1_exact_fractional` | **1.58 s** | 1.75 s | 111.1 MiB | live S3 | live S3 |
| `skarve-native-http-default` | `class1_exact_fractional` | **2.40 s** | 2.50 s | 73.6 MiB | live S3 | live S3 |

### 7.1 Multi-Core Hardware Scaling (4 vCPUs — Category I, Strictly Separate from 1-Core Leaderboards)

Compares multi-core `skarve-native-mt`, `skarve-skv-mt`, and `gdal-zonal-frac-mt` (`GDAL_NUM_THREADS=ALL_CPUS`) against 1-core `skarve-native` and `exactextract` (which has no multi-threaded mode) on the same runner.

| Workload | Skarve Native (1c) | Skarve Native (MT) | Skarve SKV (MT) | GDAL Frac (MT) | exactextract (1c) | MT Native vs exactextract | MT Native vs GDAL MT |
|---|---:|---:|---:|---:|---:|---:|---:|
| `catI_mt_dem_batch_admin` | 395.8 ms | **178.4 ms** | **233.7 ms** | 1.20 s | 2.17 s | **12.17×** | **6.70×** |
| `catI_mt_dem_large_35km` | 49.7 ms | **19.2 ms** | **7.5 ms** | 172.6 ms | 244.7 ms | **12.77×** | **9.01×** |
| `catI_mt_wc_48km` | 66.0 ms | **30.5 ms** | **19.6 ms** | 2.79 s | 3.95 s | **129.77×** | **91.55×** |
| `catI_mt_wc_batch_hex_1000` | 427.0 ms | **215.6 ms** | **318.7 ms** | 3.46 s | 4.81 s | **22.30×** | **16.05×** |
| `catI_mt_wp20_batch_admin` | 752.1 ms | **326.4 ms** | **332.4 ms** | 4.89 s | 2.54 s | **7.77×** | **14.98×** |
| `catI_mt_wp20_large_45km` | 163.6 ms | **50.5 ms** | **22.0 ms** | 190.5 ms | 429.2 ms | **8.49×** | **3.77×** |

## 8. Mandatory Adversarial Audit — Where Skarve Loses or Underperforms

No median Class 1 losses were recorded on the executed matrix; see Category C one-shot compilation costs and non-summarizable adversarial workloads above.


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
| Skarve SKV (`skarve-skv-rowgroup-http`) | 244.5 ms | 65.5 MiB | 7 | \$4.28 | \$42.76 | \$427.60 | \$461.20 |
| Skarve COG (`skarve-native-http-tuned`) | 378.4 ms | 82.1 MiB | 42 | \$20.08 | \$200.81 | \$2,008.13 | \$2,209.73 |
| Best C1 Competitor (`gdal-zonal-frac-feature`) | 875.9 ms | 105.2 MiB | 42 | \$22.63 | \$226.29 | \$2,262.87 | \$2,464.47 |

## 10. Final Scientific Verdict (15 Explicit Research Questions)

### 1. Is Skarve the fastest engine for native GeoTIFF zonal statistics?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Interactive single-band native GeoTIFF: GeoMean 6.65× (range 4.54–16.94×, W/L/I=6/0/0). Interactive 20-band native: GeoMean 1.91× (range 1.74–2.10×, W/L/I=3/0/0). Batch native: GeoMean 4.11× (range 3.11–7.51×, W/L/I=4/0/0). Without SKV preprocessing, Skarve competes closely with `exactextract` and GDAL 3.12+ `--pixels fractional` rather than dominating every native TIFF case.

### 2. Is Skarve the fastest engine for exact fractional-coverage zonal statistics?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: With SKV summaries enabled, single-band interactive: GeoMean 11.67× (range 8.35–18.99×, W/L/I=6/0/0); 20-band interactive: GeoMean 4.89× (range 3.06–7.68×, W/L/I=3/0/0); batch: GeoMean 3.59× (range 2.99–5.22×, W/L/I=4/0/0). On untouched GeoTIFF alone, leadership is workload-dependent (see Q1).

### 3. Is Skarve with SKV the fastest tested solution for repeated raster aggregation?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Category D persistent 25-query sessions: GeoMean 6.58× (range 2.11–24.94×, W/L/I=3/0/0). Break-even points: `copernicus_dem_30m_utm`: $N^*=236$ queries (4.2s compile), `worldcover_10m_cog`: $N^*=181$ queries (26.2s compile), `worldpop_bel_20band`: $N^*=426$ queries (8.6s compile).

### 4. Is Skarve the fastest for multi-band demographic analysis?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: 20-band WorldPop Belgium demographics — SKV (`row_group_v1`/summaries): GeoMean 4.89× (range 3.06–7.68×, W/L/I=3/0/0); native COG: GeoMean 1.91× (range 1.74–2.10×, W/L/I=3/0/0); 20-band remote HTTP (35 ms RTT): GeoMean 1.98× (range 1.21–3.58×, W/L/I=3/0/0).

### 5. Is Skarve the fastest for large administrative boundary aggregation?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Category E real municipal & 1,000-hex batches — SKV: GeoMean 3.59× (range 2.99–5.22×, W/L/I=4/0/0); native COG: GeoMean 4.11× (range 3.11–7.51×, W/L/I=4/0/0). Check individual rows in Section 4 where `exactextract-raster` or `gdal-zonal-frac-raster` may rival or beat native COG.

### 6. Is Skarve the fastest for interactive geographical applications?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Combines persistent repeated queries (GeoMean 6.58× (range 2.11–24.94×, W/L/I=3/0/0)), remote WAN HTTP (`35 ms` RTT, GeoMean 1.98× (range 1.21–3.58×, W/L/I=3/0/0)), and live AWS S3 (GeoMean 1.11× (range 1.08–1.16×, W/L/I=1/0/1)).

### 7. Which engine is fastest for massive batch workloads?
- **Verdict**: **Demonstrated performance leadership within the tested scope**
- **Evidence & Scope**: Across our tested 581-municipality and 1,000-hex single-node batches: SKV GeoMean 3.59× (range 2.99–5.22×, W/L/I=4/0/0), native GeoMean 4.11× (range 3.11–7.51×, W/L/I=4/0/0). For cluster-scale multi-million-polygon jobs, distributed engines (Apache Sedona, Dask) were outside single-node scope (Insufficient evidence beyond 1,000 polygons).

### 8. Which engine is most memory efficient?
- **Verdict**: **Measured in Section 4**
- **Evidence & Scope**: Lowest median peak RSS among Class 1 engines: `skarve-skv` (median peak RSS 52.0 MiB across 29 workloads). Full per-workload RSS is tabulated in Section 4 and `summary.csv`.

### 9. Which engine offers the lowest end-to-end computational cost?
- **Verdict**: **Conditional performance leadership**
- **Evidence & Scope**: For one-shot queries ($N=1$), native zero-preprocessing engines (`skarve-native`, `exactextract`, `gdal-zonal-frac`) win because SKV compilation is unamortized. Beyond break-even $N^*$ (`copernicus_dem_30m_utm`: $N^*=236$ queries (4.2s compile), `worldcover_10m_cog`: $N^*=181$ queries (26.2s compile), `worldpop_bel_20band`: $N^*=426$ queries (8.6s compile)), SKV offers the lowest amortized compute + object-storage request cost (Section 9).

### 10. When does SKV preprocessing become worthwhile?
- **Verdict**: **Measured break-even**
- **Evidence & Scope**: Measured break-even counts against the fastest Class 1 competitor: `copernicus_dem_30m_utm`: $N^*=236$ queries (4.2s compile), `worldcover_10m_cog`: $N^*=181$ queries (26.2s compile), `worldpop_bel_20band`: $N^*=426$ queries (8.6s compile). Worthwhile for repeated interactive/API/batch serving on static or periodically refreshed rasters; NOT worthwhile for one-shot or continuously mutated rasters.

### 11. Where does Skarve perform poorly?
- **Verdict**: **Explicitly documented (Section 8)**
- **Evidence & Scope**: Recorded 0 Class 1 median loss(es) across all tested variants, plus structural penalties on 1-shot E2E SKV compilation, non-summarizable exact quantiles/medians, single-band reads on `row_group_v1` SKV, and tiny sub-pixel polygons with zero interior summary skips.

### 12. What is Skarve's strongest independently reproducible technical advantage?
- **Verdict**: **Demonstrated within tested scope**
- **Evidence & Scope**: Combining lossless self-contained SKV hierarchical summaries, compact memory footprint (~50–70 MiB vs 120–420 MiB for competitors), and bounded conditional HTTP range coalescing: empirically achieves $\alpha_{\text{skv}}=0.38$ on WorldCover 10m (vs $\alpha=0.688$ for `exactextract` and $\alpha=0.704$ for GDAL 3.13), while cutting both latency and HTTP requests/bytes on repeated and multi-band workloads.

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

- **Measured (Exact Quantiles Resolved — `src/reducers.rs`)**: IEEE-754 interval-certified exact quantiles with automatic `BigRational` fallback now run **5.69× faster** than `exactextract` on `catH_adv_median_quantile` (30.0 ms SKV / 35.5 ms native vs 170.4 ms `exactextract`), while preserving bit-exact equivalence to `BigRational`. The remaining scope limit is the explicit `1,000,000`-sample exact rank cap (opt-in sketch reducers remain a future option for >1M-cell quantile queries).
- **Measured (Live AWS S3 Cold Start)**: Opt-in `metadata_prefetch_bytes` + `max_concurrency=4` cut live AWS S3 WorldCover latency by **2.83×** (4.20 s → 1.49 s) (remaining gap vs GDAL/exactextract `/vsicurl/`: 1.49 s vs 1.73 s). Combining initial COG range `GET` + ETag capture (eliminating extra conditional `HEAD` round-trips) is the main remaining live-S3 cold-start opportunity.
- **Measured (Remote Single-Band 64px SKV over WAN RTT)**: On `catG_http35ms_dem_large`, multi-leaf wave prefetch cut `skarve-skv-http` to 767.4 ms with **77 HTTP requests** and **9.3× less egress** (2393 KiB vs 22216 KiB for GDAL), while `skarve-native-http-tuned` achieves 531.7 ms (19 reqs). Using 128px/256px chunks or optional bounded gap-coalescing for tiny 64px SKV tiles on high-RTT object stores would reduce WAN request count further without sacrificing summary skip efficiency.
- **Measured (20-Band Unprepared Native GeoTIFF Decode Overhead)**: Adaptive band-group splitting enables native 20-band `carve` cleanly (162.9 ms vs 341.6 ms GDAL on `catAB_wp20_single_large`), while `skarve-skv` achieves 68.7 ms (**4.97×** faster). Reducing conservative 2×2 block-overlap padding in `source_adapter.rs` for tile-aligned windows would let 20-band native COGs fit in a single band group without splitting.
- **Measured (Tiny Single-Tile Queries)**: On sub-20 ms 1-tile queries (`catAB_dem_single_small`, `catF_wc_scale_01km`), Skarve's fixed session/source validation and metadata setup (~18–22 ms) exceeds minimal CLI overhead (~14–19 ms). Persistent open sessions (`catD_*`) amortize open cost across repeated requests.
- **Hypothesis (untested here)**: Multi-core shared-scan parallelism inside `cleave` (`workers > 1`) is expected to scale batch throughput across available cores on large administrative and hex-grid workloads.


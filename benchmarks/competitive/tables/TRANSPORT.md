# Metered remote reads and Zarr stores

[Report](../COMPETITIVE_RESULTS.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/export/cells.csv) · [Paired records](../data/export/pairs.csv) · [Preprocessing](../data/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Local HTTP · [http-0](../data/rc/public/http/measured/http-0)

AMD EPYC 7763 64-Core Processor · Metered HTTP · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52088119569](https://github.com/FlorentCf/skarve/actions/runs/52088119569) · [Measured build and worker](../data/rc/public/http/receipt.json)

### http · Population COG via HTTP · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum · 0 ms delay

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 92.79 | — | 0.981 [0.976, 0.988] | 93.3 | 56.9 | 163.51 | 14.87 | 6.00 | 959.46 | ok |
| skarve-skv (P) | 94.44 | 1.019 [1.012, 1.025] | — | 94.7 | 55.1 | 164.93 | 14.87 | 7.00 | 931.73 | ok |
| exact-feature | 34.36 | 0.372 [0.364, 0.383] | 0.364 [0.355, 0.376] | 32.7 | 103.3 | 185.94 | 84.22 | 16.00 | 1,196.22 | ok |
| exact-raster | 88.84 | 0.961 [0.947, 0.989] | 0.945 [0.926, 0.966] | 86.4 | 150.5 | 241.43 | 84.24 | 13.00 | 8,660.74 | ok |
| gdal-feature | 40.21 | 0.434 [0.427, 0.439] | 0.426 [0.419, 0.430] | 38.8 | 105.3 | 184.64 | 80.33 | 16.00 | 1,196.22 | ok |
| gdal-raster | 122.26 | 1.337 [1.312, 1.361] | 1.309 [1.293, 1.334] | 120.2 | 171.4 | 266.66 | 80.24 | 13.00 | 8,660.74 | ok |
| exactextractr | 111.07 | 1.203 [1.183, 1.219] | 1.179 [1.162, 1.186] | 108.0 | 469.4 | 4,596.83 | — | 18.00 | 1,196.22 | ok |
| terra-latest-grid | 365.23 | 3.937 [3.915, 3.970] | 3.860 [3.829, 3.935] | 362.0 | 197.8 | 2,977.86 | — | 21.00 | 1,584.00 | ok |
| terrio | 16.24 | 0.176 [0.169, 0.181] | 0.174 [0.166, 0.177] | 26.8 | 77.8 | 59.18 | 29.34 | 5.00 | 1,296.00 | ok |
| cogzilla | 50.79 | 0.548 [0.523, 0.606] | 0.542 [0.513, 0.593] | 53.4 | 249.4 | 590.01 | 206.48 | 5.00 | 1,308.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.99 | 8.50 | skarve | no finite | none | -190.35 |
| skarve-skv | 167.99 | 8.50 | terrio | no finite | none | -1,183.66 |

## Tuned local HTTP · [http-tuned-0](../data/rc/public/http/measured/http-tuned-0)

AMD EPYC 7763 64-Core Processor · Tuned HTTP · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52088119569](https://github.com/FlorentCf/skarve/actions/runs/52088119569) · [Measured build and worker](../data/rc/public/http/receipt.json)

### http · Population COG via HTTP · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum · 0 ms delay

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 92.87 | — | 0.971 [0.961, 0.991] | 93.5 | 57.0 | 164.44 | 14.87 | 6.00 | 927.46 | ok |
| skarve-skv (P) | 95.92 | 1.030 [1.009, 1.041] | — | 96.3 | 55.0 | 166.56 | 14.87 | 7.00 | 931.73 | ok |
| exact-feature | 29.50 | 0.319 [0.309, 0.325] | 0.308 [0.303, 0.314] | 36.2 | 105.0 | 181.13 | 84.33 | 6.00 | 1,212.18 | ok |
| exact-raster | 55.88 | 0.600 [0.575, 0.646] | 0.576 [0.570, 0.640] | 91.9 | 126.7 | 207.67 | 84.29 | 3.00 | 8,691.59 | ok |
| gdal-feature | 35.19 | 0.377 [0.367, 0.386] | 0.367 [0.359, 0.379] | 44.6 | 106.6 | 180.09 | 80.24 | 6.00 | 1,212.18 | ok |
| gdal-raster | 105.38 | 1.129 [1.076, 1.162] | 1.090 [1.057, 1.122] | 195.2 | 164.0 | 250.53 | 80.18 | 4.00 | 17,351.19 | ok |
| exactextractr | 109.54 | 1.184 [1.148, 1.189] | 1.147 [1.118, 1.159] | 115.0 | 476.8 | 4,606.21 | — | 6.00 | 1,212.18 | ok |
| terra-latest-grid | 383.69 | 4.107 [4.048, 4.137] | 4.000 [3.966, 4.051] | 381.0 | 198.0 | 3,028.95 | — | 9.00 | 1,792.00 | ok |
| terrio | 16.26 | 0.176 [0.171, 0.178] | 0.170 [0.164, 0.174] | 26.1 | 77.6 | 59.62 | 29.34 | 5.00 | 1,072.00 | ok |
| cogzilla | 52.26 | 0.553 [0.534, 0.612] | 0.537 [0.522, 0.605] | 54.4 | 249.8 | 590.93 | 206.49 | 5.00 | 1,308.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.99 | 8.50 | skarve | no finite | none | -199.30 |
| skarve-skv | 167.99 | 8.50 | terrio | no finite | none | -1,203.09 |

## HTTP with 20 ms delay · [http-20](../data/rc/public/http/measured/http-20)

AMD EPYC 7763 64-Core Processor · Metered HTTP · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52088119569](https://github.com/FlorentCf/skarve/actions/runs/52088119569) · [Measured build and worker](../data/rc/public/http/receipt.json)

### http · Population COG via HTTP · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 154.08 | — | 0.878 [0.869, 0.885] | 95.3 | 57.0 | 224.76 | 14.87 | 6.00 | 959.46 | ok |
| skarve-skv (P) | 175.56 | 1.139 [1.130, 1.150] | — | 96.5 | 54.9 | 246.77 | 14.87 | 7.00 | 931.73 | ok |
| exact-feature | 296.40 | 1.925 [1.915, 1.940] | 1.693 [1.680, 1.703] | 34.0 | 102.9 | 448.47 | 84.23 | 16.00 | 1,196.22 | ok |
| exact-raster | 352.53 | 2.292 [2.272, 2.317] | 2.010 [2.000, 2.028] | 88.7 | 150.8 | 504.72 | 84.29 | 13.00 | 8,660.74 | ok |
| gdal-feature | 303.22 | 1.968 [1.957, 1.988] | 1.731 [1.727, 1.738] | 40.9 | 105.0 | 449.84 | 80.27 | 16.00 | 1,196.22 | ok |
| gdal-raster | 387.75 | 2.517 [2.490, 2.554] | 2.209 [2.199, 2.220] | 123.6 | 171.4 | 531.58 | 80.18 | 13.00 | 8,660.74 | ok |
| exactextractr | 415.54 | 2.699 [2.673, 2.725] | 2.376 [2.359, 2.382] | 111.0 | 469.6 | 4,942.87 | — | 18.00 | 1,196.22 | ok |
| terra-latest-grid | 802.71 | 5.236 [5.116, 5.263] | 4.563 [4.521, 4.616] | 374.0 | 197.8 | 3,471.08 | — | 21.00 | 1,584.00 | ok |
| terrio | 76.54 | 0.499 [0.492, 0.502] | 0.437 [0.434, 0.438] | 26.8 | 77.8 | 119.94 | 29.34 | 5.00 | 1,296.00 | ok |
| cogzilla | 91.91 | 0.602 [0.582, 0.632] | 0.529 [0.509, 0.555] | 56.9 | 250.0 | 634.42 | 206.46 | 5.00 | 1,308.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.99 | 8.50 | skarve | no finite | none | -449.62 |
| skarve-skv | 167.99 | 8.50 | terrio | no finite | none | -1,453.77 |

## Tuned HTTP with 20 ms delay · [http-tuned-20](../data/rc/public/http/measured/http-tuned-20)

AMD EPYC 7763 64-Core Processor · Tuned HTTP · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52088119569](https://github.com/FlorentCf/skarve/actions/runs/52088119569) · [Measured build and worker](../data/rc/public/http/receipt.json)

### http · Population COG via HTTP · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 152.80 | — | 0.874 [0.871, 0.881] | 94.1 | 57.1 | 223.58 | 14.87 | 6.00 | 927.46 | ok |
| skarve-skv (P) | 174.75 | 1.144 [1.135, 1.148] | — | 95.7 | 55.0 | 245.44 | 14.87 | 7.00 | 931.73 | ok |
| exact-feature | 89.08 | 0.584 [0.582, 0.589] | 0.512 [0.507, 0.514] | 36.7 | 104.6 | 240.47 | 84.22 | 6.00 | 1,212.18 | ok |
| exact-raster | 114.63 | 0.754 [0.744, 0.775] | 0.660 [0.647, 0.675] | 90.8 | 126.9 | 267.19 | 84.28 | 3.00 | 8,691.59 | ok |
| gdal-feature | 94.98 | 0.622 [0.616, 0.626] | 0.542 [0.541, 0.551] | 45.0 | 106.6 | 239.42 | 80.29 | 6.00 | 1,212.18 | ok |
| gdal-raster | 184.81 | 1.212 [1.172, 1.235] | 1.049 [1.033, 1.079] | 192.8 | 164.1 | 329.49 | 80.15 | 4.00 | 17,351.19 | ok |
| exactextractr | 169.01 | 1.108 [1.101, 1.110] | 0.967 [0.960, 0.975] | 115.0 | 476.7 | 4,643.39 | — | 6.00 | 1,212.18 | ok |
| terra-latest-grid | 565.01 | 3.702 [3.666, 3.714] | 3.234 [3.204, 3.261] | 381.0 | 198.0 | 3,203.09 | — | 9.00 | 1,792.00 | ok |
| terrio | 75.97 | 0.498 [0.494, 0.499] | 0.435 [0.433, 0.437] | 26.3 | 77.6 | 118.92 | 29.34 | 5.00 | 1,072.00 | ok |
| cogzilla | 90.48 | 0.595 [0.585, 0.625] | 0.518 [0.515, 0.545] | 55.9 | 249.9 | 628.16 | 206.41 | 5.00 | 1,308.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.99 | 8.50 | skarve | no finite | none | -451.79 |
| skarve-skv | 167.99 | 8.50 | terrio | no finite | none | -1,448.79 |

## Zarr v2 · local · [zarr-v2](../data/rc/measured/zarr-v2)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

All methods read the same Zarr store of 211 files (8.45 MiB). Converting the source TIFF took 327.95 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Zarr v2 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.25 | — | 2.6 | 41.4 | 12.86 | ok |
| terrio | 4.92 | 0.912 [0.665, 1.291] | 6.4 | 55.5 | 21.39 | ok |
| gdal-feature | 6.49 | 1.555 [0.749, 1.843] | 6.7 | 82.1 | 67.19 | ok |
| gdal-raster | 63.58 | 12.164 [9.445, 18.444] | 80.1 | 150.1 | 67.80 | ok |
| exact-feature | 7.06 | 1.697 [0.740, 1.958] | 7.1 | 84.0 | 71.05 | ok |
| exact-raster | 23.41 | 5.234 [3.361, 6.494] | 44.7 | 117.3 | 71.35 | ok |
| skarve-xarray | 30.12 | 5.217 [3.881, 7.959] | 30.3 | 206.7 | 175.26 | ok |
| skarve-dask | 44.09 | 10.641 [7.027, 13.635] | 45.4 | 211.9 | 176.35 | ok |
| xarray-feature | 33.89 | 7.888 [5.349, 9.692] | 33.8 | 261.0 | 190.31 | ok |
| xarray-raster | 172.21 | 40.181 [28.709, 46.067] | 214.2 | 280.4 | 189.38 | ok |
| dask-feature | 38.64 | 9.448 [5.915, 10.035] | 38.1 | 259.7 | 186.82 | ok |
| dask-raster | 504.73 | 122.164 [65.605, 130.106] | 548.1 | 327.9 | 186.86 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Zarr v2 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 6.93 | — | 4.8 | 43.0 | 12.86 | ok |
| terrio | 12.80 | 1.879 [1.441, 1.973] | 15.2 | 66.7 | 24.67 | ok |
| gdal-feature | 24.29 | 3.394 [2.736, 4.437] | 27.0 | 98.0 | 67.94 | ok |
| gdal-raster | 68.42 | 9.430 [7.380, 12.500] | 85.1 | 159.6 | 67.79 | ok |
| exact-feature | 16.36 | 2.237 [1.675, 2.598] | 18.3 | 93.5 | 71.31 | ok |
| exact-raster | 31.35 | 4.315 [3.210, 5.360] | 50.3 | 122.5 | 70.57 | ok |
| skarve-xarray | 56.55 | 7.939 [5.821, 8.400] | 65.6 | 211.9 | 177.05 | ok |
| skarve-dask | 147.41 | 20.603 [14.746, 22.451] | 158.2 | 219.1 | 179.62 | ok |
| xarray-feature | 60.31 | 7.493 [6.676, 9.231] | 64.5 | 271.6 | 188.70 | ok |
| xarray-raster | 166.24 | 21.831 [14.842, 27.615] | 202.6 | 286.4 | 187.32 | ok |
| dask-feature | 137.82 | 19.215 [14.225, 20.690] | 146.7 | 276.6 | 185.81 | ok |
| dask-raster | 499.86 | 67.445 [49.289, 75.211] | 540.9 | 352.7 | 190.08 | ok |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Zarr v2 · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 16.39 | — | 13.9 | 45.5 | 12.86 | ok |
| terrio | 35.35 | 2.158 [1.332, 2.249] | 58.9 | 70.0 | 25.69 | ok |
| gdal-feature | 36.47 | 2.332 [1.437, 2.520] | 45.7 | 86.8 | 67.06 | ok |
| gdal-raster | 73.11 | 4.299 [3.082, 5.339] | 91.4 | 152.8 | 67.89 | ok |
| exact-feature | 35.12 | 2.031 [1.547, 2.490] | 39.9 | 87.4 | 70.29 | ok |
| exact-raster | 43.48 | 2.569 [1.687, 3.070] | 60.2 | 117.9 | 70.00 | ok |
| skarve-xarray | 58.51 | 3.475 [3.042, 3.786] | 66.3 | 215.4 | 177.55 | ok |
| skarve-dask | 141.91 | 8.622 [6.529, 10.195] | 150.6 | 220.0 | 177.23 | ok |
| xarray-feature | 144.77 | 8.783 [6.309, 9.731] | 155.6 | 266.2 | 189.95 | ok |
| xarray-raster | 216.28 | 12.332 [10.200, 15.086] | 262.1 | 280.9 | 187.07 | ok |
| dask-feature | 250.31 | 14.942 [9.902, 17.320] | 264.3 | 268.4 | 189.09 | ok |
| dask-raster | 546.24 | 30.916 [19.562, 35.047] | 584.8 | 381.9 | 189.43 | ok |

## Zarr v3 · local · [zarr-v3](../data/rc/measured/zarr-v3)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

All methods read the same Zarr store of 206 files (8.46 MiB). Converting the source TIFF took 386.62 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Zarr v3 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.70 | — | 2.5 | 41.0 | 12.86 | ok |
| terrio | 4.50 | 0.970 [0.851, 1.368] | 6.1 | 58.4 | 24.73 | ok |
| gdal-feature | 6.48 | 1.485 [1.210, 1.634] | 6.7 | 83.8 | 67.89 | ok |
| gdal-raster | 56.08 | 11.655 [10.285, 15.615] | 74.4 | 171.3 | 67.40 | ok |
| exact-feature | 6.15 | 1.356 [1.121, 1.663] | 6.3 | 85.1 | 71.23 | ok |
| exact-raster | 24.37 | 5.324 [4.969, 6.468] | 41.9 | 132.3 | 70.22 | ok |
| skarve-xarray | 20.68 | 4.311 [3.530, 5.550] | 20.6 | 208.0 | 176.35 | ok |
| skarve-dask | 40.81 | 9.092 [8.191, 9.903] | 42.4 | 214.8 | 179.62 | ok |
| xarray-feature | 29.56 | 6.722 [5.721, 7.127] | 29.9 | 259.5 | 188.42 | ok |
| xarray-raster | 175.81 | 38.574 [34.459, 41.808] | 224.7 | 277.4 | 187.38 | ok |
| dask-feature | 34.03 | 7.631 [6.455, 9.545] | 34.4 | 257.1 | 185.18 | ok |
| dask-raster | 495.08 | 106.127 [94.618, 118.700] | 536.9 | 347.0 | 190.27 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Zarr v3 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.99 | — | 4.1 | 42.7 | 12.86 | ok |
| terrio | 16.71 | 1.869 [1.437, 2.330] | 20.0 | 66.2 | 24.74 | ok |
| gdal-feature | 23.68 | 2.704 [2.159, 3.295] | 28.8 | 101.3 | 67.20 | ok |
| gdal-raster | 84.30 | 8.262 [6.543, 15.248] | 109.8 | 173.9 | 67.91 | ok |
| exact-feature | 20.28 | 2.332 [1.633, 2.898] | 23.1 | 96.1 | 70.63 | ok |
| exact-raster | 34.22 | 3.781 [2.904, 5.349] | 56.5 | 135.6 | 71.15 | ok |
| skarve-xarray | 70.80 | 7.054 [5.874, 8.930] | 72.5 | 209.7 | 175.61 | ok |
| skarve-dask | 153.12 | 17.789 [14.533, 20.914] | 164.5 | 218.5 | 177.34 | ok |
| xarray-feature | 76.06 | 7.476 [6.424, 10.698] | 80.1 | 270.7 | 187.14 | ok |
| xarray-raster | 191.46 | 24.714 [17.012, 31.788] | 237.3 | 287.3 | 189.17 | ok |
| dask-feature | 144.46 | 14.642 [12.826, 20.244] | 153.9 | 277.7 | 186.14 | ok |
| dask-raster | 526.03 | 65.571 [45.524, 70.400] | 577.9 | 370.5 | 190.55 | ok |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Zarr v3 · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 17.42 | — | 15.0 | 45.2 | 12.86 | ok |
| terrio | 37.32 | 2.275 [1.846, 2.495] | 63.9 | 67.5 | 21.37 | ok |
| gdal-feature | 44.87 | 2.535 [2.066, 3.814] | 55.9 | 92.8 | 67.64 | ok |
| gdal-raster | 91.79 | 5.435 [3.952, 8.541] | 115.4 | 169.1 | 67.94 | ok |
| exact-feature | 39.46 | 2.426 [1.745, 2.702] | 44.7 | 91.3 | 70.48 | ok |
| exact-raster | 43.88 | 2.534 [2.027, 3.105] | 66.6 | 133.3 | 71.00 | ok |
| skarve-xarray | 70.26 | 3.896 [2.931, 4.823] | 79.1 | 214.8 | 177.36 | ok |
| skarve-dask | 144.40 | 9.136 [6.790, 9.670] | 156.1 | 218.6 | 176.71 | ok |
| xarray-feature | 147.04 | 8.817 [7.295, 9.847] | 157.7 | 266.7 | 189.68 | ok |
| xarray-raster | 220.49 | 13.960 [11.192, 17.475] | 269.3 | 282.7 | 189.07 | ok |
| dask-feature | 267.77 | 17.242 [13.549, 20.355] | 286.2 | 266.1 | 184.60 | ok |
| dask-raster | 581.31 | 34.151 [26.881, 37.363] | 627.8 | 363.4 | 187.11 | ok |

## Sharded Zarr v3 · local · [zarr-shard](../data/rc/measured/zarr-shard)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

All methods read the same Zarr store of 24 files (8.46 MiB). Converting the source TIFF took 224.08 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.81 | — | 2.1 | 41.5 | 12.85 | ok |
| terrio | 5.61 | 1.442 [1.192, 2.084] | 6.9 | 59.8 | 24.74 | ok |
| gdal-feature | 6.53 | 1.670 [1.510, 1.936] | 6.6 | 83.1 | 67.73 | ok |
| gdal-raster | 53.30 | 13.985 [12.880, 39.343] | 77.5 | 199.5 | 67.21 | ok |
| exact-feature | 6.45 | 1.672 [1.413, 1.887] | 6.5 | 84.6 | 71.27 | ok |
| exact-raster | 23.22 | 6.017 [5.396, 7.096] | 48.7 | 149.2 | 70.38 | ok |
| skarve-xarray | 18.71 | 5.068 [4.558, 6.035] | 18.7 | 211.6 | 180.03 | ok |
| skarve-dask | 20.89 | 5.620 [5.000, 6.376] | 20.6 | 214.5 | 180.70 | ok |
| xarray-feature | 26.99 | 7.146 [6.664, 7.599] | 27.1 | 259.1 | 188.73 | ok |
| xarray-raster | 289.29 | 77.796 [72.059, 87.642] | 317.9 | 444.5 | 189.43 | ok |
| dask-feature | 34.67 | 9.133 [7.747, 10.120] | 35.0 | 260.4 | 183.90 | ok |
| dask-raster | 140.39 | 37.704 [33.640, 42.944] | 169.0 | 358.5 | 188.22 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 11.19 | — | 8.3 | 42.5 | 12.86 | ok |
| terrio | 19.36 | 1.981 [1.408, 2.876] | 23.9 | 66.5 | 21.34 | ok |
| gdal-feature | 20.37 | 1.993 [1.569, 3.193] | 23.5 | 102.6 | 67.39 | ok |
| gdal-raster | 60.19 | 8.158 [4.501, 12.107] | 86.6 | 191.3 | 67.20 | ok |
| exact-feature | 18.51 | 1.654 [1.357, 2.690] | 22.8 | 100.0 | 71.04 | ok |
| exact-raster | 35.15 | 3.563 [2.729, 5.253] | 60.4 | 158.0 | 71.25 | ok |
| skarve-xarray | 44.40 | 3.862 [3.291, 6.642] | 50.5 | 217.8 | 177.25 | ok |
| skarve-dask | 61.86 | 5.517 [4.611, 9.453] | 67.4 | 221.8 | 180.67 | ok |
| xarray-feature | 73.03 | 6.853 [5.743, 11.001] | 76.8 | 302.0 | 190.46 | ok |
| xarray-raster | 311.82 | 27.320 [21.571, 48.436] | 332.2 | 459.5 | 189.46 | ok |
| dask-feature | 84.66 | 9.445 [6.594, 11.947] | 102.2 | 310.6 | 190.07 | ok |
| dask-raster | 161.86 | 17.613 [12.124, 23.722] | 190.7 | 368.5 | 190.91 | ok |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Sharded Zarr v3 · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.64 | — | 13.1 | 45.6 | 12.86 | ok |
| terrio | 35.21 | 2.329 [2.184, 2.550] | 63.0 | 72.9 | 25.70 | ok |
| gdal-feature | 34.14 | 2.324 [1.964, 2.474] | 36.1 | 92.6 | 67.64 | ok |
| gdal-raster | 74.69 | 5.044 [4.541, 8.213] | 101.3 | 185.6 | 67.09 | ok |
| exact-feature | 36.18 | 2.428 [2.092, 2.712] | 38.0 | 94.1 | 70.89 | ok |
| exact-raster | 47.31 | 3.231 [2.895, 3.474] | 73.3 | 153.9 | 70.60 | ok |
| skarve-xarray | 49.70 | 3.363 [3.098, 4.079] | 55.6 | 219.6 | 176.44 | ok |
| skarve-dask | 58.74 | 3.888 [3.720, 4.617] | 63.1 | 222.7 | 177.34 | ok |
| xarray-feature | 155.18 | 10.910 [9.480, 11.905] | 163.3 | 272.6 | 191.71 | ok |
| xarray-raster | 326.17 | 23.033 [20.396, 25.471] | 358.8 | 449.2 | 186.83 | ok |
| dask-feature | 242.64 | 16.016 [14.742, 21.324] | 262.5 | 282.9 | 186.17 | ok |
| dask-raster | 186.96 | 12.233 [11.119, 14.404] | 212.3 | 361.0 | 187.73 | ok |

### retail · 256 stores · 4 CPUs

WorldPop · Sharded Zarr v3 · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 31.54 | — | 54.3 | 57.3 | 12.86 | ok |
| terrio | 49.52 | 1.452 [1.312, 2.010] | 131.8 | 96.4 | 21.35 | ok |
| gdal-feature | 131.91 | 4.113 [3.646, 4.737] | 137.6 | 116.9 | 67.51 | ok |
| gdal-raster | 158.79 | 4.837 [4.088, 6.088] | 202.8 | 188.1 | 67.30 | ok |
| exact-feature | 171.27 | 5.325 [4.391, 5.667] | 178.0 | 120.0 | 70.44 | ok |
| exact-raster | 115.73 | 3.723 [3.189, 3.986] | 153.8 | 145.2 | 70.48 | ok |
| skarve-xarray | 163.86 | 5.458 [4.253, 7.072] | 202.7 | 229.5 | 178.45 | ok |
| skarve-dask | 207.91 | 6.764 [5.383, 8.236] | 258.2 | 238.2 | 178.37 | ok |
| xarray-feature | 1,835.54 | 57.337 [45.854, 70.072] | 1,879.4 | 268.2 | 186.65 | ok |
| xarray-raster | 593.66 | 18.265 [17.343, 23.721] | 633.2 | 456.0 | 185.15 | ok |
| dask-feature | 3,958.26 | 127.060 [108.099, 135.726] | 4,336.3 | 288.0 | 186.14 | ok |
| dask-raster | 321.35 | 10.700 [8.468, 12.971] | 353.1 | 363.8 | 188.35 | ok |

## Zarr v2 · tuned HTTP · [zarr-http-v2](../data/rc/measured/zarr-http-v2)

INTEL(R) XEON(R) PLATINUM 8573C · Tuned HTTP · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

All methods read the same Zarr store of 211 files (8.45 MiB). Converting the source TIFF took 327.95 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Zarr v2 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 171.49 | — | 88.9 | 43.6 | 254.27 | 12.86 | 7.00 | 66.25 | ok |
| terrio | 74.44 | 0.422 [0.404, 0.447] | 19.4 | 60.5 | 142.63 | 25.76 | 6.00 | 66.25 | ok |
| gdal-feature | 285.13 | 1.633 [1.226, 1.704] | 34.0 | 84.2 | 486.45 | 68.05 | 15.00 | 102.04 | ok |
| gdal-raster | 1,822.05 | 10.279 [8.013, 10.945] | 306.6 | 147.6 | 2,016.61 | 68.21 | 283.00 | 8,653.09 | ok |
| exact-feature | 250.59 | 1.462 [1.034, 1.635] | 24.0 | 85.3 | 474.96 | 71.50 | 13.00 | 66.25 | ok |
| exact-raster | 1,758.82 | 10.058 [7.411, 10.620] | 213.2 | 113.5 | 1,970.84 | 71.65 | 283.00 | 8,653.09 | ok |
| skarve-xarray | 377.90 | 2.105 [1.861, 2.437] | 268.2 | 214.2 | 1,749.73 | 181.00 | 21.00 | 169.77 | ok |
| skarve-dask | 437.68 | 2.456 [2.139, 2.682] | 300.7 | 217.1 | 1,804.02 | 182.41 | 21.00 | 169.77 | ok |
| xarray-feature | 411.86 | 2.318 [2.027, 2.573] | 330.3 | 266.0 | 1,856.76 | 192.49 | 7.00 | 66.27 | ok |
| xarray-raster | 1,008.05 | 5.878 [5.213, 6.124] | 559.6 | 285.9 | 2,436.52 | 191.90 | 277.00 | 8,653.12 | ok |
| dask-feature | 426.03 | 2.255 [1.865, 2.793] | 343.9 | 265.7 | 1,826.43 | 190.43 | 7.00 | 66.27 | ok |
| dask-raster | 2,061.90 | 11.931 [8.682, 12.919] | 948.8 | 301.0 | 3,450.79 | 190.55 | 277.00 | 8,653.12 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Zarr v2 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 247.31 | — | 103.9 | 46.2 | 359.94 | 12.87 | 37.00 | 699.03 | ok |
| terrio | 1,347.93 | 5.622 [4.808, 6.492] | 59.4 | 74.5 | 1,431.45 | 25.75 | 46.00 | 867.42 | ok |
| gdal-feature | 683.65 | 2.784 [2.435, 3.015] | 95.3 | 94.5 | 892.82 | 68.11 | 77.00 | 1,814.17 | ok |
| gdal-raster | 1,843.11 | 7.397 [6.709, 7.904] | 282.4 | 147.1 | 2,028.51 | 68.05 | 283.00 | 8,653.09 | ok |
| exact-feature | 491.56 | 2.019 [1.774, 2.133] | 64.4 | 93.5 | 696.75 | 71.47 | 53.00 | 922.32 | ok |
| exact-raster | 1,780.61 | 7.154 [6.504, 7.437] | 216.2 | 122.0 | 2,020.28 | 71.62 | 283.00 | 8,653.09 | ok |
| skarve-xarray | 602.03 | 2.369 [2.173, 2.621] | 357.3 | 218.8 | 1,882.13 | 180.75 | 85.00 | 2,276.37 | ok |
| skarve-dask | 890.89 | 3.568 [3.173, 3.960] | 479.0 | 221.8 | 2,179.49 | 181.25 | 85.00 | 2,276.37 | ok |
| xarray-feature | 548.90 | 2.289 [1.979, 2.343] | 403.3 | 271.0 | 1,988.55 | 190.46 | 47.00 | 922.34 | ok |
| xarray-raster | 1,081.78 | 4.183 [3.951, 4.680] | 604.2 | 285.9 | 2,485.16 | 190.66 | 277.00 | 8,653.12 | ok |
| dask-feature | 738.18 | 2.836 [2.531, 3.187] | 519.9 | 274.4 | 2,115.81 | 191.77 | 47.00 | 922.34 | ok |
| dask-raster | 2,077.49 | 8.369 [7.497, 8.665] | 955.3 | 303.2 | 3,482.20 | 190.46 | 277.00 | 8,653.12 | ok |

## Zarr v3 · tuned HTTP · [zarr-http-v3](../data/rc/measured/zarr-http-v3)

INTEL(R) XEON(R) PLATINUM 8573C · Tuned HTTP · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

All methods read the same Zarr store of 206 files (8.46 MiB). Converting the source TIFF took 386.62 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 207.25 | — | 122.4 | 43.6 | 343.93 | 12.86 | 7.00 | 68.79 | ok |
| terrio | 77.90 | 0.380 [0.333, 0.412] | 23.1 | 60.6 | 157.64 | 25.76 | 6.00 | 68.79 | ok |
| gdal-feature | 251.18 | 1.252 [1.070, 1.372] | 37.9 | 84.4 | 497.46 | 67.89 | 13.00 | 104.57 | ok |
| gdal-raster | 1,899.03 | 9.273 [8.188, 9.979] | 399.3 | 154.4 | 2,153.35 | 68.12 | 281.00 | 8,655.63 | ok |
| exact-feature | 215.10 | 1.048 [0.943, 1.219] | 27.2 | 85.6 | 432.60 | 71.82 | 11.00 | 68.79 | ok |
| exact-raster | 1,748.04 | 8.497 [7.813, 9.307] | 255.4 | 120.8 | 1,981.79 | 71.59 | 281.00 | 8,655.63 | ok |
| skarve-xarray | 433.53 | 2.067 [1.968, 6.394] | 318.6 | 216.4 | 2,124.11 | 182.53 | 19.00 | 172.28 | ok |
| skarve-dask | 541.88 | 2.594 [2.227, 3.139] | 411.6 | 217.0 | 2,211.00 | 182.05 | 19.00 | 172.28 | ok |
| xarray-feature | 522.99 | 2.256 [2.106, 2.685] | 437.4 | 266.2 | 2,139.47 | 191.94 | 5.00 | 68.79 | ok |
| xarray-raster | 1,112.33 | 5.359 [5.202, 5.734] | 670.7 | 285.0 | 2,579.06 | 190.58 | 275.00 | 8,655.63 | ok |
| dask-feature | 511.12 | 2.466 [2.099, 3.207] | 428.0 | 267.3 | 2,277.51 | 192.73 | 5.00 | 68.79 | ok |
| dask-raster | 2,183.43 | 10.643 [10.126, 11.096] | 1,121.6 | 300.4 | 3,902.11 | 188.80 | 275.00 | 8,655.63 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 260.19 | — | 121.4 | 46.3 | 350.19 | 12.87 | 37.00 | 701.56 | ok |
| terrio | 1,385.14 | 5.326 [4.405, 6.158] | 76.9 | 74.6 | 1,502.81 | 25.75 | 46.00 | 869.96 | ok |
| gdal-feature | 660.27 | 2.515 [2.100, 2.657] | 94.9 | 95.7 | 874.18 | 68.18 | 75.00 | 1,816.71 | ok |
| gdal-raster | 1,939.83 | 7.089 [6.388, 8.168] | 398.7 | 154.2 | 2,223.85 | 67.98 | 281.00 | 8,655.63 | ok |
| exact-feature | 471.94 | 1.863 [1.633, 1.936] | 78.1 | 93.5 | 740.64 | 71.30 | 51.00 | 924.85 | ok |
| exact-raster | 1,795.87 | 6.904 [6.065, 7.421] | 285.6 | 123.0 | 2,074.11 | 71.68 | 281.00 | 8,655.63 | ok |
| skarve-xarray | 669.17 | 2.426 [2.228, 5.140] | 373.4 | 219.9 | 2,333.99 | 181.94 | 83.00 | 2,278.88 | ok |
| skarve-dask | 909.93 | 3.654 [2.850, 3.934] | 495.7 | 223.2 | 2,424.67 | 182.53 | 83.00 | 2,278.88 | ok |
| xarray-feature | 654.14 | 2.288 [1.986, 2.814] | 523.3 | 271.5 | 2,096.95 | 191.87 | 45.00 | 924.85 | ok |
| xarray-raster | 1,092.51 | 4.473 [4.010, 4.646] | 698.3 | 286.5 | 2,776.21 | 190.46 | 275.00 | 8,655.63 | ok |
| dask-feature | 787.22 | 2.953 [2.491, 3.564] | 557.5 | 273.8 | 2,586.24 | 190.86 | 45.00 | 924.85 | ok |
| dask-raster | 2,226.36 | 8.264 [7.602, 8.850] | 1,071.3 | 304.8 | 3,850.08 | 192.68 | 275.00 | 8,655.63 | ok |

## Sharded Zarr v3 · tuned HTTP · [zarr-http-shard](../data/rc/measured/zarr-http-shard)

INTEL(R) XEON(R) PLATINUM 8573C · Tuned HTTP · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

All methods read the same Zarr store of 24 files (8.46 MiB). Converting the source TIFF took 224.08 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 201.52 | — | 94.8 | 43.6 | 297.30 | 12.87 | 8.00 | 69.67 | ok |
| terrio | 95.25 | 0.487 [0.408, 0.512] | 19.7 | 61.0 | 158.89 | 25.76 | 7.00 | 69.67 | ok |
| gdal-feature | 261.99 | 1.306 [1.115, 1.399] | 34.6 | 84.0 | 472.33 | 68.10 | 13.00 | 80.96 | ok |
| gdal-raster | 701.34 | 3.502 [2.793, 3.739] | 210.7 | 159.1 | 896.20 | 67.88 | 65.00 | 8,931.46 | ok |
| exact-feature | 252.23 | 1.298 [1.081, 1.481] | 24.0 | 85.2 | 451.93 | 71.48 | 13.00 | 80.96 | ok |
| exact-raster | 594.88 | 2.954 [2.722, 3.077] | 137.5 | 125.6 | 836.12 | 71.64 | 65.00 | 8,931.46 | ok |
| skarve-xarray | 357.50 | 1.767 [1.684, 1.889] | 274.3 | 217.0 | 1,781.69 | 182.12 | 4.00 | 173.17 | ok |
| skarve-dask | 376.35 | 1.904 [1.677, 2.134] | 287.4 | 216.7 | 1,725.47 | 182.00 | 4.00 | 173.17 | ok |
| xarray-feature | 465.28 | 2.193 [1.935, 2.779] | 345.6 | 265.8 | 1,869.07 | 190.65 | 5.00 | 127.27 | ok |
| xarray-raster | 1,135.78 | 5.588 [4.548, 7.098] | 1,100.3 | 443.4 | 2,598.65 | 192.05 | 26.00 | 8,660.83 | ok |
| dask-feature | 474.54 | 2.312 [1.975, 2.650] | 373.1 | 268.3 | 1,899.24 | 191.49 | 4.00 | 173.17 | ok |
| dask-raster | 638.59 | 3.122 [2.706, 3.461] | 503.4 | 309.2 | 2,034.16 | 192.31 | 26.00 | 8,660.83 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 202.84 | — | 100.1 | 46.4 | 299.59 | 12.87 | 17.00 | 703.46 | ok |
| terrio | 152.62 | 0.746 [0.739, 0.789] | 36.7 | 65.9 | 216.19 | 25.68 | 21.00 | 872.11 | ok |
| gdal-feature | 355.53 | 1.780 [1.639, 1.834] | 70.4 | 95.6 | 564.65 | 68.06 | 30.00 | 1,001.96 | ok |
| gdal-raster | 631.88 | 3.115 [2.701, 3.349] | 177.6 | 159.1 | 853.48 | 68.27 | 65.00 | 8,931.46 | ok |
| exact-feature | 370.66 | 1.700 [1.680, 1.913] | 55.1 | 94.4 | 565.41 | 71.46 | 30.00 | 1,001.96 | ok |
| exact-raster | 586.54 | 2.908 [2.710, 3.028] | 120.2 | 127.2 | 794.33 | 71.49 | 65.00 | 8,931.46 | ok |
| skarve-xarray | 505.06 | 2.364 [2.215, 2.687] | 351.0 | 220.9 | 1,825.75 | 181.08 | 8.00 | 2,280.78 | ok |
| skarve-dask | 508.25 | 2.502 [2.238, 2.972] | 350.8 | 222.6 | 1,854.75 | 181.14 | 8.00 | 2,280.78 | ok |
| xarray-feature | 483.62 | 2.289 [2.178, 2.649] | 400.7 | 294.4 | 1,871.01 | 190.08 | 14.00 | 1,237.63 | ok |
| xarray-raster | 1,102.74 | 5.140 [4.841, 6.287] | 1,056.9 | 443.8 | 2,501.87 | 192.74 | 26.00 | 8,660.83 | ok |
| dask-feature | 521.03 | 2.510 [2.404, 2.971] | 445.0 | 291.6 | 1,852.24 | 190.54 | 9.00 | 3,150.10 | ok |
| dask-raster | 710.08 | 3.388 [3.190, 3.713] | 567.7 | 310.2 | 2,125.34 | 191.21 | 26.00 | 8,660.83 | ok |

## Sharded Zarr v3 · default HTTP · [zarr-default-shard](../data/rc/measured/zarr-default-shard)

INTEL(R) XEON(R) PLATINUM 8573C · Metered HTTP · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

All methods read the same Zarr store of 24 files (8.46 MiB). Converting the source TIFF took 224.08 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 196.58 | — | 92.4 | 43.6 | 308.50 | 12.86 | 8.00 | 69.67 | ok |
| terrio | 95.20 | 0.491 [0.458, 0.524] | 20.6 | 60.6 | 163.22 | 25.75 | 7.00 | 69.67 | ok |
| gdal-feature | 262.02 | 1.340 [1.309, 1.378] | 33.4 | 83.7 | 463.05 | 67.95 | 13.00 | 80.96 | ok |
| gdal-raster | 1,556.97 | 8.081 [7.395, 8.466] | 196.7 | 156.1 | 1,763.92 | 67.95 | 65.00 | 8,771.46 | ok |
| exact-feature | 251.72 | 1.310 [1.248, 1.361] | 23.3 | 85.2 | 458.01 | 71.56 | 13.00 | 80.96 | ok |
| exact-raster | 1,528.25 | 7.658 [7.382, 8.067] | 134.4 | 122.9 | 1,746.46 | 71.57 | 65.00 | 8,771.46 | ok |
| skarve-xarray | 336.02 | 1.685 [1.623, 1.899] | 252.2 | 215.7 | 1,629.81 | 181.30 | 4.00 | 173.17 | ok |
| skarve-dask | 356.23 | 1.764 [1.695, 2.390] | 273.3 | 217.3 | 1,665.20 | 181.41 | 4.00 | 173.17 | ok |
| xarray-feature | 432.72 | 2.188 [1.903, 2.618] | 324.9 | 265.4 | 1,879.32 | 189.73 | 5.00 | 127.27 | ok |
| xarray-raster | 1,120.87 | 5.915 [5.092, 6.117] | 1,077.2 | 441.3 | 2,468.45 | 192.41 | 26.00 | 8,660.83 | ok |
| dask-feature | 419.25 | 2.100 [1.966, 2.468] | 338.0 | 268.9 | 1,809.60 | 192.36 | 4.00 | 173.17 | ok |
| dask-raster | 658.39 | 3.374 [3.067, 3.649] | 523.3 | 306.6 | 2,075.03 | 191.90 | 26.00 | 8,660.83 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 207.52 | — | 104.9 | 46.2 | 294.64 | 12.87 | 17.00 | 703.46 | ok |
| terrio | 148.36 | 0.722 [0.689, 0.810] | 36.6 | 65.6 | 219.10 | 25.74 | 21.00 | 872.11 | ok |
| gdal-feature | 620.08 | 3.028 [2.845, 3.146] | 71.0 | 94.2 | 814.03 | 67.89 | 30.00 | 969.96 | ok |
| gdal-raster | 1,574.37 | 7.591 [7.214, 8.000] | 193.3 | 156.0 | 1,793.85 | 67.93 | 65.00 | 8,771.46 | ok |
| exact-feature | 617.61 | 3.043 [2.842, 3.212] | 69.5 | 93.4 | 846.97 | 71.85 | 30.00 | 969.96 | ok |
| exact-raster | 1,516.21 | 7.328 [7.025, 7.580] | 144.5 | 124.5 | 1,725.97 | 71.72 | 65.00 | 8,771.46 | ok |
| skarve-xarray | 486.54 | 2.273 [2.160, 2.469] | 330.5 | 221.6 | 1,887.13 | 182.04 | 8.00 | 2,280.78 | ok |
| skarve-dask | 506.31 | 2.369 [2.205, 2.674] | 354.1 | 222.6 | 1,835.82 | 181.60 | 8.00 | 2,280.78 | ok |
| xarray-feature | 500.03 | 2.371 [2.129, 2.600] | 412.0 | 292.7 | 1,891.91 | 190.95 | 14.00 | 1,237.63 | ok |
| xarray-raster | 1,196.95 | 5.854 [4.779, 6.130] | 1,155.2 | 443.9 | 2,485.06 | 192.78 | 26.00 | 8,660.83 | ok |
| dask-feature | 556.85 | 2.425 [2.218, 2.989] | 496.3 | 291.2 | 1,938.61 | 190.48 | 9.00 | 3,150.10 | ok |
| dask-raster | 673.49 | 3.234 [3.016, 3.651] | 542.0 | 310.9 | 2,074.37 | 192.20 | 26.00 | 8,660.83 | ok |

## Live S3 with extra readers · [gha-52063399169-160981399808](https://github.com/FlorentCf/skarve/actions/runs/52063399169/job/160981399808)

AMD EPYC 9V45 96-Core Processor • CPUs [0] · Direct HTTPS · public S3 · [driver](https://github.com/FlorentCf/skarve/commit/2d95350ae3727afea8786e519cabb09470523c4b)

### live_cover · WorldCover, 10 km near Antwerp, anonymous HTTPS · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https

| Setting | ms | vs skarve-https-default | vs skarve-https-tuned | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-https-default | 1,378.31 | — | 0.972 [0.923, 1.046] | 68.7 | 69.1 | ok |
| skarve-https-tuned | 1,447.81 | 1.029 [0.956, 1.083] | — | 68.2 | 69.1 | ok |
| exact-feature | 1,901.17 | 1.401 [1.271, 1.432] | 1.321 [1.297, 1.403] | 170.9 | 212.6 | ok |
| exact-raster | 2,410.40 | 1.734 [1.632, 1.815] | 1.664 [1.618, 1.796] | 241.2 | 294.2 | ok |
| gdal-feature | 1,935.41 | 1.406 [1.296, 1.457] | 1.354 [1.309, 1.403] | 183.8 | 211.0 | ok |
| gdal-raster | 2,135.07 | 1.554 [1.437, 1.649] | 1.467 [1.445, 1.610] | 214.1 | 286.1 | ok |
| terrio | 1,472.46 | 1.038 [0.997, 1.102] | 1.017 [0.983, 1.032] | 70.5 | 135.9 | ok |
| cogzilla | 1,978.75 | 1.424 [1.372, 1.497] | 1.428 [1.326, 1.462] | 489.5 | 665.1 | ok |

### live_dem · Copernicus, 12 km in Belgium, native tile via HTTPS · 1 CPU

Copernicus DEM · native S3 tile · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https

| Setting | ms | vs skarve-https-default | vs skarve-https-tuned | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-https-default | 1,457.83 | — | 0.947 [0.915, 1.006] | 83.1 | 75.1 | ok |
| skarve-https-tuned | 1,564.20 | 1.056 [0.994, 1.093] | — | 83.9 | 75.1 | ok |
| exact-feature | 1,790.19 | 1.235 [1.147, 1.268] | 1.154 [1.128, 1.180] | 69.7 | 126.6 | ok |
| exact-raster | 2,651.85 | 1.821 [1.657, 1.886] | 1.712 [1.642, 1.741] | 179.5 | 219.9 | ok |
| gdal-feature | 1,827.85 | 1.259 [1.164, 1.308] | 1.171 [1.138, 1.201] | 72.4 | 127.5 | ok |
| gdal-raster | 2,668.41 | 1.804 [1.714, 1.878] | 1.725 [1.670, 1.750] | 211.8 | 257.2 | ok |
| terrio | 1,429.52 | 0.995 [0.935, 1.012] | 0.930 [0.899, 0.962] | 53.9 | 112.5 | ok |
| cogzilla | 1,886.03 | 1.282 [1.154, 1.340] | 1.214 [1.134, 1.255] | 88.0 | 296.3 | ok |

## Live S3 with extra readers · [gha-52063399169-160981400055](https://github.com/FlorentCf/skarve/actions/runs/52063399169/job/160981400055)

AMD EPYC 7763 64-Core Processor • CPUs [0] · Direct HTTPS · public S3 · [driver](https://github.com/FlorentCf/skarve/commit/2d95350ae3727afea8786e519cabb09470523c4b)

### live_cover · WorldCover, 10 km near Antwerp, anonymous HTTPS · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https

| Setting | ms | vs skarve-https-default | vs skarve-https-tuned | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-https-default | 1,153.83 | — | 0.971 [0.893, 1.009] | 104.3 | 68.2 | ok |
| skarve-https-tuned | 1,176.20 | 1.030 [0.991, 1.120] | — | 103.8 | 68.1 | ok |
| exact-feature | 1,586.73 | 1.384 [1.333, 1.432] | 1.353 [1.265, 1.387] | 252.8 | 212.5 | ok |
| exact-raster | 2,058.19 | 1.781 [1.739, 1.850] | 1.685 [1.652, 1.845] | 352.0 | 294.2 | ok |
| gdal-feature | 1,579.65 | 1.357 [1.331, 1.430] | 1.338 [1.263, 1.370] | 254.2 | 210.8 | ok |
| gdal-raster | 1,780.39 | 1.551 [1.462, 1.661] | 1.505 [1.446, 1.556] | 298.0 | 285.9 | ok |
| terrio | 1,191.99 | 1.028 [0.965, 1.128] | 0.996 [0.953, 1.043] | 99.9 | 135.9 | ok |
| cogzilla | 1,871.30 | 1.663 [1.571, 1.706] | 1.580 [1.482, 1.680] | 744.3 | 664.1 | ok |

### live_dem · Copernicus, 12 km in Belgium, native tile via HTTPS · 1 CPU

Copernicus DEM · native S3 tile · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https

| Setting | ms | vs skarve-https-default | vs skarve-https-tuned | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-https-default | 1,307.13 | — | 1.026 [0.926, 1.095] | 117.2 | 75.1 | ok |
| skarve-https-tuned | 1,261.29 | 0.975 [0.913, 1.080] | — | 116.4 | 74.6 | ok |
| exact-feature | 1,412.05 | 1.098 [1.030, 1.199] | 1.132 [1.076, 1.164] | 93.3 | 126.4 | ok |
| exact-raster | 2,123.78 | 1.593 [1.541, 1.816] | 1.660 [1.601, 1.776] | 244.2 | 219.8 | ok |
| gdal-feature | 1,417.42 | 1.085 [1.026, 1.214] | 1.123 [1.093, 1.138] | 97.2 | 127.3 | ok |
| gdal-raster | 2,102.90 | 1.616 [1.546, 1.813] | 1.688 [1.624, 1.740] | 290.6 | 257.2 | ok |
| terrio | 1,135.89 | 0.880 [0.833, 0.955] | 0.906 [0.881, 0.929] | 73.9 | 112.4 | ok |
| cogzilla | 1,475.95 | 1.134 [1.066, 1.282] | 1.163 [1.132, 1.241] | 124.3 | 295.9 | ok |

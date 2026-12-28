# Metered remote reads and Zarr stores · `3071aa4`

[Report](../RECHECK.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/recheck/export/cells.csv) · [Paired records](../data/recheck/export/pairs.csv) · [Preprocessing](../data/recheck/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/recheck/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Local HTTP · [http-0](../data/recheck/public/http/measured/http-0)

AMD EPYC 9V45 96-Core Processor · Metered HTTP · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344868503](https://github.com/FlorentCf/skarve/actions/runs/52344868503) · [Measured build and worker](../data/recheck/public/http/receipt.json)

### http · Population COG via HTTP · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum · 0 ms delay

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.35 | — | 0.896 [0.877, 0.916] | 12.8 | 30.4 | 47.54 | 14.88 | 6.00 | 959.46 | ok |
| skarve-skv (P) | 13.90 | 1.117 [1.092, 1.140] | — | 14.2 | 28.6 | 48.46 | 14.88 | 7.00 | 931.73 | ok |
| exact-feature | 24.65 | 1.958 [1.943, 2.062] | 1.784 [1.738, 1.830] | 23.8 | 103.2 | 145.51 | 84.46 | 16.00 | 1,196.22 | ok |
| exact-raster | 65.98 | 5.243 [5.202, 5.610] | 4.785 [4.609, 4.925] | 64.2 | 151.0 | 183.43 | 84.55 | 13.00 | 8,660.74 | ok |
| gdal-feature | 30.29 | 2.403 [2.381, 2.525] | 2.157 [2.107, 2.207] | 29.1 | 105.3 | 144.33 | 80.30 | 16.00 | 1,196.22 | ok |
| gdal-raster | 92.99 | 7.523 [7.348, 7.626] | 6.740 [6.580, 6.884] | 91.2 | 171.5 | 205.63 | 80.38 | 13.00 | 8,660.74 | ok |
| exactextractr | 71.88 | 5.745 [5.642, 5.904] | 5.107 [5.000, 5.390] | 69.0 | 469.5 | 3,313.28 | — | 18.00 | 1,196.22 | ok |
| terra-latest-grid | 270.02 | 21.545 [20.983, 22.109] | 19.237 [18.793, 19.834] | 267.0 | 197.7 | 1,896.42 | — | 21.00 | 1,584.00 | ok |
| terrio | 11.71 | 0.936 [0.920, 0.966] | 0.838 [0.828, 0.857] | 18.2 | 78.0 | 44.23 | 29.34 | 5.00 | 1,296.00 | ok |
| cogzilla | 39.67 | 3.228 [2.943, 3.484] | 2.877 [2.661, 3.045] | 41.4 | 251.0 | 455.45 | 206.58 | 5.00 | 1,308.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 137.10 | 8.50 | skarve | no finite | none | -156.51 |
| skarve-skv | 137.10 | 8.50 | terrio | no finite | none | -165.35 |

## Tuned local HTTP · [http-tuned-0](../data/recheck/public/http/measured/http-tuned-0)

AMD EPYC 9V45 96-Core Processor · Tuned HTTP · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344868503](https://github.com/FlorentCf/skarve/actions/runs/52344868503) · [Measured build and worker](../data/recheck/public/http/receipt.json)

### http · Population COG via HTTP · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum · 0 ms delay

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.40 | — | 0.899 [0.876, 0.909] | 12.7 | 30.4 | 46.91 | 14.88 | 6.00 | 927.46 | ok |
| skarve-skv (P) | 13.95 | 1.113 [1.100, 1.142] | — | 13.9 | 28.6 | 48.78 | 14.88 | 7.00 | 931.73 | ok |
| exact-feature | 21.81 | 1.716 [1.705, 1.819] | 1.552 [1.514, 1.632] | 26.2 | 104.7 | 141.96 | 84.48 | 6.00 | 1,212.18 | ok |
| exact-raster | 41.93 | 3.394 [3.205, 3.730] | 3.040 [2.904, 3.323] | 64.4 | 127.1 | 161.52 | 84.45 | 3.00 | 8,691.59 | ok |
| gdal-feature | 26.90 | 2.180 [2.111, 2.191] | 1.927 [1.912, 1.973] | 32.6 | 106.8 | 139.10 | 80.44 | 6.00 | 1,212.18 | ok |
| gdal-raster | 76.25 | 6.141 [5.853, 6.536] | 5.584 [5.338, 5.692] | 135.6 | 164.2 | 191.26 | 80.47 | 4.00 | 17,351.19 | ok |
| exactextractr | 71.17 | 5.762 [5.518, 5.959] | 5.072 [4.970, 5.262] | 74.0 | 477.2 | 3,320.94 | — | 6.00 | 1,212.18 | ok |
| terra-latest-grid | 279.95 | 22.618 [22.026, 24.540] | 20.092 [19.451, 21.966] | 278.0 | 197.9 | 1,953.81 | — | 9.00 | 1,792.00 | ok |
| terrio | 11.52 | 0.941 [0.905, 0.963] | 0.825 [0.813, 0.861] | 17.8 | 77.7 | 44.29 | 29.34 | 5.00 | 1,072.00 | ok |
| cogzilla | 36.98 | 2.986 [2.880, 3.175] | 2.645 [2.563, 2.889] | 39.3 | 250.7 | 451.14 | 206.54 | 5.00 | 1,308.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 137.10 | 8.50 | skarve | no finite | none | -156.23 |
| skarve-skv | 137.10 | 8.50 | terrio | no finite | none | -167.39 |

## HTTP with 20 ms delay · [http-20](../data/recheck/public/http/measured/http-20)

AMD EPYC 9V45 96-Core Processor · Metered HTTP · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344868503](https://github.com/FlorentCf/skarve/actions/runs/52344868503) · [Measured build and worker](../data/recheck/public/http/receipt.json)

### http · Population COG via HTTP · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.63 | — | 0.773 [0.768, 0.777] | 14.1 | 30.4 | 117.08 | 14.88 | 6.00 | 959.46 | ok |
| skarve-skv (P) | 95.21 | 1.293 [1.287, 1.302] | — | 15.5 | 28.2 | 137.16 | 14.88 | 7.00 | 931.73 | ok |
| exact-feature | 290.86 | 3.949 [3.930, 3.970] | 3.053 [3.040, 3.065] | 27.1 | 103.4 | 412.13 | 84.51 | 16.00 | 1,196.22 | ok |
| exact-raster | 334.15 | 4.534 [4.514, 4.555] | 3.505 [3.493, 3.511] | 68.6 | 150.8 | 457.80 | 84.45 | 13.00 | 8,660.74 | ok |
| gdal-feature | 296.19 | 4.025 [4.007, 4.039] | 3.114 [3.104, 3.119] | 32.5 | 105.3 | 413.44 | 80.37 | 16.00 | 1,196.22 | ok |
| gdal-raster | 362.41 | 4.932 [4.892, 4.961] | 3.813 [3.783, 3.845] | 96.3 | 171.6 | 480.56 | 80.39 | 13.00 | 8,660.74 | ok |
| exactextractr | 381.09 | 5.181 [5.162, 5.194] | 4.007 [3.987, 4.013] | 76.0 | 469.5 | 3,842.13 | — | 18.00 | 1,196.22 | ok |
| terra-latest-grid | 713.84 | 9.702 [9.615, 9.758] | 7.502 [7.446, 7.520] | 286.0 | 197.9 | 2,484.77 | — | 21.00 | 1,584.00 | ok |
| terrio | 72.43 | 0.984 [0.978, 0.992] | 0.763 [0.756, 0.765] | 19.3 | 77.7 | 105.50 | 29.34 | 5.00 | 1,296.00 | ok |
| cogzilla | 80.61 | 1.106 [1.057, 1.126] | 0.849 [0.815, 0.881] | 43.9 | 251.8 | 515.17 | 206.52 | 5.00 | 1,308.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 137.10 | 8.50 | skarve | no finite | none | -417.25 |
| skarve-skv | 137.10 | 8.50 | terrio | no finite | none | -432.44 |

## Tuned HTTP with 20 ms delay · [http-tuned-20](../data/recheck/public/http/measured/http-tuned-20)

AMD EPYC 9V45 96-Core Processor · Tuned HTTP · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344868503](https://github.com/FlorentCf/skarve/actions/runs/52344868503) · [Measured build and worker](../data/recheck/public/http/receipt.json)

### http · Population COG via HTTP · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.36 | — | 0.773 [0.770, 0.775] | 13.9 | 30.5 | 109.77 | 14.88 | 6.00 | 927.46 | ok |
| skarve-skv (P) | 95.09 | 1.294 [1.290, 1.299] | — | 15.4 | 28.4 | 131.51 | 14.88 | 7.00 | 931.73 | ok |
| exact-feature | 82.87 | 1.130 [1.122, 1.135] | 0.872 [0.868, 0.876] | 27.6 | 104.8 | 203.40 | 84.49 | 6.00 | 1,212.18 | ok |
| exact-raster | 104.57 | 1.424 [1.389, 1.453] | 1.099 [1.077, 1.117] | 67.4 | 127.0 | 227.07 | 84.53 | 3.00 | 8,691.59 | ok |
| gdal-feature | 87.47 | 1.191 [1.186, 1.197] | 0.921 [0.913, 0.926] | 34.5 | 106.8 | 201.65 | 80.45 | 6.00 | 1,212.18 | ok |
| gdal-raster | 159.61 | 2.180 [2.135, 2.199] | 1.683 [1.641, 1.710] | 138.9 | 164.1 | 276.51 | 80.39 | 4.00 | 17,351.19 | ok |
| exactextractr | 133.88 | 1.819 [1.804, 1.833] | 1.405 [1.393, 1.416] | 78.0 | 476.7 | 3,575.51 | — | 6.00 | 1,212.18 | ok |
| terra-latest-grid | 477.40 | 6.494 [6.318, 6.532] | 5.033 [4.892, 5.051] | 293.0 | 198.0 | 2,244.62 | — | 9.00 | 1,792.00 | ok |
| terrio | 72.14 | 0.983 [0.980, 0.991] | 0.762 [0.757, 0.764] | 19.3 | 77.7 | 105.29 | 29.35 | 5.00 | 1,072.00 | ok |
| cogzilla | 80.29 | 1.097 [1.073, 1.110] | 0.844 [0.826, 0.864] | 42.3 | 252.8 | 505.04 | 206.55 | 5.00 | 1,308.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 137.10 | 8.50 | skarve | no finite | none | -417.85 |
| skarve-skv | 137.10 | 8.50 | terrio | no finite | none | -430.67 |

## Zarr v2 · local · [zarr-v2](../data/recheck/public/zarr/measured/zarr-v2)

AMD EPYC 9V45 96-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

[Workflow 52344909559](https://github.com/FlorentCf/skarve/actions/runs/52344909559) · [Measured build and worker](../data/recheck/public/zarr/receipt.json)

All methods read the same Zarr store of 211 files (8.45 MiB). Converting the source TIFF took 151.68 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Zarr v2 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.50 | — | 2.8 | 29.1 | 19.57 | ok |
| terrio | 2.19 | 0.896 [0.842, 0.941] | 4.1 | 73.7 | 33.75 | ok |
| gdal-feature | 3.52 | 1.388 [1.275, 1.531] | 3.6 | 94.8 | 82.75 | ok |
| gdal-raster | 32.04 | 13.066 [10.466, 13.793] | 39.4 | 164.0 | 82.72 | ok |
| exact-feature | 3.33 | 1.336 [1.241, 1.391] | 3.4 | 97.1 | 86.68 | ok |
| exact-raster | 8.40 | 3.456 [3.247, 3.846] | 15.6 | 129.9 | 86.63 | ok |
| skarve-xarray | 10.07 | 4.182 [3.757, 4.642] | 11.5 | 250.5 | 220.83 | ok |
| skarve-dask | 19.44 | 7.850 [7.655, 8.280] | 21.7 | 255.4 | 224.35 | ok |
| xarray-feature | 14.28 | 5.827 [5.430, 6.169] | 14.8 | 315.2 | 230.17 | ok |
| xarray-raster | 79.00 | 31.511 [30.236, 34.576] | 110.9 | 333.4 | 229.83 | ok |
| dask-feature | 17.86 | 7.392 [6.680, 7.574] | 18.6 | 316.6 | 229.66 | ok |
| dask-raster | 206.54 | 87.672 [79.773, 97.688] | 249.8 | 401.0 | 229.82 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Zarr v2 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 5.43 | — | 5.7 | 30.4 | 19.56 | ok |
| terrio | 6.85 | 1.245 [1.199, 1.300] | 10.2 | 81.6 | 33.75 | ok |
| gdal-feature | 11.82 | 2.159 [2.126, 2.214] | 13.4 | 107.8 | 82.63 | ok |
| gdal-raster | 37.28 | 6.842 [6.697, 7.062] | 45.0 | 169.3 | 82.67 | ok |
| exact-feature | 8.49 | 1.558 [1.525, 1.588] | 9.4 | 107.7 | 86.83 | ok |
| exact-raster | 12.89 | 2.389 [2.308, 2.438] | 20.5 | 135.0 | 86.75 | ok |
| skarve-xarray | 27.25 | 4.968 [4.910, 5.067] | 35.6 | 252.3 | 220.76 | ok |
| skarve-dask | 72.14 | 13.449 [12.894, 13.676] | 84.6 | 260.8 | 220.74 | ok |
| xarray-feature | 30.14 | 5.477 [5.343, 5.623] | 34.5 | 326.4 | 229.81 | ok |
| xarray-raster | 83.20 | 15.332 [15.073, 15.934] | 116.6 | 357.5 | 229.96 | ok |
| dask-feature | 60.41 | 11.151 [10.724, 11.372] | 70.6 | 335.0 | 229.79 | ok |
| dask-raster | 213.50 | 39.265 [38.469, 47.113] | 257.8 | 407.4 | 229.75 | ok |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Zarr v2 · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 15.22 | — | 16.2 | 33.2 | 19.45 | ok |
| terrio | 19.32 | 1.255 [1.237, 1.291] | 34.3 | 84.5 | 33.88 | ok |
| gdal-feature | 17.60 | 1.156 [1.137, 1.169] | 22.0 | 98.8 | 82.66 | ok |
| gdal-raster | 35.63 | 2.347 [2.320, 2.372] | 43.2 | 166.6 | 82.65 | ok |
| exact-feature | 16.80 | 1.101 [1.086, 1.112] | 19.1 | 100.8 | 86.62 | ok |
| exact-raster | 19.23 | 1.263 [1.249, 1.273] | 26.8 | 129.8 | 86.55 | ok |
| skarve-xarray | 33.38 | 2.199 [2.158, 2.213] | 41.4 | 255.6 | 220.93 | ok |
| skarve-dask | 69.88 | 4.574 [4.525, 4.677] | 81.4 | 263.7 | 220.92 | ok |
| xarray-feature | 75.15 | 4.934 [4.893, 4.990] | 84.0 | 319.7 | 229.75 | ok |
| xarray-raster | 101.83 | 6.718 [6.627, 6.854] | 134.5 | 352.1 | 229.70 | ok |
| dask-feature | 129.29 | 8.547 [8.427, 8.592] | 144.3 | 323.6 | 229.70 | ok |
| dask-raster | 228.32 | 14.892 [14.703, 17.286] | 271.7 | 419.9 | 229.73 | ok |

## Zarr v3 · local · [zarr-v3](../data/recheck/public/zarr/measured/zarr-v3)

AMD EPYC 9V45 96-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

[Workflow 52344909559](https://github.com/FlorentCf/skarve/actions/runs/52344909559) · [Measured build and worker](../data/recheck/public/zarr/receipt.json)

All methods read the same Zarr store of 206 files (8.46 MiB). Converting the source TIFF took 165.37 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Zarr v3 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.64 | — | 3.0 | 29.0 | 19.57 | ok |
| terrio | 2.40 | 0.911 [0.896, 0.982] | 4.4 | 73.8 | 33.88 | ok |
| gdal-feature | 3.64 | 1.408 [1.360, 1.510] | 3.8 | 95.4 | 82.69 | ok |
| gdal-raster | 26.75 | 10.541 [9.788, 12.937] | 34.7 | 181.7 | 82.74 | ok |
| exact-feature | 3.51 | 1.351 [1.186, 1.417] | 3.6 | 97.7 | 86.65 | ok |
| exact-raster | 8.47 | 3.306 [3.130, 3.588] | 16.3 | 143.5 | 86.82 | ok |
| skarve-xarray | 10.31 | 3.941 [3.765, 4.322] | 11.7 | 250.5 | 220.88 | ok |
| skarve-dask | 19.85 | 7.908 [7.389, 7.970] | 22.0 | 254.4 | 220.80 | ok |
| xarray-feature | 14.27 | 5.483 [5.296, 5.890] | 14.7 | 320.1 | 229.59 | ok |
| xarray-raster | 82.07 | 32.108 [30.859, 33.771] | 116.9 | 354.9 | 229.70 | ok |
| dask-feature | 17.61 | 6.682 [6.554, 7.292] | 18.2 | 321.0 | 229.70 | ok |
| dask-raster | 207.13 | 85.311 [77.950, 92.263] | 252.5 | 422.8 | 229.76 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Zarr v3 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 5.52 | — | 5.9 | 30.3 | 19.44 | ok |
| terrio | 6.93 | 1.256 [1.212, 1.285] | 10.5 | 81.6 | 33.86 | ok |
| gdal-feature | 12.50 | 2.233 [2.204, 2.306] | 14.4 | 111.5 | 82.57 | ok |
| gdal-raster | 37.14 | 6.651 [6.517, 6.883] | 45.0 | 182.8 | 82.59 | ok |
| exact-feature | 8.53 | 1.552 [1.473, 1.616] | 9.5 | 109.7 | 86.68 | ok |
| exact-raster | 13.22 | 2.410 [2.304, 2.629] | 21.1 | 149.8 | 86.80 | ok |
| skarve-xarray | 28.79 | 5.131 [5.058, 5.252] | 37.4 | 252.1 | 220.60 | ok |
| skarve-dask | 73.08 | 13.155 [12.634, 15.718] | 86.4 | 260.9 | 220.79 | ok |
| xarray-feature | 28.41 | 5.103 [4.895, 5.281] | 32.8 | 331.7 | 229.76 | ok |
| xarray-raster | 87.96 | 15.861 [15.576, 16.112] | 121.7 | 362.3 | 229.87 | ok |
| dask-feature | 63.17 | 11.358 [11.144, 11.893] | 73.0 | 338.3 | 229.51 | ok |
| dask-raster | 214.47 | 38.070 [37.789, 45.438] | 258.7 | 428.9 | 229.88 | ok |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Zarr v3 · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 15.26 | — | 16.2 | 33.2 | 19.46 | ok |
| terrio | 19.38 | 1.268 [1.245, 1.283] | 34.5 | 84.6 | 33.88 | ok |
| gdal-feature | 18.78 | 1.233 [1.207, 1.253] | 23.9 | 105.2 | 82.68 | ok |
| gdal-raster | 36.15 | 2.374 [2.338, 2.431] | 44.4 | 178.4 | 82.71 | ok |
| exact-feature | 17.51 | 1.141 [1.124, 1.161] | 20.2 | 105.0 | 86.95 | ok |
| exact-raster | 19.84 | 1.295 [1.278, 1.341] | 28.0 | 144.6 | 86.54 | ok |
| skarve-xarray | 34.60 | 2.256 [2.192, 2.360] | 43.1 | 255.4 | 220.62 | ok |
| skarve-dask | 70.96 | 4.647 [4.527, 4.870] | 83.2 | 261.7 | 220.62 | ok |
| xarray-feature | 76.83 | 5.068 [4.964, 5.113] | 85.9 | 324.5 | 230.04 | ok |
| xarray-raster | 107.73 | 7.027 [6.923, 7.255] | 141.6 | 342.1 | 229.73 | ok |
| dask-feature | 131.04 | 8.592 [8.491, 8.706] | 146.1 | 328.3 | 229.75 | ok |
| dask-raster | 237.94 | 15.774 [15.184, 18.001] | 284.4 | 425.6 | 229.94 | ok |

## Sharded Zarr v3 · local · [zarr-shard](../data/recheck/public/zarr/measured/zarr-shard)

AMD EPYC 9V45 96-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

[Workflow 52344909559](https://github.com/FlorentCf/skarve/actions/runs/52344909559) · [Measured build and worker](../data/recheck/public/zarr/receipt.json)

All methods read the same Zarr store of 24 files (8.46 MiB). Converting the source TIFF took 104.00 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.17 | — | 2.5 | 28.7 | 19.43 | ok |
| terrio | 2.46 | 1.146 [1.108, 1.231] | 4.5 | 75.0 | 33.87 | ok |
| gdal-feature | 3.67 | 1.727 [1.610, 1.920] | 3.7 | 95.5 | 82.75 | ok |
| gdal-raster | 29.10 | 13.822 [13.029, 14.670] | 38.7 | 214.1 | 82.75 | ok |
| exact-feature | 3.73 | 1.719 [1.617, 1.795] | 3.8 | 97.7 | 86.73 | ok |
| exact-raster | 10.75 | 4.926 [4.591, 5.351] | 21.0 | 161.3 | 86.77 | ok |
| skarve-xarray | 9.97 | 4.696 [4.481, 5.227] | 10.8 | 251.9 | 220.97 | ok |
| skarve-dask | 11.73 | 5.499 [5.361, 5.901] | 12.6 | 253.9 | 221.00 | ok |
| xarray-feature | 16.11 | 7.499 [6.913, 8.099] | 16.4 | 320.2 | 229.66 | ok |
| xarray-raster | 134.71 | 63.557 [59.638, 84.603] | 150.3 | 504.8 | 229.72 | ok |
| dask-feature | 19.44 | 8.947 [8.501, 9.651] | 20.1 | 324.4 | 229.91 | ok |
| dask-raster | 66.86 | 31.560 [30.083, 34.122] | 83.7 | 420.0 | 229.84 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 5.01 | — | 5.3 | 30.3 | 19.56 | ok |
| terrio | 7.18 | 1.441 [1.385, 1.451] | 11.0 | 83.6 | 33.74 | ok |
| gdal-feature | 9.40 | 1.858 [1.814, 2.358] | 10.9 | 115.3 | 82.65 | ok |
| gdal-raster | 32.20 | 6.468 [6.345, 7.381] | 42.0 | 206.2 | 82.60 | ok |
| exact-feature | 9.32 | 1.885 [1.831, 1.975] | 10.9 | 113.5 | 86.64 | ok |
| exact-raster | 15.75 | 3.123 [2.873, 3.525] | 25.4 | 158.8 | 86.59 | ok |
| skarve-xarray | 21.60 | 4.312 [4.190, 4.498] | 25.9 | 258.8 | 220.68 | ok |
| skarve-dask | 29.02 | 5.819 [5.678, 6.072] | 33.2 | 260.8 | 220.70 | ok |
| xarray-feature | 34.56 | 6.831 [6.658, 7.037] | 37.4 | 358.5 | 229.68 | ok |
| xarray-raster | 118.19 | 23.868 [23.123, 30.399] | 134.0 | 515.4 | 229.78 | ok |
| dask-feature | 40.01 | 8.147 [7.692, 8.688] | 49.0 | 365.7 | 229.88 | ok |
| dask-raster | 70.02 | 14.132 [13.667, 15.083] | 85.8 | 427.5 | 229.66 | ok |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Sharded Zarr v3 · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 15.05 | — | 16.0 | 32.9 | 19.43 | ok |
| terrio | 19.65 | 1.305 [1.275, 1.327] | 35.2 | 87.9 | 33.86 | ok |
| gdal-feature | 16.55 | 1.096 [1.072, 1.115] | 17.5 | 105.7 | 82.55 | ok |
| gdal-raster | 38.95 | 2.601 [2.544, 2.630] | 48.9 | 196.3 | 82.80 | ok |
| exact-feature | 16.94 | 1.137 [1.103, 1.159] | 18.0 | 108.6 | 86.90 | ok |
| exact-raster | 21.79 | 1.446 [1.439, 1.477] | 31.6 | 156.3 | 86.82 | ok |
| skarve-xarray | 28.28 | 1.894 [1.862, 1.915] | 32.6 | 262.5 | 220.72 | ok |
| skarve-dask | 34.84 | 2.312 [2.235, 2.388] | 39.1 | 264.4 | 220.88 | ok |
| xarray-feature | 79.28 | 5.318 [5.177, 5.347] | 84.7 | 328.6 | 229.52 | ok |
| xarray-raster | 152.27 | 10.078 [9.957, 12.322] | 167.2 | 515.3 | 229.86 | ok |
| dask-feature | 125.82 | 8.434 [8.283, 8.660] | 142.2 | 344.0 | 229.91 | ok |
| dask-raster | 88.95 | 5.985 [5.847, 8.063] | 104.6 | 422.4 | 230.04 | ok |

### retail · 256 stores · 4 CPUs

WorldPop · Sharded Zarr v3 · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.13 | — | 43.1 | 46.9 | 19.45 | ok |
| terrio | 17.30 | 0.919 [0.871, 0.967] | 57.7 | 109.0 | 33.87 | ok |
| gdal-feature | 48.56 | 2.561 [2.382, 2.637] | 51.7 | 132.1 | 82.71 | ok |
| gdal-raster | 62.27 | 3.254 [3.161, 3.379] | 72.2 | 197.1 | 82.77 | ok |
| exact-feature | 60.51 | 3.170 [3.006, 3.304] | 64.0 | 137.0 | 86.74 | ok |
| exact-raster | 52.82 | 2.808 [2.636, 2.897] | 62.8 | 154.1 | 86.67 | ok |
| skarve-xarray | 68.12 | 3.560 [3.461, 3.735] | 101.8 | 270.7 | 220.71 | ok |
| skarve-dask | 95.64 | 5.130 [4.757, 5.294] | 132.2 | 278.9 | 220.58 | ok |
| xarray-feature | 788.98 | 40.961 [39.300, 43.333] | 839.8 | 327.4 | 229.62 | ok |
| xarray-raster | 210.76 | 10.971 [10.539, 12.139] | 226.0 | 509.6 | 229.77 | ok |
| dask-feature | 1,865.31 | 97.774 [92.356, 101.412] | 2,122.1 | 344.7 | 229.88 | ok |
| dask-raster | 147.52 | 7.819 [7.614, 8.135] | 162.9 | 423.8 | 229.65 | ok |

## Zarr v2 · tuned HTTP · [zarr-http-v2](../data/recheck/public/zarr/measured/zarr-http-v2)

AMD EPYC 9V45 96-Core Processor · Tuned HTTP · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

[Workflow 52344909559](https://github.com/FlorentCf/skarve/actions/runs/52344909559) · [Measured build and worker](../data/recheck/public/zarr/receipt.json)

All methods read the same Zarr store of 211 files (8.45 MiB). Converting the source TIFF took 151.68 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Zarr v2 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 87.04 | — | 7.0 | 30.9 | 124.82 | 19.57 | 7.00 | 66.25 | ok |
| terrio | 64.38 | 0.739 [0.738, 0.742] | 8.4 | 78.3 | 99.86 | 33.88 | 6.00 | 66.25 | ok |
| gdal-feature | 258.88 | 2.980 [2.963, 2.983] | 17.5 | 96.6 | 354.80 | 82.80 | 15.00 | 102.04 | ok |
| gdal-raster | 1,647.65 | 18.919 [18.834, 19.010] | 140.1 | 159.7 | 1,758.42 | 82.81 | 283.00 | 8,653.09 | ok |
| exact-feature | 234.48 | 2.695 [2.679, 2.715] | 12.8 | 98.4 | 335.78 | 87.10 | 13.00 | 66.25 | ok |
| exact-raster | 1,620.67 | 18.627 [18.529, 18.698] | 112.3 | 127.4 | 1,736.67 | 86.97 | 283.00 | 8,653.09 | ok |
| skarve-xarray | 258.80 | 2.980 [2.956, 3.002] | 161.3 | 255.0 | 978.03 | 221.10 | 21.00 | 169.77 | ok |
| skarve-dask | 310.25 | 3.566 [3.498, 3.595] | 176.5 | 257.1 | 1,030.50 | 221.08 | 21.00 | 169.77 | ok |
| xarray-feature | 266.45 | 3.057 [3.013, 3.078] | 186.0 | 318.9 | 1,048.32 | 229.93 | 7.00 | 66.27 | ok |
| xarray-raster | 836.37 | 9.584 [9.547, 9.674] | 298.9 | 341.8 | 1,569.29 | 229.98 | 277.00 | 8,653.12 | ok |
| dask-feature | 274.54 | 3.157 [3.113, 3.192] | 194.1 | 321.7 | 1,056.75 | 230.04 | 7.00 | 66.27 | ok |
| dask-raster | 1,705.29 | 19.598 [19.479, 19.795] | 428.1 | 359.2 | 2,469.81 | 230.01 | 277.00 | 8,653.12 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Zarr v2 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 151.61 | — | 13.6 | 33.8 | 189.82 | 19.57 | 37.00 | 699.03 | ok |
| terrio | 1,353.12 | 8.930 [8.637, 10.194] | 26.1 | 92.2 | 1,395.36 | 33.88 | 46.00 | 867.42 | ok |
| gdal-feature | 618.71 | 4.080 [4.076, 4.087] | 46.2 | 107.2 | 724.98 | 82.78 | 77.00 | 1,814.17 | ok |
| gdal-raster | 1,653.02 | 10.897 [10.885, 10.906] | 143.1 | 159.5 | 1,761.85 | 82.85 | 283.00 | 8,653.09 | ok |
| exact-feature | 449.19 | 2.963 [2.957, 2.974] | 33.9 | 106.4 | 568.45 | 86.97 | 53.00 | 922.32 | ok |
| exact-raster | 1,621.06 | 10.699 [10.667, 10.716] | 106.0 | 135.7 | 1,737.88 | 87.02 | 283.00 | 8,653.09 | ok |
| skarve-xarray | 436.08 | 2.872 [2.842, 2.910] | 187.5 | 258.7 | 1,139.25 | 220.96 | 85.00 | 2,276.37 | ok |
| skarve-dask | 673.36 | 4.444 [4.407, 4.493] | 236.5 | 263.3 | 1,384.25 | 221.03 | 85.00 | 2,276.37 | ok |
| xarray-feature | 359.54 | 2.367 [2.354, 2.400] | 210.5 | 327.0 | 1,092.17 | 229.93 | 47.00 | 922.34 | ok |
| xarray-raster | 841.66 | 5.555 [5.529, 5.621] | 304.4 | 343.3 | 1,571.84 | 229.96 | 277.00 | 8,653.12 | ok |
| dask-feature | 510.18 | 3.370 [3.340, 3.494] | 252.8 | 331.7 | 1,240.99 | 230.00 | 47.00 | 922.34 | ok |
| dask-raster | 1,706.39 | 11.259 [11.216, 11.287] | 418.2 | 360.5 | 2,462.24 | 229.98 | 277.00 | 8,653.12 | ok |

## Zarr v3 · tuned HTTP · [zarr-http-v3](../data/recheck/public/zarr/measured/zarr-http-v3)

AMD EPYC 9V45 96-Core Processor · Tuned HTTP · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

[Workflow 52344909559](https://github.com/FlorentCf/skarve/actions/runs/52344909559) · [Measured build and worker](../data/recheck/public/zarr/receipt.json)

All methods read the same Zarr store of 206 files (8.46 MiB). Converting the source TIFF took 165.37 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 87.33 | — | 7.3 | 30.9 | 126.73 | 19.57 | 7.00 | 68.79 | ok |
| terrio | 64.62 | 0.741 [0.735, 0.745] | 8.7 | 78.4 | 100.28 | 33.88 | 6.00 | 68.79 | ok |
| gdal-feature | 218.22 | 2.504 [2.478, 2.510] | 17.4 | 96.8 | 312.76 | 82.77 | 13.00 | 104.57 | ok |
| gdal-raster | 1,603.18 | 18.354 [18.235, 18.398] | 129.1 | 166.7 | 1,716.24 | 82.83 | 281.00 | 8,655.63 | ok |
| exact-feature | 193.30 | 2.213 [2.202, 2.219] | 12.0 | 98.2 | 295.75 | 86.77 | 11.00 | 68.79 | ok |
| exact-raster | 1,574.82 | 18.031 [17.927, 18.106] | 103.1 | 134.4 | 1,690.71 | 86.91 | 281.00 | 8,655.63 | ok |
| skarve-xarray | 261.44 | 2.992 [2.936, 3.026] | 163.2 | 255.0 | 987.41 | 220.93 | 19.00 | 172.28 | ok |
| skarve-dask | 312.36 | 3.555 [3.523, 3.594] | 177.8 | 257.2 | 1,025.85 | 221.09 | 19.00 | 172.28 | ok |
| xarray-feature | 268.37 | 3.058 [2.997, 3.091] | 188.1 | 319.0 | 1,055.92 | 230.02 | 5.00 | 68.79 | ok |
| xarray-raster | 830.62 | 9.506 [9.422, 9.574] | 299.3 | 341.5 | 1,578.77 | 230.04 | 275.00 | 8,655.63 | ok |
| dask-feature | 272.26 | 3.120 [3.043, 3.182] | 192.1 | 321.6 | 1,057.52 | 229.96 | 5.00 | 68.79 | ok |
| dask-raster | 1,706.02 | 19.509 [19.464, 19.723] | 434.6 | 359.0 | 2,472.83 | 230.02 | 275.00 | 8,655.63 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 152.02 | — | 13.9 | 33.8 | 190.17 | 19.58 | 37.00 | 701.56 | ok |
| terrio | 1,317.23 | 8.653 [8.583, 8.881] | 26.6 | 92.1 | 1,361.01 | 33.88 | 46.00 | 869.96 | ok |
| gdal-feature | 578.78 | 3.810 [3.792, 3.819] | 46.7 | 107.9 | 689.92 | 82.82 | 75.00 | 1,816.71 | ok |
| gdal-raster | 1,612.90 | 10.629 [10.564, 10.691] | 142.3 | 166.7 | 1,725.15 | 82.78 | 281.00 | 8,655.63 | ok |
| exact-feature | 408.96 | 2.692 [2.680, 2.706] | 33.9 | 107.1 | 522.59 | 86.92 | 51.00 | 924.85 | ok |
| exact-raster | 1,583.00 | 10.426 [10.379, 10.441] | 108.3 | 136.4 | 1,697.67 | 86.96 | 281.00 | 8,655.63 | ok |
| skarve-xarray | 440.30 | 2.883 [2.858, 2.953] | 191.0 | 259.2 | 1,148.44 | 221.07 | 83.00 | 2,278.88 | ok |
| skarve-dask | 679.79 | 4.472 [4.454, 4.518] | 245.8 | 263.1 | 1,389.56 | 221.05 | 83.00 | 2,278.88 | ok |
| xarray-feature | 361.93 | 2.382 [2.364, 2.422] | 213.9 | 326.8 | 1,125.19 | 229.91 | 45.00 | 924.85 | ok |
| xarray-raster | 842.48 | 5.542 [5.501, 5.626] | 310.0 | 343.4 | 1,620.11 | 230.01 | 275.00 | 8,655.63 | ok |
| dask-feature | 509.98 | 3.348 [3.320, 3.395] | 254.0 | 331.4 | 1,257.48 | 229.98 | 45.00 | 924.85 | ok |
| dask-raster | 1,726.79 | 11.332 [11.249, 11.412] | 456.2 | 361.1 | 2,503.90 | 229.95 | 275.00 | 8,655.63 | ok |

## Sharded Zarr v3 · tuned HTTP · [zarr-http-shard](../data/recheck/public/zarr/measured/zarr-http-shard)

AMD EPYC 9V45 96-Core Processor · Tuned HTTP · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

[Workflow 52344909559](https://github.com/FlorentCf/skarve/actions/runs/52344909559) · [Measured build and worker](../data/recheck/public/zarr/receipt.json)

All methods read the same Zarr store of 24 files (8.46 MiB). Converting the source TIFF took 104.00 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 108.72 | — | 8.4 | 30.9 | 148.78 | 19.58 | 8.00 | 69.67 | ok |
| terrio | 85.56 | 0.788 [0.779, 0.797] | 9.3 | 79.5 | 121.64 | 33.88 | 7.00 | 69.67 | ok |
| gdal-feature | 241.15 | 2.216 [2.194, 2.223] | 18.1 | 96.0 | 339.37 | 82.82 | 13.00 | 80.96 | ok |
| gdal-raster | 544.59 | 4.990 [4.841, 5.048] | 81.6 | 171.2 | 656.12 | 82.89 | 65.00 | 8,931.46 | ok |
| exact-feature | 237.08 | 2.185 [2.170, 2.211] | 14.4 | 98.2 | 343.16 | 86.86 | 13.00 | 80.96 | ok |
| exact-raster | 517.24 | 4.765 [4.569, 4.863] | 51.5 | 139.5 | 637.71 | 86.95 | 65.00 | 8,931.46 | ok |
| skarve-xarray | 251.49 | 2.311 [2.255, 2.348] | 171.3 | 256.2 | 1,102.11 | 221.06 | 4.00 | 173.17 | ok |
| skarve-dask | 253.46 | 2.335 [2.295, 2.435] | 173.3 | 257.2 | 1,063.83 | 220.92 | 4.00 | 173.17 | ok |
| xarray-feature | 301.15 | 2.777 [2.729, 2.825] | 199.4 | 320.9 | 1,177.52 | 230.09 | 5.00 | 127.27 | ok |
| xarray-raster | 475.10 | 4.370 [4.329, 4.434] | 392.3 | 497.8 | 1,313.48 | 230.01 | 26.00 | 8,660.83 | ok |
| dask-feature | 282.63 | 2.610 [2.551, 2.639] | 201.9 | 323.7 | 1,155.85 | 229.86 | 4.00 | 173.17 | ok |
| dask-raster | 445.93 | 4.108 [4.025, 4.125] | 293.8 | 364.9 | 1,307.24 | 229.99 | 26.00 | 8,660.83 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 112.08 | — | 13.3 | 33.9 | 158.04 | 19.58 | 17.00 | 703.46 | ok |
| terrio | 131.98 | 1.170 [1.167, 1.182] | 18.2 | 84.7 | 167.54 | 33.88 | 21.00 | 872.11 | ok |
| gdal-feature | 312.62 | 2.788 [2.768, 2.811] | 33.6 | 108.2 | 408.89 | 82.81 | 30.00 | 1,001.96 | ok |
| gdal-raster | 550.86 | 4.892 [4.795, 4.936] | 84.8 | 171.6 | 660.39 | 82.79 | 65.00 | 8,931.46 | ok |
| exact-feature | 308.83 | 2.748 [2.732, 2.890] | 29.1 | 108.2 | 418.76 | 86.95 | 30.00 | 1,001.96 | ok |
| exact-raster | 509.79 | 4.559 [4.468, 4.651] | 56.8 | 141.6 | 622.89 | 86.90 | 65.00 | 8,931.46 | ok |
| skarve-xarray | 338.63 | 3.033 [2.974, 3.074] | 182.1 | 261.3 | 1,066.56 | 221.08 | 8.00 | 2,280.78 | ok |
| skarve-dask | 356.98 | 3.172 [3.091, 3.214] | 199.9 | 263.8 | 1,103.61 | 221.04 | 8.00 | 2,280.78 | ok |
| xarray-feature | 320.51 | 2.868 [2.786, 2.919] | 229.7 | 349.1 | 1,091.64 | 229.96 | 14.00 | 1,237.63 | ok |
| xarray-raster | 471.17 | 4.177 [4.143, 4.408] | 389.3 | 499.2 | 1,260.14 | 230.00 | 26.00 | 8,660.83 | ok |
| dask-feature | 333.63 | 2.977 [2.874, 3.031] | 243.4 | 349.8 | 1,115.95 | 230.04 | 9.00 | 3,150.10 | ok |
| dask-raster | 439.44 | 3.925 [3.823, 4.018] | 285.0 | 366.9 | 1,240.45 | 229.99 | 26.00 | 8,660.83 | ok |

## Sharded Zarr v3 · default HTTP · [zarr-default-shard](../data/recheck/public/zarr/measured/zarr-default-shard)

AMD EPYC 9V45 96-Core Processor · Metered HTTP · [driver](https://github.com/FlorentCf/skarve/commit/58cb5f603f25425b349784958c4b6770c14adb23)

[Workflow 52344909559](https://github.com/FlorentCf/skarve/actions/runs/52344909559) · [Measured build and worker](../data/recheck/public/zarr/receipt.json)

All methods read the same Zarr store of 24 files (8.46 MiB). Converting the source TIFF took 104.00 ms at the median of three builds. Charge this once for every method when starting with the TIFF. No upload is included.

### three · 3 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 107.76 | — | 7.5 | 30.9 | 146.02 | 19.57 | 8.00 | 69.67 | ok |
| terrio | 85.16 | 0.792 [0.787, 0.796] | 8.8 | 79.5 | 120.62 | 33.88 | 7.00 | 69.67 | ok |
| gdal-feature | 238.26 | 2.209 [2.206, 2.212] | 16.2 | 95.9 | 333.16 | 82.71 | 13.00 | 80.96 | ok |
| gdal-raster | 1,376.03 | 12.754 [12.722, 12.812] | 77.8 | 169.0 | 1,485.22 | 82.93 | 65.00 | 8,771.46 | ok |
| exact-feature | 234.90 | 2.179 [2.164, 2.200] | 12.5 | 98.2 | 334.37 | 86.93 | 13.00 | 80.96 | ok |
| exact-raster | 1,343.61 | 12.479 [12.410, 12.502] | 47.1 | 136.3 | 1,458.95 | 86.90 | 65.00 | 8,771.46 | ok |
| skarve-xarray | 240.97 | 2.232 [2.215, 2.322] | 161.0 | 256.0 | 1,000.92 | 221.00 | 4.00 | 173.17 | ok |
| skarve-dask | 244.37 | 2.269 [2.253, 2.369] | 164.4 | 257.9 | 968.48 | 221.06 | 4.00 | 173.17 | ok |
| xarray-feature | 290.98 | 2.706 [2.656, 2.799] | 189.8 | 320.7 | 1,115.13 | 230.02 | 5.00 | 127.27 | ok |
| xarray-raster | 469.92 | 4.353 [4.273, 4.441] | 386.2 | 498.2 | 1,267.86 | 230.00 | 26.00 | 8,660.83 | ok |
| dask-feature | 272.78 | 2.542 [2.501, 2.568] | 192.6 | 323.8 | 1,057.88 | 229.99 | 4.00 | 173.17 | ok |
| dask-raster | 430.73 | 4.012 [3.956, 4.057] | 279.5 | 364.5 | 1,212.72 | 230.04 | 26.00 | 8,660.83 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Sharded Zarr v3 · 1 zone · 1 band · Sum · 20 ms delay

| Setting | ms | vs Direct | CPU ms | Peak MiB | Client ms | Setup MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 112.10 | — | 13.1 | 34.0 | 158.09 | 19.57 | 17.00 | 703.46 | ok |
| terrio | 131.75 | 1.175 [1.171, 1.183] | 18.2 | 84.6 | 167.95 | 33.88 | 21.00 | 872.11 | ok |
| gdal-feature | 560.84 | 4.990 [4.983, 5.013] | 33.6 | 107.0 | 659.26 | 82.79 | 30.00 | 969.96 | ok |
| gdal-raster | 1,382.04 | 12.311 [12.280, 12.355] | 84.1 | 168.7 | 1,494.59 | 82.82 | 65.00 | 8,771.46 | ok |
| exact-feature | 554.45 | 4.941 [4.927, 4.966] | 28.0 | 106.7 | 655.08 | 86.88 | 30.00 | 969.96 | ok |
| exact-raster | 1,354.32 | 12.052 [12.031, 12.090] | 55.9 | 138.0 | 1,468.35 | 87.01 | 65.00 | 8,771.46 | ok |
| skarve-xarray | 340.79 | 3.027 [2.996, 3.138] | 183.8 | 261.4 | 1,096.19 | 220.93 | 8.00 | 2,280.78 | ok |
| skarve-dask | 351.13 | 3.119 [3.099, 3.213] | 194.5 | 263.6 | 1,121.40 | 221.01 | 8.00 | 2,280.78 | ok |
| xarray-feature | 320.81 | 2.850 [2.809, 2.893] | 227.8 | 349.2 | 1,120.31 | 230.05 | 14.00 | 1,237.63 | ok |
| xarray-raster | 468.14 | 4.163 [4.105, 4.189] | 384.7 | 499.0 | 1,258.62 | 230.03 | 26.00 | 8,660.83 | ok |
| dask-feature | 336.79 | 2.984 [2.966, 3.017] | 247.1 | 349.8 | 1,138.94 | 230.05 | 9.00 | 3,150.10 | ok |
| dask-raster | 440.95 | 3.920 [3.891, 4.000] | 285.9 | 367.1 | 1,240.36 | 229.93 | 26.00 | 8,660.83 | ok |

## Live S3 with extra readers · [gha-52375011340-162000700153](https://github.com/FlorentCf/skarve/actions/runs/52375011340/job/162000700153)

Intel(R) Xeon(R) 6975P-C • CPUs [0] · Direct HTTPS · public S3 · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### live_cover · WorldCover, 10 km near Antwerp, anonymous HTTPS · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https

| Setting | ms | vs skarve-https-default | vs skarve-https-tuned | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-https-default | 1,590.24 | — | 0.980 [0.923, 0.996] | 32.0 | 47.6 | ok |
| skarve-https-tuned | 1,606.98 | 1.020 [1.004, 1.083] | — | 32.0 | 47.5 | ok |
| exact-feature | 2,327.34 | 1.468 [1.358, 1.624] | 1.455 [1.327, 1.527] | 228.7 | 212.6 | ok |
| exact-raster | 3,134.39 | 1.903 [1.834, 2.083] | 1.914 [1.792, 2.020] | 302.8 | 294.3 | ok |
| gdal-feature | 2,322.69 | 1.457 [1.361, 1.486] | 1.426 [1.368, 1.449] | 223.3 | 211.0 | ok |
| gdal-raster | 2,713.96 | 1.710 [1.657, 1.895] | 1.680 [1.624, 1.878] | 264.7 | 286.0 | ok |
| terrio | 1,675.45 | 1.009 [0.974, 1.088] | 0.983 [0.963, 1.075] | 85.6 | 135.9 | ok |
| cogzilla | 2,573.48 | 1.624 [1.564, 1.738] | 1.601 [1.531, 1.665] | 806.9 | 664.7 | ok |

### live_dem · Copernicus, 12 km in Belgium, native tile via HTTPS · 1 CPU

Copernicus DEM · native S3 tile · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https

| Setting | ms | vs skarve-https-default | vs skarve-https-tuned | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-https-default | 1,888.34 | — | 0.993 [0.915, 1.009] | 42.2 | 53.7 | ok |
| skarve-https-tuned | 1,990.37 | 1.007 [0.991, 1.092] | — | 42.4 | 53.9 | ok |
| exact-feature | 2,332.47 | 1.219 [1.124, 1.343] | 1.166 [1.082, 1.313] | 73.9 | 126.7 | ok |
| exact-raster | 3,319.13 | 1.776 [1.572, 1.952] | 1.712 [1.572, 1.787] | 202.2 | 219.9 | ok |
| gdal-feature | 2,319.97 | 1.166 [1.155, 1.306] | 1.167 [1.088, 1.250] | 78.7 | 127.6 | ok |
| gdal-raster | 3,323.14 | 1.696 [1.654, 1.870] | 1.674 [1.643, 1.779] | 222.4 | 257.4 | ok |
| terrio | 1,735.81 | 0.923 [0.864, 1.002] | 0.879 [0.862, 0.929] | 57.9 | 112.3 | ok |
| cogzilla | 2,314.09 | 1.240 [1.158, 1.294] | 1.162 [1.146, 1.306] | 105.6 | 296.1 | ok |

## Live S3 with extra readers · [gha-52375011340-162000700544](https://github.com/FlorentCf/skarve/actions/runs/52375011340/job/162000700544)

AMD EPYC 9V45 96-Core Processor • CPUs [0] · Direct HTTPS · public S3 · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### live_cover · WorldCover, 10 km near Antwerp, anonymous HTTPS · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https

| Setting | ms | vs skarve-https-default | vs skarve-https-tuned | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-https-default | 1,400.23 | — | 0.938 [0.900, 1.024] | 32.9 | 47.4 | ok |
| skarve-https-tuned | 1,464.02 | 1.066 [0.976, 1.112] | — | 32.7 | 47.3 | ok |
| exact-feature | 1,931.45 | 1.377 [1.333, 1.454] | 1.277 [1.236, 1.331] | 181.3 | 212.6 | ok |
| exact-raster | 2,459.87 | 1.769 [1.673, 1.820] | 1.644 [1.563, 1.754] | 250.3 | 294.4 | ok |
| gdal-feature | 1,922.81 | 1.388 [1.316, 1.428] | 1.306 [1.236, 1.343] | 191.7 | 211.1 | ok |
| gdal-raster | 2,172.98 | 1.544 [1.475, 1.667] | 1.493 [1.378, 1.566] | 224.1 | 285.9 | ok |
| terrio | 1,439.58 | 1.060 [1.013, 1.100] | 0.990 [0.947, 1.067] | 73.5 | 135.9 | ok |
| cogzilla | 2,009.18 | 1.444 [1.379, 1.502] | 1.367 [1.273, 1.468] | 522.9 | 665.1 | ok |

### live_dem · Copernicus, 12 km in Belgium, native tile via HTTPS · 1 CPU

Copernicus DEM · native S3 tile · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https

| Setting | ms | vs skarve-https-default | vs skarve-https-tuned | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-https-default | 1,499.11 | — | 0.981 [0.901, 1.040] | 42.8 | 53.5 | ok |
| skarve-https-tuned | 1,525.51 | 1.019 [0.961, 1.110] | — | 44.5 | 53.8 | ok |
| exact-feature | 1,825.78 | 1.218 [1.149, 1.279] | 1.181 [1.154, 1.224] | 71.8 | 126.8 | ok |
| exact-raster | 2,670.69 | 1.766 [1.610, 1.918] | 1.731 [1.645, 1.795] | 186.9 | 220.0 | ok |
| gdal-feature | 1,811.30 | 1.233 [1.133, 1.295] | 1.185 [1.148, 1.218] | 74.7 | 127.6 | ok |
| gdal-raster | 2,679.64 | 1.781 [1.677, 1.906] | 1.742 [1.692, 1.821] | 221.4 | 257.4 | ok |
| terrio | 1,441.41 | 0.957 [0.904, 1.060] | 0.952 [0.903, 1.020] | 56.8 | 111.3 | ok |
| cogzilla | 1,810.67 | 1.248 [1.116, 1.351] | 1.203 [1.157, 1.299] | 94.5 | 296.4 | ok |

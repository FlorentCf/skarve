# Environmental data, source versions and large batches

[Report](../COMPETITIVE_RESULTS.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/export/cells.csv) · [Paired records](../data/export/pairs.csv) · [Preprocessing](../data/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Native commands · [native-cli](../data/rc/public/commands/measured/native-cli)

Intel(R) Xeon(R) 6973P-C · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52089007580](https://github.com/FlorentCf/skarve/actions/runs/52089007580) · [Measured build and worker](../data/rc/public/commands/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.80 | — | 9.730 [9.442, 9.945] | 22.7 | 17.1 | 0.04 | ok |
| skarve-skv (P) | 2.34 | 0.103 [0.101, 0.106] | — | 2.3 | 11.0 | 0.04 | ok |
| cpp-feature | 38.42 | 1.713 [1.656, 1.738] | 16.410 [15.969, 17.364] | 38.4 | 66.7 | 0.04 | ok |
| cpp-raster | 84.21 | 3.699 [3.661, 3.733] | 36.143 [35.152, 36.684] | 84.1 | 98.3 | 0.04 | ok |
| cpp-parallel | 84.90 | 3.701 [3.673, 3.789] | 36.044 [35.755, 36.692] | 84.8 | 98.5 | 0.04 | ok |
| cpp-parallel-small | 54.49 | 2.389 [2.339, 2.466] | 23.233 [23.144, 23.634] | 54.4 | 74.5 | 0.04 | ok |
| gdal-feature | 37.59 | 1.660 [1.629, 1.679] | 15.957 [15.865, 16.434] | 37.5 | 66.2 | 0.04 | ok |
| gdal-raster | 104.10 | 4.600 [4.515, 4.640] | 44.682 [43.110, 45.576] | 104.0 | 134.1 | 0.04 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.30 | 8.50 | skarve | 18 | none | -89.98 |
| skarve-skv | 354.30 | 8.50 | gdal-feature | 11 | 11 | 103.71 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.51 | — | 8.212 [7.903, 8.516] | 22.8 | 17.2 | 0.04 | ok |
| skarve-skv (P) | 2.73 | 0.122 [0.117, 0.127] | — | 3.0 | 11.0 | 0.04 | ok |
| cpp-feature | 39.94 | 1.747 [1.703, 1.822] | 14.424 [13.913, 15.142] | 39.8 | 66.6 | 0.04 | ok |
| cpp-raster | 55.16 | 2.471 [2.398, 2.498] | 20.080 [19.544, 20.842] | 108.2 | 101.8 | 0.04 | ok |
| cpp-parallel | 56.47 | 2.511 [2.466, 2.560] | 20.901 [19.875, 21.284] | 113.4 | 101.9 | 0.04 | ok |
| cpp-parallel-small | 45.16 | 2.025 [1.957, 2.089] | 16.708 [15.492, 17.618] | 62.2 | 77.1 | 0.04 | ok |
| gdal-feature | 37.93 | 1.677 [1.659, 1.743] | 13.893 [13.235, 14.443] | 37.8 | 66.1 | 0.04 | ok |
| gdal-raster | 83.77 | 3.743 [3.646, 3.820] | 30.150 [29.523, 32.190] | 197.4 | 137.8 | 0.04 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 12 | 12 | 25.83 |
| skarve-skv | 231.55 | 8.50 | gdal-feature | 7 | 7 | 227.34 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 64.81 | — | 13.152 [12.714, 13.324] | 64.7 | 25.3 | 0.04 | ok |
| skarve-skv (P) | 4.97 | 0.076 [0.075, 0.079] | — | 4.9 | 11.2 | 0.04 | ok |
| cpp-feature | 75.36 | 1.167 [1.143, 1.185] | 15.152 [14.877, 15.700] | 75.3 | 77.9 | 0.04 | ok |
| cpp-raster | 94.22 | 1.467 [1.445, 1.497] | 19.120 [18.701, 19.541] | 94.1 | 100.1 | 0.04 | ok |
| cpp-parallel | 95.50 | 1.482 [1.455, 1.507] | 19.317 [18.915, 19.757] | 95.4 | 105.3 | 0.04 | ok |
| cpp-parallel-small | 79.50 | 1.236 [1.206, 1.249] | 15.988 [15.714, 16.347] | 79.4 | 84.2 | 0.04 | ok |
| gdal-feature | 73.62 | 1.133 [1.115, 1.151] | 14.806 [14.356, 15.273] | 73.5 | 81.3 | 0.04 | ok |
| gdal-raster | 114.36 | 1.757 [1.740, 1.809] | 22.928 [22.617, 23.469] | 114.3 | 134.1 | 0.04 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.30 | 8.50 | skarve | 6 | 7 | 420.31 |
| skarve-skv | 354.30 | 8.50 | gdal-feature | 6 | 6 | 533.06 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.35 | — | 12.100 [11.798, 12.405] | 66.7 | 25.4 | 0.04 | ok |
| skarve-skv (P) | 5.45 | 0.083 [0.081, 0.085] | — | 5.8 | 11.5 | 0.04 | ok |
| cpp-feature | 59.49 | 0.905 [0.879, 0.923] | 10.797 [10.688, 11.091] | 91.2 | 83.7 | 0.04 | ok |
| cpp-raster | 66.71 | 1.015 [0.984, 1.026] | 12.159 [11.876, 12.611] | 119.3 | 103.6 | 0.04 | ok |
| cpp-parallel | 67.88 | 1.024 [1.009, 1.044] | 12.271 [12.051, 12.737] | 124.5 | 102.0 | 0.04 | ok |
| cpp-parallel-small | 60.40 | 0.911 [0.895, 0.924] | 11.023 [10.767, 11.141] | 124.4 | 94.8 | 0.04 | ok |
| gdal-feature | 57.06 | 0.861 [0.836, 0.883] | 10.464 [10.145, 10.617] | 90.5 | 87.3 | 0.04 | ok |
| gdal-raster | 93.51 | 1.407 [1.396, 1.428] | 17.104 [16.627, 17.419] | 208.7 | 137.8 | 0.04 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 4 | 4 | 553.27 |
| skarve-skv | 231.55 | 8.50 | gdal-feature | 5 | 5 | 433.80 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 90.81 | — | 2.627 [2.578, 2.653] | 90.7 | 31.0 | 6.62 | ok |
| skarve-skv (P) | 34.83 | 0.381 [0.377, 0.388] | — | 34.7 | 13.0 | 6.62 | ok |
| cpp-feature | 123.79 | 1.365 [1.346, 1.388] | 3.567 [3.514, 3.654] | 123.7 | 83.4 | 6.24 | ok |
| cpp-raster | 133.62 | 1.473 [1.459, 1.480] | 3.819 [3.800, 3.908] | 133.5 | 100.4 | 6.24 | ok |
| cpp-parallel | 134.16 | 1.472 [1.461, 1.495] | 3.855 [3.837, 3.907] | 134.1 | 100.6 | 6.24 | ok |
| cpp-parallel-small | 132.47 | 1.454 [1.439, 1.479] | 3.804 [3.763, 3.844] | 132.3 | 92.2 | 6.24 | ok |
| gdal-feature | 120.97 | 1.328 [1.317, 1.366] | 3.474 [3.448, 3.548] | 120.9 | 83.0 | 6.24 | ok |
| gdal-raster | 150.36 | 1.654 [1.639, 1.671] | 4.333 [4.286, 4.364] | 150.3 | 135.6 | 6.24 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.30 | 8.50 | skarve | 7 | 7 | 372.70 |
| skarve-skv | 354.30 | 8.50 | gdal-feature | 5 | 5 | 764.27 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 63.75 | — | 2.416 [2.296, 2.571] | 181.8 | 44.6 | 6.62 | ok |
| skarve-skv (P) | 26.50 | 0.414 [0.389, 0.435] | — | 43.5 | 16.7 | 6.62 | ok |
| cpp-feature | 124.57 | 1.978 [1.818, 2.030] | 4.774 [4.451, 4.847] | 124.9 | 81.2 | 6.24 | ok |
| cpp-raster | 104.15 | 1.606 [1.517, 1.707] | 3.930 [3.699, 4.044] | 157.2 | 103.6 | 6.24 | ok |
| cpp-parallel | 106.15 | 1.682 [1.532, 1.709] | 3.972 [3.839, 4.130] | 163.7 | 103.7 | 6.24 | ok |
| cpp-parallel-small | 103.20 | 1.615 [1.519, 1.710] | 3.938 [3.709, 4.093] | 237.8 | 120.9 | 6.24 | ok |
| gdal-feature | 124.03 | 1.962 [1.835, 2.000] | 4.681 [4.473, 4.801] | 124.4 | 81.0 | 6.24 | ok |
| gdal-raster | 130.48 | 2.015 [1.876, 2.157] | 4.906 [4.599, 5.049] | 243.1 | 139.2 | 6.24 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 7 | 7 | 259.14 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 4 | 3 | 776.60 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 96.79 | — | 2.120 [2.099, 2.203] | 96.7 | 31.0 | 68.67 | ok |
| skarve-skv (P) | 44.61 | 0.472 [0.454, 0.476] | — | 44.5 | 12.7 | 68.67 | ok |
| cpp-feature | 204.66 | 2.114 [2.059, 2.223] | 4.482 [4.346, 4.726] | 204.6 | 82.5 | 65.79 | ok |
| cpp-raster | 215.31 | 2.208 [2.157, 2.291] | 4.680 [4.589, 5.051] | 215.2 | 101.7 | 65.79 | ok |
| cpp-parallel | 214.33 | 2.215 [2.172, 2.316] | 4.727 [4.601, 4.880] | 214.2 | 101.9 | 65.79 | ok |
| cpp-parallel-small | 207.45 | 2.244 [2.127, 2.274] | 4.709 [4.615, 4.876] | 207.4 | 93.4 | 65.78 | ok |
| gdal-feature | 204.17 | 2.109 [2.019, 2.163] | 4.448 [4.268, 4.700] | 204.1 | 82.2 | 65.79 | ok |
| gdal-raster | 235.57 | 2.437 [2.362, 2.490] | 5.163 [5.037, 5.315] | 235.5 | 136.2 | 65.79 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.30 | 8.50 | skarve | 7 | 7 | 312.64 |
| skarve-skv | 354.30 | 8.50 | gdal-feature | 3 | 3 | 1,695.82 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 114.11 | — | 5.587 [5.428, 5.842] | 402.8 | 53.6 | 68.67 | ok |
| skarve-skv (P) | 20.34 | 0.179 [0.171, 0.184] | — | 65.9 | 17.8 | 68.67 | ok |
| cpp-feature | 206.12 | 1.817 [1.762, 1.871] | 10.074 [9.852, 10.380] | 206.4 | 84.3 | 65.79 | ok |
| cpp-raster | 179.76 | 1.598 [1.528, 1.634] | 8.900 [8.586, 9.082] | 231.7 | 103.7 | 65.79 | ok |
| cpp-parallel | 179.98 | 1.584 [1.541, 1.620] | 8.905 [8.472, 9.078] | 234.6 | 103.9 | 65.79 | ok |
| cpp-parallel-small | 128.54 | 1.145 [1.082, 1.158] | 6.360 [6.230, 6.446] | 356.9 | 121.2 | 65.78 | ok |
| gdal-feature | 213.96 | 1.894 [1.810, 1.919] | 10.497 [10.131, 10.720] | 212.5 | 83.9 | 65.79 | ok |
| gdal-raster | 209.42 | 1.833 [1.757, 1.891] | 10.345 [10.086, 10.452] | 318.5 | 139.8 | 65.79 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 3 | 3 | 1,000.22 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 3 | 2 | 1,197.23 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.56 | — | 5.916 [5.659, 6.119] | 67.5 | 26.3 | 0.32 | ok |
| skarve-skv (P) | 11.47 | 0.169 [0.163, 0.177] | — | 11.4 | 12.3 | 0.32 | ok |
| cpp-feature | 75.19 | 1.108 [1.083, 1.127] | 6.507 [6.349, 6.683] | 75.1 | 75.6 | 0.30 | ok |
| cpp-raster | 94.77 | 1.426 [1.376, 1.448] | 8.188 [8.058, 8.608] | 94.7 | 99.4 | 0.30 | ok |
| cpp-parallel | 94.56 | 1.412 [1.340, 1.427] | 8.254 [8.075, 8.467] | 94.4 | 99.6 | 0.30 | ok |
| cpp-parallel-small | 80.10 | 1.190 [1.145, 1.217] | 6.853 [6.770, 7.164] | 80.0 | 79.8 | 0.30 | ok |
| gdal-feature | 73.83 | 1.106 [1.094, 1.114] | 6.466 [6.271, 6.692] | 73.7 | 75.5 | 0.30 | ok |
| gdal-raster | 114.59 | 1.719 [1.634, 1.748] | 9.972 [9.883, 10.198] | 114.5 | 134.1 | 0.30 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.30 | 8.50 | skarve | 7 | 7 | 380.76 |
| skarve-skv | 354.30 | 8.50 | gdal-feature | 6 | 6 | 471.04 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.47 | — | 5.694 [5.588, 5.788] | 67.8 | 26.6 | 0.32 | ok |
| skarve-skv (P) | 11.79 | 0.176 [0.173, 0.179] | — | 13.5 | 13.5 | 0.32 | ok |
| cpp-feature | 77.43 | 1.145 [1.139, 1.168] | 6.551 [6.439, 6.798] | 77.5 | 78.1 | 0.30 | ok |
| cpp-raster | 66.70 | 0.990 [0.982, 1.008] | 5.633 [5.541, 5.766] | 117.4 | 102.2 | 0.30 | ok |
| cpp-parallel | 67.20 | 1.003 [0.974, 1.033] | 5.739 [5.636, 5.816] | 121.5 | 102.3 | 0.30 | ok |
| cpp-parallel-small | 58.98 | 0.870 [0.848, 0.896] | 4.927 [4.855, 5.200] | 126.2 | 95.0 | 0.30 | ok |
| gdal-feature | 76.67 | 1.139 [1.121, 1.156] | 6.502 [6.349, 6.815] | 76.8 | 78.2 | 0.30 | ok |
| gdal-raster | 95.14 | 1.410 [1.394, 1.442] | 8.028 [7.922, 8.273] | 206.1 | 137.7 | 0.30 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 5 | 5 | 494.87 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 5 | 5 | 381.13 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.34 | — | 0.952 [0.942, 0.974] | 41.3 | 13.3 | 10.77 | ok |
| skarve-skv (P) | 43.55 | 1.051 [1.027, 1.062] | — | 43.5 | 13.5 | 10.77 | ok |
| cpp-feature | 52.45 | 1.260 [1.204, 1.277] | 1.199 [1.158, 1.222] | 52.4 | 64.4 | 10.13 | ok |
| cpp-raster | 54.47 | 1.278 [1.249, 1.327] | 1.240 [1.193, 1.272] | 54.4 | 68.2 | 10.13 | ok |
| cpp-parallel | 54.78 | 1.305 [1.257, 1.354] | 1.263 [1.205, 1.288] | 54.7 | 68.5 | 10.13 | ok |
| cpp-parallel-small | 54.76 | 1.333 [1.274, 1.346] | 1.259 [1.232, 1.304] | 54.7 | 68.4 | 10.13 | ok |
| gdal-feature | 51.53 | 1.246 [1.201, 1.253] | 1.190 [1.138, 1.209] | 51.4 | 64.1 | 10.13 | ok |
| gdal-raster | 51.42 | 1.228 [1.205, 1.277] | 1.191 [1.142, 1.229] | 51.3 | 66.9 | 10.13 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.23 | 0.12 | skarve | no finite | none | -30.67 |
| skarve-skv | 6.23 | 0.12 | gdal-raster | 1 | 1 | 99.48 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.38 | — | 1.001 [0.958, 1.052] | 53.9 | 15.6 | 10.77 | ok |
| skarve-skv (P) | 24.42 | 0.999 [0.951, 1.044] | — | 51.7 | 15.6 | 10.77 | ok |
| cpp-feature | 52.04 | 2.129 [2.044, 2.204] | 2.162 [2.088, 2.188] | 51.9 | 64.4 | 10.13 | ok |
| cpp-raster | 53.87 | 2.183 [2.101, 2.349] | 2.217 [2.133, 2.256] | 53.8 | 68.1 | 10.13 | ok |
| cpp-parallel | 55.95 | 2.298 [2.244, 2.361] | 2.304 [2.194, 2.334] | 59.5 | 68.5 | 10.13 | ok |
| cpp-parallel-small | 56.67 | 2.270 [2.166, 2.331] | 2.262 [2.213, 2.313] | 60.2 | 68.6 | 10.13 | ok |
| gdal-feature | 50.55 | 2.046 [1.994, 2.128] | 2.067 [2.018, 2.130] | 50.5 | 64.1 | 10.13 | ok |
| gdal-raster | 54.37 | 2.138 [2.101, 2.380] | 2.148 [2.106, 2.318] | 54.3 | 66.8 | 10.13 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.12 | 0.12 | skarve | no finite | none | -6.06 |
| skarve-skv | 6.12 | 0.12 | gdal-feature | 1 | 1 | 334.51 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.90 | — | 1.418 [1.366, 1.447] | 51.8 | 29.8 | 55.80 | ok |
| skarve-skv (P) | 37.01 | 0.705 [0.691, 0.732] | — | 36.9 | 14.1 | 55.80 | ok |
| cpp-feature | 90.63 | 1.755 [1.699, 1.780] | 2.417 [2.408, 2.511] | 90.5 | 86.1 | 54.36 | ok |
| cpp-raster | 112.68 | 2.167 [2.091, 2.240] | 3.018 [2.886, 3.096] | 112.6 | 111.8 | 54.36 | ok |
| cpp-parallel | 112.76 | 2.179 [2.108, 2.199] | 3.052 [2.959, 3.117] | 112.7 | 111.9 | 54.36 | ok |
| cpp-parallel-small | 108.35 | 2.060 [2.008, 2.146] | 2.904 [2.768, 2.981] | 108.2 | 96.1 | 54.36 | ok |
| gdal-feature | 80.97 | 1.547 [1.494, 1.588] | 2.155 [2.126, 2.206] | 80.9 | 85.6 | 54.36 | ok |
| gdal-raster | 118.73 | 2.290 [2.195, 2.365] | 3.183 [3.096, 3.294] | 118.6 | 154.0 | 54.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 120.25 | 2.21 | skarve | 9 | 9 | 72.58 |
| skarve-skv | 120.25 | 2.21 | gdal-feature | 3 | 3 | 446.17 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.85 | — | 1.584 [1.507, 1.620] | 104.2 | 38.9 | 55.80 | ok |
| skarve-skv (P) | 19.54 | 0.631 [0.617, 0.664] | — | 63.9 | 17.8 | 55.80 | ok |
| cpp-feature | 111.15 | 3.616 [3.494, 3.702] | 5.715 [5.566, 5.811] | 112.0 | 84.5 | 54.36 | ok |
| cpp-raster | 90.50 | 2.872 [2.824, 3.036] | 4.596 [4.480, 4.725] | 120.9 | 92.1 | 54.36 | ok |
| cpp-parallel | 93.28 | 3.029 [2.905, 3.098] | 4.790 [4.649, 4.872] | 127.7 | 92.6 | 54.36 | ok |
| cpp-parallel-small | 88.67 | 2.874 [2.776, 2.957] | 4.540 [4.314, 4.679] | 202.3 | 128.5 | 54.36 | ok |
| gdal-feature | 120.30 | 3.852 [3.700, 4.136] | 6.150 [5.915, 6.351] | 118.4 | 84.0 | 54.36 | ok |
| gdal-raster | 96.13 | 3.106 [2.997, 3.254] | 4.883 [4.831, 5.045] | 174.9 | 134.8 | 54.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 72.79 | 2.21 | skarve | 7 | 7 | 74.64 |
| skarve-skv | 72.79 | 2.21 | cpp-parallel-small | 2 | 2 | 828.27 |

## Native commands with polygon output · [features-cli](../data/rc/public/commands/measured/features-cli)

Intel(R) Xeon(R) 6973P-C · Cold process, native GeoJSON · [driver](https://github.com/FlorentCf/skarve/commit/1b1c266c33c35a1ab56f995b8b795c3283555780)

[Workflow 52089007580](https://github.com/FlorentCf/skarve/actions/runs/52089007580) · [Measured build and worker](../data/rc/public/commands/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.70 | — | 9.512 [8.996, 9.988] | 22.6 | 17.1 | 5.08 | ok |
| skarve-skv (P) | 2.39 | 0.105 [0.100, 0.111] | — | 2.3 | 10.9 | 5.08 | ok |
| cpp-feature | 39.34 | 1.730 [1.700, 1.791] | 16.425 [15.736, 17.068] | 39.3 | 67.0 | 5.29 | ok |
| cpp-raster | 84.63 | 3.734 [3.664, 3.779] | 35.458 [34.032, 36.823] | 84.5 | 98.6 | 5.29 | ok |
| cpp-parallel | 85.73 | 3.794 [3.704, 3.865] | 35.791 [34.331, 37.386] | 85.6 | 98.8 | 5.29 | ok |
| cpp-parallel-small | 54.93 | 2.412 [2.331, 2.531] | 22.841 [22.256, 23.828] | 54.7 | 74.8 | 5.29 | ok |
| gdal-feature | 38.28 | 1.696 [1.661, 1.717] | 15.851 [15.519, 16.590] | 38.2 | 66.5 | 5.29 | ok |
| gdal-raster | 106.78 | 4.665 [4.568, 4.773] | 44.175 [42.935, 46.363] | 106.7 | 134.1 | 5.29 | ok |
| terrio-cli | 27.12 | 1.198 [1.167, 1.219] | 11.401 [10.350, 11.786] | 27.0 | 43.3 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.30 | 8.50 | skarve | 18 | none | -90.50 |
| skarve-skv | 354.30 | 8.50 | terrio-cli | 15 | none | -34.33 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.59 | — | 8.168 [7.903, 8.498] | 23.9 | 17.3 | 5.08 | ok |
| skarve-skv (P) | 2.90 | 0.122 [0.118, 0.127] | — | 3.2 | 11.1 | 5.08 | ok |
| cpp-feature | 40.88 | 1.721 [1.701, 1.769] | 14.182 [13.887, 14.827] | 40.8 | 67.0 | 5.29 | ok |
| cpp-raster | 56.86 | 2.418 [2.373, 2.493] | 20.055 [19.133, 21.160] | 111.1 | 102.2 | 5.29 | ok |
| cpp-parallel | 58.68 | 2.489 [2.420, 2.571] | 20.376 [19.498, 21.205] | 116.8 | 102.3 | 5.29 | ok |
| cpp-parallel-small | 48.34 | 2.091 [1.920, 2.151] | 16.734 [15.301, 17.249] | 69.3 | 77.4 | 5.29 | ok |
| gdal-feature | 38.89 | 1.637 [1.620, 1.660] | 13.549 [12.875, 14.087] | 38.8 | 66.5 | 5.29 | ok |
| gdal-raster | 85.46 | 3.665 [3.510, 3.771] | 29.548 [28.910, 31.147] | 201.2 | 137.9 | 5.29 | ok |
| terrio-cli | 29.21 | 1.236 [1.181, 1.310] | 10.017 [9.580, 11.131] | 33.7 | 44.0 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 12 | 12 | 36.20 |
| skarve-skv | 231.55 | 8.50 | terrio-cli | 9 | 9 | 112.17 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 63.94 | — | 12.867 [12.659, 12.956] | 63.8 | 25.4 | 5.08 | ok |
| skarve-skv (P) | 5.00 | 0.078 [0.077, 0.079] | — | 4.9 | 11.3 | 5.08 | ok |
| cpp-feature | 74.60 | 1.166 [1.159, 1.195] | 15.092 [14.862, 15.295] | 74.5 | 78.2 | 5.28 | ok |
| cpp-raster | 93.83 | 1.473 [1.443, 1.489] | 18.861 [18.502, 19.155] | 93.7 | 100.4 | 5.28 | ok |
| cpp-parallel | 95.41 | 1.493 [1.471, 1.529] | 19.201 [18.711, 19.652] | 95.3 | 105.6 | 5.28 | ok |
| cpp-parallel-small | 79.75 | 1.238 [1.217, 1.260] | 15.975 [15.514, 16.268] | 79.5 | 84.5 | 5.28 | ok |
| gdal-feature | 72.97 | 1.148 [1.109, 1.165] | 14.695 [14.352, 15.037] | 72.9 | 81.7 | 5.28 | ok |
| gdal-raster | 113.80 | 1.768 [1.753, 1.797] | 22.740 [22.313, 22.925] | 113.7 | 134.1 | 5.28 | ok |
| terrio-cli | 57.34 | 0.898 [0.881, 0.915] | 11.559 [11.259, 11.807] | 57.2 | 53.1 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.30 | 8.50 | skarve | 7 | 6 | 416.03 |
| skarve-skv | 354.30 | 8.50 | terrio-cli | 7 | 7 | 331.16 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 63.89 | — | 11.739 [11.463, 12.276] | 64.2 | 25.6 | 5.08 | ok |
| skarve-skv (P) | 5.48 | 0.085 [0.081, 0.087] | — | 5.8 | 11.5 | 5.08 | ok |
| cpp-feature | 58.34 | 0.913 [0.891, 0.931] | 10.773 [10.551, 10.929] | 90.1 | 84.0 | 5.28 | ok |
| cpp-raster | 65.64 | 1.016 [0.992, 1.044] | 12.041 [11.788, 12.386] | 116.5 | 103.9 | 5.28 | ok |
| cpp-parallel | 67.33 | 1.032 [1.016, 1.065] | 12.275 [11.780, 12.506] | 122.6 | 102.3 | 5.28 | ok |
| cpp-parallel-small | 59.98 | 0.926 [0.899, 0.948] | 10.895 [10.723, 11.167] | 123.0 | 95.0 | 5.28 | ok |
| gdal-feature | 55.95 | 0.875 [0.847, 0.886] | 10.271 [10.046, 10.451] | 88.7 | 87.6 | 5.28 | ok |
| gdal-raster | 92.92 | 1.426 [1.374, 1.494] | 17.002 [16.344, 17.365] | 205.7 | 137.9 | 5.28 | ok |
| terrio-cli | 47.31 | 0.726 [0.715, 0.750] | 8.707 [8.377, 8.940] | 65.6 | 58.0 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 4 | 4 | 542.02 |
| skarve-skv | 231.55 | 8.50 | terrio-cli | 6 | 6 | 315.43 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 106.87 | — | 2.091 [2.024, 2.252] | 106.8 | 31.9 | 1,290.13 | ok |
| skarve-skv (P) | 50.88 | 0.478 [0.444, 0.494] | — | 50.8 | 13.9 | 1,290.13 | ok |
| cpp-feature | 170.11 | 1.634 [1.590, 1.645] | 3.417 [3.268, 3.488] | 170.0 | 99.7 | 1,315.02 | ok |
| cpp-raster | 178.83 | 1.693 [1.602, 1.718] | 3.528 [3.413, 3.572] | 178.7 | 100.7 | 1,315.02 | ok |
| cpp-parallel | 176.32 | 1.687 [1.620, 1.699] | 3.528 [3.394, 3.598] | 176.2 | 100.9 | 1,315.02 | ok |
| cpp-parallel-small | 175.28 | 1.646 [1.524, 1.669] | 3.442 [3.347, 3.461] | 175.2 | 100.8 | 1,315.02 | ok |
| gdal-feature | 169.81 | 1.576 [1.548, 1.599] | 3.306 [3.191, 3.337] | 169.7 | 98.7 | 1,315.02 | ok |
| gdal-raster | 192.11 | 1.832 [1.746, 1.847] | 3.853 [3.595, 3.873] | 191.6 | 135.9 | 1,315.02 | ok |
| terrio-cli | 146.39 | 1.369 [1.304, 1.392] | 2.857 [2.730, 2.919] | 146.2 | 68.4 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.30 | 8.50 | skarve | 7 | 7 | 379.01 |
| skarve-skv | 354.30 | 8.50 | terrio-cli | 4 | 4 | 874.14 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.93 | — | 2.079 [1.990, 2.167] | 199.7 | 45.6 | 1,290.13 | ok |
| skarve-skv (P) | 34.88 | 0.481 [0.461, 0.502] | — | 63.9 | 17.3 | 1,290.13 | ok |
| cpp-feature | 174.91 | 2.413 [2.336, 2.470] | 4.968 [4.798, 5.273] | 175.3 | 97.1 | 1,315.02 | ok |
| cpp-raster | 149.38 | 2.072 [1.982, 2.119] | 4.250 [4.166, 4.525] | 201.2 | 104.0 | 1,315.02 | ok |
| cpp-parallel | 148.48 | 2.044 [1.958, 2.139] | 4.283 [4.213, 4.327] | 203.5 | 103.9 | 1,315.02 | ok |
| cpp-parallel-small | 148.07 | 2.047 [1.894, 2.158] | 4.224 [3.963, 4.328] | 279.4 | 120.8 | 1,315.02 | ok |
| gdal-feature | 169.85 | 2.352 [2.268, 2.435] | 4.888 [4.680, 5.025] | 170.2 | 96.3 | 1,315.02 | ok |
| gdal-raster | 171.47 | 2.351 [2.278, 2.456] | 4.868 [4.719, 5.019] | 282.6 | 139.6 | 1,315.02 | ok |
| terrio-cli | 172.15 | 2.356 [2.288, 2.478] | 4.855 [4.689, 5.236] | 423.3 | 80.6 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 7 | 7 | 261.01 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 3 | 3 | 1,223.22 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 102.89 | — | 1.930 [1.896, 1.971] | 102.8 | 31.6 | 816.91 | ok |
| skarve-skv (P) | 52.64 | 0.518 [0.507, 0.527] | — | 52.5 | 13.3 | 816.91 | ok |
| cpp-feature | 226.45 | 2.187 [2.156, 2.250] | 4.256 [4.147, 4.319] | 226.3 | 96.0 | 828.76 | ok |
| cpp-raster | 234.44 | 2.289 [2.255, 2.375] | 4.417 [4.391, 4.479] | 234.3 | 102.0 | 828.76 | ok |
| cpp-parallel | 233.76 | 2.286 [2.267, 2.313] | 4.432 [4.266, 4.587] | 233.4 | 102.2 | 828.76 | ok |
| cpp-parallel-small | 233.30 | 2.289 [2.228, 2.359] | 4.432 [4.385, 4.593] | 233.2 | 97.7 | 828.76 | ok |
| gdal-feature | 227.66 | 2.201 [2.166, 2.289] | 4.273 [4.172, 4.374] | 227.5 | 95.2 | 828.76 | ok |
| gdal-raster | 253.72 | 2.466 [2.411, 2.553] | 4.801 [4.706, 4.887] | 253.6 | 136.2 | 828.76 | ok |
| terrio-cli | 151.78 | 1.486 [1.465, 1.515] | 2.881 [2.811, 2.914] | 151.6 | 79.2 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.30 | 8.50 | skarve | 8 | 8 | 291.90 |
| skarve-skv | 354.30 | 8.50 | terrio-cli | 4 | 4 | 945.58 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 122.70 | — | 4.794 [4.644, 4.938] | 429.1 | 53.9 | 816.91 | ok |
| skarve-skv (P) | 25.78 | 0.209 [0.203, 0.215] | — | 78.4 | 18.1 | 816.91 | ok |
| cpp-feature | 246.07 | 2.006 [1.938, 2.035] | 9.543 [9.250, 9.901] | 246.8 | 97.7 | 828.76 | ok |
| cpp-raster | 212.22 | 1.756 [1.683, 1.794] | 8.382 [7.974, 8.704] | 267.2 | 104.0 | 828.76 | ok |
| cpp-parallel | 212.42 | 1.767 [1.699, 1.790] | 8.391 [8.176, 8.588] | 267.9 | 104.2 | 828.76 | ok |
| cpp-parallel-small | 160.39 | 1.299 [1.254, 1.358] | 6.223 [6.052, 6.399] | 399.5 | 120.2 | 828.76 | ok |
| gdal-feature | 249.22 | 2.054 [1.930, 2.108] | 9.725 [9.366, 10.217] | 247.5 | 97.0 | 828.76 | ok |
| gdal-raster | 239.28 | 1.955 [1.879, 2.002] | 9.330 [8.849, 9.423] | 353.7 | 139.8 | 828.76 | ok |
| terrio-cli | 229.71 | 1.875 [1.743, 1.962] | 8.976 [8.596, 9.313] | 605.7 | 91.2 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 3 | 3 | 1,031.10 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 2 | 2 | 1,528.48 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.00 | — | 4.503 [4.460, 4.560] | 71.9 | 26.6 | 324.91 | ok |
| skarve-skv (P) | 16.03 | 0.222 [0.219, 0.224] | — | 15.9 | 12.7 | 324.91 | ok |
| cpp-feature | 89.39 | 1.235 [1.224, 1.255] | 5.604 [5.532, 5.652] | 89.3 | 79.1 | 331.28 | ok |
| cpp-raster | 108.52 | 1.503 [1.443, 1.560] | 6.847 [6.665, 6.960] | 108.4 | 99.8 | 331.28 | ok |
| cpp-parallel | 109.81 | 1.512 [1.488, 1.523] | 6.786 [6.694, 7.002] | 109.7 | 99.9 | 331.28 | ok |
| cpp-parallel-small | 92.32 | 1.277 [1.259, 1.293] | 5.760 [5.666, 5.822] | 92.2 | 80.1 | 331.28 | ok |
| gdal-feature | 88.51 | 1.221 [1.192, 1.256] | 5.528 [5.478, 5.552] | 88.4 | 79.0 | 331.27 | ok |
| gdal-raster | 130.36 | 1.785 [1.767, 1.813] | 8.041 [7.987, 8.269] | 130.3 | 134.1 | 331.27 | ok |
| terrio-cli | 103.34 | 1.433 [1.384, 1.465] | 6.451 [6.380, 6.563] | 103.2 | 56.5 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.30 | 8.50 | skarve | 7 | 7 | 384.87 |
| skarve-skv | 354.30 | 8.50 | gdal-feature | 5 | 5 | 596.11 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 75.28 | — | 4.625 [4.454, 4.755] | 75.7 | 26.7 | 324.91 | ok |
| skarve-skv (P) | 16.49 | 0.216 [0.210, 0.225] | — | 19.2 | 13.8 | 324.91 | ok |
| cpp-feature | 97.57 | 1.292 [1.241, 1.371] | 5.899 [5.641, 6.336] | 97.6 | 79.2 | 331.28 | ok |
| cpp-raster | 83.92 | 1.121 [1.086, 1.143] | 5.153 [4.975, 5.367] | 137.2 | 102.6 | 331.28 | ok |
| cpp-parallel | 85.65 | 1.134 [1.113, 1.159] | 5.203 [5.049, 5.366] | 143.8 | 102.4 | 331.28 | ok |
| cpp-parallel-small | 76.52 | 1.010 [0.951, 1.067] | 4.723 [4.431, 4.906] | 147.1 | 95.3 | 331.28 | ok |
| gdal-feature | 94.72 | 1.247 [1.227, 1.282] | 5.734 [5.588, 5.913] | 94.9 | 79.4 | 331.27 | ok |
| gdal-raster | 112.23 | 1.504 [1.409, 1.528] | 6.781 [6.678, 7.126] | 225.2 | 137.8 | 331.27 | ok |
| terrio-cli | 109.69 | 1.436 [1.408, 1.530] | 6.716 [6.495, 6.939] | 186.6 | 62.0 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 4 | 4 | 537.16 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 4 | 4 | 552.34 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 104.57 | — | 0.992 [0.955, 1.026] | 104.4 | 16.3 | 5,182.06 | ok |
| skarve-skv (P) | 103.94 | 1.008 [0.974, 1.047] | — | 103.8 | 16.4 | 5,182.06 | ok |
| cpp-feature | 222.40 | 2.115 [2.041, 2.165] | 2.098 [2.020, 2.156] | 222.3 | 126.9 | 5,332.48 | ok |
| cpp-raster | 217.97 | 2.081 [2.045, 2.159] | 2.056 [1.994, 2.174] | 217.8 | 130.4 | 5,332.48 | ok |
| cpp-parallel | 223.99 | 2.138 [2.016, 2.183] | 2.076 [2.046, 2.165] | 223.8 | 130.5 | 5,332.48 | ok |
| cpp-parallel-small | 223.54 | 2.122 [2.014, 2.207] | 2.117 [2.055, 2.177] | 223.4 | 130.6 | 5,332.48 | ok |
| gdal-feature | 211.58 | 2.043 [1.961, 2.122] | 2.029 [1.930, 2.129] | 211.5 | 124.5 | 5,332.48 | ok |
| gdal-raster | 209.46 | 2.009 [1.988, 2.078] | 1.994 [1.902, 2.043] | 209.4 | 127.6 | 5,332.48 | ok |
| terrio-cli | 264.39 | 2.482 [2.469, 2.578] | 2.466 [2.426, 2.544] | 264.2 | 61.6 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.23 | 0.12 | skarve | 10 | 6 | -21.00 |
| skarve-skv | 6.23 | 0.12 | gdal-raster | 1 | 1 | 1,358.88 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.90 | — | 1.005 [0.946, 1.039] | 137.5 | 18.7 | 5,182.06 | ok |
| skarve-skv (P) | 55.24 | 0.995 [0.963, 1.057] | — | 136.9 | 18.8 | 5,182.06 | ok |
| cpp-feature | 222.82 | 4.017 [3.892, 4.096] | 4.017 [3.767, 4.115] | 222.6 | 126.9 | 5,332.48 | ok |
| cpp-raster | 219.94 | 3.910 [3.870, 4.012] | 3.949 [3.698, 4.015] | 219.8 | 130.4 | 5,332.48 | ok |
| cpp-parallel | 225.91 | 4.057 [3.876, 4.198] | 4.076 [3.707, 4.191] | 229.5 | 130.7 | 5,332.48 | ok |
| cpp-parallel-small | 226.91 | 4.061 [3.971, 4.134] | 4.068 [3.858, 4.125] | 230.6 | 130.7 | 5,332.48 | ok |
| gdal-feature | 215.08 | 3.836 [3.729, 3.962] | 3.871 [3.650, 4.030] | 214.9 | 124.5 | 5,332.48 | ok |
| gdal-raster | 210.67 | 3.780 [3.729, 3.845] | 3.803 [3.592, 3.905] | 210.5 | 127.5 | 5,332.48 | ok |
| terrio-cli | 355.66 | 6.298 [6.162, 6.585] | 6.422 [5.881, 6.541] | 932.3 | 66.0 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.12 | 0.12 | skarve | 10 | none | -10.01 |
| skarve-skv | 6.12 | 0.12 | gdal-raster | 1 | 1 | 2,019.24 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 64.19 | — | 1.309 [1.270, 1.326] | 64.1 | 30.4 | 1,266.65 | ok |
| skarve-skv (P) | 48.78 | 0.764 [0.754, 0.787] | — | 48.7 | 14.7 | 1,266.65 | ok |
| cpp-feature | 128.37 | 1.985 [1.942, 2.040] | 2.607 [2.522, 2.668] | 128.2 | 109.3 | 1,264.43 | ok |
| cpp-raster | 144.34 | 2.269 [2.202, 2.319] | 2.950 [2.827, 3.012] | 144.2 | 112.1 | 1,264.43 | ok |
| cpp-parallel | 149.55 | 2.321 [2.262, 2.340] | 3.015 [2.852, 3.107] | 149.4 | 112.5 | 1,264.43 | ok |
| cpp-parallel-small | 137.95 | 2.178 [2.074, 2.196] | 2.827 [2.766, 2.837] | 137.8 | 112.3 | 1,264.43 | ok |
| gdal-feature | 112.01 | 1.734 [1.670, 1.805] | 2.310 [2.124, 2.394] | 111.9 | 108.4 | 1,264.43 | ok |
| gdal-raster | 154.89 | 2.383 [2.308, 2.466] | 3.106 [2.980, 3.230] | 154.8 | 156.9 | 1,264.43 | ok |
| terrio-cli | 213.88 | 3.353 [3.188, 3.550] | 4.390 [4.290, 4.571] | 213.7 | 94.0 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 120.25 | 2.21 | skarve | 8 | 8 | 78.28 |
| skarve-skv | 120.25 | 2.21 | gdal-feature | 2 | 2 | 704.90 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.16 | — | 1.440 [1.405, 1.496] | 122.3 | 39.5 | 1,266.65 | ok |
| skarve-skv (P) | 26.23 | 0.695 [0.668, 0.712] | — | 81.5 | 18.4 | 1,266.65 | ok |
| cpp-feature | 155.73 | 4.087 [3.878, 4.175] | 5.867 [5.662, 6.185] | 156.5 | 107.7 | 1,264.43 | ok |
| cpp-raster | 129.96 | 3.362 [3.223, 3.577] | 4.949 [4.703, 5.147] | 160.5 | 94.2 | 1,264.43 | ok |
| cpp-parallel | 132.59 | 3.449 [3.354, 3.574] | 5.147 [4.758, 5.226] | 166.9 | 94.9 | 1,264.43 | ok |
| cpp-parallel-small | 129.49 | 3.458 [3.261, 3.564] | 4.951 [4.755, 5.098] | 241.9 | 141.3 | 1,264.43 | ok |
| gdal-feature | 161.76 | 4.266 [4.083, 4.438] | 6.108 [5.978, 6.470] | 159.6 | 106.7 | 1,264.43 | ok |
| gdal-raster | 132.45 | 3.493 [3.431, 3.569] | 5.092 [4.914, 5.203] | 210.0 | 137.7 | 1,264.43 | ok |
| terrio-cli | 336.67 | 8.826 [8.627, 9.178] | 12.686 [12.403, 12.905] | 940.8 | 101.3 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 72.79 | 2.21 | skarve | 7 | 7 | 81.26 |
| skarve-skv | 72.79 | 2.21 | cpp-parallel-small | 1 | 1 | 1,283.21 |

## New native GeoJSON commands with verified input pages · cold file cache · [page-cold-63efb72](../data/rc/public/commands/measured/page-cold-63efb72)

Intel(R) Xeon(R) 6973P-C · Cold process, native GeoJSON · [driver](https://github.com/FlorentCf/skarve/commit/37b32e9cbe48d5bb529e7339e1d413962b4943ac)

[Workflow 52089007580](https://github.com/FlorentCf/skarve/actions/runs/52089007580) · [Measured build and worker](../data/rc/public/commands/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.90 | — | 6.725 [6.188, 7.209] | 24.0 | 17.3 | 5.08 | ok |
| skarve-skv (P) | 4.26 | 0.149 [0.139, 0.162] | — | 3.2 | 11.2 | 5.08 | ok |
| cpp-feature | 44.97 | 1.550 [1.521, 1.609] | 10.117 [9.535, 11.172] | 40.2 | 67.0 | 5.29 | ok |
| cpp-raster | 74.01 | 2.583 [2.488, 2.628] | 17.276 [16.085, 18.317] | 101.6 | 97.7 | 5.29 | ok |
| cpp-parallel | 74.47 | 2.564 [2.528, 2.658] | 17.471 [15.864, 18.773] | 105.4 | 97.9 | 5.29 | ok |
| cpp-parallel-small | 57.42 | 2.005 [1.956, 2.043] | 13.434 [12.600, 14.372] | 63.8 | 77.5 | 5.29 | ok |
| gdal-feature | 42.83 | 1.495 [1.464, 1.541] | 9.848 [9.389, 10.779] | 38.2 | 66.5 | 5.29 | ok |
| gdal-raster | 103.12 | 3.607 [3.447, 3.683] | 24.564 [22.404, 25.930] | 192.0 | 137.8 | 5.29 | ok |
| terrio-cli | 32.36 | 1.127 [1.082, 1.146] | 7.674 [6.964, 8.236] | 32.7 | 44.1 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 10 | 10 | 86.18 |
| skarve-skv | 231.55 | 8.50 | terrio-cli | 9 | 9 | 133.82 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 80.49 | — | 9.446 [9.238, 9.807] | 67.7 | 25.7 | 5.08 | ok |
| skarve-skv (P) | 8.53 | 0.106 [0.102, 0.108] | — | 6.0 | 11.5 | 5.08 | ok |
| cpp-feature | 74.26 | 0.926 [0.907, 0.938] | 8.737 [8.593, 9.129] | 88.8 | 84.0 | 5.28 | ok |
| cpp-raster | 82.39 | 1.026 [0.990, 1.050] | 9.877 [9.478, 10.045] | 107.8 | 100.2 | 5.28 | ok |
| cpp-parallel | 84.30 | 1.053 [1.033, 1.074] | 9.915 [9.770, 10.208] | 116.0 | 97.9 | 5.28 | ok |
| cpp-parallel-small | 75.14 | 0.943 [0.898, 0.961] | 8.866 [8.660, 9.308] | 124.2 | 95.0 | 5.28 | ok |
| gdal-feature | 72.38 | 0.897 [0.873, 0.928] | 8.560 [8.316, 8.886] | 90.0 | 87.5 | 5.28 | ok |
| gdal-raster | 110.93 | 1.382 [1.367, 1.412] | 13.079 [12.881, 13.380] | 203.5 | 137.8 | 5.28 | ok |
| terrio-cli | 59.79 | 0.742 [0.726, 0.768] | 7.144 [6.862, 7.434] | 66.1 | 58.0 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 4 | 4 | 719.34 |
| skarve-skv | 231.55 | 8.50 | terrio-cli | 5 | 5 | 443.18 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.70 | — | 1.757 [1.705, 1.776] | 198.7 | 45.8 | 1,290.13 | ok |
| skarve-skv (P) | 48.15 | 0.569 [0.563, 0.586] | — | 66.1 | 17.3 | 1,290.13 | ok |
| cpp-feature | 192.49 | 2.276 [2.184, 2.334] | 4.003 [3.845, 4.050] | 178.0 | 96.9 | 1,315.02 | ok |
| cpp-raster | 168.23 | 2.002 [1.936, 2.065] | 3.467 [3.403, 3.628] | 195.4 | 99.6 | 1,315.02 | ok |
| cpp-parallel | 169.89 | 2.006 [1.958, 2.056] | 3.492 [3.429, 3.573] | 200.4 | 99.7 | 1,315.02 | ok |
| cpp-parallel-small | 163.47 | 1.922 [1.878, 2.017] | 3.366 [3.252, 3.538] | 283.8 | 120.7 | 1,315.02 | ok |
| gdal-feature | 189.85 | 2.240 [2.182, 2.333] | 3.905 [3.852, 3.952] | 175.6 | 96.1 | 1,315.02 | ok |
| gdal-raster | 194.89 | 2.291 [2.238, 2.385] | 4.022 [3.944, 4.158] | 282.4 | 139.5 | 1,315.02 | ok |
| terrio-cli | 188.43 | 2.225 [2.151, 2.334] | 3.890 [3.780, 4.040] | 423.0 | 80.4 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 7 | 7 | 239.15 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 3 | 2 | 1,278.02 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 127.40 | — | 3.494 [3.361, 3.643] | 431.1 | 53.9 | 816.91 | ok |
| skarve-skv (P) | 36.74 | 0.286 [0.275, 0.298] | — | 79.6 | 18.2 | 816.91 | ok |
| cpp-feature | 255.26 | 2.027 [1.913, 2.049] | 7.035 [6.788, 7.158] | 240.6 | 97.7 | 828.76 | ok |
| cpp-raster | 231.34 | 1.796 [1.751, 1.869] | 6.334 [6.055, 6.552] | 261.0 | 99.6 | 828.76 | ok |
| cpp-parallel | 231.88 | 1.810 [1.778, 1.863] | 6.292 [6.039, 6.546] | 264.0 | 99.8 | 828.76 | ok |
| cpp-parallel-small | 170.48 | 1.323 [1.285, 1.367] | 4.666 [4.507, 4.823] | 395.1 | 120.4 | 828.76 | ok |
| gdal-feature | 265.39 | 2.073 [2.008, 2.216] | 7.195 [7.080, 7.641] | 249.7 | 96.9 | 828.76 | ok |
| gdal-raster | 253.84 | 2.007 [1.975, 2.053] | 6.913 [6.716, 7.375] | 342.3 | 139.9 | 828.76 | ok |
| terrio-cli | 220.71 | 1.739 [1.649, 1.795] | 6.011 [5.778, 6.178] | 544.5 | 89.6 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 3 | 3 | 956.75 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 2 | 2 | 1,508.95 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.10 | — | 4.348 [4.257, 4.455] | 76.7 | 26.7 | 324.91 | ok |
| skarve-skv (P) | 20.23 | 0.230 [0.224, 0.235] | — | 19.3 | 14.0 | 324.91 | ok |
| cpp-feature | 110.63 | 1.241 [1.192, 1.268] | 5.332 [5.287, 5.504] | 97.2 | 79.2 | 331.28 | ok |
| cpp-raster | 98.94 | 1.098 [1.089, 1.133] | 4.859 [4.708, 5.004] | 126.3 | 98.2 | 331.28 | ok |
| cpp-parallel | 99.94 | 1.125 [1.085, 1.142] | 4.922 [4.767, 4.995] | 130.3 | 98.2 | 331.28 | ok |
| cpp-parallel-small | 91.31 | 1.010 [0.979, 1.032] | 4.454 [4.320, 4.530] | 146.5 | 95.3 | 331.28 | ok |
| gdal-feature | 109.25 | 1.214 [1.200, 1.242] | 5.343 [5.266, 5.425] | 95.0 | 79.3 | 331.27 | ok |
| gdal-raster | 128.80 | 1.435 [1.403, 1.475] | 6.315 [6.109, 6.551] | 218.2 | 137.8 | 331.27 | ok |
| terrio-cli | 120.03 | 1.351 [1.328, 1.365] | 5.900 [5.729, 5.946] | 183.9 | 62.0 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 4 | 4 | 663.34 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 4 | 4 | 670.89 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.64 | — | 0.986 [0.962, 1.010] | 134.6 | 18.5 | 5,182.06 | ok |
| skarve-skv (P) | 57.24 | 1.014 [0.990, 1.040] | — | 136.2 | 18.7 | 5,182.06 | ok |
| cpp-feature | 222.54 | 3.991 [3.908, 4.097] | 3.949 [3.795, 4.139] | 220.6 | 126.7 | 5,332.48 | ok |
| cpp-raster | 219.52 | 3.887 [3.805, 4.022] | 3.863 [3.771, 3.926] | 217.5 | 130.4 | 5,332.48 | ok |
| cpp-parallel | 223.38 | 3.972 [3.873, 4.074] | 3.890 [3.861, 4.056] | 225.0 | 130.7 | 5,332.48 | ok |
| cpp-parallel-small | 223.18 | 3.957 [3.872, 4.081] | 3.926 [3.800, 4.052] | 224.5 | 130.6 | 5,332.48 | ok |
| gdal-feature | 213.00 | 3.835 [3.755, 4.031] | 3.725 [3.624, 4.124] | 210.9 | 124.5 | 5,332.48 | ok |
| gdal-raster | 210.86 | 3.789 [3.709, 3.863] | 3.789 [3.613, 3.875] | 206.9 | 127.5 | 5,332.48 | ok |
| terrio-cli | 344.33 | 6.190 [6.058, 6.357] | 6.086 [5.924, 6.404] | 892.7 | 67.4 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.12 | 0.12 | skarve | no finite | none | -15.30 |
| skarve-skv | 6.12 | 0.12 | gdal-raster | 1 | 1 | 2,022.06 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.20 | — | 1.396 [1.353, 1.442] | 124.9 | 39.6 | 1,266.65 | ok |
| skarve-skv (P) | 29.51 | 0.716 [0.694, 0.739] | — | 77.9 | 18.4 | 1,266.65 | ok |
| cpp-feature | 156.78 | 3.791 [3.531, 3.993] | 5.214 [4.957, 5.465] | 153.9 | 107.7 | 1,264.43 | ok |
| cpp-raster | 129.51 | 3.156 [3.098, 3.287] | 4.390 [4.128, 4.496] | 157.5 | 94.3 | 1,264.43 | ok |
| cpp-parallel | 131.14 | 3.175 [3.081, 3.358] | 4.432 [4.205, 4.577] | 162.0 | 94.8 | 1,264.43 | ok |
| cpp-parallel-small | 127.91 | 3.091 [3.040, 3.226] | 4.349 [4.057, 4.504] | 237.6 | 141.6 | 1,264.43 | ok |
| gdal-feature | 162.45 | 3.944 [3.791, 4.046] | 5.542 [5.044, 5.615] | 156.9 | 106.8 | 1,264.43 | ok |
| gdal-raster | 133.33 | 3.243 [3.146, 3.347] | 4.471 [4.344, 4.595] | 208.1 | 137.8 | 1,264.43 | ok |
| terrio-cli | 334.74 | 8.261 [7.514, 8.698] | 11.154 [10.634, 12.166] | 935.7 | 99.7 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 72.79 | 2.21 | skarve | 7 | 7 | 73.65 |
| skarve-skv | 72.79 | 2.21 | cpp-parallel-small | 1 | 1 | 1,208.41 |

## New native GeoJSON commands with verified input pages · warm file cache · [page-warm-63efb72](../data/rc/public/commands/measured/page-warm-63efb72)

Intel(R) Xeon(R) 6973P-C · Cold process, native GeoJSON · [driver](https://github.com/FlorentCf/skarve/commit/37b32e9cbe48d5bb529e7339e1d413962b4943ac)

[Workflow 52089007580](https://github.com/FlorentCf/skarve/actions/runs/52089007580) · [Measured build and worker](../data/rc/public/commands/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.82 | — | 7.932 [7.620, 8.271] | 23.1 | 17.4 | 5.08 | ok |
| skarve-skv (P) | 2.90 | 0.126 [0.121, 0.131] | — | 3.2 | 11.3 | 5.08 | ok |
| cpp-feature | 39.81 | 1.743 [1.719, 1.769] | 13.918 [13.280, 14.422] | 39.7 | 67.0 | 5.29 | ok |
| cpp-raster | 56.93 | 2.489 [2.374, 2.540] | 19.304 [18.414, 20.552] | 109.5 | 102.1 | 5.29 | ok |
| cpp-parallel | 57.16 | 2.514 [2.436, 2.540] | 19.685 [18.949, 20.555] | 112.8 | 102.3 | 5.29 | ok |
| cpp-parallel-small | 46.14 | 2.022 [1.930, 2.156] | 16.428 [14.559, 17.229] | 63.3 | 77.6 | 5.29 | ok |
| gdal-feature | 38.60 | 1.687 [1.610, 1.722] | 13.121 [12.616, 13.952] | 38.5 | 66.5 | 5.29 | ok |
| gdal-raster | 85.81 | 3.745 [3.597, 3.831] | 29.304 [27.953, 31.523] | 199.4 | 137.8 | 5.29 | ok |
| terrio-cli | 28.10 | 1.217 [1.193, 1.262] | 9.786 [9.293, 10.212] | 33.3 | 44.0 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 12 | 12 | 30.22 |
| skarve-skv | 231.55 | 8.50 | terrio-cli | 10 | 10 | 100.68 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.34 | — | 12.347 [11.773, 12.993] | 66.7 | 25.6 | 5.08 | ok |
| skarve-skv (P) | 5.34 | 0.081 [0.077, 0.085] | — | 5.7 | 11.5 | 5.08 | ok |
| cpp-feature | 59.14 | 0.898 [0.864, 0.921] | 11.066 [10.723, 11.315] | 89.9 | 84.0 | 5.28 | ok |
| cpp-raster | 66.96 | 1.019 [0.970, 1.050] | 12.581 [11.960, 13.104] | 117.0 | 103.9 | 5.28 | ok |
| cpp-parallel | 68.16 | 1.010 [0.995, 1.042] | 12.536 [12.264, 12.944] | 123.6 | 102.3 | 5.28 | ok |
| cpp-parallel-small | 59.48 | 0.892 [0.882, 0.927] | 11.227 [10.839, 11.376] | 123.6 | 95.1 | 5.28 | ok |
| gdal-feature | 57.54 | 0.866 [0.851, 0.894] | 10.709 [10.446, 11.232] | 89.8 | 87.5 | 5.28 | ok |
| gdal-raster | 95.86 | 1.431 [1.416, 1.453] | 17.609 [17.195, 18.600] | 213.2 | 137.8 | 5.28 | ok |
| terrio-cli | 47.66 | 0.718 [0.685, 0.754] | 8.715 [8.615, 9.199] | 66.1 | 58.0 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 4 | 4 | 559.97 |
| skarve-skv | 231.55 | 8.50 | terrio-cli | 6 | 6 | 316.91 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.95 | — | 2.053 [1.933, 2.154] | 201.7 | 45.2 | 1,290.13 | ok |
| skarve-skv (P) | 35.71 | 0.487 [0.464, 0.517] | — | 65.3 | 17.2 | 1,290.13 | ok |
| cpp-feature | 178.42 | 2.459 [2.399, 2.506] | 4.977 [4.773, 5.134] | 178.6 | 97.0 | 1,315.02 | ok |
| cpp-raster | 153.22 | 2.100 [2.009, 2.181] | 4.256 [4.154, 4.369] | 205.9 | 104.0 | 1,315.02 | ok |
| cpp-parallel | 154.52 | 2.145 [2.069, 2.191] | 4.297 [4.187, 4.449] | 210.3 | 104.1 | 1,315.02 | ok |
| cpp-parallel-small | 151.64 | 2.081 [1.987, 2.206] | 4.264 [4.080, 4.416] | 287.5 | 120.8 | 1,315.02 | ok |
| gdal-feature | 172.87 | 2.397 [2.278, 2.430] | 4.860 [4.678, 4.958] | 173.2 | 96.1 | 1,315.02 | ok |
| gdal-raster | 173.10 | 2.367 [2.292, 2.476] | 4.863 [4.705, 5.035] | 285.1 | 139.5 | 1,315.02 | ok |
| terrio-cli | 169.26 | 2.319 [2.197, 2.457] | 4.761 [4.630, 4.908] | 412.8 | 75.1 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 7 | 7 | 252.28 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 2 | 2 | 1,279.04 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 125.46 | — | 4.927 [4.661, 5.077] | 439.2 | 53.8 | 816.91 | ok |
| skarve-skv (P) | 25.60 | 0.203 [0.197, 0.215] | — | 79.2 | 18.2 | 816.91 | ok |
| cpp-feature | 236.84 | 1.946 [1.821, 2.009] | 9.342 [8.964, 9.900] | 236.9 | 97.7 | 828.76 | ok |
| cpp-raster | 215.51 | 1.711 [1.656, 1.817] | 8.410 [7.996, 8.701] | 268.9 | 103.9 | 828.76 | ok |
| cpp-parallel | 214.09 | 1.765 [1.642, 1.797] | 8.458 [8.096, 8.699] | 269.8 | 104.3 | 828.76 | ok |
| cpp-parallel-small | 159.89 | 1.284 [1.244, 1.312] | 6.262 [5.777, 6.651] | 398.2 | 120.5 | 828.76 | ok |
| gdal-feature | 247.99 | 2.004 [1.925, 2.142] | 9.885 [9.207, 10.367] | 247.9 | 97.0 | 828.76 | ok |
| gdal-raster | 238.70 | 1.935 [1.860, 1.994] | 9.392 [9.113, 9.692] | 354.3 | 139.8 | 828.76 | ok |
| terrio-cli | 201.78 | 1.613 [1.564, 1.678] | 7.898 [7.354, 8.385] | 530.2 | 91.0 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 3 | 3 | 1,047.45 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 2 | 2 | 1,504.10 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.34 | — | 4.777 [4.489, 4.884] | 74.6 | 26.8 | 324.91 | ok |
| skarve-skv (P) | 15.59 | 0.209 [0.205, 0.223] | — | 18.2 | 13.9 | 324.91 | ok |
| cpp-feature | 94.07 | 1.276 [1.250, 1.302] | 5.974 [5.853, 6.149] | 94.1 | 79.3 | 331.28 | ok |
| cpp-raster | 82.65 | 1.132 [1.075, 1.160] | 5.292 [5.036, 5.455] | 135.7 | 102.6 | 331.28 | ok |
| cpp-parallel | 81.19 | 1.107 [1.089, 1.129] | 5.209 [5.107, 5.401] | 136.8 | 102.5 | 331.28 | ok |
| cpp-parallel-small | 74.12 | 1.006 [0.984, 1.043] | 4.726 [4.601, 4.822] | 143.5 | 95.3 | 331.28 | ok |
| gdal-feature | 92.91 | 1.249 [1.214, 1.294] | 5.837 [5.774, 6.152] | 93.0 | 79.4 | 331.27 | ok |
| gdal-raster | 110.14 | 1.495 [1.448, 1.529] | 7.071 [6.817, 7.184] | 223.7 | 137.7 | 331.27 | ok |
| terrio-cli | 108.86 | 1.460 [1.431, 1.507] | 6.984 [6.639, 7.070] | 184.6 | 62.0 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 231.55 | 8.50 | skarve | 4 | 4 | 528.77 |
| skarve-skv | 231.55 | 8.50 | cpp-parallel-small | 4 | 4 | 536.76 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.21 | — | 0.979 [0.954, 0.992] | 133.8 | 18.5 | 5,182.06 | ok |
| skarve-skv (P) | 53.84 | 1.021 [1.008, 1.048] | — | 134.9 | 18.7 | 5,182.06 | ok |
| cpp-feature | 219.67 | 4.122 [4.003, 4.211] | 4.080 [3.830, 4.213] | 219.5 | 126.7 | 5,332.48 | ok |
| cpp-raster | 220.64 | 4.045 [3.964, 4.183] | 4.011 [3.891, 4.099] | 220.5 | 130.4 | 5,332.48 | ok |
| cpp-parallel | 220.11 | 4.098 [4.068, 4.321] | 4.043 [3.858, 4.283] | 223.8 | 130.8 | 5,332.48 | ok |
| cpp-parallel-small | 219.32 | 4.127 [4.038, 4.333] | 3.999 [3.884, 4.289] | 222.4 | 130.7 | 5,332.48 | ok |
| gdal-feature | 211.51 | 3.944 [3.810, 4.090] | 3.885 [3.682, 3.999] | 211.4 | 124.5 | 5,332.48 | ok |
| gdal-raster | 209.87 | 3.878 [3.851, 4.012] | 3.847 [3.775, 3.950] | 209.8 | 127.5 | 5,332.48 | ok |
| terrio-cli | 333.53 | 6.176 [6.048, 6.392] | 6.193 [5.772, 6.247] | 879.6 | 67.3 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.12 | 0.12 | skarve | no finite | none | -18.71 |
| skarve-skv | 6.12 | 0.12 | gdal-raster | 1 | 1 | 2,009.89 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 37.91 | — | 1.440 [1.389, 1.515] | 120.4 | 39.0 | 1,266.65 | ok |
| skarve-skv (P) | 25.85 | 0.694 [0.660, 0.720] | — | 80.1 | 18.4 | 1,266.65 | ok |
| cpp-feature | 150.63 | 4.002 [3.823, 4.385] | 5.828 [5.628, 6.104] | 151.2 | 107.5 | 1,264.43 | ok |
| cpp-raster | 125.08 | 3.331 [3.232, 3.592] | 4.860 [4.733, 5.108] | 155.6 | 94.2 | 1,264.43 | ok |
| cpp-parallel | 126.58 | 3.496 [3.240, 3.642] | 4.888 [4.740, 5.325] | 161.1 | 94.7 | 1,264.43 | ok |
| cpp-parallel-small | 125.66 | 3.364 [3.282, 3.668] | 4.856 [4.715, 5.089] | 235.0 | 141.3 | 1,264.43 | ok |
| gdal-feature | 157.21 | 4.297 [4.038, 4.519] | 6.090 [5.948, 6.345] | 154.7 | 106.7 | 1,264.43 | ok |
| gdal-raster | 129.95 | 3.489 [3.343, 3.725] | 5.130 [4.899, 5.193] | 207.0 | 137.8 | 1,264.43 | ok |
| terrio-cli | 315.86 | 8.425 [8.058, 8.807] | 12.127 [11.631, 12.683] | 879.7 | 101.1 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 72.79 | 2.21 | skarve | 7 | 7 | 74.20 |
| skarve-skv | 72.79 | 2.21 | cpp-raster | 1 | 1 | 1,233.16 |

## Large native batches · [million-63efb72](../data/rc/measured/million-63efb72)

INTEL(R) XEON(R) PLATINUM 8573C · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/5da6b3d6ad9a382a404aec3bc5e400eb79d6d6e3)

### small · 10,000 zones on synthetic hills · 4 CPUs

Synthetic hills · 100M pixels · 10,000 zones · 1 band · Mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 375.52 | — | 0.757 [0.570, 0.906] | 1,390.5 | 40.1 | 571.11 | ok |
| skarve-skv (P) | 518.54 | 1.321 [1.104, 1.753] | — | 1,690.1 | 16.7 | 571.11 | ok |
| cpp-feature | 1,879.81 | 4.744 [4.185, 5.724] | 3.774 [3.130, 4.214] | 1,889.7 | 456.1 | 539.92 | ok |
| cpp-raster | 1,116.97 | 2.922 [2.467, 3.070] | 2.096 [1.666, 2.594] | 2,532.6 | 547.5 | 539.92 | ok |
| cpp-parallel | 1,203.80 | 2.992 [2.746, 3.358] | 2.350 [1.733, 2.721] | 3,637.0 | 754.9 | 539.92 | ok |
| cpp-parallel-small | 2,075.06 | 5.486 [4.862, 5.648] | 4.089 [3.129, 4.531] | 7,197.9 | 609.1 | 539.92 | ok |
| gdal-feature | 1,819.46 | 4.798 [3.716, 5.190] | 3.461 [2.820, 4.345] | 1,780.1 | 454.2 | 539.92 | ok |
| gdal-raster | 1,250.45 | 3.260 [2.886, 3.391] | 2.455 [1.854, 2.890] | 3,337.9 | 574.4 | 539.92 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,870.76 | 313.94 | skarve | no finite | none | -9,941.03 |
| skarve-skv | 7,870.76 | 313.94 | cpp-raster | 14 | none | -631.38 |

### million · 1,000,000 zones on synthetic hills · 4 CPUs

Synthetic hills · 100M pixels · 1,000,000 zones · 1 band · Mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 4,680.91 | — | 0.927 [0.801, 1.036] | 13,235.9 | 411.8 | 59,083.22 | ok |
| skarve-skv (P) | 5,508.20 | 1.079 [0.966, 1.249] | — | 15,418.3 | 376.4 | 59,083.22 | ok |
| cpp-feature | 28,891.42 | 5.342 [4.538, 6.927] | 4.896 [3.745, 6.210] | 28,518.0 | 456.4 | 55,945.01 | ok |
| cpp-raster | 34,021.04 | 6.485 [4.738, 8.210] | 5.849 [5.192, 7.036] | 36,449.0 | 2,050.3 | 55,945.01 | ok |
| cpp-parallel | 26,564.72 | 5.130 [4.606, 5.754] | 4.629 [3.972, 5.357] | 50,771.8 | 2,598.8 | 55,945.00 | ok |
| cpp-parallel-small | 24,224.65 | 4.678 [3.710, 5.424] | 4.428 [3.371, 4.877] | 54,203.6 | 2,163.2 | 55,945.00 | ok |
| gdal-feature | — | — | — | — | — | — | invalid · Round 0 · [84016, 'min', 545.213439941406, 543.9673461914062] |
| gdal-raster | — | — | — | — | — | — | invalid · Round 0 · [84016, 'min', 545.213439941406, 543.9673461914062] |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,870.76 | 313.94 | skarve | no finite | none | -13,838.85 |
| skarve-skv | 7,870.76 | 313.94 | cpp-parallel-small | 1 | 1 | 238,440.60 |

## Large native batches on public runners · [gha-52084436103-161048525343](https://github.com/FlorentCf/skarve/actions/runs/52084436103/job/161048525343)

AMD EPYC 9V45 96-Core Processor • CPUs [0, 1, 2, 3] · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/519457daa8e245d827f081604e6944bbb2c4b28a)

### small · 10,000 zones on synthetic hills · 4 CPUs

Synthetic hills · 100M pixels · 10,000 zones · 1 band · Mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 198.45 | — | 0.894 [0.879, 0.904] | 729.3 | 41.0 | 571.11 | ok |
| skarve-skv (P) | 222.94 | 1.119 [1.106, 1.137] | — | 848.5 | 17.6 | 571.11 | ok |
| cpp-feature | 912.88 | 4.599 [4.525, 4.704] | 4.120 [4.058, 4.148] | 922.1 | 468.8 | 539.92 | ok |
| cpp-raster | 608.37 | 3.061 [2.988, 3.090] | 2.709 [2.700, 2.754] | 1,341.6 | 560.2 | 539.92 | ok |
| cpp-parallel | 530.10 | 2.635 [2.620, 2.688] | 2.372 [2.334, 2.402] | 1,554.0 | 792.1 | 539.92 | ok |
| cpp-parallel-small | 1,006.01 | 5.063 [4.992, 5.161] | 4.534 [4.452, 4.578] | 3,617.6 | 622.0 | 539.92 | ok |
| gdal-feature | 914.82 | 4.600 [4.543, 4.685] | 4.104 [4.007, 4.242] | 924.8 | 468.6 | 539.92 | ok |
| gdal-raster | 624.00 | 3.153 [3.106, 3.215] | 2.782 [2.764, 2.838] | 1,608.7 | 588.3 | 539.92 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,421.22 | 313.94 | skarve | no finite | none | -4,743.77 |
| skarve-skv | 4,421.22 | 313.94 | cpp-parallel | 15 | none | -480.34 |

### million · 1,000,000 zones on synthetic hills · 4 CPUs

Synthetic hills · 100M pixels · 1,000,000 zones · 1 band · Mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,987.18 | — | 0.992 [0.982, 1.007] | 5,851.2 | 409.1 | 59,083.22 | ok |
| skarve-skv (P) | 1,976.75 | 1.008 [0.993, 1.018] | — | 5,850.2 | 373.4 | 59,083.22 | ok |
| cpp-feature | 10,231.94 | 5.202 [5.156, 5.266] | 5.136 [5.077, 5.284] | 10,346.2 | 468.6 | 55,945.01 | ok |
| cpp-raster | 13,282.40 | 6.694 [6.639, 6.815] | 6.665 [6.575, 6.775] | 13,844.4 | 2,062.9 | 55,945.01 | ok |
| cpp-parallel | 9,994.62 | 5.071 [5.019, 5.153] | 5.024 [4.963, 5.143] | 19,092.4 | 2,613.3 | 55,945.00 | ok |
| cpp-parallel-small | 9,137.80 | 4.635 [4.588, 4.699] | 4.609 [4.503, 4.663] | 20,684.6 | 2,179.3 | 55,945.00 | ok |
| gdal-feature | — | — | — | — | — | — | invalid · Round 0 · [84016, 'min', 545.213439941406, 543.9673461914062] |
| gdal-raster | — | — | — | — | — | — | invalid · Round 0 · [84016, 'min', 545.213439941406, 543.9673461914062] |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,421.22 | 313.94 | skarve | 424 | none | -4,601.63 |
| skarve-skv | 4,421.22 | 313.94 | cpp-parallel-small | 1 | 1 | 89,405.18 |

## Large native batches on public runners · [gha-52084436103-161048525733](https://github.com/FlorentCf/skarve/actions/runs/52084436103/job/161048525733)

Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/519457daa8e245d827f081604e6944bbb2c4b28a)

### small · 10,000 zones on synthetic hills · 4 CPUs

Synthetic hills · 100M pixels · 10,000 zones · 1 band · Mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 239.18 | — | 0.893 [0.887, 0.906] | 887.3 | 41.0 | 571.11 | ok |
| skarve-skv (P) | 267.37 | 1.120 [1.104, 1.127] | — | 1,021.1 | 17.6 | 571.11 | ok |
| cpp-feature | 1,044.55 | 4.375 [4.322, 4.413] | 3.913 [3.880, 3.927] | 1,047.3 | 468.8 | 539.92 | ok |
| cpp-raster | 645.75 | 2.696 [2.674, 2.720] | 2.414 [2.392, 2.442] | 1,535.5 | 560.2 | 539.92 | ok |
| cpp-parallel | 563.03 | 2.363 [2.343, 2.371] | 2.108 [2.101, 2.123] | 1,770.7 | 742.2 | 539.92 | ok |
| cpp-parallel-small | 1,153.14 | 4.818 [4.790, 4.850] | 4.304 [4.292, 4.333] | 4,262.4 | 621.9 | 539.92 | ok |
| gdal-feature | 1,045.79 | 4.382 [4.315, 4.397] | 3.904 [3.895, 3.927] | 1,046.8 | 468.5 | 539.92 | ok |
| gdal-raster | 788.50 | 3.290 [3.277, 3.318] | 2.938 [2.907, 2.974] | 1,931.6 | 588.4 | 539.92 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,065.79 | 313.94 | skarve | no finite | none | -4,432.79 |
| skarve-skv | 4,065.79 | 313.94 | cpp-parallel | 14 | none | -203.08 |

### million · 1,000,000 zones on synthetic hills · 4 CPUs

Synthetic hills · 100M pixels · 1,000,000 zones · 1 band · Mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2,352.01 | — | 0.985 [0.978, 0.989] | 7,017.7 | 410.2 | 59,083.22 | ok |
| skarve-skv (P) | 2,387.59 | 1.016 [1.011, 1.023] | — | 7,174.1 | 378.7 | 59,083.22 | ok |
| cpp-feature | 13,834.67 | 5.885 [5.850, 5.991] | 5.783 [5.758, 5.865] | 13,402.8 | 468.8 | 55,945.01 | ok |
| cpp-raster | 15,417.71 | 6.566 [6.515, 6.616] | 6.440 [6.419, 6.481] | 16,232.5 | 2,062.9 | 55,945.01 | ok |
| cpp-parallel | 10,970.97 | 4.651 [4.608, 4.716] | 4.551 [4.534, 4.625] | 21,791.5 | 2,616.4 | 55,945.00 | ok |
| cpp-parallel-small | 9,920.77 | 4.235 [4.188, 4.251] | 4.157 [4.140, 4.171] | 23,210.0 | 2,175.9 | 55,945.00 | ok |
| gdal-feature | — | — | — | — | — | — | invalid · Round 0 · [84016, 'min', 545.213439941406, 543.9673461914062] |
| gdal-raster | — | — | — | — | — | — | invalid · Round 0 · [84016, 'min', 545.213439941406, 543.9673461914062] |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,065.79 | 313.94 | skarve | no finite | none | -4,590.51 |
| skarve-skv | 4,065.79 | 313.94 | cpp-parallel-small | 1 | 1 | 93,876.31 |

## Environmental data and workload scale · [environment](../data/rc/public/methods/measured/environment)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52089788624](https://github.com/FlorentCf/skarve/actions/runs/52089788624) · [Measured build and worker](../data/rc/public/methods/receipt.json)

### buildings · 416 Rwanda reporting areas, buildings · 4 CPUs

Buildings · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 61.66 | — | 1.299 [1.245, 1.426] | 190.3 | 86.7 | 14.75 | ok |
| skarve-skv (P) | 48.04 | 0.770 [0.701, 0.803] | — | 126.1 | 66.7 | 14.88 | ok |
| exact-feature | 342.44 | 5.469 [5.312, 5.644] | 7.101 [6.912, 7.731] | 357.7 | 133.0 | 84.15 | ok |
| exact-raster | 285.90 | 4.640 [4.414, 4.679] | 5.990 [5.802, 6.485] | 340.5 | 127.1 | 84.26 | ok |
| gdal-feature | 307.21 | 4.981 [4.723, 5.082] | 6.483 [6.280, 6.946] | 324.5 | 130.8 | 80.20 | ok |
| gdal-raster | 284.48 | 4.615 [4.316, 4.653] | 5.972 [5.779, 6.380] | 412.5 | 169.5 | 80.38 | ok |
| exactextractr | 478.50 | 7.609 [7.288, 7.977] | 9.817 [9.580, 10.962] | 495.0 | 562.5 | — | ok |
| terra-latest-grid | 2,618.41 | 42.717 [39.971, 43.390] | 54.413 [53.178, 59.203] | 2,618.0 | 271.3 | — | ok |
| terrio | 120.25 | 1.940 [1.889, 2.038] | 2.558 [2.445, 2.720] | 428.7 | 159.4 | 29.23 | ok |
| cogzilla | 464.39 | 7.450 [7.169, 7.623] | 9.545 [9.456, 10.554] | 474.9 | 286.6 | 205.21 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 131.22 | 3.59 | skarve | 10 | 8 | 72.53 |
| skarve-skv | 131.22 | 3.59 | terrio | 2 | 2 | 833.87 |

### cover · São Miguel coastal districts, land-cover support and range · 4 CPUs

Land cover · São Miguel · 6 zones · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 6.68 | — | 0.944 [0.903, 0.973] | 14.7 | 57.7 | 14.77 | ok |
| skarve-skv (P) | 7.07 | 1.059 [1.028, 1.107] | — | 14.2 | 53.4 | 14.88 | ok |
| exact-feature | 94.65 | 14.049 [13.783, 14.350] | 13.456 [12.798, 13.927] | 135.3 | 115.4 | 84.21 | ok |
| exact-raster | 105.22 | 15.765 [15.338, 16.254] | 15.107 [14.162, 15.591] | 179.6 | 118.3 | 84.46 | ok |
| gdal-feature | 86.82 | 12.973 [12.393, 13.183] | 12.250 [11.486, 12.829] | 131.4 | 127.8 | 80.16 | ok |
| gdal-raster | 97.70 | 14.628 [14.343, 14.908] | 14.013 [13.131, 14.236] | 195.2 | 176.3 | 80.18 | ok |
| exactextractr | 227.85 | 33.639 [31.966, 78.934] | 31.588 [30.485, 75.296] | 268.0 | 726.0 | — | ok |
| terra-latest-grid | 1,673.64 | 250.709 [244.744, 258.247] | 238.333 [231.179, 249.115] | 1,674.0 | 520.1 | — | ok |
| terrio | 32.43 | 4.795 [4.551, 5.378] | 4.713 [4.194, 5.160] | 55.7 | 122.6 | 29.23 | ok |
| cogzilla | 200.24 | 29.835 [29.503, 30.203] | 28.156 [27.273, 28.603] | 219.9 | 353.5 | 205.13 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 48.99 | 0.18 | skarve | no finite | none | -53.66 |
| skarve-skv | 48.99 | 0.18 | terrio | 2 | 2 | 291.03 |

### gpw · São Miguel coastal districts, population · 4 CPUs

GPW · São Miguel · 6 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.26 | — | 1.008 [0.973, 1.056] | 3.9 | 51.3 | 14.88 | ok |
| skarve-skv (P) | 3.22 | 0.992 [0.947, 1.027] | — | 3.5 | 50.4 | 14.74 | ok |
| exact-feature | 5.35 | 1.635 [1.585, 1.708] | 1.657 [1.580, 1.703] | 5.4 | 92.0 | 84.36 | ok |
| exact-raster | 4.93 | 1.523 [1.470, 1.597] | 1.528 [1.494, 1.577] | 5.3 | 92.1 | 84.29 | ok |
| gdal-feature | 4.89 | 1.500 [1.462, 1.576] | 1.528 [1.467, 1.597] | 4.9 | 91.6 | 80.11 | ok |
| gdal-raster | 4.95 | 1.522 [1.498, 1.570] | 1.561 [1.532, 1.596] | 5.5 | 91.8 | 80.17 | ok |
| exactextractr | 23.77 | 7.608 [7.062, 8.149] | 7.587 [7.110, 8.235] | 24.0 | 581.8 | — | ok |
| terra-latest-grid | 16.39 | 5.078 [4.917, 5.279] | 5.138 [4.938, 5.539] | 17.0 | 232.4 | — | ok |
| terrio | 3.76 | 1.199 [1.140, 1.239] | 1.202 [1.118, 1.258] | 6.7 | 70.6 | 29.24 | ok |
| cogzilla | 7.22 | 2.191 [2.141, 2.294] | 2.229 [2.119, 2.374] | 7.5 | 242.7 | 205.32 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3.80 | 0.03 | skarve | 99 | none | -3.24 |
| skarve-skv | 3.80 | 0.03 | terrio | 8 | 7 | 4.35 |

### islands · 256 disjoint parts in one polygon on sparse RGB · 4 CPUs

Sparse RGB · 1 zone · 3 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 5.46 | — | 0.764 [0.740, 0.814] | 6.1 | 53.4 | 14.88 | ok |
| skarve-skv (P) | 7.15 | 1.310 [1.228, 1.351] | — | 15.0 | 55.3 | 14.75 | ok |
| exact-feature | 16.48 | 2.994 [2.936, 3.132] | 2.328 [2.223, 2.416] | 32.2 | 99.6 | 84.18 | ok |
| exact-raster | 16.82 | 3.171 [2.975, 3.222] | 2.413 [2.254, 2.460] | 33.0 | 100.0 | 84.33 | ok |
| gdal-feature | 15.77 | 2.917 [2.811, 3.018] | 2.207 [2.171, 2.369] | 34.9 | 102.0 | 80.05 | ok |
| gdal-raster | 16.97 | 3.146 [3.045, 3.240] | 2.395 [2.304, 2.495] | 37.3 | 102.4 | 80.08 | ok |
| exactextractr | 73.58 | 13.913 [12.609, 69.062] | 10.268 [9.730, 55.343] | 89.0 | 600.1 | — | ok |
| terra-latest-grid | 138.06 | 25.588 [24.729, 26.315] | 19.766 [18.969, 20.285] | 137.0 | 301.7 | — | ok |
| terrio | 48.43 | 8.912 [8.585, 9.359] | 6.754 [6.538, 7.345] | 51.3 | 78.9 | 29.22 | ok |
| cogzilla | 822.47 | 150.421 [144.614, 157.522] | 114.527 [110.426, 120.552] | 822.8 | 298.9 | 205.48 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 27.06 | 0.81 | skarve | no finite | none | -49.39 |
| skarve-skv | 27.06 | 0.81 | gdal-feature | 4 | 3 | 87.20 |

### fragments · Same pixels in 32 × 32 compressed blocks · 4 CPUs

Landsat · 32-pixel blocks · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 15.70 | — | 1.274 [1.115, 1.349] | 36.6 | 55.5 | 14.89 | ok |
| skarve-skv (P) | 12.06 | 0.785 [0.741, 0.897] | — | 39.0 | 53.2 | 14.80 | ok |
| exact-feature | 138.34 | 9.026 [8.264, 9.097] | 11.528 [9.713, 11.772] | 414.7 | 115.6 | 84.39 | ok |
| exact-raster | 224.16 | 14.529 [13.347, 14.748] | 18.487 [15.542, 19.028] | 750.6 | 110.2 | 84.23 | ok |
| gdal-feature | 129.60 | 8.350 [7.769, 8.552] | 10.670 [9.618, 11.155] | 421.1 | 125.5 | 80.28 | ok |
| gdal-raster | 404.99 | 26.028 [23.842, 26.660] | 33.268 [29.104, 34.399] | 1,397.2 | 125.4 | 80.23 | ok |
| exactextractr | 549.75 | 32.716 [15.407, 36.198] | 37.793 [19.557, 46.321] | 826.0 | 748.9 | — | ok |
| terra-latest-grid | 15,031.85 | 967.826 [889.839, 989.350] | 1,246.650 [1,078.794, 1,279.272] | 24,945.0 | 409.9 | — | ok |
| terrio | 35.36 | 2.232 [2.153, 2.326] | 2.925 [2.453, 3.042] | 85.0 | 109.3 | 29.24 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 3536 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 210.95 | 10.65 | skarve | 58 | none | -169.61 |
| skarve-skv | 210.95 | 10.65 | terrio | 10 | 10 | 82.48 |

### weather · 20 daily noon temperature grids · 4 CPUs

Air temperature · 20 days · 15 zones · 20 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.66 | — | 0.963 [0.909, 1.009] | 6.5 | 51.1 | 14.89 | ok |
| skarve-skv (P) | 3.80 | 1.039 [0.991, 1.100] | — | 6.8 | 51.0 | 14.88 | ok |
| exact-feature | 13.10 | 3.535 [3.370, 3.645] | 3.420 [3.368, 3.509] | 13.1 | 92.9 | 84.27 | ok |
| exact-raster | 9.76 | 2.645 [2.550, 2.752] | 2.534 [2.519, 2.598] | 9.8 | 91.9 | 84.04 | ok |
| gdal-feature | 5.50 | 1.489 [1.404, 1.550] | 1.421 [1.370, 1.477] | 5.5 | 91.5 | 80.20 | ok |
| gdal-raster | 9.95 | 2.672 [2.611, 2.803] | 2.607 [2.565, 2.638] | 10.0 | 91.6 | 80.27 | ok |
| exactextractr | 25.82 | 7.078 [6.865, 7.580] | 6.787 [6.633, 7.087] | 26.0 | 578.5 | — | ok |
| terra-latest-grid | 23.93 | 6.634 [6.274, 7.033] | 6.288 [6.056, 6.637] | 24.0 | 233.0 | — | ok |
| terrio | 3.23 | 0.887 [0.823, 0.924] | 0.839 [0.807, 0.868] | 6.4 | 70.1 | 29.21 | ok |
| cogzilla | 18.01 | 4.883 [4.673, 5.055] | 4.704 [4.627, 4.771] | 18.9 | 244.7 | 205.59 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.46 | 0.07 | skarve | no finite | none | -8.41 |
| skarve-skv | 6.46 | 0.07 | terrio | no finite | none | -14.43 |

### scale16 · First 16 store catchments · 4 CPUs

WorldPop · Djibouti · 16 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 105.00 | — | 11.830 [11.565, 11.943] | 105.5 | 72.8 | 14.76 | ok |
| skarve-skv (P) | 8.90 | 0.085 [0.084, 0.086] | — | 9.4 | 51.3 | 14.88 | ok |
| exact-feature | 66.74 | 0.637 [0.628, 0.653] | 7.464 [7.226, 7.698] | 66.8 | 124.1 | 84.19 | ok |
| exact-raster | 30.59 | 0.291 [0.284, 0.301] | 3.432 [3.318, 3.658] | 84.3 | 142.3 | 84.27 | ok |
| gdal-feature | 65.00 | 0.621 [0.614, 0.631] | 7.292 [7.159, 7.518] | 65.1 | 125.2 | 80.24 | ok |
| gdal-raster | 64.49 | 0.613 [0.606, 0.618] | 7.214 [7.086, 7.361] | 187.7 | 178.6 | 80.05 | ok |
| exactextractr | 75.17 | 0.715 [0.704, 0.738] | 8.444 [8.178, 8.695] | 128.0 | 928.1 | — | ok |
| terra-latest-grid | 278.59 | 2.646 [2.418, 2.714] | 30.937 [28.648, 31.886] | 277.0 | 245.0 | — | ok |
| terrio | 33.45 | 0.319 [0.308, 0.375] | 3.754 [3.643, 4.392] | 58.7 | 115.6 | 29.21 | ok |
| cogzilla | 62.97 | 0.599 [0.595, 0.605] | 7.081 [6.926, 7.170] | 63.3 | 270.9 | 205.38 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 275.21 | 8.50 | skarve | 3 | 3 | 973.70 |
| skarve-skv | 275.21 | 8.50 | exact-raster | 13 | 13 | 9.58 |

### scale64 · First 64 store catchments · 4 CPUs

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 107.66 | — | 5.307 [5.262, 5.373] | 108.2 | 73.6 | 14.86 | ok |
| skarve-skv (P) | 20.31 | 0.188 [0.186, 0.190] | — | 21.0 | 52.1 | 14.77 | ok |
| exact-feature | 80.74 | 0.747 [0.742, 0.775] | 3.975 [3.931, 4.102] | 80.8 | 127.5 | 84.26 | ok |
| exact-raster | 43.97 | 0.409 [0.399, 0.419] | 2.159 [2.128, 2.253] | 98.4 | 142.6 | 84.32 | ok |
| gdal-feature | 76.70 | 0.717 [0.706, 0.732] | 3.821 [3.749, 3.885] | 76.8 | 122.4 | 80.17 | ok |
| gdal-raster | 71.16 | 0.667 [0.652, 0.677] | 3.510 [3.461, 3.578] | 189.2 | 178.6 | 80.10 | ok |
| exactextractr | 92.99 | 0.852 [0.803, 0.964] | 4.531 [4.309, 5.114] | 146.0 | 823.3 | — | ok |
| terra-latest-grid | 984.03 | 9.149 [9.067, 9.212] | 48.585 [48.109, 49.423] | 984.0 | 247.5 | — | ok |
| terrio | 41.46 | 0.380 [0.334, 0.398] | 2.020 [1.775, 2.127] | 80.0 | 130.6 | 29.35 | ok |
| cogzilla | 98.24 | 0.915 [0.901, 0.923] | 4.866 [4.777, 4.914] | 98.5 | 275.8 | 205.44 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 275.21 | 8.50 | skarve | 4 | 4 | 863.40 |
| skarve-skv | 275.21 | 8.50 | terrio | 14 | none | -21.05 |

### direct · The local file used for HTTP · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 6.66 | — | 1.136 [1.086, 1.162] | 6.9 | 53.1 | 14.88 | ok |
| skarve-skv (P) | 5.90 | 0.880 [0.861, 0.921] | — | 6.2 | 50.7 | 14.76 | ok |
| exact-feature | 14.43 | 2.174 [2.087, 2.219] | 2.446 [2.437, 2.505] | 19.1 | 104.7 | 84.06 | ok |
| exact-raster | 24.51 | 3.681 [3.592, 3.757] | 4.186 [4.005, 4.230] | 58.4 | 116.9 | 84.30 | ok |
| gdal-feature | 13.11 | 1.975 [1.930, 2.151] | 2.267 [2.197, 2.380] | 18.5 | 108.3 | 80.23 | ok |
| gdal-raster | 49.30 | 7.455 [7.265, 7.558] | 8.335 [8.190, 8.509] | 140.4 | 148.0 | 80.10 | ok |
| exactextractr | 35.65 | 5.330 [4.858, 5.676] | 6.041 [5.480, 6.422] | 41.0 | 600.5 | — | ok |
| terra-latest-grid | 96.14 | 14.458 [14.115, 14.808] | 16.521 [15.804, 16.643] | 96.0 | 247.7 | — | ok |
| terrio | 10.86 | 1.624 [1.548, 1.675] | 1.820 [1.758, 1.877] | 16.4 | 80.8 | 29.34 | ok |
| cogzilla | 35.56 | 5.316 [5.157, 5.481] | 6.063 [5.860, 6.147] | 39.5 | 280.0 | 205.24 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 193.68 | 8.50 | skarve | 254 | none | -184.20 |
| skarve-skv | 193.68 | 8.50 | terrio | 40 | none | -130.06 |

### ranks · Fractional median on the 30 km catchment · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Median

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 88.31 | — | 11.872 [11.734, 12.213] | 88.6 | 68.7 | 14.88 | ok |
| skarve-skv (P) | 7.41 | 0.084 [0.082, 0.085] | — | 7.7 | 53.0 | 14.88 | ok |
| exact-feature | 64.68 | — | — | 98.2 | 132.3 | 84.38 | different definition · Interpolated weighted median · up to 1 values outside the reference gate · max scaled error 3.46e-06 |
| exact-raster | 66.77 | — | — | 121.1 | 152.7 | 84.37 | different definition · Interpolated weighted median · up to 1 values outside the reference gate · max scaled error 3.46e-06 |
| gdal-feature | — | — | — | — | — | — | unsupported · Round 0 · NotImplementedError No equivalent fractional quantile |
| gdal-raster | — | — | — | — | — | — | unsupported · Round 0 · NotImplementedError No equivalent fractional quantile |
| exactextractr | 91.84 | — | — | 125.0 | 631.4 | — | different definition · Interpolated weighted median · up to 1 values outside the reference gate · max scaled error 3.44e-06 |
| terra-latest-grid | — | — | — | — | — | — | unsupported · Round 0 · unsupported rank rule |
| terrio | 37.88 | — | — | 50.5 | 113.2 | 29.25 | different definition · Interpolated weighted median · up to 1 values outside the reference gate · max scaled error 3.44e-06 |
| cogzilla | 55.61 | — | — | 89.7 | 344.9 | 205.42 | different definition · Ground-area rank with midpoint at exact crossings · up to 1 values outside the reference gate · max scaled error 1.1e-05 |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 275.21 | 8.50 | skarve | 4 | 4 | 777.78 |

## Large multiband input · [stress](../data/rc/public/methods/measured/stress)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52089788624](https://github.com/FlorentCf/skarve/actions/runs/52089788624) · [Measured build and worker](../data/rc/public/methods/receipt.json)

### stack · 20-band 4096² synthetic locality stress · 4 CPUs

Synthetic 20-band stress · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 102.81 | — | 1.077 [1.045, 1.149] | 391.4 | 68.3 | 14.80 | ok |
| skarve-skv (P) | 94.91 | 0.928 [0.870, 0.957] | — | 337.8 | 59.1 | 14.88 | ok |
| exact-feature | 423.97 | 4.130 [4.052, 4.148] | 4.437 [4.335, 4.714] | 847.3 | 248.2 | 84.35 | ok |
| exact-raster | 1,397.41 | 13.553 [13.252, 13.686] | 14.950 [14.303, 15.260] | 4,653.0 | 756.7 | 84.24 | ok |
| gdal-feature | 275.06 | 2.679 [2.542, 2.716] | 2.917 [2.848, 3.029] | 720.7 | 227.4 | 80.24 | ok |
| gdal-raster | 1,454.93 | 14.124 [13.717, 14.253] | 15.327 [15.028, 15.892] | 4,075.9 | 374.0 | 80.17 | ok |
| exactextractr | 1,987.65 | 19.333 [18.313, 25.930] | 21.556 [20.705, 28.023] | 2,427.0 | 1,931.5 | — | ok |
| terra-latest-grid | 95,102.37 | 922.360 [897.152, 927.747] | 999.576 [976.791, 1,033.135] | 185,246.0 | 507.8 | — | ok |
| terrio | 193.29 | 1.877 [1.799, 1.897] | 2.061 [1.965, 2.127] | 597.6 | 265.9 | 29.34 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 720 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 11,788.18 | 554.34 | skarve | 1492 | none | -11,641.69 |
| skarve-skv | 11,788.18 | 554.34 | terrio | 120 | none | -10,498.65 |

## Moments, class composition and weighted statistics · [higher](../data/rc/public/metrics/measured/higher)

AMD EPYC 7763 64-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/60cf4afec05579c2dedfa08b7816a4db5afb8881)

[Workflow 52090221855](https://github.com/FlorentCf/skarve/actions/runs/52090221855) · [Measured build and worker](../data/rc/public/metrics/receipt.json)

Both weighted workloads use the same aligned weight file (3.00 MiB). Charge its 262.28 ms preparation once to each method, including direct access. The shared cost cancels when comparing the break-even points. An SKV replaces only the value TIFF.

### moments_three · Djibouti population within 3 km · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.98 | — | 12.038 [11.612, 12.742] | 28.9 | 64.4 | 20.27 | ok |
| skarve-skv (P) | 2.40 | 0.083 [0.078, 0.086] | — | 2.4 | 52.7 | 21.34 | ok |
| exact-feature | 13.10 | 0.452 [0.447, 0.455] | 5.525 [5.365, 5.747] | 13.1 | 100.7 | 87.12 | ok |
| exact-raster | 55.84 | 1.877 [1.439, 1.938] | 22.490 [18.284, 23.322] | 55.8 | 136.9 | 87.16 | ok |
| gdal-feature | 13.00 | 0.449 [0.447, 0.452] | 5.526 [5.365, 5.706] | 13.0 | 100.1 | 83.02 | ok |
| gdal-raster | 83.44 | 2.868 [2.785, 2.926] | 35.362 [34.091, 36.145] | 83.4 | 175.4 | 83.22 | ok |
| exactextractr | 27.39 | 0.944 [0.938, 1.012] | 11.746 [11.348, 12.437] | 27.0 | 586.9 | — | ok |
| terrio | 11.29 | 0.390 [0.360, 0.397] | 4.588 [4.416, 4.777] | 11.2 | 85.7 | 34.95 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 429.19 | 8.50 | skarve | 17 | none | -78.93 |
| skarve-skv | 429.19 | 8.50 | terrio | 49 | none | -314.64 |

### moments_three · Djibouti population within 3 km · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.97 | — | 12.266 [12.049, 12.961] | 29.4 | 57.9 | 20.20 | ok |
| skarve-skv (P) | 2.38 | 0.082 [0.077, 0.083] | — | 2.8 | 52.1 | 20.28 | ok |
| exact-feature | 12.97 | 0.448 [0.440, 0.452] | 5.494 [5.379, 5.906] | 13.0 | 100.7 | 87.29 | ok |
| exact-raster | 21.78 | 0.750 [0.733, 0.788] | 9.243 [8.987, 9.814] | 65.6 | 146.5 | 87.22 | ok |
| gdal-feature | 12.98 | 0.448 [0.443, 0.452] | 5.484 [5.402, 5.865] | 13.0 | 100.1 | 82.99 | ok |
| gdal-raster | 56.21 | 1.931 [1.735, 1.964] | 23.713 [21.732, 23.935] | 165.0 | 181.1 | 83.19 | ok |
| exactextractr | 27.22 | 0.941 [0.929, 1.013] | 11.554 [11.336, 14.045] | 27.0 | 587.0 | — | ok |
| terrio | 12.16 | 0.419 [0.417, 0.424] | 5.129 [5.088, 5.483] | 14.3 | 85.6 | 34.82 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.26 | 8.50 | skarve | 10 | 10 | 87.54 |
| skarve-skv | 261.26 | 8.50 | terrio | 27 | none | -130.90 |

### moments_thirty · Djibouti population within 30 km · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 94.84 | — | 14.152 [13.931, 14.252] | 94.8 | 69.0 | 20.15 | ok |
| skarve-skv (P) | 6.69 | 0.071 [0.070, 0.072] | — | 6.7 | 52.9 | 20.18 | ok |
| exact-feature | 47.23 | 0.498 [0.496, 0.500] | 7.086 [6.879, 7.118] | 47.2 | 112.3 | 87.12 | ok |
| exact-raster | 61.73 | 0.651 [0.633, 0.667] | 9.218 [8.687, 9.485] | 61.7 | 142.8 | 87.34 | ok |
| gdal-feature | 46.78 | 0.494 [0.492, 0.497] | 7.037 [6.874, 7.052] | 46.8 | 117.7 | 83.19 | ok |
| gdal-raster | 91.14 | 0.961 [0.957, 0.970] | 13.614 [13.468, 13.752] | 91.1 | 175.0 | 83.16 | ok |
| exactextractr | 61.47 | 0.647 [0.606, 0.697] | 9.107 [8.628, 9.880] | 62.0 | 629.7 | — | ok |
| terrio | 37.72 | 0.398 [0.391, 0.406] | 5.627 [5.523, 5.754] | 37.5 | 102.9 | 34.95 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 429.19 | 8.50 | skarve | 5 | 5 | 715.63 |
| skarve-skv | 429.19 | 8.50 | terrio | 14 | none | -24.18 |

### moments_thirty · Djibouti population within 30 km · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 96.59 | — | 14.065 [13.984, 14.269] | 97.0 | 68.6 | 20.14 | ok |
| skarve-skv (P) | 6.85 | 0.071 [0.070, 0.072] | — | 7.3 | 52.5 | 20.26 | ok |
| exact-feature | 29.15 | 0.302 [0.292, 0.303] | 4.267 [4.130, 4.295] | 55.9 | 127.1 | 87.14 | ok |
| exact-raster | 29.48 | 0.305 [0.301, 0.328] | 4.369 [4.258, 4.601] | 73.3 | 151.8 | 87.28 | ok |
| gdal-feature | 27.74 | 0.286 [0.281, 0.292] | 4.054 [3.966, 4.107] | 54.7 | 137.8 | 83.23 | ok |
| gdal-raster | 61.60 | 0.638 [0.625, 0.645] | 9.014 [8.888, 9.158] | 169.5 | 183.2 | 83.26 | ok |
| exactextractr | 47.56 | 0.489 [0.468, 0.518] | 7.017 [6.670, 7.477] | 74.0 | 638.1 | — | ok |
| terrio | 28.16 | 0.291 [0.288, 0.324] | 4.154 [4.042, 4.555] | 39.3 | 115.4 | 34.86 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.26 | 8.50 | skarve | 3 | 3 | 905.51 |
| skarve-skv | 261.26 | 8.50 | gdal-feature | 13 | 13 | 15.00 |

### moments_retail · 256 overlapping proxy store catchments · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 131.20 | — | 2.758 [2.731, 2.783] | 131.2 | 80.4 | 20.19 | ok |
| skarve-skv (P) | 47.53 | 0.363 [0.359, 0.366] | — | 47.5 | 56.4 | 20.28 | ok |
| exact-feature | 141.83 | 1.086 [1.070, 1.090] | 2.989 [2.950, 3.036] | 141.8 | 123.2 | 87.35 | ok |
| exact-raster | 116.87 | 0.896 [0.890, 0.908] | 2.467 [2.455, 2.490] | 116.8 | 139.2 | 87.23 | ok |
| gdal-feature | 113.07 | 0.861 [0.852, 0.874] | 2.381 [2.353, 2.394] | 113.0 | 122.6 | 83.04 | ok |
| gdal-raster | 138.46 | 1.065 [1.054, 1.090] | 2.923 [2.901, 2.968] | 138.4 | 175.0 | 82.96 | ok |
| exactextractr | 214.02 | 1.638 [1.560, 1.724] | 4.518 [4.277, 4.680] | 213.0 | 949.9 | — | ok |
| terrio | 85.04 | 0.651 [0.642, 0.671] | 1.801 [1.753, 1.832] | 85.0 | 132.3 | 34.79 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 429.19 | 8.50 | skarve | 6 | 6 | 655.46 |
| skarve-skv | 429.19 | 8.50 | terrio | 12 | 12 | 67.09 |

### moments_retail · 256 overlapping proxy store catchments · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.48 | — | 2.432 [2.361, 2.522] | 235.4 | 95.3 | 20.15 | ok |
| skarve-skv (P) | 33.79 | 0.411 [0.397, 0.424] | — | 57.3 | 61.1 | 20.27 | ok |
| exact-feature | 141.66 | 1.722 [1.681, 1.770] | 4.190 [4.114, 4.293] | 142.0 | 128.5 | 87.25 | ok |
| exact-raster | 97.31 | 1.192 [1.154, 1.227] | 2.884 [2.868, 2.902] | 141.8 | 147.5 | 87.01 | ok |
| gdal-feature | 121.01 | 1.482 [1.419, 1.515] | 3.577 [3.540, 3.651] | 121.5 | 130.1 | 83.14 | ok |
| gdal-raster | 107.90 | 1.330 [1.287, 1.350] | 3.204 [3.140, 3.225] | 209.5 | 183.1 | 83.06 | ok |
| exactextractr | 189.74 | 2.334 [2.197, 2.459] | 5.647 [5.347, 6.091] | 234.0 | 978.8 | — | ok |
| terrio | 45.93 | 0.570 [0.514, 0.651] | 1.359 [1.305, 1.583] | 122.2 | 136.3 | 34.83 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.26 | 8.50 | skarve | 6 | 6 | 373.61 |
| skarve-skv | 261.26 | 8.50 | terrio | 22 | none | -77.02 |

### moments_drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 100.17 | — | 6.791 [6.640, 6.869] | 100.1 | 70.7 | 20.14 | ok |
| skarve-skv (P) | 14.88 | 0.147 [0.146, 0.151] | — | 14.8 | 55.9 | 20.27 | ok |
| exact-feature | 58.49 | 0.584 [0.583, 0.597] | 3.981 [3.857, 4.071] | 58.5 | 109.9 | 87.22 | ok |
| exact-raster | 71.81 | 0.717 [0.586, 0.730] | 4.831 [4.020, 4.994] | 70.5 | 138.1 | 87.27 | ok |
| gdal-feature | 53.32 | 0.532 [0.498, 0.570] | 3.534 [3.383, 3.798] | 53.3 | 110.5 | 83.09 | ok |
| gdal-raster | 99.11 | 0.989 [0.985, 0.995] | 6.662 [6.488, 6.811] | 99.1 | 174.6 | 83.38 | ok |
| exactextractr | 82.19 | 0.822 [0.757, 0.904] | 5.643 [5.131, 6.009] | 82.0 | 655.7 | — | ok |
| terrio | 66.07 | 0.659 [0.643, 0.664] | 4.425 [4.311, 4.570] | 66.0 | 101.9 | 34.87 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 429.19 | 8.50 | skarve | 6 | 6 | 681.01 |
| skarve-skv | 429.19 | 8.50 | gdal-feature | 12 | 12 | 67.08 |

### moments_drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 101.58 | — | 6.956 [6.884, 7.004] | 102.0 | 70.5 | 20.28 | ok |
| skarve-skv (P) | 14.61 | 0.144 [0.143, 0.145] | — | 16.2 | 55.3 | 20.25 | ok |
| exact-feature | 57.66 | 0.568 [0.563, 0.576] | 3.937 [3.888, 3.986] | 57.7 | 119.7 | 87.04 | ok |
| exact-raster | 38.65 | 0.380 [0.379, 0.389] | 2.663 [2.620, 2.719] | 82.6 | 146.3 | 87.34 | ok |
| gdal-feature | 50.95 | 0.501 [0.500, 0.514] | 3.502 [3.439, 3.577] | 51.0 | 122.4 | 83.29 | ok |
| gdal-raster | 67.08 | 0.660 [0.655, 0.694] | 4.636 [4.509, 4.851] | 169.1 | 182.4 | 83.25 | ok |
| exactextractr | 64.60 | 0.637 [0.620, 0.698] | 4.456 [4.315, 4.843] | 92.0 | 674.1 | — | ok |
| terrio | 52.75 | 0.519 [0.507, 0.562] | 3.608 [3.516, 3.905] | 84.3 | 127.5 | 34.95 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.26 | 8.50 | skarve | 4 | 3 | 870.34 |
| skarve-skv | 261.26 | 8.50 | exact-raster | 11 | 11 | 57.59 |

### moments_admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 52.69 | — | 0.964 [0.943, 0.973] | 52.6 | 57.9 | 20.27 | ok |
| skarve-skv (P) | 55.16 | 1.037 [1.028, 1.061] | — | 55.1 | 58.8 | 20.26 | ok |
| exact-feature | 85.25 | 1.616 [1.602, 1.643] | 1.549 [1.527, 1.578] | 85.2 | 98.4 | 87.16 | ok |
| exact-raster | 61.81 | 1.176 [1.153, 1.185] | 1.117 [1.113, 1.135] | 61.8 | 101.2 | 87.25 | ok |
| gdal-feature | 36.63 | 0.698 [0.682, 0.700] | 0.665 [0.659, 0.678] | 36.6 | 96.4 | 82.93 | ok |
| gdal-raster | 35.41 | 0.673 [0.667, 0.680] | 0.646 [0.635, 0.654] | 35.4 | 99.4 | 83.06 | ok |
| exactextractr | 136.58 | 2.596 [2.569, 2.680] | 2.492 [2.444, 2.579] | 136.0 | 593.2 | — | ok |
| terrio | 102.88 | 1.952 [1.914, 1.972] | 1.865 [1.852, 1.882] | 102.8 | 91.2 | 34.83 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.65 | 0.12 | skarve | no finite | none | -35.13 |
| skarve-skv | 7.65 | 0.12 | gdal-raster | no finite | none | -260.75 |

### moments_admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.17 | — | 1.012 [0.905, 1.043] | 66.1 | 63.0 | 20.14 | ok |
| skarve-skv (P) | 31.02 | 0.988 [0.959, 1.104] | — | 64.1 | 63.6 | 20.11 | ok |
| exact-feature | 83.96 | 2.768 [2.477, 2.898] | 2.706 [2.502, 2.933] | 84.0 | 98.3 | 87.08 | ok |
| exact-raster | 61.73 | 2.042 [1.821, 2.121] | 1.980 [1.843, 2.122] | 61.7 | 101.2 | 87.22 | ok |
| gdal-feature | 36.71 | 1.230 [1.080, 1.260] | 1.188 [1.092, 1.271] | 36.7 | 96.7 | 83.25 | ok |
| gdal-raster | 34.99 | 1.167 [1.031, 1.199] | 1.164 [1.042, 1.209] | 35.0 | 99.5 | 83.26 | ok |
| exactextractr | 137.24 | 4.599 [4.222, 4.700] | 4.612 [4.053, 4.920] | 137.0 | 593.2 | — | ok |
| terrio | 44.97 | 1.491 [1.318, 1.546] | 1.452 [1.329, 1.551] | 160.0 | 95.5 | 34.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.78 | 0.12 | skarve | no finite | none | -12.70 |
| skarve-skv | 7.78 | 0.12 | gdal-raster | 2 | 2 | 42.20 |

### moments_coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.82 | — | 0.974 [0.951, 1.023] | 3.8 | 53.0 | 20.27 | ok |
| skarve-skv (P) | 3.89 | 1.027 [0.977, 1.051] | — | 3.9 | 52.5 | 20.27 | ok |
| exact-feature | 7.00 | 1.828 [1.656, 1.868] | 1.798 [1.703, 1.865] | 7.0 | 95.0 | 87.42 | ok |
| exact-raster | 6.78 | 1.740 [1.667, 1.831] | 1.742 [1.663, 1.820] | 6.8 | 95.2 | 87.22 | ok |
| gdal-feature | 6.19 | 1.599 [1.583, 1.667] | 1.578 [1.526, 1.662] | 6.2 | 94.6 | 83.16 | ok |
| gdal-raster | 6.31 | 1.649 [1.580, 1.678] | 1.635 [1.552, 1.712] | 6.3 | 95.3 | 83.20 | ok |
| exactextractr | 26.72 | 6.979 [6.805, 7.379] | 6.852 [6.657, 7.233] | 27.0 | 589.2 | — | ok |
| terrio | 5.00 | 1.304 [1.281, 1.369] | 1.294 [1.237, 1.331] | 5.0 | 75.0 | 34.96 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.82 | 0.06 | skarve | no finite | none | -6.10 |
| skarve-skv | 5.82 | 0.06 | terrio | 6 | 6 | 8.86 |

### moments_coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.74 | — | 0.934 [0.915, 1.001] | 4.7 | 53.0 | 20.28 | ok |
| skarve-skv (P) | 3.97 | 1.070 [0.999, 1.092] | — | 4.8 | 52.9 | 20.12 | ok |
| exact-feature | 8.06 | 2.141 [2.064, 2.309] | 2.060 [1.988, 2.114] | 10.4 | 95.6 | 87.34 | ok |
| exact-raster | 7.78 | 2.086 [1.985, 2.151] | 1.949 [1.919, 2.048] | 11.2 | 95.4 | 87.02 | ok |
| gdal-feature | 7.66 | 2.055 [1.967, 2.075] | 1.926 [1.885, 1.982] | 10.2 | 95.0 | 83.00 | ok |
| gdal-raster | 8.53 | 2.320 [2.158, 2.429] | 2.168 [2.110, 2.231] | 15.4 | 95.6 | 83.14 | ok |
| exactextractr | 27.35 | 7.313 [7.026, 7.816] | 6.891 [6.693, 7.247] | 29.0 | 590.4 | — | ok |
| terrio | 4.71 | 1.313 [1.245, 1.341] | 1.226 [1.160, 1.311] | 9.7 | 76.7 | 34.96 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.17 | 0.06 | skarve | no finite | none | -8.55 |
| skarve-skv | 6.17 | 0.06 | terrio | 9 | 8 | 5.56 |

### moments_landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.18 | — | 1.388 [1.159, 1.407] | 53.2 | 62.7 | 20.21 | ok |
| skarve-skv (P) | 38.34 | 0.720 [0.711, 0.863] | — | 38.3 | 53.1 | 20.27 | ok |
| exact-feature | 73.94 | 1.384 [1.353, 1.405] | 1.926 [1.545, 1.940] | 73.9 | 118.9 | 87.19 | ok |
| exact-raster | 90.79 | 1.708 [1.686, 1.749] | 2.371 [1.925, 2.438] | 90.7 | 128.1 | 87.23 | ok |
| gdal-feature | 68.31 | 1.283 [1.248, 1.293] | 1.775 [1.429, 1.796] | 68.2 | 118.6 | 83.05 | ok |
| gdal-raster | 108.55 | 2.043 [2.006, 2.070] | 2.854 [2.251, 2.884] | 108.5 | 142.0 | 82.89 | ok |
| exactextractr | 414.30 | 7.506 [3.064, 8.199] | 9.914 [3.445, 11.405] | 414.0 | 729.2 | — | ok |
| terrio | 64.92 | 1.214 [1.180, 1.255] | 1.671 [1.367, 1.747] | 64.9 | 103.2 | 34.81 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 435.37 | 10.65 | skarve | 30 | none | -269.34 |
| skarve-skv | 435.37 | 10.65 | terrio | 17 | none | -114.58 |

### moments_landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.01 | — | 1.550 [1.355, 1.647] | 67.9 | 67.8 | 20.14 | ok |
| skarve-skv (P) | 14.90 | 0.645 [0.607, 0.738] | — | 48.9 | 54.6 | 20.14 | ok |
| exact-feature | 90.82 | 3.989 [3.821, 4.179] | 6.004 [5.621, 6.447] | 213.4 | 121.8 | 87.09 | ok |
| exact-raster | 113.00 | 4.871 [4.630, 5.273] | 7.609 [7.062, 7.989] | 283.4 | 127.1 | 87.31 | ok |
| gdal-feature | 78.68 | 3.477 [3.260, 3.626] | 5.245 [4.781, 5.561] | 214.6 | 130.7 | 83.09 | ok |
| gdal-raster | 130.38 | 5.697 [5.460, 5.961] | 8.986 [8.009, 9.215] | 316.6 | 142.1 | 83.35 | ok |
| exactextractr | 415.96 | 16.492 [8.090, 19.385] | 26.259 [12.621, 30.471] | 528.0 | 763.9 | — | ok |
| terrio | 39.88 | 1.709 [1.680, 1.825] | 2.636 [2.466, 2.807] | 86.4 | 104.8 | 34.96 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 225.58 | 10.65 | skarve | 28 | none | -131.42 |
| skarve-skv | 225.58 | 10.65 | terrio | 10 | 10 | 90.22 |

### classes_cover · São Miguel coastal districts, Corine land cover · 1 CPU

Land cover · São Miguel · 6 zones · 1 band · Majority, minority and variety

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 15.82 | — | 1.155 [1.067, 1.201] | 15.8 | 59.8 | 20.11 | ok |
| skarve-skv (P) | 13.94 | 0.866 [0.833, 0.937] | — | 13.9 | 53.6 | 20.18 | ok |
| exact-feature | 90.89 | 5.764 [5.595, 6.140] | 6.497 [6.415, 6.703] | 90.8 | 117.7 | 87.33 | ok |
| exact-raster | 107.62 | 6.807 [6.419, 7.204] | 7.725 [7.593, 7.853] | 107.4 | 127.7 | 87.13 | ok |
| gdal-feature | 97.21 | 6.186 [5.994, 6.492] | 6.951 [6.857, 7.117] | 97.2 | 129.6 | 83.21 | ok |
| gdal-raster | 125.94 | 7.998 [7.537, 8.441] | 9.052 [8.946, 9.116] | 125.9 | 184.0 | 83.08 | ok |
| exactextractr | 236.22 | 15.002 [13.900, 29.764] | 17.020 [15.715, 34.531] | 236.0 | 719.6 | — | ok |
| terrio | 51.98 | 3.275 [3.136, 3.478] | 3.726 [3.691, 3.776] | 51.9 | 97.3 | 34.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 66.12 | 0.18 | skarve | 36 | none | -38.59 |
| skarve-skv | 66.12 | 0.18 | terrio | 2 | 2 | 429.26 |

### classes_cover · São Miguel coastal districts, Corine land cover · 4 CPUs

Land cover · São Miguel · 6 zones · 1 band · Majority, minority and variety

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.85 | — | 1.042 [0.946, 1.087] | 19.9 | 63.4 | 20.26 | ok |
| skarve-skv (P) | 8.63 | 0.960 [0.920, 1.057] | — | 16.5 | 56.0 | 20.14 | ok |
| exact-feature | 112.29 | 12.729 [12.291, 13.349] | 13.074 [12.456, 13.542] | 157.0 | 118.5 | 87.19 | ok |
| exact-raster | 123.99 | 14.006 [13.699, 14.755] | 14.538 [13.814, 14.930] | 205.6 | 121.1 | 87.23 | ok |
| gdal-feature | 110.85 | 12.493 [12.178, 13.272] | 12.750 [12.402, 13.459] | 159.5 | 128.4 | 83.05 | ok |
| gdal-raster | 129.03 | 14.591 [14.183, 15.503] | 15.219 [14.310, 15.687] | 240.9 | 177.3 | 82.98 | ok |
| exactextractr | 242.61 | 27.424 [26.144, 54.136] | 28.918 [25.920, 57.274] | 285.0 | 725.0 | — | ok |
| terrio | 36.91 | 4.309 [4.006, 4.962] | 4.417 [4.162, 4.946] | 61.7 | 122.9 | 34.95 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 49.01 | 0.18 | skarve | 220 | none | -46.81 |
| skarve-skv | 49.01 | 0.18 | terrio | 2 | 2 | 346.68 |

### shares_cover · São Miguel coastal districts, Corine land cover · 1 CPU

Land cover · São Miguel · 6 zones · 1 band · Area share per land-cover code

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.95 | — | 1.082 [1.072, 1.105] | 14.9 | 57.2 | 20.13 | ok |
| skarve-skv (P) | 13.75 | 0.925 [0.905, 0.933] | — | 13.7 | 54.6 | 20.27 | ok |
| exact-feature | 98.65 | 6.567 [6.441, 6.741] | 7.166 [7.043, 7.333] | 98.6 | 118.8 | 87.26 | ok |
| exact-raster | 108.06 | 7.246 [7.153, 7.335] | 7.866 [7.708, 7.961] | 108.0 | 127.9 | 87.39 | ok |
| gdal-feature | 98.10 | 6.596 [6.493, 6.646] | 7.129 [6.950, 7.196] | 98.0 | 127.6 | 83.00 | ok |
| gdal-raster | 125.79 | 8.453 [8.372, 8.534] | 9.145 [9.032, 9.239] | 125.8 | 182.1 | 82.97 | ok |
| exactextractr | 232.59 | 15.401 [14.832, 31.758] | 16.999 [15.866, 33.940] | 233.0 | 726.9 | — | ok |
| terrio | — | — | — | — | — | — | unsupported · Round 0 · NotImplementedError Unsupported full class shares in Terrio 0.15.0 zonal_stats |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 66.12 | 0.18 | skarve | 56 | none | -51.21 |
| skarve-skv | 66.12 | 0.18 | gdal-feature | 1 | 1 | 1,028.92 |

### shares_cover · São Miguel coastal districts, Corine land cover · 4 CPUs

Land cover · São Miguel · 6 zones · 1 band · Area share per land-cover code

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.35 | — | 1.085 [1.024, 1.114] | 20.2 | 64.0 | 20.27 | ok |
| skarve-skv (P) | 8.71 | 0.922 [0.898, 0.977] | — | 16.9 | 56.3 | 20.29 | ok |
| exact-feature | 113.52 | 12.137 [11.848, 12.611] | 13.083 [12.588, 13.637] | 158.4 | 118.6 | 87.16 | ok |
| exact-raster | 124.60 | 13.473 [13.179, 13.831] | 14.278 [13.897, 15.126] | 206.0 | 121.1 | 87.02 | ok |
| gdal-feature | 110.70 | 11.901 [11.737, 12.284] | 12.955 [12.194, 13.307] | 158.9 | 129.3 | 83.15 | ok |
| gdal-raster | 129.05 | 13.820 [13.613, 14.470] | 15.029 [14.492, 15.499] | 239.7 | 181.6 | 83.12 | ok |
| exactextractr | 245.20 | 26.791 [25.825, 51.895] | 29.283 [26.588, 56.530] | 286.0 | 731.8 | — | ok |
| terrio | — | — | — | — | — | — | unsupported · Round 0 · NotImplementedError Unsupported full class shares in Terrio 0.15.0 zonal_stats |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 49.01 | 0.18 | skarve | 76 | none | -40.29 |
| skarve-skv | 49.01 | 0.18 | gdal-feature | 1 | 1 | 1,281.66 |

### weighted_admin · Rwanda night lights, building weights, 416 reporting areas · 1 CPU

Night lights · Rwanda · 416 zones · 1 band · Weighted sum and mean

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 136.06 | — | 1.219 [1.202, 1.247] | 136.0 | 105.5 | 20.15 | ok |
| skarve-skv (P) | 112.07 | 0.820 [0.802, 0.832] | — | 112.1 | 93.6 | 20.27 | ok |
| exact-feature | 350.16 | 2.566 [2.540, 2.581] | 3.127 [3.085, 3.178] | 350.0 | 137.4 | 87.22 | ok |
| exact-raster | 322.96 | 2.354 [2.308, 2.473] | 2.935 [2.828, 3.002] | 322.9 | 191.3 | 87.06 | ok |
| gdal-feature | 282.09 | 2.063 [2.022, 2.093] | 2.516 [2.482, 2.561] | 282.1 | 139.0 | 83.17 | ok |
| gdal-raster | 290.42 | 2.128 [2.073, 2.260] | 2.629 [2.550, 2.781] | 290.3 | 277.6 | 83.10 | ok |
| exactextractr | 827.48 | 6.029 [5.763, 6.691] | 7.518 [7.006, 8.123] | 828.0 | 599.9 | — | ok |
| terrio | 325.26 | 2.389 [2.328, 2.406] | 2.909 [2.855, 2.954] | 325.0 | 165.3 | 34.82 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 144.91 | 2.21 | skarve | 7 | 6 | 186.05 |
| skarve-skv | 144.91 | 2.21 | gdal-feature | 1 | 1 | 2,068.70 |

### weighted_admin · Rwanda night lights, building weights, 416 reporting areas · 4 CPUs

Night lights · Rwanda · 416 zones · 1 band · Weighted sum and mean

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 69.28 | — | 1.363 [1.302, 1.467] | 178.8 | 109.3 | 20.27 | ok |
| skarve-skv (P) | 50.46 | 0.734 [0.682, 0.768] | — | 137.6 | 87.5 | 20.26 | ok |
| exact-feature | 379.29 | 5.494 [5.333, 5.644] | 7.515 [7.187, 7.843] | 403.9 | 141.4 | 87.01 | ok |
| exact-raster | 298.41 | 4.317 [4.180, 4.471] | 5.953 [5.646, 6.197] | 355.3 | 150.0 | 87.04 | ok |
| gdal-feature | 296.54 | 4.281 [4.157, 4.484] | 5.909 [5.573, 6.151] | 309.0 | 149.0 | 83.08 | ok |
| gdal-raster | 282.72 | 4.146 [3.960, 4.306] | 5.769 [5.339, 5.880] | 341.4 | 258.6 | 83.18 | ok |
| exactextractr | 861.92 | 12.112 [11.626, 13.914] | 17.508 [15.742, 18.710] | 889.0 | 613.5 | — | ok |
| terrio | 147.36 | 2.131 [2.037, 2.208] | 2.985 [2.733, 3.111] | 501.2 | 194.3 | 34.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 80.82 | 2.21 | skarve | 5 | 5 | 163.82 |
| skarve-skv | 80.82 | 2.21 | terrio | 1 | 1 | 1,186.21 |

### weighted_boxes · Rwanda night lights, building weights, 4,096 rectangles · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Weighted sum and mean

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 121.63 | — | 1.268 [1.252, 1.277] | 121.6 | 107.9 | 20.27 | ok |
| skarve-skv (P) | 95.60 | 0.789 [0.783, 0.799] | — | 95.5 | 83.1 | 20.13 | ok |
| exact-feature | 528.55 | 4.334 [4.252, 4.394] | 5.534 [5.412, 5.570] | 528.4 | 147.6 | 87.08 | ok |
| exact-raster | 305.65 | 2.514 [2.501, 2.541] | 3.198 [3.182, 3.211] | 305.6 | 192.5 | 87.07 | ok |
| gdal-feature | 102.98 | 0.844 [0.834, 0.859] | 1.076 [1.057, 1.090] | 102.9 | 144.9 | 83.00 | ok |
| gdal-raster | 140.06 | 1.153 [1.090, 1.206] | 1.457 [1.337, 1.530] | 140.0 | 278.0 | 83.06 | ok |
| exactextractr | 3,738.35 | 30.907 [28.201, 32.891] | 39.379 [35.895, 41.135] | 3,736.0 | 1,049.7 | — | ok |
| terrio | 196.66 | 1.623 [1.602, 1.634] | 2.056 [2.036, 2.080] | 196.6 | 185.5 | 34.82 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 144.91 | 2.21 | skarve | 6 | 6 | 186.58 |
| skarve-skv | 144.91 | 2.21 | gdal-feature | 20 | none | -53.75 |

### weighted_boxes · Rwanda night lights, building weights, 4,096 rectangles · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Weighted sum and mean

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 61.06 | — | 1.458 [1.440, 1.484] | 171.9 | 120.0 | 20.20 | ok |
| skarve-skv (P) | 41.88 | 0.686 [0.674, 0.694] | — | 136.5 | 88.4 | 20.11 | ok |
| exact-feature | 611.51 | 9.991 [9.900, 10.155] | 14.654 [14.200, 14.726] | 631.2 | 155.8 | 87.20 | ok |
| exact-raster | 289.71 | 4.769 [4.697, 4.856] | 6.904 [6.840, 7.087] | 342.5 | 171.1 | 87.11 | ok |
| gdal-feature | 131.99 | 2.162 [2.108, 2.214] | 3.149 [3.077, 3.239] | 143.1 | 150.3 | 83.29 | ok |
| gdal-raster | 110.82 | 1.815 [1.769, 1.843] | 2.646 [2.604, 2.689] | 184.9 | 259.2 | 83.05 | ok |
| exactextractr | 3,688.06 | 60.405 [55.296, 65.583] | 88.152 [80.277, 95.711] | 3,747.0 | 1,079.7 | — | ok |
| terrio | 91.78 | 1.503 [1.462, 1.595] | 2.193 [2.091, 2.305] | 288.5 | 201.5 | 34.96 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 80.82 | 2.21 | skarve | 5 | 5 | 169.04 |
| skarve-skv | 80.82 | 2.21 | terrio | 2 | 2 | 577.18 |

## Four lower weighted percentiles · [percentiles](../data/rc/public/metrics/measured/percentiles)

AMD EPYC 7763 64-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/60cf4afec05579c2dedfa08b7816a4db5afb8881)

[Workflow 52090221855](https://github.com/FlorentCf/skarve/actions/runs/52090221855) · [Measured build and worker](../data/rc/public/metrics/receipt.json)

### ranks_three · Djibouti population within 3 km · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.97 | — | 11.865 [11.360, 12.644] | 28.9 | 63.5 | 14.87 | ok |
| skarve-skv (P) | 2.44 | 0.084 [0.079, 0.088] | — | 2.4 | 51.9 | 14.88 | ok |
| cogzilla | 16.88 | — | — | 16.9 | 252.7 | 208.40 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 13.30 | 0.456 [0.453, 0.463] | 5.420 [5.177, 5.847] | 13.3 | 98.1 | 84.04 | ok |
| exact-feature-shares | 13.54 | 0.464 [0.457, 0.471] | 5.540 [5.256, 5.947] | 13.5 | 98.2 | 84.12 | ok |
| exact-raster-pixels | 41.79 | 1.445 [1.431, 1.926] | 17.603 [16.381, 22.287] | 41.7 | 134.5 | 84.20 | ok |
| exact-raster-shares | 54.07 | 1.718 [1.517, 1.880] | 20.431 [17.337, 22.327] | 54.1 | 134.4 | 84.19 | ok |
| gdal-feature-pixels | 13.26 | 0.456 [0.452, 0.462] | 5.432 [5.175, 5.825] | 13.2 | 97.2 | 80.53 | ok |
| gdal-feature-shares | 13.46 | 0.462 [0.455, 0.471] | 5.540 [5.206, 5.937] | 13.4 | 97.1 | 80.61 | ok |
| gdal-raster-pixels | 86.47 | 2.980 [2.906, 3.006] | 35.274 [33.530, 35.602] | 86.4 | 169.9 | 80.55 | ok |
| gdal-raster-shares | 86.70 | 2.984 [2.920, 3.003] | 35.336 [33.253, 35.768] | 86.6 | 169.8 | 80.59 | ok |
| exactextractr-cdf | 27.39 | 0.941 [0.932, 0.950] | 11.215 [10.596, 12.000] | 27.0 | 587.2 | — | ok |
| terra-latest-grid-cdf | 25.99 | 0.894 [0.881, 0.944] | 10.702 [10.326, 11.355] | 26.0 | 244.1 | — | ok |
| geos-cdf | 12.35 | 0.425 [0.423, 0.430] | 5.018 [4.836, 5.363] | 12.3 | 75.2 | 61.58 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 429.19 | 8.50 | skarve | 17 | none | -79.01 |
| skarve-skv | 429.19 | 8.50 | geos-cdf | 44 | none | -298.10 |

### ranks_three · Djibouti population within 3 km · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 29.13 | — | 12.012 [11.641, 12.297] | 29.5 | 57.1 | 14.87 | ok |
| skarve-skv (P) | 2.43 | 0.083 [0.081, 0.086] | — | 2.8 | 51.1 | 14.88 | ok |
| cogzilla | 17.03 | — | — | 17.3 | 251.7 | 206.32 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 13.23 | 0.455 [0.453, 0.458] | 5.487 [5.307, 5.568] | 13.2 | 98.1 | 84.13 | ok |
| exact-feature-shares | 13.47 | 0.465 [0.461, 0.509] | 5.562 [5.341, 6.392] | 13.5 | 98.3 | 84.14 | ok |
| exact-raster-pixels | 22.53 | 0.774 [0.747, 0.889] | 9.338 [8.881, 10.114] | 65.7 | 142.6 | 84.27 | ok |
| exact-raster-shares | 22.19 | 0.767 [0.749, 1.062] | 9.210 [9.045, 12.610] | 65.9 | 144.1 | 84.09 | ok |
| gdal-feature-pixels | 13.27 | 0.456 [0.454, 0.523] | 5.561 [5.343, 6.280] | 13.3 | 96.9 | 80.41 | ok |
| gdal-feature-shares | 13.35 | 0.461 [0.456, 0.503] | 5.551 [5.324, 6.295] | 13.4 | 96.9 | 80.49 | ok |
| gdal-raster-pixels | 58.42 | 2.018 [1.939, 2.309] | 24.160 [23.234, 28.100] | 163.1 | 177.9 | 80.57 | ok |
| gdal-raster-shares | 56.95 | 1.952 [1.921, 2.028] | 23.504 [23.031, 23.989] | 166.3 | 178.0 | 80.58 | ok |
| exactextractr-cdf | 27.16 | 0.935 [0.929, 0.944] | 11.156 [10.880, 11.539] | 27.0 | 586.8 | — | ok |
| terra-latest-grid-cdf | 26.22 | 0.903 [0.892, 0.958] | 10.940 [10.413, 11.416] | 26.0 | 244.0 | — | ok |
| geos-cdf | 12.63 | 0.435 [0.431, 0.436] | 5.187 [5.023, 5.337] | 13.7 | 75.3 | 61.61 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.26 | 8.50 | skarve | 10 | 10 | 85.90 |
| skarve-skv | 261.26 | 8.50 | geos-cdf | 26 | none | -128.25 |

### ranks_thirty · Djibouti population within 30 km · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 95.67 | — | 12.091 [11.717, 12.323] | 95.6 | 73.3 | 14.87 | ok |
| skarve-skv (P) | 7.94 | 0.083 [0.081, 0.085] | — | 7.9 | 55.2 | 14.98 | ok |
| cogzilla | 66.41 | — | — | 66.4 | 306.4 | 206.25 | different definition · Ground-area rank with midpoint at exact crossings · up to 4 values outside the reference gate · max scaled error 0.000272 |
| exact-feature-pixels | 58.66 | 0.613 [0.605, 0.623] | 7.468 [7.251, 7.531] | 58.6 | 115.7 | 84.20 | ok |
| exact-feature-shares | 81.02 | 0.845 [0.791, 0.859] | 10.090 [9.628, 10.445] | 81.0 | 118.7 | 84.34 | ok |
| exact-raster-pixels | 70.48 | 0.735 [0.711, 0.753] | 8.931 [8.424, 9.112] | 70.5 | 140.2 | 84.09 | ok |
| exact-raster-shares | 84.14 | 0.880 [0.869, 0.938] | 10.663 [10.503, 11.010] | 84.1 | 143.3 | 84.00 | ok |
| gdal-feature-pixels | 70.08 | 0.733 [0.722, 0.737] | 8.866 [8.643, 8.927] | 70.0 | 123.9 | 80.71 | ok |
| gdal-feature-shares | 81.80 | 0.856 [0.843, 0.867] | 10.300 [10.213, 10.446] | 81.7 | 125.6 | 80.55 | ok |
| gdal-raster-pixels | 113.49 | 1.185 [1.167, 1.204] | 14.354 [14.112, 14.517] | 113.5 | 178.6 | 80.38 | ok |
| gdal-raster-shares | 113.97 | 1.191 [1.157, 1.324] | 14.351 [13.959, 15.621] | 113.9 | 183.6 | 80.53 | ok |
| exactextractr-cdf | 79.00 | 0.810 [0.772, 2.717] | 9.945 [9.308, 31.725] | 79.0 | 555.3 | — | ok |
| terra-latest-grid-cdf | 357.52 | 3.744 [3.629, 4.552] | 44.491 [43.488, 54.751] | 358.0 | 324.1 | — | ok |
| geos-cdf | 55.43 | 0.572 [0.510, 0.586] | 6.962 [6.136, 7.003] | 55.4 | 96.0 | 61.60 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 429.19 | 8.50 | skarve | 5 | 5 | 714.21 |
| skarve-skv | 429.19 | 8.50 | geos-cdf | 10 | 9 | 165.41 |

### ranks_thirty · Djibouti population within 30 km · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 97.50 | — | 12.180 [11.826, 12.337] | 97.9 | 68.9 | 14.98 | ok |
| skarve-skv (P) | 8.02 | 0.082 [0.081, 0.085] | — | 8.4 | 53.5 | 14.98 | ok |
| cogzilla | 51.59 | — | — | 85.0 | 347.0 | 206.31 | different definition · Ground-area rank with midpoint at exact crossings · up to 4 values outside the reference gate · max scaled error 0.000272 |
| exact-feature-pixels | 38.98 | 0.400 [0.391, 0.418] | 4.866 [4.725, 5.066] | 65.7 | 127.3 | 84.05 | ok |
| exact-feature-shares | 63.57 | 0.651 [0.638, 0.658] | 7.876 [7.730, 8.032] | 90.3 | 130.9 | 84.19 | ok |
| exact-raster-pixels | 39.44 | 0.405 [0.399, 0.418] | 4.934 [4.878, 4.983] | 83.2 | 151.7 | 83.88 | ok |
| exact-raster-shares | 64.60 | 0.664 [0.649, 0.679] | 7.953 [7.840, 8.235] | 108.4 | 150.3 | 84.15 | ok |
| gdal-feature-pixels | 49.76 | 0.509 [0.504, 0.524] | 6.218 [6.139, 6.329] | 77.1 | 138.0 | 80.53 | ok |
| gdal-feature-shares | 69.97 | 0.719 [0.710, 0.742] | 8.779 [8.534, 8.879] | 97.2 | 143.2 | 80.61 | ok |
| gdal-raster-pixels | 84.53 | 0.872 [0.855, 0.877] | 10.550 [10.336, 10.666] | 194.0 | 183.9 | 80.59 | ok |
| gdal-raster-shares | 100.06 | 1.023 [1.008, 1.058] | 12.516 [12.176, 12.763] | 202.4 | 193.0 | 80.52 | ok |
| exactextractr-cdf | 66.36 | 0.672 [0.658, 2.531] | 8.384 [7.964, 28.705] | 94.0 | 572.5 | — | ok |
| terra-latest-grid-cdf | 355.44 | 3.664 [3.582, 4.429] | 44.458 [43.458, 54.913] | 355.0 | 321.4 | — | ok |
| geos-cdf | 38.34 | 0.393 [0.389, 0.399] | 4.798 [4.722, 4.920] | 91.9 | 109.9 | 61.51 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.26 | 8.50 | skarve | 3 | 3 | 902.26 |
| skarve-skv | 261.26 | 8.50 | geos-cdf | 9 | 9 | 138.06 |

### ranks_drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 102.26 | — | 5.969 [5.811, 6.120] | 102.2 | 70.6 | 14.88 | ok |
| skarve-skv (P) | 17.12 | 0.168 [0.163, 0.172] | — | 17.1 | 55.3 | 14.98 | ok |
| cogzilla | 93.09 | — | — | 93.1 | 269.1 | 206.54 | different definition · Ground-area rank with midpoint at exact crossings · up to 2 values outside the reference gate · max scaled error 0.000112 |
| exact-feature-pixels | 63.32 | 0.617 [0.611, 0.625] | 3.709 [3.634, 3.789] | 62.9 | 108.0 | 84.11 | ok |
| exact-feature-shares | 62.17 | 0.607 [0.603, 0.614] | 3.680 [3.556, 3.726] | 62.1 | 108.1 | 84.08 | ok |
| exact-raster-pixels | 63.53 | 0.624 [0.605, 0.746] | 3.735 [3.638, 4.378] | 62.9 | 138.8 | 83.97 | ok |
| exact-raster-shares | 72.19 | 0.703 [0.692, 0.800] | 4.312 [4.171, 4.781] | 72.1 | 137.6 | 83.98 | ok |
| gdal-feature-pixels | 66.23 | 0.651 [0.638, 0.661] | 3.847 [3.773, 3.992] | 66.2 | 108.2 | 80.57 | ok |
| gdal-feature-shares | 69.36 | 0.676 [0.639, 0.707] | 4.016 [3.899, 4.132] | 69.3 | 108.8 | 80.40 | ok |
| gdal-raster-pixels | 106.65 | 1.040 [1.004, 1.075] | 6.230 [5.897, 6.372] | 106.6 | 174.0 | 80.61 | ok |
| gdal-raster-shares | 112.35 | 1.098 [1.096, 1.108] | 6.632 [6.417, 6.734] | 112.3 | 174.8 | 80.71 | ok |
| exactextractr-cdf | 101.49 | 0.994 [0.944, 1.057] | 5.956 [5.666, 6.505] | 101.0 | 639.0 | — | ok |
| terra-latest-grid-cdf | 212.12 | 2.091 [2.045, 2.332] | 12.546 [12.110, 14.160] | 212.0 | 296.0 | — | ok |
| geos-cdf | 60.01 | 0.588 [0.582, 0.592] | 3.511 [3.442, 3.618] | 59.9 | 91.7 | 61.66 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 429.19 | 8.50 | skarve | 6 | 6 | 683.37 |
| skarve-skv | 429.19 | 8.50 | geos-cdf | 11 | 10 | 135.00 |

### ranks_drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 103.52 | — | 6.291 [6.253, 6.329] | 103.9 | 69.7 | 14.98 | ok |
| skarve-skv (P) | 16.45 | 0.159 [0.158, 0.160] | — | 18.2 | 55.3 | 14.97 | ok |
| cogzilla | 96.52 | — | — | 96.8 | 264.1 | 206.18 | different definition · Ground-area rank with midpoint at exact crossings · up to 2 values outside the reference gate · max scaled error 0.000112 |
| exact-feature-pixels | 60.55 | 0.583 [0.536, 0.609] | 3.670 [3.398, 3.816] | 60.6 | 118.3 | 84.16 | ok |
| exact-feature-shares | 64.84 | 0.629 [0.605, 0.671] | 3.942 [3.812, 4.179] | 64.8 | 118.2 | 84.12 | ok |
| exact-raster-pixels | 42.01 | 0.406 [0.404, 0.416] | 2.568 [2.556, 2.610] | 86.2 | 144.1 | 84.02 | ok |
| exact-raster-shares | 49.91 | 0.483 [0.470, 0.490] | 3.035 [2.982, 3.117] | 93.2 | 145.8 | 83.93 | ok |
| gdal-feature-pixels | 59.90 | 0.579 [0.575, 0.648] | 3.661 [3.620, 4.062] | 60.0 | 120.6 | 80.57 | ok |
| gdal-feature-shares | 66.92 | 0.639 [0.631, 0.689] | 4.138 [3.974, 4.322] | 67.0 | 120.4 | 80.59 | ok |
| gdal-raster-pixels | 75.80 | 0.734 [0.723, 0.764] | 4.623 [4.588, 4.807] | 177.6 | 181.6 | 80.69 | ok |
| gdal-raster-shares | 81.52 | 0.791 [0.779, 0.835] | 5.031 [4.900, 5.222] | 183.1 | 182.2 | 80.55 | ok |
| exactextractr-cdf | 81.19 | 0.775 [0.747, 0.801] | 4.954 [4.707, 5.072] | 108.0 | 653.4 | — | ok |
| terra-latest-grid-cdf | 212.71 | 2.031 [2.015, 2.271] | 13.104 [12.696, 14.266] | 212.0 | 295.5 | — | ok |
| geos-cdf | 30.51 | 0.294 [0.292, 0.306] | 1.868 [1.844, 1.912] | 84.2 | 107.2 | 61.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.26 | 8.50 | skarve | 4 | 4 | 875.67 |
| skarve-skv | 261.26 | 8.50 | geos-cdf | 19 | none | -69.88 |

### ranks_retail · 256 overlapping proxy store catchments · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 142.57 | — | 2.409 [2.406, 2.418] | 142.6 | 78.1 | 14.88 | ok |
| skarve-skv (P) | 58.99 | 0.415 [0.413, 0.416] | — | 59.0 | 57.4 | 14.97 | ok |
| cogzilla | 256.35 | — | — | 256.3 | 273.7 | 206.47 | different definition · Ground-area rank with midpoint at exact crossings · up to 26 values outside the reference gate · max scaled error 0.00498 |
| exact-feature-pixels | 201.60 | 1.410 [1.389, 1.429] | 3.400 [3.350, 3.443] | 201.5 | 133.1 | 84.36 | ok |
| exact-feature-shares | 317.92 | 2.234 [2.223, 2.249] | 5.390 [5.341, 5.424] | 317.8 | 132.8 | 83.94 | ok |
| exact-raster-pixels | 185.55 | 1.308 [1.238, 1.322] | 3.149 [2.991, 3.189] | 185.5 | 147.1 | 84.17 | ok |
| exact-raster-shares | 306.01 | 2.152 [2.135, 2.171] | 5.188 [5.145, 5.227] | 306.0 | 183.0 | 84.24 | ok |
| gdal-feature-pixels | 262.24 | 1.837 [1.821, 1.854] | 4.425 [4.378, 4.464] | 262.2 | 132.2 | 80.48 | ok |
| gdal-feature-shares | 345.99 | 2.430 [2.423, 2.442] | 5.854 [5.837, 5.895] | 345.9 | 132.2 | 80.71 | ok |
| gdal-raster-pixels | 258.23 | 1.809 [1.793, 1.886] | 4.382 [4.321, 4.538] | 258.2 | 207.2 | 80.44 | ok |
| gdal-raster-shares | 387.26 | 2.722 [2.705, 2.754] | 6.565 [6.522, 6.625] | 387.1 | 225.1 | 80.62 | ok |
| exactextractr-cdf | 467.56 | 3.301 [3.158, 5.131] | 7.949 [7.654, 12.348] | 467.0 | 740.0 | — | ok |
| terra-latest-grid-cdf | 3,652.21 | 25.690 [24.953, 26.100] | 61.866 [60.208, 62.703] | 3,651.0 | 396.3 | — | ok |
| geos-cdf | 149.93 | 1.053 [1.050, 1.058] | 2.540 [2.535, 2.561] | 149.9 | 146.3 | 61.51 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 429.19 | 8.50 | skarve | 6 | 6 | 656.04 |
| skarve-skv | 429.19 | 8.50 | geos-cdf | 5 | 5 | 784.17 |

### ranks_retail · 256 overlapping proxy store catchments · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 88.25 | — | 2.341 [2.217, 2.446] | 247.0 | 122.4 | 14.98 | ok |
| skarve-skv (P) | 37.78 | 0.427 [0.409, 0.451] | — | 71.8 | 68.3 | 14.97 | ok |
| cogzilla | 254.85 | — | — | 255.2 | 273.0 | 206.45 | different definition · Ground-area rank with midpoint at exact crossings · up to 26 values outside the reference gate · max scaled error 0.00498 |
| exact-feature-pixels | 198.71 | 2.273 [2.167, 2.375] | 5.291 [5.158, 5.362] | 199.0 | 139.9 | 84.13 | ok |
| exact-feature-shares | 318.82 | 3.608 [3.556, 3.823] | 8.495 [8.288, 8.617] | 319.2 | 136.7 | 84.25 | ok |
| exact-raster-pixels | 154.51 | 1.757 [1.700, 1.840] | 4.084 [4.052, 4.197] | 198.7 | 158.0 | 84.06 | ok |
| exact-raster-shares | 289.34 | 3.284 [3.150, 3.465] | 7.681 [7.544, 7.728] | 333.2 | 190.2 | 84.26 | ok |
| gdal-feature-pixels | 261.78 | 2.980 [2.887, 3.111] | 6.926 [6.806, 7.068] | 262.3 | 135.7 | 80.46 | ok |
| gdal-feature-shares | 349.97 | 3.962 [3.784, 4.213] | 9.267 [9.078, 9.442] | 350.5 | 147.8 | 80.71 | ok |
| gdal-raster-pixels | 257.92 | 2.930 [2.777, 3.087] | 6.808 [6.680, 6.987] | 359.6 | 204.2 | 80.41 | ok |
| gdal-raster-shares | 378.11 | 4.315 [4.075, 4.521] | 10.036 [9.776, 10.150] | 479.5 | 237.2 | 80.50 | ok |
| exactextractr-cdf | 456.34 | 5.171 [4.834, 7.869] | 12.249 [11.665, 18.063] | 501.0 | 779.2 | — | ok |
| terra-latest-grid-cdf | 3,638.56 | 42.051 [39.350, 42.745] | 95.046 [93.564, 98.425] | 3,639.0 | 390.2 | — | ok |
| geos-cdf | 69.08 | 0.811 [0.770, 0.826] | 1.831 [1.774, 1.962] | 218.5 | 155.9 | 61.59 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.26 | 8.50 | skarve | 6 | 5 | 395.24 |
| skarve-skv | 261.26 | 8.50 | geos-cdf | 9 | 8 | 165.92 |

### ranks_hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 191.64 | — | 1.623 [1.603, 1.637] | 191.6 | 94.0 | 14.98 | ok |
| skarve-skv (P) | 118.73 | 0.616 [0.611, 0.624] | — | 118.7 | 61.7 | 14.88 | ok |
| cogzilla | 598.29 | — | — | 598.2 | 285.4 | 206.57 | different definition · Ground-area rank with midpoint at exact crossings · up to 10 values outside the reference gate · max scaled error 0.0046 |
| exact-feature-pixels | 548.66 | 2.841 [2.797, 2.877] | 4.615 [4.573, 4.670] | 548.6 | 143.1 | 84.27 | ok |
| exact-feature-shares | 737.02 | 3.815 [3.737, 3.905] | 6.214 [6.065, 6.288] | 736.9 | 142.9 | 84.27 | ok |
| exact-raster-pixels | 439.99 | 2.291 [2.248, 2.317] | 3.713 [3.612, 3.746] | 439.9 | 160.1 | 84.22 | ok |
| exact-raster-shares | 637.61 | 3.329 [3.278, 3.376] | 5.376 [5.347, 5.433] | 637.5 | 216.2 | 83.96 | ok |
| gdal-feature-pixels | 557.72 | 2.903 [2.843, 2.928] | 4.695 [4.666, 4.720] | 557.6 | 139.1 | 80.77 | ok |
| gdal-feature-shares | 692.68 | 3.601 [3.542, 3.626] | 5.850 [5.814, 5.871] | 692.6 | 135.4 | 80.53 | ok |
| gdal-raster-pixels | 568.58 | 2.945 [2.901, 2.994] | 4.755 [4.742, 4.857] | 568.5 | 226.5 | 80.62 | ok |
| gdal-raster-shares | 758.72 | 3.936 [3.879, 3.976] | 6.386 [6.348, 6.422] | 758.6 | 276.3 | 80.45 | ok |
| exactextractr-cdf | 2,294.00 | 11.849 [11.411, 13.062] | 19.368 [18.326, 21.226] | 2,294.0 | 693.6 | — | ok |
| terra-latest-grid-cdf | 21,713.81 | 113.100 [110.814, 113.937] | 182.966 [181.863, 184.080] | 21,711.0 | 429.6 | — | ok |
| geos-cdf | 299.03 | 1.553 [1.522, 1.579] | 2.509 [2.483, 2.550] | 299.0 | 153.3 | 61.52 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 429.19 | 8.50 | skarve | 6 | 6 | 530.77 |
| skarve-skv | 429.19 | 8.50 | geos-cdf | 3 | 3 | 1,905.51 |

### ranks_hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 175.09 | — | 3.706 [3.323, 3.753] | 626.2 | 129.2 | 14.88 | ok |
| skarve-skv (P) | 47.24 | 0.270 [0.266, 0.301] | — | 162.2 | 69.3 | 14.88 | ok |
| cogzilla | 587.75 | — | — | 588.1 | 286.7 | 206.33 | different definition · Ground-area rank with midpoint at exact crossings · up to 10 values outside the reference gate · max scaled error 0.0046 |
| exact-feature-pixels | 559.24 | 3.194 [3.081, 3.229] | 11.847 [10.471, 11.968] | 561.4 | 158.5 | 84.21 | ok |
| exact-feature-shares | 747.39 | 4.265 [4.148, 4.349] | 15.878 [14.045, 16.078] | 749.5 | 153.2 | 84.29 | ok |
| exact-raster-pixels | 403.96 | 2.302 [2.226, 2.351] | 8.537 [7.560, 8.630] | 448.4 | 169.6 | 83.93 | ok |
| exact-raster-shares | 619.47 | 3.547 [3.419, 3.574] | 13.108 [11.644, 13.281] | 664.4 | 222.2 | 84.23 | ok |
| gdal-feature-pixels | 580.45 | 3.328 [3.191, 3.365] | 12.293 [11.082, 12.474] | 583.6 | 158.4 | 80.49 | ok |
| gdal-feature-shares | 707.88 | 4.051 [3.917, 4.113] | 14.986 [13.342, 15.216] | 711.2 | 157.1 | 80.70 | ok |
| gdal-raster-pixels | 567.15 | 3.252 [3.100, 3.304] | 11.960 [10.715, 12.227] | 668.2 | 223.2 | 80.56 | ok |
| gdal-raster-shares | 770.23 | 4.396 [4.235, 4.467] | 16.366 [14.426, 16.546] | 872.9 | 273.3 | 80.44 | ok |
| exactextractr-cdf | 2,322.32 | 12.811 [12.356, 14.380] | 47.949 [43.462, 53.461] | 2,325.0 | 703.3 | — | ok |
| terra-latest-grid-cdf | 21,696.89 | 124.010 [119.151, 125.400] | 458.815 [409.635, 462.370] | 21,696.0 | 428.9 | — | ok |
| geos-cdf | 151.87 | 0.872 [0.839, 0.890] | 3.234 [2.817, 3.282] | 501.2 | 159.3 | 61.81 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.26 | 8.50 | skarve | 3 | 2 | 1,399.74 |
| skarve-skv | 261.26 | 8.50 | geos-cdf | 3 | 3 | 1,099.83 |

### ranks_admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.49 | — | 0.962 [0.949, 0.978] | 55.4 | 57.2 | 14.98 | ok |
| skarve-skv (P) | 57.57 | 1.039 [1.022, 1.054] | — | 57.5 | 57.9 | 14.97 | ok |
| cogzilla | 120.63 | — | — | 120.5 | 248.1 | 206.46 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 94.24 | 1.691 [1.674, 1.727] | 1.639 [1.620, 1.651] | 94.2 | 96.5 | 84.09 | ok |
| exact-feature-shares | 99.77 | 1.799 [1.780, 1.816] | 1.734 [1.719, 1.745] | 99.7 | 96.3 | 84.01 | ok |
| exact-raster-pixels | 70.61 | 1.269 [1.255, 1.277] | 1.224 [1.213, 1.234] | 70.6 | 99.5 | 84.17 | ok |
| exact-raster-shares | 75.31 | 1.360 [1.348, 1.373] | 1.307 [1.302, 1.319] | 75.3 | 101.2 | 83.99 | ok |
| gdal-feature-pixels | 72.06 | 1.300 [1.280, 1.312] | 1.253 [1.240, 1.262] | 72.0 | 94.4 | 80.73 | ok |
| gdal-feature-shares | 74.69 | 1.349 [1.320, 1.360] | 1.295 [1.287, 1.302] | 74.6 | 94.2 | 80.72 | ok |
| gdal-raster-pixels | 70.69 | 1.279 [1.255, 1.289] | 1.229 [1.221, 1.238] | 70.7 | 97.4 | 80.45 | ok |
| gdal-raster-shares | 74.41 | 1.337 [1.322, 1.359] | 1.291 [1.284, 1.301] | 74.4 | 98.9 | 80.64 | ok |
| exactextractr-cdf | 446.10 | 8.050 [7.910, 8.170] | 7.750 [7.657, 7.951] | 446.0 | 606.4 | — | ok |
| terra-latest-grid-cdf | 325.31 | 5.903 [5.764, 5.974] | 5.673 [5.611, 5.689] | 325.0 | 261.3 | — | ok |
| geos-cdf | 35.35 | 0.639 [0.628, 0.642] | 0.612 [0.609, 0.619] | 35.3 | 74.2 | 61.87 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.65 | 0.12 | skarve | no finite | none | -29.45 |
| skarve-skv | 7.65 | 0.12 | geos-cdf | no finite | none | -297.12 |

### ranks_admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.90 | — | 1.109 [1.027, 1.172] | 75.8 | 62.5 | 14.98 | ok |
| skarve-skv (P) | 30.62 | 0.902 [0.853, 0.973] | — | 65.9 | 62.8 | 14.91 | ok |
| cogzilla | 119.22 | — | — | 119.6 | 247.1 | 206.55 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 93.76 | 2.716 [2.618, 3.084] | 3.074 [3.015, 3.170] | 93.8 | 96.5 | 84.12 | ok |
| exact-feature-shares | 98.91 | 2.817 [2.755, 3.327] | 3.240 [3.136, 3.326] | 98.9 | 96.5 | 84.13 | ok |
| exact-raster-pixels | 70.17 | 2.058 [1.954, 2.310] | 2.298 [2.219, 2.373] | 70.2 | 99.4 | 84.08 | ok |
| exact-raster-shares | 75.75 | 2.252 [2.123, 2.519] | 2.497 [2.447, 2.570] | 75.8 | 101.4 | 84.14 | ok |
| gdal-feature-pixels | 72.46 | 2.080 [2.025, 2.417] | 2.371 [2.287, 2.443] | 72.5 | 94.3 | 80.70 | ok |
| gdal-feature-shares | 75.09 | 2.142 [2.104, 2.464] | 2.452 [2.395, 2.510] | 75.1 | 94.2 | 80.78 | ok |
| gdal-raster-pixels | 70.63 | 2.041 [1.980, 2.318] | 2.306 [2.261, 2.382] | 70.6 | 97.6 | 80.68 | ok |
| gdal-raster-shares | 73.88 | 2.126 [2.064, 2.412] | 2.413 [2.332, 2.478] | 73.9 | 98.7 | 80.42 | ok |
| exactextractr-cdf | 443.42 | 12.970 [12.427, 14.777] | 14.773 [14.295, 14.988] | 443.0 | 606.2 | — | ok |
| terra-latest-grid-cdf | 326.26 | 9.544 [9.122, 10.892] | 10.838 [10.581, 10.984] | 326.0 | 260.2 | — | ok |
| geos-cdf | 18.07 | 0.517 [0.506, 0.591] | 0.593 [0.569, 0.607] | 55.2 | 75.0 | 61.49 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.78 | 0.12 | skarve | 2 | 4 | 28.18 |
| skarve-skv | 7.78 | 0.12 | geos-cdf | no finite | none | -175.15 |

### ranks_boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 122.11 | — | 1.181 [1.178, 1.208] | 122.0 | 87.4 | 14.98 | ok |
| skarve-skv (P) | 102.55 | 0.847 [0.828, 0.849] | — | 102.5 | 66.4 | 14.88 | ok |
| cogzilla | 744.73 | — | — | 744.5 | 295.0 | 206.68 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 523.47 | 4.301 [4.248, 4.350] | 5.121 [5.080, 5.126] | 523.4 | 152.0 | 84.07 | ok |
| exact-feature-shares | 574.39 | 4.704 [4.641, 4.757] | 5.598 [5.509, 5.660] | 574.3 | 131.8 | 83.90 | ok |
| exact-raster-pixels | 397.82 | 3.280 [3.229, 3.303] | 3.882 [3.873, 3.930] | 397.7 | 168.2 | 84.09 | ok |
| exact-raster-shares | 430.34 | 3.539 [3.506, 3.573] | 4.197 [4.174, 4.264] | 430.2 | 170.7 | 84.03 | ok |
| gdal-feature-pixels | 566.68 | 4.639 [4.605, 4.682] | 5.529 [5.460, 5.593] | 566.6 | 148.5 | 80.51 | ok |
| gdal-feature-shares | 436.18 | 3.584 [3.515, 3.607] | 4.253 [4.221, 4.299] | 436.1 | 126.6 | 80.49 | ok |
| gdal-raster-pixels | 593.13 | 4.863 [4.807, 4.928] | 5.800 [5.701, 5.826] | 593.1 | 242.5 | 80.43 | ok |
| gdal-raster-shares | 473.41 | 3.906 [3.848, 3.948] | 4.629 [4.588, 4.679] | 473.4 | 214.1 | 80.49 | ok |
| exactextractr-cdf | 4,106.57 | 33.533 [32.948, 34.020] | 39.885 [39.391, 40.407] | 4,106.0 | 813.6 | — | ok |
| terra-latest-grid-cdf | 8,647.60 | 70.907 [70.077, 71.926] | 84.307 [83.474, 84.940] | 8,646.0 | 756.8 | — | ok |
| geos-cdf | 127.73 | 1.051 [1.037, 1.063] | 1.246 [1.238, 1.261] | 127.7 | 163.8 | 61.76 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 144.91 | 2.21 | skarve | 8 | 8 | 107.89 |
| skarve-skv | 144.91 | 2.21 | geos-cdf | 6 | 6 | 196.96 |

### ranks_boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 60.81 | — | 1.283 [1.227, 1.293] | 206.7 | 97.4 | 14.86 | ok |
| skarve-skv (P) | 47.42 | 0.780 [0.773, 0.815] | — | 160.2 | 72.8 | 14.97 | ok |
| cogzilla | 751.89 | — | — | 752.2 | 300.5 | 206.62 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 584.35 | 9.657 [9.448, 9.857] | 12.281 [11.974, 12.375] | 592.1 | 160.1 | 84.13 | ok |
| exact-feature-shares | 610.01 | 10.051 [9.969, 10.272] | 12.907 [12.512, 12.932] | 617.4 | 143.2 | 84.05 | ok |
| exact-raster-pixels | 381.15 | 6.321 [6.199, 6.433] | 7.978 [7.790, 8.083] | 407.7 | 168.2 | 83.93 | ok |
| exact-raster-shares | 419.82 | 6.988 [6.814, 7.043] | 8.800 [8.652, 8.914] | 448.8 | 170.8 | 83.95 | ok |
| gdal-feature-pixels | 612.47 | 10.126 [9.933, 10.265] | 12.848 [12.563, 13.069] | 622.9 | 153.1 | 80.60 | ok |
| gdal-feature-shares | 476.63 | 7.802 [7.761, 7.994] | 10.022 [9.852, 10.085] | 487.6 | 134.6 | 80.38 | ok |
| gdal-raster-pixels | 582.03 | 9.605 [9.431, 9.789] | 12.198 [11.963, 12.367] | 657.8 | 223.7 | 80.40 | ok |
| gdal-raster-shares | 453.91 | 7.542 [7.392, 7.631] | 9.556 [9.362, 9.614] | 530.6 | 200.2 | 80.53 | ok |
| exactextractr-cdf | 4,034.51 | 66.257 [65.404, 68.340] | 84.888 [83.376, 86.045] | 4,065.0 | 850.4 | — | ok |
| terra-latest-grid-cdf | 8,705.65 | 143.967 [141.841, 145.131] | 182.756 [179.044, 184.710] | 8,705.0 | 736.3 | — | ok |
| geos-cdf | 76.10 | 1.256 [1.233, 1.282] | 1.599 [1.572, 1.641] | 192.9 | 172.2 | 61.62 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 80.82 | 2.21 | skarve | 7 | 7 | 78.45 |
| skarve-skv | 80.82 | 2.21 | geos-cdf | 3 | 3 | 290.21 |

### ranks_coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.25 | — | 1.056 [0.991, 1.105] | 4.2 | 52.6 | 14.88 | ok |
| skarve-skv (P) | 4.17 | 0.947 [0.905, 1.009] | — | 4.2 | 51.8 | 14.98 | ok |
| cogzilla | 12.81 | — | — | 12.8 | 243.1 | 206.27 | different definition · Ground-area rank with midpoint at exact crossings · up to 1 values outside the reference gate · max scaled error 0.00269 |
| exact-feature-pixels | 8.20 | 1.919 [1.813, 1.987] | 2.003 [1.904, 2.081] | 8.2 | 92.3 | 83.95 | ok |
| exact-feature-shares | 8.39 | 1.962 [1.862, 2.052] | 2.068 [1.959, 2.096] | 8.4 | 92.6 | 84.28 | ok |
| exact-raster-pixels | 8.06 | 1.890 [1.806, 1.940] | 1.931 [1.855, 2.035] | 8.0 | 92.7 | 84.06 | ok |
| exact-raster-shares | 8.21 | 1.922 [1.827, 1.994] | 1.984 [1.890, 2.048] | 8.2 | 93.0 | 84.26 | ok |
| gdal-feature-pixels | 9.45 | 2.221 [2.064, 2.285] | 2.264 [2.196, 2.342] | 9.4 | 91.8 | 80.47 | ok |
| gdal-feature-shares | 7.96 | 1.870 [1.796, 1.923] | 1.896 [1.857, 1.976] | 8.0 | 91.3 | 80.55 | ok |
| gdal-raster-pixels | 9.57 | 2.213 [2.129, 2.364] | 2.293 [2.281, 2.381] | 9.6 | 92.7 | 80.44 | ok |
| gdal-raster-shares | 8.18 | 1.917 [1.789, 1.973] | 1.970 [1.927, 2.028] | 8.2 | 92.4 | 80.58 | ok |
| exactextractr-cdf | 32.61 | 7.459 [6.869, 7.822] | 7.771 [7.395, 8.352] | 32.0 | 605.5 | — | ok |
| terra-latest-grid-cdf | 36.64 | 8.414 [8.021, 8.986] | 8.966 [8.489, 9.165] | 37.0 | 272.1 | — | ok |
| geos-cdf | 6.24 | 1.466 [1.368, 1.526] | 1.495 [1.450, 1.548] | 6.2 | 69.4 | 61.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.82 | 0.06 | skarve | 71 | none | -3.46 |
| skarve-skv | 5.82 | 0.06 | geos-cdf | 3 | 3 | 21.22 |

### ranks_coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.23 | — | 0.996 [0.953, 1.003] | 5.1 | 52.2 | 14.86 | ok |
| skarve-skv (P) | 4.27 | 1.004 [0.997, 1.050] | — | 5.1 | 52.2 | 14.86 | ok |
| cogzilla | 12.73 | — | — | 13.8 | 244.8 | 206.26 | different definition · Ground-area rank with midpoint at exact crossings · up to 1 values outside the reference gate · max scaled error 0.00269 |
| exact-feature-pixels | 9.59 | 2.248 [2.203, 2.322] | 2.234 [2.158, 2.278] | 11.8 | 93.1 | 84.02 | ok |
| exact-feature-shares | 9.69 | 2.318 [2.256, 2.392] | 2.253 [2.178, 2.400] | 11.9 | 92.8 | 83.95 | ok |
| exact-raster-pixels | 9.20 | 2.158 [2.122, 2.242] | 2.122 [2.105, 2.201] | 12.8 | 93.2 | 84.11 | ok |
| exact-raster-shares | 9.38 | 2.242 [2.156, 2.867] | 2.156 [2.111, 2.859] | 13.1 | 93.0 | 83.99 | ok |
| gdal-feature-pixels | 11.01 | 2.621 [2.595, 3.056] | 2.584 [2.471, 3.048] | 13.4 | 92.6 | 80.59 | ok |
| gdal-feature-shares | 9.58 | 2.280 [2.265, 2.321] | 2.243 [2.169, 2.367] | 12.2 | 92.1 | 80.71 | ok |
| gdal-raster-pixels | 12.01 | 2.849 [2.784, 2.959] | 2.805 [2.715, 2.906] | 19.2 | 93.0 | 80.36 | ok |
| gdal-raster-shares | 10.60 | 2.547 [2.446, 2.656] | 2.488 [2.406, 2.609] | 17.8 | 92.7 | 80.54 | ok |
| exactextractr-cdf | 33.48 | 7.921 [7.708, 9.235] | 7.847 [7.427, 9.639] | 36.0 | 606.9 | — | ok |
| terra-latest-grid-cdf | 36.81 | 8.748 [8.541, 9.020] | 8.696 [8.288, 9.001] | 37.0 | 272.0 | — | ok |
| geos-cdf | 5.56 | 1.314 [1.294, 1.366] | 1.297 [1.259, 1.325] | 11.6 | 71.3 | 61.53 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.17 | 0.06 | skarve | no finite | none | -7.27 |
| skarve-skv | 6.17 | 0.06 | geos-cdf | 5 | 6 | 10.32 |

## Four co-registered rasters together · [bundle](../data/rc/public/changing/measured/bundle)

Intel(R) Xeon(R) 6975P-C · Four sources at once · [driver](https://github.com/FlorentCf/skarve/commit/60cf4afec05579c2dedfa08b7816a4db5afb8881)

[Workflow 52090227207](https://github.com/FlorentCf/skarve/actions/runs/52090227207) · [Measured build and worker](../data/rc/public/changing/receipt.json)

All inputs start closed. Each repetition includes preparing any coverage operator. The four source files contain count, perimeter, surface and volume. Each uses its own valid mask. Bundle permits a single multi-source call. Arrivals requires an answer before opening the next raster. See [the observed arrival curves](../data/export/arrivals.csv).

### grid_admin · Four building layers, 416 reporting areas · 1 CPU

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 257.74 | — | 257.7 | 147.2 | 23.12 | ok |
| terrio | 321.14 | 1.247 [1.243, 1.264] | 321.0 | 143.2 | 38.15 | ok |
| exact-feature | 465.57 | 1.807 [1.802, 1.832] | 465.6 | 192.8 | 89.82 | ok |
| exact-raster | 465.30 | 1.804 [1.795, 1.881] | 465.3 | 291.2 | 89.71 | ok |
| gdal-feature | 636.84 | 2.471 [2.466, 2.489] | 636.8 | 191.6 | 86.18 | ok |
| gdal-raster | 1,063.28 | 4.128 [4.083, 4.190] | 1,063.1 | 332.3 | 86.41 | ok |
| exactextractr | 708.15 | 2.747 [2.677, 3.838] | 708.0 | 701.5 | — | ok |
| terrio-reducer | 313.88 | 1.215 [1.201, 1.228] | 313.9 | 144.3 | 38.22 | ok |
| geohalo | 705.04 | 2.737 [2.695, 2.762] | 704.9 | 633.2 | 255.06 | ok |
| extractrs | 555.27 | 2.167 [2.133, 2.173] | 555.1 | 446.4 | 244.98 | ok |

### grid_admin · Four building layers, 416 reporting areas · 4 CPUs

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 121.30 | — | 421.1 | 145.8 | 23.20 | ok |
| terrio | 138.71 | 1.146 [1.133, 1.158] | 508.8 | 264.4 | 38.11 | ok |
| exact-feature | 495.72 | 4.093 [4.075, 4.147] | 529.0 | 210.1 | 89.83 | ok |
| exact-raster | 368.37 | 3.020 [3.002, 3.117] | 547.0 | 195.1 | 89.86 | ok |
| gdal-feature | 637.88 | 5.271 [5.223, 5.369] | 637.9 | 192.0 | 86.46 | ok |
| gdal-raster | 1,040.63 | 8.579 [8.515, 8.787] | 1,040.6 | 333.4 | 86.43 | ok |
| exactextractr | 744.88 | 6.221 [6.024, 8.536] | 776.0 | 719.3 | — | ok |
| terrio-reducer | 153.11 | 1.266 [1.260, 1.295] | 471.3 | 167.6 | 38.14 | ok |
| geohalo | 639.66 | 5.255 [5.227, 5.459] | 974.7 | 601.0 | 255.04 | ok |
| extractrs | 478.21 | 3.963 [3.932, 4.035] | 844.7 | 430.1 | 245.27 | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 1 CPU

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 245.63 | — | 245.6 | 160.1 | 23.20 | ok |
| terrio | 224.51 | 0.915 [0.901, 0.930] | 224.3 | 156.1 | 38.22 | ok |
| exact-feature | 543.08 | 2.231 [2.169, 2.274] | 543.0 | 209.7 | 89.75 | ok |
| exact-raster | 408.66 | 1.669 [1.647, 1.691] | 408.6 | 298.2 | 89.80 | ok |
| gdal-feature | 333.16 | 1.358 [1.347, 1.375] | 333.1 | 206.4 | 86.53 | ok |
| gdal-raster | 421.66 | 1.709 [1.621, 1.795] | 421.5 | 339.0 | 86.43 | ok |
| exactextractr | 1,034.14 | 4.192 [4.100, 4.276] | 1,033.0 | 1,407.7 | — | ok |
| terrio-reducer | 207.91 | 0.847 [0.838, 0.862] | 207.8 | 153.4 | 38.06 | ok |
| geohalo | 636.25 | 2.607 [2.565, 2.655] | 636.1 | 642.8 | 255.13 | ok |
| extractrs | 392.43 | 1.604 [1.575, 1.637] | 392.3 | 407.9 | 245.01 | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 4 CPUs

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 135.21 | — | 324.4 | 162.2 | 23.02 | ok |
| terrio | 103.52 | 0.758 [0.742, 0.780] | 367.8 | 263.5 | 38.22 | ok |
| exact-feature | 629.79 | 4.670 [4.512, 4.812] | 621.7 | 220.5 | 89.84 | ok |
| exact-raster | 312.04 | 2.292 [2.251, 2.400] | 483.4 | 203.2 | 89.94 | ok |
| gdal-feature | 335.16 | 2.467 [2.407, 2.515] | 335.1 | 205.9 | 86.38 | ok |
| gdal-raster | 415.24 | 3.057 [2.951, 3.158] | 415.1 | 337.9 | 86.61 | ok |
| exactextractr | 890.34 | 6.550 [6.422, 6.845] | 1,076.0 | 1,501.6 | — | ok |
| terrio-reducer | 128.29 | 0.947 [0.926, 0.973] | 329.9 | 173.9 | 38.22 | ok |
| geohalo | 539.35 | 3.979 [3.897, 4.131] | 716.7 | 687.8 | 255.04 | ok |
| extractrs | 264.29 | 1.959 [1.911, 1.984] | 494.5 | 428.0 | 244.94 | ok |

## New rasters arriving on the same grid · [arrivals](../data/rc/public/changing/measured/arrivals)

Intel(R) Xeon(R) 6975P-C · Four successive rasters · [driver](https://github.com/FlorentCf/skarve/commit/60cf4afec05579c2dedfa08b7816a4db5afb8881)

[Workflow 52090227207](https://github.com/FlorentCf/skarve/actions/runs/52090227207) · [Measured build and worker](../data/rc/public/changing/receipt.json)

All inputs start closed. Each repetition includes preparing any coverage operator. The four source files contain count, perimeter, surface and volume. Each uses its own valid mask. Bundle permits a single multi-source call. Arrivals requires an answer before opening the next raster. See [the observed arrival curves](../data/export/arrivals.csv).

### grid_admin · Four building layers, 416 reporting areas · 1 CPU

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 376.09 | — | 376.0 | 262.4 | 93.39 | 198.50 | ok |
| terrio | 823.19 | 2.184 [2.162, 2.197] | 823.0 | 150.6 | 207.74 | 38.15 | ok |
| exact-feature | 1,002.13 | 2.653 [2.646, 2.681] | 1,002.1 | 130.1 | 252.33 | 89.58 | ok |
| exact-raster | 987.81 | 2.625 [2.607, 2.640] | 987.7 | 156.4 | 251.17 | 89.70 | ok |
| gdal-feature | 892.79 | 2.374 [2.366, 2.386] | 892.4 | 128.2 | 225.57 | 86.51 | ok |
| gdal-raster | 969.26 | 2.570 [2.551, 2.601] | 969.2 | 212.4 | 243.85 | 86.45 | ok |
| exactextractr | 1,391.16 | 3.673 [3.598, 4.405] | 1,391.0 | 562.1 | 352.93 | — | ok |
| terrio-reducer | 320.63 | 0.853 [0.844, 0.860] | 320.5 | 143.4 | 205.65 | 38.12 | ok |
| geohalo | 689.38 | 1.835 [1.811, 1.872] | 689.4 | 633.1 | 482.86 | 255.04 | ok |
| extractrs | 550.55 | 1.471 [1.434, 1.484] | 550.5 | 445.9 | 261.88 | 244.88 | ok |

### grid_admin · Four building layers, 416 reporting areas · 4 CPUs

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 212.00 | — | 644.2 | 283.9 | 52.94 | 198.68 | ok |
| terrio | 351.54 | 1.669 [1.643, 1.684] | 1,238.8 | 185.5 | 90.32 | 38.16 | ok |
| exact-feature | 1,037.49 | 4.917 [4.855, 4.983] | 1,073.7 | 158.3 | 262.99 | 89.83 | ok |
| exact-raster | 867.75 | 4.127 [4.051, 4.185] | 1,040.1 | 139.5 | 220.15 | 89.86 | ok |
| gdal-feature | 957.21 | 4.560 [4.479, 4.608] | 997.4 | 150.4 | 242.37 | 86.34 | ok |
| gdal-raster | 863.43 | 4.097 [4.028, 4.154] | 1,257.5 | 202.0 | 217.71 | 86.46 | ok |
| exactextractr | 1,455.18 | 6.970 [6.678, 8.233] | 1,496.0 | 581.1 | 370.57 | — | ok |
| terrio-reducer | 152.74 | 0.722 [0.707, 0.734] | 470.2 | 166.9 | 90.98 | 38.20 | ok |
| geohalo | 666.22 | 3.146 [3.078, 3.194] | 999.8 | 641.0 | 479.56 | 254.66 | ok |
| extractrs | 482.02 | 2.291 [2.241, 2.331] | 842.9 | 430.0 | 245.06 | 245.22 | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 1 CPU

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 287.47 | — | 287.3 | 256.6 | 71.38 | 198.50 | ok |
| terrio | 411.07 | 1.435 [1.382, 1.457] | 410.9 | 156.6 | 105.64 | 38.20 | ok |
| exact-feature | 926.38 | 3.210 [3.163, 3.234] | 926.2 | 135.6 | 232.41 | 89.99 | ok |
| exact-raster | 760.92 | 2.629 [2.602, 2.669] | 760.8 | 160.5 | 191.14 | 89.86 | ok |
| gdal-feature | 249.22 | 0.865 [0.856, 0.871] | 249.2 | 130.2 | 63.84 | 86.44 | ok |
| gdal-raster | 384.40 | 1.333 [1.281, 1.373] | 384.3 | 214.0 | 98.71 | 86.42 | ok |
| exactextractr | 2,067.58 | 7.151 [6.786, 7.750] | 2,067.0 | 1,005.6 | 528.88 | — | ok |
| terrio-reducer | 212.91 | 0.740 [0.718, 0.755] | 212.8 | 155.1 | 101.62 | 38.21 | ok |
| geohalo | 644.80 | 2.219 [2.199, 2.261] | 644.7 | 602.9 | 432.36 | 255.02 | ok |
| extractrs | 396.91 | 1.360 [1.344, 1.405] | 396.8 | 407.6 | 117.58 | 244.92 | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 4 CPUs

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 156.90 | — | 541.4 | 282.7 | 39.75 | 198.58 | ok |
| terrio | 194.81 | 1.242 [1.226, 1.261] | 592.9 | 186.0 | 53.18 | 38.21 | ok |
| exact-feature | 1,005.84 | 6.436 [6.302, 6.502] | 1,011.9 | 189.6 | 253.15 | 90.04 | ok |
| exact-raster | 674.10 | 4.306 [4.195, 4.364] | 847.1 | 158.3 | 172.03 | 89.81 | ok |
| gdal-feature | 361.31 | 2.312 [2.243, 2.329] | 386.6 | 157.5 | 92.18 | 86.38 | ok |
| gdal-raster | 285.09 | 1.815 [1.766, 1.873] | 704.7 | 183.6 | 74.78 | 86.40 | ok |
| exactextractr | 1,961.10 | 12.658 [12.023, 13.186] | 2,140.0 | 1,064.5 | 509.51 | — | ok |
| terrio-reducer | 132.10 | 0.838 [0.818, 0.848] | 334.9 | 170.3 | 57.39 | 38.07 | ok |
| geohalo | 542.47 | 3.446 [3.373, 3.486] | 719.9 | 647.9 | 408.81 | 254.93 | ok |
| extractrs | 266.62 | 1.690 [1.663, 1.738] | 494.1 | 426.0 | 84.21 | 244.90 | ok |

## Original files together with R weighting grids · [zonal-bundle-63efb72](../data/rc/public/changing/measured/zonal-bundle-63efb72)

Intel(R) Xeon(R) 6975P-C · Four sources at once · [driver](https://github.com/FlorentCf/skarve/commit/d9839d78e789e0b0a9140791ea3c0c6a35cd2a41)

[Workflow 52090227207](https://github.com/FlorentCf/skarve/actions/runs/52090227207) · [Measured build and worker](../data/rc/public/changing/receipt.json)

All inputs start closed. Each repetition includes preparing any coverage operator. The four source files contain count, perimeter, surface and volume. Each uses its own valid mask. Bundle permits a single multi-source call. Arrivals requires an answer before opening the next raster. See [the observed arrival curves](../data/export/arrivals.csv).

### grid_admin · Four building layers, 416 reporting areas · 1 CPU

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 259.54 | — | 259.4 | 150.7 | 23.21 | ok |
| exactextractr | 710.82 | 2.749 [2.665, 3.782] | 711.0 | 699.0 | — | ok |
| geohalo | 706.84 | 2.739 [2.701, 2.753] | 706.7 | 633.5 | 255.34 | ok |
| zonal-r | 3,447.37 | 13.384 [13.162, 15.329] | 3,447.0 | 1,672.7 | — | ok |

### grid_admin · Four building layers, 416 reporting areas · 4 CPUs

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 119.24 | — | 418.3 | 145.6 | 23.02 | ok |
| exactextractr | 765.95 | 6.306 [6.096, 8.609] | 790.0 | 720.0 | — | ok |
| geohalo | 660.66 | 5.498 [5.307, 5.603] | 986.4 | 642.3 | 254.96 | ok |
| zonal-r | 3,507.18 | 29.469 [28.783, 33.687] | 3,558.0 | 1,694.8 | — | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 1 CPU

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 247.37 | — | 247.3 | 160.1 | 23.12 | ok |
| exactextractr | 1,065.35 | 4.308 [4.226, 4.543] | 1,065.0 | 1,407.8 | — | ok |
| geohalo | 652.52 | 2.638 [2.598, 2.654] | 652.4 | 642.7 | 254.86 | ok |
| zonal-r | 8,285.26 | 33.402 [32.298, 34.488] | 8,284.0 | 1,679.8 | — | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 4 CPUs

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 134.72 | — | 322.0 | 163.5 | 23.21 | ok |
| exactextractr | 916.34 | 6.908 [6.678, 7.327] | 1,106.0 | 1,504.1 | — | ok |
| geohalo | 545.67 | 4.052 [3.965, 4.207] | 724.2 | 687.4 | 254.71 | ok |
| zonal-r | 8,335.75 | 61.167 [59.426, 64.665] | 8,417.0 | 1,722.3 | — | ok |

## Successive arrivals with R weighting grids · [zonal-arrivals-63efb72](../data/rc/public/changing/measured/zonal-arrivals-63efb72)

Intel(R) Xeon(R) 6975P-C · Four successive rasters · [driver](https://github.com/FlorentCf/skarve/commit/d9839d78e789e0b0a9140791ea3c0c6a35cd2a41)

[Workflow 52090227207](https://github.com/FlorentCf/skarve/actions/runs/52090227207) · [Measured build and worker](../data/rc/public/changing/receipt.json)

All inputs start closed. Each repetition includes preparing any coverage operator. The four source files contain count, perimeter, surface and volume. Each uses its own valid mask. Bundle permits a single multi-source call. Arrivals requires an answer before opening the next raster. See [the observed arrival curves](../data/export/arrivals.csv).

### grid_admin · Four building layers, 416 reporting areas · 1 CPU

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 376.82 | — | 376.7 | 262.3 | 94.22 | 198.48 | ok |
| exactextractr | 1,380.14 | 3.637 [3.610, 4.345] | 1,380.0 | 561.5 | 353.64 | — | ok |
| geohalo | 694.29 | 1.849 [1.793, 1.871] | 694.1 | 633.0 | 481.87 | 254.69 | ok |
| zonal-r | 5,526.24 | 14.720 [14.289, 15.255] | 5,526.0 | 1,414.8 | 2,661.77 | — | ok |

### grid_admin · Four building layers, 416 reporting areas · 4 CPUs

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 210.97 | — | 642.7 | 282.0 | 53.10 | 198.49 | ok |
| exactextractr | 1,423.38 | 6.843 [6.560, 7.782] | 1,459.0 | 582.2 | 365.61 | — | ok |
| geohalo | 651.69 | 3.082 [3.032, 3.214] | 982.1 | 640.8 | 475.01 | 254.93 | ok |
| zonal-r | 5,625.47 | 26.873 [24.773, 27.598] | 5,676.0 | 1,430.6 | 2,664.50 | — | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 1 CPU

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 288.00 | — | 287.9 | 256.3 | 71.04 | 198.78 | ok |
| exactextractr | 2,122.91 | 7.230 [7.032, 7.684] | 2,122.0 | 1,034.1 | 539.83 | — | ok |
| geohalo | 644.30 | 2.240 [2.218, 2.257] | 644.2 | 602.5 | 435.94 | 254.91 | ok |
| zonal-r | 10,226.54 | 35.414 [34.234, 36.060] | 10,226.0 | 1,330.0 | 7,050.68 | — | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 4 CPUs

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 156.05 | — | 540.2 | 278.8 | 39.34 | 198.61 | ok |
| exactextractr | 1,946.51 | 12.415 [11.395, 12.854] | 2,127.0 | 1,046.2 | 496.86 | — | ok |
| geohalo | 532.94 | 3.398 [3.367, 3.437] | 711.4 | 648.8 | 406.35 | 255.17 | ok |
| zonal-r | 10,096.23 | 64.619 [61.184, 65.578] | 10,178.0 | 1,371.7 | 6,952.55 | — | ok |

## Version sensitivity · [dev](../data/rc/public/dev/measured/dev)

AMD EPYC 7763 64-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52095473380](https://github.com/FlorentCf/skarve/actions/runs/52095473380) · [Measured build and worker](../data/rc/public/dev/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 29.21 | — | 11.134 [10.652, 11.281] | 29.6 | 56.5 | 14.85 | ok |
| skarve-skv (P) | 2.63 | 0.090 [0.089, 0.094] | — | 3.0 | 50.6 | 14.87 | ok |
| exact-feature | 12.87 | 0.443 [0.436, 0.447] | 4.867 [4.705, 4.978] | 12.9 | 97.5 | 84.05 | ok |
| exact-raster | 21.46 | 0.739 [0.730, 0.777] | 8.164 [7.615, 8.863] | 65.4 | 142.1 | 84.05 | ok |
| exactextractr | 27.72 | 0.947 [0.939, 1.028] | 10.556 [10.007, 11.592] | 28.0 | 587.7 | — | ok |
| exact-feature-local | 12.98 | 0.445 [0.438, 0.449] | 4.946 [4.730, 4.991] | 13.0 | 95.8 | 81.96 | ok |
| exact-raster-local | 21.44 | 0.734 [0.723, 0.762] | 8.156 [7.909, 8.463] | 65.6 | 140.0 | 82.07 | ok |
| exact-feature-dev | 12.93 | 0.442 [0.439, 0.448] | 4.913 [4.701, 5.017] | 12.9 | 95.6 | 81.97 | ok |
| exact-raster-dev | 21.76 | 0.743 [0.731, 0.766] | 8.151 [7.856, 8.499] | 66.2 | 140.3 | 81.78 | ok |
| exactextractr-dev | 28.54 | 0.975 [0.938, 1.013] | 10.679 [10.110, 11.423] | 29.0 | 587.8 | — | ok |
| gdal-feature | 13.05 | 0.448 [0.445, 0.450] | 4.973 [4.739, 5.018] | 13.1 | 97.3 | 80.11 | ok |
| gdal-raster | 55.85 | 1.871 [1.787, 2.006] | 21.209 [19.763, 22.269] | 164.5 | 178.5 | 80.25 | ok |
| terrio | 12.25 | 0.417 [0.389, 0.426] | 4.426 [4.265, 4.769] | 14.1 | 80.1 | 29.21 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 260.87 | 8.50 | skarve | 10 | 10 | 86.73 |
| skarve-skv | 260.87 | 8.50 | terrio | 28 | none | -136.87 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 96.02 | — | 15.547 [15.182, 15.715] | 96.4 | 67.3 | 14.76 | ok |
| skarve-skv (P) | 6.19 | 0.064 [0.064, 0.066] | — | 6.7 | 51.0 | 14.75 | ok |
| exact-feature | 28.38 | 0.295 [0.292, 0.303] | 4.585 [4.507, 4.713] | 55.8 | 125.2 | 84.24 | ok |
| exact-raster | 29.18 | 0.303 [0.300, 0.310] | 4.738 [4.601, 4.823] | 74.1 | 148.6 | 84.22 | ok |
| exactextractr | 48.15 | 0.502 [0.479, 0.545] | 7.755 [7.346, 8.279] | 74.0 | 621.6 | — | ok |
| exact-feature-local | 29.02 | 0.302 [0.297, 0.308] | 4.681 [4.572, 4.751] | 55.9 | 123.5 | 81.97 | ok |
| exact-raster-local | 29.19 | 0.303 [0.300, 0.315] | 4.724 [4.652, 4.912] | 73.9 | 149.3 | 81.77 | ok |
| exact-feature-dev | 28.64 | 0.295 [0.293, 0.304] | 4.606 [4.474, 4.785] | 55.8 | 129.4 | 82.02 | ok |
| exact-raster-dev | 29.36 | 0.306 [0.302, 0.311] | 4.774 [4.644, 4.811] | 74.4 | 146.6 | 81.86 | ok |
| exactextractr-dev | 48.46 | 0.500 [0.468, 0.515] | 7.682 [7.154, 7.956] | 76.0 | 620.6 | — | ok |
| gdal-feature | 27.63 | 0.286 [0.281, 0.295] | 4.468 [4.331, 4.640] | 54.8 | 135.0 | 79.86 | ok |
| gdal-raster | 60.76 | 0.633 [0.624, 0.647] | 9.839 [9.582, 10.175] | 172.2 | 180.1 | 79.93 | ok |
| terrio | 27.99 | 0.290 [0.286, 0.327] | 4.524 [4.447, 5.085] | 39.3 | 111.3 | 29.25 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 260.87 | 8.50 | skarve | 3 | 3 | 911.64 |
| skarve-skv | 260.87 | 8.50 | gdal-feature | 13 | 12 | 23.62 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 101.94 | — | 7.080 [7.009, 7.205] | 102.4 | 68.9 | 14.75 | ok |
| skarve-skv (P) | 14.39 | 0.141 [0.139, 0.143] | — | 16.0 | 53.9 | 14.77 | ok |
| exact-feature | 52.22 | 0.513 [0.508, 0.542] | 3.659 [3.614, 3.828] | 52.3 | 116.9 | 84.09 | ok |
| exact-raster | 38.92 | 0.378 [0.375, 0.388] | 2.716 [2.668, 2.767] | 83.4 | 143.5 | 84.08 | ok |
| exactextractr | 66.47 | 0.646 [0.638, 0.720] | 4.647 [4.514, 5.086] | 94.0 | 661.9 | — | ok |
| exact-feature-local | 58.41 | 0.572 [0.565, 0.589] | 4.063 [4.013, 4.135] | 58.5 | 108.1 | 82.03 | ok |
| exact-raster-local | 38.93 | 0.381 [0.377, 0.394] | 2.723 [2.681, 2.825] | 82.7 | 141.2 | 81.73 | ok |
| exact-feature-dev | 58.20 | 0.570 [0.561, 0.583] | 4.055 [4.022, 4.113] | 58.3 | 114.8 | 82.13 | ok |
| exact-raster-dev | 38.77 | 0.382 [0.377, 0.395] | 2.730 [2.676, 2.794] | 83.4 | 141.6 | 81.98 | ok |
| exactextractr-dev | 63.56 | 0.619 [0.608, 0.698] | 4.468 [4.321, 4.929] | 91.0 | 661.4 | — | ok |
| gdal-feature | 52.25 | 0.511 [0.503, 0.556] | 3.620 [3.583, 3.937] | 52.3 | 113.3 | 79.95 | ok |
| gdal-raster | 67.27 | 0.660 [0.648, 0.662] | 4.682 [4.617, 4.760] | 170.3 | 178.9 | 80.05 | ok |
| terrio | 50.87 | 0.497 [0.483, 0.534] | 3.498 [3.428, 3.721] | 80.3 | 115.0 | 29.23 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 260.87 | 8.50 | skarve | 3 | 3 | 887.06 |
| skarve-skv | 260.87 | 8.50 | exact-raster-dev | 11 | 11 | 61.81 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.36 | — | 1.030 [1.005, 1.183] | 66.6 | 60.3 | 14.79 | ok |
| skarve-skv (P) | 28.77 | 0.971 [0.846, 0.995] | — | 61.2 | 60.7 | 14.77 | ok |
| exact-feature | 83.63 | 2.780 [2.458, 2.916] | 2.915 [2.730, 2.970] | 83.6 | 95.3 | 84.27 | ok |
| exact-raster | 61.34 | 2.020 [1.807, 2.132] | 2.115 [1.996, 2.176] | 61.3 | 97.9 | 84.03 | ok |
| exactextractr | 139.14 | 4.703 [4.089, 4.994] | 4.865 [4.712, 5.095] | 139.0 | 603.3 | — | ok |
| exact-feature-local | 83.43 | 2.720 [2.459, 2.897] | 2.924 [2.717, 2.956] | 83.4 | 93.1 | 81.92 | ok |
| exact-raster-local | 61.66 | 2.022 [1.815, 2.116] | 2.146 [2.088, 2.179] | 61.7 | 96.0 | 81.75 | ok |
| exact-feature-dev | 82.80 | 2.718 [2.430, 2.877] | 2.877 [2.735, 2.933] | 82.8 | 93.1 | 81.81 | ok |
| exact-raster-dev | 61.06 | 2.009 [1.795, 2.127] | 2.119 [2.023, 2.165] | 61.1 | 96.1 | 82.07 | ok |
| exactextractr-dev | 134.97 | 4.623 [3.945, 4.810] | 4.716 [4.656, 4.942] | 135.0 | 603.4 | — | ok |
| gdal-feature | 36.75 | 1.223 [1.081, 1.274] | 1.284 [1.206, 1.305] | 36.7 | 93.5 | 80.09 | ok |
| gdal-raster | 35.48 | 1.170 [1.046, 1.226] | 1.226 [1.175, 1.254] | 35.5 | 96.4 | 80.12 | ok |
| terrio | 44.78 | 1.462 [1.320, 1.541] | 1.557 [1.488, 1.587] | 159.9 | 90.0 | 29.21 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.98 | 0.12 | skarve | 6 | 7 | 19.17 |
| skarve-skv | 7.98 | 0.12 | gdal-raster | 2 | 3 | 72.35 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.68 | — | 0.991 [0.960, 1.012] | 4.6 | 51.4 | 14.80 | ok |
| skarve-skv (P) | 3.81 | 1.009 [0.988, 1.042] | — | 4.6 | 51.8 | 14.86 | ok |
| exact-feature | 8.28 | 2.216 [2.169, 2.328] | 2.208 [2.145, 2.264] | 10.4 | 92.4 | 84.07 | ok |
| exact-raster | 7.81 | 2.092 [2.065, 2.248] | 2.101 [2.061, 2.147] | 11.4 | 92.6 | 84.32 | ok |
| exactextractr | 27.38 | 7.644 [7.231, 7.950] | 7.407 [7.011, 8.048] | 30.0 | 589.6 | — | ok |
| exact-feature-local | 8.18 | 2.205 [2.132, 2.300] | 2.156 [2.115, 2.237] | 10.3 | 90.5 | 81.80 | ok |
| exact-raster-local | 7.91 | 2.122 [2.080, 2.265] | 2.116 [2.070, 2.183] | 11.5 | 90.5 | 81.98 | ok |
| exact-feature-dev | 8.27 | 2.245 [2.154, 2.301] | 2.167 [2.127, 2.260] | 10.4 | 90.5 | 81.80 | ok |
| exact-raster-dev | 7.89 | 2.186 [2.029, 2.207] | 2.097 [2.040, 2.187] | 11.4 | 90.4 | 81.81 | ok |
| exactextractr-dev | 26.61 | 7.524 [7.089, 7.716] | 7.256 [6.876, 7.822] | 29.0 | 589.7 | — | ok |
| gdal-feature | 7.63 | 2.075 [2.025, 2.128] | 2.037 [1.991, 2.089] | 10.3 | 92.1 | 80.05 | ok |
| gdal-raster | 8.76 | 2.353 [2.301, 2.419] | 2.300 [2.284, 2.361] | 15.6 | 92.6 | 80.09 | ok |
| terrio | 4.76 | 1.272 [1.237, 1.494] | 1.267 [1.234, 1.372] | 9.7 | 71.3 | 29.26 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.18 | 0.06 | skarve | no finite | none | -6.84 |
| skarve-skv | 6.18 | 0.06 | terrio | 7 | 7 | 8.48 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.09 | — | 1.556 [1.531, 1.583] | 133.5 | 84.6 | 14.86 | ok |
| skarve-skv (P) | 25.71 | 0.643 [0.632, 0.653] | — | 82.2 | 64.0 | 14.86 | ok |
| exact-feature | 467.03 | 11.610 [11.570, 11.861] | 18.264 [17.905, 18.383] | 474.5 | 137.0 | 84.17 | ok |
| exact-raster | 276.69 | 6.923 [6.736, 7.007] | 10.728 [10.639, 10.922] | 305.4 | 147.2 | 84.11 | ok |
| exactextractr | 798.81 | 20.050 [19.676, 20.249] | 30.945 [30.150, 31.984] | 829.0 | 933.4 | — | ok |
| exact-feature-local | 464.06 | 11.560 [11.445, 11.671] | 18.114 [17.740, 18.307] | 471.4 | 135.0 | 82.05 | ok |
| exact-raster-local | 270.06 | 6.734 [6.633, 6.870] | 10.538 [10.410, 10.652] | 298.8 | 145.4 | 81.92 | ok |
| exact-feature-dev | 468.30 | 11.737 [11.500, 11.882] | 18.269 [17.868, 18.609] | 475.6 | 129.4 | 81.90 | ok |
| exact-raster-dev | 270.64 | 6.746 [6.575, 6.982] | 10.608 [10.386, 10.689] | 298.9 | 145.5 | 81.96 | ok |
| exactextractr-dev | 800.42 | 20.219 [19.698, 20.438] | 31.077 [30.432, 31.996] | 830.0 | 935.1 | — | ok |
| gdal-feature | 99.94 | 2.511 [2.463, 2.572] | 3.922 [3.825, 3.971] | 111.2 | 127.2 | 80.02 | ok |
| gdal-raster | 77.10 | 1.931 [1.866, 1.975] | 2.999 [2.953, 3.075] | 161.1 | 167.3 | 79.95 | ok |
| terrio | 64.65 | 1.618 [1.581, 1.699] | 2.514 [2.471, 2.679] | 204.3 | 167.8 | 29.21 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 84.78 | 2.21 | skarve | 6 | 6 | 100.98 |
| skarve-skv | 84.78 | 2.21 | terrio | 3 | 2 | 429.54 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.29 | — | 2.567 [2.380, 2.609] | 233.0 | 93.9 | 14.74 | ok |
| skarve-skv (P) | 32.91 | 0.390 [0.383, 0.420] | — | 52.5 | 59.6 | 14.86 | ok |
| exact-feature | 140.27 | 1.687 [1.626, 1.735] | 4.316 [4.128, 4.425] | 140.6 | 131.1 | 84.08 | ok |
| exact-raster | 95.84 | 1.166 [1.117, 1.220] | 2.951 [2.842, 3.064] | 141.0 | 144.2 | 84.16 | ok |
| exactextractr | 189.07 | 2.229 [2.138, 2.387] | 5.741 [5.222, 6.367] | 233.0 | 953.5 | — | ok |
| exact-feature-local | 139.61 | 1.697 [1.619, 1.751] | 4.253 [4.200, 4.404] | 139.9 | 128.9 | 81.81 | ok |
| exact-raster-local | 96.20 | 1.150 [1.116, 1.215] | 2.930 [2.852, 3.069] | 141.3 | 142.1 | 81.98 | ok |
| exact-feature-dev | 137.20 | 1.638 [1.600, 1.720] | 4.185 [4.093, 4.358] | 137.6 | 128.9 | 82.00 | ok |
| exact-raster-dev | 96.31 | 1.147 [1.124, 1.210] | 2.936 [2.835, 3.015] | 141.2 | 139.8 | 82.12 | ok |
| exactextractr-dev | 183.64 | 2.227 [2.077, 2.328] | 5.612 [5.189, 6.159] | 228.0 | 948.3 | — | ok |
| gdal-feature | 110.13 | 1.333 [1.281, 1.386] | 3.379 [3.260, 3.450] | 110.7 | 131.6 | 80.01 | ok |
| gdal-raster | 105.75 | 1.289 [1.231, 1.343] | 3.226 [3.143, 3.348] | 208.9 | 180.0 | 80.23 | ok |
| terrio | 46.04 | 0.559 [0.522, 0.605] | 1.393 [1.339, 1.513] | 122.0 | 141.9 | 29.21 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 260.87 | 8.50 | skarve | 6 | 6 | 396.83 |
| skarve-skv | 260.87 | 8.50 | terrio | 20 | none | -78.44 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 156.85 | — | 6.103 [5.743, 6.297] | 553.3 | 111.0 | 14.87 | ok |
| skarve-skv (P) | 25.47 | 0.164 [0.159, 0.174] | — | 84.7 | 62.0 | 14.85 | ok |
| exact-feature | 435.11 | 2.785 [2.757, 2.884] | 17.040 [16.776, 17.134] | 437.3 | 149.9 | 84.24 | ok |
| exact-raster | 292.82 | 1.902 [1.827, 1.959] | 11.495 [11.190, 11.611] | 338.0 | 162.8 | 84.10 | ok |
| exactextractr | 610.77 | 3.950 [3.798, 4.039] | 23.712 [23.324, 24.469] | 613.0 | 654.5 | — | ok |
| exact-feature-local | 436.00 | 2.790 [2.718, 2.896] | 17.060 [16.786, 17.321] | 438.2 | 130.9 | 82.15 | ok |
| exact-raster-local | 293.14 | 1.869 [1.836, 1.938] | 11.482 [11.215, 11.575] | 337.8 | 160.9 | 82.11 | ok |
| exact-feature-dev | 438.01 | 2.807 [2.732, 2.884] | 17.127 [16.829, 17.304] | 440.3 | 131.0 | 82.12 | ok |
| exact-raster-dev | 293.29 | 1.890 [1.837, 1.933] | 11.482 [11.120, 11.541] | 338.3 | 162.3 | 82.03 | ok |
| exactextractr-dev | 599.80 | 3.830 [3.698, 3.977] | 23.324 [22.845, 23.747] | 602.0 | 651.1 | — | ok |
| gdal-feature | 221.09 | 1.424 [1.385, 1.490] | 8.682 [8.332, 8.799] | 224.4 | 148.2 | 80.02 | ok |
| gdal-raster | 224.75 | 1.448 [1.408, 1.486] | 8.789 [8.612, 8.865] | 350.7 | 180.7 | 80.05 | ok |
| terrio | 53.71 | 0.351 [0.336, 0.379] | 2.120 [2.038, 2.223] | 147.4 | 154.4 | 29.32 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 260.87 | 8.50 | skarve | 2 | 3 | 1,421.07 |
| skarve-skv | 260.87 | 8.50 | terrio | 10 | 10 | 124.23 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.04 | — | 1.506 [1.366, 1.540] | 57.9 | 62.5 | 14.79 | ok |
| skarve-skv (P) | 12.63 | 0.664 [0.649, 0.732] | — | 42.6 | 53.1 | 14.76 | ok |
| exact-feature | 90.13 | 4.727 [4.531, 4.866] | 7.148 [6.647, 7.311] | 213.6 | 117.8 | 84.15 | ok |
| exact-raster | 111.57 | 5.885 [5.680, 5.965] | 8.720 [8.061, 9.059] | 281.9 | 124.9 | 84.10 | ok |
| exactextractr | 442.73 | 22.860 [8.872, 24.446] | 33.102 [13.709, 35.746] | 553.0 | 751.4 | — | ok |
| exact-feature-local | 89.40 | 4.711 [4.534, 4.799] | 7.082 [6.554, 7.187] | 213.9 | 115.6 | 81.88 | ok |
| exact-raster-local | 110.88 | 5.864 [5.601, 5.951] | 8.689 [8.128, 8.988] | 282.7 | 122.3 | 81.93 | ok |
| exact-feature-dev | 89.60 | 4.700 [4.498, 4.819] | 7.095 [6.582, 7.191] | 214.1 | 115.8 | 81.83 | ok |
| exact-raster-dev | 109.67 | 5.710 [5.540, 5.964] | 8.678 [8.227, 8.759] | 278.7 | 122.2 | 82.11 | ok |
| exactextractr-dev | 429.63 | 22.470 [8.370, 24.602] | 32.888 [12.793, 35.341] | 543.0 | 751.5 | — | ok |
| gdal-feature | 78.44 | 4.076 [3.941, 4.262] | 6.233 [5.512, 6.560] | 213.4 | 131.2 | 79.96 | ok |
| gdal-raster | 126.93 | 6.710 [6.545, 6.988] | 10.057 [9.322, 10.750] | 314.8 | 139.3 | 80.18 | ok |
| terrio | 33.53 | 1.750 [1.717, 1.820] | 2.647 [2.425, 2.727] | 80.6 | 112.1 | 29.21 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 227.98 | 10.65 | skarve | 36 | none | -148.55 |
| skarve-skv | 227.98 | 10.65 | terrio | 11 | 11 | 45.42 |

## Current planar terra and R burns · [more-r](../data/rc/public/defaults/measured/more-r)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.42 | — | 10.339 [9.698, 10.901] | 25.7 | 56.8 | 14.77 | ok |
| skarve-skv (P) | 2.45 | 0.097 [0.092, 0.103] | — | 2.8 | 50.7 | 14.76 | ok |
| exact-feature | 15.11 | 0.597 [0.589, 0.615] | 6.150 [5.793, 6.506] | 15.1 | 97.6 | 84.30 | ok |
| exact-raster | 24.97 | 0.982 [0.966, 1.011] | 10.175 [9.370, 10.701] | 76.9 | 142.2 | 84.39 | ok |
| gdal-feature | 15.14 | 0.599 [0.591, 0.605] | 6.221 [5.730, 6.440] | 15.1 | 97.4 | 80.39 | ok |
| gdal-raster | 58.17 | 2.262 [2.213, 2.321] | 23.069 [22.334, 24.659] | 176.3 | 177.9 | 80.28 | ok |
| exactextractr | 29.83 | 1.170 [1.155, 1.221] | 11.947 [11.549, 13.828] | 30.0 | 587.5 | — | ok |
| terra-latest-grid | 26.28 | 1.033 [1.023, 1.066] | 10.735 [10.034, 12.004] | 26.0 | 238.4 | — | ok |
| terrio | 13.89 | 0.546 [0.541, 0.573] | 5.727 [5.280, 6.157] | 15.4 | 80.1 | 29.23 | ok |
| cogzilla | 18.35 | 0.718 [0.710, 0.729] | 7.521 [7.160, 7.781] | 18.5 | 251.6 | 205.59 | ok |
| controlledburn | 21.44 | 0.842 [0.834, 0.852] | 8.675 [8.178, 9.091] | 21.0 | 248.9 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 11 | 11 | 57.79 |
| skarve-skv | 242.00 | 8.50 | terrio | 22 | none | -88.80 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.45 | — | 14.113 [12.166, 14.434] | 82.8 | 67.5 | 14.86 | ok |
| skarve-skv (P) | 5.87 | 0.071 [0.069, 0.082] | — | 6.2 | 51.1 | 14.76 | ok |
| exact-feature | 31.85 | 0.382 [0.376, 0.404] | 5.425 [5.097, 5.551] | 62.9 | 127.3 | 84.39 | ok |
| exact-raster | 33.24 | 0.403 [0.395, 0.419] | 5.666 [4.845, 5.929] | 85.1 | 151.4 | 84.16 | ok |
| gdal-feature | 30.96 | 0.370 [0.364, 0.386] | 5.244 [4.450, 5.396] | 62.6 | 128.5 | 80.23 | ok |
| gdal-raster | 64.44 | 0.779 [0.765, 0.795] | 10.879 [9.470, 11.141] | 182.7 | 180.6 | 80.44 | ok |
| exactextractr | 52.06 | 0.627 [0.600, 0.641] | 8.824 [7.496, 9.249] | 83.0 | 626.1 | — | ok |
| terra-latest-grid | 140.75 | 1.684 [1.658, 1.719] | 24.141 [20.632, 24.302] | 141.0 | 263.4 | — | ok |
| terrio | 33.47 | 0.399 [0.388, 0.476] | 5.723 [5.479, 6.235] | 46.7 | 109.6 | 29.23 | ok |
| cogzilla | 62.16 | 0.753 [0.734, 0.768] | 10.658 [9.125, 10.872] | 105.3 | 344.1 | 205.54 | ok |
| controlledburn | 37.69 | 0.457 [0.429, 0.516] | 6.414 [5.611, 7.443] | 69.0 | 323.1 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 755.73 |
| skarve-skv | 242.00 | 8.50 | gdal-feature | 10 | 10 | 85.32 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 87.99 | — | 6.275 [5.947, 6.474] | 88.3 | 68.9 | 14.76 | ok |
| skarve-skv (P) | 14.03 | 0.159 [0.154, 0.168] | — | 15.8 | 54.3 | 14.76 | ok |
| exact-feature | 63.28 | 0.720 [0.708, 0.738] | 4.544 [4.359, 4.658] | 63.3 | 116.9 | 84.12 | ok |
| exact-raster | 42.14 | 0.479 [0.469, 0.488] | 3.014 [2.859, 3.156] | 94.2 | 143.3 | 84.19 | ok |
| gdal-feature | 61.95 | 0.700 [0.664, 0.712] | 4.516 [3.949, 4.566] | 62.1 | 117.1 | 80.21 | ok |
| gdal-raster | 71.55 | 0.810 [0.796, 0.832] | 5.153 [4.841, 5.223] | 184.8 | 178.9 | 80.17 | ok |
| exactextractr | 68.93 | 0.785 [0.767, 0.863] | 4.966 [4.605, 5.588] | 102.0 | 664.7 | — | ok |
| terra-latest-grid | 214.03 | 2.424 [2.385, 2.482] | 15.145 [14.466, 15.927] | 214.0 | 246.1 | — | ok |
| terrio | 54.27 | 0.612 [0.605, 0.642] | 3.901 [3.671, 4.029] | 87.0 | 118.3 | 29.21 | ok |
| cogzilla | 102.32 | 1.161 [1.149, 1.176] | 7.292 [6.929, 7.577] | 102.5 | 263.2 | 205.41 | ok |
| controlledburn | 55.96 | 0.636 [0.586, 0.689] | 3.961 [3.612, 4.462] | 88.0 | 326.3 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 720.18 |
| skarve-skv | 242.00 | 8.50 | exact-raster | 9 | 9 | 128.81 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.54 | — | 0.998 [0.920, 1.052] | 68.1 | 60.9 | 14.75 | ok |
| skarve-skv (P) | 30.85 | 1.002 [0.951, 1.087] | — | 68.1 | 62.0 | 14.86 | ok |
| exact-feature | 69.31 | 2.295 [2.208, 2.329] | 2.270 [2.093, 2.333] | 69.3 | 95.3 | 84.30 | ok |
| exact-raster | 54.55 | 1.793 [1.764, 1.836] | 1.774 [1.626, 1.833] | 54.6 | 98.4 | 84.49 | ok |
| gdal-feature | 33.61 | 1.099 [1.083, 1.138] | 1.087 [1.011, 1.135] | 33.6 | 93.6 | 80.23 | ok |
| gdal-raster | 33.53 | 1.092 [1.073, 1.128] | 1.090 [1.002, 1.123] | 33.5 | 96.4 | 80.26 | ok |
| exactextractr | 117.90 | 3.929 [3.822, 3.981] | 3.852 [3.539, 4.046] | 118.0 | 603.5 | — | ok |
| terra-latest-grid | 313.06 | 10.349 [10.116, 10.701] | 10.164 [9.370, 10.642] | 313.0 | 263.7 | — | ok |
| terrio | 49.63 | 1.637 [1.583, 1.665] | 1.611 [1.498, 1.684] | 175.6 | 90.6 | 29.33 | ok |
| cogzilla | 107.42 | 3.572 [3.447, 3.608] | 3.492 [3.228, 3.609] | 107.7 | 246.0 | 205.24 | ok |
| controlledburn | 35.84 | 1.173 [1.145, 1.240] | 1.161 [1.070, 1.208] | 36.0 | 259.3 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.19 | 0.12 | skarve | no finite | 1 | -10.74 |
| skarve-skv | 7.19 | 0.12 | gdal-raster | 3 | 5 | 16.08 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.24 | — | 2.632 [2.533, 2.874] | 243.7 | 101.3 | 14.77 | ok |
| skarve-skv (P) | 31.36 | 0.380 [0.348, 0.395] | — | 53.2 | 59.7 | 14.86 | ok |
| exact-feature | 137.77 | 1.683 [1.525, 1.739] | 4.392 [4.306, 4.498] | 138.0 | 125.1 | 84.44 | ok |
| exact-raster | 95.30 | 1.162 [1.072, 1.191] | 3.053 [3.006, 3.139] | 147.3 | 144.4 | 84.35 | ok |
| gdal-feature | 115.29 | 1.394 [1.285, 1.449] | 3.665 [3.631, 3.735] | 115.5 | 132.2 | 80.19 | ok |
| gdal-raster | 109.01 | 1.323 [1.214, 1.366] | 3.492 [3.430, 3.554] | 222.0 | 180.1 | 80.26 | ok |
| exactextractr | 179.20 | 2.169 [2.031, 2.313] | 5.736 [5.293, 6.028] | 232.0 | 948.7 | — | ok |
| terra-latest-grid | 3,498.74 | 42.754 [41.849, 45.816] | 111.574 [110.523, 122.172] | 3,498.0 | 252.2 | — | ok |
| terrio | 60.82 | 0.725 [0.634, 0.791] | 1.970 [1.738, 2.062] | 149.2 | 142.0 | 29.22 | ok |
| cogzilla | 287.44 | 3.521 [3.300, 3.577] | 9.175 [9.033, 9.501] | 287.7 | 271.7 | 205.50 | ok |
| controlledburn | 236.48 | 2.915 [2.525, 2.985] | 7.570 [7.250, 7.741] | 290.0 | 507.1 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 5 | 5 | 438.13 |
| skarve-skv | 242.00 | 8.50 | terrio | 9 | 9 | 130.03 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 167.91 | — | 5.860 [5.496, 5.996] | 617.1 | 112.6 | 14.77 | ok |
| skarve-skv (P) | 28.65 | 0.171 [0.167, 0.182] | — | 93.8 | 61.5 | 14.76 | ok |
| exact-feature | 386.18 | 2.301 [2.270, 2.310] | 13.575 [12.647, 13.792] | 387.3 | 135.7 | 84.07 | ok |
| exact-raster | 272.59 | 1.618 [1.608, 1.652] | 9.590 [8.889, 9.713] | 324.8 | 162.9 | 84.41 | ok |
| gdal-feature | 221.17 | 1.322 [1.305, 1.358] | 7.866 [7.208, 7.927] | 221.7 | 142.2 | 80.27 | ok |
| gdal-raster | 215.21 | 1.279 [1.275, 1.300] | 7.479 [6.970, 7.682] | 333.4 | 180.7 | 80.30 | ok |
| exactextractr | 534.55 | 3.177 [3.071, 3.291] | 18.928 [17.054, 19.501] | 536.0 | 655.1 | — | ok |
| terra-latest-grid | 26,807.85 | 158.974 [155.669, 160.115] | 931.655 [874.941, 954.221] | 26,805.0 | 252.3 | — | ok |
| terrio | 62.88 | 0.374 [0.362, 0.395] | 2.217 [2.050, 2.275] | 168.6 | 155.1 | 29.23 | ok |
| cogzilla | 624.21 | 3.719 [3.651, 3.749] | 21.792 [20.385, 22.213] | 624.6 | 282.4 | 205.36 | ok |
| controlledburn | 361.11 | 2.150 [2.093, 2.174] | 12.538 [11.616, 12.955] | 416.0 | 463.4 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 2 | 2 | 1,574.78 |
| skarve-skv | 242.00 | 8.50 | terrio | 8 | 7 | 212.88 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 42.86 | — | 1.473 [1.408, 1.500] | 146.6 | 90.6 | 14.79 | ok |
| skarve-skv (P) | 29.53 | 0.679 [0.667, 0.710] | — | 95.1 | 63.7 | 14.86 | ok |
| exact-feature | 384.09 | 8.871 [8.685, 9.111] | 13.018 [12.722, 13.221] | 387.8 | 136.7 | 84.38 | ok |
| exact-raster | 244.83 | 5.712 [5.532, 5.783] | 8.291 [8.141, 8.471] | 276.6 | 147.4 | 84.18 | ok |
| gdal-feature | 96.77 | 2.237 [2.130, 2.294] | 3.205 [3.154, 3.441] | 98.8 | 131.2 | 80.41 | ok |
| gdal-raster | 71.98 | 1.685 [1.623, 1.769] | 2.439 [2.391, 2.564] | 157.6 | 167.5 | 80.24 | ok |
| exactextractr | 663.22 | 15.339 [14.788, 15.876] | 22.330 [21.406, 23.320] | 697.0 | 936.0 | — | ok |
| terra-latest-grid | 6,140.94 | 143.333 [139.885, 145.781] | 208.650 [205.215, 211.450] | 6,140.0 | 248.0 | — | ok |
| terrio | 72.86 | 1.693 [1.651, 1.794] | 2.471 [2.402, 2.539] | 231.7 | 170.2 | 29.24 | ok |
| cogzilla | 679.73 | 15.830 [15.386, 16.194] | 23.017 [22.607, 23.502] | 679.9 | 294.8 | 205.50 | ok |
| controlledburn | 443.37 | 10.097 [8.163, 11.164] | 14.856 [11.790, 15.463] | 478.0 | 517.1 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 81.33 | 2.21 | skarve | 7 | 7 | 94.70 |
| skarve-skv | 81.33 | 2.21 | gdal-raster | 2 | 2 | 481.09 |

## Current planar terra on five statistics · [more-r-five](../data/rc/public/defaults/measured/more-r-five)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.64 | — | 0.964 [0.935, 1.013] | 4.6 | 51.5 | 14.76 | ok |
| skarve-skv (P) | 3.75 | 1.038 [0.987, 1.069] | — | 4.3 | 51.9 | 14.77 | ok |
| exact-feature | 8.11 | 2.226 [2.145, 2.269] | 2.146 [2.111, 2.207] | 10.1 | 92.4 | 84.30 | ok |
| exact-raster | 7.67 | 2.091 [2.040, 2.202] | 2.049 [1.972, 2.149] | 11.1 | 92.5 | 84.39 | ok |
| gdal-feature | 7.32 | 2.013 [1.980, 2.077] | 1.958 [1.877, 1.990] | 9.7 | 92.2 | 80.25 | ok |
| gdal-raster | 8.45 | 2.329 [2.274, 2.468] | 2.255 [2.179, 2.444] | 15.1 | 92.6 | 80.16 | ok |
| exactextractr | 26.64 | 7.222 [7.122, 8.036] | 7.132 [6.822, 8.053] | 29.0 | 589.7 | — | ok |
| terra-latest-grid | 32.54 | 8.965 [8.848, 9.488] | 8.777 [8.602, 9.587] | 33.0 | 256.0 | — | ok |
| terrio | 4.54 | 1.248 [1.214, 1.298] | 1.177 [1.165, 1.236] | 8.4 | 71.5 | 29.33 | ok |
| cogzilla | 13.22 | 3.604 [3.569, 3.669] | 3.509 [3.442, 3.621] | 14.2 | 243.8 | 205.54 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.70 | 0.06 | skarve | no finite | none | -7.36 |
| skarve-skv | 5.70 | 0.06 | terrio | 8 | 8 | 4.52 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.17 | — | 1.619 [1.461, 1.736] | 58.0 | 63.0 | 14.77 | ok |
| skarve-skv (P) | 11.86 | 0.618 [0.576, 0.685] | — | 39.2 | 53.3 | 14.75 | ok |
| exact-feature | 84.79 | 4.446 [4.125, 4.492] | 7.132 [6.349, 7.397] | 203.4 | 118.2 | 84.31 | ok |
| exact-raster | 103.96 | 5.450 [5.035, 5.566] | 8.815 [7.773, 9.029] | 266.3 | 124.3 | 84.33 | ok |
| gdal-feature | 77.61 | 4.042 [3.739, 4.098] | 6.496 [5.941, 6.706] | 209.4 | 127.9 | 80.22 | ok |
| gdal-raster | 132.70 | 6.881 [6.524, 7.226] | 10.933 [9.894, 11.700] | 315.7 | 139.7 | 80.30 | ok |
| exactextractr | 398.97 | 21.065 [8.792, 21.720] | 32.583 [12.843, 35.426] | 509.0 | 751.8 | — | ok |
| terra-latest-grid | 815.67 | 42.508 [39.047, 43.833] | 68.950 [61.398, 70.955] | 815.0 | 410.9 | — | ok |
| terrio | 34.50 | 1.771 [1.658, 1.822] | 2.937 [2.661, 3.003] | 85.7 | 111.0 | 29.33 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 217.24 | 10.65 | skarve | 30 | none | -121.99 |
| skarve-skv | 217.24 | 10.65 | terrio | 10 | 10 | 77.53 |

## Satellite images above the reader block limit · [satellite-63efb72](../data/rc/measured/satellite-63efb72)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/79b1e4f57a5aa22d235261f1d8e3bf5799026e21)

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.95 | — | 1.218 [1.082, 1.370] | 55.5 | 49.9 | 11.34 | ok |
| skarve-skv (P) | 47.03 | 0.821 [0.730, 0.924] | — | 46.8 | 42.6 | 11.34 | ok |
| exact-feature | 88.51 | 1.516 [1.353, 1.723] | 1.957 [1.640, 2.126] | 88.4 | 106.6 | 68.06 | ok |
| exact-raster | 112.02 | 1.868 [1.715, 2.842] | 2.450 [2.090, 3.075] | 112.0 | 114.8 | 66.95 | ok |
| gdal-feature | 81.40 | 1.420 [1.326, 1.871] | 1.753 [1.435, 1.976] | 81.3 | 102.2 | 65.02 | ok |
| gdal-raster | 128.17 | 2.290 [2.163, 2.541] | 2.823 [2.626, 3.031] | 128.0 | 125.8 | 63.98 | ok |
| exactextractr | 699.22 | 11.165 [4.019, 18.598] | 7.734 [5.173, 20.121] | 699.0 | 726.4 | — | ok |
| terrio | 68.70 | 1.199 [1.078, 1.491] | 1.502 [1.369, 1.691] | 68.6 | 86.5 | 20.03 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |
| cogzilla-blocks | 368.56 | 6.416 [5.891, 7.589] | 7.935 [6.791, 8.847] | 368.4 | 284.1 | 187.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 617.30 | 10.65 | skarve | 70 | none | -590.24 |
| skarve-skv | 617.30 | 10.65 | terrio | 29 | none | -372.13 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.72 | — | 1.422 [1.012, 1.645] | 66.4 | 53.6 | 11.34 | ok |
| skarve-skv (P) | 15.73 | 0.703 [0.608, 0.988] | — | 47.0 | 42.8 | 11.34 | ok |
| exact-feature | 104.19 | 4.524 [4.254, 4.954] | 6.383 [4.746, 7.103] | 226.1 | 106.5 | 67.98 | ok |
| exact-raster | 127.43 | 5.321 [4.837, 6.822] | 7.886 [6.103, 8.761] | 302.4 | 112.7 | 67.52 | ok |
| gdal-feature | 101.22 | 4.364 [3.745, 4.515] | 6.278 [3.833, 6.781] | 237.1 | 115.1 | 64.49 | ok |
| gdal-raster | 158.98 | 7.226 [6.135, 7.510] | 10.333 [7.653, 10.868] | 345.6 | 129.2 | 64.99 | ok |
| exactextractr | 651.32 | 29.459 [11.476, 32.121] | 25.671 [14.555, 54.279] | 757.0 | 751.8 | — | ok |
| terrio | 41.68 | 1.826 [1.715, 2.032] | 2.581 [1.849, 3.240] | 91.2 | 96.6 | 23.28 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |
| cogzilla-blocks | 361.71 | 15.820 [12.900, 17.820] | 22.591 [13.272, 26.070] | 401.6 | 298.9 | 184.17 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 346.91 | 10.65 | skarve | 50 | none | -281.70 |
| skarve-skv | 346.91 | 10.65 | terrio | 14 | 12 | 76.94 |

### fragments · Same pixels in 32 × 32 compressed blocks · 1 CPU

Landsat · 32-pixel blocks · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.98 | — | 0.805 [0.740, 0.836] | 36.6 | 48.0 | 11.35 | ok |
| skarve-skv (P) | 45.18 | 1.243 [1.196, 1.351] | — | 45.0 | 42.6 | 11.34 | ok |
| exact-feature | 100.04 | 2.808 [2.396, 3.018] | 2.199 [2.004, 2.651] | 99.8 | 103.2 | 66.95 | ok |
| exact-raster | 133.20 | 3.763 [3.544, 3.929] | 2.963 [2.812, 3.063] | 133.1 | 109.8 | 67.50 | ok |
| gdal-feature | 87.28 | 2.466 [2.101, 2.865] | 1.970 [1.835, 2.042] | 87.2 | 106.8 | 64.34 | ok |
| gdal-raster | 165.94 | 4.529 [4.157, 5.056] | 3.655 [3.552, 4.144] | 165.8 | 124.3 | 63.95 | ok |
| exactextractr | 657.29 | 16.982 [7.504, 24.771] | 14.949 [6.197, 18.920] | 657.0 | 726.5 | — | ok |
| terrio | 75.08 | 2.104 [1.852, 2.184] | 1.649 [1.516, 1.946] | 75.0 | 86.4 | 24.36 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 3536 source blocks, exceeding limit (512) |
| cogzilla-blocks | 652.76 | 18.234 [16.636, 19.139] | 14.748 [13.757, 15.686] | 652.2 | 276.2 | 189.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 642.54 | 10.65 | skarve | no finite | none | -760.52 |
| skarve-skv | 642.54 | 10.65 | terrio | 22 | none | -143.64 |

### fragments · Same pixels in 32 × 32 compressed blocks · 4 CPUs

Landsat · 32-pixel blocks · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.42 | — | 1.249 [1.041, 1.437] | 44.1 | 45.6 | 11.34 | ok |
| skarve-skv (P) | 17.98 | 0.801 [0.696, 0.960] | — | 49.8 | 43.7 | 11.34 | ok |
| exact-feature | 179.19 | 8.319 [7.226, 9.233] | 10.380 [8.663, 11.386] | 483.2 | 102.5 | 67.14 | ok |
| exact-raster | 260.54 | 12.415 [11.375, 13.043] | 14.496 [13.041, 16.254] | 797.5 | 97.6 | 68.39 | ok |
| gdal-feature | 179.20 | 8.332 [7.328, 9.281] | 10.330 [8.984, 11.359] | 495.8 | 113.3 | 64.60 | ok |
| gdal-raster | 482.17 | 23.354 [20.993, 24.607] | 27.530 [23.796, 30.681] | 1,547.5 | 112.0 | 64.65 | ok |
| exactextractr | 828.33 | 41.161 [17.489, 49.609] | 33.973 [22.519, 56.073] | 1,141.0 | 749.5 | — | ok |
| terrio | 51.38 | 2.419 [2.215, 2.899] | 2.948 [2.482, 3.695] | 116.9 | 97.1 | 24.35 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 3536 source blocks, exceeding limit (512) |
| cogzilla-blocks | 705.65 | 33.052 [29.802, 34.509] | 38.657 [34.883, 44.367] | 738.2 | 279.1 | 185.72 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 10.65 | skarve | 96 | none | -280.56 |
| skarve-skv | 328.93 | 10.65 | terrio | 10 | 9 | 146.88 |

### stack · 20-band 4096² synthetic locality stress · 1 CPU

Synthetic 20-band stress · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 365.59 | — | 1.154 [1.005, 1.250] | 363.4 | 57.0 | 11.35 | ok |
| skarve-skv (P) | 339.37 | 0.866 [0.800, 0.995] | — | 328.4 | 45.4 | 11.34 | ok |
| exact-feature | 958.09 | 2.642 [2.352, 3.013] | 2.867 [2.297, 3.605] | 956.5 | 228.9 | 67.13 | ok |
| exact-raster | 4,521.57 | 12.071 [10.841, 12.949] | 13.216 [12.555, 14.016] | 4,452.4 | 856.4 | 67.88 | ok |
| gdal-feature | 689.78 | 1.836 [1.711, 2.132] | 2.098 [1.877, 2.357] | 686.9 | 189.8 | 63.82 | ok |
| gdal-raster | 4,225.92 | 10.640 [10.025, 11.897] | 12.230 [10.881, 13.751] | 4,207.3 | 361.6 | 65.19 | ok |
| exactextractr | 5,251.65 | 13.766 [10.383, 14.704] | 14.386 [12.283, 16.306] | 5,219.0 | 1,752.7 | — | ok |
| terrio | 623.05 | 1.735 [1.358, 1.959] | 1.964 [1.598, 2.178] | 602.7 | 176.7 | 23.22 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 720 source blocks, exceeding limit (512) |
| cogzilla-blocks | 2,751.90 | 7.610 [6.959, 7.829] | 8.256 [7.541, 9.130] | 2,713.8 | 505.8 | 184.15 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 31,811.62 | 554.34 | skarve | 1214 | none | -31,232.53 |
| skarve-skv | 31,811.62 | 554.34 | terrio | 113 | none | -27,814.54 |

### stack · 20-band 4096² synthetic locality stress · 4 CPUs

Synthetic 20-band stress · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 132.42 | — | 0.967 [0.836, 1.119] | 476.3 | 58.0 | 11.34 | ok |
| skarve-skv (P) | 140.65 | 1.034 [0.894, 1.197] | — | 410.4 | 49.5 | 11.34 | ok |
| exact-feature | 563.98 | 4.202 [3.967, 4.835] | 4.352 [3.314, 4.680] | 1,147.1 | 254.3 | 67.43 | ok |
| exact-raster | 1,791.45 | 13.885 [12.428, 15.636] | 14.094 [10.460, 15.469] | 5,751.5 | 743.8 | 68.06 | ok |
| gdal-feature | 381.13 | 2.827 [2.515, 3.121] | 2.710 [2.433, 2.916] | 994.2 | 215.3 | 65.04 | ok |
| gdal-raster | 1,949.45 | 14.566 [13.227, 15.377] | 13.930 [12.383, 15.338] | 5,539.6 | 359.4 | 64.03 | ok |
| exactextractr | 4,021.69 | 29.579 [27.650, 32.862] | 28.586 [23.363, 31.793] | 4,738.0 | 1,902.9 | — | ok |
| terrio | 256.14 | 2.036 [1.825, 2.244] | 2.035 [1.494, 2.224] | 723.8 | 251.6 | 23.42 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 720 source blocks, exceeding limit (512) |
| cogzilla-blocks | 2,532.73 | 18.375 [17.045, 21.636] | 17.963 [14.580, 21.621] | 2,906.2 | 558.8 | 184.13 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 14,943.99 | 554.34 | skarve | no finite | none | -15,072.40 |
| skarve-skv | 14,943.99 | 554.34 | terrio | 130 | none | -13,295.55 |

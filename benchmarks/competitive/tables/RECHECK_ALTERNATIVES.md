# Alternative algorithms and prepared representations · `3071aa4`

[Report](../RECHECK.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/recheck/export/cells.csv) · [Paired records](../data/recheck/export/pairs.csv) · [Preprocessing](../data/recheck/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/recheck/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Rectangular summed-area table · [rectangles](../data/recheck/public/methods/measured/rectangles)

AMD EPYC 7763 64-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344814237](https://github.com/FlorentCf/skarve/actions/runs/52344814237) · [Measured build and worker](../data/recheck/public/methods/receipt.json)

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 151.01 | — | 1.096 [1.028, 1.113] | 151.0 | 67.0 | 14.87 | ok |
| skarve-skv (P) | 136.96 | 0.913 [0.899, 0.973] | — | 136.9 | 105.6 | 14.86 | ok |
| exact-feature | 426.63 | 2.810 [2.794, 2.859] | 3.110 [2.920, 3.132] | 426.6 | 123.5 | 84.09 | ok |
| exact-raster | 282.00 | 1.867 [1.855, 1.894] | 2.058 [1.959, 2.068] | 281.9 | 147.0 | 84.06 | ok |
| gdal-feature | 58.40 | 0.388 [0.382, 0.391] | 0.425 [0.421, 0.432] | 58.3 | 121.0 | 80.26 | ok |
| gdal-raster | 110.02 | 0.726 [0.701, 0.733] | 0.787 [0.733, 0.815] | 110.0 | 187.0 | 80.11 | ok |
| terrio | 132.54 | 0.878 [0.861, 0.891] | 0.970 [0.916, 0.978] | 132.5 | 140.1 | 28.40 | ok |
| numpy-direct | 157.10 | 1.035 [1.026, 1.050] | 1.147 [1.051, 1.153] | 157.0 | 367.9 | 221.25 | ok |
| numpy-integral (P) | 43.52 | 0.289 [0.285, 0.293] | 0.318 [0.295, 0.321] | 43.5 | 255.3 | 221.25 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 131.30 | 2.21 | skarve | 10 | 12 | 20.22 |
| skarve-skv | 131.30 | 2.21 | gdal-feature | no finite | none | -1,173.20 |
| numpy-integral | 131.83 | 40.12 | skarve | 2 | 2 | 1,264.08 |
| numpy-integral | 131.83 | 40.12 | gdal-feature | 9 | 9 | 70.66 |
| numpy-integral | 131.83 | 40.12 | numpy-direct | 2 | 2 | 1,327.79 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.75 | — | 1.062 [1.055, 1.077] | 181.3 | 60.4 | 14.87 | ok |
| skarve-skv (P) | 50.74 | 0.942 [0.929, 0.948] | — | 180.3 | 37.2 | 14.77 | ok |
| exact-feature | 463.17 | 8.550 [8.461, 8.707] | 9.107 [9.028, 9.246] | 471.0 | 141.9 | 84.12 | ok |
| exact-raster | 264.18 | 4.911 [4.786, 4.973] | 5.230 [5.127, 5.295] | 293.4 | 147.4 | 84.20 | ok |
| gdal-feature | 100.20 | 1.859 [1.835, 1.918] | 1.985 [1.945, 2.065] | 111.3 | 124.8 | 80.05 | ok |
| gdal-raster | 77.79 | 1.436 [1.416, 1.458] | 1.533 [1.501, 1.548] | 161.5 | 167.2 | 80.07 | ok |
| terrio | 63.69 | 1.185 [1.153, 1.190] | 1.253 [1.225, 1.279] | 205.5 | 160.1 | 28.29 | ok |
| numpy-direct | 132.06 | 2.450 [2.420, 2.462] | 2.602 [2.584, 2.619] | 196.5 | 349.3 | 221.26 | ok |
| numpy-integral (P) | 43.04 | 0.796 [0.784, 0.815] | 0.848 [0.836, 0.858] | 43.0 | 255.1 | 220.98 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 77.21 | 2.21 | skarve | 26 | none | -34.69 |
| skarve-skv | 77.21 | 2.21 | terrio | 6 | 7 | 89.25 |
| numpy-integral | 132.66 | 40.12 | skarve | 13 | 13 | 11.03 |
| numpy-integral | 132.66 | 40.12 | terrio | 7 | 7 | 134.97 |
| numpy-integral | 132.66 | 40.12 | numpy-direct | 2 | 2 | 1,026.56 |

## Sparse coverage libraries · [sparse](../data/recheck/public/coverage/measured/sparse)

AMD EPYC 9V45 96-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52349767700](https://github.com/FlorentCf/skarve/actions/runs/52349767700) · [Measured build and worker](../data/recheck/public/coverage/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.15 | — | 4.051 [3.981, 4.254] | 8.1 | 35.1 | 14.77 | ok |
| skarve-skv (P) | 2.00 | 0.247 [0.235, 0.251] | — | 2.0 | 24.8 | 14.77 | ok |
| exact-feature | 9.90 | 1.215 [1.166, 1.238] | 4.913 [4.715, 4.994] | 9.9 | 97.7 | 84.20 | ok |
| exact-raster | 39.42 | 4.124 [3.650, 5.201] | 17.129 [14.971, 21.113] | 39.3 | 133.8 | 84.03 | ok |
| gdal-feature | 10.02 | 1.226 [1.197, 1.256] | 5.026 [4.880, 5.173] | 10.0 | 97.4 | 80.32 | ok |
| gdal-raster | 63.80 | 7.597 [7.268, 7.922] | 30.920 [28.367, 32.234] | 63.7 | 170.2 | 80.20 | ok |
| terrio | 6.91 | 0.840 [0.787, 0.881] | 3.321 [3.237, 3.621] | 6.9 | 80.1 | 29.32 | ok |
| controlledburn-rs | 10.79 | 1.332 [1.284, 1.347] | 5.399 [5.132, 5.524] | 10.8 | 263.9 | 231.99 | ok |
| burnscars | 10.85 | 1.325 [1.258, 1.350] | 5.365 [5.141, 5.582] | 10.8 | 263.8 | 232.01 | ok |
| exactcover | 10.78 | 1.317 [1.264, 1.347] | 5.359 [5.129, 5.471] | 10.7 | 264.1 | 232.00 | ok |
| controlledburn | 15.17 | 1.876 [1.798, 1.945] | 7.602 [7.375, 7.790] | 15.0 | 248.8 | — | ok |
| gridburn | 15.41 | 1.868 [1.774, 1.937] | 7.643 [7.402, 7.910] | 15.0 | 250.1 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 294.11 | 8.50 | skarve | 48 | none | -210.67 |
| skarve-skv | 294.11 | 8.50 | terrio | 60 | none | -228.99 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.12 | — | 3.828 [3.655, 3.889] | 8.5 | 30.1 | 14.86 | ok |
| skarve-skv (P) | 2.13 | 0.261 [0.257, 0.274] | — | 2.4 | 24.1 | 14.76 | ok |
| exact-feature | 9.94 | 1.217 [1.199, 1.278] | 4.683 [4.487, 4.973] | 9.9 | 97.9 | 84.32 | ok |
| exact-raster | 14.86 | 1.812 [1.794, 1.868] | 6.930 [6.606, 7.458] | 43.3 | 142.1 | 84.34 | ok |
| gdal-feature | 9.97 | 1.231 [1.204, 1.245] | 4.690 [4.435, 4.816] | 10.0 | 97.1 | 80.11 | ok |
| gdal-raster | 38.43 | 4.575 [4.273, 4.814] | 17.224 [16.174, 18.425] | 107.3 | 178.1 | 80.30 | ok |
| terrio | 6.94 | 0.881 [0.842, 0.933] | 3.261 [3.178, 3.625] | 8.6 | 80.1 | 29.32 | ok |
| controlledburn-rs | 10.77 | 1.318 [1.297, 1.345] | 5.018 [4.902, 5.230] | 10.8 | 263.9 | 232.03 | ok |
| burnscars | 10.83 | 1.324 [1.294, 1.353] | 5.033 [4.858, 5.251] | 10.8 | 263.7 | 231.83 | ok |
| exactcover | 10.60 | 1.303 [1.271, 1.338] | 4.944 [4.752, 5.195] | 10.6 | 264.1 | 232.04 | ok |
| controlledburn | 15.36 | 1.897 [1.837, 1.935] | 7.095 [6.809, 7.396] | 15.0 | 248.7 | — | ok |
| gridburn | 15.08 | 1.865 [1.797, 2.053] | 7.084 [6.850, 7.746] | 15.0 | 250.2 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 170.40 | 8.50 | skarve | 29 | none | -90.86 |
| skarve-skv | 170.40 | 8.50 | terrio | 36 | none | -102.02 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 32.30 | — | 6.130 [5.744, 6.317] | 32.3 | 41.0 | 14.77 | ok |
| skarve-skv (P) | 5.29 | 0.163 [0.158, 0.174] | — | 5.2 | 24.9 | 14.76 | ok |
| exact-feature | 35.50 | 1.070 [1.053, 1.148] | 6.598 [6.338, 7.036] | 35.5 | 115.3 | 84.36 | ok |
| exact-raster | 43.46 | 1.304 [1.099, 1.423] | 7.482 [6.873, 8.441] | 43.4 | 139.6 | 84.05 | ok |
| gdal-feature | 34.64 | 1.068 [1.042, 1.082] | 6.555 [6.423, 6.720] | 34.6 | 114.5 | 80.20 | ok |
| gdal-raster | 68.04 | 2.117 [2.043, 2.144] | 12.866 [12.366, 13.170] | 67.9 | 172.2 | 80.39 | ok |
| terrio | 24.16 | 0.739 [0.698, 0.821] | 4.535 [4.252, 4.868] | 24.1 | 98.9 | 29.33 | ok |
| controlledburn-rs | 35.51 | 1.096 [1.057, 1.109] | 6.677 [6.295, 6.924] | 35.5 | 280.3 | 232.12 | ok |
| burnscars | 35.24 | 1.094 [1.048, 1.103] | 6.689 [6.242, 6.820] | 35.2 | 280.0 | 231.82 | ok |
| exactcover | 35.27 | 1.082 [1.053, 1.124] | 6.603 [6.479, 6.914] | 35.3 | 282.5 | 231.95 | ok |
| controlledburn | 38.29 | 1.175 [1.097, 1.567] | 7.268 [6.408, 9.748] | 39.0 | 316.5 | — | ok |
| gridburn | 43.03 | 1.343 [1.185, 1.418] | 8.094 [7.130, 8.863] | 43.0 | 315.3 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 294.11 | 8.50 | skarve | 11 | 11 | 57.41 |
| skarve-skv | 294.11 | 8.50 | terrio | 16 | none | -48.03 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.54 | — | 6.291 [6.108, 6.406] | 33.9 | 40.8 | 14.85 | ok |
| skarve-skv (P) | 5.28 | 0.159 [0.156, 0.164] | — | 5.6 | 24.3 | 14.77 | ok |
| exact-feature | 19.14 | 0.568 [0.558, 0.578] | 3.577 [3.463, 3.654] | 37.3 | 130.2 | 84.37 | ok |
| exact-raster | 19.79 | 0.589 [0.576, 0.614] | 3.726 [3.577, 3.918] | 48.2 | 148.8 | 84.34 | ok |
| gdal-feature | 18.49 | 0.551 [0.540, 0.564] | 3.437 [3.359, 3.635] | 36.5 | 131.4 | 80.42 | ok |
| gdal-raster | 42.47 | 1.277 [1.237, 1.298] | 7.927 [7.773, 8.165] | 113.1 | 180.3 | 80.18 | ok |
| terrio | 17.60 | 0.523 [0.504, 0.636] | 3.327 [3.191, 3.886] | 24.3 | 110.3 | 29.23 | ok |
| controlledburn-rs | 19.14 | 0.569 [0.553, 0.577] | 3.540 [3.464, 3.673] | 36.9 | 292.8 | 231.99 | ok |
| burnscars | 18.73 | 0.556 [0.547, 0.580] | 3.516 [3.411, 3.635] | 36.9 | 294.6 | 232.11 | ok |
| exactcover | 21.14 | 0.631 [0.622, 0.650] | 3.975 [3.873, 4.114] | 38.7 | 296.0 | 231.85 | ok |
| controlledburn | 26.04 | 0.768 [0.694, 0.949] | 4.863 [4.423, 6.082] | 44.0 | 323.1 | — | ok |
| gridburn | 29.10 | 0.868 [0.799, 0.967] | 5.294 [5.006, 6.194] | 48.0 | 328.7 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 170.40 | 8.50 | skarve | 7 | 7 | 195.07 |
| skarve-skv | 170.40 | 8.50 | terrio | 14 | 13 | 2.50 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.13 | — | 2.988 [2.956, 3.069] | 48.1 | 43.5 | 14.87 | ok |
| skarve-skv (P) | 16.17 | 0.335 [0.326, 0.338] | — | 16.1 | 27.1 | 14.76 | ok |
| exact-feature | 43.40 | 0.893 [0.868, 0.901] | 2.681 [2.634, 2.733] | 43.3 | 106.9 | 84.33 | ok |
| exact-raster | 51.70 | 1.070 [0.892, 1.149] | 3.223 [2.725, 3.401] | 51.6 | 135.0 | 84.34 | ok |
| gdal-feature | 37.55 | 0.771 [0.746, 0.813] | 2.315 [2.273, 2.418] | 37.5 | 110.4 | 80.34 | ok |
| gdal-raster | 73.86 | 1.533 [1.483, 1.557] | 4.584 [4.530, 4.705] | 73.8 | 171.0 | 80.33 | ok |
| terrio | 43.44 | 0.899 [0.869, 0.915] | 2.689 [2.629, 2.728] | 43.2 | 96.3 | 29.21 | ok |
| controlledburn-rs | 40.84 | 0.853 [0.836, 0.878] | 2.548 [2.505, 2.889] | 40.7 | 286.8 | 232.14 | ok |
| burnscars | 41.54 | 0.862 [0.837, 0.877] | 2.564 [2.529, 2.714] | 41.5 | 287.8 | 231.88 | ok |
| exactcover | 39.69 | 0.817 [0.805, 0.829] | 2.447 [2.413, 2.508] | 39.7 | 288.2 | 232.07 | ok |
| controlledburn | 52.72 | 1.031 [0.930, 1.129] | 3.231 [2.895, 3.337] | 53.0 | 317.8 | — | ok |
| gridburn | 55.18 | 1.143 [1.122, 1.519] | 3.436 [3.334, 4.976] | 56.0 | 321.2 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 294.11 | 8.50 | skarve | 10 | 10 | 144.38 |
| skarve-skv | 294.11 | 8.50 | gdal-feature | 14 | none | -10.42 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.60 | — | 3.098 [3.071, 3.131] | 48.9 | 42.8 | 14.88 | ok |
| skarve-skv (P) | 15.79 | 0.323 [0.319, 0.326] | — | 16.8 | 27.6 | 14.87 | ok |
| exact-feature | 41.61 | 0.854 [0.846, 0.874] | 2.649 [2.589, 2.715] | 41.6 | 116.7 | 84.18 | ok |
| exact-raster | 26.35 | 0.543 [0.537, 0.568] | 1.684 [1.653, 1.759] | 54.2 | 143.3 | 84.22 | ok |
| gdal-feature | 36.67 | 0.758 [0.747, 0.768] | 2.354 [2.320, 2.378] | 36.7 | 120.1 | 80.07 | ok |
| gdal-raster | 46.01 | 0.941 [0.930, 1.016] | 2.941 [2.882, 3.208] | 111.2 | 179.1 | 80.36 | ok |
| terrio | 33.10 | 0.681 [0.642, 0.717] | 2.068 [2.018, 2.253] | 53.0 | 115.3 | 29.33 | ok |
| controlledburn-rs | 22.86 | 0.467 [0.460, 0.483] | 1.455 [1.403, 1.485] | 41.3 | 301.2 | 232.13 | ok |
| burnscars | 21.08 | 0.435 [0.423, 0.447] | 1.343 [1.306, 1.369] | 42.7 | 301.1 | 231.97 | ok |
| exactcover | 20.43 | 0.421 [0.411, 0.438] | 1.305 [1.276, 1.372] | 41.2 | 302.2 | 232.06 | ok |
| controlledburn | 37.33 | 0.766 [0.708, 0.876] | 2.393 [2.164, 2.718] | 56.0 | 327.3 | — | ok |
| gridburn | 39.73 | 0.818 [0.764, 0.922] | 2.540 [2.413, 2.838] | 59.0 | 327.7 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 170.40 | 8.50 | skarve | 6 | 6 | 258.04 |
| skarve-skv | 170.40 | 8.50 | exactcover | 37 | none | -97.88 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 70.72 | — | 1.624 [1.613, 1.664] | 70.6 | 53.2 | 14.76 | ok |
| skarve-skv (P) | 43.18 | 0.616 [0.601, 0.620] | — | 43.2 | 33.8 | 14.87 | ok |
| exact-feature | 83.12 | 1.173 [1.163, 1.189] | 1.923 [1.897, 1.961] | 83.1 | 119.9 | 84.33 | ok |
| exact-raster | 73.59 | 1.041 [1.032, 1.044] | 1.714 [1.676, 1.728] | 73.5 | 136.1 | 84.20 | ok |
| gdal-feature | 75.48 | 1.067 [1.063, 1.077] | 1.747 [1.726, 1.768] | 75.4 | 119.7 | 80.25 | ok |
| gdal-raster | 95.67 | 1.352 [1.348, 1.362] | 2.227 [2.188, 2.250] | 95.5 | 172.1 | 80.16 | ok |
| terrio | 53.04 | 0.749 [0.731, 0.791] | 1.228 [1.205, 1.303] | 53.0 | 127.3 | 29.33 | ok |
| controlledburn-rs | 68.63 | 0.973 [0.958, 0.979] | 1.588 [1.548, 1.623] | 68.6 | 367.6 | 231.96 | ok |
| burnscars | 70.57 | 1.009 [0.980, 1.014] | 1.638 [1.609, 1.674] | 70.5 | 367.7 | 231.78 | ok |
| exactcover | 68.64 | 0.970 [0.941, 0.993] | 1.601 [1.558, 1.611] | 68.6 | 367.7 | 231.99 | ok |
| controlledburn | 221.32 | 3.122 [3.008, 3.292] | 5.126 [4.873, 5.368] | 219.0 | 502.9 | — | ok |
| gridburn | 234.55 | 3.325 [3.122, 3.619] | 5.508 [5.183, 5.829] | 235.0 | 531.3 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 294.11 | 8.50 | skarve | 11 | 11 | 62.48 |
| skarve-skv | 294.11 | 8.50 | terrio | 30 | none | -162.67 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 37.61 | — | 1.406 [1.299, 1.468] | 78.1 | 74.6 | 14.77 | ok |
| skarve-skv (P) | 26.63 | 0.711 [0.681, 0.770] | — | 51.2 | 33.4 | 14.74 | ok |
| exact-feature | 82.79 | 2.259 [2.118, 2.411] | 3.130 [3.080, 3.242] | 83.0 | 124.4 | 84.37 | ok |
| exact-raster | 59.33 | 1.634 [1.520, 1.755] | 2.227 [2.188, 2.280] | 88.4 | 144.4 | 84.32 | ok |
| gdal-feature | 74.35 | 1.986 [1.881, 2.152] | 2.777 [2.736, 2.839] | 74.7 | 131.9 | 80.20 | ok |
| gdal-raster | 70.54 | 1.941 [1.799, 2.049] | 2.626 [2.612, 2.767] | 137.9 | 179.9 | 80.35 | ok |
| terrio | 29.48 | 0.785 [0.739, 0.878] | 1.117 [1.041, 1.212] | 72.1 | 127.9 | 29.33 | ok |
| controlledburn-rs | 35.82 | 0.949 [0.913, 1.067] | 1.358 [1.322, 1.429] | 75.8 | 379.7 | 232.08 | ok |
| burnscars | 37.11 | 0.986 [0.939, 1.131] | 1.399 [1.370, 1.492] | 80.2 | 380.3 | 231.96 | ok |
| exactcover | 35.60 | 0.975 [0.916, 1.034] | 1.344 [1.313, 1.406] | 75.2 | 373.6 | 231.91 | ok |
| controlledburn | 235.77 | 6.594 [6.038, 6.971] | 8.944 [8.381, 9.562] | 265.0 | 515.1 | — | ok |
| gridburn | 243.37 | 6.615 [6.347, 6.906] | 9.218 [8.827, 9.710] | 273.0 | 513.6 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 170.40 | 8.50 | skarve | 16 | none | -35.66 |
| skarve-skv | 170.40 | 8.50 | terrio | 60 | none | -129.23 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.01 | — | 0.912 [0.895, 0.956] | 34.9 | 41.7 | 14.79 | ok |
| skarve-skv (P) | 38.06 | 1.096 [1.046, 1.117] | — | 38.0 | 38.3 | 14.87 | ok |
| exact-feature | 39.27 | 1.132 [1.081, 1.179] | 1.032 [1.009, 1.064] | 39.2 | 95.2 | 84.21 | ok |
| exact-raster | 36.80 | 1.054 [1.010, 1.099] | 0.960 [0.952, 0.994] | 36.7 | 98.1 | 84.38 | ok |
| gdal-feature | 24.70 | 0.710 [0.676, 0.728] | 0.648 [0.638, 0.663] | 24.6 | 93.6 | 80.36 | ok |
| gdal-raster | 25.24 | 0.724 [0.691, 0.742] | 0.667 [0.650, 0.674] | 25.1 | 96.1 | 80.06 | ok |
| terrio | 70.19 | 1.983 [1.933, 2.069] | 1.835 [1.802, 1.883] | 70.1 | 85.7 | 29.33 | ok |
| controlledburn-rs | 18.92 | 0.547 [0.518, 0.572] | 0.493 [0.487, 0.519] | 18.8 | 272.8 | 232.03 | ok |
| burnscars | 17.84 | 0.514 [0.491, 0.544] | 0.467 [0.458, 0.502] | 17.8 | 273.1 | 232.12 | ok |
| exactcover | 21.06 | 0.604 [0.576, 0.630] | 0.543 [0.539, 0.576] | 21.0 | 272.8 | 232.14 | ok |
| controlledburn | 27.49 | 0.805 [0.747, 0.828] | 0.730 [0.700, 0.765] | 28.0 | 259.7 | — | ok |
| gridburn | 40.94 | 1.194 [1.115, 1.216] | 1.068 [1.039, 1.103] | 41.0 | 260.4 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.82 | 0.12 | skarve | no finite | none | -47.22 |
| skarve-skv | 5.82 | 0.12 | burnscars | no finite | none | -269.69 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.42 | — | 0.992 [0.963, 1.066] | 40.2 | 41.7 | 14.77 | ok |
| skarve-skv (P) | 19.56 | 1.008 [0.938, 1.039] | — | 41.8 | 40.8 | 14.87 | ok |
| exact-feature | 38.10 | 1.939 [1.787, 1.986] | 1.933 [1.882, 1.969] | 38.1 | 95.4 | 84.32 | ok |
| exact-raster | 36.02 | 1.841 [1.661, 1.912] | 1.832 [1.749, 1.881] | 36.0 | 98.1 | 84.25 | ok |
| gdal-feature | 24.15 | 1.242 [1.117, 1.264] | 1.226 [1.176, 1.246] | 24.1 | 93.5 | 80.25 | ok |
| gdal-raster | 24.73 | 1.275 [1.150, 1.300] | 1.259 [1.211, 1.280] | 24.7 | 96.5 | 80.34 | ok |
| terrio | 29.90 | 1.535 [1.382, 1.588] | 1.528 [1.455, 1.552] | 104.2 | 89.7 | 29.33 | ok |
| controlledburn-rs | 15.63 | 0.777 [0.701, 0.826] | 0.778 [0.697, 0.818] | 20.3 | 274.4 | 232.05 | ok |
| burnscars | 14.11 | 0.696 [0.668, 0.733] | 0.703 [0.685, 0.723] | 21.3 | 274.1 | 231.86 | ok |
| exactcover | 14.20 | 0.728 [0.697, 0.768] | 0.722 [0.712, 0.754] | 22.4 | 273.8 | 232.18 | ok |
| controlledburn | 26.84 | 1.323 [1.292, 1.426] | 1.360 [1.297, 1.421] | 27.0 | 259.5 | — | ok |
| gridburn | 39.16 | 2.001 [1.909, 2.078] | 2.008 [1.971, 2.050] | 39.0 | 260.4 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.67 | 0.12 | skarve | no finite | 3 | -2.52 |
| skarve-skv | 5.67 | 0.12 | burnscars | no finite | none | -80.60 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 105.96 | — | 1.385 [1.355, 1.398] | 105.9 | 58.3 | 14.87 | ok |
| skarve-skv (P) | 76.81 | 0.722 [0.715, 0.738] | — | 76.7 | 48.1 | 14.74 | ok |
| exact-feature | 202.58 | 1.905 [1.855, 1.931] | 2.627 [2.549, 2.670] | 202.5 | 122.1 | 84.27 | ok |
| exact-raster | 184.40 | 1.731 [1.700, 1.836] | 2.401 [2.389, 2.528] | 184.4 | 141.5 | 84.31 | ok |
| gdal-feature | 134.65 | 1.268 [1.260, 1.291] | 1.754 [1.728, 1.769] | 134.6 | 120.3 | 80.57 | ok |
| gdal-raster | 161.55 | 1.517 [1.500, 1.553] | 2.100 [2.063, 2.140] | 161.5 | 173.0 | 80.19 | ok |
| terrio | 69.31 | 0.648 [0.623, 0.683] | 0.900 [0.857, 0.948] | 69.2 | 140.6 | 29.23 | ok |
| controlledburn-rs | 88.52 | 0.822 [0.782, 0.852] | 1.148 [1.087, 1.167] | 88.2 | 363.9 | 232.05 | ok |
| burnscars | 96.30 | 0.909 [0.890, 0.919] | 1.261 [1.224, 1.269] | 96.3 | 364.0 | 232.12 | ok |
| exactcover | 78.46 | 0.740 [0.718, 0.749] | 1.016 [0.999, 1.030] | 78.3 | 363.8 | 231.88 | ok |
| controlledburn | 337.36 | 3.151 [2.990, 3.199] | 4.378 [4.297, 4.459] | 337.0 | 448.3 | — | ok |
| gridburn | 372.89 | 3.477 [3.252, 3.544] | 4.824 [4.726, 4.955] | 373.0 | 449.1 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 294.11 | 8.50 | skarve | 11 | 10 | 106.54 |
| skarve-skv | 294.11 | 8.50 | terrio | no finite | none | -384.96 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.60 | — | 1.632 [1.513, 1.688] | 126.7 | 75.1 | 14.87 | ok |
| skarve-skv (P) | 31.73 | 0.613 [0.592, 0.661] | — | 104.1 | 35.9 | 14.86 | ok |
| exact-feature | 208.46 | 4.073 [3.815, 4.274] | 6.678 [6.067, 6.899] | 209.5 | 135.8 | 84.23 | ok |
| exact-raster | 174.38 | 3.411 [3.201, 3.509] | 5.545 [5.285, 5.779] | 204.4 | 164.4 | 84.32 | ok |
| gdal-feature | 140.49 | 2.758 [2.574, 2.863] | 4.522 [4.246, 4.660] | 142.5 | 137.8 | 80.32 | ok |
| gdal-raster | 144.16 | 2.811 [2.617, 2.988] | 4.532 [4.319, 4.807] | 219.4 | 180.8 | 80.43 | ok |
| terrio | 35.41 | 0.700 [0.635, 0.720] | 1.095 [1.025, 1.179] | 93.2 | 154.2 | 29.32 | ok |
| controlledburn-rs | 58.99 | 1.167 [1.068, 1.196] | 1.815 [1.718, 1.964] | 140.8 | 378.1 | 232.03 | ok |
| burnscars | 56.23 | 1.100 [1.035, 1.132] | 1.811 [1.666, 1.847] | 149.0 | 372.2 | 231.79 | ok |
| exactcover | 51.15 | 0.985 [0.956, 1.037] | 1.629 [1.539, 1.650] | 127.8 | 371.9 | 232.03 | ok |
| controlledburn | 333.07 | 6.561 [5.926, 6.765] | 10.702 [9.624, 10.889] | 363.0 | 463.6 | — | ok |
| gridburn | 367.69 | 7.160 [6.901, 7.404] | 11.621 [10.191, 12.198] | 398.0 | 497.2 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 170.40 | 8.50 | skarve | 9 | 9 | 86.94 |
| skarve-skv | 170.40 | 8.50 | terrio | 47 | none | -127.68 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 85.36 | — | 1.096 [1.008, 1.142] | 85.2 | 67.1 | 14.76 | ok |
| skarve-skv (P) | 77.08 | 0.913 [0.876, 0.992] | — | 77.0 | 79.8 | 14.86 | ok |
| exact-feature | 169.79 | 1.989 [1.904, 2.040] | 2.222 [2.017, 2.236] | 169.7 | 123.1 | 84.21 | ok |
| exact-raster | 151.92 | 1.765 [1.730, 1.810] | 1.976 [1.829, 2.002] | 151.8 | 147.1 | 84.13 | ok |
| gdal-feature | 40.13 | 0.464 [0.456, 0.481] | 0.525 [0.499, 0.535] | 40.1 | 119.1 | 80.11 | ok |
| gdal-raster | 85.07 | 0.975 [0.954, 1.002] | 1.086 [0.982, 1.106] | 84.9 | 187.0 | 80.46 | ok |
| terrio | 92.04 | 1.067 [1.044, 1.083] | 1.180 [1.075, 1.211] | 91.9 | 147.4 | 29.25 | ok |
| controlledburn-rs | 93.77 | 1.092 [1.057, 1.106] | 1.200 [1.138, 1.241] | 93.6 | 382.7 | 232.04 | ok |
| burnscars | 109.54 | 1.269 [1.228, 1.307] | 1.422 [1.287, 1.455] | 109.4 | 382.1 | 232.18 | ok |
| exactcover | 74.15 | 0.862 [0.842, 0.892] | 0.959 [0.879, 0.985] | 74.1 | 381.9 | 232.04 | ok |
| controlledburn | 403.67 | 4.570 [3.111, 4.876] | 4.951 [3.312, 5.400] | 404.0 | 499.3 | — | ok |
| gridburn | 322.57 | 3.638 [2.445, 4.010] | 4.057 [2.711, 4.368] | 322.0 | 498.4 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 91.38 | 2.21 | skarve | 12 | none | -13.41 |
| skarve-skv | 91.38 | 2.21 | gdal-feature | no finite | none | -577.60 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.03 | — | 1.070 [1.052, 1.100] | 109.8 | 62.5 | 14.87 | ok |
| skarve-skv (P) | 31.66 | 0.935 [0.909, 0.950] | — | 112.3 | 36.1 | 14.80 | ok |
| exact-feature | 185.57 | 5.498 [5.220, 5.603] | 5.874 [5.607, 5.946] | 189.5 | 138.9 | 84.40 | ok |
| exact-raster | 143.97 | 4.237 [4.053, 4.420] | 4.560 [4.459, 4.609] | 162.9 | 147.4 | 84.33 | ok |
| gdal-feature | 63.91 | 1.884 [1.784, 1.952] | 2.007 [1.976, 2.054] | 70.4 | 127.1 | 80.26 | ok |
| gdal-raster | 56.85 | 1.660 [1.613, 1.738] | 1.808 [1.787, 1.835] | 116.4 | 167.6 | 80.32 | ok |
| terrio | 46.35 | 1.332 [1.303, 1.406] | 1.433 [1.406, 1.490] | 138.3 | 166.7 | 29.22 | ok |
| controlledburn-rs | 60.45 | 1.784 [1.723, 1.846] | 1.918 [1.894, 1.967] | 132.4 | 403.8 | 231.89 | ok |
| burnscars | 59.41 | 1.727 [1.695, 1.804] | 1.849 [1.823, 1.926] | 150.1 | 394.0 | 232.00 | ok |
| exactcover | 44.56 | 1.316 [1.252, 1.383] | 1.404 [1.382, 1.442] | 95.7 | 393.4 | 232.02 | ok |
| controlledburn | 394.57 | 11.416 [7.513, 12.260] | 12.634 [8.249, 12.822] | 415.0 | 515.8 | — | ok |
| gridburn | 316.94 | 9.488 [5.173, 9.894] | 10.070 [5.617, 10.421] | 338.0 | 521.1 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 48.37 | 2.21 | skarve | 21 | none | -18.83 |
| skarve-skv | 48.37 | 2.21 | exactcover | 4 | 4 | 119.92 |

## Reusable geometry weights · [operators](../data/recheck/public/operators/measured/operators)

Intel(R) Xeon(R) 6975P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52347626004](https://github.com/FlorentCf/skarve/actions/runs/52347626004) · [Measured build and worker](../data/recheck/public/operators/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.91 | — | 4.729 [4.568, 4.968] | 10.1 | 30.2 | 14.88 | ok |
| skarve-skv (P) | 2.07 | 0.211 [0.201, 0.219] | — | 2.3 | 24.3 | 14.76 | ok |
| exact-feature | 12.76 | 1.288 [1.256, 1.309] | 6.187 [5.814, 6.343] | 12.8 | 98.0 | 84.58 | ok |
| exact-raster | 20.97 | 2.060 [2.022, 2.202] | 10.130 [9.317, 10.413] | 61.6 | 142.1 | 84.23 | ok |
| gdal-feature | 12.87 | 1.289 [1.258, 1.313] | 6.188 [5.798, 6.456] | 12.9 | 97.3 | 80.27 | ok |
| gdal-raster | 47.80 | 4.850 [4.699, 4.875] | 23.163 [20.604, 23.986] | 138.5 | 178.1 | 80.39 | ok |
| terrio | 10.59 | 1.068 [1.041, 1.086] | 5.135 [4.909, 5.243] | 11.5 | 80.2 | 29.34 | ok |
| controlledburn-rs | 13.14 | 1.321 [1.300, 1.348] | 6.370 [5.989, 6.585] | 13.1 | 263.9 | 231.98 | ok |
| burnscars | 13.10 | 1.314 [1.288, 1.341] | 6.341 [5.995, 6.507] | 13.1 | 264.1 | 232.08 | ok |
| exactcover | 13.20 | 1.324 [1.285, 1.342] | 6.309 [6.030, 6.565] | 13.2 | 264.1 | 231.93 | ok |
| geohalo | 17.44 | 1.751 [1.692, 1.771] | 8.360 [7.410, 8.788] | 17.4 | 303.5 | 254.77 | ok |
| extractrs | 13.30 | 1.334 [1.317, 1.351] | 6.331 [6.130, 6.544] | 13.3 | 275.9 | 244.45 | ok |
| pixtract | 19.43 | 1.936 [1.832, 1.991] | 9.272 [8.140, 9.715] | 19.5 | 270.7 | 234.77 | ok |
| burn-parquet | 17.08 | 1.716 [1.687, 1.748] | 8.234 [7.510, 8.519] | 17.3 | 155.6 | 83.34 | ok |
| geohalo-ram (P) | 10.43 | 1.052 [1.029, 1.069] | 5.089 [4.743, 5.184] | 10.4 | 302.7 | 285.23 | ok |
| geohalo-npz (P) | 11.74 | 1.179 [1.174, 1.194] | 5.674 [5.469, 5.896] | 11.7 | 293.3 | 254.40 | ok |
| extractrs-ram (P) | 10.40 | 1.051 [1.029, 1.085] | 5.047 [4.745, 5.242] | 10.4 | 276.2 | 269.26 | ok |
| burn-parquet-index (P) | 12.35 | 1.249 [1.224, 1.261] | 5.951 [5.776, 6.185] | 12.7 | 149.6 | 83.67 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.76 | 8.50 | skarve | 22 | none | -64.89 |
| skarve-skv | 167.76 | 8.50 | terrio | 20 | none | -56.32 |
| geohalo-ram | 20.48 | 0.00 | skarve | no finite | none | -27.59 |
| geohalo-ram | 20.48 | 0.00 | terrio | 130 | none | -19.01 |
| geohalo-ram | 20.48 | 0.00 | geohalo | 3 | 4 | 67.17 |
| extractrs-ram | 14.41 | 0.00 | skarve | no finite | none | -21.05 |
| extractrs-ram | 14.41 | 0.00 | terrio | 80 | none | -12.48 |
| extractrs-ram | 14.41 | 0.00 | extractrs | 5 | 5 | 21.99 |
| geohalo-npz | 23.68 | 0.04 | skarve | no finite | none | -48.00 |
| geohalo-npz | 23.68 | 0.04 | terrio | no finite | none | -39.43 |
| geohalo-npz | 23.68 | 0.04 | geohalo | 5 | 5 | 46.76 |
| burn-parquet-index | 27.75 | 0.01 | skarve | no finite | none | -59.81 |
| burn-parquet-index | 27.75 | 0.01 | terrio | no finite | none | -51.24 |
| burn-parquet-index | 27.75 | 0.01 | burn-parquet | 6 | 7 | 33.69 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.29 | — | 7.045 [6.791, 7.133] | 38.4 | 40.9 | 14.80 | ok |
| skarve-skv (P) | 5.47 | 0.142 [0.140, 0.147] | — | 5.7 | 24.6 | 14.88 | ok |
| exact-feature | 26.98 | 0.702 [0.689, 0.729] | 4.948 [4.904, 5.145] | 52.5 | 131.0 | 84.18 | ok |
| exact-raster | 28.05 | 0.734 [0.705, 0.760] | 5.136 [5.004, 5.412] | 69.6 | 148.7 | 84.13 | ok |
| gdal-feature | 26.15 | 0.683 [0.669, 0.700] | 4.787 [4.701, 4.933] | 51.8 | 130.4 | 80.35 | ok |
| gdal-raster | 55.71 | 1.458 [1.441, 1.517] | 10.345 [10.162, 10.404] | 150.4 | 180.2 | 80.24 | ok |
| terrio | 28.84 | 0.752 [0.627, 0.772] | 5.050 [4.445, 5.400] | 41.1 | 109.8 | 29.33 | ok |
| controlledburn-rs | 24.10 | 0.629 [0.613, 0.641] | 4.379 [4.290, 4.554] | 49.5 | 289.0 | 231.93 | ok |
| burnscars | 24.08 | 0.630 [0.620, 0.656] | 4.436 [4.320, 4.521] | 49.5 | 298.5 | 231.96 | ok |
| exactcover | 25.82 | 0.678 [0.653, 0.691] | 4.693 [4.630, 4.847] | 50.8 | 297.3 | 232.07 | ok |
| geohalo | 64.27 | 1.681 [1.663, 1.717] | 11.758 [11.519, 12.064] | 89.0 | 386.6 | 254.89 | ok |
| extractrs | 40.49 | 1.068 [1.008, 1.100] | 7.475 [7.146, 7.848] | 65.6 | 319.4 | 244.47 | ok |
| pixtract | 37.39 | 0.975 [0.960, 0.991] | 6.819 [6.740, 7.013] | 64.0 | 330.7 | 233.14 | ok |
| burn-parquet | 50.42 | 1.342 [1.296, 1.406] | 9.477 [9.090, 9.703] | 50.6 | 181.9 | 83.26 | ok |
| geohalo-ram (P) | 19.21 | 0.506 [0.492, 0.513] | 3.536 [3.376, 3.577] | 44.0 | 364.6 | 332.72 | ok |
| geohalo-npz (P) | 26.33 | 0.685 [0.682, 0.700] | 4.848 [4.745, 4.905] | 51.0 | 327.1 | 254.67 | ok |
| extractrs-ram (P) | 22.12 | 0.576 [0.566, 0.590] | 4.064 [4.000, 4.106] | 47.3 | 312.8 | 295.12 | ok |
| burn-parquet-index (P) | 45.93 | 1.187 [0.992, 1.228] | 8.141 [6.992, 8.613] | 46.3 | 178.0 | 83.48 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.76 | 8.50 | skarve | 6 | 6 | 257.14 |
| skarve-skv | 167.76 | 8.50 | burnscars | 10 | 9 | 75.98 |
| geohalo-ram | 67.52 | 0.00 | skarve | 4 | 4 | 178.50 |
| geohalo-ram | 67.52 | 0.00 | burnscars | 14 | none | -2.67 |
| geohalo-ram | 67.52 | 0.00 | geohalo | 2 | 2 | 515.79 |
| extractrs-ram | 31.59 | 0.00 | skarve | 2 | 3 | 176.53 |
| extractrs-ram | 31.59 | 0.00 | burnscars | 17 | none | -4.63 |
| extractrs-ram | 31.59 | 0.00 | extractrs | 2 | 3 | 205.00 |
| geohalo-npz | 71.24 | 3.89 | skarve | 6 | 7 | 81.93 |
| geohalo-npz | 71.24 | 3.89 | burnscars | no finite | none | -99.24 |
| geohalo-npz | 71.24 | 3.89 | geohalo | 2 | 2 | 419.22 |
| burn-parquet-index | 30.10 | 0.04 | skarve | no finite | none | -90.78 |
| burn-parquet-index | 30.10 | 0.04 | burnscars | no finite | none | -271.94 |
| burn-parquet-index | 30.10 | 0.04 | burn-parquet | 7 | 5 | 79.99 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.91 | — | 3.367 [3.342, 3.414] | 55.0 | 42.8 | 14.80 | ok |
| skarve-skv (P) | 16.25 | 0.297 [0.293, 0.299] | — | 17.3 | 27.9 | 14.85 | ok |
| exact-feature | 53.05 | 0.960 [0.953, 0.979] | 3.268 [3.203, 3.283] | 53.1 | 117.0 | 84.34 | ok |
| exact-raster | 34.02 | 0.617 [0.605, 0.661] | 2.096 [2.047, 2.178] | 75.9 | 143.8 | 84.40 | ok |
| gdal-feature | 50.42 | 0.918 [0.890, 0.956] | 3.103 [3.020, 3.195] | 50.5 | 120.2 | 80.42 | ok |
| gdal-raster | 61.36 | 1.107 [1.102, 1.140] | 3.759 [3.686, 3.829] | 150.8 | 179.1 | 80.30 | ok |
| terrio | 39.17 | 0.715 [0.700, 0.785] | 2.410 [2.375, 2.631] | 61.7 | 112.9 | 29.23 | ok |
| controlledburn-rs | 29.14 | 0.528 [0.517, 0.540] | 1.792 [1.729, 1.817] | 54.7 | 297.2 | 232.03 | ok |
| burnscars | 27.28 | 0.496 [0.491, 0.506] | 1.678 [1.648, 1.707] | 56.8 | 301.0 | 231.76 | ok |
| exactcover | 26.80 | 0.486 [0.478, 0.505] | 1.650 [1.613, 1.669] | 54.8 | 305.2 | 231.86 | ok |
| geohalo | 43.55 | 0.791 [0.781, 0.805] | 2.669 [2.639, 2.716] | 68.3 | 345.1 | 254.59 | ok |
| extractrs | 37.61 | 0.688 [0.670, 0.690] | 2.310 [2.243, 2.323] | 63.2 | 317.1 | 244.32 | ok |
| pixtract | 47.35 | 0.865 [0.851, 0.878] | 2.917 [2.854, 2.967] | 73.2 | 315.8 | 233.01 | ok |
| burn-parquet | 64.16 | 1.158 [1.117, 1.192] | 3.896 [3.789, 4.013] | 64.4 | 202.6 | 83.38 | ok |
| geohalo-ram (P) | 19.61 | 0.358 [0.353, 0.365] | 1.213 [1.190, 1.226] | 44.6 | 345.7 | 297.33 | ok |
| geohalo-npz (P) | 23.30 | 0.426 [0.418, 0.434] | 1.442 [1.399, 1.461] | 48.7 | 327.4 | 254.91 | ok |
| extractrs-ram (P) | 22.05 | 0.398 [0.395, 0.405] | 1.352 [1.324, 1.371] | 47.6 | 308.8 | 272.21 | ok |
| burn-parquet-index (P) | 43.46 | 0.791 [0.762, 0.804] | 2.652 [2.600, 2.710] | 44.0 | 189.2 | 83.58 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.76 | 8.50 | skarve | 5 | 5 | 334.91 |
| skarve-skv | 167.76 | 8.50 | exactcover | 16 | none | -30.79 |
| geohalo-ram | 45.53 | 0.00 | skarve | 2 | 2 | 411.40 |
| geohalo-ram | 45.53 | 0.00 | exactcover | 7 | 7 | 45.69 |
| geohalo-ram | 45.53 | 0.00 | geohalo | 2 | 2 | 266.31 |
| extractrs-ram | 27.52 | 0.00 | skarve | 1 | 1 | 400.53 |
| extractrs-ram | 27.52 | 0.00 | exactcover | 6 | 6 | 34.83 |
| extractrs-ram | 27.52 | 0.00 | extractrs | 2 | 2 | 173.20 |
| geohalo-npz | 43.46 | 0.58 | skarve | 2 | 2 | 366.31 |
| geohalo-npz | 43.46 | 0.58 | exactcover | 13 | 13 | 0.60 |
| geohalo-npz | 43.46 | 0.58 | geohalo | 3 | 3 | 221.22 |
| burn-parquet-index | 42.75 | 0.15 | skarve | 4 | 5 | 105.64 |
| burn-parquet-index | 42.75 | 0.15 | exactcover | no finite | none | -260.07 |
| burn-parquet-index | 42.75 | 0.15 | burn-parquet | 3 | 3 | 218.53 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 44.49 | — | 1.474 [1.320, 1.545] | 95.7 | 81.3 | 14.79 | ok |
| skarve-skv (P) | 30.10 | 0.678 [0.647, 0.757] | — | 58.2 | 33.8 | 14.77 | ok |
| exact-feature | 108.12 | 2.420 [2.361, 2.748] | 3.613 [3.558, 3.637] | 108.2 | 127.1 | 84.29 | ok |
| exact-raster | 75.15 | 1.672 [1.646, 1.917] | 2.498 [2.474, 2.542] | 117.1 | 144.2 | 84.17 | ok |
| gdal-feature | 96.71 | 2.201 [2.103, 2.446] | 3.224 [3.142, 3.286] | 95.6 | 141.2 | 80.28 | ok |
| gdal-raster | 91.02 | 2.052 [1.968, 2.329] | 3.031 [2.976, 3.062] | 183.0 | 180.2 | 80.29 | ok |
| terrio | 38.12 | 0.845 [0.829, 0.978] | 1.263 [1.224, 1.389] | 93.4 | 137.3 | 29.29 | ok |
| controlledburn-rs | 49.65 | 1.103 [1.037, 1.282] | 1.648 [1.599, 1.677] | 105.4 | 379.9 | 231.93 | ok |
| burnscars | 50.12 | 1.131 [1.066, 1.264] | 1.659 [1.622, 1.701] | 108.3 | 383.0 | 231.64 | ok |
| exactcover | 48.96 | 1.089 [1.045, 1.239] | 1.619 [1.602, 1.643] | 104.4 | 376.2 | 231.92 | ok |
| geohalo | 146.57 | 3.261 [3.171, 3.743] | 4.863 [4.762, 4.952] | 186.6 | 483.2 | 254.79 | ok |
| extractrs | 82.22 | 1.839 [1.766, 2.083] | 2.733 [2.661, 2.763] | 129.7 | 394.9 | 244.48 | ok |
| pixtract | 148.23 | 3.363 [3.205, 3.753] | 4.908 [4.858, 4.970] | 188.9 | 437.5 | 232.96 | ok |
| burn-parquet | 107.10 | 2.365 [2.283, 2.696] | 3.532 [3.497, 3.596] | 138.7 | 243.4 | 83.37 | ok |
| geohalo-ram (P) | 39.30 | 0.895 [0.838, 0.983] | 1.306 [1.283, 1.342] | 86.8 | 448.4 | 403.83 | ok |
| geohalo-npz (P) | 49.76 | 1.100 [1.071, 1.247] | 1.640 [1.622, 1.675] | 96.4 | 417.7 | 254.85 | ok |
| extractrs-ram (P) | 43.43 | 0.974 [0.918, 1.109] | 1.436 [1.408, 1.471] | 89.9 | 388.2 | 275.68 | ok |
| burn-parquet-index (P) | 73.01 | 1.614 [1.559, 1.763] | 2.408 [2.338, 2.461] | 74.7 | 225.2 | 83.54 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.76 | 8.50 | skarve | 12 | 13 | 12.53 |
| skarve-skv | 167.76 | 8.50 | terrio | 21 | none | -53.34 |
| geohalo-ram | 169.10 | 0.00 | skarve | 33 | none | -111.47 |
| geohalo-ram | 169.10 | 0.00 | terrio | no finite | none | -177.34 |
| geohalo-ram | 169.10 | 0.00 | geohalo | 2 | 2 | 1,225.24 |
| extractrs-ram | 51.20 | 0.00 | skarve | 49 | none | -43.79 |
| extractrs-ram | 51.20 | 0.00 | terrio | no finite | none | -109.66 |
| extractrs-ram | 51.20 | 0.00 | extractrs | 2 | 2 | 451.67 |
| geohalo-npz | 171.39 | 10.29 | skarve | no finite | none | -243.71 |
| geohalo-npz | 171.39 | 10.29 | terrio | no finite | none | -309.58 |
| geohalo-npz | 171.39 | 10.29 | geohalo | 2 | 2 | 1,093.01 |
| burn-parquet-index | 59.30 | 0.63 | skarve | no finite | none | -424.01 |
| burn-parquet-index | 59.30 | 0.63 | terrio | no finite | none | -489.87 |
| burn-parquet-index | 59.30 | 0.63 | burn-parquet | 2 | 2 | 390.77 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.09 | — | 0.844 [0.832, 0.982] | 43.1 | 41.1 | 14.75 | ok |
| skarve-skv (P) | 24.87 | 1.185 [1.019, 1.202] | — | 52.7 | 42.4 | 14.85 | ok |
| exact-feature | 46.61 | 2.208 [2.178, 2.226] | 1.869 [1.831, 2.167] | 46.6 | 95.3 | 84.27 | ok |
| exact-raster | 40.20 | 1.904 [1.892, 1.930] | 1.624 [1.577, 1.872] | 40.2 | 98.0 | 84.30 | ok |
| gdal-feature | 27.15 | 1.284 [1.269, 1.300] | 1.089 [1.067, 1.253] | 27.2 | 93.7 | 80.41 | ok |
| gdal-raster | 27.63 | 1.310 [1.287, 1.323] | 1.107 [1.085, 1.281] | 27.6 | 96.4 | 80.16 | ok |
| terrio | 35.78 | 1.696 [1.646, 1.716] | 1.430 [1.388, 1.665] | 124.2 | 89.6 | 29.28 | ok |
| controlledburn-rs | 16.46 | 0.776 [0.757, 0.792] | 0.669 [0.646, 0.754] | 22.1 | 274.1 | 232.06 | ok |
| burnscars | 15.66 | 0.742 [0.730, 0.749] | 0.624 [0.620, 0.712] | 23.7 | 273.8 | 231.74 | ok |
| exactcover | 17.36 | 0.817 [0.789, 0.847] | 0.705 [0.676, 0.790] | 26.9 | 273.3 | 231.94 | ok |
| geohalo | 58.86 | 2.792 [2.766, 2.822] | 2.369 [2.312, 2.720] | 58.9 | 310.9 | 254.90 | ok |
| extractrs | 24.89 | 1.180 [1.146, 1.197] | 0.993 [0.973, 1.149] | 24.9 | 303.6 | 244.62 | ok |
| pixtract | 35.04 | 1.653 [1.640, 1.699] | 1.409 [1.372, 1.620] | 35.2 | 300.3 | 232.97 | ok |
| burn-parquet | 25.84 | 1.236 [1.206, 1.258] | 1.043 [1.021, 1.195] | 43.2 | 185.3 | 83.29 | ok |
| geohalo-ram (P) | 1.87 | 0.088 [0.087, 0.092] | 0.077 [0.074, 0.084] | 1.9 | 310.1 | 302.55 | ok |
| geohalo-npz (P) | 4.43 | 0.209 [0.208, 0.215] | 0.179 [0.174, 0.212] | 4.4 | 291.8 | 254.54 | ok |
| extractrs-ram (P) | 2.01 | 0.095 [0.092, 0.097] | 0.082 [0.079, 0.091] | 2.0 | 277.4 | 276.94 | ok |
| burn-parquet-index (P) | 8.06 | 0.384 [0.364, 0.388] | 0.323 [0.301, 0.376] | 8.7 | 164.5 | 83.53 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.24 | 0.12 | skarve | no finite | none | -41.22 |
| skarve-skv | 5.24 | 0.12 | burnscars | no finite | none | -113.58 |
| geohalo-ram | 81.88 | 0.00 | skarve | 5 | 5 | 168.99 |
| geohalo-ram | 81.88 | 0.00 | burnscars | 6 | 6 | 96.63 |
| geohalo-ram | 81.88 | 0.00 | geohalo | 2 | 2 | 659.66 |
| extractrs-ram | 35.86 | 0.00 | skarve | 2 | 2 | 213.20 |
| extractrs-ram | 35.86 | 0.00 | burnscars | 3 | 3 | 140.84 |
| extractrs-ram | 35.86 | 0.00 | extractrs | 2 | 2 | 260.29 |
| geohalo-npz | 80.91 | 0.47 | skarve | 5 | 5 | 135.59 |
| geohalo-npz | 80.91 | 0.47 | burnscars | 8 | 8 | 63.23 |
| geohalo-npz | 80.91 | 0.47 | geohalo | 2 | 2 | 626.26 |
| burn-parquet-index | 42.55 | 0.14 | skarve | 4 | 4 | 128.88 |
| burn-parquet-index | 42.55 | 0.14 | burnscars | 6 | 6 | 56.53 |
| burn-parquet-index | 42.55 | 0.14 | burn-parquet | 3 | 3 | 192.41 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 63.48 | — | 1.878 [1.809, 1.991] | 147.8 | 85.4 | 14.88 | ok |
| skarve-skv (P) | 33.86 | 0.533 [0.502, 0.553] | — | 117.9 | 35.3 | 14.85 | ok |
| exact-feature | 284.16 | 4.434 [4.268, 4.635] | 8.378 [8.253, 8.497] | 278.5 | 142.6 | 84.25 | ok |
| exact-raster | 205.40 | 3.242 [3.088, 3.347] | 6.072 [6.001, 6.149] | 247.6 | 162.7 | 84.26 | ok |
| gdal-feature | 188.66 | 2.987 [2.781, 3.081] | 5.536 [5.462, 5.636] | 182.5 | 141.9 | 80.45 | ok |
| gdal-raster | 176.29 | 2.769 [2.632, 2.876] | 5.205 [5.141, 5.240] | 272.7 | 180.7 | 80.21 | ok |
| terrio | 43.43 | 0.696 [0.651, 0.732] | 1.291 [1.258, 1.328] | 112.7 | 155.3 | 29.23 | ok |
| controlledburn-rs | 76.72 | 1.217 [1.140, 1.253] | 2.263 [2.238, 2.314] | 187.2 | 377.3 | 231.82 | ok |
| burnscars | 73.73 | 1.162 [1.102, 1.198] | 2.181 [2.147, 2.195] | 194.8 | 372.3 | 231.80 | ok |
| exactcover | 67.85 | 1.088 [1.034, 1.103] | 2.019 [1.983, 2.078] | 167.9 | 372.3 | 231.96 | ok |
| geohalo | 352.24 | 5.599 [5.283, 5.730] | 10.458 [10.315, 10.537] | 431.8 | 474.8 | 254.80 | ok |
| extractrs | 163.64 | 2.583 [2.447, 2.701] | 4.839 [4.768, 4.887] | 249.9 | 390.8 | 244.60 | ok |
| pixtract | 414.38 | 6.528 [6.221, 6.788] | 12.255 [11.953, 12.387] | 456.8 | 515.0 | 233.39 | ok |
| burn-parquet | 195.38 | 3.045 [2.920, 3.194] | 5.754 [5.597, 5.831] | 293.9 | 269.6 | 83.38 | ok |
| geohalo-ram (P) | 54.38 | 0.870 [0.805, 0.908] | 1.606 [1.578, 1.687] | 134.7 | 451.9 | 435.57 | ok |
| geohalo-npz (P) | 70.45 | 1.137 [1.057, 1.183] | 2.086 [2.031, 2.231] | 157.0 | 426.0 | 254.82 | ok |
| extractrs-ram (P) | 61.67 | 0.980 [0.924, 1.009] | 1.832 [1.766, 1.857] | 148.1 | 389.7 | 277.61 | ok |
| burn-parquet-index (P) | 91.49 | 1.447 [1.349, 1.491] | 2.696 [2.687, 2.725] | 96.1 | 227.5 | 83.42 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.76 | 8.50 | skarve | 6 | 6 | 221.82 |
| skarve-skv | 167.76 | 8.50 | terrio | 18 | none | -30.63 |
| geohalo-ram | 340.97 | 0.00 | skarve | 38 | none | -226.53 |
| geohalo-ram | 340.97 | 0.00 | terrio | no finite | none | -478.97 |
| geohalo-ram | 340.97 | 0.00 | geohalo | 2 | 2 | 3,531.20 |
| extractrs-ram | 113.19 | 0.00 | skarve | 63 | none | -85.38 |
| extractrs-ram | 113.19 | 0.00 | terrio | no finite | none | -337.82 |
| extractrs-ram | 113.19 | 0.00 | extractrs | 2 | 2 | 1,209.76 |
| geohalo-npz | 353.70 | 14.50 | skarve | no finite | none | -452.66 |
| geohalo-npz | 353.70 | 14.50 | terrio | no finite | none | -705.10 |
| geohalo-npz | 353.70 | 14.50 | geohalo | 2 | 2 | 3,305.07 |
| burn-parquet-index | 131.93 | 2.16 | skarve | no finite | none | -494.04 |
| burn-parquet-index | 131.93 | 2.16 | terrio | no finite | none | -746.48 |
| burn-parquet-index | 131.93 | 2.16 | burn-parquet | 2 | 2 | 1,198.03 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.68 | — | 1.071 [1.053, 1.087] | 118.2 | 57.6 | 14.77 | ok |
| skarve-skv (P) | 34.23 | 0.934 [0.920, 0.949] | — | 119.2 | 37.4 | 14.88 | ok |
| exact-feature | 240.58 | 6.559 [6.426, 6.673] | 6.988 [6.855, 7.134] | 242.4 | 145.0 | 84.14 | ok |
| exact-raster | 159.80 | 4.341 [4.284, 4.459] | 4.656 [4.526, 4.771] | 185.3 | 147.4 | 84.23 | ok |
| gdal-feature | 73.99 | 2.027 [1.997, 2.063] | 2.153 [2.120, 2.197] | 81.2 | 126.8 | 80.20 | ok |
| gdal-raster | 63.21 | 1.715 [1.697, 1.735] | 1.842 [1.802, 1.863] | 131.6 | 167.3 | 80.11 | ok |
| terrio | 50.08 | 1.370 [1.346, 1.414] | 1.471 [1.431, 1.507] | 145.0 | 165.0 | 29.27 | ok |
| controlledburn-rs | 73.79 | 2.010 [1.977, 2.037] | 2.149 [2.083, 2.207] | 156.3 | 406.5 | 231.79 | ok |
| burnscars | 72.59 | 1.988 [1.941, 2.015] | 2.110 [2.092, 2.160] | 175.7 | 397.1 | 231.77 | ok |
| exactcover | 55.69 | 1.523 [1.488, 1.540] | 1.614 [1.594, 1.649] | 112.7 | 397.3 | 231.74 | ok |
| geohalo | 399.73 | 10.908 [10.795, 11.017] | 11.729 [11.611, 11.795] | 428.1 | 678.5 | 254.72 | ok |
| extractrs | 71.41 | 1.947 [1.931, 1.958] | 2.090 [2.046, 2.116] | 113.0 | 414.7 | 244.21 | ok |
| pixtract | 776.86 | 21.159 [20.935, 21.358] | 22.666 [21.936, 22.877] | 831.4 | 622.3 | 232.93 | ok |
| burn-parquet | 242.19 | 6.600 [6.454, 6.686] | 7.096 [6.828, 7.130] | 393.3 | 260.5 | 83.38 | ok |
| geohalo-ram (P) | 37.69 | 1.021 [1.005, 1.052] | 1.103 [1.065, 1.124] | 67.0 | 599.8 | 599.82 | ok |
| geohalo-npz (P) | 65.97 | 1.799 [1.779, 1.866] | 1.933 [1.906, 2.011] | 94.8 | 469.3 | 254.73 | ok |
| extractrs-ram (P) | 49.08 | 1.339 [1.302, 1.346] | 1.440 [1.383, 1.455] | 90.3 | 416.7 | 284.25 | ok |
| burn-parquet-index (P) | 83.38 | 2.278 [2.242, 2.313] | 2.429 [2.398, 2.452] | 89.8 | 242.1 | 83.51 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 55.74 | 2.21 | skarve | 23 | none | -25.45 |
| skarve-skv | 55.74 | 2.21 | terrio | 4 | 4 | 154.74 |
| geohalo-ram | 433.25 | 0.00 | skarve | no finite | none | -445.73 |
| geohalo-ram | 433.25 | 0.00 | terrio | 35 | none | -265.55 |
| geohalo-ram | 433.25 | 0.00 | geohalo | 2 | 2 | 4,292.88 |
| extractrs-ram | 38.16 | 0.00 | skarve | no finite | none | -197.84 |
| extractrs-ram | 38.16 | 0.00 | terrio | 39 | none | -17.65 |
| extractrs-ram | 38.16 | 0.00 | extractrs | 2 | 2 | 255.56 |
| geohalo-npz | 461.90 | 36.52 | skarve | no finite | none | -872.69 |
| geohalo-npz | 461.90 | 36.52 | terrio | no finite | none | -692.50 |
| geohalo-npz | 461.90 | 36.52 | geohalo | 2 | 2 | 3,865.93 |
| burn-parquet-index | 175.65 | 0.49 | skarve | no finite | none | -786.09 |
| burn-parquet-index | 175.65 | 0.49 | terrio | no finite | none | -605.91 |
| burn-parquet-index | 175.65 | 0.49 | burn-parquet | 2 | 2 | 1,885.02 |

## Grid and boundary algorithms · [planar](../data/recheck/public/geometry/measured/planar)

AMD EPYC 9V45 96-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344948776](https://github.com/FlorentCf/skarve/actions/runs/52344948776) · [Measured build and worker](../data/recheck/public/geometry/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 7.67 | — | 4.114 [4.038, 4.441] | 7.6 | 36.3 | 14.77 | ok |
| skarve-skv (P) | 1.88 | 0.243 [0.225, 0.248] | — | 1.9 | 24.8 | 14.87 | ok |
| exact-feature | 9.25 | 1.211 [1.120, 1.233] | 4.945 [4.649, 5.346] | 9.2 | 97.8 | 84.27 | ok |
| exact-raster | 37.83 | 4.157 [3.723, 5.094] | 18.029 [14.820, 22.132] | 37.8 | 134.0 | 84.32 | ok |
| gdal-feature | 9.33 | 1.230 [1.154, 1.234] | 5.068 [4.660, 5.369] | 9.3 | 97.4 | 80.38 | ok |
| gdal-raster | 60.22 | 7.856 [7.439, 7.993] | 31.949 [29.599, 34.625] | 60.2 | 170.2 | 80.16 | ok |
| terrio | 6.63 | 0.840 [0.797, 0.878] | 3.416 [3.161, 3.963] | 6.6 | 80.0 | 29.23 | ok |
| controlledburn-rs | 9.72 | 1.260 [1.243, 1.328] | 5.462 [5.026, 5.582] | 9.7 | 264.0 | 232.09 | ok |
| burnscars | 9.75 | 1.268 [1.211, 1.309] | 5.207 [4.959, 5.632] | 9.7 | 264.0 | 232.03 | ok |
| exactcover | 9.95 | 1.296 [1.257, 1.316] | 5.340 [4.881, 5.846] | 9.9 | 264.0 | 231.96 | ok |
| geos-grid | 8.76 | 1.123 [1.081, 1.164] | 4.647 [4.317, 5.012] | 8.7 | 75.6 | 61.92 | ok |
| duck-spatial | 21.52 | 2.812 [2.719, 2.867] | 11.680 [10.690, 12.355] | 21.5 | 337.2 | 221.88 | ok |
| prefix-direct | 9.92 | 1.264 [1.198, 1.349] | 5.394 [4.820, 5.634] | 9.9 | 265.2 | 233.39 | ok |
| prefix-map (P) | 3.23 | 0.406 [0.384, 0.454] | 1.723 [1.603, 1.866] | 3.2 | 247.2 | 232.57 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 53 | none | -222.44 |
| skarve-skv | 300.64 | 8.50 | terrio | 64 | none | -238.81 |
| prefix-map | 80.73 | 32.44 | skarve | 19 | none | -19.93 |
| prefix-map | 80.73 | 32.44 | terrio | 24 | none | -36.29 |
| prefix-map | 80.73 | 32.44 | prefix-direct | 13 | 12 | 7.37 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.00 | — | 3.905 [3.594, 4.631] | 8.3 | 29.9 | 14.76 | ok |
| skarve-skv (P) | 2.08 | 0.256 [0.216, 0.278] | — | 2.4 | 24.2 | 14.77 | ok |
| exact-feature | 9.66 | 1.217 [1.181, 1.234] | 4.652 [4.436, 5.191] | 9.7 | 97.6 | 84.21 | ok |
| exact-raster | 14.83 | 1.812 [1.740, 2.361] | 7.218 [6.932, 9.926] | 41.2 | 142.1 | 84.41 | ok |
| gdal-feature | 9.75 | 1.214 [1.192, 1.235] | 4.716 [4.362, 5.197] | 9.8 | 97.2 | 80.23 | ok |
| gdal-raster | 36.52 | 4.547 [4.342, 5.471] | 18.913 [16.002, 21.325] | 103.6 | 178.0 | 80.16 | ok |
| terrio | 6.88 | 0.859 [0.845, 0.914] | 3.381 [3.052, 3.711] | 8.5 | 80.1 | 29.33 | ok |
| controlledburn-rs | 10.51 | 1.311 [1.270, 1.435] | 5.113 [4.919, 5.639] | 10.5 | 263.9 | 232.06 | ok |
| burnscars | 10.32 | 1.306 [1.253, 1.313] | 4.972 [4.692, 5.767] | 10.3 | 263.8 | 231.89 | ok |
| exactcover | 10.51 | 1.303 [1.266, 1.339] | 5.047 [4.723, 5.553] | 10.5 | 264.0 | 231.91 | ok |
| geos-grid | 9.20 | 1.163 [1.117, 1.175] | 4.435 [4.209, 4.857] | 9.4 | 75.2 | 61.45 | ok |
| duck-spatial | 23.47 | 2.864 [2.770, 3.020] | 11.277 [10.516, 11.872] | 26.4 | 338.0 | 221.64 | ok |
| prefix-direct | 10.49 | 1.328 [1.269, 1.336] | 5.106 [4.796, 5.836] | 10.5 | 264.6 | 232.48 | ok |
| prefix-map (P) | 3.50 | 0.438 [0.360, 0.460] | 1.699 [1.405, 1.840] | 3.5 | 247.1 | 232.62 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 28 | none | -84.83 |
| skarve-skv | 164.85 | 8.50 | terrio | 35 | none | -99.30 |
| prefix-map | 80.16 | 32.44 | skarve | 18 | none | -16.15 |
| prefix-map | 80.16 | 32.44 | terrio | 24 | none | -30.62 |
| prefix-map | 80.16 | 32.44 | prefix-direct | 12 | 11 | 15.45 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.84 | — | 6.086 [5.870, 6.316] | 30.8 | 41.1 | 14.86 | ok |
| skarve-skv (P) | 5.03 | 0.164 [0.158, 0.170] | — | 5.0 | 25.0 | 14.77 | ok |
| exact-feature | 34.54 | 1.096 [1.039, 1.161] | 6.896 [6.342, 7.083] | 34.5 | 115.3 | 84.40 | ok |
| exact-raster | 41.90 | 1.249 [1.177, 1.487] | 8.168 [6.909, 8.980] | 41.8 | 139.7 | 84.17 | ok |
| gdal-feature | 33.30 | 1.064 [1.038, 1.102] | 6.635 [6.380, 6.753] | 33.3 | 114.7 | 80.28 | ok |
| gdal-raster | 66.35 | 2.154 [2.072, 2.179] | 13.133 [12.677, 13.259] | 66.3 | 172.1 | 80.25 | ok |
| terrio | 23.66 | 0.735 [0.700, 0.819] | 4.659 [4.254, 4.958] | 23.7 | 102.1 | 29.23 | ok |
| controlledburn-rs | 33.96 | 1.102 [1.067, 1.128] | 6.720 [6.261, 6.937] | 33.9 | 280.2 | 231.92 | ok |
| burnscars | 33.81 | 1.094 [1.033, 1.104] | 6.628 [6.422, 6.800] | 33.7 | 280.2 | 232.09 | ok |
| exactcover | 33.85 | 1.078 [1.040, 1.125] | 6.695 [6.330, 6.840] | 33.8 | 282.5 | 231.94 | ok |
| geos-grid | 33.12 | 1.060 [0.885, 1.096] | 6.613 [5.405, 6.702] | 33.1 | 95.9 | 61.39 | ok |
| duck-spatial | 82.75 | 2.628 [2.501, 2.871] | 16.073 [15.398, 17.488] | 82.7 | 351.9 | 221.99 | ok |
| prefix-direct | 36.20 | 1.164 [1.136, 1.211] | 7.158 [6.990, 7.369] | 35.9 | 284.2 | 232.64 | ok |
| prefix-map (P) | 3.75 | 0.119 [0.115, 0.123] | 0.738 [0.696, 0.766] | 3.7 | 255.2 | 232.55 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 12 | 12 | 42.68 |
| skarve-skv | 300.64 | 8.50 | terrio | 17 | none | -33.19 |
| prefix-map | 80.73 | 32.44 | skarve | 3 | 3 | 280.75 |
| prefix-map | 80.73 | 32.44 | terrio | 5 | 4 | 204.88 |
| prefix-map | 80.73 | 32.44 | prefix-direct | 3 | 3 | 343.39 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 32.59 | — | 6.492 [6.323, 6.869] | 32.9 | 40.8 | 14.80 | ok |
| skarve-skv (P) | 4.98 | 0.154 [0.146, 0.158] | — | 5.3 | 24.7 | 14.86 | ok |
| exact-feature | 18.11 | 0.548 [0.527, 0.576] | 3.687 [3.475, 3.839] | 35.8 | 125.2 | 84.33 | ok |
| exact-raster | 21.00 | 0.612 [0.563, 0.697] | 4.247 [3.767, 4.432] | 48.2 | 148.8 | 84.50 | ok |
| gdal-feature | 17.96 | 0.544 [0.515, 0.577] | 3.579 [3.471, 3.635] | 35.7 | 131.3 | 80.17 | ok |
| gdal-raster | 43.22 | 1.316 [1.219, 1.426] | 8.818 [8.064, 9.507] | 106.4 | 180.5 | 80.21 | ok |
| terrio | 19.16 | 0.584 [0.561, 0.670] | 3.840 [3.719, 4.251] | 26.5 | 110.7 | 29.33 | ok |
| controlledburn-rs | 18.63 | 0.569 [0.507, 0.632] | 3.688 [3.485, 4.016] | 35.8 | 289.1 | 231.85 | ok |
| burnscars | 18.27 | 0.556 [0.510, 0.605] | 3.646 [3.510, 3.827] | 36.0 | 291.9 | 232.08 | ok |
| exactcover | 20.50 | 0.637 [0.604, 0.676] | 4.067 [3.998, 4.800] | 38.0 | 299.9 | 231.84 | ok |
| geos-grid | 18.64 | 0.571 [0.527, 0.671] | 3.780 [3.619, 4.262] | 51.6 | 121.9 | 61.80 | ok |
| duck-spatial | 67.69 | 2.079 [1.956, 2.122] | 13.529 [13.090, 14.028] | 88.6 | 372.3 | 222.00 | ok |
| prefix-direct | 20.31 | 0.628 [0.583, 0.682] | 4.077 [4.002, 4.330] | 37.7 | 293.3 | 232.75 | ok |
| prefix-map (P) | 3.71 | 0.114 [0.109, 0.120] | 0.741 [0.718, 0.756] | 3.7 | 255.5 | 232.81 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 6 | 6 | 225.07 |
| skarve-skv | 164.85 | 8.50 | gdal-feature | 13 | 12 | 13.33 |
| prefix-map | 80.16 | 32.44 | skarve | 3 | 3 | 325.92 |
| prefix-map | 80.16 | 32.44 | gdal-feature | 6 | 6 | 114.17 |
| prefix-map | 80.16 | 32.44 | prefix-direct | 5 | 5 | 159.54 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.19 | — | 3.000 [2.958, 3.061] | 45.1 | 43.2 | 14.87 | ok |
| skarve-skv (P) | 15.19 | 0.333 [0.327, 0.338] | — | 15.2 | 27.0 | 14.77 | ok |
| exact-feature | 40.60 | 0.884 [0.868, 0.945] | 2.683 [2.582, 2.756] | 40.4 | 107.2 | 84.44 | ok |
| exact-raster | 50.64 | 1.103 [0.966, 1.147] | 3.309 [2.897, 3.415] | 50.2 | 135.8 | 84.21 | ok |
| gdal-feature | 36.86 | 0.822 [0.794, 0.846] | 2.467 [2.327, 2.546] | 36.8 | 110.0 | 80.33 | ok |
| gdal-raster | 72.05 | 1.562 [1.520, 1.665] | 4.696 [4.626, 4.829] | 71.9 | 170.9 | 80.25 | ok |
| terrio | 41.05 | 0.905 [0.879, 0.945] | 2.715 [2.637, 2.834] | 40.9 | 96.4 | 29.21 | ok |
| controlledburn-rs | 38.14 | 0.843 [0.818, 0.875] | 2.528 [2.467, 2.570] | 38.1 | 286.6 | 231.79 | ok |
| burnscars | 38.89 | 0.860 [0.829, 0.876] | 2.572 [2.495, 2.612] | 38.8 | 287.9 | 232.21 | ok |
| exactcover | 37.22 | 0.815 [0.792, 0.852] | 2.438 [2.412, 2.491] | 37.0 | 288.1 | 231.79 | ok |
| geos-grid | 42.47 | 0.936 [0.904, 0.957] | 2.797 [2.702, 2.858] | 42.4 | 91.1 | 61.34 | ok |
| duck-spatial | 534.47 | 11.844 [11.560, 11.970] | 35.690 [34.170, 36.094] | 534.3 | 374.0 | 222.01 | ok |
| prefix-direct | 40.15 | 0.877 [0.859, 0.903] | 2.619 [2.567, 2.656] | 39.7 | 291.8 | 232.75 | ok |
| prefix-map (P) | 7.47 | 0.164 [0.160, 0.169] | 0.492 [0.474, 0.503] | 7.5 | 266.9 | 233.00 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 11 | 10 | 92.26 |
| skarve-skv | 300.64 | 8.50 | gdal-feature | 14 | none | -14.34 |
| prefix-map | 80.73 | 32.44 | skarve | 3 | 3 | 412.93 |
| prefix-map | 80.73 | 32.44 | gdal-feature | 3 | 3 | 306.33 |
| prefix-map | 80.73 | 32.44 | prefix-direct | 3 | 3 | 340.78 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 49.22 | — | 3.143 [3.047, 3.173] | 49.6 | 42.4 | 14.77 | ok |
| skarve-skv (P) | 15.73 | 0.318 [0.315, 0.328] | — | 16.7 | 27.6 | 14.86 | ok |
| exact-feature | 41.70 | 0.840 [0.807, 0.880] | 2.650 [2.563, 2.774] | 41.7 | 117.0 | 84.29 | ok |
| exact-raster | 25.80 | 0.527 [0.524, 0.544] | 1.657 [1.598, 1.728] | 53.5 | 143.4 | 84.41 | ok |
| gdal-feature | 37.65 | 0.747 [0.699, 0.772] | 2.353 [2.256, 2.573] | 37.7 | 117.3 | 80.25 | ok |
| gdal-raster | 45.92 | 0.918 [0.887, 0.986] | 2.955 [2.828, 3.128] | 110.5 | 178.8 | 80.13 | ok |
| terrio | 31.64 | 0.635 [0.615, 0.688] | 2.025 [1.921, 2.141] | 49.4 | 113.1 | 29.33 | ok |
| controlledburn-rs | 22.76 | 0.457 [0.440, 0.485] | 1.444 [1.362, 1.508] | 40.9 | 297.2 | 231.96 | ok |
| burnscars | 20.79 | 0.428 [0.418, 0.458] | 1.336 [1.305, 1.370] | 42.8 | 304.0 | 232.16 | ok |
| exactcover | 20.33 | 0.405 [0.395, 0.438] | 1.300 [1.246, 1.345] | 40.4 | 301.9 | 232.04 | ok |
| geos-grid | 19.36 | 0.392 [0.381, 0.432] | 1.206 [1.168, 1.339] | 51.0 | 106.8 | 61.34 | ok |
| duck-spatial | 550.30 | 11.152 [10.906, 11.317] | 35.375 [33.794, 36.098] | 573.7 | 429.4 | 221.27 | ok |
| prefix-direct | 23.77 | 0.485 [0.470, 0.495] | 1.514 [1.459, 1.547] | 41.8 | 302.0 | 232.57 | ok |
| prefix-map (P) | 7.71 | 0.155 [0.142, 0.165] | 0.488 [0.462, 0.512] | 7.7 | 266.7 | 232.90 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 5 | 5 | 286.35 |
| skarve-skv | 164.85 | 8.50 | geos-grid | 46 | none | -105.39 |
| prefix-map | 80.16 | 32.44 | skarve | 2 | 2 | 473.53 |
| prefix-map | 80.16 | 32.44 | geos-grid | 7 | 7 | 81.78 |
| prefix-map | 80.16 | 32.44 | prefix-direct | 5 | 4 | 144.39 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 68.83 | — | 1.662 [1.633, 1.687] | 68.8 | 55.3 | 14.87 | ok |
| skarve-skv (P) | 41.85 | 0.602 [0.593, 0.612] | — | 41.7 | 34.5 | 14.79 | ok |
| exact-feature | 80.49 | 1.151 [1.143, 1.208] | 1.941 [1.883, 2.021] | 80.5 | 119.7 | 84.28 | ok |
| exact-raster | 70.35 | 1.036 [1.009, 1.047] | 1.698 [1.672, 1.748] | 70.3 | 136.4 | 84.44 | ok |
| gdal-feature | 72.97 | 1.078 [1.031, 1.093] | 1.784 [1.717, 1.814] | 72.7 | 119.6 | 80.21 | ok |
| gdal-raster | 94.27 | 1.377 [1.329, 1.387] | 2.265 [2.227, 2.315] | 94.2 | 172.0 | 80.14 | ok |
| terrio | 48.28 | 0.689 [0.663, 0.754] | 1.150 [1.118, 1.223] | 48.2 | 132.5 | 29.34 | ok |
| controlledburn-rs | 66.39 | 0.967 [0.944, 1.007] | 1.605 [1.570, 1.651] | 66.4 | 367.7 | 232.02 | ok |
| burnscars | 67.88 | 0.987 [0.961, 1.016] | 1.640 [1.584, 1.710] | 67.7 | 367.7 | 231.82 | ok |
| exactcover | 67.93 | 0.991 [0.934, 1.021] | 1.641 [1.557, 1.698] | 67.8 | 367.8 | 231.93 | ok |
| geos-grid | 64.20 | 0.943 [0.918, 0.982] | 1.548 [1.520, 1.617] | 64.2 | 147.8 | 61.52 | ok |
| duck-spatial | 1,288.09 | 18.810 [18.342, 19.383] | 30.904 [30.721, 31.865] | 1,287.5 | 450.1 | 221.96 | ok |
| prefix-direct | 80.10 | 1.177 [1.120, 1.208] | 1.946 [1.874, 1.985] | 80.0 | 397.8 | 232.95 | ok |
| prefix-map (P) | 18.88 | 0.275 [0.267, 0.283] | 0.459 [0.440, 0.480] | 18.9 | 303.1 | 232.98 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 12 | 10 | 104.90 |
| skarve-skv | 300.64 | 8.50 | terrio | 47 | none | -206.04 |
| prefix-map | 80.73 | 32.44 | skarve | 2 | 2 | 619.22 |
| prefix-map | 80.73 | 32.44 | terrio | 3 | 3 | 308.28 |
| prefix-map | 80.73 | 32.44 | prefix-direct | 2 | 2 | 716.61 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.31 | — | 1.354 [1.276, 1.463] | 70.4 | 78.0 | 14.87 | ok |
| skarve-skv (P) | 24.84 | 0.738 [0.683, 0.784] | — | 48.1 | 33.9 | 14.77 | ok |
| exact-feature | 78.74 | 2.367 [2.092, 2.486] | 3.190 [3.021, 3.267] | 78.9 | 130.1 | 84.38 | ok |
| exact-raster | 55.98 | 1.662 [1.560, 1.751] | 2.283 [2.190, 2.317] | 83.2 | 144.3 | 84.28 | ok |
| gdal-feature | 69.74 | 2.086 [1.923, 2.218] | 2.802 [2.729, 2.825] | 70.0 | 133.2 | 80.16 | ok |
| gdal-raster | 65.81 | 2.041 [1.807, 2.100] | 2.668 [2.568, 2.748] | 127.9 | 180.7 | 80.37 | ok |
| terrio | 28.01 | 0.805 [0.744, 0.901] | 1.116 [1.061, 1.238] | 69.3 | 137.2 | 29.23 | ok |
| controlledburn-rs | 33.86 | 1.016 [0.928, 1.067] | 1.377 [1.278, 1.412] | 70.5 | 380.4 | 232.11 | ok |
| burnscars | 34.13 | 1.019 [0.915, 1.085] | 1.352 [1.315, 1.413] | 73.4 | 375.4 | 232.04 | ok |
| exactcover | 32.93 | 1.006 [0.870, 1.047] | 1.332 [1.274, 1.380] | 70.1 | 375.4 | 231.89 | ok |
| geos-grid | 31.98 | 0.970 [0.902, 1.034] | 1.301 [1.233, 1.372] | 97.3 | 154.4 | 61.43 | ok |
| duck-spatial | 1,239.83 | 37.337 [34.220, 39.618] | 50.471 [48.432, 51.549] | 1,281.2 | 542.7 | 221.51 | ok |
| prefix-direct | 50.29 | 1.520 [1.383, 1.567] | 2.000 [1.960, 2.059] | 82.1 | 410.1 | 232.47 | ok |
| prefix-map (P) | 18.05 | 0.530 [0.496, 0.578] | 0.721 [0.707, 0.742] | 18.1 | 303.0 | 232.95 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 20 | none | -37.42 |
| skarve-skv | 164.85 | 8.50 | terrio | 52 | none | -122.51 |
| prefix-map | 80.16 | 32.44 | skarve | 6 | 5 | 136.85 |
| prefix-map | 80.16 | 32.44 | terrio | 9 | 8 | 51.76 |
| prefix-map | 80.16 | 32.44 | prefix-direct | 3 | 3 | 336.02 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 32.98 | — | 0.954 [0.933, 0.981] | 32.9 | 41.3 | 14.87 | ok |
| skarve-skv (P) | 34.54 | 1.048 [1.019, 1.072] | — | 34.5 | 38.5 | 14.87 | ok |
| exact-feature | 35.60 | 1.086 [1.030, 1.120] | 1.027 [0.997, 1.086] | 35.6 | 95.3 | 84.25 | ok |
| exact-raster | 33.61 | 0.996 [0.962, 1.082] | 0.984 [0.935, 0.997] | 33.6 | 98.0 | 84.21 | ok |
| gdal-feature | 22.81 | 0.700 [0.660, 0.717] | 0.658 [0.648, 0.674] | 22.8 | 93.6 | 80.26 | ok |
| gdal-raster | 23.33 | 0.707 [0.668, 0.721] | 0.667 [0.648, 0.685] | 23.2 | 96.5 | 80.36 | ok |
| terrio | 65.97 | 1.986 [1.933, 2.074] | 1.918 [1.855, 1.954] | 65.9 | 85.6 | 29.23 | ok |
| controlledburn-rs | 16.60 | 0.494 [0.478, 0.507] | 0.467 [0.446, 0.502] | 16.6 | 272.7 | 232.07 | ok |
| burnscars | 15.67 | 0.477 [0.454, 0.496] | 0.452 [0.439, 0.472] | 15.6 | 272.8 | 231.91 | ok |
| exactcover | 18.71 | 0.562 [0.548, 0.586] | 0.545 [0.520, 0.572] | 18.7 | 272.6 | 231.73 | ok |
| geos-grid | 21.93 | 0.660 [0.636, 0.687] | 0.624 [0.612, 0.658] | 21.9 | 73.9 | 61.44 | ok |
| duck-spatial | 692.86 | 21.176 [20.186, 21.864] | 20.049 [19.443, 20.567] | 692.8 | 368.0 | 222.01 | ok |
| prefix-direct | 25.42 | 0.757 [0.719, 0.794] | 0.726 [0.699, 0.751] | 25.4 | 294.9 | 232.83 | ok |
| prefix-map (P) | 23.19 | 0.691 [0.670, 0.723] | 0.661 [0.649, 0.689] | 23.1 | 279.7 | 232.68 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.43 | 0.12 | skarve | no finite | none | -24.23 |
| skarve-skv | 5.43 | 0.12 | burnscars | no finite | none | -251.46 |
| prefix-map | 8.63 | 0.40 | skarve | 1 | 1 | 125.15 |
| prefix-map | 8.63 | 0.40 | burnscars | no finite | none | -102.09 |
| prefix-map | 8.63 | 0.40 | prefix-direct | 4 | 5 | 19.18 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 18.58 | — | 0.939 [0.889, 1.006] | 38.4 | 40.5 | 14.76 | ok |
| skarve-skv (P) | 20.44 | 1.065 [0.994, 1.125] | — | 42.3 | 42.8 | 14.87 | ok |
| exact-feature | 35.88 | 1.973 [1.754, 2.040] | 1.818 [1.672, 1.945] | 35.9 | 95.2 | 84.25 | ok |
| exact-raster | 33.83 | 1.825 [1.694, 1.931] | 1.646 [1.616, 1.825] | 33.8 | 98.3 | 84.47 | ok |
| gdal-feature | 23.35 | 1.257 [1.186, 1.320] | 1.139 [1.110, 1.275] | 23.4 | 93.6 | 80.26 | ok |
| gdal-raster | 23.19 | 1.265 [1.140, 1.311] | 1.156 [1.102, 1.264] | 23.2 | 96.2 | 80.14 | ok |
| terrio | 28.71 | 1.566 [1.366, 1.639] | 1.427 [1.353, 1.604] | 100.0 | 92.2 | 29.23 | ok |
| controlledburn-rs | 14.29 | 0.787 [0.713, 0.809] | 0.727 [0.681, 0.804] | 18.9 | 274.2 | 231.95 | ok |
| burnscars | 12.66 | 0.698 [0.624, 0.738] | 0.645 [0.599, 0.702] | 19.6 | 273.9 | 231.75 | ok |
| exactcover | 13.62 | 0.733 [0.682, 0.781] | 0.688 [0.650, 0.749] | 21.5 | 273.8 | 231.91 | ok |
| geos-grid | 11.32 | 0.623 [0.554, 0.633] | 0.562 [0.531, 0.627] | 31.3 | 74.7 | 61.38 | ok |
| duck-spatial | 718.48 | 38.493 [37.497, 41.034] | 35.278 [33.100, 38.954] | 724.0 | 439.2 | 221.69 | ok |
| prefix-direct | 24.40 | 1.346 [1.201, 1.410] | 1.254 [1.154, 1.357] | 24.4 | 293.8 | 232.91 | ok |
| prefix-map (P) | 22.98 | 1.266 [1.134, 1.326] | 1.155 [1.057, 1.267] | 23.0 | 280.1 | 232.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.66 | 0.12 | skarve | no finite | none | -20.06 |
| skarve-skv | 5.66 | 0.12 | geos-grid | no finite | none | -116.35 |
| prefix-map | 8.36 | 0.40 | skarve | no finite | none | -62.52 |
| prefix-map | 8.36 | 0.40 | geos-grid | no finite | none | -158.81 |
| prefix-map | 8.36 | 0.40 | prefix-direct | 6 | 4 | 12.70 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 102.70 | — | 1.383 [1.323, 1.417] | 102.6 | 57.3 | 14.77 | ok |
| skarve-skv (P) | 72.63 | 0.723 [0.706, 0.756] | — | 72.6 | 48.2 | 14.77 | ok |
| exact-feature | 191.01 | 1.893 [1.811, 1.956] | 2.633 [2.518, 2.679] | 191.0 | 120.7 | 84.31 | ok |
| exact-raster | 176.07 | 1.737 [1.689, 1.810] | 2.395 [2.261, 2.445] | 176.0 | 138.9 | 84.52 | ok |
| gdal-feature | 131.56 | 1.289 [1.269, 1.322] | 1.779 [1.714, 1.844] | 131.4 | 119.9 | 80.17 | ok |
| gdal-raster | 154.83 | 1.538 [1.500, 1.575] | 2.109 [2.029, 2.201] | 154.7 | 173.0 | 80.28 | ok |
| terrio | 61.28 | 0.618 [0.586, 0.670] | 0.825 [0.803, 0.924] | 61.2 | 145.0 | 29.23 | ok |
| controlledburn-rs | 84.45 | 0.830 [0.810, 0.869] | 1.154 [1.115, 1.210] | 84.4 | 363.7 | 231.68 | ok |
| burnscars | 90.65 | 0.901 [0.864, 0.915] | 1.227 [1.181, 1.271] | 90.6 | 364.1 | 231.93 | ok |
| exactcover | 73.61 | 0.728 [0.703, 0.739] | 1.013 [0.968, 1.031] | 73.6 | 363.9 | 231.93 | ok |
| geos-grid | 147.98 | 1.453 [1.417, 1.529] | 2.046 [1.929, 2.066] | 148.0 | 149.9 | 61.87 | ok |
| duck-spatial | 3,931.46 | 38.423 [37.947, 39.461] | 53.599 [51.233, 54.565] | 3,930.8 | 453.4 | 221.93 | ok |
| prefix-direct | 106.19 | 1.061 [0.924, 1.090] | 1.432 [1.312, 1.488] | 106.2 | 396.7 | 232.62 | ok |
| prefix-map (P) | 36.90 | 0.365 [0.358, 0.375] | 0.504 [0.478, 0.525] | 36.9 | 323.3 | 233.00 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 10 | 12 | 59.77 |
| skarve-skv | 300.64 | 8.50 | terrio | no finite | none | -431.48 |
| prefix-map | 80.73 | 32.44 | skarve | 2 | 2 | 725.25 |
| prefix-map | 80.73 | 32.44 | terrio | 4 | 5 | 234.00 |
| prefix-map | 80.73 | 32.44 | prefix-direct | 2 | 2 | 753.84 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 52.73 | — | 1.728 [1.663, 1.792] | 127.5 | 87.0 | 14.88 | ok |
| skarve-skv (P) | 30.24 | 0.579 [0.558, 0.601] | — | 102.2 | 35.3 | 14.76 | ok |
| exact-feature | 204.24 | 3.873 [3.593, 4.173] | 6.757 [6.552, 6.884] | 205.4 | 136.5 | 84.12 | ok |
| exact-raster | 170.69 | 3.344 [2.974, 3.468] | 5.660 [5.594, 5.693] | 198.7 | 163.0 | 84.34 | ok |
| gdal-feature | 139.62 | 2.658 [2.489, 2.818] | 4.642 [4.568, 4.692] | 141.3 | 141.3 | 80.11 | ok |
| gdal-raster | 144.48 | 2.781 [2.517, 2.916] | 4.775 [4.618, 4.861] | 214.7 | 180.6 | 80.25 | ok |
| terrio | 35.21 | 0.672 [0.631, 0.736] | 1.171 [1.114, 1.279] | 92.3 | 154.5 | 29.33 | ok |
| controlledburn-rs | 58.31 | 1.125 [1.071, 1.195] | 1.938 [1.899, 1.965] | 140.3 | 378.3 | 232.05 | ok |
| burnscars | 56.62 | 1.079 [1.004, 1.143] | 1.880 [1.840, 1.906] | 151.2 | 372.5 | 232.12 | ok |
| exactcover | 50.08 | 0.973 [0.890, 1.015] | 1.663 [1.618, 1.682] | 127.2 | 372.1 | 231.83 | ok |
| geos-grid | 84.54 | 1.632 [1.522, 1.720] | 2.810 [2.714, 2.861] | 266.1 | 157.6 | 61.59 | ok |
| duck-spatial | 4,043.51 | 77.421 [74.926, 82.787] | 134.866 [133.273, 135.455] | 4,119.0 | 510.3 | 221.49 | ok |
| prefix-direct | 91.29 | 1.714 [1.652, 1.878] | 3.019 [2.991, 3.041] | 152.1 | 404.6 | 232.86 | ok |
| prefix-map (P) | 38.69 | 0.735 [0.690, 0.790] | 1.278 [1.254, 1.310] | 38.7 | 323.0 | 232.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 8 | 8 | 123.00 |
| skarve-skv | 164.85 | 8.50 | terrio | 34 | none | -93.45 |
| prefix-map | 80.16 | 32.44 | skarve | 6 | 6 | 99.15 |
| prefix-map | 80.16 | 32.44 | terrio | no finite | none | -117.29 |
| prefix-map | 80.16 | 32.44 | prefix-direct | 2 | 2 | 606.30 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.01 | — | 1.127 [1.093, 1.156] | 84.0 | 66.0 | 14.78 | ok |
| skarve-skv (P) | 74.44 | 0.887 [0.865, 0.915] | — | 74.3 | 78.7 | 14.87 | ok |
| exact-feature | 163.75 | 1.932 [1.883, 1.981] | 2.218 [2.058, 2.264] | 163.5 | 123.2 | 84.36 | ok |
| exact-raster | 146.45 | 1.740 [1.735, 1.760] | 1.983 [1.923, 2.017] | 146.2 | 147.1 | 84.21 | ok |
| gdal-feature | 38.73 | 0.462 [0.454, 0.467] | 0.522 [0.503, 0.536] | 38.7 | 119.4 | 80.39 | ok |
| gdal-raster | 82.07 | 0.978 [0.956, 1.000] | 1.114 [1.006, 1.130] | 82.0 | 186.7 | 80.08 | ok |
| terrio | 89.09 | 1.049 [1.037, 1.070] | 1.191 [1.064, 1.228] | 89.0 | 142.9 | 29.23 | ok |
| controlledburn-rs | 90.36 | 1.078 [1.061, 1.090] | 1.219 [1.171, 1.269] | 90.2 | 382.5 | 231.93 | ok |
| burnscars | 106.65 | 1.264 [1.229, 1.284] | 1.426 [1.295, 1.453] | 106.5 | 382.4 | 231.91 | ok |
| exactcover | 72.50 | 0.863 [0.835, 0.866] | 0.981 [0.876, 0.993] | 72.5 | 382.0 | 231.97 | ok |
| geos-grid | 71.74 | 0.840 [0.683, 0.887] | 0.964 [0.777, 1.011] | 71.6 | 163.8 | 61.83 | ok |
| duck-spatial | 1,176.54 | 14.015 [13.847, 14.338] | 15.916 [15.320, 16.140] | 1,176.4 | 483.4 | 221.81 | ok |
| prefix-direct | 102.31 | 1.211 [1.185, 1.232] | 1.373 [1.240, 1.391] | 102.2 | 422.2 | 232.55 | ok |
| prefix-map (P) | 45.32 | 0.537 [0.529, 0.550] | 0.613 [0.599, 0.626] | 45.3 | 334.1 | 232.82 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 85.18 | 2.21 | skarve | 9 | 9 | 60.50 |
| skarve-skv | 85.18 | 2.21 | gdal-feature | no finite | none | -563.79 |
| prefix-map | 81.46 | 40.11 | skarve | 3 | 3 | 444.41 |
| prefix-map | 81.46 | 40.11 | gdal-feature | no finite | none | -179.88 |
| prefix-map | 81.46 | 40.11 | prefix-direct | 2 | 2 | 629.77 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 32.53 | — | 1.067 [1.049, 1.081] | 105.2 | 59.1 | 14.76 | ok |
| skarve-skv (P) | 30.48 | 0.937 [0.925, 0.953] | — | 106.9 | 37.5 | 14.75 | ok |
| exact-feature | 178.76 | 5.437 [5.368, 5.629] | 5.824 [5.744, 5.906] | 182.8 | 141.6 | 84.11 | ok |
| exact-raster | 136.86 | 4.189 [4.141, 4.453] | 4.482 [4.422, 4.584] | 154.7 | 147.4 | 84.18 | ok |
| gdal-feature | 62.82 | 1.933 [1.858, 1.995] | 2.077 [1.997, 2.126] | 69.5 | 126.8 | 80.33 | ok |
| gdal-raster | 54.72 | 1.686 [1.644, 1.737] | 1.806 [1.749, 1.863] | 111.3 | 167.7 | 80.38 | ok |
| terrio | 42.53 | 1.323 [1.299, 1.351] | 1.403 [1.393, 1.461] | 129.7 | 162.1 | 29.23 | ok |
| controlledburn-rs | 60.23 | 1.851 [1.789, 1.907] | 1.965 [1.900, 2.002] | 129.8 | 403.6 | 232.14 | ok |
| burnscars | 57.47 | 1.758 [1.731, 1.818] | 1.883 [1.842, 1.922] | 142.4 | 395.6 | 231.98 | ok |
| exactcover | 44.99 | 1.375 [1.348, 1.424] | 1.463 [1.438, 1.507] | 95.8 | 394.6 | 232.00 | ok |
| geos-grid | 42.28 | 1.327 [1.257, 1.375] | 1.384 [1.341, 1.488] | 92.4 | 192.8 | 61.45 | ok |
| duck-spatial | 1,176.88 | 36.259 [35.276, 37.647] | 38.692 [38.274, 39.673] | 1,222.3 | 568.8 | 221.44 | ok |
| prefix-direct | 90.13 | 2.771 [2.698, 2.974] | 2.973 [2.930, 3.062] | 122.9 | 435.6 | 232.95 | ok |
| prefix-map (P) | 44.72 | 1.376 [1.323, 1.447] | 1.464 [1.406, 1.517] | 44.7 | 334.3 | 232.79 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 48.26 | 2.21 | skarve | 24 | none | -24.35 |
| skarve-skv | 48.26 | 2.21 | geos-grid | 5 | 4 | 110.21 |
| prefix-map | 78.60 | 40.11 | skarve | no finite | none | -237.95 |
| prefix-map | 78.60 | 40.11 | geos-grid | no finite | none | -103.38 |
| prefix-map | 78.60 | 40.11 | prefix-direct | 2 | 2 | 520.35 |

## Converting the original TIFF · [tiles](../data/recheck/public/tiles/measured/tiles)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/63fdf0adbb2d4a24bdf60de32f6a5835ae97e8cc)

[Workflow 52344923222](https://github.com/FlorentCf/skarve/actions/runs/52344923222) · [Measured build and worker](../data/recheck/public/tiles/receipt.json)

The original TIFF is the common starting file. The -cog suffix denotes the costed conversion to a lossless tiled COG. SKV is also compiled from the original file.

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.96 | — | 4.885 [4.624, 5.038] | 5.435 [5.352, 5.611] | 13.3 | 30.1 | 14.99 | ok |
| skarve-skv (P) | 2.64 | 0.205 [0.199, 0.216] | — | 1.120 [1.058, 1.164] | 2.9 | 24.4 | 14.98 | ok |
| exact-feature | 17.10 | 1.321 [1.310, 1.343] | 6.517 [6.120, 6.748] | 7.185 [7.084, 7.410] | 17.1 | 98.0 | 84.56 | ok |
| exact-raster | 27.04 | 2.087 [2.045, 2.141] | 10.415 [9.626, 10.814] | 11.519 [11.008, 12.110] | 83.3 | 142.4 | 84.39 | ok |
| gdal-feature | 17.16 | 1.326 [1.312, 1.336] | 6.438 [6.176, 6.681] | 7.176 [7.098, 7.401] | 17.2 | 97.2 | 80.21 | ok |
| gdal-raster | 62.66 | 4.731 [4.611, 4.910] | 23.570 [21.555, 24.917] | 26.111 [25.194, 26.857] | 192.0 | 178.0 | 80.23 | ok |
| terrio | 14.18 | 1.097 [1.076, 1.111] | 5.360 [5.068, 5.516] | 5.951 [5.843, 6.122] | 15.6 | 80.3 | 29.45 | ok |
| cogzilla | 18.25 | 1.408 [1.368, 1.425] | 6.859 [6.550, 7.098] | 7.563 [7.436, 7.774] | 18.5 | 253.1 | 205.63 | ok |
| skarve-cog (P) | 2.39 | 0.184 [0.178, 0.187] | 0.893 [0.859, 0.946] | — | 2.7 | 24.2 | 14.99 | ok |
| exact-feature-cog (P) | 4.32 | 0.333 [0.321, 0.343] | 1.630 [1.546, 1.707] | 1.804 [1.755, 1.861] | 4.3 | 91.7 | 84.31 | ok |
| exact-raster-cog (P) | 16.37 | 1.263 [1.244, 1.296] | 6.332 [5.988, 6.505] | 6.981 [6.809, 7.118] | 51.3 | 110.2 | 84.28 | ok |
| gdal-feature-cog (P) | 4.40 | 0.342 [0.330, 0.345] | 1.642 [1.574, 1.726] | 1.846 [1.810, 1.883] | 4.4 | 91.4 | 80.35 | ok |
| gdal-raster-cog (P) | 45.04 | 3.455 [3.158, 3.585] | 17.100 [15.235, 18.059] | 18.328 [17.553, 19.500] | 135.8 | 146.3 | 80.30 | ok |
| terrio-cog (P) | 2.93 | 0.224 [0.219, 0.232] | 1.091 [1.054, 1.157] | 1.224 [1.181, 1.260] | 4.4 | 69.1 | 29.45 | ok |
| cogzilla-cog (P) | 5.42 | 0.414 [0.411, 0.423] | 2.064 [1.946, 2.117] | 2.278 [2.218, 2.320] | 5.7 | 243.5 | 205.57 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 24 | none | -109.35 |
| skarve-skv | 244.45 | 8.50 | terrio | 22 | none | -91.95 |
| skarve-cog | 136.07 | 8.46 | skarve | 13 | 13 | 2.64 |
| skarve-cog | 136.07 | 8.46 | terrio | 12 | 12 | 20.05 |
| exact-feature-cog | 136.07 | 8.46 | skarve | 16 | none | -22.53 |
| exact-feature-cog | 136.07 | 8.46 | terrio | 14 | none | -5.12 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 11 | 11 | 32.25 |
| exact-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -183.76 |
| exact-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -166.35 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | 13 | 2.03 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | 16 | none | -23.21 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | 14 | none | -5.81 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 11 | 11 | 31.72 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -540.77 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -523.36 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 8 | 97.83 |
| terrio-cog | 136.07 | 8.46 | skarve | 14 | none | -4.27 |
| terrio-cog | 136.07 | 8.46 | terrio | 13 | 12 | 13.13 |
| cogzilla-cog | 136.07 | 8.46 | skarve | 19 | none | -36.72 |
| cogzilla-cog | 136.07 | 8.46 | terrio | 16 | none | -19.32 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 11 | 11 | 29.52 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.72 | — | 5.514 [5.144, 5.707] | 5.888 [5.732, 6.202] | 12.7 | 36.4 | 14.86 | ok |
| skarve-skv (P) | 2.38 | 0.181 [0.175, 0.194] | — | 1.087 [1.016, 1.182] | 2.4 | 24.8 | 14.98 | ok |
| exact-feature | 17.17 | 1.354 [1.310, 1.370] | 7.302 [6.744, 7.684] | 7.983 [7.803, 8.399] | 17.1 | 97.8 | 84.41 | ok |
| exact-raster | 70.06 | 5.054 [4.565, 5.652] | 27.922 [24.946, 31.770] | 32.636 [26.823, 33.693] | 70.0 | 134.0 | 84.23 | ok |
| gdal-feature | 17.10 | 1.346 [1.307, 1.369] | 7.214 [6.733, 7.815] | 8.018 [7.769, 8.507] | 17.1 | 97.5 | 80.41 | ok |
| gdal-raster | 97.19 | 7.582 [7.105, 7.786] | 40.711 [37.006, 44.584] | 45.200 [43.193, 46.909] | 97.1 | 171.6 | 80.37 | ok |
| terrio | 13.47 | 1.061 [1.024, 1.095] | 5.745 [5.437, 6.119] | 6.274 [6.087, 6.767] | 13.4 | 80.2 | 29.45 | ok |
| cogzilla | 18.07 | 1.414 [1.400, 1.455] | 7.624 [7.157, 8.306] | 8.566 [8.168, 8.871] | 18.0 | 253.2 | 205.39 | ok |
| skarve-cog (P) | 2.15 | 0.170 [0.161, 0.174] | 0.920 [0.846, 0.985] | — | 2.1 | 24.4 | 14.88 | ok |
| exact-feature-cog (P) | 4.30 | 0.337 [0.319, 0.348] | 1.810 [1.643, 1.970] | 2.024 [1.919, 2.089] | 4.3 | 91.6 | 84.18 | ok |
| exact-raster-cog (P) | 47.04 | 3.708 [3.533, 3.762] | 19.480 [18.403, 21.104] | 21.670 [21.252, 23.330] | 47.0 | 127.0 | 84.31 | ok |
| gdal-feature-cog (P) | 4.51 | 0.349 [0.320, 0.357] | 1.845 [1.767, 2.048] | 2.113 [1.865, 2.165] | 4.4 | 91.4 | 80.27 | ok |
| gdal-raster-cog (P) | 71.70 | 5.420 [4.691, 5.784] | 28.325 [26.927, 30.875] | 33.152 [27.351, 34.877] | 71.6 | 178.8 | 80.35 | ok |
| terrio-cog (P) | 2.25 | 0.176 [0.167, 0.180] | 0.935 [0.887, 0.995] | 1.037 [0.982, 1.111] | 2.3 | 69.1 | 29.33 | ok |
| cogzilla-cog (P) | 5.25 | 0.417 [0.399, 0.423] | 2.252 [2.092, 2.383] | 2.439 [2.381, 2.565] | 5.2 | 243.2 | 205.29 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 414.56 | 8.50 | skarve | 41 | none | -277.19 |
| skarve-skv | 414.56 | 8.50 | terrio | 38 | none | -266.17 |
| skarve-cog | 265.83 | 8.46 | skarve | 26 | none | -125.78 |
| skarve-cog | 265.83 | 8.46 | terrio | 24 | none | -114.75 |
| exact-feature-cog | 265.83 | 8.46 | skarve | 32 | none | -153.30 |
| exact-feature-cog | 265.83 | 8.46 | terrio | 29 | none | -142.27 |
| exact-feature-cog | 265.83 | 8.46 | exact-feature | 21 | none | -96.40 |
| exact-raster-cog | 265.83 | 8.46 | skarve | no finite | none | -706.25 |
| exact-raster-cog | 265.83 | 8.46 | terrio | no finite | none | -695.22 |
| exact-raster-cog | 265.83 | 8.46 | exact-raster | 12 | none | -14.12 |
| gdal-feature-cog | 265.83 | 8.46 | skarve | 33 | none | -155.65 |
| gdal-feature-cog | 265.83 | 8.46 | terrio | 30 | none | -144.62 |
| gdal-feature-cog | 265.83 | 8.46 | gdal-feature | 22 | none | -97.63 |
| gdal-raster-cog | 265.83 | 8.46 | skarve | no finite | none | -987.72 |
| gdal-raster-cog | 265.83 | 8.46 | terrio | no finite | none | -976.70 |
| gdal-raster-cog | 265.83 | 8.46 | gdal-raster | 11 | 10 | 101.86 |
| terrio-cog | 265.83 | 8.46 | skarve | 26 | none | -126.86 |
| terrio-cog | 265.83 | 8.46 | terrio | 24 | none | -115.83 |
| cogzilla-cog | 265.83 | 8.46 | skarve | 36 | none | -166.43 |
| cogzilla-cog | 265.83 | 8.46 | terrio | 33 | none | -155.40 |
| cogzilla-cog | 265.83 | 8.46 | cogzilla | 21 | none | -95.19 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.17 | — | 7.041 [6.859, 7.163] | 6.305 [6.203, 6.380] | 50.5 | 40.9 | 14.92 | ok |
| skarve-skv (P) | 7.15 | 0.142 [0.140, 0.146] | — | 0.888 [0.877, 0.910] | 7.6 | 24.6 | 14.91 | ok |
| exact-feature | 33.85 | 0.676 [0.668, 0.699] | 4.780 [4.689, 4.872] | 4.262 [4.204, 4.386] | 68.5 | 127.8 | 84.18 | ok |
| exact-raster | 35.91 | 0.718 [0.700, 0.722] | 5.016 [4.918, 5.199] | 4.475 [4.435, 4.558] | 92.1 | 151.6 | 84.33 | ok |
| gdal-feature | 32.73 | 0.653 [0.643, 0.683] | 4.652 [4.519, 4.793] | 4.100 [4.061, 4.255] | 67.4 | 130.6 | 80.41 | ok |
| gdal-raster | 69.47 | 1.384 [1.355, 1.393] | 9.697 [9.499, 9.803] | 8.584 [8.524, 8.882] | 198.8 | 180.5 | 80.51 | ok |
| terrio | 43.47 | 0.863 [0.765, 0.869] | 6.005 [5.229, 6.148] | 5.357 [4.498, 5.507] | 63.3 | 110.6 | 29.34 | ok |
| cogzilla | 57.84 | 1.144 [1.126, 1.193] | 8.096 [7.928, 8.447] | 7.188 [7.098, 7.324] | 91.8 | 343.7 | 205.28 | ok |
| skarve-cog (P) | 7.99 | 0.159 [0.157, 0.161] | 1.127 [1.099, 1.141] | — | 8.3 | 27.1 | 15.00 | ok |
| exact-feature-cog (P) | 15.06 | 0.300 [0.295, 0.305] | 2.121 [2.078, 2.154] | 1.875 [1.864, 1.920] | 19.9 | 104.4 | 84.29 | ok |
| exact-raster-cog (P) | 25.32 | 0.502 [0.499, 0.511] | 3.554 [3.490, 3.627] | 3.180 [3.130, 3.203] | 60.1 | 116.9 | 84.41 | ok |
| gdal-feature-cog (P) | 13.82 | 0.275 [0.273, 0.282] | 1.960 [1.908, 1.984] | 1.739 [1.713, 1.789] | 19.3 | 108.1 | 80.23 | ok |
| gdal-raster-cog (P) | 51.88 | 1.027 [1.020, 1.062] | 7.338 [7.044, 7.536] | 6.526 [6.410, 6.651] | 145.8 | 148.1 | 80.26 | ok |
| terrio-cog (P) | 11.37 | 0.226 [0.223, 0.230] | 1.574 [1.538, 1.619] | 1.425 [1.382, 1.439] | 17.0 | 80.0 | 29.45 | ok |
| cogzilla-cog (P) | 37.05 | 0.739 [0.723, 0.750] | 5.112 [5.011, 5.303] | 4.611 [4.518, 4.685] | 41.1 | 276.9 | 205.38 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 6 | 6 | 312.70 |
| skarve-skv | 244.45 | 8.50 | gdal-feature | 10 | 10 | 101.02 |
| skarve-cog | 136.07 | 8.46 | skarve | 4 | 4 | 409.38 |
| skarve-cog | 136.07 | 8.46 | gdal-feature | 6 | 6 | 197.71 |
| exact-feature-cog | 136.07 | 8.46 | skarve | 4 | 5 | 316.94 |
| exact-feature-cog | 136.07 | 8.46 | gdal-feature | 8 | 8 | 105.26 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 8 | 7 | 116.32 |
| exact-raster-cog | 136.07 | 8.46 | skarve | 6 | 6 | 181.50 |
| exact-raster-cog | 136.07 | 8.46 | gdal-feature | 19 | none | -30.18 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | 13 | 8.07 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | 4 | 4 | 331.05 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 8 | 7 | 119.37 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -178.24 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-feature | no finite | none | -389.92 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 10 | 71.06 |
| terrio-cog | 136.07 | 8.46 | skarve | 4 | 4 | 367.78 |
| terrio-cog | 136.07 | 8.46 | gdal-feature | 7 | 6 | 156.10 |
| terrio-cog | 136.07 | 8.46 | terrio | 5 | 5 | 256.90 |
| cogzilla-cog | 136.07 | 8.46 | skarve | 11 | 11 | 33.09 |
| cogzilla-cog | 136.07 | 8.46 | gdal-feature | no finite | none | -178.59 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 7 | 6 | 142.90 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.93 | — | 7.181 [7.126, 7.279] | 6.504 [6.173, 6.626] | 48.9 | 41.2 | 14.99 | ok |
| skarve-skv (P) | 6.81 | 0.139 [0.137, 0.140] | — | 0.913 [0.881, 0.923] | 6.7 | 25.0 | 14.86 | ok |
| exact-feature | 58.76 | 1.202 [1.195, 1.218] | 8.664 [8.579, 8.744] | 7.833 [7.585, 7.975] | 58.7 | 109.5 | 84.34 | ok |
| exact-raster | 77.44 | 1.582 [1.391, 1.600] | 11.355 [10.121, 11.500] | 10.292 [9.290, 10.426] | 77.4 | 139.6 | 84.30 | ok |
| gdal-feature | 59.17 | 1.213 [1.198, 1.236] | 8.712 [8.636, 8.840] | 7.856 [7.711, 8.011] | 59.1 | 114.8 | 80.37 | ok |
| gdal-raster | 104.55 | 2.161 [2.120, 2.180] | 15.422 [14.984, 15.608] | 13.826 [13.487, 14.188] | 104.5 | 172.3 | 80.36 | ok |
| terrio | 46.83 | 0.958 [0.935, 1.010] | 6.833 [6.757, 7.113] | 6.232 [6.072, 6.544] | 46.8 | 97.8 | 29.35 | ok |
| cogzilla | 73.43 | 1.508 [1.474, 1.569] | 10.832 [10.565, 11.079] | 9.875 [9.145, 10.203] | 73.3 | 308.9 | 205.41 | ok |
| skarve-cog (P) | 7.50 | 0.154 [0.151, 0.162] | 1.096 [1.084, 1.135] | — | 7.4 | 26.9 | 14.88 | ok |
| exact-feature-cog (P) | 17.00 | 0.347 [0.345, 0.354] | 2.490 [2.471, 2.543] | 2.256 [2.183, 2.321] | 16.9 | 98.7 | 84.20 | ok |
| exact-raster-cog (P) | 44.86 | 0.919 [0.909, 0.976] | 6.638 [6.501, 6.689] | 5.953 [5.775, 6.106] | 44.8 | 129.2 | 84.48 | ok |
| gdal-feature-cog (P) | 15.95 | 0.326 [0.322, 0.330] | 2.357 [2.296, 2.385] | 2.123 [2.064, 2.182] | 15.9 | 103.2 | 80.18 | ok |
| gdal-raster-cog (P) | 65.37 | 1.335 [1.327, 1.376] | 9.658 [9.527, 9.826] | 8.713 [8.446, 8.876] | 65.3 | 183.3 | 80.38 | ok |
| terrio-cog (P) | 12.11 | 0.250 [0.246, 0.258] | 1.785 [1.749, 1.843] | 1.599 [1.562, 1.657] | 12.1 | 76.1 | 29.34 | ok |
| cogzilla-cog (P) | 36.90 | 0.755 [0.748, 0.769] | 5.418 [5.339, 5.515] | 4.952 [4.743, 5.025] | 36.9 | 268.7 | 205.56 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 414.56 | 8.50 | skarve | 10 | 10 | 127.59 |
| skarve-skv | 414.56 | 8.50 | terrio | 11 | 11 | 110.25 |
| skarve-cog | 265.83 | 8.46 | skarve | 7 | 7 | 266.34 |
| skarve-cog | 265.83 | 8.46 | terrio | 7 | 7 | 249.00 |
| exact-feature-cog | 265.83 | 8.46 | skarve | 9 | 9 | 143.94 |
| exact-feature-cog | 265.83 | 8.46 | terrio | 9 | 9 | 126.61 |
| exact-feature-cog | 265.83 | 8.46 | exact-feature | 7 | 7 | 277.12 |
| exact-raster-cog | 265.83 | 8.46 | skarve | 66 | none | -234.43 |
| exact-raster-cog | 265.83 | 8.46 | terrio | 136 | none | -251.76 |
| exact-raster-cog | 265.83 | 8.46 | exact-raster | 9 | 10 | 117.84 |
| gdal-feature-cog | 265.83 | 8.46 | skarve | 9 | 9 | 154.64 |
| gdal-feature-cog | 265.83 | 8.46 | terrio | 9 | 9 | 137.30 |
| gdal-feature-cog | 265.83 | 8.46 | gdal-feature | 7 | 7 | 295.62 |
| gdal-raster-cog | 265.83 | 8.46 | skarve | no finite | none | -496.02 |
| gdal-raster-cog | 265.83 | 8.46 | terrio | no finite | none | -513.36 |
| gdal-raster-cog | 265.83 | 8.46 | gdal-raster | 7 | 8 | 230.78 |
| terrio-cog | 265.83 | 8.46 | skarve | 8 | 8 | 206.44 |
| terrio-cog | 265.83 | 8.46 | terrio | 8 | 8 | 189.10 |
| cogzilla-cog | 265.83 | 8.46 | skarve | 23 | none | -114.85 |
| cogzilla-cog | 265.83 | 8.46 | terrio | 27 | none | -132.18 |
| cogzilla-cog | 265.83 | 8.46 | cogzilla | 8 | 8 | 213.10 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.54 | — | 3.361 [3.353, 3.400] | 3.284 [3.235, 3.298] | 72.9 | 42.9 | 14.99 | ok |
| skarve-skv (P) | 21.49 | 0.298 [0.294, 0.298] | — | 0.971 [0.965, 0.980] | 22.9 | 27.6 | 14.86 | ok |
| exact-feature | 70.09 | 0.969 [0.959, 0.985] | 3.259 [3.243, 3.306] | 3.163 [3.143, 3.203] | 70.2 | 117.2 | 84.44 | ok |
| exact-raster | 44.87 | 0.623 [0.608, 0.633] | 2.094 [2.059, 2.128] | 2.018 [1.985, 2.079] | 100.7 | 143.6 | 84.29 | ok |
| gdal-feature | 68.39 | 0.947 [0.879, 0.958] | 3.176 [2.990, 3.239] | 3.065 [2.900, 3.131] | 68.5 | 117.5 | 80.38 | ok |
| gdal-raster | 76.40 | 1.058 [1.032, 1.068] | 3.553 [3.466, 3.602] | 3.411 [3.400, 3.484] | 198.5 | 179.2 | 80.31 | ok |
| terrio | 52.72 | 0.727 [0.708, 0.823] | 2.463 [2.383, 2.765] | 2.390 [2.322, 2.713] | 83.3 | 112.8 | 29.34 | ok |
| cogzilla | 90.34 | 1.261 [1.225, 1.300] | 4.255 [4.140, 4.341] | 4.092 [4.016, 4.224] | 90.8 | 266.4 | 205.40 | ok |
| skarve-cog (P) | 22.19 | 0.305 [0.303, 0.309] | 1.030 [1.020, 1.036] | — | 23.5 | 29.8 | 14.99 | ok |
| exact-feature-cog (P) | 28.50 | 0.393 [0.389, 0.401] | 1.326 [1.308, 1.366] | 1.286 [1.275, 1.293] | 32.3 | 100.2 | 84.24 | ok |
| exact-raster-cog (P) | 34.16 | 0.472 [0.465, 0.485] | 1.589 [1.570, 1.633] | 1.544 [1.530, 1.600] | 69.0 | 111.3 | 84.22 | ok |
| gdal-feature-cog (P) | 28.08 | 0.389 [0.380, 0.395] | 1.309 [1.293, 1.324] | 1.277 [1.249, 1.282] | 31.9 | 99.9 | 80.22 | ok |
| gdal-raster-cog (P) | 58.20 | 0.802 [0.785, 0.824] | 2.696 [2.638, 2.800] | 2.604 [2.579, 2.716] | 142.4 | 147.0 | 80.29 | ok |
| terrio-cog (P) | 30.67 | 0.424 [0.413, 0.445] | 1.427 [1.378, 1.497] | 1.386 [1.348, 1.452] | 57.0 | 85.5 | 29.45 | ok |
| cogzilla-cog (P) | 57.53 | 0.793 [0.785, 0.800] | 2.681 [2.652, 2.694] | 2.593 [2.554, 2.613] | 62.9 | 251.2 | 205.69 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 5 | 5 | 419.60 |
| skarve-skv | 244.45 | 8.50 | exact-raster | 11 | 10 | 81.84 |
| skarve-cog | 136.07 | 8.46 | skarve | 3 | 3 | 518.86 |
| skarve-cog | 136.07 | 8.46 | exact-raster | 6 | 6 | 181.10 |
| exact-feature-cog | 136.07 | 8.46 | skarve | 4 | 4 | 424.98 |
| exact-feature-cog | 136.07 | 8.46 | exact-raster | 9 | 8 | 87.21 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 4 | 4 | 400.42 |
| exact-raster-cog | 136.07 | 8.46 | skarve | 4 | 5 | 346.44 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | 13 | 8.67 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | 4 | 4 | 442.44 |
| gdal-feature-cog | 136.07 | 8.46 | exact-raster | 9 | 7 | 104.67 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 4 | 4 | 381.86 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | 10 | 11 | 42.40 |
| gdal-raster-cog | 136.07 | 8.46 | exact-raster | no finite | none | -295.37 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 7 | 119.74 |
| terrio-cog | 136.07 | 8.46 | skarve | 4 | 4 | 403.34 |
| terrio-cog | 136.07 | 8.46 | exact-raster | 10 | 9 | 65.57 |
| terrio-cog | 136.07 | 8.46 | terrio | 7 | 6 | 170.04 |
| cogzilla-cog | 136.07 | 8.46 | skarve | 10 | 10 | 59.45 |
| cogzilla-cog | 136.07 | 8.46 | exact-raster | no finite | none | -278.32 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 5 | 4 | 301.99 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.10 | — | 3.287 [3.256, 3.320] | 3.218 [3.171, 3.239] | 71.1 | 43.4 | 14.99 | ok |
| skarve-skv (P) | 21.62 | 0.304 [0.301, 0.307] | — | 0.976 [0.965, 0.986] | 21.6 | 26.8 | 14.98 | ok |
| exact-feature | 70.55 | 0.996 [0.983, 1.009] | 3.258 [3.252, 3.291] | 3.185 [3.169, 3.215] | 70.5 | 106.9 | 84.34 | ok |
| exact-raster | 88.02 | 1.241 [1.220, 1.257] | 4.097 [3.969, 4.128] | 3.998 [3.776, 4.046] | 88.0 | 134.7 | 84.20 | ok |
| gdal-feature | 64.79 | 0.915 [0.884, 0.952] | 3.007 [2.919, 3.146] | 2.913 [2.880, 3.034] | 64.7 | 110.8 | 80.40 | ok |
| gdal-raster | 112.47 | 1.589 [1.571, 1.604] | 5.211 [5.176, 5.253] | 5.100 [5.029, 5.140] | 112.4 | 170.9 | 80.11 | ok |
| terrio | 73.34 | 1.025 [1.015, 1.061] | 3.398 [3.337, 3.472] | 3.305 [3.257, 3.388] | 73.3 | 96.6 | 29.33 | ok |
| cogzilla | 93.38 | 1.310 [1.305, 1.325] | 4.301 [4.268, 4.358] | 4.226 [4.160, 4.265] | 93.3 | 265.7 | 205.42 | ok |
| skarve-cog (P) | 22.09 | 0.311 [0.309, 0.315] | 1.024 [1.015, 1.036] | — | 22.1 | 29.4 | 14.99 | ok |
| exact-feature-cog (P) | 28.93 | 0.409 [0.402, 0.421] | 1.338 [1.323, 1.410] | 1.306 [1.289, 1.377] | 28.8 | 95.6 | 84.30 | ok |
| exact-raster-cog (P) | 53.73 | 0.756 [0.751, 0.762] | 2.485 [2.469, 2.500] | 2.430 [2.404, 2.443] | 53.6 | 128.1 | 84.29 | ok |
| gdal-feature-cog (P) | 28.83 | 0.407 [0.401, 0.409] | 1.329 [1.315, 1.352] | 1.304 [1.283, 1.319] | 28.7 | 95.5 | 80.07 | ok |
| gdal-raster-cog (P) | 75.54 | 1.059 [1.051, 1.072] | 3.493 [3.481, 3.522] | 3.416 [3.379, 3.455] | 75.5 | 177.4 | 80.33 | ok |
| terrio-cog (P) | 42.74 | 0.603 [0.595, 0.612] | 1.977 [1.967, 2.007] | 1.936 [1.910, 1.956] | 42.7 | 76.8 | 29.45 | ok |
| cogzilla-cog (P) | 60.23 | 0.848 [0.842, 0.861] | 2.794 [2.772, 2.815] | 2.732 [2.699, 2.742] | 60.2 | 248.6 | 205.31 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 414.56 | 8.50 | skarve | 9 | 9 | 229.10 |
| skarve-skv | 414.56 | 8.50 | gdal-feature | 10 | 10 | 154.10 |
| skarve-cog | 265.83 | 8.46 | skarve | 6 | 6 | 370.04 |
| skarve-cog | 265.83 | 8.46 | gdal-feature | 7 | 7 | 295.03 |
| exact-feature-cog | 265.83 | 8.46 | skarve | 7 | 7 | 277.75 |
| exact-feature-cog | 265.83 | 8.46 | gdal-feature | 8 | 8 | 202.75 |
| exact-feature-cog | 265.83 | 8.46 | exact-feature | 7 | 7 | 271.91 |
| exact-raster-cog | 265.83 | 8.46 | skarve | 16 | none | -40.60 |
| exact-raster-cog | 265.83 | 8.46 | gdal-feature | 25 | none | -115.61 |
| exact-raster-cog | 265.83 | 8.46 | exact-raster | 8 | 9 | 160.79 |
| gdal-feature-cog | 265.83 | 8.46 | skarve | 7 | 7 | 284.50 |
| gdal-feature-cog | 265.83 | 8.46 | gdal-feature | 8 | 8 | 209.49 |
| gdal-raster-cog | 265.83 | 8.46 | skarve | no finite | none | -331.28 |
| gdal-raster-cog | 265.83 | 8.46 | gdal-feature | no finite | none | -406.28 |
| gdal-raster-cog | 265.83 | 8.46 | gdal-raster | 8 | 8 | 210.44 |
| terrio-cog | 265.83 | 8.46 | skarve | 10 | 10 | 100.91 |
| terrio-cog | 265.83 | 8.46 | gdal-feature | 13 | 12 | 25.90 |
| terrio-cog | 265.83 | 8.46 | terrio | 9 | 9 | 132.32 |
| cogzilla-cog | 265.83 | 8.46 | skarve | 25 | none | -126.02 |
| cogzilla-cog | 265.83 | 8.46 | gdal-feature | 59 | none | -201.02 |
| cogzilla-cog | 265.83 | 8.46 | cogzilla | 9 | 9 | 161.41 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.71 | — | 1.467 [1.349, 1.549] | 1.386 [1.261, 1.453] | 123.6 | 76.4 | 14.99 | ok |
| skarve-skv (P) | 38.92 | 0.682 [0.646, 0.741] | — | 0.937 [0.926, 0.948] | 75.8 | 33.6 | 14.91 | ok |
| exact-feature | 146.16 | 2.556 [2.439, 2.803] | 3.778 [3.685, 3.791] | 3.515 [3.480, 3.544] | 146.5 | 125.5 | 84.43 | ok |
| exact-raster | 98.62 | 1.723 [1.632, 1.899] | 2.543 [2.500, 2.580] | 2.394 [2.347, 2.434] | 154.0 | 144.3 | 84.19 | ok |
| gdal-feature | 124.70 | 2.162 [2.067, 2.415] | 3.202 [3.182, 3.260] | 3.000 [2.952, 3.091] | 125.1 | 143.0 | 80.16 | ok |
| gdal-raster | 115.27 | 1.996 [1.918, 2.292] | 2.964 [2.950, 3.034] | 2.786 [2.766, 2.869] | 238.4 | 180.5 | 80.41 | ok |
| terrio | 53.08 | 0.933 [0.872, 1.074] | 1.368 [1.317, 1.397] | 1.267 [1.243, 1.365] | 132.5 | 138.9 | 29.35 | ok |
| cogzilla | 249.44 | 4.333 [4.159, 4.804] | 6.409 [6.366, 6.459] | 6.012 [5.939, 6.056] | 249.7 | 271.9 | 205.46 | ok |
| skarve-cog (P) | 41.55 | 0.721 [0.688, 0.793] | 1.067 [1.055, 1.080] | — | 78.1 | 45.6 | 14.99 | ok |
| exact-feature-cog (P) | 123.02 | 2.119 [2.050, 2.395] | 3.175 [3.108, 3.217] | 2.971 [2.878, 3.018] | 128.9 | 113.0 | 84.41 | ok |
| exact-raster-cog (P) | 88.24 | 1.526 [1.477, 1.705] | 2.270 [2.246, 2.300] | 2.140 [2.101, 2.167] | 123.2 | 112.4 | 84.32 | ok |
| gdal-feature-cog (P) | 96.89 | 1.666 [1.628, 1.886] | 2.498 [2.461, 2.524] | 2.337 [2.310, 2.362] | 103.9 | 111.1 | 80.29 | ok |
| gdal-raster-cog (P) | 96.53 | 1.671 [1.622, 1.854] | 2.502 [2.451, 2.521] | 2.337 [2.281, 2.380] | 181.7 | 148.1 | 80.34 | ok |
| terrio-cog (P) | 40.12 | 0.693 [0.667, 0.775] | 1.043 [1.004, 1.074] | 0.977 [0.941, 1.016] | 132.8 | 131.8 | 29.45 | ok |
| cogzilla-cog (P) | 225.70 | 3.921 [3.759, 4.300] | 5.780 [5.744, 5.823] | 5.417 [5.389, 5.450] | 237.2 | 268.1 | 205.38 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 14 | none | -13.63 |
| skarve-skv | 244.45 | 8.50 | terrio | 18 | none | -54.19 |
| skarve-cog | 136.07 | 8.46 | skarve | 9 | 9 | 61.19 |
| skarve-cog | 136.07 | 8.46 | terrio | 12 | 12 | 20.63 |
| exact-feature-cog | 136.07 | 8.46 | skarve | no finite | none | -998.10 |
| exact-feature-cog | 136.07 | 8.46 | terrio | no finite | none | -1,038.66 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 6 | 7 | 164.42 |
| exact-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -550.40 |
| exact-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -590.96 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 14 | none | -0.86 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | no finite | none | -657.70 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | no finite | none | -698.27 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 5 | 5 | 230.23 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -657.26 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -697.83 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 8 | 112.79 |
| terrio-cog | 136.07 | 8.46 | skarve | 8 | 9 | 72.09 |
| terrio-cog | 136.07 | 8.46 | terrio | 11 | 11 | 31.53 |
| cogzilla-cog | 136.07 | 8.46 | skarve | no finite | none | -2,332.99 |
| cogzilla-cog | 136.07 | 8.46 | terrio | no finite | none | -2,373.55 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 6 | 6 | 175.98 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 103.86 | — | 1.715 [1.702, 1.726] | 1.607 [1.594, 1.617] | 103.8 | 53.1 | 15.00 | ok |
| skarve-skv (P) | 60.58 | 0.583 [0.580, 0.588] | — | 0.940 [0.929, 0.946] | 60.5 | 31.5 | 14.89 | ok |
| exact-feature | 146.86 | 1.415 [1.388, 1.427] | 2.419 [2.390, 2.453] | 2.273 [2.230, 2.296] | 146.7 | 120.3 | 84.53 | ok |
| exact-raster | 140.98 | 1.352 [1.246, 1.379] | 2.331 [2.141, 2.351] | 2.191 [1.998, 2.214] | 141.0 | 136.9 | 84.20 | ok |
| gdal-feature | 127.04 | 1.220 [1.215, 1.242] | 2.097 [2.075, 2.111] | 1.964 [1.951, 1.984] | 126.8 | 119.9 | 80.34 | ok |
| gdal-raster | 151.58 | 1.459 [1.454, 1.467] | 2.502 [2.486, 2.510] | 2.344 [2.326, 2.362] | 151.5 | 172.3 | 80.34 | ok |
| terrio | 96.00 | 0.923 [0.901, 0.949] | 1.593 [1.548, 1.613] | 1.475 [1.457, 1.524] | 95.8 | 128.4 | 29.37 | ok |
| cogzilla | 250.06 | 2.405 [2.394, 2.413] | 4.125 [4.108, 4.141] | 3.865 [3.841, 3.900] | 250.0 | 274.7 | 205.29 | ok |
| skarve-cog (P) | 64.52 | 0.622 [0.619, 0.628] | 1.064 [1.058, 1.077] | — | 64.5 | 43.5 | 14.88 | ok |
| exact-feature-cog (P) | 119.99 | 1.151 [1.139, 1.160] | 1.975 [1.945, 1.995] | 1.853 [1.811, 1.862] | 119.8 | 105.0 | 84.41 | ok |
| exact-raster-cog (P) | 107.14 | 1.033 [1.025, 1.038] | 1.771 [1.761, 1.780] | 1.658 [1.648, 1.671] | 107.0 | 129.6 | 84.16 | ok |
| gdal-feature-cog (P) | 89.50 | 0.862 [0.858, 0.872] | 1.478 [1.470, 1.485] | 1.388 [1.374, 1.392] | 89.4 | 105.3 | 80.41 | ok |
| gdal-raster-cog (P) | 130.25 | 1.254 [1.247, 1.259] | 2.151 [2.121, 2.159] | 2.008 [1.990, 2.028] | 130.2 | 181.0 | 80.38 | ok |
| terrio-cog (P) | 84.54 | 0.813 [0.806, 0.839] | 1.399 [1.381, 1.442] | 1.308 [1.294, 1.356] | 84.4 | 114.3 | 29.36 | ok |
| cogzilla-cog (P) | 232.63 | 2.241 [2.229, 2.259] | 3.845 [3.830, 3.856] | 3.609 [3.577, 3.628] | 232.5 | 262.4 | 205.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 414.56 | 8.50 | skarve | 10 | 10 | 146.00 |
| skarve-skv | 414.56 | 8.50 | terrio | 12 | 12 | 44.21 |
| skarve-cog | 265.83 | 8.46 | skarve | 7 | 7 | 242.41 |
| skarve-cog | 265.83 | 8.46 | terrio | 9 | 9 | 140.63 |
| exact-feature-cog | 265.83 | 8.46 | skarve | no finite | none | -467.69 |
| exact-feature-cog | 265.83 | 8.46 | terrio | no finite | none | -569.48 |
| exact-feature-cog | 265.83 | 8.46 | exact-feature | 10 | 11 | 89.50 |
| exact-raster-cog | 265.83 | 8.46 | skarve | no finite | none | -315.09 |
| exact-raster-cog | 265.83 | 8.46 | terrio | no finite | none | -416.88 |
| exact-raster-cog | 265.83 | 8.46 | exact-raster | 8 | 9 | 121.20 |
| gdal-feature-cog | 265.83 | 8.46 | skarve | 19 | none | -80.71 |
| gdal-feature-cog | 265.83 | 8.46 | terrio | 41 | none | -182.50 |
| gdal-feature-cog | 265.83 | 8.46 | gdal-feature | 8 | 8 | 222.67 |
| gdal-raster-cog | 265.83 | 8.46 | skarve | no finite | none | -605.76 |
| gdal-raster-cog | 265.83 | 8.46 | terrio | no finite | none | -707.55 |
| gdal-raster-cog | 265.83 | 8.46 | gdal-raster | 13 | 13 | 17.06 |
| terrio-cog | 265.83 | 8.46 | skarve | 14 | none | -26.37 |
| terrio-cog | 265.83 | 8.46 | terrio | 24 | none | -128.16 |
| cogzilla-cog | 265.83 | 8.46 | skarve | no finite | none | -1,945.29 |
| cogzilla-cog | 265.83 | 8.46 | terrio | no finite | none | -2,047.07 |
| cogzilla-cog | 265.83 | 8.46 | cogzilla | 16 | none | -43.49 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 81.33 | — | 1.795 [1.651, 1.870] | 1.782 [1.702, 1.838] | 192.0 | 81.6 | 14.99 | ok |
| skarve-skv (P) | 44.84 | 0.557 [0.535, 0.606] | — | 0.982 [0.959, 1.031] | 159.3 | 35.6 | 14.99 | ok |
| exact-feature | 373.00 | 4.584 [4.483, 4.854] | 8.293 [8.012, 8.388] | 8.142 [8.000, 8.260] | 374.5 | 135.9 | 84.52 | ok |
| exact-raster | 277.40 | 3.389 [3.336, 3.616] | 6.211 [5.969, 6.228] | 6.103 [5.962, 6.166] | 333.5 | 163.0 | 84.48 | ok |
| gdal-feature | 237.41 | 2.889 [2.859, 3.088] | 5.295 [5.098, 5.334] | 5.142 [5.102, 5.284] | 238.8 | 141.6 | 80.29 | ok |
| gdal-raster | 226.42 | 2.782 [2.734, 2.978] | 5.044 [4.915, 5.092] | 4.955 [4.879, 5.068] | 355.7 | 181.0 | 80.43 | ok |
| terrio | 60.34 | 0.765 [0.716, 0.810] | 1.330 [1.305, 1.389] | 1.332 [1.286, 1.383] | 155.1 | 154.9 | 29.32 | ok |
| cogzilla | 570.15 | 7.003 [6.857, 7.464] | 12.722 [12.321, 12.806] | 12.500 [12.243, 12.727] | 570.4 | 282.9 | 205.57 | ok |
| skarve-cog (P) | 45.45 | 0.561 [0.544, 0.588] | 1.018 [0.970, 1.042] | — | 152.5 | 47.1 | 14.91 | ok |
| exact-feature-cog (P) | 377.24 | 4.606 [4.535, 4.927] | 8.386 [8.134, 8.508] | 8.283 [7.988, 8.433] | 384.6 | 114.9 | 84.27 | ok |
| exact-raster-cog (P) | 262.23 | 3.214 [3.149, 3.411] | 5.853 [5.631, 5.914] | 5.751 [5.654, 5.825] | 296.9 | 131.1 | 84.30 | ok |
| gdal-feature-cog (P) | 237.43 | 2.911 [2.867, 3.133] | 5.272 [5.130, 5.383] | 5.248 [5.077, 5.332] | 246.7 | 112.8 | 80.14 | ok |
| gdal-raster-cog (P) | 209.52 | 2.570 [2.528, 2.713] | 4.651 [4.478, 4.743] | 4.617 [4.437, 4.676] | 302.1 | 148.9 | 80.35 | ok |
| terrio-cog (P) | 49.83 | 0.621 [0.598, 0.642] | 1.087 [1.052, 1.144] | 1.095 [1.051, 1.128] | 156.6 | 137.0 | 29.45 | ok |
| cogzilla-cog (P) | 550.72 | 6.763 [6.594, 7.176] | 12.301 [11.845, 12.417] | 12.085 [11.797, 12.263] | 555.5 | 275.7 | 205.56 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 7 | 7 | 213.02 |
| skarve-skv | 244.45 | 8.50 | terrio | 16 | none | -38.02 |
| skarve-cog | 136.07 | 8.46 | skarve | 4 | 4 | 315.31 |
| skarve-cog | 136.07 | 8.46 | terrio | 10 | 9 | 64.28 |
| exact-feature-cog | 136.07 | 8.46 | skarve | no finite | none | -3,990.38 |
| exact-feature-cog | 136.07 | 8.46 | terrio | no finite | none | -4,241.42 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | no finite | none | -194.60 |
| exact-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -2,498.25 |
| exact-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -2,749.29 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 9 | 9 | 61.98 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | no finite | none | -2,182.32 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | no finite | none | -2,433.35 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | no finite | none | -144.78 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -1,814.54 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -2,065.58 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 9 | 8 | 89.95 |
| terrio-cog | 136.07 | 8.46 | skarve | 5 | 5 | 264.27 |
| terrio-cog | 136.07 | 8.46 | terrio | 13 | 13 | 13.24 |
| cogzilla-cog | 136.07 | 8.46 | skarve | no finite | none | -6,249.98 |
| cogzilla-cog | 136.07 | 8.46 | terrio | no finite | none | -6,501.02 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 8 | 7 | 121.10 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 152.22 | — | 1.400 [1.361, 1.429] | 1.320 [1.312, 1.329] | 152.1 | 60.3 | 14.99 | ok |
| skarve-skv (P) | 108.18 | 0.714 [0.700, 0.735] | — | 0.945 [0.929, 0.964] | 108.1 | 59.2 | 14.88 | ok |
| exact-feature | 363.50 | 2.387 [2.366, 2.414] | 3.335 [3.260, 3.382] | 3.149 [3.133, 3.171] | 363.3 | 122.4 | 84.37 | ok |
| exact-raster | 300.82 | 1.969 [1.957, 1.986] | 2.789 [2.679, 2.803] | 2.599 [2.582, 2.633] | 300.6 | 137.1 | 84.20 | ok |
| gdal-feature | 225.67 | 1.479 [1.461, 1.499] | 2.054 [2.027, 2.101] | 1.965 [1.926, 1.974] | 225.5 | 122.3 | 80.32 | ok |
| gdal-raster | 256.68 | 1.686 [1.668, 1.700] | 2.363 [2.304, 2.394] | 2.225 [2.213, 2.233] | 256.6 | 173.2 | 80.41 | ok |
| terrio | 115.28 | 0.759 [0.740, 0.770] | 1.052 [1.042, 1.067] | 0.995 [0.979, 1.015] | 115.2 | 140.8 | 29.35 | ok |
| cogzilla | 570.49 | 3.748 [3.723, 3.755] | 5.254 [5.107, 5.329] | 4.947 [4.919, 4.962] | 570.4 | 284.7 | 205.55 | ok |
| skarve-cog (P) | 115.51 | 0.758 [0.753, 0.762] | 1.058 [1.037, 1.076] | — | 115.4 | 57.0 | 14.98 | ok |
| exact-feature-cog (P) | 332.47 | 2.184 [2.167, 2.208] | 3.062 [2.983, 3.090] | 2.881 [2.872, 2.912] | 332.3 | 110.3 | 84.43 | ok |
| exact-raster-cog (P) | 278.90 | 1.831 [1.821, 1.858] | 2.572 [2.499, 2.599] | 2.415 [2.400, 2.437] | 278.7 | 131.0 | 84.24 | ok |
| gdal-feature-cog (P) | 193.70 | 1.269 [1.263, 1.280] | 1.789 [1.730, 1.805] | 1.677 [1.667, 1.683] | 193.6 | 108.9 | 80.38 | ok |
| gdal-raster-cog (P) | 230.53 | 1.512 [1.452, 1.530] | 2.082 [2.036, 2.147] | 2.000 [1.905, 2.022] | 230.4 | 182.1 | 80.18 | ok |
| terrio-cog (P) | 102.79 | 0.676 [0.667, 0.680] | 0.941 [0.922, 0.952] | 0.887 [0.883, 0.905] | 102.7 | 125.8 | 29.37 | ok |
| cogzilla-cog (P) | 552.06 | 3.626 [3.602, 3.656] | 5.098 [4.952, 5.148] | 4.783 [4.764, 4.809] | 551.9 | 270.5 | 205.54 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 414.56 | 8.50 | skarve | 10 | 10 | 143.03 |
| skarve-skv | 414.56 | 8.50 | terrio | 59 | none | -338.48 |
| skarve-cog | 265.83 | 8.46 | skarve | 8 | 8 | 214.15 |
| skarve-cog | 265.83 | 8.46 | terrio | no finite | none | -267.36 |
| exact-feature-cog | 265.83 | 8.46 | skarve | no finite | none | -2,616.18 |
| exact-feature-cog | 265.83 | 8.46 | terrio | no finite | none | -3,097.69 |
| exact-feature-cog | 265.83 | 8.46 | exact-feature | 9 | 9 | 132.65 |
| exact-raster-cog | 265.83 | 8.46 | skarve | no finite | none | -1,916.82 |
| exact-raster-cog | 265.83 | 8.46 | terrio | no finite | none | -2,398.33 |
| exact-raster-cog | 265.83 | 8.46 | exact-raster | 13 | 13 | 19.95 |
| gdal-feature-cog | 265.83 | 8.46 | skarve | no finite | none | -803.59 |
| gdal-feature-cog | 265.83 | 8.46 | terrio | no finite | none | -1,285.10 |
| gdal-feature-cog | 265.83 | 8.46 | gdal-feature | 9 | 9 | 146.25 |
| gdal-raster-cog | 265.83 | 8.46 | skarve | no finite | none | -1,251.13 |
| gdal-raster-cog | 265.83 | 8.46 | terrio | no finite | none | -1,732.63 |
| gdal-raster-cog | 265.83 | 8.46 | gdal-raster | 11 | 10 | 104.82 |
| terrio-cog | 265.83 | 8.46 | skarve | 6 | 6 | 376.22 |
| terrio-cog | 265.83 | 8.46 | terrio | 22 | none | -105.28 |
| cogzilla-cog | 265.83 | 8.46 | skarve | no finite | none | -5,469.35 |
| cogzilla-cog | 265.83 | 8.46 | terrio | no finite | none | -5,950.86 |
| cogzilla-cog | 265.83 | 8.46 | cogzilla | 15 | none | -32.23 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 27.92 | — | 0.948 [0.825, 1.031] | 1.028 [0.998, 1.179] | 58.0 | 40.3 | 14.88 | ok |
| skarve-skv (P) | 33.07 | 1.054 [0.970, 1.212] | — | 1.178 [1.041, 1.223] | 70.1 | 40.2 | 14.89 | ok |
| exact-feature | 64.98 | 2.328 [1.977, 2.365] | 1.974 [1.951, 2.239] | 2.364 [2.306, 2.399] | 65.0 | 95.4 | 84.38 | ok |
| exact-raster | 54.57 | 1.969 [1.688, 1.987] | 1.665 [1.639, 1.882] | 1.987 [1.961, 2.009] | 54.6 | 98.2 | 84.27 | ok |
| gdal-feature | 37.07 | 1.336 [1.126, 1.351] | 1.117 [1.102, 1.282] | 1.340 [1.307, 1.358] | 37.1 | 93.7 | 80.38 | ok |
| gdal-raster | 37.32 | 1.339 [1.138, 1.352] | 1.130 [1.105, 1.291] | 1.346 [1.324, 1.367] | 37.3 | 96.6 | 80.36 | ok |
| terrio | 50.10 | 1.794 [1.560, 1.813] | 1.526 [1.489, 1.735] | 1.818 [1.776, 1.838] | 175.0 | 89.5 | 29.45 | ok |
| cogzilla | 103.82 | 3.696 [3.162, 3.762] | 3.152 [3.064, 3.589] | 3.757 [3.679, 3.793] | 104.3 | 247.3 | 205.26 | ok |
| skarve-cog (P) | 27.59 | 0.973 [0.848, 1.002] | 0.849 [0.818, 0.961] | — | 57.3 | 39.5 | 14.86 | ok |
| exact-feature-cog (P) | 65.14 | 2.330 [1.988, 2.361] | 1.991 [1.923, 2.254] | 2.366 [2.312, 2.385] | 65.1 | 95.5 | 84.44 | ok |
| exact-raster-cog (P) | 55.13 | 1.965 [1.687, 2.004] | 1.699 [1.631, 1.920] | 1.998 [1.951, 2.027] | 55.1 | 98.2 | 84.39 | ok |
| gdal-feature-cog (P) | 37.14 | 1.330 [1.132, 1.342] | 1.126 [1.097, 1.289] | 1.345 [1.314, 1.361] | 37.1 | 93.7 | 80.26 | ok |
| gdal-raster-cog (P) | 37.45 | 1.342 [1.139, 1.358] | 1.140 [1.107, 1.296] | 1.360 [1.322, 1.369] | 37.5 | 96.5 | 80.32 | ok |
| terrio-cog (P) | 49.61 | 1.758 [1.508, 1.813] | 1.509 [1.473, 1.702] | 1.778 [1.765, 1.823] | 173.8 | 89.4 | 29.45 | ok |
| cogzilla-cog (P) | 103.83 | 3.713 [3.160, 3.766] | 3.146 [3.064, 3.578] | 3.771 [3.677, 3.790] | 104.2 | 246.7 | 205.64 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.71 | 0.12 | skarve | no finite | none | -36.24 |
| skarve-skv | 7.71 | 0.12 | gdal-feature | 2 | 2 | 61.54 |
| skarve-cog | 14.41 | 0.09 | skarve | 44 | 8 | 8.79 |
| skarve-cog | 14.41 | 0.09 | gdal-feature | 2 | 2 | 106.57 |
| exact-feature-cog | 14.41 | 0.09 | skarve | no finite | none | -479.69 |
| exact-feature-cog | 14.41 | 0.09 | gdal-feature | no finite | none | -381.91 |
| exact-feature-cog | 14.41 | 0.09 | exact-feature | no finite | none | -15.17 |
| exact-raster-cog | 14.41 | 0.09 | skarve | no finite | none | -349.42 |
| exact-raster-cog | 14.41 | 0.09 | gdal-feature | no finite | none | -251.65 |
| exact-raster-cog | 14.41 | 0.09 | exact-raster | no finite | none | -19.89 |
| gdal-feature-cog | 14.41 | 0.09 | skarve | no finite | none | -112.93 |
| gdal-feature-cog | 14.41 | 0.09 | gdal-feature | no finite | none | -15.15 |
| gdal-raster-cog | 14.41 | 0.09 | skarve | no finite | none | -117.35 |
| gdal-raster-cog | 14.41 | 0.09 | gdal-feature | no finite | none | -19.57 |
| gdal-raster-cog | 14.41 | 0.09 | gdal-raster | no finite | none | -16.13 |
| terrio-cog | 14.41 | 0.09 | skarve | no finite | none | -273.65 |
| terrio-cog | 14.41 | 0.09 | gdal-feature | no finite | none | -175.87 |
| terrio-cog | 14.41 | 0.09 | terrio | 30 | none | -4.40 |
| cogzilla-cog | 14.41 | 0.09 | skarve | no finite | none | -982.13 |
| cogzilla-cog | 14.41 | 0.09 | gdal-feature | no finite | none | -884.35 |
| cogzilla-cog | 14.41 | 0.09 | cogzilla | no finite | none | -15.51 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.12 | — | 0.965 [0.924, 1.008] | 1.021 [0.952, 1.062] | 50.0 | 53.4 | 14.88 | ok |
| skarve-skv (P) | 52.17 | 1.036 [0.992, 1.082] | — | 1.074 [1.013, 1.088] | 52.1 | 38.4 | 14.89 | ok |
| exact-feature | 64.98 | 1.298 [1.266, 1.343] | 1.243 [1.232, 1.275] | 1.341 [1.275, 1.366] | 64.9 | 95.4 | 84.32 | ok |
| exact-raster | 54.87 | 1.092 [1.068, 1.122] | 1.054 [1.025, 1.072] | 1.137 [1.079, 1.145] | 54.9 | 98.2 | 84.32 | ok |
| gdal-feature | 36.98 | 0.736 [0.722, 0.760] | 0.708 [0.699, 0.722] | 0.761 [0.727, 0.777] | 36.9 | 93.7 | 80.26 | ok |
| gdal-raster | 37.13 | 0.740 [0.725, 0.763] | 0.711 [0.703, 0.722] | 0.771 [0.731, 0.779] | 37.1 | 96.4 | 80.29 | ok |
| terrio | 111.06 | 2.211 [2.140, 2.286] | 2.147 [2.088, 2.165] | 2.289 [2.177, 2.337] | 111.0 | 85.8 | 29.35 | ok |
| cogzilla | 103.71 | 2.074 [2.021, 2.120] | 1.993 [1.950, 2.026] | 2.148 [2.042, 2.166] | 103.7 | 248.5 | 205.54 | ok |
| skarve-cog (P) | 48.25 | 0.979 [0.941, 1.050] | 0.931 [0.919, 0.987] | — | 48.1 | 49.4 | 14.88 | ok |
| exact-feature-cog (P) | 65.80 | 1.313 [1.279, 1.335] | 1.264 [1.233, 1.290] | 1.349 [1.288, 1.378] | 65.7 | 95.5 | 84.38 | ok |
| exact-raster-cog (P) | 55.15 | 1.102 [1.067, 1.136] | 1.060 [1.049, 1.075] | 1.141 [1.078, 1.152] | 55.1 | 98.3 | 84.42 | ok |
| gdal-feature-cog (P) | 37.19 | 0.741 [0.725, 0.764] | 0.712 [0.699, 0.727] | 0.768 [0.733, 0.778] | 37.1 | 93.8 | 80.40 | ok |
| gdal-raster-cog (P) | 37.49 | 0.750 [0.733, 0.768] | 0.717 [0.706, 0.729] | 0.774 [0.738, 0.785] | 37.4 | 96.4 | 80.24 | ok |
| terrio-cog (P) | 110.78 | 2.191 [2.134, 2.265] | 2.118 [2.082, 2.180] | 2.266 [2.158, 2.317] | 110.7 | 85.8 | 29.34 | ok |
| cogzilla-cog (P) | 103.53 | 2.059 [2.022, 2.152] | 1.988 [1.949, 2.018] | 2.150 [2.049, 2.166] | 103.5 | 248.2 | 205.38 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.71 | 0.12 | skarve | no finite | none | -34.58 |
| skarve-skv | 7.71 | 0.12 | gdal-feature | no finite | none | -205.87 |
| skarve-cog | 14.14 | 0.09 | skarve | 8 | 7 | -3.76 |
| skarve-cog | 14.14 | 0.09 | gdal-feature | no finite | none | -175.05 |
| exact-feature-cog | 14.14 | 0.09 | skarve | no finite | none | -217.83 |
| exact-feature-cog | 14.14 | 0.09 | gdal-feature | no finite | none | -389.12 |
| exact-feature-cog | 14.14 | 0.09 | exact-feature | no finite | none | -23.43 |
| exact-raster-cog | 14.14 | 0.09 | skarve | no finite | none | -78.87 |
| exact-raster-cog | 14.14 | 0.09 | gdal-feature | no finite | none | -250.15 |
| exact-raster-cog | 14.14 | 0.09 | exact-raster | no finite | none | -17.60 |
| gdal-feature-cog | 14.14 | 0.09 | skarve | 2 | 1 | 154.77 |
| gdal-feature-cog | 14.14 | 0.09 | gdal-feature | no finite | none | -16.51 |
| gdal-raster-cog | 14.14 | 0.09 | skarve | 2 | 2 | 149.70 |
| gdal-raster-cog | 14.14 | 0.09 | gdal-feature | no finite | none | -21.58 |
| gdal-raster-cog | 14.14 | 0.09 | gdal-raster | no finite | none | -19.42 |
| terrio-cog | 14.14 | 0.09 | skarve | no finite | none | -800.78 |
| terrio-cog | 14.14 | 0.09 | gdal-feature | no finite | none | -972.07 |
| terrio-cog | 14.14 | 0.09 | terrio | 50 | none | -5.89 |
| cogzilla-cog | 14.14 | 0.09 | skarve | no finite | none | -710.68 |
| cogzilla-cog | 14.14 | 0.09 | gdal-feature | no finite | none | -881.96 |
| cogzilla-cog | 14.14 | 0.09 | cogzilla | 76 | none | -11.26 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.50 | — | 1.056 [1.051, 1.078] | 1.059 [1.037, 1.074] | 158.9 | 61.4 | 14.86 | ok |
| skarve-skv (P) | 45.79 | 0.947 [0.927, 0.952] | — | 1.000 [0.986, 1.006] | 160.1 | 37.7 | 14.98 | ok |
| exact-feature | 331.73 | 6.845 [6.738, 6.963] | 7.245 [7.208, 7.310] | 7.229 [7.185, 7.290] | 336.5 | 134.6 | 84.27 | ok |
| exact-raster | 213.32 | 4.397 [4.292, 4.474] | 4.650 [4.613, 4.687] | 4.659 [4.587, 4.685] | 246.9 | 147.4 | 84.35 | ok |
| gdal-feature | 101.14 | 2.100 [1.995, 2.125] | 2.205 [2.155, 2.233] | 2.204 [2.142, 2.225] | 106.5 | 125.7 | 80.26 | ok |
| gdal-raster | 76.63 | 1.577 [1.548, 1.608] | 1.674 [1.656, 1.688] | 1.675 [1.662, 1.682] | 168.5 | 167.7 | 80.41 | ok |
| terrio | 66.13 | 1.358 [1.307, 1.367] | 1.438 [1.406, 1.455] | 1.425 [1.405, 1.458] | 198.8 | 165.9 | 29.45 | ok |
| cogzilla | 623.49 | 12.895 [12.602, 12.992] | 13.612 [13.551, 13.675] | 13.613 [13.374, 13.687] | 623.8 | 303.2 | 205.30 | ok |
| skarve-cog (P) | 45.78 | 0.944 [0.931, 0.964] | 1.000 [0.994, 1.014] | — | 157.8 | 53.6 | 14.90 | ok |
| exact-feature-cog (P) | 348.77 | 7.173 [7.015, 7.253] | 7.577 [7.540, 7.664] | 7.564 [7.492, 7.651] | 356.5 | 124.1 | 84.31 | ok |
| exact-raster-cog (P) | 210.80 | 4.372 [4.259, 4.459] | 4.597 [4.591, 4.624] | 4.613 [4.567, 4.629] | 231.1 | 123.2 | 84.42 | ok |
| gdal-feature-cog (P) | 114.51 | 2.366 [2.288, 2.456] | 2.503 [2.480, 2.581] | 2.491 [2.451, 2.626] | 126.1 | 121.9 | 80.44 | ok |
| gdal-raster-cog (P) | 72.22 | 1.490 [1.466, 1.510] | 1.580 [1.572, 1.595] | 1.580 [1.550, 1.592] | 145.5 | 163.1 | 80.25 | ok |
| terrio-cog (P) | 62.79 | 1.301 [1.267, 1.324] | 1.372 [1.360, 1.412] | 1.370 [1.361, 1.391] | 200.7 | 154.2 | 29.34 | ok |
| cogzilla-cog (P) | 620.28 | 12.761 [12.590, 13.009] | 13.576 [13.457, 13.629] | 13.559 [13.376, 13.630] | 620.6 | 288.4 | 205.43 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 78.31 | 2.21 | skarve | 29 | none | -41.12 |
| skarve-skv | 78.31 | 2.21 | terrio | 4 | 4 | 180.12 |
| skarve-cog | 74.48 | 2.10 | skarve | 28 | none | -39.20 |
| skarve-cog | 74.48 | 2.10 | terrio | 4 | 4 | 182.05 |
| exact-feature-cog | 74.48 | 2.10 | skarve | no finite | none | -3,966.83 |
| exact-feature-cog | 74.48 | 2.10 | terrio | no finite | none | -3,745.58 |
| exact-feature-cog | 74.48 | 2.10 | exact-feature | no finite | none | -277.06 |
| exact-raster-cog | 74.48 | 2.10 | skarve | no finite | none | -2,191.36 |
| exact-raster-cog | 74.48 | 2.10 | terrio | no finite | none | -1,970.12 |
| exact-raster-cog | 74.48 | 2.10 | exact-raster | 30 | none | -51.61 |
| gdal-feature-cog | 74.48 | 2.10 | skarve | no finite | none | -944.52 |
| gdal-feature-cog | 74.48 | 2.10 | terrio | no finite | none | -723.28 |
| gdal-feature-cog | 74.48 | 2.10 | gdal-feature | no finite | none | -269.75 |
| gdal-raster-cog | 74.48 | 2.10 | skarve | no finite | none | -381.12 |
| gdal-raster-cog | 74.48 | 2.10 | terrio | no finite | none | -159.87 |
| gdal-raster-cog | 74.48 | 2.10 | gdal-raster | 17 | none | -18.28 |
| terrio-cog | 74.48 | 2.10 | skarve | no finite | none | -265.65 |
| terrio-cog | 74.48 | 2.10 | terrio | 23 | none | -44.41 |
| cogzilla-cog | 74.48 | 2.10 | skarve | no finite | none | -7,520.87 |
| cogzilla-cog | 74.48 | 2.10 | terrio | no finite | none | -7,299.63 |
| cogzilla-cog | 74.48 | 2.10 | cogzilla | 24 | none | -43.87 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 120.67 | — | 1.140 [1.042, 1.150] | 0.996 [0.982, 1.004] | 120.6 | 71.4 | 14.89 | ok |
| skarve-skv (P) | 105.81 | 0.877 [0.870, 0.959] | — | 0.871 [0.865, 0.941] | 105.7 | 105.2 | 14.89 | ok |
| exact-feature | 299.12 | 2.480 [2.428, 2.497] | 2.805 [2.642, 2.827] | 2.463 [2.423, 2.492] | 299.0 | 123.8 | 84.38 | ok |
| exact-raster | 228.04 | 1.892 [1.860, 1.903] | 2.137 [2.023, 2.164] | 1.877 [1.859, 1.902] | 228.0 | 147.1 | 84.32 | ok |
| gdal-feature | 58.11 | 0.483 [0.477, 0.486] | 0.549 [0.538, 0.552] | 0.477 [0.476, 0.483] | 58.0 | 120.2 | 80.37 | ok |
| gdal-raster | 112.35 | 0.926 [0.919, 0.934] | 1.062 [0.960, 1.065] | 0.922 [0.920, 0.936] | 112.3 | 186.9 | 80.28 | ok |
| terrio | 130.07 | 1.076 [1.055, 1.091] | 1.216 [1.137, 1.246] | 1.072 [1.056, 1.088] | 129.9 | 141.3 | 29.32 | ok |
| cogzilla | 624.62 | 5.174 [5.118, 5.223] | 5.878 [5.455, 5.943] | 5.132 [5.115, 5.202] | 624.3 | 295.2 | 205.54 | ok |
| skarve-cog (P) | 121.56 | 1.004 [0.996, 1.018] | 1.148 [1.063, 1.157] | — | 121.5 | 69.9 | 14.99 | ok |
| exact-feature-cog (P) | 283.67 | 2.353 [2.300, 2.376] | 2.655 [2.477, 2.727] | 2.343 [2.284, 2.374] | 283.6 | 118.7 | 84.32 | ok |
| exact-raster-cog (P) | 215.29 | 1.775 [1.764, 1.805] | 2.014 [1.883, 2.045] | 1.771 [1.762, 1.798] | 215.2 | 143.6 | 84.38 | ok |
| gdal-feature-cog (P) | 43.70 | 0.362 [0.358, 0.364] | 0.412 [0.379, 0.415] | 0.359 [0.358, 0.363] | 43.6 | 116.5 | 80.28 | ok |
| gdal-raster-cog (P) | 94.98 | 0.785 [0.776, 0.790] | 0.897 [0.813, 0.901] | 0.782 [0.776, 0.786] | 95.0 | 203.1 | 80.21 | ok |
| terrio-cog (P) | 129.35 | 1.064 [1.046, 1.083] | 1.209 [1.146, 1.224] | 1.063 [1.040, 1.078] | 129.2 | 142.2 | 29.35 | ok |
| cogzilla-cog (P) | 621.24 | 5.140 [5.085, 5.183] | 5.870 [5.468, 5.884] | 5.108 [5.092, 5.144] | 621.1 | 290.8 | 205.62 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 132.45 | 2.21 | skarve | 9 | 11 | 31.20 |
| skarve-skv | 132.45 | 2.21 | gdal-feature | no finite | none | -775.35 |
| skarve-cog | 138.30 | 2.10 | skarve | no finite | none | -138.26 |
| skarve-cog | 138.30 | 2.10 | gdal-feature | no finite | none | -944.81 |
| exact-feature-cog | 138.30 | 2.10 | skarve | no finite | none | -2,249.61 |
| exact-feature-cog | 138.30 | 2.10 | gdal-feature | no finite | none | -3,056.16 |
| exact-feature-cog | 138.30 | 2.10 | exact-feature | 9 | 9 | 76.53 |
| exact-raster-cog | 138.30 | 2.10 | skarve | no finite | none | -1,362.91 |
| exact-raster-cog | 138.30 | 2.10 | gdal-feature | no finite | none | -2,169.46 |
| exact-raster-cog | 138.30 | 2.10 | exact-raster | 11 | 11 | 37.07 |
| gdal-feature-cog | 138.30 | 2.10 | skarve | 2 | 2 | 866.15 |
| gdal-feature-cog | 138.30 | 2.10 | gdal-feature | 10 | 9 | 59.60 |
| gdal-raster-cog | 138.30 | 2.10 | skarve | 6 | 6 | 204.43 |
| gdal-raster-cog | 138.30 | 2.10 | gdal-feature | no finite | none | -602.12 |
| gdal-raster-cog | 138.30 | 2.10 | gdal-raster | 8 | 8 | 88.26 |
| terrio-cog | 138.30 | 2.10 | skarve | no finite | none | -236.89 |
| terrio-cog | 138.30 | 2.10 | gdal-feature | no finite | none | -1,043.44 |
| terrio-cog | 138.30 | 2.10 | terrio | 190 | none | -117.63 |
| cogzilla-cog | 138.30 | 2.10 | skarve | no finite | none | -6,643.08 |
| cogzilla-cog | 138.30 | 2.10 | gdal-feature | no finite | none | -7,449.63 |
| cogzilla-cog | 138.30 | 2.10 | cogzilla | 41 | none | -87.38 |

## Starting from an existing COG · [owned](../data/recheck/public/tiles/measured/owned)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/63fdf0adbb2d4a24bdf60de32f6a5835ae97e8cc)

[Workflow 52344923222](https://github.com/FlorentCf/skarve/actions/runs/52344923222) · [Measured build and worker](../data/recheck/public/tiles/receipt.json)

All methods start with the same existing COG. The only preparation charged here is compiling a new SKV from that COG. Compare the conversion rows separately.

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.29 | — | 0.967 [0.884, 1.033] | 2.6 | 24.1 | 14.91 | ok |
| skarve-skv (P) | 2.43 | 1.034 [0.968, 1.132] | — | 2.7 | 24.4 | 14.89 | ok |
| exact-feature | 4.31 | 1.823 [1.730, 1.930] | 1.772 [1.644, 1.877] | 4.3 | 91.7 | 84.38 | ok |
| exact-raster | 16.60 | 7.161 [7.104, 8.262] | 7.267 [6.793, 7.559] | 51.3 | 110.2 | 84.34 | ok |
| gdal-feature | 4.43 | 1.936 [1.802, 2.020] | 1.827 [1.664, 2.010] | 4.4 | 91.5 | 80.38 | ok |
| gdal-raster | 46.50 | 19.356 [17.592, 21.537] | 18.097 [17.603, 19.993] | 136.4 | 146.4 | 80.47 | ok |
| terrio | 2.90 | 1.239 [1.173, 1.304] | 1.188 [1.091, 1.261] | 4.1 | 69.1 | 29.36 | ok |
| cogzilla | 5.38 | 2.368 [2.216, 2.428] | 2.260 [2.008, 2.462] | 5.7 | 243.5 | 205.51 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 197.14 | 8.50 | skarve | no finite | none | -198.63 |
| skarve-skv | 197.14 | 8.50 | terrio | 423 | none | -191.40 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti COG · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.14 | — | 0.920 [0.876, 0.985] | 2.1 | 24.5 | 14.99 | ok |
| skarve-skv (P) | 2.36 | 1.087 [1.015, 1.142] | — | 2.3 | 24.7 | 14.88 | ok |
| exact-feature | 4.22 | 1.986 [1.910, 2.089] | 1.827 [1.691, 1.976] | 4.2 | 91.5 | 84.14 | ok |
| exact-raster | 47.40 | 22.018 [20.671, 22.764] | 20.284 [18.723, 21.478] | 47.3 | 127.2 | 84.61 | ok |
| gdal-feature | 4.41 | 2.051 [1.849, 2.157] | 1.841 [1.707, 2.021] | 4.3 | 91.4 | 80.30 | ok |
| gdal-raster | 71.94 | 31.970 [28.354, 34.967] | 29.192 [25.600, 32.487] | 71.8 | 178.8 | 80.25 | ok |
| terrio | 2.32 | 1.084 [1.004, 1.113] | 0.984 [0.917, 1.006] | 2.2 | 69.0 | 29.45 | ok |
| cogzilla | 5.35 | 2.475 [2.407, 2.640] | 2.272 [2.079, 2.491] | 5.3 | 243.1 | 205.25 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 369.75 | 8.50 | skarve | no finite | none | -372.29 |
| skarve-skv | 369.75 | 8.50 | terrio | no finite | none | -370.66 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 7.99 | — | 1.125 [1.114, 1.136] | 8.3 | 26.7 | 14.98 | ok |
| skarve-skv (P) | 7.11 | 0.889 [0.880, 0.898] | — | 7.5 | 24.6 | 14.91 | ok |
| exact-feature | 15.15 | 1.883 [1.854, 1.953] | 2.138 [2.084, 2.176] | 20.0 | 104.6 | 84.22 | ok |
| exact-raster | 25.23 | 3.149 [3.123, 3.227] | 3.573 [3.503, 3.613] | 60.6 | 117.0 | 84.44 | ok |
| gdal-feature | 14.04 | 1.755 [1.735, 1.809] | 1.989 [1.946, 2.018] | 19.5 | 108.9 | 80.59 | ok |
| gdal-raster | 52.69 | 6.643 [6.409, 6.694] | 7.430 [7.342, 7.478] | 145.7 | 148.4 | 80.36 | ok |
| terrio | 11.51 | 1.438 [1.385, 1.483] | 1.618 [1.571, 1.663] | 17.3 | 82.0 | 29.45 | ok |
| cogzilla | 36.80 | 4.634 [4.525, 4.709] | 5.189 [5.142, 5.253] | 41.2 | 276.9 | 205.45 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 197.14 | 8.50 | skarve | 225 | none | -185.60 |
| skarve-skv | 197.14 | 8.50 | terrio | 45 | none | -140.39 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti COG · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 7.73 | — | 1.128 [1.104, 1.141] | 7.7 | 27.0 | 14.99 | ok |
| skarve-skv (P) | 6.86 | 0.887 [0.876, 0.905] | — | 6.8 | 25.0 | 14.90 | ok |
| exact-feature | 17.15 | 2.216 [2.179, 2.265] | 2.501 [2.445, 2.546] | 17.1 | 98.7 | 84.39 | ok |
| exact-raster | 45.20 | 5.817 [5.757, 5.957] | 6.610 [6.496, 6.705] | 45.1 | 129.2 | 84.40 | ok |
| gdal-feature | 16.24 | 2.096 [2.069, 2.134] | 2.375 [2.329, 2.411] | 16.2 | 103.4 | 80.44 | ok |
| gdal-raster | 66.38 | 8.582 [8.435, 8.796] | 9.679 [9.481, 9.898] | 66.3 | 183.1 | 80.32 | ok |
| terrio | 12.44 | 1.618 [1.577, 1.627] | 1.789 [1.763, 1.847] | 12.4 | 76.0 | 29.34 | ok |
| cogzilla | 37.29 | 4.819 [4.776, 4.941] | 5.435 [5.378, 5.531] | 37.3 | 269.2 | 205.34 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 369.75 | 8.50 | skarve | 423 | none | -358.90 |
| skarve-skv | 369.75 | 8.50 | terrio | 67 | none | -298.40 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti COG · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.37 | — | 1.031 [1.019, 1.035] | 23.7 | 29.7 | 14.88 | ok |
| skarve-skv (P) | 21.70 | 0.970 [0.966, 0.981] | — | 23.0 | 27.9 | 14.99 | ok |
| exact-feature | 28.49 | 1.275 [1.257, 1.291] | 1.314 [1.302, 1.327] | 32.3 | 99.9 | 84.39 | ok |
| exact-raster | 34.43 | 1.543 [1.521, 1.587] | 1.587 [1.565, 1.636] | 69.4 | 111.7 | 84.32 | ok |
| gdal-feature | 28.69 | 1.279 [1.264, 1.327] | 1.321 [1.308, 1.362] | 32.6 | 100.5 | 80.33 | ok |
| gdal-raster | 58.60 | 2.610 [2.594, 2.670] | 2.690 [2.679, 2.764] | 144.5 | 147.1 | 80.37 | ok |
| terrio | 30.77 | 1.376 [1.349, 1.455] | 1.422 [1.393, 1.489] | 57.5 | 85.8 | 29.45 | ok |
| cogzilla | 57.72 | 2.576 [2.561, 2.621] | 2.651 [2.638, 2.692] | 63.2 | 250.6 | 205.57 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 197.14 | 8.50 | skarve | 295 | none | -189.37 |
| skarve-skv | 197.14 | 8.50 | exact-feature | 30 | none | -108.98 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti COG · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.28 | — | 1.035 [1.020, 1.044] | 22.2 | 28.9 | 14.88 | ok |
| skarve-skv (P) | 21.51 | 0.966 [0.958, 0.981] | — | 21.4 | 26.6 | 14.88 | ok |
| exact-feature | 28.95 | 1.300 [1.291, 1.325] | 1.342 [1.331, 1.351] | 28.9 | 95.7 | 84.39 | ok |
| exact-raster | 53.97 | 2.429 [2.415, 2.462] | 2.519 [2.501, 2.550] | 53.8 | 128.6 | 84.44 | ok |
| gdal-feature | 28.95 | 1.295 [1.282, 1.317] | 1.344 [1.308, 1.366] | 28.8 | 95.7 | 80.31 | ok |
| gdal-raster | 76.02 | 3.406 [3.384, 3.453] | 3.540 [3.514, 3.560] | 75.9 | 177.1 | 80.27 | ok |
| terrio | 44.03 | 1.978 [1.889, 2.006] | 2.026 [1.996, 2.075] | 43.9 | 80.9 | 29.45 | ok |
| cogzilla | 60.39 | 2.709 [2.696, 2.732] | 2.814 [2.788, 2.822] | 60.3 | 248.7 | 205.68 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 369.75 | 8.50 | skarve | 482 | none | -360.28 |
| skarve-skv | 369.75 | 8.50 | gdal-feature | 50 | none | -274.61 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti COG · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.73 | — | 1.073 [1.038, 1.104] | 77.5 | 45.9 | 14.99 | ok |
| skarve-skv (P) | 38.99 | 0.932 [0.906, 0.963] | — | 75.9 | 33.8 | 14.99 | ok |
| exact-feature | 123.15 | 2.932 [2.894, 3.015] | 3.131 [3.095, 3.220] | 129.3 | 114.3 | 84.40 | ok |
| exact-raster | 88.05 | 2.115 [2.085, 2.147] | 2.256 [2.231, 2.302] | 123.0 | 112.6 | 84.38 | ok |
| gdal-feature | 97.49 | 2.341 [2.297, 2.393] | 2.515 [2.451, 2.547] | 104.5 | 111.9 | 80.07 | ok |
| gdal-raster | 97.05 | 2.350 [2.289, 2.399] | 2.491 [2.474, 2.528] | 182.8 | 148.2 | 80.21 | ok |
| terrio | 40.71 | 0.987 [0.948, 1.018] | 1.047 [1.010, 1.088] | 133.5 | 118.0 | 29.35 | ok |
| cogzilla | 225.50 | 5.431 [5.322, 5.488] | 5.801 [5.679, 5.890] | 236.8 | 267.1 | 205.43 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 197.14 | 8.50 | skarve | 73 | none | -162.68 |
| skarve-skv | 197.14 | 8.50 | terrio | 115 | none | -172.89 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti COG · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 64.94 | — | 1.071 [1.060, 1.076] | 64.9 | 43.1 | 14.87 | ok |
| skarve-skv (P) | 60.70 | 0.933 [0.929, 0.943] | — | 60.7 | 31.3 | 14.98 | ok |
| exact-feature | 117.52 | 1.808 [1.804, 1.816] | 1.937 [1.919, 1.948] | 117.5 | 105.0 | 84.36 | ok |
| exact-raster | 107.42 | 1.654 [1.649, 1.670] | 1.773 [1.765, 1.780] | 107.3 | 130.0 | 84.55 | ok |
| gdal-feature | 89.62 | 1.378 [1.376, 1.384] | 1.478 [1.468, 1.481] | 89.5 | 105.4 | 80.45 | ok |
| gdal-raster | 130.97 | 2.013 [2.008, 2.030] | 2.156 [2.150, 2.163] | 131.0 | 180.9 | 80.16 | ok |
| terrio | 85.24 | 1.315 [1.300, 1.351] | 1.406 [1.395, 1.436] | 85.2 | 114.3 | 29.35 | ok |
| cogzilla | 232.03 | 3.570 [3.555, 3.593] | 3.829 [3.795, 3.835] | 231.9 | 262.0 | 205.69 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 369.75 | 8.50 | skarve | 88 | none | -315.97 |
| skarve-skv | 369.75 | 8.50 | terrio | 16 | none | -41.48 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti COG · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.72 | — | 0.999 [0.982, 1.027] | 155.5 | 47.0 | 14.88 | ok |
| skarve-skv (P) | 45.19 | 1.001 [0.974, 1.018] | — | 155.8 | 35.2 | 14.87 | ok |
| exact-feature | 382.70 | 8.391 [8.035, 8.532] | 8.445 [8.105, 8.521] | 390.0 | 116.3 | 84.50 | ok |
| exact-raster | 262.58 | 5.716 [5.543, 5.898] | 5.803 [5.592, 5.858] | 297.6 | 131.1 | 84.50 | ok |
| gdal-feature | 241.94 | 5.262 [5.114, 5.396] | 5.344 [5.144, 5.419] | 251.3 | 112.4 | 80.41 | ok |
| gdal-raster | 211.14 | 4.618 [4.476, 4.703] | 4.652 [4.514, 4.708] | 304.5 | 148.6 | 80.30 | ok |
| terrio | 51.33 | 1.118 [1.077, 1.129] | 1.108 [1.078, 1.150] | 160.0 | 137.2 | 29.35 | ok |
| cogzilla | 552.57 | 12.065 [11.713, 12.424] | 12.230 [11.816, 12.288] | 557.8 | 276.4 | 205.67 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 197.14 | 8.50 | skarve | 378 | none | -194.14 |
| skarve-skv | 197.14 | 8.50 | terrio | 33 | none | -129.73 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti COG · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 116.64 | — | 1.081 [1.037, 1.090] | 116.5 | 55.7 | 14.88 | ok |
| skarve-skv (P) | 107.66 | 0.925 [0.918, 0.965] | — | 107.5 | 59.6 | 14.87 | ok |
| exact-feature | 332.02 | 2.853 [2.830, 2.863] | 3.080 [3.016, 3.091] | 331.9 | 110.1 | 84.22 | ok |
| exact-raster | 279.11 | 2.395 [2.382, 2.424] | 2.589 [2.519, 2.600] | 279.0 | 131.2 | 84.26 | ok |
| gdal-feature | 193.47 | 1.662 [1.648, 1.671] | 1.794 [1.741, 1.800] | 193.3 | 108.7 | 80.21 | ok |
| gdal-raster | 232.44 | 1.993 [1.889, 2.009] | 2.141 [2.059, 2.163] | 232.3 | 182.3 | 80.38 | ok |
| terrio | 103.78 | 0.887 [0.872, 0.908] | 0.953 [0.937, 0.966] | 103.5 | 125.5 | 29.45 | ok |
| cogzilla | 552.61 | 4.740 [4.709, 4.766] | 5.129 [5.028, 5.144] | 552.5 | 270.3 | 205.64 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 369.75 | 8.50 | skarve | 42 | none | -267.27 |
| skarve-skv | 369.75 | 8.50 | terrio | no finite | none | -434.76 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda COG · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 27.60 | — | 0.947 [0.848, 0.965] | 57.4 | 41.0 | 14.98 | ok |
| skarve-skv (P) | 29.28 | 1.056 [1.036, 1.179] | — | 61.8 | 42.1 | 14.99 | ok |
| exact-feature | 65.22 | 2.363 [2.312, 2.378] | 2.228 [1.963, 2.292] | 65.2 | 95.1 | 84.12 | ok |
| exact-raster | 55.40 | 2.005 [1.967, 2.021] | 1.897 [1.681, 1.939] | 55.4 | 98.1 | 84.28 | ok |
| gdal-feature | 37.18 | 1.349 [1.318, 1.363] | 1.269 [1.123, 1.307] | 37.2 | 93.7 | 80.39 | ok |
| gdal-raster | 37.61 | 1.362 [1.330, 1.377] | 1.290 [1.133, 1.319] | 37.6 | 96.4 | 80.21 | ok |
| terrio | 49.67 | 1.790 [1.760, 1.814] | 1.715 [1.487, 1.736] | 174.9 | 89.6 | 29.45 | ok |
| cogzilla | 103.98 | 3.760 [3.681, 3.815] | 3.549 [3.177, 3.658] | 104.4 | 246.6 | 205.52 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.23 | 0.12 | skarve | no finite | none | -37.00 |
| skarve-skv | 7.23 | 0.12 | gdal-feature | 1 | 2 | 86.68 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda COG · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.11 | — | 0.974 [0.945, 1.003] | 50.1 | 47.2 | 14.99 | ok |
| skarve-skv (P) | 51.57 | 1.027 [0.997, 1.058] | — | 51.5 | 39.2 | 14.99 | ok |
| exact-feature | 65.07 | 1.302 [1.269, 1.352] | 1.262 [1.258, 1.287] | 65.0 | 95.2 | 84.22 | ok |
| exact-raster | 55.35 | 1.117 [1.076, 1.141] | 1.082 [1.067, 1.097] | 55.3 | 98.2 | 84.44 | ok |
| gdal-feature | 37.35 | 0.747 [0.728, 0.772] | 0.728 [0.719, 0.737] | 37.3 | 93.7 | 80.26 | ok |
| gdal-raster | 38.06 | 0.756 [0.745, 0.793] | 0.745 [0.730, 0.751] | 38.0 | 96.4 | 80.21 | ok |
| terrio | 110.98 | 2.216 [2.145, 2.277] | 2.153 [2.142, 2.189] | 111.0 | 85.7 | 29.37 | ok |
| cogzilla | 103.77 | 2.076 [2.024, 2.158] | 2.018 [2.007, 2.042] | 103.7 | 247.5 | 205.43 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.19 | 0.12 | skarve | no finite | none | -25.06 |
| skarve-skv | 7.19 | 0.12 | gdal-feature | no finite | none | -188.68 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda COG · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.01 | — | 1.000 [0.987, 1.008] | 157.8 | 53.2 | 14.89 | ok |
| skarve-skv (P) | 46.13 | 1.000 [0.993, 1.013] | — | 161.2 | 37.4 | 14.85 | ok |
| exact-feature | 351.35 | 7.611 [7.479, 7.739] | 7.614 [7.494, 7.662] | 359.8 | 125.9 | 84.17 | ok |
| exact-raster | 212.77 | 4.575 [4.525, 4.669] | 4.594 [4.524, 4.659] | 232.6 | 143.2 | 84.43 | ok |
| gdal-feature | 119.08 | 2.579 [2.470, 2.613] | 2.561 [2.482, 2.614] | 130.2 | 120.9 | 80.39 | ok |
| gdal-raster | 73.69 | 1.604 [1.552, 1.612] | 1.588 [1.577, 1.611] | 145.6 | 162.9 | 80.24 | ok |
| terrio | 63.55 | 1.377 [1.355, 1.438] | 1.377 [1.359, 1.416] | 202.2 | 159.9 | 29.45 | ok |
| cogzilla | 622.93 | 13.532 [13.324, 13.660] | 13.502 [13.340, 13.593] | 623.3 | 291.7 | 205.62 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 77.68 | 2.21 | skarve | no finite | none | -77.75 |
| skarve-skv | 77.68 | 2.21 | terrio | 5 | 5 | 155.21 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda COG · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 121.91 | — | 1.142 [1.084, 1.151] | 121.8 | 80.3 | 14.88 | ok |
| skarve-skv (P) | 106.40 | 0.876 [0.869, 0.922] | — | 106.4 | 105.4 | 14.99 | ok |
| exact-feature | 285.29 | 2.334 [2.316, 2.422] | 2.660 [2.526, 2.705] | 285.2 | 118.4 | 84.09 | ok |
| exact-raster | 215.94 | 1.780 [1.759, 1.805] | 2.023 [1.914, 2.041] | 215.9 | 143.5 | 84.50 | ok |
| gdal-feature | 43.82 | 0.360 [0.356, 0.364] | 0.411 [0.387, 0.416] | 43.7 | 116.3 | 80.14 | ok |
| gdal-raster | 96.07 | 0.791 [0.782, 0.796] | 0.902 [0.851, 0.914] | 96.0 | 203.1 | 80.21 | ok |
| terrio | 130.15 | 1.069 [1.060, 1.081] | 1.217 [1.134, 1.233] | 130.0 | 142.2 | 29.32 | ok |
| cogzilla | 619.99 | 5.094 [5.063, 5.141] | 5.844 [5.509, 5.863] | 619.8 | 290.5 | 205.54 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 125.46 | 2.21 | skarve | 9 | 11 | 37.07 |
| skarve-skv | 125.46 | 2.21 | gdal-feature | no finite | none | -967.35 |

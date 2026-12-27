# Alternative algorithms and prepared representations

[Report](../COMPETITIVE_RESULTS.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/export/cells.csv) · [Paired records](../data/export/pairs.csv) · [Preprocessing](../data/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Rectangular summed-area table · [rectangles](../data/rc/public/methods/measured/rectangles)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52089788624](https://github.com/FlorentCf/skarve/actions/runs/52089788624) · [Measured build and worker](../data/rc/public/methods/receipt.json)

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.14 | — | 1.491 [1.477, 1.500] | 71.0 | 74.1 | 14.79 | ok |
| skarve-skv (P) | 47.69 | 0.670 [0.667, 0.677] | — | 47.6 | 57.4 | 14.78 | ok |
| exact-feature | 295.67 | 4.179 [4.125, 4.265] | 6.232 [6.138, 6.331] | 295.6 | 123.2 | 84.32 | ok |
| exact-raster | 228.72 | 3.214 [3.202, 3.251] | 4.802 [4.781, 4.845] | 228.7 | 147.3 | 84.38 | ok |
| gdal-feature | 57.99 | 0.815 [0.811, 0.828] | 1.216 [1.212, 1.225] | 57.9 | 119.2 | 80.23 | ok |
| gdal-raster | 112.89 | 1.581 [1.555, 1.597] | 2.365 [2.329, 2.387] | 112.9 | 186.9 | 80.17 | ok |
| terrio | 130.22 | 1.830 [1.787, 1.842] | 2.726 [2.659, 2.746] | 130.1 | 141.4 | 29.35 | ok |
| numpy-direct | 155.87 | 2.197 [2.174, 2.220] | 3.281 [3.242, 3.302] | 155.9 | 369.3 | 221.63 | ok |
| numpy-integral (P) | 42.40 | 0.596 [0.590, 0.604] | 0.889 [0.883, 0.894] | 42.3 | 256.5 | 221.46 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 142.38 | 2.21 | skarve | 7 | 7 | 160.48 |
| skarve-skv | 142.38 | 2.21 | gdal-feature | 14 | 13 | 0.89 |
| numpy-integral | 139.66 | 40.12 | skarve | 5 | 5 | 232.35 |
| numpy-integral | 139.66 | 40.12 | gdal-feature | 9 | 9 | 72.75 |
| numpy-integral | 139.66 | 40.12 | numpy-direct | 2 | 1 | 1,376.06 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.64 | — | 1.487 [1.447, 1.535] | 127.8 | 87.7 | 14.88 | ok |
| skarve-skv (P) | 25.67 | 0.673 [0.651, 0.691] | — | 81.3 | 63.4 | 14.88 | ok |
| exact-feature | 332.02 | 8.608 [8.353, 8.936] | 12.928 [12.819, 13.009] | 336.4 | 134.7 | 84.31 | ok |
| exact-raster | 212.82 | 5.547 [5.321, 5.745] | 8.241 [8.140, 8.373] | 246.6 | 147.4 | 84.39 | ok |
| gdal-feature | 102.22 | 2.640 [2.582, 2.736] | 3.950 [3.817, 4.096] | 106.7 | 127.0 | 80.07 | ok |
| gdal-raster | 75.72 | 1.967 [1.880, 2.026] | 2.939 [2.886, 2.966] | 166.1 | 167.7 | 80.38 | ok |
| terrio | 66.82 | 1.717 [1.670, 1.778] | 2.584 [2.520, 2.617] | 200.4 | 159.0 | 29.21 | ok |
| numpy-direct | 130.57 | 3.384 [3.280, 3.496] | 5.058 [4.959, 5.106] | 207.2 | 350.5 | 221.17 | ok |
| numpy-integral (P) | 42.12 | 1.092 [1.052, 1.123] | 1.647 [1.610, 1.650] | 42.1 | 256.5 | 221.41 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 80.82 | 2.21 | skarve | 7 | 7 | 85.26 |
| skarve-skv | 80.82 | 2.21 | terrio | 2 | 3 | 445.47 |
| numpy-integral | 136.17 | 40.12 | skarve | no finite | none | -179.88 |
| numpy-integral | 136.17 | 40.12 | terrio | 6 | 6 | 180.33 |
| numpy-integral | 136.17 | 40.12 | numpy-direct | 2 | 2 | 1,010.80 |

## Sparse coverage libraries · [sparse](../data/rc/public/coverage/measured/sparse)

Intel(R) Xeon(R) 6975P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52092389980](https://github.com/FlorentCf/skarve/actions/runs/52092389980) · [Measured build and worker](../data/rc/public/coverage/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.41 | — | 10.712 [10.156, 11.326] | 20.4 | 62.8 | 14.85 | ok |
| skarve-skv (P) | 1.92 | 0.093 [0.088, 0.098] | — | 1.9 | 51.0 | 14.77 | ok |
| exact-feature | 12.76 | 0.625 [0.611, 0.642] | 6.672 [6.266, 6.975] | 12.7 | 97.6 | 84.05 | ok |
| exact-raster | 52.60 | 2.508 [2.121, 2.614] | 24.941 [21.663, 28.638] | 52.6 | 133.9 | 84.28 | ok |
| gdal-feature | 12.82 | 0.630 [0.620, 0.635] | 6.715 [6.355, 7.087] | 12.8 | 97.4 | 80.34 | ok |
| gdal-raster | 74.00 | 3.563 [3.528, 3.669] | 38.270 [35.832, 40.404] | 73.9 | 170.3 | 80.29 | ok |
| terrio | 10.00 | 0.489 [0.468, 0.504] | 5.148 [4.902, 5.479] | 10.0 | 80.0 | 29.23 | ok |
| controlledburn-rs | 13.03 | 0.642 [0.633, 0.653] | 6.998 [6.506, 7.224] | 13.0 | 264.1 | 232.10 | ok |
| burnscars | 12.96 | 0.639 [0.620, 0.650] | 6.824 [6.455, 7.250] | 12.9 | 263.8 | 231.82 | ok |
| exactcover | 13.37 | 0.659 [0.639, 0.670] | 6.897 [6.663, 7.275] | 13.4 | 263.9 | 231.99 | ok |
| controlledburn | 18.13 | 0.881 [0.863, 0.910] | 9.459 [8.846, 9.979] | 18.0 | 248.8 | — | ok |
| gridburn | 18.09 | 0.890 [0.854, 0.899] | 9.308 [9.010, 10.117] | 18.0 | 250.0 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 324.23 | 8.50 | skarve | 18 | none | -81.72 |
| skarve-skv | 324.23 | 8.50 | terrio | 41 | none | -218.12 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.74 | — | 9.789 [9.267, 10.336] | 20.8 | 56.4 | 14.77 | ok |
| skarve-skv (P) | 2.14 | 0.102 [0.097, 0.108] | — | 2.4 | 50.8 | 14.87 | ok |
| exact-feature | 12.79 | 0.616 [0.604, 0.633] | 5.960 [5.705, 6.541] | 12.8 | 97.8 | 84.44 | ok |
| exact-raster | 20.04 | 0.980 [0.938, 1.005] | 9.556 [9.002, 10.163] | 61.9 | 142.1 | 84.26 | ok |
| gdal-feature | 12.82 | 0.615 [0.606, 0.631] | 5.978 [5.781, 6.523] | 12.8 | 97.5 | 80.38 | ok |
| gdal-raster | 49.39 | 2.382 [2.308, 2.473] | 23.084 [22.220, 25.562] | 139.7 | 178.1 | 80.23 | ok |
| terrio | 10.39 | 0.501 [0.492, 0.510] | 4.889 [4.593, 5.270] | 11.1 | 80.2 | 29.34 | ok |
| controlledburn-rs | 13.04 | 0.631 [0.615, 0.652] | 6.172 [5.819, 6.642] | 13.0 | 263.9 | 232.04 | ok |
| burnscars | 13.15 | 0.634 [0.618, 0.660] | 6.112 [6.008, 6.820] | 13.1 | 263.9 | 232.00 | ok |
| exactcover | 12.94 | 0.635 [0.614, 0.643] | 6.184 [5.760, 6.542] | 12.9 | 263.9 | 231.82 | ok |
| controlledburn | 18.00 | 0.877 [0.862, 0.891] | 8.655 [8.124, 9.205] | 18.0 | 248.6 | — | ok |
| gridburn | 17.97 | 0.865 [0.853, 0.899] | 8.492 [8.107, 9.291] | 18.0 | 250.2 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 191.96 | 8.50 | skarve | 11 | 11 | 50.78 |
| skarve-skv | 191.96 | 8.50 | terrio | 24 | none | -82.81 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 65.16 | — | 14.208 [13.744, 14.549] | 65.1 | 67.7 | 14.88 | ok |
| skarve-skv (P) | 4.58 | 0.070 [0.069, 0.073] | — | 4.5 | 51.5 | 14.87 | ok |
| exact-feature | 44.43 | 0.683 [0.676, 0.709] | 9.760 [9.570, 10.115] | 44.4 | 115.4 | 84.50 | ok |
| exact-raster | 57.20 | 0.882 [0.788, 0.909] | 11.807 [11.278, 12.664] | 57.2 | 139.8 | 84.32 | ok |
| gdal-feature | 44.72 | 0.684 [0.672, 0.691] | 9.725 [9.490, 9.941] | 44.7 | 114.8 | 80.31 | ok |
| gdal-raster | 77.81 | 1.194 [1.187, 1.220] | 17.117 [16.691, 17.368] | 77.8 | 172.4 | 80.46 | ok |
| terrio | 33.13 | 0.511 [0.492, 0.527] | 7.227 [7.025, 7.588] | 33.1 | 97.8 | 29.33 | ok |
| controlledburn-rs | 41.54 | 0.636 [0.632, 0.641] | 8.985 [8.744, 9.351] | 41.5 | 280.2 | 231.91 | ok |
| burnscars | 42.02 | 0.648 [0.637, 0.660] | 9.137 [8.941, 9.500] | 42.0 | 280.1 | 232.03 | ok |
| exactcover | 42.32 | 0.649 [0.641, 0.669] | 9.336 [8.846, 9.507] | 42.2 | 282.6 | 231.97 | ok |
| controlledburn | 47.58 | 0.733 [0.688, 0.877] | 10.522 [9.571, 12.859] | 47.0 | 316.7 | — | ok |
| gridburn | 52.90 | 0.810 [0.753, 0.872] | 11.504 [10.789, 12.472] | 53.0 | 314.2 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 324.23 | 8.50 | skarve | 6 | 6 | 461.62 |
| skarve-skv | 324.23 | 8.50 | terrio | 12 | 12 | 49.47 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.61 | — | 13.853 [13.363, 14.292] | 67.8 | 67.4 | 14.77 | ok |
| skarve-skv (P) | 4.86 | 0.072 [0.070, 0.075] | — | 5.1 | 51.0 | 14.88 | ok |
| exact-feature | 26.75 | 0.397 [0.387, 0.411] | 5.559 [5.286, 5.691] | 52.0 | 127.4 | 84.32 | ok |
| exact-raster | 27.20 | 0.405 [0.392, 0.420] | 5.603 [5.350, 5.804] | 69.2 | 148.8 | 84.43 | ok |
| gdal-feature | 26.26 | 0.391 [0.385, 0.403] | 5.441 [5.286, 5.748] | 52.0 | 135.4 | 80.42 | ok |
| gdal-raster | 55.09 | 0.817 [0.811, 0.857] | 11.313 [11.135, 12.292] | 146.8 | 180.1 | 80.25 | ok |
| terrio | 24.08 | 0.359 [0.354, 0.432] | 5.041 [4.899, 5.835] | 33.9 | 109.8 | 29.34 | ok |
| controlledburn-rs | 24.41 | 0.360 [0.350, 0.367] | 4.968 [4.868, 5.140] | 49.6 | 294.5 | 231.89 | ok |
| burnscars | 23.70 | 0.353 [0.340, 0.359] | 4.864 [4.663, 5.008] | 49.2 | 292.3 | 232.01 | ok |
| exactcover | 26.33 | 0.389 [0.374, 0.396] | 5.394 [5.133, 5.565] | 50.7 | 300.0 | 232.04 | ok |
| controlledburn | 32.72 | 0.478 [0.444, 0.562] | 6.836 [6.010, 7.780] | 59.0 | 325.8 | — | ok |
| gridburn | 37.30 | 0.548 [0.525, 0.611] | 7.813 [7.179, 8.470] | 63.0 | 329.8 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 191.96 | 8.50 | skarve | 4 | 4 | 623.07 |
| skarve-skv | 191.96 | 8.50 | burnscars | 11 | 11 | 53.74 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 70.57 | — | 6.233 [6.053, 6.315] | 70.6 | 69.7 | 14.87 | ok |
| skarve-skv (P) | 11.37 | 0.160 [0.158, 0.165] | — | 11.3 | 53.1 | 14.88 | ok |
| exact-feature | 53.41 | 0.756 [0.749, 0.764] | 4.704 [4.593, 4.816] | 53.3 | 106.9 | 84.37 | ok |
| exact-raster | 65.13 | 0.918 [0.814, 0.950] | 5.785 [5.082, 5.846] | 65.0 | 135.9 | 84.22 | ok |
| gdal-feature | 49.49 | 0.695 [0.679, 0.736] | 4.372 [4.223, 4.497] | 49.4 | 110.1 | 80.33 | ok |
| gdal-raster | 86.67 | 1.232 [1.204, 1.252] | 7.586 [7.520, 7.746] | 86.7 | 170.8 | 80.14 | ok |
| terrio | 53.83 | 0.768 [0.754, 0.777] | 4.777 [4.709, 4.862] | 53.8 | 96.4 | 29.21 | ok |
| controlledburn-rs | 48.02 | 0.687 [0.668, 0.702] | 4.285 [4.161, 4.384] | 47.6 | 286.4 | 231.81 | ok |
| burnscars | 48.94 | 0.691 [0.676, 0.706] | 4.321 [4.198, 4.411] | 48.9 | 287.6 | 231.99 | ok |
| exactcover | 47.17 | 0.673 [0.654, 0.681] | 4.142 [4.096, 4.209] | 47.0 | 287.8 | 231.85 | ok |
| controlledburn | 62.41 | 0.893 [0.835, 0.906] | 5.453 [5.287, 5.700] | 62.0 | 317.8 | — | ok |
| gridburn | 68.29 | 0.963 [0.922, 1.031] | 5.982 [5.742, 6.440] | 69.0 | 321.1 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 324.23 | 8.50 | skarve | 6 | 6 | 445.64 |
| skarve-skv | 324.23 | 8.50 | exactcover | 10 | 10 | 140.92 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.67 | — | 6.494 [6.434, 6.579] | 73.0 | 69.0 | 14.88 | ok |
| skarve-skv (P) | 11.15 | 0.154 [0.152, 0.155] | — | 12.5 | 54.0 | 14.84 | ok |
| exact-feature | 53.06 | 0.732 [0.727, 0.737] | 4.759 [4.685, 4.813] | 53.1 | 110.2 | 84.34 | ok |
| exact-raster | 34.36 | 0.472 [0.470, 0.490] | 3.082 [3.021, 3.191] | 75.8 | 143.5 | 84.37 | ok |
| gdal-feature | 49.26 | 0.678 [0.671, 0.701] | 4.433 [4.382, 4.550] | 49.0 | 120.1 | 80.24 | ok |
| gdal-raster | 60.84 | 0.836 [0.831, 0.865] | 5.474 [5.357, 5.578] | 152.0 | 179.0 | 80.19 | ok |
| terrio | 42.47 | 0.581 [0.545, 0.609] | 3.750 [3.513, 3.957] | 64.4 | 113.3 | 29.33 | ok |
| controlledburn-rs | 29.23 | 0.405 [0.399, 0.409] | 2.631 [2.583, 2.689] | 54.9 | 297.3 | 232.03 | ok |
| burnscars | 28.02 | 0.385 [0.378, 0.392] | 2.501 [2.456, 2.547] | 57.2 | 301.1 | 231.97 | ok |
| exactcover | 27.28 | 0.376 [0.365, 0.383] | 2.448 [2.343, 2.509] | 55.2 | 305.1 | 231.87 | ok |
| controlledburn | 46.81 | 0.654 [0.616, 0.705] | 4.242 [3.894, 4.650] | 73.0 | 329.4 | — | ok |
| gridburn | 49.72 | 0.684 [0.650, 0.742] | 4.460 [4.297, 4.816] | 75.0 | 327.6 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 191.96 | 8.50 | skarve | 4 | 4 | 606.11 |
| skarve-skv | 191.96 | 8.50 | exactcover | 12 | 12 | 16.84 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 92.41 | — | 2.785 [2.759, 2.788] | 92.4 | 75.6 | 14.75 | ok |
| skarve-skv (P) | 33.27 | 0.359 [0.359, 0.362] | — | 33.2 | 55.7 | 14.76 | ok |
| exact-feature | 108.54 | 1.175 [1.156, 1.207] | 3.255 [3.218, 3.341] | 108.4 | 119.9 | 84.52 | ok |
| exact-raster | 98.12 | 1.060 [1.055, 1.073] | 2.948 [2.943, 2.960] | 98.0 | 137.1 | 84.38 | ok |
| gdal-feature | 96.25 | 1.042 [1.034, 1.046] | 2.892 [2.870, 2.906] | 96.0 | 119.7 | 80.18 | ok |
| gdal-raster | 117.37 | 1.270 [1.261, 1.277] | 3.527 [3.504, 3.547] | 117.2 | 172.1 | 80.27 | ok |
| terrio | 71.75 | 0.777 [0.760, 0.789] | 2.158 [2.111, 2.194] | 71.7 | 128.0 | 29.24 | ok |
| controlledburn-rs | 89.36 | 0.966 [0.957, 0.970] | 2.684 [2.662, 2.701] | 89.3 | 367.5 | 231.83 | ok |
| burnscars | 90.72 | 0.990 [0.966, 0.995] | 2.737 [2.691, 2.764] | 90.6 | 367.6 | 231.81 | ok |
| exactcover | 88.79 | 0.958 [0.947, 0.966] | 2.666 [2.612, 2.692] | 88.4 | 367.5 | 231.65 | ok |
| controlledburn | 235.23 | 2.546 [2.441, 2.687] | 7.033 [6.834, 7.482] | 235.0 | 509.1 | — | ok |
| gridburn | 249.80 | 2.694 [2.626, 2.976] | 7.502 [7.327, 8.251] | 250.0 | 500.4 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 324.23 | 8.50 | skarve | 6 | 6 | 444.03 |
| skarve-skv | 324.23 | 8.50 | terrio | 9 | 9 | 175.36 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 58.48 | — | 2.347 [2.291, 2.515] | 166.7 | 97.0 | 14.88 | ok |
| skarve-skv (P) | 25.09 | 0.426 [0.398, 0.436] | — | 40.0 | 59.3 | 14.88 | ok |
| exact-feature | 108.76 | 1.873 [1.684, 1.900] | 4.317 [4.246, 4.390] | 108.9 | 126.2 | 84.34 | ok |
| exact-raster | 74.95 | 1.279 [1.177, 1.301] | 2.965 [2.958, 3.008] | 117.2 | 144.1 | 84.20 | ok |
| gdal-feature | 96.92 | 1.644 [1.511, 1.683] | 3.849 [3.809, 3.907] | 95.5 | 123.9 | 80.38 | ok |
| gdal-raster | 91.22 | 1.560 [1.411, 1.587] | 3.636 [3.577, 3.676] | 183.9 | 180.2 | 80.34 | ok |
| terrio | 41.40 | 0.705 [0.631, 0.732] | 1.662 [1.505, 1.689] | 99.5 | 128.6 | 29.21 | ok |
| controlledburn-rs | 50.01 | 0.842 [0.786, 0.864] | 1.984 [1.966, 2.003] | 105.7 | 380.3 | 231.91 | ok |
| burnscars | 49.67 | 0.842 [0.809, 0.857] | 1.976 [1.947, 2.003] | 108.1 | 376.7 | 232.02 | ok |
| exactcover | 48.56 | 0.828 [0.758, 0.835] | 1.925 [1.902, 1.957] | 104.2 | 375.0 | 232.07 | ok |
| controlledburn | 216.18 | 3.668 [3.440, 4.052] | 8.610 [8.183, 9.286] | 260.0 | 544.1 | — | ok |
| gridburn | 244.09 | 4.079 [3.841, 4.264] | 9.642 [9.072, 10.277] | 286.0 | 524.0 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 191.96 | 8.50 | skarve | 6 | 6 | 261.89 |
| skarve-skv | 191.96 | 8.50 | terrio | 12 | 13 | 10.69 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.05 | — | 0.961 [0.943, 0.985] | 41.0 | 56.2 | 14.88 | ok |
| skarve-skv (P) | 42.78 | 1.040 [1.016, 1.060] | — | 42.8 | 56.8 | 14.77 | ok |
| exact-feature | 47.12 | 1.147 [1.140, 1.163] | 1.103 [1.100, 1.111] | 47.0 | 95.1 | 84.25 | ok |
| exact-raster | 40.67 | 0.992 [0.982, 0.999] | 0.954 [0.943, 0.963] | 40.6 | 98.0 | 84.21 | ok |
| gdal-feature | 27.49 | 0.671 [0.661, 0.681] | 0.645 [0.637, 0.650] | 27.5 | 93.9 | 80.50 | ok |
| gdal-raster | 27.79 | 0.682 [0.668, 0.687] | 0.654 [0.642, 0.658] | 27.8 | 96.3 | 80.29 | ok |
| terrio | 83.64 | 2.034 [2.019, 2.061] | 1.957 [1.951, 1.978] | 83.6 | 85.7 | 29.34 | ok |
| controlledburn-rs | 19.61 | 0.479 [0.470, 0.484] | 0.463 [0.451, 0.466] | 19.6 | 272.5 | 231.77 | ok |
| burnscars | 19.73 | 0.482 [0.476, 0.490] | 0.462 [0.457, 0.475] | 19.7 | 272.9 | 231.80 | ok |
| exactcover | 21.81 | 0.533 [0.512, 0.552] | 0.505 [0.493, 0.529] | 21.8 | 272.8 | 231.81 | ok |
| controlledburn | 29.60 | 0.718 [0.707, 0.768] | 0.702 [0.679, 0.727] | 29.0 | 259.5 | — | ok |
| gridburn | 42.49 | 1.045 [1.015, 1.066] | 1.006 [0.979, 1.018] | 42.0 | 260.4 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.05 | 0.12 | skarve | no finite | none | -27.22 |
| skarve-skv | 6.05 | 0.12 | controlledburn-rs | no finite | none | -305.16 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.00 | — | 1.010 [0.969, 1.045] | 52.3 | 60.2 | 14.75 | ok |
| skarve-skv (P) | 23.85 | 0.990 [0.957, 1.032] | — | 50.5 | 61.0 | 14.77 | ok |
| exact-feature | 46.81 | 1.971 [1.741, 1.994] | 1.959 [1.728, 2.036] | 46.8 | 95.3 | 84.29 | ok |
| exact-raster | 40.57 | 1.688 [1.501, 1.740] | 1.695 [1.495, 1.755] | 40.6 | 98.3 | 84.38 | ok |
| gdal-feature | 27.30 | 1.140 [1.016, 1.164] | 1.141 [1.010, 1.182] | 27.3 | 93.5 | 80.16 | ok |
| gdal-raster | 27.84 | 1.159 [1.032, 1.182] | 1.175 [1.028, 1.211] | 27.8 | 96.3 | 80.14 | ok |
| terrio | 36.21 | 1.478 [1.339, 1.544] | 1.497 [1.352, 1.557] | 124.9 | 89.4 | 29.23 | ok |
| controlledburn-rs | 16.82 | 0.693 [0.578, 0.729] | 0.679 [0.619, 0.725] | 22.6 | 275.1 | 231.84 | ok |
| burnscars | 17.12 | 0.698 [0.636, 0.735] | 0.713 [0.647, 0.738] | 25.1 | 273.7 | 231.82 | ok |
| exactcover | 16.38 | 0.685 [0.606, 0.702] | 0.690 [0.613, 0.713] | 25.9 | 273.7 | 232.04 | ok |
| controlledburn | 29.34 | 1.248 [1.074, 1.272] | 1.242 [1.090, 1.295] | 29.0 | 259.5 | — | ok |
| gridburn | 42.34 | 1.765 [1.587, 1.821] | 1.812 [1.591, 1.844] | 42.0 | 260.4 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.58 | 0.12 | skarve | 38 | none | -2.09 |
| skarve-skv | 5.58 | 0.12 | exactcover | no finite | none | -112.95 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 97.52 | — | 2.192 [2.173, 2.207] | 97.5 | 76.8 | 14.78 | ok |
| skarve-skv (P) | 44.45 | 0.456 [0.453, 0.460] | — | 44.4 | 55.0 | 14.87 | ok |
| exact-feature | 270.23 | 2.767 [2.747, 2.798] | 6.081 [6.066, 6.092] | 270.1 | 122.1 | 84.25 | ok |
| exact-raster | 236.34 | 2.424 [2.338, 2.436] | 5.317 [5.124, 5.342] | 236.3 | 141.5 | 84.37 | ok |
| gdal-feature | 172.56 | 1.767 [1.758, 1.777] | 3.873 [3.862, 3.899] | 172.5 | 120.0 | 80.31 | ok |
| gdal-raster | 195.71 | 2.011 [1.990, 2.018] | 4.402 [4.383, 4.422] | 195.6 | 173.0 | 80.25 | ok |
| terrio | 86.99 | 0.893 [0.881, 0.910] | 1.958 [1.937, 1.983] | 86.9 | 143.4 | 29.34 | ok |
| controlledburn-rs | 107.92 | 1.107 [1.093, 1.115] | 2.427 [2.388, 2.450] | 107.9 | 364.0 | 232.05 | ok |
| burnscars | 114.03 | 1.172 [1.148, 1.176] | 2.549 [2.531, 2.576] | 113.9 | 363.7 | 231.81 | ok |
| exactcover | 93.84 | 0.957 [0.952, 0.968] | 2.110 [2.073, 2.126] | 93.7 | 363.5 | 231.61 | ok |
| controlledburn | 350.01 | 3.585 [3.566, 3.634] | 7.866 [7.808, 7.945] | 350.0 | 448.5 | — | ok |
| gridburn | 394.06 | 4.042 [3.949, 4.084] | 8.852 [8.718, 8.941] | 394.0 | 447.9 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 324.23 | 8.50 | skarve | 7 | 7 | 365.22 |
| skarve-skv | 324.23 | 8.50 | terrio | 8 | 8 | 231.93 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 110.96 | — | 5.590 [5.407, 5.814] | 400.4 | 115.5 | 14.88 | ok |
| skarve-skv (P) | 19.92 | 0.179 [0.172, 0.185] | — | 61.8 | 61.7 | 14.88 | ok |
| exact-feature | 285.43 | 2.571 [2.521, 2.612] | 14.262 [13.898, 14.778] | 279.3 | 145.9 | 84.22 | ok |
| exact-raster | 205.56 | 1.850 [1.837, 1.886] | 10.269 [10.061, 10.700] | 247.7 | 163.3 | 84.36 | ok |
| gdal-feature | 187.84 | 1.698 [1.677, 1.724] | 9.395 [9.251, 9.825] | 182.3 | 137.9 | 80.29 | ok |
| gdal-raster | 175.80 | 1.586 [1.569, 1.602] | 8.805 [8.571, 9.040] | 270.8 | 180.6 | 80.30 | ok |
| terrio | 44.98 | 0.405 [0.399, 0.449] | 2.259 [2.213, 2.444] | 114.1 | 152.8 | 29.34 | ok |
| controlledburn-rs | 75.01 | 0.673 [0.670, 0.683] | 3.771 [3.649, 3.843] | 184.5 | 377.3 | 231.75 | ok |
| burnscars | 73.47 | 0.663 [0.652, 0.671] | 3.688 [3.596, 3.801] | 194.1 | 372.5 | 232.01 | ok |
| exactcover | 66.71 | 0.600 [0.589, 0.612] | 3.352 [3.217, 3.453] | 167.9 | 372.0 | 231.95 | ok |
| controlledburn | 335.01 | 3.018 [2.921, 3.067] | 16.581 [16.190, 17.638] | 379.0 | 463.3 | — | ok |
| gridburn | 370.83 | 3.331 [3.258, 3.394] | 18.576 [17.725, 19.303] | 414.0 | 469.7 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 191.96 | 8.50 | skarve | 3 | 3 | 1,001.46 |
| skarve-skv | 191.96 | 8.50 | terrio | 8 | 7 | 148.14 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.13 | — | 1.468 [1.434, 1.473] | 53.0 | 74.8 | 14.88 | ok |
| skarve-skv (P) | 36.47 | 0.681 [0.679, 0.698] | — | 36.4 | 57.0 | 14.80 | ok |
| exact-feature | 225.60 | 4.243 [4.179, 4.301] | 6.173 [6.140, 6.275] | 225.6 | 123.2 | 84.42 | ok |
| exact-raster | 171.02 | 3.215 [3.179, 3.254] | 4.681 [4.616, 4.768] | 171.0 | 147.3 | 84.39 | ok |
| gdal-feature | 44.19 | 0.834 [0.824, 0.841] | 1.219 [1.201, 1.227] | 44.1 | 119.2 | 80.25 | ok |
| gdal-raster | 86.02 | 1.621 [1.606, 1.641] | 2.367 [2.346, 2.379] | 85.9 | 186.8 | 80.18 | ok |
| terrio | 101.04 | 1.900 [1.870, 1.934] | 2.778 [2.733, 2.807] | 100.9 | 141.6 | 29.34 | ok |
| controlledburn-rs | 107.99 | 2.032 [2.021, 2.064] | 2.981 [2.940, 3.003] | 107.9 | 382.5 | 231.78 | ok |
| burnscars | 126.52 | 2.377 [2.361, 2.403] | 3.473 [3.404, 3.509] | 126.5 | 381.8 | 231.95 | ok |
| exactcover | 86.46 | 1.630 [1.597, 1.651] | 2.375 [2.345, 2.406] | 86.5 | 382.0 | 231.95 | ok |
| controlledburn | 401.48 | 7.577 [5.425, 7.753] | 10.979 [7.907, 11.383] | 402.0 | 498.2 | — | ok |
| gridburn | 315.41 | 5.913 [3.802, 6.022] | 8.625 [5.575, 8.842] | 315.0 | 497.7 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 109.74 | 2.21 | skarve | 7 | 7 | 107.67 |
| skarve-skv | 109.74 | 2.21 | gdal-feature | 15 | none | -0.37 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.61 | — | 1.503 [1.473, 1.537] | 95.1 | 89.5 | 14.88 | ok |
| skarve-skv (P) | 19.02 | 0.665 [0.651, 0.679] | — | 59.1 | 64.0 | 14.87 | ok |
| exact-feature | 241.64 | 8.428 [8.241, 8.652] | 12.638 [12.338, 12.761] | 243.3 | 138.8 | 84.09 | ok |
| exact-raster | 161.00 | 5.624 [5.493, 5.810] | 8.465 [8.278, 8.577] | 186.8 | 147.4 | 84.22 | ok |
| gdal-feature | 74.79 | 2.630 [2.546, 2.677] | 3.895 [3.838, 4.023] | 81.3 | 127.3 | 80.32 | ok |
| gdal-raster | 62.97 | 2.202 [2.161, 2.256] | 3.319 [3.266, 3.359] | 133.0 | 167.4 | 80.25 | ok |
| terrio | 49.17 | 1.746 [1.681, 1.807] | 2.617 [2.527, 2.685] | 146.0 | 165.6 | 29.24 | ok |
| controlledburn-rs | 73.38 | 2.555 [2.514, 2.632] | 3.844 [3.762, 3.928] | 156.3 | 402.5 | 231.98 | ok |
| burnscars | 73.65 | 2.605 [2.505, 2.738] | 3.875 [3.825, 4.178] | 179.2 | 395.3 | 231.91 | ok |
| exactcover | 56.24 | 1.978 [1.910, 2.026] | 2.974 [2.865, 3.035] | 112.4 | 390.7 | 232.03 | ok |
| controlledburn | 411.53 | 14.320 [10.341, 14.925] | 21.624 [15.475, 22.044] | 439.0 | 518.7 | — | ok |
| gridburn | 299.39 | 10.525 [6.424, 10.969] | 15.743 [9.726, 16.464] | 327.0 | 522.6 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 62.08 | 2.21 | skarve | 7 | 7 | 61.79 |
| skarve-skv | 62.08 | 2.21 | terrio | 3 | 2 | 335.75 |

## Reusable geometry weights · [operators](../data/rc/public/operators/measured/operators)

Intel(R) Xeon(R) 6973P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52092395055](https://github.com/FlorentCf/skarve/actions/runs/52092395055) · [Measured build and worker](../data/rc/public/operators/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.16 | — | 8.941 [8.420, 9.692] | 21.4 | 56.3 | 14.86 | ok |
| skarve-skv (P) | 2.46 | 0.112 [0.103, 0.119] | — | 2.7 | 50.6 | 14.86 | ok |
| exact-feature | 13.07 | 0.612 [0.607, 0.631] | 5.464 [5.268, 5.826] | 13.1 | 97.6 | 84.30 | ok |
| exact-raster | 20.69 | 0.982 [0.970, 1.004] | 8.813 [8.309, 9.495] | 63.2 | 142.5 | 84.44 | ok |
| gdal-feature | 13.10 | 0.621 [0.613, 0.632] | 5.551 [5.255, 5.887] | 13.1 | 97.3 | 80.28 | ok |
| gdal-raster | 48.71 | 2.321 [2.284, 2.355] | 20.430 [19.534, 22.529] | 139.7 | 178.2 | 80.39 | ok |
| terrio | 11.46 | 0.535 [0.525, 0.549] | 4.695 [4.572, 5.046] | 12.4 | 80.2 | 29.33 | ok |
| controlledburn-rs | 13.81 | 0.647 [0.628, 0.658] | 5.802 [5.478, 6.091] | 13.8 | 264.0 | 232.09 | ok |
| burnscars | 13.74 | 0.642 [0.626, 0.668] | 5.835 [5.502, 6.011] | 13.7 | 263.9 | 231.92 | ok |
| exactcover | 13.76 | 0.643 [0.626, 0.660] | 5.702 [5.555, 6.188] | 13.8 | 263.9 | 231.97 | ok |
| geohalo | 18.50 | 0.865 [0.833, 0.885] | 7.715 [7.449, 8.081] | 18.5 | 302.7 | 254.58 | ok |
| extractrs | 14.09 | 0.650 [0.615, 0.682] | 5.789 [5.567, 6.028] | 14.1 | 275.9 | 244.50 | ok |
| pixtract | 20.04 | 0.947 [0.907, 0.956] | 8.373 [8.012, 8.898] | 20.2 | 271.3 | 235.37 | ok |
| burn-parquet | 17.66 | 0.829 [0.801, 0.852] | 7.365 [7.103, 7.854] | 17.9 | 156.1 | 83.52 | ok |
| geohalo-ram (P) | 10.74 | 0.506 [0.492, 0.513] | 4.526 [4.248, 4.855] | 10.7 | 302.9 | 285.38 | ok |
| geohalo-npz (P) | 12.18 | 0.575 [0.556, 0.587] | 5.068 [4.852, 5.450] | 12.2 | 293.1 | 254.48 | ok |
| extractrs-ram (P) | 11.04 | 0.507 [0.489, 0.522] | 4.503 [4.267, 4.899] | 11.0 | 276.1 | 269.24 | ok |
| burn-parquet-index (P) | 12.65 | 0.599 [0.593, 0.609] | 5.343 [5.125, 5.713] | 13.0 | 149.7 | 83.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 222.74 | 8.50 | skarve | 12 | 12 | 31.26 |
| skarve-skv | 222.74 | 8.50 | terrio | 25 | none | -96.31 |
| geohalo-ram | 22.09 | 0.00 | skarve | 3 | 2 | 118.85 |
| geohalo-ram | 22.09 | 0.00 | terrio | 31 | none | -8.72 |
| geohalo-ram | 22.09 | 0.00 | geohalo | 3 | 3 | 78.19 |
| extractrs-ram | 15.51 | 0.00 | skarve | 2 | 2 | 125.22 |
| extractrs-ram | 15.51 | 0.00 | terrio | 38 | none | -2.35 |
| extractrs-ram | 15.51 | 0.00 | extractrs | 6 | 5 | 25.10 |
| geohalo-npz | 24.73 | 0.04 | skarve | 3 | 3 | 96.48 |
| geohalo-npz | 24.73 | 0.04 | terrio | no finite | none | -31.08 |
| geohalo-npz | 24.73 | 0.04 | geohalo | 4 | 4 | 55.83 |
| burn-parquet-index | 30.13 | 0.01 | skarve | 4 | 4 | 84.72 |
| burn-parquet-index | 30.13 | 0.01 | terrio | no finite | none | -42.85 |
| burn-parquet-index | 30.13 | 0.01 | burn-parquet | 7 | 7 | 34.13 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.34 | — | 13.556 [13.297, 13.860] | 67.5 | 67.1 | 14.87 | ok |
| skarve-skv (P) | 4.94 | 0.074 [0.072, 0.075] | — | 5.2 | 50.6 | 14.77 | ok |
| exact-feature | 26.42 | 0.391 [0.389, 0.395] | 5.312 [5.209, 5.468] | 52.2 | 128.0 | 84.16 | ok |
| exact-raster | 28.14 | 0.414 [0.409, 0.422] | 5.659 [5.536, 5.781] | 69.8 | 148.8 | 84.37 | ok |
| gdal-feature | 26.02 | 0.388 [0.379, 0.396] | 5.275 [5.131, 5.445] | 52.2 | 128.9 | 80.38 | ok |
| gdal-raster | 57.33 | 0.849 [0.831, 0.931] | 11.637 [11.213, 12.096] | 151.1 | 180.0 | 80.27 | ok |
| terrio | 25.58 | 0.376 [0.374, 0.409] | 5.237 [5.019, 5.545] | 35.7 | 109.7 | 29.21 | ok |
| controlledburn-rs | 24.77 | 0.368 [0.348, 0.374] | 4.998 [4.843, 5.123] | 50.1 | 291.9 | 231.92 | ok |
| burnscars | 24.46 | 0.363 [0.348, 0.369] | 4.949 [4.769, 5.000] | 50.0 | 294.5 | 231.74 | ok |
| exactcover | 27.15 | 0.405 [0.396, 0.414] | 5.523 [5.408, 5.659] | 52.5 | 296.6 | 232.14 | ok |
| geohalo | 66.82 | 0.989 [0.972, 1.012] | 13.588 [13.165, 13.805] | 92.0 | 376.8 | 254.87 | ok |
| extractrs | 42.61 | 0.634 [0.603, 0.642] | 8.607 [8.164, 8.971] | 68.5 | 319.7 | 244.61 | ok |
| pixtract | 38.77 | 0.575 [0.565, 0.583] | 7.946 [7.621, 8.018] | 65.8 | 329.7 | 233.07 | ok |
| burn-parquet | 53.03 | 0.778 [0.739, 0.795] | 10.411 [10.170, 10.756] | 53.3 | 182.9 | 83.29 | ok |
| geohalo-ram (P) | 19.02 | 0.286 [0.275, 0.292] | 3.889 [3.812, 3.982] | 44.5 | 371.2 | 332.58 | ok |
| geohalo-npz (P) | 26.18 | 0.386 [0.373, 0.403] | 5.298 [5.021, 5.393] | 51.3 | 325.9 | 254.85 | ok |
| extractrs-ram (P) | 21.85 | 0.321 [0.315, 0.331] | 4.433 [4.273, 4.580] | 47.6 | 312.8 | 295.11 | ok |
| burn-parquet-index (P) | 46.46 | 0.690 [0.574, 0.714] | 9.285 [7.692, 9.718] | 46.8 | 179.9 | 83.45 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 222.74 | 8.50 | skarve | 4 | 4 | 596.35 |
| skarve-skv | 222.74 | 8.50 | burnscars | 12 | 12 | 28.39 |
| geohalo-ram | 73.01 | 0.00 | skarve | 2 | 2 | 560.71 |
| geohalo-ram | 73.01 | 0.00 | burnscars | 14 | none | -7.25 |
| geohalo-ram | 73.01 | 0.00 | geohalo | 2 | 2 | 548.17 |
| extractrs-ram | 34.43 | 0.00 | skarve | 1 | 1 | 563.18 |
| extractrs-ram | 34.43 | 0.00 | burnscars | 14 | none | -4.78 |
| extractrs-ram | 34.43 | 0.00 | extractrs | 2 | 2 | 229.76 |
| geohalo-npz | 86.95 | 3.89 | skarve | 3 | 3 | 456.85 |
| geohalo-npz | 86.95 | 3.89 | burnscars | no finite | none | -111.11 |
| geohalo-npz | 86.95 | 3.89 | geohalo | 3 | 3 | 444.31 |
| burn-parquet-index | 33.04 | 0.04 | skarve | 2 | 2 | 271.32 |
| burn-parquet-index | 33.04 | 0.04 | burnscars | no finite | none | -296.64 |
| burn-parquet-index | 33.04 | 0.04 | burn-parquet | 6 | 5 | 63.33 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.44 | — | 6.486 [6.399, 6.534] | 71.7 | 68.6 | 14.87 | ok |
| skarve-skv (P) | 11.11 | 0.154 [0.153, 0.156] | — | 12.3 | 53.6 | 14.75 | ok |
| exact-feature | 52.60 | 0.737 [0.730, 0.754] | 4.783 [4.720, 4.834] | 52.6 | 109.9 | 84.18 | ok |
| exact-raster | 33.77 | 0.472 [0.454, 0.498] | 3.055 [2.968, 3.258] | 75.9 | 143.6 | 84.43 | ok |
| gdal-feature | 52.30 | 0.733 [0.718, 0.753] | 4.739 [4.605, 4.895] | 52.4 | 117.1 | 80.32 | ok |
| gdal-raster | 62.07 | 0.855 [0.846, 0.889] | 5.562 [5.468, 5.749] | 152.2 | 179.0 | 80.11 | ok |
| terrio | 41.49 | 0.574 [0.554, 0.628] | 3.752 [3.571, 4.075] | 65.3 | 115.7 | 29.34 | ok |
| controlledburn-rs | 29.45 | 0.412 [0.397, 0.425] | 2.664 [2.588, 2.748] | 55.9 | 299.9 | 231.85 | ok |
| burnscars | 27.69 | 0.384 [0.374, 0.397] | 2.507 [2.389, 2.576] | 58.3 | 298.3 | 231.89 | ok |
| exactcover | 26.77 | 0.375 [0.368, 0.379] | 2.406 [2.380, 2.467] | 55.8 | 305.3 | 232.01 | ok |
| geohalo | 44.88 | 0.627 [0.609, 0.645] | 4.053 [3.923, 4.195] | 70.4 | 345.8 | 255.02 | ok |
| extractrs | 36.93 | 0.516 [0.506, 0.550] | 3.340 [3.292, 3.504] | 63.8 | 313.4 | 244.54 | ok |
| pixtract | 47.45 | 0.660 [0.649, 0.670] | 4.268 [4.221, 4.319] | 73.7 | 313.0 | 233.21 | ok |
| burn-parquet | 63.73 | 0.874 [0.865, 0.905] | 5.695 [5.573, 5.874] | 64.3 | 208.9 | 83.25 | ok |
| geohalo-ram (P) | 20.13 | 0.277 [0.272, 0.287] | 1.799 [1.761, 1.861] | 45.5 | 342.4 | 297.34 | ok |
| geohalo-npz (P) | 23.15 | 0.323 [0.312, 0.335] | 2.087 [2.026, 2.158] | 49.5 | 326.6 | 254.48 | ok |
| extractrs-ram (P) | 22.29 | 0.308 [0.302, 0.313] | 1.975 [1.933, 2.043] | 48.3 | 312.1 | 272.43 | ok |
| burn-parquet-index (P) | 44.29 | 0.617 [0.589, 0.622] | 4.017 [3.837, 4.037] | 45.0 | 191.2 | 83.38 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 222.74 | 8.50 | skarve | 4 | 4 | 571.19 |
| skarve-skv | 222.74 | 8.50 | exactcover | 15 | none | -18.69 |
| geohalo-ram | 43.95 | 0.00 | skarve | 1 | 2 | 627.00 |
| geohalo-ram | 43.95 | 0.00 | exactcover | 7 | 8 | 37.12 |
| geohalo-ram | 43.95 | 0.00 | geohalo | 2 | 2 | 280.99 |
| extractrs-ram | 28.13 | 0.00 | skarve | 1 | 1 | 620.54 |
| extractrs-ram | 28.13 | 0.00 | exactcover | 7 | 7 | 30.65 |
| extractrs-ram | 28.13 | 0.00 | extractrs | 2 | 2 | 171.99 |
| geohalo-npz | 45.10 | 0.58 | skarve | 1 | 2 | 587.81 |
| geohalo-npz | 45.10 | 0.58 | exactcover | 13 | none | -2.07 |
| geohalo-npz | 45.10 | 0.58 | geohalo | 3 | 2 | 241.80 |
| burn-parquet-index | 45.47 | 0.15 | skarve | 2 | 3 | 306.63 |
| burn-parquet-index | 45.47 | 0.15 | exactcover | no finite | none | -283.26 |
| burn-parquet-index | 45.47 | 0.15 | burn-parquet | 3 | 3 | 195.89 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 60.99 | — | 2.394 [2.252, 2.495] | 170.7 | 94.7 | 14.87 | ok |
| skarve-skv (P) | 25.26 | 0.418 [0.401, 0.444] | — | 39.5 | 59.0 | 14.77 | ok |
| exact-feature | 108.77 | 1.900 [1.730, 2.044] | 4.366 [4.267, 4.536] | 108.9 | 126.9 | 84.29 | ok |
| exact-raster | 74.29 | 1.260 [1.193, 1.312] | 2.946 [2.869, 3.062] | 117.0 | 144.3 | 84.29 | ok |
| gdal-feature | 94.85 | 1.571 [1.508, 1.676] | 3.763 [3.727, 3.850] | 94.8 | 141.2 | 80.27 | ok |
| gdal-raster | 91.69 | 1.555 [1.469, 1.639] | 3.689 [3.609, 3.713] | 183.9 | 179.9 | 80.12 | ok |
| terrio | 40.23 | 0.701 [0.642, 0.769] | 1.623 [1.532, 1.754] | 97.3 | 134.9 | 29.34 | ok |
| controlledburn-rs | 53.96 | 0.885 [0.861, 0.974] | 2.139 [2.127, 2.177] | 110.5 | 382.3 | 232.04 | ok |
| burnscars | 53.53 | 0.895 [0.851, 0.943] | 2.115 [2.104, 2.207] | 112.4 | 376.6 | 232.00 | ok |
| exactcover | 52.83 | 0.887 [0.835, 0.922] | 2.083 [2.054, 2.138] | 109.0 | 377.7 | 232.12 | ok |
| geohalo | 162.55 | 2.744 [2.609, 2.924] | 6.413 [6.303, 6.841] | 206.0 | 475.5 | 254.88 | ok |
| extractrs | 85.42 | 1.428 [1.369, 1.507] | 3.377 [3.342, 3.460] | 134.2 | 395.8 | 244.58 | ok |
| pixtract | 154.63 | 2.651 [2.455, 2.749] | 6.128 [6.086, 6.339] | 194.5 | 439.0 | 233.44 | ok |
| burn-parquet | 110.18 | 1.787 [1.763, 1.905] | 4.367 [4.278, 4.466] | 140.8 | 244.9 | 83.41 | ok |
| geohalo-ram (P) | 44.86 | 0.740 [0.718, 0.773] | 1.751 [1.726, 1.800] | 93.4 | 439.2 | 404.99 | ok |
| geohalo-npz (P) | 52.72 | 0.899 [0.843, 0.944] | 2.112 [2.056, 2.151] | 102.0 | 415.2 | 254.79 | ok |
| extractrs-ram (P) | 46.57 | 0.762 [0.749, 0.820] | 1.842 [1.806, 1.901] | 95.0 | 386.8 | 275.74 | ok |
| burn-parquet-index (P) | 72.89 | 1.213 [1.053, 1.294] | 2.896 [2.514, 3.028] | 74.6 | 226.8 | 83.58 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 222.74 | 8.50 | skarve | 7 | 7 | 226.18 |
| skarve-skv | 222.74 | 8.50 | terrio | 15 | none | -11.30 |
| geohalo-ram | 166.32 | 0.00 | skarve | 11 | 11 | 31.77 |
| geohalo-ram | 166.32 | 0.00 | terrio | no finite | none | -205.71 |
| geohalo-ram | 166.32 | 0.00 | geohalo | 2 | 2 | 1,397.87 |
| extractrs-ram | 51.77 | 0.00 | skarve | 4 | 4 | 114.89 |
| extractrs-ram | 51.77 | 0.00 | terrio | no finite | none | -122.59 |
| extractrs-ram | 51.77 | 0.00 | extractrs | 2 | 2 | 463.26 |
| geohalo-npz | 175.75 | 10.29 | skarve | 22 | none | -89.13 |
| geohalo-npz | 175.75 | 10.29 | terrio | no finite | none | -326.61 |
| geohalo-npz | 175.75 | 10.29 | geohalo | 2 | 2 | 1,276.97 |
| burn-parquet-index | 63.46 | 0.63 | skarve | no finite | none | -210.29 |
| burn-parquet-index | 63.46 | 0.63 | terrio | no finite | none | -447.77 |
| burn-parquet-index | 63.46 | 0.63 | burn-parquet | 2 | 2 | 439.15 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.10 | — | 1.028 [0.871, 1.064] | 50.3 | 61.6 | 14.88 | ok |
| skarve-skv (P) | 22.78 | 0.972 [0.940, 1.148] | — | 48.6 | 60.8 | 14.87 | ok |
| exact-feature | 46.08 | 1.998 [1.939, 2.072] | 2.054 [1.774, 2.148] | 46.1 | 95.4 | 84.47 | ok |
| exact-raster | 39.64 | 1.725 [1.651, 1.761] | 1.758 [1.528, 1.802] | 39.6 | 98.0 | 84.18 | ok |
| gdal-feature | 26.78 | 1.160 [1.115, 1.184] | 1.165 [1.038, 1.195] | 26.8 | 93.8 | 80.45 | ok |
| gdal-raster | 27.17 | 1.182 [1.153, 1.207] | 1.205 [1.058, 1.228] | 27.2 | 96.6 | 80.47 | ok |
| terrio | 35.28 | 1.521 [1.492, 1.581] | 1.560 [1.399, 1.600] | 122.7 | 89.7 | 29.34 | ok |
| controlledburn-rs | 17.45 | 0.777 [0.710, 0.780] | 0.750 [0.684, 0.812] | 23.0 | 274.0 | 232.08 | ok |
| burnscars | 16.25 | 0.705 [0.621, 0.718] | 0.703 [0.619, 0.733] | 24.0 | 273.8 | 231.77 | ok |
| exactcover | 18.21 | 0.795 [0.728, 0.806] | 0.802 [0.697, 0.826] | 27.4 | 273.4 | 232.00 | ok |
| geohalo | 60.31 | 2.643 [2.504, 2.706] | 2.664 [2.349, 2.729] | 60.3 | 310.9 | 254.76 | ok |
| extractrs | 25.15 | 1.096 [1.057, 1.108] | 1.090 [0.983, 1.125] | 25.2 | 303.8 | 244.52 | ok |
| pixtract | 36.86 | 1.578 [1.515, 1.638] | 1.581 [1.445, 1.667] | 37.0 | 300.4 | 233.09 | ok |
| burn-parquet | 26.71 | 1.147 [1.108, 1.180] | 1.153 [1.029, 1.219] | 43.4 | 187.3 | 83.53 | ok |
| geohalo-ram (P) | 1.96 | 0.084 [0.080, 0.089] | 0.085 [0.079, 0.088] | 2.0 | 311.6 | 302.67 | ok |
| geohalo-npz (P) | 4.81 | 0.205 [0.196, 0.222] | 0.201 [0.190, 0.231] | 4.8 | 290.2 | 254.83 | ok |
| extractrs-ram (P) | 2.17 | 0.094 [0.089, 0.097] | 0.095 [0.084, 0.098] | 2.2 | 277.2 | 276.65 | ok |
| burn-parquet-index (P) | 8.50 | 0.364 [0.340, 0.386] | 0.366 [0.336, 0.375] | 9.2 | 164.8 | 83.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.22 | 0.12 | skarve | 20 | none | -6.91 |
| skarve-skv | 6.22 | 0.12 | burnscars | no finite | none | -104.64 |
| geohalo-ram | 83.31 | 0.00 | skarve | 4 | 4 | 198.82 |
| geohalo-ram | 83.31 | 0.00 | burnscars | 6 | 6 | 101.10 |
| geohalo-ram | 83.31 | 0.00 | geohalo | 2 | 2 | 687.81 |
| extractrs-ram | 36.03 | 0.00 | skarve | 2 | 2 | 243.20 |
| extractrs-ram | 36.03 | 0.00 | burnscars | 3 | 3 | 145.48 |
| extractrs-ram | 36.03 | 0.00 | extractrs | 2 | 2 | 262.25 |
| geohalo-npz | 87.46 | 0.47 | skarve | 5 | 5 | 156.36 |
| geohalo-npz | 87.46 | 0.47 | burnscars | 8 | 8 | 58.64 |
| geohalo-npz | 87.46 | 0.47 | geohalo | 2 | 2 | 645.35 |
| burn-parquet-index | 45.57 | 0.14 | skarve | 4 | 4 | 151.89 |
| burn-parquet-index | 45.57 | 0.14 | burnscars | 6 | 6 | 54.16 |
| burn-parquet-index | 45.57 | 0.14 | burn-parquet | 3 | 3 | 192.53 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 106.33 | — | 5.385 [5.133, 5.538] | 386.0 | 111.9 | 14.78 | ok |
| skarve-skv (P) | 19.98 | 0.186 [0.181, 0.195] | — | 61.6 | 61.0 | 14.76 | ok |
| exact-feature | 276.25 | 2.597 [2.584, 2.625] | 14.023 [13.324, 14.495] | 276.6 | 138.0 | 84.24 | ok |
| exact-raster | 197.27 | 1.869 [1.844, 1.907] | 10.099 [9.674, 10.259] | 239.9 | 162.7 | 84.25 | ok |
| gdal-feature | 180.18 | 1.682 [1.670, 1.711] | 9.045 [8.778, 9.353] | 178.1 | 142.4 | 80.30 | ok |
| gdal-raster | 173.51 | 1.624 [1.597, 1.632] | 8.767 [8.350, 9.037] | 266.1 | 180.7 | 80.17 | ok |
| terrio | 47.24 | 0.440 [0.425, 0.455] | 2.365 [2.265, 2.465] | 115.8 | 151.3 | 29.34 | ok |
| controlledburn-rs | 78.45 | 0.743 [0.726, 0.751] | 3.999 [3.722, 4.159] | 185.2 | 377.7 | 231.90 | ok |
| burnscars | 76.25 | 0.716 [0.702, 0.727] | 3.816 [3.687, 4.001] | 196.4 | 374.0 | 231.93 | ok |
| exactcover | 69.77 | 0.655 [0.653, 0.663] | 3.528 [3.344, 3.636] | 169.8 | 372.0 | 231.92 | ok |
| geohalo | 354.60 | 3.308 [3.301, 3.426] | 17.764 [17.405, 18.714] | 431.9 | 474.3 | 254.55 | ok |
| extractrs | 163.59 | 1.536 [1.513, 1.573] | 8.292 [7.861, 8.529] | 247.4 | 390.2 | 244.39 | ok |
| pixtract | 408.71 | 3.837 [3.808, 3.873] | 20.694 [19.827, 21.206] | 446.9 | 515.3 | 233.23 | ok |
| burn-parquet | 189.58 | 1.783 [1.764, 1.830] | 9.489 [9.201, 9.883] | 286.3 | 271.2 | 83.38 | ok |
| geohalo-ram (P) | 58.22 | 0.543 [0.538, 0.573] | 2.966 [2.829, 3.072] | 144.7 | 467.4 | 435.02 | ok |
| geohalo-npz (P) | 73.85 | 0.696 [0.678, 0.709] | 3.760 [3.583, 3.827] | 157.9 | 423.7 | 254.93 | ok |
| extractrs-ram (P) | 64.74 | 0.608 [0.587, 0.621] | 3.266 [3.175, 3.373] | 146.0 | 391.4 | 277.54 | ok |
| burn-parquet-index (P) | 90.13 | 0.845 [0.830, 0.857] | 4.544 [4.330, 4.696] | 95.0 | 222.8 | 83.41 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 222.74 | 8.50 | skarve | 3 | 3 | 911.58 |
| skarve-skv | 222.74 | 8.50 | terrio | 9 | 9 | 136.32 |
| geohalo-ram | 348.01 | 0.00 | skarve | 8 | 8 | 283.58 |
| geohalo-ram | 348.01 | 0.00 | terrio | no finite | none | -491.68 |
| geohalo-ram | 348.01 | 0.00 | geohalo | 2 | 2 | 3,581.91 |
| extractrs-ram | 110.03 | 0.00 | skarve | 3 | 3 | 441.90 |
| extractrs-ram | 110.03 | 0.00 | terrio | no finite | none | -333.36 |
| extractrs-ram | 110.03 | 0.00 | extractrs | 2 | 1 | 1,192.74 |
| geohalo-npz | 373.72 | 14.50 | skarve | 12 | 12 | 51.13 |
| geohalo-npz | 373.72 | 14.50 | terrio | no finite | none | -724.13 |
| geohalo-npz | 373.72 | 14.50 | geohalo | 2 | 2 | 3,349.46 |
| burn-parquet-index | 138.25 | 2.16 | skarve | 9 | 9 | 78.79 |
| burn-parquet-index | 138.25 | 2.16 | terrio | no finite | none | -696.47 |
| burn-parquet-index | 138.25 | 2.16 | burn-parquet | 2 | 2 | 1,199.50 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.82 | — | 1.506 [1.462, 1.551] | 95.0 | 88.4 | 14.87 | ok |
| skarve-skv (P) | 19.04 | 0.664 [0.645, 0.684] | — | 58.2 | 63.4 | 14.77 | ok |
| exact-feature | 243.48 | 8.576 [8.385, 8.868] | 12.805 [12.592, 14.461] | 244.3 | 145.6 | 84.12 | ok |
| exact-raster | 153.41 | 5.403 [5.216, 5.636] | 8.137 [7.955, 8.278] | 179.0 | 147.4 | 84.24 | ok |
| gdal-feature | 87.88 | 3.006 [2.722, 3.193] | 4.510 [4.222, 4.815] | 82.5 | 127.6 | 80.18 | ok |
| gdal-raster | 66.31 | 2.288 [2.188, 2.361] | 3.488 [3.333, 3.646] | 136.7 | 167.5 | 80.19 | ok |
| terrio | 51.43 | 1.806 [1.726, 1.847] | 2.691 [2.663, 2.757] | 147.2 | 161.8 | 29.23 | ok |
| controlledburn-rs | 76.66 | 2.666 [2.561, 2.791] | 4.017 [3.900, 4.169] | 161.5 | 404.4 | 231.75 | ok |
| burnscars | 78.01 | 2.690 [2.567, 2.906] | 4.105 [3.891, 4.376] | 183.3 | 394.3 | 232.05 | ok |
| exactcover | 60.31 | 2.083 [2.002, 2.170] | 3.143 [3.072, 3.260] | 119.2 | 393.0 | 232.17 | ok |
| geohalo | 418.03 | 14.625 [14.341, 15.302] | 21.832 [21.638, 23.221] | 450.0 | 639.5 | 255.00 | ok |
| extractrs | 74.19 | 2.595 [2.496, 2.655] | 3.899 [3.784, 4.024] | 119.2 | 416.5 | 244.68 | ok |
| pixtract | 722.35 | 25.063 [24.169, 25.742] | 37.992 [37.074, 38.860] | 784.2 | 626.6 | 232.77 | ok |
| burn-parquet | 237.73 | 8.283 [7.938, 8.495] | 12.526 [12.285, 12.637] | 385.7 | 257.9 | 83.59 | ok |
| geohalo-ram (P) | 40.60 | 1.388 [1.345, 1.441] | 2.117 [2.070, 2.165] | 72.4 | 599.3 | 599.28 | ok |
| geohalo-npz (P) | 89.72 | 3.067 [2.715, 3.157] | 4.689 [4.039, 4.874] | 133.8 | 466.0 | 254.57 | ok |
| extractrs-ram (P) | 51.87 | 1.813 [1.773, 1.909] | 2.763 [2.662, 2.895] | 95.9 | 417.0 | 284.05 | ok |
| burn-parquet-index (P) | 84.41 | 2.954 [2.889, 3.040] | 4.445 [4.314, 4.579] | 91.9 | 243.5 | 83.21 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 71.04 | 2.21 | skarve | 8 | 8 | 58.67 |
| skarve-skv | 71.04 | 2.21 | terrio | 3 | 3 | 355.71 |
| geohalo-ram | 460.53 | 0.00 | skarve | no finite | none | -609.27 |
| geohalo-ram | 460.53 | 0.00 | terrio | 43 | none | -312.24 |
| geohalo-ram | 460.53 | 0.00 | geohalo | 2 | 2 | 4,556.23 |
| extractrs-ram | 38.78 | 0.00 | skarve | no finite | none | -349.36 |
| extractrs-ram | 38.78 | 0.00 | terrio | no finite | none | -52.32 |
| extractrs-ram | 38.78 | 0.00 | extractrs | 2 | 2 | 250.01 |
| geohalo-npz | 521.70 | 36.52 | skarve | no finite | none | -1,283.62 |
| geohalo-npz | 521.70 | 36.52 | terrio | no finite | none | -986.59 |
| geohalo-npz | 521.70 | 36.52 | geohalo | 2 | 2 | 3,881.88 |
| burn-parquet-index | 181.14 | 0.49 | skarve | no finite | none | -920.98 |
| burn-parquet-index | 181.14 | 0.49 | terrio | no finite | none | -623.94 |
| burn-parquet-index | 181.14 | 0.49 | burn-parquet | 2 | 2 | 1,814.31 |

## Grid and boundary algorithms · [planar](../data/rc/public/geometry/measured/planar)

Intel(R) Xeon(R) 6975P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52090216991](https://github.com/FlorentCf/skarve/actions/runs/52090216991) · [Measured build and worker](../data/rc/public/geometry/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.34 | — | 10.211 [9.987, 10.668] | 20.3 | 63.2 | 14.77 | ok |
| skarve-skv (P) | 2.00 | 0.098 [0.094, 0.100] | — | 2.0 | 51.5 | 14.88 | ok |
| exact-feature | 12.68 | 0.622 [0.614, 0.632] | 6.348 [6.018, 6.741] | 12.6 | 97.6 | 84.17 | ok |
| exact-raster | 53.26 | 2.430 [2.108, 2.662] | 25.869 [21.300, 27.539] | 53.2 | 134.0 | 84.19 | ok |
| gdal-feature | 12.76 | 0.630 [0.621, 0.638] | 6.369 [6.232, 6.843] | 12.7 | 97.5 | 80.33 | ok |
| gdal-raster | 75.23 | 3.663 [3.571, 3.765] | 37.547 [35.410, 38.678] | 75.2 | 170.4 | 80.38 | ok |
| terrio | 10.16 | 0.502 [0.491, 0.507] | 5.083 [4.862, 5.264] | 10.1 | 80.1 | 29.28 | ok |
| controlledburn-rs | 12.93 | 0.637 [0.625, 0.650] | 6.475 [6.275, 6.768] | 12.9 | 264.0 | 231.94 | ok |
| burnscars | 12.92 | 0.637 [0.627, 0.648] | 6.543 [6.340, 6.798] | 12.9 | 263.9 | 232.05 | ok |
| exactcover | 12.98 | 0.639 [0.626, 0.657] | 6.487 [6.188, 6.984] | 13.0 | 263.9 | 231.88 | ok |
| geos-grid | 12.02 | 0.588 [0.582, 0.599] | 5.986 [5.763, 6.401] | 12.0 | 75.4 | 61.95 | ok |
| duck-spatial | 26.78 | 1.305 [1.290, 1.332] | 13.278 [12.748, 13.899] | 26.7 | 335.8 | 221.93 | ok |
| prefix-direct | 13.21 | 0.652 [0.634, 0.659] | 6.603 [6.416, 7.122] | 13.2 | 265.1 | 233.21 | ok |
| prefix-map (P) | 3.23 | 0.157 [0.152, 0.167] | 1.601 [1.537, 1.742] | 3.2 | 247.4 | 232.75 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 18 | none | -87.29 |
| skarve-skv | 328.93 | 8.50 | terrio | 41 | none | -220.95 |
| prefix-map | 101.78 | 32.44 | skarve | 6 | 6 | 123.49 |
| prefix-map | 101.78 | 32.44 | terrio | 15 | none | -10.16 |
| prefix-map | 101.78 | 32.44 | prefix-direct | 11 | 11 | 29.15 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.80 | — | 9.127 [8.136, 9.596] | 20.9 | 56.8 | 14.84 | ok |
| skarve-skv (P) | 2.25 | 0.110 [0.104, 0.123] | — | 2.5 | 51.0 | 14.87 | ok |
| exact-feature | 12.60 | 0.611 [0.602, 0.621] | 5.632 [5.000, 5.736] | 12.6 | 97.7 | 84.26 | ok |
| exact-raster | 20.74 | 0.994 [0.952, 1.027] | 8.971 [7.743, 9.645] | 61.8 | 142.1 | 84.19 | ok |
| gdal-feature | 12.70 | 0.614 [0.604, 0.625] | 5.660 [5.044, 5.723] | 12.7 | 97.5 | 80.36 | ok |
| gdal-raster | 48.08 | 2.296 [2.258, 2.397] | 21.457 [18.468, 22.165] | 138.5 | 178.2 | 80.32 | ok |
| terrio | 10.37 | 0.500 [0.490, 0.506] | 4.553 [4.117, 4.798] | 11.3 | 80.1 | 29.21 | ok |
| controlledburn-rs | 13.04 | 0.625 [0.620, 0.652] | 5.773 [5.069, 6.025] | 13.0 | 263.8 | 231.97 | ok |
| burnscars | 12.93 | 0.627 [0.614, 0.636] | 5.706 [5.112, 5.923] | 12.9 | 263.9 | 232.02 | ok |
| exactcover | 13.00 | 0.628 [0.615, 0.637] | 5.675 [5.182, 5.872] | 13.0 | 264.0 | 231.93 | ok |
| geos-grid | 12.13 | 0.587 [0.581, 0.599] | 5.395 [4.809, 5.517] | 12.7 | 75.3 | 61.51 | ok |
| duck-spatial | 27.26 | 1.323 [1.288, 1.330] | 12.156 [10.823, 12.280] | 30.2 | 341.4 | 221.82 | ok |
| prefix-direct | 13.12 | 0.638 [0.623, 0.648] | 5.810 [5.210, 5.941] | 13.1 | 264.8 | 232.70 | ok |
| prefix-map (P) | 3.27 | 0.156 [0.150, 0.162] | 1.426 [1.319, 1.478] | 3.3 | 247.4 | 232.76 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 11 | 11 | 50.89 |
| skarve-skv | 189.75 | 8.50 | terrio | 24 | none | -83.63 |
| prefix-map | 102.37 | 32.44 | skarve | 6 | 6 | 127.40 |
| prefix-map | 102.37 | 32.44 | terrio | 15 | none | -7.12 |
| prefix-map | 102.37 | 32.44 | prefix-direct | 11 | 11 | 28.55 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 65.04 | — | 14.414 [13.888, 14.574] | 65.0 | 68.0 | 14.87 | ok |
| skarve-skv (P) | 4.56 | 0.069 [0.069, 0.072] | — | 4.5 | 51.8 | 14.77 | ok |
| exact-feature | 44.32 | 0.689 [0.663, 0.702] | 9.914 [9.343, 10.227] | 44.3 | 115.3 | 84.43 | ok |
| exact-raster | 57.45 | 0.885 [0.785, 0.915] | 12.304 [11.243, 13.008] | 57.4 | 139.7 | 84.29 | ok |
| gdal-feature | 44.16 | 0.677 [0.673, 0.690] | 9.787 [9.438, 9.961] | 44.1 | 114.8 | 80.33 | ok |
| gdal-raster | 80.21 | 1.236 [1.214, 1.252] | 17.586 [17.172, 18.223] | 80.2 | 172.3 | 80.37 | ok |
| terrio | 32.43 | 0.501 [0.490, 0.518] | 7.245 [7.041, 7.400] | 32.4 | 99.0 | 29.34 | ok |
| controlledburn-rs | 41.67 | 0.636 [0.631, 0.659] | 9.264 [8.723, 9.559] | 41.6 | 280.2 | 231.96 | ok |
| burnscars | 42.37 | 0.642 [0.630, 0.658] | 9.330 [8.745, 9.549] | 41.9 | 280.2 | 231.97 | ok |
| exactcover | 42.24 | 0.649 [0.639, 0.655] | 9.394 [9.037, 9.521] | 42.2 | 282.6 | 232.02 | ok |
| geos-grid | 42.82 | 0.663 [0.643, 0.698] | 9.385 [8.961, 10.087] | 42.7 | 96.1 | 61.50 | ok |
| duck-spatial | 100.56 | 1.540 [1.531, 1.561] | 22.199 [21.414, 22.689] | 100.5 | 357.7 | 221.86 | ok |
| prefix-direct | 43.68 | 0.673 [0.664, 0.681] | 9.682 [9.373, 9.882] | 43.7 | 284.4 | 232.73 | ok |
| prefix-map (P) | 3.63 | 0.055 [0.054, 0.058] | 0.794 [0.746, 0.874] | 3.6 | 255.4 | 232.70 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 6 | 6 | 458.07 |
| skarve-skv | 328.93 | 8.50 | terrio | 12 | 12 | 38.48 |
| prefix-map | 101.78 | 32.44 | skarve | 2 | 2 | 697.19 |
| prefix-map | 101.78 | 32.44 | terrio | 4 | 4 | 277.59 |
| prefix-map | 101.78 | 32.44 | prefix-direct | 3 | 3 | 419.57 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.40 | — | 14.064 [13.433, 14.251] | 67.6 | 67.8 | 14.88 | ok |
| skarve-skv (P) | 4.77 | 0.071 [0.070, 0.074] | — | 5.1 | 51.3 | 14.77 | ok |
| exact-feature | 26.59 | 0.393 [0.384, 0.397] | 5.527 [5.232, 5.648] | 51.5 | 124.1 | 84.21 | ok |
| exact-raster | 27.43 | 0.408 [0.402, 0.425] | 5.736 [5.479, 5.947] | 68.9 | 148.7 | 84.30 | ok |
| gdal-feature | 26.03 | 0.386 [0.380, 0.397] | 5.468 [5.239, 5.603] | 51.6 | 130.3 | 80.21 | ok |
| gdal-raster | 54.63 | 0.812 [0.805, 0.823] | 11.403 [10.835, 11.842] | 149.2 | 180.4 | 80.50 | ok |
| terrio | 24.08 | 0.358 [0.353, 0.415] | 5.133 [4.789, 5.867] | 33.7 | 109.6 | 29.34 | ok |
| controlledburn-rs | 24.35 | 0.359 [0.347, 0.369] | 5.024 [4.826, 5.190] | 49.2 | 294.6 | 231.82 | ok |
| burnscars | 23.86 | 0.354 [0.344, 0.361] | 4.939 [4.672, 5.169] | 48.9 | 298.7 | 232.03 | ok |
| exactcover | 25.79 | 0.383 [0.366, 0.386] | 5.260 [5.044, 5.479] | 50.4 | 296.1 | 231.90 | ok |
| geos-grid | 25.88 | 0.384 [0.382, 0.396] | 5.436 [5.216, 5.621] | 64.7 | 105.1 | 61.49 | ok |
| duck-spatial | 84.24 | 1.256 [1.246, 1.276] | 17.739 [16.592, 18.338] | 113.5 | 377.0 | 221.32 | ok |
| prefix-direct | 26.01 | 0.388 [0.376, 0.391] | 5.394 [5.113, 5.547] | 51.0 | 302.8 | 232.77 | ok |
| prefix-map (P) | 3.64 | 0.054 [0.050, 0.058] | 0.750 [0.702, 0.803] | 3.6 | 255.5 | 232.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 4 | 4 | 622.58 |
| skarve-skv | 189.75 | 8.50 | burnscars | 10 | 10 | 57.27 |
| prefix-map | 102.37 | 32.44 | skarve | 2 | 2 | 725.54 |
| prefix-map | 102.37 | 32.44 | burnscars | 6 | 5 | 160.23 |
| prefix-map | 102.37 | 32.44 | prefix-direct | 5 | 5 | 187.01 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 69.26 | — | 6.298 [6.182, 6.379] | 69.2 | 69.7 | 14.88 | ok |
| skarve-skv (P) | 11.07 | 0.159 [0.157, 0.162] | — | 11.0 | 54.7 | 14.77 | ok |
| exact-feature | 53.21 | 0.767 [0.747, 0.778] | 4.756 [4.695, 4.833] | 53.2 | 106.8 | 84.43 | ok |
| exact-raster | 64.47 | 0.933 [0.831, 0.947] | 5.780 [5.203, 5.984] | 64.4 | 135.8 | 84.37 | ok |
| gdal-feature | 48.47 | 0.695 [0.688, 0.718] | 4.411 [4.286, 4.546] | 48.4 | 107.9 | 80.25 | ok |
| gdal-raster | 83.43 | 1.205 [1.197, 1.226] | 7.565 [7.386, 7.759] | 83.4 | 170.9 | 80.20 | ok |
| terrio | 53.26 | 0.765 [0.755, 0.777] | 4.833 [4.754, 4.891] | 53.0 | 96.5 | 29.34 | ok |
| controlledburn-rs | 46.04 | 0.666 [0.660, 0.686] | 4.196 [4.109, 4.344] | 46.0 | 286.6 | 231.75 | ok |
| burnscars | 47.14 | 0.679 [0.671, 0.693] | 4.281 [4.214, 4.319] | 46.6 | 287.7 | 231.92 | ok |
| exactcover | 44.47 | 0.642 [0.632, 0.653] | 4.042 [3.898, 4.119] | 44.4 | 288.0 | 231.93 | ok |
| geos-grid | 52.59 | 0.753 [0.731, 0.782] | 4.782 [4.610, 4.846] | 52.5 | 91.3 | 61.35 | ok |
| duck-spatial | 700.48 | 10.122 [9.999, 10.189] | 63.270 [62.216, 64.375] | 700.4 | 374.6 | 221.98 | ok |
| prefix-direct | 47.66 | 0.686 [0.674, 0.711] | 4.325 [4.243, 4.392] | 47.6 | 291.9 | 233.10 | ok |
| prefix-map (P) | 7.39 | 0.107 [0.104, 0.113] | 0.671 [0.650, 0.720] | 7.3 | 266.3 | 232.50 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 6 | 6 | 429.44 |
| skarve-skv | 328.93 | 8.50 | exactcover | 10 | 10 | 106.39 |
| prefix-map | 101.78 | 32.44 | skarve | 2 | 2 | 702.95 |
| prefix-map | 101.78 | 32.44 | exactcover | 3 | 3 | 379.90 |
| prefix-map | 101.78 | 32.44 | prefix-direct | 3 | 3 | 422.57 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.42 | — | 6.489 [6.375, 6.549] | 71.5 | 69.2 | 14.77 | ok |
| skarve-skv (P) | 10.97 | 0.154 [0.153, 0.157] | — | 12.1 | 54.4 | 14.84 | ok |
| exact-feature | 52.91 | 0.743 [0.728, 0.756] | 4.820 [4.734, 4.921] | 52.7 | 117.0 | 84.00 | ok |
| exact-raster | 33.77 | 0.475 [0.467, 0.480] | 3.078 [3.034, 3.115] | 75.5 | 143.7 | 84.42 | ok |
| gdal-feature | 51.71 | 0.724 [0.686, 0.736] | 4.688 [4.542, 4.769] | 51.6 | 119.3 | 80.28 | ok |
| gdal-raster | 60.66 | 0.853 [0.845, 0.870] | 5.533 [5.399, 5.666] | 151.0 | 178.8 | 80.17 | ok |
| terrio | 40.77 | 0.570 [0.541, 0.618] | 3.631 [3.521, 4.010] | 63.4 | 117.9 | 29.23 | ok |
| controlledburn-rs | 28.28 | 0.397 [0.393, 0.411] | 2.584 [2.551, 2.660] | 53.9 | 295.0 | 231.77 | ok |
| burnscars | 27.42 | 0.384 [0.371, 0.399] | 2.499 [2.401, 2.585] | 56.2 | 303.7 | 232.01 | ok |
| exactcover | 26.46 | 0.373 [0.356, 0.383] | 2.418 [2.320, 2.478] | 54.2 | 300.8 | 231.80 | ok |
| geos-grid | 26.47 | 0.373 [0.364, 0.379] | 2.414 [2.361, 2.520] | 68.8 | 107.0 | 61.54 | ok |
| duck-spatial | 680.56 | 9.531 [9.503, 9.608] | 62.023 [60.760, 62.663] | 711.1 | 434.2 | 221.32 | ok |
| prefix-direct | 29.86 | 0.419 [0.412, 0.432] | 2.698 [2.673, 2.845] | 55.6 | 302.4 | 232.58 | ok |
| prefix-map (P) | 7.79 | 0.110 [0.103, 0.112] | 0.709 [0.668, 0.724] | 7.8 | 266.5 | 232.76 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 4 | 4 | 593.20 |
| skarve-skv | 189.75 | 8.50 | exactcover | 13 | 13 | 12.41 |
| prefix-map | 102.37 | 32.44 | skarve | 2 | 2 | 723.15 |
| prefix-map | 102.37 | 32.44 | exactcover | 6 | 6 | 142.36 |
| prefix-map | 102.37 | 32.44 | prefix-direct | 5 | 5 | 187.39 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.31 | — | 2.741 [2.725, 2.779] | 89.2 | 76.3 | 14.88 | ok |
| skarve-skv (P) | 32.67 | 0.365 [0.360, 0.367] | — | 32.6 | 55.0 | 14.77 | ok |
| exact-feature | 107.25 | 1.192 [1.187, 1.203] | 3.273 [3.247, 3.315] | 107.2 | 120.2 | 84.44 | ok |
| exact-raster | 96.66 | 1.076 [1.066, 1.089] | 2.965 [2.936, 2.979] | 96.6 | 136.3 | 84.32 | ok |
| gdal-feature | 94.31 | 1.052 [1.043, 1.063] | 2.881 [2.862, 2.917] | 93.9 | 119.7 | 80.23 | ok |
| gdal-raster | 113.51 | 1.269 [1.238, 1.286] | 3.482 [3.423, 3.512] | 113.5 | 172.1 | 80.27 | ok |
| terrio | 69.10 | 0.769 [0.757, 0.782] | 2.128 [2.062, 2.139] | 69.1 | 136.0 | 29.22 | ok |
| controlledburn-rs | 83.71 | 0.931 [0.901, 0.950] | 2.545 [2.499, 2.616] | 83.7 | 367.8 | 232.03 | ok |
| burnscars | 86.47 | 0.964 [0.926, 0.979] | 2.648 [2.519, 2.690] | 86.5 | 367.7 | 231.87 | ok |
| exactcover | 84.19 | 0.937 [0.897, 0.954] | 2.558 [2.477, 2.635] | 83.6 | 367.5 | 231.85 | ok |
| geos-grid | 95.97 | 1.071 [1.061, 1.091] | 2.945 [2.924, 2.975] | 95.9 | 147.6 | 61.52 | ok |
| duck-spatial | 1,674.61 | 18.751 [18.441, 18.852] | 51.247 [50.854, 51.586] | 1,674.5 | 450.8 | 222.06 | ok |
| prefix-direct | 98.98 | 1.110 [1.039, 1.136] | 3.045 [2.900, 3.104] | 98.9 | 397.8 | 233.09 | ok |
| prefix-map (P) | 19.18 | 0.211 [0.203, 0.222] | 0.589 [0.550, 0.609] | 19.1 | 302.8 | 232.77 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 6 | 6 | 413.13 |
| skarve-skv | 328.93 | 8.50 | terrio | 10 | 9 | 142.76 |
| prefix-map | 101.78 | 32.44 | skarve | 2 | 2 | 817.28 |
| prefix-map | 101.78 | 32.44 | terrio | 3 | 2 | 546.91 |
| prefix-map | 101.78 | 32.44 | prefix-direct | 2 | 2 | 934.55 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.07 | — | 2.354 [2.261, 2.463] | 163.9 | 102.5 | 14.88 | ok |
| skarve-skv (P) | 24.85 | 0.425 [0.406, 0.442] | — | 39.6 | 59.6 | 14.87 | ok |
| exact-feature | 107.42 | 1.872 [1.698, 1.909] | 4.334 [4.267, 4.420] | 107.6 | 124.4 | 84.43 | ok |
| exact-raster | 73.93 | 1.293 [1.184, 1.310] | 2.975 [2.952, 3.055] | 115.7 | 144.2 | 84.38 | ok |
| gdal-feature | 95.28 | 1.664 [1.532, 1.693] | 3.866 [3.767, 3.895] | 93.9 | 133.1 | 80.25 | ok |
| gdal-raster | 89.38 | 1.559 [1.446, 1.589] | 3.598 [3.538, 3.733] | 179.0 | 180.0 | 80.24 | ok |
| terrio | 37.32 | 0.643 [0.616, 0.698] | 1.513 [1.473, 1.666] | 91.4 | 138.4 | 29.34 | ok |
| controlledburn-rs | 47.54 | 0.829 [0.751, 0.848] | 1.927 [1.866, 1.987] | 101.1 | 382.0 | 231.91 | ok |
| burnscars | 47.42 | 0.824 [0.743, 0.861] | 1.927 [1.885, 1.952] | 104.2 | 379.3 | 231.81 | ok |
| exactcover | 45.43 | 0.781 [0.744, 0.808] | 1.857 [1.797, 1.902] | 99.0 | 375.2 | 232.09 | ok |
| geos-grid | 47.74 | 0.839 [0.781, 0.851] | 1.938 [1.906, 2.012] | 137.1 | 156.4 | 61.79 | ok |
| duck-spatial | 1,651.42 | 28.848 [26.628, 29.109] | 66.658 [65.573, 68.140] | 1,708.3 | 546.0 | 221.21 | ok |
| prefix-direct | 65.47 | 1.148 [1.045, 1.160] | 2.636 [2.594, 2.709] | 111.4 | 410.0 | 232.78 | ok |
| prefix-map (P) | 19.61 | 0.344 [0.310, 0.349] | 0.797 [0.743, 0.819] | 19.6 | 302.8 | 232.62 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 6 | 6 | 251.69 |
| skarve-skv | 189.75 | 8.50 | terrio | 16 | none | -12.96 |
| prefix-map | 102.37 | 32.44 | skarve | 3 | 3 | 408.41 |
| prefix-map | 102.37 | 32.44 | terrio | 6 | 6 | 143.77 |
| prefix-map | 102.37 | 32.44 | prefix-direct | 3 | 3 | 496.06 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 39.16 | — | 0.958 [0.949, 0.972] | 39.1 | 56.7 | 14.87 | ok |
| skarve-skv (P) | 40.91 | 1.044 [1.028, 1.054] | — | 40.8 | 56.9 | 14.87 | ok |
| exact-feature | 46.25 | 1.181 [1.172, 1.185] | 1.131 [1.120, 1.140] | 46.2 | 95.2 | 84.23 | ok |
| exact-raster | 39.70 | 1.010 [0.996, 1.023] | 0.971 [0.957, 0.979] | 39.7 | 98.1 | 84.25 | ok |
| gdal-feature | 26.76 | 0.683 [0.666, 0.699] | 0.654 [0.647, 0.669] | 26.7 | 93.6 | 80.23 | ok |
| gdal-raster | 27.15 | 0.692 [0.680, 0.695] | 0.664 [0.648, 0.670] | 27.1 | 96.2 | 80.17 | ok |
| terrio | 81.87 | 2.086 [2.051, 2.099] | 1.996 [1.976, 2.018] | 81.9 | 85.7 | 29.26 | ok |
| controlledburn-rs | 18.47 | 0.467 [0.445, 0.481] | 0.453 [0.422, 0.457] | 18.4 | 272.6 | 232.03 | ok |
| burnscars | 19.13 | 0.489 [0.469, 0.496] | 0.469 [0.461, 0.471] | 19.1 | 273.0 | 232.00 | ok |
| exactcover | 20.65 | 0.526 [0.513, 0.539] | 0.502 [0.486, 0.517] | 20.6 | 274.1 | 232.03 | ok |
| geos-grid | 25.42 | 0.651 [0.642, 0.655] | 0.622 [0.618, 0.629] | 25.4 | 73.9 | 61.56 | ok |
| duck-spatial | 877.12 | 22.414 [22.229, 22.613] | 21.492 [21.284, 21.649] | 877.1 | 370.1 | 221.88 | ok |
| prefix-direct | 27.62 | 0.694 [0.621, 0.723] | 0.676 [0.596, 0.695] | 27.6 | 294.2 | 233.09 | ok |
| prefix-map (P) | 26.16 | 0.664 [0.624, 0.696] | 0.626 [0.599, 0.661] | 26.1 | 280.8 | 232.88 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.49 | 0.12 | skarve | no finite | none | -27.29 |
| skarve-skv | 5.49 | 0.12 | controlledburn-rs | no finite | none | -302.36 |
| prefix-map | 8.52 | 0.40 | skarve | 1 | 1 | 168.72 |
| prefix-map | 8.52 | 0.40 | controlledburn-rs | no finite | none | -106.35 |
| prefix-map | 8.52 | 0.40 | prefix-direct | 6 | 9 | 7.25 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.85 | — | 1.071 [1.005, 1.175] | 55.1 | 60.9 | 14.88 | ok |
| skarve-skv (P) | 22.82 | 0.934 [0.851, 0.995] | — | 48.5 | 61.1 | 14.79 | ok |
| exact-feature | 46.38 | 1.802 [1.753, 2.001] | 2.016 [1.776, 2.071] | 46.4 | 95.1 | 84.08 | ok |
| exact-raster | 39.71 | 1.549 [1.497, 1.714] | 1.727 [1.538, 1.775] | 39.7 | 98.1 | 84.38 | ok |
| gdal-feature | 26.75 | 1.031 [1.004, 1.147] | 1.180 [1.032, 1.187] | 26.8 | 93.4 | 80.05 | ok |
| gdal-raster | 27.16 | 1.041 [1.026, 1.175] | 1.190 [1.061, 1.214] | 27.2 | 96.6 | 80.39 | ok |
| terrio | 35.58 | 1.377 [1.341, 1.541] | 1.532 [1.391, 1.580] | 123.5 | 90.4 | 29.26 | ok |
| controlledburn-rs | 15.93 | 0.621 [0.550, 0.696] | 0.647 [0.603, 0.716] | 21.2 | 274.1 | 231.96 | ok |
| burnscars | 14.96 | 0.584 [0.561, 0.622] | 0.632 [0.568, 0.669] | 22.9 | 275.0 | 231.97 | ok |
| exactcover | 15.50 | 0.602 [0.577, 0.675] | 0.682 [0.615, 0.699] | 24.9 | 273.6 | 231.98 | ok |
| geos-grid | 12.58 | 0.487 [0.470, 0.553] | 0.547 [0.489, 0.561] | 36.4 | 74.6 | 61.51 | ok |
| duck-spatial | 882.18 | 34.281 [33.416, 38.361] | 38.659 [34.011, 39.483] | 886.5 | 419.5 | 221.53 | ok |
| prefix-direct | 27.59 | 1.084 [1.005, 1.177] | 1.170 [1.067, 1.251] | 27.6 | 294.0 | 232.77 | ok |
| prefix-map (P) | 26.28 | 1.004 [0.972, 1.147] | 1.122 [1.031, 1.156] | 26.3 | 279.5 | 232.96 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.44 | 0.12 | skarve | 2 | 10 | 13.05 |
| skarve-skv | 5.44 | 0.12 | geos-grid | no finite | none | -149.66 |
| prefix-map | 8.48 | 0.40 | skarve | no finite | none | -17.04 |
| prefix-map | 8.48 | 0.40 | geos-grid | no finite | none | -179.75 |
| prefix-map | 8.48 | 0.40 | prefix-direct | 7 | 4 | 8.62 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 95.69 | — | 2.174 [2.142, 2.183] | 95.6 | 81.9 | 14.88 | ok |
| skarve-skv (P) | 44.09 | 0.460 [0.458, 0.467] | — | 44.1 | 56.7 | 14.77 | ok |
| exact-feature | 267.33 | 2.802 [2.749, 2.818] | 6.064 [6.004, 6.096] | 267.3 | 122.0 | 84.33 | ok |
| exact-raster | 225.44 | 2.368 [2.327, 2.457] | 5.097 [5.083, 5.262] | 225.4 | 141.5 | 84.27 | ok |
| gdal-feature | 170.05 | 1.778 [1.749, 1.808] | 3.868 [3.830, 3.884] | 169.9 | 119.9 | 80.18 | ok |
| gdal-raster | 191.20 | 2.001 [1.975, 2.026] | 4.338 [4.280, 4.396] | 191.0 | 173.0 | 80.28 | ok |
| terrio | 84.35 | 0.883 [0.857, 0.898] | 1.913 [1.865, 1.946] | 84.3 | 141.8 | 29.35 | ok |
| controlledburn-rs | 102.97 | 1.068 [1.024, 1.105] | 2.331 [2.230, 2.403] | 102.9 | 363.9 | 231.82 | ok |
| burnscars | 109.68 | 1.148 [1.116, 1.160] | 2.499 [2.392, 2.534] | 109.7 | 364.1 | 231.95 | ok |
| exactcover | 90.52 | 0.948 [0.913, 0.982] | 2.064 [1.980, 2.143] | 90.5 | 364.0 | 231.98 | ok |
| geos-grid | 189.35 | 1.996 [1.949, 2.029] | 4.314 [4.245, 4.413] | 189.3 | 149.7 | 61.58 | ok |
| duck-spatial | 5,185.99 | 54.243 [53.869, 54.724] | 117.687 [117.200, 118.243] | 5,185.5 | 450.3 | 221.76 | ok |
| prefix-direct | 118.28 | 1.235 [1.209, 1.262] | 2.685 [2.624, 2.752] | 118.2 | 396.6 | 232.69 | ok |
| prefix-map (P) | 37.64 | 0.392 [0.373, 0.406] | 0.853 [0.802, 0.877] | 37.6 | 322.9 | 232.49 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 7 | 7 | 341.17 |
| skarve-skv | 328.93 | 8.50 | terrio | 9 | 9 | 194.18 |
| prefix-map | 101.78 | 32.44 | skarve | 2 | 2 | 656.00 |
| prefix-map | 101.78 | 32.44 | terrio | 3 | 3 | 509.01 |
| prefix-map | 101.78 | 32.44 | prefix-direct | 2 | 2 | 944.35 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 109.75 | — | 5.589 [5.307, 5.692] | 396.2 | 112.0 | 14.88 | ok |
| skarve-skv (P) | 19.65 | 0.179 [0.176, 0.188] | — | 61.0 | 62.0 | 14.75 | ok |
| exact-feature | 284.95 | 2.586 [2.524, 2.639] | 14.504 [14.110, 14.754] | 280.2 | 147.8 | 84.38 | ok |
| exact-raster | 204.54 | 1.863 [1.807, 1.876] | 10.411 [10.033, 10.662] | 245.9 | 164.5 | 84.39 | ok |
| gdal-feature | 184.59 | 1.682 [1.645, 1.703] | 9.419 [9.049, 9.574] | 180.5 | 143.1 | 80.41 | ok |
| gdal-raster | 173.29 | 1.579 [1.527, 1.594] | 8.792 [8.455, 8.988] | 266.7 | 181.0 | 80.57 | ok |
| terrio | 44.53 | 0.400 [0.384, 0.412] | 2.215 [2.105, 2.386] | 111.3 | 154.9 | 29.29 | ok |
| controlledburn-rs | 73.09 | 0.664 [0.636, 0.683] | 3.705 [3.555, 3.783] | 181.0 | 377.5 | 232.05 | ok |
| burnscars | 72.01 | 0.653 [0.631, 0.663] | 3.657 [3.502, 3.740] | 191.1 | 372.5 | 231.96 | ok |
| exactcover | 65.41 | 0.599 [0.563, 0.609] | 3.338 [3.147, 3.396] | 163.9 | 372.0 | 231.80 | ok |
| geos-grid | 102.51 | 0.940 [0.924, 0.949] | 5.221 [5.010, 5.327] | 320.8 | 157.9 | 61.51 | ok |
| duck-spatial | 5,177.67 | 47.212 [45.322, 47.788] | 263.285 [253.316, 268.800] | 5,273.7 | 516.5 | 221.64 | ok |
| prefix-direct | 104.73 | 0.942 [0.925, 0.981] | 5.301 [5.171, 5.414] | 187.5 | 404.7 | 232.82 | ok |
| prefix-map (P) | 38.01 | 0.343 [0.329, 0.352] | 1.924 [1.734, 1.976] | 38.0 | 323.0 | 232.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 3 | 2 | 996.56 |
| skarve-skv | 189.75 | 8.50 | terrio | 8 | 8 | 129.76 |
| prefix-map | 102.37 | 32.44 | skarve | 2 | 2 | 854.04 |
| prefix-map | 102.37 | 32.44 | terrio | 16 | none | -12.75 |
| prefix-map | 102.37 | 32.44 | prefix-direct | 2 | 2 | 768.80 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 52.34 | — | 1.463 [1.427, 1.475] | 52.3 | 72.7 | 14.84 | ok |
| skarve-skv (P) | 36.00 | 0.683 [0.678, 0.701] | — | 35.9 | 58.9 | 14.88 | ok |
| exact-feature | 225.46 | 4.306 [4.261, 4.351] | 6.224 [6.174, 6.342] | 225.5 | 122.8 | 84.12 | ok |
| exact-raster | 169.35 | 3.249 [3.188, 3.312] | 4.709 [4.647, 4.746] | 169.2 | 146.2 | 84.36 | ok |
| gdal-feature | 43.78 | 0.839 [0.824, 0.852] | 1.214 [1.205, 1.227] | 43.7 | 119.5 | 80.43 | ok |
| gdal-raster | 83.68 | 1.586 [1.557, 1.635] | 2.311 [2.273, 2.361] | 83.7 | 186.9 | 80.25 | ok |
| terrio | 98.03 | 1.878 [1.828, 1.904] | 2.703 [2.676, 2.752] | 97.9 | 142.9 | 29.23 | ok |
| controlledburn-rs | 105.48 | 2.017 [1.955, 2.054] | 2.916 [2.888, 2.971] | 105.4 | 382.5 | 231.95 | ok |
| burnscars | 123.47 | 2.351 [2.287, 2.397] | 3.428 [3.372, 3.479] | 123.4 | 382.1 | 231.94 | ok |
| exactcover | 84.18 | 1.616 [1.572, 1.631] | 2.323 [2.249, 2.364] | 84.2 | 382.0 | 231.82 | ok |
| geos-grid | 71.98 | 1.394 [1.192, 1.436] | 1.999 [1.679, 2.115] | 72.0 | 163.4 | 61.62 | ok |
| duck-spatial | 1,478.26 | 28.401 [27.918, 28.734] | 40.990 [40.702, 41.439] | 1,478.1 | 510.7 | 221.79 | ok |
| prefix-direct | 117.74 | 2.245 [2.185, 2.287] | 3.251 [3.174, 3.269] | 117.7 | 422.5 | 232.75 | ok |
| prefix-map (P) | 47.63 | 0.907 [0.891, 0.924] | 1.319 [1.273, 1.338] | 47.6 | 334.0 | 232.61 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 107.26 | 2.21 | skarve | 7 | 7 | 103.91 |
| skarve-skv | 107.26 | 2.21 | gdal-feature | 14 | none | -0.48 |
| prefix-map | 95.92 | 40.11 | skarve | 21 | none | -32.31 |
| prefix-map | 95.92 | 40.11 | gdal-feature | no finite | none | -136.70 |
| prefix-map | 95.92 | 40.11 | prefix-direct | 2 | 2 | 807.33 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.93 | — | 1.537 [1.523, 1.559] | 96.0 | 86.0 | 14.75 | ok |
| skarve-skv (P) | 18.75 | 0.651 [0.642, 0.656] | — | 58.4 | 63.8 | 14.88 | ok |
| exact-feature | 238.93 | 8.312 [8.028, 8.391] | 12.757 [12.540, 12.894] | 241.4 | 154.0 | 84.30 | ok |
| exact-raster | 158.43 | 5.455 [5.355, 5.606] | 8.475 [8.296, 8.609] | 184.0 | 147.4 | 84.27 | ok |
| gdal-feature | 74.06 | 2.549 [2.461, 2.614] | 3.958 [3.810, 4.019] | 81.1 | 126.0 | 80.25 | ok |
| gdal-raster | 62.22 | 2.151 [2.100, 2.206] | 3.309 [3.244, 3.411] | 131.1 | 167.2 | 80.07 | ok |
| terrio | 49.76 | 1.699 [1.671, 1.771] | 2.647 [2.582, 2.718] | 145.9 | 167.2 | 29.23 | ok |
| controlledburn-rs | 71.82 | 2.467 [2.435, 2.509] | 3.825 [3.743, 3.904] | 153.3 | 406.7 | 232.00 | ok |
| burnscars | 70.58 | 2.420 [2.386, 2.537] | 3.752 [3.697, 3.840] | 171.3 | 396.1 | 231.91 | ok |
| exactcover | 54.98 | 1.897 [1.826, 1.954] | 2.928 [2.873, 3.012] | 110.2 | 394.0 | 232.06 | ok |
| geos-grid | 47.92 | 1.653 [1.588, 1.753] | 2.556 [2.468, 2.695] | 101.6 | 194.6 | 61.75 | ok |
| duck-spatial | 1,456.74 | 50.410 [49.001, 50.688] | 77.492 [76.823, 78.653] | 1,513.1 | 561.6 | 221.97 | ok |
| prefix-direct | 103.61 | 3.564 [3.548, 3.662] | 5.524 [5.452, 5.607] | 145.2 | 433.6 | 232.81 | ok |
| prefix-map (P) | 47.00 | 1.620 [1.564, 1.660] | 2.492 [2.415, 2.551] | 47.0 | 333.8 | 232.49 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 60.24 | 2.21 | skarve | 6 | 6 | 72.02 |
| skarve-skv | 60.24 | 2.21 | geos-grid | 3 | 2 | 327.67 |
| prefix-map | 97.51 | 40.11 | skarve | no finite | none | -330.05 |
| prefix-map | 97.51 | 40.11 | geos-grid | 106 | none | -74.39 |
| prefix-map | 97.51 | 40.11 | prefix-direct | 2 | 2 | 645.77 |

## Retiled TIFF and Eider · [cog-63efb72](../data/rc/public/cog/measured/cog-63efb72)

Intel(R) Xeon(R) 6973P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52093727950](https://github.com/FlorentCf/skarve/actions/runs/52093727950) · [Measured build and worker](../data/rc/public/cog/receipt.json)

The original TIFF is the common starting file. The -cog suffix denotes the costed conversion to a lossless tiled COG. SKV is also compiled from the original file.

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.62 | — | 9.627 [9.156, 10.139] | 10.094 [9.768, 10.406] | 22.9 | 56.7 | 14.75 | ok |
| skarve-skv (P) | 2.39 | 0.104 [0.099, 0.109] | — | 1.049 [0.996, 1.101] | 2.6 | 50.9 | 14.88 | ok |
| exact-feature | 13.85 | 0.615 [0.604, 0.628] | 5.925 [5.746, 6.258] | 6.187 [5.987, 6.402] | 13.9 | 97.9 | 84.38 | ok |
| exact-raster | 22.12 | 0.980 [0.947, 0.997] | 9.294 [8.870, 9.789] | 9.769 [9.557, 10.274] | 68.1 | 142.0 | 84.18 | ok |
| gdal-feature | 14.04 | 0.617 [0.605, 0.627] | 5.918 [5.630, 6.357] | 6.201 [5.881, 6.484] | 14.0 | 97.3 | 80.23 | ok |
| gdal-raster | 52.37 | 2.309 [2.262, 2.380] | 22.241 [20.813, 23.705] | 22.960 [22.205, 25.173] | 151.3 | 178.1 | 80.12 | ok |
| terrio | 12.02 | 0.530 [0.520, 0.537] | 5.111 [4.807, 5.445] | 5.270 [5.045, 5.549] | 13.0 | 80.2 | 29.26 | ok |
| eider | — | — | — | — | — | — | — | failed · Round 0 · BinderException Binder Error: zarrs error (array): error parsing metadata for .zarray: invalid value: integer '0', expected a nonzero u64 at line 1 column 42  LINE 4:                        FROM read_geo(?,lon_min:=?,lon_max:=?,lat_min:=?,lat_max:=?)                               |
| eider-cog (P) | 24.68 | 1.073 [1.048, 1.268] | 10.658 [10.346, 11.808] | 11.172 [10.600, 12.452] | 40.4 | 342.6 | 166.35 | ok |
| skarve-cog (P) | 2.28 | 0.099 [0.096, 0.102] | 0.954 [0.908, 1.004] | — | 2.5 | 50.7 | 14.87 | ok |
| exact-feature-cog (P) | 3.68 | 0.162 [0.158, 0.165] | 1.570 [1.454, 1.659] | 1.628 [1.590, 1.682] | 3.7 | 91.8 | 84.37 | ok |
| exact-raster-cog (P) | 13.40 | 0.595 [0.579, 0.606] | 5.809 [5.450, 6.298] | 5.996 [5.831, 6.396] | 41.9 | 110.0 | 84.22 | ok |
| gdal-feature-cog (P) | 3.76 | 0.166 [0.155, 0.168] | 1.523 [1.480, 1.694] | 1.673 [1.558, 1.710] | 3.8 | 91.5 | 80.36 | ok |
| gdal-raster-cog (P) | 41.36 | 1.749 [1.673, 1.863] | 16.944 [16.164, 17.466] | 17.652 [16.966, 18.740] | 115.7 | 146.1 | 80.22 | ok |
| terrio-cog (P) | 2.48 | 0.108 [0.102, 0.111] | 1.038 [0.956, 1.102] | 1.059 [1.020, 1.137] | 3.4 | 69.1 | 29.25 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 230.87 | 8.50 | skarve | 12 | 12 | 35.05 |
| skarve-skv | 230.87 | 8.50 | terrio | 24 | none | -103.22 |
| eider-cog | 108.19 | 8.46 | skarve | no finite | none | -148.65 |
| eider-cog | 108.19 | 8.46 | terrio | no finite | none | -286.92 |
| skarve-cog | 108.19 | 8.46 | skarve | 6 | 6 | 158.89 |
| skarve-cog | 108.19 | 8.46 | terrio | 12 | 11 | 20.63 |
| exact-feature-cog | 108.19 | 8.46 | skarve | 6 | 6 | 140.36 |
| exact-feature-cog | 108.19 | 8.46 | terrio | 13 | 13 | 2.09 |
| exact-feature-cog | 108.19 | 8.46 | exact-feature | 11 | 11 | 26.60 |
| exact-raster-cog | 108.19 | 8.46 | skarve | 12 | 12 | 11.02 |
| exact-raster-cog | 108.19 | 8.46 | terrio | no finite | none | -127.25 |
| exact-raster-cog | 108.19 | 8.46 | exact-raster | 13 | 13 | 4.22 |
| gdal-feature-cog | 108.19 | 8.46 | skarve | 6 | 6 | 140.24 |
| gdal-feature-cog | 108.19 | 8.46 | terrio | 14 | 13 | 1.97 |
| gdal-feature-cog | 108.19 | 8.46 | gdal-feature | 11 | 11 | 26.51 |
| gdal-raster-cog | 108.19 | 8.46 | skarve | no finite | none | -338.40 |
| gdal-raster-cog | 108.19 | 8.46 | terrio | no finite | none | -476.67 |
| gdal-raster-cog | 108.19 | 8.46 | gdal-raster | 10 | 10 | 54.75 |
| terrio-cog | 108.19 | 8.46 | skarve | 6 | 6 | 156.68 |
| terrio-cog | 108.19 | 8.46 | terrio | 12 | 12 | 18.41 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.10 | — | 13.933 [13.818, 14.273] | 12.465 [12.194, 12.796] | 73.4 | 67.5 | 14.88 | ok |
| skarve-skv (P) | 5.19 | 0.072 [0.070, 0.072] | — | 0.900 [0.870, 0.916] | 5.4 | 50.9 | 14.77 | ok |
| exact-feature | 28.65 | 0.396 [0.383, 0.405] | 5.509 [5.390, 5.678] | 4.907 [4.747, 5.155] | 57.0 | 124.2 | 84.31 | ok |
| exact-raster | 30.05 | 0.414 [0.408, 0.422] | 5.794 [5.707, 5.929] | 5.150 [5.008, 5.424] | 76.2 | 151.6 | 84.43 | ok |
| gdal-feature | 27.78 | 0.384 [0.376, 0.396] | 5.370 [5.241, 5.525] | 4.795 [4.706, 4.973] | 56.1 | 130.4 | 80.33 | ok |
| gdal-raster | 60.74 | 0.838 [0.824, 0.851] | 11.671 [11.455, 12.052] | 10.473 [10.149, 10.635] | 165.1 | 180.2 | 80.38 | ok |
| terrio | 32.18 | 0.453 [0.373, 0.461] | 6.048 [5.292, 6.502] | 5.515 [4.790, 5.681] | 47.6 | 109.6 | 29.34 | ok |
| eider | — | — | — | — | — | — | — | failed · Round 0 · BinderException Binder Error: zarrs error (array): error parsing metadata for .zarray: invalid value: integer '0', expected a nonzero u64 at line 1 column 42  LINE 4:                        FROM read_geo(?,lon_min:=?,lon_max:=?,lat_min:=?,lat_max:=?)                               |
| eider-cog (P) | 575.21 | 7.826 [7.157, 8.233] | 109.316 [100.552, 113.564] | 97.612 [91.035, 100.904] | 1,247.2 | 601.6 | 166.45 | ok |
| skarve-cog (P) | 5.84 | 0.080 [0.078, 0.082] | 1.111 [1.092, 1.150] | — | 6.1 | 53.1 | 14.80 | ok |
| exact-feature-cog (P) | 13.10 | 0.180 [0.175, 0.184] | 2.536 [2.473, 2.549] | 2.244 [2.189, 2.327] | 16.9 | 105.2 | 84.34 | ok |
| exact-raster-cog (P) | 21.53 | 0.298 [0.288, 0.301] | 4.135 [4.050, 4.343] | 3.699 [3.536, 3.947] | 50.1 | 116.7 | 84.22 | ok |
| gdal-feature-cog (P) | 12.61 | 0.174 [0.170, 0.180] | 2.467 [2.363, 2.531] | 2.163 [2.108, 2.302] | 17.1 | 108.0 | 80.25 | ok |
| gdal-raster-cog (P) | 47.75 | 0.659 [0.646, 0.666] | 9.235 [8.938, 9.519] | 8.195 [8.048, 8.425] | 124.8 | 148.3 | 80.37 | ok |
| terrio-cog (P) | 9.21 | 0.127 [0.123, 0.131] | 1.754 [1.710, 1.841] | 1.575 [1.553, 1.603] | 13.7 | 79.8 | 29.34 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 230.87 | 8.50 | skarve | 4 | 4 | 646.33 |
| skarve-skv | 230.87 | 8.50 | gdal-feature | 11 | 10 | 69.27 |
| eider-cog | 108.19 | 8.46 | skarve | no finite | none | -6,451.33 |
| eider-cog | 108.19 | 8.46 | gdal-feature | no finite | none | -7,028.39 |
| skarve-cog | 108.19 | 8.46 | skarve | 2 | 2 | 760.91 |
| skarve-cog | 108.19 | 8.46 | gdal-feature | 5 | 5 | 183.85 |
| exact-feature-cog | 108.19 | 8.46 | skarve | 2 | 2 | 664.84 |
| exact-feature-cog | 108.19 | 8.46 | gdal-feature | 8 | 7 | 87.78 |
| exact-feature-cog | 108.19 | 8.46 | exact-feature | 7 | 7 | 96.97 |
| exact-raster-cog | 108.19 | 8.46 | skarve | 3 | 3 | 552.77 |
| exact-raster-cog | 108.19 | 8.46 | gdal-feature | 18 | none | -24.29 |
| exact-raster-cog | 108.19 | 8.46 | exact-raster | 13 | 13 | 2.34 |
| gdal-feature-cog | 108.19 | 8.46 | skarve | 2 | 2 | 668.43 |
| gdal-feature-cog | 108.19 | 8.46 | gdal-feature | 8 | 7 | 91.37 |
| gdal-raster-cog | 108.19 | 8.46 | skarve | 5 | 5 | 215.51 |
| gdal-raster-cog | 108.19 | 8.46 | gdal-feature | no finite | none | -361.55 |
| gdal-raster-cog | 108.19 | 8.46 | gdal-raster | 9 | 9 | 63.10 |
| terrio-cog | 108.19 | 8.46 | skarve | 2 | 2 | 717.30 |
| terrio-cog | 108.19 | 8.46 | gdal-feature | 6 | 6 | 140.24 |
| terrio-cog | 108.19 | 8.46 | terrio | 5 | 5 | 175.78 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.45 | — | 6.637 [6.306, 6.762] | 6.170 [6.033, 6.441] | 74.7 | 68.9 | 14.75 | ok |
| skarve-skv (P) | 11.69 | 0.151 [0.148, 0.159] | — | 0.953 [0.912, 1.000] | 12.6 | 54.2 | 14.88 | ok |
| exact-feature | 55.32 | 0.743 [0.707, 0.766] | 4.832 [4.606, 5.040] | 4.604 [4.382, 4.662] | 55.4 | 117.2 | 84.29 | ok |
| exact-raster | 35.89 | 0.476 [0.459, 0.505] | 3.149 [2.936, 3.349] | 2.939 [2.778, 3.241] | 79.1 | 143.7 | 84.39 | ok |
| gdal-feature | 53.17 | 0.702 [0.661, 0.728] | 4.590 [4.221, 4.915] | 4.352 [3.996, 4.592] | 53.2 | 119.3 | 80.23 | ok |
| gdal-raster | 64.89 | 0.873 [0.846, 0.891] | 5.805 [5.450, 5.940] | 5.490 [5.215, 5.531] | 160.8 | 179.0 | 80.32 | ok |
| terrio | 42.75 | 0.573 [0.565, 0.624] | 3.725 [3.612, 4.112] | 3.561 [3.412, 3.851] | 67.2 | 114.9 | 29.23 | ok |
| eider | — | — | — | — | — | — | — | failed · Round 0 · BinderException Binder Error: zarrs error (array): error parsing metadata for .zarray: invalid value: integer '0', expected a nonzero u64 at line 1 column 42  LINE 4:                        FROM read_geo(?,lon_min:=?,lon_max:=?,lat_min:=?,lat_max:=?)                               |
| eider-cog (P) | 4,413.70 | 58.900 [57.408, 59.667] | 383.723 [370.849, 396.539] | 362.738 [354.868, 379.502] | 11,494.0 | 2,420.0 | 166.46 | ok |
| skarve-cog (P) | 12.27 | 0.162 [0.155, 0.166] | 1.049 [1.000, 1.097] | — | 13.5 | 56.5 | 14.88 | ok |
| exact-feature-cog (P) | 22.81 | 0.304 [0.294, 0.315] | 1.988 [1.914, 2.113] | 1.894 [1.845, 1.936] | 25.7 | 100.3 | 84.43 | ok |
| exact-raster-cog (P) | 26.95 | 0.363 [0.356, 0.378] | 2.411 [2.251, 2.517] | 2.266 [2.200, 2.404] | 55.3 | 111.5 | 84.40 | ok |
| gdal-feature-cog (P) | 22.98 | 0.303 [0.295, 0.313] | 1.996 [1.910, 2.052] | 1.902 [1.837, 2.012] | 26.0 | 99.9 | 80.30 | ok |
| gdal-raster-cog (P) | 49.84 | 0.668 [0.660, 0.692] | 4.464 [4.199, 4.510] | 4.246 [4.002, 4.334] | 118.8 | 147.3 | 80.37 | ok |
| terrio-cog (P) | 23.92 | 0.323 [0.312, 0.328] | 2.103 [1.991, 2.218] | 1.994 [1.919, 2.075] | 45.3 | 88.7 | 29.24 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 230.87 | 8.50 | skarve | 4 | 4 | 596.31 |
| skarve-skv | 230.87 | 8.50 | exact-raster | 10 | 10 | 88.84 |
| eider-cog | 108.19 | 8.46 | skarve | no finite | none | -56,505.44 |
| eider-cog | 108.19 | 8.46 | exact-raster | no finite | none | -57,012.91 |
| skarve-cog | 108.19 | 8.46 | skarve | 2 | 2 | 711.45 |
| skarve-cog | 108.19 | 8.46 | exact-raster | 5 | 5 | 203.97 |
| exact-feature-cog | 108.19 | 8.46 | skarve | 3 | 2 | 571.97 |
| exact-feature-cog | 108.19 | 8.46 | exact-raster | 9 | 9 | 64.50 |
| exact-feature-cog | 108.19 | 8.46 | exact-feature | 4 | 4 | 317.13 |
| exact-raster-cog | 108.19 | 8.46 | skarve | 3 | 3 | 512.96 |
| exact-raster-cog | 108.19 | 8.46 | exact-raster | 13 | 13 | 5.49 |
| gdal-feature-cog | 108.19 | 8.46 | skarve | 3 | 2 | 566.43 |
| gdal-feature-cog | 108.19 | 8.46 | exact-raster | 9 | 9 | 58.95 |
| gdal-feature-cog | 108.19 | 8.46 | gdal-feature | 4 | 4 | 270.89 |
| gdal-raster-cog | 108.19 | 8.46 | skarve | 5 | 5 | 212.99 |
| gdal-raster-cog | 108.19 | 8.46 | exact-raster | no finite | none | -294.49 |
| gdal-raster-cog | 108.19 | 8.46 | gdal-raster | 8 | 8 | 85.17 |
| terrio-cog | 108.19 | 8.46 | skarve | 3 | 3 | 555.16 |
| terrio-cog | 108.19 | 8.46 | exact-raster | 10 | 10 | 47.69 |
| terrio-cog | 108.19 | 8.46 | terrio | 6 | 6 | 149.83 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 63.06 | — | 2.416 [2.264, 2.517] | 2.222 [2.164, 2.288] | 178.3 | 97.9 | 14.77 | ok |
| skarve-skv (P) | 26.21 | 0.414 [0.397, 0.442] | — | 0.915 [0.905, 0.968] | 41.9 | 59.3 | 14.88 | ok |
| exact-feature | 113.14 | 1.805 [1.765, 1.880] | 4.365 [4.254, 4.511] | 4.041 [3.904, 4.175] | 113.2 | 124.2 | 84.37 | ok |
| exact-raster | 78.51 | 1.235 [1.223, 1.318] | 2.977 [2.868, 3.159] | 2.757 [2.709, 2.959] | 122.9 | 144.6 | 84.25 | ok |
| gdal-feature | 100.57 | 1.637 [1.554, 1.661] | 3.810 [3.760, 3.989] | 3.539 [3.453, 3.750] | 100.5 | 131.7 | 80.36 | ok |
| gdal-raster | 96.74 | 1.543 [1.480, 1.606] | 3.724 [3.604, 3.800] | 3.399 [3.308, 3.611] | 189.2 | 180.5 | 80.39 | ok |
| terrio | 46.20 | 0.730 [0.680, 0.767] | 1.754 [1.617, 1.841] | 1.632 [1.512, 1.728] | 108.3 | 141.3 | 29.34 | ok |
| eider | — | — | — | — | — | — | — | failed · Round 0 · BinderException Binder Error: zarrs error (array): error parsing metadata for .zarray: invalid value: integer '0', expected a nonzero u64 at line 1 column 42  LINE 4:                        FROM read_geo(?,lon_min:=?,lon_max:=?,lat_min:=?,lat_max:=?)                               |
| eider-cog (P) | 3,253.40 | 51.493 [50.034, 53.851] | 123.486 [121.276, 128.550] | 114.123 [112.621, 118.038] | 8,746.3 | 2,315.6 | 166.44 | ok |
| skarve-cog (P) | 28.43 | 0.450 [0.437, 0.462] | 1.092 [1.033, 1.105] | — | 43.8 | 70.9 | 14.88 | ok |
| exact-feature-cog (P) | 95.93 | 1.512 [1.472, 1.582] | 3.629 [3.532, 3.763] | 3.403 [3.267, 3.596] | 100.8 | 112.7 | 84.44 | ok |
| exact-raster-cog (P) | 70.56 | 1.149 [1.093, 1.172] | 2.752 [2.585, 2.787] | 2.533 [2.471, 2.609] | 99.5 | 112.4 | 84.31 | ok |
| gdal-feature-cog (P) | 78.03 | 1.225 [1.188, 1.279] | 2.953 [2.871, 3.044] | 2.737 [2.679, 2.828] | 82.6 | 110.9 | 80.30 | ok |
| gdal-raster-cog (P) | 82.32 | 1.328 [1.272, 1.361] | 3.179 [3.064, 3.267] | 2.906 [2.865, 3.077] | 152.3 | 148.3 | 80.16 | ok |
| terrio-cog (P) | 31.21 | 0.486 [0.477, 0.538] | 1.185 [1.150, 1.238] | 1.092 [1.049, 1.171] | 102.7 | 123.8 | 29.25 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 230.87 | 8.50 | skarve | 7 | 7 | 242.68 |
| skarve-skv | 230.87 | 8.50 | terrio | 12 | 12 | 22.77 |
| eider-cog | 108.19 | 8.46 | skarve | no finite | none | -41,381.38 |
| eider-cog | 108.19 | 8.46 | terrio | no finite | none | -41,601.30 |
| skarve-cog | 108.19 | 8.46 | skarve | 4 | 4 | 341.60 |
| skarve-cog | 108.19 | 8.46 | terrio | 7 | 7 | 121.68 |
| exact-feature-cog | 108.19 | 8.46 | skarve | no finite | none | -543.21 |
| exact-feature-cog | 108.19 | 8.46 | terrio | no finite | none | -763.12 |
| exact-feature-cog | 108.19 | 8.46 | exact-feature | 7 | 6 | 130.60 |
| exact-raster-cog | 108.19 | 8.46 | skarve | no finite | none | -218.00 |
| exact-raster-cog | 108.19 | 8.46 | terrio | no finite | none | -437.91 |
| exact-raster-cog | 108.19 | 8.46 | exact-raster | 14 | none | -2.60 |
| gdal-feature-cog | 108.19 | 8.46 | skarve | no finite | none | -297.81 |
| gdal-feature-cog | 108.19 | 8.46 | terrio | no finite | none | -517.72 |
| gdal-feature-cog | 108.19 | 8.46 | gdal-feature | 5 | 5 | 197.62 |
| gdal-raster-cog | 108.19 | 8.46 | skarve | no finite | none | -368.83 |
| gdal-raster-cog | 108.19 | 8.46 | terrio | no finite | none | -588.75 |
| gdal-raster-cog | 108.19 | 8.46 | gdal-raster | 8 | 8 | 73.92 |
| terrio-cog | 108.19 | 8.46 | skarve | 4 | 4 | 301.18 |
| terrio-cog | 108.19 | 8.46 | terrio | 8 | 8 | 81.26 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.63 | — | 0.971 [0.880, 1.050] | 1.023 [0.904, 1.062] | 53.9 | 60.9 | 14.88 | ok |
| skarve-skv (P) | 26.08 | 1.030 [0.953, 1.136] | — | 1.026 [0.902, 1.199] | 55.1 | 61.8 | 14.77 | ok |
| exact-feature | 49.77 | 2.011 [1.764, 2.029] | 1.937 [1.735, 2.092] | 1.934 [1.818, 2.125] | 49.8 | 95.3 | 84.32 | ok |
| exact-raster | 42.62 | 1.717 [1.492, 1.754] | 1.662 [1.486, 1.747] | 1.585 [1.548, 1.817] | 42.6 | 98.2 | 84.41 | ok |
| gdal-feature | 28.70 | 1.148 [1.060, 1.193] | 1.082 [1.008, 1.198] | 1.096 [1.043, 1.231] | 28.7 | 93.7 | 80.30 | ok |
| gdal-raster | 29.40 | 1.188 [1.048, 1.210] | 1.153 [1.034, 1.211] | 1.124 [1.067, 1.256] | 29.4 | 96.2 | 80.14 | ok |
| terrio | 38.81 | 1.563 [1.412, 1.596] | 1.503 [1.379, 1.627] | 1.545 [1.376, 1.670] | 132.7 | 89.2 | 29.24 | ok |
| eider | — | — | — | — | — | — | — | unsupported · Round 0 · BinderException Binder Error: unsupported BitsPerSample 310  LINE 4:                        FROM read_geo(?,lon_min:=?,lon_max:=?,lat_min:=?,lat_max:=?)                                     ^ |
| eider-cog (P) | 1,155.81 | 46.927 [40.801, 47.750] | 43.598 [40.368, 48.446] | 44.200 [41.748, 49.341] | 2,287.4 | 499.5 | 166.36 | ok |
| skarve-cog (P) | 26.16 | 0.977 [0.942, 1.107] | 0.974 [0.834, 1.109] | — | 54.7 | 61.3 | 14.79 | ok |
| exact-feature-cog (P) | 50.19 | 2.026 [1.818, 2.063] | 1.864 [1.757, 2.024] | 1.831 [1.795, 2.184] | 50.2 | 95.3 | 84.29 | ok |
| exact-raster-cog (P) | 43.17 | 1.742 [1.536, 1.785] | 1.637 [1.528, 1.794] | 1.642 [1.557, 1.866] | 43.2 | 98.2 | 84.33 | ok |
| gdal-feature-cog (P) | 28.73 | 1.161 [1.034, 1.190] | 1.124 [1.010, 1.189] | 1.091 [1.049, 1.227] | 28.7 | 93.4 | 80.02 | ok |
| gdal-raster-cog (P) | 29.54 | 1.183 [1.060, 1.221] | 1.127 [1.042, 1.216] | 1.127 [1.047, 1.267] | 29.5 | 96.5 | 80.29 | ok |
| terrio-cog (P) | 38.02 | 1.530 [1.377, 1.587] | 1.432 [1.330, 1.556] | 1.454 [1.390, 1.616] | 129.7 | 89.2 | 29.22 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.45 | 0.12 | skarve | no finite | none | -17.61 |
| skarve-skv | 6.45 | 0.12 | gdal-feature | 3 | 2 | 24.29 |
| eider-cog | 12.26 | 0.09 | skarve | no finite | none | -14,691.78 |
| eider-cog | 12.26 | 0.09 | gdal-feature | no finite | none | -14,649.89 |
| skarve-cog | 12.26 | 0.09 | skarve | no finite | none | -13.50 |
| skarve-cog | 12.26 | 0.09 | gdal-feature | 5 | 5 | 28.40 |
| exact-feature-cog | 12.26 | 0.09 | skarve | no finite | none | -329.34 |
| exact-feature-cog | 12.26 | 0.09 | gdal-feature | no finite | none | -287.44 |
| exact-feature-cog | 12.26 | 0.09 | exact-feature | no finite | none | -13.17 |
| exact-raster-cog | 12.26 | 0.09 | skarve | no finite | none | -240.73 |
| exact-raster-cog | 12.26 | 0.09 | gdal-feature | no finite | none | -198.83 |
| exact-raster-cog | 12.26 | 0.09 | exact-raster | no finite | none | -21.06 |
| gdal-feature-cog | 12.26 | 0.09 | skarve | no finite | none | -54.59 |
| gdal-feature-cog | 12.26 | 0.09 | gdal-feature | no finite | none | -12.69 |
| gdal-raster-cog | 12.26 | 0.09 | skarve | no finite | none | -65.15 |
| gdal-raster-cog | 12.26 | 0.09 | gdal-feature | no finite | none | -23.25 |
| gdal-raster-cog | 12.26 | 0.09 | gdal-raster | no finite | none | -13.77 |
| terrio-cog | 12.26 | 0.09 | skarve | no finite | none | -174.07 |
| terrio-cog | 12.26 | 0.09 | gdal-feature | no finite | none | -132.17 |
| terrio-cog | 12.26 | 0.09 | terrio | 16 | 11 | 0.28 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 121.27 | — | 5.649 [5.342, 5.742] | 5.626 [5.385, 5.825] | 419.0 | 109.0 | 14.75 | ok |
| skarve-skv (P) | 21.60 | 0.177 [0.174, 0.187] | — | 0.994 [0.969, 1.038] | 66.7 | 61.9 | 14.75 | ok |
| exact-feature | 290.12 | 2.411 [2.343, 2.538] | 13.574 [13.256, 13.729] | 13.598 [13.185, 13.821] | 290.7 | 136.8 | 84.14 | ok |
| exact-raster | 215.29 | 1.783 [1.719, 1.881] | 10.003 [9.584, 10.165] | 9.942 [9.470, 10.124] | 261.0 | 162.9 | 84.35 | ok |
| gdal-feature | 191.26 | 1.594 [1.517, 1.636] | 8.889 [8.600, 9.055] | 8.781 [8.653, 9.075] | 190.3 | 142.5 | 80.24 | ok |
| gdal-raster | 185.82 | 1.551 [1.509, 1.604] | 8.620 [8.387, 8.905] | 8.608 [8.486, 8.863] | 288.7 | 180.8 | 80.38 | ok |
| terrio | 50.16 | 0.417 [0.402, 0.441] | 2.356 [2.269, 2.469] | 2.296 [2.206, 2.473] | 124.9 | 154.1 | 29.22 | ok |
| eider | — | — | — | — | — | — | — | failed · Round 0 · BinderException Binder Error: zarrs error (array): error parsing metadata for .zarray: invalid value: integer '0', expected a nonzero u64 at line 1 column 42  LINE 4:                        FROM read_geo(?,lon_min:=?,lon_max:=?,lat_min:=?,lat_max:=?)                               |
| eider-cog (P) | 2,722.79 | 22.371 [22.039, 23.471] | 126.166 [124.647, 129.597] | 127.512 [122.907, 131.284] | 9,157.2 | 3,269.1 | 166.32 | ok |
| skarve-cog (P) | 21.71 | 0.178 [0.172, 0.186] | 1.006 [0.963, 1.032] | — | 65.8 | 73.3 | 14.87 | ok |
| exact-feature-cog (P) | 298.49 | 2.443 [2.411, 2.601] | 13.893 [13.583, 14.094] | 13.666 [13.349, 14.100] | 301.7 | 116.7 | 84.16 | ok |
| exact-raster-cog (P) | 207.47 | 1.699 [1.653, 1.775] | 9.689 [9.441, 9.821] | 9.557 [9.429, 9.800] | 236.2 | 130.7 | 84.16 | ok |
| gdal-feature-cog (P) | 195.56 | 1.620 [1.584, 1.641] | 9.034 [8.825, 9.269] | 9.019 [8.628, 9.249] | 197.2 | 113.1 | 80.20 | ok |
| gdal-raster-cog (P) | 173.04 | 1.439 [1.395, 1.503] | 8.062 [7.786, 8.192] | 7.994 [7.625, 8.379] | 250.3 | 148.7 | 80.17 | ok |
| terrio-cog (P) | 40.62 | 0.336 [0.333, 0.348] | 1.898 [1.797, 1.949] | 1.870 [1.814, 1.937] | 123.1 | 137.4 | 29.23 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 230.87 | 8.50 | skarve | 3 | 3 | 1,052.87 |
| skarve-skv | 230.87 | 8.50 | terrio | 9 | 8 | 147.77 |
| eider-cog | 108.19 | 8.46 | skarve | no finite | none | -34,056.56 |
| eider-cog | 108.19 | 8.46 | terrio | no finite | none | -34,961.67 |
| skarve-cog | 108.19 | 8.46 | skarve | 2 | 2 | 1,173.78 |
| skarve-cog | 108.19 | 8.46 | terrio | 4 | 4 | 268.68 |
| exact-feature-cog | 108.19 | 8.46 | skarve | no finite | none | -2,410.83 |
| exact-feature-cog | 108.19 | 8.46 | terrio | no finite | none | -3,315.94 |
| exact-feature-cog | 108.19 | 8.46 | exact-feature | no finite | none | -172.46 |
| exact-raster-cog | 108.19 | 8.46 | skarve | no finite | none | -1,245.28 |
| exact-raster-cog | 108.19 | 8.46 | terrio | no finite | none | -2,150.38 |
| exact-raster-cog | 108.19 | 8.46 | exact-raster | 14 | none | -23.25 |
| gdal-feature-cog | 108.19 | 8.46 | skarve | no finite | none | -1,062.02 |
| gdal-feature-cog | 108.19 | 8.46 | terrio | no finite | none | -1,967.12 |
| gdal-feature-cog | 108.19 | 8.46 | gdal-feature | no finite | none | -146.52 |
| gdal-raster-cog | 108.19 | 8.46 | skarve | no finite | none | -796.98 |
| gdal-raster-cog | 108.19 | 8.46 | terrio | no finite | none | -1,702.08 |
| gdal-raster-cog | 108.19 | 8.46 | gdal-raster | 9 | 10 | 59.84 |
| terrio-cog | 108.19 | 8.46 | skarve | 2 | 2 | 928.64 |
| terrio-cog | 108.19 | 8.46 | terrio | 12 | 11 | 23.53 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 31.38 | — | 1.506 [1.442, 1.580] | 1.543 [1.472, 1.565] | 104.7 | 87.5 | 14.88 | ok |
| skarve-skv (P) | 20.70 | 0.664 [0.633, 0.694] | — | 1.001 [0.973, 1.072] | 62.9 | 63.4 | 14.88 | ok |
| exact-feature | 267.38 | 8.493 [8.242, 8.799] | 12.968 [12.235, 13.179] | 13.114 [12.865, 13.174] | 267.9 | 136.5 | 84.36 | ok |
| exact-raster | 170.25 | 5.400 [5.249, 5.661] | 8.208 [7.793, 8.531] | 8.336 [8.116, 8.502] | 197.8 | 147.5 | 84.30 | ok |
| gdal-feature | 85.38 | 2.710 [2.654, 3.074] | 4.124 [3.858, 4.645] | 4.196 [4.019, 4.639] | 86.7 | 126.8 | 80.13 | ok |
| gdal-raster | 69.43 | 2.241 [2.175, 2.287] | 3.370 [3.275, 3.451] | 3.379 [3.331, 3.529] | 145.3 | 167.5 | 80.24 | ok |
| terrio | 55.25 | 1.769 [1.731, 1.842] | 2.668 [2.573, 2.780] | 2.690 [2.645, 2.748] | 159.0 | 167.2 | 29.34 | ok |
| eider | — | — | — | — | — | — | — | failed · Round 0 · BinderException Binder Error: zarrs error (array): error parsing metadata for .zarray: invalid value: integer '0', expected a nonzero u64 at line 1 column 50  LINE 4:                        FROM read_geo(?,lon_min:=?,lon_max:=?,lat_min:=?,lat_max:=?)                               |
| eider-cog (P) | 757.67 | 24.284 [23.017, 24.906] | 36.565 [34.548, 37.371] | 36.928 [35.616, 37.381] | 2,037.1 | 1,016.2 | 166.45 | ok |
| skarve-cog (P) | 20.56 | 0.648 [0.639, 0.679] | 0.999 [0.933, 1.028] | — | 62.1 | 79.7 | 14.76 | ok |
| exact-feature-cog (P) | 275.92 | 8.783 [8.529, 9.112] | 13.262 [12.762, 13.919] | 13.495 [13.160, 13.857] | 277.3 | 124.7 | 84.18 | ok |
| exact-raster-cog (P) | 167.78 | 5.263 [5.145, 5.533] | 8.004 [7.635, 8.314] | 8.147 [8.024, 8.265] | 185.3 | 143.1 | 84.32 | ok |
| gdal-feature-cog (P) | 108.01 | 3.428 [3.126, 3.647] | 5.104 [4.794, 5.432] | 5.214 [4.824, 5.542] | 106.7 | 120.4 | 80.19 | ok |
| gdal-raster-cog (P) | 67.31 | 2.158 [2.095, 2.193] | 3.249 [3.141, 3.355] | 3.256 [3.229, 3.340] | 127.6 | 162.8 | 80.14 | ok |
| terrio-cog (P) | 52.75 | 1.711 [1.631, 1.750] | 2.576 [2.486, 2.609] | 2.577 [2.517, 2.686] | 161.9 | 154.3 | 29.23 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 74.82 | 2.21 | skarve | 8 | 8 | 62.07 |
| skarve-skv | 74.82 | 2.21 | terrio | 3 | 3 | 378.95 |
| eider-cog | 60.63 | 2.10 | skarve | no finite | none | -9,480.29 |
| eider-cog | 60.63 | 2.10 | terrio | no finite | none | -9,163.41 |
| skarve-cog | 60.63 | 2.10 | skarve | 6 | 6 | 79.72 |
| skarve-cog | 60.63 | 2.10 | terrio | 2 | 2 | 396.60 |
| exact-feature-cog | 60.63 | 2.10 | skarve | no finite | none | -3,250.03 |
| exact-feature-cog | 60.63 | 2.10 | terrio | no finite | none | -2,933.15 |
| exact-feature-cog | 60.63 | 2.10 | exact-feature | no finite | none | -181.18 |
| exact-raster-cog | 60.63 | 2.10 | skarve | no finite | none | -1,818.32 |
| exact-raster-cog | 60.63 | 2.10 | terrio | no finite | none | -1,501.44 |
| exact-raster-cog | 60.63 | 2.10 | exact-raster | 25 | none | -15.76 |
| gdal-feature-cog | 60.63 | 2.10 | skarve | no finite | none | -1,032.60 |
| gdal-feature-cog | 60.63 | 2.10 | terrio | no finite | none | -715.72 |
| gdal-feature-cog | 60.63 | 2.10 | gdal-feature | no finite | none | -293.71 |
| gdal-raster-cog | 60.63 | 2.10 | skarve | no finite | none | -526.22 |
| gdal-raster-cog | 60.63 | 2.10 | terrio | no finite | none | -209.34 |
| gdal-raster-cog | 60.63 | 2.10 | gdal-raster | 29 | none | -26.37 |
| terrio-cog | 60.63 | 2.10 | skarve | no finite | none | -343.71 |
| terrio-cog | 60.63 | 2.10 | terrio | 25 | none | -26.83 |

## Converting the original TIFF · [tiles](../data/rc/public/tiles/measured/tiles)

AMD EPYC 9V45 96-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/63fdf0adbb2d4a24bdf60de32f6a5835ae97e8cc)

[Workflow 52089020135](https://github.com/FlorentCf/skarve/actions/runs/52089020135) · [Measured build and worker](../data/rc/public/tiles/receipt.json)

The original TIFF is the common starting file. The -cog suffix denotes the costed conversion to a lossless tiled COG. SKV is also compiled from the original file.

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.82 | — | 7.976 [7.760, 8.484] | 8.904 [8.604, 9.125] | 20.2 | 56.5 | 14.87 | ok |
| skarve-skv (P) | 2.47 | 0.125 [0.118, 0.129] | — | 1.096 [1.028, 1.167] | 2.8 | 50.6 | 14.86 | ok |
| exact-feature | 11.23 | 0.564 [0.558, 0.574] | 4.474 [4.396, 4.882] | 5.125 [4.811, 5.191] | 11.2 | 97.9 | 84.54 | ok |
| exact-raster | 16.94 | 0.857 [0.840, 0.868] | 6.767 [6.646, 7.312] | 7.628 [7.346, 7.888] | 49.7 | 142.2 | 84.41 | ok |
| gdal-feature | 11.38 | 0.573 [0.567, 0.577] | 4.605 [4.466, 4.696] | 5.119 [4.929, 5.251] | 11.4 | 97.6 | 80.51 | ok |
| gdal-raster | 43.70 | 2.162 [2.019, 2.339] | 17.648 [16.118, 18.678] | 19.198 [18.139, 20.439] | 125.8 | 178.2 | 80.33 | ok |
| terrio | 8.81 | 0.443 [0.399, 0.449] | 3.472 [3.196, 3.640] | 3.829 [3.615, 4.001] | 10.7 | 80.2 | 29.38 | ok |
| cogzilla | 14.01 | 0.708 [0.693, 0.716] | 5.645 [5.520, 5.796] | 6.185 [6.033, 6.442] | 14.3 | 253.1 | 206.61 | ok |
| skarve-cog (P) | 2.22 | 0.112 [0.110, 0.116] | 0.913 [0.857, 0.973] | — | 2.6 | 50.7 | 14.97 | ok |
| exact-feature-cog (P) | 3.66 | 0.181 [0.176, 0.193] | 1.482 [1.430, 1.563] | 1.619 [1.560, 1.716] | 3.7 | 91.8 | 84.39 | ok |
| exact-raster-cog (P) | 12.37 | 0.621 [0.600, 0.640] | 5.060 [4.832, 5.184] | 5.467 [5.328, 5.710] | 37.5 | 110.5 | 84.55 | ok |
| gdal-feature-cog (P) | 3.69 | 0.185 [0.178, 0.196] | 1.460 [1.428, 1.610] | 1.649 [1.457, 1.780] | 3.7 | 91.5 | 80.36 | ok |
| gdal-raster-cog (P) | 37.31 | 1.849 [1.689, 1.894] | 14.586 [13.663, 15.559] | 16.024 [15.166, 16.687] | 105.4 | 146.1 | 80.18 | ok |
| terrio-cog (P) | 2.52 | 0.125 [0.120, 0.132] | 1.022 [0.957, 1.038] | 1.107 [1.049, 1.164] | 4.4 | 69.2 | 29.45 | ok |
| cogzilla-cog (P) | 4.81 | 0.239 [0.233, 0.249] | 1.923 [1.888, 2.006] | 2.164 [2.035, 2.207] | 5.1 | 243.8 | 206.54 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 13 | 13 | 13.89 |
| skarve-skv | 214.03 | 8.50 | terrio | 34 | none | -132.84 |
| skarve-cog | 99.94 | 8.46 | skarve | 6 | 6 | 130.79 |
| skarve-cog | 99.94 | 8.46 | terrio | 16 | none | -15.94 |
| exact-feature-cog | 99.94 | 8.46 | skarve | 7 | 7 | 112.39 |
| exact-feature-cog | 99.94 | 8.46 | terrio | 20 | none | -34.34 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 14 | 13 | 0.30 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 14 | none | -1.45 |
| exact-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -148.18 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 22 | none | -37.63 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 7 | 7 | 111.92 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | 20 | none | -34.81 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 14 | 13 | 1.73 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | no finite | none | -309.16 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -455.89 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 16 | none | -3.70 |
| terrio-cog | 99.94 | 8.46 | skarve | 6 | 6 | 127.54 |
| terrio-cog | 99.94 | 8.46 | terrio | 16 | none | -19.19 |
| cogzilla-cog | 99.94 | 8.46 | skarve | 7 | 7 | 97.94 |
| cogzilla-cog | 99.94 | 8.46 | terrio | 26 | none | -48.79 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 11 | 11 | 20.34 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.78 | — | 8.778 [8.182, 9.001] | 9.038 [8.782, 9.816] | 19.7 | 63.1 | 14.97 | ok |
| skarve-skv (P) | 2.28 | 0.114 [0.111, 0.122] | — | 1.044 [1.004, 1.109] | 2.3 | 51.1 | 14.86 | ok |
| exact-feature | 11.32 | 0.565 [0.550, 0.589] | 4.956 [4.681, 5.154] | 5.202 [4.980, 5.446] | 11.3 | 97.7 | 84.34 | ok |
| exact-raster | 46.52 | 2.228 [1.768, 2.451] | 19.717 [15.520, 21.621] | 19.798 [15.995, 23.132] | 46.5 | 133.9 | 84.36 | ok |
| gdal-feature | 11.39 | 0.573 [0.566, 0.590] | 5.057 [4.673, 5.174] | 5.262 [5.071, 5.559] | 11.4 | 97.3 | 80.23 | ok |
| gdal-raster | 74.43 | 3.679 [3.492, 3.846] | 32.714 [29.064, 33.577] | 33.336 [31.722, 35.000] | 74.3 | 171.6 | 80.38 | ok |
| terrio | 8.04 | 0.385 [0.375, 0.475] | 3.583 [3.171, 4.061] | 3.790 [3.335, 4.237] | 8.0 | 88.1 | 29.44 | ok |
| cogzilla | 14.18 | 0.710 [0.700, 0.724] | 6.286 [5.735, 6.376] | 6.471 [6.199, 6.726] | 14.1 | 253.2 | 206.64 | ok |
| skarve-cog (P) | 2.20 | 0.111 [0.102, 0.114] | 0.958 [0.901, 0.996] | — | 2.2 | 50.9 | 14.96 | ok |
| exact-feature-cog (P) | 3.67 | 0.186 [0.169, 0.193] | 1.565 [1.460, 1.703] | 1.685 [1.542, 1.762] | 3.6 | 91.8 | 84.44 | ok |
| exact-raster-cog (P) | 37.44 | 1.883 [1.844, 1.909] | 16.527 [15.395, 16.734] | 16.934 [16.534, 17.903] | 37.4 | 127.2 | 84.38 | ok |
| gdal-feature-cog (P) | 3.78 | 0.191 [0.161, 0.200] | 1.662 [1.462, 1.726] | 1.759 [1.516, 1.785] | 3.8 | 91.4 | 80.38 | ok |
| gdal-raster-cog (P) | 61.12 | 2.940 [2.381, 3.193] | 25.351 [22.407, 27.303] | 26.992 [23.705, 28.748] | 61.1 | 179.0 | 80.38 | ok |
| terrio-cog (P) | 2.00 | 0.099 [0.092, 0.102] | 0.870 [0.778, 0.910] | 0.904 [0.821, 0.936] | 2.0 | 68.9 | 29.32 | ok |
| cogzilla-cog (P) | 4.72 | 0.236 [0.215, 0.241] | 2.028 [1.908, 2.115] | 2.140 [2.047, 2.214] | 4.7 | 243.7 | 206.55 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 358.14 | 8.50 | skarve | 21 | none | -126.22 |
| skarve-skv | 358.14 | 8.50 | terrio | 63 | none | -278.65 |
| skarve-cog | 214.41 | 8.46 | skarve | 13 | 12 | 18.99 |
| skarve-cog | 214.41 | 8.46 | terrio | 37 | none | -133.44 |
| exact-feature-cog | 214.41 | 8.46 | skarve | 14 | 13 | 0.14 |
| exact-feature-cog | 214.41 | 8.46 | terrio | 50 | none | -152.30 |
| exact-feature-cog | 214.41 | 8.46 | exact-feature | 29 | none | -112.94 |
| exact-raster-cog | 214.41 | 8.46 | skarve | no finite | none | -438.31 |
| exact-raster-cog | 214.41 | 8.46 | terrio | no finite | none | -590.75 |
| exact-raster-cog | 214.41 | 8.46 | exact-raster | 24 | none | -137.79 |
| gdal-feature-cog | 214.41 | 8.46 | skarve | 14 | none | -0.96 |
| gdal-feature-cog | 214.41 | 8.46 | terrio | 51 | none | -153.40 |
| gdal-feature-cog | 214.41 | 8.46 | gdal-feature | 29 | none | -112.52 |
| gdal-raster-cog | 214.41 | 8.46 | skarve | no finite | none | -703.21 |
| gdal-raster-cog | 214.41 | 8.46 | terrio | no finite | none | -855.65 |
| gdal-raster-cog | 214.41 | 8.46 | gdal-raster | 17 | none | -7.55 |
| terrio-cog | 214.41 | 8.46 | skarve | 13 | 12 | 22.17 |
| terrio-cog | 214.41 | 8.46 | terrio | 36 | none | -130.26 |
| cogzilla-cog | 214.41 | 8.46 | skarve | 15 | none | -13.16 |
| cogzilla-cog | 214.41 | 8.46 | terrio | 65 | none | -165.59 |
| cogzilla-cog | 214.41 | 8.46 | cogzilla | 23 | none | -90.68 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.35 | — | 12.824 [12.664, 13.170] | 11.211 [10.826, 11.253] | 67.8 | 67.3 | 14.88 | ok |
| skarve-skv (P) | 5.26 | 0.078 [0.076, 0.079] | — | 0.866 [0.839, 0.888] | 5.6 | 51.1 | 14.97 | ok |
| exact-feature | 21.96 | 0.328 [0.323, 0.345] | 4.249 [4.131, 4.499] | 3.684 [3.584, 3.879] | 43.1 | 127.1 | 84.29 | ok |
| exact-raster | 22.93 | 0.338 [0.335, 0.353] | 4.396 [4.284, 4.559] | 3.806 [3.768, 3.879] | 56.1 | 151.6 | 84.39 | ok |
| gdal-feature | 21.27 | 0.316 [0.311, 0.321] | 4.055 [3.961, 4.255] | 3.551 [3.473, 3.585] | 42.4 | 131.6 | 80.48 | ok |
| gdal-raster | 49.59 | 0.735 [0.725, 0.767] | 9.497 [9.072, 9.799] | 8.222 [8.029, 8.444] | 132.6 | 180.5 | 80.14 | ok |
| terrio | 23.36 | 0.346 [0.343, 0.393] | 4.523 [4.364, 5.048] | 3.875 [3.813, 4.258] | 31.9 | 110.6 | 29.44 | ok |
| cogzilla | 39.70 | 0.594 [0.584, 0.601] | 7.643 [7.459, 7.928] | 6.598 [6.444, 6.775] | 63.8 | 345.3 | 206.63 | ok |
| skarve-cog (P) | 6.04 | 0.089 [0.089, 0.092] | 1.155 [1.126, 1.192] | — | 6.4 | 53.4 | 14.97 | ok |
| exact-feature-cog (P) | 10.66 | 0.159 [0.157, 0.163] | 2.057 [2.005, 2.126] | 1.793 [1.727, 1.816] | 14.1 | 104.9 | 84.43 | ok |
| exact-raster-cog (P) | 18.21 | 0.270 [0.269, 0.274] | 3.470 [3.448, 3.608] | 3.022 [2.980, 3.108] | 43.7 | 116.9 | 84.38 | ok |
| gdal-feature-cog (P) | 9.90 | 0.147 [0.145, 0.149] | 1.896 [1.849, 1.995] | 1.658 [1.600, 1.707] | 13.8 | 107.8 | 80.36 | ok |
| gdal-raster-cog (P) | 41.76 | 0.621 [0.610, 0.635] | 8.014 [7.785, 8.473] | 7.003 [6.717, 7.115] | 112.0 | 148.3 | 80.39 | ok |
| terrio-cog (P) | 8.93 | 0.133 [0.131, 0.138] | 1.749 [1.663, 1.800] | 1.486 [1.440, 1.577] | 14.1 | 80.3 | 29.37 | ok |
| cogzilla-cog (P) | 25.34 | 0.378 [0.373, 0.396] | 4.887 [4.817, 5.076] | 4.255 [4.144, 4.304] | 28.6 | 279.5 | 206.52 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 4 | 4 | 593.32 |
| skarve-skv | 214.03 | 8.50 | gdal-feature | 14 | none | -0.58 |
| skarve-cog | 99.94 | 8.46 | skarve | 2 | 2 | 696.32 |
| skarve-cog | 99.94 | 8.46 | gdal-feature | 7 | 7 | 102.42 |
| exact-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 634.77 |
| exact-feature-cog | 99.94 | 8.46 | gdal-feature | 10 | 10 | 40.88 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 9 | 9 | 54.82 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 3 | 3 | 534.96 |
| exact-raster-cog | 99.94 | 8.46 | gdal-feature | 33 | none | -58.94 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 22 | none | -32.97 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 643.40 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 9 | 9 | 49.51 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | 4 | 5 | 219.10 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-feature | no finite | none | -374.80 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 13 | none | -2.38 |
| terrio-cog | 99.94 | 8.46 | skarve | 2 | 2 | 657.32 |
| terrio-cog | 99.94 | 8.46 | gdal-feature | 9 | 8 | 63.42 |
| terrio-cog | 99.94 | 8.46 | terrio | 7 | 7 | 98.03 |
| cogzilla-cog | 99.94 | 8.46 | skarve | 3 | 3 | 439.55 |
| cogzilla-cog | 99.94 | 8.46 | gdal-feature | no finite | none | -154.35 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 7 | 7 | 87.43 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.87 | — | 12.762 [12.461, 13.004] | 11.255 [10.869, 11.604] | 66.9 | 67.6 | 14.85 | ok |
| skarve-skv (P) | 5.24 | 0.078 [0.077, 0.080] | — | 0.880 [0.859, 0.921] | 5.2 | 51.5 | 14.86 | ok |
| exact-feature | 40.07 | 0.604 [0.597, 0.620] | 7.710 [7.638, 7.994] | 6.814 [6.746, 6.939] | 40.0 | 109.4 | 84.14 | ok |
| exact-raster | 51.61 | 0.777 [0.628, 0.808] | 10.109 [8.751, 10.290] | 8.780 [7.392, 9.275] | 51.6 | 140.0 | 84.50 | ok |
| gdal-feature | 40.50 | 0.607 [0.595, 0.615] | 7.740 [7.577, 7.967] | 6.845 [6.602, 7.060] | 40.4 | 114.9 | 80.47 | ok |
| gdal-raster | 80.61 | 1.203 [1.170, 1.219] | 15.307 [14.914, 15.839] | 13.584 [13.183, 13.946] | 80.1 | 172.2 | 80.31 | ok |
| terrio | 28.12 | 0.425 [0.410, 0.447] | 5.455 [5.233, 5.722] | 4.778 [4.643, 5.104] | 28.1 | 97.9 | 29.45 | ok |
| cogzilla | 53.23 | 0.794 [0.757, 0.842] | 10.228 [9.651, 10.661] | 9.016 [8.772, 9.425] | 53.2 | 305.9 | 206.48 | ok |
| skarve-cog (P) | 5.88 | 0.089 [0.086, 0.092] | 1.136 [1.085, 1.165] | — | 5.9 | 53.3 | 14.87 | ok |
| exact-feature-cog (P) | 12.22 | 0.183 [0.179, 0.188] | 2.367 [2.267, 2.429] | 2.090 [2.034, 2.126] | 12.2 | 98.6 | 84.23 | ok |
| exact-raster-cog (P) | 33.07 | 0.494 [0.487, 0.505] | 6.399 [6.116, 6.740] | 5.664 [5.480, 5.896] | 33.0 | 129.1 | 84.30 | ok |
| gdal-feature-cog (P) | 11.54 | 0.172 [0.170, 0.179] | 2.260 [2.148, 2.317] | 2.000 [1.905, 2.050] | 11.5 | 103.4 | 80.39 | ok |
| gdal-raster-cog (P) | 52.46 | 0.782 [0.763, 0.798] | 9.985 [9.741, 10.513] | 8.805 [8.459, 9.156] | 52.4 | 183.2 | 80.43 | ok |
| terrio-cog (P) | 9.60 | 0.143 [0.140, 0.156] | 1.911 [1.784, 2.060] | 1.615 [1.575, 1.812] | 9.5 | 80.5 | 29.45 | ok |
| cogzilla-cog (P) | 26.28 | 0.393 [0.385, 0.414] | 5.040 [4.957, 5.310] | 4.433 [4.331, 4.708] | 26.2 | 269.3 | 206.68 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 358.14 | 8.50 | skarve | 6 | 6 | 443.70 |
| skarve-skv | 358.14 | 8.50 | terrio | 16 | none | -50.35 |
| skarve-cog | 214.41 | 8.46 | skarve | 4 | 4 | 577.37 |
| skarve-cog | 214.41 | 8.46 | terrio | 10 | 10 | 83.32 |
| exact-feature-cog | 214.41 | 8.46 | skarve | 4 | 4 | 495.09 |
| exact-feature-cog | 214.41 | 8.46 | terrio | 14 | 13 | 1.04 |
| exact-feature-cog | 214.41 | 8.46 | exact-feature | 8 | 8 | 150.91 |
| exact-raster-cog | 214.41 | 8.46 | skarve | 7 | 7 | 205.16 |
| exact-raster-cog | 214.41 | 8.46 | terrio | no finite | none | -288.89 |
| exact-raster-cog | 214.41 | 8.46 | exact-raster | 12 | none | -10.14 |
| gdal-feature-cog | 214.41 | 8.46 | skarve | 4 | 4 | 500.93 |
| gdal-feature-cog | 214.41 | 8.46 | terrio | 13 | 13 | 6.89 |
| gdal-feature-cog | 214.41 | 8.46 | gdal-feature | 8 | 8 | 158.98 |
| gdal-raster-cog | 214.41 | 8.46 | skarve | 15 | none | -33.37 |
| gdal-raster-cog | 214.41 | 8.46 | terrio | no finite | none | -527.42 |
| gdal-raster-cog | 214.41 | 8.46 | gdal-raster | 8 | 9 | 138.70 |
| terrio-cog | 214.41 | 8.46 | skarve | 4 | 4 | 526.24 |
| terrio-cog | 214.41 | 8.46 | terrio | 12 | 12 | 32.20 |
| cogzilla-cog | 214.41 | 8.46 | skarve | 6 | 6 | 310.97 |
| cogzilla-cog | 214.41 | 8.46 | terrio | 117 | none | -183.08 |
| cogzilla-cog | 214.41 | 8.46 | cogzilla | 8 | 9 | 133.43 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.64 | — | 6.024 [5.856, 6.119] | 5.679 [5.568, 5.738] | 72.0 | 69.1 | 14.96 | ok |
| skarve-skv (P) | 11.90 | 0.166 [0.163, 0.171] | — | 0.941 [0.902, 0.959] | 13.0 | 53.8 | 14.86 | ok |
| exact-feature | 47.94 | 0.670 [0.660, 0.677] | 4.051 [3.919, 4.199] | 3.748 [3.690, 3.860] | 47.9 | 117.2 | 84.40 | ok |
| exact-raster | 30.30 | 0.423 [0.413, 0.439] | 2.527 [2.480, 2.692] | 2.387 [2.318, 2.497] | 63.1 | 143.4 | 84.49 | ok |
| gdal-feature | 42.34 | 0.590 [0.583, 0.602] | 3.600 [3.456, 3.812] | 3.346 [3.283, 3.414] | 42.4 | 120.6 | 80.43 | ok |
| gdal-raster | 53.04 | 0.737 [0.731, 0.747] | 4.464 [4.355, 4.660] | 4.169 [4.105, 4.219] | 128.8 | 179.1 | 80.31 | ok |
| terrio | 35.78 | 0.500 [0.493, 0.551] | 3.044 [2.984, 3.322] | 2.847 [2.765, 3.099] | 57.3 | 113.1 | 29.45 | ok |
| cogzilla | 68.78 | 0.957 [0.950, 0.974] | 5.810 [5.685, 5.947] | 5.451 [5.312, 5.480] | 69.1 | 268.4 | 206.59 | ok |
| skarve-cog (P) | 12.71 | 0.176 [0.174, 0.180] | 1.063 [1.043, 1.109] | — | 13.8 | 56.4 | 14.96 | ok |
| exact-feature-cog (P) | 20.92 | 0.291 [0.289, 0.293] | 1.750 [1.695, 1.792] | 1.639 [1.614, 1.668] | 23.5 | 100.4 | 84.23 | ok |
| exact-raster-cog (P) | 25.62 | 0.356 [0.354, 0.366] | 2.162 [2.110, 2.253] | 2.023 [1.992, 2.046] | 50.6 | 111.6 | 84.39 | ok |
| gdal-feature-cog (P) | 20.60 | 0.287 [0.284, 0.293] | 1.722 [1.715, 1.791] | 1.637 [1.594, 1.655] | 23.3 | 100.6 | 80.49 | ok |
| gdal-raster-cog (P) | 45.22 | 0.631 [0.619, 0.648] | 3.786 [3.731, 3.913] | 3.531 [3.471, 3.682] | 108.8 | 147.0 | 80.33 | ok |
| terrio-cog (P) | 24.94 | 0.345 [0.341, 0.355] | 2.104 [2.013, 2.170] | 1.964 [1.897, 2.014] | 45.1 | 85.4 | 29.34 | ok |
| cogzilla-cog (P) | 47.18 | 0.659 [0.650, 0.669] | 3.959 [3.914, 4.026] | 3.728 [3.602, 3.804] | 51.2 | 252.1 | 206.57 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 4 | 4 | 564.82 |
| skarve-skv | 214.03 | 8.50 | exact-raster | 12 | 12 | 29.65 |
| skarve-cog | 99.94 | 8.46 | skarve | 2 | 2 | 667.96 |
| skarve-cog | 99.94 | 8.46 | exact-raster | 6 | 6 | 132.78 |
| exact-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 562.09 |
| exact-feature-cog | 99.94 | 8.46 | exact-raster | 11 | 11 | 26.91 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 4 | 4 | 255.49 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 3 | 3 | 497.91 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 22 | none | -37.27 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 564.34 |
| gdal-feature-cog | 99.94 | 8.46 | exact-raster | 11 | 10 | 29.17 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 5 | 5 | 190.49 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | 4 | 4 | 243.27 |
| gdal-raster-cog | 99.94 | 8.46 | exact-raster | no finite | none | -291.90 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 13 | 13 | 2.35 |
| terrio-cog | 99.94 | 8.46 | skarve | 3 | 3 | 508.88 |
| terrio-cog | 99.94 | 8.46 | exact-raster | 19 | none | -26.30 |
| terrio-cog | 99.94 | 8.46 | terrio | 10 | 8 | 59.01 |
| cogzilla-cog | 99.94 | 8.46 | skarve | 5 | 5 | 220.05 |
| cogzilla-cog | 99.94 | 8.46 | exact-raster | no finite | none | -315.13 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 5 | 5 | 184.96 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 69.61 | — | 5.742 [5.653, 5.836] | 5.532 [5.424, 5.667] | 69.6 | 69.3 | 14.87 | ok |
| skarve-skv (P) | 12.18 | 0.174 [0.171, 0.177] | — | 0.962 [0.945, 0.994] | 12.2 | 53.7 | 14.97 | ok |
| exact-feature | 48.75 | 0.702 [0.681, 0.706] | 4.027 [3.852, 4.122] | 3.827 [3.770, 3.950] | 48.7 | 106.9 | 84.47 | ok |
| exact-raster | 48.53 | 0.697 [0.681, 0.889] | 4.065 [3.873, 5.054] | 3.866 [3.788, 4.787] | 48.5 | 138.1 | 84.39 | ok |
| gdal-feature | 45.29 | 0.653 [0.638, 0.675] | 3.720 [3.529, 3.958] | 3.598 [3.511, 3.824] | 45.2 | 108.0 | 80.39 | ok |
| gdal-raster | 84.38 | 1.219 [1.198, 1.227] | 7.020 [6.889, 7.161] | 6.811 [6.586, 6.870] | 84.3 | 170.9 | 80.22 | ok |
| terrio | 49.59 | 0.716 [0.699, 0.736] | 4.089 [3.992, 4.224] | 3.987 [3.847, 4.090] | 49.5 | 96.6 | 29.44 | ok |
| cogzilla | 72.66 | 1.047 [1.037, 1.053] | 6.025 [5.951, 6.083] | 5.786 [5.670, 5.919] | 72.6 | 266.0 | 206.59 | ok |
| skarve-cog (P) | 12.54 | 0.181 [0.176, 0.184] | 1.040 [1.006, 1.059] | — | 12.5 | 56.5 | 14.87 | ok |
| exact-feature-cog (P) | 21.35 | 0.308 [0.304, 0.313] | 1.761 [1.706, 1.785] | 1.693 [1.674, 1.732] | 21.2 | 96.0 | 84.58 | ok |
| exact-raster-cog (P) | 39.61 | 0.569 [0.565, 0.578] | 3.288 [3.219, 3.338] | 3.175 [3.106, 3.209] | 39.6 | 128.4 | 84.35 | ok |
| gdal-feature-cog (P) | 21.78 | 0.313 [0.306, 0.324] | 1.787 [1.726, 1.867] | 1.737 [1.700, 1.780] | 21.6 | 96.0 | 80.48 | ok |
| gdal-raster-cog (P) | 58.66 | 0.846 [0.833, 0.855] | 4.828 [4.774, 5.063] | 4.719 [4.571, 4.753] | 58.6 | 177.2 | 80.34 | ok |
| terrio-cog (P) | 33.90 | 0.490 [0.486, 0.496] | 2.824 [2.770, 2.880] | 2.741 [2.673, 2.762] | 33.9 | 76.9 | 29.43 | ok |
| cogzilla-cog (P) | 49.31 | 0.708 [0.702, 0.716] | 4.068 [4.018, 4.162] | 3.923 [3.884, 3.999] | 49.2 | 249.3 | 206.44 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 358.14 | 8.50 | skarve | 7 | 7 | 388.42 |
| skarve-skv | 358.14 | 8.50 | gdal-feature | 11 | 11 | 73.86 |
| skarve-cog | 214.41 | 8.46 | skarve | 4 | 4 | 526.87 |
| skarve-cog | 214.41 | 8.46 | gdal-feature | 7 | 7 | 212.31 |
| exact-feature-cog | 214.41 | 8.46 | skarve | 5 | 5 | 411.21 |
| exact-feature-cog | 214.41 | 8.46 | gdal-feature | 9 | 9 | 96.65 |
| exact-feature-cog | 214.41 | 8.46 | exact-feature | 8 | 9 | 133.73 |
| exact-raster-cog | 214.41 | 8.46 | skarve | 8 | 8 | 173.90 |
| exact-raster-cog | 214.41 | 8.46 | gdal-feature | 38 | none | -140.66 |
| exact-raster-cog | 214.41 | 8.46 | exact-raster | 25 | none | -43.29 |
| gdal-feature-cog | 214.41 | 8.46 | skarve | 5 | 5 | 406.52 |
| gdal-feature-cog | 214.41 | 8.46 | gdal-feature | 10 | 10 | 91.95 |
| gdal-raster-cog | 214.41 | 8.46 | skarve | 20 | none | -84.00 |
| gdal-raster-cog | 214.41 | 8.46 | gdal-feature | no finite | none | -398.56 |
| gdal-raster-cog | 214.41 | 8.46 | gdal-raster | 9 | 9 | 110.31 |
| terrio-cog | 214.41 | 8.46 | skarve | 7 | 7 | 246.02 |
| terrio-cog | 214.41 | 8.46 | gdal-feature | 19 | none | -68.54 |
| terrio-cog | 214.41 | 8.46 | terrio | 14 | none | -8.72 |
| cogzilla-cog | 214.41 | 8.46 | skarve | 11 | 11 | 49.61 |
| cogzilla-cog | 214.41 | 8.46 | gdal-feature | no finite | none | -264.95 |
| cogzilla-cog | 214.41 | 8.46 | cogzilla | 10 | 10 | 92.01 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.48 | — | 2.261 [2.203, 2.404] | 2.044 [1.972, 2.127] | 157.1 | 97.7 | 14.87 | ok |
| skarve-skv (P) | 24.99 | 0.442 [0.416, 0.454] | — | 0.880 [0.867, 0.922] | 39.3 | 59.0 | 14.86 | ok |
| exact-feature | 95.95 | 1.691 [1.609, 1.778] | 3.829 [3.799, 3.987] | 3.438 [3.314, 3.602] | 96.2 | 125.9 | 84.48 | ok |
| exact-raster | 67.57 | 1.195 [1.132, 1.230] | 2.710 [2.657, 2.754] | 2.387 [2.351, 2.524] | 100.2 | 144.4 | 84.35 | ok |
| gdal-feature | 86.59 | 1.522 [1.454, 1.575] | 3.464 [3.394, 3.489] | 3.066 [3.002, 3.159] | 87.0 | 130.8 | 80.30 | ok |
| gdal-raster | 80.37 | 1.437 [1.373, 1.468] | 3.243 [3.211, 3.310] | 2.894 [2.805, 3.016] | 157.2 | 180.2 | 80.20 | ok |
| terrio | 33.34 | 0.587 [0.513, 0.620] | 1.318 [1.210, 1.411] | 1.172 [1.091, 1.255] | 84.2 | 130.1 | 29.44 | ok |
| cogzilla | 183.63 | 3.274 [3.058, 3.340] | 7.391 [7.289, 7.460] | 6.496 [6.420, 6.827] | 183.9 | 273.4 | 206.61 | ok |
| skarve-cog (P) | 28.16 | 0.489 [0.470, 0.507] | 1.136 [1.085, 1.153] | — | 41.6 | 71.3 | 14.87 | ok |
| exact-feature-cog (P) | 83.26 | 1.442 [1.393, 1.505] | 3.353 [3.262, 3.364] | 2.939 [2.897, 3.091] | 87.7 | 112.8 | 84.45 | ok |
| exact-raster-cog (P) | 62.56 | 1.105 [1.047, 1.130] | 2.506 [2.474, 2.557] | 2.235 [2.201, 2.292] | 88.2 | 112.4 | 84.35 | ok |
| gdal-feature-cog (P) | 70.13 | 1.242 [1.155, 1.268] | 2.806 [2.764, 2.857] | 2.489 [2.445, 2.589] | 75.3 | 113.0 | 80.32 | ok |
| gdal-raster-cog (P) | 72.86 | 1.290 [1.230, 1.325] | 2.935 [2.877, 2.956] | 2.593 [2.531, 2.709] | 136.8 | 148.2 | 80.35 | ok |
| terrio-cog (P) | 26.67 | 0.475 [0.453, 0.499] | 1.061 [1.040, 1.127] | 0.967 [0.925, 1.009] | 88.2 | 117.1 | 29.35 | ok |
| cogzilla-cog (P) | 164.36 | 2.928 [2.750, 2.980] | 6.624 [6.537, 6.680] | 5.817 [5.737, 6.141] | 173.0 | 267.9 | 206.72 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 7 | 7 | 206.44 |
| skarve-skv | 214.03 | 8.50 | terrio | 26 | none | -110.37 |
| skarve-cog | 99.94 | 8.46 | skarve | 4 | 4 | 281.30 |
| skarve-cog | 99.94 | 8.46 | terrio | 20 | none | -35.50 |
| exact-feature-cog | 99.94 | 8.46 | skarve | no finite | none | -436.51 |
| exact-feature-cog | 99.94 | 8.46 | terrio | no finite | none | -753.31 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 8 | 8 | 78.71 |
| exact-raster-cog | 99.94 | 8.46 | skarve | no finite | none | -170.14 |
| exact-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -486.94 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 20 | none | -35.10 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | no finite | none | -265.64 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | no finite | none | -582.44 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 7 | 7 | 109.62 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | no finite | none | -304.94 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -621.75 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 14 | 13 | 7.36 |
| terrio-cog | 99.94 | 8.46 | skarve | 4 | 4 | 292.86 |
| terrio-cog | 99.94 | 8.46 | terrio | 15 | none | -23.95 |
| cogzilla-cog | 99.94 | 8.46 | skarve | no finite | none | -1,497.96 |
| cogzilla-cog | 99.94 | 8.46 | terrio | no finite | none | -1,814.77 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 6 | 6 | 147.61 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 91.08 | — | 2.623 [2.618, 2.636] | 2.371 [2.357, 2.431] | 91.0 | 77.3 | 14.88 | ok |
| skarve-skv (P) | 34.66 | 0.381 [0.379, 0.382] | — | 0.908 [0.897, 0.913] | 34.6 | 54.7 | 14.97 | ok |
| exact-feature | 98.07 | 1.077 [1.053, 1.090] | 2.809 [2.787, 2.868] | 2.554 [2.507, 2.609] | 98.0 | 119.9 | 84.33 | ok |
| exact-raster | 96.73 | 1.059 [0.950, 1.089] | 2.761 [2.515, 2.852] | 2.508 [2.281, 2.601] | 96.7 | 137.3 | 84.43 | ok |
| gdal-feature | 88.26 | 0.967 [0.961, 0.976] | 2.535 [2.529, 2.568] | 2.304 [2.279, 2.324] | 88.1 | 119.8 | 80.33 | ok |
| gdal-raster | 111.86 | 1.228 [1.172, 1.248] | 3.215 [3.050, 3.270] | 2.938 [2.770, 3.038] | 111.8 | 174.7 | 80.32 | ok |
| terrio | 59.77 | 0.657 [0.626, 0.685] | 1.723 [1.647, 1.795] | 1.575 [1.486, 1.628] | 59.7 | 135.8 | 29.45 | ok |
| cogzilla | 185.67 | 2.036 [2.011, 2.050] | 5.357 [5.300, 5.395] | 4.852 [4.755, 4.909] | 185.5 | 273.9 | 206.48 | ok |
| skarve-cog (P) | 38.40 | 0.422 [0.411, 0.424] | 1.101 [1.096, 1.115] | — | 38.4 | 66.9 | 14.88 | ok |
| exact-feature-cog (P) | 84.81 | 0.931 [0.915, 0.936] | 2.438 [2.401, 2.471] | 2.212 [2.187, 2.241] | 84.6 | 104.9 | 84.20 | ok |
| exact-raster-cog (P) | 77.61 | 0.853 [0.840, 0.859] | 2.235 [2.212, 2.252] | 2.030 [2.007, 2.058] | 77.5 | 129.0 | 84.32 | ok |
| gdal-feature-cog (P) | 65.96 | 0.725 [0.713, 0.729] | 1.903 [1.878, 1.917] | 1.720 [1.702, 1.739] | 65.9 | 105.2 | 80.41 | ok |
| gdal-raster-cog (P) | 105.08 | 1.154 [1.118, 1.160] | 3.023 [2.960, 3.041] | 2.755 [2.660, 2.785] | 103.5 | 181.2 | 80.45 | ok |
| terrio-cog (P) | 65.14 | 0.714 [0.684, 0.722] | 1.878 [1.792, 1.914] | 1.700 [1.652, 1.731] | 65.1 | 115.0 | 29.32 | ok |
| cogzilla-cog (P) | 172.28 | 1.889 [1.871, 1.912] | 4.963 [4.925, 5.007] | 4.512 [4.467, 4.544] | 172.1 | 260.9 | 206.64 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 358.14 | 8.50 | skarve | 7 | 7 | 376.86 |
| skarve-skv | 358.14 | 8.50 | terrio | 15 | none | -30.29 |
| skarve-cog | 214.41 | 8.46 | skarve | 5 | 5 | 474.29 |
| skarve-cog | 214.41 | 8.46 | terrio | 11 | 10 | 67.14 |
| exact-feature-cog | 214.41 | 8.46 | skarve | 35 | none | -129.89 |
| exact-feature-cog | 214.41 | 8.46 | terrio | no finite | none | -537.05 |
| exact-feature-cog | 214.41 | 8.46 | exact-feature | 17 | none | -44.27 |
| exact-raster-cog | 214.41 | 8.46 | skarve | 16 | none | -42.69 |
| exact-raster-cog | 214.41 | 8.46 | terrio | no finite | none | -449.84 |
| exact-raster-cog | 214.41 | 8.46 | exact-raster | 12 | none | -6.14 |
| gdal-feature-cog | 214.41 | 8.46 | skarve | 9 | 9 | 115.35 |
| gdal-feature-cog | 214.41 | 8.46 | terrio | no finite | none | -291.80 |
| gdal-feature-cog | 214.41 | 8.46 | gdal-feature | 10 | 10 | 76.45 |
| gdal-raster-cog | 214.41 | 8.46 | skarve | no finite | none | -386.30 |
| gdal-raster-cog | 214.41 | 8.46 | terrio | no finite | none | -793.45 |
| gdal-raster-cog | 214.41 | 8.46 | gdal-raster | 32 | none | -148.05 |
| terrio-cog | 214.41 | 8.46 | skarve | 9 | 9 | 132.74 |
| terrio-cog | 214.41 | 8.46 | terrio | no finite | none | -274.42 |
| cogzilla-cog | 214.41 | 8.46 | skarve | no finite | none | -1,271.58 |
| cogzilla-cog | 214.41 | 8.46 | terrio | no finite | none | -1,678.73 |
| cogzilla-cog | 214.41 | 8.46 | cogzilla | 17 | none | -44.97 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 103.07 | — | 5.525 [5.260, 5.627] | 4.932 [4.683, 5.035] | 369.6 | 105.4 | 14.87 | ok |
| skarve-skv (P) | 18.60 | 0.181 [0.178, 0.190] | — | 0.879 [0.848, 0.957] | 59.5 | 61.3 | 14.86 | ok |
| exact-feature | 238.28 | 2.301 [2.277, 2.323] | 12.610 [11.965, 13.007] | 11.378 [10.690, 11.584] | 239.6 | 136.1 | 84.59 | ok |
| exact-raster | 194.81 | 1.884 [1.862, 1.899] | 10.343 [9.797, 10.641] | 9.263 [8.501, 9.530] | 227.8 | 163.1 | 84.47 | ok |
| gdal-feature | 165.00 | 1.582 [1.535, 1.621] | 8.634 [8.294, 9.003] | 7.825 [7.270, 8.000] | 167.1 | 143.9 | 80.42 | ok |
| gdal-raster | 165.50 | 1.605 [1.589, 1.617] | 8.777 [8.369, 9.079] | 7.919 [7.386, 8.011] | 247.1 | 181.0 | 80.43 | ok |
| terrio | 36.71 | 0.353 [0.346, 0.398] | 1.983 [1.928, 2.098] | 1.752 [1.664, 1.995] | 99.2 | 150.5 | 29.44 | ok |
| cogzilla | 430.42 | 4.162 [4.110, 4.207] | 22.849 [21.977, 23.466] | 20.385 [19.286, 21.116] | 430.7 | 284.2 | 206.59 | ok |
| skarve-cog (P) | 21.10 | 0.203 [0.199, 0.214] | 1.138 [1.045, 1.179] | — | 61.0 | 73.0 | 14.86 | ok |
| exact-feature-cog (P) | 241.66 | 2.351 [2.308, 2.372] | 12.750 [12.348, 13.299] | 11.540 [10.972, 11.892] | 247.9 | 116.7 | 84.29 | ok |
| exact-raster-cog (P) | 190.44 | 1.837 [1.808, 1.857] | 10.055 [9.680, 10.330] | 9.130 [8.494, 9.266] | 215.2 | 131.0 | 84.35 | ok |
| gdal-feature-cog (P) | 165.60 | 1.603 [1.574, 1.625] | 8.697 [8.293, 9.084] | 7.899 [7.557, 7.977] | 175.2 | 113.9 | 80.59 | ok |
| gdal-raster-cog (P) | 158.43 | 1.535 [1.514, 1.564] | 8.372 [8.110, 8.722] | 7.590 [7.034, 7.787] | 229.1 | 149.0 | 80.39 | ok |
| terrio-cog (P) | 35.94 | 0.346 [0.331, 0.354] | 1.904 [1.774, 1.953] | 1.698 [1.525, 1.759] | 108.8 | 140.3 | 29.44 | ok |
| cogzilla-cog (P) | 417.75 | 4.050 [3.962, 4.078] | 22.073 [21.104, 22.748] | 19.858 [18.611, 20.510] | 420.9 | 276.3 | 206.62 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 3 | 3 | 885.77 |
| skarve-skv | 214.03 | 8.50 | terrio | 12 | 12 | 34.20 |
| skarve-cog | 99.94 | 8.46 | skarve | 2 | 2 | 970.23 |
| skarve-cog | 99.94 | 8.46 | terrio | 7 | 6 | 118.65 |
| exact-feature-cog | 99.94 | 8.46 | skarve | no finite | none | -1,903.29 |
| exact-feature-cog | 99.94 | 8.46 | terrio | no finite | none | -2,754.87 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | no finite | none | -160.69 |
| exact-raster-cog | 99.94 | 8.46 | skarve | no finite | none | -1,216.13 |
| exact-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -2,067.71 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 23 | none | -37.89 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | no finite | none | -904.87 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | no finite | none | -1,756.45 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | no finite | none | -123.95 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | no finite | none | -816.92 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -1,668.49 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 15 | none | -10.86 |
| terrio-cog | 99.94 | 8.46 | skarve | 2 | 2 | 783.34 |
| terrio-cog | 99.94 | 8.46 | terrio | 130 | none | -68.23 |
| cogzilla-cog | 99.94 | 8.46 | skarve | no finite | none | -4,168.74 |
| cogzilla-cog | 99.94 | 8.46 | terrio | no finite | none | -5,020.31 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 8 | 8 | 70.16 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 94.84 | — | 2.042 [2.024, 2.077] | 2.053 [2.004, 2.072] | 94.8 | 80.2 | 14.97 | ok |
| skarve-skv (P) | 46.27 | 0.490 [0.481, 0.494] | — | 0.997 [0.988, 1.006] | 46.2 | 56.2 | 14.98 | ok |
| exact-feature | 234.08 | 2.458 [2.435, 2.525] | 5.057 [4.991, 5.112] | 5.043 [5.010, 5.098] | 234.0 | 122.4 | 84.34 | ok |
| exact-raster | 219.42 | 2.328 [2.204, 2.392] | 4.790 [4.522, 4.918] | 4.784 [4.525, 4.870] | 219.4 | 139.5 | 84.40 | ok |
| gdal-feature | 156.70 | 1.649 [1.625, 1.673] | 3.395 [3.338, 3.415] | 3.383 [3.334, 3.424] | 156.6 | 120.3 | 80.45 | ok |
| gdal-raster | 188.80 | 1.984 [1.951, 2.016] | 4.071 [3.997, 4.103] | 4.038 [4.002, 4.107] | 188.7 | 173.2 | 80.41 | ok |
| terrio | 73.61 | 0.773 [0.761, 0.810] | 1.592 [1.561, 1.652] | 1.590 [1.570, 1.636] | 73.5 | 141.6 | 29.44 | ok |
| cogzilla | 430.30 | 4.518 [4.482, 4.627] | 9.279 [9.181, 9.420] | 9.273 [9.216, 9.347] | 430.3 | 285.0 | 206.51 | ok |
| skarve-cog (P) | 46.22 | 0.487 [0.483, 0.499] | 1.003 [0.994, 1.013] | — | 46.1 | 69.8 | 14.97 | ok |
| exact-feature-cog (P) | 216.13 | 2.270 [2.241, 2.308] | 4.659 [4.614, 4.687] | 4.635 [4.614, 4.670] | 216.0 | 110.4 | 84.46 | ok |
| exact-raster-cog (P) | 202.25 | 2.120 [2.088, 2.153] | 4.357 [4.301, 4.448] | 4.356 [4.290, 4.436] | 202.2 | 131.2 | 84.33 | ok |
| gdal-feature-cog (P) | 137.75 | 1.453 [1.424, 1.463] | 2.966 [2.924, 3.007] | 2.949 [2.914, 2.998] | 137.7 | 108.9 | 80.33 | ok |
| gdal-raster-cog (P) | 177.03 | 1.860 [1.765, 1.879] | 3.821 [3.616, 3.864] | 3.845 [3.607, 3.862] | 177.0 | 182.2 | 80.34 | ok |
| terrio-cog (P) | 77.78 | 0.801 [0.780, 0.841] | 1.653 [1.621, 1.715] | 1.652 [1.616, 1.717] | 77.7 | 123.9 | 29.32 | ok |
| cogzilla-cog (P) | 417.57 | 4.399 [4.335, 4.461] | 9.042 [8.914, 9.138] | 8.999 [8.922, 9.035] | 417.5 | 271.4 | 206.68 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 358.14 | 8.50 | skarve | 8 | 8 | 272.80 |
| skarve-skv | 358.14 | 8.50 | terrio | 14 | 13 | 3.81 |
| skarve-cog | 214.41 | 8.46 | skarve | 5 | 5 | 415.19 |
| skarve-cog | 214.41 | 8.46 | terrio | 8 | 8 | 146.20 |
| exact-feature-cog | 214.41 | 8.46 | skarve | no finite | none | -1,781.11 |
| exact-feature-cog | 214.41 | 8.46 | terrio | no finite | none | -2,050.10 |
| exact-feature-cog | 214.41 | 8.46 | exact-feature | 12 | 12 | 26.16 |
| exact-raster-cog | 214.41 | 8.46 | skarve | no finite | none | -1,612.31 |
| exact-raster-cog | 214.41 | 8.46 | terrio | no finite | none | -1,881.30 |
| exact-raster-cog | 214.41 | 8.46 | exact-raster | 13 | 13 | 2.24 |
| gdal-feature-cog | 214.41 | 8.46 | skarve | no finite | none | -766.89 |
| gdal-feature-cog | 214.41 | 8.46 | terrio | no finite | none | -1,035.88 |
| gdal-feature-cog | 214.41 | 8.46 | gdal-feature | 12 | 11 | 37.36 |
| gdal-raster-cog | 214.41 | 8.46 | skarve | no finite | none | -1,249.80 |
| gdal-raster-cog | 214.41 | 8.46 | terrio | no finite | none | -1,518.79 |
| gdal-raster-cog | 214.41 | 8.46 | gdal-raster | 19 | none | -39.65 |
| terrio-cog | 214.41 | 8.46 | skarve | 13 | 13 | 19.02 |
| terrio-cog | 214.41 | 8.46 | terrio | no finite | none | -249.97 |
| cogzilla-cog | 214.41 | 8.46 | skarve | no finite | none | -4,404.11 |
| cogzilla-cog | 214.41 | 8.46 | terrio | no finite | none | -4,673.10 |
| cogzilla-cog | 214.41 | 8.46 | cogzilla | 17 | none | -46.05 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.21 | — | 1.128 [1.024, 1.151] | 1.157 [1.051, 1.202] | 52.5 | 60.5 | 14.86 | ok |
| skarve-skv (P) | 22.45 | 0.887 [0.869, 0.977] | — | 1.041 [1.000, 1.067] | 47.2 | 61.0 | 14.97 | ok |
| exact-feature | 42.73 | 1.718 [1.672, 1.846] | 1.914 [1.856, 1.974] | 1.991 [1.935, 2.026] | 42.7 | 95.4 | 84.34 | ok |
| exact-raster | 39.85 | 1.595 [1.554, 1.719] | 1.769 [1.750, 1.814] | 1.849 [1.772, 1.885] | 39.9 | 98.4 | 84.47 | ok |
| gdal-feature | 27.58 | 1.094 [1.078, 1.196] | 1.228 [1.194, 1.260] | 1.275 [1.248, 1.288] | 27.6 | 93.8 | 80.45 | ok |
| gdal-raster | 27.76 | 1.093 [1.083, 1.208] | 1.244 [1.203, 1.261] | 1.283 [1.255, 1.302] | 27.8 | 96.6 | 80.43 | ok |
| terrio | 33.44 | 1.334 [1.308, 1.428] | 1.487 [1.429, 1.521] | 1.555 [1.487, 1.584] | 118.0 | 90.0 | 29.33 | ok |
| cogzilla | 84.73 | 3.339 [3.261, 3.686] | 3.784 [3.629, 3.841] | 3.902 [3.837, 3.952] | 85.0 | 247.8 | 206.46 | ok |
| skarve-cog (P) | 21.62 | 0.864 [0.832, 0.951] | 0.960 [0.938, 1.000] | — | 44.9 | 60.3 | 14.97 | ok |
| exact-feature-cog (P) | 43.14 | 1.703 [1.678, 1.870] | 1.920 [1.877, 1.962] | 1.998 [1.918, 2.008] | 43.1 | 95.3 | 84.36 | ok |
| exact-raster-cog (P) | 39.95 | 1.596 [1.551, 1.743] | 1.796 [1.738, 1.810] | 1.856 [1.779, 1.871] | 39.9 | 98.3 | 84.39 | ok |
| gdal-feature-cog (P) | 27.50 | 1.097 [1.064, 1.197] | 1.223 [1.194, 1.262] | 1.271 [1.258, 1.287] | 27.5 | 93.9 | 80.57 | ok |
| gdal-raster-cog (P) | 27.91 | 1.111 [1.089, 1.208] | 1.253 [1.196, 1.265] | 1.293 [1.241, 1.309] | 27.9 | 96.7 | 80.49 | ok |
| terrio-cog (P) | 32.81 | 1.333 [1.277, 1.403] | 1.463 [1.426, 1.505] | 1.501 [1.474, 1.581] | 118.0 | 89.9 | 29.34 | ok |
| cogzilla-cog (P) | 83.92 | 3.340 [3.234, 3.629] | 3.763 [3.678, 3.802] | 3.890 [3.729, 3.947] | 84.2 | 248.2 | 206.66 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.46 | 0.12 | skarve | 3 | 4 | 20.77 |
| skarve-skv | 6.46 | 0.12 | gdal-feature | 2 | 2 | 60.21 |
| skarve-cog | 12.46 | 0.09 | skarve | 4 | 7 | 21.99 |
| skarve-cog | 12.46 | 0.09 | gdal-feature | 3 | 3 | 61.43 |
| exact-feature-cog | 12.46 | 0.09 | skarve | no finite | none | -252.33 |
| exact-feature-cog | 12.46 | 0.09 | gdal-feature | no finite | none | -212.89 |
| exact-feature-cog | 12.46 | 0.09 | exact-feature | no finite | none | -14.70 |
| exact-raster-cog | 12.46 | 0.09 | skarve | no finite | none | -212.92 |
| exact-raster-cog | 12.46 | 0.09 | gdal-feature | no finite | none | -173.48 |
| exact-raster-cog | 12.46 | 0.09 | exact-raster | no finite | none | -13.40 |
| gdal-feature-cog | 12.46 | 0.09 | skarve | no finite | none | -50.11 |
| gdal-feature-cog | 12.46 | 0.09 | gdal-feature | 164 | none | -10.67 |
| gdal-raster-cog | 12.46 | 0.09 | skarve | no finite | none | -54.46 |
| gdal-raster-cog | 12.46 | 0.09 | gdal-feature | no finite | none | -15.02 |
| gdal-raster-cog | 12.46 | 0.09 | gdal-raster | no finite | none | -13.83 |
| terrio-cog | 12.46 | 0.09 | skarve | no finite | none | -121.33 |
| terrio-cog | 12.46 | 0.09 | gdal-feature | no finite | none | -81.89 |
| terrio-cog | 12.46 | 0.09 | terrio | 20 | none | -8.68 |
| cogzilla-cog | 12.46 | 0.09 | skarve | no finite | none | -786.60 |
| cogzilla-cog | 12.46 | 0.09 | gdal-feature | no finite | none | -747.16 |
| cogzilla-cog | 12.46 | 0.09 | cogzilla | 16 | none | -6.64 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.78 | — | 0.949 [0.939, 0.969] | 1.013 [1.007, 1.026] | 41.7 | 55.7 | 14.86 | ok |
| skarve-skv (P) | 43.92 | 1.054 [1.032, 1.064] | — | 1.068 [1.058, 1.077] | 43.9 | 57.0 | 14.90 | ok |
| exact-feature | 43.74 | 1.057 [1.047, 1.062] | 0.999 [0.992, 1.017] | 1.068 [1.063, 1.081] | 43.7 | 95.5 | 84.43 | ok |
| exact-raster | 40.68 | 0.966 [0.965, 0.991] | 0.934 [0.916, 0.937] | 0.990 [0.976, 0.998] | 40.7 | 98.2 | 84.43 | ok |
| gdal-feature | 27.92 | 0.670 [0.659, 0.676] | 0.636 [0.631, 0.642] | 0.678 [0.674, 0.684] | 27.8 | 93.5 | 80.17 | ok |
| gdal-raster | 27.88 | 0.667 [0.657, 0.677] | 0.638 [0.627, 0.640] | 0.680 [0.668, 0.684] | 27.9 | 96.8 | 80.48 | ok |
| terrio | 82.04 | 1.957 [1.938, 1.975] | 1.870 [1.847, 1.881] | 1.992 [1.971, 2.006] | 82.0 | 85.8 | 29.35 | ok |
| cogzilla | 86.25 | 2.066 [2.041, 2.092] | 1.963 [1.952, 1.974] | 2.098 [2.080, 2.121] | 86.2 | 250.6 | 206.62 | ok |
| skarve-cog (P) | 41.05 | 0.987 [0.975, 0.993] | 0.936 [0.928, 0.945] | — | 41.0 | 57.1 | 14.88 | ok |
| exact-feature-cog (P) | 43.65 | 1.045 [1.028, 1.058] | 0.994 [0.989, 1.000] | 1.060 [1.053, 1.073] | 43.6 | 95.4 | 84.45 | ok |
| exact-raster-cog (P) | 41.03 | 0.980 [0.973, 0.988] | 0.933 [0.921, 0.946] | 0.990 [0.987, 1.006] | 41.0 | 98.2 | 84.35 | ok |
| gdal-feature-cog (P) | 28.08 | 0.674 [0.665, 0.682] | 0.639 [0.635, 0.648] | 0.685 [0.677, 0.690] | 28.0 | 93.6 | 80.25 | ok |
| gdal-raster-cog (P) | 28.03 | 0.669 [0.661, 0.682] | 0.640 [0.630, 0.646] | 0.683 [0.671, 0.688] | 28.0 | 96.5 | 80.40 | ok |
| terrio-cog (P) | 81.01 | 1.951 [1.931, 1.964] | 1.845 [1.832, 1.882] | 1.977 [1.968, 1.993] | 81.0 | 85.8 | 29.45 | ok |
| cogzilla-cog (P) | 85.86 | 2.056 [2.033, 2.069] | 1.950 [1.925, 1.974] | 2.072 [2.052, 2.109] | 85.8 | 248.7 | 206.45 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.32 | 0.12 | skarve | no finite | none | -33.58 |
| skarve-skv | 6.32 | 0.12 | gdal-raster | no finite | none | -214.13 |
| skarve-cog | 12.07 | 0.09 | skarve | 17 | none | -4.09 |
| skarve-cog | 12.07 | 0.09 | gdal-raster | no finite | none | -184.64 |
| exact-feature-cog | 12.07 | 0.09 | skarve | no finite | none | -36.48 |
| exact-feature-cog | 12.07 | 0.09 | gdal-raster | no finite | none | -217.03 |
| exact-feature-cog | 12.07 | 0.09 | exact-feature | 132 | none | -6.79 |
| exact-raster-cog | 12.07 | 0.09 | skarve | 17 | none | -1.08 |
| exact-raster-cog | 12.07 | 0.09 | gdal-raster | no finite | none | -181.63 |
| exact-raster-cog | 12.07 | 0.09 | exact-raster | no finite | none | -15.48 |
| gdal-feature-cog | 12.07 | 0.09 | skarve | 1 | 1 | 165.33 |
| gdal-feature-cog | 12.07 | 0.09 | gdal-raster | no finite | none | -15.23 |
| gdal-feature-cog | 12.07 | 0.09 | gdal-feature | no finite | none | -14.75 |
| gdal-raster-cog | 12.07 | 0.09 | skarve | 1 | 1 | 166.13 |
| gdal-raster-cog | 12.07 | 0.09 | gdal-raster | no finite | none | -14.43 |
| terrio-cog | 12.07 | 0.09 | skarve | no finite | none | -526.96 |
| terrio-cog | 12.07 | 0.09 | gdal-raster | no finite | none | -707.51 |
| terrio-cog | 12.07 | 0.09 | terrio | 12 | none | -5.76 |
| cogzilla-cog | 12.07 | 0.09 | skarve | no finite | none | -581.04 |
| cogzilla-cog | 12.07 | 0.09 | gdal-raster | no finite | none | -761.59 |
| cogzilla-cog | 12.07 | 0.09 | cogzilla | 31 | none | -3.17 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.71 | — | 1.492 [1.467, 1.513] | 1.496 [1.475, 1.524] | 88.9 | 89.4 | 14.97 | ok |
| skarve-skv (P) | 17.88 | 0.670 [0.661, 0.682] | — | 0.989 [0.979, 1.028] | 57.0 | 63.0 | 14.97 | ok |
| exact-feature | 205.69 | 7.672 [7.482, 7.841] | 11.413 [11.093, 11.640] | 11.457 [11.081, 11.720] | 210.1 | 147.6 | 84.45 | ok |
| exact-raster | 155.68 | 5.873 [5.709, 5.925] | 8.700 [8.395, 8.846] | 8.714 [8.516, 8.912] | 176.4 | 147.4 | 84.32 | ok |
| gdal-feature | 73.58 | 2.733 [2.626, 2.796] | 4.076 [3.965, 4.162] | 4.015 [3.956, 4.184] | 80.7 | 124.4 | 80.32 | ok |
| gdal-raster | 62.22 | 2.314 [2.301, 2.358] | 3.460 [3.344, 3.493] | 3.461 [3.418, 3.537] | 129.0 | 167.8 | 80.51 | ok |
| terrio | 45.99 | 1.730 [1.670, 1.775] | 2.563 [2.502, 2.609] | 2.525 [2.509, 2.646] | 143.0 | 166.2 | 29.34 | ok |
| cogzilla | 545.51 | 20.370 [20.162, 20.627] | 30.324 [29.226, 30.615] | 30.268 [29.760, 31.008] | 545.6 | 301.5 | 206.50 | ok |
| skarve-cog (P) | 18.02 | 0.669 [0.656, 0.678] | 1.011 [0.973, 1.021] | — | 54.3 | 79.9 | 14.90 | ok |
| exact-feature-cog (P) | 208.21 | 7.755 [7.548, 7.905] | 11.605 [11.081, 11.682] | 11.494 [11.367, 11.917] | 216.2 | 128.5 | 84.45 | ok |
| exact-raster-cog (P) | 154.02 | 5.799 [5.600, 5.855] | 8.609 [8.311, 8.694] | 8.595 [8.378, 8.866] | 168.9 | 143.1 | 84.38 | ok |
| gdal-feature-cog (P) | 79.18 | 2.938 [2.879, 3.009] | 4.379 [4.266, 4.496] | 4.366 [4.252, 4.501] | 94.1 | 121.1 | 80.25 | ok |
| gdal-raster-cog (P) | 60.72 | 2.276 [2.239, 2.302] | 3.388 [3.311, 3.433] | 3.371 [3.305, 3.464] | 118.8 | 163.1 | 80.28 | ok |
| terrio-cog (P) | 47.66 | 1.765 [1.677, 1.838] | 2.665 [2.495, 2.729] | 2.645 [2.497, 2.769] | 144.9 | 156.7 | 29.32 | ok |
| cogzilla-cog (P) | 542.67 | 20.326 [19.832, 20.548] | 30.141 [29.228, 30.593] | 30.261 [29.736, 30.724] | 543.1 | 290.4 | 206.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 59.19 | 2.21 | skarve | 7 | 7 | 56.63 |
| skarve-skv | 59.19 | 2.21 | terrio | 3 | 3 | 307.27 |
| skarve-cog | 59.65 | 2.10 | skarve | 7 | 7 | 56.95 |
| skarve-cog | 59.65 | 2.10 | terrio | 3 | 3 | 307.58 |
| exact-feature-cog | 59.65 | 2.10 | skarve | no finite | none | -2,410.79 |
| exact-feature-cog | 59.65 | 2.10 | terrio | no finite | none | -2,160.15 |
| exact-feature-cog | 59.65 | 2.10 | exact-feature | no finite | none | -83.96 |
| exact-raster-cog | 59.65 | 2.10 | skarve | no finite | none | -1,714.73 |
| exact-raster-cog | 59.65 | 2.10 | terrio | no finite | none | -1,464.09 |
| exact-raster-cog | 59.65 | 2.10 | exact-raster | 36 | none | -32.67 |
| gdal-feature-cog | 59.65 | 2.10 | skarve | no finite | none | -734.51 |
| gdal-feature-cog | 59.65 | 2.10 | terrio | no finite | none | -483.87 |
| gdal-feature-cog | 59.65 | 2.10 | gdal-feature | no finite | none | -133.53 |
| gdal-raster-cog | 59.65 | 2.10 | skarve | no finite | none | -497.87 |
| gdal-raster-cog | 59.65 | 2.10 | terrio | no finite | none | -247.23 |
| gdal-raster-cog | 59.65 | 2.10 | gdal-raster | 40 | none | -39.47 |
| terrio-cog | 59.65 | 2.10 | skarve | no finite | none | -327.43 |
| terrio-cog | 59.65 | 2.10 | terrio | no finite | none | -76.80 |
| cogzilla-cog | 59.65 | 2.10 | skarve | no finite | none | -6,767.19 |
| cogzilla-cog | 59.65 | 2.10 | terrio | no finite | none | -6,516.56 |
| cogzilla-cog | 59.65 | 2.10 | cogzilla | 22 | none | -29.13 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.52 | — | 1.417 [1.397, 1.442] | 1.294 [1.259, 1.310] | 53.5 | 72.6 | 14.88 | ok |
| skarve-skv (P) | 37.54 | 0.706 [0.693, 0.716] | — | 0.901 [0.892, 0.923] | 37.5 | 57.2 | 14.96 | ok |
| exact-feature | 191.78 | 3.590 [3.519, 3.646] | 5.074 [5.017, 5.127] | 4.631 [4.478, 4.685] | 191.8 | 122.7 | 84.31 | ok |
| exact-raster | 169.20 | 3.165 [3.125, 3.203] | 4.488 [4.437, 4.565] | 4.023 [3.990, 4.167] | 169.1 | 146.2 | 84.26 | ok |
| gdal-feature | 44.79 | 0.836 [0.827, 0.859] | 1.184 [1.175, 1.199] | 1.070 [1.054, 1.090] | 44.7 | 119.5 | 80.38 | ok |
| gdal-raster | 93.37 | 1.752 [1.695, 1.810] | 2.485 [2.402, 2.527] | 2.241 [2.193, 2.277] | 93.3 | 187.1 | 80.23 | ok |
| terrio | 99.19 | 1.861 [1.809, 1.883] | 2.629 [2.614, 2.659] | 2.373 [2.355, 2.444] | 99.1 | 143.2 | 29.44 | ok |
| cogzilla | 544.33 | 10.226 [10.088, 10.299] | 14.498 [14.353, 14.656] | 13.058 [12.864, 13.350] | 544.2 | 295.2 | 206.57 | ok |
| skarve-cog (P) | 41.84 | 0.773 [0.764, 0.795] | 1.110 [1.083, 1.121] | — | 41.8 | 76.2 | 14.85 | ok |
| exact-feature-cog (P) | 182.34 | 3.437 [3.343, 3.528] | 4.861 [4.738, 4.955] | 4.374 [4.290, 4.539] | 182.3 | 118.8 | 84.29 | ok |
| exact-raster-cog (P) | 158.36 | 2.948 [2.931, 2.991] | 4.183 [4.165, 4.234] | 3.772 [3.731, 3.898] | 158.3 | 143.6 | 84.39 | ok |
| gdal-feature-cog (P) | 34.04 | 0.636 [0.629, 0.640] | 0.903 [0.892, 0.911] | 0.819 [0.805, 0.833] | 34.0 | 116.6 | 80.36 | ok |
| gdal-raster-cog (P) | 82.43 | 1.538 [1.521, 1.554] | 2.175 [2.149, 2.225] | 1.967 [1.936, 2.008] | 82.4 | 203.0 | 80.23 | ok |
| terrio-cog (P) | 101.83 | 1.902 [1.841, 1.932] | 2.700 [2.626, 2.738] | 2.425 [2.377, 2.519] | 101.8 | 142.2 | 29.34 | ok |
| cogzilla-cog (P) | 543.08 | 10.159 [10.044, 10.221] | 14.429 [14.327, 14.596] | 12.969 [12.924, 13.247] | 543.0 | 290.3 | 206.63 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 110.02 | 2.21 | skarve | 7 | 8 | 95.24 |
| skarve-skv | 110.02 | 2.21 | gdal-feature | 16 | none | -9.98 |
| skarve-cog | 116.73 | 2.10 | skarve | 10 | 11 | 37.09 |
| skarve-cog | 116.73 | 2.10 | gdal-feature | 40 | none | -68.13 |
| exact-feature-cog | 116.73 | 2.10 | skarve | no finite | none | -1,793.02 |
| exact-feature-cog | 116.73 | 2.10 | gdal-feature | no finite | none | -1,898.24 |
| exact-feature-cog | 116.73 | 2.10 | exact-feature | 13 | 13 | 2.04 |
| exact-raster-cog | 116.73 | 2.10 | skarve | no finite | none | -1,478.14 |
| exact-raster-cog | 116.73 | 2.10 | gdal-feature | no finite | none | -1,583.36 |
| exact-raster-cog | 116.73 | 2.10 | exact-raster | 11 | 11 | 32.20 |
| gdal-feature-cog | 116.73 | 2.10 | skarve | 6 | 7 | 135.87 |
| gdal-feature-cog | 116.73 | 2.10 | gdal-feature | 11 | 11 | 30.65 |
| gdal-raster-cog | 116.73 | 2.10 | skarve | no finite | none | -488.13 |
| gdal-raster-cog | 116.73 | 2.10 | gdal-feature | no finite | none | -593.35 |
| gdal-raster-cog | 116.73 | 2.10 | gdal-raster | 11 | none | -7.60 |
| terrio-cog | 116.73 | 2.10 | skarve | no finite | none | -741.83 |
| terrio-cog | 116.73 | 2.10 | gdal-feature | no finite | none | -847.05 |
| terrio-cog | 116.73 | 2.10 | terrio | no finite | none | -146.87 |
| cogzilla-cog | 116.73 | 2.10 | skarve | no finite | none | -6,488.11 |
| cogzilla-cog | 116.73 | 2.10 | gdal-feature | no finite | none | -6,593.33 |
| cogzilla-cog | 116.73 | 2.10 | cogzilla | 94 | none | -83.88 |

## Starting from an existing COG · [owned](../data/rc/public/tiles/measured/owned)

AMD EPYC 9V45 96-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/63fdf0adbb2d4a24bdf60de32f6a5835ae97e8cc)

[Workflow 52089020135](https://github.com/FlorentCf/skarve/actions/runs/52089020135) · [Measured build and worker](../data/rc/public/tiles/receipt.json)

All methods start with the same existing COG. The only preparation charged here is compiling a new SKV from that COG. Compare the conversion rows separately.

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.19 | — | 1.031 [0.943, 1.115] | 2.6 | 50.6 | 14.86 | ok |
| skarve-skv (P) | 2.21 | 0.970 [0.897, 1.061] | — | 2.5 | 50.7 | 14.86 | ok |
| exact-feature | 3.57 | 1.633 [1.528, 1.706] | 1.664 [1.540, 1.711] | 3.6 | 91.7 | 84.26 | ok |
| exact-raster | 12.30 | 5.584 [5.412, 6.137] | 5.888 [5.448, 6.187] | 37.5 | 110.3 | 84.57 | ok |
| gdal-feature | 3.77 | 1.632 [1.606, 1.764] | 1.707 [1.627, 1.780] | 3.8 | 91.4 | 80.29 | ok |
| gdal-raster | 32.51 | 15.017 [14.025, 15.687] | 15.289 [14.571, 16.143] | 96.2 | 146.3 | 80.29 | ok |
| terrio | 2.57 | 1.147 [1.050, 1.238] | 1.145 [1.083, 1.268] | 4.4 | 69.1 | 29.34 | ok |
| cogzilla | 4.78 | 2.174 [2.040, 2.235] | 2.180 [2.051, 2.285] | 5.0 | 243.9 | 206.59 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 165.52 | 8.50 | skarve | no finite | none | -164.88 |
| skarve-skv | 165.52 | 8.50 | terrio | 459 | none | -160.70 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti COG · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.16 | — | 0.930 [0.825, 1.015] | 2.1 | 50.8 | 14.87 | ok |
| skarve-skv (P) | 2.26 | 1.075 [0.985, 1.213] | — | 2.2 | 51.2 | 14.86 | ok |
| exact-feature | 3.54 | 1.706 [1.603, 1.864] | 1.586 [1.402, 1.707] | 3.5 | 91.6 | 84.20 | ok |
| exact-raster | 36.46 | 17.029 [16.487, 18.955] | 15.993 [14.986, 16.811] | 36.4 | 127.1 | 84.47 | ok |
| gdal-feature | 3.80 | 1.765 [1.621, 2.006] | 1.642 [1.507, 1.755] | 3.8 | 91.5 | 80.41 | ok |
| gdal-raster | 60.00 | 27.416 [22.803, 29.496] | 26.359 [21.273, 28.814] | 59.9 | 179.1 | 80.43 | ok |
| terrio | 1.98 | 0.935 [0.888, 1.018] | 0.871 [0.785, 0.930] | 2.0 | 68.9 | 29.34 | ok |
| cogzilla | 4.64 | 2.156 [2.061, 2.410] | 2.025 [1.887, 2.186] | 4.6 | 244.1 | 206.72 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 305.98 | 8.50 | skarve | no finite | none | -308.48 |
| skarve-skv | 305.98 | 8.50 | terrio | no finite | none | -310.29 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 5.98 | — | 1.160 [1.117, 1.184] | 6.3 | 53.1 | 14.96 | ok |
| skarve-skv (P) | 5.18 | 0.862 [0.844, 0.895] | — | 5.6 | 51.1 | 14.97 | ok |
| exact-feature | 10.54 | 1.753 [1.704, 1.835] | 2.023 [1.964, 2.089] | 13.8 | 105.3 | 84.45 | ok |
| exact-raster | 17.78 | 3.014 [2.971, 3.061] | 3.482 [3.385, 3.567] | 42.8 | 117.0 | 84.39 | ok |
| gdal-feature | 9.75 | 1.647 [1.601, 1.719] | 1.879 [1.868, 2.015] | 13.2 | 108.0 | 80.45 | ok |
| gdal-raster | 41.70 | 7.010 [6.734, 7.187] | 7.972 [7.814, 8.259] | 109.6 | 148.3 | 80.23 | ok |
| terrio | 8.41 | 1.407 [1.362, 1.495] | 1.620 [1.573, 1.744] | 13.0 | 80.7 | 29.32 | ok |
| cogzilla | 25.23 | 4.293 [4.143, 4.560] | 4.968 [4.809, 5.160] | 28.2 | 280.0 | 206.45 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 165.52 | 8.50 | skarve | 208 | none | -155.11 |
| skarve-skv | 165.52 | 8.50 | terrio | 52 | none | -122.27 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti COG · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 5.79 | — | 1.142 [1.097, 1.187] | 5.8 | 53.4 | 14.97 | ok |
| skarve-skv (P) | 5.01 | 0.875 [0.843, 0.912] | — | 5.0 | 51.5 | 14.97 | ok |
| exact-feature | 11.85 | 2.059 [2.008, 2.153] | 2.341 [2.328, 2.413] | 11.8 | 98.6 | 84.24 | ok |
| exact-raster | 31.93 | 5.524 [5.456, 5.834] | 6.395 [6.270, 6.890] | 31.9 | 129.2 | 84.54 | ok |
| gdal-feature | 11.11 | 1.920 [1.883, 2.019] | 2.201 [2.130, 2.325] | 11.1 | 103.3 | 80.36 | ok |
| gdal-raster | 50.27 | 8.693 [8.523, 9.150] | 10.043 [9.761, 10.366] | 50.2 | 183.2 | 80.34 | ok |
| terrio | 9.29 | 1.618 [1.585, 1.735] | 1.835 [1.791, 2.007] | 9.3 | 79.9 | 29.32 | ok |
| cogzilla | 25.37 | 4.452 [4.310, 4.583] | 5.056 [4.911, 5.267] | 25.3 | 269.0 | 206.53 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 305.98 | 8.50 | skarve | 396 | none | -296.79 |
| skarve-skv | 305.98 | 8.50 | terrio | 72 | none | -247.83 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti COG · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.10 | — | 1.053 [1.038, 1.094] | 13.2 | 56.4 | 14.97 | ok |
| skarve-skv (P) | 11.47 | 0.949 [0.914, 0.963] | — | 12.5 | 54.3 | 14.97 | ok |
| exact-feature | 20.35 | 1.660 [1.637, 1.697] | 1.784 [1.742, 1.807] | 23.1 | 100.0 | 84.33 | ok |
| exact-raster | 24.75 | 2.061 [2.032, 2.089] | 2.156 [2.135, 2.217] | 49.0 | 111.7 | 84.54 | ok |
| gdal-feature | 20.30 | 1.664 [1.647, 1.704] | 1.774 [1.740, 1.825] | 23.0 | 99.9 | 80.48 | ok |
| gdal-raster | 43.60 | 3.654 [3.518, 3.701] | 3.836 [3.774, 3.967] | 105.4 | 147.0 | 80.21 | ok |
| terrio | 24.25 | 1.994 [1.944, 2.061] | 2.120 [2.049, 2.207] | 43.4 | 85.4 | 29.44 | ok |
| cogzilla | 45.79 | 3.787 [3.737, 3.822] | 4.005 [3.938, 4.093] | 49.8 | 252.0 | 206.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 165.52 | 8.50 | skarve | 266 | none | -156.08 |
| skarve-skv | 165.52 | 8.50 | gdal-feature | 19 | none | -50.09 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti COG · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.30 | — | 1.036 [1.016, 1.056] | 12.3 | 54.8 | 14.85 | ok |
| skarve-skv (P) | 11.70 | 0.966 [0.947, 0.984] | — | 11.7 | 54.2 | 14.85 | ok |
| exact-feature | 21.07 | 1.725 [1.680, 1.828] | 1.801 [1.764, 1.886] | 20.9 | 95.7 | 84.38 | ok |
| exact-raster | 39.08 | 3.195 [3.161, 3.253] | 3.334 [3.302, 3.388] | 39.1 | 128.5 | 84.20 | ok |
| gdal-feature | 21.22 | 1.745 [1.734, 1.766] | 1.807 [1.783, 1.846] | 21.2 | 95.8 | 80.30 | ok |
| gdal-raster | 57.77 | 4.720 [4.657, 4.835] | 4.920 [4.795, 5.008] | 57.7 | 177.1 | 80.30 | ok |
| terrio | 33.25 | 2.736 [2.680, 2.799] | 2.858 [2.797, 2.899] | 33.2 | 76.6 | 29.37 | ok |
| cogzilla | 48.76 | 3.971 [3.892, 4.020] | 4.146 [4.050, 4.201] | 48.7 | 248.2 | 206.64 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 305.98 | 8.50 | skarve | 510 | none | -299.83 |
| skarve-skv | 305.98 | 8.50 | exact-feature | 33 | none | -181.58 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti COG · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.03 | — | 1.127 [1.111, 1.158] | 42.1 | 70.9 | 14.88 | ok |
| skarve-skv (P) | 24.87 | 0.887 [0.864, 0.900] | — | 38.9 | 58.9 | 14.86 | ok |
| exact-feature | 83.09 | 2.957 [2.927, 3.034] | 3.363 [3.285, 3.407] | 87.9 | 112.5 | 84.49 | ok |
| exact-raster | 62.32 | 2.227 [2.183, 2.318] | 2.518 [2.489, 2.587] | 87.2 | 112.4 | 84.32 | ok |
| gdal-feature | 69.07 | 2.434 [2.406, 2.536] | 2.786 [2.707, 2.827] | 74.2 | 111.8 | 80.43 | ok |
| gdal-raster | 72.98 | 2.607 [2.539, 2.686] | 2.943 [2.906, 2.998] | 134.5 | 148.1 | 80.43 | ok |
| terrio | 28.95 | 1.030 [0.997, 1.062] | 1.177 [1.114, 1.207] | 88.1 | 117.0 | 29.44 | ok |
| cogzilla | 163.78 | 5.813 [5.700, 5.934] | 6.577 [6.509, 6.738] | 172.7 | 267.3 | 206.62 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 165.52 | 8.50 | skarve | 53 | none | -123.23 |
| skarve-skv | 165.52 | 8.50 | terrio | 41 | none | -112.67 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti COG · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.38 | — | 1.128 [1.117, 1.141] | 38.2 | 66.3 | 14.87 | ok |
| skarve-skv (P) | 33.99 | 0.887 [0.876, 0.895] | — | 34.0 | 54.6 | 14.97 | ok |
| exact-feature | 83.78 | 2.192 [2.158, 2.215] | 2.479 [2.430, 2.499] | 83.7 | 105.0 | 84.34 | ok |
| exact-raster | 76.68 | 2.015 [1.985, 2.037] | 2.267 [2.250, 2.295] | 76.6 | 129.5 | 84.36 | ok |
| gdal-feature | 64.80 | 1.685 [1.681, 1.708] | 1.909 [1.901, 1.923] | 64.8 | 105.5 | 80.38 | ok |
| gdal-raster | 103.74 | 2.710 [2.668, 2.759] | 3.059 [3.031, 3.100] | 103.7 | 181.0 | 80.36 | ok |
| terrio | 62.56 | 1.632 [1.597, 1.710] | 1.850 [1.784, 1.918] | 62.3 | 114.2 | 29.32 | ok |
| cogzilla | 170.02 | 4.444 [4.410, 4.462] | 5.024 [4.976, 5.060] | 170.0 | 261.3 | 206.44 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 305.98 | 8.50 | skarve | 70 | none | -249.11 |
| skarve-skv | 305.98 | 8.50 | terrio | 11 | 11 | 73.50 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti COG · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.51 | — | 1.104 [1.045, 1.187] | 61.0 | 73.2 | 14.97 | ok |
| skarve-skv (P) | 19.54 | 0.906 [0.843, 0.957] | — | 59.3 | 61.6 | 14.97 | ok |
| exact-feature | 239.17 | 11.078 [10.818, 11.427] | 12.330 [11.985, 12.854] | 245.5 | 118.4 | 84.29 | ok |
| exact-raster | 189.53 | 8.861 [8.736, 9.043] | 9.770 [9.482, 10.384] | 214.6 | 131.2 | 84.47 | ok |
| gdal-feature | 166.08 | 7.708 [7.540, 7.871] | 8.501 [8.304, 8.856] | 175.5 | 112.4 | 80.48 | ok |
| gdal-raster | 159.59 | 7.443 [7.234, 7.595] | 8.096 [7.915, 8.442] | 229.5 | 148.9 | 80.37 | ok |
| terrio | 35.12 | 1.629 [1.590, 1.673] | 1.827 [1.728, 1.897] | 108.8 | 125.9 | 29.33 | ok |
| cogzilla | 413.82 | 19.280 [18.840, 19.640] | 21.038 [20.743, 22.192] | 417.7 | 275.4 | 206.45 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 165.52 | 8.50 | skarve | 84 | none | -137.80 |
| skarve-skv | 165.52 | 8.50 | terrio | 11 | 11 | 39.49 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti COG · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 47.27 | — | 1.019 [1.006, 1.023] | 47.3 | 69.9 | 14.87 | ok |
| skarve-skv (P) | 46.40 | 0.982 [0.977, 0.994] | — | 46.4 | 55.9 | 14.97 | ok |
| exact-feature | 217.63 | 4.613 [4.558, 4.640] | 4.685 [4.546, 4.762] | 217.6 | 110.2 | 84.43 | ok |
| exact-raster | 204.02 | 4.302 [4.240, 4.342] | 4.364 [4.315, 4.416] | 204.0 | 131.9 | 84.53 | ok |
| gdal-feature | 138.04 | 2.924 [2.900, 2.951] | 2.975 [2.947, 2.989] | 138.0 | 108.8 | 80.49 | ok |
| gdal-raster | 175.83 | 3.720 [3.526, 3.777] | 3.755 [3.598, 3.823] | 175.7 | 182.1 | 80.37 | ok |
| terrio | 77.91 | 1.641 [1.609, 1.712] | 1.669 [1.641, 1.725] | 77.8 | 124.2 | 29.34 | ok |
| cogzilla | 420.42 | 8.871 [8.850, 8.942] | 9.040 [8.960, 9.083] | 420.4 | 270.6 | 206.60 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 305.98 | 8.50 | skarve | 355 | none | -296.71 |
| skarve-skv | 305.98 | 8.50 | terrio | 10 | 10 | 106.99 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda COG · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.86 | — | 0.872 [0.856, 0.962] | 45.5 | 60.1 | 14.87 | ok |
| skarve-skv (P) | 25.20 | 1.147 [1.039, 1.168] | — | 53.3 | 61.3 | 14.97 | ok |
| exact-feature | 43.36 | 1.992 [1.963, 2.007] | 1.725 [1.712, 1.921] | 43.4 | 95.4 | 84.40 | ok |
| exact-raster | 40.41 | 1.852 [1.818, 1.877] | 1.615 [1.596, 1.760] | 40.4 | 98.3 | 84.41 | ok |
| gdal-feature | 27.83 | 1.273 [1.256, 1.289] | 1.120 [1.100, 1.215] | 27.8 | 93.5 | 80.24 | ok |
| gdal-raster | 28.11 | 1.284 [1.274, 1.293] | 1.121 [1.107, 1.233] | 28.1 | 96.4 | 80.21 | ok |
| terrio | 33.22 | 1.516 [1.508, 1.554] | 1.339 [1.309, 1.451] | 119.4 | 90.2 | 29.45 | ok |
| cogzilla | 84.54 | 3.879 [3.804, 3.906] | 3.377 [3.328, 3.739] | 84.8 | 247.0 | 206.45 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.03 | 0.12 | skarve | no finite | none | -39.91 |
| skarve-skv | 6.03 | 0.12 | gdal-feature | 3 | 2 | 37.48 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda COG · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.20 | — | 0.942 [0.936, 0.954] | 41.2 | 56.6 | 14.88 | ok |
| skarve-skv (P) | 43.63 | 1.061 [1.048, 1.068] | — | 43.6 | 57.3 | 14.88 | ok |
| exact-feature | 43.86 | 1.067 [1.056, 1.076] | 1.007 [0.999, 1.021] | 43.8 | 95.3 | 84.24 | ok |
| exact-raster | 41.01 | 0.990 [0.983, 1.010] | 0.934 [0.927, 0.951] | 41.0 | 98.1 | 84.35 | ok |
| gdal-feature | 28.13 | 0.678 [0.669, 0.688] | 0.642 [0.637, 0.647] | 28.1 | 93.7 | 80.26 | ok |
| gdal-raster | 28.08 | 0.681 [0.670, 0.695] | 0.644 [0.639, 0.651] | 28.0 | 96.5 | 80.41 | ok |
| terrio | 81.82 | 1.978 [1.968, 2.012] | 1.880 [1.848, 1.899] | 81.8 | 85.8 | 29.44 | ok |
| cogzilla | 86.20 | 2.096 [2.072, 2.115] | 1.978 [1.960, 1.993] | 86.2 | 249.1 | 206.40 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.17 | 0.12 | skarve | no finite | none | -37.64 |
| skarve-skv | 6.17 | 0.12 | gdal-raster | no finite | none | -208.26 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda COG · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.06 | — | 1.049 [1.034, 1.077] | 57.4 | 79.2 | 14.97 | ok |
| skarve-skv (P) | 18.21 | 0.953 [0.929, 0.967] | — | 57.4 | 62.9 | 14.96 | ok |
| exact-feature | 207.95 | 10.908 [10.535, 11.088] | 11.506 [11.348, 11.569] | 215.9 | 127.6 | 84.36 | ok |
| exact-raster | 153.58 | 8.019 [7.764, 8.172] | 8.506 [8.334, 8.591] | 167.7 | 143.3 | 84.48 | ok |
| gdal-feature | 80.89 | 4.219 [4.031, 4.298] | 4.442 [4.272, 4.519] | 95.5 | 122.7 | 80.15 | ok |
| gdal-raster | 61.77 | 3.217 [3.109, 3.256] | 3.412 [3.327, 3.481] | 117.3 | 163.2 | 80.22 | ok |
| terrio | 46.28 | 2.397 [2.324, 2.526] | 2.533 [2.438, 2.594] | 144.7 | 154.3 | 29.44 | ok |
| cogzilla | 543.74 | 28.358 [27.737, 28.929] | 29.919 [29.535, 30.306] | 544.1 | 289.7 | 206.32 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 56.70 | 2.21 | skarve | 67 | none | -43.57 |
| skarve-skv | 56.70 | 2.21 | terrio | 3 | 3 | 305.67 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda COG · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.89 | — | 1.093 [1.085, 1.115] | 40.9 | 75.2 | 14.96 | ok |
| skarve-skv (P) | 37.38 | 0.915 [0.897, 0.922] | — | 37.3 | 58.9 | 14.87 | ok |
| exact-feature | 179.42 | 4.407 [4.236, 4.519] | 4.830 [4.654, 4.901] | 179.3 | 118.7 | 84.25 | ok |
| exact-raster | 157.16 | 3.841 [3.787, 3.910] | 4.211 [4.146, 4.267] | 157.0 | 143.6 | 84.41 | ok |
| gdal-feature | 33.90 | 0.826 [0.819, 0.828] | 0.905 [0.895, 0.913] | 33.9 | 116.6 | 80.47 | ok |
| gdal-raster | 81.82 | 1.982 [1.962, 2.019] | 2.182 [2.155, 2.208] | 81.7 | 203.4 | 80.54 | ok |
| terrio | 100.64 | 2.462 [2.346, 2.493] | 2.687 [2.615, 2.735] | 100.6 | 142.2 | 29.34 | ok |
| cogzilla | 541.17 | 13.154 [13.041, 13.375] | 14.518 [14.375, 14.561] | 541.1 | 290.9 | 206.63 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 98.96 | 2.21 | skarve | 29 | none | -51.72 |
| skarve-skv | 98.96 | 2.21 | gdal-feature | no finite | none | -145.64 |

## SAGA GIS radii · [saga-radius](../data/rc/public/saga/measured/saga-radius)

AMD EPYC 7763 64-Core Processor · Cold process, API · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52094263390](https://github.com/FlorentCf/skarve/actions/runs/52094263390) · [Measured build and worker](../data/rc/public/saga/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Child MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 186.07 | — | 1.197 [1.178, 1.205] | 175.0 | 56.9 | 114.18 | 14.22 | — | ok |
| skarve-skv (P) | 156.61 | 0.836 [0.830, 0.849] | — | 146.4 | 51.1 | 85.13 | 14.22 | — | ok |
| exact-feature | 178.44 | 0.959 [0.951, 0.978] | 1.146 [1.128, 1.167] | 163.1 | 97.2 | 21.21 | 84.07 | — | ok |
| exact-raster | 191.48 | 1.031 [0.995, 1.043] | 1.227 [1.172, 1.242] | 235.0 | 126.2 | 31.75 | 84.20 | — | ok |
| gdal-feature | 178.46 | 0.957 [0.944, 0.974] | 1.148 [1.131, 1.162] | 163.5 | 96.9 | 27.33 | 80.00 | — | ok |
| gdal-raster | 228.56 | 1.223 [1.211, 1.236] | 1.458 [1.447, 1.478] | 347.7 | 167.0 | 75.88 | 80.09 | — | ok |
| terrio | 60.47 | 0.322 [0.320, 0.328] | 0.385 [0.381, 0.389] | 64.0 | 75.5 | 16.81 | 28.84 | — | ok |
| saga-grid | 851.90 | 4.587 [4.538, 4.636] | 5.491 [5.396, 5.550] | 886.9 | 256.5 | 243.58 | 231.89 | 101.21 | ok |
| saga-original | 1,241.29 | 6.681 [6.587, 6.784] | 7.969 [7.847, 8.049] | 2,488.3 | 255.4 | 633.94 | 231.80 | 117.52 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 257.25 | 8.50 | skarve | 9 | 9 | 132.65 |
| skarve-skv | 257.25 | 8.50 | terrio | no finite | none | -1,504.80 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Child MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 247.12 | — | 1.562 [1.529, 1.576] | 235.9 | 65.2 | 175.94 | 14.21 | — | ok |
| skarve-skv (P) | 158.82 | 0.640 [0.635, 0.654] | — | 147.6 | 51.4 | 87.28 | 14.16 | — | ok |
| exact-feature | 199.69 | 0.808 [0.796, 0.812] | 1.255 [1.253, 1.261] | 219.3 | 114.6 | 41.77 | 84.22 | — | ok |
| exact-raster | 199.09 | 0.809 [0.795, 0.824] | 1.254 [1.239, 1.281] | 242.2 | 130.6 | 42.23 | 84.11 | — | ok |
| gdal-feature | 198.38 | 0.804 [0.796, 0.812] | 1.251 [1.233, 1.262] | 218.8 | 116.7 | 47.92 | 80.00 | — | ok |
| gdal-raster | 233.59 | 0.941 [0.934, 0.959] | 1.472 [1.460, 1.493] | 351.1 | 167.1 | 83.67 | 80.15 | — | ok |
| terrio | 80.01 | 0.322 [0.320, 0.328] | 0.502 [0.497, 0.507] | 95.7 | 89.2 | 36.91 | 28.81 | — | ok |
| saga-grid | 1,186.42 | 4.806 [4.729, 4.832] | 7.490 [7.390, 7.540] | 1,222.8 | 256.6 | 580.46 | 231.95 | 101.25 | ok |
| saga-original | 1,579.75 | 6.378 [6.352, 6.430] | 9.963 [9.856, 10.041] | 2,821.4 | 255.3 | 969.95 | 231.90 | 117.40 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 257.25 | 8.50 | skarve | 3 | 3 | 890.90 |
| skarve-skv | 257.25 | 8.50 | terrio | no finite | none | -1,285.99 |

## SAGA GIS batches · [saga-batches](../data/rc/public/saga/measured/saga-batches)

AMD EPYC 7763 64-Core Processor · Cold process, API · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52094263390](https://github.com/FlorentCf/skarve/actions/runs/52094263390) · [Measured build and worker](../data/rc/public/saga/receipt.json)

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Child MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 184.21 | — | 1.005 [0.997, 1.017] | 211.5 | 55.6 | 112.60 | 14.23 | — | ok |
| skarve-skv (P) | 183.45 | 0.995 [0.983, 1.003] | — | 208.8 | 55.8 | 112.36 | 14.21 | — | ok |
| exact-feature | 243.72 | 1.314 [1.243, 1.336] | 1.327 [1.249, 1.344] | 229.6 | 94.2 | 89.54 | 84.15 | — | ok |
| exact-raster | 226.13 | 1.226 [1.165, 1.242] | 1.232 [1.202, 1.244] | 210.8 | 97.7 | 69.43 | 84.06 | — | ok |
| gdal-feature | 195.94 | 1.062 [0.984, 1.080] | 1.067 [0.991, 1.081] | 180.2 | 93.1 | 47.57 | 79.96 | — | ok |
| gdal-raster | 196.40 | 1.064 [1.058, 1.078] | 1.071 [1.054, 1.088] | 180.4 | 95.4 | 47.17 | 80.14 | — | ok |
| terrio | 96.67 | 0.525 [0.515, 0.552] | 0.527 [0.518, 0.563] | 219.0 | 84.4 | 52.27 | 28.84 | — | ok |
| saga-grid | 1,413.99 | 7.651 [7.630, 7.704] | 7.674 [7.655, 7.758] | 2,255.4 | 268.0 | 814.95 | 231.85 | 81.40 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.67 | 0.12 | skarve | 11 | 5 | 7.37 |
| skarve-skv | 7.67 | 0.12 | terrio | no finite | none | -1,119.05 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Child MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 251.27 | — | 1.522 [1.503, 1.533] | 239.4 | 66.3 | 180.40 | 14.23 | — | ok |
| skarve-skv (P) | 165.12 | 0.657 [0.652, 0.665] | — | 156.2 | 53.8 | 94.47 | 14.17 | — | ok |
| exact-feature | 220.75 | 0.876 [0.816, 0.892] | 1.338 [1.238, 1.353] | 206.0 | 109.2 | 65.51 | 84.19 | — | ok |
| exact-raster | 191.14 | 0.766 [0.743, 0.818] | 1.158 [1.133, 1.239] | 245.8 | 126.7 | 48.47 | 84.20 | — | ok |
| gdal-feature | 219.03 | 0.874 [0.869, 0.877] | 1.331 [1.312, 1.339] | 204.5 | 107.9 | 70.88 | 80.16 | — | ok |
| gdal-raster | 240.79 | 0.960 [0.952, 0.965] | 1.451 [1.448, 1.467] | 358.3 | 167.0 | 91.39 | 80.02 | — | ok |
| terrio | 101.12 | 0.401 [0.397, 0.409] | 0.612 [0.606, 0.618] | 134.6 | 93.5 | 57.83 | 28.81 | — | ok |
| saga-grid | 3,391.05 | 13.537 [13.445, 13.583] | 20.486 [20.245, 20.643] | 4,836.7 | 257.1 | 2,797.59 | 231.78 | 101.21 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 257.25 | 8.50 | skarve | 3 | 4 | 855.99 |
| skarve-skv | 257.25 | 8.50 | terrio | no finite | none | -1,091.26 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Child MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 239.03 | — | 1.288 [1.261, 1.309] | 388.4 | 84.3 | 167.41 | 14.23 | — | ok |
| skarve-skv (P) | 185.40 | 0.776 [0.764, 0.793] | — | 196.9 | 56.5 | 114.13 | 14.22 | — | ok |
| exact-feature | 302.92 | 1.274 [1.256, 1.283] | 1.627 [1.616, 1.646] | 287.3 | 112.1 | 147.85 | 84.20 | — | ok |
| exact-raster | 261.56 | 1.094 [1.078, 1.109] | 1.409 [1.390, 1.425] | 303.2 | 128.2 | 105.86 | 84.12 | — | ok |
| gdal-feature | 270.91 | 1.130 [1.082, 1.152] | 1.453 [1.383, 1.477] | 257.2 | 111.3 | 123.52 | 80.09 | — | ok |
| gdal-raster | 278.12 | 1.159 [1.151, 1.182] | 1.500 [1.486, 1.522] | 396.1 | 168.5 | 128.83 | 80.14 | — | ok |
| terrio | 111.76 | 0.465 [0.452, 0.479] | 0.602 [0.583, 0.614] | 195.5 | 111.2 | 60.75 | 28.86 | — | ok |
| saga-grid | 2,190.62 | 9.229 [9.096, 9.314] | 11.842 [11.673, 11.921] | 5,955.9 | 259.3 | 1,592.73 | 231.77 | 101.17 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 257.25 | 8.50 | skarve | 5 | 5 | 433.96 |
| skarve-skv | 257.25 | 8.50 | terrio | no finite | none | -1,225.88 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Child MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 318.19 | — | 1.747 [1.720, 1.778] | 720.8 | 93.6 | 244.75 | 14.18 | — | ok |
| skarve-skv (P) | 181.88 | 0.572 [0.562, 0.582] | — | 232.7 | 58.1 | 108.34 | 14.23 | — | ok |
| exact-feature | 603.21 | 1.887 [1.879, 1.910] | 3.306 [3.274, 3.336] | 589.5 | 116.1 | 443.72 | 84.11 | — | ok |
| exact-raster | 457.84 | 1.438 [1.417, 1.466] | 2.520 [2.492, 2.544] | 499.6 | 128.0 | 299.59 | 84.04 | — | ok |
| gdal-feature | 389.32 | 1.224 [1.212, 1.235] | 2.136 [2.125, 2.150] | 377.3 | 115.5 | 237.68 | 80.04 | — | ok |
| gdal-raster | 384.60 | 1.208 [1.192, 1.226] | 2.114 [2.090, 2.123] | 502.0 | 169.2 | 231.56 | 80.02 | — | ok |
| terrio | 121.90 | 0.382 [0.378, 0.391] | 0.671 [0.657, 0.679] | 230.2 | 117.7 | 68.33 | 28.86 | — | ok |
| saga-grid | 1,736.43 | 5.458 [5.427, 5.520] | 9.550 [9.445, 9.603] | 3,387.3 | 258.8 | 1,133.94 | 231.82 | 100.97 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 257.25 | 8.50 | skarve | 2 | 2 | 1,510.69 |
| skarve-skv | 257.25 | 8.50 | terrio | no finite | none | -1,031.71 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Child MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 199.56 | — | 1.083 [1.077, 1.094] | 293.0 | 78.4 | 126.61 | 14.23 | — | ok |
| skarve-skv (P) | 184.53 | 0.923 [0.914, 0.928] | — | 233.5 | 58.2 | 110.88 | 14.22 | — | ok |
| exact-feature | 636.79 | 3.185 [3.157, 3.211] | 3.462 [3.408, 3.504] | 628.4 | 117.5 | 477.11 | 84.15 | — | ok |
| exact-raster | 443.73 | 2.218 [2.198, 2.231] | 2.397 [2.364, 2.443] | 463.8 | 122.9 | 284.75 | 84.27 | — | ok |
| gdal-feature | 275.51 | 1.376 [1.362, 1.391] | 1.486 [1.473, 1.515] | 271.5 | 116.0 | 121.77 | 80.05 | — | ok |
| gdal-raster | 247.35 | 1.234 [1.218, 1.244] | 1.340 [1.319, 1.354] | 321.1 | 164.2 | 94.48 | 80.09 | — | ok |
| terrio | 132.82 | 0.667 [0.661, 0.675] | 0.725 [0.713, 0.735] | 306.4 | 138.8 | 79.88 | 28.82 | — | ok |
| saga-grid | 2,082.83 | 10.413 [10.315, 10.466] | 11.278 [11.155, 11.383] | 3,285.0 | 260.6 | 1,476.20 | 231.76 | 108.61 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 85.92 | 2.21 | skarve | 6 | 6 | 117.49 |
| skarve-skv | 85.92 | 2.21 | terrio | no finite | none | -748.42 |

## GeoTrellis fractional visitor · [geotrellis](../data/rc/public/geotrellis/measured/geotrellis)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52093723152](https://github.com/FlorentCf/skarve/actions/runs/52093723152) · [Measured build and worker](../data/rc/public/geotrellis/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.81 | — | 10.483 [9.679, 12.367] | 27.2 | 56.7 | 14.88 | ok |
| skarve-skv (P) | 2.70 | 0.095 [0.081, 0.103] | — | 3.0 | 50.9 | 14.88 | ok |
| exact-feature | 16.51 | 0.616 [0.575, 0.659] | 6.090 [5.856, 6.948] | 16.5 | 97.6 | 84.25 | ok |
| exact-raster | 29.37 | 1.035 [0.973, 1.288] | 10.906 [9.161, 12.469] | 80.2 | 142.0 | 84.14 | ok |
| gdal-feature | 16.54 | 0.621 [0.612, 0.659] | 6.086 [5.799, 6.945] | 16.5 | 97.2 | 80.16 | ok |
| gdal-raster | 61.14 | 2.273 [2.130, 3.437] | 23.176 [21.450, 32.505] | 182.6 | 178.0 | 80.14 | ok |
| terrio | 13.89 | 0.514 [0.478, 0.589] | 5.520 [4.700, 6.205] | 15.2 | 80.2 | 29.34 | ok |
| geotrellis-fractional | 224.82 | 8.174 [7.204, 10.002] | 79.824 [76.851, 100.724] | 320.0 | 498.9 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 274.60 | 8.50 | skarve | 12 | 11 | 65.06 |
| skarve-skv | 274.60 | 8.50 | terrio | 25 | none | -112.97 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 86.47 | — | 14.124 [13.761, 14.259] | 86.8 | 67.5 | 14.88 | ok |
| skarve-skv (P) | 6.12 | 0.071 [0.070, 0.073] | — | 6.5 | 50.9 | 14.76 | ok |
| exact-feature | 33.44 | 0.389 [0.376, 0.450] | 5.532 [5.278, 6.450] | 66.6 | 127.2 | 84.37 | ok |
| exact-raster | 34.98 | 0.403 [0.399, 0.512] | 5.755 [5.630, 7.174] | 88.6 | 151.5 | 84.20 | ok |
| gdal-feature | 32.27 | 0.374 [0.361, 0.448] | 5.184 [5.113, 6.502] | 66.3 | 138.3 | 80.35 | ok |
| gdal-raster | 66.10 | 0.762 [0.748, 0.801] | 10.752 [10.560, 11.556] | 190.1 | 180.1 | 80.30 | ok |
| terrio | 32.52 | 0.376 [0.366, 0.481] | 5.356 [5.169, 6.892] | 45.1 | 109.6 | 29.35 | ok |
| geotrellis-fractional | 261.69 | 3.039 [3.009, 3.349] | 42.791 [42.354, 44.388] | 290.0 | 427.9 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 274.60 | 8.50 | skarve | 4 | 4 | 766.98 |
| skarve-skv | 274.60 | 8.50 | gdal-feature | 11 | 9 | 111.78 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 91.72 | — | 6.634 [6.476, 6.662] | 92.1 | 69.1 | 14.88 | ok |
| skarve-skv (P) | 13.95 | 0.151 [0.150, 0.154] | — | 15.6 | 54.4 | 14.88 | ok |
| exact-feature | 67.66 | 0.733 [0.725, 0.764] | 4.869 [4.834, 4.952] | 67.7 | 116.8 | 84.10 | ok |
| exact-raster | 43.94 | 0.478 [0.472, 0.490] | 3.172 [3.094, 3.265] | 97.6 | 143.5 | 84.33 | ok |
| gdal-feature | 66.58 | 0.723 [0.721, 0.731] | 4.809 [4.745, 4.857] | 66.7 | 117.2 | 80.30 | ok |
| gdal-raster | 73.41 | 0.797 [0.786, 0.817] | 5.298 [5.218, 5.371] | 192.4 | 179.0 | 80.28 | ok |
| terrio | 51.60 | 0.563 [0.541, 0.595] | 3.738 [3.550, 3.941] | 82.1 | 115.1 | 29.34 | ok |
| geotrellis-fractional | 4,927.97 | 53.757 [52.299, 55.847] | 356.436 [344.797, 367.031] | 15,070.0 | 508.4 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 274.60 | 8.50 | skarve | 4 | 4 | 751.31 |
| skarve-skv | 274.60 | 8.50 | exact-raster | 10 | 9 | 126.64 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 77.28 | — | 2.420 [2.330, 2.551] | 218.5 | 94.2 | 14.76 | ok |
| skarve-skv (P) | 31.01 | 0.413 [0.392, 0.429] | — | 50.3 | 59.3 | 14.79 | ok |
| exact-feature | 139.44 | 1.869 [1.763, 1.927] | 4.490 [4.413, 4.597] | 139.6 | 123.8 | 84.01 | ok |
| exact-raster | 96.17 | 1.266 [1.212, 1.303] | 3.079 [3.035, 3.126] | 149.5 | 144.4 | 84.36 | ok |
| gdal-feature | 120.02 | 1.607 [1.519, 1.682] | 3.871 [3.840, 4.004] | 120.4 | 134.7 | 80.23 | ok |
| gdal-raster | 110.91 | 1.482 [1.407, 1.533] | 3.580 [3.551, 3.633] | 229.2 | 180.4 | 80.26 | ok |
| terrio | 54.94 | 0.699 [0.675, 0.768] | 1.782 [1.579, 1.848] | 132.6 | 140.2 | 29.23 | ok |
| geotrellis-fractional | 2,361.91 | 31.550 [29.971, 32.272] | 76.209 [74.597, 77.124] | 8,650.0 | 700.0 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 274.60 | 8.50 | skarve | 6 | 7 | 310.01 |
| skarve-skv | 274.60 | 8.50 | terrio | 12 | 12 | 25.23 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 29.79 | — | 1.011 [0.895, 1.025] | 65.1 | 60.3 | 14.88 | ok |
| skarve-skv (P) | 33.00 | 0.989 [0.975, 1.117] | — | 70.9 | 61.1 | 14.87 | ok |
| exact-feature | 62.98 | 2.108 [1.849, 2.151] | 2.033 [1.869, 2.197] | 63.0 | 95.2 | 84.19 | ok |
| exact-raster | 52.77 | 1.793 [1.554, 1.851] | 1.695 [1.579, 1.836] | 52.8 | 98.0 | 84.24 | ok |
| gdal-feature | 35.52 | 1.193 [1.049, 1.214] | 1.146 [1.049, 1.242] | 35.5 | 93.6 | 80.17 | ok |
| gdal-raster | 36.27 | 1.210 [1.067, 1.238] | 1.101 [1.061, 1.255] | 36.3 | 96.5 | 80.29 | ok |
| terrio | 48.36 | 1.623 [1.412, 1.652] | 1.479 [1.421, 1.673] | 168.6 | 91.5 | 29.34 | ok |
| geotrellis-fractional | 23,677.94 | 789.132 [698.042, 809.072] | 714.510 [696.979, 829.478] | 88,970.0 | 539.7 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.94 | 0.12 | skarve | no finite | none | -13.82 |
| skarve-skv | 7.94 | 0.12 | gdal-feature | 4 | 2 | 48.93 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 145.17 | — | 5.831 [5.623, 6.054] | 521.8 | 118.5 | 14.80 | ok |
| skarve-skv (P) | 24.66 | 0.171 [0.165, 0.178] | — | 80.3 | 61.6 | 14.77 | ok |
| exact-feature | 360.26 | 2.484 [2.434, 2.524] | 14.575 [14.124, 14.714] | 361.2 | 135.3 | 84.28 | ok |
| exact-raster | 263.52 | 1.815 [1.776, 1.850] | 10.680 [10.317, 10.724] | 317.8 | 162.8 | 84.33 | ok |
| gdal-feature | 230.51 | 1.583 [1.557, 1.615] | 9.318 [9.100, 9.419] | 231.9 | 143.0 | 80.28 | ok |
| gdal-raster | 218.43 | 1.529 [1.474, 1.535] | 8.829 [8.588, 8.918] | 343.9 | 180.6 | 80.26 | ok |
| terrio | 58.25 | 0.407 [0.395, 0.411] | 2.346 [2.321, 2.488] | 151.2 | 156.1 | 29.24 | ok |
| geotrellis-fractional | 3,215.90 | 22.159 [21.462, 22.734] | 130.462 [124.921, 131.704] | 12,010.0 | 588.2 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 274.60 | 8.50 | skarve | 3 | 3 | 1,289.96 |
| skarve-skv | 274.60 | 8.50 | terrio | 9 | 9 | 170.57 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.01 | — | 1.534 [1.473, 1.591] | 126.5 | 87.7 | 14.88 | ok |
| skarve-skv (P) | 24.92 | 0.652 [0.629, 0.679] | — | 78.8 | 63.3 | 14.79 | ok |
| exact-feature | 320.88 | 8.462 [8.303, 8.877] | 13.045 [12.831, 13.289] | 324.7 | 136.1 | 84.38 | ok |
| exact-raster | 212.33 | 5.644 [5.429, 5.756] | 8.567 [8.446, 8.616] | 245.4 | 147.2 | 84.00 | ok |
| gdal-feature | 99.27 | 2.629 [2.480, 2.699] | 4.033 [3.897, 4.095] | 103.5 | 127.7 | 80.15 | ok |
| gdal-raster | 72.61 | 1.911 [1.851, 1.972] | 2.908 [2.889, 2.976] | 160.6 | 167.4 | 80.21 | ok |
| terrio | 63.07 | 1.674 [1.604, 1.728] | 2.546 [2.471, 2.653] | 190.4 | 167.1 | 29.24 | ok |
| geotrellis-fractional | 6,921.24 | 181.112 [174.584, 186.722] | 277.805 [275.233, 280.708] | 26,670.0 | 977.9 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 80.25 | 2.21 | skarve | 7 | 7 | 93.21 |
| skarve-skv | 80.25 | 2.21 | terrio | 3 | 2 | 423.56 |

## PostGIS Raster · [sql-63efb72](../data/rc/public/sql/measured/sql-63efb72)

Intel(R) Xeon(R) 6975P-C · Local database session · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52093718341](https://github.com/FlorentCf/skarve/actions/runs/52093718341) · [Measured build and worker](../data/rc/public/sql/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.15 | — | 10.975 [10.599, 11.870] | 20.1 | 56.5 | 14.88 | — | ok |
| skarve-skv (P) | 1.86 | 0.091 [0.084, 0.094] | — | 1.8 | 51.1 | 14.82 | — | ok |
| exact-feature | 12.38 | 0.618 [0.608, 0.630] | 6.895 [6.480, 7.206] | 12.3 | 97.7 | 84.31 | — | ok |
| exact-raster | 50.83 | 2.487 [2.114, 2.637] | 26.563 [23.199, 29.687] | 50.8 | 134.1 | 84.45 | — | ok |
| gdal-feature | 12.56 | 0.625 [0.614, 0.634] | 6.886 [6.614, 7.296] | 12.5 | 97.4 | 80.32 | — | ok |
| gdal-raster | 70.96 | 3.527 [3.437, 3.594] | 38.232 [37.593, 41.747] | 70.9 | 170.1 | 80.22 | — | ok |
| terrio | 9.56 | 0.477 [0.455, 0.495] | 5.223 [5.082, 5.687] | 9.5 | 80.1 | 29.22 | — | ok |
| postgis-64 (P) | 4.88 | 0.246 [0.236, 0.260] | 2.819 [2.532, 2.913] | 2.6 | 220.9 | 210.95 | 88.70 | ok |
| postgis-128 (P) | 4.87 | 0.240 [0.228, 0.256] | 2.711 [2.470, 2.807] | 2.7 | 220.9 | 210.94 | 88.20 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 320.11 | 8.50 | skarve | 18 | none | -80.86 |
| skarve-skv | 320.11 | 8.50 | terrio | 42 | none | -217.68 |
| postgis-64 | 344.00 | 11.42 | skarve | 23 | none | -145.81 |
| postgis-64 | 344.00 | 11.42 | terrio | 74 | none | -282.63 |
| postgis-128 | 337.63 | 10.47 | skarve | 23 | none | -137.72 |
| postgis-128 | 337.63 | 10.47 | terrio | 72 | none | -274.54 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 65.97 | — | 14.150 [13.956, 14.366] | 65.9 | 67.7 | 14.80 | — | ok |
| skarve-skv (P) | 4.68 | 0.071 [0.070, 0.072] | — | 4.6 | 51.5 | 14.77 | — | ok |
| exact-feature | 44.76 | 0.679 [0.659, 0.702] | 9.473 [9.271, 9.861] | 44.7 | 115.2 | 84.36 | — | ok |
| exact-raster | 56.36 | 0.851 [0.783, 0.910] | 11.979 [10.943, 12.805] | 56.3 | 140.0 | 84.47 | — | ok |
| gdal-feature | 45.38 | 0.692 [0.674, 0.702] | 9.718 [9.448, 9.885] | 45.3 | 114.8 | 80.33 | — | ok |
| gdal-raster | 78.99 | 1.193 [1.184, 1.227] | 16.975 [16.600, 17.371] | 79.0 | 172.1 | 80.30 | — | ok |
| terrio | 33.83 | 0.515 [0.491, 0.524] | 7.101 [6.926, 7.423] | 33.8 | 99.0 | 29.25 | — | ok |
| postgis-64 (P) | 16.67 | 0.252 [0.252, 0.262] | 3.609 [3.497, 3.747] | 13.2 | 221.2 | 211.14 | 89.31 | ok |
| postgis-128 (P) | 31.58 | 0.479 [0.471, 0.489] | 6.797 [6.636, 6.935] | 33.1 | 220.8 | 210.85 | 90.14 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 320.11 | 8.50 | skarve | 6 | 6 | 474.48 |
| skarve-skv | 320.11 | 8.50 | terrio | 11 | 12 | 55.25 |
| postgis-64 | 344.00 | 11.42 | skarve | 7 | 8 | 293.32 |
| postgis-64 | 344.00 | 11.42 | terrio | 21 | none | -125.90 |
| postgis-128 | 337.63 | 10.47 | skarve | 10 | 10 | 107.39 |
| postgis-128 | 337.63 | 10.47 | terrio | 150 | none | -311.84 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 70.74 | — | 6.276 [6.209, 6.426] | 70.7 | 69.6 | 14.88 | — | ok |
| skarve-skv (P) | 11.28 | 0.159 [0.156, 0.161] | — | 11.3 | 54.2 | 14.84 | — | ok |
| exact-feature | 53.41 | 0.753 [0.742, 0.761] | 4.729 [4.652, 4.832] | 52.9 | 106.6 | 84.10 | — | ok |
| exact-raster | 57.38 | 0.811 [0.805, 0.821] | 5.083 [5.011, 5.358] | 57.1 | 138.0 | 84.40 | — | ok |
| gdal-feature | 50.27 | 0.714 [0.681, 0.734] | 4.485 [4.286, 4.568] | 50.2 | 110.1 | 80.33 | — | ok |
| gdal-raster | 85.47 | 1.206 [1.187, 1.231] | 7.632 [7.467, 7.765] | 85.5 | 171.0 | 80.25 | — | ok |
| terrio | 54.44 | 0.769 [0.749, 0.787] | 4.806 [4.747, 4.952] | 54.4 | 96.5 | 29.33 | — | ok |
| postgis-64 (P) | 89.05 | 1.260 [1.246, 1.268] | 7.881 [7.784, 8.009] | 84.3 | 223.5 | 210.97 | 90.71 | ok |
| postgis-128 (P) | 103.42 | 1.459 [1.453, 1.473] | 9.175 [9.048, 9.276] | 104.1 | 223.5 | 210.89 | 90.73 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 320.11 | 8.50 | skarve | 6 | 6 | 453.44 |
| skarve-skv | 320.11 | 8.50 | gdal-feature | 9 | 9 | 185.53 |
| postgis-64 | 344.00 | 11.42 | skarve | no finite | none | -580.85 |
| postgis-64 | 344.00 | 11.42 | gdal-feature | no finite | none | -848.76 |
| postgis-128 | 337.63 | 10.47 | skarve | no finite | none | -761.61 |
| postgis-128 | 337.63 | 10.47 | gdal-feature | no finite | none | -1,029.52 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.36 | — | 0.961 [0.937, 0.970] | 40.3 | 56.5 | 14.88 | — | ok |
| skarve-skv (P) | 42.11 | 1.040 [1.031, 1.067] | — | 42.1 | 56.5 | 14.78 | — | ok |
| exact-feature | 46.70 | 1.162 [1.151, 1.170] | 1.103 [1.097, 1.122] | 46.6 | 95.3 | 84.37 | — | ok |
| exact-raster | 40.04 | 0.996 [0.980, 1.004] | 0.942 [0.937, 0.962] | 40.0 | 98.2 | 84.27 | — | ok |
| gdal-feature | 26.98 | 0.668 [0.663, 0.675] | 0.640 [0.632, 0.645] | 27.0 | 93.6 | 80.26 | — | ok |
| gdal-raster | 27.42 | 0.679 [0.675, 0.689] | 0.650 [0.646, 0.659] | 27.4 | 96.5 | 80.32 | — | ok |
| terrio | 82.51 | 2.038 [2.027, 2.063] | 1.959 [1.930, 1.983] | 82.5 | 85.7 | 29.33 | — | ok |
| postgis-64 (P) | 130.85 | 3.249 [3.213, 3.306] | 3.111 [3.080, 3.133] | 131.9 | 256.6 | 210.80 | 89.63 | ok |
| postgis-128 (P) | 121.38 | 3.019 [2.989, 3.040] | 2.896 [2.882, 2.911] | 121.9 | 256.9 | 211.09 | 89.45 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.48 | 0.12 | skarve | no finite | none | -29.51 |
| skarve-skv | 5.48 | 0.12 | gdal-feature | no finite | none | -203.09 |
| postgis-64 | 70.89 | 0.23 | skarve | no finite | none | -1,265.95 |
| postgis-64 | 70.89 | 0.23 | gdal-feature | no finite | none | -1,439.53 |
| postgis-128 | 70.49 | 0.22 | skarve | no finite | none | -1,131.43 |
| postgis-128 | 70.49 | 0.22 | gdal-feature | no finite | none | -1,305.01 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 91.18 | — | 2.769 [2.758, 2.779] | 91.1 | 76.1 | 14.88 | — | ok |
| skarve-skv (P) | 32.93 | 0.361 [0.360, 0.363] | — | 32.9 | 54.7 | 14.87 | — | ok |
| exact-feature | 108.37 | 1.191 [1.182, 1.202] | 3.298 [3.261, 3.339] | 108.3 | 120.1 | 84.33 | — | ok |
| exact-raster | 97.09 | 1.065 [1.057, 1.076] | 2.947 [2.937, 2.969] | 97.1 | 136.0 | 84.17 | — | ok |
| gdal-feature | 95.18 | 1.043 [1.029, 1.052] | 2.884 [2.860, 2.905] | 95.2 | 119.8 | 80.32 | — | ok |
| gdal-raster | 114.74 | 1.259 [1.247, 1.278] | 3.485 [3.462, 3.537] | 114.7 | 172.2 | 80.27 | — | ok |
| terrio | 70.56 | 0.772 [0.761, 0.786] | 2.141 [2.105, 2.169] | 70.5 | 129.1 | 29.33 | — | ok |
| postgis-64 (P) | 476.07 | 5.232 [5.203, 5.250] | 14.483 [14.410, 14.554] | 478.1 | 231.6 | 211.01 | 92.52 | ok |
| postgis-128 (P) | 445.85 | 4.892 [4.865, 4.906] | 13.541 [13.475, 13.630] | 448.1 | 231.5 | 210.94 | 92.29 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 320.11 | 8.50 | skarve | 6 | 6 | 436.31 |
| skarve-skv | 320.11 | 8.50 | terrio | 9 | 9 | 168.97 |
| postgis-64 | 344.00 | 11.42 | skarve | no finite | none | -5,353.20 |
| postgis-64 | 344.00 | 11.42 | terrio | no finite | none | -5,620.55 |
| postgis-128 | 337.63 | 10.47 | skarve | no finite | none | -4,949.50 |
| postgis-128 | 337.63 | 10.47 | terrio | no finite | none | -5,216.85 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 97.01 | — | 2.197 [2.174, 2.204] | 97.0 | 80.2 | 14.84 | — | ok |
| skarve-skv (P) | 44.22 | 0.455 [0.454, 0.460] | — | 44.2 | 55.1 | 14.80 | — | ok |
| exact-feature | 267.99 | 2.769 [2.740, 2.784] | 6.049 [6.027, 6.082] | 267.9 | 122.1 | 84.38 | — | ok |
| exact-raster | 225.34 | 2.329 [2.295, 2.350] | 5.104 [5.052, 5.139] | 225.3 | 139.0 | 84.52 | — | ok |
| gdal-feature | 171.51 | 1.775 [1.743, 1.788] | 3.867 [3.848, 3.896] | 171.4 | 120.0 | 80.35 | — | ok |
| gdal-raster | 195.93 | 2.026 [1.999, 2.038] | 4.424 [4.406, 4.449] | 195.9 | 173.9 | 80.17 | — | ok |
| terrio | 86.59 | 0.893 [0.883, 0.915] | 1.955 [1.919, 1.997] | 86.6 | 138.8 | 29.31 | — | ok |
| postgis-64 (P) | 1,077.58 | 11.108 [11.061, 11.209] | 24.325 [24.269, 24.474] | 1,081.0 | 229.3 | 210.93 | 92.29 | ok |
| postgis-128 (P) | 1,012.42 | 10.475 [10.417, 10.530] | 22.897 [22.776, 23.061] | 1,011.0 | 229.3 | 210.95 | 90.81 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 320.11 | 8.50 | skarve | 7 | 7 | 364.98 |
| skarve-skv | 320.11 | 8.50 | terrio | 8 | 8 | 232.21 |
| postgis-64 | 344.00 | 11.42 | skarve | no finite | none | -13,090.38 |
| postgis-64 | 344.00 | 11.42 | terrio | no finite | none | -13,223.16 |
| postgis-128 | 337.63 | 10.47 | skarve | no finite | none | -12,276.33 |
| postgis-128 | 337.63 | 10.47 | terrio | no finite | none | -12,409.11 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.00 | — | 1.471 [1.458, 1.490] | 52.9 | 72.6 | 14.84 | — | ok |
| skarve-skv (P) | 35.96 | 0.680 [0.671, 0.686] | — | 35.9 | 56.9 | 14.77 | — | ok |
| exact-feature | 221.61 | 4.181 [4.092, 4.235] | 6.165 [6.050, 6.215] | 221.5 | 122.1 | 84.18 | — | ok |
| exact-raster | 171.47 | 3.226 [3.190, 3.279] | 4.772 [4.733, 4.862] | 171.4 | 147.2 | 84.30 | — | ok |
| gdal-feature | 44.01 | 0.832 [0.826, 0.847] | 1.226 [1.222, 1.236] | 44.0 | 119.1 | 80.20 | — | ok |
| gdal-raster | 81.99 | 1.547 [1.526, 1.583] | 2.287 [2.246, 2.361] | 82.0 | 187.0 | 80.44 | — | ok |
| terrio | 97.88 | 1.848 [1.813, 1.880] | 2.720 [2.668, 2.773] | 97.9 | 144.3 | 29.25 | — | ok |
| postgis-64 (P) | 1,028.20 | 19.396 [19.339, 19.584] | 28.615 [28.483, 28.818] | 1,026.8 | 225.6 | 211.03 | 84.24 | ok |
| postgis-128 (P) | 1,030.87 | 19.450 [19.394, 19.627] | 28.699 [28.548, 28.913] | 1,027.2 | 225.6 | 211.07 | 82.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 109.87 | 2.21 | skarve | 7 | 7 | 111.42 |
| skarve-skv | 109.87 | 2.21 | gdal-feature | 14 | 13 | 3.89 |
| postgis-64 | 284.49 | 3.09 | skarve | no finite | none | -12,964.28 |
| postgis-64 | 284.49 | 3.09 | gdal-feature | no finite | none | -13,071.81 |
| postgis-128 | 278.95 | 2.77 | skarve | no finite | none | -13,001.61 |
| postgis-128 | 278.95 | 2.77 | gdal-feature | no finite | none | -13,109.14 |

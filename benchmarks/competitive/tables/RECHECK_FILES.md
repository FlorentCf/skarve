# Environmental data, source versions and large batches · `3071aa4`

[Report](../RECHECK.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/recheck/export/cells.csv) · [Paired records](../data/recheck/export/pairs.csv) · [Preprocessing](../data/recheck/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/recheck/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Native commands · [native-cli](../data/recheck/public/commands/measured/native-cli)

AMD EPYC 9V74 80-Core Processor · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52344936665](https://github.com/FlorentCf/skarve/actions/runs/52344936665) · [Measured build and worker](../data/recheck/public/commands/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.22 | — | 5.013 [4.951, 5.140] | 13.1 | 15.4 | 0.04 | ok |
| skarve-skv (P) | 2.62 | 0.199 [0.195, 0.202] | — | 2.6 | 10.8 | 0.04 | ok |
| cpp-feature | 40.69 | 3.094 [3.041, 3.134] | 15.576 [15.246, 15.899] | 40.6 | 66.7 | 0.04 | ok |
| cpp-raster | 81.53 | 6.160 [6.126, 6.239] | 30.935 [30.463, 31.535] | 81.4 | 98.3 | 0.04 | ok |
| cpp-parallel | 82.44 | 6.258 [6.191, 6.302] | 31.144 [30.796, 32.093] | 82.4 | 98.5 | 0.04 | ok |
| cpp-parallel-small | 54.57 | 4.146 [4.068, 4.203] | 20.839 [20.360, 21.017] | 54.5 | 74.5 | 0.04 | ok |
| gdal-feature | 38.88 | 2.941 [2.922, 2.981] | 14.882 [14.613, 15.079] | 38.8 | 66.1 | 0.04 | ok |
| gdal-raster | 100.05 | 7.602 [7.520, 7.680] | 38.214 [37.635, 38.925] | 100.0 | 134.1 | 0.04 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.06 | 8.50 | skarve | 34 | none | -216.88 |
| skarve-skv | 354.06 | 8.50 | gdal-feature | 10 | 10 | 118.02 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.54 | — | 4.626 [4.528, 4.993] | 14.0 | 15.5 | 0.04 | ok |
| skarve-skv (P) | 2.92 | 0.216 [0.200, 0.221] | — | 3.3 | 11.1 | 0.04 | ok |
| cpp-feature | 41.39 | 3.041 [3.019, 3.089] | 14.219 [13.902, 15.114] | 41.3 | 66.5 | 0.04 | ok |
| cpp-raster | 58.48 | 4.333 [4.273, 4.465] | 19.874 [19.647, 21.877] | 105.6 | 101.8 | 0.04 | ok |
| cpp-parallel | 59.31 | 4.375 [4.314, 4.507] | 20.535 [19.952, 22.116] | 109.8 | 101.9 | 0.04 | ok |
| cpp-parallel-small | 51.01 | 3.773 [3.656, 3.835] | 17.447 [17.005, 18.882] | 70.8 | 77.1 | 0.04 | ok |
| gdal-feature | 39.18 | 2.891 [2.859, 2.919] | 13.347 [13.206, 14.462] | 39.1 | 66.2 | 0.04 | ok |
| gdal-raster | 82.66 | 6.113 [6.007, 6.227] | 28.523 [27.549, 31.026] | 192.2 | 137.7 | 0.04 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 20 | none | -69.59 |
| skarve-skv | 207.89 | 8.50 | gdal-feature | 6 | 6 | 263.59 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.33 | — | 6.108 [6.000, 6.243] | 40.3 | 21.9 | 0.04 | ok |
| skarve-skv (P) | 6.62 | 0.164 [0.160, 0.167] | — | 6.6 | 11.2 | 0.04 | ok |
| cpp-feature | 73.95 | 1.826 [1.811, 1.854] | 11.167 [11.023, 11.422] | 73.9 | 77.9 | 0.04 | ok |
| cpp-raster | 91.99 | 2.284 [2.267, 2.301] | 13.909 [13.760, 14.316] | 91.9 | 100.1 | 0.04 | ok |
| cpp-parallel | 93.31 | 2.315 [2.303, 2.329] | 14.095 [13.876, 14.514] | 93.2 | 105.3 | 0.04 | ok |
| cpp-parallel-small | 78.42 | 1.945 [1.931, 1.962] | 11.877 [11.649, 12.162] | 78.3 | 84.2 | 0.04 | ok |
| gdal-feature | 71.29 | 1.766 [1.755, 1.786] | 10.785 [10.661, 11.047] | 71.2 | 81.4 | 0.04 | ok |
| gdal-raster | 108.53 | 2.690 [2.673, 2.708] | 16.419 [16.208, 16.792] | 108.4 | 134.1 | 0.04 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.06 | 8.50 | skarve | 11 | 11 | 84.47 |
| skarve-skv | 354.06 | 8.50 | gdal-feature | 6 | 6 | 488.14 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.82 | — | 5.837 [5.774, 5.941] | 41.3 | 22.1 | 0.04 | ok |
| skarve-skv (P) | 6.99 | 0.171 [0.168, 0.173] | — | 7.5 | 11.5 | 0.04 | ok |
| cpp-feature | 60.25 | 1.477 [1.469, 1.506] | 8.674 [8.555, 8.850] | 88.3 | 83.7 | 0.04 | ok |
| cpp-raster | 69.17 | 1.700 [1.677, 1.713] | 9.920 [9.760, 10.169] | 114.8 | 103.6 | 0.04 | ok |
| cpp-parallel | 70.34 | 1.721 [1.715, 1.738] | 10.060 [9.973, 10.267] | 120.9 | 102.0 | 0.04 | ok |
| cpp-parallel-small | 62.73 | 1.543 [1.513, 1.564] | 9.005 [8.825, 9.315] | 123.6 | 94.6 | 0.04 | ok |
| gdal-feature | 57.33 | 1.405 [1.398, 1.423] | 8.227 [8.132, 8.350] | 86.8 | 87.3 | 0.04 | ok |
| gdal-raster | 90.78 | 2.230 [2.212, 2.266] | 13.064 [12.905, 13.404] | 199.8 | 137.6 | 0.04 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 7 | 7 | 231.78 |
| skarve-skv | 207.89 | 8.50 | gdal-feature | 5 | 5 | 448.75 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 93.93 | — | 1.634 [1.629, 1.638] | 93.8 | 33.2 | 6.62 | ok |
| skarve-skv (P) | 57.54 | 0.612 [0.610, 0.614] | — | 57.5 | 15.5 | 6.62 | ok |
| cpp-feature | 122.60 | 1.306 [1.302, 1.312] | 2.133 [2.125, 2.148] | 122.5 | 83.4 | 6.24 | ok |
| cpp-raster | 133.22 | 1.415 [1.402, 1.428] | 2.311 [2.305, 2.328] | 133.1 | 100.4 | 6.24 | ok |
| cpp-parallel | 134.03 | 1.426 [1.418, 1.428] | 2.328 [2.320, 2.334] | 133.9 | 100.6 | 6.24 | ok |
| cpp-parallel-small | 131.40 | 1.399 [1.393, 1.410] | 2.283 [2.272, 2.295] | 131.2 | 92.2 | 6.24 | ok |
| gdal-feature | 117.79 | 1.254 [1.249, 1.256] | 2.045 [2.039, 2.058] | 117.7 | 83.0 | 6.24 | ok |
| gdal-raster | 145.98 | 1.550 [1.542, 1.559] | 2.538 [2.523, 2.552] | 145.9 | 135.6 | 6.24 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.06 | 8.50 | skarve | 10 | 10 | 120.71 |
| skarve-skv | 354.06 | 8.50 | gdal-feature | 6 | 6 | 430.55 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.63 | — | 1.486 [1.427, 1.595] | 111.8 | 39.0 | 6.62 | ok |
| skarve-skv (P) | 36.92 | 0.673 [0.627, 0.701] | — | 71.4 | 17.2 | 6.62 | ok |
| cpp-feature | 125.02 | 2.239 [2.109, 2.380] | 3.381 [3.308, 3.528] | 125.3 | 81.2 | 6.24 | ok |
| cpp-raster | 109.45 | 1.969 [1.854, 2.072] | 2.975 [2.909, 3.009] | 156.7 | 103.6 | 6.24 | ok |
| cpp-parallel | 110.28 | 1.970 [1.870, 2.090] | 3.000 [2.910, 3.045] | 161.7 | 103.7 | 6.24 | ok |
| cpp-parallel-small | 109.43 | 1.932 [1.861, 2.073] | 2.974 [2.835, 3.056] | 235.8 | 120.2 | 6.24 | ok |
| gdal-feature | 120.84 | 2.159 [2.039, 2.298] | 3.262 [3.189, 3.338] | 121.3 | 81.1 | 6.24 | ok |
| gdal-raster | 128.60 | 2.362 [2.149, 2.442] | 3.503 [3.379, 3.558] | 237.8 | 139.2 | 6.24 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 12 | 12 | 32.55 |
| skarve-skv | 207.89 | 8.50 | cpp-parallel-small | 3 | 4 | 726.74 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 139.98 | — | 1.322 [1.318, 1.326] | 139.7 | 37.3 | 68.68 | ok |
| skarve-skv (P) | 105.74 | 0.757 [0.754, 0.759] | — | 105.7 | 20.5 | 68.68 | ok |
| cpp-feature | 207.54 | 1.485 [1.476, 1.496] | 1.963 [1.957, 1.985] | 207.5 | 82.6 | 65.79 | ok |
| cpp-raster | 221.20 | 1.584 [1.571, 1.592] | 2.089 [2.080, 2.104] | 221.1 | 101.7 | 65.79 | ok |
| cpp-parallel | 223.13 | 1.595 [1.583, 1.600] | 2.105 [2.095, 2.115] | 223.0 | 101.8 | 65.79 | ok |
| cpp-parallel-small | 219.44 | 1.569 [1.564, 1.574] | 2.071 [2.066, 2.084] | 219.3 | 93.4 | 65.78 | ok |
| gdal-feature | 202.20 | 1.449 [1.437, 1.454] | 1.915 [1.901, 1.926] | 202.1 | 82.1 | 65.79 | ok |
| gdal-raster | 234.35 | 1.675 [1.665, 1.681] | 2.214 [2.203, 2.222] | 234.3 | 136.2 | 65.79 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.06 | 8.50 | skarve | 11 | 11 | 89.01 |
| skarve-skv | 354.06 | 8.50 | gdal-feature | 4 | 4 | 903.42 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.84 | — | 1.815 [1.739, 1.882] | 174.8 | 41.5 | 68.68 | ok |
| skarve-skv (P) | 40.87 | 0.551 [0.531, 0.575] | — | 146.8 | 17.6 | 68.68 | ok |
| cpp-feature | 215.31 | 2.939 [2.825, 3.010] | 5.307 [5.234, 5.338] | 216.8 | 84.3 | 65.79 | ok |
| cpp-raster | 198.42 | 2.674 [2.600, 2.791] | 4.859 [4.830, 4.953] | 245.8 | 103.7 | 65.79 | ok |
| cpp-parallel | 201.20 | 2.726 [2.609, 2.795] | 4.923 [4.849, 4.979] | 252.1 | 103.9 | 65.79 | ok |
| cpp-parallel-small | 137.94 | 1.865 [1.819, 1.947] | 3.402 [3.314, 3.473] | 380.0 | 121.1 | 65.78 | ok |
| gdal-feature | 213.95 | 2.927 [2.803, 3.002] | 5.262 [5.216, 5.327] | 216.7 | 83.9 | 65.79 | ok |
| gdal-raster | 215.39 | 2.963 [2.813, 3.021] | 5.276 [5.243, 5.381] | 325.7 | 139.8 | 65.79 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 7 | 7 | 223.79 |
| skarve-skv | 207.89 | 8.50 | cpp-parallel-small | 3 | 3 | 1,063.41 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.00 | — | 3.010 [2.993, 3.017] | 61.9 | 26.1 | 0.32 | ok |
| skarve-skv (P) | 20.59 | 0.332 [0.331, 0.334] | — | 20.5 | 12.2 | 0.32 | ok |
| cpp-feature | 77.22 | 1.248 [1.243, 1.262] | 3.756 [3.743, 3.800] | 77.1 | 75.5 | 0.30 | ok |
| cpp-raster | 97.24 | 1.564 [1.557, 1.580] | 4.707 [4.667, 4.767] | 97.2 | 99.4 | 0.30 | ok |
| cpp-parallel | 97.48 | 1.571 [1.565, 1.595] | 4.730 [4.711, 4.775] | 97.4 | 99.6 | 0.30 | ok |
| cpp-parallel-small | 82.86 | 1.337 [1.328, 1.347] | 4.030 [3.986, 4.078] | 82.8 | 79.8 | 0.30 | ok |
| gdal-feature | 75.31 | 1.215 [1.209, 1.233] | 3.658 [3.639, 3.720] | 75.2 | 75.5 | 0.30 | ok |
| gdal-raster | 115.47 | 1.867 [1.855, 1.879] | 5.628 [5.552, 5.696] | 115.4 | 134.1 | 0.30 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.06 | 8.50 | skarve | 9 | 9 | 185.30 |
| skarve-skv | 354.06 | 8.50 | gdal-feature | 7 | 7 | 363.71 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.38 | — | 2.994 [2.978, 3.034] | 62.9 | 26.3 | 0.32 | ok |
| skarve-skv (P) | 20.83 | 0.334 [0.330, 0.336] | — | 22.6 | 13.5 | 0.32 | ok |
| cpp-feature | 79.61 | 1.279 [1.269, 1.283] | 3.824 [3.808, 3.843] | 79.7 | 78.1 | 0.30 | ok |
| cpp-raster | 73.76 | 1.185 [1.175, 1.188] | 3.535 [3.520, 3.555] | 121.0 | 102.3 | 0.30 | ok |
| cpp-parallel | 74.51 | 1.192 [1.181, 1.207] | 3.571 [3.565, 3.591] | 125.5 | 102.2 | 0.30 | ok |
| cpp-parallel-small | 65.31 | 1.051 [1.010, 1.066] | 3.130 [3.042, 3.187] | 129.8 | 95.0 | 0.30 | ok |
| gdal-feature | 77.65 | 1.242 [1.237, 1.257] | 3.731 [3.706, 3.766] | 77.8 | 78.2 | 0.30 | ok |
| gdal-raster | 97.32 | 1.555 [1.539, 1.566] | 4.663 [4.612, 4.695] | 207.8 | 137.7 | 0.30 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 6 | 6 | 333.81 |
| skarve-skv | 207.89 | 8.50 | cpp-parallel-small | 5 | 5 | 365.79 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.14 | — | 1.000 [0.993, 1.013] | 48.1 | 19.8 | 10.77 | ok |
| skarve-skv (P) | 48.13 | 1.000 [0.987, 1.007] | — | 48.0 | 20.4 | 10.77 | ok |
| cpp-feature | 59.23 | 1.228 [1.214, 1.242] | 1.230 [1.214, 1.237] | 59.1 | 64.5 | 10.13 | ok |
| cpp-raster | 61.34 | 1.277 [1.257, 1.283] | 1.275 [1.262, 1.283] | 61.2 | 68.2 | 10.13 | ok |
| cpp-parallel | 62.60 | 1.296 [1.278, 1.306] | 1.300 [1.288, 1.307] | 62.5 | 68.6 | 10.13 | ok |
| cpp-parallel-small | 62.76 | 1.297 [1.278, 1.311] | 1.300 [1.278, 1.309] | 62.7 | 68.5 | 10.13 | ok |
| gdal-feature | 57.39 | 1.195 [1.176, 1.201] | 1.192 [1.184, 1.209] | 57.3 | 64.1 | 10.13 | ok |
| gdal-raster | 58.35 | 1.213 [1.202, 1.232] | 1.213 [1.203, 1.228] | 58.3 | 66.9 | 10.13 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.68 | 0.12 | skarve | 546 | none | -5.58 |
| skarve-skv | 6.68 | 0.12 | gdal-feature | 1 | 1 | 114.13 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 27.84 | — | 0.983 [0.972, 0.997] | 56.6 | 20.3 | 10.77 | ok |
| skarve-skv (P) | 28.28 | 1.018 [1.003, 1.029] | — | 59.6 | 21.5 | 10.77 | ok |
| cpp-feature | 58.37 | 2.087 [2.066, 2.110] | 2.060 [2.032, 2.094] | 58.3 | 64.4 | 10.13 | ok |
| cpp-raster | 60.27 | 2.164 [2.137, 2.204] | 2.132 [2.109, 2.165] | 60.2 | 67.6 | 10.13 | ok |
| cpp-parallel | 62.22 | 2.224 [2.205, 2.256] | 2.209 [2.157, 2.219] | 65.9 | 68.5 | 10.13 | ok |
| cpp-parallel-small | 61.67 | 2.215 [2.196, 2.248] | 2.181 [2.158, 2.206] | 65.4 | 68.5 | 10.13 | ok |
| gdal-feature | 56.22 | 2.007 [1.988, 2.037] | 1.972 [1.965, 2.010] | 56.1 | 64.1 | 10.13 | ok |
| gdal-raster | 57.37 | 2.056 [2.018, 2.091] | 2.027 [2.008, 2.063] | 57.3 | 66.9 | 10.13 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.49 | 0.12 | skarve | no finite | none | -11.85 |
| skarve-skv | 6.49 | 0.12 | gdal-feature | 1 | 1 | 355.06 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 113.91 | — | 1.047 [1.041, 1.054] | 113.8 | 43.1 | 55.80 | ok |
| skarve-skv (P) | 108.76 | 0.955 [0.949, 0.961] | — | 108.6 | 29.0 | 55.80 | ok |
| cpp-feature | 99.49 | 0.874 [0.869, 0.877] | 0.915 [0.902, 0.920] | 99.4 | 86.1 | 54.36 | ok |
| cpp-raster | 124.62 | 1.094 [1.082, 1.104] | 1.147 [1.129, 1.162] | 124.5 | 111.8 | 54.36 | ok |
| cpp-parallel | 126.83 | 1.115 [1.099, 1.122] | 1.164 [1.147, 1.172] | 126.7 | 112.0 | 54.36 | ok |
| cpp-parallel-small | 114.49 | 1.007 [0.994, 1.010] | 1.054 [1.042, 1.064] | 114.4 | 96.1 | 54.36 | ok |
| gdal-feature | 87.41 | 0.768 [0.764, 0.771] | 0.803 [0.798, 0.808] | 87.3 | 85.7 | 54.36 | ok |
| gdal-raster | 129.96 | 1.140 [1.135, 1.146] | 1.199 [1.186, 1.200] | 129.9 | 153.9 | 54.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 129.41 | 2.21 | skarve | 26 | none | -63.09 |
| skarve-skv | 129.41 | 2.21 | gdal-feature | no finite | none | -407.54 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.14 | — | 1.119 [1.105, 1.132] | 152.0 | 36.1 | 55.80 | ok |
| skarve-skv (P) | 41.28 | 0.894 [0.883, 0.905] | — | 147.5 | 17.7 | 55.80 | ok |
| cpp-feature | 112.37 | 2.440 [2.431, 2.453] | 2.712 [2.700, 2.763] | 117.4 | 84.4 | 54.36 | ok |
| cpp-raster | 101.05 | 2.181 [2.143, 2.217] | 2.454 [2.395, 2.475] | 128.8 | 92.1 | 54.36 | ok |
| cpp-parallel | 104.91 | 2.262 [2.233, 2.289] | 2.542 [2.481, 2.554] | 137.1 | 92.5 | 54.36 | ok |
| cpp-parallel-small | 95.98 | 2.075 [2.045, 2.112] | 2.324 [2.297, 2.353] | 209.1 | 128.5 | 54.36 | ok |
| gdal-feature | 111.29 | 2.412 [2.394, 2.447] | 2.695 [2.663, 2.729] | 120.0 | 84.1 | 54.36 | ok |
| gdal-raster | 98.66 | 2.145 [2.116, 2.188] | 2.405 [2.369, 2.425] | 176.1 | 134.9 | 54.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 62.86 | 2.21 | skarve | 13 | 13 | 0.03 |
| skarve-skv | 62.86 | 2.21 | cpp-parallel-small | 2 | 2 | 648.06 |

## Native commands with polygon output · [features-cli](../data/recheck/public/commands/measured/features-cli)

AMD EPYC 9V74 80-Core Processor · Cold process, native GeoJSON · [driver](https://github.com/FlorentCf/skarve/commit/1b1c266c33c35a1ab56f995b8b795c3283555780)

[Workflow 52344936665](https://github.com/FlorentCf/skarve/actions/runs/52344936665) · [Measured build and worker](../data/recheck/public/commands/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.47 | — | 4.935 [4.868, 5.137] | 13.4 | 15.5 | 5.08 | ok |
| skarve-skv (P) | 2.74 | 0.203 [0.195, 0.205] | — | 2.7 | 10.9 | 5.08 | ok |
| cpp-feature | 42.47 | 3.147 [3.134, 3.169] | 15.525 [15.388, 16.235] | 42.4 | 66.9 | 5.29 | ok |
| cpp-raster | 83.53 | 6.213 [6.174, 6.238] | 30.543 [30.067, 32.033] | 83.4 | 98.6 | 5.29 | ok |
| cpp-parallel | 84.80 | 6.278 [6.227, 6.383] | 30.975 [30.825, 31.884] | 84.7 | 98.7 | 5.29 | ok |
| cpp-parallel-small | 56.30 | 4.182 [4.153, 4.243] | 20.655 [20.307, 21.555] | 56.2 | 74.8 | 5.29 | ok |
| gdal-feature | 40.39 | 2.998 [2.968, 3.027] | 14.783 [14.546, 15.375] | 40.3 | 66.5 | 5.29 | ok |
| gdal-raster | 103.03 | 7.662 [7.609, 7.752] | 37.766 [37.248, 39.314] | 102.9 | 134.1 | 5.29 | ok |
| terrio-cli | 28.32 | 2.100 [2.087, 2.135] | 10.411 [10.265, 10.770] | 28.2 | 43.3 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.06 | 8.50 | skarve | 33 | none | -214.34 |
| skarve-skv | 354.06 | 8.50 | terrio-cli | 14 | none | -20.60 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.78 | — | 4.538 [4.461, 4.812] | 14.2 | 15.5 | 5.08 | ok |
| skarve-skv (P) | 3.01 | 0.220 [0.208, 0.224] | — | 3.4 | 11.2 | 5.08 | ok |
| cpp-feature | 42.25 | 3.069 [3.022, 3.127] | 13.911 [13.597, 14.245] | 42.2 | 66.8 | 5.29 | ok |
| cpp-raster | 60.02 | 4.330 [4.262, 4.391] | 19.858 [19.068, 20.233] | 107.8 | 102.1 | 5.29 | ok |
| cpp-parallel | 61.13 | 4.431 [4.370, 4.491] | 20.092 [19.497, 20.779] | 112.4 | 102.3 | 5.29 | ok |
| cpp-parallel-small | 52.34 | 3.748 [3.564, 3.814] | 17.240 [16.593, 17.516] | 72.1 | 77.4 | 5.29 | ok |
| gdal-feature | 40.07 | 2.897 [2.862, 2.931] | 13.255 [12.768, 13.562] | 40.0 | 66.5 | 5.29 | ok |
| gdal-raster | 84.37 | 6.093 [6.040, 6.184] | 27.890 [27.223, 29.554] | 195.9 | 137.7 | 5.29 | ok |
| terrio-cli | 27.03 | 1.963 [1.936, 1.986] | 8.913 [8.711, 9.172] | 33.6 | 44.1 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 20 | none | -66.73 |
| skarve-skv | 207.89 | 8.50 | terrio-cli | 9 | 9 | 104.59 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.82 | — | 6.057 [6.012, 6.120] | 40.7 | 22.0 | 5.08 | ok |
| skarve-skv (P) | 6.74 | 0.165 [0.163, 0.166] | — | 6.7 | 11.2 | 5.08 | ok |
| cpp-feature | 75.12 | 1.843 [1.835, 1.870] | 11.128 [11.073, 11.305] | 75.0 | 78.2 | 5.28 | ok |
| cpp-raster | 93.14 | 2.284 [2.261, 2.294] | 13.796 [13.711, 13.966] | 93.0 | 100.5 | 5.28 | ok |
| cpp-parallel | 94.64 | 2.318 [2.295, 2.337] | 14.043 [13.912, 14.195] | 94.5 | 105.6 | 5.28 | ok |
| cpp-parallel-small | 79.75 | 1.956 [1.948, 1.973] | 11.886 [11.749, 12.053] | 79.7 | 84.5 | 5.28 | ok |
| gdal-feature | 72.58 | 1.785 [1.767, 1.791] | 10.782 [10.686, 10.923] | 72.5 | 81.6 | 5.28 | ok |
| gdal-raster | 110.14 | 2.696 [2.683, 2.717] | 16.391 [16.191, 16.467] | 110.0 | 134.1 | 5.28 | ok |
| terrio-cli | 58.62 | 1.439 [1.426, 1.453] | 8.709 [8.628, 8.852] | 58.5 | 53.1 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.06 | 8.50 | skarve | 11 | 11 | 88.85 |
| skarve-skv | 354.06 | 8.50 | terrio-cli | 7 | 7 | 322.90 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.07 | — | 5.771 [5.741, 5.828] | 41.5 | 22.0 | 5.08 | ok |
| skarve-skv (P) | 7.11 | 0.173 [0.172, 0.174] | — | 7.6 | 11.2 | 5.08 | ok |
| cpp-feature | 61.54 | 1.500 [1.486, 1.517] | 8.674 [8.594, 8.745] | 89.7 | 84.0 | 5.28 | ok |
| cpp-raster | 70.15 | 1.702 [1.694, 1.726] | 9.904 [9.797, 9.960] | 116.5 | 103.9 | 5.28 | ok |
| cpp-parallel | 71.02 | 1.730 [1.710, 1.744] | 10.008 [9.897, 10.097] | 122.2 | 102.3 | 5.28 | ok |
| cpp-parallel-small | 63.90 | 1.560 [1.513, 1.574] | 8.989 [8.694, 9.095] | 123.0 | 94.9 | 5.28 | ok |
| gdal-feature | 58.73 | 1.430 [1.416, 1.441] | 8.245 [8.145, 8.430] | 88.3 | 87.7 | 5.28 | ok |
| gdal-raster | 92.32 | 2.241 [2.231, 2.258] | 12.982 [12.856, 13.172] | 203.4 | 137.8 | 5.28 | ok |
| terrio-cli | 46.96 | 1.140 [1.135, 1.155] | 6.567 [6.534, 6.690] | 65.8 | 58.0 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 7 | 7 | 234.29 |
| skarve-skv | 207.89 | 8.50 | terrio-cli | 6 | 6 | 309.87 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 107.70 | — | 1.516 [1.512, 1.518] | 107.6 | 34.2 | 1,290.13 | ok |
| skarve-skv (P) | 71.06 | 0.660 [0.659, 0.661] | — | 71.0 | 16.6 | 1,290.13 | ok |
| cpp-feature | 177.68 | 1.651 [1.639, 1.653] | 2.499 [2.486, 2.505] | 177.6 | 99.7 | 1,315.02 | ok |
| cpp-raster | 183.86 | 1.709 [1.698, 1.713] | 2.589 [2.575, 2.598] | 183.8 | 100.7 | 1,315.02 | ok |
| cpp-parallel | 184.67 | 1.714 [1.705, 1.733] | 2.597 [2.579, 2.611] | 184.6 | 100.9 | 1,315.02 | ok |
| cpp-parallel-small | 178.41 | 1.656 [1.648, 1.658] | 2.505 [2.499, 2.514] | 178.3 | 100.7 | 1,315.02 | ok |
| gdal-feature | 170.65 | 1.585 [1.576, 1.600] | 2.404 [2.387, 2.430] | 170.6 | 98.7 | 1,315.02 | ok |
| gdal-raster | 196.16 | 1.822 [1.801, 1.829] | 2.761 [2.730, 2.775] | 196.0 | 135.8 | 1,315.02 | ok |
| terrio-cli | 160.28 | 1.484 [1.442, 1.492] | 2.250 [2.175, 2.260] | 160.1 | 68.4 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.06 | 8.50 | skarve | 10 | 11 | 106.88 |
| skarve-skv | 354.06 | 8.50 | terrio-cli | 4 | 5 | 774.26 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.75 | — | 1.480 [1.360, 1.530] | 138.1 | 40.1 | 1,290.13 | ok |
| skarve-skv (P) | 45.11 | 0.676 [0.654, 0.735] | — | 88.6 | 18.0 | 1,290.13 | ok |
| cpp-feature | 180.12 | 2.718 [2.650, 2.913] | 3.995 [3.949, 4.097] | 180.5 | 97.0 | 1,315.02 | ok |
| cpp-raster | 160.64 | 2.414 [2.369, 2.595] | 3.559 [3.509, 3.633] | 208.0 | 103.9 | 1,315.02 | ok |
| cpp-parallel | 161.77 | 2.427 [2.371, 2.604] | 3.606 [3.519, 3.679] | 212.7 | 104.0 | 1,315.02 | ok |
| cpp-parallel-small | 161.16 | 2.454 [2.382, 2.516] | 3.603 [3.419, 3.678] | 287.1 | 120.5 | 1,315.02 | ok |
| gdal-feature | 174.59 | 2.610 [2.554, 2.844] | 3.892 [3.832, 3.934] | 175.1 | 96.1 | 1,315.02 | ok |
| gdal-raster | 177.76 | 2.667 [2.631, 2.876] | 3.938 [3.881, 4.025] | 288.9 | 139.5 | 1,315.02 | ok |
| terrio-cli | 164.20 | 2.439 [2.395, 2.689] | 3.663 [3.546, 3.717] | 404.4 | 80.2 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 10 | 10 | 63.80 |
| skarve-skv | 207.89 | 8.50 | cpp-raster | 2 | 2 | 1,297.70 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 149.24 | — | 1.293 [1.289, 1.297] | 149.2 | 37.8 | 816.91 | ok |
| skarve-skv (P) | 115.57 | 0.773 [0.771, 0.776] | — | 115.5 | 21.1 | 816.91 | ok |
| cpp-feature | 240.96 | 1.612 [1.607, 1.626] | 2.085 [2.075, 2.093] | 240.9 | 96.0 | 828.76 | ok |
| cpp-raster | 249.93 | 1.676 [1.667, 1.691] | 2.163 [2.155, 2.183] | 249.8 | 102.0 | 828.76 | ok |
| cpp-parallel | 252.67 | 1.694 [1.685, 1.703] | 2.187 [2.170, 2.202] | 252.6 | 102.1 | 828.76 | ok |
| cpp-parallel-small | 245.71 | 1.642 [1.636, 1.653] | 2.119 [2.116, 2.143] | 245.5 | 97.7 | 828.76 | ok |
| gdal-feature | 235.85 | 1.579 [1.573, 1.584] | 2.037 [2.032, 2.051] | 235.7 | 95.2 | 828.76 | ok |
| gdal-raster | 263.23 | 1.760 [1.752, 1.773] | 2.278 [2.264, 2.298] | 263.1 | 136.2 | 828.76 | ok |
| terrio-cli | 156.04 | 1.047 [1.034, 1.051] | 1.354 [1.333, 1.359] | 155.9 | 79.2 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.06 | 8.50 | skarve | 11 | 11 | 86.17 |
| skarve-skv | 354.06 | 8.50 | terrio-cli | 9 | 9 | 170.33 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.43 | — | 1.777 [1.720, 1.804] | 195.8 | 41.8 | 816.91 | ok |
| skarve-skv (P) | 46.30 | 0.563 [0.554, 0.582] | — | 158.4 | 18.1 | 816.91 | ok |
| cpp-feature | 252.31 | 3.059 [3.007, 3.187] | 5.438 [5.410, 5.507] | 253.8 | 97.7 | 828.76 | ok |
| cpp-raster | 227.77 | 2.755 [2.741, 2.881] | 4.914 [4.880, 4.977] | 275.4 | 104.0 | 828.76 | ok |
| cpp-parallel | 229.70 | 2.791 [2.724, 2.886] | 4.961 [4.928, 5.002] | 280.9 | 104.1 | 828.76 | ok |
| cpp-parallel-small | 170.85 | 2.091 [2.034, 2.112] | 3.674 [3.626, 3.714] | 415.9 | 121.5 | 828.76 | ok |
| gdal-feature | 249.56 | 3.036 [3.011, 3.142] | 5.397 [5.361, 5.505] | 252.5 | 97.0 | 828.76 | ok |
| gdal-raster | 244.09 | 2.958 [2.905, 3.090] | 5.280 [5.225, 5.314] | 356.0 | 139.8 | 828.76 | ok |
| terrio-cli | 200.90 | 2.460 [2.401, 2.543] | 4.344 [4.243, 4.506] | 550.0 | 90.4 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 6 | 7 | 261.63 |
| skarve-skv | 207.89 | 8.50 | cpp-parallel-small | 2 | 2 | 1,401.57 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 65.62 | — | 2.718 [2.709, 2.753] | 65.5 | 26.4 | 324.91 | ok |
| skarve-skv (P) | 24.13 | 0.368 [0.363, 0.369] | — | 24.0 | 12.8 | 324.91 | ok |
| cpp-feature | 90.88 | 1.384 [1.379, 1.397] | 3.764 [3.755, 3.797] | 90.8 | 79.1 | 331.28 | ok |
| cpp-raster | 110.18 | 1.675 [1.662, 1.684] | 4.569 [4.538, 4.594] | 110.1 | 99.8 | 331.28 | ok |
| cpp-parallel | 110.94 | 1.686 [1.678, 1.694] | 4.613 [4.571, 4.620] | 110.8 | 99.9 | 331.28 | ok |
| cpp-parallel-small | 94.09 | 1.431 [1.418, 1.438] | 3.893 [3.882, 3.923] | 94.0 | 80.1 | 331.28 | ok |
| gdal-feature | 88.37 | 1.345 [1.335, 1.359] | 3.670 [3.655, 3.680] | 88.3 | 79.0 | 331.27 | ok |
| gdal-raster | 128.49 | 1.953 [1.937, 1.962] | 5.331 [5.309, 5.344] | 128.4 | 134.1 | 331.27 | ok |
| terrio-cli | 119.85 | 1.823 [1.805, 1.843] | 4.964 [4.921, 5.012] | 119.7 | 56.5 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.06 | 8.50 | skarve | 9 | 9 | 187.64 |
| skarve-skv | 354.06 | 8.50 | gdal-feature | 6 | 6 | 482.85 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.06 | — | 2.711 [2.648, 2.722] | 66.5 | 26.5 | 324.91 | ok |
| skarve-skv (P) | 24.35 | 0.369 [0.367, 0.378] | — | 26.2 | 13.6 | 324.91 | ok |
| cpp-feature | 93.82 | 1.422 [1.413, 1.423] | 3.828 [3.764, 3.866] | 93.9 | 79.4 | 331.28 | ok |
| cpp-raster | 85.80 | 1.300 [1.294, 1.310] | 3.527 [3.469, 3.559] | 133.4 | 102.6 | 331.28 | ok |
| cpp-parallel | 87.69 | 1.323 [1.311, 1.353] | 3.585 [3.552, 3.640] | 138.7 | 102.6 | 331.28 | ok |
| cpp-parallel-small | 79.61 | 1.206 [1.168, 1.216] | 3.280 [3.145, 3.306] | 145.8 | 95.3 | 331.28 | ok |
| gdal-feature | 91.17 | 1.378 [1.371, 1.400] | 3.739 [3.678, 3.777] | 91.3 | 79.3 | 331.27 | ok |
| gdal-raster | 109.73 | 1.655 [1.643, 1.677] | 4.475 [4.402, 4.519] | 220.4 | 137.7 | 331.27 | ok |
| terrio-cli | 113.26 | 1.716 [1.695, 1.738] | 4.636 [4.540, 4.675] | 192.3 | 62.0 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 5 | 5 | 331.85 |
| skarve-skv | 207.89 | 8.50 | cpp-parallel-small | 4 | 4 | 526.96 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 99.60 | — | 1.000 [0.995, 1.005] | 99.5 | 22.9 | 5,182.06 | ok |
| skarve-skv (P) | 99.73 | 1.000 [0.995, 1.005] | — | 99.6 | 23.5 | 5,182.06 | ok |
| cpp-feature | 243.58 | 2.447 [2.429, 2.480] | 2.445 [2.435, 2.476] | 243.5 | 126.9 | 5,332.48 | ok |
| cpp-raster | 238.12 | 2.395 [2.386, 2.425] | 2.389 [2.383, 2.420] | 238.0 | 130.4 | 5,332.48 | ok |
| cpp-parallel | 239.65 | 2.406 [2.392, 2.427] | 2.414 [2.392, 2.435] | 239.6 | 130.6 | 5,332.48 | ok |
| cpp-parallel-small | 240.15 | 2.407 [2.399, 2.444] | 2.413 [2.403, 2.436] | 240.0 | 130.6 | 5,332.48 | ok |
| gdal-feature | 234.26 | 2.352 [2.344, 2.375] | 2.353 [2.342, 2.377] | 234.1 | 124.6 | 5,332.48 | ok |
| gdal-raster | 228.99 | 2.302 [2.286, 2.325] | 2.304 [2.283, 2.335] | 228.9 | 127.5 | 5,332.48 | ok |
| terrio-cli | 331.79 | 3.326 [3.302, 3.344] | 3.330 [3.311, 3.345] | 331.7 | 61.7 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.68 | 0.12 | skarve | no finite | none | -5.72 |
| skarve-skv | 6.68 | 0.12 | gdal-raster | 1 | 1 | 1,688.03 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.61 | — | 0.975 [0.967, 0.998] | 125.4 | 23.2 | 5,182.06 | ok |
| skarve-skv (P) | 55.53 | 1.026 [1.002, 1.035] | — | 129.5 | 24.6 | 5,182.06 | ok |
| cpp-feature | 243.74 | 4.459 [4.411, 4.557] | 4.388 [4.314, 4.429] | 243.6 | 126.9 | 5,332.48 | ok |
| cpp-raster | 239.24 | 4.384 [4.358, 4.413] | 4.274 [4.226, 4.402] | 239.1 | 130.4 | 5,332.48 | ok |
| cpp-parallel | 243.88 | 4.445 [4.408, 4.507] | 4.394 [4.272, 4.423] | 247.7 | 130.7 | 5,332.48 | ok |
| cpp-parallel-small | 241.64 | 4.410 [4.371, 4.495] | 4.351 [4.292, 4.404] | 245.1 | 130.5 | 5,332.48 | ok |
| gdal-feature | 233.41 | 4.269 [4.232, 4.379] | 4.226 [4.151, 4.247] | 233.3 | 124.6 | 5,332.48 | ok |
| gdal-raster | 230.67 | 4.190 [4.162, 4.281] | 4.137 [4.075, 4.178] | 230.5 | 127.6 | 5,332.48 | ok |
| terrio-cli | 325.80 | 5.970 [5.711, 6.127] | 5.789 [5.499, 6.010] | 868.8 | 65.9 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.49 | 0.12 | skarve | no finite | none | -37.55 |
| skarve-skv | 6.49 | 0.12 | gdal-raster | 1 | 1 | 2,248.40 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 128.11 | — | 1.045 [1.042, 1.048] | 128.0 | 44.0 | 1,266.65 | ok |
| skarve-skv (P) | 122.37 | 0.957 [0.954, 0.960] | — | 122.3 | 29.6 | 1,266.65 | ok |
| cpp-feature | 144.73 | 1.131 [1.125, 1.139] | 1.181 [1.178, 1.194] | 144.6 | 109.3 | 1,264.43 | ok |
| cpp-raster | 166.17 | 1.293 [1.279, 1.313] | 1.359 [1.346, 1.372] | 166.1 | 112.1 | 1,264.43 | ok |
| cpp-parallel | 168.63 | 1.316 [1.306, 1.320] | 1.378 [1.368, 1.384] | 168.4 | 112.5 | 1,264.43 | ok |
| cpp-parallel-small | 154.87 | 1.208 [1.197, 1.218] | 1.262 [1.248, 1.275] | 154.8 | 112.3 | 1,264.43 | ok |
| gdal-feature | 130.95 | 1.025 [1.021, 1.033] | 1.070 [1.069, 1.078] | 130.8 | 108.4 | 1,264.43 | ok |
| gdal-raster | 172.01 | 1.345 [1.331, 1.352] | 1.406 [1.395, 1.407] | 171.9 | 156.9 | 1,264.43 | ok |
| terrio-cli | 255.50 | 1.994 [1.973, 2.008] | 2.084 [2.072, 2.105] | 255.3 | 94.4 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 129.41 | 2.21 | skarve | 23 | none | -52.95 |
| skarve-skv | 129.41 | 2.21 | gdal-feature | 16 | none | -12.87 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 52.97 | — | 1.097 [1.086, 1.117] | 170.8 | 36.4 | 1,266.65 | ok |
| skarve-skv (P) | 48.34 | 0.911 [0.895, 0.920] | — | 166.4 | 18.4 | 1,266.65 | ok |
| cpp-feature | 162.36 | 3.055 [3.034, 3.087] | 3.364 [3.327, 3.413] | 167.4 | 107.7 | 1,264.43 | ok |
| cpp-raster | 140.60 | 2.652 [2.571, 2.710] | 2.902 [2.879, 2.962] | 168.7 | 94.3 | 1,264.43 | ok |
| cpp-parallel | 142.70 | 2.685 [2.630, 2.712] | 2.946 [2.914, 2.978] | 174.3 | 94.8 | 1,264.43 | ok |
| cpp-parallel-small | 138.37 | 2.598 [2.540, 2.674] | 2.872 [2.838, 2.916] | 249.9 | 141.7 | 1,264.43 | ok |
| gdal-feature | 157.62 | 2.965 [2.944, 2.987] | 3.266 [3.230, 3.299] | 166.7 | 106.8 | 1,264.43 | ok |
| gdal-raster | 140.06 | 2.627 [2.587, 2.653] | 2.907 [2.865, 2.927] | 215.6 | 137.8 | 1,264.43 | ok |
| terrio-cli | 289.32 | 5.411 [5.120, 5.529] | 5.962 [5.616, 6.039] | 832.0 | 101.2 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 62.86 | 2.21 | skarve | 14 | 13 | 1.70 |
| skarve-skv | 62.86 | 2.21 | cpp-parallel-small | 1 | 1 | 1,113.07 |

## New native GeoJSON commands with verified input pages · cold file cache · [page-cold-3071aa4](../data/recheck/public/commands/measured/page-cold-3071aa4)

AMD EPYC 9V74 80-Core Processor · Cold process, native GeoJSON · [driver](https://github.com/FlorentCf/skarve/commit/37b32e9cbe48d5bb529e7339e1d413962b4943ac)

[Workflow 52344936665](https://github.com/FlorentCf/skarve/actions/runs/52344936665) · [Measured build and worker](../data/recheck/public/commands/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 16.83 | — | 4.262 [3.879, 8.840] | 14.4 | 15.5 | 5.08 | ok |
| skarve-skv (P) | 4.02 | 0.235 [0.113, 0.258] | — | 3.4 | 11.0 | 5.08 | ok |
| cpp-feature | 44.43 | 2.607 [1.292, 2.876] | 11.178 [10.353, 12.423] | 41.9 | 66.9 | 5.29 | ok |
| cpp-raster | 75.88 | 4.086 [3.425, 5.302] | 18.674 [15.809, 45.031] | 101.5 | 102.0 | 5.29 | ok |
| cpp-parallel | 85.29 | 4.411 [3.378, 6.455] | 17.917 [16.366, 27.511] | 105.4 | 102.2 | 5.29 | ok |
| cpp-parallel-small | 61.76 | 3.520 [1.495, 7.906] | 14.835 [13.215, 35.932] | 70.5 | 77.4 | 5.29 | ok |
| gdal-feature | 43.04 | 2.506 [1.247, 2.922] | 10.826 [9.852, 12.321] | 39.7 | 66.5 | 5.29 | ok |
| gdal-raster | 94.79 | 5.553 [2.629, 5.704] | 23.241 [21.526, 25.190] | 191.2 | 137.8 | 5.29 | ok |
| terrio-cli | 58.25 | 2.791 [1.550, 9.930] | 12.235 [7.850, 39.040] | 33.8 | 43.9 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 17 | 5 | 5.72 |
| skarve-skv | 207.89 | 8.50 | gdal-feature | 6 | 5 | 557.62 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 49.94 | — | 4.865 [3.419, 7.152] | 42.1 | 22.1 | 5.08 | ok |
| skarve-skv (P) | 10.39 | 0.206 [0.140, 0.292] | — | 7.9 | 11.4 | 5.08 | ok |
| cpp-feature | 73.48 | 1.379 [1.112, 1.662] | 6.709 [4.956, 10.475] | 90.0 | 84.0 | 5.28 | ok |
| cpp-raster | 83.65 | 1.670 [1.271, 2.359] | 7.726 [5.584, 15.596] | 110.5 | 103.8 | 5.28 | ok |
| cpp-parallel | 82.87 | 1.626 [1.522, 2.228] | 7.913 [5.439, 21.306] | 115.8 | 102.3 | 5.28 | ok |
| cpp-parallel-small | 88.94 | 1.560 [1.084, 2.551] | 7.227 [5.637, 8.723] | 123.9 | 95.1 | 5.28 | ok |
| gdal-feature | 75.52 | 1.383 [1.016, 1.798] | 6.485 [5.642, 14.602] | 88.1 | 87.6 | 5.28 | ok |
| gdal-raster | 104.53 | 2.031 [1.805, 2.301] | 9.983 [7.022, 16.455] | 192.5 | 137.7 | 5.28 | ok |
| terrio-cli | 68.36 | 1.174 [1.079, 1.810] | 5.643 [4.041, 8.395] | 65.6 | 58.0 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 6 | 4 | 416.67 |
| skarve-skv | 207.89 | 8.50 | terrio-cli | 4 | 1 | 1,391.10 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.55 | — | 1.191 [1.075, 1.542] | 128.3 | 40.1 | 1,290.13 | ok |
| skarve-skv (P) | 60.23 | 0.840 [0.649, 0.931] | — | 91.2 | 18.2 | 1,290.13 | ok |
| cpp-feature | 206.22 | 2.712 [1.928, 3.129] | 3.326 [1.948, 3.765] | 181.6 | 97.0 | 1,315.02 | ok |
| cpp-raster | 173.85 | 2.266 [1.673, 2.460] | 2.892 [1.669, 3.137] | 202.7 | 103.9 | 1,315.02 | ok |
| cpp-parallel | 170.45 | 2.344 [1.640, 2.496] | 2.934 [1.610, 3.145] | 206.9 | 104.0 | 1,315.02 | ok |
| cpp-parallel-small | 171.78 | 2.265 [1.694, 2.486] | 2.819 [2.434, 3.012] | 286.1 | 121.7 | 1,315.02 | ok |
| gdal-feature | 193.67 | 2.664 [2.021, 2.773] | 3.147 [1.951, 3.372] | 176.2 | 96.1 | 1,315.02 | ok |
| gdal-raster | 190.39 | 2.559 [1.805, 2.737] | 3.196 [1.801, 3.335] | 279.6 | 139.6 | 1,315.02 | ok |
| terrio-cli | 174.40 | 2.405 [1.672, 2.473] | 2.855 [1.946, 3.472] | 392.7 | 75.2 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 16 | none | -184.85 |
| skarve-skv | 207.89 | 8.50 | cpp-parallel | 2 | 2 | 977.20 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.29 | — | 1.332 [0.945, 1.603] | 192.3 | 41.6 | 816.91 | ok |
| skarve-skv (P) | 74.34 | 0.751 [0.624, 1.059] | — | 159.0 | 18.0 | 816.91 | ok |
| cpp-feature | 269.75 | 3.019 [2.333, 3.118] | 3.614 [2.913, 4.418] | 253.7 | 97.7 | 828.76 | ok |
| cpp-raster | 236.82 | 2.664 [1.969, 2.799] | 3.250 [2.557, 3.966] | 269.8 | 104.0 | 828.76 | ok |
| cpp-parallel | 239.37 | 2.716 [1.990, 2.816] | 3.213 [2.615, 4.037] | 275.0 | 104.1 | 828.76 | ok |
| cpp-parallel-small | 193.50 | 2.070 [1.548, 2.398] | 2.432 [1.893, 3.658] | 413.3 | 120.5 | 828.76 | ok |
| gdal-feature | 269.05 | 3.013 [2.321, 3.259] | 3.537 [2.761, 5.225] | 253.3 | 96.9 | 828.76 | ok |
| gdal-raster | 258.00 | 2.885 [2.119, 3.040] | 3.484 [2.681, 4.509] | 351.6 | 139.8 | 828.76 | ok |
| terrio-cli | 186.69 | 2.043 [1.813, 2.142] | 2.488 [1.978, 3.246] | 460.5 | 89.7 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 14 | 11 | 23.45 |
| skarve-skv | 207.89 | 8.50 | terrio-cli | 2 | 3 | 1,203.05 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 75.72 | — | 2.547 [1.913, 2.585] | 67.3 | 26.5 | 324.91 | ok |
| skarve-skv (P) | 31.91 | 0.393 [0.387, 0.523] | — | 26.9 | 13.5 | 324.91 | ok |
| cpp-feature | 104.40 | 1.379 [1.292, 1.443] | 3.503 [2.473, 3.687] | 94.4 | 79.3 | 331.28 | ok |
| cpp-raster | 98.28 | 1.247 [1.160, 1.408] | 3.188 [2.220, 3.449] | 129.5 | 102.6 | 331.28 | ok |
| cpp-parallel | 97.92 | 1.300 [1.211, 1.744] | 3.229 [2.270, 3.595] | 135.1 | 102.4 | 331.28 | ok |
| cpp-parallel-small | 87.11 | 1.150 [1.026, 1.177] | 2.795 [2.200, 3.003] | 146.2 | 95.3 | 331.28 | ok |
| gdal-feature | 110.72 | 1.349 [1.313, 1.551] | 3.402 [2.471, 3.898] | 92.2 | 79.3 | 331.27 | ok |
| gdal-raster | 120.19 | 1.599 [1.470, 1.669] | 3.745 [2.862, 4.278] | 216.4 | 137.7 | 331.27 | ok |
| terrio-cli | 122.64 | 1.616 [1.512, 1.854] | 4.129 [2.893, 4.556] | 191.2 | 62.0 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 5 | 7 | 295.08 |
| skarve-skv | 207.89 | 8.50 | cpp-parallel-small | 4 | 6 | 419.31 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 60.88 | — | 0.982 [0.799, 1.091] | 125.8 | 23.2 | 5,182.06 | ok |
| skarve-skv (P) | 65.68 | 1.018 [0.917, 1.252] | — | 128.0 | 24.6 | 5,182.06 | ok |
| cpp-feature | 255.35 | 4.331 [3.379, 6.082] | 4.004 [3.305, 5.975] | 243.5 | 126.9 | 5,332.48 | ok |
| cpp-raster | 240.73 | 3.938 [3.135, 4.220] | 3.846 [2.818, 4.188] | 238.0 | 130.4 | 5,332.48 | ok |
| cpp-parallel | 252.82 | 4.273 [3.054, 4.467] | 4.071 [2.897, 4.418] | 245.8 | 130.6 | 5,332.48 | ok |
| cpp-parallel-small | 243.36 | 3.969 [3.231, 4.297] | 3.886 [2.999, 4.251] | 244.5 | 130.7 | 5,332.48 | ok |
| gdal-feature | 251.53 | 4.082 [3.215, 5.313] | 3.918 [2.836, 4.842] | 235.5 | 124.5 | 5,332.48 | ok |
| gdal-raster | 235.73 | 3.993 [2.954, 4.150] | 3.725 [2.932, 4.182] | 229.1 | 127.5 | 5,332.48 | ok |
| terrio-cli | 320.33 | 5.407 [4.093, 5.566] | 4.802 [3.666, 5.805] | 842.4 | 67.3 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.49 | 0.12 | skarve | no finite | 6 | 71.51 |
| skarve-skv | 6.49 | 0.12 | gdal-raster | 1 | 1 | 2,194.14 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum · cold

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 59.72 | — | 1.076 [0.698, 1.221] | 170.3 | 36.3 | 1,266.65 | ok |
| skarve-skv (P) | 53.26 | 0.929 [0.819, 1.433] | — | 165.8 | 18.2 | 1,266.65 | ok |
| cpp-feature | 167.63 | 2.978 [2.672, 3.258] | 3.160 [1.804, 3.767] | 168.5 | 107.5 | 1,264.43 | ok |
| cpp-raster | 146.40 | 2.383 [2.276, 2.655] | 2.656 [1.663, 2.813] | 169.7 | 94.3 | 1,264.43 | ok |
| cpp-parallel | 153.31 | 2.655 [2.472, 3.027] | 2.883 [1.594, 3.393] | 177.4 | 94.9 | 1,264.43 | ok |
| cpp-parallel-small | 141.08 | 2.510 [2.255, 2.552] | 2.693 [1.532, 2.857] | 251.3 | 141.5 | 1,264.43 | ok |
| gdal-feature | 162.26 | 2.771 [2.589, 2.952] | 3.003 [1.784, 3.176] | 169.1 | 106.8 | 1,264.43 | ok |
| gdal-raster | 157.86 | 2.568 [2.282, 3.028] | 2.763 [1.817, 3.375] | 217.2 | 137.8 | 1,264.43 | ok |
| terrio-cli | 277.73 | 4.732 [4.282, 5.294] | 4.975 [3.043, 5.408] | 782.7 | 101.0 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 62.86 | 2.21 | skarve | 10 | 13 | 65.17 |
| skarve-skv | 62.86 | 2.21 | cpp-parallel-small | 1 | 2 | 963.36 |

## New native GeoJSON commands with verified input pages · warm file cache · [page-warm-3071aa4](../data/recheck/public/commands/measured/page-warm-3071aa4)

AMD EPYC 9V74 80-Core Processor · Cold process, native GeoJSON · [driver](https://github.com/FlorentCf/skarve/commit/37b32e9cbe48d5bb529e7339e1d413962b4943ac)

[Workflow 52344936665](https://github.com/FlorentCf/skarve/actions/runs/52344936665) · [Measured build and worker](../data/recheck/public/commands/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.62 | — | 4.546 [4.394, 4.786] | 14.0 | 15.5 | 5.08 | ok |
| skarve-skv (P) | 2.99 | 0.220 [0.209, 0.228] | — | 3.4 | 11.2 | 5.08 | ok |
| cpp-feature | 41.86 | 3.079 [3.037, 3.128] | 14.171 [13.754, 14.547] | 41.8 | 67.0 | 5.29 | ok |
| cpp-raster | 59.21 | 4.343 [4.319, 4.398] | 19.797 [19.476, 20.937] | 106.7 | 102.1 | 5.29 | ok |
| cpp-parallel | 60.40 | 4.429 [4.381, 4.541] | 20.319 [19.649, 21.292] | 111.3 | 102.3 | 5.29 | ok |
| cpp-parallel-small | 50.94 | 3.723 [3.453, 3.828] | 16.793 [16.513, 17.343] | 70.9 | 77.5 | 5.29 | ok |
| gdal-feature | 39.52 | 2.906 [2.884, 2.937] | 13.428 [12.798, 13.866] | 39.4 | 66.5 | 5.29 | ok |
| gdal-raster | 84.08 | 6.181 [6.069, 6.370] | 28.531 [27.286, 29.418] | 194.5 | 137.7 | 5.29 | ok |
| terrio-cli | 26.58 | 1.955 [1.927, 2.001] | 9.136 [8.679, 9.357] | 33.1 | 44.0 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 20 | none | -69.55 |
| skarve-skv | 207.89 | 8.50 | terrio-cli | 9 | 9 | 100.77 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.70 | — | 5.867 [5.728, 5.959] | 41.1 | 22.0 | 5.08 | ok |
| skarve-skv (P) | 6.94 | 0.170 [0.168, 0.175] | — | 7.4 | 11.6 | 5.08 | ok |
| cpp-feature | 60.88 | 1.492 [1.488, 1.511] | 8.797 [8.587, 8.895] | 88.5 | 84.0 | 5.28 | ok |
| cpp-raster | 69.57 | 1.711 [1.694, 1.731] | 10.028 [9.820, 10.172] | 115.1 | 103.9 | 5.28 | ok |
| cpp-parallel | 70.58 | 1.737 [1.718, 1.744] | 10.153 [9.893, 10.380] | 121.3 | 102.3 | 5.28 | ok |
| cpp-parallel-small | 63.12 | 1.550 [1.512, 1.562] | 9.022 [8.724, 9.327] | 122.4 | 94.9 | 5.28 | ok |
| gdal-feature | 57.62 | 1.415 [1.406, 1.429] | 8.349 [8.080, 8.455] | 86.8 | 87.6 | 5.28 | ok |
| gdal-raster | 91.36 | 2.243 [2.224, 2.267] | 13.049 [12.879, 13.549] | 201.3 | 137.7 | 5.28 | ok |
| terrio-cli | 46.26 | 1.135 [1.131, 1.147] | 6.654 [6.505, 6.809] | 64.9 | 58.0 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 7 | 7 | 230.35 |
| skarve-skv | 207.89 | 8.50 | terrio-cli | 6 | 6 | 303.59 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.86 | — | 1.497 [1.444, 1.524] | 138.6 | 39.8 | 1,290.13 | ok |
| skarve-skv (P) | 44.77 | 0.668 [0.656, 0.692] | — | 89.5 | 17.9 | 1,290.13 | ok |
| cpp-feature | 179.77 | 2.690 [2.631, 2.802] | 4.013 [3.992, 4.047] | 180.1 | 97.0 | 1,315.02 | ok |
| cpp-raster | 160.65 | 2.392 [2.343, 2.489] | 3.570 [3.549, 3.603] | 207.4 | 103.9 | 1,315.02 | ok |
| cpp-parallel | 160.40 | 2.386 [2.338, 2.456] | 3.568 [3.554, 3.599] | 211.5 | 104.0 | 1,315.02 | ok |
| cpp-parallel-small | 160.29 | 2.384 [2.278, 2.445] | 3.564 [3.449, 3.624] | 290.4 | 120.5 | 1,315.02 | ok |
| gdal-feature | 173.33 | 2.593 [2.541, 2.700] | 3.863 [3.816, 3.900] | 173.9 | 96.1 | 1,315.02 | ok |
| gdal-raster | 176.18 | 2.652 [2.576, 2.755] | 3.937 [3.885, 3.969] | 287.0 | 139.5 | 1,315.02 | ok |
| terrio-cli | 162.10 | 2.429 [2.350, 2.520] | 3.628 [3.516, 3.686] | 394.9 | 75.3 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 10 | 10 | 76.43 |
| skarve-skv | 207.89 | 8.50 | cpp-parallel-small | 2 | 2 | 1,281.50 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.42 | — | 1.781 [1.728, 1.790] | 197.0 | 40.4 | 816.91 | ok |
| skarve-skv (P) | 46.20 | 0.562 [0.559, 0.579] | — | 159.0 | 18.0 | 816.91 | ok |
| cpp-feature | 250.73 | 3.063 [3.008, 3.184] | 5.443 [5.356, 5.494] | 252.4 | 97.7 | 828.76 | ok |
| cpp-raster | 226.40 | 2.758 [2.701, 2.787] | 4.894 [4.820, 4.932] | 273.7 | 104.0 | 828.76 | ok |
| cpp-parallel | 228.93 | 2.782 [2.741, 2.818] | 4.952 [4.873, 4.989] | 279.4 | 104.2 | 828.76 | ok |
| cpp-parallel-small | 168.75 | 2.047 [2.021, 2.121] | 3.638 [3.586, 3.679] | 410.2 | 120.5 | 828.76 | ok |
| gdal-feature | 249.89 | 3.032 [2.965, 3.087] | 5.368 [5.340, 5.444] | 252.5 | 97.0 | 828.76 | ok |
| gdal-raster | 245.05 | 3.005 [2.926, 3.088] | 5.319 [5.227, 5.362] | 355.9 | 139.7 | 828.76 | ok |
| terrio-cli | 174.64 | 2.126 [2.035, 2.193] | 3.754 [3.593, 3.854] | 456.2 | 90.6 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 6 | 6 | 255.80 |
| skarve-skv | 207.89 | 8.50 | cpp-parallel-small | 2 | 2 | 1,396.56 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 65.67 | — | 2.725 [2.711, 2.738] | 66.1 | 26.4 | 324.91 | ok |
| skarve-skv (P) | 24.11 | 0.367 [0.365, 0.369] | — | 25.8 | 13.7 | 324.91 | ok |
| cpp-feature | 92.92 | 1.415 [1.407, 1.420] | 3.849 [3.828, 3.872] | 93.0 | 79.3 | 331.28 | ok |
| cpp-raster | 85.76 | 1.302 [1.298, 1.325] | 3.558 [3.524, 3.628] | 133.0 | 102.7 | 331.28 | ok |
| cpp-parallel | 86.87 | 1.319 [1.312, 1.336] | 3.588 [3.567, 3.646] | 138.1 | 102.5 | 331.28 | ok |
| cpp-parallel-small | 77.88 | 1.185 [1.144, 1.214] | 3.212 [3.116, 3.299] | 140.9 | 95.3 | 331.28 | ok |
| gdal-feature | 90.66 | 1.378 [1.369, 1.385] | 3.749 [3.724, 3.783] | 90.8 | 79.4 | 331.27 | ok |
| gdal-raster | 109.40 | 1.669 [1.658, 1.676] | 4.541 [4.496, 4.580] | 220.4 | 137.7 | 331.27 | ok |
| terrio-cli | 113.29 | 1.719 [1.689, 1.745] | 4.673 [4.589, 4.757] | 191.5 | 62.0 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.89 | 8.50 | skarve | 6 | 5 | 332.97 |
| skarve-skv | 207.89 | 8.50 | cpp-parallel-small | 4 | 4 | 483.22 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.57 | — | 0.993 [0.983, 0.998] | 126.1 | 23.2 | 5,182.06 | ok |
| skarve-skv (P) | 55.34 | 1.007 [1.002, 1.017] | — | 129.4 | 24.5 | 5,182.06 | ok |
| cpp-feature | 243.16 | 4.450 [4.392, 4.485] | 4.402 [4.369, 4.451] | 243.0 | 126.9 | 5,332.48 | ok |
| cpp-raster | 237.32 | 4.350 [4.299, 4.406] | 4.337 [4.271, 4.348] | 237.2 | 130.4 | 5,332.48 | ok |
| cpp-parallel | 241.00 | 4.421 [4.369, 4.525] | 4.383 [4.323, 4.511] | 244.7 | 130.8 | 5,332.48 | ok |
| cpp-parallel-small | 240.67 | 4.419 [4.363, 4.477] | 4.390 [4.327, 4.448] | 244.3 | 130.6 | 5,332.48 | ok |
| gdal-feature | 232.63 | 4.275 [4.225, 4.333] | 4.240 [4.179, 4.310] | 232.5 | 124.5 | 5,332.48 | ok |
| gdal-raster | 231.16 | 4.217 [4.169, 4.262] | 4.179 [4.102, 4.240] | 231.1 | 127.5 | 5,332.48 | ok |
| terrio-cli | 317.53 | 5.792 [5.720, 5.899] | 5.745 [5.700, 5.872] | 843.7 | 67.3 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.49 | 0.12 | skarve | no finite | none | -12.14 |
| skarve-skv | 6.49 | 0.12 | gdal-raster | 1 | 1 | 2,267.42 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum · warm

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.08 | — | 1.105 [1.097, 1.128] | 170.6 | 36.3 | 1,266.65 | ok |
| skarve-skv (P) | 48.16 | 0.905 [0.886, 0.912] | — | 165.8 | 18.2 | 1,266.65 | ok |
| cpp-feature | 162.81 | 3.073 [3.040, 3.097] | 3.384 [3.361, 3.415] | 167.8 | 107.7 | 1,264.43 | ok |
| cpp-raster | 141.72 | 2.655 [2.641, 2.714] | 2.938 [2.906, 2.980] | 169.2 | 94.3 | 1,264.43 | ok |
| cpp-parallel | 145.67 | 2.718 [2.677, 2.774] | 3.020 [2.951, 3.047] | 178.0 | 95.0 | 1,264.43 | ok |
| cpp-parallel-small | 139.35 | 2.631 [2.555, 2.649] | 2.882 [2.840, 2.918] | 251.7 | 141.3 | 1,264.43 | ok |
| gdal-feature | 158.80 | 2.988 [2.918, 3.009] | 3.300 [3.249, 3.307] | 168.0 | 106.7 | 1,264.43 | ok |
| gdal-raster | 139.95 | 2.625 [2.604, 2.656] | 2.903 [2.874, 2.947] | 217.6 | 137.9 | 1,264.43 | ok |
| terrio-cli | 276.76 | 5.179 [5.087, 5.233] | 5.754 [5.481, 5.795] | 783.0 | 103.0 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 62.86 | 2.21 | skarve | 13 | 13 | 1.09 |
| skarve-skv | 62.86 | 2.21 | cpp-parallel-small | 1 | 1 | 1,113.99 |

## Large native batches on public runners · [gha-52378880301-162013937190](https://github.com/FlorentCf/skarve/actions/runs/52378880301/job/162013937190)

INTEL(R) XEON(R) PLATINUM 8573C • CPUs [0, 1, 2, 3] · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### small · 10,000 zones on synthetic hills · 4 CPUs

Synthetic hills · 100M pixels · 10,000 zones · 1 band · Mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 314.09 | — | 0.865 [0.861, 0.870] | 1,167.3 | 41.1 | 571.12 | ok |
| skarve-skv (P) | 363.20 | 1.156 [1.150, 1.162] | — | 1,385.7 | 17.8 | 571.12 | ok |
| cpp-feature | 1,312.86 | 4.186 [4.148, 4.193] | 3.615 [3.602, 3.628] | 1,326.1 | 468.9 | 539.92 | ok |
| cpp-raster | 810.74 | 2.573 [2.555, 2.604] | 2.230 [2.214, 2.249] | 1,926.3 | 560.1 | 539.92 | ok |
| cpp-parallel | 706.51 | 2.247 [2.229, 2.260] | 1.944 [1.928, 1.952] | 2,241.0 | 768.4 | 539.92 | ok |
| cpp-parallel-small | 1,442.35 | 4.596 [4.561, 4.613] | 3.977 [3.955, 3.995] | 5,332.3 | 621.3 | 539.92 | ok |
| gdal-feature | 1,310.39 | 4.167 [4.134, 4.189] | 3.602 [3.595, 3.623] | 1,323.3 | 468.7 | 539.92 | ok |
| gdal-raster | 873.97 | 2.779 [2.762, 2.791] | 2.403 [2.396, 2.417] | 2,321.0 | 588.4 | 539.92 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,233.48 | 313.94 | skarve | no finite | none | -6,874.50 |
| skarve-skv | 6,233.48 | 313.94 | cpp-parallel | 19 | none | -1,787.46 |

### million · 1,000,000 zones on synthetic hills · 4 CPUs

Synthetic hills · 100M pixels · 1,000,000 zones · 1 band · Mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 4,480.39 | — | 0.958 [0.955, 0.965] | 14,712.6 | 408.3 | 59,083.99 | ok |
| skarve-skv (P) | 4,665.15 | 1.044 [1.036, 1.047] | — | 15,540.3 | 374.1 | 59,083.99 | ok |
| cpp-feature | 17,683.40 | 3.938 [3.923, 3.972] | 3.781 [3.766, 3.811] | 17,830.6 | 469.0 | 55,945.01 | ok |
| cpp-raster | 19,248.91 | 4.296 [4.266, 4.322] | 4.127 [4.100, 4.140] | 20,275.3 | 2,063.0 | 55,945.01 | ok |
| cpp-parallel | 13,640.55 | 3.047 [3.023, 3.075] | 2.919 [2.913, 2.937] | 27,422.6 | 2,634.1 | 55,945.00 | ok |
| cpp-parallel-small | 12,807.74 | 2.864 [2.841, 2.881] | 2.742 [2.734, 2.764] | 30,651.4 | 2,175.6 | 55,945.00 | ok |
| gdal-feature | — | — | — | — | — | — | invalid · Round 0 · [84016, 'min', 545.213439941406, 543.9673461914062] |
| gdal-raster | — | — | — | — | — | — | invalid · Round 0 · [84016, 'min', 545.213439941406, 543.9673461914062] |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,233.48 | 313.94 | skarve | no finite | none | -8,561.83 |
| skarve-skv | 6,233.48 | 313.94 | cpp-parallel-small | 1 | 1 | 99,799.94 |

## Large native batches on public runners · [gha-52378880301-162013937832](https://github.com/FlorentCf/skarve/actions/runs/52378880301/job/162013937832)

INTEL(R) XEON(R) PLATINUM 8573C • CPUs [0, 1, 2, 3] · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### small · 10,000 zones on synthetic hills · 4 CPUs

Synthetic hills · 100M pixels · 10,000 zones · 1 band · Mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 262.94 | — | 0.883 [0.878, 0.891] | 982.2 | 40.9 | 571.12 | ok |
| skarve-skv (P) | 297.99 | 1.133 [1.122, 1.139] | — | 1,139.5 | 17.6 | 571.12 | ok |
| cpp-feature | 1,102.53 | 4.185 [4.165, 4.206] | 3.699 [3.685, 3.709] | 1,114.1 | 468.9 | 539.92 | ok |
| cpp-raster | 673.87 | 2.552 [2.541, 2.571] | 2.263 [2.254, 2.271] | 1,620.0 | 560.1 | 539.92 | ok |
| cpp-parallel | 600.15 | 2.272 [2.265, 2.287] | 2.011 [1.990, 2.022] | 1,909.3 | 752.8 | 539.92 | ok |
| cpp-parallel-small | 1,206.59 | 4.568 [4.527, 4.607] | 4.043 [4.022, 4.058] | 4,468.2 | 622.2 | 539.92 | ok |
| gdal-feature | 1,103.70 | 4.186 [4.160, 4.200] | 3.706 [3.681, 3.725] | 1,112.9 | 468.7 | 539.92 | ok |
| gdal-raster | 737.11 | 2.798 [2.788, 2.812] | 2.474 [2.460, 2.484] | 1,973.1 | 588.3 | 539.92 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,391.96 | 313.94 | skarve | no finite | none | -5,843.39 |
| skarve-skv | 5,391.96 | 313.94 | cpp-parallel | 18 | none | -1,480.13 |

### million · 1,000,000 zones on synthetic hills · 4 CPUs

Synthetic hills · 100M pixels · 1,000,000 zones · 1 band · Mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3,696.58 | — | 0.958 [0.957, 0.964] | 12,190.8 | 404.3 | 59,083.99 | ok |
| skarve-skv (P) | 3,856.05 | 1.044 [1.038, 1.045] | — | 12,869.8 | 380.4 | 59,083.99 | ok |
| cpp-feature | 14,630.04 | 3.958 [3.940, 3.983] | 3.787 [3.772, 3.829] | 14,703.8 | 468.9 | 55,945.01 | ok |
| cpp-raster | 15,804.49 | 4.279 [4.236, 4.289] | 4.099 [4.079, 4.120] | 16,703.8 | 2,063.0 | 55,945.01 | ok |
| cpp-parallel | 11,156.37 | 3.005 [2.993, 3.026] | 2.885 [2.866, 2.908] | 22,352.6 | 2,713.0 | 55,945.00 | ok |
| cpp-parallel-small | 10,505.79 | 2.842 [2.828, 2.850] | 2.726 [2.708, 2.732] | 24,977.6 | 2,175.5 | 55,945.00 | ok |
| gdal-feature | — | — | — | — | — | — | invalid · Round 0 · [84016, 'min', 545.213439941406, 543.9673461914062] |
| gdal-raster | — | — | — | — | — | — | invalid · Round 0 · [84016, 'min', 545.213439941406, 543.9673461914062] |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,391.96 | 313.94 | skarve | no finite | none | -7,314.63 |
| skarve-skv | 5,391.96 | 313.94 | cpp-parallel-small | 1 | 1 | 81,072.27 |

## Environmental data and workload scale · [environment](../data/recheck/public/methods/measured/environment)

AMD EPYC 7763 64-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344814237](https://github.com/FlorentCf/skarve/actions/runs/52344814237) · [Measured build and worker](../data/recheck/public/methods/receipt.json)

### buildings · 416 Rwanda reporting areas, buildings · 4 CPUs

Buildings · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.30 | — | 0.932 [0.914, 1.004] | 159.9 | 64.8 | 14.86 | ok |
| skarve-skv (P) | 60.22 | 1.072 [0.996, 1.094] | — | 165.1 | 43.5 | 14.87 | ok |
| exact-feature | 341.73 | 6.087 [5.891, 6.159] | 5.680 [5.520, 6.048] | 357.3 | 136.1 | 84.04 | ok |
| exact-raster | 279.71 | 4.994 [4.790, 5.110] | 4.646 [4.517, 4.944] | 326.9 | 126.9 | 84.13 | ok |
| gdal-feature | 299.68 | 5.297 [5.151, 5.491] | 4.980 [4.865, 5.254] | 319.2 | 133.3 | 80.15 | ok |
| gdal-raster | 267.71 | 4.751 [4.619, 4.970] | 4.587 [4.346, 4.718] | 381.5 | 169.2 | 80.07 | ok |
| exactextractr | 468.97 | 8.421 [8.157, 8.544] | 7.919 [7.552, 8.483] | 485.0 | 558.8 | — | ok |
| terra-latest-grid | 2,424.95 | 43.676 [41.983, 44.714] | 40.808 [39.179, 42.774] | 2,425.0 | 271.6 | — | ok |
| terrio | 115.00 | 2.052 [1.988, 2.138] | 1.981 [1.878, 2.043] | 418.2 | 157.0 | 29.23 | ok |
| cogzilla | 522.51 | 9.321 [9.014, 9.492] | 8.695 [8.508, 9.197] | 533.2 | 289.2 | 206.41 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 115.14 | 3.59 | skarve | no finite | none | -151.93 |
| skarve-skv | 115.14 | 3.59 | terrio | 3 | 2 | 625.92 |

### cover · São Miguel coastal districts, land-cover support and range · 4 CPUs

Land cover · São Miguel · 6 zones · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.32 | — | 0.630 [0.555, 0.657] | 22.9 | 31.3 | 14.86 | ok |
| skarve-skv (P) | 14.90 | 1.587 [1.523, 1.801] | — | 35.4 | 27.0 | 14.86 | ok |
| exact-feature | 99.11 | 10.568 [9.899, 10.979] | 6.623 [6.098, 6.921] | 144.5 | 115.3 | 84.03 | ok |
| exact-raster | 110.36 | 11.851 [11.579, 12.120] | 7.491 [6.731, 7.886] | 193.0 | 118.1 | 84.04 | ok |
| gdal-feature | 87.96 | 9.388 [8.644, 9.695] | 5.813 [5.365, 6.168] | 137.4 | 127.6 | 79.96 | ok |
| gdal-raster | 102.65 | 11.059 [10.203, 11.246] | 6.754 [6.246, 7.215] | 215.4 | 179.3 | 80.06 | ok |
| exactextractr | 215.74 | 22.161 [21.271, 51.068] | 13.873 [12.995, 32.829] | 261.0 | 717.6 | — | ok |
| terra-latest-grid | 1,837.49 | 198.978 [192.947, 205.771] | 126.439 [110.511, 129.425] | 1,838.0 | 519.9 | — | ok |
| terrio | 35.86 | 3.527 [3.327, 4.325] | 2.517 [2.033, 2.682] | 65.2 | 121.1 | 29.26 | ok |
| cogzilla | 199.71 | 21.275 [20.398, 21.931] | 13.566 [12.180, 14.148] | 226.0 | 349.9 | 206.32 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 50.33 | 0.18 | skarve | no finite | none | -125.99 |
| skarve-skv | 50.33 | 0.18 | terrio | 3 | 3 | 215.92 |

### gpw · São Miguel coastal districts, population · 4 CPUs

GPW · São Miguel · 6 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.55 | — | 1.059 [1.035, 1.111] | 4.4 | 24.5 | 14.80 | ok |
| skarve-skv (P) | 3.32 | 0.945 [0.900, 0.966] | — | 3.7 | 24.1 | 14.80 | ok |
| exact-feature | 5.45 | 1.539 [1.503, 1.548] | 1.623 [1.593, 1.680] | 5.5 | 92.0 | 84.13 | ok |
| exact-raster | 5.02 | 1.411 [1.354, 1.438] | 1.481 [1.453, 1.596] | 5.3 | 92.1 | 84.23 | ok |
| gdal-feature | 4.77 | 1.341 [1.324, 1.404] | 1.478 [1.389, 1.494] | 4.9 | 91.5 | 80.11 | ok |
| gdal-raster | 4.92 | 1.378 [1.320, 1.435] | 1.478 [1.418, 1.534] | 5.5 | 91.8 | 80.19 | ok |
| exactextractr | 24.49 | 6.889 [6.675, 7.727] | 7.325 [7.109, 8.403] | 25.0 | 581.8 | — | ok |
| terra-latest-grid | 17.02 | 4.824 [4.673, 5.038] | 5.194 [5.061, 5.423] | 17.0 | 232.3 | — | ok |
| terrio | 3.81 | 1.100 [1.030, 1.147] | 1.166 [1.095, 1.221] | 7.8 | 70.6 | 29.33 | ok |
| cogzilla | 7.46 | 2.104 [2.071, 2.156] | 2.265 [2.182, 2.312] | 7.7 | 242.1 | 206.25 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3.69 | 0.03 | skarve | 16 | none | -0.68 |
| skarve-skv | 3.69 | 0.03 | terrio | 8 | 8 | 3.39 |

### islands · 256 disjoint parts in one polygon on sparse RGB · 4 CPUs

Sparse RGB · 1 zone · 3 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.64 | — | 0.409 [0.402, 0.418] | 9.6 | 26.9 | 14.86 | ok |
| skarve-skv (P) | 21.05 | 2.448 [2.390, 2.489] | — | 53.9 | 28.9 | 14.77 | ok |
| exact-feature | 17.18 | 2.009 [1.956, 2.094] | 0.819 [0.799, 0.873] | 34.0 | 100.1 | 83.99 | ok |
| exact-raster | 17.39 | 2.015 [1.973, 2.060] | 0.825 [0.815, 0.836] | 35.0 | 100.1 | 83.94 | ok |
| gdal-feature | 14.78 | 1.717 [1.674, 1.772] | 0.701 [0.679, 0.748] | 34.3 | 102.5 | 80.07 | ok |
| gdal-raster | 16.03 | 1.865 [1.785, 1.903] | 0.749 [0.724, 0.795] | 36.0 | 102.8 | 80.07 | ok |
| exactextractr | 72.85 | 8.373 [7.812, 40.179] | 3.461 [3.145, 16.814] | 89.0 | 600.2 | — | ok |
| terra-latest-grid | 150.88 | 17.516 [17.134, 17.896] | 7.187 [7.000, 7.390] | 151.0 | 301.7 | — | ok |
| terrio | 55.25 | 6.440 [6.307, 6.544] | 2.621 [2.580, 2.662] | 58.7 | 79.0 | 29.23 | ok |
| cogzilla | 934.46 | 107.479 [106.212, 112.208] | 44.500 [43.604, 44.952] | 934.7 | 289.8 | 206.17 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 28.42 | 0.81 | skarve | no finite | none | -190.92 |
| skarve-skv | 28.42 | 0.81 | gdal-feature | no finite | none | -108.67 |

### fragments · Same pixels in 32 × 32 compressed blocks · 4 CPUs

Landsat · 32-pixel blocks · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 18.57 | — | 1.136 [1.113, 1.162] | 45.2 | 28.6 | 14.86 | ok |
| skarve-skv (P) | 16.24 | 0.880 [0.861, 0.899] | — | 57.0 | 26.5 | 14.86 | ok |
| exact-feature | 157.65 | 8.486 [8.297, 8.655] | 9.790 [9.463, 9.917] | 475.4 | 115.5 | 84.07 | ok |
| exact-raster | 243.21 | 13.098 [12.496, 13.550] | 14.952 [14.439, 15.302] | 806.0 | 109.9 | 84.04 | ok |
| gdal-feature | 145.19 | 7.770 [7.413, 8.122] | 8.983 [8.607, 9.495] | 476.3 | 125.3 | 79.96 | ok |
| gdal-raster | 443.12 | 23.914 [22.485, 24.594] | 27.365 [26.414, 27.943] | 1,545.9 | 125.1 | 79.93 | ok |
| exactextractr | 514.34 | 26.392 [12.467, 29.356] | 31.469 [15.118, 33.636] | 834.0 | 748.9 | — | ok |
| terra-latest-grid | 14,322.57 | 770.420 [728.716, 782.853] | 877.493 [853.608, 896.314] | 27,354.0 | 426.6 | — | ok |
| terrio | 38.43 | 2.008 [1.907, 2.107] | 2.333 [2.153, 2.413] | 94.7 | 110.3 | 29.33 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 3536 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 185.45 | 10.65 | skarve | 80 | none | -154.41 |
| skarve-skv | 185.45 | 10.65 | terrio | 9 | 9 | 95.02 |

### weather · 20 daily noon temperature grids · 4 CPUs

Air temperature · 20 days · 15 zones · 20 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.32 | — | 0.947 [0.894, 0.993] | 9.5 | 24.4 | 14.78 | ok |
| skarve-skv (P) | 4.58 | 1.056 [1.007, 1.118] | — | 9.9 | 24.5 | 14.87 | ok |
| exact-feature | 15.98 | 3.668 [3.439, 3.774] | 3.418 [3.367, 3.607] | 16.0 | 92.6 | 83.92 | ok |
| exact-raster | 11.89 | 2.694 [2.565, 2.787] | 2.595 [2.475, 2.639] | 11.9 | 91.7 | 83.80 | ok |
| gdal-feature | 5.74 | 1.321 [1.216, 1.358] | 1.249 [1.209, 1.290] | 5.7 | 91.5 | 80.15 | ok |
| gdal-raster | 10.19 | 2.376 [2.210, 2.400] | 2.248 [2.146, 2.291] | 10.2 | 91.3 | 79.91 | ok |
| exactextractr | 28.61 | 6.556 [6.134, 6.731] | 6.200 [6.019, 6.494] | 29.0 | 578.7 | — | ok |
| terra-latest-grid | 26.28 | 6.058 [5.660, 6.160] | 5.632 [5.494, 6.252] | 26.0 | 233.2 | — | ok |
| terrio | 3.22 | 0.738 [0.702, 0.758] | 0.696 [0.677, 0.723] | 7.3 | 70.1 | 29.19 | ok |
| cogzilla | 22.07 | 5.052 [4.694, 5.189] | 4.763 [4.645, 4.910] | 22.9 | 243.9 | 206.04 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.44 | 0.07 | skarve | no finite | none | -8.67 |
| skarve-skv | 6.44 | 0.07 | terrio | no finite | none | -24.32 |

### scale16 · First 16 store catchments · 4 CPUs

WorldPop · Djibouti · 16 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.88 | — | 6.276 [6.174, 6.325] | 67.5 | 46.4 | 14.75 | ok |
| skarve-skv (P) | 10.69 | 0.159 [0.158, 0.162] | — | 11.2 | 24.9 | 14.75 | ok |
| exact-feature | 56.19 | 0.839 [0.809, 0.855] | 5.269 [4.979, 5.410] | 56.2 | 125.9 | 84.09 | ok |
| exact-raster | 26.46 | 0.396 [0.385, 0.413] | 2.486 [2.413, 2.526] | 70.6 | 141.9 | 84.02 | ok |
| gdal-feature | 53.81 | 0.804 [0.788, 0.832] | 5.018 [4.910, 5.217] | 53.9 | 123.6 | 79.97 | ok |
| gdal-raster | 60.95 | 0.911 [0.905, 0.931] | 5.713 [5.647, 5.836] | 172.4 | 177.9 | 79.88 | ok |
| exactextractr | 73.94 | 1.109 [1.093, 1.188] | 6.917 [6.789, 7.477] | 118.0 | 926.7 | — | ok |
| terra-latest-grid | 246.56 | 3.692 [3.221, 3.843] | 23.006 [20.256, 24.271] | 247.0 | 245.1 | — | ok |
| terrio | 29.48 | 0.444 [0.396, 0.494] | 2.739 [2.488, 3.103] | 53.7 | 115.7 | 29.33 | ok |
| cogzilla | 64.75 | 0.969 [0.965, 0.971] | 6.095 [5.988, 6.105] | 65.0 | 270.0 | 206.13 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 220.52 | 8.50 | skarve | 4 | 4 | 509.83 |
| skarve-skv | 220.52 | 8.50 | exact-raster | 14 | none | -12.36 |

### scale64 · First 64 store catchments · 4 CPUs

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.91 | — | 3.017 [3.006, 3.047] | 84.6 | 47.4 | 14.87 | ok |
| skarve-skv (P) | 27.85 | 0.331 [0.328, 0.333] | — | 28.6 | 25.7 | 14.76 | ok |
| exact-feature | 73.51 | 0.873 [0.852, 0.883] | 2.647 [2.566, 2.676] | 73.7 | 127.8 | 84.18 | ok |
| exact-raster | 40.37 | 0.479 [0.475, 0.496] | 1.446 [1.439, 1.488] | 84.5 | 142.4 | 84.02 | ok |
| gdal-feature | 66.96 | 0.798 [0.780, 0.809] | 2.397 [2.348, 2.437] | 67.2 | 134.9 | 80.04 | ok |
| gdal-raster | 64.80 | 0.769 [0.765, 0.786] | 2.323 [2.301, 2.377] | 169.1 | 178.6 | 80.07 | ok |
| exactextractr | 89.14 | 1.065 [1.010, 1.362] | 3.201 [3.025, 3.999] | 134.0 | 826.3 | — | ok |
| terra-latest-grid | 820.40 | 9.734 [9.624, 9.968] | 29.371 [29.008, 30.072] | 820.0 | 247.8 | — | ok |
| terrio | 33.99 | 0.405 [0.382, 0.470] | 1.226 [1.143, 1.433] | 71.1 | 128.6 | 29.33 | ok |
| cogzilla | 102.12 | 1.216 [1.192, 1.222] | 3.676 [3.586, 3.691] | 102.4 | 270.7 | 206.34 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 220.52 | 8.50 | skarve | 4 | 4 | 514.50 |
| skarve-skv | 220.52 | 8.50 | terrio | 36 | none | -120.86 |

### direct · The local file used for HTTP · 4 CPUs

WorldPop · Djibouti COG · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.02 | — | 1.089 [1.068, 1.096] | 8.5 | 26.3 | 14.75 | ok |
| skarve-skv (P) | 7.42 | 0.918 [0.912, 0.936] | — | 7.9 | 24.4 | 14.77 | ok |
| exact-feature | 13.49 | 1.679 [1.664, 1.711] | 1.824 [1.805, 1.852] | 18.2 | 106.6 | 84.09 | ok |
| exact-raster | 23.40 | 2.905 [2.858, 2.987] | 3.169 [3.113, 3.205] | 57.3 | 117.0 | 84.20 | ok |
| gdal-feature | 12.51 | 1.557 [1.499, 1.608] | 1.683 [1.659, 1.710] | 17.4 | 108.3 | 80.02 | ok |
| gdal-raster | 52.68 | 6.470 [6.396, 6.599] | 7.020 [6.845, 7.181] | 142.8 | 148.1 | 80.04 | ok |
| exactextractr | 32.87 | 4.100 [3.733, 4.457] | 4.429 [4.135, 4.666] | 38.0 | 600.6 | — | ok |
| terra-latest-grid | 106.16 | 13.286 [12.849, 13.476] | 14.285 [14.146, 14.719] | 107.0 | 247.6 | — | ok |
| terrio | 10.58 | 1.312 [1.271, 1.356] | 1.413 [1.393, 1.458] | 16.7 | 80.6 | 29.33 | ok |
| cogzilla | 31.18 | 3.881 [3.756, 4.017] | 4.246 [4.126, 4.304] | 34.9 | 278.2 | 206.31 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 170.80 | 8.50 | skarve | 285 | none | -162.64 |
| skarve-skv | 170.80 | 8.50 | terrio | 55 | none | -127.55 |

### ranks · Fractional median on the 30 km catchment · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Median

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 52.09 | — | 5.677 [5.617, 5.776] | 52.5 | 41.9 | 14.87 | ok |
| skarve-skv (P) | 9.18 | 0.176 [0.173, 0.178] | — | 9.6 | 26.7 | 14.86 | ok |
| exact-feature | 59.93 | — | — | 86.9 | 137.1 | 84.02 | different definition · Interpolated weighted median · up to 1 values outside the reference gate · max scaled error 3.46e-06 |
| exact-raster | 59.89 | — | — | 104.3 | 152.5 | 84.05 | different definition · Interpolated weighted median · up to 1 values outside the reference gate · max scaled error 3.46e-06 |
| gdal-feature | — | — | — | — | — | — | unsupported · Round 0 · NotImplementedError No equivalent fractional quantile |
| gdal-raster | — | — | — | — | — | — | unsupported · Round 0 · NotImplementedError No equivalent fractional quantile |
| exactextractr | 85.01 | — | — | 113.0 | 620.6 | — | different definition · Interpolated weighted median · up to 1 values outside the reference gate · max scaled error 3.44e-06 |
| terra-latest-grid | — | — | — | — | — | — | unsupported · Round 0 · unsupported rank rule |
| terrio | 35.73 | — | — | 47.5 | 113.3 | 29.23 | different definition · Interpolated weighted median · up to 1 values outside the reference gate · max scaled error 3.44e-06 |
| cogzilla | 53.22 | — | — | 88.2 | 342.5 | 206.34 | different definition · Ground-area rank with midpoint at exact crossings · up to 1 values outside the reference gate · max scaled error 1.1e-05 |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 220.52 | 8.50 | skarve | 6 | 6 | 341.95 |

## Large multiband input · [stress](../data/recheck/public/methods/measured/stress)

AMD EPYC 7763 64-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344814237](https://github.com/FlorentCf/skarve/actions/runs/52344814237) · [Measured build and worker](../data/recheck/public/methods/receipt.json)

### stack · 20-band 4096² synthetic locality stress · 4 CPUs

Synthetic 20-band stress · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 100.84 | — | 0.984 [0.943, 1.054] | 383.5 | 41.5 | 14.88 | ok |
| skarve-skv (P) | 103.82 | 1.017 [0.948, 1.061] | — | 380.5 | 32.2 | 14.77 | ok |
| exact-feature | 430.67 | 4.237 [4.010, 4.352] | 4.167 [3.995, 4.323] | 845.6 | 248.0 | 84.03 | ok |
| exact-raster | 1,337.28 | 13.223 [12.527, 13.369] | 12.955 [12.461, 13.395] | 4,319.4 | 756.6 | 84.22 | ok |
| gdal-feature | 270.66 | 2.657 [2.567, 2.722] | 2.652 [2.550, 2.730] | 695.6 | 233.7 | 80.00 | ok |
| gdal-raster | 1,328.51 | 13.103 [12.471, 13.322] | 12.738 [12.357, 13.244] | 3,823.3 | 374.2 | 80.09 | ok |
| exactextractr | 2,013.62 | 20.089 [19.045, 24.138] | 19.758 [18.646, 24.415] | 2,426.0 | 1,929.6 | — | ok |
| terra-latest-grid | 101,336.44 | 1,000.718 [945.820, 1,011.467] | 971.929 [943.542, 1,015.425] | 206,610.0 | 509.0 | — | ok |
| terrio | 198.09 | 1.939 [1.836, 1.978] | 1.866 [1.819, 2.054] | 561.5 | 244.5 | 29.33 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 720 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 10,216.09 | 554.34 | skarve | no finite | none | -10,212.87 |
| skarve-skv | 10,216.09 | 554.34 | terrio | 109 | none | -8,985.21 |

## Moments, class composition and weighted statistics · [higher](../data/recheck/public/metrics/measured/higher)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/60cf4afec05579c2dedfa08b7816a4db5afb8881)

[Workflow 52344855125](https://github.com/FlorentCf/skarve/actions/runs/52344855125) · [Measured build and worker](../data/recheck/public/metrics/receipt.json)

Both weighted workloads use the same aligned weight file (3.00 MiB). Charge its 294.39 ms preparation once to each method, including direct access. The shared cost cancels when comparing the break-even points. An SKV replaces only the value TIFF.

### moments_three · Djibouti population within 3 km · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.00 | — | 5.377 [5.004, 5.825] | 14.0 | 41.9 | 20.27 | ok |
| skarve-skv (P) | 2.61 | 0.186 [0.172, 0.200] | — | 2.5 | 31.7 | 21.45 | ok |
| exact-feature | 17.97 | 1.312 [1.273, 1.347] | 7.023 [6.597, 7.393] | 17.9 | 100.8 | 87.35 | ok |
| exact-raster | 73.15 | 4.960 [4.492, 5.302] | 24.816 [23.805, 29.177] | 73.0 | 136.9 | 87.41 | ok |
| gdal-feature | 18.14 | 1.300 [1.249, 1.385] | 6.931 [6.704, 7.342] | 18.1 | 100.4 | 83.32 | ok |
| gdal-raster | 101.16 | 7.224 [6.961, 7.428] | 39.754 [34.934, 40.568] | 101.0 | 173.2 | 83.22 | ok |
| exactextractr | 36.80 | 2.683 [2.484, 2.757] | 14.334 [13.740, 15.778] | 37.0 | 587.1 | — | ok |
| terrio | 15.95 | 1.156 [1.078, 1.182] | 6.177 [5.546, 6.339] | 15.9 | 85.7 | 34.94 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 439.27 | 8.50 | skarve | 39 | none | -290.52 |
| skarve-skv | 439.27 | 8.50 | terrio | 33 | none | -264.64 |

### moments_three · Djibouti population within 3 km · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.48 | — | 4.916 [4.707, 5.115] | 14.9 | 35.4 | 20.14 | ok |
| skarve-skv (P) | 3.02 | 0.203 [0.195, 0.212] | — | 3.4 | 29.7 | 20.10 | ok |
| exact-feature | 18.10 | 1.270 [1.222, 1.337] | 6.245 [5.978, 6.568] | 18.1 | 100.7 | 87.34 | ok |
| exact-raster | 29.28 | 2.066 [2.008, 2.117] | 9.916 [9.449, 10.579] | 87.4 | 144.9 | 87.05 | ok |
| gdal-feature | 18.32 | 1.268 [1.230, 1.309] | 6.178 [6.080, 6.294] | 18.3 | 100.4 | 83.30 | ok |
| gdal-raster | 68.19 | 4.704 [4.377, 4.880] | 22.675 [21.559, 23.613] | 205.0 | 181.0 | 83.21 | ok |
| exactextractr | 37.00 | 2.580 [2.451, 2.634] | 12.412 [12.045, 13.145] | 37.0 | 586.9 | — | ok |
| terrio | 17.30 | 1.151 [1.124, 1.232] | 5.701 [5.598, 5.991] | 18.7 | 85.7 | 34.77 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.39 | 8.50 | skarve | 31 | none | -201.30 |
| skarve-skv | 350.39 | 8.50 | terrio | 25 | none | -167.49 |

### moments_thirty · Djibouti population within 30 km · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.45 | — | 6.381 [6.025, 6.620] | 51.4 | 46.7 | 20.27 | ok |
| skarve-skv (P) | 8.05 | 0.157 [0.151, 0.166] | — | 7.9 | 30.3 | 20.09 | ok |
| exact-feature | 61.53 | 1.197 [1.185, 1.216] | 7.680 [7.485, 7.799] | 61.3 | 112.5 | 87.34 | ok |
| exact-raster | 81.08 | 1.568 [1.358, 1.619] | 10.069 [8.912, 10.329] | 81.0 | 142.8 | 87.37 | ok |
| gdal-feature | 62.14 | 1.206 [1.168, 1.246] | 7.740 [7.469, 7.888] | 61.7 | 117.8 | 83.23 | ok |
| gdal-raster | 108.71 | 2.099 [2.057, 2.146] | 13.559 [13.153, 13.830] | 108.7 | 174.9 | 83.10 | ok |
| exactextractr | 83.65 | 1.619 [1.554, 1.695] | 10.231 [9.862, 11.411] | 83.0 | 629.9 | — | ok |
| terrio | 53.81 | 1.032 [1.011, 1.089] | 6.490 [6.369, 6.860] | 53.4 | 105.3 | 34.94 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 439.27 | 8.50 | skarve | 11 | 11 | 126.60 |
| skarve-skv | 439.27 | 8.50 | terrio | 10 | 10 | 155.49 |

### moments_thirty · Djibouti population within 30 km · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.82 | — | 6.329 [6.233, 6.539] | 54.2 | 46.5 | 20.26 | ok |
| skarve-skv (P) | 8.50 | 0.158 [0.153, 0.160] | — | 9.0 | 30.1 | 20.26 | ok |
| exact-feature | 36.80 | 0.685 [0.646, 0.713] | 4.368 [4.261, 4.573] | 73.2 | 127.2 | 87.32 | ok |
| exact-raster | 39.35 | 0.725 [0.708, 0.772] | 4.648 [4.529, 4.814] | 99.3 | 151.8 | 87.35 | ok |
| gdal-feature | 35.72 | 0.653 [0.643, 0.710] | 4.203 [4.099, 4.574] | 72.8 | 137.1 | 83.14 | ok |
| gdal-raster | 74.19 | 1.359 [1.326, 1.492] | 8.817 [8.339, 9.562] | 210.5 | 182.9 | 83.07 | ok |
| exactextractr | 61.36 | 1.157 [1.068, 1.570] | 7.307 [7.045, 9.782] | 98.0 | 634.3 | — | ok |
| terrio | 42.19 | 0.753 [0.693, 0.815] | 4.916 [4.436, 5.253] | 58.4 | 115.3 | 34.93 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.39 | 8.50 | skarve | 8 | 8 | 250.32 |
| skarve-skv | 350.39 | 8.50 | gdal-feature | 13 | 13 | 15.08 |

### moments_retail · 256 overlapping proxy store catchments · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 111.82 | — | 1.703 [1.646, 1.724] | 111.8 | 58.9 | 20.11 | ok |
| skarve-skv (P) | 65.57 | 0.587 [0.580, 0.608] | — | 65.5 | 37.4 | 20.27 | ok |
| exact-feature | 151.91 | 1.358 [1.318, 1.413] | 2.307 [2.210, 2.342] | 151.8 | 123.2 | 87.36 | ok |
| exact-raster | 134.69 | 1.214 [1.161, 1.257] | 2.054 [1.955, 2.075] | 134.7 | 139.0 | 87.05 | ok |
| gdal-feature | 132.98 | 1.195 [1.163, 1.209] | 2.038 [1.923, 2.054] | 132.9 | 122.9 | 83.34 | ok |
| gdal-raster | 157.26 | 1.416 [1.356, 1.446] | 2.403 [2.330, 2.430] | 157.2 | 175.1 | 83.15 | ok |
| exactextractr | 236.73 | 2.115 [2.067, 2.309] | 3.675 [3.350, 3.933] | 237.0 | 949.8 | — | ok |
| terrio | 107.76 | 0.961 [0.926, 0.982] | 1.613 [1.535, 1.675] | 107.7 | 133.4 | 34.88 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 439.27 | 8.50 | skarve | 10 | 10 | 162.40 |
| skarve-skv | 439.27 | 8.50 | terrio | 11 | 11 | 89.40 |

### moments_retail · 256 overlapping proxy store catchments · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 61.96 | — | 1.444 [1.307, 1.551] | 137.3 | 74.4 | 20.14 | ok |
| skarve-skv (P) | 41.68 | 0.692 [0.645, 0.765] | — | 84.4 | 39.2 | 20.27 | ok |
| exact-feature | 152.97 | 2.484 [2.363, 2.700] | 3.635 [3.584, 3.691] | 153.5 | 138.7 | 87.29 | ok |
| exact-raster | 103.39 | 1.667 [1.624, 1.883] | 2.472 [2.453, 2.516] | 163.1 | 147.5 | 87.29 | ok |
| gdal-feature | 132.52 | 2.192 [2.080, 2.365] | 3.178 [3.139, 3.198] | 133.0 | 134.4 | 83.00 | ok |
| gdal-raster | 122.40 | 1.991 [1.926, 2.182] | 2.915 [2.886, 2.986] | 252.4 | 183.3 | 83.28 | ok |
| exactextractr | 207.19 | 3.432 [3.170, 3.837] | 4.923 [4.718, 5.572] | 266.0 | 976.1 | — | ok |
| terrio | 64.11 | 1.041 [0.964, 1.082] | 1.435 [1.391, 1.619] | 152.9 | 136.4 | 34.77 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.39 | 8.50 | skarve | 18 | none | -108.60 |
| skarve-skv | 350.39 | 8.50 | terrio | 16 | none | -85.56 |

### moments_drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.01 | — | 3.298 [3.231, 3.406] | 73.9 | 48.9 | 20.26 | ok |
| skarve-skv (P) | 22.50 | 0.303 [0.294, 0.310] | — | 22.5 | 32.5 | 20.12 | ok |
| exact-feature | 73.29 | 0.989 [0.983, 0.996] | 3.249 [3.197, 3.322] | 73.0 | 109.8 | 87.25 | ok |
| exact-raster | 78.29 | 1.056 [1.045, 1.067] | 3.483 [3.414, 3.631] | 78.2 | 141.1 | 87.50 | ok |
| gdal-feature | 69.48 | 0.936 [0.885, 0.973] | 3.082 [3.028, 3.217] | 69.5 | 113.1 | 83.24 | ok |
| gdal-raster | 115.15 | 1.558 [1.500, 1.581] | 5.147 [5.051, 5.222] | 115.1 | 174.9 | 83.32 | ok |
| exactextractr | 106.50 | 1.422 [1.349, 1.652] | 4.760 [4.460, 5.337] | 106.0 | 655.5 | — | ok |
| terrio | 78.92 | 1.065 [0.998, 1.094] | 3.517 [3.389, 3.573] | 78.8 | 102.0 | 34.94 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 439.27 | 8.50 | skarve | 9 | 9 | 237.00 |
| skarve-skv | 439.27 | 8.50 | gdal-feature | 10 | 10 | 175.56 |

### moments_drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 75.42 | — | 3.342 [3.288, 3.395] | 75.8 | 48.0 | 20.13 | ok |
| skarve-skv (P) | 22.62 | 0.299 [0.295, 0.304] | — | 24.2 | 33.2 | 20.17 | ok |
| exact-feature | 72.77 | 0.972 [0.940, 0.980] | 3.207 [3.165, 3.324] | 72.8 | 120.0 | 87.27 | ok |
| exact-raster | 47.02 | 0.610 [0.603, 0.635] | 2.053 [2.006, 2.096] | 105.3 | 146.3 | 87.37 | ok |
| gdal-feature | 66.43 | 0.885 [0.860, 0.918] | 2.946 [2.923, 3.013] | 66.3 | 122.5 | 83.45 | ok |
| gdal-raster | 80.26 | 1.056 [1.026, 1.132] | 3.552 [3.513, 3.698] | 208.9 | 182.1 | 83.52 | ok |
| exactextractr | 81.77 | 1.103 [1.050, 1.136] | 3.621 [3.504, 3.850] | 120.0 | 670.5 | — | ok |
| terrio | 60.13 | 0.798 [0.762, 0.855] | 2.625 [2.566, 2.876] | 94.7 | 127.0 | 34.78 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.39 | 8.50 | skarve | 7 | 7 | 345.96 |
| skarve-skv | 350.39 | 8.50 | exact-raster | 15 | none | -37.86 |

### moments_admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.51 | — | 0.935 [0.910, 0.981] | 51.4 | 57.5 | 20.27 | ok |
| skarve-skv (P) | 54.66 | 1.069 [1.020, 1.098] | — | 54.6 | 42.8 | 20.20 | ok |
| exact-feature | 67.54 | 1.322 [1.264, 1.366] | 1.240 [1.204, 1.294] | 67.5 | 98.2 | 87.10 | ok |
| exact-raster | 57.88 | 1.124 [1.078, 1.159] | 1.047 [1.028, 1.102] | 57.7 | 101.2 | 87.25 | ok |
| gdal-feature | 37.81 | 0.743 [0.700, 0.757] | 0.688 [0.675, 0.729] | 37.8 | 96.7 | 83.21 | ok |
| gdal-raster | 38.76 | 0.759 [0.733, 0.777] | 0.712 [0.693, 0.719] | 38.7 | 99.4 | 83.11 | ok |
| exactextractr | 131.25 | 2.565 [2.464, 2.619] | 2.372 [2.290, 2.603] | 131.0 | 593.3 | — | ok |
| terrio | 114.94 | 2.212 [2.148, 2.370] | 2.081 [2.066, 2.160] | 114.8 | 91.3 | 34.95 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8.66 | 0.12 | skarve | no finite | none | -47.97 |
| skarve-skv | 8.66 | 0.12 | gdal-feature | no finite | none | -222.69 |

### moments_admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.22 | — | 1.100 [0.982, 1.119] | 68.7 | 47.3 | 20.26 | ok |
| skarve-skv (P) | 30.91 | 0.909 [0.893, 1.019] | — | 66.0 | 48.1 | 20.12 | ok |
| exact-feature | 68.68 | 2.045 [1.972, 2.262] | 2.209 [2.175, 2.299] | 68.7 | 98.3 | 87.20 | ok |
| exact-raster | 58.56 | 1.714 [1.679, 1.984] | 1.889 [1.854, 1.971] | 58.6 | 101.2 | 87.20 | ok |
| gdal-feature | 37.44 | 1.089 [1.079, 1.237] | 1.210 [1.187, 1.237] | 37.4 | 96.6 | 83.16 | ok |
| gdal-raster | 38.36 | 1.121 [1.108, 1.282] | 1.251 [1.219, 1.288] | 38.4 | 99.5 | 83.34 | ok |
| exactextractr | 127.55 | 3.687 [3.600, 4.463] | 4.127 [3.957, 4.381] | 128.0 | 593.1 | — | ok |
| terrio | 52.66 | 1.564 [1.506, 1.724] | 1.695 [1.645, 1.750] | 180.6 | 95.2 | 34.81 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8.68 | 0.12 | skarve | 3 | 8 | 17.17 |
| skarve-skv | 8.68 | 0.12 | gdal-feature | 2 | 2 | 71.49 |

### moments_coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.99 | — | 1.035 [0.994, 1.062] | 4.9 | 30.4 | 20.14 | ok |
| skarve-skv (P) | 4.84 | 0.966 [0.941, 1.006] | — | 4.8 | 30.2 | 20.12 | ok |
| exact-feature | 7.73 | 1.551 [1.491, 1.606] | 1.610 [1.571, 1.647] | 7.7 | 94.8 | 87.22 | ok |
| exact-raster | 7.87 | 1.578 [1.492, 1.605] | 1.607 [1.568, 1.664] | 7.7 | 95.1 | 87.23 | ok |
| gdal-feature | 7.23 | 1.438 [1.397, 1.500] | 1.495 [1.429, 1.515] | 7.1 | 94.7 | 83.34 | ok |
| gdal-raster | 7.63 | 1.524 [1.479, 1.603] | 1.572 [1.537, 1.606] | 7.5 | 95.3 | 83.29 | ok |
| exactextractr | 30.59 | 6.130 [6.018, 6.966] | 6.385 [6.145, 7.032] | 31.0 | 589.3 | — | ok |
| terrio | 5.43 | 1.084 [1.047, 1.119] | 1.125 [1.106, 1.151] | 5.4 | 74.9 | 34.94 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.96 | 0.06 | skarve | 48 | none | -5.25 |
| skarve-skv | 6.96 | 0.06 | terrio | 12 | 13 | 0.45 |

### moments_coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 5.11 | — | 0.994 [0.960, 1.022] | 6.0 | 30.3 | 20.26 | ok |
| skarve-skv (P) | 5.22 | 1.006 [0.979, 1.042] | — | 5.9 | 30.8 | 20.26 | ok |
| exact-feature | 9.54 | 1.840 [1.760, 1.890] | 1.823 [1.750, 1.880] | 12.1 | 95.6 | 87.32 | ok |
| exact-raster | 8.89 | 1.714 [1.659, 1.762] | 1.712 [1.659, 1.743] | 12.5 | 95.6 | 87.32 | ok |
| gdal-feature | 9.32 | 1.785 [1.735, 1.851] | 1.756 [1.742, 1.802] | 11.9 | 95.2 | 83.19 | ok |
| gdal-raster | 9.88 | 1.912 [1.867, 1.938] | 1.891 [1.842, 1.939] | 16.7 | 95.7 | 83.27 | ok |
| exactextractr | 31.77 | 6.205 [6.018, 6.761] | 6.162 [6.061, 6.575] | 34.0 | 590.5 | — | ok |
| terrio | 5.37 | 1.058 [0.977, 1.142] | 1.034 [0.981, 1.137] | 9.8 | 76.8 | 34.94 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.17 | 0.06 | skarve | no finite | none | -7.81 |
| skarve-skv | 7.17 | 0.06 | terrio | 48 | none | -2.69 |

### moments_landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.97 | — | 1.350 [1.209, 1.360] | 55.9 | 47.6 | 20.25 | ok |
| skarve-skv (P) | 41.53 | 0.741 [0.735, 0.827] | — | 41.3 | 31.6 | 20.27 | ok |
| exact-feature | 77.27 | 1.368 [1.342, 1.423] | 1.861 [1.615, 1.928] | 77.2 | 122.1 | 87.21 | ok |
| exact-raster | 93.92 | 1.670 [1.636, 1.711] | 2.253 [2.009, 2.328] | 93.7 | 128.1 | 87.35 | ok |
| gdal-feature | 76.63 | 1.357 [1.340, 1.414] | 1.863 [1.578, 1.935] | 76.6 | 118.8 | 83.23 | ok |
| gdal-raster | 130.36 | 2.323 [2.264, 2.464] | 3.081 [2.928, 3.273] | 130.3 | 142.5 | 83.35 | ok |
| exactextractr | 550.65 | 9.701 [3.626, 10.416] | 11.473 [4.752, 14.113] | 551.0 | 751.6 | — | ok |
| terrio | 69.21 | 1.219 [1.213, 1.248] | 1.658 [1.442, 1.688] | 69.1 | 103.8 | 34.81 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 497.16 | 10.65 | skarve | 35 | none | -321.65 |
| skarve-skv | 497.16 | 10.65 | terrio | 18 | none | -159.76 |

### moments_landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Mean, population variance and std. dev.

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.64 | — | 1.340 [1.242, 1.400] | 72.8 | 45.2 | 20.26 | ok |
| skarve-skv (P) | 18.14 | 0.746 [0.714, 0.805] | — | 63.1 | 31.9 | 20.12 | ok |
| exact-feature | 105.95 | 4.342 [4.193, 4.441] | 5.801 [5.360, 5.983] | 231.5 | 120.8 | 87.21 | ok |
| exact-raster | 121.05 | 4.892 [4.748, 5.087] | 6.553 [6.134, 6.807] | 293.1 | 127.2 | 87.15 | ok |
| gdal-feature | 100.41 | 4.089 [3.888, 4.259] | 5.417 [5.009, 5.719] | 246.5 | 130.8 | 83.22 | ok |
| gdal-raster | 166.02 | 6.812 [6.534, 7.049] | 9.111 [8.249, 9.386] | 368.8 | 143.7 | 83.21 | ok |
| exactextractr | 573.55 | 23.486 [8.058, 25.770] | 25.443 [11.316, 34.090] | 684.0 | 763.6 | — | ok |
| terrio | 42.11 | 1.710 [1.663, 1.793] | 2.286 [2.179, 2.328] | 90.2 | 104.8 | 34.94 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 289.20 | 10.65 | skarve | 45 | none | -214.66 |
| skarve-skv | 289.20 | 10.65 | terrio | 13 | 13 | 16.66 |

### classes_cover · São Miguel coastal districts, Corine land cover · 1 CPU

Land cover · São Miguel · 6 zones · 1 band · Majority, minority and variety

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.40 | — | 0.775 [0.740, 0.842] | 23.4 | 47.9 | 20.10 | ok |
| skarve-skv (P) | 30.25 | 1.290 [1.188, 1.351] | — | 30.2 | 33.0 | 20.27 | ok |
| exact-feature | 97.93 | 4.242 [3.869, 4.669] | 3.262 [3.215, 3.545] | 97.9 | 117.8 | 87.39 | ok |
| exact-raster | 104.61 | 4.454 [4.069, 4.811] | 3.458 [3.393, 3.575] | 104.6 | 132.9 | 87.16 | ok |
| gdal-feature | 106.08 | 4.540 [4.219, 4.719] | 3.521 [3.452, 3.555] | 106.0 | 129.9 | 83.17 | ok |
| gdal-raster | 126.10 | 5.460 [5.010, 5.608] | 4.172 [4.135, 4.267] | 126.0 | 186.2 | 83.51 | ok |
| exactextractr | 273.55 | 11.734 [10.988, 25.335] | 8.991 [8.753, 21.330] | 274.0 | 719.8 | — | ok |
| terrio | 56.07 | 2.430 [2.214, 2.464] | 1.854 [1.839, 1.865] | 56.0 | 97.5 | 34.95 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 64.05 | 0.18 | skarve | no finite | none | -146.61 |
| skarve-skv | 64.05 | 0.18 | terrio | 3 | 3 | 271.59 |

### classes_cover · São Miguel coastal districts, Corine land cover · 4 CPUs

Land cover · São Miguel · 6 zones · 1 band · Majority, minority and variety

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.31 | — | 0.764 [0.730, 0.792] | 30.6 | 40.7 | 20.10 | ok |
| skarve-skv (P) | 17.54 | 1.309 [1.263, 1.370] | — | 37.1 | 33.8 | 20.25 | ok |
| exact-feature | 117.66 | 8.801 [8.530, 9.154] | 6.724 [6.557, 7.095] | 161.8 | 118.4 | 87.38 | ok |
| exact-raster | 126.48 | 9.545 [9.273, 9.913] | 7.252 [6.969, 7.689] | 207.1 | 121.3 | 87.38 | ok |
| gdal-feature | 117.46 | 8.862 [8.355, 9.265] | 6.727 [6.531, 7.062] | 168.3 | 130.4 | 83.08 | ok |
| gdal-raster | 129.51 | 9.811 [9.301, 10.161] | 7.389 [7.205, 7.677] | 237.7 | 177.4 | 83.12 | ok |
| exactextractr | 292.54 | 22.253 [20.353, 49.092] | 17.467 [15.753, 36.515] | 331.0 | 724.8 | — | ok |
| terrio | 41.65 | 2.936 [2.778, 3.321] | 2.268 [2.078, 2.500] | 69.5 | 123.7 | 34.85 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 53.41 | 0.18 | skarve | no finite | none | -107.40 |
| skarve-skv | 53.41 | 0.18 | terrio | 3 | 3 | 244.15 |

### shares_cover · São Miguel coastal districts, Corine land cover · 1 CPU

Land cover · São Miguel · 6 zones · 1 band · Area share per land-cover code

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.93 | — | 0.749 [0.741, 0.756] | 22.9 | 39.3 | 20.11 | ok |
| skarve-skv (P) | 30.60 | 1.336 [1.322, 1.350] | — | 30.5 | 32.9 | 20.27 | ok |
| exact-feature | 99.45 | 4.375 [4.193, 4.466] | 3.221 [3.134, 3.369] | 99.3 | 121.1 | 87.29 | ok |
| exact-raster | 112.36 | 4.931 [4.808, 5.149] | 3.652 [3.615, 3.799] | 112.4 | 127.8 | 87.18 | ok |
| gdal-feature | 107.52 | 4.672 [4.629, 4.735] | 3.495 [3.446, 3.556] | 107.2 | 128.5 | 83.20 | ok |
| gdal-raster | 129.52 | 5.649 [5.536, 5.775] | 4.230 [4.145, 4.337] | 129.4 | 182.0 | 83.34 | ok |
| exactextractr | 288.25 | 12.826 [12.156, 29.433] | 9.458 [9.195, 21.859] | 288.0 | 726.8 | — | ok |
| terrio | — | — | — | — | — | — | unsupported · Round 0 · NotImplementedError Unsupported full class shares in Terrio 0.15.0 zonal_stats |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 64.05 | 0.18 | skarve | no finite | none | -164.68 |
| skarve-skv | 64.05 | 0.18 | exact-feature | 1 | 1 | 833.35 |

### shares_cover · São Miguel coastal districts, Corine land cover · 4 CPUs

Land cover · São Miguel · 6 zones · 1 band · Area share per land-cover code

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.74 | — | 0.761 [0.697, 0.784] | 30.1 | 40.2 | 20.27 | ok |
| skarve-skv (P) | 17.55 | 1.313 [1.275, 1.434] | — | 36.7 | 34.1 | 20.27 | ok |
| exact-feature | 108.45 | 8.512 [8.175, 8.791] | 6.298 [6.018, 6.780] | 151.4 | 118.8 | 87.58 | ok |
| exact-raster | 117.01 | 9.149 [8.790, 9.361] | 6.671 [6.526, 7.248] | 193.8 | 121.3 | 87.15 | ok |
| gdal-feature | 106.94 | 8.432 [7.952, 8.635] | 6.102 [5.893, 6.643] | 154.9 | 130.5 | 83.24 | ok |
| gdal-raster | 118.83 | 9.314 [9.207, 9.577] | 7.051 [6.655, 7.306] | 220.2 | 182.2 | 83.23 | ok |
| exactextractr | 257.29 | 20.146 [19.674, 47.172] | 15.669 [14.006, 34.354] | 301.0 | 731.7 | — | ok |
| terrio | — | — | — | — | — | — | unsupported · Round 0 · NotImplementedError Unsupported full class shares in Terrio 0.15.0 zonal_stats |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 53.41 | 0.18 | skarve | no finite | none | -113.47 |
| skarve-skv | 53.41 | 0.18 | gdal-feature | 1 | 1 | 1,112.01 |

### weighted_admin · Rwanda night lights, building weights, 416 reporting areas · 1 CPU

Night lights · Rwanda · 416 zones · 1 band · Weighted sum and mean

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 152.95 | — | 1.057 [1.031, 1.071] | 152.9 | 94.5 | 20.21 | ok |
| skarve-skv (P) | 143.11 | 0.946 [0.934, 0.970] | — | 143.0 | 87.5 | 20.26 | ok |
| exact-feature | 350.26 | 2.312 [2.277, 2.366] | 2.435 [2.414, 2.486] | 350.1 | 137.5 | 87.25 | ok |
| exact-raster | 341.77 | 2.246 [2.197, 2.374] | 2.373 [2.339, 2.459] | 341.6 | 192.0 | 87.38 | ok |
| gdal-feature | 305.41 | 2.021 [1.976, 2.042] | 2.133 [2.089, 2.145] | 305.4 | 139.5 | 83.34 | ok |
| gdal-raster | 315.42 | 2.059 [2.033, 2.080] | 2.187 [2.159, 2.216] | 315.0 | 277.9 | 83.31 | ok |
| exactextractr | 906.75 | 5.912 [5.619, 6.530] | 6.247 [5.885, 6.656] | 905.0 | 599.5 | — | ok |
| terrio | 336.31 | 2.222 [2.183, 2.261] | 2.345 [2.291, 2.379] | 336.2 | 165.4 | 34.94 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 145.83 | 2.21 | skarve | 15 | none | -44.55 |
| skarve-skv | 145.83 | 2.21 | gdal-feature | 1 | 1 | 1,949.81 |

### weighted_admin · Rwanda night lights, building weights, 416 reporting areas · 4 CPUs

Night lights · Rwanda · 416 zones · 1 band · Weighted sum and mean

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.04 | — | 1.157 [1.106, 1.177] | 202.3 | 91.1 | 20.27 | ok |
| skarve-skv (P) | 63.89 | 0.865 [0.850, 0.904] | — | 182.1 | 65.6 | 20.26 | ok |
| exact-feature | 396.54 | 5.494 [5.255, 5.649] | 6.234 [6.142, 6.402] | 421.4 | 147.9 | 87.14 | ok |
| exact-raster | 317.60 | 4.390 [4.273, 4.500] | 5.020 [4.844, 5.073] | 386.8 | 150.1 | 87.18 | ok |
| gdal-feature | 323.86 | 4.409 [4.372, 4.641] | 5.121 [4.981, 5.197] | 336.6 | 152.1 | 83.38 | ok |
| gdal-raster | 328.65 | 4.515 [4.396, 4.597] | 5.138 [4.999, 5.269] | 417.9 | 253.3 | 83.44 | ok |
| exactextractr | 987.03 | 13.499 [12.010, 14.895] | 15.678 [13.895, 16.429] | 1,016.0 | 606.1 | — | ok |
| terrio | 155.49 | 2.129 [2.059, 2.183] | 2.442 [2.349, 2.486] | 516.1 | 186.0 | 34.77 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 98.51 | 2.21 | skarve | 11 | 12 | 16.58 |
| skarve-skv | 98.51 | 2.21 | terrio | 2 | 2 | 1,082.48 |

### weighted_boxes · Rwanda night lights, building weights, 4,096 rectangles · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Weighted sum and mean

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 170.24 | — | 1.113 [1.093, 1.127] | 170.1 | 122.6 | 20.25 | ok |
| skarve-skv (P) | 152.39 | 0.898 [0.887, 0.915] | — | 152.3 | 111.9 | 20.26 | ok |
| exact-feature | 393.14 | 2.315 [2.294, 2.332] | 2.552 [2.535, 2.594] | 393.0 | 147.7 | 87.11 | ok |
| exact-raster | 275.28 | 1.633 [1.612, 1.669] | 1.813 [1.779, 1.856] | 275.2 | 192.6 | 87.23 | ok |
| gdal-feature | 105.03 | 0.628 [0.610, 0.637] | 0.693 [0.681, 0.702] | 104.9 | 145.1 | 83.38 | ok |
| gdal-raster | 150.20 | 0.899 [0.873, 0.936] | 0.991 [0.982, 1.013] | 150.1 | 278.2 | 83.55 | ok |
| exactextractr | 3,589.80 | 21.047 [18.810, 23.942] | 23.632 [20.942, 26.462] | 3,589.0 | 1,049.5 | — | ok |
| terrio | 187.50 | 1.117 [1.091, 1.145] | 1.233 [1.220, 1.252] | 187.4 | 184.3 | 34.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 145.83 | 2.21 | skarve | 9 | 9 | 74.24 |
| skarve-skv | 145.83 | 2.21 | gdal-feature | no finite | none | -754.66 |

### weighted_boxes · Rwanda night lights, building weights, 4,096 rectangles · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Weighted sum and mean

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 77.50 | — | 1.226 [1.187, 1.239] | 240.2 | 97.1 | 20.08 | ok |
| skarve-skv (P) | 63.45 | 0.816 [0.807, 0.842] | — | 218.8 | 65.8 | 20.26 | ok |
| exact-feature | 494.75 | 6.415 [6.306, 6.578] | 7.797 [7.717, 7.920] | 507.3 | 155.0 | 87.49 | ok |
| exact-raster | 247.36 | 3.204 [3.150, 3.285] | 3.944 [3.828, 3.973] | 309.1 | 171.0 | 87.07 | ok |
| gdal-feature | 139.33 | 1.798 [1.739, 1.878] | 2.180 [2.164, 2.260] | 144.2 | 150.7 | 83.15 | ok |
| gdal-raster | 125.18 | 1.618 [1.579, 1.697] | 1.985 [1.917, 2.043] | 211.1 | 251.9 | 83.18 | ok |
| exactextractr | 3,601.41 | 46.470 [40.930, 52.212] | 56.066 [49.309, 64.310] | 3,669.0 | 1,077.6 | — | ok |
| terrio | 100.00 | 1.288 [1.253, 1.405] | 1.580 [1.542, 1.675] | 292.5 | 204.2 | 34.93 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 98.51 | 2.21 | skarve | 8 | 8 | 81.89 |
| skarve-skv | 98.51 | 2.21 | terrio | 3 | 3 | 404.01 |

## Four lower weighted percentiles · [percentiles](../data/recheck/public/metrics/measured/percentiles)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/60cf4afec05579c2dedfa08b7816a4db5afb8881)

[Workflow 52344855125](https://github.com/FlorentCf/skarve/actions/runs/52344855125) · [Measured build and worker](../data/recheck/public/metrics/receipt.json)

### ranks_three · Djibouti population within 3 km · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.27 | — | 5.248 [5.123, 5.595] | 13.3 | 36.9 | 15.00 | ok |
| skarve-skv (P) | 2.52 | 0.191 [0.179, 0.195] | — | 2.5 | 25.3 | 14.89 | ok |
| cogzilla | 18.79 | — | — | 18.7 | 253.5 | 207.59 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 17.85 | 1.347 [1.308, 1.373] | 7.204 [6.754, 7.352] | 17.8 | 98.1 | 84.19 | ok |
| exact-feature-shares | 18.11 | 1.358 [1.334, 1.377] | 7.205 [6.888, 7.465] | 18.0 | 98.3 | 84.32 | ok |
| exact-raster-pixels | 71.09 | 4.679 [4.407, 5.470] | 26.924 [23.945, 28.932] | 71.0 | 134.6 | 84.23 | ok |
| exact-raster-shares | 70.81 | 4.803 [4.477, 5.404] | 26.056 [24.221, 29.048] | 70.8 | 134.7 | 84.48 | ok |
| gdal-feature-pixels | 17.80 | 1.340 [1.300, 1.355] | 7.097 [6.677, 7.271] | 17.7 | 97.1 | 80.69 | ok |
| gdal-feature-shares | 17.99 | 1.354 [1.314, 1.383] | 7.233 [6.835, 7.444] | 17.9 | 97.3 | 80.75 | ok |
| gdal-raster-pixels | 99.64 | 7.507 [7.117, 7.640] | 39.438 [37.104, 41.066] | 99.5 | 170.1 | 80.83 | ok |
| gdal-raster-shares | 99.63 | 7.527 [7.100, 7.795] | 40.528 [37.390, 41.458] | 99.5 | 170.1 | 80.79 | ok |
| exactextractr-cdf | 34.05 | 2.562 [2.468, 2.636] | 13.707 [12.938, 14.184] | 34.0 | 586.8 | — | ok |
| terra-latest-grid-cdf | 31.13 | 2.348 [2.258, 2.475] | 12.387 [12.085, 13.030] | 31.0 | 243.9 | — | ok |
| geos-cdf | 16.83 | 1.274 [1.222, 1.294] | 6.763 [6.282, 6.903] | 16.7 | 75.2 | 61.55 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 439.27 | 8.50 | skarve | 41 | none | -292.58 |
| skarve-skv | 439.27 | 8.50 | geos-cdf | 31 | none | -250.93 |

### ranks_three · Djibouti population within 3 km · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.75 | — | 4.635 [4.461, 4.830] | 14.2 | 30.5 | 15.00 | ok |
| skarve-skv (P) | 2.97 | 0.216 [0.207, 0.224] | — | 3.3 | 24.7 | 15.00 | ok |
| cogzilla | 18.97 | — | — | 19.4 | 252.3 | 205.34 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 17.91 | 1.304 [1.277, 1.329] | 6.048 [5.606, 6.392] | 17.9 | 98.2 | 84.26 | ok |
| exact-feature-shares | 18.27 | 1.340 [1.284, 1.371] | 6.135 [5.724, 6.604] | 18.3 | 98.3 | 84.30 | ok |
| exact-raster-pixels | 28.91 | 2.073 [1.934, 2.174] | 9.576 [9.062, 10.268] | 85.3 | 142.6 | 84.19 | ok |
| exact-raster-shares | 28.81 | 2.111 [2.052, 2.166] | 9.719 [9.398, 10.462] | 86.5 | 142.5 | 84.19 | ok |
| gdal-feature-pixels | 17.96 | 1.312 [1.229, 1.339] | 6.065 [5.608, 6.326] | 18.0 | 97.1 | 80.73 | ok |
| gdal-feature-shares | 18.11 | 1.319 [1.290, 1.344] | 6.134 [5.662, 6.435] | 18.1 | 97.3 | 80.86 | ok |
| gdal-raster-pixels | 66.38 | 4.757 [4.620, 5.033] | 22.026 [20.990, 23.600] | 199.9 | 178.3 | 80.72 | ok |
| gdal-raster-shares | 65.68 | 4.794 [4.630, 4.875] | 22.463 [20.862, 22.879] | 199.1 | 178.2 | 80.59 | ok |
| exactextractr-cdf | 34.43 | 2.505 [2.440, 2.548] | 11.592 [10.864, 12.335] | 34.0 | 587.3 | — | ok |
| terra-latest-grid-cdf | 31.83 | 2.360 [2.225, 2.547] | 10.705 [9.978, 11.353] | 32.0 | 244.0 | — | ok |
| geos-cdf | 17.00 | 1.241 [1.206, 1.257] | 5.771 [5.414, 6.121] | 19.6 | 75.2 | 61.53 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.39 | 8.50 | skarve | 33 | none | -206.55 |
| skarve-skv | 350.39 | 8.50 | geos-cdf | 25 | none | -162.95 |

### ranks_thirty · Djibouti population within 30 km · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.98 | — | 5.725 [5.496, 5.877] | 51.0 | 42.4 | 14.90 | ok |
| skarve-skv (P) | 8.84 | 0.175 [0.170, 0.182] | — | 8.8 | 28.5 | 15.00 | ok |
| cogzilla | 77.63 | — | — | 77.5 | 306.9 | 205.58 | different definition · Ground-area rank with midpoint at exact crossings · up to 4 values outside the reference gate · max scaled error 0.000272 |
| exact-feature-pixels | 71.95 | 1.425 [1.397, 1.486] | 8.086 [7.979, 8.251] | 71.9 | 113.2 | 84.33 | ok |
| exact-feature-shares | 105.32 | 2.127 [2.001, 2.275] | 11.876 [11.621, 12.669] | 105.2 | 118.7 | 84.19 | ok |
| exact-raster-pixels | 88.23 | 1.735 [1.604, 1.813] | 9.798 [8.981, 10.185] | 88.1 | 140.3 | 84.27 | ok |
| exact-raster-shares | 118.45 | 2.398 [2.236, 2.500] | 13.376 [12.865, 14.495] | 118.4 | 144.0 | 84.31 | ok |
| gdal-feature-pixels | 81.77 | 1.626 [1.568, 1.696] | 9.309 [9.117, 9.410] | 81.6 | 123.8 | 80.57 | ok |
| gdal-feature-shares | 105.80 | 2.114 [1.988, 2.187] | 11.874 [11.652, 12.520] | 105.8 | 125.9 | 80.72 | ok |
| gdal-raster-pixels | 120.98 | 2.357 [2.180, 2.543] | 13.640 [12.286, 13.976] | 121.0 | 178.8 | 80.62 | ok |
| gdal-raster-shares | 125.11 | 2.507 [2.400, 2.742] | 14.107 [13.930, 15.759] | 125.1 | 195.9 | 80.82 | ok |
| exactextractr-cdf | 99.87 | 2.005 [1.934, 5.515] | 11.313 [10.932, 29.294] | 100.0 | 555.3 | — | ok |
| terra-latest-grid-cdf | 355.67 | 7.247 [6.697, 9.439] | 40.459 [38.950, 54.465] | 355.0 | 322.8 | — | ok |
| geos-cdf | 67.03 | 1.287 [1.249, 1.432] | 7.563 [6.974, 7.869] | 67.0 | 96.1 | 61.59 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 439.27 | 8.50 | skarve | 11 | 11 | 101.09 |
| skarve-skv | 439.27 | 8.50 | geos-cdf | 8 | 8 | 305.46 |

### ranks_thirty · Djibouti population within 30 km · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.02 | — | 5.675 [5.321, 5.861] | 53.4 | 42.1 | 14.93 | ok |
| skarve-skv (P) | 9.32 | 0.176 [0.171, 0.188] | — | 9.7 | 27.0 | 14.99 | ok |
| cogzilla | 59.65 | — | — | 95.8 | 341.7 | 205.69 | different definition · Ground-area rank with midpoint at exact crossings · up to 4 values outside the reference gate · max scaled error 0.000272 |
| exact-feature-pixels | 45.98 | 0.869 [0.847, 0.903] | 4.970 [4.783, 5.025] | 80.3 | 131.1 | 84.18 | ok |
| exact-feature-shares | 87.12 | 1.621 [1.558, 1.678] | 9.056 [8.581, 9.544] | 121.7 | 131.1 | 84.38 | ok |
| exact-raster-pixels | 47.47 | 0.890 [0.866, 0.939] | 5.111 [4.947, 5.225] | 104.8 | 152.2 | 84.35 | ok |
| exact-raster-shares | 93.47 | 1.745 [1.677, 1.822] | 9.904 [9.384, 10.344] | 150.2 | 153.0 | 84.15 | ok |
| gdal-feature-pixels | 54.75 | 1.037 [1.012, 1.052] | 5.827 [5.528, 6.136] | 89.8 | 135.7 | 80.66 | ok |
| gdal-feature-shares | 86.03 | 1.640 [1.541, 1.678] | 9.227 [8.711, 9.525] | 121.9 | 139.2 | 80.72 | ok |
| gdal-raster-pixels | 94.38 | 1.767 [1.745, 1.878] | 10.028 [9.811, 10.285] | 224.5 | 186.7 | 80.64 | ok |
| gdal-raster-shares | 122.98 | 2.325 [2.231, 2.365] | 13.222 [12.228, 13.560] | 251.0 | 193.4 | 80.73 | ok |
| exactextractr-cdf | 79.44 | 1.497 [1.476, 4.831] | 8.789 [8.209, 25.234] | 115.0 | 572.6 | — | ok |
| terra-latest-grid-cdf | 354.95 | 6.762 [6.453, 9.120] | 38.798 [37.201, 50.555] | 355.0 | 322.8 | — | ok |
| geos-cdf | 42.77 | 0.816 [0.793, 0.837] | 4.576 [4.435, 4.724] | 96.2 | 108.0 | 61.81 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.39 | 8.50 | skarve | 9 | 9 | 218.79 |
| skarve-skv | 350.39 | 8.50 | geos-cdf | 11 | 11 | 89.87 |

### ranks_drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.10 | — | 3.068 [3.041, 3.129] | 74.0 | 44.6 | 15.00 | ok |
| skarve-skv (P) | 23.91 | 0.326 [0.320, 0.329] | — | 23.9 | 28.9 | 15.00 | ok |
| cogzilla | 94.85 | — | — | 94.8 | 265.6 | 205.61 | different definition · Ground-area rank with midpoint at exact crossings · up to 2 values outside the reference gate · max scaled error 0.000112 |
| exact-feature-pixels | 75.15 | 1.016 [1.008, 1.033] | 3.143 [3.094, 3.164] | 75.1 | 108.1 | 84.35 | ok |
| exact-feature-shares | 78.13 | 1.041 [1.023, 1.126] | 3.210 [3.179, 3.434] | 78.0 | 108.1 | 84.20 | ok |
| exact-raster-pixels | 85.97 | 1.159 [1.079, 1.274] | 3.556 [3.376, 3.892] | 86.0 | 136.8 | 84.26 | ok |
| exact-raster-shares | 88.13 | 1.190 [1.182, 1.207] | 3.689 [3.625, 3.716] | 88.0 | 137.6 | 84.06 | ok |
| gdal-feature-pixels | 77.75 | 1.049 [1.010, 1.079] | 3.255 [3.139, 3.287] | 77.6 | 108.2 | 80.61 | ok |
| gdal-feature-shares | 77.06 | 1.047 [1.029, 1.070] | 3.229 [3.200, 3.269] | 76.9 | 111.5 | 80.49 | ok |
| gdal-raster-pixels | 119.77 | 1.617 [1.595, 1.662] | 4.999 [4.879, 5.032] | 119.8 | 174.3 | 80.55 | ok |
| gdal-raster-shares | 126.59 | 1.709 [1.686, 1.756] | 5.298 [5.166, 5.353] | 126.5 | 174.7 | 80.57 | ok |
| exactextractr-cdf | 121.31 | 1.633 [1.611, 1.708] | 5.125 [4.905, 5.241] | 120.0 | 639.3 | — | ok |
| terra-latest-grid-cdf | 273.03 | 3.645 [3.558, 3.830] | 11.224 [11.046, 11.849] | 273.0 | 296.1 | — | ok |
| geos-cdf | 73.74 | 1.004 [0.979, 1.036] | 3.072 [3.029, 3.184] | 73.6 | 91.8 | 61.79 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 439.27 | 8.50 | skarve | 9 | 9 | 208.17 |
| skarve-skv | 439.27 | 8.50 | geos-cdf | 9 | 9 | 215.45 |

### ranks_drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.62 | — | 3.135 [3.096, 3.186] | 74.7 | 43.0 | 14.90 | ok |
| skarve-skv (P) | 23.80 | 0.319 [0.314, 0.323] | — | 25.2 | 28.6 | 14.89 | ok |
| cogzilla | 93.68 | — | — | 94.1 | 266.6 | 205.66 | different definition · Ground-area rank with midpoint at exact crossings · up to 2 values outside the reference gate · max scaled error 0.000112 |
| exact-feature-pixels | 73.38 | 0.943 [0.919, 1.013] | 3.072 [2.917, 3.170] | 73.4 | 118.1 | 84.19 | ok |
| exact-feature-shares | 77.33 | 1.030 [1.021, 1.103] | 3.260 [3.228, 3.416] | 77.4 | 121.5 | 84.18 | ok |
| exact-raster-pixels | 49.12 | 0.655 [0.642, 0.696] | 2.076 [2.013, 2.199] | 105.9 | 144.3 | 84.23 | ok |
| exact-raster-shares | 57.63 | 0.771 [0.747, 0.815] | 2.415 [2.366, 2.522] | 114.5 | 146.2 | 84.33 | ok |
| gdal-feature-pixels | 76.66 | 1.029 [0.964, 1.033] | 3.226 [3.180, 3.267] | 76.7 | 118.6 | 80.73 | ok |
| gdal-feature-shares | 79.28 | 1.058 [1.033, 1.103] | 3.318 [3.276, 3.456] | 79.3 | 121.5 | 80.83 | ok |
| gdal-raster-pixels | 92.15 | 1.230 [1.186, 1.256] | 3.809 [3.735, 3.974] | 219.6 | 180.1 | 80.68 | ok |
| gdal-raster-shares | 90.75 | 1.212 [1.198, 1.228] | 3.823 [3.750, 3.854] | 214.8 | 184.1 | 80.81 | ok |
| exactextractr-cdf | 93.95 | 1.269 [1.212, 1.305] | 3.980 [3.834, 4.144] | 128.0 | 650.4 | — | ok |
| terra-latest-grid-cdf | 261.77 | 3.471 [3.446, 3.756] | 11.024 [10.846, 11.755] | 262.0 | 295.9 | — | ok |
| geos-cdf | 36.00 | 0.474 [0.465, 0.493] | 1.513 [1.467, 1.586] | 97.5 | 107.2 | 61.75 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.39 | 8.50 | skarve | 7 | 7 | 323.47 |
| skarve-skv | 350.39 | 8.50 | geos-cdf | 29 | none | -186.56 |

### ranks_retail · 256 overlapping proxy store catchments · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 119.11 | — | 1.565 [1.550, 1.579] | 119.1 | 65.6 | 14.89 | ok |
| skarve-skv (P) | 76.32 | 0.639 [0.633, 0.645] | — | 76.3 | 40.9 | 15.00 | ok |
| cogzilla | 250.23 | — | — | 250.2 | 274.7 | 205.58 | different definition · Ground-area rank with midpoint at exact crossings · up to 26 values outside the reference gate · max scaled error 0.00498 |
| exact-feature-pixels | 206.58 | 1.726 [1.703, 1.739] | 2.698 [2.668, 2.719] | 206.6 | 133.0 | 84.25 | ok |
| exact-feature-shares | 320.71 | 2.687 [2.649, 2.699] | 4.199 [4.162, 4.219] | 320.6 | 132.9 | 84.16 | ok |
| exact-raster-pixels | 198.31 | 1.661 [1.633, 1.668] | 2.590 [2.577, 2.600] | 198.2 | 145.4 | 84.22 | ok |
| exact-raster-shares | 315.95 | 2.644 [2.607, 2.708] | 4.133 [4.110, 4.193] | 315.8 | 182.0 | 84.40 | ok |
| gdal-feature-pixels | 250.26 | 2.095 [2.074, 2.106] | 3.268 [3.243, 3.295] | 250.1 | 132.2 | 80.67 | ok |
| gdal-feature-shares | 336.24 | 2.815 [2.768, 2.858] | 4.380 [4.367, 4.456] | 336.1 | 132.2 | 80.76 | ok |
| gdal-raster-pixels | 251.13 | 2.098 [2.072, 2.226] | 3.282 [3.271, 3.464] | 251.2 | 207.2 | 80.80 | ok |
| gdal-raster-shares | 385.59 | 3.239 [3.179, 3.342] | 5.045 [4.981, 5.158] | 385.5 | 224.7 | 80.60 | ok |
| exactextractr-cdf | 548.42 | 4.606 [4.289, 7.456] | 7.209 [6.635, 11.588] | 549.0 | 740.9 | — | ok |
| terra-latest-grid-cdf | 4,708.73 | 39.563 [37.985, 40.209] | 61.701 [59.539, 62.968] | 4,708.0 | 395.3 | — | ok |
| geos-cdf | 167.50 | 1.400 [1.391, 1.457] | 2.188 [2.177, 2.238] | 167.4 | 146.3 | 61.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 439.27 | 8.50 | skarve | 11 | 11 | 120.42 |
| skarve-skv | 439.27 | 8.50 | geos-cdf | 5 | 5 | 781.88 |

### ranks_retail · 256 overlapping proxy store catchments · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.86 | — | 1.394 [1.245, 1.458] | 142.5 | 89.6 | 14.93 | ok |
| skarve-skv (P) | 45.24 | 0.717 [0.686, 0.803] | — | 97.5 | 42.5 | 14.92 | ok |
| cogzilla | 251.21 | — | — | 251.6 | 272.7 | 205.52 | different definition · Ground-area rank with midpoint at exact crossings · up to 26 values outside the reference gate · max scaled error 0.00498 |
| exact-feature-pixels | 207.17 | 3.245 [3.051, 3.676] | 4.562 [4.450, 4.683] | 207.5 | 142.4 | 84.18 | ok |
| exact-feature-shares | 323.54 | 5.149 [4.874, 5.694] | 7.150 [7.053, 7.265] | 323.9 | 145.6 | 84.25 | ok |
| exact-raster-pixels | 156.13 | 2.497 [2.398, 2.768] | 3.474 [3.412, 3.509] | 213.4 | 156.1 | 84.23 | ok |
| exact-raster-shares | 294.17 | 4.711 [4.570, 5.162] | 6.563 [6.431, 6.629] | 350.6 | 190.5 | 84.28 | ok |
| gdal-feature-pixels | 249.96 | 3.998 [3.719, 4.435] | 5.575 [5.423, 5.686] | 250.6 | 148.0 | 80.78 | ok |
| gdal-feature-shares | 345.11 | 5.501 [5.145, 6.060] | 7.615 [7.500, 7.758] | 345.6 | 143.4 | 80.52 | ok |
| gdal-raster-pixels | 243.20 | 3.860 [3.633, 4.312] | 5.409 [5.297, 5.538] | 369.9 | 204.9 | 80.74 | ok |
| gdal-raster-shares | 374.86 | 5.965 [5.542, 6.658] | 8.360 [8.081, 8.435] | 493.9 | 237.7 | 80.70 | ok |
| exactextractr-cdf | 512.78 | 8.524 [7.948, 13.167] | 11.328 [10.550, 18.862] | 570.0 | 776.3 | — | ok |
| terra-latest-grid-cdf | 4,654.45 | 74.718 [71.642, 81.636] | 103.870 [102.160, 105.279] | 4,655.0 | 388.8 | — | ok |
| geos-cdf | 75.71 | 1.213 [1.170, 1.327] | 1.691 [1.642, 1.724] | 242.4 | 156.9 | 61.46 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.39 | 8.50 | skarve | 20 | none | -119.01 |
| skarve-skv | 350.39 | 8.50 | geos-cdf | 12 | 11 | 64.59 |

### ranks_hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 212.74 | — | 1.227 [1.189, 1.259] | 212.7 | 116.9 | 15.00 | ok |
| skarve-skv (P) | 172.25 | 0.815 [0.794, 0.841] | — | 172.2 | 80.3 | 15.00 | ok |
| cogzilla | 574.39 | — | — | 574.3 | 286.4 | 205.62 | different definition · Ground-area rank with midpoint at exact crossings · up to 10 values outside the reference gate · max scaled error 0.0046 |
| exact-feature-pixels | 469.43 | 2.208 [2.195, 2.248] | 2.718 [2.656, 2.829] | 469.3 | 143.3 | 84.33 | ok |
| exact-feature-shares | 640.33 | 3.025 [2.969, 3.071] | 3.715 [3.633, 3.853] | 640.2 | 142.9 | 84.35 | ok |
| exact-raster-pixels | 407.53 | 1.932 [1.900, 1.980] | 2.383 [2.335, 2.460] | 407.4 | 160.1 | 84.12 | ok |
| exact-raster-shares | 614.29 | 2.921 [2.862, 2.945] | 3.547 [3.503, 3.702] | 614.2 | 216.0 | 84.39 | ok |
| gdal-feature-pixels | 496.23 | 2.349 [2.302, 2.376] | 2.874 [2.817, 2.968] | 496.1 | 138.9 | 80.65 | ok |
| gdal-feature-shares | 627.70 | 2.991 [2.919, 3.009] | 3.693 [3.546, 3.759] | 627.5 | 137.8 | 80.92 | ok |
| gdal-raster-pixels | 511.80 | 2.439 [2.378, 2.490] | 2.999 [2.948, 3.071] | 511.7 | 227.3 | 80.64 | ok |
| gdal-raster-shares | 704.64 | 3.367 [3.283, 3.409] | 4.132 [4.060, 4.239] | 704.6 | 271.8 | 80.65 | ok |
| exactextractr-cdf | 2,332.96 | 10.853 [10.325, 12.706] | 13.544 [12.490, 15.580] | 2,333.0 | 693.6 | — | ok |
| terra-latest-grid-cdf | 29,641.94 | 139.686 [138.121, 142.152] | 171.952 [167.598, 178.461] | 29,638.0 | 427.1 | — | ok |
| geos-cdf | 308.88 | 1.452 [1.432, 1.477] | 1.787 [1.720, 1.858] | 308.7 | 153.3 | 61.63 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 439.27 | 8.50 | skarve | 11 | 12 | 74.86 |
| skarve-skv | 439.27 | 8.50 | geos-cdf | 4 | 4 | 1,321.08 |

### ranks_hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 103.97 | — | 1.504 [1.469, 1.555] | 278.0 | 95.8 | 14.99 | ok |
| skarve-skv (P) | 68.58 | 0.665 [0.643, 0.681] | — | 248.1 | 42.3 | 15.00 | ok |
| cogzilla | 573.18 | — | — | 573.6 | 291.0 | 205.37 | different definition · Ground-area rank with midpoint at exact crossings · up to 10 values outside the reference gate · max scaled error 0.0046 |
| exact-feature-pixels | 485.77 | 4.703 [4.525, 4.789] | 7.086 [7.037, 7.107] | 486.1 | 159.3 | 84.32 | ok |
| exact-feature-shares | 663.67 | 6.403 [6.171, 6.543] | 9.671 [9.595, 9.884] | 665.1 | 159.0 | 84.17 | ok |
| exact-raster-pixels | 381.79 | 3.678 [3.555, 3.762] | 5.554 [5.509, 5.607] | 439.5 | 169.6 | 84.25 | ok |
| exact-raster-shares | 602.84 | 5.822 [5.625, 6.031] | 8.788 [8.665, 8.949] | 659.8 | 223.7 | 84.40 | ok |
| gdal-feature-pixels | 522.54 | 5.025 [4.878, 5.148] | 7.601 [7.555, 7.679] | 524.3 | 170.6 | 80.84 | ok |
| gdal-feature-shares | 658.29 | 6.329 [6.143, 6.541] | 9.565 [9.523, 9.688] | 660.4 | 158.0 | 80.66 | ok |
| gdal-raster-pixels | 510.65 | 4.891 [4.765, 5.010] | 7.429 [7.386, 7.485] | 634.6 | 223.4 | 80.72 | ok |
| gdal-raster-shares | 716.26 | 6.930 [6.690, 7.092] | 10.415 [10.359, 10.474] | 840.6 | 273.3 | 80.53 | ok |
| exactextractr-cdf | 2,354.37 | 23.251 [20.765, 26.132] | 34.155 [32.083, 39.436] | 2,357.0 | 702.9 | — | ok |
| terra-latest-grid-cdf | 29,794.60 | 285.281 [278.726, 293.339] | 433.391 [430.801, 437.576] | 29,792.0 | 428.8 | — | ok |
| geos-cdf | 158.72 | 1.528 [1.465, 1.570] | 2.314 [2.298, 2.336] | 522.2 | 159.1 | 61.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.39 | 8.50 | skarve | 10 | 10 | 103.46 |
| skarve-skv | 350.39 | 8.50 | geos-cdf | 4 | 4 | 817.98 |

### ranks_admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.27 | — | 0.980 [0.966, 1.009] | 53.3 | 43.9 | 15.01 | ok |
| skarve-skv (P) | 54.72 | 1.020 [0.991, 1.035] | — | 54.6 | 41.0 | 14.89 | ok |
| cogzilla | 104.80 | — | — | 104.7 | 248.4 | 205.35 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 73.39 | 1.365 [1.325, 1.391] | 1.346 [1.316, 1.352] | 73.4 | 96.6 | 84.38 | ok |
| exact-feature-shares | 79.01 | 1.470 [1.414, 1.512] | 1.444 [1.417, 1.461] | 78.9 | 96.5 | 84.35 | ok |
| exact-raster-pixels | 64.48 | 1.208 [1.161, 1.241] | 1.181 [1.172, 1.199] | 64.4 | 99.4 | 84.19 | ok |
| exact-raster-shares | 71.15 | 1.326 [1.296, 1.351] | 1.309 [1.294, 1.317] | 71.1 | 101.1 | 84.04 | ok |
| gdal-feature-pixels | 63.88 | 1.199 [1.148, 1.209] | 1.175 [1.152, 1.183] | 63.8 | 94.1 | 80.63 | ok |
| gdal-feature-shares | 66.33 | 1.245 [1.188, 1.254] | 1.220 [1.200, 1.224] | 66.3 | 93.9 | 80.52 | ok |
| gdal-raster-pixels | 64.88 | 1.211 [1.173, 1.226] | 1.185 [1.164, 1.203] | 64.8 | 97.9 | 80.82 | ok |
| gdal-raster-shares | 69.51 | 1.296 [1.243, 1.341] | 1.275 [1.244, 1.293] | 69.4 | 99.1 | 80.63 | ok |
| exactextractr-cdf | 455.63 | 8.464 [8.298, 8.819] | 8.349 [8.059, 8.605] | 456.0 | 605.9 | — | ok |
| terra-latest-grid-cdf | 364.27 | 6.838 [6.669, 6.895] | 6.666 [6.565, 6.761] | 364.0 | 260.2 | — | ok |
| geos-cdf | 37.20 | 0.698 [0.667, 0.702] | 0.683 [0.666, 0.690] | 37.1 | 74.1 | 61.65 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8.66 | 0.12 | skarve | no finite | none | -19.82 |
| skarve-skv | 8.66 | 0.12 | geos-cdf | no finite | none | -237.34 |

### ranks_admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.84 | — | 0.970 [0.853, 1.023] | 64.9 | 42.2 | 14.87 | ok |
| skarve-skv (P) | 31.86 | 1.031 [0.978, 1.172] | — | 70.4 | 41.2 | 14.88 | ok |
| cogzilla | 104.91 | — | — | 105.3 | 247.7 | 205.70 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 73.65 | 2.411 [2.264, 2.459] | 2.325 [2.052, 2.377] | 73.7 | 96.6 | 84.34 | ok |
| exact-feature-shares | 78.78 | 2.567 [2.432, 2.601] | 2.475 [2.204, 2.519] | 78.8 | 96.6 | 84.35 | ok |
| exact-raster-pixels | 64.27 | 2.098 [2.022, 2.179] | 2.009 [1.799, 2.129] | 64.3 | 99.5 | 84.28 | ok |
| exact-raster-shares | 71.15 | 2.334 [2.171, 2.385] | 2.229 [1.992, 2.298] | 71.2 | 101.5 | 84.45 | ok |
| gdal-feature-pixels | 64.09 | 2.073 [1.975, 2.122] | 2.020 [1.802, 2.052] | 64.1 | 94.3 | 80.79 | ok |
| gdal-feature-shares | 67.27 | 2.186 [2.065, 2.225] | 2.101 [1.887, 2.145] | 67.3 | 94.1 | 80.67 | ok |
| gdal-raster-pixels | 64.84 | 2.106 [1.994, 2.142] | 2.048 [1.817, 2.074] | 64.8 | 97.4 | 80.59 | ok |
| gdal-raster-shares | 70.16 | 2.277 [2.149, 2.317] | 2.207 [1.962, 2.251] | 70.2 | 98.8 | 80.58 | ok |
| exactextractr-cdf | 456.37 | 14.879 [14.243, 15.677] | 13.977 [12.587, 15.590] | 456.0 | 606.3 | — | ok |
| terra-latest-grid-cdf | 365.51 | 11.984 [11.350, 12.118] | 11.523 [10.094, 11.735] | 366.0 | 260.1 | — | ok |
| geos-cdf | 19.09 | 0.623 [0.586, 0.633] | 0.602 [0.533, 0.615] | 57.9 | 74.7 | 61.58 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8.68 | 0.12 | skarve | no finite | none | -31.92 |
| skarve-skv | 8.68 | 0.12 | geos-cdf | no finite | none | -192.96 |

### ranks_boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 176.55 | — | 1.027 [0.979, 1.064] | 176.5 | 156.7 | 15.01 | ok |
| skarve-skv (P) | 174.87 | 0.974 [0.940, 1.022] | — | 174.8 | 138.4 | 15.00 | ok |
| cogzilla | 629.64 | — | — | 629.5 | 303.1 | 205.73 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 396.23 | 2.256 [2.117, 2.296] | 2.251 [2.241, 2.351] | 396.1 | 151.9 | 84.11 | ok |
| exact-feature-shares | 430.72 | 2.428 [2.283, 2.482] | 2.451 [2.429, 2.526] | 430.6 | 131.1 | 84.17 | ok |
| exact-raster-pixels | 330.36 | 1.874 [1.767, 1.913] | 1.880 [1.861, 1.964] | 330.3 | 168.2 | 84.19 | ok |
| exact-raster-shares | 369.85 | 2.114 [1.980, 2.152] | 2.103 [2.082, 2.210] | 369.7 | 171.8 | 84.45 | ok |
| gdal-feature-pixels | 444.61 | 2.510 [2.364, 2.548] | 2.540 [2.490, 2.576] | 444.5 | 148.5 | 80.68 | ok |
| gdal-feature-shares | 350.90 | 2.007 [1.870, 2.025] | 2.003 [1.970, 2.070] | 350.8 | 127.0 | 80.61 | ok |
| gdal-raster-pixels | 474.46 | 2.688 [2.513, 2.827] | 2.704 [2.666, 2.821] | 474.3 | 262.4 | 80.48 | ok |
| gdal-raster-shares | 396.65 | 2.259 [2.106, 2.283] | 2.273 [2.235, 2.348] | 396.5 | 214.1 | 80.70 | ok |
| exactextractr-cdf | 4,052.69 | 22.734 [21.673, 24.541] | 23.164 [22.774, 23.499] | 4,053.0 | 813.4 | — | ok |
| terra-latest-grid-cdf | 9,220.42 | 52.246 [48.744, 53.448] | 52.554 [52.271, 54.054] | 9,220.0 | 751.4 | — | ok |
| geos-cdf | 120.58 | 0.690 [0.641, 0.746] | 0.688 [0.682, 0.751] | 120.5 | 162.8 | 61.69 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 145.83 | 2.21 | skarve | 87 | none | -91.69 |
| skarve-skv | 145.83 | 2.21 | geos-cdf | no finite | none | -792.26 |

### ranks_boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 70.81 | — | 1.028 [1.011, 1.052] | 238.0 | 68.4 | 14.89 | ok |
| skarve-skv (P) | 69.02 | 0.973 [0.951, 0.989] | — | 241.8 | 45.1 | 14.88 | ok |
| cogzilla | 630.79 | — | — | 631.1 | 299.6 | 205.59 | different definition · Ground-area rank with midpoint at exact crossings · max scaled error 0 |
| exact-feature-pixels | 438.27 | 6.210 [6.054, 6.308] | 6.369 [6.281, 6.500] | 442.7 | 162.2 | 84.45 | ok |
| exact-feature-shares | 472.86 | 6.702 [6.498, 6.814] | 6.905 [6.777, 6.975] | 477.5 | 143.1 | 84.17 | ok |
| exact-raster-pixels | 317.15 | 4.471 [4.437, 4.527] | 4.608 [4.553, 4.664] | 348.8 | 168.3 | 84.29 | ok |
| exact-raster-shares | 356.22 | 5.062 [4.950, 5.145] | 5.156 [5.119, 5.223] | 388.6 | 171.2 | 84.48 | ok |
| gdal-feature-pixels | 495.11 | 6.974 [6.889, 7.027] | 7.144 [7.083, 7.247] | 498.8 | 155.9 | 80.69 | ok |
| gdal-feature-shares | 404.78 | 5.715 [5.618, 5.812] | 5.878 [5.779, 5.971] | 409.6 | 130.7 | 80.75 | ok |
| gdal-raster-pixels | 454.55 | 6.420 [6.345, 6.530] | 6.625 [6.492, 6.705] | 538.8 | 224.0 | 80.75 | ok |
| gdal-raster-shares | 385.54 | 5.476 [5.403, 5.542] | 5.584 [5.492, 5.761] | 470.6 | 200.1 | 80.75 | ok |
| exactextractr-cdf | 4,064.57 | 56.783 [56.552, 58.009] | 58.681 [56.688, 59.835] | 4,109.0 | 850.5 | — | ok |
| terra-latest-grid-cdf | 9,286.55 | 131.089 [128.155, 132.392] | 134.432 [133.893, 135.052] | 9,286.0 | 757.5 | — | ok |
| geos-cdf | 74.70 | 1.061 [1.028, 1.110] | 1.082 [1.069, 1.161] | 186.4 | 174.3 | 61.66 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 98.51 | 2.21 | skarve | 56 | none | -72.26 |
| skarve-skv | 98.51 | 2.21 | geos-cdf | 18 | 11 | 15.69 |

### ranks_coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 5.11 | — | 1.003 [0.970, 1.037] | 5.0 | 25.8 | 14.88 | ok |
| skarve-skv (P) | 5.18 | 0.997 [0.964, 1.031] | — | 5.1 | 25.3 | 15.00 | ok |
| cogzilla | 12.58 | — | — | 12.5 | 244.0 | 205.58 | different definition · Ground-area rank with midpoint at exact crossings · up to 1 values outside the reference gate · max scaled error 0.00269 |
| exact-feature-pixels | 8.79 | 1.730 [1.680, 1.752] | 1.734 [1.623, 1.760] | 8.7 | 92.5 | 84.18 | ok |
| exact-feature-shares | 8.81 | 1.710 [1.694, 1.751] | 1.737 [1.671, 1.793] | 8.7 | 92.4 | 84.22 | ok |
| exact-raster-pixels | 8.75 | 1.711 [1.680, 1.745] | 1.707 [1.676, 1.779] | 8.7 | 93.1 | 84.56 | ok |
| exact-raster-shares | 8.89 | 1.742 [1.701, 1.761] | 1.742 [1.685, 1.779] | 8.8 | 92.9 | 84.33 | ok |
| gdal-feature-pixels | 9.64 | 1.865 [1.848, 1.923] | 1.877 [1.839, 1.930] | 9.6 | 92.0 | 80.74 | ok |
| gdal-feature-shares | 8.51 | 1.666 [1.620, 1.700] | 1.674 [1.623, 1.731] | 8.4 | 91.1 | 80.51 | ok |
| gdal-raster-pixels | 10.09 | 1.964 [1.878, 2.013] | 1.927 [1.874, 2.027] | 10.0 | 92.8 | 80.49 | ok |
| gdal-raster-shares | 8.88 | 1.731 [1.689, 1.775] | 1.744 [1.676, 1.795] | 8.8 | 92.6 | 80.90 | ok |
| exactextractr-cdf | 35.40 | 6.991 [6.332, 7.203] | 6.820 [6.543, 7.287] | 35.0 | 605.5 | — | ok |
| terra-latest-grid-cdf | 36.26 | 7.092 [6.786, 7.187] | 7.279 [6.596, 7.415] | 36.0 | 271.9 | — | ok |
| geos-cdf | 6.67 | 1.294 [1.251, 1.323] | 1.289 [1.264, 1.348] | 6.6 | 69.6 | 61.66 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.96 | 0.06 | skarve | no finite | none | -6.90 |
| skarve-skv | 6.96 | 0.06 | geos-cdf | 5 | 4 | 14.42 |

### ranks_coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Inverse CDF at 25%, 50%, 75% and 95%

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 5.36 | — | 0.991 [0.987, 1.039] | 6.1 | 25.3 | 14.87 | ok |
| skarve-skv (P) | 5.37 | 1.009 [0.962, 1.013] | — | 6.0 | 25.7 | 14.89 | ok |
| cogzilla | 12.49 | — | — | 13.8 | 244.6 | 205.66 | different definition · Ground-area rank with midpoint at exact crossings · up to 1 values outside the reference gate · max scaled error 0.00269 |
| exact-feature-pixels | 10.55 | 1.967 [1.904, 2.014] | 1.963 [1.942, 1.990] | 12.7 | 93.3 | 84.25 | ok |
| exact-feature-shares | 10.43 | 1.952 [1.895, 2.002] | 1.962 [1.906, 1.986] | 12.8 | 93.2 | 84.34 | ok |
| exact-raster-pixels | 9.80 | 1.823 [1.789, 1.885] | 1.854 [1.803, 1.869] | 13.3 | 93.2 | 84.27 | ok |
| exact-raster-shares | 9.80 | 1.819 [1.767, 1.885] | 1.836 [1.787, 1.852] | 13.4 | 93.3 | 84.42 | ok |
| gdal-feature-pixels | 11.43 | 2.132 [2.111, 2.260] | 2.153 [2.117, 2.238] | 14.0 | 92.8 | 80.85 | ok |
| gdal-feature-shares | 10.35 | 1.953 [1.849, 2.010] | 1.950 [1.906, 1.989] | 13.1 | 92.1 | 80.79 | ok |
| gdal-raster-pixels | 12.29 | 2.294 [2.210, 2.339] | 2.273 [2.217, 2.369] | 19.1 | 93.4 | 80.75 | ok |
| gdal-raster-shares | 11.08 | 2.086 [2.023, 2.153] | 2.093 [2.048, 2.194] | 17.9 | 92.9 | 80.85 | ok |
| exactextractr-cdf | 36.85 | 6.646 [6.504, 8.096] | 6.858 [6.401, 8.140] | 39.0 | 606.9 | — | ok |
| terra-latest-grid-cdf | 36.66 | 6.870 [6.563, 7.130] | 6.823 [6.667, 7.169] | 37.0 | 271.9 | — | ok |
| geos-cdf | 5.88 | 1.097 [1.049, 1.148] | 1.100 [1.056, 1.143] | 12.7 | 71.5 | 61.55 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.17 | 0.06 | skarve | no finite | none | -6.91 |
| skarve-skv | 7.17 | 0.06 | geos-cdf | 15 | none | -0.20 |

## Four co-registered rasters together · [bundle](../data/recheck/public/changing/measured/bundle)

AMD EPYC 7763 64-Core Processor · Four sources at once · [driver](https://github.com/FlorentCf/skarve/commit/60cf4afec05579c2dedfa08b7816a4db5afb8881)

[Workflow 52347610426](https://github.com/FlorentCf/skarve/actions/runs/52347610426) · [Measured build and worker](../data/recheck/public/changing/receipt.json)

All inputs start closed. Each repetition includes preparing any coverage operator. The four source files contain count, perimeter, surface and volume. Each uses its own valid mask. Bundle permits a single multi-source call. Arrivals requires an answer before opening the next raster. See [the observed arrival curves](../data/recheck/export/arrivals.csv).

### grid_admin · Four building layers, 416 reporting areas · 1 CPU

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 282.70 | — | 282.7 | 150.4 | 23.15 | ok |
| terrio | 410.27 | 1.465 [1.444, 1.471] | 410.1 | 143.8 | 38.23 | ok |
| exact-feature | 567.70 | 2.010 [1.998, 2.034] | 567.6 | 192.0 | 89.72 | ok |
| exact-raster | 552.56 | 1.972 [1.931, 2.105] | 552.5 | 292.9 | 89.56 | ok |
| gdal-feature | 763.18 | 2.695 [2.651, 2.721] | 763.1 | 191.8 | 86.27 | ok |
| gdal-raster | 1,255.60 | 4.459 [4.384, 4.526] | 1,255.5 | 332.3 | 86.07 | ok |
| exactextractr | 834.80 | 2.990 [2.920, 3.926] | 835.0 | 698.7 | — | ok |
| terrio-reducer | 390.29 | 1.384 [1.354, 1.419] | 390.3 | 144.4 | 38.30 | ok |
| geohalo | 817.90 | 2.887 [2.816, 2.921] | 817.9 | 633.6 | 254.88 | ok |
| extractrs | 667.60 | 2.339 [2.301, 2.413] | 667.5 | 444.5 | 244.85 | ok |

### grid_admin · Four building layers, 416 reporting areas · 4 CPUs

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 169.94 | — | 605.3 | 130.8 | 23.28 | ok |
| terrio | 182.78 | 1.060 [1.037, 1.084] | 672.4 | 260.9 | 38.26 | ok |
| exact-feature | 605.88 | 3.541 [3.456, 3.591] | 668.5 | 212.1 | 89.59 | ok |
| exact-raster | 446.44 | 2.617 [2.555, 2.634] | 646.2 | 194.5 | 89.51 | ok |
| gdal-feature | 738.57 | 4.338 [4.251, 4.353] | 738.5 | 192.2 | 86.24 | ok |
| gdal-raster | 1,256.28 | 7.303 [7.143, 7.399] | 1,256.2 | 332.6 | 86.36 | ok |
| exactextractr | 852.03 | 4.979 [4.892, 6.444] | 915.0 | 712.7 | — | ok |
| terrio-reducer | 192.09 | 1.126 [1.105, 1.140] | 612.5 | 167.5 | 38.30 | ok |
| geohalo | 765.26 | 4.465 [4.334, 4.537] | 1,139.4 | 639.9 | 254.86 | ok |
| extractrs | 558.71 | 3.259 [3.208, 3.327] | 972.2 | 428.8 | 244.95 | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 1 CPU

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 326.73 | — | 326.6 | 161.0 | 23.15 | ok |
| terrio | 309.48 | 0.948 [0.935, 0.960] | 309.2 | 155.1 | 38.25 | ok |
| exact-feature | 860.55 | 2.636 [2.617, 2.694] | 860.4 | 209.3 | 89.57 | ok |
| exact-raster | 541.72 | 1.659 [1.652, 1.673] | 541.5 | 298.1 | 89.57 | ok |
| gdal-feature | 418.06 | 1.280 [1.263, 1.299] | 417.8 | 206.5 | 86.15 | ok |
| gdal-raster | 506.80 | 1.549 [1.514, 1.582] | 506.7 | 339.0 | 86.33 | ok |
| exactextractr | 1,512.12 | 4.632 [4.517, 4.741] | 1,513.0 | 1,407.7 | — | ok |
| terrio-reducer | 261.76 | 0.798 [0.791, 0.819] | 261.7 | 154.6 | 38.30 | ok |
| geohalo | 931.21 | 2.854 [2.820, 2.885] | 931.1 | 601.3 | 254.68 | ok |
| extractrs | 478.22 | 1.471 [1.456, 1.495] | 478.2 | 406.7 | 244.78 | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 4 CPUs

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 170.47 | — | 545.8 | 143.0 | 23.29 | ok |
| terrio | 134.38 | 0.792 [0.778, 0.803] | 497.2 | 274.4 | 38.25 | ok |
| exact-feature | 961.73 | 5.662 [5.580, 5.798] | 987.4 | 221.6 | 89.73 | ok |
| exact-raster | 437.63 | 2.570 [2.552, 2.618] | 630.1 | 202.8 | 89.52 | ok |
| gdal-feature | 415.73 | 2.468 [2.399, 2.498] | 415.7 | 206.5 | 86.12 | ok |
| gdal-raster | 498.27 | 2.943 [2.880, 3.008] | 498.3 | 338.4 | 86.15 | ok |
| exactextractr | 1,358.50 | 7.969 [7.759, 8.250] | 1,570.0 | 1,502.7 | — | ok |
| terrio-reducer | 164.38 | 0.965 [0.955, 1.023] | 439.7 | 171.2 | 38.15 | ok |
| geohalo | 807.85 | 4.749 [4.703, 4.841] | 1,008.1 | 648.7 | 254.81 | ok |
| extractrs | 310.20 | 1.830 [1.795, 1.860] | 571.6 | 423.6 | 245.01 | ok |

## New rasters arriving on the same grid · [arrivals](../data/recheck/public/changing/measured/arrivals)

AMD EPYC 7763 64-Core Processor · Four successive rasters · [driver](https://github.com/FlorentCf/skarve/commit/60cf4afec05579c2dedfa08b7816a4db5afb8881)

[Workflow 52347610426](https://github.com/FlorentCf/skarve/actions/runs/52347610426) · [Measured build and worker](../data/recheck/public/changing/receipt.json)

All inputs start closed. Each repetition includes preparing any coverage operator. The four source files contain count, perimeter, surface and volume. Each uses its own valid mask. Bundle permits a single multi-source call. Arrivals requires an answer before opening the next raster. See [the observed arrival curves](../data/recheck/export/arrivals.csv).

### grid_admin · Four building layers, 416 reporting areas · 1 CPU

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 547.66 | — | 547.5 | 274.3 | 135.50 | 198.65 | ok |
| terrio | 1,061.14 | 1.935 [1.930, 1.950] | 1,060.9 | 149.4 | 265.76 | 38.29 | ok |
| exact-feature | 1,278.30 | 2.338 [2.333, 2.349] | 1,278.0 | 130.8 | 321.46 | 89.65 | ok |
| exact-raster | 1,258.96 | 2.297 [2.259, 2.306] | 1,258.9 | 155.8 | 317.03 | 89.52 | ok |
| gdal-feature | 1,092.68 | 1.995 [1.992, 2.012] | 1,092.4 | 126.9 | 274.63 | 86.11 | ok |
| gdal-raster | 1,222.91 | 2.234 [2.225, 2.241] | 1,222.8 | 212.0 | 305.92 | 86.25 | ok |
| exactextractr | 1,772.61 | 3.229 [3.196, 3.769] | 1,772.0 | 562.7 | 450.28 | — | ok |
| terrio-reducer | 411.17 | 0.752 [0.749, 0.760] | 411.0 | 143.5 | 262.93 | 38.13 | ok |
| geohalo | 817.85 | 1.491 [1.455, 1.502] | 817.8 | 632.3 | 581.07 | 254.90 | ok |
| extractrs | 671.21 | 1.228 [1.191, 1.251] | 671.2 | 444.5 | 325.45 | 245.21 | ok |

### grid_admin · Four building layers, 416 reporting areas · 4 CPUs

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 228.18 | — | 642.5 | 281.8 | 58.88 | 198.54 | ok |
| terrio | 466.69 | 2.042 [2.010, 2.072] | 1,673.3 | 183.3 | 118.99 | 38.14 | ok |
| exact-feature | 1,321.86 | 5.791 [5.661, 5.911] | 1,382.3 | 158.1 | 332.48 | 89.51 | ok |
| exact-raster | 1,098.92 | 4.786 [4.684, 4.877] | 1,294.5 | 138.6 | 276.83 | 89.96 | ok |
| gdal-feature | 1,169.55 | 5.077 [4.991, 5.168] | 1,243.1 | 152.7 | 292.09 | 86.46 | ok |
| gdal-raster | 1,057.73 | 4.628 [4.549, 4.687] | 1,523.0 | 186.5 | 265.91 | 86.26 | ok |
| exactextractr | 1,843.54 | 8.089 [7.956, 9.336] | 1,910.0 | 582.0 | 468.27 | — | ok |
| terrio-reducer | 195.85 | 0.854 [0.832, 0.880] | 616.0 | 165.4 | 118.31 | 38.29 | ok |
| geohalo | 772.99 | 3.394 [3.286, 3.468] | 1,143.9 | 639.6 | 573.56 | 254.89 | ok |
| extractrs | 560.62 | 2.460 [2.396, 2.535] | 973.8 | 428.6 | 296.32 | 244.93 | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 1 CPU

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 682.00 | — | 681.7 | 271.2 | 170.44 | 198.61 | ok |
| terrio | 553.07 | 0.814 [0.801, 0.829] | 552.8 | 155.7 | 137.59 | 38.17 | ok |
| exact-feature | 1,697.69 | 2.486 [2.473, 2.534] | 1,697.6 | 135.0 | 426.80 | 89.37 | ok |
| exact-raster | 1,167.56 | 1.719 [1.696, 1.745] | 1,167.5 | 159.8 | 293.39 | 89.50 | ok |
| gdal-feature | 309.36 | 0.451 [0.444, 0.460] | 309.3 | 131.2 | 79.45 | 86.40 | ok |
| gdal-raster | 515.45 | 0.760 [0.746, 0.770] | 515.3 | 213.3 | 132.53 | 86.17 | ok |
| exactextractr | 3,401.65 | 4.985 [4.663, 5.043] | 3,402.0 | 1,041.4 | 852.41 | — | ok |
| terrio-reducer | 274.99 | 0.401 [0.397, 0.424] | 274.9 | 153.3 | 130.92 | 38.18 | ok |
| geohalo | 937.76 | 1.374 [1.365, 1.404] | 937.5 | 641.6 | 709.57 | 255.02 | ok |
| extractrs | 489.83 | 0.712 [0.709, 0.719] | 489.7 | 406.5 | 144.28 | 244.94 | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 4 CPUs

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 237.56 | — | 769.6 | 279.2 | 59.66 | 198.50 | ok |
| terrio | 257.05 | 1.077 [1.050, 1.109] | 817.5 | 184.0 | 65.41 | 38.17 | ok |
| exact-feature | 1,802.06 | 7.589 [7.476, 7.691] | 1,831.1 | 176.7 | 453.24 | 89.68 | ok |
| exact-raster | 1,062.60 | 4.474 [4.424, 4.575] | 1,257.8 | 157.8 | 269.15 | 89.37 | ok |
| gdal-feature | 446.69 | 1.881 [1.853, 1.907] | 489.2 | 153.9 | 113.04 | 86.27 | ok |
| gdal-raster | 354.58 | 1.491 [1.460, 1.530] | 855.5 | 183.4 | 90.14 | 86.21 | ok |
| exactextractr | 3,208.99 | 13.430 [12.838, 13.790] | 3,403.0 | 1,044.4 | 815.06 | — | ok |
| terrio-reducer | 161.96 | 0.686 [0.662, 0.703] | 435.8 | 170.4 | 69.43 | 38.17 | ok |
| geohalo | 820.07 | 3.465 [3.384, 3.512] | 1,019.7 | 647.1 | 675.50 | 254.79 | ok |
| extractrs | 305.27 | 1.282 [1.261, 1.313] | 568.3 | 422.5 | 98.33 | 244.94 | ok |

## Original files together with R weighting grids · [zonal-bundle-3071aa4](../data/recheck/public/changing/measured/zonal-bundle-3071aa4)

AMD EPYC 7763 64-Core Processor · Four sources at once · [driver](https://github.com/FlorentCf/skarve/commit/d9839d78e789e0b0a9140791ea3c0c6a35cd2a41)

[Workflow 52347610426](https://github.com/FlorentCf/skarve/actions/runs/52347610426) · [Measured build and worker](../data/recheck/public/changing/receipt.json)

All inputs start closed. Each repetition includes preparing any coverage operator. The four source files contain count, perimeter, surface and volume. Each uses its own valid mask. Bundle permits a single multi-source call. Arrivals requires an answer before opening the next raster. See [the observed arrival curves](../data/recheck/export/arrivals.csv).

### grid_admin · Four building layers, 416 reporting areas · 1 CPU

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 281.90 | — | 281.8 | 147.7 | 23.29 | ok |
| exactextractr | 815.92 | 2.908 [2.855, 3.900] | 815.0 | 698.4 | — | ok |
| geohalo | 789.19 | 2.798 [2.785, 2.815] | 789.1 | 591.7 | 254.87 | ok |
| zonal-r | 4,269.53 | 14.998 [14.778, 17.218] | 4,269.0 | 1,680.5 | — | ok |

### grid_admin · Four building layers, 416 reporting areas · 4 CPUs

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 171.10 | — | 604.2 | 130.6 | 23.23 | ok |
| exactextractr | 851.29 | 5.009 [4.856, 6.551] | 915.0 | 728.6 | — | ok |
| geohalo | 746.68 | 4.388 [4.121, 4.413] | 1,115.6 | 600.4 | 255.06 | ok |
| zonal-r | 4,392.61 | 25.625 [24.072, 29.481] | 4,451.0 | 1,706.0 | — | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 1 CPU

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 327.02 | — | 326.9 | 233.6 | 23.16 | ok |
| exactextractr | 1,517.69 | 4.683 [4.548, 5.015] | 1,517.0 | 1,406.6 | — | ok |
| geohalo | 927.45 | 2.867 [2.802, 2.977] | 927.2 | 601.7 | 255.02 | ok |
| zonal-r | 10,515.73 | 32.014 [31.293, 34.200] | 10,514.0 | 1,680.1 | — | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 4 CPUs

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 166.74 | — | 533.6 | 144.8 | 23.25 | ok |
| exactextractr | 1,372.20 | 8.242 [7.972, 8.340] | 1,594.0 | 1,501.5 | — | ok |
| geohalo | 812.73 | 4.929 [4.784, 5.032] | 1,011.7 | 686.4 | 255.01 | ok |
| zonal-r | 10,465.23 | 62.283 [60.722, 63.623] | 10,553.0 | 1,717.5 | — | ok |

## Successive arrivals with R weighting grids · [zonal-arrivals-3071aa4](../data/recheck/public/changing/measured/zonal-arrivals-3071aa4)

AMD EPYC 7763 64-Core Processor · Four successive rasters · [driver](https://github.com/FlorentCf/skarve/commit/d9839d78e789e0b0a9140791ea3c0c6a35cd2a41)

[Workflow 52347610426](https://github.com/FlorentCf/skarve/actions/runs/52347610426) · [Measured build and worker](../data/recheck/public/changing/receipt.json)

All inputs start closed. Each repetition includes preparing any coverage operator. The four source files contain count, perimeter, surface and volume. Each uses its own valid mask. Bundle permits a single multi-source call. Arrivals requires an answer before opening the next raster. See [the observed arrival curves](../data/recheck/export/arrivals.csv).

### grid_admin · Four building layers, 416 reporting areas · 1 CPU

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 554.22 | — | 554.1 | 275.2 | 136.79 | 198.60 | ok |
| exactextractr | 1,808.94 | 3.258 [3.181, 3.791] | 1,809.0 | 562.1 | 457.44 | — | ok |
| geohalo | 819.84 | 1.477 [1.454, 1.494] | 819.8 | 631.6 | 585.38 | 254.81 | ok |
| zonal-r | 6,526.83 | 11.750 [11.387, 12.220] | 6,516.0 | 1,402.1 | 2,999.14 | — | ok |

### grid_admin · Four building layers, 416 reporting areas · 4 CPUs

Building indicators · Rwanda · 416 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 226.74 | — | 639.9 | 284.7 | 58.19 | 198.52 | ok |
| exactextractr | 1,835.80 | 8.104 [8.034, 9.259] | 1,905.0 | 579.3 | 466.62 | — | ok |
| geohalo | 760.92 | 3.336 [3.261, 3.421] | 1,131.6 | 639.8 | 562.33 | 254.84 | ok |
| zonal-r | 6,618.54 | 28.975 [27.655, 30.419] | 6,688.0 | 1,429.5 | 2,947.26 | — | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 1 CPU

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 677.55 | — | 677.4 | 270.2 | 166.40 | 198.61 | ok |
| exactextractr | 3,320.82 | 4.913 [4.799, 5.044] | 3,320.0 | 1,034.2 | 847.33 | — | ok |
| geohalo | 922.30 | 1.355 [1.348, 1.372] | 922.2 | 601.7 | 693.98 | 254.95 | ok |
| zonal-r | 12,328.60 | 18.217 [17.809, 18.657] | 12,324.0 | 1,329.9 | 8,606.03 | — | ok |

### grid_boxes · Four building layers, 4,096 rectangles · 4 CPUs

Building indicators · Rwanda · 4,096 zones · 4 bands · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Through 1st ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 237.53 | — | 770.2 | 281.8 | 59.89 | 198.47 | ok |
| exactextractr | 3,138.51 | 13.140 [12.510, 13.784] | 3,340.0 | 1,038.1 | 796.35 | — | ok |
| geohalo | 833.43 | 3.530 [3.414, 3.556] | 1,035.5 | 686.8 | 687.79 | 255.09 | ok |
| zonal-r | 12,461.72 | 52.531 [50.269, 53.635] | 12,567.0 | 1,364.4 | 8,628.27 | — | ok |

## Current planar terra and R burns · [more-r](../data/recheck/public/defaults/measured/more-r)

Intel(R) Xeon(R) 6975P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.89 | — | 4.395 [4.262, 4.862] | 10.2 | 29.8 | 14.88 | ok |
| skarve-skv (P) | 2.19 | 0.228 [0.206, 0.235] | — | 2.4 | 24.0 | 14.78 | ok |
| exact-feature | 12.77 | 1.291 [1.250, 1.318] | 5.875 [5.501, 6.167] | 12.8 | 97.6 | 84.20 | ok |
| exact-raster | 20.74 | 2.108 [1.983, 2.315] | 9.911 [9.059, 10.604] | 61.9 | 142.2 | 84.30 | ok |
| gdal-feature | 12.75 | 1.291 [1.267, 1.330] | 5.783 [5.585, 6.210] | 12.8 | 97.2 | 80.18 | ok |
| gdal-raster | 47.85 | 4.806 [4.729, 5.125] | 21.840 [20.666, 24.486] | 139.5 | 178.2 | 80.25 | ok |
| exactextractr | 24.89 | 2.532 [2.449, 2.695] | 11.541 [10.791, 12.096] | 25.0 | 587.8 | — | ok |
| terra-latest-grid | 21.20 | 2.140 [2.087, 2.358] | 9.974 [9.493, 10.242] | 21.0 | 238.3 | — | ok |
| terrio | 10.33 | 1.055 [1.042, 1.092] | 4.670 [4.611, 5.118] | 11.4 | 80.1 | 29.26 | ok |
| cogzilla | 14.22 | 1.403 [1.398, 1.503] | 6.526 [6.144, 6.823] | 14.4 | 252.3 | 205.40 | ok |
| controlledburn | 18.34 | 1.858 [1.827, 1.976] | 8.345 [7.897, 8.848] | 18.0 | 248.7 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 22 | none | -65.24 |
| skarve-skv | 166.64 | 8.50 | terrio | 21 | none | -57.03 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.43 | — | 6.903 [6.690, 7.062] | 38.7 | 40.6 | 14.80 | ok |
| skarve-skv (P) | 5.59 | 0.145 [0.142, 0.149] | — | 5.8 | 24.2 | 14.80 | ok |
| exact-feature | 26.84 | 0.698 [0.691, 0.725] | 4.855 [4.668, 4.911] | 52.6 | 127.9 | 84.28 | ok |
| exact-raster | 27.66 | 0.727 [0.703, 0.742] | 4.984 [4.697, 5.097] | 69.9 | 149.0 | 84.55 | ok |
| gdal-feature | 26.60 | 0.686 [0.670, 0.718] | 4.672 [4.594, 5.019] | 52.4 | 130.3 | 80.17 | ok |
| gdal-raster | 56.21 | 1.451 [1.428, 1.467] | 10.014 [9.672, 10.406] | 151.1 | 180.2 | 80.32 | ok |
| exactextractr | 44.05 | 1.146 [1.084, 1.196] | 7.703 [7.643, 8.260] | 70.0 | 626.2 | — | ok |
| terra-latest-grid | 110.58 | 2.870 [2.570, 2.929] | 19.673 [17.699, 20.488] | 111.0 | 263.4 | — | ok |
| terrio | 28.63 | 0.744 [0.627, 0.768] | 4.943 [4.354, 5.390] | 40.3 | 109.5 | 29.24 | ok |
| cogzilla | 44.62 | 1.156 [1.140, 1.188] | 7.986 [7.785, 8.200] | 70.6 | 345.0 | 205.50 | ok |
| controlledburn | 33.22 | 0.882 [0.787, 1.003] | 5.912 [5.557, 6.732] | 59.0 | 325.9 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 6 | 6 | 260.75 |
| skarve-skv | 166.64 | 8.50 | gdal-feature | 8 | 8 | 109.44 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.15 | — | 3.354 [3.330, 3.417] | 55.4 | 42.4 | 14.88 | ok |
| skarve-skv (P) | 16.36 | 0.298 [0.293, 0.300] | — | 17.3 | 27.7 | 14.88 | ok |
| exact-feature | 53.47 | 0.972 [0.960, 0.994] | 3.269 [3.240, 3.309] | 53.5 | 117.1 | 84.30 | ok |
| exact-raster | 34.07 | 0.617 [0.608, 0.651] | 2.075 [2.048, 2.175] | 75.8 | 143.6 | 84.32 | ok |
| gdal-feature | 52.68 | 0.954 [0.930, 0.968] | 3.203 [3.133, 3.254] | 52.7 | 117.2 | 80.36 | ok |
| gdal-raster | 61.07 | 1.103 [1.091, 1.163] | 3.728 [3.695, 3.909] | 152.3 | 179.2 | 80.34 | ok |
| exactextractr | 58.19 | 1.066 [1.035, 1.162] | 3.570 [3.485, 3.940] | 84.0 | 664.6 | — | ok |
| terra-latest-grid | 182.50 | 3.314 [3.130, 3.371] | 11.160 [10.611, 11.314] | 183.0 | 245.9 | — | ok |
| terrio | 40.91 | 0.741 [0.728, 0.817] | 2.485 [2.451, 2.750] | 64.6 | 117.5 | 29.23 | ok |
| cogzilla | 69.88 | 1.267 [1.257, 1.278] | 4.281 [4.237, 4.330] | 70.0 | 264.2 | 205.50 | ok |
| controlledburn | 47.80 | 0.858 [0.812, 0.922] | 2.919 [2.720, 3.142] | 73.0 | 326.4 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 5 | 5 | 337.67 |
| skarve-skv | 166.64 | 8.50 | exact-raster | 10 | 10 | 69.66 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.50 | — | 0.941 [0.834, 0.978] | 43.6 | 40.8 | 14.88 | ok |
| skarve-skv (P) | 25.32 | 1.062 [1.023, 1.199] | — | 52.9 | 41.3 | 14.79 | ok |
| exact-feature | 46.79 | 2.186 [2.045, 2.216] | 1.851 [1.823, 2.108] | 46.8 | 95.2 | 84.22 | ok |
| exact-raster | 41.12 | 1.908 [1.797, 1.933] | 1.624 [1.592, 1.838] | 41.1 | 97.9 | 84.04 | ok |
| gdal-feature | 27.20 | 1.266 [1.181, 1.284] | 1.074 [1.059, 1.223] | 27.2 | 93.5 | 80.26 | ok |
| gdal-raster | 27.69 | 1.287 [1.186, 1.306] | 1.100 [1.079, 1.242] | 27.7 | 96.5 | 80.32 | ok |
| exactextractr | 87.49 | 4.130 [3.788, 4.284] | 3.582 [3.433, 4.027] | 88.0 | 603.0 | — | ok |
| terra-latest-grid | 241.89 | 11.229 [10.488, 11.522] | 9.676 [9.351, 10.806] | 242.0 | 263.7 | — | ok |
| terrio | 35.92 | 1.669 [1.528, 1.713] | 1.532 [1.398, 1.623] | 124.4 | 90.5 | 29.26 | ok |
| cogzilla | 77.38 | 3.592 [3.359, 3.663] | 3.057 [3.010, 3.484] | 77.6 | 247.3 | 205.41 | ok |
| controlledburn | 29.14 | 1.351 [1.315, 1.376] | 1.151 [1.124, 1.338] | 29.0 | 259.7 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.49 | 0.12 | skarve | no finite | none | -32.70 |
| skarve-skv | 5.49 | 0.12 | gdal-feature | 3 | 2 | 34.03 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.08 | — | 1.504 [1.324, 1.611] | 95.3 | 73.6 | 14.88 | ok |
| skarve-skv (P) | 29.99 | 0.665 [0.621, 0.755] | — | 57.7 | 33.5 | 14.78 | ok |
| exact-feature | 106.88 | 2.363 [2.210, 2.679] | 3.560 [3.490, 3.644] | 107.0 | 131.4 | 84.36 | ok |
| exact-raster | 73.92 | 1.640 [1.538, 1.859] | 2.462 [2.450, 2.504] | 115.7 | 145.7 | 84.15 | ok |
| gdal-feature | 95.33 | 2.124 [1.963, 2.412] | 3.184 [3.150, 3.247] | 94.3 | 129.7 | 80.37 | ok |
| gdal-raster | 90.15 | 1.988 [1.877, 2.274] | 3.010 [2.973, 3.043] | 181.9 | 179.8 | 80.12 | ok |
| exactextractr | 141.49 | 3.179 [3.044, 3.611] | 4.827 [4.578, 5.290] | 183.0 | 951.5 | — | ok |
| terra-latest-grid | 2,858.44 | 63.847 [60.874, 72.252] | 96.169 [94.189, 106.613] | 2,858.0 | 252.1 | — | ok |
| terrio | 38.30 | 0.846 [0.795, 0.962] | 1.282 [1.252, 1.355] | 93.4 | 139.2 | 29.25 | ok |
| cogzilla | 187.52 | 4.159 [3.773, 4.728] | 6.241 [6.188, 6.316] | 187.7 | 272.8 | 205.34 | ok |
| controlledburn | 198.44 | 4.733 [4.217, 5.021] | 6.577 [6.453, 7.415] | 240.0 | 540.1 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 12 | 11 | 28.42 |
| skarve-skv | 166.64 | 8.50 | terrio | 21 | none | -53.35 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 63.81 | — | 1.851 [1.737, 1.930] | 149.0 | 82.5 | 14.89 | ok |
| skarve-skv (P) | 33.90 | 0.540 [0.518, 0.576] | — | 119.5 | 35.1 | 14.88 | ok |
| exact-feature | 280.24 | 4.447 [4.217, 4.562] | 8.241 [7.501, 8.410] | 274.4 | 141.2 | 84.37 | ok |
| exact-raster | 204.19 | 3.214 [3.076, 3.294] | 6.027 [5.514, 6.097] | 246.1 | 163.0 | 84.35 | ok |
| gdal-feature | 185.68 | 2.916 [2.786, 2.990] | 5.486 [4.940, 5.554] | 180.7 | 141.5 | 80.12 | ok |
| gdal-raster | 175.33 | 2.730 [2.640, 2.824] | 5.174 [4.710, 5.205] | 271.0 | 180.7 | 80.34 | ok |
| exactextractr | 403.96 | 6.422 [6.162, 6.601] | 11.785 [11.035, 12.169] | 400.0 | 663.1 | — | ok |
| terra-latest-grid | 22,133.63 | 346.067 [333.231, 355.868] | 651.846 [593.659, 658.756] | 22,131.0 | 252.4 | — | ok |
| terrio | 46.00 | 0.721 [0.693, 0.775] | 1.322 [1.260, 1.419] | 115.2 | 155.0 | 29.34 | ok |
| cogzilla | 430.31 | 6.816 [6.461, 6.912] | 12.702 [11.696, 12.796] | 430.5 | 283.4 | 205.18 | ok |
| controlledburn | 324.99 | 5.132 [4.880, 5.224] | 9.508 [8.448, 9.765] | 368.0 | 463.1 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 6 | 7 | 208.34 |
| skarve-skv | 166.64 | 8.50 | terrio | 14 | none | -13.25 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.52 | — | 1.074 [1.058, 1.085] | 117.4 | 58.6 | 14.80 | ok |
| skarve-skv (P) | 34.10 | 0.931 [0.921, 0.945] | — | 119.0 | 37.9 | 14.77 | ok |
| exact-feature | 237.20 | 6.468 [6.371, 6.555] | 6.900 [6.858, 7.024] | 238.8 | 141.0 | 84.13 | ok |
| exact-raster | 158.23 | 4.322 [4.301, 4.396] | 4.646 [4.597, 4.681] | 184.0 | 147.6 | 84.35 | ok |
| gdal-feature | 74.68 | 2.038 [1.975, 2.089] | 2.184 [2.144, 2.253] | 81.8 | 128.6 | 80.18 | ok |
| gdal-raster | 64.22 | 1.736 [1.716, 1.796] | 1.865 [1.823, 1.926] | 133.6 | 167.5 | 80.34 | ok |
| exactextractr | 506.31 | 13.795 [13.065, 14.299] | 14.889 [14.091, 15.182] | 534.0 | 930.2 | — | ok |
| terra-latest-grid | 5,013.48 | 137.047 [135.426, 137.959] | 146.911 [145.366, 147.685] | 5,013.0 | 247.9 | — | ok |
| terrio | 50.69 | 1.382 [1.343, 1.424] | 1.485 [1.433, 1.515] | 147.1 | 161.6 | 29.35 | ok |
| cogzilla | 473.89 | 13.025 [12.683, 13.063] | 13.884 [13.731, 14.025] | 474.1 | 298.7 | 205.50 | ok |
| controlledburn | 407.15 | 11.131 [8.058, 11.333] | 11.990 [8.656, 12.333] | 434.0 | 518.6 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 57.08 | 2.21 | skarve | 24 | none | -26.57 |
| skarve-skv | 57.08 | 2.21 | terrio | 4 | 4 | 155.05 |

## Current planar terra on five statistics · [more-r-five](../data/recheck/public/defaults/measured/more-r-five)

Intel(R) Xeon(R) 6975P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.51 | — | 0.971 [0.909, 1.017] | 4.1 | 24.4 | 14.88 | ok |
| skarve-skv (P) | 3.61 | 1.030 [0.984, 1.100] | — | 4.1 | 25.0 | 14.77 | ok |
| exact-feature | 6.34 | 1.836 [1.783, 1.856] | 1.718 [1.628, 1.843] | 7.8 | 92.4 | 84.12 | ok |
| exact-raster | 6.08 | 1.747 [1.655, 1.758] | 1.707 [1.572, 1.760] | 8.6 | 92.7 | 84.43 | ok |
| gdal-feature | 5.89 | 1.658 [1.596, 1.776] | 1.643 [1.510, 1.681] | 7.5 | 92.4 | 80.36 | ok |
| gdal-raster | 6.69 | 1.930 [1.840, 1.982] | 1.841 [1.783, 1.875] | 11.3 | 92.5 | 80.16 | ok |
| exactextractr | 20.87 | 6.114 [5.846, 6.442] | 5.857 [5.674, 6.627] | 22.0 | 589.9 | — | ok |
| terra-latest-grid | 24.74 | 7.104 [6.759, 7.856] | 6.954 [6.440, 7.829] | 24.0 | 255.8 | — | ok |
| terrio | 4.02 | 1.121 [1.046, 1.188] | 1.058 [0.987, 1.149] | 7.7 | 71.4 | 29.24 | ok |
| cogzilla | 9.30 | 2.643 [2.478, 2.752] | 2.519 [2.404, 2.677] | 10.0 | 244.7 | 205.34 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4.18 | 0.06 | skarve | no finite | none | -6.04 |
| skarve-skv | 4.18 | 0.06 | terrio | 11 | none | -1.04 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 15.08 | — | 1.305 [1.198, 1.393] | 45.2 | 36.0 | 14.75 | ok |
| skarve-skv (P) | 11.56 | 0.766 [0.718, 0.835] | — | 39.3 | 26.5 | 14.88 | ok |
| exact-feature | 66.31 | 4.373 [4.197, 4.486] | 5.777 [5.156, 5.863] | 151.8 | 117.8 | 84.29 | ok |
| exact-raster | 79.04 | 5.252 [5.000, 5.332] | 6.794 [6.301, 6.988] | 195.6 | 124.5 | 84.39 | ok |
| gdal-feature | 60.73 | 4.012 [3.894, 4.157] | 5.232 [4.807, 5.424] | 159.6 | 127.7 | 80.21 | ok |
| gdal-raster | 99.35 | 6.677 [6.372, 6.712] | 8.696 [7.787, 8.848] | 233.9 | 140.8 | 80.13 | ok |
| exactextractr | 421.66 | 22.875 [9.883, 28.366] | 29.371 [12.964, 38.240] | 499.0 | 751.5 | — | ok |
| terra-latest-grid | 625.41 | 41.613 [40.086, 43.469] | 53.764 [50.309, 55.641] | 626.0 | 404.2 | — | ok |
| terrio | 24.56 | 1.619 [1.546, 1.679] | 2.096 [1.903, 2.187] | 57.0 | 105.8 | 29.34 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 171.62 | 10.65 | skarve | 49 | none | -128.36 |
| skarve-skv | 171.62 | 10.65 | terrio | 14 | none | -9.68 |

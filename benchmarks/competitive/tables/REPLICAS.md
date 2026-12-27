# Later replication and additional public hosts

[Report](../COMPETITIVE_RESULTS.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/export/cells.csv) · [Paired records](../data/export/pairs.csv) · [Preprocessing](../data/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Later replication on a fresh public runner · [temporal](../data/rc/public/temporal/measured/temporal)

AMD EPYC 9V74 80-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/08608369ad04b1e4c4cd68514303367d83e7591e)

[Workflow 52093874659](https://github.com/FlorentCf/skarve/actions/runs/52093874659) · [Measured build and worker](../data/rc/public/temporal/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.43 | — | 9.865 [9.595, 10.143] | 22.7 | 158.2 | ok |
| skarve-skv (P) | 2.31 | 0.101 [0.099, 0.104] | — | 2.6 | 152.5 | ok |
| exact-feature | 12.05 | 0.536 [0.528, 0.546] | 5.285 [5.119, 5.398] | 12.1 | 97.4 | ok |
| exact-raster | 18.84 | 0.846 [0.818, 0.914] | 8.334 [8.025, 9.097] | 56.4 | 141.9 | ok |
| gdal-feature | 11.93 | 0.536 [0.514, 0.543] | 5.209 [5.135, 5.578] | 11.9 | 96.9 | ok |
| gdal-raster | 46.03 | 2.022 [1.979, 2.140] | 20.351 [19.264, 21.029] | 133.1 | 177.5 | ok |
| exactextractr | 25.05 | 1.113 [1.058, 1.175] | 11.043 [10.556, 11.274] | 25.0 | 587.1 | ok |
| terra | 80.36 | — | — | 81.0 | 245.1 | different definition · Ellipsoidal cell fraction · max scaled error 4.47e-09 |
| terrio | 9.77 | 0.440 [0.428, 0.458] | 4.247 [4.188, 4.482] | 11.7 | 79.8 | ok |
| cogzilla | 15.23 | 0.684 [0.666, 0.698] | 6.773 [6.565, 6.909] | 15.5 | 253.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 252.63 | 8.50 | skarve | 13 | 13 | 13.13 |
| skarve-skv | 252.63 | 8.50 | terrio | 34 | none | -150.78 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.60 | — | 10.227 [9.879, 10.532] | 22.5 | 164.6 | ok |
| skarve-skv (P) | 2.21 | 0.098 [0.095, 0.101] | — | 2.2 | 152.8 | ok |
| exact-feature | 12.11 | 0.540 [0.523, 0.556] | 5.479 [5.437, 5.667] | 12.1 | 97.2 | ok |
| exact-raster | 48.21 | 1.990 [1.657, 2.289] | 21.402 [16.995, 22.194] | 48.1 | 133.7 | ok |
| gdal-feature | 12.00 | 0.526 [0.519, 0.530] | 5.487 [5.185, 5.548] | 12.0 | 97.0 | ok |
| gdal-raster | 76.89 | 3.429 [3.230, 3.453] | 35.133 [32.969, 36.120] | 76.9 | 172.0 | ok |
| exactextractr | 25.00 | 1.074 [1.035, 1.162] | 10.979 [10.157, 11.865] | 25.0 | 587.1 | ok |
| terra | 80.84 | — | — | 81.0 | 244.9 | different definition · Ellipsoidal cell fraction · max scaled error 4.47e-09 |
| terrio | 9.29 | 0.407 [0.396, 0.438] | 4.194 [3.997, 4.409] | 9.3 | 79.6 | ok |
| cogzilla | 15.24 | 0.671 [0.641, 0.684] | 6.848 [6.584, 7.025] | 15.2 | 250.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 416.24 | 8.50 | skarve | 21 | none | -147.19 |
| skarve-skv | 416.24 | 8.50 | terrio | 59 | none | -320.78 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 76.56 | — | 14.873 [14.640, 15.150] | 77.0 | 169.0 | ok |
| skarve-skv (P) | 5.17 | 0.067 [0.066, 0.068] | — | 5.5 | 152.7 | ok |
| exact-feature | 24.24 | 0.319 [0.309, 0.328] | 4.696 [4.590, 4.873] | 48.3 | 127.8 | ok |
| exact-raster | 25.18 | 0.334 [0.323, 0.338] | 4.940 [4.672, 5.025] | 62.8 | 151.2 | ok |
| gdal-feature | 23.89 | 0.311 [0.307, 0.326] | 4.603 [4.561, 4.787] | 47.4 | 130.2 | ok |
| gdal-raster | 55.11 | 0.724 [0.713, 0.739] | 10.741 [10.506, 11.109] | 149.2 | 180.1 | ok |
| exactextractr | 41.24 | 0.521 [0.500, 0.576] | 7.933 [7.393, 8.664] | 66.0 | 622.0 | ok |
| terra | 7,701.86 | — | — | 7,699.0 | 1,211.7 | different definition · Ellipsoidal cell fraction · max scaled error 5.08e-11 |
| terrio | 27.35 | 0.353 [0.330, 0.377] | 5.218 [4.955, 5.595] | 38.0 | 114.4 | ok |
| cogzilla | 45.34 | 0.585 [0.572, 0.600] | 8.666 [8.325, 9.173] | 74.3 | 344.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 252.63 | 8.50 | skarve | 4 | 4 | 680.73 |
| skarve-skv | 252.63 | 8.50 | gdal-feature | 14 | none | -2.18 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 76.07 | — | 14.818 [14.381, 15.443] | 75.8 | 169.2 | ok |
| skarve-skv (P) | 5.15 | 0.067 [0.065, 0.070] | — | 5.1 | 154.0 | ok |
| exact-feature | 42.12 | 0.554 [0.545, 0.563] | 8.194 [8.058, 8.348] | 42.1 | 109.0 | ok |
| exact-raster | 54.50 | 0.724 [0.593, 0.755] | 10.607 [9.226, 11.244] | 54.5 | 139.3 | ok |
| gdal-feature | 43.37 | 0.567 [0.553, 0.601] | 8.434 [8.169, 8.831] | 43.3 | 114.4 | ok |
| gdal-raster | 85.09 | 1.127 [1.101, 1.147] | 16.621 [16.104, 17.142] | 85.1 | 171.6 | ok |
| exactextractr | 54.68 | 0.720 [0.664, 0.778] | 10.505 [9.845, 12.324] | 53.0 | 608.5 | ok |
| terra | 7,722.93 | — | — | 7,720.0 | 1,211.8 | different definition · Ellipsoidal cell fraction · max scaled error 5.08e-11 |
| terrio | 33.84 | 0.448 [0.431, 0.463] | 6.660 [6.364, 6.908] | 33.8 | 98.5 | ok |
| cogzilla | 59.73 | 0.781 [0.746, 0.804] | 11.740 [10.934, 11.939] | 59.5 | 305.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 416.24 | 8.50 | skarve | 6 | 7 | 504.92 |
| skarve-skv | 416.24 | 8.50 | terrio | 15 | none | -39.94 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 80.78 | — | 6.412 [6.282, 6.590] | 81.2 | 170.4 | ok |
| skarve-skv (P) | 12.60 | 0.156 [0.152, 0.159] | — | 13.7 | 155.9 | ok |
| exact-feature | 50.80 | 0.626 [0.618, 0.643] | 4.047 [3.954, 4.227] | 50.9 | 116.6 | ok |
| exact-raster | 33.31 | 0.413 [0.406, 0.469] | 2.677 [2.625, 2.858] | 70.6 | 143.3 | ok |
| gdal-feature | 44.96 | 0.553 [0.550, 0.580] | 3.637 [3.506, 3.744] | 45.0 | 120.3 | ok |
| gdal-raster | 58.01 | 0.716 [0.706, 0.745] | 4.671 [4.589, 4.752] | 145.6 | 178.5 | ok |
| exactextractr | 54.88 | 0.678 [0.661, 0.744] | 4.355 [4.246, 4.887] | 78.0 | 656.7 | ok |
| terra | 2,475.96 | — | — | 2,475.0 | 272.3 | different definition · Ellipsoidal cell fraction · max scaled error 5.41e-09 |
| terrio | 42.93 | 0.540 [0.520, 0.558] | 3.466 [3.360, 3.555] | 68.1 | 115.6 | ok |
| cogzilla | 83.75 | 1.041 [1.019, 1.054] | 6.689 [6.482, 6.891] | 84.1 | 264.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 252.63 | 8.50 | skarve | 4 | 4 | 633.50 |
| skarve-skv | 252.63 | 8.50 | exact-raster | 13 | 12 | 31.36 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 81.01 | — | 6.161 [6.039, 6.317] | 81.0 | 171.1 | ok |
| skarve-skv (P) | 13.11 | 0.162 [0.158, 0.166] | — | 12.9 | 156.0 | ok |
| exact-feature | 52.08 | 0.637 [0.630, 0.659] | 3.935 [3.871, 4.100] | 52.0 | 106.6 | ok |
| exact-raster | 53.18 | 0.662 [0.642, 0.698] | 4.089 [3.955, 4.306] | 53.2 | 138.7 | ok |
| gdal-feature | 48.22 | 0.596 [0.575, 0.610] | 3.672 [3.476, 3.842] | 48.2 | 107.2 | ok |
| gdal-raster | 89.50 | 1.105 [1.003, 1.173] | 6.793 [6.448, 7.066] | 89.5 | 171.7 | ok |
| exactextractr | 72.53 | 0.903 [0.812, 1.048] | 5.504 [4.999, 6.190] | 72.0 | 645.4 | ok |
| terra | 2,494.36 | — | — | 2,494.0 | 272.3 | different definition · Ellipsoidal cell fraction · max scaled error 5.41e-09 |
| terrio | 58.06 | 0.728 [0.673, 0.751] | 4.471 [4.343, 4.554] | 58.0 | 96.1 | ok |
| cogzilla | 84.49 | 1.047 [0.993, 1.076] | 6.448 [6.206, 6.652] | 84.5 | 265.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 416.24 | 8.50 | skarve | 7 | 7 | 465.95 |
| skarve-skv | 416.24 | 8.50 | gdal-feature | 12 | 12 | 37.95 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.93 | — | 1.025 [0.960, 1.049] | 54.0 | 161.9 | ok |
| skarve-skv (P) | 24.21 | 0.976 [0.953, 1.041] | — | 52.2 | 162.8 | ok |
| exact-feature | 55.64 | 2.252 [2.033, 2.283] | 2.296 [2.091, 2.343] | 55.6 | 94.8 | ok |
| exact-raster | 45.26 | 1.845 [1.660, 1.857] | 1.874 [1.629, 1.922] | 45.3 | 97.7 | ok |
| gdal-feature | 30.37 | 1.214 [1.115, 1.260] | 1.259 [1.098, 1.286] | 30.4 | 93.2 | ok |
| gdal-raster | 30.25 | 1.223 [1.119, 1.278] | 1.264 [1.089, 1.281] | 30.3 | 96.2 | ok |
| exactextractr | 98.16 | 3.994 [3.588, 4.250] | 4.125 [3.879, 4.262] | 98.0 | 607.4 | ok |
| terra | 1,683.60 | — | — | 1,683.0 | 254.7 | different definition · Ellipsoidal cell fraction · max scaled error 1.36e-07 |
| terrio | 37.22 | 1.487 [1.339, 1.557] | 1.533 [1.354, 1.591] | 132.0 | 90.0 | ok |
| cogzilla | 95.85 | 3.878 [3.490, 3.944] | 3.958 [3.566, 4.057] | 96.1 | 246.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.04 | 0.12 | skarve | 10 | none | -2.19 |
| skarve-skv | 7.04 | 0.12 | gdal-raster | 2 | 2 | 63.91 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.06 | — | 0.964 [0.941, 0.984] | 45.0 | 157.7 | ok |
| skarve-skv (P) | 47.04 | 1.038 [1.016, 1.062] | — | 47.0 | 158.7 | ok |
| exact-feature | 57.12 | 1.264 [1.251, 1.274] | 1.212 [1.193, 1.244] | 57.1 | 95.0 | ok |
| exact-raster | 46.57 | 1.029 [1.016, 1.041] | 0.986 [0.972, 1.019] | 46.5 | 97.8 | ok |
| gdal-feature | 31.27 | 0.690 [0.681, 0.704] | 0.669 [0.653, 0.682] | 31.2 | 93.2 | ok |
| gdal-raster | 31.29 | 0.690 [0.674, 0.710] | 0.666 [0.650, 0.670] | 31.2 | 96.0 | ok |
| exactextractr | 99.85 | 2.204 [2.159, 2.322] | 2.124 [2.039, 2.279] | 100.0 | 607.7 | ok |
| terra | 1,704.62 | — | — | 1,705.0 | 254.9 | different definition · Ellipsoidal cell fraction · max scaled error 1.36e-07 |
| terrio | 89.28 | 1.984 [1.933, 2.019] | 1.905 [1.860, 1.934] | 89.3 | 85.3 | ok |
| cogzilla | 98.86 | 2.179 [2.139, 2.236] | 2.083 [2.069, 2.130] | 98.8 | 248.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.19 | 0.12 | skarve | no finite | none | -30.82 |
| skarve-skv | 7.19 | 0.12 | gdal-feature | no finite | none | -212.59 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.36 | — | 1.006 [0.961, 1.089] | 4.2 | 153.1 | ok |
| skarve-skv (P) | 3.40 | 0.994 [0.919, 1.040] | — | 4.2 | 153.5 | ok |
| exact-feature | 7.15 | 2.091 [1.964, 2.200] | 2.092 [1.989, 2.178] | 8.8 | 92.1 | ok |
| exact-raster | 6.81 | 2.006 [1.939, 2.091] | 1.937 [1.927, 2.086] | 9.7 | 92.1 | ok |
| gdal-feature | 6.74 | 2.016 [1.873, 2.077] | 1.978 [1.906, 2.081] | 8.7 | 92.0 | ok |
| gdal-raster | 7.43 | 2.186 [2.051, 2.312] | 2.175 [2.119, 2.290] | 12.8 | 92.3 | ok |
| exactextractr | 23.22 | 6.831 [6.305, 7.815] | 6.849 [6.437, 8.446] | 25.0 | 588.9 | ok |
| terra | 668.48 | — | — | 668.0 | 266.6 | different definition · Ellipsoidal cell fraction · max scaled error 1.24e-07 |
| terrio | 4.18 | 1.212 [1.181, 1.378] | 1.228 [1.194, 1.349] | 8.8 | 71.1 | ok |
| cogzilla | 11.14 | 3.288 [3.118, 3.409] | 3.315 [3.181, 3.375] | 12.1 | 244.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.81 | 0.06 | skarve | no finite | none | -4.94 |
| skarve-skv | 5.81 | 0.06 | terrio | 8 | 8 | 6.05 |

### coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.45 | — | 1.038 [0.997, 1.126] | 3.4 | 153.0 | ok |
| skarve-skv (P) | 3.37 | 0.964 [0.888, 1.003] | — | 3.3 | 153.2 | ok |
| exact-feature | 6.27 | 1.814 [1.712, 1.848] | 1.852 [1.737, 2.011] | 6.2 | 91.5 | ok |
| exact-raster | 6.01 | 1.718 [1.662, 1.842] | 1.827 [1.681, 1.918] | 6.0 | 91.8 | ok |
| gdal-feature | 5.54 | 1.570 [1.522, 1.650] | 1.625 [1.567, 1.730] | 5.5 | 91.4 | ok |
| gdal-raster | 5.82 | 1.656 [1.580, 1.708] | 1.729 [1.664, 1.785] | 5.8 | 91.9 | ok |
| exactextractr | 21.55 | 6.175 [5.943, 7.512] | 6.589 [6.244, 7.851] | 21.0 | 587.5 | ok |
| terra | 666.53 | — | — | 667.0 | 266.8 | different definition · Ellipsoidal cell fraction · max scaled error 1.24e-07 |
| terrio | 4.38 | 1.252 [1.202, 1.289] | 1.311 [1.196, 1.363] | 4.3 | 69.1 | ok |
| cogzilla | 11.11 | 3.228 [3.154, 3.275] | 3.350 [3.153, 3.545] | 11.1 | 243.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.39 | 0.06 | skarve | 68 | none | -3.38 |
| skarve-skv | 5.39 | 0.06 | terrio | 6 | 7 | 7.78 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 32.50 | — | 1.497 [1.423, 1.535] | 105.9 | 189.4 | ok |
| skarve-skv (P) | 21.61 | 0.668 [0.651, 0.703] | — | 66.9 | 166.0 | ok |
| exact-feature | 282.54 | 8.725 [8.429, 9.084] | 13.297 [12.424, 13.596] | 288.8 | 137.4 | ok |
| exact-raster | 193.18 | 5.963 [5.731, 6.239] | 8.966 [8.382, 9.288] | 215.4 | 147.2 | ok |
| gdal-feature | 82.37 | 2.501 [2.402, 2.679] | 3.778 [3.612, 3.909] | 91.1 | 124.0 | ok |
| gdal-raster | 70.90 | 2.184 [2.106, 2.278] | 3.299 [3.123, 3.437] | 144.4 | 167.2 | ok |
| exactextractr | 627.24 | 19.253 [17.191, 20.167] | 28.154 [26.223, 29.314] | 655.0 | 930.0 | ok |
| terra | 46,503.45 | — | — | 46,498.0 | 245.8 | different definition · Ellipsoidal cell fraction · max scaled error 1e-07 |
| terrio | 54.18 | 1.682 [1.608, 1.784] | 2.548 [2.376, 2.717] | 168.8 | 163.0 | ok |
| cogzilla | 613.29 | 18.808 [18.105, 19.830] | 28.784 [26.893, 29.349] | 613.6 | 297.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 75.32 | 2.21 | skarve | 7 | 8 | 58.14 |
| skarve-skv | 75.32 | 2.21 | terrio | 3 | 3 | 346.98 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 75.29 | — | 1.391 [1.367, 1.404] | 75.2 | 174.0 | ok |
| skarve-skv (P) | 54.82 | 0.719 [0.712, 0.732] | — | 54.7 | 161.2 | ok |
| exact-feature | 311.08 | 4.108 [3.926, 4.189] | 5.655 [5.515, 5.905] | 311.0 | 121.9 | ok |
| exact-raster | 259.86 | 3.447 [3.358, 3.470] | 4.771 [4.655, 4.860] | 259.7 | 146.9 | ok |
| gdal-feature | 64.82 | 0.848 [0.836, 0.866] | 1.181 [1.150, 1.225] | 64.8 | 118.8 | ok |
| gdal-raster | 134.02 | 1.784 [1.680, 1.846] | 2.437 [2.390, 2.586] | 134.0 | 186.7 | ok |
| exactextractr | 926.85 | 12.310 [11.066, 14.186] | 17.127 [15.343, 19.922] | 927.0 | 900.0 | ok |
| terra | 59,111.73 | — | — | 59,103.0 | 246.2 | different definition · Ellipsoidal cell fraction · max scaled error 1e-07 |
| terrio | 148.26 | 1.953 [1.868, 1.990] | 2.691 [2.607, 2.802] | 148.1 | 141.5 | ok |
| cogzilla | 772.83 | 10.170 [9.928, 10.359] | 14.225 [13.850, 14.312] | 772.6 | 296.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 132.81 | 2.21 | skarve | 7 | 7 | 145.22 |
| skarve-skv | 132.81 | 2.21 | gdal-feature | 14 | 13 | 4.00 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.89 | — | 2.383 [2.264, 2.447] | 238.6 | 199.5 | ok |
| skarve-skv (P) | 35.97 | 0.420 [0.409, 0.442] | — | 57.2 | 160.8 | ok |
| exact-feature | 145.49 | 1.745 [1.580, 1.802] | 4.079 [3.926, 4.174] | 145.9 | 138.4 | ok |
| exact-raster | 99.83 | 1.194 [1.135, 1.231] | 2.780 [2.706, 2.822] | 148.2 | 143.9 | ok |
| gdal-feature | 123.24 | 1.437 [1.403, 1.509] | 3.383 [3.350, 3.547] | 123.8 | 127.3 | ok |
| gdal-raster | 117.08 | 1.350 [1.317, 1.444] | 3.246 [3.175, 3.304] | 225.2 | 179.8 | ok |
| exactextractr | 206.46 | 2.448 [2.239, 2.636] | 5.782 [5.469, 6.285] | 253.0 | 950.5 | ok |
| terra | 23,828.58 | — | — | 23,825.0 | 258.8 | different definition · Ellipsoidal cell fraction · max scaled error 1.66e-08 |
| terrio | 49.57 | 0.586 [0.538, 0.645] | 1.371 [1.356, 1.546] | 126.1 | 141.1 | ok |
| cogzilla | 276.60 | 3.276 [3.094, 3.362] | 7.683 [7.502, 7.737] | 276.9 | 274.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 252.63 | 8.50 | skarve | 6 | 6 | 395.10 |
| skarve-skv | 252.63 | 8.50 | terrio | 19 | none | -60.66 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 132.37 | — | 2.718 [2.682, 2.762] | 132.3 | 177.5 | ok |
| skarve-skv (P) | 48.91 | 0.368 [0.362, 0.373] | — | 48.9 | 156.1 | ok |
| exact-feature | 146.87 | 1.113 [1.086, 1.156] | 3.039 [3.003, 3.107] | 146.9 | 119.4 | ok |
| exact-raster | 121.13 | 0.916 [0.892, 0.933] | 2.501 [2.437, 2.588] | 121.1 | 138.6 | ok |
| gdal-feature | 124.25 | 0.942 [0.903, 0.956] | 2.569 [2.422, 2.620] | 124.2 | 119.3 | ok |
| gdal-raster | 155.70 | 1.168 [1.144, 1.192] | 3.179 [3.138, 3.247] | 155.6 | 171.8 | ok |
| exactextractr | 232.81 | 1.754 [1.672, 1.888] | 4.745 [4.578, 5.205] | 231.0 | 934.0 | ok |
| terra | 23,895.17 | — | — | 23,889.0 | 258.9 | different definition · Ellipsoidal cell fraction · max scaled error 1.66e-08 |
| terrio | 90.12 | 0.684 [0.666, 0.707] | 1.871 [1.809, 1.911] | 90.0 | 127.4 | ok |
| cogzilla | 273.35 | 2.062 [2.030, 2.089] | 5.615 [5.492, 5.667] | 271.0 | 274.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 416.24 | 8.50 | skarve | 5 | 5 | 681.06 |
| skarve-skv | 416.24 | 8.50 | terrio | 11 | 10 | 132.81 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 160.12 | — | 5.871 [5.508, 6.116] | 571.8 | 217.5 | ok |
| skarve-skv (P) | 26.83 | 0.170 [0.164, 0.182] | — | 88.9 | 164.1 | ok |
| exact-feature | 384.20 | 2.386 [2.333, 2.438] | 13.990 [12.988, 14.416] | 386.4 | 138.7 | ok |
| exact-raster | 293.41 | 1.817 [1.742, 1.869] | 10.861 [9.921, 11.165] | 343.5 | 162.8 | ok |
| gdal-feature | 235.48 | 1.437 [1.416, 1.532] | 8.748 [7.880, 9.074] | 239.1 | 139.8 | ok |
| gdal-raster | 236.30 | 1.490 [1.421, 1.514] | 8.801 [7.926, 9.069] | 354.2 | 180.3 | ok |
| exactextractr | 717.06 | 4.375 [4.185, 4.557] | 24.626 [23.790, 28.149] | 719.0 | 650.9 | ok |
| terra | 48,833.60 | — | — | 48,822.0 | 251.9 | different definition · Ellipsoidal cell fraction · max scaled error 7.86e-07 |
| terrio | 55.63 | 0.343 [0.332, 0.370] | 2.064 [1.830, 2.209] | 150.8 | 152.9 | ok |
| cogzilla | 630.59 | 3.910 [3.755, 4.070] | 23.427 [21.149, 23.899] | 631.0 | 283.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 252.63 | 8.50 | skarve | 2 | 2 | 1,484.76 |
| skarve-skv | 252.63 | 8.50 | terrio | 9 | 9 | 123.16 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 141.81 | — | 2.131 [2.068, 2.214] | 141.7 | 188.6 | ok |
| skarve-skv (P) | 66.33 | 0.469 [0.452, 0.484] | — | 66.2 | 157.7 | ok |
| exact-feature | 378.38 | 2.695 [2.587, 2.752] | 5.710 [5.620, 5.843] | 378.3 | 122.1 | ok |
| exact-raster | 314.77 | 2.249 [2.192, 2.290] | 4.791 [4.646, 4.901] | 314.4 | 139.0 | ok |
| gdal-feature | 230.52 | 1.627 [1.598, 1.666] | 3.452 [3.434, 3.549] | 230.4 | 119.7 | ok |
| gdal-raster | 268.66 | 1.918 [1.854, 1.961] | 4.082 [4.009, 4.130] | 268.6 | 172.6 | ok |
| exactextractr | 667.48 | 4.683 [4.394, 5.110] | 10.122 [9.281, 11.060] | 667.0 | 635.2 | ok |
| terra | 49,687.64 | — | — | 49,648.0 | 252.0 | different definition · Ellipsoidal cell fraction · max scaled error 7.86e-07 |
| terrio | 114.04 | 0.827 [0.791, 0.842] | 1.743 [1.706, 1.821] | 113.9 | 144.9 | ok |
| cogzilla | 649.16 | 4.628 [4.486, 4.722] | 9.892 [9.588, 9.930] | 649.0 | 284.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 416.24 | 8.50 | skarve | 6 | 6 | 546.62 |
| skarve-skv | 416.24 | 8.50 | terrio | 9 | 9 | 227.73 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 16.87 | — | 1.428 [1.289, 1.493] | 50.1 | 164.7 | ok |
| skarve-skv (P) | 12.28 | 0.700 [0.670, 0.776] | — | 35.0 | 154.9 | ok |
| exact-feature | 71.81 | 4.240 [4.193, 4.435] | 5.846 [5.500, 6.581] | 168.7 | 117.3 | ok |
| exact-raster | 88.82 | 5.265 [5.011, 5.713] | 7.391 [6.409, 8.431] | 222.1 | 124.6 | ok |
| gdal-feature | 60.77 | 3.609 [3.542, 3.889] | 5.178 [4.705, 5.551] | 167.9 | 127.8 | ok |
| gdal-raster | 102.59 | 6.189 [5.655, 6.516] | 8.429 [7.896, 9.589] | 250.6 | 139.0 | ok |
| exactextractr | 471.49 | 26.675 [8.965, 29.633] | 33.790 [11.792, 40.693] | 558.0 | 749.6 | ok |
| terra | 19,333.79 | — | — | 19,320.0 | 1,729.2 | different definition · Ellipsoidal cell fraction · max scaled error 8.04e-12 |
| terrio | 27.89 | 1.695 [1.613, 1.781] | 2.374 [2.197, 2.582] | 67.6 | 104.3 | ok |
| cogzilla | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 232.82 | 10.65 | skarve | 51 | none | -172.20 |
| skarve-skv | 232.82 | 10.65 | terrio | 15 | none | -21.39 |

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 42.07 | — | 1.228 [1.086, 1.336] | 42.0 | 161.4 | ok |
| skarve-skv (P) | 34.39 | 0.814 [0.749, 0.920] | — | 34.3 | 153.9 | ok |
| exact-feature | 59.61 | 1.431 [1.391, 1.444] | 1.751 [1.554, 1.822] | 59.6 | 120.4 | ok |
| exact-raster | 71.84 | 1.719 [1.667, 1.744] | 2.069 [1.858, 2.227] | 71.8 | 125.0 | ok |
| gdal-feature | 56.20 | 1.338 [1.323, 1.368] | 1.634 [1.451, 1.701] | 56.2 | 115.5 | ok |
| gdal-raster | 88.64 | 2.104 [2.086, 2.134] | 2.578 [2.287, 2.850] | 88.6 | 135.8 | ok |
| exactextractr | 474.14 | 11.511 [3.315, 11.681] | 12.282 [4.181, 14.348] | 473.0 | 737.8 | ok |
| terra | 19,303.74 | — | — | 19,301.0 | 1,729.1 | different definition · Ellipsoidal cell fraction · max scaled error 8.04e-12 |
| terrio | 50.17 | 1.206 [1.100, 1.239] | 1.433 [1.251, 1.541] | 50.0 | 100.1 | ok |
| cogzilla | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 436.43 | 10.65 | skarve | 57 | none | -346.13 |
| skarve-skv | 436.43 | 10.65 | terrio | 28 | none | -249.34 |

## Full public replication · [gha-52049175449-160935885399](https://github.com/FlorentCf/skarve/actions/runs/52049175449/job/160935885399)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • AMD EPYC 9V74 80-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/99ab603553143c52291b9af87e727e004c3b9dc4)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.91 | — | 10.199 [10.012, 10.328] | 22.2 | 158.3 | ok |
| skarve-skv (P) | 2.15 | 0.098 [0.097, 0.100] | — | 2.5 | 152.3 | ok |
| exact-feature | 11.44 | 0.523 [0.519, 0.529] | 5.316 [5.226, 5.414] | 11.5 | 97.6 | ok |
| exact-raster | 18.05 | 0.835 [0.805, 0.870] | 8.469 [8.190, 9.094] | 54.2 | 141.8 | ok |
| gdal-feature | 11.50 | 0.526 [0.520, 0.531] | 5.366 [5.255, 5.435] | 11.5 | 96.9 | ok |
| gdal-raster | 42.95 | 1.975 [1.909, 2.102] | 19.968 [19.526, 22.103] | 126.9 | 177.7 | ok |
| exactextractr | 24.18 | 1.081 [1.066, 1.157] | 10.971 [10.871, 11.739] | 25.0 | 587.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 9.38 | 0.430 [0.425, 0.433] | 4.390 [4.296, 4.467] | 11.4 | 79.9 | ok |
| cogzilla | 14.75 | 0.673 [0.667, 0.680] | 6.880 [6.714, 6.922] | 15.0 | 252.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 252.33 | 8.50 | skarve | 13 | 13 | 6.85 |
| skarve-skv | 252.33 | 8.50 | terrio | 35 | none | -154.13 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.99 | — | 10.288 [10.134, 10.716] | 21.9 | 164.5 | ok |
| skarve-skv (P) | 2.11 | 0.097 [0.093, 0.099] | — | 2.1 | 152.8 | ok |
| exact-feature | 11.49 | 0.525 [0.515, 0.529] | 5.435 [5.202, 5.738] | 11.5 | 97.6 | ok |
| exact-raster | 46.79 | 1.943 [1.688, 2.188] | 19.398 [17.112, 23.752] | 46.7 | 133.7 | ok |
| gdal-feature | 11.72 | 0.537 [0.530, 0.543] | 5.512 [5.468, 5.723] | 11.7 | 96.8 | ok |
| gdal-raster | 74.20 | 3.360 [3.230, 3.453] | 34.857 [33.324, 35.950] | 74.2 | 171.9 | ok |
| exactextractr | 24.50 | 1.080 [1.044, 1.247] | 11.056 [10.686, 12.083] | 23.0 | 587.1 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 8.84 | 0.404 [0.399, 0.409] | 4.204 [4.084, 4.410] | 8.8 | 79.6 | ok |
| cogzilla | 14.68 | 0.671 [0.611, 0.675] | 6.954 [6.446, 7.075] | 14.7 | 252.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 379.52 | 8.50 | skarve | 20 | none | -117.62 |
| skarve-skv | 379.52 | 8.50 | terrio | 57 | none | -286.56 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.71 | — | 15.119 [14.652, 15.493] | 75.1 | 169.0 | ok |
| skarve-skv (P) | 4.93 | 0.066 [0.065, 0.068] | — | 5.3 | 152.6 | ok |
| exact-feature | 23.56 | 0.317 [0.311, 0.320] | 4.800 [4.638, 4.860] | 45.9 | 129.6 | ok |
| exact-raster | 24.51 | 0.329 [0.320, 0.335] | 4.967 [4.880, 5.079] | 60.6 | 151.3 | ok |
| gdal-feature | 22.93 | 0.307 [0.296, 0.314] | 4.612 [4.532, 4.692] | 45.5 | 130.1 | ok |
| gdal-raster | 52.68 | 0.707 [0.688, 0.727] | 10.651 [10.312, 11.037] | 142.7 | 180.1 | ok |
| exactextractr | 38.45 | 0.510 [0.486, 0.582] | 7.862 [7.474, 8.801] | 62.0 | 621.8 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 25.68 | 0.341 [0.319, 0.362] | 5.235 [4.921, 5.484] | 35.9 | 112.9 | ok |
| cogzilla | 43.22 | 0.580 [0.573, 0.601] | 8.807 [8.633, 9.225] | 70.9 | 346.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 252.33 | 8.50 | skarve | 4 | 4 | 658.89 |
| skarve-skv | 252.33 | 8.50 | gdal-feature | 15 | none | -13.68 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.67 | — | 14.745 [14.406, 14.966] | 72.6 | 169.3 | ok |
| skarve-skv (P) | 4.92 | 0.068 [0.067, 0.069] | — | 4.9 | 153.9 | ok |
| exact-feature | 40.91 | 0.563 [0.554, 0.572] | 8.320 [8.148, 8.646] | 40.8 | 111.4 | ok |
| exact-raster | 54.21 | 0.740 [0.731, 0.753] | 10.942 [10.489, 11.481] | 54.1 | 136.4 | ok |
| gdal-feature | 41.26 | 0.567 [0.555, 0.574] | 8.372 [8.160, 8.699] | 41.2 | 114.4 | ok |
| gdal-raster | 83.17 | 1.135 [1.119, 1.152] | 16.605 [16.227, 17.236] | 83.1 | 171.8 | ok |
| exactextractr | 53.42 | 0.737 [0.691, 0.796] | 10.618 [10.184, 12.269] | 53.0 | 609.2 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 33.78 | 0.465 [0.439, 0.477] | 6.928 [6.358, 7.072] | 33.6 | 97.5 | ok |
| cogzilla | 57.70 | 0.791 [0.763, 0.811] | 11.701 [11.289, 12.652] | 57.4 | 310.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 379.52 | 8.50 | skarve | 6 | 6 | 520.14 |
| skarve-skv | 379.52 | 8.50 | terrio | 14 | none | -6.13 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 78.24 | — | 6.412 [6.328, 6.633] | 78.6 | 170.9 | ok |
| skarve-skv (P) | 12.19 | 0.156 [0.151, 0.158] | — | 13.4 | 155.7 | ok |
| exact-feature | 49.10 | 0.630 [0.611, 0.662] | 4.049 [3.899, 4.225] | 49.2 | 116.7 | ok |
| exact-raster | 32.09 | 0.407 [0.402, 0.431] | 2.628 [2.589, 2.743] | 69.1 | 143.0 | ok |
| gdal-feature | 48.96 | 0.622 [0.555, 0.632] | 3.997 [3.770, 4.127] | 49.0 | 117.2 | ok |
| gdal-raster | 56.44 | 0.713 [0.695, 0.741] | 4.629 [4.470, 4.850] | 140.1 | 178.7 | ok |
| exactextractr | 53.43 | 0.675 [0.662, 0.800] | 4.394 [4.256, 5.070] | 76.0 | 659.6 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 43.12 | 0.551 [0.504, 0.581] | 3.524 [3.401, 3.697] | 67.3 | 116.8 | ok |
| cogzilla | 80.81 | 1.035 [1.027, 1.041] | 6.612 [6.558, 6.779] | 81.1 | 264.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 252.33 | 8.50 | skarve | 4 | 4 | 636.13 |
| skarve-skv | 252.33 | 8.50 | exact-raster | 13 | 13 | 11.42 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 76.99 | — | 6.110 [6.049, 6.211] | 77.0 | 170.9 | ok |
| skarve-skv (P) | 12.64 | 0.164 [0.161, 0.165] | — | 12.5 | 155.0 | ok |
| exact-feature | 49.94 | 0.647 [0.639, 0.655] | 3.961 [3.757, 4.090] | 49.6 | 106.8 | ok |
| exact-raster | 62.46 | 0.812 [0.656, 0.822] | 4.916 [4.222, 5.051] | 62.4 | 135.6 | ok |
| gdal-feature | 47.33 | 0.612 [0.602, 0.622] | 3.754 [3.476, 3.861] | 47.3 | 107.2 | ok |
| gdal-raster | 85.63 | 1.115 [1.078, 1.133] | 6.773 [6.262, 7.018] | 85.6 | 171.6 | ok |
| exactextractr | 70.50 | 0.913 [0.856, 1.030] | 5.480 [5.136, 6.329] | 70.0 | 645.2 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 55.92 | 0.728 [0.706, 0.735] | 4.418 [4.271, 4.527] | 55.9 | 96.0 | ok |
| cogzilla | 81.78 | 1.061 [1.043, 1.067] | 6.456 [6.374, 6.594] | 81.8 | 265.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 379.52 | 8.50 | skarve | 6 | 6 | 459.98 |
| skarve-skv | 379.52 | 8.50 | gdal-feature | 11 | 11 | 73.72 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.68 | — | 0.902 [0.866, 1.022] | 54.0 | 162.3 | ok |
| skarve-skv (P) | 27.35 | 1.108 [0.979, 1.154] | — | 58.2 | 162.7 | ok |
| exact-feature | 56.40 | 2.272 [2.158, 2.331] | 2.073 [1.993, 2.305] | 56.4 | 94.9 | ok |
| exact-raster | 45.67 | 1.857 [1.651, 1.880] | 1.675 [1.648, 1.863] | 45.7 | 97.6 | ok |
| gdal-feature | 30.55 | 1.235 [1.184, 1.258] | 1.125 [1.100, 1.255] | 30.6 | 93.3 | ok |
| gdal-raster | 30.63 | 1.245 [1.127, 1.262] | 1.116 [1.095, 1.271] | 30.6 | 96.0 | ok |
| exactextractr | 100.03 | 4.039 [3.719, 4.195] | 3.677 [3.606, 4.115] | 100.0 | 607.5 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 37.07 | 1.481 [1.361, 1.531] | 1.360 [1.325, 1.506] | 130.6 | 89.9 | ok |
| cogzilla | 96.35 | 3.904 [3.492, 3.961] | 3.531 [3.423, 3.988] | 96.6 | 246.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.75 | 0.12 | skarve | no finite | none | -27.62 |
| skarve-skv | 6.75 | 0.12 | gdal-feature | 3 | 2 | 42.22 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 44.74 | — | 0.959 [0.956, 0.972] | 44.7 | 157.3 | ok |
| skarve-skv (P) | 46.50 | 1.043 [1.029, 1.046] | — | 46.5 | 157.6 | ok |
| exact-feature | 57.25 | 1.289 [1.271, 1.297] | 1.234 [1.217, 1.250] | 57.2 | 94.8 | ok |
| exact-raster | 46.27 | 1.033 [1.026, 1.051] | 0.993 [0.989, 1.006] | 46.1 | 97.9 | ok |
| gdal-feature | 30.74 | 0.692 [0.681, 0.695] | 0.663 [0.653, 0.667] | 30.7 | 93.1 | ok |
| gdal-raster | 31.25 | 0.697 [0.691, 0.707] | 0.671 [0.664, 0.676] | 31.1 | 96.1 | ok |
| exactextractr | 103.32 | 2.290 [2.245, 2.439] | 2.192 [2.153, 2.393] | 103.0 | 607.5 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 88.14 | 1.967 [1.950, 1.996] | 1.893 [1.878, 1.914] | 88.1 | 85.3 | ok |
| cogzilla | 96.96 | 2.166 [2.139, 2.196] | 2.084 [2.070, 2.102] | 96.9 | 248.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.69 | 0.12 | skarve | no finite | none | -30.03 |
| skarve-skv | 6.69 | 0.12 | gdal-feature | no finite | none | -211.27 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.33 | — | 0.997 [0.956, 1.056] | 4.2 | 153.0 | ok |
| skarve-skv (P) | 3.29 | 1.003 [0.947, 1.046] | — | 4.0 | 153.1 | ok |
| exact-feature | 7.13 | 2.158 [2.120, 2.280] | 2.153 [2.109, 2.216] | 8.8 | 92.3 | ok |
| exact-raster | 6.98 | 2.122 [1.986, 2.213] | 2.103 [2.047, 2.165] | 9.5 | 92.2 | ok |
| gdal-feature | 6.76 | 2.031 [1.967, 2.195] | 2.051 [1.994, 2.125] | 8.7 | 91.8 | ok |
| gdal-raster | 7.48 | 2.264 [2.200, 2.409] | 2.287 [2.195, 2.355] | 12.7 | 92.3 | ok |
| exactextractr | 23.99 | 7.231 [6.863, 8.120] | 7.315 [6.843, 8.925] | 26.0 | 589.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 4.43 | 1.316 [1.163, 1.418] | 1.329 [1.160, 1.355] | 9.1 | 71.0 | ok |
| cogzilla | 11.17 | 3.343 [3.264, 3.640] | 3.363 [3.321, 3.419] | 12.1 | 244.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 15.65 | 0.06 | skarve | 406 | none | -15.38 |
| skarve-skv | 15.65 | 0.06 | terrio | 14 | none | -2.67 |

### coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.49 | — | 1.027 [0.986, 1.061] | 3.4 | 152.3 | ok |
| skarve-skv (P) | 3.41 | 0.974 [0.943, 1.014] | — | 3.4 | 153.1 | ok |
| exact-feature | 6.39 | 1.850 [1.819, 1.883] | 1.894 [1.834, 1.948] | 6.3 | 91.5 | ok |
| exact-raster | 6.25 | 1.816 [1.757, 1.836] | 1.837 [1.799, 1.885] | 6.2 | 91.7 | ok |
| gdal-feature | 5.74 | 1.662 [1.576, 1.690] | 1.697 [1.661, 1.738] | 5.7 | 91.2 | ok |
| gdal-raster | 5.91 | 1.707 [1.646, 1.750] | 1.758 [1.704, 1.789] | 5.9 | 92.0 | ok |
| exactextractr | 23.60 | 6.816 [6.542, 7.403] | 7.165 [6.742, 7.579] | 24.0 | 587.5 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 4.38 | 1.259 [1.224, 1.282] | 1.291 [1.258, 1.313] | 4.3 | 69.0 | ok |
| cogzilla | 11.35 | 3.291 [3.233, 3.349] | 3.353 [3.275, 3.465] | 11.3 | 244.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.14 | 0.06 | skarve | 62 | none | -3.24 |
| skarve-skv | 5.14 | 0.06 | terrio | 6 | 6 | 7.41 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.86 | — | 1.472 [1.449, 1.561] | 100.1 | 191.3 | ok |
| skarve-skv (P) | 20.07 | 0.679 [0.641, 0.690] | — | 64.0 | 164.6 | ok |
| exact-feature | 267.05 | 8.753 [8.586, 9.198] | 13.436 [12.857, 13.580] | 272.5 | 134.7 | ok |
| exact-raster | 186.76 | 6.129 [6.001, 6.425] | 9.388 [8.974, 9.490] | 209.0 | 147.2 | ok |
| gdal-feature | 77.66 | 2.541 [2.448, 2.619] | 3.768 [3.666, 3.934] | 86.0 | 127.5 | ok |
| gdal-raster | 66.85 | 2.201 [2.112, 2.297] | 3.343 [3.266, 3.434] | 138.3 | 167.3 | ok |
| exactextractr | 578.90 | 19.436 [18.285, 20.314] | 28.507 [27.383, 31.915] | 608.0 | 931.1 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 52.35 | 1.768 [1.673, 1.807] | 2.611 [2.477, 2.751] | 160.1 | 166.0 | ok |
| cogzilla | 591.23 | 19.034 [18.808, 20.372] | 29.456 [28.326, 29.943] | 591.5 | 297.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 69.02 | 2.21 | skarve | 7 | 7 | 59.25 |
| skarve-skv | 69.02 | 2.21 | terrio | 3 | 2 | 363.29 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.41 | — | 1.385 [1.376, 1.396] | 57.4 | 176.6 | ok |
| skarve-skv (P) | 41.57 | 0.722 [0.716, 0.727] | — | 41.5 | 159.1 | ok |
| exact-feature | 241.12 | 4.200 [4.096, 4.239] | 5.776 [5.663, 5.897] | 241.1 | 123.3 | ok |
| exact-raster | 195.05 | 3.407 [3.359, 3.476] | 4.711 [4.649, 4.748] | 195.0 | 146.1 | ok |
| gdal-feature | 49.16 | 0.845 [0.838, 0.867] | 1.178 [1.162, 1.183] | 49.1 | 119.6 | ok |
| gdal-raster | 99.67 | 1.721 [1.701, 1.764] | 2.394 [2.351, 2.430] | 99.6 | 186.6 | ok |
| exactextractr | 614.54 | 10.630 [10.238, 10.956] | 14.765 [14.102, 15.023] | 610.0 | 900.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 108.04 | 1.876 [1.844, 1.927] | 2.598 [2.547, 2.652] | 108.0 | 142.5 | ok |
| cogzilla | 591.97 | 10.325 [10.175, 10.466] | 14.209 [14.086, 14.398] | 591.8 | 296.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 123.62 | 2.21 | skarve | 8 | 8 | 82.30 |
| skarve-skv | 123.62 | 2.21 | gdal-feature | 17 | none | -22.30 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.99 | — | 2.369 [2.232, 2.421] | 178.6 | 199.8 | ok |
| skarve-skv (P) | 27.03 | 0.422 [0.413, 0.448] | — | 42.9 | 161.3 | ok |
| exact-feature | 107.75 | 1.692 [1.667, 1.780] | 4.037 [3.941, 4.232] | 108.1 | 131.6 | ok |
| exact-raster | 74.19 | 1.173 [1.158, 1.204] | 2.788 [2.722, 2.810] | 110.2 | 144.3 | ok |
| gdal-feature | 91.32 | 1.446 [1.412, 1.494] | 3.400 [3.335, 3.472] | 91.7 | 135.4 | ok |
| gdal-raster | 87.21 | 1.382 [1.311, 1.434] | 3.266 [3.164, 3.337] | 171.3 | 179.6 | ok |
| exactextractr | 146.33 | 2.326 [2.122, 2.397] | 5.466 [5.037, 5.764] | 183.0 | 950.4 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 36.08 | 0.579 [0.554, 0.640] | 1.342 [1.256, 1.543] | 92.2 | 139.2 | ok |
| cogzilla | 205.78 | 3.247 [3.100, 3.332] | 7.714 [7.532, 7.779] | 206.1 | 272.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 252.33 | 8.50 | skarve | 8 | 7 | 221.72 |
| skarve-skv | 252.33 | 8.50 | terrio | 28 | none | -117.44 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 99.49 | — | 2.704 [2.648, 2.736] | 99.5 | 180.7 | ok |
| skarve-skv (P) | 36.66 | 0.370 [0.365, 0.378] | — | 36.6 | 156.3 | ok |
| exact-feature | 109.80 | 1.108 [1.099, 1.119] | 2.984 [2.929, 3.012] | 109.7 | 119.3 | ok |
| exact-raster | 91.82 | 0.922 [0.919, 0.935] | 2.512 [2.455, 2.529] | 91.8 | 135.9 | ok |
| gdal-feature | 93.66 | 0.941 [0.936, 0.950] | 2.547 [2.483, 2.586] | 93.7 | 119.3 | ok |
| gdal-raster | 115.39 | 1.164 [1.156, 1.171] | 3.148 [3.095, 3.175] | 115.4 | 171.8 | ok |
| exactextractr | 160.05 | 1.606 [1.517, 1.809] | 4.385 [3.948, 4.943] | 160.0 | 923.4 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 67.47 | 0.678 [0.661, 0.721] | 1.819 [1.774, 1.935] | 67.4 | 127.2 | ok |
| cogzilla | 206.52 | 2.076 [2.048, 2.102] | 5.596 [5.468, 5.669] | 205.8 | 277.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 379.52 | 8.50 | skarve | 7 | 7 | 430.26 |
| skarve-skv | 379.52 | 8.50 | terrio | 13 | 13 | 23.38 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 120.37 | — | 5.706 [5.425, 5.994] | 436.5 | 209.8 | ok |
| skarve-skv (P) | 21.14 | 0.175 [0.167, 0.184] | — | 66.5 | 163.5 | ok |
| exact-feature | 297.93 | 2.475 [2.387, 2.545] | 14.199 [13.596, 14.482] | 299.7 | 134.6 | ok |
| exact-raster | 221.52 | 1.841 [1.764, 1.880] | 10.518 [9.952, 10.662] | 257.5 | 162.6 | ok |
| gdal-feature | 179.79 | 1.492 [1.457, 1.522] | 8.492 [8.346, 8.766] | 182.3 | 139.6 | ok |
| gdal-raster | 181.37 | 1.501 [1.460, 1.573] | 8.708 [8.074, 8.780] | 272.4 | 180.3 | ok |
| exactextractr | 447.23 | 3.696 [3.503, 3.862] | 21.194 [20.941, 21.944] | 450.0 | 647.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 43.97 | 0.360 [0.348, 0.389] | 2.070 [1.988, 2.181] | 117.2 | 152.6 | ok |
| cogzilla | 484.74 | 4.027 [3.889, 4.078] | 22.922 [21.560, 23.562] | 485.0 | 282.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 252.33 | 8.50 | skarve | 3 | 3 | 1,046.76 |
| skarve-skv | 252.33 | 8.50 | terrio | 12 | 11 | 49.11 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 107.05 | — | 2.122 [2.099, 2.175] | 107.0 | 182.9 | ok |
| skarve-skv (P) | 50.39 | 0.471 [0.460, 0.476] | — | 50.3 | 156.6 | ok |
| exact-feature | 285.26 | 2.646 [2.513, 2.704] | 5.658 [5.595, 5.719] | 285.2 | 121.8 | ok |
| exact-raster | 236.14 | 2.194 [2.066, 2.248] | 4.680 [4.625, 4.698] | 236.0 | 138.7 | ok |
| gdal-feature | 175.06 | 1.635 [1.534, 1.667] | 3.467 [3.441, 3.523] | 175.0 | 119.6 | ok |
| gdal-raster | 203.38 | 1.901 [1.867, 1.932] | 4.037 [4.000, 4.104] | 203.3 | 172.6 | ok |
| exactextractr | 432.81 | 4.059 [3.830, 4.299] | 8.622 [8.444, 9.350] | 433.0 | 641.5 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 88.09 | 0.823 [0.738, 0.852] | 1.745 [1.619, 1.803] | 87.9 | 141.6 | ok |
| cogzilla | 484.03 | 4.510 [4.342, 4.560] | 9.599 [9.513, 9.711] | 483.9 | 284.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 379.52 | 8.50 | skarve | 7 | 7 | 367.12 |
| skarve-skv | 379.52 | 8.50 | terrio | 11 | 11 | 89.07 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 16.17 | — | 1.460 [1.347, 1.526] | 48.6 | 164.9 | ok |
| skarve-skv (P) | 11.23 | 0.685 [0.655, 0.743] | — | 35.1 | 154.6 | ok |
| exact-feature | 71.00 | 4.373 [4.208, 4.543] | 6.351 [6.110, 6.645] | 163.3 | 118.4 | ok |
| exact-raster | 86.19 | 5.248 [5.043, 5.464] | 7.720 [7.158, 8.007] | 213.6 | 123.8 | ok |
| gdal-feature | 60.69 | 3.725 [3.603, 3.895] | 5.422 [5.067, 5.705] | 164.3 | 130.2 | ok |
| gdal-raster | 103.67 | 6.291 [6.025, 6.575] | 9.252 [8.826, 9.640] | 247.6 | 138.8 | ok |
| exactextractr | 464.70 | 28.015 [8.981, 30.639] | 40.630 [12.607, 46.385] | 549.0 | 749.1 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 27.26 | 1.692 [1.603, 1.728] | 2.498 [2.319, 2.558] | 66.5 | 105.7 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 221.45 | 10.65 | skarve | 45 | none | -155.74 |
| skarve-skv | 221.45 | 10.65 | terrio | 14 | none | -14.17 |

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.23 | — | 1.240 [1.094, 1.380] | 41.2 | 160.8 | ok |
| skarve-skv (P) | 33.20 | 0.807 [0.724, 0.914] | — | 33.1 | 153.4 | ok |
| exact-feature | 59.74 | 1.447 [1.420, 1.484] | 1.761 [1.629, 1.998] | 59.7 | 118.8 | ok |
| exact-raster | 72.69 | 1.763 [1.709, 1.873] | 2.138 [1.967, 2.461] | 72.6 | 124.8 | ok |
| gdal-feature | 56.29 | 1.366 [1.345, 1.410] | 1.679 [1.545, 1.969] | 56.2 | 115.4 | ok |
| gdal-raster | 88.90 | 2.142 [2.125, 2.250] | 2.648 [2.462, 3.048] | 88.8 | 139.0 | ok |
| exactextractr | 465.19 | 11.301 [3.431, 12.158] | 13.455 [4.276, 16.785] | 465.0 | 744.1 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 48.17 | 1.166 [1.143, 1.179] | 1.418 [1.290, 1.612] | 48.1 | 97.7 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 413.64 | 10.65 | skarve | 52 | none | -314.30 |
| skarve-skv | 413.64 | 10.65 | terrio | 28 | none | -226.56 |

## Full public replication · [gha-52049175449-160935885652](https://github.com/FlorentCf/skarve/actions/runs/52049175449/job/160935885652)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • AMD EPYC 9V74 80-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/99ab603553143c52291b9af87e727e004c3b9dc4)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.74 | — | 10.323 [10.180, 10.740] | 22.1 | 158.3 | ok |
| skarve-skv (P) | 2.12 | 0.097 [0.093, 0.098] | — | 2.5 | 152.5 | ok |
| exact-feature | 11.42 | 0.524 [0.522, 0.529] | 5.426 [5.337, 5.471] | 11.4 | 97.6 | ok |
| exact-raster | 17.89 | 0.823 [0.797, 0.876] | 8.556 [8.207, 9.252] | 53.6 | 141.7 | ok |
| gdal-feature | 11.63 | 0.535 [0.530, 0.539] | 5.508 [5.447, 5.629] | 11.6 | 97.1 | ok |
| gdal-raster | 42.34 | 1.952 [1.920, 2.093] | 20.167 [19.637, 22.763] | 125.2 | 177.7 | ok |
| exactextractr | 23.88 | 1.081 [1.040, 1.122] | 11.192 [10.632, 11.684] | 24.0 | 587.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 10.00 | 0.462 [0.454, 0.487] | 4.757 [4.663, 5.028] | 12.0 | 79.7 | ok |
| cogzilla | 15.43 | 0.708 [0.699, 0.716] | 7.301 [7.228, 7.389] | 15.7 | 252.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 351.67 | 8.50 | skarve | 18 | none | -91.93 |
| skarve-skv | 351.67 | 8.50 | terrio | 45 | none | -243.61 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.77 | — | 10.432 [10.050, 10.684] | 21.7 | 164.9 | ok |
| skarve-skv (P) | 2.13 | 0.096 [0.094, 0.100] | — | 2.1 | 153.3 | ok |
| exact-feature | 11.47 | 0.527 [0.516, 0.534] | 5.496 [5.324, 5.708] | 11.4 | 97.4 | ok |
| exact-raster | 46.54 | 1.926 [1.653, 2.229] | 20.578 [16.781, 22.786] | 46.5 | 133.7 | ok |
| gdal-feature | 11.62 | 0.535 [0.528, 0.539] | 5.547 [5.385, 5.638] | 11.6 | 96.9 | ok |
| gdal-raster | 72.96 | 3.317 [3.264, 3.462] | 34.928 [33.542, 35.609] | 72.9 | 171.9 | ok |
| exactextractr | 24.15 | 1.070 [1.034, 1.151] | 11.167 [10.585, 11.942] | 24.0 | 586.8 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 8.76 | 0.402 [0.397, 0.406] | 4.186 [4.041, 4.291] | 8.7 | 79.6 | ok |
| cogzilla | 14.66 | 0.669 [0.632, 0.679] | 6.824 [6.525, 7.123] | 14.6 | 252.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 383.11 | 8.50 | skarve | 20 | none | -122.62 |
| skarve-skv | 383.11 | 8.50 | terrio | 58 | none | -293.26 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.98 | — | 15.164 [14.912, 15.384] | 74.4 | 169.2 | ok |
| skarve-skv (P) | 4.89 | 0.066 [0.065, 0.067] | — | 5.3 | 153.0 | ok |
| exact-feature | 23.58 | 0.316 [0.310, 0.323] | 4.774 [4.707, 4.965] | 45.8 | 126.5 | ok |
| exact-raster | 24.21 | 0.325 [0.321, 0.338] | 4.934 [4.873, 5.070] | 59.7 | 151.2 | ok |
| gdal-feature | 22.76 | 0.308 [0.299, 0.317] | 4.628 [4.578, 4.777] | 45.0 | 132.6 | ok |
| gdal-raster | 52.15 | 0.709 [0.692, 0.740] | 10.684 [10.495, 11.027] | 142.9 | 180.0 | ok |
| exactextractr | 39.43 | 0.534 [0.492, 0.573] | 8.026 [7.545, 8.615] | 63.0 | 622.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 25.62 | 0.339 [0.320, 0.351] | 5.203 [4.798, 5.369] | 35.7 | 113.4 | ok |
| cogzilla | 42.71 | 0.572 [0.568, 0.585] | 8.780 [8.640, 8.871] | 70.0 | 345.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 351.67 | 8.50 | skarve | 6 | 6 | 551.75 |
| skarve-skv | 351.67 | 8.50 | gdal-feature | 20 | none | -114.62 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.28 | — | 14.826 [14.329, 15.238] | 72.2 | 169.4 | ok |
| skarve-skv (P) | 4.84 | 0.067 [0.066, 0.070] | — | 4.8 | 154.1 | ok |
| exact-feature | 40.62 | 0.562 [0.553, 0.569] | 8.434 [8.367, 8.561] | 40.6 | 111.7 | ok |
| exact-raster | 53.91 | 0.746 [0.740, 0.749] | 11.064 [10.585, 12.044] | 53.9 | 136.4 | ok |
| gdal-feature | 41.03 | 0.568 [0.560, 0.579] | 8.514 [8.336, 8.820] | 40.8 | 114.4 | ok |
| gdal-raster | 82.41 | 1.134 [1.116, 1.149] | 16.890 [16.136, 17.493] | 82.3 | 171.6 | ok |
| exactextractr | 50.56 | 0.690 [0.670, 0.766] | 10.241 [10.051, 12.009] | 51.0 | 609.4 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 32.98 | 0.451 [0.446, 0.476] | 6.876 [6.520, 7.141] | 33.0 | 97.4 | ok |
| cogzilla | 56.70 | 0.773 [0.724, 0.811] | 11.364 [10.978, 12.045] | 56.6 | 308.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 383.11 | 8.50 | skarve | 6 | 6 | 507.22 |
| skarve-skv | 383.11 | 8.50 | terrio | 14 | none | -14.97 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 77.96 | — | 6.477 [6.457, 6.569] | 78.3 | 170.7 | ok |
| skarve-skv (P) | 12.04 | 0.154 [0.152, 0.155] | — | 13.5 | 156.0 | ok |
| exact-feature | 48.32 | 0.620 [0.615, 0.627] | 4.016 [3.991, 4.089] | 48.4 | 116.7 | ok |
| exact-raster | 31.63 | 0.406 [0.403, 0.420] | 2.629 [2.598, 2.747] | 67.4 | 143.0 | ok |
| gdal-feature | 43.76 | 0.560 [0.555, 0.572] | 3.633 [3.591, 3.713] | 43.8 | 120.0 | ok |
| gdal-raster | 55.96 | 0.718 [0.709, 0.755] | 4.683 [4.587, 4.892] | 137.6 | 178.7 | ok |
| exactextractr | 52.76 | 0.672 [0.650, 0.787] | 4.367 [4.201, 5.096] | 76.0 | 659.4 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 41.49 | 0.533 [0.524, 0.559] | 3.471 [3.364, 3.570] | 65.0 | 119.1 | ok |
| cogzilla | 76.10 | 0.978 [0.970, 1.010] | 6.344 [6.275, 6.582] | 76.4 | 263.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 351.67 | 8.50 | skarve | 6 | 6 | 506.54 |
| skarve-skv | 351.67 | 8.50 | exact-raster | 18 | none | -90.12 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 76.81 | — | 6.145 [6.038, 6.251] | 76.8 | 170.9 | ok |
| skarve-skv (P) | 12.50 | 0.163 [0.160, 0.166] | — | 12.4 | 155.2 | ok |
| exact-feature | 49.71 | 0.647 [0.642, 0.655] | 3.987 [3.870, 4.058] | 49.7 | 106.6 | ok |
| exact-raster | 60.29 | 0.780 [0.646, 0.808] | 4.708 [3.970, 4.929] | 60.2 | 134.5 | ok |
| gdal-feature | 46.53 | 0.606 [0.602, 0.613] | 3.743 [3.472, 3.791] | 46.5 | 107.2 | ok |
| gdal-raster | 85.20 | 1.111 [1.108, 1.123] | 6.791 [6.706, 6.961] | 85.2 | 170.6 | ok |
| exactextractr | 68.68 | 0.899 [0.839, 1.003] | 5.486 [5.069, 6.287] | 69.0 | 645.6 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 55.75 | 0.721 [0.705, 0.733] | 4.381 [4.280, 4.555] | 55.7 | 96.1 | ok |
| cogzilla | 81.44 | 1.059 [1.055, 1.067] | 6.523 [6.387, 6.591] | 81.4 | 265.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 383.11 | 8.50 | skarve | 6 | 6 | 451.10 |
| skarve-skv | 383.11 | 8.50 | gdal-feature | 12 | 12 | 56.79 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.39 | — | 1.025 [0.898, 1.131] | 55.2 | 162.7 | ok |
| skarve-skv (P) | 24.53 | 0.975 [0.884, 1.113] | — | 52.0 | 162.2 | ok |
| exact-feature | 56.27 | 2.240 [2.031, 2.329] | 2.307 [2.074, 2.365] | 56.3 | 95.0 | ok |
| exact-raster | 44.70 | 1.770 [1.612, 1.844] | 1.823 [1.654, 1.877] | 44.7 | 97.9 | ok |
| gdal-feature | 30.34 | 1.194 [1.096, 1.254] | 1.238 [1.117, 1.274] | 30.3 | 93.1 | ok |
| gdal-raster | 30.33 | 1.200 [1.093, 1.253] | 1.243 [1.128, 1.267] | 30.3 | 96.2 | ok |
| exactextractr | 98.71 | 3.997 [3.508, 4.135] | 4.033 [3.647, 4.146] | 99.0 | 607.6 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 36.70 | 1.446 [1.331, 1.530] | 1.500 [1.374, 1.547] | 129.8 | 89.3 | ok |
| cogzilla | 95.65 | 3.809 [3.447, 3.957] | 3.898 [3.537, 4.018] | 95.9 | 247.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.68 | 0.12 | skarve | 8 | 11 | 3.87 |
| skarve-skv | 6.68 | 0.12 | gdal-raster | 2 | 2 | 60.52 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 44.24 | — | 0.963 [0.950, 0.973] | 44.2 | 157.9 | ok |
| skarve-skv (P) | 46.09 | 1.039 [1.028, 1.053] | — | 46.0 | 158.1 | ok |
| exact-feature | 55.52 | 1.255 [1.237, 1.264] | 1.206 [1.201, 1.210] | 55.5 | 95.0 | ok |
| exact-raster | 45.16 | 1.019 [1.010, 1.030] | 0.981 [0.976, 0.987] | 45.1 | 97.9 | ok |
| gdal-feature | 30.41 | 0.686 [0.681, 0.690] | 0.660 [0.655, 0.664] | 30.4 | 93.4 | ok |
| gdal-raster | 30.42 | 0.688 [0.682, 0.694] | 0.663 [0.655, 0.667] | 30.4 | 96.0 | ok |
| exactextractr | 99.05 | 2.229 [2.200, 2.266] | 2.137 [2.114, 2.207] | 99.0 | 607.5 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 87.25 | 1.969 [1.943, 1.985] | 1.892 [1.885, 1.897] | 87.2 | 85.4 | ok |
| cogzilla | 95.85 | 2.171 [2.142, 2.186] | 2.088 [2.061, 2.100] | 95.8 | 248.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.64 | 0.12 | skarve | no finite | none | -29.12 |
| skarve-skv | 6.64 | 0.12 | gdal-feature | no finite | none | -211.13 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.25 | — | 1.014 [0.936, 1.057] | 4.1 | 153.1 | ok |
| skarve-skv (P) | 3.24 | 0.986 [0.946, 1.068] | — | 3.9 | 153.3 | ok |
| exact-feature | 6.92 | 2.157 [2.042, 2.232] | 2.158 [2.074, 2.213] | 8.6 | 92.5 | ok |
| exact-raster | 6.66 | 2.088 [1.964, 2.184] | 2.050 [2.010, 2.175] | 9.2 | 92.1 | ok |
| gdal-feature | 6.52 | 2.005 [1.951, 2.066] | 2.013 [1.954, 2.097] | 8.3 | 91.8 | ok |
| gdal-raster | 7.18 | 2.243 [2.144, 2.363] | 2.232 [2.184, 2.317] | 12.3 | 92.3 | ok |
| exactextractr | 21.86 | 6.709 [6.541, 8.006] | 6.876 [6.650, 8.030] | 23.0 | 588.9 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 4.40 | 1.326 [1.175, 1.464] | 1.351 [1.192, 1.457] | 9.1 | 71.0 | ok |
| cogzilla | 10.76 | 3.323 [3.157, 3.533] | 3.336 [3.175, 3.400] | 11.6 | 244.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.14 | 0.06 | skarve | 510 | none | -4.85 |
| skarve-skv | 5.14 | 0.06 | terrio | 5 | 5 | 9.24 |

### coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.29 | — | 1.045 [1.006, 1.063] | 3.3 | 153.2 | ok |
| skarve-skv (P) | 3.21 | 0.957 [0.941, 0.994] | — | 3.2 | 153.1 | ok |
| exact-feature | 5.88 | 1.774 [1.720, 1.822] | 1.846 [1.769, 1.910] | 5.9 | 91.4 | ok |
| exact-raster | 5.77 | 1.756 [1.690, 1.829] | 1.826 [1.733, 1.864] | 5.7 | 91.7 | ok |
| gdal-feature | 5.24 | 1.592 [1.530, 1.636] | 1.634 [1.556, 1.704] | 5.2 | 91.2 | ok |
| gdal-raster | 5.52 | 1.656 [1.621, 1.696] | 1.724 [1.662, 1.774] | 5.5 | 91.9 | ok |
| exactextractr | 20.80 | 6.496 [6.130, 6.637] | 6.696 [6.419, 7.285] | 21.0 | 587.6 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 4.20 | 1.276 [1.242, 1.312] | 1.307 [1.273, 1.370] | 4.2 | 69.1 | ok |
| cogzilla | 10.73 | 3.274 [3.159, 3.327] | 3.376 [3.259, 3.457] | 10.7 | 243.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4.95 | 0.06 | skarve | 66 | none | -3.61 |
| skarve-skv | 4.95 | 0.06 | terrio | 6 | 6 | 8.14 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.84 | — | 1.539 [1.461, 1.576] | 100.8 | 189.5 | ok |
| skarve-skv (P) | 20.03 | 0.650 [0.635, 0.684] | — | 64.0 | 165.6 | ok |
| exact-feature | 261.85 | 8.457 [8.000, 8.683] | 13.045 [12.867, 13.259] | 267.6 | 134.0 | ok |
| exact-raster | 181.29 | 5.818 [5.616, 6.058] | 9.009 [8.762, 9.188] | 204.9 | 127.0 | ok |
| gdal-feature | 75.09 | 2.405 [2.352, 2.531] | 3.734 [3.678, 3.800] | 83.9 | 129.3 | ok |
| gdal-raster | 66.40 | 2.149 [2.046, 2.204] | 3.303 [3.140, 3.359] | 136.1 | 167.1 | ok |
| exactextractr | 574.26 | 18.293 [17.523, 19.278] | 28.202 [26.910, 29.075] | 602.0 | 935.4 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 51.06 | 1.637 [1.566, 1.722] | 2.549 [2.458, 2.638] | 158.1 | 166.9 | ok |
| cogzilla | 586.69 | 18.959 [18.095, 19.498] | 29.191 [28.579, 29.664] | 586.9 | 296.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 90.36 | 2.21 | skarve | 9 | 9 | 48.44 |
| skarve-skv | 90.36 | 2.21 | terrio | 3 | 3 | 311.94 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.99 | — | 1.398 [1.376, 1.427] | 57.9 | 175.7 | ok |
| skarve-skv (P) | 41.67 | 0.715 [0.701, 0.727] | — | 41.6 | 162.9 | ok |
| exact-feature | 238.89 | 4.111 [4.031, 4.176] | 5.769 [5.701, 5.839] | 238.8 | 123.5 | ok |
| exact-raster | 194.10 | 3.343 [3.255, 3.383] | 4.723 [4.590, 4.894] | 194.1 | 145.9 | ok |
| gdal-feature | 48.59 | 0.839 [0.816, 0.872] | 1.180 [1.141, 1.326] | 48.6 | 119.8 | ok |
| gdal-raster | 97.16 | 1.673 [1.496, 1.691] | 2.348 [2.297, 2.391] | 97.1 | 186.7 | ok |
| exactextractr | 597.25 | 10.081 [9.813, 10.452] | 14.316 [13.722, 14.873] | 597.0 | 900.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 107.54 | 1.852 [1.799, 1.889] | 2.612 [2.536, 2.643] | 107.4 | 141.2 | ok |
| cogzilla | 586.60 | 10.117 [9.933, 10.206] | 14.176 [13.964, 14.325] | 586.5 | 297.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 430.35 | 2.21 | skarve | 27 | none | -206.26 |
| skarve-skv | 430.35 | 2.21 | gdal-feature | 63 | none | -313.05 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 65.71 | — | 2.433 [2.276, 2.518] | 179.2 | 195.2 | ok |
| skarve-skv (P) | 27.10 | 0.411 [0.397, 0.439] | — | 42.7 | 161.0 | ok |
| exact-feature | 108.18 | 1.658 [1.619, 1.750] | 4.025 [3.948, 4.108] | 108.5 | 126.9 | ok |
| exact-raster | 74.40 | 1.165 [1.082, 1.209] | 2.741 [2.722, 2.821] | 109.8 | 144.2 | ok |
| gdal-feature | 92.20 | 1.390 [1.358, 1.501] | 3.403 [3.359, 3.468] | 92.7 | 128.6 | ok |
| gdal-raster | 86.22 | 1.349 [1.270, 1.430] | 3.220 [3.162, 3.289] | 169.6 | 179.7 | ok |
| exactextractr | 145.49 | 2.250 [2.087, 2.487] | 5.404 [4.974, 5.662] | 179.0 | 951.7 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 35.86 | 0.557 [0.532, 0.586] | 1.320 [1.283, 1.388] | 91.5 | 136.0 | ok |
| cogzilla | 204.74 | 3.192 [3.006, 3.341] | 7.610 [7.533, 7.659] | 205.0 | 272.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 351.67 | 8.50 | skarve | 10 | 10 | 150.54 |
| skarve-skv | 351.67 | 8.50 | terrio | 41 | none | -223.87 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 99.35 | — | 2.708 [2.700, 2.764] | 99.3 | 179.0 | ok |
| skarve-skv (P) | 36.66 | 0.369 [0.362, 0.370] | — | 36.6 | 156.3 | ok |
| exact-feature | 108.93 | 1.094 [1.074, 1.109] | 2.970 [2.914, 3.023] | 108.9 | 119.7 | ok |
| exact-raster | 92.56 | 0.928 [0.919, 0.939] | 2.525 [2.504, 2.566] | 92.6 | 135.8 | ok |
| gdal-feature | 94.11 | 0.944 [0.939, 0.953] | 2.567 [2.543, 2.602] | 94.1 | 119.3 | ok |
| gdal-raster | 117.13 | 1.180 [1.168, 1.189] | 3.203 [3.187, 3.227] | 116.9 | 171.9 | ok |
| exactextractr | 160.78 | 1.610 [1.507, 1.821] | 4.418 [4.118, 4.918] | 161.0 | 927.1 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 67.64 | 0.681 [0.642, 0.703] | 1.838 [1.768, 1.901] | 67.6 | 127.2 | ok |
| cogzilla | 206.46 | 2.079 [2.053, 2.097] | 5.646 [5.594, 5.735] | 206.3 | 277.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 383.11 | 8.50 | skarve | 7 | 7 | 439.55 |
| skarve-skv | 383.11 | 8.50 | terrio | 13 | 13 | 15.32 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 120.48 | — | 5.745 [5.005, 6.102] | 433.9 | 217.1 | ok |
| skarve-skv (P) | 20.71 | 0.174 [0.164, 0.200] | — | 67.4 | 164.0 | ok |
| exact-feature | 294.16 | 2.435 [2.376, 2.506] | 14.268 [12.544, 14.545] | 295.8 | 135.1 | ok |
| exact-raster | 218.87 | 1.817 [1.787, 1.842] | 10.470 [9.250, 10.854] | 252.4 | 162.7 | ok |
| gdal-feature | 179.50 | 1.500 [1.452, 1.522] | 8.668 [7.676, 8.913] | 182.2 | 139.8 | ok |
| gdal-raster | 180.04 | 1.508 [1.454, 1.526] | 8.653 [7.728, 8.890] | 271.2 | 180.3 | ok |
| exactextractr | 447.30 | 3.730 [3.540, 3.854] | 21.602 [19.119, 22.545] | 450.0 | 648.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 43.86 | 0.362 [0.353, 0.399] | 2.079 [1.823, 2.364] | 117.0 | 153.9 | ok |
| cogzilla | 484.05 | 4.023 [3.903, 4.092] | 23.386 [21.009, 23.906] | 484.4 | 282.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 351.67 | 8.50 | skarve | 4 | 4 | 938.44 |
| skarve-skv | 351.67 | 8.50 | terrio | 16 | none | -50.62 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 106.62 | — | 2.112 [2.081, 2.162] | 106.6 | 183.1 | ok |
| skarve-skv (P) | 50.21 | 0.474 [0.463, 0.481] | — | 50.2 | 157.5 | ok |
| exact-feature | 289.44 | 2.733 [2.657, 2.751] | 5.745 [5.681, 5.772] | 289.3 | 121.7 | ok |
| exact-raster | 233.43 | 2.199 [2.171, 2.222] | 4.651 [4.584, 4.712] | 233.4 | 138.8 | ok |
| gdal-feature | 175.38 | 1.641 [1.604, 1.673] | 3.486 [3.433, 3.517] | 175.3 | 119.8 | ok |
| gdal-raster | 202.17 | 1.905 [1.863, 1.935] | 4.038 [3.996, 4.076] | 202.2 | 172.5 | ok |
| exactextractr | 424.11 | 3.986 [3.907, 4.210] | 8.442 [8.287, 8.762] | 424.0 | 638.1 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 86.96 | 0.825 [0.803, 0.841] | 1.760 [1.682, 1.783] | 86.9 | 139.2 | ok |
| cogzilla | 484.55 | 4.545 [4.472, 4.621] | 9.640 [9.488, 9.717] | 484.5 | 284.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 383.11 | 8.50 | skarve | 7 | 7 | 349.76 |
| skarve-skv | 383.11 | 8.50 | terrio | 11 | 11 | 102.93 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 16.56 | — | 1.507 [1.327, 1.589] | 49.7 | 165.0 | ok |
| skarve-skv (P) | 10.73 | 0.664 [0.629, 0.753] | — | 34.7 | 154.9 | ok |
| exact-feature | 69.60 | 4.208 [4.084, 4.446] | 6.488 [5.627, 6.681] | 161.5 | 118.5 | ok |
| exact-raster | 84.41 | 5.140 [5.001, 5.273] | 7.868 [6.849, 7.996] | 210.9 | 123.6 | ok |
| gdal-feature | 58.96 | 3.655 [3.475, 3.770] | 5.490 [4.920, 5.681] | 161.9 | 128.2 | ok |
| gdal-raster | 99.64 | 6.073 [5.934, 6.418] | 9.218 [8.043, 9.557] | 243.3 | 138.9 | ok |
| exactextractr | 440.42 | 23.693 [8.786, 29.049] | 34.464 [13.380, 44.673] | 523.0 | 749.2 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 27.33 | 1.658 [1.590, 1.682] | 2.490 [2.131, 2.630] | 65.5 | 112.2 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 221.84 | 10.65 | skarve | 39 | none | -153.04 |
| skarve-skv | 221.84 | 10.65 | terrio | 14 | none | -15.56 |

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.95 | — | 1.249 [1.114, 1.414] | 40.9 | 161.3 | ok |
| skarve-skv (P) | 33.12 | 0.801 [0.707, 0.897] | — | 33.0 | 155.2 | ok |
| exact-feature | 58.48 | 1.432 [1.410, 1.450] | 1.761 [1.645, 2.024] | 58.4 | 118.9 | ok |
| exact-raster | 70.89 | 1.729 [1.707, 1.750] | 2.133 [1.907, 2.475] | 70.8 | 125.0 | ok |
| gdal-feature | 54.88 | 1.340 [1.320, 1.357] | 1.676 [1.525, 1.883] | 54.8 | 115.4 | ok |
| gdal-raster | 88.39 | 2.151 [2.129, 2.199] | 2.685 [2.511, 3.024] | 88.3 | 139.0 | ok |
| exactextractr | 447.37 | 10.950 [3.551, 11.561] | 12.138 [4.393, 16.348] | 448.0 | 747.7 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 48.42 | 1.189 [1.168, 1.200] | 1.446 [1.301, 1.686] | 48.3 | 95.1 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 407.26 | 10.65 | skarve | 53 | none | -299.64 |
| skarve-skv | 407.26 | 10.65 | terrio | 27 | none | -201.31 |

## Additional sum algorithms · [gha-52071282322-161006476748](https://github.com/FlorentCf/skarve/actions/runs/52071282322/job/161006476748)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • AMD EPYC 9V45 96-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/0e772e5e605dc8ffdde202d8ae8ae969975e273f)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 16.57 | — | 8.254 [5.706, 8.724] | 16.9 | 57.1 | ok |
| skarve-skv (P) | 1.96 | 0.121 [0.115, 0.175] | — | 2.2 | 51.1 | ok |
| exact-feature | 9.57 | 0.584 [0.560, 0.601] | 4.783 [3.411, 4.951] | 9.6 | 97.9 | ok |
| exact-raster | 14.52 | 0.888 [0.851, 1.072] | 7.393 [6.095, 8.105] | 41.6 | 139.4 | ok |
| gdal-feature | 9.60 | 0.583 [0.560, 0.607] | 4.796 [3.463, 5.003] | 9.6 | 97.4 | ok |
| gdal-raster | 33.29 | 2.036 [1.974, 2.220] | 16.812 [16.040, 18.364] | 95.9 | 178.2 | ok |
| terrio | 6.73 | 0.407 [0.386, 0.490] | 3.432 [2.975, 3.842] | 8.2 | 80.2 | ok |
| controlledburn-rs | 10.37 | 0.624 [0.591, 0.674] | 5.178 [3.977, 5.564] | 10.4 | 264.1 | ok |
| burnscars | 10.19 | 0.623 [0.588, 0.657] | 5.159 [4.579, 5.392] | 10.2 | 263.9 | ok |
| exactcover | 10.28 | 0.624 [0.599, 0.656] | 5.173 [3.762, 5.332] | 10.3 | 264.3 | ok |
| geos-grid | 9.03 | 0.555 [0.532, 0.567] | 4.606 [3.289, 4.683] | 9.4 | 75.3 | ok |
| duck-spatial | 22.61 | 1.362 [1.343, 1.420] | 11.147 [8.483, 11.886] | 24.8 | 320.8 | ok |
| prefix-direct | 10.24 | 0.630 [0.589, 0.660] | 5.194 [3.795, 5.397] | 10.2 | 265.0 | ok |
| prefix-map (P) | 3.53 | 0.209 [0.190, 0.221] | 1.739 [1.149, 1.848] | 3.5 | 247.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 180.21 | 8.50 | skarve | 13 | 13 | 7.33 |
| skarve-skv | 180.21 | 8.50 | terrio | 38 | none | -111.70 |
| prefix-map | 80.77 | 32.44 | skarve | 7 | 7 | 91.74 |
| prefix-map | 80.77 | 32.44 | terrio | 26 | none | -27.29 |
| prefix-map | 80.77 | 32.44 | prefix-direct | 13 | 12 | 11.60 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 16.88 | — | 8.071 [7.824, 8.470] | 16.8 | 63.5 | ok |
| skarve-skv (P) | 2.09 | 0.124 [0.118, 0.128] | — | 2.1 | 51.8 | ok |
| exact-feature | 9.76 | 0.578 [0.537, 0.588] | 4.657 [4.213, 4.862] | 9.7 | 97.9 | ok |
| exact-raster | 30.35 | 1.794 [1.760, 2.481] | 14.740 [14.289, 18.909] | 30.3 | 134.0 | ok |
| gdal-feature | 9.86 | 0.585 [0.576, 0.594] | 4.689 [4.551, 4.938] | 9.8 | 97.6 | ok |
| gdal-raster | 62.55 | 3.631 [3.470, 3.743] | 29.614 [28.379, 30.171] | 62.5 | 170.3 | ok |
| terrio | 7.02 | 0.416 [0.392, 0.423] | 3.334 [3.093, 3.493] | 7.0 | 80.2 | ok |
| controlledburn-rs | 10.64 | 0.629 [0.610, 0.640] | 5.127 [4.826, 5.312] | 10.6 | 264.1 | ok |
| burnscars | 10.44 | 0.608 [0.591, 0.634] | 5.017 [4.571, 5.257] | 10.4 | 264.1 | ok |
| exactcover | 10.46 | 0.621 [0.600, 0.629] | 5.009 [4.771, 5.185] | 10.4 | 264.2 | ok |
| geos-grid | 9.13 | 0.538 [0.518, 0.547] | 4.376 [4.055, 4.477] | 9.1 | 75.2 | ok |
| duck-spatial | 22.74 | 1.334 [1.297, 1.402] | 10.759 [10.125, 11.687] | 22.7 | 321.7 | ok |
| prefix-direct | 10.66 | 0.627 [0.603, 0.647] | 5.064 [4.763, 5.235] | 10.6 | 265.1 | ok |
| prefix-map (P) | 3.51 | 0.206 [0.194, 0.210] | 1.641 [1.582, 1.693] | 3.5 | 247.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 313.83 | 8.50 | skarve | 22 | none | -116.64 |
| skarve-skv | 313.83 | 8.50 | terrio | 64 | none | -248.14 |
| prefix-map | 78.25 | 32.44 | skarve | 6 | 6 | 101.20 |
| prefix-map | 78.25 | 32.44 | terrio | 23 | none | -30.31 |
| prefix-map | 78.25 | 32.44 | prefix-direct | 11 | 11 | 16.11 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.59 | — | 12.634 [12.474, 12.827] | 55.7 | 67.8 | ok |
| skarve-skv (P) | 4.30 | 0.079 [0.078, 0.080] | — | 4.6 | 51.4 | ok |
| exact-feature | 18.49 | 0.332 [0.323, 0.350] | 4.146 [4.030, 4.426] | 35.7 | 132.9 | ok |
| exact-raster | 19.16 | 0.346 [0.335, 0.362] | 4.351 [4.270, 4.573] | 45.5 | 151.7 | ok |
| gdal-feature | 17.67 | 0.322 [0.315, 0.329] | 4.091 [4.001, 4.143] | 35.4 | 130.6 | ok |
| gdal-raster | 40.17 | 0.742 [0.717, 0.775] | 9.514 [9.011, 9.805] | 106.3 | 180.2 | ok |
| terrio | 18.93 | 0.346 [0.338, 0.405] | 4.331 [4.244, 5.102] | 25.9 | 112.1 | ok |
| controlledburn-rs | 17.67 | 0.324 [0.318, 0.349] | 4.145 [3.980, 4.414] | 34.8 | 298.7 | ok |
| burnscars | 17.52 | 0.318 [0.314, 0.325] | 4.026 [3.939, 4.158] | 34.5 | 295.9 | ok |
| exactcover | 19.80 | 0.360 [0.352, 0.370] | 4.579 [4.445, 4.752] | 36.4 | 296.7 | ok |
| geos-grid | 18.03 | 0.329 [0.324, 0.331] | 4.173 [4.059, 4.306] | 49.7 | 105.1 | ok |
| duck-spatial | 68.56 | 1.224 [1.217, 1.262] | 15.558 [15.325, 16.247] | 88.1 | 358.7 | ok |
| prefix-direct | 20.66 | 0.366 [0.361, 0.380] | 4.645 [4.549, 4.808] | 37.4 | 300.2 | ok |
| prefix-map (P) | 3.56 | 0.065 [0.063, 0.066] | 0.822 [0.793, 0.835] | 3.6 | 255.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 180.21 | 8.50 | skarve | 4 | 4 | 478.29 |
| skarve-skv | 180.21 | 8.50 | burnscars | 14 | none | -7.23 |
| prefix-map | 80.77 | 32.44 | skarve | 2 | 2 | 587.51 |
| prefix-map | 80.77 | 32.44 | burnscars | 6 | 6 | 101.99 |
| prefix-map | 80.77 | 32.44 | prefix-direct | 5 | 5 | 137.33 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.06 | — | 12.358 [11.990, 12.591] | 55.0 | 68.1 | ok |
| skarve-skv (P) | 4.42 | 0.081 [0.079, 0.083] | — | 4.4 | 51.9 | ok |
| exact-feature | 33.63 | 0.610 [0.602, 0.625] | 7.523 [7.456, 7.698] | 33.6 | 109.4 | ok |
| exact-raster | 44.53 | 0.807 [0.776, 0.823] | 9.958 [9.584, 10.497] | 44.5 | 139.9 | ok |
| gdal-feature | 33.75 | 0.611 [0.605, 0.616] | 7.568 [7.356, 7.726] | 33.7 | 114.6 | ok |
| gdal-raster | 66.07 | 1.196 [1.190, 1.214] | 14.731 [14.545, 15.043] | 66.1 | 172.5 | ok |
| terrio | 23.06 | 0.418 [0.403, 0.468] | 5.174 [5.028, 5.700] | 23.0 | 97.9 | ok |
| controlledburn-rs | 34.48 | 0.627 [0.612, 0.645] | 7.756 [7.541, 8.010] | 34.4 | 280.6 | ok |
| burnscars | 34.34 | 0.617 [0.610, 0.640] | 7.673 [7.500, 8.005] | 34.3 | 280.3 | ok |
| exactcover | 33.95 | 0.616 [0.608, 0.629] | 7.648 [7.394, 7.899] | 34.0 | 282.5 | ok |
| geos-grid | 33.77 | 0.610 [0.592, 0.627] | 7.522 [6.981, 7.857] | 33.7 | 96.1 | ok |
| duck-spatial | 84.75 | 1.536 [1.508, 1.569] | 18.814 [18.503, 19.736] | 84.7 | 337.7 | ok |
| prefix-direct | 36.60 | 0.662 [0.651, 0.687] | 8.278 [7.799, 8.556] | 36.4 | 284.5 | ok |
| prefix-map (P) | 3.73 | 0.068 [0.066, 0.069] | 0.841 [0.810, 0.854] | 3.7 | 255.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 313.83 | 8.50 | skarve | 7 | 7 | 343.08 |
| skarve-skv | 313.83 | 8.50 | terrio | 17 | none | -64.66 |
| prefix-map | 78.25 | 32.44 | skarve | 2 | 2 | 588.36 |
| prefix-map | 78.25 | 32.44 | terrio | 5 | 4 | 180.62 |
| prefix-map | 78.25 | 32.44 | prefix-direct | 3 | 3 | 350.57 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 59.41 | — | 5.988 [5.922, 6.111] | 59.8 | 69.2 | ok |
| skarve-skv (P) | 9.87 | 0.167 [0.164, 0.169] | — | 10.9 | 54.1 | ok |
| exact-feature | 40.10 | 0.678 [0.647, 0.698] | 4.116 [3.956, 4.225] | 40.1 | 117.2 | ok |
| exact-raster | 25.41 | 0.431 [0.422, 0.461] | 2.603 [2.541, 2.754] | 52.9 | 143.7 | ok |
| gdal-feature | 39.72 | 0.678 [0.652, 0.708] | 4.078 [3.993, 4.232] | 39.8 | 117.2 | ok |
| gdal-raster | 44.32 | 0.735 [0.730, 0.788] | 4.497 [4.395, 4.793] | 107.9 | 179.0 | ok |
| terrio | 30.60 | 0.523 [0.509, 0.559] | 3.130 [3.012, 3.339] | 48.6 | 115.4 | ok |
| controlledburn-rs | 21.48 | 0.361 [0.351, 0.377] | 2.188 [2.141, 2.297] | 39.7 | 297.1 | ok |
| burnscars | 20.29 | 0.337 [0.331, 0.365] | 2.041 [2.007, 2.107] | 41.1 | 302.4 | ok |
| exactcover | 19.50 | 0.328 [0.321, 0.344] | 1.994 [1.953, 2.061] | 39.8 | 305.6 | ok |
| geos-grid | 18.15 | 0.305 [0.300, 0.315] | 1.862 [1.800, 1.884] | 49.6 | 107.1 | ok |
| duck-spatial | 528.97 | 8.985 [8.822, 9.160] | 53.708 [52.600, 55.298] | 550.0 | 426.3 | ok |
| prefix-direct | 22.72 | 0.382 [0.377, 0.400] | 2.331 [2.214, 2.397] | 40.3 | 302.9 | ok |
| prefix-map (P) | 7.28 | 0.122 [0.118, 0.144] | 0.737 [0.710, 0.906] | 7.3 | 266.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 180.21 | 8.50 | skarve | 4 | 4 | 488.02 |
| skarve-skv | 180.21 | 8.50 | geos-grid | 22 | none | -68.36 |
| prefix-map | 80.77 | 32.44 | skarve | 2 | 2 | 614.30 |
| prefix-map | 80.77 | 32.44 | geos-grid | 8 | 8 | 57.91 |
| prefix-map | 80.77 | 32.44 | prefix-direct | 6 | 6 | 116.02 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 58.38 | — | 5.752 [5.604, 5.936] | 58.3 | 69.9 | ok |
| skarve-skv (P) | 10.25 | 0.174 [0.168, 0.178] | — | 10.2 | 55.2 | ok |
| exact-feature | 40.42 | 0.693 [0.673, 0.712] | 3.972 [3.877, 4.095] | 40.4 | 106.9 | ok |
| exact-raster | 47.29 | 0.794 [0.675, 0.891] | 4.760 [3.968, 5.055] | 47.3 | 137.8 | ok |
| gdal-feature | 37.60 | 0.646 [0.620, 0.672] | 3.679 [3.621, 3.965] | 37.5 | 110.2 | ok |
| gdal-raster | 69.94 | 1.200 [1.170, 1.218] | 6.863 [6.794, 7.037] | 69.9 | 171.2 | ok |
| terrio | 41.53 | 0.711 [0.691, 0.743] | 4.099 [3.976, 4.276] | 41.4 | 96.7 | ok |
| controlledburn-rs | 38.39 | 0.660 [0.640, 0.684] | 3.769 [3.691, 3.956] | 38.3 | 286.8 | ok |
| burnscars | 38.70 | 0.670 [0.647, 0.676] | 3.792 [3.724, 3.984] | 38.6 | 287.8 | ok |
| exactcover | 37.04 | 0.637 [0.624, 0.659] | 3.699 [3.524, 3.788] | 37.0 | 288.3 | ok |
| geos-grid | 42.55 | 0.728 [0.709, 0.751] | 4.188 [4.070, 4.330] | 42.4 | 91.3 | ok |
| duck-spatial | 539.43 | 9.255 [8.940, 9.473] | 52.693 [51.962, 54.025] | 539.3 | 361.5 | ok |
| prefix-direct | 39.93 | 0.683 [0.672, 0.701] | 3.926 [3.775, 4.060] | 39.9 | 291.5 | ok |
| prefix-map (P) | 7.24 | 0.123 [0.120, 0.129] | 0.710 [0.696, 0.732] | 7.2 | 266.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 313.83 | 8.50 | skarve | 7 | 7 | 313.96 |
| skarve-skv | 313.83 | 8.50 | exactcover | 12 | 12 | 37.42 |
| prefix-map | 78.25 | 32.44 | skarve | 2 | 2 | 587.21 |
| prefix-map | 78.25 | 32.44 | exactcover | 3 | 3 | 310.66 |
| prefix-map | 78.25 | 32.44 | prefix-direct | 3 | 3 | 345.51 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.15 | — | 2.296 [2.248, 2.435] | 130.5 | 94.9 | ok |
| skarve-skv (P) | 20.97 | 0.435 [0.411, 0.445] | — | 32.8 | 60.0 | ok |
| exact-feature | 79.00 | 1.661 [1.585, 1.699] | 3.768 [3.707, 3.931] | 79.1 | 124.7 | ok |
| exact-raster | 56.71 | 1.178 [1.162, 1.240] | 2.694 [2.641, 2.831] | 84.3 | 144.3 | ok |
| gdal-feature | 72.17 | 1.513 [1.424, 1.560] | 3.476 [3.396, 3.544] | 72.5 | 134.9 | ok |
| gdal-raster | 68.19 | 1.421 [1.324, 1.453] | 3.262 [3.082, 3.327] | 131.1 | 180.1 | ok |
| terrio | 29.63 | 0.621 [0.563, 0.701] | 1.420 [1.324, 1.590] | 73.3 | 138.6 | ok |
| controlledburn-rs | 34.09 | 0.707 [0.690, 0.775] | 1.619 [1.597, 1.755] | 73.0 | 380.7 | ok |
| burnscars | 34.35 | 0.715 [0.690, 0.745] | 1.653 [1.563, 1.702] | 75.0 | 378.2 | ok |
| exactcover | 32.94 | 0.711 [0.650, 0.744] | 1.611 [1.557, 1.703] | 71.5 | 377.7 | ok |
| geos-grid | 33.50 | 0.708 [0.668, 0.751] | 1.600 [1.533, 1.694] | 99.3 | 163.5 | ok |
| duck-spatial | 1,267.64 | 26.381 [25.079, 27.307] | 60.581 [59.845, 61.989] | 1,308.9 | 522.3 | ok |
| prefix-direct | 50.45 | 1.058 [0.991, 1.127] | 2.424 [2.378, 2.482] | 83.2 | 403.1 | ok |
| prefix-map (P) | 18.06 | 0.374 [0.362, 0.397] | 0.861 [0.842, 0.882] | 18.1 | 303.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 180.21 | 8.50 | skarve | 7 | 7 | 183.70 |
| skarve-skv | 180.21 | 8.50 | terrio | 21 | none | -56.29 |
| prefix-map | 80.77 | 32.44 | skarve | 3 | 3 | 319.01 |
| prefix-map | 80.77 | 32.44 | terrio | 7 | 6 | 79.02 |
| prefix-map | 80.77 | 32.44 | prefix-direct | 3 | 3 | 355.10 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.59 | — | 2.615 [2.592, 2.684] | 73.6 | 76.3 | ok |
| skarve-skv (P) | 27.77 | 0.382 [0.373, 0.386] | — | 27.7 | 56.3 | ok |
| exact-feature | 79.73 | 1.084 [1.071, 1.091] | 2.812 [2.775, 2.905] | 79.5 | 119.4 | ok |
| exact-raster | 70.31 | 0.949 [0.918, 0.970] | 2.486 [2.435, 2.564] | 70.3 | 136.5 | ok |
| gdal-feature | 73.06 | 0.995 [0.946, 1.016] | 2.584 [2.533, 2.736] | 73.0 | 120.0 | ok |
| gdal-raster | 90.06 | 1.236 [1.191, 1.259] | 3.247 [3.198, 3.300] | 90.0 | 172.4 | ok |
| terrio | 49.20 | 0.676 [0.645, 0.689] | 1.758 [1.686, 1.891] | 49.2 | 128.1 | ok |
| controlledburn-rs | 64.90 | 0.876 [0.839, 0.906] | 2.313 [2.256, 2.366] | 64.8 | 367.7 | ok |
| burnscars | 66.86 | 0.898 [0.876, 0.927] | 2.390 [2.288, 2.423] | 66.8 | 367.9 | ok |
| exactcover | 63.89 | 0.869 [0.830, 0.891] | 2.283 [2.225, 2.363] | 63.9 | 368.0 | ok |
| geos-grid | 63.72 | 0.872 [0.848, 0.940] | 2.281 [2.173, 2.437] | 63.7 | 147.9 | ok |
| duck-spatial | 1,259.18 | 16.948 [16.719, 17.395] | 44.585 [43.778, 45.604] | 1,258.9 | 428.8 | ok |
| prefix-direct | 77.83 | 1.050 [1.018, 1.088] | 2.817 [2.656, 2.909] | 77.3 | 397.5 | ok |
| prefix-map (P) | 17.94 | 0.243 [0.232, 0.248] | 0.638 [0.624, 0.650] | 17.9 | 303.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 313.83 | 8.50 | skarve | 7 | 7 | 290.68 |
| skarve-skv | 313.83 | 8.50 | terrio | 15 | none | -10.73 |
| prefix-map | 78.25 | 32.44 | skarve | 2 | 2 | 657.98 |
| prefix-map | 78.25 | 32.44 | terrio | 3 | 3 | 356.57 |
| prefix-map | 78.25 | 32.44 | prefix-direct | 2 | 2 | 702.21 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 18.59 | — | 1.012 [0.977, 1.073] | 39.4 | 60.5 | ok |
| skarve-skv (P) | 18.59 | 0.988 [0.932, 1.023] | — | 37.9 | 62.9 | ok |
| exact-feature | 34.75 | 1.862 [1.764, 1.924] | 1.872 [1.801, 1.935] | 34.8 | 95.7 | ok |
| exact-raster | 32.56 | 1.741 [1.634, 1.838] | 1.769 [1.668, 1.821] | 32.5 | 98.3 | ok |
| gdal-feature | 22.90 | 1.204 [1.149, 1.240] | 1.225 [1.201, 1.265] | 22.9 | 93.7 | ok |
| gdal-raster | 22.40 | 1.200 [1.137, 1.232] | 1.215 [1.161, 1.229] | 22.4 | 96.4 | ok |
| terrio | 27.66 | 1.479 [1.431, 1.548] | 1.488 [1.459, 1.564] | 96.9 | 94.1 | ok |
| controlledburn-rs | 12.98 | 0.686 [0.635, 0.720] | 0.703 [0.637, 0.724] | 17.2 | 274.2 | ok |
| burnscars | 13.74 | 0.736 [0.676, 0.752] | 0.745 [0.718, 0.773] | 20.4 | 273.9 | ok |
| exactcover | 12.32 | 0.663 [0.634, 0.686] | 0.676 [0.654, 0.770] | 20.0 | 275.0 | ok |
| geos-grid | 10.80 | 0.580 [0.557, 0.597] | 0.584 [0.570, 0.596] | 30.5 | 74.7 | ok |
| duck-spatial | 721.42 | 38.769 [36.570, 40.042] | 39.132 [37.915, 40.170] | 724.8 | 413.2 | ok |
| prefix-direct | 23.07 | 1.232 [1.196, 1.278] | 1.256 [1.221, 1.277] | 23.1 | 296.3 | ok |
| prefix-map (P) | 21.35 | 1.121 [1.108, 1.191] | 1.146 [1.122, 1.192] | 21.4 | 280.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.69 | 0.12 | skarve | 784 | 5 | -4.21 |
| skarve-skv | 5.69 | 0.12 | geos-grid | no finite | none | -111.17 |
| prefix-map | 8.24 | 0.40 | skarve | no finite | none | -38.52 |
| prefix-map | 8.24 | 0.40 | geos-grid | no finite | none | -145.48 |
| prefix-map | 8.24 | 0.40 | prefix-direct | 5 | 3 | 28.53 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.42 | — | 0.962 [0.936, 0.978] | 34.4 | 56.6 | ok |
| skarve-skv (P) | 35.96 | 1.039 [1.023, 1.068] | — | 35.9 | 57.7 | ok |
| exact-feature | 35.95 | 1.036 [1.012, 1.063] | 0.989 [0.978, 1.059] | 35.9 | 95.5 | ok |
| exact-raster | 34.08 | 0.986 [0.957, 1.008] | 0.935 [0.918, 0.955] | 34.0 | 98.3 | ok |
| gdal-feature | 23.34 | 0.674 [0.662, 0.698] | 0.648 [0.637, 0.653] | 23.3 | 93.6 | ok |
| gdal-raster | 23.72 | 0.684 [0.657, 0.737] | 0.645 [0.636, 0.721] | 23.7 | 96.4 | ok |
| terrio | 67.33 | 1.954 [1.892, 2.041] | 1.833 [1.813, 1.995] | 67.3 | 85.9 | ok |
| controlledburn-rs | 15.79 | 0.458 [0.447, 0.488] | 0.442 [0.426, 0.484] | 15.8 | 272.9 | ok |
| burnscars | 15.63 | 0.452 [0.436, 0.466] | 0.433 [0.425, 0.450] | 15.6 | 273.1 | ok |
| exactcover | 18.36 | 0.539 [0.508, 0.550] | 0.510 [0.490, 0.529] | 18.3 | 272.9 | ok |
| geos-grid | 21.87 | 0.636 [0.611, 0.648] | 0.600 [0.590, 0.617] | 21.8 | 74.0 | ok |
| duck-spatial | 735.14 | 21.380 [20.832, 21.832] | 20.356 [20.083, 21.271] | 735.0 | 352.6 | ok |
| prefix-direct | 25.04 | 0.742 [0.689, 0.750] | 0.693 [0.673, 0.728] | 25.0 | 296.6 | ok |
| prefix-map (P) | 22.99 | 0.659 [0.645, 0.700] | 0.635 [0.614, 0.664] | 23.0 | 280.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.39 | 0.12 | skarve | no finite | none | -22.36 |
| skarve-skv | 5.39 | 0.12 | burnscars | no finite | none | -268.88 |
| prefix-map | 8.11 | 0.40 | skarve | 1 | 1 | 142.28 |
| prefix-map | 8.11 | 0.40 | burnscars | no finite | none | -104.24 |
| prefix-map | 8.11 | 0.40 | prefix-direct | 4 | 4 | 38.04 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 88.11 | — | 5.330 [5.127, 5.511] | 315.0 | 111.5 | ok |
| skarve-skv (P) | 16.76 | 0.188 [0.181, 0.195] | — | 49.7 | 62.0 | ok |
| exact-feature | 200.41 | 2.256 [2.182, 2.328] | 11.961 [11.566, 12.852] | 201.5 | 135.6 | ok |
| exact-raster | 165.91 | 1.871 [1.818, 1.926] | 9.930 [9.721, 10.599] | 194.2 | 164.5 | ok |
| gdal-feature | 135.48 | 1.520 [1.498, 1.575] | 8.114 [7.836, 8.543] | 137.0 | 140.2 | ok |
| gdal-raster | 142.89 | 1.595 [1.574, 1.658] | 8.711 [8.143, 9.048] | 213.5 | 180.8 | ok |
| terrio | 32.24 | 0.375 [0.348, 0.411] | 2.036 [1.827, 2.315] | 85.9 | 155.1 | ok |
| controlledburn-rs | 56.99 | 0.647 [0.631, 0.674] | 3.448 [3.238, 3.666] | 138.4 | 378.5 | ok |
| burnscars | 55.14 | 0.626 [0.596, 0.636] | 3.328 [3.115, 3.452] | 148.4 | 372.3 | ok |
| exactcover | 49.31 | 0.546 [0.539, 0.573] | 2.955 [2.753, 3.159] | 123.8 | 372.3 | ok |
| geos-grid | 83.39 | 0.938 [0.896, 0.969] | 4.954 [4.759, 5.238] | 260.2 | 158.2 | ok |
| duck-spatial | 3,916.10 | 44.414 [43.569, 45.387] | 233.395 [227.709, 248.169] | 3,974.2 | 491.6 | ok |
| prefix-direct | 90.36 | 1.017 [0.997, 1.039] | 5.393 [5.208, 5.570] | 149.3 | 405.2 | ok |
| prefix-map (P) | 37.23 | 0.424 [0.417, 0.441] | 2.247 [2.176, 2.504] | 37.2 | 323.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 180.21 | 8.50 | skarve | 3 | 3 | 755.37 |
| skarve-skv | 180.21 | 8.50 | terrio | 12 | 11 | 47.29 |
| prefix-map | 80.77 | 32.44 | skarve | 2 | 2 | 573.34 |
| prefix-map | 80.77 | 32.44 | terrio | no finite | none | -134.74 |
| prefix-map | 80.77 | 32.44 | prefix-direct | 2 | 2 | 591.23 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 78.74 | — | 2.057 [2.000, 2.100] | 78.7 | 80.8 | ok |
| skarve-skv (P) | 38.28 | 0.486 [0.476, 0.500] | — | 38.2 | 55.3 | ok |
| exact-feature | 192.54 | 2.444 [2.417, 2.571] | 5.095 [4.971, 5.146] | 192.5 | 122.5 | ok |
| exact-raster | 180.08 | 2.318 [2.215, 2.362] | 4.696 [4.607, 4.831] | 180.0 | 139.6 | ok |
| gdal-feature | 129.87 | 1.649 [1.608, 1.674] | 3.385 [3.348, 3.413] | 129.8 | 120.3 | ok |
| gdal-raster | 156.72 | 1.976 [1.938, 2.029] | 4.071 [4.035, 4.122] | 156.6 | 172.9 | ok |
| terrio | 61.02 | 0.784 [0.755, 0.812] | 1.624 [1.563, 1.676] | 60.8 | 144.6 | ok |
| controlledburn-rs | 84.11 | 1.068 [1.036, 1.098] | 2.196 [2.147, 2.244] | 84.0 | 364.0 | ok |
| burnscars | 90.27 | 1.152 [1.109, 1.183] | 2.348 [2.315, 2.432] | 90.2 | 364.2 | ok |
| exactcover | 72.92 | 0.926 [0.899, 0.957] | 1.917 [1.878, 1.937] | 72.9 | 364.1 | ok |
| geos-grid | 148.97 | 1.906 [1.893, 1.929] | 3.894 [3.815, 3.992] | 148.9 | 149.9 | ok |
| duck-spatial | 3,865.64 | 49.853 [48.659, 50.558] | 101.875 [100.027, 103.419] | 3,865.2 | 432.1 | ok |
| prefix-direct | 96.70 | 1.258 [1.214, 1.355] | 2.587 [2.487, 2.746] | 96.6 | 397.3 | ok |
| prefix-map (P) | 35.78 | 0.455 [0.446, 0.471] | 0.936 [0.925, 0.954] | 35.7 | 323.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 313.83 | 8.50 | skarve | 8 | 8 | 207.97 |
| skarve-skv | 313.83 | 8.50 | terrio | 14 | 13 | 1.95 |
| prefix-map | 78.25 | 32.44 | skarve | 2 | 2 | 474.10 |
| prefix-map | 78.25 | 32.44 | terrio | 4 | 3 | 268.08 |
| prefix-map | 78.25 | 32.44 | prefix-direct | 2 | 2 | 748.12 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.53 | — | 1.513 [1.473, 1.632] | 73.7 | 91.4 | ok |
| skarve-skv (P) | 15.17 | 0.661 [0.613, 0.679] | — | 46.8 | 63.7 | ok |
| exact-feature | 166.65 | 7.208 [6.928, 7.518] | 11.051 [10.573, 11.644] | 170.1 | 134.5 | ok |
| exact-raster | 128.42 | 5.477 [5.266, 5.737] | 8.426 [8.115, 8.763] | 146.4 | 147.4 | ok |
| gdal-feature | 60.99 | 2.625 [2.467, 2.671] | 3.986 [3.753, 4.196] | 67.1 | 125.5 | ok |
| gdal-raster | 52.66 | 2.262 [2.162, 2.472] | 3.496 [3.367, 3.691] | 105.8 | 167.4 | ok |
| terrio | 39.58 | 1.732 [1.657, 1.802] | 2.606 [2.519, 2.718] | 121.1 | 166.4 | ok |
| controlledburn-rs | 55.25 | 2.412 [2.265, 2.518] | 3.693 [3.577, 3.829] | 120.4 | 404.9 | ok |
| burnscars | 52.33 | 2.276 [2.135, 2.389] | 3.483 [3.388, 3.594] | 130.7 | 394.3 | ok |
| exactcover | 43.58 | 1.831 [1.747, 2.023] | 2.854 [2.750, 3.036] | 91.8 | 393.3 | ok |
| geos-grid | 39.89 | 1.749 [1.614, 1.817] | 2.642 [2.578, 2.722] | 86.9 | 194.2 | ok |
| duck-spatial | 1,133.81 | 48.208 [46.417, 50.657] | 75.188 [71.822, 77.771] | 1,173.9 | 521.9 | ok |
| prefix-direct | 86.13 | 3.683 [3.527, 3.952] | 5.611 [5.487, 5.991] | 116.5 | 435.5 | ok |
| prefix-map (P) | 42.15 | 1.787 [1.705, 1.880] | 2.773 [2.662, 2.877] | 42.2 | 335.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 51.25 | 2.21 | skarve | 7 | 7 | 55.41 |
| skarve-skv | 51.25 | 2.21 | terrio | 3 | 3 | 270.99 |
| prefix-map | 77.38 | 40.11 | skarve | no finite | none | -319.79 |
| prefix-map | 77.38 | 40.11 | terrio | no finite | none | -104.21 |
| prefix-map | 77.38 | 40.11 | prefix-direct | 2 | 2 | 497.36 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 43.89 | — | 1.404 [1.392, 1.459] | 43.9 | 74.3 | ok |
| skarve-skv (P) | 31.05 | 0.712 [0.686, 0.718] | — | 31.0 | 56.9 | ok |
| exact-feature | 153.05 | 3.494 [3.406, 3.602] | 4.920 [4.867, 5.028] | 152.9 | 122.7 | ok |
| exact-raster | 142.67 | 3.251 [3.121, 3.402] | 4.603 [4.482, 4.731] | 142.6 | 147.3 | ok |
| gdal-feature | 37.64 | 0.855 [0.829, 0.863] | 1.193 [1.170, 1.251] | 37.6 | 120.1 | ok |
| gdal-raster | 78.21 | 1.782 [1.331, 1.913] | 2.514 [2.394, 2.664] | 78.2 | 187.1 | ok |
| terrio | 82.90 | 1.876 [1.823, 1.934] | 2.692 [2.539, 2.753] | 82.8 | 143.8 | ok |
| controlledburn-rs | 87.50 | 1.978 [1.938, 1.997] | 2.809 [2.750, 2.904] | 87.4 | 382.9 | ok |
| burnscars | 101.78 | 2.319 [2.280, 2.376] | 3.284 [3.201, 3.384] | 101.8 | 382.1 | ok |
| exactcover | 69.34 | 1.584 [1.486, 1.633] | 2.219 [2.140, 2.321] | 69.3 | 382.5 | ok |
| geos-grid | 67.81 | 1.569 [1.258, 1.609] | 2.188 [1.869, 2.272] | 67.7 | 163.9 | ok |
| duck-spatial | 1,131.49 | 25.473 [25.004, 26.320] | 36.510 [35.484, 37.152] | 1,131.3 | 470.5 | ok |
| prefix-direct | 98.09 | 2.199 [2.141, 2.246] | 3.140 [3.064, 3.203] | 97.9 | 423.1 | ok |
| prefix-map (P) | 42.42 | 0.970 [0.945, 0.980] | 1.365 [1.346, 1.408] | 42.3 | 334.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 94.59 | 2.21 | skarve | 8 | 8 | 97.11 |
| skarve-skv | 94.59 | 2.21 | gdal-feature | 15 | none | -4.47 |
| prefix-map | 81.20 | 40.11 | skarve | 56 | none | -40.05 |
| prefix-map | 81.20 | 40.11 | gdal-feature | no finite | none | -141.64 |
| prefix-map | 81.20 | 40.11 | prefix-direct | 2 | 2 | 622.77 |

## Additional sum algorithms · [gha-52071282322-161006477066](https://github.com/FlorentCf/skarve/actions/runs/52071282322/job/161006477066)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • AMD EPYC 7763 64-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/0e772e5e605dc8ffdde202d8ae8ae969975e273f)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 29.07 | — | 10.948 [10.103, 11.360] | 29.5 | 56.9 | ok |
| skarve-skv (P) | 2.66 | 0.091 [0.088, 0.099] | — | 3.0 | 50.8 | ok |
| exact-feature | 12.97 | 0.447 [0.440, 0.452] | 4.857 [4.789, 5.010] | 13.0 | 97.8 | ok |
| exact-raster | 22.59 | 0.777 [0.736, 0.891] | 8.468 [7.951, 9.757] | 65.4 | 142.2 | ok |
| gdal-feature | 12.96 | 0.445 [0.443, 0.451] | 4.919 [4.496, 5.041] | 13.0 | 97.2 | ok |
| gdal-raster | 50.96 | 1.749 [1.725, 1.839] | 19.094 [17.671, 20.377] | 153.5 | 178.6 | ok |
| terrio | 11.30 | 0.390 [0.382, 0.424] | 4.229 [3.864, 4.385] | 13.5 | 80.4 | ok |
| controlledburn-rs | 13.29 | 0.457 [0.447, 0.504] | 4.983 [4.622, 5.486] | 13.3 | 263.0 | ok |
| burnscars | 13.01 | 0.447 [0.438, 0.460] | 4.829 [4.497, 5.096] | 13.0 | 262.8 | ok |
| exactcover | 13.21 | 0.454 [0.447, 0.461] | 4.926 [4.567, 5.026] | 13.2 | 262.8 | ok |
| geos-grid | 12.63 | 0.433 [0.429, 0.437] | 4.760 [4.392, 4.828] | 13.2 | 75.4 | ok |
| duck-spatial | 30.37 | 1.041 [1.014, 1.056] | 11.365 [10.518, 11.820] | 34.1 | 315.7 | ok |
| prefix-direct | 13.52 | 0.466 [0.455, 0.470] | 5.078 [5.005, 5.220] | 13.5 | 263.8 | ok |
| prefix-map (P) | 3.92 | 0.134 [0.125, 0.136] | 1.465 [1.046, 1.520] | 3.9 | 246.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 258.09 | 8.50 | skarve | 10 | 10 | 86.27 |
| skarve-skv | 258.09 | 8.50 | terrio | 30 | none | -143.39 |
| prefix-map | 108.11 | 32.44 | skarve | 5 | 5 | 225.04 |
| prefix-map | 108.11 | 32.44 | terrio | 15 | none | -4.61 |
| prefix-map | 108.11 | 32.44 | prefix-direct | 12 | 11 | 23.31 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.95 | — | 12.234 [11.624, 12.636] | 28.9 | 63.2 | ok |
| skarve-skv (P) | 2.36 | 0.082 [0.079, 0.086] | — | 2.3 | 51.4 | ok |
| exact-feature | 12.99 | 0.448 [0.445, 0.452] | 5.530 [5.229, 5.651] | 12.9 | 97.6 | ok |
| exact-raster | 54.52 | 1.737 [1.440, 1.945] | 19.939 [17.614, 24.027] | 54.5 | 134.1 | ok |
| gdal-feature | 13.07 | 0.452 [0.447, 0.454] | 5.569 [5.204, 5.715] | 13.1 | 97.3 | ok |
| gdal-raster | 87.01 | 3.008 [2.872, 3.051] | 36.543 [35.021, 37.418] | 87.0 | 170.3 | ok |
| terrio | 10.53 | 0.364 [0.361, 0.368] | 4.481 [4.252, 4.613] | 10.5 | 80.1 | ok |
| controlledburn-rs | 13.34 | 0.462 [0.451, 0.464] | 5.657 [5.290, 5.792] | 13.3 | 262.8 | ok |
| burnscars | 13.25 | 0.460 [0.446, 0.463] | 5.614 [5.317, 5.743] | 13.2 | 263.0 | ok |
| exactcover | 13.26 | 0.458 [0.454, 0.460] | 5.642 [5.352, 5.750] | 13.2 | 263.0 | ok |
| geos-grid | 12.33 | 0.426 [0.421, 0.427] | 5.283 [4.956, 5.334] | 12.3 | 75.3 | ok |
| duck-spatial | 29.93 | 1.031 [1.001, 1.049] | 12.636 [11.905, 13.011] | 29.9 | 317.9 | ok |
| prefix-direct | 13.50 | 0.465 [0.459, 0.471] | 5.754 [5.442, 5.932] | 13.5 | 264.1 | ok |
| prefix-map (P) | 3.90 | 0.133 [0.128, 0.138] | 1.611 [1.541, 1.707] | 3.9 | 246.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 424.85 | 8.50 | skarve | 16 | none | -74.90 |
| skarve-skv | 424.85 | 8.50 | terrio | 53 | none | -315.89 |
| prefix-map | 108.93 | 32.44 | skarve | 5 | 5 | 221.90 |
| prefix-map | 108.93 | 32.44 | terrio | 17 | none | -19.10 |
| prefix-map | 108.93 | 32.44 | prefix-direct | 12 | 11 | 19.17 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 96.16 | — | 15.820 [15.714, 15.981] | 96.6 | 67.8 | ok |
| skarve-skv (P) | 6.07 | 0.063 [0.063, 0.064] | — | 6.5 | 51.2 | ok |
| exact-feature | 28.99 | 0.301 [0.295, 0.324] | 4.777 [4.725, 5.127] | 55.9 | 129.7 | ok |
| exact-raster | 29.52 | 0.309 [0.302, 0.337] | 4.818 [4.759, 5.260] | 73.7 | 151.6 | ok |
| gdal-feature | 27.64 | 0.287 [0.283, 0.302] | 4.584 [4.471, 4.754] | 54.7 | 132.8 | ok |
| gdal-raster | 62.20 | 0.645 [0.632, 0.652] | 10.273 [10.168, 10.340] | 171.4 | 180.1 | ok |
| terrio | 28.21 | 0.293 [0.288, 0.309] | 4.622 [4.560, 4.871] | 39.2 | 109.8 | ok |
| controlledburn-rs | 26.05 | 0.271 [0.264, 0.287] | 4.318 [4.158, 4.521] | 52.9 | 291.1 | ok |
| burnscars | 25.76 | 0.268 [0.262, 0.270] | 4.242 [4.147, 4.268] | 51.9 | 294.9 | ok |
| exactcover | 28.59 | 0.299 [0.287, 0.310] | 4.701 [4.581, 4.904] | 54.3 | 295.3 | ok |
| geos-grid | 30.56 | 0.315 [0.313, 0.320] | 5.026 [4.910, 5.107] | 83.9 | 106.3 | ok |
| duck-spatial | 110.96 | 1.147 [1.134, 1.222] | 18.144 [17.845, 19.331] | 141.0 | 357.1 | ok |
| prefix-direct | 29.15 | 0.305 [0.295, 0.310] | 4.798 [4.674, 5.033] | 55.2 | 292.1 | ok |
| prefix-map (P) | 4.15 | 0.043 [0.043, 0.044] | 0.682 [0.673, 0.705] | 4.2 | 254.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 258.09 | 8.50 | skarve | 3 | 3 | 919.83 |
| skarve-skv | 258.09 | 8.50 | burnscars | 14 | 13 | 2.86 |
| prefix-map | 108.11 | 32.44 | skarve | 2 | 2 | 1,093.73 |
| prefix-map | 108.11 | 32.44 | burnscars | 6 | 5 | 176.76 |
| prefix-map | 108.11 | 32.44 | prefix-direct | 5 | 5 | 220.38 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 94.07 | — | 15.818 [15.439, 15.924] | 94.0 | 68.0 | ok |
| skarve-skv (P) | 5.94 | 0.063 [0.063, 0.065] | — | 5.9 | 51.7 | ok |
| exact-feature | 46.97 | 0.499 [0.498, 0.505] | 7.928 [7.856, 7.988] | 46.9 | 111.8 | ok |
| exact-raster | 62.02 | 0.660 [0.653, 0.661] | 10.398 [10.364, 10.494] | 61.9 | 136.7 | ok |
| gdal-feature | 46.73 | 0.497 [0.495, 0.514] | 7.867 [7.761, 7.909] | 46.7 | 114.6 | ok |
| gdal-raster | 91.83 | 0.977 [0.969, 0.981] | 15.457 [14.963, 15.573] | 91.8 | 172.2 | ok |
| terrio | 38.04 | 0.405 [0.398, 0.419] | 6.379 [6.223, 6.494] | 38.0 | 97.8 | ok |
| controlledburn-rs | 45.97 | 0.488 [0.486, 0.492] | 7.734 [7.448, 7.757] | 45.9 | 279.0 | ok |
| burnscars | 45.82 | 0.488 [0.483, 0.491] | 7.688 [7.358, 7.794] | 45.8 | 279.4 | ok |
| exactcover | 45.43 | 0.483 [0.479, 0.484] | 7.619 [7.400, 7.673] | 45.4 | 281.4 | ok |
| geos-grid | 46.53 | 0.495 [0.484, 0.506] | 7.818 [7.373, 8.046] | 46.5 | 96.2 | ok |
| duck-spatial | 127.18 | 1.353 [1.337, 1.371] | 21.287 [20.773, 21.493] | 127.1 | 335.9 | ok |
| prefix-direct | 48.86 | 0.519 [0.518, 0.531] | 8.236 [8.150, 8.304] | 48.8 | 283.1 | ok |
| prefix-map (P) | 4.20 | 0.045 [0.044, 0.045] | 0.707 [0.689, 0.715] | 4.2 | 254.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 424.85 | 8.50 | skarve | 5 | 5 | 720.27 |
| skarve-skv | 424.85 | 8.50 | terrio | 14 | none | -5.11 |
| prefix-map | 108.93 | 32.44 | skarve | 2 | 2 | 1,059.48 |
| prefix-map | 108.93 | 32.44 | terrio | 4 | 4 | 334.10 |
| prefix-map | 108.93 | 32.44 | prefix-direct | 3 | 3 | 474.69 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 101.56 | — | 7.142 [7.102, 7.217] | 102.0 | 69.4 | ok |
| skarve-skv (P) | 14.22 | 0.140 [0.139, 0.141] | — | 15.8 | 54.3 | ok |
| exact-feature | 57.60 | 0.567 [0.560, 0.582] | 4.030 [4.001, 4.168] | 57.6 | 116.6 | ok |
| exact-raster | 38.51 | 0.379 [0.377, 0.385] | 2.726 [2.668, 2.740] | 82.8 | 143.6 | ok |
| gdal-feature | 51.06 | 0.503 [0.499, 0.535] | 3.622 [3.573, 3.807] | 51.1 | 119.3 | ok |
| gdal-raster | 67.53 | 0.661 [0.652, 0.677] | 4.722 [4.668, 4.879] | 168.1 | 179.0 | ok |
| terrio | 53.61 | 0.522 [0.482, 0.537] | 3.766 [3.413, 3.823] | 84.7 | 113.1 | ok |
| controlledburn-rs | 31.43 | 0.309 [0.304, 0.312] | 2.201 [2.169, 2.255] | 58.5 | 297.1 | ok |
| burnscars | 29.30 | 0.289 [0.282, 0.305] | 2.052 [2.028, 2.205] | 61.8 | 297.2 | ok |
| exactcover | 28.67 | 0.282 [0.279, 0.288] | 2.025 [1.982, 2.083] | 59.4 | 304.5 | ok |
| geos-grid | 30.36 | 0.299 [0.291, 0.306] | 2.116 [2.071, 2.191] | 80.9 | 109.7 | ok |
| duck-spatial | 888.53 | 8.720 [8.690, 8.793] | 62.452 [61.990, 62.966] | 927.7 | 405.2 | ok |
| prefix-direct | 33.38 | 0.329 [0.318, 0.332] | 2.353 [2.298, 2.369] | 59.9 | 300.7 | ok |
| prefix-map (P) | 9.33 | 0.092 [0.090, 0.095] | 0.657 [0.648, 0.676] | 9.3 | 265.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 258.09 | 8.50 | skarve | 3 | 3 | 878.90 |
| skarve-skv | 258.09 | 8.50 | exactcover | 18 | none | -66.81 |
| prefix-map | 108.11 | 32.44 | skarve | 2 | 2 | 1,089.05 |
| prefix-map | 108.11 | 32.44 | exactcover | 6 | 6 | 143.35 |
| prefix-map | 108.11 | 32.44 | prefix-direct | 5 | 5 | 199.16 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 99.88 | — | 6.873 [6.804, 6.979] | 99.8 | 69.6 | ok |
| skarve-skv (P) | 14.55 | 0.146 [0.143, 0.147] | — | 14.5 | 54.7 | ok |
| exact-feature | 58.47 | 0.584 [0.581, 0.593] | 4.016 [3.968, 4.143] | 58.5 | 107.0 | ok |
| exact-raster | 58.60 | 0.587 [0.581, 0.711] | 4.072 [4.008, 4.857] | 58.6 | 137.7 | ok |
| gdal-feature | 53.69 | 0.534 [0.515, 0.547] | 3.694 [3.554, 3.762] | 53.7 | 110.1 | ok |
| gdal-raster | 98.69 | 0.988 [0.978, 0.997] | 6.846 [6.723, 6.873] | 98.7 | 171.1 | ok |
| terrio | 65.35 | 0.656 [0.651, 0.667] | 4.527 [4.461, 4.566] | 65.1 | 96.6 | ok |
| controlledburn-rs | 52.57 | 0.524 [0.516, 0.533] | 3.619 [3.549, 3.654] | 52.5 | 285.7 | ok |
| burnscars | 52.95 | 0.529 [0.522, 0.533] | 3.630 [3.552, 3.718] | 52.9 | 286.7 | ok |
| exactcover | 50.63 | 0.507 [0.502, 0.511] | 3.460 [3.451, 3.516] | 50.6 | 286.8 | ok |
| geos-grid | 60.62 | 0.610 [0.604, 0.613] | 4.205 [4.121, 4.245] | 60.6 | 91.3 | ok |
| duck-spatial | 898.49 | 8.965 [8.951, 9.050] | 61.643 [60.999, 62.470] | 898.3 | 363.6 | ok |
| prefix-direct | 54.02 | 0.541 [0.531, 0.553] | 3.696 [3.641, 3.803] | 54.0 | 289.9 | ok |
| prefix-map (P) | 9.38 | 0.094 [0.093, 0.095] | 0.642 [0.638, 0.651] | 9.4 | 265.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 424.85 | 8.50 | skarve | 5 | 6 | 685.69 |
| skarve-skv | 424.85 | 8.50 | exactcover | 12 | 12 | 45.29 |
| prefix-map | 108.93 | 32.44 | skarve | 2 | 2 | 1,068.96 |
| prefix-map | 108.93 | 32.44 | exactcover | 3 | 3 | 428.56 |
| prefix-map | 108.93 | 32.44 | prefix-direct | 3 | 3 | 471.31 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.15 | — | 2.513 [2.463, 2.673] | 232.5 | 97.1 | ok |
| skarve-skv (P) | 32.46 | 0.398 [0.374, 0.406] | — | 52.1 | 59.1 | ok |
| exact-feature | 138.61 | 1.693 [1.631, 1.774] | 4.244 [4.199, 4.327] | 138.9 | 132.5 | ok |
| exact-raster | 95.58 | 1.168 [1.112, 1.210] | 2.955 [2.884, 3.041] | 139.5 | 144.2 | ok |
| gdal-feature | 111.06 | 1.358 [1.280, 1.430] | 3.406 [3.349, 3.567] | 111.6 | 127.5 | ok |
| gdal-raster | 105.99 | 1.296 [1.216, 1.330] | 3.255 [3.199, 3.293] | 207.6 | 180.0 | ok |
| terrio | 45.93 | 0.561 [0.536, 0.591] | 1.406 [1.394, 1.502] | 119.0 | 137.1 | ok |
| controlledburn-rs | 48.44 | 0.596 [0.559, 0.626] | 1.492 [1.474, 1.558] | 109.8 | 383.3 | ok |
| burnscars | 48.60 | 0.595 [0.564, 0.617] | 1.487 [1.462, 1.612] | 114.0 | 373.5 | ok |
| exactcover | 47.18 | 0.576 [0.553, 0.596] | 1.451 [1.435, 1.474] | 108.5 | 371.9 | ok |
| geos-grid | 54.19 | 0.674 [0.628, 0.698] | 1.670 [1.648, 1.764] | 168.3 | 157.2 | ok |
| duck-spatial | 2,226.18 | 27.085 [25.900, 28.218] | 68.418 [67.105, 69.354] | 2,283.5 | 511.3 | ok |
| prefix-direct | 69.65 | 0.857 [0.808, 0.892] | 2.143 [2.103, 2.204] | 119.4 | 402.7 | ok |
| prefix-map (P) | 24.38 | 0.300 [0.286, 0.310] | 0.750 [0.732, 0.764] | 24.4 | 302.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 258.09 | 8.50 | skarve | 6 | 6 | 403.89 |
| skarve-skv | 258.09 | 8.50 | terrio | 20 | none | -70.98 |
| prefix-map | 108.11 | 32.44 | skarve | 2 | 2 | 657.34 |
| prefix-map | 108.11 | 32.44 | terrio | 6 | 5 | 182.47 |
| prefix-map | 108.11 | 32.44 | prefix-direct | 3 | 3 | 483.67 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 128.77 | — | 2.913 [2.898, 2.930] | 128.7 | 77.3 | ok |
| skarve-skv (P) | 44.35 | 0.343 [0.341, 0.345] | — | 44.3 | 54.8 | ok |
| exact-feature | 140.24 | 1.087 [1.083, 1.107] | 3.174 [3.155, 3.223] | 140.2 | 119.2 | ok |
| exact-raster | 115.33 | 0.895 [0.885, 0.988] | 2.618 [2.578, 2.850] | 115.3 | 136.3 | ok |
| gdal-feature | 111.68 | 0.866 [0.858, 0.871] | 2.522 [2.494, 2.549] | 111.7 | 119.8 | ok |
| gdal-raster | 137.13 | 1.065 [1.059, 1.070] | 3.097 [3.088, 3.115] | 137.1 | 172.2 | ok |
| terrio | 81.92 | 0.633 [0.627, 0.648] | 1.856 [1.836, 1.886] | 81.9 | 127.3 | ok |
| controlledburn-rs | 92.37 | 0.717 [0.707, 0.727] | 2.083 [2.061, 2.121] | 92.2 | 366.6 | ok |
| burnscars | 95.79 | 0.742 [0.731, 0.751] | 2.160 [2.122, 2.203] | 95.7 | 366.9 | ok |
| exactcover | 90.22 | 0.698 [0.687, 0.714] | 2.049 [2.002, 2.075] | 90.2 | 366.6 | ok |
| geos-grid | 102.17 | 0.794 [0.788, 0.797] | 2.311 [2.295, 2.345] | 102.1 | 147.8 | ok |
| duck-spatial | 2,219.60 | 17.190 [17.108, 17.321] | 49.947 [49.788, 50.595] | 2,217.9 | 425.9 | ok |
| prefix-direct | 108.74 | 0.841 [0.806, 0.851] | 2.444 [2.324, 2.488] | 108.6 | 395.8 | ok |
| prefix-map (P) | 24.76 | 0.192 [0.191, 0.193] | 0.558 [0.556, 0.563] | 24.8 | 302.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 424.85 | 8.50 | skarve | 6 | 6 | 676.26 |
| skarve-skv | 424.85 | 8.50 | terrio | 12 | 12 | 70.63 |
| prefix-map | 108.93 | 32.44 | skarve | 2 | 2 | 1,246.46 |
| prefix-map | 108.93 | 32.44 | terrio | 2 | 2 | 640.83 |
| prefix-map | 108.93 | 32.44 | prefix-direct | 2 | 2 | 968.39 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 29.47 | — | 1.008 [0.871, 1.162] | 64.4 | 61.0 | ok |
| skarve-skv (P) | 29.06 | 0.992 [0.861, 1.149] | — | 63.1 | 62.2 | ok |
| exact-feature | 84.64 | 2.886 [2.592, 2.945] | 2.911 [2.546, 3.003] | 84.6 | 95.3 | ok |
| exact-raster | 61.45 | 2.122 [1.856, 2.133] | 2.104 [1.848, 2.176] | 61.5 | 98.1 | ok |
| gdal-feature | 36.39 | 1.257 [1.086, 1.273] | 1.261 [1.097, 1.289] | 36.4 | 93.6 | ok |
| gdal-raster | 35.09 | 1.189 [1.047, 1.218] | 1.199 [1.071, 1.238] | 35.1 | 96.5 | ok |
| terrio | 44.83 | 1.521 [1.355, 1.562] | 1.544 [1.366, 1.576] | 159.5 | 90.2 | ok |
| controlledburn-rs | 19.09 | 0.656 [0.584, 0.669] | 0.664 [0.581, 0.682] | 26.8 | 272.9 | ok |
| burnscars | 19.76 | 0.678 [0.593, 0.711] | 0.684 [0.598, 0.719] | 31.0 | 273.1 | ok |
| exactcover | 18.63 | 0.616 [0.579, 0.633] | 0.634 [0.549, 0.652] | 31.8 | 272.9 | ok |
| geos-grid | 17.29 | 0.582 [0.521, 0.599] | 0.592 [0.522, 0.609] | 51.6 | 74.9 | ok |
| duck-spatial | 1,152.26 | 38.918 [34.492, 39.968] | 39.701 [34.784, 40.570] | 1,158.5 | 401.4 | ok |
| prefix-direct | 33.65 | 1.160 [1.070, 1.185] | 1.161 [1.049, 1.215] | 33.7 | 294.5 | ok |
| prefix-map (P) | 31.88 | 1.077 [0.970, 1.106] | 1.087 [0.980, 1.116] | 31.9 | 278.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.68 | 0.12 | skarve | 19 | 5 | -5.19 |
| skarve-skv | 7.68 | 0.12 | geos-grid | no finite | none | -176.96 |
| prefix-map | 11.02 | 0.40 | skarve | no finite | none | -28.08 |
| prefix-map | 11.02 | 0.40 | geos-grid | no finite | none | -199.85 |
| prefix-map | 11.02 | 0.40 | prefix-direct | 7 | 4 | 21.85 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.78 | — | 0.959 [0.943, 0.965] | 51.8 | 55.9 | ok |
| skarve-skv (P) | 54.31 | 1.043 [1.036, 1.060] | — | 54.3 | 56.9 | ok |
| exact-feature | 83.11 | 1.596 [1.583, 1.624] | 1.530 [1.519, 1.578] | 83.0 | 95.3 | ok |
| exact-raster | 61.44 | 1.184 [1.173, 1.202] | 1.131 [1.121, 1.146] | 61.3 | 98.0 | ok |
| gdal-feature | 36.77 | 0.705 [0.700, 0.714] | 0.676 [0.668, 0.685] | 36.7 | 93.4 | ok |
| gdal-raster | 35.09 | 0.678 [0.668, 0.680] | 0.647 [0.636, 0.650] | 35.0 | 96.5 | ok |
| terrio | 102.56 | 1.976 [1.945, 1.991] | 1.894 [1.864, 1.914] | 102.4 | 85.9 | ok |
| controlledburn-rs | 22.52 | 0.435 [0.425, 0.453] | 0.415 [0.408, 0.434] | 22.5 | 271.8 | ok |
| burnscars | 22.41 | 0.433 [0.429, 0.435] | 0.412 [0.409, 0.418] | 22.4 | 272.2 | ok |
| exactcover | 23.71 | 0.458 [0.454, 0.468] | 0.436 [0.435, 0.454] | 23.7 | 271.9 | ok |
| geos-grid | 33.74 | 0.651 [0.640, 0.655] | 0.624 [0.616, 0.626] | 33.7 | 74.2 | ok |
| duck-spatial | 1,134.61 | 21.898 [21.784, 22.056] | 20.883 [20.720, 21.168] | 1,134.6 | 354.1 | ok |
| prefix-direct | 34.07 | 0.658 [0.645, 0.672] | 0.632 [0.622, 0.643] | 34.0 | 294.8 | ok |
| prefix-map (P) | 32.23 | 0.619 [0.613, 0.635] | 0.593 [0.584, 0.604] | 32.2 | 278.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.77 | 0.12 | skarve | no finite | none | -36.52 |
| skarve-skv | 7.77 | 0.12 | burnscars | no finite | none | -421.27 |
| prefix-map | 11.08 | 0.40 | skarve | 1 | 1 | 246.39 |
| prefix-map | 11.08 | 0.40 | burnscars | no finite | none | -138.35 |
| prefix-map | 11.08 | 0.40 | prefix-direct | 7 | 6 | 13.94 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 153.53 | — | 6.043 [5.775, 6.115] | 555.5 | 108.7 | ok |
| skarve-skv (P) | 25.74 | 0.165 [0.164, 0.173] | — | 84.2 | 61.9 | ok |
| exact-feature | 440.07 | 2.840 [2.771, 2.892] | 17.145 [16.041, 17.474] | 442.2 | 135.8 | ok |
| exact-raster | 290.96 | 1.885 [1.841, 1.906] | 11.394 [10.760, 11.563] | 335.9 | 162.8 | ok |
| gdal-feature | 220.97 | 1.422 [1.386, 1.463] | 8.593 [8.135, 8.702] | 224.3 | 142.9 | ok |
| gdal-raster | 218.34 | 1.415 [1.385, 1.430] | 8.572 [8.001, 8.689] | 327.2 | 180.2 | ok |
| terrio | 53.21 | 0.350 [0.326, 0.366] | 2.063 [1.921, 2.237] | 145.1 | 155.4 | ok |
| controlledburn-rs | 81.63 | 0.527 [0.516, 0.538] | 3.202 [2.992, 3.248] | 208.1 | 376.6 | ok |
| burnscars | 79.59 | 0.512 [0.505, 0.526] | 3.092 [3.015, 3.197] | 221.7 | 371.6 | ok |
| exactcover | 70.79 | 0.458 [0.447, 0.472] | 2.791 [2.596, 2.851] | 181.7 | 370.6 | ok |
| geos-grid | 132.38 | 0.866 [0.837, 0.873] | 5.157 [4.871, 5.273] | 428.2 | 157.9 | ok |
| duck-spatial | 6,887.33 | 44.683 [43.636, 45.137] | 267.413 [252.005, 273.641] | 6,988.2 | 490.7 | ok |
| prefix-direct | 123.73 | 0.795 [0.786, 0.813] | 4.807 [4.544, 4.928] | 216.0 | 404.5 | ok |
| prefix-map (P) | 50.04 | 0.322 [0.316, 0.334] | 1.931 [1.841, 2.001] | 50.0 | 322.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 258.09 | 8.50 | skarve | 3 | 2 | 1,417.43 |
| skarve-skv | 258.09 | 8.50 | terrio | 10 | 10 | 106.38 |
| prefix-map | 108.11 | 32.44 | skarve | 2 | 2 | 1,255.70 |
| prefix-map | 108.11 | 32.44 | terrio | 35 | none | -55.36 |
| prefix-map | 108.11 | 32.44 | prefix-direct | 2 | 2 | 844.83 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 137.77 | — | 2.253 [2.227, 2.267] | 137.7 | 81.6 | ok |
| skarve-skv (P) | 61.11 | 0.444 [0.441, 0.449] | — | 61.0 | 55.4 | ok |
| exact-feature | 430.61 | 3.130 [3.108, 3.145] | 7.044 [6.988, 7.094] | 430.6 | 122.2 | ok |
| exact-raster | 323.29 | 2.347 [2.297, 2.362] | 5.292 [5.184, 5.322] | 323.2 | 141.3 | ok |
| gdal-feature | 210.98 | 1.531 [1.523, 1.540] | 3.444 [3.432, 3.473] | 210.9 | 119.9 | ok |
| gdal-raster | 241.69 | 1.759 [1.738, 1.766] | 3.953 [3.923, 3.986] | 241.6 | 172.9 | ok |
| terrio | 102.47 | 0.744 [0.738, 0.769] | 1.662 [1.655, 1.730] | 102.4 | 144.5 | ok |
| controlledburn-rs | 119.48 | 0.867 [0.844, 0.879] | 1.951 [1.891, 1.971] | 119.4 | 362.8 | ok |
| burnscars | 127.17 | 0.923 [0.913, 0.933] | 2.081 [2.047, 2.097] | 127.1 | 362.9 | ok |
| exactcover | 103.08 | 0.747 [0.738, 0.756] | 1.674 [1.632, 1.709] | 103.0 | 362.8 | ok |
| geos-grid | 234.10 | 1.696 [1.678, 1.704] | 3.816 [3.794, 3.842] | 234.0 | 149.9 | ok |
| duck-spatial | 6,862.29 | 49.696 [49.528, 50.209] | 112.296 [110.988, 112.765] | 6,860.8 | 432.7 | ok |
| prefix-direct | 136.57 | 0.992 [0.972, 1.034] | 2.217 [2.178, 2.344] | 136.5 | 396.1 | ok |
| prefix-map (P) | 49.62 | 0.360 [0.354, 0.363] | 0.810 [0.799, 0.820] | 49.6 | 322.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 424.85 | 8.50 | skarve | 6 | 6 | 563.27 |
| skarve-skv | 424.85 | 8.50 | terrio | 11 | 11 | 117.47 |
| prefix-map | 108.93 | 32.44 | skarve | 2 | 2 | 1,039.05 |
| prefix-map | 108.93 | 32.44 | terrio | 3 | 2 | 593.24 |
| prefix-map | 108.93 | 32.44 | prefix-direct | 2 | 2 | 1,042.76 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 39.08 | — | 1.523 [1.496, 1.565] | 133.0 | 88.0 | ok |
| skarve-skv (P) | 25.34 | 0.657 [0.639, 0.669] | — | 81.3 | 64.4 | ok |
| exact-feature | 469.70 | 12.058 [11.828, 12.323] | 18.325 [18.119, 18.581] | 477.1 | 135.1 | ok |
| exact-raster | 273.46 | 7.014 [6.903, 7.106] | 10.732 [10.473, 10.909] | 301.9 | 147.6 | ok |
| gdal-feature | 100.13 | 2.582 [2.502, 2.643] | 3.938 [3.851, 4.026] | 111.2 | 125.5 | ok |
| gdal-raster | 77.44 | 1.992 [1.934, 2.046] | 3.045 [2.962, 3.099] | 162.8 | 167.7 | ok |
| terrio | 62.48 | 1.606 [1.570, 1.639] | 2.453 [2.413, 2.499] | 201.8 | 163.2 | ok |
| controlledburn-rs | 83.38 | 2.128 [2.103, 2.213] | 3.291 [3.225, 3.309] | 194.9 | 402.1 | ok |
| burnscars | 80.37 | 2.053 [2.015, 2.137] | 3.178 [3.099, 3.208] | 214.2 | 393.9 | ok |
| exactcover | 60.00 | 1.537 [1.504, 1.598] | 2.356 [2.340, 2.376] | 130.4 | 393.6 | ok |
| geos-grid | 58.26 | 1.507 [1.475, 1.625] | 2.315 [2.257, 2.428] | 129.5 | 194.9 | ok |
| duck-spatial | 2,129.81 | 54.811 [54.178, 55.661] | 83.802 [81.987, 84.764] | 2,190.6 | 513.1 | ok |
| prefix-direct | 120.82 | 3.096 [3.072, 3.129] | 4.757 [4.657, 4.814] | 166.7 | 432.6 | ok |
| prefix-map (P) | 57.78 | 1.486 [1.451, 1.502] | 2.280 [2.241, 2.296] | 57.8 | 333.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 82.38 | 2.21 | skarve | 6 | 7 | 93.78 |
| skarve-skv | 82.38 | 2.21 | geos-grid | 3 | 3 | 361.88 |
| prefix-map | 110.77 | 40.11 | skarve | no finite | none | -354.26 |
| prefix-map | 110.77 | 40.11 | geos-grid | 233 | none | -86.16 |
| prefix-map | 110.77 | 40.11 | prefix-direct | 2 | 2 | 708.62 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.64 | — | 1.428 [1.393, 1.434] | 73.6 | 74.6 | ok |
| skarve-skv (P) | 51.83 | 0.700 [0.698, 0.718] | — | 51.8 | 56.6 | ok |
| exact-feature | 443.39 | 5.994 [5.877, 6.031] | 8.537 [8.251, 8.644] | 443.3 | 122.2 | ok |
| exact-raster | 285.64 | 3.886 [3.866, 3.933] | 5.551 [5.418, 5.618] | 285.6 | 147.1 | ok |
| gdal-feature | 58.77 | 0.796 [0.789, 0.799] | 1.137 [1.100, 1.154] | 58.7 | 119.3 | ok |
| gdal-raster | 112.91 | 1.527 [1.503, 1.576] | 2.165 [2.071, 2.241] | 112.9 | 186.9 | ok |
| terrio | 132.59 | 1.772 [1.757, 1.852] | 2.558 [2.440, 2.591] | 132.4 | 141.8 | ok |
| controlledburn-rs | 130.05 | 1.767 [1.746, 1.791] | 2.505 [2.432, 2.532] | 129.9 | 381.5 | ok |
| burnscars | 156.31 | 2.104 [2.082, 2.134] | 3.019 [2.926, 3.056] | 156.3 | 380.9 | ok |
| exactcover | 99.49 | 1.341 [1.314, 1.373] | 1.900 [1.805, 1.950] | 99.5 | 380.8 | ok |
| geos-grid | 96.66 | 1.287 [1.090, 1.335] | 1.871 [1.509, 1.904] | 96.6 | 163.9 | ok |
| duck-spatial | 2,097.39 | 28.353 [28.115, 28.620] | 40.636 [39.168, 40.872] | 2,096.9 | 469.0 | ok |
| prefix-direct | 135.70 | 1.837 [1.815, 1.864] | 2.609 [2.485, 2.653] | 135.7 | 421.8 | ok |
| prefix-map (P) | 58.55 | 0.792 [0.781, 0.802] | 1.127 [1.104, 1.145] | 58.4 | 333.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 145.30 | 2.21 | skarve | 7 | 7 | 136.94 |
| skarve-skv | 145.30 | 2.21 | gdal-feature | 21 | none | -52.41 |
| prefix-map | 110.94 | 40.11 | skarve | 8 | 8 | 91.61 |
| prefix-map | 110.94 | 40.11 | gdal-feature | 505 | none | -97.74 |
| prefix-map | 110.94 | 40.11 | prefix-direct | 2 | 2 | 880.23 |

## Native command replicas · [gha-52083187143-161044508229](https://github.com/FlorentCf/skarve/actions/runs/52083187143/job/161044508229)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • INTEL(R) XEON(R) PLATINUM 8573C • CPUs [0, 1, 2, 3] · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/296ba40ee17bdb5a6b90209defe86501ec7192c6)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.57 | — | 8.971 [8.864, 9.352] | 23.8 | 17.0 | ok |
| skarve-skv (P) | 2.63 | 0.111 [0.107, 0.113] | — | 3.0 | 10.8 | ok |
| cpp-feature | 38.99 | 1.666 [1.638, 1.686] | 15.148 [14.495, 16.177] | 38.9 | 66.6 | ok |
| cpp-raster | 54.73 | 2.330 [2.308, 2.368] | 21.171 [20.562, 22.081] | 110.2 | 101.9 | ok |
| cpp-parallel | 55.55 | 2.373 [2.336, 2.403] | 21.400 [20.972, 22.346] | 114.7 | 101.9 | ok |
| cpp-parallel-small | 48.07 | 2.039 [1.941, 2.116] | 18.294 [17.793, 19.791] | 70.5 | 77.1 | ok |
| gdal-feature | 36.98 | 1.583 [1.553, 1.597] | 14.191 [14.040, 14.921] | 36.9 | 66.1 | ok |
| gdal-raster | 80.70 | 3.445 [3.395, 3.536] | 31.143 [30.422, 33.554] | 201.1 | 137.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 235.55 | 8.50 | skarve | 12 | 12 | 36.34 |
| skarve-skv | 235.55 | 8.50 | gdal-feature | 7 | 7 | 212.78 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.05 | — | 10.219 [9.933, 10.593] | 23.0 | 16.8 | ok |
| skarve-skv (P) | 2.29 | 0.098 [0.094, 0.101] | — | 2.2 | 10.7 | ok |
| cpp-feature | 37.95 | 1.652 [1.596, 1.700] | 16.891 [16.530, 17.512] | 37.9 | 66.7 | ok |
| cpp-raster | 82.96 | 3.599 [3.574, 3.683] | 36.831 [35.980, 38.126] | 82.9 | 98.3 | ok |
| cpp-parallel | 83.59 | 3.623 [3.602, 3.655] | 36.662 [36.169, 38.419] | 83.5 | 98.5 | ok |
| cpp-parallel-small | 52.56 | 2.278 [2.258, 2.305] | 23.434 [22.760, 23.934] | 52.5 | 74.4 | ok |
| gdal-feature | 36.59 | 1.581 [1.549, 1.635] | 16.345 [15.427, 16.683] | 36.5 | 66.1 | ok |
| gdal-raster | 99.04 | 4.310 [4.258, 4.358] | 43.896 [42.619, 45.659] | 99.0 | 134.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 380.97 | 8.50 | skarve | 19 | none | -111.22 |
| skarve-skv | 380.97 | 8.50 | gdal-feature | 12 | 12 | 66.12 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 68.33 | — | 12.549 [12.327, 12.648] | 68.6 | 25.2 | ok |
| skarve-skv (P) | 5.47 | 0.080 [0.079, 0.081] | — | 5.8 | 11.2 | ok |
| cpp-feature | 58.44 | 0.859 [0.844, 0.869] | 10.748 [10.547, 10.900] | 91.4 | 83.7 | ok |
| cpp-raster | 65.64 | 0.967 [0.950, 0.992] | 12.102 [11.884, 12.414] | 120.0 | 103.7 | ok |
| cpp-parallel | 67.01 | 0.978 [0.961, 0.997] | 12.277 [12.191, 12.386] | 125.9 | 101.9 | ok |
| cpp-parallel-small | 59.63 | 0.873 [0.849, 0.890] | 10.884 [10.620, 11.174] | 127.0 | 94.6 | ok |
| gdal-feature | 55.24 | 0.812 [0.796, 0.824] | 10.113 [9.983, 10.310] | 89.8 | 87.4 | ok |
| gdal-raster | 89.39 | 1.298 [1.293, 1.325] | 16.283 [16.126, 16.677] | 209.6 | 137.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 235.55 | 8.50 | skarve | 4 | 4 | 582.32 |
| skarve-skv | 235.55 | 8.50 | gdal-feature | 5 | 5 | 414.70 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.25 | — | 13.480 [13.280, 13.615] | 67.2 | 24.9 | ok |
| skarve-skv (P) | 5.01 | 0.074 [0.073, 0.075] | — | 4.9 | 11.0 | ok |
| cpp-feature | 74.38 | 1.107 [1.094, 1.130] | 14.871 [14.704, 15.076] | 74.3 | 77.9 | ok |
| cpp-raster | 93.20 | 1.384 [1.371, 1.400] | 18.598 [18.387, 18.776] | 93.1 | 100.1 | ok |
| cpp-parallel | 94.57 | 1.403 [1.387, 1.433] | 18.829 [18.604, 19.196] | 94.5 | 105.2 | ok |
| cpp-parallel-small | 78.38 | 1.167 [1.151, 1.179] | 15.561 [15.424, 15.855] | 78.3 | 84.2 | ok |
| gdal-feature | 73.20 | 1.088 [1.068, 1.099] | 14.491 [14.407, 14.923] | 73.1 | 81.3 | ok |
| gdal-raster | 107.88 | 1.612 [1.582, 1.625] | 21.516 [21.270, 21.923] | 107.8 | 134.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 380.97 | 8.50 | skarve | 7 | 7 | 428.72 |
| skarve-skv | 380.97 | 8.50 | gdal-feature | 6 | 6 | 503.44 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.04 | — | 2.341 [2.261, 2.667] | 190.8 | 44.6 | ok |
| skarve-skv (P) | 28.21 | 0.427 [0.375, 0.442] | — | 46.4 | 16.3 | ok |
| cpp-feature | 131.08 | 1.974 [1.827, 2.002] | 4.667 [4.437, 4.872] | 131.4 | 81.2 | ok |
| cpp-raster | 108.26 | 1.634 [1.495, 1.664] | 3.866 [3.654, 3.988] | 164.5 | 103.6 | ok |
| cpp-parallel | 109.63 | 1.650 [1.503, 1.691] | 3.933 [3.815, 4.019] | 169.4 | 103.6 | ok |
| cpp-parallel-small | 108.23 | 1.583 [1.473, 1.698] | 3.774 [3.538, 4.162] | 254.0 | 119.2 | ok |
| gdal-feature | 128.22 | 1.933 [1.795, 1.956] | 4.577 [4.320, 4.817] | 128.5 | 81.0 | ok |
| gdal-raster | 129.55 | 1.960 [1.774, 1.984] | 4.630 [4.367, 4.759] | 251.8 | 139.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 235.55 | 8.50 | skarve | 7 | 6 | 277.74 |
| skarve-skv | 235.55 | 8.50 | cpp-parallel-small | 3 | 3 | 793.72 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 94.09 | — | 2.614 [2.599, 2.624] | 94.0 | 30.8 | ok |
| skarve-skv (P) | 36.14 | 0.383 [0.381, 0.385] | — | 36.1 | 12.9 | ok |
| cpp-feature | 128.41 | 1.364 [1.352, 1.367] | 3.555 [3.549, 3.570] | 128.3 | 83.1 | ok |
| cpp-raster | 138.25 | 1.467 [1.458, 1.477] | 3.823 [3.815, 3.852] | 138.2 | 100.4 | ok |
| cpp-parallel | 138.87 | 1.471 [1.461, 1.482] | 3.837 [3.823, 3.856] | 138.8 | 100.6 | ok |
| cpp-parallel-small | 137.06 | 1.455 [1.441, 1.461] | 3.787 [3.780, 3.814] | 137.0 | 92.2 | ok |
| gdal-feature | 125.15 | 1.325 [1.319, 1.335] | 3.464 [3.454, 3.480] | 125.1 | 83.0 | ok |
| gdal-raster | 150.64 | 1.596 [1.580, 1.604] | 4.164 [4.154, 4.172] | 150.6 | 135.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 380.97 | 8.50 | skarve | 7 | 7 | 375.89 |
| skarve-skv | 380.97 | 8.50 | gdal-feature | 5 | 5 | 775.60 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 125.43 | — | 5.793 [5.608, 5.909] | 452.8 | 53.3 | ok |
| skarve-skv (P) | 21.89 | 0.173 [0.169, 0.178] | — | 72.6 | 17.5 | ok |
| cpp-feature | 226.80 | 1.817 [1.751, 1.837] | 10.429 [10.263, 10.478] | 227.8 | 84.2 | ok |
| cpp-raster | 197.17 | 1.572 [1.516, 1.595] | 9.006 [8.873, 9.084] | 253.2 | 103.8 | ok |
| cpp-parallel | 198.64 | 1.577 [1.530, 1.607] | 9.046 [8.955, 9.143] | 258.9 | 103.8 | ok |
| cpp-parallel-small | 141.83 | 1.128 [1.103, 1.150] | 6.471 [6.406, 6.682] | 404.5 | 120.9 | ok |
| gdal-feature | 230.07 | 1.849 [1.779, 1.871] | 10.533 [10.377, 10.692] | 231.0 | 83.8 | ok |
| gdal-raster | 220.88 | 1.754 [1.701, 1.793] | 10.060 [9.971, 10.200] | 344.3 | 139.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 235.55 | 8.50 | skarve | 3 | 3 | 1,122.79 |
| skarve-skv | 235.55 | 8.50 | cpp-parallel-small | 2 | 2 | 1,335.18 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 100.36 | — | 2.080 [2.067, 2.109] | 100.3 | 30.8 | ok |
| skarve-skv (P) | 48.27 | 0.481 [0.474, 0.484] | — | 48.2 | 12.6 | ok |
| cpp-feature | 215.92 | 2.153 [2.118, 2.173] | 4.473 [4.467, 4.517] | 215.8 | 82.5 | ok |
| cpp-raster | 224.57 | 2.236 [2.218, 2.247] | 4.659 [4.625, 4.678] | 224.5 | 101.7 | ok |
| cpp-parallel | 226.44 | 2.256 [2.230, 2.272] | 4.698 [4.671, 4.739] | 226.4 | 101.8 | ok |
| cpp-parallel-small | 226.13 | 2.255 [2.247, 2.265] | 4.681 [4.644, 4.729] | 226.1 | 93.3 | ok |
| gdal-feature | 212.92 | 2.120 [2.097, 2.154] | 4.417 [4.398, 4.457] | 212.8 | 82.2 | ok |
| gdal-raster | 240.61 | 2.399 [2.379, 2.412] | 4.984 [4.958, 5.017] | 240.5 | 136.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 380.97 | 8.50 | skarve | 8 | 8 | 305.87 |
| skarve-skv | 380.97 | 8.50 | gdal-feature | 3 | 3 | 1,772.61 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.57 | — | 5.748 [5.702, 5.790] | 73.9 | 26.3 | ok |
| skarve-skv (P) | 12.79 | 0.174 [0.173, 0.175] | — | 14.7 | 13.3 | ok |
| cpp-feature | 83.26 | 1.132 [1.120, 1.149] | 6.484 [6.453, 6.630] | 83.3 | 78.1 | ok |
| cpp-raster | 71.93 | 0.974 [0.967, 0.987] | 5.598 [5.554, 5.640] | 128.0 | 102.3 | ok |
| cpp-parallel | 72.63 | 0.986 [0.984, 0.997] | 5.665 [5.590, 5.754] | 132.7 | 102.1 | ok |
| cpp-parallel-small | 64.44 | 0.869 [0.831, 0.881] | 4.997 [4.811, 5.112] | 138.6 | 95.0 | ok |
| gdal-feature | 82.20 | 1.117 [1.108, 1.130] | 6.432 [6.374, 6.493] | 82.5 | 78.1 | ok |
| gdal-raster | 97.21 | 1.324 [1.314, 1.337] | 7.559 [7.478, 7.712] | 219.8 | 137.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 235.55 | 8.50 | skarve | 4 | 4 | 553.32 |
| skarve-skv | 235.55 | 8.50 | cpp-parallel-small | 5 | 5 | 433.38 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.84 | — | 5.806 [5.739, 5.931] | 72.8 | 26.1 | ok |
| skarve-skv (P) | 12.58 | 0.172 [0.169, 0.174] | — | 12.5 | 12.2 | ok |
| cpp-feature | 80.10 | 1.098 [1.091, 1.107] | 6.336 [6.312, 6.407] | 80.0 | 75.5 | ok |
| cpp-raster | 100.33 | 1.379 [1.369, 1.386] | 7.950 [7.872, 8.089] | 100.2 | 99.4 | ok |
| cpp-parallel | 100.88 | 1.376 [1.351, 1.402] | 8.013 [7.889, 8.174] | 100.8 | 99.7 | ok |
| cpp-parallel-small | 83.72 | 1.144 [1.135, 1.161] | 6.623 [6.564, 6.759] | 83.6 | 79.8 | ok |
| gdal-feature | 79.08 | 1.085 [1.069, 1.089] | 6.267 [6.214, 6.326] | 79.0 | 75.5 | ok |
| gdal-raster | 117.25 | 1.600 [1.586, 1.614] | 9.298 [9.185, 9.459] | 117.2 | 134.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 380.97 | 8.50 | skarve | 7 | 7 | 408.24 |
| skarve-skv | 380.97 | 8.50 | gdal-feature | 6 | 6 | 480.70 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.62 | — | 1.011 [0.995, 1.031] | 59.4 | 15.5 | ok |
| skarve-skv (P) | 26.47 | 0.989 [0.970, 1.005] | — | 57.8 | 15.6 | ok |
| cpp-feature | 54.52 | 2.052 [2.003, 2.065] | 2.061 [2.028, 2.096] | 54.3 | 64.4 | ok |
| cpp-raster | 55.77 | 2.096 [2.051, 2.123] | 2.131 [2.067, 2.155] | 55.6 | 68.2 | ok |
| cpp-parallel | 57.42 | 2.141 [2.123, 2.174] | 2.154 [2.141, 2.200] | 61.0 | 68.6 | ok |
| cpp-parallel-small | 57.08 | 2.143 [2.084, 2.153] | 2.159 [2.123, 2.195] | 60.7 | 68.6 | ok |
| gdal-feature | 52.85 | 1.981 [1.931, 2.020] | 1.991 [1.966, 2.037] | 52.8 | 64.0 | ok |
| gdal-raster | 53.81 | 2.033 [1.981, 2.047] | 2.034 [1.994, 2.079] | 53.7 | 66.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.41 | 0.12 | skarve | 44 | none | -1.98 |
| skarve-skv | 6.41 | 0.12 | gdal-feature | 1 | 1 | 336.59 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 43.67 | — | 0.951 [0.947, 0.956] | 43.6 | 13.1 | ok |
| skarve-skv (P) | 45.89 | 1.052 [1.046, 1.056] | — | 45.8 | 13.1 | ok |
| cpp-feature | 53.45 | 1.215 [1.207, 1.230] | 1.166 [1.151, 1.171] | 53.4 | 64.3 | ok |
| cpp-raster | 54.83 | 1.253 [1.237, 1.268] | 1.196 [1.172, 1.206] | 54.8 | 68.2 | ok |
| cpp-parallel | 55.55 | 1.265 [1.260, 1.285] | 1.208 [1.198, 1.230] | 55.5 | 68.3 | ok |
| cpp-parallel-small | 55.49 | 1.267 [1.259, 1.298] | 1.211 [1.196, 1.234] | 55.4 | 68.4 | ok |
| gdal-feature | 52.38 | 1.197 [1.184, 1.203] | 1.139 [1.127, 1.149] | 52.3 | 64.1 | ok |
| gdal-raster | 53.36 | 1.216 [1.204, 1.233] | 1.163 [1.149, 1.173] | 53.3 | 66.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.26 | 0.12 | skarve | no finite | none | -34.13 |
| skarve-skv | 6.26 | 0.12 | gdal-feature | 1 | 2 | 76.54 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 32.39 | — | 1.557 [1.520, 1.578] | 111.7 | 37.5 | ok |
| skarve-skv (P) | 20.84 | 0.642 [0.634, 0.658] | — | 69.0 | 17.6 | ok |
| cpp-feature | 115.90 | 3.576 [3.488, 3.635] | 5.536 [5.431, 5.608] | 118.1 | 84.5 | ok |
| cpp-raster | 93.37 | 2.882 [2.840, 2.925] | 4.480 [4.378, 4.513] | 125.8 | 92.1 | ok |
| cpp-parallel | 96.63 | 2.958 [2.901, 3.040] | 4.654 [4.514, 4.675] | 132.7 | 92.4 | ok |
| cpp-parallel-small | 92.52 | 2.785 [2.745, 2.922] | 4.412 [4.242, 4.507] | 210.3 | 127.9 | ok |
| gdal-feature | 116.11 | 3.565 [3.525, 3.659] | 5.560 [5.353, 5.664] | 120.6 | 84.1 | ok |
| gdal-raster | 91.46 | 2.819 [2.746, 2.864] | 4.366 [4.279, 4.409] | 173.6 | 134.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 68.31 | 2.21 | skarve | 6 | 6 | 82.24 |
| skarve-skv | 68.31 | 2.21 | gdal-raster | 1 | 1 | 843.30 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.93 | — | 1.428 [1.420, 1.439] | 54.8 | 29.6 | ok |
| skarve-skv (P) | 38.37 | 0.700 [0.695, 0.704] | — | 38.3 | 13.9 | ok |
| cpp-feature | 93.96 | 1.714 [1.702, 1.724] | 2.447 [2.429, 2.467] | 93.9 | 86.1 | ok |
| cpp-raster | 114.27 | 2.085 [2.068, 2.104] | 2.977 [2.964, 2.994] | 114.2 | 111.8 | ok |
| cpp-parallel | 116.87 | 2.119 [2.094, 2.147] | 3.040 [3.000, 3.053] | 116.8 | 112.0 | ok |
| cpp-parallel-small | 109.15 | 1.986 [1.962, 2.009] | 2.845 [2.816, 2.871] | 109.1 | 96.1 | ok |
| gdal-feature | 80.60 | 1.469 [1.455, 1.488] | 2.097 [2.079, 2.116] | 80.5 | 85.6 | ok |
| gdal-raster | 117.61 | 2.139 [2.125, 2.154] | 3.059 [3.047, 3.077] | 117.5 | 153.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 119.76 | 2.21 | skarve | 8 | 8 | 94.67 |
| skarve-skv | 119.76 | 2.21 | gdal-feature | 3 | 3 | 429.29 |

## Native command replicas · [gha-52083187143-161044508512](https://github.com/FlorentCf/skarve/actions/runs/52083187143/job/161044508512)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • AMD EPYC 7763 64-Core Processor • CPUs [0, 1, 2, 3] · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/296ba40ee17bdb5a6b90209defe86501ec7192c6)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.93 | — | 9.801 [9.383, 10.436] | 31.4 | 16.9 | ok |
| skarve-skv (P) | 3.16 | 0.102 [0.096, 0.107] | — | 3.7 | 10.7 | ok |
| cpp-feature | 46.16 | 1.496 [1.477, 1.506] | 14.577 [14.108, 15.408] | 46.0 | 66.6 | ok |
| cpp-raster | 65.00 | 2.094 [2.079, 2.141] | 20.700 [20.132, 21.606] | 121.1 | 101.7 | ok |
| cpp-parallel | 66.40 | 2.152 [2.110, 2.209] | 21.176 [20.298, 22.017] | 125.9 | 102.0 | ok |
| cpp-parallel-small | 51.85 | 1.670 [1.630, 1.825] | 16.537 [15.758, 17.675] | 68.6 | 77.1 | ok |
| gdal-feature | 43.21 | 1.391 [1.381, 1.407] | 13.678 [13.296, 14.412] | 43.1 | 66.1 | ok |
| gdal-raster | 93.21 | 3.023 [2.967, 3.051] | 29.619 [28.257, 31.003] | 223.7 | 137.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 256.79 | 8.50 | skarve | 10 | 10 | 104.29 |
| skarve-skv | 256.79 | 8.50 | gdal-feature | 7 | 7 | 263.22 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.56 | — | 10.840 [10.763, 11.022] | 30.5 | 16.8 | ok |
| skarve-skv (P) | 2.82 | 0.092 [0.091, 0.093] | — | 2.7 | 10.5 | ok |
| cpp-feature | 45.87 | 1.494 [1.471, 1.511] | 16.283 [15.976, 16.480] | 45.8 | 66.6 | ok |
| cpp-raster | 90.50 | 2.961 [2.940, 2.988] | 32.142 [31.661, 32.551] | 90.4 | 98.2 | ok |
| cpp-parallel | 91.84 | 3.007 [2.968, 3.037] | 32.670 [32.096, 32.944] | 91.8 | 98.4 | ok |
| cpp-parallel-small | 61.10 | 2.002 [1.945, 2.018] | 21.457 [21.251, 21.956] | 61.0 | 74.4 | ok |
| gdal-feature | 43.27 | 1.415 [1.397, 1.450] | 15.315 [15.052, 15.701] | 43.2 | 66.0 | ok |
| gdal-raster | 111.11 | 3.611 [3.590, 3.672] | 39.333 [38.963, 39.796] | 111.0 | 134.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 422.52 | 8.50 | skarve | 16 | none | -61.77 |
| skarve-skv | 422.52 | 8.50 | gdal-feature | 11 | 11 | 103.23 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.59 | — | 13.394 [13.228, 13.698] | 90.1 | 25.0 | ok |
| skarve-skv (P) | 6.69 | 0.075 [0.073, 0.076] | — | 7.2 | 11.1 | ok |
| cpp-feature | 69.37 | 0.775 [0.768, 0.780] | 10.474 [10.266, 10.548] | 102.5 | 83.7 | ok |
| cpp-raster | 77.96 | 0.870 [0.858, 0.885] | 11.766 [11.560, 11.819] | 132.8 | 103.6 | ok |
| cpp-parallel | 78.92 | 0.885 [0.869, 0.894] | 11.883 [11.607, 12.065] | 139.2 | 102.0 | ok |
| cpp-parallel-small | 72.90 | 0.813 [0.786, 0.819] | 10.851 [10.661, 11.056] | 145.7 | 94.7 | ok |
| gdal-feature | 65.40 | 0.730 [0.720, 0.734] | 9.806 [9.718, 9.935] | 100.4 | 87.3 | ok |
| gdal-raster | 103.09 | 1.147 [1.130, 1.167] | 15.468 [15.240, 15.683] | 233.3 | 137.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 256.79 | 8.50 | skarve | 4 | 4 | 830.60 |
| skarve-skv | 256.79 | 8.50 | gdal-feature | 5 | 5 | 507.48 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.09 | — | 14.224 [14.123, 14.491] | 89.0 | 25.0 | ok |
| skarve-skv (P) | 6.27 | 0.070 [0.069, 0.071] | — | 6.2 | 10.8 | ok |
| cpp-feature | 84.28 | 0.948 [0.941, 0.959] | 13.461 [13.376, 13.780] | 84.2 | 77.8 | ok |
| cpp-raster | 103.61 | 1.162 [1.159, 1.170] | 16.571 [16.417, 16.797] | 103.5 | 100.0 | ok |
| cpp-parallel | 105.37 | 1.183 [1.173, 1.195] | 16.871 [16.651, 17.056] | 105.3 | 105.2 | ok |
| cpp-parallel-small | 88.79 | 0.997 [0.990, 1.004] | 14.201 [14.101, 14.431] | 88.7 | 84.2 | ok |
| gdal-feature | 80.78 | 0.905 [0.901, 0.915] | 12.880 [12.800, 13.114] | 80.7 | 81.3 | ok |
| gdal-raster | 121.63 | 1.370 [1.361, 1.374] | 19.470 [19.288, 19.715] | 121.5 | 134.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 422.52 | 8.50 | skarve | 6 | 6 | 652.75 |
| skarve-skv | 422.52 | 8.50 | gdal-feature | 6 | 6 | 553.31 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.14 | — | 2.504 [2.419, 2.622] | 251.9 | 44.5 | ok |
| skarve-skv (P) | 35.14 | 0.399 [0.381, 0.413] | — | 58.8 | 16.2 | ok |
| cpp-feature | 148.95 | 1.668 [1.624, 1.761] | 4.253 [4.167, 4.304] | 149.4 | 81.2 | ok |
| cpp-raster | 128.72 | 1.456 [1.400, 1.524] | 3.675 [3.601, 3.726] | 185.2 | 103.7 | ok |
| cpp-parallel | 130.56 | 1.465 [1.416, 1.555] | 3.720 [3.634, 3.782] | 190.5 | 103.8 | ok |
| cpp-parallel-small | 134.44 | 1.512 [1.465, 1.585] | 3.815 [3.747, 3.991] | 293.0 | 120.0 | ok |
| gdal-feature | 142.30 | 1.601 [1.557, 1.685] | 4.077 [3.985, 4.111] | 142.9 | 81.0 | ok |
| gdal-raster | 151.34 | 1.714 [1.644, 1.787] | 4.328 [4.204, 4.380] | 282.4 | 139.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 256.79 | 8.50 | skarve | 5 | 5 | 433.34 |
| skarve-skv | 256.79 | 8.50 | cpp-raster | 3 | 3 | 965.04 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 122.55 | — | 2.721 [2.714, 2.735] | 122.5 | 30.7 | ok |
| skarve-skv (P) | 45.06 | 0.367 [0.366, 0.368] | — | 45.0 | 12.6 | ok |
| cpp-feature | 145.25 | 1.185 [1.182, 1.191] | 3.222 [3.217, 3.233] | 145.2 | 83.1 | ok |
| cpp-raster | 154.70 | 1.258 [1.253, 1.265] | 3.432 [3.401, 3.458] | 154.6 | 100.3 | ok |
| cpp-parallel | 155.78 | 1.273 [1.263, 1.276] | 3.457 [3.450, 3.488] | 155.7 | 100.5 | ok |
| cpp-parallel-small | 154.05 | 1.255 [1.250, 1.261] | 3.422 [3.391, 3.433] | 154.0 | 92.1 | ok |
| gdal-feature | 139.33 | 1.134 [1.129, 1.144] | 3.083 [3.073, 3.113] | 139.2 | 82.9 | ok |
| gdal-raster | 169.08 | 1.377 [1.359, 1.387] | 3.744 [3.729, 3.769] | 169.0 | 135.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 422.52 | 8.50 | skarve | 6 | 6 | 586.23 |
| skarve-skv | 422.52 | 8.50 | gdal-feature | 5 | 5 | 802.05 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 159.53 | — | 5.956 [5.804, 6.042] | 569.5 | 53.4 | ok |
| skarve-skv (P) | 26.86 | 0.168 [0.165, 0.172] | — | 89.9 | 17.6 | ok |
| cpp-feature | 266.86 | 1.672 [1.631, 1.696] | 9.912 [9.790, 9.987] | 268.8 | 84.2 | ok |
| cpp-raster | 236.20 | 1.482 [1.441, 1.504] | 8.731 [8.690, 8.825] | 291.7 | 103.7 | ok |
| cpp-parallel | 237.74 | 1.491 [1.452, 1.508] | 8.834 [8.653, 8.900] | 298.3 | 103.7 | ok |
| cpp-parallel-small | 171.41 | 1.080 [1.057, 1.094] | 6.400 [6.253, 6.503] | 489.9 | 119.7 | ok |
| gdal-feature | 263.74 | 1.654 [1.635, 1.665] | 9.809 [9.607, 9.897] | 267.1 | 83.7 | ok |
| gdal-raster | 257.58 | 1.614 [1.566, 1.653] | 9.585 [9.367, 9.724] | 388.8 | 139.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 256.79 | 8.50 | skarve | 2 | 2 | 1,469.65 |
| skarve-skv | 256.79 | 8.50 | cpp-parallel-small | 2 | 2 | 1,629.00 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 131.05 | — | 2.150 [2.134, 2.153] | 131.0 | 30.8 | ok |
| skarve-skv (P) | 61.08 | 0.465 [0.464, 0.469] | — | 61.0 | 12.4 | ok |
| cpp-feature | 253.75 | 1.939 [1.927, 1.975] | 4.160 [4.135, 4.178] | 253.6 | 82.5 | ok |
| cpp-raster | 259.95 | 1.985 [1.975, 2.001] | 4.260 [4.248, 4.272] | 259.9 | 101.6 | ok |
| cpp-parallel | 262.20 | 2.008 [1.990, 2.017] | 4.292 [4.278, 4.325] | 262.1 | 101.8 | ok |
| cpp-parallel-small | 258.21 | 1.972 [1.958, 1.989] | 4.224 [4.208, 4.263] | 258.1 | 93.2 | ok |
| gdal-feature | 247.66 | 1.886 [1.876, 1.911] | 4.047 [4.035, 4.064] | 247.6 | 82.1 | ok |
| gdal-raster | 274.21 | 2.085 [2.084, 2.117] | 4.480 [4.466, 4.510] | 274.1 | 136.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 422.52 | 8.50 | skarve | 7 | 7 | 485.94 |
| skarve-skv | 422.52 | 8.50 | gdal-feature | 3 | 3 | 2,005.18 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 95.54 | — | 6.205 [6.179, 6.252] | 96.1 | 26.2 | ok |
| skarve-skv (P) | 15.40 | 0.161 [0.160, 0.162] | — | 17.4 | 13.2 | ok |
| cpp-feature | 91.22 | 0.952 [0.949, 0.960] | 5.932 [5.894, 5.976] | 91.2 | 78.1 | ok |
| cpp-raster | 82.92 | 0.867 [0.863, 0.872] | 5.401 [5.366, 5.421] | 139.5 | 102.3 | ok |
| cpp-parallel | 84.54 | 0.884 [0.880, 0.890] | 5.494 [5.475, 5.556] | 144.6 | 102.1 | ok |
| cpp-parallel-small | 75.71 | 0.792 [0.756, 0.810] | 4.938 [4.696, 5.047] | 155.1 | 94.9 | ok |
| gdal-feature | 88.40 | 0.925 [0.923, 0.933] | 5.764 [5.726, 5.815] | 88.5 | 78.1 | ok |
| gdal-raster | 111.83 | 1.173 [1.163, 1.188] | 7.270 [7.219, 7.338] | 243.5 | 137.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 256.79 | 8.50 | skarve | 4 | 4 | 786.25 |
| skarve-skv | 256.79 | 8.50 | cpp-parallel-small | 5 | 5 | 523.86 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 94.87 | — | 6.169 [6.148, 6.213] | 94.8 | 25.8 | ok |
| skarve-skv (P) | 15.33 | 0.162 [0.161, 0.163] | — | 15.2 | 12.1 | ok |
| cpp-feature | 87.99 | 0.928 [0.924, 0.934] | 5.735 [5.720, 5.766] | 87.9 | 75.5 | ok |
| cpp-raster | 109.30 | 1.153 [1.146, 1.160] | 7.138 [7.081, 7.223] | 109.2 | 99.3 | ok |
| cpp-parallel | 110.07 | 1.161 [1.159, 1.168] | 7.178 [7.144, 7.208] | 110.0 | 99.6 | ok |
| cpp-parallel-small | 94.05 | 0.988 [0.985, 0.995] | 6.119 [6.066, 6.152] | 94.0 | 79.7 | ok |
| gdal-feature | 85.46 | 0.903 [0.899, 0.907] | 5.572 [5.537, 5.637] | 85.4 | 75.5 | ok |
| gdal-raster | 129.56 | 1.370 [1.361, 1.371] | 8.457 [8.428, 8.511] | 129.5 | 134.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 422.52 | 8.50 | skarve | 6 | 6 | 610.85 |
| skarve-skv | 422.52 | 8.50 | gdal-feature | 7 | 7 | 491.52 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 31.04 | — | 0.999 [0.986, 1.016] | 69.6 | 15.2 | ok |
| skarve-skv (P) | 31.29 | 1.001 [0.984, 1.014] | — | 66.9 | 15.4 | ok |
| cpp-feature | 69.64 | 2.242 [2.198, 2.270] | 2.239 [2.202, 2.270] | 69.6 | 64.3 | ok |
| cpp-raster | 68.23 | 2.191 [2.157, 2.226] | 2.205 [2.173, 2.242] | 68.1 | 68.3 | ok |
| cpp-parallel | 70.60 | 2.257 [2.214, 2.310] | 2.258 [2.238, 2.309] | 74.4 | 68.5 | ok |
| cpp-parallel-small | 69.85 | 2.246 [2.205, 2.281] | 2.258 [2.224, 2.265] | 73.7 | 68.5 | ok |
| gdal-feature | 65.71 | 2.118 [2.089, 2.154] | 2.123 [2.088, 2.151] | 65.6 | 64.0 | ok |
| gdal-raster | 64.41 | 2.077 [2.050, 2.107] | 2.076 [2.043, 2.103] | 64.3 | 66.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.63 | 0.12 | skarve | no finite | none | -6.68 |
| skarve-skv | 7.63 | 0.12 | gdal-raster | 1 | 1 | 426.38 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.07 | — | 0.955 [0.950, 0.965] | 51.0 | 12.8 | ok |
| skarve-skv (P) | 53.52 | 1.047 [1.037, 1.053] | — | 53.4 | 13.0 | ok |
| cpp-feature | 68.98 | 1.349 [1.339, 1.358] | 1.291 [1.274, 1.297] | 68.9 | 64.3 | ok |
| cpp-raster | 67.85 | 1.331 [1.322, 1.344] | 1.270 [1.263, 1.290] | 67.8 | 68.3 | ok |
| cpp-parallel | 69.31 | 1.359 [1.346, 1.374] | 1.294 [1.282, 1.316] | 69.2 | 68.4 | ok |
| cpp-parallel-small | 69.23 | 1.352 [1.343, 1.371] | 1.296 [1.289, 1.305] | 69.1 | 68.5 | ok |
| gdal-feature | 65.71 | 1.286 [1.272, 1.310] | 1.224 [1.219, 1.251] | 65.6 | 64.1 | ok |
| gdal-raster | 64.31 | 1.257 [1.251, 1.276] | 1.201 [1.189, 1.217] | 64.2 | 66.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.46 | 0.12 | skarve | no finite | none | -38.89 |
| skarve-skv | 7.46 | 0.12 | gdal-raster | 1 | 1 | 133.91 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.02 | — | 1.578 [1.561, 1.607] | 138.3 | 37.7 | ok |
| skarve-skv (P) | 25.94 | 0.634 [0.622, 0.640] | — | 86.3 | 17.6 | ok |
| cpp-feature | 142.73 | 3.473 [3.416, 3.535] | 5.515 [5.473, 5.576] | 149.1 | 84.5 | ok |
| cpp-raster | 112.75 | 2.755 [2.675, 2.773] | 4.335 [4.280, 4.382] | 145.9 | 92.3 | ok |
| cpp-parallel | 116.27 | 2.826 [2.769, 2.880] | 4.501 [4.427, 4.525] | 153.5 | 92.4 | ok |
| cpp-parallel-small | 110.74 | 2.710 [2.642, 2.762] | 4.282 [4.219, 4.436] | 246.8 | 129.1 | ok |
| gdal-feature | 140.69 | 3.409 [3.330, 3.481] | 5.428 [5.373, 5.471] | 152.0 | 84.0 | ok |
| gdal-raster | 111.34 | 2.723 [2.635, 2.742] | 4.307 [4.252, 4.338] | 200.5 | 134.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 80.53 | 2.21 | skarve | 6 | 6 | 117.29 |
| skarve-skv | 80.53 | 2.21 | cpp-parallel-small | 1 | 1 | 1,029.25 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 69.72 | — | 1.388 [1.380, 1.400] | 69.6 | 29.5 | ok |
| skarve-skv (P) | 50.16 | 0.720 [0.715, 0.725] | — | 50.1 | 13.8 | ok |
| cpp-feature | 119.46 | 1.716 [1.701, 1.731] | 2.381 [2.376, 2.399] | 119.4 | 86.0 | ok |
| cpp-raster | 138.52 | 1.999 [1.975, 2.005] | 2.766 [2.749, 2.791] | 138.4 | 111.7 | ok |
| cpp-parallel | 142.59 | 2.046 [2.032, 2.069] | 2.841 [2.829, 2.862] | 142.5 | 111.9 | ok |
| cpp-parallel-small | 132.41 | 1.901 [1.891, 1.913] | 2.643 [2.625, 2.654] | 132.3 | 96.0 | ok |
| gdal-feature | 102.89 | 1.475 [1.464, 1.488] | 2.050 [2.032, 2.070] | 102.8 | 85.6 | ok |
| gdal-raster | 142.85 | 2.049 [2.028, 2.068] | 2.848 [2.832, 2.864] | 142.7 | 153.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 143.70 | 2.21 | skarve | 8 | 8 | 110.15 |
| skarve-skv | 143.70 | 2.21 | gdal-feature | 3 | 3 | 541.38 |

## Native GeoJSON replications · [gha-52081747833-161039950897](https://github.com/FlorentCf/skarve/actions/runs/52081747833/job/161039950897)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • AMD EPYC 9V45 96-Core Processor • CPUs [0, 1, 2, 3] · Cold process, native GeoJSON · [driver](https://github.com/FlorentCf/skarve/commit/06475509f4d600c8a4ade1569ec3c10f61c8e5d9)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.83 | — | 6.770 [6.535, 6.892] | 21.2 | 16.9 | 5.08 | ok |
| skarve-skv (P) | 3.12 | 0.148 [0.145, 0.153] | — | 3.5 | 10.8 | 5.08 | ok |
| cpp-feature | 39.05 | 1.882 [1.838, 1.936] | 12.622 [12.471, 12.982] | 38.9 | 66.9 | 5.29 | ok |
| cpp-raster | 52.99 | 2.527 [2.494, 2.599] | 16.935 [16.744, 17.198] | 92.7 | 102.1 | 5.29 | ok |
| cpp-parallel | 55.03 | 2.622 [2.569, 2.733] | 17.773 [17.157, 18.078] | 98.1 | 102.3 | 5.29 | ok |
| cpp-parallel-small | 44.25 | 2.162 [2.067, 2.273] | 14.285 [14.060, 15.544] | 58.0 | 77.4 | 5.29 | ok |
| gdal-feature | 36.69 | 1.740 [1.720, 1.795] | 11.715 [11.398, 12.046] | 36.6 | 66.5 | 5.29 | ok |
| gdal-raster | 73.96 | 3.563 [3.468, 3.619] | 24.006 [23.368, 24.284] | 165.6 | 137.7 | 5.29 | ok |
| terrio-cli | 25.18 | 1.194 [1.180, 1.253] | 8.145 [7.908, 8.278] | 31.2 | 44.1 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 201.17 | 8.50 | skarve | 12 | 12 | 30.07 |
| skarve-skv | 201.17 | 8.50 | terrio-cli | 10 | 10 | 87.69 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.59 | — | 7.644 [7.436, 7.815] | 20.5 | 16.7 | 5.08 | ok |
| skarve-skv (P) | 2.69 | 0.131 [0.128, 0.134] | — | 2.6 | 10.8 | 5.08 | ok |
| cpp-feature | 38.08 | 1.862 [1.838, 1.911] | 14.237 [13.899, 14.658] | 38.0 | 67.0 | 5.29 | ok |
| cpp-raster | 73.43 | 3.579 [3.517, 3.639] | 27.135 [26.725, 27.956] | 73.3 | 98.6 | 5.29 | ok |
| cpp-parallel | 74.79 | 3.647 [3.591, 3.661] | 27.432 [27.063, 28.320] | 74.7 | 98.8 | 5.29 | ok |
| cpp-parallel-small | 50.70 | 2.500 [2.404, 2.508] | 18.593 [18.463, 19.130] | 50.6 | 74.8 | 5.29 | ok |
| gdal-feature | 35.92 | 1.761 [1.734, 1.804] | 13.376 [13.062, 13.699] | 35.8 | 66.5 | 5.29 | ok |
| gdal-raster | 90.09 | 4.390 [4.308, 4.451] | 33.210 [32.408, 33.974] | 90.0 | 134.1 | 5.29 | ok |
| terrio-cli | 26.46 | 1.292 [1.269, 1.301] | 9.752 [9.646, 10.065] | 26.2 | 43.3 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 331.69 | 8.50 | skarve | 19 | none | -98.89 |
| skarve-skv | 331.69 | 8.50 | terrio-cli | 14 | none | -21.44 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.38 | — | 10.462 [10.207, 10.638] | 56.8 | 25.2 | 5.08 | ok |
| skarve-skv (P) | 5.47 | 0.096 [0.094, 0.098] | — | 5.9 | 11.1 | 5.08 | ok |
| cpp-feature | 53.65 | 0.948 [0.934, 0.968] | 9.898 [9.679, 10.197] | 76.9 | 84.0 | 5.28 | ok |
| cpp-raster | 61.63 | 1.073 [1.067, 1.102] | 11.233 [11.105, 11.407] | 99.3 | 103.9 | 5.28 | ok |
| cpp-parallel | 61.60 | 1.095 [1.075, 1.118] | 11.426 [11.108, 11.755] | 103.4 | 102.3 | 5.28 | ok |
| cpp-parallel-small | 57.06 | 0.990 [0.965, 1.023] | 10.425 [10.021, 10.813] | 104.5 | 94.9 | 5.28 | ok |
| gdal-feature | 50.79 | 0.893 [0.877, 0.909] | 9.425 [9.166, 9.529] | 75.5 | 87.6 | 5.28 | ok |
| gdal-raster | 78.58 | 1.378 [1.368, 1.405] | 14.458 [14.025, 14.746] | 169.3 | 137.7 | 5.28 | ok |
| terrio-cli | 41.61 | 0.725 [0.721, 0.760] | 7.614 [7.417, 7.827] | 57.7 | 58.0 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 201.17 | 8.50 | skarve | 4 | 4 | 466.42 |
| skarve-skv | 201.17 | 8.50 | terrio-cli | 6 | 6 | 271.48 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.30 | — | 11.121 [11.013, 11.441] | 56.2 | 24.8 | 5.08 | ok |
| skarve-skv (P) | 5.03 | 0.090 [0.087, 0.091] | — | 5.0 | 11.1 | 5.08 | ok |
| cpp-feature | 66.20 | 1.176 [1.140, 1.209] | 13.081 [12.965, 13.706] | 66.1 | 78.2 | 5.28 | ok |
| cpp-raster | 80.61 | 1.423 [1.407, 1.449] | 16.075 [15.646, 16.159] | 80.5 | 100.4 | 5.28 | ok |
| cpp-parallel | 82.30 | 1.454 [1.421, 1.486] | 16.385 [15.818, 16.586] | 82.2 | 105.6 | 5.28 | ok |
| cpp-parallel-small | 70.73 | 1.259 [1.225, 1.268] | 13.981 [13.746, 14.225] | 70.6 | 84.6 | 5.28 | ok |
| gdal-feature | 64.51 | 1.149 [1.111, 1.173] | 12.769 [12.484, 12.954] | 64.4 | 81.7 | 5.28 | ok |
| gdal-raster | 95.45 | 1.686 [1.656, 1.716] | 18.868 [18.387, 19.085] | 95.3 | 134.1 | 5.28 | ok |
| terrio-cli | 51.35 | 0.907 [0.890, 0.929] | 10.101 [9.962, 10.390] | 51.2 | 53.1 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 331.69 | 8.50 | skarve | 7 | 7 | 355.17 |
| skarve-skv | 331.69 | 8.50 | terrio-cli | 8 | 8 | 276.53 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 61.86 | — | 2.023 [1.921, 2.087] | 167.8 | 45.3 | 1,290.13 | ok |
| skarve-skv (P) | 31.56 | 0.494 [0.479, 0.521] | — | 57.4 | 16.9 | 1,290.13 | ok |
| cpp-feature | 147.87 | 2.394 [2.233, 2.469] | 4.693 [4.601, 4.751] | 148.2 | 97.0 | 1,315.02 | ok |
| cpp-raster | 133.68 | 2.154 [2.037, 2.211] | 4.227 [4.171, 4.306] | 171.1 | 103.9 | 1,315.02 | ok |
| cpp-parallel | 135.39 | 2.179 [2.057, 2.274] | 4.306 [4.217, 4.429] | 178.4 | 104.0 | 1,315.02 | ok |
| cpp-parallel-small | 135.56 | 2.115 [2.046, 2.242] | 4.283 [4.141, 4.427] | 237.9 | 120.6 | 1,315.02 | ok |
| gdal-feature | 145.16 | 2.335 [2.181, 2.434] | 4.592 [4.490, 4.651] | 145.6 | 96.2 | 1,315.02 | ok |
| gdal-raster | 148.98 | 2.372 [2.262, 2.479] | 4.733 [4.687, 4.754] | 239.5 | 139.5 | 1,315.02 | ok |
| terrio-cli | 134.92 | 2.172 [2.037, 2.263] | 4.287 [4.249, 4.368] | 317.9 | 80.4 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 201.17 | 8.50 | skarve | 7 | 7 | 208.66 |
| skarve-skv | 201.17 | 8.50 | cpp-raster | 2 | 2 | 1,125.37 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 91.41 | — | 2.050 [2.030, 2.065] | 91.2 | 31.4 | 1,290.13 | ok |
| skarve-skv (P) | 44.59 | 0.488 [0.484, 0.493] | — | 44.5 | 13.5 | 1,290.13 | ok |
| cpp-feature | 145.80 | 1.591 [1.578, 1.621] | 3.253 [3.224, 3.302] | 145.7 | 99.6 | 1,315.02 | ok |
| cpp-raster | 153.13 | 1.679 [1.657, 1.700] | 3.420 [3.400, 3.476] | 153.0 | 100.7 | 1,315.02 | ok |
| cpp-parallel | 153.75 | 1.682 [1.662, 1.695] | 3.443 [3.427, 3.474] | 153.6 | 100.9 | 1,315.02 | ok |
| cpp-parallel-small | 149.76 | 1.640 [1.626, 1.652] | 3.357 [3.335, 3.394] | 149.7 | 100.7 | 1,315.02 | ok |
| gdal-feature | 141.10 | 1.542 [1.518, 1.564] | 3.140 [3.124, 3.201] | 141.0 | 98.7 | 1,315.02 | ok |
| gdal-raster | 164.71 | 1.788 [1.782, 1.823] | 3.688 [3.628, 3.724] | 164.6 | 135.9 | 1,315.02 | ok |
| terrio-cli | 137.20 | 1.508 [1.474, 1.548] | 3.095 [3.053, 3.113] | 137.0 | 68.4 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 331.69 | 8.50 | skarve | 8 | 8 | 277.20 |
| skarve-skv | 331.69 | 8.50 | terrio-cli | 4 | 4 | 882.33 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 103.56 | — | 4.639 [4.497, 4.792] | 356.4 | 53.6 | 816.91 | ok |
| skarve-skv (P) | 22.44 | 0.216 [0.209, 0.222] | — | 67.0 | 17.9 | 816.91 | ok |
| cpp-feature | 201.68 | 1.933 [1.867, 2.019] | 9.045 [8.947, 9.172] | 202.4 | 97.6 | 828.76 | ok |
| cpp-raster | 189.13 | 1.791 [1.757, 1.873] | 8.431 [8.301, 8.637] | 225.3 | 104.1 | 828.76 | ok |
| cpp-parallel | 192.68 | 1.827 [1.804, 1.909] | 8.642 [8.498, 8.735] | 235.1 | 104.1 | 828.76 | ok |
| cpp-parallel-small | 141.83 | 1.351 [1.322, 1.416] | 6.309 [6.187, 6.503] | 341.6 | 120.2 | 828.76 | ok |
| gdal-feature | 202.86 | 1.952 [1.890, 1.996] | 9.091 [8.940, 9.254] | 204.7 | 97.0 | 828.76 | ok |
| gdal-raster | 205.24 | 1.964 [1.935, 2.015] | 9.199 [9.101, 9.365] | 296.2 | 139.7 | 828.76 | ok |
| terrio-cli | 144.68 | 1.386 [1.319, 1.445] | 6.425 [6.251, 6.506] | 364.9 | 85.5 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 201.17 | 8.50 | skarve | 3 | 3 | 866.84 |
| skarve-skv | 201.17 | 8.50 | cpp-parallel-small | 2 | 2 | 1,355.16 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.50 | — | 1.852 [1.812, 1.889] | 89.4 | 31.1 | 816.91 | ok |
| skarve-skv (P) | 48.27 | 0.540 [0.529, 0.552] | — | 48.1 | 13.1 | 816.91 | ok |
| cpp-feature | 189.99 | 2.118 [2.079, 2.149] | 3.920 [3.862, 3.959] | 189.9 | 96.0 | 828.76 | ok |
| cpp-raster | 202.99 | 2.260 [2.226, 2.304] | 4.204 [4.159, 4.245] | 202.9 | 102.0 | 828.76 | ok |
| cpp-parallel | 207.81 | 2.287 [2.274, 2.374] | 4.267 [4.190, 4.365] | 207.7 | 102.2 | 828.76 | ok |
| cpp-parallel-small | 199.35 | 2.215 [2.193, 2.288] | 4.122 [4.000, 4.242] | 199.3 | 97.7 | 828.76 | ok |
| gdal-feature | 185.85 | 2.072 [2.045, 2.114] | 3.856 [3.806, 3.951] | 185.7 | 95.2 | 828.76 | ok |
| gdal-raster | 215.29 | 2.399 [2.328, 2.449] | 4.466 [4.349, 4.508] | 215.2 | 136.2 | 828.76 | ok |
| terrio-cli | 127.78 | 1.426 [1.412, 1.450] | 2.645 [2.607, 2.710] | 127.6 | 79.2 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 331.69 | 8.50 | skarve | 9 | 9 | 207.37 |
| skarve-skv | 331.69 | 8.50 | terrio-cli | 5 | 5 | 708.95 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 65.55 | — | 4.409 [4.305, 4.469] | 66.0 | 26.3 | 324.91 | ok |
| skarve-skv (P) | 14.89 | 0.227 [0.224, 0.232] | — | 17.6 | 13.6 | 324.91 | ok |
| cpp-feature | 84.66 | 1.286 [1.275, 1.319] | 5.679 [5.594, 5.752] | 84.7 | 79.2 | 331.28 | ok |
| cpp-raster | 76.94 | 1.177 [1.145, 1.214] | 5.149 [5.068, 5.251] | 116.9 | 102.6 | 331.28 | ok |
| cpp-parallel | 76.82 | 1.189 [1.144, 1.202] | 5.155 [5.079, 5.245] | 120.4 | 102.6 | 331.28 | ok |
| cpp-parallel-small | 68.80 | 1.039 [1.019, 1.097] | 4.614 [4.492, 4.736] | 122.3 | 95.2 | 331.28 | ok |
| gdal-feature | 81.78 | 1.267 [1.227, 1.283] | 5.539 [5.300, 5.615] | 81.9 | 79.4 | 331.27 | ok |
| gdal-raster | 97.99 | 1.495 [1.468, 1.527] | 6.614 [6.378, 6.694] | 190.3 | 137.7 | 331.27 | ok |
| terrio-cli | 98.62 | 1.522 [1.483, 1.548] | 6.678 [6.479, 6.859] | 164.0 | 61.9 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 201.17 | 8.50 | skarve | 4 | 5 | 454.97 |
| skarve-skv | 201.17 | 8.50 | cpp-parallel-small | 4 | 4 | 510.08 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 65.00 | — | 4.295 [4.223, 4.364] | 64.9 | 26.2 | 324.91 | ok |
| skarve-skv (P) | 15.13 | 0.233 [0.229, 0.237] | — | 15.0 | 12.5 | 324.91 | ok |
| cpp-feature | 80.31 | 1.238 [1.217, 1.258] | 5.294 [5.133, 5.450] | 80.2 | 79.1 | 331.28 | ok |
| cpp-raster | 95.95 | 1.476 [1.461, 1.501] | 6.340 [6.257, 6.395] | 95.9 | 99.7 | 331.28 | ok |
| cpp-parallel | 97.02 | 1.498 [1.464, 1.515] | 6.405 [6.292, 6.473] | 96.9 | 100.0 | 331.28 | ok |
| cpp-parallel-small | 83.59 | 1.276 [1.266, 1.294] | 5.496 [5.429, 5.533] | 83.5 | 80.2 | 331.28 | ok |
| gdal-feature | 78.08 | 1.200 [1.183, 1.230] | 5.169 [4.988, 5.309] | 78.0 | 79.0 | 331.27 | ok |
| gdal-raster | 112.03 | 1.731 [1.696, 1.764] | 7.396 [7.224, 7.554] | 111.9 | 134.1 | 331.27 | ok |
| terrio-cli | 108.25 | 1.666 [1.641, 1.698] | 7.168 [7.031, 7.210] | 108.1 | 56.4 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 331.69 | 8.50 | skarve | 7 | 7 | 314.75 |
| skarve-skv | 331.69 | 8.50 | gdal-feature | 6 | 6 | 489.96 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.72 | — | 1.005 [0.969, 1.026] | 117.0 | 18.3 | 5,182.06 | ok |
| skarve-skv (P) | 47.38 | 0.995 [0.975, 1.032] | — | 116.8 | 18.4 | 5,182.06 | ok |
| cpp-feature | 195.34 | 4.171 [4.095, 4.257] | 4.162 [4.014, 4.286] | 195.2 | 126.9 | 5,332.48 | ok |
| cpp-raster | 194.35 | 4.130 [4.079, 4.209] | 4.153 [3.990, 4.269] | 194.2 | 130.4 | 5,332.48 | ok |
| cpp-parallel | 201.84 | 4.299 [4.216, 4.449] | 4.313 [4.260, 4.410] | 205.6 | 130.8 | 5,332.48 | ok |
| cpp-parallel-small | 200.77 | 4.317 [4.217, 4.354] | 4.284 [4.107, 4.386] | 204.5 | 130.6 | 5,332.48 | ok |
| gdal-feature | 185.47 | 3.956 [3.904, 4.050] | 4.014 [3.785, 4.081] | 185.3 | 124.6 | 5,332.48 | ok |
| gdal-raster | 185.80 | 3.972 [3.848, 4.053] | 3.987 [3.828, 4.032] | 185.7 | 127.4 | 5,332.48 | ok |
| terrio-cli | 261.42 | 5.530 [5.423, 5.694] | 5.505 [5.372, 5.800] | 672.3 | 67.4 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.27 | 0.12 | skarve | no finite | none | -9.02 |
| skarve-skv | 6.27 | 0.12 | gdal-feature | 1 | 1 | 1,796.53 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 85.61 | — | 0.969 [0.906, 0.983] | 85.5 | 15.8 | 5,182.06 | ok |
| skarve-skv (P) | 89.12 | 1.032 [1.017, 1.103] | — | 89.0 | 16.2 | 5,182.06 | ok |
| cpp-feature | 194.76 | 2.283 [2.234, 2.300] | 2.193 [2.062, 2.245] | 194.6 | 126.9 | 5,332.48 | ok |
| cpp-raster | 194.97 | 2.261 [2.205, 2.304] | 2.196 [2.093, 2.237] | 194.8 | 130.5 | 5,332.48 | ok |
| cpp-parallel | 196.58 | 2.286 [2.250, 2.330] | 2.222 [2.068, 2.291] | 196.5 | 130.7 | 5,332.48 | ok |
| cpp-parallel-small | 197.08 | 2.298 [2.263, 2.323] | 2.225 [2.067, 2.251] | 196.9 | 130.6 | 5,332.48 | ok |
| gdal-feature | 186.17 | 2.164 [2.138, 2.215] | 2.100 [1.966, 2.153] | 186.0 | 124.5 | 5,332.48 | ok |
| gdal-raster | 185.94 | 2.176 [2.133, 2.208] | 2.102 [2.021, 2.147] | 185.8 | 127.4 | 5,332.48 | ok |
| terrio-cli | 300.46 | 3.508 [3.450, 3.553] | 3.419 [3.153, 3.476] | 300.3 | 61.7 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.35 | 0.12 | skarve | no finite | 2 | -54.81 |
| skarve-skv | 6.35 | 0.12 | gdal-raster | 1 | 1 | 1,255.19 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.08 | — | 1.461 [1.405, 1.503] | 105.7 | 38.3 | 1,266.65 | ok |
| skarve-skv (P) | 23.35 | 0.684 [0.665, 0.711] | — | 70.8 | 18.1 | 1,266.65 | ok |
| cpp-feature | 131.66 | 3.890 [3.731, 3.983] | 5.676 [5.521, 5.753] | 135.2 | 107.6 | 1,264.43 | ok |
| cpp-raster | 121.87 | 3.606 [3.451, 3.779] | 5.258 [5.107, 5.323] | 143.8 | 94.3 | 1,264.43 | ok |
| cpp-parallel | 124.23 | 3.636 [3.543, 3.832] | 5.313 [5.243, 5.472] | 149.8 | 94.7 | 1,264.43 | ok |
| cpp-parallel-small | 122.33 | 3.596 [3.386, 3.734] | 5.193 [5.089, 5.263] | 213.1 | 141.5 | 1,264.43 | ok |
| gdal-feature | 131.58 | 3.885 [3.755, 3.974] | 5.612 [5.559, 5.709] | 138.9 | 106.7 | 1,264.43 | ok |
| gdal-raster | 119.78 | 3.532 [3.351, 3.648] | 5.094 [4.969, 5.183] | 184.2 | 137.9 | 1,264.43 | ok |
| terrio-cli | 228.20 | 6.699 [6.407, 7.007] | 9.804 [9.464, 9.995] | 620.7 | 100.1 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 55.46 | 2.21 | skarve | 6 | 6 | 82.84 |
| skarve-skv | 55.46 | 2.21 | gdal-raster | 1 | 1 | 1,191.00 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.57 | — | 1.284 [1.269, 1.305] | 56.5 | 30.1 | 1,266.65 | ok |
| skarve-skv (P) | 44.06 | 0.779 [0.767, 0.788] | — | 44.0 | 14.5 | 1,266.65 | ok |
| cpp-feature | 115.65 | 2.038 [2.015, 2.070] | 2.633 [2.593, 2.646] | 115.5 | 109.3 | 1,264.43 | ok |
| cpp-raster | 138.25 | 2.441 [2.419, 2.494] | 3.137 [3.081, 3.194] | 138.1 | 112.1 | 1,264.43 | ok |
| cpp-parallel | 138.03 | 2.448 [2.386, 2.476] | 3.147 [3.109, 3.160] | 137.9 | 112.4 | 1,264.43 | ok |
| cpp-parallel-small | 128.71 | 2.274 [2.250, 2.302] | 2.938 [2.898, 2.970] | 128.6 | 112.3 | 1,264.43 | ok |
| gdal-feature | 106.15 | 1.874 [1.841, 1.905] | 2.407 [2.355, 2.457] | 106.0 | 108.4 | 1,264.43 | ok |
| gdal-raster | 141.51 | 2.511 [2.452, 2.532] | 3.212 [3.162, 3.278] | 141.4 | 156.9 | 1,264.43 | ok |
| terrio-cli | 221.92 | 3.927 [3.856, 3.977] | 5.035 [4.990, 5.141] | 221.7 | 94.5 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 101.54 | 2.21 | skarve | 9 | 9 | 62.22 |
| skarve-skv | 101.54 | 2.21 | gdal-feature | 2 | 2 | 723.02 |

## Native GeoJSON replications · [gha-52081747833-161039951436](https://github.com/FlorentCf/skarve/actions/runs/52081747833/job/161039951436)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • INTEL(R) XEON(R) PLATINUM 8573C • CPUs [0, 1, 2, 3] · Cold process, native GeoJSON · [driver](https://github.com/FlorentCf/skarve/commit/06475509f4d600c8a4ade1569ec3c10f61c8e5d9)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.03 | — | 9.149 [8.705, 9.381] | 23.4 | 16.9 | 5.08 | ok |
| skarve-skv (P) | 2.52 | 0.109 [0.107, 0.115] | — | 2.8 | 10.8 | 5.08 | ok |
| cpp-feature | 36.98 | 1.598 [1.573, 1.640] | 14.563 [13.905, 15.181] | 36.9 | 67.0 | 5.29 | ok |
| cpp-raster | 52.25 | 2.262 [2.231, 2.292] | 20.448 [20.000, 21.496] | 106.7 | 102.1 | 5.29 | ok |
| cpp-parallel | 53.59 | 2.306 [2.285, 2.361] | 20.990 [19.987, 21.985] | 110.6 | 102.3 | 5.29 | ok |
| cpp-parallel-small | 44.33 | 1.925 [1.764, 1.979] | 16.959 [15.823, 18.147] | 65.0 | 77.4 | 5.29 | ok |
| gdal-feature | 34.97 | 1.521 [1.490, 1.536] | 13.985 [13.093, 14.442] | 34.9 | 66.4 | 5.29 | ok |
| gdal-raster | 77.41 | 3.354 [3.307, 3.385] | 30.608 [29.363, 31.754] | 195.4 | 137.7 | 5.29 | ok |
| terrio-cli | 25.38 | 1.086 [1.067, 1.122] | 9.993 [9.334, 10.529] | 30.7 | 44.0 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 240.47 | 8.50 | skarve | 12 | 12 | 26.37 |
| skarve-skv | 240.47 | 8.50 | terrio-cli | 11 | 11 | 56.53 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.52 | — | 10.214 [9.740, 10.642] | 22.5 | 16.7 | 5.08 | ok |
| skarve-skv (P) | 2.21 | 0.098 [0.094, 0.103] | — | 2.2 | 10.7 | 5.08 | ok |
| cpp-feature | 36.49 | 1.618 [1.569, 1.649] | 16.638 [15.875, 17.432] | 36.4 | 67.0 | 5.29 | ok |
| cpp-raster | 80.92 | 3.577 [3.546, 3.623] | 36.536 [35.355, 37.930] | 80.8 | 98.6 | 5.29 | ok |
| cpp-parallel | 80.44 | 3.578 [3.536, 3.643] | 36.436 [35.395, 39.091] | 80.4 | 98.8 | 5.29 | ok |
| cpp-parallel-small | 50.54 | 2.248 [2.227, 2.261] | 22.722 [22.023, 24.016] | 50.5 | 74.7 | 5.29 | ok |
| gdal-feature | 34.72 | 1.544 [1.525, 1.550] | 15.711 [15.305, 16.325] | 34.7 | 66.5 | 5.29 | ok |
| gdal-raster | 96.34 | 4.257 [4.224, 4.322] | 43.623 [42.092, 45.676] | 96.3 | 134.0 | 5.29 | ok |
| terrio-cli | 25.05 | 1.110 [1.087, 1.133] | 11.345 [10.975, 11.736] | 25.0 | 43.3 | 5.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 392.69 | 8.50 | skarve | 20 | none | -127.52 |
| skarve-skv | 392.69 | 8.50 | terrio-cli | 18 | none | -95.50 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 68.18 | — | 12.261 [12.096, 12.576] | 68.4 | 25.1 | 5.08 | ok |
| skarve-skv (P) | 5.54 | 0.082 [0.080, 0.083] | — | 5.9 | 11.2 | 5.08 | ok |
| cpp-feature | 57.73 | 0.847 [0.838, 0.856] | 10.481 [10.242, 10.672] | 90.3 | 84.0 | 5.28 | ok |
| cpp-raster | 65.74 | 0.957 [0.931, 0.982] | 11.740 [11.484, 12.394] | 118.8 | 103.9 | 5.28 | ok |
| cpp-parallel | 64.78 | 0.954 [0.934, 1.000] | 11.933 [11.526, 12.300] | 123.4 | 102.2 | 5.28 | ok |
| cpp-parallel-small | 59.32 | 0.863 [0.854, 0.898] | 10.734 [10.494, 10.848] | 127.2 | 95.1 | 5.28 | ok |
| gdal-feature | 54.32 | 0.789 [0.771, 0.825] | 9.836 [9.637, 10.026] | 88.4 | 87.6 | 5.28 | ok |
| gdal-raster | 87.40 | 1.283 [1.264, 1.302] | 15.779 [15.498, 16.128] | 206.1 | 137.8 | 5.28 | ok |
| terrio-cli | 45.64 | 0.664 [0.645, 0.687] | 8.320 [7.906, 8.585] | 64.4 | 58.0 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 240.47 | 8.50 | skarve | 4 | 4 | 572.95 |
| skarve-skv | 240.47 | 8.50 | terrio-cli | 6 | 6 | 285.92 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.36 | — | 13.240 [13.070, 13.352] | 67.3 | 25.1 | 5.08 | ok |
| skarve-skv (P) | 5.09 | 0.076 [0.075, 0.077] | — | 5.0 | 10.9 | 5.08 | ok |
| cpp-feature | 74.23 | 1.102 [1.087, 1.111] | 14.668 [14.299, 14.875] | 74.2 | 78.2 | 5.28 | ok |
| cpp-raster | 93.35 | 1.382 [1.362, 1.403] | 18.384 [17.881, 18.591] | 93.3 | 100.4 | 5.28 | ok |
| cpp-parallel | 94.94 | 1.403 [1.384, 1.425] | 18.544 [18.174, 18.970] | 94.9 | 105.6 | 5.28 | ok |
| cpp-parallel-small | 78.25 | 1.159 [1.147, 1.163] | 15.394 [15.122, 15.522] | 78.2 | 84.5 | 5.28 | ok |
| gdal-feature | 72.36 | 1.077 [1.052, 1.084] | 14.214 [13.893, 14.431] | 72.3 | 81.6 | 5.28 | ok |
| gdal-raster | 107.69 | 1.593 [1.581, 1.616] | 21.093 [20.958, 21.549] | 107.6 | 134.0 | 5.28 | ok |
| terrio-cli | 56.58 | 0.839 [0.831, 0.845] | 11.119 [10.925, 11.277] | 56.5 | 53.1 | 5.10 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 392.69 | 8.50 | skarve | 7 | 7 | 417.97 |
| skarve-skv | 392.69 | 8.50 | terrio-cli | 8 | 8 | 278.60 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 80.39 | — | 2.068 [1.989, 2.158] | 216.8 | 45.1 | 1,290.13 | ok |
| skarve-skv (P) | 38.49 | 0.484 [0.463, 0.503] | — | 72.5 | 17.0 | 1,290.13 | ok |
| cpp-feature | 189.56 | 2.360 [2.284, 2.439] | 4.924 [4.838, 4.947] | 189.9 | 97.0 | 1,315.02 | ok |
| cpp-raster | 162.32 | 2.003 [1.982, 2.083] | 4.214 [4.140, 4.280] | 218.8 | 103.9 | 1,315.02 | ok |
| cpp-parallel | 163.21 | 2.037 [1.950, 2.104] | 4.238 [4.173, 4.296] | 223.1 | 103.9 | 1,315.02 | ok |
| cpp-parallel-small | 160.07 | 2.004 [1.932, 2.058] | 4.183 [4.003, 4.252] | 310.6 | 120.6 | 1,315.02 | ok |
| gdal-feature | 185.66 | 2.307 [2.241, 2.382] | 4.790 [4.751, 4.865] | 185.9 | 96.2 | 1,315.02 | ok |
| gdal-raster | 181.45 | 2.263 [2.227, 2.359] | 4.712 [4.669, 4.792] | 305.4 | 139.4 | 1,315.02 | ok |
| terrio-cli | 170.44 | 2.122 [2.088, 2.228] | 4.431 [4.356, 4.521] | 415.3 | 75.8 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 240.47 | 8.50 | skarve | 6 | 6 | 299.38 |
| skarve-skv | 240.47 | 8.50 | cpp-parallel-small | 2 | 2 | 1,342.28 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 112.36 | — | 2.061 [2.043, 2.072] | 112.3 | 31.6 | 1,290.13 | ok |
| skarve-skv (P) | 54.46 | 0.485 [0.483, 0.489] | — | 54.4 | 13.6 | 1,290.13 | ok |
| cpp-feature | 185.95 | 1.655 [1.652, 1.668] | 3.403 [3.393, 3.442] | 185.9 | 99.6 | 1,315.02 | ok |
| cpp-raster | 190.14 | 1.692 [1.684, 1.704] | 3.491 [3.466, 3.507] | 190.0 | 100.7 | 1,315.02 | ok |
| cpp-parallel | 191.12 | 1.700 [1.694, 1.712] | 3.512 [3.467, 3.528] | 191.0 | 100.8 | 1,315.02 | ok |
| cpp-parallel-small | 187.42 | 1.672 [1.660, 1.681] | 3.430 [3.417, 3.473] | 187.3 | 100.7 | 1,315.02 | ok |
| gdal-feature | 180.60 | 1.609 [1.599, 1.622] | 3.317 [3.291, 3.327] | 180.5 | 98.7 | 1,315.02 | ok |
| gdal-raster | 201.38 | 1.793 [1.786, 1.805] | 3.698 [3.683, 3.712] | 201.3 | 135.8 | 1,315.02 | ok |
| terrio-cli | 150.64 | 1.343 [1.329, 1.353] | 2.762 [2.731, 2.796] | 150.5 | 68.4 | 1,292.39 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 392.69 | 8.50 | skarve | 7 | 7 | 356.75 |
| skarve-skv | 392.69 | 8.50 | terrio-cli | 5 | 5 | 861.43 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 129.04 | — | 4.728 [4.630, 4.812] | 457.6 | 53.5 | 816.91 | ok |
| skarve-skv (P) | 27.34 | 0.211 [0.208, 0.216] | — | 85.1 | 17.8 | 816.91 | ok |
| cpp-feature | 257.95 | 1.999 [1.977, 2.037] | 9.450 [9.346, 9.554] | 258.7 | 97.6 | 828.76 | ok |
| cpp-raster | 225.75 | 1.758 [1.713, 1.771] | 8.223 [8.186, 8.334] | 281.6 | 104.0 | 828.76 | ok |
| cpp-parallel | 227.23 | 1.759 [1.726, 1.784] | 8.343 [8.256, 8.418] | 287.4 | 104.1 | 828.76 | ok |
| cpp-parallel-small | 169.69 | 1.320 [1.278, 1.354] | 6.260 [6.031, 6.328] | 433.7 | 120.4 | 828.76 | ok |
| gdal-feature | 263.56 | 2.036 [2.022, 2.066] | 9.646 [9.549, 9.729] | 264.3 | 97.0 | 828.76 | ok |
| gdal-raster | 247.75 | 1.920 [1.890, 1.941] | 9.054 [9.019, 9.184] | 371.4 | 139.8 | 828.76 | ok |
| terrio-cli | 202.00 | 1.567 [1.503, 1.571] | 7.367 [7.215, 7.557] | 540.4 | 91.0 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 240.47 | 8.50 | skarve | 3 | 3 | 1,098.02 |
| skarve-skv | 240.47 | 8.50 | cpp-parallel-small | 2 | 2 | 1,615.49 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 109.82 | — | 1.899 [1.888, 1.920] | 109.7 | 31.1 | 816.91 | ok |
| skarve-skv (P) | 57.92 | 0.527 [0.521, 0.530] | — | 57.8 | 13.1 | 816.91 | ok |
| cpp-feature | 245.95 | 2.238 [2.199, 2.256] | 4.241 [4.224, 4.273] | 245.9 | 95.9 | 828.76 | ok |
| cpp-raster | 253.26 | 2.306 [2.271, 2.318] | 4.369 [4.360, 4.392] | 253.2 | 102.0 | 828.76 | ok |
| cpp-parallel | 254.59 | 2.313 [2.275, 2.323] | 4.389 [4.362, 4.416] | 254.5 | 102.1 | 828.76 | ok |
| cpp-parallel-small | 250.75 | 2.283 [2.258, 2.293] | 4.335 [4.322, 4.366] | 250.6 | 97.7 | 828.76 | ok |
| gdal-feature | 245.57 | 2.235 [2.226, 2.243] | 4.233 [4.223, 4.261] | 245.5 | 95.2 | 828.76 | ok |
| gdal-raster | 267.94 | 2.434 [2.401, 2.447] | 4.623 [4.603, 4.635] | 267.8 | 136.2 | 828.76 | ok |
| terrio-cli | 152.67 | 1.391 [1.368, 1.395] | 2.634 [2.628, 2.647] | 152.5 | 79.2 | 834.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 392.69 | 8.50 | skarve | 8 | 8 | 292.15 |
| skarve-skv | 392.69 | 8.50 | terrio-cli | 5 | 5 | 838.31 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 77.45 | — | 4.628 [4.595, 4.767] | 77.8 | 26.3 | 324.91 | ok |
| skarve-skv (P) | 16.75 | 0.216 [0.210, 0.218] | — | 19.9 | 13.6 | 324.91 | ok |
| cpp-feature | 97.76 | 1.259 [1.234, 1.269] | 5.804 [5.760, 5.882] | 97.7 | 79.2 | 331.28 | ok |
| cpp-raster | 84.35 | 1.085 [1.057, 1.102] | 5.040 [4.975, 5.083] | 140.0 | 102.7 | 331.28 | ok |
| cpp-parallel | 84.84 | 1.094 [1.075, 1.114] | 5.078 [5.025, 5.134] | 144.4 | 102.6 | 331.28 | ok |
| cpp-parallel-small | 74.50 | 0.950 [0.925, 1.001] | 4.446 [4.327, 4.653] | 144.7 | 95.3 | 331.28 | ok |
| gdal-feature | 95.39 | 1.231 [1.207, 1.245] | 5.695 [5.638, 5.754] | 95.6 | 79.3 | 331.27 | ok |
| gdal-raster | 109.29 | 1.409 [1.398, 1.425] | 6.525 [6.418, 6.626] | 231.2 | 137.7 | 331.27 | ok |
| terrio-cli | 110.56 | 1.417 [1.374, 1.431] | 6.545 [6.393, 6.764] | 185.3 | 62.0 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 240.47 | 8.50 | skarve | 4 | 4 | 562.76 |
| skarve-skv | 240.47 | 8.50 | cpp-parallel-small | 5 | 5 | 517.32 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 76.52 | — | 4.481 [4.420, 4.556] | 76.5 | 26.3 | 324.91 | ok |
| skarve-skv (P) | 17.20 | 0.223 [0.220, 0.226] | — | 17.1 | 12.5 | 324.91 | ok |
| cpp-feature | 93.95 | 1.218 [1.206, 1.235] | 5.463 [5.402, 5.524] | 93.9 | 79.1 | 331.28 | ok |
| cpp-raster | 112.28 | 1.466 [1.443, 1.480] | 6.580 [6.461, 6.707] | 112.2 | 99.7 | 331.28 | ok |
| cpp-parallel | 112.78 | 1.466 [1.435, 1.490] | 6.563 [6.543, 6.700] | 112.7 | 100.0 | 331.28 | ok |
| cpp-parallel-small | 95.75 | 1.242 [1.232, 1.263] | 5.573 [5.550, 5.600] | 95.7 | 80.2 | 331.28 | ok |
| gdal-feature | 91.86 | 1.201 [1.184, 1.210] | 5.381 [5.327, 5.395] | 91.8 | 79.0 | 331.27 | ok |
| gdal-raster | 128.51 | 1.666 [1.654, 1.692] | 7.476 [7.439, 7.526] | 128.4 | 134.1 | 331.27 | ok |
| terrio-cli | 106.98 | 1.397 [1.386, 1.407] | 6.242 [6.217, 6.303] | 106.9 | 56.4 | 325.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 392.69 | 8.50 | skarve | 7 | 7 | 385.13 |
| skarve-skv | 392.69 | 8.50 | gdal-feature | 6 | 6 | 590.60 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 60.71 | — | 0.994 [0.956, 1.006] | 156.4 | 18.4 | 5,182.06 | ok |
| skarve-skv (P) | 61.11 | 1.006 [0.994, 1.046] | — | 155.0 | 18.6 | 5,182.06 | ok |
| cpp-feature | 243.48 | 4.007 [3.958, 4.016] | 3.984 [3.812, 4.025] | 243.4 | 126.8 | 5,332.48 | ok |
| cpp-raster | 240.34 | 3.949 [3.910, 3.969] | 3.923 [3.752, 3.969] | 240.2 | 130.3 | 5,332.48 | ok |
| cpp-parallel | 246.16 | 4.057 [4.018, 4.068] | 4.024 [3.870, 4.053] | 249.8 | 130.5 | 5,332.48 | ok |
| cpp-parallel-small | 246.75 | 4.064 [3.989, 4.077] | 4.029 [3.865, 4.065] | 250.3 | 130.7 | 5,332.48 | ok |
| gdal-feature | 235.02 | 3.847 [3.836, 3.877] | 3.849 [3.672, 3.864] | 234.9 | 124.5 | 5,332.48 | ok |
| gdal-raster | 232.45 | 3.820 [3.796, 3.835] | 3.797 [3.628, 3.839] | 232.4 | 127.4 | 5,332.48 | ok |
| terrio-cli | 334.25 | 5.454 [5.269, 5.551] | 5.470 [5.230, 5.509] | 894.6 | 67.5 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.46 | 0.12 | skarve | no finite | none | -17.07 |
| skarve-skv | 6.46 | 0.12 | gdal-raster | 1 | 1 | 2,211.18 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 114.76 | — | 0.984 [0.975, 0.989] | 114.7 | 16.0 | 5,182.06 | ok |
| skarve-skv (P) | 116.41 | 1.017 [1.012, 1.026] | — | 116.3 | 16.2 | 5,182.06 | ok |
| cpp-feature | 242.75 | 2.122 [2.111, 2.137] | 2.083 [2.064, 2.103] | 242.6 | 126.9 | 5,332.48 | ok |
| cpp-raster | 240.32 | 2.096 [2.080, 2.108] | 2.065 [2.051, 2.071] | 240.2 | 130.3 | 5,332.48 | ok |
| cpp-parallel | 241.18 | 2.103 [2.096, 2.135] | 2.071 [2.050, 2.095] | 241.1 | 130.6 | 5,332.48 | ok |
| cpp-parallel-small | 240.57 | 2.104 [2.091, 2.124] | 2.067 [2.050, 2.087] | 240.5 | 130.5 | 5,332.48 | ok |
| gdal-feature | 235.76 | 2.058 [2.051, 2.068] | 2.022 [2.008, 2.037] | 235.6 | 124.5 | 5,332.48 | ok |
| gdal-raster | 232.86 | 2.036 [2.024, 2.041] | 2.002 [1.982, 2.005] | 232.8 | 127.4 | 5,332.48 | ok |
| terrio-cli | 277.95 | 2.417 [2.410, 2.442] | 2.390 [2.364, 2.399] | 277.9 | 61.7 | 5,185.74 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.25 | 0.12 | skarve | no finite | none | -33.13 |
| skarve-skv | 6.25 | 0.12 | gdal-raster | 1 | 1 | 1,505.95 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.22 | — | 1.436 [1.431, 1.462] | 131.8 | 38.8 | 1,266.65 | ok |
| skarve-skv (P) | 28.15 | 0.696 [0.684, 0.699] | — | 88.6 | 18.2 | 1,266.65 | ok |
| cpp-feature | 163.65 | 4.022 [3.951, 4.127] | 5.804 [5.697, 5.959] | 165.9 | 107.6 | 1,264.43 | ok |
| cpp-raster | 132.85 | 3.288 [3.218, 3.355] | 4.718 [4.557, 4.806] | 165.0 | 94.2 | 1,264.43 | ok |
| cpp-parallel | 135.54 | 3.385 [3.272, 3.495] | 4.823 [4.611, 4.916] | 171.7 | 94.8 | 1,264.43 | ok |
| cpp-parallel-small | 132.44 | 3.292 [3.173, 3.360] | 4.690 [4.616, 4.831] | 250.9 | 141.6 | 1,264.43 | ok |
| gdal-feature | 162.30 | 4.026 [3.925, 4.088] | 5.767 [5.630, 5.889] | 165.9 | 106.6 | 1,264.43 | ok |
| gdal-raster | 128.96 | 3.203 [3.115, 3.302] | 4.594 [4.398, 4.633] | 211.7 | 137.8 | 1,264.43 | ok |
| terrio-cli | 307.78 | 7.650 [7.168, 7.739] | 11.019 [10.198, 11.160] | 888.0 | 99.3 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 75.26 | 2.21 | skarve | 7 | 7 | 84.78 |
| skarve-skv | 75.26 | 2.21 | gdal-raster | 1 | 1 | 1,236.31 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Output KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 69.96 | — | 1.316 [1.300, 1.329] | 69.9 | 30.2 | 1,266.65 | ok |
| skarve-skv (P) | 52.86 | 0.760 [0.753, 0.769] | — | 52.8 | 14.5 | 1,266.65 | ok |
| cpp-feature | 136.95 | 1.969 [1.936, 1.991] | 2.580 [2.563, 2.594] | 136.9 | 109.3 | 1,264.43 | ok |
| cpp-raster | 152.94 | 2.191 [2.112, 2.224] | 2.875 [2.801, 2.897] | 152.8 | 112.1 | 1,264.43 | ok |
| cpp-parallel | 153.41 | 2.213 [2.144, 2.244] | 2.901 [2.832, 2.946] | 153.3 | 112.4 | 1,264.43 | ok |
| cpp-parallel-small | 148.11 | 2.131 [2.029, 2.155] | 2.797 [2.776, 2.810] | 148.0 | 112.3 | 1,264.43 | ok |
| gdal-feature | 119.63 | 1.719 [1.669, 1.741] | 2.263 [2.247, 2.288] | 119.5 | 108.3 | 1,264.43 | ok |
| gdal-raster | 153.31 | 2.193 [2.114, 2.244] | 2.900 [2.829, 2.913] | 153.2 | 156.9 | 1,264.43 | ok |
| terrio-cli | 225.29 | 3.206 [3.091, 3.289] | 4.252 [4.208, 4.284] | 225.2 | 93.5 | 1,310.37 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 122.59 | 2.21 | skarve | 8 | 8 | 101.17 |
| skarve-skv | 122.59 | 2.21 | gdal-feature | 2 | 2 | 758.58 |

## Lossless COG conversion on other hosts · [gha-52079575036-161032878672](https://github.com/FlorentCf/skarve/actions/runs/52079575036/job/161032878672)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/f110ffa80b958cf3dbb0c18fa3f45bf902139b15)

The original TIFF is the common starting file. The -cog suffix denotes the costed conversion to a lossless tiled COG. SKV is also compiled from the original file.

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.86 | — | 9.218 [8.864, 9.774] | 10.336 [9.449, 10.991] | 21.1 | 56.4 | ok |
| skarve-skv (P) | 2.25 | 0.108 [0.102, 0.113] | — | 1.064 [1.027, 1.181] | 2.5 | 50.3 | ok |
| exact-feature | 12.79 | 0.614 [0.605, 0.619] | 5.685 [5.443, 6.033] | 6.327 [5.829, 6.677] | 12.8 | 97.8 | ok |
| exact-raster | 20.61 | 0.975 [0.966, 1.000] | 9.122 [8.770, 9.637] | 10.107 [9.318, 10.619] | 62.8 | 142.2 | ok |
| gdal-feature | 12.88 | 0.621 [0.607, 0.629] | 5.755 [5.461, 6.062] | 6.402 [5.868, 6.727] | 12.9 | 97.5 | ok |
| gdal-raster | 50.37 | 2.403 [2.281, 2.469] | 22.281 [21.251, 23.597] | 24.130 [23.334, 26.414] | 142.9 | 178.4 | ok |
| terrio | 10.29 | 0.496 [0.483, 0.501] | 4.602 [4.358, 4.868] | 5.105 [4.657, 5.417] | 11.5 | 80.1 | ok |
| cogzilla | 14.29 | 0.683 [0.660, 0.700] | 6.410 [6.017, 6.752] | 6.935 [6.459, 7.264] | 14.5 | 253.1 | ok |
| skarve-cog (P) | 2.02 | 0.097 [0.091, 0.106] | 0.940 [0.847, 0.974] | — | 2.3 | 50.5 | ok |
| exact-feature-cog (P) | 3.33 | 0.160 [0.155, 0.162] | 1.470 [1.418, 1.511] | 1.601 [1.543, 1.726] | 3.3 | 91.8 | ok |
| exact-raster-cog (P) | 12.25 | 0.593 [0.581, 0.649] | 5.663 [5.227, 6.122] | 6.321 [5.660, 6.709] | 38.3 | 110.1 | ok |
| gdal-feature-cog (P) | 3.30 | 0.158 [0.156, 0.160] | 1.471 [1.381, 1.588] | 1.630 [1.486, 1.678] | 3.3 | 91.5 | ok |
| gdal-raster-cog (P) | 34.62 | 1.651 [1.620, 1.789] | 15.381 [14.754, 17.265] | 17.456 [16.131, 18.099] | 99.0 | 146.1 | ok |
| terrio-cog (P) | 2.16 | 0.104 [0.099, 0.108] | 0.957 [0.915, 1.003] | 1.036 [0.969, 1.113] | 3.3 | 69.4 | ok |
| cogzilla-cog (P) | 4.43 | 0.211 [0.204, 0.217] | 1.961 [1.866, 2.044] | 2.147 [2.000, 2.250] | 4.7 | 243.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 192.25 | 8.50 | skarve | 11 | 11 | 51.41 |
| skarve-skv | 192.25 | 8.50 | terrio | 24 | none | -84.84 |
| skarve-cog | 103.86 | 8.46 | skarve | 6 | 6 | 142.16 |
| skarve-cog | 103.86 | 8.46 | terrio | 13 | 13 | 5.91 |
| exact-feature-cog | 103.86 | 8.46 | skarve | 6 | 6 | 125.83 |
| exact-feature-cog | 103.86 | 8.46 | terrio | 15 | none | -10.43 |
| exact-feature-cog | 103.86 | 8.46 | exact-feature | 11 | 11 | 20.90 |
| exact-raster-cog | 103.86 | 8.46 | skarve | 13 | 13 | 2.55 |
| exact-raster-cog | 103.86 | 8.46 | terrio | no finite | none | -133.71 |
| exact-raster-cog | 103.86 | 8.46 | exact-raster | 13 | none | -2.52 |
| gdal-feature-cog | 103.86 | 8.46 | skarve | 6 | 6 | 126.17 |
| gdal-feature-cog | 103.86 | 8.46 | terrio | 15 | none | -10.08 |
| gdal-feature-cog | 103.86 | 8.46 | gdal-feature | 11 | 11 | 22.10 |
| gdal-raster-cog | 103.86 | 8.46 | skarve | no finite | none | -292.88 |
| gdal-raster-cog | 103.86 | 8.46 | terrio | no finite | none | -429.14 |
| gdal-raster-cog | 103.86 | 8.46 | gdal-raster | 7 | 8 | 84.51 |
| terrio-cog | 103.86 | 8.46 | skarve | 6 | 6 | 140.86 |
| terrio-cog | 103.86 | 8.46 | terrio | 13 | 13 | 4.60 |
| cogzilla-cog | 103.86 | 8.46 | skarve | 7 | 7 | 111.63 |
| cogzilla-cog | 103.86 | 8.46 | terrio | 18 | none | -24.63 |
| cogzilla-cog | 103.86 | 8.46 | cogzilla | 11 | 11 | 24.67 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.73 | — | 10.260 [10.071, 10.759] | 10.952 [10.504, 11.938] | 20.7 | 62.8 | ok |
| skarve-skv (P) | 2.04 | 0.097 [0.093, 0.099] | — | 1.080 [1.008, 1.129] | 2.0 | 51.2 | ok |
| exact-feature | 12.88 | 0.622 [0.607, 0.631] | 6.350 [6.184, 6.716] | 6.935 [6.614, 7.124] | 12.9 | 97.9 | ok |
| exact-raster | 53.13 | 2.467 [2.108, 2.683] | 25.629 [21.632, 27.040] | 25.873 [23.125, 29.914] | 53.1 | 134.1 | ok |
| gdal-feature | 12.93 | 0.624 [0.619, 0.637] | 6.351 [6.207, 6.856] | 6.892 [6.705, 7.424] | 12.9 | 97.4 | ok |
| gdal-raster | 75.02 | 3.615 [3.479, 3.702] | 36.614 [35.658, 39.065] | 39.156 [37.344, 42.925] | 75.0 | 172.7 | ok |
| terrio | 9.87 | 0.480 [0.463, 0.494] | 4.890 [4.751, 5.225] | 5.192 [5.080, 5.897] | 9.8 | 80.1 | ok |
| cogzilla | 14.42 | 0.697 [0.688, 0.708] | 7.184 [6.806, 7.617] | 7.635 [7.118, 8.411] | 14.3 | 251.5 | ok |
| skarve-cog (P) | 1.90 | 0.091 [0.084, 0.095] | 0.926 [0.886, 0.992] | — | 1.8 | 50.8 | ok |
| exact-feature-cog (P) | 3.38 | 0.161 [0.155, 0.169] | 1.660 [1.598, 1.803] | 1.830 [1.705, 1.912] | 3.4 | 91.6 | ok |
| exact-raster-cog (P) | 35.41 | 1.717 [1.681, 1.721] | 17.414 [17.144, 18.495] | 18.796 [17.374, 20.545] | 35.4 | 127.0 | ok |
| gdal-feature-cog (P) | 3.39 | 0.165 [0.153, 0.169] | 1.686 [1.607, 1.785] | 1.821 [1.660, 1.969] | 3.4 | 91.6 | ok |
| gdal-raster-cog (P) | 55.22 | 2.529 [2.272, 2.707] | 26.399 [24.636, 27.322] | 27.264 [26.000, 29.513] | 55.1 | 178.6 | ok |
| terrio-cog (P) | 1.70 | 0.081 [0.079, 0.085] | 0.850 [0.803, 0.877] | 0.918 [0.823, 0.990] | 1.7 | 69.2 | ok |
| cogzilla-cog (P) | 4.34 | 0.204 [0.185, 0.212] | 2.133 [2.026, 2.160] | 2.249 [2.189, 2.343] | 4.3 | 243.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 322.00 | 8.50 | skarve | 18 | none | -76.86 |
| skarve-skv | 322.00 | 8.50 | terrio | 42 | none | -217.44 |
| skarve-cog | 199.64 | 8.46 | skarve | 11 | 11 | 47.20 |
| skarve-cog | 199.64 | 8.46 | terrio | 26 | none | -93.38 |
| exact-feature-cog | 199.64 | 8.46 | skarve | 12 | 12 | 28.04 |
| exact-feature-cog | 199.64 | 8.46 | terrio | 31 | none | -112.54 |
| exact-feature-cog | 199.64 | 8.46 | exact-feature | 22 | none | -74.52 |
| exact-raster-cog | 199.64 | 8.46 | skarve | no finite | none | -387.53 |
| exact-raster-cog | 199.64 | 8.46 | terrio | no finite | none | -528.11 |
| exact-raster-cog | 199.64 | 8.46 | exact-raster | 12 | none | -7.33 |
| gdal-feature-cog | 199.64 | 8.46 | skarve | 12 | 12 | 27.61 |
| gdal-feature-cog | 199.64 | 8.46 | terrio | 31 | none | -112.97 |
| gdal-feature-cog | 199.64 | 8.46 | gdal-feature | 21 | none | -74.26 |
| gdal-raster-cog | 199.64 | 8.46 | skarve | no finite | none | -609.12 |
| gdal-raster-cog | 199.64 | 8.46 | terrio | no finite | none | -749.70 |
| gdal-raster-cog | 199.64 | 8.46 | gdal-raster | 11 | 9 | 97.41 |
| terrio-cog | 199.64 | 8.46 | skarve | 11 | 11 | 49.55 |
| terrio-cog | 199.64 | 8.46 | terrio | 25 | none | -91.02 |
| cogzilla-cog | 199.64 | 8.46 | skarve | 13 | 12 | 16.61 |
| cogzilla-cog | 199.64 | 8.46 | terrio | 37 | none | -123.96 |
| cogzilla-cog | 199.64 | 8.46 | cogzilla | 20 | none | -66.84 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.91 | — | 14.139 [13.928, 14.670] | 12.333 [12.008, 12.517] | 68.0 | 67.3 | ok |
| skarve-skv (P) | 4.77 | 0.071 [0.068, 0.072] | — | 0.881 [0.850, 0.898] | 5.1 | 50.9 | ok |
| exact-feature | 27.05 | 0.400 [0.391, 0.410] | 5.690 [5.380, 5.951] | 4.903 [4.751, 5.176] | 52.7 | 125.6 | ok |
| exact-raster | 27.94 | 0.411 [0.405, 0.428] | 5.854 [5.675, 6.386] | 5.092 [5.006, 5.364] | 70.0 | 151.8 | ok |
| gdal-feature | 26.69 | 0.392 [0.386, 0.404] | 5.660 [5.461, 5.740] | 4.884 [4.785, 4.996] | 52.7 | 128.4 | ok |
| gdal-raster | 56.09 | 0.832 [0.804, 0.868] | 11.652 [11.454, 12.157] | 10.255 [10.058, 10.420] | 149.0 | 180.3 | ok |
| terrio | 31.17 | 0.456 [0.387, 0.471] | 6.528 [5.385, 6.811] | 5.675 [4.751, 5.884] | 46.2 | 112.2 | ok |
| cogzilla | 44.25 | 0.651 [0.644, 0.668] | 9.266 [9.080, 9.518] | 8.122 [7.920, 8.362] | 70.5 | 342.3 | ok |
| skarve-cog (P) | 5.52 | 0.081 [0.080, 0.083] | 1.135 [1.114, 1.176] | — | 5.8 | 53.2 | ok |
| exact-feature-cog (P) | 12.20 | 0.179 [0.175, 0.187] | 2.516 [2.443, 2.705] | 2.222 [2.167, 2.294] | 15.6 | 104.6 | ok |
| exact-raster-cog (P) | 20.31 | 0.298 [0.287, 0.305] | 4.196 [4.067, 4.288] | 3.680 [3.589, 3.751] | 45.6 | 116.8 | ok |
| gdal-feature-cog (P) | 11.61 | 0.171 [0.168, 0.180] | 2.493 [2.356, 2.538] | 2.140 [2.063, 2.225] | 15.7 | 108.9 | ok |
| gdal-raster-cog (P) | 43.13 | 0.637 [0.619, 0.660] | 8.825 [8.618, 9.621] | 7.763 [7.692, 8.328] | 111.4 | 148.4 | ok |
| terrio-cog (P) | 7.94 | 0.117 [0.114, 0.120] | 1.671 [1.620, 1.722] | 1.436 [1.386, 1.493] | 12.1 | 80.7 | ok |
| cogzilla-cog (P) | 28.14 | 0.416 [0.404, 0.428] | 5.891 [5.748, 6.092] | 5.161 [5.050, 5.212] | 31.3 | 279.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 192.25 | 8.50 | skarve | 4 | 4 | 626.75 |
| skarve-skv | 192.25 | 8.50 | gdal-feature | 9 | 9 | 95.81 |
| skarve-cog | 103.86 | 8.46 | skarve | 2 | 2 | 706.05 |
| skarve-cog | 103.86 | 8.46 | gdal-feature | 5 | 5 | 175.11 |
| exact-feature-cog | 103.86 | 8.46 | skarve | 2 | 2 | 619.18 |
| exact-feature-cog | 103.86 | 8.46 | gdal-feature | 8 | 7 | 88.25 |
| exact-feature-cog | 103.86 | 8.46 | exact-feature | 7 | 7 | 93.24 |
| exact-raster-cog | 103.86 | 8.46 | skarve | 3 | 3 | 514.06 |
| exact-raster-cog | 103.86 | 8.46 | gdal-feature | 17 | none | -16.87 |
| exact-raster-cog | 103.86 | 8.46 | exact-raster | 14 | 13 | 6.44 |
| gdal-feature-cog | 103.86 | 8.46 | skarve | 2 | 2 | 623.76 |
| gdal-feature-cog | 103.86 | 8.46 | gdal-feature | 7 | 7 | 92.83 |
| gdal-raster-cog | 103.86 | 8.46 | skarve | 5 | 5 | 207.16 |
| gdal-raster-cog | 103.86 | 8.46 | gdal-feature | no finite | none | -323.78 |
| gdal-raster-cog | 103.86 | 8.46 | gdal-raster | 9 | 8 | 66.05 |
| terrio-cog | 103.86 | 8.46 | skarve | 2 | 2 | 674.50 |
| terrio-cog | 103.86 | 8.46 | gdal-feature | 6 | 6 | 143.56 |
| terrio-cog | 103.86 | 8.46 | terrio | 5 | 5 | 182.00 |
| cogzilla-cog | 103.86 | 8.46 | skarve | 3 | 3 | 410.85 |
| cogzilla-cog | 103.86 | 8.46 | gdal-feature | no finite | none | -120.09 |
| cogzilla-cog | 103.86 | 8.46 | cogzilla | 7 | 7 | 107.24 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 65.86 | — | 14.315 [14.032, 14.488] | 13.152 [12.696, 13.548] | 65.8 | 67.6 | ok |
| skarve-skv (P) | 4.63 | 0.070 [0.069, 0.071] | — | 0.918 [0.869, 0.943] | 4.6 | 51.6 | ok |
| exact-feature | 44.83 | 0.682 [0.673, 0.685] | 9.652 [9.550, 10.068] | 8.974 [8.652, 9.101] | 44.8 | 109.5 | ok |
| exact-raster | 60.23 | 0.910 [0.879, 0.923] | 13.015 [11.420, 13.240] | 11.836 [10.551, 12.293] | 60.1 | 139.9 | ok |
| gdal-feature | 45.23 | 0.682 [0.674, 0.693] | 9.801 [9.564, 9.880] | 8.896 [8.809, 9.224] | 45.2 | 114.8 | ok |
| gdal-raster | 81.75 | 1.243 [1.220, 1.249] | 17.794 [17.358, 17.995] | 16.375 [15.876, 16.546] | 81.7 | 172.2 | ok |
| terrio | 33.79 | 0.511 [0.494, 0.523] | 7.295 [7.033, 7.751] | 6.689 [6.580, 6.919] | 33.8 | 96.8 | ok |
| cogzilla | 57.95 | 0.875 [0.830, 0.905] | 12.624 [11.653, 13.135] | 11.647 [10.544, 11.851] | 57.9 | 308.8 | ok |
| skarve-cog (P) | 5.01 | 0.076 [0.074, 0.079] | 1.090 [1.060, 1.151] | — | 5.0 | 53.2 | ok |
| exact-feature-cog (P) | 13.52 | 0.206 [0.203, 0.209] | 2.929 [2.878, 3.037] | 2.717 [2.605, 2.763] | 13.5 | 99.8 | ok |
| exact-raster-cog (P) | 34.56 | 0.522 [0.515, 0.530] | 7.467 [7.303, 7.690] | 6.860 [6.726, 7.031] | 34.5 | 129.1 | ok |
| gdal-feature-cog (P) | 14.68 | 0.223 [0.218, 0.233] | 3.175 [3.083, 3.344] | 2.924 [2.788, 3.151] | 14.7 | 103.8 | ok |
| gdal-raster-cog (P) | 55.95 | 0.848 [0.840, 0.852] | 12.053 [11.809, 12.450] | 11.120 [10.659, 11.379] | 55.9 | 164.9 | ok |
| terrio-cog (P) | 8.68 | 0.131 [0.130, 0.147] | 1.875 [1.839, 2.105] | 1.743 [1.711, 1.915] | 8.7 | 80.6 | ok |
| cogzilla-cog (P) | 28.13 | 0.429 [0.414, 0.442] | 6.130 [5.815, 6.364] | 5.562 [5.344, 5.835] | 28.1 | 268.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 322.00 | 8.50 | skarve | 6 | 6 | 476.04 |
| skarve-skv | 322.00 | 8.50 | terrio | 12 | 12 | 57.75 |
| skarve-cog | 199.64 | 8.46 | skarve | 4 | 4 | 592.78 |
| skarve-cog | 199.64 | 8.46 | terrio | 7 | 7 | 174.49 |
| exact-feature-cog | 199.64 | 8.46 | skarve | 4 | 4 | 482.00 |
| exact-feature-cog | 199.64 | 8.46 | terrio | 10 | 10 | 63.71 |
| exact-feature-cog | 199.64 | 8.46 | exact-feature | 7 | 7 | 208.31 |
| exact-raster-cog | 199.64 | 8.46 | skarve | 7 | 7 | 206.71 |
| exact-raster-cog | 199.64 | 8.46 | terrio | no finite | none | -211.57 |
| exact-raster-cog | 199.64 | 8.46 | exact-raster | 8 | 9 | 115.72 |
| gdal-feature-cog | 199.64 | 8.46 | skarve | 4 | 4 | 464.89 |
| gdal-feature-cog | 199.64 | 8.46 | terrio | 11 | 11 | 46.60 |
| gdal-feature-cog | 199.64 | 8.46 | gdal-feature | 7 | 7 | 192.98 |
| gdal-raster-cog | 199.64 | 8.46 | skarve | 21 | none | -67.88 |
| gdal-raster-cog | 199.64 | 8.46 | terrio | no finite | none | -486.17 |
| gdal-raster-cog | 199.64 | 8.46 | gdal-raster | 8 | 8 | 136.84 |
| terrio-cog | 199.64 | 8.46 | skarve | 4 | 4 | 541.03 |
| terrio-cog | 199.64 | 8.46 | terrio | 8 | 9 | 122.74 |
| cogzilla-cog | 199.64 | 8.46 | skarve | 6 | 6 | 291.82 |
| cogzilla-cog | 199.64 | 8.46 | terrio | 36 | none | -126.47 |
| cogzilla-cog | 199.64 | 8.46 | cogzilla | 7 | 7 | 181.66 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.24 | — | 6.484 [6.446, 6.594] | 6.207 [6.087, 6.316] | 72.5 | 69.1 | ok |
| skarve-skv (P) | 11.14 | 0.154 [0.152, 0.155] | — | 0.959 [0.924, 0.961] | 12.3 | 54.0 | ok |
| exact-feature | 53.15 | 0.736 [0.731, 0.748] | 4.815 [4.752, 4.869] | 4.558 [4.479, 4.643] | 53.2 | 117.0 | ok |
| exact-raster | 34.26 | 0.476 [0.464, 0.494] | 3.080 [3.002, 3.204] | 2.934 [2.880, 3.009] | 76.1 | 143.7 | ok |
| gdal-feature | 52.71 | 0.729 [0.724, 0.732] | 4.725 [4.640, 4.865] | 4.518 [4.386, 4.603] | 52.5 | 120.5 | ok |
| gdal-raster | 61.50 | 0.847 [0.839, 0.883] | 5.529 [5.454, 5.691] | 5.242 [5.076, 5.490] | 152.4 | 179.1 | ok |
| terrio | 43.28 | 0.600 [0.535, 0.615] | 3.965 [3.462, 4.035] | 3.684 [3.319, 3.894] | 70.7 | 113.5 | ok |
| cogzilla | 72.14 | 1.000 [0.987, 1.005] | 6.490 [6.431, 6.554] | 6.181 [6.095, 6.251] | 72.4 | 264.5 | ok |
| skarve-cog (P) | 11.69 | 0.161 [0.158, 0.164] | 1.043 [1.041, 1.083] | — | 12.8 | 56.3 | ok |
| exact-feature-cog (P) | 22.02 | 0.304 [0.300, 0.309] | 1.990 [1.919, 2.016] | 1.873 [1.825, 1.913] | 24.8 | 101.0 | ok |
| exact-raster-cog (P) | 25.99 | 0.360 [0.356, 0.369] | 2.346 [2.317, 2.412] | 2.223 [2.181, 2.314] | 52.0 | 111.4 | ok |
| gdal-feature-cog (P) | 22.02 | 0.305 [0.302, 0.311] | 1.988 [1.950, 2.031] | 1.899 [1.855, 1.930] | 24.7 | 101.5 | ok |
| gdal-raster-cog (P) | 47.61 | 0.661 [0.646, 0.666] | 4.262 [4.224, 4.334] | 4.055 [3.972, 4.159] | 110.8 | 147.4 | ok |
| terrio-cog (P) | 23.20 | 0.322 [0.314, 0.331] | 2.085 [2.061, 2.128] | 1.999 [1.925, 2.050] | 43.0 | 85.5 | ok |
| cogzilla-cog (P) | 43.84 | 0.608 [0.601, 0.611] | 3.948 [3.905, 3.982] | 3.763 [3.699, 3.822] | 48.0 | 250.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 192.25 | 8.50 | skarve | 4 | 4 | 602.70 |
| skarve-skv | 192.25 | 8.50 | exact-raster | 9 | 9 | 112.75 |
| skarve-cog | 103.86 | 8.46 | skarve | 2 | 2 | 683.59 |
| skarve-cog | 103.86 | 8.46 | exact-raster | 5 | 5 | 193.63 |
| exact-feature-cog | 103.86 | 8.46 | skarve | 3 | 3 | 549.48 |
| exact-feature-cog | 103.86 | 8.46 | exact-raster | 9 | 9 | 59.52 |
| exact-feature-cog | 103.86 | 8.46 | exact-feature | 4 | 4 | 304.80 |
| exact-raster-cog | 103.86 | 8.46 | skarve | 3 | 3 | 495.34 |
| exact-raster-cog | 103.86 | 8.46 | exact-raster | 13 | 13 | 5.38 |
| gdal-feature-cog | 103.86 | 8.46 | skarve | 3 | 3 | 547.89 |
| gdal-feature-cog | 103.86 | 8.46 | exact-raster | 9 | 9 | 57.93 |
| gdal-feature-cog | 103.86 | 8.46 | gdal-feature | 4 | 4 | 294.06 |
| gdal-raster-cog | 103.86 | 8.46 | skarve | 5 | 5 | 216.02 |
| gdal-raster-cog | 103.86 | 8.46 | exact-raster | no finite | none | -273.94 |
| gdal-raster-cog | 103.86 | 8.46 | gdal-raster | 8 | 8 | 80.56 |
| terrio-cog | 103.86 | 8.46 | skarve | 3 | 3 | 533.21 |
| terrio-cog | 103.86 | 8.46 | exact-raster | 10 | 10 | 43.25 |
| terrio-cog | 103.86 | 8.46 | terrio | 6 | 6 | 144.13 |
| cogzilla-cog | 103.86 | 8.46 | skarve | 4 | 4 | 265.11 |
| cogzilla-cog | 103.86 | 8.46 | exact-raster | no finite | none | -224.85 |
| cogzilla-cog | 103.86 | 8.46 | cogzilla | 4 | 4 | 262.36 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.10 | — | 6.303 [6.270, 6.411] | 6.075 [5.911, 6.174] | 71.1 | 69.3 | ok |
| skarve-skv (P) | 11.24 | 0.159 [0.156, 0.159] | — | 0.957 [0.942, 0.968] | 11.2 | 53.3 | ok |
| exact-feature | 53.98 | 0.761 [0.751, 0.764] | 4.794 [4.761, 4.863] | 4.608 [4.483, 4.660] | 54.0 | 106.9 | ok |
| exact-raster | 67.26 | 0.947 [0.920, 0.962] | 6.012 [5.763, 6.069] | 5.674 [5.469, 5.874] | 67.2 | 135.2 | ok |
| gdal-feature | 50.27 | 0.702 [0.677, 0.713] | 4.429 [4.307, 4.566] | 4.176 [4.056, 4.379] | 50.2 | 109.9 | ok |
| gdal-raster | 87.34 | 1.231 [1.213, 1.249] | 7.747 [7.685, 7.964] | 7.442 [7.213, 7.678] | 87.2 | 171.4 | ok |
| terrio | 54.95 | 0.770 [0.763, 0.773] | 4.882 [4.767, 4.949] | 4.634 [4.525, 4.753] | 54.4 | 96.6 | ok |
| cogzilla | 69.93 | 0.985 [0.976, 0.993] | 6.231 [6.163, 6.264] | 5.992 [5.802, 6.069] | 69.8 | 266.0 | ok |
| skarve-cog (P) | 11.68 | 0.165 [0.162, 0.169] | 1.045 [1.033, 1.062] | — | 11.6 | 55.3 | ok |
| exact-feature-cog (P) | 23.09 | 0.323 [0.322, 0.328] | 2.071 [2.031, 2.080] | 1.968 [1.902, 2.012] | 23.0 | 95.4 | ok |
| exact-raster-cog (P) | 40.67 | 0.574 [0.567, 0.578] | 3.640 [3.595, 3.671] | 3.489 [3.386, 3.565] | 40.6 | 127.9 | ok |
| gdal-feature-cog (P) | 21.97 | 0.309 [0.303, 0.317] | 1.967 [1.932, 1.984] | 1.872 [1.819, 1.889] | 21.9 | 95.5 | ok |
| gdal-raster-cog (P) | 60.48 | 0.854 [0.835, 0.891] | 5.408 [5.296, 5.674] | 5.196 [4.998, 5.428] | 60.4 | 165.5 | ok |
| terrio-cog (P) | 32.45 | 0.458 [0.450, 0.472] | 2.890 [2.869, 2.967] | 2.779 [2.729, 2.810] | 32.3 | 80.9 | ok |
| cogzilla-cog (P) | 45.99 | 0.645 [0.642, 0.653] | 4.073 [4.053, 4.117] | 3.938 [3.821, 3.996] | 46.0 | 248.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 322.00 | 8.50 | skarve | 6 | 6 | 456.93 |
| skarve-skv | 322.00 | 8.50 | gdal-feature | 9 | 9 | 178.25 |
| skarve-cog | 199.64 | 8.46 | skarve | 4 | 4 | 571.82 |
| skarve-cog | 199.64 | 8.46 | gdal-feature | 6 | 6 | 293.14 |
| exact-feature-cog | 199.64 | 8.46 | skarve | 5 | 5 | 425.03 |
| exact-feature-cog | 199.64 | 8.46 | gdal-feature | 8 | 8 | 146.34 |
| exact-feature-cog | 199.64 | 8.46 | exact-feature | 7 | 7 | 201.83 |
| exact-raster-cog | 199.64 | 8.46 | skarve | 7 | 7 | 193.57 |
| exact-raster-cog | 199.64 | 8.46 | gdal-feature | 21 | none | -85.11 |
| exact-raster-cog | 199.64 | 8.46 | exact-raster | 8 | 8 | 125.71 |
| gdal-feature-cog | 199.64 | 8.46 | skarve | 5 | 5 | 438.78 |
| gdal-feature-cog | 199.64 | 8.46 | gdal-feature | 8 | 8 | 160.10 |
| gdal-raster-cog | 199.64 | 8.46 | skarve | 19 | none | -72.16 |
| gdal-raster-cog | 199.64 | 8.46 | gdal-feature | no finite | none | -350.84 |
| gdal-raster-cog | 199.64 | 8.46 | gdal-raster | 8 | 8 | 141.90 |
| terrio-cog | 199.64 | 8.46 | skarve | 6 | 6 | 300.54 |
| terrio-cog | 199.64 | 8.46 | gdal-feature | 12 | 12 | 21.86 |
| terrio-cog | 199.64 | 8.46 | terrio | 9 | 10 | 85.81 |
| cogzilla-cog | 199.64 | 8.46 | skarve | 8 | 8 | 127.39 |
| cogzilla-cog | 199.64 | 8.46 | gdal-feature | 47 | none | -151.29 |
| cogzilla-cog | 199.64 | 8.46 | cogzilla | 9 | 9 | 112.25 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 58.86 | — | 2.461 [2.287, 2.551] | 2.261 [2.110, 2.366] | 168.5 | 96.9 | ok |
| skarve-skv (P) | 25.02 | 0.406 [0.392, 0.437] | — | 0.929 [0.894, 0.951] | 40.0 | 59.2 | ok |
| exact-feature | 109.82 | 1.854 [1.723, 1.899] | 4.403 [4.291, 4.497] | 4.064 [3.964, 4.136] | 108.6 | 128.3 | ok |
| exact-raster | 74.80 | 1.262 [1.181, 1.299] | 2.990 [2.950, 3.036] | 2.776 [2.738, 2.842] | 117.3 | 144.4 | ok |
| gdal-feature | 99.60 | 1.622 [1.560, 1.726] | 3.957 [3.911, 4.066] | 3.691 [3.638, 3.762] | 97.3 | 128.2 | ok |
| gdal-raster | 90.93 | 1.525 [1.430, 1.581] | 3.656 [3.587, 3.686] | 3.370 [3.322, 3.476] | 182.7 | 180.2 | ok |
| terrio | 41.41 | 0.684 [0.602, 0.733] | 1.657 [1.524, 1.743] | 1.533 [1.375, 1.627] | 99.0 | 128.6 | ok |
| cogzilla | 190.85 | 3.239 [2.989, 3.310] | 7.571 [7.520, 7.689] | 7.062 [6.962, 7.271] | 191.0 | 273.2 | ok |
| skarve-cog (P) | 27.03 | 0.442 [0.423, 0.474] | 1.076 [1.052, 1.119] | — | 41.4 | 70.6 | ok |
| exact-feature-cog (P) | 90.46 | 1.545 [1.417, 1.566] | 3.623 [3.568, 3.658] | 3.344 [3.307, 3.445] | 94.5 | 114.9 | ok |
| exact-raster-cog (P) | 67.15 | 1.141 [1.055, 1.170] | 2.685 [2.658, 2.714] | 2.485 [2.464, 2.549] | 93.4 | 112.6 | ok |
| gdal-feature-cog (P) | 74.68 | 1.271 [1.172, 1.305] | 2.981 [2.957, 3.013] | 2.761 [2.752, 2.814] | 78.6 | 113.3 | ok |
| gdal-raster-cog (P) | 76.95 | 1.307 [1.201, 1.344] | 3.099 [3.041, 3.156] | 2.848 [2.823, 2.933] | 141.8 | 148.2 | ok |
| terrio-cog (P) | 29.07 | 0.493 [0.460, 0.514] | 1.168 [1.139, 1.193] | 1.080 [1.059, 1.109] | 96.9 | 130.1 | ok |
| cogzilla-cog (P) | 169.05 | 2.843 [2.661, 2.922] | 6.747 [6.638, 6.839] | 6.250 [6.192, 6.418] | 177.7 | 266.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 192.25 | 8.50 | skarve | 6 | 6 | 269.77 |
| skarve-skv | 192.25 | 8.50 | terrio | 12 | 13 | 13.74 |
| skarve-cog | 103.86 | 8.46 | skarve | 4 | 4 | 330.69 |
| skarve-cog | 103.86 | 8.46 | terrio | 8 | 8 | 74.65 |
| exact-feature-cog | 103.86 | 8.46 | skarve | no finite | none | -494.88 |
| exact-feature-cog | 103.86 | 8.46 | terrio | no finite | none | -750.92 |
| exact-feature-cog | 103.86 | 8.46 | exact-feature | 6 | 5 | 144.48 |
| exact-raster-cog | 103.86 | 8.46 | skarve | no finite | none | -191.45 |
| exact-raster-cog | 103.86 | 8.46 | terrio | no finite | none | -447.48 |
| exact-raster-cog | 103.86 | 8.46 | exact-raster | 14 | none | -4.24 |
| gdal-feature-cog | 103.86 | 8.46 | skarve | no finite | none | -289.82 |
| gdal-feature-cog | 103.86 | 8.46 | terrio | no finite | none | -545.86 |
| gdal-feature-cog | 103.86 | 8.46 | gdal-feature | 5 | 5 | 212.58 |
| gdal-raster-cog | 103.86 | 8.46 | skarve | no finite | none | -322.01 |
| gdal-raster-cog | 103.86 | 8.46 | terrio | no finite | none | -578.05 |
| gdal-raster-cog | 103.86 | 8.46 | gdal-raster | 8 | 8 | 76.23 |
| terrio-cog | 103.86 | 8.46 | skarve | 4 | 4 | 302.81 |
| terrio-cog | 103.86 | 8.46 | terrio | 9 | 10 | 46.78 |
| cogzilla-cog | 103.86 | 8.46 | skarve | no finite | none | -1,512.37 |
| cogzilla-cog | 103.86 | 8.46 | terrio | no finite | none | -1,768.41 |
| cogzilla-cog | 103.86 | 8.46 | cogzilla | 5 | 6 | 178.30 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 91.62 | — | 2.771 [2.740, 2.781] | 2.570 [2.553, 2.590] | 91.6 | 75.8 | ok |
| skarve-skv (P) | 33.17 | 0.361 [0.360, 0.365] | — | 0.929 [0.917, 0.945] | 33.1 | 55.6 | ok |
| exact-feature | 109.73 | 1.196 [1.184, 1.206] | 3.305 [3.270, 3.340] | 3.061 [3.052, 3.097] | 109.7 | 119.9 | ok |
| exact-raster | 97.87 | 1.069 [1.061, 1.075] | 2.952 [2.920, 2.997] | 2.738 [2.725, 2.788] | 97.8 | 136.4 | ok |
| gdal-feature | 97.10 | 1.061 [1.054, 1.065] | 2.927 [2.906, 2.949] | 2.721 [2.702, 2.757] | 97.0 | 120.1 | ok |
| gdal-raster | 118.12 | 1.284 [1.277, 1.294] | 3.550 [3.507, 3.591] | 3.295 [3.279, 3.321] | 118.0 | 172.6 | ok |
| terrio | 71.94 | 0.784 [0.771, 0.795] | 2.161 [2.127, 2.180] | 1.999 [1.983, 2.043] | 71.9 | 129.0 | ok |
| cogzilla | 189.29 | 2.059 [2.051, 2.085] | 5.729 [5.674, 5.752] | 5.317 [5.258, 5.356] | 189.3 | 274.9 | ok |
| skarve-cog (P) | 35.72 | 0.389 [0.386, 0.392] | 1.077 [1.058, 1.091] | — | 35.7 | 66.7 | ok |
| exact-feature-cog (P) | 88.78 | 0.967 [0.939, 0.975] | 2.673 [2.589, 2.677] | 2.484 [2.431, 2.501] | 88.7 | 105.0 | ok |
| exact-raster-cog (P) | 80.96 | 0.881 [0.877, 0.892] | 2.436 [2.423, 2.458] | 2.264 [2.243, 2.311] | 80.9 | 129.7 | ok |
| gdal-feature-cog (P) | 67.95 | 0.740 [0.738, 0.744] | 2.047 [2.039, 2.059] | 1.901 [1.886, 1.926] | 67.9 | 105.2 | ok |
| gdal-raster-cog (P) | 100.31 | 1.091 [1.085, 1.108] | 3.017 [3.001, 3.036] | 2.811 [2.775, 2.838] | 100.3 | 181.0 | ok |
| terrio-cog (P) | 64.09 | 0.702 [0.692, 0.722] | 1.935 [1.918, 1.987] | 1.796 [1.782, 1.852] | 64.1 | 115.8 | ok |
| cogzilla-cog (P) | 174.50 | 1.904 [1.890, 1.928] | 5.270 [5.225, 5.308] | 4.879 [4.834, 4.933] | 174.5 | 263.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 322.00 | 8.50 | skarve | 6 | 6 | 438.04 |
| skarve-skv | 322.00 | 8.50 | terrio | 9 | 9 | 177.19 |
| skarve-cog | 199.64 | 8.46 | skarve | 4 | 4 | 527.98 |
| skarve-cog | 199.64 | 8.46 | terrio | 6 | 6 | 267.13 |
| exact-feature-cog | 199.64 | 8.46 | skarve | 71 | none | -152.72 |
| exact-feature-cog | 199.64 | 8.46 | terrio | no finite | none | -413.57 |
| exact-feature-cog | 199.64 | 8.46 | exact-feature | 10 | 10 | 80.28 |
| exact-raster-cog | 199.64 | 8.46 | skarve | 19 | none | -61.82 |
| exact-raster-cog | 199.64 | 8.46 | terrio | no finite | none | -322.67 |
| exact-raster-cog | 199.64 | 8.46 | exact-raster | 12 | 12 | 29.08 |
| gdal-feature-cog | 199.64 | 8.46 | skarve | 9 | 9 | 108.03 |
| gdal-feature-cog | 199.64 | 8.46 | terrio | 51 | none | -152.82 |
| gdal-feature-cog | 199.64 | 8.46 | gdal-feature | 7 | 7 | 179.47 |
| gdal-raster-cog | 199.64 | 8.46 | skarve | no finite | none | -310.24 |
| gdal-raster-cog | 199.64 | 8.46 | terrio | no finite | none | -571.09 |
| gdal-raster-cog | 199.64 | 8.46 | gdal-raster | 12 | 12 | 27.96 |
| terrio-cog | 199.64 | 8.46 | skarve | 8 | 8 | 150.38 |
| terrio-cog | 199.64 | 8.46 | terrio | 26 | none | -110.47 |
| cogzilla-cog | 199.64 | 8.46 | skarve | no finite | none | -1,277.19 |
| cogzilla-cog | 199.64 | 8.46 | terrio | no finite | none | -1,538.04 |
| cogzilla-cog | 199.64 | 8.46 | cogzilla | 14 | none | -7.14 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 110.82 | — | 5.717 [5.388, 5.806] | 5.526 [5.359, 5.746] | 399.6 | 110.4 | ok |
| skarve-skv (P) | 19.57 | 0.175 [0.172, 0.186] | — | 0.977 [0.926, 1.026] | 62.5 | 61.8 | ok |
| exact-feature | 287.79 | 2.603 [2.470, 2.618] | 14.695 [13.897, 14.994] | 14.393 [13.622, 14.805] | 280.4 | 146.4 | ok |
| exact-raster | 204.06 | 1.850 [1.776, 1.864] | 10.418 [9.916, 10.701] | 10.193 [9.882, 10.406] | 245.9 | 148.9 | ok |
| gdal-feature | 186.04 | 1.689 [1.604, 1.715] | 9.524 [9.097, 9.806] | 9.331 [8.889, 9.479] | 182.2 | 140.5 | ok |
| gdal-raster | 175.32 | 1.593 [1.524, 1.597] | 8.985 [8.426, 9.174] | 8.767 [8.477, 8.957] | 270.1 | 180.6 | ok |
| terrio | 45.48 | 0.405 [0.392, 0.425] | 2.291 [2.188, 2.392] | 2.224 [2.111, 2.401] | 113.5 | 156.8 | ok |
| cogzilla | 433.66 | 3.922 [3.772, 3.938] | 22.184 [20.941, 22.614] | 21.603 [20.853, 22.179] | 433.8 | 283.8 | ok |
| skarve-cog (P) | 20.02 | 0.181 [0.174, 0.187] | 1.024 [0.975, 1.080] | — | 61.0 | 73.5 | ok |
| exact-feature-cog (P) | 276.54 | 2.495 [2.407, 2.513] | 13.893 [13.441, 14.480] | 13.774 [13.299, 14.152] | 275.3 | 114.4 | ok |
| exact-raster-cog (P) | 196.79 | 1.783 [1.707, 1.790] | 10.098 [9.558, 10.243] | 9.847 [9.432, 9.997] | 222.6 | 131.3 | ok |
| gdal-feature-cog (P) | 181.42 | 1.627 [1.594, 1.642] | 9.376 [8.732, 9.443] | 9.016 [8.676, 9.396] | 186.9 | 113.2 | ok |
| gdal-raster-cog (P) | 163.06 | 1.470 [1.418, 1.481] | 8.361 [7.853, 8.474] | 8.145 [7.782, 8.358] | 232.6 | 148.7 | ok |
| terrio-cog (P) | 38.24 | 0.344 [0.327, 0.347] | 1.931 [1.800, 2.016] | 1.892 [1.797, 1.930] | 116.8 | 145.0 | ok |
| cogzilla-cog (P) | 417.57 | 3.778 [3.622, 3.799] | 21.381 [20.173, 21.756] | 20.892 [20.130, 21.334] | 421.2 | 277.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 192.25 | 8.50 | skarve | 3 | 3 | 1,004.44 |
| skarve-skv | 192.25 | 8.50 | terrio | 8 | 8 | 140.39 |
| skarve-cog | 103.86 | 8.46 | skarve | 2 | 2 | 1,086.91 |
| skarve-cog | 103.86 | 8.46 | terrio | 5 | 4 | 222.86 |
| exact-feature-cog | 103.86 | 8.46 | skarve | no finite | none | -2,238.54 |
| exact-feature-cog | 103.86 | 8.46 | terrio | no finite | none | -3,102.58 |
| exact-feature-cog | 103.86 | 8.46 | exact-feature | 10 | 11 | 35.77 |
| exact-raster-cog | 103.86 | 8.46 | skarve | no finite | none | -1,207.52 |
| exact-raster-cog | 103.86 | 8.46 | terrio | no finite | none | -2,071.57 |
| exact-raster-cog | 103.86 | 8.46 | exact-raster | 15 | none | -4.31 |
| gdal-feature-cog | 103.86 | 8.46 | skarve | no finite | none | -1,009.74 |
| gdal-feature-cog | 103.86 | 8.46 | terrio | no finite | none | -1,873.79 |
| gdal-feature-cog | 103.86 | 8.46 | gdal-feature | 23 | none | -34.83 |
| gdal-raster-cog | 103.86 | 8.46 | skarve | no finite | none | -765.95 |
| gdal-raster-cog | 103.86 | 8.46 | terrio | no finite | none | -1,630.00 |
| gdal-raster-cog | 103.86 | 8.46 | gdal-raster | 9 | 9 | 60.19 |
| terrio-cog | 103.86 | 8.46 | skarve | 2 | 2 | 858.45 |
| terrio-cog | 103.86 | 8.46 | terrio | 15 | none | -5.60 |
| cogzilla-cog | 103.86 | 8.46 | skarve | no finite | none | -4,079.88 |
| cogzilla-cog | 103.86 | 8.46 | terrio | no finite | none | -4,943.93 |
| cogzilla-cog | 103.86 | 8.46 | cogzilla | 7 | 7 | 102.98 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 98.18 | — | 2.196 [2.181, 2.222] | 2.239 [2.208, 2.247] | 98.1 | 81.6 | ok |
| skarve-skv (P) | 44.54 | 0.455 [0.450, 0.459] | — | 1.018 [1.010, 1.027] | 44.4 | 55.1 | ok |
| exact-feature | 274.68 | 2.790 [2.777, 2.824] | 6.167 [6.129, 6.175] | 6.246 [6.201, 6.298] | 274.6 | 122.6 | ok |
| exact-raster | 226.89 | 2.325 [2.299, 2.332] | 5.095 [5.086, 5.122] | 5.183 [5.134, 5.220] | 226.8 | 139.2 | ok |
| gdal-feature | 171.02 | 1.742 [1.721, 1.759] | 3.836 [3.787, 3.868] | 3.876 [3.826, 3.971] | 170.9 | 122.3 | ok |
| gdal-raster | 197.53 | 2.018 [1.999, 2.035] | 4.438 [4.423, 4.461] | 4.507 [4.484, 4.547] | 197.5 | 173.2 | ok |
| terrio | 87.88 | 0.897 [0.892, 0.910] | 1.978 [1.955, 1.997] | 2.013 [1.980, 2.034] | 87.8 | 145.6 | ok |
| cogzilla | 436.28 | 4.448 [4.423, 4.488] | 9.825 [9.727, 9.859] | 9.965 [9.889, 10.032] | 436.2 | 285.0 | ok |
| skarve-cog (P) | 43.92 | 0.447 [0.445, 0.453] | 0.982 [0.974, 0.991] | — | 43.8 | 69.1 | ok |
| exact-feature-cog (P) | 247.99 | 2.538 [2.507, 2.547] | 5.587 [5.548, 5.593] | 5.659 [5.605, 5.697] | 248.0 | 110.3 | ok |
| exact-raster-cog (P) | 209.53 | 2.139 [2.121, 2.156] | 4.706 [4.688, 4.724] | 4.783 [4.751, 4.817] | 209.4 | 131.6 | ok |
| gdal-feature-cog (P) | 147.60 | 1.506 [1.497, 1.514] | 3.318 [3.299, 3.326] | 3.382 [3.334, 3.386] | 147.6 | 109.2 | ok |
| gdal-raster-cog (P) | 177.95 | 1.824 [1.803, 1.831] | 4.001 [3.981, 4.012] | 4.073 [4.031, 4.100] | 177.9 | 181.9 | ok |
| terrio-cog (P) | 80.63 | 0.824 [0.809, 0.839] | 1.814 [1.792, 1.836] | 1.843 [1.813, 1.863] | 80.6 | 125.4 | ok |
| cogzilla-cog (P) | 420.34 | 4.283 [4.258, 4.325] | 9.438 [9.401, 9.488] | 9.582 [9.535, 9.674] | 420.2 | 270.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 322.00 | 8.50 | skarve | 7 | 7 | 372.77 |
| skarve-skv | 322.00 | 8.50 | terrio | 8 | 8 | 246.82 |
| skarve-cog | 199.64 | 8.46 | skarve | 4 | 4 | 504.15 |
| skarve-cog | 199.64 | 8.46 | terrio | 5 | 5 | 378.20 |
| exact-feature-cog | 199.64 | 8.46 | skarve | no finite | none | -2,150.72 |
| exact-feature-cog | 199.64 | 8.46 | terrio | no finite | none | -2,276.67 |
| exact-feature-cog | 199.64 | 8.46 | exact-feature | 8 | 8 | 139.12 |
| exact-raster-cog | 199.64 | 8.46 | skarve | no finite | none | -1,652.35 |
| exact-raster-cog | 199.64 | 8.46 | terrio | no finite | none | -1,778.31 |
| exact-raster-cog | 199.64 | 8.46 | exact-raster | 12 | 12 | 31.07 |
| gdal-feature-cog | 199.64 | 8.46 | skarve | no finite | none | -843.74 |
| gdal-feature-cog | 199.64 | 8.46 | terrio | no finite | none | -969.69 |
| gdal-feature-cog | 199.64 | 8.46 | gdal-feature | 9 | 9 | 103.03 |
| gdal-raster-cog | 199.64 | 8.46 | skarve | no finite | none | -1,241.81 |
| gdal-raster-cog | 199.64 | 8.46 | terrio | no finite | none | -1,367.76 |
| gdal-raster-cog | 199.64 | 8.46 | gdal-raster | 11 | 11 | 54.70 |
| terrio-cog | 199.64 | 8.46 | skarve | 12 | 12 | 23.67 |
| terrio-cog | 199.64 | 8.46 | terrio | 28 | none | -102.29 |
| cogzilla-cog | 199.64 | 8.46 | skarve | no finite | none | -4,394.55 |
| cogzilla-cog | 199.64 | 8.46 | terrio | no finite | none | -4,520.50 |
| cogzilla-cog | 199.64 | 8.46 | cogzilla | 13 | 13 | 8.61 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.65 | — | 1.098 [0.872, 1.156] | 1.167 [1.033, 1.222] | 56.8 | 60.6 | ok |
| skarve-skv (P) | 23.99 | 0.911 [0.865, 1.147] | — | 1.056 [1.020, 1.184] | 50.1 | 61.1 | ok |
| exact-feature | 47.47 | 1.780 [1.712, 2.004] | 1.977 [1.745, 2.046] | 2.088 [2.047, 2.128] | 47.5 | 95.3 | ok |
| exact-raster | 41.10 | 1.535 [1.488, 1.724] | 1.724 [1.504, 1.770] | 1.797 [1.775, 1.822] | 41.1 | 98.3 | ok |
| gdal-feature | 27.46 | 1.038 [0.988, 1.159] | 1.150 [1.009, 1.182] | 1.200 [1.183, 1.221] | 27.5 | 93.7 | ok |
| gdal-raster | 27.95 | 1.048 [1.001, 1.177] | 1.160 [1.025, 1.200] | 1.221 [1.206, 1.243] | 28.0 | 96.7 | ok |
| terrio | 36.72 | 1.368 [1.307, 1.542] | 1.513 [1.345, 1.568] | 1.597 [1.559, 1.641] | 126.1 | 89.6 | ok |
| cogzilla | 78.25 | 2.936 [2.819, 3.304] | 3.261 [2.881, 3.334] | 3.412 [3.383, 3.484] | 78.6 | 247.8 | ok |
| skarve-cog (P) | 22.97 | 0.857 [0.818, 0.968] | 0.947 [0.844, 0.980] | — | 48.2 | 60.5 | ok |
| exact-feature-cog (P) | 47.99 | 1.792 [1.732, 2.027] | 2.000 [1.756, 2.071] | 2.112 [2.066, 2.126] | 48.0 | 95.5 | ok |
| exact-raster-cog (P) | 41.43 | 1.541 [1.500, 1.749] | 1.721 [1.522, 1.778] | 1.813 [1.785, 1.845] | 41.4 | 98.1 | ok |
| gdal-feature-cog (P) | 27.72 | 1.040 [0.996, 1.166] | 1.152 [1.014, 1.198] | 1.212 [1.191, 1.245] | 27.7 | 93.7 | ok |
| gdal-raster-cog (P) | 28.25 | 1.059 [1.016, 1.191] | 1.178 [1.052, 1.201] | 1.235 [1.222, 1.262] | 28.3 | 96.5 | ok |
| terrio-cog (P) | 36.34 | 1.372 [1.325, 1.545] | 1.511 [1.345, 1.553] | 1.595 [1.566, 1.646] | 125.8 | 90.0 | ok |
| cogzilla-cog (P) | 78.23 | 2.927 [2.811, 3.281] | 3.281 [2.857, 3.362] | 3.414 [3.372, 3.517] | 78.5 | 247.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.49 | 0.12 | skarve | 3 | 7 | 9.16 |
| skarve-skv | 5.49 | 0.12 | gdal-feature | 2 | 4 | 29.03 |
| skarve-cog | 11.48 | 0.09 | skarve | 4 | 5 | 28.51 |
| skarve-cog | 11.48 | 0.09 | gdal-feature | 3 | 3 | 48.38 |
| exact-feature-cog | 11.48 | 0.09 | skarve | no finite | none | -298.63 |
| exact-feature-cog | 11.48 | 0.09 | gdal-feature | no finite | none | -278.76 |
| exact-feature-cog | 11.48 | 0.09 | exact-feature | no finite | none | -16.40 |
| exact-raster-cog | 11.48 | 0.09 | skarve | no finite | none | -212.39 |
| exact-raster-cog | 11.48 | 0.09 | gdal-feature | no finite | none | -192.52 |
| exact-raster-cog | 11.48 | 0.09 | exact-raster | no finite | none | -15.30 |
| gdal-feature-cog | 11.48 | 0.09 | skarve | no finite | none | -35.26 |
| gdal-feature-cog | 11.48 | 0.09 | gdal-feature | no finite | none | -15.39 |
| gdal-raster-cog | 11.48 | 0.09 | skarve | no finite | none | -41.94 |
| gdal-raster-cog | 11.48 | 0.09 | gdal-feature | no finite | none | -22.07 |
| gdal-raster-cog | 11.48 | 0.09 | gdal-raster | no finite | none | -15.16 |
| terrio-cog | 11.48 | 0.09 | skarve | no finite | none | -148.54 |
| terrio-cog | 11.48 | 0.09 | gdal-feature | no finite | none | -128.67 |
| terrio-cog | 11.48 | 0.09 | terrio | 31 | none | -10.14 |
| cogzilla-cog | 11.48 | 0.09 | skarve | no finite | none | -692.81 |
| cogzilla-cog | 11.48 | 0.09 | gdal-feature | no finite | none | -672.94 |
| cogzilla-cog | 11.48 | 0.09 | cogzilla | 507 | none | -11.91 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.10 | — | 0.959 [0.950, 0.969] | 1.013 [1.005, 1.029] | 41.0 | 56.3 | ok |
| skarve-skv (P) | 42.83 | 1.043 [1.032, 1.053] | — | 1.059 [1.056, 1.069] | 42.8 | 56.5 | ok |
| exact-feature | 47.03 | 1.147 [1.136, 1.154] | 1.097 [1.093, 1.104] | 1.165 [1.157, 1.170] | 47.0 | 95.3 | ok |
| exact-raster | 40.97 | 0.995 [0.987, 1.005] | 0.952 [0.948, 0.960] | 1.011 [1.002, 1.018] | 40.9 | 98.3 | ok |
| gdal-feature | 27.75 | 0.675 [0.669, 0.683] | 0.647 [0.645, 0.648] | 0.685 [0.680, 0.691] | 27.7 | 93.8 | ok |
| gdal-raster | 27.89 | 0.676 [0.671, 0.685] | 0.650 [0.647, 0.654] | 0.691 [0.686, 0.692] | 27.8 | 96.6 | ok |
| terrio | 84.06 | 2.047 [2.026, 2.060] | 1.957 [1.941, 1.970] | 2.080 [2.058, 2.087] | 84.1 | 85.8 | ok |
| cogzilla | 77.75 | 1.891 [1.876, 1.906] | 1.815 [1.805, 1.820] | 1.924 [1.910, 1.939] | 77.7 | 248.2 | ok |
| skarve-cog (P) | 40.51 | 0.988 [0.972, 0.995] | 0.944 [0.936, 0.947] | — | 40.5 | 56.5 | ok |
| exact-feature-cog (P) | 47.28 | 1.152 [1.138, 1.161] | 1.103 [1.101, 1.109] | 1.170 [1.163, 1.178] | 47.3 | 95.2 | ok |
| exact-raster-cog (P) | 41.26 | 1.003 [0.993, 1.009] | 0.960 [0.950, 0.965] | 1.016 [1.010, 1.029] | 41.2 | 98.4 | ok |
| gdal-feature-cog (P) | 27.53 | 0.673 [0.667, 0.675] | 0.643 [0.639, 0.646] | 0.683 [0.675, 0.686] | 27.5 | 93.6 | ok |
| gdal-raster-cog (P) | 28.23 | 0.686 [0.680, 0.692] | 0.659 [0.654, 0.662] | 0.698 [0.691, 0.704] | 28.2 | 96.7 | ok |
| terrio-cog (P) | 83.98 | 2.036 [2.025, 2.063] | 1.957 [1.947, 1.968] | 2.073 [2.043, 2.087] | 83.9 | 85.9 | ok |
| cogzilla-cog (P) | 77.99 | 1.899 [1.880, 1.914] | 1.820 [1.809, 1.829] | 1.927 [1.915, 1.937] | 77.9 | 248.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.62 | 0.12 | skarve | no finite | none | -28.53 |
| skarve-skv | 5.62 | 0.12 | gdal-feature | no finite | none | -202.79 |
| skarve-cog | 10.91 | 0.09 | skarve | 19 | none | -3.12 |
| skarve-cog | 10.91 | 0.09 | gdal-feature | no finite | none | -177.38 |
| exact-feature-cog | 10.91 | 0.09 | skarve | no finite | none | -92.04 |
| exact-feature-cog | 10.91 | 0.09 | gdal-feature | no finite | none | -266.30 |
| exact-feature-cog | 10.91 | 0.09 | exact-feature | no finite | none | -14.61 |
| exact-raster-cog | 10.91 | 0.09 | skarve | no finite | none | -11.06 |
| exact-raster-cog | 10.91 | 0.09 | gdal-feature | no finite | none | -185.32 |
| exact-raster-cog | 10.91 | 0.09 | exact-raster | no finite | none | -13.06 |
| gdal-feature-cog | 10.91 | 0.09 | skarve | 1 | 1 | 165.45 |
| gdal-feature-cog | 10.91 | 0.09 | gdal-feature | 51 | none | -8.81 |
| gdal-raster-cog | 10.91 | 0.09 | skarve | 1 | 1 | 157.15 |
| gdal-raster-cog | 10.91 | 0.09 | gdal-feature | no finite | none | -17.11 |
| gdal-raster-cog | 10.91 | 0.09 | gdal-raster | no finite | none | -15.07 |
| terrio-cog | 10.91 | 0.09 | skarve | no finite | none | -566.56 |
| terrio-cog | 10.91 | 0.09 | gdal-feature | no finite | none | -740.82 |
| terrio-cog | 10.91 | 0.09 | terrio | 148 | none | -9.76 |
| cogzilla-cog | 10.91 | 0.09 | skarve | no finite | none | -490.40 |
| cogzilla-cog | 10.91 | 0.09 | gdal-feature | no finite | none | -664.66 |
| cogzilla-cog | 10.91 | 0.09 | cogzilla | no finite | none | -13.50 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.40 | — | 1.479 [1.438, 1.527] | 1.468 [1.418, 1.493] | 94.8 | 89.0 | ok |
| skarve-skv (P) | 19.07 | 0.676 [0.655, 0.695] | — | 0.985 [0.974, 1.001] | 58.2 | 63.2 | ok |
| exact-feature | 239.12 | 8.413 [8.262, 8.677] | 12.503 [12.377, 12.637] | 12.332 [12.165, 12.526] | 241.5 | 145.8 | ok |
| exact-raster | 159.72 | 5.626 [5.499, 5.807] | 8.397 [8.275, 8.540] | 8.284 [8.198, 8.428] | 185.5 | 147.4 | ok |
| gdal-feature | 76.18 | 2.662 [2.596, 2.766] | 3.983 [3.874, 4.063] | 3.927 [3.846, 3.968] | 83.8 | 123.6 | ok |
| gdal-raster | 63.75 | 2.263 [2.171, 2.312] | 3.343 [3.265, 3.383] | 3.296 [3.163, 3.335] | 131.6 | 167.7 | ok |
| terrio | 49.56 | 1.766 [1.706, 1.804] | 2.644 [2.553, 2.693] | 2.573 [2.523, 2.627] | 146.2 | 166.4 | ok |
| cogzilla | 472.98 | 16.613 [16.420, 17.107] | 24.828 [24.436, 25.257] | 24.482 [24.259, 24.620] | 473.2 | 300.1 | ok |
| skarve-cog (P) | 19.30 | 0.681 [0.670, 0.705] | 1.015 [0.999, 1.027] | — | 58.8 | 79.2 | ok |
| exact-feature-cog (P) | 248.27 | 8.755 [8.571, 9.083] | 13.027 [12.741, 13.358] | 12.836 [12.608, 13.074] | 253.2 | 144.6 | ok |
| exact-raster-cog (P) | 156.34 | 5.491 [5.387, 5.701] | 8.244 [8.036, 8.266] | 8.045 [7.962, 8.248] | 170.4 | 143.2 | ok |
| gdal-feature-cog (P) | 82.45 | 2.904 [2.831, 2.999] | 4.320 [4.242, 4.427] | 4.257 [4.213, 4.302] | 97.6 | 120.5 | ok |
| gdal-raster-cog (P) | 59.73 | 2.102 [2.022, 2.159] | 3.121 [3.023, 3.205] | 3.087 [2.980, 3.123] | 113.7 | 163.4 | ok |
| terrio-cog (P) | 48.25 | 1.691 [1.678, 1.750] | 2.541 [2.482, 2.595] | 2.510 [2.473, 2.544] | 149.6 | 161.2 | ok |
| cogzilla-cog (P) | 483.14 | 17.040 [16.761, 17.512] | 25.322 [24.896, 25.860] | 25.032 [24.862, 25.122] | 483.2 | 290.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 63.43 | 2.21 | skarve | 7 | 7 | 58.15 |
| skarve-skv | 63.43 | 2.21 | terrio | 3 | 3 | 337.99 |
| skarve-cog | 56.41 | 2.10 | skarve | 7 | 7 | 60.80 |
| skarve-cog | 56.41 | 2.10 | terrio | 2 | 2 | 340.64 |
| exact-feature-cog | 56.41 | 2.10 | skarve | no finite | none | -2,917.00 |
| exact-feature-cog | 56.41 | 2.10 | terrio | no finite | none | -2,637.16 |
| exact-feature-cog | 56.41 | 2.10 | exact-feature | no finite | none | -187.54 |
| exact-raster-cog | 56.41 | 2.10 | skarve | no finite | none | -1,718.02 |
| exact-raster-cog | 56.41 | 2.10 | terrio | no finite | none | -1,438.18 |
| exact-raster-cog | 56.41 | 2.10 | exact-raster | 17 | none | -7.09 |
| gdal-feature-cog | 56.41 | 2.10 | skarve | no finite | none | -756.58 |
| gdal-feature-cog | 56.41 | 2.10 | terrio | no finite | none | -476.74 |
| gdal-feature-cog | 56.41 | 2.10 | gdal-feature | no finite | none | -143.85 |
| gdal-raster-cog | 56.41 | 2.10 | skarve | no finite | none | -462.75 |
| gdal-raster-cog | 56.41 | 2.10 | terrio | no finite | none | -182.91 |
| gdal-raster-cog | 56.41 | 2.10 | gdal-raster | 15 | none | -3.39 |
| terrio-cog | 56.41 | 2.10 | skarve | no finite | none | -317.77 |
| terrio-cog | 56.41 | 2.10 | terrio | 43 | none | -37.94 |
| cogzilla-cog | 56.41 | 2.10 | skarve | no finite | none | -5,968.44 |
| cogzilla-cog | 56.41 | 2.10 | terrio | no finite | none | -5,688.60 |
| cogzilla-cog | 56.41 | 2.10 | cogzilla | no finite | none | -187.90 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 52.83 | — | 1.452 [1.418, 1.478] | 1.320 [1.278, 1.350] | 52.7 | 72.5 | ok |
| skarve-skv (P) | 36.26 | 0.689 [0.676, 0.705] | — | 0.913 [0.882, 0.924] | 36.2 | 57.7 | ok |
| exact-feature | 224.33 | 4.226 [4.174, 4.323] | 6.157 [6.074, 6.233] | 5.589 [5.483, 5.701] | 224.2 | 122.7 | ok |
| exact-raster | 168.22 | 3.195 [3.159, 3.234] | 4.632 [4.570, 4.686] | 4.216 [4.122, 4.295] | 168.2 | 147.5 | ok |
| gdal-feature | 43.94 | 0.831 [0.828, 0.846] | 1.209 [1.205, 1.221] | 1.100 [1.077, 1.119] | 43.9 | 120.1 | ok |
| gdal-raster | 83.99 | 1.606 [1.553, 1.627] | 2.309 [2.259, 2.338] | 2.122 [2.027, 2.148] | 83.9 | 187.1 | ok |
| terrio | 98.50 | 1.856 [1.846, 1.872] | 2.716 [2.657, 2.725] | 2.461 [2.413, 2.506] | 98.4 | 146.8 | ok |
| cogzilla | 470.81 | 8.901 [8.834, 9.012] | 12.978 [12.865, 13.083] | 11.827 [11.540, 11.980] | 470.8 | 298.6 | ok |
| skarve-cog (P) | 39.86 | 0.758 [0.741, 0.782] | 1.096 [1.083, 1.133] | — | 39.8 | 75.0 | ok |
| exact-feature-cog (P) | 212.12 | 3.988 [3.935, 4.076] | 5.856 [5.706, 5.895] | 5.289 [5.171, 5.410] | 212.1 | 118.6 | ok |
| exact-raster-cog (P) | 158.00 | 3.014 [2.966, 3.041] | 4.349 [4.318, 4.388] | 3.969 [3.863, 4.049] | 158.0 | 143.6 | ok |
| gdal-feature-cog (P) | 33.31 | 0.633 [0.625, 0.638] | 0.919 [0.909, 0.926] | 0.834 [0.814, 0.850] | 33.3 | 116.6 | ok |
| gdal-raster-cog (P) | 70.49 | 1.326 [1.309, 1.371] | 1.925 [1.889, 2.000] | 1.748 [1.724, 1.826] | 70.4 | 203.2 | ok |
| terrio-cog (P) | 98.65 | 1.857 [1.831, 1.925] | 2.721 [2.658, 2.746] | 2.457 [2.415, 2.528] | 98.6 | 143.3 | ok |
| cogzilla-cog (P) | 469.72 | 8.915 [8.811, 9.011] | 12.940 [12.818, 13.056] | 11.767 [11.517, 11.947] | 469.7 | 292.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 110.94 | 2.21 | skarve | 7 | 7 | 101.23 |
| skarve-skv | 110.94 | 2.21 | gdal-feature | 15 | none | -6.46 |
| skarve-cog | 107.18 | 2.10 | skarve | 9 | 9 | 58.14 |
| skarve-cog | 107.18 | 2.10 | gdal-feature | 27 | none | -49.56 |
| exact-feature-cog | 107.18 | 2.10 | skarve | no finite | none | -2,172.47 |
| exact-feature-cog | 107.18 | 2.10 | gdal-feature | no finite | none | -2,280.16 |
| exact-feature-cog | 107.18 | 2.10 | exact-feature | 9 | 11 | 49.12 |
| exact-raster-cog | 107.18 | 2.10 | skarve | no finite | none | -1,480.41 |
| exact-raster-cog | 107.18 | 2.10 | gdal-feature | no finite | none | -1,588.10 |
| exact-raster-cog | 107.18 | 2.10 | exact-raster | 11 | 10 | 33.08 |
| gdal-feature-cog | 107.18 | 2.10 | skarve | 6 | 6 | 144.76 |
| gdal-feature-cog | 107.18 | 2.10 | gdal-feature | 11 | 10 | 37.06 |
| gdal-raster-cog | 107.18 | 2.10 | skarve | no finite | none | -339.05 |
| gdal-raster-cog | 107.18 | 2.10 | gdal-feature | no finite | none | -446.74 |
| gdal-raster-cog | 107.18 | 2.10 | gdal-raster | 8 | 8 | 64.98 |
| terrio-cog | 107.18 | 2.10 | skarve | no finite | none | -702.37 |
| terrio-cog | 107.18 | 2.10 | gdal-feature | no finite | none | -810.06 |
| terrio-cog | 107.18 | 2.10 | terrio | no finite | none | -109.86 |
| cogzilla-cog | 107.18 | 2.10 | skarve | no finite | none | -5,530.20 |
| cogzilla-cog | 107.18 | 2.10 | gdal-feature | no finite | none | -5,637.89 |
| cogzilla-cog | 107.18 | 2.10 | cogzilla | 99 | none | -90.40 |

## Lossless COG conversion on other hosts · [gha-52079575036-161032878860](https://github.com/FlorentCf/skarve/actions/runs/52079575036/job/161032878860)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/f110ffa80b958cf3dbb0c18fa3f45bf902139b15)

The original TIFF is the common starting file. The -cog suffix denotes the costed conversion to a lossless tiled COG. SKV is also compiled from the original file.

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.62 | — | 10.630 [9.627, 10.816] | 10.770 [10.414, 11.207] | 20.7 | 56.6 | ok |
| skarve-skv (P) | 1.97 | 0.094 [0.092, 0.104] | — | 1.034 [0.958, 1.077] | 2.2 | 50.5 | ok |
| exact-feature | 12.56 | 0.610 [0.603, 0.618] | 6.439 [5.808, 6.609] | 6.620 [6.314, 6.886] | 12.6 | 98.1 | ok |
| exact-raster | 20.44 | 0.989 [0.962, 1.021] | 10.410 [9.448, 10.947] | 10.806 [10.164, 11.345] | 61.3 | 142.1 | ok |
| gdal-feature | 12.57 | 0.611 [0.605, 0.624] | 6.458 [5.801, 6.676] | 6.698 [6.395, 6.961] | 12.6 | 97.5 | ok |
| gdal-raster | 49.42 | 2.369 [2.267, 2.448] | 24.073 [23.030, 25.961] | 24.982 [23.607, 27.430] | 140.9 | 178.3 | ok |
| terrio | 10.06 | 0.492 [0.479, 0.500] | 5.174 [4.731, 5.318] | 5.349 [5.094, 5.562] | 11.2 | 80.2 | ok |
| cogzilla | 13.97 | 0.669 [0.654, 0.695] | 7.165 [6.315, 7.394] | 7.353 [6.910, 7.619] | 14.1 | 252.8 | ok |
| skarve-cog (P) | 1.89 | 0.093 [0.089, 0.096] | 0.967 [0.928, 1.044] | — | 2.2 | 50.8 | ok |
| exact-feature-cog (P) | 3.16 | 0.153 [0.149, 0.155] | 1.609 [1.437, 1.654] | 1.639 [1.566, 1.731] | 3.2 | 91.7 | ok |
| exact-raster-cog (P) | 11.99 | 0.583 [0.577, 0.595] | 6.134 [5.613, 6.439] | 6.357 [6.179, 6.491] | 37.8 | 110.2 | ok |
| gdal-feature-cog (P) | 3.18 | 0.154 [0.146, 0.159] | 1.606 [1.413, 1.678] | 1.654 [1.541, 1.719] | 3.2 | 91.3 | ok |
| gdal-raster-cog (P) | 33.26 | 1.620 [1.552, 1.651] | 16.974 [15.397, 17.675] | 17.583 [16.486, 18.288] | 96.5 | 146.4 | ok |
| terrio-cog (P) | 2.04 | 0.101 [0.096, 0.102] | 1.047 [0.945, 1.067] | 1.064 [0.997, 1.130] | 3.2 | 69.1 | ok |
| cogzilla-cog (P) | 4.20 | 0.204 [0.190, 0.207] | 2.091 [1.892, 2.214] | 2.183 [2.034, 2.293] | 4.5 | 243.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 190.46 | 8.50 | skarve | 11 | 11 | 52.38 |
| skarve-skv | 190.46 | 8.50 | terrio | 24 | none | -83.37 |
| skarve-cog | 101.89 | 8.46 | skarve | 6 | 6 | 141.89 |
| skarve-cog | 101.89 | 8.46 | terrio | 13 | 13 | 6.13 |
| exact-feature-cog | 101.89 | 8.46 | skarve | 6 | 6 | 126.01 |
| exact-feature-cog | 101.89 | 8.46 | terrio | 15 | none | -9.74 |
| exact-feature-cog | 101.89 | 8.46 | exact-feature | 11 | 11 | 21.31 |
| exact-raster-cog | 101.89 | 8.46 | skarve | 12 | 12 | 8.82 |
| exact-raster-cog | 101.89 | 8.46 | terrio | no finite | none | -126.93 |
| exact-raster-cog | 101.89 | 8.46 | exact-raster | 13 | 13 | 6.78 |
| gdal-feature-cog | 101.89 | 8.46 | skarve | 6 | 6 | 125.93 |
| gdal-feature-cog | 101.89 | 8.46 | terrio | 15 | none | -9.82 |
| gdal-feature-cog | 101.89 | 8.46 | gdal-feature | 11 | 11 | 22.33 |
| gdal-raster-cog | 101.89 | 8.46 | skarve | no finite | none | -268.26 |
| gdal-raster-cog | 101.89 | 8.46 | terrio | no finite | none | -404.02 |
| gdal-raster-cog | 101.89 | 8.46 | gdal-raster | 7 | 7 | 95.97 |
| terrio-cog | 101.89 | 8.46 | skarve | 6 | 6 | 140.51 |
| terrio-cog | 101.89 | 8.46 | terrio | 13 | 13 | 4.76 |
| cogzilla-cog | 101.89 | 8.46 | skarve | 7 | 7 | 113.47 |
| cogzilla-cog | 101.89 | 8.46 | terrio | 18 | none | -22.29 |
| cogzilla-cog | 101.89 | 8.46 | cogzilla | 11 | 11 | 25.11 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.35 | — | 10.993 [10.540, 11.497] | 11.586 [11.271, 12.366] | 20.3 | 63.1 | ok |
| skarve-skv (P) | 1.85 | 0.091 [0.087, 0.095] | — | 1.072 [1.030, 1.125] | 1.8 | 51.4 | ok |
| exact-feature | 12.57 | 0.618 [0.599, 0.627] | 6.826 [6.318, 7.262] | 7.254 [6.943, 7.498] | 12.5 | 97.8 | ok |
| exact-raster | 51.23 | 2.467 [2.119, 2.610] | 26.165 [24.161, 28.504] | 28.207 [25.233, 31.057] | 51.2 | 134.0 | ok |
| gdal-feature | 12.69 | 0.624 [0.615, 0.633] | 6.930 [6.467, 7.191] | 7.409 [6.995, 7.683] | 12.6 | 97.5 | ok |
| gdal-raster | 72.96 | 3.548 [3.441, 3.621] | 38.620 [36.956, 41.400] | 41.543 [39.315, 45.222] | 72.9 | 172.6 | ok |
| terrio | 9.60 | 0.472 [0.466, 0.480] | 5.152 [4.922, 5.440] | 5.502 [5.275, 6.014] | 9.6 | 80.0 | ok |
| cogzilla | 14.06 | 0.691 [0.673, 0.699] | 7.656 [7.094, 7.998] | 8.002 [7.644, 8.593] | 14.0 | 252.6 | ok |
| skarve-cog (P) | 1.76 | 0.086 [0.081, 0.089] | 0.933 [0.889, 0.971] | — | 1.7 | 50.9 | ok |
| exact-feature-cog (P) | 3.20 | 0.157 [0.154, 0.163] | 1.754 [1.568, 1.811] | 1.830 [1.762, 1.987] | 3.2 | 91.7 | ok |
| exact-raster-cog (P) | 34.31 | 1.675 [1.668, 1.712] | 18.459 [17.470, 19.653] | 19.638 [18.633, 20.775] | 34.2 | 127.1 | ok |
| gdal-feature-cog (P) | 3.24 | 0.160 [0.154, 0.165] | 1.761 [1.629, 1.802] | 1.857 [1.777, 1.960] | 3.2 | 91.5 | ok |
| gdal-raster-cog (P) | 51.93 | 2.438 [2.239, 2.607] | 26.600 [24.612, 28.774] | 29.044 [27.181, 29.805] | 51.8 | 178.4 | ok |
| terrio-cog (P) | 1.64 | 0.081 [0.076, 0.084] | 0.893 [0.853, 0.925] | 0.945 [0.865, 1.051] | 1.6 | 69.2 | ok |
| cogzilla-cog (P) | 4.13 | 0.203 [0.188, 0.210] | 2.199 [1.990, 2.331] | 2.397 [2.134, 2.446] | 4.1 | 243.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 318.91 | 8.50 | skarve | 18 | none | -77.40 |
| skarve-skv | 318.91 | 8.50 | terrio | 42 | none | -217.37 |
| skarve-cog | 198.66 | 8.46 | skarve | 11 | 11 | 44.62 |
| skarve-cog | 198.66 | 8.46 | terrio | 26 | none | -95.34 |
| exact-feature-cog | 198.66 | 8.46 | skarve | 12 | 12 | 25.41 |
| exact-feature-cog | 198.66 | 8.46 | terrio | 32 | none | -114.56 |
| exact-feature-cog | 198.66 | 8.46 | exact-feature | 22 | none | -76.21 |
| exact-raster-cog | 198.66 | 8.46 | skarve | no finite | none | -376.17 |
| exact-raster-cog | 198.66 | 8.46 | terrio | no finite | none | -516.14 |
| exact-raster-cog | 198.66 | 8.46 | exact-raster | 12 | none | -5.13 |
| gdal-feature-cog | 198.66 | 8.46 | skarve | 12 | 12 | 25.21 |
| gdal-feature-cog | 198.66 | 8.46 | terrio | 32 | none | -114.76 |
| gdal-feature-cog | 198.66 | 8.46 | gdal-feature | 22 | none | -74.02 |
| gdal-raster-cog | 198.66 | 8.46 | skarve | no finite | none | -579.42 |
| gdal-raster-cog | 198.66 | 8.46 | terrio | no finite | none | -719.39 |
| gdal-raster-cog | 198.66 | 8.46 | gdal-raster | 10 | 9 | 97.61 |
| terrio-cog | 198.66 | 8.46 | skarve | 11 | 11 | 45.75 |
| terrio-cog | 198.66 | 8.46 | terrio | 25 | none | -94.22 |
| cogzilla-cog | 198.66 | 8.46 | skarve | 13 | 13 | 14.52 |
| cogzilla-cog | 198.66 | 8.46 | terrio | 37 | none | -125.45 |
| cogzilla-cog | 198.66 | 8.46 | cogzilla | 20 | none | -68.56 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.51 | — | 13.847 [13.452, 14.457] | 12.906 [12.513, 13.271] | 66.8 | 67.7 | ok |
| skarve-skv (P) | 4.78 | 0.072 [0.069, 0.074] | — | 0.925 [0.903, 0.952] | 5.1 | 50.8 | ok |
| exact-feature | 26.47 | 0.397 [0.383, 0.404] | 5.451 [5.239, 5.689] | 5.082 [4.856, 5.197] | 51.9 | 132.2 | ok |
| exact-raster | 26.94 | 0.403 [0.396, 0.415] | 5.634 [5.368, 5.858] | 5.228 [4.992, 5.390] | 68.7 | 151.6 | ok |
| gdal-feature | 25.62 | 0.388 [0.383, 0.398] | 5.396 [5.192, 5.475] | 4.979 [4.819, 5.178] | 51.3 | 127.7 | ok |
| gdal-raster | 53.34 | 0.803 [0.794, 0.822] | 11.123 [10.916, 11.415] | 10.338 [10.095, 10.763] | 147.1 | 180.4 | ok |
| terrio | 26.75 | 0.403 [0.375, 0.464] | 5.497 [5.183, 6.558] | 5.371 [4.686, 5.933] | 36.6 | 110.9 | ok |
| cogzilla | 43.00 | 0.647 [0.638, 0.656] | 8.997 [8.543, 9.226] | 8.309 [8.134, 8.557] | 68.6 | 342.2 | ok |
| skarve-cog (P) | 5.15 | 0.077 [0.075, 0.080] | 1.081 [1.051, 1.107] | — | 5.4 | 53.1 | ok |
| exact-feature-cog (P) | 11.72 | 0.177 [0.172, 0.184] | 2.450 [2.383, 2.533] | 2.321 [2.204, 2.384] | 15.1 | 105.6 | ok |
| exact-raster-cog (P) | 19.26 | 0.292 [0.285, 0.296] | 4.013 [3.949, 4.174] | 3.819 [3.559, 3.890] | 45.1 | 117.0 | ok |
| gdal-feature-cog (P) | 11.09 | 0.167 [0.163, 0.172] | 2.364 [2.220, 2.395] | 2.163 [2.053, 2.241] | 15.1 | 108.4 | ok |
| gdal-raster-cog (P) | 41.23 | 0.619 [0.605, 0.629] | 8.678 [8.197, 8.981] | 8.073 [7.770, 8.196] | 108.6 | 148.0 | ok |
| terrio-cog (P) | 7.90 | 0.119 [0.115, 0.122] | 1.650 [1.546, 1.721] | 1.531 [1.466, 1.588] | 12.1 | 80.0 | ok |
| cogzilla-cog (P) | 26.88 | 0.408 [0.395, 0.417] | 5.567 [5.373, 5.937] | 5.327 [4.969, 5.432] | 30.0 | 276.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 190.46 | 8.50 | skarve | 4 | 4 | 610.76 |
| skarve-skv | 190.46 | 8.50 | gdal-feature | 10 | 10 | 84.36 |
| skarve-cog | 101.89 | 8.46 | skarve | 2 | 2 | 695.00 |
| skarve-cog | 101.89 | 8.46 | gdal-feature | 5 | 5 | 168.60 |
| exact-feature-cog | 101.89 | 8.46 | skarve | 2 | 2 | 608.02 |
| exact-feature-cog | 101.89 | 8.46 | gdal-feature | 8 | 8 | 81.62 |
| exact-feature-cog | 101.89 | 8.46 | exact-feature | 7 | 7 | 87.00 |
| exact-raster-cog | 101.89 | 8.46 | skarve | 3 | 3 | 508.94 |
| exact-raster-cog | 101.89 | 8.46 | gdal-feature | 17 | none | -17.46 |
| exact-raster-cog | 101.89 | 8.46 | exact-raster | 14 | none | -2.00 |
| gdal-feature-cog | 101.89 | 8.46 | skarve | 2 | 2 | 615.05 |
| gdal-feature-cog | 101.89 | 8.46 | gdal-feature | 8 | 8 | 88.65 |
| gdal-raster-cog | 101.89 | 8.46 | skarve | 5 | 5 | 217.34 |
| gdal-raster-cog | 101.89 | 8.46 | gdal-feature | no finite | none | -309.07 |
| gdal-raster-cog | 101.89 | 8.46 | gdal-raster | 9 | 9 | 49.95 |
| terrio-cog | 101.89 | 8.46 | skarve | 2 | 2 | 658.99 |
| terrio-cog | 101.89 | 8.46 | gdal-feature | 6 | 6 | 132.59 |
| terrio-cog | 101.89 | 8.46 | terrio | 6 | 6 | 155.10 |
| cogzilla-cog | 101.89 | 8.46 | skarve | 3 | 3 | 409.73 |
| cogzilla-cog | 101.89 | 8.46 | gdal-feature | no finite | none | -116.67 |
| cogzilla-cog | 101.89 | 8.46 | cogzilla | 7 | 7 | 105.43 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 64.42 | — | 14.416 [14.104, 14.706] | 13.197 [12.810, 13.496] | 64.4 | 67.8 | ok |
| skarve-skv (P) | 4.48 | 0.069 [0.068, 0.071] | — | 0.918 [0.887, 0.933] | 4.5 | 51.5 | ok |
| exact-feature | 43.57 | 0.676 [0.672, 0.683] | 9.766 [9.527, 10.094] | 8.873 [8.617, 9.135] | 43.4 | 109.5 | ok |
| exact-raster | 57.53 | 0.896 [0.885, 0.913] | 12.908 [12.632, 13.265] | 11.918 [10.680, 12.316] | 57.5 | 139.8 | ok |
| gdal-feature | 43.41 | 0.673 [0.668, 0.684] | 9.724 [9.644, 9.993] | 8.931 [8.666, 9.038] | 43.4 | 114.9 | ok |
| gdal-raster | 77.69 | 1.204 [1.183, 1.214] | 17.367 [17.015, 17.982] | 15.962 [15.406, 16.271] | 77.7 | 172.2 | ok |
| terrio | 33.18 | 0.509 [0.493, 0.520] | 7.412 [7.139, 7.520] | 6.807 [6.418, 6.976] | 32.7 | 97.9 | ok |
| cogzilla | 54.50 | 0.848 [0.835, 0.892] | 12.282 [11.932, 12.832] | 11.172 [10.895, 11.727] | 54.4 | 308.9 | ok |
| skarve-cog (P) | 4.88 | 0.076 [0.074, 0.078] | 1.089 [1.072, 1.127] | — | 4.8 | 53.5 | ok |
| exact-feature-cog (P) | 13.02 | 0.203 [0.201, 0.207] | 2.937 [2.853, 3.064] | 2.640 [2.602, 2.833] | 13.0 | 99.6 | ok |
| exact-raster-cog (P) | 33.88 | 0.526 [0.522, 0.530] | 7.580 [7.438, 7.712] | 6.941 [6.805, 7.182] | 33.8 | 129.2 | ok |
| gdal-feature-cog (P) | 13.96 | 0.215 [0.211, 0.232] | 3.127 [3.018, 3.330] | 2.828 [2.760, 3.115] | 13.9 | 103.8 | ok |
| gdal-raster-cog (P) | 52.22 | 0.806 [0.797, 0.815] | 11.661 [11.395, 11.945] | 10.750 [10.206, 11.040] | 52.2 | 165.2 | ok |
| terrio-cog (P) | 8.50 | 0.132 [0.130, 0.140] | 1.897 [1.843, 2.049] | 1.753 [1.673, 1.845] | 8.5 | 80.1 | ok |
| cogzilla-cog (P) | 26.25 | 0.408 [0.400, 0.417] | 5.895 [5.822, 6.137] | 5.345 [5.266, 5.611] | 26.2 | 268.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 318.91 | 8.50 | skarve | 6 | 6 | 461.66 |
| skarve-skv | 318.91 | 8.50 | terrio | 12 | 12 | 50.15 |
| skarve-cog | 198.66 | 8.46 | skarve | 4 | 4 | 576.15 |
| skarve-cog | 198.66 | 8.46 | terrio | 8 | 8 | 164.64 |
| exact-feature-cog | 198.66 | 8.46 | skarve | 4 | 4 | 469.44 |
| exact-feature-cog | 198.66 | 8.46 | terrio | 10 | 11 | 57.93 |
| exact-feature-cog | 198.66 | 8.46 | exact-feature | 7 | 7 | 197.33 |
| exact-raster-cog | 198.66 | 8.46 | skarve | 7 | 7 | 195.50 |
| exact-raster-cog | 198.66 | 8.46 | terrio | no finite | none | -216.01 |
| exact-raster-cog | 198.66 | 8.46 | exact-raster | 9 | 9 | 97.70 |
| gdal-feature-cog | 198.66 | 8.46 | skarve | 4 | 4 | 455.86 |
| gdal-feature-cog | 198.66 | 8.46 | terrio | 11 | 11 | 44.35 |
| gdal-feature-cog | 198.66 | 8.46 | gdal-feature | 7 | 7 | 182.75 |
| gdal-raster-cog | 198.66 | 8.46 | skarve | 17 | none | -37.13 |
| gdal-raster-cog | 198.66 | 8.46 | terrio | no finite | none | -448.64 |
| gdal-raster-cog | 198.66 | 8.46 | gdal-raster | 8 | 8 | 133.99 |
| terrio-cog | 198.66 | 8.46 | skarve | 4 | 4 | 527.01 |
| terrio-cog | 198.66 | 8.46 | terrio | 9 | 9 | 115.51 |
| cogzilla-cog | 198.66 | 8.46 | skarve | 6 | 6 | 295.09 |
| cogzilla-cog | 198.66 | 8.46 | terrio | 29 | none | -116.42 |
| cogzilla-cog | 198.66 | 8.46 | cogzilla | 8 | 7 | 175.09 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.35 | — | 6.467 [6.416, 6.581] | 6.200 [6.044, 6.394] | 71.5 | 69.1 | ok |
| skarve-skv (P) | 10.98 | 0.155 [0.152, 0.156] | — | 0.951 [0.925, 0.973] | 12.1 | 54.1 | ok |
| exact-feature | 52.99 | 0.745 [0.721, 0.750] | 4.751 [4.702, 4.904] | 4.568 [4.462, 4.770] | 52.8 | 117.5 | ok |
| exact-raster | 33.11 | 0.466 [0.456, 0.473] | 3.033 [2.982, 3.045] | 2.884 [2.806, 2.962] | 75.3 | 144.0 | ok |
| gdal-feature | 51.27 | 0.717 [0.704, 0.727] | 4.675 [4.594, 4.722] | 4.457 [4.388, 4.524] | 51.3 | 117.2 | ok |
| gdal-raster | 60.27 | 0.843 [0.839, 0.867] | 5.486 [5.436, 5.624] | 5.267 [5.094, 5.437] | 149.4 | 179.2 | ok |
| terrio | 44.66 | 0.627 [0.567, 0.650] | 4.002 [3.714, 4.220] | 3.822 [3.529, 4.097] | 73.3 | 119.5 | ok |
| cogzilla | 68.77 | 0.965 [0.951, 0.977] | 6.257 [6.213, 6.343] | 5.999 [5.883, 6.087] | 69.0 | 264.9 | ok |
| skarve-cog (P) | 11.49 | 0.161 [0.156, 0.165] | 1.051 [1.028, 1.081] | — | 12.5 | 56.3 | ok |
| exact-feature-cog (P) | 21.61 | 0.302 [0.296, 0.305] | 1.949 [1.924, 1.979] | 1.883 [1.824, 1.934] | 24.3 | 100.2 | ok |
| exact-raster-cog (P) | 25.37 | 0.356 [0.348, 0.363] | 2.315 [2.281, 2.374] | 2.208 [2.123, 2.310] | 51.5 | 111.7 | ok |
| gdal-feature-cog (P) | 21.47 | 0.298 [0.293, 0.308] | 1.968 [1.892, 1.988] | 1.873 [1.815, 1.895] | 24.3 | 100.1 | ok |
| gdal-raster-cog (P) | 45.96 | 0.647 [0.632, 0.654] | 4.193 [4.124, 4.256] | 3.985 [3.904, 4.140] | 109.8 | 147.2 | ok |
| terrio-cog (P) | 22.50 | 0.316 [0.315, 0.317] | 2.057 [2.015, 2.094] | 1.957 [1.924, 2.038] | 41.7 | 85.0 | ok |
| cogzilla-cog (P) | 43.42 | 0.609 [0.601, 0.612] | 3.942 [3.913, 3.988] | 3.786 [3.692, 3.842] | 47.6 | 251.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 190.46 | 8.50 | skarve | 4 | 4 | 596.08 |
| skarve-skv | 190.46 | 8.50 | exact-raster | 9 | 9 | 100.05 |
| skarve-cog | 101.89 | 8.46 | skarve | 2 | 2 | 677.95 |
| skarve-cog | 101.89 | 8.46 | exact-raster | 5 | 5 | 181.92 |
| exact-feature-cog | 101.89 | 8.46 | skarve | 3 | 3 | 547.77 |
| exact-feature-cog | 101.89 | 8.46 | exact-raster | 9 | 9 | 51.74 |
| exact-feature-cog | 101.89 | 8.46 | exact-feature | 4 | 4 | 306.08 |
| exact-raster-cog | 101.89 | 8.46 | skarve | 3 | 3 | 494.04 |
| exact-raster-cog | 101.89 | 8.46 | exact-raster | 14 | none | -1.99 |
| gdal-feature-cog | 101.89 | 8.46 | skarve | 3 | 3 | 548.61 |
| gdal-feature-cog | 101.89 | 8.46 | exact-raster | 9 | 9 | 52.59 |
| gdal-feature-cog | 101.89 | 8.46 | gdal-feature | 4 | 4 | 287.41 |
| gdal-raster-cog | 101.89 | 8.46 | skarve | 5 | 5 | 226.52 |
| gdal-raster-cog | 101.89 | 8.46 | exact-raster | no finite | none | -269.50 |
| gdal-raster-cog | 101.89 | 8.46 | gdal-raster | 8 | 7 | 87.96 |
| terrio-cog | 101.89 | 8.46 | skarve | 3 | 3 | 533.63 |
| terrio-cog | 101.89 | 8.46 | exact-raster | 10 | 10 | 37.61 |
| terrio-cog | 101.89 | 8.46 | terrio | 5 | 6 | 172.96 |
| cogzilla-cog | 101.89 | 8.46 | skarve | 4 | 4 | 262.66 |
| cogzilla-cog | 101.89 | 8.46 | exact-raster | no finite | none | -233.37 |
| cogzilla-cog | 101.89 | 8.46 | cogzilla | 5 | 4 | 233.13 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 69.65 | — | 6.269 [6.224, 6.387] | 6.177 [6.035, 6.241] | 69.6 | 69.5 | ok |
| skarve-skv (P) | 11.11 | 0.160 [0.157, 0.161] | — | 0.985 [0.961, 1.001] | 11.0 | 53.4 | ok |
| exact-feature | 52.92 | 0.759 [0.747, 0.764] | 4.754 [4.683, 4.881] | 4.626 [4.570, 4.770] | 52.9 | 107.1 | ok |
| exact-raster | 64.72 | 0.929 [0.821, 0.938] | 5.843 [5.095, 5.953] | 5.787 [5.058, 5.838] | 64.7 | 134.9 | ok |
| gdal-feature | 47.57 | 0.687 [0.676, 0.706] | 4.321 [4.204, 4.511] | 4.234 [4.145, 4.408] | 47.6 | 110.1 | ok |
| gdal-raster | 84.76 | 1.221 [1.202, 1.231] | 7.662 [7.502, 7.893] | 7.591 [7.270, 7.690] | 84.7 | 171.1 | ok |
| terrio | 52.97 | 0.761 [0.753, 0.774] | 4.750 [4.741, 4.876] | 4.748 [4.574, 4.787] | 53.0 | 96.6 | ok |
| cogzilla | 70.84 | 1.018 [1.008, 1.026] | 6.413 [6.342, 6.444] | 6.218 [6.153, 6.416] | 70.7 | 265.6 | ok |
| skarve-cog (P) | 11.42 | 0.162 [0.160, 0.166] | 1.015 [0.999, 1.040] | — | 11.1 | 56.7 | ok |
| exact-feature-cog (P) | 21.96 | 0.317 [0.313, 0.323] | 1.989 [1.948, 2.047] | 1.964 [1.893, 2.000] | 21.8 | 95.6 | ok |
| exact-raster-cog (P) | 40.03 | 0.576 [0.570, 0.578] | 3.614 [3.562, 3.689] | 3.548 [3.446, 3.654] | 40.0 | 128.2 | ok |
| gdal-feature-cog (P) | 21.70 | 0.308 [0.303, 0.314] | 1.934 [1.905, 1.968] | 1.914 [1.871, 1.949] | 21.3 | 96.2 | ok |
| gdal-raster-cog (P) | 58.02 | 0.829 [0.817, 0.852] | 5.269 [5.149, 5.326] | 5.150 [4.993, 5.315] | 58.0 | 165.5 | ok |
| terrio-cog (P) | 32.58 | 0.463 [0.457, 0.471] | 2.932 [2.868, 2.968] | 2.883 [2.782, 2.933] | 32.6 | 78.6 | ok |
| cogzilla-cog (P) | 45.68 | 0.654 [0.650, 0.661] | 4.116 [4.053, 4.174] | 4.019 [3.939, 4.122] | 45.6 | 249.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 318.91 | 8.50 | skarve | 6 | 6 | 444.59 |
| skarve-skv | 318.91 | 8.50 | gdal-feature | 9 | 9 | 163.24 |
| skarve-cog | 198.66 | 8.46 | skarve | 4 | 4 | 561.85 |
| skarve-cog | 198.66 | 8.46 | gdal-feature | 6 | 6 | 280.51 |
| exact-feature-cog | 198.66 | 8.46 | skarve | 5 | 5 | 420.94 |
| exact-feature-cog | 198.66 | 8.46 | gdal-feature | 8 | 8 | 139.59 |
| exact-feature-cog | 198.66 | 8.46 | exact-feature | 7 | 7 | 199.42 |
| exact-raster-cog | 198.66 | 8.46 | skarve | 7 | 7 | 185.85 |
| exact-raster-cog | 198.66 | 8.46 | gdal-feature | 27 | none | -95.49 |
| exact-raster-cog | 198.66 | 8.46 | exact-raster | 9 | 9 | 95.27 |
| gdal-feature-cog | 198.66 | 8.46 | skarve | 5 | 5 | 428.76 |
| gdal-feature-cog | 198.66 | 8.46 | gdal-feature | 8 | 8 | 147.42 |
| gdal-raster-cog | 198.66 | 8.46 | skarve | 18 | none | -51.86 |
| gdal-raster-cog | 198.66 | 8.46 | gdal-feature | no finite | none | -333.21 |
| gdal-raster-cog | 198.66 | 8.46 | gdal-raster | 8 | 8 | 148.89 |
| terrio-cog | 198.66 | 8.46 | skarve | 6 | 6 | 287.73 |
| terrio-cog | 198.66 | 8.46 | gdal-feature | 14 | 13 | 6.39 |
| terrio-cog | 198.66 | 8.46 | terrio | 10 | 10 | 72.27 |
| cogzilla-cog | 198.66 | 8.46 | skarve | 9 | 9 | 115.74 |
| cogzilla-cog | 198.66 | 8.46 | gdal-feature | 105 | none | -165.60 |
| cogzilla-cog | 198.66 | 8.46 | cogzilla | 8 | 8 | 130.43 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 58.41 | — | 2.369 [2.302, 2.432] | 2.201 [2.132, 2.309] | 167.2 | 97.6 | ok |
| skarve-skv (P) | 24.73 | 0.422 [0.411, 0.434] | — | 0.931 [0.908, 0.954] | 39.5 | 59.0 | ok |
| exact-feature | 108.32 | 1.845 [1.752, 1.906] | 4.371 [4.344, 4.398] | 4.040 [3.973, 4.146] | 108.4 | 129.9 | ok |
| exact-raster | 74.01 | 1.267 [1.203, 1.317] | 3.011 [2.969, 3.038] | 2.788 [2.741, 2.833] | 115.8 | 144.8 | ok |
| gdal-feature | 95.96 | 1.655 [1.552, 1.687] | 3.876 [3.853, 3.934] | 3.608 [3.527, 3.678] | 94.5 | 143.3 | ok |
| gdal-raster | 90.19 | 1.551 [1.472, 1.595] | 3.669 [3.600, 3.713] | 3.383 [3.341, 3.458] | 180.0 | 180.3 | ok |
| terrio | 39.76 | 0.661 [0.616, 0.727] | 1.580 [1.504, 1.671] | 1.473 [1.392, 1.556] | 96.6 | 130.8 | ok |
| cogzilla | 187.24 | 3.201 [3.045, 3.294] | 7.578 [7.506, 7.666] | 7.044 [6.960, 7.155] | 187.4 | 273.3 | ok |
| skarve-cog (P) | 26.58 | 0.454 [0.433, 0.469] | 1.074 [1.048, 1.101] | — | 41.2 | 71.2 | ok |
| exact-feature-cog (P) | 89.60 | 1.544 [1.464, 1.576] | 3.614 [3.566, 3.671] | 3.356 [3.305, 3.421] | 93.3 | 112.8 | ok |
| exact-raster-cog (P) | 66.03 | 1.130 [1.072, 1.163] | 2.670 [2.651, 2.704] | 2.486 [2.455, 2.522] | 91.8 | 112.4 | ok |
| gdal-feature-cog (P) | 73.60 | 1.257 [1.181, 1.301] | 2.979 [2.954, 3.016] | 2.767 [2.712, 2.836] | 77.5 | 112.7 | ok |
| gdal-raster-cog (P) | 75.75 | 1.302 [1.237, 1.332] | 3.051 [3.008, 3.112] | 2.847 [2.812, 2.897] | 139.2 | 148.2 | ok |
| terrio-cog (P) | 28.51 | 0.495 [0.454, 0.526] | 1.162 [1.130, 1.204] | 1.073 [1.055, 1.122] | 95.7 | 121.7 | ok |
| cogzilla-cog (P) | 168.05 | 2.882 [2.736, 2.945] | 6.828 [6.647, 6.885] | 6.273 [6.230, 6.421] | 176.5 | 265.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 190.46 | 8.50 | skarve | 6 | 6 | 254.69 |
| skarve-skv | 190.46 | 8.50 | terrio | 13 | 13 | 0.51 |
| skarve-cog | 101.89 | 8.46 | skarve | 4 | 4 | 319.99 |
| skarve-cog | 101.89 | 8.46 | terrio | 8 | 8 | 65.81 |
| exact-feature-cog | 101.89 | 8.46 | skarve | no finite | none | -498.43 |
| exact-feature-cog | 101.89 | 8.46 | terrio | no finite | none | -752.61 |
| exact-feature-cog | 101.89 | 8.46 | exact-feature | 6 | 6 | 139.19 |
| exact-raster-cog | 101.89 | 8.46 | skarve | no finite | none | -194.53 |
| exact-raster-cog | 101.89 | 8.46 | terrio | no finite | none | -448.71 |
| exact-raster-cog | 101.89 | 8.46 | exact-raster | 13 | 13 | 2.16 |
| gdal-feature-cog | 101.89 | 8.46 | skarve | no finite | none | -292.39 |
| gdal-feature-cog | 101.89 | 8.46 | terrio | no finite | none | -546.57 |
| gdal-feature-cog | 101.89 | 8.46 | gdal-feature | 5 | 5 | 187.76 |
| gdal-raster-cog | 101.89 | 8.46 | skarve | no finite | none | -320.33 |
| gdal-raster-cog | 101.89 | 8.46 | terrio | no finite | none | -574.51 |
| gdal-raster-cog | 101.89 | 8.46 | gdal-raster | 8 | 7 | 87.78 |
| terrio-cog | 101.89 | 8.46 | skarve | 4 | 4 | 291.70 |
| terrio-cog | 101.89 | 8.46 | terrio | 10 | 10 | 37.52 |
| cogzilla-cog | 101.89 | 8.46 | skarve | no finite | none | -1,518.39 |
| cogzilla-cog | 101.89 | 8.46 | terrio | no finite | none | -1,772.57 |
| cogzilla-cog | 101.89 | 8.46 | cogzilla | 6 | 6 | 152.10 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.59 | — | 2.755 [2.738, 2.777] | 2.611 [2.585, 2.624] | 89.6 | 77.0 | ok |
| skarve-skv (P) | 32.52 | 0.363 [0.360, 0.365] | — | 0.950 [0.932, 0.958] | 32.5 | 54.7 | ok |
| exact-feature | 107.78 | 1.198 [1.193, 1.204] | 3.297 [3.285, 3.327] | 3.109 [3.092, 3.157] | 107.7 | 120.1 | ok |
| exact-raster | 96.79 | 1.079 [1.071, 1.086] | 2.980 [2.953, 2.998] | 2.817 [2.783, 2.838] | 96.8 | 137.4 | ok |
| gdal-feature | 93.81 | 1.049 [1.039, 1.061] | 2.890 [2.866, 2.920] | 2.750 [2.698, 2.775] | 93.7 | 119.9 | ok |
| gdal-raster | 114.60 | 1.282 [1.270, 1.291] | 3.514 [3.496, 3.561] | 3.335 [3.264, 3.359] | 114.5 | 172.0 | ok |
| terrio | 69.71 | 0.781 [0.764, 0.787] | 2.142 [2.109, 2.173] | 2.032 [1.990, 2.060] | 69.6 | 128.9 | ok |
| cogzilla | 187.55 | 2.094 [2.074, 2.103] | 5.761 [5.727, 5.796] | 5.459 [5.407, 5.503] | 187.5 | 274.7 | ok |
| skarve-cog (P) | 34.34 | 0.383 [0.381, 0.387] | 1.052 [1.044, 1.073] | — | 34.3 | 66.1 | ok |
| exact-feature-cog (P) | 87.57 | 0.979 [0.950, 0.991] | 2.676 [2.620, 2.729] | 2.544 [2.496, 2.581] | 87.6 | 105.1 | ok |
| exact-raster-cog (P) | 80.03 | 0.893 [0.882, 0.901] | 2.461 [2.445, 2.478] | 2.329 [2.301, 2.345] | 80.0 | 129.9 | ok |
| gdal-feature-cog (P) | 67.33 | 0.751 [0.747, 0.754] | 2.074 [2.054, 2.079] | 1.959 [1.936, 1.968] | 67.3 | 105.0 | ok |
| gdal-raster-cog (P) | 95.83 | 1.067 [1.060, 1.075] | 2.939 [2.922, 2.964] | 2.785 [2.746, 2.826] | 95.7 | 180.8 | ok |
| terrio-cog (P) | 63.07 | 0.705 [0.693, 0.717] | 1.946 [1.909, 1.972] | 1.831 [1.814, 1.870] | 63.0 | 114.3 | ok |
| cogzilla-cog (P) | 173.40 | 1.936 [1.922, 1.944] | 5.327 [5.300, 5.351] | 5.037 [4.999, 5.069] | 173.3 | 263.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 318.91 | 8.50 | skarve | 6 | 6 | 424.49 |
| skarve-skv | 318.91 | 8.50 | terrio | 9 | 9 | 162.82 |
| skarve-cog | 198.66 | 8.46 | skarve | 4 | 4 | 520.47 |
| skarve-cog | 198.66 | 8.46 | terrio | 6 | 6 | 258.80 |
| exact-feature-cog | 198.66 | 8.46 | skarve | 99 | none | -166.42 |
| exact-feature-cog | 198.66 | 8.46 | terrio | no finite | none | -428.09 |
| exact-feature-cog | 198.66 | 8.46 | exact-feature | 10 | 10 | 63.19 |
| exact-raster-cog | 198.66 | 8.46 | skarve | 21 | none | -72.85 |
| exact-raster-cog | 198.66 | 8.46 | terrio | no finite | none | -334.52 |
| exact-raster-cog | 198.66 | 8.46 | exact-raster | 12 | 12 | 25.07 |
| gdal-feature-cog | 198.66 | 8.46 | skarve | 9 | 9 | 92.64 |
| gdal-feature-cog | 198.66 | 8.46 | terrio | 84 | none | -169.03 |
| gdal-feature-cog | 198.66 | 8.46 | gdal-feature | 8 | 8 | 150.89 |
| gdal-raster-cog | 198.66 | 8.46 | skarve | no finite | none | -275.81 |
| gdal-raster-cog | 198.66 | 8.46 | terrio | no finite | none | -537.48 |
| gdal-raster-cog | 198.66 | 8.46 | gdal-raster | 11 | 11 | 45.91 |
| terrio-cog | 198.66 | 8.46 | skarve | 8 | 8 | 145.24 |
| terrio-cog | 198.66 | 8.46 | terrio | 30 | none | -116.43 |
| cogzilla-cog | 198.66 | 8.46 | skarve | no finite | none | -1,286.66 |
| cogzilla-cog | 198.66 | 8.46 | terrio | no finite | none | -1,548.33 |
| cogzilla-cog | 198.66 | 8.46 | cogzilla | 15 | none | -14.49 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 109.65 | — | 5.658 [5.428, 5.798] | 5.603 [5.349, 5.813] | 395.7 | 117.0 | ok |
| skarve-skv (P) | 19.72 | 0.177 [0.172, 0.184] | — | 0.983 [0.936, 1.043] | 61.9 | 62.1 | ok |
| exact-feature | 288.35 | 2.598 [2.577, 2.652] | 14.506 [14.273, 15.217] | 14.632 [14.067, 14.957] | 281.3 | 150.2 | ok |
| exact-raster | 204.26 | 1.865 [1.814, 1.880] | 10.480 [10.016, 10.783] | 10.302 [9.975, 10.581] | 246.1 | 164.4 | ok |
| gdal-feature | 187.73 | 1.703 [1.666, 1.724] | 9.521 [9.188, 9.820] | 9.482 [9.162, 9.771] | 180.8 | 136.4 | ok |
| gdal-raster | 174.60 | 1.587 [1.562, 1.600] | 8.871 [8.619, 9.259] | 8.752 [8.487, 9.092] | 268.8 | 180.8 | ok |
| terrio | 44.33 | 0.407 [0.385, 0.414] | 2.288 [2.169, 2.354] | 2.261 [2.155, 2.288] | 111.6 | 157.5 | ok |
| cogzilla | 431.48 | 3.941 [3.870, 3.964] | 21.914 [21.263, 22.850] | 21.627 [21.201, 22.428] | 431.6 | 284.1 | ok |
| skarve-cog (P) | 19.91 | 0.178 [0.172, 0.187] | 1.017 [0.959, 1.068] | — | 59.5 | 74.1 | ok |
| exact-feature-cog (P) | 274.74 | 2.503 [2.486, 2.513] | 13.962 [13.595, 14.452] | 14.023 [13.301, 14.199] | 274.3 | 116.0 | ok |
| exact-raster-cog (P) | 195.35 | 1.786 [1.746, 1.797] | 9.937 [9.621, 10.334] | 9.784 [9.614, 10.150] | 220.9 | 131.0 | ok |
| gdal-feature-cog (P) | 181.12 | 1.636 [1.621, 1.661] | 9.196 [8.893, 9.624] | 9.106 [8.897, 9.273] | 185.4 | 114.2 | ok |
| gdal-raster-cog (P) | 161.76 | 1.468 [1.441, 1.485] | 8.215 [7.966, 8.596] | 8.148 [7.905, 8.387] | 230.5 | 148.5 | ok |
| terrio-cog (P) | 37.09 | 0.338 [0.323, 0.349] | 1.908 [1.825, 1.950] | 1.873 [1.803, 1.941] | 116.6 | 144.1 | ok |
| cogzilla-cog (P) | 418.40 | 3.814 [3.736, 3.842] | 21.285 [20.629, 22.143] | 21.041 [20.509, 21.747] | 421.8 | 277.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 190.46 | 8.50 | skarve | 3 | 3 | 991.14 |
| skarve-skv | 190.46 | 8.50 | terrio | 8 | 8 | 131.86 |
| skarve-cog | 101.89 | 8.46 | skarve | 2 | 2 | 1,077.16 |
| skarve-cog | 101.89 | 8.46 | terrio | 5 | 4 | 217.87 |
| exact-feature-cog | 101.89 | 8.46 | skarve | no finite | none | -2,244.11 |
| exact-feature-cog | 101.89 | 8.46 | terrio | no finite | none | -3,103.40 |
| exact-feature-cog | 101.89 | 8.46 | exact-feature | 8 | 9 | 72.18 |
| exact-raster-cog | 101.89 | 8.46 | skarve | no finite | none | -1,205.43 |
| exact-raster-cog | 101.89 | 8.46 | terrio | no finite | none | -2,064.71 |
| exact-raster-cog | 101.89 | 8.46 | exact-raster | 12 | 12 | 15.48 |
| gdal-feature-cog | 101.89 | 8.46 | skarve | no finite | none | -1,011.99 |
| gdal-feature-cog | 101.89 | 8.46 | terrio | no finite | none | -1,871.28 |
| gdal-feature-cog | 101.89 | 8.46 | gdal-feature | 16 | none | -11.67 |
| gdal-raster-cog | 101.89 | 8.46 | skarve | no finite | none | -769.49 |
| gdal-raster-cog | 101.89 | 8.46 | terrio | no finite | none | -1,628.77 |
| gdal-raster-cog | 101.89 | 8.46 | gdal-raster | 8 | 9 | 61.33 |
| terrio-cog | 101.89 | 8.46 | skarve | 2 | 2 | 852.09 |
| terrio-cog | 101.89 | 8.46 | terrio | 15 | none | -7.20 |
| cogzilla-cog | 101.89 | 8.46 | skarve | no finite | none | -4,109.54 |
| cogzilla-cog | 101.89 | 8.46 | terrio | no finite | none | -4,968.82 |
| cogzilla-cog | 101.89 | 8.46 | cogzilla | 8 | 8 | 80.39 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 95.44 | — | 2.172 [2.143, 2.199] | 2.234 [2.208, 2.288] | 95.4 | 80.2 | ok |
| skarve-skv (P) | 43.99 | 0.460 [0.455, 0.467] | — | 1.032 [1.027, 1.051] | 43.9 | 55.1 | ok |
| exact-feature | 267.65 | 2.801 [2.766, 2.817] | 6.079 [6.045, 6.090] | 6.265 [6.235, 6.314] | 267.6 | 122.3 | ok |
| exact-raster | 225.04 | 2.360 [2.329, 2.400] | 5.119 [5.085, 5.141] | 5.284 [5.238, 5.401] | 225.0 | 139.0 | ok |
| gdal-feature | 168.62 | 1.755 [1.740, 1.794] | 3.814 [3.781, 3.872] | 3.961 [3.901, 4.012] | 168.6 | 122.2 | ok |
| gdal-raster | 194.34 | 2.036 [2.019, 2.054] | 4.423 [4.381, 4.451] | 4.570 [4.524, 4.596] | 194.3 | 173.1 | ok |
| terrio | 85.13 | 0.896 [0.874, 0.908] | 1.933 [1.914, 1.972] | 1.989 [1.969, 2.048] | 85.1 | 147.3 | ok |
| cogzilla | 430.20 | 4.495 [4.456, 4.550] | 9.757 [9.711, 9.810] | 10.067 [10.017, 10.169] | 430.2 | 284.7 | ok |
| skarve-cog (P) | 42.62 | 0.448 [0.437, 0.453] | 0.969 [0.951, 0.974] | — | 42.6 | 70.4 | ok |
| exact-feature-cog (P) | 245.81 | 2.574 [2.557, 2.590] | 5.582 [5.543, 5.605] | 5.767 [5.724, 5.850] | 245.7 | 110.3 | ok |
| exact-raster-cog (P) | 207.54 | 2.171 [2.148, 2.189] | 4.715 [4.686, 4.734] | 4.877 [4.820, 4.915] | 207.5 | 131.2 | ok |
| gdal-feature-cog (P) | 146.96 | 1.539 [1.523, 1.557] | 3.336 [3.315, 3.355] | 3.449 [3.419, 3.484] | 146.9 | 109.1 | ok |
| gdal-raster-cog (P) | 173.52 | 1.818 [1.793, 1.848] | 3.944 [3.917, 3.960] | 4.073 [4.052, 4.093] | 173.5 | 181.9 | ok |
| terrio-cog (P) | 78.63 | 0.825 [0.812, 0.846] | 1.786 [1.773, 1.833] | 1.851 [1.821, 1.899] | 78.5 | 124.0 | ok |
| cogzilla-cog (P) | 416.90 | 4.368 [4.313, 4.394] | 9.473 [9.414, 9.498] | 9.784 [9.691, 9.867] | 416.7 | 270.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 318.91 | 8.50 | skarve | 7 | 7 | 349.61 |
| skarve-skv | 318.91 | 8.50 | terrio | 8 | 8 | 217.84 |
| skarve-cog | 198.66 | 8.46 | skarve | 4 | 4 | 489.21 |
| skarve-cog | 198.66 | 8.46 | terrio | 5 | 5 | 357.44 |
| exact-feature-cog | 198.66 | 8.46 | skarve | no finite | none | -2,152.86 |
| exact-feature-cog | 198.66 | 8.46 | terrio | no finite | none | -2,284.63 |
| exact-feature-cog | 198.66 | 8.46 | exact-feature | 10 | 10 | 81.90 |
| exact-raster-cog | 198.66 | 8.46 | skarve | no finite | none | -1,655.88 |
| exact-raster-cog | 198.66 | 8.46 | terrio | no finite | none | -1,787.65 |
| exact-raster-cog | 198.66 | 8.46 | exact-raster | 12 | 11 | 37.12 |
| gdal-feature-cog | 198.66 | 8.46 | skarve | no finite | none | -868.64 |
| gdal-feature-cog | 198.66 | 8.46 | terrio | no finite | none | -1,000.41 |
| gdal-feature-cog | 198.66 | 8.46 | gdal-feature | 10 | 9 | 79.51 |
| gdal-raster-cog | 198.66 | 8.46 | skarve | no finite | none | -1,213.47 |
| gdal-raster-cog | 198.66 | 8.46 | terrio | no finite | none | -1,345.24 |
| gdal-raster-cog | 198.66 | 8.46 | gdal-raster | 10 | 10 | 74.53 |
| terrio-cog | 198.66 | 8.46 | skarve | 12 | 13 | 15.37 |
| terrio-cog | 198.66 | 8.46 | terrio | 31 | none | -116.40 |
| cogzilla-cog | 198.66 | 8.46 | skarve | no finite | none | -4,378.08 |
| cogzilla-cog | 198.66 | 8.46 | terrio | no finite | none | -4,509.85 |
| cogzilla-cog | 198.66 | 8.46 | cogzilla | 15 | none | -26.74 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.29 | — | 1.019 [1.008, 1.129] | 1.038 [0.921, 1.063] | 52.2 | 61.4 | ok |
| skarve-skv (P) | 23.31 | 0.981 [0.886, 0.992] | — | 0.947 [0.903, 1.045] | 49.6 | 60.4 | ok |
| exact-feature | 46.29 | 1.913 [1.758, 1.991] | 1.994 [1.895, 2.046] | 1.848 [1.829, 2.098] | 46.3 | 95.3 | ok |
| exact-raster | 39.95 | 1.642 [1.511, 1.740] | 1.712 [1.627, 1.766] | 1.603 [1.577, 1.808] | 40.0 | 98.2 | ok |
| gdal-feature | 26.88 | 1.123 [1.012, 1.162] | 1.150 [1.113, 1.185] | 1.068 [1.052, 1.226] | 26.9 | 93.5 | ok |
| gdal-raster | 27.23 | 1.133 [1.029, 1.185] | 1.173 [1.123, 1.201] | 1.094 [1.068, 1.234] | 27.2 | 96.7 | ok |
| terrio | 35.75 | 1.478 [1.346, 1.559] | 1.536 [1.465, 1.570] | 1.436 [1.397, 1.594] | 124.2 | 89.6 | ok |
| cogzilla | 77.63 | 3.224 [2.938, 3.346] | 3.320 [3.195, 3.427] | 3.088 [3.050, 3.525] | 77.8 | 247.5 | ok |
| skarve-cog (P) | 25.15 | 0.964 [0.941, 1.086] | 1.056 [0.957, 1.107] | — | 51.4 | 61.2 | ok |
| exact-feature-cog (P) | 46.88 | 1.930 [1.766, 2.020] | 2.032 [1.912, 2.050] | 1.877 [1.842, 2.131] | 46.9 | 95.2 | ok |
| exact-raster-cog (P) | 40.27 | 1.661 [1.522, 1.737] | 1.722 [1.646, 1.789] | 1.606 [1.569, 1.832] | 40.2 | 98.3 | ok |
| gdal-feature-cog (P) | 26.87 | 1.105 [1.015, 1.164] | 1.164 [1.095, 1.179] | 1.080 [1.047, 1.224] | 26.9 | 93.5 | ok |
| gdal-raster-cog (P) | 27.45 | 1.137 [1.044, 1.191] | 1.179 [1.126, 1.210] | 1.095 [1.074, 1.244] | 27.5 | 96.6 | ok |
| terrio-cog (P) | 34.73 | 1.423 [1.318, 1.520] | 1.500 [1.410, 1.539] | 1.404 [1.374, 1.578] | 123.4 | 89.7 | ok |
| cogzilla-cog (P) | 76.68 | 3.196 [2.903, 3.307] | 3.286 [3.166, 3.376] | 3.059 [3.001, 3.484] | 76.8 | 247.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.33 | 0.12 | skarve | 6 | 6 | 9.12 |
| skarve-skv | 5.33 | 0.12 | gdal-feature | 2 | 2 | 37.45 |
| skarve-cog | 10.97 | 0.09 | skarve | no finite | none | -4.22 |
| skarve-cog | 10.97 | 0.09 | gdal-feature | 7 | 3 | 24.11 |
| exact-feature-cog | 10.97 | 0.09 | skarve | no finite | none | -299.03 |
| exact-feature-cog | 10.97 | 0.09 | gdal-feature | no finite | none | -270.69 |
| exact-feature-cog | 10.97 | 0.09 | exact-feature | no finite | none | -17.79 |
| exact-raster-cog | 10.97 | 0.09 | skarve | no finite | none | -212.03 |
| exact-raster-cog | 10.97 | 0.09 | gdal-feature | no finite | none | -183.70 |
| exact-raster-cog | 10.97 | 0.09 | exact-raster | no finite | none | -13.75 |
| gdal-feature-cog | 10.97 | 0.09 | skarve | no finite | none | -40.21 |
| gdal-feature-cog | 10.97 | 0.09 | gdal-feature | 1211 | none | -11.88 |
| gdal-raster-cog | 10.97 | 0.09 | skarve | no finite | none | -46.64 |
| gdal-raster-cog | 10.97 | 0.09 | gdal-feature | no finite | none | -18.31 |
| gdal-raster-cog | 10.97 | 0.09 | gdal-raster | no finite | none | -13.39 |
| terrio-cog | 10.97 | 0.09 | skarve | no finite | none | -143.74 |
| terrio-cog | 10.97 | 0.09 | gdal-feature | no finite | none | -115.41 |
| terrio-cog | 10.97 | 0.09 | terrio | 11 | none | -0.70 |
| cogzilla-cog | 10.97 | 0.09 | skarve | no finite | none | -686.67 |
| cogzilla-cog | 10.97 | 0.09 | gdal-feature | no finite | none | -658.33 |
| cogzilla-cog | 10.97 | 0.09 | cogzilla | 12 | 12 | 1.27 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.10 | — | 0.958 [0.948, 0.976] | 1.013 [1.001, 1.020] | 40.1 | 55.7 | ok |
| skarve-skv (P) | 41.81 | 1.044 [1.024, 1.055] | — | 1.060 [1.040, 1.080] | 41.7 | 56.5 | ok |
| exact-feature | 46.61 | 1.169 [1.157, 1.176] | 1.118 [1.107, 1.129] | 1.186 [1.169, 1.194] | 46.6 | 95.4 | ok |
| exact-raster | 39.60 | 0.992 [0.980, 0.999] | 0.953 [0.940, 0.963] | 1.005 [0.993, 1.029] | 39.6 | 98.2 | ok |
| gdal-feature | 26.75 | 0.668 [0.663, 0.675] | 0.641 [0.635, 0.647] | 0.674 [0.670, 0.689] | 26.7 | 93.6 | ok |
| gdal-raster | 27.27 | 0.682 [0.677, 0.690] | 0.653 [0.648, 0.665] | 0.693 [0.684, 0.701] | 27.2 | 96.6 | ok |
| terrio | 82.47 | 2.057 [2.051, 2.074] | 1.971 [1.963, 2.006] | 2.092 [2.068, 2.123] | 82.5 | 85.9 | ok |
| cogzilla | 76.60 | 1.910 [1.906, 1.926] | 1.838 [1.821, 1.863] | 1.946 [1.920, 1.984] | 76.6 | 248.7 | ok |
| skarve-cog (P) | 39.42 | 0.987 [0.981, 0.999] | 0.944 [0.926, 0.962] | — | 39.4 | 56.3 | ok |
| exact-feature-cog (P) | 46.75 | 1.170 [1.161, 1.178] | 1.117 [1.110, 1.138] | 1.185 [1.177, 1.216] | 46.7 | 95.3 | ok |
| exact-raster-cog (P) | 39.92 | 0.997 [0.991, 1.006] | 0.957 [0.949, 0.968] | 1.010 [1.002, 1.031] | 39.9 | 98.0 | ok |
| gdal-feature-cog (P) | 26.88 | 0.673 [0.664, 0.677] | 0.644 [0.636, 0.658] | 0.683 [0.673, 0.692] | 26.8 | 93.8 | ok |
| gdal-raster-cog (P) | 27.36 | 0.684 [0.681, 0.690] | 0.655 [0.650, 0.665] | 0.693 [0.687, 0.702] | 27.3 | 96.4 | ok |
| terrio-cog (P) | 82.15 | 2.053 [2.043, 2.064] | 1.961 [1.951, 1.998] | 2.083 [2.050, 2.131] | 82.1 | 85.9 | ok |
| cogzilla-cog (P) | 76.37 | 1.912 [1.899, 1.928] | 1.831 [1.815, 1.864] | 1.939 [1.909, 1.978] | 76.3 | 248.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.51 | 0.12 | skarve | no finite | none | -27.66 |
| skarve-skv | 5.51 | 0.12 | gdal-feature | no finite | none | -199.43 |
| skarve-cog | 10.27 | 0.09 | skarve | 16 | none | -3.68 |
| skarve-cog | 10.27 | 0.09 | gdal-feature | no finite | none | -175.44 |
| exact-feature-cog | 10.27 | 0.09 | skarve | no finite | none | -99.13 |
| exact-feature-cog | 10.27 | 0.09 | gdal-feature | no finite | none | -270.89 |
| exact-feature-cog | 10.27 | 0.09 | exact-feature | no finite | none | -11.87 |
| exact-raster-cog | 10.27 | 0.09 | skarve | 57 | none | -9.89 |
| exact-raster-cog | 10.27 | 0.09 | gdal-feature | no finite | none | -181.65 |
| exact-raster-cog | 10.27 | 0.09 | exact-raster | no finite | none | -13.74 |
| gdal-feature-cog | 10.27 | 0.09 | skarve | 1 | 1 | 159.41 |
| gdal-feature-cog | 10.27 | 0.09 | gdal-feature | no finite | none | -12.35 |
| gdal-raster-cog | 10.27 | 0.09 | skarve | 1 | 1 | 152.96 |
| gdal-raster-cog | 10.27 | 0.09 | gdal-feature | no finite | none | -18.80 |
| gdal-raster-cog | 10.27 | 0.09 | gdal-raster | no finite | none | -11.70 |
| terrio-cog | 10.27 | 0.09 | skarve | no finite | none | -558.94 |
| terrio-cog | 10.27 | 0.09 | gdal-feature | no finite | none | -730.70 |
| terrio-cog | 10.27 | 0.09 | terrio | 32 | none | -5.88 |
| cogzilla-cog | 10.27 | 0.09 | skarve | no finite | none | -485.22 |
| cogzilla-cog | 10.27 | 0.09 | gdal-feature | no finite | none | -656.98 |
| cogzilla-cog | 10.27 | 0.09 | cogzilla | 44 | none | -7.92 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.86 | — | 1.556 [1.464, 1.574] | 1.476 [1.441, 1.523] | 94.9 | 91.5 | ok |
| skarve-skv (P) | 18.86 | 0.643 [0.635, 0.683] | — | 0.975 [0.932, 1.014] | 58.0 | 63.8 | ok |
| exact-feature | 239.70 | 8.256 [8.084, 8.598] | 12.711 [12.586, 12.810] | 12.398 [11.936, 12.790] | 241.1 | 144.3 | ok |
| exact-raster | 157.25 | 5.492 [5.345, 5.644] | 8.361 [8.213, 8.435] | 8.133 [7.969, 8.337] | 182.2 | 127.5 | ok |
| gdal-feature | 73.42 | 2.554 [2.536, 2.591] | 3.938 [3.812, 4.004] | 3.820 [3.655, 3.946] | 80.7 | 127.6 | ok |
| gdal-raster | 61.68 | 2.151 [2.055, 2.185] | 3.261 [3.132, 3.387] | 3.175 [3.087, 3.264] | 128.4 | 167.9 | ok |
| terrio | 49.22 | 1.721 [1.691, 1.744] | 2.626 [2.555, 2.699] | 2.544 [2.497, 2.654] | 144.8 | 166.2 | ok |
| cogzilla | 468.54 | 16.238 [16.056, 16.708] | 24.846 [24.487, 25.277] | 24.322 [23.581, 24.834] | 468.6 | 299.8 | ok |
| skarve-cog (P) | 19.32 | 0.678 [0.657, 0.694] | 1.025 [0.987, 1.073] | — | 58.0 | 79.2 | ok |
| exact-feature-cog (P) | 235.85 | 8.187 [8.069, 8.439] | 12.558 [12.239, 12.725] | 12.273 [11.827, 12.368] | 240.4 | 145.9 | ok |
| exact-raster-cog (P) | 153.70 | 5.314 [5.213, 5.512] | 8.162 [8.009, 8.224] | 7.957 [7.710, 8.162] | 167.0 | 143.0 | ok |
| gdal-feature-cog (P) | 82.79 | 2.836 [2.732, 2.939] | 4.360 [4.250, 4.446] | 4.267 [4.064, 4.370] | 97.9 | 120.3 | ok |
| gdal-raster-cog (P) | 58.19 | 1.999 [1.979, 2.078] | 3.086 [3.021, 3.170] | 3.003 [2.923, 3.110] | 110.8 | 162.8 | ok |
| terrio-cog (P) | 47.99 | 1.669 [1.587, 1.699] | 2.539 [2.490, 2.588] | 2.482 [2.372, 2.559] | 148.2 | 154.9 | ok |
| cogzilla-cog (P) | 468.69 | 16.272 [16.029, 16.727] | 24.795 [24.508, 25.235] | 24.323 [23.612, 24.842] | 469.4 | 290.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 61.17 | 2.21 | skarve | 7 | 6 | 71.13 |
| skarve-skv | 61.17 | 2.21 | terrio | 3 | 2 | 336.29 |
| skarve-cog | 57.21 | 2.10 | skarve | 6 | 6 | 68.46 |
| skarve-cog | 57.21 | 2.10 | terrio | 2 | 2 | 333.62 |
| exact-feature-cog | 57.21 | 2.10 | skarve | no finite | none | -2,742.61 |
| exact-feature-cog | 57.21 | 2.10 | terrio | no finite | none | -2,477.45 |
| exact-feature-cog | 57.21 | 2.10 | exact-feature | 15 | none | -5.04 |
| exact-raster-cog | 57.21 | 2.10 | skarve | no finite | none | -1,675.56 |
| exact-raster-cog | 57.21 | 2.10 | terrio | no finite | none | -1,410.41 |
| exact-raster-cog | 57.21 | 2.10 | exact-raster | 17 | none | -4.61 |
| gdal-feature-cog | 57.21 | 2.10 | skarve | no finite | none | -741.59 |
| gdal-feature-cog | 57.21 | 2.10 | terrio | no finite | none | -476.43 |
| gdal-feature-cog | 57.21 | 2.10 | gdal-feature | no finite | none | -159.62 |
| gdal-raster-cog | 57.21 | 2.10 | skarve | no finite | none | -434.79 |
| gdal-raster-cog | 57.21 | 2.10 | terrio | no finite | none | -169.63 |
| gdal-raster-cog | 57.21 | 2.10 | gdal-raster | 17 | none | -14.96 |
| terrio-cog | 57.21 | 2.10 | skarve | no finite | none | -301.06 |
| terrio-cog | 57.21 | 2.10 | terrio | 47 | none | -35.90 |
| cogzilla-cog | 57.21 | 2.10 | skarve | no finite | none | -5,774.42 |
| cogzilla-cog | 57.21 | 2.10 | terrio | no finite | none | -5,509.26 |
| cogzilla-cog | 57.21 | 2.10 | cogzilla | no finite | none | -56.24 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.98 | — | 1.438 [1.423, 1.474] | 1.345 [1.288, 1.371] | 52.0 | 74.1 | ok |
| skarve-skv (P) | 35.74 | 0.695 [0.678, 0.703] | — | 0.929 [0.901, 0.940] | 35.7 | 58.6 | ok |
| exact-feature | 219.95 | 4.247 [4.144, 4.275] | 6.087 [6.026, 6.240] | 5.673 [5.468, 5.825] | 219.9 | 122.7 | ok |
| exact-raster | 167.57 | 3.256 [3.195, 3.309] | 4.703 [4.661, 4.725] | 4.328 [4.220, 4.457] | 167.5 | 147.2 | ok |
| gdal-feature | 43.59 | 0.842 [0.835, 0.861] | 1.225 [1.212, 1.234] | 1.125 [1.102, 1.147] | 43.5 | 119.4 | ok |
| gdal-raster | 81.71 | 1.581 [1.535, 1.608] | 2.282 [2.238, 2.300] | 2.103 [2.047, 2.146] | 81.6 | 186.9 | ok |
| terrio | 97.17 | 1.878 [1.855, 1.905] | 2.723 [2.668, 2.748] | 2.515 [2.439, 2.549] | 97.2 | 141.5 | ok |
| cogzilla | 468.93 | 9.050 [8.920, 9.223] | 13.112 [12.966, 13.203] | 12.157 [11.822, 12.348] | 468.8 | 298.4 | ok |
| skarve-cog (P) | 38.57 | 0.743 [0.729, 0.776] | 1.077 [1.064, 1.110] | — | 38.5 | 75.9 | ok |
| exact-feature-cog (P) | 210.37 | 4.014 [4.002, 4.150] | 5.866 [5.796, 5.918] | 5.400 [5.328, 5.498] | 210.4 | 118.5 | ok |
| exact-raster-cog (P) | 156.77 | 3.021 [2.993, 3.083] | 4.392 [4.349, 4.419] | 4.054 [3.953, 4.132] | 156.7 | 143.6 | ok |
| gdal-feature-cog (P) | 33.37 | 0.644 [0.635, 0.655] | 0.933 [0.921, 0.937] | 0.854 [0.844, 0.881] | 33.3 | 116.6 | ok |
| gdal-raster-cog (P) | 67.97 | 1.319 [1.289, 1.344] | 1.903 [1.862, 1.931] | 1.770 [1.710, 1.809] | 67.9 | 203.1 | ok |
| terrio-cog (P) | 98.24 | 1.880 [1.851, 1.944] | 2.745 [2.683, 2.782] | 2.531 [2.458, 2.582] | 98.1 | 142.3 | ok |
| cogzilla-cog (P) | 467.26 | 8.955 [8.912, 9.191] | 13.092 [12.984, 13.167] | 12.077 [11.818, 12.257] | 467.2 | 290.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 107.63 | 2.21 | skarve | 7 | 7 | 99.12 |
| skarve-skv | 107.63 | 2.21 | gdal-feature | 14 | none | -0.09 |
| skarve-cog | 104.66 | 2.10 | skarve | 8 | 9 | 63.86 |
| skarve-cog | 104.66 | 2.10 | gdal-feature | 21 | none | -35.35 |
| exact-feature-cog | 104.66 | 2.10 | skarve | no finite | none | -2,161.47 |
| exact-feature-cog | 104.66 | 2.10 | gdal-feature | no finite | none | -2,260.68 |
| exact-feature-cog | 104.66 | 2.10 | exact-feature | 11 | 11 | 22.13 |
| exact-raster-cog | 104.66 | 2.10 | skarve | no finite | none | -1,472.06 |
| exact-raster-cog | 104.66 | 2.10 | gdal-feature | no finite | none | -1,571.27 |
| exact-raster-cog | 104.66 | 2.10 | exact-raster | 10 | 9 | 48.58 |
| gdal-feature-cog | 104.66 | 2.10 | skarve | 6 | 6 | 135.07 |
| gdal-feature-cog | 104.66 | 2.10 | gdal-feature | 11 | 10 | 35.86 |
| gdal-raster-cog | 104.66 | 2.10 | skarve | no finite | none | -313.84 |
| gdal-raster-cog | 104.66 | 2.10 | gdal-feature | no finite | none | -413.05 |
| gdal-raster-cog | 104.66 | 2.10 | gdal-raster | 8 | 8 | 71.10 |
| terrio-cog | 104.66 | 2.10 | skarve | no finite | none | -704.35 |
| terrio-cog | 104.66 | 2.10 | gdal-feature | no finite | none | -803.56 |
| terrio-cog | 104.66 | 2.10 | terrio | no finite | none | -112.07 |
| cogzilla-cog | 104.66 | 2.10 | skarve | no finite | none | -5,511.30 |
| cogzilla-cog | 104.66 | 2.10 | gdal-feature | no finite | none | -5,610.51 |
| cogzilla-cog | 104.66 | 2.10 | cogzilla | 63 | none | -86.80 |

## Fixed zones and grids on other hosts · [gha-52058633079-160966226162](https://github.com/FlorentCf/skarve/actions/runs/52058633079/job/160966226162)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6973P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/178606701a069e9c8086080d9a382f548fd41f12)

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.02 | — | 1.012 [0.929, 1.055] | 54.9 | 60.5 | ok |
| skarve-skv (P) | 25.09 | 0.989 [0.948, 1.077] | — | 53.6 | 61.0 | ok |
| exact-feature | 48.90 | 1.984 [1.918, 2.032] | 2.006 [1.814, 2.046] | 48.9 | 95.5 | ok |
| exact-raster | 41.15 | 1.718 [1.661, 1.758] | 1.734 [1.566, 1.776] | 41.2 | 98.3 | ok |
| gdal-feature | 27.36 | 1.153 [1.109, 1.179] | 1.150 [1.060, 1.179] | 27.4 | 93.8 | ok |
| gdal-raster | 29.97 | 1.187 [1.146, 1.206] | 1.195 [1.086, 1.210] | 30.0 | 96.2 | ok |
| terrio | 37.82 | 1.556 [1.517, 1.584] | 1.565 [1.429, 1.628] | 129.7 | 89.4 | ok |
| geohalo | 61.49 | 2.607 [2.541, 2.636] | 2.642 [2.438, 2.675] | 61.5 | 310.6 | ok |
| extractrs | 26.74 | 1.117 [1.079, 1.145] | 1.136 [1.010, 1.146] | 26.7 | 303.8 | ok |
| geohalo-ram (P) | 2.15 | 0.086 [0.083, 0.095] | 0.092 [0.078, 0.097] | 2.2 | 310.0 | ok |
| extractrs-ram (P) | 2.42 | 0.097 [0.092, 0.103] | 0.096 [0.089, 0.104] | 2.4 | 277.2 | ok |
| geohalo-npz (P) | 4.98 | 0.206 [0.183, 0.214] | 0.210 [0.189, 0.216] | 5.0 | 290.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.23 | 0.12 | skarve | no finite | none | -5.51 |
| skarve-skv | 6.23 | 0.12 | extractrs | 4 | 5 | 24.35 |
| geohalo-ram | 88.30 | 0.00 | skarve | 4 | 4 | 206.48 |
| geohalo-ram | 88.30 | 0.00 | extractrs | 4 | 4 | 236.34 |
| geohalo-ram | 88.30 | 0.00 | geohalo | 2 | 2 | 710.65 |
| extractrs-ram | 35.70 | 0.00 | skarve | 2 | 2 | 256.43 |
| extractrs-ram | 35.70 | 0.00 | extractrs | 2 | 2 | 286.30 |
| geohalo-npz | 83.14 | 0.47 | skarve | 5 | 4 | 175.73 |
| geohalo-npz | 83.14 | 0.47 | extractrs | 4 | 4 | 205.59 |
| geohalo-npz | 83.14 | 0.47 | geohalo | 2 | 2 | 679.90 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 44.16 | — | 0.953 [0.936, 0.974] | 44.1 | 56.2 | ok |
| skarve-skv (P) | 46.34 | 1.050 [1.027, 1.068] | — | 46.2 | 56.7 | ok |
| exact-feature | 49.61 | 1.124 [1.105, 1.144] | 1.074 [1.056, 1.088] | 49.6 | 95.4 | ok |
| exact-raster | 44.06 | 0.993 [0.986, 1.008] | 0.948 [0.944, 0.962] | 44.0 | 98.5 | ok |
| gdal-feature | 29.00 | 0.660 [0.657, 0.671] | 0.632 [0.621, 0.640] | 28.9 | 93.6 | ok |
| gdal-raster | 30.04 | 0.680 [0.665, 0.692] | 0.648 [0.632, 0.651] | 29.9 | 96.7 | ok |
| terrio | 89.30 | 2.036 [1.990, 2.053] | 1.942 [1.910, 1.963] | 89.3 | 85.9 | ok |
| geohalo | 65.59 | 1.480 [1.461, 1.521] | 1.419 [1.402, 1.442] | 65.5 | 310.8 | ok |
| extractrs | 27.59 | 0.626 [0.622, 0.635] | 0.599 [0.588, 0.608] | 27.5 | 303.8 | ok |
| geohalo-ram (P) | 2.17 | 0.049 [0.047, 0.053] | 0.047 [0.045, 0.050] | 2.2 | 310.8 | ok |
| extractrs-ram (P) | 2.49 | 0.056 [0.052, 0.058] | 0.054 [0.049, 0.054] | 2.5 | 277.2 | ok |
| geohalo-npz (P) | 5.13 | 0.116 [0.113, 0.121] | 0.110 [0.108, 0.116] | 5.0 | 291.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.16 | 0.12 | skarve | no finite | none | -34.01 |
| skarve-skv | 6.16 | 0.12 | extractrs | no finite | none | -243.54 |
| geohalo-ram | 81.05 | 0.00 | skarve | 2 | 2 | 454.80 |
| geohalo-ram | 81.05 | 0.00 | extractrs | 4 | 4 | 245.28 |
| geohalo-ram | 81.05 | 0.00 | geohalo | 2 | 2 | 734.26 |
| extractrs-ram | 35.61 | 0.00 | skarve | 1 | 1 | 496.89 |
| extractrs-ram | 35.61 | 0.00 | extractrs | 2 | 2 | 287.37 |
| geohalo-npz | 83.65 | 0.47 | skarve | 3 | 3 | 413.21 |
| geohalo-npz | 83.65 | 0.47 | extractrs | 4 | 4 | 203.68 |
| geohalo-npz | 83.65 | 0.47 | geohalo | 2 | 2 | 692.67 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 76.85 | — | 6.497 [6.394, 6.535] | 77.1 | 69.0 | ok |
| skarve-skv (P) | 12.01 | 0.154 [0.153, 0.156] | — | 13.4 | 53.9 | ok |
| exact-feature | 56.83 | 0.744 [0.724, 0.760] | 4.790 [4.709, 4.889] | 56.9 | 117.1 | ok |
| exact-raster | 36.53 | 0.475 [0.463, 0.505] | 3.116 [3.001, 3.191] | 78.6 | 143.3 | ok |
| gdal-feature | 55.42 | 0.729 [0.721, 0.750] | 4.732 [4.638, 4.891] | 55.5 | 117.4 | ok |
| gdal-raster | 66.17 | 0.869 [0.827, 0.915] | 5.624 [5.428, 5.806] | 164.0 | 180.7 | ok |
| terrio | 44.05 | 0.566 [0.552, 0.625] | 3.683 [3.607, 3.942] | 68.5 | 112.6 | ok |
| geohalo | 47.10 | 0.624 [0.596, 0.634] | 4.016 [3.895, 4.142] | 74.4 | 348.4 | ok |
| extractrs | 39.84 | 0.518 [0.507, 0.530] | 3.382 [3.291, 3.448] | 68.6 | 311.0 | ok |
| geohalo-ram (P) | 21.11 | 0.270 [0.265, 0.287] | 1.803 [1.709, 1.843] | 47.5 | 345.0 | ok |
| extractrs-ram (P) | 23.31 | 0.309 [0.293, 0.325] | 1.990 [1.923, 2.088] | 51.8 | 313.1 | ok |
| geohalo-npz (P) | 24.95 | 0.321 [0.313, 0.342] | 2.069 [2.055, 2.198] | 53.8 | 327.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 218.71 | 8.50 | skarve | 4 | 4 | 613.91 |
| skarve-skv | 218.71 | 8.50 | exact-raster | 9 | 9 | 103.51 |
| geohalo-ram | 42.93 | 0.00 | skarve | 1 | 1 | 670.85 |
| geohalo-ram | 42.93 | 0.00 | exact-raster | 3 | 3 | 160.46 |
| geohalo-ram | 42.93 | 0.00 | geohalo | 2 | 2 | 298.01 |
| extractrs-ram | 27.39 | 0.00 | skarve | 1 | 1 | 650.97 |
| extractrs-ram | 27.39 | 0.00 | exact-raster | 3 | 3 | 140.57 |
| extractrs-ram | 27.39 | 0.00 | extractrs | 2 | 2 | 177.72 |
| geohalo-npz | 46.88 | 0.58 | skarve | 1 | 2 | 616.13 |
| geohalo-npz | 46.88 | 0.58 | exact-raster | 5 | 5 | 105.74 |
| geohalo-npz | 46.88 | 0.58 | geohalo | 3 | 3 | 243.29 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 70.59 | — | 6.321 [6.139, 6.478] | 70.6 | 69.4 | ok |
| skarve-skv (P) | 11.16 | 0.158 [0.154, 0.163] | — | 11.1 | 54.2 | ok |
| exact-feature | 54.31 | 0.763 [0.756, 0.773] | 4.870 [4.640, 4.947] | 54.3 | 107.3 | ok |
| exact-raster | 58.52 | 0.833 [0.811, 0.848] | 5.236 [5.086, 5.405] | 58.4 | 138.0 | ok |
| gdal-feature | 50.94 | 0.717 [0.696, 0.725] | 4.544 [4.461, 4.634] | 50.9 | 108.9 | ok |
| gdal-raster | 90.86 | 1.274 [1.256, 1.302] | 8.153 [7.938, 8.244] | 90.8 | 171.0 | ok |
| terrio | 55.99 | 0.786 [0.762, 0.812] | 5.020 [4.907, 5.093] | 55.9 | 96.6 | ok |
| geohalo | 63.29 | 0.899 [0.869, 0.943] | 5.659 [5.483, 6.189] | 63.2 | 329.7 | ok |
| extractrs | 58.35 | 0.817 [0.811, 0.836] | 5.254 [5.007, 5.439] | 58.2 | 300.7 | ok |
| geohalo-ram (P) | 41.31 | 0.581 [0.569, 0.596] | 3.683 [3.581, 3.758] | 41.2 | 328.6 | ok |
| extractrs-ram (P) | 41.98 | 0.594 [0.581, 0.597] | 3.733 [3.665, 3.854] | 41.7 | 297.5 | ok |
| geohalo-npz (P) | 44.51 | 0.624 [0.613, 0.632] | 4.001 [3.831, 4.066] | 44.5 | 315.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.62 | 8.50 | skarve | 6 | 6 | 430.80 |
| skarve-skv | 350.62 | 8.50 | gdal-feature | 9 | 9 | 165.71 |
| geohalo-ram | 41.82 | 0.00 | skarve | 2 | 2 | 349.64 |
| geohalo-ram | 41.82 | 0.00 | gdal-feature | 5 | 5 | 84.55 |
| geohalo-ram | 41.82 | 0.00 | geohalo | 2 | 2 | 267.49 |
| extractrs-ram | 27.52 | 0.00 | skarve | 1 | 1 | 353.04 |
| extractrs-ram | 27.52 | 0.00 | gdal-feature | 4 | 3 | 87.95 |
| extractrs-ram | 27.52 | 0.00 | extractrs | 2 | 2 | 191.80 |
| geohalo-npz | 54.77 | 0.58 | skarve | 3 | 3 | 293.21 |
| geohalo-npz | 54.77 | 0.58 | gdal-feature | 9 | 9 | 28.12 |
| geohalo-npz | 54.77 | 0.58 | geohalo | 3 | 3 | 211.06 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 60.01 | — | 2.428 [2.294, 2.634] | 168.0 | 97.9 | ok |
| skarve-skv (P) | 24.96 | 0.412 [0.380, 0.436] | — | 40.1 | 59.0 | ok |
| exact-feature | 108.68 | 1.801 [1.691, 1.906] | 4.372 [4.296, 4.532] | 108.9 | 126.2 | ok |
| exact-raster | 75.86 | 1.265 [1.170, 1.312] | 3.055 [2.932, 3.146] | 119.2 | 144.5 | ok |
| gdal-feature | 96.66 | 1.592 [1.499, 1.672] | 3.832 [3.713, 3.998] | 96.9 | 133.9 | ok |
| gdal-raster | 93.72 | 1.594 [1.469, 1.628] | 3.735 [3.604, 3.943] | 187.6 | 180.1 | ok |
| terrio | 40.48 | 0.688 [0.651, 0.711] | 1.660 [1.577, 1.748] | 96.7 | 125.9 | ok |
| geohalo | 161.58 | 2.735 [2.557, 2.806] | 6.486 [6.406, 6.742] | 204.6 | 476.1 | ok |
| extractrs | 87.88 | 1.462 [1.371, 1.514] | 3.505 [3.361, 3.586] | 137.2 | 397.3 | ok |
| geohalo-ram (P) | 43.88 | 0.731 [0.677, 0.773] | 1.743 [1.676, 1.804] | 93.7 | 437.7 | ok |
| extractrs-ram (P) | 48.07 | 0.796 [0.739, 0.838] | 1.933 [1.831, 1.978] | 96.5 | 385.3 | ok |
| geohalo-npz (P) | 54.28 | 0.889 [0.828, 0.948] | 2.186 [2.043, 2.248] | 103.7 | 418.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 218.71 | 8.50 | skarve | 7 | 7 | 246.59 |
| skarve-skv | 218.71 | 8.50 | terrio | 15 | none | -6.36 |
| geohalo-ram | 168.44 | 0.00 | skarve | 11 | 10 | 53.94 |
| geohalo-ram | 168.44 | 0.00 | terrio | no finite | none | -199.00 |
| geohalo-ram | 168.44 | 0.00 | geohalo | 2 | 2 | 1,404.49 |
| extractrs-ram | 49.95 | 0.00 | skarve | 5 | 5 | 114.17 |
| extractrs-ram | 49.95 | 0.00 | terrio | no finite | none | -138.78 |
| extractrs-ram | 49.95 | 0.00 | extractrs | 2 | 2 | 465.57 |
| geohalo-npz | 180.91 | 10.29 | skarve | 32 | none | -96.36 |
| geohalo-npz | 180.91 | 10.29 | terrio | no finite | none | -349.31 |
| geohalo-npz | 180.91 | 10.29 | geohalo | 2 | 2 | 1,254.18 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 93.54 | — | 2.815 [2.742, 2.871] | 93.5 | 75.7 | ok |
| skarve-skv (P) | 33.09 | 0.355 [0.348, 0.365] | — | 33.0 | 54.7 | ok |
| exact-feature | 111.38 | 1.183 [1.153, 1.196] | 3.309 [3.238, 3.396] | 111.4 | 120.1 | ok |
| exact-raster | 102.33 | 1.061 [1.042, 1.110] | 3.005 [2.924, 3.106] | 102.2 | 136.3 | ok |
| gdal-feature | 96.32 | 1.024 [0.999, 1.045] | 2.904 [2.771, 2.939] | 96.2 | 120.1 | ok |
| gdal-raster | 122.64 | 1.299 [1.269, 1.324] | 3.700 [3.554, 3.757] | 122.0 | 172.2 | ok |
| terrio | 75.74 | 0.802 [0.784, 0.823] | 2.262 [2.199, 2.309] | 75.6 | 127.0 | ok |
| geohalo | 195.48 | 2.076 [1.974, 2.116] | 5.763 [5.584, 5.979] | 195.4 | 437.2 | ok |
| extractrs | 117.64 | 1.246 [1.230, 1.266] | 3.478 [3.435, 3.554] | 117.5 | 383.9 | ok |
| geohalo-ram (P) | 79.62 | 0.838 [0.822, 0.860] | 2.352 [2.297, 2.422] | 79.5 | 423.5 | ok |
| extractrs-ram (P) | 77.13 | 0.822 [0.809, 0.835] | 2.320 [2.254, 2.363] | 76.9 | 375.8 | ok |
| geohalo-npz (P) | 85.25 | 0.906 [0.893, 0.921] | 2.537 [2.470, 2.623] | 85.2 | 402.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.62 | 8.50 | skarve | 6 | 6 | 445.66 |
| skarve-skv | 350.62 | 8.50 | terrio | 9 | 9 | 198.52 |
| geohalo-ram | 179.29 | 0.00 | skarve | 13 | 12 | 19.42 |
| geohalo-ram | 179.29 | 0.00 | terrio | no finite | none | -227.72 |
| geohalo-ram | 179.29 | 0.00 | geohalo | 2 | 2 | 1,323.26 |
| extractrs-ram | 49.93 | 0.00 | skarve | 4 | 4 | 169.50 |
| extractrs-ram | 49.93 | 0.00 | terrio | no finite | none | -77.64 |
| extractrs-ram | 49.93 | 0.00 | extractrs | 2 | 2 | 470.03 |
| geohalo-npz | 190.61 | 10.29 | skarve | 23 | none | -75.74 |
| geohalo-npz | 190.61 | 10.29 | terrio | no finite | none | -322.88 |
| geohalo-npz | 190.61 | 10.29 | geohalo | 2 | 2 | 1,228.09 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 115.80 | — | 5.589 [5.377, 5.688] | 415.0 | 108.8 | ok |
| skarve-skv (P) | 20.80 | 0.179 [0.176, 0.186] | — | 65.6 | 61.6 | ok |
| exact-feature | 283.43 | 2.454 [2.389, 2.524] | 13.531 [13.293, 14.104] | 284.2 | 139.3 | ok |
| exact-raster | 209.34 | 1.835 [1.750, 1.862] | 9.949 [9.702, 10.422] | 254.2 | 163.1 | ok |
| gdal-feature | 188.03 | 1.629 [1.581, 1.681] | 9.052 [8.958, 9.393] | 187.1 | 142.3 | ok |
| gdal-raster | 179.96 | 1.537 [1.519, 1.622] | 8.497 [8.374, 9.066] | 280.1 | 180.9 | ok |
| terrio | 50.89 | 0.430 [0.417, 0.461] | 2.415 [2.309, 2.587] | 127.2 | 158.0 | ok |
| geohalo | 370.85 | 3.262 [3.062, 3.385] | 17.992 [17.089, 18.787] | 455.1 | 475.2 | ok |
| extractrs | 173.34 | 1.524 [1.464, 1.542] | 8.413 [8.090, 8.850] | 266.1 | 390.7 | ok |
| geohalo-ram (P) | 62.99 | 0.545 [0.525, 0.570] | 3.041 [2.879, 3.230] | 154.8 | 467.1 | ok |
| extractrs-ram (P) | 67.06 | 0.574 [0.567, 0.593] | 3.235 [3.026, 3.372] | 156.6 | 390.2 | ok |
| geohalo-npz (P) | 76.21 | 0.672 [0.631, 0.682] | 3.726 [3.499, 3.793] | 169.6 | 426.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 218.71 | 8.50 | skarve | 3 | 3 | 1,023.97 |
| skarve-skv | 218.71 | 8.50 | terrio | 8 | 7 | 173.87 |
| geohalo-ram | 343.74 | 0.00 | skarve | 7 | 7 | 335.96 |
| geohalo-ram | 343.74 | 0.00 | terrio | no finite | none | -514.15 |
| geohalo-ram | 343.74 | 0.00 | geohalo | 2 | 2 | 3,692.44 |
| extractrs-ram | 121.92 | 0.00 | skarve | 3 | 3 | 506.89 |
| extractrs-ram | 121.92 | 0.00 | terrio | no finite | none | -343.21 |
| extractrs-ram | 121.92 | 0.00 | extractrs | 2 | 2 | 1,281.38 |
| geohalo-npz | 367.45 | 14.50 | skarve | 10 | 10 | 140.28 |
| geohalo-npz | 367.45 | 14.50 | terrio | no finite | none | -709.82 |
| geohalo-npz | 367.45 | 14.50 | geohalo | 2 | 2 | 3,496.77 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 102.87 | — | 2.223 [2.178, 2.277] | 102.9 | 77.0 | ok |
| skarve-skv (P) | 46.32 | 0.450 [0.439, 0.459] | — | 46.3 | 55.6 | ok |
| exact-feature | 273.25 | 2.676 [2.592, 2.723] | 5.924 [5.849, 6.052] | 273.2 | 122.6 | ok |
| exact-raster | 233.66 | 2.259 [2.210, 2.351] | 5.062 [4.899, 5.175] | 233.6 | 139.0 | ok |
| gdal-feature | 177.83 | 1.734 [1.696, 1.778] | 3.861 [3.777, 3.969] | 177.7 | 120.0 | ok |
| gdal-raster | 206.31 | 2.025 [1.939, 2.068] | 4.428 [4.355, 4.687] | 206.2 | 173.2 | ok |
| terrio | 96.11 | 0.945 [0.896, 0.964] | 2.065 [2.016, 2.158] | 96.1 | 141.6 | ok |
| geohalo | 392.20 | 3.812 [3.739, 3.906] | 8.456 [8.368, 8.755] | 391.9 | 454.0 | ok |
| extractrs | 198.70 | 1.914 [1.885, 1.982] | 4.304 [4.187, 4.407] | 198.6 | 382.8 | ok |
| geohalo-ram (P) | 79.95 | 0.764 [0.745, 0.800] | 1.727 [1.679, 1.736] | 79.8 | 439.2 | ok |
| extractrs-ram (P) | 94.70 | 0.918 [0.878, 0.942] | 2.030 [1.991, 2.078] | 94.6 | 382.1 | ok |
| geohalo-npz (P) | 96.94 | 0.948 [0.919, 0.971] | 2.091 [2.069, 2.138] | 96.9 | 412.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.62 | 8.50 | skarve | 7 | 7 | 391.75 |
| skarve-skv | 350.62 | 8.50 | terrio | 8 | 8 | 304.22 |
| geohalo-ram | 350.24 | 0.00 | skarve | 16 | none | -43.92 |
| geohalo-ram | 350.24 | 0.00 | terrio | 22 | none | -131.45 |
| geohalo-ram | 350.24 | 0.00 | geohalo | 2 | 2 | 3,750.46 |
| extractrs-ram | 110.37 | 0.00 | skarve | 14 | 12 | 14.93 |
| extractrs-ram | 110.37 | 0.00 | terrio | 79 | none | -72.60 |
| extractrs-ram | 110.37 | 0.00 | extractrs | 2 | 1 | 1,260.81 |
| geohalo-npz | 383.42 | 14.50 | skarve | 65 | none | -314.17 |
| geohalo-npz | 383.42 | 14.50 | terrio | no finite | none | -401.70 |
| geohalo-npz | 383.42 | 14.50 | geohalo | 2 | 2 | 3,480.21 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.14 | — | 9.168 [9.027, 9.423] | 22.4 | 56.6 | ok |
| skarve-skv (P) | 2.39 | 0.109 [0.106, 0.111] | — | 2.6 | 50.8 | ok |
| exact-feature | 13.56 | 0.616 [0.602, 0.635] | 5.576 [5.470, 5.969] | 13.6 | 97.8 | ok |
| exact-raster | 21.86 | 0.981 [0.971, 1.044] | 9.168 [8.783, 9.774] | 66.8 | 142.2 | ok |
| gdal-feature | 13.57 | 0.624 [0.604, 0.647] | 5.671 [5.427, 5.997] | 13.6 | 97.4 | ok |
| gdal-raster | 50.54 | 2.290 [2.247, 2.404] | 21.380 [20.305, 22.294] | 148.0 | 178.3 | ok |
| terrio | 11.78 | 0.533 [0.520, 0.550] | 4.872 [4.675, 5.095] | 12.8 | 80.2 | ok |
| geohalo | 19.48 | 0.877 [0.853, 0.892] | 8.098 [7.697, 8.248] | 19.5 | 304.1 | ok |
| extractrs | 14.49 | 0.658 [0.644, 0.674] | 6.116 [5.881, 6.236] | 14.5 | 275.8 | ok |
| geohalo-ram (P) | 11.18 | 0.511 [0.498, 0.536] | 4.746 [4.574, 4.900] | 11.2 | 303.1 | ok |
| extractrs-ram (P) | 11.67 | 0.529 [0.517, 0.539] | 4.932 [4.652, 4.986] | 11.7 | 276.4 | ok |
| geohalo-npz (P) | 13.03 | 0.582 [0.557, 0.630] | 5.393 [5.061, 5.586] | 13.0 | 293.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 218.71 | 8.50 | skarve | 12 | 12 | 39.26 |
| skarve-skv | 218.71 | 8.50 | terrio | 24 | none | -95.08 |
| geohalo-ram | 23.36 | 0.00 | skarve | 3 | 3 | 115.36 |
| geohalo-ram | 23.36 | 0.00 | terrio | 39 | none | -18.98 |
| geohalo-ram | 23.36 | 0.00 | geohalo | 3 | 4 | 78.80 |
| extractrs-ram | 14.79 | 0.00 | skarve | 2 | 2 | 121.96 |
| extractrs-ram | 14.79 | 0.00 | terrio | 129 | none | -12.38 |
| extractrs-ram | 14.79 | 0.00 | extractrs | 6 | 5 | 23.50 |
| geohalo-npz | 23.49 | 0.04 | skarve | 3 | 3 | 95.62 |
| geohalo-npz | 23.49 | 0.04 | terrio | no finite | none | -38.72 |
| geohalo-npz | 23.49 | 0.04 | geohalo | 4 | 4 | 59.06 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.90 | — | 9.717 [9.241, 10.119] | 21.8 | 62.8 | ok |
| skarve-skv (P) | 2.25 | 0.103 [0.099, 0.108] | — | 2.2 | 51.1 | ok |
| exact-feature | 13.56 | 0.621 [0.606, 0.634] | 6.076 [5.618, 6.393] | 13.5 | 97.6 | ok |
| exact-raster | 47.57 | 2.215 [2.101, 2.561] | 21.386 [19.779, 25.654] | 47.5 | 134.1 | ok |
| gdal-feature | 13.94 | 0.628 [0.620, 0.656] | 6.167 [5.865, 6.470] | 13.9 | 97.6 | ok |
| gdal-raster | 84.02 | 3.780 [3.674, 3.851] | 37.179 [34.301, 37.887] | 83.9 | 170.3 | ok |
| terrio | 11.05 | 0.505 [0.491, 0.523] | 4.905 [4.761, 5.063] | 11.0 | 80.2 | ok |
| geohalo | 19.28 | 0.877 [0.844, 0.897] | 8.567 [7.797, 8.909] | 19.2 | 303.6 | ok |
| extractrs | 14.99 | 0.669 [0.659, 0.695] | 6.576 [6.139, 6.755] | 14.9 | 276.1 | ok |
| geohalo-ram (P) | 11.86 | 0.527 [0.513, 0.561] | 5.333 [4.859, 5.449] | 11.8 | 303.8 | ok |
| extractrs-ram (P) | 11.50 | 0.526 [0.499, 0.545] | 5.134 [4.698, 5.450] | 11.5 | 276.3 | ok |
| geohalo-npz (P) | 13.12 | 0.592 [0.576, 0.637] | 5.809 [5.576, 6.097] | 13.1 | 293.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.62 | 8.50 | skarve | 18 | none | -92.12 |
| skarve-skv | 350.62 | 8.50 | terrio | 40 | none | -233.25 |
| geohalo-ram | 22.62 | 0.00 | skarve | 3 | 3 | 111.54 |
| geohalo-ram | 22.62 | 0.00 | terrio | no finite | none | -29.59 |
| geohalo-ram | 22.62 | 0.00 | geohalo | 4 | 4 | 74.36 |
| extractrs-ram | 14.94 | 0.00 | skarve | 2 | 2 | 121.73 |
| extractrs-ram | 14.94 | 0.00 | terrio | no finite | none | -19.40 |
| extractrs-ram | 14.94 | 0.00 | extractrs | 5 | 5 | 27.91 |
| geohalo-npz | 24.41 | 0.04 | skarve | 3 | 3 | 91.09 |
| geohalo-npz | 24.41 | 0.04 | terrio | no finite | none | -50.04 |
| geohalo-npz | 24.41 | 0.04 | geohalo | 4 | 5 | 53.91 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.43 | — | 13.605 [13.387, 14.353] | 72.7 | 67.4 | ok |
| skarve-skv (P) | 5.34 | 0.074 [0.070, 0.075] | — | 5.6 | 51.1 | ok |
| exact-feature | 28.50 | 0.393 [0.384, 0.418] | 5.512 [5.179, 5.753] | 56.9 | 124.2 | ok |
| exact-raster | 29.87 | 0.412 [0.406, 0.425] | 5.657 [5.408, 5.908] | 75.4 | 151.9 | ok |
| gdal-feature | 27.66 | 0.386 [0.376, 0.399] | 5.290 [5.118, 5.559] | 55.5 | 135.0 | ok |
| gdal-raster | 61.18 | 0.852 [0.821, 0.883] | 11.755 [11.146, 12.272] | 162.3 | 180.1 | ok |
| terrio | 27.64 | 0.382 [0.366, 0.395] | 5.265 [5.192, 5.383] | 38.3 | 109.8 | ok |
| geohalo | 71.27 | 0.988 [0.972, 1.008] | 13.403 [13.259, 14.073] | 97.5 | 374.8 | ok |
| extractrs | 46.07 | 0.639 [0.616, 0.662] | 8.786 [8.560, 9.126] | 74.0 | 326.3 | ok |
| geohalo-ram (P) | 20.76 | 0.287 [0.272, 0.296] | 3.899 [3.823, 4.017] | 47.2 | 369.1 | ok |
| extractrs-ram (P) | 23.62 | 0.325 [0.320, 0.336] | 4.518 [4.346, 4.648] | 50.9 | 313.2 | ok |
| geohalo-npz (P) | 28.60 | 0.391 [0.379, 0.403] | 5.429 [5.219, 5.559] | 55.4 | 329.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 218.71 | 8.50 | skarve | 4 | 4 | 656.34 |
| skarve-skv | 218.71 | 8.50 | terrio | 10 | 10 | 76.74 |
| geohalo-ram | 74.00 | 0.00 | skarve | 2 | 2 | 601.37 |
| geohalo-ram | 74.00 | 0.00 | terrio | 11 | 10 | 21.77 |
| geohalo-ram | 74.00 | 0.00 | geohalo | 2 | 2 | 591.86 |
| extractrs-ram | 33.61 | 0.00 | skarve | 1 | 1 | 590.29 |
| extractrs-ram | 33.61 | 0.00 | terrio | 9 | 10 | 10.69 |
| extractrs-ram | 33.61 | 0.00 | extractrs | 2 | 2 | 252.46 |
| geohalo-npz | 87.37 | 3.89 | skarve | 2 | 2 | 486.64 |
| geohalo-npz | 87.37 | 3.89 | terrio | no finite | none | -92.96 |
| geohalo-npz | 87.37 | 3.89 | geohalo | 3 | 2 | 477.13 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 70.03 | — | 14.392 [13.163, 14.842] | 70.0 | 67.6 | ok |
| skarve-skv (P) | 4.95 | 0.069 [0.067, 0.076] | — | 4.9 | 51.5 | ok |
| exact-feature | 47.64 | 0.683 [0.661, 0.698] | 9.609 [9.120, 9.945] | 47.6 | 109.8 | ok |
| exact-raster | 63.43 | 0.901 [0.877, 0.930] | 12.890 [11.199, 13.156] | 63.4 | 139.9 | ok |
| gdal-feature | 47.74 | 0.680 [0.676, 0.691] | 9.752 [8.961, 9.873] | 47.7 | 114.8 | ok |
| gdal-raster | 89.39 | 1.274 [1.245, 1.327] | 18.098 [17.213, 18.678] | 89.3 | 172.1 | ok |
| terrio | 37.52 | 0.536 [0.515, 0.570] | 7.567 [7.144, 8.127] | 37.5 | 98.0 | ok |
| geohalo | 85.65 | 1.224 [1.208, 1.251] | 17.475 [16.515, 17.915] | 85.6 | 347.0 | ok |
| extractrs | 52.36 | 0.746 [0.731, 0.764] | 10.603 [9.866, 11.046] | 52.2 | 296.0 | ok |
| geohalo-ram (P) | 36.20 | 0.520 [0.503, 0.535] | 7.263 [6.946, 7.395] | 36.1 | 335.9 | ok |
| extractrs-ram (P) | 43.63 | 0.626 [0.620, 0.638] | 8.762 [8.383, 9.202] | 43.6 | 295.4 | ok |
| geohalo-npz (P) | 47.72 | 0.686 [0.657, 0.697] | 9.654 [9.190, 9.973] | 47.6 | 317.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 350.62 | 8.50 | skarve | 6 | 6 | 490.47 |
| skarve-skv | 350.62 | 8.50 | terrio | 11 | 11 | 75.49 |
| geohalo-ram | 73.30 | 0.00 | skarve | 3 | 3 | 363.43 |
| geohalo-ram | 73.30 | 0.00 | terrio | 56 | none | -51.55 |
| geohalo-ram | 73.30 | 0.00 | geohalo | 2 | 2 | 573.38 |
| extractrs-ram | 32.36 | 0.00 | skarve | 2 | 2 | 306.56 |
| extractrs-ram | 32.36 | 0.00 | terrio | no finite | none | -108.42 |
| extractrs-ram | 32.36 | 0.00 | extractrs | 4 | 4 | 81.82 |
| geohalo-npz | 86.56 | 3.89 | skarve | 4 | 4 | 201.00 |
| geohalo-npz | 86.56 | 3.89 | terrio | no finite | none | -213.98 |
| geohalo-npz | 86.56 | 3.89 | geohalo | 3 | 3 | 410.95 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 31.10 | — | 1.466 [1.447, 1.543] | 102.4 | 90.4 | ok |
| skarve-skv (P) | 20.67 | 0.682 [0.648, 0.691] | — | 62.3 | 63.9 | ok |
| exact-feature | 261.96 | 8.760 [8.119, 9.159] | 12.944 [12.513, 13.271] | 264.9 | 139.3 | ok |
| exact-raster | 166.22 | 5.588 [5.136, 5.693] | 8.196 [7.951, 8.448] | 192.6 | 147.6 | ok |
| gdal-feature | 97.49 | 3.076 [2.722, 3.276] | 4.634 [3.903, 4.877] | 93.0 | 126.7 | ok |
| gdal-raster | 69.93 | 2.276 [2.180, 2.399] | 3.337 [3.265, 3.513] | 144.0 | 167.7 | ok |
| terrio | 58.19 | 1.846 [1.799, 1.990] | 2.816 [2.658, 2.971] | 161.7 | 172.0 | ok |
| geohalo | 444.74 | 14.828 [13.774, 15.222] | 21.680 [21.199, 21.996] | 476.7 | 637.9 | ok |
| extractrs | 81.80 | 2.703 [2.522, 2.777] | 3.963 [3.888, 4.112] | 127.9 | 418.7 | ok |
| geohalo-ram (P) | 44.14 | 1.441 [1.359, 1.523] | 2.159 [2.068, 2.213] | 78.1 | 599.1 | ok |
| extractrs-ram (P) | 56.70 | 1.890 [1.756, 1.948] | 2.787 [2.646, 2.917] | 101.6 | 419.6 | ok |
| geohalo-npz (P) | 78.39 | 2.664 [2.472, 3.034] | 3.870 [3.765, 4.545] | 119.5 | 472.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 69.67 | 2.21 | skarve | 7 | 8 | 61.07 |
| skarve-skv | 69.67 | 2.21 | terrio | 2 | 2 | 412.90 |
| geohalo-ram | 461.97 | 0.00 | skarve | no finite | none | -638.28 |
| geohalo-ram | 461.97 | 0.00 | terrio | 33 | none | -286.45 |
| geohalo-ram | 461.97 | 0.00 | geohalo | 2 | 2 | 4,765.78 |
| extractrs-ram | 42.38 | 0.00 | skarve | no finite | none | -386.00 |
| extractrs-ram | 42.38 | 0.00 | terrio | 29 | none | -34.17 |
| extractrs-ram | 42.38 | 0.00 | extractrs | 2 | 2 | 280.29 |
| geohalo-npz | 546.16 | 36.52 | skarve | no finite | none | -1,244.74 |
| geohalo-npz | 546.16 | 36.52 | terrio | no finite | none | -892.91 |
| geohalo-npz | 546.16 | 36.52 | geohalo | 2 | 2 | 4,159.32 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.52 | — | 1.487 [1.448, 1.534] | 55.5 | 72.6 | ok |
| skarve-skv (P) | 37.22 | 0.673 [0.652, 0.691] | — | 37.1 | 57.0 | ok |
| exact-feature | 225.47 | 4.056 [4.025, 4.120] | 6.058 [5.907, 6.287] | 225.4 | 122.6 | ok |
| exact-raster | 186.67 | 3.327 [3.301, 3.384] | 4.985 [4.899, 5.058] | 186.6 | 146.2 | ok |
| gdal-feature | 45.88 | 0.826 [0.807, 0.856] | 1.238 [1.225, 1.258] | 45.8 | 119.3 | ok |
| gdal-raster | 97.47 | 1.752 [1.654, 1.806] | 2.623 [2.466, 2.661] | 97.4 | 187.2 | ok |
| terrio | 107.50 | 1.943 [1.873, 2.010] | 2.892 [2.833, 2.929] | 107.4 | 142.8 | ok |
| geohalo | 459.17 | 8.255 [8.067, 8.643] | 12.271 [12.125, 12.484] | 459.1 | 641.6 | ok |
| extractrs | 107.74 | 1.934 [1.876, 2.026] | 2.879 [2.827, 2.951] | 107.7 | 405.5 | ok |
| geohalo-ram (P) | 57.21 | 1.025 [1.008, 1.066] | 1.539 [1.511, 1.576] | 57.1 | 601.2 | ok |
| extractrs-ram (P) | 80.96 | 1.463 [1.414, 1.487] | 2.186 [2.118, 2.228] | 80.9 | 405.1 | ok |
| geohalo-npz (P) | 118.13 | 2.126 [2.080, 2.225] | 3.183 [3.106, 3.250] | 118.1 | 445.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 116.33 | 2.21 | skarve | 7 | 7 | 120.88 |
| skarve-skv | 116.33 | 2.21 | gdal-feature | 14 | 13 | 7.03 |
| geohalo-ram | 469.20 | 0.00 | skarve | no finite | none | -496.97 |
| geohalo-ram | 469.20 | 0.00 | gdal-feature | no finite | none | -610.82 |
| geohalo-ram | 469.20 | 0.00 | geohalo | 2 | 2 | 4,797.83 |
| extractrs-ram | 38.31 | 0.00 | skarve | no finite | none | -369.98 |
| extractrs-ram | 38.31 | 0.00 | gdal-feature | no finite | none | -483.83 |
| extractrs-ram | 38.31 | 0.00 | extractrs | 2 | 2 | 311.32 |
| geohalo-npz | 520.97 | 36.52 | skarve | no finite | none | -1,349.76 |
| geohalo-npz | 520.97 | 36.52 | gdal-feature | no finite | none | -1,463.61 |
| geohalo-npz | 520.97 | 36.52 | geohalo | 2 | 2 | 3,945.04 |

## Fixed zones and grids on other hosts · [gha-52058633079-160966226492](https://github.com/FlorentCf/skarve/actions/runs/52058633079/job/160966226492)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • AMD EPYC 9V74 80-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/178606701a069e9c8086080d9a382f548fd41f12)

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.95 | — | 1.006 [0.899, 1.016] | 52.5 | 60.4 | ok |
| skarve-skv (P) | 23.81 | 0.994 [0.985, 1.112] | — | 50.7 | 60.6 | ok |
| exact-feature | 54.97 | 2.287 [2.185, 2.319] | 2.309 [2.025, 2.335] | 55.0 | 95.4 | ok |
| exact-raster | 44.46 | 1.843 [1.770, 1.866] | 1.856 [1.627, 1.894] | 44.5 | 98.1 | ok |
| gdal-feature | 29.95 | 1.250 [1.179, 1.256] | 1.258 [1.100, 1.275] | 30.0 | 93.8 | ok |
| gdal-raster | 29.88 | 1.233 [1.201, 1.260] | 1.243 [1.095, 1.274] | 29.9 | 96.4 | ok |
| terrio | 36.37 | 1.483 [1.396, 1.536] | 1.532 [1.306, 1.559] | 129.1 | 90.0 | ok |
| geohalo | 64.16 | 2.670 [2.605, 2.715] | 2.706 [2.363, 2.730] | 64.2 | 311.1 | ok |
| extractrs | 26.56 | 1.099 [1.004, 1.127] | 1.120 [0.927, 1.138] | 26.6 | 304.0 | ok |
| geohalo-ram (P) | 1.66 | 0.067 [0.065, 0.072] | 0.067 [0.059, 0.075] | 1.7 | 309.9 | ok |
| extractrs-ram (P) | 1.96 | 0.079 [0.077, 0.084] | 0.079 [0.072, 0.084] | 2.0 | 277.3 | ok |
| geohalo-npz (P) | 4.53 | 0.190 [0.179, 0.195] | 0.191 [0.172, 0.194] | 4.5 | 290.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.59 | 0.12 | skarve | 48 | none | -9.34 |
| skarve-skv | 6.59 | 0.12 | extractrs | 3 | 10 | 11.71 |
| geohalo-ram | 97.77 | 0.00 | skarve | 5 | 5 | 201.18 |
| geohalo-ram | 97.77 | 0.00 | extractrs | 4 | 5 | 222.23 |
| geohalo-ram | 97.77 | 0.00 | geohalo | 2 | 2 | 718.97 |
| extractrs-ram | 37.59 | 0.00 | skarve | 2 | 2 | 257.82 |
| extractrs-ram | 37.59 | 0.00 | extractrs | 2 | 2 | 278.86 |
| geohalo-npz | 95.98 | 0.47 | skarve | 5 | 5 | 164.32 |
| geohalo-npz | 95.98 | 0.47 | extractrs | 5 | 5 | 185.37 |
| geohalo-npz | 95.98 | 0.47 | geohalo | 2 | 2 | 682.11 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 43.79 | — | 0.958 [0.943, 0.968] | 43.8 | 56.2 | ok |
| skarve-skv (P) | 45.80 | 1.044 [1.033, 1.060] | — | 45.8 | 56.5 | ok |
| exact-feature | 55.22 | 1.264 [1.252, 1.267] | 1.210 [1.189, 1.222] | 55.2 | 95.3 | ok |
| exact-raster | 44.84 | 1.022 [1.013, 1.037] | 0.979 [0.959, 0.987] | 44.8 | 98.2 | ok |
| gdal-feature | 30.24 | 0.690 [0.683, 0.696] | 0.658 [0.653, 0.667] | 30.2 | 93.6 | ok |
| gdal-raster | 29.95 | 0.685 [0.683, 0.689] | 0.655 [0.647, 0.663] | 29.9 | 96.3 | ok |
| terrio | 86.61 | 1.977 [1.961, 1.996] | 1.890 [1.853, 1.911] | 86.6 | 85.8 | ok |
| geohalo | 64.34 | 1.467 [1.459, 1.484] | 1.408 [1.380, 1.417] | 64.3 | 310.9 | ok |
| extractrs | 26.29 | 0.600 [0.573, 0.611] | 0.577 [0.543, 0.594] | 26.2 | 303.8 | ok |
| geohalo-ram (P) | 1.75 | 0.040 [0.038, 0.041] | 0.038 [0.036, 0.039] | 1.7 | 310.7 | ok |
| extractrs-ram (P) | 2.03 | 0.046 [0.043, 0.047] | 0.044 [0.041, 0.045] | 2.0 | 277.4 | ok |
| geohalo-npz (P) | 4.61 | 0.105 [0.103, 0.110] | 0.100 [0.099, 0.104] | 4.6 | 290.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.59 | 0.12 | skarve | no finite | none | -33.51 |
| skarve-skv | 6.59 | 0.12 | extractrs | no finite | none | -263.50 |
| geohalo-ram | 101.53 | 0.00 | skarve | 3 | 3 | 445.88 |
| geohalo-ram | 101.53 | 0.00 | extractrs | 5 | 5 | 215.89 |
| geohalo-ram | 101.53 | 0.00 | geohalo | 2 | 2 | 744.75 |
| extractrs-ram | 37.73 | 0.00 | skarve | 1 | 1 | 506.43 |
| extractrs-ram | 37.73 | 0.00 | extractrs | 2 | 2 | 276.44 |
| geohalo-npz | 94.60 | 0.47 | skarve | 3 | 3 | 414.34 |
| geohalo-npz | 94.60 | 0.47 | extractrs | 5 | 5 | 184.35 |
| geohalo-npz | 94.60 | 0.47 | geohalo | 2 | 2 | 713.21 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 77.41 | — | 6.446 [6.219, 6.472] | 77.8 | 68.8 | ok |
| skarve-skv (P) | 12.06 | 0.155 [0.155, 0.161] | — | 13.2 | 54.3 | ok |
| exact-feature | 48.28 | 0.621 [0.615, 0.636] | 3.988 [3.907, 4.079] | 48.3 | 117.1 | ok |
| exact-raster | 31.82 | 0.410 [0.407, 0.424] | 2.639 [2.571, 2.685] | 67.4 | 143.4 | ok |
| gdal-feature | 47.77 | 0.616 [0.615, 0.621] | 3.969 [3.906, 4.011] | 47.8 | 117.2 | ok |
| gdal-raster | 55.55 | 0.719 [0.708, 0.733] | 4.640 [4.479, 4.714] | 138.4 | 179.2 | ok |
| terrio | 40.61 | 0.525 [0.515, 0.555] | 3.353 [3.311, 3.538] | 64.2 | 114.6 | ok |
| geohalo | 41.39 | 0.534 [0.509, 0.545] | 3.397 [3.194, 3.478] | 62.7 | 345.8 | ok |
| extractrs | 33.77 | 0.435 [0.432, 0.440] | 2.794 [2.716, 2.864] | 56.4 | 310.8 | ok |
| geohalo-ram (P) | 15.36 | 0.198 [0.198, 0.208] | 1.281 [1.271, 1.293] | 36.9 | 342.3 | ok |
| extractrs-ram (P) | 18.97 | 0.246 [0.235, 0.256] | 1.568 [1.505, 1.656] | 41.3 | 311.7 | ok |
| geohalo-npz (P) | 20.81 | 0.269 [0.266, 0.278] | 1.729 [1.674, 1.766] | 42.8 | 326.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 226.64 | 8.50 | skarve | 4 | 4 | 622.80 |
| skarve-skv | 226.64 | 8.50 | exact-raster | 12 | 12 | 32.86 |
| geohalo-ram | 53.86 | 0.00 | skarve | 1 | 1 | 750.82 |
| geohalo-ram | 53.86 | 0.00 | exact-raster | 4 | 4 | 160.88 |
| geohalo-ram | 53.86 | 0.00 | geohalo | 3 | 2 | 276.28 |
| extractrs-ram | 28.14 | 0.00 | skarve | 1 | 1 | 731.50 |
| extractrs-ram | 28.14 | 0.00 | exact-raster | 3 | 3 | 141.56 |
| extractrs-ram | 28.14 | 0.00 | extractrs | 2 | 2 | 165.64 |
| geohalo-npz | 47.63 | 0.58 | skarve | 1 | 1 | 686.59 |
| geohalo-npz | 47.63 | 0.58 | exact-raster | 5 | 5 | 96.65 |
| geohalo-npz | 47.63 | 0.58 | geohalo | 3 | 3 | 212.05 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 76.75 | — | 6.198 [6.083, 6.307] | 76.7 | 69.3 | ok |
| skarve-skv (P) | 12.35 | 0.161 [0.159, 0.164] | — | 12.3 | 53.3 | ok |
| exact-feature | 43.14 | 0.562 [0.558, 0.568] | 3.491 [3.409, 3.603] | 43.1 | 106.8 | ok |
| exact-raster | 50.15 | 0.654 [0.647, 0.657] | 4.079 [3.991, 4.411] | 50.1 | 135.2 | ok |
| gdal-feature | 44.08 | 0.562 [0.552, 0.606] | 3.549 [3.415, 3.772] | 44.1 | 110.2 | ok |
| gdal-raster | 87.36 | 1.136 [1.113, 1.149] | 7.074 [6.851, 7.161] | 87.3 | 171.1 | ok |
| terrio | 55.48 | 0.723 [0.699, 0.736] | 4.477 [4.350, 4.562] | 55.4 | 96.6 | ok |
| geohalo | 54.10 | 0.706 [0.701, 0.767] | 4.391 [4.313, 4.744] | 54.0 | 328.7 | ok |
| extractrs | 52.06 | 0.675 [0.663, 0.688] | 4.199 [4.041, 4.274] | 51.8 | 300.8 | ok |
| geohalo-ram (P) | 35.87 | 0.467 [0.464, 0.478] | 2.892 [2.851, 2.946] | 35.8 | 328.4 | ok |
| extractrs-ram (P) | 36.85 | 0.480 [0.473, 0.484] | 2.973 [2.880, 3.015] | 36.8 | 297.6 | ok |
| geohalo-npz (P) | 37.65 | 0.491 [0.485, 0.493] | 3.024 [2.975, 3.083] | 37.6 | 315.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 381.36 | 8.50 | skarve | 6 | 6 | 471.44 |
| skarve-skv | 381.36 | 8.50 | exact-feature | 13 | 13 | 28.96 |
| geohalo-ram | 44.18 | 0.00 | skarve | 2 | 2 | 500.98 |
| geohalo-ram | 44.18 | 0.00 | exact-feature | 7 | 5 | 58.51 |
| geohalo-ram | 44.18 | 0.00 | geohalo | 3 | 2 | 206.86 |
| extractrs-ram | 28.09 | 0.00 | skarve | 1 | 1 | 508.30 |
| extractrs-ram | 28.09 | 0.00 | exact-feature | 5 | 3 | 65.82 |
| extractrs-ram | 28.09 | 0.00 | extractrs | 2 | 2 | 170.00 |
| geohalo-npz | 46.34 | 0.58 | skarve | 2 | 2 | 479.65 |
| geohalo-npz | 46.34 | 0.58 | exact-feature | 9 | 7 | 37.18 |
| geohalo-npz | 46.34 | 0.58 | geohalo | 3 | 3 | 185.53 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.30 | — | 2.490 [2.272, 2.553] | 182.5 | 94.8 | ok |
| skarve-skv (P) | 26.74 | 0.402 [0.392, 0.440] | — | 42.4 | 58.9 | ok |
| exact-feature | 107.52 | 1.623 [1.578, 1.782] | 4.056 [3.982, 4.112] | 107.8 | 127.5 | ok |
| exact-raster | 73.49 | 1.113 [1.081, 1.226] | 2.779 [2.719, 2.817] | 109.2 | 144.6 | ok |
| gdal-feature | 90.31 | 1.375 [1.327, 1.499] | 3.395 [3.363, 3.431] | 90.7 | 125.0 | ok |
| gdal-raster | 86.25 | 1.302 [1.267, 1.429] | 3.253 [3.203, 3.279] | 167.9 | 180.0 | ok |
| terrio | 38.51 | 0.594 [0.553, 0.646] | 1.432 [1.391, 1.527] | 97.1 | 128.4 | ok |
| geohalo | 145.46 | 2.190 [2.155, 2.262] | 5.315 [4.954, 5.569] | 181.3 | 474.7 | ok |
| extractrs | 72.71 | 1.129 [1.072, 1.201] | 2.761 [2.674, 2.835] | 113.8 | 390.9 | ok |
| geohalo-ram (P) | 30.69 | 0.487 [0.448, 0.508] | 1.157 [1.120, 1.202] | 71.5 | 433.7 | ok |
| extractrs-ram (P) | 35.39 | 0.566 [0.517, 0.587] | 1.318 [1.309, 1.368] | 75.4 | 386.4 | ok |
| geohalo-npz (P) | 37.63 | 0.585 [0.557, 0.621] | 1.431 [1.388, 1.454] | 80.0 | 424.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 226.64 | 8.50 | skarve | 6 | 6 | 266.78 |
| skarve-skv | 226.64 | 8.50 | terrio | 20 | none | -73.60 |
| geohalo-ram | 166.88 | 0.00 | skarve | 5 | 5 | 271.05 |
| geohalo-ram | 166.88 | 0.00 | terrio | 22 | none | -69.34 |
| geohalo-ram | 166.88 | 0.00 | geohalo | 2 | 2 | 1,263.45 |
| extractrs-ram | 54.18 | 0.00 | skarve | 2 | 2 | 321.59 |
| extractrs-ram | 54.18 | 0.00 | terrio | 18 | none | -18.80 |
| extractrs-ram | 54.18 | 0.00 | extractrs | 2 | 2 | 435.61 |
| geohalo-npz | 182.61 | 10.29 | skarve | 7 | 7 | 163.36 |
| geohalo-npz | 182.61 | 10.29 | terrio | 208 | none | -177.03 |
| geohalo-npz | 182.61 | 10.29 | geohalo | 2 | 2 | 1,155.76 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 99.12 | — | 2.726 [2.704, 2.733] | 99.1 | 77.4 | ok |
| skarve-skv (P) | 36.40 | 0.367 [0.366, 0.370] | — | 36.4 | 54.3 | ok |
| exact-feature | 109.13 | 1.101 [1.097, 1.106] | 2.990 [2.963, 3.010] | 109.1 | 120.2 | ok |
| exact-raster | 92.30 | 0.930 [0.923, 0.940] | 2.531 [2.522, 2.556] | 92.2 | 136.3 | ok |
| gdal-feature | 93.70 | 0.944 [0.939, 0.949] | 2.572 [2.562, 2.591] | 93.7 | 119.9 | ok |
| gdal-raster | 116.04 | 1.172 [1.165, 1.178] | 3.185 [3.170, 3.202] | 116.0 | 172.6 | ok |
| terrio | 65.82 | 0.665 [0.646, 0.687] | 1.798 [1.764, 1.857] | 65.7 | 135.4 | ok |
| geohalo | 150.80 | 1.523 [1.513, 1.534] | 4.153 [4.122, 4.166] | 150.8 | 437.3 | ok |
| extractrs | 96.06 | 0.970 [0.960, 0.974] | 2.633 [2.619, 2.654] | 96.0 | 384.1 | ok |
| geohalo-ram (P) | 58.51 | 0.590 [0.588, 0.595] | 1.606 [1.595, 1.626] | 58.4 | 416.7 | ok |
| extractrs-ram (P) | 57.31 | 0.578 [0.576, 0.584] | 1.577 [1.570, 1.594] | 57.3 | 375.9 | ok |
| geohalo-npz (P) | 63.29 | 0.639 [0.632, 0.643] | 1.737 [1.723, 1.752] | 63.2 | 402.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 381.36 | 8.50 | skarve | 7 | 7 | 435.08 |
| skarve-skv | 381.36 | 8.50 | terrio | 13 | none | -0.80 |
| geohalo-ram | 180.52 | 0.00 | skarve | 5 | 5 | 347.26 |
| geohalo-ram | 180.52 | 0.00 | terrio | 25 | none | -88.62 |
| geohalo-ram | 180.52 | 0.00 | geohalo | 2 | 2 | 1,038.98 |
| extractrs-ram | 54.15 | 0.00 | skarve | 2 | 2 | 485.22 |
| extractrs-ram | 54.15 | 0.00 | terrio | 7 | 7 | 49.34 |
| extractrs-ram | 54.15 | 0.00 | extractrs | 2 | 2 | 446.72 |
| geohalo-npz | 176.08 | 10.29 | skarve | 5 | 5 | 290.59 |
| geohalo-npz | 176.08 | 10.29 | terrio | 70 | none | -145.29 |
| geohalo-npz | 176.08 | 10.29 | geohalo | 3 | 2 | 982.31 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 119.23 | — | 5.632 [5.438, 5.834] | 426.5 | 119.3 | ok |
| skarve-skv (P) | 21.21 | 0.178 [0.171, 0.184] | — | 65.8 | 61.6 | ok |
| exact-feature | 291.67 | 2.475 [2.371, 2.491] | 13.714 [13.229, 14.532] | 293.4 | 131.9 | ok |
| exact-raster | 216.37 | 1.812 [1.764, 1.841] | 10.165 [9.925, 10.659] | 250.9 | 163.2 | ok |
| gdal-feature | 178.59 | 1.496 [1.456, 1.521] | 8.332 [8.134, 8.830] | 181.1 | 136.6 | ok |
| gdal-raster | 177.26 | 1.497 [1.473, 1.526] | 8.324 [8.124, 8.819] | 266.1 | 180.7 | ok |
| terrio | 45.73 | 0.383 [0.347, 0.408] | 2.131 [1.905, 2.305] | 120.0 | 151.8 | ok |
| geohalo | 355.45 | 2.993 [2.887, 3.022] | 16.582 [16.163, 17.471] | 418.7 | 475.2 | ok |
| extractrs | 153.86 | 1.299 [1.261, 1.304] | 7.241 [7.072, 7.509] | 226.6 | 390.6 | ok |
| geohalo-ram (P) | 40.51 | 0.340 [0.333, 0.345] | 1.904 [1.845, 1.971] | 107.6 | 455.5 | ok |
| extractrs-ram (P) | 49.80 | 0.420 [0.409, 0.428] | 2.351 [2.267, 2.470] | 125.3 | 390.2 | ok |
| geohalo-npz (P) | 56.42 | 0.479 [0.465, 0.481] | 2.742 [2.579, 2.827] | 131.1 | 427.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 226.64 | 8.50 | skarve | 3 | 3 | 1,049.82 |
| skarve-skv | 226.64 | 8.50 | terrio | 10 | 9 | 85.42 |
| geohalo-ram | 373.41 | 0.00 | skarve | 5 | 5 | 651.80 |
| geohalo-ram | 373.41 | 0.00 | terrio | 72 | none | -312.60 |
| geohalo-ram | 373.41 | 0.00 | geohalo | 2 | 2 | 3,712.91 |
| extractrs-ram | 119.26 | 0.00 | skarve | 2 | 2 | 780.91 |
| extractrs-ram | 119.26 | 0.00 | terrio | no finite | none | -183.49 |
| extractrs-ram | 119.26 | 0.00 | extractrs | 2 | 2 | 1,226.46 |
| geohalo-npz | 393.08 | 14.50 | skarve | 7 | 7 | 416.35 |
| geohalo-npz | 393.08 | 14.50 | terrio | no finite | none | -548.05 |
| geohalo-npz | 393.08 | 14.50 | geohalo | 2 | 2 | 3,477.46 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 105.96 | — | 2.126 [2.104, 2.140] | 106.0 | 81.2 | ok |
| skarve-skv (P) | 49.96 | 0.470 [0.467, 0.475] | — | 49.9 | 55.5 | ok |
| exact-feature | 285.84 | 2.697 [2.678, 2.712] | 5.743 [5.702, 5.807] | 285.8 | 122.6 | ok |
| exact-raster | 242.03 | 2.240 [2.197, 2.316] | 4.840 [4.682, 4.904] | 242.0 | 140.4 | ok |
| gdal-feature | 172.95 | 1.633 [1.622, 1.640] | 3.473 [3.448, 3.488] | 172.9 | 120.1 | ok |
| gdal-raster | 201.42 | 1.900 [1.881, 1.918] | 4.036 [4.009, 4.081] | 201.4 | 173.4 | ok |
| terrio | 82.66 | 0.778 [0.775, 0.818] | 1.665 [1.652, 1.728] | 82.6 | 140.2 | ok |
| geohalo | 361.43 | 3.395 [3.377, 3.468] | 7.296 [7.163, 7.334] | 361.4 | 457.8 | ok |
| extractrs | 175.81 | 1.656 [1.637, 1.669] | 3.521 [3.499, 3.547] | 175.8 | 382.4 | ok |
| geohalo-ram (P) | 55.55 | 0.522 [0.519, 0.527] | 1.112 [1.102, 1.122] | 55.5 | 439.2 | ok |
| extractrs-ram (P) | 71.17 | 0.671 [0.664, 0.673] | 1.424 [1.411, 1.439] | 71.2 | 382.0 | ok |
| geohalo-npz (P) | 72.82 | 0.688 [0.672, 0.749] | 1.459 [1.436, 1.589] | 72.8 | 411.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 381.36 | 8.50 | skarve | 7 | 7 | 352.29 |
| skarve-skv | 381.36 | 8.50 | terrio | 12 | 12 | 60.62 |
| geohalo-ram | 378.55 | 0.00 | skarve | 8 | 8 | 284.84 |
| geohalo-ram | 378.55 | 0.00 | terrio | 14 | none | -6.83 |
| geohalo-ram | 378.55 | 0.00 | geohalo | 2 | 2 | 3,606.01 |
| extractrs-ram | 118.54 | 0.00 | skarve | 4 | 4 | 343.46 |
| extractrs-ram | 118.54 | 0.00 | terrio | 11 | 9 | 51.78 |
| extractrs-ram | 118.54 | 0.00 | extractrs | 2 | 2 | 1,245.41 |
| geohalo-npz | 395.34 | 14.50 | skarve | 12 | 13 | 23.06 |
| geohalo-npz | 395.34 | 14.50 | terrio | 41 | none | -268.61 |
| geohalo-npz | 395.34 | 14.50 | geohalo | 2 | 2 | 3,344.22 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.70 | — | 10.480 [10.257, 11.018] | 22.0 | 56.7 | ok |
| skarve-skv (P) | 2.08 | 0.095 [0.091, 0.097] | — | 2.4 | 50.8 | ok |
| exact-feature | 11.28 | 0.519 [0.514, 0.526] | 5.435 [5.264, 5.545] | 11.3 | 97.9 | ok |
| exact-raster | 17.83 | 0.814 [0.806, 0.855] | 8.588 [8.479, 8.950] | 53.8 | 142.1 | ok |
| gdal-feature | 11.30 | 0.522 [0.513, 0.526] | 5.435 [5.321, 5.521] | 11.3 | 97.4 | ok |
| gdal-raster | 43.29 | 1.968 [1.929, 2.132] | 20.831 [19.960, 22.700] | 126.6 | 178.2 | ok |
| terrio | 9.92 | 0.453 [0.426, 0.460] | 4.627 [4.481, 4.872] | 11.9 | 80.3 | ok |
| geohalo | 16.61 | 0.759 [0.751, 0.771] | 7.936 [7.815, 8.147] | 16.6 | 303.2 | ok |
| extractrs | 11.63 | 0.536 [0.532, 0.544] | 5.655 [5.521, 5.809] | 11.6 | 276.2 | ok |
| geohalo-ram (P) | 8.81 | 0.402 [0.398, 0.410] | 4.261 [4.091, 4.357] | 8.8 | 303.5 | ok |
| extractrs-ram (P) | 8.75 | 0.404 [0.398, 0.406] | 4.205 [4.156, 4.344] | 8.7 | 276.1 | ok |
| geohalo-npz (P) | 10.15 | 0.468 [0.459, 0.477] | 4.927 [4.814, 5.003] | 10.2 | 293.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 226.64 | 8.50 | skarve | 12 | 12 | 32.37 |
| skarve-skv | 226.64 | 8.50 | terrio | 29 | none | -124.97 |
| geohalo-ram | 21.92 | 0.00 | skarve | 2 | 2 | 148.31 |
| geohalo-ram | 21.92 | 0.00 | terrio | 20 | none | -9.03 |
| geohalo-ram | 21.92 | 0.00 | geohalo | 3 | 4 | 77.52 |
| extractrs-ram | 15.22 | 0.00 | skarve | 2 | 2 | 155.43 |
| extractrs-ram | 15.22 | 0.00 | terrio | 14 | none | -1.90 |
| extractrs-ram | 15.22 | 0.00 | extractrs | 6 | 6 | 23.27 |
| geohalo-npz | 24.26 | 0.04 | skarve | 3 | 3 | 127.29 |
| geohalo-npz | 24.26 | 0.04 | terrio | no finite | none | -30.05 |
| geohalo-npz | 24.26 | 0.04 | geohalo | 4 | 5 | 56.49 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.67 | — | 10.155 [9.638, 10.832] | 21.6 | 63.1 | ok |
| skarve-skv (P) | 2.12 | 0.098 [0.092, 0.104] | — | 2.1 | 51.3 | ok |
| exact-feature | 11.36 | 0.525 [0.512, 0.531] | 5.389 [5.056, 5.543] | 11.4 | 97.9 | ok |
| exact-raster | 36.46 | 1.682 [1.658, 2.265] | 17.521 [16.157, 23.068] | 36.4 | 134.1 | ok |
| gdal-feature | 11.38 | 0.525 [0.517, 0.534] | 5.460 [5.045, 5.685] | 11.4 | 97.5 | ok |
| gdal-raster | 76.41 | 3.516 [3.400, 3.541] | 35.794 [33.991, 37.108] | 76.4 | 170.2 | ok |
| terrio | 8.70 | 0.403 [0.399, 0.431] | 4.219 [3.982, 4.389] | 8.7 | 80.2 | ok |
| geohalo | 16.64 | 0.765 [0.753, 0.776] | 7.868 [7.376, 8.113] | 16.6 | 303.6 | ok |
| extractrs | 11.80 | 0.545 [0.538, 0.549] | 5.669 [5.292, 5.867] | 11.8 | 275.9 | ok |
| geohalo-ram (P) | 8.85 | 0.408 [0.403, 0.413] | 4.251 [3.933, 4.421] | 8.8 | 303.7 | ok |
| extractrs-ram (P) | 8.79 | 0.409 [0.400, 0.414] | 4.154 [3.987, 4.544] | 8.7 | 276.4 | ok |
| geohalo-npz (P) | 10.30 | 0.473 [0.467, 0.479] | 4.858 [4.603, 5.171] | 10.3 | 293.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 381.36 | 8.50 | skarve | 20 | none | -122.81 |
| skarve-skv | 381.36 | 8.50 | terrio | 58 | none | -290.45 |
| geohalo-ram | 22.21 | 0.00 | skarve | 2 | 2 | 146.95 |
| geohalo-ram | 22.21 | 0.00 | terrio | no finite | none | -20.69 |
| geohalo-ram | 22.21 | 0.00 | geohalo | 3 | 4 | 76.59 |
| extractrs-ram | 15.39 | 0.00 | skarve | 2 | 2 | 154.01 |
| extractrs-ram | 15.39 | 0.00 | terrio | no finite | none | -13.63 |
| extractrs-ram | 15.39 | 0.00 | extractrs | 6 | 6 | 23.04 |
| geohalo-npz | 23.63 | 0.04 | skarve | 3 | 3 | 126.75 |
| geohalo-npz | 23.63 | 0.04 | terrio | no finite | none | -40.89 |
| geohalo-npz | 23.63 | 0.04 | geohalo | 4 | 5 | 56.39 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.95 | — | 14.020 [13.964, 14.252] | 73.3 | 67.4 | ok |
| skarve-skv (P) | 5.20 | 0.071 [0.070, 0.072] | — | 5.6 | 50.8 | ok |
| exact-feature | 22.98 | 0.316 [0.313, 0.323] | 4.435 [4.376, 4.586] | 45.4 | 124.2 | ok |
| exact-raster | 23.96 | 0.329 [0.322, 0.341] | 4.620 [4.546, 4.763] | 60.0 | 151.7 | ok |
| gdal-feature | 22.76 | 0.310 [0.304, 0.320] | 4.346 [4.257, 4.447] | 45.0 | 133.3 | ok |
| gdal-raster | 51.64 | 0.706 [0.688, 0.717] | 9.936 [9.571, 10.291] | 139.6 | 180.6 | ok |
| terrio | 22.82 | 0.312 [0.307, 0.359] | 4.399 [4.336, 5.033] | 32.1 | 109.8 | ok |
| geohalo | 59.20 | 0.812 [0.808, 0.817] | 11.395 [11.300, 11.526] | 80.5 | 387.1 | ok |
| extractrs | 39.21 | 0.535 [0.481, 0.539] | 7.529 [6.716, 7.602] | 61.1 | 325.0 | ok |
| geohalo-ram (P) | 15.65 | 0.212 [0.210, 0.221] | 3.036 [2.947, 3.080] | 36.8 | 368.8 | ok |
| extractrs-ram (P) | 19.54 | 0.267 [0.262, 0.286] | 3.716 [3.662, 4.054] | 41.4 | 312.1 | ok |
| geohalo-npz (P) | 23.63 | 0.323 [0.317, 0.336] | 4.544 [4.472, 4.621] | 44.7 | 337.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 226.64 | 8.50 | skarve | 4 | 4 | 656.00 |
| skarve-skv | 226.64 | 8.50 | gdal-feature | 13 | 13 | 6.04 |
| geohalo-ram | 69.84 | 0.00 | skarve | 2 | 2 | 676.28 |
| geohalo-ram | 69.84 | 0.00 | gdal-feature | 10 | 10 | 26.33 |
| geohalo-ram | 69.84 | 0.00 | geohalo | 2 | 2 | 497.79 |
| extractrs-ram | 32.57 | 0.00 | skarve | 1 | 1 | 644.07 |
| extractrs-ram | 32.57 | 0.00 | gdal-feature | 11 | none | -5.89 |
| extractrs-ram | 32.57 | 0.00 | extractrs | 2 | 3 | 187.22 |
| geohalo-npz | 77.34 | 3.89 | skarve | 2 | 2 | 563.51 |
| geohalo-npz | 77.34 | 3.89 | gdal-feature | no finite | none | -86.45 |
| geohalo-npz | 77.34 | 3.89 | geohalo | 3 | 3 | 385.02 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.74 | — | 14.092 [13.649, 14.188] | 71.7 | 67.6 | ok |
| skarve-skv (P) | 5.09 | 0.071 [0.070, 0.073] | — | 5.1 | 51.4 | ok |
| exact-feature | 40.19 | 0.561 [0.552, 0.566] | 7.888 [7.720, 7.997] | 40.2 | 109.5 | ok |
| exact-raster | 53.04 | 0.739 [0.705, 0.746] | 10.397 [8.769, 10.540] | 53.0 | 139.9 | ok |
| gdal-feature | 40.03 | 0.555 [0.553, 0.563] | 7.818 [7.712, 7.956] | 40.0 | 114.6 | ok |
| gdal-raster | 80.39 | 1.119 [1.112, 1.127] | 15.737 [15.488, 15.957] | 80.4 | 172.2 | ok |
| terrio | 32.81 | 0.458 [0.442, 0.466] | 6.482 [6.255, 6.576] | 32.8 | 97.8 | ok |
| geohalo | 70.90 | 0.986 [0.981, 0.992] | 13.878 [13.460, 14.069] | 70.9 | 346.9 | ok |
| extractrs | 38.04 | 0.529 [0.525, 0.544] | 7.482 [7.371, 7.613] | 37.8 | 296.6 | ok |
| geohalo-ram (P) | 26.96 | 0.375 [0.373, 0.377] | 5.260 [5.131, 5.339] | 26.9 | 336.0 | ok |
| extractrs-ram (P) | 37.03 | 0.516 [0.512, 0.518] | 7.231 [7.081, 7.299] | 37.0 | 295.5 | ok |
| geohalo-npz (P) | 39.37 | 0.547 [0.544, 0.551] | 7.722 [7.581, 7.798] | 39.3 | 317.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 381.36 | 8.50 | skarve | 6 | 6 | 485.11 |
| skarve-skv | 381.36 | 8.50 | terrio | 14 | none | -22.80 |
| geohalo-ram | 69.83 | 0.00 | skarve | 2 | 2 | 513.06 |
| geohalo-ram | 69.83 | 0.00 | terrio | 12 | 13 | 5.15 |
| geohalo-ram | 69.83 | 0.00 | geohalo | 2 | 2 | 500.53 |
| extractrs-ram | 32.18 | 0.00 | skarve | 1 | 1 | 420.09 |
| extractrs-ram | 32.18 | 0.00 | terrio | no finite | none | -87.83 |
| extractrs-ram | 32.18 | 0.00 | extractrs | 32 | none | -15.21 |
| geohalo-npz | 75.57 | 3.89 | skarve | 3 | 3 | 345.46 |
| geohalo-npz | 75.57 | 3.89 | terrio | no finite | none | -162.46 |
| geohalo-npz | 75.57 | 3.89 | geohalo | 3 | 3 | 332.93 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.23 | — | 1.492 [1.474, 1.550] | 100.3 | 89.7 | ok |
| skarve-skv (P) | 19.91 | 0.670 [0.645, 0.678] | — | 63.5 | 64.4 | ok |
| exact-feature | 262.24 | 8.728 [8.539, 8.878] | 13.172 [13.067, 13.250] | 267.7 | 137.1 | ok |
| exact-raster | 177.92 | 5.866 [5.840, 6.069] | 8.940 [8.831, 9.081] | 201.3 | 147.6 | ok |
| gdal-feature | 75.06 | 2.506 [2.447, 2.658] | 3.810 [3.714, 3.932] | 83.7 | 126.5 | ok |
| gdal-raster | 66.71 | 2.220 [2.147, 2.319] | 3.369 [3.316, 3.411] | 138.1 | 167.9 | ok |
| terrio | 51.71 | 1.733 [1.685, 1.769] | 2.600 [2.514, 2.632] | 159.3 | 165.9 | ok |
| geohalo | 420.48 | 13.945 [13.714, 14.674] | 21.049 [20.860, 21.590] | 447.7 | 642.1 | ok |
| extractrs | 67.24 | 2.251 [2.184, 2.353] | 3.411 [3.328, 3.444] | 107.7 | 417.4 | ok |
| geohalo-ram (P) | 27.01 | 0.908 [0.878, 0.965] | 1.366 [1.328, 1.463] | 53.9 | 600.7 | ok |
| extractrs-ram (P) | 42.98 | 1.441 [1.395, 1.482] | 2.155 [2.131, 2.199] | 83.9 | 417.9 | ok |
| geohalo-npz (P) | 74.48 | 2.452 [1.918, 2.611] | 3.763 [2.889, 3.860] | 112.0 | 470.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 99.45 | 2.21 | skarve | 10 | 10 | 30.22 |
| skarve-skv | 99.45 | 2.21 | terrio | 4 | 4 | 312.24 |
| geohalo-ram | 510.21 | 0.00 | skarve | 159 | none | -481.32 |
| geohalo-ram | 510.21 | 0.00 | terrio | 21 | none | -199.30 |
| geohalo-ram | 510.21 | 0.00 | geohalo | 2 | 2 | 4,614.63 |
| extractrs-ram | 44.28 | 0.00 | skarve | no finite | none | -215.71 |
| extractrs-ram | 44.28 | 0.00 | terrio | 6 | 6 | 66.30 |
| extractrs-ram | 44.28 | 0.00 | extractrs | 2 | 2 | 281.75 |
| geohalo-npz | 544.50 | 36.52 | skarve | no finite | none | -1,038.35 |
| geohalo-npz | 544.50 | 36.52 | terrio | no finite | none | -756.33 |
| geohalo-npz | 544.50 | 36.52 | geohalo | 2 | 2 | 4,057.60 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.95 | — | 1.401 [1.386, 1.421] | 57.9 | 73.8 | ok |
| skarve-skv (P) | 41.33 | 0.714 [0.704, 0.721] | — | 41.3 | 58.0 | ok |
| exact-feature | 232.22 | 4.000 [3.938, 4.048] | 5.639 [5.491, 5.679] | 232.2 | 122.6 | ok |
| exact-raster | 194.39 | 3.350 [3.321, 3.386] | 4.719 [4.654, 4.774] | 194.3 | 147.2 | ok |
| gdal-feature | 47.77 | 0.826 [0.807, 0.838] | 1.159 [1.132, 1.183] | 47.7 | 119.3 | ok |
| gdal-raster | 101.31 | 1.742 [1.675, 1.762] | 2.443 [2.322, 2.486] | 101.3 | 186.8 | ok |
| terrio | 107.32 | 1.840 [1.816, 1.877] | 2.596 [2.555, 2.634] | 107.3 | 142.6 | ok |
| geohalo | 426.76 | 7.352 [7.237, 7.453] | 10.317 [10.144, 10.506] | 426.7 | 641.9 | ok |
| extractrs | 103.35 | 1.784 [1.757, 1.797] | 2.493 [2.474, 2.523] | 103.3 | 405.5 | ok |
| geohalo-ram (P) | 41.07 | 0.707 [0.700, 0.716] | 0.990 [0.983, 0.998] | 41.1 | 600.1 | ok |
| extractrs-ram (P) | 71.71 | 1.229 [1.211, 1.239] | 1.720 [1.711, 1.738] | 71.6 | 405.2 | ok |
| geohalo-npz (P) | 104.89 | 1.799 [1.775, 1.812] | 2.526 [2.511, 2.553] | 104.8 | 448.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 128.46 | 2.21 | skarve | 8 | 8 | 88.46 |
| skarve-skv | 128.46 | 2.21 | gdal-feature | 20 | none | -34.76 |
| geohalo-ram | 513.02 | 0.00 | skarve | 31 | none | -291.59 |
| geohalo-ram | 513.02 | 0.00 | gdal-feature | 77 | none | -414.81 |
| geohalo-ram | 513.02 | 0.00 | geohalo | 2 | 2 | 4,539.57 |
| extractrs-ram | 44.26 | 0.00 | skarve | no finite | none | -218.90 |
| extractrs-ram | 44.26 | 0.00 | gdal-feature | no finite | none | -342.12 |
| extractrs-ram | 44.26 | 0.00 | extractrs | 2 | 2 | 407.56 |
| geohalo-npz | 536.74 | 36.52 | skarve | no finite | none | -1,139.02 |
| geohalo-npz | 536.74 | 36.52 | gdal-feature | no finite | none | -1,262.24 |
| geohalo-npz | 536.74 | 36.52 | geohalo | 2 | 2 | 3,692.14 |

## Three additional national WorldPop grids · [gha-52066906803-160992530599](https://github.com/FlorentCf/skarve/actions/runs/52066906803/job/160992530599)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/0b5f05a1f466abc247bf1728afb5da53fcc00ba6)

### cri_three · San José · 3 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 96.96 | — | 21.986 [21.287, 22.361] | 97.3 | 76.6 | ok |
| skarve-skv (P) | 4.41 | 0.045 [0.045, 0.047] | — | 4.7 | 50.9 | ok |
| exact-feature | 28.19 | 0.291 [0.288, 0.301] | 6.395 [6.269, 6.777] | 50.7 | 141.1 | ok |
| exact-raster | 69.32 | 0.709 [0.691, 0.746] | 15.602 [15.083, 16.758] | 242.9 | 422.2 | ok |
| gdal-feature | 28.55 | 0.296 [0.290, 0.310] | 6.464 [6.320, 6.940] | 50.8 | 136.3 | ok |
| gdal-raster | 75.94 | 0.783 [0.757, 0.800] | 16.975 [16.776, 17.746] | 199.3 | 312.6 | ok |
| terrio | 45.21 | 0.467 [0.458, 0.478] | 10.181 [9.953, 10.726] | 46.2 | 127.2 | ok |
| cogzilla | 28.68 | 0.296 [0.281, 0.348] | 6.501 [6.201, 7.868] | 50.6 | 365.5 | ok |
| prefix-direct | 28.48 | 0.291 [0.288, 0.303] | 6.420 [6.274, 6.653] | 50.0 | 297.7 | ok |
| prefix-map (P) | 3.62 | 0.038 [0.035, 0.038] | 0.810 [0.778, 0.840] | 3.6 | 247.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 651.80 | 21.15 | skarve | 8 | 8 | 552.59 |
| skarve-skv | 651.80 | 21.15 | exact-feature | 28 | none | -335.46 |
| prefix-map | 701.42 | 285.43 | skarve | 8 | 8 | 513.95 |
| prefix-map | 701.42 | 285.43 | exact-feature | 29 | none | -374.09 |
| prefix-map | 701.42 | 285.43 | prefix-direct | 29 | none | -371.71 |

### cri_three · San José · 3 km radius · 1 CPU

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 96.42 | — | 22.705 [22.134, 23.296] | 96.4 | 76.9 | ok |
| skarve-skv (P) | 4.25 | 0.044 [0.043, 0.045] | — | 4.2 | 51.5 | ok |
| exact-feature | 56.98 | 0.593 [0.587, 0.596] | 13.468 [12.990, 13.744] | 56.9 | 118.9 | ok |
| exact-raster | 206.95 | 2.145 [2.130, 2.179] | 48.848 [47.548, 50.383] | 206.9 | 336.6 | ok |
| gdal-feature | 56.85 | 0.594 [0.586, 0.603] | 13.560 [12.981, 13.707] | 56.8 | 118.1 | ok |
| gdal-raster | 174.40 | 1.809 [1.794, 1.821] | 40.713 [40.349, 42.413] | 174.3 | 285.6 | ok |
| terrio | 44.74 | 0.464 [0.454, 0.470] | 10.550 [10.092, 10.910] | 44.7 | 127.0 | ok |
| cogzilla | 47.61 | 0.492 [0.487, 0.514] | 11.407 [10.981, 12.237] | 47.5 | 315.3 | ok |
| prefix-direct | 57.40 | 0.592 [0.587, 0.599] | 13.568 [13.131, 13.745] | 57.3 | 285.7 | ok |
| prefix-map (P) | 3.69 | 0.038 [0.038, 0.040] | 0.892 [0.853, 0.917] | 3.7 | 247.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,041.97 | 21.15 | skarve | 12 | 12 | 155.25 |
| skarve-skv | 1,041.97 | 21.15 | terrio | 26 | none | -513.35 |
| prefix-map | 691.81 | 285.43 | skarve | 8 | 8 | 511.62 |
| prefix-map | 691.81 | 285.43 | terrio | 17 | none | -156.98 |
| prefix-map | 691.81 | 285.43 | prefix-direct | 13 | 13 | 2.80 |

### cri_thirty · San José · 30 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 97.91 | — | 10.721 [10.650, 10.859] | 98.1 | 76.6 | ok |
| skarve-skv (P) | 9.12 | 0.093 [0.092, 0.094] | — | 9.4 | 51.0 | ok |
| exact-feature | 35.95 | 0.367 [0.364, 0.372] | 3.959 [3.873, 4.041] | 58.6 | 131.1 | ok |
| exact-raster | 74.73 | 0.765 [0.747, 0.799] | 8.205 [7.996, 8.691] | 244.0 | 441.8 | ok |
| gdal-feature | 35.87 | 0.366 [0.361, 0.377] | 3.942 [3.851, 4.091] | 58.7 | 145.1 | ok |
| gdal-raster | 83.61 | 0.854 [0.845, 0.869] | 9.160 [9.064, 9.429] | 208.8 | 319.2 | ok |
| terrio | 49.32 | 0.504 [0.498, 0.509] | 5.409 [5.354, 5.492] | 51.1 | 132.5 | ok |
| cogzilla | 68.89 | 0.712 [0.697, 0.748] | 7.618 [7.484, 8.029] | 93.3 | 389.0 | ok |
| prefix-direct | 31.77 | 0.325 [0.322, 0.339] | 3.504 [3.417, 3.633] | 53.6 | 314.9 | ok |
| prefix-map (P) | 3.83 | 0.039 [0.038, 0.040] | 0.415 [0.405, 0.426] | 3.8 | 271.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 651.80 | 21.15 | skarve | 8 | 8 | 500.81 |
| skarve-skv | 651.80 | 21.15 | prefix-direct | 29 | none | -345.62 |
| prefix-map | 701.42 | 285.43 | skarve | 8 | 8 | 520.41 |
| prefix-map | 701.42 | 285.43 | prefix-direct | 26 | none | -326.02 |

### cri_thirty · San José · 30 km radius · 1 CPU

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 96.97 | — | 10.909 [10.713, 11.071] | 96.9 | 77.0 | ok |
| skarve-skv (P) | 8.89 | 0.092 [0.090, 0.093] | — | 8.8 | 51.7 | ok |
| exact-feature | 65.36 | 0.679 [0.664, 0.688] | 7.432 [7.205, 7.565] | 65.3 | 125.4 | ok |
| exact-raster | 215.08 | 2.221 [2.200, 2.258] | 24.318 [23.728, 24.731] | 215.0 | 346.9 | ok |
| gdal-feature | 65.65 | 0.678 [0.669, 0.691] | 7.455 [7.213, 7.551] | 65.7 | 128.5 | ok |
| gdal-raster | 172.83 | 1.773 [1.765, 1.820] | 19.605 [19.104, 19.818] | 172.8 | 295.5 | ok |
| terrio | 49.40 | 0.507 [0.504, 0.521] | 5.603 [5.513, 5.700] | 49.3 | 133.1 | ok |
| cogzilla | 87.88 | 0.915 [0.895, 0.931] | 9.910 [9.699, 10.227] | 87.8 | 341.9 | ok |
| prefix-direct | 63.60 | 0.663 [0.653, 0.668] | 7.213 [7.046, 7.323] | 63.6 | 297.4 | ok |
| prefix-map (P) | 3.84 | 0.040 [0.038, 0.041] | 0.434 [0.409, 0.446] | 3.8 | 271.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,041.97 | 21.15 | skarve | 12 | 12 | 99.44 |
| skarve-skv | 1,041.97 | 21.15 | terrio | 26 | none | -510.86 |
| prefix-map | 691.81 | 285.43 | skarve | 8 | 8 | 515.94 |
| prefix-map | 691.81 | 285.43 | terrio | 16 | none | -94.35 |
| prefix-map | 691.81 | 285.43 | prefix-direct | 12 | 12 | 87.54 |

### cri_stores · San José · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.55 | — | 5.381 [5.245, 5.547] | 108.5 | 125.5 | ok |
| skarve-skv (P) | 10.78 | 0.186 [0.180, 0.191] | — | 23.1 | 59.1 | ok |
| exact-feature | 112.35 | 1.955 [1.919, 1.982] | 10.534 [9.945, 10.699] | 112.3 | 159.1 | ok |
| exact-raster | 124.43 | 2.132 [2.111, 2.202] | 11.548 [11.190, 12.108] | 294.7 | 434.8 | ok |
| gdal-feature | 100.10 | 1.743 [1.714, 1.769] | 9.319 [8.838, 9.581] | 100.4 | 158.6 | ok |
| gdal-raster | 120.47 | 2.111 [2.003, 2.136] | 11.288 [10.555, 11.582] | 245.7 | 311.6 | ok |
| terrio | 60.63 | 1.063 [1.006, 1.072] | 5.703 [5.260, 5.786] | 101.1 | 136.7 | ok |
| cogzilla | 199.60 | 3.474 [3.296, 3.531] | 18.574 [17.570, 18.998] | 199.9 | 287.3 | ok |
| prefix-direct | 46.57 | 0.810 [0.781, 0.818] | 4.346 [4.080, 4.404] | 68.5 | 327.9 | ok |
| prefix-map (P) | 20.65 | 0.358 [0.337, 0.369] | 1.925 [1.809, 1.968] | 20.7 | 289.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 651.80 | 21.15 | skarve | 14 | none | -27.06 |
| skarve-skv | 651.80 | 21.15 | prefix-direct | 19 | none | -180.47 |
| prefix-map | 701.42 | 285.43 | skarve | 20 | none | -203.50 |
| prefix-map | 701.42 | 285.43 | prefix-direct | 28 | none | -356.91 |

### cri_stores · San José · 256 overlapping 3 km zones · 1 CPU

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 108.65 | — | 6.447 [6.421, 6.534] | 108.6 | 82.5 | ok |
| skarve-skv (P) | 16.88 | 0.155 [0.153, 0.156] | — | 16.9 | 54.7 | ok |
| exact-feature | 113.68 | 1.049 [0.998, 1.071] | 6.736 [6.513, 6.964] | 113.2 | 129.2 | ok |
| exact-raster | 261.21 | 2.399 [2.384, 2.442] | 15.502 [15.382, 15.835] | 260.9 | 338.5 | ok |
| gdal-feature | 105.86 | 0.974 [0.966, 0.980] | 6.278 [6.193, 6.355] | 105.8 | 124.6 | ok |
| gdal-raster | 213.92 | 1.967 [1.952, 1.972] | 12.664 [12.480, 12.832] | 213.9 | 287.1 | ok |
| terrio | 78.07 | 0.719 [0.713, 0.725] | 4.618 [4.580, 4.716] | 78.0 | 135.4 | ok |
| cogzilla | 202.65 | 1.850 [1.841, 1.874] | 11.983 [11.876, 12.085] | 202.4 | 287.9 | ok |
| prefix-direct | 69.77 | 0.637 [0.628, 0.648] | 4.120 [4.081, 4.170] | 69.8 | 296.4 | ok |
| prefix-map (P) | 20.54 | 0.187 [0.184, 0.195] | 1.215 [1.201, 1.255] | 20.5 | 290.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,041.97 | 21.15 | skarve | 12 | 12 | 154.74 |
| skarve-skv | 1,041.97 | 21.15 | prefix-direct | 20 | none | -357.76 |
| prefix-map | 691.81 | 285.43 | skarve | 8 | 8 | 458.30 |
| prefix-map | 691.81 | 285.43 | prefix-direct | 15 | none | -54.20 |

### lka_three · Kandy · 3 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.56 | — | 23.626 [22.222, 23.960] | 74.7 | 70.7 | ok |
| skarve-skv (P) | 3.15 | 0.042 [0.042, 0.045] | — | 3.4 | 50.8 | ok |
| exact-feature | 19.95 | 0.267 [0.266, 0.269] | 6.305 [5.994, 6.382] | 36.2 | 112.7 | ok |
| exact-raster | 49.90 | 0.668 [0.662, 0.674] | 15.724 [14.778, 16.036] | 176.8 | 199.7 | ok |
| gdal-feature | 20.14 | 0.270 [0.268, 0.281] | 6.379 [6.244, 6.501] | 36.6 | 122.2 | ok |
| gdal-raster | 90.49 | 1.216 [1.195, 1.236] | 28.730 [27.639, 29.102] | 244.5 | 337.9 | ok |
| terrio | 31.11 | 0.416 [0.411, 0.423] | 9.731 [9.309, 9.975] | 32.4 | 105.6 | ok |
| cogzilla | 25.74 | 0.345 [0.341, 0.354] | 8.198 [7.688, 8.417] | 46.4 | 290.1 | ok |
| prefix-direct | 20.45 | 0.273 [0.268, 0.290] | 6.482 [6.123, 6.866] | 36.1 | 289.5 | ok |
| prefix-map (P) | 3.55 | 0.048 [0.046, 0.049] | 1.112 [1.053, 1.140] | 3.6 | 247.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 554.14 | 26.58 | skarve | 8 | 8 | 376.17 |
| skarve-skv | 554.14 | 26.58 | exact-feature | 33 | none | -328.02 |
| prefix-map | 292.19 | 95.99 | skarve | 5 | 5 | 633.70 |
| prefix-map | 292.19 | 95.99 | exact-feature | 18 | none | -70.49 |
| prefix-map | 292.19 | 95.99 | prefix-direct | 18 | none | -64.10 |

### lka_three · Kandy · 3 km radius · 1 CPU

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 72.78 | — | 24.811 [24.139, 25.803] | 72.7 | 76.1 | ok |
| skarve-skv (P) | 2.92 | 0.040 [0.039, 0.041] | — | 2.9 | 51.4 | ok |
| exact-feature | 41.63 | 0.570 [0.565, 0.584] | 14.192 [13.752, 14.872] | 41.5 | 111.5 | ok |
| exact-raster | 144.58 | 1.995 [1.977, 2.021] | 49.483 [47.732, 51.935] | 144.5 | 217.2 | ok |
| gdal-feature | 41.48 | 0.575 [0.561, 0.581] | 14.072 [13.846, 14.912] | 41.4 | 111.2 | ok |
| gdal-raster | 208.01 | 2.827 [2.730, 2.911] | 70.271 [66.912, 73.336] | 207.9 | 315.6 | ok |
| terrio | 30.94 | 0.423 [0.418, 0.431] | 10.514 [10.377, 10.991] | 30.5 | 105.5 | ok |
| cogzilla | 43.77 | 0.605 [0.594, 0.617] | 14.956 [14.085, 15.493] | 43.5 | 284.9 | ok |
| prefix-direct | 40.77 | 0.570 [0.543, 0.572] | 14.008 [13.106, 14.644] | 40.7 | 279.1 | ok |
| prefix-map (P) | 3.71 | 0.051 [0.050, 0.057] | 1.282 [1.227, 1.401] | 3.7 | 247.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 958.63 | 26.58 | skarve | 14 | none | -52.09 |
| skarve-skv | 958.63 | 26.58 | terrio | 35 | none | -594.93 |
| prefix-map | 289.69 | 95.99 | skarve | 5 | 5 | 605.36 |
| prefix-map | 289.69 | 95.99 | terrio | 11 | 11 | 62.52 |
| prefix-map | 289.69 | 95.99 | prefix-direct | 8 | 8 | 189.75 |

### lka_thirty · Kandy · 30 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 76.02 | — | 8.440 [8.292, 8.534] | 76.2 | 70.8 | ok |
| skarve-skv (P) | 9.01 | 0.118 [0.117, 0.121] | — | 9.3 | 51.3 | ok |
| exact-feature | 27.76 | 0.366 [0.362, 0.382] | 3.104 [3.015, 3.273] | 44.2 | 135.9 | ok |
| exact-raster | 57.92 | 0.760 [0.747, 0.792] | 6.450 [6.282, 6.651] | 184.7 | 198.0 | ok |
| gdal-feature | 29.06 | 0.384 [0.367, 0.432] | 3.237 [3.077, 3.672] | 45.5 | 137.5 | ok |
| gdal-raster | 98.13 | 1.294 [1.277, 1.317] | 10.863 [10.770, 10.997] | 256.0 | 340.5 | ok |
| terrio | 35.39 | 0.462 [0.455, 0.477] | 3.939 [3.782, 4.005] | 37.3 | 110.5 | ok |
| cogzilla | 61.25 | 0.806 [0.793, 0.814] | 6.782 [6.585, 6.910] | 81.6 | 316.2 | ok |
| prefix-direct | 26.71 | 0.351 [0.348, 0.356] | 2.970 [2.892, 3.016] | 43.1 | 296.0 | ok |
| prefix-map (P) | 3.81 | 0.050 [0.050, 0.051] | 0.422 [0.418, 0.431] | 3.8 | 259.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 554.14 | 26.58 | skarve | 9 | 9 | 318.03 |
| skarve-skv | 554.14 | 26.58 | prefix-direct | 32 | none | -321.79 |
| prefix-map | 292.19 | 95.99 | skarve | 5 | 5 | 647.60 |
| prefix-map | 292.19 | 95.99 | prefix-direct | 13 | 13 | 7.78 |

### lka_thirty · Kandy · 30 km radius · 1 CPU

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.34 | — | 8.395 [8.320, 8.520] | 73.2 | 76.4 | ok |
| skarve-skv (P) | 8.74 | 0.119 [0.117, 0.120] | — | 8.7 | 51.6 | ok |
| exact-feature | 49.58 | 0.675 [0.668, 0.679] | 5.666 [5.608, 5.732] | 49.4 | 118.4 | ok |
| exact-raster | 149.86 | 2.043 [2.022, 2.059] | 17.223 [16.902, 17.409] | 149.8 | 216.6 | ok |
| gdal-feature | 49.49 | 0.672 [0.665, 0.682] | 5.649 [5.586, 5.797] | 49.5 | 121.7 | ok |
| gdal-raster | 206.63 | 2.820 [2.784, 2.827] | 23.717 [23.314, 24.004] | 206.6 | 318.3 | ok |
| terrio | 34.57 | 0.471 [0.463, 0.479] | 4.003 [3.898, 4.032] | 34.5 | 110.2 | ok |
| cogzilla | 78.76 | 1.067 [1.041, 1.085] | 8.892 [8.775, 9.132] | 78.2 | 312.4 | ok |
| prefix-direct | 45.83 | 0.620 [0.615, 0.632] | 5.218 [5.143, 5.325] | 45.8 | 285.4 | ok |
| prefix-map (P) | 3.82 | 0.052 [0.051, 0.053] | 0.436 [0.429, 0.440] | 3.8 | 259.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 958.63 | 26.58 | skarve | 15 | none | -118.03 |
| skarve-skv | 958.63 | 26.58 | terrio | 38 | none | -620.69 |
| prefix-map | 289.69 | 95.99 | skarve | 5 | 5 | 616.00 |
| prefix-map | 289.69 | 95.99 | terrio | 10 | 10 | 113.35 |
| prefix-map | 289.69 | 95.99 | prefix-direct | 7 | 7 | 255.45 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 58.61 | — | 5.539 [5.414, 8.369] | 210.6 | 113.4 | ok |
| skarve-skv (P) | 10.69 | 0.181 [0.119, 0.185] | — | 24.2 | 59.5 | ok |
| exact-feature | 97.93 | 1.641 [1.094, 1.720] | 9.313 [9.067, 9.409] | 98.0 | 134.2 | ok |
| exact-raster | 106.12 | 1.790 [1.179, 1.845] | 9.994 [9.635, 10.086] | 231.0 | 202.2 | ok |
| gdal-feature | 88.83 | 1.515 [0.986, 1.596] | 8.354 [8.245, 8.489] | 88.7 | 133.5 | ok |
| gdal-raster | 133.04 | 2.251 [1.479, 2.327] | 12.501 [12.194, 12.795] | 287.8 | 331.9 | ok |
| terrio | 44.45 | 0.756 [0.485, 0.780] | 4.121 [4.057, 4.269] | 84.7 | 110.1 | ok |
| cogzilla | 181.74 | 3.063 [2.021, 3.174] | 16.992 [16.628, 17.325] | 182.1 | 276.1 | ok |
| prefix-direct | 36.47 | 0.617 [0.407, 0.633] | 3.428 [3.366, 3.471] | 52.2 | 314.4 | ok |
| prefix-map (P) | 19.96 | 0.308 [0.221, 0.346] | 1.815 [1.769, 1.923] | 19.9 | 281.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 554.14 | 26.58 | skarve | 12 | 10 | 248.95 |
| skarve-skv | 554.14 | 26.58 | prefix-direct | 22 | none | -211.46 |
| prefix-map | 292.19 | 95.99 | skarve | 8 | 6 | 395.88 |
| prefix-map | 292.19 | 95.99 | prefix-direct | 18 | none | -64.53 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 1 CPU

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.80 | — | 4.758 [4.671, 4.832] | 82.8 | 78.9 | ok |
| skarve-skv (P) | 17.41 | 0.210 [0.207, 0.214] | — | 17.4 | 54.8 | ok |
| exact-feature | 92.84 | 1.124 [1.112, 1.147] | 5.357 [5.325, 5.480] | 92.7 | 108.0 | ok |
| exact-raster | 200.09 | 2.423 [2.393, 2.461] | 11.515 [11.366, 11.595] | 200.0 | 217.9 | ok |
| gdal-feature | 84.62 | 1.027 [1.014, 1.033] | 4.876 [4.811, 4.920] | 84.6 | 107.7 | ok |
| gdal-raster | 248.87 | 3.028 [2.989, 3.064] | 14.406 [14.160, 14.501] | 248.8 | 316.6 | ok |
| terrio | 61.35 | 0.737 [0.719, 0.755] | 3.499 [3.485, 3.583] | 61.2 | 108.3 | ok |
| cogzilla | 178.35 | 2.168 [2.134, 2.179] | 10.225 [10.162, 10.322] | 178.2 | 276.4 | ok |
| prefix-direct | 52.36 | 0.630 [0.621, 0.644] | 3.010 [2.951, 3.057] | 52.3 | 288.7 | ok |
| prefix-map (P) | 19.62 | 0.235 [0.231, 0.243] | 1.125 [1.090, 1.137] | 19.3 | 281.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 958.63 | 26.58 | skarve | 15 | none | -111.15 |
| skarve-skv | 958.63 | 26.58 | prefix-direct | 28 | none | -508.68 |
| prefix-map | 289.69 | 95.99 | skarve | 5 | 5 | 530.66 |
| prefix-map | 289.69 | 95.99 | prefix-direct | 9 | 9 | 133.13 |

### mwi_three · Lilongwe · 3 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.40 | — | 15.031 [14.212, 15.117] | 34.5 | 62.2 | ok |
| skarve-skv (P) | 2.32 | 0.067 [0.066, 0.070] | — | 2.6 | 50.9 | ok |
| exact-feature | 18.83 | 0.547 [0.544, 0.553] | 8.220 [7.772, 8.433] | 18.8 | 103.3 | ok |
| exact-raster | 84.65 | 2.459 [2.263, 2.593] | 35.563 [33.853, 38.668] | 305.6 | 403.9 | ok |
| gdal-feature | 18.88 | 0.548 [0.544, 0.555] | 8.202 [7.796, 8.511] | 18.9 | 103.0 | ok |
| gdal-raster | 83.05 | 2.443 [2.289, 2.529] | 34.898 [33.740, 37.715] | 195.2 | 330.2 | ok |
| terrio | 17.60 | 0.511 [0.505, 0.519] | 7.606 [7.241, 7.795] | 18.7 | 91.8 | ok |
| cogzilla | 21.24 | 0.617 [0.609, 0.628] | 9.276 [8.628, 9.469] | 21.4 | 262.4 | ok |
| prefix-direct | 19.24 | 0.562 [0.554, 0.566] | 8.346 [7.981, 8.600] | 19.2 | 270.6 | ok |
| prefix-map (P) | 3.51 | 0.102 [0.097, 0.105] | 1.499 [1.381, 1.568] | 3.5 | 247.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 932.33 | 36.79 | skarve | 30 | none | -513.58 |
| skarve-skv | 932.33 | 36.79 | terrio | 61 | none | -732.66 |
| prefix-map | 712.93 | 276.70 | skarve | 24 | none | -309.01 |
| prefix-map | 712.93 | 276.70 | terrio | 51 | none | -528.09 |
| prefix-map | 712.93 | 276.70 | prefix-direct | 46 | none | -504.54 |

### mwi_three · Lilongwe · 3 km radius · 1 CPU

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.80 | — | 15.313 [13.907, 16.737] | 33.8 | 74.2 | ok |
| skarve-skv (P) | 2.26 | 0.065 [0.060, 0.072] | — | 2.2 | 51.5 | ok |
| exact-feature | 18.85 | 0.561 [0.547, 0.562] | 8.617 [7.923, 8.921] | 18.8 | 103.4 | ok |
| exact-raster | 251.93 | 7.492 [7.308, 7.527] | 111.180 [103.144, 120.757] | 251.9 | 352.4 | ok |
| gdal-feature | 18.82 | 0.555 [0.551, 0.561] | 8.594 [7.686, 9.042] | 18.8 | 103.0 | ok |
| gdal-raster | 171.57 | 5.062 [4.674, 5.198] | 72.285 [71.319, 84.337] | 171.5 | 304.2 | ok |
| terrio | 15.73 | 0.464 [0.457, 0.505] | 7.464 [6.536, 7.845] | 15.7 | 91.7 | ok |
| cogzilla | 20.97 | 0.620 [0.614, 0.683] | 9.526 [8.819, 10.524] | 21.0 | 269.7 | ok |
| prefix-direct | 19.39 | 0.572 [0.553, 0.584] | 8.789 [7.998, 9.362] | 19.3 | 270.6 | ok |
| prefix-map (P) | 3.59 | 0.107 [0.101, 0.110] | 1.550 [1.486, 1.798] | 3.6 | 247.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,505.05 | 36.79 | skarve | 48 | none | -1,088.81 |
| skarve-skv | 1,505.05 | 36.79 | terrio | 112 | none | -1,321.97 |
| prefix-map | 710.99 | 276.70 | skarve | 24 | none | -312.41 |
| prefix-map | 710.99 | 276.70 | terrio | 59 | none | -545.58 |
| prefix-map | 710.99 | 276.70 | prefix-direct | 45 | none | -504.47 |

### mwi_thirty · Lilongwe · 30 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 75.61 | — | 9.174 [8.935, 9.310] | 75.8 | 74.4 | ok |
| skarve-skv (P) | 8.25 | 0.109 [0.107, 0.112] | — | 8.6 | 51.1 | ok |
| exact-feature | 28.27 | 0.374 [0.366, 0.387] | 3.435 [3.378, 3.582] | 44.8 | 127.2 | ok |
| exact-raster | 90.35 | 1.194 [1.183, 1.302] | 11.087 [10.801, 11.774] | 306.3 | 416.2 | ok |
| gdal-feature | 28.54 | 0.375 [0.370, 0.380] | 3.439 [3.382, 3.678] | 44.9 | 130.8 | ok |
| gdal-raster | 86.33 | 1.136 [1.121, 1.203] | 10.476 [10.235, 11.041] | 196.4 | 335.5 | ok |
| terrio | 37.27 | 0.494 [0.485, 0.501] | 4.535 [4.422, 4.778] | 39.4 | 120.5 | ok |
| cogzilla | 60.21 | 0.798 [0.791, 0.808] | 7.294 [7.183, 7.452] | 81.0 | 332.6 | ok |
| prefix-direct | 24.33 | 0.321 [0.319, 0.328] | 2.971 [2.901, 3.141] | 40.3 | 311.7 | ok |
| prefix-map (P) | 3.80 | 0.050 [0.050, 0.051] | 0.466 [0.451, 0.478] | 3.8 | 265.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 932.33 | 36.79 | skarve | 14 | none | -55.74 |
| skarve-skv | 932.33 | 36.79 | prefix-direct | 58 | none | -718.24 |
| prefix-map | 712.93 | 276.70 | skarve | 10 | 10 | 221.00 |
| prefix-map | 712.93 | 276.70 | prefix-direct | 35 | none | -441.50 |

### mwi_thirty · Lilongwe · 30 km radius · 1 CPU

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.79 | — | 9.108 [8.998, 9.209] | 73.8 | 74.6 | ok |
| skarve-skv (P) | 8.08 | 0.110 [0.109, 0.111] | — | 8.0 | 51.4 | ok |
| exact-feature | 50.82 | 0.687 [0.683, 0.699] | 6.290 [6.211, 6.368] | 50.5 | 122.2 | ok |
| exact-raster | 253.35 | 3.448 [3.428, 3.525] | 31.533 [31.016, 31.989] | 253.2 | 347.1 | ok |
| gdal-feature | 50.75 | 0.691 [0.654, 0.697] | 6.272 [6.023, 6.371] | 50.7 | 125.7 | ok |
| gdal-raster | 173.13 | 2.349 [2.324, 2.375] | 21.489 [21.177, 21.853] | 173.1 | 336.9 | ok |
| terrio | 37.81 | 0.512 [0.506, 0.527] | 4.687 [4.575, 4.778] | 37.7 | 113.7 | ok |
| cogzilla | 80.69 | 1.083 [1.062, 1.105] | 10.028 [9.557, 10.162] | 80.6 | 314.5 | ok |
| prefix-direct | 48.67 | 0.659 [0.655, 0.666] | 6.004 [5.925, 6.079] | 48.6 | 291.8 | ok |
| prefix-map (P) | 3.83 | 0.052 [0.051, 0.053] | 0.472 [0.460, 0.486] | 3.8 | 265.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,505.05 | 36.79 | skarve | 23 | none | -651.97 |
| skarve-skv | 1,505.05 | 36.79 | terrio | 51 | none | -1,118.23 |
| prefix-map | 710.99 | 276.70 | skarve | 11 | 11 | 197.42 |
| prefix-map | 710.99 | 276.70 | terrio | 21 | none | -268.83 |
| prefix-map | 710.99 | 276.70 | prefix-direct | 16 | none | -129.09 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.40 | — | 7.977 [7.749, 8.187] | 238.9 | 118.6 | ok |
| skarve-skv (P) | 11.26 | 0.125 [0.122, 0.129] | — | 24.6 | 60.2 | ok |
| exact-feature | 97.43 | 1.097 [1.081, 1.115] | 8.759 [8.496, 8.919] | 97.7 | 129.4 | ok |
| exact-raster | 138.30 | 1.562 [1.514, 1.658] | 12.336 [11.992, 13.126] | 354.5 | 407.3 | ok |
| gdal-feature | 86.50 | 0.971 [0.963, 0.976] | 7.756 [7.531, 7.977] | 86.5 | 128.9 | ok |
| gdal-raster | 127.26 | 1.433 [1.397, 1.458] | 11.386 [11.104, 11.716] | 239.2 | 329.7 | ok |
| terrio | 48.33 | 0.544 [0.530, 0.545] | 4.340 [4.111, 4.471] | 89.1 | 124.4 | ok |
| cogzilla | 185.93 | 2.081 [2.029, 2.098] | 16.513 [16.112, 16.861] | 186.2 | 275.4 | ok |
| prefix-direct | 37.53 | 0.421 [0.410, 0.474] | 3.324 [3.260, 3.865] | 53.4 | 317.9 | ok |
| prefix-map (P) | 20.00 | 0.224 [0.219, 0.227] | 1.798 [1.712, 1.848] | 20.0 | 285.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 932.33 | 36.79 | skarve | 12 | 12 | 86.76 |
| skarve-skv | 932.33 | 36.79 | prefix-direct | 36 | none | -572.08 |
| prefix-map | 712.93 | 276.70 | skarve | 11 | 11 | 192.20 |
| prefix-map | 712.93 | 276.70 | prefix-direct | 41 | none | -466.64 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 1 CPU

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.43 | — | 4.697 [4.553, 4.788] | 84.3 | 77.7 | ok |
| skarve-skv (P) | 17.83 | 0.213 [0.209, 0.220] | — | 17.8 | 55.3 | ok |
| exact-feature | 95.21 | 1.130 [1.124, 1.145] | 5.349 [5.282, 5.467] | 95.1 | 112.4 | ok |
| exact-raster | 301.46 | 3.560 [3.463, 3.651] | 16.730 [16.336, 17.078] | 301.3 | 354.7 | ok |
| gdal-feature | 87.55 | 1.039 [1.027, 1.047] | 4.896 [4.728, 4.954] | 87.5 | 112.0 | ok |
| gdal-raster | 214.58 | 2.537 [2.514, 2.585] | 12.039 [11.550, 12.140] | 214.5 | 306.3 | ok |
| terrio | 66.23 | 0.786 [0.777, 0.803] | 3.728 [3.606, 3.776] | 66.2 | 117.4 | ok |
| cogzilla | 182.64 | 2.174 [2.146, 2.201] | 10.245 [9.811, 10.399] | 182.5 | 278.0 | ok |
| prefix-direct | 53.80 | 0.642 [0.631, 0.648] | 3.018 [2.910, 3.065] | 53.7 | 289.9 | ok |
| prefix-map (P) | 20.21 | 0.237 [0.231, 0.243] | 1.105 [1.082, 1.141] | 20.1 | 285.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,505.05 | 36.79 | skarve | 23 | none | -643.55 |
| skarve-skv | 1,505.05 | 36.79 | prefix-direct | 42 | none | -1,039.09 |
| prefix-map | 710.99 | 276.70 | skarve | 12 | 12 | 126.46 |
| prefix-map | 710.99 | 276.70 | prefix-direct | 22 | none | -269.08 |

## Three additional national WorldPop grids · [gha-52066906803-160992530838](https://github.com/FlorentCf/skarve/actions/runs/52066906803/job/160992530838)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6973P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/0b5f05a1f466abc247bf1728afb5da53fcc00ba6)

### cri_three · San José · 3 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 104.71 | — | 22.072 [21.278, 22.385] | 105.0 | 76.3 | ok |
| skarve-skv (P) | 4.78 | 0.045 [0.045, 0.047] | — | 5.1 | 50.9 | ok |
| exact-feature | 30.55 | 0.292 [0.288, 0.347] | 6.461 [6.227, 7.665] | 54.9 | 130.9 | ok |
| exact-raster | 73.86 | 0.702 [0.684, 0.768] | 15.545 [15.133, 17.200] | 257.8 | 433.1 | ok |
| gdal-feature | 30.52 | 0.292 [0.287, 0.297] | 6.422 [6.293, 6.508] | 54.8 | 130.1 | ok |
| gdal-raster | 81.95 | 0.780 [0.774, 0.788] | 17.315 [16.781, 17.563] | 221.0 | 312.8 | ok |
| terrio | 50.87 | 0.483 [0.479, 0.489] | 10.779 [10.248, 10.922] | 52.0 | 127.1 | ok |
| cogzilla | 30.70 | 0.293 [0.287, 0.336] | 6.549 [6.212, 7.170] | 55.1 | 364.1 | ok |
| prefix-direct | 30.71 | 0.293 [0.290, 0.297] | 6.475 [6.237, 6.551] | 54.1 | 298.0 | ok |
| prefix-map (P) | 4.02 | 0.038 [0.037, 0.039] | 0.843 [0.807, 0.862] | 4.0 | 247.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 801.99 | 21.15 | skarve | 9 | 8 | 502.32 |
| skarve-skv | 801.99 | 21.15 | gdal-feature | 32 | none | -460.46 |
| prefix-map | 771.56 | 285.43 | skarve | 8 | 8 | 543.08 |
| prefix-map | 771.56 | 285.43 | gdal-feature | 30 | none | -419.70 |
| prefix-map | 771.56 | 285.43 | prefix-direct | 29 | none | -417.86 |

### cri_three · San José · 3 km radius · 1 CPU

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 103.95 | — | 22.208 [21.594, 23.654] | 103.9 | 76.6 | ok |
| skarve-skv (P) | 4.61 | 0.045 [0.042, 0.046] | — | 4.6 | 51.1 | ok |
| exact-feature | 61.83 | 0.597 [0.578, 0.618] | 13.312 [12.509, 14.746] | 61.8 | 118.5 | ok |
| exact-raster | 228.62 | 2.194 [2.150, 2.251] | 48.882 [47.473, 54.940] | 228.5 | 336.2 | ok |
| gdal-feature | 63.13 | 0.608 [0.590, 0.635] | 13.582 [12.905, 14.709] | 63.0 | 118.1 | ok |
| gdal-raster | 191.44 | 1.868 [1.788, 1.924] | 41.630 [39.978, 45.135] | 191.3 | 285.6 | ok |
| terrio | 49.89 | 0.485 [0.476, 0.507] | 11.133 [10.563, 11.593] | 49.8 | 127.1 | ok |
| cogzilla | 51.04 | 0.493 [0.471, 0.505] | 11.074 [10.707, 11.693] | 51.0 | 314.0 | ok |
| prefix-direct | 62.43 | 0.603 [0.590, 0.615] | 13.544 [12.791, 13.998] | 62.3 | 285.9 | ok |
| prefix-map (P) | 4.26 | 0.041 [0.039, 0.044] | 0.905 [0.860, 1.005] | 4.2 | 247.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,203.20 | 21.15 | skarve | 13 | 13 | 81.05 |
| skarve-skv | 1,203.20 | 21.15 | terrio | 27 | none | -602.31 |
| prefix-map | 799.40 | 285.43 | skarve | 9 | 8 | 488.87 |
| prefix-map | 799.40 | 285.43 | terrio | 18 | none | -194.50 |
| prefix-map | 799.40 | 285.43 | prefix-direct | 14 | none | -42.20 |

### cri_thirty · San José · 30 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 104.45 | — | 10.891 [10.560, 11.936] | 104.8 | 76.5 | ok |
| skarve-skv (P) | 9.56 | 0.092 [0.084, 0.095] | — | 9.9 | 51.1 | ok |
| exact-feature | 38.24 | 0.368 [0.332, 0.381] | 3.995 [3.954, 4.028] | 62.1 | 137.0 | ok |
| exact-raster | 83.85 | 0.802 [0.732, 0.821] | 8.784 [8.318, 8.889] | 267.8 | 431.2 | ok |
| gdal-feature | 39.03 | 0.374 [0.345, 0.428] | 4.042 [3.993, 4.668] | 63.0 | 140.6 | ok |
| gdal-raster | 88.61 | 0.849 [0.752, 0.859] | 9.250 [9.066, 9.326] | 226.5 | 318.2 | ok |
| terrio | 55.00 | 0.522 [0.507, 0.538] | 5.711 [5.681, 5.814] | 56.9 | 133.2 | ok |
| cogzilla | 75.27 | 0.700 [0.669, 0.758] | 7.940 [7.607, 8.260] | 99.1 | 386.9 | ok |
| prefix-direct | 34.00 | 0.327 [0.298, 0.341] | 3.566 [3.509, 3.712] | 57.8 | 308.8 | ok |
| prefix-map (P) | 4.23 | 0.040 [0.037, 0.041] | 0.442 [0.429, 0.456] | 4.2 | 271.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 801.99 | 21.15 | skarve | 9 | 9 | 460.92 |
| skarve-skv | 801.99 | 21.15 | prefix-direct | 33 | none | -477.43 |
| prefix-map | 771.56 | 285.43 | skarve | 8 | 8 | 562.34 |
| prefix-map | 771.56 | 285.43 | prefix-direct | 26 | none | -376.01 |

### cri_thirty · San José · 30 km radius · 1 CPU

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 102.95 | — | 10.983 [10.760, 11.655] | 102.9 | 76.7 | ok |
| skarve-skv (P) | 9.24 | 0.091 [0.086, 0.093] | — | 9.2 | 51.7 | ok |
| exact-feature | 68.80 | 0.674 [0.626, 0.689] | 7.456 [7.297, 7.640] | 68.8 | 125.3 | ok |
| exact-raster | 232.61 | 2.275 [2.149, 2.329] | 25.042 [24.476, 25.920] | 232.5 | 346.7 | ok |
| gdal-feature | 69.99 | 0.680 [0.645, 0.696] | 7.512 [7.381, 7.685] | 70.0 | 128.6 | ok |
| gdal-raster | 186.44 | 1.819 [1.723, 1.908] | 20.262 [19.795, 21.004] | 186.4 | 293.9 | ok |
| terrio | 54.24 | 0.526 [0.499, 0.551] | 5.941 [5.720, 6.046] | 54.1 | 133.0 | ok |
| cogzilla | 96.59 | 0.937 [0.896, 0.978] | 10.491 [10.034, 10.631] | 96.5 | 342.8 | ok |
| prefix-direct | 68.29 | 0.662 [0.630, 0.693] | 7.439 [7.202, 7.492] | 68.2 | 297.4 | ok |
| prefix-map (P) | 4.38 | 0.043 [0.039, 0.044] | 0.473 [0.457, 0.482] | 4.3 | 271.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,203.20 | 21.15 | skarve | 13 | 13 | 23.82 |
| skarve-skv | 1,203.20 | 21.15 | terrio | 27 | none | -618.18 |
| prefix-map | 799.40 | 285.43 | skarve | 9 | 8 | 491.67 |
| prefix-map | 799.40 | 285.43 | terrio | 17 | none | -150.33 |
| prefix-map | 799.40 | 285.43 | prefix-direct | 13 | 13 | 29.16 |

### cri_stores · San José · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 60.99 | — | 5.375 [5.252, 5.592] | 115.8 | 126.0 | ok |
| skarve-skv (P) | 11.50 | 0.186 [0.179, 0.190] | — | 24.6 | 58.4 | ok |
| exact-feature | 118.22 | 1.933 [1.880, 1.960] | 10.380 [10.147, 10.654] | 118.4 | 142.3 | ok |
| exact-raster | 136.88 | 2.184 [2.149, 2.265] | 12.092 [11.379, 12.346] | 337.5 | 445.8 | ok |
| gdal-feature | 105.55 | 1.724 [1.704, 1.751] | 9.177 [8.987, 9.617] | 105.5 | 158.8 | ok |
| gdal-raster | 126.93 | 2.090 [1.915, 2.121] | 11.140 [10.940, 11.483] | 265.0 | 316.0 | ok |
| terrio | 66.48 | 1.084 [1.041, 1.096] | 5.771 [5.489, 5.962] | 108.4 | 136.9 | ok |
| cogzilla | 231.82 | 3.808 [3.603, 3.835] | 20.229 [20.043, 20.965] | 232.2 | 286.6 | ok |
| prefix-direct | 51.25 | 0.836 [0.818, 0.861] | 4.530 [4.308, 4.785] | 75.1 | 327.7 | ok |
| prefix-map (P) | 23.67 | 0.383 [0.360, 0.398] | 2.074 [1.991, 2.095] | 23.7 | 289.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 801.99 | 21.15 | skarve | 17 | none | -141.78 |
| skarve-skv | 801.99 | 21.15 | prefix-direct | 21 | none | -271.98 |
| prefix-map | 771.56 | 285.43 | skarve | 21 | none | -269.02 |
| prefix-map | 771.56 | 285.43 | prefix-direct | 28 | none | -399.22 |

### cri_stores · San José · 256 overlapping 3 km zones · 1 CPU

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 115.90 | — | 6.523 [6.398, 6.628] | 115.9 | 82.2 | ok |
| skarve-skv (P) | 17.80 | 0.153 [0.151, 0.156] | — | 17.8 | 54.4 | ok |
| exact-feature | 121.70 | 1.041 [0.997, 1.072] | 6.781 [6.529, 6.888] | 121.7 | 129.1 | ok |
| exact-raster | 282.47 | 2.441 [2.418, 2.490] | 15.801 [15.598, 16.246] | 282.4 | 338.8 | ok |
| gdal-feature | 111.25 | 0.955 [0.935, 0.974] | 6.242 [6.120, 6.305] | 111.1 | 124.4 | ok |
| gdal-raster | 231.58 | 1.999 [1.969, 2.022] | 13.025 [12.876, 13.270] | 231.5 | 287.1 | ok |
| terrio | 84.64 | 0.734 [0.720, 0.740] | 4.768 [4.660, 4.828] | 84.3 | 135.4 | ok |
| cogzilla | 211.78 | 1.826 [1.808, 1.845] | 11.899 [11.644, 12.005] | 211.4 | 288.6 | ok |
| prefix-direct | 76.80 | 0.666 [0.654, 0.678] | 4.335 [4.238, 4.396] | 76.7 | 296.7 | ok |
| prefix-map (P) | 23.61 | 0.204 [0.199, 0.207] | 1.327 [1.307, 1.353] | 23.6 | 289.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,203.20 | 21.15 | skarve | 13 | 13 | 80.46 |
| skarve-skv | 1,203.20 | 21.15 | prefix-direct | 21 | none | -429.24 |
| prefix-map | 799.40 | 285.43 | skarve | 9 | 9 | 409.86 |
| prefix-map | 799.40 | 285.43 | prefix-direct | 16 | none | -99.84 |

### lka_three · Kandy · 3 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 80.43 | — | 22.777 [22.046, 23.765] | 80.7 | 70.6 | ok |
| skarve-skv (P) | 3.54 | 0.044 [0.042, 0.045] | — | 3.8 | 50.9 | ok |
| exact-feature | 21.76 | 0.271 [0.269, 0.290] | 6.428 [6.079, 6.534] | 39.1 | 112.8 | ok |
| exact-raster | 55.34 | 0.685 [0.676, 0.697] | 15.592 [15.243, 16.332] | 190.9 | 199.9 | ok |
| gdal-feature | 22.13 | 0.277 [0.266, 0.324] | 6.294 [6.153, 6.979] | 39.7 | 122.1 | ok |
| gdal-raster | 100.86 | 1.268 [1.239, 1.299] | 29.044 [28.180, 29.802] | 273.7 | 349.3 | ok |
| terrio | 34.95 | 0.436 [0.432, 0.462] | 10.077 [9.583, 10.386] | 36.1 | 104.5 | ok |
| cogzilla | 27.69 | 0.343 [0.340, 0.349] | 7.926 [7.527, 8.253] | 49.6 | 289.1 | ok |
| prefix-direct | 22.08 | 0.276 [0.269, 0.287] | 6.423 [6.088, 6.601] | 38.7 | 289.9 | ok |
| prefix-map (P) | 3.98 | 0.050 [0.048, 0.052] | 1.129 [1.114, 1.173] | 4.0 | 247.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 735.83 | 26.58 | skarve | 10 | 10 | 261.06 |
| skarve-skv | 735.83 | 26.58 | exact-feature | 41 | none | -478.71 |
| prefix-map | 323.57 | 95.99 | skarve | 5 | 5 | 667.12 |
| prefix-map | 323.57 | 95.99 | exact-feature | 19 | none | -72.65 |
| prefix-map | 323.57 | 95.99 | prefix-direct | 18 | none | -84.50 |

### lka_three · Kandy · 3 km radius · 1 CPU

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 77.54 | — | 24.022 [22.827, 24.909] | 77.5 | 75.8 | ok |
| skarve-skv (P) | 3.24 | 0.042 [0.040, 0.044] | — | 3.2 | 51.2 | ok |
| exact-feature | 45.28 | 0.579 [0.574, 0.590] | 14.107 [13.316, 14.500] | 45.2 | 111.7 | ok |
| exact-raster | 159.01 | 2.049 [1.988, 2.055] | 48.959 [46.105, 50.167] | 158.9 | 217.4 | ok |
| gdal-feature | 44.68 | 0.577 [0.573, 0.580] | 13.682 [13.127, 14.172] | 44.6 | 111.4 | ok |
| gdal-raster | 233.98 | 2.971 [2.903, 3.074] | 72.696 [69.860, 74.023] | 233.9 | 314.8 | ok |
| terrio | 34.30 | 0.444 [0.431, 0.456] | 10.747 [10.299, 11.143] | 34.3 | 104.2 | ok |
| cogzilla | 46.10 | 0.598 [0.568, 0.626] | 14.194 [13.694, 15.379] | 46.0 | 284.2 | ok |
| prefix-direct | 44.04 | 0.572 [0.554, 0.581] | 13.603 [13.136, 13.927] | 43.9 | 279.2 | ok |
| prefix-map (P) | 4.22 | 0.054 [0.052, 0.057] | 1.309 [1.243, 1.393] | 4.1 | 247.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,122.35 | 26.58 | skarve | 16 | none | -151.86 |
| skarve-skv | 1,122.35 | 26.58 | terrio | 37 | none | -711.84 |
| prefix-map | 329.90 | 95.99 | skarve | 5 | 5 | 627.32 |
| prefix-map | 329.90 | 95.99 | terrio | 11 | 11 | 67.34 |
| prefix-map | 329.90 | 95.99 | prefix-direct | 9 | 9 | 187.64 |

### lka_thirty · Kandy · 30 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 80.45 | — | 8.509 [8.199, 8.647] | 80.7 | 70.7 | ok |
| skarve-skv (P) | 9.40 | 0.118 [0.116, 0.122] | — | 9.7 | 51.0 | ok |
| exact-feature | 29.48 | 0.370 [0.365, 0.384] | 3.156 [3.087, 3.299] | 46.9 | 130.7 | ok |
| exact-raster | 59.24 | 0.760 [0.747, 0.791] | 6.470 [6.354, 6.721] | 188.5 | 197.7 | ok |
| gdal-feature | 29.40 | 0.369 [0.355, 0.385] | 3.164 [3.103, 3.307] | 46.6 | 133.7 | ok |
| gdal-raster | 106.09 | 1.356 [1.321, 1.379] | 11.496 [11.173, 11.976] | 271.6 | 342.6 | ok |
| terrio | 38.56 | 0.495 [0.478, 0.507] | 4.209 [4.137, 4.293] | 40.7 | 110.7 | ok |
| cogzilla | 66.29 | 0.831 [0.815, 0.852] | 7.106 [6.861, 7.276] | 87.4 | 315.8 | ok |
| prefix-direct | 29.00 | 0.364 [0.357, 0.381] | 3.125 [2.988, 3.242] | 46.2 | 295.9 | ok |
| prefix-map (P) | 4.12 | 0.051 [0.050, 0.054] | 0.437 [0.425, 0.452] | 4.1 | 259.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 735.83 | 26.58 | skarve | 11 | 11 | 175.80 |
| skarve-skv | 735.83 | 26.58 | prefix-direct | 38 | none | -479.52 |
| prefix-map | 323.57 | 95.99 | skarve | 5 | 5 | 656.50 |
| prefix-map | 323.57 | 95.99 | prefix-direct | 14 | 13 | 1.18 |

### lka_thirty · Kandy · 30 km radius · 1 CPU

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 78.72 | — | 8.487 [8.311, 8.611] | 78.7 | 76.1 | ok |
| skarve-skv (P) | 9.32 | 0.118 [0.116, 0.120] | — | 9.3 | 51.5 | ok |
| exact-feature | 54.22 | 0.683 [0.669, 0.698] | 5.796 [5.675, 5.888] | 54.2 | 118.5 | ok |
| exact-raster | 163.23 | 2.074 [2.007, 2.090] | 17.614 [16.899, 17.763] | 163.1 | 216.5 | ok |
| gdal-feature | 54.56 | 0.691 [0.682, 0.700] | 5.889 [5.760, 5.934] | 54.5 | 121.8 | ok |
| gdal-raster | 234.68 | 2.967 [2.835, 3.011] | 25.161 [24.168, 25.569] | 234.7 | 318.3 | ok |
| terrio | 39.23 | 0.494 [0.488, 0.515] | 4.249 [4.112, 4.349] | 39.2 | 109.9 | ok |
| cogzilla | 88.70 | 1.123 [1.085, 1.141] | 9.566 [9.190, 9.731] | 88.7 | 311.8 | ok |
| prefix-direct | 51.38 | 0.645 [0.638, 0.657] | 5.480 [5.353, 5.553] | 51.1 | 285.1 | ok |
| prefix-map (P) | 4.39 | 0.055 [0.053, 0.058] | 0.466 [0.460, 0.481] | 4.3 | 259.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,122.35 | 26.58 | skarve | 17 | none | -208.51 |
| skarve-skv | 1,122.35 | 26.58 | terrio | 38 | none | -727.85 |
| prefix-map | 329.90 | 95.99 | skarve | 5 | 5 | 649.99 |
| prefix-map | 329.90 | 95.99 | terrio | 10 | 10 | 130.64 |
| prefix-map | 329.90 | 95.99 | prefix-direct | 8 | 8 | 278.98 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 92.83 | — | 7.312 [5.222, 8.308] | 250.7 | 114.2 | ok |
| skarve-skv (P) | 11.42 | 0.137 [0.120, 0.192] | — | 25.7 | 59.8 | ok |
| exact-feature | 105.98 | 1.159 [1.131, 1.709] | 9.060 [8.083, 9.624] | 106.2 | 123.9 | ok |
| exact-raster | 110.98 | 1.205 [1.186, 1.829] | 9.722 [8.648, 9.970] | 246.9 | 202.0 | ok |
| gdal-feature | 93.89 | 1.012 [0.994, 1.536] | 8.219 [7.136, 8.337] | 93.6 | 133.8 | ok |
| gdal-raster | 147.15 | 1.624 [1.566, 2.429] | 12.879 [11.486, 13.445] | 321.3 | 345.3 | ok |
| terrio | 49.24 | 0.531 [0.527, 0.787] | 4.342 [3.721, 4.411] | 90.6 | 109.9 | ok |
| cogzilla | 185.03 | 2.000 [1.961, 3.069] | 16.202 [14.413, 16.556] | 185.4 | 274.6 | ok |
| prefix-direct | 40.75 | 0.462 [0.439, 0.666] | 3.576 [3.149, 3.694] | 57.5 | 319.7 | ok |
| prefix-map (P) | 23.22 | 0.250 [0.247, 0.380] | 2.003 [1.824, 2.058] | 23.2 | 281.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 735.83 | 26.58 | skarve | 10 | 11 | 193.08 |
| skarve-skv | 735.83 | 26.58 | prefix-direct | 26 | none | -346.41 |
| prefix-map | 323.57 | 95.99 | skarve | 5 | 6 | 459.60 |
| prefix-map | 323.57 | 95.99 | prefix-direct | 19 | none | -79.88 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 1 CPU

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 88.64 | — | 4.803 [4.760, 4.892] | 88.6 | 73.9 | ok |
| skarve-skv (P) | 18.39 | 0.208 [0.204, 0.210] | — | 18.3 | 54.5 | ok |
| exact-feature | 97.57 | 1.099 [1.086, 1.159] | 5.313 [5.288, 5.435] | 97.5 | 108.0 | ok |
| exact-raster | 214.59 | 2.422 [2.405, 2.448] | 11.671 [11.546, 11.779] | 214.4 | 217.9 | ok |
| gdal-feature | 89.47 | 1.011 [1.004, 1.021] | 4.864 [4.818, 4.900] | 89.4 | 107.8 | ok |
| gdal-raster | 277.90 | 3.137 [3.126, 3.200] | 15.171 [14.926, 15.420] | 277.5 | 316.6 | ok |
| terrio | 65.92 | 0.743 [0.734, 0.764] | 3.579 [3.551, 3.654] | 65.5 | 105.8 | ok |
| cogzilla | 184.32 | 2.081 [2.064, 2.132] | 9.991 [9.938, 10.275] | 184.2 | 275.6 | ok |
| prefix-direct | 58.97 | 0.669 [0.658, 0.681] | 3.219 [3.162, 3.316] | 58.9 | 288.6 | ok |
| prefix-map (P) | 22.95 | 0.260 [0.255, 0.273] | 1.254 [1.234, 1.294] | 22.9 | 281.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,122.35 | 26.58 | skarve | 16 | none | -208.51 |
| skarve-skv | 1,122.35 | 26.58 | prefix-direct | 28 | none | -585.59 |
| prefix-map | 329.90 | 95.99 | skarve | 6 | 6 | 513.41 |
| prefix-map | 329.90 | 95.99 | prefix-direct | 10 | 10 | 136.33 |

### mwi_three · Lilongwe · 3 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 39.34 | — | 14.639 [13.627, 15.116] | 39.7 | 62.1 | ok |
| skarve-skv (P) | 2.67 | 0.068 [0.066, 0.073] | — | 2.9 | 50.7 | ok |
| exact-feature | 21.06 | 0.546 [0.503, 0.560] | 8.003 [7.346, 8.098] | 21.1 | 103.2 | ok |
| exact-raster | 98.99 | 2.495 [2.380, 2.603] | 35.527 [33.461, 37.799] | 355.9 | 396.5 | ok |
| gdal-feature | 21.39 | 0.552 [0.517, 0.563] | 8.094 [7.548, 8.219] | 21.4 | 102.9 | ok |
| gdal-raster | 97.32 | 2.415 [2.322, 2.656] | 36.072 [33.580, 37.011] | 232.2 | 327.6 | ok |
| terrio | 20.83 | 0.538 [0.508, 0.556] | 7.784 [7.473, 7.971] | 22.2 | 91.7 | ok |
| cogzilla | 24.31 | 0.622 [0.595, 0.655] | 9.134 [8.867, 9.203] | 24.7 | 261.8 | ok |
| prefix-direct | 21.93 | 0.566 [0.552, 0.582] | 8.261 [7.783, 8.693] | 21.9 | 270.8 | ok |
| prefix-map (P) | 4.23 | 0.109 [0.102, 0.114] | 1.549 [1.487, 1.715] | 4.2 | 248.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,162.13 | 36.79 | skarve | 32 | none | -682.79 |
| skarve-skv | 1,162.13 | 36.79 | terrio | 64 | none | -922.69 |
| prefix-map | 795.26 | 276.70 | skarve | 23 | none | -336.13 |
| prefix-map | 795.26 | 276.70 | terrio | 48 | none | -576.03 |
| prefix-map | 795.26 | 276.70 | prefix-direct | 45 | none | -558.42 |

### mwi_three · Lilongwe · 3 km radius · 1 CPU

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.92 | — | 14.224 [13.466, 15.290] | 35.9 | 74.0 | ok |
| skarve-skv (P) | 2.52 | 0.070 [0.065, 0.074] | — | 2.5 | 51.4 | ok |
| exact-feature | 20.16 | 0.557 [0.553, 0.577] | 8.029 [7.654, 8.470] | 20.1 | 103.4 | ok |
| exact-raster | 271.08 | 7.546 [6.853, 7.728] | 106.771 [101.479, 111.128] | 271.0 | 352.5 | ok |
| gdal-feature | 20.34 | 0.566 [0.549, 0.573] | 8.128 [7.652, 8.225] | 20.2 | 102.8 | ok |
| gdal-raster | 191.93 | 5.288 [5.107, 5.594] | 75.348 [72.898, 76.746] | 191.9 | 304.6 | ok |
| terrio | 19.34 | 0.534 [0.522, 0.555] | 7.566 [7.455, 7.873] | 19.2 | 91.7 | ok |
| cogzilla | 22.05 | 0.613 [0.594, 0.656] | 8.656 [8.345, 9.814] | 21.9 | 269.8 | ok |
| prefix-direct | 20.66 | 0.571 [0.561, 0.596] | 8.304 [7.905, 8.683] | 20.6 | 270.6 | ok |
| prefix-map (P) | 4.08 | 0.113 [0.107, 0.117] | 1.616 [1.533, 1.715] | 4.0 | 247.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,755.67 | 36.79 | skarve | 53 | none | -1,306.89 |
| skarve-skv | 1,755.67 | 36.79 | terrio | 105 | none | -1,533.90 |
| prefix-map | 807.94 | 276.70 | skarve | 26 | none | -379.29 |
| prefix-map | 807.94 | 276.70 | terrio | 53 | none | -606.30 |
| prefix-map | 807.94 | 276.70 | prefix-direct | 49 | none | -587.07 |

### mwi_thirty · Lilongwe · 30 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 79.49 | — | 9.292 [9.132, 9.626] | 79.8 | 74.5 | ok |
| skarve-skv (P) | 8.54 | 0.108 [0.104, 0.110] | — | 8.8 | 51.1 | ok |
| exact-feature | 30.74 | 0.376 [0.367, 0.404] | 3.571 [3.477, 3.742] | 47.8 | 139.4 | ok |
| exact-raster | 98.70 | 1.230 [1.165, 1.338] | 11.553 [10.947, 12.133] | 327.7 | 431.3 | ok |
| gdal-feature | 29.68 | 0.380 [0.371, 0.390] | 3.534 [3.470, 3.739] | 47.1 | 142.8 | ok |
| gdal-raster | 99.02 | 1.226 [1.184, 1.272] | 11.516 [11.026, 12.120] | 225.7 | 331.5 | ok |
| terrio | 41.96 | 0.521 [0.517, 0.544] | 4.916 [4.799, 5.182] | 44.5 | 118.1 | ok |
| cogzilla | 66.22 | 0.828 [0.812, 0.852] | 7.702 [7.541, 7.994] | 87.5 | 348.1 | ok |
| prefix-direct | 26.37 | 0.331 [0.324, 0.360] | 3.099 [3.057, 3.240] | 42.7 | 303.9 | ok |
| prefix-map (P) | 4.13 | 0.052 [0.050, 0.053] | 0.484 [0.465, 0.504] | 4.1 | 265.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,162.13 | 36.79 | skarve | 17 | none | -231.95 |
| skarve-skv | 1,162.13 | 36.79 | prefix-direct | 66 | none | -920.52 |
| prefix-map | 795.26 | 276.70 | skarve | 11 | 11 | 192.69 |
| prefix-map | 795.26 | 276.70 | prefix-direct | 36 | none | -495.88 |

### mwi_thirty · Lilongwe · 30 km radius · 1 CPU

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 76.19 | — | 9.235 [9.065, 9.403] | 76.1 | 74.5 | ok |
| skarve-skv (P) | 8.32 | 0.108 [0.106, 0.110] | — | 8.3 | 51.6 | ok |
| exact-feature | 53.40 | 0.700 [0.689, 0.712] | 6.418 [6.396, 6.549] | 53.3 | 122.2 | ok |
| exact-raster | 269.22 | 3.524 [3.460, 3.586] | 32.629 [31.813, 33.114] | 267.9 | 346.9 | ok |
| gdal-feature | 53.78 | 0.701 [0.680, 0.718] | 6.489 [6.237, 6.522] | 53.6 | 125.6 | ok |
| gdal-raster | 194.37 | 2.543 [2.495, 2.609] | 23.284 [23.098, 23.909] | 194.4 | 337.0 | ok |
| terrio | 41.44 | 0.537 [0.519, 0.556] | 4.977 [4.852, 5.105] | 41.4 | 117.6 | ok |
| cogzilla | 85.25 | 1.116 [1.092, 1.158] | 10.324 [9.989, 10.582] | 85.2 | 322.0 | ok |
| prefix-direct | 52.01 | 0.684 [0.665, 0.691] | 6.256 [6.144, 6.322] | 52.0 | 291.6 | ok |
| prefix-map (P) | 4.34 | 0.057 [0.054, 0.058] | 0.518 [0.497, 0.530] | 4.3 | 265.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,755.67 | 36.79 | skarve | 26 | none | -859.69 |
| skarve-skv | 1,755.67 | 36.79 | terrio | 53 | none | -1,322.86 |
| prefix-map | 807.94 | 276.70 | skarve | 12 | 12 | 139.48 |
| prefix-map | 807.94 | 276.70 | terrio | 22 | none | -323.69 |
| prefix-map | 807.94 | 276.70 | prefix-direct | 17 | none | -188.28 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 90.70 | — | 7.938 [7.670, 8.590] | 239.5 | 119.1 | ok |
| skarve-skv (P) | 11.58 | 0.126 [0.116, 0.130] | — | 25.2 | 60.2 | ok |
| exact-feature | 99.79 | 1.099 [0.973, 1.130] | 8.802 [8.200, 9.004] | 100.0 | 129.1 | ok |
| exact-raster | 145.29 | 1.529 [1.497, 1.613] | 12.155 [11.800, 12.796] | 368.1 | 408.6 | ok |
| gdal-feature | 88.07 | 0.963 [0.856, 0.994] | 7.720 [7.281, 7.990] | 87.6 | 128.9 | ok |
| gdal-raster | 135.33 | 1.478 [1.385, 1.532] | 11.890 [11.163, 12.222] | 260.5 | 327.6 | ok |
| terrio | 51.58 | 0.566 [0.530, 0.577] | 4.451 [4.179, 4.738] | 92.1 | 124.7 | ok |
| cogzilla | 186.30 | 2.039 [1.822, 2.078] | 16.003 [15.466, 16.748] | 186.7 | 276.3 | ok |
| prefix-direct | 40.39 | 0.443 [0.399, 0.460] | 3.526 [3.314, 3.682] | 56.9 | 318.0 | ok |
| prefix-map (P) | 22.92 | 0.243 [0.229, 0.262] | 2.001 [1.849, 2.085] | 22.9 | 285.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,162.13 | 36.79 | skarve | 15 | none | -84.43 |
| skarve-skv | 1,162.13 | 36.79 | prefix-direct | 41 | none | -781.59 |
| prefix-map | 795.26 | 276.70 | skarve | 12 | 11 | 135.93 |
| prefix-map | 795.26 | 276.70 | prefix-direct | 46 | none | -561.23 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 1 CPU

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 86.62 | — | 4.800 [4.721, 4.922] | 86.6 | 77.5 | ok |
| skarve-skv (P) | 17.97 | 0.208 [0.203, 0.212] | — | 18.0 | 55.3 | ok |
| exact-feature | 95.05 | 1.111 [1.076, 1.153] | 5.311 [5.210, 5.572] | 94.8 | 112.2 | ok |
| exact-raster | 312.79 | 3.572 [3.135, 3.742] | 17.230 [15.350, 17.918] | 312.6 | 357.0 | ok |
| gdal-feature | 87.77 | 1.013 [0.996, 1.035] | 4.886 [4.835, 4.927] | 87.7 | 111.9 | ok |
| gdal-raster | 231.33 | 2.673 [2.634, 2.719] | 12.898 [12.718, 13.142] | 231.3 | 306.1 | ok |
| terrio | 69.41 | 0.801 [0.779, 0.818] | 3.872 [3.758, 3.951] | 69.4 | 121.1 | ok |
| cogzilla | 185.87 | 2.145 [2.100, 2.206] | 10.388 [10.079, 10.503] | 185.8 | 276.5 | ok |
| prefix-direct | 57.91 | 0.669 [0.659, 0.694] | 3.244 [3.161, 3.273] | 57.7 | 289.9 | ok |
| prefix-map (P) | 23.22 | 0.267 [0.247, 0.273] | 1.279 [1.248, 1.307] | 23.0 | 285.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,755.67 | 36.79 | skarve | 26 | none | -856.94 |
| skarve-skv | 1,755.67 | 36.79 | prefix-direct | 44 | none | -1,229.65 |
| prefix-map | 807.94 | 276.70 | skarve | 13 | 13 | 28.28 |
| prefix-map | 807.94 | 276.70 | prefix-direct | 24 | none | -344.43 |

## WorldPop strips and paid tile conversion · [gha-52077568265-161026393707](https://github.com/FlorentCf/skarve/actions/runs/52077568265/job/161026393707)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6973P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/1d69104ef9bef83a239ca171cd499c475df9f517)

The original TIFF is the common starting file. The -cog suffix denotes the costed conversion to a lossless tiled COG. SKV is also compiled from the original file.

### cri_three · San José · 3 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 102.43 | — | 21.555 [21.170, 22.136] | 22.216 [21.926, 22.824] | 102.6 | 76.3 | ok |
| skarve-skv (P) | 4.75 | 0.046 [0.045, 0.047] | — | 1.033 [0.998, 1.067] | 5.0 | 50.6 | ok |
| exact-feature | 30.38 | 0.303 [0.289, 0.337] | 6.547 [6.235, 7.246] | 6.602 [6.440, 7.528] | 54.4 | 130.6 | ok |
| exact-raster | 76.96 | 0.747 [0.716, 0.784] | 16.284 [15.483, 17.042] | 16.487 [15.770, 17.444] | 270.3 | 443.7 | ok |
| gdal-feature | 30.39 | 0.297 [0.292, 0.347] | 6.589 [6.288, 7.448] | 6.667 [6.412, 7.881] | 54.8 | 134.7 | ok |
| gdal-raster | 82.11 | 0.795 [0.780, 0.819] | 17.335 [16.883, 18.253] | 17.988 [17.490, 18.444] | 218.2 | 314.3 | ok |
| terrio | 50.48 | 0.493 [0.484, 0.498] | 10.728 [10.428, 10.976] | 10.982 [10.787, 11.295] | 51.6 | 127.3 | ok |
| cogzilla | 30.28 | 0.295 [0.282, 0.332] | 6.575 [6.106, 7.227] | 6.778 [6.344, 7.753] | 53.2 | 364.2 | ok |
| prefix-direct | 30.32 | 0.297 [0.291, 0.304] | 6.459 [6.155, 6.827] | 6.678 [6.461, 6.840] | 53.8 | 298.1 | ok |
| prefix-map (P) | 4.02 | 0.039 [0.039, 0.041] | 0.844 [0.825, 0.887] | 0.871 [0.857, 0.902] | 4.0 | 247.5 | ok |
| skarve-cog (P) | 4.61 | 0.045 [0.044, 0.046] | 0.968 [0.938, 1.002] | — | 4.9 | 51.4 | ok |
| exact-feature-cog (P) | 4.50 | 0.044 [0.042, 0.045] | 0.953 [0.933, 0.966] | 0.996 [0.937, 1.032] | 6.7 | 95.2 | ok |
| exact-raster-cog (P) | 69.62 | 0.679 [0.671, 0.691] | 14.686 [14.238, 15.062] | 15.186 [14.529, 15.477] | 251.4 | 331.9 | ok |
| gdal-feature-cog (P) | 4.68 | 0.046 [0.044, 0.048] | 0.981 [0.966, 1.078] | 1.023 [0.998, 1.065] | 7.0 | 94.9 | ok |
| gdal-raster-cog (P) | 80.31 | 0.786 [0.776, 0.812] | 17.013 [16.681, 17.806] | 17.813 [17.046, 18.058] | 222.3 | 303.3 | ok |
| terrio-cog (P) | 3.70 | 0.036 [0.035, 0.039] | 0.793 [0.755, 0.850] | 0.794 [0.780, 0.900] | 6.2 | 70.5 | ok |
| cogzilla-cog (P) | 5.44 | 0.053 [0.051, 0.056] | 1.173 [1.119, 1.238] | 1.193 [1.169, 1.289] | 8.1 | 247.3 | ok |
| prefix-direct-cog (P) | 5.87 | 0.057 [0.055, 0.059] | 1.235 [1.193, 1.284] | 1.282 [1.227, 1.333] | 8.3 | 262.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 772.99 | 21.15 | skarve | 8 | 8 | 499.27 |
| skarve-skv | 772.99 | 21.15 | cogzilla | 31 | none | -416.41 |
| prefix-map | 777.03 | 285.43 | skarve | 8 | 8 | 504.29 |
| prefix-map | 777.03 | 285.43 | cogzilla | 30 | none | -411.39 |
| prefix-map | 777.03 | 285.43 | prefix-direct | 30 | none | -424.11 |
| skarve-cog | 446.51 | 20.56 | skarve | 5 | 5 | 827.53 |
| skarve-cog | 446.51 | 20.56 | cogzilla | 18 | none | -88.15 |
| exact-feature-cog | 446.51 | 20.56 | skarve | 5 | 5 | 827.92 |
| exact-feature-cog | 446.51 | 20.56 | cogzilla | 18 | none | -87.76 |
| exact-feature-cog | 446.51 | 20.56 | exact-feature | 18 | none | -90.17 |
| exact-raster-cog | 446.51 | 20.56 | skarve | 14 | none | -14.86 |
| exact-raster-cog | 446.51 | 20.56 | cogzilla | no finite | none | -930.54 |
| exact-raster-cog | 446.51 | 20.56 | exact-raster | 61 | none | -351.39 |
| gdal-feature-cog | 446.51 | 20.56 | skarve | 5 | 5 | 824.46 |
| gdal-feature-cog | 446.51 | 20.56 | cogzilla | 18 | none | -91.22 |
| gdal-feature-cog | 446.51 | 20.56 | gdal-feature | 18 | none | -90.80 |
| gdal-raster-cog | 446.51 | 20.56 | skarve | 21 | none | -165.84 |
| gdal-raster-cog | 446.51 | 20.56 | cogzilla | no finite | none | -1,081.52 |
| gdal-raster-cog | 446.51 | 20.56 | gdal-raster | 249 | none | -429.75 |
| terrio-cog | 446.51 | 20.56 | skarve | 5 | 5 | 838.18 |
| terrio-cog | 446.51 | 20.56 | cogzilla | 17 | none | -77.50 |
| terrio-cog | 446.51 | 20.56 | terrio | 10 | 10 | 163.48 |
| cogzilla-cog | 446.51 | 20.56 | skarve | 5 | 5 | 814.89 |
| cogzilla-cog | 446.51 | 20.56 | cogzilla | 18 | none | -100.79 |
| prefix-direct-cog | 446.51 | 20.56 | skarve | 5 | 5 | 810.70 |
| prefix-direct-cog | 446.51 | 20.56 | cogzilla | 19 | none | -104.98 |
| prefix-direct-cog | 446.51 | 20.56 | prefix-direct | 19 | none | -117.71 |

### cri_thirty · San José · 30 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 103.29 | — | 10.722 [10.259, 10.885] | 10.424 [10.226, 10.534] | 103.7 | 76.4 | ok |
| skarve-skv (P) | 9.64 | 0.093 [0.092, 0.097] | — | 0.969 [0.954, 1.002] | 9.9 | 51.0 | ok |
| exact-feature | 38.30 | 0.374 [0.367, 0.384] | 3.966 [3.923, 4.066] | 3.867 [3.829, 3.976] | 62.2 | 131.4 | ok |
| exact-raster | 82.96 | 0.814 [0.742, 0.834] | 8.528 [7.895, 8.932] | 8.377 [7.821, 8.709] | 268.4 | 463.1 | ok |
| gdal-feature | 37.92 | 0.369 [0.364, 0.379] | 3.952 [3.768, 4.032] | 3.799 [3.750, 3.993] | 62.4 | 140.4 | ok |
| gdal-raster | 88.67 | 0.867 [0.849, 0.878] | 9.356 [8.931, 9.437] | 9.046 [8.869, 9.136] | 225.5 | 319.0 | ok |
| terrio | 54.78 | 0.536 [0.521, 0.550] | 5.697 [5.595, 5.938] | 5.589 [5.439, 5.796] | 56.9 | 132.7 | ok |
| cogzilla | 74.26 | 0.717 [0.708, 0.754] | 7.720 [7.500, 7.801] | 7.474 [7.383, 7.832] | 96.7 | 388.8 | ok |
| prefix-direct | 33.72 | 0.329 [0.322, 0.337] | 3.494 [3.439, 3.611] | 3.428 [3.354, 3.492] | 57.3 | 309.3 | ok |
| prefix-map (P) | 4.18 | 0.040 [0.038, 0.042] | 0.424 [0.415, 0.444] | 0.421 [0.406, 0.428] | 4.2 | 271.9 | ok |
| skarve-cog (P) | 9.88 | 0.096 [0.095, 0.098] | 1.032 [0.998, 1.049] | — | 10.1 | 53.8 | ok |
| exact-feature-cog (P) | 15.12 | 0.149 [0.144, 0.154] | 1.576 [1.535, 1.665] | 1.516 [1.503, 1.612] | 23.7 | 108.1 | ok |
| exact-raster-cog (P) | 79.11 | 0.775 [0.754, 0.780] | 8.182 [7.861, 8.434] | 8.021 [7.787, 8.223] | 262.6 | 337.4 | ok |
| gdal-feature-cog (P) | 14.58 | 0.142 [0.139, 0.147] | 1.510 [1.474, 1.605] | 1.481 [1.452, 1.515] | 24.1 | 111.1 | ok |
| gdal-raster-cog (P) | 89.63 | 0.869 [0.851, 0.895] | 9.282 [9.009, 9.564] | 9.069 [8.875, 9.168] | 231.7 | 308.2 | ok |
| terrio-cog (P) | 10.56 | 0.103 [0.100, 0.104] | 1.068 [1.034, 1.135] | 1.070 [1.007, 1.111] | 18.8 | 79.9 | ok |
| cogzilla-cog (P) | 50.92 | 0.491 [0.478, 0.504] | 5.207 [5.018, 5.350] | 5.124 [4.960, 5.169] | 59.3 | 289.8 | ok |
| prefix-direct-cog (P) | 15.63 | 0.150 [0.147, 0.159] | 1.618 [1.544, 1.659] | 1.568 [1.543, 1.621] | 27.9 | 279.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 772.99 | 21.15 | skarve | 9 | 9 | 436.91 |
| skarve-skv | 772.99 | 21.15 | prefix-direct | 33 | none | -448.66 |
| prefix-map | 777.03 | 285.43 | skarve | 8 | 8 | 506.22 |
| prefix-map | 777.03 | 285.43 | prefix-direct | 27 | none | -379.35 |
| skarve-cog | 446.51 | 20.56 | skarve | 5 | 5 | 761.03 |
| skarve-cog | 446.51 | 20.56 | prefix-direct | 19 | none | -124.53 |
| exact-feature-cog | 446.51 | 20.56 | skarve | 6 | 6 | 690.31 |
| exact-feature-cog | 446.51 | 20.56 | prefix-direct | 24 | none | -195.26 |
| exact-feature-cog | 446.51 | 20.56 | exact-feature | 20 | none | -137.87 |
| exact-raster-cog | 446.51 | 20.56 | skarve | 19 | none | -139.34 |
| exact-raster-cog | 446.51 | 20.56 | prefix-direct | no finite | none | -1,024.91 |
| exact-raster-cog | 446.51 | 20.56 | exact-raster | 116 | none | -402.38 |
| gdal-feature-cog | 446.51 | 20.56 | skarve | 6 | 6 | 697.94 |
| gdal-feature-cog | 446.51 | 20.56 | prefix-direct | 24 | none | -187.63 |
| gdal-feature-cog | 446.51 | 20.56 | gdal-feature | 20 | none | -125.92 |
| gdal-raster-cog | 446.51 | 20.56 | skarve | 33 | none | -275.91 |
| gdal-raster-cog | 446.51 | 20.56 | prefix-direct | no finite | none | -1,161.47 |
| gdal-raster-cog | 446.51 | 20.56 | gdal-raster | no finite | none | -449.99 |
| terrio-cog | 446.51 | 20.56 | skarve | 5 | 5 | 752.41 |
| terrio-cog | 446.51 | 20.56 | prefix-direct | 20 | none | -133.15 |
| terrio-cog | 446.51 | 20.56 | terrio | 11 | 10 | 139.70 |
| cogzilla-cog | 446.51 | 20.56 | skarve | 9 | 9 | 231.87 |
| cogzilla-cog | 446.51 | 20.56 | prefix-direct | no finite | none | -653.70 |
| cogzilla-cog | 446.51 | 20.56 | cogzilla | 20 | none | -132.75 |
| prefix-direct-cog | 446.51 | 20.56 | skarve | 6 | 6 | 687.03 |
| prefix-direct-cog | 446.51 | 20.56 | prefix-direct | 25 | none | -198.54 |

### cri_stores · San José · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 59.98 | — | 5.180 [5.068, 5.458] | 5.798 [5.676, 6.002] | 114.1 | 124.7 | ok |
| skarve-skv (P) | 11.49 | 0.193 [0.183, 0.197] | — | 1.113 [1.062, 1.183] | 24.6 | 59.5 | ok |
| exact-feature | 118.58 | 1.985 [1.929, 2.007] | 10.240 [9.913, 10.799] | 11.516 [11.208, 11.781] | 118.7 | 142.3 | ok |
| exact-raster | 131.39 | 2.188 [2.144, 2.232] | 11.484 [10.954, 12.121] | 12.771 [12.597, 12.953] | 314.6 | 445.8 | ok |
| gdal-feature | 104.81 | 1.740 [1.720, 1.781] | 9.029 [8.788, 9.445] | 10.087 [9.996, 10.327] | 104.3 | 158.6 | ok |
| gdal-raster | 127.36 | 2.104 [2.056, 2.141] | 11.089 [10.423, 11.308] | 12.249 [11.913, 12.612] | 261.5 | 321.5 | ok |
| terrio | 65.51 | 1.095 [1.086, 1.103] | 5.645 [5.486, 5.928] | 6.347 [6.203, 6.468] | 107.6 | 137.1 | ok |
| cogzilla | 209.88 | 3.498 [3.312, 3.546] | 18.105 [17.467, 18.533] | 20.319 [19.762, 20.740] | 210.1 | 287.6 | ok |
| prefix-direct | 49.90 | 0.838 [0.810, 0.851] | 4.345 [4.173, 4.517] | 4.859 [4.724, 4.942] | 73.5 | 327.8 | ok |
| prefix-map (P) | 22.76 | 0.377 [0.353, 0.387] | 1.960 [1.859, 2.037] | 2.172 [2.130, 2.222] | 22.8 | 289.6 | ok |
| skarve-cog (P) | 10.37 | 0.172 [0.167, 0.176] | 0.898 [0.846, 0.942] | — | 21.6 | 59.7 | ok |
| exact-feature-cog (P) | 75.17 | 1.249 [1.194, 1.260] | 6.474 [6.232, 6.638] | 7.252 [7.078, 7.467] | 75.4 | 98.1 | ok |
| exact-raster-cog (P) | 128.27 | 2.138 [2.050, 2.172] | 11.073 [10.610, 11.426] | 12.527 [12.127, 12.750] | 311.4 | 333.1 | ok |
| gdal-feature-cog (P) | 61.42 | 1.024 [0.988, 1.060] | 5.370 [5.210, 5.486] | 5.940 [5.893, 6.073] | 61.8 | 98.5 | ok |
| gdal-raster-cog (P) | 126.66 | 2.111 [2.024, 2.157] | 10.866 [10.642, 11.437] | 12.285 [11.870, 12.585] | 267.3 | 305.4 | ok |
| terrio-cog (P) | 19.42 | 0.328 [0.305, 0.331] | 1.693 [1.623, 1.732] | 1.895 [1.839, 1.920] | 62.1 | 81.1 | ok |
| cogzilla-cog (P) | 160.28 | 2.669 [2.573, 2.702] | 13.922 [13.387, 14.277] | 15.506 [14.993, 15.804] | 160.5 | 245.5 | ok |
| prefix-direct-cog (P) | 25.74 | 0.425 [0.404, 0.435] | 2.202 [2.096, 2.312] | 2.445 [2.342, 2.546] | 28.5 | 291.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 772.99 | 21.15 | skarve | 16 | none | -135.79 |
| skarve-skv | 772.99 | 21.15 | prefix-direct | 21 | none | -268.89 |
| prefix-map | 777.03 | 285.43 | skarve | 21 | none | -280.01 |
| prefix-map | 777.03 | 285.43 | prefix-direct | 29 | none | -413.10 |
| skarve-cog | 446.51 | 20.56 | skarve | 9 | 9 | 206.57 |
| skarve-cog | 446.51 | 20.56 | prefix-direct | 12 | 12 | 73.47 |
| exact-feature-cog | 446.51 | 20.56 | skarve | no finite | none | -632.13 |
| exact-feature-cog | 446.51 | 20.56 | prefix-direct | no finite | none | -765.23 |
| exact-feature-cog | 446.51 | 20.56 | exact-feature | 11 | 11 | 131.32 |
| exact-raster-cog | 446.51 | 20.56 | skarve | no finite | none | -1,328.61 |
| exact-raster-cog | 446.51 | 20.56 | prefix-direct | no finite | none | -1,461.71 |
| exact-raster-cog | 446.51 | 20.56 | exact-raster | 143 | none | -397.15 |
| gdal-feature-cog | 446.51 | 20.56 | skarve | no finite | none | -461.33 |
| gdal-feature-cog | 446.51 | 20.56 | prefix-direct | no finite | none | -594.43 |
| gdal-feature-cog | 446.51 | 20.56 | gdal-feature | 11 | 10 | 127.15 |
| gdal-raster-cog | 446.51 | 20.56 | skarve | no finite | none | -1,307.40 |
| gdal-raster-cog | 446.51 | 20.56 | prefix-direct | no finite | none | -1,440.50 |
| gdal-raster-cog | 446.51 | 20.56 | gdal-raster | 640 | none | -442.31 |
| terrio-cog | 446.51 | 20.56 | skarve | 12 | 11 | 87.90 |
| terrio-cog | 446.51 | 20.56 | prefix-direct | 15 | none | -45.20 |
| terrio-cog | 446.51 | 20.56 | terrio | 10 | 10 | 156.82 |
| cogzilla-cog | 446.51 | 20.56 | skarve | no finite | none | -1,743.57 |
| cogzilla-cog | 446.51 | 20.56 | prefix-direct | no finite | none | -1,876.66 |
| cogzilla-cog | 446.51 | 20.56 | cogzilla | 10 | 10 | 191.91 |
| prefix-direct-cog | 446.51 | 20.56 | skarve | 14 | 13 | 11.57 |
| prefix-direct-cog | 446.51 | 20.56 | prefix-direct | 19 | none | -121.53 |

### lka_three · Kandy · 3 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 79.55 | — | 23.909 [23.493, 24.159] | 23.810 [23.278, 24.688] | 79.6 | 70.5 | ok |
| skarve-skv (P) | 3.33 | 0.042 [0.041, 0.043] | — | 0.996 [0.980, 1.057] | 3.6 | 50.9 | ok |
| exact-feature | 21.49 | 0.270 [0.265, 0.285] | 6.497 [6.362, 6.765] | 6.468 [6.237, 6.630] | 39.0 | 117.6 | ok |
| exact-raster | 53.84 | 0.671 [0.662, 0.687] | 16.160 [15.700, 16.542] | 16.283 [15.626, 16.655] | 188.3 | 200.0 | ok |
| gdal-feature | 21.38 | 0.271 [0.263, 0.294] | 6.411 [6.316, 7.021] | 6.451 [6.189, 6.938] | 38.9 | 117.0 | ok |
| gdal-raster | 99.13 | 1.251 [1.221, 1.268] | 29.874 [29.218, 30.326] | 29.809 [29.071, 30.466] | 267.6 | 335.1 | ok |
| terrio | 35.04 | 0.440 [0.428, 0.450] | 10.516 [10.151, 10.912] | 10.572 [9.990, 10.909] | 36.2 | 105.5 | ok |
| cogzilla | 27.99 | 0.353 [0.339, 0.411] | 8.314 [8.158, 9.821] | 8.547 [8.020, 9.701] | 49.9 | 290.5 | ok |
| prefix-direct | 21.79 | 0.276 [0.270, 0.284] | 6.640 [6.448, 6.889] | 6.610 [6.341, 6.848] | 38.5 | 285.0 | ok |
| prefix-map (P) | 3.79 | 0.048 [0.047, 0.050] | 1.154 [1.107, 1.181] | 1.144 [1.118, 1.196] | 3.8 | 247.4 | ok |
| skarve-cog (P) | 3.31 | 0.042 [0.041, 0.043] | 1.005 [0.946, 1.020] | — | 3.6 | 50.8 | ok |
| exact-feature-cog (P) | 4.18 | 0.053 [0.051, 0.055] | 1.259 [1.181, 1.321] | 1.253 [1.194, 1.333] | 4.8 | 93.3 | ok |
| exact-raster-cog (P) | 33.83 | 0.428 [0.419, 0.431] | 10.166 [9.994, 10.423] | 10.104 [9.955, 10.376] | 121.5 | 142.5 | ok |
| gdal-feature-cog (P) | 4.26 | 0.054 [0.052, 0.055] | 1.287 [1.224, 1.297] | 1.271 [1.238, 1.325] | 4.9 | 94.0 | ok |
| gdal-raster-cog (P) | 106.03 | 1.338 [1.321, 1.361] | 32.003 [31.147, 32.756] | 31.774 [31.262, 32.888] | 321.4 | 249.5 | ok |
| terrio-cog (P) | 3.36 | 0.042 [0.042, 0.044] | 1.023 [0.983, 1.051] | 1.012 [0.980, 1.047] | 4.4 | 69.7 | ok |
| cogzilla-cog (P) | 5.32 | 0.067 [0.064, 0.069] | 1.585 [1.524, 1.603] | 1.585 [1.523, 1.679] | 6.3 | 245.8 | ok |
| prefix-direct-cog (P) | 5.45 | 0.069 [0.066, 0.071] | 1.595 [1.555, 1.694] | 1.652 [1.544, 1.730] | 6.3 | 261.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 679.31 | 26.58 | skarve | 9 | 9 | 310.44 |
| skarve-skv | 679.31 | 26.58 | gdal-feature | 38 | none | -432.80 |
| prefix-map | 329.70 | 95.99 | skarve | 5 | 5 | 653.69 |
| prefix-map | 329.70 | 95.99 | gdal-feature | 19 | none | -89.55 |
| prefix-map | 329.70 | 95.99 | prefix-direct | 19 | none | -91.36 |
| skarve-cog | 294.03 | 26.44 | skarve | 4 | 4 | 696.12 |
| skarve-cog | 294.03 | 26.44 | gdal-feature | 17 | none | -47.11 |
| exact-feature-cog | 294.03 | 26.44 | skarve | 4 | 4 | 684.86 |
| exact-feature-cog | 294.03 | 26.44 | gdal-feature | 18 | none | -58.37 |
| exact-feature-cog | 294.03 | 26.44 | exact-feature | 17 | none | -61.95 |
| exact-raster-cog | 294.03 | 26.44 | skarve | 7 | 7 | 299.53 |
| exact-raster-cog | 294.03 | 26.44 | gdal-feature | no finite | none | -443.70 |
| exact-raster-cog | 294.03 | 26.44 | exact-raster | 15 | none | -36.75 |
| gdal-feature-cog | 294.03 | 26.44 | skarve | 4 | 4 | 683.76 |
| gdal-feature-cog | 294.03 | 26.44 | gdal-feature | 18 | none | -59.48 |
| gdal-raster-cog | 294.03 | 26.44 | skarve | no finite | none | -650.05 |
| gdal-raster-cog | 294.03 | 26.44 | gdal-feature | no finite | none | -1,393.28 |
| gdal-raster-cog | 294.03 | 26.44 | gdal-raster | no finite | none | -386.33 |
| terrio-cog | 294.03 | 26.44 | skarve | 4 | 4 | 694.85 |
| terrio-cog | 294.03 | 26.44 | gdal-feature | 17 | none | -48.38 |
| terrio-cog | 294.03 | 26.44 | terrio | 10 | 10 | 117.53 |
| cogzilla-cog | 294.03 | 26.44 | skarve | 4 | 4 | 671.12 |
| cogzilla-cog | 294.03 | 26.44 | gdal-feature | 19 | none | -72.11 |
| cogzilla-cog | 294.03 | 26.44 | cogzilla | 13 | 13 | 19.56 |
| prefix-direct-cog | 294.03 | 26.44 | skarve | 4 | 4 | 668.58 |
| prefix-direct-cog | 294.03 | 26.44 | gdal-feature | 19 | none | -74.65 |
| prefix-direct-cog | 294.03 | 26.44 | prefix-direct | 18 | none | -76.46 |

### lka_thirty · Kandy · 30 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 79.51 | — | 8.503 [8.397, 8.594] | 8.334 [7.953, 8.448] | 79.7 | 70.4 | ok |
| skarve-skv (P) | 9.35 | 0.118 [0.116, 0.119] | — | 0.978 [0.937, 0.994] | 9.6 | 50.8 | ok |
| exact-feature | 29.70 | 0.373 [0.361, 0.396] | 3.186 [3.086, 3.329] | 3.139 [2.982, 3.266] | 47.4 | 135.9 | ok |
| exact-raster | 61.01 | 0.777 [0.758, 0.783] | 6.561 [6.416, 6.667] | 6.374 [6.146, 6.530] | 193.7 | 197.8 | ok |
| gdal-feature | 29.28 | 0.371 [0.364, 0.384] | 3.155 [3.079, 3.275] | 3.065 [2.975, 3.154] | 47.0 | 132.3 | ok |
| gdal-raster | 106.11 | 1.345 [1.306, 1.379] | 11.425 [11.228, 11.717] | 11.008 [10.781, 11.502] | 275.7 | 334.6 | ok |
| terrio | 38.73 | 0.495 [0.472, 0.516] | 4.177 [4.050, 4.318] | 4.008 [3.942, 4.190] | 41.0 | 110.2 | ok |
| cogzilla | 65.68 | 0.826 [0.817, 0.846] | 7.027 [6.912, 7.196] | 6.926 [6.693, 6.971] | 87.1 | 334.8 | ok |
| prefix-direct | 28.44 | 0.358 [0.351, 0.375] | 3.045 [2.988, 3.101] | 2.968 [2.903, 3.060] | 46.1 | 301.2 | ok |
| prefix-map (P) | 4.06 | 0.052 [0.048, 0.053] | 0.436 [0.418, 0.448] | 0.424 [0.394, 0.439] | 4.1 | 259.8 | ok |
| skarve-cog (P) | 9.59 | 0.120 [0.118, 0.126] | 1.023 [1.006, 1.067] | — | 9.7 | 53.6 | ok |
| exact-feature-cog (P) | 14.19 | 0.181 [0.175, 0.184] | 1.518 [1.472, 1.594] | 1.483 [1.434, 1.553] | 20.5 | 105.5 | ok |
| exact-raster-cog (P) | 41.60 | 0.525 [0.514, 0.538] | 4.458 [4.382, 4.492] | 4.378 [4.191, 4.433] | 129.3 | 148.8 | ok |
| gdal-feature-cog (P) | 13.91 | 0.174 [0.169, 0.187] | 1.487 [1.440, 1.593] | 1.449 [1.399, 1.528] | 20.8 | 108.8 | ok |
| gdal-raster-cog (P) | 113.42 | 1.426 [1.392, 1.459] | 12.105 [11.935, 12.424] | 11.792 [11.456, 12.226] | 325.2 | 254.6 | ok |
| terrio-cog (P) | 9.90 | 0.124 [0.119, 0.129] | 1.040 [1.035, 1.080] | 1.030 [0.995, 1.061] | 18.5 | 80.4 | ok |
| cogzilla-cog (P) | 45.80 | 0.576 [0.559, 0.583] | 4.872 [4.732, 4.966] | 4.720 [4.597, 4.867] | 51.6 | 286.5 | ok |
| prefix-direct-cog (P) | 14.09 | 0.178 [0.173, 0.184] | 1.515 [1.462, 1.555] | 1.469 [1.436, 1.492] | 22.8 | 276.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 679.31 | 26.58 | skarve | 10 | 10 | 232.63 |
| skarve-skv | 679.31 | 26.58 | prefix-direct | 36 | none | -423.22 |
| prefix-map | 329.70 | 95.99 | skarve | 5 | 5 | 651.59 |
| prefix-map | 329.70 | 95.99 | prefix-direct | 14 | none | -4.26 |
| skarve-cog | 294.03 | 26.44 | skarve | 5 | 5 | 614.48 |
| skarve-cog | 294.03 | 26.44 | prefix-direct | 16 | none | -41.37 |
| exact-feature-cog | 294.03 | 26.44 | skarve | 5 | 5 | 552.92 |
| exact-feature-cog | 294.03 | 26.44 | prefix-direct | 21 | none | -102.93 |
| exact-feature-cog | 294.03 | 26.44 | exact-feature | 19 | none | -84.86 |
| exact-raster-cog | 294.03 | 26.44 | skarve | 8 | 8 | 197.92 |
| exact-raster-cog | 294.03 | 26.44 | prefix-direct | no finite | none | -457.93 |
| exact-raster-cog | 294.03 | 26.44 | exact-raster | 16 | none | -38.99 |
| gdal-feature-cog | 294.03 | 26.44 | skarve | 5 | 5 | 554.75 |
| gdal-feature-cog | 294.03 | 26.44 | prefix-direct | 21 | none | -101.10 |
| gdal-feature-cog | 294.03 | 26.44 | gdal-feature | 20 | none | -80.19 |
| gdal-raster-cog | 294.03 | 26.44 | skarve | no finite | none | -735.55 |
| gdal-raster-cog | 294.03 | 26.44 | prefix-direct | no finite | none | -1,391.41 |
| gdal-raster-cog | 294.03 | 26.44 | gdal-raster | no finite | none | -371.16 |
| terrio-cog | 294.03 | 26.44 | skarve | 5 | 5 | 611.05 |
| terrio-cog | 294.03 | 26.44 | prefix-direct | 16 | none | -44.81 |
| terrio-cog | 294.03 | 26.44 | terrio | 11 | 11 | 86.23 |
| cogzilla-cog | 294.03 | 26.44 | skarve | 9 | 9 | 143.19 |
| cogzilla-cog | 294.03 | 26.44 | prefix-direct | no finite | none | -512.67 |
| cogzilla-cog | 294.03 | 26.44 | cogzilla | 15 | none | -29.49 |
| prefix-direct-cog | 294.03 | 26.44 | skarve | 5 | 5 | 555.53 |
| prefix-direct-cog | 294.03 | 26.44 | prefix-direct | 21 | none | -100.32 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.21 | — | 5.291 [4.837, 7.550] | 5.575 [5.362, 8.541] | 223.4 | 113.3 | ok |
| skarve-skv (P) | 11.95 | 0.189 [0.132, 0.207] | — | 1.063 [1.024, 1.154] | 25.8 | 59.6 | ok |
| exact-feature | 104.09 | 1.676 [1.119, 1.752] | 8.726 [7.996, 8.964] | 9.343 [9.035, 9.448] | 104.2 | 123.8 | ok |
| exact-raster | 112.57 | 1.819 [1.195, 1.853] | 9.456 [8.685, 9.682] | 10.024 [9.574, 10.332] | 248.1 | 201.9 | ok |
| gdal-feature | 95.31 | 1.529 [1.003, 1.559] | 7.912 [7.275, 8.205] | 8.397 [7.810, 8.857] | 95.0 | 133.6 | ok |
| gdal-raster | 147.29 | 2.390 [1.535, 2.427] | 12.252 [11.425, 12.658] | 13.155 [12.303, 13.319] | 319.2 | 330.5 | ok |
| terrio | 48.71 | 0.795 [0.513, 0.814] | 4.072 [3.752, 4.169] | 4.331 [4.217, 4.464] | 91.1 | 113.6 | ok |
| cogzilla | 192.00 | 3.074 [2.003, 3.154] | 16.087 [14.803, 16.403] | 17.224 [16.014, 17.465] | 192.3 | 274.8 | ok |
| prefix-direct | 40.53 | 0.649 [0.430, 0.675] | 3.413 [3.148, 3.571] | 3.615 [3.495, 3.764] | 57.4 | 325.1 | ok |
| prefix-map (P) | 22.52 | 0.362 [0.233, 0.371] | 1.884 [1.732, 1.976] | 2.004 [1.843, 2.077] | 22.5 | 281.8 | ok |
| skarve-cog (P) | 11.16 | 0.179 [0.117, 0.186] | 0.940 [0.866, 0.977] | — | 23.8 | 60.1 | ok |
| exact-feature-cog (P) | 77.05 | 1.235 [0.812, 1.262] | 6.509 [6.006, 6.657] | 6.840 [6.432, 7.002] | 79.1 | 98.5 | ok |
| exact-raster-cog (P) | 92.68 | 1.473 [0.978, 1.523] | 7.734 [7.153, 8.015] | 8.218 [7.782, 8.388] | 180.8 | 144.3 | ok |
| gdal-feature-cog (P) | 63.60 | 1.022 [0.669, 1.057] | 5.352 [4.823, 5.529] | 5.716 [5.358, 5.789] | 65.8 | 98.1 | ok |
| gdal-raster-cog (P) | 153.53 | 2.469 [1.621, 2.493] | 12.905 [11.878, 13.213] | 13.629 [13.013, 13.908] | 369.7 | 251.1 | ok |
| terrio-cog (P) | 19.65 | 0.315 [0.212, 0.321] | 1.649 [1.532, 1.708] | 1.757 [1.639, 1.807] | 64.1 | 83.0 | ok |
| cogzilla-cog (P) | 155.21 | 2.496 [1.632, 2.534] | 13.105 [12.026, 13.370] | 13.798 [12.946, 14.105] | 157.0 | 250.2 | ok |
| prefix-direct-cog (P) | 26.24 | 0.423 [0.275, 0.437] | 2.219 [2.018, 2.301] | 2.364 [2.233, 2.398] | 30.1 | 292.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 679.31 | 26.58 | skarve | 14 | 12 | 97.00 |
| skarve-skv | 679.31 | 26.58 | prefix-direct | 24 | none | -298.24 |
| prefix-map | 329.70 | 95.99 | skarve | 9 | 7 | 315.91 |
| prefix-map | 329.70 | 95.99 | prefix-direct | 19 | none | -79.33 |
| skarve-cog | 294.03 | 26.44 | skarve | 6 | 6 | 493.58 |
| skarve-cog | 294.03 | 26.44 | prefix-direct | 11 | 10 | 98.35 |
| exact-feature-cog | 294.03 | 26.44 | skarve | no finite | none | -360.75 |
| exact-feature-cog | 294.03 | 26.44 | prefix-direct | no finite | none | -755.99 |
| exact-feature-cog | 294.03 | 26.44 | exact-feature | 11 | 11 | 71.03 |
| exact-raster-cog | 294.03 | 26.44 | skarve | no finite | none | -562.28 |
| exact-raster-cog | 294.03 | 26.44 | prefix-direct | no finite | none | -957.52 |
| exact-raster-cog | 294.03 | 26.44 | exact-raster | 15 | none | -31.92 |
| gdal-feature-cog | 294.03 | 26.44 | skarve | no finite | none | -185.63 |
| gdal-feature-cog | 294.03 | 26.44 | prefix-direct | no finite | none | -580.87 |
| gdal-feature-cog | 294.03 | 26.44 | gdal-feature | 10 | 10 | 119.12 |
| gdal-raster-cog | 294.03 | 26.44 | skarve | no finite | none | -1,352.80 |
| gdal-raster-cog | 294.03 | 26.44 | prefix-direct | no finite | none | -1,748.04 |
| gdal-raster-cog | 294.03 | 26.44 | gdal-raster | no finite | none | -372.99 |
| terrio-cog | 294.03 | 26.44 | skarve | 7 | 6 | 385.56 |
| terrio-cog | 294.03 | 26.44 | prefix-direct | 15 | none | -9.67 |
| terrio-cog | 294.03 | 26.44 | terrio | 11 | 10 | 90.31 |
| cogzilla-cog | 294.03 | 26.44 | skarve | no finite | none | -1,374.98 |
| cogzilla-cog | 294.03 | 26.44 | prefix-direct | no finite | none | -1,770.22 |
| cogzilla-cog | 294.03 | 26.44 | cogzilla | 8 | 9 | 185.71 |
| prefix-direct-cog | 294.03 | 26.44 | skarve | 9 | 7 | 298.67 |
| prefix-direct-cog | 294.03 | 26.44 | prefix-direct | 21 | none | -96.56 |

### mwi_three · Lilongwe · 3 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.60 | — | 14.033 [13.522, 15.154] | 14.175 [13.574, 14.995] | 36.9 | 62.1 | ok |
| skarve-skv (P) | 2.60 | 0.071 [0.066, 0.074] | — | 1.005 [0.939, 1.084] | 2.9 | 50.6 | ok |
| exact-feature | 20.26 | 0.552 [0.548, 0.566] | 7.830 [7.452, 8.395] | 7.803 [7.708, 8.213] | 20.3 | 103.1 | ok |
| exact-raster | 87.26 | 2.428 [2.346, 2.683] | 35.488 [33.750, 36.399] | 34.071 [33.818, 36.348] | 324.2 | 419.1 | ok |
| gdal-feature | 20.39 | 0.554 [0.548, 0.574] | 7.929 [7.617, 8.351] | 7.943 [7.657, 8.224] | 20.4 | 103.0 | ok |
| gdal-raster | 91.27 | 2.480 [2.395, 2.565] | 35.527 [33.552, 36.116] | 34.973 [33.889, 37.093] | 211.9 | 331.1 | ok |
| terrio | 19.80 | 0.545 [0.528, 0.551] | 7.587 [7.306, 8.224] | 7.723 [7.147, 8.057] | 20.7 | 90.1 | ok |
| cogzilla | 22.28 | 0.608 [0.604, 0.616] | 8.709 [8.313, 9.220] | 8.700 [8.282, 9.173] | 22.5 | 262.3 | ok |
| prefix-direct | 20.95 | 0.570 [0.554, 0.585] | 8.189 [7.873, 8.525] | 8.033 [7.672, 8.746] | 21.0 | 270.6 | ok |
| prefix-map (P) | 3.93 | 0.107 [0.105, 0.113] | 1.580 [1.445, 1.660] | 1.536 [1.484, 1.605] | 3.9 | 247.6 | ok |
| skarve-cog (P) | 2.57 | 0.071 [0.067, 0.074] | 0.995 [0.922, 1.065] | — | 2.8 | 50.5 | ok |
| exact-feature-cog (P) | 4.00 | 0.110 [0.105, 0.112] | 1.528 [1.445, 1.672] | 1.554 [1.442, 1.637] | 4.0 | 92.1 | ok |
| exact-raster-cog (P) | 69.32 | 1.888 [1.856, 1.931] | 26.393 [25.616, 28.687] | 27.365 [25.201, 28.433] | 254.9 | 334.6 | ok |
| gdal-feature-cog (P) | 4.00 | 0.109 [0.106, 0.112] | 1.547 [1.426, 1.691] | 1.563 [1.434, 1.650] | 4.0 | 91.5 | ok |
| gdal-raster-cog (P) | 85.85 | 2.323 [2.286, 2.403] | 32.777 [30.968, 35.537] | 33.599 [31.027, 34.943] | 231.8 | 313.3 | ok |
| terrio-cog (P) | 2.69 | 0.074 [0.069, 0.077] | 1.057 [0.961, 1.155] | 1.044 [0.971, 1.169] | 3.6 | 69.1 | ok |
| cogzilla-cog (P) | 5.06 | 0.140 [0.131, 0.142] | 1.989 [1.786, 2.089] | 1.978 [1.804, 2.109] | 5.3 | 243.8 | ok |
| prefix-direct-cog (P) | 5.22 | 0.143 [0.137, 0.147] | 2.009 [1.922, 2.226] | 2.054 [1.978, 2.120] | 5.2 | 259.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,116.98 | 36.79 | skarve | 33 | none | -673.31 |
| skarve-skv | 1,116.98 | 36.79 | terrio | 65 | none | -891.69 |
| prefix-map | 795.75 | 276.70 | skarve | 25 | none | -370.39 |
| prefix-map | 795.75 | 276.70 | terrio | 51 | none | -588.77 |
| prefix-map | 795.75 | 276.70 | prefix-direct | 47 | none | -572.74 |
| skarve-cog | 549.94 | 36.33 | skarve | 17 | none | -106.53 |
| skarve-cog | 549.94 | 36.33 | terrio | 32 | none | -324.91 |
| exact-feature-cog | 549.94 | 36.33 | skarve | 17 | none | -124.30 |
| exact-feature-cog | 549.94 | 36.33 | terrio | 35 | none | -342.68 |
| exact-feature-cog | 549.94 | 36.33 | exact-feature | 34 | none | -333.21 |
| exact-raster-cog | 549.94 | 36.33 | skarve | no finite | none | -975.93 |
| exact-raster-cog | 549.94 | 36.33 | terrio | no finite | none | -1,194.31 |
| exact-raster-cog | 549.94 | 36.33 | exact-raster | 31 | none | -257.23 |
| gdal-feature-cog | 549.94 | 36.33 | skarve | 17 | none | -124.42 |
| gdal-feature-cog | 549.94 | 36.33 | terrio | 35 | none | -342.80 |
| gdal-feature-cog | 549.94 | 36.33 | gdal-feature | 34 | none | -333.22 |
| gdal-raster-cog | 549.94 | 36.33 | skarve | no finite | none | -1,182.67 |
| gdal-raster-cog | 549.94 | 36.33 | terrio | no finite | none | -1,401.05 |
| gdal-raster-cog | 549.94 | 36.33 | gdal-raster | 102 | none | -475.98 |
| terrio-cog | 549.94 | 36.33 | skarve | 17 | none | -110.98 |
| terrio-cog | 549.94 | 36.33 | terrio | 33 | none | -329.36 |
| cogzilla-cog | 549.94 | 36.33 | skarve | 18 | none | -137.86 |
| cogzilla-cog | 549.94 | 36.33 | terrio | 38 | none | -356.24 |
| cogzilla-cog | 549.94 | 36.33 | cogzilla | 32 | none | -318.49 |
| prefix-direct-cog | 549.94 | 36.33 | skarve | 18 | none | -141.57 |
| prefix-direct-cog | 549.94 | 36.33 | terrio | 38 | none | -359.95 |
| prefix-direct-cog | 549.94 | 36.33 | prefix-direct | 35 | none | -343.93 |

### mwi_thirty · Lilongwe · 30 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 80.45 | — | 9.052 [8.867, 9.185] | 8.793 [8.684, 9.143] | 80.7 | 74.3 | ok |
| skarve-skv (P) | 8.82 | 0.110 [0.109, 0.113] | — | 0.967 [0.960, 1.010] | 9.1 | 51.1 | ok |
| exact-feature | 30.45 | 0.377 [0.372, 0.386] | 3.424 [3.331, 3.508] | 3.391 [3.228, 3.581] | 48.2 | 123.0 | ok |
| exact-raster | 101.12 | 1.256 [1.181, 1.336] | 11.369 [10.740, 12.054] | 11.054 [10.644, 11.974] | 331.7 | 408.4 | ok |
| gdal-feature | 30.00 | 0.373 [0.369, 0.378] | 3.408 [3.320, 3.467] | 3.325 [3.221, 3.426] | 48.1 | 126.3 | ok |
| gdal-raster | 99.18 | 1.228 [1.169, 1.262] | 10.888 [10.438, 11.482] | 10.863 [10.248, 11.420] | 224.0 | 336.2 | ok |
| terrio | 42.55 | 0.530 [0.523, 0.536] | 4.835 [4.631, 4.956] | 4.779 [4.596, 4.891] | 45.0 | 117.8 | ok |
| cogzilla | 67.90 | 0.841 [0.829, 0.851] | 7.549 [7.494, 7.701] | 7.450 [7.232, 7.875] | 89.5 | 349.4 | ok |
| prefix-direct | 26.79 | 0.331 [0.329, 0.351] | 3.004 [2.919, 3.203] | 3.060 [2.845, 3.124] | 44.4 | 311.5 | ok |
| prefix-map (P) | 4.18 | 0.052 [0.051, 0.053] | 0.472 [0.451, 0.482] | 0.458 [0.447, 0.478] | 4.2 | 265.7 | ok |
| skarve-cog (P) | 9.12 | 0.114 [0.109, 0.115] | 1.035 [0.990, 1.042] | — | 9.4 | 53.4 | ok |
| exact-feature-cog (P) | 14.27 | 0.178 [0.175, 0.187] | 1.617 [1.588, 1.661] | 1.589 [1.524, 1.739] | 20.9 | 105.7 | ok |
| exact-raster-cog (P) | 80.15 | 0.994 [0.982, 1.008] | 8.989 [8.845, 9.159] | 8.854 [8.608, 9.247] | 273.1 | 340.8 | ok |
| gdal-feature-cog (P) | 14.11 | 0.175 [0.173, 0.177] | 1.582 [1.567, 1.625] | 1.549 [1.522, 1.633] | 21.5 | 109.9 | ok |
| gdal-raster-cog (P) | 93.07 | 1.158 [1.133, 1.182] | 10.353 [10.173, 10.687] | 10.264 [9.806, 10.626] | 240.3 | 316.6 | ok |
| terrio-cog (P) | 10.20 | 0.127 [0.122, 0.128] | 1.126 [1.101, 1.184] | 1.119 [1.063, 1.181] | 18.7 | 80.6 | ok |
| cogzilla-cog (P) | 46.53 | 0.578 [0.567, 0.592] | 5.254 [5.056, 5.440] | 5.133 [4.951, 5.402] | 53.0 | 288.1 | ok |
| prefix-direct-cog (P) | 14.81 | 0.185 [0.180, 0.187] | 1.676 [1.596, 1.736] | 1.637 [1.585, 1.696] | 24.7 | 277.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,116.98 | 36.79 | skarve | 16 | none | -185.41 |
| skarve-skv | 1,116.98 | 36.79 | prefix-direct | 63 | none | -878.27 |
| prefix-map | 795.75 | 276.70 | skarve | 11 | 11 | 197.51 |
| prefix-map | 795.75 | 276.70 | prefix-direct | 36 | none | -495.35 |
| skarve-cog | 549.94 | 36.33 | skarve | 8 | 8 | 379.71 |
| skarve-cog | 549.94 | 36.33 | prefix-direct | 32 | none | -313.14 |
| exact-feature-cog | 549.94 | 36.33 | skarve | 9 | 9 | 305.57 |
| exact-feature-cog | 549.94 | 36.33 | prefix-direct | 44 | none | -387.28 |
| exact-feature-cog | 549.94 | 36.33 | exact-feature | 34 | none | -334.46 |
| exact-raster-cog | 549.94 | 36.33 | skarve | 1791 | none | -551.58 |
| exact-raster-cog | 549.94 | 36.33 | prefix-direct | no finite | none | -1,244.44 |
| exact-raster-cog | 549.94 | 36.33 | exact-raster | 27 | none | -280.81 |
| gdal-feature-cog | 549.94 | 36.33 | skarve | 9 | 9 | 310.34 |
| gdal-feature-cog | 549.94 | 36.33 | prefix-direct | 44 | none | -382.51 |
| gdal-feature-cog | 549.94 | 36.33 | gdal-feature | 35 | none | -338.65 |
| gdal-raster-cog | 549.94 | 36.33 | skarve | no finite | none | -710.38 |
| gdal-raster-cog | 549.94 | 36.33 | prefix-direct | no finite | none | -1,403.24 |
| gdal-raster-cog | 549.94 | 36.33 | gdal-raster | 91 | none | -478.32 |
| terrio-cog | 549.94 | 36.33 | skarve | 8 | 8 | 366.19 |
| terrio-cog | 549.94 | 36.33 | prefix-direct | 34 | none | -326.67 |
| terrio-cog | 549.94 | 36.33 | terrio | 17 | none | -122.64 |
| cogzilla-cog | 549.94 | 36.33 | skarve | 17 | none | -110.89 |
| cogzilla-cog | 549.94 | 36.33 | prefix-direct | no finite | none | -803.75 |
| cogzilla-cog | 549.94 | 36.33 | cogzilla | 26 | none | -275.03 |
| prefix-direct-cog | 549.94 | 36.33 | skarve | 9 | 9 | 304.86 |
| prefix-direct-cog | 549.94 | 36.33 | prefix-direct | 46 | none | -387.99 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 97.18 | — | 7.856 [7.276, 8.292] | 8.550 [8.157, 8.809] | 253.7 | 119.0 | ok |
| skarve-skv (P) | 12.43 | 0.127 [0.121, 0.137] | — | 1.089 [1.057, 1.165] | 26.6 | 60.2 | ok |
| exact-feature | 107.24 | 1.095 [1.077, 1.127] | 8.746 [8.057, 9.071] | 9.368 [8.790, 9.637] | 107.5 | 129.4 | ok |
| exact-raster | 153.01 | 1.569 [1.489, 1.637] | 12.075 [11.288, 12.922] | 13.144 [12.170, 13.973] | 395.9 | 410.2 | ok |
| gdal-feature | 93.09 | 0.948 [0.937, 0.978] | 7.616 [7.075, 7.773] | 8.258 [7.717, 8.429] | 92.6 | 128.9 | ok |
| gdal-raster | 142.03 | 1.436 [1.399, 1.497] | 11.325 [10.547, 11.644] | 12.204 [11.834, 12.655] | 274.8 | 334.8 | ok |
| terrio | 54.10 | 0.551 [0.537, 0.567] | 4.385 [4.123, 4.516] | 4.720 [4.440, 4.864] | 97.7 | 125.0 | ok |
| cogzilla | 198.28 | 2.022 [1.989, 2.074] | 15.792 [15.088, 16.323] | 17.341 [16.475, 17.831] | 198.6 | 275.1 | ok |
| prefix-direct | 41.55 | 0.426 [0.414, 0.439] | 3.401 [3.133, 3.467] | 3.649 [3.406, 3.774] | 58.7 | 313.6 | ok |
| prefix-map (P) | 23.40 | 0.239 [0.226, 0.244] | 1.825 [1.719, 1.978] | 1.989 [1.917, 2.074] | 23.4 | 285.7 | ok |
| skarve-cog (P) | 11.43 | 0.117 [0.114, 0.123] | 0.919 [0.859, 0.946] | — | 24.2 | 60.9 | ok |
| exact-feature-cog (P) | 79.35 | 0.819 [0.794, 0.831] | 6.466 [6.004, 6.626] | 6.963 [6.590, 7.119] | 79.9 | 98.5 | ok |
| exact-raster-cog (P) | 137.00 | 1.402 [1.369, 1.437] | 11.059 [10.507, 11.457] | 12.057 [11.334, 12.298] | 338.4 | 335.6 | ok |
| gdal-feature-cog (P) | 66.22 | 0.675 [0.661, 0.698] | 5.261 [4.989, 5.546] | 5.856 [5.410, 6.016] | 67.1 | 99.7 | ok |
| gdal-raster-cog (P) | 132.52 | 1.366 [1.321, 1.399] | 10.626 [10.107, 10.951] | 11.635 [11.097, 11.984] | 281.7 | 312.7 | ok |
| terrio-cog (P) | 20.69 | 0.214 [0.204, 0.224] | 1.665 [1.576, 1.727] | 1.816 [1.763, 1.860] | 65.9 | 83.4 | ok |
| cogzilla-cog (P) | 163.01 | 1.675 [1.652, 1.686] | 13.220 [12.514, 13.756] | 14.380 [13.498, 14.833] | 163.3 | 246.1 | ok |
| prefix-direct-cog (P) | 26.91 | 0.279 [0.269, 0.289] | 2.203 [2.052, 2.263] | 2.373 [2.240, 2.473] | 30.8 | 292.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,116.98 | 36.79 | skarve | 14 | none | -13.53 |
| skarve-skv | 1,116.98 | 36.79 | prefix-direct | 39 | none | -742.40 |
| prefix-map | 795.75 | 276.70 | skarve | 11 | 11 | 173.40 |
| prefix-map | 795.75 | 276.70 | prefix-direct | 44 | none | -555.47 |
| skarve-cog | 549.94 | 36.33 | skarve | 7 | 7 | 569.87 |
| skarve-cog | 549.94 | 36.33 | prefix-direct | 19 | none | -158.99 |
| exact-feature-cog | 549.94 | 36.33 | skarve | 31 | none | -321.17 |
| exact-feature-cog | 549.94 | 36.33 | prefix-direct | no finite | none | -1,050.03 |
| exact-feature-cog | 549.94 | 36.33 | exact-feature | 20 | none | -189.98 |
| exact-raster-cog | 549.94 | 36.33 | skarve | no finite | none | -1,060.77 |
| exact-raster-cog | 549.94 | 36.33 | prefix-direct | no finite | none | -1,789.64 |
| exact-raster-cog | 549.94 | 36.33 | exact-raster | 35 | none | -339.57 |
| gdal-feature-cog | 549.94 | 36.33 | skarve | 18 | none | -139.31 |
| gdal-feature-cog | 549.94 | 36.33 | prefix-direct | no finite | none | -868.17 |
| gdal-feature-cog | 549.94 | 36.33 | gdal-feature | 21 | none | -191.77 |
| gdal-raster-cog | 549.94 | 36.33 | skarve | no finite | none | -1,011.88 |
| gdal-raster-cog | 549.94 | 36.33 | prefix-direct | no finite | none | -1,740.75 |
| gdal-raster-cog | 549.94 | 36.33 | gdal-raster | 58 | none | -451.43 |
| terrio-cog | 549.94 | 36.33 | skarve | 8 | 8 | 448.79 |
| terrio-cog | 549.94 | 36.33 | prefix-direct | 27 | none | -280.08 |
| terrio-cog | 549.94 | 36.33 | terrio | 17 | none | -117.86 |
| cogzilla-cog | 549.94 | 36.33 | skarve | no finite | none | -1,410.65 |
| cogzilla-cog | 549.94 | 36.33 | prefix-direct | no finite | none | -2,139.52 |
| cogzilla-cog | 549.94 | 36.33 | cogzilla | 16 | none | -106.99 |
| prefix-direct-cog | 549.94 | 36.33 | skarve | 8 | 8 | 365.95 |
| prefix-direct-cog | 549.94 | 36.33 | prefix-direct | 38 | none | -362.92 |

## WorldPop strips and paid tile conversion · [gha-52077568265-161026393997](https://github.com/FlorentCf/skarve/actions/runs/52077568265/job/161026393997)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/1d69104ef9bef83a239ca171cd499c475df9f517)

The original TIFF is the common starting file. The -cog suffix denotes the costed conversion to a lossless tiled COG. SKV is also compiled from the original file.

### cri_three · San José · 3 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 94.62 | — | 22.123 [21.080, 22.775] | 22.150 [21.356, 22.858] | 94.7 | 76.8 | ok |
| skarve-skv (P) | 4.30 | 0.045 [0.044, 0.047] | — | 0.989 [0.951, 1.056] | 4.6 | 51.2 | ok |
| exact-feature | 32.33 | 0.342 [0.288, 0.361] | 6.980 [6.351, 8.368] | 7.460 [6.409, 8.275] | 56.0 | 136.7 | ok |
| exact-raster | 70.29 | 0.744 [0.694, 0.763] | 16.273 [15.585, 16.726] | 15.887 [15.312, 17.179] | 240.0 | 443.6 | ok |
| gdal-feature | 27.96 | 0.294 [0.292, 0.308] | 6.545 [6.276, 7.087] | 6.566 [6.291, 7.038] | 49.8 | 136.2 | ok |
| gdal-raster | 73.73 | 0.785 [0.772, 0.795] | 17.333 [16.558, 18.068] | 17.157 [16.969, 18.297] | 196.6 | 315.1 | ok |
| terrio | 44.82 | 0.474 [0.467, 0.484] | 10.554 [9.994, 10.764] | 10.420 [10.158, 10.778] | 46.1 | 127.2 | ok |
| cogzilla | 27.48 | 0.290 [0.283, 0.338] | 6.520 [6.227, 6.998] | 6.573 [6.131, 7.328] | 47.4 | 363.6 | ok |
| prefix-direct | 28.03 | 0.296 [0.293, 0.303] | 6.576 [6.440, 6.877] | 6.522 [6.286, 6.913] | 49.3 | 308.6 | ok |
| prefix-map (P) | 3.63 | 0.038 [0.037, 0.039] | 0.848 [0.786, 0.866] | 0.841 [0.807, 0.877] | 3.6 | 247.6 | ok |
| skarve-cog (P) | 4.30 | 0.045 [0.044, 0.047] | 1.011 [0.947, 1.052] | — | 4.6 | 51.7 | ok |
| exact-feature-cog (P) | 4.08 | 0.043 [0.041, 0.044] | 0.965 [0.896, 1.005] | 0.949 [0.918, 1.042] | 6.1 | 95.4 | ok |
| exact-raster-cog (P) | 61.31 | 0.655 [0.637, 0.665] | 14.281 [13.468, 14.912] | 14.253 [13.630, 15.075] | 223.2 | 330.9 | ok |
| gdal-feature-cog (P) | 4.59 | 0.049 [0.045, 0.050] | 1.040 [0.979, 1.145] | 1.053 [1.020, 1.087] | 6.2 | 95.6 | ok |
| gdal-raster-cog (P) | 71.62 | 0.759 [0.737, 0.766] | 16.897 [16.229, 17.107] | 16.557 [16.266, 17.335] | 196.4 | 302.7 | ok |
| terrio-cog (P) | 3.41 | 0.036 [0.033, 0.037] | 0.789 [0.726, 0.834] | 0.776 [0.739, 0.835] | 6.2 | 70.4 | ok |
| cogzilla-cog (P) | 4.84 | 0.051 [0.050, 0.054] | 1.158 [1.062, 1.232] | 1.142 [1.110, 1.218] | 7.3 | 247.8 | ok |
| prefix-direct-cog (P) | 5.42 | 0.057 [0.055, 0.060] | 1.254 [1.197, 1.336] | 1.259 [1.178, 1.352] | 7.5 | 262.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 639.70 | 21.15 | skarve | 8 | 8 | 530.88 |
| skarve-skv | 639.70 | 21.15 | cogzilla | 28 | none | -320.76 |
| prefix-map | 689.45 | 285.43 | skarve | 8 | 8 | 490.74 |
| prefix-map | 689.45 | 285.43 | cogzilla | 29 | none | -360.89 |
| prefix-map | 689.45 | 285.43 | prefix-direct | 29 | none | -354.79 |
| skarve-cog | 412.10 | 20.56 | skarve | 5 | 5 | 759.16 |
| skarve-cog | 412.10 | 20.56 | cogzilla | 18 | none | -92.47 |
| exact-feature-cog | 412.10 | 20.56 | skarve | 5 | 5 | 760.44 |
| exact-feature-cog | 412.10 | 20.56 | cogzilla | 18 | none | -91.20 |
| exact-feature-cog | 412.10 | 20.56 | exact-feature | 15 | none | -60.97 |
| exact-raster-cog | 412.10 | 20.56 | skarve | 13 | 13 | 15.91 |
| exact-raster-cog | 412.10 | 20.56 | cogzilla | no finite | none | -835.72 |
| exact-raster-cog | 412.10 | 20.56 | exact-raster | 46 | none | -311.84 |
| gdal-feature-cog | 412.10 | 20.56 | skarve | 5 | 5 | 754.87 |
| gdal-feature-cog | 412.10 | 20.56 | cogzilla | 18 | none | -96.76 |
| gdal-feature-cog | 412.10 | 20.56 | gdal-feature | 18 | none | -97.63 |
| gdal-raster-cog | 412.10 | 20.56 | skarve | 18 | none | -114.52 |
| gdal-raster-cog | 412.10 | 20.56 | cogzilla | no finite | none | -966.16 |
| gdal-raster-cog | 412.10 | 20.56 | gdal-raster | 196 | none | -369.89 |
| terrio-cog | 412.10 | 20.56 | skarve | 5 | 5 | 771.23 |
| terrio-cog | 412.10 | 20.56 | cogzilla | 18 | none | -80.41 |
| terrio-cog | 412.10 | 20.56 | terrio | 10 | 10 | 128.36 |
| cogzilla-cog | 412.10 | 20.56 | skarve | 5 | 5 | 750.65 |
| cogzilla-cog | 412.10 | 20.56 | cogzilla | 19 | none | -100.99 |
| prefix-direct-cog | 412.10 | 20.56 | skarve | 5 | 5 | 744.23 |
| prefix-direct-cog | 412.10 | 20.56 | cogzilla | 19 | none | -107.40 |
| prefix-direct-cog | 412.10 | 20.56 | prefix-direct | 19 | none | -101.30 |

### cri_thirty · San José · 30 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 95.29 | — | 10.476 [10.405, 10.829] | 10.384 [10.206, 10.568] | 95.5 | 76.9 | ok |
| skarve-skv (P) | 9.01 | 0.095 [0.092, 0.096] | — | 0.977 [0.966, 0.994] | 9.3 | 51.2 | ok |
| exact-feature | 34.93 | 0.367 [0.365, 0.387] | 3.884 [3.829, 4.043] | 3.806 [3.760, 4.019] | 57.0 | 143.1 | ok |
| exact-raster | 75.52 | 0.799 [0.783, 0.809] | 8.415 [8.202, 8.717] | 8.322 [7.981, 8.459] | 248.0 | 420.4 | ok |
| gdal-feature | 35.80 | 0.379 [0.369, 0.426] | 4.082 [3.876, 4.442] | 3.955 [3.807, 4.340] | 58.3 | 140.3 | ok |
| gdal-raster | 82.31 | 0.865 [0.847, 0.888] | 9.137 [8.975, 9.605] | 8.986 [8.813, 9.281] | 203.3 | 315.4 | ok |
| terrio | 48.82 | 0.511 [0.505, 0.533] | 5.460 [5.347, 5.569] | 5.349 [5.204, 5.581] | 50.8 | 132.7 | ok |
| cogzilla | 67.33 | 0.707 [0.694, 0.741] | 7.498 [7.302, 7.892] | 7.374 [7.240, 7.697] | 87.9 | 387.7 | ok |
| prefix-direct | 31.52 | 0.331 [0.327, 0.343] | 3.519 [3.463, 3.597] | 3.439 [3.401, 3.566] | 53.1 | 304.1 | ok |
| prefix-map (P) | 3.67 | 0.039 [0.038, 0.040] | 0.413 [0.392, 0.420] | 0.402 [0.387, 0.414] | 3.7 | 271.5 | ok |
| skarve-cog (P) | 9.17 | 0.096 [0.095, 0.098] | 1.023 [1.006, 1.036] | — | 9.4 | 54.3 | ok |
| exact-feature-cog (P) | 13.94 | 0.147 [0.144, 0.149] | 1.541 [1.527, 1.573] | 1.510 [1.491, 1.558] | 21.9 | 107.9 | ok |
| exact-raster-cog (P) | 69.70 | 0.729 [0.727, 0.745] | 7.741 [7.590, 7.897] | 7.635 [7.453, 7.708] | 232.4 | 337.6 | ok |
| gdal-feature-cog (P) | 13.50 | 0.143 [0.139, 0.150] | 1.527 [1.470, 1.575] | 1.504 [1.443, 1.539] | 22.3 | 110.9 | ok |
| gdal-raster-cog (P) | 77.89 | 0.825 [0.813, 0.841] | 8.740 [8.553, 9.132] | 8.549 [8.417, 8.772] | 202.1 | 309.1 | ok |
| terrio-cog (P) | 9.25 | 0.097 [0.094, 0.101] | 1.040 [1.003, 1.065] | 1.016 [0.989, 1.031] | 17.2 | 81.2 | ok |
| cogzilla-cog (P) | 46.15 | 0.485 [0.473, 0.491] | 5.131 [5.024, 5.287] | 5.055 [4.947, 5.101] | 53.4 | 286.9 | ok |
| prefix-direct-cog (P) | 13.95 | 0.148 [0.144, 0.152] | 1.563 [1.498, 1.653] | 1.521 [1.469, 1.580] | 25.0 | 279.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 639.70 | 21.15 | skarve | 8 | 8 | 477.08 |
| skarve-skv | 639.70 | 21.15 | prefix-direct | 29 | none | -328.76 |
| prefix-map | 689.45 | 285.43 | skarve | 8 | 8 | 497.21 |
| prefix-map | 689.45 | 285.43 | prefix-direct | 25 | none | -308.63 |
| skarve-cog | 412.10 | 20.56 | skarve | 5 | 5 | 702.43 |
| skarve-cog | 412.10 | 20.56 | prefix-direct | 19 | none | -103.40 |
| exact-feature-cog | 412.10 | 20.56 | skarve | 6 | 6 | 639.73 |
| exact-feature-cog | 412.10 | 20.56 | prefix-direct | 24 | none | -166.11 |
| exact-feature-cog | 412.10 | 20.56 | exact-feature | 20 | none | -131.60 |
| exact-raster-cog | 412.10 | 20.56 | skarve | 17 | none | -84.73 |
| exact-raster-cog | 412.10 | 20.56 | prefix-direct | no finite | none | -890.56 |
| exact-raster-cog | 412.10 | 20.56 | exact-raster | 71 | none | -330.12 |
| gdal-feature-cog | 412.10 | 20.56 | skarve | 6 | 6 | 642.44 |
| gdal-feature-cog | 412.10 | 20.56 | prefix-direct | 23 | none | -163.39 |
| gdal-feature-cog | 412.10 | 20.56 | gdal-feature | 19 | none | -104.59 |
| gdal-raster-cog | 412.10 | 20.56 | skarve | 24 | none | -208.81 |
| gdal-raster-cog | 412.10 | 20.56 | prefix-direct | no finite | none | -1,014.65 |
| gdal-raster-cog | 412.10 | 20.56 | gdal-raster | 94 | none | -366.20 |
| terrio-cog | 412.10 | 20.56 | skarve | 5 | 5 | 700.58 |
| terrio-cog | 412.10 | 20.56 | prefix-direct | 19 | none | -105.25 |
| terrio-cog | 412.10 | 20.56 | terrio | 11 | 11 | 105.40 |
| cogzilla-cog | 412.10 | 20.56 | skarve | 9 | 9 | 222.04 |
| cogzilla-cog | 412.10 | 20.56 | prefix-direct | no finite | none | -583.80 |
| cogzilla-cog | 412.10 | 20.56 | cogzilla | 20 | none | -121.48 |
| prefix-direct-cog | 412.10 | 20.56 | skarve | 6 | 6 | 639.77 |
| prefix-direct-cog | 412.10 | 20.56 | prefix-direct | 24 | none | -166.06 |

### cri_stores · San José · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.87 | — | 5.301 [5.200, 5.459] | 5.902 [5.208, 6.137] | 106.6 | 125.7 | ok |
| skarve-skv (P) | 10.58 | 0.189 [0.183, 0.192] | — | 1.095 [1.034, 1.130] | 22.7 | 59.2 | ok |
| exact-feature | 109.77 | 1.965 [1.844, 1.997] | 10.354 [10.048, 10.676] | 11.204 [10.237, 11.615] | 110.1 | 158.9 | ok |
| exact-raster | 123.27 | 2.202 [2.041, 2.302] | 11.667 [11.282, 11.959] | 12.580 [11.908, 13.005] | 292.7 | 456.4 | ok |
| gdal-feature | 98.34 | 1.763 [1.676, 1.834] | 9.295 [8.927, 9.731] | 10.058 [9.153, 10.823] | 98.6 | 175.4 | ok |
| gdal-raster | 118.06 | 2.106 [1.983, 2.131] | 11.085 [10.815, 11.366] | 12.202 [10.997, 12.578] | 241.1 | 314.7 | ok |
| terrio | 59.74 | 1.069 [0.989, 1.087] | 5.637 [5.450, 5.777] | 6.077 [5.593, 6.420] | 99.6 | 136.9 | ok |
| cogzilla | 195.61 | 3.506 [3.253, 3.539] | 18.447 [17.104, 18.939] | 19.925 [18.151, 20.747] | 196.1 | 287.0 | ok |
| prefix-direct | 45.85 | 0.816 [0.767, 0.843] | 4.345 [4.181, 4.443] | 4.648 [4.214, 4.860] | 67.4 | 332.4 | ok |
| prefix-map (P) | 20.49 | 0.366 [0.335, 0.374] | 1.918 [1.776, 1.997] | 2.066 [1.926, 2.186] | 20.5 | 289.7 | ok |
| skarve-cog (P) | 9.80 | 0.169 [0.163, 0.192] | 0.913 [0.885, 0.968] | — | 20.3 | 60.7 | ok |
| exact-feature-cog (P) | 69.85 | 1.263 [1.161, 1.277] | 6.649 [6.180, 6.795] | 7.211 [6.347, 7.588] | 69.4 | 98.4 | ok |
| exact-raster-cog (P) | 118.56 | 2.112 [1.958, 2.158] | 11.210 [10.523, 11.392] | 12.214 [11.001, 12.588] | 285.3 | 333.3 | ok |
| gdal-feature-cog (P) | 59.44 | 1.073 [0.967, 1.088] | 5.579 [5.347, 5.782] | 6.066 [5.503, 6.339] | 59.3 | 97.7 | ok |
| gdal-raster-cog (P) | 114.76 | 2.047 [1.870, 2.095] | 10.839 [10.442, 11.044] | 11.643 [10.929, 12.255] | 239.8 | 303.4 | ok |
| terrio-cog (P) | 18.13 | 0.325 [0.299, 0.331] | 1.709 [1.625, 1.769] | 1.827 [1.681, 1.954] | 58.8 | 81.7 | ok |
| cogzilla-cog (P) | 150.90 | 2.709 [2.500, 2.733] | 14.278 [13.417, 14.525] | 15.392 [14.045, 16.040] | 151.1 | 245.5 | ok |
| prefix-direct-cog (P) | 23.03 | 0.410 [0.386, 0.422] | 2.172 [2.099, 2.201] | 2.398 [2.104, 2.480] | 25.7 | 292.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 639.70 | 21.15 | skarve | 15 | none | -37.72 |
| skarve-skv | 639.70 | 21.15 | prefix-direct | 19 | none | -175.34 |
| prefix-map | 689.45 | 285.43 | skarve | 20 | none | -212.34 |
| prefix-map | 689.45 | 285.43 | prefix-direct | 28 | none | -349.96 |
| skarve-cog | 412.10 | 20.56 | skarve | 9 | 9 | 199.73 |
| skarve-cog | 412.10 | 20.56 | prefix-direct | 12 | 12 | 62.11 |
| exact-feature-cog | 412.10 | 20.56 | skarve | no finite | none | -578.63 |
| exact-feature-cog | 412.10 | 20.56 | prefix-direct | no finite | none | -716.25 |
| exact-feature-cog | 412.10 | 20.56 | exact-feature | 11 | 10 | 120.58 |
| exact-raster-cog | 412.10 | 20.56 | skarve | no finite | none | -1,208.33 |
| exact-raster-cog | 412.10 | 20.56 | prefix-direct | no finite | none | -1,345.95 |
| exact-raster-cog | 412.10 | 20.56 | exact-raster | 88 | none | -330.32 |
| gdal-feature-cog | 412.10 | 20.56 | skarve | no finite | none | -443.31 |
| gdal-feature-cog | 412.10 | 20.56 | prefix-direct | no finite | none | -580.93 |
| gdal-feature-cog | 412.10 | 20.56 | gdal-feature | 11 | 11 | 112.05 |
| gdal-raster-cog | 412.10 | 20.56 | skarve | no finite | none | -1,170.26 |
| gdal-raster-cog | 412.10 | 20.56 | prefix-direct | no finite | none | -1,307.88 |
| gdal-raster-cog | 412.10 | 20.56 | gdal-raster | 125 | none | -369.37 |
| terrio-cog | 412.10 | 20.56 | skarve | 11 | 11 | 93.43 |
| terrio-cog | 412.10 | 20.56 | prefix-direct | 15 | none | -44.19 |
| terrio-cog | 412.10 | 20.56 | terrio | 10 | 10 | 134.11 |
| cogzilla-cog | 412.10 | 20.56 | skarve | no finite | none | -1,632.60 |
| cogzilla-cog | 412.10 | 20.56 | prefix-direct | no finite | none | -1,770.22 |
| cogzilla-cog | 412.10 | 20.56 | cogzilla | 10 | 10 | 166.27 |
| prefix-direct-cog | 412.10 | 20.56 | skarve | 13 | 13 | 31.19 |
| prefix-direct-cog | 412.10 | 20.56 | prefix-direct | 19 | none | -106.43 |

### lka_three · Kandy · 3 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.95 | — | 23.760 [23.278, 24.382] | 24.157 [23.675, 24.584] | 74.1 | 70.8 | ok |
| skarve-skv (P) | 3.12 | 0.042 [0.041, 0.043] | — | 1.035 [0.979, 1.044] | 3.4 | 51.1 | ok |
| exact-feature | 19.74 | 0.267 [0.260, 0.286] | 6.346 [6.127, 7.037] | 6.560 [6.190, 6.953] | 35.9 | 122.8 | ok |
| exact-raster | 49.07 | 0.666 [0.660, 0.680] | 15.823 [15.604, 16.166] | 16.154 [15.706, 16.713] | 174.1 | 200.0 | ok |
| gdal-feature | 19.85 | 0.267 [0.264, 0.274] | 6.387 [6.313, 6.607] | 6.542 [6.251, 6.851] | 36.1 | 117.1 | ok |
| gdal-raster | 89.31 | 1.208 [1.186, 1.253] | 28.708 [28.185, 29.726] | 29.405 [28.249, 30.259] | 242.9 | 344.7 | ok |
| terrio | 30.76 | 0.417 [0.402, 0.421] | 9.831 [9.445, 10.177] | 9.918 [9.585, 10.255] | 31.9 | 105.4 | ok |
| cogzilla | 25.32 | 0.339 [0.335, 0.358] | 8.211 [7.782, 8.497] | 8.190 [8.115, 9.118] | 45.8 | 318.6 | ok |
| prefix-direct | 20.28 | 0.275 [0.269, 0.283] | 6.543 [6.383, 6.793] | 6.638 [6.439, 7.091] | 36.0 | 289.8 | ok |
| prefix-map (P) | 3.54 | 0.048 [0.047, 0.049] | 1.143 [1.085, 1.173] | 1.148 [1.125, 1.213] | 3.5 | 247.6 | ok |
| skarve-cog (P) | 3.05 | 0.041 [0.041, 0.042] | 0.966 [0.958, 1.022] | — | 3.3 | 51.5 | ok |
| exact-feature-cog (P) | 3.89 | 0.052 [0.051, 0.054] | 1.242 [1.190, 1.292] | 1.277 [1.195, 1.306] | 4.5 | 93.9 | ok |
| exact-raster-cog (P) | 30.38 | 0.410 [0.407, 0.414] | 9.770 [9.484, 9.957] | 9.886 [9.632, 10.159] | 109.4 | 142.2 | ok |
| gdal-feature-cog (P) | 3.93 | 0.053 [0.051, 0.054] | 1.259 [1.187, 1.297] | 1.285 [1.200, 1.343] | 4.6 | 93.3 | ok |
| gdal-raster-cog (P) | 95.41 | 1.291 [1.271, 1.301] | 30.676 [30.097, 31.385] | 31.205 [30.413, 31.841] | 288.1 | 249.7 | ok |
| terrio-cog (P) | 3.10 | 0.042 [0.040, 0.042] | 0.999 [0.941, 1.015] | 0.997 [0.976, 1.029] | 4.3 | 70.0 | ok |
| cogzilla-cog (P) | 4.80 | 0.065 [0.060, 0.066] | 1.539 [1.395, 1.572] | 1.553 [1.351, 1.621] | 5.7 | 246.3 | ok |
| prefix-direct-cog (P) | 4.96 | 0.067 [0.066, 0.070] | 1.620 [1.478, 1.700] | 1.612 [1.549, 1.692] | 5.7 | 261.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 538.88 | 26.58 | skarve | 8 | 8 | 382.87 |
| skarve-skv | 538.88 | 26.58 | exact-feature | 33 | none | -312.21 |
| prefix-map | 282.75 | 95.99 | skarve | 5 | 5 | 633.77 |
| prefix-map | 282.75 | 95.99 | exact-feature | 18 | none | -61.31 |
| prefix-map | 282.75 | 95.99 | prefix-direct | 17 | none | -61.70 |
| skarve-cog | 272.26 | 26.44 | skarve | 4 | 4 | 650.36 |
| skarve-cog | 272.26 | 26.44 | exact-feature | 17 | none | -44.72 |
| exact-feature-cog | 272.26 | 26.44 | skarve | 4 | 4 | 639.57 |
| exact-feature-cog | 272.26 | 26.44 | exact-feature | 18 | none | -55.51 |
| exact-raster-cog | 272.26 | 26.44 | skarve | 7 | 7 | 295.25 |
| exact-raster-cog | 272.26 | 26.44 | exact-feature | no finite | none | -399.83 |
| exact-raster-cog | 272.26 | 26.44 | exact-raster | 15 | none | -24.28 |
| gdal-feature-cog | 272.26 | 26.44 | skarve | 4 | 4 | 638.58 |
| gdal-feature-cog | 272.26 | 26.44 | exact-feature | 18 | none | -56.50 |
| gdal-feature-cog | 272.26 | 26.44 | gdal-feature | 18 | none | -63.02 |
| gdal-raster-cog | 272.26 | 26.44 | skarve | no finite | none | -552.65 |
| gdal-raster-cog | 272.26 | 26.44 | exact-feature | no finite | none | -1,247.72 |
| gdal-raster-cog | 272.26 | 26.44 | gdal-raster | no finite | none | -342.30 |
| terrio-cog | 272.26 | 26.44 | skarve | 4 | 4 | 650.43 |
| terrio-cog | 272.26 | 26.44 | exact-feature | 17 | none | -44.65 |
| terrio-cog | 272.26 | 26.44 | terrio | 10 | 10 | 87.09 |
| cogzilla-cog | 272.26 | 26.44 | skarve | 4 | 4 | 629.47 |
| cogzilla-cog | 272.26 | 26.44 | exact-feature | 19 | none | -65.61 |
| cogzilla-cog | 272.26 | 26.44 | cogzilla | 14 | 13 | 6.59 |
| prefix-direct-cog | 272.26 | 26.44 | skarve | 4 | 4 | 625.49 |
| prefix-direct-cog | 272.26 | 26.44 | exact-feature | 19 | none | -69.59 |
| prefix-direct-cog | 272.26 | 26.44 | prefix-direct | 18 | none | -69.98 |

### lka_thirty · Kandy · 30 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.63 | — | 8.357 [8.115, 8.535] | 8.234 [7.936, 8.329] | 74.9 | 71.0 | ok |
| skarve-skv (P) | 8.90 | 0.120 [0.117, 0.123] | — | 0.981 [0.941, 1.026] | 9.1 | 51.2 | ok |
| exact-feature | 27.72 | 0.372 [0.364, 0.423] | 3.143 [3.055, 3.429] | 3.040 [2.952, 3.520] | 44.1 | 125.5 | ok |
| exact-raster | 57.71 | 0.775 [0.758, 0.783] | 6.417 [6.255, 6.732] | 6.273 [6.232, 6.444] | 182.4 | 198.0 | ok |
| gdal-feature | 27.44 | 0.366 [0.363, 0.373] | 3.089 [2.990, 3.163] | 3.021 [2.942, 3.065] | 44.0 | 122.2 | ok |
| gdal-raster | 97.40 | 1.305 [1.296, 1.344] | 10.855 [10.692, 11.213] | 10.704 [10.506, 10.829] | 250.8 | 339.6 | ok |
| terrio | 35.24 | 0.477 [0.466, 0.481] | 3.947 [3.795, 4.093] | 3.871 [3.741, 3.938] | 37.4 | 110.7 | ok |
| cogzilla | 60.23 | 0.813 [0.798, 0.820] | 6.738 [6.584, 7.020] | 6.591 [6.471, 6.783] | 80.5 | 334.9 | ok |
| prefix-direct | 26.37 | 0.355 [0.348, 0.364] | 2.943 [2.865, 3.077] | 2.893 [2.829, 3.020] | 42.7 | 295.9 | ok |
| prefix-map (P) | 3.88 | 0.052 [0.046, 0.053] | 0.426 [0.387, 0.443] | 0.405 [0.383, 0.435] | 3.9 | 259.6 | ok |
| skarve-cog (P) | 9.10 | 0.121 [0.120, 0.126] | 1.020 [0.974, 1.062] | — | 9.3 | 54.2 | ok |
| exact-feature-cog (P) | 13.02 | 0.175 [0.173, 0.180] | 1.465 [1.420, 1.513] | 1.433 [1.393, 1.501] | 19.1 | 105.8 | ok |
| exact-raster-cog (P) | 38.44 | 0.515 [0.510, 0.520] | 4.291 [4.213, 4.394] | 4.226 [4.096, 4.330] | 118.0 | 148.5 | ok |
| gdal-feature-cog (P) | 12.77 | 0.172 [0.168, 0.175] | 1.413 [1.394, 1.489] | 1.390 [1.346, 1.449] | 19.2 | 108.9 | ok |
| gdal-raster-cog (P) | 102.99 | 1.380 [1.367, 1.417] | 11.458 [11.213, 12.091] | 11.314 [10.995, 11.702] | 294.7 | 254.4 | ok |
| terrio-cog (P) | 9.10 | 0.122 [0.118, 0.124] | 1.022 [0.980, 1.052] | 1.004 [0.961, 1.021] | 17.3 | 80.3 | ok |
| cogzilla-cog (P) | 41.28 | 0.555 [0.544, 0.567] | 4.629 [4.395, 4.770] | 4.543 [4.358, 4.616] | 46.9 | 288.3 | ok |
| prefix-direct-cog (P) | 13.00 | 0.175 [0.168, 0.179] | 1.435 [1.408, 1.511] | 1.421 [1.386, 1.471] | 20.8 | 277.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 538.88 | 26.58 | skarve | 9 | 9 | 313.10 |
| skarve-skv | 538.88 | 26.58 | prefix-direct | 31 | none | -304.51 |
| prefix-map | 282.75 | 95.99 | skarve | 4 | 4 | 636.70 |
| prefix-map | 282.75 | 95.99 | prefix-direct | 13 | 13 | 19.10 |
| skarve-cog | 272.26 | 26.44 | skarve | 5 | 5 | 577.20 |
| skarve-cog | 272.26 | 26.44 | prefix-direct | 16 | none | -40.40 |
| exact-feature-cog | 272.26 | 26.44 | skarve | 5 | 5 | 524.80 |
| exact-feature-cog | 272.26 | 26.44 | prefix-direct | 21 | none | -92.80 |
| exact-feature-cog | 272.26 | 26.44 | exact-feature | 19 | none | -69.44 |
| exact-raster-cog | 272.26 | 26.44 | skarve | 8 | 8 | 196.64 |
| exact-raster-cog | 272.26 | 26.44 | prefix-direct | no finite | none | -420.97 |
| exact-raster-cog | 272.26 | 26.44 | exact-raster | 15 | none | -19.73 |
| gdal-feature-cog | 272.26 | 26.44 | skarve | 5 | 5 | 526.52 |
| gdal-feature-cog | 272.26 | 26.44 | prefix-direct | 21 | none | -91.09 |
| gdal-feature-cog | 272.26 | 26.44 | gdal-feature | 19 | none | -80.86 |
| gdal-raster-cog | 272.26 | 26.44 | skarve | no finite | none | -647.94 |
| gdal-raster-cog | 272.26 | 26.44 | prefix-direct | no finite | none | -1,265.55 |
| gdal-raster-cog | 272.26 | 26.44 | gdal-raster | no finite | none | -339.10 |
| terrio-cog | 272.26 | 26.44 | skarve | 5 | 5 | 577.94 |
| terrio-cog | 272.26 | 26.44 | prefix-direct | 16 | none | -39.66 |
| terrio-cog | 272.26 | 26.44 | terrio | 11 | 11 | 67.72 |
| cogzilla-cog | 272.26 | 26.44 | skarve | 9 | 9 | 158.56 |
| cogzilla-cog | 272.26 | 26.44 | prefix-direct | no finite | none | -459.04 |
| cogzilla-cog | 272.26 | 26.44 | cogzilla | 15 | none | -26.23 |
| prefix-direct-cog | 272.26 | 26.44 | skarve | 5 | 5 | 526.84 |
| prefix-direct-cog | 272.26 | 26.44 | prefix-direct | 21 | none | -90.77 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 88.00 | — | 7.632 [5.043, 8.325] | 8.142 [5.505, 8.767] | 228.2 | 117.7 | ok |
| skarve-skv (P) | 10.91 | 0.131 [0.120, 0.198] | — | 1.071 [1.004, 1.114] | 24.2 | 60.5 | ok |
| exact-feature | 99.38 | 1.137 [1.109, 1.765] | 9.091 [8.649, 9.337] | 9.614 [9.054, 10.057] | 99.4 | 123.9 | ok |
| exact-raster | 104.09 | 1.198 [1.160, 1.823] | 9.564 [9.035, 9.845] | 10.117 [9.659, 10.356] | 229.9 | 202.1 | ok |
| gdal-feature | 88.42 | 1.024 [0.982, 1.571] | 8.053 [7.705, 8.372] | 8.623 [8.205, 8.908] | 88.6 | 133.9 | ok |
| gdal-raster | 133.51 | 1.509 [1.488, 2.385] | 12.432 [11.652, 12.669] | 12.985 [12.678, 13.278] | 287.8 | 344.3 | ok |
| terrio | 44.90 | 0.529 [0.498, 0.784] | 4.124 [3.806, 4.265] | 4.281 [4.110, 4.558] | 84.4 | 109.9 | ok |
| cogzilla | 190.07 | 2.181 [2.117, 3.299] | 17.558 [16.126, 17.976] | 18.138 [17.369, 18.814] | 190.5 | 275.4 | ok |
| prefix-direct | 36.79 | 0.419 [0.404, 0.662] | 3.393 [3.157, 3.470] | 3.565 [3.406, 3.738] | 52.4 | 314.9 | ok |
| prefix-map (P) | 20.02 | 0.230 [0.220, 0.358] | 1.835 [1.745, 1.941] | 1.915 [1.886, 2.001] | 20.0 | 281.5 | ok |
| skarve-cog (P) | 10.26 | 0.123 [0.114, 0.182] | 0.933 [0.898, 0.996] | — | 22.2 | 61.2 | ok |
| exact-feature-cog (P) | 69.45 | 0.817 [0.766, 1.208] | 6.329 [6.045, 6.696] | 6.735 [6.450, 6.954] | 71.1 | 99.0 | ok |
| exact-raster-cog (P) | 85.83 | 0.976 [0.956, 1.505] | 7.868 [7.412, 8.125] | 8.369 [7.951, 8.465] | 165.4 | 144.6 | ok |
| gdal-feature-cog (P) | 61.49 | 0.708 [0.679, 1.081] | 5.586 [5.296, 5.803] | 5.901 [5.662, 6.089] | 63.2 | 99.3 | ok |
| gdal-raster-cog (P) | 139.70 | 1.578 [1.543, 2.452] | 12.723 [12.029, 13.252] | 13.452 [13.061, 13.768] | 332.1 | 263.1 | ok |
| terrio-cog (P) | 18.33 | 0.208 [0.204, 0.322] | 1.649 [1.571, 1.753] | 1.775 [1.696, 1.825] | 60.0 | 82.9 | ok |
| cogzilla-cog (P) | 143.67 | 1.631 [1.596, 2.519] | 13.157 [12.420, 13.587] | 13.953 [13.341, 14.177] | 145.1 | 248.6 | ok |
| prefix-direct-cog (P) | 24.03 | 0.275 [0.264, 0.426] | 2.197 [2.091, 2.292] | 2.321 [2.251, 2.362] | 27.6 | 292.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 538.88 | 26.58 | skarve | 7 | 8 | 285.62 |
| skarve-skv | 538.88 | 26.58 | prefix-direct | 21 | none | -201.55 |
| prefix-map | 282.75 | 95.99 | skarve | 5 | 5 | 425.39 |
| prefix-map | 282.75 | 95.99 | prefix-direct | 17 | none | -61.79 |
| skarve-cog | 272.26 | 26.44 | skarve | 4 | 4 | 561.44 |
| skarve-cog | 272.26 | 26.44 | prefix-direct | 11 | 11 | 74.27 |
| exact-feature-cog | 272.26 | 26.44 | skarve | 15 | none | -208.90 |
| exact-feature-cog | 272.26 | 26.44 | prefix-direct | no finite | none | -696.07 |
| exact-feature-cog | 272.26 | 26.44 | exact-feature | 10 | 9 | 115.52 |
| exact-raster-cog | 272.26 | 26.44 | skarve | 126 | none | -419.31 |
| exact-raster-cog | 272.26 | 26.44 | prefix-direct | no finite | none | -906.48 |
| exact-raster-cog | 272.26 | 26.44 | exact-raster | 15 | none | -31.72 |
| gdal-feature-cog | 272.26 | 26.44 | skarve | 11 | none | -100.69 |
| gdal-feature-cog | 272.26 | 26.44 | prefix-direct | no finite | none | -587.86 |
| gdal-feature-cog | 272.26 | 26.44 | gdal-feature | 11 | 10 | 88.12 |
| gdal-raster-cog | 272.26 | 26.44 | skarve | no finite | none | -1,122.49 |
| gdal-raster-cog | 272.26 | 26.44 | prefix-direct | no finite | none | -1,609.66 |
| gdal-raster-cog | 272.26 | 26.44 | gdal-raster | no finite | none | -341.65 |
| terrio-cog | 272.26 | 26.44 | skarve | 4 | 5 | 458.43 |
| terrio-cog | 272.26 | 26.44 | prefix-direct | 15 | none | -28.74 |
| terrio-cog | 272.26 | 26.44 | terrio | 11 | 11 | 71.21 |
| cogzilla-cog | 272.26 | 26.44 | skarve | no finite | none | -1,170.10 |
| cogzilla-cog | 272.26 | 26.44 | prefix-direct | no finite | none | -1,657.27 |
| cogzilla-cog | 272.26 | 26.44 | cogzilla | 6 | 6 | 321.98 |
| prefix-direct-cog | 272.26 | 26.44 | skarve | 5 | 5 | 384.32 |
| prefix-direct-cog | 272.26 | 26.44 | prefix-direct | 22 | none | -102.86 |

### mwi_three · Lilongwe · 3 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.40 | — | 14.592 [13.433, 15.331] | 14.488 [13.826, 15.703] | 34.6 | 62.4 | ok |
| skarve-skv (P) | 2.35 | 0.069 [0.065, 0.074] | — | 1.040 [0.893, 1.068] | 2.6 | 50.9 | ok |
| exact-feature | 18.70 | 0.545 [0.537, 0.549] | 7.915 [7.436, 8.799] | 7.832 [7.482, 8.376] | 18.7 | 103.3 | ok |
| exact-raster | 84.03 | 2.445 [2.303, 2.648] | 36.342 [34.721, 38.056] | 35.599 [32.868, 38.278] | 304.6 | 418.2 | ok |
| gdal-feature | 18.91 | 0.547 [0.543, 0.556] | 7.972 [7.440, 8.595] | 7.864 [7.568, 8.592] | 18.9 | 102.8 | ok |
| gdal-raster | 80.48 | 2.335 [2.273, 2.456] | 33.986 [31.367, 35.840] | 33.191 [32.773, 36.600] | 188.5 | 334.6 | ok |
| terrio | 17.47 | 0.510 [0.501, 0.518] | 7.196 [6.803, 7.889] | 7.218 [7.039, 7.874] | 18.6 | 91.5 | ok |
| cogzilla | 21.30 | 0.620 [0.611, 0.629] | 9.047 [8.333, 9.828] | 8.945 [8.667, 9.560] | 21.6 | 262.1 | ok |
| prefix-direct | 19.19 | 0.559 [0.548, 0.565] | 8.161 [7.496, 8.640] | 7.943 [7.594, 8.763] | 19.2 | 270.5 | ok |
| prefix-map (P) | 3.61 | 0.106 [0.097, 0.107] | 1.519 [1.346, 1.606] | 1.465 [1.403, 1.604] | 3.6 | 247.5 | ok |
| skarve-cog (P) | 2.38 | 0.069 [0.064, 0.072] | 0.961 [0.937, 1.120] | — | 2.7 | 51.0 | ok |
| exact-feature-cog (P) | 3.67 | 0.107 [0.101, 0.109] | 1.502 [1.410, 1.676] | 1.529 [1.448, 1.632] | 3.7 | 92.1 | ok |
| exact-raster-cog (P) | 61.60 | 1.789 [1.770, 1.805] | 25.954 [23.774, 27.581] | 26.056 [24.627, 27.791] | 227.3 | 334.6 | ok |
| gdal-feature-cog (P) | 3.69 | 0.107 [0.101, 0.110] | 1.529 [1.413, 1.668] | 1.570 [1.439, 1.639] | 3.7 | 91.6 | ok |
| gdal-raster-cog (P) | 74.47 | 2.170 [2.118, 2.208] | 31.505 [29.679, 33.852] | 31.341 [29.424, 33.798] | 204.3 | 311.3 | ok |
| terrio-cog (P) | 2.35 | 0.069 [0.065, 0.073] | 1.030 [0.903, 1.154] | 0.973 [0.918, 1.183] | 3.4 | 69.3 | ok |
| cogzilla-cog (P) | 4.67 | 0.136 [0.127, 0.140] | 1.978 [1.775, 2.097] | 1.933 [1.809, 2.083] | 4.9 | 243.9 | ok |
| prefix-direct-cog (P) | 4.82 | 0.138 [0.133, 0.145] | 1.968 [1.851, 2.314] | 2.022 [1.933, 2.134] | 4.8 | 258.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 912.96 | 36.79 | skarve | 29 | none | -494.14 |
| skarve-skv | 912.96 | 36.79 | terrio | 61 | none | -714.29 |
| prefix-map | 706.33 | 276.70 | skarve | 23 | none | -302.59 |
| prefix-map | 706.33 | 276.70 | terrio | 51 | none | -522.74 |
| prefix-map | 706.33 | 276.70 | prefix-direct | 46 | none | -498.98 |
| skarve-cog | 512.90 | 36.33 | skarve | 17 | none | -93.97 |
| skarve-cog | 512.90 | 36.33 | terrio | 34 | none | -314.12 |
| exact-feature-cog | 512.90 | 36.33 | skarve | 17 | none | -110.55 |
| exact-feature-cog | 512.90 | 36.33 | terrio | 38 | none | -330.70 |
| exact-feature-cog | 512.90 | 36.33 | exact-feature | 35 | none | -307.79 |
| exact-raster-cog | 512.90 | 36.33 | skarve | no finite | none | -868.04 |
| exact-raster-cog | 512.90 | 36.33 | terrio | no finite | none | -1,088.20 |
| exact-raster-cog | 512.90 | 36.33 | exact-raster | 23 | none | -194.59 |
| gdal-feature-cog | 512.90 | 36.33 | skarve | 17 | none | -110.67 |
| gdal-feature-cog | 512.90 | 36.33 | terrio | 38 | none | -330.82 |
| gdal-feature-cog | 512.90 | 36.33 | gdal-feature | 34 | none | -312.23 |
| gdal-raster-cog | 512.90 | 36.33 | skarve | no finite | none | -1,037.23 |
| gdal-raster-cog | 512.90 | 36.33 | terrio | no finite | none | -1,257.39 |
| gdal-raster-cog | 512.90 | 36.33 | gdal-raster | 86 | none | -428.47 |
| terrio-cog | 512.90 | 36.33 | skarve | 17 | none | -94.68 |
| terrio-cog | 512.90 | 36.33 | terrio | 34 | none | -314.83 |
| cogzilla-cog | 512.90 | 36.33 | skarve | 18 | none | -122.84 |
| cogzilla-cog | 512.90 | 36.33 | terrio | 41 | none | -342.99 |
| cogzilla-cog | 512.90 | 36.33 | cogzilla | 31 | none | -291.41 |
| prefix-direct-cog | 512.90 | 36.33 | skarve | 18 | none | -125.54 |
| prefix-direct-cog | 512.90 | 36.33 | terrio | 41 | none | -345.70 |
| prefix-direct-cog | 512.90 | 36.33 | prefix-direct | 36 | none | -321.94 |

### mwi_thirty · Lilongwe · 30 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.71 | — | 8.993 [8.813, 9.210] | 8.852 [8.581, 9.050] | 74.9 | 74.6 | ok |
| skarve-skv (P) | 8.31 | 0.111 [0.109, 0.113] | — | 0.990 [0.969, 0.997] | 8.5 | 51.4 | ok |
| exact-feature | 28.18 | 0.377 [0.374, 0.393] | 3.413 [3.364, 3.475] | 3.340 [3.207, 3.473] | 44.6 | 139.7 | ok |
| exact-raster | 93.94 | 1.257 [1.205, 1.338] | 11.451 [10.789, 11.880] | 11.065 [10.600, 11.911] | 312.4 | 408.7 | ok |
| gdal-feature | 27.71 | 0.370 [0.369, 0.377] | 3.400 [3.255, 3.462] | 3.280 [3.156, 3.410] | 44.2 | 130.9 | ok |
| gdal-raster | 88.41 | 1.200 [1.147, 1.222] | 10.802 [10.200, 11.099] | 10.500 [10.081, 10.718] | 197.7 | 335.5 | ok |
| terrio | 37.67 | 0.507 [0.490, 0.511] | 4.499 [4.407, 4.593] | 4.457 [4.322, 4.564] | 39.7 | 120.4 | ok |
| cogzilla | 60.90 | 0.817 [0.786, 0.847] | 7.323 [6.950, 7.684] | 7.161 [6.968, 7.520] | 81.0 | 329.3 | ok |
| prefix-direct | 30.12 | 0.404 [0.322, 0.427] | 3.623 [2.868, 3.814] | 3.536 [2.810, 3.785] | 52.0 | 295.2 | ok |
| prefix-map (P) | 3.67 | 0.049 [0.047, 0.052] | 0.442 [0.420, 0.451] | 0.434 [0.418, 0.447] | 3.7 | 265.6 | ok |
| skarve-cog (P) | 8.42 | 0.113 [0.110, 0.117] | 1.010 [1.003, 1.032] | — | 8.7 | 53.7 | ok |
| exact-feature-cog (P) | 13.47 | 0.180 [0.173, 0.187] | 1.593 [1.547, 1.724] | 1.615 [1.519, 1.673] | 19.2 | 105.4 | ok |
| exact-raster-cog (P) | 69.07 | 0.922 [0.913, 0.946] | 8.397 [8.096, 8.592] | 8.166 [7.940, 8.397] | 234.7 | 345.2 | ok |
| gdal-feature-cog (P) | 13.03 | 0.175 [0.171, 0.184] | 1.573 [1.510, 1.654] | 1.541 [1.507, 1.615] | 19.5 | 109.5 | ok |
| gdal-raster-cog (P) | 81.96 | 1.095 [1.077, 1.134] | 9.744 [9.538, 10.414] | 9.594 [9.481, 10.106] | 210.8 | 317.0 | ok |
| terrio-cog (P) | 9.17 | 0.121 [0.118, 0.129] | 1.099 [1.060, 1.132] | 1.069 [1.043, 1.124] | 17.8 | 80.9 | ok |
| cogzilla-cog (P) | 41.93 | 0.560 [0.550, 0.565] | 4.987 [4.849, 5.187] | 4.879 [4.773, 5.139] | 47.8 | 284.8 | ok |
| prefix-direct-cog (P) | 13.73 | 0.183 [0.176, 0.189] | 1.634 [1.568, 1.674] | 1.609 [1.558, 1.645] | 22.5 | 277.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 912.96 | 36.79 | skarve | 14 | none | -49.14 |
| skarve-skv | 912.96 | 36.79 | gdal-feature | 48 | none | -653.13 |
| prefix-map | 706.33 | 276.70 | skarve | 10 | 10 | 218.01 |
| prefix-map | 706.33 | 276.70 | gdal-feature | 30 | none | -385.99 |
| prefix-map | 706.33 | 276.70 | prefix-direct | 27 | none | -380.99 |
| skarve-cog | 512.90 | 36.33 | skarve | 8 | 8 | 349.00 |
| skarve-cog | 512.90 | 36.33 | gdal-feature | 27 | none | -255.00 |
| exact-feature-cog | 512.90 | 36.33 | skarve | 9 | 9 | 283.18 |
| exact-feature-cog | 512.90 | 36.33 | gdal-feature | 37 | none | -320.82 |
| exact-feature-cog | 512.90 | 36.33 | exact-feature | 35 | none | -309.85 |
| exact-raster-cog | 512.90 | 36.33 | skarve | 91 | none | -444.10 |
| exact-raster-cog | 512.90 | 36.33 | gdal-feature | no finite | none | -1,048.09 |
| exact-raster-cog | 512.90 | 36.33 | exact-raster | 21 | none | -182.83 |
| gdal-feature-cog | 512.90 | 36.33 | skarve | 9 | 9 | 286.79 |
| gdal-feature-cog | 512.90 | 36.33 | gdal-feature | 35 | none | -317.21 |
| gdal-raster-cog | 512.90 | 36.33 | skarve | no finite | none | -612.80 |
| gdal-raster-cog | 512.90 | 36.33 | gdal-feature | no finite | none | -1,216.79 |
| gdal-raster-cog | 512.90 | 36.33 | gdal-raster | 80 | none | -427.11 |
| terrio-cog | 512.90 | 36.33 | skarve | 8 | 8 | 339.54 |
| terrio-cog | 512.90 | 36.33 | gdal-feature | 28 | none | -264.46 |
| terrio-cog | 512.90 | 36.33 | terrio | 18 | none | -142.13 |
| cogzilla-cog | 512.90 | 36.33 | skarve | 16 | none | -82.80 |
| cogzilla-cog | 512.90 | 36.33 | gdal-feature | no finite | none | -686.79 |
| cogzilla-cog | 512.90 | 36.33 | cogzilla | 28 | none | -258.18 |
| prefix-direct-cog | 512.90 | 36.33 | skarve | 9 | 9 | 282.40 |
| prefix-direct-cog | 512.90 | 36.33 | gdal-feature | 37 | none | -321.59 |
| prefix-direct-cog | 512.90 | 36.33 | prefix-direct | 32 | none | -316.59 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 88.84 | — | 7.912 [7.715, 8.099] | 8.584 [7.872, 8.757] | 237.2 | 118.9 | ok |
| skarve-skv (P) | 11.17 | 0.126 [0.123, 0.130] | — | 1.082 [0.972, 1.128] | 24.7 | 60.2 | ok |
| exact-feature | 96.70 | 1.094 [1.075, 1.145] | 8.717 [8.352, 8.995] | 9.436 [8.772, 9.556] | 96.8 | 141.4 | ok |
| exact-raster | 140.46 | 1.599 [1.523, 1.656] | 12.618 [11.834, 13.186] | 13.375 [12.920, 14.062] | 361.7 | 419.9 | ok |
| gdal-feature | 85.68 | 0.976 [0.954, 0.987] | 7.739 [7.384, 7.927] | 8.329 [7.877, 8.442] | 85.9 | 141.0 | ok |
| gdal-raster | 124.64 | 1.419 [1.375, 1.467] | 11.189 [10.771, 11.743] | 11.927 [11.279, 12.427] | 233.9 | 330.7 | ok |
| terrio | 48.42 | 0.545 [0.540, 0.558] | 4.300 [4.167, 4.511] | 4.637 [4.402, 4.777] | 88.8 | 122.4 | ok |
| cogzilla | 182.84 | 2.051 [2.031, 2.060] | 16.213 [15.666, 16.584] | 17.498 [16.161, 17.842] | 183.1 | 275.6 | ok |
| prefix-direct | 37.63 | 0.425 [0.413, 0.433] | 3.368 [3.269, 3.424] | 3.602 [3.308, 3.705] | 53.5 | 313.4 | ok |
| prefix-map (P) | 20.48 | 0.231 [0.227, 0.236] | 1.818 [1.787, 1.867] | 1.947 [1.810, 2.027] | 20.5 | 285.5 | ok |
| skarve-cog (P) | 10.29 | 0.116 [0.114, 0.127] | 0.924 [0.886, 1.029] | — | 21.9 | 61.2 | ok |
| exact-feature-cog (P) | 71.98 | 0.819 [0.789, 0.829] | 6.365 [6.287, 6.556] | 6.917 [6.639, 7.130] | 72.0 | 100.0 | ok |
| exact-raster-cog (P) | 121.65 | 1.378 [1.347, 1.393] | 10.895 [10.642, 11.057] | 11.649 [10.746, 12.050] | 295.5 | 337.2 | ok |
| gdal-feature-cog (P) | 62.01 | 0.699 [0.691, 0.707] | 5.519 [5.300, 5.677] | 5.961 [5.550, 6.072] | 62.7 | 99.5 | ok |
| gdal-raster-cog (P) | 119.91 | 1.352 [1.319, 1.373] | 10.608 [10.410, 10.847] | 11.482 [10.395, 11.786] | 249.3 | 312.5 | ok |
| terrio-cog (P) | 18.83 | 0.211 [0.205, 0.215] | 1.688 [1.635, 1.726] | 1.812 [1.633, 1.857] | 59.9 | 83.8 | ok |
| cogzilla-cog (P) | 149.63 | 1.681 [1.670, 1.706] | 13.423 [12.983, 13.554] | 14.536 [13.206, 14.674] | 149.8 | 246.2 | ok |
| prefix-direct-cog (P) | 24.22 | 0.274 [0.268, 0.280] | 2.172 [2.119, 2.200] | 2.342 [2.125, 2.401] | 27.6 | 293.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 912.96 | 36.79 | skarve | 12 | 12 | 94.43 |
| skarve-skv | 912.96 | 36.79 | prefix-direct | 35 | none | -569.89 |
| prefix-map | 706.33 | 276.70 | skarve | 11 | 11 | 181.65 |
| prefix-map | 706.33 | 276.70 | prefix-direct | 42 | none | -482.66 |
| skarve-cog | 512.90 | 36.33 | skarve | 7 | 7 | 503.35 |
| skarve-cog | 512.90 | 36.33 | prefix-direct | 19 | none | -160.96 |
| exact-feature-cog | 512.90 | 36.33 | skarve | 31 | none | -299.54 |
| exact-feature-cog | 512.90 | 36.33 | prefix-direct | no finite | none | -963.86 |
| exact-feature-cog | 512.90 | 36.33 | exact-feature | 21 | none | -182.24 |
| exact-raster-cog | 512.90 | 36.33 | skarve | no finite | none | -943.65 |
| exact-raster-cog | 512.90 | 36.33 | prefix-direct | no finite | none | -1,607.96 |
| exact-raster-cog | 512.90 | 36.33 | exact-raster | 28 | none | -257.54 |
| gdal-feature-cog | 512.90 | 36.33 | skarve | 20 | none | -165.62 |
| gdal-feature-cog | 512.90 | 36.33 | prefix-direct | no finite | none | -829.93 |
| gdal-feature-cog | 512.90 | 36.33 | gdal-feature | 22 | none | -195.13 |
| gdal-raster-cog | 512.90 | 36.33 | skarve | no finite | none | -915.65 |
| gdal-raster-cog | 512.90 | 36.33 | prefix-direct | no finite | none | -1,579.96 |
| gdal-raster-cog | 512.90 | 36.33 | gdal-raster | 109 | none | -431.66 |
| terrio-cog | 512.90 | 36.33 | skarve | 8 | 8 | 396.52 |
| terrio-cog | 512.90 | 36.33 | prefix-direct | 28 | none | -267.79 |
| terrio-cog | 512.90 | 36.33 | terrio | 18 | none | -126.16 |
| cogzilla-cog | 512.90 | 36.33 | skarve | no finite | none | -1,303.66 |
| cogzilla-cog | 512.90 | 36.33 | prefix-direct | no finite | none | -1,967.97 |
| cogzilla-cog | 512.90 | 36.33 | cogzilla | 16 | none | -95.82 |
| prefix-direct-cog | 512.90 | 36.33 | skarve | 8 | 8 | 325.65 |
| prefix-direct-cog | 512.90 | 36.33 | prefix-direct | 39 | none | -338.67 |

## Rust coverage versions and R binding · [gha-52073626015-161013871782](https://github.com/FlorentCf/skarve/actions/runs/52073626015/job/161013871782)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/cf640c55d053d4855c5adf582a002d77f15da702)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.92 | — | 9.862 [9.412, 10.513] | 21.2 | 56.6 | ok |
| skarve-skv (P) | 2.12 | 0.101 [0.095, 0.106] | — | 2.3 | 50.8 | ok |
| exact-feature | 12.84 | 0.613 [0.605, 0.626] | 6.090 [5.638, 6.469] | 12.8 | 97.9 | ok |
| exact-raster | 20.27 | 0.970 [0.953, 0.989] | 9.630 [9.294, 10.135] | 61.9 | 142.3 | ok |
| gdal-feature | 12.82 | 0.611 [0.603, 0.630] | 6.126 [5.673, 6.420] | 12.8 | 97.4 | ok |
| gdal-raster | 49.88 | 2.365 [2.271, 2.392] | 23.320 [22.103, 24.359] | 143.0 | 178.3 | ok |
| terrio | 10.27 | 0.490 [0.481, 0.503] | 4.807 [4.603, 5.162] | 11.3 | 80.1 | ok |
| exactextractr | 24.58 | 1.172 [1.162, 1.241] | 11.863 [11.129, 12.475] | 25.0 | 587.0 | ok |
| controlledburn-rs | 13.07 | 0.633 [0.618, 0.640] | 6.150 [5.935, 6.744] | 13.1 | 264.0 | ok |
| controlledburn-033 | 13.08 | 0.626 [0.617, 0.651] | 6.297 [5.803, 6.610] | 13.1 | 264.0 | ok |
| burnscars | 13.12 | 0.624 [0.608, 0.641] | 6.068 [5.778, 6.606] | 13.1 | 263.9 | ok |
| exactcover | 12.96 | 0.622 [0.613, 0.642] | 6.107 [5.789, 6.587] | 13.0 | 264.2 | ok |
| cbr | 17.89 | 0.856 [0.848, 0.872] | 8.424 [8.049, 9.000] | 18.0 | 251.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.93 | 8.50 | skarve | 11 | 10 | 55.39 |
| skarve-skv | 189.93 | 8.50 | terrio | 24 | none | -82.02 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.58 | — | 10.335 [9.919, 10.704] | 20.5 | 63.1 | ok |
| skarve-skv (P) | 1.99 | 0.097 [0.093, 0.101] | — | 1.9 | 51.1 | ok |
| exact-feature | 12.91 | 0.620 [0.615, 0.635] | 6.499 [6.150, 6.818] | 12.8 | 97.7 | ok |
| exact-raster | 52.81 | 2.565 [2.135, 2.623] | 26.145 [21.703, 27.974] | 52.7 | 134.1 | ok |
| gdal-feature | 12.91 | 0.629 [0.618, 0.633] | 6.431 [6.279, 6.761] | 12.9 | 97.5 | ok |
| gdal-raster | 72.39 | 3.522 [3.364, 3.599] | 36.582 [35.314, 37.580] | 72.3 | 172.6 | ok |
| terrio | 9.79 | 0.475 [0.471, 0.496] | 4.905 [4.767, 5.424] | 9.7 | 80.3 | ok |
| exactextractr | 24.58 | 1.204 [1.166, 1.236] | 12.520 [12.009, 13.156] | 25.0 | 587.1 | ok |
| controlledburn-rs | 13.27 | 0.644 [0.629, 0.656] | 6.668 [6.302, 7.034] | 13.2 | 263.9 | ok |
| controlledburn-033 | 13.19 | 0.636 [0.619, 0.655] | 6.639 [6.246, 7.029] | 13.1 | 263.8 | ok |
| burnscars | 13.38 | 0.651 [0.635, 0.659] | 6.756 [6.434, 7.009] | 13.4 | 264.0 | ok |
| exactcover | 13.08 | 0.635 [0.624, 0.652] | 6.631 [6.416, 6.796] | 13.0 | 264.0 | ok |
| cbr | 17.98 | 0.869 [0.859, 0.889] | 9.223 [8.662, 9.419] | 18.0 | 251.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 320.30 | 8.50 | skarve | 18 | none | -76.28 |
| skarve-skv | 320.30 | 8.50 | terrio | 42 | none | -215.65 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.90 | — | 13.694 [13.297, 13.997] | 67.1 | 67.5 | ok |
| skarve-skv (P) | 4.87 | 0.073 [0.071, 0.075] | — | 5.2 | 50.9 | ok |
| exact-feature | 26.51 | 0.396 [0.384, 0.402] | 5.364 [5.133, 5.585] | 51.8 | 130.8 | ok |
| exact-raster | 27.72 | 0.413 [0.407, 0.439] | 5.658 [5.524, 6.085] | 68.9 | 151.6 | ok |
| gdal-feature | 26.23 | 0.392 [0.384, 0.401] | 5.387 [5.103, 5.514] | 51.8 | 130.5 | ok |
| gdal-raster | 54.36 | 0.808 [0.801, 0.858] | 11.262 [10.663, 11.559] | 146.4 | 180.2 | ok |
| terrio | 28.50 | 0.422 [0.356, 0.441] | 5.672 [4.950, 6.189] | 42.6 | 109.6 | ok |
| exactextractr | 43.71 | 0.652 [0.611, 0.685] | 8.754 [8.489, 9.186] | 69.0 | 640.3 | ok |
| controlledburn-rs | 23.76 | 0.358 [0.344, 0.367] | 4.858 [4.727, 5.120] | 49.1 | 289.0 | ok |
| controlledburn-033 | 23.89 | 0.357 [0.348, 0.364] | 4.864 [4.719, 5.025] | 48.9 | 292.3 | ok |
| burnscars | 24.04 | 0.360 [0.349, 0.367] | 4.907 [4.707, 5.088] | 49.0 | 293.0 | ok |
| exactcover | 25.99 | 0.389 [0.372, 0.394] | 5.226 [5.010, 5.494] | 50.6 | 293.3 | ok |
| cbr | 32.01 | 0.479 [0.439, 0.544] | 6.605 [5.710, 7.331] | 57.0 | 328.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.93 | 8.50 | skarve | 4 | 4 | 615.00 |
| skarve-skv | 189.93 | 8.50 | controlledburn-rs | 11 | 11 | 57.37 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 64.99 | — | 14.116 [14.044, 14.478] | 65.0 | 68.0 | ok |
| skarve-skv (P) | 4.59 | 0.071 [0.069, 0.071] | — | 4.5 | 51.4 | ok |
| exact-feature | 44.29 | 0.679 [0.670, 0.690] | 9.602 [9.386, 9.795] | 44.3 | 115.4 | ok |
| exact-raster | 57.66 | 0.887 [0.876, 0.906] | 12.645 [12.368, 12.866] | 57.5 | 136.9 | ok |
| gdal-feature | 44.42 | 0.681 [0.677, 0.687] | 9.660 [9.544, 9.768] | 44.4 | 114.9 | ok |
| gdal-raster | 78.09 | 1.198 [1.186, 1.209] | 17.001 [16.450, 17.359] | 78.1 | 172.4 | ok |
| terrio | 32.78 | 0.500 [0.485, 0.519] | 7.064 [6.832, 7.364] | 32.8 | 98.0 | ok |
| exactextractr | 57.58 | 0.889 [0.858, 0.935] | 12.625 [11.751, 13.467] | 58.0 | 632.4 | ok |
| controlledburn-rs | 41.83 | 0.640 [0.623, 0.661] | 9.014 [8.758, 9.299] | 41.6 | 280.1 | ok |
| controlledburn-033 | 42.07 | 0.645 [0.635, 0.659] | 9.196 [8.953, 9.323] | 42.0 | 280.3 | ok |
| burnscars | 41.89 | 0.643 [0.627, 0.663] | 9.141 [8.783, 9.293] | 41.9 | 280.2 | ok |
| exactcover | 42.16 | 0.648 [0.639, 0.669] | 9.244 [8.646, 9.445] | 42.1 | 282.7 | ok |
| cbr | 48.16 | 0.742 [0.678, 0.771] | 10.389 [9.722, 11.175] | 48.0 | 317.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 320.30 | 8.50 | skarve | 6 | 6 | 466.86 |
| skarve-skv | 320.30 | 8.50 | terrio | 12 | 12 | 45.91 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 58.00 | — | 2.357 [2.311, 2.481] | 166.5 | 98.1 | ok |
| skarve-skv (P) | 24.61 | 0.424 [0.403, 0.433] | — | 39.4 | 59.0 | ok |
| exact-feature | 107.04 | 1.862 [1.690, 1.886] | 4.345 [4.274, 4.428] | 107.0 | 130.2 | ok |
| exact-raster | 74.37 | 1.286 [1.190, 1.306] | 3.027 [2.953, 3.042] | 116.5 | 144.5 | ok |
| gdal-feature | 95.83 | 1.663 [1.494, 1.680] | 3.894 [3.844, 3.955] | 94.6 | 128.1 | ok |
| gdal-raster | 90.50 | 1.574 [1.460, 1.595] | 3.642 [3.624, 3.728] | 179.8 | 179.9 | ok |
| terrio | 40.79 | 0.690 [0.640, 0.722] | 1.642 [1.480, 1.681] | 99.7 | 128.6 | ok |
| exactextractr | 142.68 | 2.395 [2.256, 2.562] | 5.757 [5.598, 5.843] | 185.0 | 952.4 | ok |
| controlledburn-rs | 48.59 | 0.822 [0.781, 0.852] | 1.972 [1.904, 2.027] | 102.2 | 380.7 | ok |
| controlledburn-033 | 48.93 | 0.823 [0.778, 0.861] | 1.966 [1.903, 2.007] | 102.1 | 378.5 | ok |
| burnscars | 48.78 | 0.830 [0.771, 0.855] | 1.959 [1.929, 1.988] | 106.2 | 378.6 | ok |
| exactcover | 46.95 | 0.814 [0.753, 0.837] | 1.920 [1.901, 2.008] | 101.2 | 375.7 | ok |
| cbr | 181.61 | 3.029 [2.886, 3.300] | 7.051 [6.795, 8.117] | 224.0 | 517.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.93 | 8.50 | skarve | 6 | 6 | 259.33 |
| skarve-skv | 189.93 | 8.50 | terrio | 12 | 13 | 11.28 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 90.02 | — | 2.742 [2.714, 2.777] | 89.9 | 75.9 | ok |
| skarve-skv (P) | 32.93 | 0.365 [0.360, 0.369] | — | 32.8 | 54.5 | ok |
| exact-feature | 107.84 | 1.189 [1.183, 1.199] | 3.276 [3.231, 3.294] | 107.8 | 120.5 | ok |
| exact-raster | 97.19 | 1.073 [1.068, 1.091] | 2.964 [2.936, 2.975] | 97.1 | 136.1 | ok |
| gdal-feature | 94.21 | 1.045 [1.032, 1.052] | 2.866 [2.847, 2.889] | 94.1 | 119.9 | ok |
| gdal-raster | 114.12 | 1.259 [1.247, 1.282] | 3.480 [3.447, 3.519] | 113.8 | 172.4 | ok |
| terrio | 70.32 | 0.779 [0.771, 0.783] | 2.137 [2.117, 2.164] | 70.1 | 133.1 | ok |
| exactextractr | 164.61 | 1.837 [1.790, 1.932] | 5.002 [4.887, 5.207] | 165.0 | 925.1 | ok |
| controlledburn-rs | 85.16 | 0.939 [0.917, 0.963] | 2.610 [2.511, 2.630] | 85.2 | 367.8 | ok |
| controlledburn-033 | 85.64 | 0.951 [0.933, 0.958] | 2.606 [2.559, 2.632] | 85.3 | 367.8 | ok |
| burnscars | 87.40 | 0.964 [0.944, 0.991] | 2.655 [2.597, 2.704] | 87.0 | 368.0 | ok |
| exactcover | 85.04 | 0.940 [0.917, 0.954] | 2.585 [2.488, 2.614] | 84.9 | 367.9 | ok |
| cbr | 198.97 | 2.197 [2.139, 2.377] | 6.091 [5.866, 6.489] | 199.0 | 524.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 320.30 | 8.50 | skarve | 6 | 6 | 424.78 |
| skarve-skv | 320.30 | 8.50 | terrio | 9 | 9 | 164.85 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 111.53 | — | 5.474 [5.254, 5.843] | 400.3 | 118.8 | ok |
| skarve-skv (P) | 20.30 | 0.183 [0.171, 0.190] | — | 60.9 | 60.9 | ok |
| exact-feature | 282.99 | 2.552 [2.450, 2.581] | 13.944 [13.434, 14.600] | 277.4 | 140.1 | ok |
| exact-raster | 203.43 | 1.831 [1.780, 1.841] | 10.021 [9.618, 10.566] | 245.4 | 162.8 | ok |
| gdal-feature | 186.84 | 1.662 [1.616, 1.707] | 9.252 [8.780, 9.626] | 181.1 | 141.4 | ok |
| gdal-raster | 174.52 | 1.565 [1.525, 1.578] | 8.607 [8.222, 9.030] | 269.1 | 180.7 | ok |
| terrio | 45.33 | 0.402 [0.393, 0.437] | 2.295 [2.152, 2.376] | 113.1 | 153.7 | ok |
| exactextractr | 408.10 | 3.596 [3.532, 3.871] | 20.453 [18.977, 21.552] | 400.0 | 661.5 | ok |
| controlledburn-rs | 74.31 | 0.664 [0.647, 0.681] | 3.680 [3.520, 3.809] | 182.8 | 377.7 | ok |
| controlledburn-033 | 74.21 | 0.660 [0.640, 0.727] | 3.724 [3.514, 3.847] | 181.1 | 377.6 | ok |
| burnscars | 72.47 | 0.650 [0.629, 0.661] | 3.585 [3.435, 3.752] | 192.4 | 372.4 | ok |
| exactcover | 65.79 | 0.587 [0.571, 0.607] | 3.265 [3.086, 3.401] | 164.3 | 372.2 | ok |
| cbr | 252.29 | 2.248 [2.176, 2.367] | 12.663 [12.063, 13.307] | 319.0 | 473.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.93 | 8.50 | skarve | 3 | 3 | 1,012.77 |
| skarve-skv | 189.93 | 8.50 | terrio | 8 | 8 | 149.08 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 97.20 | — | 2.187 [2.176, 2.202] | 97.2 | 81.7 | ok |
| skarve-skv (P) | 44.38 | 0.457 [0.454, 0.460] | — | 44.3 | 54.6 | ok |
| exact-feature | 268.80 | 2.760 [2.745, 2.781] | 6.051 [6.002, 6.111] | 268.8 | 122.5 | ok |
| exact-raster | 226.00 | 2.323 [2.305, 2.335] | 5.093 [5.064, 5.119] | 225.9 | 139.2 | ok |
| gdal-feature | 171.68 | 1.761 [1.730, 1.771] | 3.868 [3.772, 3.895] | 171.6 | 122.3 | ok |
| gdal-raster | 195.61 | 2.012 [1.998, 2.018] | 4.411 [4.383, 4.429] | 195.5 | 173.1 | ok |
| terrio | 86.38 | 0.883 [0.875, 0.905] | 1.958 [1.906, 1.977] | 86.3 | 138.6 | ok |
| exactextractr | 393.32 | 4.038 [3.921, 4.163] | 8.862 [8.564, 9.029] | 393.0 | 638.0 | ok |
| controlledburn-rs | 106.55 | 1.096 [1.079, 1.108] | 2.407 [2.360, 2.444] | 106.4 | 363.8 | ok |
| controlledburn-033 | 107.24 | 1.105 [1.089, 1.110] | 2.420 [2.380, 2.436] | 107.2 | 364.0 | ok |
| burnscars | 115.68 | 1.189 [1.166, 1.193] | 2.604 [2.543, 2.621] | 115.6 | 364.1 | ok |
| exactcover | 95.65 | 0.980 [0.956, 0.986] | 2.144 [2.091, 2.174] | 95.6 | 363.7 | ok |
| cbr | 300.47 | 3.086 [3.031, 3.107] | 6.789 [6.610, 6.831] | 301.0 | 451.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 320.30 | 8.50 | skarve | 7 | 7 | 365.73 |
| skarve-skv | 320.30 | 8.50 | terrio | 8 | 8 | 226.91 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.35 | — | 6.440 [6.343, 6.524] | 71.6 | 68.8 | ok |
| skarve-skv (P) | 11.10 | 0.155 [0.153, 0.158] | — | 12.2 | 53.9 | ok |
| exact-feature | 52.48 | 0.735 [0.693, 0.745] | 4.716 [4.464, 4.810] | 52.5 | 117.1 | ok |
| exact-raster | 33.46 | 0.469 [0.466, 0.475] | 3.016 [2.992, 3.060] | 75.6 | 143.5 | ok |
| gdal-feature | 51.91 | 0.726 [0.724, 0.732] | 4.681 [4.623, 4.808] | 52.0 | 110.2 | ok |
| gdal-raster | 60.49 | 0.848 [0.837, 0.865] | 5.449 [5.390, 5.627] | 151.3 | 178.9 | ok |
| terrio | 41.83 | 0.583 [0.533, 0.612] | 3.757 [3.401, 3.965] | 66.3 | 113.7 | ok |
| exactextractr | 57.60 | 0.809 [0.794, 0.874] | 5.268 [5.114, 5.666] | 84.0 | 672.2 | ok |
| controlledburn-rs | 28.99 | 0.407 [0.397, 0.414] | 2.616 [2.573, 2.694] | 54.3 | 297.3 | ok |
| controlledburn-033 | 29.34 | 0.412 [0.402, 0.420] | 2.653 [2.617, 2.692] | 55.2 | 297.3 | ok |
| burnscars | 27.43 | 0.383 [0.379, 0.388] | 2.473 [2.437, 2.511] | 56.6 | 301.0 | ok |
| exactcover | 26.87 | 0.377 [0.370, 0.381] | 2.421 [2.367, 2.496] | 54.8 | 305.8 | ok |
| cbr | 38.90 | 0.537 [0.520, 0.614] | 3.566 [3.337, 3.956] | 66.0 | 326.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.93 | 8.50 | skarve | 4 | 4 | 595.39 |
| skarve-skv | 189.93 | 8.50 | exactcover | 13 | 12 | 15.51 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 69.95 | — | 6.200 [6.149, 6.325] | 69.9 | 69.7 | ok |
| skarve-skv (P) | 11.24 | 0.161 [0.158, 0.163] | — | 11.2 | 53.4 | ok |
| exact-feature | 48.40 | 0.692 [0.686, 0.702] | 4.326 [4.251, 4.403] | 48.4 | 107.1 | ok |
| exact-raster | 56.87 | 0.816 [0.802, 0.828] | 5.067 [4.997, 5.149] | 56.8 | 139.0 | ok |
| gdal-feature | 48.52 | 0.696 [0.678, 0.719] | 4.312 [4.231, 4.434] | 47.9 | 107.3 | ok |
| gdal-raster | 85.26 | 1.216 [1.199, 1.244] | 7.641 [7.440, 7.673] | 85.2 | 171.2 | ok |
| terrio | 53.69 | 0.770 [0.756, 0.782] | 4.781 [4.730, 4.860] | 53.5 | 96.5 | ok |
| exactextractr | 73.55 | 1.045 [1.005, 1.131] | 6.488 [6.224, 7.193] | 74.0 | 657.2 | ok |
| controlledburn-rs | 47.47 | 0.681 [0.667, 0.697] | 4.284 [4.128, 4.332] | 47.4 | 287.0 | ok |
| controlledburn-033 | 47.80 | 0.680 [0.661, 0.697] | 4.262 [4.140, 4.340] | 47.8 | 286.7 | ok |
| burnscars | 48.33 | 0.690 [0.680, 0.699] | 4.284 [4.164, 4.391] | 48.1 | 287.9 | ok |
| exactcover | 46.54 | 0.663 [0.642, 0.680] | 4.076 [3.985, 4.222] | 46.5 | 288.2 | ok |
| cbr | 57.28 | 0.819 [0.773, 0.839] | 5.135 [4.790, 5.222] | 57.0 | 316.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 320.30 | 8.50 | skarve | 6 | 6 | 442.06 |
| skarve-skv | 320.30 | 8.50 | exactcover | 10 | 10 | 134.65 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.76 | — | 1.509 [1.486, 1.587] | 95.4 | 87.4 | ok |
| skarve-skv (P) | 18.90 | 0.663 [0.630, 0.673] | — | 58.9 | 63.9 | ok |
| exact-feature | 242.37 | 8.336 [8.124, 8.628] | 12.808 [12.418, 12.953] | 243.5 | 162.3 | ok |
| exact-raster | 160.59 | 5.597 [5.278, 5.731] | 8.455 [8.340, 8.642] | 186.0 | 147.5 | ok |
| gdal-feature | 75.41 | 2.605 [2.458, 2.704] | 3.992 [3.880, 4.069] | 82.6 | 125.9 | ok |
| gdal-raster | 62.29 | 2.186 [2.094, 2.227] | 3.297 [3.234, 3.362] | 131.4 | 167.6 | ok |
| terrio | 50.45 | 1.742 [1.652, 1.797] | 2.664 [2.606, 2.730] | 146.8 | 164.2 | ok |
| exactextractr | 510.68 | 17.450 [16.335, 18.242] | 26.864 [25.408, 27.295] | 537.0 | 934.1 | ok |
| controlledburn-rs | 72.06 | 2.546 [2.380, 2.583] | 3.808 [3.761, 3.872] | 154.9 | 405.6 | ok |
| controlledburn-033 | 73.00 | 2.558 [2.407, 2.598] | 3.846 [3.818, 3.932] | 154.7 | 404.5 | ok |
| burnscars | 69.60 | 2.420 [2.289, 2.483] | 3.650 [3.617, 3.815] | 166.8 | 395.5 | ok |
| exactcover | 55.45 | 1.924 [1.846, 1.969] | 2.930 [2.847, 2.970] | 111.1 | 397.6 | ok |
| cbr | 297.28 | 9.928 [6.463, 10.889] | 15.901 [9.902, 16.758] | 364.0 | 527.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 61.41 | 2.21 | skarve | 7 | 6 | 72.00 |
| skarve-skv | 61.41 | 2.21 | terrio | 2 | 2 | 349.42 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 52.52 | — | 1.438 [1.425, 1.460] | 52.4 | 74.1 | ok |
| skarve-skv (P) | 36.34 | 0.695 [0.685, 0.702] | — | 36.3 | 57.7 | ok |
| exact-feature | 222.92 | 4.265 [4.185, 4.286] | 6.149 [6.049, 6.214] | 222.8 | 122.4 | ok |
| exact-raster | 170.10 | 3.269 [3.216, 3.305] | 4.697 [4.656, 4.759] | 170.0 | 147.5 | ok |
| gdal-feature | 44.01 | 0.842 [0.830, 0.855] | 1.217 [1.207, 1.233] | 43.9 | 119.4 | ok |
| gdal-raster | 82.98 | 1.584 [1.540, 1.610] | 2.292 [2.215, 2.316] | 82.9 | 187.0 | ok |
| terrio | 99.25 | 1.900 [1.865, 1.919] | 2.723 [2.704, 2.746] | 99.1 | 142.8 | ok |
| exactextractr | 522.53 | 9.998 [9.466, 10.237] | 14.511 [13.739, 14.851] | 523.0 | 904.1 | ok |
| controlledburn-rs | 105.01 | 2.013 [1.990, 2.034] | 2.899 [2.887, 2.915] | 104.9 | 382.7 | ok |
| controlledburn-033 | 104.99 | 1.997 [1.984, 2.040] | 2.909 [2.858, 2.948] | 105.0 | 383.2 | ok |
| burnscars | 124.91 | 2.385 [2.329, 2.416] | 3.455 [3.346, 3.508] | 124.9 | 382.0 | ok |
| exactcover | 83.11 | 1.595 [1.566, 1.630] | 2.301 [2.242, 2.387] | 83.1 | 382.1 | ok |
| cbr | 325.33 | 6.109 [4.301, 6.470] | 8.825 [6.245, 9.446] | 325.0 | 504.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 109.47 | 2.21 | skarve | 7 | 7 | 100.33 |
| skarve-skv | 109.47 | 2.21 | gdal-feature | 15 | none | -1.97 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.24 | — | 1.015 [0.907, 1.165] | 51.2 | 61.1 | ok |
| skarve-skv (P) | 22.86 | 0.985 [0.858, 1.102] | — | 48.9 | 61.2 | ok |
| exact-feature | 47.35 | 2.032 [1.788, 2.062] | 2.070 [1.833, 2.085] | 47.4 | 95.4 | ok |
| exact-raster | 40.36 | 1.736 [1.529, 1.752] | 1.761 [1.575, 1.779] | 40.4 | 98.2 | ok |
| gdal-feature | 27.25 | 1.173 [1.020, 1.185] | 1.188 [1.064, 1.202] | 27.3 | 93.7 | ok |
| gdal-raster | 27.61 | 1.188 [1.042, 1.205] | 1.204 [1.078, 1.216] | 27.6 | 96.4 | ok |
| terrio | 35.96 | 1.538 [1.348, 1.569] | 1.565 [1.396, 1.588] | 124.6 | 89.6 | ok |
| exactextractr | 89.80 | 3.896 [3.408, 4.046] | 3.866 [3.398, 4.093] | 89.0 | 607.2 | ok |
| controlledburn-rs | 16.86 | 0.712 [0.630, 0.738] | 0.730 [0.646, 0.750] | 22.6 | 274.0 | ok |
| controlledburn-033 | 15.55 | 0.654 [0.586, 0.675] | 0.681 [0.593, 0.687] | 21.2 | 274.3 | ok |
| burnscars | 15.70 | 0.665 [0.603, 0.680] | 0.684 [0.599, 0.694] | 23.7 | 274.0 | ok |
| exactcover | 16.36 | 0.698 [0.600, 0.722] | 0.684 [0.639, 0.717] | 25.7 | 273.8 | ok |
| cbr | 19.73 | 0.823 [0.775, 0.876] | 0.857 [0.761, 0.913] | 25.0 | 266.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.76 | 0.12 | skarve | 16 | 2 | 1.45 |
| skarve-skv | 5.76 | 0.12 | controlledburn-033 | no finite | none | -113.24 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.59 | — | 0.965 [0.958, 0.978] | 40.5 | 55.9 | ok |
| skarve-skv (P) | 42.02 | 1.036 [1.023, 1.044] | — | 42.0 | 56.1 | ok |
| exact-feature | 46.78 | 1.151 [1.142, 1.166] | 1.106 [1.101, 1.132] | 46.7 | 95.6 | ok |
| exact-raster | 40.59 | 1.002 [0.988, 1.006] | 0.970 [0.951, 0.982] | 40.5 | 98.0 | ok |
| gdal-feature | 27.22 | 0.671 [0.664, 0.674] | 0.647 [0.641, 0.658] | 27.2 | 93.8 | ok |
| gdal-raster | 27.66 | 0.681 [0.678, 0.687] | 0.661 [0.652, 0.666] | 27.6 | 96.6 | ok |
| terrio | 82.89 | 2.041 [2.023, 2.064] | 1.973 [1.952, 2.012] | 82.9 | 85.8 | ok |
| exactextractr | 88.68 | 2.182 [2.165, 2.300] | 2.122 [2.097, 2.201] | 88.0 | 606.9 | ok |
| controlledburn-rs | 18.23 | 0.450 [0.441, 0.457] | 0.434 [0.425, 0.441] | 18.2 | 273.0 | ok |
| controlledburn-033 | 19.57 | 0.483 [0.480, 0.490] | 0.468 [0.458, 0.476] | 19.4 | 272.9 | ok |
| burnscars | 19.71 | 0.488 [0.478, 0.497] | 0.471 [0.463, 0.480] | 19.7 | 273.0 | ok |
| exactcover | 22.14 | 0.545 [0.535, 0.553] | 0.524 [0.515, 0.539] | 22.1 | 273.1 | ok |
| cbr | 22.01 | 0.549 [0.519, 0.564] | 0.522 [0.501, 0.544] | 22.0 | 264.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.82 | 0.12 | skarve | no finite | none | -24.11 |
| skarve-skv | 5.82 | 0.12 | controlledburn-rs | no finite | none | -315.07 |

## Rust coverage versions and R binding · [gha-52073626015-161013871994](https://github.com/FlorentCf/skarve/actions/runs/52073626015/job/161013871994)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • AMD EPYC 7763 64-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/cf640c55d053d4855c5adf582a002d77f15da702)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 29.24 | — | 12.173 [11.849, 12.350] | 29.7 | 56.7 | ok |
| skarve-skv (P) | 2.41 | 0.082 [0.081, 0.084] | — | 2.8 | 50.8 | ok |
| exact-feature | 13.05 | 0.447 [0.442, 0.453] | 5.434 [5.223, 5.558] | 13.1 | 97.6 | ok |
| exact-raster | 21.48 | 0.738 [0.724, 0.775] | 8.969 [8.653, 9.680] | 65.7 | 142.2 | ok |
| gdal-feature | 13.17 | 0.451 [0.445, 0.454] | 5.430 [5.317, 5.582] | 13.2 | 97.3 | ok |
| gdal-raster | 52.14 | 1.785 [1.720, 1.954] | 21.665 [20.375, 23.769] | 153.5 | 178.2 | ok |
| terrio | 11.40 | 0.388 [0.385, 0.393] | 4.757 [4.563, 4.801] | 13.6 | 80.1 | ok |
| exactextractr | 27.86 | 0.957 [0.947, 1.033] | 11.715 [11.219, 12.568] | 28.0 | 587.1 | ok |
| controlledburn-rs | 13.27 | 0.455 [0.451, 0.460] | 5.564 [5.303, 5.643] | 13.3 | 262.9 | ok |
| controlledburn-033 | 13.40 | 0.458 [0.451, 0.463] | 5.549 [5.208, 5.703] | 13.4 | 263.1 | ok |
| burnscars | 13.25 | 0.454 [0.447, 0.461] | 5.433 [5.279, 5.648] | 13.3 | 263.1 | ok |
| exactcover | 13.28 | 0.454 [0.448, 0.460] | 5.506 [5.303, 5.655] | 13.3 | 263.2 | ok |
| cbr | 19.69 | 0.672 [0.667, 0.678] | 8.219 [7.887, 8.348] | 20.0 | 252.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.04 | 8.50 | skarve | 10 | 10 | 89.97 |
| skarve-skv | 261.04 | 8.50 | terrio | 30 | none | -141.15 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 29.44 | — | 12.207 [11.678, 12.658] | 29.4 | 63.1 | ok |
| skarve-skv (P) | 2.43 | 0.082 [0.079, 0.086] | — | 2.4 | 50.9 | ok |
| exact-feature | 13.14 | 0.446 [0.438, 0.455] | 5.435 [5.102, 5.663] | 13.1 | 97.7 | ok |
| exact-raster | 41.76 | 1.421 [1.406, 1.702] | 17.627 [16.221, 19.871] | 41.8 | 134.1 | ok |
| gdal-feature | 13.28 | 0.452 [0.446, 0.463] | 5.525 [5.391, 5.715] | 13.3 | 97.2 | ok |
| gdal-raster | 84.56 | 2.850 [2.771, 2.930] | 34.464 [31.524, 36.080] | 84.5 | 172.4 | ok |
| terrio | 10.64 | 0.357 [0.354, 0.368] | 4.352 [4.173, 4.607] | 10.6 | 80.0 | ok |
| exactextractr | 28.21 | 0.957 [0.940, 0.981] | 11.813 [11.416, 12.317] | 28.0 | 587.1 | ok |
| controlledburn-rs | 13.52 | 0.459 [0.449, 0.465] | 5.639 [5.370, 5.787] | 13.5 | 262.9 | ok |
| controlledburn-033 | 13.52 | 0.460 [0.447, 0.465] | 5.595 [5.311, 5.861] | 13.5 | 262.8 | ok |
| burnscars | 13.54 | 0.457 [0.451, 0.466] | 5.551 [5.303, 5.860] | 13.5 | 262.8 | ok |
| exactcover | 13.38 | 0.455 [0.452, 0.459] | 5.537 [5.397, 5.828] | 13.3 | 263.1 | ok |
| cbr | 19.73 | 0.670 [0.662, 0.675] | 8.167 [7.872, 8.465] | 20.0 | 251.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 428.89 | 8.50 | skarve | 16 | none | -74.21 |
| skarve-skv | 428.89 | 8.50 | terrio | 53 | none | -319.52 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 96.13 | — | 15.703 [15.526, 15.888] | 96.6 | 67.6 | ok |
| skarve-skv (P) | 6.11 | 0.064 [0.063, 0.064] | — | 6.5 | 51.0 | ok |
| exact-feature | 29.05 | 0.302 [0.293, 0.303] | 4.759 [4.651, 4.834] | 55.9 | 128.2 | ok |
| exact-raster | 29.42 | 0.304 [0.303, 0.316] | 4.818 [4.760, 4.959] | 73.5 | 151.5 | ok |
| gdal-feature | 27.44 | 0.286 [0.282, 0.290] | 4.472 [4.428, 4.555] | 54.4 | 131.3 | ok |
| gdal-raster | 62.03 | 0.645 [0.632, 0.661] | 10.206 [9.927, 10.258] | 171.9 | 180.4 | ok |
| terrio | 27.53 | 0.287 [0.284, 0.305] | 4.516 [4.430, 4.789] | 39.0 | 109.4 | ok |
| exactextractr | 47.77 | 0.498 [0.477, 0.528] | 7.847 [7.560, 8.422] | 76.0 | 634.0 | ok |
| controlledburn-rs | 26.10 | 0.271 [0.269, 0.275] | 4.286 [4.247, 4.320] | 52.3 | 288.0 | ok |
| controlledburn-033 | 26.03 | 0.271 [0.267, 0.279] | 4.275 [4.149, 4.377] | 52.5 | 287.7 | ok |
| burnscars | 26.08 | 0.271 [0.264, 0.278] | 4.266 [4.137, 4.384] | 52.4 | 291.2 | ok |
| exactcover | 28.53 | 0.297 [0.292, 0.313] | 4.673 [4.561, 4.924] | 54.1 | 297.9 | ok |
| cbr | 35.04 | 0.364 [0.340, 0.427] | 5.697 [5.372, 6.807] | 62.0 | 326.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.04 | 8.50 | skarve | 3 | 3 | 911.57 |
| skarve-skv | 261.04 | 8.50 | controlledburn-033 | 14 | 13 | 0.67 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 94.98 | — | 15.930 [14.990, 16.722] | 94.9 | 67.7 | ok |
| skarve-skv (P) | 5.97 | 0.063 [0.060, 0.067] | — | 5.9 | 51.3 | ok |
| exact-feature | 47.25 | 0.498 [0.489, 0.502] | 7.944 [7.416, 8.171] | 47.2 | 111.9 | ok |
| exact-raster | 62.28 | 0.654 [0.636, 0.659] | 10.438 [9.730, 10.657] | 62.1 | 136.7 | ok |
| gdal-feature | 47.04 | 0.495 [0.486, 0.499] | 7.902 [7.414, 8.023] | 47.0 | 114.8 | ok |
| gdal-raster | 91.71 | 0.967 [0.956, 0.973] | 15.408 [14.937, 15.637] | 91.6 | 172.1 | ok |
| terrio | 38.63 | 0.405 [0.395, 0.414] | 6.401 [6.097, 6.708] | 38.6 | 97.4 | ok |
| exactextractr | 62.81 | 0.649 [0.616, 0.695] | 10.134 [9.187, 11.358] | 62.0 | 632.3 | ok |
| controlledburn-rs | 46.23 | 0.487 [0.470, 0.490] | 7.771 [7.285, 7.837] | 46.2 | 279.2 | ok |
| controlledburn-033 | 46.20 | 0.485 [0.469, 0.488] | 7.748 [7.264, 7.838] | 46.2 | 279.3 | ok |
| burnscars | 46.04 | 0.485 [0.473, 0.487] | 7.760 [7.265, 7.806] | 46.0 | 279.2 | ok |
| exactcover | 45.55 | 0.478 [0.469, 0.482] | 7.636 [7.162, 7.744] | 45.5 | 281.7 | ok |
| cbr | 52.47 | 0.545 [0.479, 0.618] | 8.565 [7.655, 9.265] | 52.0 | 317.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 428.89 | 8.50 | skarve | 5 | 5 | 749.29 |
| skarve-skv | 428.89 | 8.50 | terrio | 14 | none | -5.92 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.26 | — | 2.500 [2.374, 2.608] | 235.0 | 101.1 | ok |
| skarve-skv (P) | 32.94 | 0.400 [0.383, 0.421] | — | 52.6 | 59.3 | ok |
| exact-feature | 139.35 | 1.672 [1.600, 1.771] | 4.239 [4.179, 4.383] | 139.7 | 128.4 | ok |
| exact-raster | 95.72 | 1.157 [1.107, 1.222] | 2.919 [2.845, 2.986] | 140.3 | 144.7 | ok |
| gdal-feature | 110.73 | 1.327 [1.286, 1.410] | 3.364 [3.296, 3.442] | 111.4 | 127.9 | ok |
| gdal-raster | 105.64 | 1.261 [1.228, 1.334] | 3.209 [3.153, 3.270] | 207.2 | 180.1 | ok |
| terrio | 50.72 | 0.613 [0.531, 0.644] | 1.496 [1.327, 1.656] | 129.6 | 133.4 | ok |
| exactextractr | 189.61 | 2.305 [2.119, 2.528] | 5.849 [5.099, 6.218] | 232.0 | 950.2 | ok |
| controlledburn-rs | 49.89 | 0.600 [0.575, 0.642] | 1.493 [1.465, 1.549] | 110.5 | 379.7 | ok |
| controlledburn-033 | 48.86 | 0.593 [0.573, 0.621] | 1.481 [1.449, 1.501] | 110.4 | 377.9 | ok |
| burnscars | 49.76 | 0.602 [0.589, 0.626] | 1.500 [1.473, 1.558] | 115.4 | 376.7 | ok |
| exactcover | 47.68 | 0.575 [0.539, 0.610] | 1.443 [1.408, 1.479] | 106.9 | 376.5 | ok |
| cbr | 213.99 | 2.609 [2.349, 2.789] | 6.744 [6.058, 7.170] | 269.0 | 517.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.04 | 8.50 | skarve | 6 | 5 | 401.59 |
| skarve-skv | 261.04 | 8.50 | exactcover | 18 | none | -60.36 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 129.65 | — | 2.926 [2.895, 2.987] | 129.6 | 76.0 | ok |
| skarve-skv (P) | 44.59 | 0.342 [0.335, 0.345] | — | 44.6 | 54.6 | ok |
| exact-feature | 142.53 | 1.097 [1.085, 1.129] | 3.188 [3.148, 3.391] | 142.5 | 119.4 | ok |
| exact-raster | 114.74 | 0.886 [0.876, 0.889] | 2.588 [2.564, 2.609] | 114.7 | 136.8 | ok |
| gdal-feature | 112.23 | 0.863 [0.857, 0.870] | 2.520 [2.504, 2.552] | 112.2 | 119.7 | ok |
| gdal-raster | 136.81 | 1.055 [1.048, 1.060] | 3.071 [3.053, 3.106] | 136.7 | 172.1 | ok |
| terrio | 83.25 | 0.631 [0.627, 0.656] | 1.879 [1.836, 1.924] | 83.2 | 124.2 | ok |
| exactextractr | 214.38 | 1.652 [1.545, 1.693] | 4.853 [4.531, 4.962] | 215.0 | 928.9 | ok |
| controlledburn-rs | 92.29 | 0.710 [0.678, 0.715] | 2.082 [1.963, 2.098] | 92.3 | 366.7 | ok |
| controlledburn-033 | 92.74 | 0.715 [0.703, 0.720] | 2.082 [2.044, 2.112] | 92.5 | 366.5 | ok |
| burnscars | 95.63 | 0.737 [0.720, 0.753] | 2.155 [2.125, 2.186] | 95.6 | 366.9 | ok |
| exactcover | 90.97 | 0.701 [0.677, 0.708] | 2.033 [1.984, 2.060] | 90.8 | 366.7 | ok |
| cbr | 211.96 | 1.623 [1.570, 1.701] | 4.761 [4.593, 4.836] | 212.0 | 512.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 428.89 | 8.50 | skarve | 6 | 5 | 684.75 |
| skarve-skv | 428.89 | 8.50 | terrio | 12 | 11 | 81.19 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 160.06 | — | 6.304 [5.986, 6.414] | 552.3 | 110.0 | ok |
| skarve-skv (P) | 25.16 | 0.159 [0.156, 0.167] | — | 84.7 | 61.5 | ok |
| exact-feature | 437.62 | 2.743 [2.708, 2.883] | 17.410 [17.232, 17.471] | 439.9 | 134.8 | ok |
| exact-raster | 293.09 | 1.839 [1.811, 1.923] | 11.622 [11.581, 11.820] | 337.4 | 164.2 | ok |
| gdal-feature | 221.30 | 1.387 [1.370, 1.433] | 8.820 [8.714, 8.946] | 224.7 | 134.1 | ok |
| gdal-raster | 217.30 | 1.404 [1.347, 1.421] | 8.695 [8.483, 8.953] | 327.8 | 180.9 | ok |
| terrio | 53.90 | 0.344 [0.329, 0.363] | 2.116 [2.092, 2.247] | 148.6 | 155.5 | ok |
| exactextractr | 625.09 | 3.936 [3.875, 4.138] | 24.816 [24.504, 25.544] | 627.0 | 650.8 | ok |
| controlledburn-rs | 82.14 | 0.516 [0.506, 0.542] | 3.257 [3.165, 3.296] | 209.5 | 376.2 | ok |
| controlledburn-033 | 81.36 | 0.510 [0.501, 0.532] | 3.231 [3.129, 3.273] | 207.7 | 376.5 | ok |
| burnscars | 79.41 | 0.497 [0.491, 0.524] | 3.176 [3.112, 3.211] | 220.8 | 371.1 | ok |
| exactcover | 69.85 | 0.440 [0.430, 0.460] | 2.785 [2.647, 2.808] | 182.2 | 371.3 | ok |
| cbr | 300.73 | 1.881 [1.716, 1.997] | 11.913 [10.814, 12.096] | 378.0 | 479.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.04 | 8.50 | skarve | 2 | 2 | 1,454.43 |
| skarve-skv | 261.04 | 8.50 | terrio | 10 | 9 | 114.98 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 138.55 | — | 2.253 [2.221, 2.282] | 138.5 | 80.3 | ok |
| skarve-skv (P) | 61.61 | 0.444 [0.438, 0.450] | — | 61.5 | 55.7 | ok |
| exact-feature | 432.72 | 3.118 [3.053, 3.170] | 7.033 [6.968, 7.143] | 432.7 | 122.3 | ok |
| exact-raster | 313.77 | 2.265 [2.204, 2.351] | 5.093 [5.050, 5.253] | 313.7 | 139.1 | ok |
| gdal-feature | 212.11 | 1.537 [1.497, 1.544] | 3.450 [3.416, 3.464] | 212.0 | 120.0 | ok |
| gdal-raster | 241.41 | 1.750 [1.706, 1.764] | 3.919 [3.907, 3.970] | 241.4 | 172.9 | ok |
| terrio | 105.99 | 0.764 [0.749, 0.792] | 1.720 [1.708, 1.781] | 105.9 | 145.4 | ok |
| exactextractr | 602.07 | 4.327 [4.241, 4.413] | 9.725 [9.615, 9.962] | 601.0 | 635.2 | ok |
| controlledburn-rs | 120.51 | 0.869 [0.844, 0.880] | 1.960 [1.945, 1.976] | 120.5 | 362.9 | ok |
| controlledburn-033 | 121.02 | 0.872 [0.845, 0.880] | 1.967 [1.950, 1.982] | 120.9 | 362.8 | ok |
| burnscars | 129.79 | 0.930 [0.909, 0.947] | 2.112 [2.076, 2.130] | 129.7 | 363.0 | ok |
| exactcover | 102.97 | 0.742 [0.718, 0.753] | 1.670 [1.659, 1.694] | 102.9 | 362.8 | ok |
| cbr | 340.28 | 2.453 [2.386, 2.469] | 5.527 [5.443, 5.619] | 341.0 | 452.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 428.89 | 8.50 | skarve | 6 | 6 | 581.26 |
| skarve-skv | 428.89 | 8.50 | exactcover | 11 | 11 | 107.89 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 102.26 | — | 7.171 [7.059, 7.247] | 102.7 | 68.9 | ok |
| skarve-skv (P) | 14.24 | 0.139 [0.138, 0.142] | — | 15.8 | 54.0 | ok |
| exact-feature | 58.18 | 0.568 [0.562, 0.585] | 4.103 [4.015, 4.179] | 58.3 | 117.0 | ok |
| exact-raster | 38.64 | 0.380 [0.377, 0.400] | 2.731 [2.700, 2.884] | 83.3 | 143.6 | ok |
| gdal-feature | 56.79 | 0.555 [0.548, 0.560] | 3.990 [3.938, 4.072] | 56.9 | 120.2 | ok |
| gdal-raster | 66.87 | 0.655 [0.648, 0.671] | 4.718 [4.675, 4.798] | 169.8 | 179.3 | ok |
| terrio | 48.95 | 0.478 [0.464, 0.538] | 3.482 [3.355, 3.804] | 78.1 | 113.2 | ok |
| exactextractr | 66.21 | 0.643 [0.631, 0.699] | 4.620 [4.520, 4.978] | 94.0 | 670.9 | ok |
| controlledburn-rs | 31.55 | 0.309 [0.303, 0.320] | 2.224 [2.168, 2.334] | 58.7 | 296.7 | ok |
| controlledburn-033 | 32.20 | 0.315 [0.308, 0.320] | 2.272 [2.198, 2.309] | 59.2 | 296.0 | ok |
| burnscars | 29.67 | 0.289 [0.282, 0.293] | 2.078 [2.054, 2.100] | 61.4 | 300.1 | ok |
| exactcover | 28.37 | 0.275 [0.272, 0.283] | 1.977 [1.944, 2.021] | 58.2 | 299.0 | ok |
| cbr | 44.26 | 0.433 [0.415, 0.478] | 3.094 [2.976, 3.444] | 72.0 | 330.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.04 | 8.50 | skarve | 3 | 3 | 883.36 |
| skarve-skv | 261.04 | 8.50 | exactcover | 19 | none | -69.94 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 100.34 | — | 6.791 [6.482, 6.866] | 100.3 | 69.7 | ok |
| skarve-skv (P) | 14.76 | 0.147 [0.146, 0.154] | — | 14.8 | 53.4 | ok |
| exact-feature | 58.81 | 0.584 [0.581, 0.592] | 4.001 [3.670, 4.060] | 58.8 | 107.1 | ok |
| exact-raster | 58.75 | 0.586 [0.581, 0.596] | 3.961 [3.721, 4.094] | 58.7 | 138.1 | ok |
| gdal-feature | 54.76 | 0.543 [0.516, 0.582] | 3.631 [3.418, 3.960] | 54.7 | 109.9 | ok |
| gdal-raster | 98.65 | 0.981 [0.974, 0.996] | 6.674 [6.234, 6.828] | 98.6 | 171.1 | ok |
| terrio | 66.36 | 0.662 [0.638, 0.676] | 4.400 [4.238, 4.588] | 66.3 | 96.7 | ok |
| exactextractr | 83.94 | 0.838 [0.771, 0.878] | 5.441 [5.235, 5.862] | 83.0 | 657.1 | ok |
| controlledburn-rs | 52.48 | 0.525 [0.518, 0.531] | 3.550 [3.335, 3.629] | 52.4 | 285.7 | ok |
| controlledburn-033 | 52.95 | 0.527 [0.520, 0.534] | 3.580 [3.300, 3.647] | 52.9 | 285.6 | ok |
| burnscars | 53.39 | 0.533 [0.522, 0.537] | 3.586 [3.410, 3.664] | 53.3 | 286.8 | ok |
| exactcover | 50.99 | 0.508 [0.501, 0.511] | 3.446 [3.368, 3.484] | 51.0 | 287.1 | ok |
| cbr | 61.97 | 0.614 [0.577, 0.632] | 4.164 [3.802, 4.316] | 62.0 | 316.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 428.89 | 8.50 | skarve | 6 | 6 | 683.35 |
| skarve-skv | 428.89 | 8.50 | exactcover | 12 | 12 | 38.22 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.75 | — | 1.527 [1.489, 1.550] | 130.2 | 90.8 | ok |
| skarve-skv (P) | 25.31 | 0.655 [0.645, 0.672] | — | 81.8 | 63.7 | ok |
| exact-feature | 471.92 | 12.282 [12.002, 12.457] | 18.619 [18.544, 18.803] | 479.3 | 140.4 | ok |
| exact-raster | 271.80 | 7.008 [6.949, 7.170] | 10.770 [10.591, 10.935] | 300.9 | 147.2 | ok |
| gdal-feature | 101.15 | 2.603 [2.573, 2.675] | 3.969 [3.942, 4.068] | 111.9 | 123.1 | ok |
| gdal-raster | 77.05 | 2.002 [1.976, 2.046] | 3.033 [2.999, 3.092] | 161.1 | 167.5 | ok |
| terrio | 63.65 | 1.662 [1.631, 1.688] | 2.509 [2.492, 2.569] | 203.2 | 167.6 | ok |
| exactextractr | 811.84 | 20.884 [20.183, 21.877] | 31.954 [31.084, 32.978] | 842.0 | 934.2 | ok |
| controlledburn-rs | 83.66 | 2.165 [2.120, 2.188] | 3.295 [3.260, 3.341] | 195.1 | 407.7 | ok |
| controlledburn-033 | 84.86 | 2.181 [2.166, 2.258] | 3.366 [3.336, 3.388] | 196.8 | 405.0 | ok |
| burnscars | 82.84 | 2.142 [2.092, 2.220] | 3.257 [3.222, 3.339] | 217.4 | 392.4 | ok |
| exactcover | 61.12 | 1.593 [1.566, 1.642] | 2.427 [2.406, 2.446] | 131.9 | 393.5 | ok |
| cbr | 351.59 | 9.083 [6.314, 9.750] | 14.082 [9.566, 14.514] | 440.0 | 529.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 82.49 | 2.21 | skarve | 7 | 7 | 89.21 |
| skarve-skv | 82.49 | 2.21 | exactcover | 3 | 3 | 394.95 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.85 | — | 1.418 [1.398, 1.443] | 73.7 | 74.6 | ok |
| skarve-skv (P) | 51.98 | 0.705 [0.693, 0.715] | — | 52.0 | 58.9 | ok |
| exact-feature | 432.86 | 5.867 [5.770, 5.923] | 8.310 [8.197, 8.370] | 432.6 | 121.9 | ok |
| exact-raster | 290.91 | 3.942 [3.863, 4.023] | 5.574 [5.541, 5.660] | 290.9 | 146.3 | ok |
| gdal-feature | 60.51 | 0.813 [0.800, 0.826] | 1.159 [1.143, 1.174] | 60.4 | 119.3 | ok |
| gdal-raster | 111.74 | 1.512 [1.447, 1.531] | 2.135 [2.089, 2.176] | 111.7 | 186.9 | ok |
| terrio | 134.57 | 1.832 [1.777, 1.852] | 2.576 [2.546, 2.616] | 134.5 | 142.4 | ok |
| exactextractr | 831.75 | 11.263 [10.923, 11.732] | 15.953 [15.612, 16.409] | 832.0 | 898.3 | ok |
| controlledburn-rs | 128.09 | 1.743 [1.710, 1.753] | 2.454 [2.438, 2.484] | 128.0 | 381.7 | ok |
| controlledburn-033 | 129.89 | 1.762 [1.735, 1.800] | 2.499 [2.473, 2.522] | 129.9 | 381.6 | ok |
| burnscars | 157.23 | 2.131 [2.093, 2.140] | 3.026 [2.970, 3.040] | 157.2 | 381.3 | ok |
| exactcover | 99.81 | 1.350 [1.323, 1.359] | 1.911 [1.890, 1.939] | 99.8 | 381.0 | ok |
| cbr | 393.12 | 5.217 [3.893, 5.485] | 7.615 [5.457, 7.793] | 393.0 | 503.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 147.03 | 2.21 | skarve | 7 | 7 | 137.46 |
| skarve-skv | 147.03 | 2.21 | gdal-feature | 18 | none | -31.29 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.66 | — | 1.017 [1.009, 1.182] | 73.2 | 61.1 | ok |
| skarve-skv (P) | 33.00 | 0.983 [0.846, 0.991] | — | 68.1 | 60.5 | ok |
| exact-feature | 84.98 | 2.523 [2.511, 2.925] | 2.586 [2.546, 2.983] | 85.0 | 95.3 | ok |
| exact-raster | 62.70 | 1.874 [1.846, 2.158] | 1.905 [1.875, 2.210] | 62.7 | 98.1 | ok |
| gdal-feature | 37.04 | 1.109 [1.095, 1.268] | 1.126 [1.110, 1.304] | 37.0 | 93.6 | ok |
| gdal-raster | 35.63 | 1.062 [1.049, 1.227] | 1.087 [1.067, 1.252] | 35.6 | 96.4 | ok |
| terrio | 45.14 | 1.343 [1.327, 1.531] | 1.461 [1.347, 1.586] | 159.8 | 92.7 | ok |
| exactextractr | 139.40 | 4.215 [4.110, 4.770] | 4.651 [4.210, 4.932] | 140.0 | 607.3 | ok |
| controlledburn-rs | 19.81 | 0.589 [0.572, 0.678] | 0.611 [0.577, 0.694] | 27.4 | 272.8 | ok |
| controlledburn-033 | 19.89 | 0.603 [0.573, 0.674] | 0.629 [0.585, 0.713] | 27.5 | 272.8 | ok |
| burnscars | 17.95 | 0.537 [0.519, 0.599] | 0.577 [0.529, 0.631] | 28.9 | 272.9 | ok |
| exactcover | 18.38 | 0.557 [0.541, 0.638] | 0.610 [0.553, 0.644] | 31.3 | 272.7 | ok |
| cbr | 25.00 | 0.750 [0.695, 0.817] | 0.784 [0.740, 0.888] | 32.0 | 266.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8.00 | 0.12 | skarve | 13 | 10 | 10.33 |
| skarve-skv | 8.00 | 0.12 | burnscars | no finite | none | -179.37 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 52.32 | — | 0.962 [0.956, 0.967] | 52.3 | 56.2 | ok |
| skarve-skv (P) | 54.39 | 1.039 [1.034, 1.046] | — | 54.3 | 56.6 | ok |
| exact-feature | 85.64 | 1.641 [1.627, 1.648] | 1.576 [1.562, 1.594] | 85.6 | 95.3 | ok |
| exact-raster | 62.19 | 1.191 [1.181, 1.204] | 1.142 [1.138, 1.160] | 62.2 | 98.0 | ok |
| gdal-feature | 37.11 | 0.709 [0.708, 0.718] | 0.684 [0.677, 0.691] | 37.1 | 93.6 | ok |
| gdal-raster | 36.14 | 0.690 [0.682, 0.697] | 0.665 [0.657, 0.667] | 36.0 | 96.3 | ok |
| terrio | 103.03 | 1.975 [1.948, 1.993] | 1.899 [1.869, 1.907] | 103.0 | 85.7 | ok |
| exactextractr | 141.36 | 2.701 [2.656, 2.782] | 2.605 [2.551, 2.689] | 140.0 | 606.9 | ok |
| controlledburn-rs | 23.13 | 0.440 [0.439, 0.461] | 0.427 [0.421, 0.443] | 23.1 | 271.4 | ok |
| controlledburn-033 | 23.41 | 0.444 [0.439, 0.453] | 0.431 [0.421, 0.433] | 23.3 | 271.8 | ok |
| burnscars | 25.26 | 0.487 [0.479, 0.501] | 0.465 [0.460, 0.477] | 25.2 | 272.0 | ok |
| exactcover | 27.29 | 0.518 [0.509, 0.528] | 0.499 [0.490, 0.509] | 27.2 | 271.9 | ok |
| cbr | 27.29 | 0.524 [0.495, 0.543] | 0.504 [0.476, 0.518] | 28.0 | 264.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.95 | 0.12 | skarve | no finite | none | -34.76 |
| skarve-skv | 7.95 | 0.12 | controlledburn-rs | no finite | none | -411.51 |

# Startup, handle reuse, memory and scaling

[Report](../COMPETITIVE_RESULTS.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/export/cells.csv) · [Paired records](../data/export/pairs.csv) · [Preprocessing](../data/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Package defaults · [defaults](../data/rc/public/defaults/measured/defaults)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Package defaults · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.49 | — | 8.017 [7.679, 8.543] | 26.8 | 164.0 | ok |
| skarve-skv (P) | 3.25 | 0.125 [0.117, 0.130] | — | 3.5 | 158.8 | ok |
| exact-feature | 15.09 | 0.573 [0.566, 0.582] | 4.639 [4.514, 4.856] | 15.1 | 97.5 | ok |
| gdal-feature | 15.26 | 0.576 [0.571, 0.607] | 4.764 [4.555, 4.963] | 15.3 | 97.1 | ok |
| exactextractr | 29.40 | 1.112 [1.095, 1.173] | 9.276 [8.559, 9.579] | 29.0 | 587.9 | ok |
| terra | 98.38 | — | — | 98.0 | 244.1 | different definition · Ellipsoidal cell fraction · max scaled error 4.47e-09 |
| terra-latest | 98.07 | — | — | 98.0 | 246.7 | different definition · Ellipsoidal cell fraction · max scaled error 4.47e-09 |
| terrio | 13.89 | 0.523 [0.504, 0.535] | 4.309 [3.968, 4.481] | 15.2 | 79.9 | ok |
| cogzilla | 4.00 | 0.151 [0.149, 0.155] | 1.259 [1.167, 1.327] | 4.0 | 248.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 11 | 11 | 60.36 |
| skarve-skv | 242.00 | 8.50 | cogzilla | 326 | none | -232.60 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.15 | — | 12.096 [11.250, 13.260] | 84.5 | 175.6 | ok |
| skarve-skv (P) | 6.96 | 0.083 [0.075, 0.089] | — | 7.3 | 159.1 | ok |
| exact-feature | 54.29 | 0.644 [0.631, 0.672] | 7.835 [7.144, 8.566] | 54.3 | 115.0 | ok |
| gdal-feature | 53.24 | 0.636 [0.620, 0.644] | 8.089 [7.141, 8.471] | 53.2 | 114.6 | ok |
| exactextractr | 69.02 | 0.819 [0.785, 0.930] | 10.599 [8.994, 12.229] | 69.0 | 613.8 | ok |
| terra | 11,108.39 | — | — | 11,107.0 | 1,211.1 | different definition · Ellipsoidal cell fraction · max scaled error 5.08e-11 |
| terra-latest | 11,045.23 | — | — | 11,041.0 | 1,213.3 | different definition · Ellipsoidal cell fraction · max scaled error 5.08e-11 |
| terrio | 34.55 | 0.413 [0.396, 0.424] | 5.133 [4.596, 5.458] | 48.3 | 114.9 | ok |
| cogzilla | 31.98 | 0.379 [0.375, 0.390] | 4.723 [4.248, 5.048] | 32.0 | 273.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 766.25 |
| skarve-skv | 242.00 | 8.50 | cogzilla | 10 | 10 | 88.10 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.74 | — | 2.589 [2.487, 2.799] | 246.0 | 207.5 | ok |
| skarve-skv (P) | 32.39 | 0.386 [0.357, 0.402] | — | 54.0 | 168.9 | ok |
| exact-feature | 137.59 | 1.663 [1.525, 1.688] | 4.245 [4.148, 4.341] | 137.5 | 119.6 | ok |
| gdal-feature | 114.56 | 1.393 [1.263, 1.398] | 3.536 [3.465, 3.608] | 114.5 | 119.6 | ok |
| exactextractr | 203.80 | 2.470 [2.283, 2.520] | 6.298 [5.994, 6.667] | 204.0 | 935.2 | ok |
| terra | 22,550.25 | — | — | 22,547.0 | 259.0 | different definition · Ellipsoidal cell fraction · max scaled error 1.66e-08 |
| terra-latest | 22,550.66 | — | — | 22,544.0 | 260.6 | different definition · Ellipsoidal cell fraction · max scaled error 1.66e-08 |
| terrio | 54.17 | 0.653 [0.617, 0.749] | 1.676 [1.629, 1.877] | 141.0 | 137.2 | ok |
| cogzilla | 241.46 | 2.923 [2.666, 2.996] | 7.452 [7.253, 7.644] | 241.4 | 263.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 5 | 5 | 443.20 |
| skarve-skv | 242.00 | 8.50 | terrio | 12 | 10 | 70.71 |

## Package defaults on additional geographic grids · [default-geo](../data/rc/public/defaults/measured/default-geo)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Package defaults · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.18 | — | 6.084 [5.760, 6.177] | 89.5 | 178.8 | ok |
| skarve-skv (P) | 14.68 | 0.164 [0.162, 0.174] | — | 16.2 | 164.2 | ok |
| exact-feature | 63.28 | 0.709 [0.704, 0.716] | 4.293 [4.082, 4.387] | 63.2 | 106.5 | ok |
| gdal-feature | 60.43 | 0.681 [0.664, 0.695] | 4.044 [3.885, 4.225] | 60.4 | 108.8 | ok |
| exactextractr | 89.64 | 1.005 [0.959, 1.105] | 6.069 [5.870, 6.277] | 90.0 | 650.0 | ok |
| terrio | 52.30 | 0.590 [0.579, 0.688] | 3.579 [3.472, 3.963] | 85.3 | 115.1 | ok |
| cogzilla | 58.64 | 0.657 [0.649, 0.670] | 4.007 [3.738, 4.052] | 58.6 | 260.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 723.29 |
| skarve-skv | 242.00 | 8.50 | terrio | 7 | 6 | 275.90 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.51 | — | 0.978 [0.816, 1.019] | 68.3 | 170.2 | ok |
| skarve-skv (P) | 31.78 | 1.022 [0.981, 1.226] | — | 68.3 | 170.1 | ok |
| exact-feature | 69.87 | 2.280 [2.225, 2.309] | 2.242 [1.900, 2.318] | 69.9 | 95.2 | ok |
| gdal-feature | 33.66 | 1.104 [1.070, 1.122] | 1.055 [0.920, 1.125] | 33.7 | 93.3 | ok |
| exactextractr | 116.92 | 3.801 [3.725, 3.883] | 3.739 [3.156, 3.910] | 117.0 | 601.5 | ok |
| terrio | 48.93 | 1.604 [1.543, 1.633] | 1.566 [1.325, 1.601] | 175.2 | 89.6 | ok |
| cogzilla | 106.82 | 3.477 [3.418, 3.536] | 3.377 [2.852, 3.525] | 106.8 | 245.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.19 | 0.12 | skarve | no finite | none | -35.13 |
| skarve-skv | 7.19 | 0.12 | gdal-feature | 4 | 12 | 4.72 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.53 | — | 0.982 [0.891, 1.052] | 5.4 | 159.0 | ok |
| skarve-skv (P) | 4.63 | 1.019 [0.950, 1.123] | — | 5.3 | 159.3 | ok |
| exact-feature | 6.43 | 1.416 [1.294, 1.508] | 1.380 [1.296, 1.484] | 6.4 | 91.9 | ok |
| gdal-feature | 5.88 | 1.263 [1.172, 1.414] | 1.278 [1.172, 1.327] | 5.9 | 91.4 | ok |
| exactextractr | 25.24 | 5.738 [4.775, 6.735] | 5.532 [5.108, 6.039] | 25.0 | 588.3 | ok |
| terrio | 4.45 | 0.967 [0.899, 1.126] | 0.967 [0.870, 1.086] | 8.4 | 71.2 | ok |
| cogzilla | 12.23 | 2.655 [2.434, 2.939] | 2.617 [2.515, 2.794] | 12.2 | 242.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.70 | 0.06 | skarve | no finite | none | -6.38 |
| skarve-skv | 5.70 | 0.06 | terrio | no finite | none | -7.34 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 167.67 | — | 6.006 [5.824, 6.231] | 616.2 | 223.3 | ok |
| skarve-skv (P) | 28.45 | 0.166 [0.160, 0.172] | — | 91.4 | 171.5 | ok |
| exact-feature | 375.73 | 2.230 [2.184, 2.268] | 13.161 [13.013, 13.963] | 375.7 | 122.1 | ok |
| gdal-feature | 208.76 | 1.248 [1.196, 1.272] | 7.432 [7.270, 7.773] | 208.8 | 119.5 | ok |
| exactextractr | 512.00 | 3.006 [2.968, 3.104] | 18.445 [17.693, 18.731] | 512.0 | 634.7 | ok |
| terrio | 62.27 | 0.366 [0.357, 0.382] | 2.255 [2.149, 2.359] | 167.9 | 149.3 | ok |
| cogzilla | 567.58 | 3.389 [3.274, 3.428] | 20.049 [19.640, 21.248] | 567.6 | 273.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 2 | 2 | 1,591.43 |
| skarve-skv | 242.00 | 8.50 | terrio | 8 | 7 | 215.41 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.45 | — | 1.503 [1.459, 1.524] | 145.3 | 196.9 | ok |
| skarve-skv (P) | 27.71 | 0.665 [0.656, 0.685] | — | 93.5 | 173.2 | ok |
| exact-feature | 357.59 | 8.614 [8.366, 8.775] | 12.744 [12.514, 13.203] | 357.6 | 121.5 | ok |
| gdal-feature | 56.68 | 1.378 [1.339, 1.403] | 2.066 [1.963, 2.101] | 56.7 | 119.1 | ok |
| exactextractr | 684.99 | 16.299 [15.895, 17.150] | 24.741 [22.886, 25.274] | 685.0 | 899.9 | ok |
| terrio | 71.38 | 1.720 [1.667, 1.773] | 2.592 [2.516, 2.645] | 232.2 | 168.5 | ok |
| cogzilla | 660.81 | 15.935 [15.582, 16.198] | 23.833 [22.986, 24.456] | 660.8 | 289.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 81.33 | 2.21 | skarve | 6 | 6 | 94.63 |
| skarve-skv | 81.33 | 2.21 | gdal-feature | 3 | 3 | 301.35 |

## Package defaults on projected satellite imagery · [default-satellite](../data/rc/public/defaults/measured/default-satellite)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Package defaults · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.00 | — | 1.570 [1.423, 1.616] | 61.6 | 173.1 | ok |
| skarve-skv (P) | 13.84 | 0.637 [0.619, 0.703] | — | 41.6 | 163.0 | ok |
| exact-feature | 66.20 | 3.123 [2.996, 3.237] | 4.767 [4.586, 5.101] | 66.2 | 118.7 | ok |
| gdal-feature | 60.77 | 2.901 [2.726, 2.991] | 4.405 [4.256, 4.688] | 60.8 | 115.6 | ok |
| exactextractr | 392.98 | 17.796 [8.399, 19.731] | 23.193 [12.811, 28.869] | 393.0 | 733.6 | ok |
| terra-latest | 799.54 | 39.031 [36.101, 39.559] | 57.881 [56.734, 61.766] | 801.0 | 406.1 | ok |
| terrio | 34.86 | 1.643 [1.594, 1.701] | 2.530 [2.416, 2.631] | 86.5 | 105.8 | ok |
| cogzilla | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 217.24 | 10.65 | skarve | 31 | none | -125.21 |
| skarve-skv | 217.24 | 10.65 | terrio | 11 | 11 | 53.05 |

## Prepared zones · [prepared](../data/rc/public/defaults/measured/prepared)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Prepared zones · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.77 | — | 9.438 [8.972, 9.862] | 26.0 | 231.0 | ok |
| skarve-skv (P) | 2.73 | 0.106 [0.101, 0.111] | — | 3.0 | 224.8 | ok |
| exact-feature | 13.07 | 0.507 [0.495, 0.518] | 4.801 [4.557, 5.005] | 13.1 | 100.1 | ok |
| exact-raster | 22.54 | 0.872 [0.847, 0.886] | 8.235 [7.783, 8.699] | 74.4 | 147.0 | ok |
| gdal-feature | 13.04 | 0.509 [0.497, 0.518] | 4.769 [4.497, 5.053] | 13.0 | 97.0 | ok |
| gdal-raster | 55.75 | 2.133 [2.111, 2.190] | 19.994 [18.859, 21.616] | 176.1 | 181.3 | ok |
| exactextractr | 26.41 | 1.021 [0.991, 1.167] | 9.657 [8.758, 10.946] | 26.0 | 586.9 | ok |
| terra-latest-grid | 21.54 | 0.833 [0.816, 0.848] | 7.869 [7.510, 8.316] | 22.0 | 237.4 | ok |
| terrio | 12.51 | 0.480 [0.469, 0.495] | 4.556 [4.338, 4.890] | 12.6 | 80.0 | ok |
| cogzilla | 14.68 | 0.572 [0.561, 0.580] | 5.426 [5.082, 5.629] | 15.0 | 249.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 11 | 11 | 58.81 |
| skarve-skv | 242.00 | 8.50 | terrio | 25 | none | -113.92 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.05 | — | 14.012 [12.100, 14.318] | 83.3 | 241.9 | ok |
| skarve-skv (P) | 6.00 | 0.071 [0.070, 0.083] | — | 6.3 | 225.5 | ok |
| exact-feature | 29.89 | 0.358 [0.349, 0.366] | 4.879 [4.266, 5.178] | 60.9 | 133.0 | ok |
| exact-raster | 30.77 | 0.371 [0.367, 0.374] | 5.094 [4.510, 5.292] | 82.2 | 146.0 | ok |
| gdal-feature | 28.47 | 0.344 [0.335, 0.347] | 4.700 [4.195, 4.958] | 60.2 | 133.8 | ok |
| gdal-raster | 62.53 | 0.753 [0.751, 0.760] | 10.551 [9.262, 10.808] | 182.3 | 189.2 | ok |
| exactextractr | 47.34 | 0.564 [0.545, 0.612] | 7.828 [7.246, 8.743] | 80.0 | 625.4 | ok |
| terra-latest-grid | 134.92 | 1.619 [1.566, 1.644] | 22.405 [19.857, 23.318] | 135.0 | 268.0 | ok |
| terrio | 30.47 | 0.366 [0.360, 0.378] | 5.188 [4.469, 5.277] | 42.0 | 109.4 | ok |
| cogzilla | 59.55 | 0.713 [0.695, 0.733] | 9.536 [8.702, 10.169] | 102.3 | 339.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 760.93 |
| skarve-skv | 242.00 | 8.50 | gdal-feature | 11 | 11 | 46.82 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.44 | — | 2.563 [2.474, 2.693] | 246.7 | 278.7 | ok |
| skarve-skv (P) | 33.28 | 0.390 [0.371, 0.404] | — | 54.7 | 237.1 | ok |
| exact-feature | 128.95 | 1.548 [1.438, 1.577] | 3.872 [3.842, 3.968] | 129.2 | 132.2 | ok |
| exact-raster | 91.82 | 1.097 [1.007, 1.136] | 2.770 [2.724, 2.825] | 144.0 | 148.9 | ok |
| gdal-feature | 106.29 | 1.278 [1.155, 1.316] | 3.208 [3.154, 3.272] | 106.5 | 133.4 | ok |
| gdal-raster | 109.18 | 1.306 [1.207, 1.332] | 3.262 [3.235, 3.365] | 226.8 | 183.1 | ok |
| exactextractr | 174.21 | 2.074 [1.909, 2.169] | 5.212 [5.133, 5.443] | 227.0 | 979.9 | ok |
| terra-latest-grid | 3,503.96 | 42.616 [39.205, 47.855] | 107.779 [104.421, 118.401] | 3,503.0 | 247.4 | ok |
| terrio | 58.12 | 0.689 [0.596, 0.732] | 1.747 [1.595, 1.865] | 147.4 | 136.9 | ok |
| cogzilla | 283.59 | 3.367 [3.115, 3.501] | 8.508 [8.376, 8.788] | 283.9 | 265.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 5 | 5 | 441.12 |
| skarve-skv | 242.00 | 8.50 | terrio | 10 | 11 | 78.71 |

## Resident raster · [resident](../data/rc/public/methods/measured/resident)

INTEL(R) XEON(R) PLATINUM 8573C · Resident raster · [driver](https://github.com/FlorentCf/skarve/commit/3ca9e029a8bae4fd121a4ae541d0c1c9c5a0d271)

[Workflow 52089788624](https://github.com/FlorentCf/skarve/actions/runs/52089788624) · [Measured build and worker](../data/rc/public/methods/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Service calls | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.15 | — | 0.810 [0.770, 0.820] | 2.4 | 228.1 | — | — | ok |
| skarve-skv (P) | 2.69 | 1.234 [1.220, 1.299] | — | 2.9 | 224.1 | — | — | ok |
| exact-feature | 1.03 | 0.478 [0.458, 0.493] | 0.377 [0.374, 0.389] | 1.0 | 99.9 | — | — | ok |
| exact-raster | 24.47 | 11.400 [11.029, 12.002] | 9.065 [8.849, 9.363] | 79.4 | 147.0 | — | — | ok |
| gdal-feature | 1.05 | 0.489 [0.465, 0.519] | 0.395 [0.386, 0.405] | 1.1 | 97.4 | — | — | ok |
| gdal-raster | 59.53 | 27.202 [26.593, 29.061] | 22.003 [21.355, 23.103] | 185.5 | 184.4 | — | — | ok |
| exactextractr | 24.85 | 11.516 [11.172, 12.550] | 9.379 [9.046, 9.661] | 25.0 | 580.8 | — | — | ok |
| terra-latest-grid | 21.75 | 9.805 [8.629, 11.012] | 7.989 [7.028, 8.476] | 21.0 | 237.1 | — | — | ok |
| terrio | 0.54 | 0.254 [0.229, 0.271] | 0.196 [0.185, 0.211] | 0.6 | 98.0 | — | — | ok |
| cogzilla | 0.99 | 0.460 [0.450, 0.501] | 0.374 [0.355, 0.386] | 1.0 | 248.4 | — | — | ok |
| sabre | 34.67 | 16.108 [15.675, 16.586] | 12.864 [12.477, 13.382] | 30.5 | 44.7 | 1.00 | 15.29 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 275.21 | 8.50 | skarve | no finite | none | -282.22 |
| skarve-skv | 275.21 | 8.50 | terrio | no finite | none | -303.15 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Service calls | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.68 | — | 0.456 [0.425, 0.462] | 2.9 | 238.4 | — | — | ok |
| skarve-skv (P) | 5.91 | 2.194 [2.166, 2.353] | — | 6.2 | 225.0 | — | — | ok |
| exact-feature | 10.14 | 3.822 [3.736, 3.984] | 1.722 [1.693, 1.760] | 10.3 | 120.7 | — | — | ok |
| exact-raster | 32.62 | 12.339 [12.056, 12.726] | 5.505 [5.438, 5.809] | 87.4 | 148.8 | — | — | ok |
| gdal-feature | 8.90 | 3.324 [3.278, 3.499] | 1.513 [1.487, 1.529] | 9.2 | 121.4 | — | — | ok |
| gdal-raster | 65.72 | 24.498 [24.307, 25.973] | 11.155 [11.039, 11.387] | 193.9 | 186.7 | — | — | ok |
| exactextractr | 46.27 | 17.117 [16.508, 21.631] | 7.893 [7.400, 8.345] | 80.0 | 605.4 | — | — | ok |
| terra-latest-grid | 133.67 | 50.633 [49.687, 61.530] | 22.686 [22.417, 23.542] | 135.0 | 265.1 | — | — | ok |
| terrio | 6.40 | 2.391 [2.347, 2.521] | 1.087 [1.067, 1.121] | 6.6 | 102.8 | — | — | ok |
| cogzilla | 29.51 | 11.091 [10.911, 11.653] | 5.007 [4.951, 5.144] | 29.5 | 288.5 | — | — | ok |
| sabre | 107.06 | 40.108 [38.216, 42.552] | 18.034 [17.238, 18.366] | 110.5 | 44.7 | 1.00 | 24.96 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 275.21 | 8.50 | skarve | no finite | none | -317.91 |
| skarve-skv | 275.21 | 8.50 | terrio | 562 | none | -267.90 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Service calls | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.95 | — | 1.665 [1.176, 2.388] | 64.8 | 272.5 | — | — | ok |
| skarve-skv (P) | 33.21 | 0.601 [0.419, 0.851] | — | 52.2 | 236.3 | — | — | ok |
| exact-feature | 81.12 | 1.478 [1.010, 2.109] | 2.442 [2.405, 2.486] | 81.3 | 120.5 | — | — | ok |
| exact-raster | 94.51 | 1.709 [1.193, 2.434] | 2.869 [2.828, 2.884] | 149.5 | 146.1 | — | — | ok |
| gdal-feature | 61.29 | 1.120 [0.768, 1.572] | 1.846 [1.828, 1.868] | 61.6 | 117.7 | — | — | ok |
| gdal-raster | 113.81 | 2.115 [1.427, 2.954] | 3.426 [3.379, 3.496] | 240.1 | 185.9 | — | — | ok |
| exactextractr | 173.22 | 3.805 [2.170, 4.509] | 5.287 [5.114, 5.395] | 228.0 | 962.3 | — | — | ok |
| terra-latest-grid | 3,784.17 | 78.915 [48.236, 97.557] | 115.721 [113.467, 129.253] | 3,783.0 | 247.8 | — | — | ok |
| terrio | 21.23 | 0.383 [0.270, 0.545] | 0.642 [0.638, 0.652] | 73.6 | 113.7 | — | — | ok |
| cogzilla | 196.54 | 3.567 [2.457, 5.076] | 5.939 [5.820, 5.987] | 196.6 | 264.1 | — | — | ok |
| sabre | 8,346.31 | 151.751 [104.431, 214.388] | 252.009 [249.282, 253.282] | 8,344.8 | 50.6 | 256.00 | 18.65 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 275.21 | 8.50 | skarve | 13 | 11 | 57.65 |
| skarve-skv | 275.21 | 8.50 | terrio | no finite | none | -425.52 |

## Sessions of 25 queries · [interactive](../data/rc/public/methods/measured/interactive)

INTEL(R) XEON(R) PLATINUM 8573C · Persistent session · [driver](https://github.com/FlorentCf/skarve/commit/3ca9e029a8bae4fd121a4ae541d0c1c9c5a0d271)

[Workflow 52089788624](https://github.com/FlorentCf/skarve/actions/runs/52089788624) · [Measured build and worker](../data/rc/public/methods/receipt.json)

### visit · 25 different stores · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Service calls | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 110.14 | — | 4.030 [3.968, 4.117] | 110.2 | 168.5 | 25.92 | 0.40 | 27.51 | — | — | ok |
| skarve-skv (P) | 27.42 | 0.248 [0.243, 0.252] | — | 27.4 | 135.7 | 1.07 | 0.95 | 1.79 | — | — | ok |
| exact-feature | 76.09 | 0.684 [0.666, 0.721] | 2.780 [2.682, 2.909] | 76.2 | 124.0 | 14.45 | 0.75 | 15.66 | — | — | ok |
| exact-raster | 600.27 | 5.460 [5.263, 5.490] | 21.917 [21.441, 22.086] | 1,890.4 | 139.8 | 24.53 | 23.42 | 27.19 | — | — | ok |
| gdal-feature | 76.25 | 0.693 [0.678, 0.701] | 2.788 [2.749, 2.827] | 76.3 | 124.6 | 15.81 | 0.66 | 15.87 | — | — | ok |
| gdal-raster | 1,374.83 | 12.528 [12.157, 12.589] | 50.113 [49.912, 50.723] | 4,346.5 | 180.9 | 56.23 | 54.75 | 57.32 | — | — | ok |
| exactextractr | 598.51 | 5.439 [5.286, 5.479] | 21.836 [21.585, 22.052] | 627.0 | 614.1 | 25.39 | 23.25 | 25.58 | — | — | ok |
| terra-latest-grid | 563.16 | 5.037 [4.691, 5.191] | 20.446 [19.359, 20.737] | 563.0 | 245.5 | 19.98 | 20.95 | 36.38 | — | — | ok |
| terrio | 30.52 | 0.272 [0.268, 0.285] | 1.112 [1.061, 1.138] | 84.3 | 122.3 | 0.86 | 0.28 | 0.36 | — | — | ok |
| cogzilla | 68.72 | 0.623 [0.612, 0.628] | 2.502 [2.478, 2.526] | 69.0 | 263.6 | 13.53 | 0.84 | 13.44 | — | — | ok |
| sabre | 859.16 | 7.786 [7.593, 7.841] | 31.377 [31.040, 31.685] | 859.6 | 45.2 | 31.48 | 30.92 | 66.44 | 25.00 | 20.98 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 275.21 | 8.50 | skarve | 4 | 4 | 808.85 |
| skarve-skv | 275.21 | 8.50 | terrio | 89 | none | -237.30 |

### return · 25 visits to one store · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Service calls | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.56 | — | 1.633 [1.619, 1.656] | 34.6 | 142.1 | 25.46 | 0.35 | 0.53 | — | — | ok |
| skarve-skv (P) | 21.27 | 0.612 [0.604, 0.618] | — | 21.3 | 135.8 | 1.07 | 0.81 | 0.89 | — | — | ok |
| exact-feature | 31.18 | 0.901 [0.885, 0.930] | 1.473 [1.449, 1.526] | 31.2 | 95.5 | 14.32 | 0.68 | 0.98 | — | — | ok |
| exact-raster | 586.59 | 16.916 [16.730, 17.054] | 27.613 [27.418, 27.891] | 1,872.3 | 140.0 | 24.33 | 23.02 | 25.62 | — | — | ok |
| gdal-feature | 29.29 | 0.841 [0.835, 0.857] | 1.382 [1.358, 1.423] | 29.3 | 98.6 | 14.35 | 0.59 | 0.84 | — | — | ok |
| gdal-raster | 1,353.47 | 39.168 [38.784, 39.304] | 63.937 [63.151, 64.171] | 4,301.9 | 177.0 | 55.40 | 54.05 | 55.65 | — | — | ok |
| exactextractr | 572.35 | 16.531 [16.413, 16.769] | 26.979 [26.619, 27.416] | 573.0 | 592.9 | 25.06 | 22.51 | 24.59 | — | — | ok |
| terra-latest-grid | 518.84 | 14.850 [14.006, 15.316] | 24.563 [23.160, 25.011] | 518.0 | 238.8 | 21.68 | 20.53 | 21.86 | — | — | ok |
| terrio | 28.94 | 0.838 [0.819, 0.864] | 1.358 [1.331, 1.440] | 81.8 | 120.3 | 0.82 | 0.28 | 0.39 | — | — | ok |
| cogzilla | 30.16 | 0.872 [0.864, 0.877] | 1.420 [1.414, 1.424] | 30.4 | 250.4 | 13.34 | 0.66 | 0.83 | — | — | ok |
| sabre | 844.28 | 24.394 [24.100, 24.561] | 39.760 [39.333, 39.846] | 848.6 | 45.2 | 34.50 | 33.67 | 34.41 | 25.00 | 15.28 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 275.21 | 8.50 | skarve | 21 | none | -100.00 |
| skarve-skv | 275.21 | 8.50 | terrio | 36 | none | -169.04 |

## Fresh processes with pandas preloaded · [cold](../data/rc/public/defaults/measured/cold)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Cold process, API · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 432.19 | — | 1.062 [1.043, 1.073] | 425.7 | 158.3 | 70.86 | ok |
| skarve-skv (P) | 406.71 | 0.942 [0.932, 0.958] | — | 402.9 | 152.7 | 45.71 | ok |
| exact-feature | 144.59 | 0.335 [0.332, 0.337] | 0.354 [0.350, 0.358] | 143.3 | 97.2 | 20.94 | ok |
| exact-raster | 172.54 | 0.399 [0.358, 0.401] | 0.420 [0.384, 0.426] | 221.9 | 126.3 | 32.52 | ok |
| gdal-feature | 145.94 | 0.337 [0.335, 0.340] | 0.359 [0.351, 0.360] | 144.0 | 97.0 | 26.56 | ok |
| gdal-raster | 211.22 | 0.489 [0.483, 0.490] | 0.519 [0.511, 0.524] | 333.0 | 167.2 | 75.66 | ok |
| exactextractr | 4,093.03 | 9.447 [9.396, 9.510] | 10.060 [9.927, 10.111] | 4,086.1 | 459.0 | 88.39 | ok |
| terra-latest-grid | 2,538.96 | 5.860 [5.761, 5.911] | 6.235 [6.120, 6.279] | 2,534.4 | 187.1 | 163.94 | ok |
| terrio | 56.37 | 0.131 [0.128, 0.132] | 0.138 [0.137, 0.140] | 59.1 | 75.7 | 18.28 | ok |
| cogzilla | 524.87 | 1.210 [1.199, 1.237] | 1.279 [1.263, 1.304] | 486.8 | 237.5 | 28.20 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 10 | 9 | 37.47 |
| skarve-skv | 242.00 | 8.50 | terrio | no finite | none | -4,906.69 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 489.87 | — | 1.184 [1.177, 1.198] | 487.0 | 166.5 | 125.05 | ok |
| skarve-skv (P) | 412.07 | 0.844 [0.835, 0.850] | — | 408.1 | 153.1 | 49.79 | ok |
| exact-feature | 182.94 | 0.374 [0.370, 0.376] | 0.443 [0.439, 0.449] | 204.9 | 114.6 | 42.61 | ok |
| exact-raster | 183.24 | 0.376 [0.368, 0.378] | 0.443 [0.440, 0.446] | 231.1 | 128.7 | 43.13 | ok |
| gdal-feature | 183.05 | 0.374 [0.370, 0.376] | 0.444 [0.440, 0.448] | 206.2 | 116.6 | 47.83 | ok |
| gdal-raster | 219.51 | 0.447 [0.443, 0.452] | 0.532 [0.528, 0.536] | 342.3 | 167.3 | 84.35 | ok |
| exactextractr | 4,121.72 | 8.403 [8.310, 8.531] | 9.990 [9.919, 10.073] | 4,158.2 | 487.0 | 114.29 | ok |
| terra-latest-grid | 2,657.94 | 5.423 [5.367, 5.490] | 6.461 [6.384, 6.492] | 2,654.1 | 208.5 | 279.54 | ok |
| terrio | 78.39 | 0.159 [0.157, 0.161] | 0.190 [0.186, 0.193] | 95.9 | 89.5 | 40.00 | ok |
| cogzilla | 577.50 | 1.178 [1.165, 1.196] | 1.395 [1.380, 1.429] | 605.0 | 270.2 | 85.49 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 805.61 |
| skarve-skv | 242.00 | 8.50 | terrio | no finite | none | -4,591.31 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 494.71 | — | 1.122 [1.117, 1.145] | 662.6 | 186.3 | 129.94 | ok |
| skarve-skv (P) | 439.82 | 0.891 [0.874, 0.895] | — | 457.6 | 158.3 | 76.66 | ok |
| exact-feature | 286.99 | 0.573 [0.548, 0.583] | 0.642 [0.611, 0.658] | 271.2 | 112.0 | 146.08 | ok |
| exact-raster | 244.13 | 0.494 [0.458, 0.495] | 0.553 [0.518, 0.558] | 293.0 | 128.3 | 103.59 | ok |
| gdal-feature | 261.00 | 0.523 [0.499, 0.529] | 0.593 [0.557, 0.596] | 245.2 | 111.3 | 125.92 | ok |
| gdal-raster | 263.57 | 0.533 [0.528, 0.537] | 0.599 [0.596, 0.602] | 387.9 | 168.7 | 128.65 | ok |
| exactextractr | 4,306.12 | 8.678 [8.615, 8.724] | 9.732 [9.708, 9.859] | 4,341.2 | 526.5 | 294.58 | ok |
| terra-latest-grid | 6,011.25 | 12.125 [12.065, 12.240] | 13.680 [13.526, 13.795] | 6,008.9 | 191.5 | 3,628.01 | ok |
| terrio | 108.06 | 0.216 [0.204, 0.226] | 0.242 [0.231, 0.251] | 208.5 | 114.5 | 69.16 | ok |
| cogzilla | 816.71 | 1.640 [1.611, 1.686] | 1.862 [1.828, 1.872] | 774.8 | 261.0 | 325.65 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 5 | 6 | 473.21 |
| skarve-skv | 242.00 | 8.50 | terrio | no finite | none | -4,619.74 |

## Fresh processes and import controls · [imports-cold](../data/rc/public/defaults/measured/imports-cold)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Cold process, API · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 165.94 | — | 1.186 [1.172, 1.210] | 155.0 | 56.6 | 99.22 | 14.87 | ok |
| skarve-skv (P) | 139.49 | 0.843 [0.827, 0.853] | — | 127.8 | 50.5 | 73.23 | 14.87 | ok |
| skarve-preload | 435.73 | 2.623 [2.591, 2.648] | — | 429.7 | 158.5 | 71.26 | 127.39 | ok |
| skarve-preload-skv (P) | 409.09 | 2.463 [2.443, 2.495] | 2.926 [2.897, 2.960] | 403.7 | 152.9 | 45.90 | 127.39 | ok |
| exact-feature | 145.48 | 0.877 [0.863, 0.889] | 1.042 [1.033, 1.051] | 144.4 | 97.6 | 20.98 | 84.42 | ok |
| exact-raster | 173.21 | 1.050 [1.032, 1.060] | 1.239 [1.232, 1.253] | 222.6 | 124.6 | 32.78 | 84.41 | ok |
| gdal-feature | 147.09 | 0.883 [0.870, 0.986] | 1.061 [1.041, 1.156] | 144.9 | 97.2 | 26.37 | 80.43 | ok |
| gdal-raster | 211.86 | 1.272 [1.253, 1.291] | 1.512 [1.509, 1.530] | 332.6 | 167.6 | 75.88 | 80.49 | ok |
| gdal-feature-rows | 140.81 | 0.848 [0.835, 0.859] | 1.008 [0.997, 1.017] | 139.4 | 96.2 | 20.78 | 80.36 | ok |
| gdal-raster-rows | 206.60 | 1.240 [1.233, 1.256] | 1.476 [1.458, 1.493] | 326.3 | 167.6 | 70.17 | 80.39 | ok |
| terrio | 57.56 | 0.347 [0.344, 0.353] | 0.414 [0.409, 0.418] | 60.4 | 76.0 | 17.97 | 29.34 | ok |
| cogzilla | 526.18 | 3.182 [3.092, 3.203] | 3.730 [3.721, 3.805] | 490.9 | 237.8 | 29.19 | 205.64 | ok |
| exactextractr | 4,072.19 | 24.617 [24.175, 24.778] | 29.131 [28.892, 29.350] | 4,065.9 | 458.9 | 89.73 | — | ok |
| terra-latest-grid | 2,522.83 | 15.236 [15.084, 15.311] | 18.035 [17.870, 18.280] | 2,519.0 | 187.1 | 166.26 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 10 | 10 | 99.99 |
| skarve-skv | 242.00 | 8.50 | terrio | no finite | none | -1,304.67 |
| skarve-preload-skv | 242.00 | 8.50 | skarve | no finite | none | -3,453.49 |
| skarve-preload-skv | 242.00 | 8.50 | terrio | no finite | none | -4,858.15 |
| skarve-preload-skv | 242.00 | 8.50 | skarve-preload | 10 | 12 | 49.97 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 219.49 | — | 1.524 [1.507, 1.543] | 209.2 | 64.7 | 152.54 | 14.87 | ok |
| skarve-skv (P) | 144.32 | 0.656 [0.648, 0.664] | — | 133.1 | 51.0 | 77.91 | 14.87 | ok |
| skarve-preload | 491.05 | 2.239 [2.216, 2.427] | — | 486.6 | 166.6 | 124.63 | 127.39 | ok |
| skarve-preload-skv (P) | 417.13 | 1.911 [1.877, 2.114] | 2.887 [2.867, 3.261] | 412.8 | 153.4 | 50.14 | 127.39 | ok |
| exact-feature | 183.72 | 0.837 [0.832, 0.853] | 1.277 [1.270, 1.292] | 206.4 | 114.8 | 42.91 | 84.39 | ok |
| exact-raster | 184.57 | 0.840 [0.836, 0.846] | 1.279 [1.265, 1.299] | 233.2 | 128.8 | 43.37 | 84.52 | ok |
| gdal-feature | 184.33 | 0.839 [0.836, 0.844] | 1.277 [1.265, 1.287] | 207.8 | 116.9 | 48.02 | 80.36 | ok |
| gdal-raster | 219.73 | 1.000 [0.989, 1.008] | 1.516 [1.509, 1.539] | 342.6 | 167.5 | 84.00 | 80.38 | ok |
| gdal-feature-rows | 178.19 | 0.812 [0.737, 0.819] | 1.227 [1.132, 1.245] | 201.5 | 117.2 | 42.27 | 80.46 | ok |
| gdal-raster-rows | 214.15 | 0.976 [0.972, 0.983] | 1.489 [1.469, 1.507] | 337.3 | 167.4 | 78.65 | 80.37 | ok |
| terrio | 79.32 | 0.359 [0.356, 0.367] | 0.549 [0.541, 0.554] | 96.9 | 89.8 | 40.06 | 29.34 | ok |
| cogzilla | 578.66 | 2.629 [2.610, 2.684] | 4.042 [3.953, 4.068] | 604.5 | 271.5 | 85.00 | 205.57 | ok |
| exactextractr | 4,121.45 | 18.797 [18.652, 18.951] | 28.650 [28.481, 28.775] | 4,152.2 | 487.0 | 115.44 | — | ok |
| terra-latest-grid | 2,676.21 | 12.148 [12.084, 12.279] | 18.517 [18.308, 18.694] | 2,673.9 | 208.6 | 285.82 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 743.47 |
| skarve-skv | 242.00 | 8.50 | terrio | no finite | none | -1,084.20 |
| skarve-preload-skv | 242.00 | 8.50 | skarve | no finite | none | -2,954.79 |
| skarve-preload-skv | 242.00 | 8.50 | terrio | no finite | none | -4,782.46 |
| skarve-preload-skv | 242.00 | 8.50 | skarve-preload | 4 | 4 | 693.49 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 224.69 | — | 1.315 [1.290, 1.327] | 387.3 | 84.3 | 157.69 | 14.87 | ok |
| skarve-skv (P) | 171.66 | 0.760 [0.754, 0.775] | — | 185.3 | 56.3 | 104.87 | 14.87 | ok |
| skarve-preload | 499.00 | 2.215 [2.195, 2.257] | — | 669.7 | 186.6 | 131.44 | 127.34 | ok |
| skarve-preload-skv (P) | 442.32 | 1.963 [1.940, 1.986] | 2.580 [2.559, 2.597] | 460.3 | 158.5 | 76.22 | 127.40 | ok |
| exact-feature | 286.64 | 1.277 [1.229, 1.285] | 1.669 [1.659, 1.683] | 271.6 | 112.4 | 145.47 | 84.41 | ok |
| exact-raster | 244.96 | 1.089 [1.083, 1.102] | 1.431 [1.412, 1.440] | 294.4 | 128.4 | 103.45 | 84.57 | ok |
| gdal-feature | 262.23 | 1.169 [1.156, 1.195] | 1.538 [1.515, 1.561] | 246.9 | 111.5 | 126.43 | 80.33 | ok |
| gdal-raster | 264.85 | 1.182 [1.166, 1.198] | 1.547 [1.529, 1.555] | 388.4 | 168.9 | 128.97 | 80.45 | ok |
| gdal-feature-rows | 246.82 | 1.095 [1.085, 1.184] | 1.441 [1.420, 1.546] | 246.1 | 110.8 | 126.22 | 80.36 | ok |
| gdal-raster-rows | 265.89 | 1.187 [1.174, 1.198] | 1.551 [1.535, 1.561] | 390.2 | 168.9 | 128.93 | 80.38 | ok |
| terrio | 108.24 | 0.457 [0.449, 0.511] | 0.635 [0.588, 0.664] | 206.4 | 108.1 | 68.37 | 29.33 | ok |
| cogzilla | 816.84 | 3.645 [3.546, 3.697] | 4.738 [4.687, 4.844] | 771.6 | 261.3 | 323.29 | 205.58 | ok |
| exactextractr | 4,325.81 | 19.202 [18.871, 19.484] | 25.213 [24.952, 25.417] | 4,356.9 | 527.6 | 294.76 | — | ok |
| terra-latest-grid | 6,002.06 | 26.671 [26.352, 27.089] | 34.995 [34.551, 35.224] | 5,999.5 | 191.5 | 3,628.57 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 5 | 5 | 469.91 |
| skarve-skv | 242.00 | 8.50 | terrio | no finite | none | -1,072.97 |
| skarve-preload-skv | 242.00 | 8.50 | skarve | no finite | none | -3,046.32 |
| skarve-preload-skv | 242.00 | 8.50 | terrio | no finite | none | -4,589.20 |
| skarve-preload-skv | 242.00 | 8.50 | skarve-preload | 5 | 4 | 592.23 |

## Records and import controls · [imports-warm](../data/rc/public/defaults/measured/imports-warm)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.28 | — | 11.478 [10.833, 11.858] | 25.2 | 63.2 | 14.86 | ok |
| skarve-skv (P) | 2.19 | 0.087 [0.084, 0.092] | — | 2.2 | 52.1 | 14.76 | ok |
| skarve-preload | 25.31 | 1.001 [0.992, 1.012] | — | 25.3 | 165.2 | 127.23 | ok |
| skarve-preload-skv (P) | 2.21 | 0.086 [0.083, 0.092] | 0.994 [0.933, 1.028] | 2.1 | 153.7 | 127.21 | ok |
| exact-feature | 15.25 | 0.602 [0.596, 0.610] | 7.006 [6.412, 7.157] | 15.2 | 97.8 | 84.34 | ok |
| exact-raster | 61.74 | 2.306 [2.050, 2.478] | 25.418 [23.926, 28.554] | 61.7 | 134.0 | 84.27 | ok |
| gdal-feature | 15.26 | 0.601 [0.597, 0.612] | 6.981 [6.489, 7.169] | 15.2 | 97.2 | 80.11 | ok |
| gdal-raster | 85.48 | 3.329 [3.261, 3.415] | 38.256 [35.487, 39.485] | 85.5 | 170.2 | 80.16 | ok |
| gdal-feature-rows | 15.17 | 0.603 [0.591, 0.614] | 6.919 [6.397, 7.212] | 15.1 | 96.4 | 80.27 | ok |
| gdal-raster-rows | 85.86 | 3.400 [3.347, 3.434] | 39.245 [36.253, 40.599] | 85.8 | 169.2 | 80.22 | ok |
| terrio | 13.18 | 0.518 [0.504, 0.531] | 5.936 [5.680, 6.145] | 13.2 | 80.1 | 29.33 | ok |
| cogzilla | 18.77 | 0.740 [0.732, 0.747] | 8.562 [7.929, 8.776] | 18.7 | 251.7 | 205.63 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 407.49 | 8.50 | skarve | 18 | none | -104.68 |
| skarve-skv | 407.49 | 8.50 | terrio | 38 | none | -264.35 |
| skarve-preload-skv | 407.49 | 8.50 | skarve | 18 | none | -104.43 |
| skarve-preload-skv | 407.49 | 8.50 | terrio | 38 | none | -264.09 |
| skarve-preload-skv | 407.49 | 8.50 | skarve-preload | 18 | none | -104.25 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.59 | — | 11.438 [11.252, 11.940] | 25.9 | 56.7 | 14.77 | ok |
| skarve-skv (P) | 2.25 | 0.087 [0.084, 0.089] | — | 2.5 | 50.9 | 14.77 | ok |
| skarve-preload | 25.46 | 0.998 [0.985, 1.005] | — | 25.7 | 158.8 | 127.26 | ok |
| skarve-preload-skv (P) | 2.28 | 0.089 [0.087, 0.092] | 1.016 [0.965, 1.057] | 2.6 | 152.9 | 127.07 | ok |
| exact-feature | 15.27 | 0.598 [0.581, 0.618] | 6.881 [6.599, 7.110] | 15.3 | 97.6 | 84.27 | ok |
| exact-raster | 25.22 | 0.984 [0.969, 1.058] | 11.425 [11.033, 12.150] | 77.1 | 142.1 | 84.24 | ok |
| gdal-feature | 15.24 | 0.597 [0.585, 0.606] | 6.789 [6.556, 7.305] | 15.2 | 97.2 | 80.24 | ok |
| gdal-raster | 57.99 | 2.254 [2.159, 2.326] | 25.762 [24.788, 26.772] | 175.3 | 178.1 | 80.41 | ok |
| gdal-feature-rows | 15.08 | 0.592 [0.584, 0.607] | 6.776 [6.624, 7.243] | 15.1 | 96.4 | 80.24 | ok |
| gdal-raster-rows | 58.90 | 2.303 [2.261, 2.325] | 26.383 [25.902, 27.577] | 179.2 | 177.4 | 80.30 | ok |
| terrio | 13.71 | 0.537 [0.521, 0.552] | 6.065 [5.945, 6.453] | 15.3 | 80.2 | 29.21 | ok |
| cogzilla | 18.33 | 0.719 [0.702, 0.729] | 8.229 [8.025, 8.421] | 18.6 | 250.7 | 205.52 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 11 | 11 | 63.09 |
| skarve-skv | 242.00 | 8.50 | terrio | 22 | none | -91.12 |
| skarve-preload-skv | 242.00 | 8.50 | skarve | 11 | 11 | 62.67 |
| skarve-preload-skv | 242.00 | 8.50 | terrio | 22 | none | -91.54 |
| skarve-preload-skv | 242.00 | 8.50 | skarve-preload | 11 | 11 | 61.29 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 80.89 | — | 14.703 [14.045, 14.925] | 80.8 | 67.8 | 14.74 | ok |
| skarve-skv (P) | 5.56 | 0.068 [0.067, 0.071] | — | 5.4 | 51.6 | 14.87 | ok |
| skarve-preload | 81.07 | 1.004 [0.997, 1.010] | — | 81.0 | 169.8 | 127.23 | ok |
| skarve-preload-skv (P) | 5.47 | 0.068 [0.065, 0.070] | 0.984 [0.931, 1.026] | 5.3 | 154.4 | 127.27 | ok |
| exact-feature | 53.62 | 0.662 [0.640, 0.686] | 9.618 [9.124, 10.032] | 53.6 | 115.3 | 84.41 | ok |
| exact-raster | 67.89 | 0.835 [0.751, 0.859] | 11.839 [11.028, 12.478] | 67.9 | 139.8 | 84.39 | ok |
| gdal-feature | 52.67 | 0.649 [0.643, 0.670] | 9.541 [9.171, 9.726] | 52.6 | 114.8 | 80.40 | ok |
| gdal-raster | 92.39 | 1.138 [1.134, 1.159] | 16.720 [16.144, 17.009] | 92.3 | 172.0 | 80.26 | ok |
| gdal-feature-rows | 52.31 | 0.648 [0.641, 0.663] | 9.426 [9.186, 9.764] | 52.3 | 113.9 | 80.36 | ok |
| gdal-raster-rows | 92.12 | 1.139 [1.130, 1.149] | 16.580 [15.948, 17.108] | 92.0 | 171.8 | 80.24 | ok |
| terrio | 44.41 | 0.550 [0.536, 0.570] | 7.971 [7.815, 8.379] | 44.4 | 98.9 | 29.33 | ok |
| cogzilla | 75.89 | 0.940 [0.881, 0.954] | 13.213 [12.833, 13.987] | 75.8 | 305.7 | 205.30 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 407.49 | 8.50 | skarve | 6 | 6 | 572.55 |
| skarve-skv | 407.49 | 8.50 | terrio | 11 | 11 | 99.78 |
| skarve-preload-skv | 407.49 | 8.50 | skarve | 6 | 6 | 574.36 |
| skarve-preload-skv | 407.49 | 8.50 | terrio | 11 | 11 | 101.59 |
| skarve-preload-skv | 407.49 | 8.50 | skarve-preload | 6 | 6 | 580.08 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.82 | — | 14.278 [13.887, 14.501] | 83.1 | 67.3 | 14.76 | ok |
| skarve-skv (P) | 5.82 | 0.070 [0.069, 0.072] | — | 6.1 | 51.2 | 14.79 | ok |
| skarve-preload | 83.02 | 1.000 [0.983, 1.011] | — | 83.3 | 169.6 | 127.34 | ok |
| skarve-preload-skv (P) | 5.58 | 0.067 [0.066, 0.070] | 0.958 [0.907, 0.998] | 5.9 | 153.4 | 127.25 | ok |
| exact-feature | 31.78 | 0.380 [0.369, 0.392] | 5.416 [5.158, 5.648] | 63.1 | 124.4 | 84.43 | ok |
| exact-raster | 33.14 | 0.400 [0.389, 0.408] | 5.618 [5.352, 6.004] | 84.2 | 151.7 | 84.45 | ok |
| gdal-feature | 30.93 | 0.373 [0.368, 0.375] | 5.296 [4.985, 5.433] | 62.6 | 127.4 | 80.14 | ok |
| gdal-raster | 64.13 | 0.770 [0.758, 0.789] | 10.956 [10.616, 11.160] | 183.8 | 180.3 | 80.29 | ok |
| gdal-feature-rows | 30.67 | 0.369 [0.359, 0.379] | 5.192 [5.085, 5.420] | 62.1 | 127.6 | 80.26 | ok |
| gdal-raster-rows | 64.27 | 0.771 [0.741, 0.797] | 10.977 [10.331, 11.328] | 182.8 | 179.7 | 80.30 | ok |
| terrio | 34.37 | 0.415 [0.402, 0.425] | 5.911 [5.458, 6.214] | 47.3 | 112.0 | 29.34 | ok |
| cogzilla | 62.52 | 0.753 [0.728, 0.759] | 10.786 [9.968, 10.900] | 105.0 | 344.0 | 205.50 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 768.26 |
| skarve-skv | 242.00 | 8.50 | gdal-feature-rows | 10 | 10 | 85.92 |
| skarve-preload-skv | 242.00 | 8.50 | skarve | 4 | 4 | 771.66 |
| skarve-preload-skv | 242.00 | 8.50 | gdal-feature-rows | 10 | 10 | 89.32 |
| skarve-preload-skv | 242.00 | 8.50 | skarve-preload | 4 | 4 | 768.73 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 86.41 | — | 6.248 [6.124, 6.301] | 86.4 | 70.0 | 14.87 | ok |
| skarve-skv (P) | 13.90 | 0.160 [0.159, 0.163] | — | 13.8 | 53.7 | 14.86 | ok |
| skarve-preload | 86.65 | 1.001 [0.994, 1.007] | — | 86.6 | 171.5 | 127.25 | ok |
| skarve-preload-skv (P) | 14.10 | 0.162 [0.158, 0.166] | 1.003 [0.984, 1.024] | 14.0 | 155.9 | 127.33 | ok |
| exact-feature | 63.10 | 0.730 [0.718, 0.732] | 4.509 [4.439, 4.585] | 63.0 | 106.9 | 84.05 | ok |
| exact-raster | 78.43 | 0.905 [0.799, 0.913] | 5.536 [5.023, 5.714] | 78.4 | 134.8 | 84.14 | ok |
| gdal-feature | 59.41 | 0.685 [0.676, 0.692] | 4.243 [4.178, 4.375] | 59.3 | 109.8 | 80.11 | ok |
| gdal-raster | 99.77 | 1.154 [1.139, 1.169] | 7.206 [6.988, 7.261] | 99.7 | 170.9 | 80.11 | ok |
| gdal-feature-rows | 59.70 | 0.686 [0.676, 0.698] | 4.244 [4.184, 4.343] | 59.7 | 106.7 | 80.25 | ok |
| gdal-raster-rows | 101.92 | 1.177 [1.157, 1.190] | 7.297 [7.112, 7.495] | 101.9 | 169.9 | 80.19 | ok |
| terrio | 70.22 | 0.804 [0.789, 0.819] | 4.988 [4.894, 5.177] | 70.2 | 96.5 | 29.26 | ok |
| cogzilla | 100.99 | 1.168 [1.159, 1.173] | 7.309 [7.120, 7.338] | 101.0 | 264.3 | 205.46 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 407.49 | 8.50 | skarve | 6 | 6 | 537.75 |
| skarve-skv | 407.49 | 8.50 | gdal-feature | 9 | 9 | 182.15 |
| skarve-preload-skv | 407.49 | 8.50 | skarve | 6 | 6 | 536.36 |
| skarve-preload-skv | 407.49 | 8.50 | gdal-feature | 9 | 10 | 180.76 |
| skarve-preload-skv | 407.49 | 8.50 | skarve-preload | 6 | 6 | 535.71 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 87.93 | — | 6.452 [6.220, 6.578] | 88.2 | 69.0 | 14.87 | ok |
| skarve-skv (P) | 13.67 | 0.155 [0.152, 0.161] | — | 15.4 | 54.2 | 14.76 | ok |
| skarve-preload | 88.27 | 1.003 [1.001, 1.009] | — | 88.6 | 171.1 | 127.29 | ok |
| skarve-preload-skv (P) | 13.67 | 0.155 [0.152, 0.158] | 1.000 [0.963, 1.014] | 14.8 | 156.6 | 127.27 | ok |
| exact-feature | 63.06 | 0.716 [0.712, 0.736] | 4.643 [4.513, 4.729] | 63.1 | 116.7 | 84.20 | ok |
| exact-raster | 41.80 | 0.477 [0.473, 0.487] | 3.071 [2.937, 3.188] | 93.6 | 143.2 | 84.14 | ok |
| gdal-feature | 63.31 | 0.714 [0.705, 0.729] | 4.593 [4.498, 4.734] | 63.2 | 117.0 | 80.30 | ok |
| gdal-raster | 71.33 | 0.817 [0.802, 0.875] | 5.345 [5.132, 5.531] | 181.8 | 179.3 | 80.23 | ok |
| gdal-feature-rows | 62.71 | 0.712 [0.703, 0.727] | 4.570 [4.527, 4.693] | 62.6 | 116.0 | 80.28 | ok |
| gdal-raster-rows | 74.49 | 0.852 [0.844, 0.868] | 5.520 [5.324, 5.583] | 194.1 | 178.0 | 80.33 | ok |
| terrio | 51.72 | 0.589 [0.578, 0.610] | 3.773 [3.620, 3.966] | 82.1 | 113.2 | 29.23 | ok |
| cogzilla | 100.99 | 1.150 [1.140, 1.159] | 7.377 [7.266, 7.495] | 101.3 | 263.5 | 205.38 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 721.23 |
| skarve-skv | 242.00 | 8.50 | exact-raster | 9 | 8 | 146.55 |
| skarve-preload-skv | 242.00 | 8.50 | skarve | 4 | 4 | 722.42 |
| skarve-preload-skv | 242.00 | 8.50 | exact-raster | 9 | 8 | 147.74 |
| skarve-preload-skv | 242.00 | 8.50 | skarve-preload | 4 | 4 | 729.13 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.65 | — | 0.945 [0.932, 0.948] | 51.6 | 55.6 | 14.76 | ok |
| skarve-skv (P) | 54.80 | 1.058 [1.055, 1.073] | — | 54.7 | 56.7 | 14.76 | ok |
| skarve-preload | 51.86 | 1.004 [1.000, 1.013] | — | 51.8 | 158.4 | 127.37 | ok |
| skarve-preload-skv (P) | 55.26 | 1.069 [1.053, 1.077] | 1.004 [0.996, 1.014] | 55.2 | 158.8 | 127.29 | ok |
| exact-feature | 69.93 | 1.356 [1.346, 1.365] | 1.274 [1.265, 1.289] | 69.9 | 95.4 | 84.30 | ok |
| exact-raster | 54.45 | 1.055 [1.048, 1.063] | 0.992 [0.988, 0.997] | 54.4 | 98.2 | 84.28 | ok |
| gdal-feature | 33.62 | 0.650 [0.649, 0.657] | 0.614 [0.608, 0.617] | 33.5 | 93.6 | 80.31 | ok |
| gdal-raster | 33.58 | 0.652 [0.649, 0.655] | 0.613 [0.609, 0.619] | 33.6 | 96.4 | 80.25 | ok |
| gdal-feature-rows | 43.07 | 0.835 [0.829, 0.840] | 0.785 [0.779, 0.790] | 43.0 | 92.6 | 80.13 | ok |
| gdal-raster-rows | 43.48 | 0.844 [0.837, 0.847] | 0.792 [0.787, 0.799] | 43.5 | 95.5 | 80.27 | ok |
| terrio | 104.98 | 2.034 [2.021, 2.051] | 1.914 [1.904, 1.919] | 104.9 | 85.7 | 29.21 | ok |
| cogzilla | 108.27 | 2.102 [2.084, 2.108] | 1.976 [1.963, 1.995] | 108.2 | 245.4 | 205.47 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.39 | 0.12 | skarve | no finite | none | -49.72 |
| skarve-skv | 7.39 | 0.12 | gdal-raster | no finite | none | -282.94 |
| skarve-preload-skv | 7.39 | 0.12 | skarve | no finite | none | -52.55 |
| skarve-preload-skv | 7.39 | 0.12 | gdal-raster | no finite | none | -285.78 |
| skarve-preload-skv | 7.39 | 0.12 | skarve-preload | no finite | none | -48.57 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.07 | — | 0.994 [0.978, 1.099] | 67.5 | 63.1 | 14.87 | ok |
| skarve-skv (P) | 30.11 | 1.006 [0.910, 1.022] | — | 65.9 | 60.6 | 14.86 | ok |
| skarve-preload | 29.80 | 0.992 [0.923, 1.035] | — | 67.5 | 163.0 | 127.32 | ok |
| skarve-preload-skv (P) | 30.23 | 1.020 [0.899, 1.029] | 1.006 [0.989, 1.020] | 65.0 | 162.9 | 127.24 | ok |
| exact-feature | 69.53 | 2.326 [2.097, 2.365] | 2.312 [2.297, 2.355] | 69.5 | 95.4 | 84.38 | ok |
| exact-raster | 54.76 | 1.823 [1.658, 1.854] | 1.814 [1.795, 1.845] | 54.8 | 98.2 | 84.34 | ok |
| gdal-feature | 33.68 | 1.118 [1.020, 1.137] | 1.113 [1.100, 1.145] | 33.7 | 93.5 | 80.23 | ok |
| gdal-raster | 33.49 | 1.119 [1.013, 1.131] | 1.114 [1.103, 1.133] | 33.5 | 96.6 | 80.40 | ok |
| gdal-feature-rows | 42.99 | 1.417 [1.301, 1.465] | 1.430 [1.418, 1.456] | 43.0 | 92.7 | 80.29 | ok |
| gdal-raster-rows | 43.20 | 1.439 [1.307, 1.460] | 1.432 [1.421, 1.459] | 43.2 | 95.6 | 80.26 | ok |
| terrio | 49.22 | 1.612 [1.467, 1.692] | 1.644 [1.613, 1.666] | 175.8 | 89.7 | 29.33 | ok |
| cogzilla | 107.84 | 3.584 [3.268, 3.651] | 3.593 [3.543, 3.654] | 108.1 | 245.0 | 205.40 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.19 | 0.12 | skarve | no finite | 5 | 6.64 |
| skarve-skv | 7.19 | 0.12 | gdal-raster | 3 | 3 | 38.22 |
| skarve-preload-skv | 7.19 | 0.12 | skarve | no finite | 6 | -0.24 |
| skarve-preload-skv | 7.19 | 0.12 | gdal-raster | 3 | 5 | 31.35 |
| skarve-preload-skv | 7.19 | 0.12 | skarve-preload | no finite | none | -8.92 |

### coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.71 | — | 1.025 [0.976, 1.048] | 3.7 | 51.5 | 14.73 | ok |
| skarve-skv (P) | 3.62 | 0.976 [0.954, 1.025] | — | 3.6 | 51.3 | 14.73 | ok |
| skarve-preload | 3.54 | 0.962 [0.937, 0.983] | — | 3.5 | 153.7 | 127.26 | ok |
| skarve-preload-skv (P) | 3.55 | 0.963 [0.937, 0.992] | 0.970 [0.932, 1.019] | 3.5 | 153.9 | 127.17 | ok |
| exact-feature | 6.62 | 1.801 [1.774, 1.863] | 1.838 [1.751, 1.896] | 6.6 | 91.9 | 84.37 | ok |
| exact-raster | 6.50 | 1.754 [1.697, 1.811] | 1.774 [1.742, 1.838] | 6.5 | 92.1 | 84.19 | ok |
| gdal-feature | 5.77 | 1.555 [1.526, 1.605] | 1.592 [1.514, 1.642] | 5.7 | 91.5 | 80.20 | ok |
| gdal-raster | 5.96 | 1.621 [1.587, 1.654] | 1.630 [1.573, 1.699] | 5.9 | 92.3 | 80.25 | ok |
| gdal-feature-rows | 6.14 | 1.683 [1.630, 1.726] | 1.711 [1.634, 1.751] | 6.1 | 90.6 | 80.26 | ok |
| gdal-raster-rows | 6.53 | 1.787 [1.704, 1.842] | 1.819 [1.689, 1.873] | 6.5 | 91.4 | 80.14 | ok |
| terrio | 4.79 | 1.291 [1.254, 1.356] | 1.326 [1.281, 1.356] | 4.8 | 69.5 | 29.33 | ok |
| cogzilla | 13.00 | 3.520 [3.444, 3.643] | 3.567 [3.450, 3.729] | 12.9 | 242.6 | 205.54 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.40 | 0.06 | skarve | 60 | none | -4.92 |
| skarve-skv | 5.40 | 0.06 | terrio | 5 | 6 | 9.35 |
| skarve-preload-skv | 5.40 | 0.06 | skarve | 34 | none | -3.57 |
| skarve-preload-skv | 5.40 | 0.06 | terrio | 5 | 5 | 10.71 |
| skarve-preload-skv | 5.40 | 0.06 | skarve-preload | no finite | none | -5.37 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.51 | — | 0.961 [0.928, 1.013] | 4.2 | 51.6 | 14.76 | ok |
| skarve-skv (P) | 3.65 | 1.040 [0.988, 1.078] | — | 4.3 | 51.8 | 14.77 | ok |
| skarve-preload | 3.63 | 1.036 [0.993, 1.053] | — | 4.5 | 153.7 | 127.27 | ok |
| skarve-preload-skv (P) | 3.67 | 1.049 [1.008, 1.082] | 0.993 [0.988, 1.037] | 4.4 | 153.9 | 127.28 | ok |
| exact-feature | 7.88 | 2.242 [2.175, 2.294] | 2.156 [2.070, 2.208] | 10.0 | 92.8 | 84.50 | ok |
| exact-raster | 7.59 | 2.145 [2.036, 2.235] | 2.054 [1.981, 2.165] | 10.9 | 92.7 | 84.46 | ok |
| gdal-feature | 7.23 | 2.084 [1.987, 2.106] | 1.975 [1.905, 2.035] | 9.4 | 92.3 | 80.29 | ok |
| gdal-raster | 8.17 | 2.297 [2.288, 2.372] | 2.226 [2.127, 2.276] | 14.9 | 92.8 | 80.36 | ok |
| gdal-feature-rows | 7.57 | 2.137 [2.070, 2.220] | 2.086 [1.968, 2.139] | 9.8 | 91.4 | 80.30 | ok |
| gdal-raster-rows | 8.66 | 2.431 [2.376, 2.563] | 2.342 [2.254, 2.429] | 15.3 | 91.8 | 80.16 | ok |
| terrio | 4.50 | 1.314 [1.244, 1.519] | 1.231 [1.208, 1.431] | 8.4 | 71.1 | 29.22 | ok |
| cogzilla | 13.01 | 3.691 [3.606, 3.829] | 3.570 [3.441, 3.685] | 14.1 | 243.5 | 205.50 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.70 | 0.06 | skarve | no finite | none | -7.50 |
| skarve-skv | 5.70 | 0.06 | terrio | 7 | 6 | 8.52 |
| skarve-preload-skv | 5.70 | 0.06 | skarve | no finite | none | -7.94 |
| skarve-preload-skv | 5.70 | 0.06 | terrio | 7 | 6 | 8.08 |
| skarve-preload-skv | 5.70 | 0.06 | skarve-preload | no finite | none | -6.36 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.04 | — | 1.407 [1.386, 1.417] | 70.9 | 74.1 | 14.86 | ok |
| skarve-skv (P) | 50.62 | 0.711 [0.706, 0.722] | — | 50.5 | 59.0 | 14.86 | ok |
| skarve-preload | 70.87 | 1.001 [0.991, 1.003] | — | 70.8 | 176.5 | 127.20 | ok |
| skarve-preload-skv (P) | 50.71 | 0.715 [0.706, 0.726] | 1.002 [0.993, 1.041] | 50.6 | 160.8 | 127.24 | ok |
| exact-feature | 352.96 | 4.954 [4.932, 5.065] | 6.969 [6.939, 7.018] | 352.8 | 123.2 | 84.49 | ok |
| exact-raster | 255.56 | 3.608 [3.547, 3.654] | 5.049 [5.012, 5.101] | 255.5 | 147.2 | 84.41 | ok |
| gdal-feature | 56.52 | 0.796 [0.793, 0.804] | 1.119 [1.113, 1.127] | 56.4 | 119.2 | 80.35 | ok |
| gdal-raster | 102.20 | 1.442 [1.417, 1.456] | 2.020 [1.967, 2.062] | 102.1 | 187.1 | 80.39 | ok |
| gdal-feature-rows | 151.50 | 2.151 [2.119, 2.172] | 3.000 [2.985, 3.067] | 151.4 | 119.2 | 80.22 | ok |
| gdal-raster-rows | 195.44 | 2.750 [2.740, 2.785] | 3.867 [3.839, 3.889] | 195.4 | 186.5 | 80.25 | ok |
| terrio | 125.26 | 1.764 [1.738, 1.789] | 2.478 [2.449, 2.494] | 125.1 | 141.8 | 29.26 | ok |
| cogzilla | 686.03 | 9.667 [9.605, 9.813] | 13.581 [13.514, 13.612] | 685.9 | 297.9 | 205.54 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 139.57 | 2.21 | skarve | 7 | 7 | 124.58 |
| skarve-skv | 139.57 | 2.21 | gdal-feature | 24 | none | -52.81 |
| skarve-preload-skv | 139.57 | 2.21 | skarve | 7 | 8 | 117.65 |
| skarve-preload-skv | 139.57 | 2.21 | gdal-feature | 25 | none | -59.73 |
| skarve-preload-skv | 139.57 | 2.21 | skarve-preload | 7 | 7 | 118.25 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 43.18 | — | 1.462 [1.421, 1.539] | 147.5 | 86.7 | 14.86 | ok |
| skarve-skv (P) | 28.66 | 0.684 [0.650, 0.704] | — | 93.6 | 63.9 | 14.86 | ok |
| skarve-preload | 42.04 | 0.977 [0.939, 1.025] | — | 142.2 | 191.6 | 127.24 | ok |
| skarve-preload-skv (P) | 29.18 | 0.684 [0.668, 0.702] | 1.024 [0.971, 1.031] | 94.8 | 166.5 | 127.24 | ok |
| exact-feature | 384.24 | 8.887 [8.737, 9.241] | 13.386 [12.718, 13.592] | 387.6 | 138.7 | 84.28 | ok |
| exact-raster | 242.79 | 5.629 [5.521, 5.855] | 8.416 [7.807, 8.573] | 275.7 | 147.4 | 84.36 | ok |
| gdal-feature | 94.43 | 2.200 [2.137, 2.282] | 3.229 [3.070, 3.350] | 96.7 | 123.9 | 80.20 | ok |
| gdal-raster | 72.36 | 1.676 [1.646, 1.785] | 2.516 [2.432, 2.579] | 158.2 | 167.6 | 80.43 | ok |
| gdal-feature-rows | 187.98 | 4.381 [4.257, 4.548] | 6.568 [6.188, 6.684] | 190.3 | 125.9 | 80.24 | ok |
| gdal-raster-rows | 167.16 | 3.903 [3.804, 3.998] | 5.806 [5.447, 5.926] | 252.2 | 168.2 | 80.31 | ok |
| terrio | 71.86 | 1.661 [1.632, 1.729] | 2.486 [2.370, 2.532] | 232.2 | 162.8 | 29.34 | ok |
| cogzilla | 674.58 | 15.626 [15.414, 16.277] | 23.482 [22.285, 23.849] | 674.9 | 297.2 | 205.57 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 81.33 | 2.21 | skarve | 6 | 7 | 97.19 |
| skarve-skv | 81.33 | 2.21 | terrio | 2 | 2 | 474.77 |
| skarve-preload-skv | 81.33 | 2.21 | skarve | 6 | 7 | 96.42 |
| skarve-preload-skv | 81.33 | 2.21 | terrio | 2 | 2 | 474.01 |
| skarve-preload-skv | 81.33 | 2.21 | skarve-preload | 7 | 7 | 87.47 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 113.21 | — | 2.723 [2.678, 2.768] | 113.2 | 76.9 | 14.86 | ok |
| skarve-skv (P) | 41.33 | 0.367 [0.361, 0.373] | — | 41.3 | 54.7 | 14.86 | ok |
| skarve-preload | 113.54 | 1.001 [0.999, 1.007] | — | 113.5 | 179.6 | 127.26 | ok |
| skarve-preload-skv (P) | 41.45 | 0.365 [0.363, 0.372] | 1.002 [0.990, 1.014] | 41.4 | 156.8 | 127.12 | ok |
| exact-feature | 136.66 | 1.207 [1.185, 1.219] | 3.277 [3.221, 3.344] | 136.4 | 119.7 | 84.21 | ok |
| exact-raster | 121.27 | 1.077 [1.058, 1.088] | 2.931 [2.902, 2.949] | 121.1 | 136.1 | 84.22 | ok |
| gdal-feature | 115.54 | 1.020 [1.016, 1.028] | 2.782 [2.733, 2.805] | 115.4 | 119.9 | 80.26 | ok |
| gdal-raster | 136.55 | 1.208 [1.203, 1.224] | 3.315 [3.234, 3.348] | 136.5 | 172.2 | 80.30 | ok |
| gdal-feature-rows | 121.48 | 1.068 [1.060, 1.083] | 2.943 [2.845, 2.962] | 121.4 | 118.6 | 80.19 | ok |
| gdal-raster-rows | 142.21 | 1.256 [1.247, 1.272] | 3.422 [3.384, 3.470] | 142.0 | 170.9 | 80.20 | ok |
| terrio | 90.89 | 0.806 [0.796, 0.826] | 2.196 [2.179, 2.230] | 90.9 | 128.7 | 29.33 | ok |
| cogzilla | 290.10 | 2.556 [2.530, 2.621] | 7.010 [6.897, 7.058] | 290.1 | 272.9 | 205.32 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 407.49 | 8.50 | skarve | 6 | 6 | 523.62 |
| skarve-skv | 407.49 | 8.50 | terrio | 9 | 9 | 244.40 |
| skarve-preload-skv | 407.49 | 8.50 | skarve | 6 | 6 | 523.97 |
| skarve-preload-skv | 407.49 | 8.50 | terrio | 9 | 9 | 244.75 |
| skarve-preload-skv | 407.49 | 8.50 | skarve-preload | 6 | 6 | 527.51 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.31 | — | 2.696 [2.568, 2.911] | 249.7 | 106.1 | 14.76 | ok |
| skarve-skv (P) | 31.36 | 0.371 [0.344, 0.389] | — | 53.4 | 59.2 | 14.79 | ok |
| skarve-preload | 88.25 | 1.041 [0.902, 1.094] | — | 251.1 | 199.7 | 127.36 | ok |
| skarve-preload-skv (P) | 31.08 | 0.366 [0.348, 0.388] | 0.989 [0.962, 1.037] | 53.7 | 161.2 | 127.12 | ok |
| exact-feature | 137.93 | 1.653 [1.527, 1.691] | 4.416 [4.256, 4.550] | 138.0 | 131.2 | 84.41 | ok |
| exact-raster | 94.60 | 1.138 [1.060, 1.177] | 3.023 [2.979, 3.097] | 146.5 | 144.5 | 84.20 | ok |
| gdal-feature | 114.88 | 1.388 [1.279, 1.429] | 3.657 [3.587, 3.781] | 115.2 | 125.0 | 80.32 | ok |
| gdal-raster | 108.80 | 1.318 [1.207, 1.347] | 3.463 [3.410, 3.568] | 222.9 | 180.1 | 80.29 | ok |
| gdal-feature-rows | 118.67 | 1.413 [1.338, 1.484] | 3.800 [3.735, 3.954] | 118.7 | 139.1 | 80.34 | ok |
| gdal-raster-rows | 114.00 | 1.377 [1.268, 1.423] | 3.674 [3.565, 3.715] | 227.6 | 180.4 | 80.14 | ok |
| terrio | 65.23 | 0.760 [0.704, 0.796] | 2.056 [1.899, 2.170] | 159.1 | 131.2 | 29.24 | ok |
| cogzilla | 287.14 | 3.459 [3.186, 3.583] | 9.325 [8.891, 9.604] | 287.4 | 271.6 | 205.24 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 5 | 5 | 459.72 |
| skarve-skv | 242.00 | 8.50 | terrio | 8 | 8 | 185.14 |
| skarve-preload-skv | 242.00 | 8.50 | skarve | 5 | 5 | 461.40 |
| skarve-preload-skv | 242.00 | 8.50 | terrio | 8 | 8 | 186.83 |
| skarve-preload-skv | 242.00 | 8.50 | skarve-preload | 5 | 5 | 481.53 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 122.45 | — | 2.056 [2.049, 2.068] | 122.4 | 81.3 | 14.87 | ok |
| skarve-skv (P) | 59.48 | 0.486 [0.484, 0.488] | — | 59.4 | 56.3 | 14.79 | ok |
| skarve-preload | 122.84 | 0.999 [0.996, 1.018] | — | 122.8 | 179.0 | 127.33 | ok |
| skarve-preload-skv (P) | 59.59 | 0.485 [0.480, 0.490] | 1.002 [0.993, 1.009] | 59.5 | 158.1 | 127.28 | ok |
| exact-feature | 369.89 | 3.014 [2.986, 3.050] | 6.202 [6.178, 6.288] | 369.8 | 120.5 | 84.23 | ok |
| exact-raster | 308.93 | 2.526 [2.454, 2.538] | 5.193 [5.000, 5.254] | 308.9 | 141.4 | 84.27 | ok |
| gdal-feature | 204.11 | 1.660 [1.651, 1.684] | 3.423 [3.388, 3.481] | 204.0 | 122.3 | 80.31 | ok |
| gdal-raster | 233.67 | 1.912 [1.892, 1.922] | 3.926 [3.902, 3.959] | 233.6 | 173.2 | 80.36 | ok |
| gdal-feature-rows | 257.04 | 2.096 [2.070, 2.119] | 4.310 [4.285, 4.347] | 256.9 | 119.8 | 80.35 | ok |
| gdal-raster-rows | 282.12 | 2.300 [2.288, 2.320] | 4.740 [4.711, 4.789] | 282.0 | 173.0 | 80.07 | ok |
| terrio | 109.72 | 0.893 [0.887, 0.909] | 1.841 [1.827, 1.870] | 109.6 | 141.9 | 29.32 | ok |
| cogzilla | 621.69 | 5.080 [5.033, 5.108] | 10.468 [10.386, 10.504] | 621.6 | 283.3 | 205.47 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 407.49 | 8.50 | skarve | 7 | 7 | 411.98 |
| skarve-skv | 407.49 | 8.50 | terrio | 9 | 9 | 246.77 |
| skarve-preload-skv | 407.49 | 8.50 | skarve | 7 | 7 | 410.22 |
| skarve-preload-skv | 407.49 | 8.50 | terrio | 9 | 9 | 245.00 |
| skarve-preload-skv | 407.49 | 8.50 | skarve-preload | 7 | 7 | 419.28 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 171.77 | — | 5.960 [5.717, 6.348] | 625.3 | 118.9 | 14.86 | ok |
| skarve-skv (P) | 28.07 | 0.168 [0.158, 0.175] | — | 89.4 | 61.7 | 14.85 | ok |
| skarve-preload | 166.95 | 0.992 [0.950, 1.009] | — | 615.4 | 214.7 | 127.27 | ok |
| skarve-preload-skv (P) | 28.89 | 0.166 [0.162, 0.175] | 0.981 [0.968, 1.065] | 92.9 | 164.6 | 127.34 | ok |
| exact-feature | 386.06 | 2.253 [2.218, 2.308] | 13.756 [12.880, 13.961] | 387.3 | 143.4 | 84.24 | ok |
| exact-raster | 275.76 | 1.605 [1.583, 1.656] | 9.790 [9.173, 9.988] | 327.4 | 162.8 | 84.29 | ok |
| gdal-feature | 220.06 | 1.302 [1.248, 1.327] | 7.817 [7.322, 7.916] | 220.6 | 152.9 | 80.23 | ok |
| gdal-raster | 213.36 | 1.255 [1.224, 1.284] | 7.575 [7.182, 7.638] | 332.6 | 180.7 | 80.30 | ok |
| gdal-feature-rows | 270.06 | 1.575 [1.549, 1.603] | 9.520 [8.922, 9.844] | 270.3 | 145.9 | 80.37 | ok |
| gdal-raster-rows | 260.81 | 1.525 [1.490, 1.568] | 9.220 [8.635, 9.392] | 380.6 | 184.5 | 80.16 | ok |
| terrio | 62.25 | 0.363 [0.354, 0.373] | 2.187 [2.079, 2.274] | 167.7 | 153.2 | 29.23 | ok |
| cogzilla | 625.34 | 3.636 [3.599, 3.747] | 22.298 [20.788, 22.520] | 625.6 | 282.3 | 205.57 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 2 | 2 | 1,608.02 |
| skarve-skv | 242.00 | 8.50 | terrio | 8 | 8 | 196.84 |
| skarve-preload-skv | 242.00 | 8.50 | skarve | 2 | 2 | 1,604.68 |
| skarve-preload-skv | 242.00 | 8.50 | terrio | 8 | 8 | 193.50 |
| skarve-preload-skv | 242.00 | 8.50 | skarve-preload | 2 | 2 | 1,575.25 |

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 43.70 | — | 1.252 [1.119, 1.268] | 43.6 | 59.8 | 14.87 | ok |
| skarve-skv (P) | 35.22 | 0.799 [0.789, 0.893] | — | 35.2 | 52.0 | 14.87 | ok |
| skarve-preload | 43.64 | 1.000 [0.992, 1.004] | — | 43.6 | 161.7 | 127.11 | ok |
| skarve-preload-skv (P) | 34.71 | 0.794 [0.776, 0.807] | 0.979 [0.883, 1.017] | 34.7 | 153.9 | 127.23 | ok |
| exact-feature | 66.41 | 1.516 [1.500, 1.530] | 1.856 [1.698, 1.927] | 66.3 | 117.7 | 84.36 | ok |
| exact-raster | 79.78 | 1.828 [1.804, 1.842] | 2.252 [2.057, 2.306] | 79.7 | 128.6 | 84.43 | ok |
| gdal-feature | 60.83 | 1.391 [1.379, 1.402] | 1.730 [1.554, 1.768] | 60.8 | 115.7 | 80.25 | ok |
| gdal-raster | 103.47 | 2.368 [2.346, 2.405] | 2.947 [2.668, 3.024] | 103.4 | 139.4 | 80.31 | ok |
| gdal-feature-rows | 56.94 | 1.308 [1.291, 1.314] | 1.602 [1.460, 1.661] | 56.9 | 115.9 | 80.24 | ok |
| gdal-raster-rows | 104.50 | 2.392 [2.359, 2.432] | 2.939 [2.694, 3.030] | 104.4 | 138.5 | 80.30 | ok |
| terrio | 54.28 | 1.242 [1.224, 1.248] | 1.538 [1.390, 1.571] | 54.2 | 98.4 | 29.34 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 421.84 | 10.65 | skarve | 50 | none | -326.30 |
| skarve-skv | 421.84 | 10.65 | terrio | 23 | none | -190.54 |
| skarve-preload-skv | 421.84 | 10.65 | skarve | 47 | none | -304.88 |
| skarve-preload-skv | 421.84 | 10.65 | terrio | 22 | none | -169.12 |
| skarve-preload-skv | 421.84 | 10.65 | skarve-preload | 48 | none | -305.94 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.43 | — | 1.666 [1.623, 1.765] | 58.2 | 62.9 | 14.87 | ok |
| skarve-skv (P) | 11.62 | 0.600 [0.567, 0.616] | — | 39.4 | 53.4 | 14.88 | ok |
| skarve-preload | 18.91 | 0.985 [0.957, 1.003] | — | 57.5 | 165.5 | 127.29 | ok |
| skarve-preload-skv (P) | 11.64 | 0.598 [0.564, 0.617] | 0.995 [0.975, 1.017] | 39.3 | 155.5 | 127.31 | ok |
| exact-feature | 84.92 | 4.380 [4.079, 4.458] | 7.277 [7.093, 7.367] | 202.9 | 118.1 | 84.32 | ok |
| exact-raster | 103.60 | 5.339 [4.942, 5.469] | 8.898 [8.728, 8.981] | 265.0 | 124.0 | 84.51 | ok |
| gdal-feature | 77.65 | 4.003 [3.800, 4.085] | 6.653 [6.505, 6.728] | 210.5 | 127.9 | 80.21 | ok |
| gdal-raster | 132.65 | 6.792 [6.460, 6.956] | 11.401 [11.015, 11.688] | 315.8 | 139.2 | 80.26 | ok |
| gdal-feature-rows | 78.36 | 4.023 [3.841, 4.114] | 6.677 [6.611, 6.908] | 211.0 | 127.2 | 80.31 | ok |
| gdal-raster-rows | 132.54 | 6.781 [6.426, 7.050] | 11.431 [10.977, 11.740] | 313.8 | 138.8 | 80.35 | ok |
| terrio | 34.93 | 1.813 [1.669, 1.837] | 3.014 [2.878, 3.062] | 85.7 | 101.0 | 29.23 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 217.24 | 10.65 | skarve | 28 | none | -112.98 |
| skarve-skv | 217.24 | 10.65 | terrio | 10 | 10 | 80.64 |
| skarve-preload-skv | 217.24 | 10.65 | skarve | 28 | none | -111.75 |
| skarve-preload-skv | 217.24 | 10.65 | terrio | 10 | 10 | 81.86 |
| skarve-preload-skv | 217.24 | 10.65 | skarve-preload | 30 | none | -118.25 |

## Two-CPU scaling · [scale-cpu](../data/rc/public/defaults/measured/scale-cpu)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### three · 3 km radius · 2 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.47 | — | 10.803 [10.581, 10.985] | 25.7 | 158.6 | ok |
| skarve-skv (P) | 2.36 | 0.093 [0.091, 0.095] | — | 2.6 | 152.8 | ok |
| exact-feature | 15.14 | 0.597 [0.587, 0.602] | 6.439 [6.282, 6.520] | 15.1 | 97.7 | ok |
| exact-raster | 42.01 | 1.651 [1.634, 1.661] | 17.879 [17.598, 17.922] | 73.8 | 126.6 | ok |
| gdal-feature | 15.30 | 0.599 [0.594, 0.604] | 6.478 [6.340, 6.574] | 15.3 | 97.1 | ok |
| gdal-raster | 96.99 | 3.668 [3.606, 3.833] | 39.856 [38.675, 41.544] | 169.9 | 162.6 | ok |
| exactextractr | 29.42 | 1.151 [1.135, 1.212] | 12.419 [12.083, 13.159] | 29.0 | 587.9 | ok |
| terra-latest-grid | 26.44 | 1.038 [1.019, 1.065] | 11.250 [11.014, 11.556] | 27.0 | 238.4 | ok |
| terrio | 13.33 | 0.526 [0.518, 0.537] | 5.601 [5.484, 5.896] | 13.9 | 79.8 | ok |
| cogzilla | 18.19 | 0.715 [0.706, 0.719] | 7.712 [7.572, 7.776] | 18.3 | 251.1 | ok |

### thirty · 30 km radius · 2 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.38 | — | 14.590 [13.884, 14.820] | 82.7 | 169.4 | ok |
| skarve-skv (P) | 5.63 | 0.069 [0.067, 0.072] | — | 5.9 | 153.3 | ok |
| exact-feature | 45.38 | 0.551 [0.537, 0.562] | 7.963 [7.650, 8.191] | 65.0 | 129.4 | ok |
| exact-raster | 50.17 | 0.608 [0.605, 0.611] | 8.911 [8.506, 9.008] | 81.9 | 131.8 | ok |
| gdal-feature | 43.51 | 0.527 [0.517, 0.540] | 7.705 [7.435, 8.000] | 63.3 | 136.5 | ok |
| gdal-raster | 102.62 | 1.247 [1.243, 1.253] | 18.158 [17.442, 18.509] | 177.1 | 164.6 | ok |
| exactextractr | 64.34 | 0.783 [0.745, 0.815] | 11.277 [10.425, 12.119] | 84.0 | 627.7 | ok |
| terra-latest-grid | 140.50 | 1.708 [1.604, 1.747] | 24.728 [23.429, 25.312] | 141.0 | 264.3 | ok |
| terrio | 42.53 | 0.515 [0.509, 0.527] | 7.492 [7.218, 7.723] | 64.2 | 109.4 | ok |
| cogzilla | 77.56 | 0.936 [0.923, 0.973] | 13.670 [13.138, 14.128] | 109.8 | 326.1 | ok |

### retail · 256 stores · 2 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 99.23 | — | 2.812 [2.785, 2.863] | 181.4 | 181.3 | ok |
| skarve-skv (P) | 35.28 | 0.356 [0.349, 0.359] | — | 57.1 | 156.9 | ok |
| exact-feature | 142.11 | 1.431 [1.415, 1.438] | 4.031 [3.892, 4.072] | 142.2 | 124.9 | ok |
| exact-raster | 111.68 | 1.123 [1.118, 1.135] | 3.176 [3.143, 3.203] | 143.5 | 128.5 | ok |
| gdal-feature | 115.01 | 1.158 [1.148, 1.167] | 3.256 [3.220, 3.297] | 115.2 | 123.4 | ok |
| gdal-raster | 145.37 | 1.468 [1.461, 1.471] | 4.128 [4.091, 4.182] | 216.5 | 164.6 | ok |
| exactextractr | 195.53 | 1.980 [1.848, 2.071] | 5.540 [5.302, 5.899] | 227.0 | 956.7 | ok |
| terra-latest-grid | 3,497.63 | 35.397 [34.927, 39.624] | 100.214 [98.491, 107.862] | 3,498.0 | 253.2 | ok |
| terrio | 89.71 | 0.900 [0.892, 0.923] | 2.538 [2.516, 2.577] | 164.6 | 137.0 | ok |
| cogzilla | 285.72 | 2.878 [2.843, 2.929] | 8.121 [8.063, 8.207] | 285.7 | 275.1 | ok |

### admin · 416 Rwanda reporting areas, population · 2 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 43.04 | — | 0.983 [0.976, 0.989] | 77.6 | 160.0 | ok |
| skarve-skv (P) | 43.79 | 1.017 [1.011, 1.025] | — | 79.3 | 159.9 | ok |
| exact-feature | 69.65 | 1.613 [1.605, 1.622] | 1.585 [1.580, 1.595] | 69.6 | 95.1 | ok |
| exact-raster | 54.45 | 1.266 [1.250, 1.274] | 1.249 [1.235, 1.252] | 54.5 | 97.7 | ok |
| gdal-feature | 33.67 | 0.781 [0.775, 0.784] | 0.767 [0.759, 0.771] | 33.7 | 93.6 | ok |
| gdal-raster | 33.36 | 0.772 [0.768, 0.779] | 0.760 [0.754, 0.769] | 33.4 | 96.3 | ok |
| exactextractr | 116.53 | 2.701 [2.675, 2.740] | 2.669 [2.638, 2.695] | 116.0 | 601.2 | ok |
| terra-latest-grid | 310.82 | 7.213 [7.175, 7.291] | 7.097 [7.067, 7.192] | 311.0 | 261.5 | ok |
| terrio | 90.30 | 2.096 [2.077, 2.107] | 2.062 [2.032, 2.072] | 171.1 | 89.1 | ok |
| cogzilla | 107.32 | 2.494 [2.470, 2.508] | 2.451 [2.439, 2.467] | 107.4 | 247.3 | ok |

## 512 MiB RSS limit · [rss](../data/rc/public/methods/measured/rss)

INTEL(R) XEON(R) PLATINUM 8573C · RSS limit · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52089788624](https://github.com/FlorentCf/skarve/actions/runs/52089788624) · [Measured build and worker](../data/rc/public/methods/receipt.json)

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.36 | — | 1.567 [1.534, 1.624] | 57.8 | 63.0 | 14.88 | ok |
| skarve-skv (P) | 12.47 | 0.638 [0.616, 0.652] | — | 40.7 | 53.2 | 14.88 | ok |
| skarve-preload | 19.16 | 0.993 [0.964, 1.028] | — | 57.3 | 165.3 | 127.23 | ok |
| skarve-preload-skv (P) | 12.33 | 0.639 [0.627, 0.653] | 1.000 [0.931, 1.055] | 40.8 | 155.3 | 127.29 | ok |
| exact-feature | 89.45 | 4.620 [4.435, 4.672] | 7.241 [6.791, 7.394] | 206.8 | 117.9 | 84.40 | ok |
| exact-raster | 110.00 | 5.680 [5.372, 5.712] | 8.830 [8.268, 9.092] | 271.2 | 123.9 | 84.16 | ok |
| gdal-feature | 84.32 | 4.330 [4.168, 4.466] | 6.819 [6.418, 6.922] | 221.4 | 127.8 | 80.21 | ok |
| gdal-raster | 142.89 | 7.286 [7.173, 7.444] | 11.450 [10.737, 11.914] | 330.5 | 138.9 | 80.29 | ok |
| gdal-feature-rows | 84.84 | 4.322 [4.205, 4.449] | 6.800 [6.471, 6.953] | 222.0 | 127.2 | 80.28 | ok |
| gdal-raster-rows | 142.09 | 7.334 [7.113, 7.528] | 11.507 [10.996, 11.782] | 330.3 | 138.8 | 80.18 | ok |
| terrio | 34.31 | 1.761 [1.702, 1.820] | 2.793 [2.616, 2.806] | 80.4 | 99.8 | 29.22 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |
| exactextractr | — | — | — | — | — | — | over-budget · Round 0 · Worker reached 516.816 MiB, exceeds 512 MiB RSS limit |
| terra-latest-grid | 843.50 | 43.100 [40.993, 44.823] | 67.924 [64.370, 70.488] | 843.0 | 414.6 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 261.20 | 10.65 | skarve | 38 | none | -170.95 |
| skarve-skv | 261.20 | 10.65 | terrio | 12 | 13 | 21.60 |
| skarve-preload-skv | 261.20 | 10.65 | skarve | 38 | none | -169.22 |
| skarve-preload-skv | 261.20 | 10.65 | terrio | 12 | 12 | 23.33 |
| skarve-preload-skv | 261.20 | 10.65 | skarve-preload | 39 | none | -172.10 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.27 | — | 14.634 [14.407, 14.908] | 89.6 | 67.4 | 14.75 | ok |
| skarve-skv (P) | 6.13 | 0.068 [0.067, 0.069] | — | 6.5 | 50.8 | 14.74 | ok |
| skarve-preload | 89.71 | 1.004 [0.996, 1.010] | — | 89.9 | 169.5 | 127.36 | ok |
| skarve-preload-skv (P) | 5.73 | 0.064 [0.063, 0.065] | 0.940 [0.913, 0.956] | 6.0 | 153.4 | 127.44 | ok |
| exact-feature | 34.12 | 0.381 [0.373, 0.391] | 5.594 [5.423, 5.874] | 68.7 | 128.3 | 84.34 | ok |
| exact-raster | 36.30 | 0.404 [0.389, 0.415] | 5.969 [5.764, 6.084] | 91.7 | 151.5 | 84.23 | ok |
| gdal-feature | 32.44 | 0.363 [0.359, 0.376] | 5.387 [5.227, 5.458] | 67.1 | 132.3 | 80.19 | ok |
| gdal-raster | 68.08 | 0.759 [0.750, 0.774] | 11.184 [10.793, 11.485] | 195.2 | 180.2 | 80.36 | ok |
| gdal-feature-rows | 32.87 | 0.371 [0.360, 0.375] | 5.388 [5.298, 5.624] | 67.2 | 132.9 | 80.09 | ok |
| gdal-raster-rows | 68.10 | 0.760 [0.750, 0.776] | 11.138 [10.942, 11.316] | 194.3 | 179.5 | 80.11 | ok |
| terrio | 35.25 | 0.394 [0.388, 0.411] | 5.790 [5.672, 6.183] | 49.5 | 112.1 | 29.26 | ok |
| cogzilla | 56.88 | 0.634 [0.631, 0.654] | 9.335 [9.245, 9.536] | 91.9 | 343.9 | 205.40 | ok |
| exactextractr | — | — | — | — | — | — | over-budget · Round 1 · Worker reached 516.090 MiB, exceeds 512 MiB RSS limit |
| terra-latest-grid | 138.77 | 1.549 [1.478, 1.610] | 22.745 [21.759, 23.732] | 139.0 | 268.6 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 275.21 | 8.50 | skarve | 4 | 4 | 812.77 |
| skarve-skv | 275.21 | 8.50 | gdal-feature | 11 | 11 | 74.39 |
| skarve-preload-skv | 275.21 | 8.50 | skarve | 4 | 4 | 817.46 |
| skarve-preload-skv | 275.21 | 8.50 | gdal-feature | 11 | 11 | 79.08 |
| skarve-preload-skv | 275.21 | 8.50 | skarve-preload | 4 | 4 | 812.17 |

### stack · 20-band 4096² synthetic locality stress · 4 CPUs

Synthetic 20-band stress · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 102.96 | — | 1.120 [1.085, 1.160] | 392.2 | 68.2 | 14.76 | ok |
| skarve-skv (P) | 92.48 | 0.893 [0.862, 0.922] | — | 337.0 | 59.2 | 14.88 | ok |
| skarve-preload | 102.89 | 0.997 [0.986, 1.023] | — | 390.9 | 170.3 | 127.14 | ok |
| skarve-preload-skv (P) | 87.93 | 0.849 [0.824, 0.896] | 0.951 [0.917, 0.989] | 322.4 | 161.3 | 127.32 | ok |
| exact-feature | 425.58 | 4.112 [4.081, 4.176] | 4.585 [4.431, 4.714] | 847.5 | 188.6 | 84.36 | ok |
| exact-raster | — | — | — | — | — | — | over-budget · Round 0 · Worker reached 514.934 MiB, exceeds 512 MiB RSS limit |
| gdal-feature | 278.75 | 2.695 [2.644, 2.743] | 3.020 [2.900, 3.111] | 722.0 | 167.3 | 80.14 | ok |
| gdal-raster | 1,461.01 | 14.190 [14.047, 14.233] | 15.826 [15.214, 16.169] | 4,088.6 | 278.3 | 80.31 | ok |
| gdal-feature-rows | 277.93 | 2.690 [2.648, 2.737] | 3.010 [2.897, 3.174] | 724.1 | 166.2 | 80.06 | ok |
| gdal-raster-rows | 1,460.72 | 14.162 [14.059, 14.248] | 15.926 [15.185, 16.222] | 4,073.5 | 278.4 | 80.32 | ok |
| terrio | 191.23 | 1.860 [1.823, 1.932] | 2.072 [2.003, 2.202] | 593.0 | 176.0 | 29.34 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 720 source blocks, exceeding limit (512) |
| exactextractr | — | — | — | — | — | — | over-budget · Round 0 · Worker reached 519.805 MiB, exceeds 512 MiB RSS limit |
| terra-latest-grid | 94,763.52 | 917.474 [895.304, 925.465] | 1,029.678 [989.900, 1,049.158] | 184,206.0 | 467.5 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 11,788.18 | 554.34 | skarve | 1126 | none | -11,640.99 |
| skarve-skv | 11,788.18 | 554.34 | terrio | 120 | none | -10,461.45 |
| skarve-preload-skv | 11,788.18 | 554.34 | skarve | 785 | none | -11,585.47 |
| skarve-preload-skv | 11,788.18 | 554.34 | terrio | 115 | none | -10,405.93 |
| skarve-preload-skv | 11,788.18 | 554.34 | skarve-preload | 788 | none | -11,587.97 |

## Single-polygon and summary APIs · [carve](../data/rc/public/geometry/measured/carve)

Intel(R) Xeon(R) 6975P-C · Prepared zones · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52090216991](https://github.com/FlorentCf/skarve/actions/runs/52090216991) · [Measured build and worker](../data/rc/public/geometry/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.11 | — | 8.814 [8.586, 9.630] | 21.1 | 237.6 | 211.17 | ok |
| skarve-skv (P) | 2.39 | 0.113 [0.104, 0.116] | — | 2.4 | 225.8 | 211.14 | ok |
| skarve-rsi (P) | 20.35 | 0.953 [0.927, 0.974] | — | 20.3 | 29.4 | 14.92 | ok |
| exact-feature | 11.06 | 0.522 [0.512, 0.529] | 4.578 [4.492, 4.929] | 11.0 | 99.3 | 92.38 | ok |
| exact-raster | 53.08 | 2.511 [2.469, 2.543] | 22.211 [20.736, 22.805] | 53.0 | 136.4 | 92.54 | ok |
| gdal-feature | 11.09 | 0.522 [0.516, 0.532] | 4.630 [4.505, 4.743] | 11.0 | 97.3 | 88.89 | ok |
| gdal-raster | 76.32 | 3.641 [3.531, 3.670] | 31.934 [29.724, 33.073] | 76.3 | 186.2 | 88.96 | ok |
| terrio | 9.31 | 0.437 [0.434, 0.446] | 3.837 [3.700, 4.298] | 9.3 | 80.4 | 48.45 | ok |
| cogzilla | 11.53 | 0.544 [0.527, 0.553] | 4.791 [4.642, 4.978] | 11.5 | 251.3 | 214.69 | ok |
| skarve-carve | 19.83 | 0.933 [0.923, 0.954] | — | 19.8 | 29.6 | 14.90 | ok |
| skarve-carve-skv (P) | 1.26 | 0.060 [0.059, 0.061] | — | 1.3 | 23.7 | 14.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 18 | none | -81.93 |
| skarve-skv | 328.93 | 8.50 | terrio | 48 | none | -235.76 |
| skarve-skv | 328.93 | 8.50 | skarve-carve | 19 | none | -100.45 |
| skarve-carve-skv | 328.93 | 8.50 | skarve | 17 | none | -67.73 |
| skarve-carve-skv | 328.93 | 8.50 | terrio | 41 | none | -221.57 |
| skarve-carve-skv | 328.93 | 8.50 | skarve-carve | 18 | none | -86.25 |
| skarve-rsi | 244.65 | 1.60 | skarve | 323 | none | -231.26 |
| skarve-rsi | 244.65 | 1.60 | terrio | no finite | none | -385.10 |
| skarve-rsi | 244.65 | 1.60 | skarve-carve | no finite | none | -249.78 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.45 | — | 8.380 [8.169, 8.669] | 21.7 | 231.2 | 211.07 | ok |
| skarve-skv (P) | 2.57 | 0.119 [0.115, 0.122] | — | 2.8 | 225.5 | 211.47 | ok |
| skarve-rsi (P) | 20.40 | 0.949 [0.937, 0.957] | — | 20.4 | 29.3 | 14.84 | ok |
| exact-feature | 11.03 | 0.512 [0.506, 0.519] | 4.273 [4.060, 4.436] | 11.0 | 99.7 | 92.72 | ok |
| exact-raster | 18.60 | 0.863 [0.833, 0.902] | 7.105 [6.803, 7.561] | 60.5 | 147.4 | 92.64 | ok |
| gdal-feature | 11.07 | 0.515 [0.511, 0.519] | 4.315 [4.077, 4.460] | 11.1 | 97.3 | 88.85 | ok |
| gdal-raster | 49.61 | 2.322 [2.255, 2.366] | 19.375 [18.648, 20.045] | 144.8 | 184.6 | 88.73 | ok |
| terrio | 9.42 | 0.440 [0.434, 0.471] | 3.664 [3.595, 3.970] | 9.4 | 80.1 | 52.27 | ok |
| cogzilla | 11.57 | 0.538 [0.533, 0.543] | 4.465 [4.328, 4.687] | 11.8 | 250.4 | 214.86 | ok |
| skarve-carve | 20.02 | 0.932 [0.915, 0.947] | — | 20.0 | 33.2 | 14.88 | ok |
| skarve-carve-skv (P) | 1.28 | 0.060 [0.058, 0.061] | — | 1.3 | 23.6 | 14.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 11 | 10 | 57.49 |
| skarve-skv | 189.75 | 8.50 | terrio | 28 | none | -97.08 |
| skarve-skv | 189.75 | 8.50 | skarve-carve | 11 | 11 | 39.27 |
| skarve-carve-skv | 189.75 | 8.50 | skarve | 10 | 10 | 74.41 |
| skarve-carve-skv | 189.75 | 8.50 | terrio | 24 | none | -80.16 |
| skarve-carve-skv | 189.75 | 8.50 | skarve-carve | 11 | 10 | 56.19 |
| skarve-rsi | 245.20 | 1.60 | skarve | 233 | none | -230.38 |
| skarve-rsi | 245.20 | 1.60 | terrio | no finite | none | -384.95 |
| skarve-rsi | 245.20 | 1.60 | skarve-carve | no finite | none | -248.60 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.35 | — | 13.686 [13.214, 13.807] | 67.3 | 242.0 | 211.06 | ok |
| skarve-skv (P) | 4.93 | 0.073 [0.072, 0.076] | — | 4.9 | 226.3 | 211.20 | ok |
| skarve-rsi (P) | 64.48 | 0.961 [0.951, 0.971] | — | 64.4 | 38.1 | 14.93 | ok |
| exact-feature | 39.80 | 0.592 [0.584, 0.597] | 8.056 [7.808, 8.185] | 39.7 | 115.5 | 92.65 | ok |
| exact-raster | 48.90 | 0.725 [0.719, 0.734] | 9.925 [9.614, 10.201] | 48.8 | 139.0 | 92.51 | ok |
| gdal-feature | 45.47 | 0.678 [0.593, 0.697] | 9.171 [8.003, 9.638] | 45.5 | 113.8 | 88.64 | ok |
| gdal-raster | 83.84 | 1.243 [1.226, 1.254] | 16.879 [16.571, 17.407] | 83.8 | 171.6 | 88.98 | ok |
| terrio | 33.47 | 0.497 [0.481, 0.502] | 6.876 [6.351, 6.932] | 33.4 | 99.4 | 48.37 | ok |
| cogzilla | 54.62 | 0.814 [0.784, 0.834] | 10.981 [10.473, 11.432] | 54.6 | 305.8 | 214.79 | ok |
| skarve-carve | 64.52 | 0.959 [0.946, 0.970] | — | 64.5 | 37.7 | 14.86 | ok |
| skarve-carve-skv (P) | 3.38 | 0.050 [0.049, 0.051] | — | 3.4 | 23.8 | 14.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 6 | 6 | 481.40 |
| skarve-skv | 328.93 | 8.50 | terrio | 12 | 12 | 39.75 |
| skarve-skv | 328.93 | 8.50 | skarve-carve | 6 | 6 | 445.32 |
| skarve-carve-skv | 328.93 | 8.50 | skarve | 6 | 6 | 501.69 |
| skarve-carve-skv | 328.93 | 8.50 | terrio | 11 | 11 | 60.04 |
| skarve-carve-skv | 328.93 | 8.50 | skarve-carve | 6 | 6 | 465.61 |
| skarve-rsi | 244.65 | 1.60 | skarve | 85 | none | -215.60 |
| skarve-rsi | 244.65 | 1.60 | terrio | no finite | none | -657.25 |
| skarve-rsi | 244.65 | 1.60 | skarve-carve | 5923 | none | -251.68 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 69.10 | — | 13.446 [13.046, 13.715] | 69.3 | 242.3 | 211.29 | ok |
| skarve-skv (P) | 5.14 | 0.074 [0.073, 0.077] | — | 5.4 | 226.0 | 211.38 | ok |
| skarve-rsi (P) | 63.96 | 0.932 [0.920, 0.968] | — | 64.0 | 38.0 | 14.80 | ok |
| exact-feature | 25.12 | 0.365 [0.361, 0.370] | 4.931 [4.761, 5.062] | 50.5 | 136.3 | 92.52 | ok |
| exact-raster | 25.88 | 0.374 [0.363, 0.384] | 5.010 [4.918, 5.164] | 67.3 | 146.3 | 92.71 | ok |
| gdal-feature | 24.42 | 0.358 [0.350, 0.362] | 4.806 [4.684, 4.950] | 50.2 | 128.3 | 88.78 | ok |
| gdal-raster | 56.25 | 0.813 [0.808, 0.824] | 11.030 [10.547, 11.287] | 152.4 | 189.7 | 89.00 | ok |
| terrio | 25.19 | 0.366 [0.360, 0.449] | 5.031 [4.709, 6.060] | 34.4 | 110.9 | 52.12 | ok |
| cogzilla | 41.73 | 0.605 [0.597, 0.618] | 8.241 [7.884, 8.310] | 67.8 | 342.7 | 214.75 | ok |
| skarve-carve | 29.87 | 0.434 [0.430, 0.438] | — | 78.3 | 44.1 | 14.87 | ok |
| skarve-carve-skv (P) | 2.14 | 0.031 [0.030, 0.032] | — | 4.4 | 26.2 | 14.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 3 | 3 | 639.91 |
| skarve-skv | 189.75 | 8.50 | gdal-feature | 10 | 10 | 62.91 |
| skarve-skv | 189.75 | 8.50 | skarve-carve | 8 | 8 | 133.06 |
| skarve-carve-skv | 189.75 | 8.50 | skarve | 3 | 3 | 678.89 |
| skarve-carve-skv | 189.75 | 8.50 | gdal-feature | 9 | 9 | 101.88 |
| skarve-carve-skv | 189.75 | 8.50 | skarve-carve | 7 | 7 | 172.04 |
| skarve-rsi | 245.20 | 1.60 | skarve | 48 | none | -190.97 |
| skarve-rsi | 245.20 | 1.60 | gdal-feature | no finite | none | -767.98 |
| skarve-rsi | 245.20 | 1.60 | skarve-carve | no finite | none | -697.82 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.66 | — | 5.986 [5.919, 6.059] | 71.6 | 246.3 | 213.54 | ok |
| skarve-skv (P) | 12.00 | 0.167 [0.165, 0.169] | — | 11.9 | 229.3 | 213.51 | ok |
| skarve-rsi (P) | 87.94 | 1.226 [1.213, 1.243] | — | 87.8 | 39.5 | 17.03 | ok |
| exact-feature | 46.83 | 0.653 [0.649, 0.661] | 3.908 [3.885, 3.970] | 46.8 | 109.1 | 92.91 | ok |
| exact-raster | 56.62 | 0.802 [0.769, 0.924] | 4.815 [4.656, 5.417] | 56.5 | 137.5 | 92.63 | ok |
| gdal-feature | 46.10 | 0.646 [0.637, 0.657] | 3.870 [3.822, 3.933] | 46.0 | 110.0 | 89.10 | ok |
| gdal-raster | 88.83 | 1.240 [1.200, 1.261] | 7.405 [7.159, 7.666] | 88.7 | 186.4 | 89.03 | ok |
| terrio | 53.56 | 0.747 [0.739, 0.755] | 4.471 [4.426, 4.536] | 53.6 | 100.3 | 48.93 | ok |
| cogzilla | 69.64 | 0.977 [0.959, 0.983] | 5.834 [5.754, 5.926] | 69.6 | 262.6 | 214.98 | ok |
| skarve-carve | 77.62 | 1.087 [1.067, 1.090] | — | 77.5 | 43.3 | 17.02 | ok |
| skarve-carve-skv (P) | 25.23 | 0.352 [0.348, 0.356] | — | 25.2 | 26.1 | 17.03 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 6 | 6 | 446.14 |
| skarve-skv | 328.93 | 8.50 | gdal-feature | 10 | 10 | 116.73 |
| skarve-skv | 328.93 | 8.50 | skarve-carve | 6 | 6 | 522.36 |
| skarve-carve-skv | 328.93 | 8.50 | skarve | 8 | 8 | 274.24 |
| skarve-carve-skv | 328.93 | 8.50 | gdal-feature | 16 | none | -55.17 |
| skarve-carve-skv | 328.93 | 8.50 | skarve-carve | 7 | 7 | 350.46 |
| skarve-rsi | 244.65 | 1.60 | skarve | no finite | none | -457.65 |
| skarve-rsi | 244.65 | 1.60 | gdal-feature | no finite | none | -787.06 |
| skarve-rsi | 244.65 | 1.60 | skarve-carve | no finite | none | -381.43 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.74 | — | 6.232 [6.142, 6.314] | 73.9 | 246.1 | 213.55 | ok |
| skarve-skv (P) | 11.80 | 0.160 [0.158, 0.163] | — | 12.9 | 230.9 | 213.31 | ok |
| skarve-rsi (P) | 88.54 | 1.198 [1.186, 1.214] | — | 88.5 | 39.5 | 17.03 | ok |
| exact-feature | 47.59 | 0.646 [0.641, 0.656] | 4.030 [4.004, 4.072] | 47.5 | 118.8 | 92.84 | ok |
| exact-raster | 31.86 | 0.434 [0.422, 0.450] | 2.731 [2.663, 2.747] | 73.9 | 145.0 | 92.82 | ok |
| gdal-feature | 47.08 | 0.639 [0.635, 0.651] | 4.003 [3.963, 4.042] | 46.9 | 125.7 | 89.17 | ok |
| gdal-raster | 59.12 | 0.805 [0.793, 0.815] | 5.052 [4.951, 5.087] | 151.0 | 184.9 | 89.18 | ok |
| terrio | 40.03 | 0.543 [0.535, 0.575] | 3.413 [3.348, 3.437] | 62.2 | 118.5 | 53.76 | ok |
| cogzilla | 70.50 | 0.958 [0.950, 0.969] | 5.993 [5.892, 6.043] | 70.8 | 260.5 | 214.96 | ok |
| skarve-carve | 75.35 | 1.026 [1.018, 1.044] | — | 75.2 | 49.4 | 16.95 | ok |
| skarve-carve-skv (P) | 25.12 | 0.341 [0.339, 0.343] | — | 25.1 | 26.0 | 16.98 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 4 | 4 | 613.43 |
| skarve-skv | 189.75 | 8.50 | exact-raster | 10 | 10 | 73.11 |
| skarve-skv | 189.75 | 8.50 | skarve-carve | 3 | 3 | 642.48 |
| skarve-carve-skv | 189.75 | 8.50 | skarve | 4 | 4 | 440.64 |
| skarve-carve-skv | 189.75 | 8.50 | exact-raster | 29 | none | -99.67 |
| skarve-carve-skv | 189.75 | 8.50 | skarve-carve | 4 | 4 | 469.69 |
| skarve-rsi | 245.20 | 1.60 | skarve | no finite | none | -435.45 |
| skarve-rsi | 245.20 | 1.60 | exact-raster | no finite | none | -975.77 |
| skarve-rsi | 245.20 | 1.60 | skarve-carve | no finite | none | -406.40 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 92.86 | — | 2.708 [2.681, 2.733] | 92.8 | 252.6 | 214.71 | ok |
| skarve-skv (P) | 34.27 | 0.369 [0.366, 0.373] | — | 34.2 | 230.8 | 214.49 | ok |
| skarve-rsi (P) | 237.69 | 2.554 [2.537, 2.587] | — | 237.5 | 49.2 | 23.36 | ok |
| exact-feature | 108.78 | 1.171 [1.160, 1.179] | 3.175 [3.155, 3.186] | 108.8 | 123.2 | 94.24 | ok |
| exact-raster | 105.23 | 1.132 [1.124, 1.143] | 3.079 [3.052, 3.086] | 105.2 | 139.2 | 94.18 | ok |
| gdal-feature | 94.31 | 1.014 [1.004, 1.026] | 2.756 [2.712, 2.775] | 94.2 | 120.3 | 90.55 | ok |
| gdal-raster | 118.67 | 1.273 [1.253, 1.287] | 3.461 [3.398, 3.500] | 118.6 | 187.7 | 90.59 | ok |
| terrio | 70.85 | 0.761 [0.748, 0.776] | 2.068 [2.017, 2.099] | 70.8 | 133.1 | 51.58 | ok |
| cogzilla | 185.21 | 1.998 [1.981, 2.010] | 5.405 [5.401, 5.413] | 185.1 | 268.0 | 216.10 | ok |
| skarve-carve | 173.82 | 1.874 [1.864, 1.886] | — | 173.8 | 49.4 | 23.23 | ok |
| skarve-carve-skv (P) | 206.31 | 2.224 [2.202, 2.244] | — | 206.2 | 29.4 | 23.32 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 6 | 6 | 432.10 |
| skarve-skv | 328.93 | 8.50 | terrio | 9 | 9 | 144.53 |
| skarve-skv | 328.93 | 8.50 | skarve-carve | 3 | 3 | 1,487.16 |
| skarve-carve-skv | 328.93 | 8.50 | skarve | no finite | none | -1,804.81 |
| skarve-carve-skv | 328.93 | 8.50 | terrio | no finite | none | -2,092.38 |
| skarve-carve-skv | 328.93 | 8.50 | skarve-carve | no finite | none | -749.76 |
| skarve-rsi | 244.65 | 1.60 | skarve | no finite | none | -2,125.86 |
| skarve-rsi | 244.65 | 1.60 | terrio | no finite | none | -2,413.44 |
| skarve-rsi | 244.65 | 1.60 | skarve-carve | no finite | none | -1,070.81 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 59.53 | — | 2.260 [2.203, 2.411] | 166.4 | 276.3 | 214.88 | ok |
| skarve-skv (P) | 26.34 | 0.442 [0.415, 0.454] | — | 40.7 | 237.5 | 214.77 | ok |
| skarve-rsi (P) | 238.04 | 4.012 [3.813, 4.082] | — | 238.0 | 49.0 | 23.25 | ok |
| exact-feature | 100.76 | 1.699 [1.611, 1.729] | 3.819 [3.770, 3.919] | 100.8 | 131.1 | 94.07 | ok |
| exact-raster | 72.27 | 1.212 [1.153, 1.243] | 2.755 [2.726, 2.820] | 114.3 | 146.3 | 94.16 | ok |
| gdal-feature | 88.38 | 1.494 [1.405, 1.515] | 3.367 [3.312, 3.446] | 87.0 | 136.2 | 90.48 | ok |
| gdal-raster | 91.34 | 1.542 [1.463, 1.561] | 3.459 [3.410, 3.539] | 186.7 | 186.3 | 90.38 | ok |
| terrio | 39.63 | 0.673 [0.603, 0.688] | 1.495 [1.346, 1.569] | 94.6 | 131.7 | 59.33 | ok |
| cogzilla | 185.32 | 3.118 [2.965, 3.176] | 7.055 [6.916, 7.157] | 185.6 | 266.9 | 216.31 | ok |
| skarve-carve | 174.87 | 2.937 [2.759, 3.003] | — | 174.1 | 66.0 | 23.24 | ok |
| skarve-carve-skv (P) | 204.26 | 3.440 [3.279, 3.495] | — | 212.1 | 32.8 | 23.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 6 | 6 | 249.84 |
| skarve-skv | 189.75 | 8.50 | terrio | 15 | none | -25.54 |
| skarve-skv | 189.75 | 8.50 | skarve-carve | 2 | 2 | 1,734.29 |
| skarve-carve-skv | 189.75 | 8.50 | skarve | no finite | none | -2,062.42 |
| skarve-carve-skv | 189.75 | 8.50 | terrio | no finite | none | -2,337.80 |
| skarve-carve-skv | 189.75 | 8.50 | skarve-carve | no finite | none | -577.97 |
| skarve-rsi | 245.20 | 1.60 | skarve | no finite | none | -2,560.98 |
| skarve-rsi | 245.20 | 1.60 | terrio | no finite | none | -2,836.36 |
| skarve-rsi | 245.20 | 1.60 | skarve-carve | no finite | none | -1,076.53 |

## Persistent summary APIs · [carve-interactive](../data/rc/public/geometry/measured/carve-interactive)

Intel(R) Xeon(R) 6975P-C · Persistent session · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52090216991](https://github.com/FlorentCf/skarve/actions/runs/52090216991) · [Measured build and worker](../data/rc/public/geometry/receipt.json)

### visit · 25 different stores · 1 CPU

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.08 | — | 4.050 [4.008, 4.081] | 84.0 | 45.7 | 19.43 | 0.29 | 21.48 | 15.48 | ok |
| skarve-skv (P) | 20.77 | 0.247 [0.245, 0.250] | — | 20.7 | 24.4 | 0.81 | 0.72 | 1.36 | 15.61 | ok |
| skarve-rsi (P) | 90.22 | 1.073 [1.059, 1.080] | — | 90.2 | 49.2 | 19.68 | 0.53 | 21.65 | 15.53 | ok |
| exact-feature | 58.07 | 0.690 [0.667, 0.702] | 2.799 [2.713, 2.839] | 58.0 | 122.5 | 11.08 | 0.55 | 11.30 | 85.05 | ok |
| exact-raster | 86.79 | 1.035 [1.024, 1.048] | 4.179 [4.113, 4.296] | 86.8 | 143.7 | 41.72 | 1.81 | 2.53 | 85.11 | ok |
| gdal-feature | 62.13 | 0.738 [0.731, 0.748] | 3.004 [2.939, 3.045] | 62.1 | 118.6 | 12.04 | 0.49 | 13.33 | 84.75 | ok |
| gdal-raster | 552.12 | 6.539 [6.307, 6.723] | 26.293 [25.365, 27.220] | 552.0 | 171.8 | 71.15 | 19.93 | 21.58 | 84.81 | ok |
| terrio | 39.34 | 0.465 [0.461, 0.470] | 1.894 [1.874, 1.905] | 39.2 | 87.1 | 0.70 | 0.17 | 0.27 | 45.08 | ok |
| cogzilla | 52.72 | 0.627 [0.621, 0.636] | 2.543 [2.515, 2.570] | 52.7 | 265.8 | 10.91 | 0.63 | 10.47 | 214.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 6 | 6 | 494.40 |
| skarve-skv | 328.93 | 8.50 | terrio | 18 | none | -89.52 |
| skarve-rsi | 244.65 | 1.60 | skarve | no finite | none | -323.03 |
| skarve-rsi | 244.65 | 1.60 | terrio | no finite | none | -906.96 |

### visit · 25 different stores · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.41 | — | 4.061 [3.974, 4.105] | 84.0 | 57.8 | 19.52 | 0.30 | 20.84 | 15.61 | ok |
| skarve-skv (P) | 20.77 | 0.246 [0.244, 0.252] | — | 20.8 | 24.3 | 0.81 | 0.72 | 1.36 | 15.50 | ok |
| skarve-rsi (P) | 91.15 | 1.084 [1.067, 1.094] | — | 91.1 | 45.4 | 19.55 | 0.53 | 21.78 | 15.61 | ok |
| exact-feature | 57.87 | 0.689 [0.675, 0.708] | 2.778 [2.737, 2.846] | 57.9 | 125.9 | 10.94 | 0.56 | 11.98 | 85.33 | ok |
| exact-raster | 425.19 | 5.053 [5.011, 5.138] | 20.554 [20.384, 20.599] | 1,415.3 | 140.1 | 18.33 | 16.96 | 18.25 | 85.36 | ok |
| gdal-feature | 59.86 | 0.709 [0.696, 0.722] | 2.858 [2.803, 2.924] | 59.3 | 122.0 | 11.69 | 0.49 | 12.49 | 84.53 | ok |
| gdal-raster | 1,131.23 | 13.399 [13.306, 13.659] | 54.572 [54.393, 54.707] | 3,364.1 | 177.1 | 45.50 | 45.17 | 46.51 | 84.49 | ok |
| terrio | 22.60 | 0.270 [0.259, 0.289] | 1.086 [1.041, 1.176] | 63.6 | 123.8 | 0.76 | 0.21 | 0.28 | 45.12 | ok |
| cogzilla | 53.09 | 0.630 [0.627, 0.637] | 2.556 [2.541, 2.573] | 53.3 | 264.7 | 10.83 | 0.63 | 10.52 | 215.00 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 3 | 3 | 635.19 |
| skarve-skv | 189.75 | 8.50 | terrio | 104 | none | -160.90 |
| skarve-rsi | 245.20 | 1.60 | skarve | no finite | none | -334.19 |
| skarve-rsi | 245.20 | 1.60 | terrio | no finite | none | -1,130.29 |

### return · 25 visits to one store · 1 CPU

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.54 | — | 1.657 [1.647, 1.671] | 26.5 | 30.2 | 19.57 | 0.27 | 0.39 | 15.49 | ok |
| skarve-skv (P) | 16.01 | 0.604 [0.599, 0.607] | — | 16.0 | 24.2 | 0.80 | 0.61 | 0.68 | 15.61 | ok |
| skarve-rsi (P) | 33.16 | 1.251 [1.244, 1.262] | — | 33.1 | 33.7 | 19.74 | 0.53 | 0.63 | 15.50 | ok |
| exact-feature | 23.71 | 0.893 [0.888, 0.902] | 1.479 [1.469, 1.519] | 23.6 | 95.7 | 10.97 | 0.50 | 0.85 | 85.17 | ok |
| exact-raster | 86.48 | 3.269 [3.240, 3.344] | 5.413 [5.379, 5.553] | 86.5 | 151.6 | 41.51 | 1.81 | 2.52 | 85.23 | ok |
| gdal-feature | 22.30 | 0.844 [0.830, 0.853] | 1.393 [1.369, 1.442] | 22.2 | 98.7 | 11.15 | 0.44 | 0.70 | 84.58 | ok |
| gdal-raster | 282.06 | 10.629 [9.479, 10.924] | 17.620 [15.728, 17.977] | 282.1 | 175.5 | 60.37 | 8.46 | 12.70 | 84.74 | ok |
| terrio | 39.26 | 1.483 [1.470, 1.490] | 2.453 [2.435, 2.471] | 39.2 | 87.0 | 0.65 | 0.17 | 0.26 | 44.99 | ok |
| cogzilla | 24.43 | 0.919 [0.899, 0.927] | 1.525 [1.497, 1.530] | 24.4 | 251.8 | 11.63 | 0.50 | 0.68 | 214.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 32 | none | -191.42 |
| skarve-skv | 328.93 | 8.50 | gdal-feature | 53 | none | -244.61 |
| skarve-rsi | 244.65 | 1.60 | skarve | no finite | none | -332.03 |
| skarve-rsi | 244.65 | 1.60 | gdal-feature | no finite | none | -385.22 |

### return · 25 visits to one store · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.34 | — | 1.648 [1.634, 1.661] | 26.3 | 30.3 | 19.37 | 0.27 | 0.39 | 15.60 | ok |
| skarve-skv (P) | 16.04 | 0.607 [0.602, 0.612] | — | 16.0 | 24.3 | 0.81 | 0.61 | 0.66 | 15.61 | ok |
| skarve-rsi (P) | 33.07 | 1.252 [1.244, 1.262] | — | 33.1 | 30.0 | 19.56 | 0.53 | 0.62 | 15.60 | ok |
| exact-feature | 23.64 | 0.899 [0.892, 0.903] | 1.476 [1.464, 1.490] | 23.6 | 95.7 | 10.91 | 0.50 | 0.84 | 85.24 | ok |
| exact-raster | 424.32 | 16.134 [15.936, 16.309] | 26.428 [26.341, 26.802] | 1,412.9 | 139.8 | 18.27 | 16.90 | 17.59 | 85.12 | ok |
| gdal-feature | 21.94 | 0.837 [0.825, 0.852] | 1.375 [1.356, 1.404] | 21.9 | 98.8 | 11.02 | 0.43 | 0.69 | 84.64 | ok |
| gdal-raster | 1,119.01 | 42.497 [41.849, 42.753] | 69.728 [69.138, 70.308] | 3,332.8 | 181.9 | 46.30 | 44.69 | 45.75 | 84.95 | ok |
| terrio | 22.43 | 0.851 [0.820, 0.882] | 1.403 [1.348, 1.441] | 62.0 | 124.6 | 0.78 | 0.20 | 0.27 | 44.92 | ok |
| cogzilla | 24.19 | 0.916 [0.908, 0.926] | 1.512 [1.491, 1.525] | 24.4 | 251.4 | 11.04 | 0.50 | 0.67 | 214.76 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 19 | none | -54.24 |
| skarve-skv | 189.75 | 8.50 | gdal-feature | 33 | none | -109.44 |
| skarve-rsi | 245.20 | 1.60 | skarve | no finite | none | -332.61 |
| skarve-rsi | 245.20 | 1.60 | gdal-feature | no finite | none | -387.80 |

## Local Sabre service · [service](../data/rc/public/methods/measured/service)

INTEL(R) XEON(R) PLATINUM 8573C · Resident raster · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52089788624](https://github.com/FlorentCf/skarve/actions/runs/52089788624) · [Measured build and worker](../data/rc/public/methods/receipt.json)

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Service calls | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 7.99 | — | 0.558 [0.551, 0.561] | 8.2 | 242.3 | — | 219.89 | — | ok |
| skarve-skv (P) | 14.35 | 1.791 [1.783, 1.815] | — | 15.8 | 230.3 | — | 218.86 | — | ok |
| exact-feature | 19.53 | 2.442 [2.404, 2.461] | 1.356 [1.346, 1.363] | 19.5 | 111.7 | — | 92.75 | — | ok |
| exact-raster | 41.47 | 5.185 [5.107, 5.374] | 2.879 [2.856, 2.958] | 96.5 | 148.0 | — | 92.99 | — | ok |
| gdal-feature | 18.78 | 2.356 [2.306, 2.371] | 1.310 [1.299, 1.315] | 18.8 | 110.0 | — | 89.23 | — | ok |
| gdal-raster | 72.49 | 9.139 [8.880, 9.465] | 5.075 [4.938, 5.265] | 191.9 | 181.8 | — | 88.88 | — | ok |
| terrio | 24.47 | 3.006 [2.976, 3.129] | 1.705 [1.661, 1.740] | 42.5 | 104.4 | — | 93.02 | — | ok |
| cogzilla | 49.41 | 6.202 [6.105, 6.260] | 3.443 [3.423, 3.465] | 49.4 | 260.8 | — | 222.10 | — | ok |
| sabre | 432.20 | 54.118 [53.320, 54.754] | 30.127 [30.010, 30.259] | 434.7 | 49.0 | 12.00 | 48.77 | 22.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 275.21 | 8.50 | skarve | no finite | none | -357.86 |
| skarve-skv | 275.21 | 8.50 | gdal-feature | 63 | none | -218.09 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Service calls | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.37 | — | 0.956 [0.878, 1.104] | 63.2 | 236.5 | — | 225.02 | — | ok |
| skarve-skv (P) | 34.72 | 1.046 [0.906, 1.139] | — | 67.1 | 237.1 | — | 224.16 | — | ok |
| exact-feature | 57.90 | 1.726 [1.527, 1.744] | 1.669 [1.515, 1.683] | 57.9 | 98.9 | — | 98.15 | — | ok |
| exact-raster | 48.64 | 1.451 [1.290, 1.474] | 1.408 [1.291, 1.423] | 48.6 | 99.8 | — | 98.32 | — | ok |
| gdal-feature | 31.18 | 0.937 [0.822, 0.947] | 0.900 [0.827, 0.908] | 31.2 | 95.4 | — | 94.80 | — | ok |
| gdal-raster | 31.93 | 0.955 [0.843, 0.963] | 0.920 [0.846, 0.930] | 31.9 | 96.5 | — | 94.62 | — | ok |
| terrio | 44.98 | 1.342 [1.192, 1.364] | 1.295 [1.198, 1.328] | 163.6 | 91.4 | — | 69.40 | — | ok |
| cogzilla | 96.69 | 2.892 [2.563, 2.906] | 2.778 [2.546, 2.833] | 96.7 | 246.5 | — | 225.82 | — | ok |
| sabre | 744.06 | 22.191 [19.984, 22.585] | 21.483 [19.239, 21.770] | 757.4 | 74.3 | 416.00 | 74.29 | 7.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.96 | 0.12 | skarve | no finite | none | -25.34 |
| skarve-skv | 7.96 | 0.12 | gdal-feature | no finite | none | -66.03 |

## Build plus measured file sessions · [sessions](../data/rc/measured/sessions)

INTEL(R) XEON(R) PLATINUM 8573C · Session total including construction · [driver](https://github.com/FlorentCf/skarve/commit/deb3c4d679e2245ba1c4ee65761f34a4c2206892)

**Whole-session clock.** The median includes a new build on each prepared path. The verification column is a separate measurement after the last call. All readers start with the original TIFF. Through 1st includes construction when applicable. Visit cycles the same 25 stores three times, one per call. [Every prefix](../data/export/sessions.csv) is priced separately.

### three · 64 calls · Djibouti population within 3 km · 1 CPU

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2,282.14 | — | 2.921 [2.625, 3.667] | 2,070.3 | 62.2 | — | 49.76 | — | ok |
| skarve-skv (P) | 702.48 | 0.342 [0.273, 0.381] | — | 641.8 | 81.0 | 576.42 | 579.65 | 52.73 | ok |
| exact-feature | 1,285.09 | 0.578 [0.531, 0.607] | 1.689 [1.447, 2.126] | 1,251.0 | 91.1 | — | 32.43 | — | ok |
| exact-raster | 5,237.72 | 2.577 [2.273, 2.635] | 7.687 [6.453, 8.339] | 5,112.2 | 130.7 | — | 148.89 | — | ok |
| gdal-feature | 1,209.91 | 0.579 [0.492, 0.614] | 1.774 [1.519, 1.834] | 1,170.1 | 89.4 | — | 30.34 | — | ok |
| gdal-raster | 7,412.02 | 3.686 [2.764, 3.846] | 10.769 [8.580, 11.629] | 7,279.1 | 165.0 | — | 322.73 | — | ok |
| gdal-feature-rows | 1,248.52 | 0.556 [0.457, 0.648] | 1.653 [1.434, 1.903] | 1,200.2 | 88.7 | — | 34.06 | — | ok |
| terrio | 898.12 | 0.441 [0.312, 0.469] | 1.305 [1.014, 1.398] | 886.9 | 75.5 | — | 28.98 | — | ok |
| cogzilla | 1,263.32 | 0.601 [0.495, 0.641] | 1.731 [1.478, 1.917] | 1,199.2 | 195.9 | — | 39.49 | — | ok |
| geos-grid | 1,354.82 | 0.548 [0.492, 0.596] | 1.717 [1.272, 1.929] | 1,284.3 | 72.0 | — | 30.11 | — | ok |
| prefix-direct | 1,314.16 | 0.614 [0.563, 0.662] | 1.836 [1.569, 2.249] | 1,313.4 | 214.8 | — | 42.52 | — | ok |
| prefix-map (P) | 545.24 | 0.251 [0.205, 0.283] | 0.779 [0.535, 0.911] | 545.6 | 378.2 | 287.33 | 302.14 | 179.78 | ok |

### three · 64 calls · Djibouti population within 3 km · 4 CPUs

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2,611.21 | — | 3.560 [3.170, 3.791] | 2,408.6 | 57.1 | — | 54.09 | — | ok |
| skarve-skv (P) | 658.21 | 0.281 [0.264, 0.315] | — | 821.8 | 93.5 | 428.04 | 433.37 | 26.20 | ok |
| exact-feature | 1,508.49 | 0.592 [0.545, 0.646] | 2.179 [1.855, 2.437] | 1,503.2 | 91.1 | — | 40.75 | — | ok |
| exact-raster | 2,440.74 | 1.009 [0.921, 1.105] | 3.561 [3.034, 4.194] | 6,655.5 | 132.1 | — | 47.18 | — | ok |
| gdal-feature | 1,542.79 | 0.579 [0.514, 0.659] | 2.163 [1.762, 2.467] | 1,531.9 | 89.4 | — | 32.81 | — | ok |
| gdal-raster | 7,351.89 | 2.685 [2.130, 2.838] | 9.308 [7.950, 10.920] | 17,739.0 | 177.0 | — | 111.68 | — | ok |
| gdal-feature-rows | 1,546.06 | 0.595 [0.549, 0.687] | 2.120 [1.741, 2.565] | 1,545.4 | 88.7 | — | 38.29 | — | ok |
| terrio | 1,368.77 | 0.552 [0.477, 0.626] | 2.059 [1.693, 2.206] | 1,309.7 | 69.3 | — | 34.17 | — | ok |
| cogzilla | 1,925.07 | 0.716 [0.569, 0.801] | 2.483 [1.923, 3.192] | 1,937.3 | 196.4 | — | 59.71 | — | ok |
| geos-grid | 1,488.52 | 0.628 [0.569, 0.668] | 2.269 [2.119, 2.380] | 2,878.2 | 71.3 | — | 33.38 | — | ok |
| prefix-direct | 1,501.47 | 0.605 [0.479, 0.693] | 2.303 [1.597, 2.465] | 1,500.5 | 211.6 | — | 42.75 | — | ok |
| prefix-map (P) | 539.29 | 0.222 [0.158, 0.272] | 0.713 [0.599, 0.944] | 688.0 | 376.2 | 216.85 | 237.86 | 229.94 | ok |

### thirty · 18 calls · Djibouti population within 30 km · 1 CPU

WorldPop · Djibouti · 18 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2,075.92 | — | 3.003 [2.628, 3.560] | 1,974.9 | 65.8 | — | 112.43 | — | ok |
| skarve-skv (P) | 675.63 | 0.333 [0.281, 0.380] | — | 657.5 | 82.0 | 543.92 | 554.70 | 61.90 | ok |
| exact-feature | 1,410.38 | 0.667 [0.612, 0.762] | 2.214 [1.859, 2.252] | 1,388.1 | 108.1 | — | 86.60 | — | ok |
| exact-raster | 1,756.13 | 0.866 [0.755, 0.908] | 2.711 [2.388, 2.963] | 1,704.6 | 133.0 | — | 113.76 | — | ok |
| gdal-feature | 1,407.97 | 0.659 [0.626, 0.716] | 1.945 [1.865, 2.318] | 1,360.0 | 108.2 | — | 88.04 | — | ok |
| gdal-raster | 2,547.43 | 1.227 [1.148, 1.352] | 3.935 [3.139, 4.294] | 2,511.5 | 163.8 | — | 286.79 | — | ok |
| gdal-feature-rows | 1,467.62 | 0.638 [0.571, 0.810] | 2.150 [1.824, 2.383] | 1,393.3 | 106.1 | — | 85.88 | — | ok |
| terrio | 1,141.81 | 0.501 [0.462, 0.587] | 1.596 [1.317, 1.763] | 1,101.6 | 87.9 | — | 60.31 | — | ok |
| cogzilla | 1,721.14 | 0.856 [0.829, 0.966] | 2.727 [2.405, 3.081] | 1,673.3 | 255.5 | — | 123.47 | — | ok |
| geos-grid | 1,239.97 | 0.596 [0.546, 0.608] | 1.787 [1.710, 1.981] | 1,185.7 | 92.6 | — | 75.70 | — | ok |
| prefix-direct | 1,513.23 | 0.679 [0.658, 0.887] | 2.325 [1.899, 2.493] | 1,440.1 | 233.7 | — | 90.54 | — | ok |
| prefix-map (P) | 409.77 | 0.188 [0.132, 0.232] | 0.566 [0.429, 0.624] | 378.8 | 375.9 | 296.36 | 310.46 | 166.94 | ok |

### thirty · 18 calls · Djibouti population within 30 km · 4 CPUs

WorldPop · Djibouti · 18 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2,597.37 | — | 4.299 [3.922, 4.865] | 2,509.7 | 59.0 | — | 151.25 | — | ok |
| skarve-skv (P) | 614.60 | 0.233 [0.206, 0.255] | — | 905.1 | 93.2 | 459.91 | 474.19 | 32.76 | ok |
| exact-feature | 1,129.08 | 0.409 [0.292, 0.546] | 1.745 [1.442, 2.342] | 2,004.3 | 118.8 | — | 75.89 | — | ok |
| exact-raster | 1,231.57 | 0.450 [0.326, 0.483] | 1.786 [1.594, 2.078] | 2,777.0 | 145.4 | — | 84.30 | — | ok |
| gdal-feature | 1,116.94 | 0.414 [0.335, 0.435] | 1.644 [1.474, 1.981] | 2,011.3 | 134.6 | — | 71.00 | — | ok |
| gdal-raster | 2,911.36 | 1.075 [0.933, 1.267] | 5.337 [3.979, 5.880] | 6,824.6 | 168.7 | — | 173.31 | — | ok |
| gdal-feature-rows | 1,039.18 | 0.376 [0.322, 0.526] | 1.560 [1.371, 2.262] | 1,932.8 | 131.4 | — | 76.67 | — | ok |
| terrio | 1,327.31 | 0.458 [0.380, 0.582] | 2.068 [1.591, 2.646] | 1,656.7 | 103.6 | — | 85.01 | — | ok |
| cogzilla | 1,833.97 | 0.636 [0.590, 0.784] | 2.569 [2.477, 3.854] | 2,740.5 | 293.0 | — | 142.87 | — | ok |
| geos-grid | 1,347.65 | 0.486 [0.386, 0.565] | 2.130 [1.674, 2.408] | 3,011.8 | 135.9 | — | 84.45 | — | ok |
| prefix-direct | 1,341.59 | 0.471 [0.430, 0.649] | 2.100 [1.574, 2.828] | 2,346.6 | 254.6 | — | 105.72 | — | ok |
| prefix-map (P) | 344.34 | 0.127 [0.097, 0.168] | 0.515 [0.401, 0.905] | 607.3 | 380.0 | 269.64 | 276.10 | 161.40 | ok |

### drive · 16 calls · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 192 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,869.97 | — | 2.274 [2.122, 2.386] | 1,839.8 | 61.7 | — | 113.06 | — | ok |
| skarve-skv (P) | 849.33 | 0.440 [0.419, 0.471] | — | 840.4 | 88.0 | 556.57 | 578.14 | 58.12 | ok |
| exact-feature | 1,265.20 | 0.692 [0.622, 0.761] | 1.597 [1.318, 1.671] | 1,247.2 | 102.7 | — | 91.83 | — | ok |
| exact-raster | 1,757.99 | 0.928 [0.897, 0.976] | 2.094 [1.874, 2.303] | 1,728.1 | 130.8 | — | 127.71 | — | ok |
| gdal-feature | 1,295.79 | 0.692 [0.634, 0.733] | 1.563 [1.378, 1.687] | 1,257.3 | 102.0 | — | 88.83 | — | ok |
| gdal-raster | 2,405.16 | 1.306 [1.184, 1.382] | 2.829 [2.642, 3.290] | 2,341.8 | 164.1 | — | 302.55 | — | ok |
| gdal-feature-rows | 1,289.16 | 0.697 [0.648, 0.733] | 1.553 [1.431, 1.748] | 1,281.0 | 101.8 | — | 90.21 | — | ok |
| terrio | 1,541.63 | 0.817 [0.779, 0.916] | 1.856 [1.655, 2.014] | 1,519.1 | 86.7 | — | 101.43 | — | ok |
| cogzilla | 1,922.21 | 1.014 [0.931, 1.112] | 2.354 [2.029, 2.718] | 1,873.5 | 205.8 | — | 122.96 | — | ok |
| geos-grid | 1,350.87 | 0.722 [0.680, 0.826] | 1.607 [1.407, 1.814] | 1,316.7 | 85.0 | — | 93.86 | — | ok |
| prefix-direct | 1,279.30 | 0.707 [0.637, 0.767] | 1.607 [1.337, 1.670] | 1,255.4 | 244.1 | — | 93.31 | — | ok |
| prefix-map (P) | 399.93 | 0.206 [0.178, 0.235] | 0.448 [0.388, 0.504] | 376.7 | 374.2 | 242.20 | 264.64 | 171.16 | ok |

### drive · 16 calls · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 192 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2,141.31 | — | 3.099 [2.822, 3.692] | 2,061.6 | 60.8 | — | 129.29 | — | ok |
| skarve-skv (P) | 651.62 | 0.323 [0.271, 0.354] | — | 911.7 | 95.9 | 362.11 | 387.31 | 26.65 | ok |
| exact-feature | 1,419.59 | 0.694 [0.648, 0.714] | 2.174 [1.969, 2.284] | 1,411.1 | 109.9 | — | 101.92 | — | ok |
| exact-raster | 929.24 | 0.440 [0.378, 0.507] | 1.292 [1.242, 1.610] | 1,989.3 | 134.4 | — | 70.43 | — | ok |
| gdal-feature | 1,353.51 | 0.649 [0.566, 0.680] | 2.048 [1.783, 2.251] | 1,337.6 | 119.0 | — | 93.50 | — | ok |
| gdal-raster | 1,776.35 | 0.859 [0.742, 0.924] | 2.721 [2.497, 2.853] | 4,214.8 | 167.5 | — | 124.76 | — | ok |
| gdal-feature-rows | 1,452.00 | 0.676 [0.633, 0.790] | 2.268 [1.880, 2.435] | 1,437.2 | 115.8 | — | 111.27 | — | ok |
| terrio | 1,367.52 | 0.660 [0.601, 0.727] | 2.101 [1.671, 2.304] | 1,964.9 | 105.2 | — | 88.54 | — | ok |
| cogzilla | 1,939.05 | 0.911 [0.791, 1.058] | 2.976 [2.778, 3.203] | 1,925.5 | 209.3 | — | 128.33 | — | ok |
| geos-grid | 735.57 | 0.341 [0.309, 0.385] | 1.149 [0.994, 1.203] | 2,047.3 | 115.9 | — | 60.43 | — | ok |
| prefix-direct | 915.13 | 0.420 [0.351, 0.519] | 1.352 [1.138, 1.549] | 1,550.3 | 258.5 | — | 69.98 | — | ok |
| prefix-map (P) | 302.71 | 0.141 [0.125, 0.190] | 0.484 [0.441, 0.529] | 453.0 | 381.5 | 157.64 | 174.18 | 124.55 | ok |

### retail · 12 calls · 256 overlapping proxy store catchments · 1 CPU

WorldPop · Djibouti · 3,072 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,732.23 | — | 1.602 [1.395, 1.626] | 1,683.3 | 74.1 | — | 149.49 | — | ok |
| skarve-skv (P) | 1,127.22 | 0.624 [0.615, 0.717] | — | 1,116.3 | 88.5 | 518.14 | 571.56 | 54.32 | ok |
| exact-feature | 2,208.88 | 1.215 [1.185, 1.373] | 1.926 [1.812, 2.088] | 2,156.6 | 114.4 | — | 203.74 | — | ok |
| exact-raster | 1,861.08 | 1.055 [1.037, 1.086] | 1.661 [1.499, 1.720] | 1,801.1 | 132.8 | — | 172.84 | — | ok |
| gdal-feature | 1,813.45 | 1.053 [1.019, 1.095] | 1.624 [1.493, 1.754] | 1,772.0 | 111.9 | — | 152.33 | — | ok |
| gdal-raster | 2,245.88 | 1.319 [1.244, 1.380] | 1.994 [1.839, 2.176] | 2,199.1 | 164.1 | — | 274.84 | — | ok |
| gdal-feature-rows | 1,885.69 | 1.090 [1.060, 1.124] | 1.726 [1.571, 1.762] | 1,851.1 | 113.0 | — | 169.50 | — | ok |
| terrio | 1,523.30 | 0.871 [0.855, 0.904] | 1.387 [1.166, 1.455] | 1,491.6 | 125.7 | — | 149.21 | — | ok |
| cogzilla | 3,522.20 | 2.036 [1.988, 2.071] | 3.145 [2.892, 3.313] | 3,475.2 | 218.9 | — | 299.75 | — | ok |
| geos-grid | 1,889.30 | 1.111 [1.029, 1.309] | 1.707 [1.617, 1.809] | 1,851.3 | 144.5 | — | 196.83 | — | ok |
| prefix-direct | 1,934.69 | 1.133 [1.010, 1.188] | 1.702 [1.510, 1.838] | 1,855.9 | 346.2 | — | 206.61 | — | ok |
| prefix-map (P) | 458.04 | 0.265 [0.227, 0.299] | 0.373 [0.354, 0.481] | 458.1 | 380.4 | 253.91 | 288.28 | 197.20 | ok |

### retail · 12 calls · 256 overlapping proxy store catchments · 4 CPUs

WorldPop · Djibouti · 3,072 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,187.55 | — | 1.470 [1.328, 1.584] | 3,211.1 | 93.2 | — | 102.26 | — | ok |
| skarve-skv (P) | 834.82 | 0.680 [0.631, 0.753] | — | 1,356.1 | 92.0 | 357.11 | 395.07 | 20.04 | ok |
| exact-feature | 2,109.84 | 1.678 [1.534, 2.112] | 2.597 [2.407, 2.741] | 2,081.1 | 142.7 | — | 184.99 | — | ok |
| exact-raster | 1,486.85 | 1.244 [1.112, 1.441] | 1.780 [1.702, 1.897] | 2,246.4 | 148.4 | — | 121.25 | — | ok |
| gdal-feature | 1,884.44 | 1.634 [1.401, 1.753] | 2.215 [2.151, 2.538] | 1,881.4 | 147.4 | — | 165.67 | — | ok |
| gdal-raster | 1,768.52 | 1.459 [1.310, 1.695] | 2.128 [2.050, 2.434] | 3,552.2 | 173.5 | — | 169.31 | — | ok |
| gdal-feature-rows | 1,903.21 | 1.607 [1.430, 1.778] | 2.367 [2.161, 2.440] | 1,900.2 | 135.2 | — | 170.72 | — | ok |
| terrio | 934.84 | 0.766 [0.674, 0.936] | 1.121 [1.028, 1.320] | 1,867.5 | 135.1 | — | 104.31 | — | ok |
| cogzilla | 3,699.85 | 3.107 [2.740, 3.311] | 4.394 [4.125, 4.785] | 3,636.3 | 214.5 | — | 314.76 | — | ok |
| geos-grid | 892.02 | 0.747 [0.683, 0.859] | 1.069 [1.021, 1.256] | 2,639.7 | 169.0 | — | 99.59 | — | ok |
| prefix-direct | 1,450.20 | 1.185 [0.976, 1.291] | 1.755 [1.578, 1.868] | 2,438.8 | 384.6 | — | 144.96 | — | ok |
| prefix-map (P) | 382.51 | 0.310 [0.274, 0.380] | 0.434 [0.415, 0.509] | 527.4 | 382.9 | 158.26 | 192.58 | 117.01 | ok |

### visit · 75 calls · 25 successive store queries · 1 CPU

WorldPop · Djibouti · 75 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2,533.98 | — | 3.668 [3.338, 3.760] | 2,477.1 | 70.5 | — | 39.05 | — | ok |
| skarve-skv (P) | 714.79 | 0.273 [0.266, 0.300] | — | 657.8 | 82.4 | 540.72 | 545.28 | 51.61 | ok |
| exact-feature | 1,644.00 | 0.617 [0.585, 0.667] | 2.235 [2.090, 2.391] | 1,581.4 | 97.7 | — | 31.16 | — | ok |
| exact-raster | 6,164.97 | 2.352 [2.233, 2.508] | 8.383 [7.850, 9.273] | 6,024.7 | 127.0 | — | 106.12 | — | ok |
| gdal-feature | 1,569.88 | 0.620 [0.579, 0.662] | 2.242 [2.139, 2.357] | 1,536.5 | 97.3 | — | 31.86 | — | ok |
| gdal-raster | 7,952.84 | 2.989 [2.908, 3.715] | 11.211 [9.435, 13.627] | 7,793.4 | 164.9 | — | 240.26 | — | ok |
| gdal-feature-rows | 1,573.37 | 0.601 [0.567, 0.824] | 2.174 [2.031, 2.928] | 1,511.0 | 95.6 | — | 30.62 | — | ok |
| terrio | 1,135.03 | 0.432 [0.424, 0.464] | 1.587 [1.437, 1.703] | 1,124.9 | 85.3 | — | 21.04 | — | ok |
| cogzilla | 1,476.85 | 0.564 [0.539, 0.619] | 2.016 [1.855, 2.344] | 1,432.1 | 233.5 | — | 35.60 | — | ok |
| geos-grid | 1,523.11 | 0.592 [0.549, 0.645] | 2.086 [1.949, 2.409] | 1,466.9 | 79.5 | — | 26.92 | — | ok |
| prefix-direct | 1,637.68 | 0.644 [0.593, 0.684] | 2.289 [2.166, 2.392] | 1,573.1 | 222.1 | — | 39.92 | — | ok |
| prefix-map (P) | 600.18 | 0.225 [0.188, 0.249] | 0.789 [0.638, 0.913] | 570.8 | 376.5 | 311.17 | 326.85 | 144.72 | ok |

### visit · 75 calls · 25 successive store queries · 4 CPUs

WorldPop · Djibouti · 75 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2,665.17 | — | 4.440 [4.243, 4.934] | 2,471.7 | 62.1 | — | 38.89 | — | ok |
| skarve-skv (P) | 604.85 | 0.225 [0.203, 0.236] | — | 763.4 | 92.5 | 348.14 | 352.02 | 25.87 | ok |
| exact-feature | 1,486.69 | 0.546 [0.538, 0.584] | 2.496 [2.272, 2.679] | 1,586.3 | 126.4 | — | 28.73 | — | ok |
| exact-raster | 2,270.37 | 0.841 [0.795, 0.935] | 3.786 [3.565, 4.072] | 6,711.6 | 133.5 | — | 38.81 | — | ok |
| gdal-feature | 1,549.27 | 0.567 [0.532, 0.614] | 2.528 [2.393, 2.778] | 1,659.2 | 127.6 | — | 30.49 | — | ok |
| gdal-raster | 5,837.36 | 2.190 [2.039, 2.301] | 9.932 [8.923, 10.402] | 16,151.2 | 177.9 | — | 88.07 | — | ok |
| gdal-feature-rows | 1,528.24 | 0.561 [0.543, 0.589] | 2.538 [2.418, 2.683] | 1,668.5 | 123.1 | — | 26.35 | — | ok |
| terrio | 1,534.35 | 0.547 [0.514, 0.595] | 2.511 [2.347, 2.741] | 1,559.1 | 99.0 | — | 24.79 | — | ok |
| cogzilla | 1,518.72 | 0.560 [0.529, 0.644] | 2.592 [2.436, 2.733] | 1,659.2 | 264.2 | — | 35.53 | — | ok |
| geos-grid | 1,587.09 | 0.588 [0.559, 0.618] | 2.707 [2.441, 2.759] | 3,118.5 | 98.5 | — | 27.19 | — | ok |
| prefix-direct | 1,558.42 | 0.572 [0.546, 0.625] | 2.609 [2.444, 2.788] | 1,656.5 | 245.1 | — | 33.25 | — | ok |
| prefix-map (P) | 451.03 | 0.162 [0.158, 0.176] | 0.735 [0.683, 0.792] | 598.8 | 378.6 | 147.17 | 154.11 | 120.20 | ok |

## In-memory population sums · [decoded](../data/rc/public/decoded/measured/decoded)

Intel(R) Xeon(R) 6975P-C · Decoded raster and zones in memory · [driver](https://github.com/FlorentCf/skarve/commit/5d2d697cf69a5444c0b5ed6beba418beb9234ebb)

[Workflow 52092384118](https://github.com/FlorentCf/skarve/actions/runs/52092384118) · [Measured build and worker](../data/rc/public/decoded/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 1.73 | — | 1.7 | 316.6 | 316.59 | ok |
| skarve-array-frame | 2.05 | 1.165 [1.097, 1.249] | 2.0 | 331.1 | 331.06 | ok |
| skarve-array-xr | 2.62 | 1.510 [1.411, 1.590] | 2.6 | 381.3 | 381.27 | ok |
| terrio | 0.41 | 0.239 [0.210, 0.266] | 0.4 | 160.1 | 160.14 | ok |
| exact-feature | 0.86 | 0.490 [0.448, 0.522] | 0.9 | 139.0 | 138.98 | ok |
| exact-raster | 2.90 | 1.673 [1.630, 1.811] | 2.9 | 138.8 | 138.83 | ok |
| exact-feature-array | 0.70 | 0.410 [0.371, 0.445] | 0.7 | 139.0 | 138.96 | ok |
| exact-raster-array | 0.74 | 0.424 [0.400, 0.440] | 0.7 | 139.0 | 139.02 | ok |
| gdal-feature | 0.87 | 0.487 [0.455, 0.507] | 0.9 | 138.8 | 138.79 | ok |
| gdal-raster | 25.77 | 14.794 [14.097, 15.732] | 25.7 | 167.4 | 139.17 | ok |
| gdal-feature-rows | 0.76 | 0.436 [0.419, 0.465] | 0.8 | 139.1 | 139.13 | ok |
| gdal-raster-rows | 25.70 | 14.790 [13.783, 15.568] | 25.6 | 166.8 | 138.91 | ok |
| xvec-feature | 7.74 | 4.285 [3.964, 4.744] | 7.7 | 463.8 | 454.39 | ok |
| xvec-raster | 18.26 | 10.267 [9.880, 11.129] | 18.2 | 463.4 | 454.00 | ok |
| exactextractr | 9.03 | 5.338 [4.833, 5.517] | 9.0 | 672.3 | 655.31 | ok |
| terra-latest-grid | 3.19 | 1.909 [1.726, 1.965] | 3.0 | 690.1 | 690.07 | ok |
| controlledburn-rs | 0.13 | 0.075 [0.069, 0.082] | 0.1 | 310.6 | 310.64 | ok |
| burnscars | 0.11 | 0.061 [0.056, 0.068] | 0.1 | 310.8 | 310.79 | ok |
| exactcover | 0.08 | 0.045 [0.039, 0.050] | 0.0826 | 310.8 | 310.79 | ok |
| rasterix-feature | 4.06 | 2.247 [2.128, 2.406] | 4.0 | 486.4 | 458.24 | ok |
| rasterix-raster | 4.02 | 2.263 [2.076, 2.487] | 4.0 | 486.2 | 458.13 | ok |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 1.81 | — | 2.0 | 327.8 | 320.39 | ok |
| skarve-array-frame | 2.04 | 1.123 [0.939, 1.346] | 2.2 | 336.4 | 334.32 | ok |
| skarve-array-xr | 2.70 | 1.432 [1.337, 1.769] | 2.9 | 384.9 | 384.85 | ok |
| terrio | 0.46 | 0.244 [0.233, 0.284] | 0.5 | 188.0 | 188.04 | ok |
| exact-feature | 0.77 | 0.424 [0.389, 0.484] | 0.8 | 139.1 | 139.11 | ok |
| exact-raster | 2.87 | 1.578 [1.436, 1.773] | 2.9 | 139.0 | 139.02 | ok |
| exact-feature-array | 0.70 | 0.389 [0.337, 0.408] | 0.7 | 138.9 | 138.95 | ok |
| exact-raster-array | 0.70 | 0.380 [0.356, 0.438] | 0.7 | 139.0 | 139.04 | ok |
| gdal-feature | 0.83 | 0.445 [0.413, 0.499] | 0.8 | 139.1 | 139.13 | ok |
| gdal-raster | 25.98 | 14.167 [12.851, 16.521] | 26.0 | 167.2 | 138.97 | ok |
| gdal-feature-rows | 0.75 | 0.410 [0.377, 0.470] | 0.8 | 138.9 | 138.93 | ok |
| gdal-raster-rows | 26.02 | 14.209 [13.137, 15.403] | 26.0 | 166.9 | 139.20 | ok |
| xvec-feature | 7.26 | 4.012 [3.551, 4.244] | 7.3 | 487.4 | 479.98 | ok |
| xvec-raster | 17.70 | 9.380 [8.642, 11.439] | 17.7 | 487.5 | 480.09 | ok |
| exactextractr | 8.84 | 4.883 [4.521, 5.537] | 9.0 | 681.6 | 656.81 | ok |
| terra-latest-grid | 3.09 | 1.718 [1.528, 1.834] | 3.0 | 691.5 | 691.52 | ok |
| controlledburn-rs | 0.13 | 0.070 [0.062, 0.088] | 0.1 | 336.8 | 336.83 | ok |
| burnscars | 0.11 | 0.058 [0.051, 0.065] | 0.1 | 337.0 | 336.95 | ok |
| exactcover | 0.08 | 0.042 [0.041, 0.046] | 0.0807 | 336.6 | 336.64 | ok |
| rasterix-feature | 3.85 | 2.126 [1.862, 2.230] | 3.9 | 510.2 | 484.08 | ok |
| rasterix-raster | 3.78 | 2.032 [1.833, 2.256] | 3.8 | 510.2 | 484.02 | ok |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 2.79 | — | 2.8 | 316.8 | 316.80 | ok |
| skarve-array-frame | 3.24 | 1.156 [1.128, 1.206] | 3.2 | 330.7 | 330.69 | ok |
| skarve-array-xr | 3.74 | 1.334 [1.288, 1.377] | 3.7 | 380.9 | 380.91 | ok |
| terrio | 4.92 | 1.778 [1.715, 1.848] | 4.9 | 164.6 | 160.32 | ok |
| exact-feature | 8.11 | 2.904 [2.689, 3.080] | 8.1 | 139.0 | 139.05 | ok |
| exact-raster | 9.94 | 3.601 [3.516, 3.643] | 9.9 | 139.2 | 139.15 | ok |
| exact-feature-array | 8.10 | 2.927 [2.828, 2.979] | 8.0 | 139.0 | 138.96 | ok |
| exact-raster-array | 8.06 | 2.870 [2.808, 3.044] | 8.0 | 139.2 | 139.16 | ok |
| gdal-feature | 7.49 | 2.688 [2.646, 2.727] | 7.5 | 138.9 | 138.93 | ok |
| gdal-raster | 32.31 | 11.765 [11.343, 12.134] | 32.3 | 172.3 | 139.18 | ok |
| gdal-feature-rows | 7.49 | 2.674 [2.588, 2.787] | 7.5 | 138.8 | 138.78 | ok |
| gdal-raster-rows | 31.49 | 11.352 [10.772, 11.530] | 31.5 | 171.5 | 138.82 | ok |
| xvec-feature | 16.86 | 6.046 [5.684, 6.349] | 16.8 | 467.7 | 454.20 | ok |
| xvec-raster | 26.02 | 9.447 [8.954, 9.725] | 26.0 | 479.9 | 454.30 | ok |
| exactextractr | 20.12 | 7.763 [6.827, 9.372] | 20.0 | 660.9 | 655.25 | ok |
| terra-latest-grid | 36.55 | 13.115 [12.776, 13.742] | 36.0 | 690.0 | 689.98 | ok |
| controlledburn-rs | 1.04 | 0.366 [0.356, 0.385] | 1.0 | 310.8 | 310.83 | ok |
| burnscars | 0.87 | 0.315 [0.293, 0.317] | 0.9 | 310.7 | 310.75 | ok |
| exactcover | 1.57 | 0.571 [0.520, 0.588] | 1.6 | 310.9 | 310.91 | ok |
| rasterix-feature | 26.43 | 9.519 [9.330, 9.846] | 26.4 | 516.6 | 458.15 | ok |
| rasterix-raster | 26.44 | 9.466 [8.950, 9.793] | 26.4 | 510.9 | 458.17 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 3.07 | — | 3.2 | 328.9 | 320.27 | ok |
| skarve-array-frame | 3.35 | 1.099 [1.044, 1.144] | 3.5 | 336.4 | 334.76 | ok |
| skarve-array-xr | 3.89 | 1.263 [1.210, 1.353] | 4.1 | 384.7 | 384.70 | ok |
| terrio | 4.64 | 1.530 [1.503, 1.572] | 4.8 | 190.4 | 188.88 | ok |
| exact-feature | 8.19 | 2.678 [2.551, 2.851] | 8.2 | 139.0 | 139.00 | ok |
| exact-raster | 9.88 | 3.223 [3.176, 3.361] | 9.9 | 138.9 | 138.91 | ok |
| exact-feature-array | 8.17 | 2.674 [2.615, 2.818] | 8.2 | 139.0 | 139.03 | ok |
| exact-raster-array | 7.88 | 2.596 [2.521, 2.697] | 7.9 | 139.1 | 139.14 | ok |
| gdal-feature | 7.57 | 2.477 [2.410, 2.654] | 7.6 | 139.1 | 139.09 | ok |
| gdal-raster | 31.77 | 10.391 [9.983, 10.907] | 31.8 | 172.2 | 139.07 | ok |
| gdal-feature-rows | 7.37 | 2.414 [2.350, 2.443] | 7.4 | 139.1 | 139.07 | ok |
| gdal-raster-rows | 31.99 | 10.550 [10.161, 10.776] | 32.0 | 171.8 | 139.17 | ok |
| xvec-feature | 16.71 | 5.484 [5.346, 5.587] | 16.7 | 487.9 | 480.44 | ok |
| xvec-raster | 26.07 | 8.558 [8.326, 8.782] | 26.1 | 503.8 | 480.17 | ok |
| exactextractr | 20.28 | 6.951 [6.401, 8.412] | 21.0 | 664.4 | 656.45 | ok |
| terra-latest-grid | 36.93 | 12.075 [11.746, 12.395] | 37.0 | 691.5 | 691.45 | ok |
| controlledburn-rs | 0.99 | 0.327 [0.321, 0.332] | 1.0 | 336.5 | 336.49 | ok |
| burnscars | 0.87 | 0.281 [0.271, 0.297] | 0.9 | 336.7 | 336.73 | ok |
| exactcover | 1.55 | 0.505 [0.491, 0.519] | 1.6 | 336.8 | 336.75 | ok |
| rasterix-feature | 26.48 | 8.705 [8.465, 8.841] | 26.5 | 535.0 | 484.22 | ok |
| rasterix-raster | 26.26 | 8.650 [8.438, 8.916] | 26.3 | 535.1 | 484.25 | ok |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 7.01 | — | 7.0 | 316.7 | 316.70 | ok |
| skarve-array-frame | 7.68 | 1.092 [1.076, 1.116] | 7.6 | 333.2 | 333.20 | ok |
| skarve-array-xr | 7.88 | 1.118 [1.104, 1.142] | 7.9 | 381.2 | 381.19 | ok |
| terrio | 25.63 | 3.612 [3.577, 3.748] | 25.6 | 164.6 | 160.91 | ok |
| exact-feature | 14.72 | 2.113 [2.032, 2.138] | 14.7 | 139.4 | 139.39 | ok |
| exact-raster | 16.21 | 2.321 [2.275, 2.369] | 16.2 | 139.2 | 139.19 | ok |
| exact-feature-array | 14.34 | 2.028 [2.006, 2.074] | 14.3 | 139.3 | 139.26 | ok |
| exact-raster-array | 13.91 | 1.980 [1.944, 2.016] | 13.9 | 139.4 | 139.36 | ok |
| gdal-feature | 14.14 | 2.026 [1.980, 2.032] | 14.1 | 139.2 | 139.17 | ok |
| gdal-raster | 33.33 | 4.786 [4.678, 4.844] | 33.3 | 167.7 | 139.30 | ok |
| gdal-feature-rows | 14.20 | 2.016 [1.988, 2.066] | 14.1 | 139.3 | 139.35 | ok |
| gdal-raster-rows | 39.09 | 5.552 [5.430, 5.684] | 39.0 | 167.1 | 139.23 | ok |
| xvec-feature | 55.22 | 7.875 [7.736, 7.957] | 55.2 | 466.3 | 456.36 | ok |
| xvec-raster | 46.45 | 6.610 [6.505, 6.732] | 46.4 | 481.8 | 455.83 | ok |
| exactextractr | 28.19 | 4.032 [3.929, 4.386] | 29.0 | 670.8 | 655.36 | ok |
| terra-latest-grid | 19.86 | 2.835 [2.754, 2.914] | 20.0 | 690.3 | 690.34 | ok |
| controlledburn-rs | 3.68 | 0.528 [0.517, 0.535] | 3.7 | 311.3 | 311.26 | ok |
| burnscars | 3.95 | 0.565 [0.552, 0.572] | 3.9 | 311.4 | 311.38 | ok |
| exactcover | 2.28 | 0.326 [0.317, 0.331] | 2.3 | 311.5 | 311.45 | ok |
| rasterix-feature | 35.53 | 5.058 [4.965, 5.163] | 35.5 | 488.2 | 460.01 | ok |
| rasterix-raster | 35.78 | 5.063 [4.935, 5.220] | 35.7 | 487.7 | 459.90 | ok |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 7.11 | — | 7.8 | 329.8 | 320.55 | ok |
| skarve-array-frame | 7.79 | 1.086 [1.062, 1.123] | 8.6 | 341.4 | 336.45 | ok |
| skarve-array-xr | 7.92 | 1.115 [1.078, 1.137] | 8.6 | 385.6 | 384.67 | ok |
| terrio | 17.97 | 2.538 [2.466, 2.585] | 30.6 | 191.7 | 189.80 | ok |
| exact-feature | 14.73 | 2.076 [2.035, 2.101] | 14.7 | 139.3 | 139.31 | ok |
| exact-raster | 16.04 | 2.263 [2.212, 2.308] | 16.0 | 139.2 | 139.24 | ok |
| exact-feature-array | 14.25 | 2.009 [1.969, 2.032] | 14.3 | 139.4 | 139.38 | ok |
| exact-raster-array | 13.88 | 1.952 [1.904, 1.984] | 13.9 | 139.3 | 139.35 | ok |
| gdal-feature | 14.06 | 1.976 [1.949, 2.010] | 14.1 | 139.2 | 139.23 | ok |
| gdal-raster | 33.41 | 4.702 [4.650, 4.771] | 33.4 | 167.6 | 139.12 | ok |
| gdal-feature-rows | 14.17 | 1.996 [1.952, 2.037] | 14.2 | 139.2 | 139.25 | ok |
| gdal-raster-rows | 39.07 | 5.499 [5.398, 5.581] | 39.1 | 167.0 | 139.27 | ok |
| xvec-feature | 55.37 | 7.864 [7.524, 7.937] | 55.4 | 490.1 | 482.05 | ok |
| xvec-raster | 46.43 | 6.549 [6.394, 6.633] | 46.4 | 506.1 | 482.11 | ok |
| exactextractr | 28.95 | 4.116 [3.923, 4.593] | 29.0 | 675.8 | 656.98 | ok |
| terra-latest-grid | 20.20 | 2.840 [2.744, 2.882] | 20.0 | 691.9 | 691.94 | ok |
| controlledburn-rs | 3.68 | 0.515 [0.499, 0.528] | 3.7 | 337.4 | 337.43 | ok |
| burnscars | 1.83 | 0.258 [0.249, 0.277] | 5.9 | 337.1 | 337.09 | ok |
| exactcover | 1.17 | 0.158 [0.155, 0.175] | 3.7 | 337.1 | 337.08 | ok |
| rasterix-feature | 35.87 | 5.040 [4.946, 5.108] | 35.9 | 511.9 | 485.97 | ok |
| rasterix-raster | 35.90 | 5.077 [4.992, 5.130] | 35.9 | 512.4 | 486.48 | ok |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 13.94 | — | 13.9 | 317.2 | 317.24 | ok |
| skarve-array-frame | 15.58 | 1.116 [1.101, 1.141] | 15.6 | 333.9 | 333.87 | ok |
| skarve-array-xr | 14.87 | 1.070 [1.061, 1.078] | 14.8 | 381.5 | 381.52 | ok |
| terrio | 33.00 | 2.369 [2.332, 2.394] | 32.9 | 188.4 | 163.27 | ok |
| exact-feature | 58.99 | 4.244 [4.202, 4.278] | 58.9 | 139.3 | 139.26 | ok |
| exact-raster | 55.98 | 4.012 [3.971, 4.071] | 56.0 | 139.2 | 139.20 | ok |
| exact-feature-array | 55.97 | 4.006 [3.987, 4.065] | 55.9 | 140.7 | 140.68 | ok |
| exact-raster-array | 53.98 | 3.871 [3.849, 3.908] | 53.9 | 140.4 | 140.38 | ok |
| gdal-feature | 44.96 | 3.223 [3.206, 3.258] | 44.9 | 139.4 | 139.40 | ok |
| gdal-raster | 68.93 | 4.964 [4.873, 5.039] | 68.8 | 169.1 | 139.46 | ok |
| gdal-feature-rows | 48.48 | 3.476 [3.443, 3.516] | 48.4 | 140.7 | 140.69 | ok |
| gdal-raster-rows | 72.91 | 5.210 [5.142, 5.335] | 72.8 | 168.3 | 140.52 | ok |
| xvec-feature | 527.14 | 37.932 [37.481, 38.456] | 527.0 | 466.2 | 456.32 | ok |
| xvec-raster | 122.79 | 8.800 [8.744, 8.931] | 122.7 | 481.7 | 456.07 | ok |
| exactextractr | 88.07 | 6.298 [6.159, 6.445] | 88.0 | 686.4 | 656.50 | ok |
| terra-latest-grid | 99.82 | 7.177 [7.083, 7.249] | 100.0 | 768.6 | 691.25 | ok |
| controlledburn-rs | 7.89 | 0.563 [0.553, 0.572] | 7.8 | 313.9 | 313.91 | ok |
| burnscars | 10.61 | 0.760 [0.756, 0.768] | 10.6 | 314.1 | 314.06 | ok |
| exactcover | 7.91 | 0.568 [0.564, 0.572] | 7.9 | 313.9 | 313.93 | ok |
| rasterix-feature | 162.04 | 11.600 [11.488, 11.768] | 162.0 | 570.4 | 459.98 | ok |
| rasterix-raster | 161.31 | 11.555 [11.449, 11.714] | 161.3 | 570.2 | 460.00 | ok |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 10.87 | — | 20.8 | 338.5 | 320.81 | ok |
| skarve-array-frame | 12.45 | 1.146 [1.131, 1.195] | 22.4 | 349.6 | 336.33 | ok |
| skarve-array-xr | 11.61 | 1.071 [1.040, 1.113] | 21.3 | 393.2 | 385.29 | ok |
| terrio | 15.53 | 1.432 [1.417, 1.473] | 52.9 | 206.6 | 195.59 | ok |
| exact-feature | 58.41 | 5.399 [5.289, 5.569] | 58.4 | 140.6 | 140.56 | ok |
| exact-raster | 56.04 | 5.254 [5.082, 5.319] | 56.0 | 140.7 | 140.70 | ok |
| exact-feature-array | 55.70 | 5.125 [5.067, 5.281] | 55.7 | 140.6 | 140.57 | ok |
| exact-raster-array | 53.93 | 4.992 [4.884, 5.123] | 53.9 | 140.5 | 140.52 | ok |
| gdal-feature | 44.86 | 4.133 [4.084, 4.260] | 44.9 | 140.3 | 140.34 | ok |
| gdal-raster | 67.91 | 6.313 [6.167, 6.431] | 67.9 | 168.9 | 140.59 | ok |
| gdal-feature-rows | 48.33 | 4.537 [4.385, 4.605] | 48.3 | 140.5 | 140.48 | ok |
| gdal-raster-rows | 71.60 | 6.646 [6.542, 6.793] | 71.6 | 168.4 | 140.53 | ok |
| xvec-feature | 525.68 | 49.271 [47.952, 50.420] | 525.7 | 490.1 | 482.14 | ok |
| xvec-raster | 122.37 | 11.258 [11.140, 11.832] | 122.4 | 506.0 | 482.36 | ok |
| exactextractr | 89.05 | 8.213 [8.117, 8.452] | 89.0 | 689.3 | 657.85 | ok |
| terra-latest-grid | 99.94 | 9.316 [9.069, 9.605] | 100.0 | 771.5 | 692.77 | ok |
| controlledburn-rs | 4.52 | 0.427 [0.409, 0.445] | 12.1 | 339.7 | 339.69 | ok |
| burnscars | 4.23 | 0.391 [0.377, 0.413] | 15.9 | 339.8 | 339.77 | ok |
| exactcover | 3.05 | 0.283 [0.277, 0.291] | 11.6 | 339.6 | 339.55 | ok |
| rasterix-feature | 161.09 | 14.912 [14.676, 15.493] | 161.1 | 594.2 | 486.00 | ok |
| rasterix-raster | 160.94 | 14.820 [14.614, 15.365] | 160.9 | 594.3 | 485.99 | ok |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 20.84 | — | 20.8 | 316.8 | 316.82 | ok |
| skarve-array-frame | 22.52 | 1.079 [1.064, 1.103] | 22.5 | 333.9 | 333.93 | ok |
| skarve-array-xr | 21.77 | 1.049 [1.030, 1.051] | 21.8 | 381.6 | 381.60 | ok |
| terrio | 49.31 | 2.365 [2.345, 2.398] | 49.2 | 204.1 | 162.43 | ok |
| exact-feature | 218.70 | 10.550 [10.465, 10.615] | 218.6 | 140.2 | 140.23 | ok |
| exact-raster | 186.41 | 8.944 [8.881, 9.035] | 186.4 | 150.0 | 140.32 | ok |
| exact-feature-array | 200.66 | 9.662 [9.557, 9.802] | 200.6 | 140.1 | 140.14 | ok |
| exact-raster-array | 183.70 | 8.814 [8.753, 8.998] | 183.7 | 140.3 | 140.32 | ok |
| gdal-feature | 122.37 | 5.895 [5.851, 5.952] | 122.3 | 140.1 | 140.13 | ok |
| gdal-raster | 149.40 | 7.194 [7.113, 7.230] | 149.4 | 169.5 | 140.33 | ok |
| gdal-feature-rows | 154.16 | 7.417 [7.362, 7.498] | 154.1 | 140.2 | 140.23 | ok |
| gdal-raster-rows | 181.44 | 8.748 [8.670, 8.860] | 181.4 | 169.1 | 140.29 | ok |
| xvec-feature | 3,381.37 | 162.274 [161.416, 163.494] | 3,380.9 | 466.2 | 456.40 | ok |
| xvec-raster | 213.31 | 10.261 [10.204, 10.403] | 213.3 | 482.2 | 456.57 | ok |
| exactextractr | 342.21 | 16.398 [16.307, 17.543] | 342.0 | 740.0 | 658.93 | ok |
| terra-latest-grid | 223.67 | 10.762 [10.687, 10.901] | 223.0 | 768.1 | 693.63 | ok |
| controlledburn-rs | 24.69 | 1.186 [1.172, 1.210] | 24.6 | 312.6 | 312.58 | ok |
| burnscars | 33.95 | 1.629 [1.617, 1.650] | 33.9 | 312.5 | 312.54 | ok |
| exactcover | 14.81 | 0.712 [0.702, 0.720] | 14.8 | 312.6 | 312.59 | ok |
| rasterix-feature | 303.26 | 14.686 [14.579, 14.766] | 303.2 | 607.2 | 460.35 | ok |
| rasterix-raster | 304.58 | 14.658 [14.518, 14.903] | 304.5 | 607.2 | 460.56 | ok |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 12.30 | — | 34.4 | 336.8 | 320.30 | ok |
| skarve-array-frame | 14.04 | 1.149 [1.102, 1.173] | 36.7 | 350.1 | 337.33 | ok |
| skarve-array-xr | 13.36 | 1.067 [1.050, 1.095] | 35.2 | 393.5 | 385.30 | ok |
| terrio | 23.83 | 1.938 [1.863, 2.009] | 73.8 | 220.0 | 194.96 | ok |
| exact-feature | 221.64 | 18.004 [17.444, 18.685] | 221.6 | 140.1 | 140.13 | ok |
| exact-raster | 185.34 | 15.009 [14.712, 15.506] | 185.3 | 149.9 | 140.26 | ok |
| exact-feature-array | 204.87 | 16.635 [16.207, 17.067] | 204.8 | 140.4 | 140.36 | ok |
| exact-raster-array | 183.43 | 14.879 [14.539, 15.403] | 183.4 | 140.4 | 140.38 | ok |
| gdal-feature | 122.54 | 9.963 [9.615, 10.256] | 122.5 | 140.2 | 140.21 | ok |
| gdal-raster | 148.62 | 12.053 [11.706, 12.652] | 148.6 | 169.6 | 140.24 | ok |
| gdal-feature-rows | 153.26 | 12.447 [12.129, 12.883] | 153.3 | 140.2 | 140.23 | ok |
| gdal-raster-rows | 180.88 | 14.636 [14.290, 15.025] | 180.9 | 169.2 | 140.39 | ok |
| xvec-feature | 3,385.61 | 275.351 [267.079, 283.718] | 3,385.3 | 490.6 | 482.68 | ok |
| xvec-raster | 211.68 | 17.210 [16.746, 17.691] | 211.7 | 506.4 | 482.79 | ok |
| exactextractr | 341.98 | 27.974 [26.656, 29.675] | 342.0 | 742.5 | 660.18 | ok |
| terra-latest-grid | 226.61 | 18.468 [17.854, 19.199] | 227.0 | 771.0 | 695.15 | ok |
| controlledburn-rs | 13.73 | 1.116 [1.090, 1.139] | 37.5 | 338.4 | 338.45 | ok |
| burnscars | 13.95 | 1.124 [1.104, 1.171] | 54.7 | 338.7 | 338.67 | ok |
| exactcover | 6.12 | 0.495 [0.481, 0.520] | 23.8 | 338.3 | 338.26 | ok |
| rasterix-feature | 303.47 | 24.550 [23.930, 25.646] | 303.5 | 630.9 | 486.28 | ok |
| rasterix-raster | 301.45 | 24.423 [23.787, 25.309] | 301.4 | 631.1 | 486.22 | ok |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 38.11 | — | 38.0 | 289.2 | 260.88 | ok |
| skarve-array-frame | 42.43 | 1.113 [1.106, 1.120] | 42.4 | 289.4 | 273.42 | ok |
| skarve-array-xr | 39.01 | 1.023 [1.017, 1.031] | 38.9 | 324.6 | 304.89 | ok |
| terrio | 81.31 | 2.129 [2.121, 2.148] | 81.2 | 164.1 | 145.31 | ok |
| exact-feature | 42.43 | 1.112 [1.105, 1.122] | 42.4 | 102.6 | 100.41 | ok |
| exact-raster | 36.57 | 0.961 [0.957, 0.968] | 36.6 | 103.7 | 100.26 | ok |
| exact-feature-array | 38.98 | 1.017 [1.013, 1.034] | 38.9 | 102.8 | 100.65 | ok |
| exact-raster-array | 36.90 | 0.967 [0.959, 0.977] | 36.9 | 103.6 | 100.48 | ok |
| gdal-feature | 23.32 | 0.612 [0.607, 0.614] | 23.3 | 98.8 | 98.23 | ok |
| gdal-raster | 24.03 | 0.631 [0.627, 0.635] | 24.0 | 99.7 | 98.35 | ok |
| gdal-feature-rows | 29.74 | 0.781 [0.776, 0.786] | 29.7 | 99.1 | 98.06 | ok |
| gdal-raster-rows | 30.32 | 0.795 [0.788, 0.801] | 30.3 | 99.2 | 98.13 | ok |
| xvec-feature | 924.82 | 24.342 [24.070, 24.421] | 924.7 | 441.2 | 428.36 | ok |
| xvec-raster | 250.29 | 6.553 [6.536, 6.623] | 250.3 | 442.9 | 428.12 | ok |
| exactextractr | 76.96 | 2.024 [1.976, 2.139] | 77.0 | 623.8 | 501.74 | ok |
| terra-latest-grid | 31.96 | 0.840 [0.833, 0.848] | 32.0 | 612.9 | 541.05 | ok |
| controlledburn-rs | 6.13 | 0.160 [0.159, 0.163] | 6.1 | 273.0 | 272.95 | ok |
| burnscars | 7.17 | 0.188 [0.185, 0.190] | 7.1 | 273.0 | 273.05 | ok |
| exactcover | 8.58 | 0.227 [0.223, 0.228] | 8.5 | 272.7 | 272.70 | ok |
| rasterix-feature | 270.57 | 7.113 [7.071, 7.159] | 270.6 | 475.5 | 432.09 | ok |
| rasterix-raster | 269.08 | 7.083 [7.013, 7.098] | 269.1 | 476.7 | 432.02 | ok |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 21.77 | — | 45.4 | 292.0 | 261.20 | ok |
| skarve-array-frame | 29.90 | 1.345 [1.208, 1.439] | 56.6 | 292.8 | 273.68 | ok |
| skarve-array-xr | 22.98 | 1.046 [1.008, 1.191] | 46.3 | 327.2 | 304.78 | ok |
| terrio | 33.26 | 1.519 [1.342, 1.571] | 118.4 | 166.2 | 145.81 | ok |
| exact-feature | 42.65 | 1.952 [1.703, 2.015] | 42.7 | 102.6 | 100.37 | ok |
| exact-raster | 36.57 | 1.666 [1.463, 1.728] | 36.6 | 103.7 | 100.28 | ok |
| exact-feature-array | 38.45 | 1.768 [1.553, 1.822] | 38.5 | 102.6 | 100.54 | ok |
| exact-raster-array | 36.55 | 1.676 [1.458, 1.716] | 36.5 | 103.7 | 100.59 | ok |
| gdal-feature | 23.16 | 1.069 [0.926, 1.094] | 23.2 | 98.7 | 98.25 | ok |
| gdal-raster | 23.92 | 1.094 [0.957, 1.119] | 23.9 | 99.6 | 98.19 | ok |
| gdal-feature-rows | 29.48 | 1.349 [1.181, 1.390] | 29.5 | 99.3 | 98.30 | ok |
| gdal-raster-rows | 30.23 | 1.388 [1.210, 1.428] | 30.2 | 99.2 | 98.22 | ok |
| xvec-feature | 926.95 | 42.413 [37.188, 43.651] | 926.9 | 441.2 | 428.38 | ok |
| xvec-raster | 249.18 | 11.454 [9.966, 11.759] | 249.2 | 442.9 | 428.04 | ok |
| exactextractr | 78.93 | 3.596 [3.103, 3.704] | 79.0 | 623.8 | 501.75 | ok |
| terra-latest-grid | 31.87 | 1.457 [1.281, 1.514] | 32.0 | 612.8 | 540.97 | ok |
| controlledburn-rs | 3.23 | 0.148 [0.136, 0.167] | 9.0 | 274.1 | 272.79 | ok |
| burnscars | 3.06 | 0.140 [0.123, 0.144] | 11.2 | 273.8 | 272.91 | ok |
| exactcover | 3.50 | 0.161 [0.140, 0.165] | 13.0 | 273.7 | 273.17 | ok |
| rasterix-feature | 270.44 | 12.354 [10.796, 12.744] | 270.4 | 476.8 | 431.98 | ok |
| rasterix-raster | 269.49 | 12.335 [10.850, 12.731] | 269.5 | 475.5 | 432.14 | ok |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 30.18 | — | 30.1 | 329.1 | 329.13 | ok |
| skarve-array-frame | 32.92 | 1.089 [1.077, 1.099] | 32.9 | 346.1 | 346.10 | ok |
| skarve-array-xr | 30.91 | 1.019 [1.010, 1.039] | 30.9 | 398.3 | 398.30 | ok |
| terrio | 78.64 | 2.596 [2.589, 2.630] | 78.6 | 237.7 | 178.30 | ok |
| exact-feature | 201.55 | 6.620 [6.548, 6.713] | 201.5 | 144.6 | 144.61 | ok |
| exact-raster | 150.11 | 4.974 [4.891, 5.193] | 150.0 | 166.7 | 144.32 | ok |
| exact-feature-array | 154.74 | 5.139 [5.093, 5.194] | 154.6 | 144.4 | 144.39 | ok |
| exact-raster-array | 147.33 | 4.882 [4.796, 5.003] | 147.3 | 144.6 | 144.63 | ok |
| gdal-feature | 20.19 | 0.667 [0.663, 0.678] | 20.2 | 144.6 | 144.55 | ok |
| gdal-raster | 54.39 | 1.800 [1.769, 1.811] | 54.4 | 189.6 | 144.39 | ok |
| gdal-feature-rows | 80.40 | 2.662 [2.611, 2.681] | 80.3 | 144.6 | 144.59 | ok |
| gdal-raster-rows | 110.01 | 3.612 [3.593, 3.662] | 110.0 | 195.3 | 144.67 | ok |
| xvec-feature | 6,228.82 | 206.306 [203.839, 207.373] | 6,228.2 | 477.5 | 467.18 | ok |
| xvec-raster | 175.06 | 5.766 [5.718, 5.846] | 175.0 | 499.5 | 467.29 | ok |
| exactextractr | 376.13 | 12.391 [12.236, 12.676] | 376.0 | 767.1 | 699.56 | ok |
| terra-latest-grid | 248.10 | 8.226 [8.169, 8.304] | 248.0 | 807.7 | 742.45 | ok |
| controlledburn-rs | 41.53 | 1.376 [1.353, 1.393] | 41.5 | 326.7 | 326.67 | ok |
| burnscars | 51.54 | 1.708 [1.685, 1.721] | 51.5 | 326.8 | 326.83 | ok |
| exactcover | 12.87 | 0.427 [0.422, 0.431] | 12.9 | 326.8 | 326.79 | ok |
| rasterix-feature | 382.25 | 12.599 [12.508, 12.769] | 382.3 | 788.7 | 470.41 | ok |
| rasterix-raster | 386.20 | 12.814 [12.579, 12.847] | 386.2 | 787.2 | 470.61 | ok |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 17.33 | — | 51.9 | 329.2 | 309.66 | ok |
| skarve-array-frame | 20.16 | 1.154 [1.115, 1.177] | 54.3 | 340.4 | 327.02 | ok |
| skarve-array-xr | 18.12 | 1.035 [0.994, 1.075] | 51.8 | 384.9 | 378.59 | ok |
| terrio | 38.72 | 2.195 [2.189, 2.279] | 119.9 | 227.9 | 184.88 | ok |
| exact-feature | 197.78 | 11.332 [11.082, 11.611] | 197.8 | 148.6 | 145.10 | ok |
| exact-raster | 152.46 | 8.779 [8.641, 8.949] | 152.5 | 188.7 | 145.09 | ok |
| exact-feature-array | 155.82 | 9.012 [8.769, 9.171] | 155.8 | 165.2 | 165.20 | ok |
| exact-raster-array | 154.20 | 8.829 [8.638, 9.035] | 154.2 | 165.1 | 165.06 | ok |
| gdal-feature | 20.31 | 1.174 [1.141, 1.189] | 20.3 | 144.1 | 141.73 | ok |
| gdal-raster | 55.09 | 3.179 [3.110, 3.226] | 55.1 | 211.4 | 141.49 | ok |
| gdal-feature-rows | 83.55 | 4.827 [4.718, 4.898] | 83.6 | 143.6 | 141.55 | ok |
| gdal-raster-rows | 111.91 | 6.478 [6.293, 6.588] | 111.9 | 218.7 | 141.64 | ok |
| xvec-feature | 6,231.83 | 359.640 [349.447, 364.380] | 6,231.5 | 480.8 | 473.02 | ok |
| xvec-raster | 172.49 | 9.967 [9.667, 10.143] | 172.5 | 500.5 | 473.07 | ok |
| exactextractr | 375.07 | 21.606 [21.261, 21.859] | 375.0 | 774.2 | 706.52 | ok |
| terra-latest-grid | 247.89 | 14.409 [14.064, 14.695] | 248.0 | 814.1 | 748.98 | ok |
| controlledburn-rs | 22.21 | 1.281 [1.241, 1.350] | 62.6 | 333.0 | 332.98 | ok |
| burnscars | 24.15 | 1.380 [1.355, 1.443] | 94.0 | 333.2 | 333.18 | ok |
| exactcover | 5.67 | 0.328 [0.321, 0.356] | 22.0 | 332.9 | 332.94 | ok |
| rasterix-feature | 380.63 | 21.959 [21.487, 22.375] | 380.6 | 788.6 | 476.54 | ok |
| rasterix-raster | 381.98 | 21.869 [21.669, 22.390] | 382.0 | 789.2 | 476.57 | ok |

## In-memory five-statistic requests · [decoded-five](../data/rc/public/decoded/measured/decoded-five)

Intel(R) Xeon(R) 6975P-C · Decoded raster and zones in memory · [driver](https://github.com/FlorentCf/skarve/commit/5d2d697cf69a5444c0b5ed6beba418beb9234ebb)

[Workflow 52092384118](https://github.com/FlorentCf/skarve/actions/runs/52092384118) · [Measured build and worker](../data/rc/public/decoded/receipt.json)

### coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 2.59 | — | 2.6 | 287.0 | 258.76 | ok |
| skarve-array-frame | 3.03 | 1.150 [1.091, 1.246] | 3.0 | 281.2 | 268.18 | ok |
| skarve-array-xr | 3.57 | 1.361 [1.333, 1.398] | 3.5 | 324.1 | 303.03 | ok |
| terrio | 2.73 | 1.058 [1.014, 1.086] | 2.7 | 144.5 | 128.64 | ok |
| exact-feature | 3.15 | 1.206 [1.188, 1.263] | 3.1 | 97.2 | 96.25 | ok |
| exact-raster | 3.01 | 1.149 [1.130, 1.199] | 3.0 | 97.4 | 96.27 | ok |
| exact-feature-array | 2.93 | 1.111 [1.071, 1.203] | 2.9 | 97.2 | 96.37 | ok |
| exact-raster-array | 2.82 | 1.077 [1.043, 1.145] | 2.8 | 97.3 | 96.39 | ok |
| gdal-feature | 2.56 | 0.990 [0.950, 1.032] | 2.6 | 94.9 | 92.75 | ok |
| gdal-raster | 2.70 | 1.043 [1.011, 1.108] | 2.7 | 95.6 | 92.55 | ok |
| gdal-feature-rows | 2.88 | 1.099 [1.065, 1.156] | 2.8 | 94.0 | 92.57 | ok |
| gdal-raster-rows | 2.97 | 1.152 [1.104, 1.196] | 3.0 | 94.9 | 92.52 | ok |
| xvec-feature | 26.40 | 10.060 [9.792, 10.628] | 26.4 | 431.3 | 421.04 | ok |
| xvec-raster | 18.28 | 6.960 [6.774, 7.362] | 18.3 | 432.0 | 421.07 | ok |
| exactextractr | 11.79 | 4.564 [4.463, 4.892] | 12.0 | 619.5 | 497.35 | ok |
| terra-latest-grid | 14.13 | 5.533 [5.218, 6.300] | 14.0 | 610.1 | 504.75 | ok |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 2.95 | — | 3.1 | 274.8 | 259.39 | ok |
| skarve-array-frame | 3.38 | 1.146 [1.088, 1.229] | 3.6 | 282.3 | 268.55 | ok |
| skarve-array-xr | 3.77 | 1.285 [1.219, 1.357] | 3.9 | 318.5 | 303.36 | ok |
| terrio | 2.31 | 0.809 [0.751, 0.839] | 4.0 | 145.9 | 132.91 | ok |
| exact-feature | 3.14 | 1.060 [1.019, 1.139] | 3.1 | 98.1 | 97.07 | ok |
| exact-raster | 3.07 | 1.064 [0.997, 1.118] | 3.1 | 98.1 | 96.99 | ok |
| exact-feature-array | 2.94 | 1.019 [0.971, 1.041] | 2.9 | 98.2 | 97.21 | ok |
| exact-raster-array | 2.86 | 0.985 [0.925, 1.032] | 2.9 | 98.1 | 97.28 | ok |
| gdal-feature | 2.69 | 0.911 [0.855, 0.988] | 2.7 | 95.6 | 93.45 | ok |
| gdal-raster | 2.79 | 0.940 [0.923, 1.017] | 2.8 | 96.5 | 93.38 | ok |
| gdal-feature-rows | 2.88 | 0.982 [0.942, 1.046] | 2.9 | 95.1 | 93.58 | ok |
| gdal-raster-rows | 3.01 | 1.030 [0.979, 1.083] | 3.0 | 95.8 | 93.42 | ok |
| xvec-feature | 26.72 | 8.815 [8.589, 9.803] | 26.7 | 431.6 | 421.65 | ok |
| xvec-raster | 18.75 | 6.507 [6.055, 6.832] | 18.8 | 431.8 | 421.32 | ok |
| exactextractr | 12.14 | 4.174 [3.966, 4.497] | 13.0 | 620.7 | 498.48 | ok |
| terra-latest-grid | 14.19 | 4.944 [4.686, 6.120] | 14.0 | 617.1 | 505.66 | ok |

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 5.74 | — | 5.7 | 313.1 | 303.23 | ok |
| skarve-array-frame | 5.93 | 1.032 [1.006, 1.075] | 5.9 | 317.2 | 317.21 | ok |
| skarve-array-xr | 8.59 | 1.495 [1.455, 1.570] | 8.5 | 367.6 | 365.83 | ok |
| terrio | 12.79 | 2.236 [2.194, 2.322] | 12.7 | 175.0 | 154.43 | ok |
| exact-feature | 30.93 | 5.428 [5.181, 5.658] | 30.8 | 128.5 | 128.52 | ok |
| exact-raster | 32.08 | 5.611 [5.459, 5.772] | 32.0 | 128.5 | 128.50 | ok |
| exact-feature-array | 28.64 | 4.985 [4.848, 5.097] | 28.6 | 132.3 | 132.27 | ok |
| exact-raster-array | 28.46 | 4.969 [4.783, 5.267] | 28.4 | 132.4 | 132.35 | ok |
| gdal-feature | 24.54 | 4.281 [4.045, 4.415] | 24.5 | 129.1 | 128.37 | ok |
| gdal-raster | 56.41 | 9.843 [9.474, 10.178] | 56.3 | 137.6 | 128.49 | ok |
| gdal-feature-rows | 30.56 | 5.309 [5.148, 5.484] | 30.5 | 128.5 | 128.53 | ok |
| gdal-raster-rows | 65.05 | 11.339 [10.913, 11.985] | 65.0 | 136.5 | 128.34 | ok |
| xvec-feature | 56.40 | 9.792 [9.619, 10.072] | 56.3 | 488.9 | 458.86 | ok |
| xvec-raster | 71.67 | 12.486 [12.149, 12.840] | 71.7 | 497.0 | 458.92 | ok |
| exactextractr | 134.33 | 23.401 [20.630, 27.017] | 135.0 | 902.2 | 899.64 | ok |
| terra-latest-grid | 315.85 | 55.338 [53.695, 62.518] | 316.0 | 951.0 | 951.01 | ok |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 4.98 | — | 10.0 | 305.7 | 303.99 | ok |
| skarve-array-frame | 5.03 | 1.030 [0.937, 1.063] | 10.0 | 318.2 | 318.18 | ok |
| skarve-array-xr | 7.08 | 1.430 [1.368, 1.509] | 14.9 | 367.5 | 366.44 | ok |
| terrio | 12.30 | 2.487 [2.368, 2.576] | 12.6 | 183.3 | 173.97 | ok |
| exact-feature | 30.28 | 6.081 [5.850, 6.309] | 30.3 | 138.1 | 133.83 | ok |
| exact-raster | 31.67 | 6.453 [6.147, 6.564] | 31.7 | 140.9 | 133.95 | ok |
| exact-feature-array | 28.15 | 5.664 [5.490, 5.930] | 28.1 | 138.2 | 136.52 | ok |
| exact-raster-array | 27.90 | 5.589 [5.474, 5.842] | 27.9 | 138.2 | 136.50 | ok |
| gdal-feature | 23.21 | 4.767 [4.519, 4.929] | 23.2 | 142.8 | 130.32 | ok |
| gdal-raster | 54.81 | 11.327 [10.621, 11.518] | 54.8 | 154.5 | 130.24 | ok |
| gdal-feature-rows | 29.49 | 5.948 [5.437, 6.159] | 29.5 | 141.8 | 130.24 | ok |
| gdal-raster-rows | 61.83 | 12.611 [11.977, 12.912] | 61.8 | 151.2 | 130.20 | ok |
| xvec-feature | 55.13 | 11.127 [10.820, 11.449] | 55.1 | 498.4 | 467.19 | ok |
| xvec-raster | 64.34 | 12.827 [12.530, 13.381] | 64.3 | 510.5 | 467.34 | ok |
| exactextractr | 125.75 | 25.253 [22.882, 28.115] | 126.0 | 902.5 | 887.74 | ok |
| terra-latest-grid | 312.50 | 64.962 [60.185, 70.830] | 312.0 | 939.3 | 939.30 | ok |

## R raster and stars on decoded catchments · [decoded-r](../data/rc/public/decoded/measured/decoded-r)

Intel(R) Xeon(R) 6975P-C · Decoded raster and zones in memory · [driver](https://github.com/FlorentCf/skarve/commit/5d2d697cf69a5444c0b5ed6beba418beb9234ebb)

[Workflow 52092384118](https://github.com/FlorentCf/skarve/actions/runs/52092384118) · [Measured build and worker](../data/rc/public/decoded/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 2.18 | — | 2.4 | 327.2 | 320.73 | ok |
| terrio | 0.49 | 0.224 [0.199, 0.240] | 0.5 | 188.0 | 188.05 | ok |
| exact-feature | 0.93 | 0.424 [0.368, 0.467] | 0.9 | 139.0 | 138.98 | ok |
| exact-raster | 3.07 | 1.451 [1.356, 1.482] | 3.1 | 138.3 | 138.32 | ok |
| gdal-feature | 0.93 | 0.446 [0.415, 0.483] | 0.9 | 138.8 | 138.81 | ok |
| gdal-raster | 27.88 | 12.863 [12.445, 13.310] | 27.9 | 167.1 | 138.91 | ok |
| exactextractr | 9.34 | 4.391 [4.177, 4.833] | 9.0 | 681.3 | 656.39 | ok |
| terra-latest-grid | 3.21 | 1.518 [1.452, 1.557] | 3.0 | 691.1 | 691.14 | ok |
| stars-exact | 662.20 | 299.667 [167.351, 306.777] | 662.0 | 1,046.7 | 689.30 | ok |
| raster-exact | 26.59 | 12.425 [11.430, 15.333] | 26.0 | 743.6 | 689.27 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 3.16 | — | 3.3 | 327.1 | 320.18 | ok |
| terrio | 4.73 | 1.526 [1.418, 1.578] | 5.0 | 190.3 | 187.75 | ok |
| exact-feature | 8.40 | 2.680 [2.534, 2.789] | 8.4 | 139.0 | 138.99 | ok |
| exact-raster | 10.35 | 3.213 [3.067, 3.448] | 10.4 | 139.0 | 138.99 | ok |
| gdal-feature | 7.91 | 2.445 [2.383, 2.600] | 7.9 | 138.9 | 138.93 | ok |
| gdal-raster | 32.92 | 10.394 [9.781, 10.525] | 32.9 | 172.0 | 138.89 | ok |
| exactextractr | 20.07 | 6.236 [6.125, 8.825] | 20.0 | 664.5 | 656.45 | ok |
| terra-latest-grid | 37.61 | 11.935 [11.348, 13.283] | 38.0 | 691.3 | 691.27 | ok |
| stars-exact | 655.87 | 203.085 [115.301, 211.289] | 656.0 | 1,046.7 | 689.38 | ok |
| raster-exact | 54.65 | 17.207 [15.659, 19.681] | 55.0 | 689.5 | 689.48 | ok |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 7.33 | — | 8.1 | 330.6 | 320.28 | ok |
| terrio | 18.07 | 2.453 [2.382, 2.513] | 30.7 | 191.8 | 191.82 | ok |
| exact-feature | 14.77 | 2.024 [1.948, 2.054] | 14.8 | 139.3 | 139.30 | ok |
| exact-raster | 16.25 | 2.234 [2.155, 2.308] | 16.3 | 139.3 | 139.35 | ok |
| gdal-feature | 14.17 | 1.929 [1.885, 1.972] | 14.2 | 139.4 | 139.39 | ok |
| gdal-raster | 34.51 | 4.680 [4.551, 4.810] | 34.5 | 167.9 | 139.39 | ok |
| exactextractr | 28.68 | 3.923 [3.819, 4.268] | 29.0 | 675.9 | 656.98 | ok |
| terra-latest-grid | 20.40 | 2.801 [2.630, 2.822] | 21.0 | 691.7 | 691.67 | ok |
| stars-exact | 3,350.29 | 451.168 [443.386, 463.858] | 3,343.0 | 2,474.1 | 689.65 | ok |
| raster-exact | 273.39 | 37.283 [35.710, 39.371] | 273.0 | 717.4 | 689.68 | ok |

## Build and query a COG, prefix or SKV from TIFF · [repeat-tiles](../data/rc/public/formats/measured/repeat-tiles)

AMD EPYC 9V74 80-Core Processor · Session total including construction · [driver](https://github.com/FlorentCf/skarve/commit/deb3c4d679e2245ba1c4ee65761f34a4c2206892)

[Workflow 52094257783](https://github.com/FlorentCf/skarve/actions/runs/52094257783) · [Measured build and worker](../data/rc/public/formats/receipt.json)

**Whole-session clock.** The median includes a new build on each prepared path. The verification column is a separate measurement after the last call. All readers start with the original TIFF. Through 1st includes construction when applicable. Visit cycles the same 25 stores two times, one per call. [Every prefix](../data/export/sessions.csv) is priced separately.

### three · 32 calls · Djibouti population within 3 km · 4 CPUs

WorldPop · Djibouti · 32 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 682.00 | — | 2.382 [2.043, 2.481] | 5.261 [5.157, 5.359] | 692.5 | 59.9 | — | 21.79 | — | ok |
| skarve-skv (P) | 286.67 | 0.420 [0.403, 0.489] | — | 2.217 [2.129, 2.524] | 457.0 | 101.5 | 236.98 | 239.02 | 13.48 | ok |
| exact-feature | 334.59 | 0.492 [0.486, 0.495] | 1.170 [1.011, 1.228] | 2.578 [2.553, 2.614] | 334.7 | 103.1 | — | 11.33 | — | ok |
| exact-raster | 560.55 | 0.823 [0.813, 0.832] | 1.970 [1.705, 2.052] | 4.337 [4.278, 4.367] | 1,658.1 | 147.4 | — | 18.10 | — | ok |
| gdal-feature | 336.04 | 0.493 [0.492, 0.495] | 1.179 [1.004, 1.232] | 2.595 [2.560, 2.640] | 336.1 | 102.0 | — | 11.45 | — | ok |
| gdal-raster | 1,382.08 | 2.032 [2.005, 2.045] | 4.808 [4.179, 5.061] | 10.587 [10.473, 10.946] | 4,018.9 | 187.2 | — | 44.17 | — | ok |
| gdal-feature-rows | 333.88 | 0.490 [0.488, 0.492] | 1.163 [0.998, 1.223] | 2.559 [2.522, 2.610] | 334.0 | 101.2 | — | 11.39 | — | ok |
| terrio | 285.12 | 0.419 [0.415, 0.421] | 0.995 [0.859, 1.041] | 2.203 [2.164, 2.220] | 342.4 | 88.7 | — | 9.33 | — | ok |
| cogzilla | 433.90 | 0.634 [0.631, 0.642] | 1.516 [1.296, 1.572] | 3.357 [3.300, 3.395] | 440.0 | 255.4 | — | 14.75 | — | ok |
| geos-grid | 384.40 | 0.565 [0.562, 0.569] | 1.341 [1.163, 1.402] | 2.956 [2.914, 3.031] | 1,131.4 | 81.4 | — | 10.85 | — | ok |
| prefix-direct | 334.29 | 0.491 [0.486, 0.497] | 1.165 [1.003, 1.220] | 2.583 [2.531, 2.604] | 334.4 | 265.4 | — | 11.89 | — | ok |
| prefix-map (P) | 143.96 | 0.211 [0.208, 0.212] | 0.498 [0.427, 0.525] | 1.106 [1.094, 1.122] | 218.5 | 435.8 | 65.92 | 69.58 | 63.75 | ok |
| skarve-cog (P) | 129.98 | 0.190 [0.187, 0.194] | 0.451 [0.396, 0.470] | — | 278.9 | 199.2 | 81.55 | 83.60 | 69.71 | ok |
| exact-feature-cog (P) | 186.84 | 0.274 [0.272, 0.275] | 0.654 [0.564, 0.675] | 1.431 [1.423, 1.464] | 341.9 | 205.2 | 95.55 | 99.14 | 129.60 | ok |
| exact-raster-cog (P) | 493.32 | 0.722 [0.709, 0.731] | 1.699 [1.476, 1.797] | 3.770 [3.725, 3.845] | 1,531.7 | 204.8 | 95.02 | 108.26 | 128.34 | ok |
| gdal-feature-cog (P) | 186.15 | 0.272 [0.271, 0.275] | 0.649 [0.562, 0.681] | 1.431 [1.417, 1.451] | 340.9 | 210.7 | 93.95 | 97.57 | 129.59 | ok |
| gdal-raster-cog (P) | 1,384.25 | 2.033 [2.004, 2.040] | 4.789 [4.120, 5.028] | 10.604 [10.507, 10.816] | 4,017.4 | 209.1 | 93.87 | 133.63 | 125.79 | ok |
| terrio-cog (P) | 153.98 | 0.225 [0.223, 0.227] | 0.540 [0.456, 0.558] | 1.178 [1.169, 1.212] | 351.2 | 227.5 | 81.97 | 87.13 | 68.48 | ok |
| cogzilla-cog (P) | 185.84 | 0.273 [0.270, 0.274] | 0.648 [0.560, 0.679] | 1.437 [1.415, 1.447] | 333.2 | 375.7 | 80.50 | 84.87 | 69.62 | ok |

### thirty · 128 calls · Djibouti population within 30 km · 4 CPUs

WorldPop · Djibouti · 128 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 9,536.55 | — | 11.935 [11.430, 12.146] | 16.100 [15.755, 16.369] | 9,584.3 | 71.3 | — | 74.05 | — | ok |
| skarve-skv (P) | 798.72 | 0.084 [0.082, 0.087] | — | 1.335 [1.318, 1.429] | 990.9 | 102.7 | 250.44 | 255.20 | 13.67 | ok |
| exact-feature | 2,925.39 | 0.307 [0.304, 0.308] | 3.634 [3.502, 3.740] | 4.930 [4.854, 5.005] | 5,804.9 | 134.8 | — | 23.30 | — | ok |
| exact-raster | 3,098.35 | 0.325 [0.323, 0.327] | 3.852 [3.694, 3.975] | 5.252 [5.142, 5.300] | 7,584.7 | 156.3 | — | 24.10 | — | ok |
| gdal-feature | 2,875.10 | 0.299 [0.298, 0.302] | 3.573 [3.418, 3.662] | 4.836 [4.754, 4.885] | 5,754.5 | 141.8 | — | 22.89 | — | ok |
| gdal-raster | 6,872.60 | 0.715 [0.710, 0.739] | 8.450 [8.155, 8.909] | 11.649 [11.379, 11.832] | 18,128.4 | 189.0 | — | 54.96 | — | ok |
| gdal-feature-rows | 2,876.51 | 0.301 [0.297, 0.303] | 3.572 [3.431, 3.673] | 4.806 [4.760, 4.928] | 5,772.2 | 140.7 | — | 23.23 | — | ok |
| terrio | 3,267.12 | 0.343 [0.330, 0.361] | 3.977 [3.836, 4.373] | 5.597 [5.170, 5.819] | 4,786.0 | 123.1 | — | 24.70 | — | ok |
| cogzilla | 5,456.39 | 0.571 [0.567, 0.575] | 6.748 [6.463, 6.986] | 9.200 [9.042, 9.342] | 8,940.2 | 350.1 | — | 42.22 | — | ok |
| geos-grid | 3,479.08 | 0.365 [0.363, 0.369] | 4.345 [4.221, 4.476] | 5.899 [5.746, 5.998] | 11,161.0 | 146.5 | — | 24.33 | — | ok |
| prefix-direct | 3,129.87 | 0.327 [0.326, 0.331] | 3.878 [3.739, 4.017] | 5.293 [5.183, 5.324] | 5,967.1 | 304.5 | — | 24.94 | — | ok |
| prefix-map (P) | 392.49 | 0.041 [0.041, 0.042] | 0.490 [0.477, 0.505] | 0.669 [0.648, 0.677] | 463.8 | 435.7 | 66.07 | 69.95 | 64.50 | ok |
| skarve-cog (P) | 589.75 | 0.062 [0.061, 0.063] | 0.749 [0.700, 0.759] | — | 771.6 | 206.0 | 81.82 | 86.29 | 71.70 | ok |
| exact-feature-cog (P) | 1,428.89 | 0.150 [0.147, 0.152] | 1.788 [1.719, 1.837] | 2.407 [2.390, 2.460] | 2,012.0 | 209.7 | 97.01 | 108.08 | 129.60 | ok |
| exact-raster-cog (P) | 2,551.88 | 0.268 [0.265, 0.271] | 3.164 [3.029, 3.295] | 4.325 [4.270, 4.350] | 6,240.2 | 207.6 | 94.37 | 113.76 | 129.28 | ok |
| gdal-feature-cog (P) | 1,327.75 | 0.139 [0.135, 0.144] | 1.610 [1.582, 1.738] | 2.253 [2.199, 2.282] | 1,956.3 | 206.1 | 94.86 | 104.91 | 123.29 | ok |
| gdal-raster-cog (P) | 6,082.03 | 0.637 [0.634, 0.642] | 7.529 [7.220, 7.797] | 10.289 [10.006, 10.386] | 16,117.8 | 213.9 | 91.99 | 137.01 | 127.74 | ok |
| terrio-cog (P) | 1,171.03 | 0.123 [0.121, 0.126] | 1.437 [1.371, 1.532] | 1.999 [1.919, 2.031] | 1,950.5 | 239.3 | 82.00 | 92.56 | 70.59 | ok |
| cogzilla-cog (P) | 2,512.94 | 0.263 [0.262, 0.266] | 3.077 [3.032, 3.236] | 4.268 [4.194, 4.292] | 3,049.8 | 391.0 | 80.60 | 99.79 | 69.29 | ok |

### drive · 16 calls · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 192 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,265.51 | — | 3.096 [2.889, 3.178] | 5.094 [5.041, 5.139] | 1,271.1 | 72.2 | — | 78.49 | — | ok |
| skarve-skv (P) | 411.92 | 0.323 [0.315, 0.346] | — | 1.656 [1.594, 1.696] | 590.0 | 103.6 | 232.92 | 244.48 | 13.48 | ok |
| exact-feature | 780.08 | 0.616 [0.614, 0.621] | 1.903 [1.813, 1.967] | 3.151 [3.079, 3.163] | 780.8 | 122.3 | — | 49.03 | — | ok |
| exact-raster | 506.08 | 0.400 [0.398, 0.404] | 1.232 [1.153, 1.276] | 2.038 [2.002, 2.057] | 1,073.9 | 148.4 | — | 31.86 | — | ok |
| gdal-feature | 687.40 | 0.542 [0.538, 0.549] | 1.676 [1.591, 1.724] | 2.752 [2.701, 2.786] | 688.4 | 125.0 | — | 43.39 | — | ok |
| gdal-raster | 909.02 | 0.719 [0.711, 0.725] | 2.212 [2.093, 2.286] | 3.656 [3.578, 3.695] | 2,210.3 | 183.8 | — | 57.38 | — | ok |
| gdal-feature-rows | 691.16 | 0.545 [0.542, 0.547] | 1.687 [1.591, 1.726] | 2.777 [2.734, 2.791] | 692.2 | 121.5 | — | 43.45 | — | ok |
| terrio | 705.46 | 0.554 [0.551, 0.577] | 1.742 [1.582, 1.817] | 2.834 [2.781, 2.945] | 1,118.9 | 126.8 | — | 41.67 | — | ok |
| cogzilla | 1,281.68 | 1.018 [1.009, 1.021] | 3.146 [2.965, 3.234] | 5.169 [5.064, 5.209] | 1,285.9 | 266.3 | — | 80.83 | — | ok |
| geos-grid | 428.35 | 0.340 [0.336, 0.342] | 1.056 [0.986, 1.074] | 1.722 [1.710, 1.743] | 1,365.1 | 116.5 | — | 23.85 | — | ok |
| prefix-direct | 436.58 | 0.344 [0.338, 0.348] | 1.070 [1.015, 1.096] | 1.738 [1.724, 1.758] | 797.0 | 310.5 | — | 27.77 | — | ok |
| prefix-map (P) | 147.56 | 0.116 [0.114, 0.120] | 0.358 [0.340, 0.366] | 0.588 [0.576, 0.611] | 219.7 | 436.5 | 68.18 | 76.37 | 64.79 | ok |
| skarve-cog (P) | 248.38 | 0.196 [0.195, 0.198] | 0.604 [0.590, 0.627] | — | 405.5 | 205.1 | 81.66 | 92.89 | 70.65 | ok |
| exact-feature-cog (P) | 433.18 | 0.340 [0.339, 0.343] | 1.053 [1.004, 1.089] | 1.734 [1.713, 1.748] | 630.4 | 209.6 | 95.26 | 117.06 | 128.10 | ok |
| exact-raster-cog (P) | 523.74 | 0.414 [0.406, 0.418] | 1.274 [1.207, 1.313] | 2.099 [2.046, 2.128] | 1,123.6 | 206.5 | 95.89 | 123.22 | 129.21 | ok |
| gdal-feature-cog (P) | 424.24 | 0.335 [0.330, 0.339] | 1.035 [0.985, 1.059] | 1.700 [1.680, 1.714] | 624.0 | 207.8 | 89.17 | 110.41 | 127.34 | ok |
| gdal-raster-cog (P) | 953.14 | 0.755 [0.748, 0.760] | 2.303 [2.169, 2.417] | 3.842 [3.781, 3.854] | 2,336.8 | 208.4 | 90.28 | 143.18 | 125.05 | ok |
| terrio-cog (P) | 494.11 | 0.390 [0.388, 0.396] | 1.223 [1.144, 1.238] | 1.986 [1.963, 2.015] | 982.2 | 246.6 | 81.56 | 110.55 | 68.74 | ok |
| cogzilla-cog (P) | 898.52 | 0.711 [0.708, 0.716] | 2.212 [2.069, 2.257] | 3.613 [3.584, 3.665] | 1,110.1 | 378.1 | 80.53 | 132.86 | 67.60 | ok |

### retail · 12 calls · 256 overlapping proxy store catchments · 4 CPUs

WorldPop · Djibouti · 3,072 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 752.67 | — | 1.392 [1.351, 1.403] | 1.955 [1.904, 2.001] | 2,137.6 | 102.8 | — | 62.12 | — | ok |
| skarve-skv (P) | 542.89 | 0.718 [0.713, 0.740] | — | 1.427 [1.375, 1.444] | 892.7 | 104.6 | 225.64 | 252.21 | 13.40 | ok |
| exact-feature | 1,234.43 | 1.646 [1.624, 1.702] | 2.274 [2.223, 2.365] | 3.238 [3.198, 3.272] | 1,237.4 | 164.1 | — | 103.43 | — | ok |
| exact-raster | 885.63 | 1.184 [1.162, 1.193] | 1.638 [1.610, 1.650] | 2.315 [2.267, 2.346] | 1,309.7 | 166.5 | — | 73.88 | — | ok |
| gdal-feature | 1,086.14 | 1.438 [1.430, 1.452] | 1.999 [1.970, 2.011] | 2.846 [2.765, 2.864] | 1,091.0 | 164.9 | — | 90.89 | — | ok |
| gdal-raster | 1,043.07 | 1.387 [1.364, 1.399] | 1.931 [1.892, 1.948] | 2.721 [2.677, 2.758] | 2,034.7 | 185.1 | — | 87.16 | — | ok |
| gdal-feature-rows | 1,122.70 | 1.490 [1.477, 1.512] | 2.064 [2.031, 2.099] | 2.940 [2.894, 2.952] | 1,127.3 | 160.2 | — | 93.70 | — | ok |
| terrio | 463.70 | 0.608 [0.587, 0.640] | 0.853 [0.805, 0.879] | 1.191 [1.151, 1.245] | 1,187.2 | 152.3 | — | 35.50 | — | ok |
| cogzilla | 2,464.30 | 3.272 [3.250, 3.303] | 4.548 [4.468, 4.586] | 6.471 [6.322, 6.502] | 2,467.4 | 279.2 | — | 205.47 | — | ok |
| geos-grid | 551.51 | 0.735 [0.727, 0.745] | 1.020 [1.003, 1.029] | 1.436 [1.412, 1.464] | 1,812.6 | 172.9 | — | 43.15 | — | ok |
| prefix-direct | 714.08 | 0.949 [0.935, 0.958] | 1.315 [1.286, 1.333] | 1.862 [1.821, 1.891] | 1,204.7 | 425.1 | — | 59.19 | — | ok |
| prefix-map (P) | 200.72 | 0.268 [0.264, 0.273] | 0.369 [0.361, 0.381] | 0.524 [0.518, 0.544] | 275.8 | 440.9 | 65.09 | 84.63 | 64.18 | ok |
| skarve-cog (P) | 381.86 | 0.512 [0.500, 0.525] | 0.701 [0.693, 0.728] | — | 690.4 | 249.4 | 81.27 | 106.78 | 70.49 | ok |
| exact-feature-cog (P) | 1,219.41 | 1.616 [1.600, 1.647] | 2.240 [2.217, 2.280] | 3.186 [3.140, 3.204] | 1,431.1 | 216.2 | 90.49 | 186.30 | 123.07 | ok |
| exact-raster-cog (P) | 913.79 | 1.217 [1.197, 1.225] | 1.690 [1.658, 1.700] | 2.385 [2.340, 2.417] | 1,402.1 | 209.3 | 89.23 | 158.46 | 116.14 | ok |
| gdal-feature-cog (P) | 1,007.95 | 1.342 [1.316, 1.351] | 1.861 [1.824, 1.879] | 2.634 [2.585, 2.666] | 1,227.3 | 220.2 | 95.16 | 171.40 | 126.18 | ok |
| gdal-raster-cog (P) | 1,109.07 | 1.471 [1.457, 1.477] | 2.045 [2.009, 2.051] | 2.900 [2.816, 2.925] | 2,169.0 | 208.1 | 93.09 | 176.70 | 124.67 | ok |
| terrio-cog (P) | 445.44 | 0.593 [0.582, 0.604] | 0.824 [0.806, 0.832] | 1.170 [1.129, 1.186] | 1,411.3 | 297.4 | 81.07 | 112.24 | 68.20 | ok |
| cogzilla-cog (P) | 2,300.80 | 3.059 [3.032, 3.087] | 4.229 [4.176, 4.298] | 6.037 [5.908, 6.066] | 2,548.5 | 395.8 | 80.23 | 265.74 | 67.22 | ok |

### visit · 50 calls · 25 successive store queries · 4 CPUs

WorldPop · Djibouti · 50 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,193.60 | — | 3.823 [3.756, 3.860] | 7.195 [7.152, 7.226] | 1,209.4 | 66.5 | — | 21.74 | — | ok |
| skarve-skv (P) | 312.42 | 0.262 [0.259, 0.266] | — | 1.880 [1.849, 1.916] | 499.4 | 102.6 | 225.98 | 228.05 | 13.25 | ok |
| exact-feature | 539.86 | 0.453 [0.451, 0.458] | 1.742 [1.685, 1.759] | 3.250 [3.228, 3.275] | 573.9 | 129.8 | — | 11.42 | — | ok |
| exact-raster | 892.03 | 0.749 [0.741, 0.757] | 2.855 [2.781, 2.891] | 5.388 [5.328, 5.437] | 2,592.2 | 147.4 | — | 18.33 | — | ok |
| gdal-feature | 544.02 | 0.456 [0.453, 0.460] | 1.740 [1.711, 1.772] | 3.286 [3.265, 3.298] | 578.3 | 133.1 | — | 11.56 | — | ok |
| gdal-raster | 2,168.43 | 1.815 [1.806, 1.825] | 6.973 [6.784, 7.008] | 13.089 [12.950, 13.123] | 6,309.0 | 187.5 | — | 44.56 | — | ok |
| gdal-feature-rows | 540.05 | 0.452 [0.450, 0.455] | 1.729 [1.699, 1.750] | 3.255 [3.227, 3.276] | 574.9 | 128.7 | — | 11.41 | — | ok |
| terrio | 450.02 | 0.379 [0.368, 0.388] | 1.432 [1.380, 1.480] | 2.711 [2.644, 2.789] | 568.5 | 116.8 | — | 9.96 | — | ok |
| cogzilla | 603.81 | 0.505 [0.502, 0.510] | 1.923 [1.891, 1.953] | 3.646 [3.594, 3.663] | 658.4 | 328.0 | — | 12.64 | — | ok |
| geos-grid | 631.43 | 0.526 [0.524, 0.534] | 2.007 [1.974, 2.057] | 3.801 [3.772, 3.827] | 1,841.4 | 123.1 | — | 10.85 | — | ok |
| prefix-direct | 541.23 | 0.453 [0.452, 0.455] | 1.737 [1.697, 1.756] | 3.261 [3.218, 3.278] | 573.6 | 293.2 | — | 11.99 | — | ok |
| prefix-map (P) | 187.41 | 0.156 [0.156, 0.158] | 0.599 [0.589, 0.604] | 1.121 [1.108, 1.146] | 261.0 | 435.3 | 65.73 | 69.37 | 63.81 | ok |
| skarve-cog (P) | 165.81 | 0.139 [0.138, 0.140] | 0.532 [0.522, 0.541] | — | 322.0 | 198.0 | 81.01 | 83.08 | 70.37 | ok |
| exact-feature-cog (P) | 245.82 | 0.206 [0.204, 0.208] | 0.792 [0.765, 0.798] | 1.479 [1.442, 1.490] | 406.6 | 208.2 | 96.41 | 99.98 | 129.00 | ok |
| exact-raster-cog (P) | 713.42 | 0.598 [0.593, 0.604] | 2.283 [2.270, 2.307] | 4.284 [4.239, 4.336] | 2,253.9 | 205.2 | 90.00 | 104.24 | 125.85 | ok |
| gdal-feature-cog (P) | 246.41 | 0.206 [0.204, 0.208] | 0.784 [0.773, 0.794] | 1.489 [1.445, 1.496] | 408.9 | 207.1 | 95.78 | 99.36 | 129.04 | ok |
| gdal-raster-cog (P) | 2,120.98 | 1.777 [1.759, 1.793] | 6.796 [6.606, 6.898] | 12.757 [12.655, 12.814] | 6,147.5 | 208.9 | 97.77 | 138.70 | 128.42 | ok |
| terrio-cog (P) | 196.18 | 0.165 [0.162, 0.167] | 0.624 [0.617, 0.639] | 1.179 [1.160, 1.199] | 429.8 | 228.5 | 81.56 | 86.71 | 69.49 | ok |
| cogzilla-cog (P) | 255.62 | 0.215 [0.212, 0.216] | 0.820 [0.798, 0.828] | 1.545 [1.529, 1.554] | 410.7 | 370.5 | 80.94 | 85.32 | 70.06 | ok |

## Build and query a prefix or SKV from existing COG · [repeat-owned](../data/rc/public/formats/measured/repeat-owned)

AMD EPYC 9V74 80-Core Processor · Session total including construction · [driver](https://github.com/FlorentCf/skarve/commit/deb3c4d679e2245ba1c4ee65761f34a4c2206892)

[Workflow 52094257783](https://github.com/FlorentCf/skarve/actions/runs/52094257783) · [Measured build and worker](../data/rc/public/formats/receipt.json)

**Whole-session clock.** The median includes a new build on each prepared path. The verification column is a separate measurement after the last call. All readers start with the existing COG. Through 1st includes construction when applicable. Visit cycles the same 25 stores two times, one per call. [Every prefix](../data/export/sessions.csv) is priced separately.

### three · 32 calls · Djibouti population within 3 km · 4 CPUs

WorldPop · Djibouti COG · 32 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.01 | — | 0.214 [0.211, 0.228] | 57.9 | 54.1 | — | 2.05 | — | ok |
| skarve-skv (P) | 222.80 | 4.672 [4.380, 4.730] | — | 406.7 | 77.8 | 174.57 | 176.51 | 15.78 | ok |
| exact-feature | 89.54 | 1.869 [1.843, 1.890] | 0.401 [0.399, 0.419] | 89.6 | 97.2 | — | 3.57 | — | ok |
| exact-raster | 395.65 | 8.242 [8.181, 8.323] | 1.773 [1.746, 1.839] | 1,276.0 | 115.3 | — | 13.14 | — | ok |
| gdal-feature | 90.95 | 1.898 [1.876, 1.923] | 0.409 [0.403, 0.423] | 91.0 | 96.1 | — | 3.63 | — | ok |
| gdal-raster | 1,122.48 | 23.430 [23.131, 23.776] | 5.034 [4.981, 5.311] | 3,413.5 | 155.4 | — | 35.43 | — | ok |
| gdal-feature-rows | 89.67 | 1.878 [1.836, 1.891] | 0.403 [0.398, 0.417] | 89.8 | 94.9 | — | 3.55 | — | ok |
| terrio | 70.72 | 1.471 [1.455, 1.487] | 0.315 [0.313, 0.330] | 125.9 | 77.6 | — | 2.52 | — | ok |
| cogzilla | 106.28 | 2.218 [2.189, 2.242] | 0.479 [0.470, 0.497] | 111.9 | 246.2 | — | 4.48 | — | ok |
| geos-grid | 97.37 | 2.037 [2.002, 2.103] | 0.436 [0.431, 0.460] | 380.3 | 75.4 | — | 3.07 | — | ok |
| prefix-direct | 104.40 | 2.186 [2.143, 2.200] | 0.467 [0.464, 0.487] | 104.5 | 259.3 | — | 4.64 | — | ok |
| prefix-map (P) | 135.28 | 2.817 [2.798, 2.846] | 0.608 [0.601, 0.631] | 197.9 | 403.5 | 57.59 | 61.23 | 56.48 | ok |

### thirty · 128 calls · Djibouti population within 30 km · 4 CPUs

WorldPop · Djibouti COG · 128 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 706.62 | — | 0.989 [0.960, 0.999] | 749.3 | 57.2 | — | 6.02 | — | ok |
| skarve-skv (P) | 717.00 | 1.011 [1.001, 1.042] | — | 935.5 | 79.9 | 167.21 | 171.94 | 15.86 | ok |
| exact-feature | 1,313.52 | 1.852 [1.832, 1.914] | 1.832 [1.783, 1.858] | 1,744.5 | 115.5 | — | 11.06 | — | ok |
| exact-raster | 2,443.68 | 3.441 [3.396, 3.505] | 3.403 [3.304, 3.450] | 5,970.5 | 121.6 | — | 19.60 | — | ok |
| gdal-feature | 1,201.90 | 1.720 [1.678, 1.761] | 1.666 [1.650, 1.726] | 1,669.0 | 117.8 | — | 10.56 | — | ok |
| gdal-raster | 5,905.31 | 8.286 [8.112, 8.481] | 8.047 [7.892, 8.364] | 15,856.4 | 157.3 | — | 46.45 | — | ok |
| gdal-feature-rows | 1,205.76 | 1.722 [1.677, 1.752] | 1.670 [1.633, 1.745] | 1,680.2 | 116.7 | — | 10.29 | — | ok |
| terrio | 1,106.21 | 1.569 [1.539, 1.585] | 1.547 [1.521, 1.562] | 1,736.4 | 95.1 | — | 9.12 | — | ok |
| cogzilla | 3,335.03 | 4.702 [4.674, 4.762] | 4.654 [4.569, 4.700] | 3,730.2 | 284.0 | — | 26.38 | — | ok |
| geos-grid | 1,832.22 | 2.618 [2.583, 2.641] | 2.556 [2.504, 2.616] | 7,208.1 | 120.9 | — | 12.08 | — | ok |
| prefix-direct | 1,538.85 | 2.179 [2.129, 2.315] | 2.127 [2.088, 2.237] | 2,232.5 | 280.2 | — | 13.49 | — | ok |
| prefix-map (P) | 383.29 | 0.543 [0.539, 0.554] | 0.534 [0.528, 0.540] | 447.1 | 403.9 | 59.09 | 63.06 | 55.59 | ok |

### drive · 16 calls · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti COG · 192 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 204.18 | — | 0.563 [0.470, 0.588] | 222.9 | 59.7 | — | 13.05 | — | ok |
| skarve-skv (P) | 362.63 | 1.777 [1.700, 2.130] | — | 555.6 | 78.1 | 171.39 | 183.59 | 16.14 | ok |
| exact-feature | 339.75 | 1.687 [1.625, 1.721] | 0.946 [0.801, 0.972] | 385.2 | 110.0 | — | 22.03 | — | ok |
| exact-raster | 431.16 | 2.117 [2.077, 2.162] | 1.188 [1.022, 1.221] | 877.9 | 117.2 | — | 27.19 | — | ok |
| gdal-feature | 348.52 | 1.726 [1.650, 1.752] | 0.962 [0.812, 0.979] | 392.8 | 108.8 | — | 22.37 | — | ok |
| gdal-raster | 777.40 | 3.818 [3.737, 3.911] | 2.167 [1.821, 2.216] | 1,915.2 | 151.9 | — | 49.18 | — | ok |
| gdal-feature-rows | 359.42 | 1.772 [1.713, 1.797] | 0.991 [0.843, 1.011] | 404.3 | 106.6 | — | 22.98 | — | ok |
| terrio | 414.13 | 2.043 [2.006, 2.074] | 1.164 [0.974, 1.173] | 758.7 | 101.6 | — | 26.03 | — | ok |
| cogzilla | 824.43 | 4.055 [3.987, 4.154] | 2.300 [1.940, 2.343] | 894.7 | 254.1 | — | 52.08 | — | ok |
| geos-grid | 242.00 | 1.192 [1.167, 1.246] | 0.673 [0.565, 0.704] | 915.1 | 98.2 | — | 12.79 | — | ok |
| prefix-direct | 272.92 | 1.332 [1.258, 1.366] | 0.740 [0.625, 0.768] | 416.7 | 287.4 | — | 17.20 | — | ok |
| prefix-map (P) | 145.66 | 0.694 [0.679, 0.727] | 0.388 [0.328, 0.422] | 209.5 | 405.1 | 59.14 | 67.47 | 57.21 | ok |

### retail · 12 calls · 256 overlapping proxy store catchments · 4 CPUs

WorldPop · Djibouti COG · 3,072 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 349.99 | — | 0.727 [0.641, 0.733] | 535.9 | 74.7 | — | 29.90 | — | ok |
| skarve-skv (P) | 486.59 | 1.375 [1.365, 1.559] | — | 848.1 | 80.5 | 164.69 | 192.01 | 16.45 | ok |
| exact-feature | 1,174.46 | 3.358 [3.297, 3.383] | 2.402 [2.168, 2.456] | 1,236.2 | 120.3 | — | 97.97 | — | ok |
| exact-raster | 834.50 | 2.368 [2.350, 2.387] | 1.715 [1.511, 1.748] | 1,166.2 | 133.1 | — | 69.43 | — | ok |
| gdal-feature | 912.67 | 2.590 [2.571, 2.621] | 1.879 [1.649, 1.897] | 980.4 | 122.2 | — | 76.33 | — | ok |
| gdal-raster | 950.45 | 2.711 [2.668, 2.744] | 1.961 [1.711, 1.995] | 1,790.3 | 157.3 | — | 79.36 | — | ok |
| gdal-feature-rows | 979.10 | 2.796 [2.753, 2.814] | 2.016 [1.787, 2.050] | 1,048.6 | 118.8 | — | 81.45 | — | ok |
| terrio | 371.96 | 1.066 [1.047, 1.073] | 0.773 [0.672, 0.783] | 1,211.1 | 160.5 | — | 31.34 | — | ok |
| cogzilla | 2,235.49 | 6.376 [6.292, 6.413] | 4.594 [4.088, 4.673] | 2,346.4 | 272.3 | — | 186.78 | — | ok |
| geos-grid | 505.46 | 1.439 [1.421, 1.452] | 1.037 [0.924, 1.055] | 1,735.4 | 155.6 | — | 39.91 | — | ok |
| prefix-direct | 702.07 | 2.001 [1.971, 2.016] | 1.441 [1.286, 1.463] | 1,191.9 | 399.7 | — | 59.08 | — | ok |
| prefix-map (P) | 202.07 | 0.574 [0.568, 0.595] | 0.416 [0.369, 0.424] | 264.3 | 409.1 | 59.27 | 78.92 | 56.24 | ok |

### visit · 50 calls · 25 successive store queries · 4 CPUs

WorldPop · Djibouti COG · 50 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.58 | — | 0.349 [0.256, 0.359] | 105.7 | 54.7 | — | 2.07 | — | ok |
| skarve-skv (P) | 264.49 | 2.862 [2.782, 3.906] | — | 450.3 | 78.1 | 174.84 | 176.80 | 16.21 | ok |
| exact-feature | 149.67 | 1.668 [1.644, 1.690] | 0.583 [0.425, 0.594] | 157.0 | 99.4 | — | 3.65 | — | ok |
| exact-raster | 640.93 | 7.079 [7.042, 7.170] | 2.460 [1.812, 2.559] | 2,037.8 | 115.8 | — | 13.45 | — | ok |
| gdal-feature | 152.32 | 1.695 [1.688, 1.705] | 0.590 [0.429, 0.607] | 158.3 | 98.6 | — | 3.73 | — | ok |
| gdal-raster | 1,749.07 | 19.469 [19.015, 19.601] | 6.638 [4.868, 7.004] | 5,323.3 | 155.2 | — | 35.78 | — | ok |
| gdal-feature-rows | 148.65 | 1.657 [1.645, 1.674] | 0.574 [0.421, 0.598] | 154.8 | 98.6 | — | 3.60 | — | ok |
| terrio | 114.04 | 1.270 [1.245, 1.286] | 0.436 [0.327, 0.460] | 207.7 | 79.7 | — | 2.52 | — | ok |
| cogzilla | 177.72 | 1.982 [1.951, 2.019] | 0.692 [0.507, 0.706] | 192.7 | 250.1 | — | 4.48 | — | ok |
| geos-grid | 167.61 | 1.874 [1.835, 1.897] | 0.638 [0.466, 0.673] | 661.7 | 79.8 | — | 3.08 | — | ok |
| prefix-direct | 171.05 | 1.901 [1.894, 1.918] | 0.650 [0.487, 0.680] | 177.6 | 261.3 | — | 4.70 | — | ok |
| prefix-map (P) | 180.69 | 2.020 [1.985, 2.044] | 0.701 [0.532, 0.719] | 241.6 | 403.7 | 58.68 | 62.31 | 56.06 | ok |

## Four-way GDAL and exactextract Python reader pools · [batch-readers-63efb72](../data/rc/measured/batch-readers-63efb72)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/cda7cb6e4a5ade48dff5a2925cc38388aa398895)

Each pool opens files afresh on four workers. Startup is separate. CPU includes all workers. For multiple processes the memory bound sums the coordinator and worker high-water marks. Peaks may occur at different times and include shared pages. Leave single-process RSS blank.

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Pool setup ms | Pool bound MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 119.16 | — | 5.193 [4.777, 6.076] | 113.4 | 59.1 | 11.34 | — | — | ok |
| skarve-skv (P) | 21.86 | 0.193 [0.165, 0.209] | — | 18.8 | 44.2 | 11.34 | — | — | ok |
| terrio | 68.92 | 0.620 [0.507, 0.713] | 3.153 [2.630, 4.070] | 102.4 | 104.3 | 23.11 | — | — | ok |
| exact-feature | 86.51 | 0.731 [0.706, 0.885] | 3.798 [3.532, 5.377] | 84.0 | 104.5 | 68.09 | — | — | ok |
| exact-raster | 58.45 | 0.524 [0.441, 0.671] | 2.725 [2.395, 3.322] | 125.8 | 123.4 | 67.59 | — | — | ok |
| gdal-feature | 78.60 | 0.703 [0.652, 0.825] | 3.562 [3.384, 4.220] | 78.5 | 106.2 | 63.88 | — | — | ok |
| gdal-raster | 101.17 | 0.876 [0.831, 1.124] | 4.738 [4.094, 5.714] | 236.4 | 160.9 | 64.77 | — | — | ok |
| exact-feature-threads | 87.86 | 0.802 [0.694, 0.880] | 4.182 [3.634, 4.904] | 223.7 | 134.3 | 69.51 | 166.61 | — | ok |
| exact-raster-threads | 157.23 | 1.424 [1.242, 1.650] | 7.549 [5.755, 9.106] | 473.9 | 252.8 | 69.95 | 205.76 | — | ok |
| gdal-feature-threads | 90.29 | 0.766 [0.735, 0.865] | 4.253 [3.795, 4.934] | 237.5 | 121.7 | 66.88 | 101.86 | — | ok |
| gdal-raster-threads | 203.06 | 1.743 [1.564, 1.994] | 9.325 [7.784, 12.290] | 633.1 | 417.3 | 66.70 | 106.93 | — | ok |
| exact-feature-processes | 84.75 | 0.759 [0.700, 0.884] | 3.758 [3.551, 4.585] | 231.0 | — | — | 468.98 | 392.45 | ok |
| exact-raster-processes | 149.14 | 1.182 [1.126, 1.533] | 6.844 [5.951, 8.124] | 455.6 | — | — | 530.59 | 514.15 | ok |
| gdal-feature-processes | 79.73 | 0.697 [0.619, 0.784] | 3.659 [3.128, 4.266] | 223.3 | — | — | 344.41 | 391.36 | ok |
| gdal-raster-processes | 230.02 | 2.142 [1.704, 2.438] | 11.630 [8.847, 14.707] | 769.8 | — | — | 347.57 | 653.24 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 343.33 | 8.50 | skarve | 4 | 4 | 826.31 |
| skarve-skv | 343.33 | 8.50 | exact-raster | 10 | 10 | 119.06 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Pool setup ms | Pool bound MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.46 | — | 0.991 [0.955, 1.035] | 74.1 | 52.3 | 11.34 | — | — | ok |
| skarve-skv (P) | 35.09 | 1.009 [0.966, 1.048] | — | 71.8 | 52.4 | 11.34 | — | — | ok |
| terrio | 64.19 | 1.835 [1.659, 1.919] | 1.732 [1.717, 2.024] | 185.3 | 95.6 | 26.41 | — | — | ok |
| exact-feature | 81.13 | 2.285 [2.167, 2.407] | 2.306 [2.184, 2.490] | 81.1 | 82.1 | 66.95 | — | — | ok |
| exact-raster | 59.41 | 1.692 [1.625, 1.903] | 1.728 [1.610, 1.887] | 59.4 | 85.1 | 67.63 | — | — | ok |
| gdal-feature | 41.26 | 1.170 [1.120, 1.287] | 1.178 [1.075, 1.362] | 41.3 | 79.6 | 64.34 | — | — | ok |
| gdal-raster | 40.73 | 1.151 [1.097, 1.207] | 1.164 [1.097, 1.193] | 40.7 | 82.6 | 64.10 | — | — | ok |
| exact-feature-threads | 345.04 | 9.631 [7.148, 10.471] | 9.500 [6.722, 10.230] | 446.7 | 89.6 | 69.60 | 237.57 | — | ok |
| exact-raster-threads | 278.32 | 7.701 [5.796, 8.136] | 6.787 [4.670, 8.284] | 373.3 | 94.4 | 70.51 | 115.77 | — | ok |
| gdal-feature-threads | 35.28 | 0.992 [0.934, 1.128] | 0.967 [0.921, 1.115] | 103.0 | 86.7 | 66.84 | 234.95 | — | ok |
| gdal-raster-threads | 34.88 | 1.011 [0.938, 1.089] | 0.999 [0.968, 1.086] | 104.7 | 91.8 | 66.74 | 107.21 | — | ok |
| exact-feature-processes | 45.08 | 1.264 [1.193, 1.471] | 1.237 [1.170, 1.454] | 163.5 | — | — | 334.22 | 343.23 | ok |
| exact-raster-processes | 37.14 | 1.051 [0.954, 1.293] | 1.014 [0.974, 1.264] | 129.7 | — | — | 489.15 | 347.68 | ok |
| gdal-feature-processes | 25.40 | 0.712 [0.649, 0.995] | 0.734 [0.641, 0.950] | 87.0 | — | — | 476.37 | 336.38 | ok |
| gdal-raster-processes | 26.75 | 0.760 [0.662, 0.902] | 0.721 [0.663, 0.892] | 86.6 | — | — | 360.23 | 341.57 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 11.94 | 0.12 | skarve | 33 | none | -98.86 |
| skarve-skv | 11.94 | 0.12 | gdal-feature-processes | no finite | none | -194.24 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Pool setup ms | Pool bound MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 117.19 | — | 2.369 [1.815, 2.723] | 314.1 | 87.4 | 11.35 | — | — | ok |
| skarve-skv (P) | 46.62 | 0.422 [0.367, 0.551] | — | 76.2 | 49.5 | 11.35 | — | — | ok |
| terrio | 88.96 | 0.776 [0.676, 0.873] | 1.700 [1.261, 2.236] | 180.3 | 128.5 | 24.35 | — | — | ok |
| exact-feature | 228.50 | 2.064 [1.758, 2.367] | 4.456 [3.762, 6.202] | 228.9 | 111.1 | 67.84 | — | — | ok |
| exact-raster | 160.81 | 1.356 [1.212, 1.506] | 3.179 [2.652, 3.464] | 238.7 | 124.1 | 67.00 | — | — | ok |
| gdal-feature | 178.67 | 1.635 [1.402, 1.866] | 3.885 [2.802, 4.514] | 175.8 | 116.9 | 63.57 | — | — | ok |
| gdal-raster | 190.47 | 1.621 [1.427, 1.857] | 3.634 [3.086, 4.446] | 354.0 | 162.8 | 63.71 | — | — | ok |
| exact-feature-threads | 403.36 | 3.495 [3.219, 4.218] | 7.866 [6.637, 10.481] | 911.8 | 183.9 | 69.44 | 109.20 | — | ok |
| exact-raster-threads | 365.46 | 3.353 [3.024, 4.108] | 8.417 [5.488, 9.256] | 804.8 | 257.2 | 70.45 | 111.99 | — | ok |
| gdal-feature-threads | 196.99 | 1.598 [1.478, 2.185] | 3.867 [3.584, 4.594] | 645.9 | 180.3 | 66.50 | 124.94 | — | ok |
| gdal-raster-threads | 291.85 | 2.306 [2.041, 4.944] | 5.770 [3.919, 11.710] | 944.4 | 417.0 | 66.57 | 99.07 | — | ok |
| exact-feature-processes | 230.83 | 1.849 [1.617, 2.409] | 4.372 [3.821, 5.925] | 858.7 | — | — | 255.87 | 452.27 | ok |
| exact-raster-processes | 202.59 | 1.641 [1.422, 1.984] | 3.651 [3.153, 4.976] | 706.0 | — | — | 272.45 | 515.43 | ok |
| gdal-feature-processes | 186.47 | 1.696 [1.466, 1.909] | 3.844 [3.175, 4.751] | 691.0 | — | — | 261.52 | 445.37 | ok |
| gdal-raster-processes | 302.97 | 2.670 [2.068, 3.284] | 7.368 [4.136, 8.081] | 1,003.0 | — | — | 280.93 | 652.96 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 343.33 | 8.50 | skarve | 5 | 7 | 466.51 |
| skarve-skv | 343.33 | 8.50 | terrio | 9 | 8 | 183.60 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Pool setup ms | Pool bound MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 217.46 | — | 4.619 [3.495, 4.970] | 726.2 | 106.9 | 11.34 | — | — | ok |
| skarve-skv (P) | 46.81 | 0.216 [0.201, 0.286] | — | 120.5 | 52.1 | 11.35 | — | — | ok |
| terrio | 122.33 | 0.563 [0.486, 0.673] | 2.774 [1.895, 3.257] | 255.2 | 147.1 | 19.99 | — | — | ok |
| exact-feature | 616.20 | 2.954 [2.493, 3.490] | 13.351 [11.084, 15.892] | 612.0 | 133.1 | 67.73 | — | — | ok |
| exact-raster | 355.12 | 1.729 [1.512, 2.153] | 8.106 [6.848, 10.695] | 431.2 | 142.7 | 67.11 | — | — | ok |
| gdal-feature | 343.93 | 1.578 [1.488, 1.658] | 7.384 [6.077, 8.123] | 340.1 | 132.6 | 63.77 | — | — | ok |
| gdal-raster | 351.39 | 1.588 [1.439, 1.806] | 7.045 [5.336, 8.701] | 506.6 | 159.8 | 63.59 | — | — | ok |
| exact-feature-threads | 1,781.52 | 8.469 [7.909, 9.682] | 37.910 [34.399, 43.861] | 2,520.8 | 171.0 | 69.12 | 179.92 | — | ok |
| exact-raster-threads | 1,481.24 | 6.866 [5.377, 7.911] | 31.455 [23.765, 39.320] | 2,197.4 | 262.9 | 70.50 | 349.67 | — | ok |
| gdal-feature-threads | 229.33 | 1.123 [0.998, 1.306] | 4.869 [4.269, 6.490] | 748.7 | 176.0 | 67.16 | 238.05 | — | ok |
| gdal-raster-threads | 443.65 | 2.040 [1.711, 2.574] | 9.257 [6.600, 13.598] | 1,394.4 | 421.6 | 67.18 | 199.08 | — | ok |
| exact-feature-processes | 370.96 | 1.706 [1.490, 1.912] | 8.359 [5.207, 9.356] | 1,373.5 | — | — | 580.85 | 439.19 | ok |
| exact-raster-processes | 310.66 | 1.485 [1.318, 1.927] | 6.853 [5.383, 10.099] | 1,189.7 | — | — | 435.02 | 518.27 | ok |
| gdal-feature-processes | 217.78 | 1.002 [0.975, 1.129] | 4.634 [3.501, 5.124] | 783.4 | — | — | 456.40 | 434.23 | ok |
| gdal-raster-processes | 418.68 | 1.925 [1.528, 2.301] | 8.837 [5.406, 11.150] | 1,349.9 | — | — | 319.35 | 661.87 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 343.33 | 8.50 | skarve | 3 | 2 | 1,781.26 |
| skarve-skv | 343.33 | 8.50 | terrio | 5 | 5 | 588.70 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Pool setup ms | Pool bound MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 49.21 | — | 1.398 [1.240, 1.578] | 154.0 | 75.8 | 11.36 | — | — | ok |
| skarve-skv (P) | 36.95 | 0.715 [0.634, 0.806] | — | 97.9 | 53.8 | 11.34 | — | — | ok |
| terrio | 90.81 | 1.870 [1.488, 2.042] | 2.633 [2.015, 3.037] | 233.8 | 158.3 | 19.90 | — | — | ok |
| exact-feature | 456.77 | 8.935 [8.311, 10.443] | 12.520 [12.304, 13.775] | 455.0 | 122.9 | 67.85 | — | — | ok |
| exact-raster | 268.08 | 5.652 [4.395, 6.149] | 7.417 [6.316, 8.864] | 310.0 | 134.8 | 68.16 | — | — | ok |
| gdal-feature | 138.80 | 2.633 [2.355, 3.204] | 3.782 [3.384, 4.227] | 139.5 | 116.7 | 63.86 | — | — | ok |
| gdal-raster | 89.75 | 1.826 [1.571, 2.108] | 2.526 [2.305, 2.773] | 193.3 | 153.7 | 63.88 | — | — | ok |
| exact-feature-threads | 2,459.20 | 45.037 [34.468, 55.170] | 63.511 [48.544, 73.461] | 3,222.3 | 129.5 | 69.55 | 149.69 | — | ok |
| exact-raster-threads | 2,099.55 | 42.541 [34.770, 47.766] | 60.554 [42.775, 66.914] | 2,938.9 | 276.8 | 70.28 | 117.84 | — | ok |
| gdal-feature-threads | 59.60 | 1.211 [1.082, 1.463] | 1.600 [1.454, 1.929] | 191.5 | 129.0 | 66.87 | 178.15 | — | ok |
| gdal-raster-threads | 221.54 | 4.392 [3.868, 5.586] | 5.904 [5.192, 8.982] | 736.8 | 446.0 | 66.92 | 108.56 | — | ok |
| exact-feature-processes | 218.93 | 4.342 [3.730, 5.362] | 6.258 [4.884, 7.236] | 773.5 | — | — | 313.22 | 388.73 | ok |
| exact-raster-processes | 202.89 | 4.311 [3.633, 5.555] | 5.750 [4.797, 8.443] | 732.3 | — | — | 342.88 | 532.63 | ok |
| gdal-feature-processes | 52.74 | 1.130 [0.983, 1.238] | 1.490 [1.234, 1.873] | 191.8 | — | — | 300.57 | 377.52 | ok |
| gdal-raster-processes | 242.69 | 4.957 [3.798, 5.870] | 6.843 [4.850, 9.208] | 804.7 | — | — | 328.58 | 702.25 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 156.73 | 2.21 | skarve | 13 | 13 | 8.04 |
| skarve-skv | 156.73 | 2.21 | gdal-feature-processes | 10 | 9 | 104.06 |

## Exactextract with other Python readers · [pip-readers-63efb72](../data/rc/public/defaults/measured/pip-readers-63efb72)

Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/f1647ed09eda5b6e658667531d55a560cd6e6049)

[Workflow 52089783174](https://github.com/FlorentCf/skarve/actions/runs/52089783174) · [Measured build and worker](../data/rc/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.45 | — | 10.936 [10.593, 11.079] | 25.7 | 56.9 | 14.98 | ok |
| skarve-skv (P) | 2.35 | 0.091 [0.090, 0.094] | — | 2.6 | 51.0 | 14.88 | ok |
| exact-feature | 15.08 | 0.593 [0.586, 0.597] | 6.500 [6.297, 6.534] | 15.1 | 97.8 | 84.46 | ok |
| exact-raster | 24.77 | 0.974 [0.971, 1.030] | 10.658 [10.477, 11.035] | 76.5 | 143.7 | 84.48 | ok |
| rio-fiona-feature | 16.42 | 0.643 [0.641, 0.649] | 7.039 [6.830, 7.190] | 16.4 | 136.0 | 105.90 | ok |
| rio-fiona-raster | 56.15 | 2.207 [2.162, 2.247] | 23.933 [22.572, 24.389] | 163.4 | 200.8 | 105.73 | ok |
| rio-pyogrio-feature | 20.28 | 0.794 [0.789, 0.807] | 8.687 [8.527, 8.950] | 20.3 | 278.4 | 236.07 | ok |
| rio-pyogrio-raster | 61.06 | 2.383 [2.342, 2.413] | 25.907 [24.492, 27.023] | 168.1 | 346.9 | 235.94 | ok |
| rio-arrow-feature | 22.51 | 0.883 [0.864, 0.890] | 9.607 [9.219, 9.739] | 22.5 | 282.0 | 235.73 | ok |
| rio-arrow-raster | 60.26 | 2.368 [2.326, 2.397] | 25.628 [23.791, 26.223] | 168.9 | 356.2 | 235.57 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 11 | 11 | 60.45 |
| skarve-skv | 242.00 | 8.50 | exact-feature | 20 | none | -75.09 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.64 | — | 14.260 [13.314, 14.371] | 82.9 | 67.5 | 14.91 | ok |
| skarve-skv (P) | 5.81 | 0.070 [0.070, 0.075] | — | 6.1 | 51.1 | 14.88 | ok |
| exact-feature | 31.51 | 0.381 [0.377, 0.383] | 5.412 [5.177, 5.476] | 63.6 | 128.9 | 84.34 | ok |
| exact-raster | 33.12 | 0.402 [0.399, 0.407] | 5.718 [5.593, 5.807] | 84.9 | 151.6 | 84.33 | ok |
| rio-fiona-feature | 33.78 | 0.412 [0.405, 0.424] | 5.841 [5.515, 6.085] | 64.7 | 164.0 | 105.87 | ok |
| rio-fiona-raster | 63.93 | 0.778 [0.767, 0.790] | 11.017 [10.526, 11.208] | 171.2 | 207.1 | 105.82 | ok |
| rio-pyogrio-feature | 38.31 | 0.462 [0.453, 0.468] | 6.516 [6.277, 6.657] | 69.0 | 309.4 | 235.89 | ok |
| rio-pyogrio-raster | 68.90 | 0.839 [0.825, 0.845] | 11.857 [11.321, 12.036] | 177.6 | 351.8 | 235.79 | ok |
| rio-arrow-feature | 40.22 | 0.485 [0.476, 0.505] | 6.937 [6.526, 7.078] | 70.6 | 312.4 | 235.95 | ok |
| rio-arrow-raster | 70.85 | 0.856 [0.844, 0.868] | 12.145 [11.573, 12.328] | 176.6 | 357.0 | 235.64 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 753.98 |
| skarve-skv | 242.00 | 8.50 | exact-feature | 10 | 10 | 95.86 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.11 | — | 2.651 [2.571, 2.792] | 245.0 | 105.5 | 14.89 | ok |
| skarve-skv (P) | 31.45 | 0.377 [0.358, 0.389] | — | 53.4 | 59.8 | 14.98 | ok |
| exact-feature | 137.60 | 1.679 [1.584, 1.707] | 4.393 [4.289, 4.452] | 137.9 | 124.4 | 84.38 | ok |
| exact-raster | 95.23 | 1.156 [1.096, 1.181] | 3.051 [2.972, 3.084] | 147.2 | 144.7 | 84.36 | ok |
| rio-fiona-feature | 272.78 | 3.333 [3.180, 3.375] | 8.706 [8.513, 8.836] | 272.8 | 174.7 | 105.80 | ok |
| rio-fiona-raster | 198.09 | 2.390 [2.314, 2.455] | 6.299 [6.179, 6.481] | 297.3 | 203.5 | 105.61 | ok |
| rio-pyogrio-feature | 286.64 | 3.487 [3.276, 3.565] | 9.147 [8.849, 9.409] | 287.0 | 314.3 | 235.90 | ok |
| rio-pyogrio-raster | 212.53 | 2.571 [2.446, 2.624] | 6.754 [6.598, 6.912] | 321.6 | 347.7 | 235.92 | ok |
| rio-arrow-feature | 280.63 | 3.421 [3.209, 3.453] | 8.938 [8.782, 9.125] | 280.9 | 319.8 | 235.81 | ok |
| rio-arrow-raster | 211.92 | 2.560 [2.450, 2.629] | 6.721 [6.588, 6.908] | 317.9 | 369.9 | 235.79 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 5 | 5 | 436.18 |
| skarve-skv | 242.00 | 8.50 | exact-raster | 4 | 4 | 592.02 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 167.20 | — | 6.046 [5.521, 6.407] | 616.6 | 117.2 | 14.98 | ok |
| skarve-skv (P) | 27.85 | 0.165 [0.156, 0.181] | — | 92.5 | 61.8 | 14.87 | ok |
| exact-feature | 383.36 | 2.291 [2.188, 2.315] | 13.819 [12.782, 14.338] | 384.5 | 141.2 | 84.49 | ok |
| exact-raster | 275.19 | 1.646 [1.560, 1.661] | 9.904 [9.087, 10.365] | 328.5 | 163.3 | 84.39 | ok |
| rio-fiona-feature | 781.86 | 4.677 [4.435, 4.730] | 28.227 [25.927, 29.373] | 782.5 | 181.4 | 105.68 | ok |
| rio-fiona-raster | 378.93 | 2.269 [2.141, 2.300] | 13.651 [12.528, 14.236] | 481.0 | 206.1 | 105.87 | ok |
| rio-pyogrio-feature | 823.64 | 4.937 [4.795, 4.967] | 29.452 [27.257, 30.769] | 825.2 | 325.7 | 235.84 | ok |
| rio-pyogrio-raster | 388.84 | 2.320 [2.210, 2.353] | 13.962 [12.957, 14.535] | 490.7 | 350.4 | 235.79 | ok |
| rio-arrow-feature | 811.76 | 4.866 [4.594, 4.882] | 29.345 [26.690, 30.432] | 812.7 | 333.3 | 235.80 | ok |
| rio-arrow-raster | 391.76 | 2.342 [2.222, 2.376] | 14.072 [12.987, 14.808] | 494.2 | 363.8 | 235.69 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 2 | 2 | 1,587.89 |
| skarve-skv | 242.00 | 8.50 | exact-raster | 1 | 1 | 2,970.13 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 87.57 | — | 6.293 [6.203, 6.458] | 87.9 | 69.1 | 14.86 | ok |
| skarve-skv (P) | 13.96 | 0.159 [0.155, 0.161] | — | 15.5 | 54.4 | 14.88 | ok |
| exact-feature | 63.25 | 0.725 [0.711, 0.729] | 4.580 [4.475, 4.640] | 63.3 | 117.2 | 84.48 | ok |
| exact-raster | 42.32 | 0.486 [0.468, 0.512] | 3.062 [3.009, 3.209] | 93.2 | 143.6 | 84.54 | ok |
| rio-fiona-feature | 85.60 | 0.983 [0.940, 1.006] | 6.156 [6.015, 6.379] | 85.7 | 155.7 | 105.82 | ok |
| rio-fiona-raster | 89.23 | 1.021 [1.012, 1.044] | 6.508 [6.343, 6.617] | 190.4 | 203.9 | 105.61 | ok |
| rio-pyogrio-feature | 94.11 | 1.078 [1.063, 1.093] | 6.806 [6.615, 6.923] | 93.9 | 299.9 | 235.91 | ok |
| rio-pyogrio-raster | 100.62 | 1.147 [1.130, 1.167] | 7.264 [7.094, 7.410] | 208.6 | 345.9 | 235.85 | ok |
| rio-arrow-feature | 92.01 | 1.056 [1.044, 1.061] | 6.629 [6.541, 6.773] | 92.1 | 308.3 | 235.89 | ok |
| rio-arrow-raster | 99.54 | 1.137 [1.124, 1.155] | 7.170 [7.014, 7.352] | 207.9 | 354.6 | 235.92 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 242.00 | 8.50 | skarve | 4 | 4 | 716.43 |
| skarve-skv | 242.00 | 8.50 | exact-raster | 9 | 9 | 134.07 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 29.99 | — | 0.988 [0.946, 1.031] | 68.5 | 61.1 | 14.98 | ok |
| skarve-skv (P) | 30.35 | 1.012 [0.970, 1.058] | — | 66.7 | 61.2 | 14.97 | ok |
| exact-feature | 69.80 | 2.332 [2.253, 2.350] | 2.301 [2.131, 2.366] | 69.8 | 95.3 | 84.38 | ok |
| exact-raster | 55.73 | 1.848 [1.822, 1.885] | 1.836 [1.723, 1.886] | 55.7 | 98.3 | 84.54 | ok |
| rio-fiona-feature | 443.29 | 14.755 [14.201, 14.845] | 14.570 [13.428, 14.972] | 443.3 | 132.9 | 105.68 | ok |
| rio-fiona-raster | 336.17 | 11.216 [10.820, 11.326] | 11.049 [10.231, 11.403] | 336.2 | 136.5 | 105.58 | ok |
| rio-pyogrio-feature | 486.14 | 16.219 [15.492, 16.325] | 16.023 [14.648, 16.452] | 486.1 | 280.8 | 235.82 | ok |
| rio-pyogrio-raster | 373.46 | 12.453 [12.018, 12.559] | 12.291 [11.364, 12.683] | 373.4 | 284.1 | 235.89 | ok |
| rio-arrow-feature | 470.55 | 15.703 [15.103, 15.823] | 15.454 [14.281, 15.909] | 470.6 | 288.1 | 235.87 | ok |
| rio-arrow-raster | 364.95 | 12.199 [11.742, 12.276] | 12.044 [11.085, 12.324] | 364.9 | 291.9 | 235.83 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.19 | 0.12 | skarve | no finite | none | -17.37 |
| skarve-skv | 7.19 | 0.12 | exact-raster | 1 | 1 | 311.62 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.62 | — | 0.967 [0.901, 0.987] | 4.4 | 51.6 | 14.88 | ok |
| skarve-skv (P) | 3.78 | 1.034 [1.013, 1.110] | — | 4.4 | 51.9 | 14.88 | ok |
| exact-feature | 8.20 | 2.267 [2.129, 2.363] | 2.151 [2.044, 2.265] | 10.3 | 92.7 | 84.48 | ok |
| exact-raster | 7.70 | 2.125 [2.016, 2.253] | 2.036 [1.975, 2.131] | 11.2 | 92.7 | 84.48 | ok |
| rio-fiona-feature | 17.59 | 4.866 [4.708, 5.106] | 4.663 [4.559, 4.889] | 19.9 | 130.8 | 105.73 | ok |
| rio-fiona-raster | 17.22 | 4.758 [4.599, 4.982] | 4.563 [4.413, 4.693] | 23.7 | 130.6 | 105.57 | ok |
| rio-pyogrio-feature | 22.92 | 6.354 [6.118, 6.717] | 6.080 [5.939, 6.418] | 25.3 | 273.4 | 235.88 | ok |
| rio-pyogrio-raster | 22.00 | 6.068 [5.830, 6.271] | 5.757 [5.600, 5.990] | 28.4 | 273.6 | 235.93 | ok |
| rio-arrow-feature | 22.69 | 6.348 [5.961, 6.502] | 5.927 [5.826, 6.256] | 24.9 | 276.5 | 235.88 | ok |
| rio-arrow-raster | 21.78 | 6.020 [5.734, 6.293] | 5.778 [5.348, 6.018] | 28.3 | 276.9 | 235.95 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.70 | 0.06 | skarve | no finite | none | -8.02 |
| skarve-skv | 5.70 | 0.06 | exact-raster | 2 | 2 | 45.22 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.28 | — | 1.642 [1.506, 1.715] | 58.1 | 62.8 | 14.88 | ok |
| skarve-skv (P) | 11.78 | 0.609 [0.583, 0.664] | — | 39.6 | 53.5 | 14.89 | ok |
| exact-feature | 84.56 | 4.411 [4.041, 4.458] | 7.174 [6.914, 7.325] | 202.5 | 117.9 | 84.43 | ok |
| exact-raster | 104.17 | 5.444 [4.961, 5.498] | 8.767 [8.348, 8.938] | 266.4 | 124.2 | 84.41 | ok |
| rio-fiona-feature | 97.42 | 5.062 [4.757, 5.137] | 8.318 [7.654, 8.439] | 224.0 | 157.6 | 105.62 | ok |
| rio-fiona-raster | 123.18 | 6.351 [6.026, 6.489] | 10.475 [10.005, 10.575] | 302.0 | 171.8 | 105.86 | ok |
| rio-pyogrio-feature | 98.12 | 5.078 [4.754, 5.176] | 8.301 [7.738, 8.465] | 223.8 | 301.4 | 235.96 | ok |
| rio-pyogrio-raster | 125.42 | 6.386 [6.103, 6.642] | 10.644 [9.613, 10.923] | 300.9 | 313.8 | 235.84 | ok |
| rio-arrow-feature | 103.24 | 5.360 [4.940, 5.444] | 8.712 [8.237, 8.821] | 230.8 | 309.4 | 235.84 | ok |
| rio-arrow-raster | 130.16 | 6.631 [6.405, 6.862] | 10.983 [10.135, 11.293] | 309.2 | 322.6 | 236.02 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 217.24 | 10.65 | skarve | 29 | none | -118.84 |
| skarve-skv | 217.24 | 10.65 | exact-feature | 3 | 4 | 732.32 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 42.62 | — | 1.462 [1.429, 1.503] | 144.6 | 86.0 | 14.89 | ok |
| skarve-skv (P) | 29.14 | 0.684 [0.665, 0.700] | — | 95.7 | 63.4 | 14.87 | ok |
| exact-feature | 382.97 | 8.942 [8.862, 9.110] | 13.138 [12.948, 13.443] | 387.1 | 134.9 | 84.54 | ok |
| exact-raster | 239.30 | 5.594 [5.558, 5.683] | 8.190 [8.041, 8.363] | 272.9 | 147.6 | 84.43 | ok |
| rio-fiona-feature | 1,055.68 | 24.699 [24.214, 24.841] | 36.174 [35.313, 36.976] | 1,062.3 | 175.4 | 105.86 | ok |
| rio-fiona-raster | 386.74 | 9.022 [8.973, 9.227] | 13.245 [13.099, 13.513] | 450.7 | 191.1 | 105.90 | ok |
| rio-pyogrio-feature | 1,096.58 | 25.694 [25.005, 26.215] | 37.617 [36.746, 38.505] | 1,103.7 | 318.9 | 235.73 | ok |
| rio-pyogrio-raster | 397.19 | 9.332 [9.091, 9.489] | 13.717 [13.359, 14.003] | 459.5 | 335.9 | 235.64 | ok |
| rio-arrow-feature | 1,081.97 | 25.230 [24.671, 25.668] | 37.124 [36.255, 38.011] | 1,088.2 | 331.7 | 235.88 | ok |
| rio-arrow-raster | 390.69 | 9.139 [9.021, 9.247] | 13.448 [13.252, 13.764] | 453.3 | 350.2 | 235.97 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 81.33 | 2.21 | skarve | 7 | 7 | 95.28 |
| skarve-skv | 81.33 | 2.21 | exact-raster | 1 | 1 | 2,652.04 |

## Time through each of 25 individual responses · [response-63efb72](../data/rc/public/geometry/measured/response-63efb72)

Intel(R) Xeon(R) 6975P-C · Persistent session · [driver](https://github.com/FlorentCf/skarve/commit/75b81f750c7525e85a237fd651aa1384eafeb8a8)

[Workflow 52090216991](https://github.com/FlorentCf/skarve/actions/runs/52090216991) · [Measured build and worker](../data/rc/public/geometry/receipt.json)

The 25 sequential requests use prepared individual vector objects. First and Later start after opening. Through 1st includes opening, any in-memory setup and the first result. The full median includes closing. SKV and mapped prefixes already exist. [Every delivery](../data/export/responses.csv) · [Disk build costs](../data/export/costs.csv)

### visit · 25 different stores · 1 CPU

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | Open ms | Through 1st ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.08 | — | 4.054 [4.043, 4.084] | 84.1 | 52.2 | 19.38 | 0.29 | 0.39 | 19.77 | 21.48 | 21.86 | ok |
| skarve-skv (P) | 20.66 | 0.247 [0.245, 0.247] | — | 20.6 | 30.8 | 0.80 | 0.72 | 0.40 | 1.20 | 1.35 | 21.85 | ok |
| skarve-memory | 294.75 | 3.510 [3.486, 3.538] | 14.270 [14.203, 14.328] | 294.7 | 141.7 | 9.96 | 9.63 | 52.03 | 62.03 | 9.71 | 76.18 | ok |
| terrio | 39.32 | 0.466 [0.464, 0.470] | 1.893 [1.881, 1.907] | 39.2 | 94.6 | 0.73 | 0.17 | 34.24 | 34.98 | 0.27 | 52.59 | ok |
| terrio-lazy | 41.66 | 0.497 [0.485, 0.519] | 2.010 [1.988, 2.097] | 41.5 | 98.0 | 9.37 | 0.20 | 0.15 | 9.52 | 9.55 | 52.12 | ok |
| exact-feature | 61.44 | 0.731 [0.700, 0.755] | 2.959 [2.854, 3.073] | 61.3 | 122.2 | 11.08 | 0.54 | 0.16 | 11.25 | 12.95 | 87.97 | ok |
| exact-raster | 86.62 | 1.039 [1.022, 1.047] | 4.203 [4.146, 4.244] | 86.6 | 146.1 | 41.80 | 1.81 | 0.16 | 41.97 | 2.50 | 87.97 | ok |
| gdal-feature-rows | 61.14 | 0.727 [0.719, 0.736] | 2.955 [2.936, 2.986] | 61.1 | 120.0 | 12.75 | 0.43 | 0.17 | 12.93 | 13.16 | 88.14 | ok |
| gdal-raster-rows | 514.11 | 6.134 [5.895, 6.175] | 24.891 [24.229, 25.173] | 514.0 | 171.9 | 75.69 | 18.19 | 0.16 | 75.85 | 20.86 | 88.19 | ok |
| cogzilla | 52.66 | 0.627 [0.618, 0.632] | 2.549 [2.510, 2.558] | 52.6 | 268.1 | 11.04 | 0.63 | 0.32 | 11.38 | 10.43 | 216.32 | ok |
| prefix-ram | 96.28 | 1.151 [1.136, 1.154] | 4.659 [4.620, 4.687] | 96.3 | 386.2 | 0.57 | 0.19 | 90.85 | 91.41 | 0.25 | 233.01 | ok |
| prefix-map (P) | 5.89 | 0.070 [0.068, 0.070] | 0.282 [0.278, 0.287] | 5.8 | 256.6 | 0.57 | 0.20 | 0.34 | 0.92 | 0.28 | 233.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 6 | 6 | 494.33 |
| skarve-skv | 328.93 | 8.50 | terrio | 18 | none | -87.95 |
| prefix-map | 101.78 | 32.44 | skarve | 2 | 2 | 914.75 |
| prefix-map | 101.78 | 32.44 | terrio | 4 | 4 | 332.47 |

### visit · 25 different stores · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | Open ms | Through 1st ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.58 | — | 4.060 [4.004, 4.138] | 83.7 | 63.5 | 19.36 | 0.30 | 0.41 | 19.74 | 21.11 | 21.98 | ok |
| skarve-skv (P) | 20.57 | 0.246 [0.242, 0.250] | — | 20.6 | 31.0 | 0.80 | 0.71 | 0.44 | 1.23 | 1.35 | 22.01 | ok |
| skarve-memory | 145.22 | 1.737 [1.715, 1.754] | 7.044 [7.003, 7.117] | 508.7 | 150.7 | 5.32 | 4.96 | 19.46 | 24.84 | 5.20 | 76.17 | ok |
| terrio | 22.81 | 0.275 [0.263, 0.298] | 1.107 [1.065, 1.202] | 62.7 | 131.9 | 0.83 | 0.21 | 17.21 | 17.72 | 0.27 | 51.99 | ok |
| terrio-lazy | 45.39 | 0.550 [0.536, 0.558] | 2.203 [2.153, 2.309] | 45.5 | 101.8 | 9.77 | 0.24 | 0.15 | 9.92 | 10.28 | 52.06 | ok |
| exact-feature | 56.40 | 0.678 [0.658, 0.707] | 2.756 [2.675, 2.828] | 56.4 | 133.2 | 10.99 | 0.55 | 0.17 | 11.14 | 11.55 | 87.78 | ok |
| exact-raster | 424.60 | 5.092 [5.032, 5.127] | 20.657 [20.549, 20.951] | 1,413.0 | 143.3 | 18.58 | 16.94 | 0.17 | 18.74 | 17.49 | 87.83 | ok |
| gdal-feature-rows | 59.40 | 0.707 [0.693, 0.726] | 2.904 [2.839, 2.924] | 59.0 | 132.2 | 12.71 | 0.44 | 0.17 | 12.89 | 12.87 | 88.13 | ok |
| gdal-raster-rows | 1,204.61 | 14.427 [14.304, 14.601] | 58.644 [58.001, 59.120] | 3,535.2 | 179.9 | 50.02 | 47.95 | 0.17 | 50.20 | 50.02 | 88.09 | ok |
| cogzilla | 52.97 | 0.631 [0.628, 0.639] | 2.577 [2.551, 2.603] | 53.1 | 266.3 | 10.92 | 0.63 | 0.39 | 11.31 | 10.48 | 216.36 | ok |
| prefix-ram | 76.78 | 0.923 [0.909, 0.934] | 3.732 [3.699, 3.793] | 162.0 | 394.0 | 0.61 | 0.19 | 71.18 | 71.81 | 0.24 | 232.80 | ok |
| prefix-map (P) | 5.82 | 0.069 [0.068, 0.070] | 0.283 [0.280, 0.286] | 5.8 | 256.4 | 0.59 | 0.20 | 0.36 | 0.95 | 0.26 | 232.86 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 4 | 3 | 632.51 |
| skarve-skv | 189.75 | 8.50 | terrio | 85 | none | -154.12 |
| prefix-map | 102.37 | 32.44 | skarve | 2 | 2 | 911.77 |
| prefix-map | 102.37 | 32.44 | terrio | 7 | 6 | 125.14 |

### return · 25 visits to one store · 1 CPU

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | Open ms | Through 1st ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.75 | — | 1.678 [1.652, 1.691] | 26.6 | 36.9 | 19.74 | 0.27 | 0.40 | 20.13 | 0.39 | 22.02 | ok |
| skarve-skv (P) | 15.93 | 0.596 [0.591, 0.605] | — | 15.9 | 30.8 | 0.80 | 0.60 | 0.41 | 1.22 | 0.67 | 22.01 | ok |
| skarve-memory | 295.31 | 11.050 [10.980, 11.098] | 18.487 [18.302, 18.711] | 295.2 | 141.5 | 9.97 | 9.62 | 52.71 | 62.71 | 9.69 | 76.05 | ok |
| terrio | 39.05 | 1.462 [1.453, 1.466] | 2.451 [2.420, 2.472] | 39.0 | 94.0 | 0.67 | 0.17 | 34.23 | 34.88 | 0.27 | 51.97 | ok |
| terrio-lazy | 13.76 | 0.517 [0.496, 0.520] | 0.864 [0.822, 0.885] | 13.7 | 80.5 | 9.16 | 0.18 | 0.15 | 9.31 | 0.35 | 52.02 | ok |
| exact-feature | 23.57 | 0.882 [0.879, 0.890] | 1.481 [1.462, 1.489] | 23.5 | 99.1 | 10.94 | 0.50 | 0.15 | 11.10 | 0.81 | 87.89 | ok |
| exact-raster | 87.16 | 3.261 [3.232, 3.306] | 5.464 [5.405, 5.558] | 87.1 | 146.4 | 41.92 | 1.81 | 0.16 | 42.10 | 2.55 | 87.97 | ok |
| gdal-feature-rows | 20.79 | 0.776 [0.768, 0.786] | 1.294 [1.284, 1.324] | 20.7 | 98.9 | 10.84 | 0.39 | 0.17 | 11.01 | 0.64 | 88.09 | ok |
| gdal-raster-rows | 525.17 | 19.654 [19.415, 19.971] | 33.090 [31.562, 33.802] | 525.1 | 171.9 | 75.52 | 18.55 | 0.16 | 75.66 | 20.90 | 88.16 | ok |
| cogzilla | 23.78 | 0.888 [0.881, 0.901] | 1.496 [1.481, 1.524] | 23.7 | 254.9 | 10.95 | 0.50 | 0.32 | 11.27 | 0.68 | 216.42 | ok |
| prefix-ram | 98.19 | 3.680 [3.650, 3.707] | 6.147 [6.031, 6.216] | 98.1 | 386.2 | 0.57 | 0.18 | 92.85 | 93.41 | 0.24 | 233.01 | ok |
| prefix-map (P) | 5.71 | 0.213 [0.212, 0.215] | 0.358 [0.349, 0.365] | 5.7 | 238.7 | 0.56 | 0.19 | 0.35 | 0.92 | 0.27 | 233.13 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 328.93 | 8.50 | skarve | 31 | none | -188.78 |
| skarve-skv | 328.93 | 8.50 | terrio-lazy | no finite | none | -357.24 |
| prefix-map | 101.78 | 32.44 | skarve | 5 | 5 | 171.91 |
| prefix-map | 101.78 | 32.44 | terrio-lazy | 13 | 13 | 3.46 |

### return · 25 visits to one store · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | Open ms | Through 1st ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.56 | — | 1.663 [1.652, 1.686] | 26.6 | 36.8 | 19.49 | 0.27 | 0.39 | 19.90 | 0.39 | 21.96 | ok |
| skarve-skv (P) | 15.97 | 0.601 [0.593, 0.605] | — | 16.0 | 30.8 | 0.81 | 0.61 | 0.40 | 1.22 | 0.67 | 21.93 | ok |
| skarve-memory | 144.06 | 5.413 [5.329, 5.438] | 8.993 [8.952, 9.064] | 506.8 | 150.2 | 5.22 | 4.91 | 19.51 | 24.81 | 5.12 | 75.89 | ok |
| terrio | 22.42 | 0.845 [0.815, 0.886] | 1.400 [1.353, 1.544] | 62.9 | 131.8 | 0.77 | 0.20 | 16.76 | 17.41 | 0.26 | 52.05 | ok |
| terrio-lazy | 14.03 | 0.529 [0.519, 0.551] | 0.874 [0.864, 0.923] | 14.2 | 80.5 | 8.62 | 0.21 | 0.15 | 8.79 | 0.29 | 51.87 | ok |
| exact-feature | 23.82 | 0.897 [0.883, 0.903] | 1.489 [1.480, 1.499] | 23.8 | 99.1 | 11.03 | 0.50 | 0.17 | 11.20 | 0.85 | 87.98 | ok |
| exact-raster | 427.28 | 16.072 [15.843, 16.148] | 26.821 [26.398, 26.975] | 1,418.6 | 143.6 | 18.39 | 16.97 | 0.16 | 18.57 | 17.76 | 88.19 | ok |
| gdal-feature-rows | 20.63 | 0.777 [0.771, 0.781] | 1.291 [1.285, 1.300] | 20.6 | 99.0 | 10.79 | 0.39 | 0.15 | 10.95 | 0.65 | 88.10 | ok |
| gdal-raster-rows | 1,201.43 | 44.885 [44.393, 45.349] | 75.332 [73.921, 75.846] | 3,545.5 | 179.9 | 49.05 | 48.01 | 0.17 | 49.23 | 48.96 | 88.06 | ok |
| cogzilla | 23.96 | 0.903 [0.893, 0.908] | 1.502 [1.486, 1.519] | 24.2 | 252.8 | 11.05 | 0.50 | 0.40 | 11.45 | 0.68 | 216.16 | ok |
| prefix-ram | 76.54 | 2.874 [2.847, 2.889] | 4.788 [4.722, 4.871] | 162.0 | 393.9 | 0.60 | 0.18 | 71.00 | 71.62 | 0.24 | 232.82 | ok |
| prefix-map (P) | 5.68 | 0.213 [0.211, 0.217] | 0.357 [0.354, 0.361] | 5.7 | 238.6 | 0.56 | 0.19 | 0.36 | 0.92 | 0.26 | 233.07 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 189.75 | 8.50 | skarve | 18 | none | -49.43 |
| skarve-skv | 189.75 | 8.50 | terrio-lazy | no finite | none | -211.47 |
| prefix-map | 102.37 | 32.44 | skarve | 5 | 5 | 171.50 |
| prefix-map | 102.37 | 32.44 | terrio-lazy | 13 | 12 | 9.46 |

## CPU scaling with 1 to 256 stores · [nested-63efb72](../data/rc/public/tiles/measured/nested-63efb72)

AMD EPYC 9V45 96-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/536ef3025087788bc4cb08a4aedeed428cb3d255)

[Workflow 52089020135](https://github.com/FlorentCf/skarve/actions/runs/52089020135) · [Measured build and worker](../data/rc/public/tiles/receipt.json)

### stores_1 · First 1 proxy store · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.04 | — | 9.861 [9.568, 10.292] | 10.340 [9.656, 10.897] | 22.0 | 80.7 | 14.98 | ok |
| exact-feature | 12.68 | 0.576 [0.561, 0.618] | 5.759 [5.436, 6.243] | 5.953 [5.560, 6.172] | 12.7 | 119.3 | 84.31 | ok |
| exact-raster | 35.28 | 1.586 [1.568, 1.619] | 15.412 [14.882, 16.878] | 16.243 [15.773, 17.725] | 35.2 | 139.2 | 84.46 | ok |
| gdal-feature | 13.77 | 0.626 [0.614, 0.634] | 6.077 [5.839, 6.300] | 6.385 [6.086, 6.896] | 13.7 | 119.7 | 80.16 | ok |
| gdal-raster | 72.52 | 3.301 [3.267, 3.340] | 32.263 [31.452, 34.279] | 33.695 [32.681, 36.284] | 72.5 | 173.6 | 80.57 | ok |
| terrio | 7.86 | 0.361 [0.314, 0.382] | 3.587 [3.065, 3.771] | 3.770 [3.150, 4.217] | 7.8 | 132.0 | 29.45 | ok |
| cogzilla | 12.35 | 0.562 [0.538, 0.575] | 5.594 [5.230, 5.777] | 5.951 [5.313, 6.047] | 12.3 | 280.2 | 206.48 | ok |
| skarve-skv (P) | 2.24 | 0.101 [0.097, 0.105] | — | 1.056 [0.962, 1.135] | 2.2 | 55.2 | 14.87 | ok |
| skarve-cog (P) | 2.18 | 0.097 [0.092, 0.104] | 0.947 [0.881, 1.039] | — | 2.1 | 66.6 | 14.89 | ok |
| exact-feature-cog (P) | 3.81 | 0.173 [0.167, 0.192] | 1.747 [1.598, 1.992] | 1.822 [1.721, 2.035] | 3.8 | 105.3 | 84.21 | ok |
| exact-raster-cog (P) | 26.75 | 1.212 [1.202, 1.233] | 12.070 [11.521, 12.763] | 12.416 [11.898, 13.150] | 26.7 | 130.0 | 84.35 | ok |
| gdal-feature-cog (P) | 3.90 | 0.176 [0.171, 0.181] | 1.725 [1.677, 1.818] | 1.828 [1.691, 1.973] | 3.8 | 105.1 | 80.48 | ok |
| gdal-raster-cog (P) | 60.57 | 2.745 [2.503, 2.796] | 26.688 [24.870, 27.433] | 28.437 [23.934, 30.322] | 60.5 | 180.3 | 80.53 | ok |
| terrio-cog (P) | 1.99 | 0.090 [0.087, 0.103] | 0.931 [0.867, 1.022] | 0.945 [0.861, 1.092] | 2.0 | 116.9 | 29.46 | ok |
| cogzilla-cog (P) | 4.73 | 0.217 [0.209, 0.223] | 2.131 [1.979, 2.268] | 2.150 [2.068, 2.420] | 4.7 | 262.7 | 206.50 | ok |

### stores_1 · First 1 proxy store · 2 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.57 | — | 9.115 [8.362, 9.530] | 9.354 [8.595, 9.705] | 21.8 | 98.9 | 14.89 | ok |
| exact-feature | 13.65 | 0.627 [0.567, 0.684] | 5.870 [5.134, 5.988] | 5.753 [5.297, 6.390] | 13.7 | 125.1 | 84.47 | ok |
| exact-raster | 27.48 | 1.258 [1.234, 1.391] | 11.683 [11.473, 11.834] | 11.976 [11.588, 12.678] | 47.2 | 145.1 | 84.35 | ok |
| gdal-feature | 13.86 | 0.629 [0.617, 0.694] | 5.812 [5.730, 5.922] | 5.968 [5.786, 6.290] | 13.9 | 137.8 | 80.49 | ok |
| gdal-raster | 65.20 | 3.164 [2.905, 3.239] | 27.399 [27.041, 28.827] | 27.899 [27.182, 30.284] | 111.5 | 169.0 | 80.42 | ok |
| terrio | 8.97 | 0.416 [0.390, 0.447] | 3.765 [3.376, 3.937] | 3.834 [3.470, 3.957] | 9.8 | 145.0 | 29.46 | ok |
| cogzilla | 12.57 | 0.584 [0.558, 0.642] | 5.312 [4.970, 5.428] | 5.467 [5.256, 5.643] | 12.6 | 280.8 | 206.61 | ok |
| skarve-skv (P) | 2.38 | 0.110 [0.105, 0.120] | — | 1.028 [0.995, 1.074] | 2.7 | 56.3 | 14.88 | ok |
| skarve-cog (P) | 2.34 | 0.107 [0.103, 0.116] | 0.973 [0.931, 1.005] | — | 2.6 | 67.5 | 14.88 | ok |
| exact-feature-cog (P) | 3.87 | 0.179 [0.175, 0.192] | 1.640 [1.523, 1.703] | 1.674 [1.569, 1.781] | 3.9 | 107.6 | 84.59 | ok |
| exact-raster-cog (P) | 20.43 | 0.937 [0.921, 1.026] | 8.612 [8.550, 8.918] | 8.793 [8.636, 9.291] | 37.0 | 127.6 | 84.52 | ok |
| gdal-feature-cog (P) | 3.93 | 0.183 [0.176, 0.194] | 1.664 [1.603, 1.716] | 1.734 [1.659, 1.801] | 3.9 | 107.0 | 80.29 | ok |
| gdal-raster-cog (P) | 51.97 | 2.528 [2.333, 2.585] | 22.112 [21.597, 23.018] | 22.280 [21.886, 24.291] | 92.7 | 147.2 | 80.25 | ok |
| terrio-cog (P) | 2.68 | 0.129 [0.114, 0.135] | 1.109 [1.074, 1.220] | 1.164 [1.108, 1.252] | 3.6 | 123.1 | 29.35 | ok |
| cogzilla-cog (P) | 4.73 | 0.226 [0.215, 0.233] | 2.005 [1.941, 2.045] | 2.060 [1.971, 2.142] | 4.8 | 265.0 | 206.67 | ok |

### stores_1 · First 1 proxy store · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.62 | — | 9.612 [8.776, 9.775] | 9.494 [8.931, 10.037] | 21.9 | 174.9 | 14.87 | ok |
| exact-feature | 13.51 | 0.629 [0.608, 0.682] | 5.973 [5.524, 6.580] | 6.065 [5.760, 6.306] | 13.5 | 142.1 | 84.65 | ok |
| exact-raster | 16.92 | 0.782 [0.760, 0.886] | 7.636 [7.337, 8.515] | 7.610 [7.381, 8.300] | 48.8 | 160.6 | 84.56 | ok |
| gdal-feature | 13.80 | 0.637 [0.620, 0.681] | 6.114 [5.955, 6.459] | 6.222 [6.013, 6.648] | 13.8 | 145.5 | 80.39 | ok |
| gdal-raster | 40.37 | 1.948 [1.798, 2.066] | 17.647 [16.871, 19.862] | 18.177 [17.571, 19.886] | 115.7 | 184.2 | 80.34 | ok |
| terrio | 7.97 | 0.371 [0.349, 0.435] | 3.524 [3.351, 4.009] | 3.836 [3.229, 4.154] | 9.9 | 140.1 | 29.45 | ok |
| cogzilla | 12.11 | 0.556 [0.538, 0.620] | 5.420 [5.235, 5.832] | 5.435 [5.254, 5.729] | 12.3 | 276.8 | 206.55 | ok |
| skarve-skv (P) | 2.26 | 0.104 [0.102, 0.114] | — | 1.001 [0.904, 1.077] | 2.6 | 63.4 | 14.98 | ok |
| skarve-cog (P) | 2.25 | 0.105 [0.100, 0.112] | 0.999 [0.928, 1.107] | — | 2.6 | 75.3 | 14.98 | ok |
| exact-feature-cog (P) | 3.81 | 0.178 [0.168, 0.190] | 1.635 [1.627, 1.782] | 1.692 [1.591, 1.757] | 3.8 | 115.1 | 84.41 | ok |
| exact-raster-cog (P) | 12.45 | 0.603 [0.560, 0.612] | 5.535 [5.299, 5.954] | 5.537 [5.172, 5.910] | 37.2 | 128.6 | 84.27 | ok |
| gdal-feature-cog (P) | 3.85 | 0.182 [0.171, 0.193] | 1.721 [1.676, 1.809] | 1.721 [1.666, 1.835] | 3.9 | 111.4 | 80.29 | ok |
| gdal-raster-cog (P) | 33.12 | 1.594 [1.480, 1.623] | 14.469 [13.973, 16.263] | 14.694 [14.172, 15.805] | 95.8 | 152.5 | 80.24 | ok |
| terrio-cog (P) | 2.68 | 0.130 [0.119, 0.142] | 1.198 [1.146, 1.324] | 1.225 [1.143, 1.342] | 4.6 | 133.0 | 29.36 | ok |
| cogzilla-cog (P) | 4.78 | 0.219 [0.214, 0.238] | 2.098 [2.032, 2.248] | 2.101 [2.004, 2.313] | 5.0 | 268.9 | 206.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 12 | 12 | 33.08 |
| skarve-skv | 214.03 | 8.50 | terrio | 38 | none | -136.03 |
| skarve-cog | 99.94 | 8.46 | skarve | 6 | 6 | 147.28 |
| skarve-cog | 99.94 | 8.46 | terrio | 18 | none | -21.84 |
| exact-feature-cog | 99.94 | 8.46 | skarve | 6 | 6 | 127.35 |
| exact-feature-cog | 99.94 | 8.46 | terrio | 25 | none | -41.76 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 11 | 11 | 26.66 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 11 | 12 | 12.54 |
| exact-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -156.57 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 23 | none | -36.69 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 6 | 6 | 126.06 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | 25 | none | -43.05 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 11 | 10 | 29.84 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | no finite | none | -259.41 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -428.52 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 14 | none | -3.56 |
| terrio-cog | 99.94 | 8.46 | skarve | 6 | 6 | 140.40 |
| terrio-cog | 99.94 | 8.46 | terrio | 19 | none | -28.71 |
| cogzilla-cog | 99.94 | 8.46 | skarve | 6 | 6 | 114.23 |
| cogzilla-cog | 99.94 | 8.46 | terrio | 32 | none | -54.88 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 14 | none | -1.94 |

### stores_2 · First 2 proxy stores · 1 CPU

WorldPop · Djibouti · 2 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.97 | — | 12.563 [12.184, 13.110] | 12.064 [11.729, 12.367] | 35.9 | 80.7 | 14.98 | ok |
| exact-feature | 19.80 | 0.561 [0.520, 0.582] | 6.975 [6.713, 7.427] | 6.724 [6.380, 6.985] | 19.8 | 119.3 | 84.31 | ok |
| exact-raster | 35.24 | 0.989 [0.970, 1.003] | 12.293 [12.032, 13.255] | 11.924 [11.789, 12.261] | 35.1 | 139.2 | 84.46 | ok |
| gdal-feature | 20.87 | 0.588 [0.568, 0.593] | 7.442 [7.262, 7.479] | 7.050 [6.544, 7.236] | 20.9 | 119.7 | 80.16 | ok |
| gdal-raster | 73.09 | 2.035 [1.994, 2.099] | 25.529 [25.084, 26.900] | 24.682 [24.001, 25.634] | 73.1 | 173.6 | 80.57 | ok |
| terrio | 12.58 | 0.344 [0.318, 0.371] | 4.307 [3.947, 5.124] | 4.199 [3.789, 4.654] | 12.5 | 132.0 | 29.45 | ok |
| cogzilla | 17.26 | 0.478 [0.464, 0.500] | 6.096 [5.814, 6.364] | 5.822 [5.673, 5.975] | 17.2 | 280.2 | 206.48 | ok |
| skarve-skv (P) | 2.84 | 0.080 [0.076, 0.082] | — | 0.960 [0.891, 0.976] | 2.8 | 55.2 | 14.87 | ok |
| skarve-cog (P) | 2.95 | 0.083 [0.081, 0.085] | 1.042 [1.025, 1.122] | — | 2.9 | 66.6 | 14.89 | ok |
| exact-feature-cog (P) | 4.70 | 0.132 [0.124, 0.135] | 1.658 [1.562, 1.689] | 1.565 [1.479, 1.609] | 4.6 | 105.3 | 84.21 | ok |
| exact-raster-cog (P) | 27.37 | 0.765 [0.749, 0.780] | 9.645 [9.241, 9.952] | 9.264 [8.923, 9.383] | 27.3 | 130.0 | 84.35 | ok |
| gdal-feature-cog (P) | 4.67 | 0.131 [0.128, 0.135] | 1.635 [1.599, 1.719] | 1.578 [1.496, 1.656] | 4.6 | 105.1 | 80.48 | ok |
| gdal-raster-cog (P) | 60.26 | 1.682 [1.404, 1.795] | 21.142 [17.636, 22.449] | 20.476 [15.611, 21.595] | 60.2 | 180.3 | 80.53 | ok |
| terrio-cog (P) | 2.79 | 0.079 [0.077, 0.082] | 0.984 [0.952, 1.061] | 0.934 [0.881, 1.011] | 2.8 | 116.9 | 29.46 | ok |
| cogzilla-cog (P) | 5.99 | 0.166 [0.160, 0.179] | 2.117 [2.049, 2.276] | 2.013 [1.947, 2.134] | 5.9 | 261.9 | 206.50 | ok |

### stores_2 · First 2 proxy stores · 2 CPUs

WorldPop · Djibouti · 2 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.29 | — | 11.937 [11.461, 12.273] | 11.409 [11.082, 11.885] | 35.6 | 98.9 | 14.89 | ok |
| exact-feature | 20.96 | 0.593 [0.566, 0.613] | 7.130 [6.823, 7.307] | 6.710 [6.541, 7.087] | 21.0 | 125.1 | 84.47 | ok |
| exact-raster | 27.60 | 0.795 [0.780, 0.804] | 9.468 [9.101, 9.541] | 9.054 [8.808, 9.533] | 47.3 | 145.1 | 84.35 | ok |
| gdal-feature | 21.19 | 0.604 [0.566, 0.614] | 7.220 [6.875, 7.343] | 6.877 [6.665, 7.039] | 21.2 | 137.8 | 80.49 | ok |
| gdal-raster | 64.33 | 1.859 [1.843, 1.880] | 21.992 [21.543, 22.497] | 21.213 [20.563, 22.298] | 111.4 | 169.0 | 80.42 | ok |
| terrio | 13.63 | 0.382 [0.365, 0.394] | 4.652 [4.244, 4.780] | 4.334 [4.223, 4.539] | 14.7 | 145.0 | 29.46 | ok |
| cogzilla | 17.55 | 0.501 [0.494, 0.517] | 5.938 [5.707, 6.133] | 5.738 [5.561, 6.128] | 17.7 | 280.8 | 206.61 | ok |
| skarve-skv (P) | 2.96 | 0.084 [0.081, 0.087] | — | 0.968 [0.923, 1.022] | 3.2 | 56.3 | 14.88 | ok |
| skarve-cog (P) | 3.06 | 0.088 [0.084, 0.090] | 1.033 [0.978, 1.083] | — | 3.4 | 67.5 | 14.88 | ok |
| exact-feature-cog (P) | 4.74 | 0.135 [0.126, 0.139] | 1.582 [1.532, 1.634] | 1.566 [1.478, 1.599] | 4.7 | 107.6 | 84.59 | ok |
| exact-raster-cog (P) | 20.74 | 0.597 [0.582, 0.606] | 7.056 [6.945, 7.131] | 6.820 [6.764, 7.112] | 37.3 | 127.6 | 84.52 | ok |
| gdal-feature-cog (P) | 4.76 | 0.135 [0.128, 0.140] | 1.611 [1.547, 1.659] | 1.587 [1.485, 1.615] | 4.8 | 106.8 | 80.29 | ok |
| gdal-raster-cog (P) | 52.00 | 1.486 [1.464, 1.515] | 17.621 [16.991, 17.934] | 17.080 [16.232, 18.107] | 92.5 | 147.2 | 80.25 | ok |
| terrio-cog (P) | 3.45 | 0.100 [0.091, 0.106] | 1.162 [1.134, 1.251] | 1.167 [1.109, 1.203] | 4.6 | 123.1 | 29.35 | ok |
| cogzilla-cog (P) | 5.89 | 0.169 [0.165, 0.172] | 2.007 [1.973, 2.038] | 1.948 [1.875, 2.016] | 6.0 | 265.0 | 206.67 | ok |

### stores_2 · First 2 proxy stores · 4 CPUs

WorldPop · Djibouti · 2 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.79 | — | 12.355 [11.986, 12.557] | 11.928 [11.755, 12.662] | 35.1 | 174.9 | 14.87 | ok |
| exact-feature | 21.09 | 0.605 [0.553, 0.615] | 7.396 [6.846, 7.590] | 7.192 [6.740, 7.452] | 21.1 | 142.1 | 84.65 | ok |
| exact-raster | 17.11 | 0.492 [0.475, 0.505] | 5.978 [5.863, 6.319] | 5.937 [5.756, 6.133] | 49.6 | 160.6 | 84.56 | ok |
| gdal-feature | 20.86 | 0.604 [0.566, 0.615] | 7.369 [7.025, 7.613] | 7.237 [6.875, 7.329] | 20.9 | 145.5 | 80.39 | ok |
| gdal-raster | 41.38 | 1.161 [1.135, 1.210] | 14.280 [14.016, 15.048] | 14.165 [13.771, 14.672] | 115.7 | 184.2 | 80.34 | ok |
| terrio | 13.17 | 0.379 [0.348, 0.410] | 4.618 [4.354, 5.060] | 4.520 [4.375, 4.732] | 15.4 | 140.1 | 29.45 | ok |
| cogzilla | 17.00 | 0.487 [0.460, 0.509] | 5.981 [5.805, 6.284] | 5.977 [5.732, 6.141] | 17.3 | 276.8 | 206.55 | ok |
| skarve-skv (P) | 2.85 | 0.081 [0.080, 0.083] | — | 0.980 [0.940, 1.030] | 3.2 | 63.4 | 14.98 | ok |
| skarve-cog (P) | 2.91 | 0.084 [0.079, 0.085] | 1.021 [0.971, 1.064] | — | 3.3 | 75.3 | 14.98 | ok |
| exact-feature-cog (P) | 4.66 | 0.133 [0.129, 0.136] | 1.638 [1.605, 1.678] | 1.595 [1.542, 1.658] | 4.7 | 114.2 | 84.41 | ok |
| exact-raster-cog (P) | 12.73 | 0.362 [0.351, 0.383] | 4.537 [4.300, 4.614] | 4.421 [4.256, 4.576] | 37.5 | 128.6 | 84.27 | ok |
| gdal-feature-cog (P) | 4.59 | 0.133 [0.128, 0.136] | 1.628 [1.588, 1.672] | 1.609 [1.529, 1.683] | 4.6 | 111.4 | 80.29 | ok |
| gdal-raster-cog (P) | 32.77 | 0.937 [0.911, 0.962] | 11.550 [11.204, 11.841] | 11.397 [11.016, 11.714] | 96.2 | 152.5 | 80.24 | ok |
| terrio-cog (P) | 3.68 | 0.105 [0.093, 0.107] | 1.289 [1.171, 1.343] | 1.234 [1.208, 1.277] | 5.9 | 133.0 | 29.36 | ok |
| cogzilla-cog (P) | 5.86 | 0.168 [0.167, 0.169] | 2.076 [1.989, 2.106] | 2.011 [1.952, 2.115] | 6.1 | 268.9 | 206.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 7 | 7 | 205.86 |
| skarve-skv | 214.03 | 8.50 | terrio | 21 | none | -79.01 |
| skarve-cog | 99.94 | 8.46 | skarve | 4 | 4 | 319.28 |
| skarve-cog | 99.94 | 8.46 | terrio | 10 | 10 | 34.41 |
| exact-feature-cog | 99.94 | 8.46 | skarve | 4 | 4 | 296.57 |
| exact-feature-cog | 99.94 | 8.46 | terrio | 12 | 12 | 11.69 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 7 | 7 | 109.43 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 5 | 5 | 190.95 |
| exact-raster-cog | 99.94 | 8.46 | terrio | 227 | none | -93.92 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 23 | none | -41.96 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 4 | 4 | 296.42 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | 12 | 12 | 11.55 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 7 | 7 | 110.43 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | 50 | none | -73.91 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -358.78 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 12 | 12 | 7.14 |
| terrio-cog | 99.94 | 8.46 | skarve | 4 | 4 | 309.93 |
| terrio-cog | 99.94 | 8.46 | terrio | 11 | 11 | 25.06 |
| cogzilla-cog | 99.94 | 8.46 | skarve | 4 | 4 | 280.45 |
| cogzilla-cog | 99.94 | 8.46 | terrio | 14 | none | -4.42 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 9 | 9 | 47.92 |

### stores_4 · First 4 proxy stores · 1 CPU

WorldPop · Djibouti · 4 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.12 | — | 12.137 [11.250, 12.371] | 11.373 [11.043, 12.016] | 36.1 | 80.7 | 14.98 | ok |
| exact-feature | 20.42 | 0.570 [0.558, 0.614] | 6.899 [6.434, 7.163] | 6.622 [6.162, 7.108] | 20.4 | 119.3 | 84.31 | ok |
| exact-raster | 35.57 | 0.996 [0.973, 1.001] | 11.729 [11.050, 12.188] | 11.367 [10.846, 11.967] | 35.5 | 139.2 | 84.46 | ok |
| gdal-feature | 21.14 | 0.598 [0.588, 0.605] | 7.100 [6.637, 7.360] | 6.815 [6.463, 7.282] | 21.1 | 119.7 | 80.16 | ok |
| gdal-raster | 73.60 | 2.055 [2.018, 2.091] | 24.160 [23.168, 25.095] | 23.903 [22.179, 25.130] | 73.5 | 173.6 | 80.57 | ok |
| terrio | 12.78 | 0.355 [0.333, 0.367] | 4.156 [3.981, 4.495] | 4.064 [3.651, 4.371] | 12.8 | 132.0 | 29.45 | ok |
| cogzilla | 18.20 | 0.515 [0.497, 0.526] | 6.022 [5.774, 6.282] | 5.856 [5.639, 6.225] | 18.2 | 280.2 | 206.48 | ok |
| skarve-skv (P) | 3.02 | 0.082 [0.081, 0.089] | — | 0.972 [0.898, 1.025] | 3.0 | 55.2 | 14.87 | ok |
| skarve-cog (P) | 3.11 | 0.088 [0.083, 0.091] | 1.028 [0.975, 1.114] | — | 3.1 | 66.6 | 14.89 | ok |
| exact-feature-cog (P) | 5.14 | 0.144 [0.139, 0.150] | 1.708 [1.639, 1.813] | 1.604 [1.568, 1.794] | 5.1 | 105.3 | 84.21 | ok |
| exact-raster-cog (P) | 27.40 | 0.764 [0.749, 0.776] | 9.091 [8.727, 9.350] | 8.814 [8.404, 9.179] | 27.3 | 130.0 | 84.35 | ok |
| gdal-feature-cog (P) | 5.02 | 0.139 [0.133, 0.144] | 1.652 [1.539, 1.769] | 1.617 [1.455, 1.651] | 4.9 | 105.1 | 80.48 | ok |
| gdal-raster-cog (P) | 61.63 | 1.702 [1.305, 1.836] | 19.756 [15.675, 21.738] | 17.058 [14.561, 21.282] | 61.6 | 181.0 | 80.53 | ok |
| terrio-cog (P) | 3.27 | 0.094 [0.088, 0.109] | 1.127 [1.058, 1.202] | 1.078 [0.996, 1.228] | 3.2 | 116.9 | 29.46 | ok |
| cogzilla-cog (P) | 7.01 | 0.194 [0.189, 0.197] | 2.298 [2.208, 2.393] | 2.235 [2.130, 2.342] | 6.9 | 262.7 | 206.50 | ok |

### stores_4 · First 4 proxy stores · 2 CPUs

WorldPop · Djibouti · 4 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.88 | — | 11.309 [11.030, 11.845] | 10.525 [10.286, 11.640] | 36.2 | 100.8 | 14.89 | ok |
| exact-feature | 21.31 | 0.608 [0.561, 0.624] | 6.878 [6.373, 7.223] | 6.403 [6.166, 6.729] | 21.3 | 125.1 | 84.47 | ok |
| exact-raster | 28.34 | 0.794 [0.763, 0.811] | 8.947 [8.815, 9.173] | 8.621 [8.233, 8.921] | 48.0 | 145.1 | 84.35 | ok |
| gdal-feature | 21.53 | 0.604 [0.581, 0.612] | 6.831 [6.673, 7.012] | 6.420 [6.239, 6.922] | 21.5 | 137.8 | 80.49 | ok |
| gdal-raster | 65.69 | 1.828 [1.799, 1.879] | 20.679 [20.293, 21.498] | 19.485 [18.742, 21.363] | 110.9 | 169.0 | 80.42 | ok |
| terrio | 13.86 | 0.377 [0.354, 0.411] | 4.378 [3.967, 4.617] | 4.089 [3.759, 4.602] | 15.4 | 145.0 | 29.46 | ok |
| cogzilla | 18.02 | 0.514 [0.502, 0.524] | 5.697 [5.666, 6.128] | 5.391 [5.287, 5.935] | 18.1 | 280.8 | 206.61 | ok |
| skarve-skv (P) | 3.15 | 0.088 [0.084, 0.091] | — | 0.940 [0.913, 1.013] | 3.5 | 56.3 | 14.88 | ok |
| skarve-cog (P) | 3.32 | 0.095 [0.086, 0.097] | 1.064 [0.987, 1.095] | — | 3.6 | 67.5 | 14.88 | ok |
| exact-feature-cog (P) | 5.53 | 0.153 [0.146, 0.158] | 1.734 [1.650, 1.822] | 1.651 [1.582, 1.767] | 5.6 | 107.6 | 84.59 | ok |
| exact-raster-cog (P) | 21.23 | 0.594 [0.576, 0.607] | 6.719 [6.657, 6.871] | 6.320 [6.177, 6.718] | 37.7 | 127.6 | 84.52 | ok |
| gdal-feature-cog (P) | 5.36 | 0.150 [0.146, 0.154] | 1.693 [1.674, 1.737] | 1.629 [1.544, 1.745] | 5.4 | 106.8 | 80.29 | ok |
| gdal-raster-cog (P) | 52.33 | 1.457 [1.424, 1.505] | 16.775 [16.301, 16.953] | 15.766 [15.053, 17.136] | 92.9 | 147.2 | 80.25 | ok |
| terrio-cog (P) | 4.00 | 0.112 [0.106, 0.115] | 1.286 [1.217, 1.329] | 1.185 [1.145, 1.321] | 5.7 | 123.1 | 29.35 | ok |
| cogzilla-cog (P) | 7.08 | 0.199 [0.188, 0.203] | 2.234 [2.190, 2.300] | 2.100 [2.075, 2.259] | 7.2 | 264.9 | 206.67 | ok |

### stores_4 · First 4 proxy stores · 4 CPUs

WorldPop · Djibouti · 4 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.26 | — | 11.968 [11.318, 12.355] | 10.889 [10.657, 12.116] | 35.6 | 174.9 | 14.87 | ok |
| exact-feature | 21.45 | 0.618 [0.570, 0.626] | 7.111 [6.937, 7.496] | 6.708 [6.601, 6.820] | 21.4 | 142.1 | 84.65 | ok |
| exact-raster | 17.92 | 0.506 [0.485, 0.629] | 6.063 [5.742, 7.123] | 5.748 [5.389, 6.602] | 49.8 | 160.6 | 84.56 | ok |
| gdal-feature | 21.85 | 0.612 [0.595, 0.621] | 7.282 [7.020, 7.792] | 6.793 [6.545, 7.173] | 21.9 | 145.5 | 80.39 | ok |
| gdal-raster | 41.35 | 1.161 [1.145, 1.270] | 14.054 [13.150, 14.752] | 12.972 [12.489, 14.206] | 116.3 | 184.2 | 80.34 | ok |
| terrio | 13.87 | 0.383 [0.350, 0.414] | 4.606 [4.208, 4.864] | 4.275 [4.014, 4.618] | 16.4 | 140.1 | 29.45 | ok |
| cogzilla | 18.24 | 0.524 [0.503, 0.529] | 6.046 [5.777, 6.510] | 5.725 [5.592, 5.895] | 18.4 | 276.8 | 206.55 | ok |
| skarve-skv (P) | 3.02 | 0.084 [0.081, 0.088] | — | 0.933 [0.903, 0.969] | 3.4 | 63.4 | 14.98 | ok |
| skarve-cog (P) | 3.19 | 0.092 [0.083, 0.094] | 1.072 [1.032, 1.107] | — | 3.5 | 75.3 | 14.98 | ok |
| exact-feature-cog (P) | 5.44 | 0.153 [0.146, 0.158] | 1.802 [1.749, 1.892] | 1.721 [1.613, 1.751] | 5.5 | 115.1 | 84.41 | ok |
| exact-raster-cog (P) | 13.03 | 0.369 [0.355, 0.374] | 4.378 [4.179, 4.672] | 4.076 [3.988, 4.310] | 38.1 | 128.6 | 84.27 | ok |
| gdal-feature-cog (P) | 5.27 | 0.147 [0.141, 0.154] | 1.740 [1.684, 1.845] | 1.679 [1.554, 1.706] | 5.3 | 111.4 | 80.29 | ok |
| gdal-raster-cog (P) | 33.63 | 0.950 [0.902, 0.986] | 11.320 [10.656, 11.761] | 10.567 [10.089, 10.905] | 96.8 | 152.5 | 80.24 | ok |
| terrio-cog (P) | 4.02 | 0.113 [0.110, 0.115] | 1.298 [1.251, 1.465] | 1.235 [1.172, 1.339] | 6.8 | 133.0 | 29.36 | ok |
| cogzilla-cog (P) | 6.90 | 0.196 [0.191, 0.199] | 2.290 [2.241, 2.462] | 2.139 [2.078, 2.318] | 7.2 | 268.9 | 206.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 7 | 7 | 209.66 |
| skarve-skv | 214.03 | 8.50 | terrio | 20 | none | -76.00 |
| skarve-cog | 99.94 | 8.46 | skarve | 4 | 4 | 321.19 |
| skarve-cog | 99.94 | 8.46 | terrio | 10 | 10 | 35.53 |
| exact-feature-cog | 99.94 | 8.46 | skarve | 4 | 4 | 292.32 |
| exact-feature-cog | 99.94 | 8.46 | terrio | 12 | 13 | 6.65 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 7 | 7 | 106.09 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 5 | 5 | 191.47 |
| exact-raster-cog | 99.94 | 8.46 | terrio | 118 | none | -94.19 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 21 | none | -27.31 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 4 | 4 | 294.30 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | 12 | 13 | 8.63 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 7 | 6 | 118.49 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | 61 | none | -76.91 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -362.57 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 13 | 13 | 9.48 |
| terrio-cog | 99.94 | 8.46 | skarve | 4 | 4 | 310.85 |
| terrio-cog | 99.94 | 8.46 | terrio | 11 | 11 | 25.19 |
| cogzilla-cog | 99.94 | 8.46 | skarve | 4 | 4 | 271.86 |
| cogzilla-cog | 99.94 | 8.46 | terrio | 15 | none | -13.80 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 9 | 9 | 46.28 |

### stores_8 · First 8 proxy stores · 1 CPU

WorldPop · Djibouti · 8 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.08 | — | 14.090 [13.873, 14.285] | 13.560 [12.877, 14.043] | 56.1 | 80.7 | 14.98 | ok |
| exact-feature | 31.34 | 0.550 [0.533, 0.579] | 7.692 [7.621, 8.217] | 7.621 [7.339, 8.073] | 31.3 | 119.3 | 84.31 | ok |
| exact-raster | 36.90 | 0.651 [0.645, 0.681] | 9.110 [9.021, 9.663] | 8.840 [8.631, 9.407] | 36.9 | 139.2 | 84.46 | ok |
| gdal-feature | 33.78 | 0.591 [0.573, 0.607] | 8.334 [8.252, 8.614] | 8.111 [7.698, 8.490] | 33.3 | 119.7 | 80.16 | ok |
| gdal-raster | 73.91 | 1.316 [1.299, 1.356] | 18.436 [18.220, 18.807] | 17.893 [17.246, 18.684] | 73.9 | 173.6 | 80.57 | ok |
| terrio | 19.12 | 0.341 [0.317, 0.367] | 4.819 [4.427, 5.192] | 4.669 [4.272, 5.156] | 19.1 | 132.0 | 29.45 | ok |
| cogzilla | 30.32 | 0.548 [0.531, 0.553] | 7.616 [7.426, 7.854] | 7.412 [7.053, 7.726] | 30.2 | 280.2 | 206.48 | ok |
| skarve-skv (P) | 4.01 | 0.071 [0.070, 0.072] | — | 0.970 [0.920, 0.993] | 4.0 | 55.2 | 14.87 | ok |
| skarve-cog (P) | 4.13 | 0.074 [0.071, 0.078] | 1.031 [1.007, 1.087] | — | 4.1 | 66.6 | 14.89 | ok |
| exact-feature-cog (P) | 7.06 | 0.125 [0.122, 0.129] | 1.762 [1.705, 1.880] | 1.719 [1.616, 1.757] | 7.0 | 105.3 | 84.21 | ok |
| exact-raster-cog (P) | 28.38 | 0.504 [0.499, 0.518] | 7.083 [6.914, 7.328] | 6.835 [6.630, 7.176] | 28.3 | 130.0 | 84.35 | ok |
| gdal-feature-cog (P) | 6.43 | 0.114 [0.110, 0.120] | 1.616 [1.563, 1.707] | 1.538 [1.451, 1.602] | 6.4 | 105.1 | 80.48 | ok |
| gdal-raster-cog (P) | 59.09 | 1.054 [0.728, 1.151] | 14.742 [10.139, 16.439] | 14.619 [9.370, 15.823] | 59.0 | 180.3 | 80.53 | ok |
| terrio-cog (P) | 11.36 | 0.205 [0.186, 0.222] | 2.848 [2.635, 3.153] | 2.857 [2.620, 2.939] | 11.3 | 116.9 | 29.46 | ok |
| cogzilla-cog (P) | 9.83 | 0.175 [0.172, 0.178] | 2.465 [2.407, 2.622] | 2.396 [2.328, 2.484] | 9.8 | 261.9 | 206.50 | ok |

### stores_8 · First 8 proxy stores · 2 CPUs

WorldPop · Djibouti · 8 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.62 | — | 13.638 [13.460, 14.274] | 13.497 [12.497, 13.733] | 57.0 | 98.9 | 14.89 | ok |
| exact-feature | 33.31 | 0.585 [0.566, 0.595] | 7.931 [7.624, 8.556] | 7.561 [7.337, 8.086] | 33.3 | 125.1 | 84.47 | ok |
| exact-raster | 29.15 | 0.515 [0.500, 0.525] | 7.049 [6.964, 7.201] | 6.810 [6.588, 6.911] | 49.0 | 145.1 | 84.35 | ok |
| gdal-feature | 33.80 | 0.580 [0.561, 0.605] | 8.161 [7.532, 8.391] | 7.689 [7.260, 7.981] | 33.8 | 137.8 | 80.49 | ok |
| gdal-raster | 66.23 | 1.174 [1.130, 1.189] | 15.960 [15.830, 16.494] | 15.444 [14.702, 15.711] | 113.3 | 169.0 | 80.42 | ok |
| terrio | 19.85 | 0.347 [0.338, 0.362] | 4.820 [4.577, 4.953] | 4.607 [4.345, 4.684] | 28.0 | 145.0 | 29.46 | ok |
| cogzilla | 30.24 | 0.535 [0.512, 0.550] | 7.395 [7.165, 7.471] | 6.988 [6.777, 7.316] | 30.4 | 280.8 | 206.61 | ok |
| skarve-skv (P) | 4.15 | 0.073 [0.070, 0.074] | — | 0.950 [0.929, 0.984] | 4.5 | 56.3 | 14.88 | ok |
| skarve-cog (P) | 4.32 | 0.074 [0.073, 0.080] | 1.053 [1.016, 1.077] | — | 4.7 | 67.5 | 14.88 | ok |
| exact-feature-cog (P) | 7.21 | 0.127 [0.122, 0.133] | 1.738 [1.698, 1.822] | 1.665 [1.619, 1.750] | 7.2 | 107.6 | 84.59 | ok |
| exact-raster-cog (P) | 22.19 | 0.395 [0.376, 0.399] | 5.367 [5.311, 5.434] | 5.117 [4.979, 5.223] | 38.6 | 127.6 | 84.52 | ok |
| gdal-feature-cog (P) | 6.78 | 0.119 [0.115, 0.123] | 1.652 [1.600, 1.691] | 1.582 [1.488, 1.621] | 6.8 | 106.8 | 80.29 | ok |
| gdal-raster-cog (P) | 52.87 | 0.944 [0.904, 0.954] | 12.753 [12.665, 13.277] | 12.299 [11.851, 12.562] | 93.9 | 147.2 | 80.25 | ok |
| terrio-cog (P) | 8.67 | 0.153 [0.147, 0.168] | 2.103 [2.004, 2.267] | 2.016 [1.942, 2.105] | 15.2 | 123.1 | 29.35 | ok |
| cogzilla-cog (P) | 9.90 | 0.172 [0.169, 0.181] | 2.395 [2.339, 2.421] | 2.288 [2.227, 2.317] | 10.0 | 264.9 | 206.67 | ok |

### stores_8 · First 8 proxy stores · 4 CPUs

WorldPop · Djibouti · 8 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.12 | — | 13.865 [13.531, 14.602] | 13.304 [12.796, 14.176] | 57.5 | 174.9 | 14.87 | ok |
| exact-feature | 33.68 | 0.584 [0.576, 0.593] | 8.050 [7.795, 8.657] | 7.981 [7.416, 8.286] | 33.7 | 142.1 | 84.65 | ok |
| exact-raster | 18.43 | 0.331 [0.315, 0.336] | 4.590 [4.487, 4.646] | 4.371 [4.249, 4.489] | 51.0 | 160.6 | 84.56 | ok |
| gdal-feature | 33.72 | 0.583 [0.570, 0.602] | 8.338 [7.621, 8.627] | 8.113 [7.306, 8.267] | 33.7 | 145.5 | 80.39 | ok |
| gdal-raster | 41.95 | 0.737 [0.711, 0.752] | 10.327 [9.958, 10.638] | 9.801 [9.515, 10.767] | 118.9 | 184.2 | 80.34 | ok |
| terrio | 15.52 | 0.276 [0.265, 0.290] | 3.853 [3.666, 4.149] | 3.801 [3.551, 3.869] | 22.8 | 140.1 | 29.45 | ok |
| cogzilla | 29.92 | 0.529 [0.511, 0.537] | 7.418 [7.273, 7.514] | 7.116 [6.814, 7.239] | 30.2 | 276.8 | 206.55 | ok |
| skarve-skv (P) | 4.03 | 0.072 [0.068, 0.074] | — | 0.946 [0.921, 0.994] | 4.4 | 63.4 | 14.98 | ok |
| skarve-cog (P) | 4.20 | 0.075 [0.071, 0.078] | 1.057 [1.006, 1.085] | — | 4.6 | 75.3 | 14.98 | ok |
| exact-feature-cog (P) | 6.90 | 0.122 [0.117, 0.126] | 1.699 [1.668, 1.749] | 1.663 [1.568, 1.749] | 6.9 | 114.2 | 84.41 | ok |
| exact-raster-cog (P) | 13.92 | 0.250 [0.241, 0.267] | 3.454 [3.368, 3.954] | 3.320 [3.183, 3.641] | 38.7 | 128.6 | 84.27 | ok |
| gdal-feature-cog (P) | 6.65 | 0.118 [0.112, 0.120] | 1.632 [1.598, 1.668] | 1.544 [1.511, 1.657] | 6.7 | 111.4 | 80.29 | ok |
| gdal-raster-cog (P) | 33.67 | 0.599 [0.579, 0.609] | 8.370 [8.178, 8.628] | 8.107 [7.734, 8.356] | 97.2 | 152.5 | 80.24 | ok |
| terrio-cog (P) | 6.10 | 0.107 [0.102, 0.115] | 1.506 [1.448, 1.596] | 1.443 [1.386, 1.585] | 16.6 | 133.0 | 29.36 | ok |
| cogzilla-cog (P) | 9.78 | 0.173 [0.166, 0.177] | 2.414 [2.358, 2.490] | 2.345 [2.239, 2.475] | 10.1 | 268.9 | 206.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 5 | 5 | 471.98 |
| skarve-skv | 214.03 | 8.50 | terrio | 19 | none | -62.47 |
| skarve-cog | 99.94 | 8.46 | skarve | 2 | 2 | 584.14 |
| skarve-cog | 99.94 | 8.46 | terrio | 9 | 9 | 49.69 |
| exact-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 548.83 |
| exact-feature-cog | 99.94 | 8.46 | terrio | 12 | 12 | 14.39 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 4 | 4 | 243.34 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 3 | 3 | 452.64 |
| exact-raster-cog | 99.94 | 8.46 | terrio | 63 | none | -81.80 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 23 | none | -46.13 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 552.65 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | 12 | 11 | 18.20 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 4 | 4 | 246.70 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | 5 | 5 | 196.46 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -337.99 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 13 | 13 | 8.11 |
| terrio-cog | 99.94 | 8.46 | skarve | 2 | 2 | 559.15 |
| terrio-cog | 99.94 | 8.46 | terrio | 11 | 11 | 24.70 |
| cogzilla-cog | 99.94 | 8.46 | skarve | 3 | 3 | 511.31 |
| cogzilla-cog | 99.94 | 8.46 | terrio | 18 | none | -23.14 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 5 | 5 | 160.58 |

### stores_16 · First 16 proxy stores · 1 CPU

WorldPop · Djibouti · 16 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 80.24 | — | 10.948 [10.608, 11.105] | 9.888 [9.722, 9.990] | 80.2 | 80.7 | 14.98 | ok |
| exact-feature | 47.04 | 0.587 [0.579, 0.613] | 6.426 [6.252, 6.681] | 5.757 [5.648, 5.993] | 46.9 | 119.3 | 84.31 | ok |
| exact-raster | 38.51 | 0.475 [0.468, 0.501] | 5.209 [5.052, 5.564] | 4.706 [4.604, 4.907] | 38.1 | 139.2 | 84.46 | ok |
| gdal-feature | 49.33 | 0.616 [0.612, 0.627] | 6.844 [6.597, 6.877] | 6.079 [5.977, 6.344] | 49.3 | 119.7 | 80.16 | ok |
| gdal-raster | 75.52 | 0.934 [0.927, 0.961] | 10.168 [10.048, 10.526] | 9.230 [9.121, 9.515] | 75.1 | 173.6 | 80.57 | ok |
| terrio | 28.06 | 0.348 [0.343, 0.372] | 3.839 [3.643, 4.078] | 3.431 [3.265, 3.699] | 27.7 | 132.0 | 29.45 | ok |
| cogzilla | 46.10 | 0.582 [0.570, 0.591] | 6.259 [6.092, 6.480] | 5.684 [5.586, 5.896] | 46.1 | 280.2 | 206.48 | ok |
| skarve-skv (P) | 7.41 | 0.091 [0.090, 0.094] | — | 0.909 [0.877, 0.933] | 7.3 | 55.2 | 14.87 | ok |
| skarve-cog (P) | 8.11 | 0.101 [0.100, 0.103] | 1.101 [1.072, 1.140] | — | 8.1 | 66.6 | 14.89 | ok |
| exact-feature-cog (P) | 12.52 | 0.157 [0.153, 0.161] | 1.728 [1.646, 1.763] | 1.536 [1.517, 1.568] | 12.4 | 105.3 | 84.21 | ok |
| exact-raster-cog (P) | 30.01 | 0.374 [0.370, 0.381] | 4.074 [4.036, 4.174] | 3.685 [3.642, 3.777] | 30.0 | 130.0 | 84.35 | ok |
| gdal-feature-cog (P) | 10.59 | 0.132 [0.130, 0.135] | 1.443 [1.418, 1.494] | 1.306 [1.279, 1.338] | 10.6 | 105.1 | 80.48 | ok |
| gdal-raster-cog (P) | 66.71 | 0.828 [0.652, 0.865] | 9.111 [7.244, 9.213] | 8.207 [6.355, 8.586] | 66.4 | 180.3 | 80.53 | ok |
| terrio-cog (P) | 25.20 | 0.317 [0.309, 0.326] | 3.430 [3.330, 3.611] | 3.084 [3.053, 3.231] | 25.2 | 116.9 | 29.46 | ok |
| cogzilla-cog (P) | 17.40 | 0.218 [0.216, 0.221] | 2.377 [2.340, 2.410] | 2.147 [2.113, 2.204] | 17.3 | 261.9 | 206.50 | ok |

### stores_16 · First 16 proxy stores · 2 CPUs

WorldPop · Djibouti · 16 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 81.20 | — | 11.042 [10.891, 11.225] | 9.448 [9.199, 9.839] | 81.6 | 98.9 | 14.89 | ok |
| exact-feature | 45.85 | 0.562 [0.548, 0.573] | 6.233 [6.053, 6.369] | 5.268 [5.196, 5.537] | 45.9 | 125.1 | 84.47 | ok |
| exact-raster | 30.62 | 0.377 [0.374, 0.384] | 4.166 [4.114, 4.244] | 3.603 [3.465, 3.695] | 50.1 | 145.1 | 84.35 | ok |
| gdal-feature | 44.55 | 0.557 [0.545, 0.565] | 6.130 [5.887, 6.306] | 5.261 [5.050, 5.504] | 44.6 | 137.9 | 80.49 | ok |
| gdal-raster | 67.47 | 0.831 [0.818, 0.844] | 9.147 [9.017, 9.284] | 7.977 [7.700, 8.117] | 115.0 | 169.0 | 80.42 | ok |
| terrio | 25.87 | 0.320 [0.312, 0.331] | 3.512 [3.437, 3.698] | 3.043 [2.959, 3.138] | 45.2 | 145.0 | 29.46 | ok |
| cogzilla | 46.41 | 0.564 [0.552, 0.583] | 6.280 [6.060, 6.410] | 5.339 [5.262, 5.520] | 46.5 | 280.8 | 206.61 | ok |
| skarve-skv (P) | 7.36 | 0.091 [0.089, 0.092] | — | 0.858 [0.821, 0.888] | 7.7 | 56.3 | 14.88 | ok |
| skarve-cog (P) | 8.61 | 0.106 [0.102, 0.109] | 1.166 [1.126, 1.217] | — | 9.0 | 67.5 | 14.88 | ok |
| exact-feature-cog (P) | 12.54 | 0.155 [0.148, 0.163] | 1.717 [1.661, 1.760] | 1.468 [1.424, 1.522] | 13.3 | 107.6 | 84.59 | ok |
| exact-raster-cog (P) | 23.65 | 0.291 [0.285, 0.296] | 3.209 [3.185, 3.265] | 2.758 [2.634, 2.844] | 40.2 | 127.6 | 84.52 | ok |
| gdal-feature-cog (P) | 11.50 | 0.139 [0.137, 0.142] | 1.545 [1.498, 1.571] | 1.309 [1.279, 1.372] | 11.9 | 106.8 | 80.29 | ok |
| gdal-raster-cog (P) | 54.53 | 0.665 [0.660, 0.671] | 7.366 [7.254, 7.415] | 6.363 [6.078, 6.538] | 95.7 | 147.2 | 80.25 | ok |
| terrio-cog (P) | 17.31 | 0.213 [0.206, 0.218] | 2.345 [2.301, 2.399] | 2.015 [1.970, 2.053] | 32.0 | 123.1 | 29.35 | ok |
| cogzilla-cog (P) | 16.51 | 0.203 [0.200, 0.207] | 2.244 [2.212, 2.257] | 1.913 [1.868, 1.983] | 18.6 | 265.0 | 206.67 | ok |

### stores_16 · First 16 proxy stores · 4 CPUs

WorldPop · Djibouti · 16 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 81.79 | — | 11.204 [10.836, 11.342] | 9.617 [9.398, 10.004] | 82.4 | 174.9 | 14.87 | ok |
| exact-feature | 46.10 | 0.564 [0.559, 0.574] | 6.289 [6.214, 6.471] | 5.448 [5.265, 5.695] | 46.2 | 142.1 | 84.65 | ok |
| exact-raster | 19.97 | 0.246 [0.241, 0.251] | 2.757 [2.668, 2.815] | 2.372 [2.311, 2.461] | 52.1 | 160.6 | 84.56 | ok |
| gdal-feature | 45.05 | 0.557 [0.538, 0.565] | 6.154 [6.008, 6.390] | 5.307 [5.245, 5.572] | 45.1 | 145.5 | 80.39 | ok |
| gdal-raster | 43.18 | 0.528 [0.521, 0.592] | 5.956 [5.838, 6.349] | 5.213 [4.993, 5.474] | 120.3 | 184.2 | 80.34 | ok |
| terrio | 21.52 | 0.261 [0.229, 0.277] | 2.946 [2.593, 3.166] | 2.538 [2.165, 2.688] | 39.2 | 140.1 | 29.45 | ok |
| cogzilla | 46.60 | 0.577 [0.563, 0.587] | 6.485 [6.199, 6.557] | 5.507 [5.375, 5.627] | 46.9 | 276.8 | 206.55 | ok |
| skarve-skv (P) | 7.32 | 0.089 [0.088, 0.092] | — | 0.862 [0.842, 0.893] | 7.9 | 63.4 | 14.98 | ok |
| skarve-cog (P) | 8.43 | 0.104 [0.100, 0.106] | 1.160 [1.120, 1.188] | — | 8.9 | 75.3 | 14.98 | ok |
| exact-feature-cog (P) | 11.51 | 0.141 [0.138, 0.144] | 1.576 [1.543, 1.629] | 1.351 [1.331, 1.430] | 12.2 | 114.2 | 84.41 | ok |
| exact-raster-cog (P) | 15.38 | 0.188 [0.185, 0.194] | 2.117 [2.060, 2.168] | 1.829 [1.796, 1.857] | 40.4 | 128.6 | 84.27 | ok |
| gdal-feature-cog (P) | 10.89 | 0.132 [0.130, 0.137] | 1.479 [1.452, 1.533] | 1.281 [1.249, 1.305] | 11.7 | 111.4 | 80.29 | ok |
| gdal-raster-cog (P) | 35.32 | 0.430 [0.424, 0.457] | 4.860 [4.759, 5.029] | 4.262 [4.135, 4.334] | 98.0 | 152.5 | 80.24 | ok |
| terrio-cog (P) | 10.95 | 0.135 [0.128, 0.144] | 1.487 [1.447, 1.610] | 1.296 [1.272, 1.390] | 33.8 | 133.0 | 29.36 | ok |
| cogzilla-cog (P) | 16.07 | 0.199 [0.193, 0.202] | 2.188 [2.174, 2.245] | 1.905 [1.875, 1.941] | 18.2 | 268.9 | 206.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 3 | 3 | 750.29 |
| skarve-skv | 214.03 | 8.50 | exact-raster | 17 | none | -46.28 |
| skarve-cog | 99.94 | 8.46 | skarve | 2 | 2 | 849.81 |
| skarve-cog | 99.94 | 8.46 | exact-raster | 9 | 9 | 53.24 |
| exact-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 809.72 |
| exact-feature-cog | 99.94 | 8.46 | exact-raster | 12 | 12 | 13.16 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 3 | 3 | 349.61 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 2 | 2 | 758.68 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 22 | none | -37.88 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 818.77 |
| gdal-feature-cog | 99.94 | 8.46 | exact-raster | 12 | 11 | 22.21 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 3 | 3 | 347.10 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | 3 | 3 | 494.01 |
| gdal-raster-cog | 99.94 | 8.46 | exact-raster | no finite | none | -302.55 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 13 | 12 | 14.49 |
| terrio-cog | 99.94 | 8.46 | skarve | 2 | 2 | 814.43 |
| terrio-cog | 99.94 | 8.46 | exact-raster | 12 | 12 | 17.87 |
| terrio-cog | 99.94 | 8.46 | terrio | 10 | 10 | 24.82 |
| cogzilla-cog | 99.94 | 8.46 | skarve | 2 | 2 | 750.10 |
| cogzilla-cog | 99.94 | 8.46 | exact-raster | 26 | none | -46.46 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 4 | 4 | 295.56 |

### stores_32 · First 32 proxy stores · 1 CPU

WorldPop · Djibouti · 32 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 79.98 | — | 7.130 [6.887, 7.229] | 6.080 [5.921, 6.316] | 79.9 | 80.7 | 14.98 | ok |
| exact-feature | 50.39 | 0.624 [0.596, 0.642] | 4.414 [4.311, 4.536] | 3.794 [3.691, 3.933] | 50.3 | 119.3 | 84.31 | ok |
| exact-raster | 41.14 | 0.512 [0.504, 0.531] | 3.633 [3.596, 3.754] | 3.119 [3.059, 3.231] | 41.1 | 139.2 | 84.46 | ok |
| gdal-feature | 52.40 | 0.644 [0.635, 0.662] | 4.584 [4.512, 4.655] | 3.939 [3.893, 4.069] | 52.4 | 119.7 | 80.16 | ok |
| gdal-raster | 77.56 | 0.959 [0.939, 0.978] | 6.798 [6.537, 6.926] | 5.828 [5.619, 6.083] | 77.5 | 173.6 | 80.57 | ok |
| terrio | 30.87 | 0.391 [0.370, 0.400] | 2.749 [2.661, 2.819] | 2.366 [2.240, 2.434] | 30.8 | 132.0 | 29.45 | ok |
| cogzilla | 55.47 | 0.696 [0.675, 0.715] | 4.868 [4.772, 5.013] | 4.185 [4.140, 4.312] | 55.3 | 280.2 | 206.48 | ok |
| skarve-skv (P) | 11.31 | 0.140 [0.138, 0.145] | — | 0.866 [0.841, 0.878] | 11.2 | 55.2 | 14.87 | ok |
| skarve-cog (P) | 13.19 | 0.164 [0.158, 0.169] | 1.154 [1.139, 1.189] | — | 13.2 | 66.6 | 14.89 | ok |
| exact-feature-cog (P) | 20.15 | 0.251 [0.248, 0.256] | 1.793 [1.745, 1.817] | 1.549 [1.507, 1.570] | 20.1 | 105.3 | 84.21 | ok |
| exact-raster-cog (P) | 33.13 | 0.413 [0.405, 0.427] | 2.940 [2.917, 2.972] | 2.537 [2.473, 2.577] | 33.1 | 130.0 | 84.35 | ok |
| gdal-feature-cog (P) | 16.48 | 0.205 [0.201, 0.209] | 1.450 [1.436, 1.463] | 1.258 [1.215, 1.290] | 16.5 | 105.1 | 80.48 | ok |
| gdal-raster-cog (P) | 63.54 | 0.796 [0.625, 0.818] | 5.642 [4.498, 5.949] | 4.832 [3.866, 5.176] | 63.5 | 181.0 | 80.53 | ok |
| terrio-cog (P) | 29.05 | 0.365 [0.350, 0.381] | 2.592 [2.485, 2.698] | 2.202 [2.157, 2.343] | 29.0 | 116.9 | 29.46 | ok |
| cogzilla-cog (P) | 29.85 | 0.371 [0.364, 0.384] | 2.628 [2.590, 2.674] | 2.253 [2.223, 2.343] | 29.8 | 262.7 | 206.50 | ok |

### stores_32 · First 32 proxy stores · 2 CPUs

WorldPop · Djibouti · 32 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 81.66 | — | 7.189 [7.052, 7.356] | 6.066 [5.938, 6.242] | 82.0 | 100.8 | 14.89 | ok |
| exact-feature | 49.88 | 0.603 [0.587, 0.611] | 4.335 [4.158, 4.471] | 3.649 [3.529, 3.795] | 50.0 | 125.1 | 84.47 | ok |
| exact-raster | 34.30 | 0.421 [0.408, 0.424] | 2.987 [2.951, 3.026] | 2.528 [2.505, 2.578] | 53.5 | 145.1 | 84.35 | ok |
| gdal-feature | 48.51 | 0.591 [0.581, 0.599] | 4.251 [4.040, 4.362] | 3.610 [3.485, 3.672] | 48.6 | 137.8 | 80.49 | ok |
| gdal-raster | 70.38 | 0.856 [0.844, 0.866] | 6.183 [6.066, 6.238] | 5.228 [5.139, 5.287] | 117.8 | 169.0 | 80.42 | ok |
| terrio | 27.95 | 0.341 [0.328, 0.353] | 2.462 [2.384, 2.494] | 2.050 [2.031, 2.141] | 48.2 | 145.0 | 29.46 | ok |
| cogzilla | 55.70 | 0.685 [0.670, 0.694] | 4.927 [4.746, 4.971] | 4.134 [4.037, 4.200] | 55.8 | 280.8 | 206.61 | ok |
| skarve-skv (P) | 11.35 | 0.139 [0.136, 0.142] | — | 0.842 [0.839, 0.863] | 11.8 | 56.3 | 14.88 | ok |
| skarve-cog (P) | 13.50 | 0.165 [0.160, 0.168] | 1.187 [1.159, 1.192] | — | 13.9 | 67.5 | 14.88 | ok |
| exact-feature-cog (P) | 19.26 | 0.235 [0.232, 0.240] | 1.691 [1.644, 1.721] | 1.439 [1.398, 1.451] | 21.5 | 107.6 | 84.59 | ok |
| exact-raster-cog (P) | 26.78 | 0.330 [0.323, 0.334] | 2.374 [2.321, 2.397] | 1.999 [1.969, 2.034] | 43.3 | 127.6 | 84.52 | ok |
| gdal-feature-cog (P) | 17.27 | 0.209 [0.206, 0.217] | 1.516 [1.469, 1.535] | 1.283 [1.260, 1.298] | 19.2 | 106.8 | 80.29 | ok |
| gdal-raster-cog (P) | 56.83 | 0.696 [0.685, 0.705] | 4.974 [4.886, 5.042] | 4.186 [4.152, 4.327] | 97.4 | 147.2 | 80.25 | ok |
| terrio-cog (P) | 20.61 | 0.253 [0.248, 0.256] | 1.819 [1.791, 1.830] | 1.537 [1.511, 1.554] | 38.7 | 123.1 | 29.35 | ok |
| cogzilla-cog (P) | 26.96 | 0.333 [0.326, 0.339] | 2.385 [2.372, 2.406] | 2.016 [1.995, 2.049] | 32.3 | 264.9 | 206.67 | ok |

### stores_32 · First 32 proxy stores · 4 CPUs

WorldPop · Djibouti · 32 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 81.45 | — | 7.286 [7.183, 7.420] | 6.082 [6.020, 6.346] | 81.9 | 174.9 | 14.87 | ok |
| exact-feature | 49.21 | 0.602 [0.593, 0.616] | 4.375 [4.264, 4.501] | 3.728 [3.589, 3.825] | 49.3 | 142.1 | 84.65 | ok |
| exact-raster | 23.50 | 0.291 [0.283, 0.299] | 2.099 [2.047, 2.184] | 1.755 [1.735, 1.860] | 55.0 | 160.6 | 84.56 | ok |
| gdal-feature | 48.42 | 0.588 [0.581, 0.598] | 4.286 [4.204, 4.360] | 3.614 [3.579, 3.688] | 48.6 | 145.5 | 80.39 | ok |
| gdal-raster | 45.56 | 0.557 [0.548, 0.646] | 4.082 [3.952, 4.455] | 3.421 [3.355, 3.909] | 120.9 | 184.2 | 80.34 | ok |
| terrio | 19.76 | 0.245 [0.231, 0.276] | 1.800 [1.658, 2.024] | 1.492 [1.409, 1.689] | 38.4 | 140.1 | 29.45 | ok |
| cogzilla | 55.35 | 0.685 [0.670, 0.697] | 4.958 [4.865, 5.019] | 4.194 [4.076, 4.237] | 55.6 | 276.8 | 206.55 | ok |
| skarve-skv (P) | 11.17 | 0.137 [0.135, 0.139] | — | 0.842 [0.827, 0.867] | 11.8 | 63.4 | 14.98 | ok |
| skarve-cog (P) | 13.38 | 0.164 [0.158, 0.166] | 1.188 [1.154, 1.209] | — | 13.9 | 75.3 | 14.98 | ok |
| exact-feature-cog (P) | 18.02 | 0.220 [0.215, 0.224] | 1.613 [1.545, 1.629] | 1.353 [1.309, 1.383] | 20.3 | 115.1 | 84.41 | ok |
| exact-raster-cog (P) | 18.60 | 0.228 [0.222, 0.235] | 1.666 [1.638, 1.697] | 1.404 [1.378, 1.442] | 43.4 | 128.6 | 84.27 | ok |
| gdal-feature-cog (P) | 16.36 | 0.202 [0.197, 0.206] | 1.453 [1.424, 1.495] | 1.235 [1.211, 1.250] | 19.1 | 111.4 | 80.29 | ok |
| gdal-raster-cog (P) | 37.92 | 0.466 [0.457, 0.496] | 3.371 [3.328, 3.706] | 2.900 [2.820, 3.063] | 100.3 | 152.5 | 80.24 | ok |
| terrio-cog (P) | 12.93 | 0.158 [0.152, 0.162] | 1.144 [1.100, 1.209] | 0.965 [0.950, 1.033] | 40.6 | 133.0 | 29.36 | ok |
| cogzilla-cog (P) | 25.95 | 0.317 [0.314, 0.326] | 2.331 [2.280, 2.368] | 1.957 [1.916, 1.989] | 31.2 | 268.9 | 206.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 4 | 4 | 699.32 |
| skarve-skv | 214.03 | 8.50 | terrio | 25 | none | -92.83 |
| skarve-cog | 99.94 | 8.46 | skarve | 2 | 2 | 786.61 |
| skarve-cog | 99.94 | 8.46 | terrio | 16 | none | -5.53 |
| exact-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 726.84 |
| exact-feature-cog | 99.94 | 8.46 | terrio | 58 | none | -65.31 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 4 | 4 | 304.89 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 2 | 2 | 715.49 |
| exact-raster-cog | 99.94 | 8.46 | terrio | 86 | none | -76.65 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 21 | none | -33.03 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 746.62 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | 30 | none | -45.52 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 4 | 4 | 310.67 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | 3 | 3 | 452.00 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -340.14 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 14 | 13 | 3.99 |
| terrio-cog | 99.94 | 8.46 | skarve | 2 | 2 | 790.97 |
| terrio-cog | 99.94 | 8.46 | terrio | 15 | none | -1.18 |
| cogzilla-cog | 99.94 | 8.46 | skarve | 2 | 2 | 621.75 |
| cogzilla-cog | 99.94 | 8.46 | terrio | no finite | none | -170.39 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 4 | 4 | 282.42 |

### stores_64 · First 64 proxy stores · 1 CPU

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.09 | — | 4.942 [4.917, 4.980] | 4.191 [4.116, 4.313] | 82.1 | 80.7 | 14.98 | ok |
| exact-feature | 57.30 | 0.685 [0.676, 0.736] | 3.389 [3.345, 3.558] | 2.928 [2.818, 2.997] | 57.3 | 119.3 | 84.31 | ok |
| exact-raster | 47.64 | 0.577 [0.570, 0.582] | 2.849 [2.803, 2.875] | 2.417 [2.358, 2.466] | 47.6 | 139.2 | 84.46 | ok |
| gdal-feature | 56.82 | 0.690 [0.688, 0.700] | 3.409 [3.374, 3.460] | 2.888 [2.840, 2.961] | 56.8 | 119.7 | 80.16 | ok |
| gdal-raster | 83.11 | 1.003 [0.989, 1.020] | 4.953 [4.890, 5.045] | 4.208 [4.139, 4.281] | 83.1 | 173.6 | 80.57 | ok |
| terrio | 36.23 | 0.438 [0.424, 0.458] | 2.158 [2.088, 2.257] | 1.854 [1.800, 1.923] | 36.2 | 132.0 | 29.45 | ok |
| cogzilla | 73.29 | 0.890 [0.867, 0.895] | 4.367 [4.280, 4.434] | 3.689 [3.637, 3.784] | 73.2 | 280.2 | 206.48 | ok |
| skarve-skv (P) | 16.62 | 0.202 [0.201, 0.203] | — | 0.849 [0.838, 0.869] | 16.6 | 55.2 | 14.87 | ok |
| skarve-cog (P) | 19.55 | 0.239 [0.232, 0.243] | 1.177 [1.151, 1.193] | — | 19.5 | 66.6 | 14.89 | ok |
| exact-feature-cog (P) | 32.43 | 0.391 [0.381, 0.399] | 1.931 [1.894, 1.966] | 1.635 [1.608, 1.678] | 32.4 | 105.3 | 84.21 | ok |
| exact-raster-cog (P) | 39.35 | 0.476 [0.467, 0.488] | 2.361 [2.318, 2.411] | 2.015 [1.945, 2.060] | 39.4 | 130.0 | 84.35 | ok |
| gdal-feature-cog (P) | 25.52 | 0.309 [0.304, 0.313] | 1.530 [1.509, 1.543] | 1.299 [1.276, 1.342] | 25.5 | 105.1 | 80.48 | ok |
| gdal-raster-cog (P) | 71.84 | 0.876 [0.730, 0.944] | 4.321 [3.593, 4.612] | 3.622 [3.010, 4.006] | 71.8 | 181.0 | 80.53 | ok |
| terrio-cog (P) | 38.60 | 0.466 [0.458, 0.476] | 2.287 [2.263, 2.351] | 1.941 [1.916, 1.997] | 38.5 | 116.9 | 29.46 | ok |
| cogzilla-cog (P) | 52.24 | 0.632 [0.623, 0.645] | 3.110 [3.077, 3.178] | 2.672 [2.603, 2.696] | 52.1 | 262.7 | 206.50 | ok |

### stores_64 · First 64 proxy stores · 2 CPUs

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.59 | — | 5.050 [4.962, 5.108] | 4.180 [4.064, 4.289] | 84.0 | 100.8 | 14.89 | ok |
| exact-feature | 55.81 | 0.666 [0.662, 0.697] | 3.382 [3.301, 3.466] | 2.832 [2.724, 2.913] | 55.9 | 125.1 | 84.47 | ok |
| exact-raster | 40.60 | 0.486 [0.477, 0.497] | 2.457 [2.430, 2.479] | 2.043 [2.002, 2.087] | 60.7 | 145.1 | 84.35 | ok |
| gdal-feature | 53.93 | 0.645 [0.639, 0.656] | 3.259 [3.220, 3.340] | 2.718 [2.632, 2.776] | 54.1 | 137.8 | 80.49 | ok |
| gdal-raster | 74.76 | 0.901 [0.881, 0.914] | 4.531 [4.492, 4.595] | 3.746 [3.715, 3.825] | 122.0 | 169.0 | 80.42 | ok |
| terrio | 30.82 | 0.370 [0.358, 0.380] | 1.846 [1.827, 1.905] | 1.555 [1.498, 1.572] | 53.8 | 145.0 | 29.46 | ok |
| cogzilla | 72.64 | 0.891 [0.855, 0.898] | 4.458 [4.368, 4.496] | 3.677 [3.614, 3.754] | 72.8 | 280.8 | 206.61 | ok |
| skarve-skv (P) | 16.52 | 0.198 [0.196, 0.202] | — | 0.834 [0.811, 0.848] | 17.0 | 56.3 | 14.88 | ok |
| skarve-cog (P) | 19.91 | 0.239 [0.233, 0.246] | 1.199 [1.180, 1.233] | — | 20.4 | 67.5 | 14.88 | ok |
| exact-feature-cog (P) | 32.10 | 0.384 [0.375, 0.400] | 1.954 [1.904, 1.982] | 1.618 [1.569, 1.649] | 34.5 | 107.6 | 84.59 | ok |
| exact-raster-cog (P) | 33.12 | 0.400 [0.392, 0.406] | 2.006 [1.999, 2.041] | 1.670 [1.642, 1.707] | 49.6 | 127.6 | 84.52 | ok |
| gdal-feature-cog (P) | 27.84 | 0.334 [0.322, 0.341] | 1.673 [1.639, 1.714] | 1.388 [1.366, 1.412] | 30.2 | 106.8 | 80.29 | ok |
| gdal-raster-cog (P) | 61.91 | 0.742 [0.734, 0.751] | 3.745 [3.688, 3.787] | 3.124 [3.053, 3.170] | 102.7 | 147.2 | 80.25 | ok |
| terrio-cog (P) | 27.08 | 0.324 [0.322, 0.330] | 1.647 [1.602, 1.665] | 1.364 [1.326, 1.384] | 51.2 | 123.1 | 29.35 | ok |
| cogzilla-cog (P) | 48.98 | 0.587 [0.575, 0.596] | 2.947 [2.932, 2.977] | 2.456 [2.413, 2.506] | 55.3 | 265.0 | 206.67 | ok |

### stores_64 · First 64 proxy stores · 4 CPUs

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.58 | — | 5.040 [4.874, 5.103] | 4.196 [4.125, 4.376] | 84.1 | 174.9 | 14.87 | ok |
| exact-feature | 56.69 | 0.671 [0.651, 0.687] | 3.413 [3.260, 3.458] | 2.847 [2.801, 2.898] | 56.8 | 142.1 | 84.65 | ok |
| exact-raster | 29.32 | 0.350 [0.346, 0.363] | 1.769 [1.745, 1.819] | 1.498 [1.475, 1.520] | 62.0 | 160.6 | 84.56 | ok |
| gdal-feature | 53.95 | 0.636 [0.628, 0.658] | 3.240 [3.157, 3.291] | 2.714 [2.664, 2.778] | 54.1 | 145.5 | 80.39 | ok |
| gdal-raster | 51.10 | 0.619 [0.596, 0.628] | 3.072 [3.014, 3.242] | 2.574 [2.531, 2.718] | 126.4 | 184.2 | 80.34 | ok |
| terrio | 22.51 | 0.271 [0.250, 0.295] | 1.369 [1.272, 1.500] | 1.117 [1.045, 1.238] | 44.3 | 140.1 | 29.45 | ok |
| cogzilla | 72.61 | 0.885 [0.841, 0.897] | 4.376 [4.251, 4.512] | 3.678 [3.620, 3.720] | 72.9 | 276.8 | 206.55 | ok |
| skarve-skv (P) | 16.59 | 0.198 [0.196, 0.205] | — | 0.847 [0.822, 0.860] | 17.3 | 63.4 | 14.98 | ok |
| skarve-cog (P) | 19.71 | 0.238 [0.229, 0.242] | 1.181 [1.163, 1.217] | — | 20.4 | 75.3 | 14.98 | ok |
| exact-feature-cog (P) | 29.40 | 0.352 [0.346, 0.355] | 1.774 [1.743, 1.789] | 1.467 [1.451, 1.514] | 32.2 | 115.1 | 84.41 | ok |
| exact-raster-cog (P) | 25.09 | 0.303 [0.295, 0.311] | 1.524 [1.491, 1.544] | 1.274 [1.243, 1.309] | 50.1 | 128.6 | 84.27 | ok |
| gdal-feature-cog (P) | 26.17 | 0.313 [0.307, 0.320] | 1.577 [1.553, 1.592] | 1.333 [1.295, 1.356] | 29.2 | 111.4 | 80.29 | ok |
| gdal-raster-cog (P) | 43.01 | 0.514 [0.507, 0.532] | 2.597 [2.557, 2.649] | 2.211 [2.138, 2.251] | 106.0 | 152.5 | 80.24 | ok |
| terrio-cog (P) | 16.32 | 0.195 [0.191, 0.201] | 0.974 [0.944, 1.018] | 0.822 [0.803, 0.844] | 52.9 | 133.0 | 29.36 | ok |
| cogzilla-cog (P) | 47.95 | 0.577 [0.561, 0.584] | 2.863 [2.816, 2.929] | 2.415 [2.385, 2.444] | 54.2 | 268.9 | 206.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 4 | 4 | 653.38 |
| skarve-skv | 214.03 | 8.50 | terrio | 37 | none | -127.93 |
| skarve-cog | 99.94 | 8.46 | skarve | 2 | 2 | 726.78 |
| skarve-cog | 99.94 | 8.46 | terrio | 36 | none | -54.54 |
| exact-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 603.44 |
| exact-feature-cog | 99.94 | 8.46 | terrio | no finite | none | -177.87 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 4 | 4 | 247.61 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 2 | 2 | 655.05 |
| exact-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -126.27 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 24 | none | -41.47 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 2 | 2 | 643.09 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | no finite | none | -138.23 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 4 | 4 | 254.98 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | 3 | 3 | 420.66 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -360.66 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 13 | 12 | 9.12 |
| terrio-cog | 99.94 | 8.46 | skarve | 2 | 2 | 771.08 |
| terrio-cog | 99.94 | 8.46 | terrio | 17 | none | -10.23 |
| cogzilla-cog | 99.94 | 8.46 | skarve | 3 | 3 | 363.37 |
| cogzilla-cog | 99.94 | 8.46 | terrio | no finite | none | -417.94 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 5 | 4 | 226.23 |

### stores_128 · First 128 proxy stores · 1 CPU

WorldPop · Djibouti · 128 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.87 | — | 3.413 [3.329, 3.462] | 2.951 [2.930, 2.990] | 84.8 | 80.9 | 14.98 | ok |
| exact-feature | 69.96 | 0.825 [0.815, 0.861] | 2.822 [2.774, 2.889] | 2.437 [2.411, 2.522] | 69.9 | 119.3 | 84.31 | ok |
| exact-raster | 60.28 | 0.704 [0.700, 0.732] | 2.425 [2.400, 2.440] | 2.094 [2.067, 2.145] | 59.9 | 139.2 | 84.46 | ok |
| gdal-feature | 67.52 | 0.792 [0.783, 0.815] | 2.721 [2.667, 2.740] | 2.348 [2.323, 2.399] | 67.5 | 119.7 | 80.16 | ok |
| gdal-raster | 93.13 | 1.095 [1.084, 1.119] | 3.710 [3.676, 3.796] | 3.223 [3.215, 3.290] | 93.1 | 173.6 | 80.57 | ok |
| terrio | 44.66 | 0.530 [0.492, 0.537] | 1.807 [1.686, 1.835] | 1.567 [1.478, 1.584] | 44.6 | 132.0 | 29.45 | ok |
| cogzilla | 109.25 | 1.292 [1.273, 1.305] | 4.374 [4.313, 4.464] | 3.813 [3.759, 3.869] | 109.2 | 280.2 | 206.48 | ok |
| skarve-skv (P) | 24.98 | 0.293 [0.289, 0.300] | — | 0.870 [0.862, 0.880] | 25.0 | 55.2 | 14.87 | ok |
| skarve-cog (P) | 28.64 | 0.339 [0.334, 0.341] | 1.150 [1.136, 1.160] | — | 28.6 | 66.6 | 14.89 | ok |
| exact-feature-cog (P) | 52.50 | 0.616 [0.611, 0.625] | 2.101 [2.076, 2.120] | 1.825 [1.807, 1.852] | 52.5 | 105.3 | 84.21 | ok |
| exact-raster-cog (P) | 51.81 | 0.609 [0.601, 0.612] | 2.065 [2.038, 2.109] | 1.798 [1.765, 1.826] | 51.8 | 130.0 | 84.35 | ok |
| gdal-feature-cog (P) | 41.26 | 0.490 [0.480, 0.497] | 1.663 [1.630, 1.679] | 1.437 [1.420, 1.459] | 41.1 | 105.1 | 80.48 | ok |
| gdal-raster-cog (P) | 83.32 | 0.986 [0.850, 0.996] | 3.309 [2.907, 3.412] | 2.912 [2.524, 2.960] | 83.3 | 180.3 | 80.53 | ok |
| terrio-cog (P) | 48.15 | 0.560 [0.539, 0.582] | 1.902 [1.809, 1.991] | 1.654 [1.597, 1.729] | 47.2 | 116.9 | 29.46 | ok |
| cogzilla-cog (P) | 93.68 | 1.111 [1.098, 1.126] | 3.772 [3.700, 3.841] | 3.263 [3.249, 3.359] | 93.6 | 261.5 | 206.50 | ok |

### stores_128 · First 128 proxy stores · 2 CPUs

WorldPop · Djibouti · 128 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.17 | — | 2.601 [2.578, 2.628] | 2.232 [2.210, 2.247] | 102.4 | 98.9 | 14.89 | ok |
| exact-feature | 70.50 | 1.255 [1.229, 1.273] | 3.277 [3.190, 3.340] | 2.821 [2.744, 2.846] | 70.6 | 125.1 | 84.47 | ok |
| exact-raster | 52.96 | 0.943 [0.936, 0.953] | 2.456 [2.439, 2.491] | 2.104 [2.091, 2.123] | 72.9 | 145.1 | 84.35 | ok |
| gdal-feature | 64.50 | 1.143 [1.137, 1.157] | 3.001 [2.941, 3.015] | 2.567 [2.523, 2.586] | 64.7 | 137.8 | 80.49 | ok |
| gdal-raster | 86.49 | 1.527 [1.521, 1.551] | 3.997 [3.953, 4.053] | 3.410 [3.362, 3.485] | 132.2 | 169.0 | 80.42 | ok |
| terrio | 36.59 | 0.653 [0.641, 0.676] | 1.703 [1.669, 1.762] | 1.460 [1.432, 1.508] | 64.6 | 145.0 | 29.46 | ok |
| cogzilla | 109.55 | 1.959 [1.911, 1.985] | 5.057 [5.023, 5.161] | 4.350 [4.253, 4.426] | 109.7 | 280.8 | 206.61 | ok |
| skarve-skv (P) | 21.54 | 0.384 [0.381, 0.388] | — | 0.859 [0.841, 0.872] | 28.0 | 56.3 | 14.88 | ok |
| skarve-cog (P) | 25.14 | 0.448 [0.445, 0.453] | 1.165 [1.147, 1.189] | — | 32.5 | 67.5 | 14.88 | ok |
| exact-feature-cog (P) | 54.61 | 0.963 [0.960, 0.977] | 2.513 [2.496, 2.552] | 2.158 [2.125, 2.183] | 58.6 | 107.6 | 84.59 | ok |
| exact-raster-cog (P) | 45.93 | 0.816 [0.810, 0.825] | 2.125 [2.102, 2.151] | 1.822 [1.812, 1.833] | 62.4 | 127.6 | 84.52 | ok |
| gdal-feature-cog (P) | 45.64 | 0.811 [0.801, 0.826] | 2.128 [2.077, 2.161] | 1.819 [1.788, 1.861] | 49.4 | 106.8 | 80.29 | ok |
| gdal-raster-cog (P) | 72.12 | 1.281 [1.276, 1.294] | 3.350 [3.312, 3.373] | 2.865 [2.821, 2.888] | 113.3 | 147.2 | 80.25 | ok |
| terrio-cog (P) | 33.89 | 0.607 [0.588, 0.614] | 1.580 [1.528, 1.601] | 1.341 [1.316, 1.380] | 63.2 | 123.1 | 29.35 | ok |
| cogzilla-cog (P) | 89.53 | 1.595 [1.587, 1.606] | 4.162 [4.122, 4.197] | 3.557 [3.527, 3.604] | 98.1 | 264.9 | 206.67 | ok |

### stores_128 · First 128 proxy stores · 4 CPUs

WorldPop · Djibouti · 128 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.78 | — | 2.347 [2.131, 2.726] | 2.047 [1.905, 2.315] | 84.6 | 174.9 | 14.87 | ok |
| exact-feature | 69.53 | 1.420 [1.274, 1.561] | 3.316 [3.236, 3.530] | 2.969 [2.893, 3.038] | 69.7 | 142.1 | 84.65 | ok |
| exact-raster | 42.26 | 0.861 [0.771, 0.955] | 2.060 [1.985, 2.159] | 1.816 [1.745, 1.910] | 74.8 | 160.6 | 84.56 | ok |
| gdal-feature | 64.90 | 1.298 [1.168, 1.444] | 3.108 [3.046, 3.272] | 2.751 [2.674, 2.844] | 65.1 | 145.5 | 80.39 | ok |
| gdal-raster | 60.56 | 1.335 [1.130, 1.356] | 2.954 [2.858, 3.067] | 2.580 [2.528, 2.679] | 137.6 | 184.2 | 80.34 | ok |
| terrio | 26.58 | 0.525 [0.450, 0.610] | 1.289 [1.166, 1.366] | 1.133 [1.006, 1.186] | 58.4 | 140.1 | 29.45 | ok |
| cogzilla | 108.64 | 2.185 [1.898, 2.451] | 5.273 [5.099, 5.482] | 4.665 [4.520, 4.736] | 108.9 | 276.8 | 206.55 | ok |
| skarve-skv (P) | 20.54 | 0.426 [0.367, 0.469] | — | 0.872 [0.850, 0.905] | 26.7 | 63.4 | 14.98 | ok |
| skarve-cog (P) | 23.35 | 0.489 [0.432, 0.525] | 1.147 [1.105, 1.176] | — | 29.5 | 75.3 | 14.98 | ok |
| exact-feature-cog (P) | 49.62 | 1.017 [0.877, 1.107] | 2.389 [2.367, 2.457] | 2.103 [2.063, 2.162] | 53.7 | 114.2 | 84.41 | ok |
| exact-raster-cog (P) | 37.61 | 0.783 [0.679, 0.831] | 1.829 [1.767, 1.903] | 1.616 [1.542, 1.649] | 63.1 | 128.6 | 84.27 | ok |
| gdal-feature-cog (P) | 43.33 | 0.905 [0.771, 0.960] | 2.105 [2.049, 2.161] | 1.837 [1.792, 1.898] | 48.0 | 111.4 | 80.29 | ok |
| gdal-raster-cog (P) | 53.55 | 1.173 [0.973, 1.190] | 2.615 [2.517, 2.744] | 2.316 [2.218, 2.390] | 116.2 | 152.5 | 80.24 | ok |
| terrio-cog (P) | 19.54 | 0.410 [0.346, 0.435] | 0.958 [0.899, 0.976] | 0.832 [0.810, 0.837] | 65.7 | 133.0 | 29.36 | ok |
| cogzilla-cog (P) | 87.72 | 1.800 [1.577, 1.958] | 4.244 [4.104, 4.422] | 3.755 [3.666, 3.856] | 96.2 | 268.9 | 206.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 8 | 8 | 162.83 |
| skarve-skv | 214.03 | 8.50 | terrio | 36 | none | -138.56 |
| skarve-cog | 99.94 | 8.46 | skarve | 4 | 4 | 238.60 |
| skarve-cog | 99.94 | 8.46 | terrio | 32 | none | -62.78 |
| exact-feature-cog | 99.94 | 8.46 | skarve | no finite | none | -99.33 |
| exact-feature-cog | 99.94 | 8.46 | terrio | no finite | none | -400.72 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 6 | 6 | 161.11 |
| exact-raster-cog | 99.94 | 8.46 | skarve | 9 | 8 | 54.69 |
| exact-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -246.69 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 22 | none | -32.17 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | 19 | none | -18.64 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | no finite | none | -320.03 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 5 | 5 | 178.52 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | no finite | none | -159.67 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -461.06 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 15 | none | -7.61 |
| terrio-cog | 99.94 | 8.46 | skarve | 4 | 4 | 288.21 |
| terrio-cog | 99.94 | 8.46 | terrio | 15 | none | -13.18 |
| cogzilla-cog | 99.94 | 8.46 | skarve | no finite | none | -600.28 |
| cogzilla-cog | 99.94 | 8.46 | terrio | no finite | none | -901.67 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 5 | 5 | 174.30 |

### stores_256 · First 256 proxy stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 90.38 | — | 2.638 [2.603, 2.664] | 2.341 [2.313, 2.360] | 90.4 | 80.7 | 14.98 | ok |
| exact-feature | 95.21 | 1.066 [1.050, 1.085] | 2.803 [2.755, 2.860] | 2.495 [2.437, 2.538] | 95.1 | 119.3 | 84.31 | ok |
| exact-raster | 84.51 | 0.940 [0.915, 0.958] | 2.466 [2.436, 2.509] | 2.193 [2.181, 2.224] | 84.4 | 139.2 | 84.46 | ok |
| gdal-feature | 87.70 | 0.977 [0.967, 0.986] | 2.563 [2.528, 2.617] | 2.283 [2.228, 2.320] | 87.6 | 119.7 | 80.16 | ok |
| gdal-raster | 112.34 | 1.238 [1.223, 1.269] | 3.268 [3.216, 3.311] | 2.907 [2.865, 2.948] | 112.2 | 173.6 | 80.57 | ok |
| terrio | 61.10 | 0.669 [0.663, 0.690] | 1.771 [1.736, 1.789] | 1.577 [1.559, 1.587] | 61.1 | 132.0 | 29.45 | ok |
| cogzilla | 182.13 | 2.012 [1.990, 2.058] | 5.320 [5.243, 5.412] | 4.743 [4.672, 4.789] | 181.2 | 280.2 | 206.48 | ok |
| skarve-skv (P) | 34.27 | 0.379 [0.375, 0.384] | — | 0.889 [0.879, 0.900] | 34.2 | 55.2 | 14.87 | ok |
| skarve-cog (P) | 38.58 | 0.427 [0.424, 0.432] | 1.124 [1.111, 1.138] | — | 38.6 | 66.6 | 14.89 | ok |
| exact-feature-cog (P) | 82.91 | 0.926 [0.914, 0.935] | 2.424 [2.404, 2.464] | 2.163 [2.131, 2.195] | 82.9 | 105.3 | 84.21 | ok |
| exact-raster-cog (P) | 76.00 | 0.840 [0.831, 0.854] | 2.221 [2.194, 2.259] | 1.976 [1.945, 1.992] | 75.6 | 130.0 | 84.35 | ok |
| gdal-feature-cog (P) | 64.65 | 0.715 [0.711, 0.720] | 1.882 [1.865, 1.917] | 1.673 [1.662, 1.696] | 64.6 | 105.1 | 80.48 | ok |
| gdal-raster-cog (P) | 94.77 | 1.053 [1.006, 1.128] | 2.787 [2.668, 3.004] | 2.508 [2.327, 2.651] | 94.7 | 180.3 | 80.53 | ok |
| terrio-cog (P) | 62.61 | 0.702 [0.681, 0.715] | 1.826 [1.790, 1.877] | 1.639 [1.595, 1.669] | 62.6 | 116.9 | 29.46 | ok |
| cogzilla-cog (P) | 170.48 | 1.895 [1.866, 1.916] | 4.975 [4.892, 5.060] | 4.403 [4.370, 4.485] | 170.5 | 262.7 | 206.50 | ok |

### stores_256 · First 256 proxy stores · 2 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 61.46 | — | 2.297 [2.289, 2.321] | 1.985 [1.970, 2.015] | 108.4 | 98.9 | 14.89 | ok |
| exact-feature | 95.95 | 1.579 [1.546, 1.595] | 3.615 [3.585, 3.665] | 3.124 [3.101, 3.161] | 96.2 | 125.1 | 84.47 | ok |
| exact-raster | 78.23 | 1.275 [1.261, 1.288] | 2.928 [2.906, 2.982] | 2.547 [2.511, 2.584] | 97.3 | 145.1 | 84.35 | ok |
| gdal-feature | 85.44 | 1.405 [1.386, 1.424] | 3.226 [3.167, 3.270] | 2.797 [2.748, 2.839] | 85.7 | 137.8 | 80.49 | ok |
| gdal-raster | 104.51 | 1.723 [1.701, 1.755] | 3.978 [3.899, 4.015] | 3.401 [3.382, 3.498] | 151.3 | 169.0 | 80.42 | ok |
| terrio | 49.59 | 0.815 [0.805, 0.827] | 1.887 [1.844, 1.904] | 1.619 [1.602, 1.650] | 88.4 | 145.0 | 29.46 | ok |
| cogzilla | 180.28 | 2.960 [2.938, 3.013] | 6.821 [6.756, 6.919] | 5.901 [5.864, 5.941] | 180.4 | 280.8 | 206.61 | ok |
| skarve-skv (P) | 26.48 | 0.435 [0.431, 0.437] | — | 0.864 [0.856, 0.875] | 40.3 | 56.3 | 14.88 | ok |
| skarve-cog (P) | 30.73 | 0.504 [0.496, 0.508] | 1.157 [1.142, 1.168] | — | 44.6 | 67.5 | 14.88 | ok |
| exact-feature-cog (P) | 86.74 | 1.423 [1.407, 1.443] | 3.290 [3.235, 3.317] | 2.834 [2.800, 2.870] | 90.7 | 107.6 | 84.59 | ok |
| exact-raster-cog (P) | 71.17 | 1.155 [1.140, 1.177] | 2.666 [2.634, 2.728] | 2.313 [2.273, 2.340] | 88.0 | 127.6 | 84.52 | ok |
| gdal-feature-cog (P) | 72.06 | 1.176 [1.166, 1.201] | 2.727 [2.657, 2.768] | 2.356 [2.301, 2.393] | 76.3 | 107.0 | 80.29 | ok |
| gdal-raster-cog (P) | 91.39 | 1.504 [1.494, 1.514] | 3.458 [3.425, 3.494] | 2.974 [2.948, 3.028] | 132.7 | 147.2 | 80.25 | ok |
| terrio-cog (P) | 46.52 | 0.760 [0.750, 0.771] | 1.751 [1.726, 1.774] | 1.519 [1.486, 1.533] | 86.6 | 123.1 | 29.35 | ok |
| cogzilla-cog (P) | 165.61 | 2.702 [2.684, 2.728] | 6.219 [6.185, 6.306] | 5.385 [5.327, 5.433] | 174.2 | 265.0 | 206.67 | ok |

### stores_256 · First 256 proxy stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.82 | — | 2.287 [2.139, 2.377] | 1.936 [1.903, 2.080] | 153.8 | 174.9 | 14.87 | ok |
| exact-feature | 95.33 | 1.711 [1.613, 1.757] | 3.834 [3.735, 3.915] | 3.345 [3.261, 3.437] | 95.5 | 142.1 | 84.65 | ok |
| exact-raster | 67.08 | 1.221 [1.116, 1.242] | 2.658 [2.613, 2.747] | 2.344 [2.290, 2.380] | 99.4 | 160.6 | 84.56 | ok |
| gdal-feature | 85.38 | 1.538 [1.449, 1.582] | 3.424 [3.338, 3.481] | 2.971 [2.922, 3.043] | 85.7 | 145.5 | 80.39 | ok |
| gdal-raster | 81.37 | 1.449 [1.373, 1.509] | 3.244 [3.213, 3.366] | 2.817 [2.760, 2.912] | 156.4 | 184.2 | 80.34 | ok |
| terrio | 31.41 | 0.568 [0.520, 0.599] | 1.255 [1.216, 1.311] | 1.091 [1.066, 1.145] | 81.0 | 140.1 | 29.45 | ok |
| cogzilla | 181.15 | 3.266 [3.100, 3.301] | 7.344 [7.125, 7.382] | 6.325 [6.220, 6.468] | 181.5 | 276.8 | 206.55 | ok |
| skarve-skv (P) | 24.95 | 0.437 [0.421, 0.467] | — | 0.862 [0.839, 0.897] | 38.8 | 63.4 | 14.98 | ok |
| skarve-cog (P) | 28.62 | 0.516 [0.481, 0.526] | 1.161 [1.114, 1.192] | — | 42.9 | 75.3 | 14.98 | ok |
| exact-feature-cog (P) | 81.59 | 1.473 [1.373, 1.500] | 3.233 [3.177, 3.325] | 2.824 [2.767, 2.881] | 86.0 | 115.1 | 84.41 | ok |
| exact-raster-cog (P) | 62.57 | 1.115 [1.062, 1.139] | 2.498 [2.463, 2.551] | 2.187 [2.135, 2.211] | 86.9 | 128.6 | 84.27 | ok |
| gdal-feature-cog (P) | 69.86 | 1.260 [1.176, 1.276] | 2.796 [2.695, 2.848] | 2.427 [2.361, 2.476] | 74.9 | 111.4 | 80.29 | ok |
| gdal-raster-cog (P) | 73.16 | 1.304 [1.252, 1.336] | 2.957 [2.878, 3.054] | 2.560 [2.487, 2.643] | 136.8 | 152.5 | 80.24 | ok |
| terrio-cog (P) | 26.78 | 0.485 [0.463, 0.500] | 1.080 [1.045, 1.170] | 0.938 [0.900, 1.019] | 90.0 | 133.0 | 29.36 | ok |
| cogzilla-cog (P) | 164.05 | 2.945 [2.782, 2.996] | 6.542 [6.429, 6.710] | 5.658 [5.609, 5.813] | 172.6 | 268.9 | 206.36 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 214.03 | 8.50 | skarve | 7 | 7 | 197.54 |
| skarve-skv | 214.03 | 8.50 | terrio | 34 | none | -124.12 |
| skarve-cog | 99.94 | 8.46 | skarve | 4 | 4 | 264.01 |
| skarve-cog | 99.94 | 8.46 | terrio | 36 | none | -57.64 |
| exact-feature-cog | 99.94 | 8.46 | skarve | no finite | none | -415.54 |
| exact-feature-cog | 99.94 | 8.46 | terrio | no finite | none | -737.20 |
| exact-feature-cog | 99.94 | 8.46 | exact-feature | 8 | 7 | 90.68 |
| exact-raster-cog | 99.94 | 8.46 | skarve | no finite | none | -174.88 |
| exact-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -496.54 |
| exact-raster-cog | 99.94 | 8.46 | exact-raster | 23 | none | -42.49 |
| gdal-feature-cog | 99.94 | 8.46 | skarve | no finite | none | -265.79 |
| gdal-feature-cog | 99.94 | 8.46 | terrio | no finite | none | -587.45 |
| gdal-feature-cog | 99.94 | 8.46 | gdal-feature | 7 | 7 | 103.98 |
| gdal-raster-cog | 99.94 | 8.46 | skarve | no finite | none | -318.40 |
| gdal-raster-cog | 99.94 | 8.46 | terrio | no finite | none | -640.06 |
| gdal-raster-cog | 99.94 | 8.46 | gdal-raster | 13 | none | -0.41 |
| terrio-cog | 99.94 | 8.46 | skarve | 4 | 4 | 281.75 |
| terrio-cog | 99.94 | 8.46 | terrio | 22 | none | -39.91 |
| cogzilla-cog | 99.94 | 8.46 | skarve | no finite | none | -1,491.09 |
| cogzilla-cog | 99.94 | 8.46 | terrio | no finite | none | -1,812.75 |
| cogzilla-cog | 99.94 | 8.46 | cogzilla | 6 | 6 | 137.33 |

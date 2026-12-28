# Later replication and additional public hosts · `3071aa4`

[Report](../RECHECK.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/recheck/export/cells.csv) · [Paired records](../data/recheck/export/pairs.csv) · [Preprocessing](../data/recheck/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/recheck/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Later replication on a fresh public runner · [temporal](../data/recheck/public/temporal/measured/temporal)

AMD EPYC 7763 64-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/08608369ad04b1e4c4cd68514303367d83e7591e)

[Workflow 52344840994](https://github.com/FlorentCf/skarve/actions/runs/52344840994) · [Measured build and worker](../data/recheck/public/temporal/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.80 | — | 5.343 [5.191, 5.570] | 13.2 | 141.8 | ok |
| skarve-skv (P) | 2.42 | 0.187 [0.180, 0.193] | — | 2.8 | 136.1 | ok |
| exact-feature | 13.36 | 1.048 [1.033, 1.054] | 5.491 [5.424, 5.616] | 13.4 | 97.3 | ok |
| exact-raster | 21.85 | 1.700 [1.683, 1.782] | 9.113 [8.882, 9.561] | 67.0 | 141.7 | ok |
| gdal-feature | 13.31 | 1.044 [1.028, 1.054] | 5.519 [5.415, 5.603] | 13.3 | 96.9 | ok |
| gdal-raster | 57.12 | 4.248 [3.996, 4.511] | 23.326 [21.355, 23.848] | 159.4 | 177.7 | ok |
| exactextractr | 29.43 | 2.266 [2.200, 2.355] | 11.953 [11.569, 12.739] | 29.0 | 587.0 | ok |
| terra | 102.04 | — | — | 102.0 | 245.1 | different definition · Ellipsoidal cell fraction · max scaled error 4.47e-09 |
| terrio | 12.22 | 0.924 [0.904, 0.964] | 5.004 [4.774, 5.147] | 14.4 | 79.7 | ok |
| cogzilla | 17.50 | 1.358 [1.349, 1.395] | 7.231 [7.050, 7.340] | 17.8 | 250.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 223.53 | 8.50 | skarve | 22 | none | -85.94 |
| skarve-skv | 223.53 | 8.50 | terrio | 23 | none | -96.44 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.71 | — | 5.279 [5.116, 5.595] | 12.7 | 148.1 | ok |
| skarve-skv (P) | 2.43 | 0.189 [0.179, 0.195] | — | 2.4 | 136.8 | ok |
| exact-feature | 13.30 | 1.048 [1.007, 1.055] | 5.523 [5.332, 5.651] | 13.3 | 97.1 | ok |
| exact-raster | 55.42 | 3.842 [3.370, 4.718] | 22.614 [17.679, 24.440] | 55.4 | 133.5 | ok |
| gdal-feature | 13.39 | 1.056 [1.015, 1.065] | 5.501 [5.383, 5.679] | 13.3 | 97.0 | ok |
| gdal-raster | 87.93 | 6.677 [6.608, 6.957] | 35.935 [34.740, 37.260] | 87.9 | 169.7 | ok |
| exactextractr | 29.69 | 2.276 [2.225, 2.399] | 11.963 [11.727, 12.970] | 30.0 | 587.1 | ok |
| terra | 101.90 | — | — | 102.0 | 245.1 | different definition · Ellipsoidal cell fraction · max scaled error 4.47e-09 |
| terrio | 11.68 | 0.915 [0.877, 0.939] | 4.809 [4.664, 4.922] | 11.6 | 79.8 | ok |
| cogzilla | 17.34 | 1.366 [1.287, 1.384] | 7.156 [7.038, 7.309] | 17.3 | 251.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 391.37 | 8.50 | skarve | 39 | none | -252.38 |
| skarve-skv | 391.37 | 8.50 | terrio | 43 | none | -268.60 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.77 | — | 7.163 [7.053, 7.215] | 52.2 | 152.7 | ok |
| skarve-skv (P) | 7.24 | 0.140 [0.139, 0.142] | — | 7.7 | 136.8 | ok |
| exact-feature | 29.04 | 0.565 [0.544, 0.567] | 4.035 [3.911, 4.091] | 55.9 | 123.7 | ok |
| exact-raster | 29.56 | 0.575 [0.567, 0.583] | 4.100 [4.008, 4.240] | 74.8 | 151.2 | ok |
| gdal-feature | 27.97 | 0.541 [0.531, 0.557] | 3.855 [3.817, 3.942] | 55.6 | 130.0 | ok |
| gdal-raster | 64.31 | 1.240 [1.217, 1.267] | 8.816 [8.747, 8.990] | 176.8 | 179.5 | ok |
| exactextractr | 49.52 | 0.954 [0.909, 1.037] | 6.930 [6.442, 7.345] | 79.0 | 622.0 | ok |
| terra | 9,828.14 | — | — | 9,825.0 | 1,211.6 | different definition · Ellipsoidal cell fraction · max scaled error 5.08e-11 |
| terrio | 31.14 | 0.610 [0.586, 0.635] | 4.306 [4.229, 4.563] | 43.5 | 113.6 | ok |
| cogzilla | 53.91 | 1.039 [1.015, 1.088] | 7.363 [7.277, 7.851] | 87.6 | 342.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 223.53 | 8.50 | skarve | 6 | 6 | 352.65 |
| skarve-skv | 223.53 | 8.50 | gdal-feature | 11 | 11 | 51.70 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 49.79 | — | 7.006 [6.579, 7.167] | 49.7 | 152.8 | ok |
| skarve-skv (P) | 7.15 | 0.143 [0.140, 0.152] | — | 7.1 | 137.9 | ok |
| exact-feature | 48.16 | 0.966 [0.959, 0.975] | 6.717 [6.553, 6.880] | 48.1 | 109.1 | ok |
| exact-raster | 61.20 | 1.247 [1.033, 1.286] | 8.170 [7.275, 8.793] | 61.2 | 139.4 | ok |
| gdal-feature | 48.19 | 0.968 [0.963, 1.005] | 6.757 [6.611, 6.938] | 48.1 | 114.4 | ok |
| gdal-raster | 94.93 | 1.927 [1.895, 1.955] | 13.350 [12.606, 13.915] | 94.9 | 171.8 | ok |
| exactextractr | 61.16 | 1.223 [1.191, 1.298] | 8.556 [8.247, 9.377] | 61.0 | 608.4 | ok |
| terra | 9,784.02 | — | — | 9,777.0 | 1,251.3 | different definition · Ellipsoidal cell fraction · max scaled error 5.08e-11 |
| terrio | 39.61 | 0.786 [0.766, 0.852] | 5.579 [5.453, 5.690] | 39.6 | 97.6 | ok |
| cogzilla | 69.30 | 1.388 [1.310, 1.456] | 9.550 [9.166, 10.011] | 69.2 | 307.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 391.37 | 8.50 | skarve | 10 | 10 | 160.46 |
| skarve-skv | 391.37 | 8.50 | terrio | 13 | 12 | 32.25 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 75.22 | — | 3.114 [3.065, 3.154] | 75.6 | 154.5 | ok |
| skarve-skv (P) | 24.08 | 0.321 [0.317, 0.326] | — | 25.3 | 139.5 | ok |
| exact-feature | 59.39 | 0.788 [0.773, 0.799] | 2.434 [2.395, 2.519] | 59.5 | 116.5 | ok |
| exact-raster | 39.55 | 0.526 [0.513, 0.564] | 1.635 [1.605, 1.782] | 84.0 | 142.7 | ok |
| gdal-feature | 51.99 | 0.690 [0.687, 0.775] | 2.160 [2.105, 2.374] | 52.0 | 117.0 | ok |
| gdal-raster | 68.03 | 0.904 [0.889, 0.913] | 2.799 [2.741, 2.872] | 172.3 | 178.8 | ok |
| exactextractr | 69.10 | 0.915 [0.876, 1.009] | 2.887 [2.725, 3.073] | 98.0 | 659.7 | ok |
| terra | 3,065.61 | — | — | 3,065.0 | 272.1 | different definition · Ellipsoidal cell fraction · max scaled error 5.41e-09 |
| terrio | 50.64 | 0.673 [0.657, 0.744] | 2.091 [2.033, 2.352] | 81.1 | 117.1 | ok |
| cogzilla | 98.63 | 1.309 [1.300, 1.322] | 4.085 [3.993, 4.150] | 98.9 | 262.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 223.53 | 8.50 | skarve | 5 | 5 | 439.97 |
| skarve-skv | 223.53 | 8.50 | exact-raster | 15 | none | -6.25 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.69 | — | 3.021 [3.003, 3.059] | 73.6 | 155.3 | ok |
| skarve-skv (P) | 24.22 | 0.331 [0.327, 0.333] | — | 24.2 | 138.7 | ok |
| exact-feature | 60.21 | 0.817 [0.794, 0.823] | 2.469 [2.375, 2.515] | 60.1 | 106.4 | ok |
| exact-raster | 59.42 | 0.807 [0.802, 0.975] | 2.450 [2.422, 2.968] | 59.4 | 134.4 | ok |
| gdal-feature | 51.14 | 0.695 [0.690, 0.720] | 2.114 [2.084, 2.169] | 51.1 | 109.7 | ok |
| gdal-raster | 101.25 | 1.371 [1.358, 1.403] | 4.155 [4.049, 4.237] | 101.2 | 170.4 | ok |
| exactextractr | 89.37 | 1.212 [1.102, 1.271] | 3.606 [3.297, 3.838] | 88.0 | 645.1 | ok |
| terra | 3,070.88 | — | — | 3,071.0 | 271.1 | different definition · Ellipsoidal cell fraction · max scaled error 5.41e-09 |
| terrio | 67.42 | 0.907 [0.889, 0.928] | 2.764 [2.696, 2.817] | 67.4 | 96.0 | ok |
| cogzilla | 101.24 | 1.374 [1.367, 1.384] | 4.164 [4.153, 4.192] | 101.2 | 264.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 391.37 | 8.50 | skarve | 8 | 8 | 248.17 |
| skarve-skv | 391.37 | 8.50 | gdal-feature | 15 | none | -30.92 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.63 | — | 0.997 [0.948, 1.068] | 59.0 | 152.0 | ok |
| skarve-skv (P) | 28.71 | 1.003 [0.936, 1.055] | — | 62.5 | 153.2 | ok |
| exact-feature | 85.90 | 2.999 [2.696, 3.105] | 3.013 [2.638, 3.063] | 85.9 | 94.8 | ok |
| exact-raster | 61.82 | 2.169 [1.958, 2.224] | 2.148 [1.893, 2.208] | 61.8 | 97.5 | ok |
| gdal-feature | 37.73 | 1.322 [1.208, 1.349] | 1.313 [1.148, 1.333] | 37.7 | 92.9 | ok |
| gdal-raster | 36.06 | 1.249 [1.144, 1.296] | 1.250 [1.103, 1.274] | 36.1 | 95.9 | ok |
| exactextractr | 142.47 | 4.846 [4.392, 5.198] | 4.925 [4.759, 5.096] | 143.0 | 607.6 | ok |
| terra | 2,084.83 | — | — | 2,085.0 | 254.8 | different definition · Ellipsoidal cell fraction · max scaled error 1.36e-07 |
| terrio | 45.43 | 1.603 [1.450, 1.637] | 1.613 [1.393, 1.640] | 160.8 | 90.6 | ok |
| cogzilla | 120.27 | 4.215 [3.815, 4.340] | 4.187 [3.694, 4.262] | 120.6 | 245.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.59 | 0.12 | skarve | no finite | none | -9.67 |
| skarve-skv | 7.59 | 0.12 | gdal-raster | 2 | 2 | 74.91 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.15 | — | 0.998 [0.982, 1.020] | 55.1 | 149.1 | ok |
| skarve-skv (P) | 55.26 | 1.002 [0.981, 1.019] | — | 55.2 | 149.8 | ok |
| exact-feature | 85.15 | 1.545 [1.515, 1.599] | 1.542 [1.513, 1.566] | 85.1 | 95.0 | ok |
| exact-raster | 62.39 | 1.127 [1.113, 1.169] | 1.128 [1.111, 1.149] | 62.4 | 97.8 | ok |
| gdal-feature | 36.80 | 0.676 [0.656, 0.698] | 0.664 [0.655, 0.696] | 36.7 | 92.9 | ok |
| gdal-raster | 35.59 | 0.652 [0.635, 0.661] | 0.642 [0.628, 0.657] | 35.6 | 96.0 | ok |
| exactextractr | 139.08 | 2.503 [2.490, 2.575] | 2.505 [2.476, 2.569] | 139.0 | 607.5 | ok |
| terra | 2,073.24 | — | — | 2,073.0 | 255.0 | different definition · Ellipsoidal cell fraction · max scaled error 1.36e-07 |
| terrio | 103.09 | 1.862 [1.849, 1.928] | 1.867 [1.819, 1.911] | 103.1 | 85.3 | ok |
| cogzilla | 120.70 | 2.191 [2.144, 2.235] | 2.186 [2.136, 2.215] | 120.6 | 247.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.88 | 0.12 | skarve | no finite | none | -12.61 |
| skarve-skv | 7.88 | 0.12 | gdal-raster | no finite | none | -263.79 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.77 | — | 0.964 [0.940, 1.053] | 5.6 | 136.4 | ok |
| skarve-skv (P) | 4.85 | 1.038 [0.950, 1.063] | — | 5.6 | 137.2 | ok |
| exact-feature | 8.47 | 1.777 [1.730, 1.834] | 1.746 [1.709, 1.831] | 10.9 | 92.1 | ok |
| exact-raster | 8.36 | 1.760 [1.670, 1.794] | 1.737 [1.658, 1.767] | 12.5 | 92.1 | ok |
| gdal-feature | 7.81 | 1.656 [1.557, 1.690] | 1.631 [1.573, 1.670] | 10.5 | 91.7 | ok |
| gdal-raster | 9.02 | 1.864 [1.790, 1.947] | 1.866 [1.778, 1.935] | 16.3 | 92.4 | ok |
| exactextractr | 27.61 | 5.764 [5.560, 6.602] | 5.748 [5.552, 6.209] | 30.0 | 589.0 | ok |
| terra | 815.17 | — | — | 815.0 | 266.6 | different definition · Ellipsoidal cell fraction · max scaled error 1.24e-07 |
| terrio | 4.78 | 1.019 [0.987, 1.116] | 0.990 [0.967, 1.130] | 9.9 | 70.9 | ok |
| cogzilla | 12.81 | 2.657 [2.623, 2.777] | 2.674 [2.555, 2.729] | 14.0 | 243.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.40 | 0.06 | skarve | no finite | none | -6.80 |
| skarve-skv | 6.40 | 0.06 | terrio | no finite | none | -4.29 |

### coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.87 | — | 1.011 [0.977, 1.061] | 4.8 | 137.2 | ok |
| skarve-skv (P) | 4.77 | 0.989 [0.942, 1.024] | — | 4.7 | 137.2 | ok |
| exact-feature | 7.21 | 1.485 [1.415, 1.506] | 1.467 [1.459, 1.557] | 7.2 | 91.6 | ok |
| exact-raster | 7.06 | 1.422 [1.378, 1.461] | 1.467 [1.417, 1.494] | 7.0 | 91.5 | ok |
| gdal-feature | 6.17 | 1.274 [1.227, 1.292] | 1.292 [1.254, 1.318] | 6.1 | 91.2 | ok |
| gdal-raster | 6.51 | 1.331 [1.273, 1.371] | 1.349 [1.313, 1.378] | 6.5 | 91.9 | ok |
| exactextractr | 26.36 | 5.402 [5.278, 6.205] | 5.579 [5.313, 6.086] | 26.0 | 587.5 | ok |
| terra | 817.74 | — | — | 817.0 | 266.7 | different definition · Ellipsoidal cell fraction · max scaled error 1.24e-07 |
| terrio | 4.99 | 1.022 [1.008, 1.053] | 1.036 [1.002, 1.069] | 5.0 | 68.9 | ok |
| cogzilla | 12.78 | 2.612 [2.569, 2.713] | 2.658 [2.561, 2.744] | 12.7 | 242.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.00 | 0.06 | skarve | 62 | none | -4.76 |
| skarve-skv | 6.00 | 0.06 | terrio | 28 | none | -3.59 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.26 | — | 1.031 [0.996, 1.048] | 178.9 | 174.0 | ok |
| skarve-skv (P) | 51.44 | 0.970 [0.954, 1.004] | — | 182.1 | 149.5 | ok |
| exact-feature | 467.13 | 8.813 [8.683, 8.850] | 9.028 [8.814, 9.160] | 474.3 | 134.7 | ok |
| exact-raster | 267.51 | 5.037 [4.949, 5.074] | 5.200 [4.992, 5.227] | 296.6 | 147.1 | ok |
| gdal-feature | 100.52 | 1.902 [1.841, 1.955] | 1.926 [1.828, 2.006] | 111.4 | 124.4 | ok |
| gdal-raster | 78.10 | 1.470 [1.434, 1.487] | 1.515 [1.452, 1.534] | 162.2 | 166.9 | ok |
| exactextractr | 793.48 | 14.813 [14.593, 15.283] | 15.213 [14.989, 15.927] | 825.0 | 932.8 | ok |
| terra | 57,530.59 | — | — | 57,527.0 | 246.7 | different definition · Ellipsoidal cell fraction · max scaled error 1e-07 |
| terrio | 63.98 | 1.203 [1.170, 1.258] | 1.243 [1.182, 1.304] | 205.8 | 171.7 | ok |
| cogzilla | 755.17 | 14.127 [14.056, 14.337] | 14.581 [14.173, 14.806] | 755.4 | 302.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 77.93 | 2.21 | skarve | 43 | none | -64.09 |
| skarve-skv | 77.93 | 2.21 | terrio | 7 | 7 | 83.46 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 150.40 | — | 1.095 [1.074, 1.103] | 150.4 | 178.5 | ok |
| skarve-skv (P) | 137.16 | 0.913 [0.907, 0.931] | — | 137.1 | 191.2 | ok |
| exact-feature | 432.00 | 2.868 [2.830, 2.924] | 3.151 [3.067, 3.196] | 431.9 | 121.3 | ok |
| exact-raster | 279.15 | 1.863 [1.844, 1.884] | 2.030 [2.020, 2.043] | 279.1 | 146.8 | ok |
| gdal-feature | 58.19 | 0.388 [0.381, 0.394] | 0.424 [0.420, 0.431] | 58.1 | 119.7 | ok |
| gdal-raster | 109.65 | 0.728 [0.706, 0.749] | 0.791 [0.731, 0.828] | 109.6 | 186.6 | ok |
| exactextractr | 816.13 | 5.397 [5.332, 5.517] | 5.914 [5.771, 6.105] | 816.0 | 900.4 | ok |
| terra | 57,756.13 | — | — | 57,750.0 | 245.9 | different definition · Ellipsoidal cell fraction · max scaled error 1e-07 |
| terrio | 132.33 | 0.880 [0.869, 0.895] | 0.963 [0.928, 0.975] | 132.3 | 142.0 | ok |
| cogzilla | 738.76 | 4.939 [4.867, 4.988] | 5.397 [5.278, 5.423] | 738.7 | 298.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 133.91 | 2.21 | skarve | 11 | 12 | 15.81 |
| skarve-skv | 133.91 | 2.21 | gdal-feature | no finite | none | -1,163.94 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 59.26 | — | 1.456 [1.392, 1.521] | 129.6 | 184.1 | ok |
| skarve-skv (P) | 40.72 | 0.687 [0.658, 0.718] | — | 82.4 | 145.9 | ok |
| exact-feature | 140.26 | 2.384 [2.252, 2.475] | 3.445 [3.380, 3.527] | 140.6 | 126.8 | ok |
| exact-raster | 95.64 | 1.633 [1.531, 1.678] | 2.354 [2.329, 2.396] | 141.3 | 144.0 | ok |
| gdal-feature | 111.28 | 1.889 [1.783, 1.952] | 2.745 [2.711, 2.764] | 111.8 | 128.0 | ok |
| gdal-raster | 105.34 | 1.806 [1.695, 1.887] | 2.588 [2.568, 2.668] | 208.5 | 179.6 | ok |
| exactextractr | 191.81 | 3.293 [2.971, 3.629] | 4.708 [4.326, 5.106] | 237.0 | 948.0 | ok |
| terra | 22,654.15 | — | — | 22,652.0 | 258.7 | different definition · Ellipsoidal cell fraction · max scaled error 1.66e-08 |
| terrio | 46.55 | 0.786 [0.753, 0.859] | 1.143 [1.108, 1.176] | 120.6 | 140.1 | ok |
| cogzilla | 255.20 | 4.321 [4.097, 4.476] | 6.272 [6.239, 6.318] | 255.5 | 271.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 223.53 | 8.50 | skarve | 13 | 12 | 17.22 |
| skarve-skv | 223.53 | 8.50 | terrio | 39 | none | -142.72 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 111.76 | — | 1.619 [1.610, 1.627] | 111.7 | 165.0 | ok |
| skarve-skv (P) | 69.34 | 0.618 [0.615, 0.621] | — | 69.3 | 143.0 | ok |
| exact-feature | 140.79 | 1.264 [1.254, 1.274] | 2.037 [2.009, 2.059] | 140.8 | 119.6 | ok |
| exact-raster | 115.24 | 1.031 [1.023, 1.055] | 1.673 [1.659, 1.703] | 115.2 | 135.6 | ok |
| gdal-feature | 112.22 | 1.006 [0.994, 1.019] | 1.614 [1.589, 1.654] | 112.2 | 119.3 | ok |
| gdal-raster | 136.62 | 1.221 [1.216, 1.227] | 1.973 [1.964, 1.983] | 136.6 | 171.6 | ok |
| exactextractr | 213.84 | 1.894 [1.747, 1.986] | 3.066 [2.830, 3.245] | 213.0 | 927.2 | ok |
| terra | 22,840.62 | — | — | 22,837.0 | 258.8 | different definition · Ellipsoidal cell fraction · max scaled error 1.66e-08 |
| terrio | 85.08 | 0.752 [0.739, 0.763] | 1.223 [1.180, 1.235] | 84.1 | 136.5 | ok |
| cogzilla | 258.53 | 2.317 [2.276, 2.322] | 3.730 [3.670, 3.754] | 258.5 | 272.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 391.37 | 8.50 | skarve | 10 | 10 | 162.06 |
| skarve-skv | 391.37 | 8.50 | terrio | 25 | none | -199.35 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.54 | — | 1.724 [1.704, 1.796] | 212.2 | 191.9 | ok |
| skarve-skv (P) | 49.13 | 0.580 [0.557, 0.587] | — | 177.3 | 147.2 | ok |
| exact-feature | 441.25 | 5.259 [5.015, 5.318] | 9.063 [8.984, 9.104] | 443.2 | 136.2 | ok |
| exact-raster | 289.95 | 3.438 [3.284, 3.474] | 5.936 [5.898, 5.971] | 335.3 | 162.5 | ok |
| gdal-feature | 217.66 | 2.585 [2.461, 2.669] | 4.453 [4.406, 4.563] | 220.9 | 140.6 | ok |
| gdal-raster | 217.37 | 2.566 [2.499, 2.607] | 4.446 [4.412, 4.464] | 330.1 | 180.3 | ok |
| exactextractr | 627.67 | 7.480 [6.978, 7.677] | 12.842 [12.583, 13.090] | 630.0 | 663.0 | ok |
| terra | 46,064.02 | — | — | 46,050.0 | 251.4 | different definition · Ellipsoidal cell fraction · max scaled error 7.86e-07 |
| terrio | 54.12 | 0.634 [0.612, 0.676] | 1.102 [1.077, 1.153] | 146.3 | 152.8 | ok |
| cogzilla | 598.45 | 7.059 [6.863, 7.181] | 12.190 [12.101, 12.337] | 598.8 | 282.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 223.53 | 8.50 | skarve | 7 | 7 | 245.25 |
| skarve-skv | 223.53 | 8.50 | terrio | 45 | none | -152.73 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 172.42 | — | 1.336 [1.306, 1.347] | 172.4 | 169.9 | ok |
| skarve-skv (P) | 129.36 | 0.749 [0.742, 0.766] | — | 129.3 | 171.3 | ok |
| exact-feature | 435.86 | 2.505 [2.487, 2.532] | 3.349 [3.309, 3.376] | 435.8 | 121.0 | ok |
| exact-raster | 307.70 | 1.779 [1.762, 1.825] | 2.377 [2.355, 2.418] | 307.6 | 138.5 | ok |
| gdal-feature | 214.14 | 1.228 [1.221, 1.275] | 1.635 [1.623, 1.670] | 214.1 | 119.5 | ok |
| gdal-raster | 240.60 | 1.394 [1.379, 1.408] | 1.854 [1.835, 1.870] | 240.6 | 172.5 | ok |
| exactextractr | 591.38 | 3.396 [3.355, 3.512] | 4.575 [4.530, 4.602] | 592.0 | 634.4 | ok |
| terra | 45,604.81 | — | — | 45,579.0 | 252.1 | different definition · Ellipsoidal cell fraction · max scaled error 7.86e-07 |
| terrio | 103.69 | 0.596 [0.589, 0.636] | 0.801 [0.788, 0.830] | 103.6 | 143.6 | ok |
| cogzilla | 594.42 | 3.425 [3.409, 3.461] | 4.568 [4.497, 4.594] | 594.3 | 283.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 391.37 | 8.50 | skarve | 10 | 10 | 165.47 |
| skarve-skv | 391.37 | 8.50 | terrio | no finite | none | -714.88 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.31 | — | 1.116 [1.053, 1.222] | 59.7 | 148.4 | ok |
| skarve-skv (P) | 17.53 | 0.896 [0.818, 0.950] | — | 55.0 | 138.2 | ok |
| exact-feature | 92.49 | 4.747 [4.481, 4.842] | 5.332 [4.998, 5.733] | 215.9 | 117.3 | ok |
| exact-raster | 113.78 | 5.892 [5.535, 6.050] | 6.610 [5.891, 6.917] | 289.3 | 124.0 | ok |
| gdal-feature | 76.65 | 3.982 [3.853, 4.310] | 4.714 [4.202, 4.845] | 213.7 | 128.7 | ok |
| gdal-raster | 131.81 | 6.762 [6.504, 6.937] | 7.527 [7.120, 8.122] | 325.6 | 138.8 | ok |
| exactextractr | 452.18 | 21.630 [8.878, 25.349] | 22.801 [10.496, 27.142] | 565.0 | 749.6 | ok |
| terra | 26,299.37 | — | — | 26,298.0 | 1,714.9 | different definition · Ellipsoidal cell fraction · max scaled error 8.04e-12 |
| terrio | 33.64 | 1.721 [1.697, 1.773] | 1.967 [1.843, 2.033] | 80.4 | 110.3 | ok |
| cogzilla | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 232.21 | 10.65 | skarve | 130 | none | -204.10 |
| skarve-skv | 232.21 | 10.65 | terrio | 15 | none | -20.51 |

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.11 | — | 1.298 [1.274, 1.350] | 50.1 | 146.5 | ok |
| skarve-skv (P) | 38.65 | 0.770 [0.741, 0.785] | — | 38.6 | 137.4 | ok |
| exact-feature | 75.11 | 1.499 [1.488, 1.516] | 1.937 [1.914, 1.984] | 75.1 | 115.3 | ok |
| exact-raster | 90.37 | 1.796 [1.783, 1.820] | 2.338 [2.276, 2.365] | 90.3 | 127.8 | ok |
| gdal-feature | 67.21 | 1.341 [1.330, 1.367] | 1.745 [1.729, 1.806] | 67.2 | 115.2 | ok |
| gdal-raster | 108.70 | 2.158 [2.143, 2.201] | 2.796 [2.755, 2.865] | 108.1 | 139.0 | ok |
| exactextractr | 458.04 | 9.186 [3.334, 9.545] | 9.764 [4.319, 12.500] | 458.0 | 737.7 | ok |
| terra | 26,480.44 | — | — | 26,473.0 | 1,729.0 | different definition · Ellipsoidal cell fraction · max scaled error 8.04e-12 |
| terrio | 57.29 | 1.140 [1.112, 1.184] | 1.469 [1.441, 1.538] | 57.3 | 100.2 | ok |
| cogzilla | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 441.45 | 10.65 | skarve | 39 | none | -303.85 |
| skarve-skv | 441.45 | 10.65 | terrio | 24 | none | -194.58 |

## Full public replication · [gha-52347855936-161907548704](https://github.com/FlorentCf/skarve/actions/runs/52347855936/job/161907548704)

Engine 3071aa403975049a5a64cbc714c989d969875615 • Intel(R) Xeon(R) 6973P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 10.91 | — | 4.712 [4.299, 5.035] | 11.2 | 142.0 | ok |
| skarve-skv (P) | 2.29 | 0.212 [0.199, 0.233] | — | 2.5 | 136.5 | ok |
| exact-feature | 13.10 | 1.264 [1.225, 1.285] | 5.917 [5.553, 6.108] | 13.1 | 97.4 | ok |
| exact-raster | 21.97 | 2.008 [1.964, 2.104] | 9.391 [9.047, 10.005] | 64.1 | 141.9 | ok |
| gdal-feature | 13.67 | 1.272 [1.216, 1.323] | 5.891 [5.740, 6.261] | 13.7 | 96.7 | ok |
| gdal-raster | 51.30 | 4.664 [4.484, 4.906] | 22.112 [20.914, 23.405] | 145.3 | 177.6 | ok |
| exactextractr | 26.46 | 2.469 [2.364, 2.623] | 11.585 [11.043, 12.000] | 26.0 | 586.9 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 11.15 | 1.072 [1.009, 1.097] | 4.916 [4.665, 5.155] | 12.2 | 79.8 | ok |
| cogzilla | 14.65 | 1.404 [1.304, 1.438] | 6.532 [6.165, 6.735] | 14.9 | 252.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 206.66 | 8.50 | skarve | 24 | none | -95.86 |
| skarve-skv | 206.66 | 8.50 | terrio | 24 | none | -87.76 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 10.13 | — | 5.048 [5.024, 5.340] | 10.1 | 148.4 | ok |
| skarve-skv (P) | 2.01 | 0.198 [0.187, 0.199] | — | 1.9 | 137.1 | ok |
| exact-feature | 13.02 | 1.306 [1.208, 1.337] | 6.591 [6.412, 6.811] | 13.0 | 97.4 | ok |
| exact-raster | 53.55 | 4.744 [4.430, 5.472] | 23.971 [22.632, 27.482] | 53.4 | 133.7 | ok |
| gdal-feature | 13.13 | 1.305 [1.281, 1.342] | 6.622 [6.410, 7.081] | 13.1 | 97.0 | ok |
| gdal-raster | 79.89 | 7.712 [7.264, 7.898] | 39.634 [38.333, 40.663] | 79.9 | 172.2 | ok |
| exactextractr | 25.86 | 2.546 [2.492, 2.719] | 12.988 [12.579, 14.233] | 26.0 | 586.9 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 10.64 | 1.054 [1.027, 1.070] | 5.353 [5.161, 5.627] | 10.6 | 79.6 | ok |
| cogzilla | 14.72 | 1.445 [1.330, 1.488] | 7.323 [6.891, 7.886] | 14.7 | 252.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 344.84 | 8.50 | skarve | 43 | none | -234.54 |
| skarve-skv | 344.84 | 8.50 | terrio | 40 | none | -228.58 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.41 | — | 7.009 [6.709, 7.155] | 38.6 | 152.7 | ok |
| skarve-skv (P) | 5.44 | 0.143 [0.140, 0.149] | — | 5.7 | 136.8 | ok |
| exact-feature | 26.32 | 0.695 [0.674, 0.723] | 4.856 [4.820, 4.944] | 52.5 | 126.4 | ok |
| exact-raster | 28.16 | 0.729 [0.702, 0.829] | 5.183 [4.924, 5.438] | 70.8 | 151.0 | ok |
| gdal-feature | 26.50 | 0.708 [0.679, 0.758] | 4.869 [4.739, 5.034] | 52.6 | 127.0 | ok |
| gdal-raster | 58.09 | 1.512 [1.474, 1.571] | 10.616 [10.371, 10.845] | 153.3 | 179.8 | ok |
| exactextractr | 43.66 | 1.164 [1.076, 1.275] | 8.066 [7.664, 8.716] | 70.0 | 620.9 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 27.63 | 0.717 [0.679, 0.791] | 5.041 [4.792, 5.502] | 38.1 | 112.8 | ok |
| cogzilla | 47.01 | 1.211 [1.174, 1.308] | 8.542 [8.268, 9.036] | 72.7 | 341.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 206.66 | 8.50 | skarve | 7 | 7 | 223.35 |
| skarve-skv | 206.66 | 8.50 | exact-feature | 10 | 10 | 73.73 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.88 | — | 7.071 [6.725, 7.483] | 36.8 | 153.0 | ok |
| skarve-skv (P) | 5.20 | 0.141 [0.134, 0.149] | — | 5.2 | 137.9 | ok |
| exact-feature | 44.75 | 1.227 [1.199, 1.264] | 8.555 [8.283, 9.083] | 44.7 | 111.7 | ok |
| exact-raster | 59.56 | 1.603 [1.509, 1.690] | 11.401 [10.749, 11.793] | 59.5 | 136.4 | ok |
| gdal-feature | 45.43 | 1.267 [1.203, 1.285] | 8.735 [8.612, 9.029] | 45.4 | 114.3 | ok |
| gdal-raster | 84.13 | 2.322 [2.206, 2.353] | 16.196 [15.750, 16.675] | 83.8 | 171.7 | ok |
| exactextractr | 58.41 | 1.624 [1.566, 1.748] | 11.184 [10.960, 13.108] | 58.0 | 609.2 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 35.79 | 0.989 [0.923, 1.028] | 6.756 [6.675, 7.092] | 35.6 | 97.4 | ok |
| cogzilla | 58.33 | 1.558 [1.478, 1.732] | 11.153 [10.347, 11.773] | 58.3 | 308.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 344.84 | 8.50 | skarve | 11 | 11 | 66.82 |
| skarve-skv | 344.84 | 8.50 | terrio | 12 | 12 | 53.55 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.06 | — | 3.408 [3.361, 3.540] | 55.3 | 154.7 | ok |
| skarve-skv (P) | 16.15 | 0.293 [0.282, 0.298] | — | 17.1 | 139.6 | ok |
| exact-feature | 52.36 | 0.966 [0.923, 1.017] | 3.292 [3.225, 3.571] | 52.4 | 116.9 | ok |
| exact-raster | 34.04 | 0.626 [0.592, 0.642] | 2.110 [2.088, 2.236] | 75.9 | 143.0 | ok |
| gdal-feature | 51.60 | 0.940 [0.831, 0.984] | 3.229 [2.960, 3.302] | 51.7 | 117.3 | ok |
| gdal-raster | 61.26 | 1.111 [1.002, 1.183] | 3.799 [3.686, 4.031] | 151.1 | 178.7 | ok |
| exactextractr | 61.40 | 1.128 [0.952, 1.187] | 3.766 [3.498, 4.163] | 91.0 | 660.4 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 41.99 | 0.730 [0.721, 0.801] | 2.549 [2.452, 2.809] | 65.6 | 117.4 | ok |
| cogzilla | 69.88 | 1.277 [1.226, 1.290] | 4.327 [4.306, 4.436] | 70.1 | 263.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 206.66 | 8.50 | skarve | 6 | 6 | 330.14 |
| skarve-skv | 206.66 | 8.50 | exact-raster | 12 | 11 | 36.66 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 52.86 | — | 3.271 [3.115, 3.377] | 52.8 | 155.4 | ok |
| skarve-skv (P) | 16.29 | 0.306 [0.296, 0.321] | — | 16.0 | 138.6 | ok |
| exact-feature | 52.94 | 1.013 [0.970, 1.020] | 3.250 [3.171, 3.354] | 52.9 | 106.6 | ok |
| exact-raster | 66.62 | 1.236 [1.120, 1.277] | 4.135 [3.598, 4.228] | 66.6 | 134.5 | ok |
| gdal-feature | 49.56 | 0.930 [0.901, 0.961] | 3.049 [2.845, 3.151] | 49.5 | 109.9 | ok |
| gdal-raster | 89.64 | 1.693 [1.659, 1.744] | 5.527 [5.223, 5.819] | 89.6 | 170.6 | ok |
| exactextractr | 75.81 | 1.427 [1.312, 1.700] | 4.698 [4.400, 5.430] | 76.0 | 645.5 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 56.63 | 1.054 [1.010, 1.107] | 3.443 [3.339, 3.670] | 56.5 | 96.1 | ok |
| cogzilla | 69.67 | 1.320 [1.307, 1.348] | 4.319 [4.162, 4.437] | 69.5 | 265.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 344.84 | 8.50 | skarve | 10 | 10 | 138.57 |
| skarve-skv | 344.84 | 8.50 | gdal-feature | 11 | 11 | 89.26 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.01 | — | 0.916 [0.820, 0.988] | 42.6 | 151.3 | ok |
| skarve-skv (P) | 24.22 | 1.092 [1.013, 1.220] | — | 49.2 | 153.8 | ok |
| exact-feature | 45.38 | 2.151 [2.059, 2.224] | 1.880 [1.818, 2.071] | 45.4 | 95.0 | ok |
| exact-raster | 39.51 | 1.882 [1.801, 1.945] | 1.594 [1.576, 1.795] | 39.5 | 97.6 | ok |
| gdal-feature | 26.34 | 1.245 [1.192, 1.308] | 1.072 [1.044, 1.229] | 26.3 | 93.2 | ok |
| gdal-raster | 26.97 | 1.275 [1.233, 1.310] | 1.101 [1.069, 1.246] | 27.0 | 96.0 | ok |
| exactextractr | 90.98 | 4.263 [4.113, 4.573] | 3.769 [3.598, 4.264] | 91.0 | 607.6 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 35.46 | 1.697 [1.565, 1.718] | 1.435 [1.390, 1.642] | 120.8 | 89.3 | ok |
| cogzilla | 79.36 | 3.782 [3.633, 3.879] | 3.257 [3.153, 3.635] | 79.7 | 246.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.92 | 0.12 | skarve | no finite | none | -36.26 |
| skarve-skv | 5.92 | 0.12 | gdal-feature | 3 | 2 | 30.37 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 37.56 | — | 0.973 [0.943, 1.029] | 37.5 | 160.8 | ok |
| skarve-skv (P) | 38.34 | 1.028 [0.972, 1.060] | — | 38.3 | 148.8 | ok |
| exact-feature | 45.46 | 1.205 [1.164, 1.258] | 1.197 [1.164, 1.316] | 45.5 | 94.9 | ok |
| exact-raster | 39.52 | 1.048 [0.999, 1.093] | 1.033 [1.018, 1.070] | 39.4 | 98.0 | ok |
| gdal-feature | 26.36 | 0.700 [0.696, 0.733] | 0.691 [0.673, 0.716] | 26.3 | 93.2 | ok |
| gdal-raster | 27.07 | 0.716 [0.694, 0.751] | 0.708 [0.691, 0.744] | 27.0 | 95.9 | ok |
| exactextractr | 93.22 | 2.451 [2.309, 2.666] | 2.453 [2.341, 2.592] | 93.0 | 607.5 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 80.86 | 2.159 [2.126, 2.193] | 2.106 [2.053, 2.187] | 80.8 | 85.3 | ok |
| cogzilla | 79.50 | 2.113 [2.031, 2.232] | 2.088 [2.057, 2.166] | 79.5 | 247.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.93 | 0.12 | skarve | no finite | 10 | 1.97 |
| skarve-skv | 5.93 | 0.12 | gdal-feature | no finite | none | -155.32 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.85 | — | 0.959 [0.922, 1.041] | 4.4 | 136.8 | ok |
| skarve-skv (P) | 3.86 | 1.043 [0.961, 1.085] | — | 4.3 | 137.3 | ok |
| exact-feature | 6.86 | 1.855 [1.728, 1.931] | 1.776 [1.699, 1.856] | 8.4 | 92.3 | ok |
| exact-raster | 6.54 | 1.722 [1.645, 1.838] | 1.669 [1.559, 1.788] | 9.1 | 92.2 | ok |
| gdal-feature | 6.46 | 1.747 [1.621, 1.822] | 1.676 [1.630, 1.713] | 8.3 | 91.8 | ok |
| gdal-raster | 7.65 | 1.960 [1.849, 2.029] | 1.882 [1.778, 2.103] | 12.9 | 92.4 | ok |
| exactextractr | 22.92 | 6.175 [5.820, 8.488] | 6.034 [5.590, 8.233] | 24.0 | 588.8 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 4.19 | 1.103 [1.037, 1.204] | 1.095 [0.979, 1.169] | 7.5 | 70.8 | ok |
| cogzilla | 9.85 | 2.609 [2.501, 2.750] | 2.549 [2.476, 2.715] | 10.9 | 244.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4.98 | 0.06 | skarve | no finite | none | -6.24 |
| skarve-skv | 4.98 | 0.06 | terrio | 16 | none | -0.30 |

### coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.44 | — | 1.020 [0.962, 1.073] | 3.4 | 137.0 | ok |
| skarve-skv (P) | 3.50 | 0.980 [0.932, 1.039] | — | 3.5 | 137.2 | ok |
| exact-feature | 5.47 | 1.572 [1.488, 1.710] | 1.637 [1.504, 1.712] | 5.4 | 91.6 | ok |
| exact-raster | 5.87 | 1.666 [1.548, 1.714] | 1.642 [1.598, 1.769] | 5.8 | 92.0 | ok |
| gdal-feature | 4.99 | 1.416 [1.360, 1.514] | 1.452 [1.385, 1.489] | 5.0 | 91.2 | ok |
| gdal-raster | 5.23 | 1.503 [1.441, 1.563] | 1.533 [1.452, 1.623] | 5.2 | 91.9 | ok |
| exactextractr | 21.37 | 6.161 [5.774, 6.767] | 6.296 [5.889, 7.037] | 21.0 | 587.5 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 3.85 | 1.086 [1.041, 1.165] | 1.127 [1.046, 1.211] | 3.8 | 69.1 | ok |
| cogzilla | 9.70 | 2.628 [2.577, 2.949] | 2.757 [2.532, 3.064] | 9.7 | 242.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4.88 | 0.06 | skarve | no finite | none | -3.87 |
| skarve-skv | 4.88 | 0.06 | terrio | 15 | 13 | 0.47 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.95 | — | 1.048 [1.033, 1.082] | 113.0 | 177.7 | ok |
| skarve-skv (P) | 33.66 | 0.954 [0.924, 0.968] | — | 115.4 | 149.0 | ok |
| exact-feature | 245.65 | 6.965 [6.758, 7.099] | 7.353 [7.274, 7.586] | 246.3 | 137.7 | ok |
| exact-raster | 157.30 | 4.405 [4.281, 4.541] | 4.676 [4.557, 4.767] | 181.8 | 147.0 | ok |
| gdal-feature | 87.04 | 2.461 [2.212, 2.583] | 2.594 [2.319, 2.804] | 84.9 | 125.9 | ok |
| gdal-raster | 66.22 | 1.842 [1.805, 1.872] | 1.962 [1.883, 2.014] | 136.3 | 166.9 | ok |
| exactextractr | 525.24 | 14.361 [13.577, 15.271] | 15.564 [14.473, 16.180] | 554.0 | 931.8 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 51.62 | 1.433 [1.403, 1.491] | 1.523 [1.469, 1.583] | 148.2 | 165.5 | ok |
| cogzilla | 489.92 | 13.792 [13.463, 13.992] | 14.599 [14.475, 15.014] | 490.3 | 296.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 58.85 | 2.21 | skarve | 26 | none | -32.42 |
| skarve-skv | 58.85 | 2.21 | terrio | 4 | 4 | 184.06 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.36 | — | 1.127 [1.063, 1.140] | 89.3 | 214.3 | ok |
| skarve-skv (P) | 78.90 | 0.887 [0.877, 0.941] | — | 78.8 | 190.6 | ok |
| exact-feature | 214.44 | 2.425 [2.361, 2.481] | 2.711 [2.654, 2.775] | 214.3 | 122.4 | ok |
| exact-raster | 166.34 | 1.861 [1.851, 1.936] | 2.098 [2.090, 2.133] | 166.3 | 145.8 | ok |
| gdal-feature | 43.71 | 0.491 [0.484, 0.499] | 0.553 [0.551, 0.560] | 43.6 | 118.8 | ok |
| gdal-raster | 87.10 | 0.981 [0.812, 1.009] | 1.100 [0.921, 1.142] | 87.0 | 186.9 | ok |
| exactextractr | 541.81 | 6.095 [5.625, 6.720] | 6.882 [6.378, 7.438] | 542.0 | 901.4 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 101.62 | 1.139 [1.126, 1.161] | 1.282 [1.259, 1.296] | 101.5 | 141.4 | ok |
| cogzilla | 488.21 | 5.491 [5.423, 5.791] | 6.192 [6.157, 6.260] | 488.2 | 297.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 100.78 | 2.21 | skarve | 10 | 12 | 16.10 |
| skarve-skv | 100.78 | 2.21 | gdal-feature | no finite | none | -563.46 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 44.37 | — | 1.420 [1.330, 1.683] | 94.8 | 188.3 | ok |
| skarve-skv (P) | 29.58 | 0.704 [0.594, 0.752] | — | 56.6 | 145.7 | ok |
| exact-feature | 106.99 | 2.639 [2.180, 2.720] | 3.666 [3.551, 3.722] | 107.2 | 124.4 | ok |
| exact-raster | 72.97 | 1.829 [1.481, 1.999] | 2.515 [2.448, 2.600] | 114.9 | 144.2 | ok |
| gdal-feature | 94.12 | 2.121 [1.965, 2.381] | 3.200 [3.016, 3.306] | 94.1 | 131.3 | ok |
| gdal-raster | 91.68 | 2.070 [1.851, 2.335] | 3.115 [3.012, 3.207] | 182.4 | 179.9 | ok |
| exactextractr | 151.57 | 3.695 [3.257, 3.830] | 5.180 [4.821, 5.369] | 195.0 | 946.6 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 43.74 | 0.970 [0.873, 1.132] | 1.439 [1.368, 1.569] | 101.5 | 140.6 | ok |
| cogzilla | 185.11 | 4.188 [3.768, 4.779] | 6.341 [6.197, 6.523] | 185.5 | 272.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 206.66 | 8.50 | skarve | 14 | none | -23.25 |
| skarve-skv | 206.66 | 8.50 | terrio | 15 | none | -21.02 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 79.22 | — | 1.745 [1.634, 1.805] | 79.2 | 166.4 | ok |
| skarve-skv (P) | 45.36 | 0.573 [0.554, 0.612] | — | 45.3 | 143.3 | ok |
| exact-feature | 106.42 | 1.344 [1.318, 1.365] | 2.345 [2.245, 2.378] | 106.3 | 119.7 | ok |
| exact-raster | 96.01 | 1.217 [1.191, 1.264] | 2.119 [1.981, 2.150] | 95.9 | 135.9 | ok |
| gdal-feature | 93.94 | 1.186 [1.171, 1.205] | 2.070 [1.960, 2.106] | 93.9 | 119.5 | ok |
| gdal-raster | 120.22 | 1.512 [1.475, 1.549] | 2.638 [2.595, 2.785] | 120.2 | 171.9 | ok |
| exactextractr | 173.94 | 2.185 [2.087, 2.369] | 3.840 [3.622, 4.183] | 174.0 | 933.9 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 74.11 | 0.926 [0.886, 0.954] | 1.629 [1.538, 1.642] | 73.5 | 131.1 | ok |
| cogzilla | 184.52 | 2.319 [2.240, 2.373] | 4.067 [3.906, 4.121] | 184.3 | 274.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 344.84 | 8.50 | skarve | 11 | 11 | 91.60 |
| skarve-skv | 344.84 | 8.50 | terrio | 12 | 13 | 4.37 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 64.94 | — | 1.913 [1.858, 1.995] | 149.2 | 188.8 | ok |
| skarve-skv (P) | 33.43 | 0.523 [0.501, 0.538] | — | 114.1 | 147.2 | ok |
| exact-feature | 267.81 | 4.193 [4.004, 4.337] | 8.054 [7.591, 8.145] | 268.1 | 127.6 | ok |
| exact-raster | 198.59 | 3.118 [2.974, 3.171] | 5.932 [5.828, 6.051] | 241.6 | 162.5 | ok |
| gdal-feature | 178.06 | 2.733 [2.627, 2.876] | 5.313 [4.979, 5.423] | 176.9 | 139.6 | ok |
| gdal-raster | 172.72 | 2.713 [2.590, 2.752] | 5.181 [4.998, 5.229] | 268.0 | 181.7 | ok |
| exactextractr | 404.93 | 6.334 [6.071, 6.882] | 12.202 [11.144, 13.453] | 406.0 | 648.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 46.84 | 0.713 [0.694, 0.830] | 1.393 [1.331, 1.543] | 116.0 | 153.7 | ok |
| cogzilla | 445.74 | 6.945 [6.688, 7.085] | 13.397 [12.576, 13.548] | 446.1 | 283.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 206.66 | 8.50 | skarve | 7 | 7 | 201.23 |
| skarve-skv | 206.66 | 8.50 | terrio | 16 | none | -13.58 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 114.30 | — | 1.450 [1.404, 1.576] | 114.2 | 170.2 | ok |
| skarve-skv (P) | 79.60 | 0.690 [0.635, 0.712] | — | 79.5 | 171.6 | ok |
| exact-feature | 261.11 | 2.292 [2.065, 2.319] | 3.314 [3.214, 3.333] | 261.1 | 121.7 | ok |
| exact-raster | 218.13 | 1.920 [1.712, 1.939] | 2.766 [2.687, 2.793] | 218.1 | 136.8 | ok |
| gdal-feature | 166.27 | 1.453 [1.353, 1.474] | 2.105 [1.992, 2.160] | 166.2 | 119.5 | ok |
| gdal-raster | 195.66 | 1.704 [1.594, 1.738] | 2.446 [2.424, 2.494] | 195.7 | 172.6 | ok |
| exactextractr | 398.24 | 3.408 [3.150, 3.544] | 5.003 [4.801, 5.086] | 398.0 | 634.6 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 89.39 | 0.772 [0.705, 0.789] | 1.115 [1.061, 1.139] | 89.4 | 140.2 | ok |
| cogzilla | 445.42 | 3.922 [3.795, 3.945] | 5.669 [5.496, 5.780] | 445.3 | 283.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 344.84 | 8.50 | skarve | 10 | 9 | 154.05 |
| skarve-skv | 344.84 | 8.50 | terrio | 36 | none | -214.37 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 15.93 | — | 1.315 [1.189, 1.374] | 46.5 | 148.7 | ok |
| skarve-skv (P) | 11.95 | 0.760 [0.728, 0.841] | — | 38.8 | 138.6 | ok |
| exact-feature | 71.20 | 4.536 [4.361, 4.614] | 6.012 [5.326, 6.191] | 161.4 | 117.4 | ok |
| exact-raster | 87.66 | 5.529 [5.358, 5.708] | 7.142 [6.790, 7.438] | 212.3 | 123.8 | ok |
| gdal-feature | 73.19 | 4.557 [4.330, 4.730] | 6.059 [5.465, 6.274] | 178.4 | 127.2 | ok |
| gdal-raster | 115.88 | 7.274 [7.012, 7.459] | 9.731 [8.652, 10.147] | 260.8 | 139.4 | ok |
| exactextractr | 464.20 | 28.788 [10.403, 31.121] | 32.504 [13.626, 40.640] | 545.0 | 749.3 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 25.42 | 1.600 [1.546, 1.634] | 2.118 [1.956, 2.180] | 58.5 | 107.1 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 217.42 | 10.65 | skarve | 55 | none | -170.87 |
| skarve-skv | 217.42 | 10.65 | terrio | 17 | none | -46.05 |

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.18 | — | 1.354 [1.205, 1.388] | 36.2 | 156.2 | ok |
| skarve-skv (P) | 27.45 | 0.738 [0.720, 0.830] | — | 27.4 | 137.7 | ok |
| exact-feature | 59.25 | 1.554 [1.525, 1.771] | 2.144 [1.989, 2.218] | 59.1 | 115.4 | ok |
| exact-raster | 70.79 | 1.969 [1.829, 2.073] | 2.569 [2.227, 2.780] | 70.8 | 125.0 | ok |
| gdal-feature | 56.65 | 1.529 [1.455, 1.588] | 2.064 [1.799, 2.104] | 56.6 | 115.5 | ok |
| gdal-raster | 93.03 | 2.544 [2.413, 2.602] | 3.381 [2.932, 3.490] | 93.0 | 139.1 | ok |
| exactextractr | 466.08 | 12.046 [4.284, 13.531] | 17.520 [5.612, 18.505] | 466.0 | 747.7 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 44.06 | 1.231 [1.144, 1.256] | 1.614 [1.415, 1.651] | 44.0 | 100.3 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 397.79 | 10.65 | skarve | 46 | none | -287.50 |
| skarve-skv | 397.79 | 10.65 | terrio | 24 | none | -186.52 |

## Full public replication · [gha-52347855936-161907549390](https://github.com/FlorentCf/skarve/actions/runs/52347855936/job/161907549390)

Engine 3071aa403975049a5a64cbc714c989d969875615 • AMD EPYC 9V74 80-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 10.46 | — | 5.122 [5.001, 5.195] | 10.8 | 142.1 | ok |
| skarve-skv (P) | 2.05 | 0.195 [0.192, 0.200] | — | 2.4 | 136.4 | ok |
| exact-feature | 11.25 | 1.075 [1.068, 1.088] | 5.489 [5.366, 5.618] | 11.3 | 97.4 | ok |
| exact-raster | 17.74 | 1.697 [1.668, 1.743] | 8.695 [8.581, 8.810] | 53.6 | 142.1 | ok |
| gdal-feature | 11.37 | 1.077 [1.052, 1.098] | 5.524 [5.385, 5.593] | 11.4 | 96.9 | ok |
| gdal-raster | 41.83 | 4.049 [3.931, 4.252] | 20.440 [20.045, 22.291] | 125.6 | 177.8 | ok |
| exactextractr | 23.92 | 2.284 [2.166, 2.352] | 11.644 [10.931, 12.726] | 23.0 | 586.9 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 9.23 | 0.880 [0.871, 0.897] | 4.496 [4.419, 4.558] | 11.2 | 79.8 | ok |
| cogzilla | 14.58 | 1.392 [1.315, 1.406] | 7.089 [6.951, 7.205] | 14.8 | 252.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.70 | 8.50 | skarve | 25 | none | -95.36 |
| skarve-skv | 207.70 | 8.50 | terrio | 29 | none | -110.77 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 10.46 | — | 5.238 [5.031, 5.452] | 10.4 | 148.7 | ok |
| skarve-skv (P) | 2.01 | 0.191 [0.183, 0.199] | — | 2.0 | 137.2 | ok |
| exact-feature | 11.29 | 1.080 [1.043, 1.093] | 5.678 [5.443, 5.852] | 11.3 | 97.2 | ok |
| exact-raster | 46.71 | 3.751 [3.295, 4.691] | 22.460 [17.915, 24.136] | 46.7 | 133.5 | ok |
| gdal-feature | 11.45 | 1.087 [1.054, 1.095] | 5.726 [5.542, 5.892] | 11.4 | 97.2 | ok |
| gdal-raster | 72.28 | 6.910 [6.826, 6.966] | 36.345 [35.215, 37.625] | 72.3 | 172.2 | ok |
| exactextractr | 23.89 | 2.202 [2.155, 2.337] | 11.562 [10.963, 12.712] | 24.0 | 587.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 8.71 | 0.832 [0.800, 0.842] | 4.353 [4.199, 4.538] | 8.7 | 79.7 | ok |
| cogzilla | 14.54 | 1.390 [1.282, 1.406] | 7.241 [7.009, 7.308] | 14.5 | 252.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.88 | 8.50 | skarve | 42 | none | -240.43 |
| skarve-skv | 354.88 | 8.50 | terrio | 53 | none | -264.23 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 43.31 | — | 7.362 [7.279, 7.406] | 43.7 | 153.1 | ok |
| skarve-skv (P) | 5.90 | 0.136 [0.135, 0.137] | — | 6.2 | 137.0 | ok |
| exact-feature | 23.62 | 0.545 [0.537, 0.568] | 4.035 [3.925, 4.177] | 45.8 | 129.3 | ok |
| exact-raster | 24.26 | 0.559 [0.553, 0.565] | 4.105 [4.039, 4.173] | 60.5 | 151.4 | ok |
| gdal-feature | 22.73 | 0.523 [0.509, 0.551] | 3.851 [3.785, 4.020] | 45.0 | 131.0 | ok |
| gdal-raster | 52.00 | 1.205 [1.179, 1.290] | 8.908 [8.584, 9.403] | 142.1 | 179.9 | ok |
| exactextractr | 37.69 | 0.868 [0.839, 0.953] | 6.393 [6.119, 7.044] | 60.0 | 620.9 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 25.52 | 0.590 [0.553, 0.675] | 4.371 [4.077, 4.853] | 35.7 | 113.6 | ok |
| cogzilla | 42.74 | 0.988 [0.974, 1.041] | 7.318 [7.168, 7.653] | 70.4 | 346.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.70 | 8.50 | skarve | 6 | 6 | 277.31 |
| skarve-skv | 207.70 | 8.50 | gdal-feature | 13 | 12 | 20.70 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.53 | — | 7.113 [6.912, 7.324] | 41.5 | 153.4 | ok |
| skarve-skv (P) | 5.80 | 0.141 [0.137, 0.145] | — | 5.8 | 137.8 | ok |
| exact-feature | 40.21 | 0.961 [0.943, 1.016] | 6.941 [6.710, 7.243] | 40.2 | 111.4 | ok |
| exact-raster | 52.62 | 1.270 [1.242, 1.327] | 9.120 [8.699, 9.327] | 52.6 | 136.3 | ok |
| gdal-feature | 40.43 | 0.974 [0.961, 0.986] | 6.975 [6.813, 7.226] | 40.3 | 114.2 | ok |
| gdal-raster | 81.98 | 1.957 [1.924, 1.998] | 14.043 [13.606, 14.979] | 81.9 | 171.7 | ok |
| exactextractr | 50.36 | 1.202 [1.161, 1.386] | 8.550 [8.276, 9.630] | 50.0 | 609.4 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 32.66 | 0.779 [0.742, 0.839] | 5.543 [5.429, 5.939] | 32.6 | 97.4 | ok |
| cogzilla | 56.69 | 1.349 [1.304, 1.446] | 9.766 [9.273, 10.270] | 56.5 | 308.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.88 | 8.50 | skarve | 10 | 10 | 115.21 |
| skarve-skv | 354.88 | 8.50 | terrio | 14 | none | -5.84 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.86 | — | 3.210 [3.167, 3.266] | 63.3 | 154.9 | ok |
| skarve-skv (P) | 19.52 | 0.311 [0.306, 0.316] | — | 20.6 | 139.8 | ok |
| exact-feature | 47.99 | 0.765 [0.757, 0.785] | 2.458 [2.439, 2.498] | 48.1 | 116.4 | ok |
| exact-raster | 31.47 | 0.500 [0.498, 0.524] | 1.625 [1.601, 1.659] | 67.2 | 143.2 | ok |
| gdal-feature | 44.88 | 0.717 [0.688, 0.768] | 2.286 [2.210, 2.484] | 45.0 | 121.7 | ok |
| gdal-raster | 55.33 | 0.878 [0.865, 0.941] | 2.838 [2.792, 3.022] | 138.6 | 178.6 | ok |
| exactextractr | 51.70 | 0.822 [0.810, 0.937] | 2.659 [2.593, 3.072] | 75.0 | 656.6 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 40.65 | 0.646 [0.634, 0.682] | 2.086 [2.055, 2.147] | 65.0 | 116.4 | ok |
| cogzilla | 80.91 | 1.288 [1.279, 1.293] | 4.141 [4.087, 4.184] | 81.2 | 264.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.70 | 8.50 | skarve | 5 | 5 | 354.18 |
| skarve-skv | 207.70 | 8.50 | exact-raster | 18 | none | -44.60 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 61.68 | — | 3.107 [3.024, 3.120] | 61.7 | 155.4 | ok |
| skarve-skv (P) | 19.84 | 0.322 [0.321, 0.331] | — | 19.8 | 139.2 | ok |
| exact-feature | 49.49 | 0.805 [0.786, 0.817] | 2.490 [2.398, 2.524] | 49.4 | 106.4 | ok |
| exact-raster | 61.38 | 0.991 [0.849, 1.030] | 3.058 [2.648, 3.153] | 61.3 | 134.7 | ok |
| gdal-feature | 46.60 | 0.756 [0.714, 0.800] | 2.344 [2.213, 2.425] | 46.6 | 107.4 | ok |
| gdal-raster | 85.19 | 1.380 [1.372, 1.389] | 4.281 [4.159, 4.346] | 85.1 | 170.4 | ok |
| exactextractr | 67.81 | 1.100 [1.028, 1.253] | 3.418 [3.196, 3.929] | 68.0 | 645.7 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 55.75 | 0.900 [0.872, 0.912] | 2.803 [2.613, 2.850] | 55.5 | 96.1 | ok |
| cogzilla | 80.21 | 1.298 [1.292, 1.307] | 4.030 [3.905, 4.070] | 80.2 | 265.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.88 | 8.50 | skarve | 9 | 9 | 187.22 |
| skarve-skv | 354.88 | 8.50 | gdal-feature | 14 | none | -10.42 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.46 | — | 1.030 [0.960, 1.138] | 49.7 | 152.5 | ok |
| skarve-skv (P) | 23.83 | 0.971 [0.879, 1.042] | — | 51.7 | 153.9 | ok |
| exact-feature | 55.67 | 2.270 [2.087, 2.425] | 2.354 [2.234, 2.382] | 55.7 | 94.9 | ok |
| exact-raster | 44.77 | 1.842 [1.680, 1.944] | 1.878 [1.796, 1.916] | 44.8 | 97.8 | ok |
| gdal-feature | 29.92 | 1.220 [1.123, 1.302] | 1.255 [1.203, 1.286] | 29.9 | 93.2 | ok |
| gdal-raster | 30.04 | 1.228 [1.112, 1.307] | 1.262 [1.206, 1.275] | 30.0 | 96.2 | ok |
| exactextractr | 96.40 | 4.082 [3.588, 4.240] | 4.058 [3.966, 4.157] | 97.0 | 607.2 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 36.46 | 1.503 [1.330, 1.589] | 1.521 [1.424, 1.568] | 129.4 | 89.3 | ok |
| cogzilla | 95.65 | 3.903 [3.581, 4.163] | 4.012 [3.852, 4.091] | 95.9 | 247.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.30 | 0.12 | skarve | 10 | 3 | -0.03 |
| skarve-skv | 6.30 | 0.12 | gdal-feature | 2 | 2 | 66.64 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 43.55 | — | 0.932 [0.919, 0.997] | 43.5 | 154.4 | ok |
| skarve-skv (P) | 46.93 | 1.073 [1.003, 1.088] | — | 46.9 | 149.6 | ok |
| exact-feature | 55.32 | 1.260 [1.192, 1.292] | 1.183 [1.167, 1.207] | 55.3 | 95.0 | ok |
| exact-raster | 44.87 | 1.022 [0.968, 1.045] | 0.957 [0.944, 0.965] | 44.8 | 97.9 | ok |
| gdal-feature | 30.08 | 0.688 [0.647, 0.699] | 0.642 [0.631, 0.646] | 30.0 | 93.3 | ok |
| gdal-raster | 30.13 | 0.686 [0.647, 0.700] | 0.645 [0.628, 0.650] | 30.1 | 96.1 | ok |
| exactextractr | 95.93 | 2.210 [2.117, 2.256] | 2.048 [2.017, 2.141] | 96.0 | 607.5 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 86.80 | 1.993 [1.877, 2.018] | 1.849 [1.826, 1.877] | 86.8 | 85.3 | ok |
| cogzilla | 95.10 | 2.167 [2.064, 2.205] | 2.029 [1.995, 2.063] | 95.1 | 248.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.35 | 0.12 | skarve | no finite | none | -39.01 |
| skarve-skv | 6.35 | 0.12 | gdal-feature | no finite | none | -226.04 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.89 | — | 0.984 [0.929, 1.010] | 4.6 | 136.6 | ok |
| skarve-skv (P) | 4.00 | 1.016 [0.990, 1.077] | — | 4.7 | 137.3 | ok |
| exact-feature | 6.72 | 1.757 [1.676, 1.795] | 1.678 [1.638, 1.734] | 8.3 | 92.2 | ok |
| exact-raster | 6.56 | 1.681 [1.606, 1.723] | 1.627 [1.565, 1.690] | 9.1 | 92.1 | ok |
| gdal-feature | 6.28 | 1.632 [1.571, 1.686] | 1.587 [1.546, 1.630] | 8.2 | 92.2 | ok |
| gdal-raster | 7.00 | 1.812 [1.755, 1.877] | 1.751 [1.743, 1.819] | 12.2 | 92.2 | ok |
| exactextractr | 20.98 | 5.603 [5.195, 6.276] | 5.355 [5.147, 5.918] | 23.0 | 588.9 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 3.83 | 1.006 [0.966, 1.103] | 0.975 [0.942, 1.081] | 8.2 | 71.1 | ok |
| cogzilla | 10.63 | 2.736 [2.683, 2.845] | 2.669 [2.621, 2.673] | 11.5 | 244.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.24 | 0.06 | skarve | no finite | none | -6.52 |
| skarve-skv | 5.24 | 0.06 | terrio | no finite | none | -4.64 |

### coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.08 | — | 1.012 [0.974, 1.052] | 4.0 | 136.9 | ok |
| skarve-skv (P) | 4.02 | 0.988 [0.951, 1.027] | — | 4.0 | 137.3 | ok |
| exact-feature | 5.85 | 1.418 [1.370, 1.508] | 1.469 [1.387, 1.518] | 5.8 | 91.4 | ok |
| exact-raster | 5.82 | 1.431 [1.357, 1.484] | 1.435 [1.399, 1.487] | 5.8 | 91.9 | ok |
| gdal-feature | 5.26 | 1.298 [1.226, 1.365] | 1.327 [1.257, 1.373] | 5.2 | 91.2 | ok |
| gdal-raster | 5.47 | 1.343 [1.289, 1.376] | 1.344 [1.313, 1.386] | 5.5 | 91.9 | ok |
| exactextractr | 20.80 | 5.119 [4.879, 5.928] | 5.168 [5.002, 5.671] | 21.0 | 587.8 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 4.16 | 1.024 [0.996, 1.046] | 1.042 [1.007, 1.059] | 4.1 | 69.1 | ok |
| cogzilla | 10.63 | 2.622 [2.557, 2.691] | 2.661 [2.580, 2.755] | 10.6 | 242.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.13 | 0.06 | skarve | 90 | none | -4.39 |
| skarve-skv | 5.13 | 0.06 | terrio | 36 | none | -3.46 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 43.30 | — | 1.053 [1.039, 1.103] | 144.1 | 172.6 | ok |
| skarve-skv (P) | 41.20 | 0.950 [0.907, 0.963] | — | 145.6 | 150.0 | ok |
| exact-feature | 262.67 | 6.058 [5.818, 6.183] | 6.403 [6.341, 6.428] | 268.4 | 138.0 | ok |
| exact-raster | 178.59 | 4.148 [3.907, 4.192] | 4.348 [4.297, 4.383] | 201.3 | 147.0 | ok |
| gdal-feature | 74.89 | 1.724 [1.665, 1.754] | 1.816 [1.788, 1.863] | 83.4 | 129.2 | ok |
| gdal-raster | 65.44 | 1.516 [1.436, 1.565] | 1.595 [1.584, 1.634] | 136.4 | 167.1 | ok |
| exactextractr | 570.38 | 13.010 [12.133, 13.649] | 13.862 [13.278, 14.205] | 598.0 | 931.7 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 51.18 | 1.172 [1.101, 1.220] | 1.242 [1.176, 1.283] | 157.8 | 165.9 | ok |
| cogzilla | 585.97 | 13.583 [13.005, 13.718] | 14.350 [14.204, 14.413] | 586.2 | 295.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 66.21 | 2.21 | skarve | 32 | none | -27.31 |
| skarve-skv | 66.21 | 2.21 | terrio | 7 | 7 | 58.24 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 109.24 | — | 1.010 [0.979, 1.102] | 109.2 | 212.2 | ok |
| skarve-skv (P) | 101.37 | 0.990 [0.907, 1.021] | — | 101.3 | 216.1 | ok |
| exact-feature | 234.98 | 2.208 [2.103, 2.364] | 2.302 [2.210, 2.331] | 235.0 | 121.4 | ok |
| exact-raster | 191.40 | 1.795 [1.708, 1.945] | 1.878 [1.779, 1.931] | 191.3 | 146.0 | ok |
| gdal-feature | 47.97 | 0.478 [0.429, 0.490] | 0.475 [0.450, 0.478] | 47.9 | 119.7 | ok |
| gdal-raster | 97.60 | 0.895 [0.862, 0.986] | 0.962 [0.871, 0.971] | 97.6 | 186.6 | ok |
| exactextractr | 592.11 | 5.720 [5.217, 6.034] | 5.703 [5.499, 5.913] | 592.0 | 905.9 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 108.89 | 1.037 [0.968, 1.102] | 1.076 [0.978, 1.095] | 108.8 | 141.9 | ok |
| cogzilla | 585.62 | 5.339 [5.191, 5.933] | 5.753 [5.327, 5.855] | 585.5 | 294.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 114.91 | 2.21 | skarve | 15 | none | -88.10 |
| skarve-skv | 114.91 | 2.21 | gdal-feature | no finite | none | -833.30 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.75 | — | 1.525 [1.328, 1.610] | 108.7 | 186.2 | ok |
| skarve-skv (P) | 33.35 | 0.656 [0.621, 0.753] | — | 66.6 | 145.9 | ok |
| exact-feature | 106.43 | 2.102 [2.025, 2.420] | 3.208 [3.172, 3.298] | 106.7 | 123.0 | ok |
| exact-raster | 74.17 | 1.441 [1.372, 1.671] | 2.214 [2.203, 2.305] | 109.8 | 144.4 | ok |
| gdal-feature | 91.68 | 1.826 [1.727, 2.038] | 2.773 [2.693, 2.802] | 92.1 | 134.3 | ok |
| gdal-raster | 86.33 | 1.701 [1.627, 1.970] | 2.602 [2.561, 2.671] | 169.5 | 179.7 | ok |
| exactextractr | 143.13 | 2.957 [2.777, 3.106] | 4.291 [3.884, 4.953] | 178.0 | 949.8 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 36.82 | 0.726 [0.688, 0.830] | 1.110 [1.082, 1.186] | 93.1 | 133.0 | ok |
| cogzilla | 206.84 | 4.159 [3.907, 4.645] | 6.252 [6.123, 6.387] | 207.2 | 273.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.70 | 8.50 | skarve | 12 | 13 | 5.93 |
| skarve-skv | 207.70 | 8.50 | terrio | 60 | none | -151.71 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 92.78 | — | 1.671 [1.659, 1.680] | 92.8 | 167.6 | ok |
| skarve-skv (P) | 55.54 | 0.598 [0.595, 0.603] | — | 55.5 | 143.2 | ok |
| exact-feature | 109.91 | 1.183 [1.168, 1.200] | 1.974 [1.952, 1.992] | 109.8 | 119.1 | ok |
| exact-raster | 91.57 | 0.986 [0.978, 1.013] | 1.655 [1.635, 1.681] | 91.5 | 135.7 | ok |
| gdal-feature | 93.01 | 1.002 [0.989, 1.021] | 1.675 [1.664, 1.697] | 93.0 | 119.6 | ok |
| gdal-raster | 115.68 | 1.247 [1.231, 1.256] | 2.078 [2.067, 2.094] | 115.6 | 172.0 | ok |
| exactextractr | 159.76 | 1.728 [1.622, 1.941] | 2.888 [2.739, 3.178] | 159.0 | 933.9 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 64.05 | 0.691 [0.673, 0.703] | 1.156 [1.128, 1.202] | 64.0 | 129.7 | ok |
| cogzilla | 206.03 | 2.217 [2.203, 2.250] | 3.700 [3.680, 3.734] | 206.0 | 277.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.88 | 8.50 | skarve | 10 | 10 | 132.96 |
| skarve-skv | 354.88 | 8.50 | terrio | 42 | none | -239.50 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 70.40 | — | 1.766 [1.621, 1.833] | 171.8 | 201.9 | ok |
| skarve-skv (P) | 39.52 | 0.566 [0.546, 0.617] | — | 139.6 | 148.0 | ok |
| exact-feature | 294.09 | 4.155 [4.063, 4.250] | 7.439 [7.334, 7.513] | 295.8 | 132.8 | ok |
| exact-raster | 218.41 | 3.097 [3.041, 3.173] | 5.530 [5.472, 5.581] | 253.9 | 162.9 | ok |
| gdal-feature | 179.80 | 2.556 [2.496, 2.614] | 4.577 [4.348, 4.613] | 182.5 | 138.9 | ok |
| gdal-raster | 177.87 | 2.511 [2.487, 2.568] | 4.497 [4.440, 4.551] | 267.5 | 180.5 | ok |
| exactextractr | 431.82 | 6.160 [5.971, 6.543] | 10.945 [10.588, 11.155] | 433.0 | 655.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 43.05 | 0.623 [0.572, 0.651] | 1.078 [1.034, 1.148] | 113.7 | 154.9 | ok |
| cogzilla | 483.16 | 6.812 [6.715, 7.038] | 12.252 [12.130, 12.344] | 483.4 | 283.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 207.70 | 8.50 | skarve | 7 | 7 | 180.02 |
| skarve-skv | 207.70 | 8.50 | terrio | 59 | none | -164.09 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 139.71 | — | 1.379 [1.345, 1.388] | 139.7 | 170.7 | ok |
| skarve-skv (P) | 101.34 | 0.725 [0.721, 0.744] | — | 101.3 | 171.6 | ok |
| exact-feature | 285.88 | 2.052 [2.032, 2.062] | 2.817 [2.744, 2.837] | 285.9 | 121.8 | ok |
| exact-raster | 234.33 | 1.677 [1.663, 1.686] | 2.296 [2.250, 2.319] | 234.3 | 138.8 | ok |
| gdal-feature | 173.74 | 1.240 [1.234, 1.247] | 1.712 [1.666, 1.720] | 173.7 | 119.7 | ok |
| gdal-raster | 201.25 | 1.441 [1.433, 1.451] | 1.980 [1.917, 2.002] | 201.2 | 172.5 | ok |
| exactextractr | 418.09 | 2.988 [2.925, 3.042] | 4.129 [4.008, 4.200] | 418.0 | 635.0 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 85.70 | 0.614 [0.590, 0.630] | 0.843 [0.806, 0.869] | 85.6 | 141.5 | ok |
| cogzilla | 483.97 | 3.462 [3.452, 3.496] | 4.765 [4.653, 4.827] | 483.9 | 284.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 354.88 | 8.50 | skarve | 10 | 10 | 134.33 |
| skarve-skv | 354.88 | 8.50 | terrio | no finite | none | -574.44 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 16.19 | — | 1.224 [1.163, 1.420] | 49.7 | 148.7 | ok |
| skarve-skv (P) | 13.09 | 0.817 [0.704, 0.860] | — | 46.3 | 138.6 | ok |
| exact-feature | 69.14 | 4.254 [3.942, 4.354] | 5.280 [4.804, 5.330] | 160.8 | 118.0 | ok |
| exact-raster | 82.80 | 5.099 [4.416, 5.275] | 6.340 [5.928, 6.409] | 208.7 | 125.4 | ok |
| gdal-feature | 57.54 | 3.584 [3.082, 3.689] | 4.407 [4.289, 4.488] | 160.1 | 128.4 | ok |
| gdal-raster | 98.43 | 6.091 [5.324, 6.316] | 7.435 [6.824, 7.667] | 239.5 | 139.3 | ok |
| exactextractr | 436.78 | 19.896 [8.634, 29.320] | 33.550 [10.635, 34.771] | 519.0 | 749.1 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 27.18 | 1.660 [1.458, 1.787] | 2.057 [1.930, 2.105] | 66.0 | 109.5 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 224.42 | 10.65 | skarve | 73 | none | -178.86 |
| skarve-skv | 224.42 | 10.65 | terrio | 16 | none | -42.44 |

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 42.58 | — | 1.329 [1.093, 1.348] | 42.6 | 146.7 | ok |
| skarve-skv (P) | 32.78 | 0.753 [0.742, 0.915] | — | 32.7 | 137.7 | ok |
| exact-feature | 58.19 | 1.362 [1.342, 1.384] | 1.783 [1.524, 1.823] | 58.2 | 118.7 | ok |
| exact-raster | 69.99 | 1.643 [1.634, 1.658] | 2.158 [1.794, 2.229] | 70.0 | 124.8 | ok |
| gdal-feature | 54.50 | 1.275 [1.270, 1.298] | 1.658 [1.393, 1.750] | 54.4 | 115.3 | ok |
| gdal-raster | 86.35 | 2.017 [2.010, 2.035] | 2.668 [2.200, 2.806] | 86.3 | 139.0 | ok |
| exactextractr | 429.96 | 10.101 [3.377, 10.476] | 11.446 [4.371, 13.959] | 430.0 | 747.6 | ok |
| terra | — | — | — | — | — | different definition · Ellipsoidal cell fraction |
| terrio | 47.52 | 1.112 [1.081, 1.137] | 1.456 [1.229, 1.505] | 47.5 | 96.7 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 406.97 | 10.65 | skarve | 42 | none | -282.78 |
| skarve-skv | 406.97 | 10.65 | terrio | 28 | none | -225.72 |

## Native command replicas · [gha-52366246894-161970570296](https://github.com/FlorentCf/skarve/actions/runs/52366246894/job/161970570296)

Engine 3071aa403975049a5a64cbc714c989d969875615 • AMD EPYC 9V74 80-Core Processor • CPUs [0, 1, 2, 3] · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.54 | — | 4.697 [4.537, 4.893] | 14.0 | 15.8 | ok |
| skarve-skv (P) | 2.89 | 0.213 [0.204, 0.220] | — | 3.3 | 11.1 | ok |
| cpp-feature | 41.36 | 3.058 [3.021, 3.091] | 14.327 [13.976, 15.074] | 41.3 | 66.5 | ok |
| cpp-raster | 58.09 | 4.302 [4.224, 4.342] | 20.060 [19.644, 21.076] | 105.1 | 101.8 | ok |
| cpp-parallel | 59.29 | 4.390 [4.321, 4.434] | 20.416 [20.148, 21.463] | 110.1 | 102.0 | ok |
| cpp-parallel-small | 46.68 | 3.467 [3.408, 3.834] | 16.625 [15.963, 17.938] | 61.8 | 77.1 | ok |
| gdal-feature | 38.97 | 2.891 [2.837, 2.929] | 13.589 [13.177, 14.179] | 38.9 | 66.2 | ok |
| gdal-raster | 81.69 | 6.046 [5.987, 6.125] | 28.229 [27.439, 29.698] | 191.9 | 137.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 210.29 | 8.50 | skarve | 20 | none | -71.81 |
| skarve-skv | 210.29 | 8.50 | gdal-feature | 6 | 6 | 259.62 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.30 | — | 5.066 [5.031, 5.099] | 13.2 | 15.7 | ok |
| skarve-skv (P) | 2.63 | 0.197 [0.196, 0.199] | — | 2.6 | 11.0 | ok |
| cpp-feature | 41.19 | 3.107 [3.065, 3.162] | 15.797 [15.524, 15.913] | 41.1 | 66.7 | ok |
| cpp-raster | 82.47 | 6.203 [6.112, 6.239] | 31.333 [31.093, 31.409] | 82.4 | 98.3 | ok |
| cpp-parallel | 83.12 | 6.256 [6.190, 6.309] | 31.696 [31.567, 31.814] | 83.0 | 98.5 | ok |
| cpp-parallel-small | 55.14 | 4.145 [4.133, 4.197] | 21.042 [20.807, 21.127] | 55.1 | 74.5 | ok |
| gdal-feature | 39.10 | 2.949 [2.898, 2.979] | 14.855 [14.734, 15.001] | 39.0 | 66.1 | ok |
| gdal-raster | 100.97 | 7.579 [7.547, 7.698] | 38.508 [38.055, 38.874] | 100.9 | 134.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 355.15 | 8.50 | skarve | 34 | none | -216.65 |
| skarve-skv | 355.15 | 8.50 | gdal-feature | 10 | 10 | 119.72 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.96 | — | 5.860 [5.828, 5.944] | 41.4 | 22.5 | ok |
| skarve-skv (P) | 6.96 | 0.171 [0.168, 0.172] | — | 7.5 | 11.2 | ok |
| cpp-feature | 60.63 | 1.484 [1.466, 1.490] | 8.712 [8.581, 8.815] | 88.9 | 83.7 | ok |
| cpp-raster | 69.11 | 1.682 [1.669, 1.702] | 9.908 [9.753, 10.114] | 115.3 | 103.6 | ok |
| cpp-parallel | 70.18 | 1.713 [1.707, 1.733] | 10.134 [10.001, 10.272] | 121.4 | 102.0 | ok |
| cpp-parallel-small | 63.23 | 1.543 [1.517, 1.560] | 9.037 [8.967, 9.226] | 124.3 | 94.7 | ok |
| gdal-feature | 57.67 | 1.403 [1.392, 1.420] | 8.288 [8.161, 8.416] | 87.1 | 87.3 | ok |
| gdal-raster | 90.18 | 2.199 [2.192, 2.210] | 12.921 [12.817, 13.083] | 201.9 | 137.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 210.29 | 8.50 | skarve | 7 | 7 | 233.49 |
| skarve-skv | 210.29 | 8.50 | gdal-feature | 5 | 5 | 448.69 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.63 | — | 6.137 [6.094, 6.202] | 40.6 | 22.1 | ok |
| skarve-skv (P) | 6.62 | 0.163 [0.161, 0.164] | — | 6.6 | 11.2 | ok |
| cpp-feature | 74.50 | 1.833 [1.823, 1.851] | 11.229 [11.179, 11.405] | 74.4 | 77.9 | ok |
| cpp-raster | 92.55 | 2.276 [2.263, 2.298] | 13.965 [13.865, 14.130] | 92.5 | 100.1 | ok |
| cpp-parallel | 94.11 | 2.316 [2.295, 2.324] | 14.154 [14.094, 14.280] | 94.0 | 105.3 | ok |
| cpp-parallel-small | 79.15 | 1.943 [1.931, 1.959] | 11.960 [11.812, 12.023] | 79.1 | 84.3 | ok |
| gdal-feature | 72.29 | 1.777 [1.755, 1.790] | 10.854 [10.785, 10.944] | 72.2 | 81.3 | ok |
| gdal-raster | 110.09 | 2.707 [2.701, 2.723] | 16.591 [16.500, 16.753] | 110.0 | 134.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 355.15 | 8.50 | skarve | 11 | 11 | 87.40 |
| skarve-skv | 355.15 | 8.50 | gdal-feature | 6 | 6 | 496.80 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.65 | — | 1.582 [1.507, 1.727] | 121.9 | 39.6 | ok |
| skarve-skv (P) | 36.40 | 0.632 [0.579, 0.664] | — | 72.4 | 17.5 | ok |
| cpp-feature | 125.37 | 2.159 [2.012, 2.303] | 3.457 [3.403, 3.541] | 125.8 | 81.2 | ok |
| cpp-raster | 109.36 | 1.889 [1.760, 2.007] | 3.021 [2.978, 3.086] | 156.9 | 103.6 | ok |
| cpp-parallel | 111.10 | 1.913 [1.778, 2.038] | 3.074 [3.026, 3.126] | 161.7 | 103.8 | ok |
| cpp-parallel-small | 112.39 | 1.911 [1.680, 1.995] | 2.975 [2.902, 3.214] | 237.5 | 120.0 | ok |
| gdal-feature | 120.67 | 2.078 [1.926, 2.227] | 3.336 [3.310, 3.388] | 121.2 | 81.0 | ok |
| gdal-raster | 128.60 | 2.196 [2.051, 2.381] | 3.549 [3.520, 3.634] | 240.7 | 139.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 210.29 | 8.50 | skarve | 10 | 10 | 79.83 |
| skarve-skv | 210.29 | 8.50 | cpp-raster | 3 | 3 | 741.52 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 94.31 | — | 1.631 [1.625, 1.643] | 94.2 | 33.5 | ok |
| skarve-skv (P) | 57.75 | 0.613 [0.609, 0.616] | — | 57.7 | 15.7 | ok |
| cpp-feature | 123.02 | 1.308 [1.296, 1.315] | 2.133 [2.122, 2.144] | 122.9 | 83.2 | ok |
| cpp-raster | 133.28 | 1.413 [1.398, 1.422] | 2.313 [2.294, 2.320] | 133.2 | 100.3 | ok |
| cpp-parallel | 134.34 | 1.425 [1.415, 1.431] | 2.326 [2.318, 2.338] | 134.3 | 100.6 | ok |
| cpp-parallel-small | 131.72 | 1.400 [1.391, 1.410] | 2.287 [2.269, 2.299] | 131.6 | 92.2 | ok |
| gdal-feature | 118.23 | 1.256 [1.250, 1.262] | 2.053 [2.043, 2.062] | 118.1 | 83.0 | ok |
| gdal-raster | 147.05 | 1.559 [1.554, 1.573] | 2.551 [2.534, 2.559] | 146.9 | 135.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 355.15 | 8.50 | skarve | 10 | 10 | 119.65 |
| skarve-skv | 355.15 | 8.50 | gdal-feature | 6 | 6 | 434.97 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 77.87 | — | 1.886 [1.830, 1.916] | 185.8 | 41.4 | ok |
| skarve-skv (P) | 40.95 | 0.530 [0.522, 0.546] | — | 147.2 | 17.8 | ok |
| cpp-feature | 216.05 | 2.780 [2.755, 2.900] | 5.283 [5.242, 5.300] | 217.6 | 84.3 | ok |
| cpp-raster | 199.36 | 2.575 [2.539, 2.642] | 4.887 [4.815, 4.895] | 246.4 | 103.6 | ok |
| cpp-parallel | 201.44 | 2.595 [2.562, 2.711] | 4.936 [4.882, 4.971] | 252.6 | 103.9 | ok |
| cpp-parallel-small | 139.33 | 1.798 [1.761, 1.857] | 3.417 [3.321, 3.438] | 384.3 | 120.2 | ok |
| gdal-feature | 215.76 | 2.769 [2.736, 2.877] | 5.267 [5.222, 5.368] | 218.3 | 83.8 | ok |
| gdal-raster | 217.95 | 2.800 [2.760, 2.928] | 5.317 [5.258, 5.369] | 329.7 | 139.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 210.29 | 8.50 | skarve | 6 | 6 | 258.95 |
| skarve-skv | 210.29 | 8.50 | cpp-parallel-small | 3 | 3 | 1,066.16 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 139.89 | — | 1.319 [1.314, 1.326] | 139.8 | 37.5 | ok |
| skarve-skv (P) | 105.95 | 0.758 [0.754, 0.761] | — | 105.9 | 20.6 | ok |
| cpp-feature | 206.31 | 1.476 [1.471, 1.490] | 1.951 [1.942, 1.960] | 206.2 | 82.5 | ok |
| cpp-raster | 220.47 | 1.579 [1.565, 1.587] | 2.083 [2.070, 2.104] | 220.4 | 101.7 | ok |
| cpp-parallel | 222.95 | 1.591 [1.585, 1.603] | 2.104 [2.091, 2.113] | 222.8 | 101.9 | ok |
| cpp-parallel-small | 219.15 | 1.574 [1.562, 1.580] | 2.072 [2.060, 2.093] | 219.1 | 93.3 | ok |
| gdal-feature | 202.25 | 1.448 [1.441, 1.454] | 1.910 [1.900, 1.932] | 202.2 | 82.1 | ok |
| gdal-raster | 235.26 | 1.679 [1.672, 1.686] | 2.217 [2.206, 2.227] | 235.1 | 136.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 355.15 | 8.50 | skarve | 11 | 11 | 86.77 |
| skarve-skv | 355.15 | 8.50 | gdal-feature | 4 | 4 | 902.71 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.97 | — | 3.004 [2.989, 3.025] | 63.5 | 26.4 | ok |
| skarve-skv (P) | 20.96 | 0.333 [0.331, 0.335] | — | 22.7 | 13.7 | ok |
| cpp-feature | 79.64 | 1.267 [1.256, 1.274] | 3.813 [3.785, 3.822] | 79.7 | 78.1 | ok |
| cpp-raster | 73.01 | 1.159 [1.156, 1.169] | 3.483 [3.471, 3.509] | 120.5 | 102.3 | ok |
| cpp-parallel | 74.60 | 1.187 [1.174, 1.211] | 3.560 [3.546, 3.608] | 125.9 | 102.2 | ok |
| cpp-parallel-small | 65.41 | 1.046 [1.003, 1.066] | 3.164 [3.015, 3.205] | 130.0 | 95.1 | ok |
| gdal-feature | 78.02 | 1.239 [1.230, 1.246] | 3.719 [3.702, 3.730] | 78.2 | 78.1 | ok |
| gdal-raster | 97.16 | 1.547 [1.533, 1.567] | 4.646 [4.601, 4.698] | 209.2 | 137.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 210.29 | 8.50 | skarve | 6 | 6 | 335.52 |
| skarve-skv | 210.29 | 8.50 | cpp-parallel-small | 5 | 5 | 365.48 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.26 | — | 3.004 [2.988, 3.021] | 62.2 | 26.4 | ok |
| skarve-skv (P) | 20.72 | 0.333 [0.331, 0.335] | — | 20.6 | 12.6 | ok |
| cpp-feature | 77.01 | 1.238 [1.233, 1.241] | 3.717 [3.707, 3.726] | 76.9 | 75.6 | ok |
| cpp-raster | 96.67 | 1.553 [1.548, 1.562] | 4.666 [4.637, 4.697] | 96.6 | 99.4 | ok |
| cpp-parallel | 97.65 | 1.565 [1.559, 1.582] | 4.722 [4.689, 4.727] | 97.6 | 99.6 | ok |
| cpp-parallel-small | 82.87 | 1.332 [1.325, 1.338] | 3.998 [3.980, 4.017] | 82.8 | 79.8 | ok |
| gdal-feature | 74.99 | 1.205 [1.199, 1.215] | 3.624 [3.601, 3.636] | 74.9 | 75.5 | ok |
| gdal-raster | 116.03 | 1.864 [1.852, 1.872] | 5.596 [5.555, 5.654] | 115.9 | 134.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 355.15 | 8.50 | skarve | 9 | 9 | 184.51 |
| skarve-skv | 355.15 | 8.50 | gdal-feature | 7 | 7 | 351.54 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.01 | — | 0.975 [0.956, 1.002] | 56.9 | 20.6 | ok |
| skarve-skv (P) | 28.62 | 1.025 [0.998, 1.046] | — | 59.8 | 21.8 | ok |
| cpp-feature | 58.90 | 2.116 [2.092, 2.131] | 2.065 [2.005, 2.119] | 58.7 | 64.2 | ok |
| cpp-raster | 61.27 | 2.185 [2.167, 2.217] | 2.147 [2.106, 2.165] | 61.2 | 68.1 | ok |
| cpp-parallel | 62.34 | 2.247 [2.210, 2.270] | 2.196 [2.150, 2.224] | 66.0 | 68.6 | ok |
| cpp-parallel-small | 62.60 | 2.237 [2.220, 2.275] | 2.209 [2.154, 2.229] | 66.3 | 68.5 | ok |
| gdal-feature | 56.43 | 2.026 [1.998, 2.043] | 1.960 [1.929, 2.028] | 56.3 | 64.1 | ok |
| gdal-raster | 57.87 | 2.071 [2.051, 2.103] | 2.036 [1.978, 2.071] | 57.8 | 66.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.43 | 0.12 | skarve | no finite | none | -14.79 |
| skarve-skv | 6.43 | 0.12 | gdal-feature | 1 | 1 | 356.29 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.07 | — | 1.006 [0.997, 1.009] | 48.0 | 20.1 | ok |
| skarve-skv (P) | 48.06 | 0.994 [0.991, 1.003] | — | 48.0 | 20.5 | ok |
| cpp-feature | 58.73 | 1.224 [1.215, 1.241] | 1.227 [1.223, 1.249] | 58.6 | 64.5 | ok |
| cpp-raster | 61.62 | 1.276 [1.267, 1.288] | 1.278 [1.273, 1.295] | 61.5 | 68.3 | ok |
| cpp-parallel | 62.32 | 1.300 [1.291, 1.305] | 1.302 [1.292, 1.310] | 62.2 | 68.5 | ok |
| cpp-parallel-small | 62.26 | 1.296 [1.289, 1.304] | 1.299 [1.291, 1.316] | 62.2 | 68.5 | ok |
| gdal-feature | 57.37 | 1.189 [1.181, 1.198] | 1.196 [1.188, 1.199] | 57.3 | 64.1 | ok |
| gdal-raster | 58.17 | 1.211 [1.201, 1.221] | 1.211 [1.205, 1.228] | 58.1 | 66.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.42 | 0.12 | skarve | 572 | none | -3.81 |
| skarve-skv | 6.42 | 0.12 | gdal-feature | 1 | 1 | 114.41 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.29 | — | 1.135 [1.119, 1.145] | 151.6 | 36.0 | ok |
| skarve-skv (P) | 40.98 | 0.881 [0.873, 0.894] | — | 147.5 | 18.0 | ok |
| cpp-feature | 112.64 | 2.430 [2.396, 2.446] | 2.744 [2.737, 2.766] | 117.8 | 84.6 | ok |
| cpp-raster | 99.42 | 2.140 [2.113, 2.179] | 2.423 [2.398, 2.461] | 127.8 | 92.2 | ok |
| cpp-parallel | 103.33 | 2.232 [2.212, 2.268] | 2.530 [2.489, 2.573] | 135.7 | 92.4 | ok |
| cpp-parallel-small | 96.17 | 2.077 [1.997, 2.121] | 2.358 [2.281, 2.400] | 207.2 | 128.4 | ok |
| gdal-feature | 111.51 | 2.384 [2.360, 2.427] | 2.704 [2.675, 2.740] | 120.4 | 84.1 | ok |
| gdal-raster | 97.78 | 2.104 [2.090, 2.142] | 2.388 [2.341, 2.408] | 174.0 | 134.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 64.95 | 2.21 | skarve | 13 | 13 | 2.28 |
| skarve-skv | 64.95 | 2.21 | cpp-parallel-small | 2 | 2 | 649.90 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 114.21 | — | 1.051 [1.042, 1.055] | 114.1 | 43.4 | ok |
| skarve-skv (P) | 108.80 | 0.952 [0.947, 0.959] | — | 108.7 | 29.4 | ok |
| cpp-feature | 98.22 | 0.860 [0.856, 0.865] | 0.901 [0.897, 0.905] | 98.1 | 86.1 | ok |
| cpp-raster | 123.63 | 1.081 [1.076, 1.090] | 1.133 [1.128, 1.145] | 123.5 | 111.8 | ok |
| cpp-parallel | 127.15 | 1.108 [1.103, 1.119] | 1.167 [1.160, 1.173] | 127.1 | 112.0 | ok |
| cpp-parallel-small | 114.96 | 1.003 [1.000, 1.012] | 1.055 [1.049, 1.060] | 114.9 | 96.1 | ok |
| gdal-feature | 87.19 | 0.764 [0.762, 0.766] | 0.801 [0.797, 0.806] | 87.1 | 85.6 | ok |
| gdal-raster | 129.37 | 1.135 [1.122, 1.142] | 1.187 [1.172, 1.201] | 129.3 | 153.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 113.33 | 2.21 | skarve | 21 | none | -44.30 |
| skarve-skv | 113.33 | 2.21 | gdal-feature | no finite | none | -394.76 |

## Native command replicas · [gha-52366246894-161970570485](https://github.com/FlorentCf/skarve/actions/runs/52366246894/job/161970570485)

Engine 3071aa403975049a5a64cbc714c989d969875615 • AMD EPYC 9V74 80-Core Processor • CPUs [0, 1, 2, 3] · Cold process, native CSV · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.52 | — | 4.654 [4.489, 4.928] | 13.9 | 15.3 | ok |
| skarve-skv (P) | 2.93 | 0.215 [0.203, 0.223] | — | 3.3 | 10.7 | ok |
| cpp-feature | 41.34 | 3.065 [3.015, 3.195] | 14.210 [13.821, 15.746] | 41.2 | 66.7 | ok |
| cpp-raster | 58.30 | 4.280 [4.168, 4.386] | 19.636 [19.115, 21.052] | 105.6 | 101.8 | ok |
| cpp-parallel | 58.79 | 4.347 [4.268, 4.397] | 20.150 [19.389, 20.823] | 109.0 | 102.0 | ok |
| cpp-parallel-small | 49.91 | 3.696 [3.430, 3.817] | 16.919 [16.592, 17.843] | 69.7 | 77.2 | ok |
| gdal-feature | 38.72 | 2.887 [2.799, 2.980] | 13.310 [13.026, 14.194] | 38.7 | 66.2 | ok |
| gdal-raster | 81.99 | 6.070 [5.910, 6.156] | 28.274 [27.231, 29.230] | 191.4 | 137.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 216.62 | 8.50 | skarve | 21 | none | -77.85 |
| skarve-skv | 216.62 | 8.50 | gdal-feature | 7 | 6 | 260.08 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.18 | — | 5.078 [4.982, 5.135] | 13.1 | 15.3 | ok |
| skarve-skv (P) | 2.61 | 0.197 [0.195, 0.201] | — | 2.5 | 10.6 | ok |
| cpp-feature | 40.01 | 3.049 [3.006, 3.142] | 15.593 [15.075, 15.957] | 39.9 | 66.7 | ok |
| cpp-raster | 81.41 | 6.189 [6.140, 6.253] | 31.149 [30.833, 31.542] | 81.3 | 98.3 | ok |
| cpp-parallel | 82.62 | 6.279 [6.217, 6.378] | 31.806 [31.355, 34.197] | 82.5 | 98.5 | ok |
| cpp-parallel-small | 54.24 | 4.131 [4.040, 4.170] | 20.705 [20.598, 21.008] | 54.2 | 74.5 | ok |
| gdal-feature | 38.76 | 2.941 [2.876, 2.970] | 14.820 [14.412, 15.140] | 38.7 | 66.1 | ok |
| gdal-raster | 100.35 | 7.587 [7.538, 7.747] | 38.598 [37.809, 39.350] | 100.3 | 134.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 369.46 | 8.50 | skarve | 35 | none | -231.82 |
| skarve-skv | 369.46 | 8.50 | gdal-feature | 11 | 11 | 98.38 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.63 | — | 5.843 [5.780, 5.973] | 41.1 | 21.9 | ok |
| skarve-skv (P) | 6.96 | 0.171 [0.167, 0.173] | — | 7.4 | 10.9 | ok |
| cpp-feature | 60.27 | 1.486 [1.475, 1.506] | 8.680 [8.625, 8.865] | 88.1 | 83.7 | ok |
| cpp-raster | 69.56 | 1.710 [1.689, 1.725] | 9.981 [9.725, 10.417] | 115.1 | 103.8 | ok |
| cpp-parallel | 70.51 | 1.730 [1.721, 1.745] | 10.132 [10.015, 10.352] | 121.3 | 102.0 | ok |
| cpp-parallel-small | 62.85 | 1.545 [1.511, 1.563] | 9.032 [8.873, 9.136] | 122.7 | 94.8 | ok |
| gdal-feature | 57.74 | 1.421 [1.412, 1.431] | 8.281 [8.204, 8.496] | 87.5 | 87.3 | ok |
| gdal-raster | 90.79 | 2.230 [2.223, 2.282] | 13.218 [12.840, 13.487] | 200.7 | 137.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 216.62 | 8.50 | skarve | 7 | 7 | 222.05 |
| skarve-skv | 216.62 | 8.50 | gdal-feature | 5 | 5 | 444.08 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.22 | — | 6.084 [6.066, 6.220] | 40.2 | 21.7 | ok |
| skarve-skv (P) | 6.60 | 0.164 [0.161, 0.165] | — | 6.5 | 11.0 | ok |
| cpp-feature | 73.40 | 1.822 [1.814, 1.829] | 11.124 [11.052, 11.268] | 73.3 | 77.8 | ok |
| cpp-raster | 91.38 | 2.279 [2.249, 2.298] | 13.921 [13.750, 14.164] | 91.3 | 100.1 | ok |
| cpp-parallel | 93.11 | 2.311 [2.297, 2.336] | 14.099 [14.017, 14.404] | 93.0 | 105.3 | ok |
| cpp-parallel-small | 77.78 | 1.934 [1.914, 1.954] | 11.840 [11.726, 12.050] | 77.6 | 84.3 | ok |
| gdal-feature | 70.98 | 1.766 [1.756, 1.782] | 10.768 [10.700, 10.923] | 70.9 | 81.3 | ok |
| gdal-raster | 108.09 | 2.694 [2.667, 2.749] | 16.463 [16.248, 16.828] | 108.0 | 134.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 369.46 | 8.50 | skarve | 11 | 12 | 67.83 |
| skarve-skv | 369.46 | 8.50 | gdal-feature | 6 | 6 | 469.45 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.68 | — | 1.589 [1.465, 1.642] | 120.4 | 38.9 | ok |
| skarve-skv (P) | 36.22 | 0.629 [0.609, 0.682] | — | 72.0 | 16.8 | ok |
| cpp-feature | 125.40 | 2.202 [2.107, 2.368] | 3.460 [3.431, 3.485] | 125.8 | 81.2 | ok |
| cpp-raster | 109.06 | 1.898 [1.834, 2.058] | 3.007 [2.995, 3.030] | 156.1 | 103.5 | ok |
| cpp-parallel | 110.56 | 1.906 [1.874, 2.077] | 3.042 [3.024, 3.058] | 161.5 | 103.6 | ok |
| cpp-parallel-small | 108.59 | 1.913 [1.823, 1.991] | 2.999 [2.884, 3.132] | 236.1 | 118.8 | ok |
| gdal-feature | 120.26 | 2.120 [2.016, 2.284] | 3.309 [3.298, 3.343] | 120.8 | 81.0 | ok |
| gdal-raster | 128.23 | 2.240 [2.160, 2.436] | 3.538 [3.490, 3.586] | 237.8 | 139.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 216.62 | 8.50 | skarve | 11 | 11 | 41.62 |
| skarve-skv | 216.62 | 8.50 | cpp-parallel-small | 3 | 3 | 723.49 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 94.04 | — | 1.634 [1.629, 1.639] | 93.9 | 33.1 | ok |
| skarve-skv (P) | 57.68 | 0.612 [0.610, 0.614] | — | 57.6 | 15.4 | ok |
| cpp-feature | 123.09 | 1.308 [1.301, 1.313] | 2.132 [2.122, 2.148] | 123.0 | 83.2 | ok |
| cpp-raster | 132.56 | 1.409 [1.395, 1.418] | 2.302 [2.286, 2.320] | 132.5 | 100.3 | ok |
| cpp-parallel | 134.00 | 1.424 [1.412, 1.429] | 2.327 [2.314, 2.329] | 133.9 | 100.6 | ok |
| cpp-parallel-small | 132.11 | 1.401 [1.394, 1.421] | 2.291 [2.277, 2.316] | 132.0 | 92.2 | ok |
| gdal-feature | 117.99 | 1.252 [1.245, 1.259] | 2.048 [2.035, 2.058] | 117.9 | 83.1 | ok |
| gdal-raster | 146.73 | 1.559 [1.549, 1.565] | 2.549 [2.528, 2.555] | 146.6 | 135.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 369.46 | 8.50 | skarve | 11 | 11 | 105.13 |
| skarve-skv | 369.46 | 8.50 | gdal-feature | 7 | 7 | 416.53 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 75.99 | — | 1.810 [1.738, 1.880] | 176.4 | 41.5 | ok |
| skarve-skv (P) | 40.87 | 0.552 [0.532, 0.575] | — | 147.2 | 17.4 | ok |
| cpp-feature | 215.78 | 2.849 [2.816, 2.965] | 5.262 [5.149, 5.326] | 217.2 | 84.3 | ok |
| cpp-raster | 198.91 | 2.671 [2.595, 2.763] | 4.845 [4.806, 4.922] | 246.2 | 103.6 | ok |
| cpp-parallel | 201.82 | 2.723 [2.613, 2.785] | 4.909 [4.848, 4.998] | 252.9 | 103.8 | ok |
| cpp-parallel-small | 139.37 | 1.868 [1.803, 1.944] | 3.382 [3.339, 3.488] | 385.0 | 120.0 | ok |
| gdal-feature | 214.22 | 2.908 [2.786, 2.947] | 5.239 [5.164, 5.299] | 216.6 | 83.8 | ok |
| gdal-raster | 215.41 | 2.864 [2.808, 2.997] | 5.260 [5.174, 5.320] | 326.9 | 139.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 216.62 | 8.50 | skarve | 7 | 7 | 217.71 |
| skarve-skv | 216.62 | 8.50 | cpp-parallel-small | 3 | 3 | 1,063.13 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 139.67 | — | 1.317 [1.312, 1.322] | 139.6 | 37.3 | ok |
| skarve-skv (P) | 106.04 | 0.759 [0.757, 0.762] | — | 105.9 | 20.4 | ok |
| cpp-feature | 206.47 | 1.484 [1.473, 1.488] | 1.949 [1.938, 1.957] | 206.4 | 82.5 | ok |
| cpp-raster | 220.90 | 1.579 [1.576, 1.587] | 2.082 [2.075, 2.091] | 220.8 | 101.7 | ok |
| cpp-parallel | 223.40 | 1.600 [1.587, 1.608] | 2.105 [2.096, 2.116] | 223.3 | 101.8 | ok |
| cpp-parallel-small | 218.95 | 1.570 [1.558, 1.576] | 2.063 [2.050, 2.074] | 218.8 | 93.4 | ok |
| gdal-feature | 201.66 | 1.445 [1.434, 1.451] | 1.905 [1.886, 1.918] | 201.6 | 82.2 | ok |
| gdal-raster | 233.69 | 1.672 [1.663, 1.680] | 2.207 [2.192, 2.211] | 233.6 | 136.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 369.46 | 8.50 | skarve | 11 | 12 | 66.28 |
| skarve-skv | 369.46 | 8.50 | gdal-feature | 4 | 4 | 886.15 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.59 | — | 2.986 [2.971, 3.027] | 63.0 | 26.0 | ok |
| skarve-skv (P) | 20.93 | 0.335 [0.330, 0.337] | — | 22.7 | 13.2 | ok |
| cpp-feature | 80.32 | 1.279 [1.269, 1.292] | 3.830 [3.812, 3.863] | 80.3 | 78.1 | ok |
| cpp-raster | 73.91 | 1.185 [1.175, 1.188] | 3.541 [3.511, 3.554] | 121.3 | 102.3 | ok |
| cpp-parallel | 74.90 | 1.197 [1.184, 1.211] | 3.583 [3.545, 3.621] | 125.8 | 102.2 | ok |
| cpp-parallel-small | 66.40 | 1.060 [1.024, 1.075] | 3.173 [3.058, 3.205] | 132.1 | 95.1 | ok |
| gdal-feature | 78.30 | 1.251 [1.239, 1.259] | 3.737 [3.724, 3.760] | 78.5 | 78.1 | ok |
| gdal-raster | 98.09 | 1.558 [1.540, 1.586] | 4.682 [4.625, 4.758] | 208.6 | 137.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 216.62 | 8.50 | skarve | 6 | 6 | 326.12 |
| skarve-skv | 216.62 | 8.50 | cpp-parallel-small | 5 | 5 | 369.21 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 61.85 | — | 2.990 [2.977, 3.014] | 61.8 | 26.0 | ok |
| skarve-skv (P) | 20.70 | 0.334 [0.332, 0.336] | — | 20.6 | 12.1 | ok |
| cpp-feature | 77.10 | 1.247 [1.239, 1.262] | 3.744 [3.707, 3.770] | 77.0 | 75.6 | ok |
| cpp-raster | 96.53 | 1.561 [1.554, 1.578] | 4.678 [4.658, 4.712] | 96.4 | 99.4 | ok |
| cpp-parallel | 97.66 | 1.579 [1.567, 1.585] | 4.717 [4.682, 4.745] | 97.6 | 99.6 | ok |
| cpp-parallel-small | 82.16 | 1.329 [1.319, 1.343] | 3.980 [3.957, 4.037] | 82.1 | 79.8 | ok |
| gdal-feature | 74.99 | 1.212 [1.204, 1.227] | 3.628 [3.599, 3.668] | 74.9 | 75.5 | ok |
| gdal-raster | 115.83 | 1.875 [1.859, 1.882] | 5.587 [5.552, 5.676] | 115.7 | 134.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 369.46 | 8.50 | skarve | 9 | 9 | 167.54 |
| skarve-skv | 369.46 | 8.50 | gdal-feature | 7 | 7 | 338.84 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 27.72 | — | 0.974 [0.964, 1.005] | 56.4 | 20.1 | ok |
| skarve-skv (P) | 28.52 | 1.026 [0.995, 1.037] | — | 59.5 | 21.4 | ok |
| cpp-feature | 58.50 | 2.110 [2.059, 2.149] | 2.045 [2.029, 2.136] | 58.4 | 64.2 | ok |
| cpp-raster | 60.56 | 2.165 [2.118, 2.215] | 2.133 [2.094, 2.157] | 60.5 | 68.1 | ok |
| cpp-parallel | 61.98 | 2.237 [2.173, 2.271] | 2.173 [2.143, 2.218] | 65.6 | 68.5 | ok |
| cpp-parallel-small | 62.10 | 2.239 [2.179, 2.278] | 2.183 [2.167, 2.228] | 65.7 | 68.5 | ok |
| gdal-feature | 55.64 | 2.010 [1.982, 2.053] | 1.961 [1.945, 2.020] | 55.5 | 64.2 | ok |
| gdal-raster | 57.13 | 2.058 [1.989, 2.107] | 2.015 [1.980, 2.042] | 57.0 | 66.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 39.68 | 0.12 | skarve | no finite | none | -46.67 |
| skarve-skv | 39.68 | 0.12 | gdal-feature | 2 | 2 | 320.73 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.21 | — | 0.992 [0.991, 1.001] | 48.1 | 19.7 | ok |
| skarve-skv (P) | 48.48 | 1.008 [0.999, 1.009] | — | 48.4 | 20.3 | ok |
| cpp-feature | 58.90 | 1.227 [1.216, 1.244] | 1.217 [1.210, 1.237] | 58.8 | 64.4 | ok |
| cpp-raster | 62.00 | 1.281 [1.271, 1.300] | 1.269 [1.267, 1.298] | 61.9 | 68.4 | ok |
| cpp-parallel | 62.62 | 1.302 [1.290, 1.316] | 1.292 [1.279, 1.310] | 62.5 | 68.4 | ok |
| cpp-parallel-small | 62.97 | 1.306 [1.289, 1.323] | 1.296 [1.274, 1.313] | 62.9 | 68.5 | ok |
| gdal-feature | 57.98 | 1.203 [1.184, 1.217] | 1.192 [1.175, 1.207] | 57.9 | 64.1 | ok |
| gdal-raster | 59.14 | 1.228 [1.203, 1.261] | 1.215 [1.203, 1.250] | 59.0 | 66.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.51 | 0.12 | skarve | no finite | none | -9.88 |
| skarve-skv | 6.51 | 0.12 | gdal-feature | 1 | 1 | 122.59 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.31 | — | 1.114 [1.096, 1.132] | 151.2 | 35.9 | ok |
| skarve-skv (P) | 41.31 | 0.898 [0.883, 0.912] | — | 147.3 | 17.5 | ok |
| cpp-feature | 113.05 | 2.445 [2.428, 2.491] | 2.753 [2.721, 2.779] | 118.0 | 84.6 | ok |
| cpp-raster | 100.24 | 2.174 [2.115, 2.192] | 2.422 [2.340, 2.455] | 127.8 | 92.2 | ok |
| cpp-parallel | 103.88 | 2.249 [2.222, 2.309] | 2.512 [2.488, 2.582] | 136.1 | 92.5 | ok |
| cpp-parallel-small | 96.32 | 2.100 [2.038, 2.113] | 2.311 [2.258, 2.358] | 208.7 | 128.2 | ok |
| gdal-feature | 111.97 | 2.423 [2.411, 2.442] | 2.711 [2.658, 2.739] | 120.1 | 84.0 | ok |
| gdal-raster | 99.17 | 2.136 [2.128, 2.150] | 2.396 [2.350, 2.413] | 175.5 | 134.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 185.82 | 2.21 | skarve | 38 | none | -124.22 |
| skarve-skv | 185.82 | 2.21 | cpp-parallel-small | 4 | 4 | 524.25 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 113.90 | — | 1.049 [1.043, 1.052] | 113.8 | 43.1 | ok |
| skarve-skv (P) | 108.94 | 0.954 [0.950, 0.959] | — | 108.6 | 28.9 | ok |
| cpp-feature | 99.04 | 0.870 [0.865, 0.875] | 0.913 [0.907, 0.916] | 98.9 | 86.1 | ok |
| cpp-raster | 124.95 | 1.095 [1.090, 1.103] | 1.150 [1.141, 1.156] | 124.8 | 111.8 | ok |
| cpp-parallel | 128.37 | 1.125 [1.116, 1.137] | 1.178 [1.168, 1.195] | 128.3 | 111.9 | ok |
| cpp-parallel-small | 115.63 | 1.015 [1.013, 1.023] | 1.064 [1.057, 1.067] | 115.5 | 96.1 | ok |
| gdal-feature | 87.64 | 0.771 [0.765, 0.780] | 0.807 [0.804, 0.814] | 87.5 | 85.6 | ok |
| gdal-raster | 129.89 | 1.139 [1.136, 1.151] | 1.194 [1.192, 1.202] | 129.8 | 153.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 117.55 | 2.21 | skarve | 24 | none | -48.80 |
| skarve-skv | 117.55 | 2.21 | gdal-feature | no finite | none | -383.47 |

## Fixed zones and grids on other hosts · [gha-52389605944-162050560343](https://github.com/FlorentCf/skarve/actions/runs/52389605944/job/162050560343)

Engine 3071aa403975049a5a64cbc714c989d969875615 • AMD EPYC 9V74 80-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 29.68 | — | 0.916 [0.853, 0.983] | 62.0 | 40.2 | ok |
| skarve-skv (P) | 32.03 | 1.091 [1.017, 1.172] | — | 68.8 | 41.9 | ok |
| exact-feature | 71.13 | 2.387 [2.339, 2.443] | 2.234 [2.046, 2.352] | 71.1 | 95.2 | ok |
| exact-raster | 57.26 | 1.927 [1.894, 1.967] | 1.802 [1.634, 1.889] | 57.3 | 98.1 | ok |
| gdal-feature | 38.89 | 1.311 [1.277, 1.331] | 1.218 [1.131, 1.288] | 38.9 | 93.5 | ok |
| gdal-raster | 38.68 | 1.291 [1.277, 1.320] | 1.233 [1.097, 1.287] | 38.7 | 96.5 | ok |
| terrio | 47.35 | 1.592 [1.565, 1.621] | 1.483 [1.368, 1.559] | 167.9 | 91.7 | ok |
| geohalo | 83.31 | 2.809 [2.733, 2.833] | 2.597 [2.404, 2.754] | 83.3 | 309.6 | ok |
| extractrs | 33.89 | 1.153 [1.111, 1.192] | 1.015 [0.978, 1.135] | 33.9 | 302.8 | ok |
| geohalo-ram (P) | 2.21 | 0.073 [0.067, 0.076] | 0.067 [0.063, 0.073] | 2.2 | 308.6 | ok |
| extractrs-ram (P) | 2.48 | 0.083 [0.081, 0.087] | 0.075 [0.071, 0.085] | 2.5 | 276.4 | ok |
| geohalo-npz (P) | 5.90 | 0.201 [0.193, 0.206] | 0.183 [0.166, 0.207] | 5.9 | 289.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8.01 | 0.12 | skarve | no finite | none | -43.02 |
| skarve-skv | 8.01 | 0.12 | extractrs | 5 | 3 | 22.53 |
| geohalo-ram | 118.54 | 0.00 | skarve | 5 | 5 | 241.84 |
| geohalo-ram | 118.54 | 0.00 | extractrs | 4 | 4 | 307.39 |
| geohalo-ram | 118.54 | 0.00 | geohalo | 2 | 2 | 938.70 |
| extractrs-ram | 47.84 | 0.00 | skarve | 2 | 2 | 308.32 |
| extractrs-ram | 47.84 | 0.00 | extractrs | 2 | 2 | 373.87 |
| geohalo-npz | 121.46 | 0.47 | skarve | 6 | 5 | 189.58 |
| geohalo-npz | 121.46 | 0.47 | extractrs | 5 | 4 | 255.13 |
| geohalo-npz | 121.46 | 0.47 | geohalo | 2 | 2 | 886.44 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.19 | — | 0.911 [0.903, 0.971] | 56.1 | 44.6 | ok |
| skarve-skv (P) | 60.86 | 1.098 [1.029, 1.107] | — | 60.8 | 38.1 | ok |
| exact-feature | 72.04 | 1.274 [1.218, 1.309] | 1.186 [1.155, 1.215] | 72.0 | 95.1 | ok |
| exact-raster | 57.40 | 1.023 [0.977, 1.037] | 0.941 [0.931, 0.961] | 57.3 | 98.0 | ok |
| gdal-feature | 38.81 | 0.694 [0.657, 0.704] | 0.639 [0.625, 0.653] | 38.8 | 93.7 | ok |
| gdal-raster | 38.82 | 0.693 [0.662, 0.703] | 0.636 [0.630, 0.660] | 38.8 | 96.2 | ok |
| terrio | 111.86 | 1.989 [1.911, 2.023] | 1.835 [1.799, 1.870] | 111.8 | 85.9 | ok |
| geohalo | 83.35 | 1.497 [1.418, 1.518] | 1.368 [1.352, 1.432] | 83.3 | 309.4 | ok |
| extractrs | 34.01 | 0.591 [0.568, 0.621] | 0.557 [0.534, 0.582] | 34.0 | 302.7 | ok |
| geohalo-ram (P) | 2.23 | 0.040 [0.037, 0.041] | 0.037 [0.036, 0.039] | 2.2 | 310.5 | ok |
| extractrs-ram (P) | 2.57 | 0.045 [0.042, 0.046] | 0.041 [0.040, 0.043] | 2.6 | 276.1 | ok |
| geohalo-npz (P) | 5.90 | 0.104 [0.099, 0.109] | 0.098 [0.094, 0.099] | 5.9 | 289.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.96 | 0.12 | skarve | no finite | none | -55.93 |
| skarve-skv | 7.96 | 0.12 | extractrs | no finite | none | -360.54 |
| geohalo-ram | 128.79 | 0.00 | skarve | 3 | 3 | 585.69 |
| geohalo-ram | 128.79 | 0.00 | extractrs | 5 | 5 | 281.07 |
| geohalo-ram | 128.79 | 0.00 | geohalo | 2 | 2 | 938.42 |
| extractrs-ram | 48.03 | 0.00 | skarve | 1 | 1 | 662.69 |
| extractrs-ram | 48.03 | 0.00 | extractrs | 2 | 2 | 358.07 |
| geohalo-npz | 130.96 | 0.47 | skarve | 3 | 3 | 534.50 |
| geohalo-npz | 130.96 | 0.47 | extractrs | 5 | 5 | 229.89 |
| geohalo-npz | 130.96 | 0.47 | geohalo | 2 | 2 | 887.23 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 81.28 | — | 3.168 [3.129, 3.189] | 81.8 | 42.5 | ok |
| skarve-skv (P) | 25.66 | 0.316 [0.314, 0.320] | — | 27.2 | 27.8 | ok |
| exact-feature | 63.34 | 0.779 [0.765, 0.802] | 2.458 [2.430, 2.553] | 63.4 | 116.8 | ok |
| exact-raster | 41.40 | 0.512 [0.500, 0.528] | 1.644 [1.569, 1.675] | 87.8 | 143.6 | ok |
| gdal-feature | 56.20 | 0.693 [0.685, 0.704] | 2.211 [2.160, 2.269] | 56.3 | 119.3 | ok |
| gdal-raster | 72.00 | 0.881 [0.874, 0.910] | 2.788 [2.771, 2.925] | 179.4 | 179.0 | ok |
| terrio | 51.94 | 0.636 [0.621, 0.701] | 2.055 [1.962, 2.212] | 82.4 | 113.4 | ok |
| geohalo | 52.16 | 0.645 [0.616, 0.708] | 2.035 [1.957, 2.214] | 79.6 | 347.1 | ok |
| extractrs | 44.37 | 0.542 [0.529, 0.549] | 1.705 [1.670, 1.792] | 73.3 | 315.0 | ok |
| geohalo-ram (P) | 20.32 | 0.249 [0.246, 0.259] | 0.794 [0.774, 0.836] | 47.9 | 344.0 | ok |
| extractrs-ram (P) | 24.40 | 0.300 [0.291, 0.309] | 0.940 [0.921, 0.970] | 52.8 | 305.4 | ok |
| geohalo-npz (P) | 26.85 | 0.330 [0.318, 0.343] | 1.041 [1.008, 1.093] | 55.8 | 326.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 230.98 | 8.50 | skarve | 5 | 5 | 494.08 |
| skarve-skv | 230.98 | 8.50 | exact-raster | 15 | none | -16.00 |
| geohalo-ram | 57.13 | 0.00 | skarve | 1 | 1 | 733.96 |
| geohalo-ram | 57.13 | 0.00 | exact-raster | 3 | 3 | 223.88 |
| geohalo-ram | 57.13 | 0.00 | geohalo | 2 | 2 | 368.47 |
| extractrs-ram | 37.73 | 0.00 | skarve | 1 | 1 | 704.44 |
| extractrs-ram | 37.73 | 0.00 | exact-raster | 3 | 3 | 194.36 |
| extractrs-ram | 37.73 | 0.00 | extractrs | 2 | 3 | 219.37 |
| geohalo-npz | 60.50 | 0.58 | skarve | 2 | 2 | 646.04 |
| geohalo-npz | 60.50 | 0.58 | exact-raster | 5 | 4 | 135.96 |
| geohalo-npz | 60.50 | 0.58 | geohalo | 3 | 3 | 280.55 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 79.16 | — | 3.087 [3.053, 3.098] | 79.1 | 43.4 | ok |
| skarve-skv (P) | 25.64 | 0.324 [0.323, 0.327] | — | 25.6 | 27.0 | ok |
| exact-feature | 64.31 | 0.811 [0.800, 0.831] | 2.509 [2.472, 2.548] | 64.3 | 106.9 | ok |
| exact-raster | 79.57 | 1.005 [0.837, 1.031] | 3.086 [2.614, 3.187] | 79.5 | 137.8 | ok |
| gdal-feature | 59.63 | 0.752 [0.744, 0.764] | 2.324 [2.230, 2.364] | 59.6 | 109.9 | ok |
| gdal-raster | 111.33 | 1.401 [1.394, 1.436] | 4.337 [4.303, 4.405] | 111.3 | 170.9 | ok |
| terrio | 71.00 | 0.892 [0.877, 0.918] | 2.756 [2.708, 2.834] | 71.0 | 96.6 | ok |
| geohalo | 69.83 | 0.878 [0.873, 0.923] | 2.706 [2.690, 2.826] | 69.7 | 326.3 | ok |
| extractrs | 66.89 | 0.842 [0.840, 0.864] | 2.605 [2.553, 2.667] | 66.9 | 299.6 | ok |
| geohalo-ram (P) | 47.58 | 0.601 [0.594, 0.608] | 1.856 [1.817, 1.866] | 47.4 | 327.1 | ok |
| extractrs-ram (P) | 47.41 | 0.600 [0.594, 0.610] | 1.855 [1.838, 1.861] | 47.4 | 296.5 | ok |
| geohalo-npz (P) | 49.42 | 0.624 [0.619, 0.631] | 1.921 [1.884, 1.960] | 49.4 | 314.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 418.13 | 8.50 | skarve | 8 | 8 | 277.03 |
| skarve-skv | 418.13 | 8.50 | gdal-feature | 13 | 13 | 21.96 |
| geohalo-ram | 68.71 | 0.00 | skarve | 3 | 3 | 342.52 |
| geohalo-ram | 68.71 | 0.00 | gdal-feature | 6 | 6 | 87.45 |
| geohalo-ram | 68.71 | 0.00 | geohalo | 4 | 3 | 232.72 |
| extractrs-ram | 36.08 | 0.00 | skarve | 2 | 2 | 374.98 |
| extractrs-ram | 36.08 | 0.00 | gdal-feature | 3 | 3 | 119.91 |
| extractrs-ram | 36.08 | 0.00 | extractrs | 2 | 2 | 217.57 |
| geohalo-npz | 59.09 | 0.58 | skarve | 2 | 2 | 324.55 |
| geohalo-npz | 59.09 | 0.58 | gdal-feature | 6 | 6 | 69.48 |
| geohalo-npz | 59.09 | 0.58 | geohalo | 3 | 3 | 214.75 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 60.36 | — | 1.395 [1.307, 1.450] | 133.6 | 79.0 | ok |
| skarve-skv (P) | 43.58 | 0.717 [0.690, 0.765] | — | 86.1 | 34.0 | ok |
| exact-feature | 139.05 | 2.284 [2.213, 2.445] | 3.187 [3.164, 3.253] | 139.4 | 127.0 | ok |
| exact-raster | 96.86 | 1.607 [1.522, 1.688] | 2.229 [2.205, 2.264] | 142.5 | 144.3 | ok |
| gdal-feature | 117.70 | 1.967 [1.893, 2.058] | 2.698 [2.680, 2.770] | 118.3 | 136.2 | ok |
| gdal-raster | 112.39 | 1.853 [1.788, 1.976] | 2.584 [2.552, 2.628] | 219.1 | 180.0 | ok |
| terrio | 46.08 | 0.780 [0.724, 0.865] | 1.061 [1.034, 1.101] | 119.1 | 128.4 | ok |
| geohalo | 197.13 | 3.276 [3.062, 3.410] | 4.485 [4.417, 4.631] | 242.9 | 478.0 | ok |
| extractrs | 96.53 | 1.629 [1.541, 1.769] | 2.228 [2.172, 2.377] | 149.1 | 394.9 | ok |
| geohalo-ram (P) | 41.12 | 0.694 [0.669, 0.716] | 0.975 [0.927, 0.999] | 93.4 | 442.7 | ok |
| extractrs-ram (P) | 47.34 | 0.815 [0.714, 0.897] | 1.096 [0.979, 1.248] | 97.9 | 388.6 | ok |
| geohalo-npz (P) | 51.17 | 0.851 [0.801, 0.898] | 1.173 [1.120, 1.207] | 102.5 | 414.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 230.98 | 8.50 | skarve | 14 | none | -16.08 |
| skarve-skv | 230.98 | 8.50 | terrio | 93 | none | -182.18 |
| geohalo-ram | 209.30 | 0.00 | skarve | 11 | 13 | 20.32 |
| geohalo-ram | 209.30 | 0.00 | terrio | 43 | none | -145.78 |
| geohalo-ram | 209.30 | 0.00 | geohalo | 2 | 2 | 1,769.97 |
| extractrs-ram | 69.21 | 0.00 | skarve | 6 | 5 | 80.77 |
| extractrs-ram | 69.21 | 0.00 | terrio | no finite | none | -85.33 |
| extractrs-ram | 69.21 | 0.00 | extractrs | 2 | 2 | 579.70 |
| geohalo-npz | 230.56 | 10.29 | skarve | 26 | none | -113.93 |
| geohalo-npz | 230.56 | 10.29 | terrio | no finite | none | -280.03 |
| geohalo-npz | 230.56 | 10.29 | geohalo | 2 | 2 | 1,635.72 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 119.38 | — | 1.645 [1.634, 1.657] | 119.3 | 53.4 | ok |
| skarve-skv (P) | 72.72 | 0.608 [0.604, 0.612] | — | 72.7 | 31.3 | ok |
| exact-feature | 141.98 | 1.193 [1.185, 1.197] | 1.963 [1.925, 1.986] | 142.0 | 119.9 | ok |
| exact-raster | 119.84 | 1.001 [0.989, 1.019] | 1.648 [1.633, 1.674] | 119.8 | 136.3 | ok |
| gdal-feature | 121.40 | 1.016 [1.007, 1.023] | 1.682 [1.655, 1.692] | 121.4 | 120.1 | ok |
| gdal-raster | 152.16 | 1.270 [1.261, 1.287] | 2.086 [2.074, 2.119] | 152.1 | 172.1 | ok |
| terrio | 85.76 | 0.716 [0.695, 0.750] | 1.179 [1.141, 1.216] | 85.7 | 123.0 | ok |
| geohalo | 215.70 | 1.796 [1.668, 1.847] | 2.959 [2.754, 3.026] | 215.6 | 435.9 | ok |
| extractrs | 128.98 | 1.080 [1.045, 1.115] | 1.768 [1.714, 1.840] | 128.8 | 382.9 | ok |
| geohalo-ram (P) | 80.73 | 0.673 [0.656, 0.689] | 1.106 [1.080, 1.133] | 80.7 | 421.3 | ok |
| extractrs-ram (P) | 78.59 | 0.659 [0.641, 0.730] | 1.084 [1.054, 1.201] | 78.6 | 374.8 | ok |
| geohalo-npz (P) | 85.67 | 0.710 [0.694, 0.716] | 1.165 [1.139, 1.188] | 85.5 | 401.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 418.13 | 8.50 | skarve | 9 | 9 | 190.17 |
| skarve-skv | 418.13 | 8.50 | terrio | 33 | none | -245.63 |
| geohalo-ram | 208.10 | 0.00 | skarve | 6 | 6 | 302.45 |
| geohalo-ram | 208.10 | 0.00 | terrio | 42 | none | -133.36 |
| geohalo-ram | 208.10 | 0.00 | geohalo | 2 | 2 | 1,514.33 |
| extractrs-ram | 68.61 | 0.00 | skarve | 2 | 2 | 435.62 |
| extractrs-ram | 68.61 | 0.00 | terrio | 10 | 10 | -0.18 |
| extractrs-ram | 68.61 | 0.00 | extractrs | 2 | 2 | 559.50 |
| geohalo-npz | 247.33 | 10.29 | skarve | 8 | 8 | 205.30 |
| geohalo-npz | 247.33 | 10.29 | terrio | 2808 | none | -230.50 |
| geohalo-npz | 247.33 | 10.29 | geohalo | 2 | 2 | 1,417.18 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 87.03 | — | 1.673 [1.643, 1.752] | 215.7 | 80.0 | ok |
| skarve-skv (P) | 50.70 | 0.598 [0.571, 0.609] | — | 182.7 | 35.2 | ok |
| exact-feature | 377.58 | 4.335 [4.257, 4.533] | 7.461 [7.319, 7.483] | 379.9 | 141.8 | ok |
| exact-raster | 281.61 | 3.247 [3.196, 3.357] | 5.569 [5.407, 5.596] | 325.8 | 162.5 | ok |
| gdal-feature | 230.89 | 2.665 [2.597, 2.757] | 4.556 [4.455, 4.593] | 233.9 | 135.8 | ok |
| gdal-raster | 231.65 | 2.670 [2.603, 2.738] | 4.552 [4.491, 4.582] | 344.2 | 180.7 | ok |
| terrio | 57.11 | 0.654 [0.632, 0.690] | 1.130 [1.012, 1.180] | 147.5 | 155.3 | ok |
| geohalo | 458.38 | 5.349 [5.230, 5.499] | 9.063 [8.914, 9.153] | 545.3 | 470.5 | ok |
| extractrs | 198.02 | 2.296 [2.235, 2.370] | 3.899 [3.813, 3.969] | 293.3 | 389.4 | ok |
| geohalo-ram (P) | 56.99 | 0.656 [0.641, 0.681] | 1.119 [1.097, 1.169] | 152.8 | 467.7 | ok |
| extractrs-ram (P) | 65.67 | 0.766 [0.742, 0.795] | 1.295 [1.255, 1.368] | 158.8 | 388.9 | ok |
| geohalo-npz (P) | 72.94 | 0.856 [0.835, 0.883] | 1.436 [1.394, 1.518] | 169.7 | 424.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 230.98 | 8.50 | skarve | 7 | 7 | 226.95 |
| skarve-skv | 230.98 | 8.50 | terrio | 37 | none | -162.59 |
| geohalo-ram | 484.86 | 0.00 | skarve | 17 | none | -107.65 |
| geohalo-ram | 484.86 | 0.00 | terrio | 4179 | none | -497.19 |
| geohalo-ram | 484.86 | 0.00 | geohalo | 2 | 2 | 4,777.90 |
| extractrs-ram | 153.82 | 0.00 | skarve | 8 | 8 | 104.76 |
| extractrs-ram | 153.82 | 0.00 | terrio | no finite | none | -284.78 |
| extractrs-ram | 153.82 | 0.00 | extractrs | 2 | 2 | 1,566.00 |
| geohalo-npz | 511.69 | 14.50 | skarve | 37 | none | -354.16 |
| geohalo-npz | 511.69 | 14.50 | terrio | no finite | none | -743.70 |
| geohalo-npz | 511.69 | 14.50 | geohalo | 2 | 2 | 4,531.38 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 177.92 | — | 1.361 [1.314, 1.371] | 177.9 | 61.6 | ok |
| skarve-skv (P) | 130.81 | 0.735 [0.729, 0.761] | — | 130.8 | 59.4 | ok |
| exact-feature | 369.09 | 2.077 [2.058, 2.090] | 2.821 [2.740, 2.838] | 369.0 | 122.6 | ok |
| exact-raster | 298.51 | 1.680 [1.664, 1.689] | 2.280 [2.272, 2.296] | 298.4 | 138.6 | ok |
| gdal-feature | 222.81 | 1.252 [1.242, 1.261] | 1.699 [1.650, 1.714] | 222.8 | 120.1 | ok |
| gdal-raster | 257.94 | 1.453 [1.442, 1.463] | 1.971 [1.921, 1.984] | 257.9 | 172.9 | ok |
| terrio | 103.87 | 0.584 [0.575, 0.604] | 0.794 [0.780, 0.812] | 103.8 | 143.0 | ok |
| geohalo | 469.24 | 2.614 [2.558, 2.656] | 3.563 [3.429, 3.614] | 469.1 | 460.4 | ok |
| extractrs | 222.76 | 1.249 [1.239, 1.256] | 1.705 [1.616, 1.709] | 222.7 | 381.2 | ok |
| geohalo-ram (P) | 56.40 | 0.316 [0.315, 0.318] | 0.431 [0.429, 0.434] | 56.3 | 434.7 | ok |
| extractrs-ram (P) | 90.93 | 0.510 [0.502, 0.513] | 0.695 [0.658, 0.697] | 90.9 | 380.9 | ok |
| geohalo-npz (P) | 90.53 | 0.508 [0.505, 0.513] | 0.692 [0.688, 0.704] | 90.5 | 407.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 418.13 | 8.50 | skarve | 9 | 10 | 181.35 |
| skarve-skv | 418.13 | 8.50 | terrio | no finite | none | -769.08 |
| geohalo-ram | 500.13 | 0.00 | skarve | 5 | 5 | 1,079.97 |
| geohalo-ram | 500.13 | 0.00 | terrio | 11 | 11 | 129.54 |
| geohalo-ram | 500.13 | 0.00 | geohalo | 2 | 2 | 4,818.14 |
| extractrs-ram | 154.17 | 0.00 | skarve | 2 | 2 | 988.54 |
| extractrs-ram | 154.17 | 0.00 | terrio | 12 | 10 | 38.12 |
| extractrs-ram | 154.17 | 0.00 | extractrs | 2 | 2 | 1,557.74 |
| geohalo-npz | 524.71 | 14.50 | skarve | 7 | 7 | 604.10 |
| geohalo-npz | 524.71 | 14.50 | terrio | 40 | none | -346.33 |
| geohalo-npz | 524.71 | 14.50 | geohalo | 2 | 2 | 4,342.27 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.33 | — | 4.726 [4.647, 5.036] | 13.8 | 30.1 | ok |
| skarve-skv (P) | 2.82 | 0.212 [0.199, 0.215] | — | 3.2 | 24.2 | ok |
| exact-feature | 14.37 | 1.084 [1.063, 1.089] | 5.139 [5.054, 5.187] | 14.4 | 97.7 | ok |
| exact-raster | 23.17 | 1.703 [1.685, 1.821] | 8.220 [7.891, 8.848] | 67.9 | 142.2 | ok |
| gdal-feature | 14.46 | 1.088 [1.056, 1.101] | 5.153 [5.039, 5.621] | 14.5 | 97.2 | ok |
| gdal-raster | 53.89 | 4.054 [3.991, 4.082] | 18.977 [18.847, 21.008] | 160.6 | 178.4 | ok |
| terrio | 11.79 | 0.887 [0.875, 0.896] | 4.175 [4.165, 4.266] | 14.4 | 80.2 | ok |
| geohalo | 21.00 | 1.575 [1.534, 1.615] | 7.542 [7.378, 7.660] | 21.0 | 301.8 | ok |
| extractrs | 14.91 | 1.119 [1.093, 1.131] | 5.291 [5.200, 5.380] | 14.9 | 275.0 | ok |
| geohalo-ram (P) | 11.19 | 0.841 [0.827, 0.853] | 3.978 [3.898, 4.081] | 11.2 | 302.5 | ok |
| extractrs-ram (P) | 11.24 | 0.848 [0.830, 0.851] | 3.995 [3.942, 4.147] | 11.2 | 275.2 | ok |
| geohalo-npz (P) | 12.91 | 0.969 [0.955, 0.982] | 4.597 [4.521, 4.695] | 12.9 | 293.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 230.98 | 8.50 | skarve | 22 | none | -91.16 |
| skarve-skv | 230.98 | 8.50 | terrio | 26 | none | -109.00 |
| geohalo-ram | 28.96 | 0.00 | skarve | 14 | none | -1.26 |
| geohalo-ram | 28.96 | 0.00 | terrio | 48 | none | -19.09 |
| geohalo-ram | 28.96 | 0.00 | geohalo | 3 | 4 | 96.41 |
| extractrs-ram | 19.90 | 0.00 | skarve | 10 | 10 | 7.41 |
| extractrs-ram | 19.90 | 0.00 | terrio | 36 | none | -10.42 |
| extractrs-ram | 19.90 | 0.00 | extractrs | 6 | 6 | 27.18 |
| geohalo-npz | 31.52 | 0.04 | skarve | 77 | none | -26.49 |
| geohalo-npz | 31.52 | 0.04 | terrio | no finite | none | -44.33 |
| geohalo-npz | 31.52 | 0.04 | geohalo | 4 | 5 | 71.18 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.29 | — | 5.062 [4.762, 5.538] | 13.2 | 36.5 | ok |
| skarve-skv (P) | 2.72 | 0.198 [0.181, 0.210] | — | 2.7 | 24.6 | ok |
| exact-feature | 14.43 | 1.087 [1.058, 1.092] | 5.389 [5.205, 5.775] | 14.4 | 97.5 | ok |
| exact-raster | 61.31 | 3.927 [3.390, 4.729] | 22.333 [16.834, 24.488] | 61.3 | 134.1 | ok |
| gdal-feature | 14.52 | 1.086 [1.052, 1.111] | 5.368 [5.261, 5.827] | 14.5 | 97.4 | ok |
| gdal-raster | 95.67 | 7.015 [6.895, 7.268] | 35.725 [33.730, 37.713] | 95.6 | 170.0 | ok |
| terrio | 11.15 | 0.843 [0.812, 0.869] | 4.302 [4.020, 4.637] | 11.1 | 80.1 | ok |
| geohalo | 21.05 | 1.585 [1.499, 1.617] | 7.767 [7.579, 8.304] | 21.0 | 302.5 | ok |
| extractrs | 14.90 | 1.115 [1.080, 1.144] | 5.540 [5.346, 5.987] | 14.8 | 275.3 | ok |
| geohalo-ram (P) | 11.22 | 0.845 [0.816, 0.869] | 4.184 [4.087, 4.524] | 11.2 | 302.6 | ok |
| extractrs-ram (P) | 11.18 | 0.842 [0.818, 0.855] | 4.119 [4.057, 4.530] | 11.1 | 275.1 | ok |
| geohalo-npz (P) | 13.00 | 0.976 [0.943, 0.993] | 4.771 [4.704, 5.224] | 13.0 | 292.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 418.13 | 8.50 | skarve | 40 | none | -274.68 |
| skarve-skv | 418.13 | 8.50 | terrio | 50 | none | -301.23 |
| geohalo-ram | 28.12 | 0.00 | skarve | 14 | 13 | 1.22 |
| geohalo-ram | 28.12 | 0.00 | terrio | no finite | none | -25.33 |
| geohalo-ram | 28.12 | 0.00 | geohalo | 3 | 4 | 96.33 |
| extractrs-ram | 19.59 | 0.00 | skarve | 10 | 9 | 10.39 |
| extractrs-ram | 19.59 | 0.00 | terrio | no finite | none | -16.16 |
| extractrs-ram | 19.59 | 0.00 | extractrs | 6 | 6 | 28.45 |
| geohalo-npz | 30.82 | 0.04 | skarve | 108 | none | -24.05 |
| geohalo-npz | 30.82 | 0.04 | terrio | no finite | none | -50.60 |
| geohalo-npz | 30.82 | 0.04 | geohalo | 4 | 5 | 71.07 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.22 | — | 6.902 [6.805, 6.954] | 55.7 | 41.0 | ok |
| skarve-skv (P) | 7.98 | 0.145 [0.144, 0.147] | — | 8.5 | 24.6 | ok |
| exact-feature | 30.06 | 0.544 [0.529, 0.552] | 3.777 [3.643, 3.793] | 58.5 | 126.8 | ok |
| exact-raster | 30.86 | 0.556 [0.549, 0.620] | 3.857 [3.808, 4.240] | 76.2 | 151.6 | ok |
| gdal-feature | 28.63 | 0.520 [0.507, 0.534] | 3.586 [3.521, 3.647] | 57.0 | 132.9 | ok |
| gdal-raster | 65.59 | 1.195 [1.162, 1.212] | 8.203 [8.045, 8.429] | 177.7 | 180.0 | ok |
| terrio | 29.89 | 0.543 [0.536, 0.603] | 3.752 [3.686, 4.124] | 42.1 | 111.4 | ok |
| geohalo | 75.13 | 1.366 [1.351, 1.381] | 9.421 [9.342, 9.478] | 102.0 | 374.9 | ok |
| extractrs | 49.75 | 0.898 [0.881, 0.921] | 6.233 [5.994, 6.347] | 78.3 | 318.6 | ok |
| geohalo-ram (P) | 19.77 | 0.359 [0.349, 0.371] | 2.475 [2.416, 2.534] | 47.0 | 367.7 | ok |
| extractrs-ram (P) | 24.80 | 0.448 [0.441, 0.465] | 3.111 [3.028, 3.222] | 53.2 | 311.2 | ok |
| geohalo-npz (P) | 29.35 | 0.535 [0.526, 0.552] | 3.674 [3.639, 3.789] | 56.5 | 326.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 230.98 | 8.50 | skarve | 5 | 5 | 379.06 |
| skarve-skv | 230.98 | 8.50 | gdal-feature | 12 | 11 | 45.13 |
| geohalo-ram | 88.88 | 0.00 | skarve | 3 | 3 | 367.76 |
| geohalo-ram | 88.88 | 0.00 | gdal-feature | 11 | 10 | 33.83 |
| geohalo-ram | 88.88 | 0.00 | geohalo | 2 | 2 | 630.92 |
| extractrs-ram | 42.08 | 0.00 | skarve | 2 | 3 | 325.66 |
| extractrs-ram | 42.08 | 0.00 | gdal-feature | 11 | none | -8.27 |
| extractrs-ram | 42.08 | 0.00 | extractrs | 2 | 4 | 250.16 |
| geohalo-npz | 98.66 | 3.89 | skarve | 4 | 4 | 231.15 |
| geohalo-npz | 98.66 | 3.89 | gdal-feature | no finite | none | -102.78 |
| geohalo-npz | 98.66 | 3.89 | geohalo | 3 | 3 | 494.31 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.37 | — | 6.726 [6.621, 6.790] | 53.3 | 41.3 | ok |
| skarve-skv (P) | 7.92 | 0.149 [0.147, 0.151] | — | 7.9 | 25.0 | ok |
| exact-feature | 51.18 | 0.960 [0.954, 0.969] | 6.451 [6.344, 6.650] | 51.2 | 111.9 | ok |
| exact-raster | 67.79 | 1.269 [1.258, 1.280] | 8.529 [8.460, 8.713] | 67.7 | 136.7 | ok |
| gdal-feature | 51.13 | 0.958 [0.952, 0.975] | 6.480 [6.343, 6.601] | 51.1 | 114.7 | ok |
| gdal-raster | 102.35 | 1.922 [1.916, 1.949] | 12.904 [12.656, 13.130] | 102.0 | 171.9 | ok |
| terrio | 41.74 | 0.783 [0.749, 0.804] | 5.225 [4.971, 5.397] | 41.7 | 97.9 | ok |
| geohalo | 89.82 | 1.685 [1.673, 1.719] | 11.341 [11.141, 11.509] | 89.7 | 345.7 | ok |
| extractrs | 48.29 | 0.907 [0.891, 0.945] | 6.097 [5.919, 6.252] | 48.2 | 295.4 | ok |
| geohalo-ram (P) | 34.73 | 0.652 [0.647, 0.682] | 4.412 [4.337, 4.498] | 34.7 | 334.6 | ok |
| extractrs-ram (P) | 35.79 | 0.671 [0.667, 0.674] | 4.532 [4.444, 4.563] | 35.8 | 294.2 | ok |
| geohalo-npz (P) | 50.16 | 0.942 [0.934, 0.968] | 6.379 [6.254, 6.437] | 50.1 | 316.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 418.13 | 8.50 | skarve | 10 | 10 | 169.28 |
| skarve-skv | 418.13 | 8.50 | terrio | 13 | 13 | 21.87 |
| geohalo-ram | 91.62 | 0.00 | skarve | 5 | 6 | 142.71 |
| geohalo-ram | 91.62 | 0.00 | terrio | 14 | none | -4.70 |
| geohalo-ram | 91.62 | 0.00 | geohalo | 2 | 2 | 621.66 |
| extractrs-ram | 43.00 | 0.00 | skarve | 3 | 3 | 182.69 |
| extractrs-ram | 43.00 | 0.00 | terrio | 8 | 7 | 35.29 |
| extractrs-ram | 43.00 | 0.00 | extractrs | 4 | 3 | 123.10 |
| geohalo-npz | 111.67 | 3.89 | skarve | 35 | none | -76.75 |
| geohalo-npz | 111.67 | 3.89 | terrio | no finite | none | -224.16 |
| geohalo-npz | 111.67 | 3.89 | geohalo | 3 | 3 | 402.20 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.97 | — | 1.057 [1.039, 1.076] | 184.9 | 57.5 | ok |
| skarve-skv (P) | 52.22 | 0.946 [0.929, 0.962] | — | 184.7 | 36.7 | ok |
| exact-feature | 337.75 | 6.108 [6.098, 6.166] | 6.470 [6.410, 6.544] | 345.1 | 141.4 | ok |
| exact-raster | 229.78 | 4.162 [4.121, 4.243] | 4.398 [4.339, 4.514] | 259.7 | 147.4 | ok |
| gdal-feature | 96.89 | 1.761 [1.737, 1.791] | 1.859 [1.823, 1.904] | 109.0 | 128.6 | ok |
| gdal-raster | 82.53 | 1.509 [1.475, 1.534] | 1.584 [1.574, 1.594] | 173.5 | 167.2 | ok |
| terrio | 65.10 | 1.185 [1.143, 1.219] | 1.254 [1.202, 1.288] | 204.3 | 174.9 | ok |
| geohalo | 517.28 | 9.391 [9.250, 9.545] | 9.920 [9.887, 9.988] | 551.3 | 639.6 | ok |
| extractrs | 83.58 | 1.516 [1.503, 1.540] | 1.601 [1.588, 1.618] | 135.7 | 416.6 | ok |
| geohalo-ram (P) | 32.73 | 0.599 [0.585, 0.620] | 0.630 [0.623, 0.645] | 66.1 | 598.3 | ok |
| extractrs-ram (P) | 53.81 | 0.977 [0.952, 0.998] | 1.033 [1.017, 1.040] | 106.2 | 415.5 | ok |
| geohalo-npz (P) | 96.07 | 1.704 [1.365, 1.785] | 1.815 [1.433, 1.886] | 145.2 | 456.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 79.48 | 2.21 | skarve | 29 | none | -40.80 |
| skarve-skv | 79.48 | 2.21 | terrio | 7 | 7 | 88.66 |
| geohalo-ram | 652.20 | 0.00 | skarve | 30 | none | -365.38 |
| geohalo-ram | 652.20 | 0.00 | terrio | 21 | none | -235.92 |
| geohalo-ram | 652.20 | 0.00 | geohalo | 2 | 2 | 5,653.79 |
| extractrs-ram | 56.75 | 0.00 | skarve | 49 | none | -37.36 |
| extractrs-ram | 56.75 | 0.00 | terrio | 6 | 5 | 92.10 |
| extractrs-ram | 56.75 | 0.00 | extractrs | 2 | 2 | 339.16 |
| geohalo-npz | 691.20 | 36.52 | skarve | no finite | none | -1,125.54 |
| geohalo-npz | 691.20 | 36.52 | terrio | no finite | none | -996.08 |
| geohalo-npz | 691.20 | 36.52 | geohalo | 2 | 2 | 4,893.62 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 146.31 | — | 1.119 [1.101, 1.139] | 146.3 | 66.9 | ok |
| skarve-skv (P) | 130.11 | 0.894 [0.878, 0.908] | — | 129.9 | 73.2 | ok |
| exact-feature | 303.93 | 2.073 [2.042, 2.098] | 2.310 [2.275, 2.363] | 303.9 | 122.8 | ok |
| exact-raster | 245.23 | 1.678 [1.666, 1.702] | 1.878 [1.847, 1.911] | 245.1 | 147.2 | ok |
| gdal-feature | 60.71 | 0.416 [0.413, 0.421] | 0.470 [0.462, 0.472] | 60.7 | 119.1 | ok |
| gdal-raster | 124.02 | 0.846 [0.814, 0.858] | 0.940 [0.841, 0.970] | 124.0 | 187.0 | ok |
| terrio | 137.29 | 0.941 [0.930, 0.958] | 1.060 [1.040, 1.067] | 137.2 | 143.0 | ok |
| geohalo | 545.48 | 3.747 [3.699, 3.796] | 4.193 [4.131, 4.227] | 545.4 | 640.6 | ok |
| extractrs | 128.29 | 0.879 [0.874, 0.884] | 0.988 [0.938, 1.007] | 128.2 | 404.5 | ok |
| geohalo-ram (P) | 50.27 | 0.343 [0.341, 0.349] | 0.386 [0.380, 0.389] | 50.2 | 598.5 | ok |
| extractrs-ram (P) | 89.83 | 0.612 [0.609, 0.619] | 0.692 [0.673, 0.697] | 89.8 | 404.1 | ok |
| geohalo-npz (P) | 131.20 | 0.889 [0.730, 0.912] | 0.985 [0.812, 1.021] | 131.1 | 447.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 141.01 | 2.21 | skarve | 9 | 11 | 47.37 |
| skarve-skv | 141.01 | 2.21 | gdal-feature | no finite | none | -1,049.96 |
| geohalo-ram | 672.98 | 0.00 | skarve | 8 | 8 | 572.08 |
| geohalo-ram | 672.98 | 0.00 | gdal-feature | 65 | none | -525.24 |
| geohalo-ram | 672.98 | 0.00 | geohalo | 2 | 2 | 5,813.93 |
| extractrs-ram | 57.31 | 0.00 | skarve | 2 | 1 | 685.27 |
| extractrs-ram | 57.31 | 0.00 | gdal-feature | no finite | none | -412.06 |
| extractrs-ram | 57.31 | 0.00 | extractrs | 2 | 2 | 453.25 |
| geohalo-npz | 710.19 | 36.52 | skarve | 47 | none | -427.03 |
| geohalo-npz | 710.19 | 36.52 | gdal-feature | no finite | none | -1,524.35 |
| geohalo-npz | 710.19 | 36.52 | geohalo | 2 | 2 | 4,814.82 |

## Fixed zones and grids on other hosts · [gha-52389605944-162050560966](https://github.com/FlorentCf/skarve/actions/runs/52389605944/job/162050560966)

Engine 3071aa403975049a5a64cbc714c989d969875615 • AMD EPYC 9V45 96-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 18.26 | — | 0.874 [0.845, 0.902] | 37.9 | 39.4 | ok |
| skarve-skv (P) | 21.21 | 1.144 [1.108, 1.183] | — | 44.6 | 41.9 | ok |
| exact-feature | 36.76 | 2.006 [1.973, 2.047] | 1.739 [1.694, 1.857] | 36.7 | 95.5 | ok |
| exact-raster | 34.27 | 1.875 [1.815, 1.910] | 1.631 [1.586, 1.805] | 34.3 | 98.3 | ok |
| gdal-feature | 23.70 | 1.296 [1.273, 1.324] | 1.127 [1.084, 1.182] | 23.7 | 93.5 | ok |
| gdal-raster | 23.59 | 1.282 [1.259, 1.310] | 1.118 [1.093, 1.177] | 23.6 | 96.5 | ok |
| terrio | 28.56 | 1.561 [1.499, 1.592] | 1.349 [1.276, 1.475] | 100.5 | 90.1 | ok |
| geohalo | 48.46 | 2.630 [2.613, 2.686] | 2.275 [2.222, 2.374] | 48.5 | 311.6 | ok |
| extractrs | 20.89 | 1.143 [1.087, 1.172] | 0.987 [0.958, 1.027] | 20.9 | 303.7 | ok |
| geohalo-ram (P) | 1.54 | 0.082 [0.079, 0.093] | 0.074 [0.069, 0.081] | 1.5 | 309.7 | ok |
| extractrs-ram (P) | 1.81 | 0.096 [0.094, 0.104] | 0.085 [0.080, 0.092] | 1.8 | 277.5 | ok |
| geohalo-npz (P) | 4.03 | 0.219 [0.205, 0.228] | 0.194 [0.178, 0.209] | 4.0 | 291.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.21 | 0.12 | skarve | no finite | none | -37.41 |
| skarve-skv | 5.21 | 0.12 | extractrs | no finite | none | -6.48 |
| geohalo-ram | 73.25 | 0.00 | skarve | 5 | 5 | 146.37 |
| geohalo-ram | 73.25 | 0.00 | extractrs | 4 | 4 | 177.30 |
| geohalo-ram | 73.25 | 0.00 | geohalo | 2 | 2 | 538.35 |
| extractrs-ram | 31.02 | 0.00 | skarve | 2 | 2 | 185.15 |
| extractrs-ram | 31.02 | 0.00 | extractrs | 2 | 2 | 216.08 |
| geohalo-npz | 73.91 | 0.47 | skarve | 6 | 5 | 113.64 |
| geohalo-npz | 73.91 | 0.47 | extractrs | 5 | 5 | 144.58 |
| geohalo-npz | 73.91 | 0.47 | geohalo | 2 | 2 | 505.63 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.61 | — | 0.950 [0.933, 0.972] | 33.6 | 43.6 | ok |
| skarve-skv (P) | 35.16 | 1.052 [1.029, 1.072] | — | 35.1 | 42.3 | ok |
| exact-feature | 36.12 | 1.085 [1.054, 1.105] | 1.032 [1.005, 1.049] | 36.0 | 95.4 | ok |
| exact-raster | 33.46 | 1.004 [0.983, 1.037] | 0.961 [0.928, 0.979] | 33.4 | 98.2 | ok |
| gdal-feature | 23.33 | 0.694 [0.677, 0.713] | 0.666 [0.647, 0.677] | 23.2 | 93.6 | ok |
| gdal-raster | 23.34 | 0.688 [0.677, 0.730] | 0.661 [0.644, 0.689] | 23.3 | 96.5 | ok |
| terrio | 67.74 | 2.021 [1.981, 2.077] | 1.931 [1.888, 1.978] | 67.7 | 85.8 | ok |
| geohalo | 48.03 | 1.446 [1.401, 1.463] | 1.359 [1.341, 1.408] | 48.0 | 311.1 | ok |
| extractrs | 20.71 | 0.609 [0.590, 0.628] | 0.574 [0.563, 0.608] | 20.7 | 303.9 | ok |
| geohalo-ram (P) | 1.66 | 0.048 [0.046, 0.051] | 0.047 [0.044, 0.049] | 1.7 | 310.6 | ok |
| extractrs-ram (P) | 1.81 | 0.054 [0.050, 0.057] | 0.053 [0.048, 0.054] | 1.8 | 277.4 | ok |
| geohalo-npz (P) | 3.96 | 0.118 [0.114, 0.128] | 0.113 [0.109, 0.120] | 3.9 | 290.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.11 | 0.12 | skarve | no finite | none | -25.16 |
| skarve-skv | 5.11 | 0.12 | extractrs | no finite | none | -197.16 |
| geohalo-ram | 71.00 | 0.00 | skarve | 3 | 3 | 345.00 |
| geohalo-ram | 71.00 | 0.00 | extractrs | 4 | 4 | 173.00 |
| geohalo-ram | 71.00 | 0.00 | geohalo | 2 | 2 | 531.92 |
| extractrs-ram | 31.49 | 0.00 | skarve | 1 | 1 | 381.94 |
| extractrs-ram | 31.49 | 0.00 | extractrs | 2 | 2 | 209.94 |
| geohalo-npz | 75.19 | 0.47 | skarve | 3 | 3 | 308.95 |
| geohalo-npz | 75.19 | 0.47 | extractrs | 5 | 5 | 136.95 |
| geohalo-npz | 75.19 | 0.47 | geohalo | 2 | 2 | 495.87 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 47.95 | — | 3.106 [3.060, 3.147] | 48.3 | 42.8 | ok |
| skarve-skv (P) | 15.46 | 0.322 [0.318, 0.327] | — | 16.3 | 27.6 | ok |
| exact-feature | 40.25 | 0.842 [0.828, 0.854] | 2.618 [2.572, 2.680] | 40.3 | 110.1 | ok |
| exact-raster | 25.76 | 0.537 [0.530, 0.552] | 1.663 [1.626, 1.716] | 53.3 | 143.7 | ok |
| gdal-feature | 39.87 | 0.836 [0.820, 0.847] | 2.581 [2.558, 2.640] | 39.9 | 117.6 | ok |
| gdal-raster | 44.60 | 0.919 [0.904, 0.965] | 2.866 [2.841, 2.973] | 108.9 | 178.9 | ok |
| terrio | 30.99 | 0.646 [0.630, 0.682] | 2.003 [1.947, 2.087] | 49.2 | 115.2 | ok |
| geohalo | 32.35 | 0.681 [0.658, 0.719] | 2.092 [2.020, 2.232] | 49.6 | 349.3 | ok |
| extractrs | 27.41 | 0.573 [0.553, 0.582] | 1.779 [1.710, 1.808] | 45.3 | 313.1 | ok |
| geohalo-ram (P) | 12.44 | 0.260 [0.251, 0.272] | 0.797 [0.781, 0.851] | 29.6 | 347.5 | ok |
| extractrs-ram (P) | 15.51 | 0.323 [0.306, 0.332] | 1.001 [0.965, 1.045] | 33.1 | 309.3 | ok |
| geohalo-npz (P) | 16.49 | 0.342 [0.339, 0.364] | 1.073 [1.047, 1.150] | 34.8 | 327.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 165.84 | 8.50 | skarve | 6 | 6 | 267.41 |
| skarve-skv | 165.84 | 8.50 | exact-raster | 17 | none | -31.47 |
| geohalo-ram | 37.23 | 0.00 | skarve | 2 | 2 | 433.58 |
| geohalo-ram | 37.23 | 0.00 | exact-raster | 3 | 3 | 134.70 |
| geohalo-ram | 37.23 | 0.00 | geohalo | 2 | 2 | 246.55 |
| extractrs-ram | 24.24 | 0.00 | skarve | 1 | 1 | 408.69 |
| extractrs-ram | 24.24 | 0.00 | exact-raster | 3 | 3 | 109.82 |
| extractrs-ram | 24.24 | 0.00 | extractrs | 3 | 2 | 129.62 |
| geohalo-npz | 38.85 | 0.58 | skarve | 2 | 2 | 376.89 |
| geohalo-npz | 38.85 | 0.58 | exact-raster | 5 | 5 | 78.01 |
| geohalo-npz | 38.85 | 0.58 | geohalo | 3 | 3 | 189.85 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.16 | — | 2.985 [2.931, 3.047] | 46.1 | 43.5 | ok |
| skarve-skv (P) | 15.50 | 0.335 [0.328, 0.341] | — | 15.5 | 28.2 | ok |
| exact-feature | 41.10 | 0.876 [0.859, 0.910] | 2.641 [2.558, 2.718] | 41.1 | 107.1 | ok |
| exact-raster | 40.66 | 0.879 [0.861, 1.024] | 2.626 [2.563, 3.119] | 40.6 | 137.3 | ok |
| gdal-feature | 35.01 | 0.756 [0.740, 0.770] | 2.258 [2.226, 2.290] | 35.0 | 110.3 | ok |
| gdal-raster | 70.54 | 1.523 [1.490, 1.547] | 4.539 [4.487, 4.598] | 70.5 | 171.3 | ok |
| terrio | 42.25 | 0.910 [0.892, 0.932] | 2.725 [2.655, 2.776] | 42.0 | 96.6 | ok |
| geohalo | 46.37 | 1.005 [0.978, 1.051] | 2.947 [2.915, 3.131] | 46.4 | 330.0 | ok |
| extractrs | 44.11 | 0.956 [0.930, 0.980] | 2.833 [2.796, 2.907] | 44.0 | 300.8 | ok |
| geohalo-ram (P) | 31.46 | 0.682 [0.662, 0.687] | 2.024 [1.981, 2.047] | 31.4 | 328.2 | ok |
| extractrs-ram (P) | 31.44 | 0.683 [0.678, 0.702] | 2.035 [2.000, 2.106] | 31.4 | 297.7 | ok |
| geohalo-npz (P) | 33.01 | 0.712 [0.705, 0.718] | 2.122 [2.085, 2.152] | 33.0 | 315.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 285.24 | 8.50 | skarve | 10 | 10 | 117.32 |
| skarve-skv | 285.24 | 8.50 | gdal-feature | 15 | none | -27.40 |
| geohalo-ram | 40.44 | 0.00 | skarve | 3 | 3 | 154.84 |
| geohalo-ram | 40.44 | 0.00 | gdal-feature | 12 | 10 | 10.13 |
| geohalo-ram | 40.44 | 0.00 | geohalo | 3 | 3 | 158.55 |
| extractrs-ram | 23.68 | 0.00 | skarve | 2 | 2 | 168.05 |
| extractrs-ram | 23.68 | 0.00 | gdal-feature | 7 | 6 | 23.33 |
| extractrs-ram | 23.68 | 0.00 | extractrs | 2 | 2 | 140.21 |
| geohalo-npz | 39.40 | 0.58 | skarve | 3 | 3 | 118.61 |
| geohalo-npz | 39.40 | 0.58 | gdal-feature | 20 | none | -26.11 |
| geohalo-npz | 39.40 | 0.58 | geohalo | 3 | 3 | 122.31 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 37.03 | — | 1.422 [1.242, 1.468] | 79.8 | 77.9 | ok |
| skarve-skv (P) | 25.75 | 0.703 [0.681, 0.805] | — | 49.9 | 34.2 | ok |
| exact-feature | 79.59 | 2.182 [2.104, 2.449] | 3.121 [2.930, 3.155] | 79.8 | 127.1 | ok |
| exact-raster | 56.63 | 1.532 [1.501, 1.729] | 2.204 [2.053, 2.288] | 84.1 | 144.6 | ok |
| gdal-feature | 72.47 | 1.948 [1.894, 2.248] | 2.801 [2.531, 2.880] | 72.7 | 135.8 | ok |
| gdal-raster | 68.36 | 1.856 [1.807, 2.075] | 2.620 [2.578, 2.729] | 133.4 | 180.1 | ok |
| terrio | 29.07 | 0.791 [0.708, 0.879] | 1.110 [1.004, 1.207] | 71.4 | 124.5 | ok |
| geohalo | 114.14 | 3.110 [2.773, 3.523] | 4.297 [3.911, 4.498] | 142.7 | 474.1 | ok |
| extractrs | 59.53 | 1.631 [1.569, 1.844] | 2.350 [2.054, 2.454] | 93.2 | 397.3 | ok |
| geohalo-ram (P) | 26.44 | 0.712 [0.690, 0.813] | 1.017 [0.939, 1.053] | 58.2 | 440.3 | ok |
| extractrs-ram (P) | 29.26 | 0.811 [0.754, 0.863] | 1.119 [1.004, 1.192] | 60.7 | 387.0 | ok |
| geohalo-npz (P) | 31.86 | 0.855 [0.824, 0.970] | 1.228 [1.098, 1.271] | 62.8 | 417.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 165.84 | 8.50 | skarve | 15 | none | -34.75 |
| skarve-skv | 165.84 | 8.50 | terrio | 50 | none | -124.53 |
| geohalo-ram | 125.71 | 0.00 | skarve | 12 | 13 | 2.84 |
| geohalo-ram | 125.71 | 0.00 | terrio | 48 | none | -86.93 |
| geohalo-ram | 125.71 | 0.00 | geohalo | 2 | 2 | 983.39 |
| extractrs-ram | 44.63 | 0.00 | skarve | 6 | 6 | 48.73 |
| extractrs-ram | 44.63 | 0.00 | terrio | no finite | none | -41.04 |
| extractrs-ram | 44.63 | 0.00 | extractrs | 2 | 2 | 359.07 |
| geohalo-npz | 135.63 | 10.29 | skarve | 27 | none | -74.37 |
| geohalo-npz | 135.63 | 10.29 | terrio | no finite | none | -164.14 |
| geohalo-npz | 135.63 | 10.29 | geohalo | 2 | 2 | 906.18 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 68.36 | — | 1.641 [1.613, 1.657] | 68.3 | 53.6 | ok |
| skarve-skv (P) | 42.03 | 0.609 [0.604, 0.620] | — | 42.0 | 31.5 | ok |
| exact-feature | 81.54 | 1.191 [1.171, 1.220] | 1.957 [1.891, 2.005] | 81.5 | 119.2 | ok |
| exact-raster | 71.79 | 1.045 [1.029, 1.068] | 1.708 [1.682, 1.868] | 71.5 | 137.3 | ok |
| gdal-feature | 72.83 | 1.067 [1.044, 1.071] | 1.748 [1.713, 1.767] | 72.7 | 119.9 | ok |
| gdal-raster | 93.03 | 1.360 [1.320, 1.374] | 2.222 [2.185, 2.259] | 93.0 | 172.3 | ok |
| terrio | 49.32 | 0.717 [0.713, 0.728] | 1.184 [1.158, 1.207] | 49.2 | 128.0 | ok |
| geohalo | 115.00 | 1.680 [1.645, 1.692] | 2.758 [2.706, 2.785] | 115.0 | 437.4 | ok |
| extractrs | 79.80 | 1.161 [1.147, 1.176] | 1.905 [1.896, 1.923] | 79.7 | 383.8 | ok |
| geohalo-ram (P) | 49.07 | 0.713 [0.707, 0.728] | 1.171 [1.141, 1.173] | 48.8 | 422.4 | ok |
| extractrs-ram (P) | 48.21 | 0.704 [0.689, 0.727] | 1.161 [1.126, 1.173] | 48.1 | 375.9 | ok |
| geohalo-npz (P) | 52.63 | 0.764 [0.742, 0.784] | 1.257 [1.214, 1.268] | 52.5 | 402.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 285.24 | 8.50 | skarve | 11 | 11 | 72.56 |
| skarve-skv | 285.24 | 8.50 | terrio | 40 | none | -188.56 |
| geohalo-ram | 127.39 | 0.00 | skarve | 7 | 7 | 138.98 |
| geohalo-ram | 127.39 | 0.00 | terrio | 513 | none | -122.14 |
| geohalo-ram | 127.39 | 0.00 | geohalo | 2 | 2 | 739.37 |
| extractrs-ram | 43.16 | 0.00 | skarve | 3 | 3 | 219.80 |
| extractrs-ram | 43.16 | 0.00 | terrio | 39 | none | -41.32 |
| extractrs-ram | 43.16 | 0.00 | extractrs | 2 | 2 | 356.99 |
| geohalo-npz | 132.64 | 10.29 | skarve | 9 | 9 | 88.43 |
| geohalo-npz | 132.64 | 10.29 | terrio | no finite | none | -172.69 |
| geohalo-npz | 132.64 | 10.29 | geohalo | 3 | 2 | 688.82 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 52.17 | — | 1.799 [1.641, 1.824] | 125.9 | 82.1 | ok |
| skarve-skv (P) | 29.34 | 0.556 [0.548, 0.609] | — | 101.9 | 35.6 | ok |
| exact-feature | 200.15 | 3.876 [3.765, 3.922] | 6.818 [6.313, 6.963] | 201.2 | 130.8 | ok |
| exact-raster | 166.10 | 3.205 [3.124, 3.246] | 5.677 [5.297, 5.772] | 195.1 | 163.0 | ok |
| gdal-feature | 137.02 | 2.618 [2.544, 2.691] | 4.553 [4.322, 4.723] | 138.8 | 144.0 | ok |
| gdal-raster | 140.18 | 2.703 [2.629, 2.778] | 4.824 [4.608, 4.873] | 210.6 | 180.8 | ok |
| terrio | 35.03 | 0.658 [0.615, 0.722] | 1.172 [1.096, 1.266] | 91.1 | 149.4 | ok |
| geohalo | 267.00 | 5.169 [5.041, 5.368] | 9.070 [8.854, 9.277] | 319.0 | 475.2 | ok |
| extractrs | 125.58 | 2.416 [2.337, 2.458] | 4.230 [3.964, 4.350] | 183.4 | 390.7 | ok |
| geohalo-ram (P) | 37.59 | 0.730 [0.700, 0.764] | 1.264 [1.199, 1.305] | 94.4 | 467.3 | ok |
| extractrs-ram (P) | 41.76 | 0.812 [0.779, 0.844] | 1.426 [1.326, 1.522] | 100.4 | 390.1 | ok |
| geohalo-npz (P) | 45.10 | 0.876 [0.852, 0.991] | 1.551 [1.444, 1.676] | 104.6 | 426.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 165.84 | 8.50 | skarve | 8 | 8 | 131.15 |
| skarve-skv | 165.84 | 8.50 | terrio | 30 | none | -104.31 |
| geohalo-ram | 274.35 | 0.00 | skarve | 19 | none | -77.35 |
| geohalo-ram | 274.35 | 0.00 | terrio | no finite | none | -312.81 |
| geohalo-ram | 274.35 | 0.00 | geohalo | 2 | 2 | 2,766.54 |
| extractrs-ram | 93.45 | 0.00 | skarve | 9 | 10 | 43.33 |
| extractrs-ram | 93.45 | 0.00 | terrio | no finite | none | -192.13 |
| extractrs-ram | 93.45 | 0.00 | extractrs | 2 | 1 | 1,003.83 |
| geohalo-npz | 295.44 | 14.50 | skarve | 42 | none | -212.38 |
| geohalo-npz | 295.44 | 14.50 | terrio | no finite | none | -447.84 |
| geohalo-npz | 295.44 | 14.50 | geohalo | 2 | 2 | 2,631.51 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 103.95 | — | 1.343 [1.294, 1.376] | 103.9 | 60.5 | ok |
| skarve-skv (P) | 77.85 | 0.745 [0.727, 0.773] | — | 77.8 | 60.0 | ok |
| exact-feature | 198.29 | 1.900 [1.875, 1.929] | 2.539 [2.487, 2.630] | 198.2 | 122.5 | ok |
| exact-raster | 190.75 | 1.816 [1.710, 1.855] | 2.400 [2.260, 2.535] | 190.7 | 139.3 | ok |
| gdal-feature | 131.89 | 1.268 [1.242, 1.306] | 1.705 [1.646, 1.744] | 131.8 | 119.8 | ok |
| gdal-raster | 160.82 | 1.528 [1.517, 1.569] | 2.057 [2.005, 2.111] | 160.8 | 173.4 | ok |
| terrio | 63.64 | 0.616 [0.593, 0.649] | 0.823 [0.800, 0.840] | 63.6 | 143.4 | ok |
| geohalo | 283.80 | 2.708 [2.625, 2.769] | 3.587 [3.463, 3.745] | 283.8 | 453.8 | ok |
| extractrs | 144.90 | 1.395 [1.388, 1.423] | 1.863 [1.804, 1.965] | 144.9 | 382.7 | ok |
| geohalo-ram (P) | 50.20 | 0.483 [0.473, 0.488] | 0.646 [0.625, 0.652] | 50.1 | 435.7 | ok |
| extractrs-ram (P) | 61.94 | 0.594 [0.586, 0.605] | 0.800 [0.773, 0.819] | 61.9 | 382.3 | ok |
| geohalo-npz (P) | 62.83 | 0.602 [0.591, 0.653] | 0.815 [0.781, 0.863] | 62.8 | 412.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 285.24 | 8.50 | skarve | 11 | 11 | 59.38 |
| skarve-skv | 285.24 | 8.50 | terrio | no finite | none | -471.62 |
| geohalo-ram | 279.42 | 0.00 | skarve | 6 | 6 | 429.44 |
| geohalo-ram | 279.42 | 0.00 | terrio | 21 | none | -101.56 |
| geohalo-ram | 279.42 | 0.00 | geohalo | 2 | 2 | 2,752.75 |
| extractrs-ram | 94.24 | 0.00 | skarve | 3 | 3 | 461.53 |
| extractrs-ram | 94.24 | 0.00 | terrio | 56 | none | -69.47 |
| extractrs-ram | 94.24 | 0.00 | extractrs | 2 | 2 | 1,000.03 |
| geohalo-npz | 298.27 | 14.50 | skarve | 8 | 8 | 230.92 |
| geohalo-npz | 298.27 | 14.50 | terrio | 369 | none | -300.08 |
| geohalo-npz | 298.27 | 14.50 | geohalo | 2 | 2 | 2,554.22 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.31 | — | 3.718 [3.562, 3.829] | 8.6 | 30.2 | ok |
| skarve-skv (P) | 2.23 | 0.269 [0.261, 0.281] | — | 2.5 | 24.6 | ok |
| exact-feature | 10.22 | 1.221 [1.193, 1.265] | 4.557 [4.443, 4.732] | 10.2 | 97.8 | ok |
| exact-raster | 14.93 | 1.817 [1.755, 1.834] | 6.706 [6.557, 6.808] | 43.1 | 142.1 | ok |
| gdal-feature | 10.19 | 1.230 [1.213, 1.265] | 4.557 [4.480, 4.727] | 10.2 | 97.6 | ok |
| gdal-raster | 35.26 | 4.238 [4.127, 4.500] | 15.833 [15.390, 17.603] | 100.9 | 178.0 | ok |
| terrio | 7.62 | 0.896 [0.866, 0.944] | 3.338 [3.120, 3.608] | 9.3 | 80.3 | ok |
| geohalo | 16.12 | 1.940 [1.876, 2.003] | 7.224 [7.092, 7.390] | 16.1 | 303.8 | ok |
| extractrs | 11.17 | 1.355 [1.277, 1.423] | 5.032 [4.844, 5.318] | 11.2 | 276.4 | ok |
| geohalo-ram (P) | 7.94 | 0.956 [0.946, 0.991] | 3.611 [3.491, 3.722] | 7.9 | 303.8 | ok |
| extractrs-ram (P) | 7.94 | 0.962 [0.926, 0.982] | 3.550 [3.461, 3.598] | 7.9 | 276.0 | ok |
| geohalo-npz (P) | 9.37 | 1.131 [1.099, 1.150] | 4.191 [4.040, 4.323] | 9.4 | 294.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 165.84 | 8.50 | skarve | 28 | none | -85.40 |
| skarve-skv | 165.84 | 8.50 | terrio | 31 | none | -95.22 |
| geohalo-ram | 19.90 | 0.00 | skarve | 54 | none | -16.10 |
| geohalo-ram | 19.90 | 0.00 | terrio | no finite | none | -25.92 |
| geohalo-ram | 19.90 | 0.00 | geohalo | 3 | 3 | 83.66 |
| extractrs-ram | 13.40 | 0.00 | skarve | 37 | none | -8.66 |
| extractrs-ram | 13.40 | 0.00 | terrio | no finite | none | -18.48 |
| extractrs-ram | 13.40 | 0.00 | extractrs | 5 | 5 | 30.31 |
| geohalo-npz | 22.89 | 0.04 | skarve | no finite | none | -36.80 |
| geohalo-npz | 22.89 | 0.04 | terrio | no finite | none | -46.62 |
| geohalo-npz | 22.89 | 0.04 | geohalo | 4 | 4 | 62.96 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.19 | — | 3.941 [3.769, 4.201] | 8.2 | 43.2 | ok |
| skarve-skv (P) | 2.14 | 0.254 [0.238, 0.265] | — | 2.1 | 24.9 | ok |
| exact-feature | 9.99 | 1.219 [1.123, 1.250] | 4.696 [4.494, 4.953] | 10.0 | 97.8 | ok |
| exact-raster | 30.78 | 3.813 [3.640, 4.868] | 15.564 [13.504, 19.311] | 30.7 | 133.9 | ok |
| gdal-feature | 10.11 | 1.231 [1.164, 1.246] | 4.798 [4.506, 5.119] | 10.1 | 97.4 | ok |
| gdal-raster | 64.33 | 7.653 [6.594, 7.875] | 28.994 [28.622, 31.663] | 64.3 | 170.4 | ok |
| terrio | 6.59 | 0.811 [0.759, 0.837] | 3.182 [2.983, 3.402] | 6.6 | 80.2 | ok |
| geohalo | 15.66 | 1.903 [1.584, 1.938] | 7.249 [7.050, 7.722] | 15.6 | 303.4 | ok |
| extractrs | 11.14 | 1.318 [1.291, 1.372] | 5.133 [4.977, 5.486] | 11.1 | 276.4 | ok |
| geohalo-ram (P) | 8.00 | 0.970 [0.921, 0.997] | 3.734 [3.551, 4.065] | 8.0 | 303.5 | ok |
| extractrs-ram (P) | 7.71 | 0.938 [0.886, 0.960] | 3.665 [3.501, 3.934] | 7.7 | 276.3 | ok |
| geohalo-npz (P) | 9.18 | 1.114 [1.060, 1.152] | 4.241 [4.134, 4.800] | 9.2 | 293.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 285.24 | 8.50 | skarve | 48 | none | -200.92 |
| skarve-skv | 285.24 | 8.50 | terrio | 65 | none | -222.94 |
| geohalo-ram | 20.46 | 0.00 | skarve | 109 | none | -13.93 |
| geohalo-ram | 20.46 | 0.00 | terrio | no finite | none | -35.95 |
| geohalo-ram | 20.46 | 0.00 | geohalo | 3 | 3 | 78.05 |
| extractrs-ram | 13.78 | 0.00 | skarve | 30 | none | -4.59 |
| extractrs-ram | 13.78 | 0.00 | terrio | no finite | none | -26.61 |
| extractrs-ram | 13.78 | 0.00 | extractrs | 5 | 5 | 28.37 |
| geohalo-npz | 21.79 | 0.04 | skarve | no finite | none | -31.25 |
| geohalo-npz | 21.79 | 0.04 | terrio | no finite | none | -53.26 |
| geohalo-npz | 21.79 | 0.04 | geohalo | 4 | 4 | 60.74 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.65 | — | 6.415 [6.319, 6.458] | 34.0 | 41.0 | ok |
| skarve-skv (P) | 5.29 | 0.156 [0.155, 0.158] | — | 5.6 | 24.7 | ok |
| exact-feature | 19.02 | 0.568 [0.552, 0.587] | 3.603 [3.549, 3.706] | 37.0 | 126.8 | ok |
| exact-raster | 19.77 | 0.585 [0.579, 0.618] | 3.753 [3.664, 3.937] | 47.5 | 151.8 | ok |
| gdal-feature | 18.49 | 0.550 [0.539, 0.568] | 3.558 [3.420, 3.621] | 36.6 | 133.1 | ok |
| gdal-raster | 42.67 | 1.274 [1.240, 1.321] | 8.113 [7.990, 8.522] | 112.5 | 180.6 | ok |
| terrio | 19.81 | 0.597 [0.578, 0.658] | 3.755 [3.698, 4.276] | 27.1 | 110.7 | ok |
| geohalo | 51.63 | 1.529 [1.510, 1.543] | 9.793 [9.644, 9.960] | 68.7 | 373.7 | ok |
| extractrs | 35.42 | 1.035 [1.010, 1.119] | 6.698 [6.517, 7.125] | 53.4 | 326.5 | ok |
| geohalo-ram (P) | 12.80 | 0.376 [0.367, 0.388] | 2.410 [2.346, 2.449] | 30.1 | 366.3 | ok |
| extractrs-ram (P) | 16.02 | 0.478 [0.472, 0.485] | 3.077 [2.985, 3.109] | 34.1 | 312.8 | ok |
| geohalo-npz (P) | 19.43 | 0.575 [0.559, 0.595] | 3.676 [3.612, 3.753] | 36.3 | 327.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 165.84 | 8.50 | skarve | 6 | 6 | 205.39 |
| skarve-skv | 165.84 | 8.50 | gdal-feature | 13 | 13 | 10.72 |
| geohalo-ram | 62.08 | 0.00 | skarve | 3 | 3 | 212.52 |
| geohalo-ram | 62.08 | 0.00 | gdal-feature | 11 | 10 | 17.85 |
| geohalo-ram | 62.08 | 0.00 | geohalo | 2 | 2 | 444.49 |
| extractrs-ram | 28.30 | 0.00 | skarve | 2 | 2 | 194.45 |
| extractrs-ram | 28.30 | 0.00 | gdal-feature | 12 | none | -0.22 |
| extractrs-ram | 28.30 | 0.00 | extractrs | 2 | 2 | 233.11 |
| geohalo-npz | 69.13 | 3.89 | skarve | 5 | 5 | 117.08 |
| geohalo-npz | 69.13 | 3.89 | gdal-feature | no finite | none | -77.59 |
| geohalo-npz | 69.13 | 3.89 | geohalo | 3 | 3 | 349.05 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 32.45 | — | 6.080 [5.909, 6.388] | 32.4 | 41.5 | ok |
| skarve-skv (P) | 5.32 | 0.164 [0.157, 0.169] | — | 5.3 | 25.2 | ok |
| exact-feature | 34.22 | 1.057 [1.044, 1.064] | 6.421 [6.316, 6.668] | 34.2 | 109.6 | ok |
| exact-raster | 45.31 | 1.397 [1.358, 1.485] | 8.401 [7.906, 8.647] | 45.3 | 140.1 | ok |
| gdal-feature | 34.47 | 1.057 [1.038, 1.095] | 6.565 [6.305, 6.658] | 34.5 | 114.7 | ok |
| gdal-raster | 67.75 | 2.093 [2.064, 2.109] | 12.825 [12.368, 13.200] | 67.7 | 172.4 | ok |
| terrio | 23.56 | 0.710 [0.707, 0.854] | 4.466 [4.211, 4.915] | 23.5 | 97.9 | ok |
| geohalo | 61.97 | 1.916 [1.838, 1.939] | 11.656 [11.446, 12.008] | 62.0 | 346.8 | ok |
| extractrs | 33.85 | 1.036 [1.013, 1.138] | 6.410 [6.113, 6.666] | 33.8 | 296.5 | ok |
| geohalo-ram (P) | 23.52 | 0.724 [0.713, 0.744] | 4.446 [4.305, 4.611] | 23.5 | 335.8 | ok |
| extractrs-ram (P) | 32.84 | 1.010 [0.976, 1.030] | 6.232 [5.944, 6.464] | 32.8 | 295.3 | ok |
| geohalo-npz (P) | 35.07 | 1.083 [1.053, 1.190] | 6.622 [6.461, 7.030] | 35.0 | 317.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 285.24 | 8.50 | skarve | 11 | 11 | 68.50 |
| skarve-skv | 285.24 | 8.50 | terrio | 16 | none | -36.22 |
| geohalo-ram | 59.94 | 0.00 | skarve | 7 | 7 | 55.25 |
| geohalo-ram | 59.94 | 0.00 | terrio | 1275 | none | -49.47 |
| geohalo-ram | 59.94 | 0.00 | geohalo | 2 | 2 | 436.73 |
| extractrs-ram | 27.59 | 0.00 | skarve | no finite | none | -33.41 |
| extractrs-ram | 27.59 | 0.00 | terrio | no finite | none | -138.13 |
| extractrs-ram | 27.59 | 0.00 | extractrs | 28 | 7 | 2.93 |
| geohalo-npz | 64.62 | 3.89 | skarve | no finite | none | -106.17 |
| geohalo-npz | 64.62 | 3.89 | terrio | no finite | none | -210.89 |
| geohalo-npz | 64.62 | 3.89 | geohalo | 3 | 3 | 275.30 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 32.76 | — | 1.059 [0.983, 1.095] | 105.6 | 63.2 | ok |
| skarve-skv (P) | 30.79 | 0.944 [0.913, 1.017] | — | 105.1 | 36.9 | ok |
| exact-feature | 175.08 | 5.350 [5.154, 5.446] | 5.745 [5.154, 5.880] | 178.9 | 135.0 | ok |
| exact-raster | 137.16 | 4.232 [4.098, 4.257] | 4.455 [4.087, 4.629] | 155.0 | 147.6 | ok |
| gdal-feature | 64.82 | 1.965 [1.913, 2.025] | 2.066 [1.934, 2.129] | 71.1 | 125.0 | ok |
| gdal-raster | 55.03 | 1.686 [1.615, 1.758] | 1.783 [1.590, 1.856] | 111.6 | 167.8 | ok |
| terrio | 44.02 | 1.328 [1.297, 1.375] | 1.403 [1.306, 1.459] | 131.1 | 160.8 | ok |
| geohalo | 319.67 | 9.734 [9.503, 9.927] | 10.398 [9.383, 10.603] | 340.1 | 678.6 | ok |
| extractrs | 59.42 | 1.809 [1.791, 1.886] | 1.941 [1.760, 1.997] | 93.0 | 420.4 | ok |
| geohalo-ram (P) | 22.52 | 0.693 [0.663, 0.702] | 0.735 [0.651, 0.754] | 42.8 | 599.9 | ok |
| extractrs-ram (P) | 38.01 | 1.160 [1.127, 1.210] | 1.236 [1.122, 1.268] | 72.6 | 418.3 | ok |
| geohalo-npz (P) | 39.72 | 1.241 [1.197, 1.438] | 1.310 [1.214, 1.610] | 60.6 | 471.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 49.09 | 2.21 | skarve | 25 | none | -32.30 |
| skarve-skv | 49.09 | 2.21 | terrio | 4 | 5 | 108.30 |
| geohalo-ram | 356.08 | 0.00 | skarve | 35 | none | -221.55 |
| geohalo-ram | 356.08 | 0.00 | terrio | 17 | none | -80.94 |
| geohalo-ram | 356.08 | 0.00 | geohalo | 2 | 2 | 3,514.83 |
| extractrs-ram | 35.42 | 0.00 | skarve | no finite | none | -121.45 |
| extractrs-ram | 35.42 | 0.00 | terrio | 6 | 10 | 19.15 |
| extractrs-ram | 35.42 | 0.00 | extractrs | 2 | 3 | 226.49 |
| geohalo-npz | 398.24 | 36.52 | skarve | no finite | none | -556.41 |
| geohalo-npz | 398.24 | 36.52 | terrio | 93 | none | -415.81 |
| geohalo-npz | 398.24 | 36.52 | geohalo | 2 | 2 | 3,179.97 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.55 | — | 1.113 [1.078, 1.138] | 84.5 | 71.9 | ok |
| skarve-skv (P) | 75.32 | 0.899 [0.878, 0.927] | — | 75.2 | 80.1 | ok |
| exact-feature | 164.97 | 1.947 [1.906, 1.987] | 2.180 [2.071, 2.217] | 164.9 | 123.7 | ok |
| exact-raster | 153.17 | 1.812 [1.752, 1.860] | 2.005 [1.918, 2.083] | 153.1 | 147.3 | ok |
| gdal-feature | 39.65 | 0.469 [0.459, 0.478] | 0.522 [0.517, 0.536] | 39.6 | 120.0 | ok |
| gdal-raster | 84.88 | 1.007 [0.945, 1.019] | 1.125 [0.977, 1.144] | 84.8 | 186.9 | ok |
| terrio | 89.02 | 1.055 [1.034, 1.075] | 1.176 [1.143, 1.190] | 88.9 | 148.4 | ok |
| geohalo | 326.99 | 3.899 [3.790, 3.979] | 4.334 [4.290, 4.398] | 326.9 | 602.8 | ok |
| extractrs | 88.63 | 1.043 [1.028, 1.066] | 1.177 [1.107, 1.199] | 88.5 | 405.5 | ok |
| geohalo-ram (P) | 33.59 | 0.396 [0.390, 0.404] | 0.444 [0.424, 0.450] | 33.5 | 599.9 | ok |
| extractrs-ram (P) | 60.85 | 0.719 [0.708, 0.725] | 0.804 [0.755, 0.818] | 60.9 | 405.0 | ok |
| geohalo-npz (P) | 88.79 | 1.060 [1.031, 1.069] | 1.180 [1.100, 1.217] | 88.7 | 447.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 83.61 | 2.21 | skarve | 10 | 12 | 10.64 |
| skarve-skv | 83.61 | 2.21 | gdal-feature | no finite | none | -568.97 |
| geohalo-ram | 364.42 | 0.00 | skarve | 8 | 8 | 300.93 |
| geohalo-ram | 364.42 | 0.00 | gdal-feature | 61 | none | -278.68 |
| geohalo-ram | 364.42 | 0.00 | geohalo | 2 | 2 | 3,509.65 |
| extractrs-ram | 35.28 | 0.00 | skarve | 2 | 2 | 280.90 |
| extractrs-ram | 35.28 | 0.00 | gdal-feature | no finite | none | -298.71 |
| extractrs-ram | 35.28 | 0.00 | extractrs | 2 | 2 | 366.16 |
| geohalo-npz | 409.49 | 36.52 | skarve | no finite | none | -473.37 |
| geohalo-npz | 409.49 | 36.52 | gdal-feature | no finite | none | -1,052.98 |
| geohalo-npz | 409.49 | 36.52 | geohalo | 2 | 2 | 2,735.35 |

## Three additional national WorldPop grids · [gha-52368062723-161976776858](https://github.com/FlorentCf/skarve/actions/runs/52368062723/job/161976776858)

Engine 3071aa403975049a5a64cbc714c989d969875615 • Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### cri_three · San José · 3 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.19 | — | 16.249 [15.544, 16.343] | 83.6 | 51.0 | ok |
| skarve-skv (P) | 5.15 | 0.062 [0.061, 0.064] | — | 5.5 | 24.6 | ok |
| exact-feature | 32.84 | 0.393 [0.387, 0.408] | 6.356 [6.242, 6.594] | 58.7 | 130.6 | ok |
| exact-raster | 82.89 | 0.996 [0.935, 1.050] | 16.106 [14.882, 16.630] | 286.7 | 443.6 | ok |
| gdal-feature | 32.42 | 0.388 [0.387, 0.393] | 6.340 [6.142, 6.416] | 58.4 | 125.1 | ok |
| gdal-raster | 81.06 | 0.970 [0.949, 0.987] | 15.708 [15.152, 16.047] | 231.2 | 312.8 | ok |
| terrio | 59.67 | 0.715 [0.709, 0.727] | 11.555 [11.246, 11.811] | 61.3 | 127.2 | ok |
| cogzilla | 36.74 | 0.439 [0.433, 0.539] | 7.153 [7.046, 8.329] | 66.1 | 362.8 | ok |
| prefix-direct | 32.71 | 0.392 [0.388, 0.448] | 6.359 [6.163, 7.374] | 57.8 | 292.7 | ok |
| prefix-map (P) | 4.07 | 0.048 [0.048, 0.051] | 0.789 [0.767, 0.803] | 4.1 | 247.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 747.34 | 21.15 | skarve | 10 | 10 | 267.16 |
| skarve-skv | 747.34 | 21.15 | gdal-feature | 28 | none | -387.66 |
| prefix-map | 791.02 | 285.43 | skarve | 10 | 11 | 237.48 |
| prefix-map | 791.02 | 285.43 | gdal-feature | 28 | none | -417.34 |
| prefix-map | 791.02 | 285.43 | prefix-direct | 28 | none | -399.63 |

### cri_three · San José · 3 km radius · 1 CPU

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.14 | — | 16.207 [15.597, 16.589] | 82.1 | 56.2 | ok |
| skarve-skv (P) | 5.05 | 0.062 [0.060, 0.064] | — | 5.0 | 24.8 | ok |
| exact-feature | 65.90 | 0.811 [0.800, 0.821] | 13.184 [12.672, 13.275] | 65.8 | 118.5 | ok |
| exact-raster | 239.29 | 2.912 [2.892, 2.948] | 47.055 [45.243, 48.120] | 239.3 | 336.4 | ok |
| gdal-feature | 66.25 | 0.810 [0.800, 0.827] | 13.254 [12.697, 13.434] | 66.2 | 118.2 | ok |
| gdal-raster | 191.21 | 2.332 [2.286, 2.356] | 37.794 [36.630, 38.081] | 191.1 | 285.4 | ok |
| terrio | 58.97 | 0.717 [0.714, 0.738] | 11.745 [11.323, 12.190] | 58.9 | 127.0 | ok |
| cogzilla | 63.57 | 0.772 [0.768, 0.789] | 12.493 [12.184, 12.853] | 63.5 | 314.1 | ok |
| prefix-direct | 65.30 | 0.794 [0.789, 0.809] | 12.933 [12.519, 13.163] | 65.2 | 286.1 | ok |
| prefix-map (P) | 4.13 | 0.050 [0.049, 0.052] | 0.814 [0.779, 0.841] | 4.1 | 247.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,202.13 | 21.15 | skarve | 16 | none | -206.83 |
| skarve-skv | 1,202.13 | 21.15 | terrio | 23 | none | -498.77 |
| prefix-map | 794.16 | 285.43 | skarve | 11 | 11 | 213.37 |
| prefix-map | 794.16 | 285.43 | terrio | 15 | none | -78.57 |
| prefix-map | 794.16 | 285.43 | prefix-direct | 13 | none | -0.14 |

### cri_thirty · San José · 30 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.78 | — | 6.382 [6.304, 6.446] | 85.2 | 50.7 | ok |
| skarve-skv (P) | 13.24 | 0.157 [0.155, 0.159] | — | 13.5 | 24.7 | ok |
| exact-feature | 41.57 | 0.490 [0.487, 0.500] | 3.140 [3.033, 3.180] | 67.6 | 131.1 | ok |
| exact-raster | 90.43 | 1.070 [0.991, 1.112] | 6.678 [6.329, 7.020] | 293.6 | 452.2 | ok |
| gdal-feature | 40.73 | 0.484 [0.478, 0.505] | 3.086 [2.969, 3.275] | 68.1 | 145.1 | ok |
| gdal-raster | 88.83 | 1.042 [1.036, 1.062] | 6.625 [6.532, 6.955] | 238.5 | 319.1 | ok |
| terrio | 65.54 | 0.773 [0.767, 0.788] | 4.932 [4.802, 5.028] | 68.7 | 133.2 | ok |
| cogzilla | 90.16 | 1.063 [1.055, 1.095] | 6.800 [6.662, 6.988] | 117.9 | 387.8 | ok |
| prefix-direct | 36.21 | 0.428 [0.425, 0.447] | 2.736 [2.693, 2.884] | 61.6 | 315.4 | ok |
| prefix-map (P) | 4.29 | 0.051 [0.050, 0.051] | 0.325 [0.320, 0.332] | 4.3 | 271.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 747.34 | 21.15 | skarve | 11 | 11 | 179.08 |
| skarve-skv | 747.34 | 21.15 | prefix-direct | 33 | none | -440.12 |
| prefix-map | 791.02 | 285.43 | skarve | 10 | 10 | 253.12 |
| prefix-map | 791.02 | 285.43 | prefix-direct | 25 | none | -366.08 |

### cri_thirty · San José · 30 km radius · 1 CPU

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.68 | — | 6.403 [6.235, 6.498] | 83.7 | 51.2 | ok |
| skarve-skv (P) | 13.05 | 0.156 [0.154, 0.160] | — | 13.0 | 25.4 | ok |
| exact-feature | 75.77 | 0.905 [0.900, 0.924] | 5.824 [5.729, 5.909] | 75.5 | 125.5 | ok |
| exact-raster | 247.69 | 2.966 [2.943, 2.995] | 19.017 [18.590, 19.171] | 247.6 | 346.8 | ok |
| gdal-feature | 74.87 | 0.893 [0.876, 0.917] | 5.714 [5.558, 5.852] | 74.8 | 128.6 | ok |
| gdal-raster | 190.81 | 2.283 [2.259, 2.302] | 14.656 [14.239, 14.957] | 190.7 | 288.9 | ok |
| terrio | 65.47 | 0.782 [0.775, 0.791] | 5.025 [4.875, 5.099] | 65.4 | 133.1 | ok |
| cogzilla | 118.67 | 1.417 [1.411, 1.442] | 9.064 [8.882, 9.240] | 118.6 | 341.2 | ok |
| prefix-direct | 73.02 | 0.874 [0.865, 0.884] | 5.609 [5.511, 5.633] | 73.0 | 297.4 | ok |
| prefix-map (P) | 4.33 | 0.052 [0.051, 0.055] | 0.330 [0.322, 0.357] | 4.3 | 271.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,202.13 | 21.15 | skarve | 18 | none | -288.06 |
| skarve-skv | 1,202.13 | 21.15 | terrio | 23 | none | -517.46 |
| prefix-map | 794.16 | 285.43 | skarve | 11 | 11 | 233.75 |
| prefix-map | 794.16 | 285.43 | terrio | 13 | 13 | 4.36 |
| prefix-map | 794.16 | 285.43 | prefix-direct | 12 | 12 | 99.28 |

### cri_stores · San José · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 63.71 | — | 2.591 [2.482, 2.654] | 136.7 | 99.4 | ok |
| skarve-skv (P) | 24.50 | 0.386 [0.377, 0.403] | — | 66.1 | 34.0 | ok |
| exact-feature | 142.26 | 2.281 [2.134, 2.337] | 5.841 [5.431, 6.054] | 142.4 | 142.4 | ok |
| exact-raster | 154.04 | 2.413 [2.330, 2.503] | 6.272 [5.847, 6.382] | 358.7 | 435.2 | ok |
| gdal-feature | 119.04 | 1.909 [1.792, 1.949] | 4.933 [4.520, 5.057] | 119.5 | 159.0 | ok |
| gdal-raster | 134.59 | 2.177 [2.055, 2.189] | 5.606 [5.077, 5.735] | 285.0 | 313.7 | ok |
| terrio | 82.57 | 1.306 [1.242, 1.343] | 3.334 [3.149, 3.481] | 146.3 | 136.7 | ok |
| cogzilla | 307.97 | 4.885 [4.622, 5.018] | 12.499 [11.673, 12.920] | 308.2 | 286.8 | ok |
| prefix-direct | 54.06 | 0.862 [0.811, 0.887] | 2.216 [2.056, 2.268] | 79.4 | 322.5 | ok |
| prefix-map (P) | 24.80 | 0.377 [0.373, 0.405] | 0.996 [0.932, 1.030] | 24.8 | 289.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 747.34 | 21.15 | skarve | 20 | none | -239.04 |
| skarve-skv | 747.34 | 21.15 | prefix-direct | 26 | none | -364.31 |
| prefix-map | 791.02 | 285.43 | skarve | 21 | none | -278.25 |
| prefix-map | 791.02 | 285.43 | prefix-direct | 28 | none | -403.52 |

### cri_stores · San José · 256 overlapping 3 km zones · 1 CPU

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 124.28 | — | 2.604 [2.549, 2.649] | 124.3 | 61.9 | ok |
| skarve-skv (P) | 47.71 | 0.384 [0.378, 0.392] | — | 47.7 | 34.8 | ok |
| exact-feature | 141.56 | 1.129 [1.097, 1.177] | 2.982 [2.863, 3.044] | 141.5 | 129.4 | ok |
| exact-raster | 307.13 | 2.467 [2.441, 2.498] | 6.428 [6.356, 6.553] | 307.0 | 338.7 | ok |
| gdal-feature | 124.73 | 1.004 [0.990, 1.022] | 2.618 [2.591, 2.675] | 124.7 | 124.9 | ok |
| gdal-raster | 239.56 | 1.924 [1.901, 1.949] | 5.024 [4.944, 5.090] | 239.4 | 287.2 | ok |
| terrio | 101.37 | 0.814 [0.806, 0.825] | 2.130 [2.115, 2.160] | 101.3 | 135.3 | ok |
| cogzilla | 305.08 | 2.452 [2.435, 2.465] | 6.403 [6.348, 6.468] | 305.0 | 287.8 | ok |
| prefix-direct | 81.21 | 0.652 [0.645, 0.660] | 1.705 [1.683, 1.723] | 81.1 | 296.6 | ok |
| prefix-map (P) | 24.52 | 0.196 [0.193, 0.202] | 0.512 [0.503, 0.525] | 24.5 | 289.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,202.13 | 21.15 | skarve | 16 | none | -205.79 |
| skarve-skv | 1,202.13 | 21.15 | prefix-direct | 36 | none | -767.99 |
| prefix-map | 794.16 | 285.43 | skarve | 8 | 8 | 504.88 |
| prefix-map | 794.16 | 285.43 | prefix-direct | 15 | none | -57.32 |

### lka_three · Kandy · 3 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.91 | — | 10.764 [10.195, 10.929] | 39.2 | 43.8 | ok |
| skarve-skv (P) | 3.61 | 0.093 [0.091, 0.098] | — | 3.9 | 24.7 | ok |
| exact-feature | 23.43 | 0.615 [0.595, 0.632] | 6.468 [6.426, 6.840] | 43.0 | 117.7 | ok |
| exact-raster | 62.83 | 1.609 [1.580, 1.655] | 17.311 [16.994, 17.728] | 222.1 | 199.4 | ok |
| gdal-feature | 23.58 | 0.611 [0.602, 0.638] | 6.550 [6.432, 6.932] | 43.1 | 122.4 | ok |
| gdal-raster | 100.36 | 2.566 [2.541, 2.682] | 27.874 [27.252, 28.251] | 299.0 | 328.2 | ok |
| terrio | 42.42 | 1.084 [1.050, 1.125] | 11.673 [11.300, 11.848] | 43.8 | 105.3 | ok |
| cogzilla | 34.43 | 0.882 [0.864, 1.046] | 9.559 [9.203, 10.663] | 62.6 | 288.4 | ok |
| prefix-direct | 23.81 | 0.612 [0.603, 0.740] | 6.601 [6.389, 7.235] | 42.5 | 284.5 | ok |
| prefix-map (P) | 4.00 | 0.103 [0.101, 0.104] | 1.101 [1.064, 1.125] | 4.0 | 247.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 608.01 | 26.58 | skarve | 18 | none | -152.80 |
| skarve-skv | 608.01 | 26.58 | exact-feature | 31 | none | -337.41 |
| prefix-map | 343.07 | 95.99 | skarve | 10 | 10 | 107.72 |
| prefix-map | 343.07 | 95.99 | exact-feature | 18 | none | -76.89 |
| prefix-map | 343.07 | 95.99 | prefix-direct | 18 | none | -69.98 |

### lka_three · Kandy · 3 km radius · 1 CPU

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 37.46 | — | 10.617 [10.438, 10.974] | 37.4 | 44.2 | ok |
| skarve-skv (P) | 3.46 | 0.094 [0.091, 0.096] | — | 3.5 | 24.9 | ok |
| exact-feature | 49.23 | 1.347 [1.300, 1.373] | 14.154 [13.862, 14.573] | 49.2 | 111.7 | ok |
| exact-raster | 173.98 | 4.739 [4.549, 4.800] | 50.242 [48.769, 50.751] | 173.9 | 217.2 | ok |
| gdal-feature | 49.50 | 1.342 [1.296, 1.367] | 14.330 [13.908, 14.606] | 49.4 | 111.6 | ok |
| gdal-raster | 241.75 | 6.464 [6.289, 6.669] | 68.668 [67.702, 71.890] | 241.7 | 314.9 | ok |
| terrio | 42.15 | 1.122 [1.098, 1.166] | 12.095 [11.916, 12.421] | 42.1 | 104.2 | ok |
| cogzilla | 60.07 | 1.589 [1.522, 1.676] | 17.058 [16.131, 17.747] | 60.0 | 283.3 | ok |
| prefix-direct | 48.38 | 1.301 [1.249, 1.353] | 13.780 [13.517, 14.391] | 47.6 | 278.8 | ok |
| prefix-map (P) | 4.02 | 0.110 [0.107, 0.131] | 1.145 [1.120, 1.423] | 4.0 | 247.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,128.59 | 26.58 | skarve | 34 | none | -692.12 |
| skarve-skv | 1,128.59 | 26.58 | terrio | 30 | none | -624.64 |
| prefix-map | 339.79 | 95.99 | skarve | 11 | 11 | 86.35 |
| prefix-map | 339.79 | 95.99 | terrio | 9 | 9 | 153.83 |
| prefix-map | 339.79 | 95.99 | prefix-direct | 8 | 8 | 230.71 |

### lka_thirty · Kandy · 30 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.28 | — | 4.367 [4.250, 4.433] | 54.6 | 44.0 | ok |
| skarve-skv (P) | 12.46 | 0.229 [0.226, 0.235] | — | 12.8 | 24.8 | ok |
| exact-feature | 33.38 | 0.610 [0.589, 0.697] | 2.697 [2.543, 3.054] | 53.0 | 125.8 | ok |
| exact-raster | 72.71 | 1.336 [1.291, 1.354] | 5.847 [5.651, 5.972] | 229.9 | 198.0 | ok |
| gdal-feature | 31.83 | 0.587 [0.579, 0.591] | 2.540 [2.512, 2.607] | 51.4 | 127.1 | ok |
| gdal-raster | 110.05 | 2.022 [1.998, 2.079] | 8.821 [8.651, 9.200] | 309.9 | 359.3 | ok |
| terrio | 48.21 | 0.881 [0.859, 0.901] | 3.837 [3.760, 4.001] | 51.4 | 110.6 | ok |
| cogzilla | 80.68 | 1.486 [1.467, 1.574] | 6.528 [6.293, 6.657] | 108.7 | 330.6 | ok |
| prefix-direct | 30.82 | 0.567 [0.559, 0.575] | 2.465 [2.440, 2.534] | 50.2 | 290.8 | ok |
| prefix-map (P) | 4.17 | 0.076 [0.076, 0.077] | 0.334 [0.325, 0.342] | 4.2 | 259.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 608.01 | 26.58 | skarve | 15 | none | -64.09 |
| skarve-skv | 608.01 | 26.58 | prefix-direct | 34 | none | -367.95 |
| prefix-map | 343.07 | 95.99 | skarve | 7 | 7 | 309.33 |
| prefix-map | 343.07 | 95.99 | prefix-direct | 13 | 13 | 5.46 |

### lka_thirty · Kandy · 30 km radius · 1 CPU

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.06 | — | 4.377 [4.262, 4.460] | 53.0 | 44.4 | ok |
| skarve-skv (P) | 12.05 | 0.228 [0.224, 0.235] | — | 12.0 | 25.2 | ok |
| exact-feature | 58.43 | 1.105 [1.097, 1.134] | 4.856 [4.811, 4.960] | 58.2 | 118.5 | ok |
| exact-raster | 176.71 | 3.328 [3.311, 3.409] | 14.601 [14.451, 14.809] | 176.6 | 208.2 | ok |
| gdal-feature | 57.69 | 1.085 [1.080, 1.104] | 4.765 [4.719, 4.859] | 57.6 | 121.8 | ok |
| gdal-raster | 237.29 | 4.479 [4.431, 4.569] | 19.763 [19.477, 19.970] | 237.2 | 318.4 | ok |
| terrio | 46.64 | 0.879 [0.868, 0.893] | 3.881 [3.812, 3.901] | 46.6 | 105.8 | ok |
| cogzilla | 106.50 | 2.009 [1.989, 2.037] | 8.847 [8.636, 8.952] | 106.4 | 310.7 | ok |
| prefix-direct | 54.02 | 1.024 [1.013, 1.037] | 4.483 [4.426, 4.545] | 54.0 | 285.2 | ok |
| prefix-map (P) | 4.24 | 0.080 [0.078, 0.081] | 0.349 [0.343, 0.354] | 4.2 | 259.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,128.59 | 26.58 | skarve | 28 | none | -598.90 |
| skarve-skv | 1,128.59 | 26.58 | terrio | 33 | none | -676.57 |
| prefix-map | 339.79 | 95.99 | skarve | 7 | 8 | 293.29 |
| prefix-map | 339.79 | 95.99 | terrio | 9 | 8 | 215.62 |
| prefix-map | 339.79 | 95.99 | prefix-direct | 7 | 7 | 309.65 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.73 | — | 2.576 [2.436, 2.846] | 118.5 | 83.4 | ok |
| skarve-skv (P) | 29.43 | 0.388 [0.351, 0.410] | — | 66.7 | 34.9 | ok |
| exact-feature | 130.48 | 1.771 [1.725, 1.821] | 4.530 [4.358, 5.171] | 131.0 | 123.9 | ok |
| exact-raster | 135.08 | 1.845 [1.787, 1.923] | 4.819 [4.508, 5.365] | 293.6 | 202.0 | ok |
| gdal-feature | 107.01 | 1.470 [1.402, 1.517] | 3.708 [3.571, 4.291] | 107.2 | 133.6 | ok |
| gdal-raster | 156.90 | 2.173 [2.089, 2.208] | 5.554 [5.274, 6.181] | 356.7 | 349.2 | ok |
| terrio | 61.56 | 0.848 [0.825, 0.882] | 2.171 [2.050, 2.465] | 126.3 | 109.9 | ok |
| cogzilla | 285.07 | 3.863 [3.807, 3.971] | 9.824 [9.546, 11.174] | 285.3 | 278.6 | ok |
| prefix-direct | 43.78 | 0.609 [0.581, 0.619] | 1.569 [1.482, 1.746] | 62.5 | 319.4 | ok |
| prefix-map (P) | 24.41 | 0.331 [0.320, 0.346] | 0.837 [0.804, 0.980] | 24.4 | 281.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 608.01 | 26.58 | skarve | 14 | none | -37.62 |
| skarve-skv | 608.01 | 26.58 | prefix-direct | 43 | none | -394.57 |
| prefix-map | 343.07 | 95.99 | skarve | 7 | 7 | 274.02 |
| prefix-map | 343.07 | 95.99 | prefix-direct | 18 | none | -82.93 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 1 CPU

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.79 | — | 1.631 [1.617, 1.659] | 84.8 | 52.3 | ok |
| skarve-skv (P) | 52.15 | 0.613 [0.603, 0.618] | — | 52.1 | 37.1 | ok |
| exact-feature | 121.70 | 1.426 [1.410, 1.497] | 2.340 [2.313, 2.418] | 121.6 | 112.4 | ok |
| exact-raster | 243.56 | 2.869 [2.854, 2.900] | 4.676 [4.643, 4.738] | 243.6 | 218.2 | ok |
| gdal-feature | 102.77 | 1.212 [1.209, 1.223] | 1.970 [1.962, 2.000] | 102.8 | 107.8 | ok |
| gdal-raster | 289.82 | 3.410 [3.376, 3.434] | 5.579 [5.540, 5.600] | 289.8 | 316.6 | ok |
| terrio | 82.75 | 0.971 [0.961, 0.979] | 1.580 [1.567, 1.610] | 82.7 | 108.2 | ok |
| cogzilla | 284.30 | 3.336 [3.321, 3.401] | 5.437 [5.396, 5.528] | 283.9 | 275.1 | ok |
| prefix-direct | 64.70 | 0.762 [0.752, 0.770] | 1.244 [1.228, 1.257] | 64.7 | 288.8 | ok |
| prefix-map (P) | 24.15 | 0.286 [0.281, 0.290] | 0.464 [0.456, 0.472] | 24.1 | 281.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,128.59 | 26.58 | skarve | 35 | none | -700.39 |
| skarve-skv | 1,128.59 | 26.58 | prefix-direct | 90 | none | -962.24 |
| prefix-map | 339.79 | 95.99 | skarve | 6 | 6 | 450.55 |
| prefix-map | 339.79 | 95.99 | prefix-direct | 9 | 9 | 188.70 |

### mwi_three · Lilongwe · 3 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.68 | — | 10.398 [9.882, 11.052] | 29.0 | 35.6 | ok |
| skarve-skv (P) | 2.77 | 0.096 [0.090, 0.101] | — | 3.0 | 24.5 | ok |
| exact-feature | 22.45 | 0.790 [0.777, 0.807] | 8.212 [7.772, 8.685] | 22.5 | 103.5 | ok |
| exact-raster | 101.45 | 3.550 [3.454, 3.824] | 37.488 [35.234, 39.851] | 367.4 | 445.1 | ok |
| gdal-feature | 22.48 | 0.787 [0.781, 0.797] | 8.101 [7.770, 8.736] | 22.5 | 102.8 | ok |
| gdal-raster | 91.67 | 3.116 [2.996, 3.281] | 32.866 [29.857, 34.153] | 230.0 | 329.1 | ok |
| terrio | 23.24 | 0.814 [0.799, 0.826] | 8.363 [7.966, 9.026] | 24.4 | 91.8 | ok |
| cogzilla | 28.03 | 0.987 [0.967, 1.010] | 10.325 [9.801, 10.736] | 28.4 | 260.7 | ok |
| prefix-direct | 22.92 | 0.805 [0.793, 0.809] | 8.231 [7.991, 8.899] | 22.9 | 270.4 | ok |
| prefix-map (P) | 4.02 | 0.141 [0.139, 0.144] | 1.451 [1.327, 1.588] | 4.0 | 247.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,026.43 | 36.79 | skarve | 40 | none | -687.68 |
| skarve-skv | 1,026.43 | 36.79 | exact-feature | 53 | none | -766.22 |
| prefix-map | 820.48 | 276.70 | skarve | 34 | none | -498.09 |
| prefix-map | 820.48 | 276.70 | exact-feature | 45 | none | -576.64 |
| prefix-map | 820.48 | 276.70 | prefix-direct | 44 | none | -571.56 |

### mwi_three · Lilongwe · 3 km radius · 1 CPU

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.61 | — | 11.151 [10.693, 11.610] | 28.6 | 47.7 | ok |
| skarve-skv (P) | 2.61 | 0.090 [0.086, 0.094] | — | 2.6 | 25.0 | ok |
| exact-feature | 22.65 | 0.791 [0.780, 0.802] | 8.766 [8.407, 9.332] | 22.6 | 103.5 | ok |
| exact-raster | 297.34 | 10.410 [10.317, 10.436] | 113.632 [107.681, 119.784] | 297.3 | 352.5 | ok |
| gdal-feature | 22.70 | 0.793 [0.781, 0.817] | 8.910 [8.411, 9.401] | 22.6 | 103.0 | ok |
| gdal-raster | 196.68 | 6.852 [6.544, 6.896] | 73.932 [71.550, 79.549] | 196.7 | 304.5 | ok |
| terrio | 22.72 | 0.792 [0.774, 0.803] | 8.637 [8.335, 9.159] | 22.7 | 91.6 | ok |
| cogzilla | 27.43 | 0.961 [0.954, 0.965] | 10.512 [10.118, 11.359] | 27.4 | 260.9 | ok |
| prefix-direct | 23.01 | 0.806 [0.796, 0.815] | 8.811 [8.569, 9.333] | 23.0 | 271.0 | ok |
| prefix-map (P) | 4.14 | 0.144 [0.141, 0.147] | 1.561 [1.488, 1.696] | 4.1 | 247.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,727.64 | 36.79 | skarve | 67 | none | -1,384.17 |
| skarve-skv | 1,727.64 | 36.79 | exact-feature | 87 | none | -1,463.60 |
| prefix-map | 820.80 | 276.70 | skarve | 34 | none | -497.12 |
| prefix-map | 820.80 | 276.70 | exact-feature | 45 | none | -576.54 |
| prefix-map | 820.80 | 276.70 | prefix-direct | 44 | none | -571.28 |

### mwi_thirty · Lilongwe · 30 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.54 | — | 4.198 [4.135, 4.351] | 51.7 | 47.7 | ok |
| skarve-skv (P) | 12.16 | 0.238 [0.230, 0.242] | — | 12.5 | 24.8 | ok |
| exact-feature | 33.10 | 0.641 [0.636, 0.737] | 2.741 [2.681, 3.124] | 52.3 | 122.9 | ok |
| exact-raster | 114.34 | 2.216 [2.102, 2.441] | 9.652 [8.798, 10.093] | 378.0 | 431.5 | ok |
| gdal-feature | 32.40 | 0.630 [0.622, 0.633] | 2.700 [2.608, 2.736] | 52.0 | 126.3 | ok |
| gdal-raster | 98.95 | 1.893 [1.808, 1.966] | 7.961 [7.785, 8.150] | 240.6 | 340.5 | ok |
| terrio | 49.38 | 0.955 [0.937, 0.977] | 4.061 [3.935, 4.237] | 52.8 | 117.5 | ok |
| cogzilla | 78.82 | 1.524 [1.500, 1.574] | 6.496 [6.272, 6.749] | 106.0 | 347.9 | ok |
| prefix-direct | 27.77 | 0.540 [0.534, 0.573] | 2.320 [2.241, 2.424] | 46.6 | 304.1 | ok |
| prefix-map (P) | 4.23 | 0.082 [0.080, 0.085] | 0.347 [0.337, 0.360] | 4.2 | 265.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,026.43 | 36.79 | skarve | 27 | none | -515.68 |
| skarve-skv | 1,026.43 | 36.79 | prefix-direct | 66 | none | -808.45 |
| prefix-map | 820.48 | 276.70 | skarve | 18 | none | -206.36 |
| prefix-map | 820.48 | 276.70 | prefix-direct | 35 | none | -499.13 |

### mwi_thirty · Lilongwe · 30 km radius · 1 CPU

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.40 | — | 4.217 [4.112, 4.304] | 50.4 | 48.0 | ok |
| skarve-skv (P) | 11.91 | 0.237 [0.232, 0.243] | — | 11.9 | 25.2 | ok |
| exact-feature | 60.56 | 1.203 [1.178, 1.215] | 5.119 [5.014, 5.202] | 60.3 | 122.4 | ok |
| exact-raster | 295.66 | 5.849 [5.788, 6.041] | 24.912 [24.409, 25.225] | 295.2 | 334.1 | ok |
| gdal-feature | 56.33 | 1.109 [1.090, 1.148] | 4.721 [4.651, 4.906] | 56.2 | 118.2 | ok |
| gdal-raster | 201.81 | 3.970 [3.920, 4.056] | 16.845 [16.669, 17.201] | 201.0 | 336.8 | ok |
| terrio | 50.38 | 0.995 [0.974, 1.033] | 4.265 [4.118, 4.324] | 50.3 | 115.0 | ok |
| cogzilla | 106.18 | 2.104 [2.032, 2.162] | 8.943 [8.529, 9.085] | 106.2 | 322.0 | ok |
| prefix-direct | 57.12 | 1.133 [1.117, 1.159] | 4.795 [4.713, 4.886] | 57.1 | 291.7 | ok |
| prefix-map (P) | 4.32 | 0.086 [0.084, 0.089] | 0.362 [0.357, 0.369] | 4.3 | 265.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,727.64 | 36.79 | skarve | 45 | none | -1,230.51 |
| skarve-skv | 1,727.64 | 36.79 | terrio | 45 | none | -1,227.18 |
| prefix-map | 820.80 | 276.70 | skarve | 18 | none | -225.04 |
| prefix-map | 820.80 | 276.70 | terrio | 18 | none | -221.72 |
| prefix-map | 820.80 | 276.70 | prefix-direct | 16 | none | -134.31 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.35 | — | 2.209 [2.038, 2.976] | 91.6 | 101.7 | ok |
| skarve-skv (P) | 24.90 | 0.453 [0.336, 0.491] | — | 68.4 | 34.4 | ok |
| exact-feature | 127.05 | 2.344 [1.685, 2.469] | 5.102 [4.750, 5.222] | 127.5 | 129.3 | ok |
| exact-raster | 173.80 | 3.204 [2.419, 3.442] | 6.893 [6.585, 7.323] | 438.5 | 394.4 | ok |
| gdal-feature | 105.17 | 1.945 [1.437, 2.034] | 4.212 [3.791, 4.384] | 105.2 | 153.1 | ok |
| gdal-raster | 144.88 | 2.595 [1.932, 2.779] | 5.764 [5.349, 6.013] | 282.3 | 333.7 | ok |
| terrio | 65.59 | 1.193 [0.897, 1.268] | 2.629 [2.419, 2.732] | 130.5 | 124.4 | ok |
| cogzilla | 288.13 | 5.273 [3.805, 5.474] | 11.590 [10.540, 11.748] | 288.4 | 274.3 | ok |
| prefix-direct | 44.45 | 0.825 [0.598, 0.855] | 1.773 [1.691, 1.823] | 63.2 | 325.7 | ok |
| prefix-map (P) | 24.61 | 0.447 [0.332, 0.472] | 0.988 [0.897, 1.015] | 24.6 | 285.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,026.43 | 36.79 | skarve | 35 | none | -554.49 |
| skarve-skv | 1,026.43 | 36.79 | prefix-direct | 53 | none | -761.22 |
| prefix-map | 820.48 | 276.70 | skarve | 28 | none | -334.55 |
| prefix-map | 820.48 | 276.70 | prefix-direct | 42 | none | -541.29 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 1 CPU

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.95 | — | 1.662 [1.651, 1.676] | 82.9 | 55.6 | ok |
| skarve-skv (P) | 49.90 | 0.602 [0.597, 0.606] | — | 49.9 | 32.0 | ok |
| exact-feature | 121.93 | 1.469 [1.458, 1.557] | 2.444 [2.419, 2.581] | 121.9 | 112.3 | ok |
| exact-raster | 368.34 | 4.432 [4.376, 4.474] | 7.372 [7.239, 7.409] | 368.2 | 354.8 | ok |
| gdal-feature | 105.16 | 1.272 [1.263, 1.283] | 2.108 [2.095, 2.124] | 105.0 | 112.1 | ok |
| gdal-raster | 251.57 | 3.031 [3.015, 3.062] | 5.021 [5.001, 5.079] | 251.4 | 306.1 | ok |
| terrio | 87.16 | 1.051 [1.030, 1.065] | 1.747 [1.719, 1.764] | 87.1 | 121.1 | ok |
| cogzilla | 286.36 | 3.461 [3.429, 3.501] | 5.755 [5.718, 5.794] | 286.3 | 275.8 | ok |
| prefix-direct | 65.46 | 0.788 [0.787, 0.797] | 1.315 [1.301, 1.322] | 65.5 | 289.7 | ok |
| prefix-map (P) | 24.58 | 0.298 [0.288, 0.303] | 0.493 [0.482, 0.500] | 24.5 | 285.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,727.64 | 36.79 | skarve | 53 | none | -1,302.38 |
| skarve-skv | 1,727.64 | 36.79 | prefix-direct | 111 | none | -1,526.45 |
| prefix-map | 820.80 | 276.70 | skarve | 15 | none | -65.19 |
| prefix-map | 820.80 | 276.70 | prefix-direct | 21 | none | -289.26 |

## Three additional national WorldPop grids · [gha-52368062723-161976777387](https://github.com/FlorentCf/skarve/actions/runs/52368062723/job/161976777387)

Engine 3071aa403975049a5a64cbc714c989d969875615 • AMD EPYC 7763 64-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### cri_three · San José · 3 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 91.10 | — | 16.703 [16.270, 16.841] | 91.6 | 50.9 | ok |
| skarve-skv (P) | 5.44 | 0.060 [0.059, 0.061] | — | 5.9 | 24.7 | ok |
| exact-feature | 26.42 | 0.290 [0.289, 0.313] | 4.873 [4.777, 5.221] | 46.6 | 130.8 | ok |
| exact-raster | 67.60 | 0.744 [0.725, 0.865] | 12.590 [12.015, 14.556] | 240.4 | 443.5 | ok |
| gdal-feature | 26.48 | 0.291 [0.290, 0.313] | 4.911 [4.787, 5.090] | 46.6 | 135.9 | ok |
| gdal-raster | 80.35 | 0.882 [0.873, 0.902] | 14.705 [14.358, 15.127] | 222.8 | 312.6 | ok |
| terrio | 42.65 | 0.468 [0.466, 0.474] | 7.875 [7.620, 8.019] | 45.0 | 127.2 | ok |
| cogzilla | 32.11 | 0.353 [0.348, 0.422] | 5.913 [5.698, 7.056] | 55.5 | 345.7 | ok |
| prefix-direct | 26.21 | 0.287 [0.285, 0.310] | 4.806 [4.678, 5.133] | 45.1 | 302.6 | ok |
| prefix-map (P) | 4.06 | 0.045 [0.044, 0.045] | 0.745 [0.714, 0.760] | 4.1 | 246.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 773.53 | 21.15 | skarve | 10 | 10 | 338.17 |
| skarve-skv | 773.53 | 21.15 | prefix-direct | 38 | none | -493.60 |
| prefix-map | 617.16 | 285.43 | skarve | 8 | 8 | 513.03 |
| prefix-map | 617.16 | 285.43 | prefix-direct | 28 | none | -318.74 |

### cri_three · San José · 3 km radius · 1 CPU

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.18 | — | 16.416 [12.417, 16.783] | 89.1 | 51.2 | ok |
| skarve-skv (P) | 5.44 | 0.061 [0.060, 0.081] | — | 5.3 | 25.6 | ok |
| exact-feature | 58.49 | 0.655 [0.653, 0.662] | 10.724 [8.223, 11.159] | 58.4 | 118.4 | ok |
| exact-raster | 192.48 | 2.160 [2.144, 2.171] | 35.545 [26.530, 36.611] | 192.2 | 336.0 | ok |
| gdal-feature | 58.67 | 0.658 [0.654, 0.660] | 10.795 [8.174, 11.038] | 58.6 | 117.9 | ok |
| gdal-raster | 188.83 | 2.112 [2.031, 2.133] | 34.747 [25.531, 35.389] | 188.8 | 285.4 | ok |
| terrio | 42.08 | 0.474 [0.470, 0.493] | 7.746 [6.099, 8.007] | 42.1 | 127.2 | ok |
| cogzilla | 53.85 | 0.605 [0.599, 0.608] | 9.912 [7.720, 10.199] | 53.8 | 314.6 | ok |
| prefix-direct | 57.31 | 0.643 [0.640, 0.647] | 10.542 [8.011, 10.808] | 57.3 | 284.9 | ok |
| prefix-map (P) | 4.07 | 0.046 [0.045, 0.046] | 0.740 [0.567, 0.766] | 4.0 | 246.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,252.02 | 21.15 | skarve | 15 | none | -168.07 |
| skarve-skv | 1,252.02 | 21.15 | terrio | 35 | none | -767.33 |
| prefix-map | 612.63 | 285.43 | skarve | 8 | 8 | 491.75 |
| prefix-map | 612.63 | 285.43 | terrio | 17 | none | -107.51 |
| prefix-map | 612.63 | 285.43 | prefix-direct | 12 | 12 | 79.40 |

### cri_thirty · San José · 30 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 92.24 | — | 6.891 [6.794, 6.931] | 92.7 | 50.9 | ok |
| skarve-skv (P) | 13.39 | 0.145 [0.144, 0.147] | — | 13.8 | 25.0 | ok |
| exact-feature | 35.17 | 0.381 [0.378, 0.453] | 2.636 [2.583, 3.109] | 55.3 | 131.1 | ok |
| exact-raster | 77.56 | 0.837 [0.808, 0.880] | 5.750 [5.491, 6.037] | 243.4 | 462.8 | ok |
| gdal-feature | 33.70 | 0.365 [0.364, 0.380] | 2.526 [2.484, 2.633] | 54.0 | 140.2 | ok |
| gdal-raster | 88.81 | 0.959 [0.943, 1.006] | 6.618 [6.503, 6.954] | 230.7 | 313.2 | ok |
| terrio | 47.62 | 0.516 [0.512, 0.523] | 3.559 [3.512, 3.625] | 51.7 | 133.1 | ok |
| cogzilla | 74.01 | 0.802 [0.796, 0.904] | 5.536 [5.490, 6.260] | 98.2 | 385.6 | ok |
| prefix-direct | 29.25 | 0.317 [0.316, 0.342] | 2.190 [2.153, 2.350] | 48.4 | 318.8 | ok |
| prefix-map (P) | 4.18 | 0.045 [0.045, 0.048] | 0.313 [0.308, 0.321] | 4.2 | 270.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 773.53 | 21.15 | skarve | 10 | 10 | 249.36 |
| skarve-skv | 773.53 | 21.15 | prefix-direct | 49 | none | -549.63 |
| prefix-map | 617.16 | 285.43 | skarve | 8 | 8 | 525.22 |
| prefix-map | 617.16 | 285.43 | prefix-direct | 25 | none | -273.77 |

### cri_thirty · San José · 30 km radius · 1 CPU

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 90.28 | — | 6.798 [6.759, 6.838] | 90.2 | 51.3 | ok |
| skarve-skv (P) | 13.28 | 0.147 [0.146, 0.148] | — | 13.2 | 25.5 | ok |
| exact-feature | 67.81 | 0.751 [0.746, 0.770] | 5.114 [5.076, 5.164] | 67.7 | 125.2 | ok |
| exact-raster | 201.97 | 2.230 [2.215, 2.247] | 15.205 [15.009, 15.335] | 202.0 | 346.8 | ok |
| gdal-feature | 66.49 | 0.734 [0.712, 0.766] | 4.976 [4.814, 5.187] | 66.2 | 128.6 | ok |
| gdal-raster | 183.46 | 2.028 [2.005, 2.042] | 13.844 [13.696, 13.900] | 183.4 | 288.7 | ok |
| terrio | 47.44 | 0.525 [0.521, 0.527] | 3.575 [3.557, 3.605] | 47.4 | 133.1 | ok |
| cogzilla | 95.52 | 1.059 [1.054, 1.080] | 7.226 [7.171, 7.343] | 95.4 | 342.4 | ok |
| prefix-direct | 66.42 | 0.736 [0.730, 0.740] | 5.016 [4.950, 5.044] | 66.2 | 296.3 | ok |
| prefix-map (P) | 4.25 | 0.047 [0.046, 0.048] | 0.318 [0.315, 0.327] | 4.2 | 270.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,252.02 | 21.15 | skarve | 17 | none | -252.75 |
| skarve-skv | 1,252.02 | 21.15 | terrio | 37 | none | -799.61 |
| prefix-map | 612.63 | 285.43 | skarve | 8 | 8 | 504.88 |
| prefix-map | 612.63 | 285.43 | terrio | 15 | none | -41.99 |
| prefix-map | 612.63 | 285.43 | prefix-direct | 10 | 10 | 197.02 |

### cri_stores · San José · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 61.37 | — | 2.837 [2.727, 3.012] | 132.3 | 99.1 | ok |
| skarve-skv (P) | 22.25 | 0.353 [0.332, 0.367] | — | 58.6 | 33.5 | ok |
| exact-feature | 137.15 | 2.234 [2.196, 2.247] | 6.303 [5.703, 6.421] | 137.8 | 142.3 | ok |
| exact-raster | 146.13 | 2.314 [2.232, 2.399] | 6.415 [6.299, 6.953] | 315.2 | 445.6 | ok |
| gdal-feature | 108.66 | 1.774 [1.680, 1.785] | 5.000 [4.511, 5.342] | 109.7 | 158.8 | ok |
| gdal-raster | 136.64 | 2.231 [2.099, 2.263] | 6.215 [5.593, 6.455] | 279.0 | 313.8 | ok |
| terrio | 62.36 | 1.017 [0.992, 1.023] | 2.870 [2.634, 2.943] | 121.6 | 136.7 | ok |
| cogzilla | 271.15 | 4.417 [4.005, 4.447] | 12.187 [11.402, 12.556] | 271.5 | 287.0 | ok |
| prefix-direct | 47.47 | 0.773 [0.756, 0.780] | 2.173 [1.997, 2.320] | 66.7 | 326.6 | ok |
| prefix-map (P) | 24.51 | 0.394 [0.365, 0.403] | 1.104 [1.041, 1.149] | 24.5 | 288.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 773.53 | 21.15 | skarve | 20 | none | -233.71 |
| skarve-skv | 773.53 | 21.15 | prefix-direct | 31 | none | -431.52 |
| prefix-map | 617.16 | 285.43 | skarve | 17 | none | -101.84 |
| prefix-map | 617.16 | 285.43 | prefix-direct | 27 | none | -299.65 |

### cri_stores · San José · 256 overlapping 3 km zones · 1 CPU

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 128.56 | — | 2.887 [2.803, 2.933] | 128.5 | 62.0 | ok |
| skarve-skv (P) | 45.00 | 0.346 [0.341, 0.357] | — | 45.0 | 34.9 | ok |
| exact-feature | 133.26 | 1.039 [1.029, 1.112] | 3.018 [2.930, 3.197] | 133.2 | 124.5 | ok |
| exact-raster | 263.87 | 2.046 [2.020, 2.069] | 5.902 [5.803, 5.982] | 263.8 | 338.6 | ok |
| gdal-feature | 119.08 | 0.923 [0.916, 0.932] | 2.662 [2.626, 2.701] | 119.0 | 124.6 | ok |
| gdal-raster | 234.55 | 1.822 [1.800, 1.850] | 5.243 [5.185, 5.323] | 234.5 | 287.0 | ok |
| terrio | 85.50 | 0.665 [0.654, 0.676] | 1.908 [1.883, 1.956] | 85.4 | 135.3 | ok |
| cogzilla | 270.34 | 2.099 [2.064, 2.111] | 6.036 [5.952, 6.136] | 270.3 | 287.7 | ok |
| prefix-direct | 69.79 | 0.541 [0.533, 0.546] | 1.552 [1.542, 1.592] | 69.7 | 295.1 | ok |
| prefix-map (P) | 24.11 | 0.186 [0.181, 0.189] | 0.536 [0.514, 0.545] | 24.1 | 288.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,252.02 | 21.15 | skarve | 15 | none | -155.39 |
| skarve-skv | 1,252.02 | 21.15 | prefix-direct | 51 | none | -928.35 |
| prefix-map | 612.63 | 285.43 | skarve | 6 | 6 | 757.04 |
| prefix-map | 612.63 | 285.43 | prefix-direct | 14 | none | -15.91 |

### lka_three · Kandy · 3 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.11 | — | 11.031 [10.711, 11.306] | 41.5 | 44.0 | ok |
| skarve-skv (P) | 3.70 | 0.091 [0.088, 0.093] | — | 4.1 | 24.6 | ok |
| exact-feature | 21.66 | 0.528 [0.481, 0.616] | 5.889 [5.350, 6.964] | 37.4 | 127.8 | ok |
| exact-raster | 53.80 | 1.307 [1.267, 1.500] | 14.495 [14.247, 16.194] | 185.7 | 199.9 | ok |
| gdal-feature | 20.08 | 0.494 [0.484, 0.727] | 5.492 [5.398, 8.295] | 36.1 | 122.3 | ok |
| gdal-raster | 103.35 | 2.525 [2.458, 2.901] | 28.021 [27.516, 31.802] | 287.9 | 351.1 | ok |
| terrio | 33.74 | 0.821 [0.799, 0.866] | 9.244 [9.026, 9.541] | 36.1 | 105.3 | ok |
| cogzilla | 32.30 | 0.796 [0.769, 1.320] | 8.710 [8.412, 14.138] | 58.2 | 289.6 | ok |
| prefix-direct | 20.21 | 0.494 [0.485, 0.641] | 5.508 [5.415, 6.533] | 35.5 | 278.3 | ok |
| prefix-map (P) | 3.90 | 0.095 [0.093, 0.096] | 1.051 [1.022, 1.075] | 3.9 | 246.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 608.13 | 26.58 | skarve | 17 | none | -123.67 |
| skarve-skv | 608.13 | 26.58 | gdal-feature | 38 | none | -354.74 |
| prefix-map | 285.56 | 95.99 | skarve | 8 | 8 | 196.56 |
| prefix-map | 285.56 | 95.99 | gdal-feature | 18 | none | -34.51 |
| prefix-map | 285.56 | 95.99 | prefix-direct | 18 | none | -46.60 |

### lka_three · Kandy · 3 km radius · 1 CPU

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.72 | — | 10.665 [10.225, 11.225] | 38.7 | 44.3 | ok |
| skarve-skv (P) | 3.59 | 0.094 [0.089, 0.098] | — | 3.6 | 25.1 | ok |
| exact-feature | 44.84 | 1.157 [1.143, 1.211] | 12.438 [12.196, 12.921] | 44.8 | 111.7 | ok |
| exact-raster | 150.84 | 3.905 [3.817, 4.082] | 41.965 [41.141, 42.777] | 150.8 | 217.2 | ok |
| gdal-feature | 45.12 | 1.177 [1.140, 1.216] | 12.584 [12.372, 12.946] | 45.1 | 111.2 | ok |
| gdal-raster | 237.43 | 6.116 [5.955, 6.321] | 66.009 [62.650, 66.964] | 237.4 | 314.7 | ok |
| terrio | 33.20 | 0.854 [0.838, 0.910] | 9.371 [9.081, 9.679] | 33.2 | 104.3 | ok |
| cogzilla | 56.65 | 1.479 [1.408, 1.537] | 15.541 [14.771, 16.572] | 56.5 | 283.7 | ok |
| prefix-direct | 44.39 | 1.140 [1.074, 1.187] | 12.137 [11.705, 12.296] | 44.4 | 278.2 | ok |
| prefix-map (P) | 3.96 | 0.106 [0.101, 0.128] | 1.114 [1.065, 1.460] | 3.9 | 246.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,123.38 | 26.58 | skarve | 32 | none | -671.86 |
| skarve-skv | 1,123.38 | 26.58 | terrio | 38 | none | -734.33 |
| prefix-map | 286.02 | 95.99 | skarve | 9 | 9 | 156.68 |
| prefix-map | 286.02 | 95.99 | terrio | 10 | 10 | 94.21 |
| prefix-map | 286.02 | 95.99 | prefix-direct | 8 | 8 | 223.44 |

### lka_thirty · Kandy · 30 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.85 | — | 4.451 [4.387, 4.491] | 58.2 | 44.0 | ok |
| skarve-skv (P) | 13.01 | 0.225 [0.223, 0.228] | — | 13.4 | 24.9 | ok |
| exact-feature | 28.65 | 0.495 [0.492, 0.505] | 2.209 [2.187, 2.244] | 44.6 | 120.5 | ok |
| exact-raster | 61.50 | 1.065 [1.047, 1.083] | 4.716 [4.665, 4.832] | 194.6 | 197.6 | ok |
| gdal-feature | 27.47 | 0.476 [0.473, 0.478] | 2.104 [2.097, 2.148] | 43.7 | 127.1 | ok |
| gdal-raster | 109.10 | 1.890 [1.858, 1.910] | 8.386 [8.203, 8.535] | 295.4 | 336.0 | ok |
| terrio | 39.07 | 0.678 [0.655, 0.687] | 2.979 [2.905, 3.064] | 43.4 | 110.5 | ok |
| cogzilla | 72.45 | 1.253 [1.245, 1.295] | 5.577 [5.513, 5.609] | 98.2 | 315.8 | ok |
| prefix-direct | 28.16 | 0.488 [0.484, 0.512] | 2.174 [2.139, 2.285] | 44.2 | 299.8 | ok |
| prefix-map (P) | 4.10 | 0.071 [0.071, 0.072] | 0.317 [0.313, 0.319] | 4.1 | 258.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 608.13 | 26.58 | skarve | 14 | none | -27.40 |
| skarve-skv | 608.13 | 26.58 | gdal-feature | 43 | none | -404.77 |
| prefix-map | 285.56 | 95.99 | skarve | 6 | 6 | 409.77 |
| prefix-map | 285.56 | 95.99 | gdal-feature | 13 | 12 | 32.40 |
| prefix-map | 285.56 | 95.99 | prefix-direct | 12 | 12 | 34.33 |

### lka_thirty · Kandy · 30 km radius · 1 CPU

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.61 | — | 4.321 [4.251, 4.371] | 55.6 | 44.5 | ok |
| skarve-skv (P) | 12.81 | 0.231 [0.229, 0.235] | — | 12.8 | 25.4 | ok |
| exact-feature | 54.02 | 0.974 [0.963, 1.000] | 4.211 [4.163, 4.286] | 53.9 | 118.5 | ok |
| exact-raster | 153.73 | 2.789 [2.750, 2.811] | 11.966 [11.816, 12.177] | 153.3 | 216.6 | ok |
| gdal-feature | 52.70 | 0.946 [0.939, 0.962] | 4.091 [4.058, 4.161] | 52.7 | 121.5 | ok |
| gdal-raster | 227.20 | 4.090 [4.067, 4.143] | 17.702 [17.574, 17.868] | 227.1 | 318.4 | ok |
| terrio | 39.20 | 0.700 [0.688, 0.728] | 3.062 [2.975, 3.111] | 38.9 | 110.4 | ok |
| cogzilla | 93.05 | 1.710 [1.615, 1.740] | 7.287 [6.980, 7.503] | 93.0 | 314.9 | ok |
| prefix-direct | 50.11 | 0.904 [0.900, 0.906] | 3.903 [3.856, 3.947] | 50.1 | 283.7 | ok |
| prefix-map (P) | 4.10 | 0.074 [0.073, 0.076] | 0.320 [0.318, 0.324] | 4.1 | 258.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,123.38 | 26.58 | skarve | 27 | none | -570.10 |
| skarve-skv | 1,123.38 | 26.58 | terrio | 43 | none | -781.47 |
| prefix-map | 286.02 | 95.99 | skarve | 6 | 6 | 380.71 |
| prefix-map | 286.02 | 95.99 | terrio | 9 | 9 | 169.34 |
| prefix-map | 286.02 | 95.99 | prefix-direct | 7 | 7 | 311.34 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.18 | — | 3.265 [2.948, 3.409] | 112.9 | 79.6 | ok |
| skarve-skv (P) | 22.25 | 0.306 [0.293, 0.339] | — | 61.5 | 34.8 | ok |
| exact-feature | 133.54 | 1.826 [1.747, 1.877] | 6.010 [5.922, 6.053] | 134.3 | 123.7 | ok |
| exact-raster | 127.71 | 1.753 [1.685, 1.785] | 5.719 [5.639, 5.779] | 261.2 | 201.3 | ok |
| gdal-feature | 103.80 | 1.427 [1.363, 1.777] | 4.678 [4.627, 4.788] | 104.6 | 123.3 | ok |
| gdal-raster | 155.99 | 2.118 [2.054, 2.185] | 7.006 [6.920, 7.154] | 341.7 | 343.0 | ok |
| terrio | 51.47 | 0.694 [0.673, 0.756] | 2.314 [2.260, 2.350] | 108.9 | 108.5 | ok |
| cogzilla | 250.76 | 3.427 [3.361, 3.495] | 11.271 [11.105, 11.449] | 251.0 | 273.6 | ok |
| prefix-direct | 39.52 | 0.538 [0.524, 0.557] | 1.783 [1.754, 1.793] | 54.8 | 308.0 | ok |
| prefix-map (P) | 24.37 | 0.335 [0.321, 0.343] | 1.097 [1.053, 1.111] | 24.4 | 280.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 608.13 | 26.58 | skarve | 12 | 13 | 8.80 |
| skarve-skv | 608.13 | 26.58 | prefix-direct | 36 | none | -382.14 |
| prefix-map | 285.56 | 95.99 | skarve | 6 | 7 | 307.48 |
| prefix-map | 285.56 | 95.99 | prefix-direct | 19 | none | -83.46 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 1 CPU

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 84.66 | — | 1.713 [1.695, 1.736] | 84.6 | 51.3 | ok |
| skarve-skv (P) | 49.40 | 0.584 [0.576, 0.590] | — | 49.4 | 33.4 | ok |
| exact-feature | 121.65 | 1.433 [1.420, 1.537] | 2.474 [2.438, 2.632] | 121.2 | 107.9 | ok |
| exact-raster | 224.20 | 2.641 [2.622, 2.683] | 4.550 [4.462, 4.582] | 223.5 | 217.9 | ok |
| gdal-feature | 99.65 | 1.177 [1.170, 1.190] | 2.021 [1.998, 2.040] | 99.6 | 107.6 | ok |
| gdal-raster | 284.68 | 3.363 [3.343, 3.377] | 5.762 [5.706, 5.820] | 284.6 | 316.3 | ok |
| terrio | 74.23 | 0.879 [0.859, 0.895] | 1.515 [1.477, 1.531] | 74.2 | 107.1 | ok |
| cogzilla | 252.91 | 2.992 [2.948, 3.026] | 5.140 [5.063, 5.192] | 252.9 | 275.3 | ok |
| prefix-direct | 57.51 | 0.676 [0.671, 0.691] | 1.168 [1.156, 1.197] | 57.4 | 287.5 | ok |
| prefix-map (P) | 24.11 | 0.285 [0.273, 0.288] | 0.487 [0.480, 0.494] | 24.0 | 280.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,123.38 | 26.58 | skarve | 32 | none | -663.63 |
| skarve-skv | 1,123.38 | 26.58 | prefix-direct | 139 | none | -1,012.99 |
| prefix-map | 286.02 | 95.99 | skarve | 5 | 5 | 502.93 |
| prefix-map | 286.02 | 95.99 | prefix-direct | 9 | 9 | 153.56 |

### mwi_three · Lilongwe · 3 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.32 | — | 10.568 [10.236, 11.376] | 30.7 | 35.8 | ok |
| skarve-skv (P) | 2.88 | 0.095 [0.088, 0.098] | — | 3.3 | 24.8 | ok |
| exact-feature | 18.36 | 0.606 [0.602, 0.608] | 6.399 [6.218, 6.828] | 18.4 | 103.2 | ok |
| exact-raster | 86.83 | 2.863 [2.757, 3.073] | 31.034 [28.217, 35.107] | 301.4 | 409.5 | ok |
| gdal-feature | 18.38 | 0.607 [0.603, 0.610] | 6.383 [6.179, 6.883] | 18.4 | 102.9 | ok |
| gdal-raster | 86.22 | 2.843 [2.762, 2.950] | 29.993 [28.460, 33.622] | 212.9 | 328.7 | ok |
| terrio | 17.43 | 0.573 [0.570, 0.577] | 6.053 [5.899, 6.531] | 19.4 | 90.1 | ok |
| cogzilla | 23.86 | 0.788 [0.780, 0.799] | 8.263 [8.060, 9.177] | 24.2 | 261.4 | ok |
| prefix-direct | 18.41 | 0.608 [0.605, 0.610] | 6.388 [6.218, 6.926] | 18.4 | 269.4 | ok |
| prefix-map (P) | 3.98 | 0.132 [0.129, 0.135] | 1.399 [1.348, 1.474] | 4.0 | 246.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,052.08 | 36.79 | skarve | 39 | none | -690.27 |
| skarve-skv | 1,052.08 | 36.79 | terrio | 73 | none | -859.94 |
| prefix-map | 655.83 | 276.70 | skarve | 25 | none | -308.78 |
| prefix-map | 655.83 | 276.70 | terrio | 49 | none | -478.44 |
| prefix-map | 655.83 | 276.70 | prefix-direct | 46 | none | -463.05 |

### mwi_three · Lilongwe · 3 km radius · 1 CPU

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 30.26 | — | 10.751 [10.564, 12.021] | 30.2 | 47.7 | ok |
| skarve-skv (P) | 2.80 | 0.093 [0.083, 0.095] | — | 2.8 | 25.4 | ok |
| exact-feature | 18.49 | 0.609 [0.603, 0.614] | 6.602 [6.526, 7.323] | 18.4 | 103.1 | ok |
| exact-raster | 249.85 | 8.249 [8.168, 8.320] | 89.402 [86.899, 95.485] | 249.8 | 352.2 | ok |
| gdal-feature | 18.56 | 0.613 [0.608, 0.622] | 6.695 [6.457, 7.295] | 18.5 | 102.7 | ok |
| gdal-raster | 192.10 | 6.337 [6.124, 6.586] | 68.944 [67.389, 75.524] | 192.1 | 304.2 | ok |
| terrio | 16.73 | 0.552 [0.548, 0.576] | 6.033 [5.903, 6.591] | 16.7 | 91.6 | ok |
| cogzilla | 24.58 | 0.815 [0.804, 0.833] | 8.860 [8.608, 9.742] | 24.5 | 261.6 | ok |
| prefix-direct | 18.50 | 0.613 [0.605, 0.627] | 6.669 [6.544, 7.329] | 18.4 | 269.4 | ok |
| prefix-map (P) | 4.17 | 0.133 [0.129, 0.139] | 1.467 [1.415, 1.615] | 4.1 | 246.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,767.43 | 36.79 | skarve | 65 | none | -1,401.26 |
| skarve-skv | 1,767.43 | 36.79 | terrio | 127 | none | -1,581.72 |
| prefix-map | 652.92 | 276.70 | skarve | 26 | none | -304.44 |
| prefix-map | 652.92 | 276.70 | terrio | 53 | none | -484.91 |
| prefix-map | 652.92 | 276.70 | prefix-direct | 46 | none | -459.92 |

### mwi_thirty · Lilongwe · 30 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.58 | — | 4.555 [4.476, 4.673] | 57.0 | 47.8 | ok |
| skarve-skv (P) | 12.41 | 0.220 [0.214, 0.223] | — | 12.8 | 25.0 | ok |
| exact-feature | 28.42 | 0.505 [0.498, 0.535] | 2.298 [2.284, 2.436] | 43.8 | 127.1 | ok |
| exact-raster | 98.98 | 1.736 [1.643, 1.938] | 8.235 [7.545, 8.696] | 319.3 | 423.7 | ok |
| gdal-feature | 27.15 | 0.481 [0.477, 0.484] | 2.195 [2.168, 2.276] | 42.5 | 126.1 | ok |
| gdal-raster | 94.07 | 1.658 [1.628, 1.782] | 7.605 [7.510, 8.167] | 223.8 | 334.5 | ok |
| terrio | 38.80 | 0.684 [0.672, 0.709] | 3.142 [3.096, 3.212] | 43.4 | 119.4 | ok |
| cogzilla | 72.72 | 1.284 [1.256, 1.308] | 5.804 [5.702, 5.997] | 98.1 | 352.0 | ok |
| prefix-direct | 22.94 | 0.407 [0.402, 0.409] | 1.860 [1.826, 1.909] | 37.4 | 293.9 | ok |
| prefix-map (P) | 4.33 | 0.076 [0.074, 0.078] | 0.346 [0.335, 0.357] | 4.3 | 264.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,052.08 | 36.79 | skarve | 24 | none | -479.59 |
| skarve-skv | 1,052.08 | 36.79 | prefix-direct | 100 | none | -908.28 |
| prefix-map | 655.83 | 276.70 | skarve | 13 | 13 | 21.85 |
| prefix-map | 655.83 | 276.70 | prefix-direct | 36 | none | -406.83 |

### mwi_thirty · Lilongwe · 30 km radius · 1 CPU

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.87 | — | 4.367 [4.310, 4.424] | 53.9 | 48.0 | ok |
| skarve-skv (P) | 12.28 | 0.229 [0.226, 0.232] | — | 12.3 | 25.3 | ok |
| exact-feature | 54.68 | 1.017 [1.008, 1.044] | 4.496 [4.424, 4.512] | 54.6 | 122.1 | ok |
| exact-raster | 246.67 | 4.584 [4.535, 4.746] | 20.115 [19.746, 20.637] | 246.3 | 346.9 | ok |
| gdal-feature | 49.51 | 0.919 [0.915, 0.950] | 4.048 [3.990, 4.079] | 49.4 | 118.1 | ok |
| gdal-raster | 196.83 | 3.638 [3.606, 3.733] | 16.167 [15.719, 16.411] | 196.8 | 336.9 | ok |
| terrio | 38.69 | 0.717 [0.706, 0.743] | 3.145 [3.118, 3.241] | 38.6 | 120.3 | ok |
| cogzilla | 94.47 | 1.753 [1.675, 1.827] | 7.629 [7.278, 7.855] | 94.4 | 322.3 | ok |
| prefix-direct | 52.22 | 0.968 [0.965, 0.980] | 4.255 [4.205, 4.298] | 52.2 | 290.4 | ok |
| prefix-map (P) | 4.18 | 0.078 [0.077, 0.079] | 0.342 [0.335, 0.347] | 4.2 | 264.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,767.43 | 36.79 | skarve | 43 | none | -1,230.40 |
| skarve-skv | 1,767.43 | 36.79 | terrio | 67 | none | -1,420.72 |
| prefix-map | 652.92 | 276.70 | skarve | 14 | none | -10.55 |
| prefix-map | 652.92 | 276.70 | terrio | 19 | none | -200.88 |
| prefix-map | 652.92 | 276.70 | prefix-direct | 14 | none | -27.41 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.00 | — | 3.129 [2.427, 3.282] | 127.1 | 91.0 | ok |
| skarve-skv (P) | 21.69 | 0.320 [0.305, 0.412] | — | 60.1 | 34.4 | ok |
| exact-feature | 125.50 | 1.901 [1.771, 2.400] | 5.850 [5.609, 5.936] | 126.3 | 129.1 | ok |
| exact-raster | 161.91 | 2.460 [2.324, 3.168] | 7.584 [7.301, 7.955] | 387.7 | 403.9 | ok |
| gdal-feature | 97.47 | 1.488 [1.377, 1.846] | 4.548 [4.397, 4.623] | 98.5 | 141.0 | ok |
| gdal-raster | 140.76 | 2.091 [1.994, 2.720] | 6.529 [6.413, 6.684] | 270.0 | 329.9 | ok |
| terrio | 52.04 | 0.785 [0.738, 0.972] | 2.392 [2.250, 2.492] | 111.9 | 124.3 | ok |
| cogzilla | 260.72 | 3.817 [3.643, 4.846] | 11.898 [11.662, 12.205] | 261.1 | 274.8 | ok |
| prefix-direct | 39.11 | 0.612 [0.553, 0.728] | 1.807 [1.738, 1.964] | 53.5 | 316.8 | ok |
| prefix-map (P) | 24.62 | 0.367 [0.347, 0.465] | 1.124 [1.112, 1.201] | 24.6 | 284.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,052.08 | 36.79 | skarve | 24 | none | -511.09 |
| skarve-skv | 1,052.08 | 36.79 | prefix-direct | 61 | none | -811.29 |
| prefix-map | 655.83 | 276.70 | skarve | 16 | none | -152.44 |
| prefix-map | 655.83 | 276.70 | prefix-direct | 46 | none | -452.63 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 1 CPU

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.93 | — | 1.767 [1.754, 1.804] | 82.9 | 55.6 | ok |
| skarve-skv (P) | 46.93 | 0.566 [0.554, 0.570] | — | 46.9 | 31.9 | ok |
| exact-feature | 121.57 | 1.465 [1.440, 1.487] | 2.598 [2.585, 2.643] | 121.5 | 112.1 | ok |
| exact-raster | 322.49 | 3.885 [3.821, 3.907] | 6.871 [6.801, 6.908] | 322.4 | 354.7 | ok |
| gdal-feature | 102.45 | 1.238 [1.208, 1.247] | 2.185 [2.166, 2.212] | 102.4 | 112.0 | ok |
| gdal-raster | 246.79 | 2.970 [2.914, 2.988] | 5.249 [5.233, 5.279] | 246.7 | 305.8 | ok |
| terrio | 75.58 | 0.910 [0.892, 0.923] | 1.607 [1.597, 1.631] | 75.6 | 120.9 | ok |
| cogzilla | 259.96 | 3.118 [3.072, 3.162] | 5.509 [5.461, 5.578] | 259.8 | 276.4 | ok |
| prefix-direct | 55.66 | 0.672 [0.656, 0.678] | 1.186 [1.173, 1.195] | 55.7 | 288.6 | ok |
| prefix-map (P) | 24.82 | 0.297 [0.292, 0.310] | 0.524 [0.514, 0.540] | 24.8 | 284.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,767.43 | 36.79 | skarve | 50 | none | -1,299.16 |
| skarve-skv | 1,767.43 | 36.79 | prefix-direct | 203 | none | -1,655.17 |
| prefix-map | 652.92 | 276.70 | skarve | 12 | 12 | 105.16 |
| prefix-map | 652.92 | 276.70 | prefix-direct | 22 | none | -250.86 |

## WorldPop strips and paid tile conversion · [gha-52371896197-161989977825](https://github.com/FlorentCf/skarve/actions/runs/52371896197/job/161989977825)

Engine 3071aa403975049a5a64cbc714c989d969875615 • AMD EPYC 9V74 80-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

The original TIFF is the common starting file. The -cog suffix denotes the costed conversion to a lossless tiled COG. SKV is also compiled from the original file.

### cri_three · San José · 3 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 79.47 | — | 16.825 [16.651, 17.151] | 17.263 [16.445, 17.416] | 79.9 | 51.0 | ok |
| skarve-skv (P) | 4.72 | 0.059 [0.058, 0.060] | — | 1.026 [0.987, 1.036] | 5.1 | 24.9 | ok |
| exact-feature | 23.39 | 0.295 [0.294, 0.322] | 5.003 [4.935, 5.523] | 5.093 [4.963, 5.672] | 41.1 | 130.7 | ok |
| exact-raster | 55.24 | 0.695 [0.668, 0.771] | 11.690 [11.213, 13.233] | 12.040 [11.322, 13.589] | 193.6 | 454.5 | ok |
| gdal-feature | 23.56 | 0.297 [0.292, 0.304] | 5.034 [4.934, 5.233] | 5.134 [5.001, 5.332] | 41.4 | 130.5 | ok |
| gdal-raster | 70.25 | 0.893 [0.874, 0.910] | 15.023 [14.710, 15.324] | 15.427 [14.528, 15.692] | 190.5 | 312.8 | ok |
| terrio | 36.54 | 0.459 [0.455, 0.466] | 7.853 [7.617, 7.927] | 7.959 [7.777, 8.130] | 38.7 | 127.2 | ok |
| cogzilla | 27.79 | 0.350 [0.345, 0.434] | 5.984 [5.777, 7.254] | 6.105 [5.916, 7.326] | 48.4 | 363.7 | ok |
| prefix-direct | 23.31 | 0.294 [0.289, 0.327] | 4.943 [4.852, 5.582] | 5.086 [4.904, 5.674] | 39.8 | 297.8 | ok |
| prefix-map (P) | 3.93 | 0.049 [0.048, 0.051] | 0.828 [0.801, 0.866] | 0.858 [0.811, 0.889] | 3.9 | 247.7 | ok |
| skarve-cog (P) | 4.60 | 0.058 [0.057, 0.061] | 0.975 [0.965, 1.013] | — | 5.0 | 25.2 | ok |
| exact-feature-cog (P) | 4.33 | 0.054 [0.054, 0.058] | 0.920 [0.895, 0.935] | 0.953 [0.910, 0.960] | 6.7 | 95.2 | ok |
| exact-raster-cog (P) | 61.43 | 0.771 [0.749, 0.780] | 12.910 [12.553, 13.374] | 13.083 [12.398, 13.696] | 209.1 | 331.8 | ok |
| gdal-feature-cog (P) | 4.83 | 0.061 [0.056, 0.063] | 1.030 [0.938, 1.057] | 1.028 [0.961, 1.059] | 6.7 | 94.6 | ok |
| gdal-raster-cog (P) | 73.93 | 0.933 [0.919, 0.960] | 15.862 [15.375, 16.121] | 16.110 [15.735, 16.531] | 213.8 | 304.2 | ok |
| terrio-cog (P) | 3.96 | 0.050 [0.046, 0.053] | 0.853 [0.761, 0.901] | 0.847 [0.797, 0.886] | 7.4 | 70.6 | ok |
| cogzilla-cog (P) | 5.46 | 0.069 [0.065, 0.075] | 1.145 [1.095, 1.289] | 1.176 [1.118, 1.286] | 8.0 | 247.7 | ok |
| prefix-direct-cog (P) | 5.48 | 0.069 [0.065, 0.075] | 1.136 [1.111, 1.262] | 1.181 [1.131, 1.269] | 7.5 | 262.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 717.49 | 21.15 | skarve | 10 | 10 | 251.13 |
| skarve-skv | 717.49 | 21.15 | prefix-direct | 39 | none | -459.13 |
| prefix-map | 541.91 | 285.43 | skarve | 8 | 8 | 436.61 |
| prefix-map | 541.91 | 285.43 | prefix-direct | 28 | none | -273.65 |
| skarve-cog | 393.61 | 20.56 | skarve | 6 | 6 | 575.91 |
| skarve-cog | 393.61 | 20.56 | prefix-direct | 22 | none | -134.35 |
| exact-feature-cog | 393.61 | 20.56 | skarve | 6 | 6 | 579.61 |
| exact-feature-cog | 393.61 | 20.56 | prefix-direct | 21 | none | -130.65 |
| exact-feature-cog | 393.61 | 20.56 | exact-feature | 21 | none | -121.89 |
| exact-raster-cog | 393.61 | 20.56 | skarve | 22 | none | -152.95 |
| exact-raster-cog | 393.61 | 20.56 | prefix-direct | no finite | none | -863.21 |
| exact-raster-cog | 393.61 | 20.56 | exact-raster | no finite | none | -432.53 |
| gdal-feature-cog | 393.61 | 20.56 | skarve | 6 | 6 | 574.87 |
| gdal-feature-cog | 393.61 | 20.56 | prefix-direct | 22 | none | -135.38 |
| gdal-feature-cog | 393.61 | 20.56 | gdal-feature | 22 | none | -136.15 |
| gdal-raster-cog | 393.61 | 20.56 | skarve | 72 | none | -329.89 |
| gdal-raster-cog | 393.61 | 20.56 | prefix-direct | no finite | none | -1,040.15 |
| gdal-raster-cog | 393.61 | 20.56 | gdal-raster | no finite | none | -433.92 |
| terrio-cog | 393.61 | 20.56 | skarve | 6 | 6 | 585.35 |
| terrio-cog | 393.61 | 20.56 | prefix-direct | 21 | none | -124.90 |
| terrio-cog | 393.61 | 20.56 | terrio | 13 | 12 | 39.84 |
| cogzilla-cog | 393.61 | 20.56 | skarve | 6 | 6 | 563.95 |
| cogzilla-cog | 393.61 | 20.56 | prefix-direct | 23 | none | -146.31 |
| cogzilla-cog | 393.61 | 20.56 | cogzilla | 18 | none | -73.24 |
| prefix-direct-cog | 393.61 | 20.56 | skarve | 6 | 6 | 563.78 |
| prefix-direct-cog | 393.61 | 20.56 | prefix-direct | 23 | none | -146.48 |

### cri_thirty · San José · 30 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 81.05 | — | 7.165 [7.130, 7.212] | 6.912 [6.851, 6.987] | 81.5 | 51.1 | ok |
| skarve-skv (P) | 11.29 | 0.140 [0.139, 0.140] | — | 0.962 [0.957, 0.982] | 11.7 | 25.1 | ok |
| exact-feature | 30.41 | 0.376 [0.371, 0.400] | 2.694 [2.657, 2.880] | 2.611 [2.583, 2.733] | 48.3 | 141.7 | ok |
| exact-raster | 64.69 | 0.800 [0.759, 0.866] | 5.726 [5.439, 6.221] | 5.423 [5.235, 5.984] | 208.8 | 473.8 | ok |
| gdal-feature | 29.63 | 0.365 [0.362, 0.370] | 2.625 [2.598, 2.650] | 2.535 [2.509, 2.591] | 47.8 | 144.6 | ok |
| gdal-raster | 77.03 | 0.952 [0.940, 0.994] | 6.806 [6.708, 7.116] | 6.635 [6.528, 6.878] | 201.1 | 323.6 | ok |
| terrio | 40.90 | 0.505 [0.497, 0.518] | 3.629 [3.551, 3.729] | 3.492 [3.462, 3.687] | 44.2 | 132.7 | ok |
| cogzilla | 65.43 | 0.806 [0.785, 0.856] | 5.826 [5.619, 6.156] | 5.571 [5.434, 6.085] | 85.1 | 388.9 | ok |
| prefix-direct | 25.98 | 0.322 [0.317, 0.325] | 2.313 [2.269, 2.340] | 2.229 [2.191, 2.287] | 42.7 | 310.0 | ok |
| prefix-map (P) | 3.94 | 0.049 [0.048, 0.050] | 0.349 [0.344, 0.357] | 0.338 [0.332, 0.345] | 3.9 | 271.7 | ok |
| skarve-cog (P) | 11.67 | 0.145 [0.143, 0.146] | 1.039 [1.018, 1.045] | — | 12.0 | 27.5 | ok |
| exact-feature-cog (P) | 14.03 | 0.173 [0.170, 0.179] | 1.246 [1.223, 1.300] | 1.211 [1.175, 1.244] | 22.9 | 107.5 | ok |
| exact-raster-cog (P) | 66.95 | 0.835 [0.791, 0.853] | 5.955 [5.668, 6.157] | 5.701 [5.508, 5.893] | 212.2 | 339.7 | ok |
| gdal-feature-cog (P) | 13.40 | 0.165 [0.161, 0.168] | 1.187 [1.145, 1.202] | 1.140 [1.120, 1.180] | 23.0 | 111.7 | ok |
| gdal-raster-cog (P) | 81.60 | 1.008 [0.990, 1.033] | 7.249 [7.081, 7.361] | 6.979 [6.904, 7.231] | 222.8 | 310.8 | ok |
| terrio-cog (P) | 10.95 | 0.136 [0.133, 0.137] | 0.972 [0.928, 0.978] | 0.934 [0.911, 0.960] | 20.3 | 80.6 | ok |
| cogzilla-cog (P) | 43.93 | 0.542 [0.521, 0.565] | 3.884 [3.730, 4.067] | 3.738 [3.663, 3.968] | 52.8 | 288.4 | ok |
| prefix-direct-cog (P) | 15.66 | 0.193 [0.190, 0.204] | 1.378 [1.359, 1.462] | 1.347 [1.305, 1.407] | 27.8 | 280.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 717.49 | 21.15 | skarve | 11 | 11 | 185.39 |
| skarve-skv | 717.49 | 21.15 | prefix-direct | 49 | none | -510.45 |
| prefix-map | 541.91 | 285.43 | skarve | 8 | 8 | 456.80 |
| prefix-map | 541.91 | 285.43 | prefix-direct | 25 | none | -239.03 |
| skarve-cog | 393.61 | 20.56 | skarve | 6 | 6 | 504.34 |
| skarve-cog | 393.61 | 20.56 | prefix-direct | 28 | none | -191.50 |
| exact-feature-cog | 393.61 | 20.56 | skarve | 6 | 6 | 471.35 |
| exact-feature-cog | 393.61 | 20.56 | prefix-direct | 33 | none | -224.48 |
| exact-feature-cog | 393.61 | 20.56 | exact-feature | 25 | none | -171.35 |
| exact-raster-cog | 393.61 | 20.56 | skarve | 28 | none | -211.69 |
| exact-raster-cog | 393.61 | 20.56 | prefix-direct | no finite | none | -907.52 |
| exact-raster-cog | 393.61 | 20.56 | exact-raster | no finite | none | -406.45 |
| gdal-feature-cog | 393.61 | 20.56 | skarve | 6 | 6 | 479.42 |
| gdal-feature-cog | 393.61 | 20.56 | prefix-direct | 32 | none | -216.42 |
| gdal-feature-cog | 393.61 | 20.56 | gdal-feature | 25 | none | -175.24 |
| gdal-raster-cog | 393.61 | 20.56 | skarve | no finite | none | -408.02 |
| gdal-raster-cog | 393.61 | 20.56 | prefix-direct | no finite | none | -1,103.86 |
| gdal-raster-cog | 393.61 | 20.56 | gdal-raster | no finite | none | -436.18 |
| terrio-cog | 393.61 | 20.56 | skarve | 6 | 6 | 514.48 |
| terrio-cog | 393.61 | 20.56 | prefix-direct | 27 | none | -181.36 |
| terrio-cog | 393.61 | 20.56 | terrio | 14 | 13 | 21.11 |
| cogzilla-cog | 393.61 | 20.56 | skarve | 11 | 11 | 82.25 |
| cogzilla-cog | 393.61 | 20.56 | prefix-direct | no finite | none | -613.58 |
| cogzilla-cog | 393.61 | 20.56 | cogzilla | 19 | none | -106.29 |
| prefix-direct-cog | 393.61 | 20.56 | skarve | 7 | 7 | 451.67 |
| prefix-direct-cog | 393.61 | 20.56 | prefix-direct | 39 | none | -244.16 |

### cri_stores · San José · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.77 | — | 2.953 [2.892, 3.060] | 3.122 [3.069, 3.347] | 110.1 | 98.9 | ok |
| skarve-skv (P) | 17.53 | 0.339 [0.327, 0.346] | — | 1.056 [1.033, 1.092] | 47.1 | 33.7 | ok |
| exact-feature | 108.17 | 2.091 [2.002, 2.118] | 6.194 [5.978, 6.319] | 6.506 [6.453, 6.839] | 108.8 | 142.4 | ok |
| exact-raster | 115.67 | 2.242 [2.071, 2.281] | 6.596 [6.345, 6.801] | 7.000 [6.755, 7.291] | 256.6 | 424.3 | ok |
| gdal-feature | 90.81 | 1.769 [1.692, 1.786] | 5.243 [5.115, 5.377] | 5.516 [5.414, 5.925] | 91.9 | 158.7 | ok |
| gdal-raster | 114.70 | 2.228 [2.139, 2.280] | 6.585 [6.497, 6.731] | 7.006 [6.838, 7.160] | 238.2 | 317.8 | ok |
| terrio | 51.34 | 1.000 [0.947, 1.013] | 2.950 [2.879, 3.021] | 3.117 [3.072, 3.184] | 96.1 | 137.1 | ok |
| cogzilla | 222.14 | 4.273 [3.934, 4.361] | 12.764 [11.925, 12.995] | 13.389 [13.096, 13.536] | 222.5 | 287.5 | ok |
| prefix-direct | 42.44 | 0.824 [0.812, 0.842] | 2.461 [2.411, 2.496] | 2.553 [2.527, 2.711] | 59.3 | 333.7 | ok |
| prefix-map (P) | 21.74 | 0.422 [0.388, 0.437] | 1.229 [1.178, 1.299] | 1.327 [1.285, 1.354] | 21.7 | 289.6 | ok |
| skarve-cog (P) | 16.59 | 0.320 [0.299, 0.326] | 0.947 [0.916, 0.968] | — | 43.9 | 34.1 | ok |
| exact-feature-cog (P) | 76.40 | 1.480 [1.350, 1.502] | 4.351 [4.108, 4.491] | 4.620 [4.502, 4.665] | 77.8 | 98.4 | ok |
| exact-raster-cog (P) | 114.97 | 2.224 [2.040, 2.246] | 6.552 [6.117, 6.690] | 6.909 [6.755, 7.029] | 253.4 | 333.0 | ok |
| gdal-feature-cog (P) | 58.84 | 1.138 [1.038, 1.153] | 3.376 [3.164, 3.449] | 3.557 [3.474, 3.615] | 61.3 | 98.0 | ok |
| gdal-raster-cog (P) | 120.02 | 2.324 [2.130, 2.392] | 6.926 [6.470, 7.073] | 7.202 [7.138, 7.453] | 260.4 | 303.5 | ok |
| terrio-cog (P) | 19.23 | 0.372 [0.338, 0.377] | 1.108 [1.010, 1.124] | 1.170 [1.144, 1.186] | 64.8 | 82.4 | ok |
| cogzilla-cog (P) | 175.19 | 3.391 [3.080, 3.436] | 10.042 [9.499, 10.262] | 10.544 [10.349, 10.681] | 175.5 | 246.0 | ok |
| prefix-direct-cog (P) | 24.81 | 0.476 [0.428, 0.494] | 1.400 [1.321, 1.451] | 1.483 [1.432, 1.532] | 27.1 | 292.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 717.49 | 21.15 | skarve | 21 | none | -259.48 |
| skarve-skv | 717.49 | 21.15 | prefix-direct | 29 | none | -380.48 |
| prefix-map | 541.91 | 285.43 | skarve | 19 | none | -137.84 |
| prefix-map | 541.91 | 285.43 | prefix-direct | 27 | none | -258.84 |
| skarve-cog | 393.61 | 20.56 | skarve | 12 | 11 | 78.81 |
| skarve-cog | 393.61 | 20.56 | prefix-direct | 16 | none | -42.19 |
| exact-feature-cog | 393.61 | 20.56 | skarve | no finite | none | -699.27 |
| exact-feature-cog | 393.61 | 20.56 | prefix-direct | no finite | none | -820.27 |
| exact-feature-cog | 393.61 | 20.56 | exact-feature | 13 | 12 | 33.63 |
| exact-raster-cog | 393.61 | 20.56 | skarve | no finite | none | -1,196.16 |
| exact-raster-cog | 393.61 | 20.56 | prefix-direct | no finite | none | -1,317.16 |
| exact-raster-cog | 393.61 | 20.56 | exact-raster | 567 | none | -368.11 |
| gdal-feature-cog | 393.61 | 20.56 | skarve | no finite | none | -471.20 |
| gdal-feature-cog | 393.61 | 20.56 | prefix-direct | no finite | none | -592.19 |
| gdal-feature-cog | 393.61 | 20.56 | gdal-feature | 13 | 12 | 46.79 |
| gdal-raster-cog | 393.61 | 20.56 | skarve | no finite | none | -1,280.58 |
| gdal-raster-cog | 393.61 | 20.56 | prefix-direct | no finite | none | -1,401.58 |
| gdal-raster-cog | 393.61 | 20.56 | gdal-raster | no finite | none | -459.11 |
| terrio-cog | 393.61 | 20.56 | skarve | 13 | 12 | 43.77 |
| terrio-cog | 393.61 | 20.56 | prefix-direct | 17 | none | -77.23 |
| terrio-cog | 393.61 | 20.56 | terrio | 13 | 13 | 30.49 |
| cogzilla-cog | 393.61 | 20.56 | skarve | no finite | none | -1,982.88 |
| cogzilla-cog | 393.61 | 20.56 | prefix-direct | no finite | none | -2,103.88 |
| cogzilla-cog | 393.61 | 20.56 | cogzilla | 9 | 9 | 217.65 |
| prefix-direct-cog | 393.61 | 20.56 | skarve | 15 | none | -26.10 |
| prefix-direct-cog | 393.61 | 20.56 | prefix-direct | 23 | none | -147.10 |

### lka_three · Kandy · 3 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.86 | — | 11.066 [10.764, 11.247] | 11.152 [10.877, 11.394] | 36.2 | 44.2 | ok |
| skarve-skv (P) | 3.23 | 0.090 [0.089, 0.093] | — | 1.012 [0.998, 1.035] | 3.6 | 24.8 | ok |
| exact-feature | 17.41 | 0.485 [0.481, 0.530] | 5.410 [5.316, 5.888] | 5.441 [5.348, 6.039] | 31.1 | 117.4 | ok |
| exact-raster | 44.29 | 1.237 [1.220, 1.274] | 13.749 [13.444, 14.370] | 13.756 [13.307, 14.447] | 151.3 | 199.8 | ok |
| gdal-feature | 17.48 | 0.492 [0.484, 0.700] | 5.494 [5.361, 7.708] | 5.496 [5.412, 7.887] | 31.2 | 112.2 | ok |
| gdal-raster | 87.79 | 2.468 [2.386, 2.829] | 27.429 [26.201, 29.199] | 27.570 [26.654, 29.347] | 240.1 | 339.5 | ok |
| terrio | 28.68 | 0.802 [0.749, 0.813] | 8.912 [8.248, 9.131] | 8.850 [8.564, 9.211] | 30.9 | 105.3 | ok |
| cogzilla | 29.30 | 0.818 [0.761, 1.092] | 9.026 [8.591, 11.149] | 9.114 [8.594, 11.130] | 51.8 | 290.2 | ok |
| prefix-direct | 17.81 | 0.497 [0.493, 0.604] | 5.562 [5.310, 6.569] | 5.562 [5.406, 6.558] | 30.9 | 284.9 | ok |
| prefix-map (P) | 3.64 | 0.103 [0.098, 0.105] | 1.132 [1.059, 1.161] | 1.133 [1.080, 1.170] | 3.6 | 247.4 | ok |
| skarve-cog (P) | 3.20 | 0.090 [0.088, 0.092] | 0.988 [0.966, 1.002] | — | 3.6 | 24.7 | ok |
| exact-feature-cog (P) | 4.08 | 0.114 [0.110, 0.119] | 1.268 [1.197, 1.325] | 1.254 [1.225, 1.328] | 4.9 | 93.9 | ok |
| exact-raster-cog (P) | 31.15 | 0.872 [0.860, 0.925] | 9.744 [9.455, 10.346] | 9.678 [9.419, 10.456] | 111.1 | 142.1 | ok |
| gdal-feature-cog (P) | 4.15 | 0.116 [0.113, 0.120] | 1.291 [1.236, 1.356] | 1.298 [1.247, 1.356] | 5.0 | 94.0 | ok |
| gdal-raster-cog (P) | 99.79 | 2.797 [2.739, 3.022] | 31.087 [30.433, 32.493] | 31.149 [30.733, 33.206] | 314.8 | 249.3 | ok |
| terrio-cog (P) | 3.47 | 0.097 [0.095, 0.103] | 1.082 [1.023, 1.118] | 1.066 [1.047, 1.140] | 5.6 | 69.9 | ok |
| cogzilla-cog (P) | 5.00 | 0.140 [0.137, 0.151] | 1.570 [1.527, 1.619] | 1.575 [1.506, 1.635] | 6.0 | 246.4 | ok |
| prefix-direct-cog (P) | 5.10 | 0.142 [0.137, 0.158] | 1.579 [1.526, 1.692] | 1.585 [1.514, 1.700] | 5.8 | 261.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 623.90 | 26.58 | skarve | 20 | none | -200.99 |
| skarve-skv | 623.90 | 26.58 | exact-feature | 44 | none | -421.30 |
| prefix-map | 248.44 | 95.99 | skarve | 8 | 8 | 169.47 |
| prefix-map | 248.44 | 95.99 | exact-feature | 19 | none | -50.84 |
| prefix-map | 248.44 | 95.99 | prefix-direct | 18 | none | -50.73 |
| skarve-cog | 263.13 | 26.44 | skarve | 9 | 9 | 160.12 |
| skarve-cog | 263.13 | 26.44 | exact-feature | 19 | none | -60.19 |
| exact-feature-cog | 263.13 | 26.44 | skarve | 9 | 9 | 148.69 |
| exact-feature-cog | 263.13 | 26.44 | exact-feature | 20 | none | -71.62 |
| exact-raster-cog | 263.13 | 26.44 | skarve | 56 | none | -218.83 |
| exact-raster-cog | 263.13 | 26.44 | exact-feature | no finite | none | -439.14 |
| exact-raster-cog | 263.13 | 26.44 | exact-raster | 21 | none | -105.14 |
| gdal-feature-cog | 263.13 | 26.44 | skarve | 9 | 9 | 146.81 |
| gdal-feature-cog | 263.13 | 26.44 | exact-feature | 20 | none | -73.50 |
| gdal-feature-cog | 263.13 | 26.44 | gdal-feature | 20 | none | -63.84 |
| gdal-raster-cog | 263.13 | 26.44 | skarve | no finite | none | -1,148.23 |
| gdal-raster-cog | 263.13 | 26.44 | exact-feature | no finite | none | -1,368.54 |
| gdal-raster-cog | 263.13 | 26.44 | gdal-raster | no finite | none | -431.39 |
| terrio-cog | 263.13 | 26.44 | skarve | 9 | 9 | 156.40 |
| terrio-cog | 263.13 | 26.44 | exact-feature | 19 | none | -63.91 |
| terrio-cog | 263.13 | 26.44 | terrio | 11 | 11 | 62.50 |
| cogzilla-cog | 263.13 | 26.44 | skarve | 9 | 9 | 134.49 |
| cogzilla-cog | 263.13 | 26.44 | exact-feature | 22 | none | -85.82 |
| cogzilla-cog | 263.13 | 26.44 | cogzilla | 11 | 10 | 88.71 |
| prefix-direct-cog | 263.13 | 26.44 | skarve | 9 | 9 | 134.62 |
| prefix-direct-cog | 263.13 | 26.44 | exact-feature | 22 | none | -85.69 |
| prefix-direct-cog | 263.13 | 26.44 | prefix-direct | 21 | none | -85.58 |

### lka_thirty · Kandy · 30 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.01 | — | 4.603 [4.557, 4.641] | 4.405 [4.374, 4.458] | 50.4 | 44.3 | ok |
| skarve-skv (P) | 10.92 | 0.217 [0.215, 0.219] | — | 0.960 [0.956, 0.973] | 11.3 | 25.0 | ok |
| exact-feature | 24.56 | 0.491 [0.483, 0.541] | 2.255 [2.223, 2.466] | 2.160 [2.130, 2.418] | 38.4 | 125.8 | ok |
| exact-raster | 50.97 | 1.018 [1.007, 1.024] | 4.677 [4.616, 4.702] | 4.523 [4.421, 4.550] | 159.3 | 197.8 | ok |
| gdal-feature | 23.78 | 0.476 [0.464, 0.506] | 2.192 [2.139, 2.340] | 2.093 [2.066, 2.236] | 37.8 | 132.2 | ok |
| gdal-raster | 95.33 | 1.892 [1.854, 1.940] | 8.727 [8.478, 8.937] | 8.364 [8.141, 8.584] | 250.4 | 336.6 | ok |
| terrio | 33.23 | 0.659 [0.653, 0.676] | 3.054 [3.001, 3.085] | 2.920 [2.880, 3.002] | 36.5 | 110.6 | ok |
| cogzilla | 62.21 | 1.251 [1.206, 1.295] | 5.699 [5.531, 5.994] | 5.522 [5.330, 5.728] | 84.6 | 316.9 | ok |
| prefix-direct | 25.07 | 0.501 [0.492, 0.546] | 2.308 [2.241, 2.469] | 2.218 [2.167, 2.365] | 39.0 | 300.8 | ok |
| prefix-map (P) | 3.83 | 0.076 [0.075, 0.079] | 0.347 [0.341, 0.354] | 0.339 [0.324, 0.346] | 3.8 | 259.8 | ok |
| skarve-cog (P) | 11.31 | 0.227 [0.224, 0.229] | 1.041 [1.028, 1.047] | — | 11.7 | 27.5 | ok |
| exact-feature-cog (P) | 13.24 | 0.262 [0.257, 0.267] | 1.207 [1.179, 1.232] | 1.161 [1.131, 1.194] | 19.6 | 105.6 | ok |
| exact-raster-cog (P) | 38.52 | 0.771 [0.754, 0.786] | 3.526 [3.491, 3.580] | 3.416 [3.338, 3.484] | 119.0 | 148.8 | ok |
| gdal-feature-cog (P) | 12.33 | 0.245 [0.240, 0.265] | 1.137 [1.109, 1.228] | 1.082 [1.069, 1.211] | 19.6 | 107.6 | ok |
| gdal-raster-cog (P) | 107.65 | 2.143 [2.131, 2.223] | 9.874 [9.784, 10.227] | 9.553 [9.340, 9.953] | 324.5 | 254.5 | ok |
| terrio-cog (P) | 10.17 | 0.203 [0.196, 0.207] | 0.930 [0.893, 0.951] | 0.894 [0.877, 0.910] | 19.7 | 80.3 | ok |
| cogzilla-cog (P) | 40.55 | 0.815 [0.788, 0.833] | 3.715 [3.625, 3.853] | 3.611 [3.490, 3.721] | 47.1 | 287.0 | ok |
| prefix-direct-cog (P) | 14.33 | 0.284 [0.277, 0.289] | 1.314 [1.268, 1.333] | 1.256 [1.212, 1.287] | 22.1 | 277.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 623.90 | 26.58 | skarve | 16 | none | -115.55 |
| skarve-skv | 623.90 | 26.58 | gdal-feature | 49 | none | -443.02 |
| prefix-map | 248.44 | 95.99 | skarve | 6 | 6 | 352.26 |
| prefix-map | 248.44 | 95.99 | gdal-feature | 13 | 12 | 24.80 |
| prefix-map | 248.44 | 95.99 | prefix-direct | 12 | 11 | 44.03 |
| skarve-cog | 263.13 | 26.44 | skarve | 7 | 7 | 239.99 |
| skarve-cog | 263.13 | 26.44 | gdal-feature | 22 | none | -87.47 |
| exact-feature-cog | 263.13 | 26.44 | skarve | 8 | 8 | 214.20 |
| exact-feature-cog | 263.13 | 26.44 | gdal-feature | 25 | none | -113.27 |
| exact-feature-cog | 263.13 | 26.44 | exact-feature | 24 | none | -103.55 |
| exact-raster-cog | 263.13 | 26.44 | skarve | 23 | none | -115.70 |
| exact-raster-cog | 263.13 | 26.44 | gdal-feature | no finite | none | -443.17 |
| exact-raster-cog | 263.13 | 26.44 | exact-raster | 22 | none | -102.57 |
| gdal-feature-cog | 263.13 | 26.44 | skarve | 7 | 8 | 218.13 |
| gdal-feature-cog | 263.13 | 26.44 | gdal-feature | 23 | none | -109.34 |
| gdal-raster-cog | 263.13 | 26.44 | skarve | no finite | none | -1,033.10 |
| gdal-raster-cog | 263.13 | 26.44 | gdal-feature | no finite | none | -1,360.57 |
| gdal-raster-cog | 263.13 | 26.44 | gdal-raster | no finite | none | -441.39 |
| terrio-cog | 263.13 | 26.44 | skarve | 7 | 7 | 254.67 |
| terrio-cog | 263.13 | 26.44 | gdal-feature | 20 | none | -72.80 |
| terrio-cog | 263.13 | 26.44 | terrio | 12 | 12 | 36.55 |
| cogzilla-cog | 263.13 | 26.44 | skarve | 28 | none | -144.81 |
| cogzilla-cog | 263.13 | 26.44 | gdal-feature | no finite | none | -472.27 |
| cogzilla-cog | 263.13 | 26.44 | cogzilla | 13 | 11 | 59.78 |
| prefix-direct-cog | 263.13 | 26.44 | skarve | 8 | 8 | 202.85 |
| prefix-direct-cog | 263.13 | 26.44 | gdal-feature | 28 | none | -124.62 |
| prefix-direct-cog | 263.13 | 26.44 | prefix-direct | 25 | none | -105.38 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 60.68 | — | 3.345 [2.164, 3.516] | 3.516 [2.267, 3.665] | 94.2 | 89.0 | ok |
| skarve-skv (P) | 18.31 | 0.299 [0.284, 0.462] | — | 1.042 [1.037, 1.066] | 50.2 | 34.2 | ok |
| exact-feature | 103.48 | 1.706 [1.607, 2.568] | 5.657 [5.596, 5.761] | 5.924 [5.722, 6.066] | 104.1 | 123.9 | ok |
| exact-raster | 102.49 | 1.671 [1.546, 2.549] | 5.591 [5.515, 5.654] | 5.835 [5.745, 5.918] | 210.9 | 202.1 | ok |
| gdal-feature | 85.24 | 1.405 [1.331, 2.147] | 4.672 [4.645, 4.742] | 4.896 [4.864, 4.971] | 86.3 | 133.5 | ok |
| gdal-raster | 134.47 | 2.224 [2.083, 3.396] | 7.356 [7.340, 7.476] | 7.677 [7.620, 7.885] | 289.5 | 333.4 | ok |
| terrio | 43.02 | 0.716 [0.670, 1.031] | 2.354 [2.291, 2.425] | 2.463 [2.365, 2.557] | 87.6 | 113.3 | ok |
| cogzilla | 208.25 | 3.400 [3.111, 5.254] | 11.427 [11.333, 11.474] | 11.908 [11.690, 12.050] | 208.5 | 275.2 | ok |
| prefix-direct | 36.01 | 0.592 [0.570, 0.914] | 1.986 [1.907, 2.118] | 2.068 [1.989, 2.236] | 49.0 | 325.1 | ok |
| prefix-map (P) | 22.43 | 0.379 [0.333, 0.550] | 1.236 [1.213, 1.266] | 1.283 [1.247, 1.337] | 22.4 | 281.6 | ok |
| skarve-cog (P) | 17.39 | 0.284 [0.273, 0.441] | 0.959 [0.938, 0.964] | — | 47.6 | 34.8 | ok |
| exact-feature-cog (P) | 78.84 | 1.305 [1.186, 1.987] | 4.312 [4.265, 4.377] | 4.527 [4.400, 4.589] | 82.1 | 98.5 | ok |
| exact-raster-cog (P) | 89.31 | 1.468 [1.358, 2.286] | 4.895 [4.868, 4.947] | 5.132 [5.055, 5.207] | 170.1 | 144.3 | ok |
| gdal-feature-cog (P) | 60.89 | 1.009 [0.929, 1.540] | 3.328 [3.303, 3.399] | 3.490 [3.408, 3.540] | 65.4 | 99.0 | ok |
| gdal-raster-cog (P) | 149.81 | 2.470 [2.308, 3.793] | 8.182 [8.150, 8.309] | 8.597 [8.448, 8.689] | 366.9 | 251.4 | ok |
| terrio-cog (P) | 20.45 | 0.338 [0.311, 0.517] | 1.122 [1.110, 1.137] | 1.173 [1.138, 1.195] | 64.4 | 83.3 | ok |
| cogzilla-cog (P) | 170.31 | 2.806 [2.567, 4.322] | 9.351 [9.261, 9.438] | 9.791 [9.646, 9.873] | 172.0 | 249.2 | ok |
| prefix-direct-cog (P) | 25.82 | 0.428 [0.390, 0.672] | 1.428 [1.392, 1.491] | 1.487 [1.449, 1.562] | 29.5 | 292.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 623.90 | 26.58 | skarve | 15 | none | -112.85 |
| skarve-skv | 623.90 | 26.58 | prefix-direct | 36 | none | -382.11 |
| prefix-map | 248.44 | 95.99 | skarve | 7 | 7 | 207.34 |
| prefix-map | 248.44 | 95.99 | prefix-direct | 19 | none | -61.93 |
| skarve-cog | 263.13 | 26.44 | skarve | 7 | 6 | 257.87 |
| skarve-cog | 263.13 | 26.44 | prefix-direct | 15 | none | -11.40 |
| exact-feature-cog | 263.13 | 26.44 | skarve | no finite | none | -540.59 |
| exact-feature-cog | 263.13 | 26.44 | prefix-direct | no finite | none | -809.86 |
| exact-feature-cog | 263.13 | 26.44 | exact-feature | 11 | 11 | 67.52 |
| exact-raster-cog | 263.13 | 26.44 | skarve | no finite | none | -678.84 |
| exact-raster-cog | 263.13 | 26.44 | prefix-direct | no finite | none | -948.11 |
| exact-raster-cog | 263.13 | 26.44 | exact-raster | 20 | none | -100.19 |
| gdal-feature-cog | 263.13 | 26.44 | skarve | no finite | none | -307.22 |
| gdal-feature-cog | 263.13 | 26.44 | prefix-direct | no finite | none | -576.49 |
| gdal-feature-cog | 263.13 | 26.44 | gdal-feature | 11 | 11 | 63.29 |
| gdal-raster-cog | 263.13 | 26.44 | skarve | no finite | none | -1,467.24 |
| gdal-raster-cog | 263.13 | 26.44 | prefix-direct | no finite | none | -1,736.51 |
| gdal-raster-cog | 263.13 | 26.44 | gdal-raster | no finite | none | -457.95 |
| terrio-cog | 263.13 | 26.44 | skarve | 7 | 7 | 218.39 |
| terrio-cog | 263.13 | 26.44 | prefix-direct | 17 | none | -50.88 |
| terrio-cog | 263.13 | 26.44 | terrio | 12 | 12 | 28.90 |
| cogzilla-cog | 263.13 | 26.44 | skarve | no finite | none | -1,732.85 |
| cogzilla-cog | 263.13 | 26.44 | prefix-direct | no finite | none | -2,002.12 |
| cogzilla-cog | 263.13 | 26.44 | cogzilla | 7 | 8 | 221.99 |
| prefix-direct-cog | 263.13 | 26.44 | skarve | 8 | 7 | 145.11 |
| prefix-direct-cog | 263.13 | 26.44 | prefix-direct | 26 | none | -124.16 |

### mwi_three · Lilongwe · 3 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.64 | — | 10.248 [9.440, 11.256] | 10.641 [10.298, 10.841] | 26.0 | 35.9 | ok |
| skarve-skv (P) | 2.57 | 0.098 [0.089, 0.106] | — | 1.047 [0.993, 1.089] | 2.9 | 24.7 | ok |
| exact-feature | 16.59 | 0.646 [0.643, 0.653] | 6.522 [6.088, 7.510] | 6.862 [6.782, 7.067] | 16.6 | 103.2 | ok |
| exact-raster | 73.56 | 2.887 [2.682, 3.308] | 30.874 [26.672, 34.864] | 30.933 [28.778, 35.598] | 258.4 | 434.5 | ok |
| gdal-feature | 16.47 | 0.643 [0.634, 0.646] | 6.553 [6.167, 7.365] | 6.859 [6.753, 6.981] | 16.5 | 102.9 | ok |
| gdal-raster | 74.98 | 2.928 [2.881, 3.081] | 30.907 [28.319, 33.291] | 31.428 [30.319, 32.926] | 185.1 | 332.4 | ok |
| terrio | 14.85 | 0.582 [0.575, 0.585] | 5.827 [5.493, 6.760] | 6.172 [6.099, 6.307] | 16.8 | 91.8 | ok |
| cogzilla | 21.50 | 0.840 [0.829, 0.848] | 8.497 [7.875, 9.787] | 8.975 [8.839, 9.154] | 21.8 | 261.6 | ok |
| prefix-direct | 16.63 | 0.648 [0.646, 0.653] | 6.578 [6.120, 7.547] | 6.899 [6.803, 7.074] | 16.6 | 270.6 | ok |
| prefix-map (P) | 3.82 | 0.147 [0.144, 0.153] | 1.490 [1.424, 1.601] | 1.573 [1.493, 1.633] | 3.8 | 247.7 | ok |
| skarve-cog (P) | 2.41 | 0.094 [0.092, 0.097] | 0.955 [0.918, 1.007] | — | 2.8 | 24.3 | ok |
| exact-feature-cog (P) | 3.91 | 0.152 [0.149, 0.155] | 1.512 [1.443, 1.651] | 1.617 [1.569, 1.654] | 3.9 | 91.7 | ok |
| exact-raster-cog (P) | 61.62 | 2.383 [2.350, 2.427] | 24.111 [22.376, 26.583] | 25.237 [24.856, 26.046] | 220.1 | 335.1 | ok |
| gdal-feature-cog (P) | 4.01 | 0.155 [0.150, 0.159] | 1.538 [1.466, 1.681] | 1.636 [1.578, 1.684] | 4.0 | 91.6 | ok |
| gdal-raster-cog (P) | 77.29 | 3.004 [2.926, 3.069] | 29.968 [28.974, 31.758] | 31.795 [30.729, 32.764] | 222.5 | 311.2 | ok |
| terrio-cog (P) | 2.72 | 0.105 [0.104, 0.107] | 1.080 [1.004, 1.210] | 1.129 [1.093, 1.146] | 4.7 | 69.2 | ok |
| cogzilla-cog (P) | 4.88 | 0.190 [0.186, 0.200] | 1.928 [1.867, 2.203] | 2.018 [1.964, 2.154] | 5.1 | 244.5 | ok |
| prefix-direct-cog (P) | 5.04 | 0.195 [0.187, 0.200] | 1.960 [1.826, 2.125] | 2.080 [1.964, 2.128] | 5.0 | 259.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,001.61 | 36.79 | skarve | 44 | none | -696.88 |
| skarve-skv | 1,001.61 | 36.79 | terrio | 82 | none | -837.92 |
| prefix-map | 576.89 | 276.70 | skarve | 27 | none | -289.16 |
| prefix-map | 576.89 | 276.70 | terrio | 53 | none | -430.19 |
| prefix-map | 576.89 | 276.70 | prefix-direct | 46 | none | -406.25 |
| skarve-cog | 484.29 | 36.33 | skarve | 21 | none | -178.47 |
| skarve-cog | 484.29 | 36.33 | terrio | 39 | none | -319.51 |
| exact-feature-cog | 484.29 | 36.33 | skarve | 23 | none | -197.36 |
| exact-feature-cog | 484.29 | 36.33 | terrio | 45 | none | -338.40 |
| exact-feature-cog | 484.29 | 36.33 | exact-feature | 39 | none | -313.27 |
| exact-raster-cog | 484.29 | 36.33 | skarve | no finite | none | -951.82 |
| exact-raster-cog | 484.29 | 36.33 | terrio | no finite | none | -1,092.86 |
| exact-raster-cog | 484.29 | 36.33 | exact-raster | 41 | none | -275.74 |
| gdal-feature-cog | 484.29 | 36.33 | skarve | 23 | none | -198.41 |
| gdal-feature-cog | 484.29 | 36.33 | terrio | 45 | none | -339.45 |
| gdal-feature-cog | 484.29 | 36.33 | gdal-feature | 39 | none | -318.18 |
| gdal-raster-cog | 484.29 | 36.33 | skarve | no finite | none | -1,152.63 |
| gdal-raster-cog | 484.29 | 36.33 | terrio | no finite | none | -1,293.66 |
| gdal-raster-cog | 484.29 | 36.33 | gdal-raster | no finite | none | -484.64 |
| terrio-cog | 484.29 | 36.33 | skarve | 22 | none | -183.26 |
| terrio-cog | 484.29 | 36.33 | terrio | 40 | none | -324.29 |
| cogzilla-cog | 484.29 | 36.33 | skarve | 24 | none | -211.99 |
| cogzilla-cog | 484.29 | 36.33 | terrio | 49 | none | -353.03 |
| cogzilla-cog | 484.29 | 36.33 | cogzilla | 30 | none | -261.87 |
| prefix-direct-cog | 484.29 | 36.33 | skarve | 24 | none | -211.82 |
| prefix-direct-cog | 484.29 | 36.33 | terrio | 50 | none | -352.85 |
| prefix-direct-cog | 484.29 | 36.33 | prefix-direct | 42 | none | -328.91 |

### mwi_thirty · Lilongwe · 30 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 49.48 | — | 4.714 [4.643, 4.758] | 4.507 [4.400, 4.577] | 49.9 | 47.8 | ok |
| skarve-skv (P) | 10.53 | 0.212 [0.210, 0.215] | — | 0.955 [0.946, 0.971] | 10.9 | 25.1 | ok |
| exact-feature | 24.34 | 0.490 [0.487, 0.528] | 2.337 [2.298, 2.490] | 2.230 [2.199, 2.359] | 37.5 | 132.1 | ok |
| exact-raster | 82.22 | 1.643 [1.550, 1.903] | 7.917 [7.346, 8.869] | 7.519 [7.005, 8.564] | 267.8 | 416.3 | ok |
| gdal-feature | 24.14 | 0.489 [0.473, 0.495] | 2.286 [2.259, 2.332] | 2.193 [2.177, 2.246] | 38.1 | 133.6 | ok |
| gdal-raster | 83.43 | 1.682 [1.637, 1.762] | 7.912 [7.822, 8.330] | 7.558 [7.424, 8.073] | 194.3 | 331.0 | ok |
| terrio | 32.98 | 0.665 [0.657, 0.686] | 3.135 [3.117, 3.185] | 3.011 [2.963, 3.051] | 36.7 | 117.9 | ok |
| cogzilla | 63.94 | 1.297 [1.247, 1.389] | 6.039 [5.847, 6.507] | 5.772 [5.644, 6.216] | 85.7 | 349.7 | ok |
| prefix-direct | 20.54 | 0.417 [0.404, 0.422] | 1.948 [1.936, 2.002] | 1.871 [1.851, 1.895] | 33.3 | 295.1 | ok |
| prefix-map (P) | 4.05 | 0.082 [0.080, 0.084] | 0.386 [0.381, 0.389] | 0.368 [0.361, 0.377] | 4.1 | 265.9 | ok |
| skarve-cog (P) | 10.96 | 0.222 [0.218, 0.227] | 1.047 [1.029, 1.057] | — | 11.4 | 27.2 | ok |
| exact-feature-cog (P) | 13.30 | 0.268 [0.265, 0.276] | 1.271 [1.242, 1.299] | 1.216 [1.183, 1.259] | 20.0 | 106.1 | ok |
| exact-raster-cog (P) | 75.24 | 1.516 [1.483, 1.564] | 7.173 [7.039, 7.370] | 6.863 [6.730, 7.020] | 245.8 | 341.1 | ok |
| gdal-feature-cog (P) | 12.67 | 0.257 [0.247, 0.269] | 1.200 [1.160, 1.255] | 1.150 [1.102, 1.221] | 19.6 | 109.2 | ok |
| gdal-raster-cog (P) | 83.77 | 1.688 [1.665, 1.781] | 8.001 [7.787, 8.439] | 7.639 [7.412, 8.061] | 229.6 | 315.6 | ok |
| terrio-cog (P) | 10.09 | 0.205 [0.201, 0.207] | 0.961 [0.956, 0.973] | 0.918 [0.910, 0.930] | 19.9 | 80.9 | ok |
| cogzilla-cog (P) | 41.11 | 0.843 [0.803, 0.869] | 3.913 [3.782, 4.102] | 3.735 [3.639, 3.880] | 47.6 | 289.1 | ok |
| prefix-direct-cog (P) | 14.95 | 0.302 [0.296, 0.313] | 1.432 [1.371, 1.461] | 1.374 [1.323, 1.392] | 25.2 | 277.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,001.61 | 36.79 | skarve | 26 | none | -497.48 |
| skarve-skv | 1,001.61 | 36.79 | prefix-direct | 101 | none | -854.26 |
| prefix-map | 576.89 | 276.70 | skarve | 13 | 13 | 11.47 |
| prefix-map | 576.89 | 276.70 | prefix-direct | 35 | none | -345.32 |
| skarve-cog | 484.29 | 36.33 | skarve | 13 | 13 | 13.70 |
| skarve-cog | 484.29 | 36.33 | prefix-direct | 51 | none | -343.09 |
| exact-feature-cog | 484.29 | 36.33 | skarve | 14 | none | -18.91 |
| exact-feature-cog | 484.29 | 36.33 | prefix-direct | 67 | none | -375.70 |
| exact-feature-cog | 484.29 | 36.33 | exact-feature | 44 | none | -332.23 |
| exact-raster-cog | 484.29 | 36.33 | skarve | no finite | none | -827.75 |
| exact-raster-cog | 484.29 | 36.33 | prefix-direct | no finite | none | -1,184.54 |
| exact-raster-cog | 484.29 | 36.33 | exact-raster | 70 | none | -363.29 |
| gdal-feature-cog | 484.29 | 36.33 | skarve | 14 | none | -11.64 |
| gdal-feature-cog | 484.29 | 36.33 | prefix-direct | 62 | none | -368.43 |
| gdal-feature-cog | 484.29 | 36.33 | gdal-feature | 43 | none | -324.78 |
| gdal-raster-cog | 484.29 | 36.33 | skarve | no finite | none | -946.35 |
| gdal-raster-cog | 484.29 | 36.33 | prefix-direct | no finite | none | -1,303.14 |
| gdal-raster-cog | 484.29 | 36.33 | gdal-raster | no finite | none | -472.80 |
| terrio-cog | 484.29 | 36.33 | skarve | 13 | 13 | 25.36 |
| terrio-cog | 484.29 | 36.33 | prefix-direct | 47 | none | -331.43 |
| terrio-cog | 484.29 | 36.33 | terrio | 22 | none | -183.71 |
| cogzilla-cog | 484.29 | 36.33 | skarve | 58 | none | -382.42 |
| cogzilla-cog | 484.29 | 36.33 | prefix-direct | no finite | none | -739.21 |
| cogzilla-cog | 484.29 | 36.33 | cogzilla | 22 | none | -159.83 |
| prefix-direct-cog | 484.29 | 36.33 | skarve | 15 | none | -37.73 |
| prefix-direct-cog | 484.29 | 36.33 | prefix-direct | 87 | none | -394.51 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.24 | — | 2.515 [2.391, 3.415] | 2.608 [2.507, 3.514] | 71.3 | 97.6 | ok |
| skarve-skv (P) | 18.20 | 0.398 [0.293, 0.418] | — | 1.037 [0.974, 1.081] | 49.8 | 34.6 | ok |
| exact-feature | 98.30 | 2.154 [1.597, 2.277] | 5.416 [5.261, 5.494] | 5.560 [5.337, 5.683] | 99.0 | 129.2 | ok |
| exact-raster | 130.24 | 2.802 [2.099, 3.079] | 7.275 [6.909, 7.588] | 7.282 [6.808, 8.006] | 313.6 | 435.0 | ok |
| gdal-feature | 80.61 | 1.758 [1.309, 1.843] | 4.441 [4.306, 4.495] | 4.549 [4.377, 4.640] | 81.7 | 128.8 | ok |
| gdal-raster | 121.96 | 2.614 [1.935, 2.791] | 6.660 [6.537, 6.855] | 6.810 [6.732, 6.970] | 232.0 | 335.1 | ok |
| terrio | 43.29 | 0.952 [0.689, 0.977] | 2.347 [2.274, 2.427] | 2.409 [2.306, 2.519] | 88.7 | 124.6 | ok |
| cogzilla | 208.54 | 4.521 [3.380, 4.751] | 11.403 [11.107, 11.622] | 11.822 [11.369, 12.006] | 208.8 | 277.5 | ok |
| prefix-direct | 35.30 | 0.755 [0.592, 0.824] | 1.949 [1.868, 2.055] | 1.989 [1.898, 2.148] | 47.7 | 318.0 | ok |
| prefix-map (P) | 22.64 | 0.481 [0.360, 0.494] | 1.206 [1.151, 1.274] | 1.256 [1.189, 1.303] | 22.7 | 285.7 | ok |
| skarve-cog (P) | 17.77 | 0.383 [0.285, 0.399] | 0.965 [0.925, 1.027] | — | 47.2 | 34.6 | ok |
| exact-feature-cog (P) | 79.90 | 1.711 [1.309, 1.796] | 4.336 [4.217, 4.448] | 4.522 [4.302, 4.575] | 81.8 | 98.8 | ok |
| exact-raster-cog (P) | 122.56 | 2.649 [1.990, 2.742] | 6.732 [6.236, 6.824] | 6.881 [6.661, 7.003] | 285.2 | 335.8 | ok |
| gdal-feature-cog (P) | 61.95 | 1.342 [1.005, 1.390] | 3.408 [3.239, 3.462] | 3.487 [3.375, 3.563] | 65.1 | 99.0 | ok |
| gdal-raster-cog (P) | 122.00 | 2.650 [1.946, 2.766] | 6.651 [6.365, 6.825] | 6.910 [6.583, 7.022] | 265.2 | 313.0 | ok |
| terrio-cog (P) | 19.87 | 0.426 [0.313, 0.468] | 1.086 [1.060, 1.128] | 1.126 [1.071, 1.176] | 65.3 | 82.9 | ok |
| cogzilla-cog (P) | 177.77 | 3.835 [2.888, 3.994] | 9.786 [9.318, 9.907] | 10.019 [9.646, 10.179] | 178.1 | 246.7 | ok |
| prefix-direct-cog (P) | 26.13 | 0.561 [0.420, 0.592] | 1.435 [1.366, 1.470] | 1.476 [1.453, 1.483] | 29.6 | 293.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,001.61 | 36.79 | skarve | 36 | none | -575.98 |
| skarve-skv | 1,001.61 | 36.79 | prefix-direct | 59 | none | -771.94 |
| prefix-map | 576.89 | 276.70 | skarve | 25 | none | -201.67 |
| prefix-map | 576.89 | 276.70 | prefix-direct | 46 | none | -397.63 |
| skarve-cog | 484.29 | 36.33 | skarve | 18 | none | -51.71 |
| skarve-cog | 484.29 | 36.33 | prefix-direct | 28 | none | -247.66 |
| exact-feature-cog | 484.29 | 36.33 | skarve | no finite | none | -856.44 |
| exact-feature-cog | 484.29 | 36.33 | prefix-direct | no finite | none | -1,052.40 |
| exact-feature-cog | 484.29 | 36.33 | exact-feature | 27 | none | -228.63 |
| exact-raster-cog | 484.29 | 36.33 | skarve | no finite | none | -1,410.06 |
| exact-raster-cog | 484.29 | 36.33 | prefix-direct | no finite | none | -1,606.01 |
| exact-raster-cog | 484.29 | 36.33 | exact-raster | 64 | none | -342.08 |
| gdal-feature-cog | 484.29 | 36.33 | skarve | no finite | none | -625.30 |
| gdal-feature-cog | 484.29 | 36.33 | prefix-direct | no finite | none | -821.25 |
| gdal-feature-cog | 484.29 | 36.33 | gdal-feature | 26 | none | -230.11 |
| gdal-raster-cog | 484.29 | 36.33 | skarve | no finite | none | -1,406.29 |
| gdal-raster-cog | 484.29 | 36.33 | prefix-direct | no finite | none | -1,602.24 |
| gdal-raster-cog | 484.29 | 36.33 | gdal-raster | no finite | none | -467.67 |
| terrio-cog | 484.29 | 36.33 | skarve | 19 | none | -79.64 |
| terrio-cog | 484.29 | 36.33 | prefix-direct | 32 | none | -275.59 |
| terrio-cog | 484.29 | 36.33 | terrio | 21 | none | -182.76 |
| cogzilla-cog | 484.29 | 36.33 | skarve | no finite | none | -2,130.19 |
| cogzilla-cog | 484.29 | 36.33 | prefix-direct | no finite | none | -2,326.15 |
| cogzilla-cog | 484.29 | 36.33 | cogzilla | 16 | none | -73.71 |
| prefix-direct-cog | 484.29 | 36.33 | skarve | 25 | none | -158.71 |
| prefix-direct-cog | 484.29 | 36.33 | prefix-direct | 53 | none | -354.67 |

## WorldPop strips and paid tile conversion · [gha-52371896197-161989978230](https://github.com/FlorentCf/skarve/actions/runs/52371896197/job/161989978230)

Engine 3071aa403975049a5a64cbc714c989d969875615 • AMD EPYC 9V45 96-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

The original TIFF is the common starting file. The -cog suffix denotes the costed conversion to a lossless tiled COG. SKV is also compiled from the original file.

### cri_three · San José · 3 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.76 | — | 15.266 [15.111, 15.575] | 15.280 [14.915, 15.760] | 57.1 | 51.1 | ok |
| skarve-skv (P) | 3.69 | 0.066 [0.064, 0.066] | — | 1.005 [0.968, 1.025] | 4.0 | 24.6 | ok |
| exact-feature | 18.30 | 0.323 [0.319, 0.340] | 4.990 [4.898, 5.329] | 4.960 [4.886, 5.315] | 32.1 | 130.5 | ok |
| exact-raster | 47.52 | 0.838 [0.719, 0.894] | 12.791 [11.172, 13.381] | 12.165 [11.144, 13.522] | 153.3 | 432.9 | ok |
| gdal-feature | 18.45 | 0.325 [0.324, 0.339] | 5.027 [4.940, 5.197] | 5.059 [4.926, 5.157] | 32.1 | 131.2 | ok |
| gdal-raster | 54.70 | 0.962 [0.949, 1.004] | 14.848 [14.589, 15.436] | 14.968 [14.814, 15.493] | 145.3 | 312.7 | ok |
| terrio | 24.52 | 0.431 [0.430, 0.450] | 6.711 [6.600, 6.881] | 6.710 [6.520, 7.081] | 26.2 | 127.3 | ok |
| cogzilla | 20.63 | 0.364 [0.354, 0.415] | 5.620 [5.526, 6.335] | 5.625 [5.353, 6.727] | 35.2 | 364.6 | ok |
| prefix-direct | 18.97 | 0.338 [0.329, 0.344] | 5.141 [5.062, 5.273] | 5.224 [5.006, 5.325] | 32.5 | 297.7 | ok |
| prefix-map (P) | 3.34 | 0.059 [0.058, 0.060] | 0.900 [0.888, 0.915] | 0.898 [0.886, 0.918] | 3.3 | 247.7 | ok |
| skarve-cog (P) | 3.71 | 0.065 [0.063, 0.067] | 0.995 [0.976, 1.033] | — | 4.0 | 25.2 | ok |
| exact-feature-cog (P) | 3.57 | 0.063 [0.061, 0.068] | 0.964 [0.944, 1.038] | 0.963 [0.918, 1.064] | 5.2 | 94.8 | ok |
| exact-raster-cog (P) | 45.34 | 0.800 [0.785, 0.817] | 12.386 [12.055, 12.595] | 12.276 [11.999, 12.782] | 149.8 | 331.2 | ok |
| gdal-feature-cog (P) | 3.81 | 0.067 [0.065, 0.071] | 1.045 [1.007, 1.090] | 1.017 [0.982, 1.120] | 5.4 | 95.1 | ok |
| gdal-raster-cog (P) | 56.51 | 0.993 [0.978, 1.024] | 15.280 [15.088, 15.545] | 15.419 [14.746, 16.088] | 157.0 | 304.0 | ok |
| terrio-cog (P) | 3.09 | 0.054 [0.052, 0.061] | 0.838 [0.789, 0.942] | 0.820 [0.795, 0.929] | 5.8 | 70.5 | ok |
| cogzilla-cog (P) | 4.40 | 0.078 [0.076, 0.080] | 1.192 [1.163, 1.244] | 1.210 [1.179, 1.226] | 6.2 | 247.2 | ok |
| prefix-direct-cog (P) | 4.76 | 0.085 [0.081, 0.090] | 1.320 [1.249, 1.392] | 1.307 [1.262, 1.362] | 6.5 | 262.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 516.01 | 21.15 | skarve | 10 | 10 | 171.58 |
| skarve-skv | 516.01 | 21.15 | exact-feature | 36 | none | -314.13 |
| prefix-map | 453.47 | 285.43 | skarve | 9 | 9 | 238.74 |
| prefix-map | 453.47 | 285.43 | exact-feature | 31 | none | -246.97 |
| prefix-map | 453.47 | 285.43 | prefix-direct | 30 | none | -240.45 |
| skarve-cog | 291.50 | 20.56 | skarve | 6 | 6 | 396.12 |
| skarve-cog | 291.50 | 20.56 | exact-feature | 20 | none | -89.60 |
| exact-feature-cog | 291.50 | 20.56 | skarve | 6 | 6 | 397.02 |
| exact-feature-cog | 291.50 | 20.56 | exact-feature | 20 | none | -88.69 |
| exact-raster-cog | 291.50 | 20.56 | skarve | 26 | none | -143.95 |
| exact-raster-cog | 291.50 | 20.56 | exact-feature | no finite | none | -629.67 |
| exact-raster-cog | 291.50 | 20.56 | exact-raster | 135 | none | -286.22 |
| gdal-feature-cog | 291.50 | 20.56 | skarve | 6 | 6 | 393.94 |
| gdal-feature-cog | 291.50 | 20.56 | exact-feature | 21 | none | -91.77 |
| gdal-feature-cog | 291.50 | 20.56 | gdal-feature | 20 | none | -95.16 |
| gdal-raster-cog | 291.50 | 20.56 | skarve | 1164 | none | -294.86 |
| gdal-raster-cog | 291.50 | 20.56 | exact-feature | no finite | none | -780.57 |
| gdal-raster-cog | 291.50 | 20.56 | gdal-raster | no finite | none | -308.20 |
| terrio-cog | 291.50 | 20.56 | skarve | 6 | 6 | 403.18 |
| terrio-cog | 291.50 | 20.56 | exact-feature | 20 | none | -82.54 |
| terrio-cog | 291.50 | 20.56 | terrio | 14 | none | -6.11 |
| cogzilla-cog | 291.50 | 20.56 | skarve | 6 | 6 | 386.44 |
| cogzilla-cog | 291.50 | 20.56 | exact-feature | 21 | none | -99.28 |
| cogzilla-cog | 291.50 | 20.56 | cogzilla | 18 | none | -67.47 |
| prefix-direct-cog | 291.50 | 20.56 | skarve | 6 | 6 | 381.28 |
| prefix-direct-cog | 291.50 | 20.56 | exact-feature | 22 | none | -104.43 |
| prefix-direct-cog | 291.50 | 20.56 | prefix-direct | 21 | none | -97.91 |

### cri_thirty · San José · 30 km radius · 4 CPUs

WorldPop · Costa Rica · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.14 | — | 6.763 [6.735, 6.917] | 6.445 [6.282, 6.545] | 57.5 | 51.1 | ok |
| skarve-skv (P) | 8.37 | 0.148 [0.145, 0.148] | — | 0.949 [0.931, 0.965] | 8.7 | 24.9 | ok |
| exact-feature | 23.34 | 0.408 [0.404, 0.417] | 2.799 [2.731, 2.867] | 2.652 [2.585, 2.716] | 37.2 | 137.2 | ok |
| exact-raster | 55.07 | 0.967 [0.846, 1.015] | 6.664 [5.750, 6.833] | 6.235 [5.502, 6.432] | 166.1 | 441.7 | ok |
| gdal-feature | 23.01 | 0.404 [0.400, 0.412] | 2.729 [2.721, 2.842] | 2.601 [2.567, 2.652] | 37.0 | 135.2 | ok |
| gdal-raster | 59.43 | 1.034 [1.026, 1.057] | 7.087 [6.970, 7.177] | 6.658 [6.604, 6.859] | 150.3 | 318.3 | ok |
| terrio | 27.70 | 0.484 [0.480, 0.486] | 3.288 [3.265, 3.393] | 3.132 [3.089, 3.194] | 30.0 | 133.1 | ok |
| cogzilla | 46.53 | 0.813 [0.807, 0.879] | 5.553 [5.483, 5.687] | 5.260 [5.199, 5.481] | 61.1 | 389.0 | ok |
| prefix-direct | 21.06 | 0.369 [0.367, 0.400] | 2.515 [2.487, 2.704] | 2.396 [2.360, 2.546] | 34.9 | 315.3 | ok |
| prefix-map (P) | 3.54 | 0.062 [0.061, 0.063] | 0.423 [0.409, 0.427] | 0.398 [0.388, 0.409] | 3.5 | 271.9 | ok |
| skarve-cog (P) | 8.83 | 0.155 [0.153, 0.159] | 1.054 [1.037, 1.074] | — | 9.1 | 27.5 | ok |
| exact-feature-cog (P) | 10.40 | 0.181 [0.178, 0.189] | 1.231 [1.204, 1.295] | 1.178 [1.148, 1.195] | 16.6 | 107.5 | ok |
| exact-raster-cog (P) | 53.11 | 0.933 [0.903, 0.958] | 6.342 [6.120, 6.607] | 6.037 [5.907, 6.159] | 163.3 | 339.4 | ok |
| gdal-feature-cog (P) | 10.11 | 0.176 [0.174, 0.182] | 1.213 [1.184, 1.236] | 1.143 [1.132, 1.155] | 16.6 | 110.2 | ok |
| gdal-raster-cog (P) | 61.66 | 1.079 [1.065, 1.092] | 7.369 [7.207, 7.529] | 6.991 [6.850, 7.135] | 163.6 | 308.6 | ok |
| terrio-cog (P) | 8.09 | 0.142 [0.139, 0.146] | 0.968 [0.939, 0.989] | 0.922 [0.902, 0.934] | 14.7 | 80.1 | ok |
| cogzilla-cog (P) | 31.22 | 0.544 [0.534, 0.559] | 3.740 [3.603, 3.793] | 3.509 [3.462, 3.581] | 37.0 | 290.9 | ok |
| prefix-direct-cog (P) | 12.70 | 0.221 [0.217, 0.226] | 1.519 [1.477, 1.536] | 1.433 [1.388, 1.460] | 21.7 | 279.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 516.01 | 21.15 | skarve | 11 | 11 | 115.01 |
| skarve-skv | 516.01 | 21.15 | prefix-direct | 41 | none | -341.87 |
| prefix-map | 453.47 | 285.43 | skarve | 9 | 9 | 241.52 |
| prefix-map | 453.47 | 285.43 | prefix-direct | 26 | none | -215.36 |
| skarve-cog | 291.50 | 20.56 | skarve | 7 | 7 | 333.55 |
| skarve-cog | 291.50 | 20.56 | prefix-direct | 24 | none | -123.33 |
| exact-feature-cog | 291.50 | 20.56 | skarve | 7 | 7 | 312.30 |
| exact-feature-cog | 291.50 | 20.56 | prefix-direct | 28 | none | -144.58 |
| exact-feature-cog | 291.50 | 20.56 | exact-feature | 23 | none | -111.16 |
| exact-raster-cog | 291.50 | 20.56 | skarve | 73 | none | -244.32 |
| exact-raster-cog | 291.50 | 20.56 | prefix-direct | no finite | none | -701.20 |
| exact-raster-cog | 291.50 | 20.56 | exact-raster | 149 | none | -295.47 |
| gdal-feature-cog | 291.50 | 20.56 | skarve | 7 | 7 | 314.92 |
| gdal-feature-cog | 291.50 | 20.56 | prefix-direct | 27 | none | -141.95 |
| gdal-feature-cog | 291.50 | 20.56 | gdal-feature | 23 | none | -115.10 |
| gdal-raster-cog | 291.50 | 20.56 | skarve | no finite | none | -355.44 |
| gdal-raster-cog | 291.50 | 20.56 | prefix-direct | no finite | none | -812.32 |
| gdal-raster-cog | 291.50 | 20.56 | gdal-raster | no finite | none | -316.78 |
| terrio-cog | 291.50 | 20.56 | skarve | 6 | 7 | 343.16 |
| terrio-cog | 291.50 | 20.56 | prefix-direct | 23 | none | -113.72 |
| terrio-cog | 291.50 | 20.56 | terrio | 15 | none | -30.76 |
| cogzilla-cog | 291.50 | 20.56 | skarve | 12 | 12 | 39.70 |
| cogzilla-cog | 291.50 | 20.56 | prefix-direct | no finite | none | -417.18 |
| cogzilla-cog | 291.50 | 20.56 | cogzilla | 20 | none | -84.35 |
| prefix-direct-cog | 291.50 | 20.56 | skarve | 7 | 7 | 284.58 |
| prefix-direct-cog | 291.50 | 20.56 | prefix-direct | 35 | none | -172.30 |

### cri_stores · San José · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Costa Rica · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.50 | — | 2.857 [2.800, 3.041] | 2.910 [2.801, 3.305] | 76.6 | 101.1 | ok |
| skarve-skv (P) | 12.78 | 0.350 [0.329, 0.357] | — | 1.002 [0.960, 1.087] | 33.6 | 33.5 | ok |
| exact-feature | 75.57 | 2.070 [1.871, 2.217] | 5.956 [5.843, 6.171] | 6.043 [5.662, 6.306] | 76.0 | 142.4 | ok |
| exact-raster | 85.40 | 2.301 [2.105, 2.571] | 6.706 [6.345, 7.265] | 6.705 [6.090, 7.421] | 188.8 | 467.2 | ok |
| gdal-feature | 68.48 | 1.860 [1.700, 2.004] | 5.339 [5.282, 5.655] | 5.422 [5.326, 5.670] | 69.2 | 158.7 | ok |
| gdal-raster | 87.66 | 2.385 [2.225, 2.445] | 6.845 [6.761, 7.065] | 6.866 [6.778, 7.026] | 179.8 | 308.7 | ok |
| terrio | 35.33 | 0.972 [0.883, 0.988] | 2.764 [2.717, 2.837] | 2.774 [2.648, 2.870] | 65.7 | 137.0 | ok |
| cogzilla | 156.29 | 4.284 [3.887, 4.343] | 12.184 [11.733, 12.375] | 12.255 [11.693, 12.521] | 156.5 | 287.1 | ok |
| prefix-direct | 34.39 | 0.945 [0.856, 0.983] | 2.699 [2.591, 2.814] | 2.703 [2.616, 2.804] | 47.9 | 327.7 | ok |
| prefix-map (P) | 17.50 | 0.454 [0.426, 0.493] | 1.353 [1.270, 1.409] | 1.354 [1.291, 1.391] | 17.5 | 290.0 | ok |
| skarve-cog (P) | 12.78 | 0.344 [0.303, 0.357] | 0.998 [0.920, 1.042] | — | 32.1 | 34.3 | ok |
| exact-feature-cog (P) | 49.99 | 1.362 [1.238, 1.402] | 3.905 [3.643, 3.942] | 3.928 [3.748, 3.972] | 50.9 | 98.7 | ok |
| exact-raster-cog (P) | 87.17 | 2.387 [2.179, 2.462] | 6.802 [6.343, 6.995] | 6.796 [6.612, 6.981] | 193.4 | 333.4 | ok |
| gdal-feature-cog (P) | 42.82 | 1.175 [1.053, 1.194] | 3.331 [3.145, 3.366] | 3.335 [3.198, 3.425] | 44.4 | 98.2 | ok |
| gdal-raster-cog (P) | 89.31 | 2.440 [2.221, 2.480] | 6.903 [6.747, 7.197] | 6.924 [6.724, 7.209] | 191.0 | 305.4 | ok |
| terrio-cog (P) | 13.43 | 0.369 [0.328, 0.379] | 1.047 [0.975, 1.084] | 1.045 [1.010, 1.065] | 44.2 | 81.5 | ok |
| cogzilla-cog (P) | 122.34 | 3.349 [3.034, 3.404] | 9.553 [8.910, 9.661] | 9.608 [9.170, 9.764] | 122.6 | 246.0 | ok |
| prefix-direct-cog (P) | 19.56 | 0.531 [0.486, 0.544] | 1.522 [1.424, 1.570] | 1.524 [1.497, 1.611] | 21.6 | 292.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 516.01 | 21.15 | skarve | 22 | none | -190.10 |
| skarve-skv | 516.01 | 21.15 | prefix-direct | 24 | none | -229.57 |
| prefix-map | 453.47 | 285.43 | skarve | 24 | none | -184.49 |
| prefix-map | 453.47 | 285.43 | prefix-direct | 27 | none | -223.96 |
| skarve-cog | 291.50 | 20.56 | skarve | 13 | 12 | 35.07 |
| skarve-cog | 291.50 | 20.56 | prefix-direct | 14 | none | -4.40 |
| exact-feature-cog | 291.50 | 20.56 | skarve | no finite | none | -447.50 |
| exact-feature-cog | 291.50 | 20.56 | prefix-direct | no finite | none | -486.97 |
| exact-feature-cog | 291.50 | 20.56 | exact-feature | 12 | 9 | 118.68 |
| exact-raster-cog | 291.50 | 20.56 | skarve | no finite | none | -933.53 |
| exact-raster-cog | 291.50 | 20.56 | prefix-direct | no finite | none | -973.00 |
| exact-raster-cog | 291.50 | 20.56 | exact-raster | no finite | none | -292.51 |
| gdal-feature-cog | 291.50 | 20.56 | skarve | no finite | none | -352.78 |
| gdal-feature-cog | 291.50 | 20.56 | prefix-direct | no finite | none | -392.25 |
| gdal-feature-cog | 291.50 | 20.56 | gdal-feature | 12 | 11 | 65.24 |
| gdal-raster-cog | 291.50 | 20.56 | skarve | no finite | none | -961.92 |
| gdal-raster-cog | 291.50 | 20.56 | prefix-direct | no finite | none | -1,001.39 |
| gdal-raster-cog | 291.50 | 20.56 | gdal-raster | no finite | none | -302.83 |
| terrio-cog | 291.50 | 20.56 | skarve | 13 | 13 | 28.96 |
| terrio-cog | 291.50 | 20.56 | prefix-direct | 14 | none | -10.51 |
| terrio-cog | 291.50 | 20.56 | terrio | 14 | none | -0.32 |
| cogzilla-cog | 291.50 | 20.56 | skarve | no finite | none | -1,387.70 |
| cogzilla-cog | 291.50 | 20.56 | prefix-direct | no finite | none | -1,427.17 |
| cogzilla-cog | 291.50 | 20.56 | cogzilla | 9 | 9 | 163.96 |
| prefix-direct-cog | 291.50 | 20.56 | skarve | 18 | none | -52.19 |
| prefix-direct-cog | 291.50 | 20.56 | prefix-direct | 20 | none | -91.66 |

### lka_three · Kandy · 3 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 25.95 | — | 9.795 [9.519, 10.177] | 9.823 [9.666, 9.963] | 26.3 | 44.1 | ok |
| skarve-skv (P) | 2.66 | 0.102 [0.098, 0.105] | — | 1.008 [0.971, 1.029] | 2.9 | 24.8 | ok |
| exact-feature | 13.76 | 0.531 [0.525, 0.533] | 5.168 [5.121, 5.536] | 5.219 [5.131, 5.347] | 24.4 | 112.6 | ok |
| exact-raster | 32.58 | 1.251 [1.238, 1.307] | 12.184 [11.969, 12.896] | 12.327 [12.088, 13.021] | 110.7 | 199.3 | ok |
| gdal-feature | 13.90 | 0.537 [0.531, 0.541] | 5.269 [5.191, 5.650] | 5.270 [5.236, 5.618] | 24.5 | 117.0 | ok |
| gdal-raster | 67.01 | 2.582 [2.522, 2.627] | 25.469 [24.528, 26.946] | 25.313 [24.480, 26.772] | 180.8 | 328.4 | ok |
| terrio | 18.86 | 0.727 [0.691, 0.753] | 7.230 [6.692, 7.437] | 7.181 [6.723, 7.597] | 20.5 | 105.5 | ok |
| cogzilla | 21.62 | 0.838 [0.806, 0.875] | 8.147 [7.724, 8.531] | 8.177 [7.845, 8.429] | 37.9 | 289.9 | ok |
| prefix-direct | 14.45 | 0.558 [0.553, 0.595] | 5.475 [5.313, 5.927] | 5.523 [5.364, 5.917] | 24.7 | 289.6 | ok |
| prefix-map (P) | 3.35 | 0.128 [0.121, 0.132] | 1.253 [1.182, 1.339] | 1.253 [1.179, 1.299] | 3.4 | 247.4 | ok |
| skarve-cog (P) | 2.64 | 0.102 [0.100, 0.103] | 0.992 [0.972, 1.030] | — | 2.9 | 24.8 | ok |
| exact-feature-cog (P) | 3.57 | 0.138 [0.132, 0.141] | 1.353 [1.295, 1.408] | 1.355 [1.291, 1.401] | 4.1 | 93.1 | ok |
| exact-raster-cog (P) | 22.38 | 0.863 [0.857, 0.874] | 8.449 [8.235, 8.776] | 8.472 [8.348, 8.693] | 77.7 | 142.3 | ok |
| gdal-feature-cog (P) | 3.66 | 0.142 [0.137, 0.145] | 1.394 [1.346, 1.423] | 1.395 [1.351, 1.418] | 4.2 | 93.4 | ok |
| gdal-raster-cog (P) | 74.46 | 2.872 [2.823, 2.906] | 28.272 [27.405, 28.988] | 28.136 [27.761, 28.624] | 226.2 | 249.9 | ok |
| terrio-cog (P) | 2.88 | 0.111 [0.110, 0.112] | 1.083 [1.059, 1.121] | 1.090 [1.061, 1.107] | 4.5 | 69.9 | ok |
| cogzilla-cog (P) | 4.32 | 0.166 [0.164, 0.170] | 1.633 [1.596, 1.709] | 1.642 [1.597, 1.677] | 5.0 | 244.8 | ok |
| prefix-direct-cog (P) | 4.55 | 0.175 [0.168, 0.179] | 1.707 [1.617, 1.825] | 1.698 [1.633, 1.771] | 5.1 | 261.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 453.98 | 26.58 | skarve | 20 | none | -152.71 |
| skarve-skv | 453.98 | 26.58 | exact-feature | 41 | none | -302.04 |
| prefix-map | 202.91 | 95.99 | skarve | 9 | 10 | 89.76 |
| prefix-map | 202.91 | 95.99 | exact-feature | 20 | none | -59.57 |
| prefix-map | 202.91 | 95.99 | prefix-direct | 19 | none | -52.73 |
| skarve-cog | 205.84 | 26.44 | skarve | 9 | 9 | 95.50 |
| skarve-cog | 205.84 | 26.44 | exact-feature | 19 | none | -53.83 |
| exact-feature-cog | 205.84 | 26.44 | skarve | 10 | 10 | 83.50 |
| exact-feature-cog | 205.84 | 26.44 | exact-feature | 21 | none | -65.83 |
| exact-raster-cog | 205.84 | 26.44 | skarve | 58 | none | -161.53 |
| exact-raster-cog | 205.84 | 26.44 | exact-feature | no finite | none | -310.86 |
| exact-raster-cog | 205.84 | 26.44 | exact-raster | 21 | none | -71.19 |
| gdal-feature-cog | 205.84 | 26.44 | skarve | 10 | 10 | 82.28 |
| gdal-feature-cog | 205.84 | 26.44 | exact-feature | 21 | none | -67.05 |
| gdal-feature-cog | 205.84 | 26.44 | gdal-feature | 21 | none | -64.12 |
| gdal-raster-cog | 205.84 | 26.44 | skarve | no finite | none | -838.44 |
| gdal-raster-cog | 205.84 | 26.44 | exact-feature | no finite | none | -987.77 |
| gdal-raster-cog | 205.84 | 26.44 | gdal-raster | no finite | none | -294.70 |
| terrio-cog | 205.84 | 26.44 | skarve | 9 | 9 | 92.47 |
| terrio-cog | 205.84 | 26.44 | exact-feature | 19 | none | -56.86 |
| terrio-cog | 205.84 | 26.44 | terrio | 13 | 13 | 2.73 |
| cogzilla-cog | 205.84 | 26.44 | skarve | 10 | 10 | 74.40 |
| cogzilla-cog | 205.84 | 26.44 | exact-feature | 22 | none | -74.93 |
| cogzilla-cog | 205.84 | 26.44 | cogzilla | 12 | 12 | 19.46 |
| prefix-direct-cog | 205.84 | 26.44 | skarve | 10 | 10 | 71.51 |
| prefix-direct-cog | 205.84 | 26.44 | exact-feature | 23 | none | -77.82 |
| prefix-direct-cog | 205.84 | 26.44 | prefix-direct | 21 | none | -70.98 |

### lka_thirty · Kandy · 30 km radius · 4 CPUs

WorldPop · Sri Lanka · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.42 | — | 4.353 [4.311, 4.420] | 4.085 [4.038, 4.146] | 35.7 | 44.2 | ok |
| skarve-skv (P) | 8.12 | 0.230 [0.226, 0.232] | — | 0.942 [0.929, 0.951] | 8.4 | 24.7 | ok |
| exact-feature | 18.87 | 0.533 [0.527, 0.553] | 2.324 [2.301, 2.484] | 2.190 [2.140, 2.341] | 29.5 | 125.6 | ok |
| exact-raster | 37.60 | 1.059 [1.042, 1.126] | 4.625 [4.529, 4.789] | 4.363 [4.276, 4.588] | 115.5 | 199.7 | ok |
| gdal-feature | 18.45 | 0.519 [0.515, 0.525] | 2.268 [2.246, 2.297] | 2.121 [2.097, 2.172] | 29.2 | 122.2 | ok |
| gdal-raster | 71.63 | 2.019 [1.995, 2.071] | 8.864 [8.694, 8.929] | 8.242 [8.146, 8.487] | 185.3 | 341.0 | ok |
| terrio | 22.20 | 0.634 [0.606, 0.650] | 2.738 [2.648, 2.829] | 2.591 [2.493, 2.680] | 24.6 | 110.7 | ok |
| cogzilla | 45.37 | 1.269 [1.234, 1.329] | 5.551 [5.397, 5.798] | 5.227 [5.102, 5.482] | 60.9 | 331.7 | ok |
| prefix-direct | 20.08 | 0.565 [0.555, 0.605] | 2.466 [2.426, 2.520] | 2.327 [2.266, 2.438] | 30.9 | 296.0 | ok |
| prefix-map (P) | 3.43 | 0.097 [0.093, 0.098] | 0.421 [0.404, 0.432] | 0.398 [0.382, 0.407] | 3.4 | 259.6 | ok |
| skarve-cog (P) | 8.60 | 0.245 [0.241, 0.248] | 1.061 [1.052, 1.076] | — | 8.9 | 27.5 | ok |
| exact-feature-cog (P) | 9.70 | 0.275 [0.269, 0.283] | 1.191 [1.162, 1.239] | 1.123 [1.095, 1.194] | 14.3 | 105.5 | ok |
| exact-raster-cog (P) | 27.40 | 0.774 [0.765, 0.794] | 3.375 [3.343, 3.436] | 3.178 [3.117, 3.263] | 82.6 | 148.6 | ok |
| gdal-feature-cog (P) | 9.62 | 0.271 [0.262, 0.299] | 1.187 [1.153, 1.300] | 1.116 [1.080, 1.128] | 14.5 | 109.5 | ok |
| gdal-raster-cog (P) | 80.84 | 2.268 [2.237, 2.310] | 9.895 [9.829, 10.041] | 9.360 [9.155, 9.509] | 232.4 | 254.4 | ok |
| terrio-cog (P) | 7.46 | 0.208 [0.205, 0.216] | 0.918 [0.905, 0.934] | 0.872 [0.838, 0.882] | 14.2 | 80.0 | ok |
| cogzilla-cog (P) | 29.68 | 0.831 [0.814, 0.864] | 3.640 [3.554, 3.753] | 3.407 [3.380, 3.479] | 34.3 | 288.0 | ok |
| prefix-direct-cog (P) | 11.73 | 0.330 [0.322, 0.339] | 1.446 [1.401, 1.482] | 1.355 [1.302, 1.385] | 17.9 | 277.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 453.98 | 26.58 | skarve | 17 | none | -99.36 |
| skarve-skv | 453.98 | 26.58 | gdal-feature | 44 | none | -314.80 |
| prefix-map | 202.91 | 95.99 | skarve | 7 | 7 | 213.08 |
| prefix-map | 202.91 | 95.99 | gdal-feature | 14 | none | -2.37 |
| prefix-map | 202.91 | 95.99 | prefix-direct | 13 | 13 | 18.19 |
| skarve-cog | 205.84 | 26.44 | skarve | 8 | 8 | 141.68 |
| skarve-cog | 205.84 | 26.44 | gdal-feature | 21 | none | -73.77 |
| exact-feature-cog | 205.84 | 26.44 | skarve | 9 | 9 | 126.07 |
| exact-feature-cog | 205.84 | 26.44 | gdal-feature | 24 | none | -89.37 |
| exact-feature-cog | 205.84 | 26.44 | exact-feature | 23 | none | -76.51 |
| exact-raster-cog | 205.84 | 26.44 | skarve | 26 | none | -104.59 |
| exact-raster-cog | 205.84 | 26.44 | gdal-feature | no finite | none | -320.03 |
| exact-raster-cog | 205.84 | 26.44 | exact-raster | 21 | none | -71.71 |
| gdal-feature-cog | 205.84 | 26.44 | skarve | 8 | 9 | 126.29 |
| gdal-feature-cog | 205.84 | 26.44 | gdal-feature | 24 | none | -89.15 |
| gdal-raster-cog | 205.84 | 26.44 | skarve | no finite | none | -795.91 |
| gdal-raster-cog | 205.84 | 26.44 | gdal-feature | no finite | none | -1,011.36 |
| gdal-raster-cog | 205.84 | 26.44 | gdal-raster | no finite | none | -302.56 |
| terrio-cog | 205.84 | 26.44 | skarve | 8 | 8 | 156.67 |
| terrio-cog | 205.84 | 26.44 | gdal-feature | 19 | none | -58.77 |
| terrio-cog | 205.84 | 26.44 | terrio | 14 | none | -14.00 |
| cogzilla-cog | 205.84 | 26.44 | skarve | 36 | none | -144.44 |
| cogzilla-cog | 205.84 | 26.44 | gdal-feature | no finite | none | -359.89 |
| cogzilla-cog | 205.84 | 26.44 | cogzilla | 14 | 11 | 43.12 |
| prefix-direct-cog | 205.84 | 26.44 | skarve | 9 | 9 | 102.68 |
| prefix-direct-cog | 205.84 | 26.44 | gdal-feature | 31 | none | -112.77 |
| prefix-direct-cog | 205.84 | 26.44 | prefix-direct | 25 | none | -92.20 |

### lka_stores · Kandy · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Sri Lanka · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 43.58 | — | 3.148 [2.178, 3.473] | 3.317 [2.780, 3.569] | 68.4 | 88.2 | ok |
| skarve-skv (P) | 13.34 | 0.318 [0.288, 0.459] | — | 1.057 [0.975, 1.095] | 34.5 | 34.4 | ok |
| exact-feature | 71.50 | 1.692 [1.562, 1.941] | 5.271 [5.207, 5.482] | 5.600 [5.185, 5.795] | 71.9 | 124.0 | ok |
| exact-raster | 73.55 | 1.710 [1.587, 2.073] | 5.472 [5.356, 5.760] | 5.794 [5.552, 5.913] | 151.7 | 202.1 | ok |
| gdal-feature | 63.87 | 1.503 [1.428, 1.805] | 4.813 [4.667, 4.900] | 5.045 [4.804, 5.334] | 64.6 | 133.9 | ok |
| gdal-raster | 99.31 | 2.334 [2.222, 2.803] | 7.533 [7.226, 7.721] | 7.839 [7.380, 8.009] | 213.6 | 339.0 | ok |
| terrio | 28.26 | 0.636 [0.623, 0.802] | 2.072 [1.981, 2.187] | 2.180 [2.105, 2.274] | 58.3 | 108.3 | ok |
| cogzilla | 144.18 | 3.292 [3.114, 3.960] | 10.678 [10.343, 11.092] | 11.304 [10.642, 11.700] | 144.4 | 275.0 | ok |
| prefix-direct | 27.17 | 0.648 [0.600, 0.771] | 2.041 [1.978, 2.109] | 2.128 [2.101, 2.187] | 37.5 | 309.7 | ok |
| prefix-map (P) | 17.25 | 0.401 [0.373, 0.480] | 1.288 [1.224, 1.330] | 1.338 [1.291, 1.388] | 17.2 | 281.7 | ok |
| skarve-cog (P) | 12.66 | 0.302 [0.280, 0.360] | 0.946 [0.913, 1.026] | — | 33.3 | 35.3 | ok |
| exact-feature-cog (P) | 50.99 | 1.164 [1.102, 1.435] | 3.784 [3.685, 3.908] | 4.012 [3.787, 4.104] | 53.2 | 98.8 | ok |
| exact-raster-cog (P) | 63.88 | 1.474 [1.395, 1.794] | 4.845 [4.616, 4.891] | 5.014 [4.843, 5.158] | 119.1 | 144.5 | ok |
| gdal-feature-cog (P) | 43.58 | 1.000 [0.936, 1.232] | 3.239 [3.179, 3.321] | 3.442 [3.297, 3.503] | 46.7 | 98.7 | ok |
| gdal-raster-cog (P) | 107.04 | 2.439 [2.351, 3.015] | 8.035 [7.663, 8.280] | 8.427 [8.145, 8.656] | 260.6 | 251.5 | ok |
| terrio-cog (P) | 13.82 | 0.322 [0.299, 0.401] | 1.045 [0.995, 1.068] | 1.090 [1.030, 1.139] | 44.8 | 83.1 | ok |
| cogzilla-cog (P) | 119.20 | 2.749 [2.576, 3.370] | 8.948 [8.687, 9.124] | 9.419 [8.916, 9.587] | 120.5 | 249.5 | ok |
| prefix-direct-cog (P) | 19.93 | 0.461 [0.430, 0.568] | 1.494 [1.436, 1.561] | 1.561 [1.490, 1.618] | 22.8 | 292.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 453.98 | 26.58 | skarve | 16 | none | -104.83 |
| skarve-skv | 453.98 | 26.58 | prefix-direct | 33 | none | -271.40 |
| prefix-map | 202.91 | 95.99 | skarve | 8 | 9 | 101.48 |
| prefix-map | 202.91 | 95.99 | prefix-direct | 21 | none | -65.09 |
| skarve-cog | 205.84 | 26.44 | skarve | 7 | 8 | 150.20 |
| skarve-cog | 205.84 | 26.44 | prefix-direct | 15 | none | -16.38 |
| exact-feature-cog | 205.84 | 26.44 | skarve | no finite | none | -341.17 |
| exact-feature-cog | 205.84 | 26.44 | prefix-direct | no finite | none | -507.75 |
| exact-feature-cog | 205.84 | 26.44 | exact-feature | 11 | 10 | 60.14 |
| exact-raster-cog | 205.84 | 26.44 | skarve | no finite | none | -512.56 |
| exact-raster-cog | 205.84 | 26.44 | prefix-direct | no finite | none | -679.13 |
| exact-raster-cog | 205.84 | 26.44 | exact-raster | 22 | none | -79.89 |
| gdal-feature-cog | 205.84 | 26.44 | skarve | 5881242 | none | -245.77 |
| gdal-feature-cog | 205.84 | 26.44 | prefix-direct | no finite | none | -412.34 |
| gdal-feature-cog | 205.84 | 26.44 | gdal-feature | 11 | 10 | 65.51 |
| gdal-raster-cog | 205.84 | 26.44 | skarve | no finite | none | -1,075.56 |
| gdal-raster-cog | 205.84 | 26.44 | prefix-direct | no finite | none | -1,242.13 |
| gdal-raster-cog | 205.84 | 26.44 | gdal-raster | no finite | none | -297.62 |
| terrio-cog | 205.84 | 26.44 | skarve | 7 | 9 | 140.53 |
| terrio-cog | 205.84 | 26.44 | prefix-direct | 16 | none | -26.04 |
| terrio-cog | 205.84 | 26.44 | terrio | 15 | none | -21.65 |
| cogzilla-cog | 205.84 | 26.44 | skarve | no finite | none | -1,229.28 |
| cogzilla-cog | 205.84 | 26.44 | prefix-direct | no finite | none | -1,395.85 |
| cogzilla-cog | 205.84 | 26.44 | cogzilla | 9 | 8 | 106.49 |
| prefix-direct-cog | 205.84 | 26.44 | skarve | 9 | 11 | 61.55 |
| prefix-direct-cog | 205.84 | 26.44 | prefix-direct | 29 | none | -105.02 |

### mwi_three · Lilongwe · 3 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 17.68 | — | 8.356 [8.003, 9.202] | 8.747 [8.418, 9.297] | 17.9 | 35.8 | ok |
| skarve-skv (P) | 2.14 | 0.120 [0.109, 0.125] | — | 0.991 [0.965, 1.083] | 2.4 | 24.5 | ok |
| exact-feature | 12.75 | 0.720 [0.711, 0.725] | 5.987 [5.723, 6.673] | 6.298 [6.006, 6.726] | 12.8 | 103.4 | ok |
| exact-raster | 53.76 | 3.060 [2.893, 3.514] | 27.554 [23.187, 28.633] | 26.869 [25.103, 30.367] | 183.0 | 411.4 | ok |
| gdal-feature | 12.82 | 0.724 [0.716, 0.735] | 6.021 [5.832, 6.700] | 6.309 [6.164, 6.549] | 12.8 | 103.0 | ok |
| gdal-raster | 63.17 | 3.517 [3.250, 3.652] | 29.861 [27.962, 31.265] | 30.772 [29.057, 31.659] | 150.3 | 333.1 | ok |
| terrio | 9.88 | 0.560 [0.553, 0.595] | 4.832 [4.624, 5.159] | 4.935 [4.721, 5.246] | 11.4 | 91.6 | ok |
| cogzilla | 15.85 | 0.895 [0.889, 0.907] | 7.660 [7.298, 8.357] | 7.932 [7.612, 8.300] | 16.0 | 262.7 | ok |
| prefix-direct | 13.45 | 0.760 [0.749, 0.773] | 6.430 [6.169, 6.994] | 6.645 [6.338, 6.948] | 13.5 | 270.6 | ok |
| prefix-map (P) | 3.39 | 0.191 [0.184, 0.194] | 1.602 [1.524, 1.694] | 1.650 [1.607, 1.737] | 3.4 | 247.6 | ok |
| skarve-cog (P) | 2.03 | 0.114 [0.108, 0.119] | 1.010 [0.924, 1.036] | — | 2.3 | 24.1 | ok |
| exact-feature-cog (P) | 3.28 | 0.186 [0.180, 0.190] | 1.555 [1.459, 1.714] | 1.590 [1.516, 1.667] | 3.3 | 92.1 | ok |
| exact-raster-cog (P) | 49.33 | 2.788 [2.623, 2.849] | 22.960 [21.289, 24.806] | 24.011 [22.043, 25.227] | 167.7 | 334.0 | ok |
| gdal-feature-cog (P) | 3.37 | 0.190 [0.180, 0.192] | 1.566 [1.491, 1.672] | 1.637 [1.514, 1.681] | 3.4 | 91.7 | ok |
| gdal-raster-cog (P) | 58.96 | 3.323 [3.252, 3.374] | 27.511 [26.377, 29.089] | 28.603 [27.329, 30.237] | 165.4 | 312.1 | ok |
| terrio-cog (P) | 2.22 | 0.125 [0.123, 0.129] | 1.037 [1.020, 1.127] | 1.090 [1.084, 1.108] | 3.7 | 69.3 | ok |
| cogzilla-cog (P) | 4.17 | 0.236 [0.226, 0.239] | 1.979 [1.802, 2.064] | 2.004 [1.911, 2.128] | 4.4 | 244.4 | ok |
| prefix-direct-cog (P) | 4.46 | 0.250 [0.239, 0.255] | 2.073 [1.977, 2.321] | 2.192 [2.028, 2.240] | 4.5 | 259.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 738.69 | 36.79 | skarve | 48 | none | -532.83 |
| skarve-skv | 738.69 | 36.79 | terrio | 96 | none | -632.84 |
| prefix-map | 473.05 | 276.70 | skarve | 34 | none | -283.79 |
| prefix-map | 473.05 | 276.70 | terrio | 73 | none | -383.80 |
| prefix-map | 473.05 | 276.70 | prefix-direct | 48 | none | -338.97 |
| skarve-cog | 370.23 | 36.33 | skarve | 24 | none | -163.79 |
| skarve-cog | 370.23 | 36.33 | terrio | 48 | none | -263.79 |
| exact-feature-cog | 370.23 | 36.33 | skarve | 26 | none | -179.79 |
| exact-feature-cog | 370.23 | 36.33 | terrio | 57 | none | -279.79 |
| exact-feature-cog | 370.23 | 36.33 | exact-feature | 40 | none | -241.61 |
| exact-raster-cog | 370.23 | 36.33 | skarve | no finite | none | -769.57 |
| exact-raster-cog | 370.23 | 36.33 | terrio | no finite | none | -869.57 |
| exact-raster-cog | 370.23 | 36.33 | exact-raster | 84 | none | -264.13 |
| gdal-feature-cog | 370.23 | 36.33 | skarve | 26 | none | -180.35 |
| gdal-feature-cog | 370.23 | 36.33 | terrio | 57 | none | -280.35 |
| gdal-feature-cog | 370.23 | 36.33 | gdal-feature | 40 | none | -243.62 |
| gdal-raster-cog | 370.23 | 36.33 | skarve | no finite | none | -905.74 |
| gdal-raster-cog | 370.23 | 36.33 | terrio | no finite | none | -1,005.75 |
| gdal-raster-cog | 370.23 | 36.33 | gdal-raster | 88 | none | -326.53 |
| terrio-cog | 370.23 | 36.33 | skarve | 24 | none | -166.23 |
| terrio-cog | 370.23 | 36.33 | terrio | 49 | none | -266.23 |
| cogzilla-cog | 370.23 | 36.33 | skarve | 28 | none | -190.41 |
| cogzilla-cog | 370.23 | 36.33 | terrio | 65 | none | -290.41 |
| cogzilla-cog | 370.23 | 36.33 | cogzilla | 32 | none | -210.98 |
| prefix-direct-cog | 370.23 | 36.33 | skarve | 29 | none | -194.80 |
| prefix-direct-cog | 370.23 | 36.33 | terrio | 69 | none | -294.80 |
| prefix-direct-cog | 370.23 | 36.33 | prefix-direct | 42 | none | -249.97 |

### mwi_thirty · Lilongwe · 30 km radius · 4 CPUs

WorldPop · Malawi · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.08 | — | 4.520 [4.435, 4.564] | 4.238 [4.156, 4.295] | 35.4 | 48.0 | ok |
| skarve-skv (P) | 7.79 | 0.221 [0.219, 0.225] | — | 0.939 [0.931, 0.946] | 8.1 | 24.8 | ok |
| exact-feature | 18.67 | 0.531 [0.522, 0.571] | 2.410 [2.379, 2.533] | 2.260 [2.248, 2.350] | 28.8 | 139.3 | ok |
| exact-raster | 60.37 | 1.743 [1.610, 2.104] | 7.710 [7.425, 9.392] | 7.290 [6.939, 8.744] | 196.3 | 416.3 | ok |
| gdal-feature | 18.33 | 0.522 [0.511, 0.535] | 2.358 [2.346, 2.381] | 2.207 [2.196, 2.238] | 28.5 | 130.9 | ok |
| gdal-raster | 66.11 | 1.888 [1.807, 1.968] | 8.484 [8.139, 8.908] | 8.023 [7.582, 8.125] | 152.5 | 335.5 | ok |
| terrio | 21.95 | 0.625 [0.610, 0.635] | 2.818 [2.796, 2.854] | 2.654 [2.638, 2.666] | 24.7 | 114.6 | ok |
| cogzilla | 45.59 | 1.301 [1.272, 1.371] | 5.837 [5.669, 6.125] | 5.361 [5.324, 5.791] | 61.4 | 350.2 | ok |
| prefix-direct | 16.61 | 0.473 [0.464, 0.482] | 2.130 [2.096, 2.183] | 1.998 [1.961, 2.041] | 26.4 | 299.7 | ok |
| prefix-map (P) | 3.40 | 0.097 [0.095, 0.101] | 0.439 [0.430, 0.448] | 0.410 [0.400, 0.424] | 3.4 | 265.8 | ok |
| skarve-cog (P) | 8.31 | 0.236 [0.233, 0.241] | 1.065 [1.058, 1.074] | — | 8.6 | 27.2 | ok |
| exact-feature-cog (P) | 9.76 | 0.277 [0.272, 0.287] | 1.255 [1.237, 1.295] | 1.174 [1.151, 1.206] | 14.5 | 107.2 | ok |
| exact-raster-cog (P) | 50.51 | 1.434 [1.404, 1.458] | 6.514 [6.355, 6.592] | 6.066 [5.963, 6.176] | 162.4 | 341.9 | ok |
| gdal-feature-cog (P) | 9.54 | 0.269 [0.267, 0.284] | 1.225 [1.210, 1.295] | 1.146 [1.131, 1.205] | 14.4 | 110.2 | ok |
| gdal-raster-cog (P) | 62.89 | 1.797 [1.776, 1.857] | 8.078 [8.030, 8.295] | 7.626 [7.507, 7.786] | 169.7 | 318.7 | ok |
| terrio-cog (P) | 7.49 | 0.215 [0.208, 0.223] | 0.964 [0.938, 0.979] | 0.897 [0.886, 0.918] | 14.3 | 81.2 | ok |
| cogzilla-cog (P) | 29.46 | 0.851 [0.809, 0.858] | 3.797 [3.714, 3.867] | 3.537 [3.483, 3.640] | 33.7 | 290.7 | ok |
| prefix-direct-cog (P) | 12.10 | 0.344 [0.338, 0.351] | 1.552 [1.513, 1.590] | 1.465 [1.425, 1.489] | 19.3 | 277.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 738.69 | 36.79 | skarve | 28 | none | -384.39 |
| skarve-skv | 738.69 | 36.79 | prefix-direct | 84 | none | -619.48 |
| prefix-map | 473.05 | 276.70 | skarve | 15 | none | -61.96 |
| prefix-map | 473.05 | 276.70 | prefix-direct | 36 | none | -297.04 |
| skarve-cog | 370.23 | 36.33 | skarve | 14 | none | -22.79 |
| skarve-cog | 370.23 | 36.33 | prefix-direct | 45 | none | -257.87 |
| exact-feature-cog | 370.23 | 36.33 | skarve | 15 | none | -43.74 |
| exact-feature-cog | 370.23 | 36.33 | prefix-direct | 55 | none | -278.82 |
| exact-feature-cog | 370.23 | 36.33 | exact-feature | 42 | none | -243.73 |
| exact-raster-cog | 370.23 | 36.33 | skarve | no finite | none | -571.36 |
| exact-raster-cog | 370.23 | 36.33 | prefix-direct | no finite | none | -806.45 |
| exact-raster-cog | 370.23 | 36.33 | exact-raster | 38 | none | -203.09 |
| gdal-feature-cog | 370.23 | 36.33 | skarve | 15 | none | -42.18 |
| gdal-feature-cog | 370.23 | 36.33 | prefix-direct | 53 | none | -277.26 |
| gdal-feature-cog | 370.23 | 36.33 | gdal-feature | 43 | none | -251.90 |
| gdal-raster-cog | 370.23 | 36.33 | skarve | no finite | none | -744.02 |
| gdal-raster-cog | 370.23 | 36.33 | prefix-direct | no finite | none | -979.10 |
| gdal-raster-cog | 370.23 | 36.33 | gdal-raster | 115 | none | -335.51 |
| terrio-cog | 370.23 | 36.33 | skarve | 14 | none | -12.61 |
| terrio-cog | 370.23 | 36.33 | prefix-direct | 41 | none | -247.69 |
| terrio-cog | 370.23 | 36.33 | terrio | 26 | none | -179.36 |
| cogzilla-cog | 370.23 | 36.33 | skarve | 66 | none | -301.90 |
| cogzilla-cog | 370.23 | 36.33 | prefix-direct | no finite | none | -536.99 |
| cogzilla-cog | 370.23 | 36.33 | cogzilla | 23 | none | -159.12 |
| prefix-direct-cog | 370.23 | 36.33 | skarve | 17 | none | -71.50 |
| prefix-direct-cog | 370.23 | 36.33 | prefix-direct | 82 | none | -306.58 |

### mwi_stores · Lilongwe · 256 overlapping 3 km zones · 4 CPUs

WorldPop · Malawi · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.85 | — | 3.067 [2.521, 3.467] | 3.284 [2.680, 3.538] | 75.0 | 103.1 | ok |
| skarve-skv (P) | 13.07 | 0.326 [0.288, 0.397] | — | 1.063 [1.031, 1.079] | 34.9 | 34.2 | ok |
| exact-feature | 67.01 | 1.705 [1.479, 2.054] | 5.133 [5.000, 5.266] | 5.512 [5.287, 5.566] | 67.3 | 129.4 | ok |
| exact-raster | 97.76 | 2.506 [2.126, 2.990] | 7.466 [7.154, 7.792] | 7.883 [7.587, 8.374] | 228.9 | 409.5 | ok |
| gdal-feature | 59.74 | 1.457 [1.324, 1.864] | 4.592 [4.438, 4.686] | 4.853 [4.699, 4.957] | 60.4 | 128.9 | ok |
| gdal-raster | 93.73 | 2.289 [2.098, 2.795] | 7.070 [6.966, 7.437] | 7.542 [7.333, 7.762] | 176.5 | 335.1 | ok |
| terrio | 28.75 | 0.719 [0.637, 0.864] | 2.207 [2.131, 2.250] | 2.356 [2.201, 2.422] | 59.8 | 124.3 | ok |
| cogzilla | 149.69 | 3.737 [3.307, 4.390] | 11.410 [11.097, 11.551] | 12.004 [11.672, 12.370] | 149.9 | 275.9 | ok |
| prefix-direct | 27.51 | 0.690 [0.617, 0.849] | 2.103 [2.051, 2.188] | 2.244 [2.165, 2.276] | 37.3 | 325.6 | ok |
| prefix-map (P) | 17.81 | 0.452 [0.395, 0.511] | 1.349 [1.329, 1.379] | 1.433 [1.402, 1.479] | 17.8 | 285.4 | ok |
| skarve-cog (P) | 12.40 | 0.304 [0.283, 0.373] | 0.941 [0.927, 0.970] | — | 33.0 | 34.4 | ok |
| exact-feature-cog (P) | 51.99 | 1.294 [1.181, 1.528] | 3.975 [3.874, 4.020] | 4.179 [4.092, 4.287] | 53.2 | 98.9 | ok |
| exact-raster-cog (P) | 89.21 | 2.203 [1.975, 2.664] | 6.815 [6.683, 6.911] | 7.204 [7.061, 7.382] | 204.5 | 336.7 | ok |
| gdal-feature-cog (P) | 44.86 | 1.101 [1.002, 1.317] | 3.425 [3.332, 3.474] | 3.627 [3.492, 3.703] | 46.9 | 98.8 | ok |
| gdal-raster-cog (P) | 92.11 | 2.336 [2.015, 2.865] | 7.077 [6.946, 7.154] | 7.494 [7.229, 7.671] | 197.6 | 314.0 | ok |
| terrio-cog (P) | 14.15 | 0.354 [0.318, 0.414] | 1.087 [1.050, 1.111] | 1.136 [1.115, 1.198] | 45.5 | 83.4 | ok |
| cogzilla-cog (P) | 124.33 | 3.050 [2.761, 3.642] | 9.481 [9.258, 9.585] | 10.000 [9.699, 10.299] | 124.5 | 246.4 | ok |
| prefix-direct-cog (P) | 20.02 | 0.491 [0.456, 0.597] | 1.522 [1.462, 1.571] | 1.629 [1.541, 1.679] | 22.9 | 293.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 738.69 | 36.79 | skarve | 27 | none | -392.00 |
| skarve-skv | 738.69 | 36.79 | prefix-direct | 52 | none | -548.70 |
| prefix-map | 473.05 | 276.70 | skarve | 21 | none | -186.36 |
| prefix-map | 473.05 | 276.70 | prefix-direct | 49 | none | -343.07 |
| skarve-cog | 370.23 | 36.33 | skarve | 14 | none | -14.09 |
| skarve-cog | 370.23 | 36.33 | prefix-direct | 25 | none | -170.80 |
| exact-feature-cog | 370.23 | 36.33 | skarve | no finite | none | -532.08 |
| exact-feature-cog | 370.23 | 36.33 | prefix-direct | no finite | none | -688.78 |
| exact-feature-cog | 370.23 | 36.33 | exact-feature | 25 | none | -167.55 |
| exact-raster-cog | 370.23 | 36.33 | skarve | no finite | none | -1,015.84 |
| exact-raster-cog | 370.23 | 36.33 | prefix-direct | no finite | none | -1,172.55 |
| exact-raster-cog | 370.23 | 36.33 | exact-raster | 44 | none | -243.66 |
| gdal-feature-cog | 370.23 | 36.33 | skarve | no finite | none | -437.69 |
| gdal-feature-cog | 370.23 | 36.33 | prefix-direct | no finite | none | -594.40 |
| gdal-feature-cog | 370.23 | 36.33 | gdal-feature | 25 | none | -168.67 |
| gdal-raster-cog | 370.23 | 36.33 | skarve | no finite | none | -1,090.84 |
| gdal-raster-cog | 370.23 | 36.33 | prefix-direct | no finite | none | -1,247.55 |
| gdal-raster-cog | 370.23 | 36.33 | gdal-raster | 228 | none | -374.45 |
| terrio-cog | 370.23 | 36.33 | skarve | 14 | none | -37.12 |
| terrio-cog | 370.23 | 36.33 | prefix-direct | 28 | none | -193.83 |
| terrio-cog | 370.23 | 36.33 | terrio | 26 | none | -177.78 |
| cogzilla-cog | 370.23 | 36.33 | skarve | no finite | none | -1,468.95 |
| cogzilla-cog | 370.23 | 36.33 | prefix-direct | no finite | none | -1,625.65 |
| cogzilla-cog | 370.23 | 36.33 | cogzilla | 15 | none | -41.70 |
| prefix-direct-cog | 370.23 | 36.33 | skarve | 18 | none | -113.73 |
| prefix-direct-cog | 370.23 | 36.33 | prefix-direct | 50 | none | -270.44 |

## Rust coverage versions and R binding · [gha-52387503463-162043404512](https://github.com/FlorentCf/skarve/actions/runs/52387503463/job/162043404512)

Engine 3071aa403975049a5a64cbc714c989d969875615 • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 10.06 | — | 4.810 [4.414, 4.922] | 10.2 | 30.0 | ok |
| skarve-skv (P) | 2.06 | 0.208 [0.203, 0.227] | — | 2.3 | 24.3 | ok |
| exact-feature | 12.84 | 1.277 [1.258, 1.291] | 6.208 [5.636, 6.336] | 12.8 | 97.7 | ok |
| exact-raster | 20.36 | 2.048 [2.008, 2.163] | 9.838 [9.068, 10.327] | 62.2 | 142.4 | ok |
| gdal-feature | 12.87 | 1.282 [1.272, 1.298] | 6.210 [5.667, 6.321] | 12.9 | 97.5 | ok |
| gdal-raster | 50.37 | 5.038 [4.814, 5.167] | 24.470 [20.699, 25.462] | 142.5 | 178.3 | ok |
| terrio | 10.24 | 1.026 [1.007, 1.066] | 4.954 [4.471, 5.159] | 11.2 | 80.3 | ok |
| exactextractr | 24.78 | 2.497 [2.417, 2.606] | 11.894 [10.877, 12.471] | 25.0 | 587.1 | ok |
| controlledburn-rs | 13.36 | 1.332 [1.319, 1.345] | 6.410 [5.864, 6.555] | 13.4 | 264.2 | ok |
| controlledburn-033 | 13.23 | 1.313 [1.280, 1.358] | 6.372 [5.796, 6.591] | 13.2 | 264.0 | ok |
| burnscars | 13.15 | 1.319 [1.288, 1.335] | 6.332 [5.689, 6.571] | 13.2 | 264.0 | ok |
| exactcover | 13.00 | 1.312 [1.290, 1.334] | 6.268 [5.709, 6.438] | 13.0 | 264.1 | ok |
| cbr | 18.08 | 1.809 [1.792, 1.856] | 8.708 [7.934, 8.832] | 18.0 | 251.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.13 | 8.50 | skarve | 21 | none | -63.42 |
| skarve-skv | 167.13 | 8.50 | terrio | 21 | none | -59.18 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.96 | — | 5.347 [4.963, 5.667] | 9.9 | 43.0 | ok |
| skarve-skv (P) | 1.93 | 0.187 [0.176, 0.201] | — | 1.9 | 24.8 | ok |
| exact-feature | 12.91 | 1.288 [1.246, 1.332] | 6.802 [6.515, 7.325] | 12.9 | 97.7 | ok |
| exact-raster | 52.99 | 4.995 [4.338, 5.415] | 25.922 [22.629, 28.659] | 52.9 | 134.4 | ok |
| gdal-feature | 13.04 | 1.309 [1.269, 1.356] | 6.760 [6.569, 7.428] | 13.0 | 97.7 | ok |
| gdal-raster | 72.90 | 7.371 [7.043, 7.506] | 38.538 [37.146, 40.137] | 72.8 | 170.4 | ok |
| terrio | 9.77 | 0.985 [0.907, 1.020] | 5.085 [4.867, 5.615] | 9.8 | 80.2 | ok |
| exactextractr | 24.98 | 2.554 [2.448, 2.588] | 12.903 [12.409, 14.322] | 25.0 | 587.0 | ok |
| controlledburn-rs | 13.54 | 1.342 [1.326, 1.404] | 7.147 [6.606, 7.636] | 13.5 | 264.0 | ok |
| controlledburn-033 | 13.44 | 1.337 [1.277, 1.374] | 7.013 [6.562, 7.547] | 13.4 | 264.1 | ok |
| burnscars | 13.46 | 1.352 [1.278, 1.400] | 6.934 [6.649, 7.707] | 13.4 | 263.8 | ok |
| exactcover | 13.21 | 1.347 [1.296, 1.378] | 6.914 [6.685, 7.385] | 13.1 | 264.2 | ok |
| cbr | 18.01 | 1.804 [1.785, 1.880] | 9.371 [9.059, 10.166] | 18.0 | 251.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 297.74 | 8.50 | skarve | 38 | none | -191.71 |
| skarve-skv | 297.74 | 8.50 | terrio | 38 | none | -193.57 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 37.58 | — | 6.685 [6.492, 6.928] | 37.7 | 41.0 | ok |
| skarve-skv (P) | 5.61 | 0.150 [0.144, 0.154] | — | 5.9 | 24.4 | ok |
| exact-feature | 27.02 | 0.719 [0.702, 0.730] | 4.833 [4.583, 4.994] | 52.3 | 132.1 | ok |
| exact-raster | 27.45 | 0.738 [0.719, 0.746] | 4.911 [4.800, 5.024] | 69.1 | 148.8 | ok |
| gdal-feature | 26.14 | 0.698 [0.686, 0.709] | 4.678 [4.512, 4.858] | 51.8 | 129.4 | ok |
| gdal-raster | 55.33 | 1.463 [1.417, 1.523] | 9.935 [9.551, 10.036] | 146.6 | 180.4 | ok |
| terrio | 24.10 | 0.644 [0.622, 0.685] | 4.296 [4.240, 4.773] | 33.3 | 109.9 | ok |
| exactextractr | 44.04 | 1.167 [1.105, 1.220] | 7.849 [7.374, 8.086] | 69.0 | 638.1 | ok |
| controlledburn-rs | 24.18 | 0.641 [0.621, 0.650] | 4.239 [4.137, 4.502] | 49.3 | 295.1 | ok |
| controlledburn-033 | 24.31 | 0.644 [0.630, 0.659] | 4.315 [4.236, 4.537] | 49.5 | 294.9 | ok |
| burnscars | 23.72 | 0.635 [0.620, 0.642] | 4.280 [4.175, 4.364] | 49.0 | 289.5 | ok |
| exactcover | 25.99 | 0.694 [0.687, 0.700] | 4.646 [4.589, 4.829] | 50.8 | 293.7 | ok |
| cbr | 32.21 | 0.855 [0.793, 0.939] | 5.671 [5.343, 6.585] | 58.0 | 322.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.13 | 8.50 | skarve | 6 | 6 | 247.63 |
| skarve-skv | 167.13 | 8.50 | burnscars | 10 | 10 | 70.82 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.46 | — | 6.874 [6.631, 6.961] | 36.4 | 41.0 | ok |
| skarve-skv (P) | 5.30 | 0.145 [0.144, 0.151] | — | 5.3 | 25.0 | ok |
| exact-feature | 44.82 | 1.230 [1.215, 1.289] | 8.451 [8.277, 8.672] | 44.7 | 115.5 | ok |
| exact-raster | 58.70 | 1.596 [1.554, 1.668] | 11.086 [10.176, 11.401] | 58.6 | 140.1 | ok |
| gdal-feature | 44.63 | 1.232 [1.210, 1.244] | 8.441 [8.301, 8.579] | 44.6 | 115.0 | ok |
| gdal-raster | 79.38 | 2.180 [2.160, 2.211] | 14.982 [14.660, 15.216] | 79.3 | 172.5 | ok |
| terrio | 32.96 | 0.898 [0.881, 0.934] | 6.155 [6.084, 6.458] | 32.9 | 96.9 | ok |
| exactextractr | 58.45 | 1.603 [1.523, 1.691] | 11.026 [10.612, 11.537] | 58.0 | 632.3 | ok |
| controlledburn-rs | 42.35 | 1.173 [1.141, 1.186] | 8.012 [7.727, 8.129] | 42.3 | 280.1 | ok |
| controlledburn-033 | 42.42 | 1.171 [1.146, 1.202] | 8.098 [7.830, 8.210] | 42.4 | 280.4 | ok |
| burnscars | 42.56 | 1.163 [1.147, 1.196] | 8.066 [7.883, 8.285] | 42.5 | 280.3 | ok |
| exactcover | 43.14 | 1.178 [1.161, 1.209] | 8.103 [7.919, 8.321] | 43.1 | 282.6 | ok |
| cbr | 48.88 | 1.355 [1.224, 1.424] | 9.301 [8.366, 9.583] | 49.0 | 317.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 297.74 | 8.50 | skarve | 10 | 10 | 104.40 |
| skarve-skv | 297.74 | 8.50 | terrio | 11 | 11 | 63.61 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.35 | — | 1.490 [1.339, 1.583] | 96.5 | 73.5 | ok |
| skarve-skv (P) | 30.16 | 0.671 [0.632, 0.747] | — | 57.4 | 33.7 | ok |
| exact-feature | 107.93 | 2.455 [2.275, 2.704] | 3.601 [3.555, 3.696] | 107.0 | 130.9 | ok |
| exact-raster | 74.27 | 1.659 [1.585, 1.910] | 2.473 [2.437, 2.665] | 116.2 | 144.5 | ok |
| gdal-feature | 96.00 | 2.171 [2.056, 2.424] | 3.235 [3.164, 3.275] | 94.3 | 126.4 | ok |
| gdal-raster | 90.51 | 2.021 [1.965, 2.286] | 3.060 [2.982, 3.187] | 179.9 | 180.0 | ok |
| terrio | 36.85 | 0.839 [0.783, 0.923] | 1.247 [1.199, 1.352] | 91.2 | 128.1 | ok |
| exactextractr | 143.64 | 3.216 [3.147, 3.676] | 4.812 [4.730, 5.222] | 185.0 | 949.7 | ok |
| controlledburn-rs | 48.75 | 1.097 [1.048, 1.253] | 1.635 [1.603, 1.737] | 103.2 | 380.9 | ok |
| controlledburn-033 | 48.69 | 1.172 [1.056, 1.261] | 1.646 [1.584, 1.773] | 102.9 | 378.3 | ok |
| burnscars | 49.33 | 1.110 [1.036, 1.237] | 1.635 [1.607, 1.787] | 106.2 | 375.3 | ok |
| exactcover | 47.48 | 1.066 [1.032, 1.189] | 1.592 [1.565, 1.681] | 102.0 | 375.2 | ok |
| cbr | 208.52 | 4.601 [4.189, 5.365] | 6.928 [6.555, 7.190] | 256.0 | 511.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.13 | 8.50 | skarve | 12 | 12 | 16.74 |
| skarve-skv | 167.13 | 8.50 | terrio | 25 | none | -62.19 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 78.95 | — | 1.708 [1.686, 1.722] | 78.9 | 53.2 | ok |
| skarve-skv (P) | 46.27 | 0.586 [0.581, 0.593] | — | 46.2 | 32.0 | ok |
| exact-feature | 108.08 | 1.373 [1.361, 1.391] | 2.333 [2.326, 2.352] | 108.1 | 119.9 | ok |
| exact-raster | 97.45 | 1.237 [1.228, 1.247] | 2.106 [2.103, 2.129] | 97.4 | 136.3 | ok |
| gdal-feature | 95.68 | 1.206 [1.194, 1.224] | 2.055 [2.038, 2.075] | 95.4 | 119.9 | ok |
| gdal-raster | 114.75 | 1.463 [1.439, 1.471] | 2.479 [2.460, 2.498] | 114.6 | 172.2 | ok |
| terrio | 70.76 | 0.890 [0.885, 0.904] | 1.520 [1.504, 1.542] | 70.4 | 128.4 | ok |
| exactextractr | 167.16 | 2.125 [2.053, 2.243] | 3.606 [3.527, 3.867] | 167.0 | 928.6 | ok |
| controlledburn-rs | 86.81 | 1.103 [1.080, 1.111] | 1.877 [1.842, 1.900] | 86.7 | 367.9 | ok |
| controlledburn-033 | 86.65 | 1.098 [1.085, 1.122] | 1.876 [1.852, 1.897] | 86.3 | 367.8 | ok |
| burnscars | 88.46 | 1.119 [1.100, 1.142] | 1.911 [1.885, 1.930] | 88.3 | 367.7 | ok |
| exactcover | 86.17 | 1.095 [1.077, 1.106] | 1.857 [1.826, 1.892] | 85.8 | 367.9 | ok |
| cbr | 209.14 | 2.646 [2.584, 2.826] | 4.480 [4.412, 4.751] | 209.0 | 524.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 297.74 | 8.50 | skarve | 10 | 10 | 125.83 |
| skarve-skv | 297.74 | 8.50 | terrio | 13 | 13 | 15.93 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 63.28 | — | 1.831 [1.766, 1.897] | 148.8 | 77.1 | ok |
| skarve-skv (P) | 33.59 | 0.546 [0.527, 0.566] | — | 118.1 | 35.4 | ok |
| exact-feature | 290.01 | 4.604 [4.454, 4.703] | 8.584 [7.988, 8.722] | 283.6 | 146.5 | ok |
| exact-raster | 204.31 | 3.212 [3.140, 3.285] | 6.061 [5.667, 6.137] | 246.1 | 163.1 | ok |
| gdal-feature | 188.00 | 2.979 [2.855, 3.049] | 5.540 [5.190, 5.654] | 181.8 | 145.3 | ok |
| gdal-raster | 174.18 | 2.766 [2.673, 2.817] | 5.160 [4.843, 5.245] | 268.2 | 180.6 | ok |
| terrio | 49.60 | 0.765 [0.706, 0.796] | 1.382 [1.291, 1.505] | 120.0 | 148.9 | ok |
| exactextractr | 405.77 | 6.384 [6.196, 6.702] | 12.091 [11.225, 12.492] | 398.0 | 659.2 | ok |
| controlledburn-rs | 74.17 | 1.171 [1.131, 1.197] | 2.207 [2.056, 2.221] | 182.9 | 378.2 | ok |
| controlledburn-033 | 73.97 | 1.170 [1.121, 1.214] | 2.183 [2.032, 2.223] | 182.6 | 377.6 | ok |
| burnscars | 72.95 | 1.164 [1.116, 1.179] | 2.163 [2.009, 2.215] | 192.0 | 372.6 | ok |
| exactcover | 66.14 | 1.050 [1.010, 1.074] | 1.951 [1.816, 1.996] | 165.0 | 372.5 | ok |
| cbr | 258.05 | 4.074 [3.977, 4.169] | 7.608 [6.806, 7.822] | 320.0 | 473.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.13 | 8.50 | skarve | 6 | 6 | 207.02 |
| skarve-skv | 167.13 | 8.50 | terrio | 11 | 13 | 5.04 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 116.03 | — | 1.424 [1.407, 1.427] | 115.9 | 58.7 | ok |
| skarve-skv (P) | 81.48 | 0.702 [0.701, 0.711] | — | 81.4 | 48.4 | ok |
| exact-feature | 269.75 | 2.330 [2.323, 2.342] | 3.315 [3.281, 3.323] | 269.7 | 122.5 | ok |
| exact-raster | 234.92 | 2.026 [1.958, 2.042] | 2.889 [2.763, 2.898] | 234.9 | 140.4 | ok |
| gdal-feature | 172.86 | 1.492 [1.487, 1.501] | 2.120 [2.108, 2.125] | 172.8 | 120.2 | ok |
| gdal-raster | 196.17 | 1.693 [1.688, 1.700] | 2.406 [2.391, 2.413] | 196.0 | 173.2 | ok |
| terrio | 87.60 | 0.754 [0.740, 0.761] | 1.070 [1.055, 1.074] | 87.5 | 140.6 | ok |
| exactextractr | 393.77 | 3.387 [3.329, 3.529] | 4.845 [4.727, 4.999] | 392.0 | 634.1 | ok |
| controlledburn-rs | 107.84 | 0.930 [0.923, 0.934] | 1.318 [1.308, 1.332] | 107.8 | 363.7 | ok |
| controlledburn-033 | 108.39 | 0.933 [0.928, 0.944] | 1.328 [1.315, 1.341] | 108.3 | 364.1 | ok |
| burnscars | 115.16 | 0.991 [0.983, 0.995] | 1.411 [1.380, 1.419] | 115.1 | 364.2 | ok |
| exactcover | 95.26 | 0.823 [0.807, 0.833] | 1.171 [1.143, 1.184] | 95.2 | 364.0 | ok |
| cbr | 304.95 | 2.630 [2.572, 2.657] | 3.751 [3.641, 3.785] | 305.0 | 451.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 297.74 | 8.50 | skarve | 9 | 9 | 143.10 |
| skarve-skv | 297.74 | 8.50 | terrio | 49 | none | -226.68 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.12 | — | 3.360 [3.328, 3.388] | 55.4 | 42.8 | ok |
| skarve-skv (P) | 16.41 | 0.298 [0.295, 0.300] | — | 17.4 | 27.6 | ok |
| exact-feature | 53.07 | 0.963 [0.953, 0.969] | 3.233 [3.219, 3.272] | 53.1 | 117.4 | ok |
| exact-raster | 33.79 | 0.612 [0.604, 0.622] | 2.060 [2.048, 2.085] | 75.7 | 143.6 | ok |
| gdal-feature | 49.23 | 0.893 [0.888, 0.905] | 3.003 [2.986, 3.043] | 49.0 | 119.4 | ok |
| gdal-raster | 60.90 | 1.102 [1.091, 1.125] | 3.699 [3.663, 3.759] | 151.2 | 179.0 | ok |
| terrio | 40.29 | 0.736 [0.696, 0.800] | 2.453 [2.340, 2.684] | 63.1 | 115.8 | ok |
| exactextractr | 58.28 | 1.057 [1.026, 1.150] | 3.531 [3.477, 3.872] | 84.0 | 672.3 | ok |
| controlledburn-rs | 29.22 | 0.528 [0.520, 0.537] | 1.778 [1.739, 1.798] | 54.6 | 297.5 | ok |
| controlledburn-033 | 29.35 | 0.532 [0.513, 0.541] | 1.793 [1.708, 1.815] | 54.8 | 297.1 | ok |
| burnscars | 27.56 | 0.495 [0.487, 0.509] | 1.676 [1.634, 1.712] | 57.1 | 298.7 | ok |
| exactcover | 27.28 | 0.495 [0.484, 0.501] | 1.659 [1.635, 1.691] | 55.1 | 305.9 | ok |
| cbr | 39.11 | 0.709 [0.673, 0.797] | 2.384 [2.290, 2.651] | 65.0 | 330.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 167.13 | 8.50 | skarve | 5 | 5 | 336.58 |
| skarve-skv | 167.13 | 8.50 | exactcover | 16 | none | -27.20 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.91 | — | 3.269 [3.233, 3.338] | 53.8 | 43.5 | ok |
| skarve-skv (P) | 16.49 | 0.306 [0.300, 0.309] | — | 16.4 | 26.8 | ok |
| exact-feature | 53.70 | 0.997 [0.983, 1.009] | 3.267 [3.232, 3.294] | 53.7 | 107.2 | ok |
| exact-raster | 66.26 | 1.204 [1.075, 1.237] | 4.001 [3.478, 4.084] | 66.2 | 135.3 | ok |
| gdal-feature | 48.19 | 0.896 [0.881, 0.902] | 2.926 [2.895, 2.962] | 48.1 | 110.4 | ok |
| gdal-raster | 86.43 | 1.601 [1.567, 1.613] | 5.231 [5.168, 5.274] | 86.3 | 171.2 | ok |
| terrio | 54.62 | 1.005 [0.997, 1.025] | 3.312 [3.240, 3.361] | 54.6 | 96.6 | ok |
| exactextractr | 76.37 | 1.377 [1.326, 1.536] | 4.616 [4.336, 4.885] | 77.0 | 657.4 | ok |
| controlledburn-rs | 48.73 | 0.898 [0.885, 0.915] | 2.934 [2.899, 2.992] | 48.7 | 286.6 | ok |
| controlledburn-033 | 49.02 | 0.908 [0.881, 0.915] | 2.957 [2.941, 2.980] | 48.9 | 286.8 | ok |
| burnscars | 49.39 | 0.913 [0.895, 0.922] | 2.982 [2.925, 3.034] | 49.4 | 288.0 | ok |
| exactcover | 47.80 | 0.887 [0.868, 0.892] | 2.900 [2.836, 2.909] | 47.7 | 288.2 | ok |
| cbr | 53.30 | 0.987 [0.970, 1.110] | 3.233 [3.115, 3.607] | 54.0 | 319.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 297.74 | 8.50 | skarve | 8 | 8 | 190.74 |
| skarve-skv | 297.74 | 8.50 | exactcover | 10 | 10 | 106.57 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.37 | — | 1.067 [1.048, 1.091] | 118.4 | 59.6 | ok |
| skarve-skv (P) | 34.13 | 0.937 [0.917, 0.954] | — | 119.0 | 38.0 | ok |
| exact-feature | 237.66 | 6.543 [6.308, 6.653] | 6.987 [6.882, 7.038] | 239.8 | 152.9 | ok |
| exact-raster | 160.08 | 4.410 [4.321, 4.463] | 4.699 [4.622, 4.742] | 184.5 | 147.5 | ok |
| gdal-feature | 75.21 | 2.055 [2.008, 2.091] | 2.179 [2.156, 2.225] | 82.3 | 128.0 | ok |
| gdal-raster | 63.26 | 1.744 [1.696, 1.772] | 1.850 [1.821, 1.888] | 130.9 | 167.6 | ok |
| terrio | 50.66 | 1.357 [1.339, 1.406] | 1.481 [1.423, 1.521] | 148.7 | 166.1 | ok |
| exactextractr | 505.51 | 13.786 [13.177, 14.054] | 14.725 [13.897, 15.134] | 532.0 | 936.0 | ok |
| controlledburn-rs | 73.36 | 2.030 [1.962, 2.062] | 2.159 [2.109, 2.186] | 155.3 | 407.0 | ok |
| controlledburn-033 | 72.29 | 2.003 [1.931, 2.026] | 2.118 [2.077, 2.169] | 154.8 | 406.6 | ok |
| burnscars | 75.39 | 2.054 [1.993, 2.158] | 2.191 [2.135, 2.288] | 184.6 | 390.0 | ok |
| exactcover | 56.72 | 1.538 [1.482, 1.592] | 1.650 [1.628, 1.685] | 112.5 | 396.8 | ok |
| cbr | 304.18 | 8.363 [5.293, 8.658] | 8.767 [5.651, 9.319] | 374.0 | 532.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 57.05 | 2.21 | skarve | 26 | none | -25.64 |
| skarve-skv | 57.05 | 2.21 | terrio | 4 | 4 | 154.78 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.10 | — | 1.118 [1.102, 1.131] | 89.0 | 63.0 | ok |
| skarve-skv (P) | 79.56 | 0.894 [0.884, 0.908] | — | 79.5 | 81.6 | ok |
| exact-feature | 223.53 | 2.500 [2.460, 2.534] | 2.791 [2.703, 2.842] | 223.5 | 123.0 | ok |
| exact-raster | 173.80 | 1.951 [1.921, 1.976] | 2.176 [2.145, 2.207] | 173.7 | 147.4 | ok |
| gdal-feature | 44.42 | 0.499 [0.494, 0.504] | 0.559 [0.554, 0.563] | 44.3 | 120.3 | ok |
| gdal-raster | 84.50 | 0.948 [0.936, 0.958] | 1.062 [0.978, 1.072] | 84.5 | 187.0 | ok |
| terrio | 99.81 | 1.120 [1.103, 1.146] | 1.254 [1.229, 1.268] | 99.7 | 147.8 | ok |
| exactextractr | 528.49 | 5.942 [5.673, 6.028] | 6.673 [6.238, 6.742] | 529.0 | 907.3 | ok |
| controlledburn-rs | 107.67 | 1.208 [1.199, 1.223] | 1.347 [1.334, 1.368] | 107.6 | 382.8 | ok |
| controlledburn-033 | 107.81 | 1.207 [1.201, 1.224] | 1.345 [1.326, 1.371] | 107.6 | 382.9 | ok |
| burnscars | 124.63 | 1.395 [1.368, 1.435] | 1.566 [1.545, 1.577] | 124.6 | 382.6 | ok |
| exactcover | 85.09 | 0.953 [0.933, 0.974] | 1.068 [1.050, 1.090] | 85.1 | 382.6 | ok |
| cbr | 339.74 | 3.757 [2.534, 3.974] | 4.017 [2.852, 4.332] | 340.0 | 503.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 100.31 | 2.21 | skarve | 11 | 12 | 11.22 |
| skarve-skv | 100.31 | 2.21 | gdal-feature | no finite | none | -565.12 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.50 | — | 0.979 [0.962, 1.023] | 49.5 | 42.9 | ok |
| skarve-skv (P) | 24.88 | 1.021 [0.977, 1.040] | — | 52.3 | 42.2 | ok |
| exact-feature | 46.93 | 1.938 [1.894, 2.215] | 1.902 [1.845, 2.136] | 46.9 | 95.6 | ok |
| exact-raster | 40.31 | 1.645 [1.636, 1.901] | 1.620 [1.588, 1.840] | 40.3 | 98.2 | ok |
| gdal-feature | 27.22 | 1.117 [1.085, 1.282] | 1.099 [1.060, 1.234] | 27.2 | 93.8 | ok |
| gdal-raster | 27.53 | 1.131 [1.103, 1.297] | 1.109 [1.080, 1.251] | 27.5 | 96.6 | ok |
| terrio | 35.52 | 1.491 [1.443, 1.661] | 1.428 [1.391, 1.626] | 124.3 | 89.5 | ok |
| exactextractr | 89.30 | 3.637 [3.548, 4.365] | 3.590 [3.505, 4.163] | 89.0 | 607.1 | ok |
| controlledburn-rs | 16.80 | 0.697 [0.663, 0.788] | 0.678 [0.663, 0.758] | 22.5 | 274.0 | ok |
| controlledburn-033 | 16.84 | 0.698 [0.660, 0.791] | 0.680 [0.659, 0.761] | 22.6 | 274.3 | ok |
| burnscars | 15.68 | 0.647 [0.628, 0.730] | 0.631 [0.610, 0.722] | 23.8 | 274.3 | ok |
| exactcover | 17.54 | 0.734 [0.690, 0.813] | 0.723 [0.678, 0.804] | 26.8 | 273.7 | ok |
| cbr | 19.55 | 0.824 [0.768, 0.936] | 0.779 [0.754, 0.925] | 25.0 | 266.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.22 | 0.12 | skarve | no finite | none | -13.12 |
| skarve-skv | 5.22 | 0.12 | burnscars | no finite | none | -114.26 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.21 | — | 0.982 [0.965, 1.008] | 38.2 | 43.3 | ok |
| skarve-skv (P) | 39.02 | 1.018 [0.992, 1.036] | — | 39.0 | 37.6 | ok |
| exact-feature | 46.88 | 1.228 [1.197, 1.256] | 1.201 [1.184, 1.233] | 46.8 | 95.6 | ok |
| exact-raster | 40.52 | 1.065 [1.035, 1.088] | 1.046 [1.025, 1.075] | 40.4 | 98.4 | ok |
| gdal-feature | 27.27 | 0.714 [0.695, 0.734] | 0.698 [0.690, 0.717] | 27.2 | 93.6 | ok |
| gdal-raster | 27.58 | 0.729 [0.714, 0.737] | 0.711 [0.703, 0.724] | 27.6 | 96.5 | ok |
| terrio | 84.51 | 2.217 [2.158, 2.245] | 2.168 [2.135, 2.221] | 84.5 | 85.9 | ok |
| exactextractr | 89.22 | 2.333 [2.300, 2.403] | 2.320 [2.245, 2.382] | 89.0 | 607.2 | ok |
| controlledburn-rs | 19.37 | 0.508 [0.485, 0.528] | 0.498 [0.487, 0.522] | 19.4 | 272.9 | ok |
| controlledburn-033 | 19.65 | 0.515 [0.493, 0.529] | 0.502 [0.495, 0.526] | 19.6 | 272.8 | ok |
| burnscars | 20.81 | 0.543 [0.526, 0.559] | 0.538 [0.513, 0.547] | 20.7 | 273.2 | ok |
| exactcover | 21.98 | 0.573 [0.556, 0.597] | 0.572 [0.550, 0.578] | 22.0 | 273.0 | ok |
| cbr | 21.85 | 0.578 [0.560, 0.603] | 0.563 [0.555, 0.598] | 22.0 | 264.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.27 | 0.12 | skarve | no finite | none | -13.31 |
| skarve-skv | 5.27 | 0.12 | controlledburn-rs | no finite | none | -258.85 |

## Rust coverage versions and R binding · [gha-52387503463-162043405260](https://github.com/FlorentCf/skarve/actions/runs/52387503463/job/162043405260)

Engine 3071aa403975049a5a64cbc714c989d969875615 • AMD EPYC 9V45 96-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.64 | — | 3.759 [3.626, 4.000] | 9.0 | 30.2 | ok |
| skarve-skv (P) | 2.30 | 0.266 [0.250, 0.276] | — | 2.6 | 24.6 | ok |
| exact-feature | 10.59 | 1.231 [1.189, 1.238] | 4.599 [4.427, 5.081] | 10.6 | 97.8 | ok |
| exact-raster | 15.56 | 1.780 [1.774, 1.859] | 6.726 [6.559, 7.392] | 45.2 | 142.2 | ok |
| gdal-feature | 10.64 | 1.228 [1.206, 1.249] | 4.590 [4.475, 4.842] | 10.6 | 97.4 | ok |
| gdal-raster | 41.15 | 4.628 [4.221, 4.864] | 17.676 [16.702, 18.811] | 114.9 | 178.3 | ok |
| terrio | 7.40 | 0.867 [0.838, 0.901] | 3.170 [3.113, 3.533] | 9.1 | 80.4 | ok |
| exactextractr | 22.48 | 2.624 [2.453, 2.727] | 9.769 [8.873, 11.046] | 23.0 | 587.2 | ok |
| controlledburn-rs | 11.23 | 1.293 [1.277, 1.330] | 4.822 [4.733, 5.120] | 11.2 | 264.3 | ok |
| controlledburn-033 | 11.36 | 1.310 [1.269, 1.338] | 4.882 [4.682, 5.075] | 11.4 | 264.0 | ok |
| burnscars | 11.34 | 1.291 [1.262, 1.327] | 4.873 [4.668, 5.042] | 11.3 | 264.2 | ok |
| exactcover | 11.27 | 1.302 [1.294, 1.318] | 4.884 [4.751, 5.107] | 11.3 | 264.2 | ok |
| cbr | 16.05 | 1.838 [1.806, 1.897] | 6.880 [6.650, 7.306] | 16.0 | 251.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 186.80 | 8.50 | skarve | 30 | none | -102.52 |
| skarve-skv | 186.80 | 8.50 | terrio | 37 | none | -115.87 |

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.88 | — | 3.875 [3.684, 4.105] | 8.8 | 36.7 | ok |
| skarve-skv (P) | 2.37 | 0.258 [0.244, 0.271] | — | 2.3 | 25.4 | ok |
| exact-feature | 10.81 | 1.194 [1.167, 1.240] | 4.626 [4.480, 4.887] | 10.7 | 97.8 | ok |
| exact-raster | 42.11 | 4.138 [3.550, 4.986] | 16.655 [13.703, 18.293] | 42.1 | 134.4 | ok |
| gdal-feature | 10.92 | 1.211 [1.162, 1.247] | 4.599 [4.499, 4.958] | 10.9 | 97.5 | ok |
| gdal-raster | 65.42 | 7.302 [6.965, 7.616] | 27.861 [26.819, 29.235] | 65.3 | 170.5 | ok |
| terrio | 6.98 | 0.781 [0.749, 0.825] | 2.972 [2.937, 3.205] | 6.9 | 80.2 | ok |
| exactextractr | 23.98 | 2.689 [2.593, 2.952] | 10.144 [9.875, 12.118] | 24.0 | 587.3 | ok |
| controlledburn-rs | 11.73 | 1.330 [1.270, 1.366] | 5.039 [4.880, 5.461] | 11.7 | 264.2 | ok |
| controlledburn-033 | 11.95 | 1.312 [1.274, 1.364] | 5.053 [4.991, 5.245] | 11.8 | 264.2 | ok |
| burnscars | 11.82 | 1.294 [1.250, 1.372] | 4.962 [4.875, 5.431] | 11.7 | 263.9 | ok |
| exactcover | 11.55 | 1.306 [1.270, 1.329] | 4.992 [4.809, 5.298] | 11.5 | 263.9 | ok |
| cbr | 16.79 | 1.845 [1.811, 2.026] | 7.293 [6.678, 7.737] | 17.0 | 251.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 315.01 | 8.50 | skarve | 49 | none | -225.81 |
| skarve-skv | 315.01 | 8.50 | terrio | 69 | none | -250.78 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.79 | — | 6.320 [6.049, 6.350] | 35.1 | 41.4 | ok |
| skarve-skv (P) | 5.50 | 0.158 [0.157, 0.165] | — | 5.8 | 24.6 | ok |
| exact-feature | 20.01 | 0.570 [0.563, 0.588] | 3.580 [3.487, 3.722] | 38.7 | 125.2 | ok |
| exact-raster | 20.68 | 0.596 [0.576, 0.613] | 3.769 [3.535, 3.910] | 49.3 | 151.8 | ok |
| gdal-feature | 19.24 | 0.554 [0.542, 0.573] | 3.513 [3.351, 3.640] | 38.0 | 130.4 | ok |
| gdal-raster | 44.30 | 1.267 [1.227, 1.292] | 7.997 [7.654, 8.140] | 116.2 | 180.4 | ok |
| terrio | 18.09 | 0.517 [0.496, 0.656] | 3.221 [3.132, 4.151] | 25.2 | 109.6 | ok |
| exactextractr | 35.62 | 1.017 [0.984, 1.106] | 6.443 [6.256, 7.025] | 55.0 | 639.2 | ok |
| controlledburn-rs | 19.94 | 0.569 [0.552, 0.589] | 3.583 [3.421, 3.755] | 38.6 | 294.8 | ok |
| controlledburn-033 | 19.82 | 0.565 [0.558, 0.595] | 3.563 [3.431, 3.763] | 38.3 | 292.2 | ok |
| burnscars | 19.39 | 0.554 [0.547, 0.571] | 3.490 [3.440, 3.626] | 37.9 | 296.1 | ok |
| exactcover | 22.21 | 0.634 [0.625, 0.676] | 4.001 [3.895, 4.286] | 40.2 | 293.9 | ok |
| cbr | 26.35 | 0.763 [0.687, 0.854] | 4.831 [4.270, 5.406] | 46.0 | 322.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 186.80 | 8.50 | skarve | 7 | 7 | 192.76 |
| skarve-skv | 186.80 | 8.50 | terrio | 15 | none | -2.09 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.61 | — | 6.079 [5.795, 6.234] | 33.6 | 41.3 | ok |
| skarve-skv (P) | 5.52 | 0.164 [0.160, 0.173] | — | 5.5 | 25.1 | ok |
| exact-feature | 35.82 | 1.068 [1.052, 1.088] | 6.469 [6.298, 6.544] | 35.7 | 109.4 | ok |
| exact-raster | 47.27 | 1.402 [1.145, 1.452] | 8.480 [7.112, 8.798] | 47.2 | 139.9 | ok |
| gdal-feature | 36.06 | 1.083 [1.056, 1.097] | 6.500 [6.321, 6.665] | 36.0 | 114.9 | ok |
| gdal-raster | 70.08 | 2.076 [2.056, 2.098] | 12.547 [12.129, 12.770] | 70.0 | 172.0 | ok |
| terrio | 25.11 | 0.758 [0.721, 0.775] | 4.483 [4.385, 4.807] | 25.0 | 96.9 | ok |
| exactextractr | 49.02 | 1.440 [1.364, 1.607] | 8.739 [8.499, 9.315] | 49.0 | 632.2 | ok |
| controlledburn-rs | 36.82 | 1.107 [1.086, 1.141] | 6.673 [6.471, 6.821] | 36.8 | 280.5 | ok |
| controlledburn-033 | 36.96 | 1.101 [1.088, 1.124] | 6.619 [6.428, 6.831] | 36.7 | 280.6 | ok |
| burnscars | 36.73 | 1.099 [1.081, 1.110] | 6.557 [6.403, 6.737] | 36.7 | 280.1 | ok |
| exactcover | 36.25 | 1.088 [1.063, 1.101] | 6.541 [6.337, 6.711] | 36.2 | 282.9 | ok |
| cbr | 42.39 | 1.194 [1.115, 1.432] | 7.297 [6.712, 8.248] | 42.0 | 317.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 315.01 | 8.50 | skarve | 12 | 12 | 49.44 |
| skarve-skv | 315.01 | 8.50 | terrio | 17 | none | -57.63 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.28 | — | 1.320 [1.251, 1.487] | 81.7 | 81.9 | ok |
| skarve-skv (P) | 27.18 | 0.757 [0.672, 0.800] | — | 52.6 | 33.8 | ok |
| exact-feature | 84.91 | 2.281 [2.142, 2.452] | 3.111 [3.052, 3.272] | 85.1 | 127.5 | ok |
| exact-raster | 59.95 | 1.593 [1.449, 1.754] | 2.206 [2.155, 2.240] | 89.2 | 144.7 | ok |
| gdal-feature | 75.87 | 1.999 [1.923, 2.180] | 2.769 [2.592, 2.852] | 76.2 | 129.5 | ok |
| gdal-raster | 70.49 | 1.837 [1.748, 2.071] | 2.599 [2.383, 2.676] | 138.4 | 180.3 | ok |
| terrio | 28.49 | 0.745 [0.697, 0.818] | 1.048 [0.994, 1.067] | 70.8 | 130.4 | ok |
| exactextractr | 116.22 | 3.229 [2.743, 3.576] | 4.287 [4.002, 4.530] | 145.0 | 952.6 | ok |
| controlledburn-rs | 37.11 | 0.983 [0.881, 1.151] | 1.355 [1.323, 1.413] | 77.7 | 378.1 | ok |
| controlledburn-033 | 36.78 | 0.966 [0.899, 1.037] | 1.337 [1.208, 1.400] | 76.9 | 376.9 | ok |
| burnscars | 37.01 | 0.983 [0.851, 1.093] | 1.333 [1.265, 1.413] | 80.4 | 377.1 | ok |
| exactcover | 36.21 | 0.941 [0.858, 1.050] | 1.322 [1.169, 1.353] | 77.7 | 374.4 | ok |
| cbr | 229.59 | 6.172 [4.756, 7.088] | 8.266 [7.078, 9.099] | 268.0 | 517.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 186.80 | 8.50 | skarve | 17 | none | -53.42 |
| skarve-skv | 186.80 | 8.50 | terrio | 143 | none | -175.96 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 73.03 | — | 1.641 [1.621, 1.683] | 73.0 | 53.6 | ok |
| skarve-skv (P) | 43.95 | 0.609 [0.594, 0.617] | — | 43.9 | 32.1 | ok |
| exact-feature | 87.46 | 1.201 [1.159, 1.219] | 1.974 [1.876, 2.022] | 87.4 | 120.4 | ok |
| exact-raster | 75.32 | 1.055 [1.010, 1.111] | 1.711 [1.676, 1.869] | 75.3 | 136.4 | ok |
| gdal-feature | 77.25 | 1.064 [1.043, 1.086] | 1.753 [1.709, 1.788] | 77.1 | 119.7 | ok |
| gdal-raster | 96.68 | 1.318 [1.166, 1.358] | 2.187 [2.012, 2.229] | 96.6 | 174.4 | ok |
| terrio | 53.43 | 0.746 [0.727, 0.787] | 1.238 [1.208, 1.299] | 53.3 | 133.4 | ok |
| exactextractr | 134.59 | 1.843 [1.680, 1.947] | 3.056 [2.825, 3.280] | 132.0 | 928.9 | ok |
| controlledburn-rs | 70.31 | 0.970 [0.933, 1.007] | 1.594 [1.517, 1.634] | 70.3 | 367.8 | ok |
| controlledburn-033 | 70.93 | 0.975 [0.947, 0.994] | 1.596 [1.523, 1.655] | 69.9 | 368.0 | ok |
| burnscars | 72.68 | 1.002 [0.975, 1.033] | 1.653 [1.583, 1.693] | 72.6 | 367.9 | ok |
| exactcover | 71.02 | 0.977 [0.959, 1.015] | 1.612 [1.523, 1.647] | 70.3 | 367.8 | ok |
| cbr | 214.56 | 2.954 [2.874, 3.192] | 4.832 [4.737, 5.317] | 214.0 | 524.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 315.01 | 8.50 | skarve | 11 | 11 | 85.37 |
| skarve-skv | 315.01 | 8.50 | terrio | 34 | none | -133.44 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 51.26 | — | 1.636 [1.516, 1.740] | 127.0 | 77.7 | ok |
| skarve-skv (P) | 31.06 | 0.611 [0.575, 0.659] | — | 107.1 | 35.4 | ok |
| exact-feature | 208.80 | 4.082 [3.777, 4.215] | 6.507 [6.075, 6.928] | 209.9 | 139.6 | ok |
| exact-raster | 173.97 | 3.341 [3.130, 3.574] | 5.634 [5.175, 5.718] | 203.3 | 162.8 | ok |
| gdal-feature | 140.53 | 2.727 [2.550, 2.824] | 4.461 [4.142, 4.564] | 142.4 | 135.2 | ok |
| gdal-raster | 146.92 | 2.875 [2.660, 3.028] | 4.721 [4.257, 4.933] | 221.7 | 180.6 | ok |
| terrio | 36.73 | 0.718 [0.656, 0.777] | 1.139 [1.114, 1.178] | 92.8 | 159.3 | ok |
| exactextractr | 341.58 | 6.454 [6.182, 6.942] | 10.841 [10.031, 11.358] | 343.0 | 650.7 | ok |
| controlledburn-rs | 59.36 | 1.150 [1.081, 1.204] | 1.850 [1.698, 1.990] | 142.3 | 377.9 | ok |
| controlledburn-033 | 59.42 | 1.123 [1.085, 1.223] | 1.872 [1.734, 1.993] | 141.2 | 378.0 | ok |
| burnscars | 57.41 | 1.118 [1.046, 1.185] | 1.829 [1.726, 1.881] | 152.6 | 372.9 | ok |
| exactcover | 52.15 | 1.002 [0.943, 1.037] | 1.656 [1.545, 1.722] | 129.3 | 372.2 | ok |
| cbr | 288.63 | 5.593 [5.039, 6.435] | 9.224 [8.398, 9.769] | 339.0 | 496.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 186.80 | 8.50 | skarve | 10 | 10 | 73.29 |
| skarve-skv | 186.80 | 8.50 | terrio | 33 | none | -115.03 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 109.63 | — | 1.385 [1.340, 1.399] | 109.5 | 58.6 | ok |
| skarve-skv (P) | 79.29 | 0.722 [0.715, 0.746] | — | 79.1 | 48.4 | ok |
| exact-feature | 211.84 | 1.936 [1.919, 1.974] | 2.664 [2.543, 2.704] | 211.8 | 122.6 | ok |
| exact-raster | 189.03 | 1.722 [1.701, 1.762] | 2.359 [2.301, 2.412] | 188.9 | 137.3 | ok |
| gdal-feature | 139.45 | 1.266 [1.247, 1.295] | 1.745 [1.702, 1.765] | 139.3 | 119.9 | ok |
| gdal-raster | 168.08 | 1.547 [1.514, 1.569] | 2.104 [2.057, 2.173] | 167.9 | 173.4 | ok |
| terrio | 71.50 | 0.650 [0.630, 0.668] | 0.895 [0.857, 0.917] | 71.4 | 144.0 | ok |
| exactextractr | 343.38 | 3.123 [2.983, 3.240] | 4.366 [3.958, 4.474] | 343.0 | 635.2 | ok |
| controlledburn-rs | 92.09 | 0.835 [0.810, 0.858] | 1.160 [1.092, 1.172] | 92.1 | 364.2 | ok |
| controlledburn-033 | 92.94 | 0.851 [0.821, 0.854] | 1.171 [1.100, 1.186] | 92.9 | 364.0 | ok |
| burnscars | 99.95 | 0.916 [0.873, 0.927] | 1.261 [1.167, 1.278] | 99.9 | 364.3 | ok |
| exactcover | 80.97 | 0.736 [0.716, 0.758] | 1.009 [0.956, 1.056] | 80.9 | 364.2 | ok |
| cbr | 323.69 | 2.952 [2.835, 3.065] | 4.088 [3.800, 4.198] | 323.0 | 452.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 315.01 | 8.50 | skarve | 11 | 10 | 99.94 |
| skarve-skv | 315.01 | 8.50 | terrio | no finite | none | -434.20 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.58 | — | 3.107 [3.053, 3.132] | 51.0 | 43.0 | ok |
| skarve-skv (P) | 16.35 | 0.322 [0.319, 0.328] | — | 17.4 | 27.5 | ok |
| exact-feature | 43.85 | 0.862 [0.842, 0.890] | 2.663 [2.617, 2.732] | 43.9 | 117.0 | ok |
| exact-raster | 28.34 | 0.558 [0.546, 0.651] | 1.701 [1.668, 1.876] | 58.6 | 143.7 | ok |
| gdal-feature | 38.38 | 0.761 [0.750, 0.871] | 2.357 [2.288, 2.725] | 38.5 | 117.5 | ok |
| gdal-raster | 49.19 | 0.966 [0.908, 1.073] | 2.973 [2.821, 3.070] | 117.3 | 179.2 | ok |
| terrio | 33.29 | 0.667 [0.639, 0.749] | 2.043 [1.985, 2.287] | 53.1 | 113.4 | ok |
| exactextractr | 48.73 | 0.974 [0.923, 1.099] | 2.960 [2.817, 3.297] | 69.0 | 672.2 | ok |
| controlledburn-rs | 23.78 | 0.470 [0.460, 0.505] | 1.453 [1.420, 1.567] | 43.3 | 296.9 | ok |
| controlledburn-033 | 24.09 | 0.476 [0.462, 0.495] | 1.476 [1.407, 1.507] | 43.7 | 297.4 | ok |
| burnscars | 23.01 | 0.451 [0.434, 0.475] | 1.378 [1.306, 1.455] | 45.9 | 301.0 | ok |
| exactcover | 21.64 | 0.433 [0.423, 0.445] | 1.343 [1.292, 1.389] | 43.9 | 302.5 | ok |
| cbr | 35.34 | 0.693 [0.606, 0.769] | 2.050 [1.850, 2.410] | 55.0 | 330.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 186.80 | 8.50 | skarve | 6 | 6 | 245.79 |
| skarve-skv | 186.80 | 8.50 | exactcover | 36 | none | -127.22 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 48.49 | — | 2.955 [2.925, 3.047] | 48.4 | 43.8 | ok |
| skarve-skv (P) | 16.51 | 0.338 [0.328, 0.342] | — | 16.5 | 26.9 | ok |
| exact-feature | 44.02 | 0.904 [0.880, 0.917] | 2.686 [2.634, 2.700] | 43.9 | 106.9 | ok |
| exact-raster | 42.89 | 0.882 [0.864, 0.894] | 2.615 [2.558, 2.651] | 42.7 | 137.9 | ok |
| gdal-feature | 40.54 | 0.827 [0.804, 0.844] | 2.463 [2.365, 2.501] | 40.5 | 110.2 | ok |
| gdal-raster | 74.69 | 1.533 [1.454, 1.561] | 4.523 [4.422, 4.570] | 74.6 | 171.2 | ok |
| terrio | 44.06 | 0.910 [0.872, 0.925] | 2.687 [2.570, 2.749] | 44.0 | 95.6 | ok |
| exactextractr | 63.59 | 1.314 [1.191, 1.502] | 3.898 [3.570, 4.402] | 64.0 | 657.0 | ok |
| controlledburn-rs | 42.14 | 0.857 [0.819, 0.886] | 2.547 [2.505, 2.579] | 41.5 | 286.8 | ok |
| controlledburn-033 | 41.88 | 0.859 [0.816, 0.868] | 2.538 [2.486, 2.566] | 41.8 | 287.1 | ok |
| burnscars | 42.53 | 0.872 [0.834, 0.892] | 2.582 [2.536, 2.607] | 42.2 | 288.1 | ok |
| exactcover | 40.26 | 0.825 [0.809, 0.846] | 2.454 [2.407, 2.491] | 40.2 | 288.2 | ok |
| cbr | 49.91 | 1.012 [0.953, 1.039] | 3.008 [2.842, 3.071] | 50.0 | 317.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 315.01 | 8.50 | skarve | 10 | 10 | 107.76 |
| skarve-skv | 315.01 | 8.50 | exactcover | 14 | none | -4.73 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.83 | — | 1.073 [1.040, 1.109] | 113.0 | 60.1 | ok |
| skarve-skv (P) | 32.53 | 0.932 [0.902, 0.961] | — | 113.2 | 36.7 | ok |
| exact-feature | 192.28 | 5.538 [5.380, 5.816] | 5.917 [5.754, 6.238] | 196.3 | 140.7 | ok |
| exact-raster | 147.04 | 4.201 [4.078, 4.407] | 4.565 [4.378, 4.714] | 165.6 | 147.7 | ok |
| gdal-feature | 66.18 | 1.913 [1.825, 1.953] | 2.033 [1.988, 2.132] | 73.2 | 124.4 | ok |
| gdal-raster | 58.65 | 1.681 [1.642, 1.754] | 1.795 [1.762, 1.860] | 117.3 | 167.6 | ok |
| terrio | 47.09 | 1.364 [1.281, 1.404] | 1.457 [1.404, 1.477] | 140.3 | 169.5 | ok |
| exactextractr | 492.30 | 13.664 [13.263, 14.799] | 14.869 [14.272, 15.784] | 514.0 | 932.1 | ok |
| controlledburn-rs | 61.83 | 1.800 [1.744, 1.829] | 1.901 [1.873, 1.944] | 133.5 | 403.7 | ok |
| controlledburn-033 | 61.79 | 1.785 [1.662, 1.843] | 1.883 [1.851, 1.940] | 132.6 | 403.8 | ok |
| burnscars | 60.24 | 1.724 [1.635, 1.789] | 1.864 [1.787, 1.894] | 150.8 | 393.7 | ok |
| exactcover | 46.15 | 1.319 [1.240, 1.377] | 1.419 [1.384, 1.456] | 97.5 | 395.0 | ok |
| cbr | 338.97 | 9.718 [5.067, 10.111] | 10.392 [5.675, 10.685] | 396.0 | 534.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 64.40 | 2.21 | skarve | 28 | none | -19.54 |
| skarve-skv | 64.40 | 2.21 | exactcover | 5 | 5 | 112.88 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 88.67 | — | 1.128 [1.030, 1.146] | 88.5 | 65.2 | ok |
| skarve-skv (P) | 78.86 | 0.887 [0.873, 0.971] | — | 78.8 | 105.4 | ok |
| exact-feature | 173.55 | 1.946 [1.872, 2.032] | 2.196 [2.004, 2.257] | 173.4 | 122.7 | ok |
| exact-raster | 156.62 | 1.766 [1.732, 1.855] | 1.994 [1.783, 2.080] | 156.3 | 147.3 | ok |
| gdal-feature | 41.49 | 0.465 [0.454, 0.477] | 0.525 [0.479, 0.533] | 41.4 | 120.2 | ok |
| gdal-raster | 85.86 | 0.968 [0.949, 0.986] | 1.094 [0.974, 1.130] | 85.8 | 186.9 | ok |
| terrio | 96.24 | 1.085 [1.064, 1.119] | 1.210 [1.092, 1.256] | 96.1 | 148.5 | ok |
| exactextractr | 512.46 | 5.764 [5.298, 6.136] | 6.453 [5.587, 6.806] | 512.0 | 900.1 | ok |
| controlledburn-rs | 94.60 | 1.066 [1.048, 1.139] | 1.199 [1.098, 1.268] | 94.5 | 382.7 | ok |
| controlledburn-033 | 94.17 | 1.072 [1.059, 1.123] | 1.206 [1.092, 1.257] | 93.9 | 382.9 | ok |
| burnscars | 111.27 | 1.255 [1.218, 1.276] | 1.426 [1.262, 1.442] | 111.2 | 382.1 | ok |
| exactcover | 74.86 | 0.846 [0.814, 0.861] | 0.957 [0.864, 0.968] | 74.8 | 382.1 | ok |
| cbr | 361.40 | 4.008 [2.461, 4.156] | 3.559 [2.833, 4.671] | 361.0 | 503.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 108.02 | 2.21 | skarve | 12 | none | -18.46 |
| skarve-skv | 108.02 | 2.21 | gdal-feature | no finite | none | -628.85 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.00 | — | 0.970 [0.871, 1.076] | 40.9 | 39.8 | ok |
| skarve-skv (P) | 21.05 | 1.030 [0.929, 1.148] | — | 44.9 | 40.6 | ok |
| exact-feature | 39.52 | 1.974 [1.778, 2.018] | 1.872 [1.741, 1.975] | 39.5 | 95.5 | ok |
| exact-raster | 37.47 | 1.887 [1.718, 1.920] | 1.815 [1.647, 1.884] | 37.5 | 98.4 | ok |
| gdal-feature | 25.34 | 1.252 [1.132, 1.298] | 1.214 [1.103, 1.262] | 25.3 | 93.7 | ok |
| gdal-raster | 25.64 | 1.273 [1.167, 1.309] | 1.251 [1.132, 1.276] | 25.7 | 96.7 | ok |
| terrio | 30.84 | 1.553 [1.390, 1.569] | 1.496 [1.361, 1.536] | 106.7 | 89.9 | ok |
| exactextractr | 81.39 | 4.110 [3.710, 4.311] | 3.864 [3.656, 4.328] | 81.0 | 607.1 | ok |
| controlledburn-rs | 17.07 | 0.840 [0.787, 0.866] | 0.790 [0.748, 0.854] | 22.2 | 274.3 | ok |
| controlledburn-033 | 16.95 | 0.811 [0.770, 0.860] | 0.816 [0.727, 0.855] | 21.9 | 274.1 | ok |
| burnscars | 17.36 | 0.857 [0.820, 0.893] | 0.834 [0.770, 0.880] | 24.7 | 274.1 | ok |
| exactcover | 17.49 | 0.879 [0.803, 0.899] | 0.820 [0.770, 0.895] | 26.1 | 273.7 | ok |
| cbr | 20.94 | 1.045 [0.990, 1.086] | 0.980 [0.922, 1.072] | 26.0 | 266.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.33 | 0.12 | skarve | no finite | none | -17.21 |
| skarve-skv | 6.33 | 0.12 | controlledburn-033 | no finite | none | -65.99 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.13 | — | 0.944 [0.931, 0.975] | 38.1 | 47.7 | ok |
| skarve-skv (P) | 39.87 | 1.059 [1.025, 1.074] | — | 39.8 | 38.0 | ok |
| exact-feature | 41.41 | 1.087 [1.059, 1.120] | 1.033 [1.016, 1.052] | 41.3 | 95.6 | ok |
| exact-raster | 38.75 | 1.018 [0.986, 1.044] | 0.962 [0.945, 0.985] | 38.6 | 98.2 | ok |
| gdal-feature | 26.12 | 0.685 [0.675, 0.701] | 0.649 [0.636, 0.664] | 26.1 | 93.6 | ok |
| gdal-raster | 26.82 | 0.700 [0.686, 0.718] | 0.671 [0.643, 0.682] | 26.8 | 96.7 | ok |
| terrio | 74.09 | 1.936 [1.877, 1.991] | 1.835 [1.792, 1.886] | 73.9 | 85.8 | ok |
| exactextractr | 87.20 | 2.281 [2.197, 2.415] | 2.178 [2.133, 2.257] | 87.0 | 607.1 | ok |
| controlledburn-rs | 18.10 | 0.463 [0.448, 0.488] | 0.443 [0.429, 0.466] | 18.0 | 272.7 | ok |
| controlledburn-033 | 20.64 | 0.535 [0.515, 0.559] | 0.516 [0.493, 0.545] | 20.5 | 272.8 | ok |
| burnscars | 19.71 | 0.518 [0.489, 0.531] | 0.497 [0.470, 0.509] | 19.7 | 273.2 | ok |
| exactcover | 22.70 | 0.600 [0.574, 0.617] | 0.565 [0.542, 0.586] | 22.7 | 273.3 | ok |
| cbr | 24.33 | 0.635 [0.612, 0.670] | 0.602 [0.585, 0.632] | 24.0 | 264.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6.31 | 0.12 | skarve | no finite | none | -26.62 |
| skarve-skv | 6.31 | 0.12 | controlledburn-rs | no finite | none | -295.86 |

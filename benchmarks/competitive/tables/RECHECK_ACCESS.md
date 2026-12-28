# Startup, handle reuse, memory and scaling · `3071aa4`

[Report](../RECHECK.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/recheck/export/cells.csv) · [Paired records](../data/recheck/export/pairs.csv) · [Preprocessing](../data/recheck/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/recheck/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Package defaults · [defaults](../data/recheck/public/defaults/measured/defaults)

Intel(R) Xeon(R) 6975P-C · Package defaults · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 11.00 | — | 3.888 [3.763, 4.272] | 11.2 | 151.3 | ok |
| skarve-skv (P) | 2.80 | 0.257 [0.234, 0.266] | — | 3.0 | 145.3 | ok |
| exact-feature | 13.02 | 1.174 [1.163, 1.212] | 4.620 [4.327, 5.005] | 13.0 | 97.3 | ok |
| gdal-feature | 13.08 | 1.195 [1.151, 1.234] | 4.719 [4.339, 4.927] | 13.1 | 97.1 | ok |
| exactextractr | 25.04 | 2.285 [2.214, 2.374] | 9.229 [8.452, 10.810] | 25.0 | 587.8 | ok |
| terra | 79.25 | — | — | 79.0 | 243.9 | different definition · Ellipsoidal cell fraction · max scaled error 4.47e-09 |
| terra-latest | 78.46 | — | — | 79.0 | 246.8 | different definition · Ellipsoidal cell fraction · max scaled error 4.47e-09 |
| terrio | 10.65 | 0.984 [0.932, 1.002] | 3.812 [3.695, 4.096] | 11.8 | 80.0 | ok |
| cogzilla | 3.57 | 0.324 [0.315, 0.335] | 1.293 [1.185, 1.345] | 3.6 | 250.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 21 | none | -58.78 |
| skarve-skv | 166.64 | 8.50 | cogzilla | 215 | none | -156.40 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.94 | — | 6.268 [6.093, 6.475] | 39.1 | 162.2 | ok |
| skarve-skv (P) | 6.26 | 0.160 [0.154, 0.164] | — | 6.5 | 145.2 | ok |
| exact-feature | 46.23 | 1.194 [1.151, 1.271] | 7.543 [7.275, 7.922] | 46.2 | 115.1 | ok |
| gdal-feature | 45.98 | 1.201 [1.144, 1.212] | 7.359 [7.217, 8.003] | 46.0 | 114.8 | ok |
| exactextractr | 56.86 | 1.464 [1.420, 1.600] | 9.228 [8.937, 10.358] | 56.0 | 613.7 | ok |
| terra | 37,349.04 | — | — | 37,347.0 | 1,251.1 | different definition · Ellipsoidal cell fraction · max scaled error 5.08e-11 |
| terra-latest | 37,347.34 | — | — | 37,345.0 | 1,218.3 | different definition · Ellipsoidal cell fraction · max scaled error 5.08e-11 |
| terrio | 25.47 | 0.650 [0.631, 0.680] | 4.007 [3.933, 4.291] | 35.7 | 112.4 | ok |
| cogzilla | 25.64 | 0.662 [0.627, 0.667] | 4.149 [3.966, 4.298] | 25.7 | 274.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 6 | 6 | 260.01 |
| skarve-skv | 166.64 | 8.50 | terrio | 9 | 9 | 89.59 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.10 | — | 1.556 [1.320, 1.581] | 96.0 | 190.4 | ok |
| skarve-skv (P) | 31.06 | 0.643 [0.632, 0.758] | — | 59.3 | 156.7 | ok |
| exact-feature | 109.10 | 2.362 [2.203, 2.691] | 3.519 [3.492, 3.666] | 109.1 | 119.7 | ok |
| gdal-feature | 96.48 | 2.087 [1.899, 2.368] | 3.109 [3.075, 3.248] | 96.5 | 119.8 | ok |
| exactextractr | 170.72 | 3.951 [3.476, 4.123] | 5.582 [5.271, 6.106] | 171.0 | 925.1 | ok |
| terra | 17,861.77 | — | — | 17,860.0 | 258.6 | different definition · Ellipsoidal cell fraction · max scaled error 1.66e-08 |
| terra-latest | 17,765.23 | — | — | 17,762.0 | 261.0 | different definition · Ellipsoidal cell fraction · max scaled error 1.66e-08 |
| terrio | 38.81 | 0.901 [0.734, 1.023] | 1.279 [1.175, 1.402] | 93.8 | 138.1 | ok |
| cogzilla | 151.01 | 3.267 [3.075, 3.694] | 4.866 [4.819, 5.084] | 151.0 | 264.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 12 | 11 | 24.06 |
| skarve-skv | 166.64 | 8.50 | terrio | 22 | none | -51.56 |

## Package defaults on additional geographic grids · [default-geo](../data/recheck/public/defaults/measured/default-geo)

Intel(R) Xeon(R) 6975P-C · Package defaults · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 56.35 | — | 3.311 [3.210, 3.322] | 56.6 | 165.7 | ok |
| skarve-skv (P) | 17.17 | 0.302 [0.301, 0.312] | — | 18.1 | 150.2 | ok |
| exact-feature | 53.53 | 0.950 [0.946, 0.957] | 3.128 [3.093, 3.164] | 53.5 | 106.8 | ok |
| gdal-feature | 51.18 | 0.903 [0.897, 0.935] | 2.989 [2.925, 3.048] | 51.2 | 108.8 | ok |
| exactextractr | 76.66 | 1.381 [1.266, 1.449] | 4.478 [4.197, 4.812] | 77.0 | 649.3 | ok |
| terrio | 40.78 | 0.709 [0.700, 0.806] | 2.346 [2.260, 2.684] | 64.4 | 115.3 | ok |
| cogzilla | 40.54 | 0.718 [0.714, 0.730] | 2.358 [2.340, 2.379] | 40.5 | 261.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 5 | 5 | 341.18 |
| skarve-skv | 166.64 | 8.50 | cogzilla | 8 | 8 | 135.98 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.80 | — | 0.930 [0.846, 0.970] | 44.0 | 160.4 | ok |
| skarve-skv (P) | 23.39 | 1.075 [1.031, 1.182] | — | 47.9 | 161.8 | ok |
| exact-feature | 46.88 | 2.146 [2.121, 2.171] | 1.988 [1.799, 2.112] | 46.9 | 94.9 | ok |
| gdal-feature | 27.21 | 1.245 [1.227, 1.265] | 1.162 [1.045, 1.208] | 27.2 | 93.2 | ok |
| exactextractr | 88.53 | 4.074 [3.919, 4.100] | 3.798 [3.513, 3.906] | 88.0 | 601.3 | ok |
| terrio | 36.05 | 1.639 [1.620, 1.666] | 1.522 [1.386, 1.579] | 124.5 | 89.2 | ok |
| cogzilla | 76.29 | 3.474 [3.423, 3.516] | 3.248 [2.925, 3.370] | 76.3 | 245.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.49 | 0.12 | skarve | no finite | none | -34.59 |
| skarve-skv | 5.49 | 0.12 | gdal-feature | 2 | 3 | 33.10 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.27 | — | 0.993 [0.943, 1.062] | 4.8 | 145.7 | ok |
| skarve-skv (P) | 4.23 | 1.008 [0.942, 1.061] | — | 4.7 | 146.1 | ok |
| exact-feature | 5.14 | 1.235 [1.189, 1.322] | 1.246 [1.201, 1.279] | 5.1 | 91.8 | ok |
| gdal-feature | 4.95 | 1.142 [1.105, 1.232] | 1.170 [1.093, 1.210] | 5.0 | 91.2 | ok |
| exactextractr | 19.87 | 4.825 [4.510, 5.745] | 4.775 [4.528, 5.417] | 20.0 | 588.4 | ok |
| terrio | 3.58 | 0.871 [0.779, 0.938] | 0.862 [0.823, 0.913] | 7.2 | 71.0 | ok |
| cogzilla | 8.44 | 2.000 [1.893, 2.120] | 1.985 [1.916, 2.043] | 8.4 | 243.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4.18 | 0.06 | skarve | 106 | none | -4.17 |
| skarve-skv | 4.18 | 0.06 | terrio | no finite | none | -12.07 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.63 | — | 1.857 [1.806, 1.916] | 147.8 | 195.1 | ok |
| skarve-skv (P) | 33.89 | 0.539 [0.522, 0.554] | — | 119.1 | 155.6 | ok |
| exact-feature | 269.81 | 4.332 [4.135, 4.373] | 7.961 [7.830, 8.096] | 269.8 | 122.0 | ok |
| gdal-feature | 172.06 | 2.763 [2.609, 2.785] | 5.079 [4.985, 5.133] | 172.1 | 119.8 | ok |
| exactextractr | 393.74 | 6.303 [5.962, 6.767] | 11.618 [11.343, 11.872] | 394.0 | 635.1 | ok |
| terrio | 53.55 | 0.802 [0.725, 0.880] | 1.497 [1.349, 1.621] | 129.0 | 150.9 | ok |
| cogzilla | 394.55 | 6.317 [6.034, 6.458] | 11.642 [11.510, 11.750] | 394.5 | 274.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 6 | 6 | 208.19 |
| skarve-skv | 166.64 | 8.50 | terrio | 9 | 10 | 49.03 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.50 | — | 1.063 [1.045, 1.080] | 117.1 | 180.0 | ok |
| skarve-skv (P) | 33.40 | 0.941 [0.926, 0.957] | — | 117.7 | 157.5 | ok |
| exact-feature | 219.19 | 6.145 [6.026, 6.232] | 6.522 [6.467, 6.637] | 219.2 | 121.5 | ok |
| gdal-feature | 43.85 | 1.237 [1.217, 1.252] | 1.315 [1.308, 1.324] | 43.9 | 118.9 | ok |
| exactextractr | 533.10 | 14.840 [13.735, 15.288] | 15.714 [15.079, 16.161] | 532.0 | 900.0 | ok |
| terrio | 51.28 | 1.433 [1.410, 1.449] | 1.536 [1.497, 1.554] | 146.7 | 168.8 | ok |
| cogzilla | 455.13 | 12.776 [12.538, 12.959] | 13.628 [13.431, 13.713] | 455.1 | 291.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 57.08 | 2.21 | skarve | 28 | none | -29.60 |
| skarve-skv | 57.08 | 2.21 | gdal-feature | 6 | 5 | 84.88 |

## Package defaults on projected satellite imagery · [default-satellite](../data/recheck/public/defaults/measured/default-satellite)

Intel(R) Xeon(R) 6975P-C · Package defaults · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 16.22 | — | 1.097 [1.066, 1.304] | 46.0 | 157.9 | ok |
| skarve-skv (P) | 14.73 | 0.912 [0.767, 0.938] | — | 39.8 | 149.5 | ok |
| exact-feature | 56.85 | 3.508 [3.425, 3.574] | 3.871 [3.701, 4.561] | 56.9 | 118.9 | ok |
| gdal-feature | 53.41 | 3.292 [3.232, 3.345] | 3.649 [3.509, 4.263] | 53.4 | 115.5 | ok |
| exactextractr | 427.81 | 26.267 [9.142, 27.723] | 25.077 [11.843, 29.950] | 428.0 | 739.6 | ok |
| terra-latest | 628.35 | 39.045 [38.138, 39.666] | 49.095 [42.400, 49.955] | 628.0 | 405.5 | ok |
| terrio | 24.15 | 1.506 [1.458, 1.549] | 1.699 [1.604, 1.964] | 58.5 | 98.6 | ok |
| cogzilla | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 171.62 | 10.65 | skarve | 116 | none | -143.23 |
| skarve-skv | 171.62 | 10.65 | terrio | 19 | none | -38.60 |

## Prepared zones · [prepared](../data/recheck/public/defaults/measured/prepared)

Intel(R) Xeon(R) 6975P-C · Prepared zones · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 10.68 | — | 4.050 [3.867, 4.180] | 10.9 | 230.2 | ok |
| skarve-skv (P) | 2.67 | 0.247 [0.239, 0.259] | — | 2.9 | 224.2 | ok |
| exact-feature | 10.99 | 1.030 [0.988, 1.051] | 4.145 [3.832, 4.307] | 11.0 | 100.2 | ok |
| exact-raster | 18.35 | 1.721 [1.626, 1.892] | 6.881 [6.559, 7.516] | 60.1 | 144.3 | ok |
| gdal-feature | 10.93 | 1.037 [0.975, 1.052] | 4.123 [3.851, 4.247] | 10.9 | 97.0 | ok |
| gdal-raster | 48.91 | 4.627 [4.430, 4.771] | 18.517 [17.808, 19.107] | 143.4 | 181.6 | ok |
| exactextractr | 21.90 | 2.044 [1.987, 2.198] | 8.345 [7.847, 8.624] | 22.0 | 587.0 | ok |
| terra-latest-grid | 17.47 | 1.660 [1.610, 1.708] | 6.634 [6.511, 6.991] | 18.0 | 237.3 | ok |
| terrio | 9.46 | 0.898 [0.838, 0.940] | 3.612 [3.393, 3.779] | 9.5 | 79.9 | ok |
| cogzilla | 11.55 | 1.088 [1.030, 1.111] | 4.346 [3.984, 4.533] | 11.7 | 251.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 21 | none | -62.18 |
| skarve-skv | 166.64 | 8.50 | terrio | 25 | none | -75.78 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 39.51 | — | 6.566 [6.457, 6.647] | 39.6 | 241.4 | ok |
| skarve-skv (P) | 6.01 | 0.152 [0.150, 0.155] | — | 6.2 | 225.0 | ok |
| exact-feature | 25.23 | 0.635 [0.624, 0.663] | 4.212 [4.104, 4.308] | 51.0 | 127.3 | ok |
| exact-raster | 25.81 | 0.653 [0.645, 0.670] | 4.274 [4.182, 4.411] | 67.8 | 145.9 | ok |
| gdal-feature | 24.32 | 0.619 [0.609, 0.633] | 4.046 [3.995, 4.201] | 50.2 | 136.5 | ok |
| gdal-raster | 55.77 | 1.412 [1.389, 1.438] | 9.311 [9.074, 9.448] | 152.6 | 186.2 | ok |
| exactextractr | 39.09 | 1.000 [0.979, 1.105] | 6.589 [6.399, 7.447] | 65.0 | 624.6 | ok |
| terra-latest-grid | 95.29 | 2.427 [2.385, 2.672] | 15.932 [15.792, 17.784] | 95.0 | 266.1 | ok |
| terrio | 25.57 | 0.640 [0.589, 0.728] | 4.246 [3.879, 4.873] | 34.3 | 109.3 | ok |
| cogzilla | 41.68 | 1.049 [1.039, 1.086] | 6.949 [6.870, 7.086] | 67.8 | 340.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 5 | 5 | 267.55 |
| skarve-skv | 166.64 | 8.50 | gdal-feature | 10 | 9 | 73.04 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 41.96 | — | 1.311 [1.281, 1.483] | 88.1 | 269.4 | ok |
| skarve-skv (P) | 31.67 | 0.763 [0.674, 0.781] | — | 59.1 | 237.6 | ok |
| exact-feature | 100.51 | 2.430 [2.113, 2.480] | 3.190 [3.142, 3.211] | 100.7 | 139.1 | ok |
| exact-raster | 72.01 | 1.731 [1.493, 1.788] | 2.280 [2.237, 2.339] | 113.6 | 148.9 | ok |
| gdal-feature | 89.56 | 2.172 [1.827, 2.200] | 2.830 [2.763, 2.873] | 87.6 | 134.0 | ok |
| gdal-raster | 92.34 | 2.176 [1.927, 2.267] | 2.889 [2.827, 2.947] | 185.8 | 185.9 | ok |
| exactextractr | 140.16 | 3.404 [2.841, 3.714] | 4.505 [4.317, 4.772] | 182.0 | 980.9 | ok |
| terra-latest-grid | 2,880.95 | 69.786 [67.292, 71.219] | 93.666 [89.995, 102.644] | 2,881.0 | 247.2 | ok |
| terrio | 38.95 | 0.884 [0.779, 0.993] | 1.253 [1.125, 1.339] | 93.6 | 144.2 | ok |
| cogzilla | 185.15 | 4.404 [3.844, 4.565] | 5.841 [5.634, 5.896] | 185.4 | 266.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 17 | none | -12.55 |
| skarve-skv | 166.64 | 8.50 | terrio | 23 | none | -71.94 |

## Resident raster · [resident](../data/recheck/public/methods/measured/resident)

AMD EPYC 7763 64-Core Processor · Resident raster · [driver](https://github.com/FlorentCf/skarve/commit/3ca9e029a8bae4fd121a4ae541d0c1c9c5a0d271)

[Workflow 52344814237](https://github.com/FlorentCf/skarve/actions/runs/52344814237) · [Measured build and worker](../data/recheck/public/methods/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Service calls | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.12 | — | 0.820 [0.768, 0.832] | 2.5 | 226.2 | — | — | ok |
| skarve-skv (P) | 2.59 | 1.220 [1.203, 1.302] | — | 2.9 | 224.6 | — | — | ok |
| exact-feature | 0.99 | 0.472 [0.440, 0.506] | 0.382 [0.361, 0.405] | 1.0 | 99.0 | — | — | ok |
| exact-raster | 19.04 | 9.318 [8.857, 9.511] | 7.305 [7.150, 7.764] | 63.0 | 147.1 | — | — | ok |
| gdal-feature | 1.02 | 0.474 [0.461, 0.534] | 0.386 [0.378, 0.415] | 1.0 | 97.1 | — | — | ok |
| gdal-raster | 55.32 | 26.428 [25.655, 28.222] | 21.394 [20.638, 22.480] | 165.1 | 180.5 | — | — | ok |
| exactextractr | 21.47 | 10.168 [9.983, 11.121] | 8.290 [8.096, 8.567] | 21.0 | 581.0 | — | — | ok |
| terra-latest-grid | 19.97 | 9.335 [7.393, 10.436] | 7.608 [6.123, 8.538] | 20.0 | 237.1 | — | — | ok |
| terrio | 0.48 | 0.231 [0.211, 0.251] | 0.183 [0.171, 0.203] | 0.5 | 98.2 | — | — | ok |
| cogzilla | 1.02 | 0.483 [0.475, 0.512] | 0.397 [0.381, 0.407] | 1.0 | 247.8 | — | — | ok |
| sabre | 39.02 | 18.403 [18.165, 18.797] | 15.014 [14.655, 15.569] | 40.4 | 44.5 | 1.00 | 15.11 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 220.52 | 8.50 | skarve | no finite | none | -227.10 |
| skarve-skv | 220.52 | 8.50 | terrio | no finite | none | -248.11 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Service calls | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.23 | — | 0.438 [0.420, 0.446] | 3.6 | 232.7 | — | — | ok |
| skarve-skv (P) | 7.43 | 2.281 [2.240, 2.379] | — | 7.8 | 224.8 | — | — | ok |
| exact-feature | 9.15 | 2.817 [2.726, 2.852] | 1.234 [1.185, 1.266] | 9.3 | 121.3 | — | — | ok |
| exact-raster | 27.00 | 8.374 [8.174, 9.340] | 3.599 [3.538, 3.752] | 71.9 | 152.9 | — | — | ok |
| gdal-feature | 7.92 | 2.462 [2.370, 2.529] | 1.063 [1.042, 1.084] | 8.2 | 121.4 | — | — | ok |
| gdal-raster | 62.13 | 19.167 [18.784, 20.573] | 8.389 [8.281, 8.457] | 173.2 | 186.5 | — | — | ok |
| exactextractr | 40.54 | 12.775 [11.764, 15.276] | 5.446 [5.154, 5.932] | 69.0 | 603.8 | — | — | ok |
| terra-latest-grid | 133.92 | 42.009 [40.598, 51.049] | 18.175 [17.845, 18.417] | 134.0 | 265.2 | — | — | ok |
| terrio | 6.10 | 1.883 [1.852, 1.942] | 0.820 [0.814, 0.838] | 6.3 | 103.1 | — | — | ok |
| cogzilla | 25.84 | 7.953 [7.884, 8.343] | 3.483 [3.451, 3.564] | 25.9 | 287.8 | — | — | ok |
| sabre | 119.58 | 36.736 [34.969, 38.578] | 16.063 [15.281, 16.290] | 120.4 | 44.6 | 1.00 | 24.77 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 220.52 | 8.50 | skarve | no finite | none | -275.54 |
| skarve-skv | 220.52 | 8.50 | terrio | no finite | none | -236.60 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Service calls | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.79 | — | 1.042 [0.901, 1.532] | 77.7 | 273.1 | — | — | ok |
| skarve-skv (P) | 42.48 | 0.960 [0.653, 1.109] | — | 83.0 | 237.6 | — | — | ok |
| exact-feature | 88.29 | 1.893 [1.346, 2.269] | 2.075 [2.034, 2.134] | 88.7 | 120.4 | — | — | ok |
| exact-raster | 91.28 | 1.958 [1.400, 2.424] | 2.146 [2.116, 2.287] | 136.2 | 148.7 | — | — | ok |
| gdal-feature | 60.50 | 1.298 [0.919, 1.533] | 1.416 [1.389, 1.450] | 61.1 | 117.2 | — | — | ok |
| gdal-raster | 108.34 | 2.285 [1.647, 2.743] | 2.564 [2.490, 2.647] | 219.5 | 183.1 | — | — | ok |
| exactextractr | 180.98 | 4.126 [2.761, 4.911] | 4.254 [4.195, 4.392] | 225.0 | 960.6 | — | — | ok |
| terra-latest-grid | 2,990.03 | 74.306 [47.564, 79.094] | 72.218 [70.162, 88.311] | 2,991.0 | 247.5 | — | — | ok |
| terrio | 20.58 | 0.445 [0.323, 0.525] | 0.487 [0.476, 0.495] | 74.8 | 113.7 | — | — | ok |
| cogzilla | 207.52 | 4.436 [3.167, 5.393] | 4.882 [4.795, 4.958] | 207.5 | 263.3 | — | — | ok |
| sabre | 9,479.81 | 202.587 [144.640, 240.194] | 223.116 [218.651, 227.881] | 9,503.8 | 50.9 | 256.00 | 20.99 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 220.52 | 8.50 | skarve | 52 | none | -98.55 |
| skarve-skv | 220.52 | 8.50 | terrio | no finite | none | -499.34 |

## Sessions of 25 queries · [interactive](../data/recheck/public/methods/measured/interactive)

AMD EPYC 7763 64-Core Processor · Persistent session · [driver](https://github.com/FlorentCf/skarve/commit/3ca9e029a8bae4fd121a4ae541d0c1c9c5a0d271)

[Workflow 52344814237](https://github.com/FlorentCf/skarve/actions/runs/52344814237) · [Measured build and worker](../data/recheck/public/methods/receipt.json)

### visit · 25 different stores · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Service calls | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 101.29 | — | 3.267 [3.235, 3.288] | 101.5 | 159.7 | 10.50 | 0.57 | 18.37 | — | — | ok |
| skarve-skv (P) | 30.96 | 0.306 [0.304, 0.309] | — | 30.9 | 136.3 | 1.12 | 1.09 | 1.95 | — | — | ok |
| exact-feature | 59.24 | 0.589 [0.576, 0.642] | 1.911 [1.851, 2.129] | 59.3 | 129.7 | 10.71 | 0.77 | 11.36 | — | — | ok |
| exact-raster | 473.52 | 4.670 [4.652, 4.719] | 15.261 [15.160, 15.455] | 1,552.7 | 139.8 | 19.24 | 18.64 | 19.88 | — | — | ok |
| gdal-feature | 62.98 | 0.623 [0.615, 0.644] | 2.042 [2.014, 2.112] | 63.1 | 132.3 | 11.81 | 0.68 | 12.18 | — | — | ok |
| gdal-raster | 1,235.56 | 12.256 [12.098, 12.322] | 39.917 [39.643, 40.038] | 3,777.1 | 177.0 | 49.56 | 48.93 | 51.04 | — | — | ok |
| exactextractr | 522.18 | 5.184 [5.092, 5.287] | 16.874 [16.685, 17.200] | 542.0 | 615.3 | 21.39 | 20.50 | 22.65 | — | — | ok |
| terra-latest-grid | 472.55 | 4.644 [4.457, 5.246] | 15.230 [14.540, 17.262] | 473.0 | 245.0 | 16.23 | 17.28 | 30.24 | — | — | ok |
| terrio | 26.13 | 0.261 [0.251, 0.286] | 0.851 [0.827, 0.938] | 70.0 | 124.4 | 1.34 | 0.32 | 0.36 | — | — | ok |
| cogzilla | 66.76 | 0.662 [0.656, 0.667] | 2.166 [2.150, 2.172] | 67.2 | 263.4 | 12.26 | 0.91 | 12.73 | — | — | ok |
| sabre | 961.25 | 9.538 [9.448, 9.583] | 31.099 [30.956, 31.284] | 969.0 | 45.1 | 34.60 | 34.61 | 74.95 | 25.00 | 20.57 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 220.52 | 8.50 | skarve | 4 | 4 | 689.79 |
| skarve-skv | 220.52 | 8.50 | terrio | no finite | none | -274.58 |

### return · 25 visits to one store · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Service calls | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.59 | — | 0.984 [0.971, 0.991] | 24.6 | 141.4 | 11.28 | 0.53 | 0.60 | — | — | ok |
| skarve-skv (P) | 25.00 | 1.016 [1.009, 1.030] | — | 25.0 | 136.2 | 1.14 | 0.97 | 1.02 | — | — | ok |
| exact-feature | 28.67 | 1.171 [1.146, 1.193] | 1.140 [1.136, 1.177] | 28.6 | 95.4 | 10.69 | 0.73 | 0.87 | — | — | ok |
| exact-raster | 472.30 | 19.190 [19.015, 19.358] | 18.885 [18.717, 19.036] | 1,558.0 | 139.7 | 19.08 | 18.68 | 19.83 | — | — | ok |
| gdal-feature | 26.70 | 1.085 [1.066, 1.156] | 1.072 [1.044, 1.168] | 26.7 | 98.4 | 10.72 | 0.64 | 0.77 | — | — | ok |
| gdal-raster | 1,224.63 | 49.669 [49.552, 49.997] | 49.038 [48.591, 49.101] | 3,787.6 | 176.9 | 49.07 | 48.70 | 51.37 | — | — | ok |
| exactextractr | 505.39 | 20.460 [20.267, 20.824] | 20.191 [19.879, 20.388] | 506.0 | 592.8 | 21.08 | 19.81 | 20.96 | — | — | ok |
| terra-latest-grid | 483.22 | 19.708 [17.950, 20.299] | 19.359 [17.867, 19.828] | 483.0 | 239.0 | 19.56 | 19.21 | 20.53 | — | — | ok |
| terrio | 24.95 | 1.011 [1.005, 1.083] | 0.997 [0.990, 1.064] | 68.3 | 122.5 | 0.84 | 0.30 | 0.35 | — | — | ok |
| cogzilla | 33.10 | 1.348 [1.336, 1.351] | 1.324 [1.312, 1.332] | 33.4 | 250.1 | 13.03 | 0.79 | 0.88 | — | — | ok |
| sabre | 969.09 | 39.438 [39.049, 39.732] | 38.710 [38.558, 38.869] | 970.5 | 45.0 | 38.88 | 38.64 | 39.04 | 25.00 | 15.14 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 220.52 | 8.50 | skarve | no finite | none | -225.35 |
| skarve-skv | 220.52 | 8.50 | terrio | no finite | none | -209.00 |

## Fresh processes with pandas preloaded · [cold](../data/recheck/public/defaults/measured/cold)

Intel(R) Xeon(R) 6975P-C · Cold process, API · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 309.50 | — | 1.034 [1.025, 1.045] | 292.6 | 140.3 | 12.69 | ok |
| skarve-skv (P) | 299.59 | 0.967 [0.957, 0.976] | — | 281.8 | 136.0 | 3.20 | ok |
| exact-feature | 120.85 | 0.390 [0.387, 0.393] | 0.403 [0.400, 0.406] | 118.4 | 97.3 | 17.77 | ok |
| exact-raster | 129.70 | 0.419 [0.413, 0.473] | 0.434 [0.426, 0.491] | 180.7 | 126.3 | 26.31 | ok |
| gdal-feature | 122.04 | 0.393 [0.390, 0.395] | 0.406 [0.402, 0.410] | 119.7 | 96.9 | 21.94 | ok |
| gdal-raster | 178.22 | 0.576 [0.566, 0.581] | 0.595 [0.587, 0.602] | 270.3 | 167.1 | 63.27 | ok |
| exactextractr | 3,173.85 | 10.170 [10.133, 10.540] | 10.616 [10.423, 10.788] | 3,165.1 | 458.8 | 70.65 | ok |
| terra-latest-grid | 1,758.67 | 5.666 [5.575, 5.810] | 5.894 [5.722, 6.069] | 1,755.7 | 186.9 | 138.25 | ok |
| terrio | 45.49 | 0.147 [0.144, 0.149] | 0.151 [0.150, 0.154] | 45.7 | 75.7 | 13.37 | ok |
| cogzilla | 432.67 | 1.396 [1.387, 1.415] | 1.441 [1.436, 1.458] | 391.8 | 238.6 | 21.70 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 17 | none | -34.69 |
| skarve-skv | 166.64 | 8.50 | terrio | no finite | none | -3,470.11 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 334.22 | — | 1.100 [1.095, 1.107] | 317.6 | 146.8 | 37.05 | ok |
| skarve-skv (P) | 304.13 | 0.909 [0.903, 0.913] | — | 286.1 | 136.4 | 6.67 | ok |
| exact-feature | 153.67 | 0.458 [0.414, 0.462] | 0.502 [0.452, 0.509] | 168.5 | 114.5 | 34.97 | ok |
| exact-raster | 154.73 | 0.462 [0.415, 0.465] | 0.509 [0.458, 0.512] | 189.2 | 128.5 | 35.50 | ok |
| gdal-feature | 154.54 | 0.462 [0.417, 0.466] | 0.509 [0.456, 0.515] | 169.8 | 116.8 | 39.05 | ok |
| gdal-raster | 185.79 | 0.557 [0.554, 0.562] | 0.613 [0.610, 0.620] | 279.3 | 167.2 | 70.51 | ok |
| exactextractr | 3,196.03 | 9.570 [9.356, 9.751] | 10.501 [10.339, 10.777] | 3,221.1 | 486.9 | 91.84 | ok |
| terra-latest-grid | 1,848.31 | 5.533 [5.403, 5.746] | 6.078 [5.971, 6.347] | 1,846.2 | 208.5 | 223.83 | ok |
| terrio | 61.51 | 0.184 [0.183, 0.189] | 0.203 [0.201, 0.207] | 72.2 | 89.5 | 29.46 | ok |
| cogzilla | 468.70 | 1.400 [1.391, 1.410] | 1.544 [1.538, 1.556] | 463.7 | 270.6 | 58.95 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 6 | 6 | 231.15 |
| skarve-skv | 166.64 | 8.50 | terrio | no finite | none | -3,310.66 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 349.20 | — | 1.051 [1.042, 1.055] | 386.5 | 165.2 | 46.99 | ok |
| skarve-skv (P) | 333.66 | 0.952 [0.948, 0.959] | — | 348.0 | 142.7 | 32.54 | ok |
| exact-feature | 235.74 | 0.675 [0.670, 0.678] | 0.706 [0.701, 0.712] | 220.0 | 112.0 | 114.94 | ok |
| exact-raster | 201.77 | 0.577 [0.575, 0.581] | 0.605 [0.602, 0.609] | 238.8 | 128.1 | 81.08 | ok |
| gdal-feature | 223.47 | 0.638 [0.636, 0.647] | 0.670 [0.667, 0.675] | 207.6 | 111.1 | 106.23 | ok |
| gdal-raster | 223.69 | 0.641 [0.634, 0.649] | 0.672 [0.668, 0.676] | 317.5 | 168.7 | 107.32 | ok |
| exactextractr | 3,617.05 | 10.395 [10.071, 10.556] | 10.888 [10.582, 11.090] | 3,666.1 | 526.4 | 234.79 | ok |
| terra-latest-grid | 4,843.53 | 13.916 [13.647, 14.210] | 14.534 [14.330, 14.789] | 4,841.5 | 191.4 | 3,016.30 | ok |
| terrio | 77.74 | 0.223 [0.218, 0.231] | 0.234 [0.230, 0.243] | 140.2 | 115.1 | 44.67 | ok |
| cogzilla | 624.93 | 1.791 [1.780, 1.807] | 1.877 [1.867, 1.890] | 581.3 | 262.1 | 209.75 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 11 | 11 | 42.23 |
| skarve-skv | 166.64 | 8.50 | terrio | no finite | none | -3,479.06 |

## Fresh processes and import controls · [imports-cold](../data/recheck/public/defaults/measured/imports-cold)

Intel(R) Xeon(R) 6975P-C · Cold process, API · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 47.23 | — | 1.241 [1.228, 1.263] | 45.3 | 28.3 | 12.28 | 14.89 | ok |
| skarve-skv (P) | 38.00 | 0.806 [0.792, 0.814] | — | 36.0 | 23.8 | 3.16 | 14.88 | ok |
| skarve-preload | 308.99 | 6.548 [6.467, 6.614] | — | 291.1 | 140.5 | 12.56 | 127.37 | ok |
| skarve-preload-skv (P) | 300.84 | 6.353 [6.328, 6.444] | 7.914 [7.817, 7.975] | 281.9 | 136.3 | 3.29 | 127.34 | ok |
| exact-feature | 120.80 | 2.560 [2.535, 2.578] | 3.168 [3.147, 3.220] | 117.9 | 97.5 | 17.65 | 84.42 | ok |
| exact-raster | 129.37 | 2.742 [2.686, 2.763] | 3.385 [3.365, 3.447] | 178.9 | 126.6 | 25.96 | 84.62 | ok |
| gdal-feature | 122.40 | 2.579 [2.552, 2.618] | 3.235 [3.197, 3.246] | 120.6 | 97.2 | 22.06 | 80.43 | ok |
| gdal-raster | 178.74 | 3.765 [3.752, 3.813] | 4.683 [4.650, 4.757] | 269.3 | 167.5 | 62.94 | 80.41 | ok |
| gdal-feature-rows | 116.67 | 2.464 [2.452, 2.499] | 3.058 [3.028, 3.111] | 113.6 | 96.3 | 17.54 | 80.45 | ok |
| gdal-raster-rows | 175.40 | 3.675 [3.322, 3.738] | 4.573 [4.163, 4.637] | 266.7 | 167.5 | 58.57 | 80.39 | ok |
| terrio | 45.91 | 0.974 [0.964, 0.984] | 1.208 [1.200, 1.222] | 46.4 | 75.9 | 13.21 | 29.42 | ok |
| cogzilla | 430.07 | 9.037 [9.015, 9.159] | 11.255 [11.132, 11.529] | 387.1 | 238.8 | 21.26 | 205.53 | ok |
| exactextractr | 3,121.85 | 66.195 [65.300, 66.776] | 82.685 [81.188, 83.302] | 3,113.2 | 458.9 | 71.66 | — | ok |
| terra-latest-grid | 1,730.05 | 36.644 [36.247, 37.197] | 45.893 [44.735, 46.252] | 1,726.9 | 187.0 | 139.16 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 19 | none | -46.23 |
| skarve-skv | 166.64 | 8.50 | terrio | 22 | none | -62.29 |
| skarve-preload-skv | 166.64 | 8.50 | skarve | no finite | none | -3,463.35 |
| skarve-preload-skv | 166.64 | 8.50 | terrio | no finite | none | -3,479.42 |
| skarve-preload-skv | 166.64 | 8.50 | skarve-preload | 21 | none | -57.04 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.71 | — | 1.731 [1.705, 1.744] | 70.1 | 34.9 | 36.62 | 14.89 | ok |
| skarve-skv (P) | 41.44 | 0.578 [0.573, 0.586] | — | 39.6 | 24.1 | 6.38 | 14.88 | ok |
| skarve-preload | 333.95 | 4.648 [4.630, 4.685] | — | 316.2 | 147.1 | 37.02 | 127.36 | ok |
| skarve-preload-skv (P) | 303.55 | 4.243 [4.206, 4.272] | 7.338 [7.266, 7.408] | 284.8 | 136.7 | 6.61 | 127.33 | ok |
| exact-feature | 138.23 | 1.929 [1.915, 2.141] | 3.338 [3.301, 3.684] | 167.3 | 114.9 | 34.68 | 84.57 | ok |
| exact-raster | 153.53 | 2.122 [1.940, 2.170] | 3.679 [3.348, 3.769] | 189.3 | 128.9 | 35.15 | 84.56 | ok |
| gdal-feature | 154.57 | 2.142 [1.931, 2.195] | 3.726 [3.359, 3.764] | 169.2 | 116.9 | 38.93 | 80.39 | ok |
| gdal-raster | 186.25 | 2.602 [2.575, 2.621] | 4.500 [4.454, 4.546] | 278.4 | 167.5 | 70.03 | 80.44 | ok |
| gdal-feature-rows | 134.19 | 1.872 [1.848, 1.880] | 3.225 [3.197, 3.265] | 163.4 | 116.9 | 34.54 | 80.42 | ok |
| gdal-raster-rows | 182.05 | 2.520 [2.345, 2.561] | 4.392 [3.997, 4.458] | 273.0 | 167.6 | 66.12 | 80.45 | ok |
| terrio | 62.50 | 0.872 [0.858, 0.882] | 1.503 [1.481, 1.539] | 73.0 | 89.8 | 29.57 | 29.34 | ok |
| cogzilla | 466.52 | 6.502 [6.442, 6.553] | 11.262 [11.182, 11.425] | 457.5 | 270.9 | 56.76 | 205.56 | ok |
| exactextractr | 3,133.46 | 43.689 [43.154, 44.410] | 75.135 [74.781, 76.397] | 3,159.5 | 487.0 | 91.89 | — | ok |
| terra-latest-grid | 1,791.12 | 24.947 [24.883, 25.236] | 43.310 [42.722, 43.490] | 1,788.2 | 208.5 | 220.10 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 6 | 6 | 226.81 |
| skarve-skv | 166.64 | 8.50 | terrio | 8 | 9 | 105.86 |
| skarve-preload-skv | 166.64 | 8.50 | skarve | no finite | none | -3,185.14 |
| skarve-preload-skv | 166.64 | 8.50 | terrio | no finite | none | -3,306.08 |
| skarve-preload-skv | 166.64 | 8.50 | skarve-preload | 6 | 6 | 215.60 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Query ms | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 85.92 | — | 1.278 [1.208, 1.310] | 137.9 | 52.0 | 50.85 | 14.89 | ok |
| skarve-skv (P) | 67.45 | 0.782 [0.763, 0.828] | — | 95.1 | 30.0 | 32.18 | 14.89 | ok |
| skarve-preload | 349.23 | 4.039 [3.934, 4.262] | — | 383.7 | 165.0 | 51.28 | 127.31 | ok |
| skarve-preload-skv (P) | 329.15 | 3.816 [3.762, 4.014] | 4.879 [4.847, 4.923] | 340.1 | 143.0 | 32.40 | 127.39 | ok |
| exact-feature | 218.15 | 2.561 [2.511, 2.690] | 3.253 [3.210, 3.455] | 217.3 | 112.3 | 113.66 | 84.47 | ok |
| exact-raster | 185.51 | 2.238 [2.134, 2.299] | 2.750 [2.734, 2.965] | 234.2 | 128.3 | 80.04 | 84.49 | ok |
| gdal-feature | 220.70 | 2.502 [2.371, 2.583] | 3.265 [3.041, 3.281] | 203.9 | 111.5 | 104.65 | 80.42 | ok |
| gdal-raster | 221.80 | 2.599 [2.509, 2.718] | 3.288 [3.279, 3.319] | 314.2 | 168.9 | 105.61 | 80.37 | ok |
| gdal-feature-rows | 204.29 | 2.384 [2.363, 2.509] | 3.020 [3.004, 3.244] | 201.1 | 110.8 | 104.67 | 80.39 | ok |
| gdal-raster-rows | 222.59 | 2.542 [2.384, 2.715] | 3.275 [3.059, 3.317] | 312.4 | 169.1 | 106.02 | 80.47 | ok |
| terrio | 77.42 | 0.911 [0.884, 0.946] | 1.143 [1.133, 1.210] | 138.4 | 114.4 | 44.24 | 29.34 | ok |
| cogzilla | 618.39 | 7.221 [6.925, 7.603] | 9.188 [9.074, 9.293] | 572.1 | 262.3 | 209.39 | 205.59 | ok |
| exactextractr | 3,283.77 | 38.247 [37.556, 40.082] | 49.065 [48.425, 49.269] | 3,327.9 | 527.6 | 231.22 | — | ok |
| terra-latest-grid | 4,550.11 | 52.758 [51.821, 55.686] | 67.389 [67.053, 67.767] | 4,548.3 | 191.4 | 2,970.58 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 10 | 10 | 74.84 |
| skarve-skv | 166.64 | 8.50 | terrio | 17 | none | -23.62 |
| skarve-preload-skv | 166.64 | 8.50 | skarve | no finite | none | -3,328.93 |
| skarve-preload-skv | 166.64 | 8.50 | terrio | no finite | none | -3,427.40 |
| skarve-preload-skv | 166.64 | 8.50 | skarve-preload | 9 | 10 | 83.51 |

## Records and import controls · [imports-warm](../data/recheck/public/defaults/measured/imports-warm)

Intel(R) Xeon(R) 6975P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.92 | — | 5.238 [5.010, 5.624] | 9.9 | 36.2 | 14.89 | ok |
| skarve-skv (P) | 1.94 | 0.191 [0.178, 0.200] | — | 1.9 | 24.4 | 14.75 | ok |
| skarve-preload | 10.03 | 1.005 [0.939, 1.026] | — | 10.0 | 148.5 | 127.32 | ok |
| skarve-preload-skv (P) | 1.92 | 0.186 [0.169, 0.199] | 0.975 [0.925, 1.053] | 1.8 | 137.1 | 127.29 | ok |
| exact-feature | 13.05 | 1.301 [1.260, 1.328] | 6.777 [6.531, 7.214] | 13.0 | 97.9 | 84.47 | ok |
| exact-raster | 54.32 | 4.906 [4.471, 5.590] | 26.541 [22.612, 28.943] | 54.2 | 134.0 | 84.30 | ok |
| gdal-feature | 13.16 | 1.316 [1.267, 1.346] | 6.843 [6.604, 7.274] | 13.1 | 97.3 | 80.20 | ok |
| gdal-raster | 78.84 | 7.692 [7.445, 7.975] | 41.013 [38.607, 42.372] | 78.8 | 170.3 | 80.23 | ok |
| gdal-feature-rows | 13.03 | 1.319 [1.242, 1.330] | 6.882 [6.534, 7.260] | 13.0 | 96.6 | 80.42 | ok |
| gdal-raster-rows | 78.93 | 7.953 [7.553, 8.030] | 40.830 [39.436, 42.501] | 78.9 | 169.3 | 80.41 | ok |
| terrio | 10.03 | 1.010 [0.994, 1.035] | 5.255 [5.072, 5.558] | 10.0 | 80.0 | 29.26 | ok |
| cogzilla | 14.63 | 1.473 [1.379, 1.489] | 7.610 [7.429, 7.920] | 14.6 | 252.4 | 205.25 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 302.62 | 8.50 | skarve | 38 | none | -195.17 |
| skarve-skv | 302.62 | 8.50 | terrio | 38 | none | -193.13 |
| skarve-preload-skv | 302.62 | 8.50 | skarve | 38 | none | -194.59 |
| skarve-preload-skv | 302.62 | 8.50 | terrio | 38 | none | -192.55 |
| skarve-preload-skv | 302.62 | 8.50 | skarve-preload | 38 | none | -195.41 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.97 | — | 4.604 [4.395, 4.924] | 10.2 | 29.7 | 14.77 | ok |
| skarve-skv (P) | 2.18 | 0.217 [0.203, 0.228] | — | 2.4 | 24.1 | 14.88 | ok |
| skarve-preload | 10.19 | 1.017 [1.000, 1.028] | — | 10.4 | 142.1 | 127.30 | ok |
| skarve-preload-skv (P) | 1.95 | 0.193 [0.179, 0.207] | 0.912 [0.848, 0.999] | 2.2 | 136.5 | 127.25 | ok |
| exact-feature | 12.94 | 1.303 [1.262, 1.339] | 6.127 [5.721, 6.489] | 12.9 | 97.8 | 84.43 | ok |
| exact-raster | 20.67 | 2.101 [2.047, 2.206] | 9.729 [9.376, 10.699] | 62.9 | 142.1 | 84.23 | ok |
| gdal-feature | 13.00 | 1.308 [1.271, 1.335] | 5.985 [5.699, 6.520] | 13.0 | 97.4 | 80.35 | ok |
| gdal-raster | 51.63 | 5.056 [4.967, 5.454] | 23.831 [22.962, 26.688] | 138.7 | 178.1 | 80.21 | ok |
| gdal-feature-rows | 12.94 | 1.288 [1.257, 1.320] | 5.953 [5.733, 6.338] | 12.9 | 96.3 | 80.18 | ok |
| gdal-raster-rows | 52.14 | 5.237 [5.057, 5.371] | 24.610 [23.108, 26.228] | 147.7 | 177.1 | 80.17 | ok |
| terrio | 10.38 | 1.048 [1.033, 1.096] | 4.856 [4.586, 5.192] | 11.5 | 80.1 | 29.24 | ok |
| cogzilla | 14.59 | 1.464 [1.407, 1.507] | 6.629 [6.418, 7.326] | 14.8 | 252.3 | 205.41 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 22 | none | -63.30 |
| skarve-skv | 166.64 | 8.50 | terrio | 21 | none | -56.23 |
| skarve-preload-skv | 166.64 | 8.50 | skarve | 21 | none | -60.65 |
| skarve-preload-skv | 166.64 | 8.50 | terrio | 20 | none | -53.58 |
| skarve-preload-skv | 166.64 | 8.50 | skarve-preload | 21 | none | -58.89 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.87 | — | 6.759 [6.307, 7.034] | 36.7 | 40.8 | 14.78 | ok |
| skarve-skv (P) | 5.39 | 0.148 [0.142, 0.159] | — | 5.3 | 24.5 | 14.80 | ok |
| skarve-preload | 37.17 | 1.005 [0.995, 1.027] | — | 37.2 | 153.3 | 127.36 | ok |
| skarve-preload-skv (P) | 5.16 | 0.140 [0.139, 0.143] | 0.972 [0.863, 0.991] | 5.1 | 136.9 | 127.28 | ok |
| exact-feature | 46.24 | 1.246 [1.218, 1.284] | 8.577 [7.536, 8.804] | 46.2 | 109.6 | 84.44 | ok |
| exact-raster | 58.20 | 1.579 [1.413, 1.666] | 10.031 [9.637, 11.420] | 58.1 | 139.8 | 84.31 | ok |
| gdal-feature | 45.84 | 1.244 [1.218, 1.263] | 8.571 [7.569, 8.649] | 45.8 | 114.7 | 80.22 | ok |
| gdal-raster | 83.64 | 2.269 [2.229, 2.325] | 15.734 [14.043, 15.951] | 83.5 | 172.1 | 80.25 | ok |
| gdal-feature-rows | 46.15 | 1.249 [1.223, 1.274] | 8.595 [7.825, 8.776] | 45.9 | 113.8 | 80.25 | ok |
| gdal-raster-rows | 82.71 | 2.257 [2.216, 2.290] | 15.529 [13.804, 15.795] | 82.6 | 171.8 | 80.35 | ok |
| terrio | 34.12 | 0.928 [0.897, 0.966] | 6.440 [5.588, 6.825] | 34.1 | 97.6 | 29.34 | ok |
| cogzilla | 59.30 | 1.613 [1.556, 1.677] | 11.159 [10.235, 11.425] | 59.2 | 308.6 | 205.50 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 302.62 | 8.50 | skarve | 10 | 10 | 104.61 |
| skarve-skv | 302.62 | 8.50 | terrio | 11 | 11 | 74.54 |
| skarve-preload-skv | 302.62 | 8.50 | skarve | 10 | 10 | 108.24 |
| skarve-preload-skv | 302.62 | 8.50 | terrio | 11 | 11 | 78.17 |
| skarve-preload-skv | 302.62 | 8.50 | skarve-preload | 10 | 10 | 110.62 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.64 | — | 6.955 [6.705, 7.131] | 38.8 | 40.7 | 14.76 | ok |
| skarve-skv (P) | 5.55 | 0.144 [0.140, 0.149] | — | 5.9 | 24.3 | 14.79 | ok |
| skarve-preload | 38.24 | 0.990 [0.979, 1.016] | — | 38.4 | 152.9 | 127.24 | ok |
| skarve-preload-skv (P) | 5.37 | 0.138 [0.136, 0.141] | 0.969 [0.946, 0.982] | 5.7 | 137.2 | 127.39 | ok |
| exact-feature | 27.28 | 0.708 [0.691, 0.724] | 4.923 [4.831, 5.032] | 53.3 | 132.7 | 84.21 | ok |
| exact-raster | 27.95 | 0.724 [0.704, 0.755] | 5.017 [4.927, 5.302] | 69.6 | 148.8 | 84.23 | ok |
| gdal-feature | 26.58 | 0.689 [0.675, 0.706] | 4.804 [4.722, 4.953] | 52.4 | 132.2 | 80.22 | ok |
| gdal-raster | 56.34 | 1.464 [1.433, 1.490] | 10.162 [9.989, 10.431] | 152.2 | 180.1 | 80.18 | ok |
| gdal-feature-rows | 26.47 | 0.687 [0.675, 0.695] | 4.736 [4.613, 4.999] | 52.1 | 126.7 | 80.36 | ok |
| gdal-raster-rows | 56.26 | 1.459 [1.443, 1.479] | 10.201 [9.850, 10.301] | 151.2 | 179.8 | 80.35 | ok |
| terrio | 26.78 | 0.690 [0.674, 0.756] | 4.846 [4.756, 5.059] | 36.7 | 112.1 | 29.34 | ok |
| cogzilla | 45.17 | 1.169 [1.135, 1.210] | 8.126 [7.859, 8.360] | 71.6 | 346.3 | 205.47 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 6 | 6 | 262.39 |
| skarve-skv | 166.64 | 8.50 | gdal-feature-rows | 8 | 8 | 106.16 |
| skarve-preload-skv | 166.64 | 8.50 | skarve | 6 | 6 | 265.31 |
| skarve-preload-skv | 166.64 | 8.50 | gdal-feature-rows | 8 | 8 | 109.08 |
| skarve-preload-skv | 166.64 | 8.50 | skarve-preload | 6 | 6 | 262.50 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 53.98 | — | 3.284 [3.203, 3.325] | 53.8 | 43.2 | 14.78 | ok |
| skarve-skv (P) | 16.42 | 0.304 [0.301, 0.312] | — | 16.4 | 26.9 | 14.88 | ok |
| skarve-preload | 53.99 | 1.002 [0.985, 1.013] | — | 53.9 | 156.2 | 127.25 | ok |
| skarve-preload-skv (P) | 16.42 | 0.304 [0.301, 0.309] | 0.999 [0.970, 1.012] | 16.4 | 139.0 | 127.29 | ok |
| exact-feature | 54.12 | 1.008 [0.986, 1.015] | 3.286 [3.202, 3.327] | 53.9 | 106.9 | 84.40 | ok |
| exact-raster | 57.93 | 1.079 [1.055, 1.243] | 3.522 [3.450, 4.083] | 57.4 | 135.8 | 84.20 | ok |
| gdal-feature | 48.80 | 0.912 [0.889, 0.943] | 2.958 [2.923, 3.107] | 48.1 | 110.2 | 80.42 | ok |
| gdal-raster | 87.09 | 1.626 [1.603, 1.631] | 5.296 [5.224, 5.385] | 87.1 | 171.0 | 80.20 | ok |
| gdal-feature-rows | 50.80 | 0.943 [0.932, 0.954] | 3.075 [3.000, 3.150] | 50.6 | 106.2 | 80.26 | ok |
| gdal-raster-rows | 89.87 | 1.671 [1.638, 1.682] | 5.466 [5.367, 5.510] | 89.7 | 170.0 | 80.18 | ok |
| terrio | 55.03 | 1.012 [0.999, 1.033] | 3.322 [3.238, 3.396] | 54.7 | 96.5 | 29.22 | ok |
| cogzilla | 72.28 | 1.345 [1.328, 1.362] | 4.390 [4.323, 4.478] | 72.2 | 265.8 | 205.40 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 302.62 | 8.50 | skarve | 9 | 9 | 184.21 |
| skarve-skv | 302.62 | 8.50 | gdal-feature | 10 | 10 | 124.60 |
| skarve-preload-skv | 302.62 | 8.50 | skarve | 9 | 9 | 184.94 |
| skarve-preload-skv | 302.62 | 8.50 | gdal-feature | 10 | 10 | 125.33 |
| skarve-preload-skv | 302.62 | 8.50 | skarve-preload | 9 | 9 | 185.61 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 55.61 | — | 3.388 [3.368, 3.411] | 55.8 | 42.3 | 14.78 | ok |
| skarve-skv (P) | 16.43 | 0.295 [0.293, 0.297] | — | 17.5 | 27.6 | 14.88 | ok |
| skarve-preload | 55.50 | 0.997 [0.990, 1.009] | — | 55.7 | 154.7 | 127.25 | ok |
| skarve-preload-skv (P) | 16.42 | 0.295 [0.294, 0.299] | 0.999 [0.988, 1.014] | 17.6 | 139.8 | 127.24 | ok |
| exact-feature | 53.34 | 0.959 [0.947, 0.982] | 3.256 [3.210, 3.311] | 53.4 | 116.8 | 84.16 | ok |
| exact-raster | 34.05 | 0.615 [0.611, 0.626] | 2.071 [2.038, 2.152] | 75.6 | 143.3 | 84.25 | ok |
| gdal-feature | 52.58 | 0.948 [0.888, 0.966] | 3.193 [3.023, 3.254] | 52.5 | 120.5 | 80.25 | ok |
| gdal-raster | 62.06 | 1.114 [1.100, 1.160] | 3.775 [3.711, 3.923] | 152.0 | 179.2 | 80.54 | ok |
| gdal-feature-rows | 52.64 | 0.948 [0.935, 0.961] | 3.184 [3.102, 3.255] | 52.7 | 116.7 | 80.29 | ok |
| gdal-raster-rows | 65.09 | 1.177 [1.163, 1.194] | 4.007 [3.915, 4.037] | 160.2 | 178.2 | 80.28 | ok |
| terrio | 39.09 | 0.702 [0.691, 0.724] | 2.385 [2.334, 2.426] | 61.6 | 113.5 | 29.26 | ok |
| cogzilla | 71.99 | 1.299 [1.271, 1.312] | 4.411 [4.293, 4.455] | 72.2 | 264.4 | 205.21 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 5 | 5 | 342.96 |
| skarve-skv | 166.64 | 8.50 | exact-raster | 10 | 9 | 72.60 |
| skarve-preload-skv | 166.64 | 8.50 | skarve | 5 | 5 | 342.53 |
| skarve-preload-skv | 166.64 | 8.50 | exact-raster | 10 | 9 | 72.17 |
| skarve-preload-skv | 166.64 | 8.50 | skarve-preload | 5 | 5 | 341.54 |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 37.00 | — | 0.932 [0.923, 0.969] | 37.0 | 53.0 | 14.88 | ok |
| skarve-skv (P) | 39.63 | 1.073 [1.032, 1.084] | — | 39.6 | 38.2 | 14.88 | ok |
| skarve-preload | 39.28 | 1.055 [1.019, 1.085] | — | 39.3 | 151.5 | 127.39 | ok |
| skarve-preload-skv (P) | 39.92 | 1.071 [1.053, 1.078] | 1.001 [0.992, 1.025] | 39.8 | 149.8 | 127.27 | ok |
| exact-feature | 46.94 | 1.269 [1.218, 1.286] | 1.183 [1.176, 1.216] | 46.8 | 95.3 | 84.35 | ok |
| exact-raster | 40.62 | 1.097 [1.053, 1.110] | 1.028 [1.014, 1.044] | 40.6 | 98.2 | 84.38 | ok |
| gdal-feature | 27.33 | 0.737 [0.717, 0.747] | 0.690 [0.679, 0.700] | 27.3 | 93.6 | 80.25 | ok |
| gdal-raster | 27.74 | 0.749 [0.723, 0.756] | 0.699 [0.696, 0.713] | 27.7 | 96.6 | 80.45 | ok |
| gdal-feature-rows | 33.48 | 0.904 [0.869, 0.919] | 0.843 [0.838, 0.868] | 33.5 | 92.7 | 80.30 | ok |
| gdal-raster-rows | 33.98 | 0.919 [0.886, 0.924] | 0.856 [0.845, 0.869] | 33.9 | 95.6 | 80.25 | ok |
| terrio | 83.89 | 2.273 [2.181, 2.279] | 2.122 [2.081, 2.161] | 83.8 | 85.7 | 29.34 | ok |
| cogzilla | 77.44 | 2.092 [2.009, 2.120] | 1.963 [1.916, 1.995] | 77.3 | 247.5 | 205.55 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.60 | 0.12 | skarve | no finite | none | -32.91 |
| skarve-skv | 5.60 | 0.12 | gdal-feature | no finite | none | -163.70 |
| skarve-preload-skv | 5.60 | 0.12 | skarve | no finite | none | -37.63 |
| skarve-preload-skv | 5.60 | 0.12 | gdal-feature | no finite | none | -168.42 |
| skarve-preload-skv | 5.60 | 0.12 | skarve-preload | no finite | none | -13.57 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 22.04 | — | 0.974 [0.944, 1.016] | 44.5 | 40.6 | 14.77 | ok |
| skarve-skv (P) | 22.52 | 1.026 [0.984, 1.059] | — | 47.8 | 41.7 | 14.80 | ok |
| skarve-preload | 24.40 | 1.014 [0.987, 1.151] | — | 50.1 | 152.8 | 127.27 | ok |
| skarve-preload-skv (P) | 22.12 | 1.027 [0.894, 1.048] | 0.998 [0.863, 1.017] | 46.9 | 154.2 | 127.20 | ok |
| exact-feature | 47.04 | 2.130 [1.932, 2.200] | 2.085 [1.849, 2.128] | 47.0 | 95.3 | 84.17 | ok |
| exact-raster | 40.54 | 1.852 [1.646, 1.913] | 1.810 [1.585, 1.848] | 40.5 | 98.3 | 84.40 | ok |
| gdal-feature | 27.31 | 1.237 [1.107, 1.282] | 1.210 [1.061, 1.235] | 27.3 | 93.4 | 80.16 | ok |
| gdal-raster | 27.76 | 1.268 [1.122, 1.296] | 1.234 [1.079, 1.252] | 27.8 | 96.4 | 80.25 | ok |
| gdal-feature-rows | 33.50 | 1.521 [1.362, 1.568] | 1.488 [1.313, 1.520] | 33.5 | 92.6 | 80.16 | ok |
| gdal-raster-rows | 34.09 | 1.551 [1.385, 1.599] | 1.518 [1.337, 1.548] | 34.1 | 95.5 | 80.18 | ok |
| terrio | 36.07 | 1.634 [1.477, 1.683] | 1.600 [1.419, 1.646] | 124.9 | 89.6 | 29.34 | ok |
| cogzilla | 77.85 | 3.534 [3.156, 3.652] | 3.459 [3.047, 3.527] | 78.0 | 247.4 | 205.60 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.49 | 0.12 | skarve | no finite | none | -14.67 |
| skarve-skv | 5.49 | 0.12 | gdal-feature | 2 | 2 | 44.07 |
| skarve-preload-skv | 5.49 | 0.12 | skarve | no finite | 9 | -2.06 |
| skarve-preload-skv | 5.49 | 0.12 | gdal-feature | 2 | 2 | 56.68 |
| skarve-preload-skv | 5.49 | 0.12 | skarve-preload | 3 | 5 | 8.28 |

### coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.40 | — | 1.023 [1.000, 1.056] | 3.4 | 24.3 | 14.80 | ok |
| skarve-skv (P) | 3.33 | 0.977 [0.947, 1.000] | — | 3.3 | 24.9 | 14.88 | ok |
| skarve-preload | 3.34 | 0.981 [0.957, 0.989] | — | 3.3 | 136.8 | 127.21 | ok |
| skarve-preload-skv (P) | 3.25 | 0.952 [0.930, 0.989] | 0.979 [0.947, 1.009] | 3.2 | 137.2 | 127.12 | ok |
| exact-feature | 5.41 | 1.559 [1.499, 1.623] | 1.612 [1.549, 1.647] | 5.4 | 91.7 | 84.23 | ok |
| exact-raster | 5.53 | 1.605 [1.532, 1.643] | 1.637 [1.593, 1.701] | 5.5 | 92.2 | 84.36 | ok |
| gdal-feature | 4.82 | 1.413 [1.372, 1.446] | 1.461 [1.402, 1.486] | 4.8 | 91.6 | 80.23 | ok |
| gdal-raster | 5.13 | 1.516 [1.459, 1.547] | 1.545 [1.510, 1.578] | 5.1 | 92.3 | 80.14 | ok |
| gdal-feature-rows | 5.09 | 1.501 [1.459, 1.538] | 1.536 [1.467, 1.573] | 5.1 | 90.5 | 80.25 | ok |
| gdal-raster-rows | 5.38 | 1.578 [1.519, 1.641] | 1.631 [1.563, 1.666] | 5.4 | 91.6 | 80.23 | ok |
| terrio | 3.75 | 1.101 [1.077, 1.142] | 1.128 [1.089, 1.176] | 3.8 | 69.4 | 29.34 | ok |
| cogzilla | 9.32 | 2.752 [2.615, 2.815] | 2.807 [2.709, 2.861] | 9.3 | 243.5 | 205.15 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4.33 | 0.06 | skarve | 56 | none | -3.19 |
| skarve-skv | 4.33 | 0.06 | terrio | 11 | 11 | 1.37 |
| skarve-preload-skv | 4.33 | 0.06 | skarve | 28 | none | -2.28 |
| skarve-preload-skv | 4.33 | 0.06 | terrio | 9 | 9 | 2.28 |
| skarve-preload-skv | 4.33 | 0.06 | skarve-preload | 46 | none | -3.07 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.40 | — | 0.946 [0.925, 1.009] | 4.0 | 24.5 | 14.88 | ok |
| skarve-skv (P) | 3.62 | 1.057 [0.992, 1.081] | — | 4.0 | 25.0 | 14.77 | ok |
| skarve-preload | 3.38 | 0.989 [0.968, 1.045] | — | 4.0 | 136.6 | 127.26 | ok |
| skarve-preload-skv (P) | 3.44 | 1.017 [0.977, 1.047] | 0.974 [0.939, 0.999] | 3.9 | 137.2 | 127.07 | ok |
| exact-feature | 6.26 | 1.833 [1.749, 1.896] | 1.751 [1.638, 1.857] | 7.7 | 92.6 | 84.33 | ok |
| exact-raster | 6.02 | 1.772 [1.698, 1.825] | 1.662 [1.637, 1.787] | 8.4 | 92.4 | 84.20 | ok |
| gdal-feature | 5.78 | 1.696 [1.625, 1.739] | 1.623 [1.525, 1.694] | 7.5 | 92.1 | 80.14 | ok |
| gdal-raster | 6.53 | 1.905 [1.846, 1.964] | 1.814 [1.741, 1.921] | 11.2 | 92.8 | 80.39 | ok |
| gdal-feature-rows | 6.15 | 1.802 [1.667, 1.838] | 1.720 [1.593, 1.801] | 7.7 | 91.3 | 80.25 | ok |
| gdal-raster-rows | 6.78 | 1.974 [1.955, 2.073] | 1.892 [1.817, 1.972] | 11.6 | 92.0 | 80.32 | ok |
| terrio | 3.88 | 1.114 [1.044, 1.170] | 1.045 [0.995, 1.133] | 7.5 | 71.5 | 29.24 | ok |
| cogzilla | 9.33 | 2.714 [2.616, 2.836] | 2.603 [2.511, 2.674] | 10.1 | 245.0 | 205.54 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4.18 | 0.06 | skarve | no finite | none | -6.42 |
| skarve-skv | 4.18 | 0.06 | terrio | 16 | none | -1.83 |
| skarve-preload-skv | 4.18 | 0.06 | skarve | no finite | none | -4.55 |
| skarve-preload-skv | 4.18 | 0.06 | terrio | 10 | 12 | 0.03 |
| skarve-preload-skv | 4.18 | 0.06 | skarve-preload | no finite | none | -4.65 |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.05 | — | 1.117 [1.058, 1.126] | 89.0 | 67.2 | 14.78 | ok |
| skarve-skv (P) | 79.64 | 0.895 [0.888, 0.945] | — | 79.6 | 103.4 | 14.80 | ok |
| skarve-preload | 90.32 | 1.011 [0.986, 1.020] | — | 90.3 | 187.5 | 127.27 | ok |
| skarve-preload-skv (P) | 79.84 | 0.895 [0.887, 0.951] | 1.001 [0.989, 1.010] | 79.8 | 216.1 | 127.27 | ok |
| exact-feature | 221.88 | 2.448 [2.421, 2.495] | 2.750 [2.562, 2.807] | 221.9 | 123.1 | 84.37 | ok |
| exact-raster | 170.07 | 1.903 [1.884, 1.943] | 2.128 [2.029, 2.167] | 170.1 | 147.4 | 84.50 | ok |
| gdal-feature | 43.95 | 0.494 [0.492, 0.494] | 0.552 [0.547, 0.555] | 43.9 | 119.0 | 80.13 | ok |
| gdal-raster | 85.86 | 0.962 [0.940, 0.980] | 1.073 [0.997, 1.099] | 85.9 | 186.9 | 80.39 | ok |
| gdal-feature-rows | 105.74 | 1.189 [1.171, 1.202] | 1.329 [1.313, 1.343] | 105.7 | 119.2 | 80.18 | ok |
| gdal-raster-rows | 144.82 | 1.628 [1.581, 1.642] | 1.810 [1.690, 1.834] | 144.8 | 186.3 | 80.18 | ok |
| terrio | 99.44 | 1.117 [1.084, 1.125] | 1.243 [1.155, 1.260] | 99.4 | 142.8 | 29.24 | ok |
| cogzilla | 470.52 | 5.280 [5.148, 5.295] | 5.897 [5.439, 5.947] | 470.4 | 302.2 | 205.48 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 101.10 | 2.21 | skarve | 11 | 13 | 7.05 |
| skarve-skv | 101.10 | 2.21 | gdal-feature | no finite | none | -578.28 |
| skarve-preload-skv | 101.10 | 2.21 | skarve | 11 | 13 | 8.78 |
| skarve-preload-skv | 101.10 | 2.21 | gdal-feature | no finite | none | -576.54 |
| skarve-preload-skv | 101.10 | 2.21 | skarve-preload | 10 | 12 | 13.93 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.85 | — | 1.073 [1.064, 1.088] | 118.4 | 58.2 | 14.77 | ok |
| skarve-skv (P) | 34.19 | 0.932 [0.919, 0.940] | — | 118.6 | 36.9 | 14.76 | ok |
| skarve-preload | 35.91 | 0.978 [0.962, 0.990] | — | 117.5 | 173.9 | 127.23 | ok |
| skarve-preload-skv (P) | 33.99 | 0.924 [0.910, 0.940] | 0.995 [0.979, 1.008] | 118.9 | 149.9 | 127.14 | ok |
| exact-feature | 239.58 | 6.474 [6.327, 6.606] | 6.942 [6.884, 7.087] | 240.9 | 154.9 | 84.26 | ok |
| exact-raster | 158.91 | 4.300 [4.256, 4.386] | 4.663 [4.541, 4.708] | 183.7 | 147.4 | 84.17 | ok |
| gdal-feature | 73.88 | 1.969 [1.955, 2.045] | 2.142 [2.097, 2.185] | 81.5 | 126.5 | 80.39 | ok |
| gdal-raster | 63.84 | 1.735 [1.695, 1.779] | 1.868 [1.837, 1.894] | 133.0 | 167.8 | 80.50 | ok |
| gdal-feature-rows | 135.91 | 3.683 [3.630, 3.780] | 3.979 [3.931, 4.039] | 143.3 | 125.9 | 80.23 | ok |
| gdal-raster-rows | 124.40 | 3.375 [3.302, 3.481] | 3.627 [3.593, 3.694] | 192.3 | 168.1 | 80.36 | ok |
| terrio | 50.39 | 1.355 [1.338, 1.418] | 1.473 [1.445, 1.518] | 147.8 | 167.2 | 29.35 | ok |
| cogzilla | 471.12 | 12.784 [12.609, 12.990] | 13.790 [13.580, 13.936] | 471.5 | 292.1 | 205.17 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 57.08 | 2.21 | skarve | 22 | none | -23.08 |
| skarve-skv | 57.08 | 2.21 | terrio | 4 | 4 | 156.07 |
| skarve-preload-skv | 57.08 | 2.21 | skarve | 20 | none | -20.31 |
| skarve-preload-skv | 57.08 | 2.21 | terrio | 4 | 4 | 158.84 |
| skarve-preload-skv | 57.08 | 2.21 | skarve-preload | 30 | none | -30.92 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 79.50 | — | 1.717 [1.703, 1.728] | 79.4 | 55.1 | 14.88 | ok |
| skarve-skv (P) | 46.24 | 0.582 [0.579, 0.587] | — | 46.2 | 31.7 | 14.88 | ok |
| skarve-preload | 79.24 | 1.002 [0.989, 1.006] | — | 79.2 | 165.5 | 127.21 | ok |
| skarve-preload-skv (P) | 46.49 | 0.584 [0.582, 0.589] | 1.007 [0.995, 1.010] | 46.5 | 145.0 | 127.20 | ok |
| exact-feature | 108.81 | 1.372 [1.349, 1.385] | 2.350 [2.332, 2.379] | 108.7 | 119.8 | 84.27 | ok |
| exact-raster | 97.36 | 1.229 [1.218, 1.237] | 2.110 [2.098, 2.127] | 97.3 | 137.0 | 84.21 | ok |
| gdal-feature | 96.19 | 1.205 [1.193, 1.220] | 2.076 [2.049, 2.105] | 96.0 | 119.5 | 80.16 | ok |
| gdal-raster | 117.48 | 1.484 [1.470, 1.495] | 2.542 [2.522, 2.567] | 117.5 | 172.2 | 80.27 | ok |
| gdal-feature-rows | 98.27 | 1.241 [1.227, 1.244] | 2.121 [2.107, 2.138] | 98.2 | 118.5 | 80.18 | ok |
| gdal-raster-rows | 120.91 | 1.527 [1.515, 1.531] | 2.615 [2.604, 2.623] | 120.9 | 170.9 | 80.26 | ok |
| terrio | 71.54 | 0.898 [0.874, 0.909] | 1.542 [1.510, 1.562] | 70.8 | 133.0 | 29.25 | ok |
| cogzilla | 188.31 | 2.378 [2.359, 2.389] | 4.076 [4.056, 4.115] | 188.3 | 274.7 | 205.23 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 302.62 | 8.50 | skarve | 10 | 10 | 129.30 |
| skarve-skv | 302.62 | 8.50 | terrio | 12 | 13 | 21.35 |
| skarve-preload-skv | 302.62 | 8.50 | skarve | 10 | 10 | 126.67 |
| skarve-preload-skv | 302.62 | 8.50 | terrio | 13 | 13 | 18.73 |
| skarve-preload-skv | 302.62 | 8.50 | skarve-preload | 10 | 10 | 125.59 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.49 | — | 1.513 [1.301, 1.601] | 97.3 | 72.2 | 14.88 | ok |
| skarve-skv (P) | 30.25 | 0.661 [0.625, 0.769] | — | 58.3 | 33.4 | 14.80 | ok |
| skarve-preload | 45.47 | 1.011 [0.858, 1.136] | — | 97.7 | 185.1 | 127.16 | ok |
| skarve-preload-skv (P) | 30.03 | 0.653 [0.627, 0.762] | 0.995 [0.988, 1.018] | 58.1 | 146.1 | 127.11 | ok |
| exact-feature | 107.85 | 2.364 [2.277, 2.718] | 3.570 [3.558, 3.626] | 108.0 | 125.8 | 84.39 | ok |
| exact-raster | 74.88 | 1.661 [1.605, 1.892] | 2.477 [2.461, 2.559] | 117.0 | 144.4 | 84.25 | ok |
| gdal-feature | 98.34 | 2.157 [2.087, 2.513] | 3.264 [3.221, 3.321] | 96.8 | 124.3 | 80.33 | ok |
| gdal-raster | 91.93 | 2.031 [1.956, 2.332] | 3.051 [3.032, 3.166] | 182.5 | 180.4 | 80.25 | ok |
| gdal-feature-rows | 99.62 | 2.174 [2.083, 2.539] | 3.309 [3.261, 3.342] | 97.9 | 135.1 | 80.24 | ok |
| gdal-raster-rows | 96.24 | 2.140 [2.049, 2.430] | 3.193 [3.143, 3.386] | 186.1 | 178.8 | 80.23 | ok |
| terrio | 41.91 | 0.927 [0.842, 1.050] | 1.381 [1.266, 1.426] | 101.1 | 137.3 | 29.25 | ok |
| cogzilla | 190.10 | 4.171 [3.972, 4.805] | 6.310 [6.251, 6.331] | 190.3 | 272.8 | 205.44 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 11 | 12 | 21.21 |
| skarve-skv | 166.64 | 8.50 | terrio | 15 | none | -27.16 |
| skarve-preload-skv | 166.64 | 8.50 | skarve | 11 | 13 | 18.79 |
| skarve-preload-skv | 166.64 | 8.50 | terrio | 15 | none | -29.58 |
| skarve-preload-skv | 166.64 | 8.50 | skarve-preload | 11 | 12 | 20.00 |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 115.07 | — | 1.394 [1.370, 1.422] | 115.1 | 60.9 | 14.89 | ok |
| skarve-skv (P) | 82.55 | 0.717 [0.703, 0.730] | — | 82.6 | 59.1 | 14.79 | ok |
| skarve-preload | 115.65 | 1.007 [0.995, 1.009] | — | 115.6 | 171.2 | 127.26 | ok |
| skarve-preload-skv (P) | 81.33 | 0.710 [0.705, 0.737] | 1.000 [0.978, 1.016] | 81.2 | 160.7 | 127.27 | ok |
| exact-feature | 270.07 | 2.346 [2.335, 2.361] | 3.291 [3.206, 3.327] | 270.0 | 122.2 | 84.23 | ok |
| exact-raster | 235.92 | 2.036 [1.967, 2.063] | 2.802 [2.722, 2.911] | 235.9 | 139.4 | 84.41 | ok |
| gdal-feature | 171.97 | 1.492 [1.489, 1.503] | 2.080 [2.034, 2.124] | 172.0 | 120.1 | 80.39 | ok |
| gdal-raster | 197.26 | 1.719 [1.708, 1.727] | 2.386 [2.363, 2.425] | 197.2 | 173.0 | 80.35 | ok |
| gdal-feature-rows | 203.22 | 1.769 [1.757, 1.774] | 2.470 [2.422, 2.502] | 203.2 | 119.8 | 80.25 | ok |
| gdal-raster-rows | 228.01 | 1.986 [1.973, 1.997] | 2.757 [2.731, 2.810] | 228.0 | 173.2 | 80.29 | ok |
| terrio | 86.68 | 0.755 [0.743, 0.766] | 1.053 [1.034, 1.073] | 86.6 | 142.9 | 29.34 | ok |
| cogzilla | 433.45 | 3.766 [3.749, 3.789] | 5.228 [5.192, 5.341] | 433.4 | 284.3 | 205.51 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 302.62 | 8.50 | skarve | 10 | 10 | 118.42 |
| skarve-skv | 302.62 | 8.50 | terrio | 74 | none | -246.31 |
| skarve-preload-skv | 302.62 | 8.50 | skarve | 9 | 10 | 123.40 |
| skarve-preload-skv | 302.62 | 8.50 | terrio | 57 | none | -241.33 |
| skarve-preload-skv | 302.62 | 8.50 | skarve-preload | 9 | 10 | 129.28 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.58 | — | 1.825 [1.692, 1.939] | 149.3 | 87.3 | 14.89 | ok |
| skarve-skv (P) | 33.89 | 0.548 [0.516, 0.591] | — | 119.5 | 35.4 | 14.87 | ok |
| skarve-preload | 62.72 | 1.013 [0.927, 1.064] | — | 150.0 | 191.9 | 127.25 | ok |
| skarve-preload-skv (P) | 33.77 | 0.537 [0.490, 0.566] | 0.993 [0.911, 1.011] | 119.6 | 147.6 | 127.25 | ok |
| exact-feature | 284.47 | 4.493 [4.147, 4.727] | 8.369 [7.635, 8.429] | 277.1 | 148.6 | 84.14 | ok |
| exact-raster | 204.74 | 3.268 [2.973, 3.438] | 6.047 [5.482, 6.097] | 246.4 | 164.4 | 84.23 | ok |
| gdal-feature | 185.37 | 2.971 [2.697, 3.084] | 5.420 [4.916, 5.510] | 178.2 | 137.1 | 80.29 | ok |
| gdal-raster | 175.52 | 2.801 [2.544, 2.920] | 5.182 [4.678, 5.217] | 270.6 | 180.6 | 80.17 | ok |
| gdal-feature-rows | 220.06 | 3.517 [3.170, 3.662] | 6.466 [5.801, 6.543] | 214.6 | 149.0 | 80.25 | ok |
| gdal-raster-rows | 205.70 | 3.299 [2.979, 3.443] | 6.064 [5.457, 6.149] | 299.8 | 184.9 | 80.30 | ok |
| terrio | 45.80 | 0.732 [0.681, 0.820] | 1.335 [1.308, 1.357] | 115.4 | 148.9 | 29.25 | ok |
| cogzilla | 435.58 | 6.991 [6.354, 7.245] | 12.837 [11.713, 12.922] | 435.7 | 283.5 | 205.29 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 6 | 6 | 203.91 |
| skarve-skv | 166.64 | 8.50 | terrio | 14 | none | -15.53 |
| skarve-preload-skv | 166.64 | 8.50 | skarve | 6 | 5 | 217.76 |
| skarve-preload-skv | 166.64 | 8.50 | terrio | 14 | none | -1.67 |
| skarve-preload-skv | 166.64 | 8.50 | skarve-preload | 6 | 6 | 216.41 |

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.54 | — | 1.130 [1.123, 1.147] | 36.5 | 34.4 | 14.78 | ok |
| skarve-skv (P) | 32.36 | 0.885 [0.872, 0.890] | — | 32.3 | 25.7 | 14.77 | ok |
| skarve-preload | 36.77 | 1.005 [0.996, 1.021] | — | 36.7 | 146.9 | 127.17 | ok |
| skarve-preload-skv (P) | 27.77 | 0.755 [0.747, 0.776] | 0.861 [0.839, 0.896] | 27.7 | 138.1 | 127.37 | ok |
| exact-feature | 57.26 | 1.570 [1.551, 1.580] | 1.768 [1.758, 1.820] | 57.1 | 119.4 | 84.45 | ok |
| exact-raster | 67.62 | 1.843 [1.830, 1.871] | 2.089 [2.059, 2.134] | 67.5 | 128.2 | 84.25 | ok |
| gdal-feature | 53.81 | 1.473 [1.456, 1.485] | 1.668 [1.645, 1.707] | 53.8 | 115.6 | 80.08 | ok |
| gdal-raster | 88.80 | 2.432 [2.390, 2.480] | 2.745 [2.694, 2.884] | 88.8 | 139.4 | 80.27 | ok |
| gdal-feature-rows | 49.94 | 1.368 [1.353, 1.395] | 1.548 [1.525, 1.586] | 49.8 | 115.9 | 80.27 | ok |
| gdal-raster-rows | 88.60 | 2.424 [2.399, 2.452] | 2.739 [2.710, 2.867] | 88.5 | 138.7 | 80.52 | ok |
| terrio | 44.44 | 1.212 [1.202, 1.240] | 1.370 [1.356, 1.402] | 44.3 | 100.8 | 29.35 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 335.84 | 10.65 | skarve | 81 | none | -273.60 |
| skarve-skv | 335.84 | 10.65 | terrio | 28 | none | -170.84 |
| skarve-preload-skv | 335.84 | 10.65 | skarve | 39 | none | -221.80 |
| skarve-preload-skv | 335.84 | 10.65 | terrio | 21 | none | -119.04 |
| skarve-preload-skv | 335.84 | 10.65 | skarve-preload | 38 | none | -219.41 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.94 | — | 1.231 [1.117, 1.299] | 45.4 | 36.1 | 14.89 | ok |
| skarve-skv (P) | 12.01 | 0.812 [0.770, 0.895] | — | 39.0 | 26.3 | 14.77 | ok |
| skarve-preload | 14.83 | 1.008 [0.968, 1.059] | — | 44.6 | 148.7 | 127.24 | ok |
| skarve-preload-skv (P) | 11.52 | 0.767 [0.740, 0.864] | 1.009 [0.841, 1.048] | 39.4 | 138.8 | 127.27 | ok |
| exact-feature | 66.54 | 4.483 [4.334, 4.554] | 5.466 [4.880, 5.900] | 151.3 | 117.9 | 84.31 | ok |
| exact-raster | 78.77 | 5.306 [5.075, 5.409] | 6.603 [5.759, 6.945] | 195.5 | 124.2 | 84.41 | ok |
| gdal-feature | 60.46 | 4.061 [3.935, 4.171] | 5.137 [4.537, 5.366] | 159.6 | 127.8 | 80.27 | ok |
| gdal-raster | 99.79 | 6.651 [6.533, 6.906] | 8.414 [7.564, 8.843] | 234.7 | 139.2 | 80.34 | ok |
| gdal-feature-rows | 61.60 | 4.106 [4.060, 4.323] | 5.220 [4.623, 5.420] | 160.5 | 127.1 | 80.42 | ok |
| gdal-raster-rows | 101.02 | 6.798 [6.592, 6.929] | 8.322 [7.603, 8.887] | 237.2 | 140.1 | 80.25 | ok |
| terrio | 24.63 | 1.636 [1.593, 1.697] | 1.980 [1.848, 2.208] | 58.2 | 95.3 | 29.25 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 171.62 | 10.65 | skarve | 59 | none | -139.23 |
| skarve-skv | 171.62 | 10.65 | terrio | 14 | none | -14.58 |
| skarve-preload-skv | 171.62 | 10.65 | skarve | 51 | none | -129.67 |
| skarve-preload-skv | 171.62 | 10.65 | terrio | 14 | none | -5.02 |
| skarve-preload-skv | 171.62 | 10.65 | skarve-preload | 52 | none | -127.27 |

## Two-CPU scaling · [scale-cpu](../data/recheck/public/defaults/measured/scale-cpu)

Intel(R) Xeon(R) 6975P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/8a24ee939c463b16cdaa4e5f1af30dc4041b912a)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### three · 3 km radius · 2 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 10.17 | — | 4.851 [4.793, 5.201] | 10.3 | 141.7 | ok |
| skarve-skv (P) | 2.07 | 0.206 [0.192, 0.209] | — | 2.3 | 136.2 | ok |
| exact-feature | 12.93 | 1.279 [1.244, 1.321] | 6.273 [6.088, 6.629] | 12.9 | 97.5 | ok |
| exact-raster | 26.56 | 2.666 [2.584, 2.845] | 12.934 [12.657, 14.961] | 45.2 | 126.5 | ok |
| gdal-feature | 13.12 | 1.315 [1.259, 1.333] | 6.360 [6.261, 6.618] | 13.1 | 97.1 | ok |
| gdal-raster | 62.85 | 6.329 [6.146, 6.478] | 31.580 [29.883, 32.408] | 103.9 | 162.8 | ok |
| exactextractr | 25.12 | 2.476 [2.434, 2.539] | 12.179 [11.883, 13.324] | 25.0 | 587.9 | ok |
| terra-latest-grid | 21.77 | 2.147 [2.103, 2.223] | 10.517 [10.317, 11.313] | 22.0 | 238.5 | ok |
| terrio | 10.56 | 1.041 [1.011, 1.106] | 5.112 [4.902, 5.580] | 10.9 | 79.8 | ok |
| cogzilla | 14.60 | 1.430 [1.383, 1.492] | 7.093 [6.908, 7.373] | 14.6 | 252.3 | ok |

### thirty · 30 km radius · 2 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.95 | — | 7.304 [7.185, 7.394] | 39.1 | 152.7 | ok |
| skarve-skv (P) | 5.34 | 0.137 [0.135, 0.139] | — | 5.5 | 136.5 | ok |
| exact-feature | 32.77 | 0.843 [0.826, 0.889] | 6.140 [6.038, 6.483] | 43.4 | 125.5 | ok |
| exact-raster | 34.16 | 0.875 [0.854, 0.884] | 6.359 [6.320, 6.424] | 52.4 | 131.9 | ok |
| gdal-feature | 34.53 | 0.887 [0.871, 0.894] | 6.426 [6.320, 6.652] | 46.4 | 124.1 | ok |
| gdal-raster | 71.29 | 1.829 [1.804, 1.902] | 13.273 [13.080, 13.559] | 114.3 | 164.9 | ok |
| exactextractr | 50.74 | 1.303 [1.242, 1.385] | 9.495 [9.015, 10.003] | 62.0 | 627.9 | ok |
| terra-latest-grid | 101.59 | 2.607 [2.538, 2.854] | 19.410 [18.523, 20.671] | 101.0 | 266.0 | ok |
| terrio | 24.34 | 0.626 [0.610, 0.673] | 4.627 [4.459, 4.922] | 33.2 | 111.0 | ok |
| cogzilla | 49.19 | 1.262 [1.213, 1.310] | 9.183 [8.909, 9.433] | 60.4 | 330.2 | ok |

### retail · 256 stores · 2 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.85 | — | 1.681 [1.646, 1.700] | 76.2 | 166.5 | ok |
| skarve-skv (P) | 27.61 | 0.595 [0.588, 0.608] | — | 47.3 | 141.4 | ok |
| exact-feature | 108.75 | 2.343 [2.288, 2.382] | 3.946 [3.875, 3.971] | 108.8 | 135.0 | ok |
| exact-raster | 81.12 | 1.754 [1.707, 1.776] | 2.923 [2.839, 2.958] | 99.5 | 128.7 | ok |
| gdal-feature | 95.85 | 2.061 [2.022, 2.084] | 3.437 [3.384, 3.500] | 94.6 | 125.3 | ok |
| gdal-raster | 105.88 | 2.299 [2.238, 2.317] | 3.833 [3.763, 3.893] | 146.9 | 164.5 | ok |
| exactextractr | 153.75 | 3.353 [3.137, 3.494] | 5.567 [5.276, 5.708] | 173.0 | 953.7 | ok |
| terra-latest-grid | 2,923.24 | 63.493 [61.818, 67.945] | 106.288 [104.084, 115.929] | 2,923.0 | 253.2 | ok |
| terrio | 41.96 | 0.896 [0.878, 0.916] | 1.491 [1.470, 1.553] | 72.3 | 141.8 | ok |
| cogzilla | 190.83 | 4.073 [4.050, 4.164] | 6.904 [6.699, 6.966] | 190.8 | 274.0 | ok |

### admin · 416 Rwanda reporting areas, population · 2 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 23.02 | — | 0.976 [0.957, 0.983] | 38.3 | 148.6 | ok |
| skarve-skv (P) | 23.62 | 1.024 [1.017, 1.045] | — | 40.4 | 149.4 | ok |
| exact-feature | 47.14 | 2.039 [2.025, 2.062] | 1.995 [1.967, 2.007] | 47.1 | 94.9 | ok |
| exact-raster | 40.87 | 1.776 [1.747, 1.803] | 1.729 [1.680, 1.748] | 40.9 | 97.8 | ok |
| gdal-feature | 27.48 | 1.192 [1.174, 1.198] | 1.159 [1.141, 1.170] | 27.5 | 93.2 | ok |
| gdal-raster | 28.01 | 1.214 [1.198, 1.226] | 1.179 [1.166, 1.193] | 28.0 | 96.2 | ok |
| exactextractr | 90.34 | 3.955 [3.872, 4.026] | 3.836 [3.757, 3.932] | 91.0 | 601.2 | ok |
| terra-latest-grid | 243.35 | 10.570 [10.474, 10.739] | 10.303 [10.188, 10.443] | 243.0 | 261.5 | ok |
| terrio | 48.11 | 2.092 [2.050, 2.103] | 2.031 [1.992, 2.061] | 87.2 | 88.1 | ok |
| cogzilla | 78.77 | 3.416 [3.385, 3.440] | 3.320 [3.271, 3.368] | 79.0 | 247.4 | ok |

## 512 MiB RSS limit · [rss](../data/recheck/public/methods/measured/rss)

AMD EPYC 7763 64-Core Processor · RSS limit · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344814237](https://github.com/FlorentCf/skarve/actions/runs/52344814237) · [Measured build and worker](../data/recheck/public/methods/receipt.json)

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.37 | — | 1.199 [1.086, 1.275] | 61.5 | 36.1 | 14.77 | ok |
| skarve-skv (P) | 16.18 | 0.834 [0.785, 0.921] | — | 56.8 | 26.4 | 14.87 | ok |
| skarve-preload | 19.98 | 0.983 [0.938, 1.056] | — | 61.0 | 148.7 | 127.25 | ok |
| skarve-preload-skv (P) | 17.42 | 0.909 [0.796, 1.010] | 1.084 [0.923, 1.212] | 55.4 | 138.8 | 127.21 | ok |
| exact-feature | 92.37 | 4.583 [4.404, 4.913] | 5.696 [5.307, 5.780] | 218.3 | 118.0 | 84.16 | ok |
| exact-raster | 113.99 | 5.682 [5.451, 5.930] | 7.038 [6.347, 7.168] | 285.4 | 124.1 | 84.09 | ok |
| gdal-feature | 78.81 | 3.961 [3.787, 4.112] | 4.833 [4.304, 5.093] | 214.1 | 127.7 | 79.86 | ok |
| gdal-raster | 131.73 | 6.739 [6.385, 6.875] | 8.057 [7.428, 8.398] | 322.1 | 139.0 | 80.05 | ok |
| gdal-feature-rows | 78.08 | 3.900 [3.800, 4.074] | 4.794 [4.356, 4.972] | 213.8 | 127.1 | 80.22 | ok |
| gdal-raster-rows | 133.32 | 6.703 [6.440, 6.960] | 8.218 [7.564, 8.458] | 323.9 | 138.4 | 80.06 | ok |
| terrio | 34.10 | 1.673 [1.613, 1.779] | 2.034 [1.818, 2.169] | 79.8 | 103.3 | 29.21 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512) |
| exactextractr | — | — | — | — | — | — | over-budget · Round 0 · Worker reached 516.363 MiB, exceeds 512 MiB RSS limit |
| terra-latest-grid | 871.23 | 44.870 [41.526, 46.132] | 54.032 [48.124, 54.747] | 869.0 | 405.8 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 227.40 | 10.65 | skarve | 55 | none | -185.51 |
| skarve-skv | 227.40 | 10.65 | terrio | 13 | none | -5.78 |
| skarve-preload-skv | 227.40 | 10.65 | skarve | 78 | none | -202.97 |
| skarve-preload-skv | 227.40 | 10.65 | terrio | 14 | none | -23.24 |
| skarve-preload-skv | 227.40 | 10.65 | skarve-preload | 89 | none | -205.01 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.86 | — | 6.796 [6.718, 6.877] | 51.3 | 40.8 | 14.77 | ok |
| skarve-skv (P) | 7.48 | 0.147 [0.145, 0.149] | — | 7.9 | 24.5 | 14.86 | ok |
| skarve-preload | 50.83 | 1.003 [0.995, 1.007] | — | 51.3 | 153.0 | 127.21 | ok |
| skarve-preload-skv (P) | 7.18 | 0.141 [0.139, 0.142] | 0.958 [0.947, 0.972] | 7.6 | 137.1 | 127.19 | ok |
| exact-feature | 29.20 | 0.574 [0.556, 0.582] | 3.911 [3.809, 3.954] | 56.3 | 131.9 | 84.01 | ok |
| exact-raster | 29.74 | 0.583 [0.572, 0.591] | 3.969 [3.885, 4.028] | 74.5 | 148.6 | 84.14 | ok |
| gdal-feature | 28.04 | 0.548 [0.540, 0.555] | 3.756 [3.641, 3.846] | 55.3 | 127.4 | 80.11 | ok |
| gdal-raster | 62.10 | 1.224 [1.212, 1.247] | 8.340 [8.276, 8.418] | 173.5 | 180.4 | 80.21 | ok |
| gdal-feature-rows | 27.82 | 0.542 [0.537, 0.554] | 3.728 [3.643, 3.765] | 55.1 | 137.6 | 80.11 | ok |
| gdal-raster-rows | 61.87 | 1.216 [1.208, 1.244] | 8.292 [8.209, 8.453] | 173.6 | 179.3 | 79.81 | ok |
| terrio | 31.46 | 0.619 [0.610, 0.629] | 4.206 [4.117, 4.328] | 43.3 | 111.9 | 29.23 | ok |
| cogzilla | 52.53 | 1.033 [1.018, 1.065] | 7.029 [6.928, 7.282] | 86.8 | 342.1 | 206.25 | ok |
| exactextractr | — | — | — | — | — | — | over-budget · Round 1 · Worker reached 513.066 MiB, exceeds 512 MiB RSS limit |
| terra-latest-grid | 127.87 | 2.526 [2.482, 2.775] | 17.289 [16.917, 19.045] | 128.0 | 265.9 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 220.52 | 8.50 | skarve | 6 | 6 | 342.63 |
| skarve-skv | 220.52 | 8.50 | gdal-feature-rows | 11 | 11 | 48.87 |
| skarve-preload-skv | 220.52 | 8.50 | skarve | 6 | 6 | 346.69 |
| skarve-preload-skv | 220.52 | 8.50 | gdal-feature-rows | 11 | 11 | 52.93 |
| skarve-preload-skv | 220.52 | 8.50 | skarve-preload | 6 | 6 | 348.02 |

### stack · 20-band 4096² synthetic locality stress · 4 CPUs

Synthetic 20-band stress · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 100.87 | — | 1.002 [0.983, 1.059] | 382.4 | 41.4 | 14.88 | ok |
| skarve-skv (P) | 101.20 | 0.998 [0.944, 1.017] | — | 371.3 | 32.4 | 14.87 | ok |
| skarve-preload | 100.90 | 0.986 [0.976, 1.002] | — | 380.0 | 153.8 | 127.25 | ok |
| skarve-preload-skv (P) | 94.67 | 0.928 [0.911, 0.955] | 0.928 [0.899, 0.994] | 347.5 | 144.7 | 127.15 | ok |
| exact-feature | 434.23 | 4.282 [4.129, 4.318] | 4.280 [4.197, 4.365] | 845.9 | 187.7 | 84.04 | ok |
| exact-raster | — | — | — | — | — | — | over-budget · Round 0 · Worker reached 514.840 MiB, exceeds 512 MiB RSS limit |
| gdal-feature | 267.54 | 2.646 [2.520, 2.688] | 2.630 [2.587, 2.704] | 688.0 | 168.8 | 80.05 | ok |
| gdal-raster | 1,319.14 | 13.004 [12.554, 13.134] | 13.056 [12.758, 13.388] | 3,771.8 | 278.1 | 80.01 | ok |
| gdal-feature-rows | 269.27 | 2.623 [2.557, 2.767] | 2.694 [2.613, 2.752] | 682.9 | 167.6 | 80.20 | ok |
| gdal-raster-rows | 1,320.27 | 13.042 [12.583, 13.154] | 13.058 [12.766, 13.370] | 3,775.3 | 278.4 | 80.15 | ok |
| terrio | 194.39 | 1.916 [1.854, 1.973] | 1.939 [1.879, 1.987] | 558.9 | 187.3 | 29.33 | ok |
| cogzilla | — | — | — | — | — | — | failed · Round 0 · BadRequestError bbox request spans 720 source blocks, exceeding limit (512) |
| exactextractr | — | — | — | — | — | — | over-budget · Round 0 · Worker reached 526.289 MiB, exceeds 512 MiB RSS limit |
| terra-latest-grid | 101,319.60 | 1,003.510 [960.978, 1,009.102] | 1,004.882 [987.225, 1,026.784] | 206,360.0 | 468.0 | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 10,216.09 | 554.34 | skarve | no finite | none | -10,202.11 |
| skarve-skv | 10,216.09 | 554.34 | terrio | 110 | none | -8,982.80 |
| skarve-preload-skv | 10,216.09 | 554.34 | skarve | 1648 | none | -10,121.46 |
| skarve-preload-skv | 10,216.09 | 554.34 | terrio | 103 | none | -8,902.15 |
| skarve-preload-skv | 10,216.09 | 554.34 | skarve-preload | 1640 | none | -10,135.58 |

## Single-polygon and summary APIs · [carve](../data/recheck/public/geometry/measured/carve)

AMD EPYC 9V45 96-Core Processor · Prepared zones · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344948776](https://github.com/FlorentCf/skarve/actions/runs/52344948776) · [Measured build and worker](../data/recheck/public/geometry/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.57 | — | 3.529 [3.262, 3.855] | 8.6 | 235.5 | 211.21 | ok |
| skarve-skv (P) | 2.43 | 0.283 [0.259, 0.307] | — | 2.4 | 225.1 | 211.20 | ok |
| skarve-rsi (P) | 11.50 | 1.343 [1.253, 1.387] | — | 11.5 | 28.8 | 14.91 | ok |
| exact-feature | 7.92 | 0.933 [0.893, 0.956] | 3.237 [3.017, 3.407] | 7.9 | 99.7 | 92.70 | ok |
| exact-raster | 39.30 | 4.580 [4.427, 4.699] | 16.097 [15.267, 16.732] | 39.3 | 136.3 | 92.39 | ok |
| gdal-feature | 7.95 | 0.925 [0.897, 0.959] | 3.234 [2.994, 3.423] | 7.9 | 97.2 | 88.69 | ok |
| gdal-raster | 60.26 | 7.080 [6.694, 7.356] | 24.799 [22.604, 26.590] | 60.2 | 186.0 | 88.75 | ok |
| terrio | 6.51 | 0.765 [0.742, 0.783] | 2.698 [2.550, 2.970] | 6.5 | 80.3 | 48.44 | ok |
| cogzilla | 8.47 | 0.980 [0.884, 0.997] | 3.517 [3.317, 3.641] | 8.4 | 252.9 | 215.92 | ok |
| skarve-carve | 7.49 | 0.875 [0.829, 0.898] | — | 7.4 | 30.2 | 14.91 | ok |
| skarve-carve-skv (P) | 1.28 | 0.148 [0.140, 0.153] | — | 1.3 | 23.4 | 14.90 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 49 | none | -217.66 |
| skarve-skv | 300.64 | 8.50 | terrio | 74 | none | -246.46 |
| skarve-skv | 300.64 | 8.50 | skarve-carve | 60 | none | -234.73 |
| skarve-carve-skv | 300.64 | 8.50 | skarve | 42 | none | -200.03 |
| skarve-carve-skv | 300.64 | 8.50 | terrio | 58 | none | -228.84 |
| skarve-carve-skv | 300.64 | 8.50 | skarve-carve | 49 | none | -217.11 |
| skarve-rsi | 381.97 | 1.60 | skarve | no finite | none | -428.06 |
| skarve-rsi | 381.97 | 1.60 | terrio | no finite | none | -456.86 |
| skarve-rsi | 381.97 | 1.60 | skarve-carve | no finite | none | -445.13 |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.56 | — | 3.455 [3.306, 3.706] | 8.8 | 230.6 | 211.26 | ok |
| skarve-skv (P) | 2.44 | 0.289 [0.270, 0.302] | — | 2.7 | 225.0 | 211.20 | ok |
| skarve-rsi (P) | 11.44 | 1.344 [1.306, 1.371] | — | 11.4 | 28.7 | 14.84 | ok |
| exact-feature | 7.79 | 0.905 [0.877, 0.940] | 3.182 [3.096, 3.240] | 7.8 | 99.4 | 92.43 | ok |
| exact-raster | 13.11 | 1.521 [1.473, 1.763] | 5.389 [4.994, 6.534] | 41.2 | 147.4 | 92.66 | ok |
| gdal-feature | 7.89 | 0.933 [0.878, 0.996] | 3.216 [3.112, 3.441] | 7.9 | 97.4 | 88.92 | ok |
| gdal-raster | 36.76 | 4.311 [4.210, 4.509] | 15.037 [14.789, 15.523] | 105.8 | 180.7 | 88.87 | ok |
| terrio | 6.56 | 0.776 [0.746, 0.790] | 2.642 [2.598, 2.689] | 6.6 | 80.4 | 54.38 | ok |
| cogzilla | 8.49 | 0.993 [0.944, 1.020] | 3.452 [3.282, 3.654] | 8.7 | 251.5 | 215.84 | ok |
| skarve-carve | 7.34 | 0.854 [0.844, 0.869] | — | 7.3 | 28.8 | 14.81 | ok |
| skarve-carve-skv (P) | 1.23 | 0.143 [0.134, 0.152] | — | 1.2 | 23.5 | 14.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 27 | none | -83.69 |
| skarve-skv | 164.85 | 8.50 | terrio | 41 | none | -110.04 |
| skarve-skv | 164.85 | 8.50 | skarve-carve | 34 | none | -101.37 |
| skarve-carve-skv | 164.85 | 8.50 | skarve | 23 | none | -67.83 |
| skarve-carve-skv | 164.85 | 8.50 | terrio | 31 | none | -94.18 |
| skarve-carve-skv | 164.85 | 8.50 | skarve-carve | 27 | none | -85.51 |
| skarve-rsi | 373.40 | 1.60 | skarve | no finite | none | -410.55 |
| skarve-rsi | 373.40 | 1.60 | terrio | no finite | none | -436.89 |
| skarve-rsi | 373.40 | 1.60 | skarve-carve | no finite | none | -428.22 |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 32.27 | — | 5.915 [5.689, 5.992] | 32.3 | 241.9 | 211.28 | ok |
| skarve-skv (P) | 5.46 | 0.169 [0.167, 0.176] | — | 5.4 | 225.4 | 211.31 | ok |
| skarve-rsi (P) | 37.58 | 1.173 [1.146, 1.248] | — | 37.4 | 37.5 | 14.91 | ok |
| exact-feature | 27.07 | 0.843 [0.828, 0.869] | 5.003 [4.838, 5.072] | 27.0 | 115.3 | 92.54 | ok |
| exact-raster | 32.45 | 1.008 [0.988, 1.028] | 5.960 [5.735, 6.068] | 32.4 | 139.0 | 92.61 | ok |
| gdal-feature | 33.56 | 1.034 [0.871, 1.100] | 6.173 [5.061, 6.447] | 33.6 | 114.1 | 88.90 | ok |
| gdal-raster | 66.81 | 2.069 [2.058, 2.134] | 11.932 [11.749, 12.403] | 66.8 | 171.4 | 88.71 | ok |
| terrio | 23.28 | 0.724 [0.697, 0.753] | 4.302 [4.130, 4.496] | 23.3 | 99.9 | 48.35 | ok |
| cogzilla | 42.46 | 1.312 [1.194, 1.384] | 7.558 [6.703, 8.232] | 42.4 | 300.8 | 215.63 | ok |
| skarve-carve | 28.37 | 0.888 [0.863, 0.900] | — | 28.3 | 34.1 | 14.81 | ok |
| skarve-carve-skv (P) | 3.80 | 0.119 [0.117, 0.122] | — | 3.8 | 23.4 | 14.80 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 12 | 12 | 44.56 |
| skarve-skv | 300.64 | 8.50 | terrio | 17 | none | -68.49 |
| skarve-skv | 300.64 | 8.50 | skarve-carve | 14 | none | -4.39 |
| skarve-carve-skv | 300.64 | 8.50 | skarve | 11 | 11 | 64.94 |
| skarve-carve-skv | 300.64 | 8.50 | terrio | 16 | none | -48.11 |
| skarve-carve-skv | 300.64 | 8.50 | skarve-carve | 13 | 13 | 16.00 |
| skarve-rsi | 381.97 | 1.60 | skarve | no finite | none | -461.77 |
| skarve-rsi | 381.97 | 1.60 | terrio | no finite | none | -574.82 |
| skarve-rsi | 381.97 | 1.60 | skarve-carve | no finite | none | -510.71 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.29 | — | 6.250 [6.023, 6.300] | 33.6 | 241.7 | 211.15 | ok |
| skarve-skv (P) | 5.40 | 0.160 [0.159, 0.166] | — | 5.7 | 225.6 | 211.34 | ok |
| skarve-rsi (P) | 37.17 | 1.116 [1.090, 1.129] | — | 37.2 | 37.5 | 14.91 | ok |
| exact-feature | 16.38 | 0.487 [0.479, 0.506] | 3.026 [2.910, 3.125] | 33.3 | 130.8 | 92.61 | ok |
| exact-raster | 17.04 | 0.508 [0.498, 0.556] | 3.172 [3.081, 3.237] | 44.2 | 149.0 | 92.55 | ok |
| gdal-feature | 15.79 | 0.472 [0.462, 0.518] | 2.919 [2.894, 2.986] | 33.1 | 131.2 | 88.93 | ok |
| gdal-raster | 40.76 | 1.228 [1.191, 1.268] | 7.569 [7.424, 7.922] | 108.6 | 189.4 | 88.88 | ok |
| terrio | 20.38 | 0.625 [0.525, 0.635] | 3.866 [3.222, 4.041] | 29.0 | 112.1 | 54.39 | ok |
| cogzilla | 30.65 | 0.911 [0.897, 0.981] | 5.699 [5.497, 5.967] | 50.2 | 340.5 | 215.65 | ok |
| skarve-carve | 17.46 | 0.525 [0.516, 0.538] | — | 43.5 | 43.1 | 14.91 | ok |
| skarve-carve-skv (P) | 2.57 | 0.077 [0.075, 0.082] | — | 4.4 | 26.0 | 14.90 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 6 | 7 | 191.94 |
| skarve-skv | 164.85 | 8.50 | gdal-feature | 16 | none | -20.78 |
| skarve-skv | 164.85 | 8.50 | skarve-carve | 14 | none | -7.04 |
| skarve-carve-skv | 164.85 | 8.50 | skarve | 6 | 6 | 229.80 |
| skarve-carve-skv | 164.85 | 8.50 | gdal-feature | 13 | 12 | 17.08 |
| skarve-carve-skv | 164.85 | 8.50 | skarve-carve | 12 | 11 | 30.82 |
| skarve-rsi | 373.40 | 1.60 | skarve | no finite | none | -428.09 |
| skarve-rsi | 373.40 | 1.60 | gdal-feature | no finite | none | -640.82 |
| skarve-rsi | 373.40 | 1.60 | skarve-carve | no finite | none | -627.08 |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.92 | — | 2.903 [2.798, 2.988] | 46.9 | 245.7 | 213.48 | ok |
| skarve-skv (P) | 16.20 | 0.345 [0.335, 0.357] | — | 16.1 | 230.0 | 213.41 | ok |
| skarve-rsi (P) | 76.93 | 1.647 [1.578, 1.705] | — | 76.9 | 39.0 | 17.02 | ok |
| exact-feature | 33.18 | 0.700 [0.685, 0.722] | 2.045 [1.970, 2.123] | 33.1 | 108.8 | 92.86 | ok |
| exact-raster | 47.30 | 1.008 [0.841, 1.075] | 2.918 [2.433, 3.120] | 46.8 | 137.5 | 92.68 | ok |
| gdal-feature | 33.09 | 0.701 [0.687, 0.728] | 2.042 [2.004, 2.100] | 33.0 | 109.9 | 89.00 | ok |
| gdal-raster | 68.03 | 1.450 [1.381, 1.497] | 4.211 [4.068, 4.355] | 68.0 | 186.3 | 89.01 | ok |
| terrio | 40.41 | 0.869 [0.835, 0.904] | 2.573 [2.448, 2.618] | 40.4 | 98.1 | 48.91 | ok |
| cogzilla | 57.98 | 1.227 [1.183, 1.263] | 3.603 [3.426, 3.628] | 57.9 | 263.1 | 216.06 | ok |
| skarve-carve | 52.95 | 1.136 [1.104, 1.154] | — | 52.9 | 38.9 | 16.91 | ok |
| skarve-carve-skv (P) | 26.74 | 0.566 [0.557, 0.586] | — | 26.7 | 25.6 | 16.92 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 10 | 10 | 99.25 |
| skarve-skv | 300.64 | 8.50 | gdal-feature | 18 | none | -80.38 |
| skarve-skv | 300.64 | 8.50 | skarve-carve | 9 | 9 | 179.36 |
| skarve-carve-skv | 300.64 | 8.50 | skarve | 15 | none | -39.06 |
| skarve-carve-skv | 300.64 | 8.50 | gdal-feature | 48 | none | -218.68 |
| skarve-carve-skv | 300.64 | 8.50 | skarve-carve | 12 | 12 | 41.06 |
| skarve-rsi | 381.97 | 1.60 | skarve | no finite | none | -768.99 |
| skarve-rsi | 381.97 | 1.60 | gdal-feature | no finite | none | -948.62 |
| skarve-rsi | 381.97 | 1.60 | skarve-carve | no finite | none | -688.88 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 47.38 | — | 3.065 [2.941, 3.088] | 47.7 | 245.9 | 213.41 | ok |
| skarve-skv (P) | 15.62 | 0.326 [0.324, 0.340] | — | 16.4 | 230.9 | 213.62 | ok |
| skarve-rsi (P) | 76.57 | 1.614 [1.583, 1.707] | — | 76.6 | 39.0 | 17.02 | ok |
| exact-feature | 33.19 | 0.696 [0.687, 0.728] | 2.149 [2.084, 2.204] | 33.2 | 118.4 | 92.56 | ok |
| exact-raster | 23.02 | 0.490 [0.470, 0.506] | 1.466 [1.443, 1.544] | 49.7 | 145.1 | 92.87 | ok |
| gdal-feature | 32.98 | 0.691 [0.679, 0.725] | 2.100 [2.089, 2.166] | 33.0 | 125.5 | 88.98 | ok |
| gdal-raster | 43.24 | 0.906 [0.838, 1.014] | 2.734 [2.562, 3.010] | 104.2 | 184.8 | 89.13 | ok |
| terrio | 30.61 | 0.647 [0.626, 0.705] | 1.934 [1.885, 2.175] | 47.1 | 119.2 | 55.85 | ok |
| cogzilla | 56.99 | 1.205 [1.182, 1.226] | 3.657 [3.530, 3.713] | 57.2 | 261.5 | 216.05 | ok |
| skarve-carve | 47.06 | 0.986 [0.978, 1.005] | — | 47.1 | 46.0 | 17.02 | ok |
| skarve-carve-skv (P) | 26.14 | 0.548 [0.541, 0.572] | — | 26.1 | 25.8 | 17.01 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 6 | 6 | 248.82 |
| skarve-skv | 164.85 | 8.50 | exact-raster | 23 | none | -65.26 |
| skarve-skv | 164.85 | 8.50 | skarve-carve | 6 | 6 | 245.69 |
| skarve-carve-skv | 164.85 | 8.50 | skarve | 8 | 8 | 110.77 |
| skarve-carve-skv | 164.85 | 8.50 | exact-raster | no finite | none | -203.31 |
| skarve-carve-skv | 164.85 | 8.50 | skarve-carve | 8 | 8 | 107.63 |
| skarve-rsi | 373.40 | 1.60 | skarve | no finite | none | -798.49 |
| skarve-rsi | 373.40 | 1.60 | exact-raster | no finite | none | -1,112.57 |
| skarve-rsi | 373.40 | 1.60 | skarve-carve | no finite | none | -801.62 |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 70.19 | — | 1.616 [1.565, 1.684] | 70.2 | 264.4 | 214.69 | ok |
| skarve-skv (P) | 43.05 | 0.619 [0.594, 0.639] | — | 43.0 | 236.1 | 214.66 | ok |
| skarve-rsi (P) | 236.75 | 3.388 [3.260, 3.524] | — | 236.7 | 48.7 | 23.35 | ok |
| exact-feature | 80.04 | 1.162 [1.109, 1.184] | 1.862 [1.803, 1.907] | 79.9 | 123.3 | 94.25 | ok |
| exact-raster | 81.04 | 1.144 [1.088, 1.189] | 1.857 [1.789, 1.930] | 81.0 | 139.1 | 94.20 | ok |
| gdal-feature | 70.64 | 0.999 [0.970, 1.037] | 1.636 [1.592, 1.666] | 70.6 | 120.4 | 90.73 | ok |
| gdal-raster | 94.23 | 1.331 [1.213, 1.406] | 2.152 [2.095, 2.242] | 94.1 | 187.6 | 90.34 | ok |
| terrio | 47.91 | 0.699 [0.668, 0.724] | 1.115 [1.085, 1.166] | 47.8 | 136.3 | 51.57 | ok |
| cogzilla | 147.67 | 2.102 [2.033, 2.189] | 3.401 [3.373, 3.523] | 147.7 | 268.7 | 217.26 | ok |
| skarve-carve | 137.77 | 1.973 [1.915, 2.068] | — | 137.7 | 52.7 | 23.23 | ok |
| skarve-carve-skv (P) | 183.51 | 2.655 [2.506, 2.761] | — | 183.5 | 29.1 | 23.24 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 12 | 11 | 73.97 |
| skarve-skv | 300.64 | 8.50 | terrio | 62 | none | -237.87 |
| skarve-skv | 300.64 | 8.50 | skarve-carve | 4 | 4 | 985.24 |
| skarve-carve-skv | 300.64 | 8.50 | skarve | no finite | none | -1,778.52 |
| skarve-carve-skv | 300.64 | 8.50 | terrio | no finite | none | -2,090.35 |
| skarve-carve-skv | 300.64 | 8.50 | skarve-carve | no finite | none | -867.25 |
| skarve-rsi | 381.97 | 1.60 | skarve | no finite | none | -2,536.28 |
| skarve-rsi | 381.97 | 1.60 | terrio | no finite | none | -2,848.12 |
| skarve-rsi | 381.97 | 1.60 | skarve-carve | no finite | none | -1,625.02 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.23 | — | 1.289 [1.214, 1.460] | 77.3 | 274.3 | 214.65 | ok |
| skarve-skv (P) | 27.39 | 0.776 [0.685, 0.824] | — | 50.1 | 238.2 | 214.80 | ok |
| skarve-rsi (P) | 235.45 | 6.275 [5.953, 6.876] | — | 235.4 | 48.7 | 23.35 | ok |
| exact-feature | 71.51 | 1.980 [1.845, 2.116] | 2.558 [2.430, 2.767] | 71.7 | 145.0 | 94.11 | ok |
| exact-raster | 53.52 | 1.467 [1.390, 1.579] | 1.949 [1.832, 2.075] | 81.3 | 149.2 | 94.31 | ok |
| gdal-feature | 62.63 | 1.728 [1.599, 1.902] | 2.266 [2.134, 2.434] | 62.9 | 136.3 | 90.39 | ok |
| gdal-raster | 69.55 | 1.921 [1.769, 2.034] | 2.501 [2.376, 2.719] | 137.0 | 183.4 | 90.69 | ok |
| terrio | 26.52 | 0.743 [0.662, 0.813] | 0.955 [0.932, 1.060] | 66.7 | 125.4 | 59.51 | ok |
| cogzilla | 148.30 | 4.171 [3.734, 4.346] | 5.404 [5.097, 5.568] | 148.5 | 267.4 | 217.23 | ok |
| skarve-carve | 141.16 | 4.019 [3.638, 4.157] | — | 142.0 | 69.8 | 23.35 | ok |
| skarve-carve-skv (P) | 179.50 | 4.993 [4.579, 5.299] | — | 186.4 | 32.1 | 23.22 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 19 | none | -49.63 |
| skarve-skv | 164.85 | 8.50 | terrio | no finite | none | -174.47 |
| skarve-skv | 164.85 | 8.50 | skarve-carve | 2 | 2 | 1,315.87 |
| skarve-carve-skv | 164.85 | 8.50 | skarve | no finite | none | -2,054.92 |
| skarve-carve-skv | 164.85 | 8.50 | terrio | no finite | none | -2,179.76 |
| skarve-carve-skv | 164.85 | 8.50 | skarve-carve | no finite | none | -689.41 |
| skarve-rsi | 373.40 | 1.60 | skarve | no finite | none | -2,943.36 |
| skarve-rsi | 373.40 | 1.60 | terrio | no finite | none | -3,068.20 |
| skarve-rsi | 373.40 | 1.60 | skarve-carve | no finite | none | -1,577.86 |

## Persistent summary APIs · [carve-interactive](../data/recheck/public/geometry/measured/carve-interactive)

AMD EPYC 9V45 96-Core Processor · Persistent session · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344948776](https://github.com/FlorentCf/skarve/actions/runs/52344948776) · [Measured build and worker](../data/recheck/public/geometry/receipt.json)

### visit · 25 different stores · 1 CPU

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.41 | — | 3.161 [3.047, 3.294] | 57.4 | 47.7 | 6.50 | 0.31 | 10.46 | 15.60 | ok |
| skarve-skv (P) | 18.20 | 0.316 [0.304, 0.328] | — | 18.2 | 24.0 | 0.75 | 0.62 | 1.15 | 15.50 | ok |
| skarve-rsi (P) | 56.78 | 0.987 [0.967, 0.998] | — | 56.8 | 45.1 | 10.50 | 0.70 | 10.87 | 15.60 | ok |
| exact-feature | 44.65 | 0.770 [0.748, 0.810] | 2.446 [2.363, 2.608] | 44.6 | 120.6 | 7.84 | 0.40 | 9.55 | 85.19 | ok |
| exact-raster | 53.84 | 0.938 [0.915, 0.991] | 2.932 [2.842, 3.295] | 53.8 | 140.0 | 27.12 | 1.04 | 1.62 | 85.10 | ok |
| gdal-feature | 46.18 | 0.802 [0.783, 0.822] | 2.515 [2.405, 2.741] | 46.2 | 120.0 | 8.70 | 0.37 | 9.51 | 84.65 | ok |
| gdal-raster | 457.89 | 7.945 [7.748, 8.308] | 25.210 [24.771, 27.077] | 457.8 | 171.7 | 52.42 | 16.84 | 17.96 | 84.86 | ok |
| terrio | 24.70 | 0.423 [0.419, 0.439] | 1.355 [1.302, 1.408] | 24.6 | 87.0 | 0.95 | 0.16 | 0.32 | 45.00 | ok |
| cogzilla | 40.85 | 0.707 [0.705, 0.714] | 2.252 [2.162, 2.303] | 40.8 | 266.3 | 7.72 | 0.51 | 7.73 | 215.73 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 8 | 8 | 219.12 |
| skarve-skv | 300.64 | 8.50 | terrio | 47 | none | -215.90 |
| skarve-rsi | 381.97 | 1.60 | skarve | 607 | none | -372.35 |
| skarve-rsi | 381.97 | 1.60 | terrio | no finite | none | -807.37 |

### visit · 25 different stores · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 60.39 | — | 3.262 [3.214, 3.324] | 60.5 | 51.5 | 6.41 | 0.31 | 11.09 | 15.50 | ok |
| skarve-skv (P) | 18.54 | 0.307 [0.301, 0.311] | — | 18.5 | 24.0 | 0.78 | 0.63 | 1.17 | 15.50 | ok |
| skarve-rsi (P) | 56.97 | 0.946 [0.930, 0.987] | — | 57.0 | 45.8 | 10.38 | 0.70 | 10.92 | 15.50 | ok |
| exact-feature | 37.72 | 0.625 [0.598, 0.683] | 2.045 [1.988, 2.241] | 37.8 | 124.5 | 7.69 | 0.41 | 7.73 | 85.38 | ok |
| exact-raster | 297.44 | 4.904 [4.781, 4.984] | 16.035 [15.550, 16.269] | 940.8 | 140.2 | 12.31 | 11.48 | 13.44 | 85.17 | ok |
| gdal-feature | 43.08 | 0.721 [0.672, 0.799] | 2.344 [2.268, 2.658] | 43.2 | 126.5 | 8.76 | 0.39 | 8.98 | 84.72 | ok |
| gdal-raster | 777.38 | 12.992 [12.820, 13.178] | 42.356 [41.693, 43.186] | 2,341.0 | 181.5 | 31.53 | 31.02 | 33.50 | 84.71 | ok |
| terrio | 15.30 | 0.253 [0.237, 0.289] | 0.824 [0.761, 0.933] | 38.3 | 124.8 | 1.09 | 0.17 | 0.25 | 45.03 | ok |
| cogzilla | 41.20 | 0.679 [0.666, 0.704] | 2.221 [2.190, 2.256] | 41.5 | 264.8 | 7.72 | 0.51 | 7.72 | 215.75 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 4 | 4 | 379.94 |
| skarve-skv | 164.85 | 8.50 | terrio | no finite | none | -197.71 |
| skarve-rsi | 373.40 | 1.60 | skarve | 110 | none | -337.79 |
| skarve-rsi | 373.40 | 1.60 | terrio | no finite | none | -915.45 |

### return · 25 visits to one store · 1 CPU

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.99 | — | 0.971 [0.961, 0.989] | 13.9 | 29.4 | 6.96 | 0.26 | 0.38 | 15.49 | ok |
| skarve-skv (P) | 14.31 | 1.030 [1.011, 1.040] | — | 14.3 | 24.0 | 0.78 | 0.54 | 0.64 | 15.59 | ok |
| skarve-rsi (P) | 29.10 | 2.091 [2.016, 2.177] | — | 29.0 | 33.2 | 10.96 | 0.70 | 0.84 | 15.59 | ok |
| exact-feature | 17.24 | 1.259 [1.221, 1.272] | 1.222 [1.204, 1.239] | 17.2 | 95.7 | 7.83 | 0.37 | 0.68 | 85.20 | ok |
| exact-raster | 54.37 | 3.902 [3.771, 4.064] | 3.800 [3.716, 3.974] | 54.3 | 143.9 | 27.46 | 1.02 | 1.63 | 85.29 | ok |
| gdal-feature | 16.32 | 1.167 [1.155, 1.233] | 1.163 [1.126, 1.187] | 16.3 | 100.1 | 7.83 | 0.32 | 0.65 | 84.83 | ok |
| gdal-raster | 470.28 | 33.883 [32.229, 34.870] | 32.620 [31.900, 33.463] | 470.1 | 171.7 | 45.06 | 17.13 | 18.34 | 84.80 | ok |
| terrio | 24.49 | 1.748 [1.727, 1.830] | 1.725 [1.670, 1.774] | 24.4 | 86.9 | 0.94 | 0.15 | 0.29 | 44.88 | ok |
| cogzilla | 18.86 | 1.349 [1.331, 1.392] | 1.343 [1.284, 1.368] | 18.8 | 253.2 | 7.78 | 0.43 | 0.59 | 215.83 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | no finite | none | -305.27 |
| skarve-skv | 300.64 | 8.50 | gdal-feature | 150 | none | -269.94 |
| skarve-rsi | 381.97 | 1.60 | skarve | no finite | none | -582.91 |
| skarve-rsi | 381.97 | 1.60 | gdal-feature | no finite | none | -547.58 |

### return · 25 visits to one store · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.90 | — | 0.963 [0.954, 0.993] | 13.9 | 29.5 | 6.83 | 0.27 | 0.38 | 15.60 | ok |
| skarve-skv (P) | 14.40 | 1.039 [1.007, 1.049] | — | 14.4 | 24.0 | 0.79 | 0.53 | 0.66 | 15.59 | ok |
| skarve-rsi (P) | 28.97 | 2.075 [2.052, 2.102] | — | 29.0 | 29.4 | 10.74 | 0.71 | 0.87 | 15.60 | ok |
| exact-feature | 17.37 | 1.245 [1.237, 1.266] | 1.199 [1.188, 1.230] | 17.4 | 95.6 | 7.78 | 0.37 | 0.69 | 85.15 | ok |
| exact-raster | 298.60 | 21.554 [20.993, 21.758] | 20.765 [20.291, 20.959] | 948.2 | 139.8 | 12.13 | 11.76 | 13.25 | 85.13 | ok |
| gdal-feature | 16.44 | 1.186 [1.155, 1.203] | 1.143 [1.102, 1.159] | 16.4 | 99.0 | 7.81 | 0.33 | 0.63 | 84.86 | ok |
| gdal-raster | 787.30 | 56.705 [55.704, 57.466] | 54.783 [53.676, 55.283] | 2,376.4 | 181.2 | 31.93 | 31.29 | 33.27 | 84.71 | ok |
| terrio | 15.90 | 1.144 [1.094, 1.235] | 1.104 [1.047, 1.195] | 39.2 | 124.2 | 1.14 | 0.17 | 0.25 | 44.88 | ok |
| cogzilla | 19.12 | 1.369 [1.352, 1.384] | 1.318 [1.299, 1.352] | 19.3 | 251.7 | 7.78 | 0.43 | 0.59 | 215.72 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | no finite | none | -171.09 |
| skarve-skv | 164.85 | 8.50 | terrio | 110 | none | -140.85 |
| skarve-rsi | 373.40 | 1.60 | skarve | no finite | none | -568.06 |
| skarve-rsi | 373.40 | 1.60 | terrio | no finite | none | -537.81 |

## Local Sabre service · [service](../data/recheck/public/methods/measured/service)

AMD EPYC 7763 64-Core Processor · Resident raster · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344814237](https://github.com/FlorentCf/skarve/actions/runs/52344814237) · [Measured build and worker](../data/recheck/public/methods/receipt.json)

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Service calls | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.80 | — | 0.616 [0.608, 0.625] | 15.2 | 241.9 | — | 219.47 | — | ok |
| skarve-skv (P) | 24.12 | 1.622 [1.600, 1.645] | — | 25.3 | 230.4 | — | 219.59 | — | ok |
| exact-feature | 18.60 | 1.255 [1.232, 1.262] | 0.774 [0.763, 0.776] | 18.6 | 111.9 | — | 92.90 | — | ok |
| exact-raster | 35.47 | 2.392 [2.377, 2.415] | 1.475 [1.456, 1.502] | 79.9 | 147.9 | — | 92.86 | — | ok |
| gdal-feature | 17.85 | 1.196 [1.175, 1.213] | 0.737 [0.731, 0.744] | 17.9 | 109.7 | — | 88.98 | — | ok |
| gdal-raster | 65.00 | 4.390 [4.318, 4.496] | 2.706 [2.655, 2.740] | 167.5 | 181.4 | — | 89.24 | — | ok |
| terrio | 24.95 | 1.665 [1.640, 1.782] | 1.037 [1.008, 1.099] | 42.1 | 104.2 | — | 91.59 | — | ok |
| cogzilla | 56.50 | 3.812 [3.754, 3.831] | 2.344 [2.324, 2.360] | 56.5 | 259.7 | — | 221.73 | — | ok |
| sabre | 483.45 | 32.654 [32.260, 32.729] | 20.035 [19.850, 20.187] | 484.4 | 48.9 | 12.00 | 48.59 | 21.87 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 220.52 | 8.50 | skarve | no finite | none | -340.84 |
| skarve-skv | 220.52 | 8.50 | gdal-feature | no finite | none | -302.87 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Service calls | Setup MiB | Server MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.20 | — | 0.977 [0.961, 1.082] | 61.9 | 243.0 | — | 224.49 | — | ok |
| skarve-skv (P) | 34.06 | 1.023 [0.924, 1.040] | — | 65.5 | 244.8 | — | 224.70 | — | ok |
| exact-feature | 74.97 | 2.262 [1.991, 2.306] | 2.202 [1.934, 2.252] | 75.0 | 99.0 | — | 98.13 | — | ok |
| exact-raster | 53.69 | 1.617 [1.422, 1.653] | 1.582 [1.394, 1.609] | 53.7 | 99.8 | — | 98.38 | — | ok |
| gdal-feature | 30.82 | 0.925 [0.821, 0.953] | 0.905 [0.803, 0.927] | 30.8 | 94.9 | — | 94.46 | — | ok |
| gdal-raster | 30.59 | 0.921 [0.814, 0.941] | 0.900 [0.791, 0.919] | 30.6 | 96.1 | — | 94.56 | — | ok |
| terrio | 40.94 | 1.230 [1.095, 1.265] | 1.202 [1.082, 1.233] | 151.4 | 91.3 | — | 69.41 | — | ok |
| cogzilla | 113.69 | 3.437 [3.022, 3.506] | 3.347 [2.953, 3.414] | 113.7 | 245.5 | — | 225.18 | — | ok |
| sabre | 873.77 | 26.316 [23.379, 26.944] | 25.840 [22.763, 26.090] | 896.8 | 74.1 | 416.00 | 74.06 | 7.47 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7.38 | 0.12 | skarve | no finite | none | -16.05 |
| skarve-skv | 7.38 | 0.12 | gdal-raster | no finite | none | -70.17 |

## Build plus measured file sessions · [sessions](../data/recheck/public/sessions/measured/sessions)

INTEL(R) XEON(R) PLATINUM 8573C · Session total including construction · [driver](https://github.com/FlorentCf/skarve/commit/deb3c4d679e2245ba1c4ee65761f34a4c2206892)

[Workflow 52344893124](https://github.com/FlorentCf/skarve/actions/runs/52344893124) · [Measured build and worker](../data/recheck/public/sessions/receipt.json)

**Whole-session clock.** The median includes a new build on each prepared path. The verification column is a separate measurement after the last call. All readers start with the original TIFF. Through 1st includes construction when applicable. Visit cycles the same 25 stores three times, one per call. [Every prefix](../data/recheck/export/sessions.csv) is priced separately.

### three · 64 calls · Djibouti population within 3 km · 1 CPU

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 741.99 | — | 1.433 [1.416, 1.442] | 741.0 | 51.1 | — | 12.43 | — | ok |
| skarve-skv (P) | 516.43 | 0.698 [0.693, 0.706] | — | 479.1 | 71.7 | 405.65 | 407.70 | 44.16 | ok |
| exact-feature | 1,012.94 | 1.361 [1.352, 1.366] | 1.957 [1.925, 1.968] | 1,011.7 | 102.8 | — | 16.98 | — | ok |
| exact-raster | 4,180.69 | 5.692 [5.307, 5.748] | 8.102 [7.526, 8.278] | 4,180.7 | 141.6 | — | 69.33 | — | ok |
| gdal-feature | 1,008.90 | 1.362 [1.353, 1.369] | 1.952 [1.937, 1.970] | 1,008.8 | 102.2 | — | 16.84 | — | ok |
| gdal-raster | 5,730.93 | 7.719 [7.688, 7.794] | 11.057 [10.955, 11.170] | 5,729.8 | 177.3 | — | 91.12 | — | ok |
| gdal-feature-rows | 1,010.82 | 1.361 [1.351, 1.367] | 1.949 [1.926, 1.966] | 1,010.7 | 102.0 | — | 16.91 | — | ok |
| terrio | 758.89 | 1.023 [1.007, 1.033] | 1.470 [1.436, 1.478] | 758.6 | 96.8 | — | 13.10 | — | ok |
| cogzilla | 1,005.72 | 1.358 [1.347, 1.369] | 1.947 [1.912, 1.968] | 1,005.1 | 255.5 | — | 17.59 | — | ok |
| geos-grid | 974.12 | 1.315 [1.307, 1.321] | 1.885 [1.867, 1.896] | 974.2 | 84.4 | — | 16.17 | — | ok |
| prefix-direct | 1,030.00 | 1.392 [1.380, 1.402] | 1.993 [1.973, 2.011] | 1,029.9 | 265.1 | — | 17.87 | — | ok |
| prefix-map (P) | 313.36 | 0.422 [0.418, 0.426] | 0.606 [0.597, 0.612] | 313.4 | 427.7 | 123.33 | 127.56 | 116.28 | ok |

### three · 64 calls · Djibouti population within 3 km · 4 CPUs

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 744.23 | — | 2.072 [2.058, 2.082] | 758.4 | 38.2 | — | 12.59 | — | ok |
| skarve-skv (P) | 359.80 | 0.483 [0.480, 0.486] | — | 597.9 | 78.8 | 241.89 | 244.18 | 16.45 | ok |
| exact-feature | 1,009.92 | 1.356 [1.351, 1.361] | 2.811 [2.789, 2.832] | 1,010.0 | 103.1 | — | 16.78 | — | ok |
| exact-raster | 1,674.98 | 2.251 [2.225, 2.260] | 4.647 [4.626, 4.686] | 4,954.1 | 147.5 | — | 26.47 | — | ok |
| gdal-feature | 1,009.95 | 1.358 [1.353, 1.366] | 2.812 [2.796, 2.825] | 1,010.1 | 102.4 | — | 16.92 | — | ok |
| gdal-raster | 3,683.26 | 4.950 [4.933, 4.967] | 10.253 [10.178, 10.323] | 11,272.5 | 186.9 | — | 59.25 | — | ok |
| gdal-feature-rows | 1,005.87 | 1.349 [1.345, 1.358] | 2.802 [2.786, 2.818] | 1,005.9 | 102.0 | — | 16.77 | — | ok |
| terrio | 822.09 | 1.105 [1.098, 1.109] | 2.289 [2.269, 2.302] | 899.9 | 88.3 | — | 13.71 | — | ok |
| cogzilla | 1,025.06 | 1.374 [1.365, 1.396] | 2.848 [2.828, 2.886] | 1,039.8 | 255.5 | — | 17.73 | — | ok |
| geos-grid | 1,041.08 | 1.400 [1.393, 1.407] | 2.895 [2.874, 2.922] | 2,118.5 | 83.6 | — | 16.25 | — | ok |
| prefix-direct | 1,032.40 | 1.387 [1.380, 1.393] | 2.874 [2.857, 2.894] | 1,032.6 | 265.3 | — | 17.75 | — | ok |
| prefix-map (P) | 283.88 | 0.381 [0.380, 0.385] | 0.789 [0.783, 0.803] | 398.0 | 435.5 | 94.69 | 98.91 | 88.43 | ok |

### thirty · 18 calls · Djibouti population within 30 km · 1 CPU

WorldPop · Djibouti · 18 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 856.90 | — | 1.658 [1.651, 1.682] | 856.6 | 51.4 | — | 47.80 | — | ok |
| skarve-skv (P) | 515.12 | 0.603 [0.595, 0.606] | — | 478.7 | 71.9 | 406.78 | 413.28 | 44.10 | ok |
| exact-feature | 1,075.79 | 1.250 [1.244, 1.267] | 2.091 [2.069, 2.099] | 1,075.4 | 120.0 | — | 60.70 | — | ok |
| exact-raster | 1,341.91 | 1.568 [1.547, 1.574] | 2.600 [2.596, 2.610] | 1,341.9 | 144.2 | — | 75.64 | — | ok |
| gdal-feature | 1,015.14 | 1.186 [1.177, 1.201] | 1.969 [1.963, 1.998] | 1,015.1 | 120.3 | — | 57.24 | — | ok |
| gdal-raster | 1,823.87 | 2.128 [2.106, 2.133] | 3.536 [3.507, 3.545] | 1,822.5 | 176.9 | — | 101.58 | — | ok |
| gdal-feature-rows | 1,024.10 | 1.196 [1.186, 1.206] | 1.986 [1.980, 1.995] | 1,024.0 | 119.3 | — | 57.81 | — | ok |
| terrio | 809.31 | 0.948 [0.940, 0.955] | 1.574 [1.564, 1.597] | 809.1 | 108.4 | — | 46.18 | — | ok |
| cogzilla | 1,271.81 | 1.481 [1.469, 1.498] | 2.466 [2.439, 2.485] | 1,271.5 | 312.6 | — | 71.83 | — | ok |
| geos-grid | 1,045.26 | 1.220 [1.207, 1.231] | 2.030 [2.018, 2.041] | 1,045.2 | 104.3 | — | 59.06 | — | ok |
| prefix-direct | 1,040.40 | 1.217 [1.202, 1.231] | 2.018 [2.010, 2.034] | 1,040.3 | 284.6 | — | 58.82 | — | ok |
| prefix-map (P) | 180.80 | 0.211 [0.210, 0.213] | 0.350 [0.348, 0.354] | 180.7 | 427.5 | 123.27 | 127.65 | 116.98 | ok |

### thirty · 18 calls · Djibouti population within 30 km · 4 CPUs

WorldPop · Djibouti · 18 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 886.02 | — | 2.533 [2.505, 2.546] | 890.2 | 48.8 | — | 49.16 | — | ok |
| skarve-skv (P) | 350.13 | 0.395 [0.393, 0.399] | — | 579.9 | 79.1 | 240.75 | 247.33 | 16.54 | ok |
| exact-feature | 578.21 | 0.655 [0.651, 0.657] | 1.656 [1.637, 1.661] | 1,182.4 | 131.5 | — | 33.65 | — | ok |
| exact-raster | 616.42 | 0.697 [0.687, 0.706] | 1.758 [1.738, 1.789] | 1,577.4 | 156.2 | — | 35.83 | — | ok |
| gdal-feature | 556.42 | 0.632 [0.624, 0.636] | 1.592 [1.575, 1.611] | 1,167.9 | 137.8 | — | 32.39 | — | ok |
| gdal-raster | 1,217.70 | 1.377 [1.368, 1.385] | 3.482 [3.448, 3.510] | 3,444.2 | 184.8 | — | 68.18 | — | ok |
| gdal-feature-rows | 553.39 | 0.626 [0.621, 0.631] | 1.580 [1.572, 1.600] | 1,162.4 | 136.5 | — | 31.90 | — | ok |
| terrio | 593.01 | 0.672 [0.657, 0.700] | 1.699 [1.658, 1.767] | 835.6 | 122.6 | — | 34.01 | — | ok |
| cogzilla | 1,012.28 | 1.141 [1.136, 1.150] | 2.886 [2.872, 2.903] | 1,621.6 | 348.4 | — | 56.23 | — | ok |
| geos-grid | 611.52 | 0.692 [0.684, 0.695] | 1.746 [1.730, 1.756] | 1,766.9 | 139.6 | — | 33.27 | — | ok |
| prefix-direct | 562.98 | 0.639 [0.634, 0.644] | 1.612 [1.600, 1.620] | 1,166.8 | 300.1 | — | 32.87 | — | ok |
| prefix-map (P) | 150.69 | 0.170 [0.169, 0.173] | 0.430 [0.428, 0.435] | 266.5 | 435.2 | 93.29 | 97.74 | 88.32 | ok |

### drive · 16 calls · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 192 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,122.54 | — | 1.543 [1.530, 1.546] | 1,122.1 | 51.8 | — | 70.22 | — | ok |
| skarve-skv (P) | 728.05 | 0.648 [0.647, 0.654] | — | 692.4 | 77.7 | 406.62 | 427.29 | 43.85 | ok |
| exact-feature | 1,097.75 | 0.980 [0.976, 0.984] | 1.507 [1.500, 1.514] | 1,097.7 | 112.1 | — | 69.64 | — | ok |
| exact-raster | 1,329.98 | 1.187 [1.164, 1.193] | 1.820 [1.796, 1.849] | 1,330.0 | 141.8 | — | 86.33 | — | ok |
| gdal-feature | 1,006.80 | 0.897 [0.889, 0.901] | 1.385 [1.369, 1.388] | 1,006.5 | 112.2 | — | 62.84 | — | ok |
| gdal-raster | 1,745.30 | 1.560 [1.516, 1.566] | 2.393 [2.343, 2.415] | 1,745.2 | 176.8 | — | 110.37 | — | ok |
| gdal-feature-rows | 1,044.33 | 0.928 [0.926, 0.933] | 1.434 [1.427, 1.437] | 1,043.2 | 111.0 | — | 66.10 | — | ok |
| terrio | 1,153.96 | 1.029 [1.024, 1.035] | 1.586 [1.574, 1.594] | 1,153.7 | 106.1 | — | 73.57 | — | ok |
| cogzilla | 1,469.66 | 1.313 [1.309, 1.316] | 2.021 [2.011, 2.028] | 1,469.3 | 267.8 | — | 92.79 | — | ok |
| geos-grid | 1,114.36 | 0.993 [0.982, 1.001] | 1.536 [1.502, 1.542] | 1,114.3 | 97.3 | — | 71.06 | — | ok |
| prefix-direct | 1,027.69 | 0.915 [0.914, 0.921] | 1.410 [1.404, 1.418] | 1,027.6 | 293.5 | — | 65.64 | — | ok |
| prefix-map (P) | 222.38 | 0.199 [0.196, 0.200] | 0.305 [0.302, 0.308] | 222.4 | 429.0 | 123.16 | 132.49 | 117.28 | ok |

### drive · 16 calls · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 192 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,146.18 | — | 2.038 [2.027, 2.051] | 1,151.4 | 51.7 | — | 71.68 | — | ok |
| skarve-skv (P) | 562.81 | 0.491 [0.488, 0.493] | — | 805.9 | 83.8 | 241.87 | 262.23 | 16.54 | ok |
| exact-feature | 1,096.35 | 0.953 [0.950, 0.960] | 1.946 [1.937, 1.957] | 1,096.5 | 122.3 | — | 69.23 | — | ok |
| exact-raster | 703.70 | 0.614 [0.608, 0.616] | 1.249 [1.241, 1.256] | 1,570.5 | 149.2 | — | 44.73 | — | ok |
| gdal-feature | 1,005.58 | 0.876 [0.872, 0.880] | 1.786 [1.780, 1.791] | 1,006.8 | 124.9 | — | 63.55 | — | ok |
| gdal-raster | 1,207.74 | 1.052 [1.044, 1.057] | 2.142 [2.122, 2.157] | 3,088.9 | 183.8 | — | 76.01 | — | ok |
| gdal-feature-rows | 1,059.81 | 0.921 [0.877, 0.940] | 1.882 [1.784, 1.908] | 1,061.1 | 124.2 | — | 64.21 | — | ok |
| terrio | 850.31 | 0.741 [0.717, 0.769] | 1.502 [1.462, 1.566] | 1,376.9 | 126.1 | — | 52.23 | — | ok |
| cogzilla | 1,411.22 | 1.231 [1.225, 1.237] | 2.513 [2.504, 2.520] | 1,415.9 | 265.5 | — | 88.77 | — | ok |
| geos-grid | 555.35 | 0.483 [0.481, 0.487] | 0.986 [0.981, 0.991] | 1,656.4 | 119.2 | — | 34.16 | — | ok |
| prefix-direct | 572.74 | 0.499 [0.498, 0.506] | 1.018 [1.015, 1.035] | 1,127.4 | 306.2 | — | 38.00 | — | ok |
| prefix-map (P) | 197.18 | 0.172 [0.169, 0.174] | 0.350 [0.344, 0.356] | 305.4 | 436.7 | 97.42 | 106.89 | 89.37 | ok |

### retail · 12 calls · 256 overlapping proxy store catchments · 1 CPU

WorldPop · Djibouti · 3,072 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,234.68 | — | 1.116 [1.113, 1.119] | 1,234.4 | 64.0 | — | 102.74 | — | ok |
| skarve-skv (P) | 1,106.43 | 0.896 [0.894, 0.899] | — | 1,071.8 | 85.8 | 406.97 | 465.44 | 44.40 | ok |
| exact-feature | 1,722.63 | 1.396 [1.390, 1.401] | 1.559 [1.552, 1.561] | 1,722.5 | 126.1 | — | 144.62 | — | ok |
| exact-raster | 1,531.50 | 1.240 [1.238, 1.244] | 1.383 [1.379, 1.386] | 1,531.2 | 145.0 | — | 127.79 | — | ok |
| gdal-feature | 1,500.05 | 1.213 [1.209, 1.217] | 1.355 [1.348, 1.357] | 1,500.0 | 124.9 | — | 125.42 | — | ok |
| gdal-raster | 1,757.49 | 1.421 [1.401, 1.437] | 1.587 [1.550, 1.605] | 1,757.4 | 179.5 | — | 146.66 | — | ok |
| gdal-feature-rows | 1,541.06 | 1.248 [1.244, 1.257] | 1.393 [1.390, 1.399] | 1,541.1 | 125.3 | — | 129.24 | — | ok |
| terrio | 1,102.41 | 0.895 [0.887, 0.900] | 0.997 [0.991, 1.005] | 1,102.1 | 146.3 | — | 92.17 | — | ok |
| cogzilla | 2,958.67 | 2.396 [2.390, 2.401] | 2.674 [2.670, 2.677] | 2,958.3 | 276.1 | — | 247.11 | — | ok |
| geos-grid | 1,460.88 | 1.184 [1.179, 1.188] | 1.320 [1.317, 1.323] | 1,460.5 | 153.3 | — | 122.45 | — | ok |
| prefix-direct | 1,507.38 | 1.216 [1.200, 1.228] | 1.362 [1.334, 1.371] | 1,507.4 | 400.4 | — | 122.21 | — | ok |
| prefix-map (P) | 290.67 | 0.236 [0.233, 0.239] | 0.262 [0.261, 0.267] | 290.6 | 432.9 | 123.36 | 147.02 | 111.80 | ok |

### retail · 12 calls · 256 overlapping proxy store catchments · 4 CPUs

WorldPop · Djibouti · 3,072 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 657.78 | — | 0.953 [0.927, 0.967] | 1,429.3 | 86.2 | — | 55.25 | — | ok |
| skarve-skv (P) | 694.07 | 1.049 [1.034, 1.079] | — | 1,350.8 | 84.0 | 242.00 | 280.97 | 16.39 | ok |
| exact-feature | 1,703.26 | 2.594 [2.533, 2.660] | 2.453 [2.448, 2.477] | 1,705.4 | 145.1 | — | 143.34 | — | ok |
| exact-raster | 1,177.02 | 1.793 [1.748, 1.839] | 1.694 [1.689, 1.717] | 1,834.5 | 164.9 | — | 98.25 | — | ok |
| gdal-feature | 1,475.95 | 2.244 [2.192, 2.310] | 2.127 [2.109, 2.150] | 1,478.7 | 146.0 | — | 123.54 | — | ok |
| gdal-raster | 1,369.72 | 2.092 [2.034, 2.137] | 1.975 [1.967, 1.996] | 2,800.2 | 185.5 | — | 114.92 | — | ok |
| gdal-feature-rows | 1,524.26 | 2.310 [2.260, 2.392] | 2.197 [2.180, 2.218] | 1,527.1 | 156.0 | — | 127.30 | — | ok |
| terrio | 633.68 | 0.963 [0.935, 0.999] | 0.918 [0.899, 0.941] | 1,578.4 | 153.2 | — | 57.46 | — | ok |
| cogzilla | 2,958.87 | 4.462 [4.399, 4.645] | 4.256 [4.224, 4.282] | 2,962.1 | 274.3 | — | 246.74 | — | ok |
| geos-grid | 706.41 | 1.071 [1.057, 1.106] | 1.019 [1.012, 1.040] | 2,292.4 | 182.6 | — | 59.39 | — | ok |
| prefix-direct | 980.76 | 1.492 [1.460, 1.526] | 1.410 [1.402, 1.424] | 1,729.3 | 419.5 | — | 81.84 | — | ok |
| prefix-map (P) | 266.88 | 0.406 [0.388, 0.425] | 0.385 [0.375, 0.393] | 379.7 | 441.0 | 95.14 | 118.51 | 89.35 | ok |

### visit · 75 calls · 25 successive store queries · 1 CPU

WorldPop · Djibouti · 75 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,064.35 | — | 1.927 [1.922, 1.936] | 1,063.4 | 59.9 | — | 12.00 | — | ok |
| skarve-skv (P) | 552.21 | 0.519 [0.517, 0.520] | — | 516.0 | 71.7 | 406.12 | 408.17 | 44.26 | ok |
| exact-feature | 1,352.86 | 1.266 [1.262, 1.277] | 2.441 [2.432, 2.458] | 1,352.9 | 110.0 | — | 16.94 | — | ok |
| exact-raster | 5,156.98 | 4.838 [4.777, 4.893] | 9.326 [9.216, 9.399] | 5,155.6 | 139.3 | — | 70.73 | — | ok |
| gdal-feature | 1,320.11 | 1.245 [1.233, 1.250] | 2.394 [2.380, 2.406] | 1,320.1 | 111.3 | — | 17.15 | — | ok |
| gdal-raster | 6,850.29 | 6.435 [6.354, 6.549] | 12.385 [12.159, 12.627] | 6,848.8 | 178.1 | — | 92.22 | — | ok |
| gdal-feature-rows | 1,336.56 | 1.255 [1.224, 1.259] | 2.415 [2.356, 2.431] | 1,336.8 | 108.9 | — | 16.78 | — | ok |
| terrio | 1,018.22 | 0.956 [0.946, 0.967] | 1.843 [1.826, 1.864] | 1,017.9 | 100.2 | — | 13.93 | — | ok |
| cogzilla | 1,175.89 | 1.105 [1.092, 1.114] | 2.121 [2.108, 2.147] | 1,175.6 | 295.1 | — | 15.80 | — | ok |
| geos-grid | 1,280.92 | 1.206 [1.198, 1.210] | 2.319 [2.303, 2.332] | 1,281.0 | 90.6 | — | 15.96 | — | ok |
| prefix-direct | 1,372.39 | 1.287 [1.282, 1.295] | 2.483 [2.455, 2.497] | 1,372.5 | 273.1 | — | 17.80 | — | ok |
| prefix-map (P) | 346.82 | 0.326 [0.324, 0.328] | 0.628 [0.624, 0.632] | 346.6 | 427.8 | 123.38 | 127.61 | 116.59 | ok |

### visit · 75 calls · 25 successive store queries · 4 CPUs

WorldPop · Djibouti · 75 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,080.17 | — | 2.712 [2.681, 2.740] | 1,097.0 | 44.6 | — | 12.25 | — | ok |
| skarve-skv (P) | 399.19 | 0.369 [0.365, 0.373] | — | 641.0 | 78.6 | 242.11 | 244.40 | 16.46 | ok |
| exact-feature | 1,236.10 | 1.149 [1.140, 1.151] | 3.100 [3.066, 3.149] | 1,319.6 | 129.7 | — | 16.99 | — | ok |
| exact-raster | 1,995.13 | 1.846 [1.805, 1.851] | 4.996 [4.929, 5.063] | 5,896.3 | 147.6 | — | 27.11 | — | ok |
| gdal-feature | 1,249.04 | 1.154 [1.151, 1.158] | 3.143 [3.092, 3.171] | 1,338.9 | 134.5 | — | 17.09 | — | ok |
| gdal-raster | 4,365.36 | 4.028 [4.001, 4.062] | 10.964 [10.826, 11.018] | 13,343.4 | 187.8 | — | 59.07 | — | ok |
| gdal-feature-rows | 1,240.32 | 1.151 [1.140, 1.159] | 3.095 [3.074, 3.154] | 1,326.3 | 122.6 | — | 16.99 | — | ok |
| terrio | 1,054.39 | 0.973 [0.965, 0.983] | 2.635 [2.602, 2.663] | 1,220.8 | 116.8 | — | 14.57 | — | ok |
| cogzilla | 1,159.38 | 1.067 [1.052, 1.078] | 2.888 [2.872, 2.964] | 1,253.4 | 327.4 | — | 16.11 | — | ok |
| geos-grid | 1,279.80 | 1.189 [1.183, 1.199] | 3.217 [3.175, 3.263] | 2,604.5 | 109.5 | — | 16.46 | — | ok |
| prefix-direct | 1,269.08 | 1.177 [1.161, 1.185] | 3.167 [3.126, 3.228] | 1,350.7 | 290.0 | — | 17.83 | — | ok |
| prefix-map (P) | 323.63 | 0.300 [0.296, 0.303] | 0.810 [0.804, 0.815] | 438.0 | 435.9 | 95.81 | 100.20 | 89.23 | ok |

## In-memory population sums · [decoded](../data/recheck/public/decoded/measured/decoded)

AMD EPYC 7763 64-Core Processor · Decoded raster and zones in memory · [driver](https://github.com/FlorentCf/skarve/commit/5d2d697cf69a5444c0b5ed6beba418beb9234ebb)

[Workflow 52347632837](https://github.com/FlorentCf/skarve/actions/runs/52347632837) · [Measured build and worker](../data/recheck/public/decoded/receipt.json)

### three · 3 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 2.14 | — | 2.1 | 315.6 | 315.59 | ok |
| skarve-array-frame | 2.39 | 1.118 [1.068, 1.231] | 2.4 | 331.1 | 331.11 | ok |
| skarve-array-xr | 3.40 | 1.581 [1.502, 1.758] | 3.4 | 379.9 | 379.90 | ok |
| terrio | 0.52 | 0.250 [0.221, 0.259] | 0.5 | 160.3 | 160.27 | ok |
| exact-feature | 1.04 | 0.494 [0.464, 0.515] | 1.0 | 138.8 | 138.82 | ok |
| exact-raster | 2.70 | 1.295 [1.205, 1.395] | 2.7 | 139.0 | 139.03 | ok |
| exact-feature-array | 0.88 | 0.408 [0.378, 0.450] | 0.9 | 138.9 | 138.92 | ok |
| exact-raster-array | 0.90 | 0.419 [0.396, 0.465] | 0.9 | 139.0 | 139.05 | ok |
| gdal-feature | 1.08 | 0.506 [0.484, 0.534] | 1.1 | 139.0 | 138.97 | ok |
| gdal-raster | 35.95 | 16.772 [16.238, 17.691] | 36.0 | 167.1 | 138.96 | ok |
| gdal-feature-rows | 1.01 | 0.469 [0.434, 0.496] | 1.0 | 138.8 | 138.79 | ok |
| gdal-raster-rows | 36.02 | 17.121 [15.844, 17.873] | 36.0 | 166.6 | 138.84 | ok |
| xvec-feature | 11.19 | 5.315 [4.953, 5.540] | 11.2 | 462.7 | 453.27 | ok |
| xvec-raster | 27.35 | 12.790 [12.060, 13.545] | 27.3 | 462.3 | 453.02 | ok |
| exactextractr | 13.65 | 6.564 [6.202, 6.917] | 14.0 | 672.3 | 655.27 | ok |
| terra-latest-grid | 4.49 | 2.126 [2.032, 2.236] | 4.0 | 690.1 | 690.09 | ok |
| controlledburn-rs | 0.16 | 0.073 [0.066, 0.082] | 0.2 | 309.6 | 309.62 | ok |
| burnscars | 0.12 | 0.058 [0.053, 0.065] | 0.1 | 309.5 | 309.51 | ok |
| exactcover | 0.09 | 0.040 [0.038, 0.043] | 0.0905 | 309.6 | 309.64 | ok |
| rasterix-feature | 5.52 | 2.618 [2.512, 2.728] | 5.5 | 485.1 | 456.94 | ok |
| rasterix-raster | 5.43 | 2.646 [2.402, 2.700] | 5.4 | 485.0 | 456.84 | ok |

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 2.13 | — | 2.5 | 325.6 | 319.30 | ok |
| skarve-array-frame | 2.48 | 1.158 [1.133, 1.177] | 2.8 | 335.8 | 334.84 | ok |
| skarve-array-xr | 3.52 | 1.649 [1.574, 1.707] | 3.9 | 383.8 | 383.80 | ok |
| terrio | 0.52 | 0.242 [0.231, 0.254] | 0.6 | 191.0 | 191.02 | ok |
| exact-feature | 1.01 | 0.477 [0.452, 0.497] | 1.0 | 138.9 | 138.90 | ok |
| exact-raster | 2.55 | 1.194 [1.113, 1.283] | 2.6 | 139.1 | 139.11 | ok |
| exact-feature-array | 0.87 | 0.399 [0.369, 0.411] | 0.9 | 138.9 | 138.91 | ok |
| exact-raster-array | 0.87 | 0.404 [0.384, 0.470] | 0.9 | 139.0 | 139.00 | ok |
| gdal-feature | 1.05 | 0.500 [0.465, 0.505] | 1.1 | 138.9 | 138.88 | ok |
| gdal-raster | 36.27 | 16.916 [16.098, 17.363] | 36.3 | 167.2 | 138.88 | ok |
| gdal-feature-rows | 1.09 | 0.513 [0.463, 0.589] | 1.1 | 138.8 | 138.77 | ok |
| gdal-raster-rows | 35.88 | 17.040 [16.516, 17.365] | 35.9 | 166.7 | 138.88 | ok |
| xvec-feature | 10.60 | 5.026 [4.736, 5.104] | 10.6 | 486.6 | 479.17 | ok |
| xvec-raster | 26.59 | 12.616 [12.177, 12.939] | 26.6 | 486.1 | 478.82 | ok |
| exactextractr | 12.72 | 6.006 [5.830, 6.457] | 13.0 | 681.3 | 656.49 | ok |
| terra-latest-grid | 4.14 | 1.947 [1.878, 2.074] | 4.0 | 691.2 | 691.23 | ok |
| controlledburn-rs | 0.16 | 0.072 [0.069, 0.080] | 0.2 | 335.3 | 335.29 | ok |
| burnscars | 0.12 | 0.057 [0.056, 0.065] | 0.1 | 335.6 | 335.64 | ok |
| exactcover | 0.09 | 0.041 [0.039, 0.043] | 0.0921 | 335.5 | 335.54 | ok |
| rasterix-feature | 5.17 | 2.458 [2.266, 2.506] | 5.2 | 509.2 | 483.01 | ok |
| rasterix-raster | 5.20 | 2.451 [2.398, 2.480] | 5.2 | 509.3 | 483.15 | ok |

### thirty · 30 km radius · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 4.05 | — | 4.0 | 315.6 | 315.60 | ok |
| skarve-array-frame | 4.38 | 1.104 [1.036, 1.138] | 4.4 | 330.4 | 330.45 | ok |
| skarve-array-xr | 5.27 | 1.305 [1.204, 1.332] | 5.3 | 379.9 | 379.93 | ok |
| terrio | 6.57 | 1.635 [1.440, 1.763] | 6.5 | 166.0 | 160.28 | ok |
| exact-feature | 9.23 | 2.253 [2.154, 2.355] | 9.2 | 138.9 | 138.87 | ok |
| exact-raster | 10.50 | 2.589 [2.427, 2.730] | 10.5 | 139.0 | 138.95 | ok |
| exact-feature-array | 9.02 | 2.207 [2.053, 2.320] | 9.0 | 138.8 | 138.79 | ok |
| exact-raster-array | 8.94 | 2.172 [2.126, 2.268] | 8.9 | 138.9 | 138.91 | ok |
| gdal-feature | 8.09 | 1.955 [1.886, 2.047] | 8.1 | 138.8 | 138.84 | ok |
| gdal-raster | 42.96 | 10.519 [10.225, 10.837] | 42.9 | 172.0 | 138.80 | ok |
| gdal-feature-rows | 7.89 | 1.937 [1.824, 2.030] | 7.9 | 138.9 | 138.85 | ok |
| gdal-raster-rows | 42.68 | 10.612 [9.910, 10.824] | 42.7 | 171.5 | 138.85 | ok |
| xvec-feature | 21.06 | 5.177 [4.812, 5.335] | 21.0 | 465.3 | 453.12 | ok |
| xvec-raster | 34.77 | 8.593 [7.955, 8.679] | 34.7 | 481.4 | 453.09 | ok |
| exactextractr | 24.98 | 6.169 [5.460, 7.567] | 25.0 | 660.8 | 655.18 | ok |
| terra-latest-grid | 48.92 | 11.932 [11.666, 13.159] | 49.0 | 690.1 | 690.08 | ok |
| controlledburn-rs | 1.10 | 0.270 [0.258, 0.277] | 1.1 | 309.6 | 309.59 | ok |
| burnscars | 0.97 | 0.239 [0.217, 0.251] | 1.0 | 309.6 | 309.59 | ok |
| exactcover | 1.40 | 0.342 [0.318, 0.360] | 1.4 | 309.5 | 309.53 | ok |
| rasterix-feature | 30.63 | 7.570 [7.050, 7.861] | 30.6 | 511.2 | 457.02 | ok |
| rasterix-raster | 31.15 | 7.493 [7.210, 7.608] | 31.1 | 514.1 | 457.08 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 4.29 | — | 4.6 | 325.7 | 319.24 | ok |
| skarve-array-frame | 4.67 | 1.073 [1.033, 1.110] | 5.0 | 335.9 | 334.50 | ok |
| skarve-array-xr | 5.59 | 1.301 [1.232, 1.322] | 5.9 | 383.5 | 383.50 | ok |
| terrio | 6.32 | 1.471 [1.427, 1.512] | 6.6 | 190.4 | 188.95 | ok |
| exact-feature | 9.23 | 2.105 [2.079, 2.287] | 9.2 | 139.0 | 138.97 | ok |
| exact-raster | 10.56 | 2.411 [2.327, 2.559] | 10.6 | 139.0 | 139.03 | ok |
| exact-feature-array | 9.28 | 2.187 [2.104, 2.254] | 9.3 | 138.8 | 138.83 | ok |
| exact-raster-array | 8.91 | 2.027 [1.998, 2.374] | 8.9 | 139.0 | 139.02 | ok |
| gdal-feature | 8.16 | 1.901 [1.816, 2.045] | 8.2 | 138.7 | 138.74 | ok |
| gdal-raster | 43.70 | 10.208 [9.998, 10.279] | 43.7 | 172.1 | 138.98 | ok |
| gdal-feature-rows | 8.00 | 1.902 [1.763, 1.972] | 8.0 | 138.7 | 138.66 | ok |
| gdal-raster-rows | 43.86 | 10.271 [9.791, 10.441] | 43.9 | 171.5 | 138.84 | ok |
| xvec-feature | 21.03 | 4.904 [4.720, 5.158] | 21.0 | 486.2 | 478.79 | ok |
| xvec-raster | 34.97 | 8.102 [7.987, 8.315] | 35.0 | 502.5 | 478.97 | ok |
| exactextractr | 24.70 | 5.745 [4.960, 7.727] | 25.0 | 664.3 | 656.26 | ok |
| terra-latest-grid | 48.52 | 11.377 [10.789, 11.634] | 49.0 | 691.5 | 691.47 | ok |
| controlledburn-rs | 1.09 | 0.256 [0.246, 0.267] | 1.1 | 335.8 | 335.77 | ok |
| burnscars | 0.98 | 0.231 [0.219, 0.247] | 1.0 | 335.7 | 335.66 | ok |
| exactcover | 1.45 | 0.337 [0.312, 0.373] | 1.5 | 335.7 | 335.70 | ok |
| rasterix-feature | 31.31 | 7.227 [7.065, 7.464] | 31.3 | 535.3 | 483.10 | ok |
| rasterix-raster | 31.06 | 7.192 [6.946, 7.562] | 31.1 | 535.5 | 483.29 | ok |

### drive · 12 modeled road catchments of 12 minutes · 1 CPU

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 17.30 | — | 17.3 | 315.9 | 315.85 | ok |
| skarve-array-frame | 18.23 | 1.057 [1.041, 1.063] | 18.2 | 333.3 | 333.31 | ok |
| skarve-array-xr | 18.62 | 1.074 [1.054, 1.081] | 18.5 | 379.8 | 379.81 | ok |
| terrio | 34.99 | 2.011 [1.961, 2.086] | 35.0 | 164.6 | 160.92 | ok |
| exact-feature | 18.74 | 1.086 [1.055, 1.098] | 18.7 | 139.0 | 138.95 | ok |
| exact-raster | 20.04 | 1.136 [1.126, 1.189] | 19.9 | 139.2 | 139.18 | ok |
| exact-feature-array | 18.39 | 1.066 [1.029, 1.082] | 18.4 | 139.2 | 139.19 | ok |
| exact-raster-array | 17.88 | 1.029 [1.013, 1.046] | 17.8 | 139.2 | 139.18 | ok |
| gdal-feature | 17.82 | 1.024 [0.996, 1.047] | 17.8 | 139.1 | 139.11 | ok |
| gdal-raster | 42.08 | 2.430 [2.375, 2.464] | 42.0 | 167.7 | 139.24 | ok |
| gdal-feature-rows | 17.96 | 1.035 [1.031, 1.053] | 17.9 | 139.2 | 139.15 | ok |
| gdal-raster-rows | 52.98 | 3.049 [2.999, 3.108] | 52.9 | 166.8 | 138.96 | ok |
| xvec-feature | 84.15 | 4.881 [4.691, 4.939] | 84.0 | 465.1 | 455.13 | ok |
| xvec-raster | 66.77 | 3.838 [3.757, 3.937] | 66.7 | 481.0 | 455.13 | ok |
| exactextractr | 38.28 | 2.132 [2.032, 2.386] | 38.0 | 670.9 | 655.45 | ok |
| terra-latest-grid | 26.27 | 1.526 [1.487, 1.567] | 26.0 | 690.3 | 690.29 | ok |
| controlledburn-rs | 4.74 | 0.274 [0.270, 0.278] | 4.7 | 310.1 | 310.11 | ok |
| burnscars | 5.19 | 0.300 [0.292, 0.308] | 5.2 | 310.3 | 310.32 | ok |
| exactcover | 2.94 | 0.171 [0.168, 0.173] | 2.9 | 310.2 | 310.24 | ok |
| rasterix-feature | 49.15 | 2.848 [2.771, 2.898] | 49.0 | 486.5 | 458.62 | ok |
| rasterix-raster | 49.36 | 2.852 [2.777, 2.899] | 49.2 | 487.0 | 459.04 | ok |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 17.61 | — | 18.3 | 330.1 | 319.83 | ok |
| skarve-array-frame | 18.62 | 1.062 [1.033, 1.084] | 19.4 | 341.6 | 336.29 | ok |
| skarve-array-xr | 18.69 | 1.073 [1.042, 1.097] | 19.5 | 384.9 | 383.87 | ok |
| terrio | 25.47 | 1.457 [1.430, 1.507] | 43.4 | 193.2 | 193.25 | ok |
| exact-feature | 18.87 | 1.080 [1.048, 1.102] | 18.9 | 139.3 | 139.29 | ok |
| exact-raster | 20.07 | 1.137 [1.122, 1.172] | 20.1 | 139.1 | 139.06 | ok |
| exact-feature-array | 18.71 | 1.059 [1.043, 1.085] | 18.7 | 139.1 | 139.10 | ok |
| exact-raster-array | 18.18 | 1.043 [1.007, 1.050] | 18.2 | 139.3 | 139.26 | ok |
| gdal-feature | 18.06 | 1.030 [1.005, 1.051] | 18.1 | 138.9 | 138.89 | ok |
| gdal-raster | 42.29 | 2.412 [2.365, 2.453] | 42.3 | 167.6 | 139.10 | ok |
| gdal-feature-rows | 18.48 | 1.041 [1.006, 1.071] | 18.5 | 139.1 | 139.05 | ok |
| gdal-raster-rows | 52.89 | 3.030 [2.970, 3.070] | 52.9 | 166.8 | 139.02 | ok |
| xvec-feature | 83.87 | 4.799 [4.638, 4.928] | 83.9 | 489.1 | 481.09 | ok |
| xvec-raster | 66.77 | 3.814 [3.727, 3.899] | 66.7 | 505.1 | 481.17 | ok |
| exactextractr | 37.67 | 2.187 [1.999, 2.412] | 38.0 | 675.4 | 656.79 | ok |
| terra-latest-grid | 26.71 | 1.520 [1.489, 1.564] | 27.0 | 691.6 | 691.55 | ok |
| controlledburn-rs | 4.72 | 0.271 [0.264, 0.288] | 4.7 | 336.4 | 336.37 | ok |
| burnscars | 2.57 | 0.147 [0.133, 0.157] | 8.5 | 336.5 | 336.50 | ok |
| exactcover | 1.62 | 0.092 [0.087, 0.096] | 5.1 | 336.2 | 336.25 | ok |
| rasterix-feature | 49.34 | 2.785 [2.723, 2.877] | 49.3 | 511.1 | 485.18 | ok |
| rasterix-raster | 49.22 | 2.808 [2.769, 2.846] | 49.2 | 511.2 | 484.97 | ok |

### retail · 256 stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 41.97 | — | 42.0 | 315.9 | 315.91 | ok |
| skarve-array-frame | 43.85 | 1.043 [1.033, 1.062] | 43.8 | 333.8 | 333.83 | ok |
| skarve-array-xr | 43.19 | 1.031 [1.018, 1.050] | 43.2 | 380.4 | 380.40 | ok |
| terrio | 43.94 | 1.048 [1.025, 1.069] | 43.9 | 193.7 | 169.59 | ok |
| exact-feature | 87.99 | 2.091 [2.073, 2.165] | 88.0 | 140.3 | 140.32 | ok |
| exact-raster | 75.31 | 1.805 [1.759, 1.826] | 75.2 | 140.4 | 140.36 | ok |
| exact-feature-array | 82.48 | 1.984 [1.952, 2.003] | 82.4 | 140.5 | 140.50 | ok |
| exact-raster-array | 72.94 | 1.736 [1.722, 1.765] | 72.9 | 140.3 | 140.34 | ok |
| gdal-feature | 58.41 | 1.391 [1.378, 1.414] | 58.3 | 140.3 | 140.33 | ok |
| gdal-raster | 89.77 | 2.142 [2.131, 2.177] | 89.7 | 168.8 | 140.49 | ok |
| gdal-feature-rows | 64.58 | 1.545 [1.516, 1.564] | 64.5 | 140.5 | 140.55 | ok |
| gdal-raster-rows | 96.10 | 2.290 [2.259, 2.333] | 96.1 | 168.3 | 140.36 | ok |
| xvec-feature | 808.27 | 19.180 [18.722, 19.599] | 808.0 | 464.9 | 455.15 | ok |
| xvec-raster | 183.34 | 4.402 [4.331, 4.464] | 183.3 | 480.5 | 454.97 | ok |
| exactextractr | 134.06 | 3.197 [3.115, 3.374] | 134.0 | 686.4 | 656.48 | ok |
| terra-latest-grid | 138.98 | 3.347 [3.283, 3.412] | 139.0 | 768.9 | 691.48 | ok |
| controlledburn-rs | 10.45 | 0.249 [0.245, 0.252] | 10.4 | 312.7 | 312.71 | ok |
| burnscars | 13.79 | 0.331 [0.327, 0.346] | 13.8 | 312.7 | 312.65 | ok |
| exactcover | 9.50 | 0.228 [0.224, 0.230] | 9.5 | 312.8 | 312.80 | ok |
| rasterix-feature | 230.11 | 5.518 [5.359, 5.563] | 230.1 | 569.4 | 459.20 | ok |
| rasterix-raster | 227.42 | 5.408 [5.375, 5.514] | 227.3 | 569.0 | 458.69 | ok |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 20.84 | — | 55.3 | 338.4 | 319.98 | ok |
| skarve-array-frame | 23.31 | 1.126 [1.081, 1.168] | 57.9 | 351.0 | 337.63 | ok |
| skarve-array-xr | 22.17 | 1.059 [1.040, 1.086] | 56.2 | 393.3 | 384.11 | ok |
| terrio | 21.31 | 1.016 [0.995, 1.053] | 75.7 | 206.7 | 195.66 | ok |
| exact-feature | 88.19 | 4.215 [4.144, 4.270] | 88.2 | 140.6 | 140.63 | ok |
| exact-raster | 75.09 | 3.589 [3.522, 3.660] | 75.1 | 140.3 | 140.27 | ok |
| exact-feature-array | 82.01 | 3.951 [3.838, 4.018] | 82.0 | 140.4 | 140.40 | ok |
| exact-raster-array | 73.73 | 3.575 [3.444, 3.619] | 73.7 | 140.4 | 140.36 | ok |
| gdal-feature | 58.34 | 2.791 [2.742, 2.858] | 58.3 | 140.2 | 140.20 | ok |
| gdal-raster | 89.61 | 4.307 [4.172, 4.390] | 89.6 | 168.8 | 140.52 | ok |
| gdal-feature-rows | 64.88 | 3.096 [3.046, 3.172] | 64.9 | 140.3 | 140.26 | ok |
| gdal-raster-rows | 96.41 | 4.634 [4.514, 4.696] | 96.4 | 168.2 | 140.50 | ok |
| xvec-feature | 793.42 | 38.140 [36.721, 39.235] | 793.3 | 489.1 | 481.33 | ok |
| xvec-raster | 182.32 | 8.701 [8.493, 8.898] | 182.3 | 504.6 | 480.98 | ok |
| exactextractr | 132.56 | 6.455 [6.096, 6.849] | 132.0 | 689.1 | 657.62 | ok |
| terra-latest-grid | 139.75 | 6.710 [6.554, 7.633] | 140.0 | 771.3 | 692.61 | ok |
| controlledburn-rs | 5.93 | 0.279 [0.270, 0.297] | 17.2 | 338.7 | 338.72 | ok |
| burnscars | 5.76 | 0.276 [0.269, 0.286] | 22.4 | 338.8 | 338.84 | ok |
| exactcover | 4.07 | 0.193 [0.183, 0.199] | 15.7 | 338.7 | 338.69 | ok |
| rasterix-feature | 229.12 | 10.934 [10.709, 11.198] | 229.1 | 593.2 | 485.02 | ok |
| rasterix-raster | 227.69 | 11.004 [10.723, 11.114] | 227.7 | 593.6 | 485.26 | ok |

### hex · 2,048 H3 cells at resolution 7 · 1 CPU

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 99.69 | — | 99.6 | 319.2 | 315.94 | ok |
| skarve-array-frame | 101.95 | 1.021 [1.013, 1.030] | 101.9 | 334.1 | 334.11 | ok |
| skarve-array-xr | 100.75 | 1.010 [1.004, 1.015] | 100.6 | 380.0 | 380.04 | ok |
| terrio | 64.40 | 0.641 [0.634, 0.651] | 64.3 | 218.5 | 168.75 | ok |
| exact-feature | 371.41 | 3.735 [3.685, 3.760] | 371.4 | 139.7 | 139.74 | ok |
| exact-raster | 269.45 | 2.700 [2.684, 2.720] | 269.4 | 149.8 | 140.16 | ok |
| exact-feature-array | 338.92 | 3.407 [3.368, 3.437] | 338.9 | 140.0 | 139.98 | ok |
| exact-raster-array | 265.00 | 2.653 [2.641, 2.668] | 264.9 | 140.1 | 140.12 | ok |
| gdal-feature | 158.52 | 1.590 [1.580, 1.602] | 158.4 | 139.9 | 139.95 | ok |
| gdal-raster | 191.90 | 1.929 [1.916, 1.963] | 191.8 | 169.4 | 140.27 | ok |
| gdal-feature-rows | 214.03 | 2.148 [2.138, 2.170] | 214.0 | 140.1 | 140.14 | ok |
| gdal-raster-rows | 246.34 | 2.476 [2.451, 2.494] | 246.3 | 169.0 | 140.19 | ok |
| xvec-feature | 5,128.31 | 51.531 [51.247, 51.717] | 5,127.8 | 465.2 | 455.30 | ok |
| xvec-raster | 361.12 | 3.619 [3.598, 3.654] | 361.0 | 481.0 | 455.48 | ok |
| exactextractr | 548.49 | 5.502 [5.422, 5.749] | 548.0 | 739.9 | 659.03 | ok |
| terra-latest-grid | 303.12 | 3.047 [3.002, 3.090] | 302.0 | 768.0 | 693.57 | ok |
| controlledburn-rs | 32.76 | 0.330 [0.322, 0.331] | 32.7 | 311.7 | 311.71 | ok |
| burnscars | 45.23 | 0.454 [0.451, 0.457] | 45.2 | 311.6 | 311.64 | ok |
| exactcover | 18.69 | 0.188 [0.184, 0.191] | 18.6 | 311.6 | 311.55 | ok |
| rasterix-feature | 541.21 | 5.430 [5.386, 5.468] | 541.1 | 606.0 | 459.10 | ok |
| rasterix-raster | 542.11 | 5.425 [5.334, 5.453] | 542.0 | 606.3 | 459.52 | ok |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 39.26 | — | 133.4 | 335.9 | 319.72 | ok |
| skarve-array-frame | 41.70 | 1.056 [1.004, 1.106] | 135.8 | 350.1 | 337.76 | ok |
| skarve-array-xr | 41.04 | 1.042 [0.979, 1.077] | 133.3 | 392.0 | 383.79 | ok |
| terrio | 29.59 | 0.750 [0.719, 0.780] | 100.6 | 217.1 | 194.93 | ok |
| exact-feature | 378.83 | 9.575 [9.102, 9.734] | 378.8 | 140.1 | 140.15 | ok |
| exact-raster | 267.40 | 6.810 [6.472, 6.851] | 267.4 | 150.0 | 140.16 | ok |
| exact-feature-array | 338.25 | 8.551 [8.158, 8.789] | 338.2 | 140.1 | 140.06 | ok |
| exact-raster-array | 267.39 | 6.800 [6.455, 6.866] | 267.4 | 140.1 | 140.09 | ok |
| gdal-feature | 159.97 | 4.074 [3.947, 4.106] | 160.0 | 140.2 | 140.24 | ok |
| gdal-raster | 193.37 | 4.879 [4.729, 4.974] | 193.4 | 169.4 | 140.25 | ok |
| gdal-feature-rows | 213.22 | 5.421 [5.180, 5.475] | 213.2 | 139.9 | 139.91 | ok |
| gdal-raster-rows | 249.04 | 6.314 [6.001, 6.406] | 249.0 | 168.9 | 139.97 | ok |
| xvec-feature | 5,162.54 | 131.104 [124.745, 132.646] | 5,162.1 | 489.5 | 481.61 | ok |
| xvec-raster | 365.69 | 9.310 [8.801, 9.371] | 365.7 | 505.3 | 481.77 | ok |
| exactextractr | 542.83 | 13.826 [13.081, 14.056] | 543.0 | 742.6 | 660.39 | ok |
| terra-latest-grid | 308.26 | 7.845 [7.440, 7.945] | 308.0 | 770.7 | 694.91 | ok |
| controlledburn-rs | 17.60 | 0.449 [0.417, 0.456] | 53.2 | 337.4 | 337.37 | ok |
| burnscars | 17.22 | 0.440 [0.408, 0.445] | 68.1 | 337.5 | 337.46 | ok |
| exactcover | 7.17 | 0.180 [0.173, 0.186] | 28.3 | 337.4 | 337.45 | ok |
| rasterix-feature | 550.47 | 13.966 [13.419, 14.026] | 550.4 | 630.4 | 485.48 | ok |
| rasterix-raster | 536.26 | 13.672 [12.975, 13.781] | 536.2 | 630.4 | 485.30 | ok |

### admin · 416 Rwanda reporting areas, population · 1 CPU

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 48.03 | — | 48.0 | 295.5 | 259.85 | ok |
| skarve-array-frame | 55.11 | 1.148 [1.144, 1.151] | 55.1 | 297.5 | 274.54 | ok |
| skarve-array-xr | 50.84 | 1.052 [1.028, 1.064] | 50.8 | 328.6 | 303.75 | ok |
| terrio | 99.43 | 2.067 [2.047, 2.075] | 99.4 | 163.9 | 145.18 | ok |
| exact-feature | 74.81 | 1.550 [1.543, 1.564] | 74.8 | 102.5 | 100.17 | ok |
| exact-raster | 54.20 | 1.124 [1.118, 1.140] | 54.2 | 103.5 | 100.12 | ok |
| exact-feature-array | 68.35 | 1.426 [1.404, 1.434] | 68.4 | 102.4 | 100.23 | ok |
| exact-raster-array | 54.32 | 1.126 [1.114, 1.148] | 54.3 | 103.7 | 100.49 | ok |
| gdal-feature | 30.83 | 0.642 [0.638, 0.646] | 30.8 | 98.6 | 98.11 | ok |
| gdal-raster | 30.80 | 0.640 [0.636, 0.648] | 30.8 | 99.6 | 98.20 | ok |
| gdal-feature-rows | 41.89 | 0.870 [0.866, 0.878] | 41.8 | 99.2 | 98.16 | ok |
| gdal-raster-rows | 41.57 | 0.865 [0.858, 0.873] | 41.5 | 99.0 | 98.06 | ok |
| xvec-feature | 1,349.48 | 28.075 [27.856, 28.230] | 1,349.3 | 441.0 | 426.96 | ok |
| xvec-raster | 374.95 | 7.799 [7.746, 7.837] | 374.9 | 441.6 | 426.77 | ok |
| exactextractr | 117.73 | 2.448 [2.413, 2.555] | 118.0 | 623.6 | 501.56 | ok |
| terra-latest-grid | 44.22 | 0.912 [0.903, 0.930] | 44.0 | 613.0 | 541.03 | ok |
| controlledburn-rs | 7.06 | 0.146 [0.145, 0.152] | 7.0 | 272.0 | 271.99 | ok |
| burnscars | 9.21 | 0.191 [0.190, 0.193] | 9.2 | 271.6 | 271.62 | ok |
| exactcover | 10.28 | 0.214 [0.213, 0.215] | 10.2 | 272.1 | 272.06 | ok |
| rasterix-feature | 409.55 | 8.496 [8.378, 8.620] | 409.5 | 474.3 | 430.86 | ok |
| rasterix-raster | 407.35 | 8.475 [8.409, 8.705] | 407.2 | 475.7 | 430.95 | ok |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 30.86 | — | 64.8 | 298.0 | 259.88 | ok |
| skarve-array-frame | 34.01 | 1.243 [1.068, 1.315] | 64.0 | 300.3 | 275.68 | ok |
| skarve-array-xr | 27.69 | 0.909 [0.874, 1.059] | 57.4 | 333.2 | 303.71 | ok |
| terrio | 41.20 | 1.342 [1.309, 1.558] | 152.2 | 166.1 | 145.49 | ok |
| exact-feature | 74.97 | 2.443 [2.370, 2.855] | 75.0 | 102.5 | 100.27 | ok |
| exact-raster | 54.80 | 1.800 [1.754, 2.087] | 54.8 | 103.6 | 100.30 | ok |
| exact-feature-array | 68.25 | 2.331 [2.170, 2.602] | 68.3 | 102.5 | 100.45 | ok |
| exact-raster-array | 54.79 | 1.885 [1.743, 2.071] | 54.8 | 103.4 | 100.20 | ok |
| gdal-feature | 30.77 | 1.025 [0.981, 1.159] | 30.8 | 98.6 | 98.04 | ok |
| gdal-raster | 30.54 | 1.000 [0.972, 1.153] | 30.5 | 99.4 | 97.93 | ok |
| gdal-feature-rows | 41.87 | 1.395 [1.343, 1.572] | 41.9 | 99.1 | 98.28 | ok |
| gdal-raster-rows | 41.42 | 1.358 [1.330, 1.580] | 41.4 | 99.1 | 98.21 | ok |
| xvec-feature | 1,380.56 | 44.739 [43.781, 53.057] | 1,380.5 | 439.8 | 427.00 | ok |
| xvec-raster | 379.32 | 12.420 [12.069, 14.267] | 379.2 | 441.6 | 426.81 | ok |
| exactextractr | 121.64 | 4.004 [3.796, 4.705] | 122.0 | 623.9 | 501.85 | ok |
| terra-latest-grid | 44.46 | 1.465 [1.418, 1.702] | 45.0 | 612.6 | 540.80 | ok |
| controlledburn-rs | 3.75 | 0.131 [0.117, 0.144] | 11.2 | 273.2 | 272.03 | ok |
| burnscars | 4.10 | 0.136 [0.126, 0.154] | 15.5 | 273.1 | 272.04 | ok |
| exactcover | 4.67 | 0.171 [0.145, 0.186] | 17.6 | 272.7 | 271.93 | ok |
| rasterix-feature | 411.07 | 13.339 [13.171, 15.711] | 411.0 | 474.8 | 432.52 | ok |
| rasterix-raster | 409.46 | 13.617 [13.117, 15.597] | 409.4 | 474.4 | 430.97 | ok |

### boxes · 4,096 disjoint rectangles, night lights · 1 CPU

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 123.18 | — | 123.0 | 340.1 | 327.93 | ok |
| skarve-array-frame | 126.80 | 1.030 [1.026, 1.041] | 126.7 | 346.3 | 346.34 | ok |
| skarve-array-xr | 124.32 | 1.010 [1.005, 1.015] | 124.2 | 397.1 | 397.10 | ok |
| terrio | 110.16 | 0.894 [0.872, 0.916] | 110.1 | 249.5 | 178.08 | ok |
| exact-feature | 373.01 | 3.032 [3.011, 3.044] | 372.9 | 144.4 | 144.41 | ok |
| exact-raster | 252.81 | 2.055 [2.031, 2.093] | 252.7 | 166.9 | 144.46 | ok |
| exact-feature-array | 314.64 | 2.562 [2.538, 2.604] | 314.5 | 144.3 | 144.34 | ok |
| exact-raster-array | 251.97 | 2.051 [2.035, 2.077] | 252.0 | 144.4 | 144.37 | ok |
| gdal-feature | 33.44 | 0.271 [0.269, 0.276] | 33.4 | 144.4 | 144.38 | ok |
| gdal-raster | 74.05 | 0.601 [0.588, 0.611] | 74.1 | 189.5 | 144.35 | ok |
| gdal-feature-rows | 140.87 | 1.144 [1.136, 1.152] | 140.8 | 144.4 | 144.37 | ok |
| gdal-raster-rows | 167.83 | 1.361 [1.350, 1.388] | 167.8 | 194.9 | 144.36 | ok |
| xvec-feature | 9,697.24 | 78.886 [78.250, 79.131] | 9,696.6 | 479.8 | 465.95 | ok |
| xvec-raster | 401.41 | 3.259 [3.240, 3.274] | 401.3 | 498.0 | 465.90 | ok |
| exactextractr | 664.15 | 5.393 [5.301, 5.528] | 664.0 | 767.6 | 699.96 | ok |
| terra-latest-grid | 332.45 | 2.686 [2.661, 2.891] | 332.0 | 807.3 | 742.18 | ok |
| controlledburn-rs | 55.51 | 0.451 [0.447, 0.459] | 55.5 | 325.7 | 325.70 | ok |
| burnscars | 74.23 | 0.603 [0.601, 0.605] | 74.2 | 325.9 | 325.95 | ok |
| exactcover | 16.94 | 0.138 [0.136, 0.138] | 16.9 | 325.9 | 325.86 | ok |
| rasterix-feature | 725.75 | 5.862 [5.831, 5.965] | 725.6 | 784.1 | 469.82 | ok |
| rasterix-raster | 725.55 | 5.885 [5.832, 5.943] | 725.4 | 786.4 | 469.66 | ok |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 48.94 | — | 166.2 | 327.9 | 308.34 | ok |
| skarve-array-frame | 51.93 | 1.058 [1.030, 1.076] | 169.9 | 339.5 | 326.72 | ok |
| skarve-array-xr | 49.73 | 1.024 [0.985, 1.037] | 168.4 | 383.8 | 377.78 | ok |
| terrio | 51.63 | 1.054 [1.009, 1.088] | 174.9 | 227.6 | 184.89 | ok |
| exact-feature | 378.09 | 7.756 [7.430, 7.847] | 378.1 | 148.5 | 144.93 | ok |
| exact-raster | 258.53 | 5.292 [5.205, 5.365] | 258.5 | 169.9 | 145.14 | ok |
| exact-feature-array | 314.63 | 6.450 [6.341, 6.538] | 314.6 | 165.1 | 165.06 | ok |
| exact-raster-array | 254.43 | 5.243 [5.082, 5.307] | 254.4 | 165.0 | 164.98 | ok |
| gdal-feature | 34.06 | 0.697 [0.688, 0.713] | 34.1 | 143.9 | 141.45 | ok |
| gdal-raster | 73.54 | 1.511 [1.458, 1.541] | 73.6 | 211.4 | 141.57 | ok |
| gdal-feature-rows | 143.01 | 2.911 [2.868, 2.984] | 143.0 | 143.7 | 141.74 | ok |
| gdal-raster-rows | 168.51 | 3.449 [3.320, 3.656] | 168.5 | 218.2 | 141.18 | ok |
| xvec-feature | 9,880.33 | 202.566 [198.828, 205.060] | 9,879.5 | 479.5 | 471.69 | ok |
| xvec-raster | 410.25 | 8.359 [8.111, 8.532] | 410.2 | 499.3 | 472.02 | ok |
| exactextractr | 675.63 | 13.861 [13.183, 14.165] | 675.0 | 774.2 | 706.62 | ok |
| terra-latest-grid | 336.62 | 6.964 [6.652, 7.052] | 337.0 | 813.9 | 748.80 | ok |
| controlledburn-rs | 29.95 | 0.616 [0.604, 0.630] | 92.8 | 332.0 | 332.03 | ok |
| burnscars | 29.77 | 0.614 [0.592, 0.624] | 117.8 | 331.5 | 331.53 | ok |
| exactcover | 7.87 | 0.161 [0.154, 0.166] | 30.6 | 332.7 | 332.66 | ok |
| rasterix-feature | 725.48 | 14.892 [14.373, 15.152] | 725.4 | 788.1 | 475.47 | ok |
| rasterix-raster | 729.04 | 14.974 [14.547, 15.198] | 729.0 | 787.9 | 475.50 | ok |

## In-memory five-statistic requests · [decoded-five](../data/recheck/public/decoded/measured/decoded-five)

AMD EPYC 7763 64-Core Processor · Decoded raster and zones in memory · [driver](https://github.com/FlorentCf/skarve/commit/5d2d697cf69a5444c0b5ed6beba418beb9234ebb)

[Workflow 52347632837](https://github.com/FlorentCf/skarve/actions/runs/52347632837) · [Measured build and worker](../data/recheck/public/decoded/receipt.json)

### coast · São Miguel coastal districts, elevation · 1 CPU

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 4.00 | — | 4.0 | 286.3 | 257.86 | ok |
| skarve-array-frame | 4.52 | 1.112 [1.078, 1.138] | 4.5 | 281.2 | 270.70 | ok |
| skarve-array-xr | 5.29 | 1.315 [1.272, 1.377] | 5.3 | 321.9 | 302.02 | ok |
| terrio | 3.49 | 0.864 [0.821, 0.891] | 3.5 | 144.4 | 128.47 | ok |
| exact-feature | 4.19 | 1.033 [0.979, 1.074] | 4.2 | 97.2 | 96.22 | ok |
| exact-raster | 3.90 | 0.938 [0.918, 1.003] | 3.8 | 97.2 | 96.19 | ok |
| exact-feature-array | 3.87 | 0.949 [0.933, 0.989] | 3.8 | 97.1 | 96.23 | ok |
| exact-raster-array | 3.58 | 0.893 [0.858, 0.904] | 3.6 | 97.1 | 96.18 | ok |
| gdal-feature | 3.27 | 0.803 [0.782, 0.831] | 3.3 | 94.7 | 92.55 | ok |
| gdal-raster | 3.30 | 0.813 [0.776, 0.863] | 3.3 | 95.4 | 92.50 | ok |
| gdal-feature-rows | 3.77 | 0.937 [0.870, 0.980] | 3.7 | 93.8 | 92.38 | ok |
| gdal-raster-rows | 3.75 | 0.941 [0.911, 0.960] | 3.7 | 94.8 | 92.55 | ok |
| xvec-feature | 38.77 | 9.702 [9.481, 9.813] | 38.7 | 432.7 | 419.71 | ok |
| xvec-raster | 26.77 | 6.644 [6.294, 6.852] | 26.7 | 432.9 | 419.68 | ok |
| exactextractr | 14.82 | 3.708 [3.546, 3.858] | 15.0 | 619.5 | 497.28 | ok |
| terra-latest-grid | 19.80 | 4.969 [4.918, 5.195] | 20.0 | 609.9 | 504.47 | ok |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 4.20 | — | 4.5 | 273.6 | 258.07 | ok |
| skarve-array-frame | 4.72 | 1.124 [1.061, 1.170] | 5.0 | 282.3 | 269.98 | ok |
| skarve-array-xr | 5.41 | 1.294 [1.229, 1.358] | 5.7 | 317.3 | 302.07 | ok |
| terrio | 2.96 | 0.694 [0.565, 0.734] | 5.4 | 145.8 | 135.03 | ok |
| exact-feature | 4.10 | 0.984 [0.945, 1.163] | 4.1 | 98.0 | 96.95 | ok |
| exact-raster | 3.95 | 0.933 [0.920, 0.986] | 4.0 | 98.1 | 97.07 | ok |
| exact-feature-array | 3.72 | 0.890 [0.867, 0.969] | 3.7 | 97.9 | 97.03 | ok |
| exact-raster-array | 3.69 | 0.886 [0.844, 0.921] | 3.7 | 98.1 | 97.15 | ok |
| gdal-feature | 3.26 | 0.793 [0.755, 0.827] | 3.3 | 95.5 | 93.25 | ok |
| gdal-raster | 3.29 | 0.785 [0.743, 0.861] | 3.3 | 96.3 | 93.33 | ok |
| gdal-feature-rows | 4.19 | 0.985 [0.892, 1.082] | 4.2 | 94.8 | 93.37 | ok |
| gdal-raster-rows | 3.86 | 0.921 [0.863, 0.950] | 3.9 | 95.5 | 93.25 | ok |
| xvec-feature | 38.92 | 9.240 [9.101, 9.629] | 38.9 | 430.5 | 420.68 | ok |
| xvec-raster | 26.61 | 6.280 [6.138, 6.602] | 26.6 | 430.8 | 420.52 | ok |
| exactextractr | 15.44 | 3.685 [3.615, 3.785] | 16.0 | 620.7 | 498.53 | ok |
| terra-latest-grid | 20.03 | 4.811 [4.602, 5.704] | 20.0 | 617.1 | 505.59 | ok |

### landsat · Four Landsat bands, original strips · 1 CPU

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 9.93 | — | 9.9 | 312.3 | 302.24 | ok |
| skarve-array-frame | 10.01 | 1.019 [0.974, 1.049] | 10.0 | 317.6 | 317.61 | ok |
| skarve-array-xr | 12.96 | 1.315 [1.296, 1.335] | 12.9 | 366.6 | 364.80 | ok |
| terrio | 15.55 | 1.599 [1.522, 1.640] | 15.5 | 171.1 | 154.51 | ok |
| exact-feature | 38.36 | 3.887 [3.760, 3.970] | 38.3 | 133.1 | 132.03 | ok |
| exact-raster | 40.07 | 4.071 [3.889, 4.183] | 40.1 | 133.3 | 132.30 | ok |
| exact-feature-array | 35.36 | 3.586 [3.491, 3.651] | 35.3 | 128.4 | 128.44 | ok |
| exact-raster-array | 36.22 | 3.656 [3.543, 3.766] | 36.1 | 128.3 | 128.34 | ok |
| gdal-feature | 25.28 | 2.549 [2.466, 2.639] | 25.2 | 132.1 | 128.38 | ok |
| gdal-raster | 60.12 | 6.055 [5.799, 6.220] | 60.0 | 137.5 | 128.32 | ok |
| gdal-feature-rows | 35.76 | 3.610 [3.507, 3.722] | 35.7 | 129.5 | 128.41 | ok |
| gdal-raster-rows | 74.10 | 7.476 [7.227, 7.570] | 74.1 | 137.5 | 128.48 | ok |
| xvec-feature | 73.25 | 7.258 [7.182, 7.596] | 73.2 | 486.3 | 457.59 | ok |
| xvec-raster | 97.40 | 9.805 [9.530, 10.021] | 97.3 | 497.8 | 457.62 | ok |
| exactextractr | 153.30 | 15.586 [12.992, 19.990] | 153.0 | 902.1 | 899.66 | ok |
| terra-latest-grid | 427.34 | 43.026 [41.185, 47.721] | 427.0 | 951.0 | 951.01 | ok |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 8.15 | — | 20.7 | 304.6 | 303.20 | ok |
| skarve-array-frame | 8.33 | 1.007 [0.982, 1.058] | 21.0 | 318.3 | 318.33 | ok |
| skarve-array-xr | 10.50 | 1.290 [1.259, 1.363] | 26.0 | 368.2 | 365.02 | ok |
| terrio | 15.75 | 1.971 [1.816, 2.095] | 16.1 | 183.5 | 171.73 | ok |
| exact-feature | 37.86 | 4.696 [4.535, 4.822] | 37.9 | 137.9 | 133.69 | ok |
| exact-raster | 39.88 | 4.930 [4.699, 5.048] | 39.9 | 140.7 | 133.65 | ok |
| exact-feature-array | 35.32 | 4.292 [4.091, 4.527] | 35.3 | 138.0 | 136.32 | ok |
| exact-raster-array | 36.17 | 4.428 [4.213, 4.605] | 36.2 | 138.0 | 136.19 | ok |
| gdal-feature | 25.37 | 3.113 [3.010, 3.259] | 25.4 | 145.9 | 130.27 | ok |
| gdal-raster | 60.51 | 7.385 [7.162, 7.911] | 60.5 | 154.5 | 130.24 | ok |
| gdal-feature-rows | 35.12 | 4.370 [4.166, 4.462] | 35.1 | 141.8 | 130.09 | ok |
| gdal-raster-rows | 73.97 | 9.101 [8.393, 9.410] | 74.0 | 151.2 | 130.04 | ok |
| xvec-feature | 71.81 | 8.794 [8.348, 9.023] | 71.8 | 497.1 | 466.06 | ok |
| xvec-raster | 87.55 | 10.863 [10.145, 11.237] | 87.6 | 509.3 | 466.26 | ok |
| exactextractr | 145.72 | 18.165 [14.827, 19.844] | 146.0 | 902.6 | 887.84 | ok |
| terra-latest-grid | 432.14 | 53.288 [49.826, 56.628] | 432.0 | 939.2 | 939.21 | ok |

## R raster and stars on decoded catchments · [decoded-r](../data/recheck/public/decoded/measured/decoded-r)

AMD EPYC 7763 64-Core Processor · Decoded raster and zones in memory · [driver](https://github.com/FlorentCf/skarve/commit/5d2d697cf69a5444c0b5ed6beba418beb9234ebb)

[Workflow 52347632837](https://github.com/FlorentCf/skarve/actions/runs/52347632837) · [Measured build and worker](../data/recheck/public/decoded/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 2.20 | — | 2.6 | 324.7 | 319.29 | ok |
| terrio | 0.49 | 0.221 [0.215, 0.238] | 0.5 | 190.8 | 190.82 | ok |
| exact-feature | 1.01 | 0.458 [0.442, 0.478] | 1.0 | 138.7 | 138.71 | ok |
| exact-raster | 2.52 | 1.140 [1.105, 1.272] | 2.5 | 138.8 | 138.83 | ok |
| gdal-feature | 1.05 | 0.469 [0.455, 0.516] | 1.1 | 139.0 | 138.97 | ok |
| gdal-raster | 35.61 | 16.442 [15.542, 16.806] | 35.6 | 167.2 | 138.80 | ok |
| exactextractr | 12.51 | 5.773 [5.427, 6.666] | 13.0 | 681.5 | 656.70 | ok |
| terra-latest-grid | 4.12 | 1.926 [1.770, 2.033] | 4.0 | 691.1 | 691.09 | ok |
| stars-exact | 776.46 | 342.501 [224.287, 358.797] | 776.0 | 1,046.6 | 689.16 | ok |
| raster-exact | 36.15 | 16.708 [15.764, 17.800] | 36.0 | 743.6 | 689.16 | ok |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 4.29 | — | 4.6 | 328.0 | 319.36 | ok |
| terrio | 6.33 | 1.448 [1.431, 1.515] | 6.6 | 192.0 | 192.02 | ok |
| exact-feature | 9.32 | 2.166 [2.097, 2.221] | 9.3 | 138.7 | 138.71 | ok |
| exact-raster | 10.71 | 2.474 [2.417, 2.606] | 10.7 | 138.7 | 138.70 | ok |
| gdal-feature | 8.46 | 1.917 [1.803, 2.024] | 8.5 | 139.0 | 138.97 | ok |
| gdal-raster | 43.05 | 10.021 [9.614, 10.224] | 43.0 | 171.8 | 138.80 | ok |
| exactextractr | 24.91 | 5.725 [5.011, 7.549] | 25.0 | 664.3 | 656.37 | ok |
| terra-latest-grid | 48.03 | 11.117 [10.934, 11.687] | 48.0 | 691.0 | 690.96 | ok |
| stars-exact | 804.29 | 184.141 [112.093, 191.793] | 804.0 | 1,047.0 | 689.44 | ok |
| raster-exact | 65.20 | 14.809 [13.902, 17.574] | 65.0 | 689.3 | 689.33 | ok |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs skarve-array | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-array | 17.25 | — | 18.2 | 328.9 | 319.45 | ok |
| terrio | 26.36 | 1.487 [1.437, 1.565] | 44.0 | 191.7 | 191.67 | ok |
| exact-feature | 18.68 | 1.076 [1.065, 1.098] | 18.7 | 139.0 | 139.04 | ok |
| exact-raster | 19.32 | 1.124 [1.106, 1.144] | 19.3 | 139.2 | 139.17 | ok |
| gdal-feature | 17.50 | 1.016 [1.010, 1.030] | 17.5 | 139.2 | 139.18 | ok |
| gdal-raster | 41.27 | 2.404 [2.357, 2.474] | 41.3 | 167.6 | 139.22 | ok |
| exactextractr | 34.39 | 2.024 [1.971, 2.371] | 35.0 | 675.3 | 656.69 | ok |
| terra-latest-grid | 26.06 | 1.519 [1.492, 1.575] | 26.0 | 691.7 | 691.74 | ok |
| stars-exact | 4,696.59 | 273.589 [269.025, 275.018] | 4,651.0 | 2,474.2 | 689.71 | ok |
| raster-exact | 383.15 | 22.307 [21.699, 23.155] | 383.0 | 717.5 | 689.84 | ok |

## Build and query a COG, prefix or SKV from TIFF · [repeat-tiles](../data/recheck/public/formats/measured/repeat-tiles)

AMD EPYC 7763 64-Core Processor · Session total including construction · [driver](https://github.com/FlorentCf/skarve/commit/deb3c4d679e2245ba1c4ee65761f34a4c2206892)

[Workflow 52344827850](https://github.com/FlorentCf/skarve/actions/runs/52344827850) · [Measured build and worker](../data/recheck/public/formats/receipt.json)

**Whole-session clock.** The median includes a new build on each prepared path. The verification column is a separate measurement after the last call. All readers start with the original TIFF. Through 1st includes construction when applicable. Visit cycles the same 25 stores two times, one per call. [Every prefix](../data/recheck/export/sessions.csv) is priced separately.

### three · 32 calls · Djibouti population within 3 km · 4 CPUs

WorldPop · Djibouti · 32 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 388.99 | — | 1.437 [1.422, 1.455] | 2.417 [2.333, 2.476] | 402.0 | 40.4 | — | 12.62 | — | ok |
| skarve-skv (P) | 268.88 | 0.696 [0.687, 0.703] | — | 1.691 [1.640, 1.704] | 534.0 | 78.7 | 206.92 | 209.14 | 17.49 | ok |
| exact-feature | 400.68 | 1.034 [1.025, 1.043] | 1.481 [1.478, 1.503] | 2.499 [2.424, 2.548] | 400.8 | 103.1 | — | 13.02 | — | ok |
| exact-raster | 694.24 | 1.783 [1.773, 1.813] | 2.575 [2.551, 2.606] | 4.355 [4.235, 4.405] | 2,065.9 | 147.3 | — | 22.27 | — | ok |
| gdal-feature | 401.04 | 1.036 [1.020, 1.053] | 1.497 [1.474, 1.508] | 2.522 [2.408, 2.564] | 401.2 | 102.2 | — | 13.08 | — | ok |
| gdal-raster | 1,668.51 | 4.310 [4.264, 4.333] | 6.202 [6.142, 6.258] | 10.485 [10.080, 10.598] | 4,951.0 | 187.4 | — | 52.73 | — | ok |
| gdal-feature-rows | 395.04 | 1.029 [1.006, 1.039] | 1.471 [1.460, 1.486] | 2.489 [2.392, 2.518] | 395.1 | 100.8 | — | 12.99 | — | ok |
| terrio | 352.49 | 0.912 [0.893, 0.921] | 1.310 [1.297, 1.316] | 2.215 [2.122, 2.238] | 416.1 | 88.6 | — | 11.43 | — | ok |
| cogzilla | 538.93 | 1.391 [1.373, 1.402] | 1.996 [1.967, 2.024] | 3.336 [3.255, 3.454] | 546.9 | 254.7 | — | 17.30 | — | ok |
| geos-grid | 463.69 | 1.197 [1.186, 1.214] | 1.722 [1.701, 1.736] | 2.920 [2.848, 2.934] | 1,285.4 | 81.5 | — | 12.50 | — | ok |
| prefix-direct | 405.58 | 1.045 [1.029, 1.062] | 1.508 [1.480, 1.533] | 2.554 [2.422, 2.610] | 405.6 | 264.1 | — | 13.63 | — | ok |
| prefix-map (P) | 175.87 | 0.455 [0.452, 0.458] | 0.651 [0.647, 0.657] | 1.101 [1.068, 1.116] | 266.0 | 434.2 | 80.02 | 83.96 | 75.52 | ok |
| skarve-cog (P) | 158.79 | 0.414 [0.404, 0.429] | 0.591 [0.587, 0.610] | — | 348.5 | 180.9 | 98.33 | 100.54 | 83.91 | ok |
| exact-feature-cog (P) | 228.24 | 0.591 [0.585, 0.595] | 0.848 [0.844, 0.854] | 1.436 [1.385, 1.449] | 428.3 | 209.2 | 115.86 | 120.00 | 148.25 | ok |
| exact-raster-cog (P) | 602.15 | 1.553 [1.511, 1.562] | 2.233 [2.194, 2.257] | 3.775 [3.641, 3.832] | 1,863.1 | 205.0 | 116.20 | 131.83 | 147.59 | ok |
| gdal-feature-cog (P) | 236.54 | 0.610 [0.595, 0.621] | 0.880 [0.857, 0.889] | 1.471 [1.435, 1.502] | 438.6 | 208.8 | 122.89 | 126.98 | 148.66 | ok |
| gdal-raster-cog (P) | 1,620.92 | 4.187 [4.143, 4.234] | 6.033 [5.978, 6.057] | 10.169 [9.900, 10.315] | 4,749.8 | 207.8 | 115.99 | 160.25 | 145.32 | ok |
| terrio-cog (P) | 187.96 | 0.483 [0.478, 0.493] | 0.696 [0.694, 0.709] | 1.182 [1.153, 1.192] | 427.5 | 224.6 | 99.44 | 104.54 | 81.99 | ok |
| cogzilla-cog (P) | 226.67 | 0.589 [0.579, 0.590] | 0.846 [0.836, 0.850] | 1.427 [1.387, 1.437] | 409.5 | 369.8 | 97.87 | 102.86 | 83.59 | ok |

### thirty · 128 calls · Djibouti population within 30 km · 4 CPUs

WorldPop · Djibouti · 128 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 6,551.66 | — | 6.117 [6.081, 6.173] | 7.340 [7.301, 7.404] | 6,605.5 | 49.1 | — | 51.04 | — | ok |
| skarve-skv (P) | 1,069.18 | 0.163 [0.162, 0.164] | — | 1.203 [1.185, 1.212] | 1,367.6 | 80.2 | 212.48 | 219.42 | 17.77 | ok |
| exact-feature | 3,631.66 | 0.553 [0.551, 0.557] | 3.399 [3.372, 3.416] | 4.076 [4.029, 4.109] | 7,097.4 | 140.2 | — | 29.02 | — | ok |
| exact-raster | 3,777.53 | 0.578 [0.575, 0.581] | 3.540 [3.515, 3.552] | 4.251 [4.213, 4.262] | 9,320.1 | 153.5 | — | 29.31 | — | ok |
| gdal-feature | 3,485.43 | 0.534 [0.528, 0.536] | 3.257 [3.239, 3.280] | 3.921 [3.855, 3.959] | 6,966.1 | 152.3 | — | 27.62 | — | ok |
| gdal-raster | 8,120.47 | 1.245 [1.221, 1.283] | 7.598 [7.533, 7.837] | 9.116 [8.968, 9.446] | 21,770.5 | 189.1 | — | 64.04 | — | ok |
| gdal-feature-rows | 3,491.05 | 0.532 [0.531, 0.536] | 3.258 [3.244, 3.287] | 3.920 [3.888, 3.951] | 6,968.5 | 136.8 | — | 27.69 | — | ok |
| terrio | 3,839.93 | 0.588 [0.563, 0.610] | 3.590 [3.480, 3.702] | 4.335 [4.143, 4.497] | 5,513.6 | 123.0 | — | 29.36 | — | ok |
| cogzilla | 6,664.68 | 1.018 [1.012, 1.022] | 6.227 [6.200, 6.246] | 7.465 [7.390, 7.545] | 11,053.4 | 348.5 | — | 51.49 | — | ok |
| geos-grid | 4,192.85 | 0.638 [0.631, 0.645] | 3.922 [3.895, 3.929] | 4.708 [4.630, 4.739] | 13,318.8 | 154.3 | — | 29.83 | — | ok |
| prefix-direct | 3,716.03 | 0.570 [0.565, 0.571] | 3.476 [3.458, 3.501] | 4.183 [4.123, 4.202] | 7,108.4 | 301.4 | — | 29.06 | — | ok |
| prefix-map (P) | 478.83 | 0.073 [0.073, 0.074] | 0.446 [0.444, 0.450] | 0.536 [0.531, 0.543] | 566.3 | 434.8 | 80.14 | 84.51 | 75.50 | ok |
| skarve-cog (P) | 890.26 | 0.136 [0.135, 0.137] | 0.831 [0.825, 0.844] | — | 1,114.3 | 184.8 | 99.52 | 106.13 | 84.26 | ok |
| exact-feature-cog (P) | 1,772.48 | 0.270 [0.265, 0.276] | 1.668 [1.626, 1.684] | 2.007 [1.948, 2.020] | 2,534.0 | 209.2 | 115.89 | 129.07 | 147.70 | ok |
| exact-raster-cog (P) | 3,072.86 | 0.470 [0.464, 0.473] | 2.872 [2.846, 2.905] | 3.448 [3.421, 3.472] | 7,499.8 | 208.8 | 106.03 | 129.92 | 113.87 | ok |
| gdal-feature-cog (P) | 1,614.24 | 0.246 [0.243, 0.254] | 1.510 [1.484, 1.546] | 1.797 [1.786, 1.851] | 2,424.3 | 205.5 | 110.59 | 123.41 | 140.98 | ok |
| gdal-raster-cog (P) | 7,076.86 | 1.079 [1.074, 1.088] | 6.610 [6.582, 6.661] | 7.958 [7.878, 8.013] | 18,886.2 | 213.7 | 115.03 | 167.07 | 144.95 | ok |
| terrio-cog (P) | 1,443.14 | 0.221 [0.201, 0.224] | 1.350 [1.225, 1.364] | 1.614 [1.481, 1.646] | 2,389.6 | 237.0 | 99.67 | 112.15 | 83.04 | ok |
| cogzilla-cog (P) | 3,056.79 | 0.467 [0.464, 0.473] | 2.861 [2.845, 2.884] | 3.436 [3.401, 3.478] | 3,705.2 | 389.3 | 100.65 | 124.09 | 82.39 | ok |

### drive · 16 calls · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 192 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 1,209.81 | — | 2.119 [2.103, 2.127] | 2.654 [2.644, 2.682] | 1,216.2 | 51.3 | — | 74.88 | — | ok |
| skarve-skv (P) | 572.45 | 0.472 [0.470, 0.475] | — | 1.262 [1.241, 1.271] | 846.2 | 80.6 | 209.15 | 232.20 | 17.62 | ok |
| exact-feature | 927.95 | 0.768 [0.762, 0.777] | 1.632 [1.614, 1.639] | 2.046 [2.019, 2.071] | 928.3 | 122.1 | — | 57.79 | — | ok |
| exact-raster | 612.28 | 0.506 [0.503, 0.510] | 1.073 [1.068, 1.082] | 1.354 [1.335, 1.363] | 1,317.4 | 148.7 | — | 38.37 | — | ok |
| gdal-feature | 817.66 | 0.676 [0.672, 0.682] | 1.431 [1.419, 1.444] | 1.801 [1.792, 1.813] | 818.8 | 124.5 | — | 51.17 | — | ok |
| gdal-raster | 1,085.27 | 0.900 [0.891, 0.906] | 1.901 [1.889, 1.923] | 2.398 [2.370, 2.408] | 2,676.8 | 183.7 | — | 68.74 | — | ok |
| gdal-feature-rows | 818.77 | 0.677 [0.673, 0.683] | 1.437 [1.416, 1.465] | 1.807 [1.786, 1.840] | 820.0 | 123.2 | — | 51.52 | — | ok |
| terrio | 794.16 | 0.658 [0.645, 0.670] | 1.395 [1.369, 1.420] | 1.753 [1.731, 1.772] | 1,273.2 | 127.1 | — | 49.34 | — | ok |
| cogzilla | 1,557.69 | 1.291 [1.285, 1.293] | 2.728 [2.704, 2.747] | 3.426 [3.414, 3.466] | 1,562.3 | 265.4 | — | 97.57 | — | ok |
| geos-grid | 521.02 | 0.433 [0.427, 0.437] | 0.918 [0.900, 0.928] | 1.145 [1.135, 1.171] | 1,643.6 | 115.0 | — | 29.70 | — | ok |
| prefix-direct | 520.32 | 0.431 [0.426, 0.433] | 0.911 [0.900, 0.919] | 1.147 [1.136, 1.158] | 951.6 | 305.4 | — | 33.43 | — | ok |
| prefix-map (P) | 175.76 | 0.146 [0.144, 0.151] | 0.310 [0.307, 0.320] | 0.389 [0.385, 0.399] | 266.3 | 435.7 | 80.79 | 90.38 | 76.42 | ok |
| skarve-cog (P) | 454.06 | 0.377 [0.373, 0.378] | 0.793 [0.787, 0.806] | — | 651.9 | 188.6 | 100.66 | 123.11 | 85.44 | ok |
| exact-feature-cog (P) | 541.02 | 0.448 [0.447, 0.452] | 0.950 [0.941, 0.953] | 1.197 [1.180, 1.199] | 791.2 | 209.2 | 116.54 | 143.33 | 148.56 | ok |
| exact-raster-cog (P) | 635.15 | 0.525 [0.522, 0.527] | 1.108 [1.098, 1.120] | 1.396 [1.381, 1.411] | 1,367.2 | 206.9 | 113.07 | 146.42 | 143.80 | ok |
| gdal-feature-cog (P) | 521.18 | 0.432 [0.429, 0.435] | 0.912 [0.906, 0.921] | 1.148 [1.142, 1.165] | 780.2 | 207.4 | 114.94 | 140.78 | 148.94 | ok |
| gdal-raster-cog (P) | 1,119.98 | 0.932 [0.919, 0.934] | 1.970 [1.949, 1.980] | 2.474 [2.456, 2.499] | 2,761.9 | 207.5 | 107.30 | 169.74 | 144.44 | ok |
| terrio-cog (P) | 602.35 | 0.498 [0.495, 0.507] | 1.052 [1.047, 1.071] | 1.327 [1.311, 1.349] | 1,206.8 | 244.9 | 99.56 | 133.88 | 82.97 | ok |
| cogzilla-cog (P) | 1,101.81 | 0.911 [0.908, 0.918] | 1.925 [1.917, 1.947] | 2.428 [2.410, 2.446] | 1,365.3 | 376.5 | 99.42 | 162.38 | 84.09 | ok |

### retail · 12 calls · 256 overlapping proxy store catchments · 4 CPUs

WorldPop · Djibouti · 3,072 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 688.64 | — | 0.993 [0.966, 1.007] | 1.222 [1.195, 1.239] | 1,511.5 | 93.1 | — | 57.56 | — | ok |
| skarve-skv (P) | 692.55 | 1.007 [0.993, 1.036] | — | 1.232 [1.221, 1.247] | 1,439.4 | 82.5 | 207.72 | 248.00 | 17.62 | ok |
| exact-feature | 1,590.06 | 2.309 [2.304, 2.358] | 2.302 [2.281, 2.345] | 2.836 [2.820, 2.882] | 1,594.5 | 151.0 | — | 133.78 | — | ok |
| exact-raster | 1,138.83 | 1.657 [1.621, 1.706] | 1.645 [1.631, 1.659] | 2.030 [2.003, 2.047] | 1,669.7 | 165.7 | — | 94.73 | — | ok |
| gdal-feature | 1,323.18 | 1.924 [1.907, 1.979] | 1.915 [1.897, 1.931] | 2.363 [2.340, 2.379] | 1,330.0 | 151.0 | — | 110.18 | — | ok |
| gdal-raster | 1,284.64 | 1.882 [1.837, 1.917] | 1.850 [1.845, 1.875] | 2.300 [2.271, 2.310] | 2,473.4 | 185.4 | — | 106.68 | — | ok |
| gdal-feature-rows | 1,380.97 | 2.005 [1.975, 2.065] | 1.994 [1.973, 2.001] | 2.459 [2.436, 2.485] | 1,387.6 | 147.8 | — | 114.37 | — | ok |
| terrio | 576.49 | 0.862 [0.828, 0.866] | 0.828 [0.822, 0.870] | 1.032 [1.024, 1.068] | 1,498.8 | 151.1 | — | 46.78 | — | ok |
| cogzilla | 3,073.26 | 4.462 [4.427, 4.587] | 4.438 [4.411, 4.460] | 5.492 [5.438, 5.514] | 3,076.9 | 275.9 | — | 255.92 | — | ok |
| geos-grid | 678.57 | 0.987 [0.971, 1.015] | 0.980 [0.973, 0.986] | 1.207 [1.201, 1.222] | 2,269.5 | 175.0 | — | 54.55 | — | ok |
| prefix-direct | 853.62 | 1.248 [1.224, 1.271] | 1.231 [1.223, 1.242] | 1.526 [1.490, 1.540] | 1,441.8 | 433.0 | — | 71.17 | — | ok |
| prefix-map (P) | 248.35 | 0.361 [0.353, 0.371] | 0.359 [0.347, 0.363] | 0.443 [0.424, 0.449] | 341.4 | 439.7 | 80.22 | 103.10 | 76.47 | ok |
| skarve-cog (P) | 559.51 | 0.818 [0.807, 0.837] | 0.812 [0.802, 0.819] | — | 1,203.7 | 224.8 | 99.41 | 138.11 | 84.31 | ok |
| exact-feature-cog (P) | 1,607.96 | 2.344 [2.307, 2.397] | 2.324 [2.303, 2.338] | 2.874 [2.829, 2.885] | 1,880.9 | 217.4 | 116.26 | 240.40 | 148.46 | ok |
| exact-raster-cog (P) | 1,195.17 | 1.737 [1.713, 1.781] | 1.722 [1.715, 1.732] | 2.129 [2.117, 2.140] | 1,793.6 | 207.9 | 109.97 | 200.46 | 133.98 | ok |
| gdal-feature-cog (P) | 1,231.21 | 1.798 [1.766, 1.842] | 1.779 [1.762, 1.795] | 2.201 [2.182, 2.217] | 1,513.3 | 220.0 | 114.70 | 208.16 | 144.46 | ok |
| gdal-raster-cog (P) | 1,333.38 | 1.933 [1.913, 2.002] | 1.920 [1.908, 1.948] | 2.368 [2.347, 2.409] | 2,607.3 | 209.0 | 116.45 | 216.37 | 145.97 | ok |
| terrio-cog (P) | 558.81 | 0.816 [0.796, 0.843] | 0.806 [0.800, 0.816] | 1.000 [0.976, 1.009] | 1,780.7 | 302.6 | 99.63 | 138.40 | 82.70 | ok |
| cogzilla-cog (P) | 2,864.70 | 4.158 [4.102, 4.277] | 4.132 [4.111, 4.172] | 5.105 [5.069, 5.145] | 3,176.0 | 393.6 | 97.27 | 327.58 | 82.62 | ok |

### visit · 50 calls · 25 successive store queries · 4 CPUs

WorldPop · Djibouti · 50 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 744.42 | — | 2.337 [2.321, 2.377] | 3.641 [3.575, 3.696] | 763.9 | 44.8 | — | 12.17 | — | ok |
| skarve-skv (P) | 316.74 | 0.428 [0.421, 0.431] | — | 1.548 [1.529, 1.577] | 592.6 | 80.2 | 208.07 | 210.26 | 17.56 | ok |
| exact-feature | 647.00 | 0.869 [0.861, 0.879] | 2.042 [2.020, 2.054] | 3.164 [3.105, 3.219] | 688.0 | 124.9 | — | 13.08 | — | ok |
| exact-raster | 1,076.24 | 1.447 [1.433, 1.458] | 3.389 [3.382, 3.400] | 5.248 [5.163, 5.334] | 3,200.4 | 147.4 | — | 21.58 | — | ok |
| gdal-feature | 647.03 | 0.871 [0.861, 0.886] | 2.031 [2.015, 2.075] | 3.161 [3.127, 3.196] | 688.5 | 134.0 | — | 13.25 | — | ok |
| gdal-raster | 2,613.36 | 3.501 [3.458, 3.534] | 8.202 [8.170, 8.281] | 12.735 [12.647, 12.847] | 7,737.5 | 187.0 | — | 52.85 | — | ok |
| gdal-feature-rows | 647.68 | 0.873 [0.859, 0.880] | 2.044 [2.028, 2.073] | 3.169 [3.139, 3.226] | 689.7 | 132.8 | — | 13.13 | — | ok |
| terrio | 556.19 | 0.751 [0.738, 0.756] | 1.755 [1.740, 1.776] | 2.725 [2.688, 2.757] | 693.7 | 116.5 | — | 12.08 | — | ok |
| cogzilla | 754.04 | 1.007 [0.987, 1.027] | 2.363 [2.342, 2.387] | 3.661 [3.601, 3.737] | 821.1 | 326.8 | — | 14.91 | — | ok |
| geos-grid | 758.67 | 1.021 [1.009, 1.030] | 2.403 [2.372, 2.413] | 3.709 [3.657, 3.750] | 2,104.1 | 117.0 | — | 12.55 | — | ok |
| prefix-direct | 668.60 | 0.889 [0.877, 0.914] | 2.107 [2.041, 2.136] | 3.278 [3.147, 3.292] | 708.0 | 287.9 | — | 13.58 | — | ok |
| prefix-map (P) | 233.62 | 0.313 [0.310, 0.323] | 0.738 [0.727, 0.753] | 1.152 [1.110, 1.156] | 323.4 | 434.0 | 81.65 | 85.67 | 75.61 | ok |
| skarve-cog (P) | 204.82 | 0.275 [0.271, 0.280] | 0.646 [0.634, 0.654] | — | 402.3 | 181.3 | 98.92 | 101.18 | 83.88 | ok |
| exact-feature-cog (P) | 303.34 | 0.409 [0.402, 0.412] | 0.953 [0.947, 0.968] | 1.475 [1.434, 1.505] | 505.8 | 205.4 | 117.37 | 121.56 | 146.93 | ok |
| exact-raster-cog (P) | 868.39 | 1.163 [1.154, 1.175] | 2.729 [2.695, 2.756] | 4.232 [4.181, 4.269] | 2,713.5 | 206.1 | 112.47 | 128.67 | 143.76 | ok |
| gdal-feature-cog (P) | 304.77 | 0.411 [0.406, 0.412] | 0.963 [0.958, 0.965] | 1.490 [1.469, 1.502] | 509.9 | 208.2 | 117.03 | 121.14 | 148.95 | ok |
| gdal-raster-cog (P) | 2,138.84 | 2.882 [2.842, 2.898] | 6.725 [6.694, 6.797] | 10.437 [10.347, 10.509] | 6,562.1 | 217.4 | 105.47 | 149.32 | 120.59 | ok |
| terrio-cog (P) | 240.01 | 0.322 [0.317, 0.325] | 0.755 [0.745, 0.763] | 1.166 [1.154, 1.184] | 523.3 | 227.5 | 98.93 | 104.58 | 83.55 | ok |
| cogzilla-cog (P) | 316.65 | 0.425 [0.417, 0.428] | 0.997 [0.976, 1.009] | 1.542 [1.511, 1.561] | 510.8 | 375.8 | 98.65 | 103.52 | 84.35 | ok |

## Build and query a prefix or SKV from existing COG · [repeat-owned](../data/recheck/public/formats/measured/repeat-owned)

AMD EPYC 7763 64-Core Processor · Session total including construction · [driver](https://github.com/FlorentCf/skarve/commit/deb3c4d679e2245ba1c4ee65761f34a4c2206892)

[Workflow 52344827850](https://github.com/FlorentCf/skarve/actions/runs/52344827850) · [Measured build and worker](../data/recheck/public/formats/receipt.json)

**Whole-session clock.** The median includes a new build on each prepared path. The verification column is a separate measurement after the last call. All readers start with the existing COG. Through 1st includes construction when applicable. Visit cycles the same 25 stores two times, one per call. [Every prefix](../data/recheck/export/sessions.csv) is priced separately.

### three · 32 calls · Djibouti population within 3 km · 4 CPUs

WorldPop · Djibouti COG · 32 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 60.99 | — | 0.268 [0.264, 0.274] | 73.2 | 32.6 | — | 2.28 | — | ok |
| skarve-skv (P) | 226.74 | 3.725 [3.645, 3.795] | — | 506.2 | 55.9 | 164.96 | 167.18 | 20.33 | ok |
| exact-feature | 110.41 | 1.809 [1.767, 1.824] | 0.486 [0.485, 0.493] | 110.5 | 97.1 | — | 4.05 | — | ok |
| exact-raster | 485.56 | 7.953 [7.733, 8.057] | 2.139 [2.109, 2.159] | 1,549.8 | 115.2 | — | 15.88 | — | ok |
| gdal-feature | 112.69 | 1.848 [1.795, 1.870] | 0.497 [0.494, 0.506] | 112.8 | 95.9 | — | 4.18 | — | ok |
| gdal-raster | 1,299.16 | 21.332 [20.562, 21.582] | 5.733 [5.648, 5.782] | 3,987.2 | 155.2 | — | 41.11 | — | ok |
| gdal-feature-rows | 110.90 | 1.829 [1.757, 1.857] | 0.489 [0.484, 0.499] | 111.0 | 94.9 | — | 4.08 | — | ok |
| terrio | 87.37 | 1.434 [1.408, 1.449] | 0.386 [0.380, 0.393] | 149.7 | 77.8 | — | 2.99 | — | ok |
| cogzilla | 130.25 | 2.137 [2.104, 2.193] | 0.575 [0.566, 0.595] | 137.3 | 245.7 | — | 4.99 | — | ok |
| geos-grid | 125.59 | 2.065 [2.034, 2.110] | 0.558 [0.549, 0.570] | 496.7 | 75.2 | — | 3.60 | — | ok |
| prefix-direct | 130.63 | 2.147 [2.125, 2.181] | 0.576 [0.570, 0.592] | 130.7 | 258.1 | — | 5.15 | — | ok |
| prefix-map (P) | 167.22 | 2.729 [2.671, 2.807] | 0.738 [0.734, 0.742] | 244.0 | 402.4 | 71.03 | 74.95 | 67.15 | ok |

### thirty · 128 calls · Djibouti population within 30 km · 4 CPUs

WorldPop · Djibouti COG · 128 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 994.95 | — | 0.977 [0.973, 0.985] | 1,043.6 | 34.9 | — | 8.14 | — | ok |
| skarve-skv (P) | 1,017.92 | 1.024 [1.015, 1.027] | — | 1,331.2 | 57.3 | 163.32 | 170.22 | 20.06 | ok |
| exact-feature | 1,639.10 | 1.651 [1.634, 1.666] | 1.610 [1.590, 1.636] | 2,203.2 | 114.9 | — | 13.46 | — | ok |
| exact-raster | 2,932.65 | 2.953 [2.937, 2.972] | 2.887 [2.868, 2.903] | 7,161.8 | 121.3 | — | 23.12 | — | ok |
| gdal-feature | 1,489.93 | 1.491 [1.485, 1.527] | 1.466 [1.454, 1.484] | 2,106.5 | 117.2 | — | 12.43 | — | ok |
| gdal-raster | 6,850.86 | 6.833 [6.645, 6.981] | 6.698 [6.502, 6.813] | 18,578.5 | 157.0 | — | 53.78 | — | ok |
| gdal-feature-rows | 1,471.40 | 1.480 [1.459, 1.541] | 1.446 [1.434, 1.502] | 2,082.3 | 116.1 | — | 12.22 | — | ok |
| terrio | 1,324.64 | 1.329 [1.320, 1.338] | 1.300 [1.285, 1.313] | 2,072.6 | 94.0 | — | 10.67 | — | ok |
| cogzilla | 3,970.86 | 3.989 [3.969, 4.018] | 3.907 [3.876, 3.929] | 4,449.0 | 282.7 | — | 31.19 | — | ok |
| geos-grid | 2,281.90 | 2.294 [2.268, 2.316] | 2.243 [2.228, 2.263] | 8,785.1 | 120.4 | — | 14.97 | — | ok |
| prefix-direct | 1,856.84 | 1.865 [1.852, 1.880] | 1.827 [1.800, 1.849] | 2,730.8 | 279.3 | — | 15.09 | — | ok |
| prefix-map (P) | 470.93 | 0.472 [0.468, 0.478] | 0.461 [0.459, 0.470] | 545.3 | 402.5 | 71.68 | 75.91 | 66.94 | ok |

### drive · 16 calls · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti COG · 192 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 387.67 | — | 0.713 [0.702, 0.726] | 404.9 | 38.4 | — | 24.61 | — | ok |
| skarve-skv (P) | 542.14 | 1.403 [1.377, 1.426] | — | 822.8 | 55.8 | 165.21 | 188.84 | 20.26 | ok |
| exact-feature | 418.67 | 1.081 [1.071, 1.093] | 0.778 [0.757, 0.783] | 473.8 | 107.9 | — | 26.67 | — | ok |
| exact-raster | 515.25 | 1.333 [1.317, 1.337] | 0.949 [0.934, 0.961] | 1,045.7 | 116.8 | — | 32.41 | — | ok |
| gdal-feature | 418.41 | 1.079 [1.068, 1.093] | 0.771 [0.763, 0.781] | 477.2 | 107.3 | — | 26.64 | — | ok |
| gdal-raster | 912.03 | 2.346 [2.324, 2.373] | 1.687 [1.645, 1.691] | 2,250.8 | 151.9 | — | 57.17 | — | ok |
| gdal-feature-rows | 417.22 | 1.072 [1.068, 1.091] | 0.768 [0.762, 0.777] | 475.1 | 105.8 | — | 26.55 | — | ok |
| terrio | 503.05 | 1.302 [1.272, 1.314] | 0.926 [0.918, 0.936] | 927.5 | 100.2 | — | 32.02 | — | ok |
| cogzilla | 999.94 | 2.588 [2.551, 2.625] | 1.847 [1.820, 1.860] | 1,085.8 | 253.6 | — | 63.09 | — | ok |
| geos-grid | 294.72 | 0.759 [0.752, 0.770] | 0.544 [0.535, 0.550] | 1,092.0 | 99.3 | — | 15.61 | — | ok |
| prefix-direct | 312.02 | 0.802 [0.787, 0.814] | 0.575 [0.559, 0.581] | 488.0 | 285.9 | — | 19.50 | — | ok |
| prefix-map (P) | 166.67 | 0.429 [0.423, 0.442] | 0.307 [0.302, 0.312] | 244.7 | 403.9 | 71.28 | 80.62 | 67.00 | ok |

### retail · 12 calls · 256 overlapping proxy store catchments · 4 CPUs

WorldPop · Djibouti COG · 3,072 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 513.91 | — | 0.779 [0.758, 0.787] | 998.0 | 53.3 | — | 42.92 | — | ok |
| skarve-skv (P) | 657.29 | 1.284 [1.270, 1.319] | — | 1,421.4 | 60.4 | 166.31 | 208.05 | 20.35 | ok |
| exact-feature | 1,510.19 | 2.943 [2.924, 2.954] | 2.294 [2.239, 2.310] | 1,584.8 | 121.4 | — | 125.67 | — | ok |
| exact-raster | 1,074.47 | 2.089 [2.078, 2.113] | 1.630 [1.597, 1.641] | 1,476.8 | 132.9 | — | 89.47 | — | ok |
| gdal-feature | 1,127.22 | 2.193 [2.180, 2.216] | 1.705 [1.679, 1.726] | 1,213.0 | 120.6 | — | 94.14 | — | ok |
| gdal-raster | 1,143.23 | 2.224 [2.209, 2.235] | 1.729 [1.691, 1.747] | 2,137.8 | 157.2 | — | 94.78 | — | ok |
| gdal-feature-rows | 1,205.85 | 2.350 [2.332, 2.368] | 1.835 [1.794, 1.847] | 1,290.0 | 119.4 | — | 101.21 | — | ok |
| terrio | 460.02 | 0.895 [0.887, 0.915] | 0.701 [0.683, 0.705] | 1,528.3 | 154.8 | — | 38.39 | — | ok |
| cogzilla | 2,767.56 | 5.393 [5.349, 5.428] | 4.206 [4.117, 4.245] | 2,906.9 | 274.0 | — | 230.55 | — | ok |
| geos-grid | 607.56 | 1.184 [1.175, 1.191] | 0.921 [0.902, 0.931] | 2,118.2 | 155.5 | — | 49.34 | — | ok |
| prefix-direct | 832.45 | 1.627 [1.596, 1.638] | 1.262 [1.235, 1.283] | 1,427.4 | 398.4 | — | 69.83 | — | ok |
| prefix-map (P) | 237.99 | 0.463 [0.455, 0.466] | 0.361 [0.354, 0.364] | 314.9 | 407.7 | 70.88 | 93.41 | 65.28 | ok |

### visit · 50 calls · 25 successive store queries · 4 CPUs

WorldPop · Djibouti COG · 50 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Build ms | Through 1st ms | Verify ms | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 111.56 | — | 0.407 [0.400, 0.409] | 130.9 | 32.7 | — | 2.31 | — | ok |
| skarve-skv (P) | 275.03 | 2.455 [2.447, 2.500] | — | 561.1 | 56.5 | 164.89 | 167.07 | 20.21 | ok |
| exact-feature | 184.01 | 1.653 [1.638, 1.658] | 0.669 [0.654, 0.677] | 191.6 | 98.6 | — | 4.11 | — | ok |
| exact-raster | 762.50 | 6.853 [6.767, 6.929] | 2.775 [2.736, 2.822] | 2,430.4 | 115.5 | — | 15.64 | — | ok |
| gdal-feature | 190.38 | 1.705 [1.664, 1.738] | 0.695 [0.669, 0.707] | 199.2 | 98.5 | — | 4.27 | — | ok |
| gdal-raster | 2,034.13 | 18.260 [18.133, 18.426] | 7.404 [7.304, 7.505] | 6,257.0 | 155.1 | — | 41.37 | — | ok |
| gdal-feature-rows | 184.93 | 1.665 [1.639, 1.681] | 0.674 [0.664, 0.679] | 193.2 | 98.4 | — | 4.10 | — | ok |
| terrio | 144.65 | 1.298 [1.284, 1.312] | 0.526 [0.513, 0.535] | 250.9 | 79.6 | — | 3.02 | — | ok |
| cogzilla | 214.90 | 1.925 [1.915, 1.986] | 0.787 [0.767, 0.800] | 234.4 | 248.4 | — | 4.93 | — | ok |
| geos-grid | 214.77 | 1.932 [1.911, 1.968] | 0.782 [0.770, 0.793] | 843.9 | 80.8 | — | 3.63 | — | ok |
| prefix-direct | 214.30 | 1.930 [1.902, 1.943] | 0.782 [0.764, 0.790] | 223.2 | 260.6 | — | 5.26 | — | ok |
| prefix-map (P) | 223.42 | 2.000 [1.978, 2.023] | 0.810 [0.796, 0.820] | 299.9 | 402.5 | 70.54 | 74.61 | 65.50 | ok |

## Exactextract with other Python readers · [pip-readers-3071aa4](../data/recheck/public/defaults/measured/pip-readers-3071aa4)

Intel(R) Xeon(R) 6975P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/f1647ed09eda5b6e658667531d55a560cd6e6049)

[Workflow 52344800068](https://github.com/FlorentCf/skarve/actions/runs/52344800068) · [Measured build and worker](../data/recheck/public/defaults/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 10.01 | — | 4.934 [4.686, 5.040] | 10.2 | 29.9 | 14.92 | ok |
| skarve-skv (P) | 2.03 | 0.203 [0.198, 0.213] | — | 2.3 | 24.4 | 15.00 | ok |
| exact-feature | 12.91 | 1.289 [1.274, 1.313] | 6.317 [6.087, 6.595] | 12.9 | 97.8 | 84.32 | ok |
| exact-raster | 20.33 | 2.051 [2.017, 2.080] | 10.096 [9.492, 10.406] | 62.3 | 141.9 | 84.09 | ok |
| rio-fiona-feature | 13.76 | 1.390 [1.349, 1.410] | 6.879 [6.221, 7.027] | 13.8 | 135.8 | 105.74 | ok |
| rio-fiona-raster | 48.82 | 4.912 [4.765, 5.081] | 24.066 [21.631, 25.613] | 133.0 | 200.5 | 105.71 | ok |
| rio-pyogrio-feature | 17.06 | 1.710 [1.687, 1.739] | 8.500 [8.086, 8.651] | 17.1 | 278.2 | 235.97 | ok |
| rio-pyogrio-raster | 52.15 | 5.232 [5.030, 5.432] | 25.551 [24.576, 26.517] | 134.0 | 346.9 | 235.75 | ok |
| rio-arrow-feature | 19.60 | 1.961 [1.888, 1.985] | 9.627 [8.569, 9.958] | 19.6 | 282.0 | 235.98 | ok |
| rio-arrow-raster | 51.78 | 5.168 [4.975, 5.318] | 25.222 [23.935, 26.060] | 136.5 | 357.8 | 235.82 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 21 | none | -63.17 |
| skarve-skv | 166.64 | 8.50 | exact-feature | 16 | none | -24.40 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 37.73 | — | 6.775 [6.610, 7.104] | 37.6 | 40.6 | 14.88 | ok |
| skarve-skv (P) | 5.48 | 0.148 [0.141, 0.151] | — | 5.7 | 24.5 | 15.01 | ok |
| exact-feature | 26.75 | 0.716 [0.691, 0.735] | 4.843 [4.686, 5.045] | 52.3 | 128.8 | 84.50 | ok |
| exact-raster | 27.34 | 0.723 [0.707, 0.736] | 4.970 [4.768, 5.041] | 69.3 | 151.8 | 84.52 | ok |
| rio-fiona-feature | 28.41 | 0.761 [0.739, 0.789] | 5.226 [5.112, 5.298] | 53.1 | 168.6 | 105.74 | ok |
| rio-fiona-raster | 55.23 | 1.466 [1.425, 1.493] | 10.072 [9.614, 10.349] | 139.5 | 207.3 | 105.77 | ok |
| rio-pyogrio-feature | 32.44 | 0.863 [0.844, 0.873] | 5.935 [5.756, 5.975] | 57.1 | 306.6 | 235.85 | ok |
| rio-pyogrio-raster | 59.27 | 1.575 [1.555, 1.626] | 10.856 [10.566, 11.155] | 144.0 | 352.3 | 235.85 | ok |
| rio-arrow-feature | 33.99 | 0.905 [0.877, 0.919] | 6.143 [6.001, 6.349] | 58.6 | 308.7 | 235.79 | ok |
| rio-arrow-raster | 60.68 | 1.642 [1.574, 1.648] | 11.142 [10.898, 11.248] | 145.8 | 354.7 | 235.75 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 6 | 6 | 251.60 |
| skarve-skv | 166.64 | 8.50 | exact-feature | 8 | 8 | 111.75 |

### retail · 256 stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.91 | — | 1.526 [1.407, 1.729] | 97.0 | 70.0 | 14.90 | ok |
| skarve-skv (P) | 30.08 | 0.655 [0.578, 0.711] | — | 58.1 | 34.0 | 15.00 | ok |
| exact-feature | 107.07 | 2.355 [2.104, 2.591] | 3.595 [3.537, 3.638] | 107.2 | 131.8 | 84.41 | ok |
| exact-raster | 74.27 | 1.638 [1.458, 1.772] | 2.481 [2.443, 2.521] | 116.3 | 144.7 | 84.46 | ok |
| rio-fiona-feature | 200.57 | 4.349 [3.917, 4.715] | 6.663 [6.610, 6.775] | 197.2 | 170.2 | 105.84 | ok |
| rio-fiona-raster | 149.35 | 3.266 [2.941, 3.570] | 4.989 [4.927, 5.037] | 229.8 | 203.2 | 105.59 | ok |
| rio-pyogrio-feature | 214.51 | 4.664 [4.229, 5.069] | 7.136 [7.088, 7.216] | 211.3 | 314.0 | 235.73 | ok |
| rio-pyogrio-raster | 158.73 | 3.452 [3.153, 3.706] | 5.276 [5.216, 5.339] | 243.8 | 350.4 | 235.79 | ok |
| rio-arrow-feature | 206.88 | 4.532 [4.090, 4.969] | 6.877 [6.805, 6.989] | 203.0 | 325.0 | 235.87 | ok |
| rio-arrow-raster | 156.94 | 3.441 [3.077, 3.762] | 5.224 [5.178, 5.321] | 237.4 | 370.3 | 236.07 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 11 | 11 | 36.72 |
| skarve-skv | 166.64 | 8.50 | exact-raster | 4 | 4 | 411.15 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 63.12 | — | 1.827 [1.808, 1.933] | 148.6 | 86.2 | 14.89 | ok |
| skarve-skv (P) | 34.13 | 0.547 [0.517, 0.553] | — | 115.5 | 35.0 | 14.92 | ok |
| exact-feature | 283.58 | 4.500 [4.393, 4.639] | 8.322 [8.174, 8.476] | 277.9 | 142.7 | 84.38 | ok |
| exact-raster | 204.25 | 3.249 [3.160, 3.328] | 6.025 [5.839, 6.063] | 246.2 | 163.4 | 84.47 | ok |
| rio-fiona-feature | 491.32 | 7.788 [7.578, 8.097] | 14.430 [14.068, 14.796] | 482.1 | 183.7 | 105.75 | ok |
| rio-fiona-raster | 261.52 | 4.167 [4.024, 4.279] | 7.752 [7.466, 7.793] | 341.4 | 205.8 | 105.85 | ok |
| rio-pyogrio-feature | 502.30 | 8.000 [7.699, 8.257] | 14.797 [14.285, 14.958] | 491.2 | 323.0 | 235.76 | ok |
| rio-pyogrio-raster | 259.50 | 4.153 [4.000, 4.241] | 7.659 [7.435, 7.730] | 339.0 | 351.9 | 235.84 | ok |
| rio-arrow-feature | 497.26 | 7.907 [7.536, 8.181] | 14.565 [14.153, 14.820] | 488.4 | 343.6 | 235.86 | ok |
| rio-arrow-raster | 259.32 | 4.108 [4.006, 4.253] | 7.655 [7.432, 7.746] | 339.3 | 362.4 | 235.93 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 6 | 7 | 209.72 |
| skarve-skv | 166.64 | 8.50 | exact-raster | 1 | 1 | 2,044.44 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.73 | — | 3.357 [3.292, 3.398] | 54.8 | 42.5 | 15.01 | ok |
| skarve-skv (P) | 16.27 | 0.298 [0.294, 0.304] | — | 17.3 | 27.6 | 14.89 | ok |
| exact-feature | 53.07 | 0.972 [0.966, 0.986] | 3.266 [3.236, 3.300] | 53.1 | 116.9 | 84.26 | ok |
| exact-raster | 33.58 | 0.620 [0.608, 0.636] | 2.064 [2.043, 2.139] | 75.4 | 144.0 | 84.50 | ok |
| rio-fiona-feature | 69.23 | 1.272 [1.258, 1.280] | 4.259 [4.218, 4.333] | 69.1 | 155.5 | 105.66 | ok |
| rio-fiona-raster | 73.47 | 1.353 [1.325, 1.377] | 4.530 [4.430, 4.630] | 153.4 | 202.5 | 105.75 | ok |
| rio-pyogrio-feature | 74.20 | 1.362 [1.347, 1.377] | 4.571 [4.533, 4.619] | 74.3 | 293.2 | 235.94 | ok |
| rio-pyogrio-raster | 80.58 | 1.474 [1.461, 1.500] | 4.964 [4.931, 4.991] | 165.4 | 346.2 | 235.96 | ok |
| rio-arrow-feature | 72.31 | 1.326 [1.290, 1.356] | 4.424 [4.369, 4.518] | 72.4 | 308.9 | 235.82 | ok |
| rio-arrow-raster | 79.77 | 1.461 [1.442, 1.480] | 4.914 [4.844, 4.951] | 163.9 | 355.0 | 235.83 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 166.64 | 8.50 | skarve | 5 | 5 | 331.86 |
| skarve-skv | 166.64 | 8.50 | exact-raster | 10 | 10 | 65.92 |

### admin · 416 Rwanda reporting areas, population · 4 CPUs

WorldPop · Rwanda · 416 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.64 | — | 0.968 [0.856, 1.006] | 43.5 | 40.6 | 14.90 | ok |
| skarve-skv (P) | 24.71 | 1.033 [0.994, 1.168] | — | 47.3 | 41.9 | 15.00 | ok |
| exact-feature | 46.64 | 2.158 [1.888, 2.200] | 1.891 [1.828, 2.137] | 46.7 | 95.4 | 84.35 | ok |
| exact-raster | 40.22 | 1.859 [1.623, 1.911] | 1.630 [1.578, 1.805] | 40.2 | 98.2 | 84.38 | ok |
| rio-fiona-feature | 306.99 | 14.189 [12.420, 14.517] | 12.426 [12.079, 13.804] | 307.0 | 133.1 | 105.70 | ok |
| rio-fiona-raster | 238.48 | 10.997 [9.640, 11.281] | 9.656 [9.381, 10.743] | 238.5 | 136.8 | 105.86 | ok |
| rio-pyogrio-feature | 331.36 | 15.338 [13.458, 15.669] | 13.412 [13.120, 14.991] | 331.4 | 280.4 | 235.69 | ok |
| rio-pyogrio-raster | 259.97 | 12.061 [10.529, 12.294] | 10.523 [10.196, 11.712] | 259.9 | 283.7 | 236.06 | ok |
| rio-arrow-feature | 318.44 | 14.673 [12.945, 15.061] | 12.929 [12.535, 14.341] | 318.5 | 288.3 | 236.00 | ok |
| rio-arrow-raster | 255.34 | 11.796 [10.338, 12.060] | 10.346 [10.079, 11.496] | 255.3 | 291.9 | 235.91 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5.49 | 0.12 | skarve | no finite | none | -21.13 |
| skarve-skv | 5.49 | 0.12 | exact-raster | 1 | 1 | 206.97 |

### coast · São Miguel coastal districts, elevation · 4 CPUs

EU DEM · São Miguel · 6 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.44 | — | 0.979 [0.919, 1.019] | 4.1 | 24.6 | 15.00 | ok |
| skarve-skv (P) | 3.61 | 1.022 [0.981, 1.088] | — | 4.0 | 25.2 | 15.00 | ok |
| exact-feature | 6.29 | 1.820 [1.756, 1.902] | 1.744 [1.691, 1.816] | 7.8 | 92.9 | 84.54 | ok |
| exact-raster | 6.10 | 1.744 [1.704, 1.843] | 1.669 [1.602, 1.806] | 8.6 | 92.5 | 84.38 | ok |
| rio-fiona-feature | 13.06 | 3.768 [3.694, 3.950] | 3.582 [3.496, 3.802] | 14.7 | 130.8 | 105.75 | ok |
| rio-fiona-raster | 12.69 | 3.633 [3.475, 3.957] | 3.544 [3.415, 3.697] | 17.1 | 130.7 | 105.71 | ok |
| rio-pyogrio-feature | 16.82 | 4.860 [4.666, 5.197] | 4.684 [4.483, 4.955] | 18.5 | 273.4 | 235.78 | ok |
| rio-pyogrio-raster | 16.13 | 4.604 [4.496, 4.847] | 4.439 [4.240, 4.859] | 20.3 | 273.6 | 235.91 | ok |
| rio-arrow-feature | 16.76 | 4.875 [4.669, 4.940] | 4.663 [4.470, 4.873] | 18.2 | 277.0 | 236.05 | ok |
| rio-arrow-raster | 15.75 | 4.592 [4.390, 4.673] | 4.493 [4.286, 4.579] | 20.2 | 276.7 | 235.77 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4.18 | 0.06 | skarve | no finite | none | -5.63 |
| skarve-skv | 4.18 | 0.06 | exact-raster | 2 | 2 | 28.29 |

### landsat · Four Landsat bands, original strips · 4 CPUs

Landsat · original · 1 zone · 4 bands · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.87 | — | 1.295 [1.257, 1.337] | 44.8 | 36.3 | 14.91 | ok |
| skarve-skv (P) | 11.45 | 0.772 [0.748, 0.795] | — | 39.6 | 26.6 | 15.01 | ok |
| exact-feature | 65.97 | 4.398 [4.301, 4.500] | 5.750 [5.657, 5.835] | 150.6 | 118.1 | 84.48 | ok |
| exact-raster | 78.29 | 5.181 [5.009, 5.320] | 6.725 [6.564, 6.888] | 193.7 | 124.2 | 84.38 | ok |
| rio-fiona-feature | 74.71 | 5.054 [4.799, 5.145] | 6.487 [6.417, 6.590] | 164.4 | 157.4 | 105.56 | ok |
| rio-fiona-raster | 89.76 | 6.020 [5.772, 6.085] | 7.809 [7.643, 7.932] | 215.7 | 171.6 | 105.84 | ok |
| rio-pyogrio-feature | 75.38 | 5.080 [4.876, 5.149] | 6.560 [6.445, 6.654] | 164.4 | 301.4 | 235.75 | ok |
| rio-pyogrio-raster | 88.80 | 5.944 [5.885, 6.044] | 7.749 [7.599, 7.943] | 211.7 | 314.6 | 236.04 | ok |
| rio-arrow-feature | 78.79 | 5.268 [5.191, 5.376] | 6.856 [6.751, 7.041] | 170.2 | 309.7 | 236.01 | ok |
| rio-arrow-raster | 94.87 | 6.400 [6.079, 6.494] | 8.292 [8.144, 8.404] | 220.3 | 322.2 | 235.68 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 171.62 | 10.65 | skarve | 51 | none | -126.83 |
| skarve-skv | 171.62 | 10.65 | exact-feature | 4 | 4 | 531.60 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.49 | — | 1.073 [1.066, 1.083] | 118.0 | 60.5 | 15.01 | ok |
| skarve-skv (P) | 34.03 | 0.932 [0.923, 0.938] | — | 118.9 | 37.2 | 14.90 | ok |
| exact-feature | 240.19 | 6.552 [6.499, 6.601] | 7.018 [6.956, 7.092] | 241.5 | 149.5 | 84.31 | ok |
| exact-raster | 158.83 | 4.340 [4.301, 4.366] | 4.648 [4.584, 4.700] | 183.5 | 147.6 | 84.51 | ok |
| rio-fiona-feature | 607.85 | 16.694 [16.317, 16.893] | 17.861 [17.497, 18.107] | 587.8 | 172.0 | 105.68 | ok |
| rio-fiona-raster | 230.03 | 6.338 [6.169, 6.393] | 6.736 [6.652, 6.826] | 280.5 | 190.9 | 105.75 | ok |
| rio-pyogrio-feature | 618.69 | 16.882 [16.781, 17.099] | 18.146 [17.990, 18.282] | 596.4 | 321.9 | 236.05 | ok |
| rio-pyogrio-raster | 222.64 | 6.087 [5.992, 6.133] | 6.509 [6.433, 6.582] | 271.2 | 335.9 | 235.73 | ok |
| rio-arrow-feature | 607.50 | 16.634 [16.470, 16.890] | 17.830 [17.545, 18.207] | 585.5 | 329.2 | 235.82 | ok |
| rio-arrow-raster | 220.36 | 6.035 [5.982, 6.080] | 6.472 [6.434, 6.578] | 269.5 | 349.9 | 236.00 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 57.08 | 2.21 | skarve | 24 | none | -27.67 |
| skarve-skv | 57.08 | 2.21 | exact-raster | 1 | 1 | 1,565.77 |

## Time through each of 25 individual responses · [response-3071aa4](../data/recheck/public/geometry/measured/response-3071aa4)

AMD EPYC 9V45 96-Core Processor · Persistent session · [driver](https://github.com/FlorentCf/skarve/commit/75b81f750c7525e85a237fd651aa1384eafeb8a8)

[Workflow 52344948776](https://github.com/FlorentCf/skarve/actions/runs/52344948776) · [Measured build and worker](../data/recheck/public/geometry/receipt.json)

The 25 sequential requests use prepared individual vector objects. First and Later start after opening. Through 1st includes opening, any in-memory setup and the first result. The full median includes closing. SKV and mapped prefixes already exist. [Every delivery](../data/recheck/export/responses.csv) · [Disk build costs](../data/recheck/export/costs.csv)

### visit · 25 different stores · 1 CPU

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | Open ms | Through 1st ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 62.45 | — | 3.195 [3.147, 3.255] | 62.4 | 51.2 | 6.79 | 0.39 | 0.48 | 7.27 | 11.04 | 21.92 | ok |
| skarve-skv (P) | 19.56 | 0.313 [0.307, 0.318] | — | 19.5 | 30.6 | 0.85 | 0.65 | 0.49 | 1.33 | 1.22 | 21.95 | ok |
| skarve-memory | 258.20 | 4.125 [4.092, 4.193] | 13.274 [12.883, 13.492] | 258.1 | 141.5 | 8.91 | 8.58 | 40.43 | 49.35 | 8.86 | 76.24 | ok |
| terrio | 26.62 | 0.426 [0.423, 0.430] | 1.366 [1.334, 1.391] | 26.4 | 94.7 | 1.05 | 0.17 | 21.07 | 22.10 | 0.38 | 52.67 | ok |
| terrio-lazy | 32.08 | 0.510 [0.465, 0.569] | 1.656 [1.472, 1.853] | 31.9 | 98.1 | 6.48 | 0.21 | 0.17 | 6.65 | 6.86 | 52.01 | ok |
| exact-feature | 47.56 | 0.768 [0.714, 0.819] | 2.486 [2.293, 2.654] | 47.5 | 124.1 | 8.35 | 0.46 | 0.18 | 8.54 | 10.02 | 87.88 | ok |
| exact-raster | 60.36 | 0.962 [0.944, 1.019] | 3.040 [2.989, 3.192] | 60.3 | 140.2 | 28.38 | 1.25 | 0.18 | 28.58 | 1.76 | 87.82 | ok |
| gdal-feature-rows | 50.10 | 0.803 [0.793, 0.813] | 2.532 [2.510, 2.630] | 50.0 | 120.2 | 10.18 | 0.39 | 0.18 | 10.36 | 10.22 | 88.30 | ok |
| gdal-raster-rows | 511.66 | 8.227 [8.061, 8.358] | 25.959 [25.693, 26.883] | 511.6 | 171.9 | 65.24 | 18.60 | 0.18 | 65.42 | 19.04 | 88.09 | ok |
| cogzilla | 42.82 | 0.689 [0.676, 0.700] | 2.200 [2.170, 2.226] | 42.8 | 268.3 | 8.09 | 0.54 | 0.39 | 8.46 | 8.17 | 217.11 | ok |
| prefix-ram | 78.58 | 1.263 [1.251, 1.278] | 4.069 [3.907, 4.133] | 78.6 | 386.4 | 0.65 | 0.15 | 73.61 | 74.27 | 0.29 | 233.05 | ok |
| prefix-map (P) | 5.29 | 0.084 [0.081, 0.086] | 0.270 [0.260, 0.277] | 5.2 | 256.7 | 0.61 | 0.16 | 0.40 | 1.02 | 0.30 | 233.18 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | 8 | 7 | 259.29 |
| skarve-skv | 300.64 | 8.50 | terrio | 43 | none | -207.92 |
| prefix-map | 80.73 | 32.44 | skarve | 2 | 2 | 665.52 |
| prefix-map | 80.73 | 32.44 | terrio | 4 | 4 | 198.31 |

### visit · 25 different stores · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | Open ms | Through 1st ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 64.79 | — | 3.406 [3.340, 3.443] | 64.9 | 72.3 | 6.69 | 0.39 | 0.45 | 7.14 | 11.72 | 21.98 | ok |
| skarve-skv (P) | 19.17 | 0.294 [0.290, 0.299] | — | 19.2 | 30.6 | 0.83 | 0.65 | 0.48 | 1.30 | 1.20 | 21.93 | ok |
| skarve-memory | 93.02 | 1.450 [1.402, 1.486] | 4.853 [4.746, 5.060] | 310.3 | 150.1 | 3.49 | 3.09 | 13.77 | 17.43 | 3.49 | 76.07 | ok |
| terrio | 16.30 | 0.255 [0.231, 0.267] | 0.843 [0.795, 0.914] | 41.2 | 133.7 | 0.99 | 0.17 | 11.14 | 12.03 | 0.28 | 51.86 | ok |
| terrio-lazy | 34.11 | 0.531 [0.512, 0.538] | 1.774 [1.770, 1.839] | 34.5 | 90.1 | 6.99 | 0.20 | 0.17 | 7.16 | 7.79 | 51.92 | ok |
| exact-feature | 40.93 | 0.628 [0.622, 0.670] | 2.129 [2.091, 2.292] | 41.0 | 135.2 | 8.05 | 0.45 | 0.18 | 8.22 | 8.08 | 87.79 | ok |
| exact-raster | 315.51 | 4.863 [4.788, 5.105] | 16.460 [16.380, 17.052] | 995.7 | 143.7 | 13.09 | 12.34 | 0.18 | 13.26 | 13.78 | 87.83 | ok |
| gdal-feature-rows | 47.89 | 0.740 [0.718, 0.751] | 2.508 [2.485, 2.532] | 48.0 | 125.4 | 9.99 | 0.39 | 0.18 | 10.17 | 9.99 | 88.04 | ok |
| gdal-raster-rows | 941.58 | 14.574 [14.293, 14.844] | 49.468 [48.609, 49.857] | 2,756.3 | 179.7 | 37.74 | 37.38 | 0.18 | 37.94 | 39.61 | 87.99 | ok |
| cogzilla | 42.32 | 0.656 [0.644, 0.667] | 2.207 [2.205, 2.246] | 42.6 | 266.6 | 7.90 | 0.54 | 0.45 | 8.36 | 8.01 | 217.26 | ok |
| prefix-ram | 57.79 | 0.904 [0.884, 0.912] | 3.042 [3.004, 3.067] | 120.3 | 394.2 | 0.62 | 0.15 | 52.99 | 53.60 | 0.28 | 233.07 | ok |
| prefix-map (P) | 5.18 | 0.080 [0.079, 0.082] | 0.270 [0.268, 0.278] | 5.2 | 256.5 | 0.60 | 0.16 | 0.41 | 1.02 | 0.31 | 232.88 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | 4 | 4 | 428.79 |
| skarve-skv | 164.85 | 8.50 | terrio | no finite | none | -197.64 |
| prefix-map | 80.16 | 32.44 | skarve | 2 | 2 | 694.50 |
| prefix-map | 80.16 | 32.44 | terrio | 8 | 8 | 68.06 |

### return · 25 visits to one store · 1 CPU

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | Open ms | Through 1st ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.35 | — | 0.969 [0.946, 0.991] | 14.3 | 36.2 | 7.08 | 0.27 | 0.45 | 7.52 | 0.44 | 22.07 | ok |
| skarve-skv (P) | 14.81 | 1.032 [1.009, 1.057] | — | 14.8 | 30.5 | 0.84 | 0.54 | 0.48 | 1.30 | 0.73 | 21.94 | ok |
| skarve-memory | 245.14 | 17.072 [16.895, 17.626] | 16.493 [16.163, 17.281] | 245.0 | 141.3 | 8.76 | 8.17 | 39.52 | 48.32 | 8.53 | 76.11 | ok |
| terrio | 25.81 | 1.810 [1.792, 1.842] | 1.751 [1.712, 1.781] | 25.7 | 94.5 | 1.06 | 0.16 | 20.65 | 21.69 | 0.35 | 51.80 | ok |
| terrio-lazy | 10.70 | 0.740 [0.729, 0.771] | 0.710 [0.704, 0.749] | 10.6 | 80.4 | 5.92 | 0.17 | 0.17 | 6.10 | 0.40 | 51.95 | ok |
| exact-feature | 18.08 | 1.278 [1.247, 1.307] | 1.217 [1.213, 1.274] | 18.1 | 99.1 | 8.04 | 0.38 | 0.18 | 8.22 | 0.81 | 87.82 | ok |
| exact-raster | 58.79 | 4.066 [3.982, 4.158] | 3.999 [3.782, 4.130] | 58.7 | 146.3 | 28.12 | 1.19 | 0.18 | 28.28 | 1.73 | 87.78 | ok |
| gdal-feature-rows | 15.93 | 1.121 [1.108, 1.139] | 1.078 [1.060, 1.138] | 15.9 | 99.1 | 7.86 | 0.30 | 0.18 | 8.04 | 0.65 | 88.20 | ok |
| gdal-raster-rows | 498.24 | 34.432 [34.035, 35.576] | 33.424 [32.805, 33.839] | 498.2 | 171.9 | 63.73 | 18.15 | 0.18 | 63.91 | 18.46 | 88.10 | ok |
| cogzilla | 19.79 | 1.371 [1.363, 1.408] | 1.326 [1.298, 1.391] | 19.8 | 255.3 | 8.18 | 0.43 | 0.39 | 8.56 | 0.66 | 217.29 | ok |
| prefix-ram | 77.72 | 5.450 [5.311, 5.497] | 5.248 [5.122, 5.313] | 77.7 | 386.2 | 0.62 | 0.15 | 72.95 | 73.57 | 0.30 | 233.03 | ok |
| prefix-map (P) | 5.14 | 0.360 [0.354, 0.364] | 0.348 [0.340, 0.366] | 5.1 | 238.6 | 0.64 | 0.15 | 0.43 | 1.04 | 0.30 | 232.93 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 300.64 | 8.50 | skarve | no finite | none | -307.00 |
| skarve-skv | 300.64 | 8.50 | terrio-lazy | no finite | none | -353.23 |
| prefix-map | 80.73 | 32.44 | skarve | 9 | 9 | 37.77 |
| prefix-map | 80.73 | 32.44 | terrio-lazy | 15 | none | -8.47 |

### return · 25 visits to one store · 4 CPUs

WorldPop · Djibouti · 25 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | First ms | Later ms | Open ms | Through 1st ms | p95 in session | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.09 | — | 0.967 [0.942, 0.979] | 14.1 | 36.2 | 6.91 | 0.27 | 0.43 | 7.35 | 0.40 | 22.07 | ok |
| skarve-skv (P) | 14.57 | 1.034 [1.022, 1.061] | — | 14.6 | 30.6 | 0.81 | 0.53 | 0.46 | 1.28 | 0.67 | 22.07 | ok |
| skarve-memory | 86.44 | 5.969 [5.878, 6.409] | 5.940 [5.677, 6.033] | 289.1 | 150.0 | 3.36 | 2.80 | 13.41 | 17.00 | 3.25 | 76.09 | ok |
| terrio | 17.05 | 1.202 [1.129, 1.277] | 1.170 [1.095, 1.263] | 39.0 | 131.9 | 1.20 | 0.16 | 11.63 | 12.83 | 0.26 | 51.94 | ok |
| terrio-lazy | 9.27 | 0.665 [0.633, 0.730] | 0.646 [0.615, 0.694] | 9.5 | 80.6 | 4.85 | 0.17 | 0.16 | 5.01 | 0.31 | 51.95 | ok |
| exact-feature | 17.77 | 1.244 [1.224, 1.274] | 1.205 [1.172, 1.245] | 17.8 | 99.3 | 7.83 | 0.37 | 0.17 | 7.99 | 0.73 | 87.89 | ok |
| exact-raster | 305.42 | 22.268 [20.923, 23.177] | 21.174 [20.452, 23.089] | 973.8 | 143.5 | 12.68 | 12.13 | 0.17 | 12.84 | 13.49 | 87.81 | ok |
| gdal-feature-rows | 15.68 | 1.109 [1.079, 1.135] | 1.068 [1.034, 1.098] | 15.7 | 99.0 | 7.72 | 0.29 | 0.17 | 7.90 | 0.62 | 88.10 | ok |
| gdal-raster-rows | 930.32 | 66.211 [63.553, 67.280] | 63.200 [62.122, 64.369] | 2,666.6 | 180.2 | 37.36 | 36.51 | 0.18 | 37.56 | 39.00 | 88.07 | ok |
| cogzilla | 19.87 | 1.404 [1.374, 1.420] | 1.354 [1.333, 1.384] | 20.2 | 253.4 | 8.39 | 0.42 | 0.45 | 8.84 | 0.61 | 217.23 | ok |
| prefix-ram | 56.47 | 4.039 [3.908, 4.141] | 3.892 [3.749, 3.996] | 114.7 | 394.3 | 0.60 | 0.14 | 51.87 | 52.51 | 0.27 | 232.96 | ok |
| prefix-map (P) | 4.90 | 0.344 [0.337, 0.351] | 0.337 [0.323, 0.345] | 4.9 | 238.6 | 0.60 | 0.15 | 0.39 | 1.00 | 0.28 | 233.07 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 164.85 | 8.50 | skarve | no finite | none | -170.98 |
| skarve-skv | 164.85 | 8.50 | terrio-lazy | no finite | none | -229.42 |
| prefix-map | 80.16 | 32.44 | skarve | 9 | 9 | 39.98 |
| prefix-map | 80.16 | 32.44 | terrio-lazy | 19 | none | -18.47 |

## CPU scaling with 1 to 256 stores · [nested-3071aa4](../data/recheck/public/tiles/measured/nested-3071aa4)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/536ef3025087788bc4cb08a4aedeed428cb3d255)

[Workflow 52344923222](https://github.com/FlorentCf/skarve/actions/runs/52344923222) · [Measured build and worker](../data/recheck/public/tiles/receipt.json)

### stores_1 · First 1 proxy store · 1 CPU

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.50 | — | 6.510 [6.285, 6.800] | 6.776 [6.468, 6.921] | 14.4 | 57.8 | 14.87 | ok |
| exact-feature | 19.52 | 1.319 [1.250, 1.366] | 8.584 [8.139, 8.860] | 8.752 [8.549, 9.277] | 19.5 | 120.2 | 84.43 | ok |
| exact-raster | 58.14 | 4.010 [3.940, 4.037] | 26.234 [25.137, 27.411] | 27.200 [25.361, 28.440] | 58.0 | 139.0 | 84.32 | ok |
| gdal-feature | 19.63 | 1.356 [1.327, 1.378] | 8.982 [8.531, 9.213] | 9.244 [8.729, 9.455] | 19.5 | 119.9 | 80.42 | ok |
| gdal-raster | 96.86 | 6.639 [6.571, 6.830] | 44.245 [42.115, 46.197] | 44.665 [42.653, 47.053] | 96.7 | 174.6 | 80.16 | ok |
| terrio | 13.70 | 0.947 [0.917, 0.962] | 6.217 [5.791, 6.614] | 6.327 [5.950, 6.723] | 13.7 | 131.6 | 29.35 | ok |
| cogzilla | 18.01 | 1.232 [1.219, 1.251] | 8.070 [7.754, 8.374] | 8.233 [7.846, 8.517] | 17.9 | 274.6 | 205.50 | ok |
| skarve-skv (P) | 2.23 | 0.154 [0.147, 0.159] | — | 1.046 [0.958, 1.099] | 2.2 | 33.0 | 14.99 | ok |
| skarve-cog (P) | 2.14 | 0.148 [0.144, 0.155] | 0.956 [0.910, 1.044] | — | 2.1 | 46.2 | 14.90 | ok |
| exact-feature-cog (P) | 4.51 | 0.310 [0.299, 0.321] | 2.018 [1.981, 2.160] | 2.029 [1.963, 2.300] | 4.4 | 105.5 | 84.30 | ok |
| exact-raster-cog (P) | 36.38 | 2.515 [2.475, 2.538] | 16.335 [15.812, 16.831] | 16.922 [15.905, 17.633] | 36.3 | 129.9 | 84.36 | ok |
| gdal-feature-cog (P) | 4.61 | 0.314 [0.308, 0.324] | 2.034 [1.995, 2.168] | 2.122 [2.020, 2.196] | 4.5 | 105.2 | 80.52 | ok |
| gdal-raster-cog (P) | 72.65 | 4.978 [4.053, 5.104] | 32.163 [25.713, 33.312] | 32.197 [26.816, 35.562] | 72.6 | 180.3 | 80.22 | ok |
| terrio-cog (P) | 2.40 | 0.163 [0.159, 0.171] | 1.061 [1.045, 1.100] | 1.149 [1.017, 1.171] | 2.3 | 117.1 | 29.33 | ok |
| cogzilla-cog (P) | 5.29 | 0.365 [0.355, 0.367] | 2.366 [2.269, 2.476] | 2.477 [2.308, 2.529] | 5.2 | 261.3 | 205.35 | ok |

### stores_1 · First 1 proxy store · 2 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.97 | — | 5.990 [5.353, 6.222] | 5.958 [5.607, 6.245] | 14.2 | 80.0 | 15.00 | ok |
| exact-feature | 17.42 | 1.273 [1.204, 1.403] | 7.385 [7.212, 7.824] | 7.613 [7.290, 7.943] | 17.4 | 132.7 | 84.28 | ok |
| exact-raster | 45.91 | 3.287 [3.044, 3.550] | 19.166 [18.677, 19.618] | 19.668 [19.317, 20.185] | 80.7 | 145.0 | 84.22 | ok |
| gdal-feature | 19.73 | 1.415 [1.308, 1.523] | 8.236 [8.083, 8.435] | 8.464 [8.211, 8.660] | 19.7 | 137.3 | 80.29 | ok |
| gdal-raster | 101.33 | 7.243 [6.836, 7.865] | 42.530 [41.975, 43.266] | 43.752 [43.331, 44.750] | 178.9 | 169.2 | 80.45 | ok |
| terrio | 14.66 | 1.050 [0.976, 1.129] | 6.088 [5.760, 6.230] | 6.175 [5.897, 6.496] | 15.3 | 139.7 | 29.34 | ok |
| cogzilla | 16.34 | 1.211 [1.079, 1.302] | 6.957 [6.672, 7.153] | 7.158 [6.847, 7.517] | 16.3 | 280.5 | 205.61 | ok |
| skarve-skv (P) | 2.38 | 0.167 [0.161, 0.187] | — | 1.026 [0.994, 1.054] | 2.6 | 30.5 | 14.89 | ok |
| skarve-cog (P) | 2.34 | 0.168 [0.160, 0.178] | 0.974 [0.949, 1.006] | — | 2.6 | 41.1 | 14.93 | ok |
| exact-feature-cog (P) | 4.50 | 0.322 [0.300, 0.352] | 1.885 [1.828, 1.933] | 1.929 [1.888, 1.971] | 4.5 | 107.3 | 84.32 | ok |
| exact-raster-cog (P) | 27.97 | 1.995 [1.876, 2.165] | 11.797 [11.466, 11.900] | 11.981 [11.730, 12.383] | 51.3 | 127.5 | 84.52 | ok |
| gdal-feature-cog (P) | 4.60 | 0.325 [0.306, 0.365] | 1.940 [1.890, 1.983] | 1.958 [1.912, 2.050] | 4.6 | 107.7 | 80.36 | ok |
| gdal-raster-cog (P) | 67.34 | 5.024 [4.500, 5.253] | 28.404 [27.511, 29.263] | 29.425 [28.405, 30.067] | 122.4 | 151.2 | 80.22 | ok |
| terrio-cog (P) | 2.96 | 0.209 [0.200, 0.237] | 1.252 [1.167, 1.300] | 1.247 [1.215, 1.364] | 3.7 | 119.3 | 29.35 | ok |
| cogzilla-cog (P) | 5.35 | 0.396 [0.358, 0.411] | 2.242 [2.198, 2.293] | 2.314 [2.283, 2.337] | 5.5 | 266.4 | 205.63 | ok |

### stores_1 · First 1 proxy store · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.70 | — | 5.885 [5.444, 6.179] | 6.183 [5.452, 6.359] | 15.0 | 147.3 | 14.89 | ok |
| exact-feature | 17.31 | 1.227 [1.173, 1.306] | 7.390 [6.974, 7.542] | 7.476 [7.202, 7.740] | 17.3 | 134.6 | 84.21 | ok |
| exact-raster | 27.50 | 2.037 [1.809, 2.125] | 11.257 [10.892, 11.955] | 11.564 [11.224, 12.815] | 82.6 | 160.6 | 84.45 | ok |
| gdal-feature | 19.72 | 1.417 [1.307, 1.488] | 8.082 [7.841, 8.462] | 8.365 [8.067, 8.700] | 19.7 | 140.0 | 80.50 | ok |
| gdal-raster | 60.41 | 4.376 [4.003, 4.549] | 25.104 [24.240, 26.124] | 25.354 [24.804, 27.055] | 184.0 | 180.6 | 80.45 | ok |
| terrio | 14.43 | 0.985 [0.888, 1.123] | 5.761 [5.389, 6.114] | 5.919 [5.628, 6.123] | 15.8 | 141.2 | 29.46 | ok |
| cogzilla | 18.10 | 1.243 [1.210, 1.369] | 7.420 [7.203, 7.567] | 7.648 [7.368, 7.820] | 18.4 | 276.0 | 205.27 | ok |
| skarve-skv (P) | 2.45 | 0.170 [0.162, 0.184] | — | 1.026 [0.998, 1.072] | 2.7 | 38.0 | 15.00 | ok |
| skarve-cog (P) | 2.38 | 0.162 [0.157, 0.183] | 0.974 [0.933, 1.002] | — | 2.7 | 48.9 | 14.90 | ok |
| exact-feature-cog (P) | 4.50 | 0.310 [0.297, 0.339] | 1.845 [1.818, 1.873] | 1.889 [1.832, 1.948] | 4.5 | 114.0 | 84.49 | ok |
| exact-raster-cog (P) | 16.52 | 1.157 [1.100, 1.249] | 6.723 [6.593, 6.982] | 6.940 [6.711, 7.167] | 51.4 | 128.7 | 84.31 | ok |
| gdal-feature-cog (P) | 4.63 | 0.322 [0.308, 0.351] | 1.890 [1.865, 1.948] | 1.952 [1.890, 1.999] | 4.6 | 112.4 | 80.16 | ok |
| gdal-raster-cog (P) | 41.15 | 3.086 [2.718, 3.152] | 16.872 [16.693, 17.706] | 17.481 [16.931, 17.973] | 126.8 | 152.4 | 80.32 | ok |
| terrio-cog (P) | 3.18 | 0.224 [0.208, 0.244] | 1.312 [1.219, 1.356] | 1.383 [1.238, 1.425] | 4.5 | 132.3 | 29.38 | ok |
| cogzilla-cog (P) | 5.41 | 0.373 [0.363, 0.411] | 2.207 [2.197, 2.296] | 2.291 [2.205, 2.361] | 5.8 | 268.2 | 205.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 20 | none | -91.80 |
| skarve-skv | 244.45 | 8.50 | terrio | 21 | none | -93.42 |
| skarve-cog | 136.07 | 8.46 | skarve | 12 | 12 | 17.37 |
| skarve-cog | 136.07 | 8.46 | terrio | 12 | 12 | 15.75 |
| exact-feature-cog | 136.07 | 8.46 | skarve | 14 | none | -9.81 |
| exact-feature-cog | 136.07 | 8.46 | terrio | 14 | none | -11.43 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 11 | 11 | 36.45 |
| exact-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -166.96 |
| exact-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -168.58 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | 12 | 19.42 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | 14 | none | -11.98 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | 14 | none | -13.60 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 10 | 9 | 61.86 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -494.36 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -495.98 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 7 | 118.76 |
| terrio-cog | 136.07 | 8.46 | skarve | 12 | 13 | 6.68 |
| terrio-cog | 136.07 | 8.46 | terrio | 13 | 13 | 5.06 |
| cogzilla-cog | 136.07 | 8.46 | skarve | 15 | none | -22.19 |
| cogzilla-cog | 136.07 | 8.46 | terrio | 16 | none | -23.81 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 11 | 11 | 28.00 |

### stores_2 · First 2 proxy stores · 1 CPU

WorldPop · Djibouti · 2 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 27.75 | — | 8.874 [8.741, 9.349] | 9.032 [8.533, 9.326] | 27.7 | 57.8 | 14.87 | ok |
| exact-feature | 30.28 | 1.097 [1.088, 1.119] | 9.792 [9.623, 10.022] | 9.887 [9.458, 10.251] | 30.3 | 120.2 | 84.43 | ok |
| exact-raster | 58.56 | 2.116 [2.086, 2.300] | 19.100 [18.536, 19.844] | 19.349 [18.873, 19.700] | 58.4 | 139.0 | 84.32 | ok |
| gdal-feature | 30.21 | 1.090 [1.081, 1.111] | 9.843 [9.453, 10.064] | 9.931 [9.427, 10.088] | 30.2 | 119.9 | 80.42 | ok |
| gdal-raster | 96.54 | 3.491 [3.464, 3.558] | 31.466 [30.692, 32.514] | 31.880 [31.108, 32.349] | 96.5 | 174.6 | 80.16 | ok |
| terrio | 22.87 | 0.828 [0.801, 0.852] | 7.507 [7.115, 7.758] | 7.495 [7.242, 7.765] | 22.8 | 131.6 | 29.35 | ok |
| cogzilla | 26.67 | 0.958 [0.953, 0.968] | 8.650 [8.483, 8.910] | 8.727 [8.608, 8.938] | 26.6 | 274.6 | 205.50 | ok |
| skarve-skv (P) | 3.08 | 0.113 [0.107, 0.114] | — | 1.009 [0.957, 1.038] | 3.0 | 33.0 | 14.99 | ok |
| skarve-cog (P) | 3.04 | 0.111 [0.107, 0.117] | 0.991 [0.963, 1.045] | — | 3.0 | 46.2 | 14.90 | ok |
| exact-feature-cog (P) | 5.58 | 0.200 [0.198, 0.204] | 1.802 [1.765, 1.856] | 1.829 [1.772, 1.874] | 5.5 | 105.5 | 84.30 | ok |
| exact-raster-cog (P) | 36.74 | 1.320 [1.311, 1.327] | 11.961 [11.621, 12.239] | 12.038 [11.818, 12.338] | 36.7 | 129.9 | 84.36 | ok |
| gdal-feature-cog (P) | 5.60 | 0.199 [0.194, 0.222] | 1.817 [1.738, 1.855] | 1.804 [1.738, 1.894] | 5.5 | 105.2 | 80.52 | ok |
| gdal-raster-cog (P) | 72.34 | 2.606 [2.130, 2.732] | 23.212 [19.032, 24.293] | 23.662 [18.436, 24.645] | 72.2 | 180.3 | 80.22 | ok |
| terrio-cog (P) | 3.59 | 0.132 [0.126, 0.134] | 1.157 [1.107, 1.253] | 1.173 [1.109, 1.212] | 3.5 | 117.1 | 29.33 | ok |
| cogzilla-cog (P) | 7.00 | 0.252 [0.248, 0.275] | 2.261 [2.234, 2.338] | 2.318 [2.208, 2.359] | 6.9 | 261.3 | 205.35 | ok |

### stores_2 · First 2 proxy stores · 2 CPUs

WorldPop · Djibouti · 2 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.90 | — | 8.283 [8.083, 8.533] | 8.533 [8.201, 8.617] | 27.2 | 80.0 | 15.00 | ok |
| exact-feature | 28.38 | 1.052 [1.020, 1.067] | 8.738 [8.617, 8.894] | 8.963 [8.635, 9.340] | 28.4 | 132.7 | 84.28 | ok |
| exact-raster | 46.27 | 1.722 [1.695, 1.739] | 14.139 [14.014, 14.365] | 14.579 [14.460, 14.817] | 81.0 | 145.0 | 84.22 | ok |
| gdal-feature | 30.55 | 1.130 [1.063, 1.142] | 9.353 [9.158, 9.438] | 9.645 [9.240, 9.767] | 30.6 | 137.3 | 80.29 | ok |
| gdal-raster | 101.56 | 3.790 [3.732, 3.858] | 31.230 [31.012, 31.321] | 32.102 [31.611, 32.405] | 179.1 | 169.2 | 80.45 | ok |
| terrio | 23.62 | 0.870 [0.833, 0.892] | 7.241 [7.030, 7.336] | 7.469 [7.146, 7.598] | 24.4 | 139.7 | 29.34 | ok |
| cogzilla | 23.64 | 0.895 [0.865, 0.904] | 7.343 [7.194, 7.504] | 7.570 [7.391, 7.773] | 23.8 | 280.5 | 205.61 | ok |
| skarve-skv (P) | 3.26 | 0.121 [0.117, 0.124] | — | 1.034 [1.025, 1.037] | 3.5 | 30.5 | 14.89 | ok |
| skarve-cog (P) | 3.16 | 0.117 [0.116, 0.122] | 0.967 [0.964, 0.976] | — | 3.4 | 41.1 | 14.93 | ok |
| exact-feature-cog (P) | 5.58 | 0.207 [0.202, 0.213] | 1.702 [1.682, 1.743] | 1.756 [1.738, 1.787] | 5.6 | 107.3 | 84.32 | ok |
| exact-raster-cog (P) | 28.50 | 1.060 [1.045, 1.078] | 8.742 [8.655, 8.807] | 9.030 [8.872, 9.110] | 51.9 | 127.5 | 84.52 | ok |
| gdal-feature-cog (P) | 5.59 | 0.207 [0.203, 0.213] | 1.725 [1.677, 1.742] | 1.776 [1.739, 1.839] | 5.6 | 107.7 | 80.36 | ok |
| gdal-raster-cog (P) | 67.22 | 2.507 [2.462, 2.573] | 20.676 [20.487, 20.872] | 21.243 [21.046, 21.599] | 122.7 | 151.2 | 80.22 | ok |
| terrio-cog (P) | 4.12 | 0.153 [0.144, 0.155] | 1.270 [1.224, 1.294] | 1.310 [1.255, 1.339] | 4.9 | 119.3 | 29.35 | ok |
| cogzilla-cog (P) | 6.97 | 0.260 [0.253, 0.265] | 2.129 [2.115, 2.153] | 2.204 [2.174, 2.217] | 7.1 | 266.4 | 205.63 | ok |

### stores_2 · First 2 proxy stores · 4 CPUs

WorldPop · Djibouti · 2 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 27.21 | — | 8.246 [8.018, 8.561] | 8.391 [8.265, 8.906] | 27.5 | 147.3 | 14.89 | ok |
| exact-feature | 28.76 | 1.049 [1.006, 1.067] | 8.741 [8.553, 8.978] | 8.909 [8.585, 9.191] | 28.8 | 133.9 | 84.21 | ok |
| exact-raster | 27.61 | 1.015 [0.975, 1.115] | 8.431 [8.043, 9.085] | 8.673 [8.122, 9.224] | 83.1 | 160.6 | 84.45 | ok |
| gdal-feature | 30.52 | 1.110 [1.081, 1.137] | 9.223 [9.091, 9.470] | 9.399 [9.287, 9.614] | 30.5 | 140.0 | 80.50 | ok |
| gdal-raster | 60.36 | 2.226 [2.170, 2.392] | 18.358 [17.915, 19.108] | 18.730 [18.353, 19.417] | 183.9 | 180.6 | 80.45 | ok |
| terrio | 23.45 | 0.862 [0.829, 0.882] | 6.960 [6.838, 7.350] | 7.214 [7.022, 7.383] | 25.0 | 141.2 | 29.46 | ok |
| cogzilla | 26.85 | 0.984 [0.968, 0.997] | 8.137 [8.024, 8.285] | 8.264 [8.123, 8.457] | 27.2 | 276.0 | 205.27 | ok |
| skarve-skv (P) | 3.30 | 0.121 [0.117, 0.125] | — | 1.030 [1.005, 1.040] | 3.6 | 38.0 | 15.00 | ok |
| skarve-cog (P) | 3.25 | 0.119 [0.112, 0.121] | 0.971 [0.961, 0.995] | — | 3.5 | 48.9 | 14.90 | ok |
| exact-feature-cog (P) | 5.64 | 0.209 [0.203, 0.212] | 1.704 [1.665, 1.755] | 1.752 [1.706, 1.776] | 5.6 | 114.0 | 84.49 | ok |
| exact-raster-cog (P) | 16.89 | 0.622 [0.608, 0.641] | 5.144 [5.031, 5.349] | 5.233 [5.125, 5.517] | 51.9 | 128.7 | 84.31 | ok |
| gdal-feature-cog (P) | 5.68 | 0.211 [0.202, 0.215] | 1.727 [1.713, 1.740] | 1.755 [1.705, 1.796] | 5.7 | 111.9 | 80.16 | ok |
| gdal-raster-cog (P) | 41.70 | 1.544 [1.506, 1.571] | 12.656 [12.389, 13.206] | 13.004 [12.651, 13.504] | 127.1 | 152.4 | 80.32 | ok |
| terrio-cog (P) | 4.29 | 0.157 [0.151, 0.162] | 1.292 [1.248, 1.357] | 1.328 [1.255, 1.402] | 6.0 | 132.3 | 29.38 | ok |
| cogzilla-cog (P) | 7.09 | 0.260 [0.256, 0.263] | 2.142 [2.100, 2.187] | 2.172 [2.153, 2.231] | 7.4 | 268.2 | 205.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 11 | 11 | 69.19 |
| skarve-skv | 244.45 | 8.50 | terrio | 13 | 13 | 14.95 |
| skarve-cog | 136.07 | 8.46 | skarve | 6 | 6 | 178.54 |
| skarve-cog | 136.07 | 8.46 | terrio | 7 | 7 | 124.30 |
| exact-feature-cog | 136.07 | 8.46 | skarve | 7 | 7 | 147.20 |
| exact-feature-cog | 136.07 | 8.46 | terrio | 8 | 8 | 92.96 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 6 | 6 | 162.59 |
| exact-raster-cog | 136.07 | 8.46 | skarve | 14 | none | -2.59 |
| exact-raster-cog | 136.07 | 8.46 | terrio | 21 | none | -56.83 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | 13 | 7.63 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | 7 | 7 | 146.69 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | 8 | 8 | 92.45 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 6 | 6 | 183.83 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -329.89 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -384.12 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 8 | 114.48 |
| terrio-cog | 136.07 | 8.46 | skarve | 6 | 6 | 164.89 |
| terrio-cog | 136.07 | 8.46 | terrio | 8 | 8 | 110.66 |
| cogzilla-cog | 136.07 | 8.46 | skarve | 7 | 7 | 128.50 |
| cogzilla-cog | 136.07 | 8.46 | terrio | 9 | 9 | 74.27 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 7 | 7 | 120.43 |

### stores_4 · First 4 proxy stores · 1 CPU

WorldPop · Djibouti · 4 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.44 | — | 8.215 [7.890, 8.503] | 8.372 [7.982, 8.583] | 28.4 | 57.8 | 14.87 | ok |
| exact-feature | 31.35 | 1.082 [1.050, 1.113] | 9.125 [8.746, 9.346] | 8.953 [8.650, 9.316] | 31.2 | 120.2 | 84.43 | ok |
| exact-raster | 59.25 | 2.081 [2.063, 2.127] | 17.402 [16.386, 17.722] | 17.301 [16.613, 17.837] | 59.2 | 139.0 | 84.32 | ok |
| gdal-feature | 31.04 | 1.092 [1.073, 1.103] | 8.977 [8.565, 9.271] | 9.022 [8.608, 9.337] | 31.0 | 119.9 | 80.42 | ok |
| gdal-raster | 97.41 | 3.415 [3.339, 3.452] | 28.303 [26.539, 28.837] | 28.300 [26.707, 29.310] | 97.3 | 174.6 | 80.16 | ok |
| terrio | 23.45 | 0.829 [0.787, 0.857] | 6.802 [6.455, 7.076] | 6.673 [6.329, 7.211] | 23.4 | 131.6 | 29.35 | ok |
| cogzilla | 27.82 | 0.970 [0.913, 0.988] | 8.130 [7.404, 8.231] | 7.864 [7.499, 8.286] | 27.8 | 274.6 | 205.50 | ok |
| skarve-skv (P) | 3.43 | 0.122 [0.118, 0.127] | — | 1.019 [0.919, 1.068] | 3.4 | 33.0 | 14.99 | ok |
| skarve-cog (P) | 3.46 | 0.119 [0.117, 0.125] | 0.981 [0.936, 1.089] | — | 3.4 | 46.2 | 14.90 | ok |
| exact-feature-cog (P) | 6.43 | 0.229 [0.223, 0.234] | 1.888 [1.801, 1.950] | 1.876 [1.804, 1.958] | 6.4 | 105.5 | 84.30 | ok |
| exact-raster-cog (P) | 37.30 | 1.311 [1.295, 1.318] | 10.773 [10.367, 11.187] | 10.787 [10.293, 11.204] | 37.2 | 130.2 | 84.36 | ok |
| gdal-feature-cog (P) | 6.09 | 0.215 [0.209, 0.221] | 1.777 [1.725, 1.829] | 1.761 [1.700, 1.858] | 6.0 | 105.2 | 80.52 | ok |
| gdal-raster-cog (P) | 65.84 | 2.271 [1.662, 2.603] | 19.614 [14.260, 21.366] | 18.928 [13.592, 21.947] | 65.7 | 180.3 | 80.22 | ok |
| terrio-cog (P) | 4.35 | 0.153 [0.141, 0.156] | 1.208 [1.186, 1.305] | 1.242 [1.183, 1.296] | 4.3 | 117.1 | 29.33 | ok |
| cogzilla-cog (P) | 8.34 | 0.294 [0.289, 0.297] | 2.422 [2.330, 2.493] | 2.412 [2.310, 2.509] | 8.3 | 261.3 | 205.35 | ok |

### stores_4 · First 4 proxy stores · 2 CPUs

WorldPop · Djibouti · 4 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 27.66 | — | 7.707 [7.505, 7.956] | 7.774 [7.535, 8.051] | 27.9 | 80.0 | 15.00 | ok |
| exact-feature | 29.05 | 1.049 [1.013, 1.060] | 7.990 [7.857, 8.062] | 8.033 [7.858, 8.243] | 29.0 | 132.7 | 84.28 | ok |
| exact-raster | 46.93 | 1.694 [1.613, 1.707] | 12.828 [12.736, 13.281] | 13.082 [12.775, 13.367] | 81.6 | 145.0 | 84.22 | ok |
| gdal-feature | 31.08 | 1.118 [1.064, 1.133] | 8.539 [8.438, 8.711] | 8.643 [8.480, 8.828] | 31.1 | 137.3 | 80.29 | ok |
| gdal-raster | 102.17 | 3.696 [3.629, 3.743] | 28.381 [27.933, 28.849] | 28.489 [27.911, 29.729] | 179.7 | 169.2 | 80.45 | ok |
| terrio | 24.21 | 0.858 [0.820, 0.884] | 6.642 [6.412, 6.753] | 6.670 [6.563, 6.871] | 25.7 | 139.7 | 29.34 | ok |
| cogzilla | 25.50 | 0.907 [0.886, 0.940] | 6.996 [6.804, 7.393] | 7.094 [6.831, 7.301] | 25.6 | 280.5 | 205.61 | ok |
| skarve-skv (P) | 3.64 | 0.130 [0.126, 0.133] | — | 1.015 [0.983, 1.044] | 3.9 | 30.5 | 14.89 | ok |
| skarve-cog (P) | 3.60 | 0.129 [0.124, 0.133] | 0.985 [0.958, 1.017] | — | 3.9 | 41.1 | 14.93 | ok |
| exact-feature-cog (P) | 6.74 | 0.243 [0.236, 0.246] | 1.857 [1.812, 1.900] | 1.867 [1.831, 1.925] | 6.8 | 107.3 | 84.32 | ok |
| exact-raster-cog (P) | 29.08 | 1.050 [0.999, 1.060] | 7.996 [7.935, 8.176] | 8.090 [7.929, 8.286] | 52.4 | 127.5 | 84.52 | ok |
| gdal-feature-cog (P) | 6.44 | 0.231 [0.225, 0.238] | 1.784 [1.751, 1.794] | 1.781 [1.757, 1.868] | 6.5 | 107.7 | 80.36 | ok |
| gdal-raster-cog (P) | 67.88 | 2.451 [2.355, 2.521] | 18.624 [18.549, 18.915] | 18.918 [18.562, 19.530] | 122.9 | 151.2 | 80.22 | ok |
| terrio-cog (P) | 4.67 | 0.168 [0.162, 0.172] | 1.284 [1.266, 1.301] | 1.302 [1.265, 1.329] | 6.4 | 119.3 | 29.35 | ok |
| cogzilla-cog (P) | 8.37 | 0.302 [0.288, 0.306] | 2.293 [2.272, 2.336] | 2.321 [2.289, 2.386] | 8.5 | 266.4 | 205.63 | ok |

### stores_4 · First 4 proxy stores · 4 CPUs

WorldPop · Djibouti · 4 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 27.88 | — | 7.677 [7.479, 8.207] | 7.725 [7.584, 8.159] | 28.2 | 147.3 | 14.89 | ok |
| exact-feature | 29.33 | 1.043 [0.986, 1.065] | 8.020 [7.711, 8.239] | 8.117 [7.911, 8.192] | 29.3 | 134.6 | 84.21 | ok |
| exact-raster | 28.40 | 1.016 [0.957, 1.067] | 7.800 [7.621, 8.379] | 7.906 [7.809, 8.489] | 83.8 | 160.6 | 84.45 | ok |
| gdal-feature | 31.15 | 1.122 [1.049, 1.128] | 8.493 [8.414, 8.853] | 8.587 [8.522, 8.818] | 31.2 | 140.8 | 80.50 | ok |
| gdal-raster | 60.25 | 2.167 [2.064, 2.217] | 16.582 [16.323, 17.284] | 16.781 [16.360, 17.081] | 184.8 | 180.6 | 80.45 | ok |
| terrio | 23.60 | 0.829 [0.794, 0.878] | 6.512 [6.367, 6.667] | 6.548 [6.331, 6.758] | 26.0 | 141.2 | 29.46 | ok |
| cogzilla | 28.06 | 0.998 [0.951, 1.017] | 7.712 [7.517, 7.890] | 7.713 [7.551, 7.876] | 28.4 | 276.0 | 205.27 | ok |
| skarve-skv (P) | 3.65 | 0.130 [0.122, 0.134] | — | 1.006 [0.978, 1.037] | 4.0 | 38.0 | 15.00 | ok |
| skarve-cog (P) | 3.63 | 0.129 [0.123, 0.132] | 0.994 [0.964, 1.023] | — | 3.9 | 48.9 | 14.90 | ok |
| exact-feature-cog (P) | 6.80 | 0.245 [0.227, 0.250] | 1.863 [1.835, 1.937] | 1.904 [1.856, 1.911] | 6.8 | 114.0 | 84.49 | ok |
| exact-raster-cog (P) | 17.51 | 0.630 [0.587, 0.653] | 4.836 [4.737, 5.034] | 4.866 [4.774, 5.030] | 52.4 | 128.7 | 84.31 | ok |
| gdal-feature-cog (P) | 6.52 | 0.233 [0.219, 0.236] | 1.789 [1.746, 1.858] | 1.814 [1.771, 1.842] | 6.6 | 112.2 | 80.16 | ok |
| gdal-raster-cog (P) | 41.92 | 1.496 [1.421, 1.560] | 11.527 [11.288, 12.254] | 11.689 [11.400, 12.050] | 127.4 | 152.4 | 80.32 | ok |
| terrio-cog (P) | 4.76 | 0.167 [0.159, 0.177] | 1.295 [1.243, 1.367] | 1.311 [1.270, 1.370] | 7.3 | 132.3 | 29.38 | ok |
| cogzilla-cog (P) | 8.50 | 0.303 [0.285, 0.309] | 2.328 [2.308, 2.378] | 2.348 [2.312, 2.427] | 8.8 | 268.2 | 205.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 11 | 10 | 77.05 |
| skarve-skv | 244.45 | 8.50 | terrio | 13 | 13 | 16.42 |
| skarve-cog | 136.07 | 8.46 | skarve | 6 | 6 | 185.74 |
| skarve-cog | 136.07 | 8.46 | terrio | 7 | 7 | 125.11 |
| exact-feature-cog | 136.07 | 8.46 | skarve | 7 | 7 | 144.00 |
| exact-feature-cog | 136.07 | 8.46 | terrio | 9 | 9 | 83.37 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 7 | 7 | 154.10 |
| exact-raster-cog | 136.07 | 8.46 | skarve | 14 | 13 | 1.64 |
| exact-raster-cog | 136.07 | 8.46 | terrio | 23 | none | -58.99 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | 12 | 17.65 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | 7 | 7 | 147.87 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | 8 | 8 | 87.24 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 6 | 6 | 183.81 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -322.69 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -383.32 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 8 | 102.23 |
| terrio-cog | 136.07 | 8.46 | skarve | 6 | 6 | 171.10 |
| terrio-cog | 136.07 | 8.46 | terrio | 8 | 8 | 110.47 |
| cogzilla-cog | 136.07 | 8.46 | skarve | 8 | 7 | 122.16 |
| cogzilla-cog | 136.07 | 8.46 | terrio | 10 | 9 | 61.53 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 7 | 8 | 114.44 |

### stores_8 · First 8 proxy stores · 1 CPU

WorldPop · Djibouti · 8 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.86 | — | 7.877 [7.650, 8.110] | 7.856 [7.472, 8.074] | 38.9 | 57.8 | 14.87 | ok |
| exact-feature | 50.01 | 1.287 [1.264, 1.307] | 10.141 [9.736, 10.589] | 10.114 [9.631, 10.337] | 50.0 | 120.2 | 84.43 | ok |
| exact-raster | 60.31 | 1.584 [1.543, 1.638] | 12.261 [12.010, 12.778] | 12.421 [12.142, 12.534] | 60.2 | 139.0 | 84.32 | ok |
| gdal-feature | 48.97 | 1.262 [1.253, 1.281] | 9.944 [9.588, 10.216] | 10.054 [9.501, 10.188] | 48.9 | 119.9 | 80.42 | ok |
| gdal-raster | 97.90 | 2.549 [2.503, 2.649] | 19.972 [19.664, 20.732] | 20.046 [19.171, 20.326] | 97.8 | 174.6 | 80.16 | ok |
| terrio | 36.25 | 0.950 [0.918, 0.966] | 7.467 [7.219, 7.526] | 7.363 [7.047, 7.671] | 36.2 | 131.6 | 29.35 | ok |
| cogzilla | 44.75 | 1.157 [1.121, 1.193] | 9.091 [8.857, 9.384] | 9.161 [8.591, 9.256] | 44.7 | 274.6 | 205.50 | ok |
| skarve-skv (P) | 4.90 | 0.127 [0.123, 0.131] | — | 0.998 [0.955, 1.017] | 4.9 | 33.0 | 14.99 | ok |
| skarve-cog (P) | 4.87 | 0.127 [0.124, 0.134] | 1.002 [0.983, 1.047] | — | 4.8 | 46.2 | 14.90 | ok |
| exact-feature-cog (P) | 9.07 | 0.242 [0.227, 0.252] | 1.861 [1.802, 1.952] | 1.863 [1.763, 1.921] | 9.0 | 105.5 | 84.30 | ok |
| exact-raster-cog (P) | 38.42 | 0.991 [0.982, 1.043] | 7.868 [7.743, 8.026] | 7.884 [7.489, 7.925] | 38.3 | 129.9 | 84.36 | ok |
| gdal-feature-cog (P) | 8.03 | 0.208 [0.202, 0.219] | 1.644 [1.602, 1.715] | 1.650 [1.541, 1.683] | 8.0 | 105.2 | 80.52 | ok |
| gdal-raster-cog (P) | 70.34 | 1.918 [1.611, 2.019] | 14.344 [12.709, 15.940] | 13.426 [12.968, 15.945] | 70.3 | 180.3 | 80.22 | ok |
| terrio-cog (P) | 15.09 | 0.389 [0.377, 0.404] | 3.068 [3.040, 3.136] | 3.097 [2.930, 3.141] | 15.1 | 117.1 | 29.33 | ok |
| cogzilla-cog (P) | 12.27 | 0.319 [0.313, 0.335] | 2.508 [2.478, 2.567] | 2.520 [2.382, 2.545] | 12.2 | 261.3 | 205.35 | ok |

### stores_8 · First 8 proxy stores · 2 CPUs

WorldPop · Djibouti · 8 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.35 | — | 7.637 [7.365, 7.837] | 7.600 [7.302, 7.849] | 38.6 | 80.0 | 15.00 | ok |
| exact-feature | 46.49 | 1.210 [1.175, 1.225] | 9.160 [9.015, 9.260] | 9.152 [8.896, 9.280] | 46.5 | 132.7 | 84.28 | ok |
| exact-raster | 48.07 | 1.250 [1.198, 1.272] | 9.442 [9.312, 9.519] | 9.401 [9.198, 9.516] | 82.6 | 145.0 | 84.22 | ok |
| gdal-feature | 49.06 | 1.238 [1.223, 1.279] | 9.597 [9.260, 9.742] | 9.567 [9.137, 9.700] | 49.1 | 137.3 | 80.29 | ok |
| gdal-raster | 103.37 | 2.718 [2.576, 2.800] | 20.340 [19.988, 21.595] | 20.152 [19.766, 21.747] | 180.9 | 169.2 | 80.45 | ok |
| terrio | 35.42 | 0.911 [0.886, 0.939] | 6.953 [6.793, 7.062] | 6.882 [6.700, 7.025] | 49.7 | 139.7 | 29.34 | ok |
| cogzilla | 41.65 | 1.082 [1.036, 1.106] | 8.186 [8.090, 8.281] | 8.198 [8.001, 8.245] | 41.8 | 280.5 | 205.61 | ok |
| skarve-skv (P) | 5.09 | 0.131 [0.128, 0.136] | — | 0.993 [0.976, 1.008] | 5.4 | 30.5 | 14.89 | ok |
| skarve-cog (P) | 5.12 | 0.132 [0.127, 0.137] | 1.007 [0.992, 1.024] | — | 5.4 | 41.1 | 14.93 | ok |
| exact-feature-cog (P) | 9.11 | 0.235 [0.226, 0.242] | 1.791 [1.764, 1.820] | 1.779 [1.746, 1.819] | 9.1 | 107.3 | 84.32 | ok |
| exact-raster-cog (P) | 30.26 | 0.787 [0.753, 0.799] | 5.932 [5.872, 5.995] | 5.924 [5.808, 5.996] | 53.6 | 127.5 | 84.52 | ok |
| gdal-feature-cog (P) | 8.42 | 0.218 [0.211, 0.223] | 1.645 [1.633, 1.684] | 1.655 [1.602, 1.687] | 8.5 | 107.7 | 80.36 | ok |
| gdal-raster-cog (P) | 68.88 | 1.814 [1.722, 1.830] | 13.545 [13.360, 13.803] | 13.409 [13.213, 13.755] | 124.0 | 151.2 | 80.22 | ok |
| terrio-cog (P) | 12.08 | 0.317 [0.300, 0.322] | 2.386 [2.356, 2.441] | 2.369 [2.339, 2.442] | 21.5 | 119.3 | 29.35 | ok |
| cogzilla-cog (P) | 12.23 | 0.316 [0.305, 0.323] | 2.396 [2.367, 2.419] | 2.387 [2.330, 2.416] | 12.4 | 266.5 | 205.63 | ok |

### stores_8 · First 8 proxy stores · 4 CPUs

WorldPop · Djibouti · 8 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.52 | — | 7.618 [7.353, 7.882] | 7.634 [7.230, 7.795] | 38.8 | 147.3 | 14.89 | ok |
| exact-feature | 47.08 | 1.202 [1.170, 1.234] | 9.155 [8.873, 9.404] | 9.074 [8.850, 9.265] | 47.1 | 133.9 | 84.21 | ok |
| exact-raster | 29.44 | 0.770 [0.720, 0.819] | 5.762 [5.620, 5.975] | 5.598 [5.531, 6.138] | 85.4 | 160.6 | 84.45 | ok |
| gdal-feature | 49.39 | 1.242 [1.230, 1.285] | 9.496 [9.303, 9.824] | 9.459 [9.039, 9.755] | 49.4 | 140.0 | 80.50 | ok |
| gdal-raster | 62.51 | 1.608 [1.561, 1.720] | 12.262 [11.883, 13.111] | 12.234 [11.734, 12.996] | 186.1 | 180.6 | 80.45 | ok |
| terrio | 28.98 | 0.731 [0.704, 0.770] | 5.604 [5.496, 5.751] | 5.577 [5.356, 5.767] | 41.2 | 141.2 | 29.46 | ok |
| cogzilla | 45.68 | 1.147 [1.132, 1.205] | 8.934 [8.758, 9.036] | 8.836 [8.580, 9.025] | 46.0 | 276.0 | 205.27 | ok |
| skarve-skv (P) | 5.15 | 0.131 [0.127, 0.136] | — | 0.987 [0.967, 1.019] | 5.5 | 38.0 | 15.00 | ok |
| skarve-cog (P) | 5.17 | 0.131 [0.128, 0.138] | 1.013 [0.981, 1.034] | — | 5.5 | 48.9 | 14.90 | ok |
| exact-feature-cog (P) | 9.03 | 0.234 [0.223, 0.240] | 1.755 [1.722, 1.799] | 1.739 [1.700, 1.806] | 9.1 | 114.0 | 84.49 | ok |
| exact-raster-cog (P) | 18.52 | 0.476 [0.459, 0.501] | 3.644 [3.575, 3.687] | 3.590 [3.505, 3.714] | 53.3 | 128.7 | 84.31 | ok |
| gdal-feature-cog (P) | 8.43 | 0.219 [0.207, 0.224] | 1.652 [1.614, 1.666] | 1.628 [1.595, 1.661] | 8.5 | 111.9 | 80.16 | ok |
| gdal-raster-cog (P) | 42.95 | 1.112 [1.052, 1.157] | 8.224 [8.175, 8.692] | 8.365 [7.932, 8.565] | 128.5 | 152.4 | 80.32 | ok |
| terrio-cog (P) | 8.48 | 0.225 [0.208, 0.232] | 1.694 [1.605, 1.767] | 1.637 [1.572, 1.801] | 23.4 | 132.3 | 29.38 | ok |
| cogzilla-cog (P) | 12.36 | 0.317 [0.306, 0.327] | 2.388 [2.363, 2.452] | 2.395 [2.339, 2.431] | 12.7 | 268.2 | 205.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 8 | 8 | 196.07 |
| skarve-skv | 244.45 | 8.50 | terrio | 11 | 11 | 62.73 |
| skarve-cog | 136.07 | 8.46 | skarve | 5 | 4 | 303.75 |
| skarve-cog | 136.07 | 8.46 | terrio | 6 | 6 | 170.42 |
| exact-feature-cog | 136.07 | 8.46 | skarve | 5 | 5 | 253.91 |
| exact-feature-cog | 136.07 | 8.46 | terrio | 7 | 7 | 120.58 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 4 | 4 | 357.37 |
| exact-raster-cog | 136.07 | 8.46 | skarve | 7 | 7 | 128.01 |
| exact-raster-cog | 136.07 | 8.46 | terrio | 14 | none | -5.32 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | 12 | 22.86 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | 5 | 5 | 261.60 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | 7 | 7 | 128.27 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 4 | 4 | 389.70 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -190.58 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -323.91 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 7 | 7 | 138.83 |
| terrio-cog | 136.07 | 8.46 | skarve | 5 | 5 | 258.13 |
| terrio-cog | 136.07 | 8.46 | terrio | 7 | 7 | 124.80 |
| cogzilla-cog | 136.07 | 8.46 | skarve | 6 | 6 | 210.65 |
| cogzilla-cog | 136.07 | 8.46 | terrio | 9 | 9 | 77.31 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 5 | 5 | 295.07 |

### stores_16 · First 16 proxy stores · 1 CPU

WorldPop · Djibouti · 16 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 66.43 | — | 6.895 [6.788, 6.937] | 6.379 [6.207, 6.617] | 66.3 | 57.8 | 14.87 | ok |
| exact-feature | 74.44 | 1.118 [1.111, 1.122] | 7.690 [7.535, 7.813] | 7.158 [6.939, 7.366] | 74.3 | 120.2 | 84.43 | ok |
| exact-raster | 62.39 | 0.940 [0.934, 0.971] | 6.511 [6.400, 6.670] | 6.002 [5.809, 6.325] | 62.4 | 139.0 | 84.32 | ok |
| gdal-feature | 72.15 | 1.086 [1.079, 1.099] | 7.470 [7.385, 7.667] | 6.926 [6.695, 7.271] | 72.0 | 120.1 | 80.42 | ok |
| gdal-raster | 100.36 | 1.508 [1.502, 1.524] | 10.434 [10.263, 10.560] | 9.648 [9.352, 10.029] | 100.2 | 174.6 | 80.16 | ok |
| terrio | 52.90 | 0.799 [0.784, 0.827] | 5.518 [5.350, 5.635] | 5.162 [4.876, 5.285] | 52.8 | 131.6 | 29.35 | ok |
| cogzilla | 66.69 | 1.006 [0.992, 1.022] | 6.894 [6.731, 7.157] | 6.410 [6.091, 6.766] | 66.6 | 274.6 | 205.50 | ok |
| skarve-skv (P) | 9.62 | 0.145 [0.144, 0.147] | — | 0.922 [0.896, 0.961] | 9.6 | 33.0 | 14.99 | ok |
| skarve-cog (P) | 10.46 | 0.157 [0.151, 0.161] | 1.085 [1.041, 1.117] | — | 10.4 | 46.2 | 14.90 | ok |
| exact-feature-cog (P) | 16.49 | 0.248 [0.244, 0.255] | 1.729 [1.692, 1.750] | 1.592 [1.532, 1.666] | 16.4 | 105.5 | 84.30 | ok |
| exact-raster-cog (P) | 40.58 | 0.615 [0.608, 0.633] | 4.210 [4.170, 4.345] | 3.837 [3.783, 4.072] | 40.5 | 129.9 | 84.36 | ok |
| gdal-feature-cog (P) | 13.71 | 0.207 [0.204, 0.214] | 1.427 [1.395, 1.446] | 1.318 [1.266, 1.385] | 13.6 | 105.2 | 80.52 | ok |
| gdal-raster-cog (P) | 74.50 | 1.133 [0.956, 1.200] | 7.815 [6.477, 8.188] | 7.289 [5.991, 7.605] | 74.4 | 180.3 | 80.22 | ok |
| terrio-cog (P) | 33.93 | 0.509 [0.501, 0.519] | 3.489 [3.432, 3.571] | 3.198 [3.131, 3.385] | 33.8 | 117.1 | 29.33 | ok |
| cogzilla-cog (P) | 22.47 | 0.338 [0.336, 0.344] | 2.336 [2.309, 2.363] | 2.143 [2.104, 2.261] | 22.4 | 261.3 | 205.35 | ok |

### stores_16 · First 16 proxy stores · 2 CPUs

WorldPop · Djibouti · 16 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.63 | — | 6.886 [6.704, 6.981] | 6.284 [6.135, 6.437] | 68.0 | 80.0 | 15.00 | ok |
| exact-feature | 66.83 | 0.989 [0.966, 1.032] | 6.787 [6.670, 6.911] | 6.317 [6.124, 6.428] | 66.9 | 132.7 | 84.28 | ok |
| exact-raster | 50.29 | 0.743 [0.735, 0.766] | 5.118 [5.078, 5.153] | 4.733 [4.682, 4.764] | 84.9 | 145.0 | 84.22 | ok |
| gdal-feature | 68.36 | 1.012 [1.001, 1.045] | 6.933 [6.841, 7.127] | 6.405 [6.264, 6.534] | 68.5 | 137.3 | 80.29 | ok |
| gdal-raster | 105.19 | 1.559 [1.549, 1.599] | 10.736 [10.581, 10.916] | 9.841 [9.772, 10.074] | 182.8 | 169.2 | 80.45 | ok |
| terrio | 47.48 | 0.709 [0.693, 0.719] | 4.853 [4.773, 4.936] | 4.448 [4.389, 4.550] | 81.6 | 139.7 | 29.34 | ok |
| cogzilla | 63.66 | 0.940 [0.920, 0.971] | 6.462 [6.406, 6.577] | 5.945 [5.893, 6.051] | 63.8 | 280.5 | 205.61 | ok |
| skarve-skv (P) | 9.82 | 0.145 [0.143, 0.149] | — | 0.922 [0.906, 0.931] | 10.2 | 30.5 | 14.89 | ok |
| skarve-cog (P) | 10.65 | 0.159 [0.155, 0.163] | 1.085 [1.074, 1.104] | — | 11.0 | 41.1 | 14.93 | ok |
| exact-feature-cog (P) | 16.33 | 0.242 [0.238, 0.250] | 1.671 [1.640, 1.713] | 1.541 [1.513, 1.554] | 17.1 | 107.3 | 84.32 | ok |
| exact-raster-cog (P) | 32.45 | 0.480 [0.475, 0.494] | 3.305 [3.287, 3.353] | 3.058 [3.001, 3.082] | 55.7 | 127.5 | 84.52 | ok |
| gdal-feature-cog (P) | 14.35 | 0.214 [0.208, 0.220] | 1.471 [1.446, 1.490] | 1.358 [1.335, 1.372] | 15.3 | 107.7 | 80.36 | ok |
| gdal-raster-cog (P) | 70.67 | 1.052 [1.039, 1.069] | 7.191 [7.151, 7.280] | 6.624 [6.554, 6.713] | 125.7 | 151.2 | 80.22 | ok |
| terrio-cog (P) | 26.37 | 0.397 [0.384, 0.402] | 2.681 [2.648, 2.744] | 2.470 [2.452, 2.516] | 48.3 | 119.3 | 29.35 | ok |
| cogzilla-cog (P) | 21.59 | 0.322 [0.315, 0.329] | 2.200 [2.183, 2.248] | 2.028 [2.018, 2.052] | 24.2 | 266.4 | 205.63 | ok |

### stores_16 · First 16 proxy stores · 4 CPUs

WorldPop · Djibouti · 16 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 68.06 | — | 6.860 [6.668, 6.956] | 6.310 [6.203, 6.401] | 68.5 | 147.3 | 14.89 | ok |
| exact-feature | 66.84 | 0.976 [0.960, 1.034] | 6.773 [6.595, 6.865] | 6.222 [6.100, 6.413] | 66.9 | 133.9 | 84.21 | ok |
| exact-raster | 31.64 | 0.465 [0.459, 0.482] | 3.216 [3.150, 3.238] | 2.950 [2.910, 2.987] | 87.7 | 160.6 | 84.45 | ok |
| gdal-feature | 67.99 | 0.998 [0.994, 1.028] | 6.872 [6.797, 6.981] | 6.342 [6.287, 6.437] | 68.1 | 140.0 | 80.50 | ok |
| gdal-raster | 64.46 | 0.952 [0.930, 1.092] | 6.530 [6.430, 7.301] | 6.000 [5.922, 6.751] | 184.6 | 180.6 | 80.45 | ok |
| terrio | 37.90 | 0.565 [0.474, 0.630] | 3.829 [3.262, 4.222] | 3.558 [3.019, 3.928] | 67.0 | 141.2 | 29.46 | ok |
| cogzilla | 67.53 | 0.990 [0.963, 1.023] | 6.821 [6.632, 6.923] | 6.296 [6.115, 6.355] | 67.8 | 276.0 | 205.27 | ok |
| skarve-skv (P) | 9.89 | 0.146 [0.144, 0.150] | — | 0.926 [0.917, 0.930] | 10.4 | 38.0 | 15.00 | ok |
| skarve-cog (P) | 10.73 | 0.158 [0.156, 0.161] | 1.080 [1.075, 1.090] | — | 11.2 | 48.9 | 14.90 | ok |
| exact-feature-cog (P) | 15.48 | 0.229 [0.227, 0.234] | 1.568 [1.560, 1.581] | 1.451 [1.435, 1.458] | 16.5 | 114.0 | 84.49 | ok |
| exact-raster-cog (P) | 20.95 | 0.312 [0.306, 0.322] | 2.109 [2.096, 2.235] | 1.950 [1.932, 2.029] | 55.9 | 128.7 | 84.31 | ok |
| gdal-feature-cog (P) | 14.04 | 0.207 [0.205, 0.214] | 1.421 [1.411, 1.432] | 1.311 [1.299, 1.325] | 15.1 | 111.9 | 80.16 | ok |
| gdal-raster-cog (P) | 45.38 | 0.667 [0.652, 0.711] | 4.546 [4.476, 4.730] | 4.220 [4.113, 4.379] | 130.8 | 152.4 | 80.32 | ok |
| terrio-cog (P) | 16.55 | 0.241 [0.236, 0.258] | 1.672 [1.648, 1.718] | 1.545 [1.507, 1.592] | 51.1 | 132.3 | 29.38 | ok |
| cogzilla-cog (P) | 20.99 | 0.311 [0.302, 0.316] | 2.123 [2.085, 2.153] | 1.948 [1.929, 1.985] | 23.8 | 268.2 | 205.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 5 | 5 | 506.05 |
| skarve-skv | 244.45 | 8.50 | exact-raster | 12 | 12 | 43.10 |
| skarve-cog | 136.07 | 8.46 | skarve | 3 | 3 | 603.72 |
| skarve-cog | 136.07 | 8.46 | exact-raster | 7 | 7 | 140.76 |
| exact-feature-cog | 136.07 | 8.46 | skarve | 3 | 3 | 541.01 |
| exact-feature-cog | 136.07 | 8.46 | exact-raster | 9 | 9 | 78.06 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 3 | 3 | 530.29 |
| exact-raster-cog | 136.07 | 8.46 | skarve | 3 | 3 | 466.95 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | 13 | 3.99 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | 3 | 3 | 560.29 |
| gdal-feature-cog | 136.07 | 8.46 | exact-raster | 8 | 8 | 97.33 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 3 | 3 | 566.67 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | 6 | 7 | 148.17 |
| gdal-raster-cog | 136.07 | 8.46 | exact-raster | no finite | none | -314.79 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 6 | 132.76 |
| terrio-cog | 136.07 | 8.46 | skarve | 3 | 3 | 527.70 |
| terrio-cog | 136.07 | 8.46 | exact-raster | 10 | 9 | 64.74 |
| terrio-cog | 136.07 | 8.46 | terrio | 7 | 7 | 136.17 |
| cogzilla-cog | 136.07 | 8.46 | skarve | 3 | 3 | 470.35 |
| cogzilla-cog | 136.07 | 8.46 | exact-raster | 13 | 13 | 7.39 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 3 | 3 | 464.14 |

### stores_32 · First 32 proxy stores · 1 CPU

WorldPop · Djibouti · 32 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 77.80 | — | 4.891 [4.790, 4.941] | 4.495 [4.434, 4.542] | 77.7 | 57.8 | 14.87 | ok |
| exact-feature | 78.86 | 1.015 [1.000, 1.021] | 4.951 [4.853, 5.038] | 4.536 [4.481, 4.613] | 78.8 | 120.2 | 84.43 | ok |
| exact-raster | 66.94 | 0.857 [0.850, 0.878] | 4.233 [4.158, 4.295] | 3.888 [3.809, 3.948] | 66.8 | 139.0 | 84.32 | ok |
| gdal-feature | 75.91 | 0.974 [0.964, 0.983] | 4.796 [4.638, 4.828] | 4.359 [4.322, 4.497] | 75.8 | 119.9 | 80.42 | ok |
| gdal-raster | 102.44 | 1.322 [1.294, 1.344] | 6.471 [6.400, 6.522] | 5.938 [5.849, 6.043] | 102.3 | 174.6 | 80.16 | ok |
| terrio | 55.98 | 0.717 [0.700, 0.737] | 3.510 [3.425, 3.597] | 3.220 [3.130, 3.322] | 55.9 | 131.6 | 29.35 | ok |
| cogzilla | 78.61 | 1.006 [0.994, 1.018] | 4.924 [4.821, 4.993] | 4.513 [4.461, 4.576] | 78.5 | 274.6 | 205.50 | ok |
| skarve-skv (P) | 15.86 | 0.204 [0.202, 0.209] | — | 0.916 [0.901, 0.942] | 15.8 | 33.0 | 14.99 | ok |
| skarve-cog (P) | 17.43 | 0.222 [0.220, 0.226] | 1.091 [1.062, 1.110] | — | 17.3 | 46.2 | 14.90 | ok |
| exact-feature-cog (P) | 26.78 | 0.345 [0.341, 0.349] | 1.678 [1.663, 1.714] | 1.550 [1.521, 1.574] | 26.7 | 105.5 | 84.30 | ok |
| exact-raster-cog (P) | 45.03 | 0.581 [0.573, 0.584] | 2.840 [2.775, 2.865] | 2.583 [2.569, 2.639] | 44.9 | 130.2 | 84.36 | ok |
| gdal-feature-cog (P) | 21.52 | 0.277 [0.275, 0.279] | 1.354 [1.335, 1.364] | 1.234 [1.224, 1.260] | 21.5 | 105.2 | 80.52 | ok |
| gdal-raster-cog (P) | 78.15 | 0.994 [0.805, 1.035] | 4.754 [3.855, 5.057] | 4.521 [3.456, 4.620] | 78.1 | 180.3 | 80.22 | ok |
| terrio-cog (P) | 40.28 | 0.518 [0.501, 0.523] | 2.516 [2.479, 2.549] | 2.326 [2.246, 2.359] | 40.3 | 117.1 | 29.33 | ok |
| cogzilla-cog (P) | 39.45 | 0.508 [0.503, 0.519] | 2.496 [2.438, 2.518] | 2.291 [2.247, 2.320] | 39.4 | 261.3 | 205.35 | ok |

### stores_32 · First 32 proxy stores · 2 CPUs

WorldPop · Djibouti · 32 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 77.73 | — | 4.870 [4.789, 5.041] | 4.400 [4.352, 4.510] | 78.1 | 80.0 | 15.00 | ok |
| exact-feature | 72.07 | 0.928 [0.891, 0.947] | 4.491 [4.458, 4.602] | 4.078 [4.028, 4.136] | 72.2 | 132.7 | 84.28 | ok |
| exact-raster | 54.86 | 0.706 [0.682, 0.709] | 3.437 [3.393, 3.458] | 3.103 [3.082, 3.125] | 89.5 | 145.0 | 84.22 | ok |
| gdal-feature | 72.09 | 0.929 [0.898, 0.937] | 4.517 [4.491, 4.598] | 4.073 [4.058, 4.155] | 72.2 | 137.3 | 80.29 | ok |
| gdal-raster | 108.26 | 1.399 [1.349, 1.410] | 6.782 [6.756, 6.821] | 6.123 [6.090, 6.185] | 185.7 | 169.2 | 80.45 | ok |
| terrio | 50.62 | 0.645 [0.627, 0.666] | 3.161 [3.090, 3.236] | 2.829 [2.817, 2.927] | 86.7 | 139.7 | 29.34 | ok |
| cogzilla | 75.88 | 0.989 [0.932, 0.998] | 4.768 [4.706, 4.820] | 4.304 [4.266, 4.377] | 76.0 | 280.5 | 205.61 | ok |
| skarve-skv (P) | 15.96 | 0.205 [0.198, 0.209] | — | 0.904 [0.895, 0.919] | 16.4 | 30.5 | 14.89 | ok |
| skarve-cog (P) | 17.68 | 0.227 [0.222, 0.230] | 1.107 [1.089, 1.118] | — | 18.1 | 41.1 | 14.93 | ok |
| exact-feature-cog (P) | 26.43 | 0.338 [0.333, 0.342] | 1.656 [1.620, 1.667] | 1.495 [1.471, 1.504] | 29.4 | 107.3 | 84.32 | ok |
| exact-raster-cog (P) | 37.06 | 0.475 [0.459, 0.481] | 2.320 [2.300, 2.336] | 2.099 [2.071, 2.111] | 60.3 | 127.5 | 84.52 | ok |
| gdal-feature-cog (P) | 23.03 | 0.296 [0.285, 0.302] | 1.436 [1.418, 1.471] | 1.294 [1.282, 1.328] | 25.6 | 107.7 | 80.36 | ok |
| gdal-raster-cog (P) | 74.04 | 0.950 [0.927, 0.960] | 4.630 [4.598, 4.663] | 4.179 [4.137, 4.217] | 129.5 | 151.2 | 80.22 | ok |
| terrio-cog (P) | 31.31 | 0.404 [0.388, 0.411] | 1.961 [1.949, 1.990] | 1.772 [1.760, 1.793] | 58.5 | 119.3 | 29.35 | ok |
| cogzilla-cog (P) | 36.93 | 0.475 [0.458, 0.480] | 2.316 [2.292, 2.325] | 2.089 [2.074, 2.107] | 44.2 | 266.4 | 205.63 | ok |

### stores_32 · First 32 proxy stores · 4 CPUs

WorldPop · Djibouti · 32 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 78.44 | — | 4.929 [4.787, 5.031] | 4.391 [4.356, 4.592] | 78.9 | 147.3 | 14.89 | ok |
| exact-feature | 71.52 | 0.903 [0.884, 0.935] | 4.459 [4.422, 4.562] | 4.036 [3.956, 4.165] | 71.6 | 134.6 | 84.21 | ok |
| exact-raster | 36.11 | 0.457 [0.439, 0.467] | 2.240 [2.218, 2.270] | 2.029 [2.005, 2.046] | 92.1 | 160.6 | 84.45 | ok |
| gdal-feature | 72.22 | 0.903 [0.893, 0.946] | 4.501 [4.446, 4.575] | 4.092 [3.995, 4.200] | 72.4 | 140.8 | 80.50 | ok |
| gdal-raster | 67.18 | 0.854 [0.835, 0.873] | 4.198 [4.158, 4.296] | 3.795 [3.742, 3.912] | 190.3 | 180.6 | 80.45 | ok |
| terrio | 35.67 | 0.438 [0.423, 0.502] | 2.235 [2.092, 2.418] | 2.011 [1.891, 2.222] | 65.1 | 141.2 | 29.46 | ok |
| cogzilla | 80.11 | 1.012 [0.966, 1.034] | 5.002 [4.927, 5.025] | 4.513 [4.429, 4.546] | 80.5 | 276.0 | 205.27 | ok |
| skarve-skv (P) | 16.07 | 0.203 [0.199, 0.209] | — | 0.904 [0.895, 0.913] | 16.6 | 38.0 | 15.00 | ok |
| skarve-cog (P) | 17.72 | 0.228 [0.218, 0.230] | 1.106 [1.095, 1.117] | — | 18.3 | 48.9 | 14.90 | ok |
| exact-feature-cog (P) | 24.47 | 0.309 [0.305, 0.321] | 1.530 [1.513, 1.560] | 1.380 [1.363, 1.406] | 27.9 | 114.0 | 84.49 | ok |
| exact-raster-cog (P) | 25.52 | 0.325 [0.319, 0.330] | 1.599 [1.580, 1.628] | 1.439 [1.422, 1.472] | 60.5 | 128.7 | 84.31 | ok |
| gdal-feature-cog (P) | 21.47 | 0.274 [0.268, 0.278] | 1.337 [1.328, 1.361] | 1.206 [1.200, 1.228] | 24.6 | 112.2 | 80.16 | ok |
| gdal-raster-cog (P) | 48.58 | 0.617 [0.605, 0.630] | 3.018 [2.968, 3.129] | 2.725 [2.689, 2.843] | 133.5 | 152.4 | 80.32 | ok |
| terrio-cog (P) | 19.45 | 0.242 [0.238, 0.252] | 1.216 [1.188, 1.226] | 1.096 [1.080, 1.108] | 60.7 | 132.3 | 29.38 | ok |
| cogzilla-cog (P) | 35.69 | 0.441 [0.434, 0.453] | 2.205 [2.128, 2.233] | 1.998 [1.905, 2.030] | 42.8 | 268.2 | 205.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 4 | 4 | 576.56 |
| skarve-skv | 244.45 | 8.50 | terrio | 13 | 13 | 15.19 |
| skarve-cog | 136.07 | 8.46 | skarve | 3 | 3 | 662.60 |
| skarve-cog | 136.07 | 8.46 | terrio | 8 | 8 | 101.23 |
| exact-feature-cog | 136.07 | 8.46 | skarve | 3 | 3 | 573.64 |
| exact-feature-cog | 136.07 | 8.46 | terrio | 13 | 12 | 12.27 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 3 | 3 | 478.91 |
| exact-raster-cog | 136.07 | 8.46 | skarve | 3 | 3 | 559.58 |
| exact-raster-cog | 136.07 | 8.46 | terrio | 14 | none | -1.79 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | none | -2.20 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | 3 | 3 | 613.65 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | 10 | 9 | 52.28 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 3 | 3 | 525.58 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | 5 | 5 | 254.34 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -307.03 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 8 | 107.48 |
| terrio-cog | 136.07 | 8.46 | skarve | 3 | 3 | 641.85 |
| terrio-cog | 136.07 | 8.46 | terrio | 9 | 8 | 80.48 |
| cogzilla-cog | 136.07 | 8.46 | skarve | 4 | 4 | 435.86 |
| cogzilla-cog | 136.07 | 8.46 | terrio | no finite | none | -125.51 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 4 | 4 | 442.94 |

### stores_64 · First 64 proxy stores · 1 CPU

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 81.94 | — | 3.294 [3.257, 3.303] | 2.971 [2.941, 2.994] | 81.9 | 57.8 | 14.87 | ok |
| exact-feature | 89.84 | 1.095 [1.072, 1.102] | 3.601 [3.501, 3.637] | 3.235 [3.154, 3.303] | 89.7 | 120.2 | 84.43 | ok |
| exact-raster | 75.99 | 0.927 [0.924, 0.930] | 3.051 [3.015, 3.067] | 2.751 [2.725, 2.780] | 75.9 | 139.0 | 84.32 | ok |
| gdal-feature | 83.35 | 1.017 [0.999, 1.023] | 3.341 [3.280, 3.411] | 3.011 [2.937, 3.102] | 83.3 | 120.1 | 80.42 | ok |
| gdal-raster | 110.62 | 1.350 [1.345, 1.357] | 4.451 [4.383, 4.470] | 4.007 [3.955, 4.049] | 110.5 | 174.6 | 80.16 | ok |
| terrio | 63.97 | 0.784 [0.768, 0.789] | 2.555 [2.509, 2.638] | 2.311 [2.270, 2.393] | 63.9 | 131.6 | 29.35 | ok |
| cogzilla | 103.66 | 1.263 [1.261, 1.267] | 4.164 [4.105, 4.178] | 3.754 [3.712, 3.780] | 103.6 | 274.6 | 205.50 | ok |
| skarve-skv (P) | 24.85 | 0.304 [0.303, 0.307] | — | 0.906 [0.895, 0.912] | 24.8 | 33.0 | 14.99 | ok |
| skarve-cog (P) | 27.64 | 0.337 [0.334, 0.340] | 1.103 [1.096, 1.117] | — | 27.5 | 46.2 | 14.90 | ok |
| exact-feature-cog (P) | 43.96 | 0.538 [0.533, 0.541] | 1.768 [1.753, 1.784] | 1.591 [1.573, 1.620] | 43.9 | 105.5 | 84.30 | ok |
| exact-raster-cog (P) | 54.02 | 0.659 [0.655, 0.666] | 2.172 [2.145, 2.192] | 1.960 [1.934, 1.993] | 53.9 | 130.2 | 84.36 | ok |
| gdal-feature-cog (P) | 34.24 | 0.419 [0.415, 0.420] | 1.373 [1.360, 1.385] | 1.242 [1.228, 1.256] | 34.2 | 105.2 | 80.52 | ok |
| gdal-raster-cog (P) | 84.06 | 1.022 [0.885, 1.088] | 3.263 [2.909, 3.596] | 3.062 [2.635, 3.227] | 84.0 | 180.3 | 80.22 | ok |
| terrio-cog (P) | 52.80 | 0.644 [0.639, 0.651] | 2.124 [2.097, 2.142] | 1.913 [1.878, 1.944] | 52.8 | 117.1 | 29.33 | ok |
| cogzilla-cog (P) | 69.87 | 0.854 [0.848, 0.863] | 2.816 [2.783, 2.851] | 2.526 [2.506, 2.608] | 69.8 | 261.3 | 205.35 | ok |

### stores_64 · First 64 proxy stores · 2 CPUs

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 83.17 | — | 3.321 [3.262, 3.368] | 2.984 [2.926, 3.016] | 83.6 | 80.0 | 15.00 | ok |
| exact-feature | 82.91 | 1.005 [0.977, 1.030] | 3.331 [3.244, 3.404] | 2.976 [2.926, 3.052] | 83.0 | 132.7 | 84.28 | ok |
| exact-raster | 63.92 | 0.767 [0.761, 0.786] | 2.558 [2.549, 2.578] | 2.290 [2.277, 2.307] | 98.5 | 145.0 | 84.22 | ok |
| gdal-feature | 80.11 | 0.979 [0.950, 0.993] | 3.225 [3.181, 3.297] | 2.883 [2.852, 2.952] | 80.3 | 137.3 | 80.29 | ok |
| gdal-raster | 115.75 | 1.403 [1.380, 1.424] | 4.642 [4.585, 4.686] | 4.153 [4.120, 4.224] | 193.4 | 169.2 | 80.45 | ok |
| terrio | 55.12 | 0.668 [0.654, 0.681] | 2.210 [2.184, 2.228] | 1.985 [1.958, 2.003] | 96.9 | 139.7 | 29.34 | ok |
| cogzilla | 100.49 | 1.217 [1.188, 1.241] | 4.039 [4.001, 4.076] | 3.623 [3.599, 3.650] | 100.5 | 280.5 | 205.61 | ok |
| skarve-skv (P) | 24.95 | 0.301 [0.297, 0.307] | — | 0.897 [0.890, 0.900] | 25.4 | 30.5 | 14.89 | ok |
| skarve-cog (P) | 27.86 | 0.335 [0.332, 0.342] | 1.115 [1.111, 1.124] | — | 28.3 | 41.1 | 14.93 | ok |
| exact-feature-cog (P) | 44.10 | 0.539 [0.525, 0.549] | 1.773 [1.752, 1.803] | 1.584 [1.568, 1.617] | 48.5 | 107.3 | 84.32 | ok |
| exact-raster-cog (P) | 46.00 | 0.555 [0.547, 0.565] | 1.850 [1.834, 1.855] | 1.652 [1.643, 1.666] | 69.2 | 127.5 | 84.52 | ok |
| gdal-feature-cog (P) | 37.10 | 0.446 [0.441, 0.463] | 1.495 [1.472, 1.511] | 1.332 [1.325, 1.355] | 40.2 | 107.7 | 80.36 | ok |
| gdal-raster-cog (P) | 81.24 | 0.984 [0.969, 0.999] | 3.247 [3.236, 3.282] | 2.916 [2.891, 2.943] | 136.2 | 151.2 | 80.22 | ok |
| terrio-cog (P) | 41.42 | 0.501 [0.495, 0.506] | 1.663 [1.626, 1.673] | 1.488 [1.473, 1.502] | 76.6 | 119.3 | 29.35 | ok |
| cogzilla-cog (P) | 66.69 | 0.802 [0.795, 0.825] | 2.686 [2.659, 2.697] | 2.400 [2.388, 2.415] | 75.2 | 266.4 | 205.63 | ok |

### stores_64 · First 64 proxy stores · 4 CPUs

WorldPop · Djibouti · 64 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.70 | — | 3.278 [3.249, 3.347] | 2.944 [2.899, 2.986] | 83.1 | 147.3 | 14.89 | ok |
| exact-feature | 82.68 | 0.998 [0.961, 1.025] | 3.271 [3.231, 3.341] | 2.951 [2.893, 2.980] | 82.9 | 134.6 | 84.21 | ok |
| exact-raster | 45.47 | 0.550 [0.547, 0.554] | 1.817 [1.777, 1.852] | 1.631 [1.606, 1.651] | 100.9 | 160.6 | 84.45 | ok |
| gdal-feature | 80.11 | 0.976 [0.947, 0.985] | 3.187 [3.118, 3.232] | 2.869 [2.809, 2.911] | 80.3 | 140.8 | 80.50 | ok |
| gdal-raster | 74.62 | 0.905 [0.882, 0.933] | 2.978 [2.964, 3.068] | 2.685 [2.644, 2.779] | 198.4 | 180.6 | 80.45 | ok |
| terrio | 42.49 | 0.524 [0.449, 0.555] | 1.708 [1.506, 1.811] | 1.547 [1.341, 1.633] | 85.4 | 141.2 | 29.46 | ok |
| cogzilla | 104.50 | 1.259 [1.253, 1.293] | 4.166 [4.106, 4.203] | 3.750 [3.681, 3.772] | 104.9 | 276.0 | 205.27 | ok |
| skarve-skv (P) | 25.03 | 0.305 [0.299, 0.308] | — | 0.900 [0.892, 0.905] | 25.7 | 38.0 | 15.00 | ok |
| skarve-cog (P) | 27.87 | 0.340 [0.335, 0.345] | 1.111 [1.104, 1.120] | — | 28.5 | 48.9 | 14.90 | ok |
| exact-feature-cog (P) | 41.39 | 0.499 [0.494, 0.508] | 1.650 [1.631, 1.666] | 1.479 [1.467, 1.502] | 45.5 | 114.0 | 84.49 | ok |
| exact-raster-cog (P) | 34.85 | 0.424 [0.420, 0.431] | 1.392 [1.365, 1.405] | 1.248 [1.229, 1.269] | 69.3 | 128.7 | 84.31 | ok |
| gdal-feature-cog (P) | 35.80 | 0.438 [0.428, 0.445] | 1.435 [1.419, 1.449] | 1.281 [1.276, 1.303] | 40.0 | 112.2 | 80.16 | ok |
| gdal-raster-cog (P) | 55.94 | 0.677 [0.660, 0.704] | 2.214 [2.190, 2.289] | 1.993 [1.972, 2.028] | 140.0 | 152.4 | 80.32 | ok |
| terrio-cog (P) | 24.78 | 0.300 [0.291, 0.311] | 0.996 [0.965, 1.017] | 0.891 [0.858, 0.910] | 80.2 | 132.3 | 29.38 | ok |
| cogzilla-cog (P) | 65.17 | 0.787 [0.776, 0.806] | 2.604 [2.533, 2.620] | 2.322 [2.281, 2.355] | 73.6 | 268.2 | 205.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 5 | 5 | 505.01 |
| skarve-skv | 244.45 | 8.50 | terrio | 15 | none | -24.15 |
| skarve-cog | 136.07 | 8.46 | skarve | 3 | 3 | 576.35 |
| skarve-cog | 136.07 | 8.46 | terrio | 10 | 11 | 47.19 |
| exact-feature-cog | 136.07 | 8.46 | skarve | 4 | 4 | 401.00 |
| exact-feature-cog | 136.07 | 8.46 | terrio | 125 | none | -128.15 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 4 | 4 | 395.01 |
| exact-raster-cog | 136.07 | 8.46 | skarve | 3 | 3 | 485.90 |
| exact-raster-cog | 136.07 | 8.46 | terrio | 18 | none | -43.26 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | 13 | 5.54 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | 3 | 3 | 471.80 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | 21 | none | -57.35 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 4 | 4 | 434.63 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | 6 | 6 | 211.75 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -317.40 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 8 | 113.87 |
| terrio-cog | 136.07 | 8.46 | skarve | 3 | 3 | 614.64 |
| terrio-cog | 136.07 | 8.46 | terrio | 8 | 9 | 85.49 |
| cogzilla-cog | 136.07 | 8.46 | skarve | 8 | 8 | 97.60 |
| cogzilla-cog | 136.07 | 8.46 | terrio | no finite | none | -431.55 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 4 | 4 | 378.82 |

### stores_128 · First 128 proxy stores · 1 CPU

WorldPop · Djibouti · 128 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.52 | — | 2.251 [2.242, 2.272] | 2.055 [2.031, 2.068] | 89.5 | 57.8 | 14.87 | ok |
| exact-feature | 109.29 | 1.216 [1.212, 1.229] | 2.748 [2.728, 2.790] | 2.510 [2.476, 2.541] | 109.2 | 120.2 | 84.43 | ok |
| exact-raster | 93.50 | 1.041 [1.037, 1.068] | 2.352 [2.342, 2.378] | 2.148 [2.130, 2.170] | 93.5 | 139.0 | 84.32 | ok |
| gdal-feature | 98.12 | 1.099 [1.087, 1.103] | 2.470 [2.453, 2.485] | 2.248 [2.235, 2.268] | 98.0 | 120.1 | 80.42 | ok |
| gdal-raster | 124.61 | 1.391 [1.380, 1.426] | 3.146 [3.105, 3.180] | 2.869 [2.831, 2.896] | 124.5 | 174.6 | 80.16 | ok |
| terrio | 74.33 | 0.830 [0.823, 0.851] | 1.874 [1.847, 1.926] | 1.715 [1.683, 1.750] | 74.3 | 131.6 | 29.35 | ok |
| cogzilla | 152.99 | 1.703 [1.692, 1.728] | 3.850 [3.821, 3.895] | 3.521 [3.489, 3.553] | 152.9 | 274.6 | 205.50 | ok |
| skarve-skv (P) | 39.76 | 0.444 [0.440, 0.446] | — | 0.911 [0.907, 0.913] | 39.7 | 33.0 | 14.99 | ok |
| skarve-cog (P) | 43.65 | 0.487 [0.484, 0.492] | 1.098 [1.095, 1.102] | — | 43.6 | 46.2 | 14.90 | ok |
| exact-feature-cog (P) | 73.30 | 0.818 [0.813, 0.832] | 1.849 [1.835, 1.871] | 1.685 [1.677, 1.707] | 73.2 | 105.5 | 84.30 | ok |
| exact-raster-cog (P) | 71.67 | 0.800 [0.794, 0.813] | 1.802 [1.794, 1.824] | 1.637 [1.634, 1.669] | 71.5 | 129.9 | 84.36 | ok |
| gdal-feature-cog (P) | 55.87 | 0.625 [0.621, 0.632] | 1.405 [1.400, 1.419] | 1.280 [1.274, 1.297] | 55.7 | 105.2 | 80.52 | ok |
| gdal-raster-cog (P) | 96.41 | 1.069 [0.998, 1.144] | 2.418 [2.209, 2.605] | 2.209 [2.037, 2.366] | 96.4 | 180.3 | 80.22 | ok |
| terrio-cog (P) | 64.30 | 0.716 [0.703, 0.739] | 1.620 [1.594, 1.646] | 1.474 [1.446, 1.498] | 64.2 | 117.1 | 29.33 | ok |
| cogzilla-cog (P) | 127.44 | 1.422 [1.418, 1.440] | 3.215 [3.193, 3.242] | 2.926 [2.916, 2.947] | 127.4 | 261.3 | 205.35 | ok |

### stores_128 · First 128 proxy stores · 2 CPUs

WorldPop · Djibouti · 128 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 67.97 | — | 1.984 [1.965, 1.999] | 1.819 [1.788, 1.839] | 125.9 | 80.0 | 15.00 | ok |
| exact-feature | 102.08 | 1.515 [1.489, 1.536] | 2.985 [2.977, 3.054] | 2.727 [2.715, 2.796] | 102.2 | 132.7 | 84.28 | ok |
| exact-raster | 81.87 | 1.206 [1.198, 1.224] | 2.392 [2.381, 2.416] | 2.191 [2.173, 2.217] | 116.4 | 145.0 | 84.22 | ok |
| gdal-feature | 96.28 | 1.406 [1.383, 1.462] | 2.806 [2.763, 2.855] | 2.573 [2.509, 2.601] | 96.5 | 137.3 | 80.29 | ok |
| gdal-raster | 130.09 | 1.920 [1.901, 1.948] | 3.817 [3.795, 3.846] | 3.493 [3.448, 3.528] | 207.1 | 169.2 | 80.45 | ok |
| terrio | 65.26 | 0.958 [0.948, 0.979] | 1.912 [1.880, 1.931] | 1.749 [1.736, 1.758] | 115.3 | 139.7 | 29.34 | ok |
| cogzilla | 151.40 | 2.222 [2.193, 2.255] | 4.412 [4.361, 4.448] | 4.038 [4.020, 4.074] | 151.5 | 280.5 | 205.61 | ok |
| skarve-skv (P) | 34.20 | 0.504 [0.500, 0.509] | — | 0.915 [0.909, 0.924] | 48.2 | 30.5 | 14.89 | ok |
| skarve-cog (P) | 37.41 | 0.550 [0.544, 0.559] | 1.092 [1.082, 1.100] | — | 52.2 | 41.1 | 14.93 | ok |
| exact-feature-cog (P) | 75.84 | 1.125 [1.102, 1.131] | 2.220 [2.202, 2.241] | 2.027 [2.002, 2.065] | 81.7 | 107.3 | 84.32 | ok |
| exact-raster-cog (P) | 64.16 | 0.945 [0.940, 0.967] | 1.879 [1.866, 1.930] | 1.722 [1.709, 1.740] | 87.3 | 127.5 | 84.52 | ok |
| gdal-feature-cog (P) | 61.41 | 0.899 [0.889, 0.926] | 1.791 [1.761, 1.819] | 1.635 [1.624, 1.679] | 66.5 | 107.9 | 80.36 | ok |
| gdal-raster-cog (P) | 95.47 | 1.402 [1.397, 1.432] | 2.794 [2.783, 2.826] | 2.553 [2.541, 2.573] | 150.8 | 151.2 | 80.22 | ok |
| terrio-cog (P) | 50.64 | 0.747 [0.743, 0.759] | 1.488 [1.471, 1.502] | 1.361 [1.347, 1.376] | 94.1 | 119.3 | 29.35 | ok |
| cogzilla-cog (P) | 122.99 | 1.819 [1.802, 1.828] | 3.607 [3.588, 3.620] | 3.304 [3.286, 3.318] | 134.5 | 266.5 | 205.63 | ok |

### stores_128 · First 128 proxy stores · 4 CPUs

WorldPop · Djibouti · 128 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 46.71 | — | 1.505 [1.470, 1.892] | 1.375 [1.250, 1.730] | 83.9 | 147.3 | 14.89 | ok |
| exact-feature | 103.10 | 2.175 [1.755, 2.231] | 3.324 [3.028, 3.375] | 3.048 [2.774, 3.091] | 103.3 | 133.9 | 84.21 | ok |
| exact-raster | 63.17 | 1.347 [1.086, 1.379] | 2.056 [1.870, 2.066] | 1.855 [1.716, 1.883] | 119.0 | 160.6 | 84.45 | ok |
| gdal-feature | 95.43 | 2.023 [1.634, 2.076] | 3.080 [2.907, 3.109] | 2.804 [2.595, 2.844] | 95.7 | 140.0 | 80.50 | ok |
| gdal-raster | 88.37 | 1.871 [1.509, 1.961] | 2.860 [2.738, 2.935] | 2.611 [2.448, 2.709] | 212.0 | 180.6 | 80.45 | ok |
| terrio | 46.56 | 0.935 [0.784, 1.036] | 1.484 [1.363, 1.534] | 1.357 [1.179, 1.429] | 104.6 | 141.2 | 29.46 | ok |
| cogzilla | 154.35 | 3.293 [2.657, 3.346] | 5.001 [4.578, 5.070] | 4.587 [4.172, 4.613] | 154.7 | 276.0 | 205.27 | ok |
| skarve-skv (P) | 30.81 | 0.665 [0.529, 0.680] | — | 0.914 [0.837, 0.926] | 41.7 | 38.0 | 15.00 | ok |
| skarve-cog (P) | 33.81 | 0.727 [0.578, 0.800] | 1.094 [1.080, 1.194] | — | 45.2 | 48.9 | 14.90 | ok |
| exact-feature-cog (P) | 71.55 | 1.516 [1.240, 1.568] | 2.317 [2.117, 2.344] | 2.100 [1.959, 2.145] | 77.5 | 114.0 | 84.49 | ok |
| exact-raster-cog (P) | 52.67 | 1.116 [0.894, 1.160] | 1.706 [1.654, 1.736] | 1.547 [1.429, 1.580] | 87.4 | 128.7 | 84.31 | ok |
| gdal-feature-cog (P) | 59.89 | 1.267 [1.029, 1.301] | 1.935 [1.771, 1.972] | 1.764 [1.621, 1.803] | 65.8 | 111.9 | 80.16 | ok |
| gdal-raster-cog (P) | 69.60 | 1.490 [1.192, 1.518] | 2.255 [2.187, 2.288] | 2.053 [1.897, 2.082] | 156.1 | 152.4 | 80.32 | ok |
| terrio-cog (P) | 30.06 | 0.632 [0.515, 0.656] | 0.969 [0.898, 0.994] | 0.885 [0.807, 0.905] | 99.2 | 132.3 | 29.38 | ok |
| cogzilla-cog (P) | 121.12 | 2.556 [2.051, 2.622] | 3.910 [3.572, 3.955] | 3.567 [3.277, 3.617] | 132.4 | 268.2 | 205.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 16 | 13 | 11.61 |
| skarve-skv | 244.45 | 8.50 | terrio | 16 | none | -55.64 |
| skarve-cog | 136.07 | 8.46 | skarve | 11 | 8 | 77.37 |
| skarve-cog | 136.07 | 8.46 | terrio | 11 | 12 | 10.11 |
| exact-feature-cog | 136.07 | 8.46 | skarve | no finite | none | -403.17 |
| exact-feature-cog | 136.07 | 8.46 | terrio | no finite | none | -470.42 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 5 | 5 | 269.26 |
| exact-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -157.77 |
| exact-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -225.02 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | none | -2.70 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | no finite | none | -250.26 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | no finite | none | -317.51 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 4 | 4 | 324.11 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -382.03 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -449.29 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 8 | 125.45 |
| terrio-cog | 136.07 | 8.46 | skarve | 9 | 6 | 138.97 |
| terrio-cog | 136.07 | 8.46 | terrio | 9 | 9 | 71.72 |
| cogzilla-cog | 136.07 | 8.46 | skarve | no finite | none | -1,038.61 |
| cogzilla-cog | 136.07 | 8.46 | terrio | no finite | none | -1,105.87 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 5 | 5 | 306.55 |

### stores_256 · First 256 proxy stores · 1 CPU

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 104.96 | — | 1.734 [1.701, 1.747] | 1.619 [1.590, 1.638] | 104.8 | 57.9 | 14.87 | ok |
| exact-feature | 148.61 | 1.416 [1.396, 1.421] | 2.439 [2.415, 2.473] | 2.285 [2.255, 2.319] | 148.5 | 120.2 | 84.43 | ok |
| exact-raster | 128.76 | 1.226 [1.218, 1.237] | 2.128 [2.100, 2.140] | 1.978 [1.969, 2.004] | 128.7 | 139.0 | 84.32 | ok |
| gdal-feature | 126.80 | 1.208 [1.199, 1.217] | 2.096 [2.061, 2.114] | 1.954 [1.936, 1.982] | 126.7 | 120.1 | 80.42 | ok |
| gdal-raster | 151.75 | 1.441 [1.426, 1.456] | 2.502 [2.478, 2.525] | 2.323 [2.308, 2.371] | 151.7 | 174.6 | 80.16 | ok |
| terrio | 95.99 | 0.913 [0.905, 0.939] | 1.581 [1.574, 1.609] | 1.488 [1.459, 1.502] | 96.0 | 131.6 | 29.35 | ok |
| cogzilla | 251.73 | 2.399 [2.387, 2.412] | 4.151 [4.128, 4.188] | 3.871 [3.835, 3.927] | 251.7 | 274.6 | 205.50 | ok |
| skarve-skv (P) | 60.43 | 0.577 [0.572, 0.588] | — | 0.932 [0.923, 0.948] | 60.4 | 33.0 | 14.99 | ok |
| skarve-cog (P) | 65.05 | 0.618 [0.611, 0.629] | 1.073 [1.055, 1.083] | — | 65.0 | 46.2 | 14.90 | ok |
| exact-feature-cog (P) | 120.03 | 1.141 [1.135, 1.155] | 1.974 [1.946, 2.000] | 1.846 [1.813, 1.870] | 119.8 | 105.5 | 84.30 | ok |
| exact-raster-cog (P) | 107.53 | 1.025 [1.017, 1.033] | 1.776 [1.757, 1.783] | 1.650 [1.640, 1.677] | 107.4 | 129.9 | 84.36 | ok |
| gdal-feature-cog (P) | 89.51 | 0.852 [0.849, 0.858] | 1.480 [1.461, 1.487] | 1.375 [1.364, 1.397] | 89.5 | 105.2 | 80.52 | ok |
| gdal-raster-cog (P) | 128.35 | 1.221 [1.096, 1.253] | 2.122 [1.846, 2.212] | 1.965 [1.768, 2.042] | 128.2 | 180.3 | 80.22 | ok |
| terrio-cog (P) | 85.50 | 0.814 [0.807, 0.823] | 1.411 [1.391, 1.425] | 1.318 [1.301, 1.335] | 85.5 | 117.1 | 29.33 | ok |
| cogzilla-cog (P) | 233.02 | 2.216 [2.208, 2.238] | 3.848 [3.814, 3.880] | 3.585 [3.548, 3.634] | 232.9 | 261.3 | 205.35 | ok |

### stores_256 · First 256 proxy stores · 2 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 78.99 | — | 1.812 [1.798, 1.834] | 1.691 [1.681, 1.705] | 137.1 | 80.0 | 15.00 | ok |
| exact-feature | 143.20 | 1.812 [1.798, 1.848] | 3.285 [3.257, 3.363] | 3.068 [3.042, 3.118] | 143.4 | 132.7 | 84.28 | ok |
| exact-raster | 117.29 | 1.485 [1.475, 1.493] | 2.691 [2.659, 2.726] | 2.520 [2.500, 2.531] | 151.9 | 145.0 | 84.22 | ok |
| gdal-feature | 124.61 | 1.578 [1.560, 1.591] | 2.836 [2.814, 2.897] | 2.670 [2.651, 2.689] | 124.9 | 137.3 | 80.29 | ok |
| gdal-raster | 157.09 | 1.996 [1.969, 2.033] | 3.622 [3.561, 3.672] | 3.367 [3.333, 3.426] | 235.1 | 169.2 | 80.45 | ok |
| terrio | 84.48 | 1.076 [1.051, 1.092] | 1.951 [1.911, 1.974] | 1.813 [1.772, 1.840] | 151.6 | 139.7 | 29.34 | ok |
| cogzilla | 250.96 | 3.183 [3.141, 3.198] | 5.752 [5.662, 5.821] | 5.381 [5.332, 5.397] | 251.1 | 280.5 | 205.61 | ok |
| skarve-skv (P) | 43.36 | 0.552 [0.545, 0.556] | — | 0.930 [0.927, 0.941] | 79.2 | 30.5 | 14.89 | ok |
| skarve-cog (P) | 46.64 | 0.592 [0.587, 0.595] | 1.076 [1.063, 1.079] | — | 82.7 | 41.1 | 14.93 | ok |
| exact-feature-cog (P) | 126.10 | 1.592 [1.583, 1.608] | 2.896 [2.859, 2.913] | 2.699 [2.692, 2.718] | 131.9 | 107.3 | 84.32 | ok |
| exact-raster-cog (P) | 99.50 | 1.260 [1.249, 1.263] | 2.286 [2.234, 2.307] | 2.131 [2.124, 2.140] | 122.7 | 127.5 | 84.52 | ok |
| gdal-feature-cog (P) | 99.50 | 1.260 [1.249, 1.274] | 2.291 [2.252, 2.314] | 2.143 [2.122, 2.154] | 104.7 | 107.7 | 80.36 | ok |
| gdal-raster-cog (P) | 122.49 | 1.553 [1.542, 1.564] | 2.830 [2.788, 2.846] | 2.630 [2.617, 2.639] | 177.8 | 151.2 | 80.22 | ok |
| terrio-cog (P) | 69.75 | 0.883 [0.879, 0.890] | 1.614 [1.584, 1.621] | 1.500 [1.490, 1.510] | 129.8 | 119.3 | 29.35 | ok |
| cogzilla-cog (P) | 227.90 | 2.882 [2.869, 2.905] | 5.246 [5.140, 5.295] | 4.886 [4.857, 4.910] | 239.6 | 266.5 | 205.63 | ok |

### stores_256 · First 256 proxy stores · 4 CPUs

WorldPop · Djibouti · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | vs skarve-cog | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve | 57.29 | — | 1.507 [1.418, 1.750] | 1.359 [1.312, 1.602] | 123.5 | 147.3 | 14.89 | ok |
| exact-feature | 144.06 | 2.488 [2.175, 2.582] | 3.757 [3.662, 3.811] | 3.401 [3.376, 3.434] | 144.3 | 134.6 | 84.21 | ok |
| exact-raster | 99.11 | 1.741 [1.477, 1.820] | 2.585 [2.533, 2.683] | 2.351 [2.325, 2.395] | 154.8 | 160.6 | 84.45 | ok |
| gdal-feature | 125.34 | 2.179 [1.899, 2.288] | 3.284 [3.168, 3.351] | 2.970 [2.931, 3.025] | 125.8 | 140.0 | 80.50 | ok |
| gdal-raster | 116.10 | 2.030 [1.756, 2.242] | 3.046 [2.977, 3.216] | 2.759 [2.719, 2.824] | 240.0 | 180.6 | 80.45 | ok |
| terrio | 53.10 | 0.929 [0.870, 1.015] | 1.398 [1.329, 1.552] | 1.298 [1.206, 1.395] | 130.3 | 141.2 | 29.46 | ok |
| cogzilla | 253.51 | 4.403 [3.821, 4.543] | 6.645 [6.480, 6.724] | 6.012 [5.947, 6.100] | 253.8 | 276.0 | 205.27 | ok |
| skarve-skv (P) | 38.11 | 0.663 [0.571, 0.705] | — | 0.909 [0.892, 0.928] | 76.0 | 38.0 | 15.00 | ok |
| skarve-cog (P) | 42.25 | 0.736 [0.624, 0.762] | 1.100 [1.077, 1.121] | — | 79.0 | 48.9 | 14.90 | ok |
| exact-feature-cog (P) | 120.41 | 2.102 [1.798, 2.179] | 3.146 [3.073, 3.186] | 2.849 [2.814, 2.904] | 126.5 | 114.0 | 84.49 | ok |
| exact-raster-cog (P) | 88.35 | 1.543 [1.329, 1.612] | 2.315 [2.246, 2.326] | 2.096 [2.061, 2.129] | 123.5 | 128.7 | 84.31 | ok |
| gdal-feature-cog (P) | 96.92 | 1.688 [1.480, 1.738] | 2.545 [2.462, 2.590] | 2.301 [2.269, 2.345] | 103.5 | 112.4 | 80.16 | ok |
| gdal-raster-cog (P) | 96.98 | 1.699 [1.477, 1.738] | 2.538 [2.472, 2.576] | 2.314 [2.266, 2.359] | 182.9 | 152.4 | 80.32 | ok |
| terrio-cog (P) | 40.53 | 0.700 [0.643, 0.713] | 1.052 [1.015, 1.095] | 0.953 [0.928, 1.018] | 133.0 | 132.3 | 29.38 | ok |
| cogzilla-cog (P) | 226.03 | 3.914 [3.351, 4.052] | 5.868 [5.748, 6.015] | 5.339 [5.317, 5.369] | 237.4 | 268.3 | 205.35 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 244.45 | 8.50 | skarve | 13 | 12 | 22.88 |
| skarve-skv | 244.45 | 8.50 | terrio | 17 | none | -25.49 |
| skarve-cog | 136.07 | 8.46 | skarve | 10 | 7 | 81.70 |
| skarve-cog | 136.07 | 8.46 | terrio | 13 | 12 | 33.32 |
| exact-feature-cog | 136.07 | 8.46 | skarve | no finite | none | -937.37 |
| exact-feature-cog | 136.07 | 8.46 | terrio | no finite | none | -985.74 |
| exact-feature-cog | 136.07 | 8.46 | exact-feature | 6 | 6 | 166.28 |
| exact-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -518.70 |
| exact-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -567.08 |
| exact-raster-cog | 136.07 | 8.46 | exact-raster | 13 | 13 | 9.07 |
| gdal-feature-cog | 136.07 | 8.46 | skarve | no finite | none | -633.47 |
| gdal-feature-cog | 136.07 | 8.46 | terrio | no finite | none | -681.85 |
| gdal-feature-cog | 136.07 | 8.46 | gdal-feature | 5 | 5 | 228.67 |
| gdal-raster-cog | 136.07 | 8.46 | skarve | no finite | none | -635.18 |
| gdal-raster-cog | 136.07 | 8.46 | terrio | no finite | none | -683.56 |
| gdal-raster-cog | 136.07 | 8.46 | gdal-raster | 8 | 8 | 127.40 |
| terrio-cog | 136.07 | 8.46 | skarve | 9 | 7 | 101.05 |
| terrio-cog | 136.07 | 8.46 | terrio | 11 | 10 | 52.68 |
| cogzilla-cog | 136.07 | 8.46 | skarve | no finite | none | -2,304.47 |
| cogzilla-cog | 136.07 | 8.46 | terrio | no finite | none | -2,352.85 |
| cogzilla-cog | 136.07 | 8.46 | cogzilla | 5 | 5 | 225.64 |

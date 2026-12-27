# Established suite and Belgian applications

[Report](../COMPETITIVE_RESULTS.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/export/cells.csv) · [Paired records](../data/export/pairs.csv) · [Preprocessing](../data/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

Compute and process are two clocks on the same calls. The established suite has its own validation protocol and measures one index build per shard. The [artifact review](../data/actions/52056694846.json) retains the original identifiers.

### How to read the matched storage experiment

These settings apply **only to the two layout jobs**. The first row uses the default SKV settings. The 128d1 and 128r20 rows reproduce the established per-band and grouped file recipes at the warm file-call boundary. See [settings](../layouts.py).

| Engine ID | Edge px | Predictor | Layout | Band group | Work MiB |
| --- | --- | --- | --- | --- | --- |
| skarve-skv | 256 | none | band | 4 | 64 |
| skarve-skv-128 | 128 | none | band | 4 | 64 |
| skarve-skv-64 | 64 | none | band | 4 | 64 |
| skarve-skv-256d | 256 | byte_delta_v1 | band | 4 | 64 |
| skarve-skv-128d | 128 | byte_delta_v1 | band | 4 | 64 |
| skarve-skv-128d1 | 128 | byte_delta_v1 | band | 1 | 128 |
| skarve-skv-128d20 | 128 | byte_delta_v1 | band | 20 | 128 |
| skarve-skv-128r20 | 128 | byte_delta_v1 | row_group_v1 | 20 | 128 |
| skarve-skv-64r20 | 64 | byte_delta_v1 | row_group_v1 | 20 | 128 |

## Brussels population replications · [gha-52065660922-160988561621](https://github.com/FlorentCf/skarve/actions/runs/52065660922/job/160988561621)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • AMD EPYC 9V45 96-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/9e992a88af9bd98fc1ca34d75ec9b5d5d1e9bf0d)

### brussels_1_three · Brussels · 3 km radius · 1 band · 4 CPUs

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.84 | — | 1.017 [0.975, 1.087] | 4.1 | 51.8 | ok |
| skarve-skv (P) | 3.82 | 0.983 [0.920, 1.026] | — | 4.1 | 51.2 | ok |
| exact-feature | 4.19 | 1.088 [0.959, 1.149] | 1.088 [1.006, 1.216] | 5.9 | 98.2 | ok |
| exact-raster | 14.57 | 3.859 [3.721, 4.022] | 3.872 [3.774, 3.995] | 46.9 | 121.4 | ok |
| gdal-feature | 4.41 | 1.130 [1.067, 1.216] | 1.166 [1.100, 1.234] | 6.0 | 97.1 | ok |
| gdal-raster | 46.33 | 11.985 [11.816, 12.900] | 12.695 [11.675, 13.171] | 133.5 | 174.9 | ok |
| terrio | 2.75 | 0.704 [0.647, 0.788] | 0.720 [0.686, 0.794] | 6.3 | 71.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 184.83 | 10.66 | skarve | 7573 | none | -183.79 |
| skarve-skv | 184.83 | 10.66 | terrio | no finite | none | -197.81 |

### brussels_1_three · Brussels · 3 km radius · 1 band · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.74 | — | 1.008 [0.935, 1.104] | 3.7 | 52.0 | ok |
| skarve-skv (P) | 3.70 | 0.992 [0.906, 1.070] | — | 3.7 | 51.7 | ok |
| exact-feature | 5.11 | 1.375 [1.220, 1.561] | 1.346 [1.230, 1.518] | 5.1 | 95.0 | ok |
| exact-raster | 34.84 | 9.450 [9.195, 10.320] | 9.398 [8.948, 10.479] | 34.8 | 143.1 | ok |
| gdal-feature | 5.08 | 1.338 [1.220, 1.429] | 1.357 [1.183, 1.447] | 5.1 | 95.1 | ok |
| gdal-raster | 80.61 | 21.781 [21.135, 23.156] | 21.472 [20.515, 23.672] | 80.5 | 213.6 | ok |
| terrio | 3.64 | 0.981 [0.947, 1.037] | 0.985 [0.927, 1.052] | 3.6 | 70.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 316.14 | 10.66 | skarve | 10097 | none | -312.79 |
| skarve-skv | 316.14 | 10.66 | terrio | no finite | none | -314.68 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.45 | — | 0.658 [0.630, 0.760] | 43.6 | 70.2 | ok |
| skarve-skv (P) | 21.94 | 1.519 [1.316, 1.587] | — | 60.8 | 56.3 | ok |
| exact-feature | 22.75 | 1.529 [1.463, 1.751] | 1.081 [0.925, 1.273] | 55.6 | 119.9 | ok |
| exact-raster | 245.84 | 17.357 [16.293, 18.409] | 11.240 [10.884, 12.437] | 921.3 | 584.6 | ok |
| gdal-feature | 24.24 | 1.692 [1.594, 1.941] | 1.151 [1.030, 1.336] | 55.3 | 119.0 | ok |
| gdal-raster | 563.59 | 39.244 [37.969, 41.452] | 25.759 [24.613, 29.161] | 1,934.8 | 198.8 | ok |
| terrio | 20.49 | 1.433 [1.364, 1.534] | 0.954 [0.883, 1.090] | 61.6 | 91.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,316.81 | 212.66 | skarve | no finite | none | -3,404.50 |
| skarve-skv | 3,316.81 | 212.66 | terrio | no finite | none | -3,324.55 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 39.10 | — | 0.887 [0.865, 0.908] | 39.1 | 67.7 | ok |
| skarve-skv (P) | 44.11 | 1.128 [1.102, 1.156] | — | 43.9 | 54.2 | ok |
| exact-feature | 46.32 | 1.181 [1.164, 1.201] | 1.046 [1.038, 1.065] | 46.3 | 116.6 | ok |
| exact-raster | 686.96 | 17.525 [17.340, 17.724] | 15.610 [15.474, 15.742] | 686.9 | 710.3 | ok |
| gdal-feature | 40.39 | 1.046 [1.019, 1.054] | 0.916 [0.904, 0.938] | 40.3 | 115.8 | ok |
| gdal-raster | 789.73 | 20.267 [19.925, 20.485] | 17.942 [17.705, 18.139] | 789.7 | 329.2 | ok |
| terrio | 47.65 | 1.220 [1.204, 1.231] | 1.077 [1.063, 1.098] | 47.4 | 90.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,294.64 | 212.66 | skarve | no finite | none | -6,357.06 |
| skarve-skv | 6,294.64 | 212.66 | gdal-feature | no finite | none | -6,338.23 |

### brussels_1_thirty · Brussels · 30 km radius · 1 band · 4 CPUs

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.09 | — | 1.077 [1.038, 1.119] | 8.4 | 54.3 | ok |
| skarve-skv (P) | 7.55 | 0.929 [0.894, 0.964] | — | 7.9 | 51.4 | ok |
| exact-feature | 12.01 | 1.504 [1.419, 1.527] | 1.603 [1.550, 1.666] | 18.8 | 109.5 | ok |
| exact-raster | 18.77 | 2.325 [2.301, 2.395] | 2.501 [2.470, 2.615] | 50.8 | 122.8 | ok |
| gdal-feature | 10.01 | 1.252 [1.209, 1.330] | 1.345 [1.299, 1.418] | 17.1 | 113.2 | ok |
| gdal-raster | 42.89 | 5.410 [5.154, 5.641] | 5.858 [5.586, 5.902] | 122.5 | 182.8 | ok |
| terrio | 7.81 | 0.964 [0.944, 0.981] | 1.029 [1.009, 1.073] | 14.6 | 80.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 184.83 | 10.66 | skarve | 339 | none | -177.27 |
| skarve-skv | 184.83 | 10.66 | terrio | 718 | none | -181.22 |

### brussels_1_thirty · Brussels · 30 km radius · 1 band · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 7.83 | — | 1.062 [1.036, 1.087] | 7.8 | 54.3 | ok |
| skarve-skv (P) | 7.45 | 0.942 [0.920, 0.966] | — | 7.4 | 51.9 | ok |
| exact-feature | 16.39 | 2.102 [2.068, 2.122] | 2.225 [2.144, 2.248] | 16.4 | 101.3 | ok |
| exact-raster | 50.84 | 6.481 [6.386, 6.620] | 6.814 [6.684, 6.999] | 50.8 | 145.4 | ok |
| gdal-feature | 17.76 | 2.290 [2.221, 2.339] | 2.433 [2.356, 2.462] | 17.7 | 103.4 | ok |
| gdal-raster | 81.74 | 10.358 [9.216, 10.565] | 11.037 [9.432, 11.228] | 81.7 | 217.9 | ok |
| terrio | 10.96 | 1.381 [1.368, 1.470] | 1.500 [1.451, 1.545] | 10.9 | 83.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 316.14 | 10.66 | skarve | 826 | none | -303.41 |
| skarve-skv | 316.14 | 10.66 | terrio | 91 | none | -268.39 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.78 | — | 0.607 [0.563, 0.649] | 118.6 | 70.8 | ok |
| skarve-skv (P) | 57.12 | 1.647 [1.542, 1.776] | — | 176.3 | 61.4 | ok |
| exact-feature | 97.69 | 2.979 [2.846, 3.054] | 1.778 [1.704, 1.927] | 260.2 | 209.1 | ok |
| exact-raster | 283.95 | 8.529 [8.254, 8.621] | 5.032 [4.851, 5.592] | 961.6 | 585.8 | ok |
| gdal-feature | 93.20 | 2.769 [2.697, 2.851] | 1.636 [1.591, 1.786] | 244.3 | 187.4 | ok |
| gdal-raster | 647.69 | 19.268 [18.543, 19.481] | 11.342 [10.703, 12.857] | 2,020.5 | 202.9 | ok |
| terrio | 59.56 | 1.758 [1.681, 1.829] | 1.058 [0.960, 1.119] | 188.2 | 222.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,316.81 | 212.66 | skarve | no finite | none | -3,587.91 |
| skarve-skv | 3,316.81 | 212.66 | terrio | 1358 | none | -3,265.93 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 105.64 | — | 0.884 [0.820, 0.915] | 105.6 | 67.4 | ok |
| skarve-skv (P) | 119.46 | 1.131 [1.093, 1.219] | — | 119.4 | 54.3 | ok |
| exact-feature | 177.79 | 1.679 [1.664, 1.734] | 1.490 [1.422, 1.546] | 177.7 | 209.0 | ok |
| exact-raster | 734.45 | 7.015 [6.835, 7.150] | 6.127 [5.998, 6.323] | 734.4 | 713.6 | ok |
| gdal-feature | 202.78 | 1.917 [1.903, 1.993] | 1.704 [1.635, 1.781] | 202.7 | 181.2 | ok |
| gdal-raster | 864.31 | 8.168 [8.111, 8.382] | 7.230 [6.655, 7.482] | 863.9 | 327.1 | ok |
| terrio | 157.10 | 1.490 [1.460, 1.561] | 1.315 [1.246, 1.364] | 157.0 | 159.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,294.64 | 212.66 | skarve | no finite | none | -6,510.23 |
| skarve-skv | 6,294.64 | 212.66 | terrio | 168 | none | -5,825.68 |

### brussels_1_stores · Brussels · 256 overlapping 3 km zones · 1 band · 4 CPUs

WorldPop · Belgium · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 7.44 | — | 0.926 [0.877, 0.948] | 14.9 | 61.2 | ok |
| skarve-skv (P) | 8.23 | 1.080 [1.055, 1.140] | — | 15.9 | 59.0 | ok |
| exact-feature | 47.00 | 6.194 [6.135, 6.441] | 5.787 [5.564, 5.987] | 47.9 | 100.3 | ok |
| exact-raster | 51.98 | 6.983 [6.855, 7.123] | 6.334 [6.177, 6.629] | 84.8 | 123.0 | ok |
| gdal-feature | 39.54 | 5.267 [5.127, 5.452] | 4.806 [4.651, 5.018] | 41.2 | 99.8 | ok |
| gdal-raster | 69.03 | 9.326 [9.127, 9.912] | 8.608 [8.168, 8.843] | 150.0 | 201.6 | ok |
| terrio | 12.52 | 1.683 [1.581, 1.745] | 1.511 [1.467, 1.646] | 42.1 | 81.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 184.83 | 10.66 | skarve | no finite | none | -194.84 |
| skarve-skv | 184.83 | 10.66 | terrio | 44 | none | -128.09 |

### brussels_1_stores · Brussels · 256 overlapping 3 km zones · 1 band · 1 CPU

WorldPop · Belgium · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 11.48 | — | 0.882 [0.876, 0.906] | 11.4 | 55.3 | ok |
| skarve-skv (P) | 12.86 | 1.133 [1.104, 1.142] | — | 12.8 | 53.8 | ok |
| exact-feature | 42.66 | 3.683 [3.629, 3.754] | 3.267 [3.172, 3.348] | 42.5 | 96.1 | ok |
| exact-raster | 69.78 | 6.139 [5.909, 6.253] | 5.398 [5.239, 5.590] | 69.7 | 146.4 | ok |
| gdal-feature | 33.42 | 2.914 [2.821, 2.992] | 2.576 [2.507, 2.674] | 33.4 | 96.2 | ok |
| gdal-raster | 85.79 | 7.475 [7.383, 7.606] | 6.690 [6.415, 6.828] | 85.8 | 224.5 | ok |
| terrio | 24.74 | 2.160 [2.123, 2.196] | 1.920 [1.875, 1.948] | 24.7 | 76.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 316.14 | 10.66 | skarve | no finite | none | -335.58 |
| skarve-skv | 316.14 | 10.66 | terrio | 27 | none | -161.10 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 35.65 | — | 0.594 [0.588, 0.615] | 121.9 | 76.8 | ok |
| skarve-skv (P) | 59.92 | 1.683 [1.626, 1.700] | — | 208.9 | 63.1 | ok |
| exact-feature | 218.40 | 6.064 [5.980, 6.194] | 3.675 [3.553, 3.698] | 234.0 | 143.2 | ok |
| exact-raster | 362.59 | 10.178 [9.863, 10.342] | 6.083 [6.025, 6.232] | 1,025.7 | 589.6 | ok |
| gdal-feature | 210.08 | 5.873 [5.735, 5.983] | 3.479 [3.454, 3.574] | 240.3 | 129.3 | ok |
| gdal-raster | 1,095.08 | 30.540 [29.844, 31.194] | 18.329 [17.896, 18.661] | 2,424.2 | 203.2 | ok |
| terrio | 47.98 | 1.329 [1.276, 1.378] | 0.803 [0.765, 0.818] | 164.1 | 121.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,316.81 | 212.66 | skarve | no finite | none | -3,628.78 |
| skarve-skv | 3,316.81 | 212.66 | terrio | no finite | none | -3,476.22 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 71.27 | — | 0.670 [0.653, 0.680] | 71.2 | 74.1 | ok |
| skarve-skv (P) | 106.25 | 1.491 [1.470, 1.532] | — | 106.2 | 60.9 | ok |
| exact-feature | 179.96 | 2.540 [2.454, 2.583] | 1.691 [1.658, 1.724] | 179.7 | 118.2 | ok |
| exact-raster | 739.63 | 10.551 [10.161, 10.621] | 6.962 [6.867, 7.090] | 739.5 | 739.4 | ok |
| gdal-feature | 130.80 | 1.837 [1.797, 1.865] | 1.232 [1.216, 1.242] | 130.7 | 116.1 | ok |
| gdal-raster | 1,346.09 | 18.902 [18.548, 19.318] | 12.728 [12.220, 12.939] | 1,345.9 | 331.1 | ok |
| terrio | 125.49 | 1.773 [1.712, 1.806] | 1.170 [1.131, 1.205] | 125.4 | 107.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,294.64 | 212.66 | skarve | no finite | none | -6,788.44 |
| skarve-skv | 6,294.64 | 212.66 | terrio | 328 | none | -6,084.73 |

## Brussels population replications · [gha-52065660922-160988561865](https://github.com/FlorentCf/skarve/actions/runs/52065660922/job/160988561865)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/9e992a88af9bd98fc1ca34d75ec9b5d5d1e9bf0d)

### brussels_1_three · Brussels · 3 km radius · 1 band · 4 CPUs

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.75 | — | 0.972 [0.965, 1.017] | 4.0 | 51.8 | ok |
| skarve-skv (P) | 3.84 | 1.029 [0.983, 1.036] | — | 4.1 | 51.1 | ok |
| exact-feature | 4.05 | 1.047 [1.002, 1.160] | 1.014 [0.989, 1.118] | 6.1 | 97.7 | ok |
| exact-raster | 15.81 | 4.226 [4.074, 4.311] | 4.109 [4.067, 4.263] | 52.4 | 121.2 | ok |
| gdal-feature | 4.07 | 1.066 [1.025, 1.182] | 1.085 [1.007, 1.154] | 6.1 | 96.8 | ok |
| gdal-raster | 53.11 | 13.967 [12.835, 14.347] | 13.901 [12.926, 14.048] | 152.7 | 174.9 | ok |
| terrio | 2.63 | 0.701 [0.657, 0.793] | 0.693 [0.643, 0.771] | 6.5 | 71.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 171.63 | 10.66 | skarve | no finite | none | -172.50 |
| skarve-skv | 171.63 | 10.66 | terrio | no finite | none | -186.72 |

### brussels_1_three · Brussels · 3 km radius · 1 band · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.75 | — | 0.980 [0.933, 1.019] | 3.7 | 51.9 | ok |
| skarve-skv (P) | 3.77 | 1.021 [0.982, 1.072] | — | 3.7 | 51.3 | ok |
| exact-feature | 5.47 | 1.470 [1.395, 1.532] | 1.434 [1.362, 1.483] | 5.4 | 95.0 | ok |
| exact-raster | 39.07 | 10.629 [10.393, 12.529] | 10.723 [10.178, 11.951] | 39.0 | 143.9 | ok |
| gdal-feature | 5.56 | 1.496 [1.386, 1.539] | 1.450 [1.389, 1.520] | 5.6 | 95.0 | ok |
| gdal-raster | 76.90 | 20.773 [20.203, 21.001] | 20.277 [19.300, 21.012] | 76.8 | 213.4 | ok |
| terrio | 3.91 | 1.033 [0.996, 1.109] | 1.003 [0.962, 1.087] | 3.9 | 70.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 326.51 | 10.66 | skarve | no finite | none | -327.60 |
| skarve-skv | 326.51 | 10.66 | terrio | 2420 | none | -325.59 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 16.23 | — | 0.657 [0.648, 0.706] | 51.2 | 69.9 | ok |
| skarve-skv (P) | 24.31 | 1.522 [1.417, 1.544] | — | 71.2 | 56.1 | ok |
| exact-feature | 24.94 | 1.546 [1.449, 1.673] | 1.025 [0.946, 1.110] | 66.0 | 119.5 | ok |
| exact-raster | 306.07 | 18.821 [18.041, 19.362] | 12.596 [12.201, 12.723] | 1,151.7 | 584.1 | ok |
| gdal-feature | 25.71 | 1.571 [1.444, 1.741] | 1.100 [0.994, 1.161] | 65.4 | 119.1 | ok |
| gdal-raster | 727.39 | 44.078 [42.953, 45.404] | 29.691 [28.957, 30.360] | 2,262.1 | 198.7 | ok |
| terrio | 22.79 | 1.388 [1.358, 1.421] | 0.929 [0.912, 0.967] | 77.4 | 91.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,847.11 | 212.66 | skarve | no finite | none | -2,948.82 |
| skarve-skv | 2,847.11 | 212.66 | terrio | no finite | none | -2,866.42 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 44.70 | — | 0.909 [0.838, 0.932] | 44.6 | 67.6 | ok |
| skarve-skv (P) | 48.44 | 1.101 [1.073, 1.194] | — | 48.4 | 55.0 | ok |
| exact-feature | 54.34 | 1.228 [1.202, 1.246] | 1.116 [1.032, 1.138] | 54.3 | 116.5 | ok |
| exact-raster | 815.70 | 18.228 [16.233, 18.754] | 15.356 [14.937, 16.958] | 815.6 | 733.9 | ok |
| gdal-feature | 48.60 | 1.086 [1.076, 1.121] | 0.995 [0.924, 1.005] | 48.5 | 116.1 | ok |
| gdal-raster | 935.76 | 21.184 [20.719, 21.700] | 19.126 [18.229, 19.443] | 935.7 | 328.0 | ok |
| terrio | 55.10 | 1.252 [1.219, 1.281] | 1.122 [1.058, 1.144] | 55.1 | 90.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,278.41 | 212.66 | skarve | no finite | none | -6,351.22 |
| skarve-skv | 6,278.41 | 212.66 | gdal-feature | 40603 | none | -6,296.32 |

### brussels_1_thirty · Brussels · 30 km radius · 1 band · 4 CPUs

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.57 | — | 1.025 [0.987, 1.035] | 8.8 | 54.0 | ok |
| skarve-skv (P) | 8.42 | 0.975 [0.966, 1.013] | — | 8.7 | 51.3 | ok |
| exact-feature | 13.85 | 1.595 [1.560, 1.669] | 1.644 [1.562, 1.689] | 22.4 | 109.1 | ok |
| exact-raster | 22.16 | 2.585 [2.518, 2.670] | 2.634 [2.605, 2.664] | 58.8 | 122.6 | ok |
| gdal-feature | 12.15 | 1.414 [1.364, 1.475] | 1.439 [1.395, 1.515] | 20.7 | 113.5 | ok |
| gdal-raster | 51.68 | 6.058 [5.869, 6.204] | 6.139 [6.020, 6.277] | 143.0 | 183.3 | ok |
| terrio | 8.64 | 1.007 [0.962, 1.035] | 1.008 [0.988, 1.068] | 17.2 | 81.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 171.63 | 10.66 | skarve | 1108 | none | -169.57 |
| skarve-skv | 171.63 | 10.66 | terrio | 763 | none | -169.62 |

### brussels_1_thirty · Brussels · 30 km radius · 1 band · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.36 | — | 0.982 [0.962, 1.009] | 8.3 | 54.7 | ok |
| skarve-skv (P) | 8.40 | 1.018 [0.991, 1.040] | — | 8.4 | 51.9 | ok |
| exact-feature | 18.88 | 2.285 [2.226, 2.297] | 2.243 [2.188, 2.281] | 18.8 | 101.0 | ok |
| exact-raster | 54.63 | 6.573 [6.458, 6.653] | 6.428 [6.343, 6.546] | 54.5 | 145.3 | ok |
| gdal-feature | 19.39 | 2.365 [2.295, 2.391] | 2.305 [2.236, 2.393] | 19.3 | 103.6 | ok |
| gdal-raster | 83.38 | 9.985 [9.749, 10.326] | 9.842 [9.495, 10.208] | 83.3 | 217.1 | ok |
| terrio | 12.72 | 1.532 [1.493, 1.542] | 1.505 [1.466, 1.548] | 12.6 | 82.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 326.51 | 10.66 | skarve | no finite | none | -328.12 |
| skarve-skv | 326.51 | 10.66 | terrio | 76 | none | -271.48 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.96 | — | 0.609 [0.593, 0.625] | 146.3 | 70.5 | ok |
| skarve-skv (P) | 67.35 | 1.643 [1.600, 1.686] | — | 212.1 | 61.1 | ok |
| exact-feature | 124.33 | 3.043 [2.997, 3.074] | 1.847 [1.801, 1.909] | 313.9 | 209.0 | ok |
| exact-raster | 354.02 | 8.629 [8.549, 8.807] | 5.244 [5.210, 5.406] | 1,198.5 | 585.6 | ok |
| gdal-feature | 110.84 | 2.720 [2.656, 2.779] | 1.644 [1.611, 1.722] | 299.6 | 188.1 | ok |
| gdal-raster | 830.08 | 20.535 [20.108, 20.994] | 12.430 [12.246, 12.917] | 2,370.2 | 203.1 | ok |
| terrio | 77.07 | 1.867 [1.820, 2.011] | 1.137 [1.102, 1.200] | 247.9 | 214.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,847.11 | 212.66 | skarve | no finite | none | -3,189.83 |
| skarve-skv | 2,847.11 | 212.66 | terrio | 293 | none | -2,714.31 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 120.91 | — | 0.836 [0.829, 0.842] | 120.9 | 67.6 | ok |
| skarve-skv (P) | 144.76 | 1.196 [1.188, 1.206] | — | 144.7 | 54.4 | ok |
| exact-feature | 221.96 | 1.836 [1.823, 1.868] | 1.530 [1.516, 1.578] | 221.5 | 208.8 | ok |
| exact-raster | 864.46 | 7.135 [7.100, 7.183] | 5.963 [5.923, 5.995] | 864.4 | 713.4 | ok |
| gdal-feature | 234.64 | 1.934 [1.922, 1.949] | 1.619 [1.598, 1.630] | 234.6 | 180.3 | ok |
| gdal-raster | 1,045.49 | 8.616 [8.552, 8.729] | 7.181 [7.094, 7.343] | 1,045.2 | 327.4 | ok |
| terrio | 186.74 | 1.539 [1.497, 1.554] | 1.285 [1.254, 1.298] | 186.7 | 159.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,278.41 | 212.66 | skarve | no finite | none | -6,606.28 |
| skarve-skv | 6,278.41 | 212.66 | terrio | 150 | none | -5,773.31 |

### brussels_1_stores · Brussels · 256 overlapping 3 km zones · 1 band · 4 CPUs

WorldPop · Belgium · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.22 | — | 0.933 [0.908, 0.965] | 18.3 | 61.0 | ok |
| skarve-skv (P) | 9.73 | 1.072 [1.036, 1.101] | — | 20.7 | 59.2 | ok |
| exact-feature | 62.25 | 6.956 [6.703, 7.087] | 6.432 [6.322, 6.579] | 62.8 | 100.1 | ok |
| exact-raster | 64.50 | 6.996 [6.909, 7.309] | 6.598 [6.285, 6.762] | 102.0 | 122.8 | ok |
| gdal-feature | 53.50 | 5.826 [5.688, 6.009] | 5.466 [5.208, 5.546] | 53.3 | 99.6 | ok |
| gdal-raster | 85.35 | 9.338 [9.051, 9.629] | 8.731 [8.242, 8.956] | 178.3 | 176.7 | ok |
| terrio | 15.61 | 1.735 [1.679, 1.774] | 1.600 [1.549, 1.651] | 52.1 | 81.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 171.63 | 10.66 | skarve | no finite | none | -180.91 |
| skarve-skv | 171.63 | 10.66 | terrio | 30 | none | -96.21 |

### brussels_1_stores · Brussels · 256 overlapping 3 km zones · 1 band · 1 CPU

WorldPop · Belgium · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.22 | — | 0.870 [0.853, 0.880] | 13.2 | 55.2 | ok |
| skarve-skv (P) | 15.31 | 1.149 [1.137, 1.173] | — | 15.3 | 54.2 | ok |
| exact-feature | 57.86 | 4.370 [4.208, 4.411] | 3.789 [3.724, 3.825] | 57.9 | 96.4 | ok |
| exact-raster | 86.98 | 6.527 [6.500, 6.779] | 5.707 [5.624, 5.775] | 86.8 | 145.8 | ok |
| gdal-feature | 44.51 | 3.349 [3.255, 3.396] | 2.914 [2.866, 2.929] | 44.5 | 96.0 | ok |
| gdal-raster | 103.83 | 7.797 [7.645, 8.236] | 6.812 [6.587, 6.900] | 103.8 | 224.5 | ok |
| terrio | 30.70 | 2.323 [2.256, 2.388] | 2.022 [1.966, 2.052] | 30.7 | 76.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 326.51 | 10.66 | skarve | no finite | none | -352.78 |
| skarve-skv | 326.51 | 10.66 | terrio | 22 | none | -125.22 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.34 | — | 0.620 [0.611, 0.626] | 157.9 | 76.4 | ok |
| skarve-skv (P) | 73.08 | 1.614 [1.596, 1.635] | — | 260.3 | 62.1 | ok |
| exact-feature | 315.99 | 7.002 [6.903, 7.066] | 4.301 [4.251, 4.362] | 324.5 | 143.5 | ok |
| exact-raster | 434.54 | 9.628 [9.531, 9.706] | 5.944 [5.925, 5.987] | 1,179.7 | 589.9 | ok |
| gdal-feature | 290.94 | 6.416 [6.334, 6.475] | 3.975 [3.935, 3.998] | 330.4 | 133.0 | ok |
| gdal-raster | 1,464.61 | 32.287 [32.042, 32.411] | 19.971 [19.849, 20.128] | 2,988.7 | 226.7 | ok |
| terrio | 62.45 | 1.374 [1.361, 1.402] | 0.854 [0.841, 0.871] | 220.8 | 122.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,847.11 | 212.66 | skarve | no finite | none | -3,212.73 |
| skarve-skv | 2,847.11 | 212.66 | terrio | no finite | none | -2,978.48 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 86.72 | — | 0.655 [0.648, 0.658] | 86.6 | 76.6 | ok |
| skarve-skv (P) | 132.81 | 1.526 [1.520, 1.543] | — | 132.8 | 58.8 | ok |
| exact-feature | 253.72 | 2.938 [2.911, 2.949] | 1.915 [1.904, 1.930] | 253.6 | 117.6 | ok |
| exact-raster | 899.72 | 10.397 [10.304, 10.788] | 6.776 [6.750, 7.098] | 899.6 | 739.6 | ok |
| gdal-feature | 164.94 | 1.904 [1.896, 1.911] | 1.242 [1.235, 1.255] | 164.9 | 116.2 | ok |
| gdal-raster | 1,741.63 | 20.203 [19.758, 20.307] | 13.154 [12.885, 13.307] | 1,741.5 | 330.5 | ok |
| terrio | 140.10 | 1.618 [1.605, 1.636] | 1.055 [1.045, 1.078] | 140.0 | 107.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,278.41 | 212.66 | skarve | no finite | none | -6,875.42 |
| skarve-skv | 6,278.41 | 212.66 | terrio | 862 | none | -6,177.69 |

## Matched Belgian SKV layouts · [gha-52069524111-161000896351](https://github.com/FlorentCf/skarve/actions/runs/52069524111/job/161000896351)

AMD EPYC 9V45 96-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/d35df98f9996a5df644981bee97b50d00390bbb7)

### brussels_20_three · Brussels · 3 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 14.96 | — | 0.655 [0.587, 0.795] | 44.3 | 71.5 | ok |
| skarve-skv (P) | 23.45 | 1.526 [1.257, 1.704] | — | 65.4 | 56.1 | ok |
| skarve-skv-128 (P) | 7.52 | 0.476 [0.400, 0.524] | 0.322 [0.287, 0.355] | 19.6 | 52.0 | ok |
| skarve-skv-64 (P) | 3.67 | 0.252 [0.204, 0.262] | 0.162 [0.154, 0.170] | 7.9 | 51.4 | ok |
| skarve-skv-256d (P) | 17.15 | 1.158 [0.918, 1.288] | 0.792 [0.665, 0.826] | 45.0 | 56.6 | ok |
| skarve-skv-128d (P) | 4.68 | 0.322 [0.268, 0.335] | 0.201 [0.193, 0.236] | 11.0 | 52.8 | ok |
| skarve-skv-128d1 (P) | 4.95 | 0.335 [0.276, 0.345] | 0.211 [0.200, 0.231] | 11.7 | 52.6 | ok |
| skarve-skv-128d20 (P) | 4.85 | 0.326 [0.270, 0.344] | 0.202 [0.198, 0.226] | 11.2 | 52.7 | ok |
| skarve-skv-128r20 (P) | 36.89 | 2.464 [2.074, 2.668] | 1.589 [1.559, 1.829] | 117.1 | 61.7 | ok |
| skarve-skv-64r20 (P) | 11.15 | 0.757 [0.620, 0.785] | 0.476 [0.468, 0.537] | 32.2 | 53.7 | ok |
| terrio | 20.49 | 1.366 [1.167, 1.518] | 0.889 [0.822, 0.971] | 66.3 | 91.7 | ok |
| exact-feature | 25.30 | 1.629 [1.562, 1.843] | 1.116 [1.008, 1.254] | 60.4 | 122.4 | ok |
| gdal-feature | 26.07 | 1.736 [1.521, 1.851] | 1.121 [1.085, 1.210] | 57.1 | 119.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,456.86 | 212.66 | skarve | no finite | none | -3,550.36 |
| skarve-skv | 3,456.86 | 212.66 | terrio | no finite | none | -3,485.64 |
| skarve-skv-128 | 3,299.80 | 213.26 | skarve | 444 | none | -3,190.41 |
| skarve-skv-128 | 3,299.80 | 213.26 | terrio | 255 | none | -3,125.69 |
| skarve-skv-64 | 3,258.39 | 217.44 | skarve | 289 | none | -3,103.03 |
| skarve-skv-64 | 3,258.39 | 217.44 | terrio | 194 | none | -3,038.32 |
| skarve-skv-256d | 3,012.62 | 181.91 | skarve | no finite | none | -3,036.23 |
| skarve-skv-256d | 3,012.62 | 181.91 | terrio | 903 | none | -2,971.51 |
| skarve-skv-128d | 2,856.01 | 183.23 | skarve | 278 | none | -2,715.15 |
| skarve-skv-128d | 2,856.01 | 183.23 | terrio | 181 | none | -2,650.43 |
| skarve-skv-128d1 | 2,741.65 | 183.23 | skarve | 275 | none | -2,602.02 |
| skarve-skv-128d1 | 2,741.65 | 183.23 | terrio | 177 | none | -2,537.31 |
| skarve-skv-128d20 | 3,072.34 | 183.23 | skarve | 305 | none | -2,931.49 |
| skarve-skv-128d20 | 3,072.34 | 183.23 | terrio | 197 | none | -2,866.77 |
| skarve-skv-128r20 | 3,849.02 | 170.22 | skarve | no finite | none | -4,134.79 |
| skarve-skv-128r20 | 3,849.02 | 170.22 | terrio | no finite | none | -4,070.08 |
| skarve-skv-64r20 | 4,053.65 | 175.07 | skarve | 1065 | none | -3,996.81 |
| skarve-skv-64r20 | 4,053.65 | 175.07 | terrio | 435 | none | -3,932.10 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 34.44 | — | 0.642 [0.599, 0.699] | 121.2 | 71.1 | ok |
| skarve-skv (P) | 53.41 | 1.557 [1.430, 1.668] | — | 165.9 | 61.0 | ok |
| skarve-skv-128 (P) | 35.91 | 1.039 [1.025, 1.065] | 0.667 [0.625, 0.701] | 116.5 | 56.0 | ok |
| skarve-skv-64 (P) | 33.81 | 0.982 [0.968, 1.017] | 0.624 [0.598, 0.665] | 99.0 | 54.6 | ok |
| skarve-skv-256d (P) | 35.63 | 1.040 [1.019, 1.066] | 0.666 [0.628, 0.717] | 111.3 | 61.7 | ok |
| skarve-skv-128d (P) | 21.18 | 0.619 [0.605, 0.639] | 0.407 [0.379, 0.477] | 71.9 | 56.4 | ok |
| skarve-skv-128d1 (P) | 23.23 | 0.675 [0.658, 0.704] | 0.438 [0.406, 0.518] | 77.1 | 55.9 | ok |
| skarve-skv-128d20 (P) | 20.82 | 0.603 [0.594, 0.611] | 0.391 [0.365, 0.395] | 70.3 | 57.5 | ok |
| skarve-skv-128r20 (P) | 65.88 | 1.913 [1.871, 2.162] | 1.245 [1.153, 1.418] | 231.1 | 66.2 | ok |
| skarve-skv-64r20 (P) | 28.91 | 0.839 [0.815, 0.859] | 0.525 [0.503, 0.579] | 88.1 | 56.5 | ok |
| terrio | 63.97 | 1.856 [1.765, 1.891] | 1.136 [1.111, 1.247] | 192.9 | 193.3 | ok |
| exact-feature | 106.56 | 3.075 [3.018, 3.142] | 1.970 [1.854, 2.068] | 278.3 | 209.6 | ok |
| gdal-feature | 97.12 | 2.810 [2.738, 2.863] | 1.790 [1.687, 1.922] | 254.7 | 187.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,456.86 | 212.66 | skarve | no finite | none | -3,698.69 |
| skarve-skv | 3,456.86 | 212.66 | terrio | 328 | none | -3,325.00 |
| skarve-skv-128 | 3,299.80 | 213.26 | skarve | no finite | none | -3,313.96 |
| skarve-skv-128 | 3,299.80 | 213.26 | terrio | 118 | none | -2,940.26 |
| skarve-skv-64 | 3,258.39 | 217.44 | skarve | 5147 | none | -3,254.90 |
| skarve-skv-64 | 3,258.39 | 217.44 | terrio | 109 | none | -2,881.21 |
| skarve-skv-256d | 3,012.62 | 181.91 | skarve | no finite | none | -3,025.33 |
| skarve-skv-256d | 3,012.62 | 181.91 | terrio | 107 | none | -2,651.63 |
| skarve-skv-128d | 2,856.01 | 183.23 | skarve | 216 | none | -2,695.73 |
| skarve-skv-128d | 2,856.01 | 183.23 | terrio | 67 | none | -2,322.04 |
| skarve-skv-128d1 | 2,741.65 | 183.23 | skarve | 245 | none | -2,598.66 |
| skarve-skv-128d1 | 2,741.65 | 183.23 | terrio | 68 | none | -2,224.97 |
| skarve-skv-128d20 | 3,072.34 | 183.23 | skarve | 226 | none | -2,892.44 |
| skarve-skv-128d20 | 3,072.34 | 183.23 | terrio | 72 | none | -2,518.75 |
| skarve-skv-128r20 | 3,849.02 | 170.22 | skarve | no finite | none | -4,278.60 |
| skarve-skv-128r20 | 3,849.02 | 170.22 | terrio | no finite | none | -3,904.91 |
| skarve-skv-64r20 | 4,053.65 | 175.07 | skarve | 733 | none | -3,980.35 |
| skarve-skv-64r20 | 4,053.65 | 175.07 | terrio | 116 | none | -3,606.66 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 38.76 | — | 0.595 [0.576, 0.611] | 130.7 | 75.9 | ok |
| skarve-skv (P) | 65.11 | 1.680 [1.637, 1.735] | — | 225.6 | 62.7 | ok |
| skarve-skv-128 (P) | 40.96 | 1.053 [1.033, 1.074] | 0.627 [0.614, 0.647] | 140.3 | 59.7 | ok |
| skarve-skv-64 (P) | 33.21 | 0.860 [0.852, 0.881] | 0.510 [0.495, 0.526] | 109.6 | 60.1 | ok |
| skarve-skv-256d (P) | 54.91 | 1.445 [1.372, 1.463] | 0.846 [0.807, 0.863] | 185.3 | 63.0 | ok |
| skarve-skv-128d (P) | 33.77 | 0.881 [0.854, 0.894] | 0.522 [0.505, 0.527] | 112.1 | 60.9 | ok |
| skarve-skv-128d1 (P) | 34.35 | 0.893 [0.876, 0.911] | 0.531 [0.512, 0.545] | 114.1 | 60.8 | ok |
| skarve-skv-128d20 (P) | 33.45 | 0.862 [0.848, 0.888] | 0.513 [0.501, 0.522] | 109.9 | 61.8 | ok |
| skarve-skv-128r20 (P) | 95.22 | 2.444 [2.428, 2.485] | 1.476 [1.399, 1.489] | 350.2 | 68.6 | ok |
| skarve-skv-64r20 (P) | 40.46 | 1.050 [1.025, 1.061] | 0.625 [0.607, 0.639] | 139.0 | 60.2 | ok |
| terrio | 51.63 | 1.329 [1.308, 1.367] | 0.792 [0.760, 0.812] | 176.2 | 117.4 | ok |
| exact-feature | 237.21 | 6.144 [6.053, 6.216] | 3.657 [3.582, 3.733] | 254.4 | 136.3 | ok |
| gdal-feature | 224.85 | 5.794 [5.656, 5.891] | 3.431 [3.382, 3.490] | 256.6 | 127.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,456.86 | 212.66 | skarve | no finite | none | -3,803.10 |
| skarve-skv | 3,456.86 | 212.66 | terrio | no finite | none | -3,635.19 |
| skarve-skv-128 | 3,299.80 | 213.26 | skarve | no finite | none | -3,328.11 |
| skarve-skv-128 | 3,299.80 | 213.26 | terrio | 310 | none | -3,160.21 |
| skarve-skv-64 | 3,258.39 | 217.44 | skarve | 587 | none | -3,188.81 |
| skarve-skv-64 | 3,258.39 | 217.44 | terrio | 177 | none | -3,020.90 |
| skarve-skv-256d | 3,012.62 | 181.91 | skarve | no finite | none | -3,221.07 |
| skarve-skv-256d | 3,012.62 | 181.91 | terrio | no finite | none | -3,053.16 |
| skarve-skv-128d | 2,856.01 | 183.23 | skarve | 573 | none | -2,793.77 |
| skarve-skv-128d | 2,856.01 | 183.23 | terrio | 160 | none | -2,625.87 |
| skarve-skv-128d1 | 2,741.65 | 183.23 | skarve | 622 | none | -2,688.21 |
| skarve-skv-128d1 | 2,741.65 | 183.23 | terrio | 159 | none | -2,520.30 |
| skarve-skv-128d20 | 3,072.34 | 183.23 | skarve | 580 | none | -3,003.61 |
| skarve-skv-128d20 | 3,072.34 | 183.23 | terrio | 170 | none | -2,835.70 |
| skarve-skv-128r20 | 3,849.02 | 170.22 | skarve | no finite | none | -4,585.41 |
| skarve-skv-128r20 | 3,849.02 | 170.22 | terrio | no finite | none | -4,417.51 |
| skarve-skv-64r20 | 4,053.65 | 175.07 | skarve | no finite | none | -4,077.25 |
| skarve-skv-64r20 | 4,053.65 | 175.07 | terrio | 364 | none | -3,909.35 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.90 | — | 0.935 [0.814, 0.997] | 40.9 | 67.7 | ok |
| skarve-skv (P) | 42.73 | 1.069 [1.003, 1.229] | — | 42.7 | 53.9 | ok |
| skarve-skv-128 (P) | 13.36 | 0.328 [0.321, 0.337] | 0.323 [0.275, 0.327] | 13.3 | 51.9 | ok |
| skarve-skv-64 (P) | 5.60 | 0.137 [0.136, 0.143] | 0.135 [0.111, 0.138] | 5.6 | 51.1 | ok |
| skarve-skv-256d (P) | 23.04 | 0.565 [0.559, 0.576] | 0.540 [0.458, 0.576] | 23.0 | 54.3 | ok |
| skarve-skv-128d (P) | 8.17 | 0.204 [0.196, 0.210] | 0.193 [0.168, 0.198] | 8.1 | 51.7 | ok |
| skarve-skv-128d1 (P) | 8.45 | 0.212 [0.204, 0.215] | 0.202 [0.173, 0.205] | 8.4 | 52.0 | ok |
| skarve-skv-128d20 (P) | 8.18 | 0.199 [0.197, 0.208] | 0.190 [0.167, 0.197] | 8.1 | 52.2 | ok |
| skarve-skv-128r20 (P) | 41.64 | 1.037 [1.010, 1.047] | 0.974 [0.847, 1.034] | 41.6 | 53.2 | ok |
| skarve-skv-64r20 (P) | 12.46 | 0.304 [0.302, 0.316] | 0.296 [0.252, 0.304] | 12.4 | 52.1 | ok |
| terrio | 50.18 | 1.230 [1.207, 1.276] | 1.187 [1.030, 1.219] | 50.2 | 90.0 | ok |
| exact-feature | 48.79 | 1.198 [1.169, 1.245] | 1.122 [1.012, 1.178] | 48.8 | 116.5 | ok |
| gdal-feature | 42.33 | 1.045 [1.020, 1.074] | 0.996 [0.867, 1.028] | 42.3 | 115.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,416.55 | 212.66 | skarve | no finite | none | -6,471.76 |
| skarve-skv | 6,416.55 | 212.66 | gdal-feature | no finite | none | -6,446.78 |
| skarve-skv-128 | 6,211.53 | 213.26 | skarve | 226 | none | -5,859.03 |
| skarve-skv-128 | 6,211.53 | 213.26 | gdal-feature | 215 | none | -5,834.06 |
| skarve-skv-64 | 5,493.72 | 217.44 | skarve | 156 | none | -5,039.32 |
| skarve-skv-64 | 5,493.72 | 217.44 | gdal-feature | 150 | none | -5,014.35 |
| skarve-skv-256d | 5,306.78 | 181.91 | skarve | 298 | none | -5,080.16 |
| skarve-skv-256d | 5,306.78 | 181.91 | gdal-feature | 276 | none | -5,055.18 |
| skarve-skv-128d | 5,079.60 | 183.23 | skarve | 156 | none | -4,659.87 |
| skarve-skv-128d | 5,079.60 | 183.23 | gdal-feature | 149 | none | -4,634.89 |
| skarve-skv-128d1 | 4,964.71 | 183.23 | skarve | 154 | none | -4,548.36 |
| skarve-skv-128d1 | 4,964.71 | 183.23 | gdal-feature | 147 | none | -4,523.38 |
| skarve-skv-128d20 | 5,484.12 | 183.23 | skarve | 168 | none | -5,063.12 |
| skarve-skv-128d20 | 5,484.12 | 183.23 | gdal-feature | 161 | none | -5,038.14 |
| skarve-skv-128r20 | 6,195.45 | 170.22 | skarve | no finite | none | -6,211.25 |
| skarve-skv-128r20 | 6,195.45 | 170.22 | gdal-feature | 8902 | none | -6,186.27 |
| skarve-skv-64r20 | 6,456.63 | 175.07 | skarve | 228 | none | -6,091.70 |
| skarve-skv-64r20 | 6,456.63 | 175.07 | gdal-feature | 217 | none | -6,066.73 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 110.07 | — | 0.876 [0.868, 0.934] | 110.0 | 67.0 | ok |
| skarve-skv (P) | 124.51 | 1.142 [1.071, 1.153] | — | 124.5 | 53.1 | ok |
| skarve-skv-128 (P) | 91.66 | 0.835 [0.820, 0.839] | 0.735 [0.724, 0.758] | 91.6 | 52.3 | ok |
| skarve-skv-64 (P) | 84.47 | 0.766 [0.762, 0.770] | 0.681 [0.665, 0.717] | 84.4 | 51.9 | ok |
| skarve-skv-256d (P) | 70.06 | 0.637 [0.626, 0.641] | 0.562 [0.553, 0.584] | 70.0 | 53.5 | ok |
| skarve-skv-128d (P) | 56.18 | 0.510 [0.503, 0.511] | 0.449 [0.442, 0.467] | 56.1 | 52.8 | ok |
| skarve-skv-128d1 (P) | 58.75 | 0.535 [0.522, 0.540] | 0.473 [0.463, 0.485] | 58.7 | 53.9 | ok |
| skarve-skv-128d20 (P) | 55.91 | 0.507 [0.500, 0.511] | 0.445 [0.439, 0.468] | 55.8 | 55.2 | ok |
| skarve-skv-128r20 (P) | 170.97 | 1.552 [1.530, 1.586] | 1.379 [1.349, 1.419] | 170.9 | 55.2 | ok |
| skarve-skv-64r20 (P) | 71.39 | 0.648 [0.643, 0.655] | 0.573 [0.563, 0.594] | 71.4 | 52.1 | ok |
| terrio | 169.98 | 1.547 [1.474, 1.563] | 1.346 [1.315, 1.400] | 169.9 | 159.3 | ok |
| exact-feature | 188.97 | 1.707 [1.676, 1.771] | 1.516 [1.489, 1.616] | 188.9 | 208.8 | ok |
| gdal-feature | 212.29 | 1.931 [1.892, 1.942] | 1.697 [1.681, 1.754] | 212.3 | 181.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,416.55 | 212.66 | skarve | no finite | none | -6,604.28 |
| skarve-skv | 6,416.55 | 212.66 | terrio | 142 | none | -5,819.55 |
| skarve-skv-128 | 6,211.53 | 213.26 | skarve | 338 | none | -5,963.53 |
| skarve-skv-128 | 6,211.53 | 213.26 | terrio | 80 | none | -5,178.80 |
| skarve-skv-64 | 5,493.72 | 217.44 | skarve | 215 | none | -5,187.44 |
| skarve-skv-64 | 5,493.72 | 217.44 | terrio | 65 | none | -4,402.70 |
| skarve-skv-256d | 5,306.78 | 181.91 | skarve | 133 | none | -4,782.22 |
| skarve-skv-256d | 5,306.78 | 181.91 | terrio | 54 | none | -3,997.49 |
| skarve-skv-128d | 5,079.60 | 183.23 | skarve | 95 | none | -4,367.72 |
| skarve-skv-128d | 5,079.60 | 183.23 | terrio | 45 | none | -3,582.99 |
| skarve-skv-128d1 | 4,964.71 | 183.23 | skarve | 97 | none | -4,288.57 |
| skarve-skv-128d1 | 4,964.71 | 183.23 | terrio | 45 | none | -3,503.83 |
| skarve-skv-128d20 | 5,484.12 | 183.23 | skarve | 102 | none | -4,769.55 |
| skarve-skv-128d20 | 5,484.12 | 183.23 | terrio | 49 | none | -3,984.82 |
| skarve-skv-128r20 | 6,195.45 | 170.22 | skarve | no finite | none | -6,988.99 |
| skarve-skv-128r20 | 6,195.45 | 170.22 | terrio | no finite | none | -6,204.26 |
| skarve-skv-64r20 | 6,456.63 | 175.07 | skarve | 167 | none | -5,944.15 |
| skarve-skv-64r20 | 6,456.63 | 175.07 | terrio | 66 | none | -5,159.42 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 76.79 | — | 0.664 [0.657, 0.679] | 76.8 | 76.5 | ok |
| skarve-skv (P) | 114.99 | 1.506 [1.472, 1.523] | — | 114.9 | 58.5 | ok |
| skarve-skv-128 (P) | 115.10 | 1.505 [1.481, 1.539] | 1.003 [0.994, 1.020] | 115.0 | 57.1 | ok |
| skarve-skv-64 (P) | 79.39 | 1.046 [1.017, 1.052] | 0.693 [0.687, 0.703] | 79.3 | 58.2 | ok |
| skarve-skv-256d (P) | 75.66 | 0.996 [0.977, 1.014] | 0.662 [0.654, 0.672] | 75.7 | 59.3 | ok |
| skarve-skv-128d (P) | 80.15 | 1.046 [1.034, 1.071] | 0.700 [0.690, 0.711] | 80.1 | 58.4 | ok |
| skarve-skv-128d1 (P) | 82.75 | 1.080 [1.063, 1.107] | 0.722 [0.716, 0.729] | 82.7 | 58.0 | ok |
| skarve-skv-128d20 (P) | 80.55 | 1.052 [1.027, 1.081] | 0.697 [0.690, 0.717] | 80.5 | 59.4 | ok |
| skarve-skv-128r20 (P) | 191.27 | 2.494 [2.445, 2.516] | 1.661 [1.639, 1.668] | 191.2 | 60.6 | ok |
| skarve-skv-64r20 (P) | 71.73 | 0.941 [0.924, 0.955] | 0.627 [0.616, 0.635] | 71.6 | 58.4 | ok |
| terrio | 132.13 | 1.747 [1.703, 1.767] | 1.168 [1.141, 1.175] | 132.0 | 107.8 | ok |
| exact-feature | 193.18 | 2.519 [2.499, 2.558] | 1.677 [1.664, 1.701] | 193.1 | 117.6 | ok |
| gdal-feature | 141.04 | 1.841 [1.799, 1.870] | 1.226 [1.212, 1.241] | 141.0 | 116.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,416.55 | 212.66 | skarve | no finite | none | -6,913.53 |
| skarve-skv | 6,416.55 | 212.66 | terrio | 375 | none | -6,176.82 |
| skarve-skv-128 | 6,211.53 | 213.26 | skarve | no finite | none | -6,717.65 |
| skarve-skv-128 | 6,211.53 | 213.26 | terrio | 365 | none | -5,980.94 |
| skarve-skv-64 | 5,493.72 | 217.44 | skarve | no finite | none | -5,533.22 |
| skarve-skv-64 | 5,493.72 | 217.44 | terrio | 105 | none | -4,796.51 |
| skarve-skv-256d | 5,306.78 | 181.91 | skarve | 4723 | none | -5,301.67 |
| skarve-skv-256d | 5,306.78 | 181.91 | terrio | 94 | none | -4,564.96 |
| skarve-skv-128d | 5,079.60 | 183.23 | skarve | no finite | none | -5,134.57 |
| skarve-skv-128d | 5,079.60 | 183.23 | terrio | 98 | none | -4,397.86 |
| skarve-skv-128d1 | 4,964.71 | 183.23 | skarve | no finite | none | -5,046.88 |
| skarve-skv-128d1 | 4,964.71 | 183.23 | terrio | 101 | none | -4,310.17 |
| skarve-skv-128d20 | 5,484.12 | 183.23 | skarve | no finite | none | -5,537.33 |
| skarve-skv-128d20 | 5,484.12 | 183.23 | terrio | 107 | none | -4,800.62 |
| skarve-skv-128r20 | 6,195.45 | 170.22 | skarve | no finite | none | -7,670.24 |
| skarve-skv-128r20 | 6,195.45 | 170.22 | terrio | no finite | none | -6,933.53 |
| skarve-skv-64r20 | 6,456.63 | 175.07 | skarve | 1276 | none | -6,395.78 |
| skarve-skv-64r20 | 6,456.63 | 175.07 | terrio | 107 | none | -5,659.08 |

## Matched Belgian SKV layouts · [gha-52069524111-161000896700](https://github.com/FlorentCf/skarve/actions/runs/52069524111/job/161000896700)

Intel(R) Xeon(R) 6975P-C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/d35df98f9996a5df644981bee97b50d00390bbb7)

### brussels_20_three · Brussels · 3 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 15.49 | — | 0.641 [0.623, 0.678] | 49.4 | 70.3 | ok |
| skarve-skv (P) | 24.18 | 1.559 [1.475, 1.606] | — | 71.5 | 56.2 | ok |
| skarve-skv-128 (P) | 6.88 | 0.442 [0.426, 0.459] | 0.287 [0.278, 0.289] | 19.7 | 52.1 | ok |
| skarve-skv-64 (P) | 3.51 | 0.227 [0.215, 0.235] | 0.146 [0.142, 0.148] | 7.8 | 51.3 | ok |
| skarve-skv-256d (P) | 18.33 | 1.148 [1.066, 1.227] | 0.743 [0.706, 0.777] | 50.6 | 56.9 | ok |
| skarve-skv-128d (P) | 5.07 | 0.325 [0.306, 0.337] | 0.208 [0.201, 0.214] | 12.6 | 52.8 | ok |
| skarve-skv-128d1 (P) | 4.99 | 0.318 [0.303, 0.325] | 0.204 [0.194, 0.212] | 12.6 | 52.5 | ok |
| skarve-skv-128d20 (P) | 5.20 | 0.327 [0.314, 0.348] | 0.212 [0.201, 0.220] | 12.8 | 52.7 | ok |
| skarve-skv-128r20 (P) | 42.24 | 2.771 [2.622, 2.930] | 1.744 [1.701, 1.833] | 137.8 | 61.6 | ok |
| skarve-skv-64r20 (P) | 12.81 | 0.811 [0.783, 0.875] | 0.531 [0.501, 0.546] | 38.1 | 53.8 | ok |
| terrio | 22.74 | 1.503 [1.368, 1.555] | 0.950 [0.886, 0.983] | 74.9 | 91.5 | ok |
| exact-feature | 25.58 | 1.633 [1.567, 1.694] | 1.056 [0.998, 1.082] | 65.6 | 119.7 | ok |
| gdal-feature | 27.24 | 1.775 [1.623, 1.857] | 1.136 [1.061, 1.178] | 64.2 | 119.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,839.75 | 212.66 | skarve | no finite | none | -2,952.80 |
| skarve-skv | 2,839.75 | 212.66 | terrio | no finite | none | -2,858.82 |
| skarve-skv-128 | 2,663.76 | 213.26 | skarve | 310 | none | -2,549.74 |
| skarve-skv-128 | 2,663.76 | 213.26 | terrio | 168 | none | -2,455.76 |
| skarve-skv-64 | 2,472.24 | 217.44 | skarve | 207 | none | -2,314.09 |
| skarve-skv-64 | 2,472.24 | 217.44 | terrio | 129 | none | -2,220.11 |
| skarve-skv-256d | 2,513.17 | 181.91 | skarve | no finite | none | -2,542.26 |
| skarve-skv-256d | 2,513.17 | 181.91 | terrio | 571 | none | -2,448.28 |
| skarve-skv-128d | 2,345.11 | 183.23 | skarve | 226 | none | -2,206.63 |
| skarve-skv-128d | 2,345.11 | 183.23 | terrio | 133 | none | -2,112.65 |
| skarve-skv-128d1 | 2,414.85 | 183.23 | skarve | 231 | none | -2,275.17 |
| skarve-skv-128d1 | 2,414.85 | 183.23 | terrio | 137 | none | -2,181.19 |
| skarve-skv-128d20 | 2,491.30 | 183.23 | skarve | 243 | none | -2,353.97 |
| skarve-skv-128d20 | 2,491.30 | 183.23 | terrio | 143 | none | -2,260.00 |
| skarve-skv-128r20 | 3,591.36 | 170.22 | skarve | no finite | none | -3,946.28 |
| skarve-skv-128r20 | 3,591.36 | 170.22 | terrio | no finite | none | -3,852.30 |
| skarve-skv-64r20 | 3,661.69 | 175.07 | skarve | 1366 | none | -3,625.02 |
| skarve-skv-64r20 | 3,661.69 | 175.07 | terrio | 369 | none | -3,531.04 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 40.89 | — | 0.625 [0.611, 0.749] | 145.8 | 70.5 | ok |
| skarve-skv (P) | 66.45 | 1.600 [1.335, 1.636] | — | 206.3 | 61.0 | ok |
| skarve-skv-128 (P) | 40.27 | 0.982 [0.945, 0.996] | 0.609 [0.591, 0.732] | 139.0 | 55.9 | ok |
| skarve-skv-64 (P) | 37.28 | 0.905 [0.893, 0.947] | 0.568 [0.544, 0.672] | 111.9 | 54.5 | ok |
| skarve-skv-256d (P) | 47.98 | 1.167 [1.130, 1.179] | 0.727 [0.684, 0.765] | 142.7 | 61.8 | ok |
| skarve-skv-128d (P) | 27.37 | 0.675 [0.651, 0.686] | 0.419 [0.409, 0.509] | 94.3 | 56.4 | ok |
| skarve-skv-128d1 (P) | 26.67 | 0.652 [0.637, 0.679] | 0.406 [0.390, 0.485] | 94.3 | 55.8 | ok |
| skarve-skv-128d20 (P) | 28.62 | 0.696 [0.677, 0.715] | 0.429 [0.409, 0.524] | 94.4 | 57.5 | ok |
| skarve-skv-128r20 (P) | 82.09 | 2.015 [1.967, 2.050] | 1.248 [1.202, 1.527] | 280.5 | 64.3 | ok |
| skarve-skv-64r20 (P) | 35.80 | 0.876 [0.836, 0.918] | 0.536 [0.511, 0.688] | 111.3 | 56.1 | ok |
| terrio | 75.14 | 1.838 [1.798, 1.868] | 1.134 [1.064, 1.397] | 246.3 | 195.6 | ok |
| exact-feature | 124.63 | 3.008 [2.964, 3.109] | 1.878 [1.812, 2.243] | 316.2 | 208.8 | ok |
| gdal-feature | 111.09 | 2.709 [2.678, 2.799] | 1.710 [1.641, 2.029] | 296.8 | 187.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,839.75 | 212.66 | skarve | no finite | none | -3,137.03 |
| skarve-skv | 2,839.75 | 212.66 | terrio | 327 | none | -2,688.90 |
| skarve-skv-128 | 2,663.76 | 213.26 | skarve | 4314 | none | -2,651.40 |
| skarve-skv-128 | 2,663.76 | 213.26 | terrio | 77 | none | -2,203.27 |
| skarve-skv-64 | 2,472.24 | 217.44 | skarve | 685 | none | -2,424.82 |
| skarve-skv-64 | 2,472.24 | 217.44 | terrio | 66 | none | -1,976.69 |
| skarve-skv-256d | 2,513.17 | 181.91 | skarve | no finite | none | -2,592.61 |
| skarve-skv-256d | 2,513.17 | 181.91 | terrio | 93 | none | -2,144.48 |
| skarve-skv-128d | 2,345.11 | 183.23 | skarve | 174 | none | -2,170.82 |
| skarve-skv-128d | 2,345.11 | 183.23 | terrio | 50 | none | -1,722.70 |
| skarve-skv-128d1 | 2,414.85 | 183.23 | skarve | 170 | none | -2,231.14 |
| skarve-skv-128d1 | 2,414.85 | 183.23 | terrio | 50 | none | -1,783.01 |
| skarve-skv-128d20 | 2,491.30 | 183.23 | skarve | 203 | none | -2,328.01 |
| skarve-skv-128d20 | 2,491.30 | 183.23 | terrio | 54 | none | -1,879.88 |
| skarve-skv-128r20 | 3,591.36 | 170.22 | skarve | no finite | none | -4,134.70 |
| skarve-skv-128r20 | 3,591.36 | 170.22 | terrio | no finite | none | -3,686.57 |
| skarve-skv-64r20 | 3,661.69 | 175.07 | skarve | 720 | none | -3,595.03 |
| skarve-skv-64r20 | 3,661.69 | 175.07 | terrio | 94 | none | -3,146.90 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.47 | — | 0.613 [0.604, 0.621] | 158.7 | 76.5 | ok |
| skarve-skv (P) | 74.15 | 1.632 [1.610, 1.655] | — | 261.4 | 62.5 | ok |
| skarve-skv-128 (P) | 49.96 | 1.089 [1.073, 1.121] | 0.667 [0.651, 0.687] | 172.6 | 60.1 | ok |
| skarve-skv-64 (P) | 38.98 | 0.858 [0.843, 0.869] | 0.524 [0.516, 0.539] | 130.2 | 59.3 | ok |
| skarve-skv-256d (P) | 63.60 | 1.396 [1.350, 1.428] | 0.850 [0.825, 0.870] | 216.7 | 63.4 | ok |
| skarve-skv-128d (P) | 42.32 | 0.930 [0.925, 0.946] | 0.569 [0.560, 0.581] | 144.5 | 60.9 | ok |
| skarve-skv-128d1 (P) | 41.69 | 0.917 [0.904, 0.934] | 0.561 [0.549, 0.578] | 142.7 | 60.4 | ok |
| skarve-skv-128d20 (P) | 43.40 | 0.954 [0.934, 0.968] | 0.583 [0.573, 0.590] | 145.1 | 61.4 | ok |
| skarve-skv-128r20 (P) | 114.03 | 2.512 [2.468, 2.529] | 1.531 [1.513, 1.555] | 425.9 | 69.6 | ok |
| skarve-skv-64r20 (P) | 49.45 | 1.089 [1.080, 1.106] | 0.667 [0.652, 0.678] | 173.0 | 61.0 | ok |
| terrio | 61.56 | 1.357 [1.333, 1.385] | 0.828 [0.818, 0.852] | 216.5 | 121.3 | ok |
| exact-feature | 317.06 | 7.011 [6.924, 7.114] | 4.296 [4.190, 4.354] | 327.2 | 132.6 | ok |
| gdal-feature | 292.85 | 6.426 [6.382, 6.468] | 3.909 [3.883, 4.018] | 331.6 | 131.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,839.75 | 212.66 | skarve | no finite | none | -3,217.51 |
| skarve-skv | 2,839.75 | 212.66 | terrio | no finite | none | -3,005.14 |
| skarve-skv-128 | 2,663.76 | 213.26 | skarve | no finite | none | -2,723.48 |
| skarve-skv-128 | 2,663.76 | 213.26 | terrio | 230 | none | -2,511.11 |
| skarve-skv-64 | 2,472.24 | 217.44 | skarve | 381 | none | -2,388.22 |
| skarve-skv-64 | 2,472.24 | 217.44 | terrio | 110 | none | -2,175.85 |
| skarve-skv-256d | 2,513.17 | 181.91 | skarve | no finite | none | -2,742.61 |
| skarve-skv-256d | 2,513.17 | 181.91 | terrio | no finite | none | -2,530.24 |
| skarve-skv-128d | 2,345.11 | 183.23 | skarve | 745 | none | -2,305.31 |
| skarve-skv-128d | 2,345.11 | 183.23 | terrio | 122 | none | -2,092.94 |
| skarve-skv-128d1 | 2,414.85 | 183.23 | skarve | 639 | none | -2,367.66 |
| skarve-skv-128d1 | 2,414.85 | 183.23 | terrio | 122 | none | -2,155.28 |
| skarve-skv-128d20 | 2,491.30 | 183.23 | skarve | 1204 | none | -2,463.55 |
| skarve-skv-128d20 | 2,491.30 | 183.23 | terrio | 138 | none | -2,251.18 |
| skarve-skv-128r20 | 3,591.36 | 170.22 | skarve | no finite | none | -4,483.22 |
| skarve-skv-128r20 | 3,591.36 | 170.22 | terrio | no finite | none | -4,270.85 |
| skarve-skv-64r20 | 3,661.69 | 175.07 | skarve | no finite | none | -3,715.55 |
| skarve-skv-64r20 | 3,661.69 | 175.07 | terrio | 303 | none | -3,503.18 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 42.80 | — | 0.891 [0.886, 0.914] | 42.8 | 67.5 | ok |
| skarve-skv (P) | 47.98 | 1.122 [1.095, 1.129] | — | 48.0 | 55.2 | ok |
| skarve-skv-128 (P) | 14.11 | 0.328 [0.322, 0.332] | 0.293 [0.292, 0.295] | 14.1 | 51.6 | ok |
| skarve-skv-64 (P) | 5.27 | 0.123 [0.121, 0.125] | 0.110 [0.108, 0.111] | 5.2 | 51.5 | ok |
| skarve-skv-256d (P) | 28.46 | 0.665 [0.650, 0.681] | 0.589 [0.586, 0.607] | 28.5 | 54.4 | ok |
| skarve-skv-128d (P) | 8.75 | 0.202 [0.200, 0.206] | 0.182 [0.179, 0.185] | 8.7 | 52.3 | ok |
| skarve-skv-128d1 (P) | 8.89 | 0.208 [0.205, 0.211] | 0.186 [0.184, 0.187] | 8.9 | 51.5 | ok |
| skarve-skv-128d20 (P) | 8.84 | 0.205 [0.202, 0.209] | 0.183 [0.181, 0.186] | 8.8 | 51.8 | ok |
| skarve-skv-128r20 (P) | 47.59 | 1.106 [1.093, 1.128] | 0.992 [0.985, 1.004] | 47.6 | 56.7 | ok |
| skarve-skv-64r20 (P) | 13.40 | 0.311 [0.303, 0.316] | 0.278 [0.276, 0.280] | 13.4 | 51.5 | ok |
| terrio | 52.88 | 1.236 [1.226, 1.258] | 1.104 [1.100, 1.119] | 52.9 | 90.2 | ok |
| exact-feature | 52.48 | 1.221 [1.206, 1.235] | 1.090 [1.080, 1.122] | 52.4 | 116.4 | ok |
| gdal-feature | 47.18 | 1.096 [1.088, 1.112] | 0.982 [0.974, 0.989] | 47.0 | 116.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,273.34 | 212.66 | skarve | no finite | none | -6,338.53 |
| skarve-skv | 6,273.34 | 212.66 | gdal-feature | no finite | none | -6,283.51 |
| skarve-skv-128 | 5,931.16 | 213.26 | skarve | 207 | none | -5,555.62 |
| skarve-skv-128 | 5,931.16 | 213.26 | gdal-feature | 180 | none | -5,500.61 |
| skarve-skv-64 | 5,030.98 | 217.44 | skarve | 135 | none | -4,540.86 |
| skarve-skv-64 | 5,030.98 | 217.44 | gdal-feature | 121 | none | -4,485.84 |
| skarve-skv-256d | 5,369.74 | 181.91 | skarve | 375 | none | -5,182.64 |
| skarve-skv-256d | 5,369.74 | 181.91 | gdal-feature | 287 | none | -5,127.62 |
| skarve-skv-128d | 5,020.81 | 183.23 | skarve | 148 | none | -4,575.69 |
| skarve-skv-128d | 5,020.81 | 183.23 | gdal-feature | 131 | none | -4,520.67 |
| skarve-skv-128d1 | 4,993.76 | 183.23 | skarve | 148 | none | -4,551.26 |
| skarve-skv-128d1 | 4,993.76 | 183.23 | gdal-feature | 131 | none | -4,496.25 |
| skarve-skv-128d20 | 5,419.05 | 183.23 | skarve | 160 | none | -4,975.00 |
| skarve-skv-128d20 | 5,419.05 | 183.23 | gdal-feature | 142 | none | -4,919.98 |
| skarve-skv-128r20 | 6,590.43 | 170.22 | skarve | no finite | none | -6,651.28 |
| skarve-skv-128r20 | 6,590.43 | 170.22 | gdal-feature | no finite | none | -6,596.27 |
| skarve-skv-64r20 | 6,736.06 | 175.07 | skarve | 230 | none | -6,350.94 |
| skarve-skv-64r20 | 6,736.06 | 175.07 | gdal-feature | 200 | none | -6,295.92 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 120.85 | — | 0.835 [0.826, 0.847] | 120.8 | 67.3 | ok |
| skarve-skv (P) | 144.60 | 1.198 [1.181, 1.211] | — | 144.5 | 54.4 | ok |
| skarve-skv-128 (P) | 103.14 | 0.855 [0.851, 0.860] | 0.714 [0.706, 0.727] | 103.1 | 52.8 | ok |
| skarve-skv-64 (P) | 85.09 | 0.708 [0.702, 0.716] | 0.594 [0.582, 0.599] | 85.0 | 52.0 | ok |
| skarve-skv-256d (P) | 90.06 | 0.745 [0.739, 0.750] | 0.625 [0.614, 0.629] | 90.0 | 53.4 | ok |
| skarve-skv-128d (P) | 65.73 | 0.543 [0.541, 0.550] | 0.455 [0.450, 0.461] | 65.7 | 54.3 | ok |
| skarve-skv-128d1 (P) | 67.01 | 0.554 [0.551, 0.567] | 0.469 [0.456, 0.474] | 67.0 | 52.1 | ok |
| skarve-skv-128d20 (P) | 66.30 | 0.550 [0.546, 0.553] | 0.459 [0.454, 0.463] | 66.3 | 53.6 | ok |
| skarve-skv-128r20 (P) | 202.00 | 1.671 [1.664, 1.675] | 1.394 [1.374, 1.413] | 201.9 | 54.4 | ok |
| skarve-skv-64r20 (P) | 81.92 | 0.679 [0.677, 0.682] | 0.566 [0.559, 0.574] | 81.9 | 52.3 | ok |
| terrio | 183.83 | 1.521 [1.483, 1.533] | 1.260 [1.246, 1.288] | 183.8 | 159.5 | ok |
| exact-feature | 222.25 | 1.835 [1.815, 1.910] | 1.538 [1.508, 1.609] | 222.2 | 208.8 | ok |
| gdal-feature | 234.84 | 1.943 [1.932, 1.959] | 1.628 [1.608, 1.642] | 234.8 | 180.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,273.34 | 212.66 | skarve | no finite | none | -6,582.65 |
| skarve-skv | 6,273.34 | 212.66 | terrio | 160 | none | -5,777.11 |
| skarve-skv-128 | 5,931.16 | 213.26 | skarve | 335 | none | -5,704.79 |
| skarve-skv-128 | 5,931.16 | 213.26 | terrio | 74 | none | -4,899.24 |
| skarve-skv-64 | 5,030.98 | 217.44 | skarve | 141 | none | -4,571.36 |
| skarve-skv-64 | 5,030.98 | 217.44 | terrio | 51 | none | -3,765.81 |
| skarve-skv-256d | 5,369.74 | 181.91 | skarve | 175 | none | -4,969.22 |
| skarve-skv-256d | 5,369.74 | 181.91 | terrio | 58 | none | -4,163.67 |
| skarve-skv-128d | 5,020.81 | 183.23 | skarve | 92 | none | -4,305.22 |
| skarve-skv-128d | 5,020.81 | 183.23 | terrio | 43 | none | -3,499.68 |
| skarve-skv-128d1 | 4,993.76 | 183.23 | skarve | 93 | none | -4,302.53 |
| skarve-skv-128d1 | 4,993.76 | 183.23 | terrio | 43 | none | -3,496.98 |
| skarve-skv-128d20 | 5,419.05 | 183.23 | skarve | 100 | none | -4,710.02 |
| skarve-skv-128d20 | 5,419.05 | 183.23 | terrio | 47 | none | -3,904.48 |
| skarve-skv-128r20 | 6,590.43 | 170.22 | skarve | no finite | none | -7,644.98 |
| skarve-skv-128r20 | 6,590.43 | 170.22 | terrio | no finite | none | -6,839.43 |
| skarve-skv-64r20 | 6,736.06 | 175.07 | skarve | 174 | none | -6,230.25 |
| skarve-skv-64r20 | 6,736.06 | 175.07 | terrio | 67 | none | -5,424.71 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 86.21 | — | 0.652 [0.646, 0.665] | 86.2 | 78.2 | ok |
| skarve-skv (P) | 132.31 | 1.533 [1.503, 1.548] | — | 132.2 | 60.6 | ok |
| skarve-skv-128 (P) | 131.09 | 1.518 [1.504, 1.532] | 0.994 [0.989, 1.003] | 131.0 | 57.9 | ok |
| skarve-skv-64 (P) | 87.32 | 1.003 [0.992, 1.016] | 0.657 [0.651, 0.665] | 87.2 | 61.3 | ok |
| skarve-skv-256d (P) | 94.34 | 1.088 [1.074, 1.098] | 0.711 [0.709, 0.714] | 94.3 | 60.9 | ok |
| skarve-skv-128d (P) | 95.60 | 1.103 [1.097, 1.114] | 0.724 [0.716, 0.733] | 95.5 | 59.6 | ok |
| skarve-skv-128d1 (P) | 97.03 | 1.116 [1.108, 1.125] | 0.732 [0.727, 0.738] | 97.0 | 60.7 | ok |
| skarve-skv-128d20 (P) | 95.98 | 1.109 [1.101, 1.117] | 0.726 [0.722, 0.733] | 95.9 | 58.8 | ok |
| skarve-skv-128r20 (P) | 221.81 | 2.562 [2.517, 2.585] | 1.673 [1.668, 1.684] | 221.8 | 57.8 | ok |
| skarve-skv-64r20 (P) | 84.81 | 0.979 [0.971, 0.989] | 0.642 [0.639, 0.647] | 84.8 | 59.6 | ok |
| terrio | 141.29 | 1.612 [1.604, 1.653] | 1.055 [1.045, 1.093] | 141.2 | 107.3 | ok |
| exact-feature | 253.48 | 2.922 [2.881, 2.947] | 1.915 [1.900, 1.923] | 253.4 | 118.7 | ok |
| gdal-feature | 166.66 | 1.928 [1.899, 1.943] | 1.260 [1.254, 1.267] | 166.6 | 116.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,273.34 | 212.66 | skarve | no finite | none | -6,866.70 |
| skarve-skv | 6,273.34 | 212.66 | terrio | 699 | none | -6,160.04 |
| skarve-skv-128 | 5,931.16 | 213.26 | skarve | no finite | none | -6,516.97 |
| skarve-skv-128 | 5,931.16 | 213.26 | terrio | 582 | none | -5,810.31 |
| skarve-skv-64 | 5,030.98 | 217.44 | skarve | no finite | none | -5,036.33 |
| skarve-skv-64 | 5,030.98 | 217.44 | terrio | 94 | none | -4,329.67 |
| skarve-skv-256d | 5,369.74 | 181.91 | skarve | no finite | none | -5,466.26 |
| skarve-skv-256d | 5,369.74 | 181.91 | terrio | 115 | none | -4,759.60 |
| skarve-skv-128d | 5,020.81 | 183.23 | skarve | no finite | none | -5,141.35 |
| skarve-skv-128d | 5,020.81 | 183.23 | terrio | 110 | none | -4,434.69 |
| skarve-skv-128d1 | 4,993.76 | 183.23 | skarve | no finite | none | -5,127.63 |
| skarve-skv-128d1 | 4,993.76 | 183.23 | terrio | 113 | none | -4,420.98 |
| skarve-skv-128d20 | 5,419.05 | 183.23 | skarve | no finite | none | -5,541.49 |
| skarve-skv-128d20 | 5,419.05 | 183.23 | terrio | 120 | none | -4,834.84 |
| skarve-skv-128r20 | 6,590.43 | 170.22 | skarve | no finite | none | -8,346.08 |
| skarve-skv-128r20 | 6,590.43 | 170.22 | terrio | no finite | none | -7,639.42 |
| skarve-skv-64r20 | 6,736.06 | 175.07 | skarve | 4788 | none | -6,714.94 |
| skarve-skv-64r20 | 6,736.06 | 175.07 | terrio | 120 | none | -6,008.28 |

## WorldCover and elevation with extra readers · [gha-52059733106-160969771999](https://github.com/FlorentCf/skarve/actions/runs/52059733106/job/160969771999)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • AMD EPYC 9V74 80-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/86274a9e5c4a1baac72027584fd246dd53f4374b)

### cover_03 · WorldCover · 3 km radius · 4 CPUs

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.41 | — | 1.292 [1.232, 1.332] | 4.8 | 53.6 | ok |
| skarve-skv (P) | 3.38 | 0.774 [0.751, 0.812] | — | 3.8 | 51.3 | ok |
| exact-feature | 16.27 | 3.699 [3.639, 3.891] | 4.853 [4.664, 5.148] | 17.8 | 109.0 | ok |
| exact-raster | 30.19 | 6.936 [6.748, 7.311] | 9.109 [8.708, 9.387] | 70.4 | 262.1 | ok |
| gdal-feature | 13.40 | 3.056 [2.987, 3.254] | 4.026 [3.916, 4.180] | 15.1 | 116.8 | ok |
| gdal-raster | 46.88 | 10.639 [10.263, 11.264] | 14.081 [13.256, 15.034] | 118.1 | 247.7 | ok |
| terrio | 9.61 | 2.184 [2.163, 2.277] | 2.890 [2.739, 2.989] | 12.6 | 80.0 | ok |
| cogzilla | 46.35 | 10.608 [10.435, 11.129] | 14.047 [13.571, 14.644] | 52.0 | 302.7 | ok |
| cogzilla-parts | 46.99 | 10.779 [10.539, 11.284] | 14.088 [13.798, 14.574] | 52.6 | 363.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,857.36 | 46.79 | skarve | 4696 | none | -4,844.28 |
| skarve-skv | 4,857.36 | 46.79 | terrio | 780 | none | -4,775.59 |

### cover_03 · WorldCover · 3 km radius · 1 CPU

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.18 | — | 1.224 [1.159, 1.263] | 4.1 | 54.1 | ok |
| skarve-skv (P) | 3.42 | 0.817 [0.792, 0.862] | — | 3.4 | 51.7 | ok |
| exact-feature | 16.67 | 4.003 [3.905, 4.159] | 4.942 [4.823, 5.056] | 16.6 | 105.6 | ok |
| exact-raster | 64.43 | 15.426 [15.061, 18.425] | 19.025 [18.682, 21.120] | 64.4 | 230.9 | ok |
| gdal-feature | 19.35 | 4.650 [4.538, 4.806] | 5.679 [5.466, 5.869] | 19.3 | 107.8 | ok |
| gdal-raster | 78.93 | 18.940 [18.759, 20.033] | 23.219 [22.548, 24.522] | 78.9 | 235.7 | ok |
| terrio | 9.29 | 2.229 [2.174, 2.322] | 2.725 [2.691, 2.816] | 9.3 | 78.7 | ok |
| cogzilla | 48.57 | 11.641 [11.341, 12.280] | 14.319 [14.098, 14.705] | 48.5 | 296.9 | ok |
| cogzilla-parts | 49.55 | 11.870 [11.527, 12.354] | 14.481 [14.161, 14.917] | 49.5 | 352.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,311.55 | 46.79 | skarve | 9611 | none | -7,301.80 |
| skarve-skv | 7,311.55 | 46.79 | terrio | 1244 | none | -7,234.48 |

### cover_10 · WorldCover · 10 km radius · 4 CPUs

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 6.93 | — | 1.138 [1.078, 1.176] | 15.0 | 66.4 | ok |
| skarve-skv (P) | 6.11 | 0.878 [0.850, 0.927] | — | 16.6 | 52.6 | ok |
| exact-feature | 160.87 | 23.202 [22.466, 25.102] | 26.463 [25.800, 27.252] | 167.2 | 237.5 | ok |
| exact-raster | 142.57 | 20.546 [19.720, 21.691] | 23.364 [22.931, 24.124] | 202.5 | 316.8 | ok |
| gdal-feature | 137.13 | 19.923 [19.038, 22.070] | 22.741 [22.105, 23.433] | 170.0 | 244.2 | ok |
| gdal-raster | 133.77 | 19.488 [18.516, 20.608] | 21.955 [21.617, 22.486] | 218.2 | 307.5 | ok |
| terrio | 62.06 | 8.897 [8.634, 9.388] | 10.265 [9.869, 10.435] | 73.7 | 158.3 | ok |
| cogzilla | 601.19 | 87.396 [83.435, 91.694] | 98.764 [97.770, 101.318] | 619.2 | 677.9 | ok |
| cogzilla-parts | 604.01 | 87.043 [84.007, 91.289] | 98.826 [97.452, 103.019] | 621.0 | 729.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,857.36 | 46.79 | skarve | 5912 | none | -4,846.64 |
| skarve-skv | 4,857.36 | 46.79 | terrio | 87 | none | -4,130.43 |

### cover_10 · WorldCover · 10 km radius · 1 CPU

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.17 | — | 1.041 [1.028, 1.058] | 13.1 | 64.2 | ok |
| skarve-skv (P) | 12.65 | 0.960 [0.945, 0.973] | — | 12.6 | 51.6 | ok |
| exact-feature | 163.56 | 12.422 [12.237, 12.859] | 12.995 [12.917, 13.091] | 163.6 | 216.9 | ok |
| exact-raster | 194.22 | 14.749 [14.621, 14.955] | 15.368 [15.308, 15.505] | 194.2 | 289.4 | ok |
| gdal-feature | 157.23 | 11.975 [11.771, 12.095] | 12.441 [12.361, 12.574] | 156.9 | 213.6 | ok |
| gdal-raster | 195.65 | 14.887 [14.666, 15.207] | 15.486 [15.403, 15.780] | 195.6 | 314.0 | ok |
| terrio | 75.15 | 5.765 [5.605, 5.896] | 5.971 [5.924, 6.087] | 75.1 | 130.1 | ok |
| cogzilla | 598.39 | 45.465 [44.907, 48.275] | 47.464 [47.121, 49.237] | 598.3 | 664.0 | ok |
| cogzilla-parts | 600.61 | 45.661 [45.026, 46.560] | 47.640 [47.390, 48.193] | 600.4 | 714.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,311.55 | 46.79 | skarve | 14058 | none | -7,304.75 |
| skarve-skv | 7,311.55 | 46.79 | terrio | 117 | none | -6,494.19 |

### cover_48 · WorldCover · 48 km radius · 4 CPUs

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.85 | — | 0.374 [0.366, 0.383] | 89.2 | 76.1 | ok |
| skarve-skv (P) | 66.39 | 2.675 [2.612, 2.734] | — | 242.6 | 55.4 | ok |
| exact-feature | 3,724.84 | 150.631 [146.797, 152.906] | 56.194 [55.055, 56.822] | 3,808.9 | 733.5 | ok |
| exact-raster | 3,842.08 | 154.899 [152.061, 156.711] | 57.896 [56.892, 58.320] | 4,034.3 | 508.5 | ok |
| gdal-feature | 2,775.12 | 112.259 [108.683, 113.481] | 41.942 [41.181, 42.181] | 3,063.8 | 576.6 | ok |
| gdal-raster | 2,655.10 | 106.841 [104.695, 108.614] | 40.059 [39.431, 40.303] | 3,210.1 | 571.4 | ok |
| terrio | 1,282.20 | 51.522 [50.588, 52.373] | 19.298 [19.085, 19.371] | 1,427.3 | 1,537.5 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · ['z0000', 0, 'count', 8223525.227916342, 134930609.02415594] |
| cogzilla-parts | 13,254.03 | 534.161 [520.615, 538.550] | 199.851 [196.088, 200.853] | 13,435.6 | 1,360.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,857.36 | 46.79 | skarve | no finite | none | -5,398.65 |
| skarve-skv | 4,857.36 | 46.79 | terrio | 4 | 4 | 10,947.09 |

### cover_48 · WorldCover · 48 km radius · 1 CPU

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 65.87 | — | 0.358 [0.356, 0.387] | 65.9 | 68.0 | ok |
| skarve-skv (P) | 184.04 | 2.795 [2.585, 2.807] | — | 183.9 | 53.2 | ok |
| exact-feature | 3,788.07 | 57.103 [53.123, 57.758] | 20.582 [20.431, 20.685] | 3,786.6 | 716.8 | ok |
| exact-raster | 3,933.06 | 59.470 [54.942, 60.031] | 21.368 [21.251, 21.443] | 3,929.5 | 476.8 | ok |
| gdal-feature | 2,954.40 | 44.383 [41.347, 45.121] | 15.993 [15.771, 16.154] | 2,954.0 | 536.8 | ok |
| gdal-raster | 2,921.89 | 44.336 [40.900, 44.626] | 15.874 [15.812, 15.949] | 2,919.9 | 558.0 | ok |
| terrio | 1,375.16 | 20.794 [19.794, 21.058] | 7.467 [7.394, 7.610] | 1,374.9 | 1,476.2 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · ['z0000', 0, 'count', 8223525.227916342, 134930609.02415594] |
| cogzilla-parts | 13,187.49 | 200.108 [184.931, 200.763] | 71.635 [71.530, 71.840] | 13,185.5 | 1,311.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,311.55 | 46.79 | skarve | no finite | none | -8,834.49 |
| skarve-skv | 7,311.55 | 46.79 | terrio | 7 | 7 | 8,276.28 |

### cover_h3 · WorldCover · 1,000 H3 cells at resolution 8 · 4 CPUs

ESA WorldCover · 1,000 zones · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.33 | — | 0.906 [0.864, 0.934] | 66.4 | 82.3 | ok |
| skarve-skv (P) | 23.12 | 1.103 [1.071, 1.158] | — | 76.0 | 59.3 | ok |
| exact-feature | 595.91 | 28.021 [27.732, 28.857] | 25.874 [24.904, 25.953] | 601.6 | 132.2 | ok |
| exact-raster | 572.44 | 26.909 [26.400, 27.469] | 24.776 [23.799, 24.940] | 634.1 | 298.7 | ok |
| gdal-feature | 465.18 | 22.009 [21.427, 22.290] | 20.092 [19.339, 20.458] | 475.3 | 123.0 | ok |
| gdal-raster | 486.49 | 23.043 [22.450, 23.608] | 20.957 [20.164, 21.361] | 585.9 | 278.8 | ok |
| terrio | 93.26 | 4.479 [4.299, 4.802] | 4.046 [3.894, 4.282] | 332.3 | 152.8 | ok |
| cogzilla | 1,383.65 | 65.003 [63.956, 66.457] | 59.704 [57.774, 60.422] | 1,386.7 | 279.8 | ok |
| cogzilla-parts | 1,395.44 | 66.187 [64.516, 67.386] | 60.468 [58.460, 61.027] | 1,399.5 | 334.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,857.36 | 46.79 | skarve | no finite | none | -4,887.38 |
| skarve-skv | 4,857.36 | 46.79 | terrio | 70 | none | -3,913.38 |

### cover_h3 · WorldCover · 1,000 H3 cells at resolution 8 · 1 CPU

ESA WorldCover · 1,000 zones · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 42.46 | — | 0.847 [0.831, 0.856] | 42.4 | 69.1 | ok |
| skarve-skv (P) | 50.22 | 1.181 [1.168, 1.203] | — | 50.1 | 56.1 | ok |
| exact-feature | 576.55 | 13.662 [13.485, 13.967] | 11.543 [11.453, 11.706] | 576.4 | 115.3 | ok |
| exact-raster | 588.65 | 13.937 [13.743, 14.135] | 11.745 [11.659, 11.894] | 588.5 | 284.1 | ok |
| gdal-feature | 445.34 | 10.489 [10.309, 10.664] | 8.866 [8.765, 8.975] | 445.2 | 114.2 | ok |
| gdal-raster | 530.69 | 12.547 [12.344, 12.828] | 10.661 [10.465, 10.702] | 530.6 | 250.8 | ok |
| terrio | 195.92 | 4.630 [4.591, 4.695] | 3.898 [3.870, 3.974] | 195.9 | 139.5 | ok |
| cogzilla | 1,384.43 | 32.603 [32.164, 33.189] | 27.569 [27.313, 27.857] | 1,383.9 | 279.2 | ok |
| cogzilla-parts | 1,395.30 | 32.917 [32.302, 33.435] | 27.772 [27.533, 28.113] | 1,394.9 | 327.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,311.55 | 46.79 | skarve | no finite | none | -7,413.02 |
| skarve-skv | 7,311.55 | 46.79 | terrio | 51 | none | -5,396.72 |

### dem_02 · Elevation · 2 km radius · 4 CPUs

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.13 | — | 1.066 [1.005, 1.113] | 3.5 | 51.7 | ok |
| skarve-skv (P) | 2.94 | 0.938 [0.898, 0.995] | — | 3.3 | 51.3 | ok |
| exact-feature | 5.08 | 1.611 [1.583, 1.781] | 1.755 [1.687, 1.809] | 5.8 | 97.4 | ok |
| exact-raster | 94.77 | 30.357 [28.679, 31.130] | 32.289 [30.979, 33.545] | 346.2 | 285.1 | ok |
| gdal-feature | 4.97 | 1.620 [1.509, 1.662] | 1.692 [1.638, 1.746] | 5.9 | 96.3 | ok |
| gdal-raster | 101.00 | 32.256 [31.531, 33.107] | 34.239 [33.310, 36.197] | 306.3 | 313.6 | ok |
| terrio | 3.80 | 1.213 [1.176, 1.264] | 1.287 [1.264, 1.361] | 5.8 | 70.0 | ok |
| cogzilla | 19.38 | 6.215 [6.022, 6.336] | 6.570 [6.389, 6.920] | 20.0 | 247.9 | ok |
| cogzilla-parts | 20.60 | 6.552 [6.315, 6.735] | 6.983 [6.721, 7.353] | 21.5 | 299.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,923.74 | 111.45 | skarve | 10154 | none | -1,921.59 |
| skarve-skv | 1,923.74 | 111.45 | terrio | 2224 | none | -1,912.57 |

### dem_02 · Elevation · 2 km radius · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.10 | — | 1.007 [0.986, 1.049] | 3.1 | 52.0 | ok |
| skarve-skv (P) | 3.06 | 0.993 [0.953, 1.014] | — | 3.0 | 51.9 | ok |
| exact-feature | 5.33 | 1.704 [1.670, 1.756] | 1.712 [1.673, 1.792] | 5.3 | 95.0 | ok |
| exact-raster | 260.48 | 84.070 [80.612, 84.830] | 85.177 [81.438, 88.281] | 260.4 | 285.0 | ok |
| gdal-feature | 5.27 | 1.687 [1.621, 1.722] | 1.698 [1.638, 1.762] | 5.2 | 94.4 | ok |
| gdal-raster | 196.15 | 63.144 [61.831, 63.765] | 64.199 [61.434, 66.466] | 196.1 | 302.0 | ok |
| terrio | 3.33 | 1.066 [1.041, 1.095] | 1.072 [1.034, 1.133] | 3.3 | 70.0 | ok |
| cogzilla | 19.35 | 6.247 [6.053, 6.343] | 6.335 [6.109, 6.476] | 19.3 | 246.7 | ok |
| cogzilla-parts | 20.70 | 6.639 [6.438, 6.746] | 6.736 [6.499, 6.994] | 20.7 | 298.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,152.41 | 111.45 | skarve | 113672 | none | -4,152.08 |
| skarve-skv | 4,152.41 | 111.45 | terrio | 15551 | none | -4,149.18 |

### dem_12 · Elevation · 12 km radius · 4 CPUs

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 11.71 | — | 1.067 [1.051, 1.076] | 12.1 | 54.8 | ok |
| skarve-skv (P) | 10.97 | 0.937 [0.930, 0.952] | — | 11.4 | 51.6 | ok |
| exact-feature | 22.66 | 1.936 [1.891, 1.966] | 2.066 [2.032, 2.089] | 33.4 | 112.6 | ok |
| exact-raster | 169.03 | 14.342 [14.217, 14.735] | 15.393 [15.166, 15.484] | 598.2 | 337.8 | ok |
| gdal-feature | 16.78 | 1.440 [1.409, 1.482] | 1.532 [1.504, 1.589] | 27.8 | 117.4 | ok |
| gdal-raster | 111.22 | 9.527 [9.455, 9.707] | 10.135 [9.974, 10.261] | 316.4 | 316.8 | ok |
| terrio | 13.34 | 1.129 [1.098, 1.209] | 1.210 [1.181, 1.272] | 26.2 | 85.2 | ok |
| cogzilla | 135.43 | 11.578 [11.393, 11.812] | 12.331 [12.204, 12.570] | 142.8 | 311.7 | ok |
| cogzilla-parts | 137.47 | 11.757 [11.560, 11.997] | 12.504 [12.319, 12.685] | 145.6 | 367.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,923.74 | 111.45 | skarve | 2593 | none | -1,914.48 |
| skarve-skv | 1,923.74 | 111.45 | terrio | 810 | none | -1,892.63 |

### dem_12 · Elevation · 12 km radius · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 11.31 | — | 1.037 [1.030, 1.046] | 11.3 | 55.3 | ok |
| skarve-skv (P) | 10.90 | 0.964 [0.956, 0.970] | — | 10.8 | 52.0 | ok |
| exact-feature | 27.74 | 2.449 [2.419, 2.475] | 2.556 [2.497, 2.585] | 27.7 | 104.3 | ok |
| exact-raster | 428.19 | 37.883 [36.768, 38.011] | 39.533 [37.891, 39.776] | 428.1 | 328.3 | ok |
| gdal-feature | 27.47 | 2.419 [2.386, 2.451] | 2.521 [2.462, 2.558] | 27.4 | 109.6 | ok |
| gdal-raster | 206.35 | 18.148 [17.904, 18.428] | 18.905 [18.505, 19.255] | 206.3 | 311.9 | ok |
| terrio | 19.46 | 1.720 [1.651, 1.745] | 1.799 [1.705, 1.816] | 19.3 | 84.2 | ok |
| cogzilla | 140.33 | 12.425 [12.278, 12.481] | 12.893 [12.825, 13.060] | 140.2 | 296.4 | ok |
| cogzilla-parts | 141.35 | 12.496 [12.327, 12.600] | 12.949 [12.851, 13.146] | 141.0 | 346.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,152.41 | 111.45 | skarve | 10081 | none | -4,146.60 |
| skarve-skv | 4,152.41 | 111.45 | terrio | 486 | none | -4,042.24 |

### dem_35 · Elevation · 35 km radius · 4 CPUs

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 21.72 | — | 0.913 [0.901, 0.935] | 60.3 | 72.0 | ok |
| skarve-skv (P) | 23.81 | 1.096 [1.070, 1.110] | — | 63.8 | 54.4 | ok |
| exact-feature | 129.29 | 5.996 [5.804, 6.132] | 5.461 [5.380, 5.577] | 188.2 | 235.9 | ok |
| exact-raster | 224.83 | 10.322 [10.073, 10.519] | 9.440 [9.343, 9.590] | 639.8 | 408.4 | ok |
| gdal-feature | 137.45 | 6.186 [5.875, 6.419] | 5.783 [5.326, 5.857] | 205.0 | 255.5 | ok |
| gdal-raster | 327.28 | 14.801 [14.331, 15.460] | 13.708 [13.171, 14.233] | 825.2 | 493.3 | ok |
| terrio | 66.83 | 3.061 [2.914, 3.152] | 2.809 [2.723, 2.848] | 143.2 | 130.9 | ok |
| cogzilla | 816.06 | 37.461 [36.926, 37.971] | 34.409 [33.854, 34.918] | 858.6 | 580.4 | ok |
| cogzilla-parts | 817.18 | 37.484 [36.864, 38.336] | 34.412 [33.875, 35.311] | 861.4 | 634.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,923.74 | 111.45 | skarve | no finite | none | -1,947.40 |
| skarve-skv | 1,923.74 | 111.45 | terrio | 45 | none | -1,366.49 |

### dem_35 · Elevation · 35 km radius · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.37 | — | 1.017 [1.011, 1.026] | 54.3 | 68.4 | ok |
| skarve-skv (P) | 53.34 | 0.983 [0.974, 0.989] | — | 53.3 | 52.1 | ok |
| exact-feature | 163.12 | 3.002 [2.986, 3.054] | 3.060 [3.051, 3.074] | 163.1 | 203.1 | ok |
| exact-raster | 485.93 | 8.928 [8.847, 8.996] | 9.108 [8.980, 9.144] | 485.6 | 428.3 | ok |
| gdal-feature | 194.50 | 3.574 [3.552, 3.612] | 3.647 [3.626, 3.656] | 194.5 | 208.1 | ok |
| gdal-raster | 529.77 | 9.694 [9.098, 10.261] | 9.948 [9.274, 10.446] | 529.7 | 464.8 | ok |
| terrio | 108.98 | 1.997 [1.975, 2.036] | 2.044 [1.996, 2.073] | 108.9 | 130.9 | ok |
| cogzilla | 834.32 | 15.373 [15.232, 15.506] | 15.646 [15.552, 15.739] | 834.2 | 577.2 | ok |
| cogzilla-parts | 840.72 | 15.449 [15.353, 15.530] | 15.726 [15.663, 15.806] | 840.6 | 622.6 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,152.41 | 111.45 | skarve | 4014 | none | -4,140.16 |
| skarve-skv | 4,152.41 | 111.45 | terrio | 75 | none | -3,429.37 |

### dem_tiny · Elevation · 100 subpixel squares · 4 CPUs

Copernicus DEM · 100 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.96 | — | 1.066 [1.044, 1.084] | 10.3 | 54.1 | ok |
| skarve-skv (P) | 9.34 | 0.938 [0.923, 0.958] | — | 9.7 | 51.2 | ok |
| exact-feature | 17.53 | 1.754 [1.731, 1.818] | 1.874 [1.845, 1.927] | 17.5 | 97.5 | ok |
| exact-raster | 166.57 | 16.760 [16.539, 17.261] | 17.897 [17.703, 18.083] | 610.2 | 334.2 | ok |
| gdal-feature | 11.50 | 1.158 [1.152, 1.169] | 1.229 [1.210, 1.251] | 11.5 | 96.9 | ok |
| gdal-raster | 102.99 | 10.448 [10.098, 11.084] | 11.085 [10.787, 11.851] | 309.2 | 323.0 | ok |
| terrio | 7.79 | 0.785 [0.721, 0.836] | 0.825 [0.789, 0.895] | 17.8 | 75.6 | ok |
| cogzilla | 18.68 | 1.892 [1.849, 1.909] | 2.012 [1.978, 2.041] | 18.9 | 247.7 | ok |
| cogzilla-parts | 21.29 | 2.166 [2.124, 2.179] | 2.282 [2.265, 2.319] | 21.5 | 300.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,923.74 | 111.45 | skarve | 3092 | none | -1,916.11 |
| skarve-skv | 1,923.74 | 111.45 | terrio | no finite | none | -1,943.02 |

### dem_tiny · Elevation · 100 subpixel squares · 1 CPU

Copernicus DEM · 100 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.73 | — | 1.049 [1.033, 1.058] | 9.7 | 54.3 | ok |
| skarve-skv (P) | 9.26 | 0.953 [0.945, 0.968] | — | 9.2 | 51.8 | ok |
| exact-feature | 17.69 | 1.827 [1.785, 1.870] | 1.906 [1.860, 1.935] | 17.7 | 97.3 | ok |
| exact-raster | 418.60 | 42.928 [42.088, 43.706] | 44.554 [44.339, 45.525] | 418.3 | 328.9 | ok |
| gdal-feature | 11.49 | 1.186 [1.159, 1.210] | 1.237 [1.221, 1.252] | 11.4 | 97.1 | ok |
| gdal-raster | 219.07 | 22.566 [22.334, 23.032] | 23.812 [23.438, 24.052] | 219.0 | 351.2 | ok |
| terrio | 11.54 | 1.182 [1.167, 1.197] | 1.245 [1.220, 1.254] | 11.5 | 74.6 | ok |
| cogzilla | 18.57 | 1.916 [1.871, 1.961] | 2.010 [1.963, 2.030] | 18.5 | 246.9 | ok |
| cogzilla-parts | 21.25 | 2.188 [2.152, 2.246] | 2.286 [2.227, 2.334] | 21.2 | 300.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,152.41 | 111.45 | skarve | 8838 | none | -4,146.95 |
| skarve-skv | 4,152.41 | 111.45 | gdal-feature | 1865 | none | -4,123.36 |

## WorldCover and elevation with extra readers · [gha-52059733106-160969772260](https://github.com/FlorentCf/skarve/actions/runs/52059733106/job/160969772260)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/86274a9e5c4a1baac72027584fd246dd53f4374b)

### cover_03 · WorldCover · 3 km radius · 4 CPUs

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.09 | — | 1.254 [1.193, 1.334] | 4.4 | 53.2 | ok |
| skarve-skv (P) | 3.22 | 0.798 [0.750, 0.838] | — | 3.5 | 50.6 | ok |
| exact-feature | 16.93 | 4.157 [4.058, 4.450] | 5.286 [4.986, 5.613] | 18.6 | 110.0 | ok |
| exact-raster | 32.83 | 8.032 [7.628, 8.371] | 10.099 [9.799, 10.533] | 79.9 | 257.3 | ok |
| gdal-feature | 15.29 | 3.685 [3.582, 4.053] | 4.782 [4.412, 4.994] | 17.0 | 118.1 | ok |
| gdal-raster | 42.24 | 10.619 [9.882, 11.048] | 13.577 [12.387, 14.045] | 102.7 | 248.8 | ok |
| terrio | 9.80 | 2.385 [2.269, 2.470] | 3.059 [2.847, 3.211] | 11.9 | 76.5 | ok |
| cogzilla | 53.54 | 13.086 [12.358, 13.770] | 16.462 [15.616, 17.185] | 58.9 | 285.9 | ok |
| cogzilla-parts | 53.19 | 13.218 [12.537, 13.766] | 16.569 [15.866, 17.409] | 58.7 | 341.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,985.21 | 46.79 | skarve | 4589 | none | -3,974.12 |
| skarve-skv | 3,985.21 | 46.79 | terrio | 606 | none | -3,900.26 |

### cover_03 · WorldCover · 3 km radius · 1 CPU

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.63 | — | 1.195 [1.149, 1.310] | 3.6 | 53.5 | ok |
| skarve-skv (P) | 3.08 | 0.837 [0.764, 0.870] | — | 3.0 | 51.2 | ok |
| exact-feature | 17.53 | 4.759 [4.559, 4.988] | 5.698 [5.517, 6.033] | 17.5 | 105.7 | ok |
| exact-raster | 66.46 | 17.983 [16.900, 18.763] | 21.633 [20.814, 22.427] | 66.4 | 231.0 | ok |
| gdal-feature | 18.47 | 5.059 [4.673, 5.265] | 6.047 [5.471, 6.385] | 18.5 | 107.9 | ok |
| gdal-raster | 67.20 | 18.420 [17.463, 18.833] | 21.924 [21.023, 22.870] | 67.1 | 235.8 | ok |
| terrio | 9.20 | 2.533 [2.417, 2.586] | 3.007 [2.953, 3.166] | 9.1 | 73.7 | ok |
| cogzilla | 53.44 | 14.585 [13.972, 14.955] | 17.502 [16.457, 18.331] | 53.4 | 277.7 | ok |
| cogzilla-parts | 55.28 | 15.002 [14.101, 15.416] | 17.632 [16.998, 19.326] | 55.2 | 332.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,079.31 | 46.79 | skarve | 12838 | none | -7,071.82 |
| skarve-skv | 7,079.31 | 46.79 | terrio | 1157 | none | -7,000.05 |

### cover_10 · WorldCover · 10 km radius · 4 CPUs

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 6.49 | — | 1.117 [0.996, 1.214] | 13.7 | 65.2 | ok |
| skarve-skv (P) | 5.80 | 0.895 [0.824, 1.004] | — | 15.1 | 52.3 | ok |
| exact-feature | 175.40 | 26.707 [25.154, 28.935] | 30.338 [28.682, 31.230] | 181.6 | 236.5 | ok |
| exact-raster | 158.55 | 24.415 [22.424, 25.981] | 27.332 [25.569, 27.928] | 230.5 | 319.9 | ok |
| gdal-feature | 155.18 | 24.725 [22.613, 25.268] | 27.202 [25.157, 28.123] | 184.5 | 244.3 | ok |
| gdal-raster | 152.88 | 23.433 [21.493, 25.634] | 26.370 [24.231, 27.427] | 230.3 | 306.4 | ok |
| terrio | 63.01 | 9.783 [9.013, 10.421] | 10.925 [10.168, 11.077] | 76.5 | 153.3 | ok |
| cogzilla | 757.78 | 120.259 [108.128, 125.615] | 131.623 [121.855, 134.919] | 774.7 | 656.8 | ok |
| cogzilla-parts | 736.38 | 113.677 [104.494, 123.124] | 126.343 [119.149, 131.691] | 754.2 | 710.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,985.21 | 46.79 | skarve | 5743 | none | -3,976.87 |
| skarve-skv | 3,985.21 | 46.79 | terrio | 70 | none | -3,242.25 |

### cover_10 · WorldCover · 10 km radius · 1 CPU

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 11.12 | — | 1.022 [1.004, 1.050] | 11.1 | 63.9 | ok |
| skarve-skv (P) | 10.87 | 0.978 [0.953, 0.996] | — | 10.8 | 51.4 | ok |
| exact-feature | 178.49 | 16.044 [15.706, 17.039] | 16.349 [16.146, 17.109] | 178.4 | 216.8 | ok |
| exact-raster | 204.95 | 18.558 [17.902, 18.940] | 18.806 [18.381, 19.389] | 204.9 | 289.4 | ok |
| gdal-feature | 166.35 | 15.119 [14.836, 15.353] | 15.419 [15.132, 16.087] | 166.0 | 213.7 | ok |
| gdal-raster | 200.64 | 18.167 [17.736, 18.514] | 18.539 [18.259, 18.912] | 200.6 | 313.9 | ok |
| terrio | 73.97 | 6.655 [6.559, 6.743] | 6.796 [6.719, 6.837] | 73.8 | 126.3 | ok |
| cogzilla | 776.46 | 70.624 [68.897, 71.426] | 71.429 [70.927, 72.109] | 776.4 | 644.6 | ok |
| cogzilla-parts | 772.51 | 69.866 [67.716, 70.979] | 71.393 [69.993, 72.340] | 772.4 | 696.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,079.31 | 46.79 | skarve | 27744 | none | -7,076.14 |
| skarve-skv | 7,079.31 | 46.79 | terrio | 113 | none | -6,260.12 |

### cover_48 · WorldCover · 48 km radius · 4 CPUs

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 24.89 | — | 0.431 [0.427, 0.439] | 90.2 | 71.8 | ok |
| skarve-skv (P) | 57.28 | 2.320 [2.277, 2.343] | — | 215.3 | 54.9 | ok |
| exact-feature | 3,724.92 | 150.400 [148.079, 152.087] | 64.798 [64.312, 65.940] | 3,825.0 | 735.5 | ok |
| exact-raster | 3,710.48 | 150.111 [147.392, 151.262] | 64.632 [64.051, 65.595] | 3,942.3 | 506.6 | ok |
| gdal-feature | 3,030.39 | 121.741 [119.361, 124.792] | 53.066 [51.428, 53.691] | 3,316.0 | 566.3 | ok |
| gdal-raster | 2,921.10 | 118.356 [117.093, 119.816] | 50.841 [50.496, 51.970] | 3,474.5 | 578.2 | ok |
| terrio | 1,333.26 | 53.605 [53.146, 54.445] | 23.276 [23.095, 23.429] | 1,515.2 | 1,570.8 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · ['z0000', 0, 'count', 8223525.227916342, 134930609.02415594] |
| cogzilla-parts | 16,474.77 | 663.774 [657.751, 673.217] | 286.204 [285.475, 288.385] | 16,650.0 | 1,338.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,985.21 | 46.79 | skarve | no finite | none | -4,413.30 |
| skarve-skv | 3,985.21 | 46.79 | terrio | 4 | 4 | 12,579.13 |

### cover_48 · WorldCover · 48 km radius · 1 CPU

ESA WorldCover · 1 zone · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 61.60 | — | 0.397 [0.396, 0.399] | 61.6 | 67.6 | ok |
| skarve-skv (P) | 155.08 | 2.516 [2.507, 2.528] | — | 155.1 | 53.4 | ok |
| exact-feature | 3,714.67 | 60.340 [60.124, 60.454] | 23.931 [23.850, 24.062] | 3,714.0 | 716.8 | ok |
| exact-raster | 3,745.54 | 60.493 [59.899, 61.079] | 24.053 [23.828, 24.297] | 3,743.3 | 476.9 | ok |
| gdal-feature | 3,106.29 | 50.429 [49.916, 51.388] | 20.085 [19.943, 20.381] | 3,106.0 | 536.8 | ok |
| gdal-raster | 3,159.12 | 51.151 [50.752, 51.466] | 20.363 [20.133, 20.424] | 3,158.9 | 558.1 | ok |
| terrio | 1,443.91 | 23.468 [23.212, 23.626] | 9.307 [9.234, 9.358] | 1,443.8 | 1,479.9 | ok |
| cogzilla | — | — | — | — | — | excluded · Round 0 · ['z0000', 0, 'count', 8223525.227916342, 134930609.02415594] |
| cogzilla-parts | 16,484.65 | 269.258 [265.236, 273.583] | 106.496 [105.532, 108.580] | 16,483.2 | 1,291.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,079.31 | 46.79 | skarve | no finite | none | -8,291.61 |
| skarve-skv | 7,079.31 | 46.79 | terrio | 6 | 6 | 9,650.33 |

### cover_h3 · WorldCover · 1,000 H3 cells at resolution 8 · 4 CPUs

ESA WorldCover · 1,000 zones · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 19.38 | — | 0.913 [0.884, 0.944] | 60.8 | 84.4 | ok |
| skarve-skv (P) | 21.19 | 1.095 [1.059, 1.132] | — | 69.3 | 58.8 | ok |
| exact-feature | 534.48 | 27.627 [26.803, 28.530] | 25.106 [24.848, 25.313] | 534.4 | 146.6 | ok |
| exact-raster | 520.70 | 26.795 [26.056, 27.952] | 24.545 [24.120, 24.698] | 591.6 | 302.6 | ok |
| gdal-feature | 445.69 | 23.081 [22.144, 23.648] | 21.027 [20.705, 21.166] | 445.6 | 124.4 | ok |
| gdal-raster | 453.94 | 23.468 [22.785, 24.248] | 21.425 [21.126, 21.584] | 546.9 | 275.1 | ok |
| terrio | 88.02 | 4.548 [4.320, 4.988] | 4.130 [4.063, 4.480] | 294.8 | 155.7 | ok |
| cogzilla | 1,219.30 | 62.740 [60.748, 65.484] | 57.604 [56.204, 57.956] | 1,222.6 | 265.7 | ok |
| cogzilla-parts | 1,229.22 | 63.373 [61.154, 65.790] | 58.021 [56.716, 58.429] | 1,233.2 | 315.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,985.21 | 46.79 | skarve | no finite | none | -4,010.11 |
| skarve-skv | 3,985.21 | 46.79 | terrio | 60 | none | -3,098.75 |

### cover_h3 · WorldCover · 1,000 H3 cells at resolution 8 · 1 CPU

ESA WorldCover · 1,000 zones · 1 band · Count, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.49 | — | 0.844 [0.822, 0.865] | 36.4 | 69.7 | ok |
| skarve-skv (P) | 43.04 | 1.185 [1.156, 1.217] | — | 43.0 | 55.0 | ok |
| exact-feature | 514.12 | 14.085 [13.800, 14.529] | 11.959 [11.879, 12.000] | 513.9 | 115.4 | ok |
| exact-raster | 541.66 | 14.870 [14.585, 15.296] | 12.576 [12.519, 12.668] | 541.4 | 284.3 | ok |
| gdal-feature | 407.67 | 11.183 [10.915, 11.508] | 9.463 [9.400, 9.531] | 407.5 | 114.3 | ok |
| gdal-raster | 479.84 | 13.221 [13.041, 13.632] | 11.143 [11.035, 11.384] | 479.8 | 250.7 | ok |
| terrio | 175.16 | 4.790 [4.701, 4.966] | 4.066 [4.041, 4.112] | 175.1 | 129.8 | ok |
| cogzilla | 1,222.75 | 33.479 [32.880, 34.526] | 28.387 [28.258, 28.584] | 1,222.7 | 254.4 | ok |
| cogzilla-parts | 1,228.92 | 33.658 [33.038, 34.669] | 28.580 [28.409, 28.713] | 1,228.6 | 308.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,079.31 | 46.79 | skarve | no finite | none | -7,166.74 |
| skarve-skv | 7,079.31 | 46.79 | terrio | 54 | none | -5,356.83 |

### dem_02 · Elevation · 2 km radius · 4 CPUs

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.91 | — | 1.012 [0.936, 1.068] | 3.2 | 51.0 | ok |
| skarve-skv (P) | 2.84 | 0.988 [0.937, 1.068] | — | 3.1 | 50.9 | ok |
| exact-feature | 4.76 | 1.641 [1.592, 1.685] | 1.663 [1.540, 1.752] | 5.4 | 96.7 | ok |
| exact-raster | 89.53 | 30.935 [29.932, 32.140] | 31.621 [30.081, 32.531] | 336.2 | 286.1 | ok |
| gdal-feature | 4.58 | 1.576 [1.499, 1.644] | 1.614 [1.517, 1.653] | 5.3 | 96.0 | ok |
| gdal-raster | 93.77 | 32.573 [31.504, 34.685] | 33.215 [31.324, 34.471] | 271.1 | 311.8 | ok |
| terrio | 3.36 | 1.146 [1.085, 1.220] | 1.187 [1.107, 1.248] | 4.6 | 66.4 | ok |
| cogzilla | 16.81 | 5.721 [5.628, 6.034] | 5.998 [5.327, 6.159] | 17.6 | 228.8 | ok |
| cogzilla-parts | 18.30 | 6.213 [6.034, 6.605] | 6.350 [6.129, 6.788] | 19.1 | 281.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,436.11 | 111.45 | skarve | 18839 | none | -1,436.11 |
| skarve-skv | 1,436.11 | 111.45 | terrio | 2743 | none | -1,430.23 |

### dem_02 · Elevation · 2 km radius · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 2.75 | — | 1.009 [0.950, 1.123] | 2.7 | 51.5 | ok |
| skarve-skv (P) | 2.71 | 0.992 [0.891, 1.052] | — | 2.7 | 51.5 | ok |
| exact-feature | 5.07 | 1.831 [1.804, 1.918] | 1.874 [1.764, 2.048] | 5.1 | 95.1 | ok |
| exact-raster | 243.49 | 88.597 [85.236, 93.916] | 90.651 [87.442, 95.683] | 243.4 | 284.9 | ok |
| gdal-feature | 4.97 | 1.807 [1.753, 1.873] | 1.811 [1.747, 2.031] | 4.9 | 94.3 | ok |
| gdal-raster | 172.35 | 62.743 [61.540, 64.622] | 63.317 [61.977, 69.437] | 172.3 | 302.0 | ok |
| terrio | 2.92 | 1.064 [1.016, 1.127] | 1.084 [1.039, 1.145] | 2.9 | 66.6 | ok |
| cogzilla | 17.12 | 6.280 [5.960, 6.468] | 6.317 [6.147, 6.795] | 17.1 | 225.7 | ok |
| cogzilla-parts | 18.24 | 6.618 [6.491, 7.068] | 6.808 [6.566, 7.232] | 18.2 | 279.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,386.38 | 111.45 | skarve | 80922 | none | -3,385.71 |
| skarve-skv | 3,386.38 | 111.45 | terrio | 16518 | none | -3,382.52 |

### dem_12 · Elevation · 12 km radius · 4 CPUs

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 10.25 | — | 1.048 [1.042, 1.102] | 10.5 | 54.5 | ok |
| skarve-skv (P) | 9.74 | 0.954 [0.908, 0.960] | — | 10.0 | 51.4 | ok |
| exact-feature | 21.97 | 2.082 [1.963, 2.178] | 2.241 [2.102, 2.276] | 30.9 | 113.1 | ok |
| exact-raster | 171.77 | 16.706 [16.291, 17.092] | 17.697 [17.473, 17.865] | 613.2 | 335.5 | ok |
| gdal-feature | 17.98 | 1.725 [1.677, 1.798] | 1.846 [1.802, 1.872] | 28.1 | 117.3 | ok |
| gdal-raster | 104.51 | 10.134 [9.715, 10.401] | 10.741 [10.590, 10.844] | 282.2 | 319.2 | ok |
| terrio | 11.79 | 1.153 [1.089, 1.199] | 1.211 [1.151, 1.280] | 22.6 | 81.8 | ok |
| cogzilla | 125.35 | 12.099 [11.795, 12.359] | 12.941 [12.609, 13.083] | 132.2 | 291.9 | ok |
| cogzilla-parts | 125.68 | 12.307 [11.779, 12.378] | 12.904 [12.778, 13.043] | 133.3 | 348.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,436.11 | 111.45 | skarve | 2813 | none | -1,428.10 |
| skarve-skv | 1,436.11 | 111.45 | terrio | 699 | none | -1,408.71 |

### dem_12 · Elevation · 12 km radius · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.71 | — | 1.030 [1.014, 1.049] | 9.7 | 54.8 | ok |
| skarve-skv (P) | 9.37 | 0.971 [0.953, 0.986] | — | 9.3 | 51.7 | ok |
| exact-feature | 24.56 | 2.537 [2.490, 2.653] | 2.633 [2.546, 2.732] | 24.5 | 104.2 | ok |
| exact-raster | 410.19 | 42.494 [41.163, 42.799] | 44.027 [42.191, 44.611] | 410.0 | 328.4 | ok |
| gdal-feature | 25.20 | 2.582 [2.513, 2.659] | 2.675 [2.547, 2.767] | 25.2 | 109.7 | ok |
| gdal-raster | 185.00 | 19.023 [18.934, 19.318] | 19.710 [19.359, 20.070] | 185.0 | 311.6 | ok |
| terrio | 16.66 | 1.743 [1.692, 1.762] | 1.786 [1.749, 1.830] | 16.6 | 78.8 | ok |
| cogzilla | 124.98 | 12.900 [12.553, 13.053] | 13.333 [13.012, 13.533] | 124.7 | 276.6 | ok |
| cogzilla-parts | 125.17 | 12.975 [12.541, 13.209] | 13.453 [12.957, 13.641] | 125.1 | 326.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,386.38 | 111.45 | skarve | 9985 | none | -3,382.32 |
| skarve-skv | 3,386.38 | 111.45 | terrio | 465 | none | -3,290.51 |

### dem_35 · Elevation · 35 km radius · 4 CPUs

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.72 | — | 0.963 [0.930, 1.000] | 57.0 | 70.7 | ok |
| skarve-skv (P) | 21.63 | 1.039 [1.000, 1.075] | — | 56.8 | 54.1 | ok |
| exact-feature | 138.52 | 6.739 [6.328, 6.873] | 6.455 [6.315, 6.592] | 192.4 | 230.9 | ok |
| exact-raster | 238.67 | 11.459 [11.257, 11.759] | 11.122 [10.885, 11.274] | 653.7 | 407.4 | ok |
| gdal-feature | 133.32 | 6.465 [6.116, 6.605] | 6.218 [6.083, 6.328] | 204.7 | 216.0 | ok |
| gdal-raster | 319.26 | 15.412 [15.210, 15.677] | 14.714 [14.639, 15.033] | 748.1 | 489.8 | ok |
| terrio | 63.39 | 3.071 [2.926, 3.186] | 2.932 [2.889, 2.984] | 131.9 | 128.7 | ok |
| cogzilla | 793.24 | 38.283 [37.507, 39.248] | 36.697 [36.593, 37.474] | 833.3 | 562.6 | ok |
| cogzilla-parts | 796.14 | 38.424 [37.397, 39.474] | 37.034 [36.633, 37.308] | 837.8 | 616.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,436.11 | 111.45 | skarve | no finite | none | -1,445.78 |
| skarve-skv | 1,436.11 | 111.45 | terrio | 35 | none | -891.02 |

### dem_35 · Elevation · 35 km radius · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 47.05 | — | 1.016 [0.992, 1.022] | 47.0 | 67.9 | ok |
| skarve-skv (P) | 46.41 | 0.984 [0.979, 1.009] | — | 46.4 | 51.7 | ok |
| exact-feature | 168.53 | 3.604 [3.490, 3.646] | 3.624 [3.557, 3.681] | 168.5 | 203.0 | ok |
| exact-raster | 462.44 | 9.867 [9.751, 10.073] | 9.958 [9.896, 10.132] | 462.4 | 428.3 | ok |
| gdal-feature | 177.52 | 3.801 [3.746, 3.906] | 3.838 [3.800, 3.952] | 177.5 | 207.7 | ok |
| gdal-raster | 491.54 | 10.496 [10.252, 10.995] | 10.561 [10.380, 11.164] | 491.4 | 464.6 | ok |
| terrio | 101.23 | 2.152 [2.135, 2.200] | 2.189 [2.165, 2.208] | 101.2 | 123.6 | ok |
| cogzilla | 811.38 | 17.394 [17.011, 17.635] | 17.454 [17.327, 17.712] | 811.2 | 557.8 | ok |
| cogzilla-parts | 826.62 | 17.665 [17.559, 18.032] | 17.804 [17.701, 18.098] | 826.6 | 603.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,386.38 | 111.45 | skarve | 5279 | none | -3,380.45 |
| skarve-skv | 3,386.38 | 111.45 | terrio | 62 | none | -2,671.25 |

### dem_tiny · Elevation · 100 subpixel squares · 4 CPUs

Copernicus DEM · 100 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.93 | — | 1.063 [1.033, 1.086] | 9.2 | 53.7 | ok |
| skarve-skv (P) | 8.34 | 0.941 [0.921, 0.968] | — | 8.6 | 51.2 | ok |
| exact-feature | 16.26 | 1.821 [1.760, 1.847] | 1.925 [1.884, 1.987] | 16.3 | 97.3 | ok |
| exact-raster | 159.90 | 17.937 [17.660, 18.206] | 19.175 [18.512, 19.438] | 598.0 | 332.9 | ok |
| gdal-feature | 10.97 | 1.220 [1.173, 1.252] | 1.294 [1.271, 1.323] | 11.0 | 97.3 | ok |
| gdal-raster | 97.70 | 10.852 [10.656, 11.206] | 11.467 [11.414, 11.837] | 276.0 | 321.0 | ok |
| terrio | 6.62 | 0.742 [0.731, 0.808] | 0.811 [0.763, 0.873] | 15.9 | 72.3 | ok |
| cogzilla | 16.98 | 1.885 [1.856, 1.921] | 2.032 [1.970, 2.054] | 17.1 | 228.3 | ok |
| cogzilla-parts | 19.58 | 2.201 [2.162, 2.222] | 2.357 [2.264, 2.400] | 19.8 | 281.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 1,436.11 | 111.45 | skarve | 2416 | none | -1,429.18 |
| skarve-skv | 1,436.11 | 111.45 | terrio | no finite | none | -1,456.39 |

### dem_tiny · Elevation · 100 subpixel squares · 1 CPU

Copernicus DEM · 100 zones · 1 band · Sum, count, mean, min, max

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 8.42 | — | 1.033 [1.014, 1.048] | 8.4 | 53.6 | ok |
| skarve-skv (P) | 8.18 | 0.968 [0.954, 0.986] | — | 8.1 | 51.1 | ok |
| exact-feature | 16.40 | 1.944 [1.853, 1.997] | 1.988 [1.936, 2.046] | 16.3 | 97.5 | ok |
| exact-raster | 402.85 | 47.273 [45.045, 49.015] | 48.645 [46.438, 50.060] | 401.4 | 329.1 | ok |
| gdal-feature | 10.84 | 1.297 [1.236, 1.312] | 1.323 [1.286, 1.354] | 10.8 | 97.0 | ok |
| gdal-raster | 193.90 | 23.095 [22.643, 23.521] | 23.799 [23.608, 24.122] | 193.8 | 351.0 | ok |
| terrio | 10.29 | 1.213 [1.197, 1.258] | 1.255 [1.237, 1.279] | 10.3 | 70.6 | ok |
| cogzilla | 16.85 | 1.999 [1.916, 2.048] | 2.062 [1.985, 2.098] | 16.8 | 228.2 | ok |
| cogzilla-parts | 19.55 | 2.322 [2.283, 2.368] | 2.372 [2.343, 2.408] | 19.5 | 280.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,386.38 | 111.45 | skarve | 13779 | none | -3,383.23 |
| skarve-skv | 3,386.38 | 111.45 | terrio | 1607 | none | -3,358.59 |

## Established suite · [be-52048207364-0-compute](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • shard 0 • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Established suite, compute · [driver](https://github.com/FlorentCf/skarve/commit/fffac4dbbc63292d130bd21b9df5bd93e6a6bf27)

### horizon_wp1_sum_30km · Brussels 30 km population, 1 band(s), sum only · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 8.23 | — | 2.316 [2.287, 2.360] | 8.2 | 51.0 | ok |
| skarve-skv (P) | 3.56 | 0.432 [0.424, 0.437] | — | 3.6 | 47.8 | ok |
| exactextract-feature | 38.26 | 4.644 [4.519, 4.695] | 10.748 [10.447, 10.983] | 38.3 | 92.7 | ok |
| exactextract-raster | 96.43 | 11.680 [11.571, 11.988] | 27.164 [26.786, 27.759] | 96.4 | 170.8 | ok |
| gdal-zonal-frac-feature | 35.97 | 4.366 [4.307, 4.409] | 10.072 [9.996, 10.455] | 36.1 | 90.2 | ok |
| gdal-zonal-frac-raster | 103.95 | 12.599 [12.280, 12.761] | 29.129 [28.760, 29.737] | 104.2 | 190.4 | ok |
| terra-exact | 28,910.79 | — | — | 28,900.0 | 968.9 | different definition · different definition, ellipsoidal cell area |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 285.99 | 9.18 | skarve-native | 62 | none | -224.84 |
| skarve-skv | 285.99 | 9.18 | gdal-zonal-frac-feature | 9 | 9 | 134.03 |

### horizon_wp20_sum_03km · Brussels 3 km population, 20 band(s), sum only · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 43.93 | — | 4.432 [4.402, 4.453] | 43.9 | 64.0 | ok |
| skarve-skv (P) | 9.89 | 0.226 [0.225, 0.227] | — | 9.9 | 49.5 | ok |
| exactextract-feature | 82.75 | 1.883 [1.873, 1.897] | 8.334 [8.250, 8.417] | 82.8 | 119.4 | ok |
| exactextract-raster | 1,210.65 | 27.581 [27.352, 27.893] | 122.262 [120.270, 123.911] | 1,210.6 | 804.1 | ok |
| gdal-zonal-frac-feature | 75.59 | 1.723 [1.714, 1.732] | 7.640 [7.596, 7.678] | 75.8 | 116.8 | ok |
| gdal-zonal-frac-raster | 1,094.66 | 24.855 [24.583, 25.455] | 110.424 [108.538, 112.055] | 1,094.8 | 245.5 | ok |
| terra-exact | 165.71 | — | — | 166.0 | 181.2 | different definition · different definition, ellipsoidal cell area |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,161.21 | 183.23 | skarve-native | 152 | none | -4,719.74 |
| skarve-skv | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 79 | none | -4,305.32 |

### catI_mt_wc_batch_hex_1000 · Multi-Core Scaling — ESA WorldCover 10m 1,000 Hex Grid Batch · 4 CPUs

ESA WorldCover · 1,000 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 182.66 | — | 0.705 [0.701, 0.716] | 516.4 | 232.0 | ok |
| skarve-skv-mt (P) | 258.58 | 1.418 [1.397, 1.427] | — | 661.5 | 168.2 | ok |
| gdal-zonal-frac-mt | 3,432.85 | 18.771 [18.565, 18.948] | 13.276 [13.211, 13.300] | 3,921.4 | 253.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 9,241.81 | 61.79 | skarve-native-mt | no finite | none | -10,227.00 |
| skarve-skv-mt | 9,241.81 | 61.79 | gdal-zonal-frac-mt | 3 | 3 | 32,012.57 |

### catI_mt_wc_batch_hex_1000 · Multi-Core Scaling — ESA WorldCover 10m 1,000 Hex Grid Batch · 1 CPU

ESA WorldCover · 1,000 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| skarve-native | 345.20 | — | 345.2 | 226.2 | ok |
| exactextract-raster | 4,627.56 | 13.406 [13.324, 13.455] | 4,627.3 | 226.2 | ok |

### catI_mt_wc_48km · Multi-Core Scaling — ESA WorldCover 10m 48 km Catchment (~116M cells) · 4 CPUs

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 28.73 | — | 1.847 [1.831, 1.870] | 90.8 | 69.8 | ok |
| skarve-skv-mt (P) | 15.54 | 0.542 [0.535, 0.546] | — | 30.4 | 49.7 | ok |
| gdal-zonal-frac-mt | 3,070.11 | 107.137 [106.068, 108.114] | 198.057 [195.707, 198.950] | 3,376.3 | 456.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 9,241.81 | 61.79 | skarve-native-mt | 701 | none | -9,070.84 |
| skarve-skv-mt | 9,241.81 | 61.79 | gdal-zonal-frac-mt | 4 | 4 | 30,394.88 |

### catI_mt_wc_48km · Multi-Core Scaling — ESA WorldCover 10m 48 km Catchment (~116M cells) · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| skarve-native | 61.30 | — | 61.3 | 69.0 | ok |
| exactextract-feature | 3,924.20 | 63.887 [63.340, 64.709] | 3,924.0 | 400.6 | ok |

### catH_sum_only_vs_terra_dem · Sum-Only Fast Path — Copernicus DEM 30m Belgian Municipalities (incl. R terra) · 1 CPU

Copernicus DEM · 545 zones · 1 band · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 527.53 | — | 0.915 [0.912, 0.922] | 527.5 | 130.1 | ok |
| skarve-skv (P) | 575.70 | 1.093 [1.084, 1.096] | — | 575.6 | 140.8 | ok |
| exactextract-feature | 2,295.01 | 4.354 [4.322, 4.359] | 3.978 [3.937, 4.001] | 2,294.8 | 220.3 | ok |
| exactextract-raster | 2,277.30 | 4.303 [4.273, 4.326] | 3.941 [3.921, 3.956] | 2,277.2 | 350.0 | ok |
| gdal-zonal-frac-feature | 1,701.64 | 3.223 [3.209, 3.235] | 2.950 [2.935, 2.969] | 1,701.9 | 221.7 | ok |
| gdal-zonal-frac-raster | 1,468.19 | 2.773 [2.761, 2.794] | 2.547 [2.534, 2.557] | 1,468.4 | 372.9 | ok |
| terra-exact | — | — | — | — | — | timeout · warm-up failed · Timed out after 90s |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,549.80 | 94.66 | skarve-native | no finite | none | -3,183.24 |
| skarve-skv | 2,549.80 | 94.66 | gdal-zonal-frac-raster | 3 | 3 | 9,032.13 |

### catH_sum_only_vs_terra_single_dem · Sum-Only Fast Path — Copernicus DEM 30m Medium 12 km (incl. R terra) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 9.59 | — | 2.143 [2.112, 2.192] | 9.6 | 51.5 | ok |
| skarve-skv (P) | 4.45 | 0.467 [0.456, 0.474] | — | 4.5 | 47.7 | ok |
| exactextract-feature | 46.50 | 4.862 [4.802, 4.923] | 10.469 [10.225, 10.594] | 46.5 | 96.0 | ok |
| gdal-zonal-frac-feature | 43.41 | 4.526 [4.487, 4.598] | 9.770 [9.644, 9.920] | 43.6 | 94.7 | ok |
| terra-exact | 83,620.91 | — | — | 83,584.0 | 1,593.3 | different definition · different definition, ellipsoidal cell area |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,549.80 | 94.66 | skarve-native | 496 | none | -2,483.35 |
| skarve-skv | 2,549.80 | 94.66 | gdal-zonal-frac-feature | 66 | none | -2,042.84 |

### catH_adv_high_vertex_wc · Adversarial: High-Vertex 6,000-pt Jagged Polygon (WorldCover 10m) · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 23.74 | — | 0.804 [0.795, 0.812] | 23.7 | 67.2 | ok |
| skarve-skv (P) | 29.59 | 1.244 [1.232, 1.257] | — | 29.5 | 49.6 | ok |
| skarve-skv-nosum (P) | 33.59 | 1.415 [1.396, 1.424] | — | 33.6 | 54.2 | ok |
| exactextract-feature | 433.60 | 18.254 [17.955, 18.428] | 14.674 [14.462, 14.806] | 433.6 | 323.5 | ok |
| gdal-zonal-frac-feature | 396.93 | 16.659 [16.582, 16.757] | 13.401 [13.271, 13.523] | 397.2 | 296.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 9,241.81 | 61.79 | skarve-native | no finite | none | -9,316.87 |
| skarve-skv | 9,241.81 | 61.79 | gdal-zonal-frac-feature | 26 | none | -4,466.29 |
| skarve-skv-nosum | 9,241.81 | 61.79 | skarve-native | no finite | none | -9,368.92 |
| skarve-skv-nosum | 9,241.81 | 61.79 | gdal-zonal-frac-feature | 26 | none | -4,518.33 |

### catG2_live_s3_worldcover · Live AWS S3 HTTPS — ESA WorldCover 10m COG (Antwerp 10 km) · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https · warm

| Setting | ms | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- |
| skarve-native-http-default | 3,488.50 | 26.6 | 64.7 | ok |
| skarve-native-http-tuned | 1,146.03 | 20.1 | 60.8 | ok |
| exactextract-feature | 1,573.23 | 242.8 | 198.4 | ok |
| gdal-zonal-frac-feature | 1,587.85 | 227.2 | 195.6 | ok |
| rasterio-mask | 1,498.74 | 120.1 | 229.8 | different definition · different definition, binary inclusion, shape check only |

### catD_wp20_repeated_25 · WorldPop 20-Band Demographics — 25 repeated catchments (all 20 bands, persistent) · 1 CPU

WorldPop · Belgium age and sex · 25 zones · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 675.58 | — | 1.591 [1.580, 1.600] | 675.5 | 69.5 | ok |
| skarve-skv (P) | 424.85 | 0.628 [0.625, 0.633] | — | 424.8 | 54.6 | ok |
| skarve-skv-rowgroup (P) | 541.29 | 0.801 [0.799, 0.803] | — | 541.3 | 52.7 | ok |
| exactextract-feature | 1,167.92 | 1.729 [1.723, 1.738] | 2.749 [2.738, 2.768] | 1,167.8 | 191.7 | ok |
| gdal-zonal-frac-feature | 974.99 | 1.443 [1.438, 1.447] | 2.295 [2.281, 2.304] | 975.3 | 169.2 | ok |
| gdal-zonal-default | 952.52 | — | — | 952.8 | 167.4 | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 1,053.62 | — | — | 1,053.5 | 203.8 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,161.21 | 183.23 | skarve-native | 21 | none | -1,902.77 |
| skarve-skv | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 10 | 10 | 1,986.98 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | skarve-native | 51 | none | -5,039.94 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | gdal-zonal-frac-feature | 16 | none | -1,150.20 |

### catAB_wp20_single_medium · WorldPop 20-Band Demographics — Medium 15 km catchment (all 20 bands) · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 45.37 | — | 1.620 [1.610, 1.626] | 45.4 | 63.6 | ok |
| skarve-skv (P) | 27.98 | 0.617 [0.615, 0.621] | — | 28.0 | 49.3 | ok |
| skarve-skv-nosum (P) | 24.21 | 0.534 [0.529, 0.536] | — | 24.2 | 47.6 | ok |
| skarve-skv-rowgroup (P) | 45.37 | 0.999 [0.990, 1.002] | — | 45.4 | 51.3 | ok |
| exactextract-feature | 100.92 | 2.220 [2.209, 2.236] | 3.591 [3.566, 3.638] | 100.9 | 129.2 | ok |
| gdal-zonal-frac-feature | 85.20 | 1.878 [1.874, 1.883] | 3.038 [3.019, 3.052] | 85.5 | 116.7 | ok |
| terra-exact | 3,258.14 | — | — | 3,256.0 | 360.3 | different definition · different definition, ellipsoidal cell area |
| gdal-zonal-default | 83.43 | — | — | 83.6 | 116.3 | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 148.74 | — | — | 148.7 | 91.3 | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 92.94 | — | — | 92.9 | 128.2 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,161.21 | 183.23 | skarve-native | 297 | none | -4,935.67 |
| skarve-skv | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 91 | none | -4,417.90 |
| skarve-skv-nosum | 5,161.21 | 183.23 | skarve-native | 244 | none | -4,885.52 |
| skarve-skv-nosum | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 85 | none | -4,367.75 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | skarve-native | 13571871 | none | -6,784.71 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | gdal-zonal-frac-feature | 171 | none | -6,266.93 |

### catAB_wp20_single_small · WorldPop 20-Band Demographics — Small 3 km catchment (all 20 bands) · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 43.83 | — | 4.438 [4.393, 4.464] | 43.8 | 63.6 | ok |
| skarve-skv (P) | 9.87 | 0.225 [0.224, 0.228] | — | 9.9 | 49.2 | ok |
| skarve-skv-nosum (P) | 8.31 | 0.189 [0.187, 0.190] | — | 8.3 | 47.4 | ok |
| skarve-skv-rowgroup (P) | 17.19 | 0.391 [0.388, 0.392] | — | 17.2 | 51.4 | ok |
| exactextract-feature | 83.21 | 1.898 [1.878, 1.907] | 8.383 [8.323, 8.513] | 83.2 | 119.4 | ok |
| gdal-zonal-frac-feature | 75.97 | 1.728 [1.718, 1.740] | 7.668 [7.594, 7.788] | 76.2 | 116.6 | ok |
| terra-exact | 169.34 | — | — | 169.0 | 181.2 | different definition · different definition, ellipsoidal cell area |
| gdal-zonal-default | 75.98 | — | — | 76.2 | 115.8 | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 122.39 | — | — | 122.4 | 90.8 | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 77.30 | — | — | 77.3 | 117.0 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,161.21 | 183.23 | skarve-native | 153 | none | -4,718.81 |
| skarve-skv | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 79 | none | -4,302.75 |
| skarve-skv-nosum | 5,161.21 | 183.23 | skarve-native | 146 | none | -4,698.25 |
| skarve-skv-nosum | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 77 | none | -4,282.19 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | skarve-native | 255 | none | -6,437.88 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | gdal-zonal-frac-feature | 116 | none | -6,021.82 |

### catAB_wp1_single_medium · WorldPop 100m Belgium — Medium catchment (15 km radius, 1 band) · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 3.88 | — | 1.387 [1.376, 1.404] | 3.9 | 48.5 | ok |
| skarve-skv (P) | 2.80 | 0.721 [0.712, 0.727] | — | 2.8 | 47.5 | ok |
| skarve-skv-nosum (P) | 2.77 | 0.710 [0.701, 0.719] | — | 2.8 | 47.4 | ok |
| exactextract-feature | 23.64 | 6.055 [5.928, 6.106] | 8.397 [8.305, 8.560] | 23.6 | 84.0 | ok |
| gdal-zonal-frac-feature | 21.58 | 5.538 [5.413, 5.651] | 7.714 [7.589, 7.831] | 21.8 | 80.5 | ok |
| terra-exact | 2,996.33 | — | — | 2,996.0 | 360.3 | different definition · different definition, ellipsoidal cell area |
| gdal-zonal-default | 20.18 | — | — | 20.4 | 79.8 | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 16.16 | — | — | 16.2 | 90.1 | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 22.35 | — | — | 22.3 | 81.8 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 285.99 | 9.18 | skarve-native | 265 | none | -271.75 |
| skarve-skv | 285.99 | 9.18 | gdal-zonal-frac-feature | 16 | none | -41.76 |
| skarve-skv-nosum | 285.99 | 9.18 | skarve-native | 258 | none | -271.22 |
| skarve-skv-nosum | 285.99 | 9.18 | gdal-zonal-frac-feature | 16 | none | -41.23 |

### catAB_dem_single_large_cold_os · Copernicus DEM 30m — Large 35 km (Verified Cold OS Page Cache) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · cold

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 67.77 | — | 1.924 [1.909, 1.934] | 53.4 | 63.8 | ok |
| skarve-skv (P) | 35.22 | 0.520 [0.517, 0.524] | — | 14.7 | 47.2 | ok |
| exactextract-feature | 298.27 | 4.403 [4.378, 4.467] | 8.477 [8.446, 8.581] | 257.3 | 188.8 | ok |
| gdal-zonal-frac-feature | 281.02 | 4.143 [4.106, 4.176] | 7.977 [7.856, 8.042] | 244.1 | 206.6 | ok |
| gdal-zonal-default | 188.43 | — | — | 152.9 | 190.3 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,549.80 | 94.66 | skarve-native | 79 | none | -2,130.61 |
| skarve-skv | 2,549.80 | 94.66 | gdal-zonal-frac-feature | 11 | 11 | 641.08 |

## Established suite · [be-52048207364-2-compute](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • shard 2 • AMD EPYC 9V45 96-Core Processor • CPUs [0, 1, 2, 3] · Established suite, compute · [driver](https://github.com/FlorentCf/skarve/commit/fffac4dbbc63292d130bd21b9df5bd93e6a6bf27)

### horizon_wp1_sum_03km · Brussels 3 km population, 1 band(s), sum only · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 3.35 | — | 2.029 [1.988, 2.055] | 3.4 | 48.6 | ok |
| skarve-skv (P) | 1.66 | 0.493 [0.487, 0.503] | — | 1.7 | 47.6 | ok |
| exactextract-feature | 17.49 | 5.221 [5.191, 5.308] | 10.576 [10.483, 10.713] | 17.5 | 83.2 | ok |
| exactextract-raster | 78.91 | 23.503 [23.313, 23.683] | 47.382 [47.003, 47.888] | 78.9 | 169.5 | ok |
| gdal-zonal-frac-feature | 16.33 | 4.855 [4.836, 4.957] | 9.889 [9.742, 9.949] | 16.5 | 80.6 | ok |
| gdal-zonal-frac-raster | 93.50 | 27.927 [27.705, 28.401] | 56.525 [55.735, 57.675] | 93.7 | 190.4 | ok |
| terra-exact | 87.66 | — | — | 87.0 | 165.5 | different definition · different definition, ellipsoidal cell area |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 268.10 | 9.18 | skarve-native | 158 | none | -246.07 |
| skarve-skv | 268.10 | 9.18 | gdal-zonal-frac-feature | 19 | none | -77.18 |

### catI_mt_dem_batch_admin · Multi-Core Scaling — Copernicus DEM 30m Belgian Municipalities Batch · 4 CPUs

Copernicus DEM · 545 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 268.71 | — | 0.866 [0.860, 0.875] | 521.1 | 150.8 | ok |
| skarve-skv-mt (P) | 309.67 | 1.155 [1.143, 1.163] | — | 599.0 | 156.3 | ok |
| gdal-zonal-frac-mt | 892.93 | 3.323 [3.313, 3.339] | 2.888 [2.868, 2.908] | 1,309.1 | 353.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 2,545.83 | 94.66 | skarve-native-mt | no finite | none | -3,081.00 |
| skarve-skv-mt | 2,545.83 | 94.66 | gdal-zonal-frac-mt | 5 | 5 | 5,049.49 |

### catI_mt_dem_batch_admin · Multi-Core Scaling — Copernicus DEM 30m Belgian Municipalities Batch · 1 CPU

Copernicus DEM · 545 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| skarve-native | 442.32 | — | 442.3 | 128.6 | ok |
| exactextract-raster | 1,705.35 | 3.858 [3.843, 3.901] | 1,705.2 | 349.9 | ok |

### catH_sum_only_vs_terra_wp20 · Sum-Only Fast Path — WorldPop 20-Band Belgian Municipalities (incl. R terra) · 1 CPU

WorldPop · Belgium age and sex · 589 zones · 20 bands · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 774.42 | — | 1.062 [1.056, 1.071] | 774.3 | 132.7 | ok |
| skarve-skv (P) | 727.91 | 0.941 [0.934, 0.947] | — | 727.9 | 132.1 | ok |
| skarve-skv-rowgroup (P) | 2,612.38 | 3.371 [3.360, 3.381] | — | 2,612.2 | 132.0 | ok |
| exactextract-feature | 8,104.95 | 10.457 [10.433, 10.523] | 11.130 [11.100, 11.165] | 8,103.7 | 223.1 | ok |
| exactextract-raster | 1,913.34 | 2.475 [2.462, 2.492] | 2.626 [2.618, 2.634] | 1,913.2 | 853.1 | ok |
| gdal-zonal-frac-feature | 7,015.02 | 9.059 [8.987, 9.106] | 9.628 [9.572, 9.642] | 7,014.2 | 215.1 | ok |
| gdal-zonal-frac-raster | 3,876.82 | 5.000 [4.971, 5.030] | 5.320 [5.273, 5.332] | 3,876.9 | 298.8 | ok |
| terra-exact | — | — | — | — | — | timeout · warm-up failed · Timed out after 90s |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,977.93 | 183.23 | skarve-native | 108 | none | -4,391.09 |
| skarve-skv | 4,977.93 | 183.23 | exactextract-raster | 5 | 5 | 10,522.89 |
| skarve-skv-rowgroup | 6,196.71 | 170.22 | skarve-native | no finite | none | -30,117.81 |
| skarve-skv-rowgroup | 6,196.71 | 170.22 | exactextract-raster | no finite | none | -15,203.83 |

### catF_wc_scale_48km · ESA WorldCover 10m — Concentric Circle Scaling r=48 km · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 50.97 | — | 2.094 [2.087, 2.110] | 51.0 | 68.8 | ok |
| skarve-skv (P) | 24.37 | 0.478 [0.474, 0.479] | — | 24.4 | 48.0 | ok |
| skarve-skv-nosum (P) | 283.46 | 5.559 [5.450, 5.595] | — | 283.4 | 77.5 | ok |
| exactextract-feature | 2,918.15 | 57.397 [55.652, 58.275] | 120.062 [118.483, 122.649] | 2,917.7 | 400.6 | ok |
| gdal-zonal-frac-feature | 2,219.47 | 43.238 [42.749, 44.227] | 90.582 [90.162, 92.205] | 2,219.3 | 465.2 | ok |
| gdal-zonal-default | 673.05 | — | — | 673.3 | 349.3 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,766.10 | 61.79 | skarve-native | 292 | none | -7,396.61 |
| skarve-skv | 7,766.10 | 61.79 | gdal-zonal-frac-feature | 4 | 4 | 21,109.73 |
| skarve-skv-nosum | 7,766.10 | 61.79 | skarve-native | no finite | none | -10,782.97 |
| skarve-skv-nosum | 7,766.10 | 61.79 | gdal-zonal-frac-feature | 5 | 4 | 17,723.37 |

### catF_wc_scale_10km · ESA WorldCover 10m — Concentric Circle Scaling r=10 km · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 10.27 | — | 1.758 [1.732, 1.767] | 10.3 | 61.1 | ok |
| skarve-skv (P) | 5.90 | 0.569 [0.566, 0.577] | — | 5.9 | 47.5 | ok |
| skarve-skv-nosum (P) | 15.18 | 1.476 [1.468, 1.485] | — | 15.2 | 49.1 | ok |
| exactextract-feature | 160.84 | 15.585 [15.350, 15.717] | 27.271 [26.864, 27.534] | 160.8 | 192.9 | ok |
| gdal-zonal-frac-feature | 157.90 | 15.301 [15.230, 15.410] | 26.840 [26.576, 27.185] | 158.1 | 189.7 | ok |
| gdal-zonal-default | 71.03 | — | — | 71.3 | 161.1 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,766.10 | 61.79 | skarve-native | 1776 | none | -7,706.49 |
| skarve-skv | 7,766.10 | 61.79 | gdal-zonal-frac-feature | 52 | none | -5,779.80 |
| skarve-skv-nosum | 7,766.10 | 61.79 | skarve-native | no finite | none | -7,828.11 |
| skarve-skv-nosum | 7,766.10 | 61.79 | gdal-zonal-frac-feature | 55 | none | -5,901.42 |

### catE_wp20_batch_hex_1000 · WorldPop 20-Band Demographics — 1,000 Contiguous Hex Grid (20 bands) · 1 CPU

WorldPop · Belgium age and sex · 1,000 zones · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 596.90 | — | 1.061 [1.054, 1.065] | 596.9 | 97.0 | ok |
| skarve-skv (P) | 561.50 | 0.942 [0.939, 0.948] | — | 561.5 | 96.6 | ok |
| skarve-skv-rowgroup (P) | 750.96 | 1.261 [1.252, 1.268] | — | 750.9 | 96.9 | ok |
| exactextract-feature | 2,954.57 | 4.943 [4.930, 4.992] | 5.265 [5.236, 5.316] | 2,954.2 | 188.1 | ok |
| exactextract-raster | 1,777.90 | 2.980 [2.935, 3.003] | 3.161 [3.108, 3.191] | 1,777.7 | 807.2 | ok |
| gdal-zonal-frac-feature | 1,930.27 | 3.247 [3.207, 3.259] | 3.438 [3.393, 3.461] | 1,930.4 | 181.8 | ok |
| gdal-zonal-frac-raster | 3,628.52 | 6.109 [6.003, 6.145] | 6.486 [6.395, 6.544] | 3,628.5 | 256.0 | ok |
| gdal-zonal-default | 1,817.04 | — | — | 1,817.2 | 181.2 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,977.93 | 183.23 | skarve-native | 141 | none | -4,540.06 |
| skarve-skv | 4,977.93 | 183.23 | exactextract-raster | 5 | 5 | 10,489.65 |
| skarve-skv-rowgroup | 6,196.71 | 170.22 | skarve-native | no finite | none | -8,191.36 |
| skarve-skv-rowgroup | 6,196.71 | 170.22 | exactextract-raster | 7 | 7 | 6,838.35 |

### catAB_dem_single_medium · Copernicus DEM 30m — Medium catchment (12 km radius) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 8.85 | — | 2.070 [2.057, 2.090] | 8.8 | 51.1 | ok |
| skarve-skv (P) | 4.27 | 0.483 [0.478, 0.486] | — | 4.3 | 47.4 | ok |
| skarve-skv-nosum (P) | 7.92 | 0.892 [0.881, 0.898] | — | 7.9 | 47.6 | ok |
| exactextract-feature | 38.47 | 4.337 [4.285, 4.389] | 9.028 [8.939, 9.136] | 38.5 | 96.1 | ok |
| gdal-zonal-frac-feature | 36.68 | 4.157 [4.109, 4.192] | 8.644 [8.566, 8.726] | 36.9 | 94.8 | ok |
| terra-exact | 11,734.73 | — | — | 11,683.0 | 1,592.7 | different definition · different definition, ellipsoidal cell area |
| gdal-zonal-default | 29.77 | — | — | 30.0 | 92.1 | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 27.42 | — | — | 27.4 | 99.8 | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 33.35 | — | — | 33.3 | 99.0 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,545.83 | 94.66 | skarve-native | 557 | none | -2,485.73 |
| skarve-skv | 2,545.83 | 94.66 | gdal-zonal-frac-feature | 79 | none | -2,120.94 |
| skarve-skv-nosum | 2,545.83 | 94.66 | skarve-native | 2742 | none | -2,533.30 |
| skarve-skv-nosum | 2,545.83 | 94.66 | gdal-zonal-frac-feature | 89 | none | -2,168.51 |

## Established suite · [be-52048207364-1-compute](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • shard 1 • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Established suite, compute · [driver](https://github.com/FlorentCf/skarve/commit/fffac4dbbc63292d130bd21b9df5bd93e6a6bf27)

### catI_mt_wp20_batch_admin · Multi-Core Scaling — WorldPop 20-Band Belgian Municipalities Batch · 4 CPUs

WorldPop · Belgium age and sex · 589 zones · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 509.95 | — | 1.006 [1.002, 1.013] | 1,176.5 | 149.5 | — | — | ok |
| skarve-skv-mt (P) | 506.84 | 0.994 [0.987, 0.998] | — | 1,155.4 | 148.1 | — | — | ok |
| gdal-zonal-frac-mt | 4,806.10 | 9.434 [9.363, 9.475] | 9.482 [9.447, 9.519] | 6,395.9 | 211.6 | — | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 5,026.70 | 183.23 | skarve-native-mt | 1612 | none | -4,987.13 |
| skarve-skv-mt | 5,026.70 | 183.23 | gdal-zonal-frac-mt | 2 | 2 | 50,914.29 |

### catI_mt_wp20_batch_admin · Multi-Core Scaling — WorldPop 20-Band Belgian Municipalities Batch · 1 CPU

WorldPop · Belgium age and sex · 589 zones · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 921.76 | — | 921.7 | 138.0 | — | — | ok |
| exactextract-raster | 2,553.07 | 2.778 [2.758, 2.793] | 2,552.9 | 853.1 | — | — | ok |

### catI_mt_wp20_large_45km · Multi-Core Scaling — WorldPop 20-Band Large 45 km Catchment · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 52.33 | — | 2.450 [2.432, 2.463] | 196.7 | 66.7 | — | — | ok |
| skarve-skv-mt (P) | 21.34 | 0.408 [0.406, 0.411] | — | 76.3 | 49.8 | — | — | ok |
| gdal-zonal-frac-mt | 178.55 | 3.411 [3.394, 3.443] | 8.372 [8.311, 8.440] | 391.7 | 155.6 | — | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 5,026.70 | 183.23 | skarve-native-mt | 163 | none | -4,625.16 |
| skarve-skv-mt | 5,026.70 | 183.23 | gdal-zonal-frac-mt | 32 | none | -2,984.33 |

### catI_mt_wp20_large_45km · Multi-Core Scaling — WorldPop 20-Band Large 45 km Catchment · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 156.86 | — | 156.9 | 64.1 | — | — | ok |
| exactextract-feature | 403.15 | 2.572 [2.557, 2.590] | 403.1 | 254.1 | — | — | ok |

### catI_mt_dem_large_35km · Multi-Core Scaling — Copernicus DEM 30m Large 35 km (~4.3M cells) · 4 CPUs

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 18.93 | — | 3.012 [2.953, 3.039] | 64.1 | 66.4 | — | — | ok |
| skarve-skv-mt (P) | 6.30 | 0.332 [0.329, 0.339] | — | 13.2 | 49.4 | — | — | ok |
| gdal-zonal-frac-mt | 180.54 | 9.479 [9.367, 9.696] | 28.664 [28.332, 28.872] | 274.2 | 192.2 | — | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 2,477.03 | 94.66 | skarve-native-mt | 197 | none | -2,312.27 |
| skarve-skv-mt | 2,477.03 | 94.66 | gdal-zonal-frac-mt | 15 | none | -214.01 |

### catI_mt_dem_large_35km · Multi-Core Scaling — Copernicus DEM 30m Large 35 km (~4.3M cells) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 47.30 | — | 47.3 | 64.8 | — | — | ok |
| exactextract-feature | 247.59 | 5.235 [5.157, 5.270] | 247.6 | 190.4 | — | — | ok |

### catH_adv_single_band_rowgroup · Adversarial: Single-Band Query on 20-Band Row-Group SKV (Over-Read Penalty) · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 4.16 | — | 1.369 [1.349, 1.380] | 4.2 | 48.9 | — | — | ok |
| skarve-skv (P) | 3.05 | 0.731 [0.725, 0.741] | — | 3.0 | 47.8 | — | — | ok |
| skarve-skv-rowgroup (P) | 34.99 | 8.409 [8.338, 8.438] | — | 35.0 | 50.2 | — | — | ok |
| exactextract-feature | 24.27 | 5.817 [5.776, 5.857] | 7.985 [7.892, 8.003] | 24.3 | 83.8 | — | — | ok |
| gdal-zonal-frac-feature | 22.01 | 5.296 [5.233, 5.375] | 7.254 [7.160, 7.356] | 22.2 | 80.6 | — | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,026.70 | 183.23 | skarve-native | 4512 | none | -5,012.13 |
| skarve-skv | 5,026.70 | 183.23 | gdal-zonal-frac-feature | 266 | none | -4,778.40 |
| skarve-skv-rowgroup | 6,676.62 | 170.22 | skarve-native | no finite | none | -7,077.19 |
| skarve-skv-rowgroup | 6,676.62 | 170.22 | gdal-zonal-frac-feature | no finite | none | -6,843.45 |

### catG_http35ms_dem_large · Metered HTTP (35 ms WAN RTT) — Copernicus DEM 30m Large 35 km · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · metered_http · warm · 35 ms delay

| Setting | ms | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-http-default | 830.23 | 69.6 | 74.1 | 19.00 | 14,994.58 | ok |
| skarve-native-http-tuned | 242.44 | 63.0 | 77.2 | 13.00 | 15,019.02 | ok |
| skarve-skv-http (P) | 771.72 | 26.7 | 54.7 | 77.00 | 2,392.71 | ok |
| exactextract-feature | 959.60 | 279.8 | 218.2 | 24.00 | 22,216.45 | ok |
| gdal-zonal-frac-feature | 950.43 | 268.7 | 238.9 | 24.00 | 22,216.45 | ok |
| rasterio-mask | 873.91 | 193.0 | 257.7 | 24.00 | 22,216.45 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-http | 2,477.03 | 94.66 | skarve-native-http-default | 43 | none | -1,829.35 |
| skarve-skv-http | 2,477.03 | 94.66 | skarve-native-http-tuned | no finite | none | -9,402.62 |
| skarve-skv-http | 2,477.03 | 94.66 | gdal-zonal-frac-feature | 14 | none | -286.09 |

### catF_wc_scale_25km · ESA WorldCover 10m — Concentric Circle Scaling r=25 km · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 24.40 | — | 1.840 [1.824, 1.842] | 24.4 | 65.1 | — | — | ok |
| skarve-skv (P) | 13.27 | 0.543 [0.543, 0.548] | — | 13.3 | 48.0 | — | — | ok |
| skarve-skv-nosum (P) | 81.48 | 3.343 [3.326, 3.365] | — | 81.5 | 56.5 | — | — | ok |
| exactextract-feature | 1,161.87 | 47.615 [47.436, 47.925] | 87.574 [87.017, 87.887] | 1,161.8 | 355.5 | — | — | ok |
| gdal-zonal-frac-feature | 981.90 | 40.288 [39.951, 40.594] | 74.101 [73.378, 74.348] | 982.1 | 428.2 | — | — | ok |
| gdal-zonal-default | 319.20 | — | — | 319.4 | 270.0 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8,812.37 | 61.79 | skarve-native | 792 | none | -8,668.16 |
| skarve-skv | 8,812.37 | 61.79 | gdal-zonal-frac-feature | 10 | 10 | 3,781.72 |
| skarve-skv-nosum | 8,812.37 | 61.79 | skarve-native | no finite | none | -9,555.34 |
| skarve-skv-nosum | 8,812.37 | 61.79 | gdal-zonal-frac-feature | 10 | 10 | 2,894.54 |

### catE_dem_batch_admin · Copernicus DEM 30m — All Belgian Municipalities Batch · 1 CPU

Copernicus DEM · 545 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 532.59 | — | 0.913 [0.910, 0.916] | 532.5 | 128.6 | — | — | ok |
| skarve-skv (P) | 583.66 | 1.095 [1.091, 1.099] | — | 583.6 | 140.4 | — | — | ok |
| skarve-skv-nosum (P) | 853.89 | 1.604 [1.596, 1.611] | — | 853.8 | 128.8 | — | — | ok |
| exactextract-feature | 2,319.35 | 4.355 [4.338, 4.370] | 3.976 [3.964, 3.985] | 2,319.2 | 220.5 | — | — | ok |
| exactextract-raster | 2,287.58 | 4.295 [4.271, 4.308] | 3.921 [3.900, 3.934] | 2,287.4 | 349.9 | — | — | ok |
| gdal-zonal-frac-feature | 1,723.96 | 3.232 [3.219, 3.248] | 2.951 [2.942, 2.960] | 1,724.2 | 221.5 | — | — | ok |
| gdal-zonal-frac-raster | 1,480.67 | 2.783 [2.755, 2.794] | 2.532 [2.530, 2.544] | 1,480.9 | 372.7 | — | — | ok |
| gdal-zonal-default | 1,068.62 | — | — | 1,068.9 | 222.1 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 2,792.75 | — | — | 2,792.6 | 136.5 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 1,618.90 | — | — | 1,618.1 | 218.9 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,477.03 | 94.66 | skarve-native | no finite | none | -3,119.41 |
| skarve-skv | 2,477.03 | 94.66 | gdal-zonal-frac-raster | 3 | 3 | 9,186.27 |
| skarve-skv-nosum | 2,477.03 | 94.66 | skarve-native | no finite | none | -6,631.68 |
| skarve-skv-nosum | 2,477.03 | 94.66 | gdal-zonal-frac-raster | 4 | 4 | 5,674.01 |

### catD_wc_repeated_25 · ESA WorldCover 10m (1.3B px) — 25 repeated catchments (persistent session) · 1 CPU

ESA WorldCover · 25 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 100.56 | — | 0.858 [0.850, 0.866] | 100.6 | 66.2 | — | — | ok |
| skarve-skv (P) | 117.26 | 1.166 [1.155, 1.177] | — | 117.3 | 49.0 | — | — | ok |
| skarve-skv-nosum (P) | 322.50 | 3.199 [3.181, 3.217] | — | 322.5 | 51.7 | — | — | ok |
| exactextract-feature | 4,225.80 | 41.960 [41.659, 42.212] | 36.053 [35.748, 36.238] | 4,225.3 | 421.3 | — | — | ok |
| gdal-zonal-frac-feature | 3,960.40 | 39.407 [38.843, 39.711] | 33.814 [33.302, 34.235] | 3,960.2 | 414.5 | — | — | ok |
| gdal-zonal-default | 1,283.85 | — | — | 1,284.1 | 353.9 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 1,610.45 | — | — | 1,610.3 | 443.7 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8,812.37 | 61.79 | skarve-native | no finite | none | -9,028.35 |
| skarve-skv | 8,812.37 | 61.79 | gdal-zonal-frac-feature | 3 | 3 | 41,216.40 |
| skarve-skv-nosum | 8,812.37 | 61.79 | skarve-native | no finite | none | -11,688.45 |
| skarve-skv-nosum | 8,812.37 | 61.79 | gdal-zonal-frac-feature | 3 | 3 | 38,556.30 |

### catD_dem_repeated_25 · Copernicus DEM 30m — 25 repeated interactive catchments (persistent session) · 1 CPU

Copernicus DEM · 25 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 136.65 | — | 1.620 [1.611, 1.627] | 136.6 | 65.0 | — | — | ok |
| skarve-skv (P) | 84.34 | 0.617 [0.615, 0.621] | — | 84.3 | 48.7 | — | — | ok |
| skarve-skv-nosum (P) | 189.32 | 1.385 [1.380, 1.390] | — | 189.3 | 49.4 | — | — | ok |
| exactextract-feature | 572.67 | 4.188 [4.137, 4.237] | 6.779 [6.695, 6.857] | 572.6 | 199.8 | — | — | ok |
| gdal-zonal-frac-feature | 560.00 | 4.098 [4.006, 4.162] | 6.640 [6.461, 6.751] | 560.4 | 203.0 | — | — | ok |
| gdal-zonal-default | 318.94 | — | — | 319.3 | 189.7 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 361.37 | — | — | 361.3 | 200.7 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,477.03 | 94.66 | skarve-native | 48 | none | -1,798.37 |
| skarve-skv | 2,477.03 | 94.66 | gdal-zonal-frac-feature | 6 | 6 | 3,689.57 |
| skarve-skv-nosum | 2,477.03 | 94.66 | skarve-native | no finite | none | -3,159.63 |
| skarve-skv-nosum | 2,477.03 | 94.66 | gdal-zonal-frac-feature | 7 | 7 | 2,328.31 |

## Established suite · [be-52048207364-3-compute](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • shard 3 • INTEL(R) XEON(R) PLATINUM 8573C • CPUs [0, 1, 2, 3] · Established suite, compute · [driver](https://github.com/FlorentCf/skarve/commit/fffac4dbbc63292d130bd21b9df5bd93e6a6bf27)

### horizon_wp20_sum_30km · Brussels 30 km population, 20 band(s), sum only · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 143.49 | — | 2.673 [2.665, 2.688] | 143.5 | 64.0 | — | — | ok |
| skarve-skv (P) | 53.52 | 0.374 [0.372, 0.375] | — | 53.5 | 49.6 | — | — | ok |
| exactextract-feature | 365.34 | 2.546 [2.532, 2.565] | 6.843 [6.753, 6.875] | 365.3 | 208.1 | — | — | ok |
| exactextract-raster | 1,456.33 | 10.148 [10.089, 10.230] | 27.220 [26.968, 27.412] | 1,456.3 | 805.5 | — | — | ok |
| gdal-zonal-frac-feature | 315.79 | 2.204 [2.180, 2.219] | 5.915 [5.816, 5.945] | 316.1 | 171.8 | — | — | ok |
| gdal-zonal-frac-raster | 1,450.60 | 10.117 [10.045, 10.272] | 27.096 [26.882, 27.492] | 1,450.8 | 246.7 | — | — | ok |
| terra-exact | 10,027.98 | — | — | 10,014.0 | 968.7 | — | — | different definition · different definition, ellipsoidal cell area |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,947.79 | 183.23 | skarve-native | 78 | none | -5,780.74 |
| skarve-skv | 6,947.79 | 183.23 | gdal-zonal-frac-feature | 27 | none | -3,541.79 |

### catH_adv_high_vertex_dem · Adversarial: High-Vertex 6,000-pt Jagged Polygon (DEM 30m) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 23.19 | — | 1.089 [1.066, 1.100] | 23.2 | 54.2 | — | — | ok |
| skarve-skv (P) | 21.37 | 0.918 [0.909, 0.938] | — | 21.3 | 49.3 | — | — | ok |
| skarve-skv-nosum (P) | 21.44 | 0.928 [0.909, 0.951] | — | 21.4 | 50.0 | — | — | ok |
| exactextract-feature | 82.62 | 3.545 [3.536, 3.618] | 3.875 [3.842, 3.893] | 82.6 | 102.2 | — | — | ok |
| gdal-zonal-frac-feature | 68.89 | 2.982 [2.943, 3.001] | 3.224 [3.207, 3.252] | 69.1 | 102.1 | — | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,404.70 | 94.66 | skarve-native | 1863 | none | -3,380.77 |
| skarve-skv | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 72 | none | -2,786.39 |
| skarve-skv-nosum | 3,404.70 | 94.66 | skarve-native | 1945 | none | -3,383.56 |
| skarve-skv-nosum | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 72 | none | -2,789.18 |

### catH_adv_median_quantile · Adversarial: Exact Median &amp; Quartiles (Non-Summarizable, ~349k DEM cells) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Weighted ranks · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 13.83 | — | 1.116 [1.099, 1.132] | 13.8 | 54.3 | — | — | ok |
| skarve-skv (P) | 12.39 | 0.896 [0.883, 0.910] | — | 12.4 | 51.6 | — | — | ok |
| exactextract-feature | — | — | — | 171.6 | 125.2 | — | — | excluded · warm-up failed · Output differs from matched workload cross-check {'zone_id': 'dem_quantile_10km', 'band': 0, 'field': 'q25', 'actual': 253.71209716796875 |
| gdal-zonal-frac-feature | — | — | — | — | — | — | — | excluded · warm-up failed · The requested exact weighted quartiles are unavailable |
| rasterio-mask | 44.60 | — | — | 44.6 | 96.0 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,404.70 | 94.66 | skarve-native | 2365 | none | -3,386.66 |

### catH_adv_tiny_subpixel_100 · Adversarial: 100 Tiny Sub-Pixel Polygons (0.36 px each, DEM 30m) · 1 CPU

Copernicus DEM · 100 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 35.50 | — | 3.643 [3.613, 3.696] | 35.5 | 49.0 | — | — | ok |
| skarve-skv (P) | 9.73 | 0.275 [0.271, 0.277] | — | 9.7 | 48.3 | — | — | ok |
| exactextract-feature | 99.11 | 2.790 [2.757, 2.807] | 10.160 [10.030, 10.343] | 99.1 | 117.0 | — | — | ok |
| exactextract-raster | 1,018.04 | 28.693 [28.384, 28.971] | 104.872 [103.670, 105.530] | 1,018.0 | 307.8 | — | — | ok |
| gdal-zonal-frac-feature | 79.18 | 2.232 [2.187, 2.252] | 8.141 [8.059, 8.195] | 79.4 | 114.2 | — | — | ok |
| gdal-zonal-default | 80.15 | — | — | 80.4 | 113.6 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 208.19 | — | — | 208.2 | 89.5 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 131.48 | — | — | 131.5 | 114.1 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,404.70 | 94.66 | skarve-native | 133 | none | -3,069.23 |
| skarve-skv | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 50 | none | -2,503.89 |

### catG2_live_s3_dem · Live AWS S3 HTTPS — Copernicus DEM GLO-30 COG (Namur 12 km) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https · warm

| Setting | ms | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-http-default | 2,198.37 | 51.3 | 71.3 | — | — | ok |
| skarve-native-http-tuned | 1,531.22 | 49.3 | 73.9 | — | — | ok |
| exactextract-feature | 1,779.06 | 96.7 | 113.0 | — | — | ok |
| gdal-zonal-frac-feature | 1,806.04 | 96.0 | 112.3 | — | — | ok |
| rasterio-mask | 1,778.60 | 88.9 | 109.5 | — | — | different definition · different definition, binary inclusion, shape check only |

### catG_http35ms_wp20_medium · Metered HTTP (35 ms RTT) — WorldPop 20-Band Medium 15 km · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · metered_http · warm · 35 ms delay

| Setting | ms | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-http-default | 1,851.05 | 73.5 | 70.8 | 48.00 | 16,202.50 | ok |
| skarve-native-http-tuned | 391.88 | 78.0 | 80.9 | 42.00 | 16,218.03 | ok |
| skarve-skv-http (P) | 578.31 | 57.7 | 66.9 | 83.00 | 12,020.09 | ok |
| skarve-skv-rowgroup-http (P) | 254.07 | 75.5 | 63.1 | 7.00 | 11,512.47 | ok |
| exactextract-feature | 909.34 | 130.1 | 118.1 | 42.00 | 16,218.19 | ok |
| gdal-zonal-frac-feature | 889.10 | 110.6 | 104.8 | 42.00 | 16,218.19 | ok |
| rasterio-mask | 2,746.81 | 145.1 | 143.6 | 57.00 | 21,189.50 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-http | 6,947.79 | 183.23 | skarve-native-http-default | 6 | 6 | 9,606.63 |
| skarve-skv-http | 6,947.79 | 183.23 | skarve-native-http-tuned | no finite | none | -9,366.96 |
| skarve-skv-http | 6,947.79 | 183.23 | gdal-zonal-frac-feature | 23 | none | -2,865.23 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | skarve-native-http-default | 6 | 6 | 12,038.37 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | skarve-native-http-tuned | 64 | none | -6,935.22 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | gdal-zonal-frac-feature | 14 | none | -433.49 |

### catG_http0ms_wp20_medium · Metered HTTP (0 ms RTT) — WorldPop 20-Band Medium 15 km · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · metered_http · warm · 0 ms delay

| Setting | ms | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-http-default | 159.05 | 69.3 | 69.8 | 48.00 | 16,202.50 | ok |
| skarve-native-http-tuned | 80.42 | 75.7 | 81.3 | 42.00 | 16,218.03 | ok |
| skarve-skv-http (P) | 64.12 | 55.1 | 67.5 | 83.00 | 12,020.09 | ok |
| skarve-skv-rowgroup-http (P) | 77.70 | 74.1 | 63.4 | 7.00 | 11,512.47 | ok |
| exactextract-feature | 134.86 | 126.1 | 118.2 | 42.00 | 16,218.19 | ok |
| gdal-zonal-frac-feature | 115.59 | 107.6 | 104.8 | 42.00 | 16,218.19 | ok |
| rasterio-mask | 1,589.09 | 142.0 | 146.9 | 57.00 | 21,189.50 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-http | 6,947.79 | 183.23 | skarve-native-http-default | 74 | none | -5,710.30 |
| skarve-skv-http | 6,947.79 | 183.23 | skarve-native-http-tuned | 427 | none | -6,736.75 |
| skarve-skv-http | 6,947.79 | 183.23 | gdal-zonal-frac-feature | 135 | none | -6,261.68 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | skarve-native-http-default | 108 | none | -7,712.74 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | skarve-native-http-tuned | 3209 | none | -8,739.20 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | gdal-zonal-frac-feature | 231 | none | -8,264.13 |

### catF_wc_scale_03km · ESA WorldCover 10m — Concentric Circle Scaling r=3 km · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 4.11 | — | 1.306 [1.264, 1.333] | 4.1 | 50.5 | — | — | ok |
| skarve-skv (P) | 3.19 | 0.766 [0.750, 0.791] | — | 3.2 | 47.3 | — | — | ok |
| skarve-skv-nosum (P) | 3.80 | 0.916 [0.864, 0.961] | — | 3.8 | 47.5 | — | — | ok |
| exactextract-feature | 37.38 | 9.077 [8.700, 9.369] | 11.645 [11.325, 12.049] | 37.4 | 89.4 | — | — | ok |
| gdal-zonal-frac-feature | 33.39 | 7.956 [7.765, 8.225] | 10.406 [10.297, 10.618] | 33.6 | 87.0 | — | — | ok |
| gdal-zonal-default | 21.97 | — | — | 22.2 | 84.4 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 10,737.86 | 61.79 | skarve-native | 11696 | none | -10,725.42 |
| skarve-skv | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 356 | none | -10,347.03 |
| skarve-skv-nosum | 10,737.86 | 61.79 | skarve-native | 34989 | none | -10,733.27 |
| skarve-skv-nosum | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 363 | none | -10,354.87 |

### catF_wc_scale_01km · ESA WorldCover 10m — Concentric Circle Scaling r=1 km · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 2.40 | — | 1.167 [1.143, 1.193] | 2.4 | 48.4 | — | — | ok |
| skarve-skv (P) | 2.09 | 0.857 [0.838, 0.875] | — | 2.1 | 47.3 | — | — | ok |
| skarve-skv-nosum (P) | 2.08 | 0.877 [0.792, 0.905] | — | 2.1 | 47.2 | — | — | ok |
| exactextract-feature | 18.13 | 7.482 [7.344, 7.735] | 8.756 [8.590, 9.089] | 18.1 | 80.3 | — | — | ok |
| gdal-zonal-frac-feature | 15.72 | 6.526 [6.294, 6.730] | 7.680 [7.387, 7.902] | 15.9 | 76.8 | — | — | ok |
| gdal-zonal-default | 14.48 | — | — | 14.7 | 76.1 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 10,737.86 | 61.79 | skarve-native | 34717 | none | -10,733.37 |
| skarve-skv | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 788 | none | -10,559.96 |
| skarve-skv-nosum | 10,737.86 | 61.79 | skarve-native | 34089 | none | -10,733.28 |
| skarve-skv-nosum | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 788 | none | -10,559.87 |

### catE_wc_batch_hex_1000 · ESA WorldCover 10m (1.3B px) — 1,000 Contiguous Hex Grid Batch · 1 CPU

ESA WorldCover · 1,000 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 408.12 | — | 0.710 [0.707, 0.720] | 408.1 | 225.8 | — | — | ok |
| skarve-skv (P) | 575.13 | 1.409 [1.388, 1.414] | — | 575.1 | 166.5 | — | — | ok |
| exactextract-feature | 5,367.74 | 13.174 [13.100, 13.266] | 9.322 [9.300, 9.557] | 5,367.6 | 161.9 | — | — | ok |
| exactextract-raster | 5,518.42 | 13.491 [13.410, 13.579] | 9.596 [9.555, 9.635] | 5,518.3 | 226.2 | — | — | ok |
| gdal-zonal-frac-feature | 3,795.51 | 9.304 [9.218, 9.346] | 6.610 [6.581, 6.627] | 3,795.7 | 157.8 | — | — | ok |
| gdal-zonal-frac-raster | 4,241.53 | 10.380 [10.242, 10.446] | 7.394 [7.357, 7.417] | 4,241.8 | 270.7 | — | — | ok |
| gdal-zonal-default | 1,137.53 | — | — | 1,137.8 | 154.2 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 10,737.86 | 61.79 | skarve-native | no finite | none | -12,892.36 |
| skarve-skv | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 4 | 4 | 31,146.85 |

### catE_wp20_batch_admin · WorldPop 20-Band Demographics — All Belgian Municipalities (20 bands) · 1 CPU

WorldPop · Belgium age and sex · 589 zones · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 1,126.88 | — | 1.064 [1.060, 1.073] | 1,126.8 | 137.7 | — | — | ok |
| skarve-skv (P) | 1,058.21 | 0.940 [0.932, 0.943] | — | 1,058.2 | 137.8 | — | — | ok |
| skarve-skv-rowgroup (P) | 1,392.07 | 1.236 [1.224, 1.244] | — | 1,392.1 | 137.7 | — | — | ok |
| exactextract-feature | 13,188.46 | 11.691 [11.655, 11.751] | 12.488 [12.374, 12.535] | 13,187.1 | 228.0 | — | — | ok |
| exactextract-raster | 2,931.04 | 2.597 [2.583, 2.611] | 2.766 [2.749, 2.782] | 2,931.0 | 853.0 | — | — | ok |
| gdal-zonal-frac-feature | 10,701.10 | 9.496 [9.445, 9.512] | 10.109 [10.066, 10.136] | 10,700.2 | 218.3 | — | — | ok |
| gdal-zonal-frac-raster | 6,290.97 | 5.591 [5.534, 5.600] | 5.945 [5.909, 5.963] | 6,291.3 | 298.5 | — | — | ok |
| gdal-zonal-default | 10,514.15 | — | — | 10,514.0 | 217.8 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 11,649.96 | — | — | 11,649.8 | 226.8 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,947.79 | 183.23 | skarve-native | 102 | none | -6,055.46 |
| skarve-skv | 6,947.79 | 183.23 | exactextract-raster | 4 | 4 | 17,347.25 |
| skarve-skv-rowgroup | 8,725.12 | 170.22 | skarve-native | no finite | none | -12,170.04 |
| skarve-skv-rowgroup | 8,725.12 | 170.22 | exactextract-raster | 6 | 6 | 11,232.67 |

### catAB_wp20_single_large · WorldPop 20-Band Demographics — Large 45 km catchment (all 20 bands) · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 188.73 | — | 2.419 [2.366, 2.436] | 188.7 | 63.8 | — | — | ok |
| skarve-skv (P) | 78.09 | 0.413 [0.411, 0.423] | — | 78.1 | 49.4 | — | — | ok |
| skarve-skv-nosum (P) | 121.44 | 0.643 [0.639, 0.648] | — | 121.4 | 47.9 | — | — | ok |
| skarve-skv-rowgroup (P) | 120.97 | 0.639 [0.636, 0.642] | — | 121.0 | 51.6 | — | — | ok |
| exactextract-feature | 466.95 | 2.473 [2.464, 2.491] | 5.995 [5.894, 6.021] | 466.9 | 254.0 | — | — | ok |
| gdal-zonal-frac-feature | 368.79 | 1.954 [1.945, 1.962] | 4.703 [4.642, 4.759] | 369.0 | 178.8 | — | — | ok |
| gdal-zonal-default | 355.51 | — | — | 355.8 | 175.8 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 660.80 | — | — | 660.8 | 278.8 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,947.79 | 183.23 | skarve-native | 63 | none | -5,516.48 |
| skarve-skv | 6,947.79 | 183.23 | gdal-zonal-frac-feature | 24 | none | -3,180.98 |
| skarve-skv-nosum | 6,947.79 | 183.23 | skarve-native | 104 | none | -6,074.87 |
| skarve-skv-nosum | 6,947.79 | 183.23 | gdal-zonal-frac-feature | 29 | none | -3,739.37 |
| skarve-skv-rowgroup | 8,725.12 | 170.22 | skarve-native | 129 | none | -7,841.29 |
| skarve-skv-rowgroup | 8,725.12 | 170.22 | gdal-zonal-frac-feature | 36 | none | -5,505.79 |

### catAB_wc_single_complex_real · ESA WorldCover 10m (1.3B px) — Highest-vertex real municipality · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 25.42 | — | 0.948 [0.933, 0.957] | 25.4 | 63.6 | — | — | ok |
| skarve-skv (P) | 26.80 | 1.055 [1.045, 1.072] | — | 26.8 | 50.2 | — | — | ok |
| skarve-skv-nosum (P) | 32.05 | 1.261 [1.245, 1.288] | — | 32.0 | 52.0 | — | — | ok |
| exactextract-feature | 325.21 | 12.868 [12.699, 12.960] | 12.107 [11.939, 12.285] | 325.2 | 257.2 | — | — | ok |
| gdal-zonal-frac-feature | 304.10 | 11.996 [11.882, 12.034] | 11.258 [11.191, 11.425] | 304.3 | 253.9 | — | — | ok |
| gdal-zonal-default | 150.91 | — | — | 151.2 | 204.7 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 154.52 | — | — | 154.5 | 185.8 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 189.78 | — | — | 189.8 | 277.0 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 10,737.86 | 61.79 | skarve-native | no finite | none | -10,757.34 |
| skarve-skv | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 39 | none | -7,137.41 |
| skarve-skv-nosum | 10,737.86 | 61.79 | skarve-native | no finite | none | -10,824.94 |
| skarve-skv-nosum | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 40 | none | -7,205.00 |

### catAB_dem_single_large · Copernicus DEM 30m — Large catchment (35 km radius, ~4.3M cells) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 56.79 | — | 4.531 [4.479, 4.587] | 56.8 | 64.3 | — | — | ok |
| skarve-skv (P) | 12.55 | 0.221 [0.218, 0.223] | — | 12.5 | 47.6 | — | — | ok |
| skarve-skv-nosum (P) | 63.87 | 1.128 [1.118, 1.131] | — | 63.9 | 49.8 | — | — | ok |
| exactextract-feature | 273.02 | 4.812 [4.793, 4.841] | 21.752 [21.562, 22.128] | 273.0 | 190.3 | — | — | ok |
| gdal-zonal-frac-feature | 265.69 | 4.708 [4.631, 4.720] | 21.168 [21.056, 21.366] | 266.0 | 208.1 | — | — | ok |
| gdal-zonal-default | 167.05 | — | — | 167.3 | 191.7 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 176.46 | — | — | 176.5 | 185.0 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 186.11 | — | — | 186.1 | 231.4 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,404.70 | 94.66 | skarve-native | 77 | none | -2,829.47 |
| skarve-skv | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 14 | none | -116.67 |
| skarve-skv-nosum | 3,404.70 | 94.66 | skarve-native | no finite | none | -3,497.23 |
| skarve-skv-nosum | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 17 | none | -784.43 |

### catAB_dem_single_small · Copernicus DEM 30m — Small catchment (2 km radius) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 3.12 | — | 1.453 [1.346, 1.507] | 3.1 | 47.7 | — | — | ok |
| skarve-skv (P) | 2.16 | 0.688 [0.663, 0.743] | — | 2.2 | 47.1 | — | — | ok |
| skarve-skv-nosum (P) | 2.21 | 0.716 [0.688, 0.725] | — | 2.2 | 47.1 | — | — | ok |
| exactextract-feature | 24.07 | 7.708 [7.553, 7.842] | 11.061 [10.691, 11.473] | 24.1 | 82.2 | — | — | ok |
| gdal-zonal-frac-feature | 22.26 | 7.146 [7.052, 7.377] | 10.365 [9.856, 10.630] | 22.5 | 79.5 | — | — | ok |
| terra-exact | 431.31 | — | — | 431.0 | 198.6 | — | — | different definition · different definition, ellipsoidal cell area |
| gdal-zonal-default | 21.81 | — | — | 22.0 | 78.8 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 16.07 | — | — | 16.1 | 88.7 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 23.53 | — | — | 23.5 | 79.1 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,404.70 | 94.66 | skarve-native | 3532 | none | -3,392.52 |
| skarve-skv | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 170 | none | -3,141.74 |
| skarve-skv-nosum | 3,404.70 | 94.66 | skarve-native | 3721 | none | -3,392.98 |
| skarve-skv-nosum | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 170 | none | -3,142.19 |

## Established suite · [be-52048207364-0-process](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • shard 0 • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Established suite, process · [driver](https://github.com/FlorentCf/skarve/commit/fffac4dbbc63292d130bd21b9df5bd93e6a6bf27)

### horizon_wp1_sum_30km · Brussels 30 km population, 1 band(s), sum only · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 60.63 | — | 1.092 [1.039, 1.135] | 8.2 | 51.0 | ok |
| skarve-skv (P) | 55.56 | 0.916 [0.881, 0.962] | — | 3.6 | 47.8 | ok |
| exactextract-feature | 180.74 | 2.998 [2.904, 3.124] | 3.251 [3.183, 3.390] | 38.3 | 92.7 | ok |
| exactextract-raster | 242.03 | 3.989 [3.970, 4.198] | 4.378 [4.288, 4.509] | 96.4 | 170.8 | ok |
| gdal-zonal-frac-feature | 141.43 | 2.328 [2.297, 2.430] | 2.537 [2.503, 2.595] | 36.1 | 90.2 | ok |
| gdal-zonal-frac-raster | 212.23 | 3.506 [3.437, 3.651] | 3.826 [3.720, 3.950] | 104.2 | 190.4 | ok |
| terra-exact | 30,458.54 | — | — | 28,900.0 | 968.9 | different definition · different definition, ellipsoidal cell area |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 285.99 | 9.18 | skarve-native | 57 | none | -221.72 |
| skarve-skv | 285.99 | 9.18 | gdal-zonal-frac-feature | 4 | 4 | 832.00 |

### horizon_wp20_sum_03km · Brussels 3 km population, 20 band(s), sum only · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 97.85 | — | 1.551 [1.511, 1.563] | 43.9 | 64.0 | ok |
| skarve-skv (P) | 63.16 | 0.645 [0.640, 0.662] | — | 9.9 | 49.5 | ok |
| exactextract-feature | 231.03 | 2.359 [2.345, 2.376] | 3.644 [3.555, 3.713] | 82.8 | 119.4 | ok |
| exactextract-raster | 1,365.89 | 14.009 [13.831, 14.054] | 21.663 [21.022, 21.893] | 1,210.6 | 804.1 | ok |
| gdal-zonal-frac-feature | 187.44 | 1.911 [1.897, 1.941] | 2.956 [2.928, 3.016] | 75.8 | 116.8 | ok |
| gdal-zonal-frac-raster | 1,210.90 | 12.331 [12.265, 12.556] | 19.087 [18.707, 19.430] | 1,094.8 | 245.5 | ok |
| terra-exact | 1,773.12 | — | — | 166.0 | 181.2 | different definition · different definition, ellipsoidal cell area |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,161.21 | 183.23 | skarve-native | 149 | none | -4,712.57 |
| skarve-skv | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 42 | none | -3,544.54 |

### catI_mt_wc_batch_hex_1000 · Multi-Core Scaling — ESA WorldCover 10m 1,000 Hex Grid Batch · 4 CPUs

ESA WorldCover · 1,000 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 249.93 | — | 0.776 [0.768, 0.783] | 516.4 | 232.0 | ok |
| skarve-skv-mt (P) | 323.68 | 1.289 [1.277, 1.302] | — | 661.5 | 168.2 | ok |
| gdal-zonal-frac-mt | 3,553.82 | 14.194 [14.047, 14.311] | 10.986 [10.973, 11.064] | 3,921.4 | 253.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 9,241.81 | 61.79 | skarve-native-mt | no finite | none | -10,179.00 |
| skarve-skv-mt | 9,241.81 | 61.79 | gdal-zonal-frac-mt | 3 | 3 | 32,750.62 |

### catI_mt_wc_batch_hex_1000 · Multi-Core Scaling — ESA WorldCover 10m 1,000 Hex Grid Batch · 1 CPU

ESA WorldCover · 1,000 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| skarve-native | 410.20 | — | 345.2 | 226.2 | ok |
| exactextract-raster | 4,782.25 | 11.670 [11.587, 11.702] | 4,627.3 | 226.2 | ok |

### catI_mt_wc_48km · Multi-Core Scaling — ESA WorldCover 10m 48 km Catchment (~116M cells) · 4 CPUs

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 84.74 | — | 1.179 [1.174, 1.202] | 90.8 | 69.8 | ok |
| skarve-skv-mt (P) | 71.39 | 0.848 [0.832, 0.852] | — | 30.4 | 49.7 | ok |
| gdal-zonal-frac-mt | 3,183.78 | 37.737 [37.190, 37.829] | 44.528 [43.613, 45.266] | 3,376.3 | 456.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 9,241.81 | 61.79 | skarve-native-mt | 693 | none | -9,070.13 |
| skarve-skv-mt | 9,241.81 | 61.79 | gdal-zonal-frac-mt | 3 | 3 | 31,141.74 |

### catI_mt_wc_48km · Multi-Core Scaling — ESA WorldCover 10m 48 km Catchment (~116M cells) · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| skarve-native | 117.29 | — | 61.3 | 69.0 | ok |
| exactextract-feature | 4,077.72 | 34.568 [34.399, 35.133] | 3,924.0 | 400.6 | ok |

### catH_sum_only_vs_terra_dem · Sum-Only Fast Path — Copernicus DEM 30m Belgian Municipalities (incl. R terra) · 1 CPU

Copernicus DEM · 545 zones · 1 band · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 589.12 | — | 0.923 [0.918, 0.929] | 527.5 | 130.1 | ok |
| skarve-skv (P) | 637.31 | 1.083 [1.076, 1.089] | — | 575.6 | 140.8 | ok |
| exactextract-feature | 2,459.97 | 4.178 [4.150, 4.194] | 3.848 [3.814, 3.879] | 2,294.8 | 220.3 | ok |
| exactextract-raster | 2,442.28 | 4.146 [4.114, 4.161] | 3.821 [3.799, 3.837] | 2,277.2 | 350.0 | ok |
| gdal-zonal-frac-feature | 1,922.24 | 3.269 [3.249, 3.279] | 3.016 [2.999, 3.039] | 1,701.9 | 221.7 | ok |
| gdal-zonal-frac-raster | 1,694.17 | 2.869 [2.849, 2.884] | 2.648 [2.638, 2.665] | 1,468.4 | 372.9 | ok |
| terra-exact | — | — | — | — | — | timeout · warm-up failed · Timed out after 90s |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,549.80 | 94.66 | skarve-native | no finite | none | -3,187.13 |
| skarve-skv | 2,549.80 | 94.66 | gdal-zonal-frac-raster | 3 | 3 | 11,133.77 |

### catH_sum_only_vs_terra_single_dem · Sum-Only Fast Path — Copernicus DEM 30m Medium 12 km (incl. R terra) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 62.83 | — | 1.067 [1.057, 1.137] | 9.6 | 51.5 | ok |
| skarve-skv (P) | 57.47 | 0.937 [0.880, 0.946] | — | 4.5 | 47.7 | ok |
| exactextract-feature | 191.90 | 3.075 [3.018, 3.155] | 3.358 [3.278, 3.442] | 46.5 | 96.0 | ok |
| gdal-zonal-frac-feature | 152.99 | 2.433 [2.384, 2.498] | 2.651 [2.610, 2.725] | 43.6 | 94.7 | ok |
| terra-exact | 85,243.43 | — | — | 83,584.0 | 1,593.3 | different definition · different definition, ellipsoidal cell area |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,549.80 | 94.66 | skarve-native | 476 | none | -2,485.84 |
| skarve-skv | 2,549.80 | 94.66 | gdal-zonal-frac-feature | 27 | none | -1,317.12 |

### catH_adv_high_vertex_wc · Adversarial: High-Vertex 6,000-pt Jagged Polygon (WorldCover 10m) · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 75.95 | — | 0.934 [0.911, 0.965] | 23.7 | 67.2 | ok |
| skarve-skv (P) | 80.70 | 1.071 [1.036, 1.098] | — | 29.5 | 49.6 | ok |
| skarve-skv-nosum (P) | 86.46 | 1.131 [1.093, 1.178] | — | 33.6 | 54.2 | ok |
| exactextract-feature | 580.78 | 7.646 [7.530, 7.826] | 7.214 [6.992, 7.283] | 433.6 | 323.5 | ok |
| gdal-zonal-frac-feature | 509.68 | 6.720 [6.578, 6.901] | 6.334 [6.145, 6.400] | 397.2 | 296.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 9,241.81 | 61.79 | skarve-native | no finite | none | -9,309.72 |
| skarve-skv | 9,241.81 | 61.79 | gdal-zonal-frac-feature | 22 | none | -3,671.68 |
| skarve-skv-nosum | 9,241.81 | 61.79 | skarve-native | no finite | none | -9,378.00 |
| skarve-skv-nosum | 9,241.81 | 61.79 | gdal-zonal-frac-feature | 22 | none | -3,739.96 |

### catG2_live_s3_worldcover · Live AWS S3 HTTPS — ESA WorldCover 10m COG (Antwerp 10 km) · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https · warm

| Setting | ms | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- |
| skarve-native-http-default | 3,544.19 | 26.6 | 64.7 | ok |
| skarve-native-http-tuned | 1,202.08 | 20.1 | 60.8 | ok |
| exactextract-feature | 1,724.95 | 242.8 | 198.4 | ok |
| gdal-zonal-frac-feature | 1,700.58 | 227.2 | 195.6 | ok |
| rasterio-mask | 1,648.83 | 120.1 | 229.8 | different definition · different definition, binary inclusion, shape check only |

### catD_wp20_repeated_25 · WorldPop 20-Band Demographics — 25 repeated catchments (all 20 bands, persistent) · 1 CPU

WorldPop · Belgium age and sex · 25 zones · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 731.99 | — | 1.522 [1.506, 1.530] | 675.5 | 69.5 | ok |
| skarve-skv (P) | 482.44 | 0.657 [0.654, 0.664] | — | 424.8 | 54.6 | ok |
| skarve-skv-rowgroup (P) | 598.32 | 0.818 [0.815, 0.820] | — | 541.3 | 52.7 | ok |
| exactextract-feature | 1,323.30 | 1.807 [1.800, 1.812] | 2.747 [2.731, 2.756] | 1,167.8 | 191.7 | ok |
| gdal-zonal-frac-feature | 1,091.89 | 1.492 [1.487, 1.496] | 2.272 [2.247, 2.276] | 975.3 | 169.2 | ok |
| gdal-zonal-default | 1,068.96 | — | — | 952.8 | 167.4 | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 1,205.61 | — | — | 1,053.5 | 203.8 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,161.21 | 183.23 | skarve-native | 21 | none | -1,908.04 |
| skarve-skv | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 9 | 9 | 2,770.87 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | skarve-native | 51 | none | -5,043.10 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | gdal-zonal-frac-feature | 14 | none | -364.19 |

### catAB_wp20_single_medium · WorldPop 20-Band Demographics — Medium 15 km catchment (all 20 bands) · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 99.37 | — | 1.206 [1.203, 1.218] | 45.4 | 63.6 | ok |
| skarve-skv (P) | 82.16 | 0.829 [0.821, 0.831] | — | 28.0 | 49.3 | ok |
| skarve-skv-nosum (P) | 78.09 | 0.785 [0.775, 0.793] | — | 24.2 | 47.6 | ok |
| skarve-skv-rowgroup (P) | 99.33 | 1.002 [0.982, 1.012] | — | 45.4 | 51.3 | ok |
| exactextract-feature | 249.39 | 2.504 [2.484, 2.541] | 3.026 [2.995, 3.075] | 100.9 | 129.2 | ok |
| gdal-zonal-frac-feature | 197.53 | 1.986 [1.966, 1.998] | 2.394 [2.369, 2.406] | 85.5 | 116.7 | ok |
| terra-exact | 4,938.21 | — | — | 3,256.0 | 360.3 | different definition · different definition, ellipsoidal cell area |
| gdal-zonal-default | 195.55 | — | — | 83.6 | 116.3 | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 343.26 | — | — | 148.7 | 91.3 | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 239.94 | — | — | 92.9 | 128.2 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,161.21 | 183.23 | skarve-native | 301 | none | -4,937.19 |
| skarve-skv | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 45 | none | -3,663.47 |
| skarve-skv-nosum | 5,161.21 | 183.23 | skarve-native | 243 | none | -4,880.16 |
| skarve-skv-nosum | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 44 | none | -3,606.44 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | skarve-native | 162343 | none | -6,784.07 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | gdal-zonal-frac-feature | 70 | none | -5,510.35 |

### catAB_wp20_single_small · WorldPop 20-Band Demographics — Small 3 km catchment (all 20 bands) · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 97.36 | — | 1.548 [1.514, 1.584] | 43.8 | 63.6 | ok |
| skarve-skv (P) | 62.60 | 0.646 [0.631, 0.660] | — | 9.9 | 49.2 | ok |
| skarve-skv-nosum (P) | 60.42 | 0.624 [0.611, 0.635] | — | 8.3 | 47.4 | ok |
| skarve-skv-rowgroup (P) | 69.86 | 0.723 [0.695, 0.736] | — | 17.2 | 51.4 | ok |
| exactextract-feature | 231.00 | 2.391 [2.350, 2.430] | 3.690 [3.655, 3.773] | 83.2 | 119.4 | ok |
| gdal-zonal-frac-feature | 185.88 | 1.920 [1.896, 1.964] | 2.972 [2.936, 3.001] | 76.2 | 116.6 | ok |
| terra-exact | 1,747.94 | — | — | 169.0 | 181.2 | different definition · different definition, ellipsoidal cell area |
| gdal-zonal-default | 187.37 | — | — | 76.2 | 115.8 | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 314.34 | — | — | 122.4 | 90.8 | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 220.77 | — | — | 77.3 | 117.0 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,161.21 | 183.23 | skarve-native | 149 | none | -4,713.21 |
| skarve-skv | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 42 | none | -3,552.73 |
| skarve-skv-nosum | 5,161.21 | 183.23 | skarve-native | 140 | none | -4,684.76 |
| skarve-skv-nosum | 5,161.21 | 183.23 | gdal-zonal-frac-feature | 42 | none | -3,524.28 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | skarve-native | 247 | none | -6,431.06 |
| skarve-skv-rowgroup | 6,785.94 | 170.22 | gdal-zonal-frac-feature | 59 | none | -5,270.58 |

### catAB_wp1_single_medium · WorldPop 100m Belgium — Medium catchment (15 km radius, 1 band) · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 57.23 | — | 1.015 [0.996, 1.033] | 3.9 | 48.5 | ok |
| skarve-skv (P) | 55.88 | 0.985 [0.968, 1.004] | — | 2.8 | 47.5 | ok |
| skarve-skv-nosum (P) | 55.96 | 0.991 [0.963, 1.009] | — | 2.8 | 47.4 | ok |
| exactextract-feature | 169.90 | 2.994 [2.935, 3.079] | 3.054 [2.995, 3.082] | 23.6 | 84.0 | ok |
| gdal-zonal-frac-feature | 130.91 | 2.309 [2.278, 2.368] | 2.340 [2.314, 2.359] | 21.8 | 80.5 | ok |
| terra-exact | 4,697.48 | — | — | 2,996.0 | 360.3 | different definition · different definition, ellipsoidal cell area |
| gdal-zonal-default | 128.86 | — | — | 20.4 | 79.8 | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 208.14 | — | — | 16.2 | 90.1 | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 165.88 | — | — | 22.3 | 81.8 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 285.99 | 9.18 | skarve-native | 212 | none | -277.25 |
| skarve-skv | 285.99 | 9.18 | gdal-zonal-frac-feature | 4 | 4 | 688.97 |
| skarve-skv-nosum | 285.99 | 9.18 | skarve-native | 225 | none | -276.06 |
| skarve-skv-nosum | 285.99 | 9.18 | gdal-zonal-frac-feature | 4 | 4 | 690.16 |

### catAB_dem_single_large_cold_os · Copernicus DEM 30m — Large 35 km (Verified Cold OS Page Cache) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · cold

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 336.28 | — | 1.116 [1.099, 1.125] | 53.4 | 63.8 | ok |
| skarve-skv (P) | 302.15 | 0.896 [0.889, 0.910] | — | 14.7 | 47.2 | ok |
| exactextract-feature | 602.73 | 1.793 [1.770, 1.952] | 1.985 [1.971, 2.223] | 257.3 | 188.8 | ok |
| gdal-zonal-frac-feature | 545.02 | 1.627 [1.595, 1.783] | 1.796 [1.774, 2.005] | 244.1 | 206.6 | ok |
| gdal-zonal-default | 447.09 | — | — | 152.9 | 190.3 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,549.80 | 94.66 | skarve-native | 75 | none | -2,118.53 |
| skarve-skv | 2,549.80 | 94.66 | gdal-zonal-frac-feature | 11 | 10 | 720.61 |

## Established suite · [be-52048207364-2-process](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • shard 2 • AMD EPYC 9V45 96-Core Processor • CPUs [0, 1, 2, 3] · Established suite, process · [driver](https://github.com/FlorentCf/skarve/commit/fffac4dbbc63292d130bd21b9df5bd93e6a6bf27)

### horizon_wp1_sum_03km · Brussels 3 km population, 1 band(s), sum only · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 51.80 | — | 1.035 [0.992, 1.058] | 3.4 | 48.6 | ok |
| skarve-skv (P) | 49.89 | 0.966 [0.945, 1.008] | — | 1.7 | 47.6 | ok |
| exactextract-feature | 137.04 | 2.662 [2.626, 2.772] | 2.749 [2.716, 2.790] | 17.5 | 83.2 | ok |
| exactextract-raster | 204.36 | 3.952 [3.919, 4.126] | 4.081 [4.064, 4.144] | 78.9 | 169.5 | ok |
| gdal-zonal-frac-feature | 106.88 | 2.067 [2.045, 2.170] | 2.142 [2.125, 2.162] | 16.5 | 80.6 | ok |
| gdal-zonal-frac-raster | 189.47 | 3.655 [3.636, 3.838] | 3.803 [3.754, 3.847] | 93.7 | 190.4 | ok |
| terra-exact | 1,357.77 | — | — | 87.0 | 165.5 | different definition · different definition, ellipsoidal cell area |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 268.10 | 9.18 | skarve-native | 141 | none | -249.91 |
| skarve-skv | 268.10 | 9.18 | gdal-zonal-frac-feature | 5 | 5 | 473.25 |

### catI_mt_dem_batch_admin · Multi-Core Scaling — Copernicus DEM 30m Belgian Municipalities Batch · 4 CPUs

Copernicus DEM · 545 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 329.31 | — | 0.888 [0.881, 0.897] | 521.1 | 150.8 | ok |
| skarve-skv-mt (P) | 370.36 | 1.126 [1.115, 1.135] | — | 599.0 | 156.3 | ok |
| gdal-zonal-frac-mt | 1,084.08 | 3.292 [3.280, 3.319] | 2.927 [2.907, 2.952] | 1,309.1 | 353.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 2,545.83 | 94.66 | skarve-native-mt | no finite | none | -3,083.09 |
| skarve-skv-mt | 2,545.83 | 94.66 | gdal-zonal-frac-mt | 4 | 4 | 6,742.46 |

### catI_mt_dem_batch_admin · Multi-Core Scaling — Copernicus DEM 30m Belgian Municipalities Batch · 1 CPU

Copernicus DEM · 545 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| skarve-native | 500.59 | — | 442.3 | 128.6 | ok |
| exactextract-raster | 1,844.68 | 3.690 [3.678, 3.728] | 1,705.2 | 349.9 | ok |

### catH_sum_only_vs_terra_wp20 · Sum-Only Fast Path — WorldPop 20-Band Belgian Municipalities (incl. R terra) · 1 CPU

WorldPop · Belgium age and sex · 589 zones · 20 bands · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 837.57 | — | 1.057 [1.050, 1.065] | 774.3 | 132.7 | ok |
| skarve-skv (P) | 791.55 | 0.946 [0.939, 0.953] | — | 727.9 | 132.1 | ok |
| skarve-skv-rowgroup (P) | 2,677.20 | 3.192 [3.183, 3.201] | — | 2,612.2 | 132.0 | ok |
| exactextract-feature | 8,249.31 | 9.841 [9.797, 9.884] | 10.416 [10.375, 10.462] | 8,103.7 | 223.1 | ok |
| exactextract-raster | 2,063.86 | 2.465 [2.455, 2.481] | 2.605 [2.596, 2.611] | 1,913.2 | 853.1 | ok |
| gdal-zonal-frac-feature | 7,227.64 | 8.629 [8.548, 8.724] | 9.132 [9.115, 9.158] | 7,014.2 | 215.1 | ok |
| gdal-zonal-frac-raster | 4,092.77 | 4.875 [4.845, 4.906] | 5.166 [5.110, 5.176] | 3,876.9 | 298.8 | ok |
| terra-exact | — | — | — | — | — | timeout · warm-up failed · Timed out after 90s |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,977.93 | 183.23 | skarve-native | 109 | none | -4,391.53 |
| skarve-skv | 4,977.93 | 183.23 | exactextract-raster | 4 | 4 | 11,657.85 |
| skarve-skv-rowgroup | 6,196.71 | 170.22 | skarve-native | no finite | none | -30,139.37 |
| skarve-skv-rowgroup | 6,196.71 | 170.22 | exactextract-raster | no finite | none | -14,089.99 |

### catF_wc_scale_48km · ESA WorldCover 10m — Concentric Circle Scaling r=48 km · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 101.88 | — | 1.391 [1.366, 1.424] | 51.0 | 68.8 | ok |
| skarve-skv (P) | 73.12 | 0.719 [0.702, 0.732] | — | 24.4 | 48.0 | ok |
| skarve-skv-nosum (P) | 335.80 | 3.292 [3.203, 3.340] | — | 283.4 | 77.5 | ok |
| exactextract-feature | 3,046.69 | 30.133 [28.580, 30.545] | 41.822 [40.184, 42.170] | 2,917.7 | 400.6 | ok |
| gdal-zonal-frac-feature | 2,314.21 | 22.703 [22.308, 23.257] | 31.593 [31.024, 32.333] | 2,219.3 | 465.2 | ok |
| gdal-zonal-default | 775.46 | — | — | 673.3 | 349.3 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,766.10 | 61.79 | skarve-native | 271 | none | -7,380.49 |
| skarve-skv | 7,766.10 | 61.79 | gdal-zonal-frac-feature | 4 | 4 | 21,722.02 |
| skarve-skv-nosum | 7,766.10 | 61.79 | skarve-native | no finite | none | -10,805.36 |
| skarve-skv-nosum | 7,766.10 | 61.79 | gdal-zonal-frac-feature | 4 | 4 | 18,297.14 |

### catF_wc_scale_10km · ESA WorldCover 10m — Concentric Circle Scaling r=10 km · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 58.62 | — | 1.077 [1.054, 1.120] | 10.3 | 61.1 | ok |
| skarve-skv (P) | 54.44 | 0.929 [0.893, 0.949] | — | 5.9 | 47.5 | ok |
| skarve-skv-nosum (P) | 63.97 | 1.081 [1.072, 1.109] | — | 15.2 | 49.1 | ok |
| exactextract-feature | 285.22 | 4.901 [4.776, 4.923] | 5.295 [5.166, 5.347] | 160.8 | 192.9 | ok |
| gdal-zonal-frac-feature | 252.24 | 4.303 [4.218, 4.380] | 4.633 [4.546, 4.831] | 158.1 | 189.7 | ok |
| gdal-zonal-default | 164.38 | — | — | 71.3 | 161.1 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,766.10 | 61.79 | skarve-native | 1859 | none | -7,694.91 |
| skarve-skv | 7,766.10 | 61.79 | gdal-zonal-frac-feature | 40 | none | -5,153.07 |
| skarve-skv-nosum | 7,766.10 | 61.79 | skarve-native | no finite | none | -7,821.87 |
| skarve-skv-nosum | 7,766.10 | 61.79 | gdal-zonal-frac-feature | 42 | none | -5,280.03 |

### catE_wp20_batch_hex_1000 · WorldPop 20-Band Demographics — 1,000 Contiguous Hex Grid (20 bands) · 1 CPU

WorldPop · Belgium age and sex · 1,000 zones · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 694.61 | — | 1.052 [1.043, 1.060] | 596.9 | 97.0 | ok |
| skarve-skv (P) | 658.64 | 0.950 [0.944, 0.959] | — | 561.5 | 96.6 | ok |
| skarve-skv-rowgroup (P) | 846.20 | 1.224 [1.216, 1.233] | — | 750.9 | 96.9 | ok |
| exactextract-feature | 3,136.83 | 4.518 [4.502, 4.566] | 4.761 [4.737, 4.815] | 2,954.2 | 188.1 | ok |
| exactextract-raster | 1,994.67 | 2.875 [2.823, 2.904] | 3.028 [2.968, 3.050] | 1,777.7 | 807.2 | ok |
| gdal-zonal-frac-feature | 2,077.72 | 3.003 [2.969, 3.019] | 3.158 [3.115, 3.181] | 1,930.4 | 181.8 | ok |
| gdal-zonal-frac-raster | 3,785.32 | 5.473 [5.370, 5.507] | 5.747 [5.690, 5.817] | 3,628.5 | 256.0 | ok |
| gdal-zonal-default | 1,966.49 | — | — | 1,817.2 | 181.2 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,977.93 | 183.23 | skarve-native | 139 | none | -4,536.28 |
| skarve-skv | 4,977.93 | 183.23 | exactextract-raster | 4 | 4 | 12,007.90 |
| skarve-skv-rowgroup | 6,196.71 | 170.22 | skarve-native | no finite | none | -8,203.22 |
| skarve-skv-rowgroup | 6,196.71 | 170.22 | exactextract-raster | 6 | 6 | 8,340.96 |

### catAB_dem_single_medium · Copernicus DEM 30m — Medium catchment (12 km radius) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 57.38 | — | 1.089 [1.052, 1.127] | 8.8 | 51.1 | ok |
| skarve-skv (P) | 52.83 | 0.918 [0.887, 0.950] | — | 4.3 | 47.4 | ok |
| skarve-skv-nosum (P) | 56.48 | 0.984 [0.953, 1.008] | — | 7.9 | 47.6 | ok |
| exactextract-feature | 160.48 | 2.798 [2.733, 2.896] | 3.045 [3.024, 3.116] | 38.5 | 96.1 | ok |
| gdal-zonal-frac-feature | 129.79 | 2.268 [2.216, 2.336] | 2.458 [2.443, 2.537] | 36.9 | 94.8 | ok |
| terra-exact | 13,065.58 | — | — | 11,683.0 | 1,592.7 | different definition · different definition, ellipsoidal cell area |
| gdal-zonal-default | 122.23 | — | — | 30.0 | 92.1 | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 185.89 | — | — | 27.4 | 99.8 | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 152.70 | — | — | 33.3 | 99.0 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,545.83 | 94.66 | skarve-native | 560 | none | -2,478.33 |
| skarve-skv | 2,545.83 | 94.66 | gdal-zonal-frac-feature | 34 | none | -1,525.24 |
| skarve-skv-nosum | 2,545.83 | 94.66 | skarve-native | 2847 | none | -2,528.95 |
| skarve-skv-nosum | 2,545.83 | 94.66 | gdal-zonal-frac-feature | 35 | none | -1,575.86 |

## Established suite · [be-52048207364-1-process](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • shard 1 • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3] · Established suite, process · [driver](https://github.com/FlorentCf/skarve/commit/fffac4dbbc63292d130bd21b9df5bd93e6a6bf27)

### catI_mt_wp20_batch_admin · Multi-Core Scaling — WorldPop 20-Band Belgian Municipalities Batch · 4 CPUs

WorldPop · Belgium age and sex · 589 zones · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 603.61 | — | 1.006 [1.003, 1.010] | 1,176.5 | 149.5 | — | — | ok |
| skarve-skv-mt (P) | 600.03 | 0.994 [0.990, 0.997] | — | 1,155.4 | 148.1 | — | — | ok |
| gdal-zonal-frac-mt | 5,073.69 | 8.407 [8.342, 8.438] | 8.445 [8.422, 8.472] | 6,395.9 | 211.6 | — | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 5,026.70 | 183.23 | skarve-native-mt | 1403 | none | -4,977.69 |
| skarve-skv-mt | 5,026.70 | 183.23 | gdal-zonal-frac-mt | 2 | 2 | 53,168.63 |

### catI_mt_wp20_batch_admin · Multi-Core Scaling — WorldPop 20-Band Belgian Municipalities Batch · 1 CPU

WorldPop · Belgium age and sex · 589 zones · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 1,015.87 | — | 921.7 | 138.0 | — | — | ok |
| exactextract-raster | 2,747.78 | 2.709 [2.697, 2.729] | 2,552.9 | 853.1 | — | — | ok |

### catI_mt_wp20_large_45km · Multi-Core Scaling — WorldPop 20-Band Large 45 km Catchment · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 107.97 | — | 1.403 [1.396, 1.411] | 196.7 | 66.7 | — | — | ok |
| skarve-skv-mt (P) | 77.13 | 0.713 [0.709, 0.716] | — | 76.3 | 49.8 | — | — | ok |
| gdal-zonal-frac-mt | 295.15 | 2.733 [2.722, 2.755] | 3.840 [3.819, 3.854] | 391.7 | 155.6 | — | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 5,026.70 | 183.23 | skarve-native-mt | 163 | none | -4,622.82 |
| skarve-skv-mt | 5,026.70 | 183.23 | gdal-zonal-frac-mt | 24 | none | -2,184.59 |

### catI_mt_wp20_large_45km · Multi-Core Scaling — WorldPop 20-Band Large 45 km Catchment · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 212.93 | — | 156.9 | 64.1 | — | — | ok |
| exactextract-feature | 559.80 | 2.627 [2.620, 2.652] | 403.1 | 254.1 | — | — | ok |

### catI_mt_dem_large_35km · Multi-Core Scaling — Copernicus DEM 30m Large 35 km (~4.3M cells) · 4 CPUs

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native-mt | vs skarve-skv-mt | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native-mt | 74.57 | — | 1.217 [1.198, 1.233] | 64.1 | 66.4 | — | — | ok |
| skarve-skv-mt (P) | 61.65 | 0.822 [0.811, 0.835] | — | 13.2 | 49.4 | — | — | ok |
| gdal-zonal-frac-mt | 295.54 | 3.975 [3.952, 4.002] | 4.850 [4.759, 4.872] | 274.2 | 192.2 | — | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-mt | 2,477.03 | 94.66 | skarve-native-mt | 192 | none | -2,304.11 |
| skarve-skv-mt | 2,477.03 | 94.66 | gdal-zonal-frac-mt | 11 | 11 | 574.57 |

### catI_mt_dem_large_35km · Multi-Core Scaling — Copernicus DEM 30m Large 35 km (~4.3M cells) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 103.06 | — | 47.3 | 64.8 | — | — | ok |
| exactextract-feature | 401.69 | 3.896 [3.858, 3.934] | 247.6 | 190.4 | — | — | ok |

### catH_adv_single_band_rowgroup · Adversarial: Single-Band Query on 20-Band Row-Group SKV (Over-Read Penalty) · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 58.79 | — | 1.022 [1.012, 1.030] | 4.2 | 48.9 | — | — | ok |
| skarve-skv (P) | 57.34 | 0.978 [0.971, 0.989] | — | 3.0 | 47.8 | — | — | ok |
| skarve-skv-rowgroup (P) | 90.54 | 1.542 [1.525, 1.557] | — | 35.0 | 50.2 | — | — | ok |
| exactextract-feature | 174.61 | 2.977 [2.961, 3.003] | 3.035 [3.015, 3.046] | 24.3 | 83.8 | — | — | ok |
| gdal-zonal-frac-feature | 134.49 | 2.292 [2.261, 2.334] | 2.331 [2.315, 2.358] | 22.2 | 80.6 | — | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 5,026.70 | 183.23 | skarve-native | 3471 | none | -5,011.76 |
| skarve-skv | 5,026.70 | 183.23 | gdal-zonal-frac-feature | 66 | none | -4,024.41 |
| skarve-skv-rowgroup | 6,676.62 | 170.22 | skarve-native | no finite | none | -7,090.15 |
| skarve-skv-rowgroup | 6,676.62 | 170.22 | gdal-zonal-frac-feature | 152 | none | -6,102.79 |

### catG_http35ms_dem_large · Metered HTTP (35 ms WAN RTT) — Copernicus DEM 30m Large 35 km · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · metered_http · warm · 35 ms delay

| Setting | ms | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-http-default | 886.80 | 69.6 | 74.1 | 19.00 | 14,994.58 | ok |
| skarve-native-http-tuned | 299.70 | 63.0 | 77.2 | 13.00 | 15,019.02 | ok |
| skarve-skv-http (P) | 829.71 | 26.7 | 54.7 | 77.00 | 2,392.71 | ok |
| exactextract-feature | 1,115.63 | 279.8 | 218.2 | 24.00 | 22,216.45 | ok |
| gdal-zonal-frac-feature | 1,068.05 | 268.7 | 238.9 | 24.00 | 22,216.45 | ok |
| rasterio-mask | 1,026.61 | 193.0 | 257.7 | 24.00 | 22,216.45 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-http | 2,477.03 | 94.66 | skarve-native-http-default | 44 | none | -1,836.35 |
| skarve-skv-http | 2,477.03 | 94.66 | skarve-native-http-tuned | no finite | none | -9,410.01 |
| skarve-skv-http | 2,477.03 | 94.66 | gdal-zonal-frac-feature | 11 | 11 | 508.42 |

### catF_wc_scale_25km · ESA WorldCover 10m — Concentric Circle Scaling r=25 km · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 80.22 | — | 1.171 [1.161, 1.174] | 24.4 | 65.1 | — | — | ok |
| skarve-skv (P) | 68.66 | 0.854 [0.852, 0.861] | — | 13.3 | 48.0 | — | — | ok |
| skarve-skv-nosum (P) | 137.82 | 1.720 [1.711, 1.728] | — | 81.5 | 56.5 | — | — | ok |
| exactextract-feature | 1,315.33 | 16.367 [16.303, 16.641] | 19.145 [18.959, 19.372] | 1,161.8 | 355.5 | — | — | ok |
| gdal-zonal-frac-feature | 1,096.72 | 13.688 [13.576, 13.807] | 15.956 [15.897, 16.160] | 982.1 | 428.2 | — | — | ok |
| gdal-zonal-default | 435.64 | — | — | 319.4 | 270.0 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8,812.37 | 61.79 | skarve-native | 762 | none | -8,662.06 |
| skarve-skv | 8,812.37 | 61.79 | gdal-zonal-frac-feature | 9 | 9 | 4,547.33 |
| skarve-skv-nosum | 8,812.37 | 61.79 | skarve-native | no finite | none | -9,563.68 |
| skarve-skv-nosum | 8,812.37 | 61.79 | gdal-zonal-frac-feature | 10 | 10 | 3,645.70 |

### catE_dem_batch_admin · Copernicus DEM 30m — All Belgian Municipalities Batch · 1 CPU

Copernicus DEM · 545 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 595.03 | — | 0.920 [0.918, 0.925] | 532.5 | 128.6 | — | — | ok |
| skarve-skv (P) | 646.68 | 1.087 [1.082, 1.089] | — | 583.6 | 140.4 | — | — | ok |
| skarve-skv-nosum (P) | 916.92 | 1.539 [1.534, 1.548] | — | 853.8 | 128.8 | — | — | ok |
| exactextract-feature | 2,488.37 | 4.180 [4.163, 4.190] | 3.849 [3.830, 3.853] | 2,319.2 | 220.5 | — | — | ok |
| exactextract-raster | 2,454.57 | 4.122 [4.109, 4.135] | 3.797 [3.775, 3.810] | 2,287.4 | 349.9 | — | — | ok |
| gdal-zonal-frac-feature | 1,949.23 | 3.272 [3.264, 3.286] | 3.017 [3.006, 3.019] | 1,724.2 | 221.5 | — | — | ok |
| gdal-zonal-frac-raster | 1,709.57 | 2.866 [2.857, 2.886] | 2.635 [2.632, 2.650] | 1,480.9 | 372.7 | — | — | ok |
| gdal-zonal-default | 1,295.59 | — | — | 1,068.9 | 222.1 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 3,003.24 | — | — | 2,792.6 | 136.5 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 1,782.90 | — | — | 1,618.1 | 218.9 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,477.03 | 94.66 | skarve-native | no finite | none | -3,127.65 |
| skarve-skv | 2,477.03 | 94.66 | gdal-zonal-frac-raster | 3 | 3 | 11,330.99 |
| skarve-skv-nosum | 2,477.03 | 94.66 | skarve-native | no finite | none | -6,635.82 |
| skarve-skv-nosum | 2,477.03 | 94.66 | gdal-zonal-frac-raster | 4 | 4 | 7,822.82 |

### catD_wc_repeated_25 · ESA WorldCover 10m (1.3B px) — 25 repeated catchments (persistent session) · 1 CPU

ESA WorldCover · 25 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 157.14 | — | 0.909 [0.903, 0.913] | 100.6 | 66.2 | — | — | ok |
| skarve-skv (P) | 173.35 | 1.100 [1.096, 1.107] | — | 117.3 | 49.0 | — | — | ok |
| skarve-skv-nosum (P) | 379.60 | 2.403 [2.388, 2.420] | — | 322.5 | 51.7 | — | — | ok |
| exactextract-feature | 4,381.79 | 27.861 [27.752, 27.904] | 25.295 [25.151, 25.442] | 4,225.3 | 421.3 | — | — | ok |
| gdal-zonal-frac-feature | 4,082.31 | 25.980 [25.683, 26.186] | 23.645 [23.288, 23.867] | 3,960.2 | 414.5 | — | — | ok |
| gdal-zonal-default | 1,407.75 | — | — | 1,284.1 | 353.9 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 1,762.11 | — | — | 1,610.3 | 443.7 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8,812.37 | 61.79 | skarve-native | no finite | none | -9,017.69 |
| skarve-skv | 8,812.37 | 61.79 | gdal-zonal-frac-feature | 3 | 3 | 42,084.11 |
| skarve-skv-nosum | 8,812.37 | 61.79 | skarve-native | no finite | none | -11,689.87 |
| skarve-skv-nosum | 8,812.37 | 61.79 | gdal-zonal-frac-feature | 3 | 3 | 39,411.93 |

### catD_dem_repeated_25 · Copernicus DEM 30m — 25 repeated interactive catchments (persistent session) · 1 CPU

Copernicus DEM · 25 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 193.72 | — | 1.373 [1.369, 1.376] | 136.6 | 65.0 | — | — | ok |
| skarve-skv (P) | 141.44 | 0.728 [0.727, 0.731] | — | 84.3 | 48.7 | — | — | ok |
| skarve-skv-nosum (P) | 246.64 | 1.271 [1.264, 1.278] | — | 189.3 | 49.4 | — | — | ok |
| exactextract-feature | 731.98 | 3.768 [3.740, 3.787] | 5.171 [5.098, 5.203] | 572.6 | 199.8 | — | — | ok |
| gdal-zonal-frac-feature | 681.35 | 3.517 [3.453, 3.564] | 4.822 [4.752, 4.901] | 560.4 | 203.0 | — | — | ok |
| gdal-zonal-default | 440.63 | — | — | 319.3 | 189.7 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 515.90 | — | — | 361.3 | 200.7 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 2,477.03 | 94.66 | skarve-native | 48 | none | -1,793.41 |
| skarve-skv | 2,477.03 | 94.66 | gdal-zonal-frac-feature | 5 | 5 | 4,526.31 |
| skarve-skv-nosum | 2,477.03 | 94.66 | skarve-native | no finite | none | -3,159.61 |
| skarve-skv-nosum | 2,477.03 | 94.66 | gdal-zonal-frac-feature | 6 | 6 | 3,160.12 |

## Established suite · [be-52048207364-3-process](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • shard 3 • INTEL(R) XEON(R) PLATINUM 8573C • CPUs [0, 1, 2, 3] · Established suite, process · [driver](https://github.com/FlorentCf/skarve/commit/fffac4dbbc63292d130bd21b9df5bd93e6a6bf27)

### horizon_wp20_sum_30km · Brussels 30 km population, 20 band(s), sum only · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 208.85 | — | 1.745 [1.740, 1.764] | 143.5 | 64.0 | — | — | ok |
| skarve-skv (P) | 119.50 | 0.573 [0.567, 0.575] | — | 53.5 | 49.6 | — | — | ok |
| exactextract-feature | 543.68 | 2.602 [2.594, 2.614] | 4.552 [4.511, 4.595] | 365.3 | 208.1 | — | — | ok |
| exactextract-raster | 1,638.88 | 7.848 [7.824, 7.887] | 13.766 [13.657, 13.841] | 1,456.3 | 805.5 | — | — | ok |
| gdal-zonal-frac-feature | 449.52 | 2.150 [2.131, 2.163] | 3.762 [3.706, 3.798] | 316.1 | 171.8 | — | — | ok |
| gdal-zonal-frac-raster | 1,587.57 | 7.623 [7.536, 7.683] | 13.305 [13.150, 13.467] | 1,450.8 | 246.7 | — | — | ok |
| terra-exact | 12,139.20 | — | — | 10,014.0 | 968.7 | — | — | different definition · different definition, ellipsoidal cell area |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,947.79 | 183.23 | skarve-native | 78 | none | -5,785.35 |
| skarve-skv | 6,947.79 | 183.23 | gdal-zonal-frac-feature | 22 | none | -2,664.56 |

### catH_adv_high_vertex_dem · Adversarial: High-Vertex 6,000-pt Jagged Polygon (DEM 30m) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 86.26 | — | 1.018 [1.001, 1.027] | 23.2 | 54.2 | — | — | ok |
| skarve-skv (P) | 85.22 | 0.983 [0.974, 0.999] | — | 21.3 | 49.3 | — | — | ok |
| skarve-skv-nosum (P) | 84.74 | 0.984 [0.963, 0.999] | — | 21.4 | 50.0 | — | — | ok |
| exactextract-feature | 256.55 | 2.978 [2.942, 3.001] | 3.015 [2.984, 3.042] | 82.6 | 102.2 | — | — | ok |
| gdal-zonal-frac-feature | 201.29 | 2.331 [2.308, 2.345] | 2.350 [2.345, 2.389] | 69.1 | 102.1 | — | — | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,404.70 | 94.66 | skarve-native | 3270 | none | -3,388.33 |
| skarve-skv | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 30 | none | -1,897.92 |
| skarve-skv-nosum | 3,404.70 | 94.66 | skarve-native | 2236 | none | -3,383.91 |
| skarve-skv-nosum | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 30 | none | -1,893.51 |

### catH_adv_median_quantile · Adversarial: Exact Median &amp; Quartiles (Non-Summarizable, ~349k DEM cells) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Weighted ranks · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 77.17 | — | 1.021 [1.010, 1.038] | 13.8 | 54.3 | — | — | ok |
| skarve-skv (P) | 75.65 | 0.979 [0.964, 0.990] | — | 12.4 | 51.6 | — | — | ok |
| exactextract-feature | — | — | — | 171.6 | 125.2 | — | — | excluded · warm-up failed · Output differs from matched workload cross-check {'zone_id': 'dem_quantile_10km', 'band': 0, 'field': 'q25', 'actual': 253.71209716796875 |
| gdal-zonal-frac-feature | — | — | — | — | — | — | — | excluded · warm-up failed · The requested exact weighted quartiles are unavailable |
| rasterio-mask | 213.28 | — | — | 44.6 | 96.0 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,404.70 | 94.66 | skarve-native | 2249 | none | -3,383.26 |

### catH_adv_tiny_subpixel_100 · Adversarial: 100 Tiny Sub-Pixel Polygons (0.36 px each, DEM 30m) · 1 CPU

Copernicus DEM · 100 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 100.42 | — | 1.360 [1.351, 1.366] | 35.5 | 49.0 | — | — | ok |
| skarve-skv (P) | 73.87 | 0.735 [0.732, 0.740] | — | 9.7 | 48.3 | — | — | ok |
| exactextract-feature | 274.34 | 2.733 [2.720, 2.756] | 3.716 [3.699, 3.751] | 99.1 | 117.0 | — | — | ok |
| exactextract-raster | 1,200.04 | 11.949 [11.844, 12.059] | 16.250 [16.151, 16.336] | 1,018.0 | 307.8 | — | — | ok |
| gdal-zonal-frac-feature | 210.64 | 2.098 [2.079, 2.118] | 2.865 [2.834, 2.875] | 79.4 | 114.2 | — | — | ok |
| gdal-zonal-default | 211.31 | — | — | 80.4 | 113.6 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 435.94 | — | — | 208.2 | 89.5 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 303.10 | — | — | 131.5 | 114.1 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,404.70 | 94.66 | skarve-native | 129 | none | -3,058.66 |
| skarve-skv | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 25 | none | -1,625.94 |

### catG2_live_s3_dem · Live AWS S3 HTTPS — Copernicus DEM GLO-30 COG (Namur 12 km) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · live_s3_https · warm

| Setting | ms | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-http-default | 2,264.98 | 51.3 | 71.3 | — | — | ok |
| skarve-native-http-tuned | 1,597.64 | 49.3 | 73.9 | — | — | ok |
| exactextract-feature | 1,966.84 | 96.7 | 113.0 | — | — | ok |
| gdal-zonal-frac-feature | 1,937.33 | 96.0 | 112.3 | — | — | ok |
| rasterio-mask | 1,949.35 | 88.9 | 109.5 | — | — | different definition · different definition, binary inclusion, shape check only |

### catG_http35ms_wp20_medium · Metered HTTP (35 ms RTT) — WorldPop 20-Band Medium 15 km · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · metered_http · warm · 35 ms delay

| Setting | ms | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-http-default | 1,918.43 | 73.5 | 70.8 | 48.00 | 16,202.50 | ok |
| skarve-native-http-tuned | 458.36 | 78.0 | 80.9 | 42.00 | 16,218.03 | ok |
| skarve-skv-http (P) | 645.31 | 57.7 | 66.9 | 83.00 | 12,020.09 | ok |
| skarve-skv-rowgroup-http (P) | 319.65 | 75.5 | 63.1 | 7.00 | 11,512.47 | ok |
| exactextract-feature | 1,086.66 | 130.1 | 118.1 | 42.00 | 16,218.19 | ok |
| gdal-zonal-frac-feature | 1,021.32 | 110.6 | 104.8 | 42.00 | 16,218.19 | ok |
| rasterio-mask | 2,920.48 | 145.1 | 143.6 | 57.00 | 21,189.50 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-http | 6,947.79 | 183.23 | skarve-native-http-default | 6 | 6 | 9,604.42 |
| skarve-skv-http | 6,947.79 | 183.23 | skarve-native-http-tuned | no finite | none | -9,366.77 |
| skarve-skv-http | 6,947.79 | 183.23 | gdal-zonal-frac-feature | 19 | none | -2,024.27 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | skarve-native-http-default | 6 | 6 | 12,051.47 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | skarve-native-http-tuned | 63 | none | -6,919.73 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | gdal-zonal-frac-feature | 13 | 13 | 422.78 |

### catG_http0ms_wp20_medium · Metered HTTP (0 ms RTT) — WorldPop 20-Band Medium 15 km · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · metered_http · warm · 0 ms delay

| Setting | ms | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-native-http-default | 225.01 | 69.3 | 69.8 | 48.00 | 16,202.50 | ok |
| skarve-native-http-tuned | 145.67 | 75.7 | 81.3 | 42.00 | 16,218.03 | ok |
| skarve-skv-http (P) | 129.57 | 55.1 | 67.5 | 83.00 | 12,020.09 | ok |
| skarve-skv-rowgroup-http (P) | 141.64 | 74.1 | 63.4 | 7.00 | 11,512.47 | ok |
| exactextract-feature | 311.00 | 126.1 | 118.2 | 42.00 | 16,218.19 | ok |
| gdal-zonal-frac-feature | 245.91 | 107.6 | 104.8 | 42.00 | 16,218.19 | ok |
| rasterio-mask | 1,763.43 | 142.0 | 146.9 | 57.00 | 21,189.50 | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv-http | 6,947.79 | 183.23 | skarve-native-http-default | 73 | none | -5,704.52 |
| skarve-skv-http | 6,947.79 | 183.23 | skarve-native-http-tuned | 432 | none | -6,739.50 |
| skarve-skv-http | 6,947.79 | 183.23 | gdal-zonal-frac-feature | 60 | none | -5,412.40 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | skarve-native-http-default | 105 | none | -7,694.71 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | skarve-native-http-tuned | 2161 | none | -8,729.69 |
| skarve-skv-rowgroup-http | 8,725.12 | 170.22 | gdal-zonal-frac-feature | 84 | none | -7,402.60 |

### catF_wc_scale_03km · ESA WorldCover 10m — Concentric Circle Scaling r=3 km · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 66.47 | — | 1.008 [0.979, 1.044] | 4.1 | 50.5 | — | — | ok |
| skarve-skv (P) | 65.92 | 0.992 [0.958, 1.022] | — | 3.2 | 47.3 | — | — | ok |
| skarve-skv-nosum (P) | 65.79 | 0.984 [0.963, 1.032] | — | 3.8 | 47.5 | — | — | ok |
| exactextract-feature | 208.16 | 3.135 [3.065, 3.214] | 3.173 [3.088, 3.247] | 37.4 | 89.4 | — | — | ok |
| gdal-zonal-frac-feature | 158.81 | 2.392 [2.352, 2.454] | 2.401 [2.376, 2.481] | 33.6 | 87.0 | — | — | ok |
| gdal-zonal-default | 148.03 | — | — | 22.2 | 84.4 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 10,737.86 | 61.79 | skarve-native | 19517 | none | -10,729.77 |
| skarve-skv | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 116 | none | -9,524.02 |
| skarve-skv-nosum | 10,737.86 | 61.79 | skarve-native | 15669 | none | -10,730.02 |
| skarve-skv-nosum | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 116 | none | -9,524.27 |

### catF_wc_scale_01km · ESA WorldCover 10m — Concentric Circle Scaling r=1 km · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 64.19 | — | 0.991 [0.974, 1.012] | 2.4 | 48.4 | — | — | ok |
| skarve-skv (P) | 65.47 | 1.009 [0.988, 1.027] | — | 2.1 | 47.3 | — | — | ok |
| skarve-skv-nosum (P) | 65.11 | 1.005 [0.987, 1.025] | — | 2.1 | 47.2 | — | — | ok |
| exactextract-feature | 188.79 | 2.927 [2.861, 2.964] | 2.866 [2.841, 2.996] | 18.1 | 80.3 | — | — | ok |
| gdal-zonal-frac-feature | 142.37 | 2.220 [2.148, 2.254] | 2.173 [2.140, 2.260] | 15.9 | 76.8 | — | — | ok |
| gdal-zonal-default | 140.50 | — | — | 14.7 | 76.1 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 10,737.86 | 61.79 | skarve-native | no finite | none | -10,743.21 |
| skarve-skv | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 140 | none | -9,732.04 |
| skarve-skv-nosum | 10,737.86 | 61.79 | skarve-native | no finite | none | -10,738.51 |
| skarve-skv-nosum | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 139 | none | -9,727.34 |

### catE_wc_batch_hex_1000 · ESA WorldCover 10m (1.3B px) — 1,000 Contiguous Hex Grid Batch · 1 CPU

ESA WorldCover · 1,000 zones · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 485.16 | — | 0.748 [0.744, 0.756] | 408.1 | 225.8 | — | — | ok |
| skarve-skv (P) | 649.50 | 1.338 [1.323, 1.343] | — | 575.1 | 166.5 | — | — | ok |
| exactextract-feature | 5,548.36 | 11.446 [11.393, 11.549] | 8.543 [8.486, 8.728] | 5,367.6 | 161.9 | — | — | ok |
| exactextract-raster | 5,695.29 | 11.724 [11.640, 11.774] | 8.777 [8.732, 8.809] | 5,518.3 | 226.2 | — | — | ok |
| gdal-zonal-frac-feature | 3,938.32 | 8.120 [8.026, 8.147] | 6.065 [6.047, 6.091] | 3,795.7 | 157.8 | — | — | ok |
| gdal-zonal-frac-raster | 4,384.99 | 9.008 [8.920, 9.080] | 6.762 [6.707, 6.782] | 4,241.8 | 270.7 | — | — | ok |
| gdal-zonal-default | 1,278.05 | — | — | 1,137.8 | 154.2 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 10,737.86 | 61.79 | skarve-native | no finite | none | -12,856.82 |
| skarve-skv | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 4 | 4 | 32,026.01 |

### catE_wp20_batch_admin · WorldPop 20-Band Demographics — All Belgian Municipalities (20 bands) · 1 CPU

WorldPop · Belgium age and sex · 589 zones · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 1,238.24 | — | 1.059 [1.054, 1.066] | 1,126.8 | 137.7 | — | — | ok |
| skarve-skv (P) | 1,169.45 | 0.944 [0.938, 0.949] | — | 1,058.2 | 137.8 | — | — | ok |
| skarve-skv-rowgroup (P) | 1,503.26 | 1.215 [1.204, 1.222] | — | 1,392.1 | 137.7 | — | — | ok |
| exactextract-feature | 13,417.66 | 10.820 [10.799, 10.884] | 11.465 [11.390, 11.541] | 13,187.1 | 228.0 | — | — | ok |
| exactextract-raster | 3,157.10 | 2.547 [2.537, 2.563] | 2.698 [2.678, 2.710] | 2,931.0 | 853.0 | — | — | ok |
| gdal-zonal-frac-feature | 11,015.52 | 8.889 [8.860, 8.913] | 9.413 [9.383, 9.439] | 10,700.2 | 218.3 | — | — | ok |
| gdal-zonal-frac-raster | 6,607.26 | 5.343 [5.291, 5.356] | 5.648 [5.622, 5.674] | 6,291.3 | 298.5 | — | — | ok |
| gdal-zonal-default | 10,831.75 | — | — | 10,514.0 | 217.8 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 11,869.67 | — | — | 11,649.8 | 226.8 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,947.79 | 183.23 | skarve-native | 101 | none | -6,055.05 |
| skarve-skv | 6,947.79 | 183.23 | exactextract-raster | 4 | 4 | 18,871.74 |
| skarve-skv-rowgroup | 8,725.12 | 170.22 | skarve-native | no finite | none | -12,166.91 |
| skarve-skv-rowgroup | 8,725.12 | 170.22 | exactextract-raster | 6 | 6 | 12,759.89 |

### catAB_wp20_single_large · WorldPop 20-Band Demographics — Large 45 km catchment (all 20 bands) · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 254.14 | — | 1.768 [1.741, 1.780] | 188.7 | 63.8 | — | — | ok |
| skarve-skv (P) | 143.75 | 0.566 [0.562, 0.574] | — | 78.1 | 49.4 | — | — | ok |
| skarve-skv-nosum (P) | 186.07 | 0.734 [0.729, 0.738] | — | 121.4 | 47.9 | — | — | ok |
| skarve-skv-rowgroup (P) | 185.93 | 0.730 [0.728, 0.736] | — | 121.0 | 51.6 | — | — | ok |
| exactextract-feature | 646.56 | 2.547 [2.537, 2.565] | 4.493 [4.433, 4.548] | 466.9 | 254.0 | — | — | ok |
| gdal-zonal-frac-feature | 502.92 | 1.983 [1.976, 1.988] | 3.499 [3.452, 3.525] | 369.0 | 178.8 | — | — | ok |
| gdal-zonal-default | 488.90 | — | — | 355.8 | 175.8 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 834.68 | — | — | 660.8 | 278.8 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,947.79 | 183.23 | skarve-native | 63 | none | -5,523.51 |
| skarve-skv | 6,947.79 | 183.23 | gdal-zonal-frac-feature | 20 | none | -2,287.92 |
| skarve-skv-nosum | 6,947.79 | 183.23 | skarve-native | 103 | none | -6,086.15 |
| skarve-skv-nosum | 6,947.79 | 183.23 | gdal-zonal-frac-feature | 22 | none | -2,850.56 |
| skarve-skv-rowgroup | 8,725.12 | 170.22 | skarve-native | 128 | none | -7,837.93 |
| skarve-skv-rowgroup | 8,725.12 | 170.22 | gdal-zonal-frac-feature | 28 | none | -4,602.33 |

### catAB_wc_single_complex_real · ESA WorldCover 10m (1.3B px) — Highest-vertex real municipality · 1 CPU

ESA WorldCover · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 88.48 | — | 0.977 [0.968, 1.005] | 25.4 | 63.6 | — | — | ok |
| skarve-skv (P) | 90.28 | 1.023 [0.995, 1.033] | — | 26.8 | 50.2 | — | — | ok |
| skarve-skv-nosum (P) | 95.48 | 1.078 [1.059, 1.102] | — | 32.0 | 52.0 | — | — | ok |
| exactextract-feature | 498.81 | 5.648 [5.608, 5.747] | 5.516 [5.485, 5.670] | 325.2 | 257.2 | — | — | ok |
| gdal-zonal-frac-feature | 437.03 | 4.948 [4.915, 5.011] | 4.830 [4.811, 4.938] | 304.3 | 253.9 | — | — | ok |
| gdal-zonal-default | 283.83 | — | — | 151.2 | 204.7 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 380.34 | — | — | 154.5 | 185.8 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 361.12 | — | — | 189.8 | 277.0 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 10,737.86 | 61.79 | skarve-native | no finite | none | -10,758.92 |
| skarve-skv | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 31 | none | -6,222.54 |
| skarve-skv-nosum | 10,737.86 | 61.79 | skarve-native | no finite | none | -10,827.46 |
| skarve-skv-nosum | 10,737.86 | 61.79 | gdal-zonal-frac-feature | 32 | none | -6,291.08 |

### catAB_dem_single_large · Copernicus DEM 30m — Large catchment (35 km radius, ~4.3M cells) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 120.82 | — | 1.595 [1.571, 1.609] | 56.8 | 64.3 | — | — | ok |
| skarve-skv (P) | 75.56 | 0.627 [0.622, 0.637] | — | 12.5 | 47.6 | — | — | ok |
| skarve-skv-nosum (P) | 127.83 | 1.062 [1.044, 1.072] | — | 63.9 | 49.8 | — | — | ok |
| exactextract-feature | 448.58 | 3.720 [3.694, 3.744] | 5.939 [5.871, 5.974] | 273.0 | 190.3 | — | — | ok |
| gdal-zonal-frac-feature | 397.70 | 3.304 [3.256, 3.322] | 5.228 [5.187, 5.289] | 266.0 | 208.1 | — | — | ok |
| gdal-zonal-default | 297.83 | — | — | 167.3 | 191.7 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 406.37 | — | — | 176.5 | 185.0 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 359.24 | — | — | 186.1 | 231.4 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,404.70 | 94.66 | skarve-native | 76 | none | -2,822.22 |
| skarve-skv | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 11 | 11 | 772.95 |
| skarve-skv-nosum | 3,404.70 | 94.66 | skarve-native | no finite | none | -3,499.03 |
| skarve-skv-nosum | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 13 | 13 | 96.14 |

### catAB_dem_single_small · Copernicus DEM 30m — Small catchment (2 km radius) · 1 CPU

Copernicus DEM · 1 zone · 1 band · Sum, count, mean, min, max · local · warm

| Setting | ms | vs skarve-native | vs SKV | CPU ms | Peak MiB | Requests | Body KiB | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| skarve-native | 65.75 | — | 1.005 [0.994, 1.049] | 3.1 | 47.7 | — | — | ok |
| skarve-skv (P) | 65.44 | 0.995 [0.953, 1.006] | — | 2.2 | 47.1 | — | — | ok |
| skarve-skv-nosum (P) | 65.76 | 0.990 [0.978, 1.015] | — | 2.2 | 47.1 | — | — | ok |
| exactextract-feature | 194.48 | 2.941 [2.915, 2.993] | 2.977 [2.943, 3.065] | 24.1 | 82.2 | — | — | ok |
| gdal-zonal-frac-feature | 149.67 | 2.239 [2.223, 2.293] | 2.282 [2.240, 2.365] | 22.5 | 79.5 | — | — | ok |
| terra-exact | 2,320.91 | — | — | 431.0 | 198.6 | — | — | different definition · different definition, ellipsoidal cell area |
| gdal-zonal-default | 148.54 | — | — | 22.0 | 78.8 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterstats-center | 239.06 | — | — | 16.1 | 88.7 | — | — | different definition · different definition, binary inclusion, shape check only |
| rasterio-mask | 190.29 | — | — | 23.5 | 79.1 | — | — | different definition · different definition, binary inclusion, shape check only |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,404.70 | 94.66 | skarve-native | 11087 | none | -3,393.91 |
| skarve-skv | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 41 | none | -2,315.20 |
| skarve-skv-nosum | 3,404.70 | 94.66 | skarve-native | no finite | none | -3,401.37 |
| skarve-skv-nosum | 3,404.70 | 94.66 | gdal-zonal-frac-feature | 41 | none | -2,322.66 |

# Established suite and Belgian applications · `3071aa4`

[Report](../RECHECK.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/recheck/export/cells.csv) · [Paired records](../data/recheck/export/pairs.csv) · [Preprocessing](../data/recheck/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/recheck/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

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

## Brussels population replications · [gha-52363816878-161962311960](https://github.com/FlorentCf/skarve/actions/runs/52363816878/job/161962311960)

Engine 3071aa403975049a5a64cbc714c989d969875615 • Intel(R) Xeon(R) 6973P-C • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### brussels_1_three · Brussels · 3 km radius · 1 band · 4 CPUs

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.33 | — | 1.021 [0.991, 1.045] | 4.6 | 25.0 | ok |
| skarve-skv (P) | 4.30 | 0.979 [0.957, 1.009] | — | 4.6 | 24.7 | ok |
| exact-feature | 4.91 | 1.130 [1.030, 1.191] | 1.134 [1.069, 1.184] | 7.2 | 97.6 | ok |
| exact-raster | 18.09 | 4.163 [4.092, 4.423] | 4.244 [4.189, 4.322] | 58.1 | 121.4 | ok |
| gdal-feature | 5.10 | 1.150 [1.090, 1.271] | 1.202 [1.104, 1.260] | 7.3 | 97.1 | ok |
| gdal-raster | 59.68 | 13.701 [13.304, 14.204] | 14.007 [13.580, 14.397] | 168.7 | 175.1 | ok |
| terrio | 3.16 | 0.730 [0.701, 0.800] | 0.741 [0.703, 0.813] | 7.1 | 71.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 229.56 | 10.66 | skarve | 8221 | none | -228.72 |
| skarve-skv | 229.56 | 10.66 | terrio | no finite | none | -243.35 |

### brussels_1_three · Brussels · 3 km radius · 1 band · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 4.05 | — | 0.996 [0.948, 1.043] | 4.0 | 25.3 | ok |
| skarve-skv (P) | 4.00 | 1.004 [0.959, 1.055] | — | 4.0 | 24.8 | ok |
| exact-feature | 6.21 | 1.533 [1.511, 1.603] | 1.535 [1.453, 1.590] | 6.2 | 95.1 | ok |
| exact-raster | 54.24 | 13.473 [13.025, 13.844] | 13.562 [12.781, 14.118] | 54.1 | 143.8 | ok |
| gdal-feature | 6.17 | 1.497 [1.429, 1.600] | 1.552 [1.422, 1.608] | 6.2 | 95.3 | ok |
| gdal-raster | 92.78 | 22.622 [22.040, 23.731] | 23.077 [21.417, 23.918] | 92.8 | 213.6 | ok |
| terrio | 4.34 | 1.080 [1.041, 1.115] | 1.073 [1.032, 1.112] | 4.3 | 70.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 368.06 | 10.66 | skarve | 6985 | none | -368.45 |
| skarve-skv | 368.06 | 10.66 | terrio | 1084 | none | -364.35 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 17.96 | — | 0.687 [0.666, 0.708] | 55.7 | 43.1 | ok |
| skarve-skv (P) | 26.07 | 1.455 [1.411, 1.501] | — | 75.4 | 29.7 | ok |
| exact-feature | 26.73 | 1.508 [1.412, 1.632] | 1.021 [0.986, 1.129] | 70.7 | 120.5 | ok |
| exact-raster | 332.06 | 18.624 [18.078, 19.412] | 12.824 [12.345, 13.074] | 1,243.5 | 584.4 | ok |
| gdal-feature | 26.48 | 1.441 [1.331, 1.583] | 1.024 [0.924, 1.058] | 68.6 | 118.8 | ok |
| gdal-raster | 831.29 | 46.130 [43.753, 47.463] | 31.893 [30.429, 32.836] | 2,525.7 | 198.6 | ok |
| terrio | 24.67 | 1.350 [1.315, 1.400] | 0.947 [0.894, 1.020] | 83.4 | 91.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,783.15 | 212.66 | skarve | no finite | none | -3,890.66 |
| skarve-skv | 3,783.15 | 212.66 | terrio | no finite | none | -3,802.60 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.62 | — | 0.919 [0.842, 0.946] | 45.6 | 46.1 | ok |
| skarve-skv (P) | 49.77 | 1.088 [1.057, 1.187] | — | 49.7 | 28.6 | ok |
| exact-feature | 56.71 | 1.227 [1.180, 1.282] | 1.125 [1.020, 1.161] | 56.6 | 116.4 | ok |
| exact-raster | 873.63 | 19.194 [18.835, 19.602] | 17.634 [16.147, 17.841] | 873.5 | 711.4 | ok |
| gdal-feature | 48.39 | 1.072 [1.057, 1.088] | 0.983 [0.904, 0.997] | 48.1 | 114.6 | ok |
| gdal-raster | 1,222.76 | 26.661 [25.933, 27.908] | 24.339 [22.924, 24.974] | 1,222.6 | 327.7 | ok |
| terrio | 60.55 | 1.327 [1.295, 1.351] | 1.205 [1.121, 1.241] | 60.5 | 90.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,652.36 | 212.66 | skarve | no finite | none | -7,714.48 |
| skarve-skv | 7,652.36 | 212.66 | gdal-feature | no finite | none | -7,673.29 |

### brussels_1_thirty · Brussels · 30 km radius · 1 band · 4 CPUs

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 10.48 | — | 1.051 [1.041, 1.073] | 10.7 | 27.5 | ok |
| skarve-skv (P) | 10.02 | 0.951 [0.932, 0.960] | — | 10.3 | 24.9 | ok |
| exact-feature | 16.10 | 1.532 [1.490, 1.582] | 1.633 [1.572, 1.683] | 25.0 | 108.7 | ok |
| exact-raster | 24.88 | 2.375 [2.307, 2.493] | 2.533 [2.467, 2.562] | 64.7 | 122.8 | ok |
| gdal-feature | 14.37 | 1.372 [1.341, 1.422] | 1.431 [1.404, 1.509] | 23.8 | 112.6 | ok |
| gdal-raster | 60.24 | 5.718 [5.669, 5.869] | 6.082 [5.968, 6.149] | 161.5 | 183.0 | ok |
| terrio | 10.01 | 0.951 [0.937, 0.978] | 1.011 [0.995, 1.019] | 19.5 | 79.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 229.56 | 10.66 | skarve | 502 | none | -222.44 |
| skarve-skv | 229.56 | 10.66 | terrio | no finite | none | -228.44 |

### brussels_1_thirty · Brussels · 30 km radius · 1 band · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.89 | — | 1.039 [1.011, 1.065] | 9.9 | 27.7 | ok |
| skarve-skv (P) | 9.73 | 0.963 [0.939, 0.989] | — | 9.6 | 25.2 | ok |
| exact-feature | 20.67 | 2.082 [2.050, 2.150] | 2.128 [2.109, 2.217] | 20.6 | 101.0 | ok |
| exact-raster | 62.39 | 6.173 [5.988, 6.376] | 6.408 [6.334, 6.528] | 62.2 | 145.4 | ok |
| gdal-feature | 22.78 | 2.267 [2.206, 2.357] | 2.376 [2.272, 2.428] | 22.6 | 103.7 | ok |
| gdal-raster | 99.87 | 9.891 [9.315, 10.198] | 10.269 [9.472, 10.684] | 99.8 | 217.2 | ok |
| terrio | 14.17 | 1.416 [1.393, 1.489] | 1.482 [1.432, 1.537] | 14.1 | 82.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 368.06 | 10.66 | skarve | 2296 | none | -363.54 |
| skarve-skv | 368.06 | 10.66 | terrio | 83 | none | -306.98 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 45.15 | — | 0.657 [0.628, 0.693] | 160.1 | 43.8 | ok |
| skarve-skv (P) | 70.03 | 1.522 [1.444, 1.592] | — | 215.6 | 34.7 | ok |
| exact-feature | 129.80 | 2.903 [2.828, 2.951] | 1.891 [1.850, 1.947] | 324.2 | 208.3 | ok |
| exact-raster | 381.93 | 8.530 [8.377, 8.546] | 5.593 [5.316, 5.711] | 1,293.1 | 585.7 | ok |
| gdal-feature | 118.84 | 2.639 [2.515, 2.695] | 1.699 [1.622, 1.802] | 315.5 | 187.5 | ok |
| gdal-raster | 952.73 | 21.231 [20.767, 21.641] | 13.678 [13.374, 14.400] | 2,641.9 | 203.0 | ok |
| terrio | 82.48 | 1.791 [1.771, 1.823] | 1.180 [1.111, 1.235] | 262.8 | 216.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,783.15 | 212.66 | skarve | no finite | none | -4,095.29 |
| skarve-skv | 3,783.15 | 212.66 | terrio | 304 | none | -3,621.80 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 130.08 | — | 0.862 [0.842, 0.895] | 130.0 | 40.9 | ok |
| skarve-skv (P) | 151.34 | 1.160 [1.118, 1.188] | — | 151.3 | 27.1 | ok |
| exact-feature | 228.04 | 1.783 [1.751, 1.797] | 1.532 [1.501, 1.586] | 228.0 | 208.7 | ok |
| exact-raster | 937.83 | 7.251 [7.138, 7.345] | 6.287 [5.951, 6.421] | 937.7 | 712.5 | ok |
| gdal-feature | 249.75 | 1.932 [1.874, 1.994] | 1.642 [1.612, 1.707] | 249.6 | 180.9 | ok |
| gdal-raster | 1,304.82 | 10.057 [9.924, 10.492] | 8.717 [8.474, 9.021] | 1,304.7 | 327.1 | ok |
| terrio | 203.09 | 1.593 [1.541, 1.644] | 1.342 [1.331, 1.424] | 203.0 | 159.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,652.36 | 212.66 | skarve | no finite | none | -7,932.89 |
| skarve-skv | 7,652.36 | 212.66 | terrio | 148 | none | -6,949.31 |

### brussels_1_stores · Brussels · 256 overlapping 3 km zones · 1 band · 4 CPUs

WorldPop · Belgium · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 15.31 | — | 0.933 [0.925, 0.958] | 37.6 | 35.3 | ok |
| skarve-skv (P) | 16.26 | 1.071 [1.044, 1.082] | — | 39.9 | 32.6 | ok |
| exact-feature | 67.71 | 4.397 [4.352, 4.479] | 4.165 [4.024, 4.228] | 68.4 | 99.9 | ok |
| exact-raster | 68.71 | 4.525 [4.423, 4.557] | 4.261 [4.137, 4.302] | 109.1 | 123.1 | ok |
| gdal-feature | 55.72 | 3.624 [3.550, 3.746] | 3.386 [3.257, 3.502] | 56.1 | 100.1 | ok |
| gdal-raster | 93.04 | 6.091 [5.945, 6.263] | 5.818 [5.497, 5.906] | 195.8 | 176.9 | ok |
| terrio | 17.30 | 1.130 [1.113, 1.144] | 1.056 [1.021, 1.099] | 55.3 | 81.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 229.56 | 10.66 | skarve | no finite | none | -244.81 |
| skarve-skv | 229.56 | 10.66 | terrio | 220 | none | -218.77 |

### brussels_1_stores · Brussels · 256 overlapping 3 km zones · 1 band · 1 CPU

WorldPop · Belgium · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 28.09 | — | 1.004 [0.966, 1.019] | 28.0 | 34.0 | ok |
| skarve-skv (P) | 28.21 | 0.996 [0.981, 1.036] | — | 28.2 | 32.2 | ok |
| exact-feature | 60.28 | 2.131 [2.110, 2.203] | 2.141 [2.122, 2.208] | 60.3 | 96.1 | ok |
| exact-raster | 92.38 | 3.294 [3.254, 3.330] | 3.311 [3.217, 3.359] | 92.3 | 145.6 | ok |
| gdal-feature | 46.83 | 1.672 [1.626, 1.712] | 1.663 [1.625, 1.690] | 46.7 | 96.0 | ok |
| gdal-raster | 115.96 | 4.116 [4.076, 4.411] | 4.176 [4.094, 4.255] | 115.8 | 224.6 | ok |
| terrio | 33.82 | 1.196 [1.182, 1.213] | 1.206 [1.185, 1.220] | 33.8 | 76.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 368.06 | 10.66 | skarve | no finite | none | -368.07 |
| skarve-skv | 368.06 | 10.66 | terrio | 66 | none | -294.39 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 93.78 | — | 0.778 [0.764, 0.804] | 344.6 | 49.8 | ok |
| skarve-skv (P) | 116.35 | 1.286 [1.243, 1.309] | — | 424.2 | 36.4 | ok |
| exact-feature | 333.68 | 3.662 [3.407, 3.754] | 2.865 [2.740, 2.941] | 333.7 | 140.0 | ok |
| exact-raster | 480.49 | 5.021 [4.787, 5.529] | 3.921 [3.850, 4.237] | 1,300.3 | 590.2 | ok |
| gdal-feature | 319.82 | 3.542 [3.160, 3.771] | 2.724 [2.607, 2.840] | 320.0 | 127.4 | ok |
| gdal-raster | 1,545.55 | 17.214 [15.518, 17.489] | 13.322 [12.798, 13.567] | 3,181.1 | 209.3 | ok |
| terrio | 64.68 | 0.707 [0.683, 0.721] | 0.548 [0.542, 0.564] | 229.1 | 118.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,783.15 | 212.66 | skarve | no finite | none | -4,112.74 |
| skarve-skv | 3,783.15 | 212.66 | terrio | no finite | none | -4,474.99 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 137.28 | — | 0.761 [0.736, 0.783] | 137.2 | 49.3 | ok |
| skarve-skv (P) | 180.81 | 1.314 [1.278, 1.359] | — | 180.7 | 37.8 | ok |
| exact-feature | 251.88 | 1.822 [1.787, 1.955] | 1.387 [1.368, 1.470] | 251.8 | 117.8 | ok |
| exact-raster | 963.04 | 6.927 [6.793, 7.248] | 5.250 [5.122, 5.497] | 961.9 | 739.5 | ok |
| gdal-feature | 164.18 | 1.194 [1.186, 1.230] | 0.909 [0.900, 0.939] | 164.1 | 116.3 | ok |
| gdal-raster | 1,865.99 | 13.498 [13.018, 13.927] | 10.428 [9.822, 10.473] | 1,865.5 | 331.0 | ok |
| terrio | 145.60 | 1.056 [1.019, 1.075] | 0.814 [0.787, 0.845] | 145.5 | 107.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 7,652.36 | 212.66 | skarve | no finite | none | -8,226.29 |
| skarve-skv | 7,652.36 | 212.66 | terrio | no finite | none | -8,123.54 |

## Brussels population replications · [gha-52363816878-161962312379](https://github.com/FlorentCf/skarve/actions/runs/52363816878/job/161962312379)

Engine 3071aa403975049a5a64cbc714c989d969875615 • AMD EPYC 9V45 96-Core Processor • CPUs [0, 1, 2, 3] · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### brussels_1_three · Brussels · 3 km radius · 1 band · 4 CPUs

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.97 | — | 1.003 [0.959, 1.048] | 4.3 | 25.3 | ok |
| skarve-skv (P) | 3.94 | 0.997 [0.954, 1.042] | — | 4.3 | 24.8 | ok |
| exact-feature | 4.57 | 1.143 [1.012, 1.248] | 1.110 [0.869, 1.250] | 6.2 | 98.3 | ok |
| exact-raster | 15.64 | 4.016 [3.847, 4.459] | 3.973 [3.854, 4.183] | 50.5 | 121.4 | ok |
| gdal-feature | 4.61 | 1.163 [1.113, 1.270] | 1.158 [1.055, 1.273] | 6.4 | 97.1 | ok |
| gdal-raster | 51.19 | 12.770 [12.291, 13.470] | 12.980 [11.420, 13.508] | 142.7 | 175.2 | ok |
| terrio | 3.15 | 0.774 [0.729, 0.829] | 0.771 [0.698, 0.820] | 6.9 | 71.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 179.55 | 10.66 | skarve | 5023 | none | -185.62 |
| skarve-skv | 179.55 | 10.66 | terrio | no finite | none | -197.12 |

### brussels_1_three · Brussels · 3 km radius · 1 band · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 3.78 | — | 0.996 [0.955, 1.088] | 3.8 | 25.5 | ok |
| skarve-skv (P) | 3.79 | 1.004 [0.919, 1.047] | — | 3.8 | 25.3 | ok |
| exact-feature | 5.44 | 1.431 [1.389, 1.476] | 1.409 [1.378, 1.520] | 5.4 | 94.9 | ok |
| exact-raster | 47.93 | 12.702 [12.313, 13.190] | 12.598 [12.353, 13.331] | 47.8 | 144.0 | ok |
| gdal-feature | 5.48 | 1.398 [1.323, 1.471] | 1.426 [1.225, 1.480] | 5.5 | 95.0 | ok |
| gdal-raster | 83.72 | 22.001 [20.590, 22.781] | 21.825 [20.433, 23.593] | 83.6 | 213.7 | ok |
| terrio | 3.78 | 1.000 [0.966, 1.015] | 0.986 [0.961, 1.024] | 3.8 | 70.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 333.56 | 10.66 | skarve | no finite | none | -334.53 |
| skarve-skv | 333.56 | 10.66 | terrio | no finite | none | -335.26 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 15.20 | — | 0.595 [0.580, 0.616] | 46.7 | 43.6 | ok |
| skarve-skv (P) | 24.98 | 1.680 [1.623, 1.723] | — | 73.0 | 30.0 | ok |
| exact-feature | 25.71 | 1.710 [1.519, 1.898] | 1.020 [0.918, 1.101] | 62.3 | 120.4 | ok |
| exact-raster | 268.13 | 18.148 [17.529, 18.372] | 10.703 [10.557, 11.011] | 996.4 | 584.5 | ok |
| gdal-feature | 26.72 | 1.792 [1.644, 1.861] | 1.070 [1.028, 1.104] | 60.2 | 119.8 | ok |
| gdal-raster | 610.36 | 41.924 [40.998, 42.366] | 24.652 [24.272, 25.255] | 2,080.5 | 198.9 | ok |
| terrio | 21.35 | 1.405 [1.375, 1.611] | 0.836 [0.814, 0.938] | 68.8 | 91.4 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,401.37 | 212.66 | skarve | no finite | none | -3,533.96 |
| skarve-skv | 3,401.37 | 212.66 | terrio | no finite | none | -3,442.46 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 42.04 | — | 0.963 [0.878, 0.990] | 42.0 | 46.3 | ok |
| skarve-skv (P) | 43.16 | 1.038 [1.010, 1.140] | — | 43.1 | 29.3 | ok |
| exact-feature | 50.14 | 1.193 [1.172, 1.230] | 1.137 [1.054, 1.191] | 50.1 | 116.7 | ok |
| exact-raster | 742.27 | 17.974 [17.579, 18.286] | 17.380 [15.484, 17.995] | 742.1 | 711.5 | ok |
| gdal-feature | 43.45 | 1.042 [1.027, 1.068] | 1.011 [0.916, 1.052] | 43.4 | 114.8 | ok |
| gdal-raster | 852.99 | 20.522 [20.029, 21.118] | 19.740 [17.877, 20.361] | 852.8 | 327.9 | ok |
| terrio | 52.07 | 1.243 [1.223, 1.267] | 1.200 [1.087, 1.243] | 51.9 | 90.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,672.72 | 212.66 | skarve | no finite | none | -6,709.50 |
| skarve-skv | 6,672.72 | 212.66 | gdal-feature | 23392 | none | -6,677.30 |

### brussels_1_thirty · Brussels · 30 km radius · 1 band · 4 CPUs

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.64 | — | 1.083 [1.059, 1.105] | 9.9 | 27.8 | ok |
| skarve-skv (P) | 8.93 | 0.924 [0.905, 0.944] | — | 9.3 | 25.2 | ok |
| exact-feature | 13.50 | 1.418 [1.374, 1.447] | 1.531 [1.476, 1.582] | 21.2 | 109.5 | ok |
| exact-raster | 20.88 | 2.178 [2.125, 2.302] | 2.326 [2.275, 2.567] | 55.4 | 122.7 | ok |
| gdal-feature | 11.53 | 1.189 [1.140, 1.262] | 1.280 [1.235, 1.360] | 19.0 | 112.7 | ok |
| gdal-raster | 47.50 | 4.874 [4.843, 5.189] | 5.327 [5.169, 5.665] | 134.4 | 183.4 | ok |
| terrio | 8.72 | 0.915 [0.839, 0.948] | 0.978 [0.912, 1.023] | 16.3 | 81.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 179.55 | 10.66 | skarve | 254 | none | -172.25 |
| skarve-skv | 179.55 | 10.66 | terrio | no finite | none | -185.55 |

### brussels_1_thirty · Brussels · 30 km radius · 1 band · 1 CPU

WorldPop · Belgium · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 9.22 | — | 1.050 [1.028, 1.086] | 9.2 | 28.3 | ok |
| skarve-skv (P) | 8.81 | 0.952 [0.921, 0.973] | — | 8.8 | 25.5 | ok |
| exact-feature | 18.58 | 1.999 [1.911, 2.044] | 2.085 [2.066, 2.141] | 18.4 | 101.3 | ok |
| exact-raster | 55.74 | 6.028 [5.779, 6.090] | 6.307 [6.260, 6.416] | 55.6 | 145.3 | ok |
| gdal-feature | 19.88 | 2.159 [2.076, 2.205] | 2.259 [2.235, 2.306] | 19.7 | 103.9 | ok |
| gdal-raster | 89.56 | 9.304 [8.992, 9.806] | 10.027 [9.241, 10.283] | 89.5 | 217.2 | ok |
| terrio | 12.27 | 1.322 [1.266, 1.364] | 1.387 [1.360, 1.427] | 12.2 | 82.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 333.56 | 10.66 | skarve | 820 | none | -326.97 |
| skarve-skv | 333.56 | 10.66 | terrio | 97 | none | -287.68 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 36.73 | — | 0.593 [0.577, 0.655] | 131.7 | 44.3 | ok |
| skarve-skv (P) | 61.82 | 1.687 [1.526, 1.734] | — | 193.3 | 34.8 | ok |
| exact-feature | 109.41 | 2.996 [2.904, 3.036] | 1.798 [1.738, 1.927] | 286.3 | 208.6 | ok |
| exact-raster | 309.83 | 8.451 [8.272, 8.548] | 4.987 [4.902, 5.434] | 1,041.4 | 585.6 | ok |
| gdal-feature | 103.82 | 2.806 [2.777, 2.893] | 1.734 [1.655, 1.802] | 269.3 | 187.2 | ok |
| gdal-raster | 691.43 | 18.766 [18.472, 19.073] | 11.184 [10.918, 12.176] | 2,172.3 | 203.0 | ok |
| terrio | 64.94 | 1.768 [1.664, 1.806] | 1.045 [1.023, 1.136] | 200.3 | 209.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,401.37 | 212.66 | skarve | no finite | none | -3,707.98 |
| skarve-skv | 3,401.37 | 212.66 | terrio | 1090 | none | -3,349.37 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 116.27 | — | 0.875 [0.858, 0.898] | 116.2 | 41.3 | ok |
| skarve-skv (P) | 131.35 | 1.143 [1.113, 1.165] | — | 131.1 | 27.8 | ok |
| exact-feature | 197.95 | 1.712 [1.672, 1.752] | 1.513 [1.468, 1.573] | 197.9 | 208.6 | ok |
| exact-raster | 798.69 | 6.871 [6.847, 6.995] | 6.080 [5.981, 6.174] | 798.5 | 712.6 | ok |
| gdal-feature | 226.18 | 1.952 [1.924, 1.974] | 1.716 [1.694, 1.746] | 226.1 | 181.1 | ok |
| gdal-raster | 934.36 | 8.081 [7.898, 8.322] | 7.086 [6.959, 7.405] | 934.0 | 327.3 | ok |
| terrio | 167.11 | 1.451 [1.425, 1.511] | 1.268 [1.239, 1.332] | 167.0 | 159.7 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,672.72 | 212.66 | skarve | no finite | none | -6,896.16 |
| skarve-skv | 6,672.72 | 212.66 | terrio | 187 | none | -6,212.97 |

### brussels_1_stores · Brussels · 256 overlapping 3 km zones · 1 band · 4 CPUs

WorldPop · Belgium · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.94 | — | 0.941 [0.823, 1.016] | 32.7 | 35.1 | ok |
| skarve-skv (P) | 13.70 | 1.063 [0.985, 1.214] | — | 35.0 | 34.0 | ok |
| exact-feature | 49.89 | 3.848 [3.658, 3.928] | 3.667 [3.172, 3.758] | 50.9 | 101.1 | ok |
| exact-raster | 56.02 | 4.345 [4.067, 4.412] | 4.109 [3.563, 4.154] | 91.5 | 122.9 | ok |
| gdal-feature | 42.11 | 3.255 [3.076, 3.324] | 3.085 [2.672, 3.128] | 43.8 | 100.6 | ok |
| gdal-raster | 74.89 | 5.821 [5.472, 5.877] | 5.467 [4.973, 5.557] | 162.4 | 201.4 | ok |
| terrio | 14.47 | 1.111 [1.047, 1.135] | 1.044 [0.936, 1.084] | 45.6 | 81.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 179.55 | 10.66 | skarve | no finite | none | -192.29 |
| skarve-skv | 179.55 | 10.66 | terrio | 235 | none | -176.90 |

### brussels_1_stores · Brussels · 256 overlapping 3 km zones · 1 band · 1 CPU

WorldPop · Belgium · 256 zones · 1 band · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 26.07 | — | 0.987 [0.973, 1.032] | 26.0 | 33.6 | ok |
| skarve-skv (P) | 26.19 | 1.013 [0.969, 1.028] | — | 26.1 | 32.5 | ok |
| exact-feature | 45.66 | 1.756 [1.695, 1.769] | 1.742 [1.727, 1.773] | 45.6 | 96.2 | ok |
| exact-raster | 75.39 | 2.899 [2.837, 2.931] | 2.882 [2.850, 2.917] | 75.3 | 146.0 | ok |
| gdal-feature | 36.34 | 1.382 [1.364, 1.430] | 1.394 [1.359, 1.408] | 36.3 | 95.8 | ok |
| gdal-raster | 92.56 | 3.588 [3.496, 3.619] | 3.535 [3.506, 3.608] | 92.5 | 224.5 | ok |
| terrio | 27.53 | 1.052 [1.030, 1.076] | 1.057 [1.042, 1.067] | 27.5 | 76.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 333.56 | 10.66 | skarve | no finite | none | -331.86 |
| skarve-skv | 333.56 | 10.66 | terrio | 249 | none | -316.92 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 82.00 | — | 0.772 [0.753, 0.797] | 301.8 | 51.3 | ok |
| skarve-skv (P) | 107.08 | 1.296 [1.255, 1.327] | — | 392.4 | 36.9 | ok |
| exact-feature | 240.63 | 2.920 [2.819, 2.982] | 2.262 [2.230, 2.273] | 258.0 | 140.9 | ok |
| exact-raster | 399.30 | 4.864 [4.767, 4.951] | 3.757 [3.692, 3.797] | 1,122.2 | 589.6 | ok |
| gdal-feature | 226.94 | 2.757 [2.580, 2.803] | 2.128 [2.066, 2.149] | 259.2 | 130.2 | ok |
| gdal-raster | 1,187.89 | 14.549 [14.125, 14.772] | 11.138 [10.892, 11.345] | 2,635.1 | 202.2 | ok |
| terrio | 52.38 | 0.635 [0.615, 0.655] | 0.492 [0.474, 0.511] | 182.2 | 121.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,401.37 | 212.66 | skarve | no finite | none | -3,710.89 |
| skarve-skv | 3,401.37 | 212.66 | terrio | no finite | none | -4,096.88 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 129.57 | — | 0.777 [0.766, 0.787] | 129.5 | 47.8 | ok |
| skarve-skv (P) | 166.95 | 1.288 [1.270, 1.306] | — | 166.9 | 40.3 | ok |
| exact-feature | 195.77 | 1.509 [1.489, 1.535] | 1.170 [1.152, 1.205] | 195.6 | 117.7 | ok |
| exact-raster | 788.67 | 6.100 [6.038, 6.201] | 4.749 [4.639, 4.787] | 788.5 | 739.2 | ok |
| gdal-feature | 141.07 | 1.089 [1.083, 1.095] | 0.845 [0.834, 0.858] | 141.0 | 116.2 | ok |
| gdal-raster | 1,434.37 | 11.014 [10.971, 11.203] | 8.570 [8.456, 8.734] | 1,434.0 | 330.7 | ok |
| terrio | 136.37 | 1.038 [1.002, 1.065] | 0.807 [0.778, 0.834] | 136.3 | 107.9 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,672.72 | 212.66 | skarve | no finite | none | -7,159.99 |
| skarve-skv | 6,672.72 | 212.66 | terrio | no finite | none | -7,099.37 |

## Fixed twenty-band SKV recipes · [gha-52344589593-161896314761](https://github.com/FlorentCf/skarve/actions/runs/52344589593/job/161896314761)

AMD EPYC 7763 64-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### brussels_20_three · Brussels · 3 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 20.25 | — | 0.617 [0.604, 0.633] | 65.1 | 43.4 | ok |
| skarve-skv (P) | 33.23 | 1.622 [1.579, 1.655] | — | 99.6 | 29.8 | ok |
| skarve-skv-128 (P) | 9.80 | 0.475 [0.458, 0.492] | 0.291 [0.285, 0.300] | 29.2 | 25.9 | ok |
| skarve-skv-64 (P) | 5.06 | 0.244 [0.237, 0.250] | 0.151 [0.147, 0.158] | 12.0 | 24.9 | ok |
| skarve-skv-256d (P) | 25.02 | 1.215 [1.146, 1.259] | 0.751 [0.721, 0.771] | 70.1 | 30.4 | ok |
| skarve-skv-128d (P) | 7.59 | 0.371 [0.354, 0.391] | 0.225 [0.220, 0.239] | 20.7 | 26.4 | ok |
| skarve-skv-128d1 (P) | 7.75 | 0.381 [0.357, 0.386] | 0.235 [0.222, 0.240] | 21.4 | 26.1 | ok |
| skarve-skv-128d20 (P) | 7.64 | 0.370 [0.348, 0.389] | 0.227 [0.218, 0.237] | 20.8 | 26.4 | ok |
| skarve-skv-128r20 (P) | 59.45 | 2.929 [2.744, 3.036] | 1.784 [1.693, 1.858] | 193.4 | 35.1 | ok |
| skarve-skv-64r20 (P) | 17.72 | 0.845 [0.816, 0.880] | 0.517 [0.511, 0.544] | 54.2 | 27.3 | ok |
| terrio | 31.16 | 1.531 [1.443, 1.579] | 0.929 [0.902, 0.987] | 107.7 | 91.4 | ok |
| exact-feature | 34.74 | 1.731 [1.641, 1.850] | 1.054 [0.959, 1.126] | 90.1 | 119.9 | ok |
| gdal-feature | 34.83 | 1.718 [1.610, 1.823] | 1.048 [0.993, 1.119] | 86.9 | 119.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,022.17 | 212.66 | skarve | no finite | none | -4,185.05 |
| skarve-skv | 4,022.17 | 212.66 | terrio | no finite | none | -4,042.83 |
| skarve-skv-128 | 3,743.51 | 213.26 | skarve | 359 | none | -3,600.50 |
| skarve-skv-128 | 3,743.51 | 213.26 | terrio | 176 | none | -3,458.28 |
| skarve-skv-64 | 3,599.97 | 217.44 | skarve | 237 | none | -3,396.21 |
| skarve-skv-64 | 3,599.97 | 217.44 | terrio | 138 | none | -3,254.00 |
| skarve-skv-256d | 3,585.63 | 181.91 | skarve | no finite | none | -3,641.27 |
| skarve-skv-256d | 3,585.63 | 181.91 | terrio | 585 | none | -3,499.06 |
| skarve-skv-128d | 3,299.48 | 183.23 | skarve | 261 | none | -3,130.36 |
| skarve-skv-128d | 3,299.48 | 183.23 | terrio | 141 | none | -2,988.15 |
| skarve-skv-128d1 | 3,268.92 | 183.23 | skarve | 262 | none | -3,100.06 |
| skarve-skv-128d1 | 3,268.92 | 183.23 | terrio | 140 | none | -2,957.85 |
| skarve-skv-128d20 | 3,566.53 | 183.23 | skarve | 283 | none | -3,395.97 |
| skarve-skv-128d20 | 3,566.53 | 183.23 | terrio | 152 | none | -3,253.76 |
| skarve-skv-128r20 | 4,936.66 | 170.22 | skarve | no finite | none | -5,440.48 |
| skarve-skv-128r20 | 4,936.66 | 170.22 | terrio | no finite | none | -5,298.26 |
| skarve-skv-64r20 | 5,050.20 | 175.07 | skarve | 2000 | none | -5,008.54 |
| skarve-skv-64r20 | 5,050.20 | 175.07 | terrio | 376 | none | -4,866.32 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 54.39 | — | 0.580 [0.566, 0.622] | 195.2 | 44.0 | ok |
| skarve-skv (P) | 93.75 | 1.725 [1.607, 1.766] | — | 301.4 | 34.8 | ok |
| skarve-skv-128 (P) | 54.77 | 0.992 [0.932, 1.019] | 0.581 [0.539, 0.630] | 189.1 | 29.3 | ok |
| skarve-skv-64 (P) | 51.25 | 0.941 [0.930, 0.968] | 0.547 [0.540, 0.597] | 151.7 | 27.9 | ok |
| skarve-skv-256d (P) | 71.19 | 1.301 [1.264, 1.431] | 0.769 [0.715, 0.897] | 222.3 | 34.8 | ok |
| skarve-skv-128d (P) | 36.25 | 0.666 [0.656, 0.677] | 0.396 [0.377, 0.411] | 125.0 | 29.9 | ok |
| skarve-skv-128d1 (P) | 42.00 | 0.772 [0.754, 0.784] | 0.447 [0.439, 0.481] | 141.3 | 29.3 | ok |
| skarve-skv-128d20 (P) | 34.79 | 0.637 [0.634, 0.660] | 0.374 [0.364, 0.396] | 121.3 | 31.0 | ok |
| skarve-skv-128r20 (P) | 119.01 | 2.185 [2.096, 2.206] | 1.260 [1.214, 1.294] | 404.1 | 39.4 | ok |
| skarve-skv-64r20 (P) | 49.80 | 0.915 [0.906, 0.925] | 0.532 [0.519, 0.574] | 158.0 | 30.2 | ok |
| terrio | 100.74 | 1.844 [1.809, 1.901] | 1.100 [1.056, 1.151] | 330.2 | 185.1 | ok |
| exact-feature | 163.12 | 2.999 [2.928, 3.047] | 1.765 [1.703, 1.822] | 424.3 | 208.0 | ok |
| gdal-feature | 144.78 | 2.661 [2.596, 2.683] | 1.544 [1.533, 1.597] | 396.7 | 188.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,022.17 | 212.66 | skarve | no finite | none | -4,499.76 |
| skarve-skv | 4,022.17 | 212.66 | terrio | 576 | none | -3,879.17 |
| skarve-skv-128 | 3,743.51 | 213.26 | skarve | no finite | none | -3,731.49 |
| skarve-skv-128 | 3,743.51 | 213.26 | terrio | 82 | none | -3,110.90 |
| skarve-skv-64 | 3,599.97 | 217.44 | skarve | 1147 | none | -3,563.01 |
| skarve-skv-64 | 3,599.97 | 217.44 | terrio | 73 | none | -2,942.42 |
| skarve-skv-256d | 3,585.63 | 181.91 | skarve | no finite | none | -3,831.15 |
| skarve-skv-256d | 3,585.63 | 181.91 | terrio | 122 | none | -3,210.56 |
| skarve-skv-128d | 3,299.48 | 183.23 | skarve | 182 | none | -3,061.94 |
| skarve-skv-128d | 3,299.48 | 183.23 | terrio | 52 | none | -2,441.34 |
| skarve-skv-128d1 | 3,268.92 | 183.23 | skarve | 264 | none | -3,103.53 |
| skarve-skv-128d1 | 3,268.92 | 183.23 | terrio | 56 | none | -2,482.94 |
| skarve-skv-128d20 | 3,566.53 | 183.23 | skarve | 183 | none | -3,313.33 |
| skarve-skv-128d20 | 3,566.53 | 183.23 | terrio | 55 | none | -2,692.74 |
| skarve-skv-128r20 | 4,936.66 | 170.22 | skarve | no finite | none | -5,742.94 |
| skarve-skv-128r20 | 4,936.66 | 170.22 | terrio | no finite | none | -5,122.35 |
| skarve-skv-64r20 | 5,050.20 | 175.07 | skarve | 1101 | none | -4,988.35 |
| skarve-skv-64r20 | 5,050.20 | 175.07 | terrio | 100 | none | -4,367.76 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 131.55 | — | 0.779 [0.763, 0.784] | 490.4 | 50.3 | ok |
| skarve-skv (P) | 169.14 | 1.283 [1.275, 1.310] | — | 634.4 | 37.0 | ok |
| skarve-skv-128 (P) | 98.97 | 0.751 [0.746, 0.758] | 0.584 [0.579, 0.590] | 366.0 | 34.1 | ok |
| skarve-skv-64 (P) | 70.78 | 0.538 [0.532, 0.544] | 0.419 [0.413, 0.423] | 250.0 | 33.4 | ok |
| skarve-skv-256d (P) | 158.23 | 1.201 [1.174, 1.214] | 0.926 [0.913, 0.944] | 579.3 | 37.6 | ok |
| skarve-skv-128d (P) | 89.32 | 0.680 [0.674, 0.683] | 0.529 [0.519, 0.533] | 325.0 | 35.4 | ok |
| skarve-skv-128d1 (P) | 91.07 | 0.688 [0.685, 0.700] | 0.535 [0.530, 0.541] | 331.1 | 34.4 | ok |
| skarve-skv-128d20 (P) | 89.52 | 0.679 [0.673, 0.686] | 0.526 [0.514, 0.536] | 323.7 | 35.2 | ok |
| skarve-skv-128r20 (P) | 187.51 | 1.427 [1.409, 1.441] | 1.110 [1.076, 1.123] | 711.6 | 45.2 | ok |
| skarve-skv-64r20 (P) | 86.37 | 0.652 [0.638, 0.662] | 0.506 [0.499, 0.514] | 309.9 | 35.2 | ok |
| terrio | 89.55 | 0.681 [0.675, 0.688] | 0.530 [0.523, 0.538] | 324.0 | 119.4 | ok |
| exact-feature | 430.57 | 3.279 [3.263, 3.287] | 2.545 [2.502, 2.566] | 461.6 | 134.2 | ok |
| gdal-feature | 338.66 | 2.580 [2.550, 2.634] | 1.997 [1.977, 2.035] | 391.8 | 128.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 4,022.17 | 212.66 | skarve | no finite | none | -4,520.17 |
| skarve-skv | 4,022.17 | 212.66 | terrio | no finite | none | -5,060.85 |
| skarve-skv-128 | 3,743.51 | 213.26 | skarve | 115 | none | -3,318.61 |
| skarve-skv-128 | 3,743.51 | 213.26 | terrio | no finite | none | -3,859.29 |
| skarve-skv-64 | 3,599.97 | 217.44 | skarve | 60 | none | -2,822.97 |
| skarve-skv-64 | 3,599.97 | 217.44 | terrio | 192 | none | -3,363.65 |
| skarve-skv-256d | 3,585.63 | 181.91 | skarve | no finite | none | -3,920.82 |
| skarve-skv-256d | 3,585.63 | 181.91 | terrio | no finite | none | -4,461.50 |
| skarve-skv-128d | 3,299.48 | 183.23 | skarve | 79 | none | -2,749.13 |
| skarve-skv-128d | 3,299.48 | 183.23 | terrio | 14102 | none | -3,289.81 |
| skarve-skv-128d1 | 3,268.92 | 183.23 | skarve | 81 | none | -2,743.66 |
| skarve-skv-128d1 | 3,268.92 | 183.23 | terrio | no finite | none | -3,284.34 |
| skarve-skv-128d20 | 3,566.53 | 183.23 | skarve | 85 | none | -3,018.75 |
| skarve-skv-128d20 | 3,566.53 | 183.23 | terrio | 116223 | none | -3,559.43 |
| skarve-skv-128r20 | 4,936.66 | 170.22 | skarve | no finite | none | -5,666.75 |
| skarve-skv-128r20 | 4,936.66 | 170.22 | terrio | no finite | none | -6,207.43 |
| skarve-skv-64r20 | 5,050.20 | 175.07 | skarve | 112 | none | -4,458.97 |
| skarve-skv-64r20 | 5,050.20 | 175.07 | terrio | 1585 | none | -4,999.65 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 59.27 | — | 0.926 [0.922, 0.931] | 59.2 | 40.7 | ok |
| skarve-skv (P) | 64.01 | 1.080 [1.074, 1.085] | — | 64.0 | 28.5 | ok |
| skarve-skv-128 (P) | 19.78 | 0.334 [0.331, 0.336] | 0.309 [0.306, 0.312] | 19.8 | 26.0 | ok |
| skarve-skv-64 (P) | 7.68 | 0.130 [0.128, 0.132] | 0.120 [0.119, 0.123] | 7.6 | 24.8 | ok |
| skarve-skv-256d (P) | 37.64 | 0.635 [0.631, 0.641] | 0.588 [0.584, 0.595] | 37.6 | 27.9 | ok |
| skarve-skv-128d (P) | 12.74 | 0.215 [0.214, 0.217] | 0.199 [0.197, 0.202] | 12.7 | 24.9 | ok |
| skarve-skv-128d1 (P) | 14.11 | 0.238 [0.235, 0.243] | 0.221 [0.218, 0.226] | 14.0 | 25.2 | ok |
| skarve-skv-128d20 (P) | 13.67 | 0.231 [0.229, 0.234] | 0.214 [0.212, 0.217] | 13.7 | 24.9 | ok |
| skarve-skv-128r20 (P) | 66.30 | 1.113 [1.102, 1.124] | 1.036 [1.020, 1.041] | 66.3 | 30.2 | ok |
| skarve-skv-64r20 (P) | 19.06 | 0.322 [0.318, 0.325] | 0.297 [0.294, 0.302] | 18.9 | 25.6 | ok |
| terrio | 70.22 | 1.186 [1.177, 1.193] | 1.099 [1.093, 1.102] | 70.1 | 90.0 | ok |
| exact-feature | 69.44 | 1.170 [1.168, 1.185] | 1.086 [1.076, 1.096] | 69.4 | 116.4 | ok |
| gdal-feature | 60.24 | 1.015 [1.011, 1.020] | 0.942 [0.936, 0.946] | 60.1 | 114.5 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8,260.51 | 212.66 | skarve | no finite | none | -8,330.71 |
| skarve-skv | 8,260.51 | 212.66 | gdal-feature | no finite | none | -8,318.75 |
| skarve-skv-128 | 7,867.16 | 213.26 | skarve | 200 | none | -7,353.49 |
| skarve-skv-128 | 7,867.16 | 213.26 | gdal-feature | 195 | none | -7,341.53 |
| skarve-skv-64 | 7,055.43 | 217.44 | skarve | 137 | none | -6,384.69 |
| skarve-skv-64 | 7,055.43 | 217.44 | gdal-feature | 135 | none | -6,372.73 |
| skarve-skv-256d | 7,081.74 | 181.91 | skarve | 328 | none | -6,801.16 |
| skarve-skv-256d | 7,081.74 | 181.91 | gdal-feature | 314 | none | -6,789.20 |
| skarve-skv-128d | 6,813.91 | 183.23 | skarve | 147 | none | -6,208.92 |
| skarve-skv-128d | 6,813.91 | 183.23 | gdal-feature | 144 | none | -6,196.96 |
| skarve-skv-128d1 | 6,914.51 | 183.23 | skarve | 154 | none | -6,327.43 |
| skarve-skv-128d1 | 6,914.51 | 183.23 | gdal-feature | 150 | none | -6,315.47 |
| skarve-skv-128d20 | 7,356.99 | 183.23 | skarve | 162 | none | -6,764.55 |
| skarve-skv-128d20 | 7,356.99 | 183.23 | gdal-feature | 158 | none | -6,752.59 |
| skarve-skv-128r20 | 8,493.85 | 170.22 | skarve | no finite | none | -8,581.12 |
| skarve-skv-128r20 | 8,493.85 | 170.22 | gdal-feature | no finite | none | -8,569.16 |
| skarve-skv-64r20 | 8,702.11 | 175.07 | skarve | 217 | none | -8,178.78 |
| skarve-skv-64r20 | 8,702.11 | 175.07 | gdal-feature | 212 | none | -8,166.82 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 162.04 | — | 0.832 [0.815, 0.846] | 161.9 | 40.5 | ok |
| skarve-skv (P) | 194.84 | 1.202 [1.181, 1.227] | — | 194.7 | 27.7 | ok |
| skarve-skv-128 (P) | 140.20 | 0.867 [0.863, 0.869] | 0.720 [0.708, 0.733] | 140.1 | 28.1 | ok |
| skarve-skv-64 (P) | 121.20 | 0.750 [0.746, 0.755] | 0.622 [0.612, 0.633] | 121.2 | 26.3 | ok |
| skarve-skv-256d (P) | 123.31 | 0.761 [0.757, 0.770] | 0.633 [0.623, 0.649] | 123.3 | 27.4 | ok |
| skarve-skv-128d (P) | 90.52 | 0.560 [0.556, 0.563] | 0.467 [0.457, 0.474] | 90.5 | 28.0 | ok |
| skarve-skv-128d1 (P) | 94.75 | 0.584 [0.580, 0.588] | 0.484 [0.476, 0.498] | 94.7 | 27.7 | ok |
| skarve-skv-128d20 (P) | 88.84 | 0.550 [0.546, 0.555] | 0.456 [0.448, 0.466] | 88.8 | 29.5 | ok |
| skarve-skv-128r20 (P) | 284.01 | 1.754 [1.745, 1.760] | 1.459 [1.434, 1.479] | 283.8 | 32.5 | ok |
| skarve-skv-64r20 (P) | 126.17 | 0.779 [0.777, 0.782] | 0.650 [0.634, 0.660] | 126.1 | 26.5 | ok |
| terrio | 232.11 | 1.434 [1.387, 1.444] | 1.179 [1.160, 1.199] | 232.0 | 159.6 | ok |
| exact-feature | 276.38 | 1.703 [1.692, 1.804] | 1.429 [1.380, 1.479] | 276.4 | 208.5 | ok |
| gdal-feature | 300.55 | 1.853 [1.846, 1.877] | 1.534 [1.513, 1.581] | 300.5 | 181.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8,260.51 | 212.66 | skarve | no finite | none | -8,690.64 |
| skarve-skv | 8,260.51 | 212.66 | terrio | 222 | none | -7,798.96 |
| skarve-skv-128 | 7,867.16 | 213.26 | skarve | 361 | none | -7,587.42 |
| skarve-skv-128 | 7,867.16 | 213.26 | terrio | 86 | none | -6,695.74 |
| skarve-skv-64 | 7,055.43 | 217.44 | skarve | 173 | none | -6,529.46 |
| skarve-skv-64 | 7,055.43 | 217.44 | terrio | 64 | none | -5,637.78 |
| skarve-skv-256d | 7,081.74 | 181.91 | skarve | 183 | none | -6,584.37 |
| skarve-skv-256d | 7,081.74 | 181.91 | terrio | 66 | none | -5,692.69 |
| skarve-skv-128d | 6,813.91 | 183.23 | skarve | 96 | none | -5,888.59 |
| skarve-skv-128d | 6,813.91 | 183.23 | terrio | 49 | none | -4,996.91 |
| skarve-skv-128d1 | 6,914.51 | 183.23 | skarve | 103 | none | -6,040.68 |
| skarve-skv-128d1 | 6,914.51 | 183.23 | terrio | 51 | none | -5,149.00 |
| skarve-skv-128d20 | 7,356.99 | 183.23 | skarve | 101 | none | -6,410.33 |
| skarve-skv-128d20 | 7,356.99 | 183.23 | terrio | 52 | none | -5,518.65 |
| skarve-skv-128r20 | 8,493.85 | 170.22 | skarve | no finite | none | -10,078.38 |
| skarve-skv-128r20 | 8,493.85 | 170.22 | terrio | no finite | none | -9,186.69 |
| skarve-skv-64r20 | 8,702.11 | 175.07 | skarve | 243 | none | -8,238.34 |
| skarve-skv-64r20 | 8,702.11 | 175.07 | terrio | 83 | none | -7,346.66 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 209.74 | — | 0.771 [0.768, 0.773] | 209.7 | 50.2 | ok |
| skarve-skv (P) | 272.44 | 1.298 [1.294, 1.302] | — | 272.4 | 36.0 | ok |
| skarve-skv-128 (P) | 149.16 | 0.711 [0.707, 0.723] | 0.548 [0.544, 0.556] | 149.1 | 42.0 | ok |
| skarve-skv-64 (P) | 134.88 | 0.642 [0.640, 0.648] | 0.495 [0.493, 0.498] | 134.8 | 46.4 | ok |
| skarve-skv-256d (P) | 217.76 | 1.037 [1.034, 1.043] | 0.800 [0.797, 0.803] | 217.7 | 39.5 | ok |
| skarve-skv-128d (P) | 125.46 | 0.598 [0.591, 0.603] | 0.460 [0.457, 0.463] | 125.4 | 41.9 | ok |
| skarve-skv-128d1 (P) | 127.51 | 0.605 [0.595, 0.612] | 0.467 [0.462, 0.473] | 127.5 | 51.2 | ok |
| skarve-skv-128d20 (P) | 125.36 | 0.597 [0.595, 0.601] | 0.461 [0.458, 0.463] | 125.3 | 44.2 | ok |
| skarve-skv-128r20 (P) | 219.59 | 1.047 [1.037, 1.053] | 0.806 [0.802, 0.810] | 219.6 | 49.0 | ok |
| skarve-skv-64r20 (P) | 136.15 | 0.649 [0.647, 0.651] | 0.500 [0.500, 0.502] | 136.1 | 50.5 | ok |
| terrio | 186.92 | 0.891 [0.878, 0.911] | 0.688 [0.675, 0.701] | 186.8 | 107.8 | ok |
| exact-feature | 349.13 | 1.668 [1.663, 1.678] | 1.280 [1.277, 1.296] | 349.1 | 117.8 | ok |
| gdal-feature | 218.31 | 1.040 [1.037, 1.047] | 0.801 [0.800, 0.806] | 218.3 | 116.0 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 8,260.51 | 212.66 | skarve | no finite | none | -9,074.67 |
| skarve-skv | 8,260.51 | 212.66 | terrio | no finite | none | -9,364.49 |
| skarve-skv-128 | 7,867.16 | 213.26 | skarve | 130 | none | -7,083.64 |
| skarve-skv-128 | 7,867.16 | 213.26 | terrio | 209 | none | -7,373.46 |
| skarve-skv-64 | 7,055.43 | 217.44 | skarve | 95 | none | -6,082.60 |
| skarve-skv-64 | 7,055.43 | 217.44 | terrio | 136 | none | -6,372.42 |
| skarve-skv-256d | 7,081.74 | 181.91 | skarve | no finite | none | -7,186.23 |
| skarve-skv-256d | 7,081.74 | 181.91 | terrio | no finite | none | -7,476.05 |
| skarve-skv-128d | 6,813.91 | 183.23 | skarve | 81 | none | -5,718.59 |
| skarve-skv-128d | 6,813.91 | 183.23 | terrio | 111 | none | -6,008.40 |
| skarve-skv-128d1 | 6,914.51 | 183.23 | skarve | 85 | none | -5,842.07 |
| skarve-skv-128d1 | 6,914.51 | 183.23 | terrio | 117 | none | -6,131.89 |
| skarve-skv-128d20 | 7,356.99 | 183.23 | skarve | 88 | none | -6,259.88 |
| skarve-skv-128d20 | 7,356.99 | 183.23 | terrio | 120 | none | -6,549.70 |
| skarve-skv-128r20 | 8,493.85 | 170.22 | skarve | no finite | none | -8,617.92 |
| skarve-skv-128r20 | 8,493.85 | 170.22 | terrio | no finite | none | -8,907.73 |
| skarve-skv-64r20 | 8,702.11 | 175.07 | skarve | 119 | none | -7,750.15 |
| skarve-skv-64r20 | 8,702.11 | 175.07 | terrio | 172 | none | -8,039.96 |

## Fixed twenty-band SKV recipes · [gha-52344589593-161896315362](https://github.com/FlorentCf/skarve/actions/runs/52344589593/job/161896315362)

AMD EPYC 9V45 96-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/bdc18946e5efc970f9287f678aeff33b15525c09)

### brussels_20_three · Brussels · 3 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 13.89 | — | 0.625 [0.604, 0.700] | 41.8 | 44.5 | ok |
| skarve-skv (P) | 21.64 | 1.599 [1.429, 1.655] | — | 61.8 | 29.9 | ok |
| skarve-skv-128 (P) | 6.57 | 0.477 [0.440, 0.553] | 0.324 [0.285, 0.338] | 18.5 | 25.8 | ok |
| skarve-skv-64 (P) | 3.37 | 0.249 [0.224, 0.254] | 0.159 [0.150, 0.164] | 7.8 | 25.2 | ok |
| skarve-skv-256d (P) | 14.87 | 1.075 [0.901, 1.271] | 0.691 [0.650, 0.794] | 41.6 | 30.4 | ok |
| skarve-skv-128d (P) | 4.27 | 0.313 [0.291, 0.323] | 0.197 [0.192, 0.206] | 10.7 | 26.4 | ok |
| skarve-skv-128d1 (P) | 4.52 | 0.331 [0.308, 0.343] | 0.208 [0.205, 0.217] | 11.4 | 26.4 | ok |
| skarve-skv-128d20 (P) | 4.49 | 0.326 [0.286, 0.336] | 0.203 [0.199, 0.210] | 10.9 | 26.6 | ok |
| skarve-skv-128r20 (P) | 34.00 | 2.406 [2.242, 2.591] | 1.563 [1.501, 1.586] | 108.9 | 35.3 | ok |
| skarve-skv-64r20 (P) | 10.36 | 0.741 [0.679, 0.795] | 0.477 [0.460, 0.500] | 30.8 | 27.4 | ok |
| terrio | 18.38 | 1.360 [1.261, 1.411] | 0.847 [0.834, 0.897] | 62.2 | 91.7 | ok |
| exact-feature | 23.89 | 1.720 [1.610, 1.810] | 1.089 [1.068, 1.130] | 56.2 | 121.2 | ok |
| gdal-feature | 24.28 | 1.733 [1.552, 1.848] | 1.126 [1.068, 1.175] | 54.9 | 119.3 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,260.91 | 212.66 | skarve | no finite | none | -3,356.64 |
| skarve-skv | 3,260.91 | 212.66 | terrio | no finite | none | -3,298.04 |
| skarve-skv-128 | 3,122.77 | 213.26 | skarve | 428 | none | -3,026.32 |
| skarve-skv-128 | 3,122.77 | 213.26 | terrio | 265 | none | -2,967.72 |
| skarve-skv-64 | 3,095.19 | 217.44 | skarve | 295 | none | -2,955.30 |
| skarve-skv-64 | 3,095.19 | 217.44 | terrio | 207 | none | -2,896.70 |
| skarve-skv-256d | 2,847.69 | 181.91 | skarve | no finite | none | -2,862.46 |
| skarve-skv-256d | 2,847.69 | 181.91 | terrio | 812 | none | -2,803.86 |
| skarve-skv-128d | 2,728.46 | 183.23 | skarve | 284 | none | -2,600.53 |
| skarve-skv-128d | 2,728.46 | 183.23 | terrio | 194 | none | -2,541.93 |
| skarve-skv-128d1 | 2,584.20 | 183.23 | skarve | 276 | none | -2,459.35 |
| skarve-skv-128d1 | 2,584.20 | 183.23 | terrio | 187 | none | -2,400.74 |
| skarve-skv-128d20 | 2,911.91 | 183.23 | skarve | 310 | none | -2,785.83 |
| skarve-skv-128d20 | 2,911.91 | 183.23 | terrio | 210 | none | -2,727.22 |
| skarve-skv-128r20 | 3,659.96 | 170.22 | skarve | no finite | none | -3,914.86 |
| skarve-skv-128r20 | 3,659.96 | 170.22 | terrio | no finite | none | -3,856.25 |
| skarve-skv-64r20 | 3,896.42 | 175.07 | skarve | 1106 | none | -3,847.16 |
| skarve-skv-64r20 | 3,896.42 | 175.07 | terrio | 486 | none | -3,788.55 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 33.49 | — | 0.666 [0.615, 0.775] | 118.5 | 44.3 | ok |
| skarve-skv (P) | 50.84 | 1.502 [1.291, 1.626] | — | 161.9 | 34.8 | ok |
| skarve-skv-128 (P) | 30.09 | 0.901 [0.884, 0.957] | 0.594 [0.577, 0.693] | 106.4 | 29.5 | ok |
| skarve-skv-64 (P) | 32.63 | 0.972 [0.959, 0.987] | 0.625 [0.601, 0.774] | 95.1 | 28.3 | ok |
| skarve-skv-256d (P) | 44.32 | 1.334 [1.275, 1.399] | 0.869 [0.817, 0.968] | 129.9 | 35.2 | ok |
| skarve-skv-128d (P) | 20.64 | 0.612 [0.596, 0.626] | 0.402 [0.375, 0.482] | 70.5 | 30.1 | ok |
| skarve-skv-128d1 (P) | 22.43 | 0.670 [0.647, 0.690] | 0.429 [0.416, 0.532] | 74.9 | 29.5 | ok |
| skarve-skv-128d20 (P) | 20.05 | 0.599 [0.577, 0.633] | 0.393 [0.371, 0.474] | 68.5 | 31.0 | ok |
| skarve-skv-128r20 (P) | 66.94 | 1.993 [1.766, 2.176] | 1.339 [1.169, 1.579] | 219.6 | 40.5 | ok |
| skarve-skv-64r20 (P) | 27.55 | 0.818 [0.794, 0.879] | 0.536 [0.528, 0.638] | 84.2 | 29.9 | ok |
| terrio | 59.64 | 1.748 [1.695, 1.832] | 1.159 [1.075, 1.425] | 181.8 | 184.7 | ok |
| exact-feature | 98.37 | 2.932 [2.852, 2.985] | 1.916 [1.835, 2.292] | 258.6 | 208.3 | ok |
| gdal-feature | 91.92 | 2.682 [2.601, 2.803] | 1.808 [1.696, 2.135] | 240.3 | 187.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,260.91 | 212.66 | skarve | no finite | none | -3,471.19 |
| skarve-skv | 3,260.91 | 212.66 | terrio | 371 | none | -3,137.30 |
| skarve-skv-128 | 3,122.77 | 213.26 | skarve | 919 | none | -3,087.85 |
| skarve-skv-128 | 3,122.77 | 213.26 | terrio | 106 | none | -2,753.96 |
| skarve-skv-64 | 3,095.19 | 217.44 | skarve | 3589 | none | -3,081.14 |
| skarve-skv-64 | 3,095.19 | 217.44 | terrio | 115 | none | -2,747.25 |
| skarve-skv-256d | 2,847.69 | 181.91 | skarve | no finite | none | -2,987.20 |
| skarve-skv-256d | 2,847.69 | 181.91 | terrio | 186 | none | -2,653.31 |
| skarve-skv-128d | 2,728.46 | 183.23 | skarve | 213 | none | -2,556.98 |
| skarve-skv-128d | 2,728.46 | 183.23 | terrio | 70 | none | -2,223.09 |
| skarve-skv-128d1 | 2,584.20 | 183.23 | skarve | 234 | none | -2,437.09 |
| skarve-skv-128d1 | 2,584.20 | 183.23 | terrio | 70 | none | -2,103.20 |
| skarve-skv-128d20 | 2,911.91 | 183.23 | skarve | 217 | none | -2,736.25 |
| skarve-skv-128d20 | 2,911.91 | 183.23 | terrio | 74 | none | -2,402.36 |
| skarve-skv-128r20 | 3,659.96 | 170.22 | skarve | no finite | none | -4,097.96 |
| skarve-skv-128r20 | 3,659.96 | 170.22 | terrio | no finite | none | -3,764.07 |
| skarve-skv-64r20 | 3,896.42 | 175.07 | skarve | 657 | none | -3,820.48 |
| skarve-skv-64r20 | 3,896.42 | 175.07 | terrio | 122 | none | -3,486.59 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 4 CPUs

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.73 | — | 0.763 [0.739, 0.775] | 274.9 | 50.6 | ok |
| skarve-skv (P) | 97.95 | 1.311 [1.290, 1.353] | — | 360.2 | 36.9 | ok |
| skarve-skv-128 (P) | 56.36 | 0.750 [0.736, 0.779] | 0.572 [0.553, 0.599] | 201.7 | 34.8 | ok |
| skarve-skv-64 (P) | 41.12 | 0.550 [0.544, 0.562] | 0.422 [0.408, 0.425] | 143.4 | 34.2 | ok |
| skarve-skv-256d (P) | 89.53 | 1.187 [1.163, 1.209] | 0.900 [0.883, 0.920] | 326.1 | 37.3 | ok |
| skarve-skv-128d (P) | 50.27 | 0.676 [0.657, 0.681] | 0.512 [0.498, 0.524] | 180.3 | 35.3 | ok |
| skarve-skv-128d1 (P) | 50.96 | 0.678 [0.666, 0.688] | 0.517 [0.498, 0.528] | 182.9 | 34.4 | ok |
| skarve-skv-128d20 (P) | 50.69 | 0.672 [0.667, 0.687] | 0.517 [0.494, 0.523] | 178.5 | 35.5 | ok |
| skarve-skv-128r20 (P) | 103.77 | 1.395 [1.373, 1.402] | 1.065 [1.022, 1.069] | 391.5 | 43.9 | ok |
| skarve-skv-64r20 (P) | 47.83 | 0.637 [0.623, 0.651] | 0.485 [0.472, 0.496] | 171.5 | 35.1 | ok |
| terrio | 49.21 | 0.661 [0.639, 0.672] | 0.497 [0.492, 0.517] | 165.9 | 123.3 | ok |
| exact-feature | 223.17 | 2.971 [2.920, 3.024] | 2.266 [2.199, 2.320] | 239.1 | 137.6 | ok |
| gdal-feature | 207.08 | 2.774 [2.692, 2.791] | 2.096 [2.039, 2.153] | 238.5 | 130.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 3,260.91 | 212.66 | skarve | no finite | none | -3,555.03 |
| skarve-skv | 3,260.91 | 212.66 | terrio | no finite | none | -3,893.46 |
| skarve-skv-128 | 3,122.77 | 213.26 | skarve | 171 | none | -2,875.97 |
| skarve-skv-128 | 3,122.77 | 213.26 | terrio | no finite | none | -3,214.40 |
| skarve-skv-64 | 3,095.19 | 217.44 | skarve | 93 | none | -2,642.30 |
| skarve-skv-64 | 3,095.19 | 217.44 | terrio | 383 | none | -2,980.73 |
| skarve-skv-256d | 2,847.69 | 181.91 | skarve | no finite | none | -3,020.97 |
| skarve-skv-256d | 2,847.69 | 181.91 | terrio | no finite | none | -3,359.40 |
| skarve-skv-128d | 2,728.46 | 183.23 | skarve | 112 | none | -2,416.52 |
| skarve-skv-128d | 2,728.46 | 183.23 | terrio | no finite | none | -2,754.95 |
| skarve-skv-128d1 | 2,584.20 | 183.23 | skarve | 109 | none | -2,252.05 |
| skarve-skv-128d1 | 2,584.20 | 183.23 | terrio | no finite | none | -2,590.48 |
| skarve-skv-128d20 | 2,911.91 | 183.23 | skarve | 122 | none | -2,578.45 |
| skarve-skv-128d20 | 2,911.91 | 183.23 | terrio | no finite | none | -2,916.88 |
| skarve-skv-128r20 | 3,659.96 | 170.22 | skarve | no finite | none | -4,020.02 |
| skarve-skv-128r20 | 3,659.96 | 170.22 | terrio | no finite | none | -4,358.44 |
| skarve-skv-64r20 | 3,896.42 | 175.07 | skarve | 145 | none | -3,525.84 |
| skarve-skv-64r20 | 3,896.42 | 175.07 | terrio | 2810 | none | -3,864.27 |

### brussels_20_three · Brussels · 3 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 39.29 | — | 0.894 [0.843, 0.960] | 39.3 | 40.8 | ok |
| skarve-skv (P) | 43.80 | 1.119 [1.042, 1.186] | — | 43.7 | 28.9 | ok |
| skarve-skv-128 (P) | 12.98 | 0.328 [0.323, 0.333] | 0.290 [0.278, 0.319] | 12.9 | 24.9 | ok |
| skarve-skv-64 (P) | 5.38 | 0.138 [0.132, 0.142] | 0.122 [0.114, 0.131] | 5.3 | 25.1 | ok |
| skarve-skv-256d (P) | 22.07 | 0.563 [0.551, 0.564] | 0.501 [0.466, 0.540] | 22.0 | 27.8 | ok |
| skarve-skv-128d (P) | 7.95 | 0.202 [0.200, 0.207] | 0.183 [0.166, 0.192] | 7.9 | 25.3 | ok |
| skarve-skv-128d1 (P) | 8.11 | 0.207 [0.203, 0.213] | 0.187 [0.170, 0.196] | 8.1 | 25.8 | ok |
| skarve-skv-128d20 (P) | 7.87 | 0.200 [0.196, 0.207] | 0.179 [0.166, 0.194] | 7.8 | 25.5 | ok |
| skarve-skv-128r20 (P) | 39.16 | 0.998 [0.960, 1.025] | 0.905 [0.832, 0.959] | 39.1 | 30.2 | ok |
| skarve-skv-64r20 (P) | 11.88 | 0.299 [0.296, 0.309] | 0.269 [0.251, 0.294] | 11.8 | 25.2 | ok |
| terrio | 47.76 | 1.216 [1.196, 1.224] | 1.083 [1.010, 1.196] | 47.7 | 90.1 | ok |
| exact-feature | 46.03 | 1.175 [1.156, 1.187] | 1.056 [0.985, 1.126] | 46.0 | 116.7 | ok |
| gdal-feature | 40.14 | 1.017 [0.988, 1.028] | 0.919 [0.849, 0.976] | 40.1 | 114.8 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,225.25 | 212.66 | skarve | no finite | none | -6,285.73 |
| skarve-skv | 6,225.25 | 212.66 | gdal-feature | no finite | none | -6,277.22 |
| skarve-skv-128 | 5,853.80 | 213.26 | skarve | 223 | none | -5,507.96 |
| skarve-skv-128 | 5,853.80 | 213.26 | gdal-feature | 216 | none | -5,499.45 |
| skarve-skv-64 | 5,345.67 | 217.44 | skarve | 158 | none | -4,902.32 |
| skarve-skv-64 | 5,345.67 | 217.44 | gdal-feature | 154 | none | -4,893.81 |
| skarve-skv-256d | 5,079.85 | 181.91 | skarve | 295 | none | -4,852.86 |
| skarve-skv-256d | 5,079.85 | 181.91 | gdal-feature | 281 | none | -4,844.36 |
| skarve-skv-128d | 4,891.18 | 183.23 | skarve | 157 | none | -4,480.98 |
| skarve-skv-128d | 4,891.18 | 183.23 | gdal-feature | 152 | none | -4,472.48 |
| skarve-skv-128d1 | 4,881.48 | 183.23 | skarve | 157 | none | -4,474.33 |
| skarve-skv-128d1 | 4,881.48 | 183.23 | gdal-feature | 153 | none | -4,465.83 |
| skarve-skv-128d20 | 5,259.46 | 183.23 | skarve | 168 | none | -4,848.52 |
| skarve-skv-128d20 | 5,259.46 | 183.23 | gdal-feature | 163 | none | -4,840.02 |
| skarve-skv-128r20 | 5,948.54 | 170.22 | skarve | 47901 | none | -5,946.13 |
| skarve-skv-128r20 | 5,948.54 | 170.22 | gdal-feature | 6071 | none | -5,937.63 |
| skarve-skv-64r20 | 6,186.66 | 175.07 | skarve | 226 | none | -5,828.24 |
| skarve-skv-64r20 | 6,186.66 | 175.07 | gdal-feature | 219 | none | -5,819.74 |

### brussels_20_thirty · Brussels · 30 km radius · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 1 zone · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 104.72 | — | 0.894 [0.878, 0.917] | 104.7 | 40.9 | ok |
| skarve-skv (P) | 118.23 | 1.119 [1.091, 1.139] | — | 118.2 | 28.0 | ok |
| skarve-skv-128 (P) | 87.25 | 0.830 [0.825, 0.836] | 0.744 [0.732, 0.777] | 87.2 | 27.8 | ok |
| skarve-skv-64 (P) | 81.31 | 0.774 [0.767, 0.800] | 0.699 [0.678, 0.720] | 81.2 | 26.2 | ok |
| skarve-skv-256d (P) | 67.40 | 0.643 [0.635, 0.651] | 0.570 [0.563, 0.596] | 67.3 | 27.1 | ok |
| skarve-skv-128d (P) | 53.73 | 0.511 [0.503, 0.517] | 0.455 [0.448, 0.467] | 53.5 | 28.2 | ok |
| skarve-skv-128d1 (P) | 56.46 | 0.537 [0.535, 0.539] | 0.475 [0.470, 0.485] | 56.4 | 27.7 | ok |
| skarve-skv-128d20 (P) | 53.16 | 0.506 [0.500, 0.511] | 0.450 [0.448, 0.460] | 53.1 | 28.2 | ok |
| skarve-skv-128r20 (P) | 162.15 | 1.543 [1.534, 1.567] | 1.386 [1.354, 1.437] | 162.1 | 32.8 | ok |
| skarve-skv-64r20 (P) | 69.06 | 0.657 [0.653, 0.671] | 0.584 [0.576, 0.608] | 69.0 | 26.5 | ok |
| terrio | 158.33 | 1.500 [1.445, 1.520] | 1.332 [1.277, 1.373] | 158.2 | 159.5 | ok |
| exact-feature | 175.30 | 1.671 [1.639, 1.681] | 1.494 [1.467, 1.523] | 175.1 | 208.8 | ok |
| gdal-feature | 199.29 | 1.902 [1.895, 1.930] | 1.686 [1.674, 1.764] | 199.0 | 181.1 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,225.25 | 212.66 | skarve | no finite | none | -6,383.10 |
| skarve-skv | 6,225.25 | 212.66 | terrio | 156 | none | -5,721.32 |
| skarve-skv-128 | 5,853.80 | 213.26 | skarve | 336 | none | -5,629.23 |
| skarve-skv-128 | 5,853.80 | 213.26 | terrio | 83 | none | -4,967.45 |
| skarve-skv-64 | 5,345.67 | 217.44 | skarve | 229 | none | -5,063.67 |
| skarve-skv-64 | 5,345.67 | 217.44 | terrio | 70 | none | -4,401.89 |
| skarve-skv-256d | 5,079.85 | 181.91 | skarve | 137 | none | -4,591.96 |
| skarve-skv-256d | 5,079.85 | 181.91 | terrio | 56 | none | -3,930.18 |
| skarve-skv-128d | 4,891.18 | 183.23 | skarve | 96 | none | -4,221.81 |
| skarve-skv-128d | 4,891.18 | 183.23 | terrio | 47 | none | -3,560.03 |
| skarve-skv-128d1 | 4,881.48 | 183.23 | skarve | 102 | none | -4,245.91 |
| skarve-skv-128d1 | 4,881.48 | 183.23 | terrio | 48 | none | -3,584.13 |
| skarve-skv-128d20 | 5,259.46 | 183.23 | skarve | 103 | none | -4,582.75 |
| skarve-skv-128d20 | 5,259.46 | 183.23 | terrio | 51 | none | -3,920.97 |
| skarve-skv-128r20 | 5,948.54 | 170.22 | skarve | no finite | none | -6,733.91 |
| skarve-skv-128r20 | 5,948.54 | 170.22 | terrio | no finite | none | -6,072.12 |
| skarve-skv-64r20 | 6,186.66 | 175.07 | skarve | 174 | none | -5,721.60 |
| skarve-skv-64r20 | 6,186.66 | 175.07 | terrio | 70 | none | -5,059.82 |

### brussels_20_stores · Brussels · 256 overlapping 3 km zones · 20 bands · 1 CPU

WorldPop · Belgium age and sex · 256 zones · 20 bands · Sum

| Setting | ms | vs Direct | vs SKV | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 119.93 | — | 0.771 [0.747, 0.780] | 119.9 | 50.0 | ok |
| skarve-skv (P) | 155.03 | 1.296 [1.281, 1.338] | — | 155.0 | 36.6 | ok |
| skarve-skv-128 (P) | 86.60 | 0.723 [0.720, 0.733] | 0.558 [0.545, 0.572] | 86.5 | 42.6 | ok |
| skarve-skv-64 (P) | 80.17 | 0.672 [0.666, 0.684] | 0.519 [0.504, 0.537] | 80.1 | 51.1 | ok |
| skarve-skv-256d (P) | 118.00 | 0.985 [0.978, 0.997] | 0.759 [0.722, 0.773] | 117.9 | 37.5 | ok |
| skarve-skv-128d (P) | 69.20 | 0.578 [0.556, 0.587] | 0.436 [0.428, 0.446] | 69.1 | 61.9 | ok |
| skarve-skv-128d1 (P) | 69.71 | 0.578 [0.571, 0.597] | 0.445 [0.426, 0.465] | 69.6 | 55.0 | ok |
| skarve-skv-128d20 (P) | 68.25 | 0.566 [0.555, 0.591] | 0.439 [0.423, 0.458] | 68.2 | 48.3 | ok |
| skarve-skv-128r20 (P) | 123.63 | 1.038 [1.025, 1.061] | 0.800 [0.761, 0.806] | 123.6 | 42.1 | ok |
| skarve-skv-64r20 (P) | 75.04 | 0.627 [0.621, 0.638] | 0.484 [0.473, 0.491] | 75.0 | 45.2 | ok |
| terrio | 124.95 | 1.046 [1.018, 1.060] | 0.796 [0.782, 0.825] | 124.9 | 107.8 | ok |
| exact-feature | 178.07 | 1.487 [1.478, 1.498] | 1.152 [1.119, 1.158] | 178.0 | 118.1 | ok |
| gdal-feature | 130.51 | 1.091 [1.083, 1.101] | 0.849 [0.805, 0.857] | 130.4 | 116.2 | ok |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| skarve-skv | 6,225.25 | 212.66 | skarve | no finite | none | -6,709.48 |
| skarve-skv | 6,225.25 | 212.66 | terrio | no finite | none | -6,636.37 |
| skarve-skv-128 | 5,853.80 | 213.26 | skarve | 176 | none | -5,463.86 |
| skarve-skv-128 | 5,853.80 | 213.26 | terrio | 153 | none | -5,390.75 |
| skarve-skv-64 | 5,345.67 | 217.44 | skarve | 135 | none | -4,840.04 |
| skarve-skv-64 | 5,345.67 | 217.44 | terrio | 120 | none | -4,766.93 |
| skarve-skv-256d | 5,079.85 | 181.91 | skarve | 2641 | none | -5,059.86 |
| skarve-skv-256d | 5,079.85 | 181.91 | terrio | 732 | none | -4,986.75 |
| skarve-skv-128d | 4,891.18 | 183.23 | skarve | 97 | none | -4,262.39 |
| skarve-skv-128d | 4,891.18 | 183.23 | terrio | 88 | none | -4,189.28 |
| skarve-skv-128d1 | 4,881.48 | 183.23 | skarve | 98 | none | -4,232.89 |
| skarve-skv-128d1 | 4,881.48 | 183.23 | terrio | 89 | none | -4,159.77 |
| skarve-skv-128d20 | 5,259.46 | 183.23 | skarve | 102 | none | -4,610.97 |
| skarve-skv-128d20 | 5,259.46 | 183.23 | terrio | 93 | none | -4,537.86 |
| skarve-skv-128r20 | 5,948.54 | 170.22 | skarve | no finite | none | -6,014.69 |
| skarve-skv-128r20 | 5,948.54 | 170.22 | terrio | 4503 | none | -5,941.58 |
| skarve-skv-64r20 | 6,186.66 | 175.07 | skarve | 138 | none | -5,616.74 |
| skarve-skv-64r20 | 6,186.66 | 175.07 | terrio | 124 | none | -5,543.63 |

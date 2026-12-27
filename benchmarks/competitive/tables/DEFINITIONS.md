# Separate definitions and discrete controls

[Report](../COMPETITIVE_RESULTS.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/export/cells.csv) · [Paired records](../data/export/pairs.csv) · [Preprocessing](../data/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

A center, all-touched or hybrid answer can be correct for that policy. It does not enter the planar fractional comparison. The sampling block reports deviation from planar overlap and has separate labels even when a value happens to agree.

## Pixel center · [center](../data/measured/center)

INTEL(R) XEON(R) PLATINUM 8573C · Pixel center · [driver](https://github.com/FlorentCf/skarve/commit/bff30dee506d7c27522927819968b3db090f2306)

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Child MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| rasterio | 4,383.97 | — | 4,205.7 | 261.2 | — | Pixel center |
| rasterstats | 16,089.57 | 3.622 [2.977, 4.611] | 16,851.0 | 236.5 | — | Pixel center |
| gdal-feature | 308.10 | 0.071 [0.067, 0.081] | 298.3 | 113.8 | — | Pixel center |
| gdal-raster | 234.77 | 0.050 [0.031, 0.110] | 443.0 | 154.3 | — | Pixel center |
| sedonadb | 220.87 | 0.051 [0.030, 0.101] | 431.8 | 493.4 | — | Pixel center |
| terrio-center | 138.49 | 0.026 [0.018, 0.037] | 231.6 | 132.2 | — | Pixel center |
| numpy-rasterize | 315.07 | 0.060 [0.047, 0.086] | 442.3 | 377.6 | — | Pixel center |
| numpy-label (P) | 257.78 | 0.050 [0.041, 0.076] | 538.4 | 227.5 | — | Pixel center |
| xrspatial (P) | 469.54 | 0.112 [0.079, 0.191] | 771.9 | 537.0 | — | Pixel center |
| flox (P) | 708.36 | 0.149 [0.135, 0.235] | 998.2 | 531.2 | — | Pixel center |
| dask-flox (P) | 553.01 | 0.117 [0.096, 0.160] | 1,220.9 | 364.2 | — | Pixel center |
| duck-group (P) | 227.24 | 0.055 [0.034, 0.065] | 580.5 | 275.6 | — | Pixel center |
| grass-label (P) | 1,248.82 | 0.241 [0.198, 0.427] | 1,553.0 | 12.5 | 91.82 | Pixel center |
| whitebox-label (P) | 1,473.61 | 0.369 [0.249, 0.401] | 2,255.8 | 170.6 | 145.23 | Pixel center |
| geotrellis | 1,206.95 | 0.314 [0.211, 0.396] | 3,330.0 | 1,450.6 | — | Pixel center |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| numpy-label | 152.44 | 10.07 | numpy-rasterize | 3 | 2 | 387.37 |
| numpy-label | 152.44 | 10.07 | terrio-center | no finite | none | -1,842.48 |
| xrspatial | 152.44 | 10.07 | numpy-rasterize | no finite | none | -3,486.42 |
| xrspatial | 152.44 | 10.07 | terrio-center | no finite | none | -5,716.27 |
| flox | 152.44 | 10.07 | numpy-rasterize | no finite | none | -6,586.87 |
| flox | 152.44 | 10.07 | terrio-center | no finite | none | -8,816.71 |
| dask-flox | 152.44 | 10.07 | numpy-rasterize | no finite | none | -4,164.02 |
| dask-flox | 152.44 | 10.07 | terrio-center | no finite | none | -6,393.87 |
| duck-group | 152.44 | 10.07 | numpy-rasterize | 2 | 2 | 751.54 |
| duck-group | 152.44 | 10.07 | terrio-center | no finite | none | -1,478.30 |
| grass-label | 152.44 | 10.07 | numpy-rasterize | no finite | none | -12,835.12 |
| grass-label | 152.44 | 10.07 | terrio-center | no finite | none | -15,064.97 |
| whitebox-label | 152.44 | 10.07 | numpy-rasterize | no finite | none | -17,323.87 |
| whitebox-label | 152.44 | 10.07 | terrio-center | no finite | none | -19,553.71 |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Child MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| rasterio | 2,020.15 | — | 2,007.7 | 270.8 | — | Pixel center |
| rasterstats | 44,646.61 | 20.409 [18.016, 22.786] | 46,131.3 | 263.1 | — | Pixel center |
| gdal-feature | 317.90 | 0.147 [0.110, 0.162] | 303.1 | 134.8 | — | Pixel center |
| gdal-raster | 371.72 | 0.152 [0.116, 0.196] | 651.2 | 166.0 | — | Pixel center |
| sedonadb | 156.86 | 0.075 [0.054, 0.127] | 254.6 | 477.3 | — | Pixel center |
| terrio-center | 173.02 | 0.083 [0.061, 0.103] | 251.3 | 132.7 | — | Pixel center |
| numpy-rasterize | 391.31 | 0.155 [0.108, 0.218] | 591.6 | 376.2 | — | Pixel center |
| numpy-label (P) | 290.53 | 0.128 [0.097, 0.198] | 590.6 | 220.1 | — | Pixel center |
| xrspatial (P) | 490.20 | 0.234 [0.187, 0.256] | 892.5 | 551.0 | — | Pixel center |
| flox (P) | 526.72 | 0.253 [0.215, 0.367] | 814.1 | 506.0 | — | Pixel center |
| dask-flox (P) | 652.62 | 0.258 [0.216, 0.394] | 1,335.9 | 358.1 | — | Pixel center |
| duck-group (P) | 287.33 | 0.140 [0.115, 0.160] | 673.9 | 285.5 | — | Pixel center |
| grass-label (P) | 1,361.27 | 0.582 [0.420, 0.782] | 1,845.3 | 12.2 | 89.60 | Pixel center |
| whitebox-label (P) | 1,533.77 | 0.718 [0.607, 0.762] | 2,171.3 | 124.6 | 118.95 | Pixel center |
| geotrellis | 1,501.32 | 0.725 [0.408, 1.103] | 3,090.0 | 1,098.8 | — | Pixel center |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| numpy-label | 114.99 | 8.15 | numpy-rasterize | 2 | 1 | 328.36 |
| numpy-label | 114.99 | 8.15 | sedonadb | no finite | none | -1,752.52 |
| xrspatial | 114.99 | 8.15 | numpy-rasterize | no finite | none | -1,954.04 |
| xrspatial | 114.99 | 8.15 | sedonadb | no finite | none | -4,034.92 |
| flox | 114.99 | 8.15 | numpy-rasterize | no finite | none | -3,273.59 |
| flox | 114.99 | 8.15 | sedonadb | no finite | none | -5,354.47 |
| dask-flox | 114.99 | 8.15 | numpy-rasterize | no finite | none | -3,546.70 |
| dask-flox | 114.99 | 8.15 | sedonadb | no finite | none | -5,627.58 |
| duck-group | 114.99 | 8.15 | numpy-rasterize | 2 | 2 | 728.81 |
| duck-group | 114.99 | 8.15 | sedonadb | no finite | none | -1,352.07 |
| grass-label | 114.99 | 8.15 | numpy-rasterize | no finite | none | -13,204.62 |
| grass-label | 114.99 | 8.15 | sedonadb | no finite | none | -15,285.50 |
| whitebox-label | 114.99 | 8.15 | numpy-rasterize | no finite | none | -15,388.05 |
| whitebox-label | 114.99 | 8.15 | sedonadb | no finite | none | -17,468.93 |

## All touched · [touch](../data/measured/touch)

INTEL(R) XEON(R) PLATINUM 8573C · All touched · [driver](https://github.com/FlorentCf/skarve/commit/bff30dee506d7c27522927819968b3db090f2306)

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 4,520.47 | — | 4,389.7 | 261.0 | All touched |
| rasterstats | 24,259.02 | 4.687 [2.294, 6.634] | 24,423.2 | 239.2 | All touched |
| sedonadb | 402.17 | 0.088 [0.053, 0.171] | 592.5 | 499.2 | All touched |
| gdal-feature | 619.15 | 0.099 [0.059, 0.164] | 421.4 | 112.6 | All touched |
| gdal-raster | 412.24 | 0.072 [0.062, 0.138] | 729.1 | 154.1 | All touched |
| geotrellis | 2,485.00 | 0.447 [0.327, 0.686] | 5,270.0 | 1,733.9 | All touched |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 2,911.20 | — | 2,895.3 | 268.6 | All touched |
| rasterstats | 55,016.15 | 18.803 [16.464, 23.733] | 57,092.7 | 262.8 | All touched |
| sedonadb | 229.17 | 0.100 [0.044, 0.214] | 354.9 | 484.2 | All touched |
| gdal-feature | 251.23 | 0.098 [0.059, 0.150] | 252.8 | 130.6 | All touched |
| gdal-raster | 437.91 | 0.169 [0.115, 0.214] | 811.3 | 165.0 | All touched |
| geotrellis | 1,530.38 | 0.588 [0.370, 0.892] | 3,190.0 | 1,329.6 | All touched |

## QGIS hybrid · [hybrid](../data/measured/hybrid)

INTEL(R) XEON(R) PLATINUM 8573C · QGIS hybrid · [driver](https://github.com/FlorentCf/skarve/commit/bff30dee506d7c27522927819968b3db090f2306)

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- |
| qgis | 350.15 | 345.5 | 219.3 | QGIS center / fractional fallback |
| qgis4 | 486.34 | 474.4 | 381.8 | QGIS center / fractional fallback |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- |
| qgis | 322.29 | 319.2 | 220.7 | QGIS center / fractional fallback |
| qgis4 | 374.52 | 374.1 | 382.7 | QGIS center / fractional fallback |

## Local Spark and Raptor · center · [spark-center](../data/measured/spark-center)

INTEL(R) XEON(R) PLATINUM 8573C · Pixel center · [driver](https://github.com/FlorentCf/skarve/commit/83ed2ec22394a3155a6ff6f04d1dbf83d7c26b07)

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 2,140.80 | — | 2,111.3 | 277.9 | Pixel center |
| sedonadb | 90.37 | 0.043 [0.030, 0.051] | 146.8 | 476.2 | Pixel center |
| sedona-spark | 5,610.10 | 2.476 [1.962, 3.337] | 19,810.0 | 1,347.6 | Pixel center |
| raptor | — | — | — | — | failed · Round 0 · java.lang.ArrayIndexOutOfBoundsException: Index 814112 out of bounds for length 814112 |
| raptor-flat (P) | 272.70 | 0.127 [0.096, 0.203] | 330.0 | 266.1 | Pixel center |
| sedonadb-flat (P) | 88.98 | 0.040 [0.034, 0.054] | 138.3 | 461.8 | Pixel center |
| rasterio-flat (P) | 2,153.51 | 0.968 [0.916, 1.131] | 2,121.1 | 242.1 | Pixel center |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| raptor-flat | 213.99 | 8.46 | sedonadb | no finite | none | -3,566.92 |
| sedonadb-flat | 213.99 | 8.46 | sedonadb | 155 | none | -313.94 |
| rasterio-flat | 213.99 | 8.46 | rasterio | no finite | 13 | 37.52 |
| rasterio-flat | 213.99 | 8.46 | sedonadb | no finite | none | -27,042.59 |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 3,972.07 | — | 3,953.8 | 258.8 | Pixel center |
| sedonadb | 139.41 | 0.035 [0.029, 0.046] | 235.0 | 497.9 | Pixel center |
| sedona-spark | 3,495.31 | 0.870 [0.736, 1.048] | 11,990.0 | 1,516.8 | Pixel center |
| raptor | — | — | — | — | failed · Round 0 · java.text.ParseException: Unparseable date: "2024-09-22 21:39:00" |
| raptor-flat (P) | 412.81 | 0.099 [0.069, 0.113] | 460.0 | 389.6 | Pixel center |
| sedonadb-flat (P) | 134.64 | 0.036 [0.030, 0.042] | 239.2 | 496.9 | Pixel center |
| rasterio-flat (P) | 4,146.88 | 1.051 [0.929, 1.123] | 4,104.3 | 250.5 | Pixel center |

| Preparation | Build ms | MiB | Compared with | First cheaper call | Observed by end | Saving ms at end |
| --- | --- | --- | --- | --- | --- | --- |
| raptor-flat | 119.02 | 2.10 | sedonadb | no finite | none | -3,223.20 |
| sedonadb-flat | 119.02 | 2.10 | sedonadb | 25 | 10 | 16.09 |
| rasterio-flat | 119.02 | 2.10 | rasterio | no finite | 5 | -1,739.47 |
| rasterio-flat | 119.02 | 2.10 | sedonadb | no finite | none | -51,985.92 |

## Local Spark · all touched · [spark-touch](../data/measured/spark-touch)

INTEL(R) XEON(R) PLATINUM 8573C · All touched · [driver](https://github.com/FlorentCf/skarve/commit/83ed2ec22394a3155a6ff6f04d1dbf83d7c26b07)

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 2,064.92 | — | 2,052.2 | 266.6 | All touched |
| sedonadb | 87.01 | 0.045 [0.032, 0.046] | 153.4 | 489.4 | All touched |
| sedona-spark | 6,471.48 | 3.041 [2.574, 3.525] | 22,700.0 | 1,431.3 | All touched |

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 4,115.59 | — | 4,072.9 | 255.2 | All touched |
| sedonadb | 153.03 | 0.037 [0.029, 0.040] | 254.4 | 497.6 | All touched |
| sedona-spark | 3,269.64 | 0.788 [0.770, 1.459] | 11,720.0 | 1,374.7 | All touched |

## Julia and SedonaDB · [gha-52003425224-center](https://github.com/FlorentCf/skarve/actions/runs/52003425224/job/160788773331)

Host Intel(R) Xeon(R) 6975P-C • CPU IDs [0, 1, 2, 3] · Pixel center · [driver](https://github.com/FlorentCf/skarve/commit/2709b6dcdbc6e127d698ebacfb8293f91fbb2a1f)

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 1,880.20 | — | 1,831.1 | 319.7 | Pixel center |
| sedonadb | 60.59 | 0.032 [0.031, 0.033] | 120.6 | 576.0 | Pixel center |
| julia | 61.69 | 0.033 [0.027, 0.061] | 141.1 | 995.6 | Pixel center |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 950.71 | — | 937.2 | 337.1 | Pixel center |
| sedonadb | 34.94 | 0.037 [0.036, 0.038] | 63.6 | 576.3 | Pixel center |
| julia | 53.80 | 0.057 [0.051, 0.119] | 127.1 | 989.9 | Pixel center |

## Julia and SedonaDB · [gha-52003425224-touch](https://github.com/FlorentCf/skarve/actions/runs/52003425224/job/160788773331)

Host Intel(R) Xeon(R) 6975P-C • CPU IDs [0, 1, 2, 3] · All touched · [driver](https://github.com/FlorentCf/skarve/commit/2709b6dcdbc6e127d698ebacfb8293f91fbb2a1f)

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 1,924.06 | — | 1,863.5 | 322.3 | All touched |
| sedonadb | 61.63 | 0.032 [0.032, 0.033] | 124.7 | 575.2 | All touched |
| julia | 63.58 | 0.033 [0.030, 0.061] | 145.6 | 997.4 | All touched |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 973.02 | — | 959.5 | 334.8 | All touched |
| sedonadb | 36.54 | 0.038 [0.036, 0.038] | 71.8 | 568.9 | All touched |
| julia | 56.23 | 0.057 [0.050, 0.119] | 130.5 | 998.5 | All touched |

## DuckDB Raster first attempt · [gha-51999710132-touch](https://github.com/FlorentCf/skarve/actions/runs/51999710132/job/160776817027)

Host AMD EPYC 9V45 96-Core Processor • CPU IDs [0, 1, 2, 3] · All touched · [driver](https://github.com/FlorentCf/skarve/commit/e78e08ec82720b95b79fa1428506fac57cc2cceb)

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 1,415.80 | — | 1,424.0 | 322.7 | All touched |
| rasterstats | 6,542.05 | 4.618 [4.561, 4.670] | 6,845.6 | 299.6 | All touched |
| sedonadb | 51.04 | 0.036 [0.035, 0.037] | 92.6 | 585.4 | All touched |
| duck-raster | — | — | — | — | failed · Round 0 · IOException IO Error: Extension "&lt;path&gt;" not found. Extension "spatial" is an existing extension.  Install it first using "INSTALL spatial". |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 760.64 | — | 762.3 | 324.2 | All touched |
| rasterstats | 15,049.89 | 19.809 [19.525, 20.339] | 15,613.3 | 314.9 | All touched |
| sedonadb | 32.33 | 0.042 [0.041, 0.045] | 57.8 | 562.0 | All touched |
| duck-raster | — | — | — | — | failed · Round 0 · IOException IO Error: Extension "&lt;path&gt;" not found. Extension "spatial" is an existing extension.  Install it first using "INSTALL spatial". |

## DuckDB Raster and SedonaDB · [gha-52001941664-touch](https://github.com/FlorentCf/skarve/actions/runs/52001941664/job/160784024798)

Host AMD EPYC 7763 64-Core Processor • CPU IDs [0, 1, 2, 3] · All touched · [driver](https://github.com/FlorentCf/skarve/commit/37c7468a8b7e6acafb54ef8c0fd08fa6df1ac003)

### boxes · 4,096 disjoint rectangles, night lights · 4 CPUs

Night lights · Rwanda · 4,096 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 2,838.38 | — | 2,854.6 | 317.8 | All touched |
| rasterstats | 10,389.63 | 3.655 [3.650, 3.673] | 10,908.9 | 297.8 | All touched |
| sedonadb | 82.89 | 0.029 [0.029, 0.031] | 179.8 | 576.0 | All touched |
| duck-raster | 892.64 | 0.315 [0.314, 0.317] | 901.1 | 215.6 | All touched |

### hex · 2,048 H3 cells at resolution 7 · 4 CPUs

WorldPop · Djibouti · 2,048 zones · 1 band · Sum

| Setting | ms | vs rasterio | CPU ms | Peak MiB | Gate |
| --- | --- | --- | --- | --- | --- |
| rasterio | 1,469.07 | — | 1,473.0 | 316.4 | All touched |
| rasterstats | 21,716.18 | 14.790 [14.690, 14.833] | 22,519.5 | 312.7 | All touched |
| sedonadb | 46.91 | 0.032 [0.031, 0.032] | 101.2 | 560.9 | All touched |
| duck-raster | 895.47 | 0.609 [0.607, 0.612] | 898.0 | 228.3 | All touched |

## Estimated coverage · [sampling](../data/rc/public/methods/measured/sampling)

INTEL(R) XEON(R) PLATINUM 8573C · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52089788624](https://github.com/FlorentCf/skarve/actions/runs/52089788624) · [Measured build and worker](../data/rc/public/methods/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 27.57 | — | 27.9 | 56.6 | 14.88 | ok |
| exact-feature | 16.84 | 0.610 [0.604, 0.615] | 16.8 | 97.6 | 84.23 | ok |
| gdal-feature | 16.93 | 0.616 [0.607, 0.621] | 16.9 | 97.3 | 80.21 | ok |
| terrio | 14.80 | 0.537 [0.526, 0.546] | 16.1 | 80.1 | 29.23 | ok |
| sample-center-4 | 18.04 | — | 18.1 | 211.7 | 179.75 | different definition · Approximate · subpixel centers 4×4 · up to 1 values outside the reference gate · max scaled error 0.000197 |
| sample-center-10 | 19.22 | — | 19.2 | 212.3 | 179.64 | different definition · Approximate · subpixel centers 10×10 · up to 1 values outside the reference gate · max scaled error 1.26e-05 |
| sample-regionmask | 44.05 | — | 44.1 | 254.4 | 191.64 | different definition · Approximate · regionmask 10×10 · up to 1 values outside the reference gate · max scaled error 1.26e-05 |
| sample-rio | 19.28 | — | 19.3 | 240.3 | 211.69 | different definition · Approximate · rio-tiler touched 10×10 · up to 1 values outside the reference gate · max scaled error 0.00245 |
| terra-latest-weights-grid | 45.50 | — | 46.0 | 254.8 | — | different definition · Approximate · terra weights · up to 1 values outside the reference gate · max scaled error 3.67e-05 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 89.44 | — | 89.8 | 67.7 | 14.88 | ok |
| exact-feature | 34.00 | 0.380 [0.374, 0.392] | 68.6 | 125.1 | 84.29 | ok |
| gdal-feature | 32.76 | 0.366 [0.360, 0.374] | 67.5 | 132.3 | 80.29 | ok |
| terrio | 37.39 | 0.418 [0.391, 0.424] | 51.5 | 113.6 | 29.34 | ok |
| sample-center-4 | 71.29 | — | 104.7 | 256.4 | 179.76 | different definition · Approximate · subpixel centers 4×4 · max scaled error 2.42e-07 |
| sample-center-10 | 189.57 | — | 223.3 | 325.5 | 179.81 | different definition · Approximate · subpixel centers 10×10 · max scaled error 1.72e-07 |
| sample-regionmask | 1,860.91 | — | 1,894.5 | 2,877.2 | 191.32 | different definition · Approximate · regionmask 10×10 · max scaled error 1.72e-07 |
| sample-rio | 183.90 | — | 218.8 | 351.9 | 211.86 | different definition · Approximate · rio-tiler touched 10×10 · up to 1 values outside the reference gate · max scaled error 3.12e-05 |
| terra-latest-weights-grid | 1,585.28 | — | 1,585.0 | 1,244.1 | — | different definition · Approximate · terra weights · max scaled error 1.5e-07 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 95.09 | — | 95.3 | 69.2 | 14.88 | ok |
| exact-feature | 69.57 | 0.731 [0.723, 0.737] | 69.6 | 116.9 | 84.18 | ok |
| gdal-feature | 68.17 | 0.718 [0.677, 0.723] | 68.2 | 117.4 | 80.19 | ok |
| terrio | 54.07 | 0.552 [0.536, 0.612] | 85.9 | 118.2 | 29.21 | ok |
| sample-center-4 | 97.28 | — | 97.3 | 233.3 | 179.43 | different definition · Approximate · subpixel centers 4×4 · up to 12 values outside the reference gate · max scaled error 0.0011 |
| sample-center-10 | 163.18 | — | 163.0 | 242.1 | 179.79 | different definition · Approximate · subpixel centers 10×10 · up to 11 values outside the reference gate · max scaled error 0.000515 |
| sample-regionmask | 1,296.24 | — | 1,296.2 | 493.4 | 191.54 | different definition · Approximate · regionmask 10×10 · up to 11 values outside the reference gate · max scaled error 0.000517 |
| sample-rio | 167.27 | — | 167.4 | 269.9 | 211.29 | different definition · Approximate · rio-tiler touched 10×10 · up to 12 values outside the reference gate · max scaled error 0.0363 |
| terra-latest-weights-grid | 714.46 | — | 714.0 | 342.6 | — | different definition · Approximate · terra weights · up to 11 values outside the reference gate · max scaled error 0.000515 |

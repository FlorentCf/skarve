# Should I retile the source or build SKV?

[Report](../COMPETITIVE_RESULTS.md) · [Settings](../DECISIONS.md) · [All prices and exclusions](../data/export/formats.csv) · [Every reader](ALTERNATIVES.md) · [Public readers](REPLICAS.md)

A COG here is a lossless tiled GeoTIFF with 256² blocks and Deflate, no overviews and no predictor. The clock reopens both files in a warm process. All queries are single-band planar fractional sums. These additional comparisons have 13 pairs and pointwise intervals. Use them for planning. No layout selection changes the registered verdicts.

**Conversion** starts from the original TIFF on both routes. A reader using the converted COG pays for retile once. SKV pays for its own build from the original. **Already tiled** starts from a COG for every implementation, so its original conversion and bytes are sunk. SKV is then built afresh from that COG. Both builds exclude later verification. Price one call per complete batch. A changed raster can reset the calculation.

The first table per study gives median ms. Rival is the eligible external direct reader with the lowest median on the starting file. COG rival selects only COG readers. COG/SKV is the median **paired** ratio between Skarve on the COG and SKV. Above one favors SKV. Intervals are pointwise 95%. Medians in the next two tables use the same host.

The cost windows give the integer calls with lower build plus query time using marginal medians. “All” includes the other Skarve options and every eligible priced competitor in that group. A plus means from that count onward. None means no such count in this model. A dash means missing evidence. The last table checks sensitivity. Hold both build prices fixed and use the lower endpoint, center or upper endpoint of the paired per-call savings estimate. These can move a crossing by thousands of queries or remove it entirely. The intervals omit uncertainty in build price, caching, updates and the future request mix.

## Conversion · cog-63efb72

[Source](../data/rc/public/cog/measured/cog-63efb72) · Retiled TIFF and Eider · Intel(R) Xeon(R) 6973P-C

| Case | CPUs | Skarve start | Rival | ms | COG rival | ms | Skarve COG | SKV | COG/SKV | 95% |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 22.62 | terrio | 12.02 | terrio-cog | 2.48 | 2.28 | 2.39 | 0.954 | [0.908, 1.004] |
| thirty | 4 | 73.10 | gdal-feature | 27.78 | terrio-cog | 9.21 | 5.84 | 5.19 | 1.111 | [1.092, 1.150] |
| drive | 4 | 74.45 | exact-raster | 35.89 | exact-feature-cog | 22.81 | 12.27 | 11.69 | 1.049 | [1.000, 1.097] |
| retail | 4 | 63.06 | terrio | 46.20 | terrio-cog | 31.21 | 28.43 | 26.21 | 1.092 | [1.033, 1.105] |
| admin | 4 | 24.63 | gdal-feature | 28.70 | gdal-feature-cog | 28.73 | 26.16 | 26.08 | 0.974 | [0.834, 1.109] |
| hex | 4 | 121.27 | terrio | 50.16 | terrio-cog | 40.62 | 21.71 | 21.60 | 1.006 | [0.963, 1.032] |
| boxes | 4 | 31.38 | terrio | 55.25 | terrio-cog | 52.75 | 20.56 | 20.70 | 0.999 | [0.933, 1.028] |

| Case | CPUs | COG ms | Extra MiB | SKV ms | Extra MiB | SKV vs COG | COG vs all | SKV vs all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 108.19 | 8.46 | 230.87 | 8.50 | none | 12+ | none |
| thirty | 4 | 108.19 | 8.46 | 230.87 | 8.50 | 188+ | 5–187 | 188+ |
| drive | 4 | 108.19 | 8.46 | 230.87 | 8.50 | 213+ | 5–212 | 213+ |
| retail | 4 | 108.19 | 8.46 | 230.87 | 8.50 | 56+ | 7–55 | 56+ |
| admin | 4 | 12.26 | 0.09 | 6.45 | 0.12 | 1+ | none | none |
| hex | 4 | 108.19 | 8.46 | 230.87 | 8.50 | 1,058+ | 4–1,057 | 1,058+ |
| boxes | 4 | 60.63 | 2.10 | 74.82 | 2.21 | none | 6+ | none |

| Case | CPUs | COG − SKV ms | 95% | SKV at low | At median | At high |
| --- | --- | --- | --- | --- | --- | --- |
| three | 4 | -0.114 | [-0.229, 0.010] | none | none | 12,267+ |
| thirty | 4 | 0.586 | [0.454, 0.760] | 271+ | 210+ | 162+ |
| drive | 4 | 0.578 | [-0.004, 1.025] | none | 213+ | 120+ |
| retail | 4 | 2.425 | [0.885, 2.710] | 139+ | 51+ | 46+ |
| admin | 4 | -0.715 | [-4.762, 2.659] | 1–1 | 1–8 | 1+ |
| hex | 4 | 0.118 | [-0.805, 0.667] | none | 1,039+ | 184+ |
| boxes | 4 | -0.017 | [-1.476, 0.552] | none | none | 26+ |

## Conversion · tiles

[Source](../data/rc/public/tiles/measured/tiles) · Converting the original TIFF · AMD EPYC 9V45 96-Core Processor

| Case | CPUs | Skarve start | Rival | ms | COG rival | ms | Skarve COG | SKV | COG/SKV | 95% |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 19.82 | terrio | 8.81 | terrio-cog | 2.52 | 2.22 | 2.47 | 0.913 | [0.857, 0.973] |
| three | 1 | 19.78 | terrio | 8.04 | terrio-cog | 2.00 | 2.20 | 2.28 | 0.958 | [0.901, 0.996] |
| thirty | 4 | 67.35 | gdal-feature | 21.27 | terrio-cog | 8.93 | 6.04 | 5.26 | 1.155 | [1.126, 1.192] |
| thirty | 1 | 66.87 | terrio | 28.12 | terrio-cog | 9.60 | 5.88 | 5.24 | 1.136 | [1.085, 1.165] |
| drive | 4 | 71.64 | exact-raster | 30.30 | gdal-feature-cog | 20.60 | 12.71 | 11.90 | 1.063 | [1.043, 1.109] |
| drive | 1 | 69.61 | gdal-feature | 45.29 | exact-feature-cog | 21.35 | 12.54 | 12.18 | 1.040 | [1.006, 1.059] |
| retail | 4 | 56.48 | terrio | 33.34 | terrio-cog | 26.67 | 28.16 | 24.99 | 1.136 | [1.085, 1.153] |
| retail | 1 | 91.08 | terrio | 59.77 | terrio-cog | 65.14 | 38.40 | 34.66 | 1.101 | [1.096, 1.115] |
| hex | 4 | 103.07 | terrio | 36.71 | terrio-cog | 35.94 | 21.10 | 18.60 | 1.138 | [1.045, 1.179] |
| hex | 1 | 94.84 | terrio | 73.61 | terrio-cog | 77.78 | 46.22 | 46.27 | 1.003 | [0.994, 1.013] |
| admin | 4 | 25.21 | gdal-feature | 27.58 | gdal-feature-cog | 27.50 | 21.62 | 22.45 | 0.960 | [0.938, 1.000] |
| admin | 1 | 41.78 | gdal-raster | 27.88 | gdal-raster-cog | 28.03 | 41.05 | 43.92 | 0.936 | [0.928, 0.945] |
| boxes | 4 | 26.71 | terrio | 45.99 | terrio-cog | 47.66 | 18.02 | 17.88 | 1.011 | [0.973, 1.021] |
| boxes | 1 | 53.52 | gdal-feature | 44.79 | gdal-feature-cog | 34.04 | 41.84 | 37.54 | 1.110 | [1.083, 1.121] |

| Case | CPUs | COG ms | Extra MiB | SKV ms | Extra MiB | SKV vs COG | COG vs all | SKV vs all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 99.94 | 8.46 | 214.03 | 8.50 | none | 16+ | none |
| three | 1 | 214.41 | 8.46 | 358.14 | 8.50 | none | none | none |
| thirty | 4 | 99.94 | 8.46 | 214.03 | 8.50 | 147+ | 7–146 | 147+ |
| thirty | 1 | 214.41 | 8.46 | 358.14 | 8.50 | 222+ | 10–221 | 222+ |
| drive | 4 | 99.94 | 8.46 | 214.03 | 8.50 | 142+ | 6–141 | 142+ |
| drive | 1 | 214.41 | 8.46 | 358.14 | 8.50 | 399+ | 7–398 | 399+ |
| retail | 4 | 99.94 | 8.46 | 214.03 | 8.50 | 37+ | none | 69+ |
| retail | 1 | 214.41 | 8.46 | 358.14 | 8.50 | 39+ | 11–38 | 39+ |
| hex | 4 | 99.94 | 8.46 | 214.03 | 8.50 | 46+ | 7–45 | 46+ |
| hex | 1 | 214.41 | 8.46 | 358.14 | 8.50 | none | 8+ | none |
| admin | 4 | 12.46 | 0.09 | 6.46 | 0.12 | 1–7 | 8+ | 3–7 |
| admin | 1 | 12.07 | 0.09 | 6.32 | 0.12 | 1–2 | none | none |
| boxes | 4 | 59.65 | 2.10 | 59.19 | 2.21 | 1+ | none | 7+ |
| boxes | 1 | 116.73 | 2.10 | 110.02 | 2.21 | 1+ | none | none |

| Case | CPUs | COG − SKV ms | 95% | SKV at low | At median | At high |
| --- | --- | --- | --- | --- | --- | --- |
| three | 4 | -0.216 | [-0.363, -0.064] | none | none | none |
| three | 1 | -0.096 | [-0.220, -0.010] | none | none | none |
| thirty | 4 | 0.816 | [0.678, 0.966] | 169+ | 140+ | 119+ |
| thirty | 1 | 0.707 | [0.435, 0.869] | 331+ | 204+ | 166+ |
| drive | 4 | 0.746 | [0.525, 1.274] | 218+ | 153+ | 90+ |
| drive | 1 | 0.484 | [0.073, 0.715] | 1,979+ | 297+ | 202+ |
| retail | 4 | 3.305 | [2.126, 3.770] | 54+ | 35+ | 31+ |
| retail | 1 | 3.537 | [3.307, 4.000] | 44+ | 41+ | 36+ |
| hex | 4 | 2.562 | [0.893, 3.250] | 128+ | 45+ | 36+ |
| hex | 1 | 0.121 | [-0.259, 0.587] | none | 1,193+ | 245+ |
| admin | 4 | -0.897 | [-1.407, -0.006] | 1–4 | 1–6 | 1–1,041 |
| admin | 1 | -2.819 | [-3.166, -2.413] | 1–1 | 1–2 | 1–2 |
| boxes | 4 | 0.204 | [-0.491, 0.382] | none | 1+ | 1+ |
| boxes | 1 | 4.199 | [3.117, 4.528] | 1+ | 1+ | 1+ |

## Conversion · gha-52079575036-161032878672

[Source](https://github.com/FlorentCf/skarve/actions/runs/52079575036/job/161032878672) · Lossless COG conversion on other hosts · Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3]

| Case | CPUs | Skarve start | Rival | ms | COG rival | ms | Skarve COG | SKV | COG/SKV | 95% |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 20.86 | terrio | 10.29 | terrio-cog | 2.16 | 2.02 | 2.25 | 0.940 | [0.847, 0.974] |
| three | 1 | 20.73 | terrio | 9.87 | terrio-cog | 1.70 | 1.90 | 2.04 | 0.926 | [0.886, 0.992] |
| thirty | 4 | 67.91 | gdal-feature | 26.69 | terrio-cog | 7.94 | 5.52 | 4.77 | 1.135 | [1.114, 1.176] |
| thirty | 1 | 65.86 | terrio | 33.79 | terrio-cog | 8.68 | 5.01 | 4.63 | 1.090 | [1.060, 1.151] |
| drive | 4 | 72.24 | exact-raster | 34.26 | gdal-feature-cog | 22.02 | 11.69 | 11.14 | 1.043 | [1.041, 1.083] |
| drive | 1 | 71.10 | gdal-feature | 50.27 | gdal-feature-cog | 21.97 | 11.68 | 11.24 | 1.045 | [1.033, 1.062] |
| retail | 4 | 58.86 | terrio | 41.41 | terrio-cog | 29.07 | 27.03 | 25.02 | 1.076 | [1.052, 1.119] |
| retail | 1 | 91.62 | terrio | 71.94 | terrio-cog | 64.09 | 35.72 | 33.17 | 1.077 | [1.058, 1.091] |
| hex | 4 | 110.82 | terrio | 45.48 | terrio-cog | 38.24 | 20.02 | 19.57 | 1.024 | [0.975, 1.080] |
| hex | 1 | 98.18 | terrio | 87.88 | terrio-cog | 80.63 | 43.92 | 44.54 | 0.982 | [0.974, 0.991] |
| admin | 4 | 26.65 | gdal-feature | 27.46 | gdal-feature-cog | 27.72 | 22.97 | 23.99 | 0.947 | [0.844, 0.980] |
| admin | 1 | 41.10 | gdal-feature | 27.75 | gdal-feature-cog | 27.53 | 40.51 | 42.83 | 0.944 | [0.936, 0.947] |
| boxes | 4 | 28.40 | terrio | 49.56 | terrio-cog | 48.25 | 19.30 | 19.07 | 1.015 | [0.999, 1.027] |
| boxes | 1 | 52.83 | gdal-feature | 43.94 | gdal-feature-cog | 33.31 | 39.86 | 36.26 | 1.096 | [1.083, 1.133] |

| Case | CPUs | COG ms | Extra MiB | SKV ms | Extra MiB | SKV vs COG | COG vs all | SKV vs all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 103.86 | 8.46 | 192.25 | 8.50 | none | 13+ | none |
| three | 1 | 199.64 | 8.46 | 322.00 | 8.50 | none | none | none |
| thirty | 4 | 103.86 | 8.46 | 192.25 | 8.50 | 120+ | 5–119 | 120+ |
| thirty | 1 | 199.64 | 8.46 | 322.00 | 8.50 | 324+ | 7–323 | 324+ |
| drive | 4 | 103.86 | 8.46 | 192.25 | 8.50 | 161+ | 5–160 | 161+ |
| drive | 1 | 199.64 | 8.46 | 322.00 | 8.50 | 279+ | 6–278 | 279+ |
| retail | 4 | 103.86 | 8.46 | 192.25 | 8.50 | 44+ | 8–43 | 44+ |
| retail | 1 | 199.64 | 8.46 | 322.00 | 8.50 | 48+ | 6–47 | 48+ |
| hex | 4 | 103.86 | 8.46 | 192.25 | 8.50 | 196+ | 5–195 | 196+ |
| hex | 1 | 199.64 | 8.46 | 322.00 | 8.50 | none | 5+ | none |
| admin | 4 | 11.48 | 0.09 | 5.49 | 0.12 | 1–5 | 6+ | 3–5 |
| admin | 1 | 10.91 | 0.09 | 5.62 | 0.12 | 1–2 | none | none |
| boxes | 4 | 56.41 | 2.10 | 63.43 | 2.21 | 31+ | 7–30 | 31+ |
| boxes | 1 | 107.18 | 2.10 | 110.94 | 2.21 | 2+ | none | none |

| Case | CPUs | COG − SKV ms | 95% | SKV at low | At median | At high |
| --- | --- | --- | --- | --- | --- | --- |
| three | 4 | -0.128 | [-0.355, -0.056] | none | none | none |
| three | 1 | -0.152 | [-0.214, -0.015] | none | none | none |
| thirty | 4 | 0.632 | [0.578, 0.840] | 153+ | 140+ | 106+ |
| thirty | 1 | 0.416 | [0.278, 0.650] | 440+ | 295+ | 189+ |
| drive | 4 | 0.477 | [0.449, 0.919] | 197+ | 186+ | 97+ |
| drive | 1 | 0.507 | [0.366, 0.701] | 335+ | 242+ | 175+ |
| retail | 4 | 1.904 | [1.299, 2.888] | 69+ | 47+ | 31+ |
| retail | 1 | 2.550 | [1.941, 2.995] | 64+ | 48+ | 41+ |
| hex | 4 | 0.469 | [-0.516, 1.690] | none | 189+ | 53+ |
| hex | 1 | -0.781 | [-1.156, -0.421] | none | none | none |
| admin | 4 | -1.273 | [-4.252, -0.459] | 1–1 | 1–4 | 1–13 |
| admin | 1 | -2.431 | [-2.784, -2.253] | 1–1 | 1–2 | 1–2 |
| boxes | 4 | 0.284 | [-0.022, 0.511] | none | 25+ | 14+ |
| boxes | 1 | 3.477 | [2.981, 4.810] | 2+ | 2+ | 1+ |

## Conversion · gha-52079575036-161032878860

[Source](https://github.com/FlorentCf/skarve/actions/runs/52079575036/job/161032878860) · Lossless COG conversion on other hosts · Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3]

| Case | CPUs | Skarve start | Rival | ms | COG rival | ms | Skarve COG | SKV | COG/SKV | 95% |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 20.62 | terrio | 10.06 | terrio-cog | 2.04 | 1.89 | 1.97 | 0.967 | [0.928, 1.044] |
| three | 1 | 20.35 | terrio | 9.60 | terrio-cog | 1.64 | 1.76 | 1.85 | 0.933 | [0.889, 0.971] |
| thirty | 4 | 66.51 | gdal-feature | 25.62 | terrio-cog | 7.90 | 5.15 | 4.78 | 1.081 | [1.051, 1.107] |
| thirty | 1 | 64.42 | terrio | 33.18 | terrio-cog | 8.50 | 4.88 | 4.48 | 1.089 | [1.072, 1.127] |
| drive | 4 | 71.35 | exact-raster | 33.11 | gdal-feature-cog | 21.47 | 11.49 | 10.98 | 1.051 | [1.028, 1.081] |
| drive | 1 | 69.65 | gdal-feature | 47.57 | gdal-feature-cog | 21.70 | 11.42 | 11.11 | 1.015 | [0.999, 1.040] |
| retail | 4 | 58.41 | terrio | 39.76 | terrio-cog | 28.51 | 26.58 | 24.73 | 1.074 | [1.048, 1.101] |
| retail | 1 | 89.59 | terrio | 69.71 | terrio-cog | 63.07 | 34.34 | 32.52 | 1.052 | [1.044, 1.073] |
| hex | 4 | 109.65 | terrio | 44.33 | terrio-cog | 37.09 | 19.91 | 19.72 | 1.017 | [0.959, 1.068] |
| hex | 1 | 95.44 | terrio | 85.13 | terrio-cog | 78.63 | 42.62 | 43.99 | 0.969 | [0.951, 0.974] |
| admin | 4 | 24.29 | gdal-feature | 26.88 | gdal-feature-cog | 26.87 | 25.15 | 23.31 | 1.056 | [0.957, 1.107] |
| admin | 1 | 40.10 | gdal-feature | 26.75 | gdal-feature-cog | 26.88 | 39.42 | 41.81 | 0.944 | [0.926, 0.962] |
| boxes | 4 | 28.86 | terrio | 49.22 | terrio-cog | 47.99 | 19.32 | 18.86 | 1.025 | [0.987, 1.073] |
| boxes | 1 | 51.98 | gdal-feature | 43.59 | gdal-feature-cog | 33.37 | 38.57 | 35.74 | 1.077 | [1.064, 1.110] |

| Case | CPUs | COG ms | Extra MiB | SKV ms | Extra MiB | SKV vs COG | COG vs all | SKV vs all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 101.89 | 8.46 | 190.46 | 8.50 | none | 13+ | none |
| three | 1 | 198.66 | 8.46 | 318.91 | 8.50 | none | none | none |
| thirty | 4 | 101.89 | 8.46 | 190.46 | 8.50 | 237+ | 5–236 | 237+ |
| thirty | 1 | 198.66 | 8.46 | 318.91 | 8.50 | 301+ | 8–300 | 301+ |
| drive | 4 | 101.89 | 8.46 | 190.46 | 8.50 | 173+ | 5–172 | 173+ |
| drive | 1 | 198.66 | 8.46 | 318.91 | 8.50 | 377+ | 6–376 | 377+ |
| retail | 4 | 101.89 | 8.46 | 190.46 | 8.50 | 48+ | 8–47 | 48+ |
| retail | 1 | 198.66 | 8.46 | 318.91 | 8.50 | 67+ | 6–66 | 67+ |
| hex | 4 | 101.89 | 8.46 | 190.46 | 8.50 | 457+ | 5–456 | 457+ |
| hex | 1 | 198.66 | 8.46 | 318.91 | 8.50 | none | 5+ | none |
| admin | 4 | 10.97 | 0.09 | 5.33 | 0.12 | 1+ | none | 6+ |
| admin | 1 | 10.27 | 0.09 | 5.51 | 0.12 | 1–1 | none | none |
| boxes | 4 | 57.21 | 2.10 | 61.17 | 2.21 | 9+ | 6–8 | 9+ |
| boxes | 1 | 104.66 | 2.10 | 107.63 | 2.21 | 2+ | none | none |

| Case | CPUs | COG − SKV ms | 95% | SKV at low | At median | At high |
| --- | --- | --- | --- | --- | --- | --- |
| three | 4 | -0.063 | [-0.142, 0.083] | none | none | 1,073+ |
| three | 1 | -0.131 | [-0.219, -0.051] | none | none | none |
| thirty | 4 | 0.405 | [0.239, 0.510] | 371+ | 219+ | 174+ |
| thirty | 1 | 0.400 | [0.314, 0.564] | 383+ | 301+ | 214+ |
| drive | 4 | 0.558 | [0.305, 0.871] | 291+ | 159+ | 102+ |
| drive | 1 | 0.168 | [-0.016, 0.450] | none | 717+ | 268+ |
| retail | 4 | 1.855 | [1.197, 2.472] | 75+ | 48+ | 36+ |
| retail | 1 | 1.710 | [1.436, 2.378] | 84+ | 71+ | 51+ |
| hex | 4 | 0.342 | [-0.833, 1.287] | none | 260+ | 69+ |
| hex | 1 | -1.351 | [-2.134, -1.147] | none | none | none |
| admin | 4 | 1.326 | [-1.060, 2.496] | 1–5 | 1+ | 1+ |
| admin | 1 | -2.359 | [-3.090, -1.570] | 1–1 | 1–2 | 1–3 |
| boxes | 4 | 0.477 | [-0.257, 1.360] | none | 9+ | 3+ |
| boxes | 1 | 2.711 | [2.375, 3.918] | 2+ | 2+ | 1+ |

## Conversion · gha-52077568265-161026393707

[Source](https://github.com/FlorentCf/skarve/actions/runs/52077568265/job/161026393707) · WorldPop strips and paid tile conversion · Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6973P-C • CPUs [0, 1, 2, 3]

| Case | CPUs | Skarve start | Rival | ms | COG rival | ms | Skarve COG | SKV | COG/SKV | 95% |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| cri_three | 4 | 102.43 | cogzilla | 30.28 | terrio-cog | 3.70 | 4.61 | 4.75 | 0.968 | [0.938, 1.002] |
| cri_thirty | 4 | 103.29 | prefix-direct | 33.72 | terrio-cog | 10.56 | 9.88 | 9.64 | 1.032 | [0.998, 1.049] |
| cri_stores | 4 | 59.98 | prefix-direct | 49.90 | terrio-cog | 19.42 | 10.37 | 11.49 | 0.898 | [0.846, 0.942] |
| lka_three | 4 | 79.55 | gdal-feature | 21.38 | terrio-cog | 3.36 | 3.31 | 3.33 | 1.005 | [0.946, 1.020] |
| lka_thirty | 4 | 79.51 | prefix-direct | 28.44 | terrio-cog | 9.90 | 9.59 | 9.35 | 1.023 | [1.006, 1.067] |
| lka_stores | 4 | 62.21 | prefix-direct | 40.53 | terrio-cog | 19.65 | 11.16 | 11.95 | 0.940 | [0.866, 0.977] |
| mwi_three | 4 | 36.60 | terrio | 19.80 | terrio-cog | 2.69 | 2.57 | 2.60 | 0.995 | [0.922, 1.065] |
| mwi_thirty | 4 | 80.45 | prefix-direct | 26.79 | terrio-cog | 10.20 | 9.12 | 8.82 | 1.035 | [0.990, 1.042] |
| mwi_stores | 4 | 97.18 | prefix-direct | 41.55 | terrio-cog | 20.69 | 11.43 | 12.43 | 0.919 | [0.859, 0.946] |

| Case | CPUs | COG ms | Extra MiB | SKV ms | Extra MiB | SKV vs COG | COG vs all | SKV vs all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| cri_three | 4 | 446.51 | 20.56 | 772.99 | 21.15 | none | none | none |
| cri_thirty | 4 | 446.51 | 20.56 | 772.99 | 21.15 | 1,371+ | 19–57 | none |
| cri_stores | 4 | 446.51 | 20.56 | 772.99 | 21.15 | none | 12+ | none |
| lka_three | 4 | 294.03 | 26.44 | 679.31 | 26.58 | none | 17+ | none |
| lka_thirty | 4 | 294.03 | 26.44 | 679.31 | 26.58 | 1,667+ | none | none |
| lka_stores | 4 | 294.03 | 26.44 | 679.31 | 26.58 | none | 11+ | none |
| mwi_three | 4 | 549.94 | 36.33 | 1,116.98 | 36.79 | none | 32+ | none |
| mwi_thirty | 4 | 549.94 | 36.33 | 1,116.98 | 36.79 | 1,863+ | 32–49 | none |
| mwi_stores | 4 | 549.94 | 36.33 | 1,116.98 | 36.79 | none | 19+ | none |

| Case | CPUs | COG − SKV ms | 95% | SKV at low | At median | At high |
| --- | --- | --- | --- | --- | --- | --- |
| cri_three | 4 | -0.154 | [-0.302, 0.007] | none | none | 45,082+ |
| cri_thirty | 4 | 0.307 | [-0.017, 0.466] | none | 1,064+ | 701+ |
| cri_stores | 4 | -1.139 | [-1.824, -0.644] | none | none | none |
| lka_three | 4 | 0.015 | [-0.190, 0.069] | none | 26,162+ | 5,600+ |
| lka_thirty | 4 | 0.214 | [0.055, 0.623] | 7,032+ | 1,804+ | 619+ |
| lka_stores | 4 | -0.713 | [-1.721, -0.274] | none | none | none |
| mwi_three | 4 | -0.014 | [-0.202, 0.157] | none | none | 3,623+ |
| mwi_thirty | 4 | 0.304 | [-0.088, 0.371] | none | 1,863+ | 1,528+ |
| mwi_stores | 4 | -0.964 | [-1.838, -0.672] | none | none | none |

## Conversion · gha-52077568265-161026393997

[Source](https://github.com/FlorentCf/skarve/actions/runs/52077568265/job/161026393997) · WorldPop strips and paid tile conversion · Engine 63efb72361b9f4abd6b102a4292ac45da09c148b • Intel(R) Xeon(R) 6975P-C • CPUs [0, 1, 2, 3]

| Case | CPUs | Skarve start | Rival | ms | COG rival | ms | Skarve COG | SKV | COG/SKV | 95% |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| cri_three | 4 | 94.62 | cogzilla | 27.48 | terrio-cog | 3.41 | 4.30 | 4.30 | 1.011 | [0.947, 1.052] |
| cri_thirty | 4 | 95.29 | prefix-direct | 31.52 | terrio-cog | 9.25 | 9.17 | 9.01 | 1.023 | [1.006, 1.036] |
| cri_stores | 4 | 55.87 | prefix-direct | 45.85 | terrio-cog | 18.13 | 9.80 | 10.58 | 0.913 | [0.885, 0.968] |
| lka_three | 4 | 73.95 | exact-feature | 19.74 | terrio-cog | 3.10 | 3.05 | 3.12 | 0.966 | [0.958, 1.022] |
| lka_thirty | 4 | 74.63 | prefix-direct | 26.37 | terrio-cog | 9.10 | 9.10 | 8.90 | 1.020 | [0.974, 1.062] |
| lka_stores | 4 | 88.00 | prefix-direct | 36.79 | terrio-cog | 18.33 | 10.26 | 10.91 | 0.933 | [0.898, 0.996] |
| mwi_three | 4 | 34.40 | terrio | 17.47 | terrio-cog | 2.35 | 2.38 | 2.35 | 0.961 | [0.937, 1.120] |
| mwi_thirty | 4 | 74.71 | gdal-feature | 27.71 | terrio-cog | 9.17 | 8.42 | 8.31 | 1.010 | [1.003, 1.032] |
| mwi_stores | 4 | 88.84 | prefix-direct | 37.63 | terrio-cog | 18.83 | 10.29 | 11.17 | 0.924 | [0.886, 1.029] |

| Case | CPUs | COG ms | Extra MiB | SKV ms | Extra MiB | SKV vs COG | COG vs all | SKV vs all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| cri_three | 4 | 412.10 | 20.56 | 639.70 | 21.15 | 143,591+ | none | none |
| cri_thirty | 4 | 412.10 | 20.56 | 639.70 | 21.15 | 1,433+ | 19–50 | none |
| cri_stores | 4 | 412.10 | 20.56 | 639.70 | 21.15 | none | 12+ | none |
| lka_three | 4 | 272.26 | 26.44 | 538.88 | 26.58 | none | 17+ | none |
| lka_thirty | 4 | 272.26 | 26.44 | 538.88 | 26.58 | 1,339+ | none | none |
| lka_stores | 4 | 272.26 | 26.44 | 538.88 | 26.58 | none | 11+ | none |
| mwi_three | 4 | 512.90 | 36.33 | 912.96 | 36.79 | 14,987+ | none | none |
| mwi_thirty | 4 | 512.90 | 36.33 | 912.96 | 36.79 | 3,566+ | 27–40 | none |
| mwi_stores | 4 | 512.90 | 36.33 | 912.96 | 36.79 | none | 19+ | none |

| Case | CPUs | COG − SKV ms | 95% | SKV at low | At median | At high |
| --- | --- | --- | --- | --- | --- | --- |
| cri_three | 4 | 0.050 | [-0.228, 0.211] | none | 4,540+ | 1,078+ |
| cri_thirty | 4 | 0.209 | [0.053, 0.320] | 4,296+ | 1,092+ | 711+ |
| cri_stores | 4 | -0.912 | [-1.224, -0.342] | none | none | none |
| lka_three | 4 | -0.107 | [-0.135, 0.067] | none | none | 3,980+ |
| lka_thirty | 4 | 0.180 | [-0.238, 0.546] | none | 1,482+ | 488+ |
| lka_stores | 4 | -0.752 | [-1.197, -0.039] | none | none | none |
| mwi_three | 4 | -0.098 | [-0.145, 0.282] | none | none | 1,418+ |
| mwi_thirty | 4 | 0.081 | [0.027, 0.267] | 14,980+ | 4,922+ | 1,499+ |
| mwi_stores | 4 | -0.843 | [-1.328, 0.318] | none | none | 1,259+ |

## Already tiled · owned

[Source](../data/rc/public/tiles/measured/owned) · Starting from an existing COG · AMD EPYC 9V45 96-Core Processor

| Case | CPUs | Skarve start | Rival | ms | COG rival | ms | Skarve COG | SKV | COG/SKV | 95% |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 2.19 | terrio | 2.57 | terrio | 2.57 | 2.19 | 2.21 | 1.031 | [0.943, 1.115] |
| three | 1 | 2.16 | terrio | 1.98 | terrio | 1.98 | 2.16 | 2.26 | 0.930 | [0.825, 1.015] |
| thirty | 4 | 5.98 | terrio | 8.41 | terrio | 8.41 | 5.98 | 5.18 | 1.160 | [1.117, 1.184] |
| thirty | 1 | 5.79 | terrio | 9.29 | terrio | 9.29 | 5.79 | 5.01 | 1.142 | [1.097, 1.187] |
| drive | 4 | 12.10 | gdal-feature | 20.30 | gdal-feature | 20.30 | 12.10 | 11.47 | 1.053 | [1.038, 1.094] |
| drive | 1 | 12.30 | exact-feature | 21.07 | exact-feature | 21.07 | 12.30 | 11.70 | 1.036 | [1.016, 1.056] |
| retail | 4 | 28.03 | terrio | 28.95 | terrio | 28.95 | 28.03 | 24.87 | 1.127 | [1.111, 1.158] |
| retail | 1 | 38.38 | terrio | 62.56 | terrio | 62.56 | 38.38 | 33.99 | 1.128 | [1.117, 1.141] |
| hex | 4 | 21.51 | terrio | 35.12 | terrio | 35.12 | 21.51 | 19.54 | 1.104 | [1.045, 1.187] |
| hex | 1 | 47.27 | terrio | 77.91 | terrio | 77.91 | 47.27 | 46.40 | 1.019 | [1.006, 1.023] |
| admin | 4 | 21.86 | gdal-feature | 27.83 | gdal-feature | 27.83 | 21.86 | 25.20 | 0.872 | [0.856, 0.962] |
| admin | 1 | 41.20 | gdal-raster | 28.08 | gdal-raster | 28.08 | 41.20 | 43.63 | 0.942 | [0.936, 0.954] |
| boxes | 4 | 19.06 | terrio | 46.28 | terrio | 46.28 | 19.06 | 18.21 | 1.049 | [1.034, 1.077] |
| boxes | 1 | 40.89 | gdal-feature | 33.90 | gdal-feature | 33.90 | 40.89 | 37.38 | 1.093 | [1.085, 1.115] |

| Case | CPUs | COG ms | Extra MiB | SKV ms | Extra MiB | SKV vs COG | COG vs all | SKV vs all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 0.00 | 0.00 | 165.52 | 8.50 | none | 1+ | none |
| three | 1 | 0.00 | 0.00 | 305.98 | 8.50 | none | none | none |
| thirty | 4 | 0.00 | 0.00 | 165.52 | 8.50 | 208+ | 1–207 | 208+ |
| thirty | 1 | 0.00 | 0.00 | 305.98 | 8.50 | 396+ | 1–395 | 396+ |
| drive | 4 | 0.00 | 0.00 | 165.52 | 8.50 | 266+ | 1–265 | 266+ |
| drive | 1 | 0.00 | 0.00 | 305.98 | 8.50 | 510+ | 1–509 | 510+ |
| retail | 4 | 0.00 | 0.00 | 165.52 | 8.50 | 53+ | 1–52 | 53+ |
| retail | 1 | 0.00 | 0.00 | 305.98 | 8.50 | 70+ | 1–69 | 70+ |
| hex | 4 | 0.00 | 0.00 | 165.52 | 8.50 | 84+ | 1–83 | 84+ |
| hex | 1 | 0.00 | 0.00 | 305.98 | 8.50 | 355+ | 1–354 | 355+ |
| admin | 4 | 0.00 | 0.00 | 6.03 | 0.12 | none | 1+ | none |
| admin | 1 | 0.00 | 0.00 | 6.17 | 0.12 | none | none | none |
| boxes | 4 | 0.00 | 0.00 | 56.70 | 2.21 | 67+ | 1–66 | 67+ |
| boxes | 1 | 0.00 | 0.00 | 98.96 | 2.21 | 29+ | none | none |

| Case | CPUs | COG − SKV ms | 95% | SKV at low | At median | At high |
| --- | --- | --- | --- | --- | --- | --- |
| three | 4 | 0.067 | [-0.132, 0.266] | none | 2,486+ | 622+ |
| three | 1 | -0.167 | [-0.434, 0.032] | none | none | 9,551+ |
| thirty | 4 | 0.836 | [0.606, 0.941] | 274+ | 198+ | 176+ |
| thirty | 1 | 0.713 | [0.510, 0.864] | 600+ | 430+ | 355+ |
| drive | 4 | 0.602 | [0.442, 1.085] | 375+ | 275+ | 153+ |
| drive | 1 | 0.409 | [0.194, 0.660] | 1,575+ | 749+ | 464+ |
| retail | 4 | 3.165 | [2.732, 3.979] | 61+ | 53+ | 42+ |
| retail | 1 | 4.332 | [3.992, 4.686] | 77+ | 71+ | 66+ |
| hex | 4 | 1.985 | [0.874, 3.478] | 190+ | 84+ | 48+ |
| hex | 1 | 0.863 | [0.295, 1.106] | 1,037+ | 355+ | 277+ |
| admin | 4 | -3.243 | [-3.709, -0.861] | none | none | none |
| admin | 1 | -2.521 | [-2.808, -1.980] | none | none | none |
| boxes | 4 | 0.902 | [0.622, 1.419] | 92+ | 63+ | 40+ |
| boxes | 1 | 3.484 | [3.190, 4.260] | 32+ | 29+ | 24+ |

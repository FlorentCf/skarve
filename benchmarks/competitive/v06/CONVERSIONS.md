# Prepared alternatives and reader choices

[Follow-up specification](INDEXES.md) · [Raw records](public/next-indexes) · [Every measurement](export/cells.csv) · [All conversions](export/builds.csv) · [Modeled windows](export/windows.csv) · [Ratio inventory](TARGETS.md)

This contributing study uses its own worker. Both versions use the same nine inputs in each round. The historical exactextract Python wheel is measured with GDAL and with Rasterio paired with Fiona, Pyogrio or Arrow. For the seven sums, the row integral either starts with a window of the source or opens a verified memory-mapped table. For boxes the two-dimensional integral is measured both ways as well. A separate tiled GeoTIFF is shared by the COG paths.

The query clock assumes that any required file already exists. The paid clock adds one preparation on each side requiring it. A ratio is paired rival time divided by target time. Intervals are pointwise. This exploratory comparison cannot change either of the simultaneous decisions.

## What a conversion costs

Three conversions per setting, in shuffled order. The table shows median wall and process time in ms, peak MiB and the size of the third verified file. For array indexes the size includes the matching metadata file. Each repeated value grid shares the prepared file across the relevant cases at that CPU budget.

| Grid | CPUs | Index | Wall | CPU | Peak MiB | Bytes |
|---|---:|---|---:|---:|---:|---:|
| dem.tif | 1 | auto | 5.444 | 4.696 | 29.7 | 53010 |
| dem.tif | 1 | rc-skv | 5.476 | 4.762 | 29.8 | 59290 |
| dem.tif | 4 | auto | 6.073 | 7.382 | 30.0 | 53010 |
| dem.tif | 4 | rc-skv | 6.078 | 7.338 | 29.9 | 59290 |
| landsat.tif | 1 | auto | 385.849 | 343.571 | 53.4 | 9719727 |
| landsat.tif | 1 | rc-skv | 480.836 | 421.964 | 53.6 | 11164554 |
| landsat.tif | 4 | auto | 241.007 | 457.622 | 58.6 | 9719727 |
| landsat.tif | 4 | rc-skv | 260.895 | 549.039 | 58.2 | 11164554 |
| night.tif | 1 | auto | 143.685 | 132.406 | 62.6 | 2012738 |
| night.tif | 1 | cog | 131.560 | 131.561 | 115.8 | 2201774 |
| night.tif | 1 | numpy-integral | 126.851 | 126.850 | 364.8 | 42073803 |
| night.tif | 1 | prefix-map | 117.048 | 117.058 | 404.9 | 42054243 |
| night.tif | 1 | rc-skv | 132.344 | 122.342 | 62.6 | 2314771 |
| night.tif | 4 | auto | 80.905 | 194.386 | 64.0 | 2012738 |
| night.tif | 4 | cog | 69.989 | 162.320 | 119.7 | 2201774 |
| night.tif | 4 | numpy-integral | 104.412 | 183.864 | 345.6 | 42073803 |
| night.tif | 4 | prefix-map | 92.746 | 171.490 | 386.0 | 42054243 |
| night.tif | 4 | rc-skv | 84.931 | 175.514 | 63.1 | 2314771 |
| pop.tif | 1 | auto | 314.577 | 279.992 | 65.1 | 7056043 |
| pop.tif | 1 | cog | 253.952 | 253.951 | 112.5 | 8869042 |
| pop.tif | 1 | prefix-map | 124.966 | 124.932 | 376.9 | 34020462 |
| pop.tif | 1 | rc-skv | 409.005 | 370.250 | 65.0 | 8909257 |
| pop.tif | 4 | auto | 188.834 | 358.643 | 71.1 | 7056043 |
| pop.tif | 4 | cog | 132.813 | 313.351 | 117.7 | 8869042 |
| pop.tif | 4 | prefix-map | 106.238 | 233.505 | 380.6 | 34020462 |
| pop.tif | 4 | rc-skv | 250.490 | 459.936 | 70.0 | 8909257 |
| rwanda_pop.tif | 1 | auto | 7.215 | 6.177 | 29.8 | 117938 |
| rwanda_pop.tif | 1 | cog | 12.903 | 12.909 | 90.7 | 96135 |
| rwanda_pop.tif | 1 | prefix-map | 10.524 | 10.531 | 250.2 | 423361 |
| rwanda_pop.tif | 1 | rc-skv | 7.286 | 6.424 | 29.7 | 121705 |
| rwanda_pop.tif | 4 | auto | 7.079 | 6.144 | 29.8 | 117938 |
| rwanda_pop.tif | 4 | cog | 13.115 | 13.128 | 90.8 | 96135 |
| rwanda_pop.tif | 4 | prefix-map | 10.522 | 10.529 | 250.2 | 423361 |
| rwanda_pop.tif | 4 | rc-skv | 7.399 | 6.584 | 29.7 | 121705 |

## Original TIFF, COG and SKV

The three Skarve columns show query medians. The external reader with the smallest paired ratio to Direct is selected for each cost boundary separately. The two reported rival medians and ratios use that boundary. Selection is descriptive. A dash means no such measurement.

| Case | CPUs | Direct | COG | SKV | Warm rival | ms | Ratio | Paid rival | ms | Ratio |
|---|---:|---:|---:|---:|---|---:|---:|---|---:|---:|
| three | 1 | 7.352 | 1.502 | 1.602 | terrio-cog | 2.205 | 0.2929 | exact-feature | 16.236 | 2.2274 |
| three | 4 | 7.459 | 1.718 | 1.788 | terrio-cog | 2.816 | 0.3776 | exact-feature | 16.041 | 2.1572 |
| thirty | 1 | 26.792 | 5.578 | 5.199 | prefix-map | 4.288 | 0.1600 | exact-feature | 55.739 | 2.0687 |
| thirty | 4 | 14.689 | 3.101 | 2.972 | prefix-map | 4.300 | 0.2953 | prefix-direct | 32.368 | 2.1544 |
| retail | 1 | 57.212 | 40.836 | 37.615 | prefix-map | 22.782 | 0.4011 | prefix-direct | 121.649 | 2.1244 |
| retail | 4 | 26.567 | 18.126 | 16.803 | prefix-map | 23.583 | 0.8626 | prefix-direct | 77.651 | 2.9129 |
| hex | 1 | 75.170 | 59.062 | 54.312 | prefix-map | 46.361 | 0.6235 | prefix-direct | 146.857 | 1.9593 |
| hex | 4 | 35.191 | 28.174 | 26.446 | prefix-map | 46.742 | 1.3349 | prefix-direct | 129.280 | 3.7274 |
| drive | 1 | 42.011 | 15.782 | 15.172 | prefix-map | 8.974 | 0.2124 | prefix-direct | 61.204 | 1.4609 |
| drive | 4 | 23.017 | 7.500 | 7.709 | prefix-map | 9.233 | 0.3921 | prefix-direct | 35.601 | 1.5627 |
| admin | 1 | 38.525 | 39.740 | 38.568 | prefix-map | 31.595 | 0.8230 | prefix-direct | 34.707 | 0.8971 |
| admin | 4 | 16.505 | 16.697 | 16.735 | prefix-map | 32.743 | 1.9718 | prefix-direct | 35.079 | 2.1220 |
| coast | 1 | 3.218 | — | 3.255 | exact-feature | 6.882 | 2.0880 | exact-feature | 6.882 | 2.0880 |
| coast | 4 | 2.749 | — | 2.750 | exact-raster | 7.940 | 2.8997 | exact-raster | 7.940 | 2.8997 |
| landsat | 1 | 41.896 | — | 17.998 | exact-feature | 69.628 | 1.6543 | exact-feature | 69.628 | 1.6543 |
| landsat | 4 | 17.414 | — | 9.032 | exact-feature | 85.245 | 4.9097 | exact-feature | 85.245 | 4.9097 |
| boxes | 1 | 31.619 | 30.934 | 35.794 | numpy-integral | 40.458 | 1.2796 | prefix-direct | 141.748 | 4.4948 |
| boxes | 4 | 21.054 | 17.876 | 19.849 | numpy-integral | 40.326 | 1.9206 | prefix-direct | 120.989 | 5.7414 |

## Lowest estimated total by number of repeat queries

The following windows are conditional on this study's eligible paths, excluding the previous object. Each cost is one conversion plus the number of queries times median query latency, including geometry setup on every plan request. Only the on-disk input is reusable here. Each interval includes both endpoints. A plus sign extends without a modeled upper bound and exact ties are unassigned. The original and COG clocks are different storage options. See the [layout model](WINDOWS.md) for all SKV recipes on stack workloads.

| Case | CPUs | Least costly path and call count |
|---|---:|---|
| three | 1 | direct 1–36, prefix-map 37–52, direct-cog 53+ |
| three | 4 | direct 1–23, direct-cog 24+ |
| thirty | 1 | direct 1–5, prefix-map 6+ |
| thirty | 4 | direct 1–10, prefix-map 11–22, direct-cog 23–436, auto 437+ |
| retail | 1 | direct 1–3, prefix-map 4+ |
| retail | 4 | direct 1–15, direct-cog 16–42, auto 43+ |
| hex | 1 | direct 1–4, prefix-map 5+ |
| hex | 4 | direct 1–16, plan-cog 17–93, auto 94+ |
| drive | 1 | plan 1–3, prefix-map 4+ |
| drive | 4 | direct 1–7, prefix-map 8–15, direct-cog 16–308, plan-skv 309+ |
| admin | 1 | prefix-direct 1–3, prefix-map 4+ |
| admin | 4 | direct 1+ |
| coast | 1 | direct 1+ |
| coast | 4 | direct 1+ |
| landsat | 1 | direct 1–16, auto 17+ |
| landsat | 4 | direct 1–28, plan-skv 29+ |
| boxes | 1 | direct 1–191, direct-cog 192+ |
| boxes | 4 | direct 1–22, direct-cog 23+ |

## External median signals by target

Each count compares paired medians with 20/21. The warm row combines total and query. The paid row combines total and all-in. An unconverted comparison therefore appears twice, once in each view. These counts must stay separate.

| Target | Clock | Eligible | Over 5% | Cells | Smallest ratio | Ratio |
|---|---|---:|---:|---:|---|---:|
| direct | warm | 330 | 40 | 10 | thirty · 1c · prefix-map | 0.16002 |
| direct | paid | 330 | 1 | 1 | admin · 1c · prefix-direct | 0.89715 |
| auto | warm | 330 | 9 | 5 | drive · 1c · prefix-map | 0.58383 |
| auto | paid | 330 | 161 | 16 | three · 1c · exact-feature | 0.05135 |
| plan | warm | 330 | 41 | 10 | thirty · 1c · prefix-map | 0.15406 |
| plan | paid | 330 | 1 | 1 | admin · 1c · prefix-direct | 0.84032 |
| plan-skv | warm | 330 | 10 | 6 | retail · 1c · prefix-map | 0.59612 |
| plan-skv | paid | 330 | 164 | 16 | three · 1c · exact-feature | 0.05128 |
| direct-cog | warm | 298 | 9 | 5 | retail · 1c · prefix-map | 0.54536 |
| direct-cog | paid | 298 | 86 | 12 | three · 1c · exact-feature | 0.06357 |
| plan-cog | warm | 298 | 9 | 5 | retail · 1c · prefix-map | 0.51897 |
| plan-cog | paid | 298 | 85 | 12 | three · 1c · exact-feature | 0.06348 |

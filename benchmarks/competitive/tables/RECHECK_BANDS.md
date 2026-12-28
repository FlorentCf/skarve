# Selected bands and the cost of smaller chunks · `3071aa4`

[Public measurement](https://github.com/FlorentCf/skarve/actions/runs/52345020279) · [Query results](../data/recheck/export/band_cells.csv) · [Paired comparisons](../data/recheck/export/band_pairs.csv) · [Builds](../data/recheck/export/band_builds.csv) · [Design](../DECISIONS.md#27-december--can-the-multiband-advice-transfer-to-a-subset)

All opens the full raster without specifying bands. Last asks for the final band only. First asks for bands 1 through 4 on a 20-band file, or 1 and 2 on Landsat. Spread asks for 20, 1, 14 and 7 in that order, or 4 then 1 on Landsat. Direct reads the source TIFF. Default uses a fresh SKV built with no options. The other names give the chunk width. Band means independent bands without prediction, delta adds byte prediction and row combines this prediction with all-band row groups. The explicit independent recipes compile four bands at a time.

## Can any recipe replace the reference everywhere?

Read each ratio as reference time divided by reader time, paired within each round. Above counts 95% pointwise intervals entirely above one, favoring the reader. Below counts intervals entirely below one, favoring the reference. Other includes one. Extremes sort the 48 median ratios over six workloads, four requests and two CPU budgets. Each names the case, request and CPU count. The cases share inputs and one machine. These counts describe the selected cases only. There is no adjustment for comparing multiple readers or selecting extremes here.

| Reference | Reader | Above | Below | Other | Excluded | Smallest ratio | Largest ratio |
| --- | --- | --- | --- | --- | --- | --- | --- |
| default | direct | 17 | 19 | 12 | 0 | 0.293 [0.291, 0.324] · landsat · last · 1 | 1.701 [1.661, 1.728] · brussels_20_thirty · all · 4 |
| default | band256 | 2 | 2 | 44 | 0 | 0.906 [0.836, 1.008] · landsat · first · 4 | 1.046 [1.002, 1.065] · stack · all · 4 |
| default | band128 | 26 | 8 | 14 | 0 | 0.809 [0.768, 0.825] · brussels_20_thirty · spread · 4 | 3.219 [3.128, 3.541] · brussels_20_three · all · 4 |
| default | band64 | 20 | 19 | 9 | 0 | 0.578 [0.541, 0.609] · stack · spread · 4 | 8.166 [7.992, 8.285] · brussels_20_three · all · 1 |
| default | delta256 | 40 | 0 | 8 | 0 | 0.979 [0.928, 1.042] · weather · first · 4 | 1.897 [1.878, 2.117] · landsat · all · 1 |
| default | delta128 | 36 | 4 | 8 | 0 | 0.898 [0.884, 0.932] · brussels_20_stores · last · 1 | 5.239 [5.189, 5.258] · brussels_20_three · all · 1 |
| default | row128 | 6 | 41 | 1 | 0 | 0.112 [0.111, 0.113] · stack · last · 1 | 1.287 [1.278, 1.292] · brussels_20_stores · first · 1 |
| default | row64 | 11 | 36 | 1 | 0 | 0.115 [0.114, 0.115] · stack · last · 1 | 3.380 [3.360, 3.446] · brussels_20_three · all · 1 |
| band256 | direct | 17 | 19 | 12 | 0 | 0.298 [0.288, 0.326] · landsat · last · 1 | 1.634 [1.544, 1.763] · brussels_20_thirty · all · 4 |
| band256 | default | 2 | 2 | 44 | 0 | 0.956 [0.939, 0.998] · stack · all · 4 | 1.104 [0.992, 1.196] · landsat · first · 4 |
| band256 | band128 | 27 | 6 | 15 | 0 | 0.818 [0.790, 0.836] · brussels_20_thirty · first · 4 | 3.221 [3.107, 3.585] · brussels_20_three · all · 4 |
| band256 | band64 | 20 | 18 | 10 | 0 | 0.570 [0.558, 0.623] · stack · spread · 4 | 8.147 [7.961, 8.326] · brussels_20_three · all · 1 |
| band256 | delta256 | 39 | 0 | 9 | 0 | 0.976 [0.963, 1.035] · weather · spread · 1 | 1.885 [1.876, 2.133] · landsat · all · 1 |
| band256 | delta128 | 36 | 4 | 8 | 0 | 0.895 [0.874, 0.906] · brussels_20_stores · last · 1 | 5.230 [5.154, 5.254] · brussels_20_three · all · 1 |
| band256 | row128 | 6 | 41 | 1 | 0 | 0.112 [0.111, 0.112] · stack · last · 1 | 1.286 [1.280, 1.298] · brussels_20_stores · spread · 1 |
| band256 | row64 | 11 | 36 | 1 | 0 | 0.115 [0.114, 0.115] · stack · last · 1 | 3.405 [3.325, 3.441] · brussels_20_three · all · 1 |
| direct | default | 19 | 17 | 12 | 0 | 0.588 [0.579, 0.602] · brussels_20_thirty · all · 4 | 3.408 [3.084, 3.441] · landsat · last · 1 |
| direct | band256 | 19 | 17 | 12 | 0 | 0.612 [0.567, 0.648] · brussels_20_thirty · all · 4 | 3.352 [3.068, 3.467] · landsat · last · 1 |
| direct | band128 | 34 | 7 | 7 | 0 | 0.704 [0.662, 0.720] · brussels_20_thirty · spread · 4 | 3.419 [3.145, 3.448] · landsat · last · 1 |
| direct | band64 | 29 | 11 | 8 | 0 | 0.625 [0.607, 0.627] · brussels_20_thirty · spread · 4 | 7.807 [7.602, 8.019] · brussels_20_three · all · 1 |
| direct | delta256 | 31 | 7 | 10 | 0 | 0.742 [0.727, 0.809] · brussels_20_thirty · all · 4 | 4.704 [4.326, 4.760] · landsat · last · 1 |
| direct | delta128 | 35 | 5 | 8 | 0 | 0.876 [0.852, 0.881] · brussels_20_stores · first · 4 | 5.040 [4.841, 5.110] · brussels_20_three · all · 1 |
| direct | row128 | 9 | 38 | 1 | 0 | 0.110 [0.107, 0.111] · brussels_20_thirty · spread · 4 | 1.651 [1.500, 1.661] · landsat · last · 1 |
| direct | row64 | 18 | 29 | 1 | 0 | 0.135 [0.135, 0.136] · stack · last · 1 | 3.269 [3.175, 3.312] · brussels_20_three · all · 1 |

## Query medians in milliseconds

Of 324 eligible subset settings with a complete all-band control, 324 returned exactly the corresponding columns. This compares the set of serialized answer digests including row order for the same reader, case and CPU budget, including warm-up. It is an extra check after the accuracy gate and does not change eligibility.

Each number uses 13 measured calls after a warm-up. Files reopen on every call. A dash indicates an excluded configuration. The paired file also gives the first modeled call cheaper than the direct reader after adding a full build and the first observed crossing within the 13 rounds, when either exists.

| Case | CPUs | Query | direct | default | band256 | band128 | band64 | delta256 | delta128 | row128 | row64 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| brussels_20_three | 4 | all | 17.903 | 28.624 | 28.634 | 8.947 | 4.186 | 20.465 | 5.550 | 47.539 | 13.956 |
| brussels_20_three | 4 | last | 4.336 | 4.273 | 4.268 | 2.303 | 1.758 | 3.232 | 2.052 | 12.697 | 4.755 |
| brussels_20_three | 4 | first | 4.184 | 4.744 | 4.708 | 2.595 | 2.045 | 3.435 | 2.215 | 15.224 | 5.201 |
| brussels_20_three | 4 | spread | 4.214 | 4.790 | 5.205 | 2.598 | 2.134 | 3.465 | 2.374 | 15.246 | 5.346 |
| brussels_20_three | 1 | all | 51.165 | 53.178 | 53.182 | 16.718 | 6.554 | 30.334 | 10.176 | 53.817 | 15.690 |
| brussels_20_three | 1 | last | 4.160 | 4.252 | 4.261 | 2.298 | 1.725 | 3.168 | 2.024 | 12.788 | 4.632 |
| brussels_20_three | 1 | first | 12.290 | 11.892 | 11.977 | 4.853 | 2.858 | 7.437 | 3.532 | 46.585 | 13.788 |
| brussels_20_three | 1 | spread | 12.379 | 12.058 | 12.008 | 4.864 | 2.854 | 7.497 | 3.664 | 46.745 | 13.903 |
| brussels_20_thirty | 4 | all | 44.733 | 76.831 | 72.988 | 42.113 | 42.829 | 60.040 | 28.124 | 88.764 | 38.788 |
| brussels_20_thirty | 4 | last | 11.348 | 10.799 | 10.814 | 9.641 | 10.548 | 7.672 | 7.404 | 92.917 | 69.730 |
| brussels_20_thirty | 4 | first | 11.461 | 13.069 | 13.067 | 15.834 | 16.757 | 9.534 | 11.039 | 101.837 | 49.546 |
| brussels_20_thirty | 4 | spread | 11.256 | 13.003 | 13.146 | 16.075 | 18.119 | 9.353 | 11.293 | 101.990 | 49.525 |
| brussels_20_thirty | 1 | all | 139.139 | 162.350 | 158.046 | 116.461 | 102.408 | 94.092 | 71.557 | 222.686 | 94.955 |
| brussels_20_thirty | 1 | last | 11.181 | 10.912 | 11.117 | 9.755 | 10.720 | 7.789 | 7.461 | 94.341 | 70.442 |
| brussels_20_thirty | 1 | first | 35.971 | 36.787 | 37.621 | 27.296 | 25.516 | 23.800 | 18.256 | 106.381 | 79.196 |
| brussels_20_thirty | 1 | spread | 36.004 | 37.280 | 37.068 | 27.756 | 27.748 | 24.007 | 18.815 | 106.665 | 78.786 |
| brussels_20_stores | 4 | all | 106.049 | 137.551 | 136.973 | 79.587 | 56.936 | 122.985 | 71.367 | 148.574 | 67.040 |
| brussels_20_stores | 4 | last | 15.488 | 16.505 | 16.641 | 18.080 | 20.254 | 15.738 | 17.427 | 37.548 | 31.238 |
| brussels_20_stores | 4 | first | 40.379 | 43.770 | 43.568 | 48.391 | 33.069 | 41.556 | 45.959 | 106.165 | 51.791 |
| brussels_20_stores | 4 | spread | 40.782 | 44.299 | 43.740 | 47.614 | 34.542 | 41.552 | 45.932 | 105.811 | 51.427 |
| brussels_20_stores | 1 | all | 170.479 | 224.486 | 224.801 | 122.509 | 110.878 | 174.830 | 99.497 | 177.740 | 107.183 |
| brussels_20_stores | 1 | last | 33.182 | 33.847 | 33.685 | 37.825 | 41.618 | 32.751 | 37.830 | 80.926 | 65.954 |
| brussels_20_stores | 1 | first | 108.193 | 116.746 | 116.533 | 51.293 | 51.784 | 108.891 | 46.744 | 90.694 | 73.586 |
| brussels_20_stores | 1 | spread | 109.462 | 116.853 | 116.734 | 51.014 | 52.970 | 109.273 | 46.016 | 90.746 | 73.646 |
| landsat | 4 | all | 17.107 | 14.022 | 15.055 | 13.749 | 16.053 | 10.158 | 10.574 | 24.022 | 15.887 |
| landsat | 4 | last | 26.105 | 11.271 | 11.158 | 10.968 | 12.656 | 8.062 | 8.658 | 22.372 | 22.649 |
| landsat | 4 | first | 18.908 | 10.570 | 11.383 | 12.013 | 13.186 | 7.646 | 9.635 | 22.919 | 18.192 |
| landsat | 4 | spread | 18.749 | 11.498 | 12.787 | 11.206 | 14.169 | 8.041 | 8.907 | 23.268 | 18.162 |
| landsat | 1 | all | 42.292 | 34.711 | 34.493 | 25.812 | 31.282 | 18.341 | 17.301 | 29.925 | 31.087 |
| landsat | 1 | last | 36.452 | 10.707 | 10.765 | 10.672 | 13.860 | 7.747 | 8.227 | 22.048 | 24.251 |
| landsat | 1 | first | 38.347 | 19.453 | 19.518 | 15.286 | 20.050 | 10.947 | 11.301 | 27.219 | 28.487 |
| landsat | 1 | spread | 34.784 | 20.969 | 20.892 | 16.074 | 21.305 | 11.441 | 11.821 | 27.125 | 28.418 |
| weather | 4 | all | 3.423 | 3.553 | 3.524 | 3.471 | 3.521 | 3.555 | 3.493 | 4.674 | 4.771 |
| weather | 4 | last | 1.664 | 1.629 | 1.603 | 1.621 | 1.573 | 1.614 | 1.620 | 1.819 | 1.894 |
| weather | 4 | first | 1.834 | 1.878 | 1.951 | 1.922 | 1.916 | 1.939 | 1.934 | 2.273 | 2.189 |
| weather | 4 | spread | 1.885 | 1.877 | 1.900 | 1.894 | 1.851 | 1.894 | 1.876 | 2.127 | 2.218 |
| weather | 1 | all | 4.051 | 4.267 | 4.278 | 4.272 | 4.272 | 4.245 | 4.279 | 5.927 | 5.939 |
| weather | 1 | last | 1.527 | 1.494 | 1.515 | 1.461 | 1.491 | 1.476 | 1.499 | 1.739 | 1.771 |
| weather | 1 | first | 2.172 | 2.201 | 2.219 | 2.214 | 2.191 | 2.234 | 2.244 | 3.023 | 3.008 |
| weather | 1 | spread | 2.214 | 2.213 | 2.192 | 2.199 | 2.194 | 2.246 | 2.150 | 3.089 | 3.044 |
| stack | 4 | all | 86.745 | 83.961 | 81.384 | 64.282 | 93.761 | 59.551 | 46.810 | 78.079 | 77.360 |
| stack | 4 | last | 14.538 | 12.147 | 12.261 | 12.197 | 15.549 | 9.503 | 9.522 | 96.434 | 95.451 |
| stack | 4 | first | 25.585 | 25.640 | 24.413 | 21.455 | 30.733 | 16.228 | 16.113 | 75.467 | 74.357 |
| stack | 4 | spread | 26.568 | 23.709 | 23.634 | 22.404 | 41.047 | 17.148 | 18.072 | 75.259 | 74.679 |
| stack | 1 | all | 256.521 | 217.171 | 216.748 | 195.947 | 247.494 | 119.800 | 117.373 | 203.518 | 202.579 |
| stack | 1 | last | 19.296 | 16.403 | 16.364 | 18.053 | 22.298 | 11.649 | 13.757 | 146.322 | 142.796 |
| stack | 1 | first | 61.160 | 49.402 | 49.551 | 46.202 | 57.571 | 28.989 | 30.318 | 164.389 | 159.597 |
| stack | 1 | spread | 61.609 | 49.726 | 49.544 | 48.132 | 65.704 | 29.395 | 32.535 | 164.526 | 160.061 |

## Preparation and retained size

The median covers three builds. Disk is the third build used by all the queries. Stored group refers to the inspected physical layout. It can differ from the build group. Each build is verified outside its construction clock.

| Raster | CPUs | Reader | Build ms | Disk MiB | Peak MiB | Width | Predictor | Payload | Stored group |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| worldpop_bel_20band.tif | 4 | default | 4,007.79 | 212.66 | 60.56 | 256 | none | band | 4 |
| worldpop_bel_20band.tif | 4 | band256 | 3,944.66 | 212.66 | 55.99 | 256 | none | band | 4 |
| worldpop_bel_20band.tif | 4 | band128 | 3,839.37 | 213.26 | 56.92 | 128 | none | band | 4 |
| worldpop_bel_20band.tif | 4 | band64 | 3,779.79 | 217.44 | 59.89 | 64 | none | band | 4 |
| worldpop_bel_20band.tif | 4 | delta256 | 3,561.32 | 181.91 | 57.07 | 256 | byte_delta_v1 | band | 4 |
| worldpop_bel_20band.tif | 4 | delta128 | 3,379.68 | 183.23 | 56.28 | 128 | byte_delta_v1 | band | 4 |
| worldpop_bel_20band.tif | 4 | row128 | 4,567.29 | 170.22 | 99.53 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| worldpop_bel_20band.tif | 4 | row64 | 4,739.73 | 175.07 | 108.56 | 64 | byte_delta_v1 | row_group_v1 | 20 |
| worldpop_bel_20band.tif | 1 | default | 7,544.64 | 212.66 | 64.11 | 256 | none | band | 4 |
| worldpop_bel_20band.tif | 1 | band256 | 7,633.58 | 212.66 | 64.48 | 256 | none | band | 4 |
| worldpop_bel_20band.tif | 1 | band128 | 7,310.82 | 213.26 | 65.30 | 128 | none | band | 4 |
| worldpop_bel_20band.tif | 1 | band64 | 6,519.82 | 217.44 | 68.44 | 64 | none | band | 4 |
| worldpop_bel_20band.tif | 1 | delta256 | 6,442.52 | 181.91 | 64.73 | 256 | byte_delta_v1 | band | 4 |
| worldpop_bel_20band.tif | 1 | delta128 | 6,126.79 | 183.23 | 65.37 | 128 | byte_delta_v1 | band | 4 |
| worldpop_bel_20band.tif | 1 | row128 | 7,666.72 | 170.22 | 106.36 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| worldpop_bel_20band.tif | 1 | row64 | 7,906.11 | 175.07 | 113.73 | 64 | byte_delta_v1 | row_group_v1 | 20 |
| landsat.tif | 4 | default | 220.12 | 10.65 | 58.24 | 256 | none | band | 4 |
| landsat.tif | 4 | band256 | 218.97 | 10.65 | 58.45 | 256 | none | band | 4 |
| landsat.tif | 4 | band128 | 209.97 | 10.68 | 57.53 | 128 | none | band | 4 |
| landsat.tif | 4 | band64 | 217.91 | 10.90 | 47.31 | 64 | none | band | 4 |
| landsat.tif | 4 | delta256 | 194.71 | 9.27 | 58.58 | 256 | byte_delta_v1 | band | 4 |
| landsat.tif | 4 | delta128 | 194.71 | 9.33 | 57.96 | 128 | byte_delta_v1 | band | 4 |
| landsat.tif | 4 | row128 | 253.34 | 9.82 | 44.04 | 128 | byte_delta_v1 | row_group_v1 | 4 |
| landsat.tif | 4 | row64 | 263.11 | 10.14 | 43.85 | 64 | byte_delta_v1 | row_group_v1 | 4 |
| landsat.tif | 1 | default | 404.13 | 10.65 | 53.85 | 256 | none | band | 4 |
| landsat.tif | 1 | band256 | 400.81 | 10.65 | 53.67 | 256 | none | band | 4 |
| landsat.tif | 1 | band128 | 358.29 | 10.68 | 55.36 | 128 | none | band | 4 |
| landsat.tif | 1 | band64 | 364.05 | 10.90 | 45.82 | 64 | none | band | 4 |
| landsat.tif | 1 | delta256 | 325.63 | 9.27 | 53.95 | 256 | byte_delta_v1 | band | 4 |
| landsat.tif | 1 | delta128 | 305.93 | 9.33 | 55.22 | 128 | byte_delta_v1 | band | 4 |
| landsat.tif | 1 | row128 | 372.69 | 9.82 | 41.66 | 128 | byte_delta_v1 | row_group_v1 | 4 |
| landsat.tif | 1 | row64 | 365.91 | 10.14 | 40.99 | 64 | byte_delta_v1 | row_group_v1 | 4 |
| temperature.tif | 4 | default | 5.85 | 0.07 | 30.12 | 256 | none | band | 4 |
| temperature.tif | 4 | band256 | 5.38 | 0.07 | 30.14 | 256 | none | band | 4 |
| temperature.tif | 4 | band128 | 5.32 | 0.07 | 30.04 | 128 | none | band | 4 |
| temperature.tif | 4 | band64 | 5.25 | 0.07 | 30.14 | 64 | none | band | 4 |
| temperature.tif | 4 | delta256 | 5.12 | 0.07 | 30.16 | 256 | byte_delta_v1 | band | 4 |
| temperature.tif | 4 | delta128 | 5.51 | 0.07 | 30.16 | 128 | byte_delta_v1 | band | 4 |
| temperature.tif | 4 | row128 | 5.56 | 0.07 | 29.89 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| temperature.tif | 4 | row64 | 5.41 | 0.07 | 29.98 | 64 | byte_delta_v1 | row_group_v1 | 20 |
| temperature.tif | 1 | default | 5.31 | 0.07 | 29.59 | 256 | none | band | 4 |
| temperature.tif | 1 | band256 | 5.59 | 0.07 | 29.60 | 256 | none | band | 4 |
| temperature.tif | 1 | band128 | 5.42 | 0.07 | 29.62 | 128 | none | band | 4 |
| temperature.tif | 1 | band64 | 5.41 | 0.07 | 29.63 | 64 | none | band | 4 |
| temperature.tif | 1 | delta256 | 5.36 | 0.07 | 29.61 | 256 | byte_delta_v1 | band | 4 |
| temperature.tif | 1 | delta128 | 5.32 | 0.07 | 29.64 | 128 | byte_delta_v1 | band | 4 |
| temperature.tif | 1 | row128 | 5.45 | 0.07 | 29.97 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| temperature.tif | 1 | row64 | 5.52 | 0.07 | 29.93 | 64 | byte_delta_v1 | row_group_v1 | 20 |
| stress.tif | 4 | default | 10,005.34 | 554.34 | 52.50 | 256 | none | band | 4 |
| stress.tif | 4 | band256 | 9,930.18 | 554.34 | 51.74 | 256 | none | band | 4 |
| stress.tif | 4 | band128 | 9,409.89 | 555.58 | 53.66 | 128 | none | band | 4 |
| stress.tif | 4 | band64 | 9,824.37 | 566.09 | 60.89 | 64 | none | band | 4 |
| stress.tif | 4 | delta256 | 8,658.77 | 478.93 | 51.99 | 256 | byte_delta_v1 | band | 4 |
| stress.tif | 4 | delta128 | 8,178.47 | 481.54 | 53.72 | 128 | byte_delta_v1 | band | 4 |
| stress.tif | 4 | row128 | 11,659.23 | 531.98 | 95.26 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| stress.tif | 4 | row64 | 12,267.13 | 544.55 | 97.27 | 64 | byte_delta_v1 | row_group_v1 | 20 |
| stress.tif | 1 | default | 20,140.03 | 554.34 | 64.45 | 256 | none | band | 4 |
| stress.tif | 1 | band256 | 20,142.86 | 554.34 | 64.48 | 256 | none | band | 4 |
| stress.tif | 1 | band128 | 17,437.79 | 555.58 | 67.28 | 128 | none | band | 4 |
| stress.tif | 1 | band64 | 17,786.38 | 566.09 | 74.57 | 64 | none | band | 4 |
| stress.tif | 1 | delta256 | 16,098.64 | 478.93 | 64.62 | 256 | byte_delta_v1 | band | 4 |
| stress.tif | 1 | delta128 | 14,637.56 | 481.54 | 67.18 | 128 | byte_delta_v1 | band | 4 |
| stress.tif | 1 | row128 | 20,549.20 | 531.98 | 104.83 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| stress.tif | 1 | row64 | 20,935.58 | 544.55 | 116.27 | 64 | byte_delta_v1 | row_group_v1 | 20 |

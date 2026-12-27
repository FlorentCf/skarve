# Selected bands and the cost of smaller chunks

[Public measurement](https://github.com/FlorentCf/skarve/actions/runs/52107013353) · [Query results](../data/export/band_cells.csv) · [Paired comparisons](../data/export/band_pairs.csv) · [Builds](../data/export/band_builds.csv) · [Design](../DECISIONS.md#27-december--can-the-multiband-advice-transfer-to-a-subset)

All opens the full raster without specifying bands. Last asks for the final band only. First asks for bands 1 through 4 on a 20-band file, or 1 and 2 on Landsat. Spread asks for 20, 1, 14 and 7 in that order, or 4 then 1 on Landsat. Direct reads the source TIFF. Default uses a fresh SKV built with no options. The other names give the chunk width. Band means independent bands without prediction, delta adds byte prediction and row combines this prediction with all-band row groups. The explicit independent recipes compile four bands at a time.

## Can any recipe replace the reference everywhere?

Read each ratio as reference time divided by reader time, paired within each round. Above counts 95% pointwise intervals entirely above one, favoring the reader. Below counts intervals entirely below one, favoring the reference. Other includes one. Extremes sort the 48 median ratios over six workloads, four requests and two CPU budgets. Each names the case, request and CPU count. The cases share inputs and one machine. These counts describe the selected cases only. There is no adjustment for comparing multiple readers or selecting extremes here.

| Reference | Reader | Above | Below | Other | Excluded | Smallest ratio | Largest ratio |
| --- | --- | --- | --- | --- | --- | --- | --- |
| default | direct | 18 | 17 | 13 | 0 | 0.249 [0.246, 0.253] · landsat · last · 1 | 1.690 [1.555, 1.739] · brussels_20_three · all · 4 |
| default | band256 | 4 | 0 | 44 | 0 | 0.959 [0.876, 1.002] · brussels_20_three · spread · 4 | 1.102 [1.004, 1.223] · stack · first · 4 |
| default | band128 | 28 | 3 | 17 | 0 | 0.807 [0.794, 0.840] · brussels_20_thirty · spread · 4 | 3.248 [3.211, 3.266] · brussels_20_three · all · 1 |
| default | band64 | 24 | 15 | 9 | 0 | 0.585 [0.531, 0.599] · stack · spread · 4 | 8.440 [8.265, 8.596] · brussels_20_three · all · 1 |
| default | delta256 | 39 | 0 | 9 | 0 | 0.965 [0.951, 1.060] · weather · spread · 4 | 2.265 [2.214, 2.277] · landsat · all · 1 |
| default | delta128 | 38 | 0 | 10 | 0 | 0.983 [0.946, 1.037] · weather · spread · 4 | 5.339 [5.238, 5.422] · brussels_20_three · all · 1 |
| default | row128 | 2 | 44 | 2 | 0 | 0.092 [0.092, 0.094] · stack · last · 1 | 1.402 [1.397, 1.410] · landsat · all · 1 |
| default | row64 | 8 | 39 | 1 | 0 | 0.095 [0.094, 0.096] · stack · last · 1 | 3.448 [3.420, 3.471] · brussels_20_three · all · 1 |
| band256 | direct | 16 | 18 | 14 | 0 | 0.251 [0.248, 0.255] · landsat · last · 1 | 1.679 [1.607, 1.708] · brussels_20_thirty · all · 4 |
| band256 | default | 0 | 4 | 44 | 0 | 0.908 [0.817, 0.996] · stack · first · 4 | 1.043 [0.998, 1.141] · brussels_20_three · spread · 4 |
| band256 | band128 | 33 | 3 | 12 | 0 | 0.803 [0.789, 0.834] · brussels_20_thirty · spread · 4 | 3.250 [3.200, 3.257] · brussels_20_three · all · 1 |
| band256 | band64 | 24 | 15 | 9 | 0 | 0.566 [0.512, 0.597] · stack · spread · 4 | 8.456 [8.264, 8.567] · brussels_20_three · all · 1 |
| band256 | delta256 | 42 | 0 | 6 | 0 | 0.989 [0.934, 1.080] · weather · last · 1 | 2.234 [1.994, 2.286] · landsat · all · 1 |
| band256 | delta128 | 39 | 0 | 9 | 0 | 0.982 [0.930, 1.056] · weather · first · 4 | 5.332 [5.234, 5.418] · brussels_20_three · all · 1 |
| band256 | row128 | 2 | 44 | 2 | 0 | 0.094 [0.093, 0.094] · stack · last · 1 | 1.397 [1.236, 1.417] · landsat · all · 1 |
| band256 | row64 | 8 | 37 | 3 | 0 | 0.096 [0.095, 0.097] · stack · last · 1 | 3.450 [3.427, 3.461] · brussels_20_three · all · 1 |
| direct | default | 17 | 18 | 13 | 0 | 0.592 [0.575, 0.643] · brussels_20_three · all · 4 | 4.013 [3.957, 4.060] · landsat · last · 1 |
| direct | band256 | 18 | 16 | 14 | 0 | 0.595 [0.585, 0.622] · brussels_20_thirty · all · 4 | 3.985 [3.918, 4.033] · landsat · last · 1 |
| direct | band128 | 31 | 10 | 7 | 0 | 0.661 [0.659, 0.669] · brussels_20_stores · all · 1 | 4.518 [4.440, 4.550] · landsat · last · 1 |
| direct | band64 | 26 | 12 | 10 | 0 | 0.589 [0.537, 0.642] · brussels_20_thirty · spread · 4 | 7.935 [7.819, 8.048] · brussels_20_three · all · 1 |
| direct | delta256 | 31 | 7 | 10 | 0 | 0.710 [0.699, 0.748] · brussels_20_stores · all · 4 | 6.028 [5.865, 6.120] · landsat · last · 1 |
| direct | delta128 | 34 | 6 | 8 | 0 | 0.912 [0.860, 0.919] · brussels_20_stores · first · 4 | 6.591 [6.278, 6.683] · landsat · last · 1 |
| direct | row128 | 7 | 40 | 1 | 0 | 0.099 [0.098, 0.105] · brussels_20_thirty · first · 4 | 1.818 [1.804, 1.825] · landsat · last · 1 |
| direct | row64 | 14 | 32 | 2 | 0 | 0.116 [0.115, 0.117] · stack · last · 1 | 3.222 [3.200, 3.314] · brussels_20_three · all · 1 |

## Query medians in milliseconds

Of 324 eligible subset settings with a complete all-band control, 324 returned exactly the corresponding columns. This compares the set of serialized answer digests including row order for the same reader, case and CPU budget, including warm-up. It is an extra check after the accuracy gate and does not change eligibility.

Each number uses 13 measured calls after a warm-up. Files reopen on every call. A dash indicates an excluded configuration. The paired file also gives the first modeled call cheaper than the direct reader after adding a full build and the first observed crossing within the 13 rounds, when either exists.

| Case | CPUs | Query | direct | default | band256 | band128 | band64 | delta256 | delta128 | row128 | row64 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| brussels_20_three | 4 | all | 16.996 | 29.015 | 28.427 | 8.998 | 3.999 | 15.803 | 5.419 | 47.547 | 13.921 |
| brussels_20_three | 4 | last | 4.417 | 4.401 | 4.423 | 2.274 | 1.815 | 3.346 | 1.972 | 12.850 | 4.826 |
| brussels_20_three | 4 | first | 4.200 | 4.792 | 4.836 | 2.680 | 2.101 | 3.503 | 2.213 | 15.341 | 5.344 |
| brussels_20_three | 4 | spread | 4.208 | 4.767 | 4.963 | 2.719 | 2.021 | 3.518 | 2.204 | 15.254 | 5.377 |
| brussels_20_three | 1 | all | 49.333 | 52.669 | 52.874 | 16.307 | 6.220 | 29.800 | 9.887 | 53.192 | 15.317 |
| brussels_20_three | 1 | last | 4.278 | 4.357 | 4.364 | 2.390 | 1.810 | 3.308 | 2.112 | 12.928 | 4.799 |
| brussels_20_three | 1 | first | 11.121 | 11.661 | 11.635 | 4.508 | 2.605 | 7.177 | 3.365 | 46.270 | 13.560 |
| brussels_20_three | 1 | spread | 12.068 | 11.667 | 11.659 | 4.546 | 2.584 | 7.162 | 3.267 | 46.247 | 13.285 |
| brussels_20_thirty | 4 | all | 43.062 | 71.066 | 72.721 | 45.602 | 41.410 | 54.576 | 27.175 | 85.636 | 37.310 |
| brussels_20_thirty | 4 | last | 10.233 | 9.632 | 9.696 | 7.901 | 7.697 | 6.628 | 5.696 | 91.008 | 67.213 |
| brussels_20_thirty | 4 | first | 9.951 | 11.615 | 11.880 | 14.166 | 15.437 | 8.173 | 9.409 | 100.172 | 48.104 |
| brussels_20_thirty | 4 | spread | 9.972 | 11.745 | 11.595 | 14.415 | 18.043 | 7.908 | 9.666 | 99.962 | 48.178 |
| brussels_20_thirty | 1 | all | 136.645 | 159.674 | 161.570 | 114.886 | 99.601 | 91.346 | 70.093 | 219.360 | 91.753 |
| brussels_20_thirty | 1 | last | 9.924 | 9.584 | 9.636 | 7.853 | 7.692 | 6.491 | 5.699 | 91.073 | 66.990 |
| brussels_20_thirty | 1 | first | 33.503 | 33.506 | 33.538 | 25.131 | 22.541 | 20.829 | 16.191 | 103.667 | 75.210 |
| brussels_20_thirty | 1 | spread | 33.341 | 34.238 | 33.486 | 25.691 | 24.665 | 20.922 | 16.671 | 103.438 | 75.300 |
| brussels_20_stores | 4 | all | 48.712 | 81.894 | 81.950 | 53.366 | 41.849 | 68.391 | 44.413 | 121.819 | 51.862 |
| brussels_20_stores | 4 | last | 9.474 | 10.468 | 10.322 | 10.976 | 11.386 | 9.846 | 10.436 | 30.524 | 21.962 |
| brussels_20_stores | 4 | first | 17.534 | 21.110 | 21.361 | 20.831 | 17.537 | 18.943 | 19.401 | 80.282 | 35.077 |
| brussels_20_stores | 4 | spread | 17.841 | 20.887 | 20.925 | 20.597 | 17.651 | 18.657 | 19.157 | 80.294 | 34.585 |
| brussels_20_stores | 1 | all | 96.936 | 146.859 | 147.239 | 146.287 | 97.696 | 98.960 | 102.753 | 242.541 | 93.082 |
| brussels_20_stores | 1 | last | 14.851 | 16.749 | 16.953 | 17.174 | 17.093 | 14.808 | 15.748 | 67.829 | 44.274 |
| brussels_20_stores | 1 | first | 37.439 | 45.215 | 45.085 | 33.368 | 28.884 | 37.361 | 27.375 | 85.196 | 55.102 |
| brussels_20_stores | 1 | spread | 37.392 | 45.259 | 45.157 | 33.481 | 29.969 | 37.308 | 27.769 | 85.210 | 55.037 |
| landsat | 4 | all | 16.141 | 10.577 | 10.620 | 11.270 | 13.982 | 7.473 | 8.715 | 23.001 | 14.093 |
| landsat | 4 | last | 24.979 | 8.877 | 8.869 | 7.818 | 8.406 | 5.846 | 5.429 | 19.356 | 18.366 |
| landsat | 4 | first | 22.263 | 8.384 | 9.723 | 8.600 | 10.593 | 5.473 | 5.519 | 19.725 | 15.434 |
| landsat | 4 | spread | 17.775 | 8.694 | 8.665 | 8.032 | 11.393 | 6.737 | 5.755 | 20.779 | 15.857 |
| landsat | 1 | all | 41.006 | 37.573 | 37.457 | 22.799 | 26.641 | 16.613 | 14.244 | 26.769 | 26.366 |
| landsat | 1 | last | 34.994 | 8.724 | 8.755 | 7.788 | 9.241 | 5.810 | 5.308 | 19.252 | 19.879 |
| landsat | 1 | first | 37.392 | 18.431 | 18.284 | 12.463 | 15.651 | 9.107 | 8.532 | 24.189 | 24.069 |
| landsat | 1 | spread | 37.130 | 18.882 | 18.960 | 13.279 | 16.881 | 9.469 | 8.994 | 24.036 | 23.795 |
| weather | 4 | all | 2.900 | 3.024 | 2.983 | 2.965 | 3.009 | 3.014 | 2.965 | 4.218 | 4.337 |
| weather | 4 | last | 1.637 | 1.592 | 1.608 | 1.599 | 1.590 | 1.644 | 1.651 | 1.812 | 1.815 |
| weather | 4 | first | 1.916 | 1.932 | 1.926 | 1.904 | 1.906 | 1.913 | 1.930 | 2.260 | 2.271 |
| weather | 4 | spread | 1.881 | 1.898 | 1.956 | 1.893 | 1.903 | 1.933 | 1.916 | 2.243 | 2.269 |
| weather | 1 | all | 3.124 | 3.395 | 3.383 | 3.352 | 3.367 | 3.322 | 3.358 | 5.141 | 5.062 |
| weather | 1 | last | 1.629 | 1.610 | 1.603 | 1.579 | 1.596 | 1.600 | 1.625 | 1.926 | 1.840 |
| weather | 1 | first | 1.990 | 1.990 | 1.974 | 1.973 | 1.978 | 1.958 | 1.974 | 2.751 | 2.856 |
| weather | 1 | spread | 1.989 | 1.981 | 1.996 | 1.988 | 1.962 | 1.975 | 1.976 | 2.841 | 2.756 |
| stack | 4 | all | 83.943 | 76.613 | 76.711 | 63.537 | 93.203 | 44.706 | 45.790 | 74.740 | 75.018 |
| stack | 4 | last | 12.422 | 9.944 | 9.739 | 8.925 | 12.348 | 6.517 | 6.342 | 93.743 | 92.135 |
| stack | 4 | first | 22.547 | 24.704 | 21.932 | 19.535 | 28.592 | 12.267 | 14.024 | 72.901 | 72.061 |
| stack | 4 | spread | 23.255 | 22.981 | 21.655 | 20.510 | 38.567 | 12.676 | 16.184 | 72.895 | 72.095 |
| stack | 1 | all | 252.513 | 213.383 | 212.864 | 190.524 | 240.704 | 115.715 | 110.927 | 194.617 | 194.117 |
| stack | 1 | last | 16.084 | 13.104 | 13.254 | 12.954 | 17.220 | 8.416 | 8.726 | 141.634 | 138.255 |
| stack | 1 | first | 57.910 | 46.839 | 46.900 | 41.060 | 52.586 | 25.640 | 25.214 | 158.524 | 153.815 |
| stack | 1 | spread | 58.115 | 46.943 | 46.930 | 43.066 | 59.953 | 26.195 | 27.285 | 158.783 | 154.142 |

## Preparation and retained size

The median covers three builds. Disk is the third build used by all the queries. Stored group refers to the inspected physical layout. It can differ from the build group. Each build is verified outside its construction clock.

| Raster | CPUs | Reader | Build ms | Disk MiB | Peak MiB | Width | Predictor | Payload | Stored group |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| worldpop_bel_20band.tif | 4 | default | 4,124.30 | 212.66 | 57.91 | 256 | none | band | 4 |
| worldpop_bel_20band.tif | 4 | band256 | 4,024.11 | 212.66 | 57.42 | 256 | none | band | 4 |
| worldpop_bel_20band.tif | 4 | band128 | 3,851.80 | 213.26 | 57.78 | 128 | none | band | 4 |
| worldpop_bel_20band.tif | 4 | band64 | 3,813.80 | 217.44 | 59.98 | 64 | none | band | 4 |
| worldpop_bel_20band.tif | 4 | delta256 | 3,649.58 | 181.91 | 56.47 | 256 | byte_delta_v1 | band | 4 |
| worldpop_bel_20band.tif | 4 | delta128 | 3,412.36 | 183.23 | 56.49 | 128 | byte_delta_v1 | band | 4 |
| worldpop_bel_20band.tif | 4 | row128 | 4,717.05 | 170.22 | 101.63 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| worldpop_bel_20band.tif | 4 | row64 | 4,726.33 | 175.07 | 109.71 | 64 | byte_delta_v1 | row_group_v1 | 20 |
| worldpop_bel_20band.tif | 1 | default | 7,724.38 | 212.66 | 64.17 | 256 | none | band | 4 |
| worldpop_bel_20band.tif | 1 | band256 | 7,750.50 | 212.66 | 64.18 | 256 | none | band | 4 |
| worldpop_bel_20band.tif | 1 | band128 | 7,454.17 | 213.26 | 65.25 | 128 | none | band | 4 |
| worldpop_bel_20band.tif | 1 | band64 | 6,590.79 | 217.44 | 68.59 | 64 | none | band | 4 |
| worldpop_bel_20band.tif | 1 | delta256 | 6,635.10 | 181.91 | 64.81 | 256 | byte_delta_v1 | band | 4 |
| worldpop_bel_20band.tif | 1 | delta128 | 6,258.65 | 183.23 | 65.43 | 128 | byte_delta_v1 | band | 4 |
| worldpop_bel_20band.tif | 1 | row128 | 7,704.24 | 170.22 | 106.39 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| worldpop_bel_20band.tif | 1 | row64 | 7,955.36 | 175.07 | 113.86 | 64 | byte_delta_v1 | row_group_v1 | 20 |
| landsat.tif | 4 | default | 222.12 | 10.65 | 58.49 | 256 | none | band | 4 |
| landsat.tif | 4 | band256 | 222.50 | 10.65 | 58.75 | 256 | none | band | 4 |
| landsat.tif | 4 | band128 | 208.66 | 10.68 | 58.04 | 128 | none | band | 4 |
| landsat.tif | 4 | band64 | 216.96 | 10.90 | 47.69 | 64 | none | band | 4 |
| landsat.tif | 4 | delta256 | 198.22 | 9.27 | 59.14 | 256 | byte_delta_v1 | band | 4 |
| landsat.tif | 4 | delta128 | 230.81 | 9.33 | 58.22 | 128 | byte_delta_v1 | band | 4 |
| landsat.tif | 4 | row128 | 269.95 | 9.82 | 44.24 | 128 | byte_delta_v1 | row_group_v1 | 4 |
| landsat.tif | 4 | row64 | 263.20 | 10.14 | 44.33 | 64 | byte_delta_v1 | row_group_v1 | 4 |
| landsat.tif | 1 | default | 407.45 | 10.65 | 53.84 | 256 | none | band | 4 |
| landsat.tif | 1 | band256 | 407.32 | 10.65 | 53.85 | 256 | none | band | 4 |
| landsat.tif | 1 | band128 | 363.72 | 10.68 | 55.43 | 128 | none | band | 4 |
| landsat.tif | 1 | band64 | 381.87 | 10.90 | 45.83 | 64 | none | band | 4 |
| landsat.tif | 1 | delta256 | 333.00 | 9.27 | 54.01 | 256 | byte_delta_v1 | band | 4 |
| landsat.tif | 1 | delta128 | 312.74 | 9.33 | 55.33 | 128 | byte_delta_v1 | band | 4 |
| landsat.tif | 1 | row128 | 380.23 | 9.82 | 41.68 | 128 | byte_delta_v1 | row_group_v1 | 4 |
| landsat.tif | 1 | row64 | 375.36 | 10.14 | 41.10 | 64 | byte_delta_v1 | row_group_v1 | 4 |
| temperature.tif | 4 | default | 113.06 | 0.07 | 30.43 | 256 | none | band | 4 |
| temperature.tif | 4 | band256 | 22.48 | 0.07 | 30.54 | 256 | none | band | 4 |
| temperature.tif | 4 | band128 | 35.04 | 0.07 | 30.54 | 128 | none | band | 4 |
| temperature.tif | 4 | band64 | 5.39 | 0.07 | 30.55 | 64 | none | band | 4 |
| temperature.tif | 4 | delta256 | 5.29 | 0.07 | 30.56 | 256 | byte_delta_v1 | band | 4 |
| temperature.tif | 4 | delta128 | 5.43 | 0.07 | 30.57 | 128 | byte_delta_v1 | band | 4 |
| temperature.tif | 4 | row128 | 5.59 | 0.07 | 30.21 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| temperature.tif | 4 | row64 | 5.55 | 0.07 | 30.20 | 64 | byte_delta_v1 | row_group_v1 | 20 |
| temperature.tif | 1 | default | 59.17 | 0.07 | 29.88 | 256 | none | band | 4 |
| temperature.tif | 1 | band256 | 5.84 | 0.07 | 29.88 | 256 | none | band | 4 |
| temperature.tif | 1 | band128 | 5.56 | 0.07 | 29.87 | 128 | none | band | 4 |
| temperature.tif | 1 | band64 | 5.58 | 0.07 | 29.88 | 64 | none | band | 4 |
| temperature.tif | 1 | delta256 | 5.38 | 0.07 | 29.88 | 256 | byte_delta_v1 | band | 4 |
| temperature.tif | 1 | delta128 | 5.40 | 0.07 | 29.88 | 128 | byte_delta_v1 | band | 4 |
| temperature.tif | 1 | row128 | 5.63 | 0.07 | 30.21 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| temperature.tif | 1 | row64 | 5.61 | 0.07 | 30.21 | 64 | byte_delta_v1 | row_group_v1 | 20 |
| stress.tif | 4 | default | 10,153.50 | 554.34 | 51.99 | 256 | none | band | 4 |
| stress.tif | 4 | band256 | 10,044.46 | 554.34 | 52.55 | 256 | none | band | 4 |
| stress.tif | 4 | band128 | 9,435.88 | 555.58 | 54.01 | 128 | none | band | 4 |
| stress.tif | 4 | band64 | 9,909.59 | 566.09 | 61.82 | 64 | none | band | 4 |
| stress.tif | 4 | delta256 | 8,818.51 | 478.93 | 52.34 | 256 | byte_delta_v1 | band | 4 |
| stress.tif | 4 | delta128 | 8,314.77 | 481.54 | 54.25 | 128 | byte_delta_v1 | band | 4 |
| stress.tif | 4 | row128 | 11,877.41 | 531.98 | 95.55 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| stress.tif | 4 | row64 | 12,520.19 | 544.55 | 97.47 | 64 | byte_delta_v1 | row_group_v1 | 20 |
| stress.tif | 1 | default | 20,241.12 | 554.34 | 64.54 | 256 | none | band | 4 |
| stress.tif | 1 | band256 | 20,202.92 | 554.34 | 64.57 | 256 | none | band | 4 |
| stress.tif | 1 | band128 | 17,576.38 | 555.58 | 67.29 | 128 | none | band | 4 |
| stress.tif | 1 | band64 | 18,035.53 | 566.09 | 74.62 | 64 | none | band | 4 |
| stress.tif | 1 | delta256 | 16,229.60 | 478.93 | 64.75 | 256 | byte_delta_v1 | band | 4 |
| stress.tif | 1 | delta128 | 14,698.65 | 481.54 | 67.29 | 128 | byte_delta_v1 | band | 4 |
| stress.tif | 1 | row128 | 20,615.73 | 531.98 | 104.86 | 128 | byte_delta_v1 | row_group_v1 | 20 |
| stress.tif | 1 | row64 | 21,067.82 | 544.55 | 116.24 | 64 | byte_delta_v1 | row_group_v1 | 20 |

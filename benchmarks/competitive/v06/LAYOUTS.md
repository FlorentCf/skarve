# Automatic SKV layout and its alternatives

[Every build](export/builds.csv) · [Per-selection cost and crossover](export/layouts.csv) · [All fallback signals](export/fallbacks.csv) · [Per-reader measurements](export/cells.csv) · [Cheapest intervals](WINDOWS.md) · [Cogzilla recheck](COLUMNS.md)

The default and explicit auto choices agree on the resolved layout. A new build and the third verified file are used for each setting. A build is charged once. All query and paid comparisons are within a selection, CPU budget and worker. The explicit choices are plain 64, 128 and 256, byte delta 128 and 256, and grouped row payloads with byte delta at 64 or 128. Grouped controls use all bands in a group. The old version uses its default. Each setting has three independent builds.

The first subset takes the leading bands. Spread requests a noncontiguous order. Exact one-based selections are in the data. A masked synthetic stack and the two NoData stacks test transfer outside the original grids. They have 647 × 389 cells and 28 features each. The requested projections were checked against independent answers.

## Conversion and storage

The table gives median construction ms, third-file bytes and the resolved predictor. Query CPU and I/O counts, peak RSS, physical reads, logical bytes and construction samples for every selection are in [layouts.csv](export/layouts.csv).

| Panel | Source | CPUs | Setting | Predictor | Build ms | Bytes | CPU ms | Peak MiB |
|---|---|---:|---|---|---:|---:|---:|---:|
| belgium | worldpop_bel_20band.tif | 1 | auto | byte_delta_v1 | 5109.646 | 190746549 | 4355.075 | 64.0 |
| belgium | worldpop_bel_20band.tif | 1 | band256 | none | 6187.672 | 222984976 | 5342.265 | 63.4 |
| belgium | worldpop_bel_20band.tif | 1 | rc-skv | none | 6260.417 | 222984976 | 5330.723 | 64.7 |
| belgium | worldpop_bel_20band.tif | 4 | auto | byte_delta_v1 | 2894.172 | 190746549 | 6202.690 | 56.0 |
| belgium | worldpop_bel_20band.tif | 4 | band256 | none | 3392.844 | 222984976 | 7264.037 | 56.2 |
| belgium | worldpop_bel_20band.tif | 4 | rc-skv | none | 3369.395 | 222984976 | 7222.381 | 57.0 |
| known | landsat.tif | 1 | auto | byte_delta_v1 | 361.564 | 9719727 | 358.705 | 53.3 |
| known | landsat.tif | 1 | band256 | none | 442.403 | 11164554 | 436.561 | 53.2 |
| known | landsat.tif | 1 | rc-skv | none | 440.290 | 11164554 | 436.717 | 53.5 |
| known | landsat.tif | 4 | auto | byte_delta_v1 | 212.676 | 9719727 | 501.587 | 58.4 |
| known | landsat.tif | 4 | band256 | none | 233.646 | 11164554 | 586.181 | 57.9 |
| known | landsat.tif | 4 | rc-skv | none | 238.458 | 11164554 | 586.837 | 58.3 |
| known | stress.tif | 1 | auto | byte_delta_v1 | 17107.102 | 502197498 | 16199.607 | 64.1 |
| known | stress.tif | 1 | band256 | none | 21503.402 | 581268913 | 20399.102 | 63.9 |
| known | stress.tif | 1 | rc-skv | none | 22118.122 | 581268913 | 21007.549 | 64.1 |
| known | stress.tif | 4 | auto | byte_delta_v1 | 8738.527 | 502197498 | 24882.519 | 51.6 |
| known | stress.tif | 4 | band256 | none | 10032.041 | 581268913 | 29359.160 | 51.5 |
| known | stress.tif | 4 | rc-skv | none | 10155.736 | 581268913 | 29885.138 | 51.7 |
| known | temperature.tif | 1 | auto | byte_delta_v1 | 6.421 | 77088 | 5.825 | 29.1 |
| known | temperature.tif | 1 | band256 | none | 6.421 | 75289 | 5.860 | 29.1 |
| known | temperature.tif | 1 | rc-skv | none | 6.494 | 75289 | 5.899 | 29.4 |
| known | temperature.tif | 4 | auto | byte_delta_v1 | 6.490 | 77088 | 7.140 | 29.8 |
| known | temperature.tif | 4 | band256 | none | 6.353 | 75289 | 6.863 | 29.7 |
| known | temperature.tif | 4 | rc-skv | none | 6.766 | 75289 | 7.080 | 29.9 |
| unseen | byte.tif | 1 | auto | none | 20.791 | 136565 | 19.964 | 33.9 |
| unseen | byte.tif | 1 | band256 | none | 19.984 | 136565 | 19.417 | 34.0 |
| unseen | byte.tif | 1 | rc-skv | none | 20.962 | 136565 | 20.082 | 34.2 |
| unseen | byte.tif | 4 | auto | none | 19.002 | 136565 | 29.624 | 36.9 |
| unseen | byte.tif | 4 | band256 | none | 18.831 | 136565 | 28.823 | 37.1 |
| unseen | byte.tif | 4 | rc-skv | none | 19.526 | 136565 | 30.692 | 37.8 |
| unseen | noise.tif | 1 | auto | byte_delta_v1 | 207.203 | 5697792 | 205.437 | 50.6 |
| unseen | noise.tif | 1 | band256 | none | 237.254 | 6147394 | 235.185 | 50.5 |
| unseen | noise.tif | 1 | rc-skv | none | 246.662 | 6147394 | 244.341 | 50.6 |
| unseen | noise.tif | 4 | auto | byte_delta_v1 | 119.412 | 5697792 | 281.547 | 55.4 |
| unseen | noise.tif | 4 | band256 | none | 129.996 | 6147394 | 313.133 | 54.6 |
| unseen | noise.tif | 4 | rc-skv | none | 138.548 | 6147394 | 324.859 | 54.9 |
| unseen | smooth.tif | 1 | auto | byte_delta_v1 | 41.795 | 158050 | 40.947 | 43.5 |
| unseen | smooth.tif | 1 | band256 | none | 39.503 | 300800 | 38.795 | 43.4 |
| unseen | smooth.tif | 1 | rc-skv | none | 40.934 | 300800 | 40.134 | 43.6 |
| unseen | smooth.tif | 4 | auto | byte_delta_v1 | 27.364 | 158050 | 75.225 | 41.8 |
| unseen | smooth.tif | 4 | band256 | none | 26.581 | 300800 | 69.589 | 41.2 |
| unseen | smooth.tif | 4 | rc-skv | none | 26.992 | 300800 | 71.475 | 40.8 |

## What would a single fallback change?

Each row takes the same preselected setting across the whole panel. Faster and slower refer to that setting relative to auto. The first count uses the paired 5% margin in either direction. The count in parentheses also clears its pointwise interval. Paid includes one conversion and one request on both sides. A conversion appears in many rows because the same raster serves multiple workloads or selections. The counts describe settings. They cannot be treated as independent trials.

The two matching recipes per case are the no-options default and the explicit 256-pixel choice with the same predictor. Their own build and query timings form a separate control for variation with identical resolved layouts. Only distinct choices enter the other rows. A 256-pixel alternative may therefore cover fewer than 24 settings or be absent.

| Panel | Choice | Settings | Query faster | Query slower | Paid faster | Paid slower |
|---|---|---:|---:|---:|---:|---:|
| belgium | band128 | 24 | 16 (16) | 5 (4) | 0 (0) | 24 (24) |
| belgium | band256 | 24 | 0 (0) | 22 (21) | 0 (0) | 24 (24) |
| belgium | band64 | 24 | 21 (21) | 2 (1) | 0 (0) | 12 (12) |
| belgium | delta128 | 24 | 19 (19) | 5 (2) | 0 (0) | 0 (0) |
| belgium | row128 | 24 | 0 (0) | 24 (24) | 0 (0) | 24 (24) |
| belgium | row64 | 24 | 5 (5) | 19 (19) | 0 (0) | 24 (24) |
| belgium | Auto aliases | 48 | 1 (0) | 0 (0) | 0 (0) | 0 (0) |
| known | band128 | 24 | 6 (4) | 4 (2) | 0 (0) | 8 (8) |
| known | band256 | 24 | 0 (0) | 16 (16) | 0 (0) | 16 (16) |
| known | band64 | 24 | 7 (7) | 5 (4) | 0 (0) | 13 (13) |
| known | delta128 | 24 | 16 (16) | 0 (0) | 15 (15) | 0 (0) |
| known | row128 | 24 | 0 (0) | 24 (24) | 0 (0) | 23 (22) |
| known | row64 | 24 | 2 (2) | 20 (20) | 0 (0) | 22 (21) |
| known | Auto aliases | 48 | 0 (0) | 0 (0) | 0 (0) | 0 (0) |
| unseen | band128 | 24 | 5 (3) | 15 (8) | 0 (0) | 23 (19) |
| unseen | band256 | 16 | 0 (0) | 8 (8) | 3 (1) | 8 (8) |
| unseen | band64 | 24 | 0 (0) | 24 (24) | 1 (1) | 16 (16) |
| unseen | delta128 | 24 | 10 (8) | 9 (3) | 1 (0) | 16 (16) |
| unseen | delta256 | 8 | 0 (0) | 1 (0) | 0 (0) | 0 (0) |
| unseen | row128 | 24 | 0 (0) | 24 (24) | 0 (0) | 24 (24) |
| unseen | row64 | 24 | 0 (0) | 24 (24) | 0 (0) | 24 (24) |
| unseen | Auto aliases | 48 | 6 (2) | 6 (2) | 0 (0) | 0 (0) |

## Query and payback by selection

First is the first integer query count where one auto conversion plus that many queries costs less than Direct at marginal medians. A dash in that column on an eligible row means no crossover. The observed and paired alternatives are preserved separately. Explicit fallbacks are shown only when the median control-to-auto ratio is below 20/21. They are ex post signals. A list of every qualifying setting is in [fallbacks.csv](export/fallbacks.csv).

### Belgium

| Case | CPUs | Selection | Direct ms | Auto ms | RC SKV ÷ auto | First | Query fallback | Paid fallback |
|---|---:|---|---:|---:|---:|---:|---|---|
| brussels_20_stores | 1 | all | 77.655 | 73.415 | 2.1752 | 1206 | delta128 0.7211 | — |
| brussels_20_stores | 1 | last | 12.082 | 11.541 | 2.0750 | 9451 | — | — |
| brussels_20_stores | 1 | first | 35.840 | 35.753 | 2.3414 | 58495 | delta128 0.5574 | — |
| brussels_20_stores | 1 | spread | 35.861 | 34.984 | 2.4010 | 5827 | delta128 0.5815 | — |
| brussels_20_stores | 4 | all | 52.235 | 45.155 | 2.2761 | 409 | band64 0.6174 | — |
| brussels_20_stores | 4 | last | 6.020 | 6.197 | 2.1017 | — | — | — |
| brussels_20_stores | 4 | first | 15.481 | 16.064 | 2.0978 | — | band64 0.8209 | — |
| brussels_20_stores | 4 | spread | 15.287 | 16.018 | 2.0860 | — | band64 0.8205 | — |
| brussels_20_thirty | 1 | all | 104.417 | 66.504 | 1.7847 | 135 | row64 0.4756 | — |
| brussels_20_thirty | 1 | last | 6.314 | 6.108 | 1.4174 | 24841 | delta128 0.6282 | — |
| brussels_20_thirty | 1 | first | 21.927 | 14.549 | 1.8771 | 693 | band64 0.5952 | — |
| brussels_20_thirty | 1 | spread | 21.578 | 14.702 | 1.8827 | 744 | delta128 0.5896 | — |
| brussels_20_thirty | 4 | all | 32.719 | 22.009 | 2.6231 | 271 | delta128 0.5524 | — |
| brussels_20_thirty | 4 | last | 2.977 | 3.201 | 2.7428 | — | delta128 0.7538 | — |
| brussels_20_thirty | 4 | first | 8.365 | 6.966 | 1.5904 | 2069 | band64 0.7191 | — |
| brussels_20_thirty | 4 | spread | 7.576 | 6.197 | 1.6330 | 2099 | band64 0.7571 | — |
| brussels_20_three | 1 | all | 38.693 | 23.683 | 1.7664 | 341 | band64 0.2426 | — |
| brussels_20_three | 1 | last | 2.849 | 2.751 | 1.4534 | 52538 | band64 0.4926 | — |
| brussels_20_three | 1 | first | 8.073 | 7.380 | 1.3103 | 7366 | band64 0.2839 | — |
| brussels_20_three | 1 | spread | 8.109 | 7.411 | 1.3163 | 7312 | band64 0.2871 | — |
| brussels_20_three | 4 | all | 14.289 | 8.902 | 2.7999 | 538 | band64 0.3684 | — |
| brussels_20_three | 4 | last | 1.834 | 1.575 | 2.4391 | 11184 | band64 0.8598 | — |
| brussels_20_three | 4 | first | 3.312 | 3.355 | 1.3087 | — | band64 0.4885 | — |
| brussels_20_three | 4 | spread | 3.384 | 3.185 | 1.3991 | 14576 | band64 0.4878 | — |

### Known

| Case | CPUs | Selection | Direct ms | Auto ms | RC SKV ÷ auto | First | Query fallback | Paid fallback |
|---|---:|---|---:|---:|---:|---:|---|---|
| landsat | 1 | all | 43.797 | 18.672 | 2.2087 | 15 | delta128 0.7400 | delta128 0.9316 |
| landsat | 1 | last | 37.089 | 7.550 | 1.7309 | 13 | delta128 0.7279 | delta128 0.9369 |
| landsat | 1 | first | 39.321 | 11.934 | 1.9458 | 14 | delta128 0.6777 | delta128 0.9329 |
| landsat | 1 | spread | 39.559 | 12.568 | 1.7063 | 14 | delta128 0.6496 | delta128 0.9315 |
| landsat | 4 | all | 18.161 | 9.525 | 1.7190 | 25 | delta128 0.7674 | delta128 0.9468 |
| landsat | 4 | last | 16.528 | 4.039 | 3.2883 | 18 | delta128 0.8310 | — |
| landsat | 4 | first | 17.408 | 6.096 | 2.1388 | 19 | delta128 0.8185 | delta128 0.9513 |
| landsat | 4 | spread | 17.142 | 6.234 | 2.3083 | 20 | delta128 0.8119 | delta128 0.9508 |
| stack | 1 | all | 224.509 | 93.632 | 2.8508 | 131 | delta128 0.6303 | delta128 0.9092 |
| stack | 1 | last | 15.390 | 9.734 | 2.0905 | 3025 | delta128 0.8013 | delta128 0.9106 |
| stack | 1 | first | 53.540 | 21.712 | 2.7747 | 538 | delta128 0.7158 | delta128 0.9104 |
| stack | 1 | spread | 53.637 | 21.135 | 2.8418 | 527 | delta128 0.7308 | delta128 0.9105 |
| stack | 4 | all | 80.888 | 36.791 | 2.7939 | 199 | delta128 0.6194 | delta128 0.9202 |
| stack | 4 | last | 6.754 | 5.252 | 2.8547 | 5818 | delta128 0.8894 | delta128 0.9215 |
| stack | 4 | first | 20.508 | 10.362 | 2.8668 | 862 | delta128 0.8478 | delta128 0.9214 |
| stack | 4 | spread | 20.063 | 10.102 | 2.8292 | 878 | delta128 0.8553 | delta128 0.9214 |
| weather | 1 | all | 3.361 | 3.630 | 1.5390 | — | — | — |
| weather | 1 | last | 1.406 | 1.402 | 1.5532 | 1615 | — | — |
| weather | 1 | first | 1.971 | 1.916 | 1.5824 | 118 | — | — |
| weather | 1 | spread | 1.886 | 1.909 | 1.5352 | — | — | — |
| weather | 4 | all | 3.040 | 3.108 | 1.4734 | — | — | — |
| weather | 4 | last | 1.547 | 1.488 | 1.4921 | 111 | — | — |
| weather | 4 | first | 1.660 | 1.804 | 1.4314 | — | — | — |
| weather | 4 | spread | 1.774 | 1.828 | 1.3573 | — | — | — |

### Unseen

| Case | CPUs | Selection | Direct ms | Auto ms | RC SKV ÷ auto | First | Query fallback | Paid fallback |
|---|---:|---|---:|---:|---:|---:|---|---|
| byte | 1 | all | 15.864 | 5.026 | 2.9102 | 2 | — | — |
| byte | 1 | last | 5.967 | 2.116 | 2.7312 | 6 | — | — |
| byte | 1 | first | 13.323 | 4.456 | 2.3968 | 3 | band128 0.9438 | — |
| byte | 1 | spread | 13.517 | 4.541 | 2.4472 | 3 | band128 0.9319 | — |
| byte | 4 | all | 10.414 | 3.761 | 2.8680 | 3 | — | — |
| byte | 4 | last | 4.176 | 1.926 | 3.0586 | 9 | — | — |
| byte | 4 | first | 8.751 | 3.511 | 2.4784 | 4 | — | — |
| byte | 4 | spread | 8.786 | 3.431 | 2.3944 | 4 | — | — |
| noise | 1 | all | 49.984 | 22.026 | 1.9612 | 8 | delta128 0.7792 | delta128 0.9488 |
| noise | 1 | last | 34.389 | 4.598 | 2.0257 | 7 | delta128 0.8558 | band64 0.9435 |
| noise | 1 | first | 43.664 | 12.444 | 1.9376 | 7 | delta128 0.8643 | — |
| noise | 1 | spread | 43.614 | 12.255 | 1.9456 | 7 | delta128 0.8631 | — |
| noise | 4 | all | 31.435 | 9.987 | 2.2157 | 6 | delta128 0.9485 | — |
| noise | 4 | last | 22.334 | 2.744 | 3.3950 | 7 | — | — |
| noise | 4 | first | 26.226 | 6.672 | 2.0363 | 7 | — | — |
| noise | 4 | spread | 27.003 | 6.983 | 1.8835 | 6 | delta128 0.9341 | — |
| smooth | 1 | all | 17.008 | 11.000 | 2.0746 | 7 | band128 0.8971 | — |
| smooth | 1 | last | 3.366 | 2.627 | 2.3423 | 57 | — | band256 0.9477 |
| smooth | 1 | first | 8.388 | 6.326 | 2.0302 | 21 | delta128 0.8497 | band256 0.9513 |
| smooth | 1 | spread | 8.445 | 6.319 | 2.0187 | 20 | band128 0.8671 | band256 0.9517 |
| smooth | 4 | all | 12.086 | 7.898 | 2.4038 | 7 | delta128 0.9033 | — |
| smooth | 4 | last | 2.924 | 2.175 | 2.8258 | 37 | — | — |
| smooth | 4 | first | 6.073 | 4.496 | 1.9701 | 18 | — | — |
| smooth | 4 | spread | 6.093 | 4.432 | 1.9569 | 17 | — | — |

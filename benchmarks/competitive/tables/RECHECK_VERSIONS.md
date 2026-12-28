# How did the direct GeoTIFF reader change? · `3071aa4`

[Report](../RECHECK.md) · [Paired summaries](../data/recheck/export/versions.csv) · [Every invocation](../data/recheck/public/versions/probes.json) · [Public worker 52344880922](https://github.com/FlorentCf/skarve/actions/runs/52344880922)

Both [original `63efb72`](https://github.com/FlorentCf/skarve/commit/63efb72361b9f4abd6b102a4292ac45da09c148b) and [replacement `3071aa4`](https://github.com/FlorentCf/skarve/commit/3071aa403975049a5a64cbc714c989d969875615) ran on the same Intel(R) Xeon(R) 6975P-C worker. Each revision has its own warm Python process. Each call reopens the same original files. The harness checks the loaded library, CPU affinity, released file handles and numeric answers. The main clock runs inside the process. Client time also includes the worker exchange.

Each row uses 13 randomized pairs after one warm-up per build. A ratio above 1 favors the replacement. Saved milliseconds are original minus replacement. Both use the median of within-round comparisons, which can differ from comparing the medians. Brackets give pointwise 95% sign intervals. These separate diagnostics carry no competitive verdict. A failed gate anywhere in a row excludes that comparison.

| Workload | CPUs | Original ms | New ms | Original / new | Saved ms | New faster | Same digest |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3 km radius | 4 | 20.28 | 9.45 | 2.157 [2.124, 2.240] | 10.902 [10.728, 11.370] | 13/13 | 13/13 |
| 30 km radius | 4 | 69.17 | 39.38 | 1.755 [1.733, 1.793] | 29.693 [29.279, 30.545] | 13/13 | 13/13 |
| 12 road catchments | 4 | 73.77 | 55.55 | 1.321 [1.301, 1.345] | 17.828 [16.922, 18.948] | 13/13 | 0/13 |
| 2,048 H3 cells | 4 | 111.68 | 62.97 | 1.817 [1.712, 1.871] | 50.344 [45.435, 52.267] | 13/13 | 0/13 |
| 416 reporting areas | 4 | 25.92 | 23.82 | 1.094 [1.081, 1.107] | 2.121 [1.951, 2.592] | 12/13 | 0/13 |
| 256 stores | 4 | 57.96 | 46.14 | 1.364 [1.207, 1.486] | 16.812 [10.121, 18.436] | 13/13 | 0/13 |
| 3 km radius | 1 | 19.62 | 9.05 | 2.168 [2.068, 2.219] | 10.569 [10.183, 11.030] | 13/13 | 13/13 |
| 30 km radius | 1 | 65.96 | 35.94 | 1.835 [1.799, 1.850] | 30.012 [28.912, 30.894] | 13/13 | 13/13 |
| 12 road catchments | 1 | 70.07 | 52.70 | 1.320 [1.314, 1.344] | 16.814 [16.414, 18.171] | 13/13 | 0/13 |
| 2,048 H3 cells | 1 | 97.39 | 116.26 | 0.838 [0.837, 0.849] | -18.447 [-18.973, -17.547] | 0/13 | 0/13 |
| 416 reporting areas | 1 | 40.31 | 37.70 | 1.081 [1.045, 1.114] | 3.040 [1.727, 4.132] | 13/13 | 0/13 |
| 256 stores | 1 | 90.97 | 77.93 | 1.155 [1.151, 1.170] | 12.206 [11.805, 13.248] | 13/13 | 0/13 |

Same digest counts measured pairs with identical answer hashes. A difference can occur within the numerical tolerance. See the raw gate results for each call. Status counts below include warm-ups.

## Does the order matter?

Split the same ratio by the first reader in a pair. The counts show the planned measured rounds in each order. Small subsets can be noisy.

| Workload | CPUs | Original first | Ratio | New first | Ratio | Original calls | New calls |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3 km radius | 4 | 6 | 2.138 | 7 | 2.195 | 14 ok | 14 ok |
| 30 km radius | 4 | 4 | 1.746 | 9 | 1.755 | 14 ok | 14 ok |
| 12 road catchments | 4 | 8 | 1.337 | 5 | 1.305 | 14 ok | 14 ok |
| 2,048 H3 cells | 4 | 7 | 1.831 | 6 | 1.759 | 14 ok | 14 ok |
| 416 reporting areas | 4 | 4 | 1.170 | 9 | 1.089 | 14 ok | 14 ok |
| 256 stores | 4 | 8 | 1.335 | 5 | 1.469 | 14 ok | 14 ok |
| 3 km radius | 1 | 6 | 2.113 | 7 | 2.207 | 14 ok | 14 ok |
| 30 km radius | 1 | 3 | 1.848 | 10 | 1.830 | 14 ok | 14 ok |
| 12 road catchments | 1 | 5 | 1.319 | 8 | 1.325 | 14 ok | 14 ok |
| 2,048 H3 cells | 1 | 7 | 0.837 | 6 | 0.845 | 14 ok | 14 ok |
| 416 reporting areas | 1 | 8 | 1.091 | 5 | 1.065 | 14 ok | 14 ok |
| 256 stores | 1 | 9 | 1.159 | 4 | 1.152 | 14 ok | 14 ok |

## Resource counters

In every column the original comes first, then the replacement. RSS gives the largest resident set observed in the measured rounds. Other figures are medians. Logical reads can include repeated access to cached data. A zero in physical reads is possible with a warm OS cache. A dash means no usable measurement.

| Workload | CPUs | Client ms | CPU ms | Peak RSS MiB | Logical MiB | Physical MiB |
| --- | --- | --- | --- | --- | --- | --- |
| 3 km radius | 4 | 20.82 / 9.90 | 20.50 / 9.70 | 56.91 / 33.22 | 2.77 / 2.77 | 0.00 / 0.00 |
| 30 km radius | 4 | 69.82 / 40.04 | 69.34 / 39.54 | 67.64 / 40.98 | 8.57 / 8.57 | 0.00 / 0.00 |
| 12 road catchments | 4 | 74.50 / 56.23 | 74.07 / 55.80 | 69.23 / 42.86 | 8.81 / 8.81 | 0.00 / 0.00 |
| 2,048 H3 cells | 4 | 113.80 / 65.05 | 402.05 / 146.84 | 112.96 / 78.50 | 37.61 / 13.52 | 0.00 / 0.00 |
| 416 reporting areas | 4 | 26.69 / 24.56 | 53.60 / 49.24 | 60.71 / 41.02 | 4.13 / 3.78 | 0.00 / 0.00 |
| 256 stores | 4 | 58.81 / 47.02 | 165.33 / 96.97 | 94.43 / 73.76 | 17.18 / 11.91 | 0.00 / 0.00 |
| 3 km radius | 1 | 20.05 / 9.45 | 19.59 / 9.04 | 56.65 / 36.60 | 2.77 / 2.77 | 0.00 / 0.00 |
| 30 km radius | 1 | 67.07 / 36.91 | 65.73 / 35.93 | 67.79 / 41.48 | 8.57 / 8.57 | 0.00 / 0.00 |
| 12 road catchments | 1 | 71.47 / 53.99 | 69.51 / 52.67 | 69.52 / 43.72 | 8.81 / 8.81 | 0.00 / 0.00 |
| 2,048 H3 cells | 1 | 100.55 / 119.87 | 97.38 / 116.17 | 81.30 / 60.12 | 10.89 / 10.89 | 0.00 / 0.00 |
| 416 reporting areas | 1 | 41.22 / 38.58 | 40.26 / 37.64 | 56.76 / 49.23 | 3.78 / 3.78 | 0.00 / 0.00 |
| 256 stores | 1 | 91.81 / 80.56 | 90.93 / 77.91 | 76.11 / 53.49 | 11.91 / 11.91 | 0.00 / 0.00 |

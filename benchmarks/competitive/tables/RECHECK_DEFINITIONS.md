# Separate definitions and discrete controls · `3071aa4`

[Report](../RECHECK.md) · [Settings and limitations](../DECISIONS.md) · [All configurations](../data/recheck/export/cells.csv) · [Paired records](../data/recheck/export/pairs.csv) · [Preprocessing](../data/recheck/export/costs.csv)

**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of **row time divided by the named target time** on matching rounds, with a pointwise 95% sign interval. Above one favors the named target. Selection among many settings invalidates a winner interpretation. Missing comparisons and incompatible definitions have no ratio. Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the [complete reasons](../data/recheck/export/cells.csv).

(P) indicates preparation. Its time is separate except in the whole-session experiment. The first cheaper call is estimated from build and query medians. Observed gives the first cumulative crossing of the measured sequence with the build charged once. An early crossing can be temporary. Savings at the end can be negative. Storage rent, upload charges, hardware changes and data invalidations are outside the model. CPU and memory are process observations where available. A subprocess or server can have its own high-water mark. Missing counters are unknown. MiB for a prepared object refers to its file or table size, or its working representation for an explicitly in-memory cache.

## Estimated coverage · [sampling](../data/recheck/public/methods/measured/sampling)

AMD EPYC 7763 64-Core Processor · Warm process, reopen files · [driver](https://github.com/FlorentCf/skarve/commit/22f6a7cd94ee3e8b49eaf38dafec8e8dbcde1cc8)

[Workflow 52344814237](https://github.com/FlorentCf/skarve/actions/runs/52344814237) · [Measured build and worker](../data/recheck/public/methods/receipt.json)

### three · 3 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 12.60 | — | 13.0 | 30.0 | 14.86 | ok |
| exact-feature | 12.91 | 1.026 [1.009, 1.044] | 12.9 | 97.6 | 84.18 | ok |
| gdal-feature | 13.04 | 1.037 [1.022, 1.048] | 13.0 | 97.2 | 80.06 | ok |
| terrio | 11.31 | 0.907 [0.889, 0.975] | 13.3 | 80.0 | 29.32 | ok |
| sample-center-4 | 13.85 | — | 13.9 | 210.3 | 179.58 | different definition · Approximate · subpixel centers 4×4 · up to 1 values outside the reference gate · max scaled error 0.000197 |
| sample-center-10 | 14.90 | — | 14.9 | 211.3 | 179.79 | different definition · Approximate · subpixel centers 10×10 · up to 1 values outside the reference gate · max scaled error 1.26e-05 |
| sample-regionmask | 39.37 | — | 39.4 | 253.1 | 191.51 | different definition · Approximate · regionmask 10×10 · up to 1 values outside the reference gate · max scaled error 1.26e-05 |
| sample-rio | 15.09 | — | 15.1 | 238.7 | 211.34 | different definition · Approximate · rio-tiler touched 10×10 · up to 1 values outside the reference gate · max scaled error 0.00245 |
| terra-latest-weights-grid | 40.12 | — | 40.0 | 254.8 | — | different definition · Approximate · terra weights · up to 1 values outside the reference gate · max scaled error 3.67e-05 |

### thirty · 30 km radius · 4 CPUs

WorldPop · Djibouti · 1 zone · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 50.52 | — | 51.0 | 40.8 | 14.86 | ok |
| exact-feature | 29.22 | 0.577 [0.559, 0.594] | 56.0 | 134.7 | 84.09 | ok |
| gdal-feature | 27.70 | 0.548 [0.539, 0.568] | 55.2 | 132.0 | 80.20 | ok |
| terrio | 29.98 | 0.598 [0.573, 0.698] | 41.8 | 110.3 | 29.22 | ok |
| sample-center-4 | 69.52 | — | 94.9 | 254.0 | 179.46 | different definition · Approximate · subpixel centers 4×4 · max scaled error 2.42e-07 |
| sample-center-10 | 184.77 | — | 210.8 | 321.0 | 179.59 | different definition · Approximate · subpixel centers 10×10 · max scaled error 1.72e-07 |
| sample-regionmask | 1,603.41 | — | 1,629.8 | 2,879.5 | 191.63 | different definition · Approximate · regionmask 10×10 · max scaled error 1.72e-07 |
| sample-rio | 182.88 | — | 210.1 | 347.9 | 211.32 | different definition · Approximate · rio-tiler touched 10×10 · up to 1 values outside the reference gate · max scaled error 3.12e-05 |
| terra-latest-weights-grid | 1,587.45 | — | 1,586.0 | 1,248.3 | — | different definition · Approximate · terra weights · max scaled error 1.5e-07 |

### drive · 12 modeled road catchments of 12 minutes · 4 CPUs

WorldPop · Djibouti · 12 zones · 1 band · Sum

| Setting | ms | vs Direct | CPU ms | Peak MiB | Setup MiB | Gate |
| --- | --- | --- | --- | --- | --- | --- |
| skarve | 74.84 | — | 75.3 | 42.4 | 14.77 | ok |
| exact-feature | 58.00 | 0.776 [0.770, 0.785] | 58.1 | 110.0 | 84.18 | ok |
| gdal-feature | 51.20 | 0.687 [0.681, 0.708] | 51.3 | 120.4 | 80.11 | ok |
| terrio | 49.79 | 0.666 [0.658, 0.694] | 79.5 | 119.2 | 28.39 | ok |
| sample-center-4 | 86.72 | — | 86.8 | 232.2 | 179.48 | different definition · Approximate · subpixel centers 4×4 · up to 12 values outside the reference gate · max scaled error 0.0011 |
| sample-center-10 | 150.88 | — | 151.0 | 241.5 | 179.60 | different definition · Approximate · subpixel centers 10×10 · up to 11 values outside the reference gate · max scaled error 0.000515 |
| sample-regionmask | 1,140.50 | — | 1,140.5 | 498.9 | 191.46 | different definition · Approximate · regionmask 10×10 · up to 11 values outside the reference gate · max scaled error 0.000517 |
| sample-rio | 155.22 | — | 155.3 | 268.7 | 211.29 | different definition · Approximate · rio-tiler touched 10×10 · up to 12 values outside the reference gate · max scaled error 0.0363 |
| terra-latest-weights-grid | 611.06 | — | 611.0 | 342.6 | — | different definition · Approximate · terra weights · up to 11 values outside the reference gate · max scaled error 0.000515 |

# Automatic SKV layouts on 6f90496

[Decision](README.md) · [Methods](METHODS.md) · [Public jobs](RUNS.md) · [Original layout study](../../../v06/LAYOUTS.md)

**The default selected the expected layout in all 72 settings.** Median per-setting query time changed by -23.09% against `c49fa75`. 50 paired speedups exceeded 1.05×. 6 paired slowdowns exceeded 5%. Across SKV and Direct, 4 previous-build losses and 0 same-layout losses cleared the 5% threshold again with simultaneous confidence on fresh processes.

## What was measured

Nine workloads on seven source rasters used four selections each and both one and four CPUs. Each setting ran eight readers for one discarded warm-up and 61 measured queries. Every answer passed the independent oracle and matched its archived digest across 35,712 calls and 16,319,392 result fields including warm-ups. The largest scaled error was 1.55e-15. Each verified SKV reader used the third of three builds. Conversion is outside the query clock.

Positive time changes mean **slower**. Percent change comes from the median paired ratio, reference / candidate. A ratio above 1 favors the candidate. A supported win requires the entire interval above 1.05. A supported loss requires it below 20/21. Equivalence requires the whole interval inside the margin. The remaining intervals are uncertain. The initial limits cover all 360 SKV comparisons together, and all 72 Direct comparisons separately. Summary rows overlap.

| Initial comparison | Settings | Median change | Over 5% slower | Exclude >5% slower | Win / equivalent / uncertain / loss |
| --- | ---: | ---: | ---: | ---: | --- |
| Default vs previous SKV | 72 | -23.09% | 6 | 65 | 47 / 10 / 11 / 4 |
| Direct vs previous Direct | 72 | -0.38% | 1 | 68 | 4 / 50 / 17 / 1 |
| Default vs its exact fixed recipe | 72 | +0.13% | 3 | 54 | 0 / 48 / 21 / 3 |
| Of those, default vs delta128 | 56 | +0.21% | 3 | 42 | 0 / 40 / 13 / 3 |
| Default vs explicit auto | 72 | +0.06% | 4 | 56 | 1 / 47 / 21 / 3 |
| Default vs delta128 on every grid | 72 | +0.19% | 6 | 51 | 2 / 45 / 19 / 6 |
| Default vs delta256 on every grid | 72 | -19.58% | 5 | 63 | 45 / 8 / 15 / 4 |
| Default vs band256 on every grid | 72 | -35.35% | 3 | 66 | 49 / 12 / 10 / 1 |

[Every SKV comparison](layouts.csv) · [Direct](direct.csv) · [Per-reader measurements](readers.csv)

## All nine workloads

Changes below compare new default SKV with previous auto SKV. Each cell gives the paired percentage change for **one CPU / four CPUs**. First uses the first four bands, or the first two for Landsat. Spread uses a noncontiguous selection in the order recorded in the CSV. Last uses the last band alone.

| Workload | Resolved | All | Last | First | Spread |
| --- | --- | ---: | ---: | ---: | ---: |
| Brussels 3 km | delta128 | -61.80% / -49.06% | -47.78% / -0.42% | -62.30% / -54.09% | -61.87% / -54.86% |
| Brussels 30 km | delta128 | -54.05% / -49.30% | -39.80% / -27.29% | -42.95% / -29.29% | -37.53% / -30.42% |
| Brussels stores | delta128 | -34.86% / -38.15% | +16.59% / +13.92% | -47.84% / +9.94% | -47.64% / +7.83% |
| Landsat | delta128 | -30.32% / -27.72% | -31.22% / -15.37% | -40.62% / -24.02% | -35.80% / -24.84% |
| Weather | delta256 | -0.42% / -1.17% | -0.33% / +6.23% | -0.96% / -0.72% | -1.34% / -0.18% |
| 20-band stack | delta128 | -38.41% / -39.12% | -23.38% / -19.80% | -30.39% / -27.44% | -33.28% / -22.61% |
| Byte | band256 | -0.83% / +0.79% | -1.05% / -3.62% | -2.15% / -5.28% | -1.29% / -2.17% |
| Smooth | delta128 | -34.47% / -25.65% | -11.49% / +1.42% | -29.67% / -18.23% | -29.19% / -20.11% |
| Noise | delta128 | -22.80% / -12.02% | -7.80% / +5.54% | -19.37% / -7.40% | -19.17% / -7.44% |

## Every slowdown above 5% and its repeat

All 25 first-pass signals were selected by the [published rule](FOLLOWUP.md), including uncertain estimates. On another public worker, each selection had 21 fresh pairs of processes with nine measured pairs per launch. Each launch has one vote. The new intervals control family error over all 25 signals. The initial result describes a single pair of long-lived processes. The two samples stay separate. A signal that disappears on repeat can still reflect genuine run-to-run variability.

Each time column shows **candidate / reference** marginal medians in milliseconds. Fresh times are medians of launch medians. Changes use within-pair timing ratios. The interval column uses the reference / candidate scale. The count is how many of the 21 launches were over 5% slower. The CSVs retain unrounded times, individual intervals and the order of every launch.

[Selected comparisons](signals.csv) · [Every launch](launches.csv) · [Belgian selection](signals-belgium.json) · [Known](signals-known.json) · [Unseen](signals-unseen.json)

### Compared with c49fa75

| Workload | Bands | CPUs | Reference | Initial ms | Change | Initial | Fresh ms | Change | Fresh limits | Over 5% | Fresh |
| --- | --- | ---: | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | --- |
| Brussels stores | last | 1 | Previous SKV | 18.940136 / 16.265176 | +16.59% | loss | 20.546866 / 17.666004 | +16.07% | 0.8538–0.8663 | 21/21 | loss |
| Brussels stores | first | 4 | Previous SKV | 23.110987 / 21.006372 | +9.94% | loss | 24.118830 / 22.305302 | +8.75% | 0.9101–0.9277 | 21/21 | loss |
| Brussels stores | last | 4 | Previous SKV | 8.755793 / 7.669143 | +13.92% | loss | 9.300857 / 8.028587 | +15.56% | 0.8554–0.8837 | 21/21 | loss |
| Brussels stores | spread | 4 | Previous SKV | 23.024537 / 21.294195 | +7.83% | loss | 24.171578 / 22.228071 | +8.88% | 0.9075–0.9291 | 21/21 | loss |
| Noise | spread | 1 | Previous Direct | 31.673222 / 29.673241 | +6.89% | loss | 30.254585 / 29.070070 | -0.29% | 0.9397–1.0138 | 8/21 | inconclusive |
| Noise | last | 4 | Previous SKV | 2.091101 / 1.967624 | +5.54% | inconclusive | 1.967899 / 1.928281 | +3.91% | 0.9245–1.0154 | 7/21 | inconclusive |
| Weather | last | 4 | Previous SKV | 0.998604 / 0.941515 | +6.23% | inconclusive | 1.017340 / 1.025678 | -0.08% | 0.9599–1.0547 | 3/21 | inconclusive |

### Compared with the same resolved layout on 6f90496

| Workload | Bands | CPUs | Reference | Initial ms | Change | Initial | Fresh ms | Change | Fresh limits | Over 5% | Fresh |
| --- | --- | ---: | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | --- |
| Brussels 30 km | first | 1 | delta128 | 10.989607 / 9.864010 | +11.12% | loss | 11.659816 / 11.523126 | -0.70% | 0.9322–1.1047 | 5/21 | inconclusive |
| Brussels 30 km | last | 1 | Explicit auto | 4.586201 / 4.247702 | +8.20% | loss | 4.411496 / 4.575278 | -3.25% | 0.9918–1.1466 | 3/21 | inconclusive |
| Brussels 30 km | last | 1 | delta128 | 4.586201 / 4.012225 | +14.29% | loss | 4.175548 / 4.313672 | -0.44% | 0.8964–1.1444 | 4/21 | inconclusive |
| Brussels 3 km | all | 1 | delta128 | 11.490346 / 10.118019 | +13.64% | loss | 12.236579 / 12.210039 | -0.03% | 0.9904–1.0079 | 0/21 | equivalent |
| Landsat | all | 1 | Explicit auto | 9.870907 / 8.660008 | +14.12% | loss | 9.313530 / 9.284262 | +0.20% | 0.9899–1.0050 | 1/21 | equivalent |
| Noise | all | 4 | Explicit auto | 7.304471 / 6.916471 | +5.10% | inconclusive | 6.667854 / 6.610307 | -0.42% | 0.9666–1.0322 | 2/21 | equivalent |
| 20-band stack | last | 1 | Explicit auto | 5.082555 / 4.567544 | +11.14% | loss | 4.897365 / 4.498399 | +0.62% | 0.8899–1.0135 | 10/21 | inconclusive |

### Compared with a different fixed layout on 6f90496

| Workload | Bands | CPUs | Reference | Initial ms | Change | Initial | Fresh ms | Change | Fresh limits | Over 5% | Fresh |
| --- | --- | ---: | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | --- |
| Brussels stores | last | 1 | band256 | 18.940136 / 17.293103 | +9.49% | loss | 20.331018 / 18.581397 | +9.00% | 0.9131–0.9241 | 21/21 | loss |
| Brussels stores | last | 1 | delta256 | 18.940136 / 16.155514 | +17.16% | loss | 20.670316 / 17.845632 | +16.38% | 0.8483–0.8756 | 21/21 | loss |
| Brussels stores | first | 4 | delta256 | 23.110987 / 21.357357 | +8.23% | loss | 24.329801 / 22.098289 | +9.37% | 0.8981–0.9231 | 21/21 | loss |
| Brussels stores | last | 4 | band256 | 8.755793 / 8.059604 | +8.81% | inconclusive | 9.129752 / 8.278301 | +10.19% | 0.8863–0.9243 | 21/21 | loss |
| Brussels stores | last | 4 | delta256 | 8.755793 / 7.583342 | +15.27% | loss | 9.410297 / 8.155365 | +14.45% | 0.8540–0.8931 | 21/21 | loss |
| Brussels stores | spread | 4 | delta256 | 23.024537 / 21.166039 | +8.75% | loss | 23.948738 / 22.343165 | +8.27% | 0.9113–0.9348 | 21/21 | loss |
| Byte | all | 1 | delta128 | 4.745731 / 4.050283 | +17.13% | loss | 4.624016 / 3.780683 | +22.48% | 0.8110–0.8428 | 21/21 | loss |
| Byte | first | 1 | delta128 | 3.822238 / 3.521528 | +8.90% | loss | 3.719597 / 3.281880 | +12.96% | 0.8767–0.8896 | 21/21 | loss |
| Byte | spread | 1 | delta128 | 3.878140 / 3.562392 | +8.82% | loss | 3.696094 / 3.278030 | +12.67% | 0.8831–0.8967 | 21/21 | loss |
| Smooth | last | 4 | band256 | 1.716236 / 1.583670 | +7.96% | inconclusive | 1.644903 / 1.501022 | +8.71% | 0.8748–0.9505 | 19/21 | loss |
| Smooth | last | 4 | delta256 | 1.716236 / 1.592957 | +7.58% | inconclusive | 1.636198 / 1.515838 | +8.25% | 0.8964–0.9652 | 17/21 | inconclusive |

### Does launch order change the comparison with c49fa75?

These descriptive splits use the first process launched, with 10 or 11 launches in each order. Measured requests within each launch used shuffled ordering. The decision still uses all 21 launches together.

| Workload | Bands | CPUs | Method | New launched first | Previous launched first | Overall |
| --- | --- | ---: | --- | ---: | ---: | ---: |
| Brussels stores | last | 1 | SKV | +16.00% | +16.31% | +16.07% |
| Brussels stores | first | 4 | SKV | +8.67% | +9.04% | +8.75% |
| Brussels stores | last | 4 | SKV | +15.56% | +15.60% | +15.56% |
| Brussels stores | spread | 4 | SKV | +9.63% | +7.86% | +8.88% |
| Noise | spread | 1 | Direct | -0.38% | -0.25% | -0.29% |
| Noise | last | 4 | SKV | +4.44% | +3.12% | +3.91% |
| Weather | last | 4 | SKV | -0.75% | +0.96% | -0.08% |

## Why the Brussels store result matters

These 256 areas share the same Belgian Float32 grid as the two single-polygon workloads. The new automatic layout is `delta128`. The previous default was `delta256`. Using the existing 61 rounds we compared a fixed `delta256` file on the new binary with the previous automatic file. This is an exploratory diagnostic, outside the decision rule. It uses a separate 72-comparison family. All three readers ran on the same VM.

| Bands | CPUs | Previous ms | Default ms | Fixed 256 ms | Default change | Fixed change | Fixed limits | Default / 256 CPU ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| all | 1 | 99.562610 | 64.921973 | 99.638487 | -34.86% | +0.10% | 0.9972–1.0004 | 64.874 / 99.597 |
| last | 1 | 16.265176 | 18.940136 | 16.155514 | +16.59% | -0.61% | 1.0014–1.0220 | 18.915 / 16.138 |
| first | 1 | 50.331415 | 26.243399 | 50.294038 | -47.84% | -0.09% | 0.9976–1.0042 | 26.208 / 50.263 |
| spread | 1 | 50.102666 | 26.269197 | 50.078511 | -47.64% | -0.10% | 0.9974–1.0048 | 26.239 / 50.053 |
| all | 4 | 62.486935 | 38.716273 | 62.423251 | -38.15% | -0.27% | 0.9928–1.0086 | 140.701 / 236.635 |
| last | 4 | 7.669143 | 8.755793 | 7.583342 | +13.92% | -1.67% | 0.9694–1.0656 | 28.853 / 24.632 |
| first | 4 | 21.006372 | 23.110987 | 21.357357 | +9.94% | +1.49% | 0.9786–0.9940 | 86.216 / 78.648 |
| spread | 4 | 21.294195 | 23.024537 | 21.166039 | +7.83% | -0.73% | 0.9985–1.0202 | 85.988 / 78.005 |

With all 20 bands, smaller chunks saved time at either CPU budget. For the last band alone, the 128-pixel files consumed more CPU at both budgets. On one CPU the median logical read counts were 2,853,026 bytes for default and 2,821,776 for `delta256`. More work per query fits the data. The measurements do not isolate decompression from per-chunk scheduling or geometry work.

All eight fixed-256 paired time changes are within 1.7% of the earlier default. Some intervals are wider. [Every fixed-edge control](edge256.csv) includes the rest of the grids. An application dominated by a few bands can request `chunk_edge=256` and `predictor="byte_delta_v1"` when compiling this grid. Changing the default back for everyone would sacrifice the all-band gains.

## Conversion and storage

Each build time is the median of three conversions, listed for **one CPU / four CPUs** in ms. Each size is for the verified file used by the reader. Both budgets produced the same size. A different build ID yields a different file hash even when layout, logical digest and byte length match.

| File | Pixels | Bands | Type | New layout | Previous ms | New ms | Previous bytes | New bytes | Size change |
| --- | ---: | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| worldpop_bel_20band.tif | 2796 × 2286 | 20 | float32 | delta128 | 6446.897 / 3445.970 | 6219.895 / 3439.187 | 190,746,549 | 192,126,066 | +0.72% |
| landsat.tif | 1128 × 1428 | 4 | uint16 | delta128 | 278.291 / 153.792 | 254.227 / 146.870 | 9,719,727 | 9,783,384 | +0.65% |
| temperature.tif | 53 × 25 | 20 | float32 | delta256 | 4.398 / 4.116 | 4.261 / 4.080 | 77,088 | 77,088 | +0.00% |
| stress.tif | 4096 × 4096 | 20 | uint16 | delta128 | 13573.429 / 6889.745 | 12089.093 / 6487.059 | 502,197,498 | 504,930,507 | +0.54% |
| byte.tif | 647 × 389 | 5 | uint8 | band256 | 15.279 / 14.146 | 15.438 / 14.166 | 136,565 | 136,565 | +0.00% |
| smooth.tif | 647 × 389 | 9 | int16 | delta128 | 33.993 / 19.612 | 34.904 / 21.642 | 158,050 | 240,951 | +52.45% |
| noise.tif | 647 × 389 | 7 | float32 | delta128 | 159.849 / 90.575 | 149.129 / 84.652 | 5,697,792 | 5,719,497 | +0.38% |

The smooth stack grew by more than half. The one-byte and weather files retained their size. The [build records](builds.csv) contain all recipes, including explicit `delta128`, `delta256` and `band256` with no predictor. The fixed recipes use band-planar storage, Deflate at level 3 and summaries.

The new rule chooses 128 when there are multiple bands, each sample exceeds one byte, and both dimensions exceed 256. Other cases retain 256. The automatic predictor uses byte delta for multi-byte samples in this Deflate study. [Cross-version checks](review060.py) also cover single-band inputs, 256/257 boundaries, masks, reversed bands and nondefault settings.

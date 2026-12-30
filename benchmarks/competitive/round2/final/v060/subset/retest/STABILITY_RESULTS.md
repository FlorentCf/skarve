# Did the initial layout failure repeat?

[Registration](STABILITY.md) · [Decision](README.md) · [Every contrast](stability.csv) · [Public receipts](stability-runs.json) · [Full loss ledger](LOSSES.md)

The byte spread query failed the first-pass layout check on one CPU. Neither additional worker reproduced the loss. The 21 fresh process pairs also showed equivalence. The original result still counts under the registered rule. These repeats give no reason to change the selector for this query.

## Same clock on two more public workers

Each row uses 61 matched rounds on one pair of persistent processes. The default comes first in the time, CPU and logical read columns. The right-hand timing is the named opponent. Both run the same engine when the opponent is a fixed layout. Positive changes mean slower.

| Query | Opponent | Worker | Default ms | Other ms | Time change | Limits | Result | CPU ms | Logical bytes |
|---|---|---|---|---|---|---|---|---|---|
| Byte · Spread · 1c · SKV | band256 | [52790386993](https://github.com/FlorentCf/skarve/actions/runs/52790386993) | 3.255283 | 2.932342 | +11.55% | +8.01% to +13.85% | loss | 3.22497 / 2.93626 | 274102 / 274102 |
| Byte · Spread · 1c · SKV | band256 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 3.254189 | 3.240863 | +0.47% | −1.14% to +1.83% | equivalent | 3.23606 / 3.23533 | 274102 / 274102 |
| Byte · Spread · 1c · SKV | band256 | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 5.034631 | 5.055553 | −0.31% | −1.49% to +0.69% | equivalent | 5.00929 / 5.04176 | 274102 / 274102 |

## Independently scheduled main repeat

The main repeat uses the median of nine paired ratios per launch on 21 process pairs. These intervals adjust for the full main selection. The purpose is to test sensitivity to process restarts.

| Query | Opponent | Worker | Default ms | Other ms | Change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Byte · Spread · 1c · SKV | band256 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.894756 | 2.877148 | −0.45% | −3.54% to +2.39% | equivalent |

## Diagnostic records

| Study | Worker | Measurement | Review | Processor | Win / equivalent / uncertain / loss |
|---|---|---|---|---|---|
| [layout-unseen](stability/a/layout-unseen) | A | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | [52796120694](https://github.com/FlorentCf/skarve/actions/runs/52796120694) | Intel(R) Xeon(R) 6975P-C | 46 / 41 / 47 / 10 |
| [layout-unseen](stability/b/layout-unseen) | B | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | [52796782603](https://github.com/FlorentCf/skarve/actions/runs/52796782603) | AMD EPYC 9V74 80-Core Processor | 45 / 52 / 38 / 9 |

## All other losses on the diagnostic workers

Each worker used the full 144 comparisons for its panel. The historical intervals adjust for 360 SKV or 72 Direct comparisons. All point estimates, including uncertain slowdowns, are in [the diagnostic ledger](stability.csv). These post-selection studies are separate from the main ledger.

| Query | Opponent | Worker | Default ms | Other ms | Time change | Limits | Result | CPU ms | Logical bytes |
|---|---|---|---|---|---|---|---|---|---|
| Smooth · All · 4c · SKV | delta128 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 5.027100 | 4.512262 | +10.80% | +6.82% to +14.89% | loss | 14.53535 / 12.79485 | 309760 / 386508 |
| Noise · All · 4c · SKV | delta128 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 8.332116 | 6.745900 | +23.00% | +18.51% to +25.88% | loss | 21.85885 / 20.67344 | 5857743 / 5822785 |
| Noise · First · 4c · SKV | delta128 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 5.146524 | 4.485562 | +15.90% | +7.35% to +19.63% | loss | 13.58454 / 12.71338 | 3426634 / 3413755 |
| Noise · Spread · 4c · SKV | delta128 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 5.212796 | 4.422046 | +17.40% | +12.31% to +23.23% | loss | 13.20427 / 12.80314 | 3426481 / 3413576 |
| Smooth · First · 1c · SKV | delta128 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 4.559484 | 4.115883 | +10.53% | +9.07% to +12.41% | loss | 4.53895 / 4.10664 | 241489 / 288590 |
| Smooth · Spread · 1c · SKV | delta128 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 4.527844 | 4.114461 | +10.00% | +8.75% to +11.91% | loss | 4.50523 / 4.09217 | 239864 / 287684 |
| Noise · All · 1c · SKV | delta128 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 15.803450 | 13.132354 | +20.42% | +18.77% to +22.33% | loss | 15.78338 / 13.13036 | 5857743 / 5822785 |
| Noise · Last · 1c · SKV | delta128 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 3.417017 | 3.138134 | +8.94% | +6.34% to +10.78% | loss | 3.39396 / 3.12733 | 994823 / 1003968 |
| Noise · First · 1c · SKV | delta128 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 9.362745 | 8.147276 | +15.33% | +14.09% to +16.60% | loss | 9.34520 / 8.13142 | 3426634 / 3413755 |
| Noise · Spread · 1c · SKV | delta128 | [52793887977](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 9.551628 | 8.095363 | +17.54% | +15.98% to +19.18% | loss | 9.55511 / 8.07086 | 3426481 / 3413576 |
| Noise · All · 4c · SKV | delta128 | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 12.202163 | 9.402122 | +27.97% | +24.11% to +34.23% | loss | 30.67335 / 28.17815 | 5857743 / 5822785 |
| Noise · First · 4c · SKV | delta128 | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 7.537075 | 6.366670 | +17.10% | +9.16% to +20.42% | loss | 19.14881 / 18.45853 | 3426634 / 3413755 |
| Noise · Spread · 4c · SKV | delta128 | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 7.466434 | 6.416594 | +15.87% | +10.57% to +20.38% | loss | 18.94742 / 18.11123 | 3426481 / 3413576 |
| Smooth · Last · 1c · SKV | delta128 | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 3.586569 | 3.272548 | +9.67% | +7.55% to +12.00% | loss | 3.54762 / 3.24483 | 198149 / 228827 |
| Smooth · First · 1c · SKV | delta128 | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 7.210004 | 5.958530 | +20.98% | +19.32% to +22.19% | loss | 7.18087 / 5.92455 | 241489 / 288590 |
| Smooth · Spread · 1c · SKV | delta128 | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 7.068516 | 5.967655 | +18.40% | +17.02% to +19.64% | loss | 7.06134 / 5.93726 | 239864 / 287684 |
| Noise · All · 1c · SKV | delta128 | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 23.116085 | 17.944487 | +29.00% | +28.30% to +29.59% | loss | 23.09695 / 17.91282 | 5857743 / 5822785 |
| Noise · Last · 1c · SKV | delta128 | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 5.187952 | 4.586571 | +13.32% | +10.69% to +14.93% | loss | 5.16055 / 4.57277 | 994823 / 1003968 |
| Noise · Spread · 1c · SKV | delta128 | [52793895971](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 14.459729 | 11.268112 | +28.34% | +27.42% to +29.03% | loss | 14.42628 / 11.24025 | 3426481 / 3413576 |

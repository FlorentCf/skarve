# First-pass layout checks

[Decision](README.md) · [Initial comparisons](layouts.csv) · [Fresh pairs](launches.csv) · [Previous diagnostics](../STABILITY_RESULTS.md)

Initial failures triggering the [diagnostic protocol](STABILITY.md) · 1. The registered first-pass decision cannot be reversed by later measurements. [Reader observations](READERS.md) · [Binary checks](BINARIES.md)

## Byte spread on one CPU

This query reads bands 5, 1, 4 and 2 from SKV files made by the same build. The new default and explicit band256 use 256-pixel chunks without a predictor. The previous long-lived reader pair showed +11.55%, followed by +0.47% and −0.31% in two supplementary studies. Its 21 fresh starts gave −0.45%. The new study retained this comparison in advance regardless of its initial timing.

| Processes | Default ms | Explicit ms | Paired change | Decision |
|---|---|---|---|---|
| One pair, 61 rounds | 4.624990 | 4.621914 | +0.13% | equivalent |
| 21 pairs, nine rounds each | 3.829463 | 3.781162 | +0.54% | equivalent |

The new simultaneous interval for the fresh process pairs is −1.50% to +2.89%. The original rules for matching explicit layouts and one-byte version checks are unchanged. [Protocol](STABILITY.md)

## First-pass checks requiring two more workers

Neither additional worker confirmed the initial loss at the simultaneous threshold. The original failures still count. Each study uses 61 pairs, with current results first in each column.

| Query | Opponent | Worker | Default ms | Other ms | Time change | Limits | Result | CPU ms | Logical bytes |
|---|---|---|---|---|---|---|---|---|---|
| Smooth · All · 1c · SKV | delta256 | [52810908784](https://github.com/FlorentCf/skarve/actions/runs/52810908784) | 12.782777 | 9.621620 | +32.90% | +31.64% to +34.04% | loss | 12.78728 / 9.59242 | 309760 / 309760 |
| Smooth · All · 1c · SKV | delta256 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 8.299677 | 8.291628 | −0.04% | −2.05% to +1.99% | equivalent | 8.26230 / 8.26331 | 309760 / 309760 |
| Smooth · All · 1c · SKV | delta256 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 9.330598 | 8.334643 | +13.14% | +0.97% to +14.80% | inconclusive | 9.33237 / 8.31708 | 309760 / 309760 |

## Independently scheduled main repeat

The main repeat uses the median of nine paired ratios per launch on 21 process pairs. These intervals adjust for the full main selection. The purpose is to test sensitivity to process restarts.

| Query | Opponent | Worker | Default ms | Other ms | Change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Smooth · All · 1c · SKV | delta256 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.004424 | 9.492456 | +0.37% | −1.86% to +19.19% | inconclusive |

## Diagnostic records

| Study | Worker | Measurement | Review | Processor | Win / equivalent / uncertain / loss |
|---|---|---|---|---|---|
| [layout-unseen](stability/a/layout-unseen) | A | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | [52815865419](https://github.com/FlorentCf/skarve/actions/runs/52815865419) | Intel(R) Xeon(R) 6975P-C | 43 / 35 / 55 / 11 |
| [layout-unseen](stability/b/layout-unseen) | B | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | [52815544511](https://github.com/FlorentCf/skarve/actions/runs/52815544511) | AMD EPYC 9V45 96-Core Processor | 45 / 28 / 56 / 15 |

**The companion CLI differed on both diagnostic workers.** The inherited check for three identical build outputs failed. [The separate receipt check](diagnostic_receipts.py) verifies both mapped libraries, every recorded reader mapping, the schedules and the actual CLI hashes. These are descriptive library measurements. They cannot overrule the initial failure. [Binary evidence](BINARIES.md) · [Reader timings](READERS.md)


## All other losses on the diagnostic workers

Each worker used the full 144 comparisons for its panel. The historical intervals adjust for 360 SKV or 72 Direct comparisons. All point estimates, including uncertain slowdowns, are in [the diagnostic ledger](stability.csv). These post-selection studies are separate from the main ledger.

| Query | Opponent | Worker | Default ms | Other ms | Time change | Limits | Result | CPU ms | Logical bytes |
|---|---|---|---|---|---|---|---|---|---|
| Noise · All · 4c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 8.445463 | 6.932561 | +19.38% | +14.98% to +25.10% | loss | 21.93185 / 20.52906 | 5857743 / 5822785 |
| Noise · First · 4c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 5.350820 | 4.587318 | +15.99% | +11.86% to +20.69% | loss | 13.66313 / 12.84837 | 3426634 / 3413755 |
| Noise · Spread · 4c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 5.235157 | 4.586235 | +13.01% | +8.29% to +16.73% | loss | 13.42793 / 13.17502 | 3426481 / 3413576 |
| Smooth · All · 1c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 8.299677 | 7.521735 | +11.22% | +7.33% to +13.11% | loss | 8.26230 / 7.52172 | 309760 / 386508 |
| Smooth · Last · 1c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 2.021300 | 1.889908 | +7.40% | +5.89% to +8.34% | loss | 2.01283 / 1.88003 | 198149 / 228827 |
| Smooth · First · 1c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 4.455761 | 3.961612 | +11.95% | +10.39% to +13.56% | loss | 4.43528 / 3.95370 | 241489 / 288590 |
| Smooth · Spread · 1c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 4.453935 | 4.025809 | +10.63% | +9.32% to +12.12% | loss | 4.44289 / 3.99826 | 239864 / 287684 |
| Noise · All · 1c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 15.281874 | 12.981487 | +17.78% | +16.69% to +19.57% | loss | 15.26279 / 12.97038 | 5857743 / 5822785 |
| Noise · Last · 1c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 3.316348 | 3.044337 | +8.18% | +6.34% to +10.10% | loss | 3.29101 / 3.02317 | 994823 / 1003968 |
| Noise · First · 1c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 9.318002 | 7.973535 | +16.62% | +15.42% to +17.68% | loss | 9.28145 / 7.96158 | 3426634 / 3413755 |
| Noise · Spread · 1c · SKV | delta128 | [52813637140](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 9.392429 | 8.057420 | +16.89% | +15.64% to +18.16% | loss | 9.36716 / 8.03589 | 3426481 / 3413576 |
| Smooth · All · 4c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 4.708915 | 4.155859 | +14.46% | +10.19% to +18.87% | loss | 12.65954 / 10.80509 | 309760 / 386508 |
| Smooth · Spread · 4c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 2.629864 | 2.359014 | +12.82% | +5.58% to +19.16% | loss | 6.43220 / 5.90760 | 239864 / 287684 |
| Noise · All · 4c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 7.388352 | 6.343023 | +18.13% | +10.17% to +25.63% | loss | 18.04743 / 17.08827 | 5857743 / 5822785 |
| Noise · First · 4c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 4.703407 | 4.074697 | +14.06% | +8.28% to +18.31% | loss | 11.40356 / 11.25687 | 3426634 / 3413755 |
| Byte · All · 1c · SKV | delta256 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 3.424254 | 2.866221 | +20.11% | +17.28% to +22.27% | loss | 3.39750 / 2.85032 | 296515 / 298841 |
| Byte · All · 1c · SKV | band256 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 3.424254 | 2.734482 | +26.01% | +23.46% to +28.14% | loss | 3.39750 / 2.71760 | 296515 / 296515 |
| Smooth · All · 1c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 9.330598 | 6.596507 | +42.24% | +25.14% to +44.46% | loss | 9.33237 / 6.56445 | 309760 / 386508 |
| Smooth · First · 1c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 4.523744 | 3.741854 | +20.66% | +17.88% to +23.35% | loss | 4.51603 / 3.73401 | 241489 / 288590 |
| Smooth · Spread · 1c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 4.488461 | 3.716105 | +21.42% | +18.12% to +23.39% | loss | 4.47785 / 3.70419 | 239864 / 287684 |
| Noise · All · 1c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 13.800471 | 10.723484 | +28.64% | +27.00% to +30.42% | loss | 13.78910 / 10.70362 | 5857743 / 5822785 |
| Noise · Last · 1c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 3.062628 | 2.750215 | +12.15% | +9.04% to +14.28% | loss | 3.04524 / 2.72482 | 994823 / 1003968 |
| Noise · First · 1c · SKV | auto | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 8.499843 | 6.615366 | +29.30% | +27.51% to +30.80% | loss | 8.49243 / 6.60830 | 3426634 / 3426634 |
| Noise · First · 1c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 8.499843 | 6.773965 | +25.74% | +24.05% to +27.62% | loss | 8.49243 / 6.76991 | 3426634 / 3413755 |
| Noise · Spread · 1c · SKV | auto | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 8.580335 | 6.681626 | +28.48% | +26.97% to +30.38% | loss | 8.58282 / 6.66125 | 3426481 / 3426481 |
| Noise · Spread · 1c · SKV | delta128 | [52813648151](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 8.580335 | 6.887346 | +24.89% | +23.78% to +26.68% | loss | 8.58282 / 6.86302 | 3426481 / 3413576 |

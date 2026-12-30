# Release comparisons on all nine stacks

[Decision](README.md) · [Targeted checks](TARGETS.md) · [Slowdowns](LOSSES.md) · [All first-pass readers](readers.csv) · [Fresh launches](launches.csv) · [Recipes](builds.csv)

The initial screen checked 35,712 queries over 16,319,392 output fields. It retained 252 SKV builds. Each setting has 61 measured rounds after warm-up. The main repeat covers 186 comparisons, including every initial median over 5% slower. Reported times are separate medians in milliseconds. Each change uses matched ratios from one worker. Negative means faster. Columns headed `rc-skv` and `rc-direct` use the approved `c49fa75` on that worker.

## Same method on the approved version

| Candidate path | Wins | Equivalent | Uncertain | Losses | 5% slowdown excluded | Median change across settings |
|---|---|---|---|---|---|---|
| Direct | 28 | 33 | 11 | 0 | 71/72 | −3.12% |
| Automatic SKV | 60 | 5 | 7 | 0 | 71/72 | −32.47% |

## Physical layouts

Build medians use all three conversions. Timings below use existing files. The 72 comparisons at a fixed 256-pixel edge are [separate diagnostics](edge256.csv). All forced choices, actual digests and sizes are in [builds.csv](builds.csv).

| File | Dimensions | Bands | CPU | Auto | 755a6a7 bytes | c49fa75 bytes | 755a6a7 build ms | c49fa75 build ms |
|---|---|---|---|---|---|---|---|---|
| worldpop_bel_20band.tif | 2796 × 2286 | 20 | 4 | delta128 | 192126066 | 190746549 | 3458.290 | 3697.977 |
| worldpop_bel_20band.tif | 2796 × 2286 | 20 | 1 | delta128 | 192126066 | 190746549 | 7125.994 | 7515.721 |
| landsat.tif | 1128 × 1428 | 4 | 4 | delta128 | 9783384 | 9719727 | 201.918 | 209.956 |
| temperature.tif | 53 × 25 | 20 | 4 | delta256 | 77088 | 77088 | 5.411 | 5.589 |
| stress.tif | 4096 × 4096 | 20 | 4 | delta128 | 504930507 | 502197498 | 8503.298 | 9000.212 |
| landsat.tif | 1128 × 1428 | 4 | 1 | delta128 | 9783384 | 9719727 | 319.061 | 348.457 |
| temperature.tif | 53 × 25 | 20 | 1 | delta256 | 77088 | 77088 | 5.586 | 5.125 |
| stress.tif | 4096 × 4096 | 20 | 1 | delta128 | 504930507 | 502197498 | 15253.566 | 17114.630 |
| byte.tif | 647 × 389 | 5 | 4 | band256 | 136565 | 136565 | 18.653 | 19.045 |
| smooth.tif | 647 × 389 | 9 | 4 | delta256 | 158050 | 158050 | 27.263 | 27.744 |
| noise.tif | 647 × 389 | 7 | 4 | delta256 | 5697792 | 5697792 | 117.821 | 117.892 |
| byte.tif | 647 × 389 | 5 | 1 | band256 | 136565 | 136565 | 21.338 | 21.354 |
| smooth.tif | 647 × 389 | 9 | 1 | delta256 | 158050 | 158050 | 44.480 | 44.602 |
| noise.tif | 647 × 389 | 7 | 1 | delta256 | 5697792 | 5697792 | 204.610 | 204.592 |

## Brussels

### Default SKV

| Query | Opponent | Worker | 755a6a7 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Brussels 3 km · All · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 5.070066 | 12.790340 | −60.60% | −61.42% to −59.88% | win |
| Brussels 3 km · Last · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 1.607899 | 1.826894 | −12.01% | −14.51% to −9.27% | win |
| Brussels 3 km · First · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 1.858060 | 4.430943 | −57.93% | −59.45% to −56.14% | win |
| Brussels 3 km · Spread · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 1.822766 | 4.479996 | −59.50% | −60.78% to −55.85% | win |
| Brussels 30 km · All · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 17.947773 | 39.340531 | −54.41% | −55.20% to −53.84% | win |
| Brussels 30 km · Last · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 2.705652 | 4.349344 | −38.03% | −40.12% to −35.79% | win |
| Brussels 30 km · First · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 5.766225 | 10.557285 | −45.64% | −46.81% to −43.87% | win |
| Brussels 30 km · Spread · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 5.662480 | 10.534939 | −46.51% | −47.99% to −45.08% | win |
| Brussels stores · All · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 36.006251 | 91.083601 | −60.57% | −61.03% to −60.11% | win |
| Brussels stores · Last · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 7.895627 | 10.619527 | −25.52% | −27.19% to −23.48% | win |
| Brussels stores · First · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 13.856478 | 30.097308 | −54.01% | −54.75% to −52.79% | win |
| Brussels stores · Spread · 4c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 13.865044 | 30.128884 | −54.12% | −55.03% to −52.58% | win |
| Brussels 3 km · All · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 11.100126 | 32.434026 | −65.69% | −65.91% to −65.44% | win |
| Brussels 3 km · Last · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 1.406357 | 2.904581 | −52.38% | −53.06% to −51.36% | win |
| Brussels 3 km · First · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 2.983593 | 9.070110 | −67.18% | −68.15% to −66.44% | win |
| Brussels 3 km · Spread · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 3.001969 | 9.140426 | −67.00% | −67.50% to −66.50% | win |
| Brussels 30 km · All · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 43.258216 | 99.269415 | −56.36% | −56.61% to −56.24% | win |
| Brussels 30 km · Last · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 4.388783 | 8.100057 | −45.45% | −46.77% to −44.37% | win |
| Brussels 30 km · First · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 10.850833 | 22.536063 | −51.76% | −52.53% to −51.25% | win |
| Brussels 30 km · Spread · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 10.904917 | 22.551838 | −51.72% | −52.23% to −51.50% | win |
| Brussels stores · All · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 75.841617 | 132.008187 | −42.88% | −43.30% to −42.45% | win |
| Brussels stores · Last · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 15.704005 | 21.950109 | −27.93% | −30.45% to −27.15% | win |
| Brussels stores · First · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 26.583023 | 68.346576 | −61.10% | −61.26% to −60.85% | win |
| Brussels stores · Spread · 1c · SKV | rc-skv | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 26.657881 | 68.257649 | −61.03% | −61.28% to −60.78% | win |

### Direct TIFF

| Query | Opponent | Worker | 755a6a7 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Brussels 3 km · All · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 17.960695 | 18.094664 | −0.72% | −2.35% to +0.98% | equivalent |
| Brussels 3 km · Last · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 1.851383 | 1.860988 | −2.99% | −5.46% to −0.26% | uncertain |
| Brussels 3 km · First · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 4.199818 | 4.278432 | −1.31% | −6.24% to +0.99% | uncertain |
| Brussels 3 km · Spread · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 4.222649 | 4.299342 | −1.91% | −4.01% to +2.08% | equivalent |
| Brussels 30 km · All · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 46.203246 | 47.441465 | −2.48% | −2.78% to −1.90% | equivalent |
| Brussels 30 km · Last · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 3.533254 | 3.653238 | −1.93% | −4.55% to +2.22% | equivalent |
| Brussels 30 km · First · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 10.501548 | 11.197018 | −5.49% | −6.20% to −4.53% | uncertain |
| Brussels 30 km · Spread · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 10.548527 | 11.212731 | −5.65% | −6.64% to −3.07% | uncertain |
| Brussels stores · All · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 31.728790 | 91.472104 | −65.34% | −65.60% to −65.12% | win |
| Brussels stores · Last · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 7.319251 | 10.372752 | −30.53% | −31.49% to −27.36% | win |
| Brussels stores · First · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 10.804171 | 28.281554 | −61.68% | −61.96% to −61.29% | win |
| Brussels stores · Spread · 4c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 10.806312 | 28.268819 | −61.65% | −62.14% to −61.17% | win |
| Brussels 3 km · All · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 50.629411 | 50.931471 | −0.65% | −1.05% to +1.58% | equivalent |
| Brussels 3 km · Last · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 3.124084 | 3.193654 | −2.63% | −3.24% to −1.35% | equivalent |
| Brussels 3 km · First · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 10.207302 | 10.445079 | −1.81% | −3.17% to −0.07% | equivalent |
| Brussels 3 km · Spread · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 10.217043 | 10.290026 | −1.52% | −3.12% to −0.08% | equivalent |
| Brussels 30 km · All · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 136.088187 | 137.444522 | −0.91% | −1.06% to −0.64% | equivalent |
| Brussels 30 km · Last · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 8.208226 | 8.346302 | −1.99% | −2.80% to −1.48% | equivalent |
| Brussels 30 km · First · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 29.010973 | 29.714364 | −2.34% | −2.56% to −2.02% | equivalent |
| Brussels 30 km · Spread · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 28.947454 | 29.672929 | −2.46% | −2.86% to −2.31% | equivalent |
| Brussels stores · All · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 77.478471 | 120.316928 | −35.49% | −35.63% to −35.26% | win |
| Brussels stores · Last · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 14.029734 | 21.720499 | −35.53% | −36.74% to −35.15% | win |
| Brussels stores · First · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 23.353601 | 66.639666 | −64.90% | −65.09% to −64.86% | win |
| Brussels stores · Spread · 1c · Direct | rc-direct | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 23.296669 | 66.519723 | −65.00% | −65.16% to −64.92% | win |


## Landsat, weather and stack

### Default SKV

| Query | Opponent | Worker | 755a6a7 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Landsat · All · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 4.198452 | 6.853249 | −39.49% | −40.14% to −37.50% | win |
| Landsat · Last · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 2.043616 | 2.743211 | −25.25% | −28.93% to −23.20% | win |
| Landsat · First · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 2.572585 | 4.299453 | −39.30% | −41.15% to −36.76% | win |
| Landsat · Spread · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 2.519547 | 4.440283 | −42.80% | −43.95% to −40.14% | win |
| Weather · All · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 1.703641 | 2.312131 | −25.39% | −28.80% to −22.33% | win |
| Weather · Last · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 0.979641 | 1.034839 | −5.41% | −10.24% to +2.15% | uncertain |
| Weather · First · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 1.139543 | 1.253228 | −10.34% | −15.27% to −6.75% | win |
| Weather · Spread · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 1.140870 | 1.264374 | −11.16% | −15.69% to −4.82% | win |
| 20-band stack · All · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 16.598916 | 29.311212 | −43.61% | −44.67% to −42.79% | win |
| 20-band stack · Last · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 2.514690 | 3.623902 | −29.77% | −32.37% to −28.28% | win |
| 20-band stack · First · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 5.104868 | 7.610836 | −33.68% | −35.08% to −31.71% | win |
| 20-band stack · Spread · 4c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 4.967213 | 7.514613 | −34.84% | −36.54% to −33.33% | win |
| Landsat · All · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 8.589389 | 13.219920 | −35.28% | −35.70% to −34.88% | win |
| Landsat · Last · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 3.217776 | 5.110674 | −37.39% | −38.51% to −36.52% | win |
| Landsat · First · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 4.828477 | 8.039302 | −40.44% | −40.85% to −39.80% | win |
| Landsat · Spread · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 4.952088 | 8.456027 | −41.18% | −41.77% to −40.87% | win |
| Weather · All · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 1.610344 | 2.432461 | −33.52% | −34.23% to −32.62% | win |
| Weather · Last · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 0.823367 | 0.863976 | −4.50% | −7.58% to −3.16% | uncertain |
| Weather · First · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 0.963788 | 1.268989 | −23.92% | −24.59% to −23.12% | win |
| Weather · Spread · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 0.967213 | 1.270856 | −24.03% | −24.92% to −22.35% | win |
| 20-band stack · All · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 41.400558 | 71.674842 | −42.18% | −42.60% to −41.73% | win |
| 20-band stack · Last · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 4.359011 | 6.534608 | −33.44% | −34.88% to −32.41% | win |
| 20-band stack · First · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 10.612496 | 15.903795 | −36.58% | −38.94% to −32.00% | win |
| 20-band stack · Spread · 1c · SKV | rc-skv | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 10.273975 | 15.478749 | −33.47% | −33.84% to −33.07% | win |

### Direct TIFF

| Query | Opponent | Worker | 755a6a7 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Landsat · All · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 13.924062 | 14.074473 | −0.62% | −1.85% to +1.70% | equivalent |
| Landsat · Last · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 12.258960 | 12.416820 | −0.92% | −2.77% to +1.56% | equivalent |
| Landsat · First · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 12.993577 | 12.980300 | +0.42% | −1.15% to +1.86% | equivalent |
| Landsat · Spread · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 12.890964 | 13.026408 | +0.00% | −3.01% to +3.18% | equivalent |
| Weather · All · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 1.766568 | 2.215050 | −19.67% | −23.40% to −15.40% | win |
| Weather · Last · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 0.985041 | 1.032173 | −4.03% | −7.31% to −1.81% | uncertain |
| Weather · First · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 1.140108 | 1.205738 | −6.30% | −13.20% to +1.24% | uncertain |
| Weather · Spread · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 1.146536 | 1.207170 | −5.95% | −14.47% to +1.08% | uncertain |
| 20-band stack · All · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 62.879369 | 65.009245 | −3.06% | −3.41% to −2.55% | equivalent |
| 20-band stack · Last · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 4.793368 | 4.794371 | −0.50% | −1.78% to +1.22% | equivalent |
| 20-band stack · First · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 15.226554 | 15.659373 | −2.07% | −3.57% to −1.57% | equivalent |
| 20-band stack · Spread · 4c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 15.132243 | 15.404284 | −1.87% | −3.06% to −0.78% | equivalent |
| Landsat · All · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 32.869428 | 33.105920 | −0.66% | −0.82% to −0.07% | equivalent |
| Landsat · Last · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 28.001397 | 28.284804 | −0.71% | −1.46% to −0.21% | equivalent |
| Landsat · First · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 29.782031 | 29.902737 | −0.50% | −1.06% to −0.29% | equivalent |
| Landsat · Spread · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 30.086657 | 30.292066 | −0.54% | −0.71% to −0.11% | equivalent |
| Weather · All · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 1.571284 | 2.318470 | −32.05% | −32.78% to −31.24% | win |
| Weather · Last · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 0.832003 | 0.858513 | −3.68% | −5.63% to −2.36% | uncertain |
| Weather · First · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 0.965798 | 1.237315 | −22.37% | −23.72% to −20.89% | win |
| Weather · Spread · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 0.968735 | 1.247003 | −22.41% | −23.92% to −21.44% | win |
| 20-band stack · All · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 180.503107 | 180.885230 | −0.23% | −0.30% to −0.14% | equivalent |
| 20-band stack · Last · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 10.788791 | 10.899904 | −1.21% | −1.61% to −0.94% | equivalent |
| 20-band stack · First · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 41.174070 | 41.287594 | −0.30% | −0.76% to −0.13% | equivalent |
| 20-band stack · Spread · 1c · Direct | rc-direct | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 40.839043 | 41.019883 | −0.35% | −0.58% to −0.19% | equivalent |


## Byte, smooth and noise

### Default SKV

| Query | Opponent | Worker | 755a6a7 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Byte · All · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.754197 | 3.891961 | −28.78% | −32.85% to −24.60% | win |
| Byte · Last · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 1.505175 | 1.551695 | −1.28% | −7.65% to +1.52% | uncertain |
| Byte · First · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.562338 | 3.309496 | −23.54% | −26.87% to −18.61% | win |
| Byte · Spread · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.578964 | 3.328703 | −22.66% | −26.87% to −20.01% | win |
| Smooth · All · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.732038 | 7.468153 | −23.08% | −25.35% to −19.78% | win |
| Smooth · Last · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 1.664702 | 1.682519 | −0.63% | −8.16% to +8.41% | uncertain |
| Smooth · First · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.373099 | 4.029710 | −16.82% | −21.00% to −14.73% | win |
| Smooth · Spread · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.420866 | 4.035989 | −16.26% | −19.50% to −14.42% | win |
| Noise · All · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.391730 | 9.260213 | +1.70% | −3.63% to +3.73% | equivalent |
| Noise · Last · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.142579 | 2.089570 | −0.29% | −4.77% to +2.70% | uncertain |
| Noise · First · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.874128 | 5.914225 | −1.52% | −5.70% to +2.20% | uncertain |
| Noise · Spread · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.905172 | 5.907171 | −2.15% | −4.50% to +3.44% | equivalent |
| Byte · All · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 4.172460 | 6.011056 | −31.49% | −38.41% to −26.49% | win |
| Byte · Last · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.115007 | 2.086975 | +1.23% | −1.46% to +3.86% | equivalent |
| Byte · First · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.797946 | 4.723795 | −19.93% | −20.88% to −18.52% | win |
| Byte · Spread · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.921649 | 4.719761 | −18.93% | −20.47% to −16.13% | win |
| Smooth · All · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.821714 | 12.289619 | −18.21% | −32.37% to −15.81% | win |
| Smooth · Last · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.622277 | 2.557572 | +1.51% | −1.02% to +4.23% | equivalent |
| Smooth · First · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.400638 | 6.427213 | −16.10% | −17.08% to −14.65% | win |
| Smooth · Spread · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.422258 | 6.422246 | −16.14% | −16.88% to −14.34% | win |
| Noise · All · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 18.202936 | 19.504170 | −7.33% | −8.01% to −6.63% | win |
| Noise · Last · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.970882 | 3.893079 | +1.35% | −1.39% to +3.11% | equivalent |
| Noise · First · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.797688 | 11.791209 | −6.38% | −23.76% to −4.83% | win |
| Noise · Spread · 1c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.733775 | 11.779557 | −5.91% | −25.20% to +2.82% | uncertain |

### Direct TIFF

| Query | Opponent | Worker | 755a6a7 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Byte · All · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.449972 | 6.908786 | −50.17% | −51.32% to −48.12% | win |
| Byte · Last · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.530462 | 3.193249 | −19.92% | −26.08% to −17.23% | win |
| Byte · First · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.276915 | 5.945182 | −44.52% | −47.07% to −43.16% | win |
| Byte · Spread · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.275191 | 5.933984 | −44.23% | −45.65% to −42.78% | win |
| Smooth · All · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 8.256191 | 8.530386 | −3.38% | −7.02% to −1.71% | uncertain |
| Smooth · Last · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.336913 | 2.333100 | +0.32% | −3.20% to +5.66% | uncertain |
| Smooth · First · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 4.599212 | 4.695523 | −1.68% | −4.76% to +1.70% | equivalent |
| Smooth · Spread · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 4.611428 | 4.767320 | −3.18% | −4.82% to −1.13% | uncertain |
| Noise · All · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.703555 | 20.648794 | −28.96% | −29.61% to −28.16% | win |
| Noise · Last · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.161431 | 16.121581 | −12.16% | −13.99% to −11.04% | win |
| Noise · First · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.094065 | 17.107880 | −17.77% | −19.26% to −17.01% | win |
| Noise · Spread · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.066009 | 17.126289 | −18.31% | −19.51% to −16.78% | win |
| Byte · All · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.412353 | 11.988207 | −55.05% | −56.34% to −53.53% | win |
| Byte · Last · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.600444 | 4.882688 | −26.03% | −27.01% to −25.13% | win |
| Byte · First · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 4.910782 | 10.171530 | −52.05% | −52.87% to −50.56% | win |
| Byte · Spread · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 4.947445 | 10.174275 | −51.52% | −52.42% to −50.37% | win |
| Smooth · All · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.078127 | 14.003626 | +0.13% | −0.45% to +1.73% | equivalent |
| Smooth · Last · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.154965 | 3.087948 | +2.09% | +0.12% to +3.52% | equivalent |
| Smooth · First · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 7.248365 | 7.192432 | +0.44% | −0.27% to +1.28% | equivalent |
| Smooth · Spread · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 7.161460 | 7.143683 | +0.41% | −0.35% to +1.02% | equivalent |
| Noise · All · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 24.618302 | 36.169764 | −31.86% | −32.10% to −31.42% | win |
| Noise · Last · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 26.402700 | 28.009429 | −5.70% | −6.05% to −5.35% | win |
| Noise · First · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 27.342685 | 30.138895 | −18.44% | −19.73% to −8.83% | win |
| Noise · Spread · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 27.288614 | 30.204702 | −10.53% | −20.32% to −8.99% | win |

## Other storage comparisons

[All 360 SKV comparisons](layouts.csv) · [Direct](direct.csv) · [Main repeats](signals.csv) · [Resolved recipe comparisons](ledger.csv)

| Query | Opponent | Worker | 755a6a7 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Brussels stores · All · 4c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 36.053726 | 32.651852 | +10.04% | +8.27% to +11.71% | loss |
| Brussels stores · Last · 4c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 7.820025 | 7.516462 | +3.71% | +2.34% to +6.21% | uncertain |
| Brussels stores · Last · 4c · SKV | band256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 7.838837 | 8.105583 | −3.33% | −6.04% to −2.20% | uncertain |
| Brussels stores · First · 4c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 13.807487 | 12.072997 | +14.58% | +11.58% to +16.38% | loss |
| Brussels stores · Spread · 4c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 13.793644 | 12.028646 | +14.53% | +12.16% to +15.33% | loss |
| Brussels 3 km · All · 1c · SKV | delta128 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 10.948646 | 10.976367 | +0.08% | −0.42% to +0.44% | equivalent |
| Brussels 30 km · Last · 1c · SKV | auto | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 4.232883 | 4.236756 | −0.03% | −1.33% to +1.09% | equivalent |
| Brussels 30 km · Last · 1c · SKV | delta128 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 4.267687 | 4.239466 | +0.46% | −0.81% to +1.80% | equivalent |
| Brussels 30 km · First · 1c · SKV | delta128 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 10.676152 | 10.590507 | +0.25% | −2.44% to +2.45% | equivalent |
| Brussels stores · All · 1c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 75.879782 | 70.872356 | +6.92% | +5.39% to +7.84% | loss |
| Brussels stores · Last · 1c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 15.419680 | 15.014794 | +3.18% | +1.57% to +3.71% | equivalent |
| Brussels stores · Last · 1c · SKV | band256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 15.453630 | 17.013912 | −9.09% | −10.26% to −7.53% | win |
| Brussels stores · First · 1c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 26.405348 | 25.305006 | +4.33% | +2.47% to +4.77% | equivalent |
| Brussels stores · Spread · 1c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 26.388408 | 25.240421 | +4.40% | +3.50% to +5.49% | uncertain |
| Landsat · All · 1c · SKV | auto | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 8.554754 | 8.569495 | −0.09% | −0.51% to +0.58% | equivalent |
| 20-band stack · Last · 1c · SKV | auto | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 4.325800 | 4.311191 | +0.20% | −1.13% to +1.71% | equivalent |
| 20-band stack · First · 1c · SKV | auto | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 10.572170 | 9.663129 | +5.81% | −4.20% to +11.19% | uncertain |
| Smooth · All · 4c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.694481 | 5.350901 | +5.52% | +0.58% to +11.38% | uncertain |
| Smooth · All · 4c · SKV | delta256 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.828612 | 5.818548 | −0.65% | −4.38% to +5.33% | uncertain |
| Smooth · Last · 4c · SKV | delta256 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 1.621418 | 1.643181 | +0.47% | −6.20% to +7.26% | uncertain |
| Smooth · Last · 4c · SKV | band256 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 1.655154 | 1.638815 | −0.21% | −7.24% to +10.87% | uncertain |
| Smooth · First · 4c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.295194 | 3.104241 | +7.34% | +0.59% to +9.97% | uncertain |
| Noise · All · 4c · SKV | auto | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.368725 | 9.421263 | −0.46% | −5.64% to +3.10% | uncertain |
| Noise · All · 4c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.299451 | 7.602396 | +20.76% | +14.06% to +25.09% | loss |
| Noise · First · 4c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.777457 | 4.913625 | +17.31% | +11.67% to +20.21% | loss |
| Noise · Spread · 4c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.839305 | 5.021185 | +14.07% | +9.79% to +19.80% | loss |
| Byte · All · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.554133 | 4.229254 | −16.85% | −17.88% to +0.74% | uncertain |
| Byte · First · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.793900 | 3.741462 | +0.78% | −0.72% to +2.46% | equivalent |
| Byte · Spread · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.866385 | 3.750307 | +0.78% | −0.79% to +4.11% | equivalent |
| Byte · Spread · 1c · SKV | band256 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.829463 | 3.781162 | +0.54% | −1.50% to +2.89% | equivalent |
| Smooth · All · 1c · SKV | auto | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.997022 | 10.001609 | +0.24% | −1.59% to +3.47% | equivalent |
| Smooth · All · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.982712 | 8.064266 | +22.68% | +16.38% to +26.18% | loss |
| Smooth · All · 1c · SKV | delta256 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.004424 | 9.492456 | +0.37% | −1.86% to +19.19% | uncertain |
| Smooth · All · 1c · SKV | band256 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.990122 | 9.479558 | +0.02% | −12.22% to +22.56% | uncertain |
| Smooth · Last · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.629528 | 2.408171 | +9.11% | +6.91% to +11.12% | loss |
| Smooth · First · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.327878 | 4.466605 | +18.56% | +15.55% to +20.32% | loss |
| Smooth · Spread · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.409579 | 4.533525 | +19.27% | +18.33% to +20.07% | loss |
| Noise · All · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 18.168427 | 13.810902 | +31.67% | +30.33% to +32.51% | loss |
| Noise · Last · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.919417 | 3.421575 | +14.44% | +11.05% to +16.16% | loss |
| Noise · First · 1c · SKV | auto | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 11.047616 | 11.001157 | +0.23% | −19.59% to +26.62% | uncertain |
| Noise · First · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.830174 | 8.605958 | +27.67% | +3.22% to +28.94% | uncertain |
| Noise · Spread · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.590730 | 8.548230 | +20.50% | +1.74% to +28.02% | uncertain |

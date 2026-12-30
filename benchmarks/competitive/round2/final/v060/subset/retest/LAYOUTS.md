# Release comparisons on all nine stacks

[Decision](README.md) · [Targeted checks](TARGETS.md) · [Slowdowns](LOSSES.md) · [All first-pass readers](readers.csv) · [Fresh launches](launches.csv) · [Recipes](builds.csv)

The initial screen checked 35,712 queries over 16,319,392 output fields. It retained 252 SKV builds. Each setting has 61 measured rounds after warm-up. The main repeat covers 178 comparisons, including every initial median over 5% slower. Reported times are separate medians in milliseconds. Each change uses matched ratios from one worker. Negative means faster. Columns headed `rc-skv` and `rc-direct` use the approved `c49fa75` on that worker.

## Same method on the approved version

| Candidate path | Wins | Equivalent | Uncertain | Losses | 5% slowdown excluded | Median change across settings |
|---|---|---|---|---|---|---|
| Direct | 28 | 30 | 14 | 0 | 70/72 | −3.08% |
| Automatic SKV | 59 | 4 | 9 | 0 | 69/72 | −29.51% |

## Physical layouts

Build medians use all three conversions. Timings below use existing files. The 72 comparisons at a fixed 256-pixel edge are [separate diagnostics](edge256.csv). All forced choices, actual digests and sizes are in [builds.csv](builds.csv).

| File | Dimensions | Bands | CPU | Auto | 8a91b07 bytes | c49fa75 bytes | 8a91b07 build ms | c49fa75 build ms |
|---|---|---|---|---|---|---|---|---|
| worldpop_bel_20band.tif | 2796 × 2286 | 20 | 4 | delta128 | 192126066 | 190746549 | 2327.741 | 2511.752 |
| worldpop_bel_20band.tif | 2796 × 2286 | 20 | 1 | delta128 | 192126066 | 190746549 | 4984.179 | 5313.346 |
| landsat.tif | 1128 × 1428 | 4 | 4 | delta128 | 9783384 | 9719727 | 154.361 | 161.402 |
| temperature.tif | 53 × 25 | 20 | 4 | delta256 | 77088 | 77088 | 4.858 | 4.973 |
| stress.tif | 4096 × 4096 | 20 | 4 | delta128 | 504930507 | 502197498 | 6974.373 | 7261.723 |
| landsat.tif | 1128 × 1428 | 4 | 1 | delta128 | 9783384 | 9719727 | 247.121 | 268.092 |
| temperature.tif | 53 × 25 | 20 | 1 | delta256 | 77088 | 77088 | 4.920 | 5.062 |
| stress.tif | 4096 × 4096 | 20 | 1 | delta128 | 504930507 | 502197498 | 12286.999 | 13289.441 |
| byte.tif | 647 × 389 | 5 | 4 | band256 | 136565 | 136565 | 14.124 | 14.276 |
| smooth.tif | 647 × 389 | 9 | 4 | delta256 | 158050 | 158050 | 19.318 | 19.614 |
| noise.tif | 647 × 389 | 7 | 4 | delta256 | 5697792 | 5697792 | 90.008 | 91.360 |
| byte.tif | 647 × 389 | 5 | 1 | band256 | 136565 | 136565 | 15.832 | 16.114 |
| smooth.tif | 647 × 389 | 9 | 1 | delta256 | 158050 | 158050 | 31.419 | 33.785 |
| noise.tif | 647 × 389 | 7 | 1 | delta256 | 5697792 | 5697792 | 161.162 | 161.620 |

## Brussels

### Default SKV

| Query | Opponent | Worker | 8a91b07 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Brussels 3 km · All · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 3.925961 | 9.575744 | −59.32% | −60.31% to −57.96% | win |
| Brussels 3 km · Last · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 1.380349 | 1.531953 | −10.57% | −14.38% to −6.42% | win |
| Brussels 3 km · First · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 1.474515 | 3.335256 | −55.97% | −58.73% to −54.28% | win |
| Brussels 3 km · Spread · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 1.486978 | 3.400308 | −56.52% | −58.13% to −52.99% | win |
| Brussels 30 km · All · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 14.084375 | 29.465925 | −52.07% | −52.65% to −51.35% | win |
| Brussels 30 km · Last · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 2.101151 | 3.112013 | −32.79% | −35.20% to −31.96% | win |
| Brussels 30 km · First · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 4.405426 | 7.503821 | −41.20% | −42.31% to −40.10% | win |
| Brussels 30 km · Spread · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 4.367310 | 7.472330 | −42.42% | −43.58% to −41.03% | win |
| Brussels stores · All · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 24.999187 | 57.109267 | −56.39% | −56.70% to −55.99% | win |
| Brussels stores · Last · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 4.998293 | 6.699489 | −24.37% | −26.25% to −23.56% | win |
| Brussels stores · First · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 9.257701 | 18.102987 | −48.58% | −49.28% to −48.35% | win |
| Brussels stores · Spread · 4c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 9.347443 | 18.218349 | −48.69% | −49.31% to −47.57% | win |
| Brussels 3 km · All · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 8.895772 | 26.236440 | −66.00% | −66.32% to −65.35% | win |
| Brussels 3 km · Last · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 1.102371 | 2.352622 | −53.39% | −53.84% to −52.59% | win |
| Brussels 3 km · First · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 2.356846 | 7.065801 | −66.86% | −67.25% to −66.71% | win |
| Brussels 3 km · Spread · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 2.367312 | 7.134597 | −66.66% | −67.11% to −66.47% | win |
| Brussels 30 km · All · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 36.368177 | 80.723964 | −54.97% | −55.44% to −54.78% | win |
| Brussels 30 km · Last · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 3.338885 | 6.129612 | −45.77% | −46.33% to −45.16% | win |
| Brussels 30 km · First · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 8.691505 | 17.622655 | −50.71% | −51.95% to −49.90% | win |
| Brussels 30 km · Spread · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 8.867558 | 17.706414 | −50.21% | −51.29% to −49.74% | win |
| Brussels stores · All · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 57.896528 | 90.545960 | −36.35% | −36.94% to −35.54% | win |
| Brussels stores · Last · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 10.666729 | 13.321907 | −19.34% | −21.19% to −18.04% | win |
| Brussels stores · First · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 19.445247 | 41.464617 | −53.54% | −54.19% to −52.95% | win |
| Brussels stores · Spread · 1c · SKV | rc-skv | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 19.283488 | 41.307953 | −53.28% | −54.01% to −52.79% | win |

### Direct TIFF

| Query | Opponent | Worker | 8a91b07 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Brussels 3 km · All · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 14.024445 | 14.141480 | −0.91% | −3.06% to +1.42% | equivalent |
| Brussels 3 km · Last · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 1.623752 | 1.610688 | +0.39% | −9.35% to +7.43% | uncertain |
| Brussels 3 km · First · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 3.335536 | 3.381326 | −0.29% | −5.13% to +2.83% | uncertain |
| Brussels 3 km · Spread · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 3.330107 | 3.452694 | −3.12% | −7.76% to +1.18% | uncertain |
| Brussels 30 km · All · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 37.402734 | 38.363846 | −2.50% | −3.30% to −1.93% | equivalent |
| Brussels 30 km · Last · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 2.880877 | 2.944262 | −1.70% | −5.82% to +2.33% | uncertain |
| Brussels 30 km · First · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 8.162806 | 8.522580 | −4.46% | −5.50% to −2.96% | uncertain |
| Brussels 30 km · Spread · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 8.180932 | 8.525686 | −4.33% | −6.06% to −3.42% | uncertain |
| Brussels stores · All · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 24.192813 | 61.463428 | −60.71% | −61.14% to −60.32% | win |
| Brussels stores · Last · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 4.794612 | 6.620341 | −27.44% | −28.91% to −24.57% | win |
| Brussels stores · First · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 7.473615 | 17.257693 | −57.04% | −57.48% to −55.37% | win |
| Brussels stores · Spread · 4c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 7.429695 | 17.236314 | −56.96% | −57.46% to −56.13% | win |
| Brussels 3 km · All · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 42.889357 | 42.821497 | −0.56% | −1.22% to +1.18% | equivalent |
| Brussels 3 km · Last · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 2.616899 | 2.673894 | −2.24% | −3.04% to −1.73% | equivalent |
| Brussels 3 km · First · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 8.403853 | 8.455016 | −1.53% | −2.51% to −0.10% | equivalent |
| Brussels 3 km · Spread · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 8.540510 | 8.439970 | −1.20% | −2.01% to −0.25% | equivalent |
| Brussels 30 km · All · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 116.911831 | 117.652023 | −0.72% | −0.84% to −0.48% | equivalent |
| Brussels 30 km · Last · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 6.637731 | 6.717561 | −1.38% | −1.81% to −0.59% | equivalent |
| Brussels 30 km · First · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 24.479359 | 25.006501 | −1.58% | −2.20% to −1.05% | equivalent |
| Brussels 30 km · Spread · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 24.625279 | 24.966659 | −1.67% | −2.10% to −1.07% | equivalent |
| Brussels stores · All · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 62.651413 | 85.965352 | −27.24% | −27.47% to −26.82% | win |
| Brussels stores · Last · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 9.534695 | 13.479970 | −29.22% | −30.41% to −28.79% | win |
| Brussels stores · First · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 17.481678 | 41.405024 | −57.77% | −58.73% to −57.33% | win |
| Brussels stores · Spread · 1c · Direct | rc-direct | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 17.668782 | 41.605303 | −57.59% | −58.28% to −57.24% | win |


## Landsat, weather and stack

### Default SKV

| Query | Opponent | Worker | 8a91b07 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Landsat · All · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 4.528862 | 7.402678 | −38.83% | −40.84% to −37.51% | win |
| Landsat · Last · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 2.209244 | 2.910236 | −24.52% | −27.42% to −21.94% | win |
| Landsat · First · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 2.820585 | 4.706661 | −40.70% | −42.39% to −39.67% | win |
| Landsat · Spread · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 2.678622 | 4.788215 | −44.63% | −46.10% to −42.14% | win |
| Weather · All · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.792004 | 2.534004 | −29.33% | −31.74% to −26.29% | win |
| Weather · Last · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.000500 | 1.048402 | −4.19% | −9.05% to −1.55% | uncertain |
| Weather · First · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.154332 | 1.327884 | −12.38% | −16.02% to −8.14% | win |
| Weather · Spread · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.152389 | 1.307643 | −12.10% | −14.50% to −9.59% | win |
| 20-band stack · All · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 16.583880 | 29.544867 | −43.88% | −44.42% to −43.30% | win |
| 20-band stack · Last · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 2.981037 | 3.905762 | −23.67% | −24.78% to −21.91% | win |
| 20-band stack · First · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 5.887073 | 7.979819 | −26.14% | −28.05% to −24.79% | win |
| 20-band stack · Spread · 4c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 5.609497 | 7.890124 | −29.69% | −31.08% to −28.52% | win |
| Landsat · All · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 10.532512 | 15.665095 | −32.89% | −33.63% to −32.25% | win |
| Landsat · Last · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 3.967856 | 6.333775 | −37.16% | −38.11% to −35.90% | win |
| Landsat · First · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 6.010899 | 10.281471 | −41.32% | −41.72% to −40.85% | win |
| Landsat · Spread · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 6.191311 | 10.679166 | −42.12% | −43.01% to −41.60% | win |
| Weather · All · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.946677 | 3.007698 | −34.49% | −36.34% to −31.97% | win |
| Weather · Last · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 0.978996 | 1.025407 | −4.46% | −6.25% to −2.82% | uncertain |
| Weather · First · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.147001 | 1.513043 | −24.61% | −26.14% to −22.30% | win |
| Weather · Spread · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.143896 | 1.525692 | −24.83% | −26.17% to −21.14% | win |
| 20-band stack · All · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 45.610682 | 78.906373 | −42.24% | −42.78% to −42.01% | win |
| 20-band stack · Last · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 5.714782 | 8.208724 | −31.84% | −32.91% to −30.03% | win |
| 20-band stack · First · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 11.489984 | 17.887060 | −36.70% | −37.21% to −27.24% | win |
| 20-band stack · Spread · 1c · SKV | rc-skv | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 12.285626 | 17.710985 | −30.14% | −30.65% to −29.74% | win |

### Direct TIFF

| Query | Opponent | Worker | 8a91b07 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Landsat · All · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 15.565737 | 15.780779 | −0.91% | −3.17% to −0.10% | equivalent |
| Landsat · Last · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 13.896635 | 13.934756 | −0.86% | −2.68% to +1.04% | equivalent |
| Landsat · First · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 14.254775 | 14.460322 | −1.36% | −3.49% to +2.02% | equivalent |
| Landsat · Spread · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 14.169629 | 14.414772 | −1.01% | −2.76% to +0.75% | equivalent |
| Weather · All · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.810882 | 2.291227 | −21.82% | −25.21% to −20.07% | win |
| Weather · Last · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.000394 | 1.041631 | −5.07% | −7.44% to −1.01% | uncertain |
| Weather · First · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.142424 | 1.242154 | −7.88% | −10.04% to −4.37% | uncertain |
| Weather · Spread · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.137546 | 1.235244 | −6.81% | −12.29% to −4.51% | uncertain |
| 20-band stack · All · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 67.556989 | 69.758788 | −3.03% | −3.89% to −2.16% | equivalent |
| 20-band stack · Last · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 5.434930 | 5.491947 | −1.58% | −4.14% to +0.16% | equivalent |
| 20-band stack · First · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 17.188756 | 17.572864 | −2.32% | −3.77% to −1.09% | equivalent |
| 20-band stack · Spread · 4c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 17.287797 | 17.614756 | −2.06% | −2.75% to −0.98% | equivalent |
| Landsat · All · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 37.126291 | 37.790238 | −1.90% | −2.21% to −1.61% | equivalent |
| Landsat · Last · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 31.769141 | 32.171239 | −1.20% | −1.56% to −0.92% | equivalent |
| Landsat · First · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 33.710384 | 34.243903 | −1.50% | −1.87% to −1.21% | equivalent |
| Landsat · Spread · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 33.731693 | 34.279526 | −1.65% | −2.04% to −1.32% | equivalent |
| Weather · All · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.819715 | 2.770140 | −34.71% | −36.62% to −31.75% | win |
| Weather · Last · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 0.969412 | 1.019058 | −4.44% | −5.53% to −2.91% | uncertain |
| Weather · First · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.115743 | 1.466603 | −23.72% | −25.73% to −19.28% | win |
| Weather · Spread · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 1.120570 | 1.482617 | −24.04% | −26.25% to −21.61% | win |
| 20-band stack · All · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 193.797714 | 193.435286 | +0.25% | +0.09% to +0.44% | equivalent |
| 20-band stack · Last · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 13.143108 | 13.258572 | −1.53% | −1.97% to −0.78% | equivalent |
| 20-band stack · First · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 46.776632 | 46.840626 | −0.19% | −0.56% to +0.05% | equivalent |
| 20-band stack · Spread · 1c · Direct | rc-direct | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 46.824539 | 47.039614 | −0.27% | −0.78% to −0.10% | equivalent |


## Byte, smooth and noise

### Default SKV

| Query | Opponent | Worker | 8a91b07 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Byte · All · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.030944 | 2.762592 | −26.08% | −29.21% to −23.15% | win |
| Byte · Last · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.154611 | 1.138427 | −2.08% | −5.12% to +4.18% | uncertain |
| Byte · First · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.892266 | 2.421053 | −21.31% | −24.07% to −17.61% | win |
| Byte · Spread · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.940427 | 2.403886 | −19.29% | −22.87% to −16.55% | win |
| Smooth · All · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.545387 | 5.615481 | −18.83% | −21.68% to −14.17% | win |
| Smooth · Last · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.260713 | 1.279135 | −1.39% | −4.65% to +3.81% | equivalent |
| Smooth · First · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.567133 | 2.974968 | −14.17% | −19.29% to −12.05% | win |
| Smooth · Spread · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.536286 | 2.963550 | −17.20% | −19.56% to −11.08% | win |
| Noise · All · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 7.135984 | 6.826929 | +2.12% | −1.55% to +7.23% | uncertain |
| Noise · Last · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.528316 | 1.544079 | −1.18% | −7.27% to +5.70% | uncertain |
| Noise · First · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.390849 | 4.386047 | +1.89% | −4.60% to +5.23% | uncertain |
| Noise · Spread · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.432286 | 4.394510 | +0.58% | −3.78% to +3.76% | equivalent |
| Byte · All · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.044132 | 4.423562 | −31.20% | −40.67% to −25.05% | win |
| Byte · Last · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.554765 | 1.579215 | −1.92% | −4.98% to +1.60% | uncertain |
| Byte · First · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.905482 | 3.592504 | −18.86% | −19.82% to −16.57% | win |
| Byte · Spread · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.913074 | 3.549504 | −17.91% | −19.93% to −13.76% | win |
| Smooth · All · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 7.906806 | 9.350660 | −15.94% | −22.43% to −13.80% | win |
| Smooth · Last · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.011244 | 2.018074 | −1.28% | −3.19% to +1.69% | equivalent |
| Smooth · First · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.269363 | 4.931385 | −14.36% | −15.62% to −11.94% | win |
| Smooth · Spread · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.189479 | 4.891968 | −14.92% | −15.79% to −13.71% | win |
| Noise · All · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 13.907747 | 14.738120 | −5.88% | −7.01% to −4.83% | win |
| Noise · Last · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.936589 | 2.957951 | −0.40% | −1.82% to +1.30% | equivalent |
| Noise · First · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 8.091642 | 8.668035 | −5.16% | −26.29% to −3.93% | uncertain |
| Noise · Spread · 1c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 8.251276 | 8.762722 | −4.95% | −16.85% to −2.67% | uncertain |

### Direct TIFF

| Query | Opponent | Worker | 8a91b07 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Byte · All · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.432089 | 4.878058 | −49.75% | −51.75% to −48.19% | win |
| Byte · Last · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.904333 | 2.373520 | −20.14% | −24.02% to −12.24% | win |
| Byte · First · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.381832 | 4.186074 | −43.27% | −44.22% to −39.91% | win |
| Byte · Spread · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.369464 | 4.200523 | −43.06% | −45.39% to −41.99% | win |
| Smooth · All · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 6.033531 | 6.253113 | −1.75% | −9.99% to +0.66% | uncertain |
| Smooth · Last · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.757391 | 1.751426 | −0.01% | −3.46% to +5.82% | uncertain |
| Smooth · First · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.340340 | 3.394155 | −1.10% | −6.07% to +2.00% | uncertain |
| Smooth · Spread · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.401600 | 3.461296 | −2.69% | −4.49% to +0.44% | equivalent |
| Noise · All · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 10.314797 | 14.698242 | −29.38% | −31.38% to −28.48% | win |
| Noise · Last · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 9.938363 | 11.370431 | −12.77% | −16.76% to −9.64% | win |
| Noise · First · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 9.723275 | 12.053661 | −19.24% | −21.01% to −17.77% | win |
| Noise · Spread · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 9.786774 | 12.190385 | −20.19% | −21.72% to −17.66% | win |
| Byte · All · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.963688 | 8.906590 | −54.73% | −56.31% to −51.59% | win |
| Byte · Last · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.633552 | 3.561210 | −26.89% | −28.09% to −25.58% | win |
| Byte · First · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.561842 | 7.464989 | −51.22% | −52.63% to −50.05% | win |
| Byte · Spread · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.595934 | 7.303597 | −51.89% | −52.55% to −49.99% | win |
| Smooth · All · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 10.291713 | 10.358103 | −1.77% | −2.64% to −0.63% | equivalent |
| Smooth · Last · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.238026 | 2.313860 | −3.19% | −5.02% to −0.62% | uncertain |
| Smooth · First · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 5.151079 | 5.293976 | −1.90% | −4.20% to −0.12% | equivalent |
| Smooth · Spread · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 5.168145 | 5.298412 | −2.05% | −2.87% to −0.68% | equivalent |
| Noise · All · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 17.103038 | 25.259820 | −32.43% | −33.10% to −31.89% | win |
| Noise · Last · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 18.562279 | 20.099247 | −7.42% | −8.15% to −6.82% | win |
| Noise · First · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 19.138627 | 21.167964 | −12.99% | −22.02% to −8.21% | win |
| Noise · Spread · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 19.159801 | 21.741344 | −15.36% | −21.81% to −8.33% | win |

## Other storage comparisons

[All 360 SKV comparisons](layouts.csv) · [Direct](direct.csv) · [Main repeats](signals.csv) · [Resolved recipe comparisons](ledger.csv)

| Query | Opponent | Worker | 8a91b07 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Brussels stores · All · 4c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 24.849360 | 22.704025 | +8.71% | +6.29% to +10.93% | loss |
| Brussels stores · Last · 4c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 4.970729 | 4.856150 | +1.71% | −1.28% to +5.88% | uncertain |
| Brussels stores · Last · 4c · SKV | band256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 4.968323 | 5.086325 | −2.30% | −4.06% to −0.52% | equivalent |
| Brussels stores · First · 4c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 9.247452 | 8.118261 | +13.13% | +12.36% to +15.39% | loss |
| Brussels stores · Spread · 4c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 9.281607 | 8.022310 | +14.83% | +12.23% to +16.71% | loss |
| Brussels 3 km · All · 1c · SKV | delta128 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 8.711266 | 8.695899 | +0.06% | −0.37% to +0.56% | equivalent |
| Brussels 30 km · Last · 1c · SKV | auto | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 3.320162 | 3.317431 | +0.06% | −0.43% to +0.64% | equivalent |
| Brussels 30 km · Last · 1c · SKV | delta128 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 3.316610 | 3.315106 | +0.01% | −0.76% to +0.42% | equivalent |
| Brussels 30 km · First · 1c · SKV | delta128 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 8.545328 | 8.501191 | +1.41% | −2.22% to +2.75% | equivalent |
| Brussels stores · All · 1c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 56.570604 | 52.212852 | +8.84% | +7.36% to +9.50% | loss |
| Brussels stores · Last · 1c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 10.481178 | 9.998079 | +4.97% | +4.22% to +5.63% | uncertain |
| Brussels stores · Last · 1c · SKV | band256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 10.489711 | 11.004453 | −4.76% | −5.20% to −3.82% | uncertain |
| Brussels stores · First · 1c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 18.505198 | 17.631619 | +5.22% | +4.56% to +5.64% | uncertain |
| Brussels stores · Spread · 1c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 18.566194 | 17.499712 | +5.55% | +4.90% to +6.21% | uncertain |
| Landsat · All · 1c · SKV | auto | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 10.383207 | 10.338994 | −0.11% | −0.96% to +0.49% | equivalent |
| 20-band stack · Last · 1c · SKV | auto | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 5.505497 | 5.515251 | +0.48% | −2.53% to +1.91% | equivalent |
| 20-band stack · First · 1c · SKV | auto | [52794261158](https://github.com/FlorentCf/skarve/actions/runs/52794261158) | 12.774641 | 11.425948 | +1.65% | −6.02% to +16.07% | uncertain |
| Smooth · All · 4c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.324238 | 4.088507 | +7.28% | +0.87% to +11.47% | uncertain |
| Smooth · Last · 4c · SKV | delta256 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.226170 | 1.231578 | −0.35% | −6.26% to +8.71% | uncertain |
| Smooth · Last · 4c · SKV | band256 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.201136 | 1.207804 | −1.10% | −8.53% to +7.27% | uncertain |
| Noise · All · 4c · SKV | auto | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 6.986338 | 7.052103 | −0.04% | −4.06% to +7.89% | uncertain |
| Noise · All · 4c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 7.035102 | 5.879819 | +18.32% | +14.89% to +25.36% | loss |
| Noise · First · 4c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.379557 | 3.797389 | +15.30% | +13.42% to +18.31% | loss |
| Noise · Spread · 4c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.391701 | 3.855535 | +13.63% | +8.94% to +17.72% | loss |
| Byte · All · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.805992 | 3.264914 | −18.61% | −21.51% to −1.14% | uncertain |
| Byte · First · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.837530 | 2.837600 | +0.31% | −0.81% to +2.20% | equivalent |
| Byte · Spread · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.973785 | 2.878321 | +2.49% | −1.32% to +4.94% | equivalent |
| Byte · Spread · 1c · SKV | band256 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.894756 | 2.877148 | −0.45% | −3.54% to +2.39% | equivalent |
| Smooth · Last · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.979776 | 1.768407 | +10.50% | +8.28% to +12.23% | loss |
| Smooth · First · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.241147 | 3.421600 | +23.83% | +21.80% to +25.50% | loss |
| Smooth · Spread · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.217441 | 3.442595 | +23.16% | +22.07% to +24.88% | loss |
| Noise · All · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 13.774036 | 10.709021 | +29.51% | +28.73% to +31.54% | loss |
| Noise · Last · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.910440 | 2.542706 | +13.42% | +10.31% to +16.83% | loss |
| Noise · Spread · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 8.216183 | 6.599334 | +27.08% | −2.13% to +28.65% | uncertain |

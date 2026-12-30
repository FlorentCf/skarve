# Every slower comparison

[Decision](README.md) · [Nine targets](TARGETS.md) · [432 comparisons](ledger.csv) · [All main repeats](signals.csv) · [New Direct checks](direct-repeats.csv) · [New SKV checks](grid-repeats.csv)

**0 confirmed regressions against `c49fa75`** (0 Direct, 0 SKV). The candidate also lost 0 comparisons to the same resolved recipe and 12 to a different recipe on its own binary. A setting counts once, even if it lost on three machines.

The main repeat adjusts over 178 comparisons. A and B adjust over 24 per worker. A main repeat loss or two extra workers confirming a loss counts. The nine targeted margin checks also require positive evidence excluding a 5% slowdown. A failure to exclude it is separate from a loss. In this report `rc-skv` and `rc-direct` mean the approved Skarve build. Other opponent names are storage choices on the candidate. A positive change means more elapsed time.

## Initial comparisons with a separate release rule

The original rules also check the first 61 pairs against the matching explicit layout and the one-byte default against the earlier build. A failure here can hold the release without adding a confirmed regression to the repeat ledger. [Additional workers](STABILITY_RESULTS.md) measure how consistently this occurs.

| Query | Opponent | Initial change | Repeat change | Repeat decision |
|---|---|---|---|---|
| Byte · Spread · 1c · SKV | band256 | +11.55% | −0.45% | equivalent |

## Regressions against the approved version

None.

## Losses to the same recipe or explicit auto

None.

## Losses to another layout on this build

| Query | Opponent | Worker | 8a91b07 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Brussels stores · All · 1c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 56.570604 | 52.212852 | +8.84% | +7.36% to +9.50% | loss |
| Brussels stores · All · 4c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 24.849360 | 22.704025 | +8.71% | +6.29% to +10.93% | loss |
| Brussels stores · First · 4c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 9.247452 | 8.118261 | +13.13% | +12.36% to +15.39% | loss |
| Brussels stores · Spread · 4c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 9.281607 | 8.022310 | +14.83% | +12.23% to +16.71% | loss |
| Noise · All · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 13.774036 | 10.709021 | +29.51% | +28.73% to +31.54% | loss |
| Noise · All · 4c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 7.035102 | 5.879819 | +18.32% | +14.89% to +25.36% | loss |
| Noise · First · 4c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.379557 | 3.797389 | +15.30% | +13.42% to +18.31% | loss |
| Noise · Last · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.910440 | 2.542706 | +13.42% | +10.31% to +16.83% | loss |
| Noise · Spread · 4c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.391701 | 3.855535 | +13.63% | +8.94% to +17.72% | loss |
| Smooth · First · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.241147 | 3.421600 | +23.83% | +21.80% to +25.50% | loss |
| Smooth · Last · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.979776 | 1.768407 | +10.50% | +8.28% to +12.23% | loss |
| Smooth · Spread · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.217441 | 3.442595 | +23.16% | +22.07% to +24.88% | loss |

## Losses seen on only one additional worker

None.

## Repeat medians over +5% without a supported loss on that worker

A different worker can still confirm a loss. The ledger records the combined classification.

| Query | Opponent | Worker | 8a91b07 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Noise · Spread · 1c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 8.216183 | 6.599334 | +27.08% | −2.13% to +28.65% | uncertain |
| Smooth · All · 4c · SKV | delta128 | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.324238 | 4.088507 | +7.28% | +0.87% to +11.47% | uncertain |
| Brussels stores · Spread · 1c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 18.566194 | 17.499712 | +5.55% | +4.90% to +6.21% | uncertain |
| Brussels stores · First · 1c · SKV | delta256 | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 18.505198 | 17.631619 | +5.22% | +4.56% to +5.64% | uncertain |

## First-pass signals and repeat decisions

Every first-pass median over +5% received a fresh main comparison. All timing samples remain in the archive.

| Query | Opponent | 8a91b07 ms | Opponent ms | Initial | Initial result | Repeat | Repeat result | Confirmed by |
|---|---|---|---|---|---|---|---|---|
| Noise · All · 1c · SKV | delta128 | 15.977907 | 13.244782 | +20.56% | loss | +29.51% | loss | main |
| Noise · All · 4c · SKV | delta128 | 8.767911 | 7.115492 | +19.96% | loss | +18.32% | loss | main |
| Noise · Spread · 1c · SKV | delta128 | 9.785031 | 8.245492 | +18.59% | loss | +27.08% | inconclusive | — |
| Noise · First · 4c · SKV | delta128 | 5.429230 | 4.597904 | +16.78% | loss | +15.30% | loss | main |
| Noise · Spread · 4c · SKV | delta128 | 5.308088 | 4.578596 | +16.21% | loss | +13.63% | loss | main |
| Brussels stores · Spread · 4c · SKV | delta256 | 9.281463 | 8.003942 | +15.81% | loss | +14.83% | loss | main |
| Brussels stores · First · 4c · SKV | delta256 | 9.483859 | 8.423304 | +12.37% | loss | +13.13% | loss | main |
| Byte · Spread · 1c · SKV | band256 | 3.255283 | 2.932342 | +11.55% | loss | −0.45% | equivalent | — |
| Smooth · First · 1c · SKV | delta128 | 4.781780 | 4.339410 | +10.23% | loss | +23.83% | loss | main |
| Smooth · Spread · 1c · SKV | delta128 | 4.787650 | 4.347606 | +9.94% | loss | +23.16% | loss | main |
| Noise · Last · 1c · SKV | delta128 | 3.496150 | 3.223768 | +9.10% | loss | +13.42% | loss | main |
| Brussels stores · All · 4c · SKV | delta256 | 25.026808 | 22.902068 | +9.02% | loss | +8.71% | loss | main |
| Smooth · All · 4c · SKV | delta128 | 5.457801 | 4.951659 | +9.00% | loss | +7.28% | inconclusive | — |
| Brussels stores · All · 1c · SKV | delta256 | 57.060439 | 52.380816 | +8.84% | loss | +8.84% | loss | main |
| Smooth · Last · 1c · SKV | delta128 | 2.213738 | 2.060253 | +7.19% | inconclusive | +10.50% | loss | main |
| Noise · All · 4c · SKV | rc-skv | 8.767911 | 8.136637 | +6.94% | inconclusive | +2.12% | inconclusive | — |
| Brussels stores · Spread · 1c · SKV | delta256 | 18.930166 | 17.935894 | +6.16% | inconclusive | +5.55% | inconclusive | — |
| Brussels stores · First · 1c · SKV | delta256 | 18.913798 | 18.042161 | +5.35% | inconclusive | +5.22% | inconclusive | — |

## Forcing both builds to 256 pixels

The [72 exploratory comparisons](edge256.csv) keep the previous edge even where the new default chooses 128. They reuse the initial rounds, so the results stay separate from the 432 comparisons and all repeat decisions. Every fixed-edge median over +5% is below. The last column shows how the actual default did on the same initial worker.

| Query | Chosen | Worker | Fixed ms | c49fa75 ms | Change | Limits | Result | Default change |
|---|---|---|---|---|---|---|---|---|
| Landsat · All · 1c | delta128 | [52790395088](https://github.com/FlorentCf/skarve/actions/runs/52790395088) | 14.643435 | 13.357877 | +9.81% | +8.83% to +11.07% | loss | −29.20% |
| 20-band stack · First · 1c | delta128 | [52790395088](https://github.com/FlorentCf/skarve/actions/runs/52790395088) | 16.613902 | 15.107408 | +10.48% | +9.23% to +11.06% | loss | −33.20% |
| 20-band stack · Spread · 1c | delta128 | [52790395088](https://github.com/FlorentCf/skarve/actions/runs/52790395088) | 16.430896 | 14.890220 | +10.37% | +9.16% to +11.41% | loss | −24.36% |

## Previously slower settings

All eight losses on the prior candidate have three fresh measurements. [Combined margins](TARGETS.md)

| Query | Opponent | Worker | 8a91b07 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Smooth · Last · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.260713 | 1.279135 | −1.39% | −4.65% to +3.81% | equivalent |
| Noise · Last · 4c · SKV | rc-skv | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.528316 | 1.544079 | −1.18% | −7.27% to +5.70% | uncertain |
| Byte · Spread · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.369464 | 4.200523 | −43.06% | −45.39% to −41.99% | win |
| Noise · All · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 10.314797 | 14.698242 | −29.38% | −31.38% to −28.48% | win |
| Noise · First · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 9.723275 | 12.053661 | −19.24% | −21.01% to −17.77% | win |
| Noise · Spread · 4c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 9.786774 | 12.190385 | −20.19% | −21.72% to −17.66% | win |
| Byte · Last · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.633552 | 3.561210 | −26.89% | −28.09% to −25.58% | win |
| Noise · All · 1c · Direct | rc-direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 17.103038 | 25.259820 | −32.43% | −33.10% to −31.89% | win |
| Byte · Spread · 4c · Direct | rc-direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 4.059480 | 7.405643 | −46.00% | −47.42% to −43.98% | win |
| Noise · All · 4c · Direct | rc-direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 18.573168 | 26.472000 | −28.98% | −30.27% to −28.70% | win |
| Noise · First · 4c · Direct | rc-direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 17.685472 | 22.028658 | −19.00% | −20.52% to −17.67% | win |
| Noise · Spread · 4c · Direct | rc-direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 17.870435 | 22.007979 | −18.88% | −20.76% to −17.50% | win |
| Byte · Last · 1c · Direct | rc-direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 4.523178 | 6.244504 | −26.81% | −28.02% to −25.99% | win |
| Noise · All · 1c · Direct | rc-direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 31.390004 | 46.347037 | −32.25% | −32.69% to −32.07% | win |
| Byte · Spread · 4c · Direct | rc-direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 3.195454 | 5.823515 | −44.99% | −45.90% to −43.88% | win |
| Noise · All · 4c · Direct | rc-direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 14.682106 | 20.753451 | −28.73% | −30.55% to −27.84% | win |
| Noise · First · 4c · Direct | rc-direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 13.977341 | 17.111102 | −18.86% | −20.28% to −17.68% | win |
| Noise · Spread · 4c · Direct | rc-direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 14.028895 | 17.142571 | −19.31% | −20.23% to −17.20% | win |
| Byte · Last · 1c · Direct | rc-direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 3.615845 | 4.887768 | −26.71% | −27.63% to −25.83% | win |
| Noise · All · 1c · Direct | rc-direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 24.628708 | 36.244992 | −31.95% | −32.22% to −31.65% | win |
| Smooth · Last · 4c · SKV | rc-skv | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 2.038331 | 2.120163 | −3.36% | −6.19% to +0.82% | uncertain |
| Noise · Last · 4c · SKV | rc-skv | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 2.379077 | 2.423663 | −0.16% | −2.26% to +2.67% | equivalent |
| Smooth · Last · 4c · SKV | rc-skv | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 1.532338 | 1.621979 | −2.74% | −5.77% to +1.69% | uncertain |
| Noise · Last · 4c · SKV | rc-skv | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 1.963743 | 1.961130 | −1.32% | −6.43% to +3.59% | uncertain |

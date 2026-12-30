# Every slower comparison

[Decision](README.md) · [Nine targets](TARGETS.md) · [432 comparisons](ledger.csv) · [All main repeats](signals.csv) · [New Direct checks](direct-repeats.csv) · [New SKV checks](grid-repeats.csv)

**0 confirmed regressions against `c49fa75`** (0 Direct, 0 SKV). The candidate also lost 0 comparisons to the same resolved recipe and 13 to a different recipe on its own binary. A setting counts once, even if it lost on three machines.

The main repeat adjusts over 186 comparisons. A and B adjust over 24 per worker. A main repeat loss or two extra workers confirming a loss counts. The nine targeted margin checks also require positive evidence excluding a 5% slowdown. A failure to exclude it is separate from a loss. In this report `rc-skv` and `rc-direct` mean the approved Skarve build. Other opponent names are storage choices on the candidate. A positive change means more elapsed time.

## Initial comparisons with a separate release rule

The original rules also check the first 61 pairs against the matching explicit layout and the one-byte default against the earlier build. A failure here can hold the release without adding a confirmed regression to the repeat ledger. [Additional workers](STABILITY_RESULTS.md) measure how consistently this occurs.

| Query | Opponent | Initial change | Repeat change | Repeat decision |
|---|---|---|---|---|
| Smooth · All · 1c · SKV | delta256 | +32.90% | +0.37% | inconclusive |

## Regressions against the approved version

None.

## Losses to the same recipe or explicit auto

None.

## Losses to another layout on this build

| Query | Opponent | Worker | 755a6a7 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Brussels stores · All · 1c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 75.879782 | 70.872356 | +6.92% | +5.39% to +7.84% | loss |
| Brussels stores · All · 4c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 36.053726 | 32.651852 | +10.04% | +8.27% to +11.71% | loss |
| Brussels stores · First · 4c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 13.807487 | 12.072997 | +14.58% | +11.58% to +16.38% | loss |
| Brussels stores · Spread · 4c · SKV | delta256 | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 13.793644 | 12.028646 | +14.53% | +12.16% to +15.33% | loss |
| Noise · All · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 18.168427 | 13.810902 | +31.67% | +30.33% to +32.51% | loss |
| Noise · All · 4c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.299451 | 7.602396 | +20.76% | +14.06% to +25.09% | loss |
| Noise · First · 4c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.777457 | 4.913625 | +17.31% | +11.67% to +20.21% | loss |
| Noise · Last · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.919417 | 3.421575 | +14.44% | +11.05% to +16.16% | loss |
| Noise · Spread · 4c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.839305 | 5.021185 | +14.07% | +9.79% to +19.80% | loss |
| Smooth · All · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.982712 | 8.064266 | +22.68% | +16.38% to +26.18% | loss |
| Smooth · First · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.327878 | 4.466605 | +18.56% | +15.55% to +20.32% | loss |
| Smooth · Last · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.629528 | 2.408171 | +9.11% | +6.91% to +11.12% | loss |
| Smooth · Spread · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.409579 | 4.533525 | +19.27% | +18.33% to +20.07% | loss |

## Losses seen on only one additional worker

None.

## Repeat medians over +5% without a supported loss on that worker

A different worker can still confirm a loss. The ledger records the combined classification.

| Query | Opponent | Worker | 755a6a7 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Noise · First · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.830174 | 8.605958 | +27.67% | +3.22% to +28.94% | uncertain |
| Noise · Spread · 1c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.590730 | 8.548230 | +20.50% | +1.74% to +28.02% | uncertain |
| Smooth · First · 4c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.295194 | 3.104241 | +7.34% | +0.59% to +9.97% | uncertain |
| 20-band stack · First · 1c · SKV | auto | [52815327593](https://github.com/FlorentCf/skarve/actions/runs/52815327593) | 10.572170 | 9.663129 | +5.81% | −4.20% to +11.19% | uncertain |
| Smooth · All · 4c · SKV | delta128 | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.694481 | 5.350901 | +5.52% | +0.58% to +11.38% | uncertain |

## First-pass signals and repeat decisions

Every first-pass median over +5% received a fresh main comparison. All timing samples remain in the archive.

| Query | Opponent | 755a6a7 ms | Opponent ms | Initial | Initial result | Repeat | Repeat result | Confirmed by |
|---|---|---|---|---|---|---|---|---|
| Smooth · All · 1c · SKV | band256 | 12.782777 | 9.581064 | +33.33% | loss | +0.02% | inconclusive | — |
| Smooth · All · 1c · SKV | delta256 | 12.782777 | 9.621620 | +32.90% | loss | +0.37% | inconclusive | — |
| Smooth · All · 1c · SKV | auto | 12.782777 | 9.827232 | +30.55% | loss | +0.24% | equivalent | — |
| Smooth · All · 1c · SKV | delta128 | 12.782777 | 9.894417 | +29.19% | loss | +22.68% | loss | main |
| Noise · All · 1c · SKV | delta128 | 20.604457 | 16.301106 | +26.41% | loss | +31.67% | loss | main |
| Noise · First · 1c · SKV | delta128 | 12.745543 | 10.288579 | +24.00% | loss | +27.67% | inconclusive | — |
| Noise · Spread · 1c · SKV | delta128 | 12.725340 | 10.306273 | +23.52% | loss | +20.50% | inconclusive | — |
| Noise · First · 1c · SKV | auto | 12.745543 | 10.539302 | +20.87% | loss | +0.23% | inconclusive | — |
| Noise · All · 4c · SKV | delta128 | 10.894948 | 9.221356 | +17.16% | loss | +20.76% | loss | main |
| Brussels stores · Spread · 4c · SKV | delta256 | 13.506886 | 11.645318 | +16.84% | loss | +14.53% | loss | main |
| Brussels stores · First · 4c · SKV | delta256 | 13.544697 | 11.672858 | +15.33% | loss | +14.58% | loss | main |
| Smooth · Spread · 1c · SKV | delta128 | 6.358932 | 5.571068 | +14.28% | loss | +19.27% | loss | main |
| Noise · Spread · 4c · SKV | delta128 | 6.691692 | 5.894950 | +14.15% | loss | +14.07% | loss | main |
| Smooth · First · 1c · SKV | delta128 | 6.420327 | 5.666385 | +13.38% | loss | +18.56% | loss | main |
| Noise · First · 4c · SKV | delta128 | 6.834908 | 6.077370 | +11.96% | loss | +17.31% | loss | main |
| Noise · Last · 1c · SKV | delta128 | 4.667418 | 4.229173 | +10.53% | loss | +14.44% | loss | main |
| Brussels stores · Spread · 1c · SKV | delta256 | 29.777216 | 27.068513 | +9.78% | loss | +4.40% | inconclusive | — |
| Brussels stores · All · 1c · SKV | delta256 | 79.640938 | 72.683839 | +9.44% | loss | +6.92% | loss | main |
| Brussels stores · All · 4c · SKV | delta256 | 33.247180 | 30.392331 | +9.18% | loss | +10.04% | loss | main |
| Brussels stores · First · 1c · SKV | delta256 | 28.913676 | 27.022796 | +7.10% | loss | +4.33% | equivalent | — |
| Smooth · First · 4c · SKV | delta128 | 4.046843 | 3.761052 | +6.99% | inconclusive | +7.34% | inconclusive | — |
| Smooth · All · 4c · SKV | delta128 | 6.823548 | 6.332833 | +6.76% | inconclusive | +5.52% | inconclusive | — |
| Brussels stores · Last · 1c · SKV | delta256 | 16.939787 | 15.980777 | +5.72% | inconclusive | +3.18% | equivalent | — |
| Smooth · Last · 1c · SKV | delta128 | 3.082602 | 2.896887 | +5.53% | inconclusive | +9.11% | loss | main |
| Smooth · All · 4c · SKV | delta256 | 6.823548 | 6.465141 | +5.19% | inconclusive | −0.65% | inconclusive | — |

## Forcing both builds to 256 pixels

The [72 exploratory comparisons](edge256.csv) keep the previous edge even where the new default chooses 128. They reuse the initial rounds, so the results stay separate from the 432 comparisons and all repeat decisions. Every fixed-edge median over +5% is below. The last column shows how the actual default did on the same initial worker.

| Query | Chosen | Worker | Fixed ms | c49fa75 ms | Change | Limits | Result | Default change |
|---|---|---|---|---|---|---|---|---|

## Previously slower settings

All eight losses on the prior candidate have three fresh measurements. [Combined margins](TARGETS.md)

| Query | Opponent | Worker | 755a6a7 ms | Opponent ms | Paired change | Limits | Result |
|---|---|---|---|---|---|---|---|
| Smooth · Last · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 1.664702 | 1.682519 | −0.63% | −8.16% to +8.41% | uncertain |
| Noise · Last · 4c · SKV | rc-skv | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.142579 | 2.089570 | −0.29% | −4.77% to +2.70% | uncertain |
| Byte · Spread · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.275191 | 5.933984 | −44.23% | −45.65% to −42.78% | win |
| Noise · All · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.703555 | 20.648794 | −28.96% | −29.61% to −28.16% | win |
| Noise · First · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.094065 | 17.107880 | −17.77% | −19.26% to −17.01% | win |
| Noise · Spread · 4c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.066009 | 17.126289 | −18.31% | −19.51% to −16.78% | win |
| Byte · Last · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.600444 | 4.882688 | −26.03% | −27.01% to −25.13% | win |
| Noise · All · 1c · Direct | rc-direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 24.618302 | 36.169764 | −31.86% | −32.10% to −31.42% | win |
| Byte · Spread · 4c · Direct | rc-direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 2.992565 | 5.177718 | −42.40% | −44.68% to −40.18% | win |
| Noise · All · 4c · Direct | rc-direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 13.294703 | 18.943817 | −30.28% | −30.94% to −28.94% | win |
| Noise · First · 4c · Direct | rc-direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 12.537398 | 15.482966 | −19.27% | −20.74% to −18.45% | win |
| Noise · Spread · 4c · Direct | rc-direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 12.736335 | 15.733926 | −19.16% | −20.34% to −18.27% | win |
| Byte · Last · 1c · Direct | rc-direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 3.202891 | 4.608450 | −30.38% | −30.78% to −29.52% | win |
| Noise · All · 1c · Direct | rc-direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 23.538423 | 36.557413 | −35.55% | −35.72% to −35.21% | win |
| Byte · Spread · 4c · Direct | rc-direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 2.886366 | 5.074148 | −44.04% | −45.13% to −42.53% | win |
| Noise · All · 4c · Direct | rc-direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 12.488836 | 18.060219 | −30.84% | −31.37% to −30.04% | win |
| Noise · First · 4c · Direct | rc-direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 11.939149 | 14.782076 | −20.07% | −20.94% to −18.23% | win |
| Noise · Spread · 4c · Direct | rc-direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 11.867391 | 14.836769 | −19.59% | −20.97% to −18.30% | win |
| Byte · Last · 1c · Direct | rc-direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 3.136428 | 4.502977 | −30.42% | −30.80% to −30.23% | win |
| Noise · All · 1c · Direct | rc-direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 21.950555 | 34.903574 | −37.07% | −37.22% to −36.84% | win |
| Smooth · Last · 4c · SKV | rc-skv | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 1.565714 | 1.555143 | +0.37% | −5.88% to +6.76% | uncertain |
| Noise · Last · 4c · SKV | rc-skv | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 1.963993 | 1.990843 | −1.38% | −6.02% to +1.24% | uncertain |
| Smooth · Last · 4c · SKV | rc-skv | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 1.711691 | 1.745455 | −3.07% | −4.51% to +2.11% | equivalent |
| Noise · Last · 4c · SKV | rc-skv | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 2.154580 | 2.172970 | −0.71% | −5.87% to +2.62% | uncertain |

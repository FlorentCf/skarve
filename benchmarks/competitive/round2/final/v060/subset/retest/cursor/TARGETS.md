# Nine performance targets and five Brussels controls

[Verdict](README.md) · [Loss ledger](LOSSES.md) · [All timings](LAYOUTS.md) · [Rule](../FOLLOWUP.md)

Each column compares its own candidate with `c49fa75` on the same worker. Lower is faster. The latest estimate combines 63 launch ratios. Its interval and each worker median must exclude a 5% slowdown. An open margin means the test did not establish that assurance.

**9 of 9 targets cleared.** The original four Brussels checks cleared in 4 cases. Brussels last on one CPU appears in both counts.

| Query | 516d5cc | 755a6a7 | Simultaneous limits | Over +5% | Margin |
|---|---|---|---|---|---|
| Brussels stores · Last · 1c · SKV | +4.48% | −19.54% | −24.17% to −18.98% | 0/63 | Pass |
| Byte · Last · 1c · Direct | +15.21% | −30.21% | −30.42% to −27.73% | 0/63 | Pass |
| Byte · Spread · 4c · Direct | +7.39% / +7.63% | −43.53% | −44.37% to −42.85% | 0/63 | Pass |
| Noise · All · 1c · Direct | +11.01% | −35.55% | −36.53% to −32.32% | 0/63 | Pass |
| Noise · All · 4c · Direct | +8.41% | −29.86% | −30.42% to −29.36% | 0/63 | Pass |
| Noise · First · 4c · Direct | +11.66% | −18.72% | −19.52% to −18.32% | 0/63 | Pass |
| Noise · Spread · 4c · Direct | +11.05% | −18.97% | −19.53% to −18.42% | 0/63 | Pass |
| Smooth · Last · 4c · SKV | +18.34% | −0.76% | −3.20% to +0.98% | 8/63 | Pass |
| Noise · Last · 4c · SKV | +11.17% | −0.63% | −2.00% to +0.80% | 3/63 | Pass |

The two earlier estimates for byte spread are the two additional Direct workers. Both corresponding jobs are kept for every new small-grid test. [Archived medians](../../LOSSES.md) · [Archived store jobs](../../LAYOUTS.md)

## Five other Brussels settings

Keep three 4-CPU queries that had recovered on the previous build. All bands at each CPU count are controls.

| Query | 516d5cc | 755a6a7 | Simultaneous limits | Over +5% | Margin |
|---|---|---|---|---|---|
| Brussels stores · Last · 4c · SKV | −6.67% | −24.48% | −25.29% to −23.88% | 0/63 | Pass |
| Brussels stores · First · 4c · SKV | −43.25% | −48.58% | −49.45% to −47.68% | 0/63 | Pass |
| Brussels stores · Spread · 4c · SKV | −43.11% | −48.98% | −50.62% to −47.23% | 0/63 | Pass |
| Brussels stores · All · 1c · SKV | −34.28% | −36.86% | −37.80% to −35.85% | 0/63 | Pass |
| Brussels stores · All · 4c · SKV | −55.82% | −56.46% | −56.84% to −55.95% | 0/63 | Pass |

## Each worker separately

Times are medians of the 21 process medians in milliseconds. The paired change uses nine matched ratios per launch and then the median across launches. Dividing the two time columns may produce a different number. Limits below use the same family size as the corresponding primary test. The release rule uses each worker’s median and the combined interval.

| Query | Worker | 755a6a7 ms | c49fa75 ms | Paired change | Limits | Over +5% |
|---|---|---|---|---|---|---|
| Brussels stores · Last · 1c · SKV | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 15.704005 | 21.950109 | −27.93% | −28.71% to −27.35% | 0/21 |
| Brussels stores · Last · 1c · SKV | [52815824835](https://github.com/FlorentCf/skarve/actions/runs/52815824835) | 10.482426 | 13.004136 | −19.30% | −19.58% to −18.90% | 0/21 |
| Brussels stores · Last · 1c · SKV | [52815832670](https://github.com/FlorentCf/skarve/actions/runs/52815832670) | 11.791932 | 14.303825 | −17.63% | −19.17% to −15.94% | 0/21 |
| Byte · Last · 1c · Direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.600444 | 4.882688 | −26.03% | −26.93% to −25.29% | 0/21 |
| Byte · Last · 1c · Direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 3.202891 | 4.608450 | −30.38% | −30.78% to −29.52% | 0/21 |
| Byte · Last · 1c · Direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 3.136428 | 4.502977 | −30.42% | −30.80% to −30.23% | 0/21 |
| Byte · Spread · 4c · Direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.275191 | 5.933984 | −44.23% | −45.34% to −42.85% | 0/21 |
| Byte · Spread · 4c · Direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 2.992565 | 5.177718 | −42.40% | −44.68% to −40.18% | 0/21 |
| Byte · Spread · 4c · Direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 2.886366 | 5.074148 | −44.04% | −45.13% to −42.53% | 0/21 |
| Noise · All · 1c · Direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 24.618302 | 36.169764 | −31.86% | −31.98% to −31.55% | 0/21 |
| Noise · All · 1c · Direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 23.538423 | 36.557413 | −35.55% | −35.72% to −35.21% | 0/21 |
| Noise · All · 1c · Direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 21.950555 | 34.903574 | −37.07% | −37.22% to −36.84% | 0/21 |
| Noise · All · 4c · Direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.703555 | 20.648794 | −28.96% | −29.58% to −28.21% | 0/21 |
| Noise · All · 4c · Direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 13.294703 | 18.943817 | −30.28% | −30.94% to −28.94% | 0/21 |
| Noise · All · 4c · Direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 12.488836 | 18.060219 | −30.84% | −31.37% to −30.04% | 0/21 |
| Noise · First · 4c · Direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.094065 | 17.107880 | −17.77% | −19.09% to −17.11% | 0/21 |
| Noise · First · 4c · Direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 12.537398 | 15.482966 | −19.27% | −20.74% to −18.45% | 0/21 |
| Noise · First · 4c · Direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 11.939149 | 14.782076 | −20.07% | −20.94% to −18.23% | 0/21 |
| Noise · Spread · 4c · Direct | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.066009 | 17.126289 | −18.31% | −19.41% to −16.78% | 0/21 |
| Noise · Spread · 4c · Direct | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 12.736335 | 15.733926 | −19.16% | −20.34% to −18.27% | 0/21 |
| Noise · Spread · 4c · Direct | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 11.867391 | 14.836769 | −19.59% | −20.97% to −18.30% | 0/21 |
| Smooth · Last · 4c · SKV | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 1.664702 | 1.682519 | −0.63% | −6.51% to +4.69% | 3/21 |
| Smooth · Last · 4c · SKV | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 1.565714 | 1.555143 | +0.37% | −5.88% to +6.76% | 4/21 |
| Smooth · Last · 4c · SKV | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 1.711691 | 1.745455 | −3.07% | −4.51% to +2.11% | 1/21 |
| Noise · Last · 4c · SKV | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.142579 | 2.089570 | −0.29% | −3.07% to +2.34% | 2/21 |
| Noise · Last · 4c · SKV | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 1.963993 | 1.990843 | −1.38% | −6.02% to +1.24% | 0/21 |
| Noise · Last · 4c · SKV | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 2.154580 | 2.172970 | −0.71% | −5.87% to +2.62% | 1/21 |
| Brussels stores · Last · 4c · SKV | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 7.895627 | 10.619527 | −25.52% | −26.86% to −23.87% | 0/21 |
| Brussels stores · Last · 4c · SKV | [52815824835](https://github.com/FlorentCf/skarve/actions/runs/52815824835) | 4.961934 | 6.617037 | −25.18% | −25.80% to −23.99% | 0/21 |
| Brussels stores · Last · 4c · SKV | [52815832670](https://github.com/FlorentCf/skarve/actions/runs/52815832670) | 5.456578 | 7.043083 | −22.73% | −24.28% to −20.81% | 0/21 |
| Brussels stores · First · 4c · SKV | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 13.856478 | 30.097308 | −54.01% | −54.40% to −53.08% | 0/21 |
| Brussels stores · First · 4c · SKV | [52815824835](https://github.com/FlorentCf/skarve/actions/runs/52815824835) | 9.288804 | 18.063783 | −48.58% | −49.09% to −48.30% | 0/21 |
| Brussels stores · First · 4c · SKV | [52815832670](https://github.com/FlorentCf/skarve/actions/runs/52815832670) | 10.362218 | 18.869061 | −45.62% | −46.59% to −44.44% | 0/21 |
| Brussels stores · Spread · 4c · SKV | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 13.865044 | 30.128884 | −54.12% | −54.39% to −53.15% | 0/21 |
| Brussels stores · Spread · 4c · SKV | [52815824835](https://github.com/FlorentCf/skarve/actions/runs/52815824835) | 9.281894 | 18.195100 | −48.98% | −49.20% to −48.43% | 0/21 |
| Brussels stores · Spread · 4c · SKV | [52815832670](https://github.com/FlorentCf/skarve/actions/runs/52815832670) | 10.376370 | 18.996600 | −45.43% | −46.10% to −45.11% | 0/21 |
| Brussels stores · All · 1c · SKV | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 75.841617 | 132.008187 | −42.88% | −43.18% to −42.63% | 0/21 |
| Brussels stores · All · 1c · SKV | [52815824835](https://github.com/FlorentCf/skarve/actions/runs/52815824835) | 57.081704 | 90.136927 | −36.86% | −37.03% to −36.18% | 0/21 |
| Brussels stores · All · 1c · SKV | [52815832670](https://github.com/FlorentCf/skarve/actions/runs/52815832670) | 61.531489 | 95.775852 | −34.69% | −35.77% to −34.30% | 0/21 |
| Brussels stores · All · 4c · SKV | [52815815135](https://github.com/FlorentCf/skarve/actions/runs/52815815135) | 36.006251 | 91.083601 | −60.57% | −60.80% to −60.16% | 0/21 |
| Brussels stores · All · 4c · SKV | [52815824835](https://github.com/FlorentCf/skarve/actions/runs/52815824835) | 24.849220 | 56.948395 | −56.43% | −56.65% to −55.96% | 0/21 |
| Brussels stores · All · 4c · SKV | [52815832670](https://github.com/FlorentCf/skarve/actions/runs/52815832670) | 26.459628 | 58.662007 | −55.18% | −55.48% to −54.75% | 0/21 |

[Brussels CSV](stores.csv) · [Earlier losses CSV](margins.csv) · [Main launches](launches.csv) · [Other store launches](extra-launches.csv) · [Direct launches](direct-launches.csv) · [Default SKV launches](grid-launches.csv)

## Three-worker changes since the previous review

Both versions were measured against the approved build on their own workers. These are the changes relative to that common reference. Absolute times from different runners are separate.

| Query | 8a91b07 | 755a6a7 | New simultaneous limits | Margin |
|---|---|---|---|---|
| Brussels stores · Last · 1c · SKV | −19.12% | −19.54% | −24.17% to −18.98% | Pass |
| Byte · Last · 1c · Direct | −26.84% | −30.21% | −30.42% to −27.73% | Pass |
| Byte · Spread · 4c · Direct | −44.75% | −43.53% | −44.37% to −42.85% | Pass |
| Noise · All · 1c · Direct | −32.22% | −35.55% | −36.53% to −32.32% | Pass |
| Noise · All · 4c · Direct | −29.04% | −29.86% | −30.42% to −29.36% | Pass |
| Noise · First · 4c · Direct | −19.00% | −18.72% | −19.52% to −18.32% | Pass |
| Noise · Spread · 4c · Direct | −19.59% | −18.97% | −19.53% to −18.42% | Pass |
| Smooth · Last · 4c · SKV | −2.63% | −0.76% | −3.20% to +0.98% | Pass |
| Noise · Last · 4c · SKV | −0.46% | −0.63% | −2.00% to +0.80% | Pass |

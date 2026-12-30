# Nine performance targets and five Brussels controls

[Verdict](README.md) · [Loss ledger](LOSSES.md) · [All timings](LAYOUTS.md) · [Rule](FOLLOWUP.md)

Each column compares its own candidate with `c49fa75` on the same worker. Lower is faster. The latest estimate combines 63 launch ratios. Its interval and each worker median must exclude a 5% slowdown. An open margin means the test did not establish that assurance.

**9 of 9 targets cleared.** The original four Brussels checks cleared in 4 cases. Brussels last on one CPU appears in both counts.

| Query | 516d5cc | 8a91b07 | Simultaneous limits | Over +5% | Margin |
|---|---|---|---|---|---|
| Brussels stores · Last · 1c · SKV | +4.48% | −19.12% | −19.44% to −18.12% | 0/63 | Pass |
| Byte · Last · 1c · Direct | +15.21% | −26.84% | −27.42% to −26.57% | 0/63 | Pass |
| Byte · Spread · 4c · Direct | +7.39% / +7.63% | −44.75% | −45.39% to −43.88% | 0/63 | Pass |
| Noise · All · 1c · Direct | +11.01% | −32.22% | −32.38% to −32.03% | 0/63 | Pass |
| Noise · All · 4c · Direct | +8.41% | −29.04% | −29.62% to −28.77% | 0/63 | Pass |
| Noise · First · 4c · Direct | +11.66% | −19.00% | −19.75% to −18.55% | 0/63 | Pass |
| Noise · Spread · 4c · Direct | +11.05% | −19.59% | −20.19% to −18.69% | 0/63 | Pass |
| Smooth · Last · 4c · SKV | +18.34% | −2.63% | −4.00% to −0.18% | 2/63 | Pass |
| Noise · Last · 4c · SKV | +11.17% | −0.46% | −2.11% to +0.75% | 6/63 | Pass |

The two earlier estimates for byte spread are the two additional Direct workers. Both corresponding jobs are kept for every new small-grid test. [Archived medians](../LOSSES.md) · [Archived store jobs](../LAYOUTS.md)

## Five other Brussels settings

Keep three 4-CPU queries that had recovered on the previous build. All bands at each CPU count are controls.

| Query | 516d5cc | 8a91b07 | Simultaneous limits | Over +5% | Margin |
|---|---|---|---|---|---|
| Brussels stores · Last · 4c · SKV | −6.67% | −24.37% | −24.91% to −23.99% | 0/63 | Pass |
| Brussels stores · First · 4c · SKV | −43.25% | −48.15% | −48.51% to −47.70% | 0/63 | Pass |
| Brussels stores · Spread · 4c · SKV | −43.11% | −47.83% | −48.48% to −47.57% | 0/63 | Pass |
| Brussels stores · All · 1c · SKV | −34.28% | −36.03% | −36.35% to −35.69% | 0/63 | Pass |
| Brussels stores · All · 4c · SKV | −55.82% | −55.98% | −56.15% to −55.79% | 0/63 | Pass |

## Each worker separately

Times are medians of the 21 process medians in milliseconds. The paired change uses nine matched ratios per launch and then the median across launches. Dividing the two time columns may produce a different number. Limits below use the same family size as the corresponding primary test. The release rule uses each worker’s median and the combined interval.

| Query | Worker | 8a91b07 ms | c49fa75 ms | Paired change | Limits | Over +5% |
|---|---|---|---|---|---|---|
| Brussels stores · Last · 1c · SKV | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 10.666729 | 13.321907 | −19.34% | −20.61% to −18.68% | 0/21 |
| Brussels stores · Last · 1c · SKV | [52794848712](https://github.com/FlorentCf/skarve/actions/runs/52794848712) | 11.303775 | 13.719283 | −17.28% | −18.12% to −16.43% | 0/21 |
| Brussels stores · Last · 1c · SKV | [52794856781](https://github.com/FlorentCf/skarve/actions/runs/52794856781) | 10.425019 | 12.969004 | −19.26% | −20.36% to −18.78% | 0/21 |
| Byte · Last · 1c · Direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.633552 | 3.561210 | −26.89% | −28.06% to −25.82% | 0/21 |
| Byte · Last · 1c · Direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 4.523178 | 6.244504 | −26.81% | −28.02% to −25.99% | 0/21 |
| Byte · Last · 1c · Direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 3.615845 | 4.887768 | −26.71% | −27.63% to −25.83% | 0/21 |
| Byte · Spread · 4c · Direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.369464 | 4.200523 | −43.06% | −44.21% to −42.07% | 0/21 |
| Byte · Spread · 4c · Direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 4.059480 | 7.405643 | −46.00% | −47.42% to −43.98% | 0/21 |
| Byte · Spread · 4c · Direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 3.195454 | 5.823515 | −44.99% | −45.90% to −43.88% | 0/21 |
| Noise · All · 1c · Direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 17.103038 | 25.259820 | −32.43% | −33.04% to −32.01% | 0/21 |
| Noise · All · 1c · Direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 31.390004 | 46.347037 | −32.25% | −32.69% to −32.07% | 0/21 |
| Noise · All · 1c · Direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 24.628708 | 36.244992 | −31.95% | −32.22% to −31.65% | 0/21 |
| Noise · All · 4c · Direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 10.314797 | 14.698242 | −29.38% | −31.34% to −28.56% | 0/21 |
| Noise · All · 4c · Direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 18.573168 | 26.472000 | −28.98% | −30.27% to −28.70% | 0/21 |
| Noise · All · 4c · Direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 14.682106 | 20.753451 | −28.73% | −30.55% to −27.84% | 0/21 |
| Noise · First · 4c · Direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 9.723275 | 12.053661 | −19.24% | −20.92% to −17.83% | 0/21 |
| Noise · First · 4c · Direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 17.685472 | 22.028658 | −19.00% | −20.52% to −17.67% | 0/21 |
| Noise · First · 4c · Direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 13.977341 | 17.111102 | −18.86% | −20.28% to −17.68% | 0/21 |
| Noise · Spread · 4c · Direct | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 9.786774 | 12.190385 | −20.19% | −21.28% to −18.84% | 0/21 |
| Noise · Spread · 4c · Direct | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 17.870435 | 22.007979 | −18.88% | −20.76% to −17.50% | 0/21 |
| Noise · Spread · 4c · Direct | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 14.028895 | 17.142571 | −19.31% | −20.23% to −17.20% | 0/21 |
| Smooth · Last · 4c · SKV | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.260713 | 1.279135 | −1.39% | −4.59% to +3.53% | 1/21 |
| Smooth · Last · 4c · SKV | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 2.038331 | 2.120163 | −3.36% | −6.19% to +0.82% | 0/21 |
| Smooth · Last · 4c · SKV | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 1.532338 | 1.621979 | −2.74% | −5.77% to +1.69% | 1/21 |
| Noise · Last · 4c · SKV | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.528316 | 1.544079 | −1.18% | −6.03% to +4.29% | 3/21 |
| Noise · Last · 4c · SKV | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 2.379077 | 2.423663 | −0.16% | −2.26% to +2.67% | 1/21 |
| Noise · Last · 4c · SKV | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 1.963743 | 1.961130 | −1.32% | −6.43% to +3.59% | 2/21 |
| Brussels stores · Last · 4c · SKV | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 4.998293 | 6.699489 | −24.37% | −26.08% to −23.73% | 0/21 |
| Brussels stores · Last · 4c · SKV | [52794848712](https://github.com/FlorentCf/skarve/actions/runs/52794848712) | 5.126010 | 6.784546 | −24.32% | −25.72% to −23.45% | 0/21 |
| Brussels stores · Last · 4c · SKV | [52794856781](https://github.com/FlorentCf/skarve/actions/runs/52794856781) | 5.110767 | 6.780429 | −24.56% | −25.19% to −23.33% | 0/21 |
| Brussels stores · First · 4c · SKV | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 9.257701 | 18.102987 | −48.58% | −49.13% to −48.42% | 0/21 |
| Brussels stores · First · 4c · SKV | [52794848712](https://github.com/FlorentCf/skarve/actions/runs/52794848712) | 9.651249 | 18.503656 | −47.96% | −48.27% to −47.43% | 0/21 |
| Brussels stores · First · 4c · SKV | [52794856781](https://github.com/FlorentCf/skarve/actions/runs/52794856781) | 9.666003 | 18.513086 | −47.49% | −48.29% to −46.87% | 0/21 |
| Brussels stores · Spread · 4c · SKV | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 9.347443 | 18.218349 | −48.69% | −49.01% to −47.76% | 0/21 |
| Brussels stores · Spread · 4c · SKV | [52794848712](https://github.com/FlorentCf/skarve/actions/runs/52794848712) | 9.655804 | 18.558123 | −47.96% | −48.48% to −47.37% | 0/21 |
| Brussels stores · Spread · 4c · SKV | [52794856781](https://github.com/FlorentCf/skarve/actions/runs/52794856781) | 9.715963 | 18.491236 | −47.25% | −47.83% to −46.76% | 0/21 |
| Brussels stores · All · 1c · SKV | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 57.896528 | 90.545960 | −36.35% | −36.71% to −35.69% | 0/21 |
| Brussels stores · All · 1c · SKV | [52794848712](https://github.com/FlorentCf/skarve/actions/runs/52794848712) | 59.631039 | 92.314081 | −36.10% | −36.38% to −35.32% | 0/21 |
| Brussels stores · All · 1c · SKV | [52794856781](https://github.com/FlorentCf/skarve/actions/runs/52794856781) | 57.967782 | 89.901755 | −35.82% | −36.50% to −35.52% | 0/21 |
| Brussels stores · All · 4c · SKV | [52794840585](https://github.com/FlorentCf/skarve/actions/runs/52794840585) | 24.999187 | 57.109267 | −56.39% | −56.57% to −56.13% | 0/21 |
| Brussels stores · All · 4c · SKV | [52794848712](https://github.com/FlorentCf/skarve/actions/runs/52794848712) | 25.513423 | 57.982517 | −55.81% | −56.05% to −55.61% | 0/21 |
| Brussels stores · All · 4c · SKV | [52794856781](https://github.com/FlorentCf/skarve/actions/runs/52794856781) | 25.616003 | 57.951234 | −55.76% | −56.15% to −55.49% | 0/21 |

[Brussels CSV](stores.csv) · [Earlier losses CSV](margins.csv) · [Main launches](launches.csv) · [Other store launches](extra-launches.csv) · [Direct launches](direct-launches.csv) · [Default SKV launches](grid-launches.csv)

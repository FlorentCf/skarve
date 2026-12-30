# Direct reads and small-grid SKV

[Decision](README.md) · [Earlier worker medians](../DIRECT_RESULTS.md) · [Eight former regressions](TARGETS.md) · [All counters](counters.csv) · [Unabridged main repeats](signals.csv)

The main repeat, A and B all measured the same 24 settings on each path. The extra workers are independent allocations for Direct and SKV. Each set of 24 has its own simultaneous intervals. Read bytes are the process’s logical reads, including hits. The counters alone cannot identify a disk bottleneck or establish the number of tile decodes. CPU time is total process time across workers.

## Did the extra 31.79% of logical reads persist?

On the earlier build the main repeat read 10,186,345 vs 7,729,468 bytes for each of three four-CPU pixel-interleaved LZW queries. The corresponding observations follow.

| Noise query | Worker | 8a91b07 bytes | c49fa75 bytes | Read change | Time change |
|---|---|---|---|---|---|
| All | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 7729468 | 7729468 | +0.00% | −29.38% |
| First | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 7729468 | 7729468 | +0.00% | −19.24% |
| Spread | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 7729468 | 7729468 | +0.00% | −20.19% |
| All | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 7729468 | 7729468 | +0.00% | −28.98% |
| First | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 7729468 | 7729468 | +0.00% | −19.00% |
| Spread | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 7729468 | 7729468 | +0.00% | −18.88% |
| All | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 7729468 | 7729468 | +0.00% | −28.73% |
| First | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 7729468 | 7729468 | +0.00% | −18.86% |
| Spread | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 7729468 | 7729468 | +0.00% | −19.31% |

## Direct TIFF

| Query | Run | 8a91b07 ms | c49fa75 ms | Paired change | Limits | Result | CPU ms, new / old | Read bytes, new / old |
|---|---|---|---|---|---|---|---|---|
| Byte · All · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.963688 | 8.906590 | −54.73% | −56.31% to −51.59% | win | 3.9501 / 8.9101 | 564292 / 564292 |
| Byte · All · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 6.975566 | 15.463106 | −55.30% | −55.78% to −54.12% | win | 6.9713 / 15.4292 | 564292 / 564292 |
| Byte · All · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 5.532565 | 12.121664 | −54.00% | −54.93% to −53.65% | win | 5.5267 / 12.0849 | 564292 / 564292 |
| Byte · All · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.432089 | 4.878058 | −49.75% | −51.75% to −48.19% | win | 6.3323 / 14.8364 | 564292 / 564292 |
| Byte · All · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 4.270144 | 8.647316 | −51.05% | −52.09% to −48.19% | win | 11.1046 / 28.0765 | 564292 / 564292 |
| Byte · All · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 3.285564 | 6.753140 | −50.98% | −52.19% to −49.32% | win | 8.7291 / 21.7550 | 564292 / 564292 |
| Byte · First · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.561842 | 7.464989 | −51.22% | −52.63% to −50.05% | win | 3.5572 / 7.4673 | 564292 / 564292 |
| Byte · First · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 6.192465 | 12.968016 | −52.19% | −52.66% to −51.44% | win | 6.1599 / 12.9368 | 564292 / 564292 |
| Byte · First · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 4.975877 | 10.241781 | −51.34% | −51.83% to −50.95% | win | 4.9542 / 10.2263 | 564292 / 564292 |
| Byte · First · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.381832 | 4.186074 | −43.27% | −44.22% to −39.91% | win | 5.7867 / 12.7305 | 564292 / 564292 |
| Byte · First · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 4.055946 | 7.469949 | −45.90% | −46.77% to −44.53% | win | 10.1806 / 23.5883 | 564292 / 564292 |
| Byte · First · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 3.245615 | 5.862368 | −45.19% | −46.61% to −44.27% | win | 7.9006 / 18.3741 | 564292 / 564292 |
| Byte · Last · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.633552 | 3.561210 | −26.89% | −28.09% to −25.58% | win | 2.6138 / 3.5549 | 564291 / 564291 |
| Byte · Last · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 4.523178 | 6.244504 | −26.81% | −28.02% to −25.99% | win | 4.4943 / 6.2117 | 564291 / 564291 |
| Byte · Last · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 3.615845 | 4.887768 | −26.71% | −27.63% to −25.83% | win | 3.5979 / 4.8718 | 564291 / 564291 |
| Byte · Last · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.904333 | 2.373520 | −20.14% | −24.02% to −12.24% | win | 4.3668 / 5.9492 | 564291 / 564291 |
| Byte · Last · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 3.103843 | 3.952412 | −21.15% | −26.61% to −19.84% | win | 7.5775 / 10.6951 | 564291 / 564291 |
| Byte · Last · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 2.459983 | 3.025728 | −20.17% | −23.38% to −17.72% | win | 5.8542 / 8.2960 | 564291 / 564291 |
| Byte · Spread · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.595934 | 7.303597 | −51.89% | −52.55% to −49.99% | win | 3.5944 / 7.2894 | 564292 / 564292 |
| Byte · Spread · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 6.227705 | 12.972807 | −51.84% | −52.32% to −51.41% | win | 6.2044 / 12.9734 | 564292 / 564292 |
| Byte · Spread · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 5.005141 | 10.225603 | −51.16% | −51.89% to −50.30% | win | 4.9679 / 10.2067 | 564292 / 564292 |
| Byte · Spread · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.369464 | 4.200523 | −43.06% | −45.39% to −41.99% | win | 5.7273 / 12.7058 | 564292 / 564292 |
| Byte · Spread · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 4.059480 | 7.405643 | −46.00% | −47.42% to −43.98% | win | 10.1900 / 23.6778 | 564292 / 564292 |
| Byte · Spread · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 3.195454 | 5.823515 | −44.99% | −45.90% to −43.88% | win | 7.8397 / 18.3912 | 564292 / 564292 |
| Noise · All · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 17.103038 | 25.259820 | −32.43% | −33.10% to −31.89% | win | 17.0656 / 25.2631 | 7729468 / 7729468 |
| Noise · All · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 31.390004 | 46.347037 | −32.25% | −32.69% to −32.07% | win | 31.3695 / 46.3050 | 7729468 / 7729468 |
| Noise · All · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 24.628708 | 36.244992 | −31.95% | −32.22% to −31.65% | win | 24.6199 / 36.2123 | 7729468 / 7729468 |
| Noise · All · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 10.314797 | 14.698242 | −29.38% | −31.38% to −28.48% | win | 33.3244 / 47.9588 | 7729468 / 7729468 |
| Noise · All · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 18.573168 | 26.472000 | −28.98% | −30.27% to −28.70% | win | 63.1838 / 88.8980 | 7729468 / 7729468 |
| Noise · All · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 14.682106 | 20.753451 | −28.73% | −30.55% to −27.84% | win | 49.5394 / 69.1035 | 7729468 / 7729468 |
| Noise · First · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 19.138627 | 21.167964 | −12.99% | −22.02% to −8.21% | win | 19.1003 / 21.1422 | 7729468 / 7729468 |
| Noise · First · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 34.577144 | 43.160607 | −20.06% | −20.71% to −10.42% | win | 34.5632 / 43.1404 | 7729468 / 7729468 |
| Noise · First · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 27.324369 | 30.155888 | −10.70% | −20.04% to −9.17% | win | 27.2838 / 30.1334 | 7729468 / 7729468 |
| Noise · First · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 9.723275 | 12.053661 | −19.24% | −21.01% to −17.77% | win | 31.8732 / 41.1730 | 7729468 / 7729468 |
| Noise · First · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 17.685472 | 22.028658 | −19.00% | −20.52% to −17.67% | win | 60.3123 / 76.5897 | 7729468 / 7729468 |
| Noise · First · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 13.977341 | 17.111102 | −18.86% | −20.28% to −17.68% | win | 47.3113 / 59.5783 | 7729468 / 7729468 |
| Noise · Last · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 18.562279 | 20.099247 | −7.42% | −8.15% to −6.82% | win | 18.5447 / 20.1018 | 7729467 / 7729467 |
| Noise · Last · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 33.457904 | 35.495482 | −5.86% | −6.38% to −5.62% | win | 33.4671 / 35.4647 | 7729467 / 7729467 |
| Noise · Last · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 26.397036 | 28.017603 | −5.87% | −6.13% to −5.36% | win | 26.4032 / 27.9949 | 7729467 / 7729467 |
| Noise · Last · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 9.938363 | 11.370431 | −12.77% | −16.76% to −9.64% | win | 28.9198 / 31.3455 | 7729467 / 7729467 |
| Noise · Last · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 18.081896 | 20.356433 | −11.35% | −12.73% to −9.95% | win | 55.0076 / 58.5441 | 7729467 / 7729467 |
| Noise · Last · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 14.152386 | 16.089889 | −12.09% | −13.11% to −9.99% | win | 43.1056 / 46.0716 | 7729467 / 7729467 |
| Noise · Spread · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 19.159801 | 21.741344 | −15.36% | −21.81% to −8.33% | win | 19.1629 / 21.7025 | 7729468 / 7729468 |
| Noise · Spread · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 34.584508 | 39.178419 | −19.65% | −20.31% to −10.65% | win | 34.5593 / 39.1863 | 7729468 / 7729468 |
| Noise · Spread · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 27.311575 | 30.305723 | −19.20% | −20.32% to −9.02% | win | 27.2771 / 30.2759 | 7729468 / 7729468 |
| Noise · Spread · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 9.786774 | 12.190385 | −20.19% | −21.72% to −17.66% | win | 31.9266 / 40.9390 | 7729468 / 7729468 |
| Noise · Spread · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 17.870435 | 22.007979 | −18.88% | −20.76% to −17.50% | win | 60.4201 / 76.3244 | 7729468 / 7729468 |
| Noise · Spread · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 14.028895 | 17.142571 | −19.31% | −20.23% to −17.20% | win | 47.2485 / 59.6645 | 7729468 / 7729468 |
| Smooth · All · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 10.291713 | 10.358103 | −1.77% | −2.64% to −0.63% | equivalent | 10.2548 / 10.3298 | 2480674 / 2480674 |
| Smooth · All · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 17.718996 | 17.769175 | +0.03% | −0.55% to +0.58% | equivalent | 17.7134 / 17.7385 | 2480674 / 2480674 |
| Smooth · All · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 14.061446 | 14.056874 | −0.09% | −0.67% to +0.78% | equivalent | 14.0328 / 14.0186 | 2480674 / 2480674 |
| Smooth · All · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 6.033531 | 6.253113 | −1.75% | −9.99% to +0.66% | inconclusive | 18.1351 / 19.6996 | 2480674 / 2480674 |
| Smooth · All · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 10.414887 | 10.751455 | −3.20% | −5.90% to −1.35% | inconclusive | 32.6318 / 35.3532 | 2480674 / 2480674 |
| Smooth · All · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 8.089003 | 8.505382 | −5.33% | −7.07% to −1.08% | inconclusive | 25.5942 / 27.5306 | 2480674 / 2480674 |
| Smooth · First · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 5.151079 | 5.293976 | −1.90% | −4.20% to −0.12% | equivalent | 5.1303 / 5.2744 | 1194311 / 1194311 |
| Smooth · First · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 9.070705 | 9.097677 | −0.11% | −0.46% to +0.61% | equivalent | 9.0643 / 9.0833 | 1194311 / 1194311 |
| Smooth · First · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 7.220592 | 7.262138 | −0.12% | −1.18% to +0.93% | equivalent | 7.2170 / 7.2284 | 1194311 / 1194311 |
| Smooth · First · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.340340 | 3.394155 | −1.10% | −6.07% to +2.00% | inconclusive | 9.3722 / 9.9453 | 1194311 / 1194311 |
| Smooth · First · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 5.744129 | 5.929224 | −3.10% | −6.50% to −0.43% | inconclusive | 16.5577 / 17.6584 | 1194311 / 1194311 |
| Smooth · First · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 4.549559 | 4.679863 | −3.14% | −4.71% to −1.04% | equivalent | 12.5531 / 13.8415 | 1194311 / 1194311 |
| Smooth · Last · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.238026 | 2.313860 | −3.19% | −5.02% to −0.62% | inconclusive | 2.2254 / 2.2976 | 422183 / 422183 |
| Smooth · Last · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 3.954427 | 3.943899 | −0.17% | −1.55% to +0.89% | equivalent | 3.9267 / 3.9243 | 422183 / 422183 |
| Smooth · Last · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 3.079529 | 3.069346 | +0.28% | −0.85% to +1.05% | equivalent | 3.0648 / 3.0349 | 422183 / 422183 |
| Smooth · Last · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.757391 | 1.751426 | −0.01% | −3.46% to +5.82% | inconclusive | 3.7464 / 3.7925 | 422183 / 422183 |
| Smooth · Last · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 2.865370 | 2.861274 | +1.32% | −3.20% to +4.74% | equivalent | 6.5299 / 6.4361 | 422183 / 422183 |
| Smooth · Last · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 2.246187 | 2.247359 | −0.14% | −3.20% to +2.84% | equivalent | 5.0734 / 5.0145 | 422183 / 422183 |
| Smooth · Spread · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 5.168145 | 5.298412 | −2.05% | −2.87% to −0.68% | equivalent | 5.1505 / 5.2687 | 1193948 / 1193948 |
| Smooth · Spread · 1c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 9.130839 | 9.089796 | −0.09% | −0.78% to +0.66% | equivalent | 9.1065 / 9.0703 | 1193948 / 1193948 |
| Smooth · Spread · 1c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 7.279232 | 7.236936 | +0.29% | −0.75% to +0.87% | equivalent | 7.2450 / 7.2132 | 1193948 / 1193948 |
| Smooth · Spread · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.401600 | 3.461296 | −2.69% | −4.49% to +0.44% | equivalent | 9.3024 / 10.1080 | 1193948 / 1193948 |
| Smooth · Spread · 4c | [52792799513](https://github.com/FlorentCf/skarve/actions/runs/52792799513) | 5.716769 | 5.925278 | −2.50% | −3.77% to −0.32% | equivalent | 16.3506 / 17.9044 | 1193948 / 1193948 |
| Smooth · Spread · 4c | [52792810853](https://github.com/FlorentCf/skarve/actions/runs/52792810853) | 4.551460 | 4.707983 | −3.02% | −5.42% to −1.56% | inconclusive | 12.7864 / 13.9913 | 1193948 / 1193948 |

## Automatic SKV

| Query | Run | 8a91b07 ms | c49fa75 ms | Paired change | Limits | Result | CPU ms, new / old | Read bytes, new / old |
|---|---|---|---|---|---|---|---|---|
| Byte · All · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 3.044132 | 4.423562 | −31.20% | −40.67% to −25.05% | win | 3.0255 / 4.4027 | 296511 / 296511 |
| Byte · All · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 4.449106 | 7.209062 | −37.46% | −39.88% to −29.49% | win | 4.4523 / 7.2061 | 296511 / 296511 |
| Byte · All · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 4.130795 | 5.942415 | −31.08% | −40.28% to −25.68% | win | 4.1336 / 5.9421 | 296511 / 296511 |
| Byte · All · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.030944 | 2.762592 | −26.08% | −29.21% to −23.15% | win | 4.3710 / 7.2554 | 296511 / 296511 |
| Byte · All · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 3.125990 | 4.575070 | −31.78% | −33.12% to −29.66% | win | 7.1688 / 12.9340 | 296511 / 296511 |
| Byte · All · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 2.639248 | 3.694293 | −29.57% | −31.78% to −27.08% | win | 5.8626 / 10.2049 | 296511 / 296511 |
| Byte · First · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.905482 | 3.592504 | −18.86% | −19.82% to −16.57% | win | 2.8822 / 3.5710 | 274078 / 274078 |
| Byte · First · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 4.514040 | 5.700126 | −20.66% | −21.50% to −18.99% | win | 4.4883 / 5.6867 | 274078 / 274078 |
| Byte · First · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 3.723486 | 4.721837 | −21.12% | −22.12% to −19.97% | win | 3.7147 / 4.6985 | 274078 / 274078 |
| Byte · First · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.892266 | 2.421053 | −21.31% | −24.07% to −17.61% | win | 3.9666 / 5.9301 | 274078 / 274078 |
| Byte · First · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 2.939116 | 3.997553 | −26.56% | −29.26% to −23.90% | win | 6.4247 / 10.8408 | 274078 / 274078 |
| Byte · First · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 2.399004 | 3.179174 | −24.40% | −27.78% to −22.40% | win | 5.1542 / 8.1985 | 274078 / 274078 |
| Byte · Last · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.554765 | 1.579215 | −1.92% | −4.98% to +1.60% | inconclusive | 1.5366 / 1.5607 | 207002 / 207002 |
| Byte · Last · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 2.545195 | 2.562495 | −0.68% | −2.19% to +1.02% | equivalent | 2.5250 / 2.5415 | 207002 / 207002 |
| Byte · Last · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 2.061908 | 2.061087 | +0.27% | −1.59% to +2.79% | equivalent | 2.0404 / 2.0401 | 207002 / 207002 |
| Byte · Last · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.154611 | 1.138427 | −2.08% | −5.12% to +4.18% | inconclusive | 2.1568 / 2.1945 | 207002 / 207003 |
| Byte · Last · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 1.882660 | 1.953400 | −1.48% | −4.72% to +2.29% | equivalent | 3.7842 / 3.8347 | 207003 / 207003 |
| Byte · Last · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 1.447042 | 1.467913 | −1.47% | −4.91% to +4.77% | inconclusive | 2.8285 / 2.8548 | 207003 / 207003 |
| Byte · Spread · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.913074 | 3.549504 | −17.91% | −19.93% to −13.76% | win | 2.9009 / 3.5405 | 274099 / 274099 |
| Byte · Spread · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 4.629295 | 5.737691 | −19.62% | −21.31% to −18.26% | win | 4.5964 / 5.7201 | 274099 / 274099 |
| Byte · Spread · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 3.801701 | 4.724300 | −20.72% | −21.35% to −18.44% | win | 3.7660 / 4.6916 | 274099 / 274099 |
| Byte · Spread · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.940427 | 2.403886 | −19.29% | −22.87% to −16.55% | win | 4.0089 / 6.0001 | 274099 / 274099 |
| Byte · Spread · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 2.972582 | 3.951620 | −25.80% | −27.25% to −23.74% | win | 6.5413 / 10.8350 | 274099 / 274099 |
| Byte · Spread · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 2.414968 | 3.172414 | −24.75% | −26.72% to −22.84% | win | 5.2266 / 8.4064 | 274099 / 274099 |
| Noise · All · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 13.907747 | 14.738120 | −5.88% | −7.01% to −4.83% | win | 13.8731 / 14.7244 | 5857740 / 5857740 |
| Noise · All · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 20.496498 | 22.463543 | −8.33% | −9.23% to −7.44% | win | 20.4999 / 22.4378 | 5857740 / 5857740 |
| Noise · All · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 17.921293 | 19.322739 | −7.11% | −7.81% to −6.30% | win | 17.9239 / 19.3082 | 5857740 / 5857740 |
| Noise · All · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 7.135984 | 6.826929 | +2.12% | −1.55% to +7.23% | inconclusive | 17.0356 / 21.1206 | 5857740 / 5857740 |
| Noise · All · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 10.844911 | 11.084325 | −3.56% | −5.70% to −0.66% | inconclusive | 27.7435 / 36.7242 | 5857740 / 5857740 |
| Noise · All · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 9.419007 | 9.229995 | +1.40% | −4.78% to +3.37% | inconclusive | 23.2495 / 30.1084 | 5857740 / 5857740 |
| Noise · First · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 8.091642 | 8.668035 | −5.16% | −26.29% to −3.93% | inconclusive | 8.0684 / 8.6674 | 3426631 / 3426631 |
| Noise · First · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 12.595873 | 13.580133 | −7.35% | −9.14% to −5.98% | win | 12.5581 / 13.5651 | 3426631 / 3426631 |
| Noise · First · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 10.910811 | 11.627541 | −6.20% | −10.76% to −4.97% | win | 10.9067 / 11.6341 | 3426631 / 3426631 |
| Noise · First · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.390849 | 4.386047 | +1.89% | −4.60% to +5.23% | inconclusive | 10.7122 / 12.8173 | 3426631 / 3426631 |
| Noise · First · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 6.764466 | 6.927336 | −3.50% | −7.66% to +0.28% | inconclusive | 17.3837 / 21.2765 | 3426631 / 3426631 |
| Noise · First · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 5.660560 | 5.724665 | −1.50% | −5.65% to +1.78% | inconclusive | 14.4541 / 17.4314 | 3426631 / 3426631 |
| Noise · Last · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.936589 | 2.957951 | −0.40% | −1.82% to +1.30% | equivalent | 2.9268 / 2.9364 | 994820 / 994820 |
| Noise · Last · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 4.543352 | 4.553932 | +0.01% | −0.81% to +1.45% | equivalent | 4.5261 / 4.5337 | 994820 / 994820 |
| Noise · Last · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 3.854849 | 3.861952 | +0.43% | −1.23% to +1.67% | equivalent | 3.8412 / 3.8428 | 994820 / 994820 |
| Noise · Last · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.528316 | 1.544079 | −1.18% | −7.27% to +5.70% | inconclusive | 3.4943 / 3.5156 | 994820 / 994820 |
| Noise · Last · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 2.379077 | 2.423663 | −0.16% | −2.26% to +2.67% | equivalent | 5.8806 / 5.9234 | 994820 / 994820 |
| Noise · Last · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 1.963743 | 1.961130 | −1.32% | −6.43% to +3.59% | inconclusive | 4.7631 / 4.8225 | 994820 / 994820 |
| Noise · Spread · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 8.251276 | 8.762722 | −4.95% | −16.85% to −2.67% | inconclusive | 8.2226 / 8.7558 | 3426478 / 3426478 |
| Noise · Spread · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 12.304236 | 13.648622 | −10.07% | −22.11% to −6.87% | win | 12.2590 / 13.6476 | 3426478 / 3426478 |
| Noise · Spread · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 10.969718 | 11.641001 | −5.64% | −9.76% to −4.19% | inconclusive | 10.9489 / 11.6141 | 3426478 / 3426478 |
| Noise · Spread · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.432286 | 4.394510 | +0.58% | −3.78% to +3.76% | equivalent | 10.5865 / 12.7673 | 3426478 / 3426478 |
| Noise · Spread · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 6.749510 | 6.949985 | −5.32% | −7.39% to −1.08% | inconclusive | 17.2966 / 21.6823 | 3426478 / 3426478 |
| Noise · Spread · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 5.680580 | 5.742631 | −1.60% | −4.39% to +3.13% | equivalent | 14.3454 / 17.5196 | 3426478 / 3426478 |
| Smooth · All · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 7.906806 | 9.350660 | −15.94% | −22.43% to −13.80% | win | 7.8678 / 9.3386 | 309757 / 309757 |
| Smooth · All · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 11.427136 | 14.369958 | −19.48% | −30.07% to −18.39% | win | 11.4106 / 14.3506 | 309757 / 309757 |
| Smooth · All · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 9.930907 | 12.097022 | −18.20% | −31.64% to −15.87% | win | 9.9169 / 12.0755 | 309757 / 309757 |
| Smooth · All · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.545387 | 5.615481 | −18.83% | −21.68% to −14.17% | win | 12.4080 / 16.5556 | 309757 / 309757 |
| Smooth · All · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 7.035548 | 9.253116 | −25.38% | −26.57% to −23.12% | win | 20.3636 / 30.1199 | 309757 / 309757 |
| Smooth · All · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 5.542646 | 7.312834 | −23.08% | −26.72% to −21.04% | win | 15.7191 / 23.1339 | 309757 / 309757 |
| Smooth · First · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.269363 | 4.931385 | −14.36% | −15.62% to −11.94% | win | 4.2611 / 4.9112 | 241486 / 241486 |
| Smooth · First · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 6.452055 | 7.710667 | −16.51% | −17.22% to −15.27% | win | 6.4138 / 7.6851 | 241486 / 241486 |
| Smooth · First · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 5.414600 | 6.406416 | −16.06% | −17.30% to −14.49% | win | 5.3975 / 6.3976 | 241486 / 241486 |
| Smooth · First · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.567133 | 2.974968 | −14.17% | −19.29% to −12.05% | win | 6.0529 / 7.9840 | 241486 / 241486 |
| Smooth · First · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 3.945803 | 4.884401 | −19.77% | −21.18% to −17.71% | win | 10.2828 / 14.4153 | 241486 / 241486 |
| Smooth · First · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 3.158303 | 3.821730 | −17.38% | −21.41% to −14.27% | win | 7.9430 / 11.0183 | 241486 / 241486 |
| Smooth · Last · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.011244 | 2.018074 | −1.28% | −3.19% to +1.69% | equivalent | 2.0126 / 2.0027 | 198146 / 198146 |
| Smooth · Last · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 3.152957 | 3.140707 | +0.54% | −0.97% to +2.31% | equivalent | 3.1521 / 3.1292 | 198146 / 198146 |
| Smooth · Last · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 2.577306 | 2.547212 | +0.50% | −0.74% to +3.05% | equivalent | 2.5691 / 2.5262 | 198146 / 198146 |
| Smooth · Last · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 1.260713 | 1.279135 | −1.39% | −4.65% to +3.81% | equivalent | 2.6116 / 2.6647 | 198147 / 198146 |
| Smooth · Last · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 2.038331 | 2.120163 | −3.36% | −6.19% to +0.82% | inconclusive | 4.6232 / 4.6724 | 198147 / 198146 |
| Smooth · Last · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 1.532338 | 1.621979 | −2.74% | −5.77% to +1.69% | inconclusive | 3.4040 / 3.4481 | 198146 / 198146 |
| Smooth · Spread · 1c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 4.189479 | 4.891968 | −14.92% | −15.79% to −13.71% | win | 4.1796 / 4.8757 | 239861 / 239861 |
| Smooth · Spread · 1c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 6.389686 | 7.661820 | −16.89% | −17.30% to −16.18% | win | 6.3692 / 7.6334 | 239861 / 239861 |
| Smooth · Spread · 1c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 5.316873 | 6.342865 | −16.24% | −16.74% to −15.30% | win | 5.2959 / 6.3315 | 239861 / 239861 |
| Smooth · Spread · 4c | [52792788355](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.536286 | 2.963550 | −17.20% | −19.56% to −11.08% | win | 5.9525 / 8.0363 | 239861 / 239861 |
| Smooth · Spread · 4c | [52792821091](https://github.com/FlorentCf/skarve/actions/runs/52792821091) | 3.975825 | 4.832209 | −19.32% | −20.68% to −17.08% | win | 10.2886 / 14.3698 | 239861 / 239861 |
| Smooth · Spread · 4c | [52792834088](https://github.com/FlorentCf/skarve/actions/runs/52792834088) | 3.221707 | 3.878935 | −18.82% | −21.57% to −14.77% | win | 7.9600 / 10.9336 | 239861 / 239861 |

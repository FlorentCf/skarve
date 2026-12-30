# Direct reads and small-grid SKV

[Decision](README.md) · [Earlier worker medians](../../DIRECT_RESULTS.md) · [Eight former regressions](TARGETS.md) · [All counters](counters.csv) · [Unabridged main repeats](signals.csv)

The main repeat, A and B all measured the same 24 settings on each path. The extra workers are independent allocations for Direct and SKV. Each set of 24 has its own simultaneous intervals. Read bytes are the process’s logical reads, including hits. The counters alone cannot identify a disk bottleneck or establish the number of tile decodes. CPU time is total process time across workers.

## Did the extra 31.79% of logical reads persist?

On the earlier build the main repeat read 10,186,345 vs 7,729,468 bytes for each of three four-CPU pixel-interleaved LZW queries. The corresponding observations follow.

| Noise query | Worker | 755a6a7 bytes | c49fa75 bytes | Read change | Time change |
|---|---|---|---|---|---|
| All | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 7729468 | 7729468 | +0.00% | −28.96% |
| First | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 7729468 | 7729468 | +0.00% | −17.77% |
| Spread | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 7729468 | 7729468 | +0.00% | −18.31% |
| All | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 7729468 | 7729468 | +0.00% | −30.28% |
| First | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 7729468 | 7729468 | +0.00% | −19.27% |
| Spread | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 7729468 | 7729468 | +0.00% | −19.16% |
| All | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 7729468 | 7729468 | +0.00% | −30.84% |
| First | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 7729468 | 7729468 | +0.00% | −20.07% |
| Spread | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 7729468 | 7729468 | +0.00% | −19.59% |

## Direct TIFF

| Query | Run | 755a6a7 ms | c49fa75 ms | Paired change | Limits | Result | CPU ms, new / old | Read bytes, new / old |
|---|---|---|---|---|---|---|---|---|
| Byte · All · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.412353 | 11.988207 | −55.05% | −56.34% to −53.53% | win | 5.3712 / 11.9643 | 564292 / 564292 |
| Byte · All · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 4.925468 | 11.848039 | −58.63% | −59.19% to −57.96% | win | 4.9017 / 11.8227 | 564292 / 564292 |
| Byte · All · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 4.661170 | 11.557587 | −59.61% | −59.77% to −59.21% | win | 4.6439 / 11.5336 | 564292 / 564292 |
| Byte · All · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.449972 | 6.908786 | −50.17% | −51.32% to −48.12% | win | 8.9818 / 21.8213 | 564292 / 564292 |
| Byte · All · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 3.115025 | 6.001804 | −48.61% | −49.56% to −47.02% | win | 8.0999 / 18.4559 | 564292 / 564292 |
| Byte · All · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 2.960527 | 5.847726 | −49.46% | −51.11% to −48.68% | win | 7.6158 / 18.4570 | 564292 / 564292 |
| Byte · First · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 4.910782 | 10.171530 | −52.05% | −52.87% to −50.56% | win | 4.8837 / 10.1536 | 564292 / 564292 |
| Byte · First · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 4.474779 | 9.999218 | −55.31% | −55.70% to −54.48% | win | 4.4534 / 9.9822 | 564292 / 564292 |
| Byte · First · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 4.278611 | 9.767349 | −56.20% | −56.37% to −56.04% | win | 4.2558 / 9.7533 | 564292 / 564292 |
| Byte · First · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.276915 | 5.945182 | −44.52% | −47.07% to −43.16% | win | 7.9319 / 18.3889 | 564292 / 564292 |
| Byte · First · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 2.952483 | 5.178417 | −43.22% | −44.57% to −41.07% | win | 7.0290 / 15.5820 | 564292 / 564292 |
| Byte · First · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 2.864333 | 5.075341 | −43.53% | −45.31% to −42.63% | win | 6.7295 / 15.5099 | 564292 / 564292 |
| Byte · Last · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.600444 | 4.882688 | −26.03% | −27.01% to −25.13% | win | 3.6035 / 4.8764 | 564291 / 564291 |
| Byte · Last · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 3.202891 | 4.608450 | −30.38% | −30.78% to −29.52% | win | 3.1947 / 4.5792 | 564291 / 564291 |
| Byte · Last · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 3.136428 | 4.502977 | −30.42% | −30.80% to −30.23% | win | 3.1125 / 4.4940 | 564291 / 564291 |
| Byte · Last · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.530462 | 3.193249 | −19.92% | −26.08% to −17.23% | win | 6.0173 / 8.3239 | 564291 / 564291 |
| Byte · Last · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 2.267518 | 2.858433 | −21.95% | −23.83% to −16.90% | win | 5.0591 / 7.3805 | 564291 / 564291 |
| Byte · Last · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 2.223872 | 2.778813 | −22.23% | −25.73% to −16.91% | win | 5.0145 / 6.9642 | 564291 / 564291 |
| Byte · Spread · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 4.947445 | 10.174275 | −51.52% | −52.42% to −50.37% | win | 4.9112 / 10.1375 | 564292 / 564292 |
| Byte · Spread · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 4.475508 | 10.008974 | −55.31% | −55.90% to −54.96% | win | 4.4410 / 9.9792 | 564292 / 564292 |
| Byte · Spread · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 4.274657 | 9.771145 | −56.27% | −56.40% to −56.02% | win | 4.2622 / 9.7551 | 564292 / 564292 |
| Byte · Spread · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.275191 | 5.933984 | −44.23% | −45.65% to −42.78% | win | 7.9828 / 18.5110 | 564292 / 564292 |
| Byte · Spread · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 2.992565 | 5.177718 | −42.40% | −44.68% to −40.18% | win | 7.2138 / 15.5369 | 564292 / 564292 |
| Byte · Spread · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 2.886366 | 5.074148 | −44.04% | −45.13% to −42.53% | win | 6.6738 / 15.6512 | 564292 / 564292 |
| Noise · All · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 24.618302 | 36.169764 | −31.86% | −32.10% to −31.42% | win | 24.5857 / 36.1347 | 7729468 / 7729468 |
| Noise · All · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 23.538423 | 36.557413 | −35.55% | −35.72% to −35.21% | win | 23.5200 / 36.5047 | 7729468 / 7729468 |
| Noise · All · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 21.950555 | 34.903574 | −37.07% | −37.22% to −36.84% | win | 21.9223 / 34.8837 | 7729468 / 7729468 |
| Noise · All · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.703555 | 20.648794 | −28.96% | −29.61% to −28.16% | win | 49.4690 / 69.2543 | 7729468 / 7729468 |
| Noise · All · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 13.294703 | 18.943817 | −30.28% | −30.94% to −28.94% | win | 44.7297 / 63.0293 | 7729468 / 7729468 |
| Noise · All · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 12.488836 | 18.060219 | −30.84% | −31.37% to −30.04% | win | 42.9058 / 61.3668 | 7729468 / 7729468 |
| Noise · First · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 27.342685 | 30.138895 | −18.44% | −19.73% to −8.83% | win | 27.3088 / 30.0935 | 7729468 / 7729468 |
| Noise · First · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 24.539012 | 30.046917 | −23.31% | −24.04% to −17.96% | win | 24.5216 / 30.0074 | 7729468 / 7729468 |
| Noise · First · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 22.759434 | 28.368288 | −24.12% | −24.92% to −19.17% | win | 22.7429 / 28.3708 | 7729468 / 7729468 |
| Noise · First · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.094065 | 17.107880 | −17.77% | −19.26% to −17.01% | win | 47.5861 / 59.6013 | 7729468 / 7729468 |
| Noise · First · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 12.537398 | 15.482966 | −19.27% | −20.74% to −18.45% | win | 42.1753 / 53.6373 | 7729468 / 7729468 |
| Noise · First · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 11.939149 | 14.782076 | −20.07% | −20.94% to −18.23% | win | 40.9892 / 52.0795 | 7729468 / 7729468 |
| Noise · Last · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 26.402700 | 28.009429 | −5.70% | −6.05% to −5.35% | win | 26.3621 / 28.0156 | 7729467 / 7729467 |
| Noise · Last · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 23.198595 | 25.171854 | −7.98% | −8.25% to −7.63% | win | 23.1589 / 25.1463 | 7729467 / 7729467 |
| Noise · Last · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 21.559783 | 23.561393 | −8.53% | −8.75% to −8.33% | win | 21.5384 / 23.5389 | 7729467 / 7729467 |
| Noise · Last · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.161431 | 16.121581 | −12.16% | −13.99% to −11.04% | win | 43.1269 / 45.9592 | 7729467 / 7729467 |
| Noise · Last · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 12.505482 | 14.320815 | −12.22% | −13.98% to −9.82% | win | 38.3075 / 40.9182 | 7729467 / 7729467 |
| Noise · Last · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 11.784343 | 13.507317 | −13.07% | −14.73% to −10.98% | win | 36.5600 / 39.0170 | 7729467 / 7729467 |
| Noise · Spread · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 27.288614 | 30.204702 | −10.53% | −20.32% to −8.99% | win | 27.2534 / 30.2015 | 7729468 / 7729468 |
| Noise · Spread · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 24.495049 | 30.014055 | −23.59% | −24.23% to −17.18% | win | 24.4721 / 29.9821 | 7729468 / 7729468 |
| Noise · Spread · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 22.771599 | 30.086700 | −24.86% | −25.23% to −23.88% | win | 22.7503 / 30.0891 | 7729468 / 7729468 |
| Noise · Spread · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.066009 | 17.126289 | −18.31% | −19.51% to −16.78% | win | 47.3506 / 59.7458 | 7729468 / 7729468 |
| Noise · Spread · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 12.736335 | 15.733926 | −19.16% | −20.34% to −18.27% | win | 42.7244 / 53.7668 | 7729468 / 7729468 |
| Noise · Spread · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 11.867391 | 14.836769 | −19.59% | −20.97% to −18.30% | win | 40.7594 / 52.1450 | 7729468 / 7729468 |
| Smooth · All · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 14.078127 | 14.003626 | +0.13% | −0.45% to +1.73% | equivalent | 14.0403 / 13.9634 | 2480674 / 2480674 |
| Smooth · All · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 12.844078 | 14.377470 | −10.79% | −11.28% to −9.94% | win | 12.8258 / 14.3542 | 2480674 / 2480674 |
| Smooth · All · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 11.991668 | 13.569537 | −11.60% | −11.77% to −11.36% | win | 11.9667 / 13.5489 | 2480674 / 2480674 |
| Smooth · All · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 8.256191 | 8.530386 | −3.38% | −7.02% to −1.71% | inconclusive | 25.8002 / 27.5214 | 2480674 / 2480674 |
| Smooth · All · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 7.552368 | 8.134081 | −7.76% | −8.88% to −6.79% | win | 24.0300 / 26.5354 | 2480674 / 2480674 |
| Smooth · All · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 7.209197 | 7.715636 | −7.18% | −8.15% to −5.56% | win | 23.1274 / 25.7376 | 2480674 / 2480674 |
| Smooth · First · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 7.248365 | 7.192432 | +0.44% | −0.27% to +1.28% | equivalent | 7.2213 / 7.1651 | 1194311 / 1194311 |
| Smooth · First · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 6.393680 | 7.088784 | −9.51% | −10.70% to −9.11% | win | 6.3691 / 7.0686 | 1194311 / 1194311 |
| Smooth · First · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 6.147536 | 6.867229 | −10.41% | −10.67% to −10.22% | win | 6.1253 / 6.8463 | 1194311 / 1194311 |
| Smooth · First · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 4.599212 | 4.695523 | −1.68% | −4.76% to +1.70% | equivalent | 12.9529 / 13.9613 | 1194311 / 1194311 |
| Smooth · First · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 4.161587 | 4.359762 | −5.39% | −6.50% to −3.30% | inconclusive | 11.9994 / 12.8109 | 1194311 / 1194311 |
| Smooth · First · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 4.007076 | 4.212315 | −5.37% | −6.67% to −3.55% | inconclusive | 11.3534 / 12.6184 | 1194311 / 1194311 |
| Smooth · Last · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.154965 | 3.087948 | +2.09% | +0.12% to +3.52% | equivalent | 3.1263 / 3.0656 | 422183 / 422183 |
| Smooth · Last · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 2.644231 | 2.850120 | −7.01% | −8.00% to −6.14% | win | 2.6264 / 2.8310 | 422183 / 422183 |
| Smooth · Last · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 2.602227 | 2.805954 | −7.15% | −7.56% to −6.53% | win | 2.5888 / 2.7817 | 422183 / 422183 |
| Smooth · Last · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.336913 | 2.333100 | +0.32% | −3.20% to +5.66% | inconclusive | 5.2073 / 5.1135 | 422183 / 422183 |
| Smooth · Last · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 2.145090 | 2.183973 | −2.62% | −5.44% to +2.51% | inconclusive | 4.6744 / 4.6256 | 422183 / 422183 |
| Smooth · Last · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 2.091110 | 2.095511 | −1.41% | −3.67% to +2.48% | equivalent | 4.4645 / 4.5740 | 422183 / 422183 |
| Smooth · Spread · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 7.161460 | 7.143683 | +0.41% | −0.35% to +1.02% | equivalent | 7.1322 / 7.1289 | 1193948 / 1193948 |
| Smooth · Spread · 1c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 6.395324 | 7.108893 | −10.21% | −10.66% to −9.04% | win | 6.3781 / 7.0864 | 1193948 / 1193948 |
| Smooth · Spread · 1c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 6.150826 | 6.874331 | −10.41% | −10.87% to −10.13% | win | 6.1297 / 6.8578 | 1193948 / 1193948 |
| Smooth · Spread · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 4.611428 | 4.767320 | −3.18% | −4.82% to −1.13% | inconclusive | 12.8212 / 13.8288 | 1193948 / 1193948 |
| Smooth · Spread · 4c | [52813596315](https://github.com/FlorentCf/skarve/actions/runs/52813596315) | 4.154911 | 4.370476 | −5.68% | −8.35% to −2.69% | inconclusive | 11.8818 / 13.3156 | 1193948 / 1193948 |
| Smooth · Spread · 4c | [52813604522](https://github.com/FlorentCf/skarve/actions/runs/52813604522) | 4.007053 | 4.252601 | −5.76% | −7.57% to −4.27% | inconclusive | 11.5623 / 12.5945 | 1193948 / 1193948 |

## Automatic SKV

| Query | Run | 755a6a7 ms | c49fa75 ms | Paired change | Limits | Result | CPU ms, new / old | Read bytes, new / old |
|---|---|---|---|---|---|---|---|---|
| Byte · All · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 4.172460 | 6.011056 | −31.49% | −38.41% to −26.49% | win | 4.1758 / 5.9863 | 296511 / 296511 |
| Byte · All · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 4.048969 | 6.002544 | −36.53% | −40.01% to −27.64% | win | 4.0220 / 5.9901 | 296511 / 296511 |
| Byte · All · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 3.420931 | 5.205379 | −34.11% | −35.68% to −24.19% | win | 3.3714 / 5.1798 | 296511 / 296511 |
| Byte · All · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.754197 | 3.891961 | −28.78% | −32.85% to −24.60% | win | 6.0898 / 10.2589 | 296511 / 296511 |
| Byte · All · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 2.621860 | 3.710511 | −28.81% | −31.77% to −27.00% | win | 5.8619 / 10.1400 | 296511 / 296511 |
| Byte · All · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 2.718850 | 3.625660 | −25.42% | −28.38% to −23.36% | win | 5.8830 / 9.9414 | 296511 / 296511 |
| Byte · First · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.797946 | 4.723795 | −19.93% | −20.88% to −18.52% | win | 3.7642 / 4.7093 | 274078 / 274078 |
| Byte · First · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 3.818046 | 4.756590 | −20.09% | −20.96% to −17.65% | win | 3.8061 / 4.7345 | 274078 / 274078 |
| Byte · First · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 3.390836 | 4.130487 | −17.96% | −18.39% to −17.10% | win | 3.3659 / 4.1060 | 274078 / 274078 |
| Byte · First · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.562338 | 3.309496 | −23.54% | −26.87% to −18.61% | win | 5.4689 / 8.5810 | 274078 / 274078 |
| Byte · First · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 2.395212 | 3.198759 | −24.84% | −27.86% to −21.78% | win | 5.2691 / 8.4034 | 274078 / 274078 |
| Byte · First · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 2.458778 | 3.175270 | −22.19% | −24.86% to −20.78% | win | 5.2297 / 7.9872 | 274078 / 274078 |
| Byte · Last · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.115007 | 2.086975 | +1.23% | −1.46% to +3.86% | equivalent | 2.0929 / 2.0653 | 207002 / 207002 |
| Byte · Last · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 2.110949 | 2.098189 | +0.89% | −1.56% to +1.91% | equivalent | 2.0909 / 2.0771 | 207002 / 207002 |
| Byte · Last · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 1.837842 | 1.852523 | −1.21% | −2.86% to +0.39% | equivalent | 1.8232 / 1.8383 | 207002 / 207002 |
| Byte · Last · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 1.505175 | 1.551695 | −1.28% | −7.65% to +1.52% | inconclusive | 2.9674 / 2.9837 | 207003 / 207003 |
| Byte · Last · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 1.476642 | 1.496151 | −0.72% | −3.13% to +2.55% | equivalent | 2.9102 / 2.8975 | 207003 / 207003 |
| Byte · Last · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 1.554541 | 1.619823 | −3.27% | −5.39% to −0.24% | inconclusive | 2.8577 / 2.9420 | 207003 / 207003 |
| Byte · Spread · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.921649 | 4.719761 | −18.93% | −20.47% to −16.13% | win | 3.9031 / 4.7051 | 274099 / 274099 |
| Byte · Spread · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 3.858641 | 4.751833 | −18.54% | −20.59% to −16.24% | win | 3.8470 / 4.7314 | 274099 / 274099 |
| Byte · Spread · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 3.431308 | 4.114433 | −17.50% | −18.17% to −15.75% | win | 3.3981 / 4.0938 | 274099 / 274099 |
| Byte · Spread · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.578964 | 3.328703 | −22.66% | −26.87% to −20.01% | win | 5.5638 / 8.5277 | 274099 / 274099 |
| Byte · Spread · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 2.445572 | 3.216909 | −23.92% | −26.05% to −21.44% | win | 5.3140 / 8.3445 | 274099 / 274099 |
| Byte · Spread · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 2.504361 | 3.152415 | −20.21% | −23.50% to −19.07% | win | 5.3075 / 8.0369 | 274099 / 274099 |
| Noise · All · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 18.202936 | 19.504170 | −7.33% | −8.01% to −6.63% | win | 18.1727 / 19.4706 | 5857740 / 5857740 |
| Noise · All · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 18.114106 | 19.638838 | −7.38% | −8.06% to −6.50% | win | 18.0829 / 19.5981 | 5857740 / 5857740 |
| Noise · All · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 16.304132 | 17.454433 | −6.86% | −7.54% to −6.34% | win | 16.2829 / 17.4486 | 5857740 / 5857740 |
| Noise · All · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.391730 | 9.260213 | +1.70% | −3.63% to +3.73% | equivalent | 23.4439 / 30.1330 | 5857740 / 5857740 |
| Noise · All · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 9.352577 | 9.066680 | +2.37% | −0.06% to +4.37% | equivalent | 23.5334 / 29.7458 | 5857740 / 5857740 |
| Noise · All · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 8.919572 | 8.845168 | +1.25% | −1.82% to +2.04% | equivalent | 23.0599 / 29.3450 | 5857740 / 5857740 |
| Noise · First · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.797688 | 11.791209 | −6.38% | −23.76% to −4.83% | win | 10.8021 / 11.7966 | 3426631 / 3426631 |
| Noise · First · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 10.924674 | 11.814967 | −6.71% | −20.95% to −5.65% | win | 10.8960 / 11.7971 | 3426631 / 3426631 |
| Noise · First · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 9.805839 | 10.515616 | −5.91% | −13.22% to −5.43% | win | 9.7870 / 10.5025 | 3426631 / 3426631 |
| Noise · First · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.874128 | 5.914225 | −1.52% | −5.70% to +2.20% | inconclusive | 14.8115 / 17.7307 | 3426631 / 3426631 |
| Noise · First · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 5.688274 | 5.735656 | −1.10% | −4.02% to +2.60% | equivalent | 14.4740 / 17.5927 | 3426631 / 3426631 |
| Noise · First · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 5.590887 | 5.552346 | −0.43% | −2.63% to +1.82% | equivalent | 14.6065 / 17.2278 | 3426631 / 3426631 |
| Noise · Last · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.970882 | 3.893079 | +1.35% | −1.39% to +3.11% | equivalent | 3.9309 / 3.8730 | 994820 / 994820 |
| Noise · Last · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 3.927340 | 3.869833 | +0.87% | +0.05% to +2.39% | equivalent | 3.9048 / 3.8485 | 994820 / 994820 |
| Noise · Last · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 3.483189 | 3.479057 | −0.46% | −1.69% to +0.73% | equivalent | 3.4439 / 3.4623 | 994820 / 994820 |
| Noise · Last · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.142579 | 2.089570 | −0.29% | −4.77% to +2.70% | inconclusive | 5.0194 / 5.0268 | 994820 / 994820 |
| Noise · Last · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 1.963993 | 1.990843 | −1.38% | −6.02% to +1.24% | inconclusive | 4.8419 / 4.8327 | 994820 / 994820 |
| Noise · Last · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 2.154580 | 2.172970 | −0.71% | −5.87% to +2.62% | inconclusive | 4.9127 / 4.9746 | 994820 / 994820 |
| Noise · Spread · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.733775 | 11.779557 | −5.91% | −25.20% to +2.82% | inconclusive | 10.7027 / 11.7448 | 3426478 / 3426478 |
| Noise · Spread · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 11.036911 | 11.832478 | −6.21% | −25.23% to −5.20% | win | 11.0025 / 11.8150 | 3426478 / 3426478 |
| Noise · Spread · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 9.823321 | 10.421317 | −5.72% | −14.40% to −4.39% | inconclusive | 9.7947 / 10.4126 | 3426478 / 3426478 |
| Noise · Spread · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.905172 | 5.907171 | −2.15% | −4.50% to +3.44% | equivalent | 14.8107 / 17.9985 | 3426478 / 3426478 |
| Noise · Spread · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 5.691441 | 5.818529 | −1.40% | −5.06% to +2.42% | inconclusive | 14.4692 / 17.4798 | 3426478 / 3426478 |
| Noise · Spread · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 5.651236 | 5.583215 | +0.47% | −3.45% to +2.74% | equivalent | 14.4535 / 17.1626 | 3426478 / 3426478 |
| Smooth · All · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 9.821714 | 12.289619 | −18.21% | −32.37% to −15.81% | win | 9.8190 / 12.2789 | 309757 / 309757 |
| Smooth · All · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 10.008587 | 12.201141 | −17.69% | −19.64% to −16.95% | win | 9.9868 / 12.1733 | 309757 / 309757 |
| Smooth · All · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 8.881010 | 10.606389 | −15.94% | −27.70% to −14.87% | win | 8.8513 / 10.5642 | 309757 / 309757 |
| Smooth · All · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.732038 | 7.468153 | −23.08% | −25.35% to −19.78% | win | 15.9120 / 23.4509 | 309757 / 309757 |
| Smooth · All · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 5.683800 | 7.359460 | −24.23% | −26.38% to −21.08% | win | 15.8563 / 23.1550 | 309757 / 309757 |
| Smooth · All · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 5.357585 | 6.936745 | −22.49% | −24.24% to −21.49% | win | 15.3865 / 22.3409 | 309757 / 309757 |
| Smooth · First · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.400638 | 6.427213 | −16.10% | −17.08% to −14.65% | win | 5.3816 / 6.3974 | 241486 / 241486 |
| Smooth · First · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 5.441213 | 6.450256 | −15.39% | −16.49% to −14.72% | win | 5.4226 / 6.4075 | 241486 / 241486 |
| Smooth · First · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 4.791446 | 5.604056 | −14.17% | −14.93% to −13.93% | win | 4.7713 / 5.5801 | 241486 / 241486 |
| Smooth · First · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.373099 | 4.029710 | −16.82% | −21.00% to −14.73% | win | 8.1981 / 11.1597 | 241486 / 241486 |
| Smooth · First · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 3.203815 | 3.855312 | −18.03% | −19.97% to −15.23% | win | 8.0450 / 11.0671 | 241486 / 241486 |
| Smooth · First · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 3.191554 | 3.821943 | −16.46% | −18.93% to −15.52% | win | 7.9607 / 10.7246 | 241486 / 241486 |
| Smooth · Last · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 2.622277 | 2.557572 | +1.51% | −1.02% to +4.23% | equivalent | 2.5990 / 2.5501 | 198146 / 198146 |
| Smooth · Last · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 2.598201 | 2.572410 | +1.35% | +0.12% to +3.22% | equivalent | 2.5944 / 2.5584 | 198146 / 198146 |
| Smooth · Last · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 2.285282 | 2.281721 | +0.05% | −1.04% to +0.96% | equivalent | 2.2678 / 2.2628 | 198146 / 198146 |
| Smooth · Last · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 1.664702 | 1.682519 | −0.63% | −8.16% to +8.41% | inconclusive | 3.5604 / 3.5780 | 198147 / 198146 |
| Smooth · Last · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 1.565714 | 1.555143 | +0.37% | −5.88% to +6.76% | inconclusive | 3.4685 / 3.4546 | 198147 / 198146 |
| Smooth · Last · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 1.711691 | 1.745455 | −3.07% | −4.51% to +2.11% | equivalent | 3.4915 / 3.5472 | 198147 / 198146 |
| Smooth · Spread · 1c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 5.422258 | 6.422246 | −16.14% | −16.88% to −14.34% | win | 5.4202 / 6.4050 | 239861 / 239861 |
| Smooth · Spread · 1c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 5.421387 | 6.446408 | −16.11% | −16.52% to −14.57% | win | 5.3928 / 6.4268 | 239861 / 239861 |
| Smooth · Spread · 1c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 4.777812 | 5.591871 | −14.54% | −15.05% to −13.84% | win | 4.7582 / 5.5708 | 239861 / 239861 |
| Smooth · Spread · 4c | [52813588004](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 3.420866 | 4.035989 | −16.26% | −19.50% to −14.42% | win | 8.2018 / 11.2386 | 239861 / 239861 |
| Smooth · Spread · 4c | [52813612829](https://github.com/FlorentCf/skarve/actions/runs/52813612829) | 3.225553 | 3.864165 | −16.76% | −19.13% to −13.40% | win | 7.9859 / 11.0143 | 239861 / 239861 |
| Smooth · Spread · 4c | [52813625358](https://github.com/FlorentCf/skarve/actions/runs/52813625358) | 3.196237 | 3.831062 | −17.00% | −20.07% to −16.22% | win | 7.9396 / 10.8536 | 239861 / 239861 |

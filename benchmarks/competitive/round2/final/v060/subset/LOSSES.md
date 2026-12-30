# Which losses affect the release?

[Verdict](README.md) · [Full ledger](ledger.csv) · [Main estimates](signals.csv) · [Direct repeats](DIRECT_RESULTS.md) · [Later checks](PORTABILITY.md) · [Dashboard](../../unified/README.md)

**8 distinct regressions against `c49fa75`.** 6 were Direct and 2 were default SKV. The main repeat found 11 losses across all comparisons, including internal layout comparisons. Both dedicated Direct workers agreed on 6 losses. Of those, 5 already counted in the main repeat. That adds 1 to the overall total. The 12 confirmed losses break down as follows.

| Reference | Confirmed | Rule |
|---|---:|---|
| Previous build, same method | 8 | Blocks release |
| Explicit auto or matching recipe | 0 | Blocks release |
| Different recipe on the new build | 4 | Report the trade-off |

This ledger compares Skarve versions and settings. The [302 external wins](../../../README.md) came from `23155a0` and refer to other tools under different clocks.

## Against the approved version

Each cell shows the paired change in elapsed time and its simultaneous decision. Positive means slower. `rc-direct` is `c49fa75` reading the original image. `rc-skv` is `c49fa75` using an existing auto SKV. A dash means that worker did not run that comparison.

| Raster | Bands | CPUs | Reference | Main | A | B | C | D |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| byte | last | 1 | rc-direct | +15.21% loss | +12.26% loss | +11.99% loss | +12.22% loss | +12.08% loss |
| byte | spread | 4 | rc-direct | — | +7.39% loss | +7.63% loss | — | — |
| noise | all | 1 | rc-direct | +11.01% loss | +9.15% loss | +9.01% loss | +8.70% loss | +10.03% loss |
| noise | all | 4 | rc-direct | +8.41% loss | +9.14% loss | +9.38% loss | +9.17% loss | +10.28% loss |
| noise | first | 4 | rc-direct | +11.66% loss | +10.67% loss | +10.43% loss | +9.62% loss | +12.47% loss |
| noise | last | 4 | rc-skv | +11.17% loss | — | — | +12.74% loss | +9.53% inconclusive |
| noise | spread | 4 | rc-direct | +11.05% loss | +10.26% loss | +9.71% loss | +11.31% loss | +11.23% loss |
| smooth | last | 4 | rc-skv | +18.34% loss | — | — | +14.57% loss | +10.40% loss |

The [main repeat](FOLLOWUP.md) covers 101 settings. Workers [A and B](DIRECT.md) independently checked all 24 Direct settings on the held-out images. A main loss or a loss on both A and B qualifies. The [later workers C and D](replication/registration.json) repeated the 36 held-out comparisons for context. They cannot change the gate. If the results disagree, retain that disagreement when assessing how widely a loss may apply.

### Timing pairs that triggered the rule

Times are separate medians in milliseconds. Use the paired ratios for the changes. A ratio interval entirely below 20/21 indicates more than 5% extra elapsed time. The table keeps each worker separate. Refer to [all worker estimates](ledger.csv) for the other measurements of the same settings, including their exact bands and limits.

| Raster | Bands | CPUs | Reference | Run | 516d5cc ms | c49fa75 ms | Change | Ratio limits |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: |
| byte | last | 1 | rc-direct | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 5.531365 | 4.779065 | +15.21% | 0.858087–0.874258 |
| byte | last | 1 | rc-direct | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 6.863006 | 6.109722 | +12.26% | 0.880326–0.898904 |
| byte | last | 1 | rc-direct | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 6.703677 | 5.962040 | +11.99% | 0.884826–0.902052 |
| byte | spread | 4 | rc-direct | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 7.763975 | 7.297233 | +7.39% | 0.922265–0.948865 |
| byte | spread | 4 | rc-direct | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 7.784734 | 7.244883 | +7.63% | 0.907601–0.946230 |
| noise | all | 1 | rc-direct | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 39.906131 | 36.007322 | +11.01% | 0.898440–0.905941 |
| noise | all | 1 | rc-direct | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 48.499879 | 44.369855 | +9.15% | 0.913727–0.918239 |
| noise | all | 1 | rc-direct | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 48.369842 | 44.326960 | +9.01% | 0.915700–0.920634 |
| noise | all | 4 | rc-direct | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 22.151503 | 20.360045 | +8.41% | 0.905994–0.939195 |
| noise | all | 4 | rc-direct | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 27.459187 | 25.086078 | +9.14% | 0.904130–0.933020 |
| noise | all | 4 | rc-direct | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 27.278167 | 24.998308 | +9.38% | 0.905838–0.936928 |
| noise | first | 4 | rc-direct | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 18.865026 | 16.961822 | +11.66% | 0.885479–0.924850 |
| noise | first | 4 | rc-direct | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 23.114282 | 20.708946 | +10.67% | 0.885137–0.927282 |
| noise | first | 4 | rc-direct | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 23.036600 | 20.715344 | +10.43% | 0.883833–0.927824 |
| noise | last | 4 | rc-skv | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 2.192999 | 1.943277 | +11.17% | 0.855177–0.944560 |
| noise | spread | 4 | rc-direct | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 18.912404 | 16.864392 | +11.05% | 0.873846–0.914198 |
| noise | spread | 4 | rc-direct | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 23.185116 | 20.888367 | +10.26% | 0.887502–0.928953 |
| noise | spread | 4 | rc-direct | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 22.861368 | 20.814138 | +9.71% | 0.873682–0.924698 |
| smooth | last | 4 | rc-skv | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 1.845142 | 1.530550 | +18.34% | 0.824433–0.882798 |

## Other confirmed losses

These compare two choices on `516d5cc`. See [layout measurements](LAYOUTS.md) for all selected settings including the initial timings, worker costs and conversions.

| Raster | Bands | CPUs | Reference | Category | Initial | Main repeat | Main interval |
| --- | --- | --- | --- | --- | ---: | ---: | ---: |
| brussels_20_stores | all | 1 | delta256 | alternative | +9.69% | +11.14% | 0.892802–0.906307 |
| brussels_20_stores | all | 4 | delta256 | alternative | +8.98% | +10.59% | 0.885704–0.917161 |
| brussels_20_stores | spread | 1 | delta256 | alternative | +7.88% | +6.81% | 0.927518–0.948736 |
| brussels_20_stores | spread | 4 | delta256 | alternative | +12.80% | +12.80% | 0.861107–0.906363 |

## All other observations above 5%

At least one worker's median was more than 5% slower. No row below met the release rule for a confirmed loss. The interval may span the decision boundary or only one of the additional Direct workers may support a loss. A result marked uncertain can still be important to an application.

| Raster | Bands | CPUs | Reference | Initial | Main | A | B | C | D |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| brussels_20_stores | first | 1 | delta256 | +8.02% loss | +7.26% inconclusive | — | — | — | — |
| brussels_20_stores | first | 4 | delta256 | +10.17% loss | +10.46% inconclusive | — | — | — | — |
| brussels_20_stores | last | 1 | rc-skv | -5.03% inconclusive | +7.95% inconclusive | — | — | — | — |
| byte | first | 1 | rc-direct | +4.25% inconclusive | — | +5.32% inconclusive | +5.64% loss | — | — |
| byte | first | 4 | rc-direct | +3.19% inconclusive | — | +6.26% loss | +7.45% inconclusive | — | — |
| byte | spread | 1 | rc-direct | +4.07% inconclusive | — | +5.41% inconclusive | +5.61% loss | — | — |
| noise | first | 1 | rc-direct | -0.22% equivalent | — | +10.12% inconclusive | +10.10% inconclusive | — | — |
| noise | last | 1 | rc-skv | -0.35% equivalent | +5.47% inconclusive | — | — | +4.05% inconclusive | +2.56% equivalent |
| noise | spread | 1 | rc-direct | +9.04% loss | +12.88% inconclusive | +10.13% inconclusive | +9.38% inconclusive | +10.13% inconclusive | +9.75% inconclusive |
| smooth | last | 4 | band256 | +6.59% inconclusive | +10.81% inconclusive | — | — | +9.77% loss | +10.04% loss |
| smooth | last | 4 | delta256 | +6.18% inconclusive | +10.22% inconclusive | — | — | +10.86% loss | +8.57% inconclusive |
| stack | first | 1 | auto | +5.35% inconclusive | -0.93% inconclusive | — | — | — | — |

The [machine ledger](ledger.csv) contains all 432 first-pass comparisons. The separate [three-worker Brussels rule](LAYOUTS.md) also requires positive evidence that each of the four designated settings clears the 5% margin. The reports retain all timings regardless of the verdict.

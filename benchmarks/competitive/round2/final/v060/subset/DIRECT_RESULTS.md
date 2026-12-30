# Extra Direct checks on the held-out rasters

[Decision](README.md) · [Reason for the extra checks](DIRECT.md) · [All layout screens](LAYOUTS.md) · [Launches](direct-launches.csv) · [Medians](direct-repeats.csv) · [Process costs](direct-costs.csv)

The initial study showed six losses to `c49fa75` on Direct. We checked every Direct setting on two more workers, including the 18 others. This adds 1,008 fresh process pairs and 9,072 measured query pairs. The two workers confirmed **6 losses in common**. Only one of the two supported a loss on each of 3 other settings. Uncertainty on a different worker cannot erase a loss in the main repeat.

## Comparison by worker

Initial [52731773481](https://github.com/FlorentCf/skarve/actions/runs/52731773481) · Main repeat [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) · A [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) · B [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971)

Each entry is the change in paired elapsed time against the approved version. Positive means slower. Both extra workers use their own 24-comparison simultaneous intervals. The initial column uses 72 comparisons, the main repeat uses 101. A dash means the case was outside the main repeat. All measurements use 28 zones and 647 × 389 images. Byte has five bands, smooth has nine, and noise has seven.

| Raster | Bands | CPUs | Initial | Main repeat | A | B |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| byte | all | 1 | +3.82% equivalent | — | +4.65% inconclusive | +4.71% inconclusive |
| byte | all | 4 | +0.76% equivalent | — | +2.57% equivalent | +4.22% inconclusive |
| byte | first | 1 | +4.25% inconclusive | — | +5.32% inconclusive | +5.64% loss |
| byte | first | 4 | +3.19% inconclusive | — | +6.26% loss | +7.45% inconclusive |
| byte | last | 1 | +8.98% loss | +15.21% loss | +12.26% loss | +11.99% loss |
| byte | last | 4 | -0.18% equivalent | — | +4.62% inconclusive | +3.56% inconclusive |
| byte | spread | 1 | +4.07% inconclusive | — | +5.41% inconclusive | +5.61% loss |
| byte | spread | 4 | +3.69% inconclusive | — | +7.39% loss | +7.63% loss |
| noise | all | 1 | +7.62% loss | +11.01% loss | +9.15% loss | +9.01% loss |
| noise | all | 4 | +8.46% loss | +8.41% loss | +9.14% loss | +9.38% loss |
| noise | first | 1 | -0.22% equivalent | — | +10.12% inconclusive | +10.10% inconclusive |
| noise | first | 4 | +11.03% loss | +11.66% loss | +10.67% loss | +10.43% loss |
| noise | last | 1 | -0.25% equivalent | — | +0.16% equivalent | +0.13% equivalent |
| noise | last | 4 | +0.05% equivalent | — | -0.12% equivalent | -0.52% equivalent |
| noise | spread | 1 | +9.04% loss | +12.88% inconclusive | +10.13% inconclusive | +9.38% inconclusive |
| noise | spread | 4 | +10.66% loss | +11.05% loss | +10.26% loss | +9.71% loss |
| smooth | all | 1 | -0.35% equivalent | — | +0.77% equivalent | +1.11% equivalent |
| smooth | all | 4 | +1.08% equivalent | — | +1.27% equivalent | +0.56% equivalent |
| smooth | first | 1 | +0.40% equivalent | — | +1.12% equivalent | +1.41% equivalent |
| smooth | first | 4 | -0.53% equivalent | — | -1.94% equivalent | -0.90% equivalent |
| smooth | last | 1 | +1.88% equivalent | — | +3.65% inconclusive | +4.02% inconclusive |
| smooth | last | 4 | -1.63% equivalent | — | +0.78% equivalent | +1.41% inconclusive |
| smooth | spread | 1 | -0.89% equivalent | — | +0.77% equivalent | +0.55% equivalent |
| smooth | spread | 4 | +1.01% equivalent | — | -0.93% equivalent | -2.08% equivalent |

## Where did the amount of data read change?

The [earlier worker](../public/layout-unseen) ran `6f90496` against the same `c49fa75` library with the same raster, geometry and reference digests. Both studies kept the same reader order and timing rules. The first numeric column is the earlier paired time change. The remaining columns show changes in **logical bytes read**, each relative to its own `c49fa75` control. A positive read change means the process read more bytes. The measurements use the ratio of separate process medians and include reads served by the operating system cache. Neither absolute times across machines nor these counts determine the verdict.

| Raster | Bands | CPUs | 6f90496 time | 6f90496 bytes | 516d5cc initial bytes | Main bytes | A bytes | B bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| byte | all | 1 | -0.62% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| byte | all | 4 | +0.83% | 0.00% | +9.10% | — | +13.65% | +13.65% |
| byte | first | 1 | -0.85% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| byte | first | 4 | -1.85% | 0.00% | +4.55% | — | +9.11% | +9.11% |
| byte | last | 1 | -0.40% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% |
| byte | last | 4 | +1.55% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| byte | spread | 1 | -0.22% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| byte | spread | 4 | -0.39% | 0.00% | +9.11% | — | +9.11% | +9.11% |
| noise | all | 1 | -1.04% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% |
| noise | all | 4 | -0.03% | 0.00% | +31.79% | +31.79% | +31.79% | +31.79% |
| noise | first | 1 | -0.89% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| noise | first | 4 | -0.62% | 0.00% | +31.79% | +31.79% | +31.79% | +31.79% |
| noise | last | 1 | -0.56% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| noise | last | 4 | +0.21% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| noise | spread | 1 | +6.89% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% |
| noise | spread | 4 | -0.69% | 0.00% | +31.79% | +31.79% | +31.79% | +31.79% |
| smooth | all | 1 | -11.91% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| smooth | all | 4 | -5.91% | 0.00% | +29.52% | — | +29.52% | +29.52% |
| smooth | first | 1 | -10.52% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| smooth | first | 4 | -6.04% | 0.00% | +21.82% | — | +21.82% | +21.82% |
| smooth | last | 1 | -6.55% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| smooth | last | 4 | -4.83% | 0.00% | 0.00% | — | +3.85% | +3.85% |
| smooth | spread | 1 | -10.06% | 0.00% | 0.00% | — | 0.00% | 0.00% |
| smooth | spread | 4 | -6.95% | 0.00% | +21.80% | — | +21.80% | +21.80% |

[Parent costs](parent-direct.csv) · [Earlier time intervals](../direct.csv) · [Earlier repeats](../signals.csv) · [Process counters](../../../../worker.py)

## Separate launch medians and process work

The paired comparisons use the [registered repeats](FOLLOWUP.md). The elapsed time columns use ms. Each CPU and byte cell lists `516d5cc` followed by `c49fa75`. CPU ms combine all threads. The read column is process-level logical volume in MiB, which can include data served by a cache. Changes in read volume make a testable lead for the scheduler. They do not prove which function dominated elapsed time.

| Raster | Bands | CPUs | Worker | 516d5cc ms | c49fa75 ms | Change | Ratio bounds | CPU ms | Logical MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| byte | all | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 8.725638 | 8.494953 | +2.57% | 0.95966–0.98247 | 27.943 / 27.232 | 0.612 / 0.538 |
| byte | last | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 3.977416 | 3.830782 | +4.62% | 0.91964–0.99696 | 9.844 / 10.291 | 0.538 / 0.538 |
| byte | first | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 7.833876 | 7.359444 | +6.26% | 0.91815–0.94585 | 22.175 / 22.921 | 0.587 / 0.538 |
| byte | spread | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 7.763975 | 7.297233 | +7.39% | 0.92227–0.94887 | 22.904 / 23.191 | 0.587 / 0.538 |
| smooth | all | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 10.768813 | 10.636084 | +1.27% | 0.95321–1.00685 | 32.643 / 35.129 | 3.064 / 2.366 |
| smooth | last | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 2.860583 | 2.884172 | +0.78% | 0.95437–1.01815 | 6.397 / 6.340 | 0.418 / 0.403 |
| smooth | first | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 5.754849 | 5.862646 | -1.94% | 0.99307–1.03805 | 15.854 / 17.779 | 1.387 / 1.139 |
| smooth | spread | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 5.838085 | 5.876257 | -0.93% | 0.99136–1.03850 | 16.144 / 18.030 | 1.387 / 1.139 |
| noise | all | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 27.459187 | 25.086078 | +9.14% | 0.90413–0.93302 | 87.910 / 84.152 | 9.715 / 7.371 |
| noise | last | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 19.212400 | 19.320295 | -0.12% | 0.99159–1.01197 | 55.095 / 55.524 | 7.371 / 7.371 |
| noise | first | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 23.114282 | 20.708946 | +10.67% | 0.88514–0.92728 | 72.530 / 72.249 | 9.714 / 7.371 |
| noise | spread | 4 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 23.185116 | 20.888367 | +10.26% | 0.88750–0.92895 | 72.601 / 72.282 | 9.714 / 7.371 |
| byte | all | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 15.854960 | 15.129540 | +4.65% | 0.94899–0.96068 | 15.836 / 15.109 | 0.538 / 0.538 |
| byte | last | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 6.863006 | 6.109722 | +12.26% | 0.88033–0.89890 | 6.837 / 6.077 | 0.538 / 0.538 |
| byte | first | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 13.527380 | 12.807315 | +5.32% | 0.94289–0.95316 | 13.479 / 12.786 | 0.538 / 0.538 |
| byte | spread | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 13.546200 | 12.826371 | +5.41% | 0.94423–0.95312 | 13.510 / 12.818 | 0.538 / 0.538 |
| smooth | all | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 16.887249 | 16.759236 | +0.77% | 0.98531–0.99766 | 16.856 / 16.748 | 2.366 / 2.366 |
| smooth | last | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 3.947140 | 3.801474 | +3.65% | 0.94670–0.97388 | 3.926 / 3.790 | 0.403 / 0.403 |
| smooth | first | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 8.719902 | 8.641129 | +1.12% | 0.96936–0.99899 | 8.688 / 8.608 | 1.139 / 1.139 |
| smooth | spread | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 8.763111 | 8.696084 | +0.77% | 0.98462–1.00400 | 8.725 / 8.695 | 1.139 / 1.139 |
| noise | all | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 48.499879 | 44.369855 | +9.15% | 0.91373–0.91824 | 48.465 / 44.348 | 7.371 / 7.371 |
| noise | last | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 33.137399 | 33.166771 | +0.16% | 0.99592–1.00545 | 33.143 / 33.152 | 7.371 / 7.371 |
| noise | first | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 40.791591 | 37.105074 | +10.12% | 0.90208–0.99163 | 40.756 / 37.061 | 7.371 / 7.371 |
| noise | spread | 1 | [52734624175](https://github.com/FlorentCf/skarve/actions/runs/52734624175) | 40.790783 | 37.001297 | +10.13% | 0.90194–0.98924 | 40.753 / 36.963 | 7.371 / 7.371 |
| byte | all | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 8.781588 | 8.432439 | +4.22% | 0.93850–0.97788 | 27.649 / 27.135 | 0.612 / 0.538 |
| byte | last | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 3.955885 | 3.818904 | +3.56% | 0.94095–0.98537 | 9.785 / 10.259 | 0.538 / 0.538 |
| byte | first | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 7.799771 | 7.241540 | +7.45% | 0.91321–0.95251 | 22.694 / 23.107 | 0.587 / 0.538 |
| byte | spread | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 7.784734 | 7.244883 | +7.63% | 0.90760–0.94623 | 22.597 / 23.083 | 0.587 / 0.538 |
| smooth | all | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 10.620587 | 10.576188 | +0.56% | 0.96623–1.01470 | 32.390 / 35.241 | 3.064 / 2.366 |
| smooth | last | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 2.854367 | 2.820090 | +1.41% | 0.93795–1.01172 | 6.285 / 6.301 | 0.418 / 0.403 |
| smooth | first | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 5.771871 | 5.786622 | -0.90% | 0.98642–1.03988 | 15.876 / 17.849 | 1.387 / 1.139 |
| smooth | spread | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 5.741019 | 5.874898 | -2.08% | 0.98941–1.04746 | 16.195 / 18.000 | 1.387 / 1.139 |
| noise | all | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 27.278167 | 24.998308 | +9.38% | 0.90584–0.93693 | 87.589 / 83.924 | 9.714 / 7.371 |
| noise | last | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 19.145714 | 19.227241 | -0.52% | 0.97908–1.02658 | 54.757 / 55.376 | 7.371 / 7.371 |
| noise | first | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 23.036600 | 20.715344 | +10.43% | 0.88383–0.92782 | 72.253 / 72.213 | 9.714 / 7.371 |
| noise | spread | 4 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 22.861368 | 20.814138 | +9.71% | 0.87368–0.92470 | 72.592 / 72.140 | 9.714 / 7.371 |
| byte | all | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 15.701603 | 15.022215 | +4.71% | 0.95023–0.96138 | 15.693 / 14.985 | 0.538 / 0.538 |
| byte | last | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 6.703677 | 5.962040 | +11.99% | 0.88483–0.90205 | 6.680 / 5.955 | 0.538 / 0.538 |
| byte | first | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 13.466325 | 12.753443 | +5.64% | 0.94166–0.95204 | 13.456 / 12.717 | 0.538 / 0.538 |
| byte | spread | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 13.419611 | 12.736888 | +5.61% | 0.94310–0.95142 | 13.391 / 12.703 | 0.538 / 0.538 |
| smooth | all | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 16.785557 | 16.592074 | +1.11% | 0.98160–0.99673 | 16.774 / 16.557 | 2.366 / 2.366 |
| smooth | last | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 3.883131 | 3.739651 | +4.02% | 0.94603–0.97617 | 3.871 / 3.725 | 0.403 / 0.403 |
| smooth | first | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 8.663643 | 8.580185 | +1.41% | 0.98058–0.99298 | 8.626 / 8.551 | 1.139 / 1.139 |
| smooth | spread | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 8.588626 | 8.547088 | +0.55% | 0.98432–1.00219 | 8.574 / 8.533 | 1.139 / 1.139 |
| noise | all | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 48.369842 | 44.326960 | +9.01% | 0.91570–0.92063 | 48.339 / 44.317 | 7.371 / 7.371 |
| noise | last | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 32.963398 | 32.927862 | +0.13% | 0.99580–1.00297 | 32.941 / 32.914 | 7.371 / 7.371 |
| noise | first | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 40.684255 | 37.280103 | +10.10% | 0.90230–0.98759 | 40.670 / 37.238 | 7.371 / 7.371 |
| noise | spread | 1 | [52734630971](https://github.com/FlorentCf/skarve/actions/runs/52734630971) | 40.618720 | 36.873441 | +9.38% | 0.90284–0.99496 | 40.612 / 36.870 | 7.371 / 7.371 |

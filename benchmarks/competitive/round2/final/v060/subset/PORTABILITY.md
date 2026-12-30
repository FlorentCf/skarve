# Do the held-out results repeat on other workers?

[Decision](README.md) · [First and main repeats](LAYOUTS.md) · [Two dedicated Direct screens](DIRECT_RESULTS.md) · [Registration](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8218831332) · [Stored message](replication/registration.json)

The main repeat confirmed 7 losses across the 36 held-out comparisons. Both additional workers reproduced **6**, one worker reproduced **1**, and neither reproduced **0**. Both workers also reported 1 losses outside the original set of confirmed losses. The new results describe how performance varies across workers. They do not change the registered verdict.

Main [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) · C [52736928251](https://github.com/FlorentCf/skarve/actions/runs/52736928251) · D [52736936626](https://github.com/FlorentCf/skarve/actions/runs/52736936626)

## All 36 comparisons

C and D repeated the entire [selection](signals-unseen.json) in the same order as the main study using the same public driver and candidate. They add 1,512 fresh process pairs and 13,608 measured query pairs. Each column keeps the original simultaneous limits for 101 comparisons. The two dedicated workers A and B in [Direct results](DIRECT_RESULTS.md) have a different schedule and 24 comparisons each.

Positive values mean slower. `rc-direct` compares Direct reads and `rc-skv` compares the default SKV with earlier auto. Both controls use `c49fa75`. All other references are candidate layout choices. Each entry is one worker's change against its own reference. The process pairs share a worker for each setting. These estimates do not establish effects on every machine.

| Raster | Bands | CPUs | Reference | Main | C | D |
| --- | --- | --- | --- | ---: | ---: | ---: |
| byte | all | 1 | delta128 | -0.97% equivalent | -2.81% equivalent | -2.11% equivalent |
| byte | all | 1 | rc-skv | -19.34% win | -21.12% win | -17.77% win |
| byte | all | 4 | rc-skv | -21.36% win | -24.11% win | -21.05% win |
| byte | first | 1 | delta128 | -3.68% equivalent | -4.76% inconclusive | -2.20% equivalent |
| byte | first | 1 | rc-skv | -13.92% win | -16.24% win | -14.01% win |
| byte | first | 4 | rc-skv | -17.55% win | -19.76% win | -18.40% win |
| byte | last | 1 | rc-skv | +2.19% inconclusive | +1.54% inconclusive | +1.66% inconclusive |
| byte | last | 1 | rc-direct | +15.21% loss | +12.22% loss | +12.08% loss |
| byte | last | 4 | rc-skv | +2.14% inconclusive | +1.63% equivalent | -0.11% equivalent |
| byte | spread | 1 | delta128 | -0.82% equivalent | -1.98% equivalent | -0.93% equivalent |
| byte | spread | 1 | rc-skv | -12.83% win | -14.10% win | -11.47% win |
| byte | spread | 4 | rc-skv | -19.17% win | -18.47% win | -17.64% win |
| noise | all | 1 | rc-skv | -8.59% win | -10.31% win | -24.92% win |
| noise | all | 1 | rc-direct | +11.01% loss | +8.70% loss | +10.03% loss |
| noise | all | 4 | auto | +0.03% equivalent | +0.07% equivalent | -0.02% equivalent |
| noise | all | 4 | rc-skv | -4.90% inconclusive | -5.04% inconclusive | -6.26% inconclusive |
| noise | all | 4 | rc-direct | +8.41% loss | +9.17% loss | +10.28% loss |
| noise | first | 1 | rc-skv | -23.46% win | -23.15% win | -22.76% win |
| noise | first | 4 | rc-skv | -1.89% inconclusive | -4.00% inconclusive | -3.96% inconclusive |
| noise | first | 4 | rc-direct | +11.66% loss | +9.62% loss | +12.47% loss |
| noise | last | 1 | rc-skv | +5.47% inconclusive | +4.05% inconclusive | +2.56% equivalent |
| noise | last | 4 | rc-skv | +11.17% loss | +12.74% loss | +9.53% inconclusive |
| noise | spread | 1 | rc-skv | -23.99% win | -22.78% win | -22.49% win |
| noise | spread | 1 | rc-direct | +12.88% inconclusive | +10.13% inconclusive | +9.75% inconclusive |
| noise | spread | 4 | rc-skv | -2.27% inconclusive | -2.53% inconclusive | -3.20% inconclusive |
| noise | spread | 4 | rc-direct | +11.05% loss | +11.31% loss | +11.23% loss |
| smooth | all | 1 | rc-skv | -30.21% win | -27.64% win | -26.40% win |
| smooth | all | 4 | rc-skv | -23.46% win | -25.84% win | -23.73% win |
| smooth | first | 1 | rc-skv | -24.91% win | -23.38% win | -21.97% win |
| smooth | first | 4 | rc-skv | -14.97% win | -18.06% win | -16.97% win |
| smooth | last | 1 | rc-skv | +2.63% inconclusive | +3.26% equivalent | +0.96% inconclusive |
| smooth | last | 4 | band256 | +10.81% inconclusive | +9.77% loss | +10.04% loss |
| smooth | last | 4 | delta256 | +10.22% inconclusive | +10.86% loss | +8.57% inconclusive |
| smooth | last | 4 | rc-skv | +18.34% loss | +14.57% loss | +10.40% loss |
| smooth | spread | 1 | rc-skv | -25.87% win | -25.28% win | -23.49% win |
| smooth | spread | 4 | rc-skv | -16.78% win | -16.68% win | -17.07% win |

## Every loss on at least one of these three workers

The time columns show separate medians in ms. CPU and logical read columns list current followed by reference. CPU is summed across threads. Logical bytes include cache hits and other process reads. The full [costs](portability-costs.csv) include memory and physical read bytes. The paired ratios and intervals for C and D are in [worker estimates](portability.csv) with all [launches](portability-launches.csv). See [signals.csv](signals.csv) for the corresponding main estimates.

| Raster | Bands | CPUs | Reference | Worker | 516d5cc ms | Reference ms | Change | CPU ms | Logical MiB |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| byte | last | 1 | rc-direct | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 5.531365 | 4.779065 | +15.21% | 5.517 / 4.769 | 0.538 / 0.538 |
| byte | last | 1 | rc-direct | [52736928251](https://github.com/FlorentCf/skarve/actions/runs/52736928251) | 6.559439 | 5.837032 | +12.22% | 6.534 / 5.819 | 0.538 / 0.538 |
| byte | last | 1 | rc-direct | [52736936626](https://github.com/FlorentCf/skarve/actions/runs/52736936626) | 7.627278 | 6.820333 | +12.08% | 7.620 / 6.804 | 0.538 / 0.538 |
| noise | all | 1 | rc-direct | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 39.906131 | 36.007322 | +11.01% | 39.905 / 35.986 | 7.371 / 7.371 |
| noise | all | 1 | rc-direct | [52736928251](https://github.com/FlorentCf/skarve/actions/runs/52736928251) | 47.956946 | 44.052058 | +8.70% | 47.925 / 44.019 | 7.371 / 7.371 |
| noise | all | 1 | rc-direct | [52736936626](https://github.com/FlorentCf/skarve/actions/runs/52736936626) | 50.855583 | 46.204287 | +10.03% | 50.783 / 46.148 | 7.371 / 7.371 |
| noise | all | 4 | rc-direct | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 22.151503 | 20.360045 | +8.41% | 71.681 / 68.631 | 9.714 / 7.371 |
| noise | all | 4 | rc-direct | [52736928251](https://github.com/FlorentCf/skarve/actions/runs/52736928251) | 27.251465 | 24.804584 | +9.17% | 87.496 / 84.033 | 9.715 / 7.371 |
| noise | all | 4 | rc-direct | [52736936626](https://github.com/FlorentCf/skarve/actions/runs/52736936626) | 29.107972 | 26.287882 | +10.28% | 90.230 / 86.629 | 9.715 / 7.371 |
| noise | first | 4 | rc-direct | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 18.865026 | 16.961822 | +11.66% | 59.300 / 59.164 | 9.714 / 7.371 |
| noise | first | 4 | rc-direct | [52736928251](https://github.com/FlorentCf/skarve/actions/runs/52736928251) | 22.781248 | 20.569659 | +9.62% | 71.803 / 71.713 | 9.714 / 7.371 |
| noise | first | 4 | rc-direct | [52736936626](https://github.com/FlorentCf/skarve/actions/runs/52736936626) | 24.536395 | 21.983143 | +12.47% | 75.129 / 74.867 | 9.714 / 7.371 |
| noise | last | 4 | rc-skv | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 2.192999 | 1.943277 | +11.17% | 5.159 / 4.776 | 0.957 / 0.949 |
| noise | last | 4 | rc-skv | [52736928251](https://github.com/FlorentCf/skarve/actions/runs/52736928251) | 2.768013 | 2.386917 | +12.74% | 6.331 / 5.899 | 0.957 / 0.949 |
| noise | last | 4 | rc-skv | [52736936626](https://github.com/FlorentCf/skarve/actions/runs/52736936626) | 3.377400 | 3.044118 | +9.53% | 7.326 / 6.881 | 0.957 / 0.949 |
| noise | spread | 4 | rc-direct | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 18.912404 | 16.864392 | +11.05% | 59.277 / 59.106 | 9.714 / 7.371 |
| noise | spread | 4 | rc-direct | [52736928251](https://github.com/FlorentCf/skarve/actions/runs/52736928251) | 22.781869 | 20.507122 | +11.31% | 72.040 / 71.948 | 9.714 / 7.371 |
| noise | spread | 4 | rc-direct | [52736936626](https://github.com/FlorentCf/skarve/actions/runs/52736936626) | 24.714954 | 22.192052 | +11.23% | 74.722 / 74.859 | 9.714 / 7.371 |
| smooth | last | 4 | band256 | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 1.822377 | 1.652271 | +10.81% | 3.909 / 3.643 | 0.218 / 0.204 |
| smooth | last | 4 | band256 | [52736928251](https://github.com/FlorentCf/skarve/actions/runs/52736928251) | 2.299726 | 2.095461 | +9.77% | 4.954 / 4.371 | 0.218 / 0.204 |
| smooth | last | 4 | band256 | [52736936626](https://github.com/FlorentCf/skarve/actions/runs/52736936626) | 2.804952 | 2.524118 | +10.04% | 5.661 / 4.977 | 0.218 / 0.204 |
| smooth | last | 4 | delta256 | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 1.838626 | 1.715680 | +10.22% | 3.923 / 3.714 | 0.218 / 0.189 |
| smooth | last | 4 | delta256 | [52736928251](https://github.com/FlorentCf/skarve/actions/runs/52736928251) | 2.308431 | 2.108825 | +10.86% | 4.917 / 4.427 | 0.218 / 0.189 |
| smooth | last | 4 | delta256 | [52736936626](https://github.com/FlorentCf/skarve/actions/runs/52736936626) | 2.793592 | 2.537874 | +8.57% | 5.621 / 5.070 | 0.218 / 0.189 |
| smooth | last | 4 | rc-skv | [52734443632](https://github.com/FlorentCf/skarve/actions/runs/52734443632) | 1.845142 | 1.530550 | +18.34% | 3.939 / 3.458 | 0.218 / 0.189 |
| smooth | last | 4 | rc-skv | [52736928251](https://github.com/FlorentCf/skarve/actions/runs/52736928251) | 2.284587 | 1.997528 | +14.57% | 4.963 / 4.413 | 0.218 / 0.189 |
| smooth | last | 4 | rc-skv | [52736936626](https://github.com/FlorentCf/skarve/actions/runs/52736936626) | 2.887718 | 2.565525 | +10.40% | 5.813 / 5.187 | 0.218 / 0.189 |

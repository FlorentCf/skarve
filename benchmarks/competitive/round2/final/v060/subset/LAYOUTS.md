# SKV layout and Direct results for 516d5cc

[Decision](README.md) · [Primary design](FOLLOWUP.md) · [Worker ledger](RUNS.md) · [Additional Direct results](DIRECT_RESULTS.md) · [Previous review](../LAYOUTS.md)

## Did the four store regressions clear?

**3 of 4 cleared the 5% margin.** The first four rows are the release checks. The final two use all bands as positive controls. Every change compares a candidate with `c49fa75` auto, within a worker. Negative means faster. The previous repeat used 21 launch pairs on one worker. This time each setting has 63 pairs on three workers. Compare their changes relative to the common baseline.

| Bands | CPUs | 6f90496 repeat | 516d5cc repeat | 516d5cc limits | >5% slower | 5% margin |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 20 | 1 | +16.07% | +4.48% | -2.96% to +5.33% | 25/63 | Open |
| 20 | 4 | +15.56% | -6.67% | -8.36% to -6.28% | 0/63 | Pass |
| 1, 2, 3, 4 | 4 | +8.75% | -43.25% | -44.02% to -42.47% | 0/63 | Pass |
| 20, 1, 14, 7 | 4 | +8.88% | -43.11% | -43.63% to -42.65% | 0/63 | Pass |
| 1–20 | 1 | — | -34.28% | -34.84% to -34.08% | 0/63 | Pass |
| 1–20 | 4 | — | -55.82% | -56.11% to -55.59% | 0/63 | Pass |

The interval is over the paired median, using ranks 22 and 42 of the 63 ordered launch ratios. Its endpoints are inverted to express elapsed time. The margin requires both the simultaneous upper time limit and every worker’s median increase to be below 5%. An interval wholly above 1.05× in **speed** supports a win. Clearing the margin alone does not require a speedup.

### Separate worker medians

Each launch has one excluded warm-up and nine timed pairs. Each time shown is a median of 21 per-launch time medians in ms. Ratios use the paired observations, so dividing these time columns can give a different value. Bounds here account for the four primary comparisons on each worker. The wider repeat table below uses its own family.

| Bands | CPUs | Worker | 516d5cc ms | c49fa75 ms | Change | Ratio bounds | >5% slower |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| last | 1 | [52735172142](https://github.com/FlorentCf/skarve/actions/runs/52735172142) | 12.840118 | 12.304529 | +7.95% | 0.91739–1.03672 | 14/21 |
| last | 1 | [52735186674](https://github.com/FlorentCf/skarve/actions/runs/52735186674) | 18.275257 | 17.599533 | +1.54% | 0.95715–1.05007 | 3/21 |
| last | 1 | [52735193736](https://github.com/FlorentCf/skarve/actions/runs/52735193736) | 16.817173 | 16.085355 | +4.89% | 0.94704–1.06586 | 8/21 |
| last | 4 | [52735172142](https://github.com/FlorentCf/skarve/actions/runs/52735172142) | 5.693557 | 6.055351 | -6.28% | 1.03649–1.08716 | 0/21 |
| last | 4 | [52735186674](https://github.com/FlorentCf/skarve/actions/runs/52735186674) | 8.578562 | 9.306987 | -8.67% | 1.06864–1.11912 | 0/21 |
| last | 4 | [52735193736](https://github.com/FlorentCf/skarve/actions/runs/52735193736) | 7.158146 | 7.719606 | -6.50% | 1.05330–1.10296 | 0/21 |
| first | 4 | [52735172142](https://github.com/FlorentCf/skarve/actions/runs/52735172142) | 9.499396 | 16.372690 | -41.80% | 1.69758–1.73831 | 0/21 |
| first | 4 | [52735186674](https://github.com/FlorentCf/skarve/actions/runs/52735186674) | 14.214035 | 25.500891 | -44.09% | 1.76885–1.80738 | 0/21 |
| first | 4 | [52735193736](https://github.com/FlorentCf/skarve/actions/runs/52735193736) | 12.130554 | 21.341312 | -43.36% | 1.73232–1.80718 | 0/21 |
| spread | 4 | [52735172142](https://github.com/FlorentCf/skarve/actions/runs/52735172142) | 9.588659 | 16.471238 | -41.92% | 1.68579–1.74825 | 0/21 |
| spread | 4 | [52735186674](https://github.com/FlorentCf/skarve/actions/runs/52735186674) | 14.259961 | 25.520555 | -43.78% | 1.76395–1.79623 | 0/21 |
| spread | 4 | [52735193736](https://github.com/FlorentCf/skarve/actions/runs/52735193736) | 12.177743 | 21.404190 | -43.21% | 1.74361–1.80212 | 0/21 |
| all | 1 | [52735172142](https://github.com/FlorentCf/skarve/actions/runs/52735172142) | 50.377288 | 74.753209 | -32.42% | 1.47312–1.48849 | 0/21 |
| all | 1 | [52735186674](https://github.com/FlorentCf/skarve/actions/runs/52735186674) | 76.433993 | 116.379945 | -34.28% | 1.52058–1.52589 | 0/21 |
| all | 1 | [52735193736](https://github.com/FlorentCf/skarve/actions/runs/52735193736) | 64.573220 | 100.099270 | -35.50% | 1.54738–1.55386 | 0/21 |
| all | 4 | [52735172142](https://github.com/FlorentCf/skarve/actions/runs/52735172142) | 20.789016 | 46.771123 | -55.39% | 2.21174–2.25760 | 0/21 |
| all | 4 | [52735186674](https://github.com/FlorentCf/skarve/actions/runs/52735186674) | 34.432209 | 78.154676 | -55.75% | 2.24675–2.27462 | 0/21 |
| all | 4 | [52735193736](https://github.com/FlorentCf/skarve/actions/runs/52735193736) | 27.279257 | 62.878530 | -56.57% | 2.28703–2.32038 | 0/21 |

[Store gate](stores.csv) · [Main launches](launches.csv) · [Two supplemental workers](supplemental.csv) · [Their launches](extra-launches.csv)

## Full screen

The initial panels have 72 settings, eight readers, 35,712 queries including warm-ups and 16,319,392 output values checked against the registered answers. 252 conversions were timed separately. Each default used the expected recipe and matched its explicit counterpart in logical digest and byte size. The prior default at 256 is also compared with the current binary at 256 under the same first-pass schedule.

The main repeat covers 101 contrasts including all 72 defaults against the approved version, all 25 earlier signals and every new initial median over 5% slower. These overlap. The main repeat contributes 2,121 launch medians and 19,089 timed pairs. The two supplemental store workers contribute another 252 launch medians and 2,268 pairs. [Exact selection](select516.py) · [All repeats](signals.csv)

The columns on the right count point estimates above the slowdown threshold and intervals that exclude such slowdowns. Only the four outcome columns divide each row into disjoint counts. Rows describe overlapping slices. None contributes to the archived 302 external matchups.

| Scope | N | Win | Equivalent | Uncertain | Loss | Median >5% slower | Excludes >5% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Initial SKV vs c49fa75 | 72 | 58 | 3 | 11 | 0 | 1 | 70 |
| Fresh SKV vs c49fa75 | 72 | 58 | 2 | 10 | 2 | 4 | 64 |
| Initial Direct vs c49fa75 | 72 | 13 | 38 | 15 | 6 | 6 | 61 |
| Fresh Direct vs c49fa75 | 6 | 0 | 0 | 1 | 5 | 6 | 0 |
| Initial default vs explicit auto | 72 | 3 | 42 | 27 | 0 | 1 | 57 |
| Initial default vs resolved recipe | 72 | 4 | 47 | 21 | 0 | 0 | 63 |
| Initial edge 256 on both builds | 72 | 28 | 23 | 21 | 0 | 0 | 70 |
| Fresh vs same recipe or explicit auto | 8 | 1 | 5 | 2 | 0 | 0 | 7 |
| Fresh vs alternative recipes | 15 | 0 | 3 | 8 | 4 | 8 | 5 |
| Fresh Brussels single polygons | 16 | 15 | 0 | 1 | 0 | 0 | 15 |

## All 72 default queries against c49fa75

Each initial setting has 61 paired rounds. Each fresh setting has 21 launch pairs on another worker. Bounds on this table use simultaneous coverage over the main repeat family. Last means the final band, first selects leading bands and spread uses separated band positions. See [layouts.csv](layouts.csv) for the exact one-based band order on each raster.

| Workload | Bands | CPUs | Default | Initial | 516d5cc ms | c49fa75 ms | Repeat | Ratio limits | Result |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| brussels_20_stores | all | 1 | delta128 | -32.75% | 50.377288 | 74.753209 | -32.42% | 1.46869–1.49067 | win |
| brussels_20_stores | all | 4 | delta128 | -55.38% | 20.789016 | 46.771123 | -55.39% | 2.20504–2.27338 | win |
| brussels_20_stores | first | 1 | delta128 | -43.53% | 20.743083 | 36.807350 | -43.73% | 1.75150–1.80855 | win |
| brussels_20_stores | first | 4 | delta128 | -41.68% | 9.499396 | 16.372690 | -41.80% | 1.68685–1.74928 | win |
| brussels_20_stores | last | 1 | delta128 | -5.03% | 12.840118 | 12.304529 | +7.95% | 0.91139–1.05592 | inconclusive |
| brussels_20_stores | last | 4 | delta128 | -4.99% | 5.693557 | 6.055351 | -6.28% | 1.01303–1.09950 | inconclusive |
| brussels_20_stores | spread | 1 | delta128 | -43.15% | 20.830124 | 36.641395 | -43.37% | 1.75432–1.78143 | win |
| brussels_20_stores | spread | 4 | delta128 | -41.95% | 9.588659 | 16.471238 | -41.92% | 1.66827–1.75703 | win |
| brussels_20_thirty | all | 1 | delta128 | -51.98% | 32.703023 | 68.610018 | -52.26% | 2.08169–2.10612 | win |
| brussels_20_thirty | all | 4 | delta128 | -50.19% | 12.048512 | 23.196429 | -47.93% | 1.90268–1.96244 | win |
| brussels_20_thirty | first | 1 | delta128 | -44.91% | 8.334340 | 15.344977 | -45.69% | 1.81987–1.86288 | win |
| brussels_20_thirty | first | 4 | delta128 | -32.45% | 4.568375 | 6.484229 | -29.75% | 1.38915–1.48245 | win |
| brussels_20_thirty | last | 1 | delta128 | -47.98% | 3.174036 | 6.165906 | -48.61% | 1.92157–1.98207 | win |
| brussels_20_thirty | last | 4 | delta128 | -30.31% | 2.178839 | 2.929899 | -27.37% | 1.29524–1.42776 | win |
| brussels_20_thirty | spread | 1 | delta128 | -44.12% | 8.578172 | 15.347693 | -44.19% | 1.78492–1.80807 | win |
| brussels_20_thirty | spread | 4 | delta128 | -32.08% | 4.440162 | 6.408905 | -32.02% | 1.41581–1.49712 | win |
| brussels_20_three | all | 1 | delta128 | -60.28% | 9.587887 | 24.163157 | -60.43% | 2.50918–2.55949 | win |
| brussels_20_three | all | 4 | delta128 | -52.06% | 3.961353 | 7.982845 | -50.75% | 1.96936–2.11867 | win |
| brussels_20_three | first | 1 | delta128 | -63.19% | 2.543838 | 7.166974 | -65.00% | 2.68665–2.90990 | win |
| brussels_20_three | first | 4 | delta128 | -55.06% | 1.462030 | 3.107005 | -53.69% | 1.92488–2.32374 | win |
| brussels_20_three | last | 1 | delta128 | -46.64% | 1.195289 | 2.406192 | -50.61% | 1.97394–2.05816 | win |
| brussels_20_three | last | 4 | delta128 | -5.26% | 1.319456 | 1.342710 | -0.72% | 0.92698–1.07248 | inconclusive |
| brussels_20_three | spread | 1 | delta128 | -63.02% | 2.553805 | 7.187005 | -64.61% | 2.72361–2.92455 | win |
| brussels_20_three | spread | 4 | delta128 | -54.76% | 1.464003 | 3.223631 | -55.31% | 2.10261–2.40872 | win |
| byte | all | 1 | band256 | -18.57% | 4.731209 | 5.833347 | -19.34% | 1.20025–1.25968 | win |
| byte | all | 4 | band256 | -22.08% | 2.866352 | 3.602946 | -21.36% | 1.23093–1.31685 | win |
| byte | first | 1 | band256 | -11.83% | 4.031266 | 4.673616 | -13.92% | 1.13637–1.19825 | win |
| byte | first | 4 | band256 | -20.24% | 2.534126 | 3.058597 | -17.55% | 1.17491–1.25191 | win |
| byte | last | 1 | band256 | -1.98% | 2.085911 | 2.050089 | +2.19% | 0.91775–0.98969 | inconclusive |
| byte | last | 4 | band256 | -4.30% | 1.521141 | 1.483693 | +2.14% | 0.93283–1.01901 | inconclusive |
| byte | spread | 1 | band256 | -13.27% | 4.068311 | 4.640540 | -12.83% | 1.13445–1.15753 | win |
| byte | spread | 4 | band256 | -19.22% | 2.493788 | 3.064730 | -19.17% | 1.19203–1.30686 | win |
| landsat | all | 1 | delta128 | -31.98% | 11.958926 | 16.108574 | -25.48% | 1.32831–1.36174 | win |
| landsat | all | 4 | delta128 | -35.72% | 5.365708 | 7.897999 | -32.57% | 1.44504–1.51019 | win |
| landsat | first | 1 | delta128 | -35.40% | 6.694861 | 10.465775 | -35.85% | 1.52965–1.57742 | win |
| landsat | first | 4 | delta128 | -34.39% | 3.314151 | 5.019832 | -35.12% | 1.46399–1.56552 | win |
| landsat | last | 1 | delta128 | -32.30% | 4.402088 | 6.392057 | -31.00% | 1.43318–1.47167 | win |
| landsat | last | 4 | delta128 | -20.80% | 2.544595 | 3.145819 | -20.51% | 1.19733–1.31646 | win |
| landsat | spread | 1 | delta128 | -36.21% | 6.872361 | 10.840773 | -36.12% | 1.54029–1.59053 | win |
| landsat | spread | 4 | delta128 | -38.47% | 3.140702 | 5.142280 | -40.05% | 1.62163–1.72980 | win |
| noise | all | 1 | delta128 | -22.70% | 17.418449 | 19.096747 | -8.59% | 1.08059–1.36901 | win |
| noise | all | 4 | delta128 | -7.86% | 8.698635 | 8.989704 | -4.90% | 1.00810–1.07128 | inconclusive |
| noise | first | 1 | delta128 | -20.25% | 8.783584 | 11.553165 | -23.46% | 1.28551–1.31892 | win |
| noise | first | 4 | delta128 | -4.26% | 5.484449 | 5.727416 | -1.89% | 0.99136–1.08468 | inconclusive |
| noise | last | 1 | delta128 | -0.35% | 3.993283 | 3.775517 | +5.47% | 0.93856–0.96262 | inconclusive |
| noise | last | 4 | delta128 | +2.74% | 2.192999 | 1.943277 | +11.17% | 0.85518–0.94456 | loss |
| noise | spread | 1 | delta128 | -19.67% | 8.751648 | 11.543992 | -23.99% | 1.18010–1.33021 | win |
| noise | spread | 4 | delta128 | -4.79% | 5.533353 | 5.671280 | -2.27% | 0.99128–1.06502 | inconclusive |
| smooth | all | 1 | delta128 | -25.05% | 8.321151 | 11.892373 | -30.21% | 1.39499–1.46008 | win |
| smooth | all | 4 | delta128 | -25.80% | 5.569405 | 7.196392 | -23.46% | 1.23956–1.35693 | win |
| smooth | first | 1 | delta128 | -20.38% | 4.754758 | 6.324246 | -24.91% | 1.31939–1.34843 | win |
| smooth | first | 4 | delta128 | -18.82% | 3.146840 | 3.726785 | -14.97% | 1.14088–1.22742 | win |
| smooth | last | 1 | delta128 | -3.09% | 2.629758 | 2.522389 | +2.63% | 0.94789–0.98666 | inconclusive |
| smooth | last | 4 | delta128 | +5.58% | 1.845142 | 1.530550 | +18.34% | 0.82443–0.88280 | loss |
| smooth | spread | 1 | delta128 | -21.27% | 4.680399 | 6.306827 | -25.87% | 1.31421–1.40461 | win |
| smooth | spread | 4 | delta128 | -18.13% | 3.160468 | 3.757247 | -16.78% | 1.15007–1.28502 | win |
| stack | all | 1 | delta128 | -40.11% | 47.888127 | 81.360609 | -40.68% | 1.67975–1.70733 | win |
| stack | all | 4 | delta128 | -41.29% | 18.289117 | 31.869973 | -42.51% | 1.71010–1.75958 | win |
| stack | first | 1 | delta128 | -33.33% | 12.661679 | 18.408241 | -30.45% | 1.41293–1.53364 | win |
| stack | first | 4 | delta128 | -29.49% | 6.972532 | 8.679050 | -19.26% | 1.21260–1.26736 | win |
| stack | last | 1 | delta128 | -26.31% | 6.338822 | 8.232880 | -23.17% | 1.27308–1.31721 | win |
| stack | last | 4 | delta128 | -27.62% | 3.245808 | 4.146223 | -22.06% | 1.24180–1.30917 | win |
| stack | spread | 1 | delta128 | -32.55% | 12.706356 | 18.060053 | -29.50% | 1.40442–1.49271 | win |
| stack | spread | 4 | delta128 | -28.05% | 6.720822 | 8.597156 | -22.79% | 1.23090–1.31159 | win |
| weather | all | 1 | delta256 | -30.78% | 1.953144 | 2.984188 | -34.18% | 1.49905–1.54087 | win |
| weather | all | 4 | delta256 | -24.32% | 1.972125 | 2.658153 | -27.57% | 1.32971–1.42276 | win |
| weather | first | 1 | delta256 | -22.67% | 1.191323 | 1.570278 | -23.03% | 1.28663–1.33261 | win |
| weather | first | 4 | delta256 | -18.07% | 1.230810 | 1.385979 | -10.43% | 1.07955–1.16901 | win |
| weather | last | 1 | delta256 | -2.65% | 1.017722 | 1.026935 | -1.70% | 0.99774–1.03421 | equivalent |
| weather | last | 4 | delta256 | -6.73% | 1.082532 | 1.116394 | -2.12% | 1.00672–1.04774 | equivalent |
| weather | spread | 1 | delta256 | -21.91% | 1.181849 | 1.532932 | -23.36% | 1.26320–1.32320 | win |
| weather | spread | 4 | delta256 | -10.97% | 1.255993 | 1.385624 | -10.26% | 1.07241–1.13599 | win |

## Every slowdown above 5% in either pass

Includes provisional signals and confirmed losses. `rc-skv` and `rc-direct` are the previous binary. `auto` and the matching fixed layout hold the physical recipe constant. The remaining explicit recipes change the storage choice on the new binary. A change to faster performance on repeat stays in this table if the first estimate crossed the threshold. [Two further workers](DIRECT_RESULTS.md) cover every held-out Direct setting separately.

| Workload | Bands | CPUs | Reference | Type | Initial | Initial result | Current ms | Reference ms | Repeat | Ratio limits | Result |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| smooth | last | 4 | rc-skv | previous | +5.58% | inconclusive | 1.845142 | 1.530550 | +18.34% | 0.82443–0.88280 | loss |
| byte | last | 1 | rc-direct | previous | +8.98% | loss | 5.531365 | 4.779065 | +15.21% | 0.85809–0.87426 | loss |
| noise | spread | 1 | rc-direct | previous | +9.04% | loss | 33.844956 | 29.978611 | +12.88% | 0.88176–0.97729 | inconclusive |
| brussels_20_stores | spread | 4 | delta256 | alternative | +12.80% | loss | 9.614209 | 8.585470 | +12.80% | 0.86111–0.90636 | loss |
| noise | first | 4 | rc-direct | previous | +11.03% | loss | 18.865026 | 16.961822 | +11.66% | 0.88548–0.92485 | loss |
| noise | last | 4 | rc-skv | previous | +2.74% | inconclusive | 2.192999 | 1.943277 | +11.17% | 0.85518–0.94456 | loss |
| brussels_20_stores | all | 1 | delta256 | alternative | +9.69% | loss | 50.425124 | 45.533808 | +11.14% | 0.89280–0.90631 | loss |
| noise | spread | 4 | rc-direct | previous | +10.66% | loss | 18.912404 | 16.864392 | +11.05% | 0.87385–0.91420 | loss |
| noise | all | 1 | rc-direct | previous | +7.62% | loss | 39.906131 | 36.007322 | +11.01% | 0.89844–0.90594 | loss |
| smooth | last | 4 | band256 | alternative | +6.59% | inconclusive | 1.822377 | 1.652271 | +10.81% | 0.87643–0.99894 | inconclusive |
| brussels_20_stores | all | 4 | delta256 | alternative | +8.98% | inconclusive | 21.097330 | 18.995357 | +10.59% | 0.88570–0.91716 | loss |
| brussels_20_stores | first | 4 | delta256 | alternative | +10.17% | loss | 9.456929 | 8.518029 | +10.46% | 0.87115–0.96583 | inconclusive |
| smooth | last | 4 | delta256 | alternative | +6.18% | inconclusive | 1.838626 | 1.715680 | +10.22% | 0.86371–0.98049 | inconclusive |
| noise | all | 4 | rc-direct | previous | +8.46% | loss | 22.151503 | 20.360045 | +8.41% | 0.90599–0.93919 | loss |
| brussels_20_stores | first | 1 | delta256 | alternative | +8.02% | loss | 20.464154 | 19.232998 | +7.26% | 0.92304–0.95556 | inconclusive |
| brussels_20_stores | last | 1 | rc-skv | previous | -5.03% | inconclusive | 12.840118 | 12.304529 | +7.95% | 0.91139–1.05592 | inconclusive |
| brussels_20_stores | spread | 1 | delta256 | alternative | +7.88% | loss | 20.464561 | 19.291217 | +6.81% | 0.92752–0.94874 | loss |
| noise | last | 1 | rc-skv | previous | -0.35% | equivalent | 3.993283 | 3.775517 | +5.47% | 0.93856–0.96262 | inconclusive |
| stack | first | 1 | auto | same | +5.35% | inconclusive | 12.479626 | 12.359467 | -0.93% | 0.92246–1.08482 | inconclusive |

## Launch order

These rows are the main repeats where the two launch orders fell on opposite sides of the 5% time margin. The groups of ten and eleven are descriptive. All 21 launches remain in the interval.

| Workload | Bands | CPUs | Reference | Current launched first | Reference launched first | Overall | Result |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| smooth | last | 4 | delta256 | +11.72% | +4.73% | +10.22% | inconclusive |
| smooth | last | 4 | band256 | +12.79% | +2.57% | +10.81% | inconclusive |
| noise | last | 1 | rc-skv | +5.52% | +4.86% | +5.47% | inconclusive |

## Store work on the original worker

The same-worker comparisons below keep either the file recipe or the library fixed. They help separate scheduling from storage. They cannot isolate the time spent in a particular Rust function. Process CPU time is summed across threads. Logical bytes count reads reported by the process. They can come from the operating system cache.

| Bands | CPUs | Reader | Layout | Wall ms | CPU ms | Logical MiB | Rounds with disk reads |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| all | 1 | default | delta128 | 47.395782 | 47.340 | 17.249 | 0 |
| all | 1 | delta256 | delta256 | 43.235855 | 43.182 | 17.233 | 0 |
| all | 1 | rc-skv | delta256 | 70.639328 | 70.576 | 26.793 | 0 |
| last | 1 | default | delta128 | 11.137833 | 11.100 | 2.721 | 0 |
| last | 1 | delta256 | delta256 | 12.071478 | 12.031 | 2.691 | 0 |
| last | 1 | rc-skv | delta256 | 11.728784 | 11.696 | 2.691 | 0 |
| first | 1 | default | delta128 | 19.838759 | 19.799 | 5.014 | 0 |
| first | 1 | delta256 | delta256 | 18.379188 | 18.365 | 4.981 | 0 |
| first | 1 | rc-skv | delta256 | 35.031648 | 35.001 | 4.981 | 0 |
| spread | 1 | default | delta128 | 19.963891 | 19.923 | 5.029 | 0 |
| spread | 1 | delta256 | delta256 | 18.504824 | 18.476 | 4.988 | 0 |
| spread | 1 | rc-skv | delta256 | 35.084606 | 35.048 | 4.988 | 0 |
| all | 4 | default | delta128 | 19.652433 | 66.806 | 17.249 | 0 |
| all | 4 | delta256 | delta256 | 18.016845 | 61.488 | 17.233 | 0 |
| all | 4 | rc-skv | delta256 | 43.943334 | 162.785 | 32.540 | 0 |
| last | 4 | default | delta128 | 5.308771 | 16.127 | 2.721 | 0 |
| last | 4 | delta256 | delta256 | 5.140598 | 15.608 | 2.691 | 0 |
| last | 4 | rc-skv | delta256 | 5.687594 | 17.557 | 2.691 | 0 |
| first | 4 | default | delta128 | 8.905695 | 25.049 | 5.014 | 0 |
| first | 4 | delta256 | delta256 | 7.972063 | 24.735 | 4.981 | 0 |
| first | 4 | rc-skv | delta256 | 15.050403 | 53.366 | 4.981 | 0 |
| spread | 4 | default | delta128 | 8.717338 | 25.068 | 5.029 | 0 |
| spread | 4 | delta256 | delta256 | 7.691657 | 24.660 | 4.988 | 0 |
| spread | 4 | rc-skv | delta256 | 15.117492 | 52.920 | 4.988 | 0 |

## Data files

- [360 default comparisons](layouts.csv) and [72 Direct comparisons](direct.csv) retain all initial medians, pointwise and simultaneous limits.
- [Reader costs](readers.csv) include every reader. [Identical edge](edge256.csv) pairs the old default and the matching current 256 recipe. [Builds](builds.csv) includes all three conversion samples, resolved layout and byte counts.
- [Main repeats](signals.csv) and [supplemental worker estimates](supplemental.csv) include the point estimates split by launch order. Complete raw timing records, exact builds and checks are under [public](public).

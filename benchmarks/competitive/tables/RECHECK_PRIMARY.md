# Registered results · `3071aa4`

[Report](../RECHECK.md) · [Decision rule](../BENCHMARK_METHODOLOGY.md) · [Every pair and both intervals](../data/recheck/export/pairs.csv) · [Selected stages](../data/recheck/export/decisions.csv)

All latencies are median milliseconds for one complete call from file paths to a numeric table. Each process imports its packages in advance and reopens its inputs. One or four logical CPUs on the same AMD EPYC 9V74 80-Core Processor are available to each method. The OS page cache can be warm. The indexed clock starts with a built SKV. Its construction is charged below.

| Skarve | Against | Win | Loss | Equivalent | Inconclusive | Excluded | Total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Direct | External settings | 87 | 22 | 0 | 15 | 20 | 144 |
| SKV | External settings | 114 | 4 | 0 | 6 | 20 | 144 |
| SKV | Direct Skarve | 12 | 0 | 0 | 6 | 0 | 18 |

The same library can contribute multiple strategies. Counts are decisions about settings on these workloads. They do not estimate a market share or a probability of success. “All” requires a simultaneous material win against every eligible external setting in the registered roster. “Open” has no supported loss but insufficient evidence to clear all settings. The excluded terra settings use a different area rule. The additional Landsat exclusions come from Cogzilla's block limit. The current planar terra comparison is a separate study.

## Lowest rival median and decisions

Stage-one times stay together. The fastest rival is selected after measurement for orientation. The decision columns use **all** eligible rivals and the registered confirmation rule. A supported loss can be to a different engine from the one with the lowest median.

| Workload | CPUs | Direct | SKV | Rival | ms | Eligible | Direct decision | SKV decision |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 km radius | 1 | 10.74 | 2.08 | terrio | 9.12 | 7 | lost to terrio | all |
| 3 km radius | 4 | 10.74 | 2.07 | terrio | 10.20 | 7 | lost to terrio | all |
| 30 km radius | 1 | 42.47 | 5.99 | terrio | 33.51 | 7 | lost to terrio | all |
| 30 km radius | 4 | 44.88 | 6.04 | gdal-feature | 23.27 | 7 | lost to exact-feature, exact-raster, gdal-feature, terrio | all |
| 256 stores | 1 | 92.75 | 55.64 | terrio | 67.83 | 7 | lost to terrio | all |
| 256 stores | 4 | 49.07 | 33.58 | terrio | 36.24 | 7 | open | all |
| 2,048 H3 cells | 1 | 139.61 | 101.48 | terrio | 86.30 | 7 | lost to terrio | lost to terrio |
| 2,048 H3 cells | 4 | 68.74 | 39.44 | terrio | 43.06 | 7 | lost to terrio | open |
| 12 road catchments | 1 | 62.13 | 19.92 | exact-feature | 43.63 | 7 | lost to exact-feature, gdal-feature, terrio | all |
| 12 road catchments | 4 | 63.54 | 19.63 | exact-raster | 32.36 | 7 | lost to exact-feature, exact-raster, gdal-feature, gdal-raster, terrio | all |
| 416 reporting areas | 1 | 46.70 | 47.18 | gdal-feature | 30.38 | 7 | lost to gdal-feature, gdal-raster | lost to gdal-feature, gdal-raster |
| 416 reporting areas | 4 | 24.76 | 24.02 | gdal-feature | 30.28 | 7 | all | all |
| 6 coastal districts | 1 | 4.11 | 4.03 | terrio | 4.22 | 7 | open | open |
| 6 coastal districts | 4 | 3.94 | 4.04 | terrio | 4.04 | 7 | open | open |
| 4 satellite bands | 1 | 42.90 | 32.09 | terrio | 48.98 | 6 | all | all |
| 4 satellite bands | 4 | 16.95 | 13.42 | terrio | 27.50 | 6 | all | all |
| 4,096 rectangles | 1 | 113.84 | 101.87 | gdal-feature | 49.68 | 7 | lost to gdal-feature, gdal-raster | lost to gdal-feature |
| 4,096 rectangles | 4 | 43.46 | 41.30 | terrio | 52.05 | 7 | all | all |

## The strongest eligible external setting

For each rival take the median of its time divided by the target time within each round. Use the registered stage for that pair. Now take the minimum over eligible external settings. This measures the toughest comparison against **one fixed reader**. Selecting a different reader on every round, comparing marginal medians or including preprocessing changes the question.

The minimum paired ratio is an estimate selected from several measurements. If all the simultaneous intervals cover, the true minimum lies between the smallest lower endpoint and the smallest upper endpoint. Different readers can supply the estimate and either bound. The last column retains every reader whose lower endpoint is at most that smallest upper endpoint. This is a derived summary of the original intervals. It supplies no additional verdicts or proof of equivalence among those readers. [Full precision, endpoints, exclusions and confirmation stages](../data/recheck/export/strongest.csv)

| ID | CPUs | Target | Eligible | Minimum at | Ratio | Simultaneous bounds | Possible minimizers |
| --- | --- | --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 7 | terrio | 0.853 | [0.802, 0.928] | terrio |
| three | 1 | SKV | 7 | terrio | 4.407 | [4.072, 4.866] | terrio |
| three | 4 | Direct | 7 | terrio | 0.887 | [0.870, 0.943] | terrio |
| three | 4 | SKV | 7 | terrio | 4.896 | [4.542, 5.105] | terrio |
| thirty | 1 | Direct | 7 | terrio | 0.789 | [0.751, 0.845] | terrio |
| thirty | 1 | SKV | 7 | terrio | 5.498 | [4.577, 5.846] | exact-feature, gdal-feature, terrio |
| thirty | 4 | Direct | 7 | gdal-feature | 0.516 | [0.502, 0.562] | exact-feature, exact-raster, gdal-feature, terrio |
| thirty | 4 | SKV | 7 | gdal-feature | 3.845 | [3.758, 4.159] | exact-feature, exact-raster, gdal-feature, terrio |
| retail | 1 | Direct | 7 | terrio | 0.731 | [0.694, 0.792] | terrio |
| retail | 1 | SKV | 7 | terrio | 1.224 | [1.186, 1.316] | terrio |
| retail | 4 | Direct | 7 | terrio | 0.768 | [0.678, 0.993] | terrio |
| retail | 4 | SKV | 7 | terrio | 1.195 | [1.077, 1.287] | terrio |
| hex | 1 | Direct | 7 | terrio | 0.618 | [0.595, 0.671] | terrio |
| hex | 1 | SKV | 7 | terrio | 0.846 | [0.789, 0.916] | terrio |
| hex | 4 | Direct | 7 | terrio | 0.633 | [0.591, 0.767] | terrio |
| hex | 4 | SKV | 7 | terrio | 1.078 | [0.966, 1.258] | terrio |
| drive | 1 | Direct | 7 | exact-feature | 0.702 | [0.690, 0.722] | exact-feature |
| drive | 1 | SKV | 7 | exact-feature | 2.201 | [2.137, 2.228] | exact-feature |
| drive | 4 | Direct | 7 | exact-raster | 0.510 | [0.498, 0.574] | exact-raster |
| drive | 4 | SKV | 7 | exact-raster | 1.659 | [1.609, 1.850] | exact-raster |
| admin | 1 | Direct | 7 | gdal-feature | 0.651 | [0.616, 0.689] | gdal-feature, gdal-raster |
| admin | 1 | SKV | 7 | gdal-feature | 0.646 | [0.623, 0.667] | gdal-feature, gdal-raster |
| admin | 4 | Direct | 7 | gdal-feature | 1.222 | [1.113, 1.304] | gdal-feature, gdal-raster |
| admin | 4 | SKV | 7 | gdal-feature | 1.266 | [1.087, 1.286] | gdal-feature, gdal-raster |
| coast | 1 | Direct | 7 | terrio | 1.031 | [0.982, 1.088] | terrio |
| coast | 1 | SKV | 7 | terrio | 1.043 | [1.006, 1.078] | terrio |
| coast | 4 | Direct | 7 | terrio | 1.021 | [0.941, 1.188] | terrio |
| coast | 4 | SKV | 7 | terrio | 1.008 | [0.941, 1.130] | terrio |
| landsat | 1 | Direct | 6 | terrio | 1.142 | [1.099, 1.210] | terrio |
| landsat | 1 | SKV | 6 | terrio | 1.531 | [1.472, 1.652] | terrio |
| landsat | 4 | Direct | 6 | terrio | 1.629 | [1.430, 1.757] | terrio |
| landsat | 4 | SKV | 6 | terrio | 2.007 | [1.676, 2.117] | terrio |
| boxes | 1 | Direct | 7 | gdal-feature | 0.435 | [0.413, 0.466] | gdal-feature |
| boxes | 1 | SKV | 7 | gdal-feature | 0.487 | [0.446, 0.505] | gdal-feature |
| boxes | 4 | Direct | 7 | terrio | 1.181 | [1.138, 1.268] | terrio |
| boxes | 4 | SKV | 7 | terrio | 1.249 | [1.210, 1.295] | terrio |

## Individual rival times

The two exact columns are exactextract Python. A separate command experiment evaluates C++ and TBB. F and R denote feature and raster traversal. A successful answer to a different mathematical question is shown by its status. Its clock remains in the raw export.

| ID | CPUs | Exact F | Exact R | GDAL F | GDAL R | exactextractr | terra | Terrio | Cogzilla |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 1 | 11.70 | 47.87 | 11.84 | 75.52 | 24.83 | different definition | 9.12 | 14.99 |
| three | 4 | 11.69 | 18.22 | 11.74 | 43.79 | 24.74 | different definition | 10.20 | 15.02 |
| thirty | 1 | 41.30 | 53.14 | 41.62 | 83.22 | 53.22 | different definition | 33.51 | 56.84 |
| thirty | 4 | 23.75 | 24.82 | 23.27 | 54.46 | 40.50 | different definition | 26.10 | 43.58 |
| retail | 1 | 107.34 | 93.77 | 94.09 | 117.33 | 154.60 | different definition | 67.83 | 207.98 |
| retail | 4 | 109.14 | 74.41 | 91.18 | 86.90 | 138.62 | different definition | 36.24 | 205.84 |
| hex | 1 | 286.10 | 234.33 | 173.77 | 203.19 | 423.58 | different definition | 86.30 | 481.00 |
| hex | 4 | 304.55 | 216.56 | 178.41 | 178.67 | 439.75 | different definition | 43.06 | 481.07 |
| drive | 1 | 43.63 | 49.84 | 46.78 | 87.41 | 69.92 | different definition | 56.23 | 80.62 |
| drive | 4 | 49.20 | 32.36 | 45.77 | 56.01 | 53.65 | different definition | 41.85 | 81.22 |
| admin | 1 | 56.15 | 45.63 | 30.38 | 30.42 | 99.85 | different definition | 87.47 | 96.37 |
| admin | 4 | 55.81 | 44.98 | 30.28 | 30.55 | 99.05 | different definition | 36.95 | 96.29 |
| coast | 1 | 5.92 | 5.90 | 5.34 | 5.54 | 21.71 | different definition | 4.22 | 10.79 |
| coast | 4 | 6.91 | 6.55 | 6.58 | 7.21 | 22.29 | different definition | 4.04 | 10.74 |
| landsat | 1 | 59.12 | 70.66 | 55.42 | 87.34 | 144.31 | different definition | 48.98 | failed |
| landsat | 4 | 70.62 | 86.48 | 59.48 | 105.65 | 149.87 | different definition | 27.50 | failed |
| boxes | 1 | 242.35 | 198.82 | 49.68 | 99.64 | 608.04 | different definition | 111.47 | 590.26 |
| boxes | 4 | 264.60 | 184.47 | 77.45 | 66.53 | 590.41 | different definition | 52.05 | 587.02 |

## Confirmation

Only the following pairs triggered the independent 31-pair stage. Both stages show the paired median of rival time divided by target time, with the simultaneous interval. Values above one favor Skarve. A supported win requires the entire interval above 1.05. A loss requires the entire interval below 1/1.05. Rounding is for display only.

| ID | Target | Rival | 21 pairs | Interval | 31 pairs | Interval | Decision |
| --- | --- | --- | --- | --- | --- | --- | --- |
| three | Direct | terrio | 0.951 | [0.888, 0.970] | 0.887 | [0.870, 0.943] | loss |
| thirty | Direct | exactextractr | 0.888 | [0.845, 1.446] | 0.883 | [0.832, 0.964] | inconclusive |
| thirty | Direct | cogzilla | 0.972 | [0.931, 1.105] | 0.972 | [0.948, 1.001] | inconclusive |
| retail | SKV | terrio | 1.078 | [1.020, 1.320] | 1.195 | [1.077, 1.287] | win |

The full repeat roster had 0 conflicts between established results.

## Cost of building SKV

Build is the median of three local compilations in ms. Extra disk is MiB in addition to the original raster. Each line assumes a fresh build for the stated workload, even when several workloads share a raster. Count one complete batch as one query. The first integer n with B + nI < nD is a scenario from stage-one medians. The final two columns replay the original timed sequence with the median build charged once. An early crossing can be temporary. Positive savings mean that SKV cost less after all 21 calls.

| ID | CPUs | Build | MiB | vs direct | Fastest rival | vs rival | First observed vs rival | Saved ms vs rival |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 1 | 363.70 | 8.50 | 42 | terrio | 52 | none | -209.19 |
| three | 4 | 211.37 | 8.50 | 25 | terrio | 26 | none | -41.74 |
| thirty | 1 | 363.70 | 8.50 | 10 | terrio | 14 | 14 | 209.14 |
| thirty | 4 | 211.37 | 8.50 | 6 | gdal-feature | 13 | 12 | 160.34 |
| retail | 1 | 363.70 | 8.50 | 10 | terrio | 30 | none | -94.34 |
| retail | 4 | 211.37 | 8.50 | 14 | terrio | 80 | none | -130.50 |
| hex | 1 | 363.70 | 8.50 | 10 | terrio | never | none | -696.82 |
| hex | 4 | 211.37 | 8.50 | 8 | terrio | 59 | none | -130.32 |
| drive | 1 | 363.70 | 8.50 | 9 | exact-feature | 16 | 16 | 139.45 |
| drive | 4 | 211.37 | 8.50 | 5 | exact-raster | 17 | 16 | 70.67 |
| admin | 1 | 6.66 | 0.12 | never | gdal-feature | never | none | -359.74 |
| admin | 4 | 22.54 | 0.12 | 31 | gdal-feature | 4 | 5 | 94.48 |
| coast | 1 | 5.39 | 0.06 | 72 | terrio | 29 | none | -1.97 |
| coast | 4 | 5.64 | 0.06 | never | terrio | 2718 | 20 | 0.08 |
| landsat | 1 | 417.90 | 10.65 | 39 | terrio | 25 | none | -45.30 |
| landsat | 4 | 224.42 | 10.65 | 64 | terrio | 16 | 17 | 57.11 |
| boxes | 1 | 115.02 | 2.21 | 10 | gdal-feature | never | none | -1,235.41 |
| boxes | 4 | 66.75 | 2.21 | 31 | terrio | 7 | 7 | 154.76 |

[Crossover records](../data/recheck/export/costs.csv) also show sensitivity to the three individual builds and average total cost at 1, 10 and 100 requests. The [full scenarios](../data/recheck/export/all_in.csv) compare against all priced alternatives, including other indexes in the supplemental studies.

## How uncertain is payback?

Against direct Skarve, the least expensive external reader, or the cheaper of those two, how long might a new SKV need? Take the lowest eligible marginal median query time. The fastest reader can change across plausible times. Each range gives the first strict saving in complete calls. An open end includes the possibility that the build never pays back.

This [separate sensitivity analysis](../payback.py) takes the third and nineteenth of 21 times for each of the 180 stage-one slots. Two-sided sign bounds with a 5% family budget give at least 95% simultaneous coverage under the stated sampling assumptions. Subtract the upper SKV endpoint from the lowest rival lower endpoint to bound savings below. Use the lowest rival upper endpoint and lower SKV endpoint to bound them above. The final column also varies construction time over its observed minimum and maximum. Three builds give no useful 95% interval for construction time. Eligibility is held fixed.

| ID | CPUs | vs direct | vs external | vs either, estimate | vs either, fixed build | vs either, varying build |
| --- | --- | --- | --- | --- | --- | --- |
| three | 1 | 40–44 | 47–54 | 52 | 47–54 | 46–55 |
| three | 4 | 25–25 | 26–29 | 26 | 26–29 | 26–31 |
| thirty | 1 | 10–11 | 13–15 | 14 | 13–15 | 13–15 |
| thirty | 4 | 6–6 | 12–13 | 13 | 12–13 | 12–14 |
| retail | 1 | 10–11 | 22–37 | 30 | 22–37 | 21–38 |
| retail | 4 | 10–26 | 20 to never | 80 | 20 to never | 20 to never |
| hex | 1 | 10–11 | never | never | never | never |
| hex | 4 | 7–11 | 30 to never | 59 | 30 to never | 30 to never |
| drive | 1 | 9–9 | 15–16 | 16 | 15–16 | 15–16 |
| drive | 4 | 5–5 | 14–18 | 17 | 14–18 | 13–19 |
| admin | 1 | 3 to never | never | never | never | never |
| admin | 4 | 7 to never | 4–10 | 31 | 7 to never | 2 to never |
| coast | 1 | 24 to never | 19 to never | 72 | 24 to never | 23 to never |
| coast | 4 | 25 to never | 10 to never | never | 25 to never | 24 to never |
| landsat | 1 | 34–43 | 22–28 | 39 | 34–43 | 32–45 |
| landsat | 4 | 47–241 | 15–20 | 64 | 47–241 | 46–257 |
| boxes | 1 | 8–54 | never | never | never | never |
| boxes | 4 | 16–176 | 6–9 | 31 | 16–176 | 15–262 |

[All endpoints and possible fastest readers](../data/recheck/export/payback.csv) · [Measured sessions including fresh builds](RECHECK_SESSIONS.md). These calculations use differences of marginal medians. The pointwise paired saving in the dashboard instead takes the median difference within rounds.

## Precision sensitivity

Per eligible setting across both budgets, show the largest absolute and scaled errors and how many workload × budget cells had at least one error above 1e-9 × max(1, |reference|). The last column counts cells whose answer digests changed across timed rounds. The acceptance bound is 1e-5 with separate support, ID and extrema checks.

| Engine | Eligible | Max abs | Max scaled | Over tighter bound | Digest changed |
| --- | --- | --- | --- | --- | --- |
| skarve | 18 | 3.492e-10 | 1.316e-13 | 0 | 0 |
| skarve-skv | 18 | 3.492e-10 | 1.316e-13 | 0 | 0 |
| exact-feature | 18 | 0.00122 | 3.037e-08 | 4 | 0 |
| exact-raster | 18 | 0.00122 | 3.037e-08 | 4 | 0 |
| gdal-feature | 18 | 0.00122 | 3.037e-08 | 4 | 0 |
| gdal-raster | 18 | 0.00122 | 3.037e-08 | 4 | 0 |
| exactextractr | 18 | 144.4 | 6.914e-08 | 18 | 0 |
| terrio | 18 | 3.815e-05 | 1.422e-11 | 0 | 0 |
| cogzilla | 16 | 9.08e-08 | 2.563e-12 | 0 | 0 |

## Post-hoc checks of ordering and output stability

Of 239 supported directions, 239 kept a median beyond the same material margin in each of four subsets. 0 did not and 0 were unavailable. Use the selected stage for each pair. Compare early and late halves without the middle round. Separately compare rounds when the target ran before its rival with the opposite order. The smallest order subset had only 3 rounds. This check can reveal a reversal. The subsets overlap, give no new significance decision and cannot establish independence. [All complete pairs](../data/recheck/export/sensitivity.csv) include inconclusive cases.

The [answer digests](../data/recheck/export/answers.csv) cover the direct and SKV paths in the primary and any fresh confirmation blocks and the warm import controls, including workers that preload pandas. Only successful timed calls enter this diagnostic. A digest covers the serialized numeric columns and IDs in output order. Stability alone cannot establish accuracy.

| ID | Answers | Distinct digests |
| --- | --- | --- |
| three | 250 | 1 |
| thirty | 250 | 1 |
| retail | 250 | 1 |
| hex | 188 | 1 |
| drive | 188 | 1 |
| admin | 188 | 1 |
| coast | 188 | 1 |
| landsat | 188 | 1 |
| boxes | 188 | 1 |

## Did the same method return the same table across machines?

The [full panel](../data/recheck/export/host_answers.csv) covers 90 case and method combinations. It checks all timed calls on one and four CPUs in the initial and later samples and both complete public replicas. Each combination must be eligible in all eight settings. The selected confirmation block and warm-ups have no part in this comparison. Of 80 eligible combinations, 80 returned a single digest throughout. Direct and SKV also matched each other on 9 of 9 cases. These checks cover the serialized outputs of each adapter. A different digest can reflect row order or numeric formatting. A shared error can repeat.

| Setting | Eligible cases | Excluded cases | Eligible answers | Identical cases |
| --- | --- | --- | --- | --- |
| skarve | 9 | 0 | 1080 | 9 |
| skarve-skv | 9 | 0 | 1080 | 9 |
| exact-feature | 9 | 0 | 1080 | 9 |
| exact-raster | 9 | 0 | 1080 | 9 |
| gdal-feature | 9 | 0 | 1080 | 9 |
| gdal-raster | 9 | 0 | 1080 | 9 |
| exactextractr | 9 | 0 | 1080 | 9 |
| terra | 0 | 9 | 0 | 0 |
| terrio | 9 | 0 | 1080 | 9 |
| cogzilla | 8 | 1 | 960 | 8 |

## Which directions held on repetition?

[One row per original slot and applicable job](../data/recheck/export/replications.csv) records the later sample and the separate public jobs for each roster. Count only previously supported directions here. A missing setting or excluded replication cannot support the result. The last column counts entire pointwise sign intervals beyond the same 5% margin. These are descriptive checks. Repeated settings and hosts are not independent experiments in a single larger significance test.

| Sample | Original | Distinct repeated | Observations | Absent or excluded | Same margin | Inside margins | Opposite | Interval beyond |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Full public | win | 213 | 426 | 0 | 426 | 0 | 0 | 424 |
| Full public | loss | 26 | 52 | 0 | 43 | 4 | 5 | 39 |
| Later public | win | 213 | 213 | 0 | 210 | 3 | 0 | 209 |
| Later public | loss | 26 | 26 | 0 | 26 | 0 | 0 | 25 |

## Throughput and resource counters

Zones/s counts whole reported zones and divides by median elapsed seconds. CPU is median process CPU time in ms. Peak is the highest process high-water mark in MiB across timed rounds. **Skarve includes an unnecessary pandas import here.** See the [startup and memory checks](RECHECK_ACCESS.md) for identical records without that dependency and the [audit log](../DECISIONS.md). Logical reads can include repeated cached reads. Physical read counters may be zero on a warm cache.

| ID | CPUs | Engine | Zones/s | CPU | Peak | Logical MiB | Physical MiB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| three | 1 | skarve | 93.1 | 10.70 | 148.3 | 2.77 | 0.00 |
| three | 1 | skarve-skv | 481.0 | 2.05 | 136.9 | 0.29 | 0.00 |
| three | 1 | terrio | 109.6 | 9.10 | 80.0 | 2.98 | 0.00 |
| three | 4 | skarve | 93.1 | 11.08 | 141.8 | 2.77 | 0.00 |
| three | 4 | skarve-skv | 483.1 | 2.39 | 136.3 | 0.29 | 0.00 |
| three | 4 | terrio | 98.0 | 12.11 | 80.0 | 2.98 | 0.00 |
| thirty | 1 | skarve | 23.5 | 42.45 | 152.9 | 8.57 | 0.00 |
| thirty | 1 | skarve-skv | 167.0 | 5.91 | 137.7 | 1.04 | 0.00 |
| thirty | 1 | terrio | 29.8 | 33.48 | 98.0 | 8.78 | 0.00 |
| thirty | 4 | skarve | 22.3 | 45.27 | 152.7 | 8.57 | 0.00 |
| thirty | 4 | skarve-skv | 165.7 | 6.37 | 136.7 | 1.04 | 0.00 |
| thirty | 4 | gdal-feature | 43.0 | 45.68 | 127.1 | 8.55 | 0.00 |
| retail | 1 | skarve | 2,760.1 | 92.73 | 164.8 | 11.91 | 0.00 |
| retail | 1 | skarve-skv | 4,601.2 | 55.56 | 143.8 | 9.95 | 0.00 |
| retail | 1 | terrio | 3,774.3 | 67.59 | 126.8 | 11.32 | 0.00 |
| retail | 4 | skarve | 5,217.4 | 104.98 | 188.0 | 11.91 | 0.00 |
| retail | 4 | skarve-skv | 7,622.6 | 67.12 | 145.9 | 10.22 | 0.00 |
| retail | 4 | terrio | 7,064.2 | 92.31 | 142.8 | 11.45 | 0.00 |
| hex | 1 | skarve | 14,669.9 | 139.59 | 169.8 | 10.89 | 0.00 |
| hex | 1 | skarve-skv | 20,180.6 | 101.46 | 171.3 | 9.34 | 0.00 |
| hex | 1 | terrio | 23,730.0 | 86.21 | 144.5 | 10.80 | 0.00 |
| hex | 4 | skarve | 29,794.4 | 166.57 | 190.9 | 13.52 | 0.00 |
| hex | 4 | skarve-skv | 51,922.3 | 139.86 | 147.6 | 11.51 | 0.00 |
| hex | 4 | terrio | 47,564.7 | 114.92 | 155.1 | 10.93 | 0.00 |
| drive | 1 | skarve | 193.2 | 62.10 | 155.1 | 8.81 | 0.00 |
| drive | 1 | skarve-skv | 602.5 | 19.89 | 139.4 | 2.11 | 0.00 |
| drive | 1 | exact-feature | 275.0 | 43.57 | 106.7 | 8.70 | 0.00 |
| drive | 4 | skarve | 188.9 | 63.93 | 154.6 | 8.81 | 0.00 |
| drive | 4 | skarve-skv | 611.4 | 20.78 | 139.6 | 2.11 | 0.00 |
| drive | 4 | exact-raster | 370.8 | 68.15 | 143.1 | 10.29 | 0.00 |
| admin | 1 | skarve | 8,908.8 | 46.69 | 151.1 | 3.78 | 0.00 |
| admin | 1 | skarve-skv | 8,816.8 | 47.17 | 149.4 | 3.78 | 0.00 |
| admin | 1 | gdal-feature | 13,692.6 | 30.35 | 93.4 | 3.83 | 0.00 |
| admin | 4 | skarve | 16,803.5 | 50.15 | 152.5 | 3.78 | 0.00 |
| admin | 4 | skarve-skv | 17,318.6 | 51.97 | 153.5 | 4.61 | 0.00 |
| admin | 4 | gdal-feature | 13,736.2 | 30.29 | 93.3 | 3.83 | 0.00 |
| coast | 1 | skarve | 1,460.5 | 4.08 | 136.7 | 0.33 | 0.00 |
| coast | 1 | skarve-skv | 1,487.9 | 4.01 | 137.2 | 0.35 | 0.00 |
| coast | 1 | terrio | 1,421.2 | 4.20 | 69.0 | 0.28 | 0.00 |
| coast | 4 | skarve | 1,521.5 | 4.69 | 136.5 | 0.33 | 0.00 |
| coast | 4 | skarve-skv | 1,486.1 | 4.72 | 137.3 | 0.35 | 0.00 |
| coast | 4 | terrio | 1,485.3 | 8.38 | 71.4 | 0.41 | 0.00 |
| landsat | 1 | skarve | 23.3 | 42.87 | 146.7 | 8.45 | 0.00 |
| landsat | 1 | skarve-skv | 31.2 | 32.00 | 137.8 | 7.53 | 0.00 |
| landsat | 1 | terrio | 20.4 | 48.92 | 100.1 | 8.66 | 0.00 |
| landsat | 4 | skarve | 59.0 | 51.37 | 148.4 | 8.45 | 0.00 |
| landsat | 4 | skarve-skv | 74.5 | 45.94 | 138.4 | 7.53 | 0.00 |
| landsat | 4 | terrio | 36.4 | 65.78 | 112.5 | 9.91 | 0.00 |
| boxes | 1 | skarve | 35,981.0 | 113.79 | 176.9 | 3.96 | 0.00 |
| boxes | 1 | skarve-skv | 40,209.1 | 101.79 | 215.8 | 3.42 | 0.00 |
| boxes | 1 | gdal-feature | 82,449.7 | 49.63 | 119.8 | 3.46 | 0.00 |
| boxes | 4 | skarve | 94,255.8 | 143.69 | 172.8 | 4.11 | 0.00 |
| boxes | 4 | skarve-skv | 99,174.2 | 146.19 | 149.7 | 4.08 | 0.00 |
| boxes | 4 | terrio | 78,698.2 | 160.16 | 175.5 | 4.77 | 0.00 |

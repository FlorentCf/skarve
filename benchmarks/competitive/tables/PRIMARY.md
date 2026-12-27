# Registered results

[Report](../COMPETITIVE_RESULTS.md) · [Decision rule](../BENCHMARK_METHODOLOGY.md) · [Every pair and both intervals](../data/export/pairs.csv) · [Selected stages](../data/export/decisions.csv)

All latencies are median milliseconds for one complete call from file paths to a numeric table. Each process imports its packages in advance and reopens its inputs. One or four logical CPUs on the same local Xeon are available to each method. The OS page cache can be warm. The indexed clock starts with a built SKV. Its construction is charged below.

| Skarve | Against | Win | Loss | Equivalent | Inconclusive | Excluded | Total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Direct | External settings | 60 | 15 | 0 | 49 | 20 | 144 |
| SKV | External settings | 111 | 1 | 0 | 12 | 20 | 144 |
| SKV | Direct Skarve | 11 | 0 | 0 | 7 | 0 | 18 |

The same library can contribute multiple strategies. Counts are decisions about settings on these workloads. They do not estimate a market share or a probability of success. “All” requires a simultaneous material win against every eligible external setting in the registered roster. “Open” has no supported loss but insufficient evidence to clear all settings. The excluded terra settings use a different area rule. The additional Landsat exclusions come from Cogzilla's block limit. The current planar terra comparison is a separate study.

## Lowest rival median and decisions

Stage-one times stay together. The fastest rival is selected after measurement for orientation. The decision columns use **all** eligible rivals and the registered confirmation rule. A supported loss can be to a different engine from the one with the lowest median.

| Workload | CPUs | Direct | SKV | Rival | ms | Eligible | Direct decision | SKV decision |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 km radius | 1 | 32.46 | 3.28 | terrio | 16.16 | 7 | lost to exact-feature, gdal-feature, terrio, cogzilla | all |
| 3 km radius | 4 | 34.05 | 3.77 | terrio | 19.28 | 7 | lost to exact-feature, gdal-feature | all |
| 30 km radius | 1 | 122.39 | 12.45 | terrio | 69.46 | 7 | lost to exact-feature | all |
| 30 km radius | 4 | 117.92 | 11.17 | exact-feature | 53.47 | 7 | lost to exact-feature, exact-raster, gdal-feature, terrio | all |
| 256 stores | 1 | 173.92 | 76.04 | terrio | 163.50 | 7 | open | all |
| 256 stores | 4 | 124.60 | 46.84 | terrio | 126.22 | 7 | open | all |
| 2,048 H3 cells | 1 | 193.68 | 111.40 | terrio | 252.95 | 7 | open | all |
| 2,048 H3 cells | 4 | 232.32 | 64.01 | terrio | 145.94 | 7 | open | all |
| 12 road catchments | 1 | 124.75 | 22.32 | gdal-feature | 90.92 | 7 | lost to exact-feature | all |
| 12 road catchments | 4 | 165.20 | 27.15 | exact-raster | 80.51 | 7 | lost to exact-raster, gdal-feature | all |
| 416 reporting areas | 1 | 71.43 | 72.34 | gdal-raster | 50.19 | 7 | lost to gdal-raster | lost to gdal-raster |
| 416 reporting areas | 4 | 45.67 | 52.10 | gdal-feature | 50.64 | 7 | open | open |
| 6 coastal districts | 1 | 5.36 | 5.32 | terrio | 6.65 | 7 | open | open |
| 6 coastal districts | 4 | 7.28 | 7.13 | terrio | 9.72 | 7 | open | open |
| 4 satellite bands | 1 | 84.36 | 82.01 | terrio | 99.78 | 6 | open | open |
| 4 satellite bands | 4 | 38.13 | 37.79 | terrio | 63.58 | 6 | all | open |
| 4,096 rectangles | 1 | 143.26 | 84.59 | gdal-feature | 181.88 | 7 | open | open |
| 4,096 rectangles | 4 | 86.41 | 67.60 | terrio | 172.33 | 7 | all | all |

## The strongest eligible external setting

For each rival take the median of its time divided by the target time within each round. Use the registered stage for that pair. Now take the minimum over eligible external settings. This measures the toughest comparison against **one fixed reader**. Selecting a different reader on every round, comparing marginal medians or including preprocessing changes the question.

The minimum paired ratio is an estimate selected from several measurements. If all the simultaneous intervals cover, the true minimum lies between the smallest lower endpoint and the smallest upper endpoint. Different readers can supply the estimate and either bound. The last column retains every reader whose lower endpoint is at most that smallest upper endpoint. This is a derived summary of the original intervals. It supplies no additional verdicts or proof of equivalence among those readers. [Full precision, endpoints, exclusions and confirmation stages](../data/export/strongest.csv)

| ID | CPUs | Target | Eligible | Minimum at | Ratio | Simultaneous bounds | Possible minimizers |
| --- | --- | --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 7 | terrio | 0.494 | [0.393, 0.596] | exact-feature, gdal-feature, terrio, cogzilla |
| three | 1 | SKV | 7 | terrio | 4.999 | [2.263, 6.576] | exact-feature, gdal-feature, exactextractr, terrio, cogzilla |
| three | 4 | Direct | 7 | terrio | 0.593 | [0.363, 0.683] | exact-feature, gdal-feature, terrio, cogzilla |
| three | 4 | SKV | 7 | terrio | 5.091 | [1.777, 6.590] | exact-feature, exact-raster, gdal-feature, exactextractr, terrio, cogzilla |
| thirty | 1 | Direct | 7 | terrio | 0.584 | [0.413, 0.861] | exact-feature, exact-raster, gdal-feature, terrio |
| thirty | 1 | SKV | 7 | terrio | 5.540 | [2.801, 9.958] | exact-feature, exact-raster, gdal-feature, gdal-raster, exactextractr, terrio, cogzilla |
| thirty | 4 | Direct | 7 | gdal-feature | 0.447 | [0.323, 0.628] | exact-feature, exact-raster, gdal-feature, terrio, cogzilla |
| thirty | 4 | SKV | 7 | exact-feature | 4.620 | [2.887, 7.476] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio, cogzilla |
| retail | 1 | Direct | 7 | terrio | 0.901 | [0.577, 1.133] | exact-feature, exact-raster, gdal-feature, terrio |
| retail | 1 | SKV | 7 | gdal-feature | 2.281 | [1.332, 3.155] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio, cogzilla |
| retail | 4 | Direct | 7 | terrio | 0.956 | [0.685, 1.335] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio, cogzilla |
| retail | 4 | SKV | 7 | terrio | 2.282 | [1.165, 3.472] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio |
| hex | 1 | Direct | 7 | terrio | 1.412 | [0.503, 2.275] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio, cogzilla |
| hex | 1 | SKV | 7 | terrio | 2.061 | [1.323, 4.101] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio, cogzilla |
| hex | 4 | Direct | 7 | terrio | 0.680 | [0.526, 1.101] | terrio |
| hex | 4 | SKV | 7 | terrio | 2.775 | [1.347, 5.056] | exact-raster, gdal-feature, gdal-raster, terrio |
| drive | 1 | Direct | 7 | gdal-feature | 0.727 | [0.442, 0.947] | exact-feature, exact-raster, gdal-feature, terrio, cogzilla |
| drive | 1 | SKV | 7 | gdal-feature | 4.283 | [2.505, 5.662] | exact-feature, exact-raster, gdal-feature, terrio, cogzilla |
| drive | 4 | Direct | 7 | exact-raster | 0.577 | [0.289, 0.849] | exact-feature, exact-raster, gdal-feature, gdal-raster, exactextractr, terrio, cogzilla |
| drive | 4 | SKV | 7 | exact-raster | 3.144 | [2.077, 4.331] | exact-feature, exact-raster, gdal-feature, gdal-raster, exactextractr, terrio, cogzilla |
| admin | 1 | Direct | 7 | gdal-raster | 0.703 | [0.540, 0.793] | gdal-feature, gdal-raster |
| admin | 1 | SKV | 7 | gdal-raster | 0.684 | [0.503, 0.808] | exact-raster, gdal-feature, gdal-raster |
| admin | 4 | Direct | 7 | gdal-feature | 1.093 | [0.604, 1.833] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio |
| admin | 4 | SKV | 7 | gdal-feature | 0.962 | [0.736, 1.349] | exact-raster, gdal-feature, gdal-raster, terrio |
| coast | 1 | Direct | 7 | terrio | 1.154 | [0.527, 1.848] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio, cogzilla |
| coast | 1 | SKV | 7 | terrio | 1.245 | [0.984, 1.662] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio |
| coast | 4 | Direct | 7 | terrio | 1.382 | [0.732, 1.953] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio, cogzilla |
| coast | 4 | SKV | 7 | terrio | 1.384 | [0.657, 1.909] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio, cogzilla |
| landsat | 1 | Direct | 6 | terrio | 1.200 | [0.706, 2.011] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio |
| landsat | 1 | SKV | 6 | terrio | 1.409 | [0.959, 2.084] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio |
| landsat | 4 | Direct | 6 | terrio | 1.522 | [1.069, 2.868] | exact-feature, exact-raster, gdal-feature, terrio |
| landsat | 4 | SKV | 6 | terrio | 1.529 | [1.006, 2.752] | exact-feature, gdal-feature, terrio |
| boxes | 1 | Direct | 7 | gdal-feature | 1.175 | [0.425, 2.061] | gdal-feature, gdal-raster, terrio |
| boxes | 1 | SKV | 7 | gdal-feature | 1.976 | [0.935, 3.825] | exact-raster, gdal-feature, gdal-raster, terrio |
| boxes | 4 | Direct | 7 | terrio | 1.819 | [1.272, 3.100] | exact-raster, gdal-feature, gdal-raster, terrio |
| boxes | 4 | SKV | 7 | terrio | 2.549 | [1.533, 6.512] | exact-feature, exact-raster, gdal-feature, gdal-raster, terrio |

## Individual rival times

The two exact columns are exactextract Python. A separate command experiment evaluates C++ and TBB. F and R denote feature and raster traversal. A successful answer to a different mathematical question is shown by its status. Its clock remains in the raw export.

| ID | CPUs | Exact F | Exact R | GDAL F | GDAL R | exactextractr | terra | Terrio | Cogzilla |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 1 | 21.15 | 83.68 | 20.97 | 117.15 | 45.60 | different definition | 16.16 | 22.61 |
| three | 4 | 21.38 | 35.39 | 19.96 | 89.80 | 43.61 | different definition | 19.28 | 24.94 |
| thirty | 1 | 89.74 | 112.30 | 83.36 | 152.41 | 213.73 | different definition | 69.46 | 133.69 |
| thirty | 4 | 53.47 | 58.45 | 55.37 | 110.22 | 172.53 | different definition | 75.28 | 101.66 |
| retail | 1 | 222.12 | 197.48 | 169.85 | 390.84 | 660.93 | different definition | 163.50 | 344.00 |
| retail | 4 | 225.79 | 143.83 | 190.63 | 196.78 | 543.58 | different definition | 126.22 | 363.74 |
| hex | 1 | 562.91 | 478.21 | 338.60 | 575.26 | 1,738.30 | different definition | 252.95 | 844.19 |
| hex | 4 | 582.74 | 399.29 | 366.79 | 354.23 | 1,455.04 | different definition | 145.94 | 774.24 |
| drive | 1 | 97.46 | 120.63 | 90.92 | 272.92 | 220.19 | different definition | 102.80 | 138.07 |
| drive | 4 | 113.52 | 80.51 | 103.09 | 153.75 | 194.06 | different definition | 94.30 | 146.94 |
| admin | 1 | 96.31 | 78.55 | 52.31 | 50.19 | 190.02 | different definition | 145.08 | 135.60 |
| admin | 4 | 100.66 | 83.95 | 50.64 | 55.94 | 247.86 | different definition | 78.33 | 144.08 |
| coast | 1 | 9.83 | 9.24 | 9.02 | 9.37 | 41.82 | different definition | 6.65 | 16.66 |
| coast | 4 | 15.17 | 12.69 | 14.90 | 14.96 | 69.20 | different definition | 9.72 | 20.74 |
| landsat | 1 | 175.14 | 255.81 | 146.47 | 312.43 | 1,293.08 | different definition | 99.78 | failed |
| landsat | 4 | 156.11 | 186.80 | 164.84 | 257.39 | 1,005.19 | different definition | 63.58 | failed |
| boxes | 1 | 550.35 | 454.56 | 181.88 | 371.60 | 2,038.15 | different definition | 329.87 | 965.70 |
| boxes | 4 | 584.70 | 337.27 | 228.29 | 177.94 | 2,081.22 | different definition | 172.33 | 922.54 |

## Confirmation

Only the following pairs triggered the independent 31-pair stage. Both stages show the paired median of rival time divided by target time, with the simultaneous interval. Values above one favor Skarve. A supported win requires the entire interval above 1.05. A loss requires the entire interval below 1/1.05. Rounding is for display only.

| ID | Target | Rival | 21 pairs | Interval | 31 pairs | Interval | Decision |
| --- | --- | --- | --- | --- | --- | --- | --- |
| three | Direct | exact-raster | 1.047 | [0.754, 1.439] | 1.002 | [0.862, 1.066] | inconclusive |
| thirty | Direct | gdal-raster | 0.941 | [0.667, 1.290] | 0.883 | [0.724, 1.113] | inconclusive |
| thirty | Direct | exactextractr | 1.220 | [0.554, 4.026] | 1.062 | [0.673, 2.010] | inconclusive |
| thirty | Direct | cogzilla | 0.827 | [0.672, 1.217] | 0.821 | [0.622, 1.244] | inconclusive |
| retail | Direct | exact-raster | 1.081 | [0.774, 1.623] | 1.174 | [0.992, 1.575] | inconclusive |
| retail | Direct | terrio | 1.017 | [0.666, 1.356] | 0.956 | [0.724, 1.335] | inconclusive |

The full repeat roster had 0 conflicts between established results.

## Cost of building SKV

Build is the median of three local compilations in ms. Extra disk is MiB in addition to the original raster. Each line assumes a fresh build for the stated workload, even when several workloads share a raster. Count one complete batch as one query. The first integer n with B + nI < nD is a scenario from stage-one medians. The final two columns replay the original timed sequence with the median build charged once. An early crossing can be temporary. Positive savings mean that SKV cost less after all 21 calls.

| ID | CPUs | Build | MiB | vs direct | Fastest rival | vs rival | First observed vs rival | Saved ms vs rival |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | 1 | 634.01 | 8.50 | 22 | terrio | 50 | none | -377.80 |
| three | 4 | 343.33 | 8.50 | 12 | terrio | 23 | 19 | 36.32 |
| thirty | 1 | 634.01 | 8.50 | 6 | terrio | 12 | 11 | 732.83 |
| thirty | 4 | 343.33 | 8.50 | 4 | exact-feature | 9 | 9 | 659.70 |
| retail | 1 | 634.01 | 8.50 | 7 | terrio | 8 | 7 | 1,541.26 |
| retail | 4 | 343.33 | 8.50 | 5 | terrio | 5 | 4 | 1,181.33 |
| hex | 1 | 634.01 | 8.50 | 8 | terrio | 5 | 6 | 2,554.24 |
| hex | 4 | 343.33 | 8.50 | 3 | terrio | 5 | 3 | 1,867.79 |
| drive | 1 | 634.01 | 8.50 | 7 | gdal-feature | 10 | 8 | 989.00 |
| drive | 4 | 343.33 | 8.50 | 3 | exact-raster | 7 | 7 | 989.58 |
| admin | 1 | 11.02 | 0.12 | never | gdal-raster | never | none | -594.22 |
| admin | 4 | 11.94 | 0.12 | never | gdal-feature | never | 4 | -33.27 |
| coast | 1 | 8.54 | 0.06 | 224 | terrio | 7 | 7 | 22.98 |
| coast | 4 | 11.00 | 0.06 | 78 | terrio | 5 | 7 | 27.31 |
| landsat | 1 | 617.30 | 10.65 | 264 | terrio | 35 | 21 | 10.11 |
| landsat | 4 | 346.91 | 10.65 | 1011 | terrio | 14 | 15 | 129.47 |
| boxes | 1 | 184.81 | 2.21 | 4 | gdal-feature | 2 | 4 | 1,442.65 |
| boxes | 4 | 156.73 | 2.21 | 9 | terrio | 2 | 2 | 2,612.10 |

[Crossover records](../data/export/costs.csv) also show sensitivity to the three individual builds and average total cost at 1, 10 and 100 requests. The [full scenarios](../data/export/all_in.csv) compare against all priced alternatives, including other indexes in the supplemental studies.

## How uncertain is payback?

Against direct Skarve, the least expensive external reader, or the cheaper of those two, how long might a new SKV need? Take the lowest eligible marginal median query time. The fastest reader can change across plausible times. Each range gives the first strict saving in complete calls. An open end includes the possibility that the build never pays back.

This [separate sensitivity analysis](../payback.py) takes the third and nineteenth of 21 times for each of the 180 stage-one slots. Two-sided sign bounds with a 5% family budget give at least 95% simultaneous coverage under the stated sampling assumptions. Subtract the upper SKV endpoint from the lowest rival lower endpoint to bound savings below. Use the lowest rival upper endpoint and lower SKV endpoint to bound them above. The final column also varies construction time over its observed minimum and maximum. Three builds give no useful 95% interval for construction time. Eligibility is held fixed.

| ID | CPUs | vs direct | vs external | vs either, estimate | vs either, fixed build | vs either, varying build |
| --- | --- | --- | --- | --- | --- | --- |
| three | 1 | 18–26 | 38–68 | 50 | 38–68 | 36–73 |
| three | 4 | 8–15 | 15–36 | 23 | 15–36 | 15–50 |
| thirty | 1 | 5–8 | 8–17 | 12 | 8–17 | 7–18 |
| thirty | 4 | 3–4 | 6–16 | 9 | 6–16 | 6–23 |
| retail | 1 | 4–11 | 5–14 | 8 | 5–14 | 5–15 |
| retail | 4 | 2–43 | 3–10164 | 5 | 3–10164 | 3–14354 |
| hex | 1 | 4 to never | 3 to never | 8 | 4 to never | 4 to never |
| hex | 4 | 2–5 | 2–247 | 5 | 2–247 | 2–348 |
| drive | 1 | 5–8 | 7–14 | 10 | 7–14 | 7–15 |
| drive | 4 | 2–4 | 3–15 | 7 | 3–15 | 3–21 |
| admin | 1 | 1 to never | never | never | never | never |
| admin | 4 | 1 to never | 1 to never | never | 1 to never | 1 to never |
| coast | 1 | 2 to never | 2 to never | 224 | 2 to never | 2 to never |
| coast | 4 | 2 to never | 2 to never | 78 | 2 to never | 2 to never |
| landsat | 1 | 7 to never | 6 to never | 264 | 7 to never | 7 to never |
| landsat | 4 | 10 to never | 7 to never | 1011 | 10 to never | 9 to never |
| boxes | 1 | 2 to never | 2 to never | 4 | 2 to never | 2 to never |
| boxes | 4 | 2 to never | 1–6 | 9 | 2 to never | 2 to never |

[All endpoints and possible fastest readers](../data/export/payback.csv) · [Measured sessions including fresh builds](SESSIONS.md). These calculations use differences of marginal medians. The pointwise paired saving in the dashboard instead takes the median difference within rounds.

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

Of 198 supported directions, 198 kept a median beyond the same material margin in each of four subsets. 0 did not and 0 were unavailable. Use the selected stage for each pair. Compare early and late halves without the middle round. Separately compare rounds when the target ran before its rival with the opposite order. The smallest order subset had only 3 rounds. This check can reveal a reversal. The subsets overlap, give no new significance decision and cannot establish independence. [All complete pairs](../data/export/sensitivity.csv) include inconclusive cases.

The [answer digests](../data/export/answers.csv) cover the direct and SKV paths in the primary and any fresh confirmation blocks and the warm import controls, including workers that preload pandas. Only successful timed calls enter this diagnostic. A digest covers the serialized numeric columns and IDs in output order. Stability alone cannot establish accuracy.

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

The [full panel](../data/export/host_answers.csv) covers 90 case and method combinations. It checks all timed calls on one and four CPUs in the initial and later samples and both complete public replicas. Each combination must be eligible in all eight settings. The selected confirmation block and warm-ups have no part in this comparison. Of 80 eligible combinations, 80 returned a single digest throughout. Direct and SKV also matched each other on 9 of 9 cases. These checks cover the serialized outputs of each adapter. A different digest can reflect row order or numeric formatting. A shared error can repeat.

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

[One row per original slot and applicable job](../data/export/replications.csv) records the later sample and the separate public jobs for each roster. Count only previously supported directions here. A missing setting or excluded replication cannot support the result. The last column counts entire pointwise sign intervals beyond the same 5% margin. These are descriptive checks. Repeated settings and hosts are not independent experiments in a single larger significance test.

| Sample | Original | Distinct repeated | Observations | Absent or excluded | Same margin | Inside margins | Opposite | Interval beyond |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Full public | win | 182 | 364 | 0 | 362 | 0 | 2 | 359 |
| Full public | loss | 16 | 32 | 0 | 32 | 0 | 0 | 32 |
| Later public | win | 182 | 182 | 0 | 181 | 0 | 1 | 179 |
| Later public | loss | 16 | 16 | 0 | 16 | 0 | 0 | 16 |

## Throughput and resource counters

Zones/s counts whole reported zones and divides by median elapsed seconds. CPU is median process CPU time in ms. Peak is the highest process high-water mark in MiB across timed rounds. **Skarve includes an unnecessary pandas import here.** See the [startup and memory checks](ACCESS.md) for identical records without that dependency and the [audit log](../DECISIONS.md). Logical reads can include repeated cached reads. Physical read counters may be zero on a warm cache.

| ID | CPUs | Engine | Zones/s | CPU | Peak | Logical MiB | Physical MiB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| three | 1 | skarve | 30.8 | 32.30 | 136.9 | 2.79 | 0.00 |
| three | 1 | skarve-skv | 304.7 | 3.10 | 126.6 | 0.30 | 0.00 |
| three | 1 | terrio | 61.9 | 16.04 | 67.8 | 2.98 | 0.00 |
| three | 4 | skarve | 29.4 | 31.03 | 131.5 | 2.79 | 0.00 |
| three | 4 | skarve-skv | 265.3 | 2.08 | 124.2 | 0.30 | 0.00 |
| three | 4 | terrio | 51.9 | 18.67 | 67.9 | 2.98 | 0.00 |
| thirty | 1 | skarve | 8.2 | 120.73 | 142.5 | 8.58 | 0.00 |
| thirty | 1 | skarve-skv | 80.3 | 11.57 | 127.4 | 1.05 | 0.00 |
| thirty | 1 | terrio | 14.4 | 69.25 | 86.5 | 8.78 | 0.00 |
| thirty | 4 | skarve | 8.5 | 115.48 | 141.0 | 8.58 | 0.00 |
| thirty | 4 | skarve-skv | 89.5 | 8.64 | 127.1 | 1.05 | 0.00 |
| thirty | 4 | exact-feature | 18.7 | 103.39 | 115.9 | 8.52 | 0.00 |
| retail | 1 | skarve | 1,472.0 | 171.54 | 147.9 | 11.16 | 0.00 |
| retail | 1 | skarve-skv | 3,366.6 | 74.74 | 129.4 | 9.47 | 0.00 |
| retail | 1 | terrio | 1,565.8 | 162.26 | 118.6 | 11.32 | 0.00 |
| retail | 4 | skarve | 2,054.6 | 321.02 | 172.7 | 16.43 | 0.00 |
| retail | 4 | skarve-skv | 5,465.4 | 72.03 | 133.6 | 9.47 | 0.00 |
| retail | 4 | terrio | 2,028.2 | 233.89 | 131.7 | 11.45 | 0.00 |
| hex | 1 | skarve | 10,574.3 | 191.70 | 155.8 | 10.89 | 0.00 |
| hex | 1 | skarve-skv | 18,383.6 | 109.97 | 130.5 | 11.51 | 0.00 |
| hex | 1 | terrio | 8,096.6 | 251.20 | 130.6 | 10.80 | 0.00 |
| hex | 4 | skarve | 8,815.6 | 754.47 | 189.0 | 37.61 | 0.00 |
| hex | 4 | skarve-skv | 31,994.0 | 143.37 | 135.7 | 11.51 | 0.00 |
| hex | 4 | terrio | 14,033.0 | 292.27 | 142.9 | 10.93 | 0.00 |
| drive | 1 | skarve | 96.2 | 123.47 | 143.1 | 8.73 | 0.00 |
| drive | 1 | skarve-skv | 537.5 | 21.65 | 127.4 | 2.03 | 0.00 |
| drive | 1 | gdal-feature | 132.0 | 90.88 | 93.3 | 8.74 | 0.00 |
| drive | 4 | skarve | 72.6 | 162.31 | 141.2 | 8.73 | 0.00 |
| drive | 4 | skarve-skv | 442.0 | 26.71 | 130.2 | 2.03 | 0.00 |
| drive | 4 | exact-raster | 149.1 | 180.25 | 123.2 | 10.29 | 0.00 |
| admin | 1 | skarve | 5,823.6 | 71.26 | 129.7 | 3.78 | 0.00 |
| admin | 1 | skarve-skv | 5,750.7 | 72.08 | 129.9 | 4.61 | 0.00 |
| admin | 1 | gdal-raster | 8,288.8 | 50.10 | 82.6 | 3.83 | 0.00 |
| admin | 4 | skarve | 9,109.1 | 90.29 | 135.8 | 4.01 | 0.00 |
| admin | 4 | skarve-skv | 7,985.2 | 96.34 | 136.2 | 4.61 | 0.00 |
| admin | 4 | gdal-feature | 8,214.5 | 50.62 | 79.3 | 3.83 | 0.00 |
| coast | 1 | skarve | 1,118.9 | 5.11 | 124.8 | 0.33 | 0.00 |
| coast | 1 | skarve-skv | 1,127.0 | 4.88 | 126.6 | 0.35 | 0.00 |
| coast | 1 | terrio | 902.6 | 6.46 | 57.2 | 0.28 | 0.00 |
| coast | 4 | skarve | 824.6 | 5.33 | 124.9 | 0.33 | 0.00 |
| coast | 4 | skarve-skv | 840.9 | 4.74 | 127.1 | 0.35 | 0.00 |
| coast | 4 | terrio | 617.4 | 14.24 | 58.9 | 0.41 | 0.00 |
| landsat | 1 | skarve | 11.9 | 84.05 | 135.6 | 8.45 | 0.00 |
| landsat | 1 | skarve-skv | 12.2 | 81.65 | 127.2 | 7.53 | 0.00 |
| landsat | 1 | terrio | 10.0 | 98.50 | 84.2 | 8.66 | 0.00 |
| landsat | 4 | skarve | 26.2 | 98.81 | 136.8 | 8.45 | 0.00 |
| landsat | 4 | skarve-skv | 26.5 | 68.25 | 126.6 | 7.53 | 0.00 |
| landsat | 4 | terrio | 15.7 | 131.46 | 100.0 | 9.91 | 0.00 |
| boxes | 1 | skarve | 28,591.9 | 132.48 | 147.8 | 3.96 | 0.00 |
| boxes | 1 | skarve-skv | 48,421.9 | 84.40 | 133.7 | 3.74 | 0.00 |
| boxes | 1 | gdal-feature | 22,520.2 | 181.97 | 105.5 | 3.46 | 0.00 |
| boxes | 4 | skarve | 47,401.9 | 238.14 | 161.9 | 6.02 | 0.00 |
| boxes | 4 | skarve-skv | 60,595.3 | 146.79 | 141.4 | 4.08 | 0.00 |
| boxes | 4 | terrio | 23,768.3 | 433.13 | 154.0 | 4.84 | 0.00 |

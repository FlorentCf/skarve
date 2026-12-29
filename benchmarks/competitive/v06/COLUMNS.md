# Cogzilla band order and native block limits

[Follow-up specification](POSITIONS.md) · [Raw follow-up](public/next-positions) · [Answers and column names](export/cells.csv) · [All failures](ELIGIBILITY.md)

The original adapter expected source-numbered multi-band columns. In 16 of 18 original spread settings a missing column prevented verification. These remain excluded. The follow-up reran all 18 selections with two configurations, both Skarve objects and plans. All medians in the table come from this second worker alone. The old column is only the eligibility status on the original worker.

The multi-band call tries complete source numbers first, then complete positional numbers. The second method requests each band in order on one reader. Both paths check IDs, order and all requested statistics. The observed calls, schema and naming mode for each eligible result are in the cell export. A dash means no eligible median.

## Query medians in milliseconds

| Case | CPUs | Order | Old | Direct | Auto | Plan | Plan on SKV | Labels | Multi | Per band |
|---|---:|---|---|---:|---:|---:|---:|---|---:|---:|
| brussels_20_stores | 1 | 20,1,14,7 | excluded | 53.876 | 52.661 | 28.253 | 28.138 | position | 2747.421 | 9877.334 |
| brussels_20_stores | 4 | 20,1,14,7 | excluded | 23.880 | 24.228 | 16.556 | 16.285 | position | 2742.067 | 9853.146 |
| brussels_20_thirty | 1 | 20,1,14,7 | excluded | 31.750 | 22.407 | 31.665 | 22.390 | position | 305.326 | 601.582 |
| brussels_20_thirty | 4 | 20,1,14,7 | excluded | 11.475 | 9.978 | 14.385 | 10.890 | position | 284.335 | 581.027 |
| brussels_20_three | 1 | 20,1,14,7 | excluded | 11.247 | 9.853 | 11.375 | 9.877 | position | 24.225 | 52.890 |
| brussels_20_three | 4 | 20,1,14,7 | excluded | 5.158 | 4.624 | 6.831 | 7.007 | position | 17.963 | 46.605 |
| byte | 1 | 5,1,4,2 | excluded | 12.073 | 4.300 | 13.067 | 4.794 | position | 128.325 | 197.761 |
| byte | 4 | 5,1,4,2 | excluded | 6.827 | 3.170 | 7.442 | 3.640 | position | 125.709 | 197.949 |
| landsat | 1 | 4,1 | excluded | 37.981 | 11.942 | 41.091 | 12.094 | — | — | — |
| landsat | 4 | 4,1 | excluded | 16.508 | 5.871 | 15.425 | 6.281 | — | — | — |
| noise | 1 | 7,1,6,2 | excluded | 38.967 | 11.667 | 39.327 | 12.812 | position | 179.172 | 249.603 |
| noise | 4 | 7,1,6,2 | excluded | 19.742 | 6.293 | 20.555 | 6.538 | position | 165.674 | 241.199 |
| smooth | 1 | 9,1,8,2 | excluded | 8.045 | 5.997 | 9.035 | 6.443 | position | 133.048 | 203.687 |
| smooth | 4 | 9,1,8,2 | excluded | 5.307 | 4.152 | 5.925 | 4.515 | position | 133.748 | 202.358 |
| stack | 1 | 20,1,14,7 | excluded | 53.992 | 20.757 | 54.103 | 20.878 | position | 609.764 | 1031.046 |
| stack | 4 | 20,1,14,7 | excluded | 20.544 | 10.338 | 21.449 | 10.815 | position | 561.583 | 988.063 |
| weather | 1 | 20,1,14,7 | excluded | 1.715 | 1.704 | 1.843 | 1.860 | position | 14.553 | 44.041 |
| weather | 4 | 20,1,14,7 | excluded | 1.673 | 1.817 | 2.112 | 2.118 | position | 14.710 | 44.179 |

All 16 successful multi-band settings returned positional names. The same 16 settings also passed when reading each band individually. Both approaches hit the 1,060-block limit on Landsat at both CPU budgets. Each of the 128 valid comparisons before conversion pricing favored Skarve by the pointwise rule.

## External median signals

The warm column counts paired rival-to-target medians below 20/21. The paid column additionally bills each SKV conversion once. A plan always includes setup.

| Rival | Target | Eligible out of 18 | Warm over 5% | Paid over 5% |
|---|---|---:|---:|---:|
| cogzilla-columns | direct | 16 | 0 | — |
| cogzilla-columns | auto | 16 | 0 | 9 |
| cogzilla-columns | plan | 16 | 0 | — |
| cogzilla-columns | plan-skv | 16 | 0 | 9 |
| cogzilla-per-band | direct | 16 | 0 | — |
| cogzilla-per-band | auto | 16 | 0 | 6 |
| cogzilla-per-band | plan | 16 | 0 | — |
| cogzilla-per-band | plan-skv | 16 | 0 | 6 |

## Native block partitions

[Separate specification](BLOCKS.md) · [Raw observations](public/next-blocks) · [Paired comparisons](export/comparisons.csv)

The original all-band requests span 1,060 interleaved strips on Landsat and 720 band tiles on the stress image. Cogzilla can accept 512 per request. The partitioned control includes clipping where needed, serial calls and merging partial results. A single context serves each complete query. The two inputs and all selections are compared on a new worker. The table reports marginal ms on that worker. Both plans include construction. The SKVs are available at query time.

| Case | Selection | CPUs | Pieces | Calls | Direct | Auto | Plan | Plan on SKV | Cogzilla |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| landsat | all | 1 | 3 | 3 | 36.949 | 15.816 | 41.044 | 15.977 | 241.257 |
| landsat | all | 4 | 3 | 3 | 15.374 | 7.716 | 15.275 | 7.355 | 223.015 |
| landsat | last | 1 | 3 | 3 | 31.607 | 6.457 | 35.443 | 6.572 | 150.457 |
| landsat | last | 4 | 3 | 3 | 14.466 | 2.991 | 12.462 | 3.910 | 142.219 |
| landsat | first | 1 | 3 | 3 | 33.568 | 10.476 | 37.445 | 10.406 | 182.488 |
| landsat | first | 4 | 3 | 3 | 14.489 | 4.829 | 13.331 | 5.061 | 166.463 |
| landsat | spread | 1 | 3 | 3 | 33.573 | 10.651 | 37.373 | 10.772 | 180.074 |
| landsat | spread | 4 | 3 | 3 | 13.952 | 4.877 | 13.379 | 5.231 | 165.838 |
| stack | all | 1 | 1 | 2 | 195.560 | 79.229 | 195.502 | 79.009 | 1679.946 |
| stack | all | 4 | 1 | 2 | 70.875 | 29.833 | 73.207 | 31.087 | 1495.713 |
| stack | last | 1 | 1 | 1 | 13.141 | 8.202 | 13.279 | 7.949 | 218.256 |
| stack | last | 4 | 1 | 1 | 5.660 | 4.044 | 6.286 | 4.714 | 210.990 |
| stack | first | 1 | 1 | 1 | 46.899 | 18.050 | 46.914 | 17.916 | 484.290 |
| stack | first | 4 | 1 | 1 | 17.480 | 8.360 | 18.767 | 9.200 | 456.196 |
| stack | spread | 1 | 1 | 1 | 46.953 | 17.665 | 46.929 | 17.639 | 489.786 |
| stack | spread | 4 | 1 | 1 | 17.555 | 8.046 | 18.587 | 8.975 | 456.918 |

Partitioned Cogzilla cleared the 5% median margin against 0 of 64 eligible comparisons on these clocks and 30 of 32 when either SKV path is charged its conversion. Only the all-band four-CPU Landsat requests escaped this conversion penalty. All 64 comparisons before conversion pricing cleared the pointwise margin for Skarve. The earlier refusals remain in the original records.

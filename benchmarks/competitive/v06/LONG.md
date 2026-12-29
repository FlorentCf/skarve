# Actual break-even over 1,024 requests

[Follow-up specification](HORIZON.md) · [Every interval and median](export/horizon.csv) · [All loss prefixes](export/horizon-losses.csv) · [Changes of lead](export/long-crossings.csv) · [Raw observations](public/next-horizon)

The same 416 admin zones and TIFF are queried with a new operator for every trajectory. One warm-up and 13 shuffled measured sequences per reader and CPU budget. The sequence includes creation and any disk round trip. The original source reopens on each call. The comparisons below are conditional on this follow-up runner. It was chosen to test the projected changes in lead from the shorter study.

First and sustained are the first cheaper prefix and first cheaper prefix without a later reversal through 1,024. The final interval decision is pointwise. The last column lists all inclusive ranges at which Skarve was over 5% slower on the paired median.

| CPUs | Rival | First | Sustained | Plan leads | Switches | Plan ms | Rival ms | Final ratio | Final direction | Loss prefixes |
|---:|---|---:|---:|---|---:|---:|---:|---:|---|---|
| 1 | plan-disk | 1 | 1 | 1–1024 | 0 | 1134.387 | 1153.112 | 1.01677 | equivalent | — |
| 1 | terrio-reducer | 1 | — | 1–213 | 1 | 1134.387 | 930.778 | 0.82089 | loss | 278–1024 |
| 1 | geohalo-ram | 1 | 1 | 1–1024 | 0 | 1134.387 | 1297.875 | 1.14419 | win | — |
| 1 | extractrs-ram | 20 | 20 | 20–1024 | 1 | 1134.387 | 1531.035 | 1.35184 | win | 1–13 |
| 1 | geohalo-npz | 1 | 1 | 1–1024 | 0 | 1134.387 | 1297.638 | 1.14464 | win | — |
| 4 | plan-disk | 1 | — | 1–919 | 1 | 1199.954 | 1202.761 | 0.99961 | inconclusive | — |
| 4 | terrio-reducer | 1 | — | 1–59 | 1 | 1199.954 | 834.143 | 0.69376 | loss | 74–1024 |
| 4 | geohalo-ram | 1 | 1 | 1–1024 | 0 | 1199.954 | 1302.812 | 1.08999 | win | — |
| 4 | extractrs-ram | 1 | 1 | 1–1024 | 0 | 1199.954 | 1533.538 | 1.27907 | win | — |
| 4 | geohalo-npz | 1 | 1 | 1–1024 | 0 | 1199.954 | 1298.476 | 1.08891 | win | — |

These prefixes overlap. The original [54 decisions](SPECIALISTS.md) stay fixed at four calls. Long-run ratios do not apply to a sequence of unknown future rasters.

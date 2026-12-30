# Rwanda admin · one CPU

[Decision](README.md) · [All pairs](pairs.csv) · [52790404946](https://github.com/FlorentCf/skarve/actions/runs/52790404946)

The worker checked 309,504 fields in 372 trials. Each path used one warm-up and 61 measured pairs on 416 areas. The construction clock includes setup and four calls. The first row for each method in the CSV is its unscored warm-up. Negative means faster.

| Path | 8a91b07 ms | c49fa75 ms | Change | Simultaneous limits | 5% check |
|---|---|---|---|---|---|
| Direct | 17.591369 | 17.826473 | −1.28% | −1.60% to −0.91% | Pass |
| Existing SKV | 17.903881 | 18.131645 | −1.42% | −1.80% to −0.63% | Pass |
| Construction and four calls | 21.584542 | 21.459733 | +0.51% | −0.20% to +1.12% | Pass |

The six single-band SKV conversions retained 256-pixel chunks and 117,938 bytes each. 186 of 186 paired answer digests matched, including warm-ups.

Build and retained-plan details are in [the machine-readable summary](summary.json).

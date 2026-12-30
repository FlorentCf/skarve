# Rwanda admin · one CPU

[Decision](README.md) · [All pairs](pairs.csv) · [52810930772](https://github.com/FlorentCf/skarve/actions/runs/52810930772)

The worker checked 309,504 fields in 372 trials. Each path used one warm-up and 61 measured pairs on 416 areas. The construction clock includes setup and four calls. The first row for each method in the CSV is its unscored warm-up. Negative means faster.

| Path | 755a6a7 ms | c49fa75 ms | Change | Simultaneous limits | 5% check |
|---|---|---|---|---|---|
| Direct | 15.385448 | 15.290494 | +0.41% | +0.02% to +0.95% | Pass |
| Existing SKV | 15.370731 | 15.615848 | −1.73% | −2.08% to −1.24% | Pass |
| Construction and four calls | 18.883499 | 19.138091 | −1.09% | −1.82% to −0.54% | Pass |

The six single-band SKV conversions retained 256-pixel chunks and 117,938 bytes each. 186 of 186 paired answer digests matched, including warm-ups.

Build and retained-plan details are in [the machine-readable summary](summary.json).

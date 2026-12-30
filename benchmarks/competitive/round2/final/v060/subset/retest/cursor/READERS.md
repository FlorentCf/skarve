# What happened after restarting the readers?

[Release decision](README.md) · [Raw paired changes](reader-pairs.csv) · [Registered rule](STABILITY.md) · [Full diagnostic intervals](STABILITY_RESULTS.md)

These are all first-pass holds on the current and preceding builds. Each of the first three workers kept a single pair of readers alive for 61 measured queries. A fourth worker started 21 independent process pairs. Each of those contributes the median of nine paired ratios. The counts use these two different units. They do not form one larger statistical sample.

The file layout, logical digest, byte length and answer hashes match within each comparison. The files have distinct build identities. Times are medians. CPU time and logical reads list the default first. The paired change uses within-round ratios. In the CSV, `first` identifies the first timed query in a round or the first warm-up for a new process pair.

This is a descriptive replay of the archived observations. The first-pass result still counts. The repeats help distinguish a repeatable gap from a result confined to one pair of readers. They do not isolate the effect of worker hardware, process state or file identity.

## 755a6a7 · smooth · all · 1 CPU · delta256

The opponent is an explicit recipe on the same binary.

| Study | Query ms | Reference ms | Paired change | Over +5% | CPU ms | Logical bytes | Result |
|---|---:|---:|---:|---:|---:|---:|---|
| [First](https://github.com/FlorentCf/skarve/actions/runs/52810908784) | 12.782777 | 9.621620 | +32.90% | 57 / 61 | 12.7873 / 9.5924 | 309,760 / 309,760 | loss |
| [Repeat A](https://github.com/FlorentCf/skarve/actions/runs/52813637140) | 8.299677 | 8.291628 | −0.04% | 5 / 61 | 8.2623 / 8.2633 | 309,760 / 309,760 | equivalent |
| [Repeat B](https://github.com/FlorentCf/skarve/actions/runs/52813648151) | 9.330598 | 8.334643 | +13.14% | 44 / 61 | 9.3324 / 8.3171 | 309,760 / 309,760 | inconclusive |
| [Fresh starts](https://github.com/FlorentCf/skarve/actions/runs/52813588004) | 10.004424 | 9.492456 | +0.37% | 7 / 21 | 10.0010 / 9.4841 | 309,757 / 309,757 | inconclusive |

## 8a91b07 · byte · spread · 1 CPU · band256

The opponent is an explicit recipe on the same binary.

| Study | Query ms | Reference ms | Paired change | Over +5% | CPU ms | Logical bytes | Result |
|---|---:|---:|---:|---:|---:|---:|---|
| [First](https://github.com/FlorentCf/skarve/actions/runs/52790386993) | 3.255283 | 2.932342 | +11.55% | 48 / 61 | 3.2250 / 2.9363 | 274,102 / 274,102 | loss |
| [Repeat A](https://github.com/FlorentCf/skarve/actions/runs/52793887977) | 3.254189 | 3.240863 | +0.47% | 1 / 61 | 3.2361 / 3.2353 | 274,102 / 274,102 | equivalent |
| [Repeat B](https://github.com/FlorentCf/skarve/actions/runs/52793895971) | 5.034631 | 5.055553 | −0.31% | 0 / 61 | 5.0093 / 5.0418 | 274,102 / 274,102 | equivalent |
| [Fresh starts](https://github.com/FlorentCf/skarve/actions/runs/52792788355) | 2.894756 | 2.877148 | −0.45% | 0 / 21 | 2.8890 / 2.8618 | 274,099 / 274,099 | equivalent |

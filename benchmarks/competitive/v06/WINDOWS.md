# How many identical requests justify a new layout?

[Query costs and rival ratios](LAYOUTS.md) · [All modeled windows](export/windows.csv) · [Every fallback signal](export/fallbacks.csv) · [Reconstruction](frontier.py)

Each interval gives the calls per raster build for which one choice is strictly cheapest on the observed marginal medians. A range like 12–20 includes both endpoints. A plus sign extends without a modeled upper bound. An exact tie leaves a gap. For each CPU and selection the options are Direct, auto and the explicit layouts of d4207ab. The no-options default and any explicit recipe with the same resolved layout, logical digest, payload sizes and file length as auto are aliases. Whole-file hashes can differ because [the build ID](https://github.com/FlorentCf/skarve/blob/d4207abdd091f4b67aad7f8b9edd692af6289c0a/src/skv.rs#L4490-L4501) includes the clock, process and options. Use the auto measurements for aliases. The old version, plans and rival projects stay outside this layout model.

The cost is one conversion plus the number of calls times query latency. Each call reads files again with a warm process. A change to raster values requires a new file. These are estimates selected after measurement. They are sensitive to small timing differences and cannot establish superiority on new inputs. Compare the three build samples, paired savings and pointwise ranges in [layouts.csv](export/layouts.csv) before applying an extreme crossing. The original 13 rounds also have an observed prefix check, which never extrapolates beyond those rounds.

## Belgium

Auto is the lowest modeled cost for at least one request count in 1 of 24 settings. It can beat Direct and still lose to another layout.

| Case | CPUs | Selection | Lowest total cost by call count |
|---|---:|---|---|
| brussels_20_stores | 1 | all | direct 1–196, delta128 197+ |
| brussels_20_stores | 1 | last | direct 1–9450, auto 9451+ |
| brussels_20_stores | 1 | first | direct 1–311, delta128 312+ |
| brussels_20_stores | 1 | spread | direct 1–316, delta128 317+ |
| brussels_20_stores | 4 | all | direct 1–129, delta128 130–133, band64 134+ |
| brussels_20_stores | 4 | last | direct 1+ |
| brussels_20_stores | 4 | first | direct 1–1265, band64 1266+ |
| brussels_20_stores | 4 | spread | direct 1–1496, band64 1497+ |
| brussels_20_thirty | 1 | all | direct 1–68, delta128 69–3260, row64 3261+ |
| brussels_20_thirty | 1 | last | direct 1–1984, delta128 1985+ |
| brussels_20_thirty | 1 | first | direct 1–409, band64 410+ |
| brussels_20_thirty | 1 | spread | direct 1–376, delta128 377+ |
| brussels_20_thirty | 4 | all | direct 1–137, delta128 138+ |
| brussels_20_thirty | 4 | last | direct 1–5115, delta128 5116+ |
| brussels_20_thirty | 4 | first | direct 1–859, delta128 860–2493, band64 2494+ |
| brussels_20_thirty | 4 | spread | direct 1–1003, delta128 1004–3037, band64 3038+ |
| brussels_20_three | 1 | all | direct 1–161, band64 162+ |
| brussels_20_three | 1 | last | direct 1–3406, band64 3407+ |
| brussels_20_three | 1 | first | direct 1–891, band64 892+ |
| brussels_20_three | 1 | spread | direct 1–891, band64 892+ |
| brussels_20_three | 4 | all | direct 1–280, band64 281+ |
| brussels_20_three | 4 | last | direct 1–6292, band64 6293+ |
| brussels_20_three | 4 | first | direct 1–1886, band64 1887+ |
| brussels_20_three | 4 | spread | direct 1–1708, band64 1709+ |

## Known

Auto is the lowest modeled cost for at least one request count in 2 of 24 settings. It can beat Direct and still lose to another layout.

| Case | CPUs | Selection | Lowest total cost by call count |
|---|---:|---|---|
| landsat | 1 | all | direct 1–11, delta128 12+ |
| landsat | 1 | last | direct 1–10, delta128 11+ |
| landsat | 1 | first | direct 1–10, delta128 11+ |
| landsat | 1 | spread | direct 1–10, delta128 11+ |
| landsat | 4 | all | direct 1–18, delta128 19+ |
| landsat | 4 | last | direct 1–15, delta128 16+ |
| landsat | 4 | first | direct 1–16, delta128 17+ |
| landsat | 4 | spread | direct 1–16, delta128 17+ |
| stack | 1 | all | direct 1–94, delta128 95+ |
| stack | 1 | last | direct 1–2029, delta128 2030+ |
| stack | 1 | first | direct 1–409, delta128 410+ |
| stack | 1 | spread | direct 1–407, delta128 408+ |
| stack | 4 | all | direct 1–137, delta128 138+ |
| stack | 4 | last | direct 1–3711, delta128 3712+ |
| stack | 4 | first | direct 1–683, delta128 684+ |
| stack | 4 | spread | direct 1–707, delta128 708+ |
| weather | 1 | all | direct 1+ |
| weather | 1 | last | direct 1–278, band256 279+ |
| weather | 1 | first | direct 1–117, auto 118+ |
| weather | 1 | spread | direct 1+ |
| weather | 4 | all | direct 1+ |
| weather | 4 | last | direct 1–110, auto 111+ |
| weather | 4 | first | direct 1+ |
| weather | 4 | spread | direct 1–300, band128 301+ |

## Unseen

Auto is the lowest modeled cost for at least one request count in 9 of 24 settings. It can beat Direct and still lose to another layout.

| Case | CPUs | Selection | Lowest total cost by call count |
|---|---:|---|---|
| byte | 1 | all | direct 1, auto 2+ |
| byte | 1 | last | direct 1–5, auto 6+ |
| byte | 1 | first | direct 1–2, auto 3–7, band128 8+ |
| byte | 1 | spread | direct 1–2, auto 3–4, band128 5+ |
| byte | 4 | all | direct 1–2, auto 3+ |
| byte | 4 | last | direct 1–8, delta256 9+ |
| byte | 4 | first | direct 1–3, auto 4–6, delta256 7+ |
| byte | 4 | spread | direct 1–3, auto 4+ |
| noise | 1 | all | direct 1–6, delta128 7+ |
| noise | 1 | last | direct 1–6, delta128 7+ |
| noise | 1 | first | direct 1–6, delta128 7+ |
| noise | 1 | spread | direct 1–6, delta128 7+ |
| noise | 4 | all | direct 1–5, delta128 6+ |
| noise | 4 | last | direct 1–5, delta128 6–23, auto 24+ |
| noise | 4 | first | direct 1–5, delta128 6+ |
| noise | 4 | spread | direct 1–5, delta128 6+ |
| smooth | 1 | all | direct 1–6, band128 7+ |
| smooth | 1 | last | direct 1–51, delta128 52+ |
| smooth | 1 | first | direct 1–15, band128 16–20, delta128 21+ |
| smooth | 1 | spread | direct 1–14, delta128 15+ |
| smooth | 4 | all | direct 1–6, delta128 7+ |
| smooth | 4 | last | direct 1–33, band256 34+ |
| smooth | 4 | first | direct 1–17, auto 18–66, delta128 67+ |
| smooth | 4 | spread | direct 1–15, band256 16+ |

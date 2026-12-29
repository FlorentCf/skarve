# Skarve benchmark dashboard

[Download skarve.html](https://raw.githubusercontent.com/FlorentCf/skarve/codex/competitive-evaluation/benchmarks/competitive/round2/final/unified/skarve.html) and open the saved file in a browser with JavaScript enabled. If the browser shows source code, save the link as `skarve.html`. The [standalone file](skarve.html) includes its data, charts, filters and CSV export. Only optional source links need internet access.

Use **Version** to choose a build. **Overview** opens on the [latest verification](../README.md) with the last full study identified separately. **Results** shows only measurements from the chosen build. **Evolution** follows the same workloads across studies. Select a cell, then open a result to see the paired ratio, timing scope, exact medians and the same matchup on other builds. **Verification** explains each release decision.

## Why some timings are red

A test can ask who finishes the whole job first or who handles another call faster once setup is done. Take Rwanda admin on one CPU in [round two](../../README.md).

| Timing | Skarve ZonalPlan | Terrio.ZonalReducer | Quicker |
|---|---:|---:|---|
| Setup and four calls | 24.256695 ms | 105.202294 ms | Skarve |
| Typical later call | 1.241862 ms | 1.132807 ms | Terrio |

Only the first row enters the 302. The second uses the median of calls two through four within each trajectory. Both come from the [same public run](https://github.com/FlorentCf/skarve/actions/runs/52498960632).

| Build | Direct and existing SKV | Setup and four calls | Release check |
|---|---|---|---|
| [63efb72](../../../EXECUTIVE_SUMMARY.md) | 171 wins, 16 losses, 61 uncertain | No study | HOLD |
| [3071aa4](../../../RECHECK.md) | 201 wins, 26 losses, 21 uncertain | No study | HOLD |
| [d4207ab](../../../v06/README.md) | 244 wins, 2 losses, 2 uncertain | 53 wins, 1 loss | HOLD |
| [23155a0](../../README.md) | 248 wins | 54 wins | HOLD |
| [c49fa75](../README.md) | Admin spot check only | Admin spot check only | GO |

The [registered comparisons](../../REGISTERED.md) have 248 eligible matchups after 40 exclusions. The [four-call study](../../SPECIALISTS.md) adds 42 fixed-zone and 12 sequential arrival matchups. Both use simultaneous intervals for formal decisions, with separate allowances for uncertainty. Raw timings across different workers cannot establish a speed change. Use matched ratios and decisions.

On `23155a0`, charging conversion puts 89 of 124 external SKV comparisons more than 5% behind on the paired median. Timing later calls alone puts 7 of 98 TIFF plan comparisons behind by that margin. Those are descriptive observations. SKV also lost one of its 18 internal comparisons with Direct. The [full list of slower timings](../../LOSSES.md) includes overlapping measurements of the same trials. The dashboard keeps them separate from the 302.

## Rebuild and verify

Run these commands from this directory. Python uses the standard library. The optional browser test uses Playwright and a Chromium executable selected via `CHROMIUM`.

```sh
python3 -BS build.py --check
python3 -BS test_unified.py
node test.cjs
```

Run `python3 -BS build.py` to regenerate the single HTML file. The builder reads the original and revised RC decisions with their matching stage timings, then the selected decisions and comparison exports for both experimental studies. It includes the round-two conversion and admin retests. It verifies both complete experimental loss lists and reconstructs the final paired medians and limits from [pairs.csv](../pairs.csv). The 39,732 comparison rows include diagnostics and exclusions. They are separate from the latest three timing summaries.

The original dashboards for [63efb72](../../../dashboard.html), [3071aa4](../../../recheck.html), [d4207ab](../../../v06/explore.html) and [23155a0](../../explore.html) retain the study-specific material, including the early candidates’ supplemental experiments. The source links inside the unified file use an immutable snapshot of those archives.

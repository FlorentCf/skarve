# Skarve benchmark dashboard

[Download skarve.html](https://raw.githubusercontent.com/FlorentCf/skarve/codex/competitive-evaluation/benchmarks/competitive/round2/final/unified/skarve.html) and open the saved file in a browser with JavaScript enabled. If the browser shows source code, save the link as `skarve.html`. The [standalone file](skarve.html) includes its data, charts, filters and CSV export. Only optional source links need internet access.

Use **Version** to choose a build. **Overview** opens on the [latest verification](../v060/README.md) with the last full study identified separately. **Results** shows only measurements from the chosen build. **Evolution** follows the same workloads across studies. Select a cell, then open a result to see the paired ratio, timing scope, exact medians and the same matchup on other builds. **Verification** explains each release decision.

The latest entry is the [v0.6.0 candidate](../v060/README.md), `6f90496`. **HOLD** reflects four slower Brussels store queries relative to `c49fa75`. All correctness checks passed. The [full table](../v060/LAYOUTS.md) separates four confirmed previous-build losses from ten confirmed losses to alternative settings in the same version. Some concern the same workload.

Select one of its three cards or open **Results**.

- **Admin** compares Direct, existing SKV and a plan built for four calls with `c49fa75`.
- **SKV layouts** starts on the 72 default-versus-previous settings. Compare any fixed layout or switch to Direct. Choose **All comparisons** and **Slower by >5%** to see all 25 signals, including comparisons between different settings of Skarve itself. The repeat column uses 21 independent process pairs. In **Result**, pick **Loss on repeat** for the slowdowns that still met the statistical threshold, or **Uncertain repeat** to see where the data did not settle the question. Expand **Details** for the measured times and links to both runs.
- **Remote reads** separates opening a source from querying it. Switch between signed and plain URLs, or compare the initial and corrected HTTP studies.

The cards report measurements for the selected release check. The panel underneath names the last build tested against other engines, `23155a0`. Neither release check repeats that competition.

## Why some timings are red

Some red results come from older builds. Others come from a different question about the **same build**. A red time change in the latest layout study means the first paired timing was over 5% slower. Look at **Initial result** and **Repeat** for evidence that extends beyond that point estimate.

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
| [6f90496](../v060/README.md) | Admin, layouts and HTTP | Admin spot check only | HOLD |

The [registered comparisons](../../REGISTERED.md) have 248 eligible matchups after 40 exclusions. The [four-call study](../../SPECIALISTS.md) adds 42 fixed-zone and 12 sequential arrival matchups. Both use simultaneous intervals for formal decisions, with separate allowances for uncertainty. Raw timings across different workers cannot establish a speed change. Use matched ratios and decisions.

On `23155a0`, charging conversion puts 89 of 124 external SKV comparisons more than 5% behind on the paired median. Timing later calls alone puts 7 of 98 TIFF plan comparisons behind by that margin. Those are descriptive observations. SKV also lost one of its 18 internal comparisons with Direct. The [full list of slower timings](../../LOSSES.md) includes overlapping measurements of the same trials. The dashboard keeps them separate from the 302.

## Rebuild and verify

Run these commands from this directory. Python uses the standard library. The optional browser test uses Playwright and a Chromium executable selected via `CHROMIUM`.

```sh
python3 -BS build.py --check
python3 -BS test_unified.py
node test.cjs
```

Run `python3 -BS build.py` to regenerate the single HTML file. The builder reads the original and revised RC decisions with their matching stage timings, then the selected decisions and comparison exports for both experimental studies. It includes the round-two conversion and admin retests. It verifies both complete experimental loss lists and reconstructs the final paired medians and limits from [pairs.csv](../pairs.csv). The 39,732 comparison rows include diagnostics and exclusions. The builder adds the two release checks separately. It reads the 432 latest layout and Direct comparisons, joins each of the 25 selected signals to its repeat, and keeps both HTTP trials. Run [the release replay](../v060/METHODS.md) to independently regenerate those tables.

The original dashboards for [63efb72](../../../dashboard.html), [3071aa4](../../../recheck.html), [d4207ab](../../../v06/explore.html) and [23155a0](../../explore.html) retain the study-specific material, including the early candidates’ supplemental experiments. The source links for those studies use an immutable snapshot. The current release evidence links to the evaluation branch.

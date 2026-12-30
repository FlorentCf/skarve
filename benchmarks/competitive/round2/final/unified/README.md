# Skarve benchmark dashboard

[Download skarve.html](https://raw.githubusercontent.com/FlorentCf/skarve/codex/competitive-evaluation/benchmarks/competitive/round2/final/unified/skarve.html) and open the saved file in a browser with JavaScript enabled. If the browser shows source code, save the link as `skarve.html`. The [standalone file](skarve.html) includes its data, charts, filters and CSV export. Only optional source links need internet access.

Use **Version** to choose a build. **Overview** opens on [516d5cc](../v060/subset/README.md). The last full study against other tools appears in its own panel. **Results** shows the selected build's measurements. **Evolution** follows the same external matchups across the four builds with full studies. Choose **Compare release checks** for a chart of the changes on both release candidates relative to `c49fa75`. Use the shared repeats filter to compare fresh-process estimates. **Verification** explains the release decision for each build.

**HOLD for `516d5cc`.** Three of the four Brussels checks cleared. Last band on one CPU still has a plausible slowdown above 5%. Eight separate settings lost to `c49fa75` under the repeat rules. Six read the original TIFF and two read an existing SKV.

## Read the release checks

- **Brussels stores** tracks the four settings that held [6f90496](../v060/README.md) and two all-band controls. Each version was paired with `c49fa75`. The latest review has three workers with 21 launch pairs each. Open a row to inspect the separate timings on each worker. Export the 18 worker results as CSV. Use the bar chart below the table to inspect all 63 launches for a setting. Select a bar or use the arrow keys to see both timings and which version started first. Download the 63 pairs separately.
- **Admin** compares Direct, existing SKV and construction plus four plan calls with the earlier build.
- **SKV layouts** starts on the 72 default-versus-previous settings. Compare any fixed layout or switch to Direct. Choose **All comparisons** and **Loss on main repeat** to include all supported losses on that worker. **Confirmed vs c49fa75** shows each regression once, including losses on both extra Direct workers. Choose **Direct vs c49fa75** and **Two extra workers** for all 24 held-out settings. Expand **Details** for the one-based band order, separate paired medians and intervals. Workers A and B tested all 24 held-out Direct settings. Workers C and D repeated the 36 held-out comparisons later to check how well these results generalize. The version selector keeps matching layout filters when you switch between the two release candidates.
- **Remote reads** separates opening a source from querying it. Switch between signed and plain URLs. The earlier release has both the original and corrected HTTP studies. The new review uses the corrected parser throughout.

Only the external panel counts the 302 wins. It belongs to `23155a0`. The three later builds have narrower release checks. The [loss ledger](../v060/subset/LOSSES.md) counts each comparison once. The [complete results](../v060/subset/LAYOUTS.md) keep every initial setting and every selected repeat.

## Why some timings are red

Some red results come from older builds. Others come from a different question about the **same build**. In the layout view red under **Change** means the first paired timing took over 5% longer. Red under **Repeat** means the full simultaneous interval supports a loss after fresh process launches. The reference column names the opponent. This can be another Skarve build or a different choice of storage settings.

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
| [516d5cc](../v060/subset/README.md) | Brussels, Direct, layouts, admin and HTTP | Admin spot check only | HOLD |

The [registered comparisons](../../REGISTERED.md) have 248 eligible matchups after 40 exclusions. The [four-call study](../../SPECIALISTS.md) adds 42 fixed-zone and 12 sequential arrival matchups. Both use simultaneous intervals for formal decisions, with separate allowances for uncertainty. Raw timings across different workers cannot establish a speed change. Use matched ratios and decisions.

On `23155a0`, charging conversion puts 89 of 124 external SKV comparisons more than 5% behind on the paired median. Timing later calls alone puts 7 of 98 TIFF plan comparisons behind by that margin. Those are descriptive observations. SKV also lost one of its 18 internal comparisons with Direct. The [full list of slower timings](../../LOSSES.md) includes overlapping measurements of the same trials. The dashboard keeps them separate from the 302.

## Rebuild and verify

Run these commands from this directory. Python uses the standard library. The optional browser test uses Playwright and a Chromium executable selected via `CHROMIUM`.

```sh
python3 -BS build.py --check
python3 -BS test_unified.py
node test.cjs
```

Run `python3 -BS build.py` to regenerate the single HTML file. The builder reads the original and revised RC decisions with their matching stage timings, then the selected decisions and comparison exports for both experimental studies. It includes the round-two conversion and admin retests. It verifies both complete experimental loss lists and reconstructs the final paired medians and limits from [pairs.csv](../pairs.csv). The 39,732 comparison rows include diagnostics and exclusions. The builder adds the three later release reviews separately. It reads both sets of 432 layout and Direct comparisons. It joins the published repeat records by workload, CPU count, bands and reference. For `516d5cc` it also verifies the three worker IDs per store setting and the four release margins. See the [earlier](../v060/METHODS.md) and [latest](../v060/subset/METHODS.md) replay instructions to reconstruct those results independently.

The original dashboards for [63efb72](../../../dashboard.html), [3071aa4](../../../recheck.html), [d4207ab](../../../v06/explore.html) and [23155a0](../../explore.html) retain the study-specific material, including the early candidates’ supplemental experiments. The source links for those studies use an immutable snapshot. The current release evidence links to the evaluation branch.

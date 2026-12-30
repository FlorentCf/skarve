# Skarve benchmark dashboard

[Download skarve.html](https://raw.githubusercontent.com/FlorentCf/skarve/codex/competitive-evaluation/benchmarks/competitive/round2/final/unified/skarve.html) and open the saved file in a browser with JavaScript enabled. If the browser shows source code, save the link as `skarve.html`. The [standalone file](skarve.html) includes its data, charts, filters and CSV export. Only optional source links need internet access.

The dashboard opens on [8a91b07](../v060/subset/retest/README.md). Use **Version** to choose any of eight builds. **Overview** separates the selected release check from the latest full comparison with other tools. **Results** opens the selected build's timings. **Evolution** follows the same external matchups across four builds. Choose **Compare release checks** to see how three later candidates performed against `c49fa75`. Each point compares two builds on the same worker. Blank entries mean that version had no main repeat for the setting. **Verification** explains the decision for each build.

**8a91b07 stays on hold.** All nine performance targets passed. No regression was confirmed in 144 comparisons against the approved version. The default still lost 12 times to a different layout on the same build. Select that sentence on **Overview** for those 12 rows and their paired medians. A Rust pointer issue and a failed first-pass timing check kept the release on hold. The timing gap disappeared on three repeats.

## Read the release checks

- **Release targets** shows the last open Brussels query and the eight confirmed losses on [516d5cc](../v060/subset/README.md). Each row compares one version with `c49fa75`. The remaining five rows track previous gains and all-band queries. Open **3 workers** for separate milliseconds. Export all 42 worker results or select a workload to inspect and download its 63 process pairs. Use the arrow keys to see both timings, CPU time, logical bytes and which version started first. A pass rules out a 5% slowdown under the [published rule](../v060/subset/retest/FOLLOWUP.md).
- **Brussels stores** on `516d5cc` preserves the earlier six checks and 18 worker results. Three of the four primary settings cleared. The last band on one CPU remained open on that build.
- **Admin** compares Direct, existing SKV and construction plus four plan calls with the earlier build.
- **SKV layouts** starts on the 72 default SKV settings against `c49fa75`. Switch to Direct, an explicit recipe or all 432 comparisons. **Confirmed vs c49fa75** lists each confirmed version regression once. **Loss on main repeat** includes all opponents selected in the first filter. **Failed first-pass check** on `8a91b07` shows losses covered by the original release rule, plus two extra 61-round studies in **Details**. These differ from the 21 fresh process pairs. All layout filters carry across comparable builds. Expand **What if both versions use 256-pixel chunks?** below the results for the three exploratory losses and the 72-row export.
- **Two extra workers** covers 24 Direct and 24 default SKV settings on held-out rasters on `8a91b07`. On `516d5cc` it covers 24 Direct settings. That older study also has later workers C and D on 36 comparisons.
- **Remote reads** separates opening a source from querying it. Switch between signed and plain URLs. The `8a91b07` view compares automatic 256-pixel chunks with explicit 128-pixel chunks. The old `6f90496` view preserves both the original and corrected HTTP studies.

See [every slowdown](../v060/subset/retest/LOSSES.md), [all layout results](../v060/subset/retest/LAYOUTS.md) and [the separate first-pass checks](../v060/subset/retest/STABILITY_RESULTS.md). The four builds after `23155a0` used narrower release checks. None added to the 302 matchups.

## Why some timings are red

**The 302 wins answer one question.** On `23155a0`, Skarve won every eligible head-to-head comparison against other tools under the registered rules. Some red rows are older builds. Others time a different part of a job on the same build. The newest studies compare Skarve with itself, including its previous version and other layouts.

In **SKV layouts**, amber under **Change** means the first paired estimate was over 5% slower. Red under **Repeat** signals a confirmed loss. The separate **First-pass hold** label marks the historical rule for the matching layout or the previous one-byte default. In the bar chart, a red bar is just one start over the threshold. Look at the interval and the worker medians to judge the whole result.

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
| [8a91b07](../v060/subset/retest/README.md) | Nine targets, layouts, admin and HTTP | Admin spot check only | HOLD |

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

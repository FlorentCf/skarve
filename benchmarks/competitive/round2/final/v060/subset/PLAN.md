# Recheck of the four Brussels regressions

[Handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8216772879) · [Earlier HOLD](../README.md) · [Original protocol](../PLAN.md) · [Original follow-up](../FOLLOWUP.md)

Evaluate `516d5cc6d4847370806bf7aececb871689ce5e3e` against the last approved `c49fa75d281e2b8d934fb5c1d5bd436eee02842f`. The five-file change follows `6f90496`. Keep the archived measurements untouched. Use the existing manual benchmark workflow on standard public Ubuntu workers, with separate public artifact verification. Require the exact 17 release jobs and a clean source audit on the handoff revision.

## Correctness first

Repeat the 14 locked correctness studies including the two known failing controls on `23155a0` and backward reads against `3071aa4`. Repeat the 13-raster compatibility and corrected HTTP studies. Exercise local file identity, concurrent local reads, compact multi-block areas, masks and non-power-of-two borders with separate inputs. Any incorrect result, failure of the local identity contract, unexpected acceptance or unresolved control failure blocks sign-off. Check correctness receipts before performance dispatch.

## Paired timings

Use the previous admin and stack schedules and clocks. Keep 61 measured pairs on 416 areas, one CPU, with one warm-up and the three simultaneous 5% non-regression limits for Direct, existing auto SKV and construction plus four calls. Check single-band recipe, file size and answers. Run all three layout panels. Preserve all 72 settings, their eight readers and all 432 original contrasts, including any worse results. Do not mix absolute times from separate workers.

The four designated primary settings are `brussels_20_stores` with the last band on one CPU and with last, first four and spread bands on four CPUs. For each, compare new default SKV with previous auto SKV. Always run the fresh process check for all four. Keep all-band queries and both single-polygon workloads as controls. Repeat every initial signal over 5% slower, including uncertain observations. Preserve the earlier 25 selections regardless of the initial result. Freeze the detailed repeat design before timed runs. A new confirmed regression relative to the approved version, or a persistent loss against the matching physical recipe, needs investigation before sign-off. Report alternate recipes separately.

A paired ratio is reference time divided by candidate time. Its median determines the paired change in elapsed time, `100 × (1 / ratio − 1)`. Above 1 favors the candidate. A lower simultaneous bound strictly above 20/21 excludes an increase above 5%. An upper bound below 20/21 supports a loss and a lower bound above 1.05 supports a win. Retain the times and both interval endpoints even when a threshold is missed. No count in this evaluation adds to the 302 archived external wins.

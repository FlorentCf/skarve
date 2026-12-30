# When to repeat a first-pass layout check

Register this rule before the first measurements. Keep the [two previous diagnostics](../STABILITY_RESULTS.md) separate. The [main repeat](PLAN.md) must include the earlier byte spread case even if its first-pass estimate is under 5%.

Run two additional workers for each initial panel with at least one simultaneous loss of the automatic choice to the corresponding fixed layout or of the one-byte automatic choice to the approved version. Run the entire panel on each worker, 144 comparisons, with the original 61 paired rounds and the same setup, binaries, processes and data as the screen. The thresholds and interval families stay at 360 SKV and 72 Direct. If no such loss occurs there are no new diagnostic jobs.

Retain the complete outcomes and counter results on both workers in addition to the fresh launch comparisons. A first-pass failure keeps its original consequence even if all the repeats show equivalence. Report diagnostic losses on other settings separately from the release ledger. The worker names A and B here apply only to these 61-round diagnostics.

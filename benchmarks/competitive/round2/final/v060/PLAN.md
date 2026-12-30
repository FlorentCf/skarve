# Independent release check for 6f90496

[Neon’s handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8204965361) · [Earlier review](../README.md) · [Prior layout study](../../../v06/LAYOUTS.md)

Evaluate only `6f9049602db87bdf02b486204a801ac706319d21`. Compare with the last approved candidate `c49fa75d281e2b8d934fb5c1d5bd436eee02842f` across both intervening changes. Require the exact 17-job release roster on the new object. Use manual studies and separate artifact checks on standard public Ubuntu workers. Retain all measured outcomes, including failures and ambiguous timings. No edits to engine code, release actions or package publication.

## Locked gates

The first five diagnostic groups use evaluation commit `04ceb95`. Keep the [original drivers](../PLAN.md), cases, seeds and expected answers for these and all eight archived correctness panels. The five backward-read panels still use `3071aa4`. Rerun stepped geometry, masks, ranks, partitions, multi-block orthogonal parity, codecs, remote access, plan identity and byte limits. Challenge additional shapes and nested IDs on both Node versions, with the original failing `23155a0` as a positive control for the two reproducers. Verify the corrected archive and all valid readbacks.

## Paired performance controls

- Repeat the [admin schedule](../schedule.py) with the same warm-up and 61 measured adjacent pairs on one CPU. Include Direct, existing auto SKV and construction plus four calls on TIFF. Check the 416-area table against the independent reference, the other binary and archived answers. Require the original single-band 256 edge, recipe and encoded size on all six builds. Keep each simultaneous lower bound on previous / candidate time above 20/21 to rule out a slowdown beyond 5%.
- Reuse the nine layout workloads, the all / last / first / spread selections and the one- and four-CPU budgets. Compare automatic compilation with explicit layouts on the same worker. Keep construction separate from query time. Check band order, scalar and mask parity, SKV verification and the resolution rule on both sides of 256. Record every paired median below 20/21, including uncertain observations. Distinguish application time noise from a reproducibly different file layout.

## Remote source contract and distribution

Use only controlled loopback HTTP services and synthetic URL markers. Check the content of exported snapshots, malformed input refusals, path and validator identity, request logs, mutation and sticky failure. Test default and opt-in verification separately on TIFF and SKV. Include explicit transactions, invalid combinations, local input and weak ETags. An incorrect result, failure to quarantine a changed source, exposed credential, or silently weakened verification blocks approval.

Verify the source inventory, lockfiles, runtime identities, archive hygiene and the completed CI jobs against the exact object. Treat the signed-off baseline as a control. Its GO and the earlier 302 external matchups cannot transfer to this candidate.

## Layout schedule fixed before measurement

Use [layout060.py](layout060.py) with the original fixture definitions, references, seeded orders, clock and cold process per reader per setting. Each reader does one discarded warm-up and 61 timed queries. Keep both Direct controls, previous auto (called `rc-skv` by the launcher), new default, new auto, delta128, delta256 and band256. Convert three times per source, recipe and CPU budget, verify outside the clock and use the third file. Match byte counts, logical digest and physical recipe to the corresponding explicit build. SKV files have distinct build IDs. Retain every within-round comparison of previous auto, explicit auto and the three fixed layouts to the new default, including cells where the point estimate and interval disagree. Report the two-sided exact sign intervals and identify which estimates persist under simultaneous coverage. File equivalence alone does not establish a timing margin.

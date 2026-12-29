# Independent release decision for 23155a0

**HOLD.** A horizontal step over NoData still changes a valid result. Loading a Python-written plan in Node can silently bind two features to one ID. Both failures reproduce on the frozen candidate despite [17 successful CI and distribution jobs](handoff.json). Fix both before release.

[Handoff on PR #20](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8176557797) · [Correctness](GATES.md) · [Registered](REGISTERED.md) · [Four calls](SPECIALISTS.md) · [Rwanda admin](ADMIN.md) · [All losses](LOSSES.md) · [Reproduce](METHODS.md)

## What still fails

1. **[Local support](STEP.md).** At five ULPs the masked maximum goes from 8192 to null and a rank control drops from 8192 to 7. Exact clipping confirms the same valid areas. The far step fails in 528 of 9,504 rows at 5–8 ULPs, on TIFF, SKV, RAM and disk plans and carve. Apply the rounding bound only to edges through each pixel. [Small reproducer](check_step.py)

2. **[SKZP v2 identity in Node](IDENTITY.md).** Six distinct integers on disk become four keys in both records and columns. Two sums, 16 and 18, share one key. Python loads the correct integers. Preserve exact values throughout or refuse unrepresentable IDs before returning rows. [Original file reproducer](check_keys.py)

The earlier standalone release check and all 7,800 padding and endpoint rows pass. The 54 byte-limit checks and the separate 132,480 multi-block orthogonal rows also pass. The [gate review](GATES.md) covers ranks, affine and partition checks, masks, partial strips, SKV layouts, remote byte overlap and band-planar requests.

## Verified results

| Panel | Eligible | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% slower |
|---|---:|---:|---:|---:|---:|---:|---:|
| Registered Direct | 124 | 124 | 0 | 0 | 0 | 20 | 0 |
| Registered SKV | 124 | 124 | 0 | 0 | 0 | 20 | 0 |
| Registered external | 248 | 248 | 0 | 0 | 0 | 40 | 0 |
| SKV vs Direct | 18 | 12 | 1 | 1 | 4 | 0 | 1 |
| Fixed plan | 42 | 42 | 0 | 0 | 0 | 0 | 0 |
| Sequential layers | 12 | 12 | 0 | 0 | 0 | 0 | 0 |
| Specialist total | 54 | 54 | 0 | 0 | 0 | 0 | 0 |

Direct cleared every eligible reader on **18/18** workload and CPU combinations. Existing SKV cleared **18/18**. The registration includes 288 external slots plus 18 internal controls. We excluded 36 comparisons because terra uses an ellipsoidal cell fraction. Four more failed because cogzilla's Landsat request spanned 1,060 blocks against a limit of 512. No pair triggered confirmation. The four-call plan won all 54 comparisons including setup. Each family uses separate simultaneous sign limits.

The last column counts median signals, including any inconclusive ones. Each ratio divides rival time by Skarve time within a matched round. Marginal times are in milliseconds. A supported win needs the entire interval above 1.05. A supported loss needs it below 20/21.

## Admin · 1 CPU

| Path | Rival | Path ms | Rival ms | Ratio | Limits | d4207ab | 23155a0 |
|---|---|---:|---:|---:|---|---|---|
| Direct | GDAL feature | 17.322856 | 30.160695 | 1.738654 | 1.68450–1.78644 | inconclusive | win |
| Direct | GDAL raster | 17.322856 | 29.977358 | 1.732022 | 1.67681–1.77011 | loss | win |
| SKV | GDAL feature | 17.311473 | 30.160695 | 1.741411 | 1.65504–1.78223 | inconclusive | win |
| SKV | GDAL raster | 17.311473 | 29.977358 | 1.736585 | 1.63454–1.74320 | loss | win |
| Plan | Terrio.ZonalReducer | 24.256695 | 105.202294 | 4.325532 | 4.25444–4.39919 | win | win |
| Plan | GeoHalo RAM | 24.256695 | 101.439937 | 4.153482 | 4.09073–4.24770 | win | win |
| Plan | extractrs RAM | 24.256695 | 35.405911 | 1.453459 | 1.40348–1.50547 | loss | win |

The [separate version comparison](ADMIN.md) measured d4207ab/23155a0 at **2.074×** for Direct and **1.923×** for the four-call plan on one worker. Native save, close, load and four applications, including construction, took **25.834 ms**. The frozen disk adapter also charges an external ID file.

## Limits to the performance claim

No eligible external median in either formal family favored a rival by more than 5%.

* The sole supported internal loss was **boxes · 1 CPU**. Existing SKV took 26.651073 ms against Direct at 21.692212 ms. The paired Direct/SKV ratio was 0.815869 (0.80134–0.83954).
* SKV conversion is separate. Charging one build to one request made SKV over 5% slower in **89 of 124** eligible comparisons with external readers. See [conversion sensitivity](export/conversion.csv) and [payback](REGISTERED.md).
* On the fixed worker, **seven** later-application medians favored a rival by over 5%. Terrio led on admin at both budgets and drive at one CPU. GeoHalo RAM and NPZ led on thirty and drive at four CPUs. These clocks isolate reuse after setup. [Costs by call](REUSE.md) · [Every price over 5%](export/losses.csv)

## Evidence

All 13 correctness readbacks preceded the four timing jobs on standard public Ubuntu workers. The [source and readback index](RUNS.md) includes the one review checkout timeout. The retry read the original artifact. [Offline replay](replay.py) checks the source, schedules, actual answers and raw clocks, then regenerates the reports. Download [the offline viewer](explore.html) to filter the data or inspect the two failing controls.

[Decision changes](export/changes.csv) · [Exclusions](export/exclusions.csv) · [Machine-readable summary](export/summary.json) · [Earlier evaluation](../v06/README.md)

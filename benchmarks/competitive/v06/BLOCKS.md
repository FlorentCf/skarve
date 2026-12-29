# Paying for native block partitions

The primary study records Cogzilla's 1,060-block refusal on Landsat.
The [historical satellite control](../DECISIONS.md#native-satellite-requests-above-the-source-block-limit) supplies
an eligible partitioned alternative. This follow-up compares that path
on the original Landsat and the 20-band stress raster, including every
selection in the stack study. It does not revise any original failure.
The earlier retiled satellite image is outside this workload set.

Use the [original worker](../cogzilla_blocks.py) unchanged for all bands.
For subsets, use the same grid, transform and native block sizes, give
the planner the number of requested bands and translate each resulting
position into its actual one-based band. Preserve positions and order
in the output. Clip at block boundaries when necessary. Use one fresh
context per query. Charge opening both sources, planning, clipping,
all serial calls, reconstruction of planar means and the final merge.
Never lower resolution. Check the original zone ID and the selected
fields against the independent reference after each call to the worker.

Repeat Direct and SKV for d4207ab and 3071aa4 plus both d4207ab plans,
charging plan construction. For each raster, 1 and 4 CPUs, compile three
times per engine and use the third verified copy. Keep both query and
paid clocks. Run a warm-up and 13 shuffled rounds on one public Ubuntu
host for all, last, first and spread. Keep all 1,568 slots and 24 builds.
Use pointwise comparisons only. Exclude every setting with any failed
answer and keep the unpartitioned adapter in the earlier panels.

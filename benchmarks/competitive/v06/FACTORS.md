# Follow-up on the cost of admin and boxes

The [one-CPU coverage measurements](public/next-coverage) and
[long reuse](LONG.md) motivate this diagnostic. The plan wins most four-call
settings, loses to extractrs on one-CPU Rwanda admin and eventually falls
behind Terrio on repeated admin TIFF queries. The geometry is dense with
136,704 vertices in 416 features. Boxes has 20,480 vertices but 4,096
features on a different, larger grid. Treat it as a control with a different
balance of work. No ratio across the two cases or across runners.

This follow-up concerns the cost of operations inside d4207ab. It adds
no external comparisons and cannot change the competitive decisions.
Use the same frozen inputs, answer checks, four-CPU public Ubuntu runners
and thread limits. For each workload and budget run one warm-up and 13
shuffled rounds on the same host. Record paired changes in elapsed time,
native construction time, process CPU, retained bytes, source ownership
and the result of every answer check. Use all observations including any
failures. Only compare configurations that clear all rounds.

* Measure Direct with the original GeoPackage and TIFF, then with the same
  zones and decoded Float32 pixels, affine, CRS and NoData in memory.
  Do the same for a new plan with setup, first application and close.
* Shift **only** the decoded grid twelve degrees north. Require disjoint
  vertical bounds in EPSG:4326, all IDs and no valid sum except zero.
  Keep the same array and polygon input. Compare native plan construction
  as well as total elapsed time. This control retains polygon ingestion
  and checks but can skip in-grid pixel work. It also changes placement
  and output state. The difference cannot isolate a single Rust routine.
* For an existing RAM plan, compare original-file reopening, an already
  open Source and the decoded array. All three are conditional on setup.
  Preserve the open and setup charges separately. These are sensitivity
  checks on different boundaries. Costs for the main comparisons remain
  the charges on the original files.

Use medians of within-round shares and differences. Do not convert a
counterfactual empty result into an eligible performance comparison or
infer exact component CPU time by subtracting independent medians.

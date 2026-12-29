# Follow-up on the cost of reusing Rwanda admin weights

Exploratory and selected after the [four-application run](https://github.com/FlorentCf/skarve/actions/runs/52415793223).
Keep all four-application decisions fixed. The separate job cannot confirm,
replace or overturn any of the 54 specialist decisions.

In the 1-CPU trial extractrs started more cheaply and Skarve applied the
weights more quickly. Linear extrapolation predicts Skarve overtaking at call
17. On both budgets Terrio had a slower first result and a lower median
increment. The respective projected reversals are around calls 464 and 74.
These extrapolations assume steady throughput, which is not established by
three increments. Check the real cost of longer trajectories.

Use the same pinned admin TIFF, 416 features and planar sums. Retain the
operator but reopen the original raster for every request. Charge geometry
input, construction, independent ID handling and optional serialization,
validation and load once per sequence. Compare the in-memory TIFF plan against
Terrio.ZonalReducer, GeoHalo RAM, extractrs RAM and GeoHalo NPZ. Include
SKZP plus the checked ID sidecar as a separate path. Use 1 and 4 CPUs, one
warm-up and 13 shuffled rounds on a new standard public runner. For each of
1,024 requests record the cumulative time to actual results for all features.
Check all tables afterwards, outside the clock. Include closing the operator
in the last observation. Do not mix absolute clocks with the shorter study.

For each comparator report the median paired ratio at every prefix, first
and sustained strictly cheaper prefix within this run, reversals, remaining
losses over 5% and pointwise sign intervals. Overlapping prefixes describe
the same trajectories. They cannot establish 1,024 independent claims.

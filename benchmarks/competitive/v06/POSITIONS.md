# Recheck nonconsecutive band names in Cogzilla

The [unseen-stack study](public/next-unseen) had six adapter failures for
Cogzilla on the spread selection at one and four CPUs. In each case the
[adapter](selections.py) required a column named after the source band,
such as `b5_count`. No timing or answer from a failed adapter is eligible.
Retain all original slots and the engine-provided errors. This follow-up
was specified after reading that panel and before the new measurements.

Run the same **spread** selections for all nine stacks on a new standard
four-vCPU public GitHub runner. Retain the same 1 and 4 CPU budgets, exact
source GeoPackages and TIFFs, answer projections, warm file boundary,
one warm-up, 13 shuffled rounds and priced conversions. Run both frozen
objects in each round. The only reader under investigation is Cogzilla
0.18.0. Use its same pinned build, full resolution, 128 MiB context and
exact weights. The two configurations are as follows.

* `cogzilla-columns` makes one multi-band call in requested order.
  Take source-numbered fields if the complete set is present. Otherwise
  require all fields numbered by position in the returned selection.
  Restore the requested order without consulting any answers. Store the
  detected naming and first output schema. Mean uses fractional sum and
  count as before. Charge column handling inside the query.
* `cogzilla-per-band` makes a separate request per selected band on
  one open reader and one input vector table within the timed query.
  Require the same ordered IDs on every band and close before the next
  trial. This is a different configuration. Keep it even if the multi-band
  path succeeds.

Verify every result, including warm-up, against the independently projected
sums and any required counts, extrema and means. Exclude a configuration
after any failure. Report all methods, controls, new eligibility and losses
separately. Do not mix the original timings with this follow-up, or promote
any of the pointwise results to the registered or four-call families.

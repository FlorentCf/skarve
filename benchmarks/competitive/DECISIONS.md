# Audit trail for the registered comparison

The original protocol, sources, input generator, geometry hashes and decision rule are frozen in [2f106f3](https://github.com/FlorentCf/skarve/commit/2f106f3738526b51fe4cb2eb767e5907008063b7). The development candidate for the pilot was `0d5a4f5fad666730b296c27f612582a77b472988`. All work here concerns adapters, tests, reporting or experimental controls.

## Adapter checks before measurement

* Terrio's default band selection returned a single array on the four-band input. Explicitly request bands 1 through N. Request full-resolution exact coverage in Cogzilla even in the defaults study.
* Cogzilla supplies a ground-area-weighted mean by default. On the first coastal district it gave 233.7099801 while the planar oracle gave 233.7204751. The planar sums and support agree. Request both and divide them inside the timed adapter when a planar mean is needed. The same calculation works on all six districts. A request over its source block limit remains a failed request.
* On Linux, a child after exec can inherit a larger maximum RSS from the launching process. A 203 MiB allocation in the parent reproduced 216192 KiB in the child via getrusage compared with 6380 KiB via VmHWM. Use the latter in both languages for all study workers.
* The initial index measurements predate the change of RSS counter. Their small Python launcher imports no geospatial packages. Report this distinction, and use the same verified file for all methods that use that index. The one-CPU large stress build overlapped some adapter diagnostics. Treat it as exploratory only.

## Invalid pilot and correction before restarting the full roster

The [pilot driver](https://github.com/FlorentCf/skarve/commit/82813215830e888e7efe0b914eb3d62aea93af07) started the primary plan. On 26 December 2026 at 18:21 UTC an audit identified a violation of the file-opening boundary. Of ten workers only Cogzilla still held the population TIFF open between calls. Deleting the reader in an isolated reproduction also left the file open. The [default context](https://github.com/moradology/cogzilla/blob/cb9955497ca4d1e70656db05845aee361d5ea7ef/crates/cogzilla-py/src/context.rs#L369-L387) is shared for the life of the process. In the one-CPU 3 km pilot the logical read counter fell from 2,995,918 bytes on the first call to 94,844 bytes at the median. With a per-call context the descriptor disappears immediately.

Stop the entire pilot after the two radius cases and three warm-ups on drive. Preserve all 883 records separately. Their embedded stage is the attempted stage. **None contributes to a verdict, interval, trigger or cost estimate.** This includes configurations that were compliant. Timing results were inspected before finding this technical fault. Those two cases are replications of locked inputs. They are no longer unseen.

For every new warm-file measurement require the count of open descriptors for the input paths to be zero after the call. Inspect the worker itself after stopping its clock. Include the creation and release of a scoped Cogzilla context in the measured call, using the same nominal 128 MiB cache allowance as GDAL. Retain the process-wide cache for default settings and show that difference. No workload, random seed, rival, threshold, band, tolerance, or repetition count has changed. For the separate sum-only path a missing terra sum can pass only on independently verified empty support.

The fixed experiment restarts from the first workload with all ten configurations. There is no choice between the two time series. A change to the engine creates a new series.

# Many polygons and raster slices

`cleave` submits one real shared batch job and retrieves bounded pages. Native
execution reuses geometry across compatible grids and scans source windows for
multiple zones. It does not call the single-polygon API once per row.

To measure many zones on one raster, [`zonal_stats`](zonal-stats.md) is simpler and
takes any number of zones. `cleave` keeps the geometry of all zones in memory, which
its budget allows for about 30,000 small ones.

```python
job = {
    'zones': [{'id': 'area', 'version': '1', 'geometry': polygon}],
    'slices': [
        {'id': 'date-a', 'spec': {'location': 'example-data/original.tif'}, 'bands': [0]},
        {'id': 'date-b', 'spec': {'location': 'example-data/date-b.tif'}, 'bands': [0]},
    ],
    'crs': 'EPSG:3857',
    'metrics': ['sum','support','mean','min','max'],
    'backend': 'native',
    'tile_edge': 32,
    'budget': {'working_bytes': 96*1024**2, 'geometry_bytes': 8*1024**2,
               'tile_bytes': 8*1024**2, 'output_bytes': 1024**2,
               'max_windows': 64, 'decoded_bytes': 8*1024**2,
               'max_contributions': 1024**2, 'workers': 1},
}
for page in sk.cleave(job, max_rows=2):
    for row in page['rows']:
        print(row['zone_id'], row['slice_id'], row['bands'])
```

Node passes the same job to `sk.cleave(job, {maxRows:2})` in an async iteration.
The low-level `batch_pages` / `batchPages` compatibility forms take
`options: {statistics: [...]}` instead of the top-level `metrics` shorthand.

Every result preserves zone/version/slice identity and band ordering. Result
pages are backpressured; do not collect a complete zone-by-time array unless your
application budgets for it. Persist a supplied checkpoint only after consuming
its rows durably. Close Python's iterator with `pages.close()` on early exit;
Node's `break` performs generator cleanup.

For each native slice, `budget.max_windows` limits the number of window reads
and `budget.decoded_bytes` limits their total size at eight bytes per pixel
per band. A shared read counts once for all its zones. Exact medians and
percentiles can read some windows again as they narrow the range of possible
values. Each pass counts toward both limits. If the next read would exceed
either limit, the job stops before that read and returns no rows for the slice.

For large unweighted quantiles, the native selector shares the remaining
`budget.working_bytes` across zones and bands. A smaller budget can mean
more passes. For example, when a whole range of values will not fit, Skarve
counts them in smaller ranges and keeps only those that can affect the result.
If even the smallest selection will not fit, the job fails before reading the
slice's pixels. `metrics.peak_tracked_bytes` includes the memory reserved for
selection. It measures the engine's reservations, which can differ from the
[memory used by the process](limitations.md).

Weighted quantiles and jobs that apply a mask, an expression or an explicit
`quantile_max_samples` limit collect their samples in one pass. The job
reserves space for every pixel the zone touches, up to that limit, even if
some may turn out to be missing. Exceeding the limit is still an error.
For these jobs, splitting the zones across batches can help.

Backend selection/policy/envelope fields belong at the top of the job. Optional
exactextract uses natural upstream feature/raster sequential execution over the
accepted source interpretation and the same row identity contract. It supports
the five common statistics; it cannot manufacture native integer count. See
[Backends](backends.md) for eligibility and cancellation limits.

The embedded exactextract job stages its entire finite typed result before
presenting pages. Its initial envelope is at most 512 zones, 32 slices and 64
logical bands, subject to tighter byte/read budgets. `max_rows` bounds a returned
page, not the upstream job's staging. Resume checkpoints, derived expressions,
derived masks and native indexes are unsupported for this backend; the native
batch engine retains its existing support.

For exactextract, `budget.max_contributions` admits a conservative upper bound:
full-grid cells × selected logical bands × zones, summed across source slices.
Its default is 1,000,000,000. A large sparse job can fail admission even when its
actual intersections would be much smaller. This does not mean the complete
source is copied. Geometry structure, reader residency, callback windows,
complete typed output and returned pages have additional tracked bounds;
upstream chunk sizes do not impose a whole-process RSS limit.

Omit native-only `schedule`, `geometry_layout`, `window_policy` and `tile_edge`
selectors on an exactextract job. Explicit unsupported selectors are rejected,
not silently interpreted as an upstream execution strategy. Use the backend's
`backend_options.strategy` for its supported sequential strategies.

Numeric output is a distinct compact schema with a descriptor. Native numeric
output requires its six basic statistics; optional backend output must retain
its own declared schema. Do not interpret one as the other or drop provenance
when persisting numeric columns. [Performance](performance.md) charges result
consumption and complete job lifecycles separately from retained query timings.
Exactextract pages repeat the same completed upstream job metrics; do not add
those counters/timings once per page. They describe shared work, not fresh work
performed independently for every output page.

## Columns, Arrow and data frames

`sk.cleave_arrow(job)` returns the results as an Arrow record batch,
`sk.cleave_dataframe(job)` as a pandas or Polars data frame, and
`sk.cleave_columns(job)` as plain lists. There is one row per zone, slice and
band. Sum, support, mean, min, max and count are always filled. Variance,
standard deviation and median are null unless you request them. Other statistics
have no column and are refused: use `cleave` for them.

With pyarrow installed, `job['zones']` may be a GeoDataFrame for `cleave_arrow` and
`cleave_dataframe`. Its CRS must be the job's `crs`. If the rasters use another
CRS, add `'reproject': True`.

## One zone, several workers

`carve_partial` measures one part of a zone and returns a JSON envelope.
`merge_partials` turns the envelopes into the ordinary result. Every worker gets
the same zone and options, and either a pixel window of one raster or a file of
its own:

```python
# windows [x, y, width, height] of one raster
parts = [source.carve_partial(polygon, metrics=['sum', 'median'], shard_window=[x, 0, 512, 1024])
         for x in (0, 512)]
# or one file per worker
parts = [sk.carve_partial(polygon, spec=path, metrics=['sum', 'median'])
         for path in ('west.tif', 'east.tif')]

result = sk.merge_partials(parts)
if result['complete'] is False:
    raise RuntimeError('a part is missing')
```

The parts may arrive in any order. The result equals a single run over the whole
raster, apart from rounding in the last digit of variance and standard
deviation. With separate files, sums, means and coverage can differ in the last
digit too, because each file has its own origin.

A merge is refused if the parts

- were measured with different vertices, options or bands;
- lie on different pixel grids, or overlap;
- give one band in different units;
- come from different rasters that cover the same pixels.

The last rule keeps two versions of a raster from being mixed. It also applies
to copies of one file on several machines, because nothing shows that they are
copies. Pass the same `dataset_id`, a name of your choice, to every
`carve_partial` in that case. Either all parts of a merge name the same dataset,
or none does.

`complete` tells a missing part from NoData, which both give the status
`partial`:

| `complete` | Meaning |
|---|---|
| `true` | The whole zone was measured, or all that one raster has of it. |
| `false` | The zone touches pixels of these rasters that no part covers. |
| `null` | Part of the zone lies outside all of these rasters: the edge of the dataset, or a missing file. `outside_cell_equivalents` gives its size. |

The checksum in an envelope detects damage, not forgery, because it has no key.
Send envelopes only over channels you trust. Those in the earlier format
`skarve_partial_carve_v1` cannot be merged; carve these parts again.

Node calls the same operations `carvePartial` and `mergePartials`, and the CLI
`carve-partial` and `merge-partials`.

# Node and TypeScript

## Whole-file zonal statistics (`zonalStats`)

`zonalStats` measures any number of zones across a raster (or a stack of rasters) in one async call,
using the same multi-core bounded-memory engine as Python:

```js
import { zonalStats } from '@skarve/engine';

const rows = await zonalStats(
  'counties.geojson',
  ['elevation.tif', 'population.tif'],
  ['count', 'mean', 'p90', 'weighted_mean'],
  { weights: 'population.tif', include: ['name'], reproject: true },
);
```

- **Zones**: GeoJSON `.geojson`/`.json` or `.geojsonl`/`.ndjson` file paths, a GeoJSON
  `FeatureCollection` / `Feature` / geometry, or an array of GeoJSON objects or WKB `Uint8Array`s
  (staged zero-copy over the Apache Arrow C Data Interface).
- **Rasters**: local or HTTP GeoTIFF/COG/Zarr/SKV paths, a `SourceSpec`, an open `Source`,
  an in-memory `MemoryRasterDescriptor` (`TypedArray`), or an aligned/mixed array or named object
  stack of rasters.
- **Weights**: a 1-based band index, `'area'` (geodesic/ellipsoidal pixel area), or another
  aligned raster (with optional `weightsBand`).
- **Outputs**: `'records'` (default), `'columns'` (`Float64Array` map), `'geojson'`
  (`FeatureCollection`), or a `.csv`/`.geojson` destination path.
- Persistent sessions also expose `engine.zonalStats(...)` and `source.zonalStats(...)`.

## Persistent sessions (`Skarve` / `Source`)

```js
import Skarve from '@skarve/engine';

const sk = new Skarve();
try {
  const source = await sk.infuse('example-data/original.tif');
  const result = await source.carve({zone:polygon, bands:[0], metrics:['sum','mean']});
  console.log(result.bands[0].fractional_sum);
} finally { await sk.close(); }
```

The installed package includes [TypeScript declarations](../bindings/node/index.d.ts).
The default export, `Skarve`, `RasterEngine` and `Engine` are the same class.
Polygons accept GeoJSON objects, `{ type: 'WKB', hex }`, or raw WKB
`Uint8Array`/`Buffer` values. By default coordinates must match the source CRS;
pass `crs` with `reproject: true` to explicitly reproject the polygon into the
source's native CRS.

Native calls use asynchronous FFI, including optional C++ backend work. They do
not run a long geometry operation on Node's event loop. Await each request:
there is one active call per session, at most four live Node sessions, and no
unbounded request queue. `signal: abortController.signal` requests cooperative
cancellation. The returned promise rejects after native completion; `close()`
cancels and drains before freeing session/input owners. No hard kill latency is
implied for an upstream geometry phase.

Use `for await (const page of sk.cleave(job, {maxRows:128}))` for [batch](batch.md);
breaking the iterator closes its job. `source.ward(...)` creates [optional
preparation](preparation.md). The explicit [bulkReduce](TYPED_BUFFERS.md) method
keeps typed-buffer snapshots leased until native completion.

Run [node_source.mjs](../examples/node_source.mjs) for a complete installed
workflow. [Compatibility aliases](api.md) preserve existing callers.

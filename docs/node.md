# Node and TypeScript

## Statistics of many zones

`zonalStats` measures the pixels in every zone with one call:

```js
import { zonalStats } from '@skarve/engine';

const rows = await zonalStats('counties.geojson', 'elevation.tif', ['mean', 'max'], { include: 'name' });
// [{ name: 'Ardenne', mean: 412.306817, max: 694 }, …]
```

It does the same as [`zonal_stats` in Python](zonal-stats.md), with the same statistics, checks and
messages. The work is done by native threads, and does not block the event loop.

- **Zones** are the path or address of a GeoPackage, Shapefile, FlatGeobuf, GeoParquet, GeoJSON or WKB
  file, also [in a ZIP file](zonal-stats.md#files-with-zones), GeoJSON objects, WKB in a `Uint8Array`, or
  a list of these. Files are read by the engine, so they can be large. Builds with GDAL also read all
  other vector formats of GDAL.
- **Rasters** are paths or addresses of GeoTIFF, Zarr or SKV files, such as `'https://example.com/dem.tif'` or
  [`'s3://bucket/dem.tif'`](sources-and-caching.md#files-in-buckets),
  [source specifications](sources-and-caching.md), a `Source` that is open, or
  [typed arrays](#rasters-in-typed-arrays). As in Python, a pattern such as `'tiles/*.tif'` or
  `mosaic(files)` is one raster in [many files](zonal-stats.md#files-side-by-side), and a list or an
  object with names holds [several rasters](zonal-stats.md#several-rasters).

| Option | Meaning |
|---|---|
| `bands` | One or more numbers of bands, counted from 1, or an object with those of each raster |
| `weights`, `weightsBand` | What each pixel [counts](zonal-stats.md#weights): the number of a band, `'area'`, or another raster and its band |
| `nodata` | One or more values that mark missing pixels, besides those that the raster names |
| `crs`, `rasterCrs` | CRS of the zones and of the rasters, if they do not say it |
| `reproject` | Allow to move the zones to the CRS of the raster |
| `invalid` | For zones whose area is not clear: `'error'`, `'null'` or `'repair'` |
| `include` | Properties of the zones to put before the statistics, or `true` for all |
| `layer` | Layer of a file that has several, by default the first |
| `output` | `'records'`, `'columns'` with a `Float64Array` for each statistic, `'geojson'`, or the path of a file that ends in `.csv`, `.json`, `.jsonl`, `.ndjson` or `.geojson` |
| `threads` | All cores by default |
| `signal` | An `AbortSignal` that cancels the query |

Missing values are `null`, and `NaN` in the arrays of `'columns'`. Warnings are emitted by the process
as a `SkarveWarning`.

Each call opens the raster anew. To ask the same raster often, keep it open:

```js
import Skarve from '@skarve/engine';

const sk = new Skarve();
try {
  const source = await sk.infuse('elevation.tif');
  for (const zones of files) console.log(await source.zonalStats(zones, 'mean'));
} finally { await sk.close(); }
```

### Rasters in typed arrays

Save this as `example.mjs` and run `node example.mjs`. The zone covers a pixel
with value 2 and half of one with value 8. Its sum is `2 + 0.5 × 8 = 6`.

```js
import { zonalStats } from '@skarve/engine';

const zone = {
  type: 'Polygon',
  coordinates: [[[0, 0], [1.5, 0], [1.5, 1], [0, 1], [0, 0]]],
};
const raster = {
  width: 2, height: 1, crs: 'EPSG:3857',
  // West edge, pixel width, 0, north edge, 0, negative pixel height
  transform: [0, 1, 0, 1, 0, -1],
  bands: [{ values: new Float32Array([2, 8]) }],
};
console.log(await zonalStats([zone], raster, ['count', 'sum', 'mean', 'median']));
// [{ count: 1.5, sum: 6, mean: 4, median: 2 }]
```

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

# Skarve for Node.js & TypeScript

`@skarve/engine` (`0.5.0`) is a source-built Node.js / TypeScript package for
**Linux, macOS, and Windows** (`x64` / `arm64`, Node 20+). Installing the
package compiles the included Rust core on your machine, which needs Rust and a C
compiler. If GDAL 3.8 or later is installed with its headers, the package uses it. See
[Builds from source](https://github.com/FlorentCf/skarve/blob/main/docs/INSTALL.md#builds-from-source).

```sh
npm install @skarve/engine@0.5.0
```

> Do not pass `--ignore-scripts` when installing from npm: `install.mjs` compiles the native core library.

## Quick example

```js
import Skarve from '@skarve/engine';

const engine = new Skarve();
try {
  const source = await engine.infuse('example-data/original.tif');
  try {
    const zone = {
      type: 'Polygon',
      coordinates: [[[4.30, 50.80], [4.45, 50.80], [4.45, 50.90], [4.30, 50.90], [4.30, 50.80]]],
    };
    const result = await source.carve({
      zone,
      crs: 'EPSG:4326',
      reproject: true,
      bands: [0],
      metrics: ['sum', 'support', 'mean', 'min', 'max'],
    });
    console.log(result.bands[0]);
  } finally {
    await source.close();
  }
} finally {
  await engine.close();
}
```

- **Geometries**: GeoJSON `Polygon`/`MultiPolygon`, `{ type: 'WKB', hex }`, `{ type: 'WKB', base64 }`, or raw WKB `Uint8Array`/`Buffer`.
- **CRS**: Strict native-grid match by default; pass `crs` + `reproject: true` to have the zone moved into the CRS of the raster.
- **SKV snapshots**: `await source.compile('snapshot.skv')` creates a self-contained lossless snapshot with hierarchical summaries.
- **Batching**: `for await (const page of engine.cleave(job, { maxRows: 128 }))` streams bounded multi-polygon / multi-slice pages.
- **Typed buffers & raw windows**: `engine.bulkReduce(...)` and `source.readWindow(...)`.
- **Compatibility aliases**: `RasterEngine`, `Engine`, `openSource`, `measure`, `prepare`, `batchPages` remain supported.

Full documentation: [Installation](https://github.com/FlorentCf/skarve/blob/main/docs/INSTALL.md) · [Node & TypeScript guide](https://github.com/FlorentCf/skarve/blob/main/docs/node.md) · [Workflows](https://github.com/FlorentCf/skarve/blob/main/docs/WORKFLOWS.md) · [Source windows & HTTP limits](https://github.com/FlorentCf/skarve/blob/main/docs/source-windows.md).

Licensed under Apache-2.0; bundled dependencies retain their own licenses and notices.

# Skarve for Node.js and TypeScript

Zonal statistics: what the pixels of a raster are like in each of your polygons. Exact at the edges, for
any number of zones, and fast.

```js
import { zonalStats } from '@skarve/engine';

const rows = await zonalStats('counties.geojson', 'elevation.tif', ['mean', 'max'], { include: 'name' });
// [{ name: 'Ardenne', mean: 412.306817, max: 694 }, …]
```

- **Exact.** A pixel that lies partly in a zone counts with exactly the part that does, and the number of
  threads doesn't change a digit.
- **Fast, and out of the way.** Native threads on all cores do the work, and the event loop goes on. An
  `AbortSignal` cancels a query.
- **Takes what you have.** Zones from GeoPackage, Shapefile, FlatGeobuf, GeoParquet and GeoJSON files, or in
  memory as GeoJSON or WKB. Rasters from GeoTIFF, COG and Zarr files, `'tiles/*.tif'` or typed arrays. All files
  can be on a server or in a bucket, such as `'s3://bucket/dem.tif'`. The result comes as objects, columns with a
  `Float64Array`, GeoJSON, or a file.
- **More than means.** Medians and other percentiles, the most common class, the share or area of each class,
  areas in m² on the ground, and weights from another raster, such as numbers of people.
- **Typed.** The declarations for TypeScript are included.

## Install

```sh
npm install @skarve/engine@0.5.0
```

Try the [two-pixel example](https://github.com/FlorentCf/skarve/blob/main/docs/node.md#rasters-in-typed-arrays)
without downloading any data.

Prebuilt packages work with Node.js 20 or later on
[supported systems](https://github.com/FlorentCf/skarve/blob/main/docs/INSTALL.md#finished-packages)
without a compiler or GDAL.
On other systems, and if you want [what GDAL adds](https://github.com/FlorentCf/skarve/blob/main/docs/INSTALL.md#what-gdal-adds),
npm compiles the included Rust library, see
[Builds from source](https://github.com/FlorentCf/skarve/blob/main/docs/INSTALL.md#builds-from-source).

The package also has the command `skarve`:

```sh
npx skarve smoke
npx skarve zonal-stats counties.geojson elevation.tif --stats mean,max --include name
```

## A raster that stays open

```js
import Skarve from '@skarve/engine';

const engine = new Skarve();
try {
  const source = await engine.infuse('elevation.tif');
  for (const zones of files) console.log(await source.zonalStats(zones, 'mean'));

  // One polygon, with everything that Skarve knows about the result
  const result = await source.carve({ zone, crs: 'EPSG:4326', reproject: true, metrics: ['mean', 'max'] });
  console.log(result.bands[0]);
} finally {
  await engine.close();
}
```

## Documentation

- [Node.js and TypeScript guide](https://github.com/FlorentCf/skarve/blob/main/docs/node.md): all options, typed
  arrays, open rasters and batches
- [Statistics of many zones](https://github.com/FlorentCf/skarve/blob/main/docs/zonal-stats.md): statistics,
  weights, several rasters and coordinate systems
- [Rasters and servers](https://github.com/FlorentCf/skarve/blob/main/docs/sources-and-caching.md)
- [Changes](https://github.com/FlorentCf/skarve/blob/main/CHANGELOG.md)

Skarve is written in Rust, and there are packages for [Python](https://pypi.org/project/skarve-engine/) and
[Rust](https://crates.io/crates/skarve) as well. It has the Apache-2.0 license. Libraries that are part of it
keep their own licenses and notices.

import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { Skarve } from './index.mjs';

function buildTinyGeoTiff(path, width = 32, height = 32) {
  const pixels = Buffer.alloc(width * height * 4);
  for (let r = 0; r < height; r++) {
    for (let c = 0; c < width; c++) {
      pixels.writeFloatLE(((r * width + c) % 50) + 1.0, (r * width + c) * 4);
    }
  }
  const numEntries = 13;
  const ifdSize = 2 + numEntries * 12 + 4;
  const scaleOff = 8 + ifdSize;
  const tieOff = scaleOff + 24;
  const geoOff = tieOff + 48;
  const stripOff = geoOff + 32;
  const buf = Buffer.alloc(stripOff + pixels.length);
  buf.write('II', 0, 'ascii');
  buf.writeUInt16LE(42, 2);
  buf.writeUInt32LE(8, 4);
  buf.writeUInt16LE(numEntries, 8);
  let off = 10;
  const entry = (tag, typ, count, val) => {
    buf.writeUInt16LE(tag, off);
    buf.writeUInt16LE(typ, off + 2);
    buf.writeUInt32LE(count, off + 4);
    buf.writeUInt32LE(val, off + 8);
    off += 12;
  };
  entry(256, 4, 1, width);
  entry(257, 4, 1, height);
  entry(258, 3, 1, 32);
  entry(259, 3, 1, 1);
  entry(262, 3, 1, 1);
  entry(273, 4, 1, stripOff);
  entry(277, 3, 1, 1);
  entry(278, 4, 1, height);
  entry(279, 4, 1, pixels.length);
  entry(339, 3, 1, 3);
  entry(33550, 12, 3, scaleOff);
  entry(33922, 12, 6, tieOff);
  entry(34735, 3, 16, geoOff);
  buf.writeUInt32LE(0, off);
  buf.writeDoubleLE(1.0, scaleOff);
  buf.writeDoubleLE(1.0, scaleOff + 8);
  buf.writeDoubleLE(0.0, scaleOff + 16);
  buf.writeDoubleLE(0.0, tieOff);
  buf.writeDoubleLE(0.0, tieOff + 8);
  buf.writeDoubleLE(0.0, tieOff + 16);
  buf.writeDoubleLE(0.0, tieOff + 24);
  buf.writeDoubleLE(height, tieOff + 32);
  buf.writeDoubleLE(0.0, tieOff + 40);
  const keys = [1, 1, 0, 3, 1024, 0, 1, 1, 1025, 0, 1, 1, 3072, 0, 1, 3857];
  keys.forEach((k, i) => buf.writeUInt16LE(k, geoOff + i * 2));
  pixels.copy(buf, stripOff);
  writeFileSync(path, buf);
}

test('Node bindings inspectGeoParquet, cleaveGeoParquet, and queryGeoParquet', async (t) => {
  const sk = new Skarve();
  try {
    const requireGp = ['1', 'true', 'yes'].includes(
      String(process.env.SKARVE_REQUIRE_GEOPARQUET || '').trim().toLowerCase()
    );
    try {
      await sk.inspectGeoParquet('__probe_missing__.parquet');
    } catch (err) {
      if (String(err.message).includes("built without the 'geoparquet' Cargo feature")) {
        if (requireGp) {
          assert.fail('SKARVE_REQUIRE_GEOPARQUET=1 but native library was built without --features geoparquet');
        }
        t.skip('native library built without --features geoparquet');
        return;
      }
    }

    const dir = mkdtempSync(join(tmpdir(), 'skarve-node-gp-'));
    try {
      const tif = join(dir, 'r.tif');
      const gp = join(dir, 'zones.parquet');
      const outCleave = join(dir, 'cleave_out.parquet');
      const outQuery = join(dir, 'query_out.parquet');
      buildTinyGeoTiff(tif, 32, 32);

      // Generate a small valid GeoParquet 2.0 fixture if geopandas is available
      const pyBin = process.env.PYTHON || (process.platform === 'win32' ? 'python' : 'python3');
      try {
        execFileSync(pyBin, [
          '-c',
          `import geopandas as gpd; from shapely.geometry import box; ` +
          `gpd.GeoDataFrame({'id':['a','b','out']}, geometry=[box(2,2,10,10), box(12,12,20,20), box(200,200,210,210)], crs='EPSG:3857')` +
          `.to_parquet(${JSON.stringify(gp)}, schema_version='2.0.0', row_group_size=2)`
        ], { stdio: 'pipe' });
      } catch {
        if (requireGp) {
          assert.fail(`${pyBin} + geopandas required when SKARVE_REQUIRE_GEOPARQUET=1`);
        }
        t.skip(`${pyBin} + geopandas not installed to generate GeoParquet fixture`);
        return;
      }

      const info = await sk.inspectGeoParquet(gp);
      assert.equal(info.num_rows, 3);
      assert.equal(info.primary_column, 'geometry');
      assert.equal(info.has_native_geospatial_stats, true);

      const cleaveRes = await sk.cleaveGeoParquet({
        raster: tif,
        zones: gp,
        id_column: 'id',
        include_geometry: true,
        output: outCleave,
      });
      assert.equal(cleaveRes.metrics.output_rows, 3);
      assert.equal(cleaveRes.metrics.row_groups_pruned, 1);
      assert.equal(existsSync(outCleave), true);

      const queryRes = await sk.queryGeoParquet({
        source: gp,
        bbox: [0, 0, 15, 15],
        columns: ['id'],
        include_geometry: true,
        output: outQuery,
      });
      assert.equal(queryRes.metrics.row_groups_pruned, 1);
      assert.equal(queryRes.metrics.features_matched, 2);
      assert.equal(existsSync(outQuery), true);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  } finally {
    await sk.close();
  }
});

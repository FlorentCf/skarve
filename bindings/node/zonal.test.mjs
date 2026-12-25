import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { RasterEngine, zonalStats } from './index.mjs';

/**
 * Minimal pure-JS uncompressed Float32 GeoTIFF writer (little-endian, single strip,
 * planar config 1, EPSG:32631 or EPSG:4326) so Node tests require zero external tools.
 */
function writeGeoTiff(filePath, { width, height, bands, transform, epsg = 32631, nodata = -9999 }) {
  const numBands = bands.length;
  const pixelBytes = width * height * numBands * 4;
  // Interleave bands (chunky/BIP, PlanarConfiguration=1)
  const pixels = Buffer.alloc(pixelBytes);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      for (let b = 0; b < numBands; b++) {
        const off = ((y * width + x) * numBands + b) * 4;
        pixels.writeFloatLE(bands[b][y * width + x], off);
      }
    }
  }

  // Transform: [originX, pxW, 0, originY, 0, pxH_neg]
  const scaleX = Math.abs(transform[1]);
  const scaleY = Math.abs(transform[5]);
  const tiepoint = new Float64Array([0, 0, 0, transform[0], transform[3], 0]);
  const pixelScale = new Float64Array([scaleX, scaleY, 0]);
  const modelType = epsg === 4326 ? 2 : 1; // Geographic vs Projected
  const crsKey = epsg === 4326 ? 2048 : 3072; // GeographicTypeGeoKey vs ProjectedCSTypeGeoKey
  const geoKeys = new Uint16Array([
    1, 1, 0, 3,
    1024, 0, 1, modelType,
    1025, 0, 1, 1, // RasterPixelIsArea
    crsKey, 0, 1, epsg,
  ]);
  const nodataBuf = Buffer.from(`${nodata}\0`, 'ascii');
  const bpsBuf = Buffer.alloc(numBands * 2);
  const sfBuf = Buffer.alloc(numBands * 2);
  for (let i = 0; i < numBands; i++) {
    bpsBuf.writeUInt16LE(32, i * 2);
    sfBuf.writeUInt16LE(3, i * 2); // IEEEFP
  }

  const pixelOffset = 8;
  let cursor = pixelOffset + pixelBytes;
  const align = () => { if (cursor & 1) cursor += 1; };
  align();

  const extraBlobs = [];
  const allocExtra = (buf) => {
    align();
    const off = cursor;
    extraBlobs.push({ off, buf });
    cursor += buf.length;
    return off;
  };

  const bpsOff = numBands > 2 ? allocExtra(bpsBuf) : null;
  const sfOff = numBands > 2 ? allocExtra(sfBuf) : null;
  const scaleOff = allocExtra(Buffer.from(pixelScale.buffer));
  const tieOff = allocExtra(Buffer.from(tiepoint.buffer));
  const gkOff = allocExtra(Buffer.from(geoKeys.buffer));
  const ndOff = nodataBuf.length > 4 ? allocExtra(nodataBuf) : null;

  align();
  const ifdOffset = cursor;
  const entries = [
    { tag: 256, type: 4, count: 1, val: width },
    { tag: 257, type: 4, count: 1, val: height },
    { tag: 258, type: 3, count: numBands, val: bpsOff ?? (numBands === 1 ? 32 : (32 | (32 << 16))) },
    { tag: 259, type: 3, count: 1, val: 1 }, // Uncompressed
    { tag: 262, type: 3, count: 1, val: 1 }, // MinIsBlack
    { tag: 273, type: 4, count: 1, val: pixelOffset },
    { tag: 277, type: 3, count: 1, val: numBands },
    { tag: 278, type: 4, count: 1, val: height },
    { tag: 279, type: 4, count: 1, val: pixelBytes },
    { tag: 284, type: 3, count: 1, val: 1 }, // Chunky
    { tag: 339, type: 3, count: numBands, val: sfOff ?? (numBands === 1 ? 3 : (3 | (3 << 16))) },
    { tag: 33550, type: 12, count: 3, val: scaleOff },
    { tag: 33922, type: 12, count: 6, val: tieOff },
    { tag: 34735, type: 3, count: geoKeys.length, val: gkOff },
    {
      tag: 42113,
      type: 2,
      count: nodataBuf.length,
      val: ndOff ?? nodataBuf.readUInt32LE(0),
    },
  ].sort((a, b) => a.tag - b.tag);

  const ifdSize = 2 + entries.length * 12 + 4;
  const totalSize = ifdOffset + ifdSize;
  const out = Buffer.alloc(totalSize);

  // TIFF header (LE)
  out.write('II', 0, 'ascii');
  out.writeUInt16LE(42, 2);
  out.writeUInt32LE(ifdOffset, 4);
  pixels.copy(out, pixelOffset);
  for (const { off, buf } of extraBlobs) buf.copy(out, off);

  let p = ifdOffset;
  out.writeUInt16LE(entries.length, p);
  p += 2;
  for (const e of entries) {
    out.writeUInt16LE(e.tag, p);
    out.writeUInt16LE(e.type, p + 2);
    out.writeUInt32LE(e.count, p + 4);
    out.writeUInt32LE(e.val >>> 0, p + 8);
    p += 12;
  }
  out.writeUInt32LE(0, p);
  fs.writeFileSync(filePath, out);
  return filePath;
}

/** Build a minimal little-endian WKB Polygon for a rectangle [x0,y0]-[x1,y1]. */
function rectWkb(x0, y0, x1, y1) {
  const buf = Buffer.alloc(1 + 4 + 4 + 4 + 5 * 16);
  let p = 0;
  buf.writeUInt8(1, p); p += 1; // NDR
  buf.writeUInt32LE(3, p); p += 4; // Polygon
  buf.writeUInt32LE(1, p); p += 4; // 1 ring
  buf.writeUInt32LE(5, p); p += 4; // 5 points
  for (const [x, y] of [[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]) {
    buf.writeDoubleLE(x, p); p += 8;
    buf.writeDoubleLE(y, p); p += 8;
  }
  return new Uint8Array(buf.buffer, buf.byteOffset, buf.byteLength);
}

function rectGeoJson(x0, y0, x1, y1) {
  return {
    type: 'Polygon',
    coordinates: [[[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]],
  };
}

function makeFixtureDir() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'skarve-node-zonal-'));
  const w = 10;
  const h = 10;
  const transform = [500000, 10, 0, 6000000, 0, -10];
  const vals = new Float32Array(w * h);
  const wts = new Float32Array(w * h);
  const cls = new Float32Array(w * h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = y * w + x;
      vals[i] = (y === 0 && x === 0) ? -9999 : (x + 1 + y * 10);
      wts[i] = 1 + (x % 3);
      cls[i] = (x + y) % 2 === 0 ? 1 : 2;
    }
  }
  const valTif = writeGeoTiff(path.join(dir, 'values.tif'), {
    width: w, height: h, bands: [vals], transform, epsg: 32631, nodata: -9999,
  });
  const wtTif = writeGeoTiff(path.join(dir, 'weights.tif'), {
    width: w, height: h, bands: [cls, wts], transform, epsg: 32631, nodata: -9999,
  });
  const combinedTif = writeGeoTiff(path.join(dir, 'combined.tif'), {
    width: w, height: h, bands: [vals, wts, cls], transform, epsg: 32631, nodata: -9999,
  });
  // Coarse 20m grid for mixed-grid stack test
  const coarseVals = new Float32Array(25).fill(7.5);
  const coarseTif = writeGeoTiff(path.join(dir, 'coarse.tif'), {
    width: 5, height: 5, bands: [coarseVals], transform: [500000, 20, 0, 6000000, 0, -20], epsg: 32631, nodata: -9999,
  });
  const zonesFc = {
    type: 'FeatureCollection',
    features: [
      {
        type: 'Feature',
        properties: { name: 'box_a', code: 10 },
        geometry: rectGeoJson(500000, 5999960, 500040, 6000000), // cols 0..4, rows 0..4 (16 cells, (0,0) nodata)
      },
      {
        type: 'Feature',
        properties: { name: 'box_b', code: 20 },
        geometry: rectGeoJson(500050, 5999900, 500090, 5999940), // cols 5..9, rows 6..10 (16 valid cells)
      },
      {
        type: 'Feature',
        properties: { name: 'outside', code: 30 },
        geometry: rectGeoJson(501000, 5998000, 501050, 5998050),
      },
    ],
  };
  const zonesGeoJson = path.join(dir, 'zones.geojson');
  fs.writeFileSync(zonesGeoJson, JSON.stringify(zonesFc));
  const zonesNdJson = path.join(dir, 'zones.geojsonl');
  fs.writeFileSync(zonesNdJson, zonesFc.features.map((f) => JSON.stringify(f)).join('\n') + '\n');
  return { dir, valTif, wtTif, combinedTif, coarseTif, zonesFc, zonesGeoJson, zonesNdJson, vals, wts, transform };
}

test('Node zonalStats: whole-file GeoJSON, GeoJSONSeq, WKB zero-copy Arrow, and outputs', async () => {
  const fx = makeFixtureDir();
  try {
    const records = await zonalStats(fx.zonesGeoJson, fx.valTif, ['count', 'sum', 'mean', 'min', 'max', 'median'], {
      crs: 'EPSG:32631',
      include: ['name', 'code'],
    });
    assert.equal(records.length, 3);
    assert.equal(records[0].name, 'box_a');
    assert.equal(records[0].code, 10);
    assert.equal(records[0].count, 15); // 16 cells minus 1 nodata at (0,0)
    assert.equal(records[1].count, 16);
    assert.equal(records[2].count, 0);
    assert.equal(records[2].mean, null);

    // GeoJSONSeq file matches identically
    const fromNd = await zonalStats(fx.zonesNdJson, fx.valTif, ['count', 'sum', 'mean', 'min', 'max', 'median'], {
      crs: 'EPSG:32631',
      include: true,
    });
    assert.deepEqual(fromNd, records);

    // WKB Uint8Array zones (zero-copy Arrow large_binary staging)
    const wkbZones = [
      rectWkb(500000, 5999960, 500040, 6000000),
      rectWkb(500050, 5999900, 500090, 5999940),
      rectWkb(501000, 5998000, 501050, 5998050),
    ];
    const cols = await zonalStats(wkbZones, fx.valTif, ['count', 'mean'], {
      crs: 'EPSG:32631',
      output: 'columns',
    });
    assert.equal(cols.rows, 3);
    assert.equal(cols.columns.count.length, 3);
    assert.equal(cols.columns.count[0], 15);
    assert.ok(Math.abs(cols.columns.mean[0] - records[0].mean) < 1e-12);
    assert.ok(Number.isNaN(cols.columns.mean[2]));

    // GeoJSON output object + direct .csv and .geojson file outputs
    const gj = await zonalStats(fx.zonesFc, fx.valTif, ['count', 'mean'], {
      crs: 'EPSG:32631',
      include: ['name'],
      output: 'geojson',
    });
    assert.equal(gj.type, 'FeatureCollection');
    assert.equal(gj.features.length, 3);
    assert.equal(gj.features[0].properties.name, 'box_a');
    assert.equal(gj.features[0].properties.count, 15);
    assert.equal(gj.features[2].properties.mean, null);

    const csvPath = path.join(fx.dir, 'out.csv');
    const retCsv = await zonalStats(fx.zonesGeoJson, fx.valTif, ['count', 'mean'], {
      crs: 'EPSG:32631',
      include: ['name'],
      output: csvPath,
    });
    assert.equal(retCsv, csvPath);
    const csvLines = fs.readFileSync(csvPath, 'utf8').trim().split('\n');
    assert.equal(csvLines[0], 'name,count,mean');
    assert.equal(csvLines.length, 4);

    const gjPath = path.join(fx.dir, 'out.geojson');
    await zonalStats(fx.zonesGeoJson, fx.valTif, ['count', 'mean'], {
      crs: 'EPSG:32631',
      include: ['name'],
      output: gjPath,
    });
    const parsedGj = JSON.parse(fs.readFileSync(gjPath, 'utf8'));
    assert.equal(parsedGj.type, 'FeatureCollection');
    assert.equal(parsedGj.features[0].properties.count, 15);
  } finally {
    fs.rmSync(fx.dir, { recursive: true, force: true });
  }
});

test('Node zonalStats: external weights, aligned & mixed stacks, new stats, MemoryRaster, Source, AbortSignal', async () => {
  const fx = makeFixtureDir();
  try {
    const wstats = ['weighted_sum', 'weighted_mean', 'weighted_cv', 'min_center_x', 'min_center_y', 'max_center_x', 'max_center_y'];
    const ref = await zonalStats(fx.zonesFc, fx.combinedTif, wstats, {
      crs: 'EPSG:32631',
      bands: [1],
      weights: 2,
    });
    const ext = await zonalStats(fx.zonesFc, fx.valTif, wstats, {
      crs: 'EPSG:32631',
      weights: fx.wtTif,
      weightsBand: 2,
    });
    for (let i = 0; i < 2; i++) {
      for (const k of wstats) {
        assert.ok(Math.abs(ext[i][k] - ref[i][k]) < 1e-11, `mismatch on row ${i} col ${k}: ${ext[i][k]} vs ${ref[i][k]}`);
      }
    }
    // Zone 0 min is at (col=1, row=0) -> pixel center (500015, 5999995); max at (col=3, row=3) -> (500035, 5999965)
    assert.equal(ext[0].min_center_x, 500015);
    assert.equal(ext[0].min_center_y, 5999995);
    assert.equal(ext[0].max_center_x, 500035);
    assert.equal(ext[0].max_center_y, 5999965);

    // class_weight with area weights equals exact ellipsoidal ground area (~1600 / 0.9996^2 at UTM central meridian)
    const cw = await zonalStats(fx.zonesFc, fx.combinedTif, ['area', 'class_weight'], {
      crs: 'EPSG:32631',
      bands: [3],
      weights: 'area',
    });
    assert.ok(Math.abs((cw[1].class_weight_1 + cw[1].class_weight_2) - cw[1].area) < 1e-9);
    assert.ok(Math.abs(cw[1].area - (1600 / (0.9996 * 0.9996))) < 0.05);

    // Aligned file stack (parallel StackSource) + mixed-grid named stack
    const stacked = await zonalStats(fx.zonesFc, [fx.valTif, fx.wtTif], ['mean'], { crs: 'EPSG:32631' });
    assert.ok('values_mean' in stacked[0]);
    assert.ok('weights_band_1_mean' in stacked[0]);
    assert.ok('weights_band_2_mean' in stacked[0]);

    const mixed = await zonalStats(
      fx.zonesFc,
      { v: fx.valTif, c: fx.coarseTif },
      ['mean'],
      { crs: 'EPSG:32631' },
    );
    assert.ok(Math.abs(mixed[0].v_mean - stacked[0].values_mean) < 1e-12);
    assert.equal(mixed[0].c_mean, 7.5);

    // In-memory MemoryRasterDescriptor + persistent RasterEngine / Source handle
    const memDesc = {
      width: 10,
      height: 10,
      transform: fx.transform,
      crs: 'EPSG:32631',
      bands: [{ values: fx.vals, nodata: -9999 }],
    };
    const fromMem = await zonalStats(fx.zonesFc, memDesc, ['count', 'mean'], { crs: 'EPSG:32631' });
    assert.equal(fromMem[0].count, 15);
    assert.ok(Math.abs(fromMem[0].mean - stacked[0].values_mean) < 1e-12);

    const engine = new RasterEngine();
    try {
      const src = await engine.infuse(fx.valTif);
      const fromSrc = await src.zonalStats(fx.zonesFc, ['count', 'mean'], { crs: 'EPSG:32631' });
      assert.equal(fromSrc[0].count, 15);
      await src.close();

      // Pre-aborted signal fails with ABORTED
      const ac = new AbortController();
      ac.abort();
      await assert.rejects(
        engine.zonalStats(fx.zonesFc, fx.valTif, ['mean'], { crs: 'EPSG:32631', signal: ac.signal }),
        (err) => err.code === 'ABORTED',
      );
    } finally {
      await engine.close();
    }
  } finally {
    fs.rmSync(fx.dir, { recursive: true, force: true });
  }
});

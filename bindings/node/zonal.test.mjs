import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { deflateRawSync, gzipSync } from 'node:zlib';
import { RasterEngine, mosaic, zonalStats } from './index.mjs';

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

test('Node zonalStats: whole-file GeoJSON, GeoJSONSeq, WKB, and outputs', async () => {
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

    // WKB Uint8Array zones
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

    // Rasters with the same pixels, and with others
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

const CRS = 'EPSG:32631';

/** Run a test with the files of `makeFixtureDir`, and expect that there is no warning. */
function withFixture(name, run) {
  test(name, async t => {
    const fx = makeFixtureDir(), warnings = [];
    const listen = warning => { if (warning.name === 'SkarveWarning') warnings.push(warning.message); };
    process.on('warning', listen);
    try {
      await run({ ...fx, at: name => path.join(fx.dir, name), warnings }, t);
      await new Promise(resolve => setImmediate(resolve));
      assert.deepEqual(warnings, []);
    } finally {
      process.off('warning', listen);
      fs.rmSync(fx.dir, { recursive: true, force: true });
    }
  });
}

withFixture('a mosaic is one raster, however it is given', async fx => {
  const stats = 'count sum median max_center_x';
  const whole = await zonalStats(fx.zonesFc, fx.valTif, stats, { crs: CRS });
  fs.mkdirSync(fx.at('parts'));
  const parts = [];
  for (const [row, column] of [[0, 0], [0, 5], [5, 0], [5, 5]]) {
    const band = Float32Array.from({ length: 25 }, (_, i) => fx.vals[(row + Math.floor(i / 5)) * 10 + column + i % 5]);
    const transform = [500000 + column * 10, 10, 0, 6000000 - row * 10, 0, -10];
    parts.push(writeGeoTiff(fx.at(`parts/${row}_${column}.tif`), { width: 5, height: 5, bands: [band], transform }));
  }
  const pattern = fx.at('parts/*.tif');
  for (const raster of [mosaic(parts), mosaic(parts.map(pathToFileURL)), mosaic(pattern), pattern, { locations: parts }]) {
    assert.deepEqual(await zonalStats(fx.zonesFc, raster, stats, { crs: CRS }), whole);
  }
  const both = await zonalStats(fx.zonesFc, { parts, whole: fx.valTif }, 'sum', { crs: CRS });
  assert.deepEqual(both.map(row => row.parts_sum), whole.map(row => row.sum));
  assert.deepEqual(both.map(row => row.whole_sum), whole.map(row => row.sum));
  await assert.rejects(zonalStats(fx.zonesFc, fx.at('none/*.tif')), /no file matches/);
});

withFixture('zones can have many forms', async fx => {
  const options = { crs: CRS, output: 'columns' }, { features } = fx.zonesFc;
  const sums = async (zones, more) => [...(await zonalStats(zones, fx.valTif, 'sum', { ...options, ...more })).columns.sum];
  const expected = await sums(fx.zonesFc);
  const outlines = features.map(feature => feature.geometry);
  assert.deepEqual(await sums(outlines), expected);
  assert.deepEqual(await sums(new Set(outlines)), expected);
  assert.deepEqual(await sums(pathToFileURL(fx.zonesGeoJson)), expected);
  assert.deepEqual(await sums(outlines[0]), expected.slice(0, 1));
  assert.deepEqual(await sums(features[1]), expected.slice(1, 2));
  assert.deepEqual(await sums({ type: 'MultiPolygon', coordinates: outlines.slice(0, 2).map(zone => zone.coordinates) }),
    [expected[0] + expected[1]]);
  assert.deepEqual(await sums([null, { type: 'Feature', geometry: null }, outlines[0]]), [0, 0, expected[0]]);
  const wkb = rectWkb(500000, 5999960, 500040, 6000000);
  assert.deepEqual(await sums(wkb), expected.slice(0, 1));
  assert.deepEqual(await sums([{ type: 'WKB', base64: Buffer.from(wkb).toString('base64') }, outlines[1]]), expected.slice(0, 2));
  fs.writeFileSync(fx.at('zone.wkb'), wkb);
  assert.deepEqual(await sums(fx.at('zone.wkb')), expected.slice(0, 1));
  assert.deepEqual(await sums([]), []);
  // Old files have a code, and all of them know better than the caller.
  for (const named of [{ type: 'EPSG', properties: { code: 32631 } }, { type: 'name', properties: { name: 'urn:ogc:def:crs:EPSG::32631' } }]) {
    assert.deepEqual(await sums({ ...fx.zonesFc, crs: named }, { crs: undefined }), expected);
    await assert.rejects(sums({ ...fx.zonesFc, crs: named }, { crs: 'EPSG:4326' }), /and not in EPSG:4326/);
  }
  // PostGIS writes it into each geometry.
  const named = name => ({ type: 'name', properties: { name } });
  const zones = (...all) => ({
    type: 'FeatureCollection',
    features: all.map((crs, i) => ({ type: 'Feature', geometry: { ...outlines[i], ...(crs && { crs: named(crs) }) } })),
  });
  const [utm, other] = ['urn:ogc:def:crs:EPSG::32631', 'EPSG:32632'];
  const file = content => {
    fs.writeFileSync(fx.at('named.geojson'), JSON.stringify(content));
    return fx.at('named.geojson');
  };
  for (const kind of [content => content, file]) {
    assert.deepEqual(await sums(kind(zones(utm, CRS)), { crs: undefined }), expected.slice(0, 2));
    assert.deepEqual(await sums(kind({ ...zones(utm, CRS), crs: named(other) })), expected.slice(0, 2));
    assert.deepEqual(await sums(kind({ ...zones(null, CRS), crs: CRS })), expected.slice(0, 2));
    await assert.rejects(sums(kind(zones(CRS, null))), /zone 0 is in EPSG:32631, but zone 1 names no CRS$/);
    await assert.rejects(sums(kind(zones(CRS, other))), /zone 0 is in EPSG:32631, but zone 1 is in EPSG:32632$/);
    await assert.rejects(sums(kind(zones(utm)), { crs: 'EPSG:4326' }), /and not in EPSG:4326/);
    const link = { type: 'link', properties: { href: 'there' } };
    assert.deepEqual(await sums(kind({ ...zones(null), crs: link }), { crs: undefined }), expected.slice(0, 1));
    assert.deepEqual(fx.warnings.splice(0), [`the zones name a CRS that is not known: ${JSON.stringify(link)}`]);
  }
  // The engine explains what is wrong.
  await assert.rejects(sums([{ type: 'Point', coordinates: [1, 2] }]), /a Point has no area/);
  await assert.rejects(sums([{ type: 'Polygon', coordinates: [[[0, 0], [1, 'x'], [1, 1], [0, 0]]] }]), /nonfinite coordinate/);
  await assert.rejects(sums(fx.at('zones.gpkg')), /cannot read zones/);
});

/** A shapefile with one ring for each zone. */
function toShapefile(rings) {
  const records = rings.map((ring, i) => {
    const record = Buffer.alloc(56 + 16 * ring.length);
    record.writeInt32BE(i + 1, 0);
    record.writeInt32BE((record.length - 8) / 2, 4);
    record.writeInt32LE(5, 8);
    // Between them is a box around the zone, which nobody needs.
    record.writeInt32LE(1, 44);
    record.writeInt32LE(ring.length, 48);
    ring.flat().forEach((value, k) => record.writeDoubleLE(value, 56 + 8 * k));
    return record;
  });
  const header = Buffer.alloc(100);
  header.writeInt32BE(9994, 0);
  header.writeInt32LE(1000, 28);
  header.writeInt32LE(5, 32);
  return Buffer.concat([header, ...records]);
}

/** A ZIP file with these files. */
function toZip(files) {
  let size = 0;
  const members = Object.entries(files).map(([name, content]) => {
    const packed = deflateRawSync(content), common = Buffer.alloc(26), end = Buffer.alloc(14);
    common.writeUInt16LE(20, 0);
    common.writeUInt16LE(8, 4);
    // The same checksum is at the end of a gzip file.
    gzipSync(content).subarray(-8, -4).copy(common, 10);
    common.writeUInt32LE(packed.length, 14);
    common.writeUInt32LE(content.length, 18);
    common.writeUInt16LE(name.length, 22);
    end.writeUInt32LE(size, 10);
    const parts = [Buffer.from('PK\x03\x04'), common, Buffer.from(name), packed];
    const entry = [Buffer.from('PK\x01\x02'), Buffer.from([20, 0]), common, end, Buffer.from(name)];
    size += Buffer.concat(parts).length;
    return { parts, entry: Buffer.concat(entry) };
  });
  const list = Buffer.concat(members.map(member => member.entry)), end = Buffer.alloc(18);
  end.writeUInt16LE(members.length, 4);
  end.writeUInt16LE(members.length, 6);
  end.writeUInt32LE(list.length, 8);
  end.writeUInt32LE(size, 12);
  return Buffer.concat([...members.flatMap(member => member.parts), list, Buffer.from('PK\x05\x06'), end]);
}

withFixture('zones can be in the files of other programs', async fx => {
  const rings = fx.zonesFc.features.map(feature => feature.geometry.coordinates[0]);
  const options = { crs: CRS, output: 'columns' };
  const sums = async (name, more) => [...(await zonalStats(fx.at(name), fx.valTif, 'sum', { ...options, ...more })).columns.sum];
  const expected = [...(await zonalStats(fx.zonesFc, fx.valTif, 'sum', options)).columns.sum];
  fs.writeFileSync(fx.at('zones.shp'), toShapefile(rings));
  assert.deepEqual(await sums('zones.shp'), expected);
  const { features } = await zonalStats(fx.at('zones.shp'), fx.valTif, 'sum', { ...options, output: 'geojson' });
  assert.deepEqual(features.map(feature => feature.properties.sum), expected);
  assert.deepEqual(new Set(features[0].geometry.coordinates[0].map(String)), new Set(rings[0].map(String)));

  const files = { 'data/zones.shp': toShapefile(rings), 'data/one.shp': toShapefile(rings.slice(1, 2)), 'notes.txt': Buffer.from('a') };
  fs.writeFileSync(fx.at('zones.zip'), toZip(files));
  assert.deepEqual(await sums('zones.zip', { layer: 'zones' }), expected);
  assert.deepEqual(await sums('zones.zip', { layer: 'one' }), expected.slice(1, 2));
  assert.deepEqual(fx.warnings, []);
  assert.deepEqual(await sums('zones.zip'), expected);
  await new Promise(setImmediate);
  assert.deepEqual(fx.warnings.splice(0), ['the zones are those of the first layer, zones. `layer` can choose another one: one']);
  await assert.rejects(sums('zones.zip', { layer: 'two' }), /there is no layer two; there are zones, one/);
  await assert.rejects(zonalStats(fx.zonesFc, fx.valTif, 'sum', { layer: 'one' }), /layer needs the path of a file with zones/);

  fs.writeFileSync(fx.at('zones.geojson.gz'), gzipSync(JSON.stringify(fx.zonesFc)));
  assert.deepEqual(await sums('zones.geojson.gz'), expected);
});

withFixture('zones can be in Parquet files', async fx => {
  // Written by pyarrow and DuckDB.
  for (const name of ['zones.parquet', 'newer.parquet']) {
    const place = new URL(`../../tests/support/${name}`, import.meta.url);
    const rows = await zonalStats(place, fx.valTif, 'count max', { include: true });
    assert.deepEqual(rows, [
      {
        id: 7, name: 'a, b', names: { primary: 'x', rank: 1 }, tags: ['u', null, 'v'], real: 0.1, single: 0.1, price: 1.5,
        is_new: true, day: '2024-02-29', time: '2024-02-29T01:02:03Z', count: 15, max: 34,
      },
      {
        id: 8, name: null, names: null, tags: [], real: null, single: 1e10, price: null, is_new: null, day: null, time: null,
        count: 0, max: null,
      },
      {
        id: -9, name: 'Zürich', names: { primary: null, rank: 3 }, tags: null, real: 2.5, single: null, price: -0.05,
        is_new: false, day: '1969-12-31', time: '1969-12-31T23:59:59.500Z', count: 17, max: 71,
      },
    ]);
    fs.writeFileSync(fx.at('packed.zip'), toZip({ 'data/zones.parquet': fs.readFileSync(place) }));
    for (const zones of [place, fx.at('packed.zip')]) {
      assert.deepEqual(await zonalStats(zones, fx.valTif, 'max', { include: ['names.rank'] }),
        [{ 'names.rank': 1, max: 34 }, { 'names.rank': null, max: null }, { 'names.rank': 3, max: 71 }]);
      await assert.rejects(zonalStats(zones, fx.valTif, 'max', { include: 'names.other' }), /no column names.other; there are id, name/);
      await assert.rejects(zonalStats(zones, fx.valTif, 'max', { crs: 'EPSG:4326' }), /and not in EPSG:4326/);
    }
    const { features } = await zonalStats(place, fx.valTif, 'max', { output: 'geojson' });
    assert.deepEqual(features.map(feature => feature.geometry?.type), ['Polygon', undefined, 'MultiPolygon']);
  }
});

withFixture('zones are only moved to another CRS if that is asked for', async fx => {
  const zone = { type: 'Polygon', coordinates: [[[3, 54.1], [3.001, 54.1], [3.001, 54.2], [3, 54.2], [3, 54.1]]] };
  await assert.rejects(zonalStats(zone, fx.valTif, 'mean', { crs: 'EPSG:4326' }), /pass `reproject`/);
  const [row] = await zonalStats(zone, fx.valTif, 'count mean', { crs: 'EPSG:4326', reproject: true });
  assert.ok(row.count > 0 && row.mean > 0);
});

withFixture('results are written to files in all formats', async fx => {
  const zones = structuredClone(fx.zonesFc);
  Object.assign(zones.features[0].properties, { name: 'a "b", c\nd', code: { deep: [1, null] } });
  Object.assign(zones.features[1].properties, { name: null, code: false });
  const options = { crs: CRS, include: true };
  const expected = await zonalStats(zones, fx.valTif, 'count mean', options);
  const read = async (name, more) => {
    assert.equal(await zonalStats(zones, fx.valTif, 'count mean', { ...options, ...more, output: fx.at(name) }), fx.at(name));
    return fs.readFileSync(fx.at(name), 'utf8');
  };
  const csv = await read('out.csv');
  assert.equal(csv, 'name,code,count,mean\n'
    + `"a ""b"", c\nd","{""deep"":[1,null]}",15,${expected[0].mean}\n,false,16,${expected[1].mean}\noutside,30,0,\n`);
  assert.deepEqual(JSON.parse(await read('out.json')), expected);
  for (const name of ['out.jsonl', 'out.ndjson']) {
    assert.deepEqual((await read(name)).trimEnd().split('\n').map(line => JSON.parse(line)), expected);
  }
  const collection = JSON.parse(await read('out.geojson'));
  assert.deepEqual(collection, await zonalStats(zones, fx.valTif, 'count mean', { ...options, output: 'geojson' }));
  assert.deepEqual(collection.features.map(feature => feature.properties), expected);
  assert.deepEqual(collection.features.map(feature => feature.geometry), zones.features.map(feature => feature.geometry));
  assert.equal(collection.crs.properties.name, 'urn:ogc:def:crs:EPSG::32631');
  const url = pathToFileURL(fx.at('url.csv'));
  assert.equal(await zonalStats(zones, fx.valTif, 'max', { crs: CRS, output: url }), fx.at('url.csv'));
  // A line for each zone, even if nothing is in it.
  assert.equal(fs.readFileSync(url, 'utf8'), 'max\n34\n99\n""\n');
  assert.equal(await zonalStats([], fx.valTif, 'max', { output: fx.at('none.csv') }), fx.at('none.csv'));
  assert.equal(fs.readFileSync(fx.at('none.csv'), 'utf8'), 'max\n');
  await assert.rejects(zonalStats(zones, fx.valTif, 'max', { output: 'out.xlsx' }), /unknown output "out.xlsx"/);
  await assert.rejects(zonalStats(zones, fx.valTif, 'max', { output: fx.at('none/out.csv') }), /there is no folder/);
  const wkb = rectWkb(500000, 5999960, 500040, 6000000);
  await assert.rejects(zonalStats([wkb], fx.valTif, 'max', { output: 'geojson' }), /have to be GeoJSON/);
});

withFixture('weights in typed arrays can leave out what the raster says', async fx => {
  const options = { crs: CRS, weightsBand: 1 };
  const expected = await zonalStats(fx.zonesFc, fx.combinedTif, 'weighted_mean', { crs: CRS, bands: 1, weights: 2 });
  const heavy = { bands: [{ values: fx.wts }] };
  assert.deepEqual(await zonalStats(fx.zonesFc, fx.valTif, 'weighted_mean', { ...options, weights: heavy }), expected);
  // Pixels twice as large, with weights 1 to 25.
  const coarse = { width: 5, height: 5, transform: [500000, 20, 0, 6000000, 0, -20],
    bands: [{ values: Float64Array.from({ length: 25 }, (_, i) => i + 1) }] };
  const [row] = await zonalStats(fx.zonesFc, fx.valTif, 'weighted_mean', { ...options, weights: coarse });
  let sum = 0, total = 0;
  for (let i = 1; i < 16; i++) {
    const [x, y] = [i % 4, Math.floor(i / 4)], weight = Math.floor(y / 2) * 5 + Math.floor(x / 2) + 1;
    sum += weight * fx.vals[y * 10 + x];
    total += weight;
  }
  assert.ok(Math.abs(row.weighted_mean - sum / total) < 1e-12);
});

withFixture('mistakes are explained', async fx => {
  const run = (options, stats = 'mean', raster = fx.valTif) => zonalStats(fx.zonesFc, raster, stats, { crs: CRS, ...options });
  await assert.rejects(run({ band: 1 }), { name: 'TypeError', message: 'zonalStats has no option band' });
  await assert.rejects(run({}, 'meen'), { code: 'INVALID_REQUEST', message: /unknown statistic "meen"/ });
  await assert.rejects(run({ bands: 2 }), { code: 'INVALID_REQUEST', message: /there is no band 2; the raster has 1 band/ });
  await assert.rejects(run({ include: 'nam' }), /no column nam; there are name, code/);
  await assert.rejects(run({ weights: 'aera' }), /weights are the number of a band/);
  await assert.rejects(run({ weightsBand: 1 }), /weightsBand is for weights from another raster/);
  await assert.rejects(run({ nodata: '0' }), /nodata cannot be "0"/);
  await assert.rejects(run({ weights: fx.at('none.tif') }), /the weights raster: cannot open/);
  await assert.rejects(run({}, 'mean', fx.at('none.tif')), /^RasterEngineError: cannot open/);
  await assert.rejects(run({}, 'mean', [fx.valTif, fx.at('none.tif')]), /raster none: cannot open/);
  await assert.rejects(run({}, 'mean', []), /there are no rasters/);
  await assert.rejects(run({}, 'mean', [5]), /a raster cannot be 5/);
  await assert.rejects(zonalStats(fx.valTif, fx.zonesFc), /the zones come first/);
});

withFixture('the caller hears what may be wrong', async fx => {
  assert.equal((await zonalStats(fx.zonesFc, fx.valTif, 'max', { crs: CRS, weights: 'area' }))[0].max, 34);
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(fx.warnings.splice(0), ['no statistic uses the weights, as weighted_mean does']);
});

withFixture('many calls can run at the same time, and be cancelled', async fx => {
  const run = options => zonalStats(fx.zonesFc, fx.valTif, 'sum', { crs: CRS, ...options });
  const expected = await run();
  const all = await Promise.all(Array.from({ length: 12 }, () => run()));
  for (const one of all) assert.deepEqual(one, expected);

  // A raster of which a query takes a while.
  const side = 3000, values = Float64Array.from({ length: side * side }, (_, i) => (i * 7919) % 100003);
  const large = { width: side, height: side, transform: [500000, 1, 0, 6000000, 0, -1], crs: CRS, bands: [{ values }] };
  const zones = Array.from({ length: 60 }, (_, i) => rectGeoJson(500000.5, 5997000.5, 502999.5 - i, 5999999.5));
  const engine = new RasterEngine();
  try {
    const source = await engine.infuseBuffer(large);
    for (const delay of [0, 5, 20, 60]) {
      const signal = AbortSignal.timeout(delay);
      await assert.rejects(source.zonalStats(zones, 'median std', { signal, threads: 1 }), { code: 'ABORTED' });
      // The session is free again, and the raster is still open.
      assert.deepEqual(await engine.zonalStats(fx.zonesFc, fx.valTif, 'sum', { crs: CRS }), expected);
    }
    assert.equal((await engine.stats()).registered_sources, 1);
  } finally {
    await engine.close();
  }
});

withFixture('zones in files are read by the engine', async fx => {
  const zones = structuredClone(fx.zonesFc);
  Object.assign(zones.features[0].properties, { name: 'é', code: { deep: [1, null] }, big: 0.1 + 0.2 });
  Object.assign(zones.features[1], { properties: null });
  zones.features.push({ type: 'Feature', geometry: null, properties: { name: 'nowhere' } });
  const file = fx.at('some.geojson');
  fs.writeFileSync(file, JSON.stringify(zones));
  const measure = (input, more) => zonalStats(input, fx.valTif, 'count mean', { crs: CRS, include: true, ...more });
  for (const output of ['records', 'columns', 'geojson']) {
    for (const include of [true, ['code', 'name'], 'big', undefined]) {
      assert.deepEqual(await measure(file, { output, include }), await measure(zones, { output, include }));
    }
  }
  assert.deepEqual(await measure(file, { invalid: 'null', output: 'geojson' }), await measure(zones, { output: 'geojson' }));
  // WKB has no text for the output, so the engine writes it.
  fs.writeFileSync(fx.at('zone.wkb'), rectWkb(500000, 5999960, 500040, 6000000));
  const { features: [zone] } = await measure(fx.at('zone.wkb'), { output: 'geojson' });
  assert.equal(zone.geometry.type, 'Polygon');
  assert.deepEqual(await measure(zone.geometry), await measure(fx.at('zone.wkb')));
  fs.writeFileSync(file, '[]');
  assert.deepEqual(await measure(file), []);
  assert.deepEqual((await measure(file, { output: 'geojson' })).features, []);

  await assert.rejects(measure(fx.zonesGeoJson, { include: ['name', 'q'] }), { code: 'INVALID_REQUEST', message: /no column q; there are name/ });
  await assert.rejects(measure(fx.at('none.geojson')), /cannot read zones from .*none.geojson: /);
  fs.writeFileSync(file, '{"type": "FeatureCollection", "features": [{"type": ');
  await assert.rejects(measure(file), /cannot read zones from .*some.geojson: EOF while parsing/);
  await assert.rejects(measure(fx.zonesGeoJson, { signal: AbortSignal.abort() }), /cancelled/);
});

/** The address of a server with the files of a test. It keeps the requests that it gets. */
async function serve(fx, t, requests = []) {
  const server = http.createServer((request, response) => {
    requests.push(request);
    const file = fs.readFileSync(fx.at(path.basename(request.url)));
    const [, from, to] = /bytes=(\d+)-(\d*)/.exec(request.headers.range ?? '') ?? [];
    const last = Math.min(file.length - 1, to ? Number(to) : Infinity);
    const headers = { ETag: '"1"', 'Accept-Ranges': 'bytes' };
    if (from) headers['Content-Range'] = `bytes ${from}-${last}/${file.length}`;
    const part = from ? file.subarray(Number(from), last + 1) : file;
    response.writeHead(from ? 206 : 200, { ...headers, 'Content-Length': part.length });
    response.end(request.method === 'HEAD' ? undefined : part);
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => server.close());
  return `http://127.0.0.1:${server.address().port}`;
}

withFixture('zones and rasters can be on a server', async (fx, t) => {
  const base = await serve(fx, t);
  const remote = name => ({ location: `${base}/${name}`, http: { allow_http: true } });
  const options = { crs: CRS, weightsBand: 2 };
  const expected = await zonalStats(fx.zonesFc, fx.valTif, 'sum weighted_mean', { ...options, weights: fx.wtTif });
  for (const zones of [fx.zonesFc, `${base}/${path.basename(fx.zonesGeoJson)}`, new URL(path.basename(fx.zonesGeoJson), base)]) {
    const found = await zonalStats(zones, remote('values.tif'), 'sum weighted_mean', { ...options, weights: remote('weights.tif') });
    assert.deepEqual(found, expected);
  }
});

withFixture('zones and rasters can be in buckets', async (fx, t) => {
  const requests = [], base = await serve(fx, t, requests);
  const settings = {
    AWS_ENDPOINT_URL_S3: base,
    AWS_REGION: 'some-region-1',
    AWS_ACCESS_KEY_ID: 'SOMEBODY',
    AWS_SECRET_ACCESS_KEY: 'secret',
  };
  const own = Object.keys(process.env).filter(name => name.startsWith('AWS_'));
  const before = Object.fromEntries(own.map(name => [name, process.env[name]]));
  t.after(() => {
    for (const name of Object.keys(settings)) delete process.env[name];
    Object.assign(process.env, before);
  });
  for (const name of own) delete process.env[name];
  Object.assign(process.env, settings);
  const expected = await zonalStats(fx.zonesFc, fx.valTif, 'sum', { crs: CRS });
  const zones = `s3://my-bucket/${path.basename(fx.zonesGeoJson)}`;
  assert.deepEqual(await zonalStats(zones, 's3://my-bucket/some folder/values.tif', 'sum', { crs: CRS }), expected);
  assert(requests.some(({ url }) => url === '/my-bucket/some%20folder/values.tif'));
  for (const { headers } of requests) {
    assert.match(headers.authorization, /Credential=SOMEBODY\/\d{8}\/some-region-1\/s3\/aws4_request, SignedHeaders=host;/);
  }
});

withFixture('features with undefined or null geometry count as empty zones', async (fx) => {
  const zones = [
    fx.zonesFc.features[0],
    { type: 'Feature', properties: { name: 'undef' }, geometry: undefined },
    { type: 'Feature', properties: { name: 'nil' }, geometry: null },
    null,
    undefined,
  ];
  const rows = await zonalStats(zones, fx.valTif, ['count'], { crs: CRS, include: ['name'] });
  assert.deepEqual(rows, [
    { name: 'box_a', count: 15 },
    { name: 'undef', count: 0 },
    { name: 'nil', count: 0 },
    { name: null, count: 0 },
    { name: null, count: 0 },
  ]);
});

withFixture('prepareZones builds reusable ZonalPlan with bit-exact parity, disk save/load, and fail-closed grid checks', async (fx) => {
  const { prepareZones, loadZonesPlan } = await import('./index.mjs');
  const plan = await prepareZones(fx.zonesFc, fx.valTif, { crs: CRS, include: ['name'], tileSize: [4, 4] });
  try {
    assert.equal(plan.rows, fx.zonesFc.features.length);
    assert(plan.retainedBytes > 0);
    const stats = ['count', 'sum', 'mean', 'min', 'max', 'median'];
    const expected = await zonalStats(fx.zonesFc, fx.valTif, stats, { crs: CRS, include: ['name'] });
    const got1 = await plan.zonalStats(fx.valTif, stats, { threads: 1 });
    const got2 = await plan.zonalStats(fx.valTif, stats, { threads: 2 });
    const gotDirect = await plan.engine.zonalStats(plan, fx.valTif, stats, { threads: 1 });
    assert.deepEqual(got1, expected);
    assert.deepEqual(got2, expected);
    assert.deepEqual(gotDirect, expected);

    // Save and reload SKZP plan from disk — included columns must round-trip natively.
    const planFile = path.join(fx.dir, 'stencil.skzp');
    const saved = await plan.save(planFile);
    assert(saved.bytes > 40);
    const reloaded = await loadZonesPlan(planFile);
    try {
      assert.deepEqual(reloaded.includedColumns, ['name']);
      const fromDisk = await reloaded.zonalStats(fx.valTif, stats);
      assert.deepEqual(fromDisk, expected);
    } finally {
      await reloaded.close();
    }

    // Swapping IDs on identical geometries must produce distinct SKZP files and preserved IDs.
    const swappedFc = structuredClone(fx.zonesFc);
    [swappedFc.features[0].properties.name, swappedFc.features[1].properties.name] = [
      swappedFc.features[1].properties.name,
      swappedFc.features[0].properties.name,
    ];
    const swappedPlan = await prepareZones(swappedFc, fx.valTif, { crs: CRS, include: ['name'], tileSize: [4, 4] });
    try {
      const swappedFile = path.join(fx.dir, 'swapped.skzp');
      const savedSwapped = await swappedPlan.save(swappedFile);
      assert.notEqual(savedSwapped.blake3, saved.blake3);
      const reloadedSwapped = await loadZonesPlan(swappedFile);
      try {
        const expectedSwapped = await zonalStats(swappedFc, fx.valTif, stats, { crs: CRS, include: ['name'] });
        assert.deepEqual(await reloadedSwapped.zonalStats(fx.valTif, stats), expectedSwapped);
      } finally {
        await reloadedSwapped.close();
      }
    } finally {
      await swappedPlan.close();
    }

    // maxBytes cap fails closed on both prepareZones and loadZonesPlan.
    await assert.rejects(
      prepareZones(fx.zonesFc, fx.valTif, { crs: CRS, include: ['name'], maxBytes: 1 }),
      /memory budget/i,
    );
    await assert.rejects(
      loadZonesPlan(planFile, { maxBytes: 1 }),
      /memory budget/i,
    );

    // Shifted grid must fail closed
    const shifted = path.join(fx.dir, 'shifted.tif');
    writeGeoTiff(shifted, {
      width: 10, height: 10,
      bands: [new Float32Array(100).fill(1)],
      transform: [500000.5, 10, 0, 5000100, 0, -10],
      epsg: 32631,
    });
    await assert.rejects(
      plan.zonalStats(shifted, ['sum']),
      /match prepared zones/i,
    );
  } finally {
    await plan.close();
  }
  await assert.rejects(plan.zonalStats(fx.valTif, ['sum']), /closed/i);
});

withFixture('SKZP v2 and GeoJSON preserve wide 64-bit signed/unsigned integer IDs as BigInt without collisions', async (fx) => {
  const { prepareZones, loadZonesPlan } = await import('./index.mjs');
  const wideKeys = [
    9007199254740992n,
    9007199254740993n,
    9223372036854775809n,
    9223372036854775810n,
    -9223372036854775808n,
    18446744073709551615n,
  ];
  const safeKeys = [-9007199254740991, -1, 0, 1, 42, 9007199254740991];
  const features = wideKeys.map((key, i) => {
    const x = 500000 + i * 10;
    const y = 6000000;
    return {
      type: 'Feature',
      properties: {
        key,
        safe: safeKeys[i],
        meta: i % 2 === 0 ? { nestedId: key, ok: i } : [key, safeKeys[i]],
      },
      geometry: {
        type: 'Polygon',
        coordinates: [[[x, y - 10], [x + 10, y - 10], [x + 10, y], [x, y], [x, y - 10]]],
      },
    };
  });
  const fc = { type: 'FeatureCollection', features };

  const plan = await prepareZones(fc, fx.valTif, { crs: CRS, include: ['key', 'safe', 'meta'], threads: 1 });
  const skzpA = path.join(fx.dir, 'wide_a.skzp');
  const skzpB = path.join(fx.dir, 'wide_b.skzp');
  try {
    await plan.save(skzpA);
  } finally {
    await plan.close();
  }

  const loaded = await loadZonesPlan(skzpA, { maxBytes: 33554432 });
  try {
    const rows = await loaded.zonalStats(fx.valTif, ['sum', 'count'], { threads: 1 });
    const cols = await loaded.zonalStats(fx.valTif, ['sum', 'count'], { output: 'columns', threads: 1 });

    // All 6 wide keys stay exact BigInts and remain 6 unique values in JS Sets/Maps.
    assert.equal(new Set(rows.map((r) => r.key)).size, 6);
    assert.deepEqual(rows.map((r) => r.key), wideKeys);
    assert.deepEqual(cols.columns.key, wideKeys);
    for (const r of rows) {
      assert.equal(typeof r.key, 'bigint');
      assert.equal(typeof r.safe, 'number');
      assert.equal(Number.isSafeInteger(r.safe), true);
    }
    assert.deepEqual(rows.map((r) => r.safe), safeKeys);
    assert.equal(rows[0].meta.nestedId, 9007199254740992n);
    assert.equal(rows[1].meta[0], 9007199254740993n);
    assert.equal(rows[5].meta[0], 18446744073709551615n);

    // Re-saving from Node reproduces byte-identical SKZP v2 file.
    await loaded.save(skzpB);
    assert.equal(Buffer.compare(fs.readFileSync(skzpA), fs.readFileSync(skzpB)), 0);

    // File outputs (.json, .jsonl, .csv) emit exact unrounded integer digits without throwing.
    const jsonOut = path.join(fx.dir, 'wide.json');
    const csvOut = path.join(fx.dir, 'wide.csv');
    await loaded.zonalStats(fx.valTif, ['sum'], { output: jsonOut });
    await loaded.zonalStats(fx.valTif, ['sum'], { output: csvOut });
    const jsonText = fs.readFileSync(jsonOut, 'utf8');
    const csvText = fs.readFileSync(csvOut, 'utf8');
    for (const k of wideKeys) {
      assert.ok(jsonText.includes(String(k)), `missing exact key ${k} in JSON output`);
      assert.ok(csvText.includes(String(k)), `missing exact key ${k} in CSV output`);
    }
  } finally {
    await loaded.close();
  }

  // GeoJSON file read via native re_read_zones preserves all 6 wide 64-bit integers as BigInt too.
  const gjPath = path.join(fx.dir, 'wide.geojson');
  const gjText = `{"type":"FeatureCollection","features":[${features.map((f, i) => `{"type":"Feature","properties":{"key":${wideKeys[i]},"safe":${safeKeys[i]}},"geometry":${JSON.stringify(f.geometry)}}`).join(',')}]}`;
  fs.writeFileSync(gjPath, gjText);
  const fromFile = await zonalStats(gjPath, fx.valTif, ['sum'], { crs: CRS, include: ['key', 'safe'], threads: 1 });
  assert.equal(new Set(fromFile.map((r) => r.key)).size, 6);
  assert.deepEqual(fromFile.map((r) => r.key), wideKeys);
  assert.deepEqual(fromFile.map((r) => r.safe), safeKeys);

  // Out-of-64-bit-range BigInt is refused explicitly with RangeError.
  for (const bad of [18446744073709551616n, -9223372036854775809n]) {
    const badFc = {
      type: 'FeatureCollection',
      features: [{
        type: 'Feature',
        properties: { key: bad },
        geometry: features[0].geometry,
      }],
    };
    await assert.rejects(
      prepareZones(badFc, fx.valTif, { crs: CRS, include: ['key'] }),
      RangeError,
    );
  }
});

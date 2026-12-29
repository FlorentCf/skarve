import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { RasterEngine, zonalStats } from './index.mjs';

function writeGeoTiff(filePath, { width, height, bands, transform, epsg = 3857, nodata = -9999 }) {
  const numBands = bands.length;
  const pixelBytes = width * height * numBands * 4;
  const pixels = Buffer.alloc(pixelBytes);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      for (let b = 0; b < numBands; b++) {
        const off = ((y * width + x) * numBands + b) * 4;
        pixels.writeFloatLE(bands[b][y * width + x], off);
      }
    }
  }

  const scaleX = Math.abs(transform[1]);
  const scaleY = Math.abs(transform[5]);
  const tiepoint = new Float64Array([0, 0, 0, transform[0], transform[3], 0]);
  const pixelScale = new Float64Array([scaleX, scaleY, 0]);
  const modelType = epsg === 4326 ? 2 : 1;
  const crsKey = epsg === 4326 ? 2048 : 3072;
  const geoKeys = new Uint16Array([
    1, 1, 0, 3,
    1024, 0, 1, modelType,
    1025, 0, 1, 1,
    crsKey, 0, 1, epsg,
  ]);
  const nodataBuf = Buffer.from(`${nodata}\0`, 'ascii');
  const bpsBuf = Buffer.alloc(numBands * 2);
  const sfBuf = Buffer.alloc(numBands * 2);
  for (let i = 0; i < numBands; i++) {
    bpsBuf.writeUInt16LE(32, i * 2);
    sfBuf.writeUInt16LE(3, i * 2);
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
    { tag: 259, type: 3, count: 1, val: 1 },
    { tag: 262, type: 3, count: 1, val: 1 },
    { tag: 273, type: 4, count: 1, val: pixelOffset },
    { tag: 277, type: 3, count: 1, val: numBands },
    { tag: 278, type: 4, count: 1, val: height },
    { tag: 279, type: 4, count: 1, val: pixelBytes },
    { tag: 284, type: 3, count: 1, val: 1 },
    { tag: 339, type: 3, count: numBands, val: sfOff ?? (numBands === 1 ? 3 : (3 | (3 << 16))) },
    { tag: 33550, type: 12, count: 3, val: scaleOff },
    { tag: 33922, type: 12, count: 6, val: tieOff },
    { tag: 34735, type: 3, count: geoKeys.length, val: gkOff },
    { tag: 42113, type: 2, count: nodataBuf.length, val: ndOff ?? nodataBuf.readUInt32LE(0) },
  ];
  entries.sort((a, b) => a.tag - b.tag);

  const totalSize = ifdOffset + 2 + entries.length * 12 + 4;
  const out = Buffer.alloc(totalSize);
  out.write('II', 0, 'ascii');
  out.writeUInt16LE(42, 2);
  out.writeUInt32LE(ifdOffset, 4);
  pixels.copy(out, pixelOffset);
  for (const { off, buf } of extraBlobs) buf.copy(out, off);
  out.writeUInt16LE(entries.length, ifdOffset);
  let pos = ifdOffset + 2;
  for (const e of entries) {
    out.writeUInt16LE(e.tag, pos);
    out.writeUInt16LE(e.type, pos + 2);
    out.writeUInt32LE(e.count, pos + 4);
    out.writeUInt32LE(e.val, pos + 8);
    pos += 12;
  }
  out.writeUInt32LE(0, pos);
  fs.writeFileSync(filePath, out);
}

async function startRangeServer(files) {
  let etag = '"node-etag-v1"';
  const requests = [];
  const server = http.createServer((req, res) => {
    const pathname = req.url.split('?')[0];
    const ifMatch = req.headers['if-match'] ?? null;
    const range = req.headers.range ?? null;
    requests.push({ method: req.method, pathname, range, ifMatch });
    const blob = files[pathname];
    if (!blob) {
      res.writeHead(404, { 'Content-Length': 0 });
      res.end();
      return;
    }
    if (ifMatch !== null && ifMatch !== etag) {
      res.writeHead(412, { 'Content-Length': 0 });
      res.end();
      return;
    }
    if (req.method === 'HEAD') {
      res.writeHead(200, {
        'Content-Length': blob.length,
        ETag: etag,
        'Accept-Ranges': 'bytes',
      });
      res.end();
      return;
    }
    const match = /^bytes=(\d+)-(\d+)$/.exec(range ?? '');
    assert.ok(match, `unexpected Range header: ${range}`);
    const start = Number(match[1]);
    const end = Math.min(Number(match[2]), blob.length - 1);
    const slice = blob.subarray(start, end + 1);
    res.writeHead(206, {
      'Content-Length': slice.length,
      'Content-Range': `bytes ${start}-${end}/${blob.length}`,
      ETag: etag,
      'Accept-Ranges': 'bytes',
    });
    res.end(slice);
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  return {
    port,
    drain() {
      return requests.splice(0, requests.length);
    },
    setEtag(next) {
      etag = next;
    },
    async close() {
      await new Promise(resolve => server.close(resolve));
    },
  };
}

test('SKHD v1 remote header cache enables 0-RTT open for GeoTIFF and SKV in Node', async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'skarve-node-skhd-'));
  const tifPath = path.join(dir, 'demo.tif');
  const skvPath = path.join(dir, 'demo.skv');
  const skhdPath = path.join(dir, 'demo.skhd');
  const w = 128, h = 128;
  const bands = [0, 1, 2].map(b => {
    const out = new Float32Array(w * h);
    for (let i = 0; i < w * h; i++) out[i] = ((i * 37 + b * 19) % 251) + 0.5;
    out[10 * w + 10] = -9999;
    return out;
  });
  writeGeoTiff(tifPath, { width: w, height: h, bands, transform: [0, 1, 0, h, 0, -1], epsg: 3857 });

  const prep = new RasterEngine();
  try {
    const localSrc = await prep.infuse(tifPath);
    await localSrc.compile(skvPath, { chunk_edge: 64, summaries: true });
    await localSrc.close();
  } finally {
    await prep.close();
  }

  const srv = await startRangeServer({
    '/demo.tif': fs.readFileSync(tifPath),
    '/demo.skv': fs.readFileSync(skvPath),
  });
  const poly = {
    type: 'Polygon',
    coordinates: [[[12.5, 12.5], [104.25, 12.5], [104.25, 98.75], [12.5, 98.75], [12.5, 12.5]]],
  };
  const outsidePoly = {
    type: 'Polygon',
    coordinates: [[[500, 500], [520, 500], [520, 520], [500, 520], [500, 500]]],
  };
  try {
    const urlA = `http://127.0.0.1:${srv.port}/demo.tif?sig_token=NODE-SECRET-A`;
    const urlB = `http://127.0.0.1:${srv.port}/demo.tif?sig_token=NODE-SECRET-B`;
    let headerBuf;
    let expected;
    let expectedZonal;

    const eng1 = new RasterEngine();
    try {
      const src = await eng1.infuse({ location: urlA, http: { allow_http: true, fused_open: true } });
      assert.ok(srv.drain().length >= 1);
      expected = await src.carve({ zone: poly, metrics: ['sum', 'support', 'mean', 'min', 'max', 'median'] });
      expectedZonal = await src.zonalStats([poly], ['sum', 'mean', 'median']);
      srv.drain();

      headerBuf = await src.exportHeader();
      assert.ok(Buffer.isBuffer(headerBuf));
      assert.equal(headerBuf.subarray(0, 4).toString('ascii'), 'SKHD');
      assert.ok(!headerBuf.includes(Buffer.from('NODE-SECRET-A')));

      const info = await src.exportHeader(skhdPath);
      assert.equal(info.format, 'geotiff');
      assert.deepEqual(fs.readFileSync(skhdPath), headerBuf);
      srv.drain();
      await src.close();
    } finally {
      await eng1.close();
    }

    // Reopen cold with Buffer + rotated presigned query token -> 0 HTTP requests on open!
    const eng2 = new RasterEngine();
    try {
      const cached = await eng2.infuse({
        location: urlB,
        http: { allow_http: true, header_cache: headerBuf },
      });
      assert.deepEqual(srv.drain(), [], 'cached open must make 0 HTTP requests');
      const actual = await cached.carve({ zone: poly, metrics: ['sum', 'support', 'mean', 'min', 'max', 'median'] });
      assert.deepEqual(actual.bands, expected.bands);
      const reqs = srv.drain();
      assert.ok(reqs.filter(r => r.method === 'GET').every(r => r.ifMatch === '"node-etag-v1"'));
      assert.ok(reqs.some(r => r.method === 'GET' && r.range === 'bytes=0-0'));
      await cached.close();
    } finally {
      await eng2.close();
    }

    // Direct zonalStats using camelCase headerCache file path on plain URL (uses HEAD verify).
    const urlPlain = `http://127.0.0.1:${srv.port}/demo.tif`;
    const actualZonal = await zonalStats(
      [poly],
      { location: urlPlain, http: { allow_http: true, headerCache: skhdPath } },
      ['sum', 'mean', 'median'],
      { crs: 'EPSG:3857' },
    );
    assert.deepEqual(actualZonal, expectedZonal);
    assert.equal(srv.drain().filter(r => r.method === 'HEAD').length, 1);

    // Remote SKV with directory cached in SKHD.
    const skvUrl = `http://127.0.0.1:${srv.port}/demo.skv`;
    let skvHeader;
    let expectedSkv;
    let baseSkvGets;
    const engSkv1 = new RasterEngine();
    try {
      const src = await engSkv1.infuse({
        location: skvUrl,
        format: 'skv',
        use_summaries: true,
        http: { allow_http: true, fused_open: true },
      });
      const openGets = srv.drain().filter(r => r.method === 'GET').length;
      expectedSkv = await src.carve({ zone: poly, metrics: ['sum', 'support', 'mean', 'min', 'max'] });
      const queryGets = srv.drain().filter(r => r.method === 'GET').length;
      baseSkvGets = openGets + queryGets;
      skvHeader = await src.exportHeader({ includeDirectory: true });
      assert.equal(skvHeader.subarray(0, 4).toString('ascii'), 'SKHD');
      srv.drain();
      await src.close();
    } finally {
      await engSkv1.close();
    }

    const engSkv2 = new RasterEngine();
    try {
      const cached = await engSkv2.infuse({
        location: `${skvUrl}?sig_token=ROTATED`,
        format: 'skv',
        use_summaries: true,
        http: { allow_http: true, headerCache: skvHeader },
      });
      assert.deepEqual(srv.drain(), []);
      const actualSkv = await cached.carve({ zone: poly, metrics: ['sum', 'support', 'mean', 'min', 'max'] });
      assert.deepEqual(actualSkv.bands, expectedSkv.bands);
      const reqs = srv.drain();
      const payloadGets = reqs.filter(r => r.method === 'GET' && r.range !== 'bytes=0-0');
      assert.ok(payloadGets.length < baseSkvGets);
      assert.ok(reqs.some(r => r.method === 'GET' && r.range === 'bytes=0-0'));
      await cached.close();
    } finally {
      await engSkv2.close();
    }

    // Opt-in assume_immutable skips trailing HEAD while keeping If-Match on every payload GET.
    const engImm = new RasterEngine();
    try {
      const imm = await engImm.infuse({
        location: urlPlain,
        http: { allow_http: true, header_cache: headerBuf, assume_immutable: true },
      });
      assert.deepEqual(srv.drain(), []);
      const immRes = await imm.carve({ zone: poly, metrics: ['sum', 'support', 'mean', 'min', 'max', 'median'] });
      assert.deepEqual(immRes.bands, expected.bands);
      const immReqs = srv.drain();
      assert.equal(immReqs.filter(r => r.method === 'HEAD').length, 0);
      assert.ok(immReqs.length > 0 && immReqs.every(r => r.method === 'GET' && r.ifMatch === '"node-etag-v1"'));
      await imm.close();
    } finally {
      await engImm.close();
    }
    const zonalImm = await zonalStats(
      [poly],
      { location: urlPlain, http: { allow_http: true, headerCache: headerBuf, assume_immutable: true } },
      ['sum', 'mean', 'median'],
      { crs: 'EPSG:3857' },
    );
    assert.deepEqual(zonalImm, expectedZonal);
    assert.equal(srv.drain().filter(r => r.method === 'HEAD').length, 0);

    // Fail-closed: tampered blob, wrong URL, weak+immutable, mutated ETag (empty & overlapping queries).
    const badBuf = Buffer.from(headerBuf);
    badBuf[badBuf.length - 1] ^= 0xff;
    const engBad = new RasterEngine();
    try {
      await assert.rejects(() => engBad.infuse({
        location: urlB,
        http: { allow_http: true, header_cache: badBuf },
      }));
      await assert.rejects(() => engBad.infuse({
        location: `http://127.0.0.1:${srv.port}/other.tif`,
        http: { allow_http: true, header_cache: headerBuf },
      }));
      await assert.rejects(() => engBad.infuse({
        location: urlPlain,
        http: { allow_http: true, header_cache: headerBuf, require_strong_etag: false, assume_immutable: true },
      }));
      srv.setEtag('"node-etag-v2"');
      const stale1 = await engBad.infuse({ location: urlB, http: { allow_http: true, header_cache: headerBuf } });
      await assert.rejects(() => stale1.carve({ zone: outsidePoly, metrics: ['sum'] }));
      await stale1.close();
      const stale2 = await engBad.infuse({ location: urlB, http: { allow_http: true, header_cache: headerBuf } });
      await assert.rejects(() => stale2.carve({ zone: poly, metrics: ['sum'] }));
      await stale2.close();
      const staleImm = await engBad.infuse({
        location: urlPlain,
        http: { allow_http: true, header_cache: headerBuf, assume_immutable: true },
      });
      await assert.rejects(() => staleImm.carve({ zone: poly, metrics: ['sum'] }));
      await staleImm.close();
    } finally {
      await engBad.close();
    }
  } finally {
    await srv.close();
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

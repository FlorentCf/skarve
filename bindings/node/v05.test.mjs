import test from 'node:test';
import assert from 'node:assert/strict';
import { Skarve } from './index.mjs';

const box = (x0, y0, x1, y1) => ({
  type: 'Polygon',
  coordinates: [[[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]],
});

test('v0.5.0 infuseBuffer, rotated affine pullback, distributed partials, and 5000-zone cleaveColumns', async () => {
  const sk = new Skarve();
  try {
    const width = 128, height = 128;
    const b0 = new Float32Array(width * height);
    const b1 = new Float64Array(width * height);
    const mask = new Uint8Array(width * height);
    for (let i = 0; i < width * height; i++) {
      b0[i] = ((i * 37) % 251) * 0.5 + 1.0;
      b1[i] = ((i * 17) % 97) + 0.25;
      mask[i] = i % 29 === 0 ? 0 : 255;
    }

    const src = await sk.infuseBuffer({
      width,
      height,
      transform: [1000, 2, 0, 5000, 0, -2],
      crs: 'EPSG:3857',
      bands: [
        { values: b0, mask, unit: 'm' },
        { values: b1, mask },
      ],
    });

    const zone = box(1011.25, 4765.5, 1235.75, 4989.25);
    const metrics = ['sum', 'support', 'mean', 'min', 'max', 'count', 'variance', 'stddev', 'median'];
    const direct = await src.carve({ zone, metrics });
    assert.equal(direct.bands.length, 2);
    assert.equal(direct.bands[0].unit, 'm');

    // Distributed partial Map-Reduce over 4 quadrant shard windows in shuffled arrival order
    const windows = [
      [0, 0, 64, 64],
      [64, 0, 64, 64],
      [0, 64, 64, 64],
      [64, 64, 64, 64],
    ];
    const partials = [];
    for (const w of windows) {
      partials.push(await src.carvePartial({ zone, metrics, shardWindow: w }));
    }
    const merged = await sk.mergePartials([partials[3], partials[0], partials[2], partials[1]]);
    const mergedFwd = await sk.mergePartials(partials);
    assert.deepEqual(merged.bands, mergedFwd.bands);
    for (let b = 0; b < 2; b++) {
      for (const k of ['fractional_sum', 'covered_cell_equivalents', 'coverage_weighted_mean', 'min', 'max', 'valid_cell_count', 'median']) {
        assert.equal(merged.bands[b][k], direct.bands[b][k]);
      }
      for (const mk of ['variance', 'stddev']) {
        assert.ok(Math.abs(merged.bands[b][mk] - direct.bands[b][mk]) <= 1e-13 * Math.max(Math.abs(direct.bands[b][mk]), 1));
      }
    }

    // A damaged partial must fail closed, and a missing one must show
    const bad = structuredClone(partials[0]);
    bad.blake3_checksum = '0'.repeat(64);
    await assert.rejects(sk.mergePartials([bad, partials[1]]), /integrity checksum/);
    assert.equal(merged.complete, true);
    assert.equal((await sk.mergePartials(partials.slice(1))).complete, false);

    // 5,000-zone cleaveColumns (> old 4,096 ceiling!)
    const zones = Array.from({ length: 5000 }, (_, i) => {
      const x0 = 1000 + (i % 100) * 2;
      const y0 = 4800 + Math.floor(i / 100) * 2;
      return { id: `z_${i}`, version: '1', geometry: box(x0, y0, x0 + 4, y0 + 4) };
    });
    const colRes = await sk.cleaveColumns({
      zones,
      slices: [{ id: 's0', source: src.id }],
      crs: 'EPSG:3857',
      bands: [0],
      metrics: ['sum', 'support', 'mean'],
    });
    assert.equal(colRes.rows, 5000);
    assert.equal(colRes.columns.zone_id.length, 5000);
    assert.equal(colRes.columns.zone_id[0], 'z_0');
    assert.equal(colRes.columns.zone_id[4999], 'z_4999');

    await src.close();

    // Rotated grid admission via infuseBuffer
    const angle = Math.PI / 6;
    const s = 4.0;
    const rotTransform = [1000, s * Math.cos(angle), s * Math.sin(angle), 2000, s * Math.sin(angle), -s * Math.cos(angle)];
    const constVals = new Float64Array(64 * 64).fill(5.0);
    await assert.rejects(
      sk.infuseBuffer({ width: 64, height: 64, transform: rotTransform, crs: 'EPSG:3857', bands: [{ values: constVals }] }),
      /rotated|north-up/
    );
    const rotSrc = await sk.infuseBuffer({
      width: 64,
      height: 64,
      transform: rotTransform,
      crs: 'EPSG:3857',
      bands: [{ values: constVals }],
      allowRotated: true,
    });
    const rotRes = await rotSrc.carve({ zone: box(1080, 1900, 1120, 1940), metrics: ['sum', 'support'] });
    assert.ok(Math.abs(rotRes.bands[0].covered_cell_equivalents - 100.0) < 1e-11);
    assert.ok(Math.abs(rotRes.bands[0].fractional_sum - 500.0) < 1e-10);
    await rotSrc.close();
  } finally {
    await sk.close();
  }
});

test('Node process exits cleanly after multi-threaded worker pool execution', async () => {
  const { spawnSync } = await import('node:child_process');
  const { fileURLToPath } = await import('node:url');
  const indexUrl = new URL('./index.mjs', import.meta.url).href;
  const script = `
    import { Skarve } from ${JSON.stringify(indexUrl)};
    const sk = new Skarve();
    const src = await sk.infuseBuffer({
      width: 64, height: 64, transform: [0, 1, 0, 64, 0, -1], crs: 'EPSG:3857',
      bands: [{ values: new Float32Array(64 * 64).fill(2.0) }],
    });
    const box = (x, y) => ({ type: 'Polygon', coordinates: [[[x, y], [x+2, y], [x+2, y+2], [x, y+2], [x, y]]] });
    const zones = Array.from({ length: 512 }, (_, i) => ({ id: 'z' + i, version: '1', geometry: box(i % 60, (i >> 6) * 4) }));
    const res = await sk.cleaveColumns({ zones, slices: [{ id: 's0', source: src.id }], crs: 'EPSG:3857', bands: [0], metrics: ['sum'] });
    if (res.rows !== 512) process.exit(2);
    await src.close();
    await sk.close();
  `;
  const cwd = fileURLToPath(new URL('.', import.meta.url));
  for (let attempt = 0; attempt < 5; attempt++) {
    const run = spawnSync(process.execPath, ['--input-type=module', '-e', script], {
      cwd,
      env: { ...process.env, SKARVE_THREADS: '4' },
      encoding: 'utf8',
    });
    assert.equal(run.status, 0, `attempt ${attempt} exited with status=${run.status} signal=${run.signal} stderr=${run.stderr}`);
  }
});


// Consume a Python-written snapshot, then re-export and query it with Node.
import fs from 'node:fs';
import {pathToFileURL} from 'node:url';

const cfg = JSON.parse(fs.readFileSync(0, 'utf8'));
const {RasterEngine, zonalStats} = await import(pathToFileURL(cfg.engine).href);
const eng = new RasterEngine();
const bytes = fs.readFileSync(cfg.src);
const damaged = Buffer.from(bytes);
damaged[damaged.length - 1] ^= 16;
const result = {runtime: process.version};

try {
  const withCache = extra => ({...cfg.spec, http: {...cfg.spec.http, ...extra}});
  for (const [label, opts] of Object.entries({
    corrupt: {headerCache: damaged},
    mixed: {headerCache: bytes, header_cache: bytes},
    weak: {headerCache: bytes, require_strong_etag: false},
  })) {
    try {
      const wrong = await eng.infuse(withCache(opts));
      result[label] = false;
      await wrong.close();
    } catch {
      result[label] = true;
    }
  }
  const src = await eng.infuse(withCache({headerCache: bytes}));
  try {
    await src.exportHeader(cfg.dst);
    const got = await src.carve({zone: cfg.zone, metrics: cfg.metrics});
    result.sums = got.bands.map(b => b.fractional_sum);
  } finally {
    await src.close();
  }
  const table = await zonalStats([cfg.zone], withCache({headerCache: cfg.src}), ['sum'], {crs:'EPSG:3857'});
  result.table = result.sums.map((_, i) => table[0]['band_' + (i + 1) + '_sum']);
} finally {
  await eng.close();
}
console.log(JSON.stringify(result));

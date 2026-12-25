import koffi from 'koffi';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { extname, basename } from 'node:path';
import { fileURLToPath } from 'node:url';

const RASTER_EXTS = new Set(['.tif', '.tiff', '.vrt', '.nc', '.skv', '.zarr', '.img', '.jp2', '.asc']);
const OUTPUTS = new Set(['records', 'columns', 'geojson']);
const FILE_OUTPUTS = new Set(['.csv', '.geojson', '.json']);
const DEFAULT_HTTP = {
  max_concurrency: 16,
  max_requests: 2 ** 32,
  max_download_bytes: 2 ** 50,
  max_range_bytes: 8 * 1024 * 1024,
  cache_bytes: 16 * 1024 * 1024,
  redirects: 5,
  require_strong_etag: false,
  fused_open: true,
};
const FIRST_BYTES = 65536;

let arrowTypes = null;
function getArrowTypes() {
  if (arrowTypes) return arrowTypes;
  const ArrowRelease = koffi.proto('void SkarveArrowRelease(void *ptr)');
  const ArrowSchema = koffi.struct('SkarveArrowSchema', {
    format: 'const char *',
    name: 'const char *',
    metadata: 'void *',
    flags: 'int64_t',
    n_children: 'int64_t',
    children: 'void **',
    dictionary: 'void *',
    release: 'void *',
    private_data: 'void *',
  });
  const ArrowArray = koffi.struct('SkarveArrowArray', {
    length: 'int64_t',
    null_count: 'int64_t',
    offset: 'int64_t',
    n_buffers: 'int64_t',
    n_children: 'int64_t',
    buffers: 'void **',
    children: 'void **',
    dictionary: 'void *',
    release: 'void *',
    private_data: 'void *',
  });
  const noopRelease = koffi.register(() => {}, koffi.pointer(ArrowRelease));
  const noopReleaseAddr = koffi.address(noopRelease);
  arrowTypes = { ArrowRelease, ArrowSchema, ArrowArray, noopRelease, noopReleaseAddr };
  return arrowTypes;
}

function isRemoteUrl(str) {
  return typeof str === 'string' && (str.startsWith('https://') || str.startsWith('http://'));
}

function pathStem(location, fallback) {
  const clean = String(location).split('?')[0].replace(/[/\\]+$/, '');
  const ext = extname(clean);
  const name = basename(clean, ext);
  return name || fallback;
}

function isMemoryDescriptor(val) {
  return Boolean(
    val && typeof val === 'object' && !Array.isArray(val)
    && Number.isSafeInteger(val.width) && Number.isSafeInteger(val.height)
    && Array.isArray(val.transform) && Array.isArray(val.bands)
  );
}

function isSourceSpec(val) {
  return Boolean(
    val && typeof val === 'object' && !Array.isArray(val)
    && (Object.hasOwn(val, 'location') || Object.hasOwn(val, 'locations'))
  );
}

function isRasterStack(raster, SourceCtor) {
  if (Array.isArray(raster)) {
    if (raster.length === 0) throw new RangeError('raster stack cannot be empty');
    const seen = new Map();
    return raster.map((item, i) => {
      let base = `raster_${i + 1}`;
      if (typeof item === 'string' || item instanceof URL) {
        base = pathStem(item instanceof URL ? fileURLToPath(item) : item, base);
      } else if (isSourceSpec(item) && typeof item.location === 'string') {
        base = pathStem(item.location, base);
      }
      const n = (seen.get(base) ?? 0) + 1;
      seen.set(base, n);
      return [n === 1 ? base : `${base}_${n}`, item];
    });
  }
  if (
    raster && typeof raster === 'object'
    && !(raster instanceof SourceCtor)
    && !(raster instanceof URL)
    && !isSourceSpec(raster)
    && !isMemoryDescriptor(raster)
  ) {
    const entries = Object.entries(raster);
    if (entries.length === 0) throw new RangeError('raster stack cannot be empty');
    return entries;
  }
  return null;
}

function isWeightsRaster(weights, SourceCtor) {
  if (weights === undefined || weights === null || weights === 'area') return false;
  if (typeof weights === 'boolean') throw new TypeError('weights cannot be a boolean');
  if (typeof weights === 'number') return false;
  if (weights instanceof SourceCtor || weights instanceof URL || isSourceSpec(weights) || isMemoryDescriptor(weights)) {
    return true;
  }
  if (typeof weights === 'string') {
    const ext = extname(weights.split('?')[0]).toLowerCase();
    return isRemoteUrl(weights) || RASTER_EXTS.has(ext) || weights.includes('/') || weights.includes('\\') || existsSync(weights);
  }
  return true;
}

function parseOutput(output) {
  if (typeof output !== 'string') throw new TypeError('output must be a string');
  if (OUTPUTS.has(output)) return { mode: output, file: null };
  const ext = extname(output).toLowerCase();
  if (FILE_OUTPUTS.has(ext)) {
    return { mode: ext === '.csv' ? 'records' : 'geojson', file: output, ext };
  }
  throw new RangeError(`unknown output ${JSON.stringify(output)}; expected 'records', 'columns', 'geojson', or a .csv/.geojson/.json path`);
}

function normalizeStats(stats) {
  if (typeof stats === 'string') {
    return stats.replace(/,/g, ' ').trim().split(/\s+/).filter(Boolean);
  }
  if (Array.isArray(stats)) return stats.map(String);
  throw new TypeError('stats must be a string or an array of statistic names');
}

function normalizeBands(bands, count) {
  if (bands === undefined || bands === null) {
    return Array.from({ length: count }, (_, i) => i + 1);
  }
  if (typeof bands === 'number') return [bands];
  if (Array.isArray(bands)) return bands.map(b => Number(b));
  throw new TypeError('bands must be a 1-based band number or array of band numbers');
}

function normalizeNodata(nodata) {
  if (nodata === undefined || nodata === null) return [];
  const arr = Array.isArray(nodata) ? nodata : [nodata];
  return arr.map(Number).filter(v => Number.isFinite(v));
}

function parseZones(zones, include) {
  let crs = null;
  let crsExplicit = false;
  let items;
  if (typeof zones === 'string' || zones instanceof URL) {
    const filePath = zones instanceof URL ? fileURLToPath(zones) : zones;
    const ext = extname(filePath).toLowerCase();
    if (ext === '.wkb') {
      return { wkb: [new Uint8Array(readFileSync(filePath))], geojson: null, crs: null, crsExplicit: false, props: {}, count: 1 };
    }
    const text = readFileSync(filePath, 'utf8').trim();
    if (ext === '.geojsonl' || ext === '.ndjson') {
      items = text ? text.split(/\r?\n/).filter(l => l.trim()).map(l => JSON.parse(l)) : [];
      crs = 'EPSG:4326';
    } else {
      const parsed = JSON.parse(text);
      const embedded = parsed?.crs?.properties?.name ?? null;
      crs = embedded ?? 'EPSG:4326';
      crsExplicit = embedded !== null;
      items = parsed?.type === 'FeatureCollection' ? parsed.features : [parsed];
    }
  } else if (zones instanceof Uint8Array) {
    return { wkb: [zones], geojson: null, crs: null, crsExplicit: false, props: {}, count: 1 };
  } else if (Array.isArray(zones)) {
    items = zones;
  } else if (zones && typeof zones === 'object') {
    const embedded = zones?.crs?.properties?.name ?? null;
    crs = embedded;
    crsExplicit = embedded !== null;
    items = zones.type === 'FeatureCollection' ? zones.features : [zones];
  } else {
    throw new TypeError('zones must be a file path, GeoJSON object, or array of geometries/features/WKB');
  }

  const allWkb = items.length > 0 && items.every(z => z === null || z === undefined || z instanceof Uint8Array);
  if (allWkb) {
    if (include && include !== false && (!Array.isArray(include) || include.length > 0)) {
      throw new RangeError('WKB zones have no feature properties to include');
    }
    return {
      wkb: items.map(z => (z instanceof Uint8Array ? z : null)),
      geojson: null,
      crs,
      crsExplicit,
      props: {},
      count: items.length,
    };
  }

  const features = items.map(item => {
    if (item === null || item === undefined) return { geometry: null, properties: {} };
    if (item && typeof item === 'object' && item.type === 'Feature') {
      return { geometry: item.geometry ?? null, properties: item.properties ?? {} };
    }
    if (item && typeof item === 'object' && 'geometry' in item && !('coordinates' in item)) {
      return { geometry: item.geometry ?? null, properties: item.properties ?? {} };
    }
    return { geometry: item, properties: {} };
  });

  let includeNames = [];
  if (include === true) {
    const keys = new Set();
    for (const f of features) for (const k of Object.keys(f.properties)) keys.add(k);
    includeNames = [...keys];
  } else if (typeof include === 'string') {
    includeNames = [include];
  } else if (Array.isArray(include)) {
    includeNames = include.map(String);
  }
  const props = {};
  for (const name of includeNames) {
    if (features.length > 0 && !features.some(f => Object.hasOwn(f.properties, name))) {
      throw new RangeError(`the zones have no property ${name}`);
    }
    props[name] = features.map(f => (Object.hasOwn(f.properties, name) ? f.properties[name] : null));
  }
  return {
    wkb: null,
    geojson: features.map(f => f.geometry),
    crs,
    crsExplicit,
    props,
    count: features.length,
  };
}

function prepareSpec(input, rasterCrs) {
  const spec = typeof input === 'string'
    ? { location: input }
    : input instanceof URL
      ? { location: fileURLToPath(input) }
      : { ...input };
  const locs = spec.locations ? spec.locations.map(String) : [String(spec.location ?? '')];
  const kind = spec.format ?? 'geotiff';
  const isSkv = kind === 'skv' || locs[0].split('?')[0].toLowerCase().endsWith('.skv');
  if (locs.some(isRemoteUrl)) {
    const http = { ...DEFAULT_HTTP, ...(spec.http ?? {}) };
    if (http.allow_http === undefined) {
      http.allow_http = locs.some(l => l.startsWith('http://'));
    }
    if (['geotiff', 'mosaic', 'stack'].includes(kind) && Math.min(http.max_range_bytes, http.cache_bytes) > FIRST_BYTES) {
      http.metadata_prefetch_bytes ??= FIRST_BYTES;
    }
    spec.http = http;
  }
  if (!isSkv && kind !== 'mosaic' && spec.allow_rotated === undefined) {
    spec.allow_rotated = true;
  }
  if (rasterCrs && spec.crs === undefined) {
    spec.crs = rasterCrs;
  }
  return spec;
}

async function openOne(engine, input, rasterCrs, zonesCrs, SourceCtor, signal) {
  if (input instanceof SourceCtor) {
    input.assertOpen();
    return { source: input, owned: false };
  }
  if (isMemoryDescriptor(input)) {
    const src = await engine.infuseBuffer(input, { signal });
    return { source: src, owned: true };
  }
  const spec = prepareSpec(input, rasterCrs);
  try {
    const src = await engine.infuse(spec, { signal });
    return { source: src, owned: true };
  } catch (err) {
    if (spec.crs === undefined && String(err?.message ?? '').includes('does not say its CRS')) {
      const fallbackCrs = zonesCrs || 'LOCAL';
      const src = await engine.infuse({ ...spec, crs: fallbackCrs }, { signal });
      return { source: src, owned: true };
    }
    throw err;
  }
}

async function sameCrs(engine, a, b, signal) {
  if (a === b) return true;
  try {
    const res = await engine.request({ op: 'compare_crs', from: a, to: b }, { signal });
    return Boolean(res.same);
  } catch {
    return false;
  }
}

async function sameGrid(engine, a, b, signal) {
  if (a.width !== b.width || a.height !== b.height) return false;
  const ta = a.transform;
  const tb = b.transform;
  const sx = Math.hypot(ta[1], ta[4]) || 1e-300;
  const sy = Math.hypot(ta[2], ta[5]) || 1e-300;
  if (
    Math.abs(tb[1] - ta[1]) > 1e-12 * sx
    || Math.abs(tb[4] - ta[4]) > 1e-12 * sx
    || Math.abs(tb[2] - ta[2]) > 1e-12 * sy
    || Math.abs(tb[5] - ta[5]) > 1e-12 * sy
  ) return false;
  const det = ta[1] * ta[5] - ta[2] * ta[4];
  if (!det) return false;
  const dx = tb[0] - ta[0];
  const dy = tb[3] - ta[3];
  const px = (ta[5] * dx - ta[2] * dy) / det;
  const py = (-ta[4] * dx + ta[1] * dy) / det;
  if (Math.abs(px) > 1e-7 || Math.abs(py) > 1e-7) return false;
  return sameCrs(engine, a.crs, b.crs, signal);
}

/**
 * Stage an array of WKB Uint8Array/null buffers into an Arrow `large_binary` ("Z")
 * ArrowArray + ArrowSchema pair backed by one koffi allocation.
 */
function stageWkbArrow(wkbList) {
  const align8 = n => Math.ceil(n / 8) * 8;
  const count = wkbList.length;
  let nullCount = 0;
  let totalBytes = 0;
  for (const buf of wkbList) {
    if (buf === null) nullCount++;
    else totalBytes += buf.byteLength;
  }
  const hasNulls = nullCount > 0;
  const bitmapBytes = hasNulls ? Math.ceil(count / 8) : 0;
  const offsetsBytes = (count + 1) * 8;

  // Layout inside one native buffer:
  // [0..80) ArrowArray, [80..152) ArrowSchema, [152..176) buffers[3], [176..184) "Z\0",
  // then aligned bitmap, offsets, and payload data.
  const arrayOff = 0;
  const schemaOff = 80;
  const buffersOff = 152;
  const fmtOff = 176;
  const bitmapOff = align8(184);
  const offsetsOff = align8(bitmapOff + bitmapBytes);
  const dataOff = align8(offsetsOff + offsetsBytes);
  const totalAlloc = Math.max(dataOff + totalBytes, dataOff + 8);

  const block = koffi.alloc('uint8_t', totalAlloc);
  const base = koffi.address(block);
  const mem = Buffer.from(koffi.view(block, totalAlloc));
  mem.fill(0, 0, dataOff);
  mem.write('Z\0', fmtOff, 'utf8');

  let pos = 0;
  mem.writeBigInt64LE(0n, offsetsOff);
  for (let i = 0; i < count; i++) {
    const buf = wkbList[i];
    if (buf !== null) {
      if (hasNulls) mem[bitmapOff + (i >> 3)] |= 1 << (i & 7);
      mem.set(buf, dataOff + pos);
      pos += buf.byteLength;
    }
    mem.writeBigInt64LE(BigInt(pos), offsetsOff + (i + 1) * 8);
  }

  // buffers[3] = [validity_or_null, offsets_ptr, data_ptr]
  mem.writeBigUInt64LE(hasNulls ? base + BigInt(bitmapOff) : 0n, buffersOff + 0);
  mem.writeBigUInt64LE(base + BigInt(offsetsOff), buffersOff + 8);
  mem.writeBigUInt64LE(base + BigInt(dataOff), buffersOff + 16);

  const { noopReleaseAddr } = getArrowTypes();
  // ArrowArray (80 bytes)
  mem.writeBigInt64LE(BigInt(count), arrayOff + 0);       // length
  mem.writeBigInt64LE(BigInt(nullCount), arrayOff + 8);   // null_count
  mem.writeBigInt64LE(0n, arrayOff + 16);                 // offset
  mem.writeBigInt64LE(3n, arrayOff + 24);                 // n_buffers
  mem.writeBigInt64LE(0n, arrayOff + 32);                 // n_children
  mem.writeBigUInt64LE(base + BigInt(buffersOff), arrayOff + 40); // buffers
  mem.writeBigUInt64LE(noopReleaseAddr, arrayOff + 64);   // release (non-null = live)

  // ArrowSchema (72 bytes)
  mem.writeBigUInt64LE(base + BigInt(fmtOff), schemaOff + 0);     // format "Z"
  mem.writeBigUInt64LE(base + BigInt(fmtOff + 1), schemaOff + 8); // name ""
  mem.writeBigInt64LE(2n, schemaOff + 24);                        // ARROW_FLAG_NULLABLE
  mem.writeBigUInt64LE(noopReleaseAddr, schemaOff + 56);          // release (non-null = live)

  return {
    block,
    arrayAddr: base + BigInt(arrayOff),
    schemaAddr: base + BigInt(schemaOff),
    free() { koffi.free(block); },
  };
}

export async function runZonalNative(engine, api, handle, request, parsedZones, { signal, setPending, onCancel, RasterEngineError, aborted }) {
  const { ArrowRelease, ArrowSchema, ArrowArray } = getArrowTypes();
  api.zonalStats ??= api.lib.func(
    'void *re_zonal_stats(void *session, const char *request, uint64_t zones_array, uint64_t zones_schema, void *out_array, void *out_schema)'
  );
  const payload = parsedZones.wkb ? { ...request } : { ...request, zones: parsedZones.geojson };
  const json = JSON.stringify(payload);
  const staged = parsedZones.wkb ? stageWkbArrow(parsedZones.wkb) : null;
  const outArray = koffi.alloc(ArrowArray, 1);
  const outSchema = koffi.alloc(ArrowSchema, 1);

  let cancelRepeater = null;
  let cancelRequested = false;
  const cancel = () => {
    cancelRequested = true;
    api.cancel(handle);
    cancelRepeater ??= setInterval(() => api.cancel(handle), 10);
    cancelRepeater.unref();
  };
  signal?.addEventListener('abort', cancel, { once: true });
  onCancel(cancel);

  const pending = new Promise((resolve, reject) => {
    const zArr = staged ? staged.arrayAddr : 0n;
    const zSch = staged ? staged.schemaAddr : 0n;
    api.zonalStats.async(handle, json, zArr, zSch, outArray, outSchema, (ffiErr, pointer) => {
      try {
        if (ffiErr) throw ffiErr;
        if (!pointer) throw new RasterEngineError('Native zonal_stats returned null');
        const text = koffi.decode.string(pointer);
        const envelope = JSON.parse(text);
        if (signal?.aborted || cancelRequested) throw aborted();
        if (!envelope.ok) throw new RasterEngineError(envelope.error || 'Native zonal_stats failed');
        const arr = koffi.decode(outArray, ArrowArray);
        const sch = koffi.decode(outSchema, ArrowSchema);
        const nCols = Number(sch.n_children);
        const nRows = Number(arr.length);
        const columns = [];
        if (nCols > 0) {
          const childSchemas = koffi.decode(sch.children, 'void *', nCols);
          const childArrays = koffi.decode(arr.children, 'void *', nCols);
          for (let i = 0; i < nCols; i++) {
            const cs = koffi.decode(childSchemas[i], ArrowSchema);
            const ca = koffi.decode(childArrays[i], ArrowArray);
            const bufs = koffi.decode(ca.buffers, 'void *', Number(ca.n_buffers));
            const values = nRows > 0
              ? new Float64Array(koffi.decode(bufs[1], 'double', nRows))
              : new Float64Array(0);
            columns.push([cs.name, values]);
          }
        }
        resolve({ columns, info: envelope.result });
      } catch (err) {
        reject(err);
      } finally {
        if (pointer) api.freeString(pointer);
      }
    });
  });

  setPending(pending);
  try {
    return await pending;
  } finally {
    signal?.removeEventListener('abort', cancel);
    if (cancelRepeater !== null) clearInterval(cancelRepeater);
    setPending(null);
    onCancel(null);
    try {
      const arr = koffi.decode(outArray, ArrowArray);
      if (arr.release) koffi.call(arr.release, ArrowRelease, outArray);
    } catch {}
    try {
      const sch = koffi.decode(outSchema, ArrowSchema);
      if (sch.release) koffi.call(sch.release, ArrowRelease, outSchema);
    } catch {}
    koffi.free(outArray);
    koffi.free(outSchema);
    staged?.free();
  }
}

function renameStackColumns(rawColumns, groupItems, globalBands) {
  const owner = new Map();
  for (const { prefix, localBands, globalIndices } of groupItems) {
    const multi = localBands.length > 1;
    for (let i = 0; i < localBands.length; i++) {
      owner.set(globalIndices[i], { prefix, localBand: localBands[i], multi });
    }
  }
  const singleGlobal = globalBands.length === 1;
  return rawColumns.map(([name, values]) => {
    if (singleGlobal) {
      const info = owner.get(globalBands[0]);
      return [info.multi ? `${info.prefix}_band_${info.localBand}_${name}` : `${info.prefix}_${name}`, values];
    }
    const m = /^band_(\d+)_(.+)$/.exec(name);
    if (!m) return [name, values];
    const info = owner.get(Number(m[1]));
    const rest = m[2];
    return [info.multi ? `${info.prefix}_band_${info.localBand}_${rest}` : `${info.prefix}_${rest}`, values];
  });
}

function formatOutput(namedColumns, parsedZones, info, outputSpec) {
  const { mode, file, ext } = outputSpec;
  const nRows = parsedZones.count;
  const colMap = {};
  for (const [k, v] of Object.entries(parsedZones.props)) colMap[k] = v;
  for (const [k, v] of namedColumns) colMap[k] = v;

  if (mode === 'columns') {
    return { rows: nRows, columns: colMap, touching: info.touching, invalid: info.invalid, faults: info.faults };
  }

  let result;
  if (mode === 'records') {
    const keys = Object.keys(colMap);
    result = Array.from({ length: nRows }, (_, rowIdx) => {
      const row = {};
      for (const k of keys) {
        const v = colMap[k][rowIdx];
        row[k] = typeof v === 'number' && Number.isNaN(v) ? null : v;
      }
      return row;
    });
  } else {
    if (!parsedZones.geojson) {
      throw new TypeError("output: 'geojson' requires GeoJSON zones");
    }
    const keys = Object.keys(colMap);
    result = {
      type: 'FeatureCollection',
      features: parsedZones.geojson.map((geometry, rowIdx) => {
        const properties = {};
        for (const k of keys) {
          const v = colMap[k][rowIdx];
          properties[k] = typeof v === 'number' && Number.isNaN(v) ? null : v;
        }
        return { type: 'Feature', geometry, properties };
      }),
    };
  }

  if (file !== null) {
    if (ext === '.csv') {
      const keys = Object.keys(colMap);
      const escapeCsv = val => {
        if (val === null || val === undefined) return '';
        const s = String(val);
        return /[",\r\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
      };
      const lines = [keys.map(escapeCsv).join(',')];
      for (const row of result) {
        lines.push(keys.map(k => escapeCsv(row[k])).join(','));
      }
      writeFileSync(file, `${lines.join('\n')}\n`, 'utf8');
    } else {
      writeFileSync(file, JSON.stringify(result), 'utf8');
    }
    return file;
  }
  return result;
}

export async function executeZonalStats(engine, zones, raster, stats, options, { SourceCtor, runNative }) {
  const {
    bands,
    weights,
    weightsBand,
    nodata,
    crs,
    rasterCrs,
    reproject = false,
    invalid = 'error',
    include = false,
    output = 'records',
    threads,
    signal,
  } = options ?? {};

  const outputSpec = parseOutput(output);
  const statList = normalizeStats(stats ?? ['count', 'min', 'max', 'mean']);
  const nodataList = normalizeNodata(nodata);
  const parsedZones = parseZones(zones, include);
  if (crs !== undefined && crs !== null) {
    if (parsedZones.crsExplicit && parsedZones.crs && parsedZones.crs !== crs && !(await sameCrs(engine, parsedZones.crs, crs, signal))) {
      throw new RangeError(`the zones are in ${parsedZones.crs}, and not in ${crs}`);
    }
    parsedZones.crs = crs;
  }

  const stackItems = isRasterStack(raster, SourceCtor);
  const openWeights = async (targetEngine, valueSource, temps) => {
    if (!isWeightsRaster(weights, SourceCtor)) {
      if (weightsBand !== undefined && weightsBand !== null) {
        throw new RangeError('weightsBand requires a weights raster');
      }
      return weights ?? null;
    }
    let wSrc;
    if (weights instanceof SourceCtor) {
      weights.assertOpen();
      if (weights.engine !== targetEngine) {
        throw new RangeError('weights Source must belong to the same Engine as raster');
      }
      wSrc = weights;
    } else {
      const opened = await openOne(targetEngine, weights, null, valueSource.metadata.metadata.grid.crs, SourceCtor, signal);
      wSrc = opened.source;
      if (opened.owned) temps.push(wSrc);
    }
    const wCount = wSrc.metadata.metadata.bands.length;
    let wBand;
    if (weightsBand === undefined || weightsBand === null) {
      if (wCount !== 1) throw new RangeError(`the weights raster has ${wCount} bands; pass weightsBand: 1..${wCount}`);
      wBand = 1;
    } else {
      wBand = Number(weightsBand);
    }
    return { source: wSrc.id, band: wBand };
  };

  const resolveZoneCrs = async (targetEngine, foundCrs) => {
    if (!parsedZones.crs || await sameCrs(targetEngine, parsedZones.crs, foundCrs, signal)) {
      return foundCrs;
    }
    if (!reproject) {
      throw new RangeError(`the zones are in ${parsedZones.crs}, but the raster is in ${foundCrs}; pass reproject: true to move the zones to the CRS of the raster`);
    }
    return parsedZones.crs;
  };

  if (!stackItems) {
    const temps = [];
    try {
      const opened = await openOne(engine, raster, rasterCrs, parsedZones.crs, SourceCtor, signal);
      if (opened.owned) temps.push(opened.source);
      const source = opened.source;
      const targetEngine = source.engine;
      const foundCrs = source.metadata.metadata.grid.crs;
      if (rasterCrs && !(await sameCrs(targetEngine, rasterCrs, foundCrs, signal))) {
        throw new RangeError(`the raster is in ${foundCrs}, and not in ${rasterCrs}`);
      }
      const selectedBands = normalizeBands(bands, source.metadata.metadata.bands.length);
      const weightsArg = await openWeights(targetEngine, source, temps);
      const request = {
        source: source.id,
        crs: await resolveZoneCrs(targetEngine, foundCrs),
        statistics: statList,
        bands: selectedBands,
        weights: weightsArg,
        nodata: nodataList,
        reproject: Boolean(reproject),
        invalid,
        threads: threads ?? null,
      };
      const { columns, info } = await runNative(targetEngine, request, parsedZones, signal);
      return formatOutput(columns, parsedZones, info, outputSpec);
    } finally {
      while (temps.length > 0) {
        const s = temps.pop();
        await s.close().catch(() => {});
      }
    }
  }

  // Multi-raster stack path: group aligned rasters into Rust StackSource so coverage runs once.
  const temps = [];
  let seq = 0;
  try {
    const isBandMap = bands && typeof bands === 'object' && !Array.isArray(bands);
    if (isBandMap) {
      const known = new Set(stackItems.map(([k]) => k));
      for (const k of Object.keys(bands)) {
        if (!known.has(k)) throw new RangeError(`bands names unknown raster ${k}`);
      }
    }
    const groups = [];
    for (const [prefix, item] of stackItems) {
      const opened = await openOne(engine, item, rasterCrs, parsedZones.crs, SourceCtor, signal);
      const src = opened.source;
      if (opened.owned) temps.push(src);
      const targetEngine = src.engine;
      const grid = src.metadata.metadata.grid;
      if (rasterCrs && !(await sameCrs(targetEngine, rasterCrs, grid.crs, signal))) {
        throw new RangeError(`the raster is in ${grid.crs}, and not in ${rasterCrs}`);
      }
      const localBands = normalizeBands(isBandMap ? bands[prefix] : bands, src.metadata.metadata.bands.length);
      let group = null;
      for (const g of groups) {
        if (g.engine === targetEngine && await sameGrid(targetEngine, g.grid, grid, signal)) {
          group = g;
          break;
        }
      }
      if (!group) {
        group = { engine: targetEngine, grid, members: [] };
        groups.push(group);
      }
      group.members.push({ prefix, source: src, owned: opened.owned, localBands });
    }

    const byPrefix = new Map();
    let totalInfo = { rows: parsedZones.count, touching: 0, invalid: 0, faults: [] };
    for (const group of groups) {
      let querySource;
      const groupItems = [];
      const globalBands = [];
      if (group.members.length === 1) {
        const m = group.members[0];
        querySource = m.source;
        groupItems.push({ prefix: m.prefix, localBands: m.localBands, globalIndices: [...m.localBands] });
        globalBands.push(...m.localBands);
      } else {
        const stackId = `__skarve_node_stack_${++seq}_${Date.now()}`;
        const allOwned = group.members.every(m => m.owned);
        const meta = await group.engine.request({
          op: 'register_stack',
          id: stackId,
          sources: group.members.map(m => m.source.id),
          consume: allOwned,
        }, { signal });
        if (allOwned) {
          const consumed = new Set(group.members.map(m => m.source));
          for (let i = temps.length - 1; i >= 0; i--) {
            if (consumed.has(temps[i])) temps.splice(i, 1);
          }
        }
        querySource = new SourceCtor(group.engine, stackId, meta);
        temps.push(querySource);
        let offset = 0;
        for (const m of group.members) {
          const gSel = m.localBands.map(b => offset + b);
          groupItems.push({ prefix: m.prefix, localBands: m.localBands, globalIndices: gSel });
          globalBands.push(...gSel);
          offset += m.source.metadata.metadata.bands.length;
        }
      }
      const foundCrs = querySource.metadata.metadata.grid.crs;
      const weightsArg = await openWeights(group.engine, querySource, temps);
      const request = {
        source: querySource.id,
        crs: await resolveZoneCrs(group.engine, foundCrs),
        statistics: statList,
        bands: globalBands,
        weights: weightsArg,
        nodata: nodataList,
        reproject: Boolean(reproject),
        invalid,
        threads: threads ?? null,
      };
      const { columns, info } = await runNative(group.engine, request, parsedZones, signal);
      totalInfo.touching = Math.max(totalInfo.touching, info.touching);
      totalInfo.invalid = Math.max(totalInfo.invalid, info.invalid);
      if (totalInfo.faults.length === 0 && info.faults.length > 0) totalInfo.faults = info.faults;
      const renamed = renameStackColumns(columns, groupItems, globalBands);
      for (const [colName, colVals] of renamed) {
        let bestPrefix = null;
        for (const gi of groupItems) {
          if (colName.startsWith(`${gi.prefix}_`) && (!bestPrefix || gi.prefix.length > bestPrefix.length)) {
            bestPrefix = gi.prefix;
          }
        }
        if (!byPrefix.has(bestPrefix)) byPrefix.set(bestPrefix, []);
        byPrefix.get(bestPrefix).push([colName, colVals]);
      }
    }
    const ordered = [];
    for (const [prefix] of stackItems) {
      if (byPrefix.has(prefix)) ordered.push(...byPrefix.get(prefix));
    }
    return formatOutput(ordered, parsedZones, totalInfo, outputSpec);
  } finally {
    while (temps.length > 0) {
      const s = temps.pop();
      await s.close().catch(() => {});
    }
  }
}

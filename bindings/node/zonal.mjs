/** Statistics of the pixels in many zones, with one call. */
import koffi from 'koffi';
import { existsSync } from 'node:fs';
import { writeFile } from 'node:fs/promises';
import { dirname, extname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { RasterEngineError, Source, normalizeSourceSpec } from './index.mjs';

const LONGITUDE_LATITUDE = 'EPSG:4326';
// What the engine calls a CRS that nobody knows. It equals only itself.
const LOCAL_CRS = 'LOCAL';
const RASTER_SUFFIXES = ['.tif', '.tiff', '.vrt', '.nc', '.skv', '.zarr', '.img', '.jp2', '.asc'];
const KINDS = ['records', 'columns', 'geojson'];
// What is written to files with these suffixes.
const FILES = { '.csv': 'records', '.json': 'records', '.jsonl': 'records', '.ndjson': 'records', '.geojson': 'geojson' };
// Rows that are written to a file at once.
const ROWS_AT_ONCE = 4096;

const isObject = value => typeof value === 'object' && value !== null;
const isPath = value => typeof value === 'string' || value instanceof URL;
const pathOf = value => (!(value instanceof URL) ? value : value.protocol === 'file:' ? fileURLToPath(value) : value.href);
const suffixOf = value => extname(pathOf(value).split('?')[0]).toLowerCase();
const isSpecification = value => isObject(value) && ('location' in value || 'locations' in value);
/** Whether something describes a raster whose values are in typed arrays. */
const isInMemory = value => isObject(value) && Array.isArray(value.bands) && isObject(value.bands[0]);
const isList = value => isObject(value) && typeof value[Symbol.iterator] === 'function';
const MIN_I64 = -(1n << 63n);
const MAX_U64 = (1n << 64n) - 1n;

function stringifyWithBigInt(value, seen) {
  if (typeof value === 'bigint') return value.toString();
  if (value === null) return 'null';
  const kind = typeof value;
  if (kind === 'boolean' || kind === 'string') return JSON.stringify(value);
  if (kind === 'number') return Number.isFinite(value) ? JSON.stringify(value) : 'null';
  if (kind !== 'object') return undefined;
  if (typeof value.toJSON === 'function') return stringifyWithBigInt(value.toJSON(), seen);
  if (seen.has(value)) throw new TypeError('Converting circular structure to JSON');
  seen.add(value);
  try {
    if (Array.isArray(value)) {
      const parts = new Array(value.length);
      for (let i = 0; i < value.length; i += 1) {
        const encoded = stringifyWithBigInt(value[i], seen);
        parts[i] = encoded === undefined ? 'null' : encoded;
      }
      return `[${parts.join(',')}]`;
    }
    const parts = [];
    for (const key of Object.keys(value)) {
      const encoded = stringifyWithBigInt(value[key], seen);
      if (encoded !== undefined) parts.push(`${JSON.stringify(key)}:${encoded}`);
    }
    return `{${parts.join(',')}}`;
  } finally {
    seen.delete(value);
  }
}

function stringifyJson(value) {
  try {
    return JSON.stringify(value);
  } catch (error) {
    if (!(error instanceof TypeError)) throw error;
    return stringifyWithBigInt(value, new Set());
  }
}

function hydrateColumn({ values, wide_integers: wideIntegers, wide_nested: wideNested }) {
  if (wideIntegers) {
    for (const [index, text] of wideIntegers) values[index] = BigInt(text);
  }
  if (wideNested) {
    for (const [path, text] of wideNested) {
      let target = values;
      for (let i = 0; i < path.length - 1; i += 1) target = target[path[i]];
      target[path[path.length - 1]] = BigInt(text);
    }
  }
  return values;
}

function validateColumnBigInts(name, value, seen = new Set()) {
  if (typeof value === 'bigint') {
    if (value < MIN_I64 || value > MAX_U64) {
      throw new RangeError(`included column ${JSON.stringify(name)} integer ${value} is outside 64-bit signed/unsigned range`);
    }
    return;
  }
  if (!isObject(value) || seen.has(value)) return;
  seen.add(value);
  try {
    if (Array.isArray(value)) {
      for (const item of value) validateColumnBigInts(name, item, seen);
    } else {
      for (const item of Object.values(value)) validateColumnBigInts(name, item, seen);
    }
  } finally {
    seen.delete(value);
  }
}

const textOf = value => stringifyJson(value) ?? String(value);
/** The CRS in the member that GeoJSON had for it until 2016, and that programs still write. `null` if it is not
 * known. */
function nameOfCrs(crs) {
  const { type, properties } = crs ?? {};
  const name = [crs, properties?.name, properties?.urn].find(value => value && typeof value === 'string');
  return name ?? (/^epsg$/i.test(type) && properties?.code ? `EPSG:${properties.code}` : null);
}

/** Whether something can only be a raster, and not zones. */
function isRaster(value) {
  if (isPath(value)) return RASTER_SUFFIXES.includes(suffixOf(value));
  if (Array.isArray(value)) return value.length > 0 && isRaster(value[0]);
  return value instanceof Source || isSpecification(value) || isInMemory(value);
}

/** Whether weights come from another raster, and not from a band or the area of the pixels. */
function isWeightsRaster(weights) {
  if (weights === undefined || weights === null || weights === 'area' || typeof weights === 'number') return false;
  if (typeof weights === 'string' ? /^\w+$/.test(weights) && !existsSync(weights) : !isObject(weights)) {
    throw new TypeError(`weights are the number of a band, or "area", or another raster, and not ${textOf(weights)}`);
  }
  return true;
}

function parseOutput(output) {
  if (KINDS.includes(output)) return { kind: output };
  const path = isPath(output) ? pathOf(output) : '';
  const suffix = suffixOf(path);
  if (!Object.hasOwn(FILES, suffix)) {
    throw new RangeError(`unknown output ${textOf(output)}; possible are ${KINDS.join(', ')}, `
      + `or a file that ends in ${Object.keys(FILES).join(', ')}`);
  }
  if (!existsSync(dirname(path))) throw new RangeError(`there is no folder ${dirname(path)}`);
  return { kind: FILES[suffix], path, suffix };
}

/** The zones of a file, which the engine reads: their CRS if they have one, the properties in `include`, a
 * function that gives the outline of each as GeoJSON if that is asked for, and `given` for `measure`. */
async function readFile(engine, path, include, { layer, withOutlines, threads, signal }) {
  const given = newArrow();
  try {
    const geometries = withOutlines ? 'geojson' : 'short';
    const request = JSON.stringify({ path, layer, include, geometries, threads, exact_integers: true });
    const { rows, crs, implied_crs: implied, columns, warnings } = await engine._run((api, handle, done) => {
      api.readZones ??= api.lib.func('void *re_read_zones(void *session, const char *request, void *array, void *schema)');
      api.readZones.async(handle, request, given.array, given.schema, done);
    }, { signal });
    return {
      given: { array: koffi.address(given.array), schema: koffi.address(given.schema), free: given.free },
      outlineAt: withOutlines && rows ? textsIn(given.array, rows) : null,
      crs: crs ?? implied,
      // Otherwise the coordinates should be longitudes and latitudes, but there are many files with others.
      saysItsCrs: crs !== null,
      columns: Object.fromEntries(columns.map(col => [col.name, hydrateColumn(col)])),
      columnKinds: Object.fromEntries(columns.filter(col => col.kind).map(col => [col.name, col.kind])),
      warnings,
    };
  } catch (error) {
    given.free();
    throw error;
  }
}

/** The CRS that GeoJSON names for all zones, or for each of them, as PostGIS writes it. */
async function findCrs(engine, features, ofAll, signal) {
  // What is said about it, and the first zone for which that is so.
  const found = new Map();
  for (const [i, { geometry, crs }] of features.entries()) {
    if (!isObject(geometry) || geometry instanceof Uint8Array) continue;
    const text = JSON.stringify(geometry.crs ?? crs ?? ofAll ?? null);
    if (!found.has(text)) found.set(text, i);
  }
  const said = Array.from(found, ([text, zone]) => {
    const crs = JSON.parse(text);
    return { zone, crs, name: crs ? nameOfCrs(crs) ?? text.slice(0, 100) : LONGITUDE_LATITUDE };
  });
  const [first, ...others] = said;
  for (const other of others) {
    const compare = { op: 'compare_crs', from: first.name, to: other.name };
    const { same } = await engine.request(compare, { signal }).catch(() => ({ same: false }));
    const says = ({ zone, crs, name }) => `zone ${zone} ${crs ? `is in ${name}` : 'names no CRS'}`;
    if (!same) throw new RangeError(`${says(first)}, but ${says(other)}`);
  }
  const crs = first ? first.crs : ofAll;
  const name = nameOfCrs(crs);
  const warnings = crs && !name ? [`the zones name a CRS that is not known: ${JSON.stringify(crs).slice(0, 100)}`] : [];
  return { crs: name, saysItsCrs: name !== null, warnings };
}

/** The same for zones in memory. */
async function readZones(engine, zones, include, signal) {
  if (!isObject(zones)) throw new TypeError('zones are the path of a file, GeoJSON, WKB, or a list of zones');
  const { crs: ofAll } = zones;
  if (zones.type === 'FeatureCollection') zones = zones.features;
  else if (zones instanceof Uint8Array || !isList(zones)) zones = [zones];
  const features = Array.from(zones, zone => (isObject(zone) && 'geometry' in zone ? zone : { geometry: zone ?? null }));

  const columns = {};
  const isAny = include === true || include.length > 0;
  const known = isAny ? [...new Set(features.flatMap(feature => Object.keys(feature.properties ?? {})))] : [];
  for (const name of include === true ? known : include) {
    if (features.length > 0 && !known.includes(name)) {
      throw new RangeError(`the zones have no column ${name}; there are ${known.join(', ') || 'none'}`);
    }
    columns[name] = features.map(feature => feature.properties?.[name] ?? null);
  }
  const outlines = features.map(feature => feature.geometry ?? null);
  return { outlines, outlineAt: i => outlines[i], columns, ...await findCrs(engine, features, ofAll, signal) };
}

/** The rasters of a call with their names, if they have any, and whether there can be several. */
function allOf(raster) {
  const isNamed = isObject(raster) && ![URL, Source].some(type => raster instanceof type)
    && !isSpecification(raster) && !isInMemory(raster);
  if (!isNamed) return [[[null, raster]], false];
  const all = Array.isArray(raster) ? raster.map(item => [null, item]) : Object.entries(raster);
  if (all.length === 0) throw new RangeError('there are no rasters');
  return [all, true];
}

/** The session to which the open rasters of a call belong, if there are any. */
export function engineOf(raster, weights) {
  const sources = [...allOf(raster)[0].map(([, item]) => item), weights].filter(item => item instanceof Source);
  if (new Set(sources.map(source => source.engine)).size > 1) {
    throw new RangeError('the sources of one call have to belong to the same Skarve object');
  }
  return sources[0]?.engine;
}

let sequence = 0;
const newId = () => `__skarve_raster_${++sequence}`;

/** Open the rasters of a call. The ids of those that were not open before are added to `opened`. */
async function open(engine, { raster, weights, rasterCrs, zonesCrs, signal }, opened) {
  const [all, haveNames] = allOf(raster);
  const describe = item => {
    if (item instanceof Source) {
      item.assertOpen();
      return { id: item.id };
    }
    const id = newId();
    opened.push(id);
    if (isPath(item)) return { id, spec: pathOf(item) };
    // In a list of several rasters.
    if (Array.isArray(item)) return { id, spec: { locations: item.map(pathOf) } };
    if (!isSpecification(item)) throw new TypeError(`a raster cannot be ${textOf(item)}`);
    return { id, spec: normalizeSourceSpec(item) };
  };
  const copy = async (descriptor, grid) => {
    const id = newId();
    opened.push(id);
    await engine.infuseBuffer({ allowRotated: true, ...grid, ...descriptor }, { id, signal });
    return { id };
  };

  const wanted = [];
  for (const [, item] of all) {
    wanted.push(isInMemory(item) ? await copy(item, { crs: rasterCrs ?? zonesCrs ?? LOCAL_CRS }) : describe(item));
  }
  const wantedWeights = weights && !isInMemory(weights) ? describe(weights) : null;
  const request = { op: 'open_rasters', rasters: wanted, weights: wantedWeights, crs: zonesCrs, raster_crs: rasterCrs };
  const answer = await engine.request(request, { signal });
  const names = all.map(([name], i) => name ?? answer.rasters[i].name);
  answer.rasters.forEach(({ error }, i) => {
    if (error) throw new RasterEngineError(haveNames ? `raster ${names[i] ?? `raster_${i + 1}`}: ${error}` : error);
  });
  if (answer.weights?.error) throw new RasterEngineError(`the weights raster: ${answer.weights.error}`);
  const { grid } = answer.rasters[0];
  // What the weights do not say is as in the first raster.
  const weightsId = weights && (wantedWeights ?? await copy(weights, grid)).id;
  const rasters = wanted.map(({ id }, i) => ({ source: id, name: haveNames ? names[i] : null }));
  return { rasters, weightsId, crs: grid.crs, warnings: answer.warnings };
}

let types = null;
/** The structures of the Arrow C data interface. */
function arrowTypes() {
  if (types) return types;
  const counts = names => Object.fromEntries(names.map(name => [name, 'int64_t']));
  const release = koffi.proto('void', ['void *']);
  types = {
    release,
    // The engine does not release the zones, but something has to be there.
    nothing: koffi.address(koffi.register(() => {}, koffi.pointer(release))),
    Schema: koffi.struct({
      format: 'const char *', name: 'const char *', metadata: 'void *', ...counts(['flags', 'n_children']),
      children: 'void **', dictionary: 'void *', release: 'void *', private_data: 'void *',
    }),
    Array: koffi.struct({
      ...counts(['length', 'null_count', 'offset', 'n_buffers', 'n_children']),
      buffers: 'void **', children: 'void **', dictionary: 'void *', release: 'void *', private_data: 'void *',
    }),
  };
  return types;
}

/** Bytes of a zone as WKB, or NaN if it is something else than polygons in the form of GeoJSON or WKB. */
function sizeOf(zone) {
  if (zone == null) return 0;
  if (zone instanceof Uint8Array) return zone.byteLength;
  if (!isObject(zone)) return NaN;
  const isMulti = zone.type === 'MultiPolygon';
  if (!isMulti && zone.type !== 'Polygon' || !Array.isArray(zone.coordinates)) return NaN;
  let size = isMulti ? 9 : 0;
  for (const rings of isMulti ? zone.coordinates : [zone.coordinates]) {
    if (!Array.isArray(rings)) return NaN;
    size += 9;
    for (const ring of rings) {
      if (!Array.isArray(ring) || !ring.every(Array.isArray)) return NaN;
      size += 4 + 16 * ring.length;
    }
  }
  return size;
}

/** Copy the zones into an Arrow array of WKB, which has to be freed. Without a result if one of them
 * has to be explained by the engine. */
function toArrow(zones) {
  let size = 0;
  for (const zone of zones) size += sizeOf(zone);
  if (Number.isNaN(size)) return null;
  // First the array and its schema, then pointers to the parts, texts, the offsets, and all zones.
  const [array, schema, pointers, texts, offsets] = [0, 80, 152, 176, 184];
  const first = offsets + 8 * (zones.length + 1);
  const memory = koffi.alloc('uint8_t', first + size + 1);
  const base = koffi.address(memory), { nothing } = arrowTypes();
  const bytes = new Uint8Array(koffi.view(memory, first + size + 1));
  const view = new DataView(bytes.buffer);
  const setCount = (at, value) => view.setBigInt64(at, BigInt(value), true);
  const setPointer = (at, value) => view.setBigUint64(at, value, true);

  let at = first;
  const begin = (type, count) => {
    view.setUint8(at, 1);
    view.setUint32(at + 1, type, true);
    view.setUint32(at + 5, count, true);
    at += 9;
  };
  zones.forEach((zone, i) => {
    if (zone instanceof Uint8Array) {
      bytes.set(zone, at);
      at += zone.byteLength;
    } else if (zone !== null) {
      const isMulti = zone.type === 'MultiPolygon';
      if (isMulti) begin(6, zone.coordinates.length);
      for (const rings of isMulti ? zone.coordinates : [zone.coordinates]) {
        begin(3, rings.length);
        for (const ring of rings) {
          view.setUint32(at, ring.length, true);
          at += 4;
          for (const [x, y] of ring) {
            view.setFloat64(at, typeof x === 'number' ? x : NaN, true);
            view.setFloat64(at + 8, typeof y === 'number' ? y : NaN, true);
            at += 16;
          }
        }
      }
    }
    setCount(offsets + 8 * (i + 1), at - first);
  });

  setCount(array, zones.length);
  setCount(array + 24, 3);
  setPointer(array + 40, base + BigInt(pointers));
  setPointer(array + 64, nothing);
  setPointer(pointers + 8, base + BigInt(offsets));
  setPointer(pointers + 16, base + BigInt(first));
  // The type is called Z, and the name is empty.
  view.setUint8(texts, 'Z'.charCodeAt(0));
  setPointer(schema, base + BigInt(texts));
  setPointer(schema + 8, base + BigInt(texts + 1));
  setPointer(schema + 56, nothing);
  return { array: base + BigInt(array), schema: base + BigInt(schema), free: () => koffi.free(memory) };
}

/** Room for an array and its schema, which the engine fills. */
function newArrow() {
  const { release, Array: ArrowArray, Schema } = arrowTypes();
  const array = koffi.alloc(ArrowArray, 1), schema = koffi.alloc(Schema, 1);
  const free = () => {
    // Nothing is there if the call failed.
    for (const [part, type] of [[array, ArrowArray], [schema, Schema]]) {
      const pointer = koffi.decode(part, type).release;
      if (pointer) koffi.call(pointer, release, part);
      koffi.free(part);
    }
  };
  return { array, schema, free };
}

/** Gives the object at each place in an array of JSON texts, as long as the array is there. */
function textsIn(array, rows) {
  const { buffers } = koffi.decode(array, arrowTypes().Array);
  const [, offsets, data] = koffi.decode(buffers, 'void *', 3);
  const places = Array.from(new BigInt64Array(koffi.view(offsets, 8 * (rows + 1))), Number);
  const bytes = Buffer.from(koffi.view(data, Math.max(places[rows], 1)));
  return i => (places[i] < places[i + 1] ? JSON.parse(bytes.toString('utf8', places[i], places[i + 1])) : null);
}

/** Name and values of each column in the result of the engine. */
function readColumns(array, schema) {
  const { Array: ArrowArray, Schema } = arrowTypes();
  const values = koffi.decode(array, ArrowArray), names = koffi.decode(schema, Schema);
  const rows = Number(values.length), count = Number(values.n_children);
  const pointers = [values, names].map(({ children }) => (count ? koffi.decode(children, 'void *', count) : []));
  return Array.from({ length: count }, (_, i) => {
    const { name } = koffi.decode(pointers[1][i], Schema);
    const { buffers } = koffi.decode(pointers[0][i], ArrowArray);
    const [, numbers] = koffi.decode(buffers, 'void *', 2);
    return [name, rows ? koffi.decode(numbers, 'double', rows) : new Float64Array(0)];
  });
}

async function measure(engine, request, given, signal) {
  const table = newArrow();
  try {
    const text = JSON.stringify(request);
    const info = await engine._run((api, handle, done) => {
      api.zonalStats ??= api.lib.func('void *re_zonal_stats(void *session, const char *request, uint64_t zones_array, '
        + 'uint64_t zones_schema, void *array, void *schema)');
      api.zonalStats.async(handle, text, given?.array ?? 0n, given?.schema ?? 0n, table.array, table.schema, done);
    }, { signal });
    return { info, columns: readColumns(table.array, table.schema) };
  } finally {
    table.free();
  }
}

/** The CRS as a GeoJSON object says it. The standard knows only longitudes and latitudes, but programs
 * understand this. */
async function crsMember(engine, crs) {
  if (crs === LOCAL_CRS) return {};
  const compare = { op: 'compare_crs', from: crs, to: LONGITUDE_LATITUDE };
  const { same } = await engine.request(compare).catch(() => ({ same: false }));
  if (same) return {};
  const [, authority, code] = /^(\w+):(\w+)$/.exec(crs) ?? [];
  return { crs: { type: 'name', properties: { name: code ? `urn:ogc:def:crs:${authority}::${code}` : crs } } };
}

/** The value of a column as JSON has it. */
const plain = value => (Number.isNaN(value) ? null : value);

function toCsv(value) {
  if (value === null || Number.isNaN(value)) return '';
  const text = isObject(value) ? stringifyJson(value) : String(value);
  return /[",\r\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text;
}

/** The text of a file, in pieces that are neither too small to be written quickly nor too large for a string. */
function* toText(suffix, count, record, names, collection) {
  // Many programs leave out empty lines.
  const toRow = row => names.map(name => toCsv(row[name])).join(',') || (names.length ? '""' : '');
  const lines = {
    '.csv': ['', `${names.map(toCsv).join(',')}\n`, '\n', toRow],
    '.json': [',\n', '[\n', '\n]\n', stringifyJson],
    '.geojson': [',\n', `${JSON.stringify({ ...collection, features: [] }).slice(0, -2)}\n`, '\n]}\n', stringifyJson],
  };
  lines['.jsonl'] = lines['.ndjson'] = ['', '', '\n', stringifyJson];
  const [comma, begin, end, toLine] = lines[suffix];
  const separator = comma || '\n';
  yield begin;
  for (let i = 0; i < count; i += ROWS_AT_ONCE) {
    const some = Array.from({ length: Math.min(ROWS_AT_ONCE, count - i) }, (_, k) => toLine(record(i + k)));
    yield (i ? separator : '') + some.join(separator);
  }
  if (count || comma) yield end;
}

/** What `RasterEngine.zonalStats` does. */
export async function zonalStats(engine, zones, raster, stats, options) {
  if (zones instanceof ZonalPlan) {
    if (zones.engine !== engine) throw new RangeError('the ZonalPlan belongs to another Skarve object');
    const { crs, reproject, invalid, include, layer, ...planOptions } = options ?? {};
    if (crs !== undefined || reproject !== undefined || invalid !== undefined || include !== undefined || layer !== undefined) {
      throw new RangeError('crs, reproject, invalid, include, and layer are fixed when prepareZones() builds a ZonalPlan');
    }
    return zones.zonalStats(raster, stats, planOptions);
  }
  const {
    bands, weights, weightsBand, nodata = [], crs, rasterCrs, reproject = false, invalid = 'error',
    include = [], layer, output = 'records', threads, signal, ...others
  } = options ?? {};
  for (const name of Object.keys(others)) throw new TypeError(`zonalStats has no option ${name}`);
  engine._assertReady(signal);
  const target = parseOutput(output);
  if (isRaster(zones) && !isRaster(raster)) {
    throw new TypeError('the zones come first and then the raster: zonalStats(zones, raster, stats)');
  }
  const hasWeightsRaster = isWeightsRaster(weights);
  if (weightsBand !== undefined && !hasWeightsRaster) {
    throw new RangeError('weightsBand is for weights from another raster; `weights` can itself be a number');
  }
  const own = engineOf(raster, weights);
  if (own && own !== engine) throw new RangeError('the source belongs to another Skarve object');
  const missing = (isList(nodata) ? [...nodata] : [nodata]).map(value => {
    if (typeof value !== 'number') throw new TypeError(`nodata cannot be ${textOf(value)}`);
    return value;
  });
  const numbers = value => (isList(value) ? Array.from(value) : value);

  const isGeojson = target.kind === 'geojson';
  const wanted = include === true || (typeof include === 'string' ? [include] : [...(include || [])]);
  if (!isPath(zones) && layer !== undefined && layer !== null) {
    throw new TypeError('layer needs the path of a file with zones');
  }
  const found = isPath(zones)
    ? await readFile(engine, pathOf(zones), wanted, { layer, withOutlines: isGeojson, threads, signal })
    : await readZones(engine, zones, wanted, signal);
  if (isGeojson && found.outlines?.some(zone => zone instanceof Uint8Array)) {
    throw new TypeError('for GeoJSON as output, the zones have to be GeoJSON, too, and not WKB');
  }

  const opened = [];
  try {
    if (crs !== undefined && crs !== null) {
      if (found.saysItsCrs) {
        const { same } = await engine.request({ op: 'compare_crs', from: found.crs, to: crs }, { signal });
        if (!same) throw new RangeError(`the zones are in ${found.crs}, and not in ${crs}`);
      }
      found.crs = crs;
    }
    const zonesCrs = found.crs ?? undefined;
    const own = { raster, weights: hasWeightsRaster ? weights : null, rasterCrs, zonesCrs, signal };
    const rasters = await open(engine, own, opened);
    found.given ??= toArrow(found.outlines);
    const toJson = zone => (zone instanceof Uint8Array ? { type: 'WKB', base64: Buffer.from(zone).toString('base64') } : zone);
    const { info, columns } = await measure(engine, {
      rasters: rasters.rasters,
      bands: isObject(bands) && !isList(bands)
        ? Object.fromEntries(Object.entries(bands).map(([name, some]) => [name, numbers(some)]))
        : numbers(bands),
      crs: zonesCrs,
      raster_crs: rasterCrs,
      statistics: typeof stats === 'string' ? stats.split(/[\s,]+/).filter(Boolean) : Array.from(stats),
      weights: hasWeightsRaster ? { source: rasters.weightsId, band: weightsBand } : weights,
      // NaN and infinity cannot be written in JSON, and always count as missing.
      nodata: missing.filter(Number.isFinite),
      reproject,
      invalid,
      threads,
      include: Object.keys(found.columns),
      zones: found.given ? undefined : found.outlines.map(toJson),
    }, found.given, signal);
    for (const warning of [...found.warnings, ...rasters.warnings, ...info.warnings]) {
      process.emitWarning(warning, 'SkarveWarning');
    }

    const all = { ...found.columns, ...Object.fromEntries(columns) }, names = Object.keys(all);
    if (target.kind === 'columns') {
      const { rows, touching, invalid, faults } = info;
      return { rows, columns: all, touching, invalid, faults };
    }
    const values = i => {
      const row = {};
      for (const name of names) row[name] = plain(all[name][i]);
      return row;
    };
    const record = isGeojson
      ? i => ({ type: 'Feature', geometry: found.outlineAt(i), properties: values(i) })
      : values;
    const collection = { type: 'FeatureCollection', ...(isGeojson && await crsMember(engine, found.crs ?? rasters.crs)) };
    if (target.path) {
      await writeFile(target.path, toText(target.suffix, info.rows, record, names, collection));
      return target.path;
    }
    const records = Array.from({ length: info.rows }, (_, i) => record(i));
    return isGeojson ? { ...collection, features: records } : records;
  } finally {
    found.given?.free();
    await engine._closeReaders(opened);
  }
}

let planSequence = 0;
const newPlanId = () => `__skarve_plan_${++planSequence}`;

async function measurePlan(engine, request, signal) {
  const table = newArrow();
  try {
    const text = JSON.stringify(request);
    const info = await engine._run((api, handle, done) => {
      api.zonalStatsPlan ??= api.lib.func('void *re_zonal_stats_plan(void *session, const char *request, void *array, void *schema)');
      api.zonalStatsPlan.async(handle, text, table.array, table.schema, done);
    }, { signal });
    return { info, columns: readColumns(table.array, table.schema) };
  } finally {
    table.free();
  }
}

/** Reusable compiled polygon coverage stencil bound to an exact pixel grid. */
export class ZonalPlan {
  #engine; #id; #info; #columns; #crs; #ownsEngine; #closed = false;
  constructor(engine, id, info, columns, crs, ownsEngine = false) {
    this.#engine = engine;
    this.#id = id;
    this.#info = info;
    this.#columns = columns;
    this.#crs = crs;
    this.#ownsEngine = ownsEngine;
  }
  get id() { return this.#id; }
  get info() { return { ...this.#info }; }
  get grid() { return { ...this.#info.grid }; }
  get tileSize() { return [...this.#info.tile_size]; }
  get retainedBytes() { return this.#info.retained_bytes; }
  get buildMs() { return this.#info.build_ms; }
  get rows() { return this.#info.rows; }
  get touching() { return this.#info.touching; }
  get includedColumns() { return Object.keys(this.#columns); }
  get engine() { return this.#engine; }
  get closed() { return this.#closed; }
  assertOpen() {
    if (this.#closed) throw new RasterEngineError('This ZonalPlan is closed; prepare or load a new plan before use.', 'CLOSED_HANDLE');
  }
  async zonalStats(raster, stats = ['count', 'min', 'max', 'mean'], options = {}) {
    this.assertOpen();
    const {
      bands, weights, weightsBand, nodata = [], rasterCrs, output = 'records', threads, signal, ...others
    } = options ?? {};
    for (const name of Object.keys(others)) throw new TypeError(`ZonalPlan.zonalStats has no option ${name}`);
    this.#engine._assertReady(signal);
    const target = parseOutput(output);
    if (target.kind === 'geojson') {
      throw new TypeError('output="geojson" is not supported on ZonalPlan; use "records", "columns", or a table file');
    }
    const hasWeightsRaster = isWeightsRaster(weights);
    if (weightsBand !== undefined && !hasWeightsRaster) {
      throw new RangeError('weightsBand is for weights from another raster; `weights` can itself be a number');
    }
    const own = engineOf(raster, weights);
    if (own && own !== this.#engine) throw new RangeError('the source belongs to another Skarve object');
    const missing = (isList(nodata) ? [...nodata] : [nodata]).map(value => {
      if (typeof value !== 'number') throw new TypeError(`nodata cannot be ${textOf(value)}`);
      return value;
    });
    const numbers = value => (isList(value) ? Array.from(value) : value);

    const opened = [];
    try {
      const rasters = await open(this.#engine, {
        raster, weights: hasWeightsRaster ? weights : null, rasterCrs, zonesCrs: this.#crs ?? undefined, signal,
      }, opened);
      const { info, columns } = await measurePlan(this.#engine, {
        plan: this.#id,
        rasters: rasters.rasters,
        bands: isObject(bands) && !isList(bands)
          ? Object.fromEntries(Object.entries(bands).map(([name, some]) => [name, numbers(some)]))
          : numbers(bands),
        raster_crs: rasterCrs,
        statistics: typeof stats === 'string' ? stats.split(/[\s,]+/).filter(Boolean) : Array.from(stats),
        weights: hasWeightsRaster ? { source: rasters.weightsId, band: weightsBand } : weights,
        nodata: missing.filter(Number.isFinite),
        threads,
        include: Object.keys(this.#columns),
      }, signal);
      for (const warning of [...rasters.warnings, ...info.warnings]) {
        process.emitWarning(warning, 'SkarveWarning');
      }
      const all = { ...this.#columns, ...Object.fromEntries(columns) }, names = Object.keys(all);
      if (target.kind === 'columns') {
        const { rows, touching, invalid, faults } = info;
        return { rows, columns: all, touching, invalid, faults };
      }
      const record = i => {
        const row = {};
        for (const name of names) row[name] = plain(all[name][i]);
        return row;
      };
      if (target.path) {
        await writeFile(target.path, toText(target.suffix, info.rows, record, names, {}));
        return target.path;
      }
      return Array.from({ length: info.rows }, (_, i) => record(i));
    } finally {
      await this.#engine._closeReaders(opened);
    }
  }
  async save(path, options = {}) {
    this.assertOpen();
    return this.#engine.request({ op: 'save_zonal_plan', plan: this.#id, path: pathOf(path) }, options);
  }
  async close() {
    if (this.#closed) return;
    this.#closed = true;
    try { await this.#engine.request({ op: 'close_zonal_plan', plan: this.#id }); } catch {}
    if (this.#ownsEngine) await this.#engine.close();
  }
  async [Symbol.asyncDispose]() { await this.close(); }
}

function validateMaxBytes(maxBytes) {
  if (maxBytes === undefined || maxBytes === null) return undefined;
  if (typeof maxBytes !== 'number' || !Number.isInteger(maxBytes) || maxBytes < 0) {
    throw new RangeError('maxBytes must be a non-negative integer');
  }
  return maxBytes;
}

/** Compile a reusable `ZonalPlan` on `engine`. */
export async function prepareZones(engine, zones, raster, options = {}, ownsEngine = false) {
  const {
    crs, rasterCrs, reproject = false, invalid = 'error', include = [], layer, tileSize, threads, maxBytes, signal, ...others
  } = options ?? {};
  for (const name of Object.keys(others)) throw new TypeError(`prepareZones has no option ${name}`);
  const checkedMaxBytes = validateMaxBytes(maxBytes);
  engine._assertReady(signal);
  if (isRaster(zones) && !isRaster(raster)) {
    throw new TypeError('the zones come first and then the raster: prepareZones(zones, raster)');
  }
  const own = engineOf(raster, null);
  if (own && own !== engine) throw new RangeError('the source belongs to another Skarve object');
  const wanted = include === true || (typeof include === 'string' ? [include] : [...(include || [])]);
  if (!isPath(zones) && layer !== undefined && layer !== null) {
    throw new TypeError('layer needs the path of a file with zones');
  }
  const found = isPath(zones)
    ? await readFile(engine, pathOf(zones), wanted, { layer, withOutlines: false, threads, signal })
    : await readZones(engine, zones, wanted, signal);
  const opened = [];
  try {
    if (crs !== undefined && crs !== null) {
      if (found.saysItsCrs) {
        const { same } = await engine.request({ op: 'compare_crs', from: found.crs, to: crs }, { signal });
        if (!same) throw new RangeError(`the zones are in ${found.crs}, and not in ${crs}`);
      }
      found.crs = crs;
    }
    const zonesCrs = found.crs ?? undefined;
    const rasters = await open(engine, { raster, weights: null, rasterCrs, zonesCrs, signal }, opened);
    if (rasters.rasters.length !== 1) throw new RangeError('prepareZones expects a single reference raster');
    found.given ??= toArrow(found.outlines);
    const toJson = zone => (zone instanceof Uint8Array ? { type: 'WKB', base64: Buffer.from(zone).toString('base64') } : zone);
    const planId = newPlanId();
    const persistedColumns = Object.entries(found.columns).map(([name, values]) => {
      validateColumnBigInts(name, values);
      const col = {
        name,
        values: Array.from(values, v => (typeof v === 'number' && !Number.isFinite(v) ? null : v ?? null)),
      };
      if (found.columnKinds?.[name]) col.kind = found.columnKinds[name];
      return col;
    });
    const request = stringifyJson({
      id: planId,
      raster: rasters.rasters[0].source,
      tile_size: tileSize ?? undefined,
      crs: zonesCrs,
      reproject,
      invalid,
      threads,
      max_bytes: checkedMaxBytes,
      columns: persistedColumns.length ? persistedColumns : undefined,
      zones: found.given ? undefined : found.outlines.map(toJson),
    });
    const info = await engine._run((api, handle, done) => {
      api.prepareZones ??= api.lib.func('void *re_prepare_zones(void *session, const char *request, uint64_t zones_array, uint64_t zones_schema)');
      api.prepareZones.async(handle, request, found.given?.array ?? 0n, found.given?.schema ?? 0n, done);
    }, { signal });
    for (const warning of [...found.warnings, ...rasters.warnings]) {
      process.emitWarning(warning, 'SkarveWarning');
    }
    return new ZonalPlan(engine, planId, info, found.columns, found.crs ?? rasters.crs, ownsEngine);
  } catch (error) {
    if (ownsEngine) await engine.close();
    throw error;
  } finally {
    found.given?.free();
    await engine._closeReaders(opened);
  }
}

/** Load and validate a persisted `SKZP` file on `engine`. */
export async function loadZonesPlan(engine, path, options = {}, ownsEngine = false) {
  const { maxBytes, signal, ...others } = options ?? {};
  for (const name of Object.keys(others)) throw new TypeError(`loadZonesPlan has no option ${name}`);
  const checkedMaxBytes = validateMaxBytes(maxBytes);
  const planId = newPlanId();
  try {
    const req = { op: 'load_zonal_plan', id: planId, path: pathOf(path), exact_integers: true };
    if (checkedMaxBytes !== undefined) req.max_bytes = checkedMaxBytes;
    const { columns: rawColumns = [], ...info } = await engine.request(req, { signal });
    const columns = Object.fromEntries(rawColumns.map(col => [col.name, hydrateColumn(col)]));
    return new ZonalPlan(engine, planId, info, columns, info.grid.crs === LOCAL_CRS ? null : info.grid.crs, ownsEngine);
  } catch (error) {
    if (ownsEngine) await engine.close();
    throw error;
  }
}


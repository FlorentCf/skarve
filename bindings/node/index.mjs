import koffi from 'koffi';
import { performance } from 'node:perf_hooks';
import { fileURLToPath } from 'node:url';
import { prepareBulk, bulkMemoryStats } from './bulk.mjs';
import { RasterEngineError, nativeApi, resolveLibrary } from './library.mjs';
import {
  engineOf,
  zonalStats as measureZones,
  prepareZones as compileZonesPlan,
  loadZonesPlan as readZonesPlan,
  ZonalPlan,
} from './zonal.mjs';
export { BULK_ABI_VERSION, BULK_LIMITS, bulkMemoryStats } from './bulk.mjs';
export { RasterEngineError } from './library.mjs';
export { ZonalPlan };

const MAX_REQUEST_BYTES = 64 * 1024 * 1024;
const MAX_SESSIONS = 4;
let liveSessions = 0;
// Those that belong to one call of `zonalStats`, and the calls that wait until there can be another.
let ownSessions = 0;
const waitingCalls = new Set();
const DEFAULT_STATISTICS = ['count', 'min', 'max', 'mean'];
const aborted = () => new RasterEngineError('Request cancelled', 'ABORTED');

function normalizeGeometry(geometry) {
  if (geometry instanceof Uint8Array) {
    return { type: 'WKB', base64: Buffer.from(geometry.buffer, geometry.byteOffset, geometry.byteLength).toString('base64') };
  }
  return geometry;
}

export function normalizeSourceSpec(spec) {
  if (typeof spec === 'string') return { location: spec };
  if (spec instanceof URL) return { location: spec.protocol === 'file:' ? fileURLToPath(spec) : spec.href };
  if (!spec || typeof spec !== 'object') return spec;
  const http = spec.http;
  if (!http || typeof http !== 'object') return spec;
  const hasSnake = Object.hasOwn(http, 'header_cache');
  const hasCamel = Object.hasOwn(http, 'headerCache');
  if (!hasSnake && !hasCamel) return spec;
  if (hasSnake && hasCamel) {
    throw new TypeError('Use http.header_cache or http.headerCache, not both');
  }
  const nextHttp = { ...http };
  const headerCache = hasSnake ? nextHttp.header_cache : nextHttp.headerCache;
  delete nextHttp.header_cache;
  delete nextHttp.headerCache;
  if (headerCache !== undefined && headerCache !== null) {
    if (nextHttp.header_cache_base64 !== undefined || nextHttp.header_cache_path !== undefined) {
      throw new TypeError('Specify at most one of http.header_cache, http.header_cache_base64, or http.header_cache_path');
    }
    if (headerCache instanceof Uint8Array) {
      nextHttp.header_cache_base64 = Buffer.from(headerCache.buffer, headerCache.byteOffset, headerCache.byteLength).toString('base64');
    } else if (typeof headerCache === 'string') {
      nextHttp.header_cache_path = headerCache;
    } else if (headerCache instanceof URL) {
      nextHttp.header_cache_path = headerCache.protocol === 'file:' ? fileURLToPath(headerCache) : headerCache.href;
    } else {
      throw new TypeError('http.header_cache must be a Uint8Array, Buffer, string, or URL');
    }
  }
  return { ...spec, http: nextHttp };
}

function normalizeJob(job) {
  if (!job || typeof job !== 'object') return job;
  let changed = false;
  let zones = job.zones;
  if (Array.isArray(zones)) {
    zones = zones.map(zone => {
      if (zone && zone.geometry instanceof Uint8Array) {
        changed = true;
        return { ...zone, geometry: normalizeGeometry(zone.geometry) };
      }
      return zone;
    });
  }
  let slices = job.slices;
  if (Array.isArray(slices)) {
    slices = slices.map(slice => {
      if (slice && slice.spec && typeof slice.spec === 'object') {
        const normalized = normalizeSourceSpec(slice.spec);
        if (normalized !== slice.spec) {
          changed = true;
          return { ...slice, spec: normalized };
        }
      }
      return slice;
    });
  }
  return changed ? { ...job, zones, slices } : job;
}

/** Persistent native session. One active request per session; no hidden queue. */
export class RasterEngine {
  #api; #handle; #pending = null; #closed = false; #closing = null; #cancelRequest = null;
  #sourceSequence = 0;
  #readerMetadata = new Map();
  lastTiming = null;
  constructor({ library } = {}) {
    if (liveSessions >= MAX_SESSIONS) throw new RasterEngineError(`At most ${MAX_SESSIONS} Node sessions may be live`, 'SESSION_LIMIT');
    this.#api = nativeApi(resolveLibrary(library));
    this.#handle = this.#api.create();
    if (!this.#handle) throw new RasterEngineError('Native session allocation failed');
    liveSessions++;
  }
  get busy() { return this.#pending !== null; }
  get closed() { return this.#closed; }
  /** Selected original typed values; strict default, explicit ordered nonnegative policy.
   * Snapshot ownership lasts through native completion, including abort/close.
   */
  async bulkReduce(windows, options = {}) {
    const { signal } = options;
    if (this.#closed) throw new RasterEngineError('Session is closed', 'CLOSED');
    if (this.busy) throw new RasterEngineError('Session is busy; await its current request', 'BUSY');
    if (signal?.aborted) throw aborted();
    if (!this.#api.bulk) {
      try { this.#api.bulk = this.#api.lib.func('int32_t re_bulk(void *session, const void *request, void *results, uint64_t result_capacity, void *metadata, void *error, uint64_t error_capacity)'); }
      catch (error) { throw new RasterEngineError(`This native artifact does not provide bulk ABI v1: ${error.message}`, 'BULK_UNAVAILABLE'); }
    }
    const started = performance.now();
    const snapshot = prepareBulk(windows, options);
    if (signal?.aborted) { snapshot.dispose(); throw aborted(); }
    const copied = performance.now();
    let returned = copied, decoded = copied, cancelRequested = false, cancelRepeater = null;
    const cancel = () => {
      cancelRequested = true;
      this.#api.cancel(this.#handle);
      // Covers abort while this call is still queued in the bounded FFI pool.
      cancelRepeater ??= setInterval(() => this.#api.cancel(this.#handle), 10);
      cancelRepeater.unref();
    };
    signal?.addEventListener('abort', cancel, { once: true });
    this.#cancelRequest = cancel;
    this.#pending = new Promise((resolve, reject) => {
      this.#api.bulk.async(this.#handle, ...snapshot.arguments, (error, status) => {
        returned = performance.now();
        try {
          if (error) throw error;
          if (signal?.aborted || cancelRequested) throw aborted();
          const result = snapshot.decode(status);
          decoded = performance.now();
          result.metadata.binding_timing_ms = { snapshot: copied - started, native_and_ffi: returned - copied, decode: decoded - returned, total: decoded - started };
          resolve(result);
        } catch (error) { reject(error instanceof RasterEngineError ? error : new RasterEngineError(error.message, error.code ?? 'BULK_ERROR')); }
      });
    });
    try { return await this.#pending; }
    finally {
      signal?.removeEventListener('abort', cancel);
      if (cancelRepeater !== null) clearInterval(cancelRepeater);
      snapshot.dispose();
      this.lastTiming = { op: 'bulk_reduce', snapshot: copied - started, native_and_ffi: returned - copied,
        decoding: Math.max(0, decoded - returned), copied_bytes: snapshot.payloadBytes, total: performance.now() - started,
        owned_bytes_after: bulkMemoryStats().owned_bytes };
      this.#pending = null; this.#cancelRequest = null;
    }
  }
  _assertReady(signal) {
    if (this.#closed) throw new RasterEngineError('Session is closed', 'CLOSED');
    if (this.busy) throw new RasterEngineError('Session is busy; await its current request', 'BUSY');
    if (signal?.aborted) throw aborted();
  }
  /** Run a native function, which `start` calls with the session and a callback for its answer. */
  async _run(start, { signal } = {}) {
    this._assertReady(signal);
    let repeater = null, isCancelled = false;
    const cancel = () => {
      isCancelled = true;
      this.#api.cancel(this.#handle);
      // A call that has not begun yet forgets that it was cancelled.
      repeater ??= setInterval(() => this.#api.cancel(this.#handle), 10);
      repeater.unref();
    };
    signal?.addEventListener('abort', cancel, { once: true });
    this.#cancelRequest = cancel;
    this.#pending = new Promise((resolve, reject) => {
      start(this.#api, this.#handle, (error, pointer) => {
        try {
          if (error) throw error;
          if (!pointer) throw new RasterEngineError('Native request returned a null pointer');
          const answer = JSON.parse(koffi.decode.string(pointer));
          if (isCancelled) throw aborted();
          if (!answer.ok) throw new RasterEngineError(answer.error, answer.refused ? 'INVALID_REQUEST' : undefined);
          resolve(answer.result);
        } catch (error) { reject(error); }
        finally { if (pointer) this.#api.freeString(pointer); }
      });
    });
    try { return await this.#pending; }
    finally {
      signal?.removeEventListener('abort', cancel);
      if (repeater !== null) clearInterval(repeater);
      this.#pending = null;
      this.#cancelRequest = null;
    }
  }
  /** Close readers, some of which perhaps were never opened. */
  async _closeReaders(ids) {
    for (const id of ids) {
      while (this.#pending) await this.#pending.catch(() => {});
      if (this.#closed) return;
      await this.closeReader(id).catch(() => {});
    }
  }
  request(request, options) { return this.#execute(request, options); }
  async #execute(request, { signal } = {}, binary = null) {
    if (this.#closed) throw new RasterEngineError('Session is closed', 'CLOSED');
    if (this.busy) throw new RasterEngineError('Session is busy; await its current request', 'BUSY');
    if (signal?.aborted) throw aborted();
    const started = performance.now();
    const json = JSON.stringify(request);
    if (typeof json !== 'string' || Buffer.byteLength(json, 'utf8') > MAX_REQUEST_BYTES) throw new RasterEngineError('Request exceeds 64 MiB', 'REQUEST_LIMIT');
    const encoded = performance.now();
    let cancelRepeater = null; let cancelRequested = false;
    const cancel = () => {
      cancelRequested = true;
      this.#api.cancel(this.#handle);
      // Cover an abort that races before native re_call starts and clears its flag.
      cancelRepeater ??= setInterval(() => this.#api.cancel(this.#handle), 10);
      cancelRepeater.unref();
    };
    signal?.addEventListener('abort', cancel, { once: true });
    this.#cancelRequest = cancel;
    this.#pending = new Promise((resolve, reject) => {
      const operation = binary ? this.#api.readWindow : this.#api.call;
      const args = binary ? [this.#handle, json, binary, binary.length] : [this.#handle, json];
      operation.async(...args, (ffiError, pointer) => {
        const returned = performance.now();
        let transferred = returned, parsed = returned, nativeTiming = null, responseBytes = 0;
        try {
          if (ffiError) throw ffiError;
          if (!pointer) throw new RasterEngineError('Native request returned a null pointer');
          const text = koffi.decode.string(pointer);
          transferred = performance.now(); responseBytes = Buffer.byteLength(text);
          const envelope = JSON.parse(text);
          parsed = performance.now(); nativeTiming = envelope.native_timing ?? null;
          if (signal?.aborted || cancelRequested) throw aborted();
          if (!envelope.ok) throw new RasterEngineError(envelope.error || 'Native request failed');
          if (binary) {
            const types = { byte: Uint8Array, int8: Int8Array, uint16: Uint16Array, int16: Int16Array, uint32: Uint32Array, int32: Int32Array, float32: Float32Array, float64: Float64Array };
            for (const band of envelope.result.bands) {
              const Type = types[band.scalarType];
              band.values = new Type(binary.buffer, binary.byteOffset + band.byteOffset, band.byteLength / Type.BYTES_PER_ELEMENT);
              band.mask = new Uint8Array(binary.buffer, binary.byteOffset + band.maskOffset, band.maskLength);
            }
          }
          resolve(envelope.result);
        } catch (error) { reject(error); }
        finally {
          if (pointer) this.#api.freeString(pointer);
          this.lastTiming = { encoding: encoded - started, native_and_ffi: returned - encoded, decoding: performance.now() - returned, ffi_copy: transferred - returned, parsing: parsed - transferred, free: performance.now() - parsed, native: nativeTiming, response_bytes: responseBytes, total: performance.now() - started };
        }
      });
    });
    try { return await this.#pending; }
    finally {
      signal?.removeEventListener('abort', cancel);
      if (cancelRepeater !== null) clearInterval(cancelRepeater);
      this.#pending = null; this.#cancelRequest = null;
    }
  }
  open(id, rasterOrPath, options) {
    const source = typeof rasterOrPath === 'string' ? { path: rasterOrPath } : { raster: rasterOrPath };
    return this.request({ op: 'open', id, ...source }, options);
  }
  compile(source, id, geometry, crs, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ ...nativeOptions, op: 'compile', source, id, geometry: normalizeGeometry(geometry), crs }, { signal });
  }
  measure(source, geometryOrPlan, options = {}) {
    const { signal, ...nativeOptions } = options;
    const selection = typeof geometryOrPlan === 'string' ? { plan: geometryOrPlan } : { geometry: normalizeGeometry(geometryOrPlan) };
    return this.request({ ...nativeOptions, ...selection, op: 'measure', source }, { signal });
  }
  prepare(source, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ ...nativeOptions, op: 'prepare', source }, { signal });
  }
  prepareFile(path, index, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ ...nativeOptions, op: 'prepare_file', path, index }, { signal });
  }
  measureFile(geometry, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ ...nativeOptions, op: 'measure_file', geometry: normalizeGeometry(geometry) }, { signal });
  }
  registerFile(id, path, options) { return this.request({ op: 'register_file', id, path }, options); }
  async registerSource(id, spec, options) {
    const result = await this.request({ op: 'register_source', id, spec: normalizeSourceSpec(spec) }, options);
    this.#readerMetadata.set(id, structuredClone(result.rawMetadata));
    return result;
  }
  async openSource(spec, { id = 'source', signal } = {}) {
    const metadata = await this.registerSource(id, normalizeSourceSpec(spec), { signal });
    return new Source(this, id, metadata);
  }
  infuse(source, { id, signal } = {}) {
    id ??= `__skarve_source_${++this.#sourceSequence}`;
    return this.openSource(source, { id, signal });
  }
  async infuseBuffer(descriptor, { id, signal } = {}) {
    this._assertReady(signal);
    if (new Uint8Array(new Uint16Array([1]).buffer)[0] !== 1 || (process.arch !== 'x64' && process.arch !== 'arm64')) {
      throw new RasterEngineError('infuseBuffer requires a 64-bit little-endian host (x64 or arm64)');
    }
    if (!descriptor || typeof descriptor !== 'object') throw new TypeError('infuseBuffer requires a descriptor object');
    const { width, height, transform, crs, bands, allowRotated = false } = descriptor;
    if (!Number.isSafeInteger(width) || width <= 0 || !Number.isSafeInteger(height) || height <= 0) {
      throw new RangeError('width and height must be positive safe integers');
    }
    if (!Array.isArray(transform) || transform.length !== 6 || !transform.every(v => typeof v === 'number')) {
      throw new TypeError('transform must be a 6-number affine array');
    }
    if (typeof crs !== 'string' || !crs.trim()) throw new TypeError('crs must be a non-empty string');
    if (!Array.isArray(bands) || bands.length < 1 || bands.length > 64) {
      throw new RangeError('bands must be an array of 1..64 band descriptors');
    }
    if (typeof allowRotated !== 'boolean') throw new TypeError('allowRotated must be a boolean');
    id ??= `__skarve_mem_${++this.#sourceSequence}`;

    const scalarCodes = new Map([
      [Uint8Array, 0], [Int8Array, 1], [Uint16Array, 2], [Int16Array, 3],
      [Uint32Array, 4], [Int32Array, 5], [Float32Array, 6], [Float64Array, 7],
    ]);
    const align8 = n => Math.ceil(n / 8) * 8;
    const chunks = [];
    let dataSize = 0;
    const pushBytes = bytes => {
      const offset = dataSize;
      dataSize += align8(bytes.byteLength);
      chunks.push({ bytes, offset });
      return offset;
    };
    const pushCString = str => {
      const buf = Buffer.from(`${str}\0`, 'utf8');
      return pushBytes(buf);
    };

    const crsOffset = pushCString(crs);
    const cells = width * height;
    const stagedBands = bands.map((b, idx) => {
      if (!b || typeof b !== 'object') throw new TypeError(`Band ${idx} must be an object`);
      let scalarType = null, TypeCtor = null;
      for (const [Ctor, code] of scalarCodes.entries()) {
        if (b.values instanceof Ctor) { scalarType = code; TypeCtor = Ctor; break; }
      }
      if (scalarType === null) throw new TypeError(`Band ${idx} values must be a supported TypedArray`);
      if (b.values.length !== cells) {
        throw new RangeError(`Band ${idx} values length ${b.values.length} does not match ${width}x${height} (${cells})`);
      }
      const sampleBytes = new Uint8Array(b.values.buffer, b.values.byteOffset, b.values.byteLength);
      const dataOff = pushBytes(sampleBytes);
      let maskOff = null, maskLen = 0;
      if (b.mask !== undefined && b.mask !== null) {
        if (!(b.mask instanceof Uint8Array) || b.mask.length !== cells) {
          throw new TypeError(`Band ${idx} mask must be a Uint8Array of length ${cells}`);
        }
        maskOff = pushBytes(b.mask);
        maskLen = b.mask.byteLength;
      }
      const hasNodata = b.nodata !== undefined && b.nodata !== null;
      if (hasNodata && typeof b.nodata !== 'number') throw new TypeError(`Band ${idx} nodata must be a number`);
      const scale = b.scale ?? 1.0;
      const offset = b.offset ?? 0.0;
      const unitOff = b.unit !== undefined && b.unit !== null ? pushCString(String(b.unit)) : null;
      const descOff = pushCString(String(b.description ?? ''));
      return {
        dataOff, dataLen: sampleBytes.byteLength, rowStride: width * TypeCtor.BYTES_PER_ELEMENT,
        maskOff, maskLen, maskStride: maskOff !== null ? width : 0,
        scalarType, hasNodata: hasNodata ? 1 : 0, nodata: hasNodata ? b.nodata : 0.0,
        scale, offset, unitOff, descOff,
      };
    });

    const headerOffset = 0;
    const bandsOffset = 96;
    const payloadBaseOffset = align8(bandsOffset + stagedBands.length * 96);
    const totalAlloc = payloadBaseOffset + dataSize;
    if (totalAlloc > 512 * 1024 * 1024) throw new RangeError('infuseBuffer staging payload exceeds 512 MiB');

    this.#api.registerMemory ??= this.#api.lib.func('void *re_register_memory_source(void *session, const char *id, uint64_t raster_ptr)');
    const cBlock = koffi.alloc('uint8_t', totalAlloc);
    if (!cBlock) throw new RasterEngineError('Native staging allocation failed');
    try {
      const base = koffi.address(cBlock);
      const mem = Buffer.from(koffi.view(cBlock, totalAlloc));
      mem.fill(0, 0, payloadBaseOffset);
      for (const chunk of chunks) mem.set(chunk.bytes, payloadBaseOffset + chunk.offset);
      const u64 = (off, v) => mem.writeBigUInt64LE(BigInt(v), off);
      const ptr = (off, rel) => u64(off, base + BigInt(rel));

      u64(headerOffset + 0, width);
      u64(headerOffset + 8, height);
      for (let i = 0; i < 6; i++) mem.writeDoubleLE(transform[i], headerOffset + 16 + i * 8);
      ptr(headerOffset + 64, payloadBaseOffset + crsOffset);
      ptr(headerOffset + 72, bandsOffset);
      u64(headerOffset + 80, stagedBands.length);
      mem.writeUInt32LE(0, headerOffset + 88); // SKARVE_MEMORY_MODE_COPY (safe across V8 GC)
      mem.writeUInt32LE(allowRotated ? 1 : 0, headerOffset + 92);

      stagedBands.forEach((sb, bi) => {
        const bo = bandsOffset + bi * 96;
        ptr(bo + 0, payloadBaseOffset + sb.dataOff);
        u64(bo + 8, sb.dataLen);
        u64(bo + 16, sb.rowStride);
        if (sb.maskOff !== null) ptr(bo + 24, payloadBaseOffset + sb.maskOff);
        u64(bo + 32, sb.maskLen);
        u64(bo + 40, sb.maskStride);
        mem.writeUInt32LE(sb.scalarType, bo + 48);
        mem.writeUInt32LE(sb.hasNodata, bo + 52);
        mem.writeDoubleLE(sb.nodata, bo + 56);
        mem.writeDoubleLE(sb.scale, bo + 64);
        mem.writeDoubleLE(sb.offset, bo + 72);
        if (sb.unitOff !== null) ptr(bo + 80, payloadBaseOffset + sb.unitOff);
        ptr(bo + 88, payloadBaseOffset + sb.descOff);
      });

      const register = (api, handle, done) => api.registerMemory.async(handle, id, base, done);
      const metadata = await this._run(register, { signal });
      this.#readerMetadata.set(id, structuredClone(metadata.rawMetadata));
      return new Source(this, id, metadata);
    } finally {
      koffi.free(cBlock);
    }
  }
  async closeReader(source, options) { const result = await this.request({ op: 'close_source', source }, options); this.#readerMetadata.delete(source); return result; }
  readWindowSource(source, request, options = {}) {
    if (this.#closed) throw new RasterEngineError('Session is closed', 'CLOSED');
    if (this.busy) throw new RasterEngineError('Session is busy', 'BUSY');
    if (options.signal?.aborted) throw aborted();
    if (new Uint8Array(new Uint16Array([1]).buffer)[0] !== 1) throw new Error('Typed window binding requires a little-endian host');
    if (!request || Object.keys(request).some(k => !['window', 'bands', 'maxBytes', 'workingBytes'].includes(k))) throw new TypeError('Unknown readWindow request field');
    const { window, bands, maxBytes = 64 << 20, workingBytes = 128 << 20 } = request;
    const raw = this.#readerMetadata.get(source);
    if (!raw) throw new Error('Source has no typed metadata; reopen with a compatible runtime');
    if (!Array.isArray(window) || window.length !== 4 || !window.every(n => Number.isSafeInteger(n) && n >= 0) || window[2] === 0 || window[3] === 0) throw new RangeError('Invalid window');
    // New native artifacts can partition a complete output window internally.
    // Older artifacts retain their declared per-read width.
    const maxWindowBands = raw.maxWindowBands ?? raw.maxReadBands;
    if (!Array.isArray(bands) || bands.length === 0 || bands.length > maxWindowBands || bands.length > 64 || new Set(bands).size !== bands.length || !bands.every(i => Number.isSafeInteger(i) && i >= 0 && i < raw.bands.length)) throw new RangeError('Invalid bands');
    if (!Number.isSafeInteger(maxBytes) || maxBytes < 1 || maxBytes > (64 << 20) || !Number.isSafeInteger(workingBytes) || workingBytes < 1 || workingBytes > (128 << 20)) throw new RangeError('Window budget exceeds cap');
    const widths = { byte: 1, int8: 1, uint16: 2, int16: 2, uint32: 4, int32: 4, float32: 4, float64: 8 };
    const cells = window[2] * window[3]; let bytes = 0;
    for (const band of bands) { bytes = Math.ceil(bytes / 8) * 8 + cells * (widths[raw.bands[band].scalarType] + 1); }
    if (!Number.isSafeInteger(bytes) || bytes > maxBytes) throw new RangeError('Window output budget exceeded');
    this.#api.readWindow ??= this.#api.lib.func('void *re_read_window(void *session, const char *control, void *output, uint64_t capacity)');
    const output = Buffer.alloc(bytes);
    return this.#execute({ source, window, bands, working_bytes: workingBytes }, options, output);
  }
  sourceInfo(source, options) { return this.request({ op: 'source_info', source }, options); }
  compileSource(source, output, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ op: 'compile_source', source, output, options: nativeOptions }, { signal });
  }
  async exportHeader(source, pathOrOptions, maybeOptions) {
    let path, opts;
    if (typeof pathOrOptions === 'string' || pathOrOptions instanceof URL) {
      path = pathOrOptions instanceof URL
        ? (pathOrOptions.protocol === 'file:' ? fileURLToPath(pathOrOptions) : pathOrOptions.href)
        : pathOrOptions;
      opts = maybeOptions ?? {};
    } else {
      opts = pathOrOptions ?? {};
      if (opts.path !== undefined && opts.path !== null) {
        path = opts.path instanceof URL
          ? (opts.path.protocol === 'file:' ? fileURLToPath(opts.path) : opts.path.href)
          : opts.path;
      }
    }
    const { signal, maxBytes, max_bytes, includeDirectory, include_directory } = opts;
    const maxVal = maxBytes ?? max_bytes;
    const includeDir = includeDirectory ?? include_directory ?? true;
    if (typeof includeDir !== 'boolean') {
      throw new TypeError('includeDirectory must be a boolean');
    }
    const req = { op: 'export_header', source, include_directory: includeDir };
    if (path !== undefined) req.path = path;
    if (maxVal !== undefined) {
      if (!Number.isSafeInteger(maxVal) || maxVal <= 0) {
        throw new RangeError('maxBytes must be a positive integer');
      }
      req.max_bytes = maxVal;
    }
    const result = await this.request(req, { signal });
    if (path === undefined) {
      return Buffer.from(result.header_base64, 'base64');
    }
    return result;
  }
  verifySkv(source, options) {
    const base = normalizeSourceSpec(source);
    const spec = typeof base === 'object' && base !== null ? { format: 'skv', ...base } : base;
    return this.request({ op: 'verify_skv', spec }, options);
  }
  measureSource(source, geometry, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ ...nativeOptions, op: 'measure_source', source, geometry: normalizeGeometry(geometry) }, { signal });
  }
  carvePartial(geometry, options = {}) {
    const { signal, metrics, ...nativeOptions } = options;
    if (metrics !== undefined) {
      if (Object.hasOwn(nativeOptions, 'statistics')) throw new TypeError('Use metrics or statistics, not both');
      nativeOptions.statistics = metrics;
    }
    if (nativeOptions.spec !== undefined) nativeOptions.spec = normalizeSourceSpec(nativeOptions.spec);
    return this.request({ ...nativeOptions, op: 'carve_partial', geometry: normalizeGeometry(geometry) }, { signal });
  }
  mergePartials(partials, options = {}) {
    return this.request({ op: 'merge_partials', partials }, options);
  }
  cleaveColumns(job, options = {}) {
    if (Object.hasOwn(job, 'metrics') || Object.hasOwn(job, 'bands')) {
      if (Object.hasOwn(job, 'metrics') && Object.hasOwn(job.options ?? {}, 'statistics')) {
        throw new TypeError('Use metrics or options.statistics, not both');
      }
      if (Object.hasOwn(job, 'bands') && Object.hasOwn(job.options ?? {}, 'bands')) {
        throw new TypeError('Use bands or options.bands, not both');
      }
      const { metrics, bands, ...rest } = job;
      const nextOpts = { ...job.options };
      if (metrics !== undefined) nextOpts.statistics = metrics;
      if (bands !== undefined) nextOpts.bands = bands;
      job = { ...rest, options: nextOpts };
    }
    return this.request({ op: 'cleave_columns', job: normalizeJob(job) }, options);
  }
  async inspectGeoParquet(location) {
    if (this.#closed) throw new RasterEngineError('Session is closed', 'CLOSED');
    if (!this.#api.inspectGeoParquet) {
      this.#api.inspectGeoParquet = this.#api.lib.func('void *re_inspect_geoparquet(const char *location)');
    }
    const ptr = this.#api.inspectGeoParquet(String(location));
    if (!ptr) throw new RasterEngineError('Native returned null');
    try {
      const env = JSON.parse(koffi.decode(ptr, 'char', -1));
      if (!env.ok) throw new RasterEngineError(env.error);
      return env.result;
    } finally {
      this.#api.freeString(ptr);
    }
  }
  async cleaveGeoParquet(job, options = {}) {
    const { signal } = options;
    if (this.#closed) throw new RasterEngineError('Session is closed', 'CLOSED');
    if (this.busy) throw new RasterEngineError('Session is busy; await its current request', 'BUSY');
    if (signal?.aborted) throw aborted();
    if (!this.#api.cleaveGeoParquet) {
      this.#api.cleaveGeoParquet = this.#api.lib.func('void *re_cleave_geoparquet(void *handle, const char *job_json, void *out_array, void *out_schema)');
    }
    const encoded = JSON.stringify(job);
    let cancelRepeater = null; let cancelRequested = false;
    const cancel = () => {
      cancelRequested = true;
      this.#api.cancel(this.#handle);
      cancelRepeater ??= setInterval(() => this.#api.cancel(this.#handle), 10);
      cancelRepeater.unref();
    };
    signal?.addEventListener('abort', cancel, { once: true });
    this.#cancelRequest = cancel;
    this.#pending = new Promise((resolve, reject) => {
      this.#api.cleaveGeoParquet.async(this.#handle, encoded, null, null, (err, ptr) => {
        try {
          if (err) throw err;
          if (!ptr) throw new RasterEngineError('Native returned null');
          const env = JSON.parse(koffi.decode(ptr, 'char', -1));
          if (signal?.aborted || cancelRequested) throw aborted();
          if (!env.ok) throw new RasterEngineError(env.error);
          resolve(env.result);
        } catch (e) { reject(e); }
        finally { if (ptr) this.#api.freeString(ptr); }
      });
    });
    try { return await this.#pending; }
    finally {
      signal?.removeEventListener('abort', cancel);
      if (cancelRepeater !== null) clearInterval(cancelRepeater);
      this.#pending = null; this.#cancelRequest = null;
    }
  }
  async queryGeoParquet(query, options = {}) {
    const { signal } = options;
    if (this.#closed) throw new RasterEngineError('Session is closed', 'CLOSED');
    if (this.busy) throw new RasterEngineError('Session is busy; await its current request', 'BUSY');
    if (signal?.aborted) throw aborted();
    if (!this.#api.queryGeoParquet) {
      this.#api.queryGeoParquet = this.#api.lib.func('void *re_query_geoparquet(void *handle, const char *query_json, void *out_array, void *out_schema)');
    }
    const payload = { ...query };
    if (payload.polygon !== undefined && payload.polygon !== null) {
      payload.polygon = normalizeGeometry(payload.polygon);
    }
    const encoded = JSON.stringify(payload);
    let cancelRepeater = null; let cancelRequested = false;
    const cancel = () => {
      cancelRequested = true;
      this.#api.cancel(this.#handle);
      cancelRepeater ??= setInterval(() => this.#api.cancel(this.#handle), 10);
      cancelRepeater.unref();
    };
    signal?.addEventListener('abort', cancel, { once: true });
    this.#cancelRequest = cancel;
    this.#pending = new Promise((resolve, reject) => {
      this.#api.queryGeoParquet.async(this.#handle, encoded, null, null, (err, ptr) => {
        try {
          if (err) throw err;
          if (!ptr) throw new RasterEngineError('Native returned null');
          const env = JSON.parse(koffi.decode(ptr, 'char', -1));
          if (signal?.aborted || cancelRequested) throw aborted();
          if (!env.ok) throw new RasterEngineError(env.error);
          resolve(env.result);
        } catch (e) { reject(e); }
        finally { if (ptr) this.#api.freeString(ptr); }
      });
    });
    try { return await this.#pending; }
    finally {
      signal?.removeEventListener('abort', cancel);
      if (cancelRepeater !== null) clearInterval(cancelRepeater);
      this.#pending = null; this.#cancelRequest = null;
    }
  }
  sumSelectedSource(source, request, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ ...nativeOptions, op: 'measure_ordered_source', source, request }, { signal });
  }
  sumSelected(profile, request, options = {}) {
    const { signal, access_class = 'unknown', ...nativeOptions } = options;
    return this.request({ ...nativeOptions, access_class, op: 'measure_ordered_profile', profile, request }, { signal });
  }
  registerIndex(source, id, index, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ ...nativeOptions, op: 'register_index', source, id, index }, { signal });
  }
  async openIndex(source, index, { id = 'index', ...options } = {}) {
    return new Index(this, source, id, await this.registerIndex(source, id, index, options));
  }
  indexInfo(id, options) { return this.request({ op: 'index_info', id }, options); }
  closeIndex(id, options) { return this.request({ op: 'close_index', id }, options); }
  measureSpherical(source, geometry, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ ...nativeOptions, op: 'measure_spherical', source, geometry: normalizeGeometry(geometry), mode: 'spherical_lonlat_straight_v1' }, { signal });
  }
  prepareSource(source, index, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ ...nativeOptions, op: 'prepare_source', source, index }, { signal });
  }
  async *batchPages(job, { id = 'batch', maxRows = 128, checkpoint, checkpointInterval = 1, signal } = {}) {
    if (!Number.isSafeInteger(checkpointInterval) || checkpointInterval < 1) throw new RangeError('checkpointInterval must be a positive safe integer');
    await this.request({ op: 'start_job', id, job: normalizeJob(job), ...(checkpoint ? { checkpoint } : {}) }, { signal });
    try {
      let pageNumber = 0;
      while (true) {
        pageNumber += 1;
        const page = await this.request({ op: 'next_job', id, max_rows: maxRows, include_checkpoint: pageNumber % checkpointInterval === 0 }, { signal });
        yield page;
        if (page.complete) break;
      }
    } finally {
      if (!this.closed) await this.request({ op: 'close_job', id });
    }
  }
  async *batch(job, options) {
    for await (const page of this.batchPages(job, options)) yield* page.rows;
  }
  cleave(job, options) {
    if (Object.hasOwn(job, 'metrics') || Object.hasOwn(job, 'bands')) {
      if (Object.hasOwn(job, 'metrics') && Object.hasOwn(job.options ?? {}, 'statistics')) {
        throw new TypeError('Use metrics or options.statistics, not both');
      }
      if (Object.hasOwn(job, 'bands') && Object.hasOwn(job.options ?? {}, 'bands')) {
        throw new TypeError('Use bands or options.bands, not both');
      }
      const { metrics, bands, ...rest } = job;
      const nextOpts = { ...job.options };
      if (metrics !== undefined) nextOpts.statistics = metrics;
      if (bands !== undefined) nextOpts.bands = bands;
      job = { ...rest, options: nextOpts };
    }
    return this.batchPages(job, options);
  }
  /** Statistics of the pixels in every zone. */
  async zonalStats(zones, raster, stats = DEFAULT_STATISTICS, options = {}) {
    return measureZones(this, zones, raster, stats, options);
  }
  /** Compile a reusable coverage stencil bound to a reference raster's pixel grid. */
  async prepareZones(zones, raster, options = {}) {
    return compileZonesPlan(this, zones, raster, options, false);
  }
  /** Load and validate a persisted `SKZP` coverage stencil into this engine session. */
  async loadZonesPlan(path, options = {}) {
    return readZonesPlan(this, path, options, false);
  }
  configureFileCache(bytes, options) { return this.request({ op: 'configure_file_cache', bytes }, options); }
  measureRegisteredFile(source, geometry, options = {}) {
    const { signal, ...nativeOptions } = options;
    return this.request({ ...nativeOptions, op: 'measure_registered_file', source, geometry: normalizeGeometry(geometry) }, { signal });
  }
  clearFileCache(options) { return this.request({ op: 'clear_file_cache' }, options); }
  closeFile(source, options) { return this.request({ op: 'close_file', source }, options); }
  closeSource(source, options) { return this.request({ op: 'close', source }, options); }
  stats(options) { return this.request({ op: 'stats' }, options); }
  cancel() { if (!this.#closed && this.busy) this.#cancelRequest?.(); }
  async close() {
    if (this.#closing) return this.#closing;
    if (this.#closed) return;
    this.#closed = true;
    this.#closing = (async () => {
      if (this.#pending) { this.#cancelRequest?.(); await this.#pending.catch(() => {}); }
      this.#api.drop(this.#handle);
      this.#handle = null;
      liveSessions--;
    })();
    return this.#closing;
  }
  async [Symbol.asyncDispose]() { await this.close(); }
}

/** Owned registered reader. closeSource remains the historical resident-raster alias. */
export class Source {
  constructor(engine, id, metadata) { this.engine = engine; this.id = id; this.metadata = metadata; this.closed = false; }
  assertOpen() { if (this.closed) throw new RasterEngineError("This handle is closed; open a new handle before use.", "CLOSED_HANDLE"); }
  inspect(options) { this.assertOpen(); return this.engine.sourceInfo(this.id, options); }
  metrics(options) { this.assertOpen(); return this.engine.request({ op: 'source_metrics', source: this.id }, options); }
  beginQuery(options) { this.assertOpen(); return this.engine.request({ op: 'begin_source_query', source: this.id }, options); }
  _beginVerifiedQuery({ renewBudget = true, ...options } = {}) { this.assertOpen(); return this.engine.request({ op: 'begin_verified_source_query', source: this.id, renew_budget: renewBudget }, options); }
  _endVerifiedQuery(options) { this.assertOpen(); return this.engine.request({ op: 'end_verified_source_query', source: this.id }, options); }
  /** Callback values are provisional. Failure closes this source; only a
   * successful final generation check releases the callback's complete result. */
  async withVerifiedQuery(action, options = {}) {
    try {
      await this._beginVerifiedQuery(options);
      const result = await action(this);
      await this._endVerifiedQuery(options);
      return result;
    } catch (error) { await this.close(); throw error; }
  }
  readWindow(request, options) { this.assertOpen(); return this.engine.readWindowSource(this.id, request, options); }
  measure(geometry, options) { this.assertOpen(); return this.engine.measureSource(this.id, geometry, options); }
  sumSelected(request, options) { this.assertOpen(); return this.engine.sumSelectedSource(this.id, request, options); }
  async zonalStats(zones, stats = DEFAULT_STATISTICS, options = {}) {
    this.assertOpen();
    return this.engine.zonalStats(zones, this, stats, options);
  }
  carve({ zone, metrics, ...options }) {
    this.assertOpen();
    if (zone === undefined) throw new TypeError('carve requires zone');
    if (options.reproject !== undefined && typeof options.reproject !== 'boolean') {
      throw new TypeError('reproject must be a boolean');
    }
    if (options.reproject && !options.crs) {
      throw new TypeError('reproject: true requires an explicit crs');
    }
    if (metrics !== undefined) {
      if (Object.hasOwn(options, 'statistics')) throw new TypeError('Use metrics or statistics, not both');
      options.statistics = metrics;
    }
    options.crs ??= this.metadata.metadata.grid.crs;
    return this.measure(zone, options);
  }
  carvePartial({ zone, metrics, shardWindow, ...options }) {
    this.assertOpen();
    if (zone === undefined) throw new TypeError('carvePartial requires zone');
    if (options.reproject !== undefined && typeof options.reproject !== 'boolean') {
      throw new TypeError('reproject must be a boolean');
    }
    if (options.reproject && !options.crs) {
      throw new TypeError('reproject: true requires an explicit crs');
    }
    if (shardWindow !== undefined) options.shard_window = shardWindow;
    options.crs ??= this.metadata.metadata.grid.crs;
    return this.engine.carvePartial(zone, { ...options, metrics, source: this.id });
  }
  prepare(index, options) { this.assertOpen(); return this.engine.prepareSource(this.id, index, options); }
  ward(index, options) { return this.prepare(index, options); }
  compile(output, options) { this.assertOpen(); return this.engine.compileSource(this.id, output, options); }
  exportHeader(pathOrOptions, options) { this.assertOpen(); return this.engine.exportHeader(this.id, pathOrOptions, options); }
  openIndex(index, options) { this.assertOpen(); return this.engine.openIndex(this.id, index, options); }
  async close() { if (!this.closed) { await this.engine.closeReader(this.id); this.closed = true; } }
  async [Symbol.asyncDispose]() { await this.close(); }
}

/** Statistics of the pixels in every zone, with a session of its own unless a raster is open already. */
export async function zonalStats(zones, raster, stats = DEFAULT_STATISTICS, options = {}) {
  const { library, ...others } = options ?? {}, { signal } = others;
  if (zones instanceof ZonalPlan) return zones.engine.zonalStats(zones, raster, stats, others);
  const open = engineOf(raster, others.weights);
  if (open) return open.zonalStats(zones, raster, stats, others);
  while (liveSessions >= MAX_SESSIONS && ownSessions > 0 && !signal?.aborted) {
    await new Promise(resolve => {
      waitingCalls.add(resolve);
      signal?.addEventListener('abort', resolve, { once: true });
    });
  }
  if (signal?.aborted) throw aborted();
  const engine = new RasterEngine({ library });
  ownSessions++;
  try {
    return await engine.zonalStats(zones, raster, stats, others);
  } finally {
    await engine.close();
    ownSessions--;
    for (const wake of waitingCalls) wake();
    waitingCalls.clear();
  }
}

/** Compile a reusable `ZonalPlan`, borrowing the source's session or owning a dedicated one. */
export async function prepareZones(zones, raster, options = {}) {
  const { library, ...others } = options ?? {};
  const open = engineOf(raster, null);
  if (open) return compileZonesPlan(open, zones, raster, others, false);
  const engine = new RasterEngine({ library });
  return compileZonesPlan(engine, zones, raster, others, true);
}

/** Load and validate a persisted `SKZP` `ZonalPlan` file. */
export async function loadZonesPlan(path, options = {}) {
  const { library, ...others } = options ?? {};
  const engine = new RasterEngine({ library });
  return readZonesPlan(engine, path, others, true);
}

/** Files that lie side by side, as one raster. Where several of them have a pixel, the first one
 * counts in which it is not missing. `options` are other parts of a source specification. */
export function mosaic(files, options = {}) {
  const paths = typeof files === 'string' || files instanceof URL ? [files] : [...files];
  const toPath = file => (!(file instanceof URL) ? file : file.protocol === 'file:' ? fileURLToPath(file) : file.href);
  return { locations: paths.map(toPath), ...options };
}

export { RasterEngine as Skarve, RasterEngine as Engine, RasterEngineError as SkarveError };
export default RasterEngine;

export class Index {
  constructor(engine, source, id, metadata) { this.engine = engine; this.source = source; this.id = id; this.metadata = metadata; this.closed = false; }
  assertOpen() { if (this.closed) throw new RasterEngineError("This handle is closed; open a new handle before use.", "CLOSED_HANDLE"); }
  inspect(options) { this.assertOpen(); return this.engine.indexInfo(this.id, options); }
  measure(geometry, options = {}) { this.assertOpen(); return this.engine.measureSource(this.source, geometry, { ...options, index_handle: this.id }); }
  async close() { if (!this.closed) { await this.engine.closeIndex(this.id); this.closed = true; } }
  async [Symbol.asyncDispose]() { await this.close(); }
}

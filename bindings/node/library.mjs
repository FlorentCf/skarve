// Finds and loads the library, which does all of the work.
import koffi from 'koffi';
import { existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { LIBRARY, finishedLibrary } from './platform.mjs';

const RUNTIME_HELP = 'If it was built with GDAL, it also needs GDAL 3.8 or later at run time (libgdal on Linux, `brew install gdal` on macOS, or the DLLs of GDAL on PATH on Windows).';
const libraries = new Map();

export class RasterEngineError extends Error {
  constructor(message, code = 'ENGINE_ERROR') { super(message); this.name = 'RasterEngineError'; this.code = code; }
}

export function nativeApi(filename) {
  if (libraries.has(filename)) return libraries.get(filename);
  let lib;
  try { lib = koffi.load(filename); }
  catch (error) {
    throw new RasterEngineError(`Skarve could not load its native runtime: ${error.message}. ${RUNTIME_HELP}`, 'NATIVE_RUNTIME');
  }
  const api = {
    lib,
    create: lib.func('void *re_new(void)'),
    call: lib.func('void *re_call(void *session, const char *request)'),
    freeString: lib.func('void re_free_string(void *text)'),
    cancel: lib.func('void re_cancel(void *session)'),
    drop: lib.func('void re_drop(void *session)'),
  };
  libraries.set(filename, api);
  return api;
}

export function resolveLibrary(explicit) {
  const filename = explicit || process.env.SKARVE_LIBRARY || process.env.RASTER_ENGINE_LIBRARY;
  if (filename) return filename;
  // Who builds it on their own machine, such as with GDAL, wants to use that one.
  const built = fileURLToPath(new URL(`./native/${process.platform}-${process.arch}/${LIBRARY}`, import.meta.url));
  if (existsSync(built)) return built;
  const finished = finishedLibrary();
  if (finished) return finished;
  const checkout = fileURLToPath(new URL(`../../target/release/${LIBRARY}`, import.meta.url));
  if (existsSync(checkout)) return checkout;
  throw new RasterEngineError(`Skarve has no library for ${process.platform}-${process.arch} here. npm installs it as the package @skarve/engine-${process.platform}-${process.arch}, unless optional dependencies are left out or package-lock.json is from another system. \`npm rebuild @skarve/engine\` builds it from source, which needs Rust.`, 'MISSING_LIBRARY');
}

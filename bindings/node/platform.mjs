// Which finished library fits this system. This needs no other package, also for `install.mjs`.
import { createRequire } from 'node:module';

const FILES = { win32: 'raster_engine.dll', darwin: 'libraster_engine.dylib' };
export const LIBRARY = FILES[process.platform] ?? 'libraster_engine.so';

/** The path of the library that npm has installed for this system, or undefined. */
export function finishedLibrary() {
  const { resolve } = createRequire(import.meta.url);
  const name = `@skarve/engine-${process.platform}-${process.arch}`;
  const found = [name, `${name}-musl`].flatMap(name => {
    try { return [resolve(`${name}/${LIBRARY}`)]; } catch { return []; }
  });
  // Some package managers install both for Linux. Only glibc says its version here.
  const isMusl = found.length > 1 && !process.report.getReport().header.glibcVersionRuntime;
  return found[isMusl ? 1 : 0];
}

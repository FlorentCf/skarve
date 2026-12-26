// Which finished library fits this system. This needs no other package, also for `install.mjs`.
import { readdirSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const FILES = { win32: 'raster_engine.dll', darwin: 'libraster_engine.dylib' };
export const LIBRARY = FILES[process.platform] ?? 'libraster_engine.so';

/** Whether this process runs on musl Linux. */
export function isMuslLinux() {
  if (process.platform !== 'linux') return false;
  try {
    const header = process.report?.getReport?.()?.header;
    if (header && typeof header === 'object') {
      if (header.glibcVersionRuntime) return false;
      if (typeof header.osName === 'string') return true;
    }
  } catch { /* fall through for runtimes without process.report */ }
  try {
    const maps = readFileSync('/proc/self/maps', 'utf8');
    if (maps.includes('musl')) return true;
    if (maps.includes('libc.so') || maps.includes('ld-linux')) return false;
  } catch { /* ignore */ }
  try {
    const libs = readdirSync('/lib');
    if (libs.some(name => name.startsWith('ld-musl-'))) return true;
  } catch { /* ignore */ }
  return false;
}

/** The npm package name that carries the prebuilt native library for this system. */
export function packageName() {
  return `@skarve/engine-${process.platform}-${process.arch}${isMuslLinux() ? '-musl' : ''}`;
}

/** The path of the library that npm has installed for this system, or undefined. */
export function finishedLibrary() {
  const { resolve } = createRequire(import.meta.url);
  try {
    return resolve(`${packageName()}/${LIBRARY}`);
  } catch {
    return undefined;
  }
}

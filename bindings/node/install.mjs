// npm runs this after it has installed Skarve. Most systems have a package with a finished library, and
// there is nothing to do. Otherwise, or if a build with GDAL is asked for, this builds the library
// from the Rust source in this package.
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, mkdirSync, readdirSync, rmSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { LIBRARY, finishedLibrary, isMuslLinux } from './platform.mjs';

const root = fileURLToPath(new URL('.', import.meta.url));
const system = `${process.platform}-${process.arch}`;
const destination = join(root, 'native', system);
const wantsOwn = asked('SKARVE_GDAL') || asked('SKARVE_PURE_RUST') || asked('SKARVE_GEOPARQUET');
if (!wantsOwn && (existsSync(join(destination, LIBRARY)) || finishedLibrary())) process.exit(0);
if (!/^(linux|darwin|win32)-(x64|arm64)$/.test(system)) {
  throw new Error(`Skarve supports Linux, macOS and Windows on x64 and arm64, and not ${system}`);
}
const sourceParent = join(root, 'native_source');
const sourceNames = existsSync(sourceParent)
  ? readdirSync(sourceParent).filter(name => name.startsWith('skarve-') && existsSync(join(sourceParent, name, 'Cargo.toml')))
  : [];
if (sourceNames.length !== 1) throw new Error('Skarve source package is incomplete: missing Rust crate');
const source = join(sourceParent, sourceNames[0]);
const env = {
  ...process.env,
  CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS ?? '2',
};
const pathKey = Object.keys(env).find(name => name.toLowerCase() === 'path') ?? 'PATH';
env[pathKey] = `${join(homedir(), '.cargo', 'bin')}${delimiter}${env[pathKey] ?? ''}`;

// Whether an environment variable says yes or no, or undefined if it says nothing.
function asked(name) {
  const value = (process.env[name] ?? '').toLowerCase();
  return value ? ['1', 'true', 'yes'].includes(value) : undefined;
}

// The version of the installed GDAL, '' if there is one of an unknown version, or undefined.
function findGdal() {
  if (env.GDAL_HOME || env.GDAL_INCLUDE_DIR || env.GDAL_LIB_DIR) return env.GDAL_VERSION ?? '';
  const result = spawnSync('gdal-config', ['--version'], { env, encoding: 'utf8' });
  return result.status === 0 ? result.stdout.trim() : undefined;
}

// The options for Cargo. This may also set the version of GDAL for its bindings.
function features() {
  const extra = asked('SKARVE_GEOPARQUET') ? ['geoparquet'] : [];
  if (asked('SKARVE_PURE_RUST')) {
    return extra.length ? ['--no-default-features', '--features', extra.join(',')] : ['--no-default-features'];
  }
  const version = asked('SKARVE_GDAL') === false ? undefined : findGdal();
  // Not a number if the version is not known, which is neither older nor newer.
  const [major, minor] = (version || '?').split('.').map(Number);
  const older = major < 3 || (major === 3 && minor < 8);
  if (version === undefined || older) {
    if (asked('SKARVE_GDAL')) {
      const found = version ? `found only ${version}` : 'did not find it';
      throw new Error(`Skarve needs GDAL 3.8 or later with its headers, and ${found}. Install libgdal-dev (Linux) or gdal (Homebrew), or build without SKARVE_GDAL=1.`);
    }
    console.error('Skarve is built without GDAL.');
    return ['--no-default-features', '--features', ['fast-codecs', ...extra].join(',')];
  }
  // The bindings for the last version they know also work with later ones.
  if (major === 3 && minor > 12) env.GDAL_VERSION ??= '3.12.0';
  return extra.length ? ['--features', extra.join(',')] : [];
}

function appendRustflags(extra) {
  const existing = env.CARGO_ENCODED_RUSTFLAGS !== undefined
    ? env.CARGO_ENCODED_RUSTFLAGS.split('\x1f').filter(Boolean)
    : (env.RUSTFLAGS ?? '').trim().split(/\s+/).filter(Boolean);
  env.CARGO_ENCODED_RUSTFLAGS = [...existing, ...extra].join('\x1f');
  delete env.RUSTFLAGS;
}

const cargo = spawnSync('cargo', ['--version'], { env, stdio: 'ignore' });
if (cargo.status !== 0) {
  const why = wantsOwn ? 'You asked for a build of Skarve on this machine.'
    : `There is no finished library of Skarve for ${system} here. If npm was told to leave out optional dependencies, or package-lock.json is from another system, change that and install again.`;
  throw new Error(`${why} Building it needs Rust: install rustup first.`);
}
const chosen = features();
const target = mkdtempSync(join(tmpdir(), 'skarve-node-native-'));
try {
  env.CARGO_TARGET_DIR = target;
  const extraFlags = [`--remap-path-prefix=${source}=skarve`];
  if (isMuslLinux()) extraFlags.push('-Ctarget-feature=-crt-static');
  appendRustflags(extraFlags);
  const cargoArgs = ['build', '--locked', '--release', '--lib', '-j', env.CARGO_BUILD_JOBS, ...chosen];
  const result = spawnSync('cargo', cargoArgs, { cwd: source, env, stdio: 'inherit' });
  if (result.status !== 0) throw new Error(`Skarve Rust build failed (exit ${result.status ?? 'signal'}). Its messages are above.`);
  const built = join(target, 'release', LIBRARY);
  if (!existsSync(built)) throw new Error(`Cargo did not produce ${LIBRARY}`);
  mkdirSync(destination, { recursive: true });
  copyFileSync(built, join(destination, LIBRARY));
} finally {
  rmSync(target, { recursive: true, force: true });
}

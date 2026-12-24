// Build Skarve from the included Rust source; registry archives carry no core binary.
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, mkdirSync, readdirSync, rmSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('.', import.meta.url));
const supportedPlatforms = new Set(['linux', 'darwin', 'win32']);
const supportedArches = new Set(['x64', 'arm64']);
if (!supportedPlatforms.has(process.platform) || !supportedArches.has(process.arch)) {
  throw new Error(`Unsupported platform ${process.platform}-${process.arch}; Skarve supports Linux, macOS, and Windows (x64/arm64)`);
}
const libName = process.platform === 'win32'
  ? 'raster_engine.dll'
  : process.platform === 'darwin'
    ? 'libraster_engine.dylib'
    : 'libraster_engine.so';
const prebuiltDestination = join(root, 'native', `${process.platform}-${process.arch}`, libName);
if (existsSync(prebuiltDestination)) {
  process.exit(0);
}
const sourceParent = join(root, 'native_source');
const sourceNames = existsSync(sourceParent)
  ? readdirSync(sourceParent).filter(name => name.startsWith('skarve-') && existsSync(join(sourceParent, name, 'Cargo.toml')))
  : [];
if (sourceNames.length !== 1) throw new Error('Skarve source package is incomplete: missing Rust crate');
const source = join(sourceParent, sourceNames[0]);
const env = {
  ...process.env,
  PATH: `${join(homedir(), '.cargo', 'bin')}${delimiter}${process.env.PATH ?? ''}`,
  CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS ?? '2',
};

// Whether an environment variable says yes or no, or undefined if it says nothing.
function asked(name) {
  const value = (env[name] ?? '').toLowerCase();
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
  if (asked('SKARVE_PURE_RUST')) return ['--no-default-features'];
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
    return ['--no-default-features', '--features', 'fast-codecs'];
  }
  // The bindings for the last version they know also work with later ones.
  if (major === 3 && minor > 12) env.GDAL_VERSION ??= '3.12.0';
  return [];
}

const cargo = spawnSync('cargo', ['--version'], { env, stdio: 'ignore', shell: process.platform === 'win32' });
if (cargo.status !== 0) throw new Error('Skarve needs Rust (cargo) to build from source; install rustup first');
const chosen = features();
const target = mkdtempSync(join(tmpdir(), 'skarve-node-native-'));
try {
  env.CARGO_TARGET_DIR = target;
  env.RUSTFLAGS = `${env.RUSTFLAGS ?? ''} --remap-path-prefix=${source}=skarve`.trim();
  const cargoArgs = ['build', '--locked', '--release', '--lib', '-j', env.CARGO_BUILD_JOBS, ...chosen];
  const result = spawnSync('cargo', cargoArgs,
    { cwd: source, env, stdio: 'inherit', shell: process.platform === 'win32' });
  if (result.status !== 0) throw new Error(`Skarve Rust build failed (exit ${result.status ?? 'signal'}). Its messages are above.`);
  const built = join(target, 'release', libName);
  if (!existsSync(built)) throw new Error(`Cargo did not produce ${libName}`);
  const destination = join(root, 'native', `${process.platform}-${process.arch}`);
  mkdirSync(destination, { recursive: true });
  copyFileSync(built, join(destination, libName));
} finally {
  rmSync(target, { recursive: true, force: true });
}

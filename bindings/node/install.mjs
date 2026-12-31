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
const pureRust = ['1', 'true', 'TRUE', 'yes', 'YES'].includes(process.env.SKARVE_PURE_RUST ?? '');
const geoparquet = ['1', 'true', 'TRUE', 'yes', 'YES'].includes(process.env.SKARVE_GEOPARQUET ?? '');
const env = {
  ...process.env,
  PATH: `${join(homedir(), '.cargo', 'bin')}${delimiter}${process.env.PATH ?? ''}`,
  CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS ?? '2',
  ...(pureRust ? { SKARVE_LIBDEFLATE: '0' } : {}),
};
function requireTool(command, args, help) {
  const result = spawnSync(command, args, { env, stdio: 'ignore', shell: process.platform === 'win32' });
  if (result.status !== 0) throw new Error(help);
}
requireTool('cargo', ['--version'], 'Skarve needs Rust (cargo) to build from source; install rustup first');
if (!pureRust && process.platform !== 'win32' && !env.GDAL_INCLUDE_DIR && !env.GDAL_HOME) {
  requireTool('gdal-config', ['--version'], 'Skarve needs GDAL 3.8+ development headers (e.g., libgdal-dev on Linux or `brew install gdal` on macOS), or set SKARVE_PURE_RUST=1');
}
if (!pureRust && process.platform !== 'win32' && !env.GDAL_VERSION) {
  const probe = spawnSync('gdal-config', ['--version'], { env, encoding: 'utf8' });
  if (probe.status === 0) {
    const parts = (probe.stdout ?? '').trim().split('.');
    const major = Number.parseInt(parts[0], 10);
    const minor = Number.parseInt(parts[1], 10);
    if (major === 3 && minor > 12) {
      env.GDAL_VERSION = '3.12.0';
    }
  }
}

const target = mkdtempSync(join(tmpdir(), 'skarve-node-native-'));
try {
  env.CARGO_TARGET_DIR = target;
  env.RUSTFLAGS = `${env.RUSTFLAGS ?? ''} --remap-path-prefix=${source}=skarve`.trim();
  const cargoArgs = ['build', '--locked', '--release', '--lib', '-j', env.CARGO_BUILD_JOBS];
  if (pureRust) cargoArgs.push('--no-default-features');
  if (geoparquet) cargoArgs.push('--features', 'geoparquet');
  const result = spawnSync('cargo', cargoArgs,
    { cwd: source, env, stdio: 'inherit', shell: process.platform === 'win32' });
  if (result.status !== 0) throw new Error(`Skarve Rust build failed (exit ${result.status ?? 'signal'}). Check Rust and GDAL 3.8+ development packages.`);
  const built = join(target, 'release', libName);
  if (!existsSync(built)) throw new Error(`Cargo did not produce ${libName}`);
  const destination = join(root, 'native', `${process.platform}-${process.arch}`);
  mkdirSync(destination, { recursive: true });
  copyFileSync(built, join(destination, libName));
} finally {
  rmSync(target, { recursive: true, force: true });
}

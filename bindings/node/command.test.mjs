import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { LIBRARY } from './platform.mjs';

const here = fileURLToPath(new URL('.', import.meta.url));
const command = join(here, 'cli.mjs');
const { version } = JSON.parse(readFileSync(join(here, 'package.json')));
const system = `${process.platform}-${process.arch}`;

function inFolder(work) {
  const folder = mkdtempSync(join(tmpdir(), 'skarve-command-'));
  try { return work(folder); } finally { rmSync(folder, { recursive: true, force: true }); }
}

function run(program, args, options) {
  const { status, stdout, stderr } = spawnSync(process.execPath, [program, ...args], { encoding: 'utf8', ...options });
  return { status, stdout, stderr };
}

test('the command answers, and its exit code says whether it worked', () => inFolder(cwd => {
  assert.match(run(command, ['--version']).stdout, new RegExp(`^skarve ${version} `));
  assert.deepEqual(run(command, ['nothing']), {
    status: 1, stdout: '', stderr: 'Error: unknown command nothing; run skarve --help\n',
  });
  writeFileSync(join(cwd, 'requests é.jsonl'), '{"op": "stats"}\n');
  const fromFile = run(command, ['session', 'requests é.jsonl'], { cwd });
  const fromPipe = run(command, ['session'], { input: '{"op": "stats"}\n' });
  for (const { status, stdout, stderr } of [fromFile, fromPipe]) {
    assert.deepEqual([status, stderr, JSON.parse(stdout).ok], [0, '', true]);
  }
}));

test('Ctrl-C ends the command at once', { skip: process.platform === 'win32' }, async () => {
  const child = spawn(process.execPath, [command, 'serve'], { stdio: ['pipe', 'pipe', 'inherit'] });
  const ended = new Promise(resolve => child.on('exit', (code, signal) => resolve(signal)));
  child.stdin.write('{"op": "stats"}\n');
  await new Promise(resolve => child.stdout.once('data', resolve));
  // It now waits for the next line, in the library.
  child.kill('SIGINT');
  assert.equal(await ended, 'SIGINT');
});

// What npm would install: `@skarve/engine`, and packages with a file in place of the library.
function install(folder, finished) {
  const scope = join(folder, 'node_modules/@skarve');
  mkdirSync(join(scope, 'engine'), { recursive: true });
  for (const name of ['cli.mjs', 'install.mjs', 'library.mjs', 'platform.mjs']) {
    cpSync(join(here, name), join(scope, 'engine', name));
  }
  // Only the search for the library is of interest here.
  mkdirSync(join(folder, 'node_modules/koffi'));
  writeFileSync(join(folder, 'node_modules/koffi/index.js'), 'exports.load = file => { throw new Error(file); };');
  for (const name of finished) {
    mkdirSync(join(scope, name));
    writeFileSync(join(scope, name, 'package.json'), JSON.stringify({ name: `@skarve/${name}`, version }));
    writeFileSync(join(scope, name, LIBRARY), '');
  }
  const env = { ...process.env };
  for (const name of ['SKARVE_LIBRARY', 'RASTER_ENGINE_LIBRARY', 'SKARVE_GDAL', 'SKARVE_PURE_RUST']) delete env[name];
  return { engine: join(scope, 'engine'), env };
}

test('the library is that of the package for this system, unless one was built here', () => inFolder(folder => {
  const { engine, env } = install(folder, [`engine-${system}`, 'engine-aix-ppc64']);
  const loaded = env => run(join(engine, 'cli.mjs'), ['--version'], { env }).stderr;
  assert.ok(loaded(env).includes(`${join(`engine-${system}`, LIBRARY)}. `));
  assert.ok(loaded({ ...env, SKARVE_LIBRARY: 'mine' }).includes(' mine. '));
  mkdirSync(join(engine, 'native', system), { recursive: true });
  writeFileSync(join(engine, 'native', system, LIBRARY), '');
  assert.ok(loaded(env).includes(`${join('native', system, LIBRARY)}. `));
}));

const onLinux = { skip: process.platform !== 'linux' };
test('some package managers install a library for glibc and one for musl', onLinux, () => inFolder(folder => {
  const { engine, env } = install(folder, [`engine-${system}`, `engine-${system}-musl`]);
  const { stderr } = run(join(engine, 'cli.mjs'), [], { env });
  const fits = process.report.getReport().header.glibcVersionRuntime ? system : `${system}-musl`;
  assert.ok(stderr.includes(`${join(`engine-${fits}`, LIBRARY)}. `));
}));

test('nothing is built if there is a finished library', () => inFolder(folder => {
  const { engine, env } = install(folder, [`engine-${system}`]);
  const script = join(engine, 'install.mjs');
  assert.deepEqual(run(script, [], { env }), { status: 0, stdout: '', stderr: '' });
  // These ask for a build, and it needs the source.
  for (const name of ['SKARVE_GDAL', 'SKARVE_PURE_RUST']) {
    assert.match(run(script, [], { env: { ...env, [name]: '1' } }).stderr, /missing Rust crate/);
  }
}));

test('without any library, the message says what to do', () => inFolder(folder => {
  const { engine, env } = install(folder, []);
  const { status, stderr } = run(join(engine, 'cli.mjs'), ['--version'], { env });
  assert.equal(status, 1);
  assert.match(stderr, new RegExp(`no library for ${system} here.*@skarve/engine-${system}.*npm rebuild @skarve/engine`));
}));

test('wrong-libc package is never loaded on Linux', onLinux, () => inFolder(folder => {
  const isGlibc = Boolean(process.report?.getReport?.()?.header?.glibcVersionRuntime);
  const wrong = isGlibc ? `engine-${system}-musl` : `engine-${system}`;
  const { engine, env } = install(folder, [wrong]);
  const { status, stderr } = run(join(engine, 'cli.mjs'), ['--version'], { env });
  assert.equal(status, 1);
  assert.match(stderr, /no library for /);
}));

test('SKARVE_GDAL rebuilds even if a native library already exists', () => inFolder(folder => {
  const { engine, env } = install(folder, []);
  mkdirSync(join(engine, 'native', system), { recursive: true });
  writeFileSync(join(engine, 'native', system, LIBRARY), '');
  const script = join(engine, 'install.mjs');
  assert.deepEqual(run(script, [], { env }), { status: 0, stdout: '', stderr: '' });
  assert.match(run(script, [], { env: { ...env, SKARVE_GDAL: '1' } }).stderr, /missing Rust crate/);
}));

test('large output over merged 2>&1 pipe does not fail with EAGAIN', { skip: process.platform === 'win32' }, () => {
  const lines = 1500;
  const input = '{"op": "stats"}\n'.repeat(lines);
  const result = spawnSync('sh', ['-c', '"$1" "$2" session 2>&1', '_', process.execPath, command], {
    input,
    encoding: 'utf8',
    maxBuffer: 10 * 1024 * 1024,
  });
  assert.equal(result.status, 0, result.stderr || result.stdout.slice(-200));
  const out = result.stdout.trim().split('\n');
  assert.equal(out.length, lines);
  assert.equal(JSON.parse(out[0]).ok, true);
  assert.equal(JSON.parse(out[lines - 1]).ok, true);
});

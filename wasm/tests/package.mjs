// The npm package @ricemath/fluid-network, as npm pack makes it: run with
//   node --test wasm/tests/package.mjs
// It needs the files of wasm/build-npm.sh (run first when the .wasm file is missing) and the
// recorded results of the wasm fixture_results example (made when RICEMATH_FLUID_NETWORK_RESULTS
// is not set). Offline: the tarball is installed with npm install --offline.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const js = join(root, 'wasm', 'js');
const wasmFile = 'ricemath_fluid_network_wasm.wasm';
const work = mkdtempSync(join(tmpdir(), 'fluid-network-npm-'));
const run = (command, args, cwd) => execFileSync(command, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });

let packed;
let installed;
let results;

before(async () => {
  if (!existsSync(join(js, wasmFile))) run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  const resultsFile = process.env.RICEMATH_FLUID_NETWORK_RESULTS;
  results = resultsFile
    ? await readFile(resultsFile, 'utf8')
    : run('cargo', ['run', '--quiet', '-p', 'ricemath-fluid-network-wasm', '--example', 'fixture_results'], root);
  [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], js));
  const app = join(work, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"private":true,"type":"module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed.filename)], app);
  installed = join(app, 'node_modules', '@ricemath', 'fluid-network');
});

after(() => rmSync(work, { recursive: true, force: true }));

test('wasm/build-npm.sh output is in wasm/js/', () => {
  for (const name of [wasmFile, 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) assert.ok(existsSync(join(js, name)), name);
});

test('package.json: public, version of the root Cargo.toml, files list', async () => {
  const pkg = JSON.parse(await readFile(join(js, 'package.json'), 'utf8'));
  assert.equal('private' in pkg, false);
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const version = cargo.match(/^version = "([^"]+)"$/m);
  assert.ok(version);
  assert.equal(pkg.version, version[1]);
  assert.equal(pkg.name, '@ricemath/fluid-network');
  assert.deepEqual([...pkg.files].sort(), [
    'LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'fluid-network.d.ts', 'fluid-network.js',
    'number-forms.js', 'number-forms.d.ts', 'number-inputs.js', wasmFile,
  ].sort());
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
  const repository = cargo.match(/^repository = "([^"]+)"$/m);
  assert.ok(repository);
  assert.ok(pkg.repository.url.includes(repository[1].replace(/^https:\/\//, '')));
  assert.equal(pkg.engines.node, '>=22');
});

test('package.json: repository, homepage, bugs and version name the root Cargo.toml repository', async () => {
  const pkg = JSON.parse(await readFile(join(js, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const repository = cargo.match(/^repository = "([^"]+)"$/m);
  assert.ok(repository, 'root Cargo.toml has no repository field');
  const base = repository[1];
  assert.equal(pkg.repository.url, `git+${base}.git`, 'field repository.url');
  assert.ok(pkg.homepage.startsWith(base), 'field homepage does not start with the Cargo.toml repository');
  assert.ok(pkg.bugs.url.startsWith(base), 'field bugs.url does not start with the Cargo.toml repository');
  const version = cargo.match(/^version = "([^"]+)"$/m);
  assert.ok(version, 'root Cargo.toml has no version field');
  assert.equal(pkg.version, version[1], 'field version does not equal the Cargo.toml version');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'field keywords is empty');
});

test('no file of the packed tarball names ricemath-fluid-network-rust', () => {
  const old = 'ricemath-fluid-network-rust';
  const archive = run('tar', ['-xzOf', join(work, packed.filename)], work);
  assert.equal(archive.includes(old), false, `a file of the tarball names ${old}`);
});

test('the tarball holds the .wasm file and only files of the "files" list', async () => {
  const pkg = JSON.parse(await readFile(join(js, 'package.json'), 'utf8'));
  // npm adds package.json to every package.
  const allowed = new Set([...pkg.files, 'package.json']);
  const paths = packed.files.map(f => f.path).sort();
  assert.ok(paths.includes(wasmFile));
  for (const path of paths) assert.ok(allowed.has(path), `unexpected file in the tarball: ${path}`);
  assert.deepEqual(paths, [...allowed].sort());
});

test('load() with no argument and load(bytes) from the installed package', async () => {
  const lines = results.trimEnd().split('\n').filter(line => line.startsWith('R\tf64\t'));
  assert.ok(lines.length > 0);
  const view = new DataView(new ArrayBuffer(8));
  const decode = text => text === '-' ? [] : text.split(',').map(x => {
    view.setBigUint64(0, BigInt(`0x${x}`), true);
    return view.getFloat64(0, true);
  });
  const bits = values => values.length ? values.map(x => {
    view.setFloat64(0, x, true);
    return view.getBigUint64(0, true).toString(16).padStart(16, '0');
  }).join(',') : '-';
  // The first recorded f64 case with status 0.
  const line = lines.map(l => l.split('\t')).find(fields => fields[6] === '0');
  assert.ok(line, 'no successful recorded case');
  const [, , fn, , input, expected] = line;
  const wrapper = await import(pathToFileURL(join(installed, 'fluid-network.js')).href);
  const m = await wrapper.load();
  const name = m.functionNames[Number(fn)];
  assert.equal(bits(m.f64.call(name, decode(input))), expected, name);
  const fromBytes = await wrapper.load(await readFile(join(installed, wasmFile)));
  assert.equal(bits(fromBytes.f64.call(name, decode(input))), expected, name);
  assert.equal(fromBytes.version, m.version);
});

test('import by the package name, then load() with no argument', () => {
  const app = join(installed, '..', '..', '..');
  const probe = join(app, 'probe.mjs');
  writeFileSync(probe, "import { load } from '@ricemath/fluid-network';\nconst m = await load();\nconsole.log(m.functionNames.length > 0 && typeof m.f64.reynolds);\n");
  assert.equal(run('node', [probe], app).trim(), 'function');
});

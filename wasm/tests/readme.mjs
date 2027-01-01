// The npm page wasm/js/README.md: run with
//   node --test wasm/tests/readme.mjs
// It builds the package files with wasm/build-npm.sh (always: an old .wasm file must not pass),
// installs the packed tarball offline, and runs the first Node example of the README in it.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const js = join(root, 'wasm', 'js');
const readme = readFileSync(join(js, 'README.md'), 'utf8');
const work = mkdtempSync(join(tmpdir(), 'fluid-network-readme-'));
const run = (command, args, cwd) => execFileSync(command, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });

after(() => rmSync(work, { recursive: true, force: true }));

const SECTIONS = [
  '# @ricemath/fluid-network, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Measured inputs', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
];
const OLD_NAME = 'ricemath-fluid-network-rust';

// Level 1 and 2 headings outside code blocks.
const headings = text => text.replace(/^```[^]*?^```$/gm, '').split('\n').filter(line => /^##? /.test(line));

// Link targets: inline links, reference definitions, <autolinks> and bare http URLs.
const links = text => [
  /\]\(\s*([^)\s]*)/g, /^\s*\[[^\]]+\]:\s*(\S+)/gm, /<([a-z]+:[^>\s]*)>/gi, /\b(http:\/\/[^\s)>`]*)/gi,
].flatMap(pattern => [...text.matchAll(pattern)].map(match => match[1]));

const oldNameLines = text => text.split('\n')
  .flatMap((line, i) => line.includes(OLD_NAME) ? [`line ${i + 1}: ${line}`] : []);

const checkOldName = text => assert.deepEqual(oldNameLines(text), [], `README names ${OLD_NAME}:\n${oldNameLines(text).join('\n')}`);

const section = (text, heading) => {
  const start = text.indexOf(`\n${heading}\n`);
  assert.ok(start >= 0, `no section ${heading}`);
  const body = text.slice(start + heading.length + 2);
  const end = body.indexOf('\n## ');
  return end < 0 ? body : body.slice(0, end);
};

test('the sections are in order', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('every link starts with https:// or is a # link', () => {
  const found = links(readme).filter(link => !link.startsWith('#'));
  assert.ok(found.some(link => link.startsWith('https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/wasm.md')));
  for (const link of found) assert.ok(link.startsWith('https://'), `link does not start with https://: ${link}`);
});

test('the link check finds relative and http links', () => {
  const sample = '[a](docs/wasm.md) [b](#errors)\n[c]: ../x.md\n<mailto:x@example.org> http://example.org\n';
  assert.deepEqual(links(sample), ['docs/wasm.md', '#errors', '../x.md', 'mailto:x@example.org', 'http://example.org']);
});

test(`no line names ${OLD_NAME}`, () => checkOldName(readme));

test('a line with the old repository name fails and is named', () => {
  const line = `See https://github.com/ricemath/${OLD_NAME}.`;
  assert.throws(() => checkOldName(`# title\n${line}\n`), error => error.message.includes(`line 2: ${line}`));
});

test('the Functions table names every export and member of the .d.ts file', () => {
  const types = readFileSync(join(js, 'fluid-network.d.ts'), 'utf8');
  const members = types.match(/^export interface Functions \{\n([^]*?)^\}/m);
  assert.ok(members);
  const names = [
    ...[...members[1].matchAll(/^ {2}(\w+)\(/gm)].map(match => match[1]),
    ...[...types.matchAll(/^export (?:const|class|function) (\w+)/gm)].map(match => match[1]),
  ];
  assert.ok(names.length > 3);
  const table = section(readme, '## Functions');
  for (const name of names) assert.match(table, new RegExp(`^\\| \\[?\`${name}\\b`, 'm'), `no table row for ${name}`);
});

test('the first Node example prints the output of its comments on the built package', () => {
  const block = section(readme, '## Quick start').match(/^```js\n([^]*?)^```$/m);
  assert.ok(block, 'no js block in ## Example (Node)');
  const expected = [...block[1].matchAll(/^\s*\/\/ Output: (.*)$/gm)].map(match => match[1]);
  assert.ok(expected.length > 0, 'the example has no "// Output:" comment');

  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { cwd: root, stdio: 'inherit', env: { ...process.env, CARGO_NET_OFFLINE: 'true' } });
  const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], js));
  const app = join(work, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"private":true,"type":"module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed.filename)], app);
  writeFileSync(join(app, 'example.mjs'), block[1]);
  assert.deepEqual(run('node', ['example.mjs'], app).trimEnd().split('\n'), expected);

  // Each example of a function section runs on the built package; its output must equal its comment.
  const functions = section(readme, '## Functions');
  const blocks = [...(functions + section(readme, '## Number types')).matchAll(/^```js\n([^]*?)^```$/gm)].map(match => match[1]).filter(code => code.includes('// Output: '));
  assert.ok(blocks.length >= 25, `only ${blocks.length} function examples`);
  for (const code of blocks) {
    const wanted = [...code.matchAll(/^\s*\/\/ Output: (.*)$/gm)].map(match => match[1]);
    writeFileSync(join(app, 'function.mjs'), `import { load } from '@ricemath/fluid-network';\nconst m = await load();\n${code}`);
    assert.deepEqual(run('node', ['function.mjs'], app).trimEnd().split('\n'), wanted, code);
  }
});

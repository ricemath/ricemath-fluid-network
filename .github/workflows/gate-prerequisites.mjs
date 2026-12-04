import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy',
  'prove', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine',
  'x86_64-w64-mingw32-gcc', 'eslint', 'prettier',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function runGate(options = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    copyFileSync(gate, join(root, 'tools/gate.sh'));
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    for (const tool of [...tools, 'python3']) {
      if (tool === options.missingTool) continue;
      let body = 'exit 0';
      if (tool === 'cargo') {
        body = `if [[ "$*" = 'fmt --version' || "$*" = 'clippy --version' ]]; then
  [[ "$1" != '${options.missingComponent ?? ''}' ]]; exit $?
fi
printf 'unexpected cargo invocation\\n' >&2
exit 73`;
      } else if (tool === 'rustup') {
        body = options.rustupFails ? 'exit 9' :
          `printf '%s\\n' ${targets.filter((target) => target !== options.missingTarget).map((target) => `'${target}'`).join(' ')}`;
      } else if (tool === 'perl' && options.missingModule) {
        body = `[[ "$1" != '-M${options.missingModule}' ]]`;
      }
      const path = join(bin, tool);
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    }
    for (const name of ['@types/node', 'typescript-eslint']) {
      if (name !== options.missingPackage) {
        mkdirSync(join(root, 'js/node_modules', name), { recursive: true });
      }
    }
    if (options.workflow !== undefined) {
      writeFileSync(join(root, '.github/workflows/ci.yml'), options.workflow);
    }
    return spawnSync('/bin/bash', ['tools/gate.sh'], {
      cwd: root,
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: join(root, 'js') },
      encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function failedBeforeBuild(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before builds`, () => {
    failedBeforeBuild(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it reports the missing target`, () => {
    failedBeforeBuild(runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('Given failing rustup, when the gate runs, then it reports target listing failure', () => {
  failedBeforeBuild(runGate({ rustupFails: true }), 'cannot list installed Rust targets');
});
for (const module of ['FFI::Platypus', 'Test2::V0']) {
  test(`Given no ${module}, when the gate runs, then it reports the missing Perl module`, () => {
    failedBeforeBuild(runGate({ missingModule: module }), `required Perl module ${module} is missing`);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`Given no ${name}, when the gate runs, then it reports the missing component`, () => {
    failedBeforeBuild(runGate({ missingComponent: component }), `required Rust component ${name} is not installed`);
  });
}
for (const name of ['@types/node', 'typescript-eslint']) {
  test(`Given no ${name}, when the gate runs, then it reports the missing package`, () => {
    failedBeforeBuild(runGate({ missingPackage: name }), `required JavaScript package ${name} is missing`);
  });
}
for (const line of [
  '      - uses: actions/checkout@v4',
  '      - uses: actions/checkout@0123456789abcdef0123456789abcdef01234567',
  '      uses: actions/checkout@v4',
]) {
  test(`Given an invalid action pin (${line.trim()}), when checked, then it fails`, () => {
    failedBeforeBuild(runGate({ workflow: `${line}\n` }), 'workflow action must use a full commit hash and tag');
  });
}
for (const workflow of [undefined,
  '      - uses: actions/checkout@0123456789abcdef0123456789abcdef01234567 # v4\n',
  '      uses: owner/repo/path@ABCDEF0123456789abcdef0123456789abcdef01 # v1\n',
]) {
  test(`Given ${workflow === undefined ? 'no workflow' : 'a full action pin'}, when checked, then builds can start`, () => {
    const result = runGate({ workflow });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.doesNotMatch(result.stderr, /gate: ERROR:/);
    assert.match(result.stdout, /workflow actions are pinned by full commit hash/);
    assert.match(result.stderr, /unexpected cargo invocation/);
  });
}

test('Given the gate steps, when inspected, then only repository-file skip paths remain', () => {
  const source = readFileSync(gate, 'utf8');
  const skips = source.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.equal(skips.length, 5);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (no C files|no JavaScript files|excel\/(manifest\.xml|tools\/addin\.mjs) is not present)/);
  }
  assert.doesNotMatch(source, /\bif (?:have(?:_go)?\b|xll_ready\b)|^(?:have(?:_go)?|xll_ready)\(\)|if.*(?:command -v|rustup target list)/m);
  assert.doesNotMatch(source, /CGO_ENABLED=0 go test/);
});

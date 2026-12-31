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
  'x86_64-w64-mingw32-gcc', 'eslint', 'prettier', 'maturin', 'R', 'Rscript',
  'python3', 'gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove',
  'qemu-aarch64', 'aarch64-linux-gnu-gcc', 'fpm', 'gfortran', 'cobc',
  'npm', 'java', 'javac', 'javadoc', 'jar', 'dotnet', 'kotlinc', 'php', 'swift',
  'gofmt', 'podchecker', 'readelf',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu'];
const adaTools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'AUnit'];

function runGate(options = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    copyFileSync(gate, join(root, 'tools/gate.sh'));
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    mkdirSync(join(root, 'gpr'));
    if (!options.missingAunit) writeFileSync(join(root, 'gpr/aunit.gpr'), '');
    for (const tool of tools) {
      if (tool === options.missingTool || options.missingTools?.includes(tool)) continue;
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
      } else if (tool === 'python3' && options.missingPythonModule) {
        body = `[[ "$*" != *'import ${options.missingPythonModule}'* ]]`;
      } else if (tool === 'Rscript' && options.missingRModule) {
        body = `[[ "$*" != *'library(${options.missingRModule})'* ]]`;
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
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: join(root, 'js'),
        GPR_PROJECT_PATH: join(root, 'gpr'), SKYBUILD_REVIEW_BASE: options.reviewBase ?? '' },
      encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function failedBeforeBuild(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before builds`, () => {
    failedBeforeBuild(runGate({ missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it reports the missing target`, () => {
    failedBeforeBuild(runGate({ missingTarget: target }),
      `MISSING TOOL: Rust target ${target}`);
  });
}
test('Given failing rustup, when the gate runs, then it reports target listing failure', () => {
  failedBeforeBuild(runGate({ rustupFails: true }), 'MISSING TOOL: rustup target list --installed');
});
for (const module of ['FFI::Platypus', 'Test2::V0']) {
  test(`Given no ${module}, when the gate runs, then it reports the missing Perl module`, () => {
    failedBeforeBuild(runGate({ missingModule: module }), `MISSING TOOL: Perl module ${module}`);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`Given no ${name}, when the gate runs, then it reports the missing component`, () => {
    failedBeforeBuild(runGate({ missingComponent: component }), `MISSING TOOL: Rust component ${name}`);
  });
}
for (const name of ['@types/node', 'typescript-eslint']) {
  test(`Given no ${name}, when the gate runs, then it reports the missing package`, () => {
    failedBeforeBuild(runGate({ missingPackage: name }), `MISSING TOOL: JavaScript package ${name}`);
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

function adaSteps(source) {
  const start = source.indexOf('\nada_before=');
  const end = source.indexOf('\nstep "C library:', start);
  assert.ok(start > 0 && end > start, 'Ada steps must precede the C library steps');
  return source.slice(start, end);
}

test('Given the gate scripts, when inspected, then no missing prerequisite can skip', () => {
  const source = readFileSync(gate, 'utf8');
  assert.doesNotMatch(source, /SKIPPED/);
  assert.deepEqual([...adaSteps(source).matchAll(/^ada_step (\S+)/gm)].map((match) => match[1]),
    adaTools.slice(0, -1));
  for (const language of ['kotlin', 'php', 'swift', 'vb']) {
    const script = readFileSync(new URL(`../../${language}/gate.sh`, import.meta.url), 'utf8');
    assert.doesNotMatch(script, /SKIPPED|exit 0/);
    assert.match(script, /MISSING TOOL:/);
  }
  assert.match(source, /export RICEMATH_REPO_TESTS=1/);
  assert.doesNotMatch(source, /CGO_ENABLED=0 go test/);
});

test('Given several missing tools, when starting a review gate, then all are named before any work', () => {
  const result = runGate({ missingTools: ['cargo', 'perl', 'python3', 'gcc'], reviewBase: 'a'.repeat(40) });
  for (const tool of ['cargo', 'perl', 'python3', 'gcc']) {
    failedBeforeBuild(result, `MISSING TOOL: ${tool}`);
  }
  assert.equal(result.stdout, '');
  assert.doesNotMatch(result.stderr, /command not found/);
});

for (const module of ['pip', 'pytest', 'yaml', 'venv']) {
  test(`Given no Python ${module}, when starting, then it fails before builds`, () => {
    failedBeforeBuild(runGate({ missingPythonModule: module }), `MISSING TOOL: Python module ${module}`);
  });
}
for (const module of ['testthat', 'codetools']) {
  test(`Given no R ${module}, when starting, then it fails before builds`, () => {
    failedBeforeBuild(runGate({ missingRModule: module }), `MISSING TOOL: R package ${module}`);
  });
}
test('Given no AUnit project, when starting, then it fails before builds', () => {
  failedBeforeBuild(runGate({ missingAunit: true }), 'MISSING TOOL: Ada project AUnit (aunit.gpr)');
});

for (const [language, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`Given no ${tool}, when the ${language} package gate runs, then it fails and names it`, () => {
    const root = mkdtempSync(join(tmpdir(), 'gate-package-prerequisites-'));
    try {
      const script = fileURLToPath(new URL(`../../${language}/gate.sh`, import.meta.url));
      const result = spawnSync('/bin/bash', [script], {
        env: { HOME: root, PATH: root }, encoding: 'utf8', timeout: 1000,
      });
      failedBeforeBuild(result, `MISSING TOOL: ${tool}`);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

test('Given no ruff, when the lint checker runs alone, then it reports the missing tool', () => {
  const script = fileURLToPath(new URL('../../tools/lint/check_lints.py', import.meta.url));
  const result = spawnSync('python3', ['-I', '-c',
    'import os, runpy, sys; os.environ["PATH"] = ""; sys.argv = [sys.argv[1]]; runpy.run_path(sys.argv[0], run_name="__main__")', script],
    { encoding: 'utf8', timeout: 5000 });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stdout + result.stderr, /MISSING TOOL: ruff/);
});

const repository = fileURLToPath(new URL('../../', import.meta.url));
const releaseStep = 'step "release files: CITATION.cff and .zenodo.json"';

function checkRelease(mutate = () => {}) {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf(releaseStep);
  assert.notEqual(start, -1, 'the gate must check release files');
  const end = source.indexOf('\nstep ', start + releaseStep.length);
  assert.notEqual(end, -1, 'the release check must be a separate gate step');
  const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    for (const name of ['CITATION.cff', '.zenodo.json']) {
      copyFileSync(join(repository, name), join(root, name));
    }
    mutate(root);
    return spawnSync('/bin/bash', ['-euc', `step() { :; }\n${source.slice(start, end)}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given real release files, when the gate checks them, then empty owner fields pass', () => {
  const result = checkRelease();
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const [file, field] of [
  ['CITATION.cff', 'doi'], ['CITATION.cff', 'orcid'], ['CITATION.cff', 'date-released'],
  ['.zenodo.json', 'doi'], ['.zenodo.json', 'publication_date'], ['.zenodo.json', 'orcid'],
]) {
  test(`Given a filled ${field} in ${file}, when the gate checks it, then it fails`, () => {
    const result = checkRelease((root) => {
      const path = join(root, file);
      if (file === 'CITATION.cff') {
        writeFileSync(path, `${readFileSync(path, 'utf8')}\n${field}: "filled"\n`);
      } else {
        const metadata = JSON.parse(readFileSync(path, 'utf8'));
        if (field === 'orcid') metadata.creators[0].orcid = 'filled';
        else metadata[field] = 'filled';
        writeFileSync(path, JSON.stringify(metadata));
      }
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

test('Given the CI workflow, when inspected, then it uses the shared image and runs setup before the gate', () => {
  const source = readFileSync(join(repository, '.github/workflows/ci.yml'), 'utf8');
  assert.match(source, /^name: gate$/m);
  assert.match(source, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(source, /^permissions:\n  contents: read$/m);
  assert.match(source, /^  gate:\n    runs-on: ubuntu-24\.04\n    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}$/m);
  const steps = [
    'uses: actions/checkout@',
    'fetch-depth: 0',
    'git config --global --add safe.directory',
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh',
  ];
  let previous = -1;
  for (const step of steps) {
    const position = source.indexOf(step);
    assert.ok(position > previous, `missing or out-of-order CI step: ${step}`);
    previous = position;
  }
  const actions = source.split('\n').filter((line) => /\buses:/.test(line));
  assert.equal(actions.length, 1);
  for (const action of actions) {
    assert.match(action, /uses: actions\/[a-z-]+@[a-f0-9]{40} # v[0-9.]+$/);
  }
});

for (const [label, mutate] of [
  ['malformed JSON', (root) => writeFileSync(join(root, '.zenodo.json'), '{')],
  ['a mismatched title', (root) => {
    const path = join(root, '.zenodo.json');
    const metadata = JSON.parse(readFileSync(path, 'utf8'));
    metadata.title = 'different';
    writeFileSync(path, JSON.stringify(metadata));
  }],
  ['a different Zenodo license', (root) => {
    const path = join(root, '.zenodo.json');
    const metadata = JSON.parse(readFileSync(path, 'utf8'));
    metadata.license = 'different';
    writeFileSync(path, JSON.stringify(metadata));
  }],
  ['a missing CFF version', (root) => {
    const path = join(root, 'CITATION.cff');
    writeFileSync(path, readFileSync(path, 'utf8').replace(/^cff-version:.*\n/m, ''));
  }],
  ['a missing CFF title', (root) => {
    const path = join(root, 'CITATION.cff');
    writeFileSync(path, readFileSync(path, 'utf8').replace(/^title:.*\n/m, ''));
  }],
  ['a different CFF license', (root) => {
    const path = join(root, 'CITATION.cff');
    writeFileSync(path, readFileSync(path, 'utf8').replace(/^license:.*$/m, 'license: "different"'));
  }],
]) {
  test(`Given ${label}, when release files are checked, then the gate fails`, () => {
    const result = checkRelease(mutate);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

test('Given explicitly empty CFF owner fields, when checked, then the gate passes', () => {
  const result = checkRelease((root) => {
    const path = join(root, 'CITATION.cff');
    writeFileSync(path, `${readFileSync(path, 'utf8')}\norcid: ""\ndoi: ""\ndate-released: ""\n`);
  });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

const packageStep = 'step "crates.io package: file list and size"';
let repositoryList;

function repositoryPackageList() {
  if (repositoryList === undefined) {
    const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: repository, encoding: 'utf8', timeout: 30000,
    });
    assert.equal(result.status, 0, result.stderr);
    repositoryList = result.stdout.split('\n').filter((line) => line !== '');
  }
  return repositoryList;
}

function checkPackage(list, exitCode = 0) {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf(packageStep);
  assert.notEqual(start, -1, 'the gate must check the crates.io package');
  const end = source.indexOf('\nstep ', start + packageStep.length);
  assert.notEqual(end, -1, 'the package check must be a separate gate step');
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeFileSync(join(root, 'list.txt'), list.map((line) => `${line}\n`).join(''));
    writeFileSync(join(bin, 'cargo'), `#!/bin/bash\ncat '${join(root, 'list.txt')}'\nexit ${exitCode}\n`);
    chmodSync(join(bin, 'cargo'), 0o755);
    return spawnSync('/bin/bash', ['-euc', `step() { :; }\n${source.slice(start, end)}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
      env: { PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given the package list of this repository, when the gate checks it, then it passes', () => {
  const result = checkPackage(repositoryPackageList());
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: ok, \d+ files, archive \d+ bytes$/m);
});

for (const [label, mutate, exitCode, message] of [
  ['an extra path', (list) => [...list, 'tools/gate.sh'], 0,
    /path not allowed in the package: tools\/gate\.sh/],
  ['no LICENSE-MIT', (list) => list.filter((path) => path !== 'LICENSE-MIT'), 0,
    /required path missing from the package: LICENSE-MIT/],
  ['a failing cargo', (list) => list, 1, /cargo package --list failed/],
]) {
  test(`Given ${label}, when the gate checks the package, then it fails`, () => {
    const result = checkPackage(mutate(repositoryPackageList()), exitCode);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, message);
  });
}

function checkReleaseWorkflow(source) {
  assert.match(source, /^name: release$/m);
  assert.match(source, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.match(source, /^permissions:\n  contents: read\n/m);
  assert.doesNotMatch(source, /secrets\./);
  assert.equal(source.match(/CARGO_REGISTRY_TOKEN:/g)?.length, 1);
  assert.match(source, /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  const check = source.slice(source.indexOf('\n  check:\n'), source.indexOf('\n  publish-crate:\n'));
  const publish = source.slice(source.indexOf('\n  publish-crate:\n'));
  assert.ok(check.length > 0 && publish.length > 0);
  assert.doesNotMatch(check, /id-token/);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  for (const text of ['cargo test --workspace --locked --release', 'test "${GITHUB_REF_NAME}" = "v${v}"',
    'cargo package --locked']) {
    assert.ok(check.includes(text), text);
  }
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^      id-token: write$/m);
  assert.match(publish, /id: exists/);
  assert.match(publish, /id: auth/);
  assert.match(publish, /^      - run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$/m);
  const actions = source.split('\n').filter((line) => /\buses:/.test(line));
  assert.equal(actions.length, 8);
  for (const action of actions) {
    assert.match(action, /uses: [a-z0-9-]+\/[a-z-]+@[a-f0-9]{40} # \S+$/);
  }
}

const releaseWorkflow = readFileSync(join(repository, '.github/workflows/release.yml'), 'utf8');
test('Given the release workflow, when inspected, then it publishes only from a tag with trusted publishing', () => {
  checkReleaseWorkflow(releaseWorkflow);
});

for (const [label, mutate] of [
  ['a stored secret', (source) => `${source}      - run: echo "${'$'}{{ secrets.CARGO_REGISTRY_TOKEN }}"\n`],
  ['id-token in the check job', (source) => source.replace(
    '  check:\n    runs-on: ubuntu-24.04\n',
    '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n',
  )],
  ['no environment', (source) => source.replace('    environment: crates-io\n', '')],
  ['the full gate in the check job', (source) => source.replace(
    '      - run: cargo fetch --locked\n',
    '      - run: nice -n 10 tools/gate.sh\n      - run: cargo fetch --locked\n',
  )],
]) {
  test(`Given the release workflow with ${label}, when inspected, then the workflow fails the check`, () => {
    const changed = mutate(releaseWorkflow);
    assert.notEqual(changed, releaseWorkflow);
    assert.throws(() => checkReleaseWorkflow(changed), assert.AssertionError);
  });
}

const setup = readFileSync(fileURLToPath(new URL('./gate-setup.sh', import.meta.url)), 'utf8');
test('Given the setup script, when inspected, then it fetches every tracked Cargo.lock', () => {
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
  assert.doesNotMatch(setup, /rustup|npm install|pip install|go install|apt-get/);
});

function checkMavenWorkflow(source) {
  assert.match(source, /tags: \['v\*'\]/);
  assert.match(source, /^  workflow_dispatch:/m);
  const publish = source.slice(source.indexOf('\n  publish:\n'));
  assert.match(publish, /needs: \[package, replay\]/);
  assert.match(publish, /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /if error.code != 404:/);
  assert.match(publish, /already exists on Maven Central; nothing to publish/);
  assert.match(publish, /::error::Maven Central publish requires/);
  assert.match(publish, /for file in verified-jars\/\*\.jar; do cmp/);
  for (const name of ['MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD',
    'MAVEN_GPG_PRIVATE_KEY', 'MAVEN_GPG_PASSPHRASE']) {
    assert.ok(publish.includes(`secrets.${name}`), name);
  }
  for (const line of source.split('\n').filter((line) => /^\s*(-\s*)?uses:/.test(line))) {
    assert.match(line, /uses: (?:actions\/[a-z-]+|dtolnay\/rust-toolchain)@[a-f0-9]{40} # .+/);
    assert.doesNotMatch(line, /uses: ricemath\//);
  }
  // Only the baseline entries that the Java package ships (no Windows on ARM64) are compared.
  const cFull = readFileSync(join(repository, '.github/workflows/c-release.yml'), 'utf8');
  const cSource = cFull.split(/(?=^ {10}- target: )/m)
    .filter((part) => !part.includes('- target: ') || (part.includes('level: baseline') && !part.includes('aarch64-pc-windows-msvc'))).join('');
  assert.deepEqual([...source.matchAll(/- target: (\S+)/g)].map((match) => match[1]),
    [...cSource.matchAll(/- target: (\S+)/g)].map((match) => match[1]));
  assert.deepEqual([...source.matchAll(/^            os: (\S+)/gm)].map((match) => match[1]),
    [...cSource.matchAll(/^            os: (\S+)/gm)].map((match) => match[1]));
  const replay = source.slice(source.indexOf('\n  replay:\n'), source.indexOf('\n  publish:\n'));
  for (const runner of [...cSource.matchAll(/^            os: (\S+)/gm)].map((match) => match[1])) {
    assert.ok(replay.includes(runner), runner);
  }
  assert.match(replay, /unset RICEMATH_FLUID_NETWORK_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH/);
  assert.match(replay, /-Djava.library.path= -cp/);
  assert.match(replay, /CoverageTest ReplayTest ErrorThreadTest/);
  assert.match(replay, /ErrorThreadTest missing-platform/);
  assert.equal((source.match(/mvn .* deploy/g) ?? []).length, 1);
  assert.ok(publish.includes("if: steps.version.outputs.exists == 'false'"));
}

const mavenWorkflow = readFileSync(join(repository, '.github/workflows/maven.yml'), 'utf8');
test('Given the Maven workflow, when inspected, then only verified v tags publish and actions are pinned', () => {
  checkMavenWorkflow(mavenWorkflow);
});
for (const [label, before, after] of [
  ['manual publishing', "github.event_name == 'push'", "github.event_name == 'workflow_dispatch'"],
  ['missing replay dependency', 'needs: [package, replay]', 'needs: [package]'],
  ['wrong environment', 'environment: maven-central', 'environment: other'],
  ['floating action', 'checkout@3d3c42e5aac5ba805825da76410c181273ba90b1', 'checkout@v7'],
  ['foreign workflow', 'actions/checkout@', 'ricemath/other/.github/workflows/build.yml@'],
  ['missing platform', '- target: aarch64-unknown-linux-gnu', '- target: unsupported'],
  ['unsafe retry', 'if error.code != 404:', 'if error.code != 500:'],
]) {
  test(`Given ${label}, when the Maven workflow is checked, then it fails`, () => {
    const changed = mavenWorkflow.replace(before, after);
    assert.notEqual(changed, mavenWorkflow);
    assert.throws(() => checkMavenWorkflow(changed), assert.AssertionError);
  });
}

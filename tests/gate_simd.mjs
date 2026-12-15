import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const source = readFileSync(new URL('../tools/gate.sh', import.meta.url), 'utf8');
const start = source.indexOf('step "aarch64 NEON kernels:');
const end = source.indexOf('\nstep ', start + 1);
assert.ok(start >= 0 && end > start);
const section = source.slice(start, end);

function run({ target = true, emulator = true, compiler = true, failure = '' } = {}) {
  return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', `
step() { :; }
rustup() { ${target ? "echo aarch64-unknown-linux-gnu" : "echo x86_64-unknown-linux-gnu"}; }
command() {
  case "$*" in
    '-v qemu-aarch64') return ${emulator ? 0 : 1} ;;
    '-v aarch64-linux-gnu-gcc') return ${compiler ? 0 : 1} ;;
    *) builtin command "$@" ;;
  esac
}
cargo() {
  printf 'cargo %s\\n' "$*"
  if [[ "$1" == '${failure}' ]]; then return 71; fi
  if [[ "$1" == test ]]; then
    [[ "$CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER" == aarch64-linux-gnu-gcc ]]
    [[ "$CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER" == 'qemu-aarch64 -L /usr/aarch64-linux-gnu' ]]
  fi
}
J='-j 2'
${section}
echo GATE GREEN
`], { encoding: 'utf8', timeout: 1000 });
}

for (const options of [{ emulator: false }, { compiler: false }, { target: false }]) {
  test(`Given missing ARM64 tools ${JSON.stringify(options)}, when gated, then skip once and continue`, () => {
    const result = run(options);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout.match(/SKIPPED:/g)?.length, 1);
    assert.doesNotMatch(result.stdout, /cargo test/);
    assert.match(result.stdout, /GATE GREEN\n$/);
    assert.equal(result.stdout.includes('cargo clippy'), options.target !== false);
  });
}

test('Given ARM64 tools, when gated, then lint and run both SIMD batch tests', () => {
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  assert.match(result.stdout, /cargo clippy .*--target aarch64-unknown-linux-gnu --features simd -- -D warnings/);
  assert.match(result.stdout, /cargo test .*--target aarch64-unknown-linux-gnu --features simd --test batch --test batch_simd/);
});

for (const failure of ['clippy', 'test']) {
  test(`Given failing ARM64 ${failure}, when gated, then propagate failure`, () => {
    const result = run({ failure });
    assert.equal(result.status, 71, result.stderr);
    assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
  });
}

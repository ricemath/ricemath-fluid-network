import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const block = gate.split('# ADA_GATE_BEGIN\n')[1].split('# ADA_GATE_END')[0];
const mocks = `
step() { :; }
fail() { printf '%s\\n' "$*" >&2; exit 1; }
command() {
  if [ "$1" = -v ]; then
    case "$2" in
      gprbuild|gnatformat|gnatcheck|gnatprove)
        [ "$2" != "$MISSING" ]; return $? ;;
    esac
  fi
  builtin command "$@"
}
nice() {
  shift 2
  case "$1" in
    target/ada/tests/bin/run_tests) echo 'AUNIT RUN';;
    *) "$@";;
  esac
}
gprbuild() { echo "BUILD $*"; }
gprls() { [ "$MISSING" != AUnit ]; }
gnatformat() { echo 'FORMAT'; return "\${FORMAT_STATUS:-0}"; }
gnatcheck() { echo "CHECK $*"; }
gnatprove() { echo "PROVE $*"; }
`;
function run(env = {}) {
  return spawnSync('/bin/bash', ['-c', `set -eu\n${mocks}\n${block}\necho 'GATE GREEN'`], {
    cwd: new URL('../../', import.meta.url),
    env: { ...process.env, MISSING: '', ...env }, encoding: 'utf8', timeout: 5000,
  });
}

test('Given no gprbuild, when Ada steps run, then all five skip and end green', () => {
  const result = run({ MISSING: 'gprbuild' });
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trim().split('\n'), [
    'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
    'SKIPPED: gnatprove', 'SKIPPED: AUnit', 'GATE GREEN',
  ]);
});
for (const tool of ['gnatformat', 'gnatcheck', 'gnatprove', 'AUnit']) {
  test(`Given no ${tool}, when Ada steps run, then only that step skips`, () => {
    const result = run({ MISSING: tool });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.match(/SKIPPED: .*/g), [`SKIPPED: ${tool}`]);
  });
}
test('Given all tools, when Ada steps run, then build, proof and tests execute', () => {
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /BUILD -p -j2 -P ada\/ricemath_fluid_network.gpr/);
  assert.match(result.stdout, /PROVE .*--level=2.*--mode=silver/);
  assert.match(result.stdout, /AUNIT RUN/);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
});
test('Given a format failure, when Ada steps run, then the gate fails', () => {
  const result = run({ FORMAT_STATUS: '23' });
  assert.equal(result.status, 23);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});

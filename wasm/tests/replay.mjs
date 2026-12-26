import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, FluidNetworkError, STATUS } from '../js/fluid-network.js';

const module = await WebAssembly.compile(await readFile(process.argv[3] ?? 'target/wasm/ricemath_fluid_network_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [
  { module: 'env', name: 'rm_fluidnetwork_host_call', kind: 'function' },
]);
const helper = await load(module);
let args, precision;
const m = await load(module, { hostCall(slot, q) {
  let pos = 1 + args[0] * 2;
  pos += 1 + args[pos];
  const pipe = args.slice(pos + 1 + Math.floor(slot / 2) * 7, pos + 8 + Math.floor(slot / 2) * 7);
  return helper[precision].call('pipe_loss', [0, 0, pipe, q])[slot % 2];
} });
const view = new DataView(new ArrayBuffer(8));
const bits = values => values.length ? values.map(x => {
  view.setFloat64(0, x, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
}).join(',') : '-';
const decode = text => text === '-' ? [] : text.split(',').map(x => {
  assert.match(x, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${x}`), true);
  return view.getFloat64(0, true);
});
let count = 0, differences = 0, ended = false;
const seen = new Set();
for (const line of (await readFile(process.argv[2] ?? 'target/wasm/fixture_results.tsv', 'utf8')).trimEnd().split('\n')) {
  assert.equal(ended, false, 'data after END');
  if (line.startsWith('END ')) {
    assert.equal(Number(line.slice(4)), count, 'END count');
    ended = true;
    continue;
  }
  const fields = line.split('\t');
  assert.equal(fields.length, 8);
  const [tag, type, fn, id, input, expected, code, field] = fields;
  assert.equal(tag, 'R');
  assert.ok(type === 'f64' || type === 'f32');
  assert.equal(Number(id), count, 'case sequence');
  const name = m.functionNames[Number(fn)];
  assert.ok(name, 'unknown function number');
  seen.add(`${type}:${fn}`);
  precision = type; args = decode(input);
  let result = [], status = 0, detail = '-';
  try { result = m[type].call(name, args); }
  catch (error) {
    assert.ok(error instanceof FluidNetworkError);
    assert.notEqual(error.status, 100, `${id}: BadCall`);
    status = error.status; detail = error.input || '-';
  }
  if (bits(result) !== expected || status !== Number(code) || detail !== field) {
    if (differences < 20) console.error(`${type} ${name} case ${id}: ${status}/${detail}/${bits(result)} != ${code}/${field}/${expected}`);
    differences += 1;
  }
  count += 1;
}
assert.ok(ended, 'missing END');
for (const type of ['f64', 'f32']) {
  // The Controls functions have no fixture row; capi/tests/controls.rs compares them with Rust.
  // The X31 quality and tank event functions have no fixture row; capi/tests/x31_quality_tank_events.rs compares them with Rust.
  // The X32 .inp section functions have no fixture row; capi/tests/x32_inp_sections.rs compares them with Rust.
  // The X33 functions have no fixture row; capi/tests/x33_solver_laws.rs and the Rust tests of wasm/src/lib.rs compare them with Rust.
  // The tank curve runs have no fixture row; wasm/tests/eps_curve.mjs compares them with tests/data/eps_curve.tsv.
  const x34 = new Set(['eps_run_curve_euler', 'eps_run_curve_trap']);
  const x33 = new Set(['hazen_williams_loss_rhw', 'darcy_weisbach_loss_cw', 'sparse_pcg_solve']);
  const x32 = new Set(['inp_pattern_read', 'inp_curve_read', 'inp_pump_read', 'inp_valve_read', 'inp_times_read', 'inp_length_factor', 'inp_diameter_factor', 'inp_convert_si', 'inp_write']);
  const x31 = new Set(['bulk_decay', 'wall_rate_first_order', 'node_mix', 'pipe_travel_time', 'pipe_step_outlet_lag', 'tank_cmix_step', 'tank_fifo_outflow', 'tank_lifo_outflow', 'tank_event_time_lin', 'curve_tank_event_time_lin', 'event_step']);
  m.functionNames.forEach((name, i) => assert.ok(name.startsWith('controls_apply_') || x31.has(name) || x32.has(name) || x33.has(name) || x34.has(name) || seen.has(`${type}:${i}`), `missing ${type} function ${i}`));
  const api = m[type];
  assert.equal(bits([api.reynolds(0.1, 0.2, 1e-6)]), bits(api.call('reynolds', [0.1, 0.2, 1e-6])));
  const pair = api.emitterFlow(0.1, 0.5, 20);
  assert.equal(bits([pair.flow, pair.slope]), bits(api.call('emitter_flow', [0.1, 0.5, 20])));
  const curve = api.pumpCurveOnePoint(0.1, 20);
  assert.equal(bits([curve.h0, curve.r, curve.c]), bits(api.call('pump_curve_one_point', [0.1, 20])));
}
const thrown = (api, name, callArgs) => {
  try { api.call(name, callArgs); } catch (error) { return error; }
  return assert.fail(`${name}: no error`);
};
for (const type of ['f64', 'f32']) {
  const api = m[type];
  // Reachable core errors: the status carries the C kind in its low byte; code is its name.
  for (const [name, callArgs, status, input] of [
    ['emitter_flow', [-1, 0.5, 20], 257, 'coefficient'],
    ['reynolds', [0.1, 0, 1e-6], 513, 'diameter'],
    ['hazen_williams_loss', [0.1, -1, 0.2, 100], 513, 'length'],
  ]) {
    const error = thrown(api, name, callArgs);
    assert.ok(error instanceof FluidNetworkError, `${type} ${name}`);
    assert.equal(error.name, 'FluidNetworkError');
    assert.equal(error.status, status, `${type} ${name} status`);
    assert.equal(error.code, 'invalid_input', `${type} ${name} code`);
    assert.equal(error.input, input, `${type} ${name} input`);
    assert.equal(typeof error.reason, 'string');
    assert.ok(error.message.includes(error.code) && error.message.includes(input), `${type} ${name} message`);
  }
  // The other reachable core kinds (Singular, NoConvergence, NoValue, Parse), one witness each.
  // Network of gga_solve: junction 0 fed by fixed-head node 1 through one open pipe; the loss
  // callback is the host of this file (slot 0 reads the pipe from `args`). Test numbers only.
  const network = (maxIterations) => [1, 0, 0.01, 1, 50, 1, 1, 0, 100, 0.2, 100, 0, 1,
    0, 1e-12, maxIterations, 4, 0, 0, 0, 0, 1, 0, 0];
  // An overflow of the result type: the f32 inputs are finite in f32, the f64 ones in f64.
  const overflow = type === 'f64' ? [1e300, 1e-10, 1e-10] : [1e30, 1e-30, 1e-30];
  for (const [name, callArgs, status, code, input, reason] of [
    ['ldlt_solve', [1, 0, 0], STATUS.SINGULAR, 'singular', 'junction', 'junction has no path to a fixed-head node'],
    ['gga_solve', network(1), STATUS.NO_CONVERGENCE, 'no_convergence', 'iterations', 'iteration did not converge'],
    ['reynolds', overflow, STATUS.NO_VALUE, 'no_value', '', 'a result is not a finite value of the type'],
    ['inp_counts', [...new TextEncoder().encode('x\n')], STATUS.PARSE, 'parse', 'line', 'data before section'],
  ]) {
    precision = type; args = callArgs;
    const error = thrown(api, name, callArgs);
    assert.ok(error instanceof FluidNetworkError, `${type} ${name}`);
    assert.equal(error.name, 'FluidNetworkError');
    assert.equal(error.status, status, `${type} ${name} status`);
    assert.equal(error.code, code, `${type} ${name} code`);
    assert.equal(error.input, input, `${type} ${name} input`);
    assert.equal(error.reason, reason, `${type} ${name} reason`);
    assert.ok(error.message.includes(code) && error.message.includes(reason), `${type} ${name} message`);
  }
  // Control: the same network with a larger iteration limit converges, so the limit made the error.
  precision = type; args = network(50);
  assert.equal(api.call('gga_solve', args).length, 4, `${type} gga_solve control`);
  // Invalid dispatch: an unknown function name is BAD_CALL, with no detail record read.
  const bad = thrown(api, 'no_such_function', []);
  assert.ok(bad instanceof FluidNetworkError);
  assert.equal(bad.status, STATUS.BAD_CALL);
  assert.equal(bad.code, 'bad_call');
  assert.equal(bad.input, 'name');
  assert.equal(bad.reason, 'unknown function');
}
// Unreachable statuses (panic, unknown, null pointer) are distinct values from BAD_CALL and from
// every reachable core status; the module cannot raise them here, so only the table is checked.
assert.deepEqual([STATUS.NULL_POINTER, STATUS.PANIC, STATUS.UNKNOWN_ERROR, STATUS.BAD_CALL], [6, 7, 8, 100]);
assert.equal(new Set(Object.values(STATUS)).size, Object.keys(STATUS).length);
const synthetic = new FluidNetworkError(STATUS.PANIC, 'PANIC', 'x', 'y');
assert.equal(synthetic.status, 7);
assert.notEqual(synthetic.status, STATUS.BAD_CALL);
assert.notEqual(synthetic.status, STATUS.UNKNOWN_ERROR);
assert.equal(differences, 0, 'fixture differences');
console.log(`wasm replay: ${count} fixture rows with equal bits`);

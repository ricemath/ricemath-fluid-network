// JavaScript wrapper of the fluid-network WebAssembly module (ES module, Node 22 and browsers).
// Hydraulic calculations come from the module. See docs/wasm.md.
import { withNumberForms } from './number-forms.js';

/** Status codes: the C error kinds and the status of a malformed call. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  SINGULAR: 2,
  NO_CONVERGENCE: 3,
  NO_VALUE: 4,
  PARSE: 5,
  NULL_POINTER: 6,
  PANIC: 7,
  UNKNOWN_ERROR: 8,
  BAD_CALL: 100,
});

/** Error of a failed call: the C status, its name, the detail field and the detail reason. */
export class FluidNetworkError extends Error {
  /**
   * @param {number} status The status of the call (C code or 100).
   * @param {string} code The name of the status.
   * @param {string} input The detail field: the name of the input at fault.
   * @param {string} reason The detail reason.
   */
  constructor(status, code, input, reason) {
    super(`${code} (${status})${input ? `: ${input}` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'FluidNetworkError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/**
 * @typedef {import('./fluid-network.js').Arg} Arg
 * @typedef {import('./fluid-network.js').Functions} Functions
 * @typedef {Readonly<Record<string, number>> | import('./fluid-network.js').Values | number | Readonly<Record<string, unknown>>} Result
 * @typedef {WebAssembly.Exports & {
 *   memory: WebAssembly.Memory,
 *   rm_fluidnetwork_wasm_function_count: () => number,
 *   rm_fluidnetwork_wasm_function_name: (index: number) => number,
 *   rm_fluidnetwork_wasm_status_name: (status: number) => number,
 *   rm_fluidnetwork_wasm_error_ptr: () => number,
 *   rm_fluidnetwork_wasm_args: (length: number) => number,
 *   rm_fluidnetwork_wasm_result_ptr: () => number,
 *   rm_fluidnetwork_wasm_result_len: () => number,
 *   rm_fluidnetwork_wasm_version: () => number,
 *   rm_fluidnetwork_wasm_call: (index: number) => number,
 *   rm_fluidnetwork_wasm_call_f32: (index: number) => number,
 *   rm_fluidnetwork_wasm_propagate: (index: number) => number,
 *   rm_fluidnetwork_wasm_propagate_f32: (index: number) => number
 * }} ModuleExports
 */

// One row per function: member, function name, argument names, result.
// A result is a name (one number), a list of names (an object) or null (an object with `values`).
/** @type {[Exclude<keyof Functions, 'call'>, string, string, string | null][]} */
const TABLE = [
  ['emitterFlow', 'emitter_flow', 'coefficient exponent pressure', 'flow slope'],
  ['pressureDemand', 'pressure_demand', 'required p_min p_required pressure exponent', 'flow slope'],
  ['reynolds', 'reynolds', 'q diameter viscosity', 'value'],
  ['darcyFrictionFactor', 'darcy_friction_factor', 're rel_roughness', 'value'],
  ['darcyWeisbachLoss', 'darcy_weisbach_loss', 'q length diameter roughness viscosity', 'loss slope'],
  ['colebrookFrictionFactor', 'colebrook_friction_factor', 're rel_roughness', 'factor derivative'],
  ['churchillFrictionFactor', 'churchill_friction_factor', 're rel_roughness', 'factor'],
  ['haalandFrictionFactor', 'haaland_friction_factor', 're rel_roughness', 'factor'],
  ['hazenWilliamsResistance', 'hazen_williams_resistance', 'length diameter c', 'resistance'],
  ['hazenWilliamsLoss', 'hazen_williams_loss', 'q length diameter c', 'loss slope'],
  ['workLen', 'work_len', 'junctions pipes', 'length'],
  ['checkSlices', 'check_slices', 'net work heads flows', null],
  ['ldltSolve', 'ldlt_solve', 'a b', null],
  ['ggaSolve', 'gga_solve', 'net slot options work heads flows', null],
  ['inpCounts', 'inp_counts', 'text', 'junctions reservoirs tanks pipes'],
  ['inpRead', 'inp_read', 'text nj nr nt np', null],
  ['flowUnitFactor', 'flow_unit_factor', 'units', 'factor'],
  ['manningLoss', 'manning_loss', 'q length diameter n', 'loss slope'],
  ['minorLoss', 'minor_loss', 'q diameter k', 'loss slope'],
  ['pipeLoss', 'pipe_loss', 'law pipe q', 'loss slope'],
  ['pumpCurveOnePoint', 'pump_curve_one_point', 'flow head', 'h0 r c'],
  ['pumpCurveThreePoints', 'pump_curve_three_points', 'points', 'h0 r c'],
  ['pumpGain', 'pump_gain', 'curve speed q', 'gain slope'],
  ['pumpFlowAtHead', 'pump_flow_at_head', 'curve speed head', 'flow derivative'],
  ['tankArea', 'tank_area', 'tank', 'area'],
  ['tankVolume', 'tank_volume', 'tank level', 'volume'],
  ['tankStep', 'tank_step', 'tank level inflow dt', 'level'],
  ['patternFactor', 'pattern_factor', 'factors step time', 'factor'],
  ['curveTankVolume', 'curve_tank_volume', 'curve level', 'volume'],
  ['curveTankLevel', 'curve_tank_level', 'curve volume', 'level'],
  ['tankFillTime', 'tank_fill_time', 'tank level inflow', 'time'],
  ['curveTankFillTime', 'curve_tank_fill_time', 'curve level inflow', 'time'],
  ['curveTankStep', 'curve_tank_step', 'curve level inflow dt', 'level'],
  ['epsRun', 'eps_run', 'model options buffers results', null],
  ['controlsApplyTime', 'controls_apply_time', 'elevations fixed simple rules previous hasPrevious time links', null],
  ['controlsApplyPressure', 'controls_apply_pressure', 'elevations fixed simple rules heads links', null],
  ['controlsApplyRules', 'controls_apply_rules', 'elevations fixed simple rules heads time links', null],
  ['bulkDecay', 'bulk_decay', 'c0 k time', 'value'],
  ['wallRateFirstOrder', 'wall_rate_first_order', 'kw kf radius', 'value'],
  ['nodeMix', 'node_mix', 'flows concs', 'value'],
  ['pipeTravelTime', 'pipe_travel_time', 'length diameter flow', 'time'],
  ['pipeStepOutletLag', 'pipe_step_outlet_lag', 'cOld cNew k travelTime time', 'value'],
  ['tankCmixStep', 'tank_cmix_step', 'volume conc cIn inflow outflow dt', 'value'],
  ['tankFifoOutflow', 'tank_fifo_outflow', 'volumes concs outVolume', 'value'],
  ['tankLifoOutflow', 'tank_lifo_outflow', 'volumes concs outVolume', 'value'],
  ['tankEventTimeLin', 'tank_event_time_lin', 'tank level target inflow', 'time found'],
  ['curveTankEventTimeLin', 'curve_tank_event_time_lin', 'curve level target inflow', 'time found'],
  ['eventStep', 'event_step', 'dt event hasEvent', 'time'],
  ['inpPatternRead', 'inp_pattern_read', 'text id capacity', null],
  ['inpCurveRead', 'inp_curve_read', 'text id capacity', null],
  ['inpPumpRead', 'inp_pump_read', 'text index', null],
  ['inpValveRead', 'inp_valve_read', 'text index', null],
  ['inpTimesRead', 'inp_times_read', 'text', 'duration hydraulicStep patternStep'],
  ['inpLengthFactor', 'inp_length_factor', 'units', 'factor'],
  ['inpDiameterFactor', 'inp_diameter_factor', 'units', 'factor'],
  ['inpConvertSi', 'inp_convert_si', 'units text', null],
  ['inpWrite', 'inp_write', 'text', null],
  ['hazenWilliamsLossRhw', 'hazen_williams_loss_rhw', 'q length diameter c', 'loss slope'],
  ['darcyWeisbachLossCw', 'darcy_weisbach_loss_cw', 'q length diameter roughness viscosity', 'loss slope'],
  ['sparsePcgSolve', 'sparse_pcg_solve', 'rowPtr col val b x tol maxIter', null],
  ['epsRunCurveEuler', 'eps_run_curve_euler', 'model curves options buffers results', null],
  ['epsRunCurveTrap', 'eps_run_curve_trap', 'model curves options buffers results', null],
];

// Names of the results that are one number: a single name, not a list of fields.
const SCALAR = new Set(['value', 'factor', 'resistance', 'length', 'area', 'volume', 'level', 'time']);
const DETAIL_SIZE = 208;
const decoder = new TextDecoder();

/**
 * @overload
 * @param {null} names
 * @param {number[]} values
 * @returns {import('./fluid-network.js').Values}
 */
/**
 * @overload
 * @param {string | null} names
 * @param {number[]} values
 * @returns {Result}
 */
/**
 * Turns the result slots into a frozen number or object.
 * @param {string | null} names
 * @param {number[]} values
 * @returns {Result}
 */
function shape(names, values) {
  if (names === null) return Object.freeze({ values: Object.freeze(values) });
  const fields = names.split(' ');
  if (fields.length === 1 && SCALAR.has(fields[0])) return values[0];
  return Object.freeze(Object.fromEntries(fields.map((name, i) => [name, values[i]])));
}

// The functions that accept measured inputs: each has a core uncertainty calculation.
const UNCERTAIN = new Set([
  'emitter_flow', 'pressure_demand', 'reynolds', 'darcy_friction_factor', 'darcy_weisbach_loss',
  'colebrook_friction_factor', 'churchill_friction_factor', 'haaland_friction_factor',
  'hazen_williams_resistance', 'hazen_williams_loss', 'manning_loss', 'minor_loss',
  'pump_curve_one_point', 'bulk_decay', 'wall_rate_first_order', 'pipe_travel_time',
  'pipe_step_outlet_lag', 'tank_cmix_step', 'hazen_williams_loss_rhw', 'darcy_weisbach_loss_cw',
]);

/**
 * Reads one measured input: a { value, stdDev } record. An uncertain object of another library
 * is refused, because its correlations would be lost.
 * @param {unknown} a
 * @param {string} input
 * @returns {{ value: number, stdDev: number }}
 */
function inputValue(a, input) {
  const bad = (/** @type {number} */ status, /** @type {string} */ field, /** @type {string} */ reason) =>
    new FluidNetworkError(status, status === STATUS.BAD_CALL ? 'bad_call' : 'invalid_input', field, reason);
  if (typeof a !== 'object' || a === null) throw bad(STATUS.BAD_CALL, input, 'must be a number or { value, stdDev }');
  const record = /** @type {Record<string, unknown>} */ (a);
  const named = /** @type {{ name?: unknown } | undefined} */ (record.constructor)?.name;
  const foreign = named === 'Uncertain' || typeof record.add === 'function' || typeof record.mul === 'function';
  if (foreign) throw bad(STATUS.BAD_CALL, input, 'correlation loss: pass { value, stdDev } and use the gradient');
  if (typeof record.value !== 'number') throw bad(STATUS.BAD_CALL, input, 'must be a number or { value, stdDev }');
  if (typeof record.stdDev !== 'number') throw bad(STATUS.INVALID_INPUT, 'std_dev', 'must be finite and not negative');
  return { value: record.value, stdDev: record.stdDev };
}

/**
 * Decodes the slots of an uncertainty call.
 * @param {number[]} flat
 * @param {string[]} inputs
 * @param {string} resultNames
 */
function decodeMeasured(flat, inputs, resultNames) {
  const fields = resultNames.split(' ');
  const single = fields.length === 1 && SCALAR.has(fields[0] ?? '');
  /** @type {string[]} */
  const warnings = [];
  /** @type {Record<string, string>} */
  const unavailable = {};
  /** @type {Record<string, unknown>} */
  const out = {};
  let at = 0;
  fields.forEach((field) => {
    const [value = Number.NaN, stdDev = Number.NaN, kind = 0, input = 0, length = 0] = flat.slice(at, at + 5);
    at += 5;
    const reason = String.fromCharCode(...flat.slice(at, at + length));
    at += length;
    const gradient = flat.slice(at, at + inputs.length);
    at += inputs.length;
    const named = input > 0 ? (inputs[input - 1] ?? '') : '';
    if (kind === 2) {
      unavailable[field] = reason + (named ? ' (' + named + ')' : '');
      out[field] = null;
      return;
    }
    if (kind === 1) warnings.push('near_limit: ' + named);
    out[field] = Object.freeze({ value, stdDev, gradient: Object.freeze(gradient) });
  });
  warnings.forEach((w) => console.warn(w));
  const first = /** @type {{ value: number, stdDev: number, gradient: readonly number[] } | null} */ (out[fields[0] ?? '']);
  const body = single && first !== null ? { ...first } : out;
  return Object.freeze({ ...body, warnings: Object.freeze(warnings), unavailable: Object.freeze(unavailable) });
}

/**
 * Flattens numbers, BigInt and nested arrays into a list of slot values.
 * @param {readonly Arg[]} args
 * @returns {(number | bigint)[]}
 */
function flatten(args) {
  // Infinity removes every array level; the recursive Arg type has only numeric leaves.
  return /** @type {(number | bigint)[]} */ ((/** @type {readonly unknown[]} */ (args)).flat(Infinity));
}

// File name of the module in the npm package, next to this file.
const WASM_FILE = 'ricemath_fluid_network_wasm.wasm';

/**
 * Reads the bytes of the module packaged next to this file: from the file system for a file:
 * URL (Node), with fetch otherwise (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    // The specifiers are variables so that a browser bundler does not resolve them.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    /** @type {{ readFile(path: string): Promise<ArrayBufferView> }} */
    const fs = await import(fsName);
    /** @type {{ fileURLToPath(url: URL): string }} */
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error('cannot load ' + url.href + ': HTTP ' + String(response.status));
  return response.arrayBuffer();
}

/**
 * Loads the module and returns the wrapper.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source] The module; without it,
 *   the .wasm file packaged next to this file.
 * @param {{ hostCall?: (slot: number, x: number) => number }} [options] The callback of gga_solve.
 * @returns {Promise<import('./fluid-network.js').Loaded>}
 */
export async function load(source, options = {}) {
  const given = source ?? (await packagedBytes());
  const module = given instanceof WebAssembly.Module
    ? given
    : await WebAssembly.compile(/** @type {BufferSource} */ (given));
  const hostCall = options.hostCall ?? (() => Number.NaN);
  const instance = await WebAssembly.instantiate(module, {
    env: {
      rm_fluidnetwork_host_call:
        /** @type {(slot: number, x: number) => number} */ ((slot, x) => hostCall(slot, x)),
    },
  });
  // The module ABI supplies these memory and numeric function exports.
  const exports = /** @type {ModuleExports} */ (instance.exports);
  const memory = exports.memory;
  // A view is made at each use: the memory can grow during an export call.
  const bytes = () => new Uint8Array(memory.buffer);
  /** @param {number} ptr */
  const text = (ptr) => {
    const all = bytes();
    let end = ptr;
    while (all[end] !== 0) end += 1;
    return decoder.decode(all.subarray(ptr, end));
  };
  const count = exports.rm_fluidnetwork_wasm_function_count();
  const functionNames = Object.freeze(
    Array.from({ length: count }, (_, i) => text(exports.rm_fluidnetwork_wasm_function_name(i))),
  );
  const numbers = new Map(functionNames.map((name, i) => [name, i]));

  /**
   * @param {number} status
   * @param {string} input
   * @param {string} reason
   */
  const fail = (status, input, reason) =>
    new FluidNetworkError(status, text(exports.rm_fluidnetwork_wasm_status_name(status)), input, reason);

  /** @param {number} status */
  const detailError = (status) => {
    const view = new DataView(memory.buffer, exports.rm_fluidnetwork_wasm_error_ptr(), DETAIL_SIZE);
    /**
     * @param {number} offset
     * @param {number} size
     */
    const field = (offset, size) => text(view.byteOffset + offset).slice(0, size);
    return fail(status, field(48, 32), field(80, 128));
  };

  /**
   * @param {'rm_fluidnetwork_wasm_call' | 'rm_fluidnetwork_wasm_call_f32'} entry
   * @param {'rm_fluidnetwork_wasm_propagate' | 'rm_fluidnetwork_wasm_propagate_f32'} uncertainEntry
   * @returns {import('./fluid-network.js').Functions}
   */
  const make = (entry, uncertainEntry) => {
    /**
     * @param {string} name
     * @param {readonly Arg[]} slotArgs
     * @param {'rm_fluidnetwork_wasm_call' | 'rm_fluidnetwork_wasm_call_f32'
     *   | 'rm_fluidnetwork_wasm_propagate' | 'rm_fluidnetwork_wasm_propagate_f32'} which
     */
    const invoke = (name, slotArgs, which) => {
      const run = exports[which];
      const number = numbers.get(name);
      if (number === undefined) throw fail(STATUS.BAD_CALL, 'name', 'unknown function');
      const slots = flatten(slotArgs);
      const address = exports.rm_fluidnetwork_wasm_args(slots.length);
      const view = new DataView(memory.buffer);
      slots.forEach((value, i) => {
        if (typeof value === 'bigint') view.setBigUint64(address + 8 * i, value, true);
        else view.setFloat64(address + 8 * i, value, true);
      });
      const status = run(number);
      if (status !== STATUS.OK) throw detailError(status);
      const start = exports.rm_fluidnetwork_wasm_result_ptr();
      const length = exports.rm_fluidnetwork_wasm_result_len();
      return Array.from(new Float64Array(memory.buffer, start, length));
    };
    /**
     * @param {string} name
     * @param {readonly Arg[]} [args]
     */
    const call = (name, args = []) => invoke(name, args, entry);
    /**
     * Runs one function with measured inputs and decodes the result.
     * @param {string} name
     * @param {string} inputNames
     * @param {string} resultNames
     * @param {readonly unknown[]} args
     */
    const measured = (name, inputNames, resultNames, args) => {
      const inputs = inputNames.split(' ');
      if (args.length !== inputs.length) throw fail(STATUS.BAD_CALL, 'args', 'wrong argument count');
      const values = args.map((a, i) => (typeof a === 'number' ? a : inputValue(a, inputs[i] ?? '').value));
      const devs = args.map((a, i) => (typeof a === 'number' ? 0 : inputValue(a, inputs[i] ?? '').stdDev));
      const flat = invoke(name, [...values, ...devs], uncertainEntry);
      return decodeMeasured(flat, inputs, resultNames);
    };
    /**
     * @type {{ call: Functions['call'] } & Partial<Record<
     *   Exclude<keyof Functions, 'call'>, (...args: Arg[]) => Result
     * >>}
     */
    const api = { call: (name, args) => shape(null, call(name, args)).values };
    for (const [member, name, inputNames, result] of TABLE) {
      if (result !== null && UNCERTAIN.has(name)) {
        api[member] = (...args) => (
          // The numeric path runs first; measured records are read only when it meets a non-number.
          args.every((a) => typeof a === 'number' || typeof a === 'bigint')
            ? shape(result, call(name, args))
            : measured(name, inputNames, result, args)
        );
      } else {
        api[member] = (...args) => shape(result, call(name, args));
      }
    }
    // TABLE installs every named method with its declared result shape before freezing.
    return Object.freeze(/** @type {Functions} */ (api));
  };

  const wide = make('rm_fluidnetwork_wasm_call', 'rm_fluidnetwork_wasm_propagate');
  const single = make('rm_fluidnetwork_wasm_call_f32', 'rm_fluidnetwork_wasm_propagate_f32');
  return Object.freeze({
    version: text(exports.rm_fluidnetwork_wasm_version()),
    exports,
    functionNames,
    f64: withNumberForms(wide, wide, single),
    f32: withNumberForms(single, wide, single),
  });
}

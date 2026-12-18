// JavaScript wrapper of the fluid-network WebAssembly module (ES module, Node 22 and browsers).
// The wrapper computes nothing: every number comes from the module. See docs/wasm.md.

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
 * @typedef {Readonly<Record<string, number>> | import('./fluid-network.js').Values | number} Result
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
 *   rm_fluidnetwork_wasm_call_f32: (index: number) => number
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
   * @returns {import('./fluid-network.js').Precision}
   */
  const make = (entry) => {
    const run = exports[entry];
    /**
     * @param {string} name
     * @param {readonly Arg[]} [args]
     */
    const call = (name, args = []) => {
      const number = numbers.get(name);
      if (number === undefined) throw fail(STATUS.BAD_CALL, 'name', 'unknown function');
      const slots = flatten(args);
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
     * @type {{ call: Functions['call'] } & Partial<Record<
     *   Exclude<keyof Functions, 'call'>, (...args: Arg[]) => Result
     * >>}
     */
    const api = { call: (name, args) => shape(null, call(name, args)).values };
    for (const [member, name, , result] of TABLE) {
      api[member] = (...args) => shape(result, call(name, args));
    }
    // TABLE installs every named method with its declared result shape before freezing.
    return Object.freeze(/** @type {Functions} */ (api));
  };

  return Object.freeze({
    version: text(exports.rm_fluidnetwork_wasm_version()),
    exports,
    functionNames,
    f64: make('rm_fluidnetwork_wasm_call'),
    f32: make('rm_fluidnetwork_wasm_call_f32'),
  });
}

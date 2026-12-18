// Hand-written declarations of wasm/js/fluid-network.js.

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  SINGULAR: 2;
  NO_CONVERGENCE: 3;
  NO_VALUE: 4;
  PARSE: 5;
  NULL_POINTER: 6;
  PANIC: 7;
  UNKNOWN_ERROR: 8;
  BAD_CALL: 100;
}>;

export class FluidNetworkError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}

/** One argument: a slot number, a wide integer or a nested list of them. */
export type Arg = number | bigint | readonly Arg[];

export type FlowSlope = Readonly<{ flow: number; slope: number }>;
export type LossSlope = Readonly<{ loss: number; slope: number }>;
/** `time` is 0 and `found` is 0 when the target is not reached; else `found` is 1. */
export type EventTime = Readonly<{ time: number; found: number }>;
export type InpTimes = Readonly<{ duration: number; hydraulicStep: number; patternStep: number }>;
export type FactorDerivative = Readonly<{ factor: number; derivative: number }>;
export type PumpCurve = Readonly<{ h0: number; r: number; c: number }>;
export type PumpGain = Readonly<{ gain: number; slope: number }>;
export type PumpFlow = Readonly<{ flow: number; derivative: number }>;
export type InpCounts = Readonly<{ junctions: number; reservoirs: number; tanks: number; pipes: number }>;
export type Values = Readonly<{ values: readonly number[] }>;

export interface Functions {
  call(name: string, args?: readonly Arg[]): readonly number[];
  emitterFlow(coefficient: Arg, exponent: Arg, pressure: Arg): FlowSlope;
  pressureDemand(required: Arg, p_min: Arg, p_required: Arg, pressure: Arg, exponent: Arg): FlowSlope;
  reynolds(q: Arg, diameter: Arg, viscosity: Arg): number;
  darcyFrictionFactor(re: Arg, rel_roughness: Arg): number;
  darcyWeisbachLoss(q: Arg, length: Arg, diameter: Arg, roughness: Arg, viscosity: Arg): LossSlope;
  colebrookFrictionFactor(re: Arg, rel_roughness: Arg): FactorDerivative;
  churchillFrictionFactor(re: Arg, rel_roughness: Arg): number;
  haalandFrictionFactor(re: Arg, rel_roughness: Arg): number;
  hazenWilliamsResistance(length: Arg, diameter: Arg, c: Arg): number;
  hazenWilliamsLoss(q: Arg, length: Arg, diameter: Arg, c: Arg): LossSlope;
  workLen(junctions: Arg, pipes: Arg): number;
  checkSlices(net: Arg, work: Arg, heads: Arg, flows: Arg): Values;
  ldltSolve(a: Arg, b: Arg): Values;
  ggaSolve(net: Arg, slot: Arg, options: Arg, work: Arg, heads: Arg, flows: Arg): Values;
  inpCounts(text: Arg): InpCounts;
  inpRead(text: Arg, nj: Arg, nr: Arg, nt: Arg, np: Arg): Values;
  flowUnitFactor(units: Arg): number;
  manningLoss(q: Arg, length: Arg, diameter: Arg, n: Arg): LossSlope;
  minorLoss(q: Arg, diameter: Arg, k: Arg): LossSlope;
  pipeLoss(law: Arg, pipe: Arg, q: Arg): LossSlope;
  pumpCurveOnePoint(flow: Arg, head: Arg): PumpCurve;
  pumpCurveThreePoints(points: Arg): PumpCurve;
  pumpGain(curve: Arg, speed: Arg, q: Arg): PumpGain;
  pumpFlowAtHead(curve: Arg, speed: Arg, head: Arg): PumpFlow;
  tankArea(tank: Arg): number;
  tankVolume(tank: Arg, level: Arg): number;
  tankStep(tank: Arg, level: Arg, inflow: Arg, dt: Arg): number;
  patternFactor(factors: Arg, step: Arg, time: Arg): number;
  curveTankVolume(curve: Arg, level: Arg): number;
  curveTankLevel(curve: Arg, volume: Arg): number;
  tankFillTime(tank: Arg, level: Arg, inflow: Arg): number;
  curveTankFillTime(curve: Arg, level: Arg, inflow: Arg): number;
  curveTankStep(curve: Arg, level: Arg, inflow: Arg, dt: Arg): number;
  epsRun(model: Arg, options: Arg, buffers: Arg, results: Arg): Values;
  /** Result `values`: the changed flag 0 or 1, then the open, setting pairs of every link. Lists carry a length prefix. */
  controlsApplyTime(elevations: Arg, fixed: Arg, simple: Arg, rules: Arg, previous: Arg, hasPrevious: Arg, time: Arg, links: Arg): Values;
  /** Result `values`: the changed flag 0 or 1, then the open, setting pairs of every link. */
  controlsApplyPressure(elevations: Arg, fixed: Arg, simple: Arg, rules: Arg, heads: Arg, links: Arg): Values;
  /** Result `values`: the changed flag 0 or 1, then the new open, setting pairs of every link. */
  controlsApplyRules(elevations: Arg, fixed: Arg, simple: Arg, rules: Arg, heads: Arg, time: Arg, links: Arg): Values;
  bulkDecay(c0: Arg, k: Arg, time: Arg): number;
  wallRateFirstOrder(kw: Arg, kf: Arg, radius: Arg): number;
  nodeMix(flows: Arg, concs: Arg): number;
  pipeTravelTime(length: Arg, diameter: Arg, flow: Arg): number;
  pipeStepOutletLag(cOld: Arg, cNew: Arg, k: Arg, travelTime: Arg, time: Arg): number;
  tankCmixStep(volume: Arg, conc: Arg, cIn: Arg, inflow: Arg, outflow: Arg, dt: Arg): number;
  tankFifoOutflow(volumes: Arg, concs: Arg, outVolume: Arg): number;
  tankLifoOutflow(volumes: Arg, concs: Arg, outVolume: Arg): number;
  tankEventTimeLin(tank: Arg, level: Arg, target: Arg, inflow: Arg): EventTime;
  curveTankEventTimeLin(curve: Arg, level: Arg, target: Arg, inflow: Arg): EventTime;
  eventStep(dt: Arg, event: Arg, hasEvent: Arg): number;
  inpPatternRead(text: Arg, id: Arg, capacity: Arg): Values;
  inpCurveRead(text: Arg, id: Arg, capacity: Arg): Values;
  inpPumpRead(text: Arg, index: Arg): Values;
  inpValveRead(text: Arg, index: Arg): Values;
  inpTimesRead(text: Arg): InpTimes;
  inpLengthFactor(units: Arg): number;
  inpDiameterFactor(units: Arg): number;
  inpConvertSi(units: Arg, text: Arg): Values;
  inpWrite(text: Arg): Values;
  hazenWilliamsLossRhw(q: Arg, length: Arg, diameter: Arg, c: Arg): LossSlope;
  darcyWeisbachLossCw(q: Arg, length: Arg, diameter: Arg, roughness: Arg, viscosity: Arg): LossSlope;
  /** The `values` are the iteration count, then the solution. */
  sparsePcgSolve(rowPtr: Arg, col: Arg, val: Arg, b: Arg, x: Arg, tol: Arg, maxIter: Arg): Values;
}

/** A precision object: `call` by function name, plus one member per function. */
export type Precision = Readonly<Functions>;

export interface Loaded {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}

export interface LoadOptions {
  hostCall?: (slot: number, x: number) => number;
}

/** Without `source`, loads the .wasm file packaged next to the JavaScript file. */
export function load(
  source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module,
  options?: LoadOptions,
): Promise<Loaded>;

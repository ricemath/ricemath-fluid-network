import { FluidNetworkError, STATUS } from "../../wasm/js/fluid-network.js";
import { call, engine } from "./engine.ts";

/**
 * Emitter flow and its derivative by pressure head.
 * @customfunction EMITTER_FLOW
 * @param coefficient Finite coefficient >= 0, m^3/s at 1 m of head.
 * @param exponent Finite dimensionless exponent > 0.
 * @param pressure Finite pressure head, m; <= 0 gives zero flow and slope.
 * @returns One row [flow (m^3/s), slope (m^3/s/m)].
 */
export function emitter_flow(coefficient: number, exponent: number, pressure: number): number[][] {
  return call(() => {
    const result = engine().f64.emitterFlow(coefficient, exponent, pressure);
    return [[result.flow, result.slope]];
  });
}

/**
 * Pressure-driven demand and its derivative by pressure head.
 * @customfunction PRESSURE_DEMAND
 * @param required Finite required flow >= 0, m^3/s.
 * @param p_min Finite minimum pressure head, m.
 * @param p_required Finite required pressure head > p_min, m.
 * @param pressure Finite pressure head, m.
 * @param exponent Finite dimensionless exponent > 0.
 * @returns One row [flow (m^3/s), slope (m^3/s/m)].
 */
export function pressure_demand(
  required: number,
  p_min: number,
  p_required: number,
  pressure: number,
  exponent: number,
): number[][] {
  return call(() => {
    const result = engine().f64.pressureDemand(required, p_min, p_required, pressure, exponent);
    return [[result.flow, result.slope]];
  });
}

/**
 * Solve a symmetric positive definite dense system by LDLT.
 * @customfunction LDLT_SOLVE
 * @param a Dimensionless matrix range, row-major; at least n*n values, lower triangle read.
 * @param b Dimensionless right-hand-side range, n values, read row by row.
 * @returns Column of overwritten matrix factors then solution, dimensionless.
 */
export function ldlt_solve(a: number[][], b: number[][]): number[][] {
  return call(() => {
    const matrix = a.flat();
    return engine()
      .f64.ldltSolve([matrix.length, matrix], b)
      .values.map((v): number[] => [v]);
  });
}

function count(value: number, name: string): number {
  if (!Number.isInteger(value) || value < 0 || value > 16777216) {
    throw new FluidNetworkError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      "integer in 0..16777216",
    );
  }
  return value;
}

/**
 * Scratch storage length for a network solve, including closed pipes and excluding fixed heads.
 * @customfunction WORK_LEN
 * @param junctions Dimensionless integer count >= 0, <= 16777216; result must fit wasm usize.
 * @param pipes Dimensionless integer count >= 0, <= 16777216; result must fit wasm usize.
 * @returns Number of scratch values, dimensionless.
 */
export function work_len(junctions: number, pipes: number): number {
  return call(() => engine().f64.workLen(count(junctions, "junctions"), count(pipes, "pipes")));
}

type Range = number[][];
function row(value: Readonly<Record<string, number>>): Range {
  return [Object.values(value)];
}
function column(value: { readonly values: readonly number[] }): Range {
  return value.values.map((v): number[] => [v]);
}
function list(range: Range): number[] {
  const values = range.flat();
  return [values.length, ...values];
}
function curveSlots(range: Range): number[] {
  const values = range.flat();
  return [count(values.length / 2, "curve"), ...values];
}
/** Check network scratch and result sizes.
 * @customfunction CHECK_SLICES
 * @param net Network slots: counted junction (m,m^3/s), fixed (m), pipe (indices,m,m,roughness,K,0/1) records.
 * @param work Scratch range, dimensionless; at least work_len values.
 * @param heads Head range, m; one per junction.
 * @param flows Flow range, m^3/s; one per pipe.
 * @returns TRUE when slice lengths satisfy network requirements, dimensionless. */
export const check_slices = (net: Range, work: Range, heads: Range, flows: Range): boolean =>
  call(() => {
    engine().f64.checkSlices(net, list(work), list(heads), flows);
    return true;
  });
/** Calculate the pipe Reynolds number.
 * @customfunction REYNOLDS
 * @param q Finite flow, m^3/s, either sign.
 * @param diameter Finite diameter > 0, m.
 * @param viscosity Finite kinematic viscosity > 0, m^2/s.
 * @returns Reynolds number, dimensionless. */
export const reynolds = (q: number, diameter: number, viscosity: number): number =>
  call(() => engine().f64.reynolds(q, diameter, viscosity));
/** Calculate the Darcy friction factor.
 * @customfunction DARCY_FRICTION_FACTOR
 * @param re Finite Reynolds number > 0, dimensionless.
 * @param rel_roughness Finite roughness/diameter >= 0, dimensionless.
 * @returns Darcy factor, dimensionless. */
export const darcy_friction_factor = (re: number, rel_roughness: number): number =>
  call(() => engine().f64.darcyFrictionFactor(re, rel_roughness));
/** Calculate Darcy-Weisbach head loss and slope.
 * @customfunction DARCY_WEISBACH_LOSS
 * @param q Finite flow, m^3/s, either sign.
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param roughness Finite absolute roughness >= 0, m.
 * @param viscosity Finite kinematic viscosity > 0, m^2/s.
 * @returns One row [loss m, slope s/m^2]. */
export const darcy_weisbach_loss = (
  q: number,
  length: number,
  diameter: number,
  roughness: number,
  viscosity: number,
): Range =>
  call(() => row(engine().f64.darcyWeisbachLoss(q, length, diameter, roughness, viscosity)));
/** Calculate Colebrook friction and its Reynolds derivative.
 * @customfunction COLEBROOK_FRICTION_FACTOR
 * @param re Finite Reynolds number >= 4000, dimensionless.
 * @param rel_roughness Finite roughness/diameter in [0,1], dimensionless.
 * @returns One row [factor, derivative], dimensionless. */
export const colebrook_friction_factor = (re: number, rel_roughness: number): Range =>
  call(() => row(engine().f64.colebrookFrictionFactor(re, rel_roughness)));
/** Calculate the Churchill Darcy factor.
 * @customfunction CHURCHILL_FRICTION_FACTOR
 * @param re Finite Reynolds number > 0, dimensionless.
 * @param rel_roughness Finite roughness/diameter in [0,1], dimensionless.
 * @returns Darcy factor, dimensionless. */
export const churchill_friction_factor = (re: number, rel_roughness: number): number =>
  call(() => engine().f64.churchillFrictionFactor(re, rel_roughness));
/** Calculate the Haaland Darcy factor.
 * @customfunction HAALAND_FRICTION_FACTOR
 * @param re Finite Reynolds number > 0, dimensionless.
 * @param rel_roughness Finite roughness/diameter in [0,1], dimensionless.
 * @returns Darcy factor, dimensionless. */
export const haaland_friction_factor = (re: number, rel_roughness: number): number =>
  call(() => engine().f64.haalandFrictionFactor(re, rel_roughness));
/** Calculate Hazen-Williams resistance.
 * @customfunction HAZEN_WILLIAMS_RESISTANCE
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param c Finite coefficient > 0, dimensionless.
 * @returns Resistance, s^n/m^(3n-1), n=1/0.54. */
export const hazen_williams_resistance = (length: number, diameter: number, c: number): number =>
  call(() => engine().f64.hazenWilliamsResistance(length, diameter, c));
/** Calculate Hazen-Williams head loss and slope.
 * @customfunction HAZEN_WILLIAMS_LOSS
 * @param q Finite flow, m^3/s, either sign.
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param c Finite coefficient > 0, dimensionless.
 * @returns One row [loss m, slope s/m^2]. */
export const hazen_williams_loss = (
  q: number,
  length: number,
  diameter: number,
  c: number,
): Range => call(() => row(engine().f64.hazenWilliamsLoss(q, length, diameter, c)));
/** Calculate rounded Hazen-Williams head loss and slope.
 * @customfunction HAZEN_WILLIAMS_LOSS_RHW
 * @param q Finite flow, m^3/s, either sign.
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param c Finite coefficient > 0, dimensionless.
 * @returns One row [loss m, slope s/m^2]. */
export const hazen_williams_loss_rhw = (
  q: number,
  length: number,
  diameter: number,
  c: number,
): Range => call(() => row(engine().f64.hazenWilliamsLossRhw(q, length, diameter, c)));
/** Calculate Darcy-Weisbach head loss and slope with the Colebrook-White law.
 * @customfunction DARCY_WEISBACH_LOSS_CW
 * @param q Finite flow, m^3/s, either sign.
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param roughness Finite absolute roughness >= 0, m.
 * @param viscosity Finite kinematic viscosity > 0, m^2/s.
 * @returns One row [loss m, slope s/m^2]. */
export const darcy_weisbach_loss_cw = (
  q: number,
  length: number,
  diameter: number,
  roughness: number,
  viscosity: number,
): Range =>
  call(() => row(engine().f64.darcyWeisbachLossCw(q, length, diameter, roughness, viscosity)));
/** Count input-file records.
 * @customfunction INP_COUNTS
 * @param text Input text in file units; supported junction, reservoir, tank, pipe and options sections.
 * @returns One row [junctions, reservoirs, tanks, pipes], dimensionless. */
export const inp_counts = (text: string): Range =>
  call(() => row(engine().f64.inpCounts(Array.from(new TextEncoder().encode(text)))));
/** Read input-file numeric tables.
 * @customfunction INP_READ
 * @param text Input text in file units; supported junction, reservoir, tank, pipe and options sections.
 * @param tables [junctions,reservoirs,tanks,pipes] integer capacities, each 0..16777216, dimensionless.
 * @returns Column: IDs (byte offset,length), numeric records per table, units code, headloss code; file units retained. */
export const inp_read = (text: string, tables: Range): Range =>
  call(() =>
    column(
      engine().f64.inpRead(
        list([Array.from(new TextEncoder().encode(text))]),
        count(tables.flat()[0] ?? NaN, "junctions"),
        count(tables.flat()[1] ?? NaN, "reservoirs"),
        count(tables.flat()[2] ?? NaN, "tanks"),
        count(tables.flat()[3] ?? NaN, "pipes"),
      ),
    ),
  );
/** Convert an input flow unit to SI.
 * @customfunction FLOW_UNIT_FACTOR
 * @param units Integer 0..9: CFS,GPM,MGD,IMGD,AFD,LPS,LPM,MLD,CMH,CMD, dimensionless.
 * @returns m^3/s per input flow unit. */
export const flow_unit_factor = (units: number): number =>
  call(() => engine().f64.flowUnitFactor(count(units, "units")));
/** Calculate Manning head loss and slope.
 * @customfunction MANNING_LOSS
 * @param q Finite flow, m^3/s, either sign.
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param n Finite Manning coefficient > 0, s/m^(1/3).
 * @returns One row [loss m, slope s/m^2]. */
export const manning_loss = (q: number, length: number, diameter: number, n: number): Range =>
  call(() => row(engine().f64.manningLoss(q, length, diameter, n)));
/** Calculate minor head loss and slope.
 * @customfunction MINOR_LOSS
 * @param q Finite flow, m^3/s, either sign.
 * @param diameter Finite diameter > 0, m.
 * @param k Finite loss coefficient >= 0, dimensionless.
 * @returns One row [loss m, slope s/m^2]. */
export const minor_loss = (q: number, diameter: number, k: number): Range =>
  call(() => row(engine().f64.minorLoss(q, diameter, k)));
/** Calculate major and minor pipe head loss.
 * @customfunction PIPE_LOSS
 * @param law [code, viscosity m^2/s]: 0 HazenWilliams, 1 DarcyWeisbach, 2 ChezyManning; viscosity > 0 for 1.
 * @param pipe [start,end,length m,diameter m,roughness,minor_loss,open]; length, diameter, roughness > 0, minor_loss >= 0.
 * @param q Finite flow, m^3/s, either sign.
 * @returns One row [loss m, slope s/m^2]. */
export const pipe_loss = (law: Range, pipe: Range, q: number): Range =>
  call(() => row(engine().f64.pipeLoss(law, pipe, q)));
/** Fit a pump curve through a design point.
 * @customfunction PUMP_CURVE_ONE_POINT
 * @param flow Finite design flow > 0, m^3/s.
 * @param head Finite head > 0, m.
 * @returns One row [h0 m, r m/(m^3/s)^c, c dimensionless]. */
export const pump_curve_one_point = (flow: number, head: number): Range =>
  call(() => row(engine().f64.pumpCurveOnePoint(flow, head)));
/** Fit a pump curve through three points.
 * @customfunction PUMP_CURVE_THREE_POINTS
 * @param points Three (flow m^3/s, head m) pairs: q0=0<q1<q2, h0>h1>h2>=0.
 * @returns One row [h0 m, r m/(m^3/s)^c, c dimensionless]. */
export const pump_curve_three_points = (points: Range): Range =>
  call(() => row(engine().f64.pumpCurveThreePoints(points)));
/** Evaluate pump gain and its flow derivative.
 * @customfunction PUMP_GAIN
 * @param curve Finite [h0>0,r>=0,c>0] pump curve, m and m/(m^3/s)^c.
 * @param speed Finite relative speed > 0, dimensionless.
 * @param q Finite flow >= 0, m^3/s.
 * @returns One row [gain m, slope s/m^2]. */
export const pump_gain = (curve: Range, speed: number, q: number): Range =>
  call(() => row(engine().f64.pumpGain(curve, speed, q)));
/** Invert pump gain at a requested head.
 * @customfunction PUMP_FLOW_AT_HEAD
 * @param curve Finite [h0>0,r>0,c>0] pump curve, m and m/(m^3/s)^c.
 * @param speed Finite relative speed > 0, dimensionless.
 * @param head Finite head >= 0 and below shutoff, m.
 * @returns One row [flow m^3/s, derivative m^2/s]. */
export const pump_flow_at_head = (curve: Range, speed: number, head: number): Range =>
  call(() => row(engine().f64.pumpFlowAtHead(curve, speed, head)));
/** Calculate cylindrical tank area.
 * @customfunction TANK_AREA
 * @param tank [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.
 * @returns Area, m^2. */
export const tank_area = (tank: Range): number => call(() => engine().f64.tankArea(tank));
/** Calculate cylindrical tank volume.
 * @customfunction TANK_VOLUME
 * @param tank [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.
 * @param level Finite level within tank limits, m.
 * @returns Volume, m^3. */
export const tank_volume = (tank: Range, level: number): number =>
  call(() => engine().f64.tankVolume(tank, level));
/** Advance and clamp a cylindrical tank level.
 * @customfunction TANK_STEP
 * @param tank [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.
 * @param level Finite level within tank limits, m.
 * @param inflow Finite inflow, m^3/s, either sign.
 * @param dt Finite time step > 0, s.
 * @returns Level, m. */
export const tank_step = (tank: Range, level: number, inflow: number, dt: number): number =>
  call(() => engine().f64.tankStep(tank, level, inflow, dt));
/** Read a repeating demand pattern.
 * @customfunction PATTERN_FACTOR
 * @param factors Nonempty range of finite dimensionless factors >= 0.
 * @param step Finite pattern step > 0, s.
 * @param time Finite time >= 0, s.
 * @returns Factor, dimensionless. */
export const pattern_factor = (factors: Range, step: number, time: number): number =>
  call(() => engine().f64.patternFactor(list(factors), step, time));
/** Interpolate tank volume from a level.
 * @customfunction CURVE_TANK_VOLUME
 * @param curve At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.
 * @param level Finite level within tank limits, m.
 * @returns Volume, m^3. */
export const curve_tank_volume = (curve: Range, level: number): number =>
  call(() => engine().f64.curveTankVolume(curveSlots(curve), level));
/** Interpolate tank level from a volume.
 * @customfunction CURVE_TANK_LEVEL
 * @param curve At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.
 * @param volume Finite volume within curve limits, m^3.
 * @returns Level, m. */
export const curve_tank_level = (curve: Range, volume: number): number =>
  call(() => engine().f64.curveTankLevel(curveSlots(curve), volume));
/** Calculate time to the tank limit in the flow direction.
 * @customfunction TANK_FILL_TIME
 * @param tank [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.
 * @param level Finite level within tank limits, m.
 * @param inflow Finite inflow, m^3/s; sign selects the limit; zero gives NoValue.
 * @returns Time, s; zero at the limit. */
export const tank_fill_time = (tank: Range, level: number, inflow: number): number =>
  call(() => engine().f64.tankFillTime(tank, level, inflow));
/** Calculate time to a volume-curve tank limit.
 * @customfunction CURVE_TANK_FILL_TIME
 * @param curve At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.
 * @param level Finite level within tank limits, m.
 * @param inflow Finite inflow, m^3/s; sign selects the limit; zero gives NoValue.
 * @returns Time, s; zero at the limit. */
export const curve_tank_fill_time = (curve: Range, level: number, inflow: number): number =>
  call(() => engine().f64.curveTankFillTime(curveSlots(curve), level, inflow));
/** Advance and clamp a volume-curve tank level.
 * @customfunction CURVE_TANK_STEP
 * @param curve At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.
 * @param level Finite level within tank limits, m.
 * @param inflow Finite inflow, m^3/s, either sign.
 * @param dt Finite time step > 0, s.
 * @returns Level, m. */
export const curve_tank_step = (curve: Range, level: number, inflow: number, dt: number): number =>
  call(() => engine().f64.curveTankStep(curveSlots(curve), level, inflow, dt));
/** Run a fixed-step extended-period simulation.
 * @customfunction EPS_RUN
 * @param model Counted junction, reservoir, tank, pipe records, law, counted pattern, pattern_step s, hydraulic_step s > 0, steps integer >= 1.
 * @param options [tolerance, max_iterations], dimensionless, finite > 0; iterations whole <= 16777216.
 * @param buffers Counted work, junction and fixed records; sizes >= work_len, nj and nr+nt.
 * @param results Counted heads (m), counted flows (m^3/s), remaining levels (m); sizes steps*nj, steps*np, (steps+1)*nt.
 * @returns Column of heads m, flows m^3/s, levels m in step order. */
export const eps_run = (model: Range, options: Range, buffers: Range, results: Range): Range =>
  call(() => column(engine().f64.epsRun(model, options, buffers, results)));
/** Run a fixed-step extended-period simulation with tank volume curves and the explicit Euler level step.
 * @customfunction EPS_RUN_CURVE_EULER
 * @param model As for EPS_RUN.
 * @param curves Tank count, then the point count of each tank (0 for a cylinder tank), then all level (m), volume (m^3) pairs.
 * @param options [tolerance, max_iterations], dimensionless, finite > 0; iterations whole <= 16777216.
 * @param buffers As for EPS_RUN.
 * @param results As for EPS_RUN.
 * @returns Column of heads m, flows m^3/s, levels m in step order. */
export const eps_run_curve_euler = (
  model: Range,
  curves: Range,
  options: Range,
  buffers: Range,
  results: Range,
): Range =>
  call(() => column(engine().f64.epsRunCurveEuler(model, curves, options, buffers, results)));
/** Run a fixed-step extended-period simulation with tank volume curves and the trapezoidal level step; the work list also needs nj + np values.
 * @customfunction EPS_RUN_CURVE_TRAP
 * @param model As for EPS_RUN.
 * @param curves Tank count, then the point count of each tank (0 for a cylinder tank), then all level (m), volume (m^3) pairs.
 * @param options [tolerance, max_iterations], dimensionless, finite > 0; iterations whole <= 16777216.
 * @param buffers As for EPS_RUN.
 * @param results As for EPS_RUN.
 * @returns Column of heads m, flows m^3/s, levels m in step order. */
export const eps_run_curve_trap = (
  model: Range,
  curves: Range,
  options: Range,
  buffers: Range,
  results: Range,
): Range =>
  call(() => column(engine().f64.epsRunCurveTrap(model, curves, options, buffers, results)));
/** Convert an input length unit to SI.
 * @customfunction INP_LENGTH_FACTOR
 * @param units Integer 0..9: CFS,GPM,MGD,IMGD,AFD,LPS,LPM,MLD,CMH,CMD, dimensionless.
 * @returns m per input length unit. */
export const inp_length_factor = (units: number): number =>
  call(() => engine().f64.inpLengthFactor(count(units, "units")));
/** Convert an input pipe diameter unit to SI.
 * @customfunction INP_DIAMETER_FACTOR
 * @param units Integer 0..9: CFS,GPM,MGD,IMGD,AFD,LPS,LPM,MLD,CMH,CMD, dimensionless.
 * @returns m per input diameter unit. */
export const inp_diameter_factor = (units: number): number =>
  call(() => engine().f64.inpDiameterFactor(count(units, "units")));
/** Read the times section of input text.
 * @customfunction INP_TIMES_READ
 * @param text Input text in file units; the times section.
 * @returns One row [duration, hydraulic step, pattern step], s. */
export const inp_times_read = (text: string): Range =>
  call(() => {
    const t = engine().f64.inpTimesRead(list([Array.from(new TextEncoder().encode(text))]));
    return [[t.duration, t.hydraulicStep, t.patternStep]];
  });
/** Mix flows at a node by flow weight.
 * @customfunction NODE_MIX
 * @param flows Finite flows >= 0, m^3/s, with a positive sum.
 * @param concs Finite concentrations, mg/L, one per flow.
 * @returns Flow-weighted concentration, mg/L. */
export const node_mix = (flows: Range, concs: Range): number =>
  call(() => engine().f64.nodeMix(list(flows), list(concs)));
/** Give the outflow concentration of a tank that empties first in, first out.
 * @customfunction TANK_FIFO_OUTFLOW
 * @param volumes Finite volumes >= 0, m^3, oldest first.
 * @param concs Finite concentrations, mg/L, one per volume.
 * @param out_volume Finite outflow volume >= 0, m^3, not above the sum of volumes.
 * @returns Outflow concentration, mg/L. */
export const tank_fifo_outflow = (volumes: Range, concs: Range, out_volume: number): number =>
  call(() => engine().f64.tankFifoOutflow(list(volumes), list(concs), out_volume));
/** Give the outflow concentration of a tank that empties last in, first out.
 * @customfunction TANK_LIFO_OUTFLOW
 * @param volumes Finite volumes >= 0, m^3, oldest first.
 * @param concs Finite concentrations, mg/L, one per volume.
 * @param out_volume Finite outflow volume >= 0, m^3, not above the sum of volumes.
 * @returns Outflow concentration, mg/L. */
export const tank_lifo_outflow = (volumes: Range, concs: Range, out_volume: number): number =>
  call(() => engine().f64.tankLifoOutflow(list(volumes), list(concs), out_volume));
/** Shorten a time step at a tank event.
 * @customfunction EVENT_STEP
 * @param dt Finite time step > 0, s.
 * @param event Finite time to the event >= 0, s; ignored when has_event is 0.
 * @param has_event 1 when an event exists, else 0.
 * @returns Step, s. */
export const event_step = (dt: number, event: number, has_event: number): number =>
  call(() => engine().f64.eventStep(dt, event, has_event));

type Cells = (string | number)[][];
function bytesOf(text: string): number[] {
  return list([Array.from(new TextEncoder().encode(text))]);
}
function slice(text: string, at: number, len: number): string {
  return new TextDecoder().decode(new TextEncoder().encode(text).slice(at, at + len));
}
/** Read the multipliers of one pattern of input text.
 * @customfunction INP_PATTERN_READ
 * @param text Input text in file units; the patterns section.
 * @param id Pattern name.
 * @param capacity Whole number of multipliers that the result can hold, dimensionless.
 * @returns Column of multipliers, dimensionless. */
export const inp_pattern_read = (text: string, id: string, capacity: number): Range =>
  call(() => {
    const v = engine().f64.inpPatternRead(
      bytesOf(text),
      bytesOf(id),
      count(capacity, "capacity"),
    ).values;
    return v.slice(1, 1 + (v[0] ?? 0)).map((m): number[] => [m]);
  });
/** Read the points of one curve of input text.
 * @customfunction INP_CURVE_READ
 * @param text Input text in file units; the curves section.
 * @param id Curve name.
 * @param capacity Whole number of points that the result can hold, dimensionless.
 * @returns Rows [x, y] of the points, in file units. */
export const inp_curve_read = (text: string, id: string, capacity: number): Range =>
  call(() => {
    const v = engine().f64.inpCurveRead(
      bytesOf(text),
      bytesOf(id),
      count(capacity, "capacity"),
    ).values;
    const rows: Range = [];
    for (let k = 0; k < (v[0] ?? 0); k += 1) rows.push([v[1 + 2 * k] ?? 0, v[2 + 2 * k] ?? 0]);
    return rows;
  });
/** Read one pump of input text.
 * @customfunction INP_PUMP_READ
 * @param text Input text in file units; the pumps section.
 * @param index Whole row number of the pump, from 0.
 * @returns One row [found 0/1, id, node 1, node 2, curve, power kW or 0, speed]. */
export const inp_pump_read = (text: string, index: number): Cells =>
  call(() => {
    const v = engine().f64.inpPumpRead(bytesOf(text), count(index, "index")).values;
    const s = (k: number): string => slice(text, v[k] ?? 0, v[k + 1] ?? 0);
    return [[v[0] ?? 0, s(1), s(3), s(5), s(7), v[10] ?? 0, v[11] ?? 0]];
  });
/** Read one valve of input text.
 * @customfunction INP_VALVE_READ
 * @param text Input text in file units; the valves section.
 * @param index Whole row number of the valve, from 0.
 * @returns One row [found 0/1, id, node 1, node 2, kind 0..5 (PRV, PSV, PBV, FCV, TCV, GPV), diameter, setting, minor loss]. */
export const inp_valve_read = (text: string, index: number): Cells =>
  call(() => {
    const v = engine().f64.inpValveRead(bytesOf(text), count(index, "index")).values;
    const s = (k: number): string => slice(text, v[k] ?? 0, v[k + 1] ?? 0);
    return [[v[0] ?? 0, s(1), s(3), s(5), v[7] ?? 0, v[8] ?? 0, v[9] ?? 0, v[10] ?? 0]];
  });
/** Write the six core sections of input text again.
 * @customfunction INP_WRITE
 * @param text Input text in file units.
 * @returns The six core sections as text. */
export const inp_write = (text: string): string =>
  call(() => String.fromCharCode(...engine().f64.inpWrite(bytesOf(text)).values));
/** Decay a concentration by a first-order bulk rate.
 * @customfunction BULK_DECAY
 * @param c0 Finite concentration >= 0, mg/L.
 * @param k Finite rate, 1/s.
 * @param time Finite time >= 0, s.
 * @returns Concentration, mg/L. */
export const bulk_decay = (c0: number, k: number, time: number): number =>
  call(() => engine().f64.bulkDecay(c0, k, time));
/** Give the first-order wall rate with mass transfer.
 * @customfunction WALL_RATE_FIRST_ORDER
 * @param kw Finite wall rate coefficient, m/s.
 * @param kf Finite mass transfer coefficient > 0, m/s.
 * @param radius Finite pipe radius > 0, m.
 * @returns Rate, 1/s. */
export const wall_rate_first_order = (kw: number, kf: number, radius: number): number =>
  call(() => engine().f64.wallRateFirstOrder(kw, kf, radius));
/** Give the travel time in a pipe.
 * @customfunction PIPE_TRAVEL_TIME
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param flow Finite flow > 0, m^3/s.
 * @returns Time, s. */
export const pipe_travel_time = (length: number, diameter: number, flow: number): number =>
  call(() => engine().f64.pipeTravelTime(length, diameter, flow));
/** Give the pipe outlet concentration after a step change, with lag.
 * @customfunction PIPE_STEP_OUTLET_LAG
 * @param c_old Finite old concentration >= 0, mg/L.
 * @param c_new Finite new concentration >= 0, mg/L.
 * @param k Finite rate, 1/s.
 * @param travel_time Finite travel time >= 0, s.
 * @param time Finite time >= 0, s.
 * @returns Concentration, mg/L. */
export const pipe_step_outlet_lag = (
  c_old: number,
  c_new: number,
  k: number,
  travel_time: number,
  time: number,
): number => call(() => engine().f64.pipeStepOutletLag(c_old, c_new, k, travel_time, time));
/** Step a complete-mix tank concentration.
 * @customfunction TANK_CMIX_STEP
 * @param volume Finite volume > 0, m^3.
 * @param conc Finite concentration >= 0, mg/L.
 * @param c_in Finite inflow concentration >= 0, mg/L.
 * @param inflow Finite inflow >= 0, m^3/s.
 * @param outflow Finite outflow >= 0, m^3/s.
 * @param dt Finite time step >= 0, s.
 * @returns Concentration, mg/L. */
export const tank_cmix_step = (
  volume: number,
  conc: number,
  c_in: number,
  inflow: number,
  outflow: number,
  dt: number,
): number => call(() => engine().f64.tankCmixStep(volume, conc, c_in, inflow, outflow, dt));
/** Give the time to a level in a tank with linear volume.
 * @customfunction TANK_EVENT_TIME_LIN
 * @param tank [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.
 * @param level Finite level within tank limits, m.
 * @param target Finite target level within tank limits, m.
 * @param inflow Finite inflow, m^3/s, either sign.
 * @returns One row [time s, found 1 or 0]. */
export const tank_event_time_lin = (
  tank: Range,
  level: number,
  target: number,
  inflow: number,
): Range => call(() => row(engine().f64.tankEventTimeLin(tank, level, target, inflow)));
/** Give the time to a level in a volume-curve tank with linear volume.
 * @customfunction CURVE_TANK_EVENT_TIME_LIN
 * @param curve At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.
 * @param level Finite level within tank limits, m.
 * @param target Finite target level within tank limits, m.
 * @param inflow Finite inflow, m^3/s, either sign.
 * @returns One row [time s, found 1 or 0]. */
export const curve_tank_event_time_lin = (
  curve: Range,
  level: number,
  target: number,
  inflow: number,
): Range =>
  call(() => row(engine().f64.curveTankEventTimeLin(curveSlots(curve), level, target, inflow)));

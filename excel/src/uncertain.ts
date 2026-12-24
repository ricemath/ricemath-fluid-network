import type {
  MeasuredArg,
  MeasuredFields,
  MeasuredNotes,
  MeasuredPart,
  MeasuredValue,
} from "../../wasm/js/fluid-network.js";
import { call, cellError, engine } from "./engine.ts";

type Cell = number | string | Error;
type Cells = Cell[][];

/** An empty standard deviation cell counts as 0; any other value goes to the library unchanged. */
function deviation(value: number | string | null | undefined): number {
  return value === undefined || value === null || value === "" ? 0 : Number(value);
}
function measured(inputs: readonly number[], sds: readonly number[]): MeasuredArg[] {
  return inputs.map((value, i): MeasuredArg => ({ value, stdDev: deviation(sds[i]) }));
}
function note(notes: MeasuredNotes): string {
  return notes.warnings.join("; ");
}
function rowOf(part: MeasuredPart | null, notes: MeasuredNotes, name: string): Cell[] {
  if (part === null) {
    const reason = notes.unavailable[name] ?? "unavailable";
    return [cellError("#N/A", reason), cellError("#N/A", reason), `${name}: ${reason}`];
  }
  return [part.value, part.stdDev, note(notes)];
}
function rows<K extends string>(result: MeasuredFields<K>, names: readonly K[]): Cells {
  return names.map((name): Cell[] => rowOf(result[name], result, name));
}
function one(result: MeasuredValue): Cells {
  return [rowOf(result, result, "value")];
}

/** Calculate the Reynolds number with uncertainty.
 * @customfunction REYNOLDS_U
 * @param q Finite flow, m^3/s, either sign.
 * @param diameter Finite diameter > 0, m.
 * @param viscosity Finite kinematic viscosity > 0, m^2/s.
 * @param u_q Standard deviation of q, m^3/s; empty counts as 0.
 * @param u_diameter Standard deviation of diameter, m; empty counts as 0.
 * @param u_viscosity Standard deviation of viscosity, m^2/s; empty counts as 0.
 * @returns One row [value, std_dev, note]. */
export const reynolds_u = (
  q: number,
  diameter: number,
  viscosity: number,
  u_q: number,
  u_diameter: number,
  u_viscosity: number,
): Cells =>
  call(() => {
    const [a, b, d] = measured([q, diameter, viscosity], [u_q, u_diameter, u_viscosity]) as [MeasuredArg, MeasuredArg, MeasuredArg];
    return one(engine().f64.reynolds(a, b, d));
  });
/** Calculate the Darcy friction factor with uncertainty.
 * @customfunction DARCY_FRICTION_FACTOR_U
 * @param re Finite Reynolds number > 0, dimensionless.
 * @param rel_roughness Finite roughness/diameter >= 0, dimensionless.
 * @param u_re Standard deviation of re; empty counts as 0.
 * @param u_rel_roughness Standard deviation of rel_roughness; empty counts as 0.
 * @returns One row [value, std_dev, note]. */
export const darcy_friction_factor_u = (
  re: number,
  rel_roughness: number,
  u_re: number,
  u_rel_roughness: number,
): Cells =>
  call(() => {
    const [a, b] = measured([re, rel_roughness], [u_re, u_rel_roughness]) as [MeasuredArg, MeasuredArg];
    return one(engine().f64.darcyFrictionFactor(a, b));
  });
/** Calculate the Churchill Darcy factor with uncertainty.
 * @customfunction CHURCHILL_FRICTION_FACTOR_U
 * @param re Finite Reynolds number > 0, dimensionless.
 * @param rel_roughness Finite roughness/diameter in [0,1], dimensionless.
 * @param u_re Standard deviation of re; empty counts as 0.
 * @param u_rel_roughness Standard deviation of rel_roughness; empty counts as 0.
 * @returns One row [value, std_dev, note]. */
export const churchill_friction_factor_u = (
  re: number,
  rel_roughness: number,
  u_re: number,
  u_rel_roughness: number,
): Cells =>
  call(() => {
    const [a, b] = measured([re, rel_roughness], [u_re, u_rel_roughness]) as [MeasuredArg, MeasuredArg];
    return one(engine().f64.churchillFrictionFactor(a, b));
  });
/** Calculate the Haaland Darcy factor with uncertainty.
 * @customfunction HAALAND_FRICTION_FACTOR_U
 * @param re Finite Reynolds number > 0, dimensionless.
 * @param rel_roughness Finite roughness/diameter in [0,1], dimensionless.
 * @param u_re Standard deviation of re; empty counts as 0.
 * @param u_rel_roughness Standard deviation of rel_roughness; empty counts as 0.
 * @returns One row [value, std_dev, note]. */
export const haaland_friction_factor_u = (
  re: number,
  rel_roughness: number,
  u_re: number,
  u_rel_roughness: number,
): Cells =>
  call(() => {
    const [a, b] = measured([re, rel_roughness], [u_re, u_rel_roughness]) as [MeasuredArg, MeasuredArg];
    return one(engine().f64.haalandFrictionFactor(a, b));
  });
/** Calculate Colebrook friction and its Reynolds derivative with uncertainty.
 * @customfunction COLEBROOK_FRICTION_FACTOR_U
 * @param re Finite Reynolds number >= 4000, dimensionless.
 * @param rel_roughness Finite roughness/diameter in [0,1], dimensionless.
 * @param u_re Standard deviation of re; empty counts as 0.
 * @param u_rel_roughness Standard deviation of rel_roughness; empty counts as 0.
 * @returns Two rows [value, std_dev, note]: factor, then derivative. */
export const colebrook_friction_factor_u = (
  re: number,
  rel_roughness: number,
  u_re: number,
  u_rel_roughness: number,
): Cells =>
  call(() => {
    const [a, b] = measured([re, rel_roughness], [u_re, u_rel_roughness]) as [MeasuredArg, MeasuredArg];
    return rows(engine().f64.colebrookFrictionFactor(a, b), ["factor", "derivative"]);
  });
/** Calculate Hazen-Williams resistance with uncertainty.
 * @customfunction HAZEN_WILLIAMS_RESISTANCE_U
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param c Finite coefficient > 0, dimensionless.
 * @param u_length Standard deviation of length, m; empty counts as 0.
 * @param u_diameter Standard deviation of diameter, m; empty counts as 0.
 * @param u_c Standard deviation of c; empty counts as 0.
 * @returns One row [value, std_dev, note]. */
export const hazen_williams_resistance_u = (
  length: number,
  diameter: number,
  c: number,
  u_length: number,
  u_diameter: number,
  u_c: number,
): Cells =>
  call(() => {
    const [a, b, d] = measured([length, diameter, c], [u_length, u_diameter, u_c]) as [MeasuredArg, MeasuredArg, MeasuredArg];
    return one(engine().f64.hazenWilliamsResistance(a, b, d));
  });
/** Calculate Hazen-Williams head loss and slope with uncertainty.
 * @customfunction HAZEN_WILLIAMS_LOSS_U
 * @param q Finite flow, m^3/s, either sign.
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param c Finite coefficient > 0, dimensionless.
 * @param u_q Standard deviation of q, m^3/s; empty counts as 0.
 * @param u_length Standard deviation of length, m; empty counts as 0.
 * @param u_diameter Standard deviation of diameter, m; empty counts as 0.
 * @param u_c Standard deviation of c; empty counts as 0.
 * @returns Two rows [value, std_dev, note]: loss, then slope. */
export const hazen_williams_loss_u = (
  q: number,
  length: number,
  diameter: number,
  c: number,
  u_q: number,
  u_length: number,
  u_diameter: number,
  u_c: number,
): Cells =>
  call(() => {
    const [a, b, d, e] = measured([q, length, diameter, c], [u_q, u_length, u_diameter, u_c]) as [MeasuredArg, MeasuredArg, MeasuredArg, MeasuredArg];
    return rows(engine().f64.hazenWilliamsLoss(a, b, d, e), ["loss", "slope"]);
  });
/** Calculate rounded Hazen-Williams head loss and slope with uncertainty.
 * @customfunction HAZEN_WILLIAMS_LOSS_RHW_U
 * @param q Finite flow, m^3/s, either sign.
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param c Finite coefficient > 0, dimensionless.
 * @param u_q Standard deviation of q, m^3/s; empty counts as 0.
 * @param u_length Standard deviation of length, m; empty counts as 0.
 * @param u_diameter Standard deviation of diameter, m; empty counts as 0.
 * @param u_c Standard deviation of c; empty counts as 0.
 * @returns Two rows [value, std_dev, note]: loss, then slope. */
export const hazen_williams_loss_rhw_u = (
  q: number,
  length: number,
  diameter: number,
  c: number,
  u_q: number,
  u_length: number,
  u_diameter: number,
  u_c: number,
): Cells =>
  call(() => {
    const [a, b, d, e] = measured([q, length, diameter, c], [u_q, u_length, u_diameter, u_c]) as [MeasuredArg, MeasuredArg, MeasuredArg, MeasuredArg];
    return rows(engine().f64.hazenWilliamsLossRhw(a, b, d, e), ["loss", "slope"]);
  });
/** Calculate Darcy-Weisbach head loss and slope with uncertainty.
 * @customfunction DARCY_WEISBACH_LOSS_U
 * @param q Finite flow, m^3/s, either sign.
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param roughness Finite absolute roughness >= 0, m.
 * @param viscosity Finite kinematic viscosity > 0, m^2/s.
 * @param u_q Standard deviation of q, m^3/s; empty counts as 0.
 * @param u_length Standard deviation of length, m; empty counts as 0.
 * @param u_diameter Standard deviation of diameter, m; empty counts as 0.
 * @param u_roughness Standard deviation of roughness, m; empty counts as 0.
 * @param u_viscosity Standard deviation of viscosity, m^2/s; empty counts as 0.
 * @returns Two rows [value, std_dev, note]: loss, then slope. */
export const darcy_weisbach_loss_u = (
  q: number,
  length: number,
  diameter: number,
  roughness: number,
  viscosity: number,
  u_q: number,
  u_length: number,
  u_diameter: number,
  u_roughness: number,
  u_viscosity: number,
): Cells =>
  call(() => {
    const [a, b, d, e, g] = measured([q, length, diameter, roughness, viscosity], [u_q, u_length, u_diameter, u_roughness, u_viscosity]) as [MeasuredArg, MeasuredArg, MeasuredArg, MeasuredArg, MeasuredArg];
    return rows(engine().f64.darcyWeisbachLoss(a, b, d, e, g), ["loss", "slope"]);
  });
/** Calculate Darcy-Weisbach head loss and slope with the Colebrook-White law and uncertainty.
 * @customfunction DARCY_WEISBACH_LOSS_CW_U
 * @param q Finite flow, m^3/s, either sign.
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param roughness Finite absolute roughness >= 0, m.
 * @param viscosity Finite kinematic viscosity > 0, m^2/s.
 * @param u_q Standard deviation of q, m^3/s; empty counts as 0.
 * @param u_length Standard deviation of length, m; empty counts as 0.
 * @param u_diameter Standard deviation of diameter, m; empty counts as 0.
 * @param u_roughness Standard deviation of roughness, m; empty counts as 0.
 * @param u_viscosity Standard deviation of viscosity, m^2/s; empty counts as 0.
 * @returns Two rows [value, std_dev, note]: loss, then slope. */
export const darcy_weisbach_loss_cw_u = (
  q: number,
  length: number,
  diameter: number,
  roughness: number,
  viscosity: number,
  u_q: number,
  u_length: number,
  u_diameter: number,
  u_roughness: number,
  u_viscosity: number,
): Cells =>
  call(() => {
    const [a, b, d, e, g] = measured([q, length, diameter, roughness, viscosity], [u_q, u_length, u_diameter, u_roughness, u_viscosity]) as [MeasuredArg, MeasuredArg, MeasuredArg, MeasuredArg, MeasuredArg];
    return rows(engine().f64.darcyWeisbachLossCw(a, b, d, e, g), ["loss", "slope"]);
  });
/** Calculate Manning head loss and slope with uncertainty.
 * @customfunction MANNING_LOSS_U
 * @param q Finite flow, m^3/s, either sign.
 * @param length Finite length > 0, m.
 * @param diameter Finite diameter > 0, m.
 * @param n Finite Manning coefficient > 0, s/m^(1/3).
 * @param u_q Standard deviation of q, m^3/s; empty counts as 0.
 * @param u_length Standard deviation of length, m; empty counts as 0.
 * @param u_diameter Standard deviation of diameter, m; empty counts as 0.
 * @param u_n Standard deviation of n; empty counts as 0.
 * @returns Two rows [value, std_dev, note]: loss, then slope. */
export const manning_loss_u = (
  q: number,
  length: number,
  diameter: number,
  n: number,
  u_q: number,
  u_length: number,
  u_diameter: number,
  u_n: number,
): Cells =>
  call(() => {
    const [a, b, d, e] = measured([q, length, diameter, n], [u_q, u_length, u_diameter, u_n]) as [MeasuredArg, MeasuredArg, MeasuredArg, MeasuredArg];
    return rows(engine().f64.manningLoss(a, b, d, e), ["loss", "slope"]);
  });
/** Calculate minor head loss and slope with uncertainty.
 * @customfunction MINOR_LOSS_U
 * @param q Finite flow, m^3/s, either sign.
 * @param diameter Finite diameter > 0, m.
 * @param k Finite loss coefficient >= 0, dimensionless.
 * @param u_q Standard deviation of q, m^3/s; empty counts as 0.
 * @param u_diameter Standard deviation of diameter, m; empty counts as 0.
 * @param u_k Standard deviation of k; empty counts as 0.
 * @returns Two rows [value, std_dev, note]: loss, then slope. */
export const minor_loss_u = (
  q: number,
  diameter: number,
  k: number,
  u_q: number,
  u_diameter: number,
  u_k: number,
): Cells =>
  call(() => {
    const [a, b, d] = measured([q, diameter, k], [u_q, u_diameter, u_k]) as [MeasuredArg, MeasuredArg, MeasuredArg];
    return rows(engine().f64.minorLoss(a, b, d), ["loss", "slope"]);
  });
/** Calculate emitter flow and its pressure derivative with uncertainty.
 * @customfunction EMITTER_FLOW_U
 * @param coefficient Finite coefficient >= 0, m^3/s at 1 m of head.
 * @param exponent Finite dimensionless exponent > 0.
 * @param pressure Finite pressure head, m; <= 0 gives zero flow and slope.
 * @param u_coefficient Standard deviation of coefficient; empty counts as 0.
 * @param u_exponent Standard deviation of exponent; empty counts as 0.
 * @param u_pressure Standard deviation of pressure, m; empty counts as 0.
 * @returns Two rows [value, std_dev, note]: flow, then slope. */
export const emitter_flow_u = (
  coefficient: number,
  exponent: number,
  pressure: number,
  u_coefficient: number,
  u_exponent: number,
  u_pressure: number,
): Cells =>
  call(() => {
    const [a, b, d] = measured([coefficient, exponent, pressure], [u_coefficient, u_exponent, u_pressure]) as [MeasuredArg, MeasuredArg, MeasuredArg];
    return rows(engine().f64.emitterFlow(a, b, d), ["flow", "slope"]);
  });
/** Calculate pressure-driven demand and its pressure derivative with uncertainty.
 * @customfunction PRESSURE_DEMAND_U
 * @param required Finite required flow >= 0, m^3/s.
 * @param p_min Finite minimum pressure head, m.
 * @param p_required Finite required pressure head > p_min, m.
 * @param pressure Finite pressure head, m.
 * @param exponent Finite dimensionless exponent > 0.
 * @param u_required Standard deviation of required, m^3/s; empty counts as 0.
 * @param u_p_min Standard deviation of p_min, m; empty counts as 0.
 * @param u_p_required Standard deviation of p_required, m; empty counts as 0.
 * @param u_pressure Standard deviation of pressure, m; empty counts as 0.
 * @param u_exponent Standard deviation of exponent; empty counts as 0.
 * @returns Two rows [value, std_dev, note]: flow, then slope. */
export const pressure_demand_u = (
  required: number,
  p_min: number,
  p_required: number,
  pressure: number,
  exponent: number,
  u_required: number,
  u_p_min: number,
  u_p_required: number,
  u_pressure: number,
  u_exponent: number,
): Cells =>
  call(() => {
    const [a, b, d, e, g] = measured([required, p_min, p_required, pressure, exponent], [u_required, u_p_min, u_p_required, u_pressure, u_exponent]) as [MeasuredArg, MeasuredArg, MeasuredArg, MeasuredArg, MeasuredArg];
    return rows(engine().f64.pressureDemand(a, b, d, e, g), ["flow", "slope"]);
  });
/** Fit a pump curve through a design point with uncertainty.
 * @customfunction PUMP_CURVE_ONE_POINT_U
 * @param flow Finite design flow > 0, m^3/s.
 * @param head Finite head > 0, m.
 * @param u_flow Standard deviation of flow, m^3/s; empty counts as 0.
 * @param u_head Standard deviation of head, m; empty counts as 0.
 * @returns Three rows [value, std_dev, note]: h0, r, then c. */
export const pump_curve_one_point_u = (
  flow: number,
  head: number,
  u_flow: number,
  u_head: number,
): Cells =>
  call(() => {
    const [a, b] = measured([flow, head], [u_flow, u_head]) as [MeasuredArg, MeasuredArg];
    return rows(engine().f64.pumpCurveOnePoint(a, b), ["h0", "r", "c"]);
  });

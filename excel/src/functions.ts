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

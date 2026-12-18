import { load } from "../../wasm/js/fluid-network.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const registrations = {
  EMITTER_FLOW: functions.emitter_flow,
  PRESSURE_DEMAND: functions.pressure_demand,
  LDLT_SOLVE: functions.ldlt_solve,
  WORK_LEN: functions.work_len,
  CHECK_SLICES: functions.check_slices,
  REYNOLDS: functions.reynolds,
  DARCY_FRICTION_FACTOR: functions.darcy_friction_factor,
  DARCY_WEISBACH_LOSS: functions.darcy_weisbach_loss,
  COLEBROOK_FRICTION_FACTOR: functions.colebrook_friction_factor,
  CHURCHILL_FRICTION_FACTOR: functions.churchill_friction_factor,
  HAALAND_FRICTION_FACTOR: functions.haaland_friction_factor,
  HAZEN_WILLIAMS_RESISTANCE: functions.hazen_williams_resistance,
  HAZEN_WILLIAMS_LOSS: functions.hazen_williams_loss,
  HAZEN_WILLIAMS_LOSS_RHW: functions.hazen_williams_loss_rhw,
  DARCY_WEISBACH_LOSS_CW: functions.darcy_weisbach_loss_cw,
  INP_COUNTS: functions.inp_counts,
  INP_READ: functions.inp_read,
  INP_LENGTH_FACTOR: functions.inp_length_factor,
  INP_DIAMETER_FACTOR: functions.inp_diameter_factor,
  INP_TIMES_READ: functions.inp_times_read,
  FLOW_UNIT_FACTOR: functions.flow_unit_factor,
  MANNING_LOSS: functions.manning_loss,
  MINOR_LOSS: functions.minor_loss,
  PIPE_LOSS: functions.pipe_loss,
  PUMP_CURVE_ONE_POINT: functions.pump_curve_one_point,
  PUMP_CURVE_THREE_POINTS: functions.pump_curve_three_points,
  PUMP_GAIN: functions.pump_gain,
  PUMP_FLOW_AT_HEAD: functions.pump_flow_at_head,
  TANK_AREA: functions.tank_area,
  TANK_VOLUME: functions.tank_volume,
  TANK_STEP: functions.tank_step,
  PATTERN_FACTOR: functions.pattern_factor,
  CURVE_TANK_VOLUME: functions.curve_tank_volume,
  CURVE_TANK_LEVEL: functions.curve_tank_level,
  TANK_FILL_TIME: functions.tank_fill_time,
  CURVE_TANK_FILL_TIME: functions.curve_tank_fill_time,
  CURVE_TANK_STEP: functions.curve_tank_step,
  EPS_RUN: functions.eps_run,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_fluid_network_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
      "#N/A": CustomFunctions.ErrorCode.notAvailable,
      "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
    };
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});

import { load } from "../../wasm/js/fluid-network.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as uncertain from "./uncertain.ts";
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
  BULK_DECAY: functions.bulk_decay,
  WALL_RATE_FIRST_ORDER: functions.wall_rate_first_order,
  PIPE_TRAVEL_TIME: functions.pipe_travel_time,
  PIPE_STEP_OUTLET_LAG: functions.pipe_step_outlet_lag,
  TANK_CMIX_STEP: functions.tank_cmix_step,
  TANK_EVENT_TIME_LIN: functions.tank_event_time_lin,
  CURVE_TANK_EVENT_TIME_LIN: functions.curve_tank_event_time_lin,
  NODE_MIX: functions.node_mix,
  TANK_FIFO_OUTFLOW: functions.tank_fifo_outflow,
  TANK_LIFO_OUTFLOW: functions.tank_lifo_outflow,
  EVENT_STEP: functions.event_step,
  INP_PATTERN_READ: functions.inp_pattern_read,
  INP_CURVE_READ: functions.inp_curve_read,
  INP_PUMP_READ: functions.inp_pump_read,
  INP_VALVE_READ: functions.inp_valve_read,
  INP_WRITE: functions.inp_write,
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
  EPS_RUN_CURVE_EULER: functions.eps_run_curve_euler,
  EPS_RUN_CURVE_TRAP: functions.eps_run_curve_trap,
  REYNOLDS_U: uncertain.reynolds_u,
  DARCY_FRICTION_FACTOR_U: uncertain.darcy_friction_factor_u,
  CHURCHILL_FRICTION_FACTOR_U: uncertain.churchill_friction_factor_u,
  HAALAND_FRICTION_FACTOR_U: uncertain.haaland_friction_factor_u,
  COLEBROOK_FRICTION_FACTOR_U: uncertain.colebrook_friction_factor_u,
  HAZEN_WILLIAMS_RESISTANCE_U: uncertain.hazen_williams_resistance_u,
  HAZEN_WILLIAMS_LOSS_U: uncertain.hazen_williams_loss_u,
  HAZEN_WILLIAMS_LOSS_RHW_U: uncertain.hazen_williams_loss_rhw_u,
  DARCY_WEISBACH_LOSS_U: uncertain.darcy_weisbach_loss_u,
  DARCY_WEISBACH_LOSS_CW_U: uncertain.darcy_weisbach_loss_cw_u,
  MANNING_LOSS_U: uncertain.manning_loss_u,
  MINOR_LOSS_U: uncertain.minor_loss_u,
  EMITTER_FLOW_U: uncertain.emitter_flow_u,
  PRESSURE_DEMAND_U: uncertain.pressure_demand_u,
  PUMP_CURVE_ONE_POINT_U: uncertain.pump_curve_one_point_u,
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

#ifndef PARAM_S1
#define PARAM_S1 double a
#define PARAM_S2 double a, double b
#define PARAM_S3 PARAM_PAIR3
#define PARAM_P2 PARAM_S2
#define PARAM_PAIR2 PARAM_S2
#define TYPE_PAIR2 TYPE_S2
#define PARAM_P4 double a, double b, double c, double d
#define PARAM_Q1 XLOPER12 *a
#define PARAM_QB XLOPER12 *a, double b
#define PARAM_QBB XLOPER12 *a, double b, double c
#define PARAM_QBBB XLOPER12 *a, double b, double c, double d
#define PARAM_QQB XLOPER12 *a, XLOPER12 *b, double c
#define PARAM_QQ PARAM_SOLVE
#define PARAM_Q4 XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d
#define PARAM_EVENT PARAM_PAIR3
#define PARAM_T1 PARAM_Q1
#define PARAM_TB PARAM_QB
#define PARAM_TT PARAM_QQ
#define PARAM_CT XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, double f, double g, double h
#define PARAM_CP XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, XLOPER12 *f
#define PARAM_CR XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, XLOPER12 *f, double g
#define TYPE_EVENT "QBBB$"
#define TYPE_T1 TYPE_Q1
#define TYPE_TB TYPE_QB
#define TYPE_TT TYPE_QQ
#define TYPE_CT "QQQQQQBBB$"
#define TYPE_CP "QQQQQQQ$"
#define TYPE_CR "QQQQQQQB$"
#define TYPE_S1 "QB$"
#define TYPE_S2 "QBB$"
#define TYPE_S3 "QBBB$"
#define TYPE_P2 TYPE_S2
#define TYPE_P4 "QBBBB$"
#define TYPE_Q1 "QQ$"
#define TYPE_QB "QQB$"
#define TYPE_QBB "QQBB$"
#define TYPE_QBBB "QQBBB$"
#define TYPE_QQB "QQQB$"
#define TYPE_QQ "QQQ$"
#define TYPE_Q4 "QQQQQ$"
#endif
UDF(emitter_flow, EMITTER_FLOW, PAIR3, "Emitter flow (m^3/s) and pressure derivative (m^2/s); coefficient, exponent, pressure (m).")
UDF(pressure_demand, PRESSURE_DEMAND, PAIR5, "Demand (m^3/s) and derivative (m^2/s); required flow, minimum and required pressure, pressure (m), exponent.")
UDF(ldlt_solve, LDLT_SOLVE, SOLVE, "Dimensionless matrix and RHS ranges, row by row; column of factors then solution.")
UDF(work_len, WORK_LEN, COUNTS, "Scratch values (dimensionless); junction and pipe integer counts >= 0.")
UDF(check_slices, CHECK_SLICES, Q4, "Validate packed network, work, heads (m), flows (m^3/s).")
UDF(reynolds, REYNOLDS, S3, "Reynolds number; flow (m^3/s), diameter (m), viscosity (m^2/s).")
UDF(darcy_friction_factor, DARCY_FRICTION_FACTOR, S2, "Dimensionless friction factor; Reynolds number, relative roughness.")
UDF(darcy_weisbach_loss, DARCY_WEISBACH_LOSS, PAIR5, "Loss (m), derivative; flow (m^3/s), length, diameter, roughness (m), viscosity (m^2/s).")
UDF(colebrook_friction_factor, COLEBROOK_FRICTION_FACTOR, PAIR2, "Dimensionless factor and derivative; Reynolds number, relative roughness.")
UDF(churchill_friction_factor, CHURCHILL_FRICTION_FACTOR, S2, "Dimensionless friction factor; Reynolds number, relative roughness.")
UDF(haaland_friction_factor, HAALAND_FRICTION_FACTOR, S2, "Dimensionless friction factor; Reynolds number, relative roughness.")
UDF(hazen_williams_resistance, HAZEN_WILLIAMS_RESISTANCE, S3, "Resistance in SI; length, diameter (m), coefficient.")
UDF(hazen_williams_loss, HAZEN_WILLIAMS_LOSS, P4, "Loss (m), derivative; flow (m^3/s), length, diameter (m), coefficient.")
UDF(inp_counts, INP_COUNTS, Q1, "UTF-8 text or byte range; counts of junctions, reservoirs, tanks, pipes.")
UDF(inp_read, INP_READ, QQ, "UTF-8 text or byte range; table capacities (junctions, reservoirs, tanks, pipes); IDs as byte offsets and lengths, records in SI, units, law.")
UDF(flow_unit_factor, FLOW_UNIT_FACTOR, S1, "Flow unit integer code 0..9; factor (m^3/s per input unit).")
UDF(manning_loss, MANNING_LOSS, P4, "Loss (m), derivative; flow (m^3/s), length, diameter (m), n.")
UDF(minor_loss, MINOR_LOSS, PAIR3, "Loss (m), derivative; flow (m^3/s), diameter (m), coefficient.")
UDF(pipe_loss, PIPE_LOSS, QQB, "Law [kind, viscosity (m^2/s)], pipe [start,end,length,diameter,roughness,minor,open], flow (m^3/s); loss (m), derivative.")
UDF(pump_curve_one_point, PUMP_CURVE_ONE_POINT, P2, "Flow (m^3/s), head (m); curve h0, r, c in SI.")
UDF(pump_curve_three_points, PUMP_CURVE_THREE_POINTS, Q1, "Three flow (m^3/s), head (m) pairs; curve h0, r, c in SI.")
UDF(pump_gain, PUMP_GAIN, QBB, "Curve h0,r,c; relative speed, flow (m^3/s); gain (m), derivative.")
UDF(pump_flow_at_head, PUMP_FLOW_AT_HEAD, QBB, "Curve h0,r,c; relative speed, head (m); flow (m^3/s), derivative.")
UDF(tank_area, TANK_AREA, Q1, "Tank [elevation,initial,min,max,diameter] (m); area (m^2).")
UDF(tank_volume, TANK_VOLUME, QB, "Tank [elevation,initial,min,max,diameter] (m), level (m); volume (m^3).")
UDF(tank_step, TANK_STEP, QBBB, "Tank [elevation,initial,min,max,diameter] (m), level (m), inflow (m^3/s), dt (s); level (m).")
UDF(pattern_factor, PATTERN_FACTOR, QBB, "Dimensionless factor range, step (s), time (s); factor.")
UDF(curve_tank_volume, CURVE_TANK_VOLUME, QB, "Level (m), volume (m^3) pairs, level (m); volume (m^3).")
UDF(curve_tank_level, CURVE_TANK_LEVEL, QB, "Level (m), volume (m^3) pairs, volume (m^3); level (m).")
UDF(tank_fill_time, TANK_FILL_TIME, QBB, "Tank [elevation,initial,min,max,diameter] (m), level (m), inflow (m^3/s); time (s).")
UDF(curve_tank_fill_time, CURVE_TANK_FILL_TIME, QBB, "Level (m), volume (m^3) pairs, level (m), inflow (m^3/s); time (s).")
UDF(curve_tank_step, CURVE_TANK_STEP, QBBB, "Level (m), volume (m^3) pairs, level (m), inflow (m^3/s), dt (s); level (m).")
UDF(eps_run, EPS_RUN, Q4, "Packed model (SI), options [tolerance,iterations], work buffers, result buffers; heads (m), flows (m^3/s), levels (m).")
UDF(eps_run_curve_euler, EPS_RUN_CURVE_EULER, Q4, "As EPS_RUN with Euler level steps; the model ends with one counted table of level (m), volume (m^3) pairs for each tank.")
UDF(eps_run_curve_trap, EPS_RUN_CURVE_TRAP, Q4, "As EPS_RUN with trapezoidal level steps; work also holds junction and pipe counts of extra values; curves as EPS_RUN_CURVE_EULER.")
UDF(hazen_williams_loss_rhw, HAZEN_WILLIAMS_LOSS_RHW, P4, "Loss (m), derivative, rounded form; flow (m^3/s), length, diameter (m), coefficient.")
UDF(darcy_weisbach_loss_cw, DARCY_WEISBACH_LOSS_CW, PAIR5, "Loss (m), derivative, Colebrook-White; flow (m^3/s), length, diameter, roughness (m), viscosity (m^2/s).")
UDF(event_step, EVENT_STEP, EVENT, "Shortened step (s); step (s), event time (s), has_event 0 or 1.")
UDF(node_mix, NODE_MIX, QQ, "Flow-weighted concentration at a node; flows range, concentrations range of the same length.")
UDF(tank_fifo_outflow, TANK_FIFO_OUTFLOW, QQB, "FIFO tank outflow concentration; volumes range, concentrations range, outflow volume.")
UDF(tank_lifo_outflow, TANK_LIFO_OUTFLOW, QQB, "LIFO tank outflow concentration; volumes range, concentrations range, outflow volume.")
UDF(inp_length_factor, INP_LENGTH_FACTOR, S1, "Length factor (m per file unit); flow unit integer code 0..9.")
UDF(inp_diameter_factor, INP_DIAMETER_FACTOR, S1, "Pipe diameter factor (m per file unit); flow unit integer code 0..9.")
UDF(inp_times_read, INP_TIMES_READ, T1, "UTF-8 text or byte range; duration, hydraulic step, pattern step (s).")
UDF(inp_pattern_read, INP_PATTERN_READ, TT, "UTF-8 text or byte range, pattern ID text; the multipliers (dimensionless).")
UDF(inp_pump_read, INP_PUMP_READ, TB, "UTF-8 text or byte range, pump index; found, then id, node1, node2, curve as byte offset and length, has_power, power, speed.")
UDF(inp_valve_read, INP_VALVE_READ, TB, "UTF-8 text or byte range, valve index; found, then id, node1, node2 as byte offset and length, diameter, kind, setting, minor loss.")
UDF(inp_convert_si, INP_CONVERT_SI, QB, "Counts and records of the four tables as one range (junctions, reservoirs, tanks, pipes), flow unit code 0..9; the same layout in SI.")
UDF(inp_write, INP_WRITE, QQ, "UTF-8 text or byte range of the IDs, then counts, id offset and length with records, units, headloss; the INP text as byte values.")
UDF(controls_apply_time, CONTROLS_APPLY_TIME, CT, "Elevations, fixed heads, simple controls, rules, link states (open, setting pairs); previous time, has_previous 0 or 1, time (s); changed flag, then link states.")
UDF(controls_apply_pressure, CONTROLS_APPLY_PRESSURE, CP, "Elevations, fixed heads, simple controls, rules, heads (m), link states; changed flag, then link states.")
UDF(controls_apply_rules, CONTROLS_APPLY_RULES, CR, "Elevations, fixed heads, simple controls, rules, heads (m), link states; time (s); changed flag, then new link states.")
UDF(tank_event_time_lin, TANK_EVENT_TIME_LIN, QBBB, "Tank [elevation,initial,min,max,diameter] (m), level (m), target level (m), inflow (m^3/s); time (s), event flag 0 or 1.")
UDF(curve_tank_event_time_lin, CURVE_TANK_EVENT_TIME_LIN, QBBB, "Level (m), volume (m^3) pairs, level (m), target level (m), inflow (m^3/s); time (s), event flag 0 or 1.")
UDF(inp_curve_read, INP_CURVE_READ, TT, "UTF-8 text or byte range, curve ID text; the level or flow, value pairs of the curve.")

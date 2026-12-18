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
UDF(hazen_williams_loss_rhw, HAZEN_WILLIAMS_LOSS_RHW, P4, "Loss (m), derivative, rounded form; flow (m^3/s), length, diameter (m), coefficient.")
UDF(darcy_weisbach_loss_cw, DARCY_WEISBACH_LOSS_CW, PAIR5, "Loss (m), derivative, Colebrook-White; flow (m^3/s), length, diameter, roughness (m), viscosity (m^2/s).")

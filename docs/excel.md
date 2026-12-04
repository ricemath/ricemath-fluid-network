# Excel add-in

## Status

The Office.js custom functions, metadata, shared runtime, build, and checked example
are implemented. Nothing is published to AppSource or npm. The XLL chain follows;
this add-in uses Office.js and WebAssembly.

## Functions

Use namespace `FLUIDNETWORK`, for example `=FLUIDNETWORK.REYNOLDS(0.1,0.2,0.000001)`.
All calculations use double precision (`f64`); there is no Excel single-precision form.
Inputs are caller data in SI units unless a function explicitly retains input-file units.
The functions calculate hydraulic quantities; they do not assess network adequacy.
Every scalar floating input must be finite. Counts and indices are dimensionless
integers in 0..16777216 unless a narrower range is stated.

Arguments below appear in formula order. A range is read row by row. A result row
spills into adjacent columns; a result column spills down. Leave those cells empty.
`CHECK_SLICES` returns TRUE; `LDLT_SOLVE`, `INP_READ`, and `EPS_RUN` return columns.
The other multi-value results are rows with the order given in the result table below.
Excel installations with different formula separators may need semicolons in place of commas.

| Excel name | Arguments, units and ranges | Rust function |
|---|---|---|
| `FLUIDNETWORK.EMITTER_FLOW` | `coefficient`: Finite coefficient >= 0, m^3/s at 1 m of head.; `exponent`: Finite dimensionless exponent > 0.; `pressure`: Finite pressure head, m; <= 0 gives zero flow and slope. | `demand::emitter_flow` |
| `FLUIDNETWORK.PRESSURE_DEMAND` | `required`: Finite required flow >= 0, m^3/s.; `p_min`: Finite minimum pressure head, m.; `p_required`: Finite required pressure head > p_min, m.; `pressure`: Finite pressure head, m.; `exponent`: Finite dimensionless exponent > 0. | `demand::pressure_demand` |
| `FLUIDNETWORK.LDLT_SOLVE` | `a`: Dimensionless matrix range, row-major; at least n*n values, lower triangle read.; `b`: Dimensionless right-hand-side range, n values, read row by row. | `linalg::ldlt_solve` |
| `FLUIDNETWORK.WORK_LEN` | `junctions`: Dimensionless integer count >= 0, <= 16777216; result must fit wasm usize.; `pipes`: Dimensionless integer count >= 0, <= 16777216; result must fit wasm usize. | `model::work_len` |
| `FLUIDNETWORK.CHECK_SLICES` | `net`: Network slots: counted junction (m,m^3/s), fixed (m), pipe (indices,m,m,roughness,K,0/1) records.; `work`: Scratch range, dimensionless; at least work_len values.; `heads`: Head range, m; one per junction.; `flows`: Flow range, m^3/s; one per pipe. | `model::check_slices` |
| `FLUIDNETWORK.REYNOLDS` | `q`: Finite flow, m^3/s, either sign.; `diameter`: Finite diameter > 0, m.; `viscosity`: Finite kinematic viscosity > 0, m^2/s. | `darcy::reynolds` |
| `FLUIDNETWORK.DARCY_FRICTION_FACTOR` | `re`: Finite Reynolds number > 0, dimensionless.; `rel_roughness`: Finite roughness/diameter >= 0, dimensionless. | `darcy::darcy_friction_factor` |
| `FLUIDNETWORK.DARCY_WEISBACH_LOSS` | `q`: Finite flow, m^3/s, either sign.; `length`: Finite length > 0, m.; `diameter`: Finite diameter > 0, m.; `roughness`: Finite absolute roughness >= 0, m.; `viscosity`: Finite kinematic viscosity > 0, m^2/s. | `darcy::darcy_weisbach_loss` |
| `FLUIDNETWORK.COLEBROOK_FRICTION_FACTOR` | `re`: Finite Reynolds number >= 4000, dimensionless.; `rel_roughness`: Finite roughness/diameter in [0,1], dimensionless. | `darcy::colebrook_friction_factor` |
| `FLUIDNETWORK.CHURCHILL_FRICTION_FACTOR` | `re`: Finite Reynolds number > 0, dimensionless.; `rel_roughness`: Finite roughness/diameter in [0,1], dimensionless. | `darcy::churchill_friction_factor` |
| `FLUIDNETWORK.HAALAND_FRICTION_FACTOR` | `re`: Finite Reynolds number > 0, dimensionless.; `rel_roughness`: Finite roughness/diameter in [0,1], dimensionless. | `darcy::haaland_friction_factor` |
| `FLUIDNETWORK.HAZEN_WILLIAMS_RESISTANCE` | `length`: Finite length > 0, m.; `diameter`: Finite diameter > 0, m.; `c`: Finite coefficient > 0, dimensionless. | `headloss::hazen_williams_resistance` |
| `FLUIDNETWORK.HAZEN_WILLIAMS_LOSS` | `q`: Finite flow, m^3/s, either sign.; `length`: Finite length > 0, m.; `diameter`: Finite diameter > 0, m.; `c`: Finite coefficient > 0, dimensionless. | `headloss::hazen_williams_loss` |
| `FLUIDNETWORK.INP_COUNTS` | `text`: Input text in file units; supported junction, reservoir, tank, pipe and options sections. | `inp::inp_counts` |
| `FLUIDNETWORK.INP_READ` | `text`: Input text in file units; supported junction, reservoir, tank, pipe and options sections.; `tables`: [junctions,reservoirs,tanks,pipes] integer capacities, each 0..16777216, dimensionless. | `inp::inp_read` |
| `FLUIDNETWORK.FLOW_UNIT_FACTOR` | `units`: Integer 0..9: CFS,GPM,MGD,IMGD,AFD,LPS,LPM,MLD,CMH,CMD, dimensionless. | `inp::flow_unit_factor` |
| `FLUIDNETWORK.MANNING_LOSS` | `q`: Finite flow, m^3/s, either sign.; `length`: Finite length > 0, m.; `diameter`: Finite diameter > 0, m.; `n`: Finite Manning coefficient > 0, s/m^(1/3). | `manning::manning_loss` |
| `FLUIDNETWORK.MINOR_LOSS` | `q`: Finite flow, m^3/s, either sign.; `diameter`: Finite diameter > 0, m.; `k`: Finite loss coefficient >= 0, dimensionless. | `minor::minor_loss` |
| `FLUIDNETWORK.PIPE_LOSS` | `law`: [code, viscosity m^2/s]: 0 HazenWilliams, 1 DarcyWeisbach, 2 ChezyManning; viscosity > 0 for 1.; `pipe`: [start,end,length m,diameter m,roughness,minor_loss,open]; length, diameter, roughness > 0, minor_loss >= 0.; `q`: Finite flow, m^3/s, either sign. | `law::pipe_loss` |
| `FLUIDNETWORK.PUMP_CURVE_ONE_POINT` | `flow`: Finite design flow > 0, m^3/s.; `head`: Finite head > 0, m. | `pump::pump_curve_one_point` |
| `FLUIDNETWORK.PUMP_CURVE_THREE_POINTS` | `points`: Three (flow m^3/s, head m) pairs: q0=0<q1<q2, h0>h1>h2>=0. | `pump::pump_curve_three_points` |
| `FLUIDNETWORK.PUMP_GAIN` | `curve`: Finite [h0>0,r>=0,c>0] pump curve, m and m/(m^3/s)^c.; `speed`: Finite relative speed > 0, dimensionless.; `q`: Finite flow >= 0, m^3/s. | `pump::pump_gain` |
| `FLUIDNETWORK.PUMP_FLOW_AT_HEAD` | `curve`: Finite [h0>0,r>0,c>0] pump curve, m and m/(m^3/s)^c.; `speed`: Finite relative speed > 0, dimensionless.; `head`: Finite head >= 0 and below shutoff, m. | `pump::pump_flow_at_head` |
| `FLUIDNETWORK.TANK_AREA` | `tank`: [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0. | `tank::tank_area` |
| `FLUIDNETWORK.TANK_VOLUME` | `tank`: [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.; `level`: Finite level within tank limits, m. | `tank::tank_volume` |
| `FLUIDNETWORK.TANK_STEP` | `tank`: [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.; `level`: Finite level within tank limits, m.; `inflow`: Finite inflow, m^3/s, either sign.; `dt`: Finite time step > 0, s. | `tank::tank_step` |
| `FLUIDNETWORK.PATTERN_FACTOR` | `factors`: Nonempty range of finite dimensionless factors >= 0.; `step`: Finite pattern step > 0, s.; `time`: Finite time >= 0, s. | `tank::pattern_factor` |
| `FLUIDNETWORK.CURVE_TANK_VOLUME` | `curve`: At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.; `level`: Finite level within tank limits, m. | `tank::curve_tank_volume` |
| `FLUIDNETWORK.CURVE_TANK_LEVEL` | `curve`: At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.; `volume`: Finite volume within curve limits, m^3. | `tank::curve_tank_level` |
| `FLUIDNETWORK.TANK_FILL_TIME` | `tank`: [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.; `level`: Finite level within tank limits, m.; `inflow`: Finite inflow, m^3/s; sign selects the limit; zero gives NoValue. | `tank::tank_fill_time` |
| `FLUIDNETWORK.CURVE_TANK_FILL_TIME` | `curve`: At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.; `level`: Finite level within tank limits, m.; `inflow`: Finite inflow, m^3/s; sign selects the limit; zero gives NoValue. | `tank::curve_tank_fill_time` |
| `FLUIDNETWORK.CURVE_TANK_STEP` | `curve`: At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.; `level`: Finite level within tank limits, m.; `inflow`: Finite inflow, m^3/s, either sign.; `dt`: Finite time step > 0, s. | `tank::curve_tank_step` |
| `FLUIDNETWORK.EPS_RUN` | `model`: Counted junction, reservoir, tank, pipe records, law, counted pattern, pattern_step s, hydraulic_step s > 0, steps integer >= 1.; `options`: [tolerance, max_iterations], dimensionless, finite > 0; iterations whole <= 16777216.; `buffers`: Counted work, junction and fixed records; sizes >= work_len, nj and nr+nt.; `results`: Counted heads (m), counted flows (m^3/s), remaining levels (m); sizes steps*nj, steps*np, (steps+1)*nt. | `eps::eps_run` |

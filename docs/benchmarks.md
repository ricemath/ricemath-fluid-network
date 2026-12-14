# Batch candidate selection

Scalar batch kernels use slices and at most 64 stack lanes. The scalar function defines each result and error.
No speed claim is made. Hardware kernels and their feature switch belong to later work.

| Public function candidates | Decision and reason |
|---|---|
| `reynolds` | Chosen. Fixed arithmetic over three numeric inputs; useful across many pipes. |
| `minor_loss` | Chosen. Fixed arithmetic over three numeric inputs; useful across many fittings; also covers two-value outputs. |
| `pump_curve_one_point` | Left out. Fixed arithmetic qualifies, but curve fitting is setup work. This first API focuses on repeated pipe and fitting evaluations. |
| `tank_area`, `tank_volume`, `tank_step`, `tank_fill_time` | Left out. Arithmetic qualifies, but these need tank records and level checks. The first API uses numeric slices for pipe and fitting evaluations. |
| `hazen_williams_resistance`, `hazen_williams_loss`, `manning_loss` | Left out. General powers dominate their formulas. |
| `darcy_friction_factor`, `darcy_weisbach_loss` | Left out. Turbulent cases use powers and logarithms; cases also branch by flow regime. |
| `colebrook_friction_factor` | Left out. Iteration has an early stop and uses logarithms. |
| `churchill_friction_factor`, `haaland_friction_factor` | Left out. Powers and logarithms dominate. |
| `pump_curve_three_points`, `pump_gain`, `pump_flow_at_head` | Left out. General powers or logarithms dominate. |
| `emitter_flow`, `pressure_demand` | Left out. General powers dominate active cases. |
| `curve_tank_volume`, `curve_tank_level`, `curve_tank_fill_time`, `curve_tank_step` | Left out. Validate and search a variable-length curve. |
| `pattern_factor` | Left out. Validates a variable-length pattern and selects one entry; little arithmetic. |
| `pipe_loss` | Left out. Dispatches to loss laws, most of which use general powers or logarithms. |
| `gga_solve`, `eps_run`, `ldlt_solve` | Left out. Coupled network or matrix operations, rather than independent arithmetic lanes. The network solve also stops on convergence. |
| `inp_counts`, `inp_read` | Left out. Text parsing and variable-length scans. |
| `flow_unit_factor` | Left out. Selects a constant; too little arithmetic to target. |
| `work_len`, `check_slices`, `Network::nodes`, `Network::check`, `Tank::check`, `Options::standard`, `Options::check` | Left out. Sizing, setup or validation helpers; no repeated hydraulic arithmetic kernel. |

`tests/batch.rs` compares scalar bits and errors for both types and replays independent references. No fixture or generator changes are needed.

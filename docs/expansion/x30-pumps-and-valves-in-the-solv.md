# X30: pumps and valves in the hydraulic solve

Status of each item after a search of `src/` by name. Controls and rules have their own section below. Pure mechanics only: no design rule or limit of any
standard is stated here. Pump curves and settings are caller inputs.

## Pumps and valves

- **pump**: already present, `src/pump.rs`. Signatures:
  `pump_curve_one_point<T: Float>(flow: T, head: T) -> Result<[T; 3], Error>`,
  `pump_curve_three_points<T: Float>(points: [[T; 2]; 3]) -> Result<[T; 3], Error>`,
  `pump_gain<T: Float>(curve: [T; 3], speed: T, q: T) -> Result<[T; 2], Error>`,
  `pump_flow_at_head<T: Float>(curve: [T; 3], speed: T, head: T) -> Result<[T; 2], Error>`.
  Pump status logic inside the solve (`src/gga.rs`, `gga_solve`) is left out, see the last item.
- **TCV (minor-loss part)**: already present, `src/minor.rs`,
  `minor_loss<T: Float>(q: T, diameter: T, k: T) -> Result<[T; 2], Error>`. This gives the head loss of a
  throttle valve with a caller-given loss coefficient. Status logic in the solve is left out.
- **check valve**: left out. Reason: `PLAN.md` lists status logic in the solve as a scope cut. A fixture for
  it needs `tools/oracle` generators and a `src/lib.rs` line, and `AGENTS.md` sections 2 and 3 forbid a
  function row to change them. The owner decided on a split: an oracle row first, then a code row.
- **PRV**: left out, same reason. Both methods (gradient method, Todini and Pilati 1988; active-set status
  update, Rossman, EPA/600/R-00/057) go to the code row, with the method abbreviation in the function name.
- **PSV**: left out, same reason and same two methods.
- **FCV**: left out, same reason.
- **TCV (status logic in the solve)**: left out, same reason.
- **shutoff (isolation) valve**: left out, same reason.
- **pump status logic in the solve** (closed pump): left out, same reason.

## Emitters and pressure-driven demand (PDD)

- **emitter flow**: already present, `src/demand.rs`,
  `emitter_flow<T: Float>(coefficient: T, exponent: T, pressure: T) -> Result<[T; 2], Error>`
  (`q = C p^gamma`, with slope).
- **PDD, power form (Wagner type)**: already present, `src/demand.rs`,
  `pressure_demand<T: Float>(required: T, p_min: T, p_required: T, pressure: T, exponent: T) -> Result<[T; 2], Error>`.
  Exponent 0.5 gives the form of Wagner et al. (1988).
- **PDD, cubic (FG93)**: left out for now. The code was written and removed again: a public function
  needs a spec, and a spec needs fixture rows, which `tools/check_specs.py` checks. Owner runs
  `tools/oracle/gen_fixtures.py`; the next row restores `pressure_demand_fg93` (Fujiwara and Ganesharajah 1993;
  `read: none`) in `src/demand.rs` with its replay test and spec entry.
- **emitters and PDD inside the solve** (`gga_solve`): left out. Reason: the solve takes plain demands;
  adding an argument needs `src/gga.rs`, `src/lib.rs` and oracle fixtures, which `AGENTS.md` sections 2 and 3
  forbid a function row to change. It goes to an oracle row, then a code row.
- **mpmath reference values for FG93**: left out (offline run; fixtures come from `tools/oracle`). The existing
  `tests/demand.rs` replays the mpmath fixtures for `emitter_flow` and `pressure_demand`.

## Controls and rules

All in `src/controls.rs`; tests in `tests/controls.rs`. A link is a number into the caller's `LinkState`
(status and setting). Source of the semantics: EPANET 2 Users Manual, EPA/600/R-00/057, written from memory
(`read: none`, no locator; the run had no network). No numeric reference values apply: the expected values
of the tests follow from the rule semantics. Rules of this crate, to check against the manual: strict
"above" and "below", `OR` before `AND`, no priority is lowest, equal priority goes to the first rule.

- **controls** (simple: pressure, head or tank level, time): built. `Controls::apply_pressure`,
  `Controls::apply_time`, and `Controls::solve`, which solves again until no link changes.
- **rules** (IF / THEN / ELSE with priority): built. `Controls::apply_rules`, called between time steps.
- **link status in the solve**: built for pipes (`Controls::solve` sets `Pipe::open`).
- **pump and valve settings**: built as states only. A pump speed (`pump_gain`) or a loss coefficient
  (`minor_loss`) is read by the caller; `gga_solve` holds no pumps or valves (see above).
- **control hooks inside `eps_run`**: left out. `eps_run` has no step callback; the caller runs the steps.
- **clock-time triggers**: left out. The crate has no start clock time; use the simulation time.
- **rule premises on flow, demand, tank fill or drain time**: left out. The task does not name them.

## C ABI and wasm/JavaScript/TypeScript

- **exported already** (C: `capi/src/lib.rs`, `rm_fluidnetwork_<name>` and `_f32`; wasm: `wasm/src/lib.rs`,
  `wasm/js/fluid-network.js` and `.d.ts`; replay tests `capi/tests/replay.rs`, `wasm/tests/replay.mjs`):
  `pump_curve_one_point`, `pump_curve_three_points`, `pump_gain`, `pump_flow_at_head`, `minor_loss`,
  `emitter_flow`, `pressure_demand`.
- **controls and rules** (`Controls::new`, `apply_time`, `apply_pressure`, `apply_rules`, `solve`): not exported.
  Waits for the owner: the flat encoding of controls, rules and link states for C and wasm is not decided.

## Go port

The native Go port (`go/`) holds `pump.go`, `minor.go`, `demand.go` (pump, `minor_loss`, `emitter_flow`, `pressure_demand`) and `controls.go` (`NewControls`, `ApplyTime`, `ApplyPressure`, `ApplyRules`, `Solve`), with tests in `go/controls_test.go` that mirror `tests/controls.rs`. Items marked "left out" above are not ported.

## Continuation

1. Oracle row: generators and fixtures for pump, check, PRV, PSV, FCV, TCV and shutoff, with independent
   reference values.
2. Code row: the new module, its `src/lib.rs` line, tests and spec, which read these fixtures.

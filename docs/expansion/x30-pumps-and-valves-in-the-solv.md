# X30: pumps and valves in the hydraulic solve

Status of each item after a search of `src/` by name. Pure mechanics only: no design rule or limit of any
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

## Continuation

1. Oracle row: generators and fixtures for pump, check, PRV, PSV, FCV, TCV and shutoff, with independent
   reference values.
2. Code row: the new module, its `src/lib.rs` line, tests and spec, which read these fixtures.

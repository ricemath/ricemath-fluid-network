# Expansion plan after release 0.1 (SVERIF 3)

Docs only. No code is written. Crate: `ricemath-fluid-network`, shelf row FLUID-5. Sizes are in rows of
size m. Oracle routes O, X and P are as in `spec/`. Each done-bar binding (C, wasm, Go, ctypes, pyo3) adds
about 1 row per function.

SKIPPED: no download was tried. Upstream sources were not read: the EPANET, WNTR and Todini-Pilati rows of
`PROVENANCE.md` are `not read`. Licences below are those of `PROVENANCE.md` and of the catalog row. Every
source marked "not read" needs a read, and a licence check, before work starts.

State since the plan was written: `spec/` now holds Colebrook-White, Churchill and Haaland factors, the
inverse pump curve, variable-area tank volume and level, and tank fill times. These PLAN.md cuts are done.

## Candidates

| # | Kind | Name and Rust signature sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `hazen_williams_loss_rounded<T: Float>(q, length, diameter, c) -> Result<[T;2], Error>` | Users of the rounded textbook form get the same numbers (PLAN.md G4 offers it as a later option) | PLAN.md G4; textbook formula | O, P | 1 | owner decision on the constants |
| 2 | Convenience | `hazen_williams_diameter<T: Float>(q, length, head_loss, c) -> Result<T, Error>` | Size a pipe from a given head loss: frequent use (inverse form) | inverse of the existing law; no outside source | O, P | 1 | none |
| 3 | Convenience | `darcy_flow_at_loss<T: Float>(h, length, diameter, roughness, nu) -> Result<T, Error>` | Flow from a measured head loss (inverse form), as `pump_flow_at_head` | own bracketed root; fluids 1.3.1 (MIT) for route X | O, X, P | 2 | a root helper without allocation |
| 4 | Convenience | `pipe_loss_batch<T: Float>(law, q: &[T], ..., out: &mut [[T;2]]) -> Result<(), Error>` | Evaluate a law over many flows without a caller loop (batch form) | own API | P | 1 | check of the no-allocation rule |
| 5 | Convenience | `darcy_loss_relative<T: Float>(q, length, diameter, rel_roughness, nu) -> Result<[T;2], Error>` | Users hold relative roughness e/d, not e (other normalisation) | textbook; fluids 1.3.1 (MIT) | O, X | 1 | none |
| 6 | Convenience | `flow_unit_convert<T: Float>(value, from: FlowUnits, to: FlowUnits) -> Result<T, Error>` | Whole-file unit conversion is a PLAN.md cut; a single-value form saves work | PLAN.md; `flow_unit_factor` exists | O, P | 1 | none |
| 7 | Sibling | `pump_power<T: Float>(q, head, efficiency) -> Result<T, Error>` | Energy of a pump from a solved state (topic of the upstream hydraulics module) | EPANET manual topic (MIT; not read) | O, P | 1 | a read of the manual |
| 8 | Sibling | `valve_status` (PRV, PSV, FCV, TCV) inside the solve | PLAN.md cut "pumps and valves inside the solve"; reason (status logic needs a state machine in the solver) still holds | EPANET (MIT), WNTR (BSD); not read | P | 4 | owner decision; change to `gga_solve` |
| 9 | Sibling | check valve and pump shutoff inside `gga_solve` | PLAN.md cut; reason still holds; one-way lines need it | Todini and Pilati 1988 (paper, not read) | P | 3 | owner decision; research |
| 10 | Sibling | `tank_events` (steps when a tank fills or empties) | PLAN.md cut; `tank_fill_time` covers part; the rest needs a step splitter in `eps_run` | own method | P | 2 | owner decision |
| 11 | Sibling | `inp_read` sections: patterns, curves, pumps, valves, times | PLAN.md cut; the reason (format written from memory) holds until the manual is read | EPANET manual (MIT; not read). Real network files carry own data terms: owner check | P | 3 | manual read; owner check of data |
| 12 | Sibling | `eps_controls` simple time controls | PLAN.md cut "controls and rules"; reason holds | EPANET (MIT; not read) | P | 3 | owner decision |
| 13 | Adjacent | `chezy_loss<T: Float>(q, length, diameter, c) -> Result<[T;2], Error>` | Common alternative to Manning. Owner: this crate | textbook formula | O, X | 1 | none |
| 14 | Adjacent | `water_hammer_wave_speed<T: Float>(k, rho, d, e, t) -> Result<T, Error>` | Next topic after steady flow: transients. Owner: a transient-flow crate, not FLUID-5 | textbook; fluids 1.3.1 (MIT) | O, X | 1 | another crate |
| 15 | Adjacent | `sparse_ldlt_solve` | The dense solver is O(n^3); large networks need sparse storage. Owner: a linear-algebra crate | own method | P | 4 | new crate or a rule change on allocation |
| 16 | Adjacent | `water_quality_step` (first-order decay, node mixing) | PLAN.md cut "water quality". Owner: a water-quality crate | EPANET topic (MIT; not read) | P | 3 | another crate; research |

Reasons that still hold: 8, 9, 11, 12 (state logic and format knowledge). Reasons that no longer hold:
Colebrook-White and variable-area tanks (done).

## Drafts

Draft specs with `status: proposed` are in `docs/sverif/proposed/`: `hazen_williams_diameter.yaml` (2),
`darcy_flow_at_loss.yaml` (3), `flow_unit_convert.yaml` (6), `pump_power.yaml` (7) and
`relative_roughness.yaml` (5). Fixture values come from the generators in `tools/oracle`, never by hand.

## Ranked list (best use per size first)

1. Candidate 2, `hazen_williams_diameter.yaml`. Decide: the name of the inverse and its error rows.
2. Candidate 6, `flow_unit_convert.yaml`. Decide: the unit set (the one of `FlowUnits`) and the result for equal units.
3. Candidate 5, `relative_roughness.yaml`. Decide: the module (new or `darcy`); a row edits only its own files.
4. Candidate 3, `darcy_flow_at_loss.yaml`. Decide: root method, tolerance and a bracket without allocation.
5. Candidate 7, `pump_power.yaml`. Decide: the manual read first, and the unit of power (W).

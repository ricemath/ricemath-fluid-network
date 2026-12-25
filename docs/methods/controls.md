# Methods: controls

The module holds the control rules of a network solve. The rules are defined by the module documentation of this crate. No outside source and no derivation is written yet; each function is in the gap list.

## Controls::new

Checks the control data for a network with `links` links and keeps references to it. Elevations and fixed heads are in m and finite. It calculates nothing. It returns an error that names the bad field.

## Controls::apply_time

Applies each time control with a time `t` such that `previous < t <= time` (seconds), or `t <= time` for the first step (`previous` is `None`). Each such control writes its command to the link state. The result is true when a link changed. A step longer than the distance to `t` acts at the step start.

## Controls::apply_pressure

Applies the node controls (pressure and head) for the junction heads `heads` (m): each control compares the head of its node with its limit and writes its command to the link state. The result is true when a link changed. The caller solves again while it is true.

## Controls::apply_rules

Evaluates every rule on the states `links`, the junction heads `heads` (m) and the time `time` (s). A premise reads `links`, never `next`; the new states go to `next`. The result is true when a link changed.

## Controls::solve

Repeats up to `options.max_iterations` passes: set `pipes[k].open` from link `k`; solve with `gga_solve`; call `apply_pressure`; if no link changed, return the `Stats` of that solve. After the last pass with a change, the error is `NoConvergence`. The slice `links` must hold at least one state for each pipe.

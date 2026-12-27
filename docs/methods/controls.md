# Methods: controls

The module holds the control rules of a network solve. Each function here is a definition of the rule of this crate; the rules are written in each section. A state is a pair (open, setting). A comparison `Above` holds when value > limit, `Below` when value < limit (strict). A command `Open` or `Close` writes `open`; `Setting(v)` writes `setting`; a setting is >= 0. A pressure is the junction head minus its elevation; a node index at or above the junction count is a fixed head, which has a head but no pressure.

## Controls::new

Checks the control data for a network with `links` links and keeps references to it. Elevations and fixed heads are in m and finite. It calculates nothing. Definition of the checks: every simple and rule action names a link below `links` and a setting that is finite and >= 0; a pressure trigger or condition names a junction; a head trigger or condition names a junction or a fixed head (index junctions, then fixed); a time trigger is >= 0; limits are finite; a rule has at least one premise. The first bad field gives `InvalidInput` naming it (`simple` or `rules`).

## Controls::apply_time

Applies each time control with a time `t` such that `previous < t <= time` (seconds), or `t <= time` for the first step (`previous` is `None`). Each such control writes its command to the link state. The result is true when a link changed. Pressure and head controls never act here. For each link in index order, all active controls of that link write in list order, so the last one wins; the state is compared with the state before. With `previous` = `None` every time control with t <= time acts.

## Controls::apply_pressure

Applies the node controls (pressure and head) for the junction heads `heads` (m): each control compares the head of its node with its limit and writes its command to the link state. The result is true when a link changed. A pressure control compares the head minus the node elevation; a head control compares the junction head, or the fixed head of a fixed node. Time controls never act here. A control whose node has no value does not act. The writing order is as in `apply_time`.

## Controls::apply_rules

Evaluates every rule on the states `links`, the junction heads `heads` (m) and the time `time` (s). A premise reads `links`, never `next`; `next` starts as a copy of `links`. Premises combine so that OR binds tighter than AND: a group is a run of premises joined by OR, and the groups are joined by AND (a premise joined by AND starts a new group). The THEN actions are chosen when the whole expression holds, otherwise the ELSE actions. An action is skipped when another rule of a higher priority (or the same priority and an earlier position) chose an action on the same link of the same kind (a setting against a setting, a status against a status). A premise on a missing link or node is false. The result is true when `next` differs from `links`.

## Controls::solve

Repeats up to `options.max_iterations` passes (at least one is needed to return): set `pipes[k].open` from link `k`; solve with `gga_solve`; call `apply_pressure`; if no link changed, return the `Stats` of that solve. After the last pass with a change, the error is `NoConvergence`. The slice `links` must hold at least one state for each pipe.

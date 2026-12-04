21 mutants were not caught before this row; 1 is killed by this row; 20 are listed as equivalent.

Locations are by function and operator; lines may have moved. The tools `cargo` and
`cargo mutants` were not on the machine that wrote this file, so the mutation sweep and the
tests were not run here.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/darcy.rs `colebrook_friction_factor`, start value | `/` to `*` | Newton iterates to the same root of the same equation; only the start value and the step count differ, and the result is bound by the same step limit. |
| src/darcy.rs `colebrook_friction_factor`, Newton step denominator | `/` to `*` | The term `a*B/w` only scales the step; the loop stops on the step limit at the same root. |
| src/darcy.rs `colebrook_friction_factor`, final check, first `\|\|` | `\|\|` to `&&` | For a valid input `w = A + B*y` stays positive and `y` stays positive, so only `!done` can fire and Newton does not exhaust 30 steps. |
| src/darcy.rs `colebrook_friction_factor`, final check, second `\|\|` | `\|\|` to `&&` | Same code fact: `w <= 0` and `y <= 0` cannot hold for valid input after a converged loop. |
| src/darcy.rs `churchill_friction_factor`, `a` | `/` to `*` | `a` takes the absolute value of `2.457 ln(1/w)`; `ln(w)` has the same absolute value, up to the rounding of `1/w`. |
| src/darcy.rs `churchill_friction_factor`, `a > b` | `>` to `>=` | At `a == b` the pair `(m, s)` is `(a, b)` or `(b, a)`, the same two equal values. |
| src/darcy.rs `churchill_friction_factor`, `u > v` | `>` to `>=` | At `u == v` the pair `(h, l)` is the same two equal values in either order. |
| src/gga.rs `assemble`, `s < n` (line 100) | `<` to `<=` | At `s == n` the offsets `n*n+n` and `n` are outside their slices, and `add` ignores them. |
| src/gga.rs `assemble`, `e < n` (line 104) | `<` to `<=` | At `e == n` the offsets are outside their slices, and `add` ignores them. |
| src/gga.rs `assemble`, line 111 `&&` | `&&` to `\|\|` | The added case is two fixed nodes; its update index `e >= n` is outside `f`, and `add` ignores it. |
| src/gga.rs `assemble`, line 111 `e < n` | `<` to `<=` | The added case `e == n` updates `f` at `e`, outside its slice, which `add` ignores. |
| src/gga.rs `assemble`, line 113 `&&` | `&&` to `\|\|` | The added case is two fixed nodes; its update index `s >= n` is outside `f`, and `add` ignores it. |
| src/gga.rs `assemble`, line 113 `s < n` | `<` to `<=` | The added case `s == n` updates `f` at `s`, outside its slice, which `add` ignores. |
| src/gga.rs `slopes`, line 138 | `>` to `>=` | Assigning an equal largest value leaves the value unchanged. |
| src/gga.rs `slopes`, line 144 | `>` to `>=` | At equality both branches give the same positive `MIN_POSITIVE`. |
| src/gga.rs `slopes`, line 151 | `>` to `>=` | At equality the slope and the floor are the same value. |
| src/gga.rs `gga_solve`, line 242 | `>` to `>=` | At equality both denominators are the same positive `MIN_POSITIVE`. |
| src/law.rs `pipe_loss`, `minor_loss > 0` | `>` to `>=` | With `minor_loss` equal to 0 the added loss is `[0, 0]`, so the sum keeps the same bits. |
| src/tank.rs `tank_fill_time`, `inflow > 0` | `>` to `>=` | At zero inflow the time is a gap divided by 0, which is infinite or NaN for both end levels, so the answer is `NoValue` either way. |
| src/tank.rs `curve_tank_fill_time`, `inflow > 0` | `>` to `>=` | At zero inflow the time is a gap divided by 0, which is infinite or NaN for both end volumes, so the answer is `NoValue` either way. |

Killed: src/tank.rs `factor_at` (`<` to `<=`) by `factor_index_equal_to_count_selects_nothing`
in the `#[cfg(test)]` module of that file: at index 2 with two factors the mutant would
choose the last factor. Row 1 listed this mutant as equivalent through the reduced pattern
index; the direct test shows it is not.

The tests `tank_fill_time_zero_inflow_has_no_value`, `tank_fill_time_picks_end_by_inflow_sign`,
`curve_tank_fill_time_zero_inflow_has_no_value` and `curve_tank_fill_time_picks_end_by_inflow_sign`
in `tests/mutants_3_gga_darcy.rs` fix the zero-inflow boundary and the end choice.

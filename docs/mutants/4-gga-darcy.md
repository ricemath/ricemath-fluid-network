Not caught before this row: 20; killed by this row: 2; listed as equivalent: 18.

# Mutants row 4: gga, darcy, tank, law

`cargo mutants` could not be started in this run, so each mutant was found by its
function and operator and checked by hand: the change was made, the tests were run,
and the change was undone. Line numbers are those of the mutation report.

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/darcy.rs:265 `colebrook_friction_factor` | `a * b_coef / w` to `a * b_coef * w` | `tests/mutants_4_gga_darcy.rs` `colebrook_newton_lands_within_three_ulps_of_exact` (the mutant ends 4 ulps from the exact fixture value `o`, the real code at most 3) |
| src/law.rs:121 `pipe_loss` | `minor_loss > 0` to `>= 0` | `tests/mutants_4_gga_darcy.rs` `zero_minor_loss_adds_no_term_at_large_velocity` (the mutant adds `0 * inf`, a NaN, and returns `NoValue`) |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/darcy.rs:257 `colebrook_friction_factor` | `1 / f0.sqrt()` to `1 * f0.sqrt()` | The start value only changes the Newton path, and Newton still reaches the same fixed point within its stop test `|step| <= 8 eps |y|`; the fixture rows move by at most one ulp toward the exact value. |
| src/darcy.rs:273 `colebrook_friction_factor` | first `\|\|` to `&&` | `done` is false only after the 30-step loop or after a break on `w <= 0`; the break keeps `y`, so `w <= 0` is still true, and no valid input was found that runs 30 steps without converging. |
| src/darcy.rs:273 `colebrook_friction_factor` | second `\|\|` to `&&` | At a converged `y`, `y = -a ln(w)` with `w <= rel/3.7 + b y < 1` for valid input, so `y > 0` and `w > 0` and the joined condition is false in both forms. |
| src/darcy.rs:300 `churchill_friction_factor` | `(1 / w).ln()` to `(1 * w).ln()` | The result is taken with `.abs()`, and `ln(w)` is `-ln(1/w)` up to the rounding of `1/w`; no fixture row changes in any bit. |
| src/darcy.rs:302 `churchill_friction_factor` | `a > b` to `a >= b` | When `a == b` both branches give `(m, s) = (a, a)`. |
| src/darcy.rs:306 `churchill_friction_factor` | `u > v` to `u >= v` | When `u == v` both branches give `(h, l) = (u, u)`. |
| src/gga.rs:100 `assemble` | `s < n` to `s <= n` | For `s == n` the indices `s*n+s` and `s` are past the ends of `a` (length `n*n`) and `f` (length `n`), and `add` ignores an index out of range. |
| src/gga.rs:104 `assemble` | `e < n` to `e <= n` | For `e == n` the indices `e*n+e` and `e` are out of range, and `add` ignores them. |
| src/gga.rs:111 `assemble` | `&&` to `\|\|` | The branch is reached only when one end is fixed; the extra case it takes (both ends fixed, `e >= n`) calls `add(f, e, ...)` with `e` out of range, which does nothing. |
| src/gga.rs:111 `assemble` | `e < n` to `e <= n` | The extra case `e == n` calls `add(f, e, ...)` with `e` out of range, which does nothing. |
| src/gga.rs:113 `assemble` | `&&` to `\|\|` | The branch is reached only with `e >= n`; the extra case (`s >= n`) calls `add(f, s, ...)` with `s` out of range, which does nothing. |
| src/gga.rs:113 `assemble` | `s < n` to `s <= n` | The extra case `s == n` calls `add(f, s, ...)` with `s` out of range, which does nothing. |
| src/gga.rs:138 `slopes` | `g > largest` to `>=` | When `g == largest` the assignment stores the same value (for `-0.0` the floor is `-0.0`, below `MIN_POSITIVE`, so the floor is `MIN_POSITIVE` in both forms). |
| src/gga.rs:144 `slopes` | `floor > MIN_POSITIVE` to `>=` | When `floor == MIN_POSITIVE` both branches give the same value. |
| src/gga.rs:151 `slopes` | `*slope > floor` to `>=` | When `*slope == floor` both branches give the same divisor. |
| src/gga.rs:242 `gga_solve` | `qsum > MIN_POSITIVE` to `>=` | When `qsum == MIN_POSITIVE` both branches give the same divisor. |
| src/tank.rs:369 `tank_fill_time` | `inflow > 0` to `>= 0` | The extra case `inflow == 0` divides by `|inflow| = 0`, so both choices of `end` give an infinite or NaN time and the same `NoValue` error. |
| src/tank.rs:398 `curve_tank_fill_time` | `inflow > 0` to `>= 0` | The extra case `inflow == 0` divides by zero, so both choices of `end` give the same `NoValue` error. |

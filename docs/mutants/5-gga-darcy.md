Mutants not caught before this row: 17; killed by this row: 1; listed as equivalent: 16.

# Mutants row 5: `src/gga.rs`, `src/darcy.rs`, `src/tank.rs`

The tests of this row are in `tests/mutants_5_gga_darcy.rs`.
`colebrook_f32_roughest_lower_limit_row_is_correctly_rounded` kills
`src/darcy.rs:257` (`/` to `*`). With the start `sqrt(f0)`, the f32 factor at
Re = 4000 and the roughest fixture row ends 2 ulps from the exact value `o`. The
real code gives the correctly rounded value. The tank tests pin the zero-inflow
and direction behaviour of the two fill-time functions.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/darcy.rs:273` col 14 (`colebrook_friction_factor`) | `\|\|` to `&&` | It differs only when the loop ends with `done == false` and `w > 0`. From the Swamee-Jain start, Newton on this convex residual meets the `8 * EPSILON` step test long before 30 steps, so this end state does not occur. |
| `src/darcy.rs:273` col 79 (`colebrook_friction_factor`) | `\|\|` to `&&` | After convergence `y = -a ln(w)` with `0 < w = rel/3.7 + 2.51 y/Re < 1` for checked inputs, so `y <= 0` never holds and adds nothing to the `w` test. |
| `src/darcy.rs:300` (`churchill_friction_factor`) | `/` to `*` | `.abs()` is applied to the logarithm and `abs(ln(w)) = abs(ln(1/w))` exactly; only the rounding of `1/w` changes (f32 at Re = 1e4: real and mutant lie about 4 ulps on opposite sides of `o`), so no exact reference prefers either. |
| `src/darcy.rs:302` (`churchill_friction_factor`) | `>` to `>=` | When `a == b` both branches give `(m, s) = (a, a)`. |
| `src/gga.rs:100` (`assemble`) | `<` to `<=` | For `s == n` every write goes through `add`, which ignores an index past the slice (`a` has length `n * n`, `f` has length `n`). |
| `src/gga.rs:104` (`assemble`) | `<` to `<=` | For `e == n` the same out-of-range `add` calls write nothing. |
| `src/gga.rs:111` col 26 (`assemble`) | `&&` to `\|\|` | The branch is reached only when `s < n && e < n` is false, so the only added case has both ends fixed, and its `add(f, e, ..)` with `e >= n` writes nothing. |
| `src/gga.rs:111` col 31 (`assemble`) | `<` to `<=` | The added case `e == n` with `s >= n` calls `add(f, e, ..)` at index `n`, which writes nothing. |
| `src/gga.rs:113` col 26 (`assemble`) | `&&` to `\|\|` | Like line 111: the only added case has both ends fixed, and `add(f, s, ..)` with `s >= n` writes nothing. |
| `src/gga.rs:113` col 31 (`assemble`) | `<` to `<=` | The added case `s == n` with `e >= n` calls `add(f, s, ..)` at index `n`, which writes nothing. |
| `src/gga.rs:138` (`slopes`) | `>` to `>=` | When `g == largest` the assignment stores the same value. |
| `src/gga.rs:144` (`slopes`) | `>` to `>=` | When `floor == MIN_POSITIVE` both branches give the same value. |
| `src/gga.rs:151` (`slopes`) | `>` to `>=` | When `*slope == floor` both branches give the same divisor. |
| `src/gga.rs:242` (`gga_solve`) | `>` to `>=` | When `qsum == MIN_POSITIVE` both branches give the same divisor. |
| `src/tank.rs:369` (`tank_fill_time`) | `>` to `>=` | The branches differ only for zero inflow, where `gap * area / 0` is infinite or NaN and `values` returns `NoValue` for both endpoints. |
| `src/tank.rs:398` (`curve_tank_fill_time`) | `>` to `>=` | The branches differ only for zero inflow, where `gap / 0` is infinite or NaN and `values` returns `NoValue` for both endpoints. |

## Timeout mutant

| Location | Mutation | Loop limit |
|---|---|---|
| `src/darcy.rs:306` (`churchill_friction_factor`) | `>` to `>=` | The function has no loop. When `u == v` both branches give `(h, l) = (u, u)`, so the mutant is equivalent and no loop can run without a limit. |

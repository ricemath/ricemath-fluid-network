Mutants not caught before this row: 17; killed by this row: 0; listed as equivalent: 17.

# Mutants row 6: `src/gga.rs`, `src/darcy.rs`, `src/tank.rs`

All 17 mutants are equivalent: no test can tell them apart from the real code.
The tests in `tests/mutants_6_gga_darcy.rs` pin the Colebrook fact that two of the
reasons below use. Over Re from 4000 to the largest finite value, in f32 and f64, and
with roughness from 0 to 1, the factor is always `Ok`, so the end state `done == false`
does not occur.

For `src/darcy.rs:300`, each `churchill_friction_factor` row of
`tests/data/friction_explicit.tsv` and `tests/data/friction_explicit_f32.tsv` was run
with the mutant applied by hand. Only one row changes: f32, Re = 1e4, roughness 0.
There the real result is 4 ulps above the exact value `o` and the mutant is 4 ulps below it.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/darcy.rs:273` col 14 (`colebrook_friction_factor`) | `\|\|` to `&&` | It differs only when the loop ends with `done == false` and `w > 0`, and Newton meets the `8 * EPSILON` step test within 30 steps for every checked input (see the tests of this row). |
| `src/darcy.rs:273` col 79 (`colebrook_friction_factor`) | `\|\|` to `&&` | After convergence `y = -a ln(w)` with `0 < w = rel/3.7 + 2.51 y/Re < 1` for checked inputs, so `y <= 0` never holds and adds nothing to the `w` test. |
| `src/darcy.rs:300` (`churchill_friction_factor`) | `/` to `*` | `.abs()` is applied to the logarithm and `abs(ln(w)) = abs(ln(1/w))` exactly, so only the rounding of `1/w` changes, and on the one fixture row where it shows, the real and mutant results are the same distance from `o`. |
| `src/darcy.rs:302` (`churchill_friction_factor`) | `>` to `>=` | When `a == b` both branches give `(m, s) = (a, a)`. |
| `src/darcy.rs:306` (`churchill_friction_factor`) | `>` to `>=` | When `u == v` both branches give `(h, l) = (u, u)`. |
| `src/gga.rs:100` (`assemble`) | `<` to `<=` | For `s == n` every write goes through `add`, which ignores an index past the slice (`gga_solve` gives `a` length `n * n` and `f` length `n`). |
| `src/gga.rs:104` (`assemble`) | `<` to `<=` | For `e == n` the same out-of-range `add` calls write nothing. |
| `src/gga.rs:111` col 26 (`assemble`) | `&&` to `\|\|` | The branch is reached only when `s < n && e < n` is false, so the only added case has both ends fixed, and its `add(f, e, ..)` with `e >= n` writes nothing. |
| `src/gga.rs:111` col 31 (`assemble`) | `<` to `<=` | The added case `e == n` with `s >= n` calls `add(f, e, ..)` at index `n`, which writes nothing. |
| `src/gga.rs:113` col 26 (`assemble`) | `&&` to `\|\|` | Like line 111, the only added case has both ends fixed, and `add(f, s, ..)` with `s >= n` writes nothing. |
| `src/gga.rs:113` col 31 (`assemble`) | `<` to `<=` | The added case `s == n` with `e >= n` calls `add(f, s, ..)` at index `n`, which writes nothing. |
| `src/gga.rs:138` (`slopes`) | `>` to `>=` | When `g == largest` the assignment stores the same value. |
| `src/gga.rs:144` (`slopes`) | `>` to `>=` | When `floor == MIN_POSITIVE` both branches give the same value. |
| `src/gga.rs:151` (`slopes`) | `>` to `>=` | When `*slope == floor` both branches give the same divisor. |
| `src/gga.rs:242` (`gga_solve`) | `>` to `>=` | When `qsum == MIN_POSITIVE` both branches give the same divisor. |
| `src/tank.rs:369` (`tank_fill_time`) | `>` to `>=` | The branches differ only for zero inflow, where `gap * area / 0` is infinite or NaN and `values` returns `NoValue` for both endpoints. |
| `src/tank.rs:398` (`curve_tank_fill_time`) | `>` to `>=` | The branches differ only for zero inflow, where `gap / 0` is infinite or NaN and `values` returns `NoValue` for both endpoints. |

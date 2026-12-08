Mutants not caught before this row: 17; killed by this row: 3; listed as equivalent: 14.

# Mutants row 7: `src/gga.rs`, `src/darcy.rs`, `src/tank.rs`

The 17 mutants are the list of the row. The three killed ones were each applied by hand,
and the named test failed. The full `cargo mutants` run was not done for this row.

## Killed mutants

| Location | Mutation | Test |
|---|---|---|
| `src/darcy.rs:300` (`churchill_friction_factor`) | `/` to `*` | `churchill_f32_stays_close_to_the_f64_value` in `tests/mutants_7_gga_darcy.rs` |
| `src/gga.rs:100` (`assemble`) | `<` to `<=` | `fixed_node_adds_nothing_past_the_matrix` in `src/gga.rs` |
| `src/gga.rs:104` (`assemble`) | `<` to `<=` | `fixed_node_adds_nothing_past_the_matrix` in `src/gga.rs` |

The `darcy.rs:300` test pins the rounding at three inputs. It does not show that the
quotient is more accurate at every input: at some other inputs the product is closer.
The two `gga.rs` mutants change nothing in `gga_solve`, which gives the matrix exactly
`n * n` values; the test calls `assemble` with a longer slice.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/darcy.rs:273` col 14 (`colebrook_friction_factor`) | `\|\|` to `&&` | It needs a loop that ends with `done == false`, which no input sampled by `tests/mutants_6_gga_darcy.rs` gives (sampled, not proved). |
| `src/darcy.rs:273` col 79 (`colebrook_friction_factor`) | `\|\|` to `&&` | After convergence `y = -a ln(w)` is positive with `0 < w < 1`, so neither of the two joined conditions is true for checked inputs. |
| `src/darcy.rs:302` (`churchill_friction_factor`) | `>` to `>=` | When `a == b` both branches give `(m, s) = (a, a)`. |
| `src/darcy.rs:306` (`churchill_friction_factor`) | `>` to `>=` | When `u == v` both branches give `(h, l) = (u, u)`. |
| `src/gga.rs:111` col 26 (`assemble`) | `&&` to `\|\|` | The only added case has both ends fixed, and `add(f, e, ..)` with `e >= n = f.len()` writes nothing. |
| `src/gga.rs:111` col 31 (`assemble`) | `<` to `<=` | The added case `e == n` calls `add(f, e, ..)` at index `f.len()`, which writes nothing. |
| `src/gga.rs:113` col 26 (`assemble`) | `&&` to `\|\|` | The only added case has both ends fixed, and `add(f, s, ..)` with `s >= n = f.len()` writes nothing. |
| `src/gga.rs:113` col 31 (`assemble`) | `<` to `<=` | The added case `s == n` calls `add(f, s, ..)` at index `f.len()`, which writes nothing. |
| `src/gga.rs:138` (`slopes`) | `>` to `>=` | When `g == largest` the new value gives the same `floor` (a signed zero also ends at `MIN_POSITIVE`). |
| `src/gga.rs:144` (`slopes`) | `>` to `>=` | When `floor == MIN_POSITIVE` both branches give the same value. |
| `src/gga.rs:151` (`slopes`) | `>` to `>=` | When `*slope == floor` both branches give the same divisor. |
| `src/gga.rs:242` (`gga_solve`) | `>` to `>=` | When `qsum == MIN_POSITIVE` both branches give the same divisor. |
| `src/tank.rs:369` (`tank_fill_time`) | `>` to `>=` | The branches differ only for zero inflow, where the division by zero makes `values` return `NoValue` for both endpoints. |
| `src/tank.rs:398` (`curve_tank_fill_time`) | `>` to `>=` | The branches differ only for zero inflow, where the division by zero makes `values` return `NoValue` for both endpoints. |

Mutants not caught before this row: 14; killed by this row: 0; listed as equivalent: 12.

# Remaining gradient, Darcy and tank mutants

Two additional mutants remain unresolved; they are not included in the equivalent count.
Locations below refer to the production source, whose lines are unchanged by this row.

## Equivalent mutants

| Location | Mutation | Code fact that makes the result equal |
|---|---|---|
| `src/darcy.rs:302:23`, `churchill_friction_factor` | `>` to `>=` | At equality the positive `b = 37530 / re` and nonnegative `a` have identical bits, so swapping them gives the same pair. |
| `src/darcy.rs:306:23`, `churchill_friction_factor` | `>` to `>=` | At equality swapping `u` and `v` gives the same pair, and opposite signed zeros cannot occur because `u == 0` requires `re == 8`, where `v < 0`. |
| `src/gga.rs:111:26`, `assemble` | `&&` to `\|\|` | Junction-to-junction pipes enter the preceding branch, and the only added case has two fixed endpoints so checked `add(f, e, ...)` writes nothing. |
| `src/gga.rs:111:31`, `assemble` | `<` to `<=` | The added case has `e == f.len()`, so checked `add(f, e, ...)` writes nothing. |
| `src/gga.rs:113:26`, `assemble` | `&&` to `\|\|` | Earlier branches handle any junction endpoint, and the added two-fixed-endpoint case calls checked `add(f, s, ...)` outside the slice. |
| `src/gga.rs:113:31`, `assemble` | `<` to `<=` | The added case has `s == f.len()`, so checked `add(f, s, ...)` writes nothing. |
| `src/gga.rs:138:18`, `slopes` | `>` to `>=` | Equal finite derivatives have the same bits except signed zeros, and either zero sign is subsequently replaced by the positive `MIN_POSITIVE` floor. |
| `src/gga.rs:144:26`, `slopes` | `>` to `>=` | At equality both branches select the identical positive `MIN_POSITIVE` value. |
| `src/gga.rs:151:41`, `slopes` | `>` to `>=` | At equality both branches select the identical positive floor as the divisor. |
| `src/gga.rs:242:23`, `gga_solve` | `>` to `>=` | At equality both branches select the identical positive `MIN_POSITIVE` denominator. |
| `src/tank.rs:369:25`, `tank_fill_time` | `>` to `>=` | Only signed-zero inflow changes the endpoint and dividing the nonnegative gap by zero yields infinity or NaN, which `values` maps to the same complete `NoValue` error. |
| `src/tank.rs:398:25`, `curve_tank_fill_time` | `>` to `>=` | Only signed-zero inflow changes the endpoint and either resulting nonfinite quotient becomes the same complete `NoValue` error in `values`. |

## Unresolved mutants

| Location | Mutation | Evidence and missing argument |
|---|---|---|
| `src/darcy.rs:273:14`, `colebrook_friction_factor` | `\|\|` to `&&` | This changes the rejection when Newton exits without `done` but with positive `w` and `y`; sampled convergence does not prove that such an exit is unreachable for every accepted float. |
| `src/darcy.rs:273:79`, `colebrook_friction_factor` | `\|\|` to `&&` | Operator precedence preserves `!done` but changes rejection after convergence to require both nonpositive `w` and nonpositive `y`, so positivity of both final values needs a universal argument or a distinguishing input. |

The earlier report `docs/mutants/7-gga-darcy.md` includes these two in its equivalent
count, but its sampled convergence evidence is not a proof of equivalence.

## Boundary tests

`tests/mutants_8_gga_darcy.rs` checks signed-zero inflow at both endpoints and inside
the tank in both precisions, including the complete error; extreme Colebrook inputs
including subnormal roughness; and exact `MIN_POSITIVE` flow with three loss evaluations
and three solver iterations. The `remaining_mutation_tests` module in `src/gga.rs`
checks that two fixed endpoints contribute no junction equation, and checks signed-zero
slopes, an exact `MIN_POSITIVE` floor, and equality with that floor.

These tests support the code facts above; no listed mutant is claimed killed.

## Verification so far

- The five new tests pass with default features and without default features; each
  reports less than 0.1 seconds, and clippy and formatting checks pass.
- An initial full cargo-mutants 27.1.0 run found 504 mutations; it was interrupted
  after 13 caught and 8 unviable outcomes because its pace exceeded the session budget.
- A run restricted to the listed source locations, after adding the tests, was also
  interrupted: both Colebrook mutations, both Churchill comparisons, and
  `assemble` at `111:26` were MISSED; two additional, unlisted comparison mutations
  at `111:31` were caught; neither run reported a timeout before interruption.
- Neither interrupted run is a completed mutation audit; the full output is still
  needed before checking that every reported miss appears in this document.
- The first full gate attempt stopped at the existing Excel sandbox build test's
  ten-second subprocess timeout (`status == null`); that test then passed in
  isolation without edits, and a cached full-gate retry was started.
- The cached gate retry passed Rust, no_std, Go, C, Python, WebAssembly,
  and Perl checks, then was interrupted during MATLAB checks to preserve the
  session handoff; no complete `GATE GREEN` result was obtained.
- A completed cargo-mutants 27.1.0 run limited to `colebrook_friction_factor` tested 71
  mutants: 60 caught, 9 unviable, and 2 MISSED (`273:14` and `273:79`). They are the two
  unresolved entries above; no timeout was reported.
- `tools/gate.sh` completed with `GATE GREEN`.

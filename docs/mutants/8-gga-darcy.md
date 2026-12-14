Mutants not caught before this row: 14; killed by this row: 0; listed as equivalent: 12.

Two Colebrook convergence-guard survivors remain unproved; they are listed separately
rather than counted as equivalent on the strength of a finite input sweep.
Production code and generated fixtures are unchanged.

## Equivalent mutants

| Location | Mutation | Checkable reason |
|---|---|---|
| `src/darcy.rs:302` (`churchill_friction_factor`) | `>` to `>=` | Equality swaps two identical positive values in `(m, s)`, so every subsequent operation has the same operands. |
| `src/darcy.rs:306` (`churchill_friction_factor`) | `>` to `>=` | Equality swaps identical values in `(h, l)`, leaving the scaled sum unchanged. |
| `src/gga.rs:111:26` (`assemble`) | `&&` to `\|\|` | After the junction-to-junction branch, the only added case has both ends fixed and `add(f, e, ...)` writes nothing because `e >= f.len()`. |
| `src/gga.rs:111:31` (`assemble`) | `<` to `<=` | The added case has `e == f.len()`, where `add` writes nothing, and the skipped last branch also writes nothing because its `s` is fixed. |
| `src/gga.rs:113:26` (`assemble`) | `&&` to `\|\|` | Earlier branches consume all cases with a junction endpoint except junction-to-fixed, so the only added case has fixed `s` and `add(f, s, ...)` writes nothing. |
| `src/gga.rs:113:31` (`assemble`) | `<` to `<=` | The added case has `s == f.len()`, where `add` writes nothing. |
| `src/gga.rs:138` (`slopes`) | `>` to `>=` | Equal derivatives leave the same largest value, and a possible signed-zero difference is discarded when the positive minimum floor is chosen. |
| `src/gga.rs:144` (`slopes`) | `>` to `>=` | At equality both branches return the identical positive `MIN_POSITIVE`. |
| `src/gga.rs:151` (`slopes`) | `>` to `>=` | At equality both branches supply the identical positive divisor. |
| `src/gga.rs:242` (`gga_solve`) | `>` to `>=` | At equality both branches supply the identical positive `MIN_POSITIVE` denominator. |
| `src/tank.rs:369` (`tank_fill_time`) | `>` to `>=` | Only signed zero inflow changes the endpoint, and either zero or positive gap divided by zero gives the same complete `NoValue` error through `values`. |
| `src/tank.rs:398` (`curve_tank_fill_time`) | `>` to `>=` | Only signed zero inflow changes the endpoint, and either zero or positive gap divided by zero gives the same complete `NoValue` error through `values`. |

## Convergence guards: not established equivalent

| Location | Mutation | What remains to be shown |
|---|---|---|
| `src/darcy.rs:273:14` (`colebrook_friction_factor`) | `\|\|` to `&&` | A checked input that exhausts 30 iterations with positive finite `w` and `y` would distinguish this mutant, so sampled convergence alone does not prove equivalence. |
| `src/darcy.rs:273:79` (`colebrook_friction_factor`) | `\|\|` to `&&` | Left associativity makes this mutant `(!done || bad_w) && bad_y`, which can accept a positive unconverged iterate, so positivity at converged roots alone does not prove equivalence. |

The previous row's second Colebrook explanation assumed convergence before reasoning
about this guard; this row does not treat that assumption as a proof of termination.
No checked counterexample was found by the existing geometric sweeps, the new
100,000 deterministic exponent/mantissa samples per type, or the new subnormal
roughness and signed-zero boundaries. These are observations, not exhaustive proofs.

## Boundary tests

`tests/mutants_8_gga_darcy.rs` tests full zero-inflow errors at both endpoints and an
interior level, exact GGA flow bits with zero and minimum-normal flow sums, exact
iteration and loss-evaluation counts, and Colebrook input extremes. The GGA unit test
`equal_derivatives_and_floor_boundaries_preserve_bits` uses powers of two to test
equal maxima, a derivative exactly at its floor, and the floor exactly at the minimum
normal value. The existing assembly tests already cover both fixed-node orientations.
These tests support the equivalence reasoning; none is claimed to kill an equivalent
mutant or to prove general Newton termination.

## Validation

The std and no_std focused tests pass; the deterministic sample test took 0.51 seconds
in the initial focused run and 0.99 seconds during the loaded gate run. Clippy and
format checks pass.

With cargo-mutants 27.1.0, the location-filtered rerun completed 34 mutations in
13 minutes: the fourteen original mutants were MISSED and the twenty other
operator replacements at those locations were caught; there were no timeouts.
Every MISSED mutation is listed above. This confirms survivor status, not equivalence.

The full three-file run was stopped after 181 of 504 mutations because its measured
rate could not finish within the session limit: 159 caught, 22 unviable, no misses
or timeouts yet. Both runs used two jobs to obey the repository CPU limit.
The full current-head structured mutation report is still required.

The gate passed Rust, no_std, Go, C, Python wheel replay, and the 3196-row wasm
fixture replay, then encountered a read-only npm home cache. A retry redirects
caches under `target/` and uses system Git only for the read-only archive operation,
because the environment's Git wrapper corrupts binary archive output in a pipe.
The final gate result is pending.

Mutants not caught before this row: 14; killed by this row: 0; listed as equivalent: 13.

One Colebrook convergence-guard survivor remains unproved; it is listed separately
rather than counted as equivalent on the strength of a finite input sweep.
Production code and generated fixtures are unchanged.

## Equivalent mutants

| Location | Mutation | Checkable reason |
|---|---|---|
| `src/darcy.rs:273:79` (`colebrook_friction_factor`) | `\|\|` to `&&` | The generated replacement parses as `!done \|\| (bad_w && bad_y)`, so unfinished iterations still return the same error and positive Newton iterates make both remaining checks false after convergence. |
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

## Convergence guard: not established equivalent

| Location | Mutation | What remains to be shown |
|---|---|---|
| `src/darcy.rs:273:14` (`colebrook_friction_factor`) | `\|\|` to `&&` | A checked input that exhausts 30 iterations with positive finite `w` and `y` would distinguish this mutant, so sampled convergence alone does not prove equivalence. |

The generated diff was checked with `cargo mutants --list --diff`: replacing the
second `||` does not group the two original left operands together, because `&&`
binds more tightly. Its `!done` rejection is preserved. Only the first replacement
needs a general termination argument.

Positivity does not require termination: writing the Newton update as
`a * (B*y/w - ln(w)) / (1 + a*B/w)` shows it remains positive for `0 < w < 1`.
A loose invariant for both types is `0.18 < y < 620` and `0 < w < 0.661`:
the initial Swamee-Jain estimate lies within these bounds; for `y < 1` the
residual is negative so Newton increases `y`; for `y >= 1` the update exceeds
`-a*ln(0.661)/(1+a) > 0.19`. The upper update is below `a*(1-ln(B*0.18)) < 620`
even at the smallest `B = 2.51/MAX`. These bounds have ample rounding margin in
both float types and keep the logarithm and the next iterate finite and positive.
They justify the second guard's equivalence without assuming the loop terminates.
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

The gate passed every step through XLL cross-build, clang-tidy and cppcheck,
including Rust, no_std, Go, C, Python wheel replay, 3196 wasm fixture rows,
4404 Perl checks, MATLAB/Octave and Excel tests. It then exited 1 at the XLL
Wine harness: `wineserver` cannot create its socket directory under the read-only
runtime directory. Setting or clearing `XDG_RUNTIME_DIR` did not redirect Wine.
The gate did not print `GATE GREEN`.

Earlier environment failures were addressed by redirecting Go/staticcheck/npm
caches under `target/` and using system Git only for read-only archives, because
the environment's Git wrapper corrupts binary archive output in a pipe.
No gate script, production implementation, dependency or fixture was changed.
The GGA production prefix was also compared with the parent of its test-module
edit and verified unchanged.

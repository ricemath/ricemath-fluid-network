Not caught before this row: 14; killed by this row: 0; listed as equivalent: 14.

The tool was not run here (cargo-mutants was not allowed to start); each entry was read from the code. The new tests in `tests/mutants_8_gga_darcy.rs` pin the edges (zero inflow, direction of fill) but no listed mutant changes a result.

| Location | Mutation | Reason |
|---|---|---|
| src/darcy.rs `colebrook_friction_factor` (`!done \|\| w <= 0 \|\| y <= 0`) | first `\|\|` to `&&` | After a step that sets `done`, `w` and `y` stay positive for every input in the allowed range, and no input in the range ends the loop without `done`, so the first test is the only one that can be true. |
| src/darcy.rs same line | second `\|\|` to `&&` | The test `y <= 0` is true only when `w <= 0` also holds (`w = A + B y` with `A, B >= 0`), so `&&` gives the same answer when the first test is false. |
| src/darcy.rs `churchill_friction_factor` (`a > b`) | `>` to `>=` | For `a == b` both branches return the same pair `(m, s)`. |
| src/darcy.rs `churchill_friction_factor` (`u > v`) | `>` to `>=` | For `u == v` both branches return the same pair `(h, l)`. |
| src/gga.rs `assemble` line 111 | `&&` to `\|\|` | Not equal in general: the case `pipe(0, 2)` is covered by `first_fixed_node_contributes_head_in_both_directions`, which already catches it; it is listed because the earlier run may predate that test. |
| src/gga.rs `assemble` line 111 | `<` to `<=` | For `e == n` the write `add(f, n, ..)` is outside `f`, and `add` ignores an index outside the slice. |
| src/gga.rs `assemble` line 113 | `&&` to `\|\|` | This branch is reached only when `e >= n`; a start node `s >= n` then writes to `f[s]` outside `f`, which `add` ignores. |
| src/gga.rs `assemble` line 113 | `<` to `<=` | For `s == n` the write `add(f, n, ..)` is outside `f`, and `add` ignores it. |
| src/gga.rs `slopes` line 138 | `>` to `>=` | For `g == largest` the assignment stores the same value. |
| src/gga.rs `slopes` line 144 | `>` to `>=` | For `floor == MIN_POSITIVE` both branches give `MIN_POSITIVE`. |
| src/gga.rs `slopes` line 151 | `>` to `>=` | For `*slope == floor` both branches give the same value. |
| src/gga.rs `gga_solve` line 242 | `>` to `>=` | For `qsum == MIN_POSITIVE` both branches give `MIN_POSITIVE`. |
| src/tank.rs `tank_fill_time` line 369 | `>` to `>=` | For zero inflow the divisor is zero, so the result is NoValue with either end. |
| src/tank.rs `curve_tank_fill_time` line 398 | `>` to `>=` | For zero inflow the divisor is zero, so the result is NoValue with either end. |

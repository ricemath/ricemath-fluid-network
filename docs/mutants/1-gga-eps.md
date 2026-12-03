40 mutants were not caught before this row; 29 are killed by this row; 11 are equivalent.

Locations refer to the production source lines in the work packet. Each mutation below
has the same observable behavior for validated inputs and the solver's sized slices.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/gga.rs:100:14` | `<` to `<=` | At `s == n`, both the diagonal offset `n*n+n` and RHS offset `n` exceed their slices, and `add` ignores them. |
| `src/gga.rs:104:14` | `<` to `<=` | At `e == n`, both the diagonal offset `n*n+n` and RHS offset `n` exceed their slices, and `add` ignores them. |
| `src/gga.rs:111:26` | `&&` to `||` | After excluding two junctions, the added case has two fixed nodes, so the attempted RHS update at `e >= n` is ignored. |
| `src/gga.rs:111:31` | `<` to `<=` | The added case `e == n` attempts an RHS update outside its slice and cannot suppress a valid junction update. |
| `src/gga.rs:113:26` | `&&` to `||` | Earlier branches handle all junction pairs and fixed-to-junction pipes, leaving only fixed pairs as added cases with an ignored RHS update. |
| `src/gga.rs:113:31` | `<` to `<=` | The added case `s == n` attempts an RHS update outside its slice. |
| `src/gga.rs:138:18` | `>` to `>=` | Assigning an equal largest derivative leaves its numeric value unchanged, and either sign of zero selects the same positive floor. |
| `src/gga.rs:144:26` | `>` to `>=` | At equality both branches return the same positive `MIN_POSITIVE` value. |
| `src/gga.rs:151:41` | `>` to `>=` | At equality the derivative and its positive floor are the same value. |
| `src/gga.rs:242:23` | `>` to `>=` | At equality either denominator is the same positive `MIN_POSITIVE` value. |
| `src/tank.rs:76:36` | `<` to `<=` | For the reduced integral pattern index, a provisional selection at `left == 1` is overwritten by the next factor at `left == 0`. |

The regression tests exercise early EPS validation, both orientations at the first fixed
node, derivative flooring, convergence evaluations and exact tolerance equality, the
original-diagonal pivot threshold, repeated pump coordinates, and signed-zero clamps.
The private laminar derivative is checked directly because the public laminar loss path
uses its own derivative expression. Expected values come from exact arithmetic.

Validation results will be recorded after the mutation sweep and gate finish.

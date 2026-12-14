I will inspect the Ada crate and repository gate before changing the implementation.
I will reduce the Ada implementation to the requested line and file budgets.
I will preserve error text, public types, both float instances, and the AUnit checks.
I will run focused checks and the declared gate, and record unavailable tools.
Compacted shared constant assertions and error formatting; first compile exposed expression-function aspect placement, now corrected.
The strict build rejected missing helper declarations and constant-comparison warnings; added helper specifications and shared error assertions. Rebuilding before trusting any AUnit output.
Three AUnit tests pass after a fresh strict build; seven gate path checks passed. Removed the embedded mock harness to meet the size budget; gate steps still enforce source-tree cleanliness.
Shared the float-constant checks using explicit Rust binary widths and exponents; retained both pi values and all error variants, including zero and large indices.

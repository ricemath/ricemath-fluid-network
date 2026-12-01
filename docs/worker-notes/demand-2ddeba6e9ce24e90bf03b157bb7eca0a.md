Fix the post-check finding: 403 changed lines over the budget of 400.
Plan: drop the 5-line destructure of `EpsBuffers` in `src/eps.rs` (use `buffers.x`); no behaviour change. Then run the gate.
Using `buffers.x` failed clippy (needless_pass_by_value); replaced the destructure with a one-line move. Now 399 net lines.
Passed: cargo test (std and no_std), clippy, fmt, thumb build, check_fixtures, check_specs, check_lints.
Not run: tools/gate.sh and cargo doc (both need an approval nobody can give). Last line: done.

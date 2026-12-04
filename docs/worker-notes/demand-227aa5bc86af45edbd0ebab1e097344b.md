Implement the eight MATLAB slice, buffer, and callback wrappers within the named paths.
Read the plan and binding contracts, then write shape and callback tests before implementation.
Use generated wrappers and guarded callbacks; verify generator checks and the project gate.
The tests fail on the base due to missing wrappers; added generated typed slice adapters and a callback guard, and started the focused Octave build.
The base also skips inp_counts, inp_read and eps_run, outside the eight-function scope; their visibility in --list-skipped remains an acceptance conflict.
Focused tests confirmed valid bindings and preserved callback identifiers; corrected the empty-pattern test to follow Rust rejection and refactored generator lint complexity.
All three focused Octave blocks now pass; started the full gate and the strict C lint tools, and verified test expectations with a separate native Rust invocation.
Strict C checks found redundant generated casts and gateway dispatch complexity; fixed both. The separate Rust probe initially lacked dependency search paths; repairing its invocation before claiming the bit check.
The native Rust probe now confirms all expected values and stats. Added f32 solver coverage and malformed shape tests; the first gate encountered transient ruff findings during edits, so the final stable tree will be rerun.
Focused Octave suite passed in 0.12 seconds; strict generated C checks pass. Added numeric-field validation before struct conversion to prevent character or complex network fields from being accepted.
Final review confirms only named implementation paths plus the required notes changed from the starting checkout; generated files match. Recorded the eight-versus-eleven acceptance conflict in NEEDS_OWNER.json for an owner decision.
The gate reached Go lint, then stopped because staticcheck's default cache is read-only; rerunning with XDG_CACHE_HOME inside target fixes the environment without changing the gate.

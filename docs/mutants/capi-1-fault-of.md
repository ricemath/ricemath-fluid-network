Previously uncaught: 3; killed by this row: 3; equivalent: 0.

The regression tests are in `capi/tests/mutants_1_fault_of.rs`; both scalar types
exercise exported functions and compare numerical results with the Rust core.
Locations below use the original source lines, which remain unchanged above the
test module.

| Location | Mutation | Observable distinction and proving tests |
|---|---|---|
| `capi/src/lib.rs:268`, `fault_of` | Delete `Error::NoValue { reason }` arm | `no_value_reason_f64` and `no_value_reason_f32` request pump gain at zero flow with exponent 0.5 and require the core error reason rather than the fallback `unknown error`, code 4, kind `no_value`, empty field, zero numeric fields and unchanged output bits. |
| `capi/src/lib.rs:549`, `part_three::law_of` | Delete law code 2 arm | `manning_and_open_boundaries_f64` and `manning_and_open_boundaries_f32` require code 2 to select Manning and return exactly the core output bits for negative, zero and positive flow. |
| `capi/src/lib.rs:553`, `part_three::pipe_of` | Replace first `!=` with `==` | The same boundary tests require both 0 and 1 to be valid open flags and reject -1 and 2 with code 513, kind `invalid_input`, the pipe field, exact reason, zero numeric fields and unchanged output bits. |

There are no equivalent mutants in the supplied survivor list.
The kind-name test also checks every defined numeric kind with and without
position bits; the pipe tests check a null pipe with exact code 518.

## Timeout

At `capi/src/lib.rs:279`, `text`, replacing `end -= 1` with `end /= 1` leaves
`end` unchanged. If truncation splits a UTF-8 code point, the condition remains
true forever. The mutated loop has no iteration limit. The original loop
decreases `end` until it reaches a character boundary, at latest zero.
No production code is changed by this row.

`text_exact_capacity_and_utf8_truncation` in the existing `#[cfg(test)]` module
checks empty and one-byte buffers, exact capacity, ASCII truncation and split
two-byte and three-byte code points against independent byte literals, including
the final nul. The existing UTF-8 test already exposes the timeout mutation;
cargo-mutants bounds the test process externally.

## Validation

Both runs used cargo-mutants 27.1.0 with the task's package, file, ordering,
four-job and output-directory options, offline.
Before the new tests: 63 mutants, 3 missed, 45 caught, 14 unviable and 1 timeout.
After the new tests: 63 mutants, zero missed, 48 caught, 14 unviable and 1 timeout.
Thus all three supplied survivors fail tests; the text mutation still times out.
All 25 C API tests pass, including the six new tests; the five new exported-call
tests complete together in less than one second.

The full gate passes workspace tests, no_std tests, clippy, C checks and the
WebAssembly replay, but stops before `GATE GREEN` on pre-existing Perl lint
violations. `perl/t/10-replay.t` has uninitialized `local` at line 12 and `die`
at lines 58 and 60; `perl/t/lib/Replay.pm` also has existing lint findings at
lines 19, 96 and 213. Neither file differs from the supplied baseline.
The rerun uses writable XDG and golangci-lint caches under `target/` because
the default staticcheck cache is read-only in this environment.
The remaining Perl tests were run separately: all six files and 4,353 assertions
pass against the rebuilt C library.

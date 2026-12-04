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

The supplied checkout already contains the five exported-call regression tests and
`text_exact_capacity_and_utf8_truncation`. This row retains their coverage, matches the core pipe open
flag to each C input, adds invalid law codes -1 and 3, and adds four-byte UTF-8
truncation and full-buffer zero-padding assertions in
`text_four_byte_boundaries_and_zero_padding`.

Both fresh runs used cargo-mutants 27.1.0 with the task's package, file,
ordering, four-job and output-directory options, offline. Each tested 63 mutants:
48 caught, 14 unviable, one timeout, zero missed. Thus all three supplied
survivors are already killed by the retained regression tests; the `text`
mutation still times out. No additional MISSED entries need equivalence reasons.
The final run after the test changes has the same counts.

All 27 C API tests pass (18 unit tests, six exported-call boundary tests, three
replay tests). Each test group finishes in less than one second. Workspace
clippy passes with warnings denied. `tools/gate.sh` exits zero and ends with
`GATE GREEN`: workspace and no_std tests, C checks, WebAssembly replay, Go,
Perl, MATLAB and Excel checks pass. Optional Excel packaging checks report
SKIPPED because their inputs are absent. The run uses writable XDG and
golangci-lint caches under `target/`.

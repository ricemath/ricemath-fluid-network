# MATLAB and Octave

The `ricemath.fluidnetwork` package calls the C library through one MEX gateway.
See the [MATLAB guide](../docs/matlab.md) for installation, numeric types, errors,
function calls and examples. Generated namespace wrappers live in `generated/`;
`tools/matlab/gen_mex.py` creates them from the C header.

The gateway excludes these functions for the technical reasons recorded in
[language coverage](../docs/language-coverage.md):

| C function | Gateway limitation |
| --- | --- |
| `eps_run` | No adapter for the nested model, work, scratch and result slices. |
| `eps_run_curve_euler` | No EPS adapter or adapter for the tank-curve count and point slices. |
| `eps_run_curve_trap` | No EPS adapter or adapter for the tank-curve count and point slices. |
| `inp_counts` | No output adapter for the four `size_t` counts in `RmInpCounts`. |
| `inp_read` | No adapter for input tables containing text ID slices, numeric records and scratch storage. |
| `inp_write` | No adapter for the ID tables and caller-owned UTF-8 output buffer. |
| `sparse_pcg_solve` | No adapter for CSR `size_t` indices and mutable solution and work buffers. |

These are limits of the current gateway adapters. MATLAB can represent records;
the adapters for other functions do not marshal these particular C layouts.
Use the C or Rust API for the excluded calls. The `single` forms are outside this
coverage task.

`tests/test_coverage.m` checks that the generator's skipped list equals the exact
MATLAB exclusions in the coverage table and that none remain in the gap list.
`tests/run_tests.m` discovers this test alongside the native replay tests.

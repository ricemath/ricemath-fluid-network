# X33: sparse solver, rounded Hazen-Williams, Colebrook-White in the solve

Name search of `src/`: no sparse solver, no rounded Hazen-Williams. `colebrook_friction_factor`
(`src/darcy.rs`) is already present, but `darcy_weisbach_loss` uses Swamee-Jain. No licence or
decision forbids the new items. Citations: `read: none`. Tests: `tests/x33_solver_laws.rs`.

- **PCG, built** (`src/sparse.rs`): `sparse_pcg_solve<T: Float>(row_ptr: &[usize], col: &[usize], val: &[T], b: &[T], x: &mut [T], work: &mut [T], stop_rule: PcgStop<T>) -> Result<usize, Error>`; `PcgStop<T> { tol, max_iter }`. CSR, SPD, Jacobi, `work` of `4 n`.
- **RHW, built** (`src/law_variants.rs`): `hazen_williams_loss_rhw<T: Float>(q, length, diameter, c: T) -> Result<[T; 2], Error>`.
- **CW, built** (`src/law_variants.rs`): `darcy_weisbach_loss_cw<T: Float>(q, length, diameter, roughness, viscosity: T) -> Result<[T; 2], Error>`; laminar below Re 2000, linear blend to 4000, Colebrook-White above.
- **Left out**: new `Law` variants in `pipe_loss` / `gga_solve` (edits `src/law.rs`, `src/gga.rs`: outside the one-file-set rule); sparse direct factorisation (needs allocation, which `src/` forbids).

- **C and wasm** (`capi/src/lib.rs` `part_seven`, `wasm/src/lib.rs`, `wasm/js/`): `rm_fluidnetwork_hazen_williams_loss_rhw`, `rm_fluidnetwork_darcy_weisbach_loss_cw` and `rm_fluidnetwork_sparse_pcg_solve` (each with an `_f32` form); wasm and JavaScript `hazenWilliamsLossRhw`, `darcyWeisbachLossCw`, `sparsePcgSolve` (values: iterations, then the solution). Tests: `capi/tests/x33_solver_laws.rs` and the Rust tests of `wasm/src/lib.rs`, which compare with the Rust results.

- **MATLAB, Excel and XLL**: MATLAB (`matlab/generated`, from `tools/matlab/gen_mex.py`) and Office.js (`excel/src/functions.ts`) bind `hazen_williams_loss_rhw` and `darcy_weisbach_loss_cw`; the XLL (`excel-xll/src/udf_list.h`) now registers both as `HAZEN_WILLIAMS_LOSS_RHW` and `DARCY_WEISBACH_LOSS_CW`, checked bit for bit against the C functions in `excel-xll/tests/harness.c`. `sparse_pcg_solve` has no MATLAB or Excel function (CSR array arguments); the tests record this as unbound.
- **Python** (`python/pyrmathfluidnetwork/_functions.py`, `_native.py`, `python/pyo3/src/lib.rs`): ctypes `hazen_williams_loss_rhw`, `darcy_weisbach_loss_cw` and `sparse_pcg_solve` (each with an `_f32` form; `sparse_pcg_solve` changes the lists `x` and `work` and returns the iterations); pyo3 binds `hazen_williams_loss_rhw` and `darcy_weisbach_loss_cw` only, `sparse_pcg_solve` stays in the ctypes layer. Tests: `python/pyo3/tests/pyo3_module.rs` (parity of the pyo3 module with the ctypes layer, and `sparse_pcg_solve_runs_through_ctypes`).

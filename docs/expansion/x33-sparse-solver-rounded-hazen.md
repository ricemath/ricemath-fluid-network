# X33: sparse solver, rounded Hazen-Williams, Colebrook-White in the solve

A name search of `src/` found no sparse solver and no rounded Hazen-Williams. `colebrook_friction_factor`
(`src/darcy.rs`) existed, but `darcy_weisbach_loss` uses Swamee-Jain. No licence or decision forbids the
new functions. Citations: `read: none`, locator `missing`. Tests: `tests/x33_solver_laws.rs`.

- **sparse solver, PCG**: built, `src/sparse.rs`.
  `sparse_pcg_solve<T: Float>(row_ptr: &[usize], col: &[usize], val: &[T], b: &[T], x: &mut [T], work: &mut [T], stop_rule: PcgStop<T>) -> Result<usize, Error>`,
  `PcgStop<T> { tol: T, max_iter: usize }`. CSR, symmetric positive definite, Jacobi, `work` of `4 n`.
- **rounded Hazen-Williams, RHW**: built, `src/law_variants.rs`.
  `hazen_williams_loss_rhw<T: Float>(q: T, length: T, diameter: T, c: T) -> Result<[T; 2], Error>`.
- **Colebrook-White loss, CW**: built, `src/law_variants.rs`.
  `darcy_weisbach_loss_cw<T: Float>(q: T, length: T, diameter: T, roughness: T, viscosity: T) -> Result<[T; 2], Error>`;
  laminar below Re 2000, linear blend to Re 4000, Colebrook-White above.
- **`colebrook_friction_factor`**: already present, `src/darcy.rs`.
- **New `Law` variants in `pipe_loss` / `gga_solve`**: left out; they need edits to `src/law.rs` and
  `src/gga.rs`, outside the one-file-set rule.
- **Sparse direct factorisation**: left out; it needs allocation, which `src/` does not allow.

# X33: sparse solver, rounded Hazen-Williams, Colebrook-White in the solve

A name search of `src/` found no sparse solver and no rounded Hazen-Williams function. `colebrook_friction_factor`
(`src/darcy.rs`) existed, but `darcy_weisbach_loss` (and so `pipe_loss`) uses Swamee-Jain, not Colebrook-White.
No licence or decision forbids the new functions. No source text of a solver was read; the citations are
`read: none`, locator `missing`. Tests: `tests/x33_solver_laws.rs` (reference values from the published
formulas computed in the test, and from the dense solver `ldlt_solve`).

## Functions

- **sparse solver, method PCG**: built, in `src/sparse.rs`.
  `sparse_pcg_solve<T: Float>(row_ptr: &[usize], col: &[usize], val: &[T], b: &[T], x: &mut [T], work: &mut [T], stop_rule: PcgStop<T>) -> Result<usize, Error>`
  with `PcgStop<T> { tol: T, max_iter: usize }`. CSR storage, symmetric positive definite, Jacobi
  preconditioner, `work` of at least `4 n` values, no allocation. Returns the iteration count.
- **rounded Hazen-Williams, method RHW**: built, in `src/law_variants.rs`.
  `hazen_williams_loss_rhw<T: Float>(q: T, length: T, diameter: T, c: T) -> Result<[T; 2], Error>`;
  `h = 10.67 L |q|^1.852 / (C^1.852 d^4.87)`. The exact form `hazen_williams_loss` is already present.
- **Colebrook-White law in the loss, method CW**: built, in `src/law_variants.rs`.
  `darcy_weisbach_loss_cw<T: Float>(q: T, length: T, diameter: T, roughness: T, viscosity: T) -> Result<[T; 2], Error>`;
  laminar below Re 2000, Hermite blend to Re 4000, Colebrook-White above.
- **friction factor, Colebrook-White**: already present, `colebrook_friction_factor` in `src/darcy.rs`.
- **Law variants in `Law` / `pipe_loss` / `gga_solve`**: left out. A new `Law` variant needs edits to
  `src/law.rs` and `src/gga.rs`, outside the one-file-set rule of AGENTS.md section 3. A later row can call
  the two loss functions above from there.
- **sparse direct factorisation (Cholesky with fill-reducing order)**: left out; it needs allocation or a
  symbolic phase, and the crate allows no allocation in `src/`.

//! The head loss law of a pipe network: Hazen-Williams, Darcy-Weisbach or Chezy-Manning, plus
//! the minor loss of the pipe, for one pipe at one flow.
//!
//! Status: planned. Row `PIPE-LAW` writes this module and its test file `tests/law.rs`, and
//! sets `status: implemented` in `spec/law.yaml`. Nothing else is in this file yet.
//!
//! Type and function to write (keep them exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! #[non_exhaustive]
//! pub enum Law<T> { HazenWilliams, DarcyWeisbach { viscosity: T }, ChezyManning }
//! pub fn pipe_loss<T: Float>(law: Law<T>, pipe: &Pipe<T>, q: T) -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/law.yaml` | `pipe_loss` | `values.tsv pipe_loss` |
//!
//! `pipe.roughness` is the parameter of the law: the Hazen-Williams `C`, the
//! Darcy-Weisbach absolute roughness (m), the Manning `n`. `pipe.start`, `pipe.end` and
//! `pipe.open` are not read.
//!
//! Input rules (checked first, in this order): `DarcyWeisbach { viscosity }` with
//! `viscosity` finite and greater than 0 (`law`); `pipe.length`, `pipe.diameter`,
//! `pipe.roughness` finite and greater than 0 and `pipe.minor_loss` finite and not less
//! than 0 (`pipe`); `q` finite (`q`). A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, function `pipe_loss` of the generator):
//!
//! ```text
//! [h, g] = crate::headloss::hazen_williams_loss(q, l, d, C), or
//!          crate::darcy::darcy_weisbach_loss(q, l, d, roughness, viscosity), or
//!          crate::manning::manning_loss(q, l, d, n)
//! when minor_loss > 0: [hm, gm] = crate::minor::minor_loss(q, d, minor_loss);
//!   [h + hm, g + gm]
//! ```

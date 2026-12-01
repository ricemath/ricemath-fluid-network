//! Pressure-dependent outflows: the flow of an emitter (`q = C p^gamma`) and the
//! pressure-driven demand of a junction, each with its derivative by the pressure head.
//!
//! Status: planned. Row `EMITTERS-AND-PRESSURE-DEMAND` writes this module and its test file
//! `tests/demand.rs`, and sets `status: implemented` in `spec/demand.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes). Pressures are pressure heads (m), flows in
//! m^3/s.
//!
//! ```text
//! pub fn emitter_flow<T: Float>(coefficient: T, exponent: T, pressure: T)
//!     -> Result<[T; 2], Error>
//! pub fn pressure_demand<T: Float>(required: T, p_min: T, p_required: T, pressure: T,
//!     exponent: T) -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/demand.yaml` | `emitter_flow`, `pressure_demand` | `values.tsv emitter_flow`, `pressure_demand` |
//!
//! Input rules (checked first, in the order of the signature): `coefficient`, `required`
//! finite and not less than 0; `exponent` finite and greater than 0; `p_min`, `p_required`,
//! `pressure` finite; `p_required > p_min` (else `InvalidInput` `p_required`). The error
//! names the argument. A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `emitter`, `pressure_demand`):
//!
//! ```text
//! emitter: pressure <= 0: [0, 0]; else t = powf(p, exponent - 1);
//!   [coefficient * (t * p), exponent * coefficient * t]
//! pressure demand: p <= p_min: [0, 0]; p >= p_required: [required, 0];
//!   else w = p_required - p_min; x = (p - p_min) / w; t = powf(x, exponent - 1);
//!   [required * (t * x), exponent * required * t / w]
//! ```

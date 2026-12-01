//! The Darcy-Weisbach head loss: the Reynolds number, the friction factor (laminar, a cubic
//! transition, Swamee-Jain turbulent) and the head loss of a pipe with its derivative.
//!
//! Status: planned. Row `DARCY-WEISBACH` writes this module and its test file
//! `tests/darcy.rs`, and sets `status: implemented` in `spec/darcy.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes). SI units: `q` in m^3/s, lengths in m, the
//! kinematic viscosity `viscosity` in m^2/s, `h` in m.
//!
//! ```text
//! pub fn reynolds<T: Float>(q: T, diameter: T, viscosity: T) -> Result<T, Error>
//! pub fn darcy_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<T, Error>
//! pub fn darcy_weisbach_loss<T: Float>(q: T, length: T, diameter: T, roughness: T,
//!     viscosity: T) -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/darcy.yaml` | `reynolds`, `darcy_friction_factor`, `darcy_weisbach_loss` | `values.tsv reynolds`, `darcy_friction_factor`, `darcy_weisbach_loss` |
//!
//! Input rules (checked first, in the order of the signature): `q` finite; `diameter`,
//! `length`, `viscosity`, `re` finite and greater than 0; `roughness` (the absolute
//! roughness, m) and `rel_roughness` (roughness / diameter) finite and not less than 0. The
//! error names the argument. A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `reynolds`, `friction`, `darcy_weisbach`;
//! `a = crate::model::area(d)`, `G = crate::model::GRAVITY`):
//!
//! ```text
//! reynolds: v = |q| / a; re = v * d / viscosity
//! friction (f and its slope s = df/dRe):
//!   re <= 2000: f = 64 / re; s = -(f / re)
//!   re >= 4000 (Swamee-Jain): y = rel / 3.7 + 5.74 / powf(re, 0.9); l = log10(y);
//!     f = 0.25 / (l * l); s = 2.583 * powf(re, -1.9) / (l * l * l * y * LN_10)
//!   else (cubic Hermite in x = (re - 2000) / 2000 between f0 = 0.032, m0 = -0.032 and the
//!     Swamee-Jain f1, s1 at 4000 with m1 = s1 * 2000; x2 = x * x, x3 = x2 * x):
//!     f = (2 x3 - 3 x2 + 1) f0 + (x3 - 2 x2 + x) m0 + (3 x2 - 2 x3) f1 + (x3 - x2) m1
//!     s = ((6 x2 - 6 x) f0 + (3 x2 - 4 x + 1) m0 + (6 x - 6 x2) f1 + (3 x2 - 2 x) m1) / 2000
//! darcy_weisbach_loss: re = reynolds(q, d, viscosity); w = l / d;
//!   re <= 2000 (Hagen-Poiseuille, also at q = 0): g = 32 * viscosity * w / (G * d * a);
//!     h = g * q
//!   else: (f, s) = friction(re, roughness / d); v = q / a;
//!     h = f * w * (v * |v|) / (2 * G); g = w * |v| / (2 * G * a) * (2 * f + re * s)
//! ```
//!
//! The result of `darcy_weisbach_loss` is `[h, dh/dq]`; `h` has the sign of `q`.

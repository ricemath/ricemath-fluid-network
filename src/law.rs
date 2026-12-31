//! The head loss law of a pipe network: Hazen-Williams, Darcy-Weisbach or Chezy-Manning, plus
//! the minor loss of the pipe, for one pipe at one flow.
//!
//! Status: implemented. Row `PIPE-LAW` writes this module and its test file `tests/law.rs`, and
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

use crate::darcy::darcy_weisbach_loss;
use crate::error::{Error, check_finite, check_non_negative, check_positive, values};
use crate::float::Float;
use crate::headloss::hazen_williams_loss;
use crate::manning::manning_loss;
use crate::minor::minor_loss;
use crate::model::Pipe;

/// The major head loss law and its additional fluid parameter, if any.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Law<T> {
    /// Hazen-Williams, with `pipe.roughness` giving C.
    HazenWilliams,
    /// Darcy-Weisbach, with `pipe.roughness` giving absolute roughness in m.
    DarcyWeisbach {
        /// The finite, positive kinematic viscosity in m^2/s.
        viscosity: T,
    },
    /// Chezy-Manning, with `pipe.roughness` giving n in s/m^(1/3).
    ChezyManning,
}

/// Tells you the total head loss of one pipe, with its fittings, by the law that you choose.
/// Use it as the loss rule of a network solve.
///
/// The pipe's major and minor head losses and their derivative: `[h, dh/dq]`.
///
/// The selected law gives `[h_major, g_major]`. For `K = pipe.minor_loss > 0`,
/// add `[K v |v| / (2 g), K |v| / (g A)]`, where `A = pi d^2 / 4` and
/// `v = q / A`; for `K = 0`, return the major law unchanged. SI units: flow in
/// m^3/s, lengths and head in m. Node indices and open status are not read.
///
/// # Usage
///
/// For the total loss of a [`Pipe`] by a chosen [`Law`].
/// `q` in m^3/s (finite); `length`, `diameter`, `roughness` > 0; `minor_loss` >= 0.
/// `roughness` means C, absolute roughness in m, or Manning n, as `law` says: do not mix them.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `law` for a nonpositive or nonfinite Darcy
/// viscosity; then `pipe` for nonpositive or nonfinite length, diameter or roughness,
/// or negative or nonfinite minor loss; then `q` for nonfinite flow, in that order.
/// [`Error::NoValue`] means a component or the sum is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Law, Pipe, hazen_williams_loss, pipe_loss};
/// // Test numbers; with no minor loss the result is the law alone.
/// let pipe = Pipe {
///     start: 0, end: 1, length: 1000.0_f64, diameter: 0.3,
///     roughness: 130.0, minor_loss: 0.0, open: true,
/// };
/// let [h, _] = pipe_loss(Law::HazenWilliams, &pipe, 0.1).unwrap();
/// let [major, _] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0).unwrap();
/// assert_eq!(h.to_bits(), major.to_bits());
/// ```
///
/// # How it fits
///
/// Pass it to [`gga_solve`](crate::gga::gga_solve) as the loss rule, for example as `|k, q|
/// pipe_loss(law, &pipes[k], q)`. It combines [`hazen_williams_loss`], [`darcy_weisbach_loss`],
/// [`manning_loss`] and [`minor_loss`].
///
/// # See also
///
/// - [`hazen_williams_loss`]: Hazen-Williams only.
/// - [`darcy_weisbach_loss`]: Darcy-Weisbach only.
/// - [`manning_loss`]: Manning only.
/// - [`minor_loss`]: fitting loss only.
/// - [`gga_solve`](crate::gga_solve): solves a network with such losses.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/law.md#pipe_loss`
pub fn pipe_loss<T: Float>(law: Law<T>, pipe: &Pipe<T>, q: T) -> Result<[T; 2], Error> {
    if let Law::DarcyWeisbach { viscosity } = law {
        check_positive("law", viscosity)?;
    }
    check_positive("pipe", pipe.length)?;
    check_positive("pipe", pipe.diameter)?;
    check_positive("pipe", pipe.roughness)?;
    check_non_negative("pipe", pipe.minor_loss)?;
    check_finite("q", q)?;
    let [h, g] = match law {
        Law::HazenWilliams => hazen_williams_loss(q, pipe.length, pipe.diameter, pipe.roughness),
        Law::DarcyWeisbach { viscosity } => {
            darcy_weisbach_loss(q, pipe.length, pipe.diameter, pipe.roughness, viscosity)
        }
        Law::ChezyManning => manning_loss(q, pipe.length, pipe.diameter, pipe.roughness),
    }?;
    if pipe.minor_loss > T::ZERO {
        let [hm, gm] = minor_loss(q, pipe.diameter, pipe.minor_loss)?;
        values([h + hm, g + gm])
    } else {
        Ok([h, g])
    }
}

use crate::uncertain::UncertainError;
use num_core::measured::{Measured, Uncertain};

/// Independent first-order uncertainty of both outputs of [`pipe_loss`].
///
/// # Usage
/// Measure length, diameter, roughness, minor loss, flow and Darcy viscosity. Node
/// indices and open status remain exact. Exact real fields use `Measured::exact`.
///
/// # Errors
/// The original nominal error, or `UncertainError::NoOutput` when a slope is not
/// finite, the sides do not agree, or a deviation cannot be represented.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{Measured, Pipe, law::{Law, pipe_loss_u}};
/// let pipe = Pipe { start: 0, end: 1, length: Measured::exact(100.0_f64),
///     diameter: Measured::exact(0.2), roughness: Measured::exact(120.0),
///     minor_loss: Measured::exact(0.0), open: true };
/// let r = pipe_loss_u(Law::HazenWilliams, &pipe, Measured::new(0.01, 0.0001).unwrap()).unwrap();
/// assert!(r[0].std_dev > 0.0);
/// ```
///
/// # See also
/// [`pipe_loss`]: the plain call, whose result bits are retained.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/law.md#pipe_loss_u`
pub fn pipe_loss_u<T: Float>(
    law: Law<Measured<T>>,
    pipe: &Pipe<Measured<T>>,
    q: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let viscosity = match law {
        Law::DarcyWeisbach { viscosity } => viscosity,
        _ => Measured::exact(T::ONE),
    };
    let plain_law = match law {
        Law::HazenWilliams => Law::HazenWilliams,
        Law::DarcyWeisbach { viscosity } => Law::DarcyWeisbach {
            viscosity: viscosity.value(),
        },
        Law::ChezyManning => Law::ChezyManning,
    };
    let plain = Pipe {
        start: pipe.start,
        end: pipe.end,
        length: pipe.length.value(),
        diameter: pipe.diameter.value(),
        roughness: pipe.roughness.value(),
        minor_loss: pipe.minor_loss.value(),
        open: pipe.open,
    };
    let nominal = pipe_loss(plain_law, &plain, q.value())?;
    crate::numeric_slope::evaluate(
        nominal,
        [
            pipe.length,
            pipe.diameter,
            pipe.roughness,
            pipe.minor_loss,
            q,
            viscosity,
        ],
        [
            "length",
            "diameter",
            "roughness",
            "minor_loss",
            "q",
            "viscosity",
        ],
        |&[length, diameter, roughness, minor_loss, q, viscosity]: &[f64; 6]| {
            let p = Pipe {
                start: pipe.start,
                end: pipe.end,
                length,
                diameter,
                roughness,
                minor_loss,
                open: pipe.open,
            };
            let l = match law {
                Law::HazenWilliams => Law::HazenWilliams,
                Law::DarcyWeisbach { .. } => Law::DarcyWeisbach { viscosity },
                Law::ChezyManning => Law::ChezyManning,
            };
            pipe_loss(l, &p, q).ok()
        },
    )
}

#[rustfmt::skip]
#[path = "generated/law.rs"]
mod forms;
pub use forms::*;

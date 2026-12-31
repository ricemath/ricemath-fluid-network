//! Independent uncertainty for measured records and scalar event times.

use super::{Law, pipe_loss};
use crate::uncertain::UncertainError;
use crate::{Float, Pipe};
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

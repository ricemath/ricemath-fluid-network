//! The Hazen-Williams head loss of a pipe and its derivative (the seed module).
//!
//! Status: implemented (seed). The other head loss laws are in the modules `darcy`,
//! `manning` and `minor`; the module `law` joins them for a solve.
//!
//! The law is the Hazen-Williams velocity form in SI units (m, s):
//! `V = K C R^0.63 S^0.54` with `K = 0.849` ([`HW_K_SI`]), the hydraulic radius
//! `R = d / 4` of a full circular pipe and the slope of the energy line `S = h / L`. With
//! `Q = V A` and `A = pi d^2 / 4` this gives `h = L (|Q| / B)^n sign(Q)` with
//! `B = K C A R^0.63` and `n = 1 / 0.54` ([`HW_EXPONENT`]). The crate uses these exact
//! exponents; the rounded form `10.67 L Q^1.852 / (C^1.852 d^4.87)` differs from it by
//! about 0.1 percent (`PLAN.md`, design point G4).
//!
//! Method (keep it: the fixture tolerances were measured for it with a float mirror,
//! `tools/oracle/mirror.py`, function `hazen_williams`):
//!
//! ```text
//! a = PI * d * d / 4;  base = K * c * a * powf(d / 4, 0.63)
//! x = |q| / base;  t = powf(x, n - 1)
//! h = l * (t * x), negated when q < 0;  g = n * (l * t) / base
//! resistance r = l / powf(base, n)   (h = r |q|^n)
//! ```
//!
//! The derivative `g = dh/dq = n |h| / |q|` is not less than 0 and is 0 at `q = 0`.

use crate::error::{Error, check_finite, check_positive, values};
use crate::float::Float;
use crate::model::area;

/// The Hazen-Williams constant `K` of the velocity form in SI units (m/s).
pub const HW_K_SI: f64 = 0.849;

/// The exponent of the hydraulic radius in the velocity form.
pub const HW_RADIUS_EXPONENT: f64 = 0.63;

/// The flow exponent `n = 1 / 0.54` of the head loss.
pub const HW_EXPONENT: f64 = 1.0 / 0.54;

/// Checks `length`, `diameter` and `c` (in this order) and returns
/// `base = K c A (d / 4)^0.63`.
fn base<T: Float>(length: T, diameter: T, c: T) -> Result<T, Error> {
    check_positive("length", length)?;
    check_positive("diameter", diameter)?;
    check_positive("c", c)?;
    let r = (diameter / T::from_f64(4.0)).powf(T::from_f64(HW_RADIUS_EXPONENT));
    Ok(T::from_f64(HW_K_SI) * c * area(diameter) * r)
}

/// Gives one number that describes how much a pipe resists the flow. You need it when you want
/// to write the loss as a simple power of the flow.
///
/// The Hazen-Williams resistance `r` of a pipe: `h = r |Q|^n` with `n = 1 / 0.54`.
///
/// `r = L / B^n` with `B = K C (pi d^2 / 4) (d / 4)^0.63`, `K = 0.849` (SI units: `length`
/// and `diameter` in m, `r` in s^n / m^(3n - 1)).
///
/// # Usage
///
/// For `r` in `h = r |q|^n`; for the loss at a flow use [`hazen_williams_loss`].
/// `length`, `diameter` in m and `c`: finite and > 0.
/// In `f32`, `r` can overflow for a very small pipe (`NoValue`).
///
/// # Errors
///
/// [`Error::InvalidInput`] `length`, `diameter` or `c` when it is not finite and greater
/// than 0; [`Error::NoValue`] when `r` is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::hazen_williams_resistance;
/// // Test numbers: 1000 m of 0.3 m pipe, C = 130.
/// let r = hazen_williams_resistance(1000.0_f64, 0.3, 130.0).unwrap();
/// assert!((r - 457.338).abs() < 1e-3);
/// ```
///
/// # How it fits
///
/// Use [`hazen_williams_loss`] when you want the loss at a flow. It does not overflow in `f32`.
/// For other laws see [`darcy_weisbach_loss`](crate::darcy::darcy_weisbach_loss) and
/// [`manning_loss`](crate::manning::manning_loss). Method: the [Hazen-Williams
/// equation](https://en.wikipedia.org/wiki/Hazen%E2%80%93Williams_equation).
///
/// # See also
///
/// - [`hazen_williams_loss`]: loss and slope at a flow.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/headloss.md#hazen_williams_resistance`
/// - Gap: textbook formula; no source was read.
pub fn hazen_williams_resistance<T: Float>(length: T, diameter: T, c: T) -> Result<T, Error> {
    let b = base(length, diameter, c)?;
    let [r] = values([length / b.powf(T::from_f64(HW_EXPONENT))])?;
    Ok(r)
}

/// Tells you how much head the water loses in a pipe at a given flow, when you know the
/// roughness number C of the pipe. Use it for clean water in pipes with a known C value.
///
/// The Hazen-Williams head loss `h` of a flow `q` and its derivative: `[h, dh/dq]`.
///
/// `h = L (|q| / B)^n sign(q)`, `dh/dq = n L (|q| / B)^(n - 1) / B`, with `B` and `n` of
/// [`hazen_williams_resistance`]. `h` has the sign of `q` (a loss in the direction of the
/// flow); `dh/dq` is not less than 0. SI units: `q` in m^3/s, `length` and `diameter` in
/// m, `h` in m.
///
/// # Usage
///
/// For a C value; with viscosity use [`darcy_weisbach_loss`](crate::darcy_weisbach_loss).
/// `q` in m^3/s (finite, either sign); `length`, `diameter` in m and `c`: finite and > 0.
/// No minor loss: see [`pipe_loss`](crate::pipe_loss). Do not pass a diameter in mm.
/// In `f32`, use this function, not `r |q|^n`: `r` can overflow for a very small pipe.
///
/// # Errors
///
/// [`Error::InvalidInput`] `q` when it is not finite; `length`, `diameter` or `c` when it
/// is not finite and greater than 0; [`Error::NoValue`] when a result is not finite in the
/// type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::hazen_williams_loss;
/// // Test numbers: 0.1 m^3/s in 1000 m of 0.3 m pipe, C = 130.
/// let [h, g] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0).unwrap();
/// assert!((h - 6.43258).abs() < 1e-5);
/// assert!((g - h / 0.54 / 0.1).abs() < 1e-9);
/// let [hn, gn] = hazen_williams_loss(-0.1_f64, 1000.0, 0.3, 130.0).unwrap();
/// assert_eq!((hn.to_bits(), gn.to_bits()), ((-h).to_bits(), g.to_bits()));
/// ```
///
/// # How it fits
///
/// This is the loss of the pipe alone. [`pipe_loss`](crate::law::pipe_loss) adds the fittings.
/// [`gga_solve`](crate::gga::gga_solve) needs the slope that this function returns. For the
/// same pipe with a viscosity or a Manning n, use
/// [`darcy_weisbach_loss`](crate::darcy::darcy_weisbach_loss) or
/// [`manning_loss`](crate::manning::manning_loss). Method: the [Hazen-Williams
/// equation](https://en.wikipedia.org/wiki/Hazen%E2%80%93Williams_equation).
///
/// # See also
///
/// - [`hazen_williams_resistance`]: the factor `r` alone.
/// - [`darcy_weisbach_loss`](crate::darcy_weisbach_loss): viscosity-based law.
/// - [`manning_loss`](crate::manning_loss): Manning n law.
/// - [`pipe_loss`](crate::pipe_loss): any law plus minor loss.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/headloss.md#hazen_williams_loss`
/// - Gap: textbook formula; no source was read.
pub fn hazen_williams_loss<T: Float>(q: T, length: T, diameter: T, c: T) -> Result<[T; 2], Error> {
    check_finite("q", q)?;
    let b = base(length, diameter, c)?;
    let n = T::from_f64(HW_EXPONENT);
    let x = q.abs() / b;
    let t = x.powf(n - T::ONE);
    let h = length * (t * x);
    let g = n * (length * t) / b;
    values([if q < T::ZERO { -h } else { h }, g])
}

mod uncertain_u;
pub use self::uncertain_u::*;

#[rustfmt::skip]
#[path = "generated/headloss.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{HW_EXPONENT, hazen_williams_loss, hazen_williams_resistance};
    use crate::error::Error;
    use crate::float::Float;

    fn rel(a: f64, b: f64) -> f64 {
        (a - b).abs() / b.abs()
    }

    #[test]
    fn loss_matches_the_resistance_form() {
        let r = hazen_williams_resistance(500.0_f64, 0.15, 100.0).unwrap();
        let [h, g] = hazen_williams_loss(0.02_f64, 500.0, 0.15, 100.0).unwrap();
        let want = r * Float::powf(0.02_f64, HW_EXPONENT);
        assert!(rel(h, want) < 1e-14, "{h} {want}");
        assert!(rel(g, HW_EXPONENT * h / 0.02) < 1e-14);
    }

    #[test]
    fn zero_flow_and_errors() {
        let [h, g] = hazen_williams_loss(0.0_f32, 10.0, 0.1, 120.0).unwrap();
        assert_eq!((h.to_bits(), g.to_bits()), (0, 0));
        let name = |r: Result<[f64; 2], Error>| match r {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "none",
        };
        assert_eq!(name(hazen_williams_loss(f64::NAN, 1.0, 1.0, 1.0)), "q");
        assert_eq!(name(hazen_williams_loss(1.0, 0.0, 1.0, 1.0)), "length");
        assert_eq!(name(hazen_williams_loss(1.0, 1.0, -1.0, 1.0)), "diameter");
        assert_eq!(name(hazen_williams_loss(1.0, 1.0, 1.0, f64::INFINITY)), "c");
        assert!(matches!(
            hazen_williams_resistance(1e30_f32, 1e-6, 1.0),
            Err(Error::NoValue { .. })
        ));
    }
}

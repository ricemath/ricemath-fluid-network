//! Pressure-dependent outflows: the flow of an emitter (`q = C p^gamma`) and the
//! pressure-driven demand of a junction, each with its derivative by the pressure head.
//!
//! Status: implemented. Row `EMITTERS-AND-PRESSURE-DEMAND` writes this module and its test file
//! `tests/demand.rs`, and sets `status: implemented` in `spec/demand.yaml`.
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

use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, values};
use crate::float::Float;

/// The flow of an emitter and its derivative by the pressure head: `[q, dq/dp]`.
///
/// `q = coefficient * pressure^exponent` when `pressure > 0`, and `q = 0` when
/// `pressure <= 0`. The slope is `exponent * coefficient * pressure^(exponent - 1)` when
/// `pressure > 0`, and `0` otherwise. With `t = pressure^(exponent - 1)` the value is
/// `coefficient * (t * pressure)` and the slope is `exponent * coefficient * t`.
/// Pressures are pressure heads (m); flows are m^3/s.
///
/// # Usage
///
/// For an outlet with no flow cap; for a capped demand use [`pressure_demand`].
/// `coefficient` >= 0 (m^3/s at 1 m of head); `exponent` > 0; `pressure` is a finite head in m.
/// Do not pass pressure in Pa. A pressure <= 0 gives zero flow and slope.
///
/// # Errors
///
/// [`Error::InvalidInput`] `coefficient` when it is not finite and not less than 0;
/// `exponent` when it is not finite and greater than 0; `pressure` when it is not finite.
/// [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::emitter_flow;
/// // Test numbers: 0.001 * 25^0.5 = 0.005 m^3/s.
/// let [q, slope] = emitter_flow(0.001_f64, 0.5, 25.0).unwrap();
/// assert!((q - 0.005).abs() < 1e-15);
/// assert!((slope - 0.0001).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`pressure_demand`]: zero below a minimum, capped at the required demand.
pub fn emitter_flow<T: Float>(coefficient: T, exponent: T, pressure: T) -> Result<[T; 2], Error> {
    check_non_negative("coefficient", coefficient)?;
    check_positive("exponent", exponent)?;
    check_finite("pressure", pressure)?;
    if pressure <= T::ZERO {
        return values([T::ZERO, T::ZERO]);
    }
    let t = pressure.powf(exponent - T::ONE);
    values([coefficient * (t * pressure), exponent * coefficient * t])
}

/// The pressure-driven demand of a junction and its derivative: `[q, dq/dp]`.
///
/// `q = 0` when `pressure <= p_min`, `q = required` when `pressure >= p_required`, and
/// between the limits `q = required * x^exponent` with
/// `x = (pressure - p_min) / (p_required - p_min)`. The slope is `0` outside the open
/// interval and `exponent * required * x^(exponent - 1) / (p_required - p_min)` inside.
/// With `w = p_required - p_min` and `t = x^(exponent - 1)` the value is
/// `required * (t * x)` and the slope is `exponent * required * t / w`. Pressures are
/// pressure heads (m); flows are m^3/s.
///
/// # Usage
///
/// For a demand that falls at low pressure; for an uncapped outlet use [`emitter_flow`].
/// `required` in m^3/s (>= 0); `p_min`, `p_required`, `pressure` are finite heads in m.
/// `p_required` > `p_min`; `exponent` > 0. Mind the order: `pressure` is the fourth argument.
///
/// # Errors
///
/// [`Error::InvalidInput`] `required` when it is not finite and not less than 0;
/// `p_min`, `p_required` or `pressure` when it is not finite; `p_required` when it is not
/// greater than `p_min`; `exponent` when it is not finite and greater than 0.
/// [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pressure_demand;
/// // Test numbers: halfway between the limits with exponent 1.
/// let [q, slope] = pressure_demand(0.01_f64, 0.0, 20.0, 10.0, 1.0).unwrap();
/// assert!((q - 0.005).abs() < 1e-15);
/// assert!((slope - 0.0005).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`emitter_flow`]: no cap on the flow.
pub fn pressure_demand<T: Float>(
    required: T,
    p_min: T,
    p_required: T,
    pressure: T,
    exponent: T,
) -> Result<[T; 2], Error> {
    check_non_negative("required", required)?;
    check_finite("p_min", p_min)?;
    check_finite("p_required", p_required)?;
    if p_required <= p_min {
        return Err(invalid("p_required", "must be greater than p_min"));
    }
    check_finite("pressure", pressure)?;
    check_positive("exponent", exponent)?;
    if pressure <= p_min {
        return values([T::ZERO, T::ZERO]);
    }
    if pressure >= p_required {
        return values([required, T::ZERO]);
    }
    let w = p_required - p_min;
    let x = (pressure - p_min) / w;
    let t = x.powf(exponent - T::ONE);
    values([required * (t * x), exponent * required * t / w])
}

/// The pressure-driven demand by the cubic method FG93 and its derivative: `[q, dq/dp]`.
///
/// With `x = (pressure - p_min) / (p_required - p_min)`: `q = 0` when `x <= 0`,
/// `q = required` when `x >= 1`, and `q = required * (3 x^2 - 2 x^3)` between. The slope is
/// `required * 6 x (1 - x) / (p_required - p_min)` inside the interval and `0` outside.
/// The cubic is the smooth form of Fujiwara and Ganesharajah (1993); its slope is zero at
/// both limits. Citation: Fujiwara, O. and Ganesharajah, T. (1993), locator `missing`,
/// `read: none`. For the power form of Wagner et al. (1988) use [`pressure_demand`]
/// (exponent 0.5). Pressures are pressure heads (m); flows are m^3/s.
///
/// # Usage
///
/// `required` in m^3/s (>= 0); `p_min`, `p_required`, `pressure` finite heads in m;
/// `p_required` > `p_min`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `required` when it is not finite and not less than 0;
/// `p_min`, `p_required` or `pressure` when it is not finite; `p_required` when it is not
/// greater than `p_min`. [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::demand::pressure_demand_fg93;
/// // Test numbers: x = 0.5 gives 3/4 - 2/8 = 0.5 of the required demand.
/// let [q, slope] = pressure_demand_fg93(0.01_f64, 0.0, 20.0, 10.0).unwrap();
/// assert!((q - 0.005).abs() < 1e-15);
/// assert!((slope - 0.00075).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`pressure_demand`]: the power form (Wagner type).
pub fn pressure_demand_fg93<T: Float>(
    required: T,
    p_min: T,
    p_required: T,
    pressure: T,
) -> Result<[T; 2], Error> {
    check_non_negative("required", required)?;
    check_finite("p_min", p_min)?;
    check_finite("p_required", p_required)?;
    if p_required <= p_min {
        return Err(invalid("p_required", "must be greater than p_min"));
    }
    check_finite("pressure", pressure)?;
    if pressure <= p_min {
        return values([T::ZERO, T::ZERO]);
    }
    if pressure >= p_required {
        return values([required, T::ZERO]);
    }
    let w = p_required - p_min;
    let x = (pressure - p_min) / w;
    let two = T::ONE + T::ONE;
    let three = two + T::ONE;
    let six = three * two;
    values([
        required * (x * x * (three - two * x)),
        required * six * x * (T::ONE - x) / w,
    ])
}

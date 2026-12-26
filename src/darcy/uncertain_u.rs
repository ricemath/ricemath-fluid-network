//! The `_u` and `_propagate` forms of the functions of this module (re-exported by the module).

use super::{
    Float, GRAVITY, churchill_friction_factor, colebrook_friction_factor, darcy_friction_factor,
    darcy_weisbach_loss, haaland_friction_factor, reynolds,
};

use crate::uncertain::{Measured, Output, Propagated, Uncertain, UncertainError, pair_u};

/// Gives the Reynolds number for measured inputs, with the standard deviation of each output.
///
/// Same as [`reynolds`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the `near_limit` warning, or an output is unavailable when
/// its value jumps there.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`] when no output is available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, darcy::reynolds_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [0.05_f64, 0.2, 1e-6];
/// let u = reynolds_u(m(v[0]), m(v[1]), m(v[2])).unwrap();
/// assert_eq!(u.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`reynolds_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`reynolds`]: the plain call.
/// # References
/// - Same method as `reynolds`.
pub fn reynolds_u<T: Float>(
    q: Measured<T>,
    diameter: Measured<T>,
    viscosity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [q.value(), diameter.value(), viscosity.value()];
    let sd = [q.std_dev(), diameter.std_dev(), viscosity.std_dev()];
    let plain = reynolds(x[0], x[1], x[2])?;
    let p = crate::uncertain_friction::reynolds(plain, x, sd, None, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the Reynolds number with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`reynolds`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`reynolds_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::reynolds_propagate;
/// // Test numbers.
/// let p = reynolds_propagate([0.05_f64, 0.2, 1e-6], [0.0; 3], None).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`reynolds_u`].
///
/// # See also
///
/// - [`reynolds_u`]: one measured number for each input.
/// # References
/// - Same method as `reynolds`.
pub fn reynolds_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = reynolds(x[0], x[1], x[2])?;
    let sd = std_dev;
    crate::uncertain_friction::reynolds(plain, x, sd, corr, true)
}

/// Gives the Darcy friction factor for measured inputs, with the standard deviation of each output.
///
/// Same as [`darcy_friction_factor`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the `near_limit` warning, or an output is unavailable when
/// its value jumps there.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`] when no output is available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, darcy::darcy_friction_factor_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [1e5_f64, 1e-3];
/// let u = darcy_friction_factor_u(m(v[0]), m(v[1])).unwrap();
/// assert_eq!(u.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`darcy_friction_factor_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`darcy_friction_factor`]: the plain call.
/// # References
/// - Same method as `darcy_friction_factor`.
pub fn darcy_friction_factor_u<T: Float>(
    re: Measured<T>,
    rel_roughness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [re.value(), rel_roughness.value()];
    let sd = [re.std_dev(), rel_roughness.std_dev()];
    let plain = darcy_friction_factor(x[0], x[1])?;
    let p = crate::uncertain_friction::friction(plain, x, sd, None, false, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the Darcy friction factor with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`darcy_friction_factor`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`darcy_friction_factor_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::darcy_friction_factor_propagate;
/// // Test numbers.
/// let p = darcy_friction_factor_propagate([1e5_f64, 1e-3], [0.0; 2], None).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`darcy_friction_factor_u`].
///
/// # See also
///
/// - [`darcy_friction_factor_u`]: one measured number for each input.
/// # References
/// - Same method as `darcy_friction_factor`.
pub fn darcy_friction_factor_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = darcy_friction_factor(x[0], x[1])?;
    let sd = std_dev;
    crate::uncertain_friction::friction(plain, x, sd, corr, false, true)
}

/// Gives the Colebrook-White factor and its slope for measured inputs, with the standard deviation of each output.
///
/// Same as [`colebrook_friction_factor`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the `near_limit` warning, or an output is unavailable when
/// its value jumps there.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`] when no output is available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, darcy::colebrook_friction_factor_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [1e5_f64, 1e-3];
/// let [a, _] = colebrook_friction_factor_u(m(v[0]), m(v[1])).unwrap();
/// assert!(a.is_available());
/// ```
///
/// # How it fits
///
/// Use [`colebrook_friction_factor_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`colebrook_friction_factor`]: the plain call.
/// # References
/// - Same method as `colebrook_friction_factor`.
pub fn colebrook_friction_factor_u<T: Float>(
    re: Measured<T>,
    rel_roughness: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [re.value(), rel_roughness.value()];
    let sd = [re.std_dev(), rel_roughness.std_dev()];
    let plain = colebrook_friction_factor(x[0], x[1])?;
    Ok(pair_u(crate::uncertain_friction::colebrook(
        plain, x, sd, None, false,
    )?))
}

/// Gives the Colebrook-White factor and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`colebrook_friction_factor`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`colebrook_friction_factor_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::colebrook_friction_factor_propagate;
/// // Test numbers.
/// let [a, _] = colebrook_friction_factor_propagate([1e5_f64, 1e-3], [0.0; 2], None).unwrap();
/// assert_eq!(a.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`colebrook_friction_factor_u`].
///
/// # See also
///
/// - [`colebrook_friction_factor_u`]: one measured number for each input.
/// # References
/// - Same method as `colebrook_friction_factor`.
pub fn colebrook_friction_factor_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<[Output<Propagated<T, 2>>; 2], UncertainError> {
    let plain = colebrook_friction_factor(x[0], x[1])?;
    let sd = std_dev;
    crate::uncertain_friction::colebrook(plain, x, sd, corr, true)
}

/// Gives the Churchill friction factor for measured inputs, with the standard deviation of each output.
///
/// Same as [`churchill_friction_factor`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the `near_limit` warning, or an output is unavailable when
/// its value jumps there.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`] when no output is available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, darcy::churchill_friction_factor_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [1e5_f64, 1e-3];
/// let u = churchill_friction_factor_u(m(v[0]), m(v[1])).unwrap();
/// assert_eq!(u.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`churchill_friction_factor_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`churchill_friction_factor`]: the plain call.
/// # References
/// - Same method as `churchill_friction_factor`.
pub fn churchill_friction_factor_u<T: Float>(
    re: Measured<T>,
    rel_roughness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [re.value(), rel_roughness.value()];
    let sd = [re.std_dev(), rel_roughness.std_dev()];
    let plain = churchill_friction_factor(x[0], x[1])?;
    let p = crate::uncertain_friction::explicit(plain, x, sd, None, false, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the Churchill friction factor with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`churchill_friction_factor`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`churchill_friction_factor_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::churchill_friction_factor_propagate;
/// // Test numbers.
/// let p = churchill_friction_factor_propagate([1e5_f64, 1e-3], [0.0; 2], None).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`churchill_friction_factor_u`].
///
/// # See also
///
/// - [`churchill_friction_factor_u`]: one measured number for each input.
/// # References
/// - Same method as `churchill_friction_factor`.
pub fn churchill_friction_factor_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = churchill_friction_factor(x[0], x[1])?;
    let sd = std_dev;
    crate::uncertain_friction::explicit(plain, x, sd, corr, false, true)
}

/// Gives the Haaland friction factor for measured inputs, with the standard deviation of each output.
///
/// Same as [`haaland_friction_factor`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the `near_limit` warning, or an output is unavailable when
/// its value jumps there.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`] when no output is available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, darcy::haaland_friction_factor_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [1e5_f64, 1e-3];
/// let u = haaland_friction_factor_u(m(v[0]), m(v[1])).unwrap();
/// assert_eq!(u.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`haaland_friction_factor_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`haaland_friction_factor`]: the plain call.
/// # References
/// - Same method as `haaland_friction_factor`.
pub fn haaland_friction_factor_u<T: Float>(
    re: Measured<T>,
    rel_roughness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [re.value(), rel_roughness.value()];
    let sd = [re.std_dev(), rel_roughness.std_dev()];
    let plain = haaland_friction_factor(x[0], x[1])?;
    let p = crate::uncertain_friction::explicit(plain, x, sd, None, true, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the Haaland friction factor with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`haaland_friction_factor`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`haaland_friction_factor_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::haaland_friction_factor_propagate;
/// // Test numbers.
/// let p = haaland_friction_factor_propagate([1e5_f64, 1e-3], [0.0; 2], None).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`haaland_friction_factor_u`].
///
/// # See also
///
/// - [`haaland_friction_factor_u`]: one measured number for each input.
/// # References
/// - Same method as `haaland_friction_factor`.
pub fn haaland_friction_factor_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = haaland_friction_factor(x[0], x[1])?;
    let sd = std_dev;
    crate::uncertain_friction::explicit(plain, x, sd, corr, true, true)
}

/// Gives the Darcy-Weisbach loss and its slope for measured inputs, with the standard deviation of each output.
///
/// Same as [`darcy_weisbach_loss`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the `near_limit` warning, or an output is unavailable when
/// its value jumps there.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`] when no output is available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, darcy::darcy_weisbach_loss_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [0.1_f64, 500.0, 0.3, 1e-4, 1e-6];
/// let [a, _] = darcy_weisbach_loss_u(m(v[0]), m(v[1]), m(v[2]), m(v[3]), m(v[4])).unwrap();
/// assert!(a.is_available());
/// ```
///
/// # How it fits
///
/// Use [`darcy_weisbach_loss_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`darcy_weisbach_loss`]: the plain call.
/// # References
/// - Same method as `darcy_weisbach_loss`.
pub fn darcy_weisbach_loss_u<T: Float>(
    q: Measured<T>,
    length: Measured<T>,
    diameter: Measured<T>,
    roughness: Measured<T>,
    viscosity: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [
        q.value(),
        length.value(),
        diameter.value(),
        roughness.value(),
        viscosity.value(),
    ];
    let sd = [
        q.std_dev(),
        length.std_dev(),
        diameter.std_dev(),
        roughness.std_dev(),
        viscosity.std_dev(),
    ];
    let plain = darcy_weisbach_loss(x[0], x[1], x[2], x[3], x[4])?;
    Ok(pair_u(crate::uncertain_friction::loss(
        plain, x, sd, None, false, GRAVITY, false,
    )?))
}

/// Gives the Darcy-Weisbach loss and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`darcy_weisbach_loss`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`darcy_weisbach_loss_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::darcy_weisbach_loss_propagate;
/// // Test numbers.
/// let [a, _] = darcy_weisbach_loss_propagate([0.1_f64, 500.0, 0.3, 1e-4, 1e-6], [0.0; 5], None).unwrap();
/// assert_eq!(a.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`darcy_weisbach_loss_u`].
///
/// # See also
///
/// - [`darcy_weisbach_loss_u`]: one measured number for each input.
/// # References
/// - Same method as `darcy_weisbach_loss`.
pub fn darcy_weisbach_loss_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    let plain = darcy_weisbach_loss(x[0], x[1], x[2], x[3], x[4])?;
    let sd = std_dev;
    crate::uncertain_friction::loss(plain, x, sd, corr, false, GRAVITY, true)
}

//! The shared measured-value type of `num_core` goes into the `_u` functions with no conversion,
//! and its error becomes the error of this library with `?`.

use ricemath_fluid_network::manning_loss_u;
use ricemath_fluid_network::uncertain::UncertainError;

fn shared(value: f64, std_dev: f64) -> num_core::measured::Measured<f64> {
    num_core::measured::Measured::new(value, std_dev).unwrap()
}

#[test]
fn a_shared_measured_value_goes_into_a_u_function() {
    let out = manning_loss_u(
        shared(0.07, 0.001),
        shared(120.0, 0.0),
        shared(0.35, 0.0),
        shared(0.013, 0.0),
    );
    assert!(out.is_ok());
}

#[test]
fn from_fraction_gives_an_input_with_no_uncertainty() {
    let half = num_core::Fraction::new(1, 2).unwrap();
    let m = ricemath_fluid_network::Measured::<f64>::from_fraction(half).unwrap();
    assert_eq!(m.value().to_bits(), 0.5_f64.to_bits());
    assert_eq!(m.std_dev().to_bits(), 0.0_f64.to_bits());
}

fn make(sd: f64) -> Result<ricemath_fluid_network::Measured<f64>, UncertainError> {
    Ok(ricemath_fluid_network::Measured::new(1.0, sd)?)
}

#[test]
fn a_bad_std_dev_has_the_old_error_and_text() {
    let e = make(-1.0).unwrap_err();
    assert_eq!(e, UncertainError::InvalidStdDev { name: "value" });
    assert_eq!(
        e.to_string(),
        "invalid std_dev of value: must be finite and not negative"
    );
    assert!(make(0.5).is_ok());
}

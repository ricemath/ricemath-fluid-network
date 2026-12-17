//! Tests of the emitter and power-form demand
//! at hand-checkable test numbers (exact rational values worked by hand, shown in comments).

use ricemath_fluid_network::Error;
use ricemath_fluid_network::demand::{emitter_flow, pressure_demand};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-15
}

#[test]
fn power_form_zero_partial_and_full() {
    // exponent 0.5, x = 1/4: q = 8 * 0.5 = 4.
    assert_eq!(
        pressure_demand(8.0_f64, 0.0, 4.0, 0.0, 0.5).unwrap(),
        [0.0, 0.0]
    );
    assert!(near(
        pressure_demand(8.0_f64, 0.0, 4.0, 1.0, 0.5).unwrap()[0],
        4.0
    ));
    assert_eq!(
        pressure_demand(8.0_f64, 0.0, 4.0, 5.0, 0.5).unwrap(),
        [8.0, 0.0]
    );
}

#[test]
fn emitter_known_value() {
    // 2 * 9^0.5 = 6.
    assert!(near(emitter_flow(2.0_f64, 0.5, 9.0).unwrap()[0], 6.0));
}

#[test]
fn invalid_inputs_return_errors() {
    assert!(matches!(
        emitter_flow(-1.0_f64, 0.5, 9.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        pressure_demand(1.0_f64, 2.0, 1.0, 1.0, 0.5),
        Err(Error::InvalidInput {
            name: "p_required",
            ..
        })
    ));
}

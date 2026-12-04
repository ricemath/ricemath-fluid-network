//! Boundary tests for the zero-inflow paths of the tank fill-time functions.
//! Zero inflow has no fill time for either end level, so both functions answer `NoValue`
//! whether the end is the top or the bottom of the tank or curve.
use ricemath_fluid_network::tank::{curve_tank_fill_time, tank_fill_time};
use ricemath_fluid_network::{Error, Tank};

fn tank() -> Tank<f64> {
    Tank {
        elevation: 0.0,
        init_level: 1.0,
        min_level: 0.0,
        max_level: 4.0,
        diameter: 2.0,
    }
}

#[test]
fn tank_fill_time_zero_inflow_has_no_value() {
    // Given a tank at the top, middle and bottom, when inflow is +0 or -0,
    // then the answer is NoValue.
    for level in [0.0, 1.0, 4.0] {
        for inflow in [0.0, -0.0] {
            assert!(matches!(
                tank_fill_time(&tank(), level, inflow),
                Err(Error::NoValue { .. })
            ));
        }
    }
}

#[test]
fn tank_fill_time_picks_end_by_inflow_sign() {
    // Given level 1 in a tank of levels 0 to 4 and diameter 2 (area pi), when inflow is
    // +1 and -1, then the gaps are 3 and 1 times the area.
    let up = tank_fill_time(&tank(), 1.0, 1.0).unwrap();
    let down = tank_fill_time(&tank(), 1.0, -1.0).unwrap();
    assert_eq!(up.to_bits(), (3.0 * core::f64::consts::PI).to_bits());
    assert_eq!(down.to_bits(), core::f64::consts::PI.to_bits());
}

#[test]
fn curve_tank_fill_time_zero_inflow_has_no_value() {
    // Given a curve and levels at its ends and inside, when inflow is zero,
    // then the answer is NoValue.
    let curve = [[0.0_f64, 0.0], [4.0, 8.0]];
    for level in [0.0, 1.0, 4.0] {
        for inflow in [0.0, -0.0] {
            assert!(matches!(
                curve_tank_fill_time(&curve, level, inflow),
                Err(Error::NoValue { .. })
            ));
        }
    }
}

#[test]
fn curve_tank_fill_time_picks_end_by_inflow_sign() {
    // Given volume 2 on the curve 0 to 8, when inflow is +2 and -2, then the times are 3 and 1.
    let curve = [[0.0_f64, 0.0], [4.0, 8.0]];
    assert_eq!(curve_tank_fill_time(&curve, 1.0, 2.0), Ok(3.0));
    assert_eq!(curve_tank_fill_time(&curve, 1.0, -2.0), Ok(1.0));
}

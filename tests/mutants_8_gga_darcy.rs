//! Tests that pin the edges of `src/tank.rs` and `src/darcy.rs`; the mutants of `src/gga.rs`,
//! `src/darcy.rs` and `src/tank.rs` are listed in `docs/mutants/8-gga-darcy.md`.

use ricemath_fluid_network::darcy::{churchill_friction_factor, colebrook_friction_factor};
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
fn zero_inflow_has_no_fill_time() {
    // Given zero inflow, when the fill time is asked, then the answer is NoValue, with the
    // level at the start, in the middle or at an end of the range.
    for level in [0.0, 1.0, 4.0] {
        assert!(matches!(
            tank_fill_time(&tank(), level, 0.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            tank_fill_time(&tank(), level, -0.0),
            Err(Error::NoValue { .. })
        ));
    }
    let curve = [[0.0, 0.0], [4.0, 8.0]];
    for level in [0.0, 1.0, 4.0] {
        assert!(matches!(
            curve_tank_fill_time(&curve, level, 0.0),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn fill_time_goes_to_the_end_in_the_sign_of_the_inflow() {
    // Given a level of 1 in the range [0, 4], when the inflow is positive then the gap is 3,
    // and when it is negative then the gap is 1; the area is pi, the curve volume is 2 per level.
    let area = core::f64::consts::PI;
    assert_eq!(
        tank_fill_time(&tank(), 1.0, 1.0).unwrap().to_bits(),
        (3.0 * area).to_bits()
    );
    assert_eq!(
        tank_fill_time(&tank(), 1.0, -1.0).unwrap().to_bits(),
        area.to_bits()
    );
    let curve = [[0.0, 0.0], [4.0, 8.0]];
    assert_eq!(curve_tank_fill_time(&curve, 1.0, 2.0), Ok(3.0));
    assert_eq!(curve_tank_fill_time(&curve, 1.0, -2.0), Ok(1.0));
}

#[test]
fn friction_factors_are_finite_at_the_lowest_re() {
    // Given Re exactly at the limit 4000 of Colebrook, when the factors are computed, then
    // the values are positive and finite.
    let [f, s] = colebrook_friction_factor(4000.0_f64, 0.0).unwrap();
    assert!(f > 0.0 && f.is_finite() && s < 0.0);
    assert!(churchill_friction_factor(4000.0_f64, 0.0).unwrap() > 0.0);
}

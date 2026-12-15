//! Boundary observations for the remaining gradient, friction and tank mutants.
use ricemath_fluid_network::darcy::colebrook_friction_factor;
use ricemath_fluid_network::tank::{curve_tank_fill_time, tank_fill_time};
use ricemath_fluid_network::{Error, Float, Tank};

fn zero_inflow<T: Float>() {
    let tank = Tank {
        elevation: T::ZERO,
        init_level: T::ONE,
        min_level: T::ZERO,
        max_level: T::TWO,
        diameter: T::ONE,
    };
    let curve = [[T::ZERO, T::ZERO], [T::TWO, T::from_f64(4.0)]];
    let error = Err(Error::NoValue {
        reason: "a result is not a finite value of the type",
    });
    for zero in [T::ZERO, -T::ZERO] {
        for level in [T::ZERO, T::ONE, T::TWO] {
            assert_eq!(tank_fill_time(&tank, level, zero), error);
            assert_eq!(curve_tank_fill_time(&curve, level, zero), error);
        }
    }
}

#[test]
fn zero_inflow_has_the_same_error_at_either_endpoint() {
    // Given either signed zero at an endpoint or inside the tank, when asking for
    // a fill time, then both tank representations report the complete NoValue error.
    zero_inflow::<f32>();
    zero_inflow::<f64>();
}

fn colebrook_extremes<T: Float>(max: T, tiny: T) {
    for re in [T::from_f64(4000.0), max] {
        for rel in [T::ZERO, tiny, T::MIN_POSITIVE, T::ONE] {
            let [factor, slope] = colebrook_friction_factor(re, rel).unwrap();
            assert!(factor.is_finite() && factor > T::ZERO);
            assert!(slope.is_finite() && slope <= T::ZERO);
        }
    }
}

#[test]
fn colebrook_accepts_extreme_finite_coefficients() {
    // Given the Reynolds endpoints and zero, subnormal, normal and unit roughness,
    // when solving in either precision, then the factor and slope remain finite.
    colebrook_extremes(f32::MAX, f32::from_bits(1));
    colebrook_extremes(f64::MAX, f64::from_bits(1));
}

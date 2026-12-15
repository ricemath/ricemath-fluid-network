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

#[test]
fn minimum_normal_flow_converges_in_three_evaluations() {
    // Given a unit linear loss between fixed heads differing by MIN_POSITIVE,
    // when solving, then the exact flow is MIN_POSITIVE and two stable steps stop it.
    use ricemath_fluid_network::{FixedHead, Network, Options, Pipe, gga_solve};
    let fixed = [
        FixedHead {
            head: f64::MIN_POSITIVE,
        },
        FixedHead { head: 0.0 },
    ];
    let pipes = [Pipe {
        start: 0,
        end: 1,
        length: 1.0,
        diameter: 1.0,
        roughness: 1.0,
        minor_loss: 0.0,
        open: true,
    }];
    let net = Network {
        junctions: &[],
        fixed: &fixed,
        pipes: &pipes,
    };
    let (mut work, mut flows) = ([0.0; 2], [0.0_f64]);
    let mut evaluations = 0;
    let stats = gga_solve(
        &net,
        |_, q| {
            evaluations += 1;
            Ok([q, 1.0])
        },
        &Options::standard(),
        &mut work,
        &mut [],
        &mut flows,
    )
    .unwrap();
    assert_eq!(flows.map(f64::to_bits), [f64::MIN_POSITIVE.to_bits()]);
    assert_eq!(stats.iterations, 3);
    assert_eq!(evaluations, 3);
    assert_eq!(stats.change.to_bits(), 0.0_f64.to_bits());
}

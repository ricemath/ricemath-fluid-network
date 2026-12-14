//! Boundary observations for the equivalent mutants listed in `docs/mutants/8-gga-darcy.md`.

use ricemath_fluid_network::darcy::colebrook_friction_factor;
use ricemath_fluid_network::tank::{curve_tank_fill_time, tank_fill_time};
use ricemath_fluid_network::{Error, FixedHead, Network, Options, Pipe, Tank, gga_solve};

#[test]
fn zero_inflow_returns_the_same_complete_error_at_both_endpoints() {
    // Given either endpoint or an interior level, when either signed zero is the
    // inflow, then changing the chosen endpoint cannot change the complete error.
    let tank = Tank {
        elevation: 0.0,
        init_level: 1.0,
        min_level: 0.0,
        max_level: 4.0,
        diameter: 2.0_f64,
    };
    let expected = Err(Error::NoValue {
        reason: "a result is not a finite value of the type",
    });
    for level in [0.0, 1.0, 4.0] {
        for inflow in [0.0, -0.0] {
            assert_eq!(tank_fill_time(&tank, level, inflow), expected);
            assert_eq!(
                curve_tank_fill_time(&[[0.0, 0.0], [4.0, 8.0]], level, inflow),
                expected
            );
        }
    }
}

#[test]
fn flow_sum_at_the_minimum_normal_has_exact_stats_and_call_count() {
    // Given a linear pipe between fixed heads separated by MIN_POSITIVE, when
    // solved, then continuity needs no junction solve and the exact steady flow
    // reaches the two-consecutive-iterations stop rule on the third evaluation.
    for difference in [0.0, f64::MIN_POSITIVE] {
        let fixed = [FixedHead { head: difference }, FixedHead { head: 0.0 }];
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
        let (mut work, mut flows) = ([0.0; 2], [0.0]);
        let mut calls = 0;
        let stats = gga_solve(
            &net,
            |_, q| {
                calls += 1;
                Ok([q, 1.0])
            },
            &Options::standard(),
            &mut work,
            &mut [],
            &mut flows,
        )
        .unwrap();
        assert_eq!(calls, 3);
        assert_eq!(stats.iterations, 3);
        assert_eq!(stats.change.to_bits(), 0.0_f64.to_bits());
        assert_eq!(flows[0].to_bits(), difference.to_bits());
    }
}

#[test]
fn colebrook_handles_subnormal_roughness_and_signed_zero() {
    // Given extreme finite Reynolds numbers and roughness near zero, when the
    // public solver runs, then it converges with positive friction and a
    // nonpositive finite slope; signed zero roughness gives identical bits.
    for re in [
        4000.0_f64,
        f64::from_bits(4000.0_f64.to_bits() + 1),
        f64::MAX,
    ] {
        let positive = colebrook_friction_factor(re, 0.0).unwrap();
        let negative = colebrook_friction_factor(re, -0.0).unwrap();
        assert_eq!(positive.map(f64::to_bits), negative.map(f64::to_bits));
        for roughness in [f64::from_bits(1), f64::MIN_POSITIVE, 1.0] {
            let [factor, slope] = colebrook_friction_factor(re, roughness).unwrap();
            assert!(factor.is_finite() && factor > 0.0);
            assert!(slope.is_finite() && slope <= 0.0);
        }
    }
    for re in [4000.0_f32, f32::MAX] {
        for roughness in [0.0, -0.0, f32::from_bits(1), f32::MIN_POSITIVE, 1.0] {
            let [factor, slope] = colebrook_friction_factor(re, roughness).unwrap();
            assert!(factor.is_finite() && factor > 0.0);
            assert!(slope.is_finite() && slope <= 0.0);
        }
    }
}

#[test]
fn colebrook_converges_for_deterministic_exponent_samples() {
    // Given finite inputs sampled across exponent and mantissa bits, when the
    // checked Colebrook solver runs in either type, then the Newton guard accepts
    // a finite positive friction and a finite nonpositive derivative.
    let mut bits = 1_u64;
    for _ in 0..100_000 {
        bits ^= bits << 13;
        bits ^= bits >> 7;
        bits ^= bits << 17;
        let re = f64::from_bits(bits & 0x7fef_ffff_ffff_ffff).max(4000.0);
        let roughness = f64::from_bits(bits.rotate_left(23) % 1.0_f64.to_bits());
        let result = colebrook_friction_factor(re, roughness);
        let [factor, slope] = result.unwrap_or_else(|error| {
            panic!("re={re:e}, roughness={roughness:e}: {error:?}")
        });
        assert!(factor.is_finite() && factor > 0.0);
        assert!(slope.is_finite() && slope <= 0.0);
        let bytes = bits.to_le_bytes();
        let narrow = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let re = f32::from_bits(narrow & 0x7f7f_ffff).max(4000.0);
        let roughness = f32::from_bits(narrow.rotate_left(11) % 1.0_f32.to_bits());
        let result = colebrook_friction_factor(re, roughness);
        let [factor, slope] = result.unwrap_or_else(|error| {
            panic!("re={re:e}, roughness={roughness:e}: {error:?}")
        });
        assert!(factor.is_finite() && factor > 0.0);
        assert!(slope.is_finite() && slope <= 0.0);
    }
}

//! Given independent measurements, when propagating, then nominal bits and uncertainties agree.
use ricemath_fluid_network::{Measured, Tank, pump, quality, tank};

fn m(x: f64, u: f64) -> Measured<f64> {
    Measured::new(x, u).unwrap()
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1e-15), "{a} != {b}");
}

#[test]
fn tank_area_preserves_bits_and_has_the_analytic_diameter_slope() {
    // Given measured tank fields, when calculating area, then only diameter contributes.
    let p = Tank {
        elevation: 2.0_f64,
        init_level: 1.0,
        min_level: 0.0,
        max_level: 4.0,
        diameter: 2.0,
    };
    let t = Tank {
        elevation: m(2.0, 0.1),
        init_level: m(1.0, 0.1),
        min_level: m(0.0, 0.1),
        max_level: m(4.0, 0.1),
        diameter: m(2.0, 0.01),
    };
    let out = tank::tank_area_u(&t).unwrap();
    assert_eq!(out.value.to_bits(), tank::tank_area(&p).unwrap().to_bits());
    near(out.std_dev, core::f64::consts::PI * 0.01);
    assert!(
        tank::tank_area_u(&Tank {
            diameter: m(-2.0, 0.01),
            ..t
        })
        .is_err()
    );
    assert!(
        tank::tank_area_u(&Tank {
            diameter: m(0.01, 0.01),
            ..t
        })
        .unwrap()
        .warning
        .is_some()
    );
}

#[test]
fn node_mix_matches_analytic_independent_terms_and_rejects_bad_inputs() {
    // Given measured flows and concentrations, when mixing, then both analytic terms enter the variance.
    let mut work = [0.0; 4];
    let out = quality::node_mix_u(
        &[m(1.0, 0.01), m(3.0, 0.02)],
        &[m(10.0, 0.1), m(20.0, 0.2)],
        &mut work,
    )
    .unwrap();
    let plain = quality::node_mix(&[1.0_f64, 3.0], &[10.0, 20.0]).unwrap();
    assert_eq!(out.value.to_bits(), plain.to_bits());
    near(
        out.std_dev,
        libm::sqrt(
            ((-7.5_f64 / 4.0) * 0.01).powi(2)
                + ((2.5_f64 / 4.0) * 0.02).powi(2)
                + (0.25_f64 * 0.1).powi(2)
                + (0.75_f64 * 0.2).powi(2),
        ),
    );
    assert!(quality::node_mix_u::<f64>(&[], &[], &mut []).is_err());
    assert!(quality::node_mix_u(&[m(1.0, 0.0)], &[], &mut work).is_err());
    assert!(quality::node_mix_u(&[m(1.0, 0.0)], &[m(1.0, 0.0)], &mut []).is_err());
    assert!(quality::node_mix_u(&[m(0.0, 0.01)], &[m(1.0, 0.0)], &mut work).is_err());
    assert!(quality::node_mix_u(&[m(-1.0, 0.0)], &[m(1.0, 0.0)], &mut work).is_err());
    let edge = quality::node_mix_u(
        &[m(0.0, 0.01), m(1.0, 0.0)],
        &[m(1.0, 0.0), m(2.0, 0.0)],
        &mut work,
    )
    .unwrap();
    assert!(edge.warning.is_some());
    near(edge.std_dev, 0.01);
}

fn normal(seed: &mut u32) -> f64 {
    let mut uniform = || {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (f64::from(*seed) + 0.5) / 4_294_967_296.0
    };
    libm::sqrt(-2.0 * libm::log(uniform())) * libm::cos(2.0 * core::f64::consts::PI * uniform())
}

#[test]
fn pump_curve_matches_fixed_seed_monte_carlo_for_each_measured_coordinate() {
    // Given five independently measured coordinates, when fitting 4000 samples, then each standard deviation agrees within five percent.
    let p = [[0.0, 60.0], [1.0, 50.0], [2.0, 20.0]];
    let deviations = [[0.0, 0.001], [0.00001, 0.001], [0.00002, 0.001]];
    let plain = pump::pump_curve_three_points(p).unwrap();
    for active in 1..=6 {
        let mut k = 0;
        let input = p.map(|row| {
            row.map(|x| {
                let i = k;
                k += 1;
                let u = if active == 6 || active == i {
                    deviations[i / 2][i % 2]
                } else {
                    0.0
                };
                m(x, u)
            })
        });
        let out = pump::pump_curve_three_points_u(input).unwrap();
        for (o, v) in out.iter().zip(plain) {
            assert_eq!(o.value.to_bits(), v.to_bits());
        }
        let mut seed = 17_u32;
        let mut sum = [0.0; 3];
        let mut squares = [0.0; 3];
        for _ in 0..4000 {
            let sample = input.map(|row| row.map(|v| v.value() + v.std_dev() * normal(&mut seed)));
            let values = pump::pump_curve_three_points(sample).unwrap();
            for ((s, ss), (v, center)) in sum
                .iter_mut()
                .zip(&mut squares)
                .zip(values.into_iter().zip(plain))
            {
                let delta = v - center;
                *s += delta;
                *ss += delta * delta;
            }
        }
        for ((o, s), ss) in out.iter().zip(sum).zip(squares) {
            let sd = libm::sqrt((ss - s * s / 4000.0) / 3999.0);
            assert!(
                (o.std_dev - sd).abs() <= 0.05 * o.std_dev.max(1e-14),
                "{active}: {o:?}, {sd}"
            );
        }
    }
    assert!(
        pump::pump_curve_three_points_u([
            [m(0.0, 0.01), m(60.0, 0.0)],
            [m(1.0, 0.0), m(50.0, 0.0)],
            [m(2.0, 0.0), m(20.0, 0.0)]
        ])
        .is_err()
    );
}

#[test]
fn all_forms_preserve_f32_nominal_bits_and_exact_inputs_have_zero_uncertainty() {
    // Given native f32 measured inputs, when evaluating each form, then nominal bits match and exact inputs contribute zero.
    let p = Tank {
        elevation: 0.0_f32,
        init_level: 1.0,
        min_level: 0.0,
        max_level: 4.0,
        diameter: 2.0,
    };
    let t = Tank {
        elevation: Measured::exact(p.elevation),
        init_level: Measured::exact(p.init_level),
        min_level: Measured::exact(p.min_level),
        max_level: Measured::exact(p.max_level),
        diameter: Measured::new(p.diameter, 0.01).unwrap(),
    };
    let out = tank::tank_area_u(&t).unwrap();
    assert_eq!(out.value.to_bits(), tank::tank_area(&p).unwrap().to_bits());
    near(
        f64::from(out.std_dev),
        core::f64::consts::PI * f64::from(0.01_f32),
    );
    let exact = tank::tank_area_u(&Tank {
        diameter: Measured::exact(p.diameter),
        ..t
    })
    .unwrap();
    assert_eq!(exact.std_dev, 0.0);
    let points = [[0.0_f32, 60.0], [1.0, 50.0], [2.0, 20.0]];
    let inputs = points.map(|row| row.map(Measured::exact));
    let exact = pump::pump_curve_three_points_u(inputs).unwrap();
    for (o, v) in exact
        .iter()
        .zip(pump::pump_curve_three_points(points).unwrap())
    {
        assert_eq!(o.value.to_bits(), v.to_bits());
        assert_eq!(o.std_dev, 0.0);
    }
    let mut varied = inputs;
    varied[0][1] = Measured::new(60.0, 0.01).unwrap();
    let varied = pump::pump_curve_three_points_u(varied).unwrap();
    for (o, v) in varied.iter().zip(exact) {
        assert_eq!(o.value.to_bits(), v.value.to_bits());
    }
    near(f64::from(varied[0].std_dev), f64::from(0.01_f32));
    let flows = [1.0_f32, 3.0];
    let concs = [10.0_f32, 20.0];
    let mut work = [0.0_f32; 7];
    let exact = quality::node_mix_u(
        &flows.map(Measured::exact),
        &concs.map(Measured::exact),
        &mut work,
    )
    .unwrap();
    assert_eq!(
        exact.value.to_bits(),
        quality::node_mix(&flows, &concs).unwrap().to_bits()
    );
    assert_eq!(exact.std_dev, 0.0);
    let out = quality::node_mix_u(
        &flows.map(Measured::exact),
        &concs.map(|v| Measured::new(v, 0.1).unwrap()),
        &mut work,
    )
    .unwrap();
    assert_eq!(out.value.to_bits(), exact.value.to_bits());
    near(
        f64::from(out.std_dev),
        libm::hypot(0.25, 0.75) * f64::from(0.1_f32),
    );
}

#[test]
fn nominal_errors_and_nonfinite_uncertainties_are_reported() {
    // Given invalid nominal data or unrepresentable propagated deviations, when evaluating, then no finite uncertainty is invented.
    let t = Tank {
        elevation: Measured::exact(0.0_f32),
        init_level: Measured::exact(1.0),
        min_level: Measured::exact(0.0),
        max_level: Measured::exact(4.0),
        diameter: Measured::new(2.0, f32::MAX).unwrap(),
    };
    assert!(tank::tank_area_u(&t).is_err());
    let invalid = Tank {
        elevation: Measured::exact(f32::NAN),
        ..t
    };
    assert!(tank::tank_area_u(&invalid).is_err());
    let p = [[0.0_f64, 60.0], [1.0, 50.0], [1.0, 20.0]].map(|row| row.map(Measured::exact));
    assert!(pump::pump_curve_three_points_u(p).is_err());
    let mut work = [0.0_f32; 4];
    assert!(
        quality::node_mix_u(
            &[Measured::exact(f32::NAN)],
            &[Measured::exact(1.0)],
            &mut work
        )
        .is_err()
    );
    assert!(
        quality::node_mix_u(&[Measured::exact(1.0)], &[Measured::exact(-1.0)], &mut work).is_err()
    );
    assert!(
        quality::node_mix_u(
            &[Measured::new(0.0, f32::MAX).unwrap(), Measured::exact(1.0)],
            &[Measured::exact(100.0), Measured::exact(0.0)],
            &mut work
        )
        .is_err()
    );
}

//! Replay and property tests for the Darcy-Weisbach functions (routes O, X and P).
mod common;

use ricemath_fluid_network::darcy::{darcy_friction_factor, darcy_weisbach_loss, reynolds};
use ricemath_fluid_network::{Error, Float};

fn loss<T: Float>(a: &[T]) -> Result<T, Error> {
    darcy_weisbach_loss(a[1], a[2], a[3], a[4], a[5]).map(|v| common::at(v, a[0]))
}

fn re<T: Float>(a: &[T]) -> Result<T, Error> {
    reynolds(a[0], a[1], a[2])
}

fn friction<T: Float>(a: &[T]) -> Result<T, Error> {
    darcy_friction_factor(a[0], a[1])
}

#[test]
fn replay_f64() {
    assert_eq!(
        common::replay::<f64, _>("reynolds", re).counts(),
        (56, 2, 54)
    );
    assert_eq!(
        common::replay::<f64, _>("darcy_friction_factor", friction).counts(),
        (92, 2, 32)
    );
    assert_eq!(
        common::replay::<f64, _>("darcy_weisbach_loss", loss).counts(),
        (71, 5, 21)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::replay::<f32, _>("reynolds", re).counts(),
        (56, 2, 54)
    );
    assert_eq!(
        common::replay::<f32, _>("darcy_friction_factor", friction).counts(),
        (92, 2, 32)
    );
    assert_eq!(
        common::replay::<f32, _>("darcy_weisbach_loss", loss).counts(),
        (71, 5, 21)
    );
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(f64::MIN_POSITIVE)
}

#[test]
fn friction_continuous_at_knots() {
    for roughness in [0.0, 1e-4, 0.01] {
        for knot in [2000.0, 4000.0] {
            let left = darcy_friction_factor(knot * (1.0 - 2.0 * f64::EPSILON), roughness).unwrap();
            let right =
                darcy_friction_factor(knot * (1.0 + 2.0 * f64::EPSILON), roughness).unwrap();
            assert!(rel(left, right) <= 1e-12);
        }
    }
}

#[test]
fn odd_loss_and_zero_laminar_slope() {
    for q in [1e-9_f64, 0.0005, 0.001, 0.05, 2.0] {
        let [h, g] = darcy_weisbach_loss(q, 80.0, 0.2, 1e-4, 1e-6).unwrap();
        let [hn, gn] = darcy_weisbach_loss(-q, 80.0, 0.2, 1e-4, 1e-6).unwrap();
        assert_eq!((hn.to_bits(), gn.to_bits()), ((-h).to_bits(), g.to_bits()));
    }
    let [h, g] = darcy_weisbach_loss(0.0_f64, 80.0, 0.2, 1e-4, 1e-6).unwrap();
    let want = 128.0 * 1e-6 * 80.0 / (9.80665 * core::f64::consts::PI * 0.2_f64.powi(4));
    assert_eq!(h.to_bits(), 0);
    assert!(g.to_bits().abs_diff(want.to_bits()) <= 8);
}

#[test]
fn laminar_loss_linear_in_flow() {
    for q in [1e-9_f64, 1e-6, 1e-4] {
        let [h, g] = darcy_weisbach_loss(q, 80.0, 0.2, 1e-4, 1e-6).unwrap();
        let [h2, g2] = darcy_weisbach_loss(2.0 * q, 80.0, 0.2, 1e-4, 1e-6).unwrap();
        assert!((2.0 * h).to_bits().abs_diff(h2.to_bits()) <= 4);
        assert_eq!(g.to_bits(), g2.to_bits());
    }
}

#[test]
fn turbulent_friction_monotonic() {
    for re in [4000.0, 1e5, 1e8] {
        let mut previous = darcy_friction_factor(re, 0.0).unwrap();
        for roughness in [1e-4, 0.001, 0.01] {
            let f = darcy_friction_factor(re, roughness).unwrap();
            assert!(f > previous);
            previous = f;
        }
    }
    for roughness in [0.0, 1e-4, 0.01] {
        let mut previous = darcy_friction_factor(4000.0, roughness).unwrap();
        for re in [1e4, 1e5, 1e8] {
            let f = darcy_friction_factor(re, roughness).unwrap();
            assert!(f < previous);
            previous = f;
        }
    }
}

#[test]
fn loss_f32_agrees_with_f64() {
    for [q, l, d, r, nu] in [
        [0.0_f32, 80.0, 0.2, 1e-4, 1e-6],
        [1e-6, 20.0, 0.1, 0.0, 2e-6],
        [0.0005, 80.0, 0.2, 1e-4, 1e-6],
        [0.03, 300.0, 0.3, 0.001, 1e-6],
        [-0.2, 400.0, 0.5, 1e-5, 1e-6],
    ] {
        let small = darcy_weisbach_loss(q, l, d, r, nu).unwrap();
        let large = darcy_weisbach_loss(
            f64::from(q),
            f64::from(l),
            f64::from(d),
            f64::from(r),
            f64::from(nu),
        )
        .unwrap();
        for (a, b) in small.into_iter().zip(large) {
            assert!(rel(f64::from(a), b) <= 1e-5);
        }
    }
}

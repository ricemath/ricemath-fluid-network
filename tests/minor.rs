//! Replay routes O and X, and independent route P properties for minor loss.
mod common;

use ricemath_fluid_network::minor::minor_loss;
use ricemath_fluid_network::{Error, Float};

fn loss<T: Float>(a: &[T]) -> Result<T, Error> {
    minor_loss(a[1], a[2], a[3]).map(|v| common::at(v, a[0]))
}

#[test]
fn replays_f64() {
    assert_eq!(
        common::replay::<f64, _>("minor_loss", loss).counts(),
        (123, 3, 60)
    );
}

#[test]
fn replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("minor_loss", loss).counts(),
        (123, 3, 60)
    );
}

fn pipe(q: f64) -> [f64; 2] {
    minor_loss(q, 0.3, 2.5).unwrap()
}

fn within_four_ulps(a: f64, b: f64) {
    assert!(a.is_finite() && b.is_finite());
    assert_eq!(a.is_sign_negative(), b.is_sign_negative());
    assert!(a.to_bits().abs_diff(b.to_bits()) <= 4, "{a} {b}");
}

#[test]
fn odd_loss_even_slope_and_zero_flow() {
    for q in [1e-8, 0.003, 0.1, 2.0, 17.0] {
        let [h, g] = pipe(q);
        let [hn, gn] = pipe(-q);
        assert_eq!((hn.to_bits(), gn.to_bits()), ((-h).to_bits(), g.to_bits()));
    }
    for q in [0.0, -0.0] {
        let [h, g] = pipe(q);
        assert_eq!((h.abs().to_bits(), g.abs().to_bits()), (0, 0));
    }
}

#[test]
fn slope_and_quadratic_flow() {
    for q in [-17.0, -0.1, -1e-8, 1e-8, 0.003, 0.1, 2.0, 17.0] {
        let [h, g] = pipe(q);
        let [h2, g2] = pipe(2.0 * q);
        within_four_ulps(g, 2.0 * h / q);
        within_four_ulps(h2, 4.0 * h);
        within_four_ulps(g2, 2.0 * g);
    }
}

#[test]
fn coefficient_scaling() {
    for q in [-0.1, 0.003, 2.0] {
        let [h, g] = pipe(q);
        let [hs, gs] = minor_loss(q, 0.3, 5.0).unwrap();
        within_four_ulps(hs, 2.0 * h);
        within_four_ulps(gs, 2.0 * g);
    }
}

#[test]
fn f32_agrees_on_five_pipes() {
    for (q, d, c) in [
        (1e-6_f32, 0.02_f32, 0.01_f32),
        (-0.003, 0.1, 0.02),
        (0.1, 0.3, 0.03),
        (-2.0, 0.8, 0.04),
        (17.0, 1.5, 0.05),
    ] {
        let small = minor_loss(q, d, c).unwrap();
        let (q, d, c) = (f64::from(q), f64::from(d), f64::from(c));
        let large = minor_loss(q, d, c).unwrap();
        for (a, b) in small.into_iter().zip(large) {
            assert!((f64::from(a) - b).abs() <= 1e-5 * b.abs());
        }
    }
}

#[test]
fn zero_coefficient() {
    for q in [-17.0_f64, -0.1, 0.0, 0.003, 2.0] {
        let [h, g] = minor_loss(q, 0.3, 0.0).unwrap();
        assert_eq!((h.abs().to_bits(), g.to_bits()), (0, 0));
    }
}

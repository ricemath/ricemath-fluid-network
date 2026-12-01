//! Replay routes O and X, and independent route P properties for manning loss.
mod common;

use ricemath_fluid_network::manning::manning_loss;
use ricemath_fluid_network::{Error, Float};

fn loss<T: Float>(a: &[T]) -> Result<T, Error> {
    manning_loss(a[1], a[2], a[3], a[4]).map(|v| common::at(v, a[0]))
}

#[test]
fn replays_f64() {
    assert_eq!(
        common::replay::<f64, _>("manning_loss", loss).counts(),
        (52, 4, 24)
    );
}

#[test]
fn replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("manning_loss", loss).counts(),
        (52, 4, 24)
    );
}

fn pipe(q: f64) -> [f64; 2] {
    manning_loss(q, 240.0, 0.3, 0.02).unwrap()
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
        let [hs, gs] = manning_loss(q, 240.0, 0.3, 0.04).unwrap();
        within_four_ulps(hs, 4.0 * h);
        within_four_ulps(gs, 4.0 * g);
    }
}

#[test]
fn f32_agrees_on_five_pipes() {
    for (q, l, d, c) in [
        (1e-6_f32, 1.0_f32, 0.02_f32, 0.01_f32),
        (-0.003, 20.0, 0.1, 0.02),
        (0.1, 240.0, 0.3, 0.03),
        (-2.0, 1200.0, 0.8, 0.04),
        (17.0, 5000.0, 1.5, 0.05),
    ] {
        let small = manning_loss(q, l, d, c).unwrap();
        let (q, l, d, c) = (f64::from(q), f64::from(l), f64::from(d), f64::from(c));
        let large = manning_loss(q, l, d, c).unwrap();
        for (a, b) in small.into_iter().zip(large) {
            assert!((f64::from(a) - b).abs() <= 1e-5 * b.abs());
        }
    }
}

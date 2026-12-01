//! Tests of the Hazen-Williams head loss: the replay of every fixture row (routes O and X)
//! and the properties of route P (odd in the flow, linear in the length, the resistance
//! form, the slope).

mod common;

use ricemath_fluid_network::headloss::{
    HW_EXPONENT, hazen_williams_loss, hazen_williams_resistance,
};
use ricemath_fluid_network::{Error, Float};

fn loss<T: Float>(a: &[T]) -> Result<T, Error> {
    hazen_williams_loss(a[1], a[2], a[3], a[4]).map(|v| common::at(v, a[0]))
}

fn resistance<T: Float>(a: &[T]) -> Result<T, Error> {
    hazen_williams_resistance(a[0], a[1], a[2])
}

#[test]
fn hazen_williams_loss_replays_f64() {
    let r = common::replay::<f64, _>("hazen_williams_loss", loss);
    assert_eq!(r.counts(), (130, 4, 60));
}

#[test]
fn hazen_williams_loss_replays_f32() {
    let r = common::replay::<f32, _>("hazen_williams_loss", loss);
    assert_eq!(r.counts(), (130, 4, 60));
}

#[test]
fn hazen_williams_resistance_replays_f64() {
    let r = common::replay::<f64, _>("hazen_williams_resistance", resistance);
    assert_eq!(r.counts(), (9, 1, 0));
}

#[test]
fn hazen_williams_resistance_replays_f32() {
    let r = common::replay::<f32, _>("hazen_williams_resistance", resistance);
    assert_eq!(r.counts(), (9, 2, 0));
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(f64::MIN_POSITIVE)
}

/// Route P: the loss is odd in the flow (bit for bit), and the slope is even.
#[test]
fn odd_in_the_flow() {
    for q in [1e-6_f64, 0.03, 0.7, 12.0] {
        let [h, g] = hazen_williams_loss(q, 750.0, 0.25, 110.0).unwrap();
        let [hn, gn] = hazen_williams_loss(-q, 750.0, 0.25, 110.0).unwrap();
        assert_eq!((hn.to_bits(), gn.to_bits()), ((-h).to_bits(), g.to_bits()));
    }
}

/// Route P: the loss is linear in the length (a factor of 2 is exact), and equals the
/// resistance form `r |q|^n`; the slope is `n h / q`.
#[test]
fn length_resistance_and_slope() {
    let [h1, g1] = hazen_williams_loss(0.04_f64, 300.0, 0.2, 120.0).unwrap();
    let [h2, g2] = hazen_williams_loss(0.04_f64, 600.0, 0.2, 120.0).unwrap();
    assert_eq!(
        (h2.to_bits(), g2.to_bits()),
        ((2.0 * h1).to_bits(), (2.0 * g1).to_bits())
    );
    let r = hazen_williams_resistance(300.0_f64, 0.2, 120.0).unwrap();
    assert!(rel(h1, r * 0.04_f64.powf(HW_EXPONENT)) < 1e-14);
    assert!(rel(g1, HW_EXPONENT * h1 / 0.04) < 1e-14);
    let [h, g] = hazen_williams_loss(0.04_f32, 300.0, 0.2, 120.0).unwrap();
    assert!(rel(f64::from(h), h1) < 1e-5 && rel(f64::from(g), g1) < 1e-5);
}

/// Route P: a larger C or a larger diameter gives a smaller loss.
#[test]
fn smoother_or_wider_pipes_lose_less() {
    let base = hazen_williams_loss(0.05_f64, 500.0, 0.2, 100.0).unwrap()[0];
    assert!(hazen_williams_loss(0.05_f64, 500.0, 0.2, 140.0).unwrap()[0] < base);
    assert!(hazen_williams_loss(0.05_f64, 500.0, 0.3, 100.0).unwrap()[0] < base);
}

#[test]
fn input_errors_name_the_argument() {
    let name = |r: Result<[f64; 2], Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    };
    assert_eq!(name(hazen_williams_loss(f64::INFINITY, 1.0, 1.0, 1.0)), "q");
    assert_eq!(name(hazen_williams_loss(1.0, f64::NAN, 1.0, 1.0)), "length");
    assert_eq!(name(hazen_williams_loss(1.0, 1.0, 0.0, 1.0)), "diameter");
    assert_eq!(name(hazen_williams_loss(1.0, 1.0, 1.0, -5.0)), "c");
    assert!(matches!(
        hazen_williams_resistance(1.0_f64, 1.0, 0.0),
        Err(Error::InvalidInput { name: "c", .. })
    ));
}

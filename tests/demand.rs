//! Tests of the emitter flow and the pressure-driven demand: the replay of every fixture
//! row (routes O, X and P) and the properties of route P.

mod common;

use ricemath_fluid_network::demand::{emitter_flow, pressure_demand};
use ricemath_fluid_network::{Error, Float};

fn emitter<T: Float>(a: &[T]) -> Result<T, Error> {
    emitter_flow(a[1], a[2], a[3]).map(|v| common::at(v, a[0]))
}

fn demand<T: Float>(a: &[T]) -> Result<T, Error> {
    pressure_demand(a[1], a[2], a[3], a[4], a[5]).map(|v| common::at(v, a[0]))
}

#[test]
fn emitter_flow_replays_f64() {
    let r = common::replay::<f64, _>("emitter_flow", emitter);
    assert_eq!(r.counts(), (111, 3, 54));
}

#[test]
fn emitter_flow_replays_f32() {
    let r = common::replay::<f32, _>("emitter_flow", emitter);
    assert_eq!(r.counts(), (111, 3, 54));
}

#[test]
fn pressure_demand_replays_f64() {
    let r = common::replay::<f64, _>("pressure_demand", demand);
    assert_eq!(r.counts(), (149, 5, 72));
}

#[test]
fn pressure_demand_replays_f32() {
    let r = common::replay::<f32, _>("pressure_demand", demand);
    assert_eq!(r.counts(), (149, 5, 72));
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(f64::MIN_POSITIVE)
}

fn narrow(v: f64) -> f32 {
    Float::from_f64(v)
}

/// The next `f64` toward `+∞`. MSRV 1.85 has no [`f64::next_up`].
fn next_up(x: f64) -> f64 {
    let bits = if x >= 0.0 {
        x.abs().to_bits() + 1
    } else {
        x.to_bits() - 1
    };
    f64::from_bits(bits)
}

/// The next `f64` toward `-∞`. MSRV 1.85 has no [`f64::next_down`].
fn next_down(x: f64) -> f64 {
    let bits = if x > 0.0 {
        x.to_bits() - 1
    } else if x.to_bits() == 0 {
        (1_u64 << 63) + 1
    } else {
        x.to_bits() + 1
    };
    f64::from_bits(bits)
}

fn ulp(v: f64) -> f64 {
    (next_up(v) - v).abs()
}

/// Route P: on a grid of 40 pressures the demand rises and stays in `[0, required]`.
#[test]
fn demand_rises_with_pressure_and_stays_in_range() {
    let required = 1.0_f64;
    let p_min = 2.0_f64;
    let p_required = 10.0_f64;
    let start = p_min - 1.0;
    let end = p_required + 1.0;
    let spacing = (end - start) / 39.0;
    let slack = 4.0 * ulp(required);
    for exponent in [0.5_f64, 1.0, 2.0] {
        let mut previous: Option<f64> = None;
        for i in 0_u32..40 {
            let pressure = start + f64::from(i) * spacing;
            let [q, _] = pressure_demand(required, p_min, p_required, pressure, exponent).unwrap();
            assert!(q >= 0.0, "{exponent} {pressure} {q}");
            assert!(q <= required + slack, "{exponent} {pressure} {q}");
            if let Some(prev) = previous {
                assert!(q + slack >= prev, "{exponent} {prev} then {q}");
            }
            if i == 0 {
                assert_eq!(q.to_bits(), 0.0_f64.to_bits());
            }
            if i == 39 {
                assert_eq!(q.to_bits(), required.to_bits());
            }
            previous = Some(q);
        }
    }
}

/// Route P: the demand at each limit and one ulp beside it differ by at most 4 ulps of
/// `required`. Exponents are at least 1, so the slope at the lower limit is finite.
#[test]
fn demand_is_continuous_at_both_limits() {
    assert_eq!(next_up(1.0).to_bits(), 1.0_f64.to_bits() + 1);
    assert_eq!(next_down(1.0).to_bits(), 1.0_f64.to_bits() - 1);
    assert_eq!(next_up(0.0).to_bits(), 1);
    assert_eq!(next_up(-2.0).to_bits(), (-2.0_f64).to_bits() - 1);
    assert_eq!(next_down(-2.0).to_bits(), (-2.0_f64).to_bits() + 1);
    let bands = [(0.0_f64, 10.0_f64), (2.0, 18.0), (-2.0, 6.0)];
    for (p_min, p_required) in bands {
        for exponent in [1.0_f64, 2.0] {
            let required = 1.0_f64;
            let limit = 4.0 * ulp(required);
            for p in [p_min, p_required] {
                let [q, _] = pressure_demand(required, p_min, p_required, p, exponent).unwrap();
                let mut samples = [q, q, q];
                for (n, neighbor) in [next_down(p), next_up(p)].into_iter().enumerate() {
                    let [qn, _] =
                        pressure_demand(required, p_min, p_required, neighbor, exponent).unwrap();
                    assert!(
                        (q - qn).abs() <= limit,
                        "{exponent} {p} {neighbor} {q} {qn}"
                    );
                    samples[n + 1] = qn;
                }
                let span =
                    samples.into_iter().fold(q, f64::max) - samples.into_iter().fold(q, f64::min);
                assert!(span <= limit, "{exponent} {p} span {span:e}");
            }
        }
    }
}

/// Route P: the emitter flow and its slope are exactly 0 for `pressure <= 0`.
#[test]
fn emitter_flow_and_slope_are_zero_at_and_below_zero() {
    for pressure in [-40.0_f64, -1.0, -1.0e-20, -0.0, 0.0] {
        for exponent in [0.5_f64, 1.0, 2.0] {
            let [q, slope] = emitter_flow(0.03, exponent, pressure).unwrap();
            assert_eq!(
                (q.to_bits(), slope.to_bits()),
                (0.0_f64.to_bits(), 0.0_f64.to_bits()),
                "{pressure} {exponent}"
            );
        }
    }
}

/// Route P: the slope equals a central difference within `1e-6` relative, at 5 inner
/// pressures, for the emitter and for the demand.
#[test]
fn slope_matches_a_central_difference() {
    for pressure in [0.2_f64, 0.8, 1.5, 4.0, 12.0] {
        let h = 1.0e-6 * pressure;
        let [_, slope] = emitter_flow(0.04, 1.5, pressure).unwrap();
        let [above, _] = emitter_flow(0.04, 1.5, pressure + h).unwrap();
        let [below, _] = emitter_flow(0.04, 1.5, pressure - h).unwrap();
        let diff = (above - below) / (2.0 * h);
        assert!(rel(slope, diff) < 1e-6, "{pressure} {slope} {diff}");
    }
    let required = 0.25_f64;
    let p_min = 1.0_f64;
    let p_required = 9.0_f64;
    for i in 1_u32..=5 {
        let pressure = p_min + (p_required - p_min) * f64::from(i) / 6.0;
        let h = 1.0e-6 * pressure;
        let [_, slope] = pressure_demand(required, p_min, p_required, pressure, 1.5).unwrap();
        let [above, _] = pressure_demand(required, p_min, p_required, pressure + h, 1.5).unwrap();
        let [below, _] = pressure_demand(required, p_min, p_required, pressure - h, 1.5).unwrap();
        let diff = (above - below) / (2.0 * h);
        assert!(rel(slope, diff) < 1e-6, "{pressure} {slope} {diff}");
    }
}

/// Route P: `f32` values agree with `f64` within `1e-5` relative.
#[test]
fn f32_agrees_with_f64() {
    for (coefficient, exponent, pressure) in [
        (0.25_f64, 0.5, 0.0),
        (0.25, 0.5, 0.25),
        (0.5, 1.0, 2.0),
        (0.25, 2.0, 4.0),
        (0.5, 1.5, 1.0),
    ] {
        let [q, slope] = emitter_flow(coefficient, exponent, pressure).unwrap();
        let [q32, slope32] =
            emitter_flow(narrow(coefficient), narrow(exponent), narrow(pressure)).unwrap();
        assert!(rel(f64::from(q32), q) < 1e-5, "{q32} {q}");
        assert!(rel(f64::from(slope32), slope) < 1e-5, "{slope32} {slope}");
    }
    for (required, p_min, p_required, pressure, exponent) in [
        (0.25_f64, 0.0, 8.0, -1.0, 0.5),
        (0.25, 0.0, 8.0, 0.0, 2.0),
        (0.25, 0.0, 8.0, 2.0, 0.5),
        (0.5, -2.0, 6.0, 2.0, 1.0),
        (0.25, 0.0, 4.0, 4.0, 2.0),
        (0.25, 0.0, 4.0, 8.0, 1.5),
    ] {
        let [q, slope] = pressure_demand(required, p_min, p_required, pressure, exponent).unwrap();
        let [q32, slope32] = pressure_demand(
            narrow(required),
            narrow(p_min),
            narrow(p_required),
            narrow(pressure),
            narrow(exponent),
        )
        .unwrap();
        assert!(rel(f64::from(q32), q) < 1e-5, "{q32} {q}");
        assert!(rel(f64::from(slope32), slope) < 1e-5, "{slope32} {slope}");
    }
}

fn invalid_name(r: Result<[f64; 2], Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

#[test]
fn emitter_errors_name_the_argument() {
    assert_eq!(invalid_name(emitter_flow(-1.0, 0.5, 1.0)), "coefficient");
    assert_eq!(
        invalid_name(emitter_flow(f64::INFINITY, 1.0, 1.0)),
        "coefficient"
    );
    assert_eq!(invalid_name(emitter_flow(1.0, 0.0, 1.0)), "exponent");
    assert_eq!(invalid_name(emitter_flow(1.0, f64::NAN, 1.0)), "exponent");
    assert_eq!(invalid_name(emitter_flow(1.0, 0.5, f64::NAN)), "pressure");
    assert_eq!(
        invalid_name(emitter_flow(-1.0, -2.0, f64::NAN)),
        "coefficient"
    );
    let [q, slope] = emitter_flow(0.0_f64, 1.0, 3.0).unwrap();
    assert_eq!(
        (q.to_bits(), slope.to_bits()),
        (0.0_f64.to_bits(), 0.0_f64.to_bits())
    );
    assert!(matches!(
        emitter_flow(1.0e200_f64, 2.0, 1.0e200),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        emitter_flow(1.0e20_f32, 2.0, 1.0e20),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn demand_errors_name_the_argument() {
    assert_eq!(
        invalid_name(pressure_demand(-0.1, 0.0, 10.0, 5.0, 0.5)),
        "required"
    );
    assert_eq!(
        invalid_name(pressure_demand(0.1, f64::NAN, 10.0, 5.0, 0.5)),
        "p_min"
    );
    assert_eq!(
        invalid_name(pressure_demand(0.1, 5.0, 5.0, 5.0, 0.5)),
        "p_required"
    );
    assert_eq!(
        invalid_name(pressure_demand(0.1, 6.0, 5.0, 5.0, 0.5)),
        "p_required"
    );
    assert_eq!(
        invalid_name(pressure_demand(0.1, 0.0, f64::INFINITY, 5.0, 0.5)),
        "p_required"
    );
    assert_eq!(
        invalid_name(pressure_demand(0.1, 0.0, 10.0, f64::INFINITY, 0.5)),
        "pressure"
    );
    assert_eq!(
        invalid_name(pressure_demand(0.1, 0.0, 10.0, 5.0, 0.0)),
        "exponent"
    );
    assert_eq!(
        invalid_name(pressure_demand(-1.0, f64::NAN, 1.0, f64::NAN, 0.0)),
        "required"
    );
    let [q, slope] = pressure_demand(0.0_f64, 0.0, 1.0, 0.25, 2.0).unwrap();
    assert_eq!(
        (q.to_bits(), slope.to_bits()),
        (0.0_f64.to_bits(), 0.0_f64.to_bits())
    );
    assert!(matches!(
        pressure_demand(1.0e300_f64, 0.0, 1.0, 1.0e-300, 0.5),
        Err(Error::NoValue { .. })
    ));
}

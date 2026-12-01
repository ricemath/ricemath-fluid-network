//! Tests of the pump head curves: replay of every fixture row (routes O, X and P)
//! and the route P properties (the curve through its points, a falling gain, speed 1,
//! the slope at zero flow, and the stable three-point exponent).

mod common;

use ricemath_fluid_network::pump::{pump_curve_one_point, pump_curve_three_points, pump_gain};
use ricemath_fluid_network::{Error, Float};

fn rel(got: f64, oracle: f64) -> f64 {
    (got - oracle).abs() / oracle.abs().max(f64::MIN_POSITIVE)
}

/// Distance in `to_bits` of two same-sign finite values (the ulp gap).
fn ulps(a: f64, b: f64) -> u64 {
    a.to_bits().abs_diff(b.to_bits())
}

#[test]
fn pump_curve_one_point_replays_f64() {
    let r = common::replay::<f64, _>("pump_curve_one_point", |a| {
        pump_curve_one_point(a[1], a[2]).map(|v| common::at(v, a[0]))
    });
    assert_eq!(r.counts(), (38, 2, 0));
}

#[test]
fn pump_curve_one_point_replays_f32() {
    let r = common::replay::<f32, _>("pump_curve_one_point", |a| {
        pump_curve_one_point(a[1], a[2]).map(|v| common::at(v, a[0]))
    });
    assert_eq!(r.counts(), (38, 2, 0));
}

#[test]
fn pump_curve_three_points_replays_f64() {
    let r = common::replay::<f64, _>("pump_curve_three_points", |a| {
        pump_curve_three_points([[a[1], a[2]], [a[3], a[4]], [a[5], a[6]]])
            .map(|v| common::at(v, a[0]))
    });
    assert_eq!(r.counts(), (18, 3, 0));
}

#[test]
fn pump_curve_three_points_replays_f32() {
    let r = common::replay::<f32, _>("pump_curve_three_points", |a| {
        pump_curve_three_points([[a[1], a[2]], [a[3], a[4]], [a[5], a[6]]])
            .map(|v| common::at(v, a[0]))
    });
    assert_eq!(r.counts(), (18, 3, 0));
}

#[test]
fn pump_gain_replays_f64() {
    let r = common::replay::<f64, _>("pump_gain", |a| {
        pump_gain([a[1], a[2], a[3]], a[4], a[5]).map(|v| common::at(v, a[0]))
    });
    assert_eq!(r.counts(), (97, 7, 45));
}

#[test]
fn pump_gain_replays_f32() {
    let r = common::replay::<f32, _>("pump_gain", |a| {
        pump_gain([a[1], a[2], a[3]], a[4], a[5]).map(|v| common::at(v, a[0]))
    });
    assert_eq!(r.counts(), (97, 7, 45));
}

/// Route P: a three-point curve meets each point within `1e-12` of the shutoff head, and a
/// one-point curve meets its design point.
#[test]
fn curve_passes_through_its_points() {
    let sets = [
        [[0.0, 50.0], [0.05, 40.0], [0.1, 10.0]],
        [[0.0, 100.0], [0.02, 95.0], [0.04, 60.0]],
        [[0.0, 30.0], [0.1, 20.0], [0.10001, 19.999]],
        [[0.0, 8.0], [0.001, 7.5], [0.003, 0.0]],
        [[0.0, 60.0], [0.01, 30.0], [0.05, 20.0]],
    ];
    for points in sets {
        let [shutoff, coefficient, exponent] = pump_curve_three_points(points).unwrap();
        for [flow, head] in points {
            let on_curve = shutoff - coefficient * flow.powf(exponent);
            let gap = (on_curve - head).abs();
            assert!(
                gap <= 1e-12 * shutoff,
                "{points:?} q={flow} h={head} got {on_curve} gap {gap}"
            );
        }
    }
    for (flow, head) in [
        (1e-4, 0.5),
        (0.01, 30.0),
        (0.05, 120.0),
        (2.0, 0.5),
        (1.0, 3.0),
    ] {
        let [shutoff, coefficient, exponent] = pump_curve_one_point(flow, head).unwrap();
        let on_curve = shutoff - coefficient * flow.powf(exponent);
        assert!(
            (on_curve - head).abs() <= 1e-12 * shutoff,
            "design ({flow}, {head}) got {on_curve}"
        );
        let at_shutoff = shutoff - coefficient * 0.0_f64.powf(exponent);
        assert!((at_shutoff - shutoff).abs() <= 1e-12 * shutoff);
        let twice = flow + flow;
        let at_twice = shutoff - coefficient * twice.powf(exponent);
        assert!(
            at_twice.abs() <= 1e-12 * shutoff,
            "twice flow {twice} head {at_twice}"
        );
    }
}

/// Route P: the head gain falls as the flow rises, on a grid of 20 flows.
#[test]
fn gain_falls_with_flow() {
    let mut flow = 0.0_f64;
    let mut previous = f64::MAX;
    for _ in 0..20 {
        let [head, slope] = pump_gain([40.0, 4000.0, 2.0], 1.0, flow).unwrap();
        assert!(
            head < previous,
            "q={flow}: {head} then not below {previous}"
        );
        assert!(slope <= 0.0, "q={flow}: slope {slope}");
        previous = head;
        flow += 0.005;
    }
    let mut flow_slow = 0.0_f64;
    let mut previous_slow = f64::MAX;
    for _ in 0..20 {
        let [head, slope] = pump_gain([60.0, 1500.0, 1.5], 0.6, flow_slow).unwrap();
        assert!(head < previous_slow, "q={flow_slow}: {head}");
        assert!(slope <= 0.0);
        previous_slow = head;
        flow_slow += 0.004;
    }
}

/// Route P: relative speed 1 reproduces the curve `h0 - r q^c` and its slope within 4 ulps.
#[test]
fn speed_one_is_the_curve() {
    let curves = [
        [40.0_f64, 4000.0, 2.0],
        [60.0, 1500.0, 1.5],
        [30.0, 25.0, 1.0],
        [20.0, 12.0, 2.5],
    ];
    let flows = [0.0_f64, 1e-6, 1e-4, 0.01, 0.02, 0.05];
    for curve in curves {
        let [shutoff, coefficient, exponent] = curve;
        for flow in flows {
            let [head, slope] = pump_gain(curve, 1.0, flow).unwrap();
            let on_curve = shutoff - coefficient * Float::powf(flow, exponent);
            let on_slope = -(exponent * coefficient * Float::powf(flow, exponent - 1.0));
            assert!(
                ulps(head, on_curve) <= 4,
                "h {head} vs {on_curve} ulps {} curve {curve:?} q={flow}",
                ulps(head, on_curve)
            );
            assert!(
                ulps(slope, on_slope) <= 4,
                "g {slope} vs {on_slope} ulps {} curve {curve:?} q={flow}",
                ulps(slope, on_slope)
            );
        }
    }
}

/// Route P: the slope at `q = 0` is 0 when `c > 1`, and `Error::NoValue` when `c < 1`.
#[test]
fn slope_at_zero_flow() {
    for (curve, speed) in [
        ([40.0_f64, 4000.0, 2.0], 1.0),
        ([60.0, 1500.0, 1.5], 0.6),
        ([8.0, 3.0, 3.0], 1.25),
    ] {
        let [_, slope] = pump_gain(curve, speed, 0.0).unwrap();
        assert_eq!(
            slope.abs().to_bits(),
            0,
            "{curve:?} speed {speed} slope {slope}"
        );
    }
    assert!(matches!(
        pump_gain([20.0, 12.0, 0.8], 1.0, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        pump_gain([20.0, 12.0, 0.8], 0.6, 0.0),
        Err(Error::NoValue { .. })
    ));
    let [head, slope] = pump_gain([12.0_f64, 0.0, 1.5], 2.0, 0.4).unwrap();
    assert_eq!(head.to_bits(), 48.0_f64.to_bits());
    assert_eq!(slope.abs().to_bits(), 0);
}

/// Route P: flows 0.1 and 0.10001 keep the exponent within `1e-9` of the f64 fixture.
#[test]
fn close_flows_keep_the_exponent() {
    let mark = 0.10001_f64.to_bits();
    let oracle = common::rows::<f64>()
        .into_iter()
        .find(|row| {
            row.function == "pump_curve_three_points"
                && row.error.is_none()
                && row.args.len() == 7
                && row.args[0].to_bits() == 2.0_f64.to_bits()
                && row.args[5].to_bits() == mark
        })
        .expect("close-flow exponent row")
        .o;
    let [_, _, exponent] =
        pump_curve_three_points([[0.0, 30.0], [0.1, 20.0], [0.10001, 19.999]]).unwrap();
    assert!(
        rel(exponent, oracle) < 1e-9,
        "exponent {exponent} oracle {oracle} rel {}",
        rel(exponent, oracle)
    );
}

#[test]
fn one_point_input_errors_name_the_argument() {
    let name3 = |r: Result<[f64; 3], Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    };
    assert_eq!(name3(pump_curve_one_point(0.0, 10.0)), "flow");
    assert_eq!(name3(pump_curve_one_point(-1.0, 10.0)), "flow");
    assert_eq!(name3(pump_curve_one_point(f64::INFINITY, 1.0)), "flow");
    assert_eq!(name3(pump_curve_one_point(0.1, f64::NAN)), "head");
    assert_eq!(name3(pump_curve_one_point(0.1, 0.0)), "head");
    assert_eq!(name3(pump_curve_one_point(0.1, f64::NEG_INFINITY)), "head");
}

#[test]
fn three_point_input_errors_name_the_argument() {
    let name3 = |r: Result<[f64; 3], Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    };
    let bad_points = [
        [[0.1, 50.0], [0.05, 40.0], [0.1, 10.0]],
        [[0.0, 50.0], [0.1, 40.0], [0.05, 10.0]],
        [[0.0, 50.0], [0.05, 60.0], [0.1, 10.0]],
        [[0.0, 10.0], [0.1, 10.0], [0.2, 0.0]],
        [[0.0, 10.0], [0.1, 5.0], [0.2, -1.0]],
        [[f64::NAN, 1.0], [0.1, 0.5], [0.2, 0.0]],
        [[0.0, f64::INFINITY], [0.1, 0.5], [0.2, 0.0]],
        [[-0.0, 4.0], [0.0, 3.0], [1.0, 1.0]],
    ];
    for points in bad_points {
        assert_eq!(name3(pump_curve_three_points(points)), "points");
    }
}

#[test]
fn gain_input_errors_name_the_argument() {
    let name2 = |r: Result<[f64; 2], Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    };
    assert_eq!(name2(pump_gain([0.0, 1.0, 2.0], 1.0, 0.1)), "curve");
    assert_eq!(name2(pump_gain([-1.0, 1.0, 2.0], 1.0, 0.1)), "curve");
    assert_eq!(name2(pump_gain([10.0, -1.0, 2.0], 1.0, 0.1)), "curve");
    assert_eq!(name2(pump_gain([10.0, f64::NAN, 2.0], 1.0, 0.1)), "curve");
    assert_eq!(name2(pump_gain([10.0, 1.0, 0.0], 1.0, 0.1)), "curve");
    assert_eq!(
        name2(pump_gain([10.0, 1.0, f64::INFINITY], 1.0, 0.1)),
        "curve"
    );
    assert_eq!(name2(pump_gain([10.0, 1.0, 2.0], 0.0, 0.1)), "speed");
    assert_eq!(name2(pump_gain([10.0, 1.0, 2.0], f64::NAN, 0.1)), "speed");
    assert_eq!(name2(pump_gain([10.0, 1.0, 2.0], 1.0, -0.1)), "q");
    assert_eq!(name2(pump_gain([10.0, 1.0, 2.0], 1.0, f64::NAN)), "q");
    assert_eq!(name2(pump_gain([0.0, -1.0, 0.0], 0.0, -1.0)), "curve");
    assert_eq!(name2(pump_gain([10.0, 1.0, 2.0], -2.0, -1.0)), "speed");
}

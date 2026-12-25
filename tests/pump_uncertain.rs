//! Uncertainty forms of `pump_gain` and `pump_flow_at_head`: the gradient against central
//! differences of the plain call, correlation, and the near-limit warning.

use ricemath_fluid_network::pump::{
    pump_flow_at_head, pump_flow_at_head_propagate, pump_gain, pump_gain_propagate,
};
use ricemath_fluid_network::uncertain::Warning;

// Test numbers.
const X: [f64; 5] = [40.0, 900.0, 1.8, 0.9, 0.03];
const XI: [f64; 5] = [40.0, 900.0, 1.8, 0.9, 25.0];

fn plain_gain(x: [f64; 5]) -> [f64; 2] {
    pump_gain([x[0], x[1], x[2]], x[3], x[4]).unwrap()
}
fn plain_inverse(x: [f64; 5]) -> [f64; 2] {
    pump_flow_at_head([x[0], x[1], x[2]], x[3], x[4]).unwrap()
}

fn check(f: fn([f64; 5]) -> [f64; 2], x: [f64; 5], grads: [[f64; 5]; 2]) {
    for i in 0..5 {
        let h = x[i] * 1e-6;
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let (fa, fb) = (f(a), f(b));
        for k in 0..2 {
            let num = (fa[k] - fb[k]) / (2.0 * h);
            let tol = 1e-5 * num.abs().max(grads[k][i].abs()) + 1e-12;
            assert!(
                (num - grads[k][i]).abs() <= tol,
                "output {k} input {i}: {num} {}",
                grads[k][i]
            );
        }
    }
}

fn grads(
    o: [ricemath_fluid_network::uncertain::Output<
        ricemath_fluid_network::uncertain::Propagated<f64, 5>,
    >; 2],
) -> [[f64; 5]; 2] {
    let [a, b] = o;
    [
        a.available().unwrap().gradient,
        b.available().unwrap().gradient,
    ]
}

#[test]
fn gain_gradient_matches_differences() {
    let o = pump_gain_propagate(X, [0.0; 5], None).unwrap();
    check(plain_gain, X, grads(o));
}

#[test]
fn inverse_gradient_matches_differences() {
    let o = pump_flow_at_head_propagate(XI, [0.0; 5], None).unwrap();
    check(plain_inverse, XI, grads(o));
}

#[test]
fn correlated_inputs_change_the_deviation() {
    let sd = [0.5, 10.0, 0.0, 0.0, 0.002];
    let id = [
        [1.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 1.0],
    ];
    let mut cor = id;
    cor[0][1] = 0.9;
    cor[1][0] = 0.9;
    let u0 = pump_gain_propagate(X, sd, Some(&id)).unwrap()[0]
        .available()
        .unwrap()
        .std_dev;
    let u1 = pump_gain_propagate(X, sd, Some(&cor)).unwrap()[0]
        .available()
        .unwrap()
        .std_dev;
    assert!(u0 > 0.0 && (u0 - u1).abs() > 1e-9);
    let sdi = [0.5, 10.0, 0.0, 0.0, 0.5];
    let v0 = pump_flow_at_head_propagate(XI, sdi, Some(&id)).unwrap()[0]
        .available()
        .unwrap()
        .std_dev;
    let v1 = pump_flow_at_head_propagate(XI, sdi, Some(&cor)).unwrap()[0]
        .available()
        .unwrap()
        .std_dev;
    assert!(v0 > 0.0 && (v0 - v1).abs() > 1e-9);
}

#[test]
fn near_shutoff_warns_and_zero_flow_warns() {
    // shutoff head is 0.81 * 40 = 32.4; head 32.3 with sd 0.1 is within 2 sd.
    let mut x = XI;
    x[4] = 32.3;
    let q = pump_flow_at_head_propagate(x, [0.0, 0.0, 0.0, 0.0, 0.1], None).unwrap()[0]
        .available()
        .unwrap();
    assert_eq!(q.warning, Some(Warning::NearLimit { input: "head" }));
    let mut g = X;
    g[4] = 0.0;
    g[2] = 2.0;
    let h = pump_gain_propagate(g, [0.0, 0.0, 0.0, 0.0, 0.01], None).unwrap()[0]
        .available()
        .unwrap();
    assert_eq!(h.warning, Some(Warning::NearLimit { input: "q" }));
}

#[test]
fn plain_errors_pass_through() {
    assert!(pump_flow_at_head_propagate([40.0, 900.0, 1.8, 1.0, 40.0], [0.0; 5], None).is_err());
    assert!(pump_gain_propagate([40.0, 900.0, 1.8, 1.0, -1.0], [0.0; 5], None).is_err());
}

/// Replays `tests/data/pump_uncertain_reference.tsv` (mpmath, `tools/oracle/pump_uncertain_reference.py`).
#[test]
fn gradients_match_the_reference_rows() {
    let text = include_str!("data/pump_uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        let list = |s: &str| -> Vec<f64> { s.split(',').map(|v| v.parse().unwrap()).collect() };
        let (x, g) = (list(c[2]), list(c[3]));
        let x: [f64; 5] = x.try_into().unwrap();
        let k: usize = c[1].parse().unwrap();
        let out = if c[0] == "pump_gain" {
            pump_gain_propagate(x, [0.0; 5], None)
        } else {
            pump_flow_at_head_propagate(x, [0.0; 5], None)
        }
        .unwrap();
        let got = out[k].available().unwrap().gradient;
        for (a, b) in got.iter().zip(&g) {
            assert!(
                (a - b).abs() <= 1e-9 * b.abs().max(1e-3) + 1e-12,
                "{line}: {a} {b}"
            );
        }
        let xf: [f32; 5] = c[2]
            .split(',')
            .map(|v| v.parse().unwrap())
            .collect::<Vec<f32>>()
            .try_into()
            .unwrap();
        let outf = if c[0] == "pump_gain" {
            pump_gain_propagate(xf, [0.0; 5], None)
        } else {
            pump_flow_at_head_propagate(xf, [0.0; 5], None)
        }
        .unwrap();
        for (a, b) in outf[k].available().unwrap().gradient.iter().zip(&g) {
            assert!(
                (f64::from(*a) - b).abs() <= 2e-3 * b.abs().max(1e-2),
                "{line}: f32 {a} {b}"
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 48);
}

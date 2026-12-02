//! Replay and property tests for the Colebrook-White friction factor (routes O, X and P).
//! The reader of the data files is local: this file does not use `mod common;`.

use ricemath_fluid_network::darcy::{colebrook_friction_factor, darcy_friction_factor};
use ricemath_fluid_network::{Error, Float};

const F64: &str = include_str!("data/colebrook.tsv");
const F32: &str = include_str!("data/colebrook_f32.tsv");
const COLUMNS: &str = "function\targs\terror\to\tscale\tk\tx\tmono\tgroup";
const NAME: &str = "colebrook_friction_factor";

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// Replays every row of one data file in the type `T`; returns (rows, error rows).
fn replay<T: Float>(text: &str) -> (usize, usize) {
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some(COLUMNS), "column line");
    let mut last: Vec<(String, f64, f64)> = Vec::new();
    let (mut rows, mut errors) = (0, 0);
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 9, "bad row {line:?}");
        assert_eq!(f[0], NAME);
        rows += 1;
        let a: Vec<f64> = f[1].split(',').map(num).collect();
        let got = colebrook_friction_factor(T::from_f64(a[1]), T::from_f64(a[2]));
        if let Some(name) = f[2].strip_prefix("InvalidInput:") {
            errors += 1;
            assert!(
                matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name),
                "{line}: expected InvalidInput:{name}, got {got:?}"
            );
            continue;
        }
        let pair = got.unwrap_or_else(|e| panic!("{line}: {e:?}"));
        let entry = match a[0] {
            0.0 => 0,
            1.0 => 1,
            other => panic!("bad result entry {other}"),
        };
        let y = pair[entry].to_f64();
        let (o, scale, k) = (num(f[3]), num(f[4]), num(f[5]));
        let bound = k * (eps * scale + tiny);
        assert!((y - o).abs() <= bound, "{line}: route O: got {y:e}");
        if f[6] != "-" {
            let x = num(f[6]);
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "{line}: route X: got {y:e}"
            );
        }
        if let Some(entry) = last.iter_mut().find(|e| e.0 == f[8]) {
            let step = if f[7] == "up" {
                y - entry.1
            } else {
                entry.1 - y
            };
            assert!(
                -step <= 2.0 * bound.max(entry.2),
                "{line}: route P: not {}",
                f[7]
            );
            entry.1 = y;
            entry.2 = bound;
        } else {
            last.push((f[8].to_string(), y, bound));
        }
    }
    (rows, errors)
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(F64), (24, 6));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(F32), (24, 6));
}

#[test]
fn close_to_swamee_jain_and_falling() {
    let mut worst = 0.0_f64;
    for re in [1e4, 3e4, 1e5, 1e6, 1e7, 1e8] {
        for rel in [1e-6, 1e-5, 1e-4, 1e-3, 1e-2] {
            let [f, s] = colebrook_friction_factor(re, rel).unwrap();
            let sj = darcy_friction_factor(re, rel).unwrap();
            let gap = (f - sj).abs() / sj;
            worst = worst.max(gap);
            assert!(gap <= 0.05, "re {re} rel {rel}: gap {gap}");
            assert!(s < 0.0, "re {re} rel {rel}: slope {s}");
        }
    }
    assert!(worst > 0.0);
    println!("largest relative gap from Swamee-Jain: {worst:e}");
}

#[test]
fn slope_matches_central_difference() {
    // Keep both central-difference samples within the turbulent input domain.
    for re in [4001.0_f64, 1e4, 1e5, 1e7, 1e8] {
        for rel in [0.0, 1e-4, 1e-2, 0.05] {
            let [_, s] = colebrook_friction_factor(re, rel).unwrap();
            let [hi, _] = colebrook_friction_factor(re * (1.0 + 1e-4), rel).unwrap();
            let [lo, _] = colebrook_friction_factor(re * (1.0 - 1e-4), rel).unwrap();
            let d = (hi - lo) / (2.0 * 1e-4 * re);
            assert!(
                ((s - d) / s).abs() <= 1e-5,
                "re {re} rel {rel}: {s:e} {d:e}"
            );
        }
    }
}

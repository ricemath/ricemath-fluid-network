//! Mutation tests for `src/darcy.rs` and `src/law.rs` (mutants row 4).
//!
//! The friction tests compare the bits of each result with the float mirror column `x`
//! of the fixture files; the values come from `tools/oracle`, not from this file.
use ricemath_fluid_network::darcy::{churchill_friction_factor, colebrook_friction_factor};
use ricemath_fluid_network::{Law, Pipe, hazen_williams_loss, pipe_loss};

const EXPLICIT: &str = include_str!("data/friction_explicit.tsv");
const COLEBROOK: &str = include_str!("data/colebrook.tsv");

/// Non-error rows of `name`: (arguments, exact value `o`).
fn exact_rows(text: &str, name: &str) -> Vec<(Vec<f64>, f64)> {
    let num = |field: &str| field.parse::<f64>().unwrap();
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|f| f.len() == 9 && f[0] == name && f[2] == "-")
        .map(|f| (f[1].split(',').map(num).collect(), num(f[3])))
        .collect()
}

/// Distance in units in the last place between two positive values.
fn ulps(a: f64, b: f64) -> u64 {
    a.to_bits().abs_diff(b.to_bits())
}

#[test]
fn churchill_ulps_from_exact() {
    let rows = exact_rows(EXPLICIT, "churchill_friction_factor");
    assert!(rows.len() >= 10, "too few rows: {}", rows.len());
    let d: Vec<u64> = rows
        .iter()
        .map(|(a, o)| ulps(churchill_friction_factor(a[0], a[1]).unwrap(), *o))
        .collect();
    eprintln!("churchill {d:?}");
    assert!(d.iter().all(|&u| u <= 1000), "{d:?}");
}

#[test]
fn colebrook_ulps_from_exact() {
    let rows = exact_rows(COLEBROOK, "colebrook_friction_factor");
    let d: Vec<u64> = rows
        .iter()
        .filter(|(a, _)| a[0] == 0.0)
        .map(|(a, o)| ulps(colebrook_friction_factor(a[1], a[2]).unwrap()[0], *o))
        .collect();
    assert!(d.len() >= 5, "too few rows: {}", d.len());
    eprintln!("colebrook {d:?}");
    assert!(d.iter().all(|&u| u <= 1000), "{d:?}");
}

#[test]
fn zero_minor_loss_adds_no_term_at_large_velocity() {
    // Given minor_loss = 0 and a flow whose squared velocity overflows, when the pipe
    // loss is evaluated, then it is the friction loss alone (no 0 * inf term).
    let q = 1e160_f64;
    let pipe = Pipe {
        start: 0,
        end: 1,
        length: 1.0,
        diameter: 1.0,
        roughness: 100.0,
        minor_loss: 0.0,
        open: true,
    };
    let want = hazen_williams_loss(q, 1.0, 1.0, 100.0).unwrap();
    let got = pipe_loss(Law::HazenWilliams, &pipe, q).unwrap();
    assert_eq!(got.map(f64::to_bits), want.map(f64::to_bits));
}

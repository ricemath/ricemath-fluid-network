//! Mutation tests for `src/darcy.rs` and `src/law.rs` (mutants row 4).
//!
//! The friction tests compare the bits of each result with the float mirror column `x`
//! of the fixture files; the values come from `tools/oracle`, not from this file.
use ricemath_fluid_network::darcy::{churchill_friction_factor, colebrook_friction_factor};
use ricemath_fluid_network::{Law, Pipe, hazen_williams_loss, pipe_loss};

const EXPLICIT: &str = include_str!("data/friction_explicit.tsv");
const COLEBROOK: &str = include_str!("data/colebrook.tsv");

/// Rows of `name` with a float mirror value: (arguments, mirror value).
fn mirror_rows(text: &str, name: &str) -> Vec<(Vec<f64>, f64)> {
    let num = |field: &str| field.parse::<f64>().unwrap();
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|f| f.len() == 9 && f[0] == name && f[2] == "-" && f[6] != "-")
        .map(|f| (f[1].split(',').map(num).collect(), num(f[6])))
        .collect()
}

#[test]
fn churchill_matches_float_mirror_bits() {
    // Given every Churchill fixture row with a mirror value, when evaluating in f64,
    // then the result bits equal the mirror bits.
    let rows = mirror_rows(EXPLICIT, "churchill_friction_factor");
    assert!(rows.len() >= 10, "too few rows: {}", rows.len());
    for (args, x) in rows {
        let got = churchill_friction_factor(args[0], args[1]).unwrap();
        assert_eq!(got.to_bits(), x.to_bits(), "{args:?}: got {got:e}, mirror {x:e}");
    }
}

#[test]
fn colebrook_matches_float_mirror_bits() {
    // Given every Colebrook fixture row with a mirror value, when evaluating in f64,
    // then the bits of the selected entry equal the mirror bits.
    let rows = mirror_rows(COLEBROOK, "colebrook_friction_factor");
    assert!(rows.len() >= 5, "too few rows: {}", rows.len());
    for (args, x) in rows {
        let pair = colebrook_friction_factor(args[1], args[2]).unwrap();
        let got = if args[0] == 0.0 { pair[0] } else { pair[1] };
        assert_eq!(got.to_bits(), x.to_bits(), "{args:?}: got {got:e}, mirror {x:e}");
    }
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

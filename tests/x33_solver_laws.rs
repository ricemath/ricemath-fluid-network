//! Tests of the X33 functions: reference values are computed here from the published formulas
//! with `std` (route P) or from the dense solver of the crate; no number is a fixture.

use ricemath_fluid_network::law_variants::{darcy_weisbach_loss_cw, hazen_williams_loss_rhw};
use ricemath_fluid_network::linalg::ldlt_solve;
use ricemath_fluid_network::sparse::{PcgStop, sparse_pcg_solve};
use ricemath_fluid_network::{Error, hazen_williams_loss};

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs()
}

#[test]
fn rounded_hw_matches_its_formula_and_the_exact_form() {
    let (q, l, d, c) = (0.05_f64, 800.0, 0.2, 110.0);
    let [h, g] = hazen_williams_loss_rhw(q, l, d, c).unwrap();
    let want = 10.67 * l * q.powf(1.852) / (c.powf(1.852) * d.powf(4.87));
    assert!(rel(h, want) < 1e-13);
    assert!(rel(g, 1.852 * want / q) < 1e-13);
    let [he, _] = hazen_williams_loss(q, l, d, c).unwrap();
    assert!(rel(h, he) < 0.01);
    let [hn, _] = hazen_williams_loss_rhw(-q, l, d, c).unwrap();
    assert_eq!(hn, -h);
    let [h0, g0] = hazen_williams_loss_rhw(0.0_f64, l, d, c).unwrap();
    assert_eq!((h0, g0), (0.0, 0.0));
}

#[test]
fn rounded_hw_errors() {
    let name = |r: Result<[f64; 2], Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    };
    assert_eq!(name(hazen_williams_loss_rhw(f64::NAN, 1.0, 1.0, 1.0)), "q");
    assert_eq!(name(hazen_williams_loss_rhw(1.0, 0.0, 1.0, 1.0)), "length");
    assert_eq!(
        name(hazen_williams_loss_rhw(1.0, 1.0, -1.0, 1.0)),
        "diameter"
    );
    assert_eq!(name(hazen_williams_loss_rhw(1.0, 1.0, 1.0, 0.0)), "c");
}

/// Residual of the Colebrook-White equation `1/sqrt(f) + 2 log10(rel/3.7 + 2.51/(Re sqrt(f)))`.
fn cw_residual(f: f64, re: f64, rel: f64) -> f64 {
    let y = 1.0 / f.sqrt();
    y + 2.0 * (rel / 3.7 + 2.51 * y / re).log10()
}

#[test]
fn colebrook_loss_satisfies_the_equation_and_its_slope() {
    let (l, d, k, nu) = (500.0_f64, 0.3, 1e-4, 1e-6);
    let area = core::f64::consts::PI * d * d / 4.0;
    for q in [0.05_f64, 0.1, 0.4] {
        let [h, g] = darcy_weisbach_loss_cw(q, l, d, k, nu).unwrap();
        let v = q / area;
        let re = v * d / nu;
        let f = h * 2.0 * 9.806_65 * d / (l * v * v);
        assert!(cw_residual(f, re, k / d).abs() < 1e-9, "q {q}");
        let eps = q * 1e-6;
        let [hp, _] = darcy_weisbach_loss_cw(q + eps, l, d, k, nu).unwrap();
        let [hm, _] = darcy_weisbach_loss_cw(q - eps, l, d, k, nu).unwrap();
        assert!(rel(g, (hp - hm) / (2.0 * eps)) < 1e-5, "slope {q}");
    }
}

#[test]
fn colebrook_loss_is_continuous_and_checks_input() {
    let (l, d, k, nu) = (100.0_f64, 0.1, 1e-4, 1e-6);
    let area = core::f64::consts::PI * d * d / 4.0;
    let q_of = |re: f64| re * nu * area / d;
    for re in [2000.0_f64, 4000.0] {
        let [a, _] = darcy_weisbach_loss_cw(q_of(re * (1.0 - 1e-9)), l, d, k, nu).unwrap();
        let [b, _] = darcy_weisbach_loss_cw(q_of(re * (1.0 + 1e-9)), l, d, k, nu).unwrap();
        assert!(rel(a, b) < 1e-6, "re {re}");
    }
    let [h, g] = darcy_weisbach_loss_cw(q_of(1000.0), l, d, k, nu).unwrap();
    assert!(rel(g * q_of(1000.0), h) < 1e-12);
    assert!(matches!(
        darcy_weisbach_loss_cw(1.0_f64, 1.0, 1.0, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "viscosity",
            ..
        })
    ));
}

/// A symmetric positive definite system: a path with a diagonal shift and a few long links.
fn system(n: usize) -> (Vec<usize>, Vec<usize>, Vec<f64>, Vec<f64>) {
    let mut dense = vec![0.0_f64; n * n];
    for i in 0..n {
        dense[i * n + i] = 3.0 + fl(i % 5);
        if i + 1 < n {
            dense[i * n + i + 1] = -1.0;
            dense[(i + 1) * n + i] = -1.0;
        }
        if i + 7 < n && i % 3 == 0 {
            dense[i * n + i + 7] = -0.5;
            dense[(i + 7) * n + i] = -0.5;
        }
    }
    let (mut rp, mut col, mut val) = (vec![0usize], vec![], vec![]);
    for i in 0..n {
        for j in 0..n {
            if dense[i * n + j] != 0.0 {
                col.push(j);
                val.push(dense[i * n + j]);
            }
        }
        rp.push(col.len());
    }
    let b = (0..n).map(|i| 1.0 + (fl(i) * 0.37).sin()).collect();
    (rp, col, val, b)
}

#[test]
fn pcg_matches_the_dense_solver() {
    let n = 40;
    let (rp, col, val, b) = system(n);
    let mut dense = vec![0.0_f64; n * n];
    for i in 0..n {
        for k in rp[i]..rp[i + 1] {
            dense[i * n + col[k]] = val[k];
        }
    }
    let mut want = b.clone();
    ldlt_solve(&mut dense, &mut want).unwrap();
    let mut x = vec![0.0_f64; n];
    let mut work = vec![0.0_f64; 4 * n];
    let stop = PcgStop {
        tol: 1e-13,
        max_iter: 200,
    };
    let it = sparse_pcg_solve(&rp, &col, &val, &b, &mut x, &mut work, stop).unwrap();
    assert!(it > 0 && it <= n + 5);
    for i in 0..n {
        assert!((x[i] - want[i]).abs() < 1e-10, "row {i}");
    }
    // A solved start needs no iteration; a zero right side gives zero.
    assert_eq!(
        sparse_pcg_solve(&rp, &col, &val, &b, &mut x, &mut work, stop).unwrap(),
        0
    );
    let zero = vec![0.0_f64; n];
    let mut x0 = vec![0.0_f64; n];
    assert_eq!(
        sparse_pcg_solve(&rp, &col, &val, &zero, &mut x0, &mut work, stop).unwrap(),
        0
    );
}

#[test]
fn pcg_errors() {
    let (rp, col, val, b) = system(10);
    let mut x = vec![0.0_f64; 10];
    let mut work = vec![0.0_f64; 40];
    let stop = PcgStop {
        tol: 1e-12,
        max_iter: 100,
    };
    let name = |r: Result<usize, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    };
    assert_eq!(
        name(sparse_pcg_solve(
            &rp[1..],
            &col,
            &val,
            &b,
            &mut x,
            &mut work,
            stop
        )),
        "row_ptr"
    );
    assert_eq!(
        name(sparse_pcg_solve(
            &rp,
            &col[1..],
            &val,
            &b,
            &mut x,
            &mut work,
            stop
        )),
        "col"
    );
    assert_eq!(
        name(sparse_pcg_solve(
            &rp,
            &col,
            &val[1..],
            &b,
            &mut x,
            &mut work,
            stop
        )),
        "val"
    );
    let short = &mut work[..39];
    assert_eq!(
        name(sparse_pcg_solve(&rp, &col, &val, &b, &mut x, short, stop)),
        "work"
    );
    let bad = PcgStop {
        tol: 0.0,
        max_iter: 100,
    };
    assert_eq!(
        name(sparse_pcg_solve(
            &rp, &col, &val, &b, &mut x, &mut work, bad
        )),
        "tol"
    );
    let one = PcgStop {
        tol: 1e-30,
        max_iter: 1,
    };
    assert_eq!(
        sparse_pcg_solve(&rp, &col, &val, &b, &mut x, &mut work, one),
        Err(Error::NoConvergence { iterations: 1 })
    );
    let neg: Vec<f64> = val.iter().map(|v| -v).collect();
    assert_eq!(
        name(sparse_pcg_solve(
            &rp, &col, &neg, &b, &mut x, &mut work, stop
        )),
        "val"
    );
}

/// A small index as `f64`.
fn fl(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

//! Tests of the X33 functions: reference values are computed here from the published formulas
//! with `std` (route P) or from the dense solver of the crate; no number is a fixture.

use core::f64::consts::PI;
use ricemath_fluid_network::law_variants::{darcy_weisbach_loss_cw, hazen_williams_loss_rhw};
use ricemath_fluid_network::linalg::ldlt_solve;
use ricemath_fluid_network::sparse::{PcgStop, sparse_pcg_solve};
use ricemath_fluid_network::{Error, hazen_williams_loss};

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs()
}

fn bad<T>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(Error::NoConvergence { .. }) => "noconv",
        _ => "none",
    }
}

#[test]
fn rounded_hw_matches_its_formula_and_the_exact_form() {
    let (q, l, d, c) = (0.05_f64, 800.0, 0.2, 110.0);
    let [h, g] = hazen_williams_loss_rhw(q, l, d, c).unwrap();
    let want = 10.67 * l * q.powf(1.852) / (c.powf(1.852) * d.powf(4.87));
    assert!(rel(h, want) < 1e-13 && rel(g, 1.852 * want / q) < 1e-13);
    assert!(rel(h, hazen_williams_loss(q, l, d, c).unwrap()[0]) < 0.01);
    assert_eq!(hazen_williams_loss_rhw(-q, l, d, c).unwrap()[0], -h);
    assert_eq!(hazen_williams_loss_rhw(0.0_f64, l, d, c), Ok([0.0, 0.0]));
    assert_eq!(bad(hazen_williams_loss_rhw(1.0, 0.0, 1.0, 1.0)), "length");
    assert_eq!(bad(hazen_williams_loss_rhw(1.0, 1.0, 1.0, 0.0)), "c");
}

#[test]
fn colebrook_loss_satisfies_the_equation_slope_and_continuity() {
    let (l, d, k, nu) = (500.0_f64, 0.3, 1e-4, 1e-6);
    let area = PI * d * d / 4.0;
    let loss = |q: f64| darcy_weisbach_loss_cw(q, l, d, k, nu).unwrap();
    for q in [0.05_f64, 0.1, 0.4] {
        let [h, g] = loss(q);
        let (v, eps) = (q / area, q * 1e-6);
        let y = (l * v * v / (2.0 * 9.806_65 * d * h)).sqrt();
        // Colebrook-White: 1/sqrt(f) + 2 log10(k/(3.7 d) + 2.51/(Re sqrt(f))) = 0.
        assert!((y + 2.0 * (k / d / 3.7 + 2.51 * y * nu / (v * d)).log10()).abs() < 1e-9);
        assert!(rel(g, (loss(q + eps)[0] - loss(q - eps)[0]) / (2.0 * eps)) < 1e-5);
    }
    for re in [2000.0_f64, 4000.0] {
        let q_of = |re: f64| re * nu * area / d;
        assert!(
            rel(
                loss(q_of(re * (1.0 - 1e-9)))[0],
                loss(q_of(re * (1.0 + 1e-9)))[0]
            ) < 1e-6
        );
    }
    assert_eq!(
        bad(darcy_weisbach_loss_cw(1.0, 1.0, 1.0, 0.0, 0.0)),
        "viscosity"
    );
}

/// A small index as `f64`.
fn fl(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

/// A symmetric positive definite system: a path with a diagonal shift and a few long links.
fn system(n: usize) -> (Vec<usize>, Vec<usize>, Vec<f64>, Vec<f64>) {
    let (mut rp, mut col, mut val) = (vec![0usize], vec![], vec![]);
    for i in 0..n {
        for j in i.saturating_sub(7)..n.min(i + 8) {
            let v = match (i.abs_diff(j), i.min(j) % 3) {
                (0, _) => 3.0 + fl(i % 5),
                (1, _) => -1.0,
                (7, 0) => -0.5,
                _ => continue,
            };
            (col.push(j), val.push(v));
        }
        rp.push(col.len());
    }
    (
        rp,
        col,
        val,
        (0..n).map(|i| 1.0 + (fl(i) * 0.37).sin()).collect(),
    )
}

#[test]
fn pcg_matches_the_dense_solver_and_rejects_bad_input() {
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
    let (mut x, mut work) = (vec![0.0_f64; n], vec![0.0_f64; 4 * n]);
    let stop = PcgStop {
        tol: 1e-13,
        max_iter: 200,
    };
    let it = sparse_pcg_solve(&rp, &col, &val, &b, &mut x, &mut work, stop).unwrap();
    assert!(it > 0 && it <= n + 5);
    assert!(x.iter().zip(&want).all(|(a, w)| (a - w).abs() < 1e-10));
    let again = sparse_pcg_solve(&rp, &col, &val, &b, &mut x, &mut work, stop);
    assert_eq!(again, Ok(0)); // a solved start needs no iteration
    let neg: Vec<f64> = val.iter().map(|v| -v).collect();
    let one = PcgStop {
        tol: 1e-30,
        max_iter: 1,
    };
    let mut x = vec![0.0_f64; n];
    let mut run = |rp: &[usize], v: &[f64], w: usize, st| {
        bad(sparse_pcg_solve(
            rp,
            &col,
            v,
            &b,
            &mut x,
            &mut work[..w],
            st,
        ))
    };
    assert_eq!(run(&rp[1..], &val, 4 * n, stop), "row_ptr");
    assert_eq!(run(&rp, &neg, 4 * n, stop), "val");
    assert_eq!(run(&rp, &val, 4 * n - 1, stop), "work");
    assert_eq!(run(&rp, &val, 4 * n, one), "noconv");
}

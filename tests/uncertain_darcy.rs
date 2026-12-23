//! Tests of the uncertain forms of the friction factors, the Reynolds number and the
//! Darcy-Weisbach losses: gradients against a central difference of the plain function, the bits
//! of the value, exact inputs, seams (corner and jump) and the `near_limit` warning.

use ricemath_fluid_network::darcy::{
    churchill_friction_factor, churchill_friction_factor_propagate, churchill_friction_factor_u,
    colebrook_friction_factor, colebrook_friction_factor_propagate, colebrook_friction_factor_u,
    darcy_friction_factor, darcy_friction_factor_propagate, darcy_friction_factor_u,
    darcy_weisbach_loss, darcy_weisbach_loss_propagate, darcy_weisbach_loss_u,
    haaland_friction_factor, haaland_friction_factor_propagate, haaland_friction_factor_u,
    reynolds, reynolds_propagate, reynolds_u,
};
use ricemath_fluid_network::law_variants::{
    darcy_weisbach_loss_cw, darcy_weisbach_loss_cw_propagate, darcy_weisbach_loss_cw_u,
};
use ricemath_fluid_network::{Measured, Output, UncertainError, Warning};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * a.abs().max(b.abs()) + 1e-9
}

fn central<const N: usize>(f: &dyn Fn(&[f64; N]) -> f64, x: [f64; N], i: usize) -> f64 {
    let h = if x[i] == 0.0 { 1e-7 } else { 1e-5 * x[i].abs() };
    let (mut a, mut b) = (x, x);
    a[i] += h;
    b[i] -= h;
    (f(&a) - f(&b)) / (2.0 * h)
}

fn grad_ok<const N: usize>(f: &dyn Fn(&[f64; N]) -> f64, x: [f64; N], got: &[f64; N], tol: f64) {
    for (i, g) in got.iter().enumerate() {
        if x[i] == 0.0 {
            continue;
        }
        let want = central(f, x, i);
        assert!(close(*g, want, tol), "x {x:?} input {i}: {g} {want}");
    }
}

#[test]
fn single_output_gradients_match_the_plain_function() {
    for re in [500.0_f64, 1500.0, 2600.0, 3300.0, 5e3, 1e5, 1e7] {
        for rel in [1e-6, 1e-3, 0.05] {
            let x = [re, rel];
            let p = darcy_friction_factor_propagate(x, [0.0; 2], None).unwrap();
            assert_eq!(
                p.value.to_bits(),
                darcy_friction_factor(re, rel).unwrap().to_bits()
            );
            grad_ok(
                &|x| darcy_friction_factor(x[0], x[1]).unwrap(),
                x,
                &p.gradient,
                2e-5,
            );
            let p = churchill_friction_factor_propagate(x, [0.0; 2], None).unwrap();
            grad_ok(
                &|x| churchill_friction_factor(x[0], x[1]).unwrap(),
                x,
                &p.gradient,
                2e-5,
            );
            if re > 1e4 {
                let p = haaland_friction_factor_propagate(x, [0.0; 2], None).unwrap();
                let f = |x: &[f64; 2]| haaland_friction_factor(x[0], x[1]).unwrap();
                if rel > 0.0 {
                    grad_ok(&f, x, &p.gradient, 2e-5);
                } else {
                    assert!(close(p.gradient[0], central(&f, x, 0), 2e-5));
                    assert_eq!(p.gradient[1], 0.0);
                }
            }
        }
    }
}

#[test]
fn colebrook_gradients_and_slope_gradients_match() {
    for re in [4000.0_f64, 7e3, 1e5, 1e7] {
        for rel in [1e-6, 1e-3, 0.05] {
            let x = [re, rel];
            let [f, g] = colebrook_friction_factor_propagate(x, [0.0; 2], None).unwrap();
            let (f, g) = (f.available().unwrap(), g.available().unwrap());
            let plain = colebrook_friction_factor(re, rel).unwrap();
            assert_eq!(f.value.to_bits(), plain[0].to_bits());
            assert_eq!(g.value.to_bits(), plain[1].to_bits());
            if re > 4000.0 {
                grad_ok(
                    &|x| colebrook_friction_factor(x[0], x[1]).unwrap()[0],
                    x,
                    &f.gradient,
                    1e-5,
                );
                grad_ok(
                    &|x| colebrook_friction_factor(x[0], x[1]).unwrap()[1],
                    x,
                    &g.gradient,
                    1e-4,
                );
            }
        }
    }
}

#[test]
fn reynolds_and_loss_gradients_match_in_every_region() {
    let rx = [0.05_f64, 0.2, 1e-6];
    let p = reynolds_propagate(rx, [0.0; 3], None).unwrap();
    assert_eq!(
        p.value.to_bits(),
        reynolds(0.05_f64, 0.2, 1e-6).unwrap().to_bits()
    );
    grad_ok(
        &|x| reynolds(x[0], x[1], x[2]).unwrap(),
        rx,
        &p.gradient,
        1e-6,
    );
    for q in [1e-4_f64, -1e-4, 5e-4, -5e-4, 8e-4, 0.01, -0.01, 0.3] {
        let x = [q, 500.0, 0.3, 1e-4, 1e-6];
        for cw in [false, true] {
            let [h, g] = if cw {
                darcy_weisbach_loss_cw_propagate(x, [0.0; 5], None).unwrap()
            } else {
                darcy_weisbach_loss_propagate(x, [0.0; 5], None).unwrap()
            };
            let (h, g) = (h.available().unwrap(), g.available().unwrap());
            for (k, p) in [h, g].iter().enumerate() {
                let f = |x: &[f64; 5]| {
                    if cw {
                        darcy_weisbach_loss_cw(x[0], x[1], x[2], x[3], x[4]).unwrap()[k]
                    } else {
                        darcy_weisbach_loss(x[0], x[1], x[2], x[3], x[4]).unwrap()[k]
                    }
                };
                for (i, gi) in p.gradient.iter().enumerate() {
                    if i == 3 && (gi.abs() < 1e-30 || cw && q.abs() < 1e-3) {
                        continue;
                    }
                    let want = central(&f, x, i);
                    assert!(
                        close(*gi, want, 3e-4),
                        "cw {cw} q {q} k {k} i {i}: {gi} {want}"
                    );
                }
            }
        }
    }
}

#[test]
fn value_bits_exact_inputs_and_errors() {
    let m = |v: f32| Measured::new(v, 0.0).unwrap();
    let r = reynolds_u(m(0.05), m(0.2), m(1e-6)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        reynolds(0.05_f32, 0.2, 1e-6).unwrap().to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    let f = darcy_friction_factor_u(m(1e5), m(1e-3)).unwrap();
    assert_eq!(
        f.value.to_bits(),
        darcy_friction_factor(1e5_f32, 1e-3).unwrap().to_bits()
    );
    let c = churchill_friction_factor_u(m(1e5), m(1e-3)).unwrap();
    assert_eq!(c.std_dev, 0.0);
    let h = haaland_friction_factor_u(m(1e5), m(1e-3)).unwrap();
    assert_eq!(h.std_dev, 0.0);
    let [cf, _] = colebrook_friction_factor_u(m(1e5), m(1e-3)).unwrap();
    assert_eq!(cf.available().unwrap().std_dev, 0.0);
    let [l, _] = darcy_weisbach_loss_u(m(0.1), m(500.0), m(0.3), m(1e-4), m(1e-6)).unwrap();
    assert_eq!(l.available().unwrap().std_dev, 0.0);
    let [l, _] = darcy_weisbach_loss_cw_u(m(0.0), m(500.0), m(0.3), m(1e-4), m(1e-6)).unwrap();
    assert_eq!(l.available().unwrap().std_dev, 0.0);
    // an exact q = 0: the loss slope is the laminar constant
    let e = reynolds_propagate([0.05, 0.2, 1e-6], [0.0, -1.0, 0.0], None).unwrap_err();
    assert_eq!(e, UncertainError::InvalidStdDev { name: "diameter" });
    assert!(matches!(
        darcy_friction_factor_u(Measured::exact(-1.0_f64), Measured::exact(0.0)),
        Err(UncertainError::Plain(_))
    ));
    // reynolds at an exact q = 0 has no single slope: propagate says so
    let z = reynolds_propagate([0.0, 0.2, 1e-6], [0.0; 3], None);
    assert!(matches!(z, Err(UncertainError::NoOutput { .. })));
    let z = reynolds_u(
        Measured::exact(0.0_f64),
        Measured::exact(0.2),
        Measured::exact(1e-6),
    );
    assert_eq!(z.unwrap().std_dev, 0.0);
}

#[test]
fn corner_at_the_seams_gives_a_warning_and_the_jump_makes_the_slope_unavailable() {
    // friction factor near re = 2000: a corner (the value and the slope are continuous)
    let f = darcy_friction_factor_u(
        Measured::new(2050.0_f64, 100.0).unwrap(),
        Measured::new(1e-3, 0.0).unwrap(),
    )
    .unwrap();
    assert!(matches!(f.warning, Some(Warning::NearLimit { .. })));
    assert!(f.std_dev > 0.0);
    // far from the seam: no warning
    let f = darcy_friction_factor_u(
        Measured::new(1e5_f64, 100.0).unwrap(),
        Measured::new(1e-3, 0.0).unwrap(),
    )
    .unwrap();
    assert!(f.warning.is_none());
    // the loss with the Colebrook factor jumps in slope at re = 2000 and 4000
    let q = 2000.0 / (4.0 / (core::f64::consts::PI * 0.3 * 1e-6));
    let m = |v, s| Measured::new(v, s).unwrap();
    let [h, g] = darcy_weisbach_loss_cw_u(
        m(q, 0.1 * q),
        m(500.0, 0.0),
        m(0.3, 0.0),
        m(1e-4, 0.0),
        m(1e-6, 0.0),
    )
    .unwrap();
    assert!(matches!(h, Output::Available(u) if u.warning.is_some()));
    assert!(matches!(g, Output::Unavailable { .. }));
    // the Hermite loss has a continuous slope: both outputs are available
    let [h, g] = darcy_weisbach_loss_u(
        m(q, 0.1 * q),
        m(500.0, 0.0),
        m(0.3, 0.0),
        m(1e-4, 0.0),
        m(1e-6, 0.0),
    )
    .unwrap();
    assert!(h.is_available() && g.is_available());
}

#[test]
fn near_limit_for_each_range() {
    let m = |v, s| Measured::new(v, s).unwrap();
    let c = churchill_friction_factor_u(m(1e5_f64, 0.0), m(0.99, 0.01)).unwrap();
    assert_eq!(
        c.warning,
        Some(Warning::NearLimit {
            input: "rel_roughness"
        })
    );
    let c = haaland_friction_factor_u(m(1e5_f64, 0.0), m(0.001, 0.001)).unwrap();
    assert_eq!(
        c.warning,
        Some(Warning::NearLimit {
            input: "rel_roughness"
        })
    );
    let [f, _] = colebrook_friction_factor_u(m(4100.0_f64, 100.0), m(0.001, 0.0)).unwrap();
    assert_eq!(
        f.available().unwrap().warning,
        Some(Warning::NearLimit { input: "re" })
    );
    let r = reynolds_u(m(0.01_f64, 0.01), m(0.2, 0.0), m(1e-6, 0.0)).unwrap();
    assert!(r.warning.is_some() && r.std_dev > 0.0);
    let [h, _] = darcy_weisbach_loss_u(
        m(0.1_f64, 0.0),
        m(500.0, 0.0),
        m(0.3, 0.2),
        m(1e-4, 0.0),
        m(1e-6, 0.0),
    )
    .unwrap();
    assert_eq!(
        h.available().unwrap().warning,
        Some(Warning::NearLimit { input: "diameter" })
    );
}

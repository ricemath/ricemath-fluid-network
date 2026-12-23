//! Tests of the uncertain forms of the quality functions: bits, gradients against a central
//! difference of the plain function, warnings, corners and jumps.

use ricemath_fluid_network::quality::{
    bulk_decay, bulk_decay_propagate, bulk_decay_u, pipe_step_outlet_lag,
    pipe_step_outlet_lag_propagate, pipe_step_outlet_lag_u, pipe_travel_time,
    pipe_travel_time_propagate, tank_cmix_step, tank_cmix_step_propagate, tank_cmix_step_u,
    wall_rate_first_order, wall_rate_first_order_propagate, wall_rate_first_order_u,
};
use ricemath_fluid_network::{Measured, UncertainError, Warning};

fn grads<const N: usize>(f: &dyn Fn(&[f64; N]) -> f64, x: [f64; N], g: [f64; N]) {
    for (i, gi) in g.iter().enumerate() {
        let h = 1e-6 * x[i].abs().max(1e-3);
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let want = (f(&a) - f(&b)) / (2.0 * h);
        assert!(
            (gi - want).abs() <= 1e-5 * gi.abs().max(want.abs()).max(1e-12),
            "x {x:?} i {i}: {gi} {want}"
        );
    }
}

#[test]
fn gradients_and_bits() {
    let x = [2.0_f64, 0.001, 600.0];
    let p = bulk_decay_propagate(x, [0.0; 3], None).unwrap();
    assert_eq!(
        p.value.to_bits(),
        bulk_decay(x[0], x[1], x[2]).unwrap().to_bits()
    );
    assert_eq!(p.std_dev, 0.0);
    grads(&|v| bulk_decay(v[0], v[1], v[2]).unwrap(), x, p.gradient);

    let x = [1e-4, 2e-4, 0.05];
    let p = wall_rate_first_order_propagate(x, [0.0; 3], None).unwrap();
    grads(
        &|v| wall_rate_first_order(v[0], v[1], v[2]).unwrap(),
        x,
        p.gradient,
    );

    let x = [1000.0, 0.3, 0.05];
    let p = pipe_travel_time_propagate(x, [0.0; 3], None).unwrap();
    grads(
        &|v| pipe_travel_time(v[0], v[1], v[2]).unwrap(),
        x,
        p.gradient,
    );

    let f = |v: &[f64; 5]| pipe_step_outlet_lag(v[0], v[1], v[2], v[3], v[4]).unwrap();
    for x in [
        [2.0_f64, 1.0, 1e-5, 100.0, 50.0],
        [2.0, 1.0, 1e-5, 100.0, 150.0],
    ] {
        let p = pipe_step_outlet_lag_propagate(x, [0.0; 5], None).unwrap();
        assert_eq!(p.value.to_bits(), f(&x).to_bits());
        grads(&f, x, p.gradient);
    }

    let f = |v: &[f64; 6]| tank_cmix_step(v[0], v[1], v[2], v[3], v[4], v[5]).unwrap();
    for x in [
        [100.0_f64, 1.0, 2.0, 0.5, 0.3, 60.0],
        [100.0, 1.0, 2.0, 0.3, 0.5, 60.0],
    ] {
        let p = tank_cmix_step_propagate(x, [0.0; 6], None).unwrap();
        assert_eq!(p.value.to_bits(), f(&x).to_bits());
        grads(&f, x, p.gradient);
    }
}

#[test]
fn cmix_gradient_is_continuous_at_equal_flows() {
    let at_zero =
        tank_cmix_step_propagate([100.0_f64, 1.0, 2.0, 0.4, 0.4, 60.0], [0.0; 6], None).unwrap();
    let near =
        tank_cmix_step_propagate([100.0_f64, 1.0, 2.0, 0.4001, 0.4, 60.0], [0.0; 6], None).unwrap();
    for (a, b) in at_zero.gradient.iter().zip(near.gradient) {
        assert!(
            (a - b).abs() <= 1e-3 * a.abs().max(b.abs()).max(1e-12),
            "{a} {b}"
        );
    }
}

#[test]
fn near_limit_and_errors() {
    let r = bulk_decay_u(
        Measured::new(0.1_f64, 0.1).unwrap(),
        Measured::exact(0.001),
        Measured::exact(600.0),
    )
    .unwrap();
    assert_eq!(r.warning, Some(Warning::NearLimit { input: "c0" }));
    let e = bulk_decay_u(
        Measured::exact(1.0_f64),
        Measured::exact(0.001),
        Measured::exact(-1.0),
    );
    assert!(matches!(e, Err(UncertainError::Plain(_))));
    let w = wall_rate_first_order_u(
        Measured::exact(1e-4_f64),
        Measured::new(2e-4, 1.5e-4).unwrap(),
        Measured::exact(0.05),
    )
    .unwrap();
    assert_eq!(w.warning, Some(Warning::NearLimit { input: "kf" }));
}

fn lag(c_old: f64, time: f64) -> Result<ricemath_fluid_network::Uncertain<f64>, UncertainError> {
    pipe_step_outlet_lag_u(
        Measured::exact(c_old),
        Measured::exact(1.0),
        Measured::exact(1e-5),
        Measured::exact(100.0),
        Measured::new(time, 2.0).unwrap(),
    )
}

#[test]
fn outlet_lag_corner_and_jump() {
    // Equal concentrations: no step, a corner with a warning.
    assert!(lag(1.0, 99.0).unwrap().warning.is_some());
    // Different concentrations: a jump; the only output is unavailable.
    assert!(matches!(
        lag(2.0, 99.0),
        Err(UncertainError::NoOutput { .. })
    ));
    // Far from the seam the result is normal.
    assert!(lag(2.0, 10.0).unwrap().warning.is_none());
}

#[test]
fn cmix_branch_warning() {
    let r = tank_cmix_step_u(
        Measured::exact(100.0_f64),
        Measured::exact(1.0),
        Measured::exact(2.0),
        Measured::new(0.4, 0.01).unwrap(),
        Measured::exact(0.4),
        Measured::exact(60.0),
    )
    .unwrap();
    assert!(r.warning.is_some() && r.std_dev > 0.0);
}

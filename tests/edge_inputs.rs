//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_fluid_network::darcy::{
    churchill_friction_factor, colebrook_friction_factor, haaland_friction_factor,
};
use ricemath_fluid_network::law_variants::{darcy_weisbach_loss_cw, hazen_williams_loss_rhw};
use ricemath_fluid_network::linalg::ldlt_solve;
use ricemath_fluid_network::pump::pump_flow_at_head;
use ricemath_fluid_network::quality::{
    bulk_decay, node_mix, pipe_step_outlet_lag, pipe_travel_time, tank_cmix_step,
    tank_fifo_outflow, tank_lifo_outflow, wall_rate_first_order,
};
use ricemath_fluid_network::tank::{
    curve_tank_fill_time, curve_tank_level, curve_tank_step, curve_tank_volume, tank_fill_time,
};
use ricemath_fluid_network::tank_event::{
    curve_tank_event_time_lin, event_step, tank_event_time_lin,
};
use ricemath_fluid_network::*;
use std::panic::catch_unwind;

// not here: check_slices: a network with slices has no scalar argument; checked in tests/model.rs
// not here: controls_apply_pressure: takes rule tables, not numbers
// not here: controls_apply_rules: takes rule tables, not numbers
// not here: controls_apply_time: takes rule tables, not numbers
// not here: eps_run: takes a model with buffers; checked in tests/eps.rs
// not here: eps_run_curve_euler: takes a model with buffers; checked in tests/eps_curve.rs
// not here: eps_run_curve_trap: takes a model with buffers; checked in tests/eps_curve.rs
// not here: error_kind: takes an error code, not a number input
// not here: error_kind_name: takes an error code, not a number input
// not here: gga_solve: takes a model with buffers; checked in tests/gga.rs
// not here: inp_convert_si: unit text, no number input
// not here: inp_curve_read: takes text
// not here: inp_diameter_factor: unit text, no number input
// not here: inp_length_factor: unit text, no number input
// not here: inp_pattern_read: takes text
// not here: inp_pump_read: takes text
// not here: inp_read: takes text and buffers; checked in tests/inp.rs
// not here: inp_times_read: takes text
// not here: inp_valve_read: takes text
// not here: inp_write: takes text
// not here: sparse_pcg_solve: takes a matrix with buffers; checked in tests/sparse.rs
// not here: flow_unit_factor: takes a unit name, not a number
// not here: version: no argument
// not here: apply_pressure: takes rule tables, not numbers
// not here: apply_rules: takes rule tables, not numbers
// not here: apply_time: takes rule tables, not numbers
// not here: available: no argument
// not here: batch_kernel: takes a kernel and slices; checked in tests/batch.rs
// not here: check: a method of a model type; each function that takes the model calls it
// not here: force_scalar_kernel: a switch of the build, no result
// not here: into_uncertain: a type conversion, no calculation
// not here: is_available: no argument
// not here: new: a constructor of a model type; no calculation
// not here: nodes: counts nodes of a model, no calculation
// not here: solve: a method that takes a model with buffers; checked in tests/gga.rs
// not here: standard: gives the default options; no argument

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

const CURVE: [[f64; 2]; 3] = [[0.0, 0.0], [10.0, 100.0], [20.0, 300.0]];

fn tank(d: f64, lo: f64, hi: f64) -> Tank<f64> {
    Tank {
        elevation: 10.0,
        init_level: 2.0,
        min_level: lo,
        max_level: hi,
        diameter: d,
    }
}

#[test]
fn friction_and_loss() {
    sweeps! {
        reynolds(q = 0.1, d = 0.3, nu = 1.0e-6) => reynolds(q, d, nu);
        darcy_friction_factor(re = 1.0e5, r = 1.0e-3) => darcy_friction_factor(re, r);
        colebrook_friction_factor(re = 1.0e5, r = 1.0e-3) => colebrook_friction_factor(re, r);
        churchill_friction_factor(re = 1.0e5, r = 1.0e-3) => churchill_friction_factor(re, r);
        haaland_friction_factor(re = 1.0e5, r = 1.0e-3) => haaland_friction_factor(re, r);
        darcy_weisbach_loss(q = 0.1, l = 100.0, d = 0.3, e = 1.0e-4, nu = 1.0e-6)
            => darcy_weisbach_loss(q, l, d, e, nu);
        darcy_weisbach_loss_cw(q = 0.1, l = 100.0, d = 0.3, e = 1.0e-4, nu = 1.0e-6)
            => darcy_weisbach_loss_cw(q, l, d, e, nu);
        hazen_williams_resistance(l = 100.0, d = 0.3, c = 130.0) => hazen_williams_resistance(l, d, c);
        hazen_williams_loss(q = 0.1, l = 100.0, d = 0.3, c = 130.0) => hazen_williams_loss(q, l, d, c);
        hazen_williams_loss_rhw(q = 0.1, l = 100.0, d = 0.3, c = 130.0) => hazen_williams_loss_rhw(q, l, d, c);
        manning_loss(q = 0.1, l = 100.0, d = 0.3, n = 0.013) => manning_loss(q, l, d, n);
        minor_loss(q = 0.1, d = 0.3, k = 0.5) => minor_loss(q, d, k);
        emitter_flow(c = 0.5, e = 0.5, p = 20.0) => emitter_flow(c, e, p);
        pressure_demand(r = 0.01, lo = 0.0, hi = 20.0, p = 10.0, e = 0.5)
            => pressure_demand(r, lo, hi, p, e);
        pipe_loss(r = 130.0, l = 100.0, d = 0.3, q = 0.1) => {
            let pipe = Pipe { start: 0, end: 1, length: l, diameter: d, roughness: r, minor_loss: 0.0, open: true };
            pipe_loss(Law::HazenWilliams, &pipe, q)
        };
        pipe_loss_dw(r = 1.0e-4, l = 100.0, d = 0.3, q = 0.1, nu = 1.0e-6) => {
            let pipe = Pipe { start: 0, end: 1, length: l, diameter: d, roughness: r, minor_loss: 0.0, open: true };
            pipe_loss(Law::DarcyWeisbach { viscosity: nu }, &pipe, q)
        };
        pipe_loss_cm(r = 0.013, l = 100.0, d = 0.3, q = 0.1) => {
            let pipe = Pipe { start: 0, end: 1, length: l, diameter: d, roughness: r, minor_loss: 0.0, open: true };
            pipe_loss(Law::ChezyManning, &pipe, q)
        };
    }
}

#[test]
fn pumps() {
    sweeps! {
        pump_curve_one_point(q = 10.0, h = 50.0) => pump_curve_one_point(q, h);
        pump_curve_three_points(a = 0.0, b = 60.0, c = 10.0, d = 50.0, e = 20.0, f = 30.0)
            => pump_curve_three_points([[a, b], [c, d], [e, f]]);
        pump_gain(a = 60.0, b = 0.1, c = 0.01, s = 1.0, q = 5.0) => pump_gain([a, b, c], s, q);
        pump_flow_at_head(a = 60.0, b = 0.1, c = 0.01, s = 1.0, h = 30.0)
            => pump_flow_at_head([a, b, c], s, h);
    }
}

#[test]
fn tanks() {
    sweeps! {
        tank_area(d = 10.0, lo = 0.5, hi = 5.0) => tank_area(&tank(d, lo, hi));
        tank_volume(d = 10.0, hi = 5.0, l = 2.0) => tank_volume(&tank(d, 0.5, hi), l);
        tank_step(d = 10.0, l = 2.0, q = 0.5, dt = 60.0) => tank_step(&tank(d, 0.5, 5.0), l, q, dt);
        tank_fill_time(d = 10.0, l = 2.0, q = 0.5) => tank_fill_time(&tank(d, 0.5, 5.0), l, q);
        tank_event_time_lin(d = 10.0, l = 2.0, t = 3.0, q = 0.5)
            => tank_event_time_lin(&tank(d, 0.5, 5.0), l, t, q);
        pattern_factor(a = 1.0, b = 2.0, step = 3600.0, t = 4000.0) => pattern_factor(&[a, b], step, t);
        curve_tank_volume(l = 5.0) => curve_tank_volume(&CURVE, l);
        curve_tank_level(v = 100.0) => curve_tank_level(&CURVE, v);
        curve_tank_fill_time(l = 5.0, q = 0.5) => curve_tank_fill_time(&CURVE, l, q);
        curve_tank_step(l = 5.0, q = 0.5, dt = 10.0) => curve_tank_step(&CURVE, l, q, dt);
        curve_tank_event_time_lin(l = 5.0, t = 8.0, q = 0.5) => curve_tank_event_time_lin(&CURVE, l, t, q);
        event_step(dt = 60.0, e = 30.0) => event_step(dt, Some(e));
    }
}

#[test]
fn quality() {
    sweeps! {
        bulk_decay(c = 1.0, k = -0.1, t = 100.0) => bulk_decay(c, k, t);
        wall_rate_first_order(kw = 0.1, kf = 0.2, r = 0.1) => wall_rate_first_order(kw, kf, r);
        node_mix(a = 1.0, b = 2.0, c = 0.5, d = 0.7) => node_mix(&[a, b], &[c, d]);
        pipe_step_outlet_lag(a = 1.0, b = 0.5, k = -0.1, tt = 100.0, t = 50.0)
            => pipe_step_outlet_lag(a, b, k, tt, t);
        pipe_travel_time(l = 100.0, d = 0.3, q = 0.1) => pipe_travel_time(l, d, q);
        tank_cmix_step(v = 100.0, c = 1.0, ci = 0.5, qi = 1.0, qo = 0.5, dt = 60.0)
            => tank_cmix_step(v, c, ci, qi, qo, dt);
        tank_fifo_outflow(a = 10.0, b = 20.0, c = 1.0, d = 0.5, o = 5.0)
            => tank_fifo_outflow(&[a, b], &[c, d], o);
        tank_lifo_outflow(a = 10.0, b = 20.0, c = 1.0, d = 0.5, o = 5.0)
            => tank_lifo_outflow(&[a, b], &[c, d], o);
    }
}

#[test]
fn linear_solve() {
    sweeps! {
        ldlt_solve(a = 4.0, b = 1.0, c = 3.0, x = 1.0, y = 2.0) => {
            let mut m = [a, b, b, c];
            let mut r = [x, y];
            ldlt_solve(&mut m, &mut r).map(|()| r)
        };
    }
}

#[test]
fn whole_numbers() {
    for n in [0, 1, usize::MAX, usize::MAX / 2] {
        for m in [0, 1, usize::MAX, usize::MAX / 2] {
            let r = catch_unwind(|| work_len(n, m));
            assert!(r.is_ok(), "panic in work_len({n}, {m})");
        }
    }
    let _ = inp_counts("");
    let _ = inp_counts("[JUNCTIONS]\n\u{0}\n-1 nan inf\n");
}

#[test]
fn wrong_lengths() {
    for f in [&[][..], &[1.0], &[1.0, 2.0, 3.0]] {
        run("pattern_factor", &[], || pattern_factor(f, 3600.0, 10.0));
        run("node_mix", &[], || node_mix(f, &[1.0, 2.0]));
        run("node_mix", &[], || node_mix(&[1.0, 2.0], f));
        run("tank_fifo_outflow", &[], || {
            tank_fifo_outflow(f, &[1.0, 2.0], 1.0)
        });
        run("tank_lifo_outflow", &[], || {
            tank_lifo_outflow(&[1.0, 2.0], f, 1.0)
        });
        run("ldlt_solve", &[], || {
            let mut b = [1.0, 2.0];
            let mut a = f.to_vec();
            ldlt_solve(&mut a, &mut b)
        });
    }
    let pairs: [&[[f64; 2]]; 3] = [&[], &[[1.0, 1.0]], &[[2.0, 1.0], [1.0, 2.0]]];
    for c in pairs {
        run("curve_tank_volume", &[], || curve_tank_volume(c, 1.0));
        run("curve_tank_level", &[], || curve_tank_level(c, 1.0));
        run("curve_tank_step", &[], || curve_tank_step(c, 1.0, 1.0, 1.0));
        run("curve_tank_fill_time", &[], || {
            curve_tank_fill_time(c, 1.0, 1.0)
        });
    }
}

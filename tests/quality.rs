//! Given water quality inputs, when the quality functions run, then results match closed forms
//! of the EPANET 2 Users Manual (Rossman 2000) mass balance: first-order decay, flow-weighted
//! mixing, plug-flow travel, and complete-mix, FIFO and LIFO tank outflow.
use core::f64::consts::{LN_2, PI};
use ricemath_fluid_network::Error;
use ricemath_fluid_network::quality::{
    bulk_decay, node_mix, pipe_step_outlet_lag, pipe_travel_time, tank_cmix_step,
    tank_fifo_outflow, tank_lifo_outflow, wall_rate_first_order,
};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * b.abs()
}

#[test]
fn bulk_decay_halves_at_half_life() {
    // Source: C = C0 exp(-k t); with k t = ln 2 the result is C0 / 2.
    assert!(close(bulk_decay(8.0, LN_2 / 3.0, 3.0).unwrap(), 4.0));
    assert!(close(bulk_decay(8.0, LN_2 / 3.0, 9.0).unwrap(), 1.0));
    assert_eq!(bulk_decay(5.0, 0.0, 100.0), Ok(5.0));
    assert!(close(bulk_decay(1.0, -LN_2, 1.0).unwrap(), 2.0));
    assert!(bulk_decay(1.0, f64::NAN, 1.0).is_err());
    assert!(bulk_decay(1.0, 1.0, -1.0).is_err());
    assert!(bulk_decay(1.0_f32, 0.5, 2.0).is_ok());
}

#[test]
fn wall_rate_limits() {
    // Equal rates give kf / r; a very fast transfer gives 2 kw / r.
    assert!(close(
        wall_rate_first_order(2e-6, 2e-6, 0.05).unwrap(),
        4e-5
    ));
    assert!(close(
        wall_rate_first_order(1.0, 1e12, 0.5).unwrap(),
        4.0 * (1.0 / (1.0 + 1e-12)),
    ));
    assert_eq!(wall_rate_first_order(0.0, 1.0, 1.0), Ok(0.0));
    assert!(wall_rate_first_order(1.0, 0.0, 1.0).is_err());
}

#[test]
fn node_mix_is_flow_weighted_mean() {
    assert!(close(node_mix(&[1.0, 3.0], &[10.0, 20.0]).unwrap(), 17.5));
    assert!(close(
        node_mix(&[0.2, 0.3, 0.5], &[1.0, 2.0, 3.0]).unwrap(),
        2.3
    ));
    assert_eq!(node_mix(&[0.0, 2.0], &[99.0, 4.0]), Ok(4.0));
    assert!(matches!(
        node_mix(&[0.0, 0.0], &[1.0, 2.0]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(node_mix(&[1.0], &[1.0, 2.0]).is_err());
    assert!(node_mix::<f64>(&[], &[]).is_err());
    assert!(node_mix(&[-1.0, 2.0], &[1.0, 2.0]).is_err());
}

#[test]
fn pipe_step_arrives_at_travel_time() {
    let t = pipe_travel_time(200.0, 0.5, 0.05).unwrap();
    assert!(close(t, 200.0 * PI * 0.0625 / 0.05));
    let k = LN_2 / t;
    // At the travel time the front is at the outlet: C_new exp(-k T) = C_new / 2.
    assert!(close(pipe_step_outlet_lag(0.0, 4.0, k, t, t).unwrap(), 2.0));
    assert_eq!(pipe_step_outlet_lag(0.0, 4.0, k, t, t * 0.999), Ok(0.0));
    assert!(close(
        pipe_step_outlet_lag(3.0, 4.0, k, t, t / 2.0).unwrap(),
        3.0 * 0.5_f64.sqrt()
    ));
    assert!(close(
        pipe_step_outlet_lag(0.0, 4.0, k, t, 5.0 * t).unwrap(),
        2.0
    ));
    assert!(pipe_step_outlet_lag(0.0, 1.0, 0.0, 0.0, 1.0).is_err());
    assert!(pipe_travel_time(1.0, 1.0, 0.0).is_err());
}

#[test]
fn cmix_matches_closed_forms_and_integration() {
    // Constant volume: C = Cin + (C0 - Cin) exp(-Q t / V).
    let got = tank_cmix_step(50.0, 2.0, 10.0, 0.5, 0.5, 100.0).unwrap();
    assert!(close(got, 10.0 - 8.0 * (-1.0_f64).exp()));
    // Fill only: mass balance (C0 V0 + Cin Q t) / V.
    let got = tank_cmix_step(10.0, 1.0, 5.0, 2.0, 0.0, 5.0).unwrap();
    assert!(close(got, (10.0 + 5.0 * 10.0) / 20.0));
    // Net drain with inflow: compare with RK4 on dC/dt = Qin (Cin - C) / V(t).
    let (v0, c0, cin, qi, qo, t_end) = (20.0, 1.0, 6.0, 0.3, 0.8, 20.0);
    let n = 2000;
    let h = t_end / f64::from(n);
    let rate = |t: f64, c: f64| qi * (cin - c) / (v0 + (qi - qo) * t);
    let mut c = c0;
    for i in 0..n {
        let t = f64::from(i) * h;
        let k1 = rate(t, c);
        let k2 = rate(t + h / 2.0, c + h / 2.0 * k1);
        let k3 = rate(t + h / 2.0, c + h / 2.0 * k2);
        let k4 = rate(t + h, c + h * k3);
        c += h / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4);
    }
    let got = tank_cmix_step(v0, c0, cin, qi, qo, t_end).unwrap();
    assert!((got - c).abs() < 1e-9);
    assert_eq!(tank_cmix_step(5.0, 3.0, 9.0, 0.0, 0.0, 10.0), Ok(3.0));
    assert!(tank_cmix_step(5.0, 3.0, 9.0, 0.0, 1.0, 5.0).is_err());
}

#[test]
fn fifo_and_lifo_draw_oldest_and_newest() {
    let v = [1.0, 2.0, 1.0];
    let c = [2.0, 4.0, 8.0];
    assert!(close(tank_fifo_outflow(&v, &c, 0.5).unwrap(), 2.0));
    assert!(close(
        tank_fifo_outflow(&v, &c, 2.0).unwrap(),
        f64::midpoint(2.0, 4.0)
    ));
    assert!(close(tank_lifo_outflow(&v, &c, 0.5).unwrap(), 8.0));
    assert!(close(
        tank_lifo_outflow(&v, &c, 2.0).unwrap(),
        f64::midpoint(8.0, 4.0)
    ));
    assert!(close(tank_fifo_outflow(&v, &c, 4.0).unwrap(), 18.0 / 4.0));
    assert!(close(tank_lifo_outflow(&v, &c, 4.0).unwrap(), 18.0 / 4.0));
    assert!(tank_fifo_outflow(&v, &c, 4.5).is_err());
    assert!(tank_lifo_outflow(&v, &c[..2], 1.0).is_err());
    assert!(tank_fifo_outflow(&v, &c, 0.0).is_err());
}

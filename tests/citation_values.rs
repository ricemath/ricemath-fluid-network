//! Given the formulas of the register, when the functions run on one input, then the values agree
//! with the printed formula or with the starting equation of the derivation.

use ricemath_fluid_network::darcy::{darcy_weisbach_loss, haaland_friction_factor};
use ricemath_fluid_network::linalg::ldlt_solve;
use ricemath_fluid_network::manning::manning_loss;
use ricemath_fluid_network::pump::pump_gain;
use ricemath_fluid_network::quality::{pipe_step_outlet_lag, wall_rate_first_order};
use ricemath_fluid_network::sparse::{PcgStop, sparse_pcg_solve};
use ricemath_fluid_network::{
    Controls, LinkAction, LinkCommand, LinkState, SimpleControl, Trigger,
};

fn close(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs().max(1e-300), "{a} {b}");
}

#[test]
fn haaland_matches_lienhard_eq_7_50() {
    // Given Re = 1e5 and e/D = 2e-3, when the printed formula of Eq. (7.50) is evaluated,
    // then the function gives the same value.
    let (re, rel) = (1.0e5_f64, 2.0e-3_f64);
    let t = 1.8 * (6.9 / re + (rel / 3.7).powf(1.11)).log10();
    let printed = 1.0 / (t * t);
    close(haaland_friction_factor(re, rel).unwrap(), printed, 1e-12);
}

#[test]
fn manning_matches_its_derivation_and_slope() {
    // Given d = 0.3 m, n = 0.02, when h = L n^2 q|q|/(A^2 R^(4/3)) is evaluated, then it agrees;
    // and the slope agrees with a central difference.
    let (q, l, d, n) = (0.07_f64, 240.0_f64, 0.3_f64, 0.02_f64);
    let area = core::f64::consts::PI * d * d / 4.0;
    let r = d / 4.0;
    let h = l * n * n * q * q.abs() / (area * area * r.powf(4.0 / 3.0));
    let [got, slope] = manning_loss(q, l, d, n).unwrap();
    close(got, h, 1e-12);
    let step = 1e-6;
    let fd = (manning_loss(q + step, l, d, n).unwrap()[0]
        - manning_loss(q - step, l, d, n).unwrap()[0])
        / (2.0 * step);
    close(slope, fd, 1e-7);
}

#[test]
fn darcy_weisbach_laminar_law_and_turbulent_slope() {
    // Given a laminar flow, then h = 128 nu L q/(g pi d^4); given a turbulent flow, then dh/dq
    // agrees with a central difference.
    let (l, d, nu) = (100.0_f64, 0.1_f64, 1.0e-6_f64);
    let q = 1.0e-5_f64;
    let g = 9.806_65_f64;
    let h = 128.0 * nu * l * q / (g * core::f64::consts::PI * d.powi(4));
    let [got, _] = darcy_weisbach_loss(q, l, d, 1e-4, nu).unwrap();
    close(got, h, 1e-4);
    let q = 0.02_f64;
    let [_, slope] = darcy_weisbach_loss(q, l, d, 1e-4, nu).unwrap();
    let step = 1e-7;
    let up = darcy_weisbach_loss(q + step, l, d, 1e-4, nu).unwrap()[0];
    let down = darcy_weisbach_loss(q - step, l, d, 1e-4, nu).unwrap()[0];
    close(slope, (up - down) / (2.0 * step), 1e-4);
}

#[test]
fn pump_gain_follows_the_affinity_rule() {
    // Given h = s^2 H(q/s), H = h0 - r x^c, when evaluated, then the function agrees and the
    // slope agrees with a central difference.
    let (curve, s, q) = ([40.0_f64, 3.0, 1.8], 0.8_f64, 0.5_f64);
    let h = s * s * (curve[0] - curve[1] * (q / s).powf(curve[2]));
    let [got, slope] = pump_gain(curve, s, q).unwrap();
    close(got, h, 1e-12);
    let step = 1e-6;
    let fd = (pump_gain(curve, s, q + step).unwrap()[0]
        - pump_gain(curve, s, q - step).unwrap()[0])
        / (2.0 * step);
    close(slope, fd, 1e-7);
}

#[test]
fn quality_plug_flow_and_wall_rate() {
    // Given plug flow, then old water decays for `time` and new water for the travel time;
    // given the series of film and wall, then k = 2 kw kf/(r (kw + kf)).
    let (k, tt) = (1.0e-4_f64, 600.0_f64);
    close(
        pipe_step_outlet_lag(2.0, 5.0, k, tt, 100.0).unwrap(),
        2.0 * (-k * 100.0).exp(),
        1e-12,
    );
    close(
        pipe_step_outlet_lag(2.0, 5.0, k, tt, 900.0).unwrap(),
        5.0 * (-k * tt).exp(),
        1e-12,
    );
    let (kw, kf, r) = (2.0e-6_f64, 6.0e-6_f64, 0.05_f64);
    close(
        wall_rate_first_order(kw, kf, r).unwrap(),
        (2.0 / r) * kw * kf / (kw + kf),
        1e-12,
    );
}

#[test]
fn ldlt_and_pcg_solve_the_system() {
    // Given a small symmetric positive definite matrix, when solved, then A x = b holds.
    let a = [4.0_f64, 1.0, 0.0, 1.0, 3.0, 1.0, 0.0, 1.0, 2.0];
    let b = [1.0_f64, 2.0, 3.0];
    let mut f = a;
    let mut x = b;
    ldlt_solve(&mut f, &mut x).unwrap();
    for i in 0..3 {
        let row: f64 = (0..3).map(|j| a[i * 3 + j] * x[j]).sum();
        close(row, b[i], 1e-12);
    }
    let (row_ptr, col) = ([0_usize, 2, 5, 7], [0_usize, 1, 0, 1, 2, 1, 2]);
    let val = [4.0_f64, 1.0, 1.0, 3.0, 1.0, 1.0, 2.0];
    let (mut y, mut work) = ([0.0_f64; 3], [0.0_f64; 12]);
    sparse_pcg_solve(
        &row_ptr,
        &col,
        &val,
        &b,
        &mut y,
        &mut work,
        PcgStop {
            tol: 1e-14,
            max_iter: 3,
        },
    )
    .unwrap();
    for i in 0..3 {
        close(y[i], x[i], 1e-10);
    }
}

#[test]
fn time_control_acts_in_the_interval_previous_to_time() {
    // Given a control at t = 10 s, then it acts when previous < 10 <= time, not at previous = 10.
    let simple = [SimpleControl {
        action: LinkAction {
            link: 0,
            command: LinkCommand::Close,
        },
        trigger: Trigger::AtTime(10.0_f64),
    }];
    let controls = Controls::new(&[], &[], 1, &simple, &[]).unwrap();
    let open = LinkState {
        open: true,
        setting: 1.0,
    };
    let mut a = [open];
    assert_eq!(controls.apply_time(Some(0.0), 9.0, &mut a), Ok(false));
    assert_eq!(controls.apply_time(Some(0.0), 10.0, &mut a), Ok(true));
    assert!(!a[0].open);
    let mut b = [open];
    assert_eq!(controls.apply_time(Some(10.0), 20.0, &mut b), Ok(false));
    let mut c = [open];
    assert_eq!(controls.apply_time(None, 10.0, &mut c), Ok(true));
}

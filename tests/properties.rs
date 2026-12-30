//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_fluid_network::darcy::{churchill_friction_factor, haaland_friction_factor};
use ricemath_fluid_network::law_variants::hazen_williams_loss_rhw;
use ricemath_fluid_network::linalg::ldlt_solve;
use ricemath_fluid_network::pump::pump_flow_at_head;
use ricemath_fluid_network::quality::{bulk_decay, node_mix, tank_fifo_outflow, tank_lifo_outflow};
use ricemath_fluid_network::tank::{curve_tank_level, curve_tank_volume};
use ricemath_fluid_network::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Relative tolerance of a few operations with `libm` functions (each has an error of a few ulp).
const TIGHT: f64 = 1.0e-11;

#[test]
fn hazen_williams_loss_scales_with_flow_power_and_is_odd() {
    law(
        13,
        [
            (0.01, 1.0),
            (10.0, 2000.0),
            (0.1, 1.0),
            (80.0, 150.0),
            (1.5, 4.0),
        ],
        |[q, l, d, c, s]| {
            let [h, _] = hazen_williams_loss(q, l, d, c).unwrap();
            let [h_scaled, _] = hazen_williams_loss(q * s, l, d, c).unwrap();
            close("scale 1/0.54", h_scaled, h * s.powf(1.0 / 0.54), 1.0e-10);
            let [h_back, _] = hazen_williams_loss(-q, l, d, c).unwrap();
            close("odd", h_back, -h, TIGHT);
            let [h_rhw, _] = hazen_williams_loss_rhw(q, l, d, c).unwrap();
            assert!(h_rhw > 0.0 && h > 0.0);
        },
    );
}

#[test]
fn manning_and_minor_losses_are_quadratic() {
    law(
        29,
        [
            (0.01, 1.0),
            (10.0, 2000.0),
            (0.1, 1.0),
            (0.008, 0.03),
            (0.1, 5.0),
            (1.5, 4.0),
        ],
        |[q, l, d, n, k, s]| {
            let [h, _] = manning_loss(q, l, d, n).unwrap();
            let [h2, _] = manning_loss(q * s, l, d, n).unwrap();
            close("manning scale", h2, h * s * s, TIGHT);
            let [m, _] = minor_loss(q, d, k).unwrap();
            let [m2, _] = minor_loss(q * s, d, k).unwrap();
            close("minor scale", m2, m * s * s, TIGHT);
            let [mk, _] = minor_loss(q, d, k * s).unwrap();
            close("minor linear in k", mk, m * s, TIGHT);
        },
    );
}

#[test]
fn reynolds_is_linear_and_even_in_flow() {
    law(
        31,
        [(0.001, 1.0), (0.05, 1.0), (1.0e-6, 1.0e-5), (1.5, 9.0)],
        |[q, d, nu, s]| {
            let re = reynolds(q, d, nu).unwrap();
            close("scale", reynolds(q * s, d, nu).unwrap(), re * s, TIGHT);
            close("even", reynolds(-q, d, nu).unwrap(), re, TIGHT);
            close("viscosity", reynolds(q, d, nu * s).unwrap(), re / s, TIGHT);
        },
    );
}

#[test]
fn friction_factors_are_positive_and_order_with_roughness() {
    law(
        37,
        [(5.0e3, 1.0e7), (1.0e-5, 1.0e-2), (1.1, 3.0)],
        |[re, r, s]| {
            let rough = r * s;
            let f = darcy_friction_factor(re, r).unwrap();
            let f_rough = darcy_friction_factor(re, rough).unwrap();
            assert!(
                f > 0.0 && f_rough >= f,
                "rougher pipe, lower factor at {re} {r}"
            );
            let c = churchill_friction_factor(re, r).unwrap();
            let h = haaland_friction_factor(re, r).unwrap();
            assert!(c > 0.0 && h > 0.0);
            // The correlations are within 20 % of each other in the turbulent range.
            assert!((c - h).abs() < 0.2 * c, "churchill {c}, haaland {h}");
        },
    );
}

#[test]
fn laminar_friction_factor_is_64_over_re() {
    law(41, [(10.0, 1500.0)], |[re]| {
        close(
            "64/Re",
            darcy_friction_factor(re, 1.0e-3).unwrap(),
            64.0 / re,
            1.0e-12,
        );
    });
}

#[test]
fn darcy_weisbach_loss_scales_and_is_odd() {
    law(
        43,
        [
            (0.01, 1.0),
            (10.0, 2000.0),
            (0.1, 1.0),
            (1.0e-5, 1.0e-3),
            (1.0e-6, 1.0e-5),
        ],
        |[q, l, d, e, nu]| {
            let [h, _] = darcy_weisbach_loss(q, l, d, e, nu).unwrap();
            let [hb, _] = darcy_weisbach_loss(-q, l, d, e, nu).unwrap();
            close("odd", hb, -h, TIGHT);
            let [h2, _] = darcy_weisbach_loss(q, 2.0 * l, d, e, nu).unwrap();
            close("linear in length", h2, 2.0 * h, TIGHT);
        },
    );
}

#[test]
fn emitter_flow_follows_its_power_law() {
    law(
        47,
        [(0.1, 2.0), (0.4, 1.0), (1.0, 100.0), (1.5, 4.0)],
        |[c, e, p, s]| {
            let [flow, _] = emitter_flow(c, e, p).unwrap();
            close("c p^e", flow, c * p.powf(e), TIGHT);
            let [flow2, _] = emitter_flow(c, e, p * s).unwrap();
            close("scale", flow2, flow * s.powf(e), TIGHT);
        },
    );
}

#[test]
fn pressure_demand_is_bounded_and_not_decreasing() {
    law(
        53,
        [
            (0.001, 1.0),
            (0.0, 5.0),
            (10.0, 40.0),
            (0.3, 1.0),
            (0.0, 1.0),
        ],
        |[req, lo, hi, e, u]| {
            let p1 = lo - 5.0 + u * (hi - lo + 10.0);
            let p2 = p1 + 1.0;
            let [d1, _] = pressure_demand(req, lo, hi, p1, e).unwrap();
            let [d2, _] = pressure_demand(req, lo, hi, p2, e).unwrap();
            assert!((0.0..=req * (1.0 + 1e-12)).contains(&d1), "bounds {d1}");
            assert!(d2 >= d1 - 1e-15, "order {d1} {d2}");
        },
    );
}

#[test]
fn pump_curve_gain_and_flow_are_inverse_functions() {
    law(
        59,
        [(1.0, 100.0), (50.0, 200.0), (0.5, 1.0)],
        |[q, h, speed]| {
            let curve = pump_curve_one_point(q, h).unwrap();
            let [gain, _] = pump_gain(curve, speed, q * 0.5).unwrap();
            let [back, _] = pump_flow_at_head(curve, speed, gain).unwrap();
            close("flow", back, q * 0.5, 1.0e-8);
            // The curve goes through the point that made it.
            let [at_point, _] = pump_gain(curve, 1.0, q).unwrap();
            close("point", at_point, h, 1.0e-9);
        },
    );
}

#[test]
fn tank_curve_volume_and_level_are_inverse_functions() {
    law(61, [(1.0, 5.0), (0.0, 1.0)], |[a, u]| {
        let curve = [[0.0, 0.0], [2.0, 2.0 * a], [6.0, 2.0 * a + 4.0 * a * 1.5]];
        let level = 6.0 * u;
        let volume = curve_tank_volume(&curve, level).unwrap();
        let back = curve_tank_level(&curve, volume).unwrap();
        assert!((back - level).abs() <= 1.0e-9, "level {back}, not {level}");
    });
}

#[test]
fn tank_volume_is_area_times_level() {
    law(67, [(1.0, 30.0), (0.0, 1.0)], |[d, u]| {
        let tank = Tank {
            elevation: 0.0,
            init_level: 1.0,
            min_level: 0.5,
            max_level: 10.0,
            diameter: d,
        };
        let level = 0.5 + 9.5 * u;
        let area = tank_area(&tank).unwrap();
        close(
            "v = a h",
            tank_volume(&tank, level).unwrap(),
            area * level,
            TIGHT,
        );
        let up = tank_step(&tank, level, 0.0, 10.0).unwrap();
        close("no flow, same level", up, level, TIGHT);
    });
}

#[test]
fn bulk_decay_steps_compose() {
    law(
        71,
        [(0.1, 10.0), (-0.01, 0.0), (1.0, 500.0), (1.0, 500.0)],
        |[c, k, t1, t2]| {
            let whole = bulk_decay(c, k, t1 + t2).unwrap();
            let two = bulk_decay(bulk_decay(c, k, t1).unwrap(), k, t2).unwrap();
            close("compose", two, whole, 1.0e-10);
        },
    );
}

#[test]
fn node_mix_is_a_weighted_mean_and_order_free() {
    law(
        73,
        [(0.1, 5.0), (0.1, 5.0), (0.0, 2.0), (0.0, 2.0)],
        |[a, b, c, d]| {
            let m = node_mix(&[a, b], &[c, d]).unwrap();
            let swapped = node_mix(&[b, a], &[d, c]).unwrap();
            close("order", swapped, m, TIGHT);
            let (lo, hi) = (c.min(d), c.max(d));
            assert!(
                m >= lo * (1.0 - 1e-12) && m <= hi * (1.0 + 1e-12),
                "mean {m}"
            );
        },
    );
}

#[test]
fn fifo_and_lifo_agree_when_one_segment_is_drawn() {
    law(79, [(1.0, 10.0), (0.0, 2.0), (0.1, 0.9)], |[v, c, u]| {
        let take = v * u;
        let f = tank_fifo_outflow(&[v], &[c], take).unwrap();
        let l = tank_lifo_outflow(&[v], &[c], take).unwrap();
        close("same", f, l, 1.0e-12);
        if c > 0.0 {
            close("conc", f, c, 1.0e-12);
        }
    });
}

#[test]
fn ldlt_solve_gives_a_small_residual() {
    law(
        83,
        [
            (3.0, 10.0),
            (-1.0, 1.0),
            (1.0, 4.0),
            (-5.0, 5.0),
            (-5.0, 5.0),
        ],
        |[a, b, c, x, y]| {
            let c = c + 1.0;
            let mut m = [a, b, b, c];
            let mut r = [a * x + b * y, b * x + c * y];
            ldlt_solve(&mut m, &mut r).unwrap();
            assert!(
                (r[0] - x).abs() < 1.0e-9 && (r[1] - y).abs() < 1.0e-9,
                "{r:?} for {x} {y}"
            );
        },
    );
}

#[test]
fn pipe_loss_hazen_williams_equals_the_direct_call() {
    law(
        89,
        [(0.01, 1.0), (10.0, 2000.0), (0.1, 1.0), (80.0, 150.0)],
        |[q, l, d, c]| {
            let pipe = Pipe {
                start: 0,
                end: 1,
                length: l,
                diameter: d,
                roughness: c,
                minor_loss: 0.0,
                open: true,
            };
            let [h, _] = pipe_loss(Law::HazenWilliams, &pipe, q).unwrap();
            let [direct, _] = hazen_williams_loss(q, l, d, c).unwrap();
            assert_eq!(h.to_bits(), direct.to_bits());
        },
    );
}

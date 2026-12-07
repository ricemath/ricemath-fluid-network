//! SVERIF-2 checks: the fresh oracle points of `tests/sverif/generated/fresh_points.tsv`
//! (f64 and f32) and the edge checks of the definitions of done in `docs/sverif/dod.md`.

use std::fs;

use ricemath_fluid_network::darcy::{
    churchill_friction_factor, colebrook_friction_factor, haaland_friction_factor,
};
use ricemath_fluid_network::darcy::{darcy_friction_factor, darcy_weisbach_loss, reynolds};
use ricemath_fluid_network::demand::{emitter_flow, pressure_demand};
use ricemath_fluid_network::headloss::{hazen_williams_loss, hazen_williams_resistance};
use ricemath_fluid_network::manning::manning_loss;
use ricemath_fluid_network::minor::minor_loss;
use ricemath_fluid_network::pump::{
    pump_curve_one_point, pump_curve_three_points, pump_flow_at_head, pump_gain,
};
use ricemath_fluid_network::tank::{
    curve_tank_fill_time, curve_tank_level, curve_tank_step, curve_tank_volume, pattern_factor,
    tank_area, tank_fill_time, tank_step, tank_volume,
};
use ricemath_fluid_network::{Error, Float};
use ricemath_fluid_network::{
    FixedHead, Junction, Law, Network, Options, Pipe, Tank, gga_solve, pipe_loss, work_len,
};

/// One function call of the tsv: the arguments and the oracle values of each output.
struct Point {
    function: String,
    args: Vec<f64>,
    o: Vec<f64>,
}

fn points() -> Vec<Point> {
    let path = format!(
        "{}/tests/sverif/generated/fresh_points.tsv",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = fs::read_to_string(path).expect("fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    let mut out: Vec<Point> = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        let args: Vec<f64> = c[2].split(',').map(|v| v.parse().expect("arg")).collect();
        let o: f64 = c[3].parse().expect("oracle");
        match out.last_mut() {
            Some(p) if p.function == c[0] && p.args == args => p.o.push(o),
            _ => out.push(Point {
                function: c[0].to_string(),
                args,
                o: vec![o],
            }),
        }
    }
    out
}

fn call<T: Float>(function: &str, a: &[T]) -> Result<Vec<T>, Error> {
    Ok(match function {
        "hazen_williams_resistance" => vec![hazen_williams_resistance(a[0], a[1], a[2])?],
        "hazen_williams_loss" => hazen_williams_loss(a[0], a[1], a[2], a[3])?.to_vec(),
        "reynolds" => vec![reynolds(a[0], a[1], a[2])?],
        "darcy_friction_factor" => vec![darcy_friction_factor(a[0], a[1])?],
        "darcy_weisbach_loss" => darcy_weisbach_loss(a[0], a[1], a[2], a[3], a[4])?.to_vec(),
        "manning_loss" => manning_loss(a[0], a[1], a[2], a[3])?.to_vec(),
        "minor_loss" => minor_loss(a[0], a[1], a[2])?.to_vec(),
        "pump_curve_one_point" => pump_curve_one_point(a[0], a[1])?.to_vec(),
        "emitter_flow" => emitter_flow(a[0], a[1], a[2])?.to_vec(),
        "colebrook" => colebrook_friction_factor(a[0], a[1])?.to_vec(),
        "churchill" => vec![churchill_friction_factor(a[0], a[1])?],
        "haaland" => vec![haaland_friction_factor(a[0], a[1])?],
        "three_points" => {
            pump_curve_three_points([[a[0], a[1]], [a[2], a[3]], [a[4], a[5]]])?.to_vec()
        }
        "gain" => pump_gain([a[0], a[1], a[2]], a[3], a[4])?.to_vec(),
        "inverse" => pump_flow_at_head([a[0], a[1], a[2]], a[3], a[4])?.to_vec(),
        "pressure" => pressure_demand(a[0], a[1], a[2], a[3], a[4])?.to_vec(),
        "pattern" => vec![pattern_factor(&a[..2], a[2], a[3])?],
        "curve_volume" => vec![curve_tank_volume(&[[a[0], a[1]], [a[2], a[3]]], a[4])?],
        "curve_level" => vec![curve_tank_level(&[[a[0], a[1]], [a[2], a[3]]], a[4])?],
        "curve_time" => vec![curve_tank_fill_time(
            &[[a[0], a[1]], [a[2], a[3]]],
            a[4],
            a[5],
        )?],
        "curve_step" => vec![curve_tank_step(
            &[[a[0], a[1]], [a[2], a[3]]],
            a[4],
            a[5],
            a[6],
        )?],
        _ => call_model(function, a)?,
    })
}

fn call_model<T: Float>(function: &str, a: &[T]) -> Result<Vec<T>, Error> {
    Ok(match function {
        "tank_check" | "area" | "volume" | "step" | "fill_time" => {
            let tank = Tank {
                elevation: a[0],
                min_level: a[1],
                init_level: a[2],
                max_level: a[3],
                diameter: a[4],
            };
            vec![match function {
                "tank_check" => {
                    tank.check()?;
                    T::ZERO
                }
                "area" => tank_area(&tank)?,
                "volume" => tank_volume(&tank, a[5])?,
                "step" => tank_step(&tank, a[5], a[6], a[7])?,
                _ => tank_fill_time(&tank, a[5], a[6])?,
            }]
        }
        "pipe_hw" | "pipe_dw" | "pipe_cm" => {
            let p = Pipe {
                start: 0,
                end: 1,
                length: a[0],
                diameter: a[1],
                roughness: a[2],
                minor_loss: a[3],
                open: true,
            };
            let law = match function {
                "pipe_hw" => Law::HazenWilliams,
                "pipe_cm" => Law::ChezyManning,
                _ => Law::DarcyWeisbach { viscosity: a[5] },
            };
            pipe_loss(law, &p, a[4])?.to_vec()
        }
        "network" => {
            let j = [Junction {
                elevation: a[0],
                demand: a[1],
            }];
            let f = [FixedHead { head: a[2] }];
            let p = [Pipe {
                start: 1,
                end: 0,
                length: a[3],
                diameter: a[4],
                roughness: a[5],
                minor_loss: a[6],
                open: true,
            }];
            Network {
                junctions: &j,
                fixed: &f,
                pipes: &p,
            }
            .check()?;
            vec![T::ZERO]
        }
        "options" => {
            Options {
                tolerance: a[0],
                max_iterations: 100,
            }
            .check()?;
            vec![T::ZERO]
        }
        other => panic!("unknown function {other}"),
    })
}

/// The route tolerance of `tests/common/mod.rs`: `k * (eps * scale + tiny)`, with the
/// largest `k` of the fixture files (256) and the scale `|o|`.
fn replay<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    let mut failures = Vec::new();
    let all = points();
    assert!(all.len() >= 50, "too few fresh points");
    for p in &all {
        let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        let got =
            call(&p.function, &a).unwrap_or_else(|e| panic!("{} {:?}: {e:?}", p.function, p.args));
        for (i, (y, o)) in got.iter().zip(&p.o).enumerate() {
            let bound = 256.0 * (eps * o.abs() + tiny);
            let err = (y.to_f64() - o).abs();
            if err > bound {
                failures.push(format!(
                    "{} {:?} [{i}]: got {:e}, oracle {o:e}",
                    p.function,
                    p.args,
                    y.to_f64()
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn fresh_points_f64() {
    replay::<f64>();
}

#[test]
fn fresh_points_f32() {
    replay::<f32>();
}

fn invalid_name<T>(r: &Result<T, Error>) -> String {
    match r {
        Err(Error::InvalidInput { name, .. }) => name.to_string(),
        _ => "none".to_string(),
    }
}

#[test]
fn nonfinite_first_bad_argument_is_named() {
    // D3.1, D3.3: NaN and infinity are rejected, the first bad argument in signature order.
    assert_eq!(invalid_name(&reynolds(f64::NAN, 0.3, 1e-6)), "q");
    assert_eq!(
        invalid_name(&reynolds(1.0, f64::INFINITY, 1e-6)),
        "diameter"
    );
    assert_eq!(invalid_name(&reynolds(1.0, -0.3, -1.0)), "diameter");
    assert_eq!(
        invalid_name(&minor_loss(1.0f32, f32::NAN, -1.0)),
        "diameter"
    );
    assert_eq!(
        invalid_name(&emitter_flow(-1.0, 0.0, f64::NAN)),
        "coefficient"
    );
    assert_eq!(
        invalid_name(&manning_loss(1.0, 100.0, 0.3, f64::NEG_INFINITY)),
        "n"
    );
}

#[test]
fn zero_flow_identities() {
    // D3.5, D3.9: zero flow gives zero loss, a zero minor coefficient gives zero loss.
    assert_eq!(hazen_williams_loss(0.0, 100.0, 0.3, 130.0).unwrap()[0], 0.0);
    assert_eq!(manning_loss(0.0, 100.0, 0.3, 0.013).unwrap()[0], 0.0);
    assert_eq!(minor_loss(2.0, 0.3, 0.0).unwrap(), [0.0, 0.0]);
    assert_eq!(reynolds(0.0, 0.3, 1e-6).unwrap(), 0.0);
}

#[test]
fn friction_factor_is_continuous_at_the_regime_knots() {
    // D3.6: the branches meet at Re 2000 and 4000.
    for knot in [2000.0f64, 4000.0] {
        let lo = darcy_friction_factor(knot * (1.0 - 1e-9), 1e-4).unwrap();
        let hi = darcy_friction_factor(knot * (1.0 + 1e-9), 1e-4).unwrap();
        assert!((lo - hi).abs() <= 1e-6 * lo, "knot {knot}: {lo} {hi}");
    }
}

#[test]
fn emitter_is_zero_at_and_below_zero_pressure() {
    // D3.13: the piecewise endpoint.
    assert_eq!(emitter_flow(0.01, 0.5, 0.0).unwrap(), [0.0, 0.0]);
    assert_eq!(emitter_flow(0.01, 0.5, -3.0).unwrap(), [0.0, 0.0]);
}

/// Every flattened public argument has a valid baseline and its contract error name.
macro_rules! argument_cases {
    ($($name:literal: [$($value:expr),*] => $names:expr;)*) => {
        vec![$(($name, vec![$($value),*], $names)),*]
    };
}
fn cases() -> Vec<(&'static str, Vec<f64>, Vec<&'static str>)> {
    argument_cases! {
        "hazen_williams_resistance": [73., 0.27, 117.] => vec!["length", "diameter", "c"];
        "hazen_williams_loss": [0.017, 73., 0.27, 117.] => vec!["q", "length", "diameter", "c"];
        "reynolds": [0.017, 0.27, 1.3e-6] => vec!["q", "diameter", "viscosity"];
        "darcy_friction_factor": [17000., 0.002] => vec!["re", "rel_roughness"];
        "darcy_weisbach_loss": [0.017, 73., 0.27, 0.0002, 1.3e-6] => vec!["q", "length", "diameter", "roughness", "viscosity"];
        "manning_loss": [0.017, 73., 0.27, 0.014] => vec!["q", "length", "diameter", "n"];
        "minor_loss": [0.017, 0.27, 1.7] => vec!["q", "diameter", "k"];
        "pump_curve_one_point": [0.017, 37.] => vec!["flow", "head"];
        "emitter_flow": [0.017, 0.7, 13.] => vec!["coefficient", "exponent", "pressure"];
        "colebrook": [17000., 0.002] => vec!["re", "rel_roughness"];
        "churchill": [17000., 0.002] => vec!["re", "rel_roughness"];
        "haaland": [17000., 0.002] => vec!["re", "rel_roughness"];
        "three_points": [0., 43., 0.017, 37., 0.034, 19.] => vec!["points"; 6];
        "gain": [43., 1700., 2., 1.3, 0.017] => vec!["curve", "curve", "curve", "speed", "q"];
        "inverse": [43., 1700., 2., 1.3, 37.] => vec!["curve", "curve", "curve", "speed", "head"];
        "pressure": [0.017, 3., 19., 11., 0.7] => vec!["required", "p_min", "p_required", "pressure", "exponent"];
        "pattern": [0.7, 1.3, 7., 13.] => vec!["factors", "factors", "step", "time"];
        "curve_volume": [0., 0., 7., 31., 3.] => vec!["curve", "curve", "curve", "curve", "level"];
        "curve_level": [0., 0., 7., 31., 13.] => vec!["curve", "curve", "curve", "curve", "volume"];
        "curve_time": [0., 0., 7., 31., 3., 0.17] => vec!["curve", "curve", "curve", "curve", "level", "inflow"];
        "curve_step": [0., 0., 7., 31., 3., 0.17, 2.] => vec!["curve", "curve", "curve", "curve", "level", "inflow", "dt"];
        "tank_check": [17., 0., 3., 7., 2.7] => vec!["elevation", "min_level", "init_level", "max_level", "diameter"];
        "area": [17., 0., 3., 7., 2.7] => vec!["elevation", "min_level", "init_level", "max_level", "diameter"];
        "volume": [17., 0., 3., 7., 2.7, 3.] => vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level"];
        "step": [17., 0., 3., 7., 2.7, 3., 0.17, 2.] => vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level", "inflow", "dt"];
        "fill_time": [17., 0., 3., 7., 2.7, 3., 0.17] => vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level", "inflow"];
        "pipe_hw": [73., 0.27, 117., 1.7, 0.017] => vec!["pipe", "pipe", "pipe", "pipe", "q"];
        "pipe_cm": [73., 0.27, 0.014, 1.7, 0.017] => vec!["pipe", "pipe", "pipe", "pipe", "q"];
        "pipe_dw": [73., 0.27, 0.0002, 1.7, 0.017, 1.3e-6] => vec!["pipe", "pipe", "pipe", "pipe", "q", "law"];
        "network": [17., 0.017, 43., 73., 0.27, 117., 1.7] => vec!["junctions", "junctions", "fixed", "pipes", "pipes", "pipes", "pipes"];
        "options": [0.0001] => vec!["options"];
    }
}

fn nonfinite_matrix<T: Float>() {
    // Given each argument alone is nonfinite, when called, then its contract name is returned.
    for (function, args, names) in cases() {
        let baseline: Vec<T> = args.iter().map(|&v| T::from_f64(v)).collect();
        assert!(call(function, &baseline).is_ok(), "baseline {function}");
        for (i, name) in names.iter().enumerate() {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a = baseline.clone();
                a[i] = T::from_f64(bad);
                assert_eq!(
                    invalid_name(&call(function, &a)),
                    *name,
                    "{function} argument {i}: {bad}"
                );
            }
        }
    }
}

#[test]
fn every_nonfinite_argument_f64() {
    nonfinite_matrix::<f64>();
}
#[test]
fn every_nonfinite_argument_f32() {
    nonfinite_matrix::<f32>();
}

fn close<T: Float>(a: T, b: T) {
    let (a, b) = (a.to_f64(), b.to_f64());
    assert!(a.is_finite() && b.is_finite());
    assert!(
        (a - b).abs() <= 512. * T::EPSILON.to_f64() * a.abs().max(b.abs()).max(1e-20),
        "{a:e} != {b:e}"
    );
}

fn t<T: Float>(x: f64) -> T {
    T::from_f64(x)
}
fn tank<T: Float>() -> Tank<T> {
    Tank {
        elevation: t(17.),
        min_level: T::ZERO,
        init_level: t(3.),
        max_level: t(7.),
        diameter: t(2.7),
    }
}
fn pipe<T: Float>() -> Pipe<T> {
    Pipe {
        start: 1,
        end: 0,
        length: t(73.),
        diameter: t(0.27),
        roughness: t(117.),
        minor_loss: T::ZERO,
        open: true,
    }
}

/// Independent finite-domain classification; queries are checked after their containers.
fn in_domain(function: &str, a: &[f64]) -> bool {
    let positive = |indices: &[usize]| indices.iter().all(|&i| a[i] > 0.);
    match function {
        "three_points" => {
            a[0] == 0. && a[2] > 0. && a[4] > a[2] && a[1] > a[3] && a[3] > a[5] && a[5] >= 0.
        }
        "pressure" => a[0] >= 0. && a[2] > a[1] && a[4] > 0.,
        "pattern" => a[0] >= 0. && a[1] >= 0. && a[2] > 0. && a[3] >= 0.,
        "curve_volume" | "curve_level" | "curve_time" | "curve_step" => {
            let query = if function == "curve_level" {
                (a[1], a[3])
            } else {
                (a[0], a[2])
            };
            a[0] >= 0.
                && a[1] >= 0.
                && a[2] > a[0]
                && a[3] > a[1]
                && a[4] >= query.0
                && a[4] <= query.1
                && (function != "curve_step" || a[6] > 0.)
        }
        "tank_check" | "area" | "volume" | "step" | "fill_time" => {
            a[1] >= 0.
                && a[2] >= a[1]
                && a[3] >= a[2]
                && a[4] > 0.
                && (a.len() < 6 || (a[5] >= a[1] && a[5] <= a[3]))
                && (function != "step" || a[7] > 0.)
        }
        "pipe_hw" | "pipe_cm" | "pipe_dw" => {
            positive(&[0, 1, 2]) && a[3] >= 0. && (function != "pipe_dw" || a[5] > 0.)
        }
        "network" => positive(&[3, 4, 5]) && a[6] >= 0.,
        "gain" | "inverse" => {
            positive(&[0, 2, 3]) && a[1] >= 0. && a[4] >= 0. && (function != "inverse" || a[1] > 0.)
        }
        "emitter_flow" => a[0] >= 0. && a[1] > 0.,
        "minor_loss" => a[1] > 0. && a[2] >= 0.,
        "reynolds" => positive(&[1, 2]),
        "darcy_weisbach_loss" => positive(&[1, 2, 4]) && a[3] >= 0.,
        "hazen_williams_loss" | "manning_loss" => positive(&[1, 2, 3]),
        "darcy_friction_factor" => a[0] > 0. && a[1] >= 0.,
        "colebrook" => a[0] >= 4000. && (0. ..=1.).contains(&a[1]),
        "churchill" | "haaland" => a[0] > 0. && (0. ..=1.).contains(&a[1]),
        _ => a.iter().all(|&v| v > 0.),
    }
}

fn finite_matrix<T: Float>(tiny: f64, largest: f64) {
    // Given signed zeros, subnormals and finite extremes, when one argument changes,
    // then domain rejection is distinct from numerical NoValue and all outputs are finite.
    for (function, args, _) in cases() {
        for i in 0..args.len() {
            for value in [0., -0., -1., tiny, -tiny, largest, -largest] {
                let mut a = args.clone();
                a[i] = value;
                let result = call(function, &a.iter().map(|&x| t::<T>(x)).collect::<Vec<_>>());
                if in_domain(function, &a) {
                    match result {
                        Ok(v) => assert!(v.iter().all(|x| x.is_finite()), "{function} {i} {value}"),
                        Err(Error::NoValue { .. }) => {}
                        e => panic!("valid domain {function} {i} {value}: {e:?}"),
                    }
                } else {
                    assert!(
                        matches!(result, Err(Error::InvalidInput { .. })),
                        "invalid domain {function} {i} {value}: {result:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn finite_edge_matrix_both_types() {
    finite_matrix::<f64>(f64::from_bits(1), f64::MAX);
    finite_matrix::<f32>(f64::from(f32::from_bits(1)), f64::from(f32::MAX));
}

fn loss_properties<T: Float>() {
    // D4.1-6,13: fresh sweeps use symmetries, scaling and independent differences.
    for q in [0.00013, 0.0073, 0.041, 0.19].map(t::<T>) {
        for name in [
            "hazen_williams_loss",
            "darcy_weisbach_loss",
            "manning_loss",
            "minor_loss",
        ] {
            let (_, a, _) = cases().into_iter().find(|(n, _, _)| *n == name).unwrap();
            let mut a: Vec<T> = a.into_iter().map(t).collect();
            a[0] = q;
            let pos = call(name, &a).unwrap();
            a[0] = -q;
            let neg = call(name, &a).unwrap();
            assert_eq!((-pos[0]).to_f64().to_bits(), neg[0].to_f64().to_bits());
            close(pos[1], neg[1]);
        }
        let h = hazen_williams_loss(q, t(73.), t(0.27), t(117.)).unwrap();
        close(
            h[0] * t(2.),
            hazen_williams_loss(q, t(146.), t(0.27), t(117.)).unwrap()[0],
        );
        close(
            h[0],
            hazen_williams_resistance(t::<T>(73.), t(0.27), t(117.)).unwrap()
                * q.powf(t(1. / 0.54)),
        );
        close(h[1], t::<T>(1. / 0.54) * h[0] / q);
        assert!(hazen_williams_loss(q, t(73.), t(0.31), t(117.)).unwrap()[0] < h[0]);
        assert!(hazen_williams_loss(q, t(73.), t(0.27), t(137.)).unwrap()[0] < h[0]);
        let m = manning_loss(q, t(73.), t(0.27), t(0.014)).unwrap();
        close(m[1], t::<T>(2.) * m[0] / q);
        close(
            t::<T>(4.) * m[0],
            manning_loss(q * t(2.), t(73.), t(0.27), t(0.014)).unwrap()[0],
        );
        close(
            t::<T>(4.) * m[0],
            manning_loss(q, t(73.), t(0.27), t(0.028)).unwrap()[0],
        );
        let k = minor_loss(q, t(0.27), t(1.7)).unwrap();
        close(k[1], t::<T>(2.) * k[0] / q);
        close(
            t::<T>(2.) * k[0],
            minor_loss(q, t(0.27), t(3.4)).unwrap()[0],
        );
        assert_eq!(minor_loss(q, t(0.27), T::ZERO).unwrap(), [T::ZERO; 2]);
        composition(q, k);
    }
}

fn composition<T: Float>(q: T, k: [T; 2]) {
    for law in [
        Law::HazenWilliams,
        Law::ChezyManning,
        Law::DarcyWeisbach {
            viscosity: t(1.3e-6),
        },
    ] {
        let mut p = pipe::<T>();
        if matches!(law, Law::ChezyManning) {
            p.roughness = t(0.014);
        }
        if matches!(law, Law::DarcyWeisbach { .. }) {
            p.roughness = t(0.0002);
        }
        let major = match law {
            Law::ChezyManning => manning_loss(q, p.length, p.diameter, p.roughness),
            Law::DarcyWeisbach { viscosity } => {
                darcy_weisbach_loss(q, p.length, p.diameter, p.roughness, viscosity)
            }
            _ => hazen_williams_loss(q, p.length, p.diameter, p.roughness),
        }
        .unwrap();
        assert_eq!(pipe_loss(law, &p, q).unwrap(), major);
        p.minor_loss = t(1.7);
        let combined = pipe_loss(law, &p, q).unwrap();
        for i in 0..2 {
            close(combined[i], major[i] + k[i]);
        }
    }
}

fn friction_properties<T: Float>() {
    let low = darcy_weisbach_loss(t::<T>(1e-6), t(73.), t(0.27), t(0.0002), t(1.3e-6)).unwrap();
    close(
        low[0] * t(2.),
        darcy_weisbach_loss(t(2e-6), t(73.), t(0.27), t(0.0002), t(1.3e-6)).unwrap()[0],
    );
    assert!(
        darcy_friction_factor(t::<T>(1300.), t(0.002)).unwrap()
            < darcy_friction_factor(t(700.), t(0.002)).unwrap()
    );
    for re in [13000., 73000., 270_000.].map(t::<T>) {
        for f in [
            darcy_friction_factor::<T>,
            churchill_friction_factor,
            haaland_friction_factor,
        ] {
            assert!(f(re, t(0.003)).unwrap() > f(re, t(0.001)).unwrap());
            assert!(f(re * t(2.), t(0.001)).unwrap() < f(re, t(0.001)).unwrap());
        }
        let [f, derivative] = colebrook_friction_factor(re, t(0.001)).unwrap();
        assert!(derivative < T::ZERO);
        assert!(colebrook_friction_factor(re * t(2.), t(0.001)).unwrap()[0] < f);
        // A wider f32 step balances subtraction error; the f64 contract uses 1e-5.
        let delta = re
            * t(if T::EPSILON.to_f64() > 1e-10 {
                0.02
            } else {
                0.0001
            });
        let difference = (colebrook_friction_factor(re + delta, t(0.001)).unwrap()[0]
            - colebrook_friction_factor(re - delta, t(0.001)).unwrap()[0])
            / (t::<T>(2.) * delta);
        assert!(
            ((difference - derivative) / derivative).abs().to_f64()
                < if T::EPSILON.to_f64() > 1e-10 {
                    0.001
                } else {
                    1e-5
                }
        );
    }
    close(
        churchill_friction_factor(t::<T>(73.), T::ZERO).unwrap(),
        t(64. / 73.),
    );
}

fn storage_and_pump_properties<T: Float>() {
    // D4.7-12: fitted points, inverse derivatives, affinity and volume balances.
    let points = [[t::<T>(0.), t(43.)], [t(0.017), t(37.)], [t(0.034), t(19.)]];
    let curve = pump_curve_three_points(points).unwrap();
    for [q, h] in points {
        close(pump_gain(curve, T::ONE, q).unwrap()[0], h);
    }
    let one = pump_curve_one_point(t::<T>(0.023), t(31.)).unwrap();
    close(pump_gain(one, T::ONE, t(0.023)).unwrap()[0], t(31.));
    for q in [0.007, 0.013, 0.023].map(t::<T>) {
        let speed = t::<T>(1.3);
        let [head, slope] = pump_gain(curve, speed, q).unwrap();
        close(
            head,
            speed * speed * pump_gain(curve, T::ONE, q / speed).unwrap()[0],
        );
        assert!(pump_gain(curve, speed, q * t(1.1)).unwrap()[0] < head);
        let [flow, inverse_slope] = pump_flow_at_head(curve, speed, head).unwrap();
        close(flow, q);
        close(slope * inverse_slope, T::ONE);
        assert!(pump_flow_at_head(curve, speed, head + t(0.1)).unwrap()[0] < flow);
    }
    let tank = tank::<T>();
    let area = tank_area(&tank).unwrap();
    let curve = [
        [T::ZERO, T::ZERO],
        [t(3.), area * t(3.)],
        [t(7.), area * t(7.)],
    ];
    let mut previous = T::ZERO;
    let mut demand = T::ZERO;
    for level in [0., 0.3, 1.7, 3., 5.3, 7.].map(t::<T>) {
        let volume = curve_tank_volume(&curve, level).unwrap();
        assert!(volume >= previous);
        previous = volume;
        close(curve_tank_level(&curve, volume).unwrap(), level);
        for inflow in [-0.17, 0.17].map(t::<T>) {
            let dt = t::<T>(0.7);
            let next = tank_step(&tank, level, inflow, dt).unwrap();
            close(next, curve_tank_step(&curve, level, inflow, dt).unwrap());
            let time = tank_fill_time(&tank, level, inflow).unwrap();
            close(time, curve_tank_fill_time(&curve, level, inflow).unwrap());
            close(
                tank_step(&tank, level, inflow, time + t(0.001)).unwrap(),
                if inflow > T::ZERO {
                    tank.max_level
                } else {
                    tank.min_level
                },
            );
            if level > T::ZERO && level < tank.max_level {
                close(
                    tank_volume(&tank, next).unwrap() - tank_volume(&tank, level).unwrap(),
                    inflow * dt,
                );
            }
        }
        close(tank_step(&tank, level, T::ZERO, T::ONE).unwrap(), level);
        let p = level * t(4.);
        let value = pressure_demand(t(0.017), t(3.), t(19.), p, t(0.7)).unwrap()[0];
        assert!(value >= demand && value <= t(0.017));
        demand = value;
        if p <= T::ZERO {
            assert_eq!(emitter_flow(t(0.017), t(0.7), p).unwrap(), [T::ZERO; 2]);
        }
    }
    for [h, v] in curve {
        assert_eq!(curve_tank_volume(&curve, h).unwrap(), v);
    }
    for time in [0., 6.9, 7., 13.9, 14., 700.].map(t::<T>) {
        close(
            pattern_factor(&[t(0.7), t(1.3)], t(7.), time).unwrap(),
            pattern_factor(&[t(0.7), t(1.3)], t(7.), time + t(14.)).unwrap(),
        );
    }
}

#[test]
fn fresh_loss_properties_both_types() {
    loss_properties::<f64>();
    loss_properties::<f32>();
    friction_properties::<f64>();
    friction_properties::<f32>();
}
#[test]
fn fresh_storage_and_pump_properties_both_types() {
    storage_and_pump_properties::<f64>();
    storage_and_pump_properties::<f32>();
}

fn boundaries<T: Float>() {
    // D3.3,6-17: Given endpoint and adjacent inputs, then the documented branches apply.
    for knot in [2000., 4000.].map(t::<T>) {
        let delta = knot * t(0.001);
        let left = darcy_friction_factor(knot - delta, t(0.002)).unwrap();
        let at = darcy_friction_factor(knot, t(0.002)).unwrap();
        let right = darcy_friction_factor(knot + delta, t(0.002)).unwrap();
        assert!(((left - at) / at).abs().to_f64() < 0.002);
        assert!(((right - at) / at).abs().to_f64() < 0.002);
        let dl = (at - left) / delta;
        let dr = (right - at) / delta;
        assert!(((dl - dr) / dl).abs().to_f64() < 0.04);
    }
    let zero = darcy_weisbach_loss(T::ZERO, t(73.), t(0.27), t(0.0002), t(1.3e-6)).unwrap();
    assert_eq!(zero[0], T::ZERO);
    assert!(zero[1] > T::ZERO);
    for rough in [T::ZERO, T::ONE] {
        assert!(colebrook_friction_factor(t(4000.), rough).is_ok());
    }
    assert_eq!(
        invalid_name(&colebrook_friction_factor(t::<T>(3999.), T::ZERO)),
        "re"
    );
    assert_eq!(
        invalid_name(&colebrook_friction_factor(t::<T>(4000.), t(1.001))),
        "rel_roughness"
    );
    assert!(matches!(
        haaland_friction_factor(t::<T>(6.9), T::ZERO),
        Err(Error::NoValue { .. })
    ));
    assert!(haaland_friction_factor(t::<T>(6.901), T::ZERO).is_ok());
}

fn pump_boundaries<T: Float>() {
    for exponent in [0.7, 1., 1.7].map(t::<T>) {
        let value = pump_gain([t(43.), t(1700.), exponent], T::ONE, T::ZERO);
        if exponent < T::ONE {
            assert!(matches!(value, Err(Error::NoValue { .. })));
        } else {
            let [h, slope] = value.unwrap();
            close(h, t(43.));
            close(
                slope,
                if exponent == T::ONE {
                    t(-1700.)
                } else {
                    T::ZERO
                },
            );
        }
    }
    for head in [43., 44.].map(t::<T>) {
        assert!(matches!(
            pump_flow_at_head([t(43.), t(1700.), t(2.)], T::ONE, head),
            Err(Error::NoValue { .. })
        ));
    }
    let near = pump_curve_three_points([
        [T::ZERO, t(43.)],
        [t(0.017), t(37.)],
        [t(0.01701), t(43. - 6. * (0.01701_f64 / 0.017).powi(2))],
    ])
    .unwrap();
    close(
        pump_gain(near, T::ONE, t(0.01701)).unwrap()[0],
        t(43. - 6. * (0.01701_f64 / 0.017).powi(2)),
    );
    assert_eq!(
        invalid_name(&pump_curve_three_points([
            [T::ZERO, t(43.)],
            [t(0.017), t(37.)],
            [t(0.017), t(19.)]
        ])),
        "points"
    );
}

fn storage_boundaries<T: Float>() {
    for (p, expected) in [(-1., 0.), (0., 0.), (3., 0.), (19., 0.017), (20., 0.017)] {
        let value = pressure_demand(t::<T>(0.017), t(3.), t(19.), t(p), t(0.7)).unwrap();
        close(value[0], t(expected));
        close(value[1], T::ZERO);
    }
    for p in [3., 19.] {
        let delta = if T::EPSILON.to_f64() > 1e-10 {
            1e-4
        } else {
            1e-9
        };
        let left = pressure_demand(t::<T>(0.017), t(3.), t(19.), t(p - delta), t(0.7)).unwrap()[0];
        let right = pressure_demand(t::<T>(0.017), t(3.), t(19.), t(p + delta), t(0.7)).unwrap()[0];
        assert!((right - left).abs().to_f64() < 1e-5);
    }
    let tank = tank::<T>();
    for level in [T::ZERO, tank.max_level] {
        for inflow in [t(-1000.), t(1000.)] {
            close(
                tank_step(&tank, level, inflow, T::ONE).unwrap(),
                if inflow > T::ZERO {
                    tank.max_level
                } else {
                    T::ZERO
                },
            );
        }
        assert!(matches!(
            tank_fill_time(&tank, level, T::ZERO),
            Err(Error::NoValue { .. })
        ));
        close(
            tank_fill_time(&tank, level, if level == T::ZERO { t(-1.) } else { T::ONE }).unwrap(),
            T::ZERO,
        );
    }
    for (time, expected) in [(0., 0.7), (6.999, 0.7), (7., 1.3), (7.001, 1.3), (14., 0.7)] {
        close(
            pattern_factor(&[t::<T>(0.7), t(1.3)], t(7.), t(time)).unwrap(),
            t(expected),
        );
    }
    for curve in [
        vec![],
        vec![[T::ZERO, T::ZERO]],
        vec![[T::ZERO, T::ZERO], [T::ZERO, T::ONE]],
        vec![[T::ZERO, T::ZERO], [T::ONE, T::ZERO]],
        vec![[T::ONE, T::ONE], [T::ZERO, t(2.)]],
    ] {
        assert_eq!(
            invalid_name(&curve_tank_volume(&curve, t(f64::NAN))),
            "curve"
        );
        assert_eq!(
            invalid_name(&curve_tank_level(&curve, t(f64::NAN))),
            "curve"
        );
    }
}

#[test]
fn endpoint_branches_both_types() {
    boundaries::<f64>();
    boundaries::<f32>();
    pump_boundaries::<f64>();
    pump_boundaries::<f32>();
    storage_boundaries::<f64>();
    storage_boundaries::<f32>();
}

#[test]
fn representable_loss_survives_resistance_overflow() {
    // D3.4-5: independent log formula is finite even though the f32 resistance overflows.
    let (q, length, diameter, c) = (1e-20_f64, 73., 5e-9, 117.);
    assert!(matches!(
        hazen_williams_resistance(
            f32::from_f64(length),
            f32::from_f64(diameter),
            f32::from_f64(c)
        ),
        Err(Error::NoValue { .. })
    ));
    let n = 1. / 0.54;
    let area = core::f64::consts::PI * diameter * diameter / 4.;
    let expected = length * ((q / area) / (0.849 * c * (diameter / 4.).powf(0.63))).powf(n);
    close(
        hazen_williams_loss(q, length, diameter, c).unwrap()[0],
        expected,
    );
    close(
        hazen_williams_loss(
            f32::from_f64(q),
            f32::from_f64(length),
            f32::from_f64(diameter),
            f32::from_f64(c),
        )
        .unwrap()[0],
        f32::from_f64(expected),
    );
    assert!(matches!(
        minor_loss(1e20_f32, 0.27, 1.7),
        Err(Error::NoValue { .. })
    ));
    let expected = 1.7 * (1e20_f64 / (core::f64::consts::PI * 0.27_f64.powi(2) / 4.)).powi(2)
        / (2. * ricemath_fluid_network::GRAVITY);
    close(minor_loss(1e20_f64, 0.27, 1.7).unwrap()[0], expected);
}

fn solve<T: Float>(net: &Network<'_, T>, options: &Options<T>) -> Result<(Vec<T>, Vec<T>), Error> {
    let mut work = vec![T::ZERO; work_len(net.junctions.len(), net.pipes.len())];
    let mut heads = vec![T::ZERO; net.junctions.len()];
    let mut flows = vec![T::ZERO; net.pipes.len()];
    gga_solve(
        net,
        |i, q| pipe_loss(Law::HazenWilliams, &net.pipes[i], q),
        options,
        &mut work,
        &mut heads,
        &mut flows,
    )?;
    Ok((heads, flows))
}

fn network_properties<T: Float>() {
    // D3.18-20,23 and D4.14: independent continuity and energy residuals, all errors.
    let junctions = [Junction {
        elevation: t::<T>(17.),
        demand: t(0.017),
    }];
    let fixed = [FixedHead { head: t::<T>(43.) }, FixedHead { head: t(41.) }];
    let pipes = [
        pipe::<T>(),
        Pipe {
            start: 1,
            end: 2,
            ..pipe()
        },
        Pipe {
            open: false,
            ..pipe()
        },
    ];
    let net = Network {
        junctions: &junctions,
        fixed: &fixed,
        pipes: &pipes,
    };
    let (heads, flows) = solve(&net, &Options::standard()).unwrap();
    close(flows[0], junctions[0].demand);
    close(flows[2], T::ZERO);
    for (p, &q) in pipes.iter().zip(&flows).filter(|(p, _)| p.open) {
        let head = |node: usize| {
            if node == 0 {
                heads[0]
            } else {
                fixed[node - 1].head
            }
        };
        close(
            pipe_loss(Law::HazenWilliams, p, q).unwrap()[0],
            head(p.start) - head(p.end),
        );
    }
    network_errors(&net);
    let mut island = pipes;
    island[0].open = false;
    assert!(matches!(
        solve(
            &Network {
                pipes: &island,
                ..net
            },
            &Options::standard()
        ),
        Err(Error::Singular { junction: 0 })
    ));
}

fn network_errors<T: Float>(net: &Network<'_, T>) {
    assert!(matches!(
        solve(
            net,
            &Options {
                max_iterations: 1,
                ..Options::standard()
            }
        ),
        Err(Error::NoConvergence { iterations: 1 })
    ));
    for (work, heads, flows, name) in [(0, 1, 3, "work"), (8, 0, 3, "heads"), (8, 1, 0, "flows")] {
        assert_eq!(
            invalid_name(&gga_solve(
                net,
                |_, _| Ok([T::ONE; 2]),
                &Options::standard(),
                &mut vec![T::ZERO; work],
                &mut vec![T::ZERO; heads],
                &mut vec![T::ZERO; flows]
            )),
            name
        );
    }
    let failure = Error::NoValue {
        reason: "test callback",
    };
    assert_eq!(
        gga_solve(
            net,
            |_, _| Err(failure),
            &Options::standard(),
            &mut [T::ZERO; 8],
            &mut [T::ZERO; 1],
            &mut [T::ZERO; 3]
        ),
        Err(failure)
    );
}

#[test]
fn network_residuals_and_errors_both_types() {
    network_properties::<f64>();
    network_properties::<f32>();
}

fn run_eps<T: Float>(
    m: &ricemath_fluid_network::eps::EpsModel<'_, T>,
) -> Result<([T; 2], [T; 2], [T; 3]), Error> {
    use ricemath_fluid_network::eps::{EpsBuffers, EpsResults, eps_run};
    let mut junction_buffer = [Junction {
        elevation: T::ZERO,
        demand: T::ZERO,
    }];
    let (mut heads, mut flows, mut levels) = ([T::ZERO; 2], [T::ZERO; 2], [T::ZERO; 3]);
    eps_run(
        m,
        &Options::standard(),
        EpsBuffers {
            work: &mut [T::ZERO; 4],
            junctions: &mut junction_buffer,
            fixed: &mut [FixedHead { head: T::ZERO }],
        },
        EpsResults {
            heads: &mut heads,
            flows: &mut flows,
            levels: &mut levels,
        },
    )?;
    Ok::<_, Error>((heads, flows, levels))
}

fn eps_checks<T: Float>() {
    use ricemath_fluid_network::eps::EpsModel;
    // D3.21 and D4.15: first-step independent solve and subsequent storage balance.
    let j = [Junction {
        elevation: t::<T>(17.),
        demand: t(0.017),
    }];
    let tanks = [tank::<T>()];
    let pipes = [pipe::<T>()];
    let pattern = [T::ONE, t(1.3)];
    let mut model = EpsModel {
        junctions: &j,
        reservoirs: &[],
        tanks: &tanks,
        pipes: &pipes,
        law: Law::HazenWilliams,
        pattern: &pattern,
        pattern_step: T::ONE,
        hydraulic_step: T::ONE,
        steps: 2,
    };
    let (heads, flows, levels) = run_eps(&model).unwrap();
    let fixed = [FixedHead {
        head: tanks[0].elevation + tanks[0].init_level,
    }];
    let (h, q) = solve(
        &Network {
            junctions: &j,
            fixed: &fixed,
            pipes: &pipes,
        },
        &Options::standard(),
    )
    .unwrap();
    close(heads[0], h[0]);
    close(flows[0], q[0]);
    for i in 0..2 {
        close(
            tank_area(&tanks[0]).unwrap() * (levels[i + 1] - levels[i]),
            -flows[i] * model.hydraulic_step,
        );
    }
    for (field, name) in [(0, "hydraulic_step"), (1, "pattern_step"), (2, "pattern")] {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0., -1.] {
            let factors = [t::<T>(bad)];
            let mut m = model;
            match field {
                0 => m.hydraulic_step = t(bad),
                1 => m.pattern_step = t(bad),
                _ => m.pattern = &factors,
            }
            if field != 2 || bad != 0. {
                assert_eq!(invalid_name(&run_eps(&m)), name);
            }
        }
    }
    model.steps = 0;
    assert_eq!(invalid_name(&run_eps(&model)), "steps");
    model.steps = 2;
    model.pattern = &[];
    assert_eq!(invalid_name(&run_eps(&model)), "pattern");
    let full = [Tank {
        init_level: tanks[0].max_level,
        ..tanks[0]
    }];
    let inflow = [Junction {
        demand: t(-0.017),
        ..j[0]
    }];
    model.tanks = &full;
    model.junctions = &inflow;
    model.pattern = &pattern;
    let (_, flows, levels) = run_eps(&model).unwrap();
    assert!(flows.iter().all(|q| *q < T::ZERO));
    assert!(levels.iter().all(|h| *h == full[0].max_level));
}

fn parser_checks<T: Float>() {
    use ricemath_fluid_network::inp::{FlowUnits, InpTables, inp_counts, inp_read};
    // D3.22-23, D4.16: independently authored text; no unit conversion on read.
    let text = "; fresh case\n[pipes]\nP\tR J 7.3e1 .27 117 1.7 closed\n[junctions]\nJ 17 .017\n[reservoirs]\nR 43\n[options]\nunits LPS\n[end]\n";
    let parse = |text: &str| {
        let (mut ji, mut ri, mut pi) = ([""], [""], [""]);
        let mut j = [Junction {
            elevation: T::ZERO,
            demand: T::ZERO,
        }];
        let mut r = [FixedHead { head: T::ZERO }];
        let mut p = [pipe::<T>()];
        let options = inp_read(
            text,
            &mut InpTables {
                junction_ids: &mut ji,
                junctions: &mut j,
                reservoir_ids: &mut ri,
                reservoirs: &mut r,
                tank_ids: &mut [],
                tanks: &mut [],
                pipe_ids: &mut pi,
                pipes: &mut p,
            },
        )?;
        Ok::<_, Error>((j, r, p, options))
    };
    let counts = inp_counts(text).unwrap();
    let (j, r, p, options) = parse(text).unwrap();
    assert_eq!(
        [
            counts.junctions,
            counts.reservoirs,
            counts.pipes,
            counts.tanks
        ],
        [j.len(), r.len(), p.len(), 0]
    );
    close(j[0].demand, t(0.017));
    close(j[0].elevation, t(17.));
    close(r[0].head, t(43.));
    close(p[0].length, t(73.));
    close(p[0].diameter, t(0.27));
    close(p[0].roughness, t(117.));
    close(p[0].minor_loss, t(1.7));
    assert_eq!(options.units, FlowUnits::Lps);
    assert!(!p[0].open);
    assert_eq!((p[0].start, p[0].end), (1, 0));
    let round_trip = format!(
        "[junctions]\nJ {} {}\n[reservoirs]\nR {}\n[pipes]\nP R J {} {} {} {} CLOSED\n[options]\nUNITS LPS\n",
        j[0].elevation.to_f64(),
        j[0].demand.to_f64(),
        r[0].head.to_f64(),
        p[0].length.to_f64(),
        p[0].diameter.to_f64(),
        p[0].roughness.to_f64(),
        p[0].minor_loss.to_f64()
    );
    let (jj, rr, pp, oo) = parse(&round_trip).unwrap();
    assert_eq!((j, r, p, options), (jj, rr, pp, oo));
    for (from, to, line) in [
        ("17 .017", "bad .017", 6),
        ("R J", "R missing", 3),
        ("closed", "CV", 3),
    ] {
        let result = parse(&text.replace(from, to));
        assert!(
            matches!(result, Err(Error::Parse { line: n, .. }) if n == line),
            "{from}: {result:?}"
        );
    }
    assert!(matches!(
        inp_counts("bad data\n"),
        Err(Error::Parse { line: 1, .. })
    ));
}

#[test]
fn eps_and_parser_properties_both_types() {
    eps_checks::<f64>();
    eps_checks::<f32>();
    parser_checks::<f64>();
    parser_checks::<f32>();
}

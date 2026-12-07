//! SVERIF-2 checks: the fresh oracle points of `tests/sverif/generated/fresh_points.tsv`
//! (f64 and f32) and the edge checks of the definitions of done in `docs/sverif/dod.md`.

use std::fs;

use ricemath_fluid_network::darcy::{
    churchill_friction_factor as churchill, colebrook_friction_factor as colebrook,
    haaland_friction_factor as haaland,
};
use ricemath_fluid_network::darcy::{
    darcy_friction_factor as darcy_factor, darcy_weisbach_loss as darcy_loss, reynolds,
};
use ricemath_fluid_network::demand::{emitter_flow, pressure_demand};
use ricemath_fluid_network::headloss::{
    hazen_williams_loss as hazen_loss, hazen_williams_resistance as hazen_resistance,
};
use ricemath_fluid_network::manning::manning_loss;
use ricemath_fluid_network::minor::minor_loss;
use ricemath_fluid_network::pump::{
    pump_curve_one_point as one_point, pump_curve_three_points as three_points,
    pump_flow_at_head as inverse_pump, pump_gain,
};
use ricemath_fluid_network::tank::{
    curve_tank_fill_time as curve_fill_time, curve_tank_level as curve_level,
    curve_tank_step as curve_step, curve_tank_volume as curve_volume, pattern_factor, tank_area,
    tank_fill_time, tank_step, tank_volume,
};
use ricemath_fluid_network::{Error, Float};
use ricemath_fluid_network::{
    FixedHead, Junction, Law, Network, Options, Pipe, Tank, gga_solve, pipe_loss, work_len,
};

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

fn pipe_fields<T: Float>(a: &[T]) -> Pipe<T> {
    let [length, diameter, roughness, minor_loss] = a[..4].try_into().unwrap();
    Pipe {
        length,
        diameter,
        roughness,
        minor_loss,
        ..pipe()
    }
}
fn tank_fields<T: Float>(a: &[T]) -> Tank<T> {
    let [elevation, min_level, init_level, max_level, diameter] = a[..5].try_into().unwrap();
    Tank {
        elevation,
        min_level,
        init_level,
        max_level,
        diameter,
    }
}
fn junction<T: Float>(elevation: T, demand: T) -> Junction<T> {
    Junction { elevation, demand }
}
fn network<'a, T: Float>(
    junctions: &'a [Junction<T>],
    fixed: &'a [FixedHead<T>],
    pipes: &'a [Pipe<T>],
) -> Network<'a, T> {
    Network {
        junctions,
        fixed,
        pipes,
    }
}
fn call_model<T: Float>(function: &str, a: &[T]) -> Result<Vec<T>, Error> {
    Ok(match function {
        "tank_check" | "area" | "volume" | "step" | "fill_time" => {
            let tank = tank_fields(a);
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
            let p = pipe_fields(a);
            let law = match function {
                "pipe_hw" => Law::HazenWilliams,
                "pipe_cm" => Law::ChezyManning,
                _ => Law::DarcyWeisbach { viscosity: a[5] },
            };
            pipe_loss(law, &p, a[4])?.to_vec()
        }
        "network" | "gga" => {
            let j = [junction(a[0], a[1])];
            let f = [FixedHead { head: a[2] }];
            let p = [pipe_fields(&a[3..])];
            let net = network(&j, &f, &p);
            net.check()?;
            if function == "gga" {
                solve(&net, &Options::standard())?;
            }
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

macro_rules! invalid_cases {
    ($($call:expr => $name:expr $(, $message:expr)?;)*) => {
        $(assert_eq!(invalid_name(&$call), $name $(, $message)?);)*
    };
}
macro_rules! error_cases {
    ($($call:expr => $pattern:pat,)*) => { $(assert!(matches!($call, $pattern));)* };
}

// One catalogue drives replay and both argument matrices.
macro_rules! argument_cases {
    ($a:ident; $($name:literal: $args:expr => $names:expr, $result:expr;)*) => {
        fn cases() -> Vec<(&'static str, Vec<f64>, Vec<&'static str>)> {
            vec![$(($name, $args.to_vec(), $names)),*]
        }
        fn call<T: Float>(function: &str, $a: &[T]) -> Result<Vec<T>, Error> {
            Ok(match function { $($name => $result,)* other => panic!("unknown function {other}") })
        }
    };
}
argument_cases! { a;
    "hazen_williams_resistance": [73., 0.27, 117.] => vec!["length", "diameter", "c"], vec![hazen_resistance(a[0], a[1], a[2])?];
    "hazen_williams_loss": [0.017, 73., 0.27, 117.] => vec!["q", "length", "diameter", "c"], hazen_loss(a[0], a[1], a[2], a[3])?.to_vec();
    "reynolds": [0.017, 0.27, 1.3e-6] => vec!["q", "diameter", "viscosity"], vec![reynolds(a[0], a[1], a[2])?];
    "darcy_friction_factor": [17000., 0.002] => vec!["re", "rel_roughness"], vec![darcy_factor(a[0], a[1])?];
    "darcy_weisbach_loss": [0.017, 73., 0.27, 0.0002, 1.3e-6] => vec!["q", "length", "diameter", "roughness", "viscosity"], darcy_loss(a[0], a[1], a[2], a[3], a[4])?.to_vec();
    "manning_loss": [0.017, 73., 0.27, 0.014] => vec!["q", "length", "diameter", "n"], manning_loss(a[0], a[1], a[2], a[3])?.to_vec();
    "minor_loss": [0.017, 0.27, 1.7] => vec!["q", "diameter", "k"], minor_loss(a[0], a[1], a[2])?.to_vec();
    "pump_curve_one_point": [0.017, 37.] => vec!["flow", "head"], one_point(a[0], a[1])?.to_vec();
    "emitter_flow": [0.017, 0.7, 13.] => vec!["coefficient", "exponent", "pressure"], emitter_flow(a[0], a[1], a[2])?.to_vec();
    "colebrook": [17000., 0.002] => vec!["re", "rel_roughness"], colebrook(a[0], a[1])?.to_vec();
    "churchill": [17000., 0.002] => vec!["re", "rel_roughness"], vec![churchill(a[0], a[1])?];
    "haaland": [17000., 0.002] => vec!["re", "rel_roughness"], vec![haaland(a[0], a[1])?];
    "three_points": [0., 43., 0.017, 37., 0.034, 19.] => vec!["points"; 6], three_points([[a[0], a[1]], [a[2], a[3]], [a[4], a[5]]])?.to_vec();
    "gain": [43., 1700., 2., 1.3, 0.017] => vec!["curve", "curve", "curve", "speed", "q"], pump_gain([a[0], a[1], a[2]], a[3], a[4])?.to_vec();
    "inverse": [43., 1700., 2., 1.3, 37.] => vec!["curve", "curve", "curve", "speed", "head"], inverse_pump([a[0], a[1], a[2]], a[3], a[4])?.to_vec();
    "pressure": [0.017, 3., 19., 11., 0.7] => vec!["required", "p_min", "p_required", "pressure", "exponent"], pressure_demand(a[0], a[1], a[2], a[3], a[4])?.to_vec();
    "pattern": [0.7, 1.3, 7., 13.] => vec!["factors", "factors", "step", "time"], vec![pattern_factor(&a[..2], a[2], a[3])?];
    "curve_volume": [0., 0., 7., 31., 3.] => vec!["curve", "curve", "curve", "curve", "level"], vec![curve_volume(&[[a[0], a[1]], [a[2], a[3]]], a[4])?];
    "curve_level": [0., 0., 7., 31., 13.] => vec!["curve", "curve", "curve", "curve", "volume"], vec![curve_level(&[[a[0], a[1]], [a[2], a[3]]], a[4])?];
    "curve_time": [0., 0., 7., 31., 3., 0.17] => vec!["curve", "curve", "curve", "curve", "level", "inflow"], vec![curve_fill_time(&[[a[0], a[1]], [a[2], a[3]]], a[4], a[5])?];
    "curve_step": [0., 0., 7., 31., 3., 0.17, 2.] => vec!["curve", "curve", "curve", "curve", "level", "inflow", "dt"], vec![curve_step(&[[a[0], a[1]], [a[2], a[3]]], a[4], a[5], a[6])?];
    "tank_check": [17., 0., 3., 7., 2.7] => vec!["elevation", "min_level", "init_level", "max_level", "diameter"], call_model("tank_check", a)?;
    "area": [17., 0., 3., 7., 2.7] => vec!["elevation", "min_level", "init_level", "max_level", "diameter"], call_model("area", a)?;
    "volume": [17., 0., 3., 7., 2.7, 3.] => vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level"], call_model("volume", a)?;
    "step": [17., 0., 3., 7., 2.7, 3., 0.17, 2.] => vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level", "inflow", "dt"], call_model("step", a)?;
    "fill_time": [17., 0., 3., 7., 2.7, 3., 0.17] => vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level", "inflow"], call_model("fill_time", a)?;
    "pipe_hw": [73., 0.27, 117., 1.7, 0.017] => vec!["pipe", "pipe", "pipe", "pipe", "q"], call_model("pipe_hw", a)?;
    "pipe_cm": [73., 0.27, 0.014, 1.7, 0.017] => vec!["pipe", "pipe", "pipe", "pipe", "q"], call_model("pipe_cm", a)?;
    "pipe_dw": [73., 0.27, 0.0002, 1.7, 0.017, 1.3e-6] => vec!["pipe", "pipe", "pipe", "pipe", "q", "law"], call_model("pipe_dw", a)?;
    "gga": [17., 0.017, 43., 73., 0.27, 117., 1.7] => vec!["junctions", "junctions", "fixed", "pipes", "pipes", "pipes", "pipes"], call_model("gga", a)?;
    "network": [17., 0.017, 43., 73., 0.27, 117., 1.7] => vec!["junctions", "junctions", "fixed", "pipes", "pipes", "pipes", "pipes"], call_model("network", a)?;
    "options": [0.0001] => vec!["options"], call_model("options", a)?;
}

fn nonfinite_matrix<T: Float>() {
    for (function, args, names) in cases() {
        let baseline: Vec<T> = args.iter().map(|&v| T::from_f64(v)).collect();
        assert!(call(function, &baseline).is_ok(), "baseline {function}");
        for (i, name) in names.iter().enumerate() {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a = baseline.clone();
                a[i] = T::from_f64(bad);
                invalid_cases! { call(function, &a) => *name, "{function} argument {i}: {bad}"; };
            }
        }
    }
}

#[test]
fn first_invalid_argument_across_the_matrix() {
    for (function, args, names) in cases() {
        if function == "pipe_dw" {
            continue;
        } // Viscosity is checked before the pipe.
        for i in 0..args.len().saturating_sub(1) {
            let mut a = args.clone();
            a[i] = f64::NAN;
            a[i + 1] = f64::INFINITY;
            invalid_cases! { call(function, &a) => names[i], "{function}"; };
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
    tank_fields(&[17., 0., 3., 7., 2.7].map(t))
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

macro_rules! domains {
    ($function:expr; $($pattern:pat => $valid:expr;)*) => {
        match $function { $($pattern => $valid),* }
    };
}

fn in_domain(function: &str, a: &[f64]) -> bool {
    let positive = |indices: &[usize]| indices.iter().all(|&i| a[i] > 0.);
    domains! { function;
        "three_points" => { a[0] == 0. && a[2] > 0. && a[4] > a[2] && a[1] > a[3] && a[3] > a[5] && a[5] >= 0. };
        "pressure" => a[0] >= 0. && a[2] > a[1] && a[4] > 0.;
        "pattern" => a[0] >= 0. && a[1] >= 0. && a[2] > 0. && a[3] >= 0.;
        "curve_volume" | "curve_level" | "curve_time" | "curve_step" => { let query = if function == "curve_level" { (a[1], a[3]) } else { (a[0], a[2]) }; a[0] >= 0. && a[1] >= 0. && a[2] > a[0] && a[3] > a[1] && a[4] >= query.0 && a[4] <= query.1 && (function != "curve_step" || a[6] > 0.) };
        "tank_check" | "area" | "volume" | "step" | "fill_time" => { a[1] >= 0. && a[2] >= a[1] && a[3] >= a[2] && a[4] > 0. && (a.len() < 6 || (a[5] >= a[1] && a[5] <= a[3])) && (function != "step" || a[7] > 0.) };
        "pipe_hw" | "pipe_cm" | "pipe_dw" => { positive(&[0, 1, 2]) && a[3] >= 0. && (function != "pipe_dw" || a[5] > 0.) };
        "network" => positive(&[3, 4, 5]) && a[6] >= 0.;
        "gain" | "inverse" => { positive(&[0, 2, 3]) && a[1] >= 0. && a[4] >= 0. && (function != "inverse" || a[1] > 0.) };
        "emitter_flow" => a[0] >= 0. && a[1] > 0.;
        "minor_loss" => a[1] > 0. && a[2] >= 0.;
        "reynolds" => positive(&[1, 2]);
        "darcy_weisbach_loss" => positive(&[1, 2, 4]) && a[3] >= 0.;
        "hazen_williams_loss" | "manning_loss" => positive(&[1, 2, 3]);
        "darcy_friction_factor" => a[0] > 0. && a[1] >= 0.;
        "colebrook" => a[0] >= 4000. && (0. ..=1.).contains(&a[1]);
        "churchill" | "haaland" => a[0] > 0. && (0. ..=1.).contains(&a[1]);
        _ => a.iter().all(|&v| v > 0.);
    }
}

fn finite_matrix<T: Float>(tiny: f64, largest: f64) {
    for (function, args, _) in cases().into_iter().filter(|(name, _, _)| *name != "gga") {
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

macro_rules! identities {
    ($($left:expr => $right:expr;)*) => { $(assert_eq!($left, $right);)* };
}
macro_rules! equivalences {
    ($($left:expr => $right:expr;)*) => { $(close($left, $right);)* };
}

fn loss_properties<T: Float>() {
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
            equivalences! { pos[1] => neg[1]; };
        }
        let h = hazen_loss(q, t(73.), t(0.27), t(117.)).unwrap();
        equivalences! { h[0] * t(2.) => hazen_loss(q, t(146.), t(0.27), t(117.)).unwrap()[0]; };
        equivalences! { h[0] => hazen_resistance(t::<T>(73.), t(0.27), t(117.)).unwrap() * q.powf(t(1. / 0.54)); };
        equivalences! { h[1] => t::<T>(1. / 0.54) * h[0] / q; };
        assert!(hazen_loss(q, t(73.), t(0.31), t(117.)).unwrap()[0] < h[0]);
        assert!(hazen_loss(q, t(73.), t(0.27), t(137.)).unwrap()[0] < h[0]);
        let m = manning_loss(q, t(73.), t(0.27), t(0.014)).unwrap();
        equivalences! { m[1] => t::<T>(2.) * m[0] / q; };
        equivalences! { t::<T>(4.) * m[0] => manning_loss(q * t(2.), t(73.), t(0.27), t(0.014)).unwrap()[0]; };
        equivalences! { t::<T>(4.) * m[0] => manning_loss(q, t(73.), t(0.27), t(0.028)).unwrap()[0]; };
        let k = minor_loss(q, t(0.27), t(1.7)).unwrap();
        equivalences! { k[1] => t::<T>(2.) * k[0] / q; };
        equivalences! { t::<T>(2.) * k[0] => minor_loss(q, t(0.27), t(3.4)).unwrap()[0]; };
        assert_eq!(minor_loss(q, t(0.27), T::ZERO).unwrap(), [T::ZERO; 2]);
    }
}

fn storage_and_pump_properties<T: Float>() {
    let points = [[t::<T>(0.), t(43.)], [t(0.017), t(37.)], [t(0.034), t(19.)]];
    let curve = three_points(points).unwrap();
    for [q, h] in points {
        equivalences! { pump_gain(curve, T::ONE, q).unwrap()[0] => h; };
    }
    let one = one_point(t::<T>(0.023), t(31.)).unwrap();
    equivalences! { pump_gain(one, T::ONE, t(0.023)).unwrap()[0] => t(31.); };
    for q in [0.007, 0.013, 0.023].map(t::<T>) {
        let speed = t::<T>(1.3);
        let [head, slope] = pump_gain(curve, speed, q).unwrap();
        equivalences! { head => speed * speed * pump_gain(curve, T::ONE, q / speed).unwrap()[0]; };
        assert!(pump_gain(curve, speed, q * t(1.1)).unwrap()[0] < head);
        let [flow, inverse_slope] = inverse_pump(curve, speed, head).unwrap();
        equivalences! { flow => q; };
        equivalences! { slope * inverse_slope => T::ONE; };
        assert!(inverse_pump(curve, speed, head + t(0.1)).unwrap()[0] < flow);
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
        let volume = curve_volume(&curve, level).unwrap();
        assert!(volume >= previous);
        previous = volume;
        equivalences! { curve_level(&curve, volume).unwrap() => level; };
        for inflow in [-0.17, 0.17].map(t::<T>) {
            let dt = t::<T>(0.7);
            let next = tank_step(&tank, level, inflow, dt).unwrap();
            equivalences! { next => curve_step(&curve, level, inflow, dt).unwrap(); };
            let time = tank_fill_time(&tank, level, inflow).unwrap();
            equivalences! { time => curve_fill_time(&curve, level, inflow).unwrap(); };
            equivalences! { tank_step(&tank, level, inflow, time + t(0.001)).unwrap() => if inflow > T::ZERO { tank.max_level } else { tank.min_level }; };
            if level > T::ZERO && level < tank.max_level {
                equivalences! { tank_volume(&tank, next).unwrap() - tank_volume(&tank, level).unwrap() => inflow * dt; };
            }
        }
        equivalences! { tank_step(&tank, level, T::ZERO, T::ONE).unwrap() => level; };
        let p = level * t(4.);
        let value = pressure_demand(t(0.017), t(3.), t(19.), p, t(0.7)).unwrap()[0];
        assert!(value >= demand && value <= t(0.017));
        demand = value;
        if p <= T::ZERO {
            assert_eq!(emitter_flow(t(0.017), t(0.7), p).unwrap(), [T::ZERO; 2]);
        }
    }
    for [h, v] in curve {
        assert_eq!(curve_volume(&curve, h).unwrap(), v);
    }
    for time in [0., 6.9, 7., 13.9, 14., 700.].map(t::<T>) {
        equivalences! { pattern_factor(&[t(0.7), t(1.3)], t(7.), time).unwrap() => pattern_factor(&[t(0.7), t(1.3)], t(7.), time + t(14.)).unwrap(); };
    }
}

#[test]
fn representable_loss_survives_resistance_overflow() {
    let (q, length, diameter, c) = (1e-20_f64, 73., 5e-9, 117.);
    error_cases! { hazen_resistance( f32::from_f64(length), f32::from_f64(diameter), f32::from_f64(c) ) => Err(Error::NoValue { .. }), };
    let n = 1. / 0.54;
    let area = core::f64::consts::PI * diameter * diameter / 4.;
    let expected = length * ((q / area) / (0.849 * c * (diameter / 4.).powf(0.63))).powf(n);
    equivalences! { hazen_loss(q, length, diameter, c).unwrap()[0] => expected; };
    equivalences! { hazen_loss( f32::from_f64(q), f32::from_f64(length), f32::from_f64(diameter), f32::from_f64(c), ) .unwrap()[0] => f32::from_f64(expected); };
    error_cases! { minor_loss(1e20_f32, 0.27, 1.7) => Err(Error::NoValue { .. }), };
    let expected = 1.7 * (1e20_f64 / (core::f64::consts::PI * 0.27_f64.powi(2) / 4.)).powi(2)
        / (2. * ricemath_fluid_network::GRAVITY);
    equivalences! { minor_loss(1e20_f64, 0.27, 1.7).unwrap()[0] => expected; };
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
    let junctions = [junction(t::<T>(17.), t(0.017))];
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
    let net = network(&junctions, &fixed, &pipes);
    let (heads, flows) = solve(&net, &Options::standard()).unwrap();
    equivalences! { flows[0] => junctions[0].demand; };
    equivalences! { flows[2] => T::ZERO; };
    for (p, &q) in pipes.iter().zip(&flows).filter(|(p, _)| p.open) {
        let head = |node: usize| {
            if node == 0 {
                heads[0]
            } else {
                fixed[node - 1].head
            }
        };
        equivalences! { pipe_loss(Law::HazenWilliams, p, q).unwrap()[0] => head(p.start) - head(p.end); };
    }
    let mut island = pipes;
    island[0].open = false;
    error_cases! { solve( &Network { pipes: &island, ..net }, &Options::standard() ) => Err(Error::Singular { junction: 0 }), };
}

type EpsOutput<T> = ([T; 2], [T; 2], [T; 3]);
fn run_eps<T: Float>(
    m: &ricemath_fluid_network::eps::EpsModel<'_, T>,
) -> Result<EpsOutput<T>, Error> {
    use ricemath_fluid_network::eps::{EpsBuffers, EpsResults, eps_run};
    let mut junction_buffer = [junction(T::ZERO, T::ZERO)];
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
    let j = [junction(t::<T>(17.), t(0.017))];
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
    let (h, q) = solve(&network(&j, &fixed, &pipes), &Options::standard()).unwrap();
    equivalences! { heads[0] => h[0]; };
    equivalences! { flows[0] => q[0]; };
    for i in 0..2 {
        equivalences! { tank_area(&tanks[0]).unwrap() * (levels[i + 1] - levels[i]) => -flows[i] * model.hydraulic_step; };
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
                invalid_cases! { run_eps(&m) => name; };
            }
        }
    }
    model.steps = 0;
    invalid_cases! { run_eps(&model) => "steps"; };
    model.steps = 2;
    model.pattern = &[];
    invalid_cases! { run_eps(&model) => "pattern"; };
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

macro_rules! both_types {
    ($($name:ident: $($check:ident),+;)*) => { $(
        #[test]
        fn $name() { $($check::<f64>(); $check::<f32>();)+ }
    )* };
}
both_types! {
    fresh_loss_properties_both_types: loss_properties;
    fresh_storage_and_pump_properties_both_types: storage_and_pump_properties;
    network_residuals_and_errors_both_types: network_properties;
    eps_properties_both_types: eps_checks;
}

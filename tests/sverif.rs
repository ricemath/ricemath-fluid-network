//! SVERIF-2 checks: the fresh oracle points of `tests/sverif/generated/fresh_points.tsv`
//! (f64 and f32) and the edge checks of the definitions of done in `docs/sverif/dod.md`.

use std::fs;

use ricemath_fluid_network::darcy::{darcy_friction_factor, darcy_weisbach_loss, reynolds};
use ricemath_fluid_network::demand::{emitter_flow, pressure_demand};
use ricemath_fluid_network::headloss::{hazen_williams_loss, hazen_williams_resistance};
use ricemath_fluid_network::manning::manning_loss;
use ricemath_fluid_network::minor::minor_loss;
use ricemath_fluid_network::pump::{pump_curve_one_point, pump_curve_three_points, pump_gain, pump_flow_at_head};
use ricemath_fluid_network::darcy::{colebrook_friction_factor, churchill_friction_factor, haaland_friction_factor};
use ricemath_fluid_network::tank::{tank_area, tank_volume, tank_step, pattern_factor, curve_tank_volume, curve_tank_level, tank_fill_time, curve_tank_fill_time, curve_tank_step};
use ricemath_fluid_network::{Tank, Pipe, Junction, FixedHead, Network, Options, Law, pipe_loss, gga_solve, work_len};
use ricemath_fluid_network::{Error, Float};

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
        "three_points" => pump_curve_three_points([[a[0], a[1]], [a[2], a[3]], [a[4], a[5]]])?.to_vec(),
        "gain" => pump_gain([a[0], a[1], a[2]], a[3], a[4])?.to_vec(),
        "inverse" => pump_flow_at_head([a[0], a[1], a[2]], a[3], a[4])?.to_vec(),
        "pressure" => pressure_demand(a[0], a[1], a[2], a[3], a[4])?.to_vec(),
        "pattern" => vec![pattern_factor(&a[..2], a[2], a[3])?],
        "curve_volume" => vec![curve_tank_volume(&[[a[0], a[1]], [a[2], a[3]]], a[4])?],
        "curve_level" => vec![curve_tank_level(&[[a[0], a[1]], [a[2], a[3]]], a[4])?],
        "curve_time" => vec![curve_tank_fill_time(&[[a[0], a[1]], [a[2], a[3]]], a[4], a[5])?],
        "curve_step" => vec![curve_tank_step(&[[a[0], a[1]], [a[2], a[3]]], a[4], a[5], a[6])?],
        "tank_check" | "area" | "volume" | "step" | "fill_time" => {
            let tank = Tank { elevation: a[0], min_level: a[1], init_level: a[2], max_level: a[3], diameter: a[4] };
            vec![match function {
                "tank_check" => { tank.check()?; T::ZERO },
                "area" => tank_area(&tank)?,
                "volume" => tank_volume(&tank, a[5])?,
                "step" => tank_step(&tank, a[5], a[6], a[7])?,
                _ => tank_fill_time(&tank, a[5], a[6])?,
            }]
        },
        "pipe_hw" | "pipe_dw" | "pipe_cm" => {
            let p = Pipe { start: 0, end: 1, length: a[0], diameter: a[1], roughness: a[2], minor_loss: a[3], open: true };
            let law = match function { "pipe_hw" => Law::HazenWilliams, "pipe_cm" => Law::ChezyManning, _ => Law::DarcyWeisbach { viscosity: a[5] } };
            pipe_loss(law, &p, a[4])?.to_vec()
        },
        "network" => {
            let j = [Junction { elevation: a[0], demand: a[1] }];
            let f = [FixedHead { head: a[2] }];
            let p = [Pipe { start: 1, end: 0, length: a[3], diameter: a[4], roughness: a[5], minor_loss: a[6], open: true }];
            Network { junctions: &j, fixed: &f, pipes: &p }.check()?;
            vec![T::ZERO]
        },
        "options" => { Options { tolerance: a[0], max_iterations: 100 }.check()?; vec![T::ZERO] },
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
fn cases() -> Vec<(&'static str, Vec<f64>, Vec<&'static str>)> {
    vec![
        ("hazen_williams_resistance", vec![73., 0.27, 117.], vec!["length", "diameter", "c"]),
        ("hazen_williams_loss", vec![0.017, 73., 0.27, 117.], vec!["q", "length", "diameter", "c"]),
        ("reynolds", vec![0.017, 0.27, 1.3e-6], vec!["q", "diameter", "viscosity"]),
        ("darcy_friction_factor", vec![17000., 0.002], vec!["re", "rel_roughness"]),
        ("darcy_weisbach_loss", vec![0.017, 73., 0.27, 0.0002, 1.3e-6], vec!["q", "length", "diameter", "roughness", "viscosity"]),
        ("manning_loss", vec![0.017, 73., 0.27, 0.014], vec!["q", "length", "diameter", "n"]),
        ("minor_loss", vec![0.017, 0.27, 1.7], vec!["q", "diameter", "k"]),
        ("pump_curve_one_point", vec![0.017, 37.], vec!["flow", "head"]),
        ("emitter_flow", vec![0.017, 0.7, 13.], vec!["coefficient", "exponent", "pressure"]),
        ("colebrook", vec![17000., 0.002], vec!["re", "rel_roughness"]),
        ("churchill", vec![17000., 0.002], vec!["re", "rel_roughness"]),
        ("haaland", vec![17000., 0.002], vec!["re", "rel_roughness"]),
        ("three_points", vec![0., 43., 0.017, 37., 0.034, 19.], vec!["points"; 6]),
        ("gain", vec![43., 1700., 2., 1.3, 0.017], vec!["curve", "curve", "curve", "speed", "q"]),
        ("inverse", vec![43., 1700., 2., 1.3, 37.], vec!["curve", "curve", "curve", "speed", "head"]),
        ("pressure", vec![0.017, 3., 19., 11., 0.7], vec!["required", "p_min", "p_required", "pressure", "exponent"]),
        ("pattern", vec![0.7, 1.3, 7., 13.], vec!["factors", "factors", "step", "time"]),
        ("curve_volume", vec![0., 0., 7., 31., 3.], vec!["curve", "curve", "curve", "curve", "level"]),
        ("curve_level", vec![0., 0., 7., 31., 13.], vec!["curve", "curve", "curve", "curve", "volume"]),
        ("curve_time", vec![0., 0., 7., 31., 3., 0.17], vec!["curve", "curve", "curve", "curve", "level", "inflow"]),
        ("curve_step", vec![0., 0., 7., 31., 3., 0.17, 2.], vec!["curve", "curve", "curve", "curve", "level", "inflow", "dt"]),
        ("tank_check", vec![17., 0., 3., 7., 2.7], vec!["elevation", "min_level", "init_level", "max_level", "diameter"]),
        ("area", vec![17., 0., 3., 7., 2.7], vec!["elevation", "min_level", "init_level", "max_level", "diameter"]),
        ("volume", vec![17., 0., 3., 7., 2.7, 3.], vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level"]),
        ("step", vec![17., 0., 3., 7., 2.7, 3., 0.17, 2.], vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level", "inflow", "dt"]),
        ("fill_time", vec![17., 0., 3., 7., 2.7, 3., 0.17], vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level", "inflow"]),
        ("pipe_hw", vec![73., 0.27, 117., 1.7, 0.017], vec!["pipe", "pipe", "pipe", "pipe", "q"]),
        ("pipe_cm", vec![73., 0.27, 0.014, 1.7, 0.017], vec!["pipe", "pipe", "pipe", "pipe", "q"]),
        ("pipe_dw", vec![73., 0.27, 0.0002, 1.7, 0.017, 1.3e-6], vec!["pipe", "pipe", "pipe", "pipe", "q", "law"]),
        ("network", vec![17., 0.017, 43., 73., 0.27, 117., 1.7], vec!["junctions", "junctions", "fixed", "pipes", "pipes", "pipes", "pipes"]),
        ("options", vec![0.0001], vec!["options"]),
    ]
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
                assert_eq!(invalid_name(&call(function, &a)), *name, "{function} argument {i}: {bad}");
            }
        }
    }
}

#[test]
fn every_nonfinite_argument_f64() { nonfinite_matrix::<f64>(); }
#[test]
fn every_nonfinite_argument_f32() { nonfinite_matrix::<f32>(); }

fn close<T: Float>(a: T, b: T) {
    let (a, b) = (a.to_f64(), b.to_f64());
    assert!(a.is_finite() && b.is_finite());
    assert!((a - b).abs() <= 512. * T::EPSILON.to_f64() * a.abs().max(b.abs()).max(1e-20), "{a:e} != {b:e}");
}

fn t<T: Float>(x: f64) -> T { T::from_f64(x) }
fn tank<T: Float>() -> Tank<T> {
    Tank { elevation: t(17.), min_level: T::ZERO, init_level: t(3.), max_level: t(7.), diameter: t(2.7) }
}
fn pipe<T: Float>() -> Pipe<T> {
    Pipe { start: 1, end: 0, length: t(73.), diameter: t(0.27), roughness: t(117.), minor_loss: T::ZERO, open: true }
}

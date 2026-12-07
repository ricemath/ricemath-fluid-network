//! SVERIF-2 checks: the fresh oracle points of `tests/sverif/generated/fresh_points.tsv`
//! (f64 and f32) and the edge checks of the definitions of done in `docs/sverif/dod.md`.

use std::fs;

use ricemath_fluid_network::darcy::{darcy_friction_factor, darcy_weisbach_loss, reynolds};
use ricemath_fluid_network::demand::emitter_flow;
use ricemath_fluid_network::headloss::{hazen_williams_loss, hazen_williams_resistance};
use ricemath_fluid_network::manning::manning_loss;
use ricemath_fluid_network::minor::minor_loss;
use ricemath_fluid_network::pump::pump_curve_one_point;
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

#[test]
fn remaining_functions_have_fresh_points() {
    // Given the generated TSV, when coverage is counted, then every remaining API has six calls.
    let all = points();
    for name in [
        "colebrook_friction_factor", "churchill_friction_factor", "haaland_friction_factor",
        "pump_curve_three_points", "pump_gain", "pump_flow_at_head", "pressure_demand",
        "tank_area", "tank_volume", "tank_step", "pattern_factor", "curve_tank_volume",
        "curve_tank_level", "tank_fill_time", "curve_tank_fill_time", "curve_tank_step",
        "pipe_loss", "gga_solve", "eps_run", "inp_counts", "inp_read", "ldlt_solve",
    ] {
        assert!(all.iter().filter(|p| p.function == name).count() >= 6, "missing {name}");
    }
}

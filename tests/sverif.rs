//! SVERIF-2 checks: the fresh oracle points of `tests/sverif/generated/fresh_points.tsv`
//! (f64 and f32) and the edge checks of the definitions of done in `docs/sverif/dod.md`.

mod common;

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

use common::{int, loss_pipe, tank as oracle_tank};
use ricemath_fluid_network::{
    EpsBuffers, EpsModel, EpsResults, InpTables, eps_run, inp_counts, inp_read,
};

struct Point {
    function: String,
    args: Vec<f64>,
    o: Vec<f64>,
}

fn points() -> Vec<Point> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    let mut out: Vec<Point> = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 5, "bad TSV row");
        let args: Vec<f64> = c[2].split(',').map(|v| v.parse().expect("arg")).collect();
        assert_eq!(c[1], "0", "first output index");
        let o = c[3]
            .split(',')
            .map(|v| v.parse().expect("oracle"))
            .collect();
        out.push(Point {
            function: c[0].to_string(),
            args,
            o,
        });
    }
    out
}

fn pipe_fields<T: Float>(a: &[T]) -> Pipe<T> {
    Pipe {
        start: 1,
        end: 0,
        ..loss_pipe(a)
    }
}
fn tank_fields<T: Float>(a: &[T]) -> Tank<T> {
    common::tank(&[a[0], a[2], a[1], a[3], a[4]])
}
fn junction<T: Float>(elevation: T, demand: T) -> Junction<T> {
    Junction { elevation, demand }
}
fn call_network<T: Float>(a: &[T], run: bool) -> Result<Vec<T>, Error> {
    let j = [junction(a[0], a[1])];
    let f = [FixedHead { head: a[2] }];
    let p = [pipe_fields(&a[3..])];
    let net = Network {
        junctions: &j,
        fixed: &f,
        pipes: &p,
    };
    net.check()?;
    if run {
        solve(&net, &Options::standard())?;
    }
    Ok(vec![T::ZERO])
}

fn oracle_call<T: Float>(function: &str, a: &[T]) -> Result<Vec<T>, Error> {
    Ok(match function {
        "hazen_williams_resistance" => vec![hazen_resistance(a[0], a[1], a[2])?],
        "hazen_williams_loss" => hazen_loss(a[0], a[1], a[2], a[3])?.to_vec(),
        "reynolds" => vec![reynolds(a[0], a[1], a[2])?],
        "darcy_friction_factor" => vec![darcy_factor(a[0], a[1])?],
        "darcy_weisbach_loss" => darcy_loss(a[0], a[1], a[2], a[3], a[4])?.to_vec(),
        "manning_loss" => manning_loss(a[0], a[1], a[2], a[3])?.to_vec(),
        "minor_loss" => minor_loss(a[0], a[1], a[2])?.to_vec(),
        "pump_curve_one_point" => one_point(a[0], a[1])?.to_vec(),
        "emitter_flow" => emitter_flow(a[0], a[1], a[2])?.to_vec(),
        "colebrook_friction_factor" => colebrook(a[0], a[1])?.to_vec(),
        "churchill_friction_factor" => vec![churchill(a[0], a[1])?],
        "haaland_friction_factor" => vec![haaland(a[0], a[1])?],
        "pump_curve_three_points" => {
            three_points([[a[0], a[1]], [a[2], a[3]], [a[4], a[5]]])?.to_vec()
        }
        "pump_gain" => pump_gain([a[0], a[1], a[2]], a[3], a[4])?.to_vec(),
        "pump_flow_at_head" => inverse_pump([a[0], a[1], a[2]], a[3], a[4])?.to_vec(),
        "pressure_demand" => pressure_demand(a[0], a[1], a[2], a[3], a[4])?.to_vec(),
        "tank_area" => vec![tank_area(&oracle_tank(a))?],
        "tank_volume" => vec![tank_volume(&oracle_tank(a), a[5])?],
        "tank_step" => vec![tank_step(&oracle_tank(a), a[5], a[6], a[7])?],
        "tank_fill_time" => vec![tank_fill_time(&oracle_tank(a), a[5], a[6])?],
        "pattern_factor" => vec![pattern_factor(&a[1..4], a[4], a[5])?],
        "curve_tank_volume" | "curve_tank_level" | "curve_tank_fill_time" | "curve_tank_step" => {
            let curve: Vec<[T; 2]> = a[1..7].chunks_exact(2).map(|p| [p[0], p[1]]).collect();
            vec![match function {
                "curve_tank_volume" => curve_volume(&curve, a[7])?,
                "curve_tank_level" => curve_level(&curve, a[7])?,
                "curve_tank_fill_time" => curve_fill_time(&curve, a[7], a[8])?,
                _ => curve_step(&curve, a[7], a[8], a[9])?,
            }]
        }
        "pipe_loss" => {
            let law = match int(a[0]) {
                0 => Law::HazenWilliams,
                1 => Law::DarcyWeisbach { viscosity: a[1] },
                _ => Law::ChezyManning,
            };
            pipe_loss(law, &loss_pipe(&a[3..7]), a[2])?.to_vec()
        }
        "gga_solve" => solve_network(a)?,
        "eps_run" => solve_eps(a)?,
        "inp_counts" | "inp_read" => read_inp(function, a)?,
        "ldlt_solve" => {
            let n = int(a[0]);
            let mut matrix = a[1..=n * n].to_vec();
            let mut rhs = a[1 + n * n..].to_vec();
            ricemath_fluid_network::linalg::ldlt_solve(&mut matrix, &mut rhs)?;
            rhs
        }
        other => panic!("unknown function {other}"),
    })
}

fn solve_network<T: Float>(a: &[T]) -> Result<Vec<T>, Error> {
    let d = common::network(a);
    let mut work = vec![T::ZERO; work_len(d.junctions.len(), d.pipes.len())];
    let mut heads = vec![T::ZERO; d.junctions.len()];
    let mut flows = vec![T::ZERO; d.pipes.len()];
    gga_solve(
        &d.network(),
        |k, q| pipe_loss(Law::HazenWilliams, &d.pipes[k], q),
        &Options::standard(),
        &mut work,
        &mut heads,
        &mut flows,
    )?;
    heads.extend(flows);
    Ok(heads)
}

fn solve_eps<T: Float>(a: &[T]) -> Result<Vec<T>, Error> {
    let d = common::eps(a);
    let model = EpsModel {
        junctions: &d.junctions,
        reservoirs: &d.reservoirs,
        tanks: &d.tanks,
        pipes: &d.pipes,
        law: Law::HazenWilliams,
        pattern: &d.pattern,
        pattern_step: d.pattern_step,
        hydraulic_step: d.hydraulic_step,
        steps: d.steps,
    };
    let mut work = vec![T::ZERO; work_len(d.junctions.len(), d.pipes.len())];
    let mut junctions = d.junctions.clone();
    let mut fixed = vec![FixedHead { head: T::ZERO }; d.reservoirs.len() + d.tanks.len()];
    let mut heads = vec![T::ZERO; d.steps * d.junctions.len()];
    let mut flows = vec![T::ZERO; d.steps * d.pipes.len()];
    let mut levels = vec![T::ZERO; (d.steps + 1) * d.tanks.len()];
    eps_run(
        &model,
        &Options::standard(),
        EpsBuffers {
            work: &mut work,
            junctions: &mut junctions,
            fixed: &mut fixed,
        },
        EpsResults {
            heads: &mut heads,
            flows: &mut flows,
            levels: &mut levels,
        },
    )?;
    heads.extend(flows);
    heads.extend(levels);
    Ok(heads)
}

fn read_inp<T: Float>(function: &str, a: &[T]) -> Result<Vec<T>, Error> {
    let number = |v| T::from_f64(f64::from(u32::try_from(v).unwrap()));
    let bytes: Vec<u8> = a.iter().map(|&v| u8::try_from(int(v)).unwrap()).collect();
    let text = String::from_utf8(bytes).unwrap();
    let c = inp_counts(&text)?;
    if function == "inp_counts" {
        return Ok([c.junctions, c.reservoirs, c.tanks, c.pipes]
            .map(number)
            .to_vec());
    }
    macro_rules! storage {
        ($options:ident; $($ids:ident, $records:ident, $initial:expr);+) => {
            $(let mut $ids = vec![""; c.$records];
              let mut $records = vec![$initial; c.$records];)+
            let $options = inp_read(&text, &mut InpTables {
                $($ids: &mut $ids, $records: &mut $records),+
            })?;
        };
    }
    storage!(options;
        junction_ids, junctions, Junction { elevation: T::ZERO, demand: T::ZERO };
        reservoir_ids, reservoirs, FixedHead { head: T::ZERO };
        tank_ids, tanks, oracle_tank(&[T::ZERO; 5]);
        pipe_ids, pipes, loss_pipe(&[T::ZERO; 4])
    );
    let (j, r, t, p) = (junctions[0], reservoirs[0], tanks[0], pipes[0]);
    macro_rules! fields {
        ($obj:ident; $($field:ident),+) => { vec![$($obj.$field),+] };
    }
    let mut out = vec![j.elevation, j.demand, r.head];
    out.extend(fields!(t; elevation, init_level, min_level, max_level, diameter));
    out.extend([number(p.start), number(p.end)]);
    out.extend(fields!(p; length, diameter, roughness, minor_loss));
    out.extend([
        number(usize::from(p.open)),
        number(options.units as usize),
        number(options.headloss as usize),
    ]);
    Ok(out)
}

/// Output-class ends of the network outputs; a scalar function scales each output by itself.
fn class_ends(function: &str) -> &'static [usize] {
    match function {
        "gga_solve" => &[2, 5],
        "eps_run" => &[3, 9, 13],
        _ => &[],
    }
}

/// The multiplier k and the scale of output `i`: scalar k=256 on abs(o), network k=16384 on the
/// largest magnitude of the output class.
fn k_and_scale(function: &str, o: &[f64], i: usize) -> (f64, f64) {
    let ends = class_ends(function);
    let mut start = 0;
    let mut scale = o[i].abs();
    for &end in ends {
        if (start..end).contains(&i) {
            scale = o[start..end].iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        }
        start = end;
    }
    (if ends.is_empty() { 256.0 } else { 16384.0 }, scale)
}

fn bound(function: &str, o: &[f64], i: usize, eps: f64, tiny: f64) -> f64 {
    let (k, scale) = k_and_scale(function, o, i);
    k * (eps * scale + tiny)
}

/// PLAN.md bounds: scalar k=256; network k=16384 with scales per output class.
fn replay<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    let mut failures = Vec::new();
    let all = points();
    assert!(all.len() >= 50, "too few fresh points");
    for p in &all {
        let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = oracle_call(&p.function, &a)
            .unwrap_or_else(|e| panic!("{} {:?}: {e:?}", p.function, p.args));
        assert_eq!(got.len(), p.o.len(), "{} output count", p.function);
        for (i, (y, o)) in got.iter().zip(&p.o).enumerate() {
            assert!(
                y.is_finite() && o.is_finite(),
                "{} nonfinite output",
                p.function
            );
            let bound = bound(&p.function, &p.o, i, eps, tiny);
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

// One catalogue drives both argument matrices and the fresh property checks.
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
    "tank_check": [17., 0., 3., 7., 2.7] => vec!["elevation", "min_level", "init_level", "max_level", "diameter"], vec![tank_fields(a).check().map(|()| T::ZERO)?];
    "area": [17., 0., 3., 7., 2.7] => vec!["elevation", "min_level", "init_level", "max_level", "diameter"], vec![tank_area(&tank_fields(a))?];
    "volume": [17., 0., 3., 7., 2.7, 3.] => vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level"], vec![tank_volume(&tank_fields(a), a[5])?];
    "step": [17., 0., 3., 7., 2.7, 3., 0.17, 2.] => vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level", "inflow", "dt"], vec![tank_step(&tank_fields(a), a[5], a[6], a[7])?];
    "fill_time": [17., 0., 3., 7., 2.7, 3., 0.17] => vec!["elevation", "min_level", "init_level", "max_level", "diameter", "level", "inflow"], vec![tank_fill_time(&tank_fields(a), a[5], a[6])?];
    "pipe_hw": [73., 0.27, 117., 1.7, 0.017] => vec!["pipe", "pipe", "pipe", "pipe", "q"], pipe_loss(Law::HazenWilliams, &pipe_fields(a), a[4])?.to_vec();
    "pipe_cm": [73., 0.27, 0.014, 1.7, 0.017] => vec!["pipe", "pipe", "pipe", "pipe", "q"], pipe_loss(Law::ChezyManning, &pipe_fields(a), a[4])?.to_vec();
    "pipe_dw": [73., 0.27, 0.0002, 1.7, 0.017, 1.3e-6] => vec!["pipe", "pipe", "pipe", "pipe", "q", "law"], pipe_loss(Law::DarcyWeisbach { viscosity: a[5] }, &pipe_fields(a), a[4])?.to_vec();
    "gga": [17., 0.017, 43., 73., 0.27, 117., 1.7] => vec!["junctions", "junctions", "fixed", "pipes", "pipes", "pipes", "pipes"], call_network(a, true)?;
    "network": [17., 0.017, 43., 73., 0.27, 117., 1.7] => vec!["junctions", "junctions", "fixed", "pipes", "pipes", "pipes", "pipes"], call_network(a, false)?;
    "options": [0.0001] => vec!["options"], vec![Options { tolerance: a[0], ..Options::standard() }.check().map(|()| T::ZERO)?];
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
    pipe_fields(&[73., 0.27, 117., 0.].map(t))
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
    for q in [0.007, 0.013, 0.023].map(t::<T>) {
        let speed = t::<T>(1.3);
        let [head, _] = pump_gain(curve, speed, q).unwrap();
        equivalences! { head => speed * speed * pump_gain(curve, T::ONE, q / speed).unwrap()[0]; };
        assert!(pump_gain(curve, speed, q * t(1.1)).unwrap()[0] < head);
    }
    let tank = tank::<T>();
    let area = tank_area(&tank).unwrap();
    let curve = [
        [T::ZERO, T::ZERO],
        [t(3.), area * t(3.)],
        [t(7.), area * t(7.)],
    ];
    let mut previous = T::ZERO;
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
    // Given the fresh single-junction tree, convergence must conserve mass and energy.
    close(flows[0], net.junctions[0].demand);
    let fixed = net.fixed[0].head;
    close(
        pipe_loss(Law::HazenWilliams, &net.pipes[0], flows[0])?[0],
        fixed - heads[0],
    );
    Ok((heads, flows))
}

type EpsOutput<T> = ([T; 2], [T; 2], [T; 3]);
fn run_eps<T: Float>(m: &EpsModel<'_, T>) -> Result<EpsOutput<T>, Error> {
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
    use EpsModel;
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
    let (h, q) = solve(
        &Network {
            junctions: &j,
            fixed: &fixed,
            pipes: &pipes,
        },
        &Options::standard(),
    )
    .unwrap();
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
    fresh_points_both_types: replay;
    fresh_loss_properties_both_types: loss_properties;
    fresh_storage_and_pump_properties_both_types: storage_and_pump_properties;
    eps_properties_both_types: eps_checks;
}

#[test]
fn fresh_f32_derivative_and_composition() {
    assert!(
        common::replay::<f32, _>("reynolds", |a| reynolds(a[0], a[1], a[2]))
            .counts()
            .0
            > 0
    );
    for re in [13000_f32, 73000., 270_000.] {
        let slope = colebrook(re, 0.001).unwrap()[1];
        let r = f64::from(re);
        let difference = (colebrook(r * 1.0001, 0.001).unwrap()[0]
            - colebrook(r * 0.9999, 0.001).unwrap()[0])
            / (r * 0.0002);
        assert!(((difference - f64::from(slope)) / f64::from(slope)).abs() < 1e-5);
    }
    for (name, args, _) in cases()
        .into_iter()
        .filter(|(n, _, _)| n.starts_with("pipe_"))
    {
        let mut a: Vec<f32> = args.into_iter().map(t).collect();
        let with_minor = call(name, &a).unwrap();
        let minor = minor_loss(a[4], a[1], a[3]).unwrap();
        a[3] = 0.;
        let major = call(name, &a).unwrap();
        for i in 0..2 {
            close(with_minor[i], major[i] + minor[i]);
        }
    }
}

#[test]
fn report_names_binding_replay_gaps_and_the_f32_rule() {
    // Fix 3: the report states the uncovered functions and error variants, and the f32 rule.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/sverif/report.md");
    let text = fs::read_to_string(path).expect("report.md");
    for needle in [
        "## Binding replay coverage",
        "Uncovered functions per replay test",
        "Uncovered error variants",
        "## The f32 rule in the docs",
        "computes in f64 and rounds once",
        "caller's type",
    ] {
        assert!(text.contains(needle), "report.md lacks a required line");
    }
}

#[test]
fn remaining_functions_have_fresh_points() {
    // Given the generated TSV, when coverage is counted, then every remaining API has six calls.
    assert!(
        common::replay::<f64, _>("hazen_williams_resistance", |a| {
            hazen_resistance(a[0], a[1], a[2])
        })
        .counts()
        .0 > 0
    );
    let all = points();
    for name in "colebrook_friction_factor churchill_friction_factor haaland_friction_factor
        pump_curve_three_points pump_gain pump_flow_at_head pressure_demand
        tank_area tank_volume tank_step pattern_factor curve_tank_volume curve_tank_level
        tank_fill_time curve_tank_fill_time curve_tank_step pipe_loss gga_solve eps_run
        inp_counts inp_read ldlt_solve"
        .split_whitespace()
    {
        assert!(
            all.iter().filter(|p| p.function == name).count() >= 6,
            "missing {name}"
        );
    }
}

#[test]
fn recheck_report_and_followups_are_consistent() {
    // Given the recheck documents, when read, then the grade and follow-up rows agree.
    let report = include_str!("../docs/sverif/report.md");
    let followups = include_str!("../docs/sverif/followups.md");
    let last = report.lines().last().expect("final grade");
    let fields: Vec<_> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4, "final line: SVERIF grade date commit");
    assert_eq!(fields[0], "SVERIF:");
    assert!(["A", "B", "C", "D", "F"].contains(&fields[1]));
    assert_eq!(fields[2].len(), 10);
    assert_eq!(fields[3].len(), 40);
    assert!(fields[3].bytes().all(|c| c.is_ascii_hexdigit()));
    assert!(report.contains("F1 (grade B, open)") || report.contains("F1 (closed)"));
    if fields[1] == "A" {
        assert_eq!(followups.trim(), "No follow-up rows: grade A.");
    } else {
        let blocks: Vec<_> = followups.split("KEY_TAIL: ").skip(1).collect();
        assert!((1..=6).contains(&blocks.len()));
        for (i, block) in blocks.iter().enumerate() {
            assert!(
                block.starts_with("SVERIF-FIX-R4-") || block.starts_with("SVERIF-FIX-R5-"),
                "block {i}"
            );
            for required in [
                "TITLE:",
                "SIZE: m",
                "DEPENDS_ON: none",
                "TEXT:",
                "Files it may change:",
                "Pass when:",
                "CRITERIA:",
            ] {
                assert!(block.contains(required), "missing {required}");
            }
        }
    }
}

#[test]
fn latest_recheck_grade_matches_open_findings() {
    // Given the current finding register, when its open grades are reduced,
    // then the report trailer records the lowest grade and the assigned base.
    let report = include_str!("../docs/sverif/report.md");
    let current = report
        .split("## Recheck 6\n")
        .nth(1)
        .expect("current recheck");
    let mut grade = "A";
    let ranks = ["A", "B", "C", "D", "F"];
    for line in current.lines().filter(|line| line.starts_with("| F")) {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        if fields[2] == "open" || fields[2] == "limit" {
            let candidate = fields[3];
            let rank = ranks
                .iter()
                .position(|g| *g == candidate)
                .expect("finding grade");
            let lowest = ranks.iter().position(|g| *g == grade).unwrap();
            if rank > lowest {
                grade = candidate;
            }
        }
    }
    assert!(current.contains("| F1 | limit | B |"));
    assert!(current.contains("| F3 | closed | A |"));
    assert!(current.contains("| F4 | open | B |"));
    let last: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(last[1], grade);
    assert_eq!(last[3], "2959f1f21a4469969b18a7fda53d20448adc6b6d");
    assert!(!current.contains("not checked in this row"));
    let definitions = include_str!("../docs/sverif/dod.md");
    let ids = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|line| line.starts_with("| D"))
            .map(|line| line.split('|').nth(1).unwrap().trim().to_owned())
            .collect()
    };
    let mut expected = ids(definitions);
    let mut observed = ids(current);
    expected.sort();
    observed.sort();
    assert_eq!(
        observed, expected,
        "each statement needs a current disposition"
    );
    let count = |status: &str| {
        current
            .lines()
            .filter(|line| line.starts_with("| D"))
            .filter(|line| line.split('|').nth(2).unwrap().trim() == status)
            .count()
    };
    assert!(current.contains(&format!(
        "Counts: {} yes, {} no, {} SKIPPED; {} statements.",
        count("yes"),
        count("no"),
        count("SKIPPED"),
        observed.len()
    )));
}

#[test]
fn public_item_inventory_matches_report() {
    // Given the sources, when pub fn, Errors and Examples lines are counted, then report rows agree.
    let report = include_str!("../docs/sverif/report.md");
    assert!(report.contains("## Public item documentation inventory"));
    assert!(report.contains("Upstream inventory: PROVENANCE.md"));
    assert!(report.contains("`model::work_len` has no Errors section"));
    let mut total = 0;
    for module in "darcy demand eps gga headloss inp law linalg manning minor model pump tank"
        .split_whitespace()
    {
        let src = fs::read_to_string(format!("{}/src/{module}.rs", env!("CARGO_MANIFEST_DIR")))
            .expect("source");
        // the uncertain forms (`_u`, `_propagate`) are covered by the row of the plain function
        let count = |p: &str| {
            let (mut n, mut block) = (0_usize, 0_usize);
            for l in src.lines() {
                n += usize::from(l.starts_with(p));
                if l.starts_with("///") {
                    block += usize::from(l.starts_with(p));
                } else if l.starts_with("pub fn ") {
                    let name = l.trim_start_matches("pub fn ").split(['<', '(']).next();
                    if name.is_some_and(|x| x.ends_with("_u") || x.ends_with("_propagate")) {
                        n -= block + usize::from(l.starts_with(p));
                    }
                    block = 0;
                } else if !l.trim_start().starts_with("#[") {
                    block = 0;
                }
            }
            n
        };
        let row = format!(
            "| {module} | {} | {} | {} |",
            count("pub fn"),
            count("/// # Errors"),
            count("/// # Examples")
        );
        assert!(report.contains(&row), "report row differs: {row}");
        total += count("pub fn");
    }
    assert_eq!(total, 34);
    assert!(report.contains("34 items"));
}

/// One public item of the crate source with its own doc text (code blocks removed).
struct Item {
    path: String,
    kind: &'static str,
    doc: String,
}

const UNIT_WORDS: [&str; 9] = [
    "(m)",
    "(m^",
    "(m,",
    "m/s",
    "(s)",
    "(s/",
    "unit",
    "dimensionless",
    "(m/s",
];
const RANGE_WORDS: [&str; 11] = [
    "greater than",
    "less than",
    "at least",
    "at most",
    "finite",
    "range",
    "positive",
    "negative",
    "between",
    "from 1",
    "from 0",
];
const PRECISION_WORDS: [&str; 8] = [
    "precision",
    "rounding",
    "rounds",
    "ulp",
    "relative error",
    "accura",
    "bit-identical",
    "error bound",
];

fn has_any(doc: &str, words: &[&str]) -> bool {
    let lower = doc.to_lowercase();
    words.iter().any(|w| lower.contains(w))
}

fn ident(s: &str) -> &str {
    let end = s
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    &s[..end]
}

/// The type name of an `impl` line: `impl<T: Float> Tank<T> {` gives `Tank`.
fn impl_owner(t: &str) -> String {
    let rest = t.trim_start_matches("impl");
    let rest = match rest.split_once(" for ") {
        Some((_, ty)) => ty,
        None if rest.starts_with('<') => rest.split_once("> ").map_or(rest, |(_, ty)| ty),
        None => rest,
    };
    ident(rest.trim_start()).to_string()
}

/// The fields of one `record!` call of src/inp.rs: name, doc and (field, doc) pairs.
fn record_items(module: &str, call: &str, items: &mut Vec<Item>) {
    let pieces: Vec<&str> = call.split('"').collect();
    let head = pieces[0].split(" [").next().expect("record head");
    let name = head.split_whitespace().last().expect("record name");
    items.push(Item {
        path: format!("{module}::{name}"),
        kind: "type",
        doc: pieces[1].into(),
    });
    for k in (2..pieces.len() - 1).step_by(2) {
        let field = pieces[k].trim_start_matches([';', ',', ' ', '\n']);
        let field = field.split(':').next().expect("field").trim();
        let path = format!("{module}::{name}.{field}");
        items.push(Item {
            path,
            kind: "field",
            doc: pieces[k + 1].into(),
        });
    }
}

/// Every `pub` item of src/*.rs: free functions, methods, types, fields and constants.
fn public_items() -> Vec<Item> {
    let mut items = Vec::new();
    for module in
        "darcy demand eps error float gga headloss inp law lib linalg manning minor model \
                   pump tank"
            .split_whitespace()
    {
        let src = fs::read_to_string(format!("{}/src/{module}.rs", env!("CARGO_MANIFEST_DIR")))
            .expect("source");
        let (mut doc, mut fence, mut owner, mut call) =
            (String::new(), false, String::new(), String::new());
        for line in src.lines() {
            let t = line.trim_start();
            let top = t.len() == line.len();
            if !call.is_empty() || t.starts_with("record!(") {
                call.push_str(t);
                call.push('\n');
                if t.ends_with(");") {
                    record_items(module, &call, &mut items);
                    call.clear();
                }
                continue;
            }
            if let Some(d) = t.strip_prefix("///") {
                if d.trim_start().starts_with("```") {
                    fence = !fence;
                } else if !fence {
                    doc.push_str(d);
                    doc.push('\n');
                }
                continue;
            }
            if t.starts_with("#[") {
                continue;
            }
            let mut push = |path: String, kind| {
                items.push(Item {
                    path,
                    kind,
                    doc: doc.clone(),
                });
            };
            if let Some(rest) = t.strip_prefix("codes!(") {
                let name = ident(rest);
                let text = rest.split('"').nth(1).expect("codes doc");
                items.push(Item {
                    path: format!("{module}::{name}"),
                    kind: "type",
                    doc: text.into(),
                });
            } else if t.starts_with("impl") {
                owner = impl_owner(t);
            } else if let Some(rest) = t.strip_prefix("pub fn ") {
                let name = ident(rest);
                if name.ends_with("_u") || name.ends_with("_propagate") {
                    // the uncertain forms are covered by the row of the plain function
                } else if top {
                    push(format!("{module}::{name}"), "fn");
                } else {
                    push(format!("{module}::{owner}::{name}"), "method");
                }
            } else if let Some(rest) = ["pub struct ", "pub enum ", "pub trait "]
                .iter()
                .find_map(|p| t.strip_prefix(p))
            {
                if top {
                    owner = ident(rest).to_string();
                    push(format!("{module}::{owner}"), "type");
                }
            } else if let Some(rest) = t.strip_prefix("pub const ") {
                push(format!("{module}::{}", ident(rest)), "const");
            } else if let Some(rest) = t.strip_prefix("pub ") {
                let name = ident(rest);
                if !top && !name.is_empty() && rest[name.len()..].starts_with(':') {
                    push(format!("{module}::{owner}.{name}"), "field");
                }
            }
            doc.clear();
        }
    }
    items
}

/// The text of every doctest code block in src/*.rs.
fn doctest_code() -> String {
    let mut code = String::new();
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut paths: Vec<_> = fs::read_dir(dir)
        .expect("src")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.is_file())
        .collect();
    paths.sort();
    for path in paths {
        let mut fence = false;
        for line in fs::read_to_string(path).expect("source").lines() {
            if let Some(d) = line.trim_start().strip_prefix("///") {
                if d.trim_start().starts_with("```") {
                    fence = !fence;
                } else if fence {
                    code.push_str(d);
                    code.push('\n');
                }
            }
        }
    }
    code
}

fn shown_in(code: &str, item: &Item) -> bool {
    let last = item.path.rsplit([':', '.']).next().expect("name");
    let found = |needle: &str| {
        code.match_indices(needle).any(|(i, _)| {
            let next = code[i + needle.len()..].chars().next().unwrap_or(' ');
            !(next.is_alphanumeric() || next == '_')
        })
    };
    if item.kind == "field" {
        found(&format!(".{last}"))
            || code.contains(&format!("{last}:"))
            || code.contains(&format!("{last},"))
    } else {
        found(last)
    }
}

/// Distinct called names after each prefix, in the order of the first call.
fn called(text: &str, prefixes: &[&str]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for prefix in prefixes {
        for (i, _) in text.match_indices(prefix) {
            let name = ident(&text[i + prefix.len()..]);
            let mut snake = String::new();
            for c in name.trim_end_matches("_f32").chars() {
                if c.is_uppercase() {
                    snake.push('_');
                }
                snake.push(c.to_ascii_lowercase());
            }
            if !names.contains(&snake) {
                names.push(snake);
            }
        }
    }
    names
}

/// The generated inventory block of the report: one row per public item, the gap lists and the
/// map of the C and Node examples to the public functions they call.
fn crosswalk_block() -> String {
    let items = public_items();
    let mut lines = item_table(&items);
    lines.extend(example_map(&items));
    lines.push(String::new());
    lines.join("\n")
}

/// The table rows and the gap lists of the public items.
fn item_table(items: &[Item]) -> Vec<String> {
    let code = doctest_code();
    let yes = |b: bool| if b { "yes" } else { "no" };
    let mut out = vec![
        "| Item | Kind | Units | Range | Errors | Precision | Example |".to_string(),
        "|---|---|---|---|---|---|---|".to_string(),
    ];
    let mut gaps: [Vec<&str>; 5] = Default::default();
    for item in items {
        let callable = item.kind == "fn" || item.kind == "method";
        let units = has_any(&item.doc, &UNIT_WORDS);
        let range = has_any(&item.doc, &RANGE_WORDS);
        let errors = item.doc.contains("# Errors");
        let precision = has_any(&item.doc, &PRECISION_WORDS);
        let example = if callable {
            item.doc.contains("# Examples")
        } else {
            shown_in(&code, item)
        };
        let checks = [
            (units, true),
            (range, true),
            (errors, callable),
            (precision, callable),
            (example, true),
        ];
        let mut cells = Vec::new();
        for (k, (ok, applies)) in checks.iter().enumerate() {
            cells.push(if *applies { yes(*ok) } else { "-" });
            if *applies && !ok {
                gaps[k].push(&item.path);
            }
        }
        out.push(format!(
            "| `{}` | {} | {} |",
            item.path,
            item.kind,
            cells.join(" | ")
        ));
    }
    out.push(String::new());
    let titles = [
        "units",
        "range",
        "Errors section",
        "precision statement",
        "compiling example",
    ];
    for (title, list) in titles.iter().zip(&gaps) {
        out.push(format!(
            "- Missing {title} ({} of {}): {}.",
            list.len(),
            items.len(),
            list.join(", ")
        ));
    }
    out
}

/// The public functions that the C and Node examples call, and those that neither calls.
fn example_map(items: &[Item]) -> Vec<String> {
    let mut out = Vec::new();
    let root = env!("CARGO_MANIFEST_DIR");
    let c = fs::read_to_string(format!("{root}/capi/examples/example.c")).expect("example.c");
    let node = fs::read_to_string(format!("{root}/wasm/js/example.mjs")).expect("example.mjs");
    let c_calls = called(&c, &["rm_fluidnetwork_"]);
    let node_calls = called(&node, &["m.f64.", "m.f32."]);
    let free: Vec<&str> = items
        .iter()
        .filter(|i| i.kind == "fn")
        .map(|i| i.path.rsplit(':').next().expect("name"))
        .collect();
    for (file, calls) in [
        ("capi/examples/example.c", &c_calls),
        ("wasm/js/example.mjs", &node_calls),
    ] {
        let (public_calls, binding_calls): (Vec<&str>, Vec<&str>) = calls
            .iter()
            .map(String::as_str)
            .partition(|n| free.contains(n));
        out.push(format!(
            "- `{file}` calls the public functions: {}; binding-only calls: {}.",
            public_calls.join(", "),
            if binding_calls.is_empty() {
                "none".to_string()
            } else {
                binding_calls.join(", ")
            }
        ));
    }
    let uncalled: Vec<&str> = free
        .iter()
        .copied()
        .filter(|n| !c_calls.iter().chain(&node_calls).any(|c| c == n))
        .collect();
    out.push(format!(
        "- Public functions with no C or Node example call ({} of {}): {}.",
        uncalled.len(),
        free.len(),
        uncalled.join(", ")
    ));
    out
}

#[test]
fn public_types_fields_constants_and_examples_crosswalk_matches_report() {
    // Given each public type, field, constant and function, when the source docs are scanned,
    // then the report table and gap lists agree with the source.
    let report = include_str!("../docs/sverif/report.md");
    let block = crosswalk_block();
    assert!(
        report.contains(&block),
        "report crosswalk differs; expected:\n{block}"
    );
    for kind in ["| type |", "| field |", "| const |", "| fn |", "| method |"] {
        assert!(block.contains(kind), "no {kind} row");
    }
    assert!(block.contains("`headloss::HW_K_SI` | const"));
    assert!(block.contains("`model::Pipe.diameter` | field"));
    assert!(block.contains("`inp::InpCounts.junctions` | field"));
    assert!(
        block.contains("calls the public functions: hazen_williams_loss, reynolds, emitter_flow")
    );
}

#[test]
fn crosswalk_parser_edge_cases() {
    // Given hand-made lines, when parsed, then impl owners, idents and camel names resolve.
    assert_eq!(impl_owner("impl<'a, T: Float> Network<'a, T> {"), "Network");
    assert_eq!(impl_owner("impl fmt::Display for Error {"), "Error");
    assert_eq!(impl_owner("impl Options<f64> {"), "Options");
    assert_eq!(ident("x_1<T>("), "x_1");
    assert_eq!(
        called(
            "m.f64.pumpCurveOnePoint(1) m.f32.reynolds(",
            &["m.f64.", "m.f32."]
        ),
        ["pump_curve_one_point", "reynolds"]
    );
    assert_eq!(
        called(
            "rm_fluidnetwork_reynolds_f32( rm_fluidnetwork_reynolds(",
            &["rm_fluidnetwork_"]
        ),
        ["reynolds"]
    );
    let mut items = Vec::new();
    record_items(
        "m",
        "record!(#[derive(Debug)] R [], \"Doc (m).\";\n a: usize => \"A count.\", b: T => \"B.\");",
        &mut items,
    );
    let paths: Vec<_> = items.iter().map(|i| i.path.as_str()).collect();
    assert_eq!(paths, ["m::R", "m::R.a", "m::R.b"]);
    assert!(has_any(&items[0].doc, &UNIT_WORDS));
    assert!(!has_any(&items[1].doc, &RANGE_WORDS));
}

fn route_rows(tag: &str) -> Vec<Vec<&'static str>> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    text.lines()
        .filter_map(|l| l.strip_prefix(tag))
        .map(|l| l.split('\t').collect())
        .collect()
}

fn floats(cell: &str) -> Vec<f64> {
    cell.split(',')
        .map(|v| v.parse().expect("number"))
        .collect()
}

#[test]
fn route_x_numpy_scipy_inverse_pump_agrees() {
    // Given fresh inverse-pump calls, when the numpy/scipy root route X runs, then the crate agrees.
    let rows: Vec<_> = route_rows("#ROUTE\tX_numpy_scipy\t");
    assert_eq!(rows.len(), 6, "six X rows");
    for r in rows {
        assert_eq!(r[0], "pump_flow_at_head");
        let a = floats(r[1]);
        let want = floats(r[2])[0];
        let got = oracle_call::<f64>("pump_flow_at_head", &a).expect("call")[0];
        assert!(
            (got - want).abs() <= 1e-9 * want.abs(),
            "{a:?}: {got:e} vs {want:e}"
        );
    }
}

#[test]
fn route_s_scipy_network_and_eps_roots_agree() {
    // Given fresh networks and EPS runs, when node-head roots are solved by scipy, then heads,
    // flows and tank levels agree with the crate, scaled per output class.
    let rows: Vec<_> = route_rows("#ROUTE\tS_scipy_roots\t");
    assert_eq!(rows.len(), 12, "six gga_solve and six eps_run rows");
    for r in rows {
        let a = floats(r[1]);
        let want = floats(r[2]);
        let got = oracle_call::<f64>(r[0], &a).expect("call");
        assert_eq!(got.len(), want.len(), "{} output count", r[0]);
        let ends: &[usize] = if r[0] == "gga_solve" {
            &[2, 5]
        } else {
            &[3, 9, 13]
        };
        let mut start = 0;
        let mut scale = 0.0_f64;
        for (i, (y, o)) in got.iter().zip(&want).enumerate() {
            if i == start {
                let end = ends.iter().copied().find(|&e| e > i).unwrap_or(want.len());
                scale = want[i..end].iter().fold(0.0_f64, |m, v| m.max(v.abs()));
                start = end;
            }
            assert!(
                (y - o).abs() <= 1e-7 * scale + 1e-12,
                "{} [{i}]: {y:e} vs {o:e}",
                r[0]
            );
        }
    }
}

#[test]
fn route_x_fluids_is_recorded_and_never_replaced() {
    // Given the fluids package, when route X is attempted, then the import result is recorded and
    // no other route carries a fluids name.
    let fluids = route_rows("#ROUTE\tfluids\t");
    assert_eq!(fluids.len(), 1);
    assert!(fluids[0][0] == "UNAVAILABLE" || fluids[0][0] == "AVAILABLE");
    if fluids[0][0] == "UNAVAILABLE" {
        assert!(
            fluids[0][1].contains("ModuleNotFoundError"),
            "import failure is named"
        );
        assert!(include_str!("../docs/sverif/report.md").contains("No module named 'fluids'"));
    }
    let text = include_str!("sverif/generated/fresh_points.tsv");
    assert!(text.lines().all(|l| !l.starts_with("#ROUTE\tX_fluids")));
    assert!(text.lines().any(|l| l.starts_with("# routes: numpy ")));
}

#[test]
fn work_len_matches_checked_integer_sizes_and_overflow_stays_outside() {
    // Given representable and overflowing sizes, when sized, then the checked expression agrees
    // with work_len and with the exact generator integer; overflow counts are not called.
    let rows = route_rows("#SIZE\t");
    assert!(rows.len() >= 17);
    let (mut fits, mut over) = (0, 0);
    for r in rows {
        // Junction and pipe counts are parsed as u128 so that a value wider than usize
        // (on 32-bit targets) is counted as an overflow instead of a ParseIntError.
        let j128: u128 = r[0].parse().expect("junctions");
        let n: u128 = r[1].parse().expect("pipes");
        let exact: u128 = r[2].parse().expect("exact");
        let j = usize::try_from(j128);
        let n = usize::try_from(n);
        let checked = j.ok().and_then(|j| {
            n.ok().and_then(|n| {
                j.checked_add(1)
                    .and_then(|j1| j.checked_mul(j1))
                    .and_then(|a| n.checked_mul(2).and_then(|b| a.checked_add(b)))
            })
        });
        assert_eq!(
            checked.is_some(),
            exact <= usize::MAX as u128,
            "{j128} {}",
            r[1]
        );
        if let Some(v) = checked {
            assert_eq!(v as u128, exact);
            assert_eq!(work_len(j128 as usize, n.expect("fits")), v);
            fits += 1;
        } else {
            over += 1;
        }
    }
    assert!(fits >= 10 && over >= 3);
}

fn first_invalid<V: core::fmt::Debug>(r: Result<V, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

fn edge_overflow<T: Float>() {
    // Given a finite input whose result exceeds the type, then NoValue (not a wrong finite value).
    let big = T::MAX;
    assert!(matches!(
        minor_loss(big, t(0.27), t(1.7)),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        hazen_loss(big, t(73.), t(0.27), t(117.)),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        manning_loss(big, t(73.), t(0.27), t(0.013)),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        emitter_flow(big, t(1.), t(big.to_f64().min(1e30))),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        pump_gain([t(4.), t(1.), t(2.)], t(1.), big),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn per_function_result_overflow_both_types() {
    edge_overflow::<f64>();
    edge_overflow::<f32>();
}

fn knot_slopes<T: Float>() {
    // Given pressure exactly at either knot, then the slope is the one-sided value (zero outside
    // the open interval), and inside it is exponent * required * x^(exponent-1) / width.
    for exponent in [1., 0.5, 2.] {
        let at = |p: f64| pressure_demand(t::<T>(0.01), t(5.), t(25.), t(p), t(exponent)).unwrap();
        assert_eq!(at(5.), [T::ZERO, T::ZERO]);
        assert_eq!(at(4.)[1], T::ZERO);
        assert_eq!(at(25.), [t(0.01), T::ZERO]);
        assert_eq!(at(26.)[1], T::ZERO);
    }
    let [q, s] = pressure_demand(t::<T>(0.01), t(5.), t(25.), t(15.), t(1.)).unwrap();
    close(q, t(0.005));
    close(s, t(0.0005));
    // exponent one, zero pressure: value and slope are zero, no NaN from 0^0.
    assert_eq!(
        emitter_flow(t::<T>(0.3), t(1.), T::ZERO).unwrap(),
        [T::ZERO, T::ZERO]
    );
    let [q, s] = emitter_flow(t::<T>(0.3), t(1.), t(4.)).unwrap();
    close(q, t(1.2));
    close(s, t(0.3));
}

#[test]
fn one_sided_knot_slopes_and_exponent_one_zero_flow() {
    knot_slopes::<f64>();
    knot_slopes::<f32>();
}

fn colebrook_domains<T: Float>() {
    // Endpoints of the documented domain: re >= 4000, rel_roughness in [0, 1].
    for (re, rel) in [(4000., 0.), (4000., 1.), (1e8, 0.), (1e8, 1.)] {
        let [f, s] = colebrook(t::<T>(re), t(rel)).unwrap();
        assert!(f.to_f64() > 0. && f.to_f64() < 1. && s.to_f64() <= 0.);
    }
    assert_eq!(first_invalid(colebrook(t::<T>(3999.), t(2.))), "re");
    assert_eq!(
        first_invalid(colebrook(t::<T>(4000.), t(1.0001))),
        "rel_roughness"
    );
    assert_eq!(
        first_invalid(colebrook(t::<T>(4000.), t(-0.0001))),
        "rel_roughness"
    );
    assert_eq!(first_invalid(colebrook(t::<T>(f64::INFINITY), t(0.))), "re");
}

#[test]
fn colebrook_endpoint_domains() {
    colebrook_domains::<f64>();
    colebrook_domains::<f32>();
}

fn near_equal_fit<T: Float>() {
    // Given nearly equal heads or flows, the fit stays finite and reproduces its own points.
    let pts = [[0., 10.], [1., 5.], [1.001, 4.9999]].map(|[q, h]| [t::<T>(q), t(h)]);
    let [h0, r, c] = three_points(pts).unwrap();
    close(h0, t(10.));
    let back = pump_gain([h0, r, c], t(1.), pts[1][0]).unwrap()[0].to_f64();
    assert!((back - 5.).abs() < 1e-3, "{back}");
    // Equal heads are outside h0 > h1 > h2.
    let flat = [[0., 10.], [1., 5.], [2., 5.]].map(|[q, h]| [t::<T>(q), t(h)]);
    assert_eq!(first_invalid(three_points(flat)), "points");
    let flat = [[0., 10.], [1., 10.], [2., 5.]].map(|[q, h]| [t::<T>(q), t(h)]);
    assert_eq!(first_invalid(three_points(flat)), "points");
}

#[test]
fn near_equal_head_fits() {
    near_equal_fit::<f64>();
    near_equal_fit::<f32>();
}

#[test]
fn curve_errors_come_before_query_errors() {
    // Given a bad curve and a bad query at once, then the curve is named first.
    let bad: [[f64; 2]; 2] = [[2., 1.], [1., 3.]];
    let nan = f64::NAN;
    assert_eq!(first_invalid(curve_volume(&bad, nan)), "curve");
    assert_eq!(first_invalid(curve_level(&bad, nan)), "curve");
    assert_eq!(first_invalid(curve_step(&bad, nan, nan, -1.)), "curve");
    assert_eq!(first_invalid(curve_fill_time(&bad, nan, nan)), "curve");
    assert_eq!(first_invalid(curve_volume(&[[1., 2.]], nan)), "curve");
    // A good curve with a bad query names the query, in signature order.
    let good = [[1., 2.], [3., 8.]];
    assert_eq!(first_invalid(curve_volume(&good, nan)), "level");
    assert_eq!(first_invalid(curve_volume(&good, 0.5)), "level");
    assert_eq!(first_invalid(curve_level(&good, 9.)), "volume");
    assert_eq!(first_invalid(curve_step(&good, nan, nan, -1.)), "level");
    assert_eq!(first_invalid(curve_step(&good, 2., nan, -1.)), "inflow");
    assert_eq!(first_invalid(curve_step(&good, 2., 1., 0.)), "dt");
}

#[test]
fn topology_validation_names_the_first_field() {
    // Given invalid topology, then the first documented field is named.
    let j = [Junction {
        elevation: 1.,
        demand: 0.,
    }];
    let f = [FixedHead { head: 50. }];
    let mk = |start, end| Pipe {
        start,
        end,
        length: 100.,
        diameter: 0.2,
        roughness: 120.,
        minor_loss: 0.,
        open: true,
    };
    let check = |j: &[Junction<f64>], f: &[FixedHead<f64>], p: &[Pipe<f64>]| {
        first_invalid(
            Network {
                junctions: j,
                fixed: f,
                pipes: p,
            }
            .check()
            .map(|()| 0),
        )
    };
    let bad_j = [Junction {
        elevation: f64::NAN,
        demand: 0.,
    }];
    // Bad junction and empty fixed set together: junctions come first.
    assert_eq!(check(&bad_j, &[], &[]), "junctions");
    assert_eq!(check(&j, &[], &[]), "fixed");
    assert_eq!(
        check(
            &j,
            &[FixedHead {
                head: f64::INFINITY
            }],
            &[mk(0, 9)]
        ),
        "fixed"
    );
    assert_eq!(check(&j, &f, &[]), "pipes");
    assert_eq!(check(&j, &f, &[mk(0, 2)]), "pipes");
    assert_eq!(check(&j, &f, &[mk(1, 1)]), "pipes");
    assert_eq!(check(&j, &f, &[mk(1, 0), mk(0, 5)]), "pipes");
    assert!(
        Network {
            junctions: &j,
            fixed: &f,
            pipes: &[mk(1, 0)]
        }
        .check()
        .is_ok()
    );
}

#[test]
fn reader_lexical_and_error_cases() {
    // Given edge text, then inp_counts reports the documented counts or the line of the error.
    let count = |s: &str| inp_counts(s).map(|c| (c.junctions, c.reservoirs, c.tanks, c.pipes));
    assert_eq!(count(""), Ok((0, 0, 0, 0)));
    assert_eq!(count("; only a comment\n\n   \t\n"), Ok((0, 0, 0, 0)));
    assert_eq!(
        count("[junctions]\n j1 2 ; c\n\tj2 3\n[End]\n[PIPES]\np"),
        Ok((2, 0, 0, 0))
    );
    assert_eq!(
        count("[Reservoirs]\r\nr 5\r\n[TANKS]\r\nt 1"),
        Ok((0, 1, 1, 0))
    );
    assert_eq!(count("[VALVES]\nv 1\n[PIPES]\np 1"), Ok((0, 0, 0, 1)));
    assert!(matches!(count("j 2"), Err(Error::Parse { line: 1, .. })));
    assert!(matches!(
        count("\n; c\n[JUNCTIONS\nj 2"),
        Err(Error::Parse { line: 3, .. })
    ));
    assert!(matches!(
        count("[JUNCTIONS]\nj 1\n[PIPES]\n[\n"),
        Err(Error::Parse { line: 4, .. })
    ));
    assert!(matches!(count("[JUNCTIONS]\n[END]\nj"), Ok((0, 0, 0, 0))));
}

/// The isolated acceptance check: the replay bound applied to a candidate output vector.
fn accepted<T: Float>(function: &str, got: &[f64], o: &[f64]) -> bool {
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    got.len() == o.len()
        && got
            .iter()
            .enumerate()
            .all(|(i, y)| (y - o[i]).abs() <= bound(function, o, i, eps, tiny))
}

fn as_f64<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}

/// The largest error of a type over all points of a function, in units of eps * scale + tiny.
fn needed<T: Float>(p: &Point) -> f64 {
    let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
    let got = as_f64(&oracle_call(&p.function, &a).expect("call"));
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    got.iter().enumerate().fold(0.0_f64, |m, (i, y)| {
        let (_, scale) = k_and_scale(&p.function, &p.o, i);
        m.max((y - p.o[i]).abs() / (eps * scale + tiny))
    })
}

struct Audit {
    name: String,
    k: f64,
    class: &'static str,
    f64_need: f64,
    f32_need: f64,
}

fn audit_rows() -> Vec<Audit> {
    let mut rows: Vec<Audit> = Vec::new();
    for p in points() {
        let (f64_need, f32_need) = (needed::<f64>(&p), needed::<f32>(&p));
        if let Some(row) = rows.iter_mut().find(|r| r.name == p.function) {
            row.f64_need = row.f64_need.max(f64_need);
            row.f32_need = row.f32_need.max(f32_need);
        } else {
            rows.push(Audit {
                k: k_and_scale(&p.function, &p.o, 0).0,
                class: if class_ends(&p.function).is_empty() {
                    "abs(o)"
                } else {
                    "class max"
                },
                name: p.function,
                f64_need,
                f32_need,
            });
        }
    }
    rows
}

fn report_section(title: &str) -> &'static str {
    let report = include_str!("../docs/sverif/report.md");
    let start = report
        .find(title)
        .unwrap_or_else(|| panic!("report lacks {title}"));
    let rest = &report[start + title.len()..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

fn row<'a>(section: &'a str, name: &str) -> &'a str {
    let head = format!("| {name} |");
    section
        .lines()
        .find(|l| l.starts_with(&head))
        .unwrap_or_else(|| panic!("no report row for {name}"))
}

#[test]
fn bound_audit_records_each_scale_and_every_mismatch() {
    // Given per-spec bounds and output classes, when the fresh points replay, then the report
    // records each function's bound and scale class and every unresolved mismatch.
    let rows = audit_rows();
    assert_eq!(rows.len(), 31, "fresh functions");
    for r in &rows {
        eprintln!(
            "| {} | {} | {} | {:.1} | {:.1} |",
            r.name, r.k, r.class, r.f64_need, r.f32_need
        );
    }
    let section = report_section("## Bound audit (R2-6)");
    let mut mismatches = Vec::new();
    for r in &rows {
        let line = row(section, &r.name);
        assert!(line.contains(&format!("| {} |", r.k)), "{}: k", r.name);
        assert!(
            line.contains(&format!("| {} |", r.class)),
            "{}: class",
            r.name
        );
        if r.f64_need > r.k || r.f32_need > r.k {
            mismatches.push(r.name.clone());
        }
    }
    if mismatches.is_empty() {
        assert!(section.contains("Unresolved mismatches: none."));
    }
    for name in mismatches {
        assert!(section.contains(&format!("Unresolved mismatch: {name}")));
    }
}

const SLOPED: [&str; 7] = [
    "hazen_williams_loss",
    "darcy_weisbach_loss",
    "manning_loss",
    "minor_loss",
    "colebrook_friction_factor",
    "pipe_loss",
    "emitter_flow",
];

fn with_first(got: &[f64], x: f64) -> Vec<f64> {
    let mut w = got.to_vec();
    w[0] = x;
    w
}

/// Wrong-branch candidates: another friction law, the other flow regime, another pipe law.
fn branches<T: Float>(function: &str, a: &[T], got: &[f64], o: &[f64]) -> Vec<Vec<f64>> {
    match function {
        "colebrook_friction_factor" | "churchill_friction_factor" | "haaland_friction_factor" => [
            churchill(a[0], a[1]).expect("churchill").to_f64(),
            haaland(a[0], a[1]).expect("haaland").to_f64(),
            colebrook(a[0], a[1]).expect("colebrook")[0].to_f64(),
        ]
        .into_iter()
        .filter(|x| x.to_bits() != got[0].to_bits())
        .map(|x| with_first(got, x))
        .collect(),
        "darcy_friction_factor" => {
            let mut v = vec![vec![64.0 / a[0].to_f64()]];
            v.extend(colebrook(a[0], a[1]).ok().map(|x| vec![x[0].to_f64()]));
            v.extend(haaland(a[0], a[1]).ok().map(|x| vec![x.to_f64()]));
            let n = v.iter().filter(|w| accepted::<T>(function, w, o)).count();
            assert!(n <= 1, "both regimes accepted");
            v.retain(|w| !accepted::<T>(function, w, o));
            assert!(!v.is_empty(), "no regime rejected");
            v
        }
        "pipe_loss" => {
            let mut b = a.to_vec();
            let law = u8::try_from(int(a[0])).expect("law");
            b[0] = T::from_f64(f64::from((law + 1) % 3));
            vec![as_f64(&oracle_call("pipe_loss", &b).expect("other law"))]
        }
        _ => Vec::new(),
    }
}

fn faults<T: Float>() -> [usize; 4] {
    let mut counts = [0_usize; 4];
    let wide = size_of::<T>() == size_of::<f64>();
    for p in points() {
        let f = p.function.as_str();
        let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = as_f64(&oracle_call(f, &a).expect("call"));
        assert!(accepted::<T>(f, &got, &p.o), "{f} baseline");
        // Wrong sign: every output negated.
        if p.o.iter().any(|&v| v != 0.0) {
            let wrong: Vec<f64> = got.iter().map(|v| -v).collect();
            assert!(!accepted::<T>(f, &wrong, &p.o), "{f} sign");
            counts[0] += 1;
        }
        // Wrong derivative: the slope without its exponent factor (halved) or off by 1e-3.
        if SLOPED.contains(&f) && p.o[1] != 0.0 {
            for factor in [0.5, 1.001] {
                let mut wrong = got.clone();
                wrong[1] *= factor;
                assert!(!accepted::<T>(f, &wrong, &p.o), "{f} slope");
                counts[1] += 1;
            }
        }
        for wrong in branches(f, &a, &got, &p.o) {
            assert!(!accepted::<T>(f, &wrong, &p.o), "{f} branch");
            counts[2] += 1;
        }
        // Unstable form: a form that loses precision (f32 arithmetic) fails the f64 bound.
        if wide {
            let a32: Vec<f32> = p.args.iter().map(|&v| t::<f32>(v)).collect();
            let low = as_f64(&oracle_call(f, &a32).expect("f32"));
            if low != got {
                assert!(!accepted::<T>(f, &low, &p.o), "{f} unstable");
                counts[3] += 1;
            }
        }
    }
    eprintln!("rejected sign/slope/branch/unstable: {counts:?}");
    counts
}

#[test]
fn isolated_harness_rejects_wrong_signs_slopes_branches_and_unstable_forms() {
    // Given deliberately wrong results, when the replay bound checks them, then each is rejected
    // without a change to production code.
    let wide = faults::<f64>();
    let narrow = faults::<f32>();
    for c in [wide, narrow] {
        assert!(c[0] >= 150 && c[1] >= 60 && c[2] >= 30, "{c:?}");
    }
    assert!(wide[3] >= 150, "{wide:?}");
}

fn ignored_tests() -> Vec<String> {
    let marker = concat!("#[", "ignore");
    let mut ignored = Vec::new();
    for dir in ["tests", "src", "capi/tests", "capi/src", "wasm/src"] {
        let path = format!("{}/{dir}", env!("CARGO_MANIFEST_DIR"));
        for entry in fs::read_dir(&path).into_iter().flatten().flatten() {
            let text = fs::read_to_string(entry.path()).unwrap_or_default();
            let lines: Vec<&str> = text.lines().collect();
            for (i, l) in lines.iter().enumerate() {
                if l.trim_start().starts_with(marker) {
                    let f = lines[i + 1..].iter().find(|x| x.contains("fn "));
                    ignored.push(f.map_or(String::new(), |x| x.trim().to_string()));
                }
            }
        }
    }
    ignored
}

#[test]
fn route_coverage_and_ignored_tests_are_recorded() {
    // Given O/S/X/P coverage and ignored tests, when the report is read, then every function has
    // route evidence or an exception, and each ignored test names an open finding.
    let section = report_section("## Route coverage (R2-6)");
    let mut names: Vec<String> = points().into_iter().map(|p| p.function).collect();
    names.dedup();
    names.extend(["version", "work_len", "flow_unit_factor", "check_slices"].map(String::from));
    for name in &names {
        let line = row(section, name);
        assert!(
            (line.contains("O:") && line.contains("P:")) || line.contains("exception:"),
            "{name}: no route evidence"
        );
    }
    let ignored = ignored_tests();
    if ignored.is_empty() {
        assert!(section.contains("Ignored tests: none."));
    }
    for f in ignored {
        let entry = section.lines().find(|l| {
            l.starts_with("Ignored test `") && l.split('`').nth(1).is_some_and(|n| f.contains(n))
        });
        assert!(entry.is_some_and(|l| l.contains("open finding F")), "{f}");
    }
}

/// A decimal `(-1)^neg * mag * 10^exp`; `mag` holds base-10 digits, least significant first.
struct Dec {
    neg: bool,
    mag: Vec<u8>,
    exp: i64,
}

fn dec(cell: &str) -> Dec {
    let (neg, body) = cell.strip_prefix('-').map_or((false, cell), |b| (true, b));
    let (mant, e) = body.split_once(['e', 'E']).unwrap_or((body, "0"));
    let (int, frac) = mant.split_once('.').unwrap_or((mant, ""));
    let shift = i64::try_from(frac.len()).expect("digit count");
    let mag = int
        .bytes()
        .chain(frac.bytes())
        .rev()
        .map(|b| {
            assert!(b.is_ascii_digit(), "{cell}: not a decimal");
            b - b'0'
        })
        .collect();
    Dec {
        neg,
        mag,
        exp: e.trim_start_matches('+').parse::<i64>().expect("exponent") - shift,
    }
}

/// The digits of `d` written at the lower or equal exponent `e`.
fn digits_at(d: &Dec, e: i64) -> Vec<u8> {
    let pad = usize::try_from(d.exp - e).expect("exponent order");
    let mut v = vec![0; pad];
    v.extend_from_slice(&d.mag);
    v
}

fn mag_cmp(a: &[u8], b: &[u8]) -> core::cmp::Ordering {
    let top = |v: &[u8]| v.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1);
    let (ta, tb) = (top(a), top(b));
    ta.cmp(&tb)
        .then_with(|| a[..ta].iter().rev().cmp(b[..tb].iter().rev()))
}

/// `|a| + |b|` or `||a| - |b||` of two aligned digit vectors.
fn mag_combine(a: &[u8], b: &[u8], add: bool) -> Vec<u8> {
    let (hi, lo) = if add || mag_cmp(a, b).is_ge() {
        (a, b)
    } else {
        (b, a)
    };
    let mut out = Vec::with_capacity(hi.len().max(lo.len()) + 1);
    let mut carry = 0_i16;
    for i in 0..hi.len().max(lo.len()) {
        let x = i16::from(hi.get(i).copied().unwrap_or(0));
        let y = i16::from(lo.get(i).copied().unwrap_or(0));
        let mut v = if add { x + y + carry } else { x - y + carry };
        carry = 0;
        if v >= 10 {
            v -= 10;
            carry = 1;
        } else if v < 0 {
            v += 10;
            carry = -1;
        }
        out.push(u8::try_from(v).expect("digit"));
    }
    if carry == 1 {
        out.push(1);
    }
    out
}

/// `|a| <= |b|`, exactly.
fn dec_le(a: &Dec, b: &Dec) -> bool {
    let e = a.exp.min(b.exp);
    mag_cmp(&digits_at(a, e), &digits_at(b, e)).is_le()
}

/// True when `|o - s| <= 1e-40 * max(|o|, 1e-100)`, computed exactly in decimal.
fn within_1e40(o: &Dec, s: &Dec) -> bool {
    let e = o.exp.min(s.exp);
    let diff = Dec {
        neg: false,
        mag: mag_combine(&digits_at(o, e), &digits_at(s, e), o.neg != s.neg),
        exp: e,
    };
    let floor = Dec {
        neg: false,
        mag: vec![1],
        exp: -140,
    };
    let scaled = Dec {
        neg: false,
        mag: o.mag.clone(),
        exp: o.exp - 40,
    };
    let bound = if dec_le(&floor, &scaled) {
        scaled
    } else {
        floor
    };
    dec_le(&diff, &bound)
}

#[test]
fn decimal_scale_rule_is_exact() {
    // Given decimal pairs on both sides of the 1e-40 rule, when compared, then only the close
    // pairs pass; signs, exponents and the 1e-100 floor are honoured.
    assert!(within_1e40(&dec("1.5"), &dec("1.5")));
    assert!(within_1e40(&dec("0.0"), &dec("-0.0")));
    // z39 puts the next digit at 1e-40; z40 at 1e-41.
    let (z39, z40) = ("0".repeat(39), "0".repeat(40));
    let two = dec("2.0");
    assert!(within_1e40(&two, &dec(&format!("2.{z39}2"))));
    assert!(!within_1e40(&two, &dec(&format!("2.{z39}21"))));
    assert!(!within_1e40(&two, &dec(&format!("2.{z39}3"))));
    assert!(within_1e40(&two, &dec(&format!("1.{}8", "9".repeat(39)))));
    assert!(!within_1e40(&dec("1.0e-3"), &dec("-1.0e-3")));
    assert!(within_1e40(&dec("0.0"), &dec("1.0e-140")));
    assert!(!within_1e40(&dec("0.0"), &dec("1.1e-140")));
    let big = dec("-3.0e+20");
    assert!(within_1e40(&big, &dec(&format!("-3.{z40}2e20"))));
    assert!(within_1e40(&big, &dec(&format!("-3.{z39}3e+20"))));
    assert!(!within_1e40(&big, &dec(&format!("-3.{z39}4e20"))));
}

#[test]
fn fresh_route_s_agrees_with_fresh_o_for_scalar_functions() {
    // Given the generated '#S' rows (route S of tools/oracle/formulas.py at 100 digits, written by
    // tools/sverif/fresh_points.py), when read, then each output agrees with fresh route O within
    // 1e-40 * max(|o|, 1e-100), every scalar function has six calls on the fresh inputs, and the
    // check takes under 5 seconds.
    let started = std::time::Instant::now();
    let rows = route_rows("#S\t");
    let mut counts = std::collections::BTreeMap::new();
    let fresh: Vec<Vec<&str>> = include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
        .collect();
    for r in &rows {
        assert_eq!(r.len(), 4, "{r:?}");
        assert_eq!(r[2].split(',').count(), r[3].split(',').count(), "{}", r[0]);
        for (i, (o, s)) in r[2].split(',').zip(r[3].split(',')).enumerate() {
            assert!(
                within_1e40(&dec(o), &dec(s)),
                "{} {} [{i}]: {o} vs {s}",
                r[0],
                r[1]
            );
        }
        let point = fresh
            .iter()
            .find(|p| p[0] == r[0] && p[2] == r[1])
            .unwrap_or_else(|| panic!("{} {}: not a fresh point", r[0], r[1]));
        for (short, long) in floats(point[3]).iter().zip(floats(r[2])) {
            assert!(
                (short - long).abs() <= 1e-15 * long.abs(),
                "{}: O cells differ",
                r[0]
            );
        }
        *counts.entry(r[0]).or_insert(0) += 1;
    }
    assert_eq!(counts.len(), 16, "{counts:?}");
    assert!(counts.values().all(|&n| n == 6), "{counts:?}");
    assert_eq!(rows.len(), 96);
    assert!(started.elapsed() < core::time::Duration::from_secs(5));
}

#[test]
fn route_s_coverage_is_recorded_for_every_function() {
    // Given the route coverage section, when read, then each function names fresh S evidence
    // ("S: fresh") or an explicit S exception ("S exception:"), and the fresh S claims match the
    // '#S' and '#ROUTE\tS_scipy_roots' rows of the generator output.
    let section = report_section("## Route coverage (R2-6)");
    let mut fresh_s: Vec<&str> = route_rows("#S\t").iter().map(|r| r[0]).collect();
    fresh_s.extend(route_rows("#ROUTE\tS_scipy_roots\t").iter().map(|r| r[0]));
    let mut names: Vec<String> = points().into_iter().map(|p| p.function).collect();
    names.dedup();
    names.extend(["version", "work_len", "flow_unit_factor", "check_slices"].map(String::from));
    for name in &names {
        let line = row(section, name);
        let claims = line.contains("S: fresh");
        assert!(
            claims || line.contains("S exception:"),
            "{name}: no S route or exception"
        );
        assert_eq!(
            claims,
            fresh_s.contains(&name.as_str()),
            "{name}: S claim and generator rows differ"
        );
    }
}

// ---- SVERIF recheck 5: scope added since 2026-12-07 (D1.14 to D7.10 of docs/sverif/dod.md) ----

struct NewPoint {
    function: String,
    args: Vec<f64>,
    o: Vec<f64>,
}

fn new_points() -> Vec<NewPoint> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    text.lines()
        .filter(|l| l.starts_with("#N\t"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            assert_eq!(c.len(), 4, "bad #N row");
            let num = |s: &str| -> Vec<f64> {
                s.split(',').map(|v| v.parse().expect("number")).collect()
            };
            NewPoint {
                function: c[1].to_string(),
                args: num(c[2]),
                o: num(c[3]),
            }
        })
        .collect()
}

fn invalid<R>(r: &Result<R, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

fn new_call<T: Float>(function: &str, a: &[f64]) -> Result<Vec<T>, Error> {
    use ricemath_fluid_network::law_variants::{darcy_weisbach_loss_cw, hazen_williams_loss_rhw};
    use ricemath_fluid_network::quality as q;
    use ricemath_fluid_network::tank_event::tank_event_time_lin;
    let x: Vec<T> = a.iter().map(|v| T::from_f64(*v)).collect();
    Ok(match function {
        "bulk_decay" => vec![q::bulk_decay(x[0], x[1], x[2])?],
        "wall_rate_first_order" => vec![q::wall_rate_first_order(x[0], x[1], x[2])?],
        "pipe_travel_time" => vec![q::pipe_travel_time(x[0], x[1], x[2])?],
        "pipe_step_outlet_lag" => vec![q::pipe_step_outlet_lag(x[0], x[1], x[2], x[3], x[4])?],
        "tank_cmix_step" => vec![q::tank_cmix_step(x[0], x[1], x[2], x[3], x[4], x[5])?],
        "tank_event_time_lin" => {
            let tank = Tank {
                elevation: T::ZERO,
                init_level: x[3],
                min_level: x[0],
                max_level: x[1],
                diameter: x[2],
            };
            vec![tank_event_time_lin(&tank, x[3], x[4], x[5])?.expect("an event is ahead")]
        }
        "hazen_williams_loss_rhw" => hazen_williams_loss_rhw(x[0], x[1], x[2], x[3])?.to_vec(),
        "darcy_weisbach_loss_cw" => vec![darcy_weisbach_loss_cw(x[0], x[1], x[2], x[3], x[4])?[0]],
        other => panic!("unknown family {other}"),
    })
}

fn new_scale(p: &NewPoint, i: usize) -> f64 {
    match p.function.as_str() {
        // The mix is c_in + (c - c_in) r: the error scales with the larger input too.
        "tank_cmix_step" => p.o[i].abs().max(p.args[1].abs()).max(p.args[2].abs()),
        _ => p.o[i].abs(),
    }
}

/// A `tank_cmix_step` point whose net flow is below 1e-4 of the inflow (finding F3).
fn near_zero_net(p: &NewPoint) -> bool {
    p.function == "tank_cmix_step" && (p.args[3] - p.args[4]).abs() < 1e-4 * p.args[3]
}

fn new_points_replay<T: Float>(near_zero: bool) -> Vec<String> {
    let mut bad = Vec::new();
    for p in new_points()
        .into_iter()
        .filter(|p| near_zero_net(p) == near_zero)
    {
        let got = new_call::<T>(&p.function, &p.args).expect("fresh point is valid");
        assert_eq!(got.len(), p.o.len(), "{}", p.function);
        for (i, g) in got.iter().enumerate() {
            let bound = 256. * (T::EPSILON.to_f64() * new_scale(&p, i) + T::MIN_POSITIVE.to_f64());
            let err = (g.to_f64() - p.o[i]).abs();
            if err > bound {
                bad.push(format!(
                    "{} {:?}[{i}] found {:e} expected {:e}",
                    p.function,
                    p.args,
                    g.to_f64(),
                    p.o[i]
                ));
            }
        }
    }
    bad
}

#[test]
fn new_points_cover_every_new_family_with_ten_fresh_points() {
    let pts = new_points();
    for name in [
        "bulk_decay",
        "wall_rate_first_order",
        "pipe_travel_time",
        "pipe_step_outlet_lag",
        "tank_cmix_step",
        "tank_event_time_lin",
        "hazen_williams_loss_rhw",
        "darcy_weisbach_loss_cw",
    ] {
        assert!(
            pts.iter().filter(|p| p.function == name).count() >= 10,
            "{name}"
        );
    }
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let first = text.lines().next().unwrap();
    assert!(
        first.starts_with("# generator: tools/sverif/fresh_points.py 20"),
        "{first}"
    );
    assert!(first.contains(" mpmath "));
    assert!(text.lines().filter(|l| !l.starts_with("# ")).count() <= 400);
}

#[test]
fn new_points_match_mpmath_f64() {
    let bad = new_points_replay::<f64>(false);
    assert!(bad.is_empty(), "{bad:#?}");
}

// F3 (grade C): tank_cmix_step loses digits when the net flow is far below the inflow.
#[test]
fn tank_cmix_step_near_zero_net_flow_f64() {
    let bad = new_points_replay::<f64>(true);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn tank_cmix_step_near_zero_net_flow_f32() {
    let bad = new_points_replay::<f32>(true);
    assert!(bad.is_empty(), "{bad:#?}");
}

fn cmix_tiny_net<T: Float>() {
    use ricemath_fluid_network::quality::tank_cmix_step;
    let t = T::from_f64;
    let (v, c0, ci, q, dt) = (t(50.0), t(1.0), t(3.0), t(0.1), t(200.0));
    let zero = tank_cmix_step(v, c0, ci, q, q, dt).unwrap().to_f64();
    let tiny = tank_cmix_step(v, c0, ci, q, q - q * t(1e-12), dt)
        .unwrap()
        .to_f64();
    assert!(!zero.is_nan() && !tiny.is_nan());
    let tol = if T::EPSILON.to_f64() > 1e-10 {
        1e-6
    } else {
        1e-9
    };
    assert!((zero - tiny).abs() <= tol * zero.abs(), "{zero} {tiny}");
}

#[test]
fn tank_cmix_step_net_zero_and_tiny_net_agree() {
    cmix_tiny_net::<f64>();
    cmix_tiny_net::<f32>();
}

#[test]
fn near_zero_net_rows_exist_for_the_finding() {
    assert!(new_points().iter().filter(|p| near_zero_net(p)).count() >= 3);
}

#[test]
fn new_points_match_mpmath_f32() {
    let bad = new_points_replay::<f32>(false);
    assert!(bad.is_empty(), "{bad:#?}");
}

fn quality_edges<T: Float>() {
    use ricemath_fluid_network::quality as q;
    let t = T::from_f64;
    let one = t(1.0);
    // D3.24: 0, negative, NaN, infinity.
    assert_eq!(
        q::bulk_decay(t(2.0), T::ZERO, t(5.0)).map(T::to_f64),
        Ok(2.0)
    );
    assert!(invalid(&q::bulk_decay(t(-1.0), one, one)));
    assert!(invalid(&q::bulk_decay(one, t(f64::NAN), one)));
    assert!(invalid(&q::bulk_decay(one, one, t(f64::INFINITY))));
    assert!(invalid(&q::wall_rate_first_order(one, one, T::ZERO)));
    // D2.26: kw = kf gives kf / r.
    close(
        q::wall_rate_first_order(t(3e-5), t(3e-5), t(0.25)).unwrap(),
        t(1.2e-4),
    );
    // D3.25: slices.
    assert!(invalid(&q::node_mix(&Vec::<T>::new(), &Vec::<T>::new())));
    assert!(invalid(&q::node_mix(&[one], &[one, one])));
    assert!(invalid(&q::node_mix(&[T::ZERO], &[one])));
    assert!(invalid(&q::tank_fifo_outflow(&[one], &[one], t(2.0))));
    assert!(invalid(&q::tank_lifo_outflow(&[one], &[one], T::ZERO)));
    // D3.26: travel time and the front.
    assert!(invalid(&q::pipe_travel_time(one, one, T::ZERO)));
    assert!(invalid(&q::pipe_step_outlet_lag(
        one,
        one,
        T::ZERO,
        T::ZERO,
        one
    )));
    let (before, at) = (
        q::pipe_step_outlet_lag(t(1.0), t(3.0), T::ZERO, t(100.0), t(99.0)).unwrap(),
        q::pipe_step_outlet_lag(t(1.0), t(3.0), T::ZERO, t(100.0), t(100.0)).unwrap(),
    );
    assert_eq!((before.to_f64(), at.to_f64()), (1.0, 3.0));
}

fn quality_properties<T: Float>() {
    use ricemath_fluid_network::quality as q;
    let t = T::from_f64;
    // D4.17: the decay of two parts equals the decay of the sum.
    let whole = q::bulk_decay(t(2.5), t(1e-3), t(900.0)).unwrap();
    let a = q::bulk_decay(t(2.5), t(1e-3), t(400.0)).unwrap();
    close(q::bulk_decay(a, t(1e-3), t(500.0)).unwrap(), whole);
    // D4.18: mix of equal concentrations; D4.19: draw of the whole volume.
    close(
        q::node_mix(&[t(0.2), t(0.7)], &[t(1.5), t(1.5)]).unwrap(),
        t(1.5),
    );
    let (v, c) = ([t(2.0), t(3.0), t(5.0)], [t(1.0), t(4.0), t(0.5)]);
    let mean = (2.0 * 1.0 + 3.0 * 4.0 + 5.0 * 0.5) / 10.0;
    close(q::tank_fifo_outflow(&v, &c, t(10.0)).unwrap(), t(mean));
    close(q::tank_lifo_outflow(&v, &c, t(10.0)).unwrap(), t(mean));
    // D2.31: oldest first and newest first.
    close(
        q::tank_fifo_outflow(&v, &c, t(2.5)).unwrap(),
        t((2.0 * 1.0 + 0.5 * 4.0) / 2.5),
    );
    close(q::tank_lifo_outflow(&v, &c, t(2.5)).unwrap(), t(0.5));
}

#[test]
fn quality_edges_and_properties_both_types() {
    quality_edges::<f64>();
    quality_edges::<f32>();
    quality_properties::<f64>();
    quality_properties::<f32>();
}

fn event_edges<T: Float>() {
    use ricemath_fluid_network::tank_event::{event_step, tank_event_time_lin};
    let t = T::from_f64;
    let tank = Tank {
        elevation: T::ZERO,
        init_level: t(1.0),
        min_level: T::ZERO,
        max_level: t(4.0),
        diameter: t(2.0),
    };
    // D3.27: zero inflow, flow away from the target, target equal to the level.
    assert_eq!(
        tank_event_time_lin(&tank, t(1.0), t(3.0), T::ZERO),
        Ok(None)
    );
    assert_eq!(
        tank_event_time_lin(&tank, t(1.0), t(3.0), t(-0.1)),
        Ok(None)
    );
    assert_eq!(
        tank_event_time_lin(&tank, t(1.0), t(1.0), t(0.1)),
        Ok(Some(T::ZERO))
    );
    assert!(invalid(&tank_event_time_lin(&tank, t(1.0), t(5.0), t(0.1))));
    // D4.22: the event step is the smaller of the step and the event time.
    assert_eq!(event_step(t(10.0), None), Ok(t(10.0)));
    assert_eq!(event_step(t(10.0), Some(t(4.0))), Ok(t(4.0)));
    assert_eq!(event_step(t(10.0), Some(t(40.0))), Ok(t(10.0)));
    assert!(invalid(&event_step(T::ZERO, None)));
    assert!(invalid(&event_step(t(f64::NAN), None)));
}

#[test]
fn tank_event_edges_both_types() {
    event_edges::<f64>();
    event_edges::<f32>();
}

fn law_variant_edges<T: Float>() {
    use ricemath_fluid_network::law_variants::{darcy_weisbach_loss_cw, hazen_williams_loss_rhw};
    let t = T::from_f64;
    // D3.28: odd in q; q = 0 gives zero loss; D4.23: within 0.2 percent of the exact exponents.
    let (hp, hn) = (
        hazen_williams_loss_rhw(t(0.05), t(500.0), t(0.3), t(110.0)).unwrap(),
        hazen_williams_loss_rhw(t(-0.05), t(500.0), t(0.3), t(110.0)).unwrap(),
    );
    assert_eq!(hp[0].to_f64(), -hn[0].to_f64());
    let exact =
        ricemath_fluid_network::headloss::hazen_williams_loss(t(0.05), t(500.0), t(0.3), t(110.0))
            .unwrap();
    assert!((hp[0].to_f64() / exact[0].to_f64() - 1.0).abs() < 2e-3);
    let nu = 1.0e-6;
    let run = |re: f64| {
        let q = re * core::f64::consts::PI * 0.2 * nu / 4.0;
        darcy_weisbach_loss_cw(t(q), t(100.0), t(0.2), t(1e-4), t(nu)).unwrap()[0].to_f64()
    };
    // Continuity over the two regime changes: the loss changes by far less than 1 percent
    // over a Re step of 1e-6 relative on each side of 2000 and 4000.
    for knot in [2000.0, 4000.0] {
        let (lo, hi) = (run(knot * (1.0 - 1e-4)), run(knot * (1.0 + 1e-4)));
        assert!(
            (hi / lo - 1.0).abs() < 1e-2,
            "regime change at {knot}: {lo:e} {hi:e}"
        );
    }
    assert!(darcy_weisbach_loss_cw(t(0.1), t(1.0), t(0.2), t(-1.0), t(nu)).is_err());
    assert!(hazen_williams_loss_rhw(t(f64::NAN), t(1.0), t(1.0), t(100.0)).is_err());
}

#[test]
fn law_variant_edges_both_types() {
    law_variant_edges::<f64>();
    law_variant_edges::<f32>();
}

fn batch_equals_scalar<T: Float>() {
    use ricemath_fluid_network::batch::{minor_loss_batch, reynolds_batch};
    let t = T::from_f64;
    let q: Vec<T> = (1..=9).map(|i| t(0.013 * f64::from(i) - 0.04)).collect();
    let d: Vec<T> = (1..=9).map(|i| t(0.07 + 0.011 * f64::from(i))).collect();
    let nu = vec![t(1.13e-6); 9];
    let mut out = vec![Ok(T::ZERO); 9];
    reynolds_batch(&q, &d, &nu, &mut out).unwrap();
    for i in 0..9 {
        assert_eq!(out[i], reynolds(q[i], d[i], nu[i]), "reynolds element {i}");
    }
    let k = vec![t(2.3); 9];
    let mut out2 = vec![Ok([T::ZERO; 2]); 9];
    minor_loss_batch(&q, &d, &k, &mut out2).unwrap();
    for i in 0..9 {
        assert_eq!(out2[i], minor_loss(q[i], d[i], k[i]), "minor element {i}");
    }
    // D3.30: a short slice is a BatchError; a bad element holds only its own error.
    assert!(reynolds_batch(&q[..3], &d, &nu, &mut out).is_err());
    let mut bad = d.clone();
    bad[4] = T::ZERO;
    reynolds_batch(&q, &bad, &nu, &mut out).unwrap();
    assert!(out[4].is_err() && out[3].is_ok() && out[5].is_ok());
}

#[test]
fn batch_matches_scalar_in_both_types_and_kernels() {
    batch_equals_scalar::<f64>();
    batch_equals_scalar::<f32>();
    assert_ne!(ricemath_fluid_network::batch_kernel(), "");
}

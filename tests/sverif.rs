//! SVERIF-2 checks: the fresh oracle points of `tests/sverif/generated/fresh_points.tsv`
//! (f64 and f32) and the edge checks of the definitions of done in `docs/sverif/dod.md`.

mod common;

use common::{int, loss_pipe, tank};
use std::fs;

use ricemath_fluid_network::darcy::{
    churchill_friction_factor, colebrook_friction_factor, haaland_friction_factor,
};
use ricemath_fluid_network::darcy::{darcy_friction_factor, darcy_weisbach_loss, reynolds};
use ricemath_fluid_network::demand::emitter_flow;
use ricemath_fluid_network::headloss::{hazen_williams_loss, hazen_williams_resistance};
use ricemath_fluid_network::manning::manning_loss;
use ricemath_fluid_network::minor::minor_loss;
use ricemath_fluid_network::pump::pump_curve_one_point;
use ricemath_fluid_network::pump::{pump_curve_three_points, pump_flow_at_head, pump_gain};
use ricemath_fluid_network::tank::{
    curve_tank_fill_time, curve_tank_level, curve_tank_step, curve_tank_volume, pattern_factor,
    tank_area, tank_fill_time, tank_step, tank_volume,
};
use ricemath_fluid_network::{
    EpsBuffers, EpsModel, EpsResults, Error, FixedHead, Float, FlowUnits, InpTables, Junction, Law,
    Options, eps_run, flow_unit_factor, gga_solve, inp_counts, inp_read, pipe_loss,
    pressure_demand, work_len,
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
        assert_eq!(c.len(), 5, "bad TSV row");
        let args: Vec<f64> = c[2].split(',').map(|v| v.parse().expect("arg")).collect();
        let o: f64 = c[3].parse().expect("oracle");
        match out.last_mut() {
            Some(p) if p.function == c[0] && p.args == args => {
                assert_eq!(c[1].parse::<usize>().unwrap(), p.o.len());
                p.o.push(o);
            }
            _ => {
                assert_eq!(c[1], "0", "first output index");
                out.push(Point {
                    function: c[0].to_string(),
                    args,
                    o: vec![o],
                });
            }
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
        "colebrook_friction_factor" => colebrook_friction_factor(a[0], a[1])?.to_vec(),
        "churchill_friction_factor" => vec![churchill_friction_factor(a[0], a[1])?],
        "haaland_friction_factor" => vec![haaland_friction_factor(a[0], a[1])?],
        "pump_curve_three_points" => {
            pump_curve_three_points([[a[0], a[1]], [a[2], a[3]], [a[4], a[5]]])?.to_vec()
        }
        "pump_gain" => pump_gain([a[0], a[1], a[2]], a[3], a[4])?.to_vec(),
        "pump_flow_at_head" => pump_flow_at_head([a[0], a[1], a[2]], a[3], a[4])?.to_vec(),
        "pressure_demand" => pressure_demand(a[0], a[1], a[2], a[3], a[4])?.to_vec(),
        "tank_area" => vec![tank_area(&tank(a))?],
        "tank_volume" => vec![tank_volume(&tank(a), a[5])?],
        "tank_step" => vec![tank_step(&tank(a), a[5], a[6], a[7])?],
        "tank_fill_time" => vec![tank_fill_time(&tank(a), a[5], a[6])?],
        "pattern_factor" => vec![pattern_factor(&a[1..4], a[4], a[5])?],
        "curve_tank_volume" | "curve_tank_level" | "curve_tank_fill_time" | "curve_tank_step" => {
            let curve: Vec<[T; 2]> = a[1..7].chunks_exact(2).map(|p| [p[0], p[1]]).collect();
            vec![match function {
                "curve_tank_volume" => curve_tank_volume(&curve, a[7])?,
                "curve_tank_level" => curve_tank_level(&curve, a[7])?,
                "curve_tank_fill_time" => curve_tank_fill_time(&curve, a[7], a[8])?,
                _ => curve_tank_step(&curve, a[7], a[8], a[9])?,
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
        "flow_unit_factor" => {
            let units = [
                FlowUnits::Cfs,
                FlowUnits::Gpm,
                FlowUnits::Mgd,
                FlowUnits::Imgd,
                FlowUnits::Afd,
                FlowUnits::Lps,
                FlowUnits::Lpm,
                FlowUnits::Mld,
                FlowUnits::Cmh,
                FlowUnits::Cmd,
            ];
            vec![flow_unit_factor(units[int(a[0])])]
        }
        "work_len" => vec![number(work_len(int(a[0]), int(a[1])))],
        other => panic!("unknown function {other}"),
    })
}

fn number<T: Float>(v: usize) -> T {
    T::from_f64(f64::from(u32::try_from(v).unwrap()))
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
    let bytes: Vec<u8> = a.iter().map(|&v| u8::try_from(int(v)).unwrap()).collect();
    let text = String::from_utf8(bytes).unwrap();
    let c = inp_counts(&text)?;
    if function == "inp_counts" {
        return Ok([c.junctions, c.reservoirs, c.tanks, c.pipes]
            .map(number)
            .to_vec());
    }
    let mut junctions = vec![
        Junction {
            elevation: T::ZERO,
            demand: T::ZERO
        };
        c.junctions
    ];
    let mut reservoirs = vec![FixedHead { head: T::ZERO }; c.reservoirs];
    let mut tanks = vec![tank(&[T::ZERO; 5]); c.tanks];
    let mut pipes = vec![loss_pipe(&[T::ZERO; 4]); c.pipes];
    let mut junction_ids = vec![""; c.junctions];
    let mut reservoir_ids = vec![""; c.reservoirs];
    let mut tank_ids = vec![""; c.tanks];
    let mut pipe_ids = vec![""; c.pipes];
    let options = inp_read(
        &text,
        &mut InpTables {
            junctions: &mut junctions,
            reservoirs: &mut reservoirs,
            tanks: &mut tanks,
            pipes: &mut pipes,
            junction_ids: &mut junction_ids,
            reservoir_ids: &mut reservoir_ids,
            tank_ids: &mut tank_ids,
            pipe_ids: &mut pipe_ids,
        },
    )?;
    let suffix = text.lines().nth(1).unwrap().strip_prefix("fresh ").unwrap();
    for (ids, prefix) in [
        (&junction_ids, "J"),
        (&reservoir_ids, "R"),
        (&tank_ids, "T"),
        (&pipe_ids, "P"),
    ] {
        assert_eq!(ids.len(), 1);
        assert_eq!(ids[0], format!("{prefix}{suffix}"));
        assert!(text.contains(ids[0]));
    }
    let (j, r, t, p) = (junctions[0], reservoirs[0], tanks[0], pipes[0]);
    Ok(vec![
        j.elevation,
        j.demand,
        r.head,
        t.elevation,
        t.init_level,
        t.min_level,
        t.max_level,
        t.diameter,
        number(p.start),
        number(p.end),
        p.length,
        p.diameter,
        p.roughness,
        p.minor_loss,
        number(usize::from(p.open)),
        number(options.units as usize),
        number(options.headloss as usize),
    ])
}

/// The route tolerance of `tests/common/mod.rs`: `k * (eps * scale + tiny)`, with the
/// scalar bound uses k=256 and |o|. Networks use the existing fixture ceiling
/// k=16384 and the largest magnitude within each output class (PLAN.md), since
/// head subtraction and small loop flows amplify rounding error.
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
        assert_eq!(got.len(), p.o.len(), "{} output count", p.function);
        for (i, (y, o)) in got.iter().zip(&p.o).enumerate() {
            assert!(
                y.is_finite() && o.is_finite(),
                "{} nonfinite output",
                p.function
            );
            let (k, scale) = match p.function.as_str() {
                "gga_solve" => {
                    let class = if i < 2 { &p.o[..2] } else { &p.o[2..] };
                    (16384.0, class.iter().fold(0.0_f64, |m, v| m.max(v.abs())))
                }
                "eps_run" => {
                    let class = match i {
                        0..3 => &p.o[..3],
                        3..9 => &p.o[3..9],
                        _ => &p.o[9..],
                    };
                    (16384.0, class.iter().fold(0.0_f64, |m, v| m.max(v.abs())))
                }
                _ => (256.0, o.abs()),
            };
            let bound = k * (eps * scale + tiny);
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
        "colebrook_friction_factor",
        "churchill_friction_factor",
        "haaland_friction_factor",
        "pump_curve_three_points",
        "pump_gain",
        "pump_flow_at_head",
        "pressure_demand",
        "tank_area",
        "tank_volume",
        "tank_step",
        "pattern_factor",
        "curve_tank_volume",
        "curve_tank_level",
        "tank_fill_time",
        "curve_tank_fill_time",
        "curve_tank_step",
        "pipe_loss",
        "gga_solve",
        "eps_run",
        "inp_counts",
        "inp_read",
        "ldlt_solve",
        "work_len",
        "flow_unit_factor",
    ] {
        assert!(
            all.iter().filter(|p| p.function == name).count() >= 6,
            "missing {name}"
        );
    }
}

#[test]
fn shared_decoder_fixture_control() {
    // Keep the shared fixture reader and all its decoder controls exercised in this test crate.
    assert!(
        common::replay::<f64, _>("hazen_williams_resistance", |a| {
            hazen_williams_resistance(a[0], a[1], a[2])
        })
        .counts()
        .0 > 0
    );
}

#[test]
fn fresh_points_do_not_repeat_fixture_calls() {
    // Given generated calls, when normalized to fixture arguments, then none repeat numeric data.
    let mut fixtures = common::rows::<f64>();
    fixtures.extend(common::rows::<f32>());
    for p in points().iter().filter(|p| p.function != "flow_unit_factor") {
        for row in fixtures
            .iter()
            .filter(|r| r.function == p.function && r.error.is_none())
        {
            let args = if matches!(
                p.function.as_str(),
                "hazen_williams_loss"
                    | "darcy_weisbach_loss"
                    | "manning_loss"
                    | "minor_loss"
                    | "pump_curve_one_point"
                    | "pump_curve_three_points"
                    | "pump_gain"
                    | "emitter_flow"
                    | "pressure_demand"
                    | "pipe_loss"
            ) {
                &row.args[1..]
            } else {
                &row.args[..]
            };
            assert_ne!(p.args, args, "repeated fixture call {}", p.function);
        }
    }
}

fn pivot_checks<T: Float>() {
    let mut matrix = [T::ONE, T::ONE, T::ONE, T::ONE];
    let mut rhs = [T::ONE, T::ONE];
    assert!(matches!(
        ricemath_fluid_network::linalg::ldlt_solve(&mut matrix, &mut rhs),
        Err(Error::Singular { junction: 1 })
    ));
    let tiny_pivot = T::from_f64(512.0) * T::EPSILON;
    let off = (T::ONE - tiny_pivot).sqrt();
    let mut matrix = [T::ONE, off, off, T::ONE];
    assert!(matches!(
        ricemath_fluid_network::linalg::ldlt_solve(&mut matrix, &mut rhs),
        Err(Error::Singular { junction: 1 })
    ));
}

#[test]
fn ldlt_rejects_singular_and_small_relative_pivots() {
    // Given singular or sub-threshold SPD pivots, when factored, then the pivot is rejected.
    pivot_checks::<f64>();
    pivot_checks::<f32>();
}

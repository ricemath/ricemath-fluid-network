//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! value rows have a bound and the error rows have none, and the hard cases of `PLAN.md` have
//! rows.

mod common;

use std::collections::HashMap;

use common::{Row, rows};
use ricemath_fluid_network::{Error, Float};

const PLAN: [&str; 22] = [
    "darcy_friction_factor",
    "darcy_weisbach_loss",
    "emitter_flow",
    "eps_run",
    "flow_unit_factor",
    "gga_solve",
    "hazen_williams_loss",
    "hazen_williams_resistance",
    "inp_counts",
    "inp_read",
    "manning_loss",
    "minor_loss",
    "pattern_factor",
    "pipe_loss",
    "pressure_demand",
    "pump_curve_one_point",
    "pump_curve_three_points",
    "pump_gain",
    "reynolds",
    "tank_area",
    "tank_step",
    "tank_volume",
];

fn names<T: Float>() -> Vec<String> {
    let mut v: Vec<String> = rows::<T>().into_iter().map(|r| r.function).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

fn check_bounds(all: &[Row]) {
    for r in all {
        if r.error.is_none() {
            assert!(r.k >= 16.0, "{r:?}");
            assert!(r.scale >= r.o.abs(), "{r:?}");
        } else {
            assert!(r.o.is_nan() && r.k.is_nan() && r.x.is_none(), "{r:?}");
            let e = r.error.as_deref().unwrap_or("");
            assert!(
                e == "NoValue"
                    || e == "Singular"
                    || e.starts_with("Parse:")
                    || e.starts_with("InvalidInput:"),
                "{r:?}"
            );
        }
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    check_bounds(&rows::<f64>());
    check_bounds(&rows::<f32>());
}

fn has(all: &[Row], function: &str, test: impl Fn(&Row) -> bool) -> bool {
    all.iter()
        .any(|r| r.function == function && r.error.is_none() && test(r))
}

fn error(all: &[Row], function: &str, want: &str) -> bool {
    all.iter()
        .any(|r| r.function == function && r.error.as_deref().is_some_and(|e| e.starts_with(want)))
}

/// The hard cases of `PLAN.md` have rows: a pipe whose plain resistance overflows `f32`; the
/// friction factor at both ends of the transition and inside it; a three-point pump curve
/// with nearly equal flows; a pump slope with no value; a network with high heads and small
/// losses, a closed pipe, a junction without a path to a fixed head; a full tank; the parse
/// errors of the input files.
#[test]
fn the_hard_cases_have_rows() {
    let f64_rows = rows::<f64>();
    let f32_rows = rows::<f32>();
    for all in [&f64_rows, &f32_rows] {
        assert!(has(all, "hazen_williams_loss", |r| r.args[3] < 1e-7));
        for re in [2000.0, 3000.0, 4000.0] {
            assert!(has(all, "darcy_friction_factor", |r| (r.args[0] - re)
                .abs()
                < 0.5));
        }
        assert!(has(all, "pump_curve_three_points", |r| {
            (r.args[5] - r.args[3]) / r.args[3] < 1e-3
        }));
        assert!(error(all, "pump_gain", "NoValue"));
        assert!(has(all, "gga_solve", |r| r
            .args
            .iter()
            .any(|&v| v >= 1000.0)));
        assert!(error(all, "gga_solve", "Singular"));
        assert!(has(all, "eps_run", |r| r.args[0] > 1.5));
        assert!(has(all, "tank_step", |r| (r.o - r.args[3]).abs() < 1e-12));
        assert!(has(all, "tank_step", |r| (r.o - r.args[2]).abs() < 1e-12));
        let parse = all
            .iter()
            .filter(|r| {
                r.function == "inp_read"
                    && r.error.as_deref().is_some_and(|e| e.starts_with("Parse:"))
            })
            .count();
        assert_eq!(parse, 6);
    }
}

/// The oracle replays itself: a lookup of the fixture values passes every row of
/// `minor_loss` (this also keeps every helper of `tests/common/` in use in this test file).
#[test]
fn the_oracle_replays() {
    let table: HashMap<Vec<u64>, Result<f64, String>> = rows::<f64>()
        .into_iter()
        .filter(|r| r.function == "minor_loss")
        .map(|r| {
            let v = r.error.clone().map_or(Ok(r.o), Err);
            (r.args.iter().map(|v| v.to_bits()).collect(), v)
        })
        .collect();
    let report = common::replay::<f64, _>("minor_loss", |a| {
        let key: Vec<u64> = a.iter().map(|v| v.to_bits()).collect();
        match table.get(&key) {
            Some(Ok(o)) => Ok(*o),
            Some(Err(e)) => Err(Error::InvalidInput {
                name: ["q", "diameter", "k"]
                    .into_iter()
                    .find(|n| e.strip_prefix("InvalidInput:") == Some(*n))
                    .unwrap_or("?"),
                reason: "fixture",
            }),
            None => panic!("no row"),
        }
    });
    assert_eq!(report.counts(), (123, 3, 60));
}

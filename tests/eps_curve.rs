//! Variable-area tanks: the curve conversions and one step of the extended-period run.
use ricemath_fluid_network::eps_curve::{
    curve_tank_step_euler, curve_tank_step_trap, eps_run_curve_euler, eps_run_curve_trap,
};
use ricemath_fluid_network::law::Law;
use ricemath_fluid_network::tank::{curve_tank_level, curve_tank_volume};
use ricemath_fluid_network::{
    EpsBuffers, EpsModel, EpsResults, Error, FixedHead, Junction, Options, Pipe, Tank, tank_area,
};

const CURVE: [[f64; 2]; 4] = [[0.0, 0.0], [2.0, 10.0], [3.0, 30.0], [6.0, 45.0]];

fn close(got: f64, expected: f64, relative: f64) {
    assert!(
        (got - expected).abs() <= relative * expected.abs(),
        "{got} != {expected}"
    );
}

fn tank(level: f64) -> Tank<f64> {
    Tank {
        elevation: 40.0,
        init_level: level,
        min_level: 0.0,
        max_level: 6.0,
        diameter: 3.0,
    }
}

#[test]
fn cylinder_curve_volume_is_area_times_level() {
    // Source: the cylinder identity V = A h; A from `tank_area`, checked against mpmath elsewhere.
    let area = tank_area(&tank(1.0)).unwrap();
    let curve = [[0.0, 0.0], [6.0, 6.0 * area]];
    for level in [0.0, 0.1, 1.0, 2.5, 5.9, 6.0] {
        close(
            curve_tank_volume(&curve, level).unwrap(),
            area * level,
            1e-9,
        );
    }
}

#[test]
fn level_returns_through_volume_at_points_and_ends() {
    // Source: the inverse identity.
    for level in [0.0, 0.7, 2.0, 2.4, 3.0, 4.9, 6.0] {
        let volume = curve_tank_volume(&CURVE, level).unwrap();
        close(curve_tank_level(&CURVE, volume).unwrap(), level, 1e-9);
    }
}

#[test]
fn bad_level_or_curve_is_an_error() {
    let named = |r: Result<f64, Error>, want: &str| {
        assert!(
            matches!(r, Err(Error::InvalidInput { name, .. }) if name == want),
            "{r:?}"
        );
    };
    let falling = [[0.0, 0.0], [2.0, 10.0], [3.0, 9.0]];
    for level in [-0.1, 6.1, f64::NAN] {
        named(curve_tank_volume(&CURVE, level), "level");
        named(curve_tank_step_euler(&CURVE, level, 1.0, 1.0), "level");
        named(curve_tank_step_trap(&CURVE, level, 1.0, 1.0, 1.0), "level");
    }
    named(curve_tank_volume(&falling, 1.0), "curve");
    named(curve_tank_step_trap(&falling, 1.0, 1.0, 1.0, 1.0), "curve");
    named(
        curve_tank_step_trap(&CURVE, 1.0, f64::NAN, 1.0, 1.0),
        "inflow_start",
    );
    named(
        curve_tank_step_trap(&CURVE, 1.0, 1.0, f64::INFINITY, 1.0),
        "inflow_end",
    );
    named(curve_tank_step_trap(&CURVE, 1.0, 1.0, 1.0, 0.0), "dt");
}

#[test]
fn trapezoidal_step_uses_the_mean_inflow() {
    // Source: V1 = V0 + dt (q0 + q1) / 2; volume 5 + 10 * 2 = 25 m^3 is level 2.75 m.
    close(
        curve_tank_step_trap(&CURVE, 1.0, 1.0, 3.0, 10.0).unwrap(),
        2.75,
        1e-12,
    );
}

/// One step: reservoir, pipe, junction, pipe, tank. Returns the new level.
fn one_step(level: f64, dt: f64, curve: &[[f64; 2]], trap: bool) -> Result<f64, Error> {
    let junctions = [Junction {
        elevation: 0.0,
        demand: 0.0,
    }];
    let reservoirs = [FixedHead { head: 60.0 }];
    let tanks = [tank(level)];
    let pipe = Pipe {
        start: 1,
        end: 0,
        length: 400.0,
        diameter: 0.3,
        roughness: 120.0,
        minor_loss: 0.0,
        open: true,
    };
    let pipes = [
        pipe,
        Pipe {
            start: 0,
            end: 2,
            ..pipe
        },
    ];
    let model = EpsModel {
        junctions: &junctions,
        reservoirs: &reservoirs,
        tanks: &tanks,
        pipes: &pipes,
        law: Law::HazenWilliams,
        pattern: &[1.0],
        pattern_step: dt,
        hydraulic_step: dt,
        steps: 1,
    };
    let options = Options {
        tolerance: 1e-12,
        max_iterations: 100,
        ..Options::standard()
    };
    let (mut work, mut step, mut fixed) = ([0.0; 32], junctions, [FixedHead { head: 0.0 }; 2]);
    let (mut heads, mut flows, mut levels) = ([0.0; 1], [0.0; 2], [0.0; 2]);
    let buffers = EpsBuffers {
        work: &mut work,
        junctions: &mut step,
        fixed: &mut fixed,
    };
    let results = EpsResults {
        heads: &mut heads,
        flows: &mut flows,
        levels: &mut levels,
    };
    let run = if trap {
        eps_run_curve_trap
    } else {
        eps_run_curve_euler
    };
    run(&model, &[curve], &options, buffers, results)?;
    Ok(levels[1])
}

#[test]
fn one_step_matches_mpmath_reference() {
    // Source: tests/data/eps_curve.tsv, mpmath at 60 digits (tools/oracle/gen_eps_curve.py).
    let data = include_str!("data/eps_curve.tsv");
    let mut rows = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let v: Vec<f64> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        close(one_step(v[0], v[1], &CURVE, false).unwrap(), v[2], 1e-8);
        close(one_step(v[0], v[1], &CURVE, true).unwrap(), v[3], 1e-8);
        rows += 1;
    }
    assert_eq!(rows, 4);
}

#[test]
fn a_curve_that_misses_the_tank_limits_is_an_error() {
    for curve in [
        [[0.0, 0.0], [5.0, 9.0]],
        [[1.0, 0.0], [6.0, 9.0]],
        [[0.0, 9.0], [6.0, 1.0]],
    ] {
        for trap in [false, true] {
            assert!(matches!(
                one_step(2.0, 10.0, &curve, trap),
                Err(Error::InvalidInput { name: "curves", .. })
            ));
        }
    }
}

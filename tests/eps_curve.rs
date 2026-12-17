//! Variable-area tanks: the curve conversions and one step of the extended-period run.
use ricemath_fluid_network::eps_curve::{eps_run_curve_euler, eps_run_curve_trap};
use ricemath_fluid_network::tank::{curve_tank_level, curve_tank_volume};
use ricemath_fluid_network::{
    EpsBuffers, EpsModel, EpsResults, Error, FixedHead, Junction, Law, Options, Pipe, Tank,
};

const CURVE: [[f64; 2]; 4] = [[0.0, 0.0], [2.0, 10.0], [3.0, 30.0], [6.0, 45.0]];

fn close(got: f64, want: f64, rel: f64) {
    assert!((got - want).abs() <= rel * want.abs(), "{got} != {want}");
}

#[test]
fn curve_conversions_match_identities_and_refuse_bad_input() {
    // Sources: the cylinder identity V = A h (A = 7 m^2 here) and the inverse identity.
    let cylinder = [[0.0, 0.0], [6.0, 42.0]];
    for h in [0.0, 0.7, 2.0, 2.4, 3.0, 4.9, 6.0] {
        close(curve_tank_volume(&cylinder, h).unwrap(), 7.0 * h, 1e-9);
        let volume = curve_tank_volume(&CURVE, h).unwrap();
        close(curve_tank_level(&CURVE, volume).unwrap(), h, 1e-9);
    }
    let falling = [[0.0, 0.0], [2.0, 10.0], [3.0, 9.0]];
    assert!(curve_tank_volume(&CURVE, -0.1).is_err());
    assert!(curve_tank_volume(&CURVE, 6.1).is_err());
    assert!(curve_tank_volume(&falling, 1.0).is_err());
}

/// One step: reservoir, pipe, junction, pipe, tank. Returns the new level.
fn one_step(level: f64, dt: f64, curve: &[[f64; 2]], trap: bool) -> Result<f64, Error> {
    let junctions = [Junction {
        elevation: 0.0,
        demand: 0.0,
    }];
    let tanks = [Tank {
        elevation: 40.0,
        init_level: level,
        min_level: 0.0,
        max_level: 6.0,
        diameter: 3.0,
    }];
    let mut pipes = [Pipe {
        start: 1,
        end: 0,
        length: 400.0,
        diameter: 0.3,
        roughness: 120.0,
        minor_loss: 0.0,
        open: true,
    }; 2];
    (pipes[1].start, pipes[1].end) = (0, 2);
    let model = EpsModel {
        junctions: &junctions,
        reservoirs: &[FixedHead { head: 60.0 }],
        tanks: &tanks,
        pipes: &pipes,
        law: Law::HazenWilliams,
        pattern: &[1.0],
        pattern_step: dt,
        hydraulic_step: dt,
        steps: 1,
    };
    let mut options = Options::standard();
    options.tolerance = 1e-12;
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
    let run = [eps_run_curve_euler, eps_run_curve_trap][usize::from(trap)];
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
    for curve in [[[0.0, 0.0], [5.0, 9.0]], [[0.0, 9.0], [6.0, 1.0]]] {
        for trap in [false, true] {
            let result = one_step(2.0, 10.0, &curve, trap);
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "curves", .. })
            ));
        }
    }
}

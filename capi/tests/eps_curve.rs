//! Extended-period runs with tank volume curves through the C exports: the one-step reference
//! data of `tests/data/eps_curve.tsv`, read in place, at the tolerance of `tests/eps_curve.rs`.
use ricemath_fluid_network_capi as capi;

type Run = unsafe extern "C" fn(
    capi::RmEpsModel<f64>,
    capi::RmEpsCurves<f64>,
    capi::RmOptions<f64>,
    capi::RmEpsBuffers<f64>,
    capi::RmEpsResults<f64>,
    *mut capi::RmFluidnetworkErrorDetail,
) -> i32;

// The inputs of one_step in tests/eps_curve.rs (same network, same curve).
const CURVE: [f64; 8] = [0.0, 0.0, 2.0, 10.0, 3.0, 30.0, 6.0, 45.0];

fn slice<T>(v: &mut [T]) -> capi::RmSlice<T> {
    capi::RmSlice {
        data: v.as_mut_ptr(),
        len: v.len(),
    }
}

/// One step of the `tests/eps_curve.rs` network; returns the code and the new level.
fn one_step(run: Run, level: f64, dt: f64, counts: &mut [usize], curve: &mut [f64]) -> (i32, f64) {
    let mut junctions = [capi::RmJunction {
        elevation: 0.0,
        demand: 0.0,
    }];
    let mut reservoirs = [capi::RmFixedHead { head: 60.0 }];
    let mut tanks = [capi::RmTank {
        elevation: 40.0,
        init_level: level,
        min_level: 0.0,
        max_level: 6.0,
        diameter: 3.0,
    }];
    let pipe = capi::RmPipe {
        start: 1,
        end: 0,
        length: 400.0,
        diameter: 0.3,
        roughness: 120.0,
        minor_loss: 0.0,
        open: 1,
    };
    let mut pipes = [
        pipe,
        capi::RmPipe {
            start: 0,
            end: 2,
            ..pipe
        },
    ];
    let mut pattern = [1.0];
    let model = capi::RmEpsModel {
        junctions: slice(&mut junctions),
        reservoirs: slice(&mut reservoirs),
        tanks: slice(&mut tanks),
        pipes: slice(&mut pipes),
        law: capi::RmLaw {
            kind: 0,
            viscosity: 0.0,
        },
        pattern: slice(&mut pattern),
        pattern_step: dt,
        hydraulic_step: dt,
        steps: 1,
    };
    let curves = capi::RmEpsCurves {
        counts: slice(counts),
        values: slice(curve),
    };
    let options = capi::RmOptions {
        tolerance: 1e-12,
        max_iterations: 100,
    };
    let (mut work, mut scratch) = ([0.0; 64], vec![0_u8; 8192]);
    let (mut heads, mut flows, mut levels) = ([0.0; 1], [0.0; 2], [0.0; 2]);
    let buffers = capi::RmEpsBuffers {
        work: slice(&mut work),
        scratch: slice(&mut scratch),
    };
    let results = capi::RmEpsResults {
        heads: slice(&mut heads),
        flows: slice(&mut flows),
        levels: slice(&mut levels),
    };
    let mut detail = capi::RmFluidnetworkErrorDetail::default();
    // SAFETY: every pointer is valid, aligned and disjoint for its length.
    let code = unsafe { run(model, curves, options, buffers, results, &raw mut detail) };
    (code, levels[1])
}

#[test]
fn both_runs_match_the_reference_data() {
    let data = include_str!("../../tests/data/eps_curve.tsv");
    let mut rows = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let v: Vec<f64> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        let runs: [(Run, f64); 2] = [
            (capi::rm_fluidnetwork_eps_run_curve_euler, v[2]),
            (capi::rm_fluidnetwork_eps_run_curve_trap, v[3]),
        ];
        for (run, want) in runs {
            let (code, got) = one_step(run, v[0], v[1], &mut [4], &mut CURVE.clone());
            assert_eq!(code, 0);
            assert!((got - want).abs() <= 1e-8 * want.abs(), "{got} != {want}");
        }
        rows += 1;
    }
    assert_eq!(rows, 4);
}

#[test]
fn a_bad_curve_or_count_gives_an_error_code_and_no_result() {
    let runs: [Run; 2] = [
        capi::rm_fluidnetwork_eps_run_curve_euler,
        capi::rm_fluidnetwork_eps_run_curve_trap,
    ];
    for run in runs {
        let mut short = [0.0, 0.0, 5.0, 9.0];
        let (code, level) = one_step(run, 2.0, 10.0, &mut [2], &mut short);
        assert_eq!((code & 255, level), (1, 0.0));
        let (code, _) = one_step(run, 2.0, 10.0, &mut [9], &mut CURVE.clone());
        assert_eq!(code & 255, 1);
        let (code, _) = one_step(run, 2.0, 10.0, &mut [4, 4], &mut CURVE.clone());
        assert_eq!(code & 255, 1);
    }
}

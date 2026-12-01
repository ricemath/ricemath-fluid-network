//! Replay, mass balance and input tests of the extended-period run.
mod common;

use ricemath_fluid_network::eps::{EpsBuffers, EpsModel, EpsResults, eps_run};
use ricemath_fluid_network::gga::gga_solve;
use ricemath_fluid_network::law::{Law, pipe_loss};
use ricemath_fluid_network::{Error, FixedHead, Float, Junction, Network, Options, Tank, work_len};

fn model<T: Float>(d: &common::EpsData<T>) -> EpsModel<'_, T> {
    EpsModel {
        junctions: &d.junctions,
        reservoirs: &d.reservoirs,
        tanks: &d.tanks,
        pipes: &d.pipes,
        law: Law::HazenWilliams,
        pattern: &d.pattern,
        pattern_step: d.pattern_step,
        hydraulic_step: d.hydraulic_step,
        steps: d.steps,
    }
}

/// The lengths of `work`, `junctions`, `fixed`, `heads`, `flows`, `levels`.
fn lengths<T: Float>(m: &EpsModel<'_, T>) -> [usize; 6] {
    let (nj, nt, np) = (m.junctions.len(), m.tanks.len(), m.pipes.len());
    let fixed = m.reservoirs.len() + nt;
    let (heads, flows) = (m.steps * nj, m.steps * np);
    [
        work_len(nj, np),
        nj,
        fixed,
        heads,
        flows,
        (m.steps + 1) * nt,
    ]
}

type Out<T> = [Vec<T>; 3];

/// Runs the model with slices of the lengths `n`: `[heads, flows, levels]`.
fn run_with<T: Float>(
    m: &EpsModel<'_, T>,
    options: &Options<T>,
    n: [usize; 6],
) -> Result<Out<T>, Error> {
    let junction = Junction {
        elevation: T::ZERO,
        demand: T::ZERO,
    };
    let mut work = vec![T::ZERO; n[0]];
    let mut junctions = vec![junction; n[1]];
    let mut fixed = vec![FixedHead { head: T::ZERO }; n[2]];
    let [mut heads, mut flows, mut levels] = [n[3], n[4], n[5]].map(|len| vec![T::ZERO; len]);
    let buffers = EpsBuffers {
        work: &mut work,
        junctions: &mut junctions,
        fixed: &mut fixed,
    };
    let results = EpsResults {
        heads: &mut heads,
        flows: &mut flows,
        levels: &mut levels,
    };
    eps_run(m, options, buffers, results)?;
    Ok([heads, flows, levels])
}

fn all<T: Float>(m: &EpsModel<'_, T>) -> Result<Out<T>, Error> {
    run_with(m, &Options::standard(), lengths(m))
}

fn run<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::eps(a);
    let [heads, flows, levels] = all(&model(&d))?;
    Ok(d.pick(&heads, &flows, &levels))
}

fn fixtures() -> Vec<common::EpsData<f64>> {
    let rows = common::rows::<f64>().into_iter();
    rows.filter(|r| r.function == "eps_run" && r.error.is_none())
        .map(|r| common::eps(&r.args))
        .collect()
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn replays_f64() {
    assert_eq!(
        common::replay::<f64, _>("eps_run", run).counts(),
        (96, 2, 0)
    );
}

#[test]
fn replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("eps_run", run).counts(),
        (96, 2, 0)
    );
}

#[test]
fn tank_volumes_balance_and_levels_stay_in_limits() {
    let mut balanced = 0;
    for d in fixtures() {
        let [_, flows, levels] = all(&model(&d)).unwrap();
        let (nt, np) = (d.tanks.len(), d.pipes.len());
        let first = d.junctions.len() + d.reservoirs.len();
        for (i, t) in d.tanks.iter().enumerate() {
            for s in 0..=d.steps {
                let level = levels[s * nt + i];
                assert!(level >= t.min_level && level <= t.max_level, "{level}");
            }
            for s in 0..d.steps {
                let (old, new) = (levels[s * nt + i], levels[(s + 1) * nt + i]);
                if new <= t.min_level || new >= t.max_level {
                    continue;
                }
                let mut inflow = 0.0;
                for (p, q) in d.pipes.iter().zip(&flows[s * np..(s + 1) * np]) {
                    if p.end == first + i {
                        inflow += q;
                    }
                    if p.start == first + i {
                        inflow -= q;
                    }
                }
                let volume = core::f64::consts::PI * t.diameter * t.diameter / 4.0 * (new - old);
                let want = inflow * d.hydraulic_step;
                assert!(
                    (volume - want).abs() <= 1e-9 * want.abs(),
                    "{volume} {want}"
                );
                balanced += 1;
            }
        }
    }
    assert!(balanced > 0);
}

#[test]
fn step_zero_is_one_gradient_solve() {
    for d in fixtures() {
        let [heads, flows, _] = all(&model(&d)).unwrap();
        // The factor at time 0 is the first of the pattern.
        let junctions: Vec<_> = d
            .junctions
            .iter()
            .map(|j| Junction {
                demand: j.demand * d.pattern[0],
                ..*j
            })
            .collect();
        let mut fixed = d.reservoirs.clone();
        fixed.extend(d.tanks.iter().map(|t| FixedHead {
            head: t.elevation + t.init_level,
        }));
        let net = Network {
            junctions: &junctions,
            fixed: &fixed,
            pipes: &d.pipes,
        };
        let mut work = vec![0.0; work_len(junctions.len(), d.pipes.len())];
        let (mut h, mut q) = (vec![0.0; junctions.len()], vec![0.0; d.pipes.len()]);
        let law = |k: usize, x| pipe_loss(Law::HazenWilliams, &d.pipes[k], x);
        gga_solve(&net, law, &Options::standard(), &mut work, &mut h, &mut q).unwrap();
        assert_eq!(bits(&heads[..h.len()]), bits(&h));
        assert_eq!(bits(&flows[..q.len()]), bits(&q));
    }
}

/// A first fixture network with its tanks turned into reservoirs and a pattern of ones.
fn steady() -> common::EpsData<f64> {
    let mut d = fixtures().swap_remove(0);
    let heads = d.tanks.drain(..).map(|t| FixedHead {
        head: t.elevation + t.init_level,
    });
    d.reservoirs.extend(heads);
    d.pattern = vec![1.0; 3];
    d.steps = 4;
    d
}

#[test]
fn constant_pattern_without_tanks_repeats_each_step() {
    let d = steady();
    let [heads, flows, levels] = all(&model(&d)).unwrap();
    assert_eq!(levels.len(), 0);
    for (values, n) in [(heads, d.junctions.len()), (flows, d.pipes.len())] {
        for step in values.chunks_exact(n) {
            assert_eq!(bits(step), bits(&values[..n]));
        }
    }
}

fn name<T>(r: &Result<T, Error>) -> &'static str {
    match *r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

#[test]
fn wrong_slice_lengths_are_named() {
    let d = fixtures().swap_remove(0);
    let m = model(&d);
    let good = lengths(&m);
    let o = Options::standard();
    let names = ["work", "junctions", "fixed", "heads", "flows", "levels"];
    for (i, want) in names.into_iter().enumerate() {
        let mut short = good;
        short[i] -= 1;
        assert_eq!(name(&run_with(&m, &o, short)), want);
        if i > 0 {
            let mut long = good;
            long[i] += 1;
            assert_eq!(name(&run_with(&m, &o, long)), want);
        }
    }
}

#[test]
fn inputs_are_checked_in_order() {
    let d = fixtures().swap_remove(0);
    let good = model(&d);
    let none = [0; 6];
    let o = Options::standard();
    let bad_options = Options {
        max_iterations: 0,
        ..o
    };
    // Each stage keeps the faults of the later stages, so the order is visible.
    let mut m = EpsModel { steps: 0, ..good };
    assert_eq!(name(&run_with(&m, &bad_options, none)), "steps");
    m.pattern_step = 0.0;
    assert_eq!(name(&run_with(&m, &o, none)), "pattern_step");
    m.hydraulic_step = f64::INFINITY;
    assert_eq!(name(&run_with(&m, &o, none)), "hydraulic_step");
    for pattern in [&[][..], &[1.0, -1.0][..], &[f64::NAN][..]] {
        m.pattern = pattern;
        assert_eq!(name(&run_with(&m, &o, none)), "pattern");
    }
    m.pipes = &[];
    assert_eq!(name(&run_with(&m, &o, none)), "pipes");
    m.reservoirs = &[];
    m.tanks = &[];
    assert_eq!(name(&run_with(&m, &o, none)), "fixed");
    let junctions = [Junction {
        elevation: 0.0,
        demand: f64::NAN,
    }];
    m.junctions = &junctions;
    assert_eq!(name(&run_with(&m, &o, none)), "junctions");
    let tanks = [Tank {
        diameter: 0.0,
        ..d.tanks[0]
    }];
    m.tanks = &tanks;
    assert_eq!(name(&run_with(&m, &o, none)), "tanks");
    assert_eq!(name(&run_with(&good, &bad_options, none)), "options");
}

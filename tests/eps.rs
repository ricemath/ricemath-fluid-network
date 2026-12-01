//! Replay, mass balance and input tests of the extended-period run.
mod common;

use ricemath_fluid_network::eps::{EpsBuffers, EpsModel, EpsResults, eps_run};
use ricemath_fluid_network::gga::gga_solve;
use ricemath_fluid_network::law::{Law, pipe_loss};
use ricemath_fluid_network::{Error, FixedHead, Float, Junction, Network, Options, work_len};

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
    let (s, fixed) = (m.steps, m.reservoirs.len() + nt);
    [work_len(nj, np), nj, fixed, s * nj, s * np, (s + 1) * nt]
}

/// Runs the model with slices of the lengths `n`: `[heads, flows, levels]`.
fn run_with<T: Float>(m: &EpsModel<'_, T>, n: [usize; 6]) -> Result<[Vec<T>; 3], Error> {
    let zero = T::ZERO;
    let junction = Junction {
        elevation: zero,
        demand: zero,
    };
    let [mut work, mut heads, mut flows, mut levels] =
        [n[0], n[3], n[4], n[5]].map(|len| vec![zero; len]);
    let (mut junctions, mut fixed) = (vec![junction; n[1]], vec![FixedHead { head: zero }; n[2]]);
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
    eps_run(m, &Options::standard(), buffers, results)?;
    Ok([heads, flows, levels])
}

fn run<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::eps(a);
    let [heads, flows, levels] = run_with(&model(&d), lengths(&model(&d)))?;
    Ok(d.pick(&heads, &flows, &levels))
}

/// The valid fixture models with their f64 results.
fn solved() -> Vec<(common::EpsData<f64>, [Vec<f64>; 3])> {
    let rows = common::rows::<f64>().into_iter();
    rows.filter(|r| r.function == "eps_run" && r.error.is_none())
        .map(|r| common::eps(&r.args))
        .map(|d| {
            let out = run_with(&model(&d), lengths(&model(&d))).unwrap();
            (d, out)
        })
        .collect()
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn replays_both_types() {
    let counts = common::replay::<f64, _>("eps_run", run).counts();
    assert_eq!(counts, (96, 2, 0));
    let counts = common::replay::<f32, _>("eps_run", run).counts();
    assert_eq!(counts, (96, 2, 0));
}

#[test]
fn tank_volumes_balance_and_levels_stay_in_limits() {
    let mut balanced = 0;
    for (d, [_, flows, levels]) in solved() {
        let (nt, np) = (d.tanks.len(), d.pipes.len());
        for (i, t) in d.tanks.iter().enumerate() {
            let node = d.junctions.len() + d.reservoirs.len() + i;
            let history: Vec<f64> = levels.iter().skip(i).step_by(nt).copied().collect();
            assert!((history.iter()).all(|&l| l >= t.min_level && l <= t.max_level));
            for (pair, q) in history.windows(2).zip(flows.chunks_exact(np)) {
                if pair[1] <= t.min_level || pair[1] >= t.max_level {
                    continue;
                }
                let inflow: f64 = (d.pipes.iter().zip(q))
                    .map(|(p, q)| {
                        q * f64::from(i8::from(p.end == node) - i8::from(p.start == node))
                    })
                    .sum();
                let area = core::f64::consts::PI * t.diameter * t.diameter / 4.0;
                let (got, want) = (area * (pair[1] - pair[0]), inflow * d.hydraulic_step);
                assert!((got - want).abs() <= 1e-9 * want.abs(), "{got} {want}");
                balanced += 1;
            }
        }
    }
    assert!(balanced > 0);
}

#[test]
fn step_zero_is_one_gradient_solve() {
    for (d, [heads, flows, _]) in solved() {
        // The factor at time 0 is the first of the pattern.
        let mut junctions = d.junctions.clone();
        junctions.iter_mut().for_each(|j| j.demand *= d.pattern[0]);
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

#[test]
fn constant_pattern_without_tanks_repeats_each_step() {
    let (mut d, _) = solved().swap_remove(0);
    let heads = d.tanks.drain(..).map(|t| FixedHead {
        head: t.elevation + t.init_level,
    });
    d.reservoirs.extend(heads);
    d.pattern = vec![1.0; 3];
    d.steps = 4;
    let [heads, flows, _] = run_with(&model(&d), lengths(&model(&d))).unwrap();
    for (values, n) in [(heads, d.junctions.len()), (flows, d.pipes.len())] {
        for step in values.chunks_exact(n) {
            assert_eq!(bits(step), bits(&values[..n]));
        }
    }
}

#[test]
fn wrong_slices_and_inputs_are_named() {
    let (d, _) = solved().swap_remove(0);
    let good = model(&d);
    let check = |m: &EpsModel<'_, f64>, n, want| {
        let got = run_with(m, n);
        assert!(
            matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
            "{want}: {got:?}"
        );
    };
    let names = ["work", "junctions", "fixed", "heads", "flows", "levels"];
    for (i, want) in names.into_iter().enumerate() {
        let mut short = lengths(&good);
        short[i] -= 1;
        check(&good, short, want);
    }
    // Each stage keeps the faults of the later stages, so the order is visible.
    let mut m = EpsModel { steps: 0, ..good };
    check(&m, [0; 6], "steps");
    m.pattern_step = 0.0;
    check(&m, [0; 6], "pattern_step");
    m.hydraulic_step = f64::INFINITY;
    check(&m, [0; 6], "hydraulic_step");
    m.pattern = &[1.0, -1.0];
    check(&m, [0; 6], "pattern");
    m.pipes = &[];
    check(&m, [0; 6], "pipes");
    (m.reservoirs, m.tanks) = (&[], &[]);
    check(&m, [0; 6], "fixed");
}

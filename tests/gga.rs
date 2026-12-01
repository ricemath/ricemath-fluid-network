//! Replay and conservation tests of the global gradient solver.
mod common;

use ricemath_fluid_network::gga::gga_solve;
use ricemath_fluid_network::headloss::hazen_williams_loss;
use ricemath_fluid_network::model::GRAVITY;
use ricemath_fluid_network::{Error, FixedHead, Float, Junction, Network, Options, Pipe, work_len};

fn loss<T: Float>(p: &Pipe<T>, q: T) -> Result<[T; 2], Error> {
    let [mut h, mut g] = hazen_williams_loss(q, p.length, p.diameter, p.roughness)?;
    if p.minor_loss > T::ZERO {
        let a = T::PI * p.diameter * p.diameter / T::from_f64(4.0);
        let v = q / a;
        h = h + p.minor_loss * (v * v.abs()) / (T::TWO * T::from_f64(GRAVITY));
        g = g + p.minor_loss * v.abs() / (T::from_f64(GRAVITY) * a);
    }
    Ok([h, g])
}

fn solve<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::network(a);
    let net = d.network();
    let (nj, np) = (d.junctions.len(), d.pipes.len());
    let mut w = vec![T::ZERO; work_len(nj, np)];
    let (mut h, mut q) = (vec![T::ZERO; nj], vec![T::ZERO; np]);
    gga_solve(
        &net,
        |k, x| loss(&d.pipes[k], x),
        &Options::standard(),
        &mut w,
        &mut h,
        &mut q,
    )
    .map(|_| d.pick(&h, &q))
}

#[test]
fn replays_f64() {
    assert_eq!(
        common::replay::<f64, _>("gga_solve", solve).counts(),
        (59, 4, 26)
    );
}

#[test]
fn replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("gga_solve", solve).counts(),
        (59, 4, 12)
    );
}

#[test]
fn fixture_networks_conserve_flow_and_head() {
    for row in common::rows::<f64>()
        .into_iter()
        .filter(|r| r.function == "gga_solve" && r.error.is_none())
    {
        let d = common::network(&row.args);
        let net = d.network();
        let (mut h, mut q) = (vec![0.0; d.junctions.len()], vec![0.0; d.pipes.len()]);
        let mut w = vec![0.0; work_len(h.len(), q.len())];
        gga_solve(
            &net,
            |k, x| loss(&d.pipes[k], x),
            &Options::standard(),
            &mut w,
            &mut h,
            &mut q,
        )
        .unwrap();
        let qscale = q.iter().fold(f64::MIN_POSITIVE, |m, v| m.max(v.abs()));
        let hscale = h
            .iter()
            .copied()
            .chain(d.fixed.iter().map(|f| f.head))
            .fold(f64::MIN_POSITIVE, |m, v| m.max(v.abs()));
        for (j, node) in d.junctions.iter().enumerate() {
            let mut balance = -node.demand;
            for (p, flow) in d.pipes.iter().zip(&q) {
                if p.end == j {
                    balance += flow;
                }
                if p.start == j {
                    balance -= flow;
                }
            }
            assert!(balance.abs() <= 1e-9 * qscale, "{balance}: {}", row.group);
        }
        let head = |n: usize| {
            if n < h.len() {
                h[n]
            } else {
                d.fixed[n - h.len()].head
            }
        };
        for (p, flow) in d.pipes.iter().zip(&q) {
            if p.open {
                assert!(
                    (loss(p, *flow).unwrap()[0] - (head(p.start) - head(p.end))).abs()
                        <= 1e-9 * hscale,
                    "{}",
                    row.group
                );
            } else {
                assert_eq!(flow.to_bits(), 0.0_f64.to_bits());
            }
        }
    }
}

fn pipe(start: usize, end: usize) -> Pipe<f64> {
    Pipe {
        start,
        end,
        length: 80.0,
        diameter: 0.25,
        roughness: 115.0,
        minor_loss: 0.0,
        open: true,
    }
}

#[test]
fn tree_flows_within_eight_ulps() {
    let j = [Junction {
        elevation: 0.0,
        demand: 0.01,
    }; 3];
    let f = [FixedHead { head: 0.0 }];
    let p = [pipe(3, 0), pipe(0, 1), pipe(1, 2)];
    let net = Network {
        junctions: &j,
        fixed: &f,
        pipes: &p,
    };
    let (mut w, mut h, mut q) = ([0.0_f64; 18], [0.0; 3], [0.0; 3]);
    let stats = gga_solve(
        &net,
        |k, x| loss(&p[k], x),
        &Options::standard(),
        &mut w,
        &mut h,
        &mut q,
    )
    .unwrap();
    assert!(stats.iterations >= 2 && stats.change <= Options::<f64>::standard().tolerance);
    for (got, want) in q.into_iter().zip([0.03_f64, 0.02, 0.01]) {
        assert!(
            got.to_bits().abs_diff(want.to_bits()) <= 8,
            "{got} versus {want}"
        );
    }
}

#[test]
fn errors_and_slice_names() {
    let j = [Junction {
        elevation: 0.0,
        demand: 0.01,
    }];
    let f = [FixedHead { head: 0.0 }];
    let p = [pipe(1, 0)];
    let net = Network {
        junctions: &j,
        fixed: &f,
        pipes: &p,
    };
    let (mut w, mut h, mut q) = ([0.0; 4], [0.0; 1], [0.0; 1]);
    let opts = Options::standard();
    for (nw, nh, nq, name) in [
        (3, 1, 1, "work"),
        (4, 0, 1, "heads"),
        (4, 1, 0, "flows"),
        (4, 2, 1, "heads"),
        (4, 1, 2, "flows"),
    ] {
        let (mut hh, mut qq) = (vec![0.0; nh], vec![0.0; nq]);
        assert!(
            matches!(gga_solve(&net, |k, x| loss(&p[k], x), &opts, &mut w[..nw], &mut hh, &mut qq), Err(Error::InvalidInput { name: n, .. }) if n == name)
        );
    }
    let once = Options {
        max_iterations: 1,
        ..opts
    };
    let result = gga_solve(&net, |k, x| loss(&p[k], x), &once, &mut w, &mut h, &mut q);
    assert_eq!(result, Err(Error::NoConvergence { iterations: 1 }));
    let result = gga_solve(
        &net,
        |_, _| Ok([f64::INFINITY, 1.0]),
        &opts,
        &mut w,
        &mut h,
        &mut q,
    );
    assert!(matches!(result, Err(Error::NoValue { .. })));
    let error = Error::Parse {
        line: 7,
        reason: "test closure",
    };
    assert_eq!(
        gga_solve(&net, |_, _| Err(error), &opts, &mut w, &mut h, &mut q),
        Err(error)
    );
    let closed = [Pipe {
        open: false,
        ..p[0]
    }];
    let island = Network {
        pipes: &closed,
        ..net
    };
    let result = gga_solve(&island, |_, _| Err(error), &opts, &mut w, &mut h, &mut q);
    assert_eq!(result, Err(Error::Singular { junction: 0 }));
}

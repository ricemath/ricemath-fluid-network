//! Replay and property tests for the network pipe loss law.
mod common;

use ricemath_fluid_network::darcy::darcy_weisbach_loss;
use ricemath_fluid_network::headloss::hazen_williams_loss;
use ricemath_fluid_network::law::{Law, pipe_loss};
use ricemath_fluid_network::manning::manning_loss;
use ricemath_fluid_network::minor::minor_loss;
use ricemath_fluid_network::{Error, Float, Pipe};

fn loss<T: Float>(a: &[T]) -> Result<T, Error> {
    let law = match common::int(a[1]) {
        0 => Law::HazenWilliams,
        1 => Law::DarcyWeisbach { viscosity: a[2] },
        _ => Law::ChezyManning,
    };
    pipe_loss(law, &common::loss_pipe(&a[4..8]), a[3]).map(|v| common::at(v, a[0]))
}

#[test]
fn pipe_loss_replays_f64() {
    assert_eq!(
        common::replay::<f64, _>("pipe_loss", loss).counts(),
        (63, 3, 0)
    );
}

#[test]
fn pipe_loss_replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("pipe_loss", loss).counts(),
        (63, 3, 0)
    );
}

fn cases() -> [(Law<f64>, Pipe<f64>); 3] {
    let pipe = Pipe {
        start: 0,
        end: 1,
        length: 80.0,
        diameter: 0.2,
        roughness: 110.0,
        minor_loss: 0.0,
        open: true,
    };
    [
        (Law::HazenWilliams, pipe),
        (
            Law::DarcyWeisbach { viscosity: 1e-6 },
            Pipe {
                roughness: 1e-4,
                ..pipe
            },
        ),
        (
            Law::ChezyManning,
            Pipe {
                roughness: 0.012,
                ..pipe
            },
        ),
    ]
}

fn major(law: Law<f64>, p: &Pipe<f64>, q: f64) -> [f64; 2] {
    match law {
        Law::HazenWilliams => hazen_williams_loss(q, p.length, p.diameter, p.roughness),
        Law::DarcyWeisbach { viscosity } => {
            darcy_weisbach_loss(q, p.length, p.diameter, p.roughness, viscosity)
        }
        Law::ChezyManning => manning_loss(q, p.length, p.diameter, p.roughness),
        _ => panic!("unexpected law"),
    }
    .unwrap()
}

/// Given each law and K = 0, dispatch preserves both outputs bit for bit.
#[test]
fn zero_minor_loss_is_the_major_law() {
    for (law, p) in cases() {
        for q in [-0.3, -1e-7, -0.0, 0.0, 1e-7, 0.3] {
            let want = major(law, &p, q);
            let got = pipe_loss(law, &p, q).unwrap();
            assert_eq!(got.map(f64::to_bits), want.map(f64::to_bits));
        }
    }
}

/// Given each law and K > 0, dispatch adds each pair of components in order.
#[test]
fn positive_minor_loss_is_the_sum_of_parts() {
    for (law, p) in cases() {
        for k in [0.25, 3.0] {
            let p = Pipe { minor_loss: k, ..p };
            for q in [-0.3, -1e-7, 0.0, 1e-7, 0.3] {
                let [h, g] = major(law, &p, q);
                let [hm, gm] = minor_loss(q, p.diameter, k).unwrap();
                let got = pipe_loss(law, &p, q).unwrap();
                assert_eq!(
                    got.map(f64::to_bits),
                    [(h + hm).to_bits(), (g + gm).to_bits()]
                );
            }
        }
    }
}

/// Given either minor-loss branch, reversing flow negates loss and preserves slope.
#[test]
fn loss_is_odd_and_slope_is_even() {
    for (law, p) in cases() {
        for k in [0.0, 2.0] {
            let p = Pipe { minor_loss: k, ..p };
            for q in [1e-7, 1e-4, 0.03, 12.0] {
                let [h, g] = pipe_loss(law, &p, q).unwrap();
                let [hn, gn] = pipe_loss(law, &p, -q).unwrap();
                assert_eq!([hn.to_bits(), gn.to_bits()], [(-h).to_bits(), g.to_bits()]);
            }
        }
    }
}

fn name(result: Result<[f64; 2], Error>) -> &'static str {
    match result {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => panic!("expected invalid input, got {result:?}"),
    }
}

/// Given multiple bad inputs, validation reports law, then pipe, then q.
#[test]
fn invalid_inputs_and_check_order() {
    let p = cases()[0].1;
    let bad_pipe = Pipe { length: 0.0, ..p };
    for viscosity in [0.0, -1e-6, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            name(pipe_loss(
                Law::DarcyWeisbach { viscosity },
                &bad_pipe,
                f64::NAN
            )),
            "law"
        );
    }
    for (law, p) in cases() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for bad_pipe in [
                Pipe { length: bad, ..p },
                Pipe { diameter: bad, ..p },
                Pipe {
                    roughness: bad,
                    ..p
                },
            ] {
                assert_eq!(name(pipe_loss(law, &bad_pipe, f64::NAN)), "pipe");
            }
        }
        for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                name(pipe_loss(
                    law,
                    &Pipe {
                        minor_loss: bad,
                        ..p
                    },
                    f64::NAN
                )),
                "pipe"
            );
        }
        for q in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(name(pipe_loss(law, &p, q)), "q");
        }
        assert!(matches!(
            pipe_loss(law, &p, f64::MAX),
            Err(Error::NoValue { .. })
        ));
    }
}

/// Given changed topology or open status, a single-pipe loss stays the same.
#[test]
fn topology_and_status_are_not_read() {
    for (law, p) in cases() {
        let other = Pipe {
            start: usize::MAX,
            end: usize::MAX,
            open: false,
            ..p
        };
        assert_eq!(
            pipe_loss(law, &p, 0.03).unwrap().map(f64::to_bits),
            pipe_loss(law, &other, 0.03).unwrap().map(f64::to_bits)
        );
    }
}

/// Given finite major and minor components, an overflowing sum gives `NoValue`.
#[test]
fn overflowing_sum_has_no_value() {
    let p = Pipe {
        length: 1.0,
        diameter: 4.0,
        roughness: 1.0,
        minor_loss: 1.0,
        ..cases()[0].1
    };
    let q = 4.0 * core::f64::consts::PI * (f64::MAX * 0.99).sqrt();
    let [h, _] = major(Law::ChezyManning, &p, q);
    let [hm, _] = minor_loss(q, p.diameter, p.minor_loss).unwrap();
    assert!(h.is_finite() && hm.is_finite() && !(h + hm).is_finite());
    assert!(matches!(
        pipe_loss(Law::ChezyManning, &p, q),
        Err(Error::NoValue { .. })
    ));
}

//! Tests that kill the mutants of `inp.rs`, `law.rs` and `model.rs` that the other tests miss.
use ricemath_fluid_network::headloss::hazen_williams_loss;
use ricemath_fluid_network::inp::{InpTables, inp_read};
use ricemath_fluid_network::law::{Law, pipe_loss};
use ricemath_fluid_network::{Error, FixedHead, Float, Junction, Network, Pipe};

fn read_one_junction<T: Float>(elevation: &str) -> Result<T, Error> {
    let text = format!("[JUNCTIONS]\nJ {elevation}\n");
    let mut ids = [""];
    let mut junctions = [Junction {
        elevation: T::ZERO,
        demand: T::ZERO,
    }];
    let mut tables = InpTables {
        junction_ids: &mut ids,
        junctions: &mut junctions,
        reservoir_ids: &mut [],
        reservoirs: &mut [],
        tank_ids: &mut [],
        tanks: &mut [],
        pipe_ids: &mut [],
        pipes: &mut [],
    };
    inp_read(&text, &mut tables)?;
    Ok(junctions[0].elevation)
}

// A number that is finite as f64 but rounds to infinity in f32 is a parse error (f32 range
// ends below 1e39); the same text is fine for f64.
#[test]
fn number_rejects_value_that_overflows_the_target_type() {
    assert!(matches!(
        read_one_junction::<f32>("1e39"),
        Err(Error::Parse { line: 2, .. })
    ));
    assert_eq!(read_one_junction::<f64>("1e39").unwrap(), 1e39);
    assert_eq!(read_one_junction::<f32>("1e30").unwrap(), 1e30_f32);
}

fn pipe(minor_loss: f64) -> Pipe<f64> {
    Pipe {
        start: 0,
        end: 1,
        length: 80.0,
        diameter: 0.2,
        roughness: 120.0,
        minor_loss,
        open: true,
    }
}

// With minor_loss exactly 0 the result is the bits of the pipe law alone; above 0 it is not.
#[test]
fn pipe_loss_minor_loss_boundary() {
    for q in [0.0, 0.03, -0.03] {
        let p = pipe(0.0);
        let want = hazen_williams_loss(q, p.length, p.diameter, p.roughness).unwrap();
        let got = pipe_loss(Law::HazenWilliams, &p, q).unwrap();
        assert_eq!(got.map(f64::to_bits), want.map(f64::to_bits));
    }
    let with = pipe_loss(Law::HazenWilliams, &pipe(1e-9), 0.03).unwrap();
    let without = pipe_loss(Law::HazenWilliams, &pipe(0.0), 0.03).unwrap();
    assert_ne!(with[0].to_bits(), without[0].to_bits());
}

fn check_pipe(start: usize, end: usize) -> Result<(), Error> {
    let junctions = [Junction {
        elevation: 0.0,
        demand: 0.0,
    }];
    let fixed = [FixedHead { head: 10.0 }];
    let pipes = [Pipe {
        start,
        end,
        ..pipe(0.0)
    }];
    Network {
        junctions: &junctions,
        fixed: &fixed,
        pipes: &pipes,
    }
    .check()
}

// Two nodes (0 and 1): a node number equal to the node count is out of range.
#[test]
fn network_check_node_index_equal_to_count() {
    assert!(check_pipe(0, 1).is_ok());
    assert!(check_pipe(1, 0).is_ok());
    for (start, end) in [(0, 2), (2, 0), (1, 2), (2, 1)] {
        assert!(matches!(
            check_pipe(start, end),
            Err(Error::InvalidInput { name: "pipes", .. })
        ));
    }
}

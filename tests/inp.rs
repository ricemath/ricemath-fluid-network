//! INP fixture replays and round-trip, sizing, error-order and unit checks.
mod common;
use ricemath_fluid_network::inp::{
    FlowUnits, HeadlossFormula, InpTables, flow_unit_factor, inp_counts, inp_read,
};
use ricemath_fluid_network::{Error, FixedHead, Float, Junction, Pipe, Tank};
const UNITS: [FlowUnits; 10] = [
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
fn n<T: Float>(c: usize) -> T {
    T::from_f64(f64::from(u32::try_from(c).unwrap()))
}
fn tables<'a, T: Float, R>(
    text: &'a str,
    run: impl FnOnce(&mut InpTables<'_, 'a, T>) -> Result<R, Error>,
) -> Result<R, Error> {
    let c = inp_counts(text)?;
    let mut ji = vec![""; c.junctions];
    let mut ri = vec![""; c.reservoirs];
    let mut ti = vec![""; c.tanks];
    let mut pi = vec![""; c.pipes];
    let mut j = vec![
        Junction {
            elevation: T::ZERO,
            demand: T::ZERO
        };
        c.junctions
    ];
    let mut r = vec![FixedHead { head: T::ZERO }; c.reservoirs];
    let mut t = vec![
        Tank {
            elevation: T::ZERO,
            init_level: T::ZERO,
            min_level: T::ZERO,
            max_level: T::ZERO,
            diameter: T::ZERO
        };
        c.tanks
    ];
    let mut p = vec![
        Pipe {
            start: 0,
            end: 0,
            length: T::ZERO,
            diameter: T::ZERO,
            roughness: T::ZERO,
            minor_loss: T::ZERO,
            open: false
        };
        c.pipes
    ];
    run(&mut InpTables {
        junction_ids: &mut ji,
        junctions: &mut j,
        reservoir_ids: &mut ri,
        reservoirs: &mut r,
        tank_ids: &mut ti,
        tanks: &mut t,
        pipe_ids: &mut pi,
        pipes: &mut p,
    })
}
fn pick<T: Float>(text: &str, kind: usize, i: usize) -> Result<T, Error> {
    tables(text, |t| {
        let o = inp_read(text, t)?;
        Ok(match kind {
            0 => t.junctions[i].elevation,
            1 => t.junctions[i].demand,
            2 => t.reservoirs[i].head,
            3 => t.tanks[i].elevation,
            4 => t.tanks[i].init_level,
            5 => t.tanks[i].min_level,
            6 => t.tanks[i].max_level,
            7 => t.tanks[i].diameter,
            8 => n(t.pipes[i].start),
            9 => n(t.pipes[i].end),
            10 => t.pipes[i].length,
            11 => t.pipes[i].diameter,
            12 => t.pipes[i].roughness,
            13 => t.pipes[i].minor_loss,
            14 => n(usize::from(t.pipes[i].open)),
            15 => n(UNITS.iter().position(|u| *u == o.units).unwrap()),
            _ => n([
                HeadlossFormula::HazenWilliams,
                HeadlossFormula::DarcyWeisbach,
                HeadlossFormula::ChezyManning,
            ]
            .iter()
            .position(|h| *h == o.headloss)
            .unwrap()),
        })
    })
}
fn replays<T: Float>() {
    assert_eq!(
        common::replay::<T, _>("inp_counts", |a| {
            inp_counts(&common::inp_text(a[0]))
                .map(|c| n([c.junctions, c.reservoirs, c.tanks, c.pipes][common::int(a[1])]))
        })
        .counts(),
        (29, 1, 0)
    );
    assert_eq!(
        common::replay::<T, _>("inp_read", |a| pick(
            &common::inp_text(a[0]),
            common::int(a[1]),
            common::int(a[2])
        ))
        .counts(),
        (60, 6, 0)
    );
    assert_eq!(
        common::replay::<T, _>("flow_unit_factor", |a| UNITS
            .get(common::int(a[0]))
            .map(|u| flow_unit_factor::<T>(*u))
            .ok_or(Error::InvalidInput {
                name: "code",
                reason: "test"
            }))
        .counts(),
        (11, 1, 0)
    );
}
#[test]
fn replay_f64() {
    replays::<f64>();
}
#[test]
fn replay_f32() {
    replays::<f32>();
}
const TEXT: &str = "; test numbers\n[title]\nround trip\n[junctions]\nJ\t1.23456789 -0.01234567 ignored\n[PIPES]\nP T J 12.3456789 0.123456789 123.456789 0.23456789 cLoSeD\n[reservoirs]\nR 45.6789123 ignored\n[TANKS]\nT 2.3456789 3.4567891 0.4567891 5.6789123 6.7891234 unused unused\n[OPTIONS]\nuNiTs lPs\nheadloss d-w\n[ignored]\nanything\n[END]\ninvalid after end";
fn round_trip<T: Float>() {
    let expected = [
        "1.23456789",
        "-0.01234567",
        "45.6789123",
        "2.3456789",
        "3.4567891",
        "0.4567891",
        "5.6789123",
        "6.7891234",
        "2",
        "0",
        "12.3456789",
        "0.123456789",
        "123.456789",
        "0.23456789",
        "0",
        "5",
        "1",
    ];
    for (kind, token) in expected.iter().enumerate() {
        let want = T::from_f64(token.parse::<f64>().unwrap())
            .to_f64()
            .to_bits();
        assert_eq!(pick::<T>(TEXT, kind, 0).unwrap().to_f64().to_bits(), want);
        assert_eq!(
            pick::<T>(&TEXT.replace('\n', "\r\n"), kind, 0)
                .unwrap()
                .to_f64()
                .to_bits(),
            want
        );
    }
    tables::<T, _>(TEXT, |t| {
        inp_read(TEXT, t)?;
        assert_eq!(t.junction_ids, ["J"]);
        assert_eq!(t.reservoir_ids, ["R"]);
        assert_eq!(t.tank_ids, ["T"]);
        assert_eq!(t.pipe_ids, ["P"]);
        Ok(())
    })
    .unwrap();
}
#[test]
fn round_trips_both_types_and_line_endings() {
    round_trip::<f64>();
    round_trip::<f32>();
}
#[test]
fn wrong_slice_lengths() {
    for field in 0..8 {
        tables::<f64, _>(TEXT, |t| {
            match field {
                0 => t.junction_ids = &mut [],
                1 => t.junctions = &mut [],
                2 => t.reservoir_ids = &mut [],
                3 => t.reservoirs = &mut [],
                4 => t.tank_ids = &mut [],
                5 => t.tanks = &mut [],
                6 => t.pipe_ids = &mut [],
                _ => t.pipes = &mut [],
            }
            assert!(matches!(
                inp_read(TEXT, t),
                Err(Error::InvalidInput { name: "tables", .. })
            ));
            Ok(())
        })
        .unwrap();
    }
}
#[test]
fn planted_error_lines() {
    for row in common::rows::<f64>()
        .iter()
        .filter(|r| r.function == "inp_read" && r.error.is_some())
    {
        let line = row
            .error
            .as_ref()
            .unwrap()
            .strip_prefix("Parse:")
            .unwrap()
            .parse::<usize>()
            .unwrap();
        assert!(
            matches!(pick::<f64>(&common::inp_text(row.args[0]), 0, 0), Err(Error::Parse { line: actual, .. }) if actual == line)
        );
    }
}
#[test]
fn exact_unit_definitions() {
    for (unit, want, ulps) in [
        (FlowUnits::Cfs, 0.3048_f64.powi(3), 1),
        (FlowUnits::Lps, 0.001, 1),
        (FlowUnits::Mld, 1000.0 / 86400.0, 2),
    ] {
        assert!(
            flow_unit_factor::<f64>(unit)
                .to_bits()
                .abs_diff(want.to_bits())
                <= ulps
        );
    }
}
#[test]
fn defaults_numbers_and_pass_order() {
    let text = "[PIPES]\np missing j bad 1 1\n[JUNCTIONS]\nj NaN";
    assert!(matches!(
        pick::<f64>(text, 0, 0),
        Err(Error::Parse { line: 4, .. })
    ));
    for bad in ["NaN", "inf", "1e999", "bad"] {
        assert!(matches!(
            pick::<f64>(&format!("[JUNCTIONS]\nj {bad}"), 0, 0),
            Err(Error::Parse { line: 2, .. })
        ));
    }
    assert!(matches!(
        pick::<f32>("[JUNCTIONS]\nj 1e100", 0, 0),
        Err(Error::Parse { line: 2, .. })
    ));
    assert!(matches!(
        inp_counts("[JUNCTIONS"),
        Err(Error::Parse { line: 1, .. })
    ));
    for (kind, want) in [(1, 0.0_f64), (15, 1.0), (16, 0.0)] {
        assert_eq!(
            pick::<f64>("[JUNCTIONS]\nj -0", kind, 0).unwrap().to_bits(),
            want.to_bits()
        );
    }
}

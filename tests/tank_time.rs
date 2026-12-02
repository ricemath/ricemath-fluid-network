//! Given generated inputs, when time and step are evaluated, then routes O, X and P hold.
use ricemath_fluid_network::tank::{
    curve_tank_fill_time, curve_tank_step, curve_tank_volume, tank_area, tank_fill_time, tank_step,
};
use ricemath_fluid_network::{Error, Float, Tank};
fn close<T: Float>(got: T, expected: T) {
    let bound = T::from_f64(64.0) * (T::EPSILON * expected.abs() + T::MIN_POSITIVE);
    assert!((got - expected).abs() <= bound, "{got} != {expected}");
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let cols: Vec<_> = line.split('\t').collect();
        let args: Vec<T> = cols[1]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let result = if cols[0] == "tank_fill_time" {
            let tank = Tank {
                elevation: args[0],
                init_level: args[1],
                min_level: args[2],
                max_level: args[3],
                diameter: args[4],
            };
            tank_fill_time(&tank, args[5], args[6])
        } else {
            let n = cols[1].split(',').next().unwrap().parse::<usize>().unwrap();
            let curve: Vec<_> = args[1..=2 * n]
                .chunks_exact(2)
                .map(|p| [p[0], p[1]])
                .collect();
            let level = args[2 * n + 1];
            let inflow = args[2 * n + 2];
            match cols[0] {
                "curve_tank_fill_time" => curve_tank_fill_time(&curve, level, inflow),
                "curve_tank_step" => curve_tank_step(&curve, level, inflow, args[2 * n + 3]),
                other => panic!("unknown function {other}"),
            }
        };
        if cols[2] != "-" {
            assert!(
                match result {
                    Err(Error::InvalidInput { name, .. }) =>
                        Some(name) == cols[2].strip_prefix("InvalidInput:"),
                    Err(Error::NoValue { .. }) => cols[2] == "NoValue",
                    _ => false,
                },
                "{line}: {result:?}"
            );
            counts[1] += 1;
            continue;
        }
        let got = result.unwrap().to_f64();
        let o: f64 = cols[3].parse().unwrap();
        let scale: f64 = cols[4].parse().unwrap();
        let k: f64 = cols[5].parse().unwrap();
        let bound = k * (T::EPSILON.to_f64() * scale + T::MIN_POSITIVE.to_f64());
        assert!((got - o).abs() <= bound, "O: {line}: {got}");
        let x: f64 = cols[6].parse().unwrap();
        assert!((got - x).abs() <= bound + (x - o).abs(), "X: {line}: {got}");
        counts[0] += 1;
    }
    assert_eq!(counts, [21, 6]);
}
#[test]
fn generated_rows_both_types() {
    replay::<f64>(include_str!("data/tank_time.tsv"));
    replay::<f32>(include_str!("data/tank_time_f32.tsv"));
}
fn properties<T: Float>() {
    let t = T::from_f64;
    let tank = Tank {
        elevation: T::ZERO,
        init_level: t(2.0),
        min_level: T::ZERO,
        max_level: t(4.0),
        diameter: t(2.0),
    };
    let a = tank_area(&tank).unwrap();
    let curve = [[T::ZERO, T::ZERO], [tank.max_level, a * tank.max_level]];
    for level in [T::ZERO, t(0.5), t(2.0), tank.max_level] {
        close(
            curve_tank_step(&curve, level, T::ZERO, t(60.0)).unwrap(),
            level,
        );
        for q in [t(-0.3), t(0.02), T::ONE] {
            let time = tank_fill_time(&tank, level, q).unwrap();
            close(curve_tank_fill_time(&curve, level, q).unwrap(), time);
            let end = if q > T::ZERO { tank.max_level } else { T::ZERO };
            close(time * q.abs(), (end - level).abs() * a);
            if time > T::ZERO {
                close(curve_tank_step(&curve, level, q, time).unwrap(), end);
            }
            for dt in [t(60.0), t(3600.0)] {
                close(
                    curve_tank_step(&curve, level, q, dt).unwrap(),
                    tank_step(&tank, level, q, dt).unwrap(),
                );
            }
        }
    }
    let uneven = [[t(0.5), t(1.0)], [t(1.7), t(3.0)], [t(4.0), t(9.0)]];
    for q in [t(-0.3), t(0.02), T::ONE] {
        let level = t(2.0);
        let time = curve_tank_fill_time(&uneven, level, q).unwrap();
        let [end, volume] = if q > T::ZERO { uneven[2] } else { uneven[0] };
        close(
            time * q.abs(),
            (volume - curve_tank_volume(&uneven, level).unwrap()).abs(),
        );
        close(curve_tank_step(&uneven, level, q, time).unwrap(), end);
    }
}
#[test]
fn mass_balance_constant_area_and_end_events_both_types() {
    properties::<f64>();
    properties::<f32>();
}

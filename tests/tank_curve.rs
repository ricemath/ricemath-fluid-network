//! Given generated caller curves, when replayed, then O, X and P hold in both types.
use ricemath_fluid_network::tank::{curve_tank_level, curve_tank_volume};
use ricemath_fluid_network::{Error, Float};

fn number<T: Float>(text: &str) -> T {
    T::from_f64(text.parse().unwrap())
}

fn knots<T: Float>(curve: &[[T; 2]]) {
    for &[h, v] in curve {
        assert_eq!(
            curve_tank_volume(curve, h).unwrap().to_f64().to_bits(),
            v.to_f64().to_bits()
        );
        assert_eq!(
            curve_tank_level(curve, v).unwrap().to_f64().to_bits(),
            h.to_f64().to_bits()
        );
    }
}

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 3];
    let mut previous: Option<(&str, f64)> = None;
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let cols: Vec<_> = line.split('\t').collect();
        assert_eq!(cols.len(), 9);
        let mut args = cols[1].split(',');
        let count = args
            .next()
            .unwrap()
            .strip_suffix(".0")
            .unwrap()
            .parse::<usize>()
            .unwrap();
        let curve: Vec<[T; 2]> = (0..count)
            .map(|_| [number(args.next().unwrap()), number(args.next().unwrap())])
            .collect();
        let query = number(args.next().unwrap());
        assert!(args.next().is_none());
        let forward = cols[0] == "curve_tank_volume";
        assert!(forward || cols[0] == "curve_tank_level");
        let result = if forward {
            curve_tank_volume(&curve, query)
        } else {
            curve_tank_level(&curve, query)
        };
        if cols[2] != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. })
                if Some(name) == cols[2].strip_prefix("InvalidInput:")),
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
        assert_eq!(cols[7], "up");
        if let Some((group, last)) = previous {
            if group == cols[8] {
                assert!(got >= last - 2.0 * bound, "P: {line}");
            }
        }
        previous = Some((cols[8], got));
        knots(&curve);
        if forward {
            let back = curve_tank_level(&curve, T::from_f64(got)).unwrap().to_f64();
            let h = query.to_f64();
            for pair in curve.windows(2) {
                let [h0, v0] = pair[0].map(Float::to_f64);
                let [h1, v1] = pair[1].map(Float::to_f64);
                if h >= h0 && h <= h1 {
                    let slope = (v1 - v0) / (h1 - h0);
                    assert!(
                        (back - h).abs() <= 4.0 * k * T::EPSILON.to_f64() * (h.abs() + got / slope)
                    );
                    counts[2] += 1;
                    break;
                }
            }
        }
        counts[0] += 1;
    }
    assert_eq!(counts, [24, 12, 12]);
}

#[test]
fn generated_rows_and_inverse_properties_both_types() {
    replay::<f64>(include_str!("data/tank_curve.tsv"));
    replay::<f32>(include_str!("data/tank_curve_f32.tsv"));
}

fn edge_cases<T: Float>() {
    for area in [0.3, 1.0, 17.3] {
        let a = T::from_f64(area);
        let h = T::from_f64(7.1);
        let curve = [[T::ZERO, T::ZERO], [h, a * h]];
        knots(&curve);
        for fraction in [0.1, 0.5, 0.9, 1.0] {
            let level = T::from_f64(fraction) * h;
            let back = curve_tank_level(&curve, a * level).unwrap();
            assert!((back - level).abs() <= T::from_f64(4.0) * T::EPSILON * level);
        }
    }
    let t = T::from_f64;
    for curve in [
        vec![],
        vec![[t(-1.0), t(0.0)], [t(1.0), t(2.0)]],
        vec![[t(0.0), t(-1.0)], [t(1.0), t(2.0)]],
        vec![[t(0.0), t(0.0)], [t(0.0), t(1.0)]],
        vec![[t(0.0), t(1.0)], [t(1.0), t(1.0)]],
        vec![[t(0.0), t(2.0)], [t(1.0), t(1.0)]],
        vec![[t(0.0), t(0.0)], [t(f64::INFINITY), t(1.0)]],
        vec![[t(0.0), t(0.0)], [t(1.0), t(1.0)], [t(2.0), t(f64::NAN)]],
    ] {
        for result in [
            curve_tank_volume(&curve, t(f64::NAN)),
            curve_tank_level(&curve, t(f64::NAN)),
        ] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "curve", .. })
            ));
        }
    }
    let curve = [[T::ZERO, T::ZERO], [T::MIN_POSITIVE, T::MAX]];
    assert!(matches!(
        curve_tank_volume(&curve, T::MIN_POSITIVE * T::HALF),
        Err(Error::NoValue { .. })
    ));
    let inverse = [[T::ZERO, T::ZERO], [T::MAX, T::MIN_POSITIVE]];
    assert!(matches!(
        curve_tank_level(&inverse, T::MIN_POSITIVE * T::HALF),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn constant_area_invalid_curves_and_nonfinite_results_both_types() {
    edge_cases::<f64>();
    edge_cases::<f32>();
}

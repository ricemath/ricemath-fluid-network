//! Tests for the inverse pump curve.
use ricemath_fluid_network::pump::{pump_flow_at_head, pump_gain};
use ricemath_fluid_network::{Error, Float};

fn value<T: Float>(s: &str) -> T {
    T::from_f64(s.parse::<f64>().unwrap())
}

fn replay<T: Float>(text: &str) {
    let mut values = 0;
    let mut errors = 0;
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let fields: Vec<_> = line.split('\t').collect();
        let a: Vec<_> = fields[1].split(',').collect();
        let entry: usize = a[0].parse().unwrap();
        let curve = [value::<T>(a[1]), value::<T>(a[2]), value::<T>(a[3])];
        let speed = value::<T>(a[4]);
        let head = value::<T>(a[5]);
        let result = pump_flow_at_head(curve, speed, head);
        if fields[2] == "-" {
            let got = result.unwrap()[entry];
            let oracle = value::<T>(fields[3]);
            let scale = value::<T>(fields[4]);
            let bound = T::from_f64(fields[5].parse::<f64>().unwrap())
                * (T::EPSILON * scale + T::MIN_POSITIVE);
            assert!(
                (got - oracle).abs() <= bound,
                "{line}: got {got}, expected {oracle}, bound {bound}"
            );
            values += 1;
        } else {
            let error = result.unwrap_err();
            match fields[2] {
                "NoValue" => assert!(matches!(error, Error::NoValue { .. }), "{line}: {error:?}"),
                name => assert!(
                    matches!(error, Error::InvalidInput { name: got, .. } if got == name),
                    "{line}: {error:?}"
                ),
            }
            errors += 1;
        }
    }
    assert_eq!((values, errors), (36, 6));
}

#[test]
fn fixture_rows_f64() {
    replay::<f64>(include_str!("data/pump_inverse.tsv"));
}

#[test]
fn fixture_rows_f32() {
    replay::<f32>(include_str!("data/pump_inverse_f32.tsv"));
}

fn properties<T: Float>() {
    for c in [0.8, 2.0, 3.0] {
        for speed in [0.8, 1.0] {
            let curve = [40.0, 40.0 / 0.1_f64.powf(c), c];
            let mut previous = T::MAX;
            for fraction in [0.0, 0.5, 0.9] {
                let h = T::from_f64(40.0 * speed * speed * fraction);
                let [q, dq_dh] =
                    pump_flow_at_head(curve.map(T::from_f64), T::from_f64(speed), h).unwrap();
                let [gain, dg_dq] =
                    pump_gain(curve.map(T::from_f64), T::from_f64(speed), q).unwrap();
                let raw_scale = T::from_f64(speed * speed * 40.0) + h;
                let scale = if raw_scale > T::ONE {
                    raw_scale
                } else {
                    T::ONE
                };
                assert!((gain - h).abs() <= T::from_f64(4.0) * T::EPSILON * scale);
                assert!(
                    (dq_dh * dg_dq - T::ONE).abs()
                        <= T::from_f64(64.0) * T::EPSILON * scale
                            / (T::from_f64(speed * speed * 40.0) - h)
                );
                assert!(q < previous);
                previous = q;
            }
        }
    }
}

#[test]
fn inverse_properties_f64() {
    properties::<f64>();
}

#[test]
fn inverse_properties_f32() {
    properties::<f32>();
}

//! Given generated reference rows, when each law runs, then O, X and P agree.
use ricemath_fluid_network::darcy::{
    churchill_friction_factor, colebrook_friction_factor, haaland_friction_factor,
};
use ricemath_fluid_network::{Error, Float};
const F64: &str = include_str!("data/friction_explicit.tsv");
const F32: &str = include_str!("data/friction_explicit_f32.tsv");
fn laws<T: Float>(name: &str, re: T, rel: T) -> Result<T, Error> {
    match name {
        "churchill_friction_factor" => churchill_friction_factor(re, rel),
        "haaland_friction_factor" => haaland_friction_factor(re, rel),
        _ => panic!("unknown law {name}"),
    }
}
fn replay<T: Float>(text: &str) {
    let num = |s: &str| s.parse::<f64>().unwrap();
    let mut last: Vec<(&str, f64, f64)> = Vec::new();
    let mut errors = 0;
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        let a: Vec<_> = f[1].split(',').map(num).map(T::from_f64).collect();
        let got = laws(f[0], a[0], a[1]);
        rows += 1;
        if let Some(name) = f[2].strip_prefix("InvalidInput:") {
            assert!(matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name));
            errors += 1;
            continue;
        }
        let y = got.unwrap().to_f64();
        let o = num(f[3]);
        let bound = num(f[5]) * (T::EPSILON.to_f64() * num(f[4]) + T::MIN_POSITIVE.to_f64());
        assert!((y - o).abs() <= bound, "{line}: O got {y}");
        let x = num(f[6]);
        assert!((y - x).abs() <= bound + (x - o).abs(), "{line}: X got {y}");
        if f[7] == "down" {
            if let Some(entry) = last.iter_mut().find(|e| e.0 == f[8]) {
                assert!(y - entry.1 <= 2.0 * bound.max(entry.2));
                *entry = (f[8], y, bound);
            } else {
                last.push((f[8], y, bound));
            }
        }
    }
    assert_eq!((rows, errors), (40, 10));
}
fn properties<T: Float>(text: &str) {
    let gap: f64 = text
        .lines()
        .find_map(|l| l.strip_prefix("# G: "))
        .unwrap()
        .parse()
        .unwrap();
    for name in ["churchill_friction_factor", "haaland_friction_factor"] {
        for re in [1e4, 3e4, 1e5, 1e6, 1e7, 1e8] {
            let mut prev = 0.0;
            for rel in [1e-6, 1e-5, 1e-4, 1e-3, 1e-2] {
                let (r, e) = (T::from_f64(re), T::from_f64(rel));
                let y = laws(name, r, e).unwrap().to_f64();
                let c = colebrook_friction_factor(r, e).unwrap()[0].to_f64();
                assert!((y - c).abs() / c <= gap);
                assert!(y > prev);
                prev = y;
            }
        }
    }
    for re in [1.0, 10.0, 100.0] {
        for rel in [0.0, 1e-4, 0.05, 1.0] {
            let y = churchill_friction_factor(T::from_f64(re), T::from_f64(rel)).unwrap();
            assert!((y.to_f64() / (64.0 / re) - 1.0).abs() <= 1e-3);
        }
    }
    for re in [0.1, 1.0, 1e5] {
        let r = T::from_f64(re);
        assert!(churchill_friction_factor(r, T::ONE).is_ok());
    }
    assert!(matches!(
        haaland_friction_factor(T::ONE, T::ZERO),
        Err(Error::NoValue { .. })
    ));
    for name in ["churchill_friction_factor", "haaland_friction_factor"] {
        assert!(matches!(
            laws(name, T::ZERO, T::from_f64(-1.0)),
            Err(Error::InvalidInput { name: "re", .. })
        ));
        assert!(matches!(
            laws(name, T::ONE, T::from_f64(f64::NAN)),
            Err(Error::InvalidInput {
                name: "rel_roughness",
                ..
            })
        ));
    }
}
#[test]
fn replay_and_properties_f64() {
    replay::<f64>(F64);
    properties::<f64>(F64);
}
#[test]
fn replay_and_properties_f32() {
    replay::<f32>(F32);
    properties::<f32>(F32);
}

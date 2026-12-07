//! probe
use ricemath_fluid_network::Float;
use ricemath_fluid_network::darcy::{churchill_friction_factor, colebrook_friction_factor};

fn rows(text: &str, name: &str) -> Vec<(Vec<f64>, f64)> {
    let num = |field: &str| field.parse::<f64>().unwrap();
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|f| f.len() == 9 && f[0] == name && f[2] == "-")
        .map(|f| (f[1].split(',').map(num).collect(), num(f[3])))
        .collect()
}

fn probe<T: Float>(c: &str, e: &str) {
    for (a, o) in rows(c, "colebrook_friction_factor") {
        let got = colebrook_friction_factor(T::from_f64(a[1]), T::from_f64(a[2]));
        println!("PROBE cb {a:?} {o} {:?}", got.map(|p| p.map(|v| v.to_f64())));
    }
    for (a, o) in rows(e, "churchill_friction_factor") {
        let got = churchill_friction_factor(T::from_f64(a[0]), T::from_f64(a[1]));
        println!("PROBE ch {a:?} {o} {:?}", got.map(|v| v.to_f64()));
    }
}

#[test]
fn probe_all() {
    probe::<f64>(include_str!("data/colebrook.tsv"), include_str!("data/friction_explicit.tsv"));
    probe::<f32>(include_str!("data/colebrook_f32.tsv"), include_str!("data/friction_explicit_f32.tsv"));
}

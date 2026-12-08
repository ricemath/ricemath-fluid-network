//! Probe (temporary).
use ricemath_fluid_network::darcy::churchill_friction_factor;

const F32: &str = include_str!("data/friction_explicit_f32.tsv");
const F64: &str = include_str!("data/friction_explicit.tsv");

fn exact_rows<T>(text: &str, name: &str) -> Vec<(Vec<T>, T)>
where
    T: core::str::FromStr,
    T::Err: core::fmt::Debug,
{
    let num = |field: &str| field.parse::<T>().unwrap();
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|f| f.len() == 9 && f[0] == name && f[2] == "-")
        .map(|f| (f[1].split(',').map(num).collect(), num(f[3])))
        .collect()
}

#[test]
fn probe() {
    for (a, o) in exact_rows::<f32>(F32, "churchill_friction_factor") {
        let f = churchill_friction_factor(a[0], a[1]).unwrap();
        println!("PROBE32 {:?} {}", a, i64::from(f.to_bits()) - i64::from(o.to_bits()));
    }
    for (a, o) in exact_rows::<f64>(F64, "churchill_friction_factor") {
        let f = churchill_friction_factor(a[0], a[1]).unwrap();
        println!("PROBE64 {:?} {}", a, f.to_bits() as i128 - o.to_bits() as i128);
    }
}

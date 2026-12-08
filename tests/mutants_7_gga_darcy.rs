//! scratch scan
use ricemath_fluid_network::darcy::churchill_friction_factor;

#[test]
fn scan() {
    for rel in [0.0_f32, 0.0001, 0.001, 0.01] {
        for i in 30..1000_u16 {
            let re = f32::from(i) * 100.0;
            let f = churchill_friction_factor(re, rel).unwrap();
            let o = churchill_friction_factor(f64::from(re), f64::from(rel)).unwrap() as f32;
            let d = i64::from(f.to_bits()) - i64::from(o.to_bits());
            println!("S {re} {rel} {d}");
        }
    }
}

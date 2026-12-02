//! Given caller curves, interpolation and its inverse preserve the supplied knots.
use ricemath_fluid_network::tank::{curve_tank_level, curve_tank_volume};

#[test]
fn curve_knots() {
    let curve = [[1.0_f64, 3.0], [2.0, 7.0], [4.0, 20.0]];
    for [level, volume] in curve {
        assert_eq!(curve_tank_volume(&curve, level).unwrap().to_bits(), volume.to_bits());
        assert_eq!(curve_tank_level(&curve, volume).unwrap().to_bits(), level.to_bits());
    }
}

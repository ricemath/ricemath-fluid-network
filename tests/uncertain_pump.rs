//! Tests of the uncertain forms of `pump_curve_one_point`.

use ricemath_fluid_network::{
    Measured, pump_curve_one_point, pump_curve_one_point_propagate, pump_curve_one_point_u,
};

#[test]
fn bits_exact_inputs_and_gradient() {
    let plain = pump_curve_one_point(0.05_f64, 30.0).unwrap();
    let ex = pump_curve_one_point_u(Measured::exact(0.05_f64), Measured::exact(30.0)).unwrap();
    for (o, p) in ex.iter().zip(plain) {
        let r = o.available().unwrap();
        assert_eq!(r.value.to_bits(), p.to_bits());
        assert_eq!(r.std_dev, 0.0);
    }
    let out = pump_curve_one_point_propagate([0.05_f64, 30.0], [0.001, 0.5], None).unwrap();
    for (k, o) in out.iter().enumerate() {
        let g = o.available().unwrap().gradient;
        for (i, gi) in g.iter().enumerate() {
            let (mut a, mut b) = ([0.05_f64, 30.0], [0.05_f64, 30.0]);
            let step = 1e-7 * a[i];
            a[i] += step;
            b[i] -= step;
            let want = (pump_curve_one_point(a[0], a[1]).unwrap()[k]
                - pump_curve_one_point(b[0], b[1]).unwrap()[k])
                / (2.0 * step);
            assert!((gi - want).abs() <= 1e-6 * want.abs().max(1e-9), "{k} {i}");
        }
    }
    assert_eq!(out[2].available().unwrap().std_dev, 0.0);
}

#[test]
fn near_limit_warning() {
    let near = pump_curve_one_point_u(
        Measured::new(0.001_f64, 0.001).unwrap(),
        Measured::exact(30.0),
    )
    .unwrap();
    assert!(near[1].available().unwrap().warning.is_some());
}

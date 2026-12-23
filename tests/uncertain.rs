//! Tests of the uncertain forms (`_u`, `_propagate`) of demand, manning, headloss and
//! `law_variants`: bits of the value, exact inputs, gradients against a central difference of the
//! plain function, warnings, jumps, errors and the correlation matrix.

use ricemath_fluid_network::law_variants::{
    hazen_williams_loss_rhw, hazen_williams_loss_rhw_propagate, hazen_williams_loss_rhw_u,
};
use ricemath_fluid_network::{
    Measured, Output, UncertainError, Warning, emitter_flow, emitter_flow_propagate,
    emitter_flow_u, hazen_williams_loss, hazen_williams_loss_propagate, hazen_williams_loss_u,
    hazen_williams_resistance, hazen_williams_resistance_propagate, hazen_williams_resistance_u,
    manning_loss, manning_loss_propagate, manning_loss_u, pressure_demand,
    pressure_demand_propagate, pressure_demand_u,
};

/// Central difference of output `k` of `f` by input `i`.
fn central<const N: usize>(
    f: &dyn Fn(&[f64; N]) -> [f64; 2],
    x: [f64; N],
    i: usize,
    k: usize,
) -> f64 {
    let h = 1e-6 * x[i].abs().max(1e-3);
    let (mut a, mut b) = (x, x);
    a[i] += h;
    b[i] -= h;
    (f(&a)[k] - f(&b)[k]) / (2.0 * h)
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * a.abs().max(b.abs()).max(1e-300)
}

type Prop<const N: usize> =
    dyn Fn(&[f64; N], &[f64; N]) -> [Output<ricemath_fluid_network::Propagated<f64, N>>; 2];

fn check_grads<const N: usize>(f: &dyn Fn(&[f64; N]) -> [f64; 2], prop: &Prop<N>, x: [f64; N]) {
    let out = prop(&x, &[0.0; N]);
    let plain = f(&x);
    for (k, (o, pl)) in out.iter().zip(plain).enumerate() {
        let p = o.available().unwrap();
        assert_eq!(p.value.to_bits(), pl.to_bits());
        assert_eq!(p.std_dev, 0.0);
        for (i, gi) in p.gradient.iter().enumerate() {
            let want = central(f, x, i, k);
            assert!(close(*gi, want, 1e-5), "k {k} i {i}: {gi} {want}");
        }
    }
}

#[test]
fn gradients_match_central_differences() {
    check_grads(
        &|x: &[f64; 4]| manning_loss(x[0], x[1], x[2], x[3]).unwrap(),
        &|x, s| manning_loss_propagate(*x, *s, None).unwrap(),
        [0.07, 120.0, 0.35, 0.013],
    );
    check_grads(
        &|x: &[f64; 4]| hazen_williams_loss(x[0], x[1], x[2], x[3]).unwrap(),
        &|x, s| hazen_williams_loss_propagate(*x, *s, None).unwrap(),
        [-0.05, 300.0, 0.2, 110.0],
    );
    check_grads(
        &|x: &[f64; 4]| hazen_williams_loss_rhw(x[0], x[1], x[2], x[3]).unwrap(),
        &|x, s| hazen_williams_loss_rhw_propagate(*x, *s, None).unwrap(),
        [0.05, 300.0, 0.2, 110.0],
    );
    check_grads(
        &|x: &[f64; 3]| emitter_flow(x[0], x[1], x[2]).unwrap(),
        &|x, s| emitter_flow_propagate(*x, *s, None).unwrap(),
        [0.002, 0.7, 30.0],
    );
    for p in [4.0, 12.0, 17.0] {
        check_grads(
            &|x: &[f64; 5]| pressure_demand(x[0], x[1], x[2], x[3], x[4]).unwrap(),
            &|x, s| pressure_demand_propagate(*x, *s, None).unwrap(),
            [0.02, 2.0, 20.0, p, 1.6],
        );
    }
    let r = hazen_williams_resistance_propagate([500.0, 0.15, 100.0], [0.0; 3], None).unwrap();
    let f = |x: &[f64; 3]| [hazen_williams_resistance(x[0], x[1], x[2]).unwrap(), 0.0];
    for (i, gi) in r.gradient.iter().enumerate() {
        assert!(close(*gi, central(&f, [500.0, 0.15, 100.0], i, 0), 1e-5));
    }
}

#[test]
fn value_has_the_plain_bits_and_exact_inputs_give_zero() {
    let m = |v: f32| Measured::new(v, 0.0).unwrap();
    let [h, g] = manning_loss_u(m(0.07), m(120.0), m(0.35), m(0.013)).unwrap();
    let plain = manning_loss(0.07_f32, 120.0, 0.35, 0.013).unwrap();
    let (h, g) = (h.available().unwrap(), g.available().unwrap());
    assert_eq!(
        (h.value.to_bits(), g.value.to_bits()),
        (plain[0].to_bits(), plain[1].to_bits())
    );
    assert_eq!((h.std_dev, g.std_dev), (0.0, 0.0));
    let r = hazen_williams_resistance_u(m(500.0), m(0.15), m(100.0)).unwrap();
    let pr = hazen_williams_resistance(500.0_f32, 0.15, 100.0).unwrap();
    assert_eq!(r.value.to_bits(), pr.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let [hr, _] = hazen_williams_loss_rhw_u(m(0.1), m(10.0), m(0.1), m(100.0)).unwrap();
    assert_eq!(hr.available().unwrap().std_dev, 0.0);
    // all-exact input at the point of no slope still gives the plain value
    let [h0, _] = hazen_williams_loss_u(m(0.0), m(10.0), m(0.1), m(100.0)).unwrap();
    assert_eq!(h0.available().unwrap().std_dev, 0.0);
}

#[test]
fn std_dev_follows_the_variance_formula_with_correlation() {
    let x = [0.07, 120.0, 0.35, 0.013];
    let sd = [0.002, 0.0, 0.01, 0.0];
    let p = manning_loss_propagate(x, sd, None).unwrap()[0]
        .available()
        .unwrap();
    let (g0, g2): (f64, f64) = (p.gradient[0], p.gradient[2]);
    let indep = (g0 * g0 * sd[0] * sd[0] + g2 * g2 * sd[2] * sd[2]).sqrt();
    assert!(close(p.std_dev, indep, 1e-12));
    let mut c = [[0.0; 4]; 4];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    c[0][2] = 0.6;
    c[2][0] = 0.6;
    let q = manning_loss_propagate(x, sd, Some(&c)).unwrap()[0]
        .available()
        .unwrap();
    let want =
        (g0 * g0 * sd[0] * sd[0] + g2 * g2 * sd[2] * sd[2] + 2.0 * 0.6 * g0 * g2 * sd[0] * sd[2])
            .sqrt();
    assert!(close(q.std_dev, want, 1e-12));
}

#[test]
fn bad_std_dev_and_bad_matrix_are_errors() {
    let x = [0.07, 120.0, 0.35, 0.013];
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        let e = manning_loss_propagate(x, [0.0, bad, 0.0, 0.0], None).unwrap_err();
        assert_eq!(e, UncertainError::InvalidStdDev { name: "length" });
        assert!(Measured::new(1.0, bad).is_err());
    }
    let mut c = [[0.0; 4]; 4];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let mut bad = c;
    bad[0][1] = 0.3;
    assert!(matches!(
        manning_loss_propagate(x, [0.0; 4], Some(&bad)),
        Err(UncertainError::InvalidCorrelation { .. })
    ));
    let mut bad = c;
    bad[1][1] = 2.0;
    assert!(matches!(
        manning_loss_propagate(x, [0.0; 4], Some(&bad)),
        Err(UncertainError::InvalidCorrelation { .. })
    ));
    let mut bad = c;
    for (i, j) in [(0, 1), (1, 2), (0, 2)] {
        bad[i][j] = -0.9;
        bad[j][i] = -0.9;
    }
    assert!(matches!(
        manning_loss_propagate(x, [0.0; 4], Some(&bad)),
        Err(UncertainError::InvalidCorrelation { .. })
    ));
    // a plain error stays a plain error
    assert!(matches!(
        manning_loss_propagate([0.1, -1.0, 0.3, 0.01], [0.0; 4], None),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn near_limit_names_the_input() {
    let x = [0.07, 120.0, 0.35, 0.013];
    let p = manning_loss_propagate(x, [0.0, 0.0, 0.2, 0.0], None).unwrap()[0]
        .available()
        .unwrap();
    assert_eq!(p.warning, Some(Warning::NearLimit { input: "diameter" }));
    let p = emitter_flow_propagate([0.002, 0.7, 30.0], [0.0, 0.4, 0.0], None).unwrap()[0]
        .available()
        .unwrap();
    assert_eq!(p.warning, Some(Warning::NearLimit { input: "exponent" }));
    let p = manning_loss_propagate(x, [0.001, 0.0, 0.0, 0.0], None).unwrap()[0]
        .available()
        .unwrap();
    assert_eq!(p.warning, None);
}

#[test]
fn zero_flow_is_a_corner_for_the_loss_and_unavailable_for_the_slope() {
    let sd = [0.01, 0.0, 0.0, 0.0];
    let [h, g] = manning_loss_propagate([0.005, 100.0, 0.3, 0.012], sd, None).unwrap();
    let h = h.available().unwrap();
    assert_eq!(h.warning, Some(Warning::NearLimit { input: "q" }));
    assert!(h.std_dev > 0.0);
    assert!(matches!(g, Output::Unavailable { input: "q", .. }));
    // a function with the slope as the only output left gives an error where it is unavailable
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let [h, g] =
        hazen_williams_loss_u(m(0.0, 0.01), m(10.0, 0.0), m(0.1, 0.0), m(100.0, 0.0)).unwrap();
    assert!(h.is_available() && !g.is_available());
}

#[test]
fn emitter_slope_jumps_at_zero_pressure_and_the_flow_is_a_corner() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let [q, s] = emitter_flow_u(m(0.002, 0.0), m(1.0, 0.0), m(0.5, 1.0)).unwrap();
    let q = q.available().unwrap();
    assert_eq!(q.warning, Some(Warning::NearLimit { input: "pressure" }));
    assert!(q.std_dev > 0.0);
    assert!(matches!(s, Output::Unavailable { .. }));
    // exponent 3: the slope is 0 at the seam, a corner for both outputs
    let [q, s] = emitter_flow_u(m(0.002, 0.0), m(3.0, 0.0), m(0.5, 1.0)).unwrap();
    assert!(q.is_available() && s.is_available());
    // the same nominal point with no spread has no warning
    let [q, _] = emitter_flow_u(m(0.002, 0.0), m(3.0, 0.0), m(0.5, 0.0)).unwrap();
    assert_eq!(q.available().unwrap().warning, None);
}

#[test]
fn pressure_demand_corners_and_jump_at_the_limits() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let e = |v: f64| Measured::exact(v);
    // near the required pressure: the slope drops from a value to 0, so it is a jump
    let [q, s] = pressure_demand_u(e(0.01), e(0.0), e(20.0), m(19.5, 1.0), e(1.0)).unwrap();
    let q1 = q.available().unwrap();
    assert!(q1.warning.is_some() && q1.std_dev > 0.0);
    assert!(!s.is_available());
    // far from both limits: no warning
    let [q, s] = pressure_demand_u(e(0.01), e(0.0), e(20.0), m(10.0, 0.5), e(1.0)).unwrap();
    assert_eq!(q.available().unwrap().warning, None);
    assert!(s.is_available());
    // the corner std_dev is not below the Monte Carlo value of a fixed grid through the plain function
    let (mut sum, mut sum2, n) = (0.0, 0.0, 2001);
    for i in 0..n {
        let z = -4.0 + 8.0 * f64::from(i) / f64::from(n - 1);
        let w = (-0.5 * z * z).exp();
        let v = pressure_demand(0.01, 0.0, 20.0, 19.5 + z, 1.0).unwrap()[0];
        sum += w;
        sum2 += w * w * 0.0 + w * v;
    }
    let mean = sum2 / sum;
    let (mut var, mut tot) = (0.0, 0.0);
    for i in 0..n {
        let z = -4.0 + 8.0 * f64::from(i) / f64::from(n - 1);
        let w = (-0.5 * z * z).exp();
        let v = pressure_demand(0.01, 0.0, 20.0, 19.5 + z, 1.0).unwrap()[0];
        var += w * (v - mean) * (v - mean);
        tot += w;
    }
    let mc = (var / tot).sqrt();
    assert!(q1.std_dev >= 0.99 * mc, "{} {mc}", q1.std_dev);
}

#[test]
fn a_function_with_no_output_left_is_an_error() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    // exponent 0.5: slope infinite at p = 0, both outputs: the flow is a corner, the slope unavailable
    let r = emitter_flow_u(m(0.002, 0.0), m(0.5, 0.0), m(0.0, 1.0));
    assert!(matches!(r, Err(UncertainError::NoOutput { .. })));
    assert!(matches!(
        hazen_williams_resistance_u(m(500.0, 0.0), m(0.15, 0.0), m(-1.0, 0.0)),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn display_shows_the_warning() {
    let x = [0.07, 120.0, 0.35, 0.013];
    let p = manning_loss_propagate(x, [0.0, 0.0, 0.2, 0.0], None).unwrap()[0]
        .available()
        .unwrap();
    let u = Output::Available(p).into_uncertain().available().unwrap();
    assert!(format!("{u}").contains("near_limit: diameter"));
}

/// Replays `tests/data/uncertain_reference.tsv` (mpmath, `tools/oracle/uncertain_reference.py`):
/// the gradient of each output, with exact inputs, agrees at 1e-9 relative.
#[test]
fn reference_rows_agree_with_mpmath() {
    let text = include_str!("data/uncertain_reference.tsv");
    let list = |s: &str| -> Vec<f64> { s.split(',').map(|v| v.parse().unwrap()).collect() };
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        let k: usize = c[1].parse().unwrap();
        let (x, want) = (list(c[2]), list(c[3]));
        let got: Vec<f64> = match c[0] {
            "hazen_williams_resistance" => {
                let r = hazen_williams_resistance_propagate([x[0], x[1], x[2]], [0.0; 3], None);
                r.unwrap().gradient.to_vec()
            }
            "hazen_williams_loss" => {
                let o = hazen_williams_loss_propagate([x[0], x[1], x[2], x[3]], [0.0; 4], None);
                o.unwrap()[k].available().unwrap().gradient.to_vec()
            }
            "manning_loss" => {
                let o = manning_loss_propagate([x[0], x[1], x[2], x[3]], [0.0; 4], None);
                o.unwrap()[k].available().unwrap().gradient.to_vec()
            }
            "emitter_flow" => {
                let o = emitter_flow_propagate([x[0], x[1], x[2]], [0.0; 3], None);
                o.unwrap()[k].available().unwrap().gradient.to_vec()
            }
            other => panic!("unknown function {other}"),
        };
        for (g, w) in got.iter().zip(&want) {
            assert!(close(*g, *w, 1e-9), "{} k {k}: {g} {w}", c[0]);
        }
        rows += 1;
    }
    assert!(rows > 0);
}

/// A fixed-seed generator of standard normal numbers (linear congruence and Box-Muller).
struct Normal(u64);

impl Normal {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn next(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

/// The first point of a function in the reference file.
fn first_point(name: &str) -> Vec<f64> {
    let text = include_str!("data/uncertain_reference.tsv");
    let line = text.lines().find(|l| l.starts_with(name)).unwrap();
    line.split('\t')
        .nth(2)
        .unwrap()
        .split(',')
        .map(|v| v.parse().unwrap())
        .collect()
}

type PropFn<const N: usize> = dyn Fn([f64; N], [f64; N], Option<&[[f64; N]; N]>) -> f64;

/// Standard deviation of `f` with each input drawn with 1 percent of its value; inputs 1 and 2
/// are linked with the correlation `r`. Returns it with the `std_dev` of `_propagate`.
fn mc<const N: usize>(
    x: [f64; N],
    r: f64,
    f: &dyn Fn(&[f64; N]) -> f64,
    prop: &PropFn<N>,
) -> (f64, f64) {
    let sd: [f64; N] = x.map(|v| 0.01 * v.abs());
    let mut corr = [[0.0; N]; N];
    for (i, row) in corr.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    corr[1][2] = r;
    corr[2][1] = r;
    let mut rng = Normal(12345);
    let n = 40000_i32;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let mut z = [0.0; N];
        for v in &mut z {
            *v = rng.next();
        }
        z[2] = r * z[1] + (1.0 - r * r).sqrt() * z[2];
        let mut p = x;
        for i in 0..N {
            p[i] += sd[i] * z[i];
        }
        let y = f(&p);
        s += y;
        s2 += y * y;
    }
    let mean = s / f64::from(n);
    let mc_sd = (s2 / f64::from(n) - mean * mean).sqrt();
    (mc_sd, prop(x, sd, Some(&corr)))
}

#[test]
fn monte_carlo_agrees_for_five_functions_one_with_linked_inputs() {
    let x = first_point("hazen_williams_loss");
    let a = [x[0], x[1], x[2], x[3]];
    let hw = |p: &[f64; 4]| hazen_williams_loss(p[0], p[1], p[2], p[3]).unwrap()[0];
    let hw_p = |x, s, c: Option<&[[f64; 4]; 4]>| {
        hazen_williams_loss_propagate(x, s, c).unwrap()[0]
            .available()
            .unwrap()
            .std_dev
    };
    let x = first_point("manning_loss");
    let b = [x[0], x[1], x[2], x[3]];
    let mn = |p: &[f64; 4]| manning_loss(p[0], p[1], p[2], p[3]).unwrap()[0];
    let mn_p = |x, s, c: Option<&[[f64; 4]; 4]>| {
        manning_loss_propagate(x, s, c).unwrap()[0]
            .available()
            .unwrap()
            .std_dev
    };
    let x = first_point("hazen_williams_resistance");
    let c = [x[0], x[1], x[2]];
    let rs = |p: &[f64; 3]| hazen_williams_resistance(p[0], p[1], p[2]).unwrap();
    let rs_p = |x, s, c: Option<&[[f64; 3]; 3]>| {
        hazen_williams_resistance_propagate(x, s, c)
            .unwrap()
            .std_dev
    };
    let x = first_point("emitter_flow");
    let d = [x[0], x[1], x[2]];
    let em = |p: &[f64; 3]| emitter_flow(p[0], p[1], p[2]).unwrap()[0];
    let em_p = |x, s, c: Option<&[[f64; 3]; 3]>| {
        emitter_flow_propagate(x, s, c).unwrap()[0]
            .available()
            .unwrap()
            .std_dev
    };
    let slope = |p: &[f64; 4]| manning_loss(p[0], p[1], p[2], p[3]).unwrap()[1];
    let sl_p = |x, s, c: Option<&[[f64; 4]; 4]>| {
        manning_loss_propagate(x, s, c).unwrap()[1]
            .available()
            .unwrap()
            .std_dev
    };
    let cases = [
        mc(a, 0.0, &hw, &hw_p),
        mc(a, 0.6, &hw, &hw_p),
        mc(b, 0.0, &mn, &mn_p),
        mc(c, 0.0, &rs, &rs_p),
        mc(d, 0.0, &em, &em_p),
        mc(b, 0.0, &slope, &sl_p),
    ];
    for (i, (m, u)) in cases.iter().enumerate() {
        assert!(*u >= 0.99 * m && *u <= 1.05 * m, "case {i}: {u} vs {m}");
    }
}

#[test]
fn minor_loss_u_bits_exact_and_gradient() {
    use ricemath_fluid_network::{minor_loss, minor_loss_propagate, minor_loss_u};
    let x = [0.05_f64, 0.2, 1.5];
    let plain = minor_loss(x[0], x[1], x[2]).unwrap();
    let out = minor_loss_u(
        Measured::exact(x[0]),
        Measured::exact(x[1]),
        Measured::exact(x[2]),
    )
    .unwrap();
    for (o, p) in out.iter().zip(plain) {
        let r = o.available().unwrap();
        assert_eq!(r.value.to_bits(), p.to_bits());
        assert_eq!(r.std_dev, 0.0);
    }
    let f = |v: &[f64; 3]| minor_loss(v[0], v[1], v[2]).unwrap();
    let prop = |v: &[f64; 3], s: &[f64; 3]| minor_loss_propagate(*v, *s, None).unwrap();
    check_grads(&f, &prop, x);
    check_grads(&f, &prop, [-0.05, 0.2, 1.5]);
    // q near 0 with a spread: head corner with warning, slope unavailable.
    let near = minor_loss_u(
        Measured::new(0.0, 0.001).unwrap(),
        Measured::exact(0.2),
        Measured::exact(1.5),
    )
    .unwrap();
    assert!(near[0].available().is_some());
    assert!(near[1].available().is_none());
}

//! Mutation tests for `src/darcy.rs` (mutants row 6).
//!
//! All 17 mutants of this row are equivalent; `docs/mutants/6-gga-darcy.md` gives the
//! reasons. These tests pin the facts that those reasons use: the Colebrook Newton loop
//! ends with `done` true, `w > 0` and `y > 0` for checked inputs.
use ricemath_fluid_network::darcy::colebrook_friction_factor;

/// Reynolds numbers from the lower limit 4000 up to the largest finite value, in
/// steps of a fixed factor, then the largest finite value itself.
fn sweep(step: f64, max: f64) -> impl Iterator<Item = f64> {
    let mut re = 4000.0_f64;
    core::iter::from_fn(move || {
        let now = re;
        re *= step;
        (now < max).then_some(now)
    })
    .chain(core::iter::once(max))
}

const ROUGHNESS: [f64; 9] = [0.0, 1e-12, 1e-8, 1e-6, 1e-4, 1e-2, 0.05, 0.5, 1.0];

#[test]
fn colebrook_converges_over_the_whole_input_range_f64() {
    // Given each checked Reynolds number from 4000 to f64::MAX and roughness in [0, 1],
    // when the Colebrook factor is computed, then it is Ok with f > 0 and slope <= 0.
    // A NoConvergence end (done == false) would be needed to see the `||` to `&&`
    // mutants of the convergence test.
    for re in sweep(1.19, f64::MAX) {
        for rel in ROUGHNESS {
            let result = colebrook_friction_factor(re, rel);
            let Ok([f, slope]) = result else {
                panic!("re {re:e} rel {rel}: {result:?}");
            };
            assert!(f > 0.0 && slope <= 0.0, "re {re:e} rel {rel}: {f} {slope}");
        }
    }
}

#[test]
fn colebrook_converges_over_the_whole_input_range_f32() {
    // Given each checked Reynolds number from 4000 to f32::MAX and roughness in [0, 1],
    // when the Colebrook factor is computed in f32, then it is Ok with f > 0.
    let mut res = vec![4000.0_f32];
    while let Some(&last) = res.last().filter(|&&r| r < f32::MAX / 1.02) {
        res.push(last * 1.02);
    }
    res.push(f32::MAX);
    for re in res {
        for rel in [0.0_f32, 1e-12, 1e-8, 1e-6, 1e-4, 1e-2, 0.05, 0.5, 1.0] {
            let result = colebrook_friction_factor(re, rel);
            let Ok([f, slope]) = result else {
                panic!("re {re:e} rel {rel}: {result:?}");
            };
            assert!(f > 0.0 && slope <= 0.0, "re {re:e} rel {rel}: {f} {slope}");
        }
    }
}

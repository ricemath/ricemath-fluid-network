//! Tests that catch mutants of `src/darcy.rs`; the list is in `docs/mutants/7-gga-darcy.md`.

use ricemath_fluid_network::darcy::churchill_friction_factor;

#[test]
fn churchill_f32_stays_close_to_the_f64_value() {
    // Given inputs where the quotient `1/w` gives a good f32 result, when the f32 factor is
    // compared with the f64 factor rounded to f32, then they differ by at most 2 ulps. The
    // product `w` in place of `1/w` moves each of these results by 5 ulps or more.
    for (re, rel) in [
        (79_100.0_f32, 0.0_f32),
        (91_700.0, 0.0001),
        (26_000.0, 0.001),
    ] {
        let narrow = churchill_friction_factor(re, rel).unwrap();
        let wide = churchill_friction_factor(f64::from(re), f64::from(rel)).unwrap();
        let ulps = narrow.to_bits().abs_diff((wide as f32).to_bits());
        assert!(ulps <= 2, "re {re}, rel {rel}: {ulps} ulps");
    }
}

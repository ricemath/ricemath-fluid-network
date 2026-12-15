//! Given the vector kernel and the forced scalar kernel, both give the bits of the scalar functions.
#![cfg(feature = "simd")]

use ricemath_fluid_network::{
    Error, Float, batch_kernel, force_scalar_kernel, minor_loss, minor_loss_batch, reynolds,
    reynolds_batch,
};

/// A small deterministic generator of inputs in `[-1, 3)` with some bad lanes.
fn inputs<T: Float>(n: usize, seed: u64) -> [Vec<T>; 3] {
    let mut state = seed;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let unit = f64::from(u32::try_from(state >> 40).unwrap_or(0)) / f64::from(1_u32 << 24);
        let value = unit * 4.0 - 1.0;
        match state % 17 {
            0 => f64::NAN,
            1 => f64::INFINITY,
            2 => 0.0,
            3 => 1e300,
            _ => value,
        }
    };
    [0, 1, 2].map(|_| (0..n).map(|_| T::from_f64(next())).collect())
}

fn check<T: Float>(bits: impl Fn(T) -> u64 + Copy) {
    let same = |a: Result<T, Error>, b: Result<T, Error>| {
        assert_eq!(a.map(bits), b.map(bits));
    };
    for n in [0, 1, 3, 4, 7, 8, 9, 63, 64, 65, 200, 1000] {
        let [q, d, k] = inputs::<T>(n, 7 + n as u64);
        let mut out = vec![Err(Error::NoValue { reason: "sentinel" }); n];
        reynolds_batch(&q, &d, &k, &mut out).unwrap();
        for i in 0..n {
            same(out[i], reynolds(q[i], d[i], k[i]));
        }
        let mut out = vec![Ok([T::ZERO; 2]); n];
        minor_loss_batch(&q, &d, &k, &mut out).unwrap();
        for i in 0..n {
            let want = minor_loss(q[i], d[i], k[i]).map(|v| v.map(bits));
            assert_eq!(out[i].map(|v| v.map(bits)), want);
        }
    }
}

#[test]
fn vector_and_forced_scalar_kernels_have_scalar_bits() {
    force_scalar_kernel(false);
    check::<f64>(f64::to_bits);
    check::<f32>(|x| u64::from(x.to_bits()));
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    check::<f64>(f64::to_bits);
    check::<f32>(|x| u64::from(x.to_bits()));
    force_scalar_kernel(false);
}

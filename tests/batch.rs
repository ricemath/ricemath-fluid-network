//! Given scalar fixture rows, batch calls preserve bits and lane errors.
mod common;

use core::convert::identity;

use ricemath_fluid_network::{
    BatchError, Error, Float, batch_kernel, minor_loss, minor_loss_batch, reynolds, reynolds_batch,
};

#[cfg(target_arch = "x86_64")]
fn has_avx2() -> bool {
    is_x86_feature_detected!("avx2")
}

#[cfg(not(target_arch = "x86_64"))]
fn has_avx2() -> bool {
    false
}

macro_rules! batch_tests {
    ($name:ident, $scalar:ident, $batch:ident, $offset:expr, $third:literal, $convert:expr) => {
        mod $name {
            use super::*;
            fn check<T: Float, B: PartialEq + core::fmt::Debug>(bits: impl Fn(T) -> B + Copy) {
                let avx2 = cfg!(feature = "simd") && has_avx2();
                let neon = cfg!(all(feature = "simd", target_arch = "aarch64"));
                let expected = if avx2 {
                    "avx2"
                } else if neon {
                    "neon"
                } else {
                    "scalar"
                };
                assert_eq!(batch_kernel(), expected);
                let rows: Vec<_> = common::rows::<T>()
                    .into_iter()
                    .filter(|r| r.function == stringify!($scalar))
                    .collect();
                assert!(!rows.is_empty());
                for start in 0..rows.len() {
                    for n in [0, 1, 63, 64, 65, 200] {
                        let inputs: Vec<_> = rows
                            .iter()
                            .cycle()
                            .skip(start)
                            .take(n)
                            .map(|r| [0, 1, 2].map(|i| T::from_f64(r.args[$offset + i])))
                            .collect();
                        let x: Vec<_> = inputs.iter().map(|a| a[0]).collect();
                        let y: Vec<_> = inputs.iter().map(|a| a[1]).collect();
                        let z: Vec<_> = inputs.iter().map(|a| a[2]).collect();
                        let mut out = vec![Err(Error::NoValue { reason: "sentinel" }); n];
                        $batch(&x, &y, &z, &mut out).unwrap();
                        for (lane, [x, y, z]) in out.into_iter().zip(inputs) {
                            assert_eq!(
                                lane.map(|v| ($convert)(v).map(bits)),
                                $scalar(x, y, z).map(|v| ($convert)(v).map(bits))
                            );
                        }
                    }
                }
                // Given one bad lane, other lanes still return their scalar results.
                for bad in [T::from_f64(f64::NAN), T::from_f64(f64::INFINITY), -T::ONE] {
                    for index in [0, 63, 64, 199] {
                        let x = [T::from_f64(0.01); 200];
                        let mut y = [T::from_f64(0.3); 200];
                        y[index] = bad;
                        let z = [T::ONE; 200];
                        let mut out = [Err(Error::NoValue { reason: "sentinel" }); 200];
                        $batch(&x, &y, &z, &mut out).unwrap();
                        for i in 0..200 {
                            assert_eq!(
                                out[i].map(|v| ($convert)(v).map(bits)),
                                $scalar(x[i], y[i], z[i]).map(|v| ($convert)(v).map(bits))
                            );
                        }
                    }
                }
                // Given any unequal lengths, reject the first mismatch without writes.
                for lengths in 0..256_usize {
                    let [nx, ny, nz, no] = [0, 2, 4, 6].map(|shift| (lengths >> shift) % 4);
                    let Some((name, actual)) = [("diameter", ny), ($third, nz), ("output", no)]
                        .into_iter()
                        .find(|(_, n)| *n != nx)
                    else {
                        continue;
                    };
                    let x = vec![T::from_f64(0.1); nx];
                    let y = vec![T::from_f64(0.3); ny];
                    let z = vec![T::ONE; nz];
                    let sentinel = $scalar(T::from_f64(0.1), T::from_f64(0.3), T::ONE);
                    let mut out = vec![sentinel; no];
                    assert_eq!(
                        $batch(&x, &y, &z, &mut out),
                        Err(BatchError::Length {
                            name,
                            expected: nx,
                            actual
                        })
                    );
                    assert_eq!(out, vec![sentinel; no]);
                }
                reference_routes::<T>();
            }
            fn reference_routes<T: Float>() {
                // Reuse independent O/X/P checks with a one-lane batch adapter.
                let report = common::replay::<T, _>(stringify!($scalar), |a| {
                    let mut out = [Err(Error::NoValue { reason: "sentinel" })];
                    $batch(
                        &a[$offset..$offset + 1],
                        &a[$offset + 1..$offset + 2],
                        &a[$offset + 2..$offset + 3],
                        &mut out,
                    )
                    .unwrap();
                    out[0].map(|v| {
                        common::at(($convert)(v), if $offset == 0 { T::ZERO } else { a[0] })
                    })
                });
                assert!(report.counts().0 > 0);
            }
            #[test]
            fn f64_bits_errors_lengths_and_routes() {
                check(f64::to_bits);
            }
            #[test]
            fn f32_bits_errors_lengths_and_routes() {
                check(f32::to_bits);
            }
        }
    };
}

batch_tests!(reynolds, reynolds, reynolds_batch, 0, "viscosity", |v| [v]);
batch_tests!(minor, minor_loss, minor_loss_batch, 1, "k", identity);

//! Given scalar fixture rows, batch calls preserve bits and lane errors.
mod common;

use ricemath_fluid_network::{
    BatchError, Error, Float, batch_kernel, minor_loss, minor_loss_batch, reynolds, reynolds_batch,
};

macro_rules! batch_tests {
    ($name:ident, $ty:ty) => {
        mod $name {
            use super::*;
            #[test]
            fn fixture_bits() {
                assert_eq!(batch_kernel(), "scalar");
                for function in ["reynolds", "minor_loss"] {
                    let rows: Vec<_> = common::rows::<$ty>()
                        .into_iter()
                        .filter(|r| r.function == function)
                        .collect();
                    assert!(!rows.is_empty());
                    for row in &rows {
                        let a: Vec<_> = row.args.iter().copied().map(<$ty>::from_f64).collect();
                        let offset = usize::from(function == "minor_loss");
                        for n in [0, 1, 63, 64, 65, 200] {
                            let (x, y, z) = (
                                vec![a[offset]; n],
                                vec![a[offset + 1]; n],
                                vec![a[offset + 2]; n],
                            );
                            if function == "reynolds" {
                                let mut out = vec![Err(Error::NoValue { reason: "sentinel" }); n];
                                reynolds_batch(&x, &y, &z, &mut out).unwrap();
                                for lane in out {
                                    assert_eq!(
                                        lane.map(<$ty>::to_bits),
                                        reynolds(a[offset], a[offset + 1], a[offset + 2])
                                            .map(<$ty>::to_bits)
                                    );
                                }
                            } else {
                                let mut out = vec![Err(Error::NoValue { reason: "sentinel" }); n];
                                minor_loss_batch(&x, &y, &z, &mut out).unwrap();
                                for lane in out {
                                    assert_eq!(
                                        lane.map(|v| v.map(<$ty>::to_bits)),
                                        minor_loss(a[offset], a[offset + 1], a[offset + 2])
                                            .map(|v| v.map(<$ty>::to_bits))
                                    );
                                }
                            }
                        }
                    }
                }
            }
            #[test]
            fn isolated_bad_lanes() {
                // Given one bad lane, other lanes still return their scalar results.
                for bad in [<$ty>::NAN, <$ty>::INFINITY, -1.0] {
                    for index in [0, 63, 64, 199] {
                        let x = [0.01; 200];
                        let mut y = [0.3; 200];
                        y[index] = bad;
                        let z = [1.0; 200];
                        let mut re = [Err(Error::NoValue { reason: "sentinel" }); 200];
                        let mut loss = [Err(Error::NoValue { reason: "sentinel" }); 200];
                        reynolds_batch(&x, &y, &z, &mut re).unwrap();
                        minor_loss_batch(&x, &y, &z, &mut loss).unwrap();
                        for i in 0..200 {
                            assert_eq!(
                                re[i].map(<$ty>::to_bits),
                                reynolds(x[i], y[i], z[i]).map(<$ty>::to_bits)
                            );
                            assert_eq!(
                                loss[i].map(|v| v.map(<$ty>::to_bits)),
                                minor_loss(x[i], y[i], z[i]).map(|v| v.map(<$ty>::to_bits))
                            );
                        }
                    }
                }
            }
            #[test]
            fn wrong_lengths_preserve_output() {
                // Given any wrong slice length, no output lane is written.
                for lens in [[1, 2, 2, 2], [2, 1, 2, 2], [2, 2, 1, 2], [2, 2, 2, 1]] {
                    let x = vec![0.1; lens[0]];
                    let y = vec![0.3; lens[1]];
                    let z = vec![1.0; lens[2]];
                    let mut re = vec![Ok(123.0); lens[3]];
                    let mut loss = vec![Ok([123.0; 2]); lens[3]];
                    let er = reynolds_batch::<$ty>(&x, &y, &z, &mut re).unwrap_err();
                    let el = minor_loss_batch::<$ty>(&x, &y, &z, &mut loss).unwrap_err();
                    let (name, actual) = if lens[1] != lens[0] {
                        ("diameter", lens[1])
                    } else if lens[2] != lens[0] {
                        ("third", lens[2])
                    } else {
                        ("output", lens[3])
                    };
                    assert_eq!(
                        er,
                        BatchError::Length {
                            name: if name == "third" { "viscosity" } else { name },
                            expected: lens[0],
                            actual
                        }
                    );
                    assert_eq!(
                        el,
                        BatchError::Length {
                            name: if name == "third" { "k" } else { name },
                            expected: lens[0],
                            actual
                        }
                    );
                    assert_eq!(re, vec![Ok(123.0); lens[3]]);
                    assert_eq!(loss, vec![Ok([123.0; 2]); lens[3]]);
                }
            }
            #[test]
            fn independent_reference_routes() {
                // Reuse independent O/X/P checks with a one-lane batch adapter.
                let re = common::replay::<$ty, _>("reynolds", |a| {
                    let mut out = [Err(Error::NoValue { reason: "sentinel" })];
                    reynolds_batch(&a[0..1], &a[1..2], &a[2..3], &mut out).unwrap();
                    out[0]
                });
                let loss = common::replay::<$ty, _>("minor_loss", |a| {
                    let mut out = [Err(Error::NoValue { reason: "sentinel" })];
                    minor_loss_batch(&a[1..2], &a[2..3], &a[3..4], &mut out).unwrap();
                    out[0].map(|v| common::at(v, a[0]))
                });
                assert!(re.counts().0 > 0 && loss.counts().0 > 0);
            }
        }
    };
}

batch_tests!(fixture_bits_errors_and_lengths_f64, f64);
batch_tests!(fixture_bits_errors_and_lengths_f32, f32);

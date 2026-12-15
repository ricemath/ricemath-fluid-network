//! NEON lane arithmetic. Each lane does the scalar operations in the scalar
//! order. There is no fused multiply-add and no reordered sum.
#![expect(
    unsafe_code,
    reason = "NEON loads and stores and slice casts need unsafe code"
)]

use core::arch::aarch64::{
    float32x4_t, float64x2_t, vabsq_f32, vabsq_f64, vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64,
    vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64, vst1q_f32, vst1q_f64,
};
use core::mem::size_of;
use core::slice::{from_raw_parts, from_raw_parts_mut};

use super::Op;
use crate::Float;
use crate::model::GRAVITY;

/// View a slice of `T` as `U`. Callers use equal sizes of `f32` or `f64`.
fn cast<T: Float, U>(x: &[T]) -> &[U] {
    assert_eq!(size_of::<T>(), size_of::<U>());
    // SAFETY: `Float` is sealed to `f32` and `f64`; the sizes are equal and both types
    // have the same alignment, so the pointer and length stay valid for `U`.
    unsafe { from_raw_parts(x.as_ptr().cast::<U>(), x.len()) }
}

/// View a mutable slice of `T` as `U`; see `cast`.
fn cast_mut<T: Float, U>(x: &mut [T]) -> &mut [U] {
    assert_eq!(size_of::<T>(), size_of::<U>());
    // SAFETY: as in `cast`; the borrow is unique and the lifetime is the same.
    unsafe { from_raw_parts_mut(x.as_mut_ptr().cast::<U>(), x.len()) }
}

/// Convert a constant of `T` to `U` with the same bits.
fn conv<T: Float, U: Copy + Default>(x: T) -> U {
    cast::<T, U>(core::slice::from_ref(&x))
        .first()
        .copied()
        .unwrap_or_default()
}

macro_rules! kernel {
    ($name:ident, $t:ty, $v:ty, $w:expr, $set1:ident, $load:ident, $store:ident, $mul:ident,
     $div:ident, $abs:ident) => {
        mod $name {
            use super::*;

            #[target_feature(enable = "neon")]
            fn load(x: &[$t; $w]) -> $v {
                // SAFETY: `x` holds `$w` readable values and the load needs no alignment.
                unsafe { $load(x.as_ptr()) }
            }

            #[target_feature(enable = "neon")]
            fn store(x: $v, out: &mut [$t; $w]) {
                // SAFETY: `out` holds room for `$w` values and the store needs no alignment.
                unsafe { $store(out.as_mut_ptr(), x) }
            }

            #[target_feature(enable = "neon")]
            fn run(op: Op, [q, d, k]: [&[$t]; 3], [o0, o1]: [&mut [$t]; 2], c: [$t; 4]) -> usize {
                let [pi, four, two, g] = c.map(|x| $set1(x));
                let mut done = 0;
                let lanes = q
                    .chunks_exact($w)
                    .zip(d.chunks_exact($w))
                    .zip(k.chunks_exact($w));
                for (((q, d), k), (o0, o1)) in
                    lanes.zip(o0.chunks_exact_mut($w).zip(o1.chunks_exact_mut($w)))
                {
                    let (Ok(q), Ok(d), Ok(k), Ok(o0), Ok(o1)) = (
                        <&[$t; $w]>::try_from(q),
                        <&[$t; $w]>::try_from(d),
                        <&[$t; $w]>::try_from(k),
                        <&mut [$t; $w]>::try_from(o0),
                        <&mut [$t; $w]>::try_from(o1),
                    ) else {
                        break;
                    };
                    let (q, d, k) = (load(q), load(d), load(k));
                    let area = $div($mul($mul(pi, d), d), four);
                    match op {
                        Op::Reynolds => {
                            let v = $div($abs(q), area);
                            store($div($mul(v, d), k), o0);
                        }
                        Op::Minor => {
                            let v = $div(q, area);
                            let a = $abs(v);
                            store($div($mul(k, $mul(v, a)), $mul(two, g)), o0);
                            store($div($mul(k, a), $mul(g, area)), o1);
                        }
                    }
                    done += $w;
                }
                done
            }

            pub(super) fn go<T: Float>(op: Op, i: [&[T]; 3], o: [&mut [T]; 2]) -> usize {
                let [q, d, k] = i.map(cast::<T, $t>);
                let [o0, o1] = o.map(cast_mut::<T, $t>);
                let c = [T::PI, T::from_f64(4.0), T::TWO, T::from_f64(GRAVITY)];
                let c = c.map(conv::<T, $t>);
                // SAFETY: NEON is part of every ARM64 processor.
                unsafe { run(op, [q, d, k], [o0, o1], c) }
            }
        }
    };
}

kernel!(
    f64s,
    f64,
    float64x2_t,
    2,
    vdupq_n_f64,
    vld1q_f64,
    vst1q_f64,
    vmulq_f64,
    vdivq_f64,
    vabsq_f64
);
kernel!(
    f32s,
    f32,
    float32x4_t,
    4,
    vdupq_n_f32,
    vld1q_f32,
    vst1q_f32,
    vmulq_f32,
    vdivq_f32,
    vabsq_f32
);

/// Compute the lanes in whole vectors; return the number of lanes written.
pub(super) fn compute<T: Float>(op: Op, i: [&[T]; 3], o: [&mut [T]; 2]) -> usize {
    if size_of::<T>() == 8 {
        f64s::go(op, i, o)
    } else {
        f32s::go(op, i, o)
    }
}

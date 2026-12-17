//! NEON lane arithmetic. Each lane does the scalar operations in the scalar
//! order. There is no fused multiply-add and no reordered sum.
//! Vectors are built and read lane by lane, so no unsafe code is necessary.

use core::arch::aarch64::{
    float32x4_t, float64x2_t, vabsq_f32, vabsq_f64, vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64,
    vgetq_lane_f32, vgetq_lane_f64, vmulq_f32, vmulq_f64, vsetq_lane_f32, vsetq_lane_f64,
};
use core::mem::size_of;

use super::Op;
use crate::Float;
use crate::model::GRAVITY;

/// Convert between `T` and the lane type with the same bits. Callers use types of
/// equal size, so the round trip through `f64` is exact.
fn conv<T: Float, U: Float>(x: T) -> U {
    U::from_f64(x.to_f64())
}

#[target_feature(enable = "neon")]
fn load_f64(x: [f64; 2]) -> float64x2_t {
    let [a, b] = x;
    vsetq_lane_f64::<1>(b, vdupq_n_f64(a))
}

#[target_feature(enable = "neon")]
fn store_f64(x: float64x2_t) -> [f64; 2] {
    [vgetq_lane_f64::<0>(x), vgetq_lane_f64::<1>(x)]
}

#[target_feature(enable = "neon")]
fn load_f32(x: [f32; 4]) -> float32x4_t {
    let [a, b, c, d] = x;
    let v = vsetq_lane_f32::<1>(b, vdupq_n_f32(a));
    vsetq_lane_f32::<3>(d, vsetq_lane_f32::<2>(c, v))
}

#[target_feature(enable = "neon")]
fn store_f32(x: float32x4_t) -> [f32; 4] {
    [
        vgetq_lane_f32::<0>(x),
        vgetq_lane_f32::<1>(x),
        vgetq_lane_f32::<2>(x),
        vgetq_lane_f32::<3>(x),
    ]
}

macro_rules! kernel {
    ($name:ident, $t:ty, $v:ty, $w:expr, $set1:ident, $load:ident, $store:ident, $mul:ident,
     $div:ident, $abs:ident) => {
        mod $name {
            use super::*;

            #[target_feature(enable = "neon")]
            fn run<T: Float>(
                op: Op,
                [q, d, k]: [&[T]; 3],
                [o0, o1]: [&mut [T]; 2],
                c: [T; 4],
            ) -> usize {
                let [pi, four, two, g] = c.map(|x| $set1(conv::<T, $t>(x)));
                let mut done = 0;
                let lanes = q
                    .chunks_exact($w)
                    .zip(d.chunks_exact($w))
                    .zip(k.chunks_exact($w));
                for (((q, d), k), (o0, o1)) in
                    lanes.zip(o0.chunks_exact_mut($w).zip(o1.chunks_exact_mut($w)))
                {
                    let (Ok(q), Ok(d), Ok(k), Ok(o0), Ok(o1)) = (
                        <&[T; $w]>::try_from(q),
                        <&[T; $w]>::try_from(d),
                        <&[T; $w]>::try_from(k),
                        <&mut [T; $w]>::try_from(o0),
                        <&mut [T; $w]>::try_from(o1),
                    ) else {
                        break;
                    };
                    let [q, d, k] = [q, d, k].map(|x| $load(x.map(conv::<T, $t>)));
                    let area = $div($mul($mul(pi, d), d), four);
                    match op {
                        Op::Reynolds => {
                            let v = $div($abs(q), area);
                            *o0 = $store($div($mul(v, d), k)).map(conv::<$t, T>);
                        }
                        Op::Minor => {
                            let v = $div(q, area);
                            let a = $abs(v);
                            *o0 =
                                $store($div($mul(k, $mul(v, a)), $mul(two, g))).map(conv::<$t, T>);
                            *o1 = $store($div($mul(k, a), $mul(g, area))).map(conv::<$t, T>);
                        }
                    }
                    done += $w;
                }
                done
            }

            pub(super) fn go<T: Float>(op: Op, i: [&[T]; 3], o: [&mut [T]; 2]) -> usize {
                let c = [T::PI, T::from_f64(4.0), T::TWO, T::from_f64(GRAVITY)];
                // NEON is part of the ARM64 target, so this call is safe.
                run(op, i, o, c)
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
    load_f64,
    store_f64,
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
    load_f32,
    store_f32,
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

//! NEON lane arithmetic. Each lane does the scalar operations in the scalar
//! order. There is no fused multiply-add and no reordered sum.
//! NEON is part of the ARM64 target, so the compiler makes the vector
//! instructions from these loops and no unsafe code is necessary.

use core::mem::size_of;

use super::Op;
use crate::Float;
use crate::model::GRAVITY;

/// Compute the first `n` lanes, where `n` is a whole number of vectors of `W` lanes.
fn run<T: Float, const W: usize>(op: Op, [q, d, k]: [&[T]; 3], [o0, o1]: [&mut [T]; 2]) -> usize {
    let [pi, four, two, g] = [T::PI, T::from_f64(4.0), T::TWO, T::from_f64(GRAVITY)];
    let len = q
        .len()
        .min(d.len())
        .min(k.len())
        .min(o0.len())
        .min(o1.len());
    let done = len - len % W;
    let lanes = q.iter().zip(d).zip(k).take(done);
    match op {
        Op::Reynolds => {
            for (((&q, &d), &k), o0) in lanes.zip(o0) {
                let area = pi * d * d / four;
                let v = q.abs() / area;
                *o0 = v * d / k;
            }
        }
        Op::Minor => {
            for (((&q, &d), &k), (o0, o1)) in lanes.zip(o0.iter_mut().zip(o1)) {
                let area = pi * d * d / four;
                let v = q / area;
                let a = v.abs();
                *o0 = k * (v * a) / (two * g);
                *o1 = k * a / (g * area);
            }
        }
    }
    done
}

/// Compute the lanes in whole vectors; return the number of lanes written.
pub(super) fn compute<T: Float>(op: Op, i: [&[T]; 3], o: [&mut [T]; 2]) -> usize {
    if size_of::<T>() == 8 {
        run::<T, 2>(op, i, o)
    } else {
        run::<T, 4>(op, i, o)
    }
}

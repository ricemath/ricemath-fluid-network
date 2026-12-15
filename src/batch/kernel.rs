//! Lane kernel with bounded stack storage. Vector lanes only compute the
//! arithmetic; this code checks each lane and calls the scalar function for
//! any lane that is not valid, so every lane has the scalar bits.

use super::BatchError;
use crate::{Error, Float};

/// The lane arithmetic of a batch function.
#[derive(Clone, Copy)]
pub(crate) enum Op {
    /// `reynolds`: one output.
    Reynolds,
    /// `minor_loss`: two outputs.
    Minor,
}

/// True when the scalar function would accept these inputs and the raw outputs are finite.
fn valid<T: Float>(op: Op, [q, d, k]: [T; 3], [o0, o1]: [T; 2]) -> bool {
    let inputs = q.is_finite() && d.is_finite() && d > T::ZERO && k.is_finite();
    match op {
        Op::Reynolds => inputs && k > T::ZERO && o0.is_finite(),
        Op::Minor => inputs && k >= T::ZERO && o0.is_finite() && o1.is_finite(),
    }
}

pub(super) fn run<T: Float, V: Copy>(
    [q, second, third]: [&[T]; 3],
    [second_name, third_name]: [&'static str; 2],
    output: &mut [Result<V, Error>],
    scalar: impl Fn(T, T, T) -> Result<V, Error>,
    (op, build): (Op, impl Fn(T, T) -> V),
) -> Result<(), BatchError> {
    let expected = q.len();
    for (name, actual) in [
        (second_name, second.len()),
        (third_name, third.len()),
        ("output", output.len()),
    ] {
        if actual != expected {
            return Err(BatchError::Length {
                name,
                expected,
                actual,
            });
        }
    }
    let mut lanes = [Err(Error::NoValue {
        reason: "unused batch lane",
    }); 64];
    for (((q, second), third), output) in q
        .chunks(64)
        .zip(second.chunks(64))
        .zip(third.chunks(64))
        .zip(output.chunks_mut(64))
    {
        let mut raw = ([T::ZERO; 64], [T::ZERO; 64]);
        let done = fast(op, [q, second, third], &mut raw);
        let raw = raw.0.iter().zip(&raw.1).take(done);
        for (((((&q, &second), &third), lane), (&o0, &o1)), n) in q
            .iter()
            .zip(second)
            .zip(third)
            .zip(&mut lanes)
            .zip(raw.chain(core::iter::repeat((&T::ZERO, &T::ZERO))))
            .zip(0..)
        {
            *lane = if n < done && valid(op, [q, second, third], [o0, o1]) {
                Ok(build(o0, o1))
            } else {
                scalar(q, second, third)
            };
        }
        for (out, lane) in output.iter_mut().zip(&lanes) {
            *out = *lane;
        }
    }
    Ok(())
}

/// Fill raw outputs with the vector kernel; return the number of lanes written.
fn fast<T: Float>(op: Op, inputs: [&[T]; 3], raw: &mut ([T; 64], [T; 64])) -> usize {
    #[cfg(feature = "simd")]
    {
        crate::simd::compute(op, inputs, [&mut raw.0, &mut raw.1])
    }
    #[cfg(not(feature = "simd"))]
    {
        let _ = (op, inputs, raw);
        0
    }
}

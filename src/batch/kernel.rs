//! Scalar lane kernel with bounded stack storage.

use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float, V: Copy>(
    [q, second, third]: [&[T]; 3],
    [second_name, third_name]: [&'static str; 2],
    output: &mut [Result<V, Error>],
    scalar: impl Fn([T; 3]) -> Result<V, Error>,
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
        for (((&q, &second), &third), lane) in q.iter().zip(second).zip(third).zip(&mut lanes) {
            *lane = scalar([q, second, third]);
        }
        for (out, lane) in output.iter_mut().zip(&lanes) {
            *out = *lane;
        }
    }
    Ok(())
}

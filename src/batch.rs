//! Slice APIs with scalar results and independent errors for each lane.
//!
//! All input and output slices must have the length of `q`. Length checks run
//! in signature order before any output is written. Empty slices are valid.
//! Each output is the exact result of the corresponding scalar call.

mod kernel;

use core::fmt;

use crate::{Error, Float, minor_loss, reynolds};

/// A batch shape error. Scalar input errors are stored in the output lanes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice does not have the length of the first input slice.
    Length {
        /// The argument name.
        name: &'static str,
        /// The first input slice length.
        expected: usize,
        /// The length of this argument.
        actual: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length {
                name,
                expected,
                actual,
            } => {
                write!(f, "batch length {name}: expected {expected}, got {actual}")
            }
        }
    }
}

impl core::error::Error for BatchError {}

/// The active batch kernel name: `"scalar"`.
/// # Usage
/// Use this to identify the implementation that processes batch lanes.
/// # Examples
/// ```
/// assert_eq!(ricemath_fluid_network::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`reynolds_batch`], [`minor_loss_batch`].
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Reynolds numbers for independent flow, diameter and viscosity slices.
/// # Usage
/// Inputs have the units and rules of [`reynolds`]. Each output lane contains
/// its scalar value or scalar error. The function uses at most 64 stack lanes.
/// # Errors
/// Returns [`BatchError::Length`] for the first unequal slice length, checked
/// as `diameter`, `viscosity`, `output`. This leaves all output lanes unchanged.
/// # Examples
/// ```
/// use ricemath_fluid_network::{reynolds, reynolds_batch};
/// let mut out = [Ok(0.0); 1];
/// reynolds_batch(&[0.01_f64], &[0.3], &[1e-6], &mut out).unwrap();
/// assert_eq!(out[0], reynolds(0.01, 0.3, 1e-6));
/// ```
/// # See also
/// [`reynolds`], [`batch_kernel`].
pub fn reynolds_batch<T: Float>(
    q: &[T],
    diameter: &[T],
    viscosity: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        [q, diameter, viscosity],
        ["diameter", "viscosity"],
        output,
        |[q, d, v]| reynolds(q, d, v),
    )
}

/// Minor losses and flow derivatives for independent input slices.
/// # Usage
/// Inputs have the units and rules of [`minor_loss`]. Each output lane contains
/// `[h, dh/dq]` or its scalar error. The function uses at most 64 stack lanes.
/// # Errors
/// Returns [`BatchError::Length`] for the first unequal slice length, checked
/// as `diameter`, `k`, `output`. This leaves all output lanes unchanged.
/// # Examples
/// ```
/// use ricemath_fluid_network::{minor_loss, minor_loss_batch};
/// let mut out = [Ok([0.0; 2]); 1];
/// minor_loss_batch(&[0.01_f32], &[0.3], &[2.0], &mut out).unwrap();
/// assert_eq!(out[0], minor_loss(0.01, 0.3, 2.0));
/// ```
/// # See also
/// [`minor_loss`], [`batch_kernel`].
pub fn minor_loss_batch<T: Float>(
    q: &[T],
    diameter: &[T],
    k: &[T],
    output: &mut [Result<[T; 2], Error>],
) -> Result<(), BatchError> {
    kernel::run([q, diameter, k], ["diameter", "k"], output, |[q, d, k]| {
        minor_loss(q, d, k)
    })
}

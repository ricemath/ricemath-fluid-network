//! Slice APIs with scalar results and independent errors for each lane.
//!
//! All input and output slices must have the length of `q`. Length checks run
//! in signature order before any output is written. Empty slices are valid.
//! Each output is the exact scalar result. Stack storage holds at most 64 lanes.

mod kernel;

use core::fmt;

pub(crate) use kernel::Op;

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
        let Self::Length {
            name,
            expected,
            actual,
        } = self;
        write!(f, "batch length {name}: expected {expected}, got {actual}")
    }
}

impl core::error::Error for BatchError {}

/// Report the Rust batch implementation. Returns `"scalar"` without the `simd` feature. With
/// the `simd` feature on, returns `"avx2"` on x86-64 with AVX2, `"neon"` on ARM64, and
/// `"scalar"` otherwise.
///
/// The active batch kernel name: `"scalar"`, `"avx2"` or `"neon"`.
/// # Usage
/// Use this to identify the implementation that processes batch lanes.
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_fluid_network::batch_kernel()));
/// ```
/// # How it fits
/// It tells which kernel [`reynolds_batch`] and [`minor_loss_batch`] use.
/// # See also
/// [`reynolds_batch`], [`minor_loss_batch`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/batch.md#batch_kernel`
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if let Some(name) = crate::simd::name() {
        return name;
    }
    "scalar"
}

/// Calculate a Reynolds number for each flow, diameter and viscosity in slices. Pass a mutable
/// slice of `Result<T, Error>`. Units and input rules follow `reynolds`.
///
/// Reynolds numbers for independent flow, diameter and viscosity slices.
/// # Usage
/// Units and rules follow [`reynolds`]. Each lane stores its scalar result.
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
/// # How it fits
/// It does the work of [`reynolds`] for many pipes. [`batch_kernel`] names the code that runs
/// it.
/// # See also
/// [`reynolds`], [`batch_kernel`].
/// # References
/// - Same method as `reynolds`.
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
        reynolds,
        (Op::Reynolds, |a, _| a),
    )
}

/// Calculate a minor loss and its flow derivative for each flow, diameter and coefficient in
/// slices. Pass a mutable slice of `Result<[T; 2], Error>`. Units and input rules follow
/// `minor_loss`.
///
/// Minor losses and flow derivatives for independent input slices.
/// # Usage
/// Units and rules follow [`minor_loss`]. Each lane stores `[h, dh/dq]` or its scalar error.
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
/// # How it fits
/// It does the work of [`minor_loss`] for many fittings. [`batch_kernel`] names the code that
/// runs it.
/// # See also
/// [`minor_loss`], [`batch_kernel`].
/// # References
/// - Same method as `minor_loss`.
pub fn minor_loss_batch<T: Float>(
    q: &[T],
    diameter: &[T],
    k: &[T],
    output: &mut [Result<[T; 2], Error>],
) -> Result<(), BatchError> {
    kernel::run(
        [q, diameter, k],
        ["diameter", "k"],
        output,
        minor_loss,
        (Op::Minor, |a, b| [a, b]),
    )
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;

//! Run-time choice of the vector kernel. The scalar kernel is the definition.

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(target_arch = "aarch64")]
mod aarch64;

use core::sync::atomic::{AtomicBool, Ordering};

use crate::Float;

pub(crate) use crate::batch::Op;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Force the scalar kernel (`true`) or allow the vector kernel (`false`).
/// # Usage
/// Use this in tests to compare the vector kernel with the scalar kernel.
/// # Examples
/// ```
/// ricemath_fluid_network::force_scalar_kernel(true);
/// assert_eq!(ricemath_fluid_network::batch_kernel(), "scalar");
/// ricemath_fluid_network::force_scalar_kernel(false);
/// ```
/// # See also
/// [`batch_kernel`](crate::batch_kernel).
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/batch.md#force_scalar_kernel`
#[doc(hidden)]
pub fn force_scalar_kernel(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// The name of the vector kernel in use, or `None` for the scalar kernel.
pub(crate) fn name() -> Option<&'static str> {
    #[cfg(target_arch = "x86_64")]
    if !FORCE_SCALAR.load(Ordering::Relaxed) && x86_64::available() {
        return Some("avx2");
    }
    #[cfg(target_arch = "aarch64")]
    if !FORCE_SCALAR.load(Ordering::Relaxed) {
        return Some("neon");
    }
    None
}

/// Compute raw lane arithmetic for a leading part of the lanes. Returns the
/// number of lanes written. Lanes with invalid input hold unchecked values.
pub(crate) fn compute<T: Float>(op: Op, inputs: [&[T]; 3], outputs: [&mut [T]; 2]) -> usize {
    #[cfg(target_arch = "x86_64")]
    if name().is_some() {
        return x86_64::compute(op, inputs, outputs);
    }
    #[cfg(target_arch = "aarch64")]
    if name().is_some() {
        return aarch64::compute(op, inputs, outputs);
    }
    let _ = (op, inputs, outputs);
    0
}

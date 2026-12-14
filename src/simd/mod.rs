//! Run-time choice of the vector kernel. The scalar kernel is the definition.

#[cfg(target_arch = "x86_64")]
mod x86_64;

use core::sync::atomic::{AtomicBool, Ordering};

use crate::Float;

/// The lane arithmetic that a vector kernel computes.
#[derive(Clone, Copy)]
pub(crate) enum Op {
    /// `reynolds`: one output.
    Reynolds,
    /// `minor_loss`: two outputs.
    Minor,
}

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Force the scalar kernel (`true`) or allow the vector kernel (`false`).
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
    None
}

/// Compute raw lane arithmetic for a leading part of the lanes. Returns the
/// number of lanes written. Lanes with invalid input hold unchecked values.
pub(crate) fn compute<T: Float>(
    op: Op,
    inputs: [&[T]; 3],
    outputs: [&mut [T]; 2],
) -> usize {
    #[cfg(target_arch = "x86_64")]
    if name().is_some() {
        return x86_64::compute(op, inputs, outputs);
    }
    let _ = (op, inputs, outputs);
    0
}

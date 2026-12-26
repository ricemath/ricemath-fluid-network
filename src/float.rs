//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//!
//! Design point G1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `powf`, `ln`, `exp`,
//! `log10`) goes through the crate `libm`, so a function gives the same bits on every
//! platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The value of pi nearest in the type.
    const PI: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `self` to the power `y` (libm).
    #[must_use]
    fn powf(self, y: Self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, accurate for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The base-10 logarithm (libm).
    #[must_use]
    fn log10(self) -> Self;
    /// The exponential function (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// The largest integer value not greater than `self` (libm).
    #[must_use]
    fn floor(self) -> Self;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $m:ident { $sqrt:ident, $pow:ident, $ln:ident, $ln1p:ident, $log10:ident, $exp:ident, $floor:ident }) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$m::consts::PI;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                libm::$sqrt(self)
            }
            #[inline]
            fn powf(self, y: Self) -> Self {
                libm::$pow(self, y)
            }
            #[inline]
            fn ln(self) -> Self {
                libm::$ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                libm::$ln1p(self)
            }
            #[inline]
            fn log10(self) -> Self {
                libm::$log10(self)
            }
            #[inline]
            fn exp(self) -> Self {
                libm::$exp(self)
            }
            #[inline]
            fn floor(self) -> Self {
                libm::$floor(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
#[expect(
    clippy::cast_possible_truncation,
    reason = "narrowing to f32 is the purpose of this function, and core has no other f64 to f32 rounding conversion"
)]
fn f32_from_f64(v: f64) -> f32 {
    v as f32
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(
    f32,
    u32,
    f32_from_f64,
    f64::from,
    f32 {
        sqrtf,
        powf,
        logf,
        log1pf,
        log10f,
        expf,
        floorf
    }
);
impl_float!(
    f64,
    u64,
    f64_from_f64,
    f64_from_f64,
    f64 {
        sqrt,
        pow,
        log,
        log1p,
        log10,
        exp,
        floor
    }
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(2.25_f32), 1.5));
        assert!(same(Float::powf(2.0_f64, 10.0), 1024.0));
        assert!(same(Float::powf(9.0_f32, 0.5), 3.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::ln_1p(0.0_f32), 0.0));
        assert!(same(Float::ln_1p(1e-300_f64), 1e-300));
        assert!(same(Float::log10(1000.0_f64), 3.0));
        assert!(same(Float::log10(100.0_f32), 2.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::floor(-1.5_f64), -2.0));
        assert!(same(Float::floor(2.75_f32), 2.0));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f64 as Float>::from_f64(0.1), 0.1_f64));
        assert!(same(<f32 as Float>::to_f64(0.5_f32), 0.5));
        assert!(same(<f64 as Float>::PI, core::f64::consts::PI));
        assert!(same(<f32 as Float>::PI, core::f32::consts::PI));
        assert!(!Float::is_finite(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::MAX, f64::MAX));
        assert!(same(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(
            <f64 as Float>::ONE + <f64 as Float>::ZERO,
            <f64 as Float>::ONE
        ));
    }
}

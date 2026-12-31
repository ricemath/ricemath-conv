//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//!
//! Design point G1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `hypot`) goes through the
//! crate `libm`, so a function gives the same bits on every platform;
//! the sign and payload bits of a NaN are not part of this claim and can differ. The twiddle
//! factors of the FFT are computed in `f64` with `libm::sin` and `libm::cos` and rounded to the type
//! (`src/fft.rs`).

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    use crate::complex::Complex;

    pub trait Sealed: Sized {
        /// Hook for the vector kernels of one FFT stage: runs all butterflies of the stage with
        /// blocks of `m` values and returns true, or returns false and changes nothing.
        #[inline]
        fn stage(_d: &mut [Complex<Self>], _w: &[Complex<Self>], _m: usize, _inv: bool) -> bool {
            false
        }
    }
    impl Sealed for f32 {
        #[cfg(feature = "simd")]
        #[inline]
        fn stage(d: &mut [Complex<Self>], w: &[Complex<Self>], m: usize, inv: bool) -> bool {
            crate::simd::stage_f32(d, w, m, inv)
        }
    }
    impl Sealed for f64 {
        #[cfg(feature = "simd")]
        #[inline]
        fn stage(d: &mut [Complex<Self>], w: &[Complex<Self>], m: usize, inv: bool) -> bool {
            crate::simd::stage_f64(d, w, m, inv)
        }
    }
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
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// Converts a value to the real number type you need. Use it when a constant starts as an
    /// f64.
    ///
    /// **How it fits:** Use [`Float::to_f64`](crate::float::Float::to_f64) for the reverse conversion.
    /// [`Complex::new`](crate::complex::Complex::new) combines two converted real values. Read about
    /// [Floating-point
    /// rounding](https://en.wikipedia.org/wiki/Floating-point_arithmetic#Rounding_modes) on English
    /// Wikipedia.
    ///
    /// The value nearest to `v` (IEEE 754 round to nearest, even on a tie).
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// Converts a real sample to the wider real type. Use it when later work needs f64.
    ///
    /// **How it fits:** Use [`Float::from_f64`](crate::float::Float::from_f64) to select a target real
    /// type. [`Sample::to_complex`](crate::sample::Sample::to_complex) changes the number of parts
    /// rather than the precision. Read about [floating-point
    /// conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on English Wikipedia.
    ///
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// Tells you the size of a real value without its sign. Use it to compare positive and
    /// negative changes.
    ///
    /// **How it fits:** Use [`Sample::modulus`](crate::sample::Sample::modulus) for real or complex
    /// samples. [`Float::hypot`](crate::float::Float::hypot) combines the sizes of two perpendicular
    /// components. Read about [absolute value](https://en.wikipedia.org/wiki/Absolute_value) on English
    /// Wikipedia.
    ///
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// Tells you which nonnegative size has a given square. Use it to turn a squared size into a
    /// size.
    ///
    /// **How it fits:** Use [`Complex::norm_sqr`](crate::complex::Complex::norm_sqr) to form a squared
    /// magnitude. [`Float::hypot`](crate::float::Float::hypot) avoids separately squaring two
    /// components. Read about [square-root](https://en.wikipedia.org/wiki/Square_root) on English
    /// Wikipedia.
    ///
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// Tells you the distance from two perpendicular changes. Use it when squaring the changes
    /// separately could lose range.
    ///
    /// **How it fits:** Use [`Complex::abs`](crate::complex::Complex::abs) for a stored complex number.
    /// [`Float::sqrt`](crate::float::Float::sqrt) instead takes an already formed squared distance.
    /// Read about [hypotenuse](https://en.wikipedia.org/wiki/Hypot) on English Wikipedia.
    ///
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// Checks whether a real value can describe a finite measurement. Use it to reject NaN and
    /// infinity.
    ///
    /// **How it fits:** Use [`Complex::is_finite`](crate::complex::Complex::is_finite) to check both
    /// complex parts. [`choose_method`](crate::method::choose_method) uses a finite flag to permit
    /// transform methods. Read about
    /// [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on English Wikipedia.
    ///
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $sqrt:path, $hypot:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const NAN: Self = <$t>::NAN;
            const EPSILON: Self = <$t>::EPSILON;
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
                $sqrt(self)
            }
            #[inline]
            fn hypot(self, other: Self) -> Self {
                $hypot(self, other)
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
    reason = "core has no From or TryFrom for f64 to f32; `as` is its safe conversion that rounds to nearest, ties to even"
)]
fn f32_from_f64(v: f64) -> f32 {
    v as f32
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(f32, u32, f32_from_f64, f64::from, libm::sqrtf, libm::hypotf);
impl_float!(
    f64,
    u64,
    f64_from_f64,
    f64_from_f64,
    libm::sqrt,
    libm::hypot
);

/// The index `j` as `f64`: exact for `j < 2^53` (the high and the low 32 bits are converted
/// separately, so no lossy cast is needed).
pub(crate) fn index_f64(j: usize) -> f64 {
    let wide = j as u64;
    let hi = u32::try_from(wide >> 32).unwrap_or(u32::MAX);
    let lo = u32::try_from(wide & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    f64::from(hi) * 4_294_967_296.0 + f64::from(lo)
}

#[cfg(test)]
mod tests {
    use super::{Float, index_f64};

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(2.25_f32), 1.5));
        assert!(same(Float::hypot(3.0_f64, 4.0), 5.0));
        assert!(same(Float::hypot(3.0e30_f32, 4.0e30), 5.0e30));
        assert!(same(Float::hypot(3.0e300_f64, -4.0e300), 5.0e300));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f64 as Float>::from_f64(0.1), 0.1_f64));
        assert!(same(<f32 as Float>::to_f64(0.5_f32), 0.5));
        assert!(!Float::is_finite(<f64 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(
            <f64 as Float>::ONE + <f64 as Float>::ZERO,
            <f64 as Float>::ONE
        ));
    }

    #[test]
    fn indices_convert_exactly() {
        assert!(same(index_f64(0), 0.0));
        assert!(same(index_f64(12_345), 12_345.0));
        assert!(same(index_f64(u32::MAX as usize), 4_294_967_295.0));
        #[cfg(target_pointer_width = "64")]
        assert!(same(index_f64(1 << 40), 1_099_511_627_776.0));
        #[cfg(target_pointer_width = "64")]
        assert!(same(index_f64((1 << 52) + 3), 4_503_599_627_370_499.0));
    }
}

//! The sample trait: the element type of signals, kernels and outputs.
//!
//! Design point G2 (`PLAN.md`): every function is generic over [`Sample`], which is sealed and
//! implemented for `f32`, `f64`, `Complex<f32>` and `Complex<f64>`. The FFT methods work in
//! `Complex<S::Real>`; a real sample is the real part of its complex value.

use core::fmt::Debug;
use core::ops::{Add, Mul, Neg, Sub};

use crate::complex::Complex;
use crate::float::Float;

pub(crate) mod private {
    pub trait Sealed: Sized {
        /// Hook for the vector kernels of the direct sums: computes the 16 sums of a block
        /// into `sums` and returns true, or returns false and leaves the scalar loop to the
        /// caller. The default does nothing.
        #[inline]
        fn block16(_sums: &mut [Self; 16], _w: &[Self], _k: &[Self], _rev: bool) -> bool {
            false
        }
    }
    impl Sealed for f32 {
        #[cfg(feature = "simd")]
        #[inline]
        fn block16(sums: &mut [Self; 16], w: &[Self], k: &[Self], rev: bool) -> bool {
            crate::simd::block16_f32(sums, w, k, rev)
        }
    }
    impl Sealed for f64 {
        #[cfg(feature = "simd")]
        #[inline]
        fn block16(sums: &mut [Self; 16], w: &[Self], k: &[Self], rev: bool) -> bool {
            crate::simd::block16_f64(sums, w, k, rev)
        }
    }
    impl Sealed for crate::complex::Complex<f32> {}
    impl Sealed for crate::complex::Complex<f64> {}
}

/// A sample of a signal: `f32`, `f64`, `Complex<f32>` or `Complex<f64>`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Sample:
    Copy
    + Debug
    + PartialEq
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// The real type of the parts: `f32` or `f64`.
    type Real: Float;
    /// 0.
    const ZERO: Self;
    /// A sample whose real part is NaN (and, for a complex sample, its imaginary part too).
    const NAN: Self;
    /// True for `Complex<f32>` and `Complex<f64>`.
    const IS_COMPLEX: bool;

    /// Gets the conjugate of a sample without choosing a real or complex path. Use it in code
    /// that accepts either sample type.
    ///
    /// **How it fits:** Use [`Complex::conj`](crate::complex::Complex::conj) for an explicitly complex
    /// value. [`correlate`](crate::direct::correlate) conjugates its pattern internally. Read about
    /// [complex conjugation](https://en.wikipedia.org/wiki/Complex_conjugate) on English Wikipedia.
    ///
    /// The complex conjugate (the identity for a real sample).
    #[must_use]
    fn conj(self) -> Self;
    /// Gives any sample a complex form. Use it before work that needs two number parts.
    ///
    /// **How it fits:** Use [`Sample::from_complex`](crate::sample::Sample::from_complex) to return to
    /// the sample type. [`fftconvolve`](crate::fftconv::fftconvolve) uses complex work buffers for real
    /// and complex input. Read about [complex numbers](https://en.wikipedia.org/wiki/Complex_number) on
    /// English Wikipedia.
    ///
    /// The sample as a complex number (imaginary part 0 for a real sample).
    #[must_use]
    fn to_complex(self) -> Complex<Self::Real>;
    /// Gets a sample from a complex value. Use it when transform work must return to the original
    /// sample type.
    ///
    /// **How it fits:** Use [`Sample::to_complex`](crate::sample::Sample::to_complex) before complex
    /// work. [`Complex::new`](crate::complex::Complex::new) constructs the two-part input directly.
    /// Read about [complex number](https://en.wikipedia.org/wiki/Complex_number) on English Wikipedia.
    ///
    /// The sample of a complex number: the real part for a real sample.
    #[must_use]
    fn from_complex(c: Complex<Self::Real>) -> Self;
    /// Changes the size of a real or complex sample. Use it in a filter that accepts either type.
    ///
    /// **How it fits:** Use [`Complex::scale`](crate::complex::Complex::scale) for an explicitly
    /// complex sample. [`Sample::modulus`](crate::sample::Sample::modulus) measures the size after
    /// scaling. Read about [scalar multiplication](https://en.wikipedia.org/wiki/Scalar_multiplication)
    /// on English Wikipedia.
    ///
    /// The product with a real factor.
    #[must_use]
    fn scale(self, s: Self::Real) -> Self;
    /// Tells you the size of a sample of either kind. Use it when the sign or complex direction
    /// does not matter.
    ///
    /// **How it fits:** Use [`Complex::abs`](crate::complex::Complex::abs) for complex values or
    /// [`Float::abs`](crate::float::Float::abs) for real values.
    /// [`Sample::scale`](crate::sample::Sample::scale) changes the sample size. Read about [absolute
    /// value](https://en.wikipedia.org/wiki/Absolute_value) on English Wikipedia.
    ///
    /// The modulus `|s|` (libm `hypot` for a complex sample).
    #[must_use]
    fn modulus(self) -> Self::Real;
    /// Checks all parts of a sample for finite values. Use it in code that accepts real or
    /// complex measurements.
    ///
    /// **How it fits:** Use [`Float::is_finite`](crate::float::Float::is_finite) or
    /// [`Complex::is_finite`](crate::complex::Complex::is_finite) for a specific kind.
    /// [`convolve_auto`](crate::auto::convolve_auto) checks all input samples before choosing a method.
    /// Read about [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on English
    /// Wikipedia.
    ///
    /// True when the sample (each part) is finite.
    #[must_use]
    fn is_finite(self) -> bool;
}

macro_rules! impl_real {
    ($t:ty) => {
        impl Sample for $t {
            type Real = $t;
            const ZERO: Self = 0.0;
            const NAN: Self = <$t>::NAN;
            const IS_COMPLEX: bool = false;

            #[inline]
            fn conj(self) -> Self {
                self
            }
            #[inline]
            fn to_complex(self) -> Complex<$t> {
                Complex::new(self, 0.0)
            }
            #[inline]
            fn from_complex(c: Complex<$t>) -> Self {
                c.re
            }
            #[inline]
            fn scale(self, s: $t) -> Self {
                self * s
            }
            #[inline]
            fn modulus(self) -> $t {
                Float::abs(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                Float::is_finite(self)
            }
        }
    };
}

macro_rules! impl_complex {
    ($t:ty) => {
        impl Sample for Complex<$t> {
            type Real = $t;
            const ZERO: Self = Complex::new(0.0, 0.0);
            const NAN: Self = Complex::new(<$t>::NAN, <$t>::NAN);
            const IS_COMPLEX: bool = true;

            #[inline]
            fn conj(self) -> Self {
                Complex::conj(self)
            }
            #[inline]
            fn to_complex(self) -> Complex<$t> {
                self
            }
            #[inline]
            fn from_complex(c: Complex<$t>) -> Self {
                c
            }
            #[inline]
            fn scale(self, s: $t) -> Self {
                Complex::scale(self, s)
            }
            #[inline]
            fn modulus(self) -> $t {
                Complex::abs(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                Complex::is_finite(self)
            }
        }
    };
}

impl_real!(f32);
impl_real!(f64);
impl_complex!(f32);
impl_complex!(f64);

/// True when every sample of `v` is finite.
pub(crate) fn all_finite<S: Sample>(v: &[S]) -> bool {
    v.iter().all(|s| s.is_finite())
}

#[cfg(test)]
mod tests {
    use super::{Sample, all_finite};
    use crate::complex::Complex;

    #[test]
    fn real_samples() {
        assert_eq!(Sample::conj(2.5_f64).to_bits(), 2.5_f64.to_bits());
        assert_eq!(2.5_f32.to_complex(), Complex::new(2.5, 0.0));
        let re = <f64 as Sample>::from_complex(Complex::new(1.0, 9.0));
        assert_eq!(re.to_bits(), 1.0_f64.to_bits());
        assert_eq!(Sample::scale(3.0_f64, 0.5).to_bits(), 1.5_f64.to_bits());
        assert_eq!(Sample::modulus(-3.0_f32).to_bits(), 3.0_f32.to_bits());
        assert!(!Sample::is_finite(<f64 as Sample>::NAN));
        assert!(!core::hint::black_box(<f32 as Sample>::IS_COMPLEX));
        assert_eq!(<f64 as Sample>::ZERO.to_bits(), 0);
    }

    #[test]
    fn complex_samples() {
        let z = Complex::new(3.0_f64, -4.0);
        assert_eq!(Sample::conj(z), Complex::new(3.0, 4.0));
        assert_eq!(z.to_complex(), z);
        assert_eq!(<Complex<f64> as Sample>::from_complex(z), z);
        assert_eq!(Sample::scale(z, 2.0), Complex::new(6.0, -8.0));
        assert_eq!(Sample::modulus(z).to_bits(), 5.0_f64.to_bits());
        assert!(core::hint::black_box(<Complex<f32> as Sample>::IS_COMPLEX));
        assert!(!Sample::is_finite(<Complex<f32> as Sample>::NAN));
        assert!(all_finite(&[z, z]));
        assert!(!all_finite(&[1.0_f64, f64::INFINITY]));
    }
}

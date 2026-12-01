//! The sample trait: the element type of signals, kernels and outputs.
//!
//! Design point G2 (`PLAN.md`): every function is generic over [`Sample`], which is sealed and
//! implemented for `f32`, `f64`, `Complex<f32>` and `Complex<f64>`. The FFT methods work in
//! `Complex<S::Real>`; a real sample is the real part of its complex value.

use core::fmt::Debug;
use core::ops::{Add, Mul, Neg, Sub};

use crate::complex::Complex;
use crate::float::Float;

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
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

    /// The complex conjugate (the identity for a real sample).
    #[must_use]
    fn conj(self) -> Self;
    /// The sample as a complex number (imaginary part 0 for a real sample).
    #[must_use]
    fn to_complex(self) -> Complex<Self::Real>;
    /// The sample of a complex number: the real part for a real sample.
    #[must_use]
    fn from_complex(c: Complex<Self::Real>) -> Self;
    /// The product with a real factor.
    #[must_use]
    fn scale(self, s: Self::Real) -> Self;
    /// The modulus `|s|` (libm `hypot` for a complex sample).
    #[must_use]
    fn modulus(self) -> Self::Real;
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

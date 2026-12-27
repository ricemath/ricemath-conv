//! The complex number type of the crate.
//!
//! Design point G2 (`PLAN.md`): plain IEEE arithmetic with a fixed order of operations, so a
//! result has the same bits on every platform (the sign and payload bits of a NaN are not part of
//! this claim and can differ). The product is `(a c - b d, a d + b c)` (no fused
//! multiply-add); the modulus goes through `libm::hypot`.

use core::ops::{Add, Mul, Neg, Sub};

use crate::float::Float;

/// A complex number `re + i im` of `f32` or `f64` parts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// The value 0.
    pub const ZERO: Self = Self {
        re: T::ZERO,
        im: T::ZERO,
    };

    /// Makes a number with two parts. Use it to supply a complex sample.
    ///
    /// **How it fits:** Use [`Sample::to_complex`](crate::sample::Sample::to_complex) to convert an
    /// existing sample. [`Complex::abs`](crate::complex::Complex::abs) then measures its magnitude.
    /// Read about [complex number](https://en.wikipedia.org/wiki/Complex_number) on English Wikipedia.
    ///
    /// The complex number `re + i im`.
    ///
    /// # References
    ///
    /// Kind: definition. Method notes: `docs/methods/complex.md#complex-accessors`.
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// Changes the direction of the imaginary part. Use it when a complex pattern needs its
    /// conjugate.
    ///
    /// **How it fits:** Use [`correlate`](crate::direct::correlate) when the library should conjugate
    /// pattern weights for you. [`Sample::conj`](crate::sample::Sample::conj) also accepts real
    /// samples. Read about [complex conjugation](https://en.wikipedia.org/wiki/Complex_conjugate) on
    /// English Wikipedia.
    ///
    /// The complex conjugate `re - i im`.
    ///
    /// # References
    ///
    /// Kind: definition. Method notes: `docs/methods/complex.md#complex-accessors`.
    #[must_use]
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// Changes the size of a complex sample by a real factor. Use it to change the sample gain.
    ///
    /// **How it fits:** Use [`Sample::scale`](crate::sample::Sample::scale) for either real or complex
    /// samples. [`Complex::abs`](crate::complex::Complex::abs) measures the resulting size. Read about
    /// [scalar multiplication](https://en.wikipedia.org/wiki/Scalar_multiplication) on English
    /// Wikipedia.
    ///
    /// The product with a real factor: `(re s, im s)`.
    ///
    /// # References
    ///
    /// Kind: definition. Method notes: `docs/methods/complex.md#complex-accessors`.
    #[must_use]
    pub fn scale(self, s: T) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }

    /// Tells you the squared size of a complex number. Use it when you need a power-like value.
    ///
    /// **How it fits:** Use [`Complex::abs`](crate::complex::Complex::abs) when you need the magnitude
    /// with safer intermediate range. [`Float::sqrt`] converts a representable squared size to a size.
    /// Read about [complex magnitude](https://en.wikipedia.org/wiki/Absolute_value#Complex_numbers) on
    /// English Wikipedia.
    ///
    /// `re^2 + im^2` (plain arithmetic; it can overflow where the modulus does not).
    ///
    /// # References
    ///
    /// Kind: definition. Method notes: `docs/methods/complex.md#complex-accessors`.
    #[must_use]
    pub fn norm_sqr(self) -> T {
        self.re * self.re + self.im * self.im
    }

    /// Tells you the size of a complex number without its direction. Use it to compare sample
    /// sizes.
    ///
    /// **How it fits:** Compare [`Complex::norm_sqr`](crate::complex::Complex::norm_sqr) when a squared
    /// magnitude is sufficient. [`Sample::modulus`](crate::sample::Sample::modulus) also handles real
    /// samples. Read about [hypotenuse](https://en.wikipedia.org/wiki/Hypot) on English Wikipedia.
    ///
    /// The modulus `|z|` by `libm::hypot` (no overflow of the squares).
    ///
    /// # References
    ///
    /// Kind: definition. Method notes: `docs/methods/complex.md#complex-accessors`.
    #[must_use]
    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    /// Checks whether both parts can describe finite measurements. Use it before a calculation
    /// that must exclude invalid numbers.
    ///
    /// **How it fits:** Use [`Float::is_finite`] for one real value.
    /// [`Sample::is_finite`](crate::sample::Sample::is_finite) accepts either sample kind. Read about
    /// [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on English Wikipedia.
    ///
    /// True when both parts are finite.
    ///
    /// # References
    ///
    /// Kind: definition. Method notes: `docs/methods/complex.md#complex-accessors`.
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            re: self.re + o.re,
            im: self.im + o.im,
        }
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self {
            re: self.re - o.re,
            im: self.im - o.im,
        }
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self {
            re: self.re * o.re - self.im * o.im,
            im: self.re * o.im + self.im * o.re,
        }
    }
}

impl<T: Float> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            re: -self.re,
            im: -self.im,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Complex;

    #[test]
    fn arithmetic() {
        let a = Complex::new(1.5_f64, -2.0);
        let b = Complex::new(0.5_f64, 4.0);
        assert_eq!(a + b, Complex::new(2.0, 2.0));
        assert_eq!(a - b, Complex::new(1.0, -6.0));
        assert_eq!(a * b, Complex::new(8.75, 5.0));
        assert_eq!(-a, Complex::new(-1.5, 2.0));
        assert_eq!(a.conj(), Complex::new(1.5, 2.0));
        assert_eq!(a.scale(2.0), Complex::new(3.0, -4.0));
        assert_eq!(
            Complex::new(3.0_f32, 4.0).norm_sqr().to_bits(),
            25.0_f32.to_bits()
        );
        assert_eq!(
            Complex::new(3.0_f32, -4.0).abs().to_bits(),
            5.0_f32.to_bits()
        );
        assert_eq!(Complex::<f64>::ZERO, Complex::default());
        assert!(a.is_finite());
        assert!(!Complex::new(f64::NAN, 0.0).is_finite());
        assert!(!Complex::new(0.0, f32::INFINITY).is_finite());
    }
}

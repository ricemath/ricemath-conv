//! The complex number type of the crate.
//!
//! Design point G2 (`PLAN.md`): plain IEEE arithmetic with a fixed order of operations, so a
//! result has the same bits on every platform. The product is `(a c - b d, a d + b c)` (no fused
//! multiply-add); the modulus goes through `libm::hypot`.

use core::ops::{Add, Mul, Neg, Sub};

use crate::float::Float;

/// A complex number `re + i im` of `f32` or `f64` parts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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

    /// The complex number `re + i im`.
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// The complex conjugate `re - i im`.
    #[must_use]
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// The product with a real factor: `(re s, im s)`.
    #[must_use]
    pub fn scale(self, s: T) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }

    /// `re^2 + im^2` (plain arithmetic; it can overflow where the modulus does not).
    #[must_use]
    pub fn norm_sqr(self) -> T {
        self.re * self.re + self.im * self.im
    }

    /// The modulus `|z|` by `libm::hypot` (no overflow of the squares).
    #[must_use]
    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    /// True when both parts are finite.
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

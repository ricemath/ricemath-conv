//! One-dimensional convolution and correlation for Rust: direct sums, one FFT, overlap-add, a
//! streaming overlap-save object and an automatic method choice with a stated cost model, the
//! output modes `full`, `same` and `valid`, circular convolution, and Wiener deconvolution with a
//! given signal-to-noise ratio. The samples are `f32`, `f64`, `Complex<f32>` or `Complex<f64>`
//! (the sealed trait [`Sample`]).
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! All public functions and [`OverlapSave`] are available at the crate root and through
//! their modules. The following imports cover the complete function API:
//!
//! ```
//! use ricemath_conv::{
//!     convolve, correlate, fftconvolve, fftcorrelate, circular_convolve,
//!     circular_correlate, oaconvolve, oacorrelate, OverlapSave, overlap_save,
//!     method_cost, choose_method, wiener_deconvolve, convolve_auto, correlate_auto,
//!     output_len, fft_len, fft_scratch_len, oa_block_len, oa_scratch_len,
//!     stream_scratch_len, wiener_scratch_len,
//! };
//! ```
//!
//! Every function writes into a caller slice `out` and, for an FFT method, uses a caller slice
//! `scratch`; the length helpers of [`mode`] give the lengths. The crate is `no_std` without
//! the default feature `std` and allocates nothing. All float math that is not plain IEEE
//! arithmetic goes through `libm`, and every sum has a fixed order, so the results are the same
//! bits on every platform. This holds for numbers, zeros and infinities, and whether a result is
//! NaN is the same on every platform; the sign and payload bits of a NaN are not part of this
//! claim and can differ.
//!
//! ```
//! use ricemath_conv::direct::convolve;
//! use ricemath_conv::fftconv::fftconvolve;
//! use ricemath_conv::mode::{Mode, fft_scratch_len, output_len};
//! use ricemath_conv::Complex;
//!
//! // Test numbers: a 3-tap smoothing kernel on a short signal.
//! let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
//! let k = [0.25, 0.5, 0.25];
//! let n = output_len(x.len(), k.len(), Mode::Same).unwrap();
//! let mut direct = [0.0; 6];
//! assert_eq!(convolve(&x, &k, Mode::Same, &mut direct), Ok(n));
//! assert_eq!(direct, [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]);
//!
//! let mut scratch = [Complex::ZERO; 20];
//! assert_eq!(fft_scratch_len(x.len(), k.len()), Ok(20));
//! let mut fast = [0.0; 6];
//! fftconvolve(&x, &k, Mode::Same, &mut fast, &mut scratch).unwrap();
//! for (a, b) in fast.iter().zip(direct.iter()) {
//!     assert!((a - b).abs() < 1e-14);
//! }
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod fft;
mod float;
mod number;
mod sample;
#[cfg(feature = "simd")]
mod simd;

pub mod complex;
pub mod mode;

pub mod auto;
pub mod baseline;
pub mod circular;
pub mod direct;
pub mod exact;
pub mod fftconv;
pub mod lcurve;
pub mod method;
pub mod overlap_add;
pub mod peaks;
pub mod resample;
pub mod smoothing;
pub mod stream;
pub mod uncertainty;
pub mod volume;
pub mod wiener;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use mode::{Method, Mode};
pub use number::{ExactNumber, Fraction};
pub use sample::Sample;

// Root-level re-exports of the complete function API.
pub use auto::{convolve_auto, correlate_auto};
pub use circular::{circular_convolve, circular_correlate};
pub use direct::{convolve, correlate};
pub use fftconv::{fftconvolve, fftcorrelate};
pub use method::{choose_method, method_cost};
pub use mode::{
    fft_len, fft_scratch_len, oa_block_len, oa_scratch_len, output_len, stream_scratch_len,
    wiener_scratch_len,
};

pub use overlap_add::{oaconvolve, oacorrelate};
pub use stream::{OverlapSave, overlap_save};
pub use wiener::wiener_deconvolve;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}

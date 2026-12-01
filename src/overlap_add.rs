//! Linear convolution and correlation by overlap-add: blocks of the signal, one FFT length `N`.
//!
//! Status: planned. Row `OVERLAP-ADD` writes this module and its test file
//! `tests/overlap_add.rs`, and sets `status: implemented` in `spec/overlap_add.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn oaconvolve<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S],
//!     scratch: &mut [Complex<S::Real>]) -> Result<usize, Error>
//! pub fn oacorrelate<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S],
//!     scratch: &mut [Complex<S::Real>]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/overlap_add.yaml` | `oaconvolve`, `oacorrelate` | `values.tsv oaconvolve`, `values.tsv oacorrelate` |
//!
//! Input rules and errors: exactly as `crate::fftconv::fftconvolve` (call
//! `crate::mode::check_linear` first, then `crate::mode::oa_block_len`, then
//! `crate::fftconv::split_scratch(scratch, N)`; `scratch.len() >=
//! crate::mode::oa_scratch_len(nx, nk)`). Non-finite input: every output is NaN, as
//! `fftconvolve`. `oacorrelate(x, k)` is `oaconvolve(x, reverse(conj(k)))`.
//!
//! Method (the fixture bound was measured with a float mirror of exactly this method):
//!
//! ```text
//! N = oa_block_len(nx, nk); P = N - nk + 1 (signal samples per block)
//! (a, b, w) = split_scratch(scratch, N); load(b, k, correlate); fft(b, w, false)
//! out[..n] = 0
//! for each block start s = 0, P, 2P, ... < nx:
//!     load(a, x[s .. min(s + P, nx)], false); fft(a); a[i] = a[i] * b[i]; inverse fft(a)
//!     for i in 0 .. (block length + nk - 1): full output t = s + i;
//!         when start <= t < start + n: out[t - start] += from_complex(a[i] * (1 / N))
//! ```
//!
//! Blocks are added in increasing `s`. Accuracy: the norm bound of the fixtures
//! (`norm:K`, scale `max(1, log2 N) ||x||_2 ||k||_2`).

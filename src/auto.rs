//! Linear convolution and correlation with the method of the cost model (`auto`).
//!
//! Status: planned. Row `AUTO-METHOD` writes this module and its test file `tests/auto.rs`,
//! and sets `status: implemented` in `spec/auto.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn convolve_auto<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S],
//!     scratch: &mut [Complex<S::Real>]) -> Result<usize, Error>
//! pub fn correlate_auto<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S],
//!     scratch: &mut [Complex<S::Real>]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/auto.yaml` | `convolve_auto`, `correlate_auto` | `values.tsv convolve_auto`, `values.tsv correlate_auto` |
//!
//! Method: `crate::mode::check_linear` first; then `scratch.len() >=
//! crate::mode::fft_scratch_len(nx, nk)` (name `scratch`, also when the choice is `Direct`, so
//! that the caller's buffer does not depend on the choice); then
//! `m = crate::method::choose_method(nx, nk, S::IS_COMPLEX, finite)` with `finite` true when
//! every sample of `x` and `k` is finite; then the call of `crate::direct::convolve`
//! (`correlate`), `crate::fftconv::fftconvolve` (`fftcorrelate`) or
//! `crate::overlap_add::oaconvolve` (`oacorrelate`). The result is the result of that call, so
//! it has the accuracy of the chosen method (the fixture row states the bound: `elem` for
//! direct, `norm` for the FFT methods). A non-finite input always takes the direct method
//! (NaN stays local).

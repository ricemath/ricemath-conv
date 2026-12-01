//! Circular convolution and correlation of length `n = x.len()` by direct sums.
//!
//! Status: planned. Row `CIRCULAR` writes this module and its test file `tests/circular.rs`,
//! and sets `status: implemented` in `spec/circular.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn circular_convolve<S: Sample>(x: &[S], k: &[S], out: &mut [S]) -> Result<usize, Error>
//! pub fn circular_correlate<S: Sample>(x: &[S], k: &[S], out: &mut [S]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/circular.yaml` | `circular_convolve`, `circular_correlate` | `values.tsv circular_convolve`, `values.tsv circular_correlate` |
//!
//! Result: `n = x.len()` outputs in `out[..n]`; returns `n`. The kernel is zero padded to `n`.
//!
//! ```text
//! circular_convolve:  out[t] = sum_{j = 0}^{nk - 1} k[j] x[(t - j) mod n]
//! circular_correlate: out[t] = sum_{j = 0}^{nk - 1} conj(k[j]) x[(t + j) mod n]
//! ```
//!
//! Each sum runs over `j` in increasing order from `S::ZERO`, one IEEE product and one sum per
//! term (as `crate::direct`). The fixtures bound each output by `K eps sum_j |k[j]| |x[i]|`
//! over its terms (elementwise); a non-finite sample makes only the outputs that use it
//! non-finite.
//!
//! Input rules (checked first, in this order, `crate::error::invalid` and
//! `crate::error::at_least`): `x` not empty (name `x`); `k` not empty and `k.len() <= x.len()`
//! (name `k`); `out.len() >= x.len()` (name `out`). No allocation; no FFT (the cost is
//! `n nk` products).

//! The cost model of the linear methods and the deterministic method choice.
//!
//! Status: planned. Row `CHOOSE-METHOD` writes this module and its test file
//! `tests/method.rs`, and sets `status: implemented` in `spec/method.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn method_cost(method: Method, nx: usize, nk: usize, complex: bool)
//!     -> Result<usize, Error>
//! pub fn choose_method(nx: usize, nk: usize, complex: bool, finite: bool)
//!     -> Result<Method, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/method.yaml` | `method_cost`, `choose_method` | `exact.tsv method_cost`, `exact.tsv choose_method` |
//!
//! Cost model (real operations; a stated model, not a measurement; all arithmetic in `usize`
//! with `saturating_mul` and `saturating_add`, so a cost that does not fit is `usize::MAX`):
//!
//! ```text
//! Direct:     d nx nk, d = 2 (real samples) or 8 (complex samples)
//! Fft:        L = fft_len(nx, nk); 3 * 10 * (L / 2) * log2(L) + 6 L
//! OverlapAdd: N = oa_block_len(nx, nk); blocks = ceil(nx / (N - nk + 1));
//!             (1 + 2 blocks) * 10 * (N / 2) * log2(N) + blocks * 6 N
//! ```
//!
//! (10 real operations per butterfly, 6 per complex product, 3 transforms for one FFT
//! convolution; overlap-add transforms the kernel once and each block twice.) `log2` of a power
//! of two is `trailing_zeros`.
//!
//! Input rules: `nx >= 1` (name `nx`), `nk >= 1` (name `nk`). `method_cost` of `Fft` or
//! `OverlapAdd` returns the `Error::NoValue` of `crate::mode::fft_len` when `L` does not fit.
//!
//! `choose_method`: `Method::Direct` when `finite` is false (a non-finite input must stay
//! local, see `crate::direct`); else the method of the least cost among `Direct`, `Fft`,
//! `OverlapAdd` in this order, a later method only when its cost is strictly less, and a method
//! whose cost is an error is skipped. The choice is deterministic: it depends only on the
//! arguments, never on a time measurement. `Method` is `crate::mode::Method`.

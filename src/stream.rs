//! Streaming linear convolution by overlap-save over caller buffers.
//!
//! Status: planned. Row `STREAM-OVERLAP-SAVE` writes this module and its test file
//! `tests/stream.rs`, and sets `status: implemented` in `spec/stream.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Debug)]
//! pub struct OverlapSave<'a, S: Sample> { /* private fields: the kernel length, the block
//!     length, N, the borrowed scratch (spectrum of k, work buffer, twiddles), the history */ }
//! impl<'a, S: Sample> OverlapSave<'a, S> {
//!     pub fn new(k: &[S], block: usize, scratch: &'a mut [Complex<S::Real>],
//!         history: &'a mut [S]) -> Result<Self, Error>;
//!     pub fn process(&mut self, input: &[S], output: &mut [S]) -> Result<usize, Error>;
//!     pub fn flush(&mut self, output: &mut [S]) -> Result<usize, Error>;
//! }
//! pub fn overlap_save<S: Sample>(x: &[S], k: &[S], block: usize, out: &mut [S],
//!     scratch: &mut [Complex<S::Real>], history: &mut [S]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/stream.yaml` | `overlap_save` (and the type `OverlapSave`) | `values.tsv overlap_save` |
//!
//! Object: `N` = the smallest power of two `>= block + nk - 1`; `scratch.len() >=
//! crate::mode::stream_scratch_len(nk, block)`; `history.len() == nk - 1` (the last `nk - 1`
//! input samples, zeros at the start). `new` checks `k` not empty (name `k`), `block >= 1`
//! (name `block`), `scratch` (name `scratch`), `history` (name `history`); it loads `k` into
//! the spectrum buffer (`crate::fftconv::split_scratch` and `crate::fftconv::load`, then
//! `crate::fft::fft`) and sets `history` to zeros.
//!
//! `process(input, output)`: `1 <= input.len() <= block` (name `input`) and
//! `output.len() >= input.len()` (name `output`); returns `m = input.len()`. Method:
//!
//! ```text
//! work = history followed by input (nk - 1 + m values), zero padded to N; fft(work)
//! work[i] = work[i] * spectrum[i]; inverse fft(work)
//! output[i] = from_complex(work[nk - 1 + i] * (1 / N)) for i < m
//! history = the last nk - 1 values of (history followed by input)
//! ```
//!
//! `flush(output)`: feeds zero blocks of `min(block, left)` samples until `nk - 1` outputs are
//! written (`output.len() >= nk - 1`, name `output`); returns `nk - 1`; the object then starts
//! again from a zero history. The outputs of all `process` calls followed by `flush` are the
//! full linear convolution of the whole input stream (`nx + nk - 1` samples).
//!
//! `overlap_save(x, k, block, out, scratch, history)`: the one-shot form: checks `x` not empty
//! (name `x`), then as `new`, then `out.len() >= x.len() + k.len() - 1` (name `out`); feeds
//! `x` in chunks of `block` samples, then flushes; returns `nx + nk - 1`. No check of
//! non-finite input: a block whose window holds a non-finite sample gives non-finite outputs.
//! Accuracy: the norm bound of the fixtures (`norm:K`, scale `max(1, log2 N) ||x||_2
//! ||k||_2`).

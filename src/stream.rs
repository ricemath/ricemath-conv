//! Streaming linear convolution by overlap-save over caller buffers.
//!
//! Status: implemented. Row `STREAM-OVERLAP-SAVE` wrote this module and its test file
//! `tests/stream.rs`, and set `status: implemented` in `spec/stream.yaml`.
//!
//! Items (the spec file holds the formula, the input rules, the citations and the routes):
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

use crate::complex::Complex;
use crate::error::{Error, at_least, invalid, not_empty, too_large};
use crate::fft::fft;
use crate::fftconv::{load, split_scratch};
use crate::float::{Float, index_f64};
use crate::sample::Sample;

/// A streaming overlap-save convolver over caller buffers.
///
/// See the module doc for the method.
#[derive(Debug)]
pub struct OverlapSave<'a, S: Sample> {
    nk: usize,
    block: usize,
    spectrum: &'a mut [Complex<S::Real>],
    work: &'a mut [Complex<S::Real>],
    twiddle: &'a mut [Complex<S::Real>],
    history: &'a mut [S],
}

impl<'a, S: Sample> OverlapSave<'a, S> {
    /// Creates the object for kernel `k` and blocks of at most `block` samples, with
    /// `N` the smallest power of two `>= block + nk - 1`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`], checked in this order: `k` empty; `block` is 0; `scratch`
    /// shorter than `crate::mode::stream_scratch_len(nk, block)`; `history` not of length
    /// `nk - 1`. [`Error::NoValue`] when `N` does not fit in `usize`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_conv::stream::OverlapSave;
    /// use ricemath_conv::Complex;
    /// let mut scratch = [Complex::ZERO; 20];
    /// let mut history = [0.0_f64; 2];
    /// let mut s = OverlapSave::new(&[0.0, 1.0, 0.5], 3, &mut scratch, &mut history).unwrap();
    /// let mut out = [0.0_f64; 3];
    /// assert_eq!(s.process(&[1.0, 2.0, 3.0], &mut out), Ok(3));
    /// assert!((out[2] - 2.5).abs() < 1e-14);
    /// ```
    pub fn new(
        k: &[S],
        block: usize,
        scratch: &'a mut [Complex<S::Real>],
        history: &'a mut [S],
    ) -> Result<Self, Error> {
        not_empty("k", k.len())?;
        not_empty("block", block)?;
        let nk = k.len();
        let n = block
            .checked_add(nk - 1)
            .and_then(usize::checked_next_power_of_two)
            .ok_or_else(too_large)?;
        let (spectrum, work, twiddle) = split_scratch(scratch, n)?;
        if history.len() != nk - 1 {
            return Err(invalid("history", "the length must be nk - 1"));
        }
        history.fill(S::ZERO);
        load(spectrum, k, false);
        fft(spectrum, twiddle, false)?;
        Ok(Self {
            nk,
            block,
            spectrum,
            work,
            twiddle,
            history,
        })
    }

    /// Filters the window `history ++ input` and returns the number of outputs `m`.
    fn transform<I: Iterator<Item = S>>(
        &mut self,
        input: I,
        output: &mut [S],
    ) -> Result<(), Error> {
        let window = self
            .history
            .iter()
            .copied()
            .chain(input)
            .map(Sample::to_complex);
        for (d, v) in self
            .work
            .iter_mut()
            .zip(window.chain(core::iter::repeat(Complex::ZERO)))
        {
            *d = v;
        }
        fft(self.work, self.twiddle, false)?;
        for (p, q) in self.work.iter_mut().zip(self.spectrum.iter()) {
            *p = *p * *q;
        }
        fft(self.work, self.twiddle, true)?;
        let inv = S::Real::from_f64(1.0 / index_f64(self.work.len()));
        let skip = self.nk - 1;
        for (o, v) in output.iter_mut().zip(self.work.iter().skip(skip)) {
            *o = S::from_complex(v.scale(inv));
        }
        Ok(())
    }

    /// Moves the history on by `m` samples: `tail` (`m` samples) or zeros.
    fn shift(&mut self, m: usize, tail: Option<&[S]>) {
        let t = m.min(self.history.len());
        self.history.rotate_left(t);
        let (_, end) = self.history.split_at_mut(self.history.len() - t);
        match tail {
            Some(x) => {
                let (_, last) = x.split_at(x.len() - t);
                end.copy_from_slice(last);
            }
            None => end.fill(S::ZERO),
        }
    }

    /// Feeds `input` (`m` samples) and writes the `m` outputs into `output[..m]`; returns `m`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: `input` empty or longer than `block` (name `input`);
    /// `output` shorter than `input` (name `output`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_conv::stream::OverlapSave;
    /// use ricemath_conv::Complex;
    /// let mut scratch = [Complex::ZERO; 5];
    /// let mut history = [0.0_f64; 0];
    /// let mut s = OverlapSave::new(&[2.0], 1, &mut scratch, &mut history).unwrap();
    /// let mut out = [0.0_f64; 1];
    /// assert_eq!(s.process(&[1.5], &mut out), Ok(1));
    /// assert!((out[0] - 3.0).abs() < 1e-14);
    /// ```
    pub fn process(&mut self, input: &[S], output: &mut [S]) -> Result<usize, Error> {
        let m = input.len();
        not_empty("input", m)?;
        if m > self.block {
            return Err(invalid("input", "longer than block"));
        }
        at_least("output", output.len(), m)?;
        self.transform(input.iter().copied(), output)?;
        self.shift(m, Some(input));
        Ok(m)
    }

    /// Feeds zero blocks until the last `nk - 1` outputs are written; returns `nk - 1`. The
    /// object then starts again from a zero history.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `output` when shorter than `nk - 1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_conv::stream::OverlapSave;
    /// use ricemath_conv::Complex;
    /// let mut scratch = [Complex::ZERO; 10];
    /// let mut history = [0.0_f64; 1];
    /// let mut s = OverlapSave::new(&[1.0, 2.0], 2, &mut scratch, &mut history).unwrap();
    /// let mut out = [0.0_f64; 2];
    /// s.process(&[1.0], &mut out).unwrap();
    /// assert_eq!(s.flush(&mut out), Ok(1));
    /// assert!((out[0] - 2.0).abs() < 1e-14);
    /// ```
    pub fn flush(&mut self, output: &mut [S]) -> Result<usize, Error> {
        let total = self.nk - 1;
        at_least("output", output.len(), total)?;
        let mut left = total;
        let mut rest = output;
        while left > 0 {
            let b = self.block.min(left);
            let (now, next) = rest.split_at_mut(b);
            self.transform(core::iter::repeat_n(S::ZERO, b), now)?;
            self.shift(b, None);
            rest = next;
            left -= b;
        }
        self.history.fill(S::ZERO);
        Ok(total)
    }
}

/// One-shot overlap-save: the full linear convolution of `x` with `k`, in blocks of `block`
/// samples; writes `out[..nx + nk - 1]` and returns that length.
///
/// `scratch` holds at least `crate::mode::stream_scratch_len(nk, block)` values and `history`
/// exactly `nk - 1`. Accuracy: the norm bound of the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in this order: `x` empty; `k` empty; `block` 0; `scratch`
/// too short; `history` of the wrong length; `out` shorter than `nx + nk - 1`.
/// [`Error::NoValue`] when a length does not fit in `usize`.
///
/// # Examples
///
/// ```
/// use ricemath_conv::stream::overlap_save;
/// use ricemath_conv::Complex;
/// let mut out = [0.0_f64; 5];
/// let mut scratch = [Complex::ZERO; 20];
/// let mut history = [0.0_f64; 2];
/// let n = overlap_save(&[1.0, 2.0, 3.0], &[0.0, 1.0, 0.5], 2, &mut out, &mut scratch, &mut history);
/// assert_eq!(n, Ok(5));
/// assert!((out[3] - 4.0).abs() < 1e-14);
/// ```
pub fn overlap_save<S: Sample>(
    x: &[S],
    k: &[S],
    block: usize,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
    history: &mut [S],
) -> Result<usize, Error> {
    not_empty("x", x.len())?;
    let mut s = OverlapSave::new(k, block, scratch, history)?;
    let total = x.len().checked_add(k.len() - 1).ok_or_else(too_large)?;
    at_least("out", out.len(), total)?;
    let mut rest = out;
    for chunk in x.chunks(block) {
        let (now, next) = rest.split_at_mut(chunk.len());
        s.process(chunk, now)?;
        rest = next;
    }
    s.flush(rest)?;
    Ok(total)
}

/// Zero-latency FIR with caller-owned history, newest sample first.
///
/// Sums use ascending kernel indices, exactly as [`crate::direct::convolve`].
/// Only actual input samples participate, preserving IEEE non-finite locality.
#[derive(Debug)]
pub struct DirectFir<'a, S: Sample> {
    k: &'a [S],
    history: &'a mut [S],
    seen: usize,
}

impl<'a, S: Sample> DirectFir<'a, S> {
    fn check(k: &[S], history: &[S]) -> Result<(), Error> {
        not_empty("k", k.len())?;
        if history.len() != k.len() - 1 {
            return Err(invalid("history", "the length must be nk - 1"));
        }
        Ok(())
    }

    /// Borrows the kernel and zeros the `nk - 1` history samples.
    ///
    /// # Errors
    /// Returns [`Error::InvalidInput`] for empty `k`, then wrong length `history`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_conv::stream::DirectFir;
    /// let mut history = [9.0_f64];
    /// let fir = DirectFir::new(&[1.0, 2.0], &mut history).unwrap();
    /// drop(fir);
    /// assert_eq!(history[0].to_bits(), 0);
    /// ```
    pub fn new(k: &'a [S], history: &'a mut [S]) -> Result<Self, Error> {
        Self::check(k, history)?;
        history.fill(S::ZERO);
        Ok(Self {
            k,
            history,
            seen: 0,
        })
    }

    /// Writes one output per input sample and returns `input.len()`.
    ///
    /// # Errors
    /// Returns [`Error::InvalidInput`] for empty `input`, then short `output`.
    /// Errors change neither output nor stream state.
    ///
    /// # Examples
    /// ```
    /// use ricemath_conv::stream::DirectFir;
    /// let mut h = [0.0_f64];
    /// let mut fir = DirectFir::new(&[1.0, 2.0], &mut h).unwrap();
    /// assert_eq!(fir.process(&[3.0], &mut [0.0]), Ok(1));
    /// ```
    pub fn process(&mut self, input: &[S], output: &mut [S]) -> Result<usize, Error> {
        not_empty("input", input.len())?;
        at_least("output", output.len(), input.len())?;
        for (&x, y) in input.iter().zip(output.iter_mut()) {
            *y = self
                .k
                .iter()
                .zip(core::iter::once(&x).chain(self.history.iter().take(self.seen)))
                .fold(S::ZERO, |sum, (k, x)| sum + *k * *x);
            if !self.history.is_empty() {
                self.history.rotate_right(1);
            }
            if let Some(first) = self.history.first_mut() {
                *first = x;
            }
            self.seen = self.seen.saturating_add(1).min(self.history.len());
        }
        Ok(input.len())
    }

    /// Writes the last `nk - 1` outputs, returns that length and resets the history.
    /// An unused or already flushed stream produces zeros.
    ///
    /// # Errors
    /// Returns [`Error::InvalidInput`] for short `output`, without changing state.
    ///
    /// # Examples
    /// ```
    /// use ricemath_conv::stream::DirectFir;
    /// let mut h = [0.0_f64];
    /// let mut fir = DirectFir::new(&[1.0, 2.0], &mut h).unwrap();
    /// fir.process(&[3.0], &mut [0.0]).unwrap();
    /// let mut tail = [0.0];
    /// assert_eq!(fir.flush(&mut tail), Ok(1));
    /// assert_eq!(tail[0].to_bits(), 6.0_f64.to_bits());
    /// ```
    pub fn flush(&mut self, output: &mut [S]) -> Result<usize, Error> {
        let n = self.history.len();
        at_least("output", output.len(), n)?;
        for (q, y) in output.iter_mut().take(n).enumerate() {
            *y = self
                .k
                .iter()
                .skip(q + 1)
                .zip(self.history.iter().take(self.seen))
                .fold(S::ZERO, |sum, (k, x)| sum + *k * *x);
        }
        self.history.fill(S::ZERO);
        self.seen = 0;
        Ok(n)
    }
}

/// Full direct FIR convolution, bit-identical to [`crate::direct::convolve`].
/// Writes and returns `x.len() + k.len() - 1`; resets history after the tail.
/// Accuracy is the elementwise bound of the direct sums.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for empty `x`, empty `k`, wrong length `history`,
/// then short `out`, in that order. [`Error::NoValue`] means length overflow.
/// Errors leave all buffers unchanged.
///
/// # Examples
/// ```
/// use ricemath_conv::stream::direct_fir;
/// let mut out = [0.0_f64; 3];
/// assert_eq!(direct_fir(&[1.0, 2.0], &[1.0, 2.0], &mut out, &mut [0.0]), Ok(3));
/// assert_eq!(out[1].to_bits(), 4.0_f64.to_bits());
/// ```
pub fn direct_fir<S: Sample>(
    x: &[S],
    k: &[S],
    out: &mut [S],
    history: &mut [S],
) -> Result<usize, Error> {
    not_empty("x", x.len())?;
    DirectFir::check(k, history)?;
    let n = x.len().checked_add(k.len() - 1).ok_or_else(too_large)?;
    at_least("out", out.len(), n)?;
    let mut fir = DirectFir::new(k, history)?;
    let (body, tail) = out.split_at_mut(x.len());
    fir.process(x, body)?;
    fir.flush(tail)?;
    Ok(n)
}

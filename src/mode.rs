//! The output modes, the methods, and the length helpers of every function.
//!
//! Design points G4 and G5 (`PLAN.md`). A function writes its output into a caller slice `out`
//! and uses a caller slice `scratch`; the helpers here give the lengths that the caller must
//! provide. All lengths are checked: a length that does not fit in `usize` is
//! [`Error::NoValue`].
//!
//! Signal length `nx >= 1`, kernel length `nk >= 1`. The full output has `nx + nk - 1`
//! samples; output `t` is `sum_j k[j] x[t - j]` over the `j` where both indices are inside.

use crate::error::{Error, at_least, invalid, not_empty, too_large};

/// The part of the full output that a function returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    /// All `nx + nk - 1` outputs.
    Full,
    /// `nx` outputs, centred in the full output: full outputs `(nk - 1) / 2 ..` (integer
    /// division), the rule of `scipy.signal.convolve` with `mode="same"`.
    Same,
    /// The `nx - nk + 1` outputs where the kernel lies wholly inside the signal: full outputs
    /// `nk - 1 ..`. Needs `nk <= nx`; a longer kernel is [`Error::InvalidInput`] (the inputs
    /// are not swapped).
    Valid,
}

/// A method of linear convolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    /// The direct sums (`crate::direct`): exact order, NaN stays local.
    Direct,
    /// One complex FFT of length [`fft_len`] (`crate::fftconv`).
    Fft,
    /// Overlap-add with FFT length [`oa_block_len`] (`crate::overlap_add`).
    OverlapAdd,
}

/// Tells you how much output space your chosen part of the result needs. Call it before you make
/// the output buffer.
///
/// **How it fits:** Use the count to reserve output for [`convolve`](crate::direct::convolve) or
/// [`correlate`](crate::direct::correlate). [`fft_scratch_len`] separately sizes transform work space.
/// Read about [Discrete convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) on
/// English Wikipedia.
///
/// The number of outputs of `mode` for signal length `nx` and kernel length `nk`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `nx` or `nk` when it is 0; `nk` when `mode` is [`Mode::Valid`] and
/// `nk > nx`. [`Error::NoValue`] when `nx + nk - 1` does not fit in `usize`.
///
/// # Examples
///
/// ```
/// use ricemath_conv::mode::{Mode, output_len};
/// assert_eq!(output_len(10, 4, Mode::Full), Ok(13));
/// assert_eq!(output_len(10, 4, Mode::Same), Ok(10));
/// assert_eq!(output_len(10, 4, Mode::Valid), Ok(7));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/mode.md#output_len`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: definition; locator: missing; no source text was read.
pub fn output_len(nx: usize, nk: usize, mode: Mode) -> Result<usize, Error> {
    Ok(window(nx, nk, mode)?.1)
}

/// `(start, len)`: the outputs of `mode` are the full outputs `start .. start + len`.
pub(crate) fn window(nx: usize, nk: usize, mode: Mode) -> Result<(usize, usize), Error> {
    if nx == 0 {
        return Err(invalid("nx", "must not be 0"));
    }
    if nk == 0 {
        return Err(invalid("nk", "must not be 0"));
    }
    match mode {
        Mode::Full => Ok((0, full_len(nx, nk)?)),
        Mode::Same => Ok(((nk - 1) / 2, nx)),
        Mode::Valid if nk <= nx => Ok((nk - 1, nx - nk + 1)),
        Mode::Valid => Err(invalid("nk", "mode valid needs nk <= nx")),
    }
}

/// The input rules of a function with a signal `x`, a kernel `k`, a mode and an output slice,
/// in this order: `x` and `k` not empty; `k.len() <= x.len()` for [`Mode::Valid`] (name `k`);
/// the full length fits in `usize`; `out.len()` at least the output length (name `out`).
/// Returns `(start, len)` of [`window`]. Every linear function of the crate calls it first.
pub(crate) fn check_linear(
    nx: usize,
    nk: usize,
    mode: Mode,
    out_len: usize,
) -> Result<(usize, usize), Error> {
    not_empty("x", nx)?;
    not_empty("k", nk)?;
    if mode == Mode::Valid && nk > nx {
        return Err(invalid("k", "mode valid needs k.len() <= x.len()"));
    }
    let w = window(nx, nk, mode)?;
    at_least("out", out_len, w.1)?;
    Ok(w)
}

/// `nx + nk - 1`, checked (both at least 1).
fn full_len(nx: usize, nk: usize) -> Result<usize, Error> {
    nx.checked_add(nk - 1).ok_or_else(too_large)
}

/// The smallest power of two `>= n`, checked.
fn pow2(n: usize) -> Result<usize, Error> {
    n.checked_next_power_of_two().ok_or_else(too_large)
}

/// The scratch length of FFT size `n`: two buffers of `n` and `n / 2` twiddle factors.
fn scratch_of(n: usize) -> Result<usize, Error> {
    n.checked_mul(2)
        .and_then(|v| v.checked_add(n / 2))
        .ok_or_else(too_large)
}

/// Tells you how long a transform must be to filter the whole record. Use it to understand the
/// transform size before processing.
///
/// **How it fits:** Use [`fft_scratch_len`] to turn this transform size into work space.
/// [`fftconvolve`](crate::fftconv::fftconvolve) uses that work space for filtering. Read about
/// [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform) on English Wikipedia.
///
/// The FFT length `L` of the method [`Method::Fft`]: the smallest power of two
/// `>= nx + nk - 1`, so that the circular convolution of length `L` has no wrap-around.
///
/// # Errors
///
/// [`Error::InvalidInput`] `nx` or `nk` when it is 0. [`Error::NoValue`] when `L` does not fit
/// in `usize`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_conv::mode::fft_len(10, 7), Ok(16));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/mode.md#fft_len`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: definition; locator: missing; no source text was read.
pub fn fft_len(nx: usize, nk: usize) -> Result<usize, Error> {
    let (_, full) = window(nx, nk, Mode::Full)?;
    pow2(full)
}

/// Tells you how much work space a whole-record transform needs. Use it before FFT or automatic
/// filtering.
///
/// **How it fits:** Use this before [`fftconvolve`](crate::fftconv::fftconvolve),
/// [`fftcorrelate`](crate::fftconv::fftcorrelate), or [`convolve_auto`](crate::auto::convolve_auto).
/// [`output_len`] sizes their separate result buffer. Read about
/// [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform) on English Wikipedia.
///
/// The length of the `scratch` slice of `fftconvolve` and `fftcorrelate` (and of the `auto`
/// functions): `2 L + L / 2` complex values, `L = fft_len(nx, nk)`.
///
/// # Errors
///
/// As [`fft_len`]; [`Error::NoValue`] when the length does not fit in `usize`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_conv::mode::fft_scratch_len(10, 7), Ok(40));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/mode.md#fft_scratch_len`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: definition; locator: missing; no source text was read.
pub fn fft_scratch_len(nx: usize, nk: usize) -> Result<usize, Error> {
    scratch_of(fft_len(nx, nk)?)
}

/// Tells you the transform size for filtering in smaller pieces. Use it when you need to plan
/// overlap-add work.
///
/// **How it fits:** Use [`oa_scratch_len`] to size the corresponding work space.
/// [`oaconvolve`](crate::overlap_add::oaconvolve) uses the selected block transform length. Read about
/// [overlap-add method](https://en.wikipedia.org/wiki/Overlap%E2%80%93add_method) on English Wikipedia.
///
/// The FFT length `N` of the method [`Method::OverlapAdd`]: `min(L, P)` with
/// `L = fft_len(nx, nk)` and `P` the smallest power of two `>= 8 nk` (`L` when `8 nk` or `P`
/// does not fit in `usize`). Each block holds `N - nk + 1` signal samples.
///
/// # Errors
///
/// As [`fft_len`].
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_conv::mode::oa_block_len(1500, 100), Ok(1024));
/// assert_eq!(ricemath_conv::mode::oa_block_len(10, 7), Ok(16));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/mode.md#oa_block_len`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: definition; locator: missing; no source text was read.
pub fn oa_block_len(nx: usize, nk: usize) -> Result<usize, Error> {
    let l = fft_len(nx, nk)?;
    Ok(nk
        .checked_mul(8)
        .and_then(usize::checked_next_power_of_two)
        .map_or(l, |p| p.min(l)))
}

/// Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add
/// filtering.
///
/// **How it fits:** Use this before [`oaconvolve`](crate::overlap_add::oaconvolve) or
/// [`oacorrelate`](crate::overlap_add::oacorrelate). [`oa_block_len`] reports their transform length.
/// Read about [overlap-add method](https://en.wikipedia.org/wiki/Overlap%E2%80%93add_method) on English
/// Wikipedia.
///
/// The length of the `scratch` slice of `oaconvolve` and `oacorrelate`: `2 N + N / 2` complex
/// values, `N = oa_block_len(nx, nk)`.
///
/// # Errors
///
/// As [`fft_len`]; [`Error::NoValue`] when the length does not fit in `usize`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_conv::mode::oa_scratch_len(1500, 100), Ok(2560));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/mode.md#oa_scratch_len`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: definition; locator: missing; no source text was read.
pub fn oa_scratch_len(nx: usize, nk: usize) -> Result<usize, Error> {
    scratch_of(oa_block_len(nx, nk)?)
}

/// Tells you how much work space a stream filter needs. Use it when you choose the largest input
/// group you will send.
///
/// **How it fits:** Use the count before [`OverlapSave::new`](crate::stream::OverlapSave::new) or
/// [`overlap_save`](crate::stream::overlap_save). Reserve the separate history buffer from the kernel
/// length. Read about [overlap-save method](https://en.wikipedia.org/wiki/Overlap%E2%80%93save_method)
/// on English Wikipedia.
///
/// The length of the `scratch` slice of the streaming overlap-save object: `2 N + N / 2`
/// complex values, `N` the smallest power of two `>= block + nk - 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `nk` or `block` when it is 0. [`Error::NoValue`] when a length does
/// not fit in `usize`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_conv::mode::stream_scratch_len(9, 56), Ok(160));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/mode.md#stream_scratch_len`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: definition; locator: missing; no source text was read.
pub fn stream_scratch_len(nk: usize, block: usize) -> Result<usize, Error> {
    if nk == 0 {
        return Err(invalid("nk", "must not be 0"));
    }
    if block == 0 {
        return Err(invalid("block", "must not be 0"));
    }
    scratch_of(pow2(full_len(block, nk)?)?)
}

/// Tells you how much work space transform-based signal recovery needs. Call it before you
/// reserve the recovery buffer.
///
/// **How it fits:** Use this before [`wiener_deconvolve`](crate::wiener::wiener_deconvolve),
/// [`tikhonov_gcv`](crate::wiener::tikhonov_gcv), or
/// [`tikhonov_lcurve`](crate::lcurve::tikhonov_lcurve). The returned count excludes their result
/// buffers. Read about [Wiener deconvolution](https://en.wikipedia.org/wiki/Wiener_deconvolution) on
/// English Wikipedia.
///
/// The length of the `scratch` slice of `wiener_deconvolve` for an observed signal of length
/// `ny`: `2 ny + ny / 2` complex values.
///
/// # Errors
///
/// [`Error::InvalidInput`] `ny` when it is 0 or not a power of two. [`Error::NoValue`] when the
/// length does not fit in `usize`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_conv::mode::wiener_scratch_len(64), Ok(160));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/mode.md#wiener_scratch_len`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: definition; locator: missing; no source text was read.
pub fn wiener_scratch_len(ny: usize) -> Result<usize, Error> {
    if !ny.is_power_of_two() {
        return Err(invalid("ny", "must be a power of two"));
    }
    scratch_of(ny)
}

#[cfg(test)]
mod tests {
    use super::{Error, Mode, check_linear, fft_len, output_len, stream_scratch_len, window};

    #[test]
    fn windows() {
        assert_eq!(window(10, 4, Mode::Full), Ok((0, 13)));
        assert_eq!(window(10, 4, Mode::Same), Ok((1, 10)));
        assert_eq!(window(10, 5, Mode::Same), Ok((2, 10)));
        assert_eq!(window(10, 4, Mode::Valid), Ok((3, 7)));
        assert_eq!(window(3, 7, Mode::Same), Ok((3, 3)));
        assert!(matches!(
            window(3, 7, Mode::Valid),
            Err(Error::InvalidInput { name: "nk", .. })
        ));
        assert!(matches!(
            output_len(usize::MAX, 2, Mode::Full),
            Err(Error::NoValue { .. })
        ));
        assert_eq!(output_len(usize::MAX, 1, Mode::Full), Ok(usize::MAX));
    }

    #[test]
    fn checks_and_overflow() {
        assert!(matches!(fft_len(usize::MAX, 1), Err(Error::NoValue { .. })));
        assert_eq!(check_linear(5, 3, Mode::Same, 5), Ok((1, 5)));
        assert!(matches!(
            check_linear(0, 3, Mode::Full, 9),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            check_linear(5, 0, Mode::Full, 9),
            Err(Error::InvalidInput { name: "k", .. })
        ));
        assert!(matches!(
            check_linear(2, 3, Mode::Valid, 9),
            Err(Error::InvalidInput { name: "k", .. })
        ));
        assert!(matches!(
            check_linear(5, 3, Mode::Full, 6),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert!(matches!(
            stream_scratch_len(1, 0),
            Err(Error::InvalidInput { name: "block", .. })
        ));
    }
}

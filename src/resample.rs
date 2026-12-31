//! Resampling: `upfirdn`, polyphase resampling by a ratio of two integers and Fourier resampling
//! of a periodic signal.
//!
//! The specification is in `spec/resample.yaml` and the tests are in `tests/resample.rs`. The
//! equations come from the definitions below; no paper and no other library were read (`read:
//! none`, `locator: missing`).
//!
//! # Definitions
//!
//! `upfirdn(x, h, up, down)` inserts `up - 1` zeros after each sample of `x`, convolves with `h`
//! (full length) and keeps sample `0`, `down`, `2 down`, ...:
//!
//! ```text
//! y[n] = sum_i x[i] h[n down - i up]      (terms with 0 <= n down - i up < nh)
//! len  = ceil(((nx - 1) up + nh) / down)
//! ```
//!
//! Polyphase resampling by `up / down` first divides both by their greatest common divisor, then
//! uses a low-pass filter `h` of odd length `L` with delay `D = (L - 1) / 2` (samples of the
//! up-sampled rate). The filter delay is removed, so sample 0 stays at time 0:
//!
//! ```text
//! y[n] = sum_i x[i] h[n down + D - i up],   len = ceil(nx up / down)
//! ```
//!
//! The samples outside `x` count as zero. The filter must have a pass-band gain of `up` (the
//! designed filter has). Output samples closer than about `D / down` samples to either end of the
//! output see the zero padding: this is the *edge region*, `ceil(D / down)` output samples at each
//! end. Inside it a band-limited sine keeps its amplitude and phase.
//!
//! The designed filter is a windowed sinc with the cut-off `1 / (2 m)` of the up-sampled rate,
//! `m = max(up, down)`, and a Kaiser window of parameter `beta`:
//!
//! ```text
//! h[j] = (up / m) sinc((j - D) / m) I0(beta sqrt(1 - ((j - D) / D)^2)) / I0(beta),
//! L = 2 half_width m + 1,  D = half_width m,  sinc(v) = sin(pi v) / (pi v)
//! ```
//!
//! `I0` is the modified Bessel function, summed from its power series `sum (v^2/4)^k / (k!)^2`.
//! The library holds no fitted constant: the caller gives `beta` (larger `beta` gives more
//! stop-band attenuation and a wider transition) and `half_width` (in samples of the slower rate).
//!
//! Fourier resampling of a periodic signal of length `n` to length `m` keeps the DFT bins
//! `|k| < min(n, m) / 2` and sets the others to zero, then evaluates the trigonometric
//! polynomial at `t n / m`. The value of sample 0 is unchanged. When `min(n, m)` is even, the
//! Nyquist bin of the shorter length is treated so that a real signal stays real: for `m > n`
//! (even `n`) the bin `X[n/2]` is split in two equal halves, and for `m < n` (even `m`) the bins
//! `X[m/2]` and `X[n - m/2]` are added. Then resampling up and back to `n` gives the input,
//! also for an even `n`.
//!
//! # When to use which
//!
//! * [`upfirdn`]: you have your own filter and your own rate change, and want the plain result
//!   including the filter transient (the full convolution, sub-sampled).
//! * [`resample_poly`] and [`resample_poly_kaiser`]: a long, not periodic signal, a rational ratio
//!   such as 160/147; the cost is `nx nh / down` products and the ends are zero padded.
//! * [`resample_fourier`]: a periodic signal (a whole number of periods, or a window that you
//!   accept as periodic); exact for a band-limited signal, but a jump at the ends rings
//!   everywhere. The cost is `n m` operations (no FFT, any length).
//!
//! Uncertainties: all three are linear, so `_u` forms give the exact first-order variance
//! `sum (A_kj s_j)^2` for independent sample errors ([`upfirdn_u`], [`resample_poly_u`],
//! [`resample_fourier_u`]). The filter and the Kaiser design have no uncertainty. The function
//! [`kaiser_lowpass`] is a filter design and has no `_u` form.
//!
//! The functions use real samples (`f32`, `f64`), allocate nothing and use `libm` through the
//! crate. Sums run in a fixed order.

use crate::error::{Error, at_least, invalid, not_empty, too_large};
use crate::float::{Float, index_f64};

const BETA_MAX: f64 = 100.0;

fn check_rates(up: usize, down: usize) -> Result<(), Error> {
    if up == 0 {
        return Err(invalid("up", "must be at least 1"));
    }
    if down == 0 {
        return Err(invalid("down", "must be at least 1"));
    }
    Ok(())
}

const fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The ratio `up / down` in lowest terms.
const fn reduce(up: usize, down: usize) -> (usize, usize) {
    let g = gcd(up, down);
    (up / g, down / g)
}

/// Tells you how many samples [`upfirdn`] writes. Use it to size `out`.
///
/// **How it fits:** Call it before [`upfirdn`]; [`resample_poly_len`] gives the length for the
/// polyphase resampler. Read about [upsampling](https://en.wikipedia.org/wiki/Upsampling) on
/// English Wikipedia.
///
/// Returns `ceil(((nx - 1) up + nh) / down)`. Errors: `nx` or `nh` zero, `up` or `down` zero
/// (`InvalidInput`), a length that does not fit in `usize` (`NoValue`).
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::upfirdn_len;
/// assert_eq!(upfirdn_len(4, 3, 2, 3), Ok(3));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/resample.md#upfirdn_len`.
pub fn upfirdn_len(nx: usize, nh: usize, up: usize, down: usize) -> Result<usize, Error> {
    not_empty("x", nx)?;
    not_empty("h", nh)?;
    check_rates(up, down)?;
    let full = (nx - 1)
        .checked_mul(up)
        .and_then(|v| v.checked_add(nh))
        .ok_or_else(too_large)?;
    Ok(full.div_ceil(down))
}

/// The range of `i` with `0 <= t - i up < nh` and `i < nx`; empty when `lo > hi` (`hi` is
/// exclusive).
fn taps(t: usize, up: usize, nh: usize, nx: usize) -> (usize, usize) {
    let lo = if t >= nh { (t - nh) / up + 1 } else { 0 };
    let hi = (t / up + 1).min(nx);
    (lo, hi)
}

fn upfirdn_core<T: Float>(
    x: &[T],
    h: &[T],
    up: usize,
    down: usize,
    delay: usize,
    out: &mut [T],
    n_out: usize,
) {
    for (n, o) in out.iter_mut().take(n_out).enumerate() {
        let t = n * down + delay;
        let (lo, hi) = taps(t, up, h.len(), x.len());
        let mut acc = T::ZERO;
        for (i, v) in x.iter().enumerate().take(hi).skip(lo) {
            if let Some(c) = h.get(t - i * up) {
                acc = acc + *v * *c;
            }
        }
        *o = acc;
    }
}

/// Filters a signal after inserting zeros and keeps one sample in `down`. Use it to change the
/// rate with a filter of your own.
///
/// **How it fits:** Size `out` with [`upfirdn_len`]. [`resample_poly`] removes the filter delay
/// and is the usual choice. Read about [upsampling](https://en.wikipedia.org/wiki/Upsampling) on
/// English Wikipedia.
///
/// Inputs: `x` samples (any unit), `h` filter taps (not empty), `up` and `down` integers at
/// least 1, `out` at least `upfirdn_len(..)` long. Returns the length. The result is the full
/// convolution of the zero-stuffed `x` with `h`, sampled at `0, down, 2 down, ...`; no delay is
/// removed. Errors name the argument: `x`, `h`, `up`, `down`, `out`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::upfirdn;
/// let mut out = [0.0_f64; 3];
/// // Test numbers: double the rate with the filter [1, 1].
/// assert_eq!(upfirdn(&[1.0, 2.0], &[1.0, 1.0], 2, 1, &mut out[..]), Err(
///     ricemath_conv::Error::InvalidInput { name: "out", reason: "the slice is too short (see the length helper)" }));
/// let mut out = [0.0_f64; 4];
/// assert_eq!(upfirdn(&[1.0, 2.0], &[1.0, 1.0], 2, 1, &mut out), Ok(4));
/// assert_eq!(out, [1.0, 1.0, 2.0, 2.0]);
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/resample.md#upfirdn`.
pub fn upfirdn<T: Float>(
    x: &[T],
    h: &[T],
    up: usize,
    down: usize,
    out: &mut [T],
) -> Result<usize, Error> {
    let n = upfirdn_len(x.len(), h.len(), up, down)?;
    at_least("out", out.len(), n)?;
    all_finite_in("x", x)?;
    all_finite_in("h", h)?;
    upfirdn_core(x, h, up, down, 0, out, n);
    Ok(n)
}

fn std_at<T: Float>(s: &[T], i: usize) -> T {
    let v = if s.len() == 1 { s.first() } else { s.get(i) };
    v.copied().unwrap_or(T::ZERO)
}

fn check_std<T: Float>(std_dev: &[T], nx: usize) -> Result<(), Error> {
    if std_dev.len() != 1 && std_dev.len() != nx {
        return Err(invalid("std_dev", "must have length 1 or x.len()"));
    }
    if std_dev.iter().any(|s| !s.is_finite() || *s < T::ZERO) {
        return Err(invalid("std_dev", "must be finite and not negative"));
    }
    Ok(())
}

fn upfirdn_var<T: Float>(
    x: &[T],
    h: &[T],
    up: usize,
    down: usize,
    delay: usize,
    std_dev: &[T],
    out_std: &mut [T],
    n_out: usize,
) {
    for (n, o) in out_std.iter_mut().take(n_out).enumerate() {
        let t = n * down + delay;
        let (lo, hi) = taps(t, up, h.len(), x.len());
        let mut acc = T::ZERO;
        for i in lo..hi {
            let c = h.get(t - i * up).copied().unwrap_or(T::ZERO) * std_at(std_dev, i);
            acc = acc + c * c;
        }
        *o = acc.sqrt();
    }
}

/// Gives [`upfirdn`] with the uncertainty of each output. Use it when each sample of `x` has a
/// standard uncertainty.
///
/// **How it fits:** The values are the bits of [`upfirdn`]. [`resample_poly_u`] does the same for
/// the polyphase resampler. Read about [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// `std_dev` (unit of `x`) has length 1 or `x.len()`, finite and not negative; independent
/// errors; `h` has no uncertainty. `out_std[n] = sqrt(sum (h[n down - i up] s_i)^2)`, exact for a
/// linear map. Errors as [`upfirdn`] plus `std_dev` and `out_std` (length at least the result).
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::upfirdn_u;
/// let (mut out, mut sd) = ([0.0_f64; 4], [0.0_f64; 4]);
/// upfirdn_u(&[1.0, 2.0], &[1.0, 1.0], 2, 1, &[0.5], &mut out, &mut sd).unwrap();
/// assert_eq!(sd, [0.5, 0.5, 0.5, 0.5]);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/resample.md#upfirdn_u`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn upfirdn_u<T: Float>(
    x: &[T],
    h: &[T],
    up: usize,
    down: usize,
    std_dev: &[T],
    out: &mut [T],
    out_std: &mut [T],
) -> Result<usize, Error> {
    let n = upfirdn_len(x.len(), h.len(), up, down)?;
    check_std(std_dev, x.len())?;
    at_least("out", out.len(), n)?;
    at_least("out_std", out_std.len(), n)?;
    upfirdn_core(x, h, up, down, 0, out, n);
    upfirdn_var(x, h, up, down, 0, std_dev, out_std, n);
    Ok(n)
}

/// Tells you how many samples [`resample_poly`] writes. Use it to size `out`.
///
/// **How it fits:** Call it before [`resample_poly`] or [`resample_poly_kaiser`]; [`upfirdn_len`]
/// is the length without delay removal. Read about [sample-rate
/// conversion](https://en.wikipedia.org/wiki/Sample-rate_conversion) on English Wikipedia.
///
/// Returns `ceil(nx up / down)`. Errors: `nx`, `up` or `down` zero (`InvalidInput`), overflow
/// (`NoValue`).
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::resample_poly_len;
/// assert_eq!(resample_poly_len(10, 3, 2), Ok(15));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/resample.md#resample_poly_len`.
pub fn resample_poly_len(nx: usize, up: usize, down: usize) -> Result<usize, Error> {
    not_empty("x", nx)?;
    check_rates(up, down)?;
    Ok(nx.checked_mul(up).ok_or_else(too_large)?.div_ceil(down))
}

/// Tells you how many taps [`kaiser_lowpass`] writes. Use it to size the filter slice.
///
/// **How it fits:** Call it before [`kaiser_lowpass`] or [`resample_poly_kaiser`]. The filter
/// length is `2 half_width m + 1` with `m` the larger of the reduced `up` and `down`. Read about
/// [window functions](https://en.wikipedia.org/wiki/Window_function) on English Wikipedia.
///
/// Errors: `up`, `down` or `half_width` zero (`InvalidInput`), overflow (`NoValue`).
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::kaiser_filter_len;
/// assert_eq!(kaiser_filter_len(4, 6, 5), Ok(2 * 5 * 3 + 1));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/resample.md#kaiser_filter_len`.
pub fn kaiser_filter_len(up: usize, down: usize, half_width: usize) -> Result<usize, Error> {
    check_rates(up, down)?;
    if half_width == 0 {
        return Err(invalid("half_width", "must be at least 1"));
    }
    let (u, d) = reduce(up, down);
    u.max(d)
        .checked_mul(half_width)
        .and_then(|v| v.checked_mul(2))
        .and_then(|v| v.checked_add(1))
        .ok_or_else(too_large)
}

fn bessel_i0(v: f64) -> f64 {
    let q = v * v / 4.0;
    let (mut term, mut sum) = (1.0_f64, 1.0_f64);
    let mut k = 1.0_f64;
    while k < 1000.0 {
        term *= q / (k * k);
        sum += term;
        if term < sum * 1e-18 {
            break;
        }
        k += 1.0;
    }
    sum
}

/// Designs the Kaiser-window low-pass filter of [`resample_poly_kaiser`]. Use it to look at the
/// filter, or to change it and give it to [`resample_poly`].
///
/// **How it fits:** Size `h` with [`kaiser_filter_len`]. [`resample_poly`] uses the filter.
/// Read about [Kaiser window](https://en.wikipedia.org/wiki/Kaiser_window) on English Wikipedia.
///
/// Inputs: `up`, `down` at least 1 (reduced by their gcd first), `half_width` at least 1 (in
/// samples of the slower rate), `beta` finite in `0..=100` (window shape, no unit), `h` at least
/// `kaiser_filter_len(..)` long. Returns the length `L = 2 half_width m + 1`. The filter is
/// symmetric, has its centre at `D = (L - 1) / 2` and the pass-band gain `up` (reduced). Errors
/// name `up`, `down`, `half_width`, `beta` or `h`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::kaiser_lowpass;
/// let mut h = [0.0_f64; 5];
/// // Ratio 1: the filter is a unit impulse at the centre.
/// assert_eq!(kaiser_lowpass(1, 1, 2, 5.0, &mut h), Ok(5));
/// assert_eq!(h, [0.0, 0.0, 1.0, 0.0, 0.0]);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/resample.md#kaiser_lowpass`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn kaiser_lowpass<T: Float>(
    up: usize,
    down: usize,
    half_width: usize,
    beta: T,
    h: &mut [T],
) -> Result<usize, Error> {
    let len = kaiser_filter_len(up, down, half_width)?;
    let b = beta.to_f64();
    if !beta.is_finite() || !(0.0..=BETA_MAX).contains(&b) {
        return Err(invalid("beta", "must be finite and in 0..=100"));
    }
    at_least("h", h.len(), len)?;
    let (u, d) = reduce(up, down);
    let m = u.max(d);
    let centre = half_width * m;
    let norm = bessel_i0(b);
    let gain = index_f64(u) / index_f64(m);
    let (mf, cf) = (index_f64(m), index_f64(centre));
    for (j, o) in h.iter_mut().take(len).enumerate() {
        let dist = j.abs_diff(centre);
        let off = if j < centre {
            -index_f64(dist)
        } else {
            index_f64(dist)
        };
        let sinc = if dist == 0 {
            1.0
        } else if dist % m == 0 {
            0.0
        } else {
            let a = core::f64::consts::PI * off / mf;
            libm::sin(a) / a
        };
        let r = off / cf;
        let w = bessel_i0(b * libm::sqrt((1.0 - r * r).max(0.0))) / norm;
        *o = T::from_f64(gain * sinc * w);
    }
    Ok(len)
}

fn all_finite_in<T: Float>(name: &'static str, s: &[T]) -> Result<(), Error> {
    if s.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

fn poly_check<T: Float>(
    x: &[T],
    h: &[T],
    up: usize,
    down: usize,
    out_len: usize,
) -> Result<(usize, usize, usize, usize), Error> {
    let n = resample_poly_len(x.len(), up, down)?;
    not_empty("h", h.len())?;
    if h.len() % 2 == 0 {
        return Err(invalid(
            "h",
            "must have an odd length (a whole-sample delay)",
        ));
    }
    at_least("out", out_len, n)?;
    let (u, d) = reduce(up, down);
    Ok((n, u, d, (h.len() - 1) / 2))
}

/// Changes the sample rate by `up / down` with a filter of your own and removes the filter
/// delay. Use it when you have a designed filter.
///
/// **How it fits:** Size `out` with [`resample_poly_len`]. [`resample_poly_kaiser`] designs the
/// filter for you; [`upfirdn`] keeps the delay. Read about [sample-rate
/// conversion](https://en.wikipedia.org/wiki/Sample-rate_conversion) on English Wikipedia.
///
/// Inputs: `x` samples; `up`, `down` at least 1 (divided by their gcd; `h` must belong to the
/// reduced ratio); `h` an odd number of taps with pass-band gain `up` at the up-sampled rate;
/// `out` at least `ceil(nx up / down)` long. Returns that length. Sample 0 of `out` is at time 0
/// of `x`. The first and last `ceil(D / down)` samples (`D = (nh - 1) / 2`) are the edge region,
/// where the zero padding of `x` shows. Errors name `x`, `up`, `down`, `h` (empty or even length)
/// or `out`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::resample_poly;
/// // Test numbers: ratio 2/2 reduces to 1/1; the one-tap filter [1] copies the signal.
/// let mut out = [0.0_f64; 3];
/// assert_eq!(resample_poly(&[1.0, 2.0, 3.0], 2, 2, &[1.0], &mut out), Ok(3));
/// assert_eq!(out, [1.0, 2.0, 3.0]);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/resample.md#resample_poly`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn resample_poly<T: Float>(
    x: &[T],
    up: usize,
    down: usize,
    h: &[T],
    out: &mut [T],
) -> Result<usize, Error> {
    let (n, u, d, delay) = poly_check(x, h, up, down, out.len())?;
    all_finite_in("x", x)?;
    all_finite_in("h", h)?;
    upfirdn_core(x, h, u, d, delay, out, n);
    Ok(n)
}

/// Gives [`resample_poly`] with the uncertainty of each output. Use it when each sample of `x`
/// has a standard uncertainty.
///
/// **How it fits:** The values are the bits of [`resample_poly`]; [`upfirdn_u`] keeps the delay.
/// Read about [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty)
/// on English Wikipedia.
///
/// `std_dev` as for [`upfirdn_u`]; `out_std` at least the result length. Exact first-order
/// variance of a linear map; `h` has no uncertainty. Errors as [`resample_poly`] plus `std_dev`
/// and `out_std`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::resample_poly_u;
/// let (mut out, mut sd) = ([0.0_f64; 3], [0.0_f64; 3]);
/// resample_poly_u(&[1.0, 2.0, 3.0], 1, 1, &[1.0], &[0.25], &mut out, &mut sd).unwrap();
/// assert_eq!(sd, [0.25; 3]);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/resample.md#resample_poly_u`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn resample_poly_u<T: Float>(
    x: &[T],
    up: usize,
    down: usize,
    h: &[T],
    std_dev: &[T],
    out: &mut [T],
    out_std: &mut [T],
) -> Result<usize, Error> {
    let (n, u, d, delay) = poly_check(x, h, up, down, out.len())?;
    check_std(std_dev, x.len())?;
    at_least("out_std", out_std.len(), n)?;
    upfirdn_core(x, h, u, d, delay, out, n);
    upfirdn_var(x, h, u, d, delay, std_dev, out_std, n);
    Ok(n)
}

/// Changes the sample rate by `up / down` with a Kaiser-window low-pass filter that the library
/// designs. Use it for the plain call.
///
/// **How it fits:** `filter` is work memory of at least [`kaiser_filter_len`] elements; the
/// result length is [`resample_poly_len`]. [`resample_poly`] takes your own filter. Read about
/// [sample-rate conversion](https://en.wikipedia.org/wiki/Sample-rate_conversion) on English
/// Wikipedia.
///
/// Inputs: as [`resample_poly`], plus `half_width` (at least 1, samples of the slower rate; the
/// filter has `2 half_width m + 1` taps) and `beta` (`0..=100`). The design is
/// [`kaiser_lowpass`]. A sine well below both Nyquist limits keeps its amplitude and phase
/// outside the edge region of `ceil(half_width m / down)` output samples at each end. Errors name
/// the argument as in [`kaiser_lowpass`] and [`resample_poly`].
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::resample_poly_kaiser;
/// let x = [0.0_f64; 8];
/// let (mut out, mut filter) = ([1.0_f64; 16], [0.0_f64; 21]);
/// assert_eq!(resample_poly_kaiser(&x, 2, 1, 5, 6.0, &mut out, &mut filter), Ok(16));
/// assert_eq!(out, [0.0; 16]);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/resample.md#resample_poly_kaiser`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn resample_poly_kaiser<T: Float>(
    x: &[T],
    up: usize,
    down: usize,
    half_width: usize,
    beta: T,
    out: &mut [T],
    filter: &mut [T],
) -> Result<usize, Error> {
    resample_poly_len(x.len(), up, down)?;
    let len = kaiser_lowpass(up, down, half_width, beta, filter)?;
    resample_poly(x, up, down, filter.get(..len).unwrap_or(&[]), out)
}

/// The weight `K(r)` of input sample `j` for output `t`, with `r = t n - j m` (an integer).
/// The output is `(1 / n) sum_j x[j] K(r)`. `n m` fits in `usize` (checked by the caller).
fn fourier_weight(n: usize, m: usize, t: usize, j: usize) -> f64 {
    let nm = n.min(m);
    let h = (nm - 1) / 2;
    let period = n * m;
    let (a, b) = (t * n, j * m);
    // r mod (n m), without a negative number.
    let q = if a >= b {
        (a - b) % period
    } else {
        (period - (b - a) % period) % period
    };
    let mut k = if q == 0 {
        index_f64(2 * h + 1)
    } else {
        let w = core::f64::consts::PI * index_f64(q) / index_f64(period);
        libm::sin(index_f64(2 * h + 1) * w) / libm::sin(w)
    };
    if nm % 2 == 0 {
        // cos(pi nm r / (n m)) = cos(pi r / other); 2 other divides n m because nm is even.
        let other = n.max(m);
        let c = libm::cos(core::f64::consts::PI * index_f64(q % (2 * other)) / index_f64(other));
        k += if m < n { 2.0 * c } else { c };
    }
    k
}

fn fourier_check<T: Float>(x: &[T], out_len: usize) -> Result<(), Error> {
    not_empty("x", x.len())?;
    not_empty("out", out_len)?;
    x.len().checked_mul(out_len).ok_or_else(too_large)?;
    Ok(())
}

/// Resamples a periodic signal to a new length with the Fourier method. Use it for a signal that
/// repeats (whole periods).
///
/// **How it fits:** The new length is `out.len()`. [`resample_poly`] suits a signal that does not
/// repeat. Read about [Fourier series](https://en.wikipedia.org/wiki/Fourier_series) on English
/// Wikipedia.
///
/// Inputs: `x` one period (not empty), `out` the new period (not empty, length `m`). Returns `m`.
/// The result is the trigonometric polynomial of `x` (bins below the Nyquist limit of the shorter
/// length) sampled at `t n / m`; amplitudes are kept (not scaled by `m / n`). For an even `n`
/// the Nyquist bin splits in two when `m > n`; for an even `m < n` the two bins at `m / 2` are
/// added. Up and back to `n` returns `x` to rounding error (about `n m` epsilon). The sums run in
/// `f64` and are rounded once. Errors name `x` or `out` (empty), or `NoValue` for overflow.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::resample_fourier;
/// // Test numbers: a constant stays constant.
/// let mut out = [0.0_f64; 5];
/// resample_fourier(&[2.0, 2.0, 2.0], &mut out).unwrap();
/// assert!(out.iter().all(|v| (v - 2.0).abs() < 1e-14));
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/resample.md#resample_fourier`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn resample_fourier<T: Float>(x: &[T], out: &mut [T]) -> Result<usize, Error> {
    fourier_check(x, out.len())?;
    all_finite_in("x", x)?;
    let (n, m) = (x.len(), out.len());
    for (t, o) in out.iter_mut().enumerate() {
        let mut acc = 0.0_f64;
        for (j, v) in x.iter().enumerate() {
            acc += v.to_f64() * fourier_weight(n, m, t, j);
        }
        *o = T::from_f64(acc / index_f64(n));
    }
    if !out.iter().all(|v| v.is_finite()) {
        return Err(invalid("x", "the result overflows"));
    }
    Ok(m)
}

/// Gives [`resample_fourier`] with the uncertainty of each output. Use it when each sample of `x`
/// has a standard uncertainty.
///
/// **How it fits:** The values are the bits of [`resample_fourier`]. [`resample_poly_u`] is the
/// polyphase form. Read about [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// `std_dev` as for [`upfirdn_u`]; `out_std` has the length of `out`. Exact first-order variance
/// of the linear map `sum (K s_j / n)^2`. Errors as [`resample_fourier`] plus `std_dev` and
/// `out_std`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::resample::resample_fourier_u;
/// let (mut out, mut sd) = ([0.0_f64; 4], [0.0_f64; 4]);
/// resample_fourier_u(&[1.0, 2.0, 3.0, 4.0], &[0.0], &mut out, &mut sd).unwrap();
/// assert_eq!(sd, [0.0; 4]);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/resample.md#resample_fourier_u`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn resample_fourier_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    out: &mut [T],
    out_std: &mut [T],
) -> Result<usize, Error> {
    fourier_check(x, out.len())?;
    check_std(std_dev, x.len())?;
    at_least("out_std", out_std.len(), out.len())?;
    resample_fourier(x, out)?;
    let (n, m) = (x.len(), out.len());
    for (t, o) in out_std.iter_mut().take(m).enumerate() {
        let mut acc = 0.0_f64;
        for j in 0..n {
            let c = fourier_weight(n, m, t, j) * std_at(std_dev, j).to_f64() / index_f64(n);
            acc += c * c;
        }
        *o = T::from_f64(libm::sqrt(acc));
    }
    Ok(m)
}

#[rustfmt::skip]
#[path = "generated/resample.rs"]
mod forms;
pub use forms::*;

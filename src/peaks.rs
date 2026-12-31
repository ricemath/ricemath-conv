//! Peaks of a measured curve: find them and measure position, height, prominence, width and area.
//!
//! The specification is in `spec/peaks.yaml` and the tests are in `tests/peaks.rs`. The equations
//! come from the definitions below; no paper and no other library were read (`read: none`,
//! `locator: missing`). Fitting of peak shapes is not part of this module.
//!
//! # Definitions
//!
//! The curve is `y[i]` at the strictly increasing axis `x[i]` (even or uneven steps). Between
//! samples the curve is the straight line through the two neighbours (linear interpolation).
//!
//! * **Peak.** A sample `m` is a peak when the samples next to it are lower. A flat top (several
//!   equal samples with a lower sample on each side) is one peak; its index is the lower middle
//!   sample, `(first + last) / 2`, and its position is the middle of the flat top. The first and
//!   the last sample are never peaks (one side is not known). A flat curve has no peak.
//! * **Position.** For a single-sample top the parabola through the three samples
//!   `(m - 1, m, m + 1)` has its vertex at `x_m + t`, with `t = -b / (2 c)`; `b` and `c` are
//!   the slope and the curvature of the parabola at `x_m` (solved exactly for uneven steps).
//!   The vertex value is `fit_height`. `height` is the sample value `y[m]`.
//! * **Prominence.** Look left from the peak up to the first sample that is higher than
//!   `y[m]` (or the edge) and take the lowest value `left_min` there; the same on the right gives
//!   `right_min`. The prominence is `y[m] - max(left_min, right_min)`. The bases are the indices
//!   of those lowest values (the one nearest to the peak when several are equal).
//! * **Width.** The width at the fraction `f` is measured at the level
//!   `L = y[m] - f * prominence`. Walk outward from the peak to the first sample at or below
//!   `L`; the crossing is found by linear interpolation. `width = right_x - left_x`.
//!   With `f = 0.5` this is the full width at half height of a peak that stands on a flat
//!   baseline.
//! * **Area.** The trapezoid rule on the piecewise-linear curve between the limits `lo` and
//!   `hi` (they need not be samples; the curve is cut there by interpolation). With the local
//!   baseline, the straight line between the curve values at `lo` and at `hi` is subtracted.
//! * **Resolution** of two peaks: `R = (x_b - x_a) / ((w_a + w_b) / 2)`, the distance of the
//!   positions in units of the mean width (both widths measured with the same fraction).
//! * **Signal-to-noise ratio:** `S/N = prominence / sigma`, with `sigma` the standard deviation of
//!   a stretch of the curve that has no peak ([`noise_std`], divisor `n - 1`).
//!
//! # Limits
//!
//! [`PeakLimits`] holds the smallest height, prominence, width and distance. A peak that is
//! below one of them is dropped. When two peaks are nearer than the smallest distance (in
//! units of `x`), the lower one is dropped; the highest peaks are kept first and equal peaks
//! keep the one with the smaller index.
//!
//! The functions use real samples (`f32`, `f64`), allocate nothing and call no `libm` function.
//! Uncertainty: the `_u` forms of the two areas, the resolution and the signal-to-noise ratio
//! use the first-order rule for independent errors. Position, prominence and width have no `_u`
//! form (see `docs/expansion/peak-finding-rs.md`).

use crate::error::{Error, at_least, invalid, not_empty, too_large};
use crate::float::{Float, index_f64};

/// One peak with its measured values. `x` values have the unit of the axis, `y` values the unit
/// of the curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peak<T> {
    /// Index of the peak sample (lower middle sample of a flat top).
    pub index: usize,
    /// Position, refined with a parabola through three samples (middle of a flat top).
    pub position: T,
    /// The sample value `y[index]`.
    pub height: T,
    /// The value of the parabola at its vertex (equal to `height` for a flat top).
    pub fit_height: T,
    /// Height above the higher of the two lowest values on the left and on the right.
    pub prominence: T,
    /// Index of the lowest sample on the left.
    pub left_base: usize,
    /// Index of the lowest sample on the right.
    pub right_base: usize,
    /// Width at the chosen fraction (see the module doc).
    pub width: T,
    /// Axis value where the curve crosses the width level on the left.
    pub left_x: T,
    /// Axis value where the curve crosses the width level on the right.
    pub right_x: T,
}

/// A peak with all values zero; use `[Peak::default(); n]` to fill the output slice of
/// [`find_peaks`].
impl<T: Float> Default for Peak<T> {
    fn default() -> Self {
        Self {
            index: 0,
            position: T::ZERO,
            height: T::ZERO,
            fit_height: T::ZERO,
            prominence: T::ZERO,
            left_base: 0,
            right_base: 0,
            width: T::ZERO,
            left_x: T::ZERO,
            right_x: T::ZERO,
        }
    }
}

/// The limits of [`find_peaks`]. `None` means no limit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PeakLimits<T> {
    /// Smallest height `y[index]` (unit of `y`); any finite value.
    pub min_height: Option<T>,
    /// Smallest prominence (unit of `y`); finite, not negative.
    pub min_prominence: Option<T>,
    /// Smallest distance between two kept peaks (unit of `x`); finite, not negative.
    pub min_distance: Option<T>,
    /// Smallest width at `width_fraction` (unit of `x`); finite, not negative.
    pub min_width: Option<T>,
    /// The fraction of the prominence for the width, in `(0, 1]`; `0.5` is the half height.
    pub width_fraction: T,
}

/// No limit and the width at half height.
impl<T: Float> Default for PeakLimits<T> {
    fn default() -> Self {
        Self {
            min_height: None,
            min_prominence: None,
            min_distance: None,
            min_width: None,
            width_fraction: T::from_f64(0.5),
        }
    }
}

fn at<T: Float>(s: &[T], i: usize) -> T {
    s.get(i).copied().unwrap_or(T::ZERO)
}

fn check_curve<T: Float>(x: &[T], y: &[T]) -> Result<usize, Error> {
    not_empty("x", x.len())?;
    if y.len() != x.len() {
        return Err(invalid("y", "must have the length of x"));
    }
    if !x.iter().all(|v| v.is_finite()) {
        return Err(invalid("x", "must be finite"));
    }
    if !y.iter().all(|v| v.is_finite()) {
        return Err(invalid("y", "must be finite"));
    }
    if !x.windows(2).all(|w| at(w, 0) < at(w, 1)) {
        return Err(invalid("x", "must be strictly increasing"));
    }
    Ok(x.len())
}

fn check_limit<T: Float>(
    v: Option<T>,
    name: &'static str,
    not_negative: bool,
) -> Result<(), Error> {
    match v {
        Some(a) if !a.is_finite() || (not_negative && a < T::ZERO) => Err(invalid(
            name,
            if not_negative {
                "must be finite and not negative"
            } else {
                "must be finite"
            },
        )),
        _ => Ok(()),
    }
}

/// The length of the `work` slice of [`find_peaks`] for a curve of `n` samples: `2 * n`. Use it to
/// size `work`.
///
/// **How it fits:** [`find_peaks`] takes the slice that this gives. Read about
/// [Sorting algorithm](https://en.wikipedia.org/wiki/Sorting_algorithm).
///
/// # Errors
///
/// [`Error::NoValue`] when `2 * n` does not fit in `usize`.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_conv::peaks::find_peaks_work_len(10), Ok(20));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/peaks.md#find_peaks_work_len`.
pub fn find_peaks_work_len(n: usize) -> Result<usize, Error> {
    n.checked_mul(2).ok_or_else(too_large)
}

/// The last index of the flat top that holds `m`, and the first.
fn plateau<T: Float>(y: &[T], m: usize) -> (usize, usize) {
    let h = at(y, m);
    let same = |k: usize| {
        let v = at(y, k);
        (v - h).abs() <= T::ZERO
    };
    let mut first = m;
    while first > 0 && same(first - 1) {
        first -= 1;
    }
    let mut last = m;
    while last + 1 < y.len() && same(last + 1) {
        last += 1;
    }
    (first, last)
}

/// Vertex of the parabola through the samples around `m`: `(position, value)`.
fn vertex<T: Float>(x: &[T], y: &[T], m: usize) -> (T, T) {
    let (xm, h) = (at(x, m), at(y, m));
    let (u, v) = (at(x, m - 1) - xm, at(x, m + 1) - xm);
    let (d1, d2) = (at(y, m - 1) - h, at(y, m + 1) - h);
    let b = (d1 * v * v - d2 * u * u) / (u * v * (v - u));
    let c = (d1 - b * u) / (u * u);
    if c < T::ZERO {
        let two = T::from_f64(2.0);
        let four = T::from_f64(4.0);
        (xm - b / (two * c), h - b * b / (four * c))
    } else {
        (xm, h)
    }
}

/// Lowest value and its index on one side, stopping at a sample higher than `h`.
fn side_min<T: Float>(y: &[T], start: usize, h: T, left: bool) -> (T, usize) {
    let (mut low, mut at_low, mut k) = (h, start, start);
    loop {
        k = if left {
            match k.checked_sub(1) {
                Some(v) => v,
                None => break,
            }
        } else {
            k + 1
        };
        let Some(v) = y.get(k).copied() else { break };
        if v > h {
            break;
        }
        if v < low {
            low = v;
            at_low = k;
        }
    }
    (low, at_low)
}

/// Axis value where the curve first falls to `level` on one side of the flat top.
fn crossing<T: Float>(x: &[T], y: &[T], start: usize, level: T, left: bool) -> T {
    let mut k = start;
    loop {
        let next = if left { k.checked_sub(1) } else { Some(k + 1) };
        let Some(j) = next.filter(|j| *j < y.len()) else {
            return at(x, k);
        };
        if at(y, j) <= level {
            let (xa, xb, ya, yb) = (at(x, j), at(x, k), at(y, j), at(y, k));
            return xa + (level - ya) * (xb - xa) / (yb - ya);
        }
        k = j;
    }
}

fn measure<T: Float>(x: &[T], y: &[T], m: usize, fraction: T) -> Peak<T> {
    let (first, last) = plateau(y, m);
    let h = at(y, m);
    let (lmin, left_base) = side_min(y, first, h, true);
    let (rmin, right_base) = side_min(y, last, h, false);
    let prominence = h - if lmin > rmin { lmin } else { rmin };
    let level = h - fraction * prominence;
    let left_x = crossing(x, y, first, level, true);
    let right_x = crossing(x, y, last, level, false);
    let (position, fit_height) = if first < last {
        ((at(x, first) + at(x, last)) / T::from_f64(2.0), h)
    } else {
        vertex(x, y, m)
    };
    Peak {
        index: m,
        position,
        height: h,
        fit_height,
        prominence,
        left_base,
        right_base,
        width: right_x - left_x,
        left_x,
        right_x,
    }
}

/// Collects the peak indices (lower middle of a flat top) into `cand`; returns their number.
fn candidates<T: Float>(y: &[T], cand: &mut [usize]) -> usize {
    let (n, mut m, mut i) = (y.len(), 0, 1);
    while i + 1 < n {
        if at(y, i) > at(y, i - 1) {
            let (_, last) = plateau(y, i);
            if last + 1 < n && at(y, last + 1) < at(y, i) {
                if let Some(slot) = cand.get_mut(m) {
                    *slot = i + (last - i) / 2;
                }
                m += 1;
            }
            i = last + 1;
        } else {
            i += 1;
        }
    }
    m
}

fn passes<T: Float>(p: &Peak<T>, lim: &PeakLimits<T>) -> bool {
    lim.min_height.is_none_or(|v| p.height >= v)
        && lim.min_prominence.is_none_or(|v| p.prominence >= v)
        && lim.min_width.is_none_or(|v| p.width >= v)
}

/// Keeps the highest peaks first and drops the ones nearer than `dist`; flags: 0 open, 1 kept,
/// 2 dropped.
fn thin<T: Float>(x: &[T], y: &[T], cand: &[usize], flag: &mut [usize], dist: T) {
    loop {
        let mut best: Option<usize> = None;
        for (c, f) in flag.iter().enumerate() {
            let better = best.is_none_or(|b| {
                at(y, cand.get(c).copied().unwrap_or(0)) > at(y, cand.get(b).copied().unwrap_or(0))
            });
            if *f == 0 && better {
                best = Some(c);
            }
        }
        let Some(b) = best else { return };
        let xb = at(x, cand.get(b).copied().unwrap_or(0));
        for (c, f) in flag.iter_mut().enumerate() {
            let near = (at(x, cand.get(c).copied().unwrap_or(0)) - xb).abs() < dist;
            if *f == 0 {
                *f = if c == b {
                    1
                } else if near {
                    2
                } else {
                    0
                };
            }
        }
    }
}

/// Finds the peaks of a curve and measures them. This is the plain call: pass
/// `&PeakLimits::default()` for no limit.
///
/// **How it fits:** remove the background first with the functions of [`crate::baseline`];
/// then measure areas with [`peak_area`]. Read about [Prominence](https://en.wikipedia.org/wiki/Topographic_prominence).
///
/// `x` is the axis (strictly increasing, even or uneven steps), `y` the curve in any unit. The
/// peaks are written to `peaks` in the order of the index; `work` has [`find_peaks_work_len`]
/// values. The work is `O(n + m^2)` time with `m` peak candidates, plus the walk to the lower
/// bases of each peak.
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `x` (empty, not finite, not strictly increasing), `y` (length
/// or not finite, so a curve with NaN gives an error and writes nothing), `min_height`,
/// `min_prominence`, `min_distance`, `min_width` (not finite, or negative where that is not
/// allowed), `width_fraction` (not in `(0, 1]`), `work` (too short) or `peaks` (shorter than the
/// number of peaks found; nothing is written then).
///
/// # Example
///
/// ```
/// use ricemath_conv::peaks::{Peak, PeakLimits, find_peaks};
/// let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
/// let y = [0.0, 1.0, 3.0, 1.0, 0.0];
/// let mut peaks = [Peak::default(); 4];
/// let mut work = [0_usize; 10];
/// let n = find_peaks(&x, &y, &PeakLimits::default(), &mut peaks, &mut work).unwrap();
/// assert_eq!(n, 1);
/// assert_eq!((peaks[0].index, peaks[0].height, peaks[0].prominence), (2, 3.0, 3.0));
/// assert_eq!(peaks[0].width, 1.5);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/peaks.md#find_peaks`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn find_peaks<T: Float>(
    x: &[T],
    y: &[T],
    limits: &PeakLimits<T>,
    peaks: &mut [Peak<T>],
    work: &mut [usize],
) -> Result<usize, Error> {
    let n = check_curve(x, y)?;
    check_limit(limits.min_height, "min_height", false)?;
    check_limit(limits.min_prominence, "min_prominence", true)?;
    check_limit(limits.min_distance, "min_distance", true)?;
    check_limit(limits.min_width, "min_width", true)?;
    let f = limits.width_fraction;
    if !(f > T::ZERO && f <= T::ONE) {
        return Err(invalid("width_fraction", "must be in (0, 1]"));
    }
    at_least("work", work.len(), find_peaks_work_len(n)?)?;
    let (cand, flag) = work.split_at_mut(n);
    let m = candidates(y, cand);
    let cand = cand.get(..m).unwrap_or(&[]);
    let flag = flag.get_mut(..m).unwrap_or(&mut []);
    for (c, fl) in cand.iter().zip(flag.iter_mut()) {
        *fl = if passes(&measure(x, y, *c, f), limits) {
            0
        } else {
            2
        };
    }
    thin(x, y, cand, flag, limits.min_distance.unwrap_or(T::ZERO));
    let count = flag.iter().filter(|v| **v == 1).count();
    at_least("peaks", peaks.len(), count)?;
    let kept = cand.iter().zip(flag.iter()).filter(|(_, v)| **v == 1);
    for ((c, _), slot) in kept.zip(peaks.iter_mut()) {
        *slot = measure(x, y, *c, f);
    }
    if !peaks
        .get(..count)
        .unwrap_or(&[])
        .iter()
        .all(|p| p.fit_height.is_finite() && p.width.is_finite())
    {
        return Err(invalid("y", "a peak measure overflows"));
    }
    Ok(count)
}

fn check_area<T: Float>(x: &[T], y: &[T], lo: T, hi: T) -> Result<usize, Error> {
    let n = check_curve(x, y)?;
    if !lo.is_finite() || lo < at(x, 0) || lo >= hi {
        return Err(invalid("lo", "must be finite, at least x[0] and below hi"));
    }
    if !hi.is_finite() || hi > at(x, n - 1) {
        return Err(invalid("hi", "must be finite and at most the last x"));
    }
    Ok(n)
}

/// Interpolation weight `(xa..xb)` of the point `p`: `(p - xa) / (xb - xa)`.
fn alpha<T: Float>(xa: T, xb: T, p: T) -> T {
    (p - xa) / (xb - xa)
}

/// The segment `j` (and the weight on its right end) that holds `p`.
fn locate<T: Float>(x: &[T], p: T) -> (usize, T) {
    for (j, w) in x.windows(2).enumerate() {
        if p <= at(w, 1) {
            return (j, alpha(at(w, 0), at(w, 1), p));
        }
    }
    (0, T::ZERO)
}

/// Weights `(left, right)` of the segment `j` on its end samples in the area `lo..hi`.
fn segment_weights<T: Float>(x: &[T], j: usize, lo: T, hi: T) -> (T, T) {
    let (xa, xb) = (at(x, j), at(x, j + 1));
    if j + 1 >= x.len() {
        return (T::ZERO, T::ZERO);
    }
    let s = if xa > lo { xa } else { lo };
    let t = if xb < hi { xb } else { hi };
    if s >= t {
        return (T::ZERO, T::ZERO);
    }
    let (a, b) = (alpha(xa, xb, s), alpha(xa, xb, t));
    let half = (t - s) / T::from_f64(2.0);
    (half * (T::ONE - a + T::ONE - b), half * (a + b))
}

fn area_value<T: Float>(x: &[T], y: &[T], lo: T, hi: T) -> T {
    let mut sum = T::ZERO;
    for (j, w) in y.windows(2).enumerate() {
        let (wl, wr) = segment_weights(x, j, lo, hi);
        sum = sum + wl * at(w, 0) + wr * at(w, 1);
    }
    sum
}

fn value_at<T: Float>(x: &[T], y: &[T], p: T) -> T {
    let (j, a) = locate(x, p);
    at(y, j) * (T::ONE - a) + at(y, j + 1) * a
}

fn baseline_value<T: Float>(x: &[T], y: &[T], lo: T, hi: T) -> T {
    (hi - lo) * (value_at(x, y, lo) + value_at(x, y, hi)) / T::from_f64(2.0)
}

/// The area under the curve between `lo` and `hi` by the trapezoid rule, with the curve cut at
/// the limits by linear interpolation. The unit is the unit of `y` times the unit of `x`.
///
/// **How it fits:** [`peak_area_baseline`] subtracts a straight local baseline. Choose `lo` and
/// `hi` from the `left_x` and `right_x` of [`find_peaks`] or from the bases. The area depends on
/// the baseline you removed: compare only areas made the same way. Read about the
/// [Trapezoidal rule](https://en.wikipedia.org/wiki/Trapezoidal_rule).
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `x`, `y` (as for [`find_peaks`]), `lo` (not finite, below
/// `x[0]` or not below `hi`) or `hi` (not finite or above the last `x`).
///
/// # Example
///
/// ```
/// use ricemath_conv::peaks::peak_area;
/// let (x, y) = ([0.0_f64, 1.0, 2.0], [0.0, 2.0, 0.0]);
/// assert_eq!(peak_area(&x, &y, 0.0, 2.0), Ok(2.0));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/peaks.md#peak_area`.
pub fn peak_area<T: Float>(x: &[T], y: &[T], lo: T, hi: T) -> Result<T, Error> {
    check_area(x, y, lo, hi)?;
    Ok(area_value(x, y, lo, hi))
}

/// Gives the area of a peak above the straight line between its two limits. This is
/// [`peak_area`] with the line between the curve values at `lo` and at `hi` subtracted.
///
/// **How it fits:** use [`peak_area`] when the background is already removed. Read about
/// [Numerical integration](https://en.wikipedia.org/wiki/Numerical_integration).
///
/// # Errors
///
/// As [`peak_area`].
///
/// # Example
///
/// ```
/// use ricemath_conv::peaks::peak_area_baseline;
/// let (x, y) = ([0.0_f64, 1.0, 2.0], [1.0, 3.0, 1.0]);
/// assert_eq!(peak_area_baseline(&x, &y, 0.0, 2.0), Ok(2.0));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/peaks.md#peak_area_baseline`.
pub fn peak_area_baseline<T: Float>(x: &[T], y: &[T], lo: T, hi: T) -> Result<T, Error> {
    check_area(x, y, lo, hi)?;
    Ok(area_value(x, y, lo, hi) - baseline_value(x, y, lo, hi))
}

fn check_std<T: Float>(s: &[T], n: usize) -> Result<(), Error> {
    if (s.len() != 1 && s.len() != n) || !s.iter().all(|v| v.is_finite() && *v >= T::ZERO) {
        return Err(invalid(
            "std_y",
            "must hold 1 or y.len() finite values, not negative",
        ));
    }
    Ok(())
}

fn area_std<T: Float>(x: &[T], std_y: &[T], lo: T, hi: T, baseline: bool) -> T {
    let (jl, al) = locate(x, lo);
    let (jh, ah) = locate(x, hi);
    let half = (hi - lo) / T::from_f64(2.0);
    let point = |k: usize, j: usize, a: T| {
        if k == j {
            T::ONE - a
        } else if k == j + 1 {
            a
        } else {
            T::ZERO
        }
    };
    let mut var = T::ZERO;
    for k in 0..x.len() {
        let left = k
            .checked_sub(1)
            .map_or(T::ZERO, |p| segment_weights(x, p, lo, hi).1);
        let mut w = left + segment_weights(x, k, lo, hi).0;
        if baseline {
            w = w - half * (point(k, jl, al) + point(k, jh, ah));
        }
        let s = std_y
            .get(k)
            .or_else(|| std_y.first())
            .copied()
            .unwrap_or(T::ZERO);
        var = var + (w * s) * (w * s);
    }
    var.sqrt()
}

/// Gives the area of [`peak_area`] and its standard deviation. The deviation comes from the
/// standard uncertainties `std_y` of the samples (independent errors, first-order rule, exact
/// because the area is linear in `y`). Returns `(area, std)`.
///
/// **How it fits:** [`peak_area_baseline_u`] does the same with a local baseline. Read about
/// [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// As [`peak_area`], and [`Error::InvalidInput`] naming `std_y` (length not 1 or `y.len()`, not
/// finite or negative).
///
/// # Example
///
/// ```
/// use ricemath_conv::peaks::peak_area_u;
/// let (x, y) = ([0.0_f64, 1.0, 2.0], [0.0, 2.0, 0.0]);
/// let (a, s) = peak_area_u(&x, &y, &[1.0], 0.0, 2.0).unwrap();
/// assert_eq!(a, 2.0);
/// assert!((s - 1.5_f64.sqrt()).abs() < 1e-12);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/peaks.md#peak_area_u`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn peak_area_u<T: Float>(x: &[T], y: &[T], std_y: &[T], lo: T, hi: T) -> Result<(T, T), Error> {
    let n = check_area(x, y, lo, hi)?;
    check_std(std_y, n)?;
    Ok((area_value(x, y, lo, hi), area_std(x, std_y, lo, hi, false)))
}

/// As [`peak_area_baseline`], with the standard deviation of the area (see [`peak_area_u`]);
/// the errors of the two baseline end values are included. Returns `(area, std)`.
///
/// **How it fits:** [`peak_area_u`] does the same without a baseline. Read about
/// [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// As [`peak_area_u`].
///
/// # Example
///
/// ```
/// use ricemath_conv::peaks::peak_area_baseline_u;
/// let (x, y) = ([0.0_f64, 1.0, 2.0], [1.0, 3.0, 1.0]);
/// let (a, s) = peak_area_baseline_u(&x, &y, &[1.0], 0.0, 2.0).unwrap();
/// assert_eq!(a, 2.0);
/// assert!((s - 1.5_f64.sqrt()).abs() < 1e-12);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/peaks.md#peak_area_baseline_u`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn peak_area_baseline_u<T: Float>(
    x: &[T],
    y: &[T],
    std_y: &[T],
    lo: T,
    hi: T,
) -> Result<(T, T), Error> {
    let n = check_area(x, y, lo, hi)?;
    check_std(std_y, n)?;
    let area = area_value(x, y, lo, hi) - baseline_value(x, y, lo, hi);
    Ok((area, area_std(x, std_y, lo, hi, true)))
}

fn check_pair<T: Float>(a: &Peak<T>, b: &Peak<T>) -> Result<(), Error> {
    for (p, name) in [(a, "a"), (b, "b")] {
        if p.width <= T::ZERO || !p.width.is_finite() || !p.position.is_finite() {
            return Err(invalid(
                name,
                "must have a finite position and a width above 0",
            ));
        }
    }
    Ok(())
}

/// The resolution of two neighbour peaks, `R = |x_b - x_a| / ((w_a + w_b) / 2)`, without unit.
/// `R = 1` means the positions are one mean width apart.
///
/// **How it fits:** [`find_peaks`] gives the positions and the widths. Read about
/// [Resolution](https://en.wikipedia.org/wiki/Resolution_(chromatography)).
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `a` or `b` (width not above 0, or not finite).
///
/// # Example
///
/// ```
/// use ricemath_conv::peaks::{Peak, peak_resolution};
/// let mut a = Peak::<f64>::default();
/// let mut b = Peak::<f64>::default();
/// (a.position, a.width, b.position, b.width) = (0.0, 2.0, 4.0, 2.0);
/// assert_eq!(peak_resolution(&a, &b), Ok(2.0));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/peaks.md#peak_resolution`.
pub fn peak_resolution<T: Float>(a: &Peak<T>, b: &Peak<T>) -> Result<T, Error> {
    check_pair(a, b)?;
    let d = (b.position - a.position).abs();
    Ok(d / ((a.width + b.width) / T::from_f64(2.0)))
}

/// As [`peak_resolution`], with the standard deviation of `R` from the standard uncertainties of
/// the two positions and of the two widths (all independent, first-order rule). Returns
/// `(R, std)`.
///
/// **How it fits:** [`peak_resolution`] gives the value without the deviation. Read about
/// [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// As [`peak_resolution`], and [`Error::InvalidInput`] naming `std_position` or `std_width`
/// (not finite or negative).
///
/// # Example
///
/// ```
/// use ricemath_conv::peaks::{Peak, peak_resolution_u};
/// let mut a = Peak::<f64>::default();
/// let mut b = Peak::<f64>::default();
/// (a.position, a.width, b.position, b.width) = (0.0, 2.0, 4.0, 2.0);
/// let (r, s) = peak_resolution_u(&a, &b, [0.0, 0.0], [0.0, 0.0]).unwrap();
/// assert_eq!((r, s), (2.0, 0.0));
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/peaks.md#peak_resolution_u`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn peak_resolution_u<T: Float>(
    a: &Peak<T>,
    b: &Peak<T>,
    std_position: [T; 2],
    std_width: [T; 2],
) -> Result<(T, T), Error> {
    check_pair(a, b)?;
    for (s, name) in [(std_position, "std_position"), (std_width, "std_width")] {
        if !s.iter().all(|v| v.is_finite() && *v >= T::ZERO) {
            return Err(invalid(name, "must be finite and not negative"));
        }
    }
    let r = peak_resolution(a, b)?;
    let w = a.width + b.width;
    let (dx, dw) = (T::from_f64(2.0) / w, r / w);
    let [p0, p1] = std_position;
    let [w0, w1] = std_width;
    let var = dx * dx * (p0 * p0 + p1 * p1) + dw * dw * (w0 * w0 + w1 * w1);
    Ok((r, var.sqrt()))
}

/// The standard deviation of the samples of a stretch of curve that holds no peak, with the
/// divisor `n - 1` (unit of `y`). Remove a sloping background first
/// (see [`crate::baseline`]); a drift inflates the value.
///
/// **How it fits:** [`peak_snr`] takes this value as `noise`. Read about
/// [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `y` (fewer than 2 samples, or not finite).
///
/// # Example
///
/// ```
/// use ricemath_conv::peaks::noise_std;
/// assert_eq!(noise_std(&[1.0_f64, 3.0]), Ok(2.0_f64.sqrt()));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/peaks.md#noise_std`.
pub fn noise_std<T: Float>(y: &[T]) -> Result<T, Error> {
    if y.len() < 2 {
        return Err(invalid("y", "needs at least 2 samples"));
    }
    if !y.iter().all(|v| v.is_finite()) {
        return Err(invalid("y", "must be finite"));
    }
    let n = T::from_f64(index_f64(y.len()));
    let mean = y.iter().fold(T::ZERO, |s, v| s + *v) / n;
    let ss = y.iter().fold(T::ZERO, |s, v| s + (*v - mean) * (*v - mean));
    Ok((ss / (n - T::ONE)).sqrt())
}

fn check_noise<T: Float>(noise: T) -> Result<(), Error> {
    if noise.is_finite() && noise > T::ZERO {
        Ok(())
    } else {
        Err(invalid("noise", "must be finite and above 0"))
    }
}

/// The signal-to-noise ratio of a peak, `prominence / noise`, without unit. `noise` is the
/// standard deviation of a peak-free stretch, for example from [`noise_std`].
///
/// **How it fits:** [`peak_snr_u`] adds the deviation. Read about
/// [Signal-to-noise ratio](https://en.wikipedia.org/wiki/Signal-to-noise_ratio).
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `noise` (not finite or not above 0).
///
/// # Example
///
/// ```
/// use ricemath_conv::peaks::{Peak, peak_snr};
/// let mut p = Peak::<f64>::default();
/// p.prominence = 10.0;
/// assert_eq!(peak_snr(&p, 2.0), Ok(5.0));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/peaks.md#peak_snr`.
pub fn peak_snr<T: Float>(peak: &Peak<T>, noise: T) -> Result<T, Error> {
    check_noise(noise)?;
    let fields = [
        peak.position,
        peak.height,
        peak.fit_height,
        peak.prominence,
        peak.width,
    ];
    if !fields.iter().all(|v| v.is_finite()) {
        return Err(invalid("peak", "must have finite fields"));
    }
    Ok(peak.prominence / noise)
}

/// As [`peak_snr`], with the standard deviation of the ratio from the standard uncertainties of
/// the prominence and of the noise value (independent, first-order rule). Returns `(S/N, std)`.
///
/// **How it fits:** [`peak_snr`] gives the value without the deviation. Read about
/// [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// As [`peak_snr`], and [`Error::InvalidInput`] naming `std_prominence` or `std_noise` (not
/// finite or negative).
///
/// # Example
///
/// ```
/// use ricemath_conv::peaks::{Peak, peak_snr_u};
/// let mut p = Peak::<f64>::default();
/// p.prominence = 10.0;
/// assert_eq!(peak_snr_u(&p, 2.0, 1.0, 0.0), Ok((5.0, 0.5)));
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/peaks.md#peak_snr_u`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn peak_snr_u<T: Float>(
    peak: &Peak<T>,
    noise: T,
    std_prominence: T,
    std_noise: T,
) -> Result<(T, T), Error> {
    check_noise(noise)?;
    for (s, name) in [(std_prominence, "std_prominence"), (std_noise, "std_noise")] {
        if !(s.is_finite() && s >= T::ZERO) {
            return Err(invalid(name, "must be finite and not negative"));
        }
    }
    let r = peak.prominence / noise;
    let (a, b) = (std_prominence / noise, r * std_noise / noise);
    Ok((r, (a * a + b * b).sqrt()))
}

#[rustfmt::skip]
#[path = "generated/peaks.rs"]
mod forms;
pub use forms::*;

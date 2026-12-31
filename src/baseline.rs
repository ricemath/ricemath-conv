//! Baseline correction of a measured curve: estimate the slowly changing background under the
//! peaks and subtract it.
//!
//! The specification is in `spec/baseline.yaml` and the tests are in `tests/baseline.rs`. The
//! equations come from the definitions below; no paper and no other library were read (`read:
//! none`, `locator: missing`).
//!
//! **A baseline choice changes the peak area.** Two baselines under the same peak give two
//! different areas after the subtraction. Report the method and every tuning value with the area,
//! and compare areas only when they used the same baseline.
//!
//! # Definitions
//!
//! Every function takes a curve `y[i]` (and, where it is needed, the axis `x[i]`) and writes the
//! baseline `b[i]` and the corrected curve `c[i] = y[i] - b[i]`. The caller gives every tuning
//! value; nothing is chosen for you.
//!
//! * **Two ranges** ([`baseline_two_ranges`]): the least-squares straight line `b = a + s x`
//!   through the points whose `x` lies in one of two ranges that you know to hold no peak:
//!   `s = Sxy / Sxx` and `a = mean(y) - s mean(x)` over those points. A line is removed exactly
//!   (up to rounding).
//! * **Polynomial with clipping** ([`baseline_polynomial`]): the least-squares polynomial of a
//!   low degree `p`, written in the Chebyshev basis `T_k(t)` of `t = (2x - x_min - x_max) /
//!   (x_max - x_min)` and solved from the normal equations. After each fit the data are clipped,
//!   `y'_i = min(y_i, b_i)`, so points in a peak (above the fit) do not pull the fit up; the
//!   fit and the clip are repeated `clips` times. A polynomial of degree `p` without a peak is
//!   returned (up to rounding) because the first fit is exact and the clip changes nothing.
//! * **Penalized least squares** ([`baseline_asls`]): the baseline `z` minimizes
//!   `sum_i w_i (y_i - z_i)^2 + lambda sum_i (z_{i-1} - 2 z_i + z_{i+1})^2`, so
//!   `(W + lambda D^T D) z = W y`, where `D` is the second-difference matrix and `W = diag(w)`.
//!   The weights are asymmetric: `w_i = p` where `y_i > z_i` (a peak) and `w_i = 1 - p` elsewhere.
//!   Start with `w = 1`; solve, update `w`, and repeat until the largest change of `z` is at most
//!   `tol` times the largest `|y|`, or `max_iter` solves were done. The matrix is symmetric,
//!   positive definite and has five diagonals; it is factored as `L D L^T` in the caller memory.
//! * **Blank** ([`baseline_blank`]): `b[i] = scale * blank[i]`, a curve measured without the
//!   sample.
//!
//! # Tuning values
//!
//! * `lambda` (smoothness): larger gives a stiffer, straighter baseline. Typical values are
//!   `1e2` to `1e9` and depend on the number of points.
//! * `p` (asymmetry): the weight of points above the baseline, between 0 and 1 (not included).
//!   Small `p` (for example `0.001` to `0.05`) makes peaks pull the baseline very little.
//! * `max_iter`, `tol`: stop rules for the weight loop. If the loop does not converge, the call
//!   gives an error and the last iterate is still written to `baseline` and `corrected`.
//! * `degree`, `clips`: degree of the polynomial (0 to 8) and number of clip rounds.
//!
//! Uncertainty: [`baseline_blank_u`] gives the first-order standard deviation of the corrected
//! curve. The other methods have none: the penalized and the clipped fits change their weights
//! with the data, so the map is not linear, and the two-range line is left out in this row (see
//! `docs/expansion/baseline-correction-rs.md`).
//!
//! The functions use real samples (`f32`, `f64`), allocate nothing and use no `libm` call. The
//! penalized method needs `f64` work memory of [`baseline_asls_work_len`] values.

use crate::error::{Error, at_least, invalid, not_empty, too_large};
use crate::float::{Float, index_f64};

/// The largest polynomial degree of [`baseline_polynomial`].
pub const MAX_DEGREE: usize = 8;

fn all_finite_in<T: Float>(v: &[T], name: &'static str) -> Result<(), Error> {
    if v.iter().all(|s| s.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks `x`, `y` and the two outputs; returns `n`.
fn check_xy<T: Float>(x: &[T], y: &[T], baseline: &[T], corrected: &[T]) -> Result<usize, Error> {
    not_empty("x", x.len())?;
    if y.len() != x.len() {
        return Err(invalid("y", "must have the length of x"));
    }
    all_finite_in(x, "x")?;
    all_finite_in(y, "y")?;
    at_least("baseline", baseline.len(), x.len())?;
    at_least("corrected", corrected.len(), x.len())?;
    Ok(x.len())
}

fn finish<T: Float>(y: &[T], baseline: &mut [T], corrected: &mut [T]) {
    for ((c, b), v) in corrected.iter_mut().zip(baseline.iter()).zip(y) {
        *c = *v - *b;
    }
}

/// Subtracts the straight line through two ranges that hold no peak. Use it when you know two
/// stretches of the curve with only background.
///
/// **How it fits:** [`baseline_polynomial`] bends the baseline, and [`baseline_blank`] uses a measured
/// curve. Read about [Linear least squares](https://en.wikipedia.org/wiki/Linear_least_squares).
///
/// The line is the least-squares line through the points whose `x` lies in `left` or in `right`
/// (each range is `[low, high]`, ends included). The curve `y` and the axis `x` have the same
/// unit as given; `baseline` has the unit of `y`. The baseline choice changes the peak area.
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `x` (empty, not finite, or fewer than 2 points with two
/// distinct `x` in the ranges), `y`, `left` or `right` (not finite or `low > high`), `baseline`
/// or `corrected` (shorter than `x`).
///
/// # Example
///
/// ```
/// use ricemath_conv::baseline::baseline_two_ranges;
/// let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0, 5.0];
/// let y = [1.0, 2.0, 9.0, 4.0, 5.0, 6.0]; // line 1 + x with a peak at x = 2
/// let (mut b, mut c) = ([0.0; 6], [0.0; 6]);
/// baseline_two_ranges(&x, &y, [0.0, 1.0], [3.0, 5.0], &mut b, &mut c).unwrap();
/// assert!((c[2] - 6.0).abs() < 1e-12 && c[0].abs() < 1e-12);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/baseline.md#baseline_two_ranges`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn baseline_two_ranges<T: Float>(
    x: &[T],
    y: &[T],
    left: [T; 2],
    right: [T; 2],
    baseline: &mut [T],
    corrected: &mut [T],
) -> Result<usize, Error> {
    let n = check_xy(x, y, baseline, corrected)?;
    for (r, name) in [(left, "left"), (right, "right")] {
        if !(r[0].is_finite() && r[1].is_finite() && r[0] <= r[1]) {
            return Err(invalid(name, "must be finite with low <= high"));
        }
    }
    let inside = |v: T| (v >= left[0] && v <= left[1]) || (v >= right[0] && v <= right[1]);
    let (mut count, mut sx, mut sy) = (0.0_f64, 0.0_f64, 0.0_f64);
    for (xv, yv) in x.iter().zip(y) {
        if inside(*xv) {
            count += 1.0;
            sx += xv.to_f64();
            sy += yv.to_f64();
        }
    }
    if count < 2.0 {
        return Err(invalid("x", "needs at least 2 points in the two ranges"));
    }
    let (mx, my) = (sx / count, sy / count);
    let (mut sxx, mut sxy) = (0.0_f64, 0.0_f64);
    for (xv, yv) in x.iter().zip(y) {
        if inside(*xv) {
            let dx = xv.to_f64() - mx;
            sxx += dx * dx;
            sxy += dx * (yv.to_f64() - my);
        }
    }
    if sxx <= 0.0 {
        return Err(invalid("x", "needs two different x values in the ranges"));
    }
    let slope = sxy / sxx;
    for (b, xv) in baseline.iter_mut().zip(x) {
        *b = T::from_f64(my + slope * (xv.to_f64() - mx));
    }
    finish(y, baseline, corrected);
    if !baseline
        .get(..n)
        .unwrap_or(&[])
        .iter()
        .all(|v| v.is_finite())
    {
        return Err(invalid("y", "the baseline overflows"));
    }
    Ok(n)
}

/// The value at `i`, or 0 beyond the end (no panic).
fn rd(a: &[f64], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(0.0)
}

fn wr(a: &mut [f64], i: usize, v: f64) {
    if let Some(s) = a.get_mut(i) {
        *s = v;
    }
}

fn add(a: &mut [f64], i: usize, v: f64) {
    if let Some(s) = a.get_mut(i) {
        *s += v;
    }
}

fn fabs(v: f64) -> f64 {
    if v < 0.0 { -v } else { v }
}

const M: usize = MAX_DEGREE + 1;
/// Row length of the augmented normal-equation matrix.
const STRIDE: usize = M + 1;

/// The Chebyshev values `T_0 ..= T_degree` at `t`.
fn cheb(t: f64, degree: usize, out: &mut [f64; M]) {
    let (mut p0, mut p1) = (1.0, t);
    for (k, slot) in out.iter_mut().enumerate().take(degree + 1) {
        *slot = match k {
            0 => 1.0,
            1 => t,
            _ => {
                let next = 2.0 * t * p1 - p0;
                p0 = p1;
                p1 = next;
                next
            }
        };
    }
}

/// The augmented normal equations of the fit to `(x, yw)`, `yw[i] = min(y[i], clip[i])` when
/// `clip` is given.
fn normal_equations<T: Float>(
    x: &[T],
    y: &[T],
    clip: Option<&[T]>,
    degree: usize,
    span: (f64, f64),
) -> [f64; M * STRIDE] {
    let m = degree + 1;
    let mut g = [0.0_f64; M * STRIDE];
    let mut tk = [0.0_f64; M];
    for (i, (xv, yv)) in x.iter().zip(y).enumerate() {
        let t = (2.0 * xv.to_f64() - span.0 - span.1) / (span.1 - span.0);
        let mut v = yv.to_f64();
        if let Some(c) = clip.and_then(|c| c.get(i)) {
            v = v.min(c.to_f64());
        }
        cheb(t, degree, &mut tk);
        for k in 0..m {
            for l in 0..m {
                add(&mut g, k * STRIDE + l, rd(&tk, k) * rd(&tk, l));
            }
            add(&mut g, k * STRIDE + m, rd(&tk, k) * v);
        }
    }
    g
}

/// Solves the augmented `m x m` system in `g` (Gauss with partial pivoting).
fn solve_normal(g: &mut [f64], m: usize, n_points: usize) -> Result<[f64; M], Error> {
    let floor = 1e-12 * index_f64(n_points);
    for col in 0..m {
        let mut piv = col;
        for r in col + 1..m {
            if fabs(rd(g, r * STRIDE + col)) > fabs(rd(g, piv * STRIDE + col)) {
                piv = r;
            }
        }
        if fabs(rd(g, piv * STRIDE + col)) <= floor {
            return Err(invalid("x", "too few different x values for the degree"));
        }
        for c in 0..=m {
            let (a, b) = (rd(g, col * STRIDE + c), rd(g, piv * STRIDE + c));
            wr(g, col * STRIDE + c, b);
            wr(g, piv * STRIDE + c, a);
        }
        for r in col + 1..m {
            let f = rd(g, r * STRIDE + col) / rd(g, col * STRIDE + col);
            for c in col..=m {
                add(g, r * STRIDE + c, -f * rd(g, col * STRIDE + c));
            }
        }
    }
    let mut coef = [0.0_f64; M];
    for k in (0..m).rev() {
        let mut s = rd(g, k * STRIDE + m);
        for l in k + 1..m {
            s -= rd(g, k * STRIDE + l) * rd(&coef, l);
        }
        wr(&mut coef, k, s / rd(g, k * STRIDE + k));
    }
    Ok(coef)
}

/// Subtracts a low-degree polynomial fitted to the points that are not in a peak. Use it when the
/// background is smooth and no clean range is known.
///
/// **How it fits:** [`baseline_two_ranges`] is the degree 1 case with chosen ranges, and
/// [`baseline_asls`] bends more. Read about [Polynomial regression](https://en.wikipedia.org/wiki/Polynomial_regression).
///
/// The first fit uses all points; each of the `clips` further fits uses `min(y, baseline)` of
/// the previous fit, so points above the fit lose their pull. `degree` is 0 to
/// [`MAX_DEGREE`]; `clips = 0` is the plain least-squares polynomial. Units: `baseline` has the
/// unit of `y`. The baseline choice changes the peak area.
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `x` (empty, not finite, all equal, or fewer distinct values
/// than `degree + 1`), `y` (length or not finite), `degree` (above [`MAX_DEGREE`] or not less
/// than `x.len()`), `baseline` or `corrected` (shorter than `x`).
///
/// # Example
///
/// ```
/// use ricemath_conv::baseline::baseline_polynomial;
/// let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
/// let y: Vec<f64> = x.iter().map(|v| 1.0 + 0.5 * v + 0.25 * v * v).collect();
/// let (mut b, mut c) = ([0.0; 7], [0.0; 7]);
/// baseline_polynomial(&x, &y, 2, 0, &mut b, &mut c).unwrap();
/// assert!(c.iter().all(|v| v.abs() < 1e-12));
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/baseline.md#baseline_polynomial`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn baseline_polynomial<T: Float>(
    x: &[T],
    y: &[T],
    degree: usize,
    clips: usize,
    baseline: &mut [T],
    corrected: &mut [T],
) -> Result<usize, Error> {
    let n = check_xy(x, y, baseline, corrected)?;
    if degree > MAX_DEGREE || degree >= n {
        return Err(invalid("degree", "must be at most 8 and less than x.len()"));
    }
    let first = x.first().map_or(0.0, |v| v.to_f64());
    let (lo, hi) = x.iter().fold((first, first), |(a, b), v| {
        (a.min(v.to_f64()), b.max(v.to_f64()))
    });
    if hi <= lo {
        return Err(invalid("x", "needs at least two different values"));
    }
    if clips > 10_000 {
        return Err(invalid("clips", "must be at most 10000"));
    }
    for round in 0..=clips {
        let clip = if round == 0 { None } else { Some(&*baseline) };
        let mut g = normal_equations(x, y, clip, degree, (lo, hi));
        let coef = solve_normal(&mut g, degree + 1, n)?;
        let mut tk = [0.0_f64; M];
        for (b, xv) in baseline.iter_mut().zip(x) {
            cheb((2.0 * xv.to_f64() - lo - hi) / (hi - lo), degree, &mut tk);
            let s = coef
                .iter()
                .zip(tk.iter())
                .take(degree + 1)
                .fold(0.0, |acc, (c, t)| acc + c * t);
            *b = T::from_f64(s);
        }
    }
    finish(y, baseline, corrected);
    if !baseline
        .get(..n)
        .unwrap_or(&[])
        .iter()
        .all(|v| v.is_finite())
    {
        return Err(invalid("y", "the baseline overflows"));
    }
    Ok(n)
}

/// The `f64` work length of [`baseline_asls`] for `n` points (`6 n`). Use it to size `work`.
///
/// **How it fits:** [`baseline_asls`] takes the slice that this gives. Read about
/// [Band matrix](https://en.wikipedia.org/wiki/Band_matrix).
///
/// # Errors
///
/// [`Error::NoValue`] when `6 n` does not fit in `usize`.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_conv::baseline::baseline_asls_work_len(10), Ok(60));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/baseline.md#baseline_asls_work_len`.
pub fn baseline_asls_work_len(n: usize) -> Result<usize, Error> {
    n.checked_mul(6).ok_or_else(too_large)
}

/// The five-diagonal system `W + lambda D^T D` (lower part: `dg`, `m1`, `m2`) and the right side
/// `W y` in `z`.
fn asls_system<T: Float>(lam: f64, w: &[f64], y: &[T], bands: &mut Bands<'_>) {
    bands.dg.fill(0.0);
    bands.m1.fill(0.0);
    bands.m2.fill(0.0);
    for r in 0..y.len().saturating_sub(2) {
        add(bands.dg, r, 1.0);
        add(bands.dg, r + 1, 4.0);
        add(bands.dg, r + 2, 1.0);
        add(bands.m1, r + 1, -2.0);
        add(bands.m1, r + 2, -2.0);
        add(bands.m2, r + 2, 1.0);
    }
    for (i, (wi, yi)) in w.iter().zip(y).enumerate() {
        wr(bands.dg, i, rd(bands.dg, i) * lam + wi);
        wr(bands.m1, i, rd(bands.m1, i) * lam);
        wr(bands.m2, i, rd(bands.m2, i) * lam);
        wr(bands.z, i, wi * yi.to_f64());
    }
}

/// The three work slices of the banded `L D L^T` solve and the right side / solution `z`.
struct Bands<'a> {
    dg: &'a mut [f64],
    m1: &'a mut [f64],
    m2: &'a mut [f64],
    z: &'a mut [f64],
}

/// `L D L^T` factorization (rows in order) and the solve; `z` holds the solution.
fn asls_solve(n: usize, b: &mut Bands<'_>) -> Result<(), Error> {
    for i in 0..n {
        let d1 = i.checked_sub(1).map_or(0.0, |j| rd(b.dg, j));
        let d2 = i.checked_sub(2).map_or(0.0, |j| rd(b.dg, j));
        let l2 = if i >= 2 { rd(b.m2, i) / d2 } else { 0.0 };
        let prev = i.checked_sub(1).map_or(0.0, |j| rd(b.m1, j));
        let l1 = if i >= 1 {
            (rd(b.m1, i) - l2 * d2 * prev) / d1
        } else {
            0.0
        };
        let d = rd(b.dg, i) - l1 * l1 * d1 - l2 * l2 * d2;
        if d <= 0.0 || !d.is_finite() {
            return Err(Error::NoValue {
                reason: "the penalized system is not positive definite in f64",
            });
        }
        wr(b.m1, i, l1);
        wr(b.m2, i, l2);
        wr(b.dg, i, d);
    }
    for i in 0..n {
        let a = i.checked_sub(1).map_or(0.0, |j| rd(b.m1, i) * rd(b.z, j));
        let c = i.checked_sub(2).map_or(0.0, |j| rd(b.m2, i) * rd(b.z, j));
        add(b.z, i, -(a + c));
    }
    for (zi, d) in b.z.iter_mut().zip(b.dg.iter()) {
        *zi /= d;
    }
    for i in (0..n).rev() {
        let a = rd(b.m1, i + 1) * rd(b.z, i + 1);
        let c = rd(b.m2, i + 2) * rd(b.z, i + 2);
        add(b.z, i, -(a + c));
    }
    Ok(())
}

/// Penalized least-squares baseline with asymmetric weights. Use it for a curved background under
/// many peaks.
///
/// **How it fits:** [`baseline_polynomial`] is the fixed-shape choice, and
/// [`baseline_asls_work_len`] sizes `work`. Read about [Whittaker smoother](https://en.wikipedia.org/wiki/Whittaker%E2%80%93Henderson_smoothing).
///
/// Solves `(W + lambda D^T D) z = W y` (see the module doc) with `w = p` above the baseline and
/// `1 - p` elsewhere, until the largest change of `z` is at most `tol * max|y|` or `max_iter`
/// solves were done. `lambda` is the smoothness (larger is stiffer), `p` the asymmetry in
/// `(0, 1)`. Needs at least 3 points. Returns the number of solves done. The baseline choice
/// changes the peak area. `work` holds `f64` values: at least [`baseline_asls_work_len`]`(n)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `y` (fewer than 3 points or not finite), `lambda` (not finite
/// or not positive), `p` (outside `(0, 1)`), `max_iter` (0), `tol` (not finite or negative),
/// `baseline`, `corrected` or `work` (too short). [`Error::NoValue`] when the loop did not
/// converge in `max_iter` solves (the last iterate is in `baseline` and `corrected`), or the
/// matrix is not positive definite in `f64`.
///
/// # Example
///
/// ```
/// use ricemath_conv::baseline::baseline_asls;
/// let y: Vec<f64> = (0..20).map(|i| 2.0 + 0.1 * f64::from(i)).collect(); // a line, no peak
/// let (mut b, mut c, mut w) = ([0.0; 20], [0.0; 20], [0.0; 120]);
/// let it = baseline_asls(&y, 1e3, 0.01, 50, 1e-9, &mut b, &mut c, &mut w).unwrap();
/// assert!(it >= 1 && c.iter().all(|v| v.abs() < 1e-6));
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/baseline.md#baseline_asls`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn baseline_asls<T: Float>(
    y: &[T],
    lambda: T,
    p: T,
    max_iter: usize,
    tol: T,
    baseline: &mut [T],
    corrected: &mut [T],
    work: &mut [f64],
) -> Result<usize, Error> {
    let n = y.len();
    if n < 3 {
        return Err(invalid("y", "needs at least 3 points"));
    }
    all_finite_in(y, "y")?;
    if !(lambda.is_finite() && lambda > T::ZERO) {
        return Err(invalid("lambda", "must be finite and positive"));
    }
    if !(p > T::ZERO && p < T::ONE) {
        return Err(invalid("p", "must be between 0 and 1, ends not included"));
    }
    if max_iter == 0 {
        return Err(invalid("max_iter", "must be at least 1"));
    }
    if !(tol.is_finite() && tol >= T::ZERO) {
        return Err(invalid("tol", "must be finite and not negative"));
    }
    at_least("baseline", baseline.len(), n)?;
    at_least("corrected", corrected.len(), n)?;
    let need = baseline_asls_work_len(n)?;
    at_least("work", work.len(), need)?;
    // Cut the work slice to the needed length, so that the last part `zp` has length n.
    let (work, _) = work.split_at_mut(need);
    let pw = p.to_f64();
    let limit = tol.to_f64() * y.iter().fold(0.0_f64, |m, v| m.max(fabs(v.to_f64())));
    let (w, rest) = work.split_at_mut(n);
    let (dg, rest) = rest.split_at_mut(n);
    let (m1, rest) = rest.split_at_mut(n);
    let (m2, rest) = rest.split_at_mut(n);
    let (z, zp) = rest.split_at_mut(n);
    let mut bands = Bands { dg, m1, m2, z };
    w.fill(1.0);
    let mut done = 0;
    let mut converged = false;
    while done < max_iter && !converged {
        asls_system(lambda.to_f64(), w, y, &mut bands);
        asls_solve(n, &mut bands)?;
        done += 1;
        let change = bands
            .z
            .iter()
            .zip(zp.iter())
            .fold(0.0_f64, |m, (a, b)| m.max(fabs(a - b)));
        converged = done > 1 && change <= limit;
        zp.copy_from_slice(bands.z);
        for (wi, (yi, zi)) in w.iter_mut().zip(y.iter().zip(zp.iter())) {
            *wi = if yi.to_f64() > *zi { pw } else { 1.0 - pw };
        }
    }
    for (b, v) in baseline.iter_mut().zip(zp.iter()) {
        *b = T::from_f64(*v);
    }
    finish(y, baseline, corrected);
    if !baseline
        .get(..y.len())
        .unwrap_or(&[])
        .iter()
        .all(|v| v.is_finite())
    {
        return Err(invalid("y", "the baseline overflows"));
    }
    if converged {
        Ok(done)
    } else {
        Err(Error::NoValue {
            reason: "the weight iteration did not converge",
        })
    }
}

fn check_blank<T: Float>(
    y: &[T],
    blank: &[T],
    scale: T,
    baseline: &[T],
    corrected: &[T],
) -> Result<usize, Error> {
    not_empty("y", y.len())?;
    if blank.len() != y.len() {
        return Err(invalid("blank", "must have the length of y"));
    }
    all_finite_in(y, "y")?;
    all_finite_in(blank, "blank")?;
    if !scale.is_finite() {
        return Err(invalid("scale", "must be finite"));
    }
    at_least("baseline", baseline.len(), y.len())?;
    at_least("corrected", corrected.len(), y.len())?;
    Ok(y.len())
}

/// Subtracts a measured blank curve times a scale factor: `baseline = scale * blank`. Use it when
/// a run without the sample is available.
///
/// **How it fits:** [`baseline_blank_u`] adds the uncertainty. Read about
/// [Background subtraction](https://en.wikipedia.org/wiki/Background_subtraction).
///
/// `y` and `blank` are on the same axis and in the same unit; `scale` has no unit (it is the
/// ratio of the sample amount to the blank amount, for example of the measuring times). The
/// baseline choice changes the peak area.
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `y` (empty or not finite), `blank` (other length or not
/// finite), `scale` (not finite), `baseline` or `corrected` (shorter than `y`).
///
/// # Example
///
/// ```
/// use ricemath_conv::baseline::baseline_blank;
/// let (y, blank) = ([5.0_f64, 7.0, 6.0], [1.0, 2.0, 1.0]);
/// let (mut b, mut c) = ([0.0; 3], [0.0; 3]);
/// baseline_blank(&y, &blank, 2.0, &mut b, &mut c).unwrap();
/// assert_eq!(c, [3.0, 3.0, 4.0]);
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/baseline.md#baseline_blank`.
pub fn baseline_blank<T: Float>(
    y: &[T],
    blank: &[T],
    scale: T,
    baseline: &mut [T],
    corrected: &mut [T],
) -> Result<usize, Error> {
    let n = check_blank(y, blank, scale, baseline, corrected)?;
    for (b, k) in baseline.iter_mut().zip(blank) {
        *b = scale * *k;
    }
    finish(y, baseline, corrected);
    Ok(n)
}

/// [`baseline_blank`] with the standard uncertainty of the corrected curve. Use it when the errors
/// of both curves are known.
///
/// **How it fits:** The values are those of [`baseline_blank`]. Read about
/// [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// For independent errors `out_std[i] = sqrt(std_y[i]^2 + scale^2 std_blank[i]^2)` (first order,
/// exact for a linear map); `scale` has no error. `std_y` and `std_blank` each hold one value
/// or one value for each sample, finite and not negative, in the unit of `y`.
///
/// # Errors
///
/// As [`baseline_blank`], and [`Error::InvalidInput`] naming `std_y`, `std_blank` (length not 1
/// or `y.len()`, not finite or negative) or `out_std` (shorter than `y`).
///
/// # Example
///
/// ```
/// use ricemath_conv::baseline::baseline_blank_u;
/// let (y, blank) = ([5.0_f64, 7.0], [1.0, 2.0]);
/// let (mut b, mut c, mut s) = ([0.0; 2], [0.0; 2], [0.0; 2]);
/// baseline_blank_u(&y, &blank, 3.0, &[0.0], &[1.0], &mut b, &mut c, &mut s).unwrap();
/// assert_eq!(s, [3.0, 3.0]);
/// ```
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/baseline.md#baseline_blank_u`.
pub fn baseline_blank_u<T: Float>(
    y: &[T],
    blank: &[T],
    scale: T,
    std_y: &[T],
    std_blank: &[T],
    baseline: &mut [T],
    corrected: &mut [T],
    out_std: &mut [T],
) -> Result<usize, Error> {
    let n = check_blank(y, blank, scale, baseline, corrected)?;
    for (s, name) in [(std_y, "std_y"), (std_blank, "std_blank")] {
        if (s.len() != 1 && s.len() != n) || !s.iter().all(|v| v.is_finite() && *v >= T::ZERO) {
            return Err(invalid(
                name,
                "must hold 1 or y.len() finite values, not negative",
            ));
        }
    }
    at_least("out_std", out_std.len(), n)?;
    baseline_blank(y, blank, scale, baseline, corrected)?;
    let pick = |s: &[T], i: usize| s.get(i).or_else(|| s.first()).copied().unwrap_or(T::ZERO);
    for (i, o) in out_std.iter_mut().take(n).enumerate() {
        *o = pick(std_y, i).hypot(scale * pick(std_blank, i));
    }
    Ok(n)
}

#[rustfmt::skip]
#[path = "generated/baseline.rs"]
mod forms;
pub use forms::*;

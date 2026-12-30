//! Three-dimensional convolution by direct sums, and its output uncertainty.
//!
//! The arrays are row-major `[n0, n1, n2]` (the last index runs fastest). The kernel has its own
//! shape `[k0, k1, k2]`. The mode rule of [`convolve`](crate::direct::convolve) holds on each
//! axis as [`convolve_axis`](crate::auto::convolve_axis) does it: the output length of axis `a`
//! is `output_len(n_a, k_a, mode)` and the first output on that axis is full output `start`
//! (`Full` 0, `Same` `(k_a - 1) / 2`, `Valid` `k_a - 1`).
//!
//! Circular convolution has the output shape of the signal; the kernel is zero padded
//! (`k_a <= n_a` on each axis).
//!
//! `convolve_3d_u` has the exact variance of a linear transform for independent errors
//! (see [`crate::uncertainty`]): `var = conv3(sx^2, k^2 + sk^2) + conv3(x^2, sk^2)`. Its value
//! part has the same bits as [`convolve_3d`]. The `work` slice has the length
//! [`u3_work_len`] (`2 nx + 2 nk + nout`).

use crate::error::{Error, at_least, invalid, not_empty, too_large};
use crate::float::Float;
use crate::mode::{Mode, output_len};
use crate::sample::Sample;
use crate::uncertainty::StdDevs;

fn volume(name: &'static str, shape: [usize; 3], len: usize) -> Result<(), Error> {
    let [a, b, c] = shape;
    let product = a.checked_mul(b).and_then(|v| v.checked_mul(c));
    if a == 0 || b == 0 || c == 0 || product != Some(len) {
        return Err(invalid(
            name,
            "dimensions must multiply to the slice length",
        ));
    }
    Ok(())
}

fn start(mode: Mode, nk: usize) -> usize {
    match mode {
        Mode::Full => 0,
        Mode::Same => (nk - 1) / 2,
        Mode::Valid => nk - 1,
    }
}

fn flat(idx: [usize; 3], shape: [usize; 3]) -> usize {
    let [_, n1, n2] = shape;
    let [i, j, k] = idx;
    (i * n1 + j) * n2 + k
}

/// The sum of one output. `t` is the full-output index, `wrap` selects circular indices.
fn point<S: Sample>(
    x: &[S],
    shape: [usize; 3],
    k: &[S],
    k_shape: [usize; 3],
    t: [usize; 3],
    wrap: bool,
) -> S {
    let mut acc = S::ZERO;
    for j0 in 0..k_shape[0] {
        let Some(i0) = source(t[0], j0, shape[0], wrap) else {
            continue;
        };
        for j1 in 0..k_shape[1] {
            let Some(i1) = source(t[1], j1, shape[1], wrap) else {
                continue;
            };
            for j2 in 0..k_shape[2] {
                let Some(i2) = source(t[2], j2, shape[2], wrap) else {
                    continue;
                };
                let xv = x.get(flat([i0, i1, i2], shape)).copied().unwrap_or(S::ZERO);
                let kv = k
                    .get(flat([j0, j1, j2], k_shape))
                    .copied()
                    .unwrap_or(S::ZERO);
                acc = acc + kv * xv;
            }
        }
    }
    acc
}

fn source(t: usize, j: usize, n: usize, wrap: bool) -> Option<usize> {
    if wrap {
        Some((t + n - j % n) % n)
    } else if t >= j && t - j < n {
        Some(t - j)
    } else {
        None
    }
}

/// Filters a block of values whose opposite faces join. Use it for a repeating volume.
///
/// **How it fits:** Use [`convolve_3d`] when opposite faces must remain separate.
/// [`circular_convolve_2d`](crate::circular::circular_convolve_2d) handles a repeating surface. Read
/// about [circular convolution](https://en.wikipedia.org/wiki/Circular_convolution) on English
/// Wikipedia.
///
/// Circular convolution of the row-major `x` (`shape`) with `k` (`k_shape`, zero padded):
/// `out[t] = sum_j k[j] x[(t - j) mod shape]`. Writes `shape` outputs and returns their number.
///
/// # Errors
/// Before any write, in this order: `x` empty; `shape` not positive or not the length of `x`
/// (name `shape`); `k` empty; `k_shape` not positive, not the length of `k`, or longer than
/// `shape` on an axis (name `k_shape`); `out` short. [`Error::NoValue`] for a length overflow.
///
/// # Examples
/// ```
/// use ricemath_conv::volume::circular_convolve_3d;
/// let mut out = [0.0_f64; 2];
/// assert_eq!(circular_convolve_3d(&[1.0, 2.0], [1, 1, 2], &[0.0, 1.0], [1, 1, 2], &mut out), Ok(2));
/// assert_eq!(out, [2.0, 1.0]);
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/volume.md#circular_convolve_3d`.
pub fn circular_convolve_3d<S: Sample>(
    x: &[S],
    shape: [usize; 3],
    k: &[S],
    k_shape: [usize; 3],
    out: &mut [S],
) -> Result<usize, Error> {
    not_empty("x", x.len())?;
    volume("shape", shape, x.len())?;
    not_empty("k", k.len())?;
    volume("k_shape", k_shape, k.len())?;
    if k_shape.iter().zip(shape.iter()).any(|(a, b)| a > b) {
        return Err(invalid(
            "k_shape",
            "must not be longer than shape on any axis",
        ));
    }
    at_least("out", out.len(), x.len())?;
    let [_, n1, n2] = shape;
    for (idx, o) in out.iter_mut().take(x.len()).enumerate() {
        let t = [idx / (n1 * n2), idx / n2 % n1, idx % n2];
        *o = point(x, shape, k, k_shape, t, true);
    }
    Ok(x.len())
}

fn out_shape(shape: [usize; 3], k_shape: [usize; 3], mode: Mode) -> Result<[usize; 3], Error> {
    let [a, b, c] = shape;
    let [p, q, r] = k_shape;
    Ok([
        output_len(a, p, mode)?,
        output_len(b, q, mode)?,
        output_len(c, r, mode)?,
    ])
}

/// Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.
///
/// **How it fits:** Use this before [`convolve_3d`]. [`output_len`] provides the rule applied to each
/// axis. Read about [Discrete
/// convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) on English Wikipedia.
///
/// Length of the output of [`convolve_3d`].
///
/// # Errors
/// The errors of [`output_len`] on each axis; [`Error::NoValue`] for a length overflow.
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/volume.md#output_len_3d`.
pub fn output_len_3d(shape: [usize; 3], k_shape: [usize; 3], mode: Mode) -> Result<usize, Error> {
    let [a, b, c] = out_shape(shape, k_shape, mode)?;
    a.checked_mul(b)
        .and_then(|v| v.checked_mul(c))
        .ok_or_else(too_large)
}

/// Filters a block of values in three directions. Use it for a volume of measurements.
///
/// **How it fits:** Use [`output_len_3d`] to reserve the result. [`convolve_3d_u`] also returns its
/// uncertainty. Read about [discrete
/// convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) on English Wikipedia.
///
/// Linear convolution in three dimensions with the mode rule of each axis (see the module
/// text). Writes the row-major output and returns its length [`output_len_3d`].
///
/// # Errors
/// Before any write, in this order: `x` empty; `shape` (name `shape`); `k` empty; `k_shape`
/// (name `k_shape`); [`Mode::Valid`] with a kernel longer than the signal on an axis (name `k`);
/// `out` short.
///
/// # Examples
/// ```
/// use ricemath_conv::{Mode, volume::convolve_3d};
/// let mut out = [0.0_f64; 3];
/// assert_eq!(convolve_3d(&[1.0, 2.0], [1, 1, 2], &[1.0, 1.0], [1, 1, 2], Mode::Full, &mut out), Ok(3));
/// assert_eq!(out, [1.0, 3.0, 2.0]);
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/volume.md#convolve_3d`.
pub fn convolve_3d<S: Sample>(
    x: &[S],
    shape: [usize; 3],
    k: &[S],
    k_shape: [usize; 3],
    mode: Mode,
    out: &mut [S],
) -> Result<usize, Error> {
    not_empty("x", x.len())?;
    volume("shape", shape, x.len())?;
    not_empty("k", k.len())?;
    volume("k_shape", k_shape, k.len())?;
    let o = out_shape(shape, k_shape, mode).map_err(|e| match e {
        Error::InvalidInput { reason, .. } => invalid("k", reason),
        other => other,
    })?;
    let total = output_len_3d(shape, k_shape, mode)?;
    at_least("out", out.len(), total)?;
    let [s0, s1, s2] = [
        start(mode, k_shape[0]),
        start(mode, k_shape[1]),
        start(mode, k_shape[2]),
    ];
    let [_, o1, o2] = o;
    for (idx, v) in out.iter_mut().take(total).enumerate() {
        let t = [idx / (o1 * o2) + s0, idx / o2 % o1 + s1, idx % o2 + s2];
        *v = point(x, shape, k, k_shape, t, false);
    }
    Ok(total)
}

/// Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.
///
/// **How it fits:** Use this before [`convolve_3d_u`]. [`output_len_3d`] sizes the value and
/// uncertainty outputs. Read about [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// Length of the `work` slice of [`convolve_3d_u`].
///
/// # Errors
/// The errors of [`output_len_3d`].
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/volume.md#u3_work_len`.
pub fn u3_work_len(shape: [usize; 3], k_shape: [usize; 3], mode: Mode) -> Result<usize, Error> {
    let nout = output_len_3d(shape, k_shape, mode)?;
    let volume = |s: [usize; 3]| s.iter().try_fold(1_usize, |a, v| a.checked_mul(*v));
    let nx = volume(shape).ok_or_else(too_large)?;
    let nk = volume(k_shape).ok_or_else(too_large)?;
    nx.checked_mul(2)
        .and_then(|v| v.checked_add(nk.checked_mul(2)?))
        .and_then(|v| v.checked_add(nout))
        .ok_or_else(too_large)
}

pub(crate) fn check_sd<S: Sample<Real = S> + Float>(
    name: &'static str,
    sd: &[S],
    n: usize,
) -> Result<(), Error> {
    if sd.len() != 1 && sd.len() != n {
        return Err(invalid(
            name,
            "needs one value or one value for each sample",
        ));
    }
    if sd
        .iter()
        .any(|v| !Float::is_finite(*v) || *v < <S as Float>::ZERO)
    {
        return Err(invalid(name, "values must be finite and not negative"));
    }
    Ok(())
}

pub(crate) fn sd_at<S: Sample<Real = S> + Float>(sd: &[S], i: usize) -> S {
    let at = if sd.len() == 1 { 0 } else { i };
    sd.get(at).copied().unwrap_or(<S as Float>::ZERO)
}

pub(crate) fn clamp_sqrt<S: Sample<Real = S> + Float>(v: S) -> S {
    if v > <S as Float>::ZERO {
        Float::sqrt(v)
    } else {
        <S as Float>::ZERO
    }
}

/// Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when
/// each sample has a known uncertainty.
///
/// **How it fits:** Use [`u3_work_len`] to reserve work space. [`convolve_3d`] returns only the values.
/// Read about [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on
/// English Wikipedia.
///
/// Three-dimensional convolution and its output standard uncertainty (real samples).
/// `sd.std_dev` and `sd.std_dev_k` hold one value or one value for each sample; errors are
/// independent. Writes `out` and `out_std`, returns the output length.
///
/// # Errors
/// The errors of [`convolve_3d`]; then `std_dev`, `std_dev_k` (names as the fields), `out_std`
/// or `work` unusable.
///
/// # Examples
/// ```
/// use ricemath_conv::{Mode, uncertainty::StdDevs, volume::convolve_3d_u};
/// let (mut out, mut sd_out, mut work) = ([0.0_f64; 1], [0.0_f64; 1], [0.0_f64; 5]);
/// let sd = StdDevs { std_dev: &[0.5], std_dev_k: &[0.0] };
/// convolve_3d_u(&[2.0], [1, 1, 1], &[3.0], [1, 1, 1], sd, Mode::Full, &mut out, &mut sd_out, &mut work)?;
/// assert_eq!((out[0], sd_out[0]), (6.0, 1.5));
/// # Ok::<(), ricemath_conv::Error>(())
/// ```
#[expect(
    clippy::too_many_arguments,
    reason = "stays: the public _u signature is fixed by the library rule (x, shape, k, shape, std devs, mode, out, std out, work); a change would break the public API"
)]
/// # References
///
/// Kind: derived. Method notes: `docs/methods/volume.md#convolve_3d_u`.
pub fn convolve_3d_u<S: Sample<Real = S> + Float>(
    x: &[S],
    shape: [usize; 3],
    k: &[S],
    k_shape: [usize; 3],
    sd: StdDevs<'_, S>,
    mode: Mode,
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
) -> Result<usize, Error> {
    let n = convolve_3d(x, shape, k, k_shape, mode, out)?;
    check_sd("std_dev", sd.std_dev, x.len())?;
    check_sd("std_dev_k", sd.std_dev_k, k.len())?;
    at_least("out_std", out_std.len(), n)?;
    at_least("work", work.len(), 2 * x.len() + 2 * k.len() + n)?;
    let (a1, r) = work.split_at_mut(x.len());
    let (a2, r) = r.split_at_mut(x.len());
    let (b1, r) = r.split_at_mut(k.len());
    let (b2, r) = r.split_at_mut(k.len());
    let t = r.split_at_mut(n).0;
    for (i, ((p, q), v)) in a1.iter_mut().zip(a2.iter_mut()).zip(x).enumerate() {
        let s = sd_at(sd.std_dev, i);
        *p = s * s;
        *q = *v * *v;
    }
    for (i, ((p, q), v)) in b1.iter_mut().zip(b2.iter_mut()).zip(k).enumerate() {
        let s = sd_at(sd.std_dev_k, i);
        *q = s * s;
        *p = *v * *v + s * s;
    }
    convolve_3d(a1, shape, b1, k_shape, mode, t)?;
    convolve_3d(a2, shape, b2, k_shape, mode, out_std)?;
    for (o, v) in out_std.iter_mut().zip(t.iter()).take(n) {
        *o = clamp_sqrt(*o + *v);
    }
    Ok(n)
}

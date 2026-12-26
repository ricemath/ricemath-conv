//! Exact integer convolution: `i64` samples, `i128` result.
//!
//! The method is a number-theoretic transform (NTT) modulo several primes of the form
//! `c 2^e + 1` below `2^32`, and the Chinese remainder theorem in Garner form. The number of
//! primes depends on the bound `min(nx, nk) max|x| max|k|`: the product of the primes must be
//! greater than four times the bound, so the sign of each result is clear. An input whose bound
//! passes `i128::MAX` gives an error before any work (the bound is not tight, so some inputs
//! whose true result fits are also refused).
//!
//! Below `DIRECT_LIMIT` taps in the shorter input the function uses the direct sum. The value is
//! a fixed choice of this version (the cost of the direct sum is `nx nk` products; the NTT costs
//! about `15 L log2 L` modular products for `L` the power of two above `nx + nk - 1`); it was
//! not tuned by a timing run.
//!
//! Exact integers have no uncertainty form.

use crate::error::{Error, at_least, invalid, not_empty, too_large};

/// Shorter input at most this long: direct sum.
const DIRECT_LIMIT: usize = 32;
/// Largest transform length (the smallest `2^e` among the primes is `2^23`).
const MAX_LOG: u32 = 23;
/// Primes and primitive roots.
const PRIMES: [(u64, u64); 5] = [
    (998_244_353, 3),
    (469_762_049, 3),
    (167_772_161, 3),
    (754_974_721, 11),
    (2_013_265_921, 31),
];

fn uses_direct(nx: usize, nk: usize) -> bool {
    nx.min(nk) <= DIRECT_LIMIT
}

/// Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.
///
/// **How it fits:** Use this before [`convolve_exact`].
/// [`fft_scratch_len`](crate::mode::fft_scratch_len) serves the separate floating-point transform path.
/// Read about [number-theoretic
/// transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring) on English
/// Wikipedia.
///
/// Length of the `scratch` slice of [`convolve_exact`]: 0 when the direct sum is used, else
/// `2 L + 5 (nx + nk - 1)` with `L` the power of two not below `nx + nk - 1`.
///
/// # Errors
/// `nx` or `nk` zero (name `x` or `k`); [`Error::NoValue`] when a length does not fit, or the
/// transform length passes `2^23`.
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/exact.md#exact_scratch_len`.
pub fn exact_scratch_len(nx: usize, nk: usize) -> Result<usize, Error> {
    not_empty("x", nx)?;
    not_empty("k", nk)?;
    let nout = nx.checked_add(nk).ok_or_else(too_large)? - 1;
    if uses_direct(nx, nk) {
        return Ok(0);
    }
    let l = nout.checked_next_power_of_two().ok_or_else(too_large)?;
    if l.trailing_zeros() > MAX_LOG {
        return Err(too_large());
    }
    let a = l.checked_mul(2).ok_or_else(too_large)?;
    let b = nout.checked_mul(5).ok_or_else(too_large)?;
    a.checked_add(b).ok_or_else(too_large)
}

fn max_abs(v: &[i64]) -> u128 {
    v.iter()
        .map(|a| u128::from(a.unsigned_abs()))
        .max()
        .unwrap_or(0)
}

fn mul_mod(a: u64, b: u64, p: u64) -> u64 {
    a * b % p
}

fn pow_mod(mut b: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1;
    b %= p;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, b, p);
        }
        b = mul_mod(b, b, p);
        e >>= 1;
    }
    r
}

fn residue(v: i64, p: u64) -> u64 {
    u64::try_from(i128::from(v).rem_euclid(i128::from(p))).unwrap_or(0)
}

/// In-place NTT of a power-of-two length (inverse includes the factor `1 / n`).
fn ntt(a: &mut [u64], p: u64, g: u64, inverse: bool) {
    let n = a.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            a.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let len_u64 = u64::try_from(len).unwrap_or(2);
        let mut wl = pow_mod(g, (p - 1) / len_u64, p);
        if inverse {
            wl = pow_mod(wl, p - 2, p);
        }
        for chunk in a.chunks_exact_mut(len) {
            let (lo, hi) = chunk.split_at_mut(len / 2);
            let mut w = 1;
            for (u, v) in lo.iter_mut().zip(hi.iter_mut()) {
                let t = mul_mod(*v, w, p);
                *v = (*u + p - t) % p;
                *u = (*u + t) % p;
                w = mul_mod(w, wl, p);
            }
        }
        len <<= 1;
    }
    if inverse {
        let n_u64 = u64::try_from(n).unwrap_or(1);
        let ninv = pow_mod(n_u64, p - 2, p);
        for v in a.iter_mut() {
            *v = mul_mod(*v, ninv, p);
        }
    }
}

fn direct(x: &[i64], k: &[i64], out: &mut [i128]) {
    for o in out.iter_mut() {
        *o = 0;
    }
    for (i, xv) in x.iter().enumerate() {
        for (o, kv) in out.iter_mut().skip(i).zip(k.iter()) {
            *o += i128::from(*xv) * i128::from(*kv);
        }
    }
}

/// Number of primes whose product exceeds four times `bound`.
fn prime_count(bound: u128) -> usize {
    if bound >> 120 != 0 {
        return PRIMES.len();
    }
    let need = bound * 4;
    let mut m: u128 = 1;
    let mut count = 0;
    for (p, _) in PRIMES {
        m = m.saturating_mul(u128::from(p));
        count += 1;
        if m > need {
            break;
        }
    }
    count
}

/// Mixed-radix digits (in place) of the residues of one output, then the signed value.
fn garner(c: &mut [u64], primes: &[u64], invs: &[u64]) -> i128 {
    for (i, (pi, inv)) in primes.iter().zip(invs.iter()).enumerate().skip(1) {
        let (done, rest) = c.split_at_mut(i);
        let mut it = done.iter().zip(primes.iter()).rev();
        let mut s = it.next().map_or(0, |(d, _)| *d % *pi);
        for (d, pj) in it {
            s = (s * *pj + *d) % *pi;
        }
        if let Some(r) = rest.first_mut() {
            *r = mul_mod((*r + *pi - s) % *pi, *inv, *pi);
        }
    }
    let mut weight: u128 = 1;
    let mut value: u128 = 0;
    let mut frac = 0.0_f64;
    for (d, p) in c.iter().zip(primes.iter()) {
        value = value.wrapping_add(u128::from(*d).wrapping_mul(weight));
        weight = weight.wrapping_mul(u128::from(*p));
        let (df, pf) = (
            f64::from(u32::try_from(*d).unwrap_or(0)),
            f64::from(u32::try_from(*p).unwrap_or(1)),
        );
        frac = (frac + df) / pf;
    }
    if frac > 0.5 {
        value = value.wrapping_sub(weight);
    }
    i128::from_ne_bytes(value.to_ne_bytes())
}

/// Filters whole numbers with no rounding at all. Use it when every digit of the result matters.
///
/// **How it fits:** Use [`exact_scratch_len`] to reserve integer work space.
/// [`convolve`](crate::direct::convolve) instead accepts floating-point samples and supports mode
/// windows. Read about [number-theoretic
/// transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring) on English
/// Wikipedia.
///
/// Exact convolution of two `i64` signals: `out[t] = sum_j k[j] x[t - j]` in `i128` for the
/// `nx + nk - 1` outputs of mode full. Returns that length.
///
/// The bound `min(nx, nk) max|x| max|k|` must not pass `i128::MAX`. `scratch` has the length
/// [`exact_scratch_len`] (0 for the direct sum).
///
/// # Errors
/// Checked in this order, before any work: `x` or `k` empty; `out` shorter than the output; the
/// bound passes `i128` (name `x`); `scratch` short; [`Error::NoValue`] for a length that does not
/// fit or a transform longer than `2^23`.
///
/// # Examples
/// ```
/// use ricemath_conv::exact::convolve_exact;
/// let mut out = [0_i128; 4];
/// assert_eq!(convolve_exact(&[1, 2, 3], &[4, -5], &mut out, &mut []), Ok(4));
/// assert_eq!(out, [4, 3, 2, -15]);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/exact.md#convolve_exact`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn convolve_exact(
    x: &[i64],
    k: &[i64],
    out: &mut [i128],
    scratch: &mut [u64],
) -> Result<usize, Error> {
    not_empty("x", x.len())?;
    not_empty("k", k.len())?;
    let nout = x.len().checked_add(k.len()).ok_or_else(too_large)? - 1;
    at_least("out", out.len(), nout)?;
    let shorter = u128::try_from(x.len().min(k.len())).map_err(|_| too_large())?;
    let bound = max_abs(x)
        .checked_mul(max_abs(k))
        .and_then(|v| v.checked_mul(shorter))
        .filter(|v| *v <= i128::MAX.unsigned_abs())
        .ok_or_else(|| invalid("x", "the result can pass i128"))?;
    let need = exact_scratch_len(x.len(), k.len())?;
    at_least("scratch", scratch.len(), need)?;
    let out = out.split_at_mut(nout).0;
    if uses_direct(x.len(), k.len()) {
        direct(x, k, out);
        return Ok(nout);
    }
    let count = prime_count(bound);
    let l = nout.next_power_of_two();
    let (a, rest) = scratch.split_at_mut(l);
    let (b, rest) = rest.split_at_mut(l);
    let res = rest.split_at_mut(count * nout).0;
    let mut primes = [1_u64; 5];
    let mut invs = [1_u64; 5];
    for (i, ((p, g), (slot, inv))) in PRIMES
        .iter()
        .zip(primes.iter_mut().zip(invs.iter_mut()))
        .enumerate()
        .take(count)
    {
        *slot = *p;
        for (d, v) in a
            .iter_mut()
            .zip(x.iter().map(Some).chain(core::iter::repeat(None)))
        {
            *d = v.map_or(0, |v| residue(*v, *p));
        }
        for (d, v) in b
            .iter_mut()
            .zip(k.iter().map(Some).chain(core::iter::repeat(None)))
        {
            *d = v.map_or(0, |v| residue(*v, *p));
        }
        ntt(a, *p, *g, false);
        ntt(b, *p, *g, false);
        for (u, v) in a.iter_mut().zip(b.iter()) {
            *u = mul_mod(*u, *v, *p);
        }
        ntt(a, *p, *g, true);
        for (c, v) in res.chunks_exact_mut(count).zip(a.iter()) {
            if let Some(s) = c.get_mut(i) {
                *s = *v;
            }
        }
        let prefix = PRIMES
            .iter()
            .take(i)
            .fold(1, |acc, (q, _)| mul_mod(acc, *q % *p, *p));
        *inv = pow_mod(prefix, *p - 2, *p);
    }
    let primes = primes.split_at(count).0;
    let invs = invs.split_at(count).0;
    for (o, c) in out.iter_mut().zip(res.chunks_exact_mut(count)) {
        *o = garner(c, primes, invs);
    }
    Ok(nout)
}

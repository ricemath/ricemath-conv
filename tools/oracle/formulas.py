"""The oracle of ricemath-conv: the definitions, route O (mpmath) and route S (exact Fraction).

A sample is a pair `(re, im)`; a real sample has `im = 0`. Every function here works on the
exact values of the float inputs. Nothing here calls the crate.

- Route O: direct sums in mpmath at 50 digits; the discrete Fourier transform as an O(L^2) sum
  in mpmath at 50 digits (Wiener deconvolution).
- Route S: the same sums in exact `Fraction` arithmetic; for Wiener deconvolution the normal
  equation `(K* K + lambda) x = K* y`, checked in the time domain by circular sums (no DFT).
- The length helpers and the cost model of the method choice: Python integers, with a second
  form (loops in place of bit lengths) as route S.
"""

from __future__ import annotations

import math
from fractions import Fraction

import mpmath

DIGITS = 50
MODES = ("full", "same", "valid")

Pair = tuple[Fraction, Fraction]


# ---------------------------------------------------------------------------------------------
# Input rules and the output window of a mode
# ---------------------------------------------------------------------------------------------


def check_lengths(nx: int, nk: int, mode: str) -> str | None:
    """Return the name of the first bad argument of a convolution, or None."""
    if nx == 0:
        return "x"
    if nk == 0:
        return "k"
    if mode == "valid" and nk > nx:
        return "k"
    return None


def window(nx: int, nk: int, mode: str) -> tuple[int, int]:
    """Return (start, length) of the output of `mode` inside the full output."""
    if mode == "full":
        return 0, nx + nk - 1
    if mode == "same":
        return (nk - 1) // 2, nx
    return nk - 1, nx - nk + 1


def window_loop(nx: int, nk: int, mode: str) -> tuple[int, int]:
    """Route S of `window`: the indices of the full output that the mode keeps, by a loop."""
    full = nx + nk - 1
    if mode == "full":
        keep = list(range(full))
    elif mode == "valid":
        keep = [t for t in range(full) if t >= nk - 1 and t - (nk - 1) + nk <= nx]
    else:
        lead = 0
        while 2 * lead < nk - 1:
            lead += 1
        if 2 * lead > nk - 1:
            lead -= 1
        keep = list(range(lead, lead + nx))
    return keep[0], len(keep)


# ---------------------------------------------------------------------------------------------
# Exact and mpmath sums
# ---------------------------------------------------------------------------------------------


def exact(v: float) -> Fraction:
    """Return the exact value of a finite float."""
    return Fraction(v)


def to_pairs(re: list[float], im: list[float] | None) -> list[Pair]:
    """Return the exact samples of a real (im None) or complex input."""
    if im is None:
        return [(exact(a), Fraction(0)) for a in re]
    return [(exact(a), exact(b)) for a, b in zip(re, im, strict=True)]


def mul(a: Pair, b: Pair) -> Pair:
    """Return the exact product of two samples."""
    return (a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0])


def conj(a: Pair) -> Pair:
    """Return the complex conjugate."""
    return (a[0], -a[1])


def modulus(a: Pair) -> float:
    """Return |a| as a float (for the scale of a bound; 60 digits, then rounded)."""
    with mpmath.workdps(60):
        return float(mpmath.sqrt(mpmath.mpf(a[0]) ** 2 + mpmath.mpf(a[1]) ** 2))


def correlation_kernel(k: list[Pair]) -> list[Pair]:
    """Return the kernel of a correlation: k reversed and conjugated."""
    return [conj(a) for a in reversed(k)]


def full_exact(x: list[Pair], k: list[Pair]) -> list[Pair]:
    """Route S: the full linear convolution in exact arithmetic."""
    out = [(Fraction(0), Fraction(0))] * (len(x) + len(k) - 1)
    for i, a in enumerate(x):
        for j, b in enumerate(k):
            p = mul(a, b)
            s = out[i + j]
            out[i + j] = (s[0] + p[0], s[1] + p[1])
    return out


def full_scale(x: list[Pair], k: list[Pair]) -> list[float]:
    """Return sum_j |k_j| |x_(t-j)| of each full output t (the scale of the direct bound)."""
    mx = [modulus(a) for a in x]
    mk = [modulus(b) for b in k]
    out = [Fraction(0)] * (len(x) + len(k) - 1)
    for i, a in enumerate(mx):
        for j, b in enumerate(mk):
            out[i + j] += Fraction(a) * Fraction(b)
    return [float(s) for s in out]


def terms(nx: int, nk: int) -> int:
    """Return the largest number of terms of one output of a direct sum."""
    return min(nx, nk)


def full_mp(x: list[Pair], k: list[Pair]) -> list[mpmath.mpc]:
    """Route O: the full linear convolution as direct sums in mpmath at 50 digits."""
    with mpmath.workdps(DIGITS):
        xm = [mpmath.mpc(float(a[0]), float(a[1])) for a in x]
        km = [mpmath.mpc(float(b[0]), float(b[1])) for b in k]
        out = []
        for t in range(len(x) + len(k) - 1):
            s = mpmath.mpc(0)
            for j in range(max(0, t - len(x) + 1), min(t, len(k) - 1) + 1):
                s += km[j] * xm[t - j]
            out.append(s)
        return out


def circular_exact(x: list[Pair], k: list[Pair]) -> list[Pair]:
    """Route S: circular convolution of length len(x) (k zero padded), exact."""
    n = len(x)
    out = [(Fraction(0), Fraction(0))] * n
    for j, b in enumerate(k):
        for i, a in enumerate(x):
            p = mul(a, b)
            s = out[(i + j) % n]
            out[(i + j) % n] = (s[0] + p[0], s[1] + p[1])
    return out


def circular_mp(x: list[Pair], k: list[Pair]) -> list[mpmath.mpc]:
    """Route O: circular convolution of length len(x) as direct sums in mpmath."""
    n = len(x)
    with mpmath.workdps(DIGITS):
        xm = [mpmath.mpc(float(a[0]), float(a[1])) for a in x]
        km = [mpmath.mpc(float(b[0]), float(b[1])) for b in k]
        out = []
        for t in range(n):
            s = mpmath.mpc(0)
            for j in range(len(k)):
                s += km[j] * xm[(t - j) % n]
            out.append(s)
        return out


def circular_scale(x: list[Pair], k: list[Pair]) -> list[float]:
    """Return sum_j |k_j| |x_((t-j) mod n)| of each circular output t."""
    n = len(x)
    mx = [Fraction(modulus(a)) for a in x]
    mk = [Fraction(modulus(b)) for b in k]
    out = [Fraction(0)] * n
    for j, b in enumerate(mk):
        for i, a in enumerate(mx):
            out[(i + j) % n] += a * b
    return [float(s) for s in out]


def circular_correlation_kernel(k: list[Pair], n: int) -> list[Pair]:
    """Return the circular kernel of a circular correlation of length n.

    circular_correlate(x, k)[t] = sum_j conj(k_j) x_((t + j) mod n), so its kernel at index
    (-j) mod n is conj(k_j).
    """
    out = [(Fraction(0), Fraction(0))] * n
    for j, b in enumerate(k):
        out[(-j) % n] = conj(b)
    return out


# ---------------------------------------------------------------------------------------------
# Non-finite inputs (real samples only): IEEE semantics of the direct sum, term by term
# ---------------------------------------------------------------------------------------------


def nonfinite_class(terms_: list[float]) -> float | None:
    """Return nan or +-inf when one of the products is not finite, else None."""
    bad = [t for t in terms_ if not math.isfinite(t)]
    if not bad:
        return None
    if any(math.isnan(t) for t in bad):
        return math.nan
    signs = {t > 0 for t in bad}
    return math.nan if len(signs) > 1 else bad[0]


def direct_nonfinite(x: list[float], k: list[float], *, circular: bool) -> list[float | None]:
    """Return, for each full (or circular) output, its non-finite IEEE class or None."""
    n = len(x) if circular else len(x) + len(k) - 1
    prods: list[list[float]] = [[] for _ in range(n)]
    for j, b in enumerate(k):
        for i, a in enumerate(x):
            t = (i + j) % n if circular else i + j
            if math.isfinite(a) and math.isfinite(b):
                prods[t].append(0.0)
            else:
                prods[t].append(a * b)
    return [nonfinite_class(p) for p in prods]


# ---------------------------------------------------------------------------------------------
# Wiener deconvolution
# ---------------------------------------------------------------------------------------------


def dft_mp(v: list[mpmath.mpc], sign: int) -> list[mpmath.mpc]:
    """Return sum_n v_n exp(sign 2 pi i n f / L) for each f (no scaling), mpmath."""
    n = len(v)
    with mpmath.workdps(DIGITS + 10):
        w = [mpmath.expjpi(mpmath.mpf(2 * sign * j) / n) for j in range(n)]
        return [mpmath.fsum(v[t] * w[(t * f) % n] for t in range(n)) for f in range(n)]


def wiener_mp(y: list[Pair], k: list[Pair], snr: float) -> tuple[list[mpmath.mpc], float]:
    """Route O: x = IDFT(Y conj(K) / (|K|^2 + 1/snr)) of length L = len(y); return x, max|H|."""
    n = len(y)
    with mpmath.workdps(DIGITS + 10):
        ym = [mpmath.mpc(float(a[0]), float(a[1])) for a in y]
        km = [mpmath.mpc(float(b[0]), float(b[1])) for b in k] + [mpmath.mpc(0)] * (n - len(k))
        yf = dft_mp(ym, -1)
        kf = dft_mp(km, -1)
        lam = 1 / mpmath.mpf(snr)
        h = [mpmath.conj(c) / (abs(c) ** 2 + lam) for c in kf]
        xf = [a * b for a, b in zip(yf, h, strict=True)]
        x = [v / n for v in dft_mp(xf, 1)]
        return x, float(max(abs(c) for c in h))


def wiener_residual(y: list[Pair], k: list[Pair], snr: float, x: list[mpmath.mpc]) -> float:
    """Route S: the largest |K* K x + lambda x - K* y| in the time domain (circular sums)."""
    n = len(y)
    with mpmath.workdps(DIGITS + 10):
        km = [mpmath.mpc(float(b[0]), float(b[1])) for b in k] + [mpmath.mpc(0)] * (n - len(k))
        ym = [mpmath.mpc(float(a[0]), float(a[1])) for a in y]
        adj = [mpmath.conj(km[(-j) % n]) for j in range(n)]

        def circ(a: list[mpmath.mpc], b: list[mpmath.mpc]) -> list[mpmath.mpc]:
            return [mpmath.fsum(b[j] * a[(t - j) % n] for j in range(n)) for t in range(n)]

        lam = 1 / mpmath.mpf(snr)
        left = circ(circ(x, km), adj)
        right = circ(ym, adj)
        return float(max(abs(left[t] + lam * x[t] - right[t]) for t in range(n)))


# ---------------------------------------------------------------------------------------------
# Lengths and the cost model of the method choice
# ---------------------------------------------------------------------------------------------

USIZE_MAX = 2**64 - 1


def next_pow2(n: int) -> int:
    """Return the smallest power of two >= n (n >= 1)."""
    return 1 << (n - 1).bit_length()


def next_pow2_loop(n: int) -> int:
    """Route S of next_pow2: doubling from 1."""
    p = 1
    while p < n:
        p *= 2
    return p


def log2_loop(n: int) -> int:
    """Return log2 of a power of two by halving."""
    e = 0
    while n > 1:
        n //= 2
        e += 1
    return e


def fft_len(nx: int, nk: int) -> int:
    """Return L = next power of two >= nx + nk - 1."""
    return next_pow2(nx + nk - 1)


def oa_block_len(nx: int, nk: int) -> int:
    """Return the overlap-add FFT length N = min(L, next power of two >= 8 nk)."""
    return min(fft_len(nx, nk), next_pow2(8 * nk))


def scratch_of(n: int) -> int:
    """Return the scratch length of FFT size n: two buffers of n and n/2 twiddles."""
    return 2 * n + n // 2


COST_DIRECT_REAL = 2
COST_DIRECT_COMPLEX = 8
COST_BUTTERFLY = 10
COST_POINTWISE = 6


def cost(method: str, nx: int, nk: int, *, is_complex: bool) -> int:
    """Return the cost (real operations) of a method, by the stated model."""
    if method == "direct":
        return (COST_DIRECT_COMPLEX if is_complex else COST_DIRECT_REAL) * nx * nk
    if method == "fft":
        n = fft_len(nx, nk)
        return 3 * COST_BUTTERFLY * (n // 2) * log2_loop(n) + COST_POINTWISE * n
    n = oa_block_len(nx, nk)
    step = n - nk + 1
    blocks = -(-nx // step)
    ffts = 1 + 2 * blocks
    return ffts * COST_BUTTERFLY * (n // 2) * log2_loop(n) + blocks * COST_POINTWISE * n


def cost_s(method: str, nx: int, nk: int, *, is_complex: bool) -> int:
    """Route S of `cost`: the same model by explicit sums over butterflies and blocks."""
    per = COST_DIRECT_COMPLEX if is_complex else COST_DIRECT_REAL
    if method == "direct":
        return sum(per * nk for _ in range(nx))
    n = next_pow2_loop(nx + nk - 1)
    if method == "oa":
        n = min(n, next_pow2_loop(8 * nk))
    stages = 0
    m = 1
    while m < n:
        m *= 2
        stages += 1
    one_fft = sum(COST_BUTTERFLY * (n // 2) for _ in range(stages))
    if method == "fft":
        return 3 * one_fft + COST_POINTWISE * n
    done = 0
    blocks = 0
    while done < nx:
        done += n - nk + 1
        blocks += 1
    return (1 + 2 * blocks) * one_fft + blocks * COST_POINTWISE * n


def choose(nx: int, nk: int, *, is_complex: bool, finite: bool) -> str:
    """Return the method of the stated rule: direct when not finite, else the least cost.

    Ties go to the first of direct, fft, oa.
    """
    if not finite:
        return "direct"
    best = "direct"
    for m in ("fft", "oa"):
        if cost(m, nx, nk, is_complex=is_complex) < cost(best, nx, nk, is_complex=is_complex):
            best = m
    return best


# ---------------------------------------------------------------------------------------------
# Analytic pairs (a check of the generator grids: sampled densities on a grid)
# ---------------------------------------------------------------------------------------------


def gauss(t: mpmath.mpf, s: mpmath.mpf) -> mpmath.mpf:
    """Return the normal density with mean 0 and standard deviation s."""
    return mpmath.exp(-(t**2) / (2 * s**2)) / (s * mpmath.sqrt(2 * mpmath.pi))


def ex_gauss(t: mpmath.mpf, tau: mpmath.mpf, s: mpmath.mpf) -> mpmath.mpf:
    """Return the exponential (mean tau) convolved with a normal density (s): ex-Gaussian."""
    a = s**2 / (2 * tau**2) - t / tau
    b = (s**2 / tau - t) / (s * mpmath.sqrt(2))
    return mpmath.exp(a) * mpmath.erfc(b) / (2 * tau)

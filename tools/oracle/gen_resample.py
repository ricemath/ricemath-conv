"""Generate resampling references: exact zeros-convolution-selection, mpmath Kaiser and DFT.

Shares no code with the crate. upfirdn: exact Fraction arithmetic (dyadic inputs, so the f64
result is exact). Polyphase with the Kaiser design: the filter in mpmath (60 digits, besseli),
then the same long way. Fourier: mpmath DFT, the bins of the new length built by rule
(Nyquist bin of an even shorter length split, or added).
"""

from __future__ import annotations

import argparse
import datetime as dt
import math
import pathlib
import platform
from fractions import Fraction

import mpmath

ROOT = pathlib.Path(__file__).resolve().parents[2]
mpmath.mp.dps = 60
COLUMNS = "function\tcase\tup\tdown\tparam\tx\th\texpected\tscale"


def signal(seed: int, n: int) -> list[Fraction]:
    """Dyadic test numbers k/16 from a fixed linear congruential sequence."""
    out, s = [], seed
    for _ in range(n):
        s = (s * 1103515245 + 12345) % 2**31
        out.append(Fraction((s >> 8) % 65 - 32, 16))
    return out


def longway(x: list, h: list, up: int, down: int, delay: int, n_out: int) -> list:
    """Insert zeros, full convolution, keep every down-th sample from `delay`."""
    stuffed = []
    for v in x:
        stuffed += [v] + [0] * (up - 1)
    stuffed = stuffed[: (len(x) - 1) * up + 1]
    full = [0] * (len(stuffed) + len(h) - 1)
    for i, a in enumerate(stuffed):
        for j, b in enumerate(h):
            full[i + j] += a * b
    return [full[n * down + delay] if n * down + delay < len(full) else 0 for n in range(n_out)]


def kaiser(up: int, down: int, half: int, beta: float):
    """The design in mpmath: (h, delay) for the reduced ratio."""
    g = math.gcd(up, down)
    u, d = up // g, down // g
    m = max(u, d)
    c = half * m
    b = mpmath.mpf(beta)
    h = []
    for j in range(2 * c + 1):
        off = mpmath.mpf(j - c)
        sinc = mpmath.mpf(1) if j == c else mpmath.sinc(mpmath.pi * off / m) if False else (
            mpmath.sin(mpmath.pi * off / m) / (mpmath.pi * off / m))
        r = off / c
        w = mpmath.besseli(0, b * mpmath.sqrt(1 - r * r)) / mpmath.besseli(0, b)
        h.append(mpmath.mpf(u) / m * sinc * w)
    return h, c, u, d


def fourier(x: list[float], m: int) -> list:
    """Sample of the trigonometric interpolant: DFT, rule for the bins of length m, inverse."""
    n = len(x)
    xs = [mpmath.mpf(Fraction(v).numerator) / Fraction(v).denominator for v in x]
    big = [sum(xs[j] * mpmath.expjpi(-2 * mpmath.mpf(j * k) / n) for j in range(n)) for k in range(n)]
    y = [mpmath.mpc(0)] * m
    nm = min(n, m)
    for k in range(nm):
        if k < (nm + 1) // 2:  # k = 0 .. ceil(nm/2)-1: non-negative bins
            y[k] = big[k]
        elif nm % 2 == 1 or k > nm // 2:
            y[m - (nm - k)] = big[n - (nm - k)]
    if nm % 2 == 0:
        h = nm // 2
        if m > n:  # split the Nyquist bin of x
            y[h] = big[h] / 2
            y[m - h] = big[h] / 2
        elif m < n:  # add the two bins at +-m/2
            y[h] = big[h] + big[n - h]
        else:
            y[h] = big[h]
    return [sum(y[k] * mpmath.expjpi(2 * mpmath.mpf(k * t) / m) for k in range(m)).real / n
            for t in range(m)]


def lst(v: list) -> str:
    return ",".join(repr(float(a)) for a in v)


def rows() -> list[str]:
    out = []
    for c, (nx, nh, up, down) in enumerate(
        [(1, 1, 1, 1), (5, 3, 2, 1), (7, 4, 1, 3), (8, 5, 3, 2), (6, 9, 4, 5), (12, 2, 5, 7)]
    ):
        x, h = signal(c + 1, nx), signal(100 + c, nh)
        n = -(-((nx - 1) * up + nh) // down)
        e = longway(x, h, up, down, 0, n)
        scale = sum(abs(a) for a in x) * sum(abs(b) for b in h)
        out.append("\t".join(["upfirdn", f"u{c}", str(up), str(down), "-", lst(x), lst(h),
                              lst(e), repr(float(scale))]))
    for c, (nx, up, down, half, beta) in enumerate(
        [(20, 2, 1, 4, 6.0), (24, 1, 3, 3, 5.0), (30, 3, 2, 4, 8.0), (25, 4, 6, 3, 6.0), (16, 5, 5, 2, 4.0)]
    ):
        x = signal(200 + c, nx)
        h, delay, u, d = kaiser(up, down, half, beta)
        n = -(-(nx * up) // down)
        xm = [mpmath.mpf(a.numerator) / a.denominator for a in x]
        e = longway(xm, h, u, d, delay, n)
        scale = sum(abs(a) for a in x) * sum(abs(b) for b in h)
        out.append("\t".join(["resample_poly_kaiser", f"p{c}", str(up), str(down),
                              f"{half},{beta}", lst(x), "-", lst(e), repr(float(scale))]))
    for c, (n, m) in enumerate([(8, 12), (9, 14), (12, 8), (13, 6), (8, 8), (7, 7), (6, 11), (10, 5), (1, 4)]):
        x = signal(300 + c, n)
        e = fourier(x, m)
        out.append("\t".join(["resample_fourier", f"f{c}", str(m), str(n), "-", lst(x), "-",
                              lst(e), repr(float(sum(abs(a) for a in x)))]))
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    head = (f"# gen_resample.py v1; Python {platform.python_version()}; mpmath {mpmath.__version__}; "
            f"{args.date}\n# O: exact Fraction long way (upfirdn); mpmath 60-digit Kaiser and DFT.\n"
            f"# {COLUMNS}\n")
    path = ROOT / "tests" / "data" / "resample.tsv"
    path.write_text(head + "\n".join(rows()) + "\n", encoding="utf-8")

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


def sds(nx: int, seed: int) -> list[Fraction]:
    """Dyadic standard uncertainties k/8 with k in 0..8."""
    return [abs(v) / 4 for v in signal(seed, nx)]


def root(terms: list) -> mpmath.mpf:
    return mpmath.sqrt(sum(t * t for t in terms))


def rows() -> list[str]:
    out = []

    def add(function, case, up, down, param, x, h, e, scale):
        out.append("\t".join([function, case, str(up), str(down), param, lst(x) if x else "-",
                              lst(h) if h else "-", lst(e), repr(float(scale))]))

    for c, (nx, nh, up, down) in enumerate(
        [(1, 1, 1, 1), (5, 3, 2, 1), (7, 4, 1, 3), (8, 5, 3, 2), (6, 9, 4, 5), (12, 2, 5, 7)]
    ):
        x, h = signal(c + 1, nx), signal(100 + c, nh)
        n = -(-((nx - 1) * up + nh) // down)
        e = longway(x, h, up, down, 0, n)
        add("upfirdn", f"u{c}", up, down, "-", x, h, e,
            sum(abs(a) for a in x) * sum(abs(b) for b in h))
        add("upfirdn_len", f"l{c}", up, down, f"{nx},{nh}", None, None, [n], 1)
        sd = sds(nx, 400 + c)
        stuffed = [[0] * nx for _ in range(n)]
        e2 = []
        for t in range(n):
            e2.append(root([h[t * down - i * up] * sd[i] for i in range(nx)
                            if 0 <= t * down - i * up < nh]))
        add("upfirdn_u", f"v{c}", up, down, lst(sd), x, h, e2, 1)
    for c, (nx, up, down, half, beta) in enumerate(
        [(20, 2, 1, 4, 6.0), (24, 1, 3, 3, 5.0), (30, 3, 2, 4, 8.0), (25, 4, 6, 3, 6.0), (16, 5, 5, 2, 4.0)]
    ):
        x = signal(200 + c, nx)
        h, delay, u, d = kaiser(up, down, half, beta)
        n = -(-(nx * up) // down)
        xm = [mpmath.mpf(a.numerator) / a.denominator for a in x]
        e = longway(xm, h, u, d, delay, n)
        scale = sum(abs(a) for a in x) * sum(abs(b) for b in h)
        add("resample_poly_kaiser", f"p{c}", up, down, f"{half},{beta}", x, None, e, scale)
        add("kaiser_lowpass", f"k{c}", up, down, f"{half},{beta}", None, None, h, 1)
        add("kaiser_filter_len", f"n{c}", up, down, str(half), None, None, [len(h)], 1)
        add("resample_poly_len", f"m{c}", up, down, str(nx), None, None, [n], 1)
        hf = [mpmath.mpf(float(v)) for v in h]
        e3 = longway(xm, hf, u, d, delay, n)
        add("resample_poly", f"q{c}", up, down, "-", x, [float(v) for v in hf], e3,
            sum(abs(a) for a in x) * sum(abs(b) for b in hf))
        sd = sds(nx, 500 + c)
        e4 = []
        for t in range(n):
            e4.append(root([hf[t * d + delay - i * u] * sd[i] for i in range(nx)
                            if 0 <= t * d + delay - i * u < len(hf)]))
        add("resample_poly_u", f"w{c}", up, down, lst(sd), x, [float(v) for v in hf], e4, 1)
    for c, (n, m) in enumerate([(8, 12), (9, 14), (12, 8), (13, 6), (8, 8), (7, 7), (6, 11), (10, 5), (1, 4)]):
        x = signal(300 + c, n)
        e = fourier(x, m)
        add("resample_fourier", f"f{c}", m, n, "-", x, None, e, sum(abs(a) for a in x))
        sd = sds(n, 600 + c)
        cols = []
        for j in range(n):
            unit = [Fraction(int(i == j)) for i in range(n)]
            cols.append(fourier(unit, m))
        e5 = [root([cols[j][t] * sd[j] for j in range(n)]) for t in range(m)]
        add("resample_fourier_u", f"g{c}", m, n, lst(sd), x, None, e5, 1)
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

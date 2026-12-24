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
from dataclasses import dataclass
from fractions import Fraction
from typing import TYPE_CHECKING, Any

import mpmath

if TYPE_CHECKING:
    from collections.abc import Sequence

    from mpmath.ctx_mp_python import mpf

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = "function\tcase\tup\tdown\tparam\tx\th\texpected\tscale"


def signal(seed: int, n: int) -> list[Fraction]:
    """Dyadic test numbers k/16 from a fixed linear congruential sequence."""
    out, s = [], seed
    for _ in range(n):
        s = (s * 1103515245 + 12345) % 2**31
        out.append(Fraction((s >> 8) % 65 - 32, 16))
    return out


def longway(x: list, h: list, rates: tuple[int, int], delay: int, n_out: int) -> list:
    """Insert zeros, convolve in full, keep every down-th sample from `delay`."""
    up, down = rates
    stuffed = []
    for v in x:
        stuffed += [v] + [0] * (up - 1)
    stuffed = stuffed[: (len(x) - 1) * up + 1]
    full = [0] * (len(stuffed) + len(h) - 1)
    for i, a in enumerate(stuffed):
        for j, b in enumerate(h):
            full[i + j] += a * b
    return [full[n * down + delay] if n * down + delay < len(full) else 0 for n in range(n_out)]


def kaiser(up: int, down: int, half: int, beta: float) -> tuple[list, int, int, int]:
    """Design the filter in mpmath: (h, delay, up, down) for the reduced ratio."""
    g = math.gcd(up, down)
    u, d = up // g, down // g
    m = max(u, d)
    c = half * m
    b = mpmath.mpf(beta)
    h = []
    for j in range(2 * c + 1):
        off = mpmath.mpf(j - c)
        arg = mpmath.pi * off / m
        sinc = mpmath.mpf(1) if j == c else mpmath.sin(arg) / arg
        r = off / c
        w = mpmath.besseli(0, b * mpmath.sqrt(1 - r * r)) / mpmath.besseli(0, b)
        h.append(mpmath.mpf(u) / m * sinc * w)
    return h, c, u, d


def fourier(x: Sequence[Fraction], m: int) -> list:
    """Sample of the trigonometric interpolant: DFT, rule for the bins of length m, inverse."""
    n = len(x)
    xs = [mpmath.mpf(Fraction(v).numerator) / Fraction(v).denominator for v in x]
    big = [sum(xs[j] * mpmath.expjpi(-2 * mpmath.mpf(j * k) / n) for j in range(n))
           for k in range(n)]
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
    """Format floats as a comma list."""
    return ",".join(repr(float(a)) for a in v)


def sds(nx: int, seed: int) -> list[Fraction]:
    """Dyadic standard uncertainties k/8 with k in 0..8."""
    return [abs(v) / 4 for v in signal(seed, nx)]


def root(terms: list) -> mpf:
    """Return the root of the sum of squares."""
    return mpmath.sqrt(sum(t * t for t in terms))


@dataclass
class Row:
    """One line of the data file."""

    function: str
    case: str
    rates: tuple[int, int]
    param: str
    x: list | None
    h: list | None
    e: list
    scale: Any

    def line(self) -> str:
        """Return the tab-separated line."""
        return "\t".join([
            self.function, self.case, str(self.rates[0]), str(self.rates[1]), self.param,
            lst(self.x) if self.x else "-", lst(self.h) if self.h else "-", lst(self.e),
            repr(float(self.scale))])


def upfirdn_rows() -> list[Row]:
    """Rows of upfirdn, its length and its uncertainty."""
    out: list[Row] = []
    cases = [(1, 1, 1, 1), (5, 3, 2, 1), (7, 4, 1, 3), (8, 5, 3, 2), (6, 9, 4, 5), (12, 2, 5, 7)]
    for c, (nx, nh, up, down) in enumerate(cases):
        x, h = signal(c + 1, nx), signal(100 + c, nh)
        n = -(-((nx - 1) * up + nh) // down)
        rates = (up, down)
        scale = sum(abs(a) for a in x) * sum(abs(b) for b in h)
        out.extend((
            Row("upfirdn", f"u{c}", rates, "-", x, h, longway(x, h, rates, 0, n), scale),
            Row("upfirdn_len", f"l{c}", rates, f"{nx},{nh}", None, None, [n], 1)))
        sd = sds(nx, 400 + c)
        e2 = [root([h[t * down - i * up] * sd[i] for i in range(nx)
                    if 0 <= t * down - i * up < nh]) for t in range(n)]
        out.append(Row("upfirdn_u", f"v{c}", rates, lst(sd), x, h, e2, 1))
    return out


def poly_rows() -> list[Row]:
    """Rows of the Kaiser design and the polyphase functions."""
    out: list[Row] = []
    cases = [(20, 2, 1, 4, 6.0), (24, 1, 3, 3, 5.0), (30, 3, 2, 4, 8.0), (25, 4, 6, 3, 6.0),
             (16, 5, 5, 2, 4.0)]
    for c, (nx, up, down, half, beta) in enumerate(cases):
        x = signal(200 + c, nx)
        h, delay, u, d = kaiser(up, down, half, beta)
        n = -(-(nx * up) // down)
        xm = [mpmath.mpf(a.numerator) / a.denominator for a in x]
        rates, red = (up, down), (u, d)
        sx = sum(abs(a) for a in x)
        param = f"{half},{beta}"
        scale = sx * sum(abs(b) for b in h)
        out.extend((
            Row("resample_poly_kaiser", f"p{c}", rates, param, x, None,
                longway(xm, h, red, delay, n), scale),
            Row("kaiser_lowpass", f"k{c}", rates, param, None, None, h, 1)))
        out.extend((
            Row("kaiser_filter_len", f"n{c}", rates, str(half), None, None, [len(h)], 1),
            Row("resample_poly_len", f"m{c}", rates, str(nx), None, None, [n], 1)))
        hf = [mpmath.mpf(float(v)) for v in h]
        scale = sx * sum(abs(b) for b in hf)
        out.append(Row("resample_poly", f"q{c}", rates, "-", x, [float(v) for v in hf],
                       longway(xm, hf, red, delay, n), scale))
        sd = sds(nx, 500 + c)
        e4 = [root([hf[t * d + delay - i * u] * sd[i] for i in range(nx)
                    if 0 <= t * d + delay - i * u < len(hf)]) for t in range(n)]
        out.append(Row("resample_poly_u", f"w{c}", rates, lst(sd), x, [float(v) for v in hf],
                       e4, 1))
    return out


def fourier_rows() -> list[Row]:
    """Rows of the Fourier functions."""
    out: list[Row] = []
    cases = [(8, 12), (9, 14), (12, 8), (13, 6), (8, 8), (7, 7), (6, 11), (10, 5), (1, 4)]
    for c, (n, m) in enumerate(cases):
        x = signal(300 + c, n)
        out.append(Row("resample_fourier", f"f{c}", (m, n), "-", x, None, fourier(x, m),
                       sum(abs(a) for a in x)))
        sd = sds(n, 600 + c)
        cols = [fourier([Fraction(int(i == j)) for i in range(n)], m) for j in range(n)]
        e5 = [root([cols[j][t] * sd[j] for j in range(n)]) for t in range(m)]
        out.append(Row("resample_fourier_u", f"g{c}", (m, n), lst(sd), x, None, e5, 1))
    return out


def rows() -> list[str]:
    """Build every line."""
    with mpmath.workdps(60):
        return [r.line() for r in upfirdn_rows() + poly_rows() + fourier_rows()]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    head = (f"# gen_resample.py v1; Python {platform.python_version()}; "
            f"mpmath {mpmath.__version__}; {args.date}\n"
            "# O: exact Fraction long way (upfirdn); mpmath 60-digit Kaiser and DFT.\n"
            f"# {COLUMNS}\n")
    path = ROOT / "tests" / "data" / "resample.tsv"
    path.write_text(head + "\n".join(rows()) + "\n", encoding="utf-8")

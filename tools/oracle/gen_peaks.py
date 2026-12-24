"""Generate peak-finding references: exact Fraction tables and mpmath closed forms.

Shares no code with the crate. Every peak table is built from the definitions by a direct search:
the prominence of a peak looks for the nearest higher sample on each side with a loop over all
samples, the parabola vertex is the exact solution of a 3 x 3 linear system, and the areas are
exact sums over the segments of the piecewise-linear curve. A Gaussian row has the closed forms
(mpmath, 60 digits).
"""

from __future__ import annotations

import argparse
import datetime as dt
import functools
import itertools
import math
import operator
import platform
from fractions import Fraction
from typing import Any

import mpmath
from gen_baseline import COLUMNS, ROOT, Row, solve

NONE = float("nan")
HALF = Fraction(1, 2)


def plateaus(y: list[Fraction]) -> list[tuple[int, int]]:
    """Flat tops with a lower sample on each side, as (first, last)."""
    out = []
    for i in range(1, len(y) - 1):
        if y[i] > y[i - 1]:
            j = i
            while j + 1 < len(y) and y[j + 1] == y[i]:
                j += 1
            if j + 1 < len(y) and y[j + 1] < y[i]:
                out.append((i, j))
    return out


def vertex(x: list[Fraction], y: list[Fraction], m: int) -> tuple[Fraction, Fraction]:
    """Exact vertex of the parabola through three samples."""
    pts = [(x[k], y[k]) for k in (m - 1, m, m + 1)]
    a = [[p**2, p, Fraction(1)] for p, _ in pts]
    c2, c1, c0 = solve(a, [q for _, q in pts])
    return -c1 / (2 * c2), c0 - c1 * c1 / (4 * c2)


def cross(x: list[Fraction], y: list[Fraction], start: int, level: Fraction, step: int) -> Fraction:
    """Axis value where the curve first falls to the level going from `start` by `step`."""
    k = start
    while 0 <= k + step < len(y):
        if y[k + step] <= level:
            xa, xb, ya, yb = x[k + step], x[k], y[k + step], y[k]
            return xa + (level - ya) * (xb - xa) / (yb - ya)
        k += step
    return x[k]


def measure(x: list[Fraction], y: list[Fraction], span: tuple[int, int], frac: Fraction) -> list:
    """Measure one peak.

    The ten values are index, position, height, fit height, prominence, bases, width,
    left x and right x.
    """
    first, last = span
    m = (first + last) // 2
    h = y[m]
    left = next((k for k in range(first - 1, -1, -1) if y[k] > h), -1)
    right = next((k for k in range(last + 1, len(y)) if y[k] > h), len(y))
    lmin = min(y[left + 1:first])
    rmin = min(y[last + 1:right])
    lbase = max(k for k in range(left + 1, first) if y[k] == lmin)
    rbase = min(k for k in range(last + 1, right) if y[k] == rmin)
    prom = h - max(lmin, rmin)
    level = h - frac * prom
    lx, rx = cross(x, y, first, level, -1), cross(x, y, last, level, 1)
    if first < last:
        pos, fit = (x[first] + x[last]) / 2, h
    else:
        pos, fit = vertex(x, y, m)
    return [m, pos, h, fit, prom, lbase, rbase, rx - lx, lx, rx]


def table(x: list[Fraction], y: list[Fraction], lim: tuple) -> list:
    """Peaks that pass the limits (fraction, min prominence, min distance, min height)."""
    frac, minprom, mindist, minh = lim
    found = [measure(x, y, s, frac) for s in plateaus(y)]
    rows = [r for r in found if (math.isnan(minprom) or r[4] >= minprom)
            and (math.isnan(minh) or r[2] >= minh)]
    if not math.isnan(mindist):
        def keep(kept: list, r: list) -> list:
            far = all(abs(x[r[0]] - x[k[0]]) >= mindist for k in kept)
            return [*kept, r] if far else kept

        rows = sorted(functools.reduce(keep, sorted(rows, key=lambda q: (-q[2], q[0])), []),
                      key=operator.itemgetter(0))
    return list(itertools.chain.from_iterable(rows))


def at(x: list[Fraction], y: list[Fraction], p: Fraction) -> Fraction:
    """Linear interpolation of the curve at p."""
    j = next(k for k in range(len(x) - 1) if x[k] <= p <= x[k + 1])
    return y[j] + (y[j + 1] - y[j]) * (p - x[j]) / (x[j + 1] - x[j])


def area(x: list[Fraction], y: list[Fraction], lo: Fraction, hi: Fraction,
         *, base: bool) -> Fraction:
    """Return the exact trapezoid area between lo and hi, optionally above the chord."""
    pts = sorted({lo, hi, *(v for v in x if lo < v < hi)})
    total = sum(((b - a) * (at(x, y, a) + at(x, y, b)) / 2 for a, b in itertools.pairwise(pts)),
                Fraction(0))
    if base:
        total -= (hi - lo) * (at(x, y, lo) + at(x, y, hi)) / 2
    return total


def multi_curve() -> tuple[list[Fraction], list[Fraction]]:
    """Return an uneven axis and a curve with several peaks, a flat top and an edge rise."""
    ys = [0, 1, 3, 1, 2, 2, 2, 1, 0, 4, 9, 5, 1, 1, 6, 2, 3, 3, 0, 1, 5]
    x = [Fraction(i) + Fraction((i * 5) % 3, 8) for i in range(len(ys))]
    return x, [Fraction(v, 2) for v in ys]


def exact_rows() -> list[Row]:
    """Triangle, parabola, multi-peak curve and area rows."""
    out = []
    tx = [Fraction(i) for i in range(9)]
    ty = [4 - abs(i - 4) for i in range(9)]
    ty = [Fraction(v) for v in ty]
    out.append(Row("find_peaks", "triangle", (HALF, NONE, NONE, NONE), tx, ty,
                   table(tx, ty, (HALF, NONE, NONE, NONE))))
    px = [Fraction(i, 2) for i in range(13)]
    py = [10 - (v - 3) ** 2 for v in px]
    out.append(Row("find_peaks", "parabola", (HALF, NONE, NONE, NONE), px, py,
                   table(px, py, (HALF, NONE, NONE, NONE))))
    x, y = multi_curve()
    limits = {"all": (HALF, NONE, NONE, NONE), "quarter": (Fraction(1, 4), NONE, NONE, NONE),
              "prom": (HALF, Fraction(3, 2), NONE, NONE), "dist": (HALF, NONE, Fraction(5), NONE),
              "height": (HALF, NONE, NONE, Fraction(3, 1)), "full": (Fraction(1), NONE, NONE, NONE)}
    for name, lim in limits.items():
        out.append(Row("find_peaks", name, lim, x, y, table(x, y, lim)))
    flat = [Fraction(2)] * 7
    out.append(Row("find_peaks", "flat", (HALF, NONE, NONE, NONE), [Fraction(i) for i in range(7)],
                   flat, []))
    edge = [Fraction(v) for v in (5, 3, 1, 0, 1, 2)]
    out.append(Row("find_peaks", "edge", (HALF, NONE, NONE, NONE), [Fraction(i) for i in range(6)],
                   edge, table([Fraction(i) for i in range(6)], edge, (HALF, NONE, NONE, NONE))))
    twin = [Fraction(v) for v in (0, 2, 5, 2, 0, 2, 5, 2, 0)]
    twx = [Fraction(i) for i in range(9)]
    out.append(Row("find_peaks", "twin", (HALF, NONE, NONE, NONE), twx, twin,
                   table(twx, twin, (HALF, NONE, NONE, NONE))))
    for c, (lo, hi) in enumerate(((x[2], x[9]), (Fraction(5, 2), Fraction(37, 3)),
                                  (x[0], x[-1]), (Fraction(29, 4), Fraction(30, 4)))):
        for base in (False, True):
            name = "peak_area_baseline" if base else "peak_area"
            out.append(Row(name, f"a{c}", (lo, hi, 0, 0), x, y, [area(x, y, lo, hi, base=base)]))
            sd = Fraction(1, 10)
            out.append(Row(name + "_u", f"u{c}", (lo, hi, sd, 0), x, y,
                           [area(x, y, lo, hi, base=base),
                            area_std(x, y, (lo, hi), sd, base=base)]))
    return out


def area_std(x: list[Fraction], y: list[Fraction], span: tuple[Fraction, Fraction],
             sd: Fraction, *, base: bool) -> Any:
    """Return the standard deviation of an area.

    The area is linear, so the change of the area for a unit change of one sample is its exact
    weight; the variance is the sum of (weight * sd)^2.
    """
    lo, hi = span
    whole = area(x, y, lo, hi, base=base)
    var = Fraction(0)
    for k in range(len(y)):
        bumped = [v + (1 if i == k else 0) for i, v in enumerate(y)]
        var += ((area(x, bumped, lo, hi, base=base) - whole) * sd) ** 2
    return mpmath.sqrt(mpmath.mpf(var.numerator) / var.denominator)


def formula_rows() -> list[Row]:
    """Work length, resolution, noise and signal-to-noise rows from the definitions."""
    out = [Row("find_peaks_work_len", f"w{n}", (n, 0, 0, 0), [], [], [2 * n]) for n in (1, 9)]
    sd = [Fraction(1, 10), Fraction(1, 5)]
    for c, (xa, wa, xb, wb) in enumerate(((1, 2, 7, 4), (Fraction(1, 2), 3, Fraction(13, 2), 1))):
        res = abs(Fraction(xb) - xa) / ((Fraction(wa) + wb) / 2)
        out.append(Row("peak_resolution", f"r{c}", (xa, wa, xb, wb), [], [], [res]))
        w = Fraction(wa) + wb
        var = (2 / w) ** 2 * (sd[0] ** 2 + sd[1] ** 2) + (res / w) ** 2 * (sd[1] ** 2 + sd[0] ** 2)
        out.append(Row("peak_resolution_u", f"r{c}", (xa, wa, xb, wb), sd, [sd[1], sd[0]],
                       [res, mpmath.sqrt(mpmath.mpf(var.numerator) / var.denominator)]))
    y = [Fraction(v, 4) for v in (3, 9, 4, 1, 7, 2, 5)]
    mean = sum(y, Fraction(0)) / len(y)
    ssq = sum(((v - mean) ** 2 for v in y), Fraction(0)) / (len(y) - 1)
    root = mpmath.sqrt(mpmath.mpf(ssq.numerator) / ssq.denominator)
    out.append(Row("noise_std", "n0", (0, 0, 0, 0), [], y, [root]))
    cases = ((9, 3, Fraction(3, 5), Fraction(3, 10)),
             (Fraction(7, 2), Fraction(1, 4), Fraction(1, 10), Fraction(1, 50)))
    for c, (prom, noise, sp, sn) in enumerate(cases):
        r = Fraction(prom) / noise
        out.append(Row("peak_snr", f"s{c}", (prom, noise, 0, 0), [], [], [r]))
        var = (sp / noise) ** 2 + (r * sn / noise) ** 2
        out.append(Row("peak_snr_u", f"s{c}", (prom, noise, sp, sn), [], [],
                       [r, mpmath.sqrt(mpmath.mpf(var.numerator) / var.denominator)]))
    return out


def gauss_rows() -> list[Row]:
    """Return a sampled Gaussian row with closed forms of position, height, width and area."""
    sigma, mu, amp = mpmath.mpf(1), mpmath.mpf("0.33"), mpmath.mpf(2)
    step = mpmath.mpf(1) / 10
    x = [-6 + step * i for i in range(121)]
    y = [amp * mpmath.exp(-((v - mu) ** 2) / (2 * sigma**2)) for v in x]
    fwhm = 2 * mpmath.sqrt(2 * mpmath.log(2)) * sigma
    root = sigma * mpmath.sqrt(2)
    full = amp * sigma * mpmath.sqrt(mpmath.pi / 2) * (mpmath.erf((6 - mu) / root)
                                                       - mpmath.erf((-6 - mu) / root))
    return [Row("find_peaks", "gauss", (HALF, NONE, NONE, NONE), x, y, [mu, amp, fwhm, full])]


def all_lines() -> list[str]:
    """Text of every reference row."""
    with mpmath.workdps(60):
        return [r.line() for r in (*exact_rows(), *gauss_rows(), *formula_rows())]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    head = (f"# gen_peaks.py v1; Python {platform.python_version()}; "
            f"mpmath {mpmath.__version__}; {args.date}\n"
            "# O: exact Fraction tables by direct search; mpmath closed forms of a Gaussian.\n"
            f"# {COLUMNS}\n")
    path = ROOT / "tests" / "data" / "peaks.tsv"
    path.write_text(head + "\n".join(all_lines()) + "\n", encoding="utf-8")

"""Generate baseline-correction references: exact Fraction fits and mpmath dense solves.

Shares no code with the crate. Two ranges and polynomial: exact least squares in `Fraction`
arithmetic (normal equations of the monomial basis, clipping repeated with exact `min`).
Penalized least squares: the full dense matrix W + lambda D^T D solved by mpmath at 60 digits,
the weights updated until they no longer change.
"""

from __future__ import annotations

import argparse
import datetime as dt
import math
import pathlib
import platform
from dataclasses import dataclass
from fractions import Fraction

import mpmath
from gen_resample import signal

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = "function\tcase\ta\tb\tc\td\tx\ty\texpected"


@dataclass
class Row:
    """One reference line."""

    function: str
    case: str
    params: tuple
    x: list
    y: list
    expected: list

    def line(self) -> str:
        """Tab separated text of the row."""
        def txt(v: object) -> str:
            return repr(math.fsum([mpmath.mpf(v.numerator) / v.denominator
                                   if isinstance(v, Fraction) else v]))
        cols = [self.function, self.case, *(txt(p) for p in self.params),
                ",".join(txt(v) for v in self.x), ",".join(txt(v) for v in self.y),
                ",".join(txt(v) for v in self.expected)]
        return "\t".join(cols)


def solve(a: list[list[Fraction]], b: list[Fraction]) -> list[Fraction]:
    """Gauss-Jordan elimination in exact arithmetic."""
    n = len(a)
    m = [[*row, b[i]] for i, row in enumerate(a)]
    for col in range(n):
        piv = next(r for r in range(col, n) if m[r][col] != 0)
        m[col], m[piv] = m[piv], m[col]
        m[col] = [v / m[col][col] for v in m[col]]
        for r in range(n):
            if r != col and m[r][col] != 0:
                f = m[r][col]
                m[r] = [v - f * w for v, w in zip(m[r], m[col], strict=True)]
    return [m[i][n] for i in range(n)]


def fit(x: list[Fraction], y: list[Fraction], degree: int) -> list[Fraction]:
    """Exact least-squares polynomial values at x."""
    gram = [[sum((v ** (k + ell) for v in x), Fraction(0)) for ell in range(degree + 1)]
            for k in range(degree + 1)]
    rhs = [sum((v ** k * w for v, w in zip(x, y, strict=True)), Fraction(0))
           for k in range(degree + 1)]
    c = solve(gram, rhs)
    return [sum((c[k] * v ** k for k in range(degree + 1)), Fraction(0)) for v in x]


def grid(n: int) -> list[Fraction]:
    """Build the axis 0, 1/2, 1, ..."""
    return [Fraction(i, 2) for i in range(n)]


def range_rows() -> list[Row]:
    """Straight line through two ranges."""
    out = []
    for c, (n, rng) in enumerate(((12, (0, 2, 8, 11)), (16, (0, 3, 10, 15)), (9, (0, 1, 3, 4)))):
        x = grid(n)
        y = [a + Fraction(1, 4) * v for a, v in zip(signal(300 + c, n), x, strict=True)]
        lo1, hi1, lo2, hi2 = (Fraction(r, 2) for r in rng)
        pick = [i for i, v in enumerate(x) if lo1 <= v <= hi1 or lo2 <= v <= hi2]
        line = fit([x[i] for i in pick], [y[i] for i in pick], 1)
        c1 = (line[1] - line[0]) / (x[pick[1]] - x[pick[0]])
        base = [line[0] + c1 * (v - x[pick[0]]) for v in x]
        params = (lo1, hi1, lo2, hi2)
        out.append(Row("baseline_two_ranges", f"r{c}", params, x, y, base))
    return out


def poly_rows() -> list[Row]:
    """Polynomial with clipping."""
    out = []
    for c, (n, degree, clips) in enumerate(((15, 1, 0), (20, 2, 0), (20, 2, 3), (25, 3, 5),
                                            (30, 4, 2))):
        x = grid(n)
        y = signal(400 + c, n)
        y = [a + Fraction(1, 8) * v * v - 3 for a, v in zip(y, x, strict=True)]
        y[n // 2] += 40
        y[n // 2 + 1] += 25
        base = fit(x, y, degree)
        for _ in range(clips):
            base = fit(x, [min(a, b) for a, b in zip(y, base, strict=True)], degree)
        out.append(Row("baseline_polynomial", f"p{c}", (degree, clips, 0, 0), x, y, base))
    return out


def asls_base(y: list[Fraction], lam: Fraction, p: Fraction) -> list:
    """Dense solve of (W + lam D^T D) z = W y, weights updated until they do not change."""
    n = len(y)
    d = mpmath.zeros(n - 2, n)
    for r in range(n - 2):
        d[r, r], d[r, r + 1], d[r, r + 2] = 1, -2, 1
    pen = mpmath.mpf(lam.numerator) / lam.denominator * (d.T * d)
    yv = mpmath.matrix([mpmath.mpf(v.numerator) / v.denominator for v in y])
    w = [mpmath.mpf(1)] * n
    pm = mpmath.mpf(p.numerator) / p.denominator
    z = yv
    for _ in range(200):
        wm = mpmath.diag(w)
        z = mpmath.lu_solve(wm + pen, wm * yv)
        new = [pm if yv[i] > z[i] else 1 - pm for i in range(n)]
        if new == w:
            break
        w = new
    return [z[i] for i in range(n)]


def asls_rows() -> list[Row]:
    """Penalized least squares with asymmetric weights."""
    out = []
    cases = ((20, Fraction(100), Fraction(1, 100)), (30, Fraction(1000), Fraction(1, 20)),
             (25, Fraction(10), Fraction(1, 10)), (40, Fraction(10000), Fraction(1, 100)))
    for c, (n, lam, p) in enumerate(cases):
        x = grid(n)
        y = [a + Fraction(v, 4) for a, v in zip(signal(500 + c, n), x, strict=True)]
        y[n // 3] += 30
        y[n // 3 + 1] += 20
        out.append(Row("baseline_asls", f"s{c}", (lam, p, 200, Fraction(1, 10**10)), x, y,
                       asls_base(y, lam, p)))
    return out


def blank_rows() -> list[Row]:
    """Work lengths, blank subtraction and its uncertainty (x holds the blank curve)."""
    out = [Row("baseline_asls_work_len", f"w{n}", (n, 0, 0, 0), [], [], [6 * n]) for n in (3, 20)]
    for c, (n, scale) in enumerate(((6, Fraction(3, 2)), (10, Fraction(1, 4)))):
        blank = signal(600 + c, n)
        y = signal(620 + c, n)
        corrected = [a - scale * b for a, b in zip(y, blank, strict=True)]
        out.append(Row("baseline_blank", f"b{c}", (scale, 0, 0, 0), blank, y, corrected))
        sy, sb = Fraction(3, 10), Fraction(1, 5)
        std = mpmath.sqrt((mpmath.mpf(sy.numerator) / sy.denominator) ** 2
                          + (mpmath.mpf((scale * sb).numerator)
                             / (scale * sb).denominator) ** 2)
        out.append(Row("baseline_blank_u", f"u{c}", (scale, sy, sb, 0), blank, y, [std] * n))
    return out


def all_lines() -> list[str]:
    """Text of every reference row, built at 60 digits."""
    with mpmath.workdps(60):
        return [r.line() for r in (*range_rows(), *poly_rows(), *asls_rows(), *blank_rows())]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    head = (f"# gen_baseline.py v1; Python {platform.python_version()}; "
            f"mpmath {mpmath.__version__}; {args.date}\n"
            "# O: exact Fraction least squares; mpmath 60-digit dense penalized solves.\n"
            f"# {COLUMNS}\n")
    path = ROOT / "tests" / "data" / "baseline.tsv"
    path.write_text(head + "\n".join(all_lines()) + "\n", encoding="utf-8")

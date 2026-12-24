"""Generate smoothing references: exact Savitzky-Golay weights and mpmath Gaussian kernels.

Shares no code with the crate. Savitzky-Golay weights: the normal equations of the least-squares
polynomial solved in exact `Fraction` arithmetic; the filter applies them to an explicitly padded
list of dyadic samples. Gaussian: kernels and filters in mpmath at 60 digits. The edge modes are
written here as index rules on a plain list.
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

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = "function\tcase\ta\tb\tc\td\tmode\tx\texpected"


def signal(seed: int, n: int) -> list[Fraction]:
    """Dyadic test numbers k/16 from a fixed linear congruential sequence."""
    out, s = [], seed
    for _ in range(n):
        s = (s * 1103515245 + 12345) % 2**31
        out.append(Fraction((s >> 8) % 65 - 32, 16))
    return out


def solve(a: list[list[Fraction]], b: list[Fraction]) -> list[Fraction]:
    """Gauss-Jordan elimination in exact arithmetic."""
    n = len(a)
    m = [row[:] + [b[i]] for i, row in enumerate(a)]
    for col in range(n):
        piv = next(r for r in range(col, n) if m[r][col] != 0)
        m[col], m[piv] = m[piv], m[col]
        m[col] = [v / m[col][col] for v in m[col]]
        for r in range(n):
            if r != col and m[r][col] != 0:
                f = m[r][col]
                m[r] = [v - f * w for v, w in zip(m[r], m[col], strict=True)]
    return [m[i][n] for i in range(n)]


def sg_weights(window: int, degree: int, deriv: int, delta: Fraction) -> list[Fraction]:
    """Weights c_j, j = -m..m: row `deriv` of the least-squares solution times deriv!/delta^deriv."""
    half = window // 2
    js = range(-half, half + 1)
    gram = [[sum(Fraction(j) ** (k + ell) for j in js) for ell in range(degree + 1)]
            for k in range(degree + 1)]
    unit = [Fraction(int(k == deriv)) for k in range(degree + 1)]
    u = solve(gram, unit)  # row `deriv` of the inverse (the Gram matrix is symmetric)
    scale = Fraction(math.factorial(deriv)) / delta**deriv
    return [scale * sum(u[k] * Fraction(j) ** k for k in range(degree + 1)) for j in js]


def extend(x: list, i: int, mode: str) -> object:
    """Value of the signal at index i for the edge mode (constant value 0)."""
    n = len(x)
    if mode == "constant":
        return x[i] if 0 <= i < n else Fraction(0)
    if mode == "nearest":
        return x[min(max(i, 0), n - 1)]
    if mode == "periodic":
        return x[i % n]
    j = i % (2 * n)  # reflect: d c b a | a b c d | d c b a
    return x[j] if j < n else x[2 * n - 1 - j]


@dataclass
class Row:
    """One reference line."""

    function: str
    case: str
    params: tuple
    mode: str
    x: list | None
    expected: list

    def line(self) -> str:
        """Tab separated text of the row."""
        def txt(v: object) -> str:
            return repr(float(v)) if not isinstance(v, str) else v
        cols = [self.function, self.case, *(str(p) for p in self.params), self.mode,
                ",".join(txt(v) for v in self.x) if self.x else "-",
                ",".join(txt(v) for v in self.expected)]
        return "\t".join(cols)


def sg_rows() -> list[Row]:
    """Savitzky-Golay weights and filters."""
    out: list[Row] = []
    cases = [(5, 2, 0, 1), (5, 2, 1, 1), (7, 3, 2, 1), (9, 4, 0, 1), (11, 2, 1, 2),
             (7, 2, 2, 4), (3, 1, 0, 1), (1, 0, 0, 1), (13, 5, 3, 1), (9, 3, 1, 1)]
    for c, (w, p, d, delta) in enumerate(cases):
        wts = sg_weights(w, p, d, Fraction(delta))
        out.append(Row("sg_coeffs", f"c{c}", (w, p, d, delta), "-", None, wts))
    mi = 0
    for mode in ("reflect", "nearest", "constant", "periodic"):
        for w, p, d, delta in [(5, 2, 0, 1), (7, 3, 1, 2), (5, 2, 2, 1)]:
            n = 12 + mi
            x = signal(40 + mi, n)
            wts = sg_weights(w, p, d, Fraction(delta))
            half = w // 2
            y = [sum(wts[t] * extend(x, i + t - half, mode) for t in range(w)) for i in range(n)]
            out.append(Row("sg_filter", f"f{mi}", (w, p, d, delta), mode, x, y))
            mi += 1
    return out


def gauss_kernel(sigma: Fraction, order: int, truncate: Fraction) -> list:
    """Sampled Gaussian (or derivative) with unit sum of the plain Gaussian."""
    s = mpmath.mpf(sigma.numerator) / sigma.denominator
    r = math.ceil(truncate * sigma)
    g = [mpmath.exp(-mpmath.mpf(i) ** 2 / (2 * s**2)) for i in range(-r, r + 1)]
    total = sum(g)
    poly = {0: lambda i: mpmath.mpf(1), 1: lambda i: -mpmath.mpf(i) / s**2,
            2: lambda i: mpmath.mpf(i) ** 2 / s**4 - 1 / s**2}[order]
    return [poly(i) * v / total for i, v in zip(range(-r, r + 1), g, strict=True)]


def gauss_rows() -> list[Row]:
    """Gaussian kernels and 1-D filters."""
    out: list[Row] = []
    cases = [(Fraction(1), 0, Fraction(4)), (Fraction(3, 2), 0, Fraction(3)),
             (Fraction(2), 1, Fraction(4)), (Fraction(1, 2), 2, Fraction(5, 2)),
             (Fraction(5, 2), 2, Fraction(4)), (Fraction(1, 4), 0, Fraction(4))]
    for c, (sig, order, trunc) in enumerate(cases):
        out.append(Row("gauss_kernel", f"k{c}", (float(sig), order, float(trunc), 0), "-", None,
                       gauss_kernel(sig, order, trunc)))
    mi = 0
    for mode in ("reflect", "nearest", "constant", "periodic"):
        for sig, order, trunc in [(Fraction(1), 0, Fraction(3)), (Fraction(3, 2), 1, Fraction(3)),
                                  (Fraction(1), 2, Fraction(4))]:
            n = 9 + mi
            x = signal(90 + mi, n)
            ker = gauss_kernel(sig, order, trunc)
            r = len(ker) // 2
            y = [sum(ker[t] * mpmath.mpf(extend(x, i + r - t, mode).numerator)
                     / extend(x, i + r - t, mode).denominator for t in range(len(ker)))
                 for i in range(n)]
            out.append(Row("gauss_filter", f"g{mi}", (float(sig), order, float(trunc), 0), mode,
                           x, y))
            mi += 1
    return out


def rows() -> list[str]:
    """Build every line."""
    with mpmath.workdps(60):
        return [r.line() for r in sg_rows() + gauss_rows()]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    head = (f"# gen_smoothing.py v1; Python {platform.python_version()}; "
            f"mpmath {mpmath.__version__}; {args.date}\n"
            "# O: exact Fraction Savitzky-Golay weights; mpmath 60-digit Gaussian kernels.\n"
            f"# {COLUMNS}\n")
    path = ROOT / "tests" / "data" / "smoothing.tsv"
    path.write_text(head + "\n".join(rows()) + "\n", encoding="utf-8")

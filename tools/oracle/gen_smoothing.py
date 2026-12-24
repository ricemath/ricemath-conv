"""Generate smoothing references: exact Savitzky-Golay weights and mpmath Gaussian kernels.

Shares no code with the crate. Savitzky-Golay weights: the normal equations of the least-squares
polynomial solved in exact `Fraction` arithmetic; the filter applies them to an explicitly padded
list of dyadic samples. Gaussian: kernels and filters in mpmath at 60 digits. The edge modes are
written here as index rules on a plain list. Uncertainties: the exact variance of the linear map,
each source sample counted once with the sum of its weights.
"""

from __future__ import annotations

import argparse
import datetime as dt
import itertools
import math
import pathlib
import platform
from dataclasses import dataclass
from fractions import Fraction

import mpmath

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = "function\tcase\ta\tb\tc\td\tmode\tx\taux\texpected"
MODES = ("reflect", "nearest", "constant", "periodic")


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


def sg_weights(window: int, degree: int, deriv: int, delta: Fraction) -> list[Fraction]:
    """Give the weights c_j, j = -m..m, of the least-squares fit (row `deriv`, times d!/delta^d)."""
    half = window // 2
    js = range(-half, half + 1)
    gram = [[sum(Fraction(j) ** (k + ell) for j in js) for ell in range(degree + 1)]
            for k in range(degree + 1)]
    unit = [Fraction(int(k == deriv)) for k in range(degree + 1)]
    u = solve(gram, unit)  # row `deriv` of the inverse (the Gram matrix is symmetric)
    scale = Fraction(math.factorial(deriv)) / delta**deriv
    return [scale * sum(u[k] * Fraction(j) ** k for k in range(degree + 1)) for j in js]


def src_index(i: int, n: int, mode: str) -> int | None:
    """Index of the sample that stands for index i, or None for the constant 0."""
    if mode == "constant":
        return i if 0 <= i < n else None
    if mode == "nearest":
        return min(max(i, 0), n - 1)
    if mode == "periodic":
        return i % n
    j = i % (2 * n)  # reflect: d c b a | a b c d | d c b a
    return j if j < n else 2 * n - 1 - j


def at(x: list, i: int, mode: str) -> object:
    """Value of the signal at index i for the edge mode (constant value 0)."""
    s = src_index(i, len(x), mode)
    return Fraction(0) if s is None else x[s]


def std_of(weights: list, pos: list[int | None], sds: list) -> object:
    """sqrt(sum_s (W_s sd_s)^2); `pos` is the source index of each weight."""
    total: dict[int, object] = {}
    for w, s in zip(weights, pos, strict=True):
        if s is not None:
            total[s] = total.get(s, 0) + w
    return mpmath.sqrt(sum(((num(w) if isinstance(w, Fraction) else w) * num(sds[s])) ** 2
                           for s, w in total.items()))


@dataclass
class Row:
    """One reference line."""

    function: str
    case: str
    params: tuple
    mode: str
    x: list | None
    aux: str
    expected: list

    def line(self) -> str:
        """Tab separated text of the row."""
        def txt(v: object) -> str:
            return repr(float(v))
        cols = [self.function, self.case, *(str(p) for p in self.params), self.mode,
                ",".join(txt(v) for v in self.x) if self.x else "-", self.aux,
                ",".join(txt(v) for v in self.expected)]
        return "\t".join(cols)


def sg_rows() -> list[Row]:
    """Savitzky-Golay weights, lengths, filters and uncertainties."""
    out: list[Row] = []
    cases = [(5, 2, 0, 1), (5, 2, 1, 1), (7, 3, 2, 1), (9, 4, 0, 1), (11, 2, 1, 2),
             (7, 2, 2, 4), (3, 1, 0, 1), (1, 0, 0, 1), (13, 5, 3, 1), (9, 3, 1, 1)]
    for c, (w, p, d, delta) in enumerate(cases):
        wts = sg_weights(w, p, d, Fraction(delta))
        out.append(Row("savgol_coeffs", f"c{c}", (w, p, d, delta), "-", None, "-", wts))
        out.append(Row("savgol_coeffs_work_len", f"a{c}", (w, p, 0, 0), "-", None, "-",
                       [w + 6 * (p + 1)]))
        out.append(Row("savgol_filter_work_len", f"b{c}", (w, p, 0, 0), "-", None, "-",
                       [2 * w + 6 * (p + 1)]))
    mi = 0
    for mode in MODES:
        for w, p, d, delta in [(5, 2, 0, 1), (7, 3, 1, 2), (5, 2, 2, 1)]:
            n = 12 + mi
            x = signal(40 + mi, n)
            wts = sg_weights(w, p, d, Fraction(delta))
            half = w // 2
            y = [sum(wts[t] * at(x, i + t - half, mode) for t in range(w)) for i in range(n)]
            out.append(Row("savgol_filter", f"f{mi}", (w, p, d, delta), mode, x, "-", y))
            sds = [Fraction(1 + (k * 3) % 5, 10) for k in range(n)]
            u = [std_of(wts, [src_index(i + t - half, n, mode) for t in range(w)], sds)
                 for i in range(n)]
            aux = ",".join(repr(float(s)) for s in sds)
            out.append(Row("savgol_filter_u", f"u{mi}", (w, p, d, delta), mode, x, aux, u))
            mi += 1
    return out


def gauss_kernel(sigma: Fraction, order: int, truncate: Fraction) -> list:
    """Give the sampled Gaussian (or derivative), divided by the sum of the plain Gaussian."""
    s = mpmath.mpf(sigma.numerator) / sigma.denominator
    r = math.ceil(truncate * sigma)
    g = [mpmath.exp(-mpmath.mpf(i) ** 2 / (2 * s**2)) for i in range(-r, r + 1)]
    total = sum(g)
    poly = [lambda _i: mpmath.mpf(1), lambda i: -mpmath.mpf(i) / s**2,
            lambda i: mpmath.mpf(i) ** 2 / s**4 - 1 / s**2][order]
    return [poly(i) * v / total for i, v in zip(range(-r, r + 1), g, strict=True)]


def num(v: Fraction) -> mpmath.mpf:
    """Convert a Fraction to an mpmath number."""
    return mpmath.mpf(v.numerator) / v.denominator


def gauss_rows() -> list[Row]:
    """Gaussian kernels, 1-D filters and their uncertainties."""
    out: list[Row] = []
    cases = [(Fraction(1), 0, Fraction(4)), (Fraction(3, 2), 0, Fraction(3)),
             (Fraction(2), 1, Fraction(4)), (Fraction(1, 2), 2, Fraction(5, 2)),
             (Fraction(5, 2), 2, Fraction(4)), (Fraction(1, 4), 0, Fraction(4))]
    for c, (sig, order, trunc) in enumerate(cases):
        par = (float(sig), order, float(trunc), 0)
        out.append(Row("gaussian_kernel", f"k{c}", par, "-", None, "-",
                       gauss_kernel(sig, order, trunc)))
        out.append(Row("gaussian_kernel_len", f"n{c}", par, "-", None, "-",
                       [2 * math.ceil(trunc * sig) + 1]))
    mi = 0
    for mode in MODES:
        for sig, order, trunc in [(Fraction(1), 0, Fraction(3)), (Fraction(3, 2), 1, Fraction(3)),
                                  (Fraction(1), 2, Fraction(4))]:
            n = 9 + mi
            x = signal(90 + mi, n)
            ker = gauss_kernel(sig, order, trunc)
            r = len(ker) // 2
            par = (float(sig), order, float(trunc), 0)
            y = [sum(ker[t] * num(at(x, i + r - t, mode)) for t in range(len(ker)))
                 for i in range(n)]
            out.append(Row("gaussian_filter_1d", f"g{mi}", par, mode, x, "-", y))
            sds = [Fraction(1 + (k * 3) % 5, 10) for k in range(n)]
            u = [std_of(ker, [src_index(i + r - t, n, mode) for t in range(len(ker))], sds)
                 for i in range(n)]
            aux = ",".join(repr(float(s)) for s in sds)
            out.append(Row("gaussian_filter_1d_u", f"v{mi}", par, mode, x, aux, u))
            mi += 1
    return out


def nd_rows() -> list[Row]:
    """2-D and 3-D filters as the direct sum with the product kernel (mode in the row)."""
    out: list[Row] = []
    specs = [((4, 5), (Fraction(1), Fraction(3, 2)), (0, 1), "reflect"),
             ((5, 3), (Fraction(1, 2), Fraction(1)), (2, 0), "periodic"),
             ((3, 4), (Fraction(1), Fraction(1)), (0, 0), "constant"),
             ((4, 4), (Fraction(3, 4), Fraction(5, 4)), (1, 2), "nearest"),
             ((2, 3, 4), (Fraction(1), Fraction(1, 2), Fraction(3, 4)), (1, 0, 2), "reflect"),
             ((3, 2, 3), (Fraction(1, 2), Fraction(1), Fraction(1)), (0, 2, 1), "nearest")]
    trunc = Fraction(3)
    for c, (shape, sigmas, orders, mode) in enumerate(specs):
        x = signal(150 + c, math.prod(shape))
        kers = [gauss_kernel(s, o, trunc) for s, o in zip(sigmas, orders, strict=True)]
        y = []
        for pos in itertools.product(*[range(n) for n in shape]):
            acc = mpmath.mpf(0)
            for taps in itertools.product(*[range(len(k)) for k in kers]):
                wgt, flat, ok = mpmath.mpf(1), 0, True
                for ax, (p, t) in enumerate(zip(pos, taps, strict=True)):
                    s = src_index(p + len(kers[ax]) // 2 - t, shape[ax], mode)
                    if s is None:
                        ok = False
                        break
                    wgt *= kers[ax][t]
                    flat = flat * shape[ax] + s
                if ok:
                    acc += wgt * num(x[flat])
            y.append(acc)
        name = "gaussian_filter_2d" if len(shape) == 2 else "gaussian_filter_3d"
        aux = "|".join([",".join(map(str, shape)), ",".join(repr(float(s)) for s in sigmas),
                        ",".join(map(str, orders)), repr(float(trunc))])
        out.append(Row(name, f"d{c}", (0, 0, 0, 0), mode, x, aux, y))
    return out


def rows() -> list[str]:
    """Build every line."""
    with mpmath.workdps(60):
        return [r.line() for r in sg_rows() + gauss_rows() + nd_rows()]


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

"""Write tests/fixtures/values.tsv, values_f32.tsv, exact.tsv and MANIFEST of ricemath-conv.

Run from the repository root: nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date D.
Route O (mpmath, 50 digits) and route S (exact Fraction sums; for Wiener deconvolution the normal
equation in the time domain) come from formulas.py; the generator stops when they differ. The
tolerance factor of each function comes from the float mirror (mirror.py) of the stated method.
Route X: scipy.signal and numpy.fft, independent packages called for values.
"""

from __future__ import annotations

import argparse
import hashlib
import math
import pathlib
import random
import sys
from fractions import Fraction
from functools import partial

import mpmath
import numpy as np
import scipy
from scipy import signal

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from typing import TYPE_CHECKING

import formulas as fo
import mirror as mi

if TYPE_CHECKING:
    from collections.abc import Callable

VERSION = "1.0"
mpmath.mp.dps = 60
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
TYPES = {
    "f64": (np.float64, 2.0**-52, 2.0**-1022, 1.0e300, 1.2e308),
    "f32": (np.float32, 2.0**-23, 2.0**-126, 1.0e30, 3.0e38),
}
K_NORM_MIN = 4
X_KEEP = 4.0
COLUMNS = "function\tcase\tkind\tmode\tparam\tx\tk\tout\terror\to\ttol\tscale\txr"

Cx = tuple[list[float], list[float] | None]


class Case:
    """One input of the float functions: a name, the signal x and the kernel k."""

    def __init__(self, name: str, x: Cx, k: Cx) -> None:
        """Store the inputs; im is None for a real case."""
        self.name = name
        self.x = x
        self.k = k

    @property
    def is_complex(self) -> bool:
        """Return True for a complex case."""
        return self.x[1] is not None

    def finite(self) -> bool:
        """Return True when every input value is finite."""
        vals = self.x[0] + (self.x[1] or []) + self.k[0] + (self.k[1] or [])
        return all(math.isfinite(v) for v in vals)


def rounded(v: Cx, dtype: type) -> Cx:
    """Return the input rounded to the type (exact values of the type, as Python floats)."""
    re = [float(dtype(a)) for a in v[0]]
    return re, None if v[1] is None else [float(dtype(a)) for a in v[1]]


def fmt(v: float) -> str:
    """Return the shortest text that reads back as the same f64."""
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


def lst(vals: list[float]) -> str:
    """Return a comma-separated list, or `empty`."""
    return ",".join(fmt(v) for v in vals) if vals else "empty"


def flat(v: Cx) -> list[float]:
    """Return the values of an input: re, or re and im interleaved."""
    if v[1] is None:
        return list(v[0])
    return [c for pair in zip(v[0], v[1], strict=True) for c in pair]


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two >= v (and >= 1)."""
    p = 1
    while p < v:
        p *= 2
    return p


# ---------------------------------------------------------------------------------------------
# The cases (test numbers; seeded random values)
# ---------------------------------------------------------------------------------------------


def rnd(rng: random.Random, n: int) -> list[float]:
    """Return n random values in [-2, 2] with few bits (exact in f32)."""
    return [rng.randint(-(2**12), 2**12) / 2**11 for _ in range(n)]


def rnd_fine(rng: random.Random, n: int) -> list[float]:
    """Return n random values in [-1, 1] with all f64 bits used."""
    return [rng.uniform(-1.0, 1.0) for _ in range(n)]


def grid_cases(big: float, huge: float) -> list[Case]:
    """Return the analytic grid cases and the hard cases of the type."""
    dx = 0.05
    tg = [-3.0 + i * dx for i in range(121)]
    g1 = [float(fo.gauss(mpmath.mpf(t), mpmath.mpf("0.3"))) for t in tg]
    g2 = [float(fo.gauss(mpmath.mpf(t), mpmath.mpf("0.4")) * dx) for t in tg]
    te = [i * dx for i in range(81)]
    ex = [float(mpmath.exp(-mpmath.mpf(t) / mpmath.mpf("0.5")) / mpmath.mpf("0.5")) for t in te]
    ex[0] /= 2.0
    tk = [-1.2 + i * dx for i in range(49)]
    gk = [float(fo.gauss(mpmath.mpf(t), mpmath.mpf("0.2")) * dx) for t in tk]
    tiny = 1.0 / big
    dyn = [big, 0.0, 0.0, 0.0, 3.0 * tiny, 5.0 * tiny, -2.0 * tiny, 0.0, 0.0, 0.0, -2.0 * big]
    return [
        Case("gauss-gauss", (g1, None), (g2, None)),
        Case("exp-gauss", (ex, None), (gk, None)),
        Case("dynamic-range", (dyn, None), ([0.5, -1.25, 2.0], None)),
        Case("overflow", ([huge, huge], None), ([1.0, 1.0], None)),
    ]


def base_cases(rng: random.Random) -> list[Case]:
    """Return the general cases (seeded)."""
    cases = [
        Case("len1", ([1.5], None), ([-2.25], None)),
        Case("delta", (rnd(rng, 9), None), ([1.0], None)),
        Case("delta-shift", (rnd(rng, 7), None), ([0.0, 0.0, 1.0], None)),
        Case("zero-kernel", (rnd(rng, 8), None), ([0.0, 0.0, 0.0], None)),
        Case("short", ([1.0, 2.0, 3.0], None), ([0.0, 1.0, 0.5], None)),
        Case("k-longer", (rnd(rng, 3), None), (rnd(rng, 7), None)),
        Case("k-even", (rnd(rng, 10), None), (rnd(rng, 4), None)),
    ]
    for nx, nk in [(15, 3), (16, 8), (17, 9), (31, 7), (32, 32), (33, 16), (63, 9), (64, 64)]:
        cases.append(Case(f"n{nx}-k{nk}", (rnd_fine(rng, nx), None), (rnd_fine(rng, nk), None)))
    cases.append(Case("n65-k17", (rnd_fine(rng, 65), None), (rnd_fine(rng, 17), None)))
    cases.append(Case("long-n200-k7", (rnd_fine(rng, 200), None), (rnd_fine(rng, 7), None)))
    cases.append(Case("long-n300-k20", (rnd_fine(rng, 300), None), (rnd_fine(rng, 20), None)))
    cases.append(Case("complex-n12-k5", (rnd(rng, 12), rnd(rng, 12)), (rnd(rng, 5), rnd(rng, 5))))
    cases.append(
        Case(
            "complex-n33-k8",
            (rnd_fine(rng, 33), rnd_fine(rng, 33)),
            (rnd_fine(rng, 8), rnd_fine(rng, 8)),
        )
    )
    cases.append(Case("complex-k-longer", (rnd(rng, 4), rnd(rng, 4)), (rnd(rng, 6), rnd(rng, 6))))
    return cases


NONFINITE = [
    Case("nan", ([1.0, math.nan, 2.0, 3.0, 4.0, 5.0, 6.0], None), ([1.0, 2.0, 3.0], None)),
    Case("inf", ([1.0, 2.0, math.inf, 3.0, 4.0, 5.0, 6.0, 7.0], None), ([1.0, 0.0, -1.0], None)),
]


# ---------------------------------------------------------------------------------------------
# The rows
# ---------------------------------------------------------------------------------------------


class Out:
    """The writer of one float file: rows, the measured error ratios and counts."""

    def __init__(self, tname: str) -> None:
        """Start an empty file of the type tname."""
        self.tname = tname
        self.dtype, self.eps, self.tiny, self.big, self.huge = TYPES[tname]
        self.rows: list[str] = []
        self.ratio: dict[str, float] = {}
        self.k_norm: dict[str, int] = {}
        self.x_dropped = 0

    def add(self, fields: list[str]) -> None:
        """Add one row."""
        self.rows.append("\t".join(fields))


def to_np(v: Cx, dtype: type) -> mi.Cpx:
    """Return the input as numpy arrays of the type (im zeros for a real input)."""
    re = np.array(v[0], dtype=dtype)
    im = np.zeros(len(v[0]), dtype=dtype) if v[1] is None else np.array(v[1], dtype=dtype)
    return re, im


def expected_values(vals: list[tuple[float, float]], *, is_complex: bool) -> list[float]:
    """Return the flat list of expected values (re, or re and im interleaved)."""
    if is_complex:
        return [c for pair in vals for c in pair]
    return [v[0] for v in vals]


def round_pair(p: fo.Pair, w: Out) -> tuple[float, float]:
    """Return an exact sample rounded to f64, or to +-inf when it overflows the type."""

    def one(f: Fraction) -> float:
        try:
            v = float(f)
        except OverflowError:
            return math.inf if f > 0 else -math.inf
        return float(w.dtype(v)) if math.isinf(w.dtype(v)) else v

    return one(p[0]), one(p[1])


def check_o_s(o: list[mpmath.mpc], s: list[fo.Pair], scale: list[float], what: str) -> None:
    """Stop when route O and route S differ by more than 1e-45 of the scale."""
    for a, b, c in zip(o, s, scale, strict=True):
        bm = mpmath.mpc(
            mpmath.mpf(b[0].numerator) / b[0].denominator,
            mpmath.mpf(b[1].numerator) / b[1].denominator,
        )
        d = abs(a - bm)
        if d > mpmath.mpf("1e-45") * mpmath.mpf(c) + mpmath.mpf("1e-320"):
            msg = f"{what}: route O and route S differ by {d}"
            raise SystemExit(msg)


def err_ratio_elem(y: mi.Cpx, o: list[tuple[float, float]], scale: list[float], w: Out) -> float:
    """Return max |y - o| / (eps scale + tiny) over the finite expected values."""
    worst = 0.0
    for i, (orr, oi) in enumerate(o):
        if not (math.isfinite(orr) and math.isfinite(oi)):
            continue
        e = math.hypot(float(y[0][i]) - orr, float(y[1][i]) - oi)
        worst = max(worst, e / (w.eps * scale[i] + w.tiny))
    return worst


def err_ratio_norm(y: mi.Cpx, o: list[tuple[float, float]], scale: float, w: Out) -> float:
    """Return ||y - o||_2 / (eps scale + tiny)."""
    diffs = [float(y[0][i]) - orr for i, (orr, _) in enumerate(o)]
    diffs += [float(y[1][i]) - oi for i, (_, oi) in enumerate(o)]
    return math.hypot(*diffs) / (w.eps * scale + w.tiny)


def norm2(v: Cx) -> float:
    """Return the 2-norm of an input."""
    return math.hypot(*flat(v))


def norm_scale(c: Case, n: int) -> float:
    """Return the scale of the FFT norm bound: max(1, log2 n) ||x||_2 ||k||_2."""
    return max(1, n.bit_length() - 1) * norm2(c.x) * norm2(c.k)


def x_elem(xr: mi.Cpx, o: list[tuple[float, float]], scale: list[float], k: int, w: Out) -> bool:
    """Return True when route X agrees with route O within X_KEEP bounds of each element."""
    for i, (orr, oi) in enumerate(o):
        a, b = float(xr[0][i]), float(xr[1][i])
        if not (math.isfinite(orr) and math.isfinite(oi)):
            same = (math.isnan(orr) and math.isnan(a)) or orr == a
            if not same:
                return False
            continue
        if math.hypot(a - orr, b - oi) > X_KEEP * k * (w.eps * scale[i] + w.tiny):
            return False
    return True


def x_norm(xr: mi.Cpx, o: list[tuple[float, float]], scale: float, k: int, w: Out) -> bool:
    """Return True when route X agrees with route O within X_KEEP times the norm bound."""
    if not all(math.isfinite(v) for pair in o for v in pair):
        return all(math.isnan(float(v)) for v in xr[0])
    return err_ratio_norm(xr, o, scale, w) <= X_KEEP * k


def x_list(xr: mi.Cpx | None, *, is_complex: bool) -> list[float]:
    """Return the route X values as a flat list."""
    if xr is None:
        return []
    if is_complex:
        return [float(c) for pair in zip(xr[0], xr[1], strict=True) for c in pair]
    return [float(c) for c in xr[0]]


def cx_np(v: np.ndarray, dtype: type) -> mi.Cpx:
    """Return a numpy result as separate real and imaginary arrays of the type."""
    v = np.asarray(v)
    return np.real(v).astype(dtype), np.imag(v).astype(dtype)


def as_np(v: Cx, dtype: type) -> np.ndarray:
    """Return the input as a numpy array of the type (complex type for a complex input)."""
    if v[1] is None:
        return np.array(v[0], dtype=dtype)
    c = np.complex64 if dtype is np.float32 else np.complex128
    return np.array([complex(a, b) for a, b in zip(v[0], v[1], strict=True)], dtype=c)


# ---------------------------------------------------------------------------------------------
# Direct sums: gather lists of (kernel value, signal value) per output, in the stated order
# ---------------------------------------------------------------------------------------------

Pf = tuple[float, float]


def pairs(v: Cx) -> list[Pf]:
    """Return the samples of an input as float pairs."""
    return [(a, 0.0) for a in v[0]] if v[1] is None else list(zip(v[0], v[1], strict=True))


def gather(how: str, x: list[Pf], k: list[Pf]) -> list[list[tuple[Pf, Pf]]]:
    """Return the term lists (kernel value, signal value), j ascending, of each output.

    how: `linear` (full output), `circular` (k[j] x[(t - j) mod n]) or `circular-corr`
    (conj(k[j]) x[(t + j) mod n]).
    """
    nx, nk = len(x), len(k)
    if how == "linear":
        return [
            [(k[j], x[t - j]) for j in range(max(0, t - nx + 1), min(t, nk - 1) + 1)]
            for t in range(nx + nk - 1)
        ]
    if how == "circular":
        return [[(k[j], x[(t - j) % nx]) for j in range(nk)] for t in range(nx)]
    return [[((k[j][0], -k[j][1]), x[(t + j) % nx]) for j in range(nk)] for t in range(nx)]


def sum_mp(terms_: list[tuple[Pf, Pf]]) -> mpmath.mpc:
    """Route O: one direct sum in mpmath at 50 digits."""
    with mpmath.workdps(fo.DIGITS):
        return mpmath.fsum(mpmath.mpc(*a) * mpmath.mpc(*b) for a, b in terms_)


def sum_scale(terms_: list[tuple[Pf, Pf]]) -> float:
    """Return sum |k_j| |x_i| of one output (the scale of the direct bound)."""
    with mpmath.workdps(60):
        return float(mpmath.fsum(abs(mpmath.mpc(*a)) * abs(mpmath.mpc(*b)) for a, b in terms_))


def sum_mirror(terms_: list[tuple[Pf, Pf]], dtype: type) -> Pf:
    """Return the sequential sum in the type (the float mirror of the direct method)."""
    ar, ai = dtype(0), dtype(0)
    with np.errstate(all="ignore"):
        for (kr, ki), (xr, xi) in terms_:
            a, b, c, d = dtype(kr), dtype(ki), dtype(xr), dtype(xi)
            ar = ar + (a * c - b * d)
            ai = ai + (a * d + b * c)
    return float(ar), float(ai)


def nonfinite_of(terms_: list[tuple[Pf, Pf]]) -> float | None:
    """Return the IEEE class (nan, +-inf) of a real direct sum with a non-finite term, or None."""
    with np.errstate(all="ignore"):
        prods = [
            a[0] * b[0] if not (math.isfinite(a[0]) and math.isfinite(b[0])) else 0.0
            for a, b in terms_
        ]
    return fo.nonfinite_class(prods)


def exact_s(how: str, x: list[Pf], k: list[Pf]) -> list[fo.Pair]:
    """Route S: the scatter form of the sums in exact Fraction arithmetic."""
    xs = [(Fraction(a), Fraction(b)) for a, b in x]
    ks = [(Fraction(a), Fraction(b)) for a, b in k]
    if how == "linear":
        return fo.full_exact(xs, ks)
    if how == "circular":
        return fo.circular_exact(xs, ks)
    return fo.circular_exact(xs, fo.circular_correlation_kernel(ks, len(xs)))


def zero_nonfinite(v: list[Pf]) -> list[Pf]:
    """Return the samples with each non-finite value set to 0 (for the finite outputs)."""
    return [(a if math.isfinite(a) else 0.0, b if math.isfinite(b) else 0.0) for a, b in v]


# ---------------------------------------------------------------------------------------------
# Float rows
# ---------------------------------------------------------------------------------------------

LINEAR = {
    "convolve": ("direct", False),
    "correlate": ("direct", True),
    "fftconvolve": ("fft", False),
    "fftcorrelate": ("fft", True),
    "oaconvolve": ("oa", False),
    "oacorrelate": ("oa", True),
    "convolve_auto": ("auto", False),
    "correlate_auto": ("auto", True),
}
BIG_CASES = {"gauss-gauss", "exp-gauss"}
BIG_FUNCTIONS = {"convolve", "fftconvolve", "convolve_auto"}


def x_linear(fn: str, c: Case, mode: str, dtype: type) -> np.ndarray | None:
    """Route X: scipy.signal in the type; None when scipy refuses the input."""
    xa, ka = as_np(c.x, dtype), as_np(c.k, dtype)
    calls = {
        "convolve": lambda: signal.convolve(xa, ka, mode=mode, method="direct"),
        "correlate": lambda: signal.correlate(xa, ka, mode=mode, method="direct"),
        "fftconvolve": lambda: signal.fftconvolve(xa, ka, mode=mode),
        "fftcorrelate": lambda: signal.correlate(xa, ka, mode=mode, method="fft"),
        "oaconvolve": lambda: signal.oaconvolve(xa, ka, mode=mode),
        "oacorrelate": lambda: signal.oaconvolve(xa, np.conj(ka[::-1]), mode=mode),
        "convolve_auto": lambda: signal.convolve(xa, ka, mode=mode, method="auto"),
        "correlate_auto": lambda: signal.correlate(xa, ka, mode=mode, method="auto"),
    }
    try:
        with np.errstate(all="ignore"):
            return np.asarray(calls[fn]())
    except ValueError:
        return None


class Pending:
    """A float row before the tolerance factor of its family is known."""

    def __init__(self, fields: list[str], c: Case | None = None) -> None:
        """Store the fields up to `error`; an error row has no value part."""
        self.fields = fields
        self.is_complex = c.is_complex if c is not None else False
        self.tol = "-"
        self.k = 0
        self.fam = ""
        self.o: list[tuple[float, float]] = []
        self.sc: list[float] | float = 0.0
        self.xr: np.ndarray | None = None

    def value(
        self, tol: str, fam: str, o: list[tuple[float, float]], sc: list[float] | float
    ) -> None:
        """Set the value part: the bound kind, the family of the factor, values and scale."""
        self.tol, self.fam, self.o, self.sc = tol, fam, o, sc

    def text(self, w: Out) -> str:
        """Return the finished row; route X is kept where it agrees with route O."""
        if self.tol == "-":
            return "\t".join([*self.fields, "-", "-", "-", "-"])
        k = self.k if self.tol == "elem" else w.k_norm[self.fam]
        o = lst(expected_values(self.o, is_complex=self.is_complex))
        sc = lst(self.sc) if isinstance(self.sc, list) else fmt(self.sc)
        xr = "-"
        if self.xr is not None and len(self.xr) == len(self.o):
            xa = cx_np(self.xr, w.dtype)
            ok = (
                x_elem(xa, self.o, self.sc, k, w)
                if isinstance(self.sc, list)
                else x_norm(xa, self.o, self.sc, k, w)
            )
            if ok:
                xr = lst(x_list(xa, is_complex=self.is_complex))
            else:
                w.x_dropped += 1
        return "\t".join([*self.fields, o, f"{self.tol}:{k}", sc, xr])


def error_row(fn: str, c: Case, args: tuple[str, str], out: int, err: str) -> Pending:
    """Return a row that must give the error err."""
    kind = "c" if c.is_complex else "r"
    mode, param = args
    f = [fn, c.name, kind, mode, param, lst(flat(c.x)), lst(flat(c.k)), str(out), err]
    return Pending(f)


def method_of(fn: str, c: Case) -> str:
    """Return the method of a linear function for a case (the cost rule for auto)."""
    method = LINEAR[fn][0]
    if method != "auto":
        return method
    return fo.choose(len(c.x[0]), len(c.k[0]), is_complex=c.is_complex, finite=c.finite())


def direct_values(
    c: Case, kk: list[Pf], how: str, w: Out
) -> tuple[list[tuple[float, float]], list[float], float]:
    """Return the expected values, the elementwise scales and the mirror ratio of a direct sum."""
    x = pairs(c.x)
    if not c.finite():
        tl = gather(how, x, kk)
        zl = gather(how, zero_nonfinite(x), zero_nonfinite(kk))
        cls = [nonfinite_of(t) for t in tl]
        ex = exact_s(how, zero_nonfinite(x), zero_nonfinite(kk))
        o = [(v, 0.0) if v is not None else round_pair(e, w) for v, e in zip(cls, ex, strict=True)]
        sc = [math.nan if v is not None else sum_scale(t) for v, t in zip(cls, zl, strict=True)]
        return o, sc, 0.0
    tl = gather(how, x, kk)
    ex = exact_s(how, x, kk)
    sc = [sum_scale(t) for t in tl]
    check_o_s([sum_mp(t) for t in tl], ex, sc, f"{how} {c.name}")
    o = [round_pair(e, w) for e in ex]
    y = [sum_mirror(t, w.dtype) for t in tl]
    ya = (np.array([v[0] for v in y]), np.array([v[1] for v in y]))
    return o, sc, err_ratio_elem(ya, o, sc, w)


def direct_k(fn: str, c: Case, n_terms: int, ratio: float) -> int:
    """Return the elementwise factor 2 (terms + 2) rounded up to a power of two."""
    kf = pow2_at_least(2 * (n_terms + 2))
    if ratio > kf:
        msg = f"{fn} {c.name}: mirror error {ratio} above k {kf}"
        raise SystemExit(msg)
    return kf


def check_large(c: Case, kk: list[Pf], ex: list[fo.Pair]) -> None:
    """Route O of a large case (real values on the grid 2^-11): exact int64 sums of numpy."""
    xi = np.array([round(a * 2**11) for a in c.x[0]], dtype=np.int64)
    ki = np.array([round(a * 2**11) for a, _ in kk], dtype=np.int64)
    oi = np.convolve(xi, ki)
    if any(Fraction(int(a), 2**22) != e[0] for a, e in zip(oi, ex, strict=True)):
        msg = f"{c.name}: route O (int64 sums) and route S differ"
        raise SystemExit(msg)


def large_cases(rng: random.Random) -> list[Case]:
    """Return the large cases where the cost rule picks overlap-add or one FFT (grid 2^-11)."""
    return [
        Case("large-n1500-k100", (rnd(rng, 1500), None), (rnd(rng, 100), None)),
        Case("large-n1024-k256", (rnd(rng, 1024), None), (rnd(rng, 256), None)),
    ]


LARGE_FUNCTIONS = {"fftconvolve", "oaconvolve", "convolve_auto", "correlate_auto"}


def linear_row(w: Out, fn: str, c: Case, mode: str) -> Pending:
    """Return the row of a linear convolution or correlation function."""
    nx, nk = len(c.x[0]), len(c.k[0])
    err = fo.check_lengths(nx, nk, mode)
    if err is not None:
        return error_row(fn, c, (mode, "-"), max(1, nx + nk - 1), f"InvalidInput:{err}")
    start, n = fo.window(nx, nk, mode)
    kk = pairs(c.k)
    if LINEAR[fn][1]:
        kk = [(a, -b) for a, b in reversed(kk)]
    method = method_of(fn, c)
    kind = "c" if c.is_complex else "r"
    p = Pending([fn, c.name, kind, mode, "-", lst(flat(c.x)), lst(flat(c.k)), str(n), "-"], c)
    fam = {"fft": "fftconvolve", "oa": "oaconvolve"}.get(method, "")
    if method == "direct":
        o, sc, ratio = direct_values(c, kk, "linear", w)
        p.k = direct_k(fn, c, fo.terms(nx, nk), ratio)
        p.value("elem", "", o[start : start + n], sc[start : start + n])
    elif not c.finite():
        p.value("norm", fam, [(math.nan, 0.0)] * n, 0.0)
    else:
        x = pairs(c.x)
        ex = exact_s("linear", x, kk)
        if c.name.startswith("large-"):
            check_large(c, kk, ex)
        else:
            tl = gather("linear", x, kk)
            check_o_s([sum_mp(t) for t in tl], ex, [sum_scale(t) for t in tl], f"{fn} {c.name}")
        o = [round_pair(e, w) for e in ex][start : start + n]
        xs = to_np(c.x, w.dtype)
        ks = to_np(([a for a, _ in kk], [b for _, b in kk]), w.dtype)
        if method == "fft":
            size = fo.fft_len(nx, nk)
            ym = mi.fft_full(xs, ks)
        else:
            size = fo.oa_block_len(nx, nk)
            ym = mi.oa_full(xs, ks, size)
        sc = norm_scale(c, size)
        ya = (ym[0][start : start + n], ym[1][start : start + n])
        w.ratio[fam] = max(w.ratio.get(fam, 0.0), err_ratio_norm(ya, o, sc, w))
        p.value("norm", fam, o, sc)
    p.xr = x_linear(fn, c, mode, w.dtype)
    return p


def circular_row(w: Out, fn: str, c: Case) -> Pending:
    """Return the row of a circular convolution or correlation."""
    nx, nk = len(c.x[0]), len(c.k[0])
    err = "x" if nx == 0 else "k" if nk == 0 or nk > nx else None
    if err is not None:
        return error_row(fn, c, ("-", "-"), max(1, nx), f"InvalidInput:{err}")
    how = "circular" if fn == "circular_convolve" else "circular-corr"
    kind = "c" if c.is_complex else "r"
    p = Pending([fn, c.name, kind, "-", "-", lst(flat(c.x)), lst(flat(c.k)), str(nx), "-"], c)
    o, sc, ratio = direct_values(c, pairs(c.k), how, w)
    p.k = direct_k(fn, c, nk, ratio)
    p.value("elem", "", o, sc)
    xa, ka = as_np(c.x, w.dtype), as_np(c.k, w.dtype)
    kp = np.concatenate([ka, np.zeros(nx - nk, dtype=ka.dtype)])
    with np.errstate(all="ignore"):
        kf = np.fft.fft(kp)
        if how == "circular-corr":
            kf = np.conj(kf)
        y = np.fft.ifft(np.fft.fft(xa) * kf)
    p.xr = y if c.is_complex else np.real(y)
    return p


def stream_row(w: Out, c: Case, block: int) -> Pending:
    """Return the row of the one-shot overlap-save function with a block size."""
    nx, nk = len(c.x[0]), len(c.k[0])
    err = "x" if nx == 0 else "k" if nk == 0 else "block" if block == 0 else None
    if err is not None:
        return error_row(
            "overlap_save", c, ("-", str(block)), max(1, nx + nk - 1), f"InvalidInput:{err}"
        )
    kind = "c" if c.is_complex else "r"
    n = nx + nk - 1
    f = ["overlap_save", c.name, kind, "-", str(block), lst(flat(c.x)), lst(flat(c.k)), str(n), "-"]
    p = Pending(f, c)
    x, kk = pairs(c.x), pairs(c.k)
    ex = exact_s("linear", x, kk)
    tl = gather("linear", x, kk)
    check_o_s([sum_mp(t) for t in tl], ex, [sum_scale(t) for t in tl], f"stream {c.name}")
    o = [round_pair(e, w) for e in ex]
    size = fo.next_pow2(block + nk - 1)
    sc = norm_scale(c, size)
    ym = mi.os_full(to_np(c.x, w.dtype), to_np(c.k, w.dtype), block)
    w.ratio["overlap_save"] = max(w.ratio.get("overlap_save", 0.0), err_ratio_norm(ym, o, sc, w))
    p.value("norm", "overlap_save", o, sc)
    p.xr = np.asarray(signal.convolve(as_np(c.x, w.dtype), as_np(c.k, w.dtype), method="direct"))
    return p


def wiener_row(w: Out, c: Case, snr: float) -> Pending:
    """Return the row of Wiener deconvolution: c.x is the observed y, c.k the kernel."""
    ny, nk = len(c.x[0]), len(c.k[0])
    snr = float(w.dtype(snr))
    err = None
    if ny == 0 or ny & (ny - 1):
        err = "y"
    elif nk == 0 or nk > ny:
        err = "k"
    elif not (math.isfinite(snr) and snr > 0):
        err = "snr"
    if err is not None:
        return error_row("wiener_deconvolve", c, ("-", fmt(snr)), max(1, ny), f"InvalidInput:{err}")
    kind = "c" if c.is_complex else "r"
    f = [
        "wiener_deconvolve",
        c.name,
        kind,
        "-",
        fmt(snr),
        lst(flat(c.x)),
        lst(flat(c.k)),
        str(ny),
        "-",
    ]
    p = Pending(f, c)
    y = [(Fraction(a), Fraction(b)) for a, b in pairs(c.x)]
    k = [(Fraction(a), Fraction(b)) for a, b in pairs(c.k)]
    xm, hmax = fo.wiener_mp(y, k, snr)
    l1 = math.fsum(math.hypot(a, b) for a, b in pairs(c.k))
    sc = max(1, ny.bit_length() - 1) * norm2(c.x) * hmax * (1.0 + hmax * l1)
    res = fo.wiener_residual(y, k, snr, xm)
    xmax = max(abs(v) for v in xm)
    ymax = max(math.hypot(a, b) for a, b in pairs(c.x))
    if res > 1e-40 * (l1 * l1 * xmax + xmax / snr + l1 * ymax) + 1e-300:
        msg = f"wiener {c.name}: route S residual {res}"
        raise SystemExit(msg)
    o = [(float(v.real), float(v.imag) if c.is_complex else 0.0) for v in xm]
    ym = mi.wiener(to_np(c.x, w.dtype), to_np(c.k, w.dtype), snr)
    if not c.is_complex:
        ym = (ym[0], np.zeros(ny, dtype=w.dtype))
    w.ratio["wiener_deconvolve"] = max(
        w.ratio.get("wiener_deconvolve", 0.0), err_ratio_norm(ym, o, sc, w)
    )
    p.value("norm", "wiener_deconvolve", o, sc)
    ya, ka = as_np(c.x, w.dtype), as_np(c.k, w.dtype)
    kf = np.fft.fft(np.concatenate([ka, np.zeros(ny - nk, dtype=ka.dtype)]))
    xr = np.fft.ifft(np.fft.fft(ya) * np.conj(kf) / (np.abs(kf) ** 2 + 1.0 / snr))
    p.xr = xr if c.is_complex else np.real(xr)
    return p


def stream_cases(base: dict[str, Case]) -> list[tuple[Case, int]]:
    """Return the (case, block size) pairs of the overlap-save rows."""
    picks = [
        ("short", 1),
        ("short", 2),
        ("len1", 1),
        ("delta", 5),
        ("zero-kernel", 3),
        ("n31-k7", 1),
        ("n31-k7", 4),
        ("n31-k7", 7),
        ("n31-k7", 16),
        ("n64-k64", 8),
        ("n64-k64", 64),
        ("n65-k17", 13),
        ("k-longer", 3),
        ("long-n200-k7", 32),
        ("complex-n33-k8", 10),
        ("dynamic-range", 4),
    ]
    return [(base[name], b) for name, b in picks]


def wiener_cases(rng: random.Random) -> list[tuple[Case, float]]:
    """Return the (case, snr) pairs of the Wiener rows; case x is the observed y."""
    blur = ([0.25, 0.5, 0.25], None)
    return [
        (Case("n1", ([2.5], None), ([0.5], None)), 100.0),
        (Case("n2", (rnd(rng, 2), None), ([1.0, 0.5], None)), 10.0),
        (Case("n8-blur", (rnd(rng, 8), None), blur), 1.0e6),
        (Case("n16-snr1", (rnd(rng, 16), None), (rnd(rng, 5), None)), 1.0),
        (Case("n16-snr-small", (rnd(rng, 16), None), (rnd(rng, 3), None)), 0.01),
        (Case("n64-snr1e8", (rnd_fine(rng, 64), None), ([1.0, 0.5, 0.25, 0.125], None)), 1.0e8),
        (Case("n64-snr1e3", (rnd_fine(rng, 64), None), (rnd_fine(rng, 9), None)), 1.0e3),
        (
            Case("complex-n32", (rnd(rng, 32), rnd(rng, 32)), (rnd(rng, 6), rnd(rng, 6))),
            100.0,
        ),
        (Case("zero-kernel", (rnd(rng, 8), None), ([0.0, 0.0, 0.0], None)), 1.0),
        (Case("y-not-pow2", (rnd(rng, 12), None), (rnd(rng, 3), None)), 1.0),
        (Case("k-longer", (rnd(rng, 4), None), (rnd(rng, 5), None)), 1.0),
        (Case("snr-zero", (rnd(rng, 4), None), (rnd(rng, 2), None)), 0.0),
        (Case("snr-negative", (rnd(rng, 4), None), (rnd(rng, 2), None)), -1.0),
        (Case("snr-nan", (rnd(rng, 4), None), (rnd(rng, 2), None)), math.nan),
        (Case("snr-inf", (rnd(rng, 4), None), (rnd(rng, 2), None)), math.inf),
        (Case("empty-y", ([], None), ([1.0], None)), 1.0),
        (Case("empty-k", (rnd(rng, 4), None), ([], None)), 1.0),
    ]


CIRCULAR_PICKS = [
    "len1",
    "delta",
    "delta-shift",
    "zero-kernel",
    "short",
    "k-even",
    "n15-k3",
    "n16-k8",
    "n32-k32",
    "n33-k16",
    "complex-n12-k5",
    "complex-n33-k8",
    "dynamic-range",
    "k-longer",
]


class Seeded(random.Random):
    """A seeded generator for reproducible test inputs (not for security)."""


def short_out(row: Pending) -> Pending:
    """Turn a row into the row that gives InvalidInput:out for an output one too short."""
    row.fields[7] = str(int(row.fields[7]) - 1)
    row.tol = "-"
    row.fields[8] = "InvalidInput:out"
    return row


def circular_pending(
    w: Out, by_name: dict[str, Case], nonfinite: list[Case], empties: tuple[Case, Case]
) -> list[Pending]:
    """Return the circular rows of one float file."""
    pend: list[Pending] = []
    for fn in ("circular_convolve", "circular_correlate"):
        pend.extend(circular_row(w, fn, by_name[name]) for name in CIRCULAR_PICKS)
        pend.extend(circular_row(w, fn, c) for c in nonfinite)
        pend.append(circular_row(w, fn, empties[0]))
        pend.append(circular_row(w, fn, empties[1]))
        pend.append(short_out(circular_row(w, fn, by_name["k-even"])))
    return pend


def float_rows(w: Out, date: str) -> list[str]:
    """Build every row of one float file; return the header lines."""
    rng = Seeded(20261201)
    base = base_cases(rng)
    grid = grid_cases(w.big, w.huge)
    rng_w = Seeded(7)
    wiener = wiener_cases(rng_w)

    def cast(c: Case) -> Case:
        return Case(c.name, rounded(c.x, w.dtype), rounded(c.k, w.dtype))

    base = [cast(c) for c in base]
    grid = [cast(c) for c in grid]
    by_name = {c.name: c for c in base + grid}
    nonfinite = [cast(c) for c in NONFINITE]
    large = large_cases(Seeded(11))
    empty_x = Case("empty-x", ([], None), ([1.0, 2.0], None))
    empty_k = Case("empty-k", ([1.0, 2.0], None), ([], None))
    pend: list[Pending] = []
    for fn in LINEAR:
        cases = base + [g for g in grid if g.name != "overflow" or LINEAR[fn][0] == "direct"]
        for c in cases + nonfinite:
            if c.name in BIG_CASES and fn not in BIG_FUNCTIONS:
                continue
            modes = ("full", "same") if c.name in BIG_CASES else fo.MODES
            pend.extend(linear_row(w, fn, c, m) for m in modes)
        if fn in LARGE_FUNCTIONS:
            pend.extend(linear_row(w, fn, c, "full") for c in large)
        pend.append(linear_row(w, fn, empty_x, "full"))
        pend.append(linear_row(w, fn, empty_k, "full"))
        pend.append(short_out(linear_row(w, fn, by_name["k-even"], "same")))
    pend.extend(circular_pending(w, by_name, nonfinite, (empty_x, empty_k)))
    for c, b in stream_cases(by_name):
        pend.append(stream_row(w, c, b))
    for c, b in [(by_name["short"], 0), (empty_x, 2), (empty_k, 2)]:
        pend.append(stream_row(w, c, b))
    pend.append(short_out(stream_row(w, by_name["n31-k7"], 4)))
    for c, snr in wiener:
        pend.append(wiener_row(w, cast(c), snr))
    pend.append(short_out(wiener_row(w, cast(wiener[3][0]), wiener[3][1])))
    for fam in ("fftconvolve", "oaconvolve", "overlap_save", "wiener_deconvolve"):
        w.k_norm[fam] = max(K_NORM_MIN, pow2_at_least(4 * w.ratio.get(fam, 0.0)))
    w.rows = [p.text(w) for p in pend]
    return float_header(w, date)


def versions() -> str:
    """Return the versions of the tools."""
    py = ".".join(str(v) for v in sys.version_info[:3])
    return (
        f"python {py}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}"
    )


def float_header(w: Out, date: str) -> list[str]:
    """Return the header lines of a float file."""
    tn = "float64" if w.tname == "f64" else "float32"
    eps = "2^-52" if w.tname == "f64" else "2^-23"
    ks = ", ".join(f"{f} {k}" for f, k in w.k_norm.items())
    rs = ", ".join(f"{f} {r:.3f}" for f, r in w.ratio.items())
    return [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; {versions()}",
        (
            f"# type: {tn}; kind r (real samples) or c (complex samples, re and im interleaved); "
            "x, k: the inputs as exact values of the type, comma-separated (`empty` for none); "
            "param: the block size (overlap_save) or snr (wiener_deconvolve); out: the length of "
            "the output slice the test passes"
        ),
        (
            "# route O: mpmath at 50 digits of the direct sums (gather form), and for Wiener the "
            "DFT sums at 60 digits; route S: exact Fraction sums (scatter form) agree within 1e-45 "
            "of the scale; for Wiener the normal equation (K* K + 1/snr) x = K* y "
            "holds in the time "
            "domain; o = the exact value rounded to f64 (inf where it overflows the type)"
        ),
        (
            f"# bound elem:K: |y_i - o_i| <= K (eps scale_i + tiny) for each output; eps = {eps}; "
            "tiny = the smallest normal value of the type; scale_i = sum |k_j| |x_i-j| (the terms "
            "of output i); K = 2 (terms + 2) rounded up to a power of two"
        ),
        (
            "# bound norm:K: ||y - o||_2 <= K (eps scale + tiny) over the finite expected values; "
            "scale = max(1, log2 N) ||x||_2 ||k||_2 with N the FFT length of the method (Wiener: "
            "max(1, log2 N) ||y||_2 Hmax (1 + Hmax ||k||_1), Hmax = max |H|); K = the smallest "
            "power of two at least 4 times the largest error of the float mirror "
            "(tools/oracle/mirror.py) over the rows of the family, at least 4"
        ),
        (
            "# non-finite o: nan or +-inf: y_i must be the same class (nan, or the same infinity); "
            "a complex o is nan when one part is not finite, and y_i must have a "
            "part that is not finite"
        ),
        (
            "# route X: xr = scipy.signal (convolve, correlate, fftconvolve, "
            "oaconvolve) or numpy.fft "
            "(circular, wiener) in the type, kept where it agrees with o within 4 bounds; check "
            "|y - xr| <= bound + |xr - o| (elementwise or in norm, as the bound)"
        ),
        "# error: InvalidInput:<argument name>",
        (
            f"# K of the norm families: {ks}; largest mirror ratio: {rs}; route X rows dropped "
            f"(scipy disagrees or refuses): {w.x_dropped}"
        ),
    ]


# ---------------------------------------------------------------------------------------------
# Exact rows: the length helpers and the cost model (64-bit usize)
# ---------------------------------------------------------------------------------------------

MAX = fo.USIZE_MAX
SIZES = [1, 2, 3, 8, 9, 17, 100, 1000, 4096, 65537]
HUGE = [(2**63, 2**63), (MAX, 1), (MAX, 2), (2**62 + 1, 1), (2**40, 2**40), (1, 2**61), (3, 2**62)]
METHODS = {"direct": "direct", "fft": "fft", "overlap_add": "oa"}


class NoValueError(Exception):
    """A length or a count does not fit in usize."""


class InvalidError(Exception):
    """An argument is not valid; args[0] is its name."""


def fits(v: int) -> int:
    """Return v, or raise NoValueError when it does not fit in usize."""
    if v > MAX:
        raise NoValueError
    return v


def r_fft_len(nx: int, nk: int) -> int:
    """Return fft_len with the input rules of the crate."""
    if nx == 0:
        msg = "nx"
        raise InvalidError(msg)
    if nk == 0:
        msg = "nk"
        raise InvalidError(msg)
    return fits(fo.next_pow2(fits(nx + nk - 1)))


def r_oa_block_len(nx: int, nk: int) -> int:
    """Return oa_block_len: min(L, next power of two >= 8 nk); L when 8 nk does not fit."""
    big = r_fft_len(nx, nk)
    n8 = 8 * nk
    if n8 > MAX or fo.next_pow2(n8) > MAX:
        return big
    return min(big, fo.next_pow2(n8))


def r_fft_scratch(nx: int, nk: int) -> int:
    """Return fft_scratch_len."""
    return fits(fo.scratch_of(r_fft_len(nx, nk)))


def r_oa_scratch(nx: int, nk: int) -> int:
    """Return oa_scratch_len."""
    return fits(fo.scratch_of(r_oa_block_len(nx, nk)))


def r_output_len(nx: int, nk: int, mode: str) -> int:
    """Return output_len."""
    if nx == 0:
        msg = "nx"
        raise InvalidError(msg)
    if nk == 0:
        msg = "nk"
        raise InvalidError(msg)
    if mode == "valid" and nk > nx:
        msg = "nk"
        raise InvalidError(msg)
    return fits(fo.window(nx, nk, mode)[1])


def r_stream(nk: int, block: int) -> int:
    """Return stream_scratch_len."""
    if nk == 0:
        msg = "nk"
        raise InvalidError(msg)
    if block == 0:
        msg = "block"
        raise InvalidError(msg)
    return fits(fo.scratch_of(fits(fo.next_pow2(fits(block + nk - 1)))))


def r_wiener(ny: int) -> int:
    """Return wiener_scratch_len."""
    if ny == 0 or ny & (ny - 1):
        msg = "ny"
        raise InvalidError(msg)
    return fits(fo.scratch_of(ny))


def r_cost(method: str, nx: int, nk: int, *, cplx: bool) -> int:
    """Return method_cost: the cost of the model, saturated at usize::MAX."""
    if nx == 0:
        msg = "nx"
        raise InvalidError(msg)
    if nk == 0:
        msg = "nk"
        raise InvalidError(msg)
    if method == "fft":
        r_fft_len(nx, nk)
    if method == "oa":
        r_oa_block_len(nx, nk)
    return min(fo.cost(method, nx, nk, is_complex=cplx), MAX)


def r_choose(nx: int, nk: int, *, cplx: bool, finite: bool) -> str:
    """Return choose_method: methods whose cost has no value are skipped."""
    if nx == 0:
        msg = "nx"
        raise InvalidError(msg)
    if nk == 0:
        msg = "nk"
        raise InvalidError(msg)
    if not finite:
        return "direct"
    best, best_cost = "direct", r_cost("direct", nx, nk, cplx=cplx)
    for name in ("fft", "overlap_add"):
        try:
            c = r_cost(METHODS[name], nx, nk, cplx=cplx)
        except NoValueError:
            continue
        if c < best_cost:
            best, best_cost = name, c
    return best


def exact_row(
    rows: list[str], fn: str, args: list[object], call: Callable[[], object], x: str = "-"
) -> None:
    """Add one exact row; call() gives the value or raises the error."""
    text = ",".join(str(a) for a in args)
    try:
        v = call()
    except NoValueError:
        rows.append(f"{fn}\t{text}\tNoValue\t-\t-")
        return
    except InvalidError as e:
        rows.append(f"{fn}\t{text}\tInvalidInput:{e.args[0]}\t-\t-")
        return
    rows.append(f"{fn}\t{text}\t-\t{v}\t{x}")


def check_exact_s(nx: int, nk: int) -> None:
    """Route S of the exact part on small sizes: loops in place of bit lengths."""
    for mode in fo.MODES:
        if fo.check_lengths(nx, nk, mode) is None and fo.window(nx, nk, mode) != fo.window_loop(
            nx, nk, mode
        ):
            msg = f"window {nx} {nk} {mode}: routes differ"
            raise SystemExit(msg)
    if fo.fft_len(nx, nk) != fo.next_pow2_loop(nx + nk - 1):
        msg = f"fft_len {nx} {nk}: routes differ"
        raise SystemExit(msg)
    for cplx in (False, True):
        for m in ("direct", "fft", "oa"):
            if fo.cost(m, nx, nk, is_complex=cplx) != fo.cost_s(m, nx, nk, is_complex=cplx):
                msg = f"cost {m} {nx} {nk}: routes differ"
                raise SystemExit(msg)


def x_output_len(nx: int, nk: int, mode: str) -> str:
    """Route X of output_len: the length of scipy.signal.convolve on arrays of ones."""
    if nx > 1000 or nk > 1000 or fo.check_lengths(nx, nk, mode) is not None:
        return "-"
    return str(len(signal.convolve(np.ones(nx), np.ones(nk), mode=mode, method="direct")))


def exact_rows() -> list[str]:
    """Return every row of exact.tsv."""
    rows: list[str] = []
    pairs_ = [(a, b) for a in SIZES for b in SIZES]
    for nx, nk in pairs_:
        check_exact_s(nx, nk)
    edge = [(0, 3), (3, 0), (0, 0), *HUGE]
    for nx, nk in pairs_ + edge:
        for mode in fo.MODES:
            x = x_output_len(nx, nk, mode) if nx and nk else "-"
            exact_row(rows, "output_len", [nx, nk, mode], partial(r_output_len, nx, nk, mode), x)
    for nx, nk in pairs_ + edge:
        exact_row(rows, "fft_len", [nx, nk], partial(r_fft_len, nx, nk))
        exact_row(rows, "fft_scratch_len", [nx, nk], partial(r_fft_scratch, nx, nk))
        exact_row(rows, "oa_block_len", [nx, nk], partial(r_oa_block_len, nx, nk))
        exact_row(rows, "oa_scratch_len", [nx, nk], partial(r_oa_scratch, nx, nk))
        exact_row(rows, "stream_scratch_len", [nk, nx], partial(r_stream, nk, nx))
    for ny in [0, 1, 2, 3, 8, 12, 64, 2**40, 2**62, 2**63, MAX]:
        exact_row(rows, "wiener_scratch_len", [ny], partial(r_wiener, ny))
    cost_rows(rows, pairs_ + edge)
    return rows


def cost_rows(rows: list[str], sizes: list[tuple[int, int]]) -> None:
    """Append the method_cost rows, then the choose_method rows, for the size pairs."""
    for nx, nk in sizes:
        for name, m in METHODS.items():
            for cplx in (0, 1):
                exact_row(
                    rows,
                    "method_cost",
                    [name, nx, nk, cplx],
                    partial(r_cost, m, nx, nk, cplx=bool(cplx)),
                )
    for nx, nk in sizes:
        for cplx in (0, 1):
            for fin in (1, 0):
                exact_row(
                    rows,
                    "choose_method",
                    [nx, nk, cplx, fin],
                    partial(r_choose, nx, nk, cplx=bool(cplx), finite=bool(fin)),
                )


def exact_header(date: str) -> list[str]:
    """Return the header lines of exact.tsv."""
    return [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; {versions()}",
        (
            "# exact functions of 64-bit usize: the length helpers and the cost model; args comma-"
            "separated in the order of the signature (mode: full, same, valid; "
            "method: direct, fft, "
            "overlap_add; complex and finite: 0 or 1)"
        ),
        (
            "# route O: Python integers (tools/oracle/formulas.py); route S: the "
            "same values by loops "
            "(doubling, halving, explicit sums over blocks) agree on the sizes up to 65537"
        ),
        (
            "# route X: x = the length of scipy.signal.convolve on arrays of ones "
            "(output_len, sizes "
            "up to 1000); `-` where no independent package gives the value"
        ),
        (
            f"# cost model: direct {fo.COST_DIRECT_REAL} (real) or "
            f"{fo.COST_DIRECT_COMPLEX} (complex) "
            f"per product; FFT {fo.COST_BUTTERFLY} per butterfly, (n/2) log2 n butterflies; "
            f"{fo.COST_POINTWISE} per pointwise product; saturated at usize::MAX"
        ),
        "# error: NoValue (a length does not fit in usize) or InvalidInput:<argument name>",
    ]


def analytic_checks(date: str) -> str:
    """Check the analytic pairs on the f64 grids; return a header line with the measured fit."""
    del date
    w = Out("f64")
    grid = {c.name: c for c in grid_cases(w.big, w.huge)}
    dx = 0.05
    gg = grid["gauss-gauss"]
    full = fo.full_exact(
        [(Fraction(a), Fraction(0)) for a in gg.x[0]], [(Fraction(b), Fraction(0)) for b in gg.k[0]]
    )
    g = [float(fo.gauss(mpmath.mpf(-6.0 + i * dx), mpmath.mpf("0.5"))) for i in range(len(full))]
    e1 = max(abs(float(v[0]) - a) for v, a in zip(full, g, strict=True)) / max(g)
    eg = grid["exp-gauss"]
    full = fo.full_exact(
        [(Fraction(a), Fraction(0)) for a in eg.x[0]], [(Fraction(b), Fraction(0)) for b in eg.k[0]]
    )
    t0 = -1.2
    a2 = [
        float(fo.ex_gauss(mpmath.mpf(t0 + i * dx), mpmath.mpf("0.5"), mpmath.mpf("0.2")))
        for i in range(len(full))
    ]
    e2 = max(abs(float(v[0]) - a) for v, a in zip(full, a2, strict=True)) / max(a2)
    mass = math.fsum(float(v[0]) for v in full) * dx
    if e1 > 1e-9 or e2 > 1e-2 or abs(mass - 1.0) > 1e-3:
        msg = f"analytic pairs: gauss {e1}, ex-gauss {e2}, mass {mass}"
        raise SystemExit(msg)
    return (
        f"# analytic pairs (f64 grids, dx = 0.05): gauss(0.3) * gauss(0.4) dx = gauss(0.5) within "
        f"{e1:.1e} of the peak (limit 1e-9); exp(0.5) * gauss(0.2) dx = "
        f"ex-Gaussian within {e2:.1e} "
        f"of the peak (limit 1e-2, trapezoid weight 1/2 at t = 0); dx sum = {mass:.6f} (limit 1e-3)"
    )


def write(path: pathlib.Path, header: list[str], columns: str, rows: list[str]) -> None:
    """Write one fixture file."""
    path.write_text("\n".join([*header, columns, *rows]) + "\n", encoding="utf-8")


def main() -> int:
    """Generate every fixture file and the MANIFEST."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    FIX.mkdir(parents=True, exist_ok=True)
    pair_line = analytic_checks(date)
    files = {}
    for tname, name in [("f64", "values.tsv"), ("f32", "values_f32.tsv")]:
        w = Out(tname)
        header = float_rows(w, date)
        if tname == "f64":
            header.append(pair_line)
        write(FIX / name, header, COLUMNS, w.rows)
        files[name] = len(w.rows)
    rows = exact_rows()
    write(FIX / "exact.tsv", exact_header(date), "function\targs\terror\tvalue\tx", rows)
    files["exact.tsv"] = len(rows)
    lines = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    for name, n in files.items():
        digest = hashlib.sha256((FIX / name).read_bytes()).hexdigest()
        lines.append(f"{digest} {n} tests/fixtures/{name}")
    for src in ("formulas.py", "mirror.py", "gen_fixtures.py"):
        digest = hashlib.sha256((ROOT / "tools" / "oracle" / src).read_bytes()).hexdigest()
        lines.append(f"{digest} 0 tools/oracle/{src}")
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")
    for name, n in files.items():
        print(f"{name}: {n} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())

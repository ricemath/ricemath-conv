"""Fresh oracle points for SVERIF-2 (route O: mpmath at 60 digits; route X: scipy).

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] [--out FILE]

Also writes complex rows (function name prefixed complex_, values as re,im pairs).
Covers the real functions convolve, correlate, fftconvolve, fftcorrelate, oaconvolve,
oacorrelate (modes full, same, valid) and circular_convolve, circular_correlate. Inputs are
drawn from a fixed seed, are exact in f32 (so one row serves f32 and f64), and a row whose
(function, mode, x, k) equals a row of tests/fixtures/ is dropped. No reference value is typed
by hand: every output comes from mpmath or the upstream package.
"""

import argparse
import contextlib
import datetime as dt
import importlib
import itertools
import random
import sys
import types
from pathlib import Path

import mpmath

ROOT = Path(__file__).resolve().parent.parent.parent


def parse() -> argparse.Namespace:
    """Read the command line."""
    p = argparse.ArgumentParser()
    p.add_argument("--upstream-src", default=None)
    p.add_argument(
        "--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv")
    )
    return p.parse_args()


def exact32(v: float) -> float:
    """Round to the nearest value with 12 significant bits: exact in f32 and f64."""
    if v == 0:
        return 0.0
    m, e = mpmath.frexp(mpmath.mpf(v))
    return float(mpmath.ldexp(mpmath.mpf(round(m * 4096)), int(e) - 12))


def fmt(v: float) -> str:
    """Shortest round-trip text of a float."""
    return repr(v)


def fixture_keys() -> set:
    """Real-valued rows of the committed fixtures, as (function, mode, x, k)."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        with (ROOT / "tests/fixtures" / name).open() as f:
            for line in f:
                if line.startswith(("#", "function")):
                    continue
                c = line.rstrip("\n").split("\t")
                if len(c) < 7 or c[2] != "r":
                    continue
                with contextlib.suppress(ValueError):
                    keys.add(
                        (
                            c[0],
                            c[3],
                            tuple(float(a) for a in c[5].split(",") if a != "empty"),
                            tuple(float(a) for a in c[6].split(",") if a != "empty"),
                        )
                    )
    return keys


def window(nx: int, nk: int, mode: str) -> tuple:
    """Start and length of the output window of a mode."""
    if mode == "full":
        return 0, nx + nk - 1
    if mode == "same":
        return (nk - 1) // 2, nx
    return nk - 1, nx - nk + 1


def oracle(fn: str, mode: str, x: list, k: list, mp: types.ModuleType) -> list:
    """Exact output at 60 digits."""
    n = len(x)
    if fn.startswith("circular"):
        out = []
        for m in range(n):
            s = mp.mpf(0)
            for j in range(len(k)):
                if fn == "circular_convolve":
                    s += mp.mpf(x[(m - j) % n]) * mp.mpf(k[j])
                else:
                    s += mp.mpf(x[(m + j) % n]) * mp.mpf(k[j])
            out.append(s)
        return out
    kk = k.copy() if fn.endswith("convolve") else list(reversed(k))
    full = [mp.mpf(0)] * (len(x) + len(kk) - 1)
    for i, a in enumerate(x):
        for j, b in enumerate(kk):
            full[i + j] += mp.mpf(a) * mp.mpf(b)
    s, ln = window(len(x), len(k), mode)
    return full[s : s + ln]


def oracle_complex(fn: str, mode: str, x: list, k: list, mp: types.ModuleType) -> list:
    """Exact complex output at 60 digits; x and k are lists of (re, im); result is re, im pairs."""
    cx = list(itertools.starmap(mp.mpc, x))
    ck = list(itertools.starmap(mp.mpc, k))
    kk = ck if fn.endswith("convolve") else [v.conjugate() for v in reversed(ck)]
    full = [mp.mpc(0)] * (len(cx) + len(kk) - 1)
    for i, a in enumerate(cx):
        for j, b in enumerate(kk):
            full[i + j] += a * b
    s, ln = window(len(x), len(k), mode)
    res = []
    for v in full[s : s + ln]:
        res.extend((v.real, v.imag))
    return res


def flat(v: list) -> list:
    """Interleave (re, im) pairs."""
    return list(itertools.chain.from_iterable(v))


def draw_complex(rnd: random.Random) -> list:
    """Complex rows for the six functions; function name is prefixed with complex_."""
    lens = [(1, 1), (2, 3), (5, 5), (7, 4), (31, 9), (32, 33), (64, 3)]
    fns = [
        "convolve",
        "correlate",
        "fftconvolve",
        "fftcorrelate",
        "oaconvolve",
        "oacorrelate",
    ]
    out = []
    for fn in fns:
        for mode in ("full", "same", "valid"):
            picks = [p for p in lens if mode != "valid" or p[1] <= p[0]]
            for nx, nk in rnd.sample(picks, 3):
                x = [
                    (exact32(rnd.uniform(-1, 1)), exact32(rnd.uniform(-1, 1)))
                    for _ in range(nx)
                ]
                k = [
                    (exact32(rnd.uniform(-1, 1)), exact32(rnd.uniform(-1, 1)))
                    for _ in range(nk)
                ]
                o = oracle_complex(fn, mode, x, k, mpmath)
                out.append((f"complex_{fn}", mode, flat(x), flat(k), o, None))
    return out


def wiener_oracle(y: list, k: list, snr: float, mp: types.ModuleType) -> list:
    """Wiener estimate by direct DFT sums at 60 digits: X = Y conj(K) / (|K|^2 + 1/snr)."""
    n = len(y)
    kp = [*k, *([0.0] * (n - len(k)))]

    def dft(v: list, sign: int) -> list:
        return [
            sum(
                mp.mpf(v[t]) * mp.expjpi(sign * mp.mpf(2) * f * t / n) for t in range(n)
            )
            for f in range(n)
        ]

    yf, kf = dft(y, -1), dft(kp, -1)
    lam = 1 / mp.mpf(snr)
    xf = [yf[f] * mp.conj(kf[f]) / (abs(kf[f]) ** 2 + lam) for f in range(n)]
    out = []
    for t in range(n):
        s = sum(xf[f] * mp.expjpi(mp.mpf(2) * f * t / n) for f in range(n)) / n
        out.append(s.real)
    return out


def draw_wiener(rnd: random.Random) -> list:
    """Rows wiener_deconvolve: the mode column holds snr; x is y; o is the oracle."""
    out = []
    for n, nk, snr in (
        (1, 1, 4.0),
        (2, 2, 0.5),
        (8, 3, 100.0),
        (16, 5, 1000.0),
        (32, 32, 8.0),
    ):
        y = [exact32(rnd.uniform(-1, 1)) for _ in range(n)]
        k = [exact32(rnd.uniform(-1, 1)) for _ in range(nk)]
        out.append(
            (
                "wiener_deconvolve",
                repr(snr),
                y,
                k,
                wiener_oracle(y, k, snr, mpmath),
                None,
            )
        )
    return out


def upstream(fn: str, mode: str, x: list, k: list, libs: tuple) -> list | None:
    """Value of the upstream package, or None."""
    np, sig = libs
    if sig is None or fn.startswith("circular"):
        if sig is not None:
            a = np.fft.ifft(
                np.fft.fft(x)
                * (
                    np.fft.fft(k, len(x))
                    if fn == "circular_convolve"
                    else np.conj(np.fft.fft(k, len(x)))
                )
            ).real
            return list(a)
        return None
    table = {
        "convolve": sig.convolve,
        "correlate": sig.correlate,
        "fftconvolve": sig.fftconvolve,
        "oaconvolve": sig.oaconvolve,
    }
    f = table.get(fn)
    xs, ks = np.array(x), np.array(k)
    try:
        if fn == "fftcorrelate":
            return list(sig.fftconvolve(xs, ks[::-1], mode=mode))
        if fn == "oacorrelate":
            return list(sig.oaconvolve(xs, ks[::-1], mode=mode))
        return list(f(xs, ks, mode=mode)) if f else None
    except (ValueError, TypeError):
        return None


def main() -> None:
    """Draw the points and write the file."""
    a = parse()
    if a.upstream_src:
        sys.path.insert(0, a.upstream_src)
    try:
        np = importlib.import_module("numpy")
        scipy = importlib.import_module("scipy")
        sig = importlib.import_module("scipy.signal")
        up_ver = scipy.__version__
    except ImportError:
        np = sig = None
        up_ver = "none"
    with mpmath.workdps(60):
        out = draw(np, sig)
    write(a.out, out, up_ver)
    with mpmath.workdps(60):
        fam = draw_families()
    write_families(str(Path(a.out).with_name("fresh_families.tsv")), fam)


def draw_rows(rnd: random.Random) -> list:
    """Choose the function, mode and lengths of each row."""
    lens = [
        (1, 1),
        (2, 3),
        (3, 2),
        (5, 5),
        (7, 4),
        (31, 9),
        (32, 32),
        (33, 17),
        (64, 3),
        (65, 64),
        (127, 31),
        (128, 129),
        (257, 33),
    ]
    fns = [
        "convolve",
        "correlate",
        "fftconvolve",
        "fftcorrelate",
        "oaconvolve",
        "oacorrelate",
    ]
    rows = []
    for fn in fns:
        for mode in ("full", "same", "valid"):
            picks = [p for p in lens if mode != "valid" or p[1] <= p[0]]
            for nx, nk in rnd.sample(picks, min(5, len(picks))):
                rows.append((fn, mode, nx, nk))
    for n, nk in ((1, 1), (6, 6), (7, 3), (16, 16), (17, 5), (33, 33)):
        rows.extend(
            (("circular_convolve", "-", n, nk), ("circular_correlate", "-", n, nk))
        )
    return rows


def draw(np: object, sig: object) -> list:
    """Draw the inputs and compute the reference values."""
    rnd = importlib.import_module("random").Random(20261226)
    fixed = fixture_keys()
    rows = draw_rows(rnd)
    out = []
    for fn, mode, nx, nk in rows:
        scale = 10 ** rnd.choice([-3, 0, 0, 2])
        x = [exact32(rnd.uniform(-1, 1) * scale) for _ in range(nx)]
        k = [exact32(rnd.uniform(-1, 1)) for _ in range(nk)]
        if (fn, mode if mode != "-" else "-", tuple(x), tuple(k)) in fixed:
            continue
        o = oracle(fn, mode, x, k, mpmath)
        u = upstream(fn, mode, x, k, (np, sig))
        if u is not None and len(u) != len(o):
            u = None
        out.append((fn, mode, x, k, o, u))
    out.extend(draw_complex(importlib.import_module("random").Random(20261227)))
    out.extend(draw_wiener(importlib.import_module("random").Random(20261228)))
    return out


def write(path: str, out: list, up_ver: str) -> None:
    """Write the tsv file."""
    date = dt.datetime.now(tz=dt.UTC).date().isoformat()
    head = (
        f"# generator: tools/sverif/fresh_points.py {date} mpmath {mpmath.__version__}"
    )
    cols = (
        "# columns: function, mode, x, k (exact in f32 and f64), "
        "o (oracle, 17 significant digits), u (scipy or numpy.fft value, or -)\n"
    )
    with Path(path).open("w") as f:
        f.write(f"{head} upstream {up_ver}\n")
        f.write(cols)
        f.write("function\tmode\tx\tk\to\tu\n")
        for fn, mode, x, k, o, u in out:
            ov = ",".join(
                str(mpmath.nstr(v, 17, min_fixed=-1000, max_fixed=1000)) for v in o
            )
            uv = "-" if u is None else ",".join(repr(float(v)) for v in u)
            xs = ",".join(fmt(v) for v in x)
            ks = ",".join(fmt(v) for v in k)
            f.write(f"{fn}\t{mode}\t{xs}\t{ks}\t{ov}\t{uv}\n")
    print(f"wrote {len(out)} rows, upstream {up_ver}")


def _exact_rows(rnd: random.Random) -> list:
    """Integer convolution rows."""
    rows = []
    for nx, nk in ((3, 2), (7, 4), (12, 5), (9, 9), (20, 3)):
        x = [rnd.randint(-(10**9), 10**9) for _ in range(nx)]
        k = [rnd.randint(-(10**9), 10**9) for _ in range(nk)]
        full = [0] * (nx + nk - 1)
        for i, a in enumerate(x):
            for j, b in enumerate(k):
                full[i + j] += a * b
        rows.append(("exact", x, k, [], [], full, []))
    return rows


def _conv_u_row(rnd: random.Random, fn: str, nx: int, nk: int) -> tuple:
    """One convolve_u or correlate_u row."""
    mp = mpmath
    x = [exact32(rnd.uniform(-2, 2)) for _ in range(nx)]
    k = [exact32(rnd.uniform(-1, 1)) for _ in range(nk)]
    sx = [exact32(rnd.uniform(0.01, 0.5)) for _ in range(nx)]
    sk = [exact32(rnd.uniform(0.01, 0.5)) for _ in range(nk)]
    conv = "convolve" in fn
    kk = k if conv else list(reversed(k))
    ks = sk if conv else list(reversed(sk))
    val = [mp.mpf(0)] * (nx + nk - 1)
    var = [mp.mpf(0)] * (nx + nk - 1)
    for i in range(nx):
        for j in range(nk):
            val[i + j] += mp.mpf(x[i]) * kk[j]
            var[i + j] += (
                (mp.mpf(sx[i]) * kk[j]) ** 2
                + (mp.mpf(x[i]) * ks[j]) ** 2
                + (mp.mpf(sx[i]) * ks[j]) ** 2
            )
    return (fn, x, k, sx, sk, val, [mp.sqrt(v) for v in var])


def _circ_u_row(rnd: random.Random, fn: str, n: int, nk: int) -> tuple:
    """One circular_convolve_u or circular_correlate_u row (kernel no longer than the signal)."""
    mp = mpmath
    x = [exact32(rnd.uniform(-2, 2)) for _ in range(n)]
    k = [exact32(rnd.uniform(-1, 1)) for _ in range(nk)]
    sx = [exact32(rnd.uniform(0.01, 0.5)) for _ in range(n)]
    sk = [exact32(rnd.uniform(0.01, 0.5)) for _ in range(nk)]
    val = [mp.mpf(0)] * n
    var = [mp.mpf(0)] * n
    for m in range(n):
        for j in range(nk):
            i = (m - j) % n if fn == "circular_convolve_u" else (m + j) % n
            val[m] += mp.mpf(x[i]) * k[j]
            var[m] += (
                (mp.mpf(sx[i]) * k[j]) ** 2
                + (mp.mpf(x[i]) * sk[j]) ** 2
                + (mp.mpf(sx[i]) * sk[j]) ** 2
            )
    return (fn, x, k, sx, sk, val, [mp.sqrt(v) for v in var])


def _peak_rows(rnd: random.Random, n: int) -> list:
    """peak_area and peak_area_u rows for n points."""
    mp = mpmath
    xs = [0.0]
    for _ in range(n - 1):
        xs.append(xs[-1] + exact32(rnd.uniform(0.1, 1.5)))
    y = [exact32(rnd.uniform(-2, 2)) for _ in range(n)]
    sy = [exact32(rnd.uniform(0.01, 0.5)) for _ in range(n)]
    w = [mp.mpf(0)] * n
    for i in range(n - 1):
        h = (mp.mpf(xs[i + 1]) - xs[i]) / 2
        w[i] += h
        w[i + 1] += h
    area = sum(w[i] * y[i] for i in range(n))
    sd = mp.sqrt(sum((w[i] * sy[i]) ** 2 for i in range(n)))
    return [
        ("peak_area", xs, y, [], [], [area], []),
        ("peak_area_u", xs, y, sy, [], [area], [sd]),
    ]


def _circ2d_row(rnd: random.Random, rows: int, cols: int, kr: int, kc: int) -> tuple:
    """One circular_convolve_2d row; sx holds [rows, k_rows], k is the row-major kernel."""
    mp = mpmath
    x = [exact32(rnd.uniform(-2, 2)) for _ in range(rows * cols)]
    k = [exact32(rnd.uniform(-1, 1)) for _ in range(kr * kc)]
    val = [mp.mpf(0)] * (rows * cols)
    for r in range(rows):
        for c in range(cols):
            for i in range(kr):
                for j in range(kc):
                    src = ((r - i) % rows) * cols + (c - j) % cols
                    val[r * cols + c] += mp.mpf(x[src]) * k[i * kc + j]
    return ("circular_convolve_2d", x, k, [rows, kr], [], val, [])


def _fir_row(rnd: random.Random, nx: int, nk: int) -> tuple:
    """One direct_fir row: the full linear convolution at 60 digits."""
    mp = mpmath
    x = [exact32(rnd.uniform(-2, 2)) for _ in range(nx)]
    k = [exact32(rnd.uniform(-1, 1)) for _ in range(nk)]
    val = [mp.mpf(0)] * (nx + nk - 1)
    for i in range(nx):
        for j in range(nk):
            val[i + j] += mp.mpf(x[i]) * k[j]
    return ("direct_fir", x, k, [], [], val, [])


def _blank_row(rnd: random.Random, n: int) -> tuple:
    """One baseline_blank_u row; the last entry of k is the scale, k[:n] the blank."""
    mp = mpmath
    y = [exact32(rnd.uniform(-2, 2)) for _ in range(n)]
    blank = [exact32(rnd.uniform(-1, 1)) for _ in range(n)]
    scale = exact32(rnd.uniform(0.5, 2))
    sy = [exact32(rnd.uniform(0.01, 0.5)) for _ in range(n)]
    sb = [exact32(rnd.uniform(0.01, 0.5)) for _ in range(n)]
    val = [mp.mpf(y[i]) - mp.mpf(scale) * blank[i] for i in range(n)]
    sd = [mp.sqrt(mp.mpf(sy[i]) ** 2 + (mp.mpf(scale) * sb[i]) ** 2) for i in range(n)]
    return ("baseline_blank_u", y, [*blank, scale], sy, sb, val, sd)


def draw_families() -> list:
    """Rows for exact, convolve_u, correlate_u, peak_area and peak_area_u (full range).

    Columns: function, x, k, sx, sk, o, os. `o` is the oracle value at 60 digits and `os` the
    propagated standard deviation of docs/methods/uncertainty.md.
    """
    rnd = importlib.import_module("random").Random(20261227)
    rows = _exact_rows(rnd)
    for fn in ("convolve_u", "correlate_u"):
        rows.extend(
            _conv_u_row(rnd, fn, nx, nk) for nx, nk in ((4, 2), (8, 3), (13, 5), (6, 6))
        )
    for fn in ("fftconvolve_u", "fftcorrelate_u", "oaconvolve_u", "oacorrelate_u"):
        rows.extend(
            _conv_u_row(rnd, fn, nx, nk)
            for nx, nk in ((4, 2), (8, 3), (13, 5), (6, 6), (40, 9))
        )
    for fn in ("circular_convolve_u", "circular_correlate_u"):
        rows.extend(
            _circ_u_row(rnd, fn, n, nk) for n, nk in ((4, 2), (7, 7), (8, 3), (13, 5))
        )
    for n in (3, 6, 11):
        rows.extend(_peak_rows(rnd, n))
    rows.extend(
        _circ2d_row(rnd, *d)
        for d in ((2, 3, 1, 2), (3, 4, 2, 2), (4, 4, 3, 3), (5, 2, 2, 1))
    )
    rows.extend(_fir_row(rnd, nx, nk) for nx, nk in ((1, 1), (5, 3), (12, 4), (30, 9)))
    rows.extend(_blank_row(rnd, n) for n in (1, 4, 9, 16))
    return rows


def write_families(path: str, rows: list) -> None:
    """Write the family rows."""

    def cell(v: list) -> str:
        if not v:
            return "-"
        return ",".join(
            str(mpmath.nstr(a, 17, min_fixed=-1000, max_fixed=1000))
            if not isinstance(a, int)
            else str(a)
            for a in v
        )

    with Path(path).open("w") as f:
        f.write(
            "# generator: tools/sverif/fresh_points.py (draw_families), mpmath "
            + mpmath.__version__
            + "\n"
        )
        f.write(
            "# columns: function, x, k (peak_*: x grid, y), sx, sk, o (oracle),"
            " os (first-order std)\n"
        )
        f.write("function\tx\tk\tsx\tsk\to\tos\n")
        f.writelines("\t".join([r[0], *(cell(c) for c in r[1:])]) + "\n" for r in rows)
    print(f"wrote {len(rows)} family rows")


if __name__ == "__main__":
    main()

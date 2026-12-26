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
    p.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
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
    fns = ["convolve", "correlate", "fftconvolve", "fftcorrelate", "oaconvolve", "oacorrelate"]
    out = []
    for fn in fns:
        for mode in ("full", "same", "valid"):
            picks = [p for p in lens if mode != "valid" or p[1] <= p[0]]
            for nx, nk in rnd.sample(picks, 3):
                x = [(exact32(rnd.uniform(-1, 1)), exact32(rnd.uniform(-1, 1))) for _ in range(nx)]
                k = [(exact32(rnd.uniform(-1, 1)), exact32(rnd.uniform(-1, 1))) for _ in range(nk)]
                o = oracle_complex(fn, mode, x, k, mpmath)
                out.append((f"complex_{fn}", mode, flat(x), flat(k), o, None))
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
    fns = ["convolve", "correlate", "fftconvolve", "fftcorrelate", "oaconvolve", "oacorrelate"]
    rows = []
    for fn in fns:
        for mode in ("full", "same", "valid"):
            picks = [p for p in lens if mode != "valid" or p[1] <= p[0]]
            for nx, nk in rnd.sample(picks, min(5, len(picks))):
                rows.append((fn, mode, nx, nk))
    for n, nk in ((1, 1), (6, 6), (7, 3), (16, 16), (17, 5), (33, 33)):
        rows.extend((("circular_convolve", "-", n, nk), ("circular_correlate", "-", n, nk)))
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
    return out


def write(path: str, out: list, up_ver: str) -> None:
    """Write the tsv file."""
    date = dt.datetime.now(tz=dt.UTC).date().isoformat()
    head = f"# generator: tools/sverif/fresh_points.py {date} mpmath {mpmath.__version__}"
    cols = (
        "# columns: function, mode, x, k (exact in f32 and f64), "
        "o (oracle, 17 significant digits), u (scipy or numpy.fft value, or -)\n"
    )
    with Path(path).open("w") as f:
        f.write(f"{head} upstream {up_ver}\n")
        f.write(cols)
        f.write("function\tmode\tx\tk\to\tu\n")
        for fn, mode, x, k, o, u in out:
            ov = ",".join(str(mpmath.nstr(v, 17, min_fixed=-1000, max_fixed=1000)) for v in o)
            uv = "-" if u is None else ",".join(repr(float(v)) for v in u)
            xs = ",".join(fmt(v) for v in x)
            ks = ",".join(fmt(v) for v in k)
            f.write(f"{fn}\t{mode}\t{xs}\t{ks}\t{ov}\t{uv}\n")
    print(f"wrote {len(out)} rows, upstream {up_ver}")


if __name__ == "__main__":
    main()

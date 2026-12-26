"""Fresh oracle points for SVERIF-2 (route O: mpmath at 60 digits; route X: scipy).

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] [--out FILE]

Covers the real functions convolve, correlate, fftconvolve, fftcorrelate, oaconvolve,
oacorrelate (modes full, same, valid) and circular_convolve, circular_correlate. Inputs are
drawn from a fixed seed, are exact in f32 (so one row serves f32 and f64), and a row whose
(function, mode, x, k) equals a row of tests/fixtures/ is dropped. No reference value is typed
by hand: every output comes from mpmath or the upstream package.
"""
import argparse
import contextlib
import datetime
import os
import random
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def parse():
    p = argparse.ArgumentParser()
    p.add_argument("--upstream-src", default=None)
    p.add_argument("--out", default=os.path.join(ROOT, "tests/sverif/generated/fresh_points.tsv"))
    return p.parse_args()


def exact32(v):
    """Round to the nearest value with 12 significant bits: exact in f32 and f64."""
    import mpmath
    if v == 0:
        return 0.0
    m, e = mpmath.frexp(mpmath.mpf(v))
    return float(mpmath.ldexp(mpmath.mpf(round(float(m) * 4096)), int(e) - 12))


def fmt(v):
    return repr(float(v))


def fixture_keys():
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        with open(os.path.join(ROOT, "tests/fixtures", name)) as f:
            for line in f:
                if line.startswith(("#", "function")):
                    continue
                c = line.rstrip("\n").split("\t")
                if len(c) < 7 or c[2] != "r":
                    continue
                with contextlib.suppress(ValueError):
                    keys.add((c[0], c[3], tuple(float(a) for a in c[5].split(",") if a != "empty"),
                              tuple(float(a) for a in c[6].split(",") if a != "empty")))
    return keys


def window(nx, nk, mode):
    if mode == "full":
        return 0, nx + nk - 1
    if mode == "same":
        return (nk - 1) // 2, nx
    return nk - 1, nx - nk + 1


def oracle(fn, mode, x, k, mp):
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
    kk = list(k) if fn.endswith("convolve") else list(reversed(k))
    full = [mp.mpf(0)] * (len(x) + len(kk) - 1)
    for i, a in enumerate(x):
        for j, b in enumerate(kk):
            full[i + j] += mp.mpf(a) * mp.mpf(b)
    s, ln = window(len(x), len(k), mode)
    return full[s:s + ln]


def upstream(fn, mode, x, k, np, sig):
    if sig is None or fn.startswith("circular"):
        if sig is not None:
            a = np.fft.ifft(np.fft.fft(x) * (np.fft.fft(k, len(x)) if fn == "circular_convolve"
                                              else np.conj(np.fft.fft(k, len(x))))).real
            return list(a)
        return None
    table = {"convolve": sig.convolve, "correlate": sig.correlate, "fftconvolve": sig.fftconvolve,
             "oaconvolve": sig.oaconvolve}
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


def main():
    a = parse()
    if a.upstream_src:
        sys.path.insert(0, a.upstream_src)
    import mpmath
    try:
        import numpy as np
        import scipy
        import scipy.signal as sig
        up_ver = scipy.__version__
    except ImportError:
        np = sig = None
        up_ver = "none"
    with mpmath.workdps(60):
        out = draw(np, sig, mpmath)
    write(a.out, out, mpmath, up_ver)


def draw_rows(rnd):
    lens = [(1, 1), (2, 3), (3, 2), (5, 5), (7, 4), (31, 9), (32, 32), (33, 17), (64, 3),
            (65, 64), (127, 31), (128, 129), (257, 33)]
    fns = ["convolve", "correlate", "fftconvolve", "fftcorrelate", "oaconvolve", "oacorrelate"]
    rows = []
    for fn in fns:
        for mode in ("full", "same", "valid"):
            picks = [p for p in lens if mode != "valid" or p[1] <= p[0]]
            for nx, nk in rnd.sample(picks, min(5, len(picks))):
                rows.append((fn, mode, nx, nk))
    for n, nk in [(1, 1), (6, 6), (7, 3), (16, 16), (17, 5), (33, 33)]:
        rows.append(("circular_convolve", "-", n, nk))
        rows.append(("circular_correlate", "-", n, nk))
    return rows


def draw(np, sig, mpmath):
    rnd = random.Random(20261226)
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
        u = upstream(fn, mode, x, k, np, sig)
        if u is not None and len(u) != len(o):
            u = None
        out.append((fn, mode, x, k, o, u))
    return out


def write(path, out, mpmath, up_ver):
    date = datetime.date.today().isoformat()
    with open(path, "w") as f:
        f.write(f"# generator: tools/sverif/fresh_points.py {date} mpmath {mpmath.__version__} upstream {up_ver}\n")
        f.write("# columns: function, mode, x, k (exact in f32 and f64), o (oracle, 17 significant digits), "
                "u (scipy or numpy.fft value, or -)\n")
        f.write("function\tmode\tx\tk\to\tu\n")
        for fn, mode, x, k, o, u in out:
            ov = ",".join(str(mpmath.nstr(v, 17, min_fixed=-1000, max_fixed=1000)) for v in o)
            uv = "-" if u is None else ",".join(repr(float(v)) for v in u)
            f.write(f"{fn}\t{mode}\t{','.join(fmt(v) for v in x)}\t{','.join(fmt(v) for v in k)}\t{ov}\t{uv}\n")
    print(f"wrote {len(out)} rows, upstream {up_ver}")


if __name__ == "__main__":
    main()

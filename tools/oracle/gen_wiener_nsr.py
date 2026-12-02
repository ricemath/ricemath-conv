"""Generate spectrum Wiener and GCV rows: 60-digit DFT oracle, float mirror, independent X."""

from __future__ import annotations

import argparse
import importlib.util
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
MP_DIGITS = 60
mp.mp.dps = MP_DIGITS
loader = importlib.util.spec_from_file_location(
    "mirror", pathlib.Path(__file__).with_name("mirror.py")
)
assert loader is not None
assert loader.loader is not None
mi = importlib.util.module_from_spec(loader)
loader.loader.exec_module(mi)


def dft(v: list, sign: int = -1) -> list:
    """Sum a DFT independently at 60 digits."""
    n = len(v)
    return [
        sum(z * mp.exp(sign * 2j * mp.pi * f * j / n) for j, z in enumerate(v)) for f in range(n)
    ]


def encode(v: list | np.ndarray) -> str:
    """Encode scalars, including exact float32 inputs, as decimal doubles."""
    return ",".join(repr(float(z)) for z in v) if len(v) else "empty"


def flatten(v: list | np.ndarray, kind: str) -> list:
    """Interleave complex parts or retain real parts."""
    return [p for z in v for p in ((z.real, z.imag) if kind == "c" else (z.real,))]


def evaluate(y: np.ndarray, k: np.ndarray, nsr: np.ndarray, function: str) -> tuple:
    """Compute O, mirror, dense/FFT X, and the prescribed scale without crate calls."""
    n, t = len(y), nsr.dtype.type
    ym = [mp.mpc(float(z.real), float(z.imag)) for z in y]
    km = [mp.mpc(float(z.real), float(z.imag)) for z in k]
    Y, K = dft(ym), dft(km)
    yr, yi = mi.fft(y.real, y.imag, inverse=False)
    kr, ki = mi.fft(k.real, k.imag, inverse=False)
    d = kr * kr + ki * ki + nsr
    if function == "wiener_deconvolve_nsr":
        H = [mp.conj(z) / (abs(z) ** 2 + float(lam)) for z, lam in zip(K, nsr, strict=True)]
        oracle = [z / n for z in dft([a * b for a, b in zip(Y, H, strict=True)], 1)]
        re, im = mi.fft(*mi.cmul((yr, yi), (kr / d, -ki / d)), inverse=True)
        mirror = re * t(1 / n) + 1j * (im * t(1 / n))
        xf = np.fft.fft(k)
        external = np.fft.ifft(np.fft.fft(y) * (xf.conj() / (abs(xf) ** 2 + nsr)))
        h = max(abs(z) for z in H)
        scale = max(1, math.log2(n)) * mp.sqrt(sum(abs(z) ** 2 for z in ym))
        scale *= h * (1 + h * sum(abs(z) for z in km))
    else:
        ratios = [float(nsr[0]) / (abs(z) ** 2 + float(nsr[0])) for z in K]
        tr = sum(ratios)
        oracle = [sum(abs(z) ** 2 * r * r for z, r in zip(Y, ratios, strict=True)) / tr**2]
        num, trace = t(0), t(0)
        for pr, pi, den in zip(yr, yi, d, strict=True):
            r = nsr[0] / den
            num, trace = num + (pr * pr + pi * pi) * r * r, trace + r
        mirror = [num / (trace * trace)]
        C = np.column_stack([np.roll(k, j) for j in range(n)])
        identity = np.eye(n, dtype=k.dtype)
        residual = nsr[0] * np.linalg.solve(C @ C.conj().T + nsr[0] * identity, identity)
        external = [n * np.linalg.norm(residual @ y) ** 2 / abs(np.trace(residual)) ** 2]
        scale = max(1, math.log2(n)) * n * sum(abs(z) ** 2 for z in ym) / tr**2
    return oracle, mirror, external, float(scale)


def rows(t: type) -> list[str]:
    """Cover lengths, sample kinds, spectrum shapes, regularizers, and eight error rows."""
    result = []
    for index, (n, kind) in enumerate((n, c) for n in (1, 4, 16, 64) for c in ("r", "c")):
        y = np.array(
            [
                complex(((j * 7 + 3) % 17 - 8) / 8, (j % 5 - 2) / 8 if kind == "c" else 0)
                for j in range(n)
            ],
            dtype=np.complex64 if t == np.float32 else np.complex128,
        )
        k = np.zeros(n, dtype=y.dtype)
        k[: min(n, 3)] = [1, 0.25, -0.125][: min(n, 3)]
        if index % 4 == 3:
            k *= 0
        shapes = [np.full(n, 0.125), np.linspace(0.01, 2, n), np.geomspace(1e-8, 1e4, n)]
        for function in ("wiener_deconvolve_nsr", "tikhonov_gcv"):
            nsr = np.array(
                shapes[index % 3]
                if function == "wiener_deconvolve_nsr"
                else np.full(n, (1e-8, 1e-2, 1, 1e3)[index % 4]),
                dtype=t,
            )
            oracle, mirror, external, scale = evaluate(y, k, nsr, function)
            o, m, x = (
                np.array(
                    flatten(v, kind if function == "wiener_deconvolve_nsr" else "r"),
                    dtype=np.float64,
                )
                for v in (oracle, mirror, external)
            )
            unit = np.finfo(t).eps * scale + np.finfo(t).tiny
            factor = 2 ** math.ceil(math.log2(max(4, 4 * np.linalg.norm(m - o) / unit)))
            assert np.linalg.norm(x - o) <= 4 * factor * unit
            param = nsr if function == "wiener_deconvolve_nsr" else nsr[:1]
            result.append(
                "\t".join(
                    [
                        function,
                        f"n{n}-{kind}",
                        kind,
                        encode(param),
                        encode(flatten(y, kind)),
                        encode(flatten(k, kind)),
                        str(n),
                        str(2 * n + n // 2),
                        "-",
                        encode(o),
                        str(factor),
                        repr(scale),
                        encode(x),
                    ]
                )
            )
    for function in ("wiener_deconvolve_nsr", "tikhonov_gcv"):
        param = "1,1,1,1" if function == "wiener_deconvolve_nsr" else "1"
        for y, k, p, error in [
            ("empty", "empty", "0", "y"),
            ("1,1,1,1", "empty", "0", "k"),
            ("1,1,1,1", "1", "nan,nan,nan,nan" if function.endswith("nsr") else "nan",
             "nsr" if function.endswith("nsr") else "lambda"),
            ("1,1,1,1", "1", param, "scratch"),
        ]:
            result.append(
                f"{function}\t{error}\tr\t{p}\t{y}\t{k}\t4\t0\t{error}\tempty\t4\t1\tempty"
            )
    return result


def main() -> None:
    """Write only this row's two data files, recording versions, date, and bound rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    dest = ROOT / "tests" / "data"
    dest.mkdir(exist_ok=True)
    for t, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        header = (
            f"# gen_wiener_nsr.py v1; {args.date}; Python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}\n"
            "# O: DFT sums, 60 digits; X: numpy FFT / dense circulant GCV in type.\n"
            "# Bound: K*(eps*scale+tiny); K=least power of two >= max(4,4*mirror error units).\n"
            "# function case kind param y k out scratch error o K scale xr (tab separated)\n"
        )
        (dest / f"wiener_nsr{suffix}.tsv").write_text(
            header + "\n".join(rows(t)) + "\n", encoding="utf-8"
        )


if __name__ == "__main__":
    main()

"""Generate independent exact rational and NumPy FFT references for 2-D circular sums."""

import argparse
import datetime as dt
import math
import pathlib
import platform
from fractions import Fraction

import mpmath
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
VERSION = "1"


def packed(values: object) -> str:
    """Encode real or interleaved complex values without losing binary input precision."""
    flat = np.asarray(values).ravel()
    if np.iscomplexobj(flat):
        flat = np.stack((flat.real, flat.imag), axis=-1).ravel()
    return ",".join(repr(float(v)) for v in flat) if flat.size else "empty"


def exact(x: np.ndarray, k: np.ndarray, direction: int) -> tuple[list[complex], list[float]]:
    """Evaluate exact Fraction products and sums, with a modulus scale per output."""
    oracle, scales = [], []
    for r, c in np.ndindex(x.shape):
        re, im, scale = Fraction(0), Fraction(0), 0.0
        for i, j in np.ndindex(k.shape):
            a = complex(k[i, j]).conjugate() if direction == 1 else complex(k[i, j])
            b = complex(x[(r + direction * i) % x.shape[0], (c + direction * j) % x.shape[1]])
            ar, ai, br, bi = map(Fraction, (a.real, a.imag, b.real, b.imag))
            re += ar * br - ai * bi
            im += ar * bi + ai * br
            scale += abs(a) * abs(b)
        oracle.append(complex(float(re), float(im)))
        scales.append(scale)
    return oracle, scales


def cases(dtype: type) -> list[tuple[str, np.ndarray, np.ndarray]]:
    """Build deterministic grids, complex inputs, zero, delta and dynamic-range cases."""
    result = []
    for rows, cols, kr, kc in [
        (1, 5, 1, 3),
        (3, 1, 2, 1),
        (4, 4, 2, 3),
        (3, 5, 3, 5),
        (8, 8, 3, 3),
        (3, 4, 2, 2),
    ]:
        x = np.asarray([((i * 7) % 19 - 9) / 7 for i in range(rows * cols)], dtype=dtype).reshape(
            rows, cols
        )
        k = np.asarray([((i * 3) % 11 - 5) / 9 for i in range(kr * kc)], dtype=dtype).reshape(
            kr, kc
        )
        if (rows, cols) == (3, 4):
            ct = np.complex64 if dtype == np.float32 else np.complex128
            x = (x + 1j * np.roll(x, 1)).astype(ct)
            k = (k + 1j * np.roll(k, 1)).astype(ct)
        result.append((f"grid{rows}x{cols}", x, k))
    x = np.arange(12, dtype=dtype).reshape(3, 4)
    result.extend(
        (name, x, np.asarray(k, dtype=dtype))
        for name, k in [("zero", [[0, 0], [0, 0]]), ("delta", [[1]]), ("shift", [[0, 0], [0, 1]])]
    )
    large, small = (1e30, 1e-30) if dtype == np.float32 else (1e300, 1e-300)
    result.append(
        (
            "range",
            np.asarray([[large, small], [-large, small]], dtype=dtype),
            np.ones((1, 1), dtype=dtype),
        )
    )
    return result


def rows_for(dtype: type, function: str) -> list[str]:
    """Produce ten successful and seven ordered error rows for one function and type."""
    lines = []
    for name, x, k in cases(dtype):
        direction = 1 if function == "circular_correlate_2d" else -1
        oracle, scale = exact(x, k, direction)
        padded = np.zeros_like(x)
        padded[: k.shape[0], : k.shape[1]] = k
        spectrum = np.fft.fft2(padded)
        xr = np.fft.ifft2(np.fft.fft2(x) * (spectrum.conj() if direction == 1 else spectrum))
        complex_kind = np.iscomplexobj(x)
        xr = xr.astype(x.dtype) if complex_kind else xr.real.astype(x.dtype)
        target = np.asarray(oracle) if complex_kind else np.asarray(oracle).real
        factor = 2 ** math.ceil(math.log2(2 * (k.size + 2)))
        bound = factor * (np.finfo(dtype).eps * np.asarray(scale) + np.finfo(dtype).tiny)
        route_x = packed(xr) if np.all(np.abs(xr.ravel() - target) <= 4 * bound) else "-"
        lines.append(
            "\t".join(
                map(
                    str,
                    (
                        function,
                        name,
                        "c" if complex_kind else "r",
                        x.shape[0],
                        k.shape[0],
                        packed(x),
                        packed(k),
                        x.size + 2,
                        "-",
                        packed(target),
                        packed(scale),
                        route_x,
                    ),
                )
            )
        )
    for name, x, r, k, kr, out, error in [
        ("empty_x", [], 0, [], 0, 0, "x"),
        ("rows", [1], 0, [], 0, 0, "rows"),
        ("empty_k", [1], 1, [], 0, 0, "k"),
        ("k_rows", [1], 1, [1], 0, 0, "k_rows"),
        ("tall", [1, 2], 1, [1, 2], 2, 0, "k"),
        ("wide", [1, 2], 2, [1, 2], 1, 0, "k"),
        ("out", [1], 1, [1], 1, 0, "out"),
    ]:
        lines.append(
            "\t".join(
                map(
                    str,
                    (function, name, "r", r, kr, packed(x), packed(k), out, error, "-", "-", "-"),
                )
            )
        )
    return lines


def main() -> None:
    """Write both reproducible data files; the caller supplies their recorded date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    header = (
        f"# gen_circular_2d.py v{VERSION}; Python {platform.python_version()}; "
        f"mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
        f"{args.date}\n"
        "# O: exact Fraction sums rounded to f64; X: numpy FFT in type, retained within 4 bounds.\n"
        "# bound: K*(eps*scale_i+tiny), "
        "K=next_power_of_two(2*(terms+2)); scale_i=sum abs(k)*abs(x).\n"
        "# function case kind rows k_rows x k out error o scale xr (tab separated)\n"
    )
    for dtype, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        rows = rows_for(dtype, "circular_convolve_2d") + rows_for(dtype, "circular_correlate_2d")
        path = ROOT / "tests" / "data" / f"circular_2d{suffix}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

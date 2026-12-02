"""Generate Richardson-Lucy rows: 50-digit oracle, float mirror, dense circulant route X."""

from __future__ import annotations

import argparse
import pathlib
import platform
import runpy
from types import SimpleNamespace

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
MP_DIGITS = 50
generator = SimpleNamespace(**runpy.run_path(str(ROOT / "tools/oracle/gen_fixtures.py")))
mp = generator.mpmath
BELL = [0.0625, 0.25, 0.375, 0.25, 0.0625]
KERNELS = {
    "id": [1.0],
    "half": [0.5, 0.5],
    "shift": [0.0, 1.0],
    "box3": [1 / 3] * 3,
    "box5": [0.2] * 5,
    "bell5": BELL,
    "lag": [0.0, 0.25, 0.5, 0.25],
}
CASES = [
    (1, "id", "ramp", 1), (1, "id", "ramp", 3), (2, "half", "ramp", 3),
    (2, "shift", "ramp", 1), (2, "id", "spikes", 10), (8, "id", "ramp", 10),
    (8, "box3", "ramp", 3), (8, "box3", "spikes", 10), (8, "bell5", "ramp", 30),
    (8, "lag", "spikes", 10), (8, "bell5", "spikes", 1), (32, "box3", "ramp", 10),
    (32, "bell5", "spikes", 30), (32, "bell5", "ramp", 1), (32, "lag", "spikes", 30),
    (32, "box5", "spikes", 3), (32, "id", "ramp", 30), (32, "bell5", "ramp", 10),
    (8, "shift", "ramp", 30), (32, "half", "spikes", 10),
]
ERRORS = [
    ("empty", "1", 1, 1, 2, "y"), ("1,-1", "1", 1, 2, 4, "y"), ("1,1", "empty", 1, 2, 4, "k"),
    ("1,1", "1,1,1", 1, 2, 4, "k"), ("1,1", "0,0", 1, 2, 4, "k"),
    ("1,1", "1", 0, 2, 4, "iterations"), ("1,1", "1", 1, 1, 4, "out"),
    ("1,1", "1", 1, 2, 3, "scratch"),
]


def signal(n: int, shape: str) -> list[float]:
    """Return a ramp or a spiky signal with zeros (exact binary fractions)."""
    if shape == "ramp":
        return [(j + 1) / 4 for j in range(n)]
    return [(3.0, 0.0, 0.5, 0.0)[j % 4] for j in range(n)]


def oracle(y: list[float], k: list[float], iters: int) -> list:
    """Return the iteration in 50-digit mpmath arithmetic."""
    n = len(y)
    kk = [mp.mpf(v) for v in k] + [mp.mpf(0)] * (n - len(k))
    ym = [mp.mpf(v) for v in y]
    u = list(ym)
    for _ in range(iters):
        c = [mp.fsum(kk[j] * u[(t - j) % n] for j in range(n)) for t in range(n)]
        c = [a / b if b > 0 else mp.mpf(0) for a, b in zip(ym, c, strict=True)]
        s = [mp.fsum(kk[j] * c[(i + j) % n] for j in range(n)) for i in range(n)]
        u = [a * b for a, b in zip(u, s, strict=True)]
    return u


def mirror(y: np.ndarray, k: np.ndarray, iters: int) -> np.ndarray:
    """Return the Rust method in the type: ascending direct sums, one operation at a time."""
    t, n = y.dtype.type, len(y)
    u = y.copy()
    for _ in range(iters):
        c = np.zeros(n, dtype=y.dtype)
        for i in range(n):
            acc = t(0)
            for j in range(len(k)):
                acc = acc + k[j] * u[(i - j) % n]
            c[i] = y[i] / acc if acc > 0 else t(0)
        s = np.zeros(n, dtype=y.dtype)
        for i in range(n):
            acc = t(0)
            for j in range(len(k)):
                acc = acc + k[j] * c[(i + j) % n]
            s[i] = acc
        u = u * s
    return u


def dense(y: np.ndarray, k: np.ndarray, iters: int) -> np.ndarray:
    """Return route X: dense circulant C, u *= C^T (y / (C u)) in the type."""
    n = len(y)
    kp = np.zeros(n, dtype=y.dtype)
    kp[: len(k)] = k
    mat = np.array([[kp[(i - j) % n] for j in range(n)] for i in range(n)], dtype=y.dtype)
    u = y.copy()
    for _ in range(iters):
        d = mat @ u
        c = np.where(d > 0, y / np.where(d > 0, d, 1), 0).astype(y.dtype)
        u = (u * (mat.T @ c)).astype(y.dtype)
    return u


def enc(v: list) -> str:
    """Encode a list as comma separated numbers."""
    return ",".join(repr(float(a)) for a in v) if len(v) else "empty"


def rows(t: type) -> list[str]:
    """Build the value rows and the error rows of one type."""
    result = []
    eps = float(np.finfo(t).eps)
    for n, kname, shape, iters in CASES:
        y = np.array(signal(n, shape), dtype=t)
        k = np.array(KERNELS[kname], dtype=t)
        o = oracle([float(v) for v in y], [float(v) for v in k], iters)
        of = np.array([float(v) for v in o])
        unit = eps * float(np.max(np.abs(of)))
        m = np.array(mirror(y, k, iters), dtype=np.float64)
        x = np.array(dense(y, k, iters), dtype=np.float64)
        factor = generator.pow2_at_least(max(4, 4 * float(np.max(np.abs(m - of))) / unit))
        assert float(np.max(np.abs(x - of))) <= 4 * factor * unit
        result.append("\t".join([
            "richardson_lucy", f"n{n}-{kname}-{shape}-i{iters}", str(iters), enc(list(y)),
            enc(list(k)), str(n), str(2 * n), "-", enc(of.tolist()), str(factor), repr(unit),
            enc(x.tolist())]))
    for y, k, iters, out, scratch, name in ERRORS:
        result.append("\t".join(["richardson_lucy", f"err-{name}", str(iters), y, k, str(out),
                                 str(scratch), name, "empty", "4", "1", "empty"]))
    return result


def main() -> None:
    """Write this row's two data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    dest = ROOT / "tests" / "data"
    dest.mkdir(exist_ok=True)
    for t, suffix in ((np.float64, ""), (np.float32, "_f32")):
        header = (
            f"# gen_richardson_lucy.py v1; {args.date}; Python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; "
            f"scipy {generator.scipy.__version__}\n"
            "# O: mpmath 50 digits; X: numpy dense circulant in the type.\n"
            "# Bound: K*eps*max|o|; K=least power of two >= max(4,4*mirror error units).\n"
            "# function case iterations y k out scratch error o K unit xr (tab separated)\n"
        )
        (dest / f"richardson_lucy{suffix}.tsv").write_text(
            header + "\n".join(rows(t)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(MP_DIGITS):
        main()

"""Additional independent points from the definitions and existing Python oracles.

No crate call is made. Least squares uses exact Fraction normal equations, filters
use dense mpmath sums, and uncertainties use the independent map's derivatives.
"""

import importlib
import itertools
import random
import sys
from fractions import Fraction
from pathlib import Path

import mpmath as mp


def baseline_rows(rnd: random.Random) -> list:
    """Fresh clipped fits and dense penalized solves, not the stored reference cases."""
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "oracle"))
    oracle = importlib.import_module("gen_baseline")
    out = []
    for n in (7, 11, 17):
        x = [Fraction(i, 4) for i in range(n)]
        y = [Fraction(rnd.randrange(-32, 33), 16) for _ in x]
        for degree, clips in ((1, 0), (2, 2)):
            b = oracle.fit(x, y, degree)
            for _ in range(clips):
                b = oracle.fit(x, list(itertools.starmap(min, zip(y, b, strict=True))), degree)
            out.append(("baseline_polynomial", list(map(float, x)), list(map(float, y)),
                        [degree, clips], [], list(map(float, b)), []))
        pick = [0, 1, n - 2, n - 1]
        b = oracle.fit([x[i] for i in pick], [y[i] for i in pick], 1)
        slope = (b[1] - b[0]) / (x[1] - x[0])
        base = [b[0] + slope * (t - x[0]) for t in x]
        out.append(("baseline_two_ranges", list(map(float, x)), list(map(float, y)),
                    list(map(float, (x[0], x[1], x[-2], x[-1]))), [],
                    list(map(float, base)), []))
        base = oracle.asls_base(y, Fraction(8), Fraction(1, 8))
        out.append(("baseline_asls", list(map(float, x)), list(map(float, y)),
                    [8, 0.125], [], base, []))
    return out


def resample_rows(rnd: random.Random) -> list:
    """Dense Fourier maps and Kaiser windows, including odd/even length changes."""
    oracle = importlib.import_module("gen_resample")
    out = []
    for n, m in ((5, 8), (8, 5), (6, 10), (9, 6)):
        x = [Fraction(rnd.randrange(-32, 33), 16) for _ in range(n)]
        sd = [Fraction(rnd.randrange(1, 9), 32) for _ in x]
        cols = [oracle.fourier([Fraction(int(i == j)) for i in range(n)], m)
                for j in range(n)]
        std = [mp.sqrt(sum((cols[j][i] * float(sd[j])) ** 2 for j in range(n)))
               for i in range(m)]
        out.append(("resample_fourier_u", list(map(float, x)), [], list(map(float, sd)),
                    [], oracle.fourier(x, m), std))
        h, delay, up, down = oracle.kaiser(3, 2, 3, 5.0)
        val = oracle.longway(list(map(float, x)), h, (up, down), delay, (n * up + down - 1) // down)
        out.append(("resample_poly_kaiser", list(map(float, x)), [], [3, 2, 3, 5], [], val, []))
    return out


def spatial_rows(rnd: random.Random) -> list:
    """Periodic multidimensional Gaussian and circular sums, full Cartesian products."""
    out = []
    for shape in ((2, 3, 4), (3, 2, 3), (2, 4, 2)):
        for dims in (2, 3):
            s = shape[:dims]
            positions = list(itertools.product(*(range(n) for n in s)))
            x = [mp.mpf(rnd.randrange(-32, 33)) / 16 for _ in positions]
            weights = [mp.exp(-mp.mpf(j * j) / 2) for j in (-2, -1, 0, 1, 2)]
            weights = [v / sum(weights) for v in weights]
            offsets = list(itertools.product(range(-2, 3), repeat=dims))
            values = dict(zip(positions, x, strict=True))
            y = [sum(mp.fprod(weights[j + 2] for j in off)
                     * values[tuple((a - b) % n for a, b, n in zip(pos, off, s, strict=True))]
                     for off in offsets) for pos in positions]
            out.append((f"gaussian_filter_{dims}d", x, [], list(s), [], y, []))
        positions = list(itertools.product(*(range(n) for n in shape)))
        x = [mp.mpf(rnd.randrange(-32, 33)) / 16 for _ in positions]
        k = [mp.mpf(rnd.randrange(-16, 17)) / 16 for _ in range(8)]
        values = dict(zip(positions, x, strict=True))
        offsets = list(itertools.product(range(2), repeat=3))
        y = [sum(v * values[tuple((a - b) % n for a, b, n in zip(pos, off, shape, strict=True))]
                 for off, v in zip(offsets, k, strict=True)) for pos in positions]
        out.append(("circular_convolve_3d", x, k, list(shape), [2, 2, 2], y, []))
    return out


def correlation_rows(rnd: random.Random) -> list:
    """Full gather sums for jagged batches and both axes, with a nonsymmetric kernel."""
    out = []
    for rows, cols in ((2, 3), (3, 4), (4, 2)):
        x = [mp.mpf(rnd.randrange(-32, 33)) / 16 for _ in range(rows * cols)]
        k = [mp.mpf(0.25), mp.mpf(-0.5), mp.mpf(0.75)]
        batch = []
        for r in range(rows):
            lane = x[r * cols:(r + 1) * cols]
            batch.extend(sum(a * k[len(k) - 1 - (t - i)] for i, a in enumerate(lane)
                             if 0 <= t - i < len(k)) for t in range(cols + len(k) - 1))
        out.append(("correlate_batch", x, k, [cols] * rows, [], batch, []))
        for axis in (0, 1):
            nr, nc = (rows + 2, cols) if axis == 0 else (rows, cols + 2)
            y = []
            for r, c in itertools.product(range(nr), range(nc)):
                t = r if axis == 0 else c
                y.append(sum(k[2 - j] * x[(r - j) * cols + c if axis == 0 else r * cols + c - j]
                             for j in range(3) if 0 <= t - j < (rows if axis == 0 else cols)))
            out.append(("correlate_axis", x, k, [rows, cols, axis], [], y, []))
    return out


def deconvolution_rows(rnd: random.Random) -> list:
    """Dense DFT maps and analytic GCV gradient, with fixed regularization."""
    out = []
    for n in (4, 8, 16):
        y = [mp.mpf(rnd.randrange(-32, 33)) / 16 for _ in range(n)]
        sd = [mp.mpf(rnd.randrange(1, 9)) / 32 for _ in range(n)]
        k = [mp.mpf(1), mp.mpf(0.25), mp.mpf(-0.125)]
        big = [sum(a * mp.expjpi(-2 * mp.mpf(i * f) / n) for i, a in enumerate(k))
               for f in range(n)]
        yf = [sum(a * mp.expjpi(-2 * mp.mpf(i * f) / n) for i, a in enumerate(y))
              for f in range(n)]
        for name in ("wiener_deconvolve_u", "wiener_deconvolve_nsr_u"):
            nsr = [mp.mpf(0.25) + (mp.mpf(min(f, n - f)) / 16 if "nsr" in name else 0)
                   for f in range(n)]
            gains = [mp.conj(h) / (abs(h) ** 2 + v) for h, v in zip(big, nsr, strict=True)]
            impulse = [sum(g * mp.expjpi(2 * mp.mpf(i * f) / n)
                           for f, g in enumerate(gains)).real / n for i in range(n)]
            val = [sum(impulse[(i - j) % n] * a for j, a in enumerate(y)) for i in range(n)]
            std = [mp.sqrt(sum((impulse[(i - j) % n] * a) ** 2
                               for j, a in enumerate(sd))) for i in range(n)]
            out.append((name, y, k, sd, nsr if "nsr" in name else [4], val, std))
        residual = [mp.mpf(0.25) / (abs(h) ** 2 + mp.mpf(0.25)) for h in big]
        trace = sum(residual)
        score = sum(abs(v * a) ** 2 for v, a in zip(residual, yf, strict=True)) / trace ** 2
        grad = [2 * sum(residual[f] ** 2 * yf[f] * mp.expjpi(2 * mp.mpf(i * f) / n)
                        for f in range(n)).real / trace ** 2 for i in range(n)]
        std = mp.sqrt(sum((a * b) ** 2 for a, b in zip(grad, sd, strict=True)))
        out.append(("tikhonov_gcv_u", y, k, sd, [0.25], [score], [std]))
    return out


def peak_rows(rnd: random.Random) -> list:
    """Trapezoid baseline weights and derivatives of resolution and SNR."""
    out = []
    for n in (5, 8, 13):
        x = [mp.mpf(i) / 4 for i in range(n)]
        y = [mp.mpf(rnd.randrange(-32, 33)) / 16 for _ in x]
        sd = [mp.mpf(rnd.randrange(1, 9)) / 32 for _ in x]
        w = [mp.mpf(0.25)] * n
        w[0] = w[-1] = mp.mpf(0.125) - (x[-1] - x[0]) / 2
        val = sum(a * b for a, b in zip(w, y, strict=True))
        std = mp.sqrt(sum((a * b) ** 2 for a, b in zip(w, sd, strict=True)))
        out.append(("peak_area_baseline_u", x, y, sd, [], [val], [std]))
        pos = [mp.mpf(0.25), mp.mpf(n) / 4]
        widths = [mp.mpf(0.5), mp.mpf(0.75)]
        sp, sw = [mp.mpf(0.125)] * 2, [mp.mpf(0.0625)] * 2
        width = sum(widths)
        value = 2 * (pos[1] - pos[0]) / width
        std = mp.sqrt((2 / width) ** 2 * sum(v * v for v in sp)
                      + (value / width) ** 2 * sum(v * v for v in sw))
        out.append(("peak_resolution_u", pos, widths, sp, sw, [value], [std]))
        prominence, noise, sy, sn = mp.mpf(n) / 4, mp.mpf(0.5), mp.mpf(0.125), mp.mpf(0.0625)
        value = prominence / noise
        std = mp.sqrt((sy / noise) ** 2 + (prominence * sn / noise ** 2) ** 2)
        out.append(("peak_snr_u", [prominence], [noise], [sy], [sn], [value], [std]))
    return out


def rows(rnd: random.Random) -> list:
    """Return additional rows in the existing fresh-family layout."""
    return (baseline_rows(rnd) + resample_rows(rnd) + spatial_rows(rnd)
            + correlation_rows(rnd) + deconvolution_rows(rnd) + peak_rows(rnd))

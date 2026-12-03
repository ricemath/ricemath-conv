"""A float mirror (numpy float32 and float64) of the methods that the module docs state.

The generator uses it only to measure the error of each stated method against the oracle and so
to set the tolerance factor of each function. It is not code under test and the tests do not
read it. Each operation is one IEEE operation of the type (separate numpy ufunc calls, no fused
multiply-add); real and imaginary parts are separate arrays.
"""

from __future__ import annotations

import math

import numpy as np

Arr = np.ndarray
Cpx = tuple[Arr, Arr]


def twiddles(n: int, dtype: type) -> Cpx:
    """Return w_j = exp(-2 pi i j / n), j < n / 2: cos and sin of tau (j / n) in f64, rounded."""
    th = [math.tau * (j / n) for j in range(n // 2)]
    return (
        np.array([math.cos(t) for t in th], dtype=dtype),
        np.array([-math.sin(t) for t in th], dtype=dtype),
    )


def fft(re: Arr, im: Arr, *, inverse: bool) -> Cpx:
    """Return the iterative radix-2 FFT (decimation in time): bit reversal, then stages."""
    n = len(re)
    re = re.copy()
    im = im.copy()
    if n == 1:
        return re, im
    bits = n.bit_length() - 1
    rev = [int(format(i, f"0{bits}b")[::-1], 2) for i in range(n)]
    re = re[rev]
    im = im[rev]
    wr, wi = twiddles(n, re.dtype.type)
    if inverse:
        wi = -wi
    m = 2
    while m <= n:
        half = m // 2
        stride = n // m
        tr = wr[::stride][:half]
        ti = wi[::stride][:half]
        r = re.reshape(n // m, m)
        i = im.reshape(n // m, m)
        ar, ai = r[:, :half].copy(), i[:, :half].copy()
        br, bi = r[:, half:].copy(), i[:, half:].copy()
        pr = br * tr - bi * ti
        pi = br * ti + bi * tr
        r[:, :half] = ar + pr
        i[:, :half] = ai + pi
        r[:, half:] = ar - pr
        i[:, half:] = ai - pi
        re = r.reshape(n)
        im = i.reshape(n)
        m *= 2
    return re, im


def pad(v: Cpx, n: int) -> Cpx:
    """Return v with zeros appended to length n."""
    z = np.zeros(n - len(v[0]), dtype=v[0].dtype)
    return np.concatenate([v[0], z]), np.concatenate([v[1], z])


def cmul(a: Cpx, b: Cpx) -> Cpx:
    """Return the elementwise complex product (ac - bd, ad + bc)."""
    return a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]


def circ_fft(x: Cpx, k: Cpx, n: int) -> Cpx:
    """Return IFFT(FFT(x) FFT(k)) / n with both zero padded to n."""
    xf = fft(*pad(x, n), inverse=False)
    kf = fft(*pad(k, n), inverse=False)
    zr, zi = fft(*cmul(xf, kf), inverse=True)
    inv = x[0].dtype.type(1.0 / n)
    return zr * inv, zi * inv


def direct_full(x: Cpx, k: Cpx) -> Cpx:
    """Return the full direct sums, each summed over j ascending from 0 (sequential)."""
    t = x[0].dtype.type
    nx, nk = len(x[0]), len(k[0])
    out_r = np.zeros(nx + nk - 1, dtype=t)
    out_i = np.zeros(nx + nk - 1, dtype=t)
    for s in range(nx + nk - 1):
        ar, ai = t(0), t(0)
        for j in range(max(0, s - nx + 1), min(s, nk - 1) + 1):
            kr, ki, xr, xi = k[0][j], k[1][j], x[0][s - j], x[1][s - j]
            ar = ar + (kr * xr - ki * xi)
            ai = ai + (kr * xi + ki * xr)
        out_r[s], out_i[s] = ar, ai
    return out_r, out_i


def fft_full(x: Cpx, k: Cpx) -> Cpx:
    """Return the full convolution by one FFT of length L = next power of two."""
    nx, nk = len(x[0]), len(k[0])
    n = 1 << (nx + nk - 2).bit_length()
    zr, zi = circ_fft(x, k, n)
    return zr[: nx + nk - 1], zi[: nx + nk - 1]


def oa_full(x: Cpx, k: Cpx, n: int) -> Cpx:
    """Return the full convolution by overlap-add with FFT length n."""
    t = x[0].dtype.type
    nx, nk = len(x[0]), len(k[0])
    step = n - nk + 1
    kf = fft(*pad(k, n), inverse=False)
    inv = t(1.0 / n)
    out_r = np.zeros(nx + nk - 1, dtype=t)
    out_i = np.zeros(nx + nk - 1, dtype=t)
    for b in range(0, nx, step):
        seg = (x[0][b : b + step], x[1][b : b + step])
        used = len(seg[0]) + nk - 1
        zr, zi = fft(*cmul(fft(*pad(seg, n), inverse=False), kf), inverse=True)
        out_r[b : b + used] = out_r[b : b + used] + zr[:used] * inv
        out_i[b : b + used] = out_i[b : b + used] + zi[:used] * inv
    return out_r, out_i


def os_full(x: Cpx, k: Cpx, block: int) -> Cpx:
    """Return the full convolution by the streaming overlap-save method with block size block."""
    t = x[0].dtype.type
    nk = len(k[0])
    n = 1 << (block + nk - 2).bit_length()
    kf = fft(*pad(k, n), inverse=False)
    inv = t(1.0 / n)
    hist = (np.zeros(nk - 1, dtype=t), np.zeros(nk - 1, dtype=t))
    out_r: list[Arr] = []
    out_i: list[Arr] = []

    def step(u: Cpx) -> None:
        nonlocal hist
        w = (np.concatenate([hist[0], u[0]]), np.concatenate([hist[1], u[1]]))
        zr, zi = fft(*cmul(fft(*pad(w, n), inverse=False), kf), inverse=True)
        m = len(u[0])
        out_r.append(zr[nk - 1 : nk - 1 + m] * inv)
        out_i.append(zi[nk - 1 : nk - 1 + m] * inv)
        hist = (w[0][len(w[0]) - (nk - 1) :], w[1][len(w[1]) - (nk - 1) :])

    for b in range(0, len(x[0]), block):
        step((x[0][b : b + block], x[1][b : b + block]))
    left = nk - 1
    while left > 0:
        m = min(block, left)
        step((np.zeros(m, dtype=t), np.zeros(m, dtype=t)))
        left -= m
    return np.concatenate(out_r), np.concatenate(out_i)


def wiener(y: Cpx, k: Cpx, snr: float) -> Cpx:
    """Return IFFT(Y H) / n with H = conj(K) / (|K|^2 + 1 / snr), all in the type."""
    t = y[0].dtype.type
    n = len(y[0])
    yf = fft(*y, inverse=False)
    kr, ki = fft(*pad(k, n), inverse=False)
    lam = t(1.0) / t(snr)
    d = kr * kr + ki * ki + lam
    h = (kr / d, -ki / d)
    zr, zi = fft(*cmul(yf, h), inverse=True)
    inv = t(1.0 / n)
    return zr * inv, zi * inv

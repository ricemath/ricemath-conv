# Methods of the `wiener` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## wiener_deconvolve

**What it calculates.** The estimate of the signal behind a circular convolution, with a constant signal-to-noise ratio.

**Equation.** X(f) = Y(f) conj(K(f)) / (|K(f)|^2 + lambda), lambda = 1 / snr

**Steps in the code.** Check the inputs; load `y` and `k`; FFT both; multiply each bin of `Y` by `conj(K) / (|K|^2 + lambda)`; inverse FFT; scale by `1/n`; real samples keep the real part.

**Range and errors.** `y.len()` a power of two; `k` not empty, no longer than `y`; `snr` finite and positive; `out`, `scratch` long enough; non-finite samples are not checked. A zero kernel gives zero output.

**Source or derivation.** Derivation: with `C` the circulant of `k` zero padded to n, the estimate minimises `||C x - y||^2 + lambda ||x||^2`. Setting the gradient to zero gives `(C* C + lambda I) x = C* y`. The DFT diagonalises `C` with eigenvalues `K(f)`, so `X(f) = conj(K(f)) Y(f) / (|K(f)|^2 + lambda)`, and the inverse DFT (divided by n) gives `x`. The value `lambda = 1 / snr` is the definition of the parameter.

## wiener_deconvolve_nsr

**What it calculates.** As `wiener_deconvolve`, with a noise-to-signal ratio for each frequency bin.

**Equation.** X(f) = Y(f) conj(K(f)) / (|K(f)|^2 + nsr[f])

**Steps in the code.** As `wiener_deconvolve`, with `nsr[f]` in place of `lambda`.

**Range and errors.** `nsr.len() == n`, every entry finite and positive; other rules as `wiener_deconvolve`.

**Source or derivation.** Derivation: with `C` the circulant of `k` zero padded to n, the estimate minimises `||C x - y||^2 + sum_f nsr[f] |X(f)|^2 / n`. Setting the gradient to zero gives `(C* C + diag(nsr)) x = C* y`. The DFT diagonalises `C` with eigenvalues `K(f)`, so `X(f) = conj(K(f)) Y(f) / (|K(f)|^2 + lambda)`, and the inverse DFT (divided by n) gives `x`.

## tikhonov_gcv

**What it calculates.** The generalised cross-validation score of circular Tikhonov smoothing.

**Equation.** score = n ||(I - A) y||^2 / trace(I - A)^2, A = C (C* C + lambda I)^-1 C*

**Steps in the code.** FFT `y` and `k`; for each bin `r = lambda / (|K|^2 + lambda)`; `num += |Y|^2 r r`; `tr += r`; return `num / (tr tr)`.

**Range and errors.** As `check_inputs`, `lambda` finite and positive; `scratch` long enough; overflow is not checked.

**Source or derivation.** The score is written from the code; no source for it was read, so the function stays in the gap list.

## richardson_lucy

**What it calculates.** Richardson-Lucy deconvolution of a circular model, for non-negative real samples.

**Equation.** u = y; repeat: c = y / (k conv u), u[i] *= (k corr c)[i]

**Steps in the code.** Check `y`, `k`, `iterations`, `out`, `scratch`; copy `y` into `out`; each iteration: circular convolution of `u` with `k`, divide `y` by it (0 where the denominator is not positive), circular correlation with `k`, multiply `u`.

**Range and errors.** `y` and `k` finite and not negative; `k` sum above 0; `iterations` at least 1; `scratch` at least `2 n`.

**Source or derivation.** Published iteration of Richardson (1972) and Lucy (1974); the papers were not read, so the locators are missing and the function stays in the gap list.

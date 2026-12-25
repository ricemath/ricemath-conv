# Methods of the `resample` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## upfirdn_len

**What it calculates.** Output length of `upfirdn`.

**Equation.** ceil(((nx - 1) up + nh) / down).

**Steps in the code.** Checked arithmetic.

**Range and errors.** `NoValue` on overflow; zero arguments are `InvalidInput`.

**Source or derivation.** Definition.

## upfirdn

**What it calculates.** Upsample by `up`, filter with h, downsample by `down`.

**Equation.** y[n] = sum over i of x[i] h[n down - i up].

**Steps in the code.** Direct sum over the terms where the index into h is inside 0..nh-1.

**Range and errors.** x, h not empty; up, down >= 1; out long enough.

**Source or derivation.** Definition of the upsample-filter-downsample sum.

## upfirdn_u

**What it calculates.** `upfirdn` with output standard deviation.

**Equation.** See the rustdoc of the function.

**Steps in the code.** As `upfirdn` plus a variance sum.

**Range and errors.** std_dev length 1 or nx.

**Source or derivation.** Not derived here; the function stays in the gap list.

## resample_poly_len

**What it calculates.** Output length of `resample_poly`.

**Equation.** ceil(nx up / down).

**Steps in the code.** Checked arithmetic.

**Range and errors.** `NoValue` on overflow.

**Source or derivation.** Definition.

## kaiser_filter_len

**What it calculates.** Length of the Kaiser filter for a ratio.

**Equation.** 2 half_width max(u, d) + 1, where u and d are up and down divided by their gcd.

**Steps in the code.** Checked arithmetic.

**Range and errors.** up, down, half_width >= 1.

**Source or derivation.** Definition of this crate's design rule.

## kaiser_lowpass

**What it calculates.** Kaiser-window low-pass filter for a ratio.

**Equation.** h[j] = (up/m) sinc((j - D)/m) I0(beta sqrt(1 - ((j - D)/D)^2)) / I0(beta), m = max(up, down), D = (nh - 1)/2.

**Steps in the code.** Evaluate the formula per tap; I0 is a power series that stops when a term is below 1e-18 of the sum or after 1000 terms.

**Range and errors.** beta finite in 0..=100.

**Source or derivation.** Algorithm; no source was read; the function stays in the gap list.

## resample_poly

**What it calculates.** Polyphase resampling with a given filter.

**Equation.** y[n] = sum over i of x[i] h[n down + D - i up], D = (nh - 1)/2.

**Steps in the code.** Divide the ratio by its gcd, then the polyphase sum.

**Range and errors.** h of odd length.

**Source or derivation.** Algorithm; no source was read; the function stays in the gap list.

## resample_poly_u

**What it calculates.** `resample_poly` with output standard deviation.

**Equation.** See the rustdoc of the function.

**Steps in the code.** As `resample_poly` plus a variance sum.

**Range and errors.** As `resample_poly`.

**Source or derivation.** Not derived here; the function stays in the gap list.

## resample_poly_kaiser

**What it calculates.** Polyphase resampling with the Kaiser filter.

**Equation.** `kaiser_lowpass` then `resample_poly`.

**Steps in the code.** Design, then resample.

**Range and errors.** As `resample_poly` and `kaiser_lowpass`.

**Source or derivation.** Algorithm; stays in the gap list.

## resample_fourier

**What it calculates.** Fourier resampling of a periodic signal.

**Equation.** Bins |k| < min(n, m)/2 are kept; the Nyquist bin of an even shorter length is split (up) or added (down); the value is at t n/m.

**Steps in the code.** Forward DFT, bin copy, inverse DFT.

**Range and errors.** x not empty.

**Source or derivation.** Algorithm; stays in the gap list.

## resample_fourier_u

**What it calculates.** `resample_fourier` with output standard deviation.

**Equation.** See the rustdoc of the function.

**Steps in the code.** As `resample_fourier` plus a variance sum.

**Range and errors.** As `resample_fourier`.

**Source or derivation.** Not derived here; the function stays in the gap list.

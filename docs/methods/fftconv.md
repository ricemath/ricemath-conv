# Methods of the `fftconv` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## fftconvolve

**What it calculates.** Linear convolution by one complex radix-2 FFT.

**Equation.** y = IFFT(FFT(x padded) FFT(k padded)); each output is the window of the mode. Zero pad both inputs to L = next power of two >= nx + nk - 1, so the circular convolution of length L equals the linear one (no wrap-around), transform, multiply, inverse transform and scale by 1/L.

**Steps in the code.** Pad, forward FFT of both, point-wise product, inverse FFT, scale by 1/L, copy the window. A non-finite input sample makes every output NaN.

**Range and errors.** As `convolve`, plus scratch of at least `fft_scratch_len(nx, nk)` (`Error::InvalidInput` naming `scratch`); `NoValue` when a length overflows.

**Source or derivation.** Algorithm: the convolution theorem and the radix-2 FFT. The register lists Oppenheim and Schafer and Cooley and Tukey with `read: none`; no locator was read, so the function stays in the gap list.

## fftcorrelate

**What it calculates.** Linear correlation by one complex radix-2 FFT.

**Equation.** As `fftconvolve` with the kernel conj(k[nk - 1 - j]).

**Steps in the code.** As `fftconvolve` with the reversed conjugate kernel.

**Range and errors.** As `fftconvolve`.

**Source or derivation.** Algorithm; same state as `fftconvolve`.

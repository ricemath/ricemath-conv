# Methods of the `uncertainty` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## u_work_len

**What it calculates.** The work length of the convolution and correlation `_u` functions.

**Equation.** 2 nx + 2 nk + nout

**Steps in the code.** `nout = output_len(nx, nk, mode)`, then the sum.

**Range and errors.** The errors of `output_len`.

**Source or derivation.** Definition of this crate's buffer layout (two squared copies of each input and one output temporary).

## convolve_u

**What it calculates.** `convolve` and the standard uncertainty of each output (real samples).

**Equation.** var = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2); out_std = sqrt(var)

**Steps in the code.** Run `convolve`; check `std_dev`, `std_dev_k`, `out_std`, `work`; fill the work slice with `sx^2`, `x^2`, `k^2 + sk^2`, `sk^2`; apply the same operation to the pairs; add and take the square root; a small negative value from round-off becomes 0.

**Range and errors.** The errors of the value function; `std_dev` and `std_dev_k` have length 1 or the signal (kernel) length, finite, not negative; `work` at least `2 nx + 2 nk + nout`.

**Source or derivation.** Derivation: for independent errors a linear map `y = A x` has `var(y_k) = sum_j (A_kj s_j)^2`. For `y = x * k` with both inputs uncertain and independent, first-order propagation gives `var = conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2) = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2)`.

## correlate_u

**What it calculates.** `correlate` and the standard uncertainty of each output (real samples).

**Equation.** var = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2); out_std = sqrt(var)

**Steps in the code.** Run `correlate`; check `std_dev`, `std_dev_k`, `out_std`, `work`; fill the work slice with `sx^2`, `x^2`, `k^2 + sk^2`, `sk^2`; apply the same operation to the pairs; add and take the square root; a small negative value from round-off becomes 0.

**Range and errors.** The errors of the value function; `std_dev` and `std_dev_k` have length 1 or the signal (kernel) length, finite, not negative; `work` at least `2 nx + 2 nk + nout`.; correlation uses `correlate` of the squares

**Source or derivation.** Derivation: for independent errors a linear map `y = A x` has `var(y_k) = sum_j (A_kj s_j)^2`. For `y = x * k` with both inputs uncertain and independent, first-order propagation gives `var = conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2) = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2)`.

## fftconvolve_u

**What it calculates.** `fftconvolve` and the standard uncertainty of each output (real samples).

**Equation.** var = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2); out_std = sqrt(var)

**Steps in the code.** Run `fftconvolve`; check `std_dev`, `std_dev_k`, `out_std`, `work`; fill the work slice with `sx^2`, `x^2`, `k^2 + sk^2`, `sk^2`; apply the same operation to the pairs; add and take the square root; a small negative value from round-off becomes 0.

**Range and errors.** The errors of the value function; `std_dev` and `std_dev_k` have length 1 or the signal (kernel) length, finite, not negative; `work` at least `2 nx + 2 nk + nout`.

**Source or derivation.** Derivation: for independent errors a linear map `y = A x` has `var(y_k) = sum_j (A_kj s_j)^2`. For `y = x * k` with both inputs uncertain and independent, first-order propagation gives `var = conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2) = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2)`.

## fftcorrelate_u

**What it calculates.** `fftcorrelate` and the standard uncertainty of each output (real samples).

**Equation.** var = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2); out_std = sqrt(var)

**Steps in the code.** Run `fftcorrelate`; check `std_dev`, `std_dev_k`, `out_std`, `work`; fill the work slice with `sx^2`, `x^2`, `k^2 + sk^2`, `sk^2`; apply the same operation to the pairs; add and take the square root; a small negative value from round-off becomes 0.

**Range and errors.** The errors of the value function; `std_dev` and `std_dev_k` have length 1 or the signal (kernel) length, finite, not negative; `work` at least `2 nx + 2 nk + nout`.

**Source or derivation.** Derivation: for independent errors a linear map `y = A x` has `var(y_k) = sum_j (A_kj s_j)^2`. For `y = x * k` with both inputs uncertain and independent, first-order propagation gives `var = conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2) = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2)`.

## oaconvolve_u

**What it calculates.** `oaconvolve` and the standard uncertainty of each output (real samples).

**Equation.** var = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2); out_std = sqrt(var)

**Steps in the code.** Run `oaconvolve`; check `std_dev`, `std_dev_k`, `out_std`, `work`; fill the work slice with `sx^2`, `x^2`, `k^2 + sk^2`, `sk^2`; apply the same operation to the pairs; add and take the square root; a small negative value from round-off becomes 0.

**Range and errors.** The errors of the value function; `std_dev` and `std_dev_k` have length 1 or the signal (kernel) length, finite, not negative; `work` at least `2 nx + 2 nk + nout`.

**Source or derivation.** Derivation: for independent errors a linear map `y = A x` has `var(y_k) = sum_j (A_kj s_j)^2`. For `y = x * k` with both inputs uncertain and independent, first-order propagation gives `var = conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2) = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2)`.

## oacorrelate_u

**What it calculates.** `oacorrelate` and the standard uncertainty of each output (real samples).

**Equation.** var = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2); out_std = sqrt(var)

**Steps in the code.** Run `oacorrelate`; check `std_dev`, `std_dev_k`, `out_std`, `work`; fill the work slice with `sx^2`, `x^2`, `k^2 + sk^2`, `sk^2`; apply the same operation to the pairs; add and take the square root; a small negative value from round-off becomes 0.

**Range and errors.** The errors of the value function; `std_dev` and `std_dev_k` have length 1 or the signal (kernel) length, finite, not negative; `work` at least `2 nx + 2 nk + nout`.

**Source or derivation.** Derivation: for independent errors a linear map `y = A x` has `var(y_k) = sum_j (A_kj s_j)^2`. For `y = x * k` with both inputs uncertain and independent, first-order propagation gives `var = conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2) = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2)`.

## circular_convolve_u

**What it calculates.** `circular_convolve` and the standard uncertainty of each output (real samples).

**Equation.** var = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2); out_std = sqrt(var)

**Steps in the code.** Run `circular_convolve`; check `std_dev`, `std_dev_k`, `out_std`, `work`; fill the work slice with `sx^2`, `x^2`, `k^2 + sk^2`, `sk^2`; apply the same operation to the pairs; add and take the square root; a small negative value from round-off becomes 0.

**Range and errors.** The errors of the value function; `std_dev` and `std_dev_k` have length 1 or the signal (kernel) length, finite, not negative; `work` at least `2 nx + 2 nk + nout`.; the sums are circular

**Source or derivation.** Derivation: for independent errors a linear map `y = A x` has `var(y_k) = sum_j (A_kj s_j)^2`. For `y = x * k` with both inputs uncertain and independent, first-order propagation gives `var = conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2) = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2)`.

## circular_correlate_u

**What it calculates.** `circular_correlate` and the standard uncertainty of each output (real samples).

**Equation.** var = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2); out_std = sqrt(var)

**Steps in the code.** Run `circular_correlate`; check `std_dev`, `std_dev_k`, `out_std`, `work`; fill the work slice with `sx^2`, `x^2`, `k^2 + sk^2`, `sk^2`; apply the same operation to the pairs; add and take the square root; a small negative value from round-off becomes 0.

**Range and errors.** The errors of the value function; `std_dev` and `std_dev_k` have length 1 or the signal (kernel) length, finite, not negative; `work` at least `2 nx + 2 nk + nout`.; the sums are circular

**Source or derivation.** Derivation: for independent errors a linear map `y = A x` has `var(y_k) = sum_j (A_kj s_j)^2`. For `y = x * k` with both inputs uncertain and independent, first-order propagation gives `var = conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2) = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2)`.

## wiener_deconvolve_u

**What it calculates.** `wiener_deconvolve` and the standard uncertainty of each output from the uncertainty of `y`.

**Equation.** h = IDFT(conj(K) / (|K|^2 + 1/snr)); var = circular conv(sy^2, h^2)

**Steps in the code.** Run the value function; build `h` with an FFT; square `sy` and `h` into `work`; circular convolution; square root.

**Range and errors.** The errors of `wiener_deconvolve`; `work` at least `2 n`; the kernel and `snr` have no uncertainty and the bias of the regularisation is not in the number.

**Source or derivation.** Derivation: with a fixed filter `h` the output is the circular convolution of `y` with `h`, a linear map, so the rule `var = sum (A s)^2` of the module text applies.

## wiener_deconvolve_nsr_u

**What it calculates.** `wiener_deconvolve_nsr` and the standard uncertainty of each output.

**Equation.** h = IDFT(conj(K) / (|K|^2 + nsr[f])); var = circular conv(sy^2, h^2)

**Steps in the code.** As `wiener_deconvolve_u`, with `nsr[f]` for bin `f`.

**Range and errors.** The errors of `wiener_deconvolve_nsr`; `work` at least `2 n`.

**Source or derivation.** Derivation: as `wiener_deconvolve_u`.

## tikhonov_gcv_u

**What it calculates.** The GCV score of `tikhonov_gcv` and its standard uncertainty.

**Equation.** score = num / tr^2, num = y^T M y; gradient = 2 n M y / tr^2; var = sum (grad_i sy_i)^2

**Steps in the code.** Compute the score; get `r_f = lambda / (|K_f|^2 + lambda)` and `tr`; build the circulant `M` with symbol `r_f^2`; circular convolve `y` with `M`; sum the squared weighted gradient.

**Range and errors.** The errors of `tikhonov_gcv`; `work` at least `2 n`. The score is quadratic in `y`, so the first-derivative uncertainty is an approximation.

**Source or derivation.** The first-derivative step is the law of propagation; no source was read for the GCV score, so the function stays in the gap list.

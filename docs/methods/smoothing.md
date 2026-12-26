# Methods of the `smoothing` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## savgol_coeffs_work_len

**What it calculates.** The number of `f64` work values that `savgol_coeffs` needs.

**Equation.** window + 6 (degree + 1)

**Steps in the code.** Check the arguments, then add with checked arithmetic.

**Range and errors.** `window` odd and at least 1, `degree` < `window`; `InvalidInput` otherwise; `NoValue` on overflow.

**Source or derivation.** Definition of this crate's buffer layout (the weights, then the polynomial tables).

## savgol_filter_work_len

**What it calculates.** The number of `f64` work values that `savgol_filter` and `savgol_filter_u` need.

**Equation.** 2 window + 6 (degree + 1)

**Steps in the code.** The coefficient length plus `window`, checked.

**Range and errors.** As `savgol_coeffs_work_len`.

**Source or derivation.** Definition of this crate's buffer layout.

## savgol_coeffs

**What it calculates.** The Savitzky-Golay weights of a window for smoothing or a derivative.

**Equation.** c_j = (1/delta^d) sum_k P_k(j) P_k^(d)(q0) / N_k, with q0 = 0

**Steps in the code.** Check the arguments; build the orthogonal polynomials `P_k` and their norms `N_k` by the three-term recurrence in `work`; evaluate the derivative of order `deriv` at `q0`; convert the weights to `T`.

**Range and errors.** `window` odd, `degree` < `window`, `deriv` <= `degree`, `delta` finite and positive, `coeffs` and `work` long enough; `InvalidInput` names the argument.

**Source or derivation.** Derivation: the window fit `q(t) = sum_k a_k P_k(t)` minimises `sum_j (y_j - q(j))^2`. The `P_k` are orthogonal on the window offsets, so the normal equations are diagonal and `a_k = sum_j y_j P_k(j) / N_k`. The derivative of order d at `q0` is linear in the `a_k`, so `c_j = (1/delta^d) sum_k P_k(j) P_k^(d)(q0) / N_k`. A polynomial of degree at most p is its own fit, so it comes back unchanged.

## savgol_filter

**What it calculates.** A Savitzky-Golay smoothed signal or its derivative.

**Equation.** y[n] = sum_j c_j x[n + j]; at the ends the edge mode supplies the missing samples, or `Polynomial` evaluates the fit of the first (last) window at its own offset

**Steps in the code.** Check the arguments, compute the weights (and for `Polynomial` the end fits), then apply them sample by sample with the edge rule of `source`.

**Range and errors.** As `savgol_coeffs`, plus `x` and `out`; `Polynomial` needs `x.len() >= window`.

**Source or derivation.** Derivation: the window fit `q(t) = sum_k a_k P_k(t)` minimises `sum_j (y_j - q(j))^2`. The `P_k` are orthogonal on the window offsets, so the normal equations are diagonal and `a_k = sum_j y_j P_k(j) / N_k`. The derivative of order d at `q0` is linear in the `a_k`, so `c_j = (1/delta^d) sum_k P_k(j) P_k^(d)(q0) / N_k`. A polynomial of degree at most p is its own fit, so it comes back unchanged.

## savgol_filter_u

**What it calculates.** `savgol_filter` and the standard uncertainty of each output.

**Equation.** out_std[n] = sqrt(sum_s (W_s sd_s)^2), W_s = sum of the weights that read source sample s

**Steps in the code.** Check `std_dev` (length 1 or `x.len()`, finite, not negative); run the filter core with the uncertainty sums.

**Range and errors.** As `savgol_filter`, plus `std_dev` and `out_std`.

**Source or derivation.** Derivation: the output is linear in the samples, `y = A x`; for independent errors `var(y_n) = sum_s (A_ns sd_s)^2` follows from the variance of a sum. An edge mode that reads one sample twice adds its weights first. The constant `cval` has no error.

## gaussian_kernel_len

**What it calculates.** The number of taps of the Gaussian kernel.

**Equation.** 2 ceil(truncate sigma) + 1

**Steps in the code.** Compute the radius `r` (checks sigma, truncate, size), return `2 r + 1`.

**Range and errors.** `sigma`, `truncate` finite and positive; a length over 10 million gives `NoValue`.

**Source or derivation.** Definition of the kernel support used by this crate (radius in standard deviations).

## gaussian_kernel

**What it calculates.** The sampled Gaussian or its first or second derivative.

**Equation.** g(i) = exp(-i^2 / (2 s^2)), S = sum g(i); order 0: g/S; order 1: -(i/s^2) g/S; order 2: (i^2/s^4 - 1/s^2) g/S

**Steps in the code.** Compute the radius, sum `g` over `-r..=r` in `f64`, write each tap by order.

**Range and errors.** `order` 0, 1 or 2; `kernel` at least the kernel length; errors name `sigma`, `truncate`, `order`, `kernel`. Orders 1 and 2 are sampled, not corrected, so their sums are close to but not exactly 0.

**Source or derivation.** Definition: the continuous Gaussian and its derivatives with respect to the offset, sampled at integers; order 0 is normalised to sum 1.

## gaussian_filter_1d

**What it calculates.** A signal smoothed (or differentiated) with the Gaussian kernel.

**Equation.** y[n] = sum_i k(i) x[n - i]

**Steps in the code.** Check `x`, edge and `out`; set the axis `[1, 1, n]`; build the kernel; sum over taps with the edge rule.

**Range and errors.** `x` not empty; edge not `Polynomial`; errors name `x`, `sigma`, `order`, `truncate`, `edge`, `kernel`, `out`.

**Source or derivation.** Definition of the filter as the discrete convolution with the sampled kernel.

## gaussian_filter_1d_u

**What it calculates.** `gaussian_filter_1d` and the standard uncertainty of each output.

**Equation.** out_std[n] = sqrt(sum_s (W_s sd_s)^2)

**Steps in the code.** Run the value filter, then for each output sum the squared weighted deviations over the taps; a sample read twice counts with the sum of its weights.

**Range and errors.** As `gaussian_filter_1d`, plus `std_dev` and `out_std`.

**Source or derivation.** Derivation: linear map with independent errors, as in `savgol_filter_u`. `cval` has no error.

## gaussian_filter_2d

**What it calculates.** A 2-D array filtered with a Gaussian on each axis.

**Equation.** y = (k_0 along axis 0)(k_1 along axis 1) x, equal to the direct sum with the product kernel k_0(i) k_1(j)

**Steps in the code.** Filter along the last axis into `work`, then along the first axis into `out`.

**Range and errors.** Shape product equals `x.len()`; `work`, `out` at least rows cols; `Constant` applies `cval` in each pass.

**Source or derivation.** Derivation: the product kernel `k_0(i) k_1(j)` factors the double sum `sum_i sum_j k_0(i) k_1(j) x[r-i, c-j]` into two single sums, so two 1-D passes give the same result. Exact for edge modes that act on one axis at a time.

## gaussian_filter_3d

**What it calculates.** A volume filtered with a Gaussian on each axis.

**Equation.** y = (k_0)(k_1)(k_2) x, equal to the direct sum with the product kernel

**Steps in the code.** Filter along axis 2 into `out`, axis 1 into `work`, axis 0 into `out`.

**Range and errors.** As `gaussian_filter_2d`, with `[planes, rows, cols]`.

**Source or derivation.** Derivation: as for `gaussian_filter_2d`, with three factors.

# Methods of the `volume` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## circular_convolve_3d

**What it calculates.** Circular convolution of a volume with a zero padded kernel.

**Equation.** y[t] = sum_j k[j] x[(t - j) mod n], on each axis

**Steps in the code.** For each output point sum over the kernel with wrapped indices.

**Range and errors.** Kernel shape at most the signal shape on each axis; shape products equal the slice lengths.

**Source or derivation.** Definition of circular convolution on three axes.

## output_len_3d

**What it calculates.** The number of values `convolve_3d` writes.

**Equation.** product over the axes of output_len(n_a, k_a, mode)

**Steps in the code.** Per-axis `output_len`, checked product.

**Range and errors.** The errors of `output_len` on each axis; `NoValue` on overflow.

**Source or derivation.** Definition of the per-axis mode rule.

## convolve_3d

**What it calculates.** Linear convolution of a volume with a kernel, with the mode rule on each axis.

**Equation.** y[t] = sum_j k[j] x[t - j], first output at full-output index start (Full 0, Same (k-1)/2, Valid k-1)

**Steps in the code.** Check the arguments in order; for each output point sum over the kernel where the source index exists.

**Range and errors.** Errors in order: `x`, `shape`, `k`, `k_shape`, `Valid` with a long kernel (name `k`), `out`.

**Source or derivation.** Definition of the discrete convolution sum on three axes.

## u3_work_len

**What it calculates.** The work length of `convolve_3d_u`.

**Equation.** 2 nx + 2 nk + nout

**Steps in the code.** Products of the shapes and `output_len_3d`, checked.

**Range and errors.** The errors of `output_len_3d`; `NoValue` on overflow.

**Source or derivation.** Definition of this crate's buffer layout.

## convolve_3d_u

**What it calculates.** `convolve_3d` and the standard uncertainty of each output.

**Equation.** var = conv3(sx^2, k^2 + sk^2) + conv3(x^2, sk^2)

**Steps in the code.** As `convolve_u`: squares into `work`, two `convolve_3d` calls, add, square root with round-off clamp.

**Range and errors.** The errors of `convolve_3d`; `std_dev`, `std_dev_k`, `out_std`, `work` (at least `2 nx + 2 nk + nout`).

**Source or derivation.** Derivation: for independent errors a linear map `y = A x` has `var(y_k) = sum_j (A_kj s_j)^2`. For `y = x * k` with both inputs uncertain and independent, first-order propagation gives `var = conv3(sx^2, k^2) + conv3(x^2, sk^2) + conv3(sx^2, sk^2) = conv3(sx^2, k^2 + sk^2) + conv3(x^2, sk^2)`.

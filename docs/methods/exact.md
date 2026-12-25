# Methods of the `exact` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## exact_scratch_len

**What it calculates.** The scratch length that `convolve_exact` needs.

**Equation.** 0 when min(nx, nk) is at most the direct limit of the module (direct path); otherwise 2 L + 5 nout, with nout = nx + nk - 1 and L = next power of two >= nout.

**Steps in the code.** Checked arithmetic.

**Range and errors.** `InvalidInput` naming `x` or `k` when empty; `NoValue` on overflow or when log2 L exceeds the module limit.

**Source or derivation.** Definition of this crate's buffer layout.

## convolve_exact

**What it calculates.** Exact full linear convolution of two i64 sequences with an i128 result.

**Equation.** out[n] = sum over i + j = n of x[i] k[j]; transform path only when the product of its primes is greater than 4 min(nx, nk) max|x| max|k|.

**Steps in the code.** Direct sum for a short kernel; otherwise number-theoretic transforms modulo several primes and Chinese remainder recombination (Garner form).

**Range and errors.** Empty input, short out or short scratch is `InvalidInput` naming the argument; a bound above i128::MAX is an error before any work.

**Source or derivation.** Algorithm. No source was read; the function stays in the gap list.

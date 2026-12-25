# Methods of the `overlap_add` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## oaconvolve

**What it calculates.** Linear convolution by overlap-add.

**Equation.** With N = oa_block_len(nx, nk), blocks of N - nk + 1 signal samples are convolved with k by FFT of length N and the block results are added where they overlap.

**Steps in the code.** Kernel spectrum once; for each block: zero pad to N, FFT, product, inverse FFT, times 1/N, add into the outputs of the mode in increasing block order.

**Range and errors.** As `fftconvolve`, with scratch `oa_scratch_len(nx, nk)`.

**Source or derivation.** Algorithm: overlap-add. Sources named with `read: none`; the function stays in the gap list.

## oacorrelate

**What it calculates.** Linear correlation by overlap-add.

**Equation.** As `oaconvolve` with the kernel conj(k[nk - 1 - j]).

**Steps in the code.** As `oaconvolve` with the reversed conjugate kernel.

**Range and errors.** As `oaconvolve`.

**Source or derivation.** Algorithm; same state as `oaconvolve`.

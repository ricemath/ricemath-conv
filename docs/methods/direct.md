# Methods of the `direct` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## convolve

**What it calculates.** The linear convolution of a signal and a kernel.

**Equation.** Linear convolution y[t] = sum over j of k[j] x[t - j], with x[i] = 0 outside 0..nx-1. The mode selects a window of the full output (length nx + nk - 1): full from 0, same from (nk - 1) / 2 with nx outputs, valid from nk - 1 with nx - nk + 1 outputs.

**Steps in the code.** One direct sum per output sample; j runs upward from 0 and the products are added in that order, so the result has the same bits on every platform. The sign and payload bits of a NaN are not part of this claim and can differ.

**Range and errors.** `Error::InvalidInput` naming `x`, `k` (empty, or longer than `x` for valid) or `out` (too short); checked before any write.

**Source or derivation.** Definition: the sum above is the definition of linear convolution, and the window rule is the definition of the three modes. Textbook definition; the sources named in the register were not read (`read: none`), so the text here is the derivation from the stated definition.

## correlate

**What it calculates.** The linear cross-correlation of a signal with a kernel.

**Equation.** y[t] = sum over j of conj(k[nk - 1 - j]) x[t - j]: convolution with the reversed, conjugated kernel. The mode selects a window of the full output (length nx + nk - 1): full from 0, same from (nk - 1) / 2 with nx outputs, valid from nk - 1 with nx - nk + 1 outputs.

**Steps in the code.** The same direct sum as `convolve` with the kernel reversed and conjugated (the conjugate does nothing for a real sample).

**Range and errors.** `Error::InvalidInput` naming `x`, `k` (empty, or longer than `x` for valid) or `out` (too short); checked before any write.

**Source or derivation.** Definition: correlation is convolution with the reversed conjugate kernel. Textbook definition; the sources named in the register were not read (`read: none`), so the text here is the derivation from the stated definition.

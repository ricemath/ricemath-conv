# Methods of the `stream` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## OverlapSave::new

**What it calculates.** Starts a streaming overlap-save convolver for a kernel and a block length.

**Equation.** N = smallest power of two >= block + nk - 1; spectrum = FFT of k zero padded to N

**Steps in the code.** Check `k`, `block`, `scratch` (at least `stream_scratch_len`), `history` (length nk - 1), in that order; split the scratch; load `k`, run the FFT; zero the history.

**Range and errors.** `InvalidInput` names `k`, `block`, `scratch` or `history`; `NoValue` if N overflows.

**Source or derivation.** Overlap-save method of block convolution through the FFT; the work that gives its formula was not read, so the function stays in the gap list.

## OverlapSave::process

**What it calculates.** Convolves one block of input and returns the outputs that are final.

**Equation.** work = (history, input) zero padded to N; out[i] = IDFT(DFT(work) * spectrum)[nk - 1 + i] / N

**Steps in the code.** FFT the work buffer, multiply by the spectrum, inverse FFT, copy `m` outputs scaled by `1/N`, move the last `nk - 1` samples into the history.

**Range and errors.** `1 <= input.len() <= block`; `output.len() >= input.len()`; non-finite input gives non-finite output; the error is bounded by the norm bound of the fixtures.

**Source or derivation.** Overlap-save method; no source text was read, so the function stays in the gap list.

## OverlapSave::flush

**What it calculates.** Writes the last `nk - 1` outputs of the full convolution and resets the object.

**Equation.** Feeds zero blocks of `min(block, left)` samples

**Steps in the code.** Run the transform on zeros until `nk - 1` outputs exist, then zero the history.

**Range and errors.** `output.len() >= nk - 1`.

**Source or derivation.** Overlap-save method; no source text was read, so the function stays in the gap list.

## overlap_save

**What it calculates.** The full linear convolution of a record by overlap-save.

**Equation.** out has nx + nk - 1 samples

**Steps in the code.** Check `x`, then as `new`, then `out`; feed `x` in chunks of `block`; flush.

**Range and errors.** Errors in order: `x`, `k`, `block`, `scratch`, `history`, `out`; `NoValue` on overflow.

**Source or derivation.** Overlap-save method; no source text was read, so the function stays in the gap list.

## DirectFir::new

**What it calculates.** Starts a direct FIR filter that keeps earlier samples between calls.

**Equation.** history = zeros, length nk - 1

**Steps in the code.** Check `k` not empty and `history` length nk - 1; zero the history.

**Range and errors.** `InvalidInput` for empty `k`, then wrong `history` length.

**Source or derivation.** Definition of the finite impulse response filter; no equation beyond the sum in `process`.

## DirectFir::process

**What it calculates.** One FIR output for each input sample.

**Equation.** y[n] = sum_j k[j] x[n - j], with x = 0 before the first sample

**Steps in the code.** For each input: sum `k[j]` times the new sample and the stored history (only the samples seen so far), then push the sample into the history.

**Range and errors.** Input not empty; `output.len() >= input.len()`.

**Source or derivation.** Definition of the FIR filter as the discrete convolution sum; the bits equal `direct::convolve`.

## DirectFir::flush

**What it calculates.** The last `nk - 1` outputs after the final input.

**Equation.** y[q] = sum over j > q of k[j] x_hist

**Steps in the code.** For each tail output sum the remaining kernel taps with the stored history; then reset the history and the seen count.

**Range and errors.** `output.len() >= nk - 1`, else `InvalidInput` and no state change.

**Source or derivation.** Definition: the tail of the full convolution, where the input is zero after the end.

## direct_fir

**What it calculates.** The full direct convolution of a record with the FIR kernel.

**Equation.** out has nx + nk - 1 samples; the bits equal `direct::convolve`

**Steps in the code.** Check `x`, `k`, `history`, `out`; run `process` on the record and `flush` on the tail.

**Range and errors.** Errors in order: `x`, `k`, `history` length, `out`; `NoValue` on overflow; errors leave the buffers unchanged.

**Source or derivation.** Definition of the discrete convolution.

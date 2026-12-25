# Methods of the `mode` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## output_len

**What it calculates.** The number of output samples of a mode.

**Equation.** full nx + nk - 1; same nx; valid nx - nk + 1 (needs nk <= nx).

**Steps in the code.** Checked integer arithmetic; an overflow gives `Error::NoValue`.

**Range and errors.** `Error::InvalidInput` for a zero length argument; `NoValue` on overflow.

**Source or derivation.** Definition from the window rule. Textbook definition; the sources named in the register were not read (`read: none`), so the text here is the derivation from the stated definition.

## fft_len

**What it calculates.** The FFT length of the zero padded method.

**Equation.** L = next power of two >= nx + nk - 1.

**Steps in the code.** Checked integer arithmetic; an overflow gives `Error::NoValue`.

**Range and errors.** `Error::InvalidInput` for a zero length argument; `NoValue` on overflow.

**Source or derivation.** Definition: the smallest power of two that holds the full linear result. Textbook definition; the sources named in the register were not read (`read: none`), so the text here is the derivation from the stated definition.

## fft_scratch_len

**What it calculates.** The scratch length in complex elements of the FFT method.

**Equation.** Scratch of the method for length L = fft_len: 2 L + L / 2 (two spectra and the twiddles).

**Steps in the code.** Checked integer arithmetic; an overflow gives `Error::NoValue`.

**Range and errors.** `Error::InvalidInput` for a zero length argument; `NoValue` on overflow.

**Source or derivation.** Definition of this crate's buffer layout (the code decides).

## oa_block_len

**What it calculates.** The FFT length N of overlap-add.

**Equation.** N = min(L, next power of two >= 8 nk), L = fft_len(nx, nk).

**Steps in the code.** Checked integer arithmetic; an overflow gives `Error::NoValue`.

**Range and errors.** `Error::InvalidInput` for a zero length argument; `NoValue` on overflow.

**Source or derivation.** Definition: a stated block-size rule of this crate.

## oa_scratch_len

**What it calculates.** The scratch length of overlap-add.

**Equation.** Scratch 2 N + N / 2 for N = oa_block_len.

**Steps in the code.** Checked integer arithmetic; an overflow gives `Error::NoValue`.

**Range and errors.** `Error::InvalidInput` for a zero length argument; `NoValue` on overflow.

**Source or derivation.** Definition of this crate's buffer layout.

## stream_scratch_len

**What it calculates.** The scratch length of overlap-save streaming for a kernel and a block.

**Equation.** N = next power of two >= block + nk - 1; scratch 2 N + N / 2.

**Steps in the code.** Checked integer arithmetic; an overflow gives `Error::NoValue`.

**Range and errors.** `Error::InvalidInput` for a zero length argument; `NoValue` on overflow.

**Source or derivation.** Definition of this crate's buffer layout.

## wiener_scratch_len

**What it calculates.** The scratch length of the Wiener filter for a signal of length ny.

**Equation.** Scratch 2 n + n / 2 for the FFT length n of the signal (a power of two).

**Steps in the code.** Checked integer arithmetic; an overflow gives `Error::NoValue`.

**Range and errors.** `Error::InvalidInput` for a zero length argument; `NoValue` on overflow.

**Source or derivation.** Definition of this crate's buffer layout.

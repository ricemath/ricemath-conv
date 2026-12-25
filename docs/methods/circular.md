# Methods of the `circular` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## circular_convolve

**What it calculates.** Circular convolution of length n = x.len(); the kernel is zero padded to n.

**Equation.** out[t] = sum over j of k[j] x[(t - j) mod n], t = 0..n-1.

**Steps in the code.** One direct sum per output sample, j ascending from 0.

**Range and errors.** `Error::InvalidInput` for an empty `x` or `k`, `k.len() > x.len()`, or `out.len() < n`.

**Source or derivation.** Definition of circular convolution. Textbook definition; the sources named in the register were not read (`read: none`), so the text here is the derivation from the stated definition.

## circular_correlate

**What it calculates.** Circular correlation of length n = x.len().

**Equation.** out[t] = sum over j of conj(k[j]) x[(t + j) mod n].

**Steps in the code.** One direct sum per output sample, j ascending from 0.

**Range and errors.** As `circular_convolve`.

**Source or derivation.** Definition of circular correlation. Textbook definition; the sources named in the register were not read (`read: none`), so the text here is the derivation from the stated definition.

## circular_convolve_2d

**What it calculates.** Circular convolution of a row-major matrix x (`rows` rows) with a matrix k (`k_rows` rows); the kernel is zero padded to the shape of x.

**Equation.** out[r][c] = sum over a, b of k[a][b] x[(r - a) mod R][(c - b) mod C]: the one-dimensional definition applied along both axes.

**Steps in the code.** A direct double sum for each output element (the shared 2-D routine, convolve variant).

**Range and errors.** `Error::InvalidInput` in this order: empty x; `rows` zero or not dividing x.len(); empty k; `k_rows` zero or not dividing k.len(); a kernel dimension larger than the signal; short out.

**Source or derivation.** Definition of two-dimensional circular convolution. Textbook definition; the sources named in the register were not read (`read: none`), so the text here is the derivation from the stated definition.

## circular_correlate_2d

**What it calculates.** Circular correlation of two row-major matrices.

**Equation.** out[r][c] = sum over a, b of conj(k[a][b]) x[(r + a) mod R][(c + b) mod C].

**Steps in the code.** The shared 2-D routine, correlate variant.

**Range and errors.** As `circular_convolve_2d`.

**Source or derivation.** Definition of two-dimensional circular correlation. Textbook definition; the sources named in the register were not read (`read: none`), so the text here is the derivation from the stated definition.

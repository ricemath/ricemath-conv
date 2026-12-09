# pyrmathconv

`pyrmathconv` calculates discrete convolution, correlation, the radix-2 FFT and Wiener deconvolution.
It is for Python users who process signals, images and measured data.
The direct, FFT and overlap-add methods give the same results as the Rust core, bit for bit.
The package needs no other Python package.

## Install

```sh
pip install pyrmathconv
```

- Python: CPython 3.11 and later (one abi3 wheel for each platform).
- Wheels: Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
- A wheel has no runtime dependency. It holds the compiled module and the C library of the Rust core.

Read the [install guide](https://github.com/ricemath/ricemath-conv/blob/main/docs/python-install.md),
the [wheel notes](https://github.com/ricemath/ricemath-conv/blob/main/docs/python-wheels.md) and the
[notes for Python users](https://github.com/ricemath/ricemath-conv/blob/main/docs/python-notes.md) for more help.

## Example

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
written = rc.convolve(x, k, rc.Mode.FULL, out)
print(written, list(out))
```

Output:

```text
4 [0.5, 1.25, 2.0, 0.75]
```

## What you can calculate

Each function has a `_f32` form for `float32` buffers.

- Convolution and correlation: `convolve`, `correlate`, `fftconvolve`, `fftcorrelate`, `oaconvolve`,
  `oacorrelate`, `convolve_auto`, `correlate_auto`.
- Many signals or one axis: `convolve_batch`, `correlate_batch`, `convolve_axis`, `correlate_axis`.
- Circular operations: `circular_convolve`, `circular_correlate`, `circular_convolve_2d`,
  `circular_correlate_2d`.
- Streams and filters: `overlap_save`, `direct_fir`.
- Deconvolution: `wiener_deconvolve`, `wiener_deconvolve_nsr`, `tikhonov_gcv`, `richardson_lucy`.
- Buffer lengths: `output_len`, `fft_len`, `fft_scratch_len`, `oa_block_len`, `oa_scratch_len`,
  `stream_scratch_len`, `wiener_scratch_len`.
- Method choice: `method_cost`, `choose_method`.
- Constants and types: `Mode` (`FULL` 0, `SAME` 1, `VALID` 2), `Method` (`DIRECT` 0, `FFT` 1,
  `OVERLAP_ADD` 2), `Complex` (fields `re` and `im`), `__version__`.

## Errors and number types

Input samples are sequences of numbers. Output and scratch buffers are writable buffers of the same
sample type: `array.array("d")` for f64 and `array.array("f")` for f32. A sample function returns the
number of values it wrote. A length function returns the length.

A failed call raises an error class:

| Class | Meaning |
| --- | --- |
| `ConvError` | The base class of the errors of a failed call |
| `InvalidInputError` | Kind 1, also a `ValueError` |
| `NoValueError` | Kind 2, also an `ArithmeticError` |
| `NullPointerError` | Kind 3, also a `ValueError` |
| `PanicError` | Kind 4, also a `RuntimeError` |
| `UnknownConvError` | Kind 5 or any other kind |
| `LibraryNotFoundError` | An `OSError`: the C library is not found |

An error has the fields `status`, `kind`, `kind_name`, `name` (the field that failed), `reason` and
`position`. The fields `expected`, `found`, `index`, `expected_value` and `found_value` are `None` when
the library did not set them.

The full API is in the
[Python document](https://github.com/ricemath/ricemath-conv/blob/main/docs/python.md).

## Accuracy

The package copies the results of the Rust core and does not change them. The
[validation report](https://github.com/ricemath/ricemath-conv/blob/main/docs/validation-report.json)
records 3,395 fixture rows, including 261 expected-error rows and 1,436 comparisons with SciPy and
NumPy. Reference values come from mpmath direct sums at 50 digits, or Wiener DFT sums at 60 digits.
Direct sums use bounds for each output value. FFT methods use norm bounds.

## Rust core

The package calls the Rust crate
[`ricemath-conv`](https://crates.io/crates/ricemath-conv).
The source is at [github.com/ricemath/ricemath-conv](https://github.com/ricemath/ricemath-conv).
Report problems at [the issue list](https://github.com/ricemath/ricemath-conv/issues).

## Licence

`MIT OR Apache-2.0`

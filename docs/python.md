# Python package

## Status

The package `ricemath_conv` in `python/` is not published. There is no wheel and no upload to PyPI.
You use it from this repository.

## Why ctypes

The package uses only the Python standard library. It loads the C library of `capi/` with `ctypes`
and adds no compiled Python extension. One table of the C prototypes in `python/ricemath_conv/_native.py`
gives every function, so the Python names follow the C names without the prefix `rm_conv_`.

## Setup

1. Build the C library: `cargo build --release -p ricemath-conv-capi`. This makes
   `target/release/libricemath_conv_capi.so` (or the `.dylib` or `.dll` of your platform).
2. Put the package on the path: `PYTHONPATH=python`.
3. If the library is not in `target/release`, set `RICEMATH_CONV_LIB` to the full path of the library.
   If the library is not found, the import fails with `LibraryNotFoundError`.

## API

Each public function has a `_f32` form for `float` buffers. Input samples are sequences of numbers.
Output and scratch buffers are writable buffers of the same sample type (`array.array("d")` for f64,
`array.array("f")` for f32). A sample function returns the number of values it wrote. A length
function returns the length. Failed calls raise an error class.

| Python function | C function | Result |
| --- | --- | --- |
| `output_len`, `output_len_f32` | `rm_conv_output_len`, `rm_conv_output_len_f32` | `int` |
| `fft_len`, `fft_len_f32` | `rm_conv_fft_len`, `rm_conv_fft_len_f32` | `int` |
| `fft_scratch_len`, `fft_scratch_len_f32` | `rm_conv_fft_scratch_len`, `rm_conv_fft_scratch_len_f32` | `int` |
| `oa_block_len`, `oa_block_len_f32` | `rm_conv_oa_block_len`, `rm_conv_oa_block_len_f32` | `int` |
| `oa_scratch_len`, `oa_scratch_len_f32` | `rm_conv_oa_scratch_len`, `rm_conv_oa_scratch_len_f32` | `int` |
| `stream_scratch_len`, `stream_scratch_len_f32` | `rm_conv_stream_scratch_len`, `rm_conv_stream_scratch_len_f32` | `int` |
| `wiener_scratch_len`, `wiener_scratch_len_f32` | `rm_conv_wiener_scratch_len`, `rm_conv_wiener_scratch_len_f32` | `int` |
| `method_cost`, `method_cost_f32` | `rm_conv_method_cost`, `rm_conv_method_cost_f32` | `int` (the cost) |
| `choose_method`, `choose_method_f32` | `rm_conv_choose_method`, `rm_conv_choose_method_f32` | `int` (method code) |
| `circular_convolve`, `circular_convolve_f32` | `rm_conv_circular_convolve`, `rm_conv_circular_convolve_f32` | count written |
| `circular_correlate`, `circular_correlate_f32` | `rm_conv_circular_correlate`, `rm_conv_circular_correlate_f32` | count written |
| `circular_convolve_2d`, `circular_convolve_2d_f32` | `rm_conv_circular_convolve_2d`, `rm_conv_circular_convolve_2d_f32` | count written |
| `circular_correlate_2d`, `circular_correlate_2d_f32` | `rm_conv_circular_correlate_2d`, `rm_conv_circular_correlate_2d_f32` | count written |
| `convolve`, `convolve_f32` | `rm_conv_convolve`, `rm_conv_convolve_f32` | count written |
| `correlate`, `correlate_f32` | `rm_conv_correlate`, `rm_conv_correlate_f32` | count written |
| `fftconvolve`, `fftconvolve_f32` | `rm_conv_fftconvolve`, `rm_conv_fftconvolve_f32` | count written |
| `fftcorrelate`, `fftcorrelate_f32` | `rm_conv_fftcorrelate`, `rm_conv_fftcorrelate_f32` | count written |
| `oaconvolve`, `oaconvolve_f32` | `rm_conv_oaconvolve`, `rm_conv_oaconvolve_f32` | count written |
| `oacorrelate`, `oacorrelate_f32` | `rm_conv_oacorrelate`, `rm_conv_oacorrelate_f32` | count written |
| `convolve_auto`, `convolve_auto_f32` | `rm_conv_convolve_auto`, `rm_conv_convolve_auto_f32` | count written |
| `correlate_auto`, `correlate_auto_f32` | `rm_conv_correlate_auto`, `rm_conv_correlate_auto_f32` | count written |
| `convolve_batch`, `convolve_batch_f32` | `rm_conv_convolve_batch`, `rm_conv_convolve_batch_f32` | count written |
| `correlate_batch`, `correlate_batch_f32` | `rm_conv_correlate_batch`, `rm_conv_correlate_batch_f32` | count written |
| `convolve_axis`, `convolve_axis_f32` | `rm_conv_convolve_axis`, `rm_conv_convolve_axis_f32` | count written |
| `correlate_axis`, `correlate_axis_f32` | `rm_conv_correlate_axis`, `rm_conv_correlate_axis_f32` | count written |
| `overlap_save`, `overlap_save_f32` | `rm_conv_overlap_save`, `rm_conv_overlap_save_f32` | count written |
| `direct_fir`, `direct_fir_f32` | `rm_conv_direct_fir`, `rm_conv_direct_fir_f32` | count written |
| `wiener_deconvolve`, `wiener_deconvolve_f32` | `rm_conv_wiener_deconvolve`, `rm_conv_wiener_deconvolve_f32` | count written |
| `wiener_deconvolve_nsr`, `wiener_deconvolve_nsr_f32` | `rm_conv_wiener_deconvolve_nsr`, `rm_conv_wiener_deconvolve_nsr_f32` | count written |
| `tikhonov_gcv`, `tikhonov_gcv_f32` | `rm_conv_tikhonov_gcv`, `rm_conv_tikhonov_gcv_f32` | count written |
| `richardson_lucy`, `richardson_lucy_f32` | `rm_conv_richardson_lucy`, `rm_conv_richardson_lucy_f32` | count written |

Other public names:

| Name | Meaning |
| --- | --- |
| `Mode` | `IntEnum`: `FULL` 0, `SAME` 1, `VALID` 2 |
| `Method` | `IntEnum`: `DIRECT` 0, `FFT` 1, `OVERLAP_ADD` 2 |
| `Complex` | A complex sample with the fields `re` and `im` |
| `__version__` | The version text of the C library (`rm_conv_version`) |
| `LibraryNotFoundError` | An `OSError`: the C library is not found |
| `ConvError` | The base class of the errors of a failed call |
| `InvalidInputError` | Kind 1, also a `ValueError` |
| `NoValueError` | Kind 2, also an `ArithmeticError` |
| `NullPointerError` | Kind 3, also a `ValueError` |
| `PanicError` | Kind 4, also a `RuntimeError` |
| `UnknownConvError` | Kind 5 or any other kind |

An error has these fields: `status` (the code of the C call), `kind`, `kind_name`, `name` (the field
that failed), `reason`, `position` (the position of the argument, or `None`), and `expected`, `found`,
`index`, `expected_value`, `found_value` (each `None` when the C library did not set it).

## Threads

The C library has no state. Each call makes its own `detail` struct, and ctypes releases the
interpreter lock during a foreign call, so calls from different threads run at the same time. Do not
share one output, scratch or history buffer between threads. `python/tests/test_threads.py` runs every
function of the fixture results from 8 threads, 4 times, and compares each result with the serial run.

## Equal bits

The package copies the result of the C library and does not change it. For the same input, a value
has the same bits as the Rust core, and an error has the same kind and the same field name.
`python/tests/test_replay.py` replays every fixture row and compares the hex words of the results.

## Example

`python/examples/example.py` makes the same calls as `capi/examples/example.c` and writes the same
lines. `python/tests/test_example.py` runs it and compares its output with the block below, and the
block with the C example block of [c-api.md](c-api.md).

<!-- expected output of python/examples/example.py -->
```text
version 0.1.0
convolve code 0
convolve: 0.5 1.25 2 2.75 1
fftconvolve code 0
fftconvolve: 0.5 1.25 2 2.75 1
circular_correlate code 0
circular_correlate: 1 1.75 2.5 2.25
convolve_f32 code 0: 0.75 1.4375 2.0625 0.4375
output_len code 769
kind 1 (invalid_input), position 2
field 'mode', reason 'must be 0, 1 or 2'
```

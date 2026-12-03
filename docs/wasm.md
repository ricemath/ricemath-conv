# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module `wasm/`: plain C ABI, calls of 31 functions, this document | done |
| 2 | JavaScript wrapper | not started |
| 3 | Gate step: types check and fixture replay | not started |
| 4 | Document and example | not started |

## Module ABI

The module `wasm/` (crate `ricemath-conv-wasm`, not published) has no import and no wasm-bindgen.
All numbers travel as `f64`. The `f32` call rounds each float argument to `f32`. An integer wider
than 53 bits travels as its bit pattern in an `f64` slot (`f64::from_bits`); the wrapper gives a
`BigInt` for it. An index or length must be an exact integer from 0 to 2^53.

### Exports

| Export | Meaning |
| --- | --- |
| `rm_conv_wasm_args(count) -> u32` | Size the argument list to `count` values; returns its address (0 above 16777216). |
| `rm_conv_wasm_call(function) -> i32` | Call with `f64`; returns the status. |
| `rm_conv_wasm_call_f32(function) -> i32` | Call with arguments rounded to `f32`; returns the status. |
| `rm_conv_wasm_result_ptr() -> u32` | Address of the result list (`f64` values). |
| `rm_conv_wasm_result_len() -> u32` | Number of result values. |
| `rm_conv_wasm_error_ptr() -> u32` | Address of the error record. |
| `rm_conv_wasm_function_count() -> u32` | 31. |
| `rm_conv_wasm_function_name(function) -> u32` | Address of a NUL-terminated name (0 if unknown). |
| `rm_conv_wasm_status_name(status) -> u32` | Address of a NUL-terminated status name. |
| `rm_conv_wasm_version() -> u32` | Address of the NUL-terminated version. |

### Call order

1. `rm_conv_wasm_args(count)`; write `count` `f64` values at the address (read the address again
   after any later call: the memory can move).
2. `rm_conv_wasm_call(function)` or `rm_conv_wasm_call_f32(function)`.
3. Read the status. On 0 read `rm_conv_wasm_result_len()` values at `rm_conv_wasm_result_ptr()`.
   On any other status the result list is empty and the error record is set.

### Record layout

The error record is `RmConvErrorDetail` of the C library `capi/` (see `docs/c-api.md`): `code`
(i32), `set` (u32), `expected`, `found`, `index` (u64), `expected_value`, `found_value` (f64),
`field` (32 bytes) and `reason` (128 bytes), both NUL-terminated.

### Status codes

0 success; 1 `invalid_input`; 2 `no_value` (the C code of the core error); 100 `bad_call`
(wrong argument count, unknown function number, bad mode, flag or index, or a list above
16777216 values).

### Functions

The buffers `out`, `scratch`, `lane` and `history` are made inside the module from the core length
helpers; the list holds inputs only. Order of an argument list: first the non-slice arguments in
the Rust order, then the length of every slice except the last, then the slices in order. `mode` is
0, 1, 2 (full, same, valid); `method` is 0, 1, 2 (direct, fft, overlap-add); `complex` and `finite`
are 0 or 1. The result of a convolution is the written part of `out`.

| No. | Function | Argument list | Result |
| --- | --- | --- | --- |
| 0 | `fft_len` | nx, nk | length |
| 1 | `fft_scratch_len` | nx, nk | length |
| 2 | `oa_block_len` | nx, nk | length |
| 3 | `oa_scratch_len` | nx, nk | length |
| 4 | `stream_scratch_len` | nk, block | length |
| 5 | `wiener_scratch_len` | ny | length |
| 6 | `circular_convolve` | nx, x, k | out |
| 7 | `circular_correlate` | nx, x, k | out |
| 8 | `circular_convolve_2d` | rows, k_rows, nx, x, k | out |
| 9 | `circular_correlate_2d` | rows, k_rows, nx, x, k | out |
| 10 | `convolve` | mode, nx, x, k | out |
| 11 | `correlate` | mode, nx, x, k | out |
| 12 | `fftconvolve` | mode, nx, x, k | out |
| 13 | `fftcorrelate` | mode, nx, x, k | out |
| 14 | `output_len` | nx, nk, mode | length |
| 15 | `method_cost` | method, nx, nk, complex | cost |
| 16 | `choose_method` | nx, nk, complex, finite | method |
| 17 | `oaconvolve` | mode, nx, x, k | out |
| 18 | `oacorrelate` | mode, nx, x, k | out |
| 19 | `convolve_auto` | mode, nx, x, k | out |
| 20 | `correlate_auto` | mode, nx, x, k | out |
| 21 | `convolve_batch` | mode, nx, nlens, x, lens, k | out |
| 22 | `correlate_batch` | mode, nx, nlens, x, lens, k | out |
| 23 | `convolve_axis` | rows, cols, axis, mode, nx, x, k | out |
| 24 | `correlate_axis` | rows, cols, axis, mode, nx, x, k | out |
| 25 | `overlap_save` | block, nx, x, k | out |
| 26 | `direct_fir` | nx, x, k | out |
| 27 | `wiener_deconvolve` | snr, ny, y, k | out |
| 28 | `wiener_deconvolve_nsr` | ny, nk, y, k, nsr | out |
| 29 | `tikhonov_gcv` | lambda, ny, y, k | one value |
| 30 | `richardson_lucy` | iterations, ny, y, k | out |

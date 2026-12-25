# Resampling in Rust: signatures for the other languages

Module `ricemath_conv::resample` (`src/resample.rs`, spec `spec/resample.yaml`, tests
`tests/resample.rs`, reference values `tests/data/resample.tsv` from
`tools/oracle/gen_resample.py`). Real samples only (`f32`, `f64`), no allocation, errors as
`Error::InvalidInput { name, .. }` or `Error::NoValue`. Now in `capi/` (`rm_conv_*`, `double` and
`float`), C#, Java and Python (ctypes), Perl and R. Not yet in the other languages.

```text
pub fn upfirdn_len(nx: usize, nh: usize, up: usize, down: usize) -> Result<usize, Error>
pub fn upfirdn<T: Float>(x: &[T], h: &[T], up: usize, down: usize, out: &mut [T]) -> Result<usize, Error>
pub fn upfirdn_u<T: Float>(x: &[T], h: &[T], up: usize, down: usize, std_dev: &[T], out: &mut [T], out_std: &mut [T]) -> Result<usize, Error>
pub fn resample_poly_len(nx: usize, up: usize, down: usize) -> Result<usize, Error>
pub fn kaiser_filter_len(up: usize, down: usize, half_width: usize) -> Result<usize, Error>
pub fn kaiser_lowpass<T: Float>(up: usize, down: usize, half_width: usize, beta: T, h: &mut [T]) -> Result<usize, Error>
pub fn resample_poly<T: Float>(x: &[T], up: usize, down: usize, h: &[T], out: &mut [T]) -> Result<usize, Error>
pub fn resample_poly_u<T: Float>(x: &[T], up: usize, down: usize, h: &[T], std_dev: &[T], out: &mut [T], out_std: &mut [T]) -> Result<usize, Error>
pub fn resample_poly_kaiser<T: Float>(x: &[T], up: usize, down: usize, half_width: usize, beta: T, out: &mut [T], filter: &mut [T]) -> Result<usize, Error>
pub fn resample_fourier<T: Float>(x: &[T], out: &mut [T]) -> Result<usize, Error>
pub fn resample_fourier_u<T: Float>(x: &[T], std_dev: &[T], out: &mut [T], out_std: &mut [T]) -> Result<usize, Error>
```

## Choices

- Polyphase: the ratio is divided by its gcd; `h` has an odd length `L`, delay `D = (L-1)/2`
  is removed, `y[n] = sum_i x[i] h[n down + D - i up]`, length `ceil(nx up / down)`.
- Kaiser design: `L = 2 half_width m + 1`, `m = max(up, down)` (reduced), gain `up`, `beta` in
  `0..=100`. The caller gives `beta`; no fitted formula from an attenuation is used.
- Fourier: bins `|k| < min(n, m)/2`; Nyquist bin of an even shorter length split in two when
  `m > n`, added when `m < n`. Up and back returns the input, also for an even length.
  Cost `n m` (no FFT), any length, no work memory.
- Edge region: `ceil(D / down)` output samples at each end of the polyphase output.

## Measured accuracy (tests)

- `upfirdn`: bit equal to exact arithmetic (dyadic inputs), `f64` and `f32`.
- Kaiser filter: within 1e-14 of mpmath (60 digits). Polyphase: within 1e-13 of
  `sum |x| sum |h|`. Fourier: within 1e-13 of `sum |x|`. `_u` values: within 1e-13.
- A sine at 0.05 cycles per sample, ratio 3/2, `half_width = 10`, `beta = 8`: error below 1e-3
  outside the edge region.

## Left out, with the reason

- Complex samples: not written (the `uncertainty` module is real only as well).
- `_u` with an uncertain filter, and a `_u` for `kaiser_lowpass`: a design has no useful
  first-order rule here; the filter is treated as exact.
- A formula that picks `beta` from an attenuation in dB: it holds fitted constants that cannot be
  derived here; the caller gives `beta`.
- FFT-based Fourier resampling for power-of-two lengths: not needed for the contract; the direct
  form works for every length.
- `PLAN.md`: the "Later" list names no resampling item, so nothing was removed there.
- Language pages: `tools/check_pages.py` lists the new names in `PENDING_PORTS`; each language row
  removes its names from that list when it adds the function to its page.

- Languages with these functions now: Go (`go/resample.go`), Ada (`ada/src/ricemath_conv-resample.ads`). Fortran and COBOL (C ABI: `fortran/src/ricemath_conv_c.f90`, `cobol/copy/RMCONV-CALLS.cpy`; made by `tools/gen_resample_lang.py`). MATLAB and Octave (`matlab/generated`, made by `tools/matlab/gen_mex.py`; `double` and `single`) and the Excel XLL (`excel-xll/src/resample.inc`; `double` only, `resample_poly_kaiser` returns the values and not the filter). WebAssembly and Excel (the Office.js add-in): not yet.

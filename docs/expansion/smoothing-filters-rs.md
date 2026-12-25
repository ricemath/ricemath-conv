# Smoothing filters in Rust: signatures for the other languages

Module `ricemath_conv::smoothing` (`src/smoothing.rs`, spec `spec/smoothing.yaml`, tests
`tests/smoothing.rs`, reference values `tests/data/smoothing.tsv` from
`tools/oracle/gen_smoothing.py`). Real samples only (`f32`, `f64`), no allocation, errors as
`Error::InvalidInput { name, .. }` or `Error::NoValue`. Now in `capi/` (`rm_conv_*`, `double` and
`float`), C#, Java and Python (ctypes), Perl and R. Not yet in the other languages.

```text
pub enum Edge { Reflect, Nearest, Constant, Periodic, Polynomial }   // Polynomial: Savitzky-Golay only
pub struct SavgolSpec<T> { pub window: usize, pub degree: usize, pub deriv: usize, pub delta: T }
pub struct GaussianSpec<T, const N: usize> { pub sigma: [T; N], pub order: [usize; N], pub truncate: T }

pub fn savgol_coeffs_work_len(window: usize, degree: usize) -> Result<usize, Error>
pub fn savgol_filter_work_len(window: usize, degree: usize) -> Result<usize, Error>
pub fn savgol_coeffs<T: Float>(window: usize, degree: usize, deriv: usize, delta: T, coeffs: &mut [T], work: &mut [f64]) -> Result<usize, Error>
pub fn savgol_filter<T: Float>(x: &[T], spec: &SavgolSpec<T>, edge: Edge, cval: T, out: &mut [T], work: &mut [f64]) -> Result<usize, Error>
pub fn savgol_filter_u<T: Float>(x: &[T], spec: &SavgolSpec<T>, edge: Edge, cval: T, std_dev: &[T], out: &mut [T], out_std: &mut [T], work: &mut [f64]) -> Result<usize, Error>
pub fn gaussian_kernel_len<T: Float>(sigma: T, truncate: T) -> Result<usize, Error>
pub fn gaussian_kernel<T: Float>(sigma: T, order: usize, truncate: T, kernel: &mut [T]) -> Result<usize, Error>
pub fn gaussian_filter_1d<T: Float>(x: &[T], sigma: T, order: usize, truncate: T, edge: Edge, cval: T, kernel: &mut [T], out: &mut [T]) -> Result<usize, Error>
pub fn gaussian_filter_1d_u<T: Float>(x: &[T], spec: &GaussianSpec<T, 1>, edge: Edge, cval: T, std_dev: &[T], kernel: &mut [T], out: &mut [T], out_std: &mut [T]) -> Result<usize, Error>
pub fn gaussian_filter_2d<T: Float>(x: &[T], shape: [usize; 2], spec: &GaussianSpec<T, 2>, edge: Edge, cval: T, kernel: &mut [T], work: &mut [T], out: &mut [T]) -> Result<usize, Error>
pub fn gaussian_filter_3d<T: Float>(x: &[T], shape: [usize; 3], spec: &GaussianSpec<T, 3>, edge: Edge, cval: T, kernel: &mut [T], work: &mut [T], out: &mut [T]) -> Result<usize, Error>
```

## Choices

- Savitzky-Golay: odd `window`, `degree < window`, `deriv <= degree`. The weights come from
  discrete orthogonal polynomials (three-term recurrence), so no matrix is solved. Work memory is
  `f64`: `savgol_coeffs_work_len = window + 6 (degree + 1)`, `savgol_filter_work_len = 2 window +
  6 (degree + 1)`. `coeffs[t]` is the weight of offset `t - window / 2`; output
  `y[n] = sum_t coeffs[t] x[n + t - window / 2]`. `delta` divides the derivative by `delta^deriv`.
- `Edge::Polynomial`: the first and last `window / 2` outputs use the polynomial fitted to the first
  (last) `window` samples (needs `x.len() >= window`). Gaussian filters answer `edge` for it.
- Edge modes: `Reflect` is `d c b a | a b c d | d c b a`; `Nearest` repeats the end sample;
  `Constant` reads `cval`; `Periodic` repeats the signal. Windows longer than the signal work.
- Gaussian: radius `ceil(truncate sigma)`, taps `g/S`, `-(i/sigma^2) g/S`,
  `(i^2/sigma^4 - 1/sigma^2) g/S` with `S` the sum of the plain Gaussian. Orders 1 and 2 are
  sampled, not corrected. Output `y[n] = sum_i k(i) x[n - i]`.
- 2-D and 3-D: one 1-D pass along each axis, last axis first, row-major data. `Constant` applies
  `cval` in each pass, so use `cval = 0` when the result must equal the direct sum.
- `_u`: exact first-order variance for independent errors; a sample used twice by an edge mode
  counts with the sum of its weights; `cval` has no error.

## Measured accuracy (tests)

- Savitzky-Golay weights: within 1e-13 of exact rational least squares (`f64`), 1e-5 (`f32`).
  Filter in each edge mode: within 1e-12 of the explicit exact sum.
- A cubic and its first and second derivative, with `Edge::Polynomial`, including the ends:
  within 1e-9 (window 7, degree 3, `delta` 0.25).
- Gaussian kernels: within 1e-14 of mpmath (60 digits); order 0 taps add up to 1 within 1e-15.
  1-D filters: within 1e-13. 2-D and 3-D: within 1e-13 of the mpmath direct product-kernel sum and
  within 1e-12 of a direct sum written in the test.
- A ramp with order 1, `sigma = 2`, `truncate = 6`: slope within 1e-6 of 1 inside the signal
  (with `truncate = 4` the error is about 3e-4, the truncated tail).
- `_u` values: within 1e-13 of exact effective-weight variances.

## Left out, with the reason

- `_u` for `savgol_coeffs`, `gaussian_kernel` and the length helpers: they are designs or counts,
  not maps of data.
- `_u` for `gaussian_filter_2d` and `gaussian_filter_3d`: an edge mode uses one sample in many
  taps, so the exact variance needs the summed weight of each source sample for every output (memory
  the size of the array for each output). Use the 1-D `_u` along an axis, or the 1-D function on
  unit impulses, when it is needed.
- Complex samples: not written (like the `resample` and `uncertainty` modules).
- Savitzky-Golay in 2-D or 3-D: not asked.
- A kernel correction that makes the sums of orders 1 and 2 exactly 0 and 0: it would change the
  slope of a ramp; the plain sampled derivative is kept.
- Language pages: `tools/check_pages.py` lists the new names in `PENDING_PORTS`; each language row
  removes its names from that list when it adds the function to its page.
- `PLAN.md`: the "Later" list has no item named smoothing, so no item was removed; a line was added
  to the done list instead.

- Languages with these functions now: Go (`go/smoothing.go`; `GaussianSpec` holds slices, one value for each axis), Ada (`ada/src/ricemath_conv-smoothing.ads`; `Delta` is `Spacing`, `Constant` is `Constant_Edge`, reserved words). Fortran and COBOL (C ABI: `fortran/src/ricemath_conv_c.f90`, `cobol/copy/RMCONV-CALLS.cpy`; made by `tools/gen_resample_lang.py`). MATLAB and Octave (`matlab/generated`, made by `tools/matlab/gen_mex.py`; `double` and `single`) and the Excel XLL (`excel-xll/src/resample.inc`; `double` only, `resample_poly_kaiser` returns the values and not the filter). WebAssembly and Excel (the Office.js add-in): not yet.

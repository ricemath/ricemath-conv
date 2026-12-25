# Peak finding and areas in Rust: signatures for the other languages

Module `ricemath_conv::peaks` (`src/peaks.rs`, spec `spec/peaks.yaml`, tests `tests/peaks.rs`,
reference values `tests/data/peaks.tsv` from `tools/oracle/gen_peaks.py`). Real samples only (`f32`,
`f64`), no allocation (the caller gives `peaks` and `work`), errors as `Error::InvalidInput { name, .. }`
or `Error::NoValue`. Also in Go (`go/peaks.go`), Ada (`ricemath_conv-peaks`), WebAssembly and JavaScript (`wasm/src/peaks.rs`) and the Excel add-in; also in the C library (`capi/`) C# (`csharp/`), Java (`java/`) and Python (`python/`); Perl, MATLAB and Octave, R, Fortran, COBOL and the XLL do not have them yet. Units: `x` unit for positions, widths and
distances; `y` unit for heights and prominences; areas in `x` unit times `y` unit; resolution and
signal-to-noise ratio have no unit. The definitions are in the module doc of `src/peaks.rs` and in
`docs/pages/functions.md`.

```text
pub struct Peak<T> { index: usize, position: T, height: T, fit_height: T, prominence: T, left_base: usize, right_base: usize, width: T, left_x: T, right_x: T }
pub struct PeakLimits<T> { min_height: Option<T>, min_prominence: Option<T>, min_distance: Option<T>, min_width: Option<T>, width_fraction: T }
pub fn find_peaks_work_len(n: usize) -> Result<usize, Error>
pub fn find_peaks<T: Float>(x: &[T], y: &[T], limits: &PeakLimits<T>, peaks: &mut [Peak<T>], work: &mut [usize]) -> Result<usize, Error>
pub fn peak_area<T: Float>(x: &[T], y: &[T], lo: T, hi: T) -> Result<T, Error>
pub fn peak_area_baseline<T: Float>(x: &[T], y: &[T], lo: T, hi: T) -> Result<T, Error>
pub fn peak_area_u<T: Float>(x: &[T], y: &[T], std_y: &[T], lo: T, hi: T) -> Result<(T, T), Error>
pub fn peak_area_baseline_u<T: Float>(x: &[T], y: &[T], std_y: &[T], lo: T, hi: T) -> Result<(T, T), Error>
pub fn peak_resolution<T: Float>(a: &Peak<T>, b: &Peak<T>) -> Result<T, Error>
pub fn peak_resolution_u<T: Float>(a: &Peak<T>, b: &Peak<T>, std_position: [T; 2], std_width: [T; 2]) -> Result<(T, T), Error>
pub fn noise_std<T: Float>(y: &[T]) -> Result<T, Error>
pub fn peak_snr<T: Float>(peak: &Peak<T>, noise: T) -> Result<T, Error>
pub fn peak_snr_u<T: Float>(peak: &Peak<T>, noise: T, std_prominence: T, std_noise: T) -> Result<(T, T), Error>
```

`find_peaks` returns the number of peaks written (at most `peaks.len()`); `PeakLimits::default()` sets no
limit and the half height.

## Choices

- A peak has a lower sample on each side; a flat top is one peak (lower middle index, middle position);
  the first and last sample are never peaks; a flat curve and a curve with a NaN (error on `y`) give no
  peak.
- Position: parabola through three samples (exact for uneven steps). Prominence: nearest higher sample on
  each side. Width: linear interpolation at `height - fraction * prominence`.
- Area: trapezoid rule on the piecewise-linear curve, cut at `lo` and `hi` by interpolation; the baseline
  form subtracts the chord between the curve values at `lo` and `hi`.
- Resolution `R = |x_b - x_a| / ((w_a + w_b) / 2)`; `S/N = prominence / sigma`, `sigma` from `noise_std`
  (divisor `n - 1`).
- No fitted constant and no default tuning value is used; the caller gives every limit. Sources:
  `read: none`, `locator: missing`.

## Measured accuracy (tests in `tests/peaks.rs`)

- Triangle, parabola, multi-peak table, areas, resolution, noise, S/N against exact `Fraction` values
  (direct search over all pairs for prominence): within 1e-12.
- Sampled Gaussian against the closed forms (mpmath, 60 digits): position within 1e-4, height within 1e-5,
  area within 1e-8 (the stated sampling error).
- Area uncertainty against a perturbation sum: within 1e-9. `f32` follows `f64` within 1e-4.

## Left out, with the reason

- `find_peaks_u`: the position, prominence and width depend on which samples are neighbours; a first-order
  rule is not useful and the result changes in steps. Use `peak_resolution_u`, `peak_snr_u` and the area
  `_u` forms, which are linear or smooth.
- Fitting of peak shapes: not part of this task.
- `capi/` and the other language folders: later tasks.

# Baseline correction in Rust: signatures for the other languages

Module `ricemath_conv::baseline` (`src/baseline.rs`, spec `spec/baseline.yaml`, tests
`tests/baseline.rs`, reference values `tests/data/baseline.tsv` from `tools/oracle/gen_baseline.py`).
Real samples only (`f32`, `f64`), no allocation, errors as `Error::InvalidInput { name, .. }` or
`Error::NoValue`. Also in Go (`go/baseline.go`), Ada (`ricemath_conv-baseline`), WebAssembly and JavaScript and the Excel add-in; also in the C library (`capi/`) C# (`csharp/`), Java (`java/`) and Python (`python/`); Perl, MATLAB and Octave, R, Fortran, COBOL and the XLL do not have them yet. The corrected curve is `y - baseline`.
Every function returns a count (`n`, or the number of solves for `baseline_asls`).

```text
pub const MAX_DEGREE: usize = 8
pub fn baseline_two_ranges<T: Float>(x: &[T], y: &[T], left: [T; 2], right: [T; 2], baseline: &mut [T], corrected: &mut [T]) -> Result<usize, Error>
pub fn baseline_polynomial<T: Float>(x: &[T], y: &[T], degree: usize, clips: usize, baseline: &mut [T], corrected: &mut [T]) -> Result<usize, Error>
pub fn baseline_asls_work_len(n: usize) -> Result<usize, Error>
pub fn baseline_asls<T: Float>(y: &[T], lambda: T, p: T, max_iter: usize, tol: T, baseline: &mut [T], corrected: &mut [T], work: &mut [f64]) -> Result<usize, Error>
pub fn baseline_blank<T: Float>(y: &[T], blank: &[T], scale: T, baseline: &mut [T], corrected: &mut [T]) -> Result<usize, Error>
pub fn baseline_blank_u<T: Float>(y: &[T], blank: &[T], scale: T, std_y: &[T], std_blank: &[T], baseline: &mut [T], corrected: &mut [T], out_std: &mut [T]) -> Result<usize, Error>
```

## Choices

- A baseline choice changes the peak area; the docs say so for each function.
- Two ranges: ranges are `[low, high]` with the ends included; least-squares line through the points
  inside; needs at least 2 points with two different `x`.
- Polynomial: degree 0 to 8 and less than `n`; Chebyshev basis on `x` mapped to `[-1, 1]`; `clips`
  rounds of `y' = min(y, fit)`.
- Penalized: `(W + lambda D^T D) z = W y`, `w = p` above the baseline and `1 - p` elsewhere, five-diagonal
  `L D L^T` solve in `work` (`6 n` `f64`, from `baseline_asls_work_len`). Stop when the largest change of
  `z` is at most `tol max|y|`. No convergence in `max_iter` solves gives `Error::NoValue`, and the last
  iterate stays in the outputs; never a silent result.
- Blank: `baseline = scale * blank`.
- The caller gives every tuning value; the crate has no default and no fitted constant.

## Measured accuracy (tests in `tests/baseline.rs`)

- Line through two ranges against exact `Fraction` least squares: within 1e-12; a straight line is
  removed within 1e-12.
- Clipped polynomial against exact least squares: within 1e-8; a polynomial background of degree 0 to
  5 with no peak is returned within 1e-8.
- Penalized solve against a dense mpmath solve (60 digits) with the same weights: within 1e-8; `f32`
  follows `f64` within 1e-3.
- Blank and its uncertainty against the formula: within 1e-12.
- One invalid input for each limited argument gives an error naming the argument.

## Left out

- `_u` forms for `baseline_two_ranges`, `baseline_polynomial` and `baseline_asls`: the polynomial and
  the penalized fits change their weights with the data (clipping, asymmetric weights), so the map is
  not linear and no useful first-order rule exists. The two-range line is linear in `y` only for fixed
  ranges; its `_u` form is left for a later row. Only `baseline_blank_u` is added.
- Iterative methods other than the penalized one (for example morphological baselines): not in the
  work list.

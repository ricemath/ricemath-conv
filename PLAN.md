# PLAN: ricemath-conv

Status: all rows of release 0.1 are done. The owner decides and then publishes (decision D-6: 0.1.0
or a 0.0.x seed number); see `docs/release-checklist-0.1.md`. Nothing is published; the crate has
`publish = false`.

Plan row: SPEC-P03 (`ricemathplan/projects/P03-conv.md`), the spectral shelf seed (file 27 section 5):
"Correct, fast linear convolution and correlation for 1-3 D, with automatic method choice, and
regularized deconvolution". Size M. Neighbours: P00 (test kit: fixture schema, edge inputs), P01
(spectral core: N-d FFT on ndarray, plan cache), P02 (chirp-z). This crate takes no scope of P01 or
P02: its FFT is private and serves the convolution only.

## Why the crate is worth it (risk and overlap notes of the plan row)

1. Rust has no maintained crate with the scientific modes `full`, `same`, `valid`, correlation, an
   automatic method choice and Wiener deconvolution (the scan names only `fft-convolver`: real-time audio).
2. `no_std`, no allocation, caller buffers, a deterministic method choice and the same bits on every
   platform: reproducible fits (the HEP need of the plan row), embedded and WASM use.
3. Every function is checked against mpmath, exact rational sums and scipy.signal, with an
   elementwise bound for the direct sums and a stated norm bound for the FFT methods.
4. Risk R1-7 (upstream to rustfft instead): this crate does not compete with an FFT crate; it
   uses a small private FFT, so it has no dependency (offline gate) and can switch later.
5. Release 0.1 is small but useful alone: 1-D convolution and correlation by four methods,
   circular convolution and Wiener deconvolution. N-d, batches and the NTT path wait for 0.2.

## Scope of release 0.1 (decisions the owner can change)

| Module | Functions | Row |
|---|---|---|
| `mode` | `Mode`, `Method`; `output_len`, `fft_len`, `fft_scratch_len`, `oa_block_len`, `oa_scratch_len`, `stream_scratch_len`, `wiener_scratch_len` | seed |
| `direct` | `convolve`, `correlate` | seed |
| `fftconv` | `fftconvolve`, `fftcorrelate` | seed |
| `circular` | `circular_convolve`, `circular_correlate` | CIRCULAR |
| `overlap_add` | `oaconvolve`, `oacorrelate` | OVERLAP-ADD |
| `stream` | type `OverlapSave` (`new`, `process`, `flush`); `overlap_save` | STREAM-OVERLAP-SAVE |
| `method` | `method_cost`, `choose_method` | CHOOSE-METHOD |
| `wiener` | `wiener_deconvolve` | WIENER-DECONVOLUTION |
| `auto` | `convolve_auto`, `correlate_auto` | AUTO-METHOD |

Decisions:

- D-1. 1-D only. N-d, axes, batched and jagged signals, the NTT exact path, Tikhonov with GCV and
  Richardson-Lucy are release 0.2 (section "Later").
- D-2. Mode `valid` with a kernel longer than the signal is `Error::InvalidInput` (name `k`). The
  inputs are not swapped: a swap changes the meaning of a correlation, and an error is visible.
- D-3. Mode `same`: `x.len()` outputs from full output `(k.len() - 1) / 2` (scipy.signal centring),
  also when the kernel is longer than the signal.
- D-4. Non-finite input: the direct methods keep NaN and inf local (IEEE arithmetic of each term).
  The FFT methods (`fftconvolve`, `oaconvolve`) set every output to NaN when one input sample is
  not finite (an exact rule, not a side effect). `auto` takes the direct method when an input is not
  finite. The stream object and Wiener deconvolution do not check (stated in their docs).
- D-5. Results are not checked for overflow: a sum that overflows gives an infinite output.
- D-6. Version: the seed is `0.0.0`; the release row sets `0.1.0` (file 27 names `0.0.x` for a
  name-holding seed: the owner decides the number on registration day).
- D-7. A real `S` uses the complex FFT (no real-input packing in 0.1).

## Design points

- G1. Float: the sealed trait `Float` (`src/float.rs`) for `f32` and `f64`; `sqrt` and `hypot`
  through `libm`. Twiddles in `f64` by `libm::sin` and `libm::cos` of each index, rounded to the type.
- G2. Samples: the sealed trait `Sample` for `f32`, `f64`, `Complex<f32>`, `Complex<f64>`; one
  generic function serves all four. `Complex` products are `(ac - bd, ad + bc)`, no fused multiply-add.
- G3. Errors: `Error::InvalidInput { name, reason }` (the first bad argument in the order of the
  signature: `x`, `k`, the mode rule as `k`, `block`, `snr`, `out`, `scratch`, `history`; the length
  helpers use `nx`, `nk`, `ny`) and `Error::NoValue` (a length beyond `usize`). `#[non_exhaustive]`.
  `#![forbid(unsafe_code)]`; `no_std` without the default feature `std`; no allocation.
- G4. Buffers: every function writes `out[..n]` and returns `n`; `out.len() >= n`. The FFT methods
  take `scratch: &mut [Complex<S::Real>]` of at least the helper length; its contents on return are
  not specified. Shared check: `crate::mode::check_linear`.
- G5. Lengths: `L = fft_len(nx, nk)` (next power of two `>= nx + nk - 1`, no wrap-around);
  overlap-add `N = min(L, next power of two >= 8 nk)`; stream `N = next power of two >= block + nk - 1`;
  scratch `2 n + n / 2` (two buffers and the twiddles). All checked.
- G6. FFT: private (`src/fft.rs`), iterative radix-2 decimation in time, in place, bit reversal,
  twiddle `w[j * n / m]` per stage; the inverse is not scaled (the caller multiplies by `1 / n`,
  exact). Helpers for the rows: `crate::fft::{twiddles, fft}`, `crate::fftconv::{split_scratch, load}`.
- G7. Direct sums: `j` ascending from 0, one product and one sum per term. Correlation:
  `correlate(x, k) = convolve(x, reverse(conj(k)))` (scipy.signal rule), the same bits.
- G8. Method choice: a stated cost model in real operations (direct 2 or 8 per product; 10 per
  butterfly, 6 per complex product), saturating `usize`, least cost, ties to the first of
  `Direct`, `Fft`, `OverlapAdd`. It is deterministic (no timing). It is not measured: plan
  milestone M3 (auto within 20 % of the best fixed method) is later work.

## Fixture layout

Float files (`values.tsv` f64 and complex f64, `values_f32.tsv` f32 and complex f32): columns
`function, case, kind, mode, param, x, k, out, error, o, tol, scale, xr`. `kind` is `r` (real) or
`c` (complex, re and im interleaved); `x` and `k` are exact values of the type (`empty` for none);
`param` is the block size (`overlap_save`) or `snr` (`wiener_deconvolve`); `out` is the length of the
output slice the test passes (one less than needed in the `InvalidInput:out` rows); `o` is the exact
value rounded to f64 (`nan`, `inf` where not finite); `tol` is `elem:K` or `norm:K`; `scale` is one
value per output (`elem`) or one value (`norm`); `xr` is route X or `-`.

`exact.tsv`: columns `function, args, error, value, x` (64-bit `usize`). `output_len`: `nx,nk,mode`;
`fft_len`, `fft_scratch_len`, `oa_block_len`, `oa_scratch_len`: `nx,nk`; `stream_scratch_len`:
`nk,block`; `wiener_scratch_len`: `ny`; `method_cost`: `method,nx,nk,complex` (method `direct`,
`fft`, `overlap_add`; complex 0 or 1); `choose_method`: `nx,nk,complex,finite`, value the method name.

The reader and the replay helper are in `tests/common/mod.rs` (trait `Run`, `Case`, `replay`).

## Sources and validation routes

- Route O: mpmath at 50 digits of the direct sums (gather form); Wiener: mpmath DFT sums at 60
  digits. Route S: exact `Fraction` sums (scatter form; circular kernel for the circular
  correlation); Wiener: the normal equation `(K* K + lambda) x = K* y` in the time domain. The
  generator stops when O and S differ by more than `1e-45` of the scale. Large cases (1500 x 100,
  1024 x 256, values on the grid `2^-11`): numpy int64 exact sums against `Fraction` sums.
- Analytic pairs (f64 grids, a check of the generator): `gauss(0.3) * gauss(0.4) dx = gauss(0.5)`
  within `1e-9` of the peak; exponential (mean 0.5) times `gauss(0.2)` gives the ex-Gaussian
  within `1e-2` of the peak (trapezoid weight 1/2 at t = 0; measured values in the header).
- Route X: scipy.signal `convolve`, `correlate`, `fftconvolve`, `oaconvolve` (methods `direct`,
  `fft`, `auto`), numpy.fft for the circular and Wiener rows, in the type, kept where they agree
  within 4 bounds. No independent package gives the cost model or most length helpers (`x = -`).
- Route P: the property tests of each test file (identity and shift kernels, commutativity,
  linearity, sum rule, correlation as convolution, NaN locality, method equality within the
  bound, stream equals one shot, deconvolution recovers a known signal).
- Bounds: `elem:K`: `|y_i - o_i| <= K (eps scale_i + tiny)`, `scale_i = sum |k_j| |x_i-j|`,
  `K = 2 (terms + 2)` rounded up to a power of two (a rigorous bound for any order of the sum).
  `norm:K`: `||y - o||_2 <= K (eps scale + tiny)`, `scale = max(1, log2 N) ||x||_2 ||k||_2`
  (Wiener: `max(1, log2 n) ||y||_2 Hmax (1 + Hmax ||k||_1)`), `K` the smallest power of two at least
  4 times the largest error of the float mirror (`tools/oracle/mirror.py`) of the stated method, at
  least 4 (today 4 for every family and type).
- Hard cases with rows: empty `x` or `k`; length 1; a kernel longer than the signal (`valid` is an
  error); lengths `2^k - 1`, `2^k`, `2^k + 1` up to 65; a zero kernel; delta kernels; values `1e300`
  and `1e-300` in one signal (f32: `1e30`, `1e-30`; small outputs next to large ones: the
  elementwise bound rejects the FFT method there, `tests/replay_guard.rs`); NaN and inf; an
  overflow (direct only); `out` too short; complex samples; Wiener with `snr` from 0.01 to 1e8, a
  zero kernel and each input rule; lengths near `usize::MAX`.

## Accuracy table

The largest route O error of each function and type, from `docs/validation-report.json`, in units of
`eps * scale + tiny` (`exact` for the exact functions):

| Function or type | Largest route O error f64 / f32 (units of eps * scale + tiny) |
|---|---|
| `convolve` | 3.01e0 / 4.05e0 |
| `correlate` | 1.01e0 / 1.20e0 |
| `fftconvolve` | 6.11e-1 / 6.20e-1 |
| `fftcorrelate` | 2.39e-1 / 2.09e-1 |
| `circular_convolve` | 9.42e-1 / 6.48e-1 |
| `circular_correlate` | 7.21e-1 / 7.83e-1 |
| `oaconvolve` | 2.12e-1 / 2.38e-1 |
| `oacorrelate` | 2.39e-1 / 2.17e-1 |
| `overlap_save` | 1.95e-1 / 3.48e-1 |
| `convolve_auto` | 3.01e0 / 4.05e0 |
| `correlate_auto` | 1.01e0 / 1.20e0 |
| `method_cost` | exact |
| `choose_method` | exact |
| `wiener_deconvolve` | 1.11e-1 / 1.96e-1 |
| `output_len` | exact |
| `fft_len` | exact |
| `fft_scratch_len` | exact |
| `oa_block_len` | exact |
| `oa_scratch_len` | exact |
| `stream_scratch_len` | exact |
| `wiener_scratch_len` | exact |
| `OverlapSave` | 1.95e-1 / 3.48e-1 |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the
stub functions come from a float mirror of the method of the stub doc, not from the code of the row.
If a row cannot meet a tolerance with a correct method, the author does not change the fixture and
writes in the commit message: the function, the fixture rows (case, mode, param), the largest
measured error in units of the fixture bound, and the method used. The owner then decides on a new
generator run.

## Rows

Key prefix `CONV-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, FFT, `mode`, `direct`, `fftconv`, oracle, fixtures, stubs, specs, gate | - |
| CIRCULAR | `circular` | - |
| OVERLAP-ADD | `overlap_add` | - |
| STREAM-OVERLAP-SAVE | `stream` | - |
| CHOOSE-METHOD | `method` | - |
| WIENER-DECONVOLUTION | `wiener` | - |
| AUTO-METHOD | `auto` | OVERLAP-ADD, CHOOSE-METHOD |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| C-LIBRARY-1 to C-LIBRARY-7 | The C library `capi/`, its tests and `docs/c-api.md` | seed |
| WASM-1 to WASM-4 | The WebAssembly module `wasm/`, the JavaScript wrapper, the gate step and `docs/wasm.md` | C-LIBRARY-1 to C-LIBRARY-7 |
| CONV-PYTHON-1 to CONV-PYTHON-4 | The Python package `python/`, its tests, the example and `docs/python.md` | C-LIBRARY-1 to C-LIBRARY-7 |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |

The five function rows without a dependency edit disjoint files and run in parallel. Only the seed
and the report row edit `src/lib.rs` and `tools/gate.sh`; only the seed and the release row edit
`Cargo.toml`, `README.md`, `CHANGELOG.md` and `PLAN.md`. The seed holds `fftconv` (and not a row)
because the private FFT must have a user in the seed: a private item without a user is a lint error.

## Later, not in 0.1 (release 0.2 and after)

N-d convolution along chosen axes; batched kernels and jagged signals; the NTT exact integer path
(optional feature, needs an NTT crate in the offline cache); Tikhonov deconvolution with GCV or the
L-curve; Richardson-Lucy; Wiener with a noise spectrum; real-input FFT packing and plan reuse across
calls; a measured cost model per platform (plan milestone M3, R3-2); the Python package with
scipy-compatible names (M4); the HEP examples (Landau and Gauss fit PDF, TPC Wiener toy) and an
audio example (M5); C ABI, WASM, other languages; the platform matrix.

Done since the seed (Rust only, no longer later work): resampling (`resample`, row
CONV-RESAMPLING-RS) and smoothing filters (`smoothing`, row CONV-SMOOTHING-FILTERS-RS: Savitzky-Golay
and Gaussian filters in 1, 2 and 3 dimensions) and baseline correction (`baseline`, row
CONV-BASELINE-CORRECTION-RS: two ranges, polynomial with clipping, penalized least squares, blank) and peak finding with areas (`peaks`, row
CONV-PEAK-FINDING-AND-AREAS-RS: peaks, widths, trapezoid areas, resolution, signal-to-noise ratio).

## Not measured or not done in the seed

- No book or paper was read: every citation is `read: none` with locator `missing`.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed
  tests prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`).
- Speed is not measured; the cost model is not calibrated (G8).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- The fixtures assume a 64-bit `usize` (rows near `usize::MAX`); the microcontroller target is built,
  not tested.
- No CI workflow file: adding one is an owner step.

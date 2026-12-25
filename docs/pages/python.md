# Python transforms and uncertainty

Use `import pyrmathconv as conv`. Inputs are sequences. Real outputs and scratch are writable
`array.array('d')` buffers; `_f32` functions use `array.array('f')`. Existing positional arguments
and return values are preserved. Pass `std_dev=` to obtain `(result, uncertainty)` while the value
still goes into `out`. A transform result is the count written; GCV returns its scalar score;
L-curve returns its selected strength. Uncertainty is a list except for the scalar GCV score.

## Inputs, units and results

`mode` is `Mode.FULL`, `Mode.SAME` or `Mode.VALID`. Same keeps the signal shape; valid rejects a
kernel longer than the signal on any axis. No routine multiplies by the sample spacing: for an
integral approximation apply that factor to both output values and their uncertainties.

| Function | Inputs | Results and units |
| --- | --- | --- |
| `convolve` | `x, k, mode, out` | Discrete direct sum, count written; values in signal units times kernel units |
| `correlate` | `x, k, mode, out` | Conjugated reversed kernel sum, count; product units |
| `fftconvolve` | `x, k, mode, out, scratch` | FFT convolution, count; product units |
| `fftcorrelate` | `x, k, mode, out, scratch` | FFT correlation, count; product units |
| `oaconvolve` | `x, k, mode, out, scratch` | Overlap-add convolution, count; product units |
| `oacorrelate` | `x, k, mode, out, scratch` | Overlap-add correlation, count; product units |
| `circular_convolve` | `x, k, out` | Periodic convolution of length `len(x)`, count; product units |
| `circular_correlate` | `x, k, out` | Periodic correlation of length `len(x)`, count; product units |
| `wiener_deconvolve` | `y, k, snr, out, scratch` | Count; recovered signal in measurement units divided by kernel units; positive dimensionless SNR |
| `wiener_deconvolve_nsr` | `y, k, nsr, out, scratch` | Count; recovered signal units; `nsr` has one finite positive dimensionless ratio per frequency bin |
| `tikhonov_gcv` | `y, k, lambda_, scratch` | GCV score in squared measurement units; positive `lambda_` in squared kernel units |
| `tikhonov_lcurve` | `y, k, out, scratch` | Selected strength in squared kernel units; `out` holds the recovered signal |
| `convolve_exact` | Signed i64 integer sequences `x, k` | List of exact Python integers in product units, including the full signed 128-bit range; no float conversion |
| `convolve_3d` | `x, shape, k, k_shape, mode, out` | Count; row-major 3-D convolution in product units; both shapes contain three positive dimensions |
| `circular_convolve_3d` | `x, shape, k, k_shape, out` | Count; periodic 3-D convolution in product units; each kernel dimension fits the signal |
| `convolve_3d_u` | As `convolve_3d`, with `std_dev, std_dev_k` before mode and `out_std, work` before out | Count; writes values and standard uncertainties in product units |

Every row except integer `convolve_exact` has an `_f32` form. Optional uncertainty is supported by
all the listed real transforms except `circular_convolve_3d` and `convolve_exact`. Explicit `_u`
bindings mirror the C header and write `out_std` using caller-owned `work`. The GCV `_u` binding
returns `(score, score_std)` and needs `y, k, lambda_, std_dev, work, scratch`.

Allocation helpers are public and checked by C: `exact_scratch_len(nx,nk)` counts uint64 words;
`output_len_3d(shape,k_shape,mode)` counts output samples; `u_work_len(nx,nk,mode)` and
`u3_work_len(shape,k_shape,mode)` count real workspace samples. Only the exact helper lacks an
`_f32` form. FFT scratch uses interleaved real/imaginary components: allocate twice
`fft_scratch_len(nx,nk)`, `oa_scratch_len(nx,nk)` or `wiener_scratch_len(ny)` real entries as
appropriate. Direct and circular calls need no FFT scratch. Optional uncertainty allocates its
own real workspace through the helpers; explicit `_u` calls use caller workspace. Deconvolution
and GCV uncertainty need `4*len(y)` real workspace entries.

## Propagation assumptions

`std_dev` is a finite nonnegative scalar, a one-element sequence, or one value per signal sample,
in the same units as that sample. `std_dev_k` supplies the kernel uncertainties by the same rule.
A missing side is exactly known. Invalid sizes, negative values and NaN or infinity raise an error
naming `std_dev` or `std_dev_k`. Validation precedes f32 rounding, so even a negative
uncertainty that would round to zero is rejected; values outside the f32 range are also rejected.
Independent sample errors are assumed, including independence
between the signal and kernel. Exact product variances include the product of both input variances.
Zero uncertainties give zero output uncertainty, and supplying uncertainties preserves value bits.

Wiener kernels, NSR/SNR and regularisation are fixed: uncertainty covers measurement errors only,
excluding regularisation bias. L-curve propagation holds the chosen strength fixed and excludes
its selection uncertainty. GCV uses first-derivative propagation for nonlinear functions; its
uncertainty is a small-error approximation. These APIs reject `std_dev_k`.

The linear 1-D functions and `convolve_3d` also accept Python complex inputs (or `Complex` values).
Use interleaved real/imaginary output buffers, two entries per sample. For `std_dev` and
`std_dev_k`, a scalar applies independently to both components, or use
`{'real': scalar_or_sequence, 'imag': scalar_or_sequence}`. Components are independent at input.
The returned `ComplexUncertainty` holds `real` and `imag` standard deviations in output units and
`covariance` in squared output units. Its `amplitude_phase(values)` returns amplitude uncertainty
in output units and phase uncertainty in radians, including covariance. It rejects amplitudes
at or below the combined component uncertainty, including zero amplitude with zero uncertainty.
Complex nonlinear deconvolution and GCV inputs are unavailable through this real C ABI.

## Executable example

```python
from array import array
import pyrmathconv as conv

out = array('d', [0.0, 0.0])
count, uncertainty = conv.convolve([1.0, 2.0], [3.0], conv.Mode.FULL, out, std_dev=0.1)
print('value', out[0], 'uncertainty', uncertainty[0])
```

Run `python/examples/complex_uncertainty.py` for complex component uncertainties and
covariance-aware amplitude and phase conversion. Phase uncertainty is printed in radians.

Run `node --test python/tests/conv_bindings.mjs` from the checkout after building the C library
to check header coverage, fixture parity, propagation references and this example. The project
gate also runs these checks through the installed wheel.

## Baseline and peaks

These functions work on one curve with `x` and `y` samples (lists or arrays of numbers). Each has a
`_f32` twin for single precision. Start with the plain call; the options come after it.

- `baseline_two_ranges(x, y, left, right)`, `baseline_polynomial(x, y, degree, clips=0)`,
  `baseline_asls(y, lam, p, max_iter=20, tol=1e-6)` and `baseline_blank(y, blank, scale=1.0)` return
  `(baseline, corrected)`; `corrected` is `y` minus `baseline`, in the unit of `y`.
  `baseline_asls` also returns the number of solves; `baseline_blank_u` also returns the
  standard uncertainty of each corrected value.
- `find_peaks(x, y, min_height=None, min_prominence=None, min_distance=None, min_width=None,
  width_fraction=0.5)` returns a list of `Peak` tuples with `index`, `position`, `height`,
  `fit_height`, `prominence`, `left_base`, `right_base`, `width`, `left_x` and `right_x`. A limit of
  `None` means no limit. At most 512 peaks are returned.
- `peak_area`, `peak_area_baseline`, `peak_area_u`, `peak_area_baseline_u`, `peak_resolution`,
  `peak_resolution_u`, `noise_std`, `peak_snr` and `peak_snr_u` measure a peak. The `_u` forms
  return `(value, standard_uncertainty)`. Areas are in `x` unit times `y` unit.
- `baseline_asls_work_len` and `find_peaks_work_len` give the work sizes; the Python functions
  allocate the work buffers for you.

A wrong argument raises `InvalidInputError` that names it, for example `degree` for a polynomial
degree above 8. A baseline choice changes the peak area: report the method with the area.

```python
import pyrmathconv as conv

x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
y = [1.0, 1.0, 1.0, 5.0, 9.0, 5.0, 1.0, 1.0, 1.0]
peaks = conv.find_peaks(x, y, min_height=3.0)
print(len(peaks), peaks[0].index, peaks[0].height)
print(conv.peak_area_baseline(x, y, 2.0, 6.0))
```

```text
1 4 9.0
16.0
```

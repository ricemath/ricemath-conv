# Recover a signal with Wiener deconvolution

Use `wiener_deconvolve` to estimate a signal from a circularly blurred observation with a known kernel and a constant signal-to-noise ratio (Wiener filter, regularized inverse). It computes `X = Y conj(K) / (|K|^2 + 1/snr)` with DFTs of the signal length.

## Undo a circular blur

The numbers are test values. Put the body in a function returning `Result<(), Box<dyn std::error::Error>>`.

```rust
use ricemath_conv::{Complex, circular_convolve, wiener_deconvolve, wiener_scratch_len};
let x = [1.0_f64, 0.0, 0.0, 0.0];
let k = [1.0, 0.5];
let mut y = [0.0; 4];
circular_convolve(&x, &k, &mut y)?;
let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
let mut est = [0.0; 4];
let n = wiener_deconvolve(&y, &k, 1.0e8, &mut est, &mut scratch)?;
assert_eq!(n, 4);
println!("Recovered signal: {est:?} (signal unit)");
assert!(est.iter().zip(x).all(|(a, b)| (a - b).abs() < 1e-6));
assert!(wiener_deconvolve(&y[..3], &k, 1.0e8, &mut est, &mut scratch).is_err());
```

The estimate matches `x` within `1e-6` here. The output has the unit of the signal `U`. The kernel and `snr` have no unit.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `y` | samples (`U`) | nonempty, length a power of two | `Error::InvalidInput` for `y` |
| `k` | none | `1 <= nk <= ny` | `Error::InvalidInput` for `k` |
| `snr` | none | finite, greater than 0 | `Error::InvalidInput` for `snr` |
| `out` | samples (`U`) | at least `ny` | `Error::InvalidInput` for `out` |
| `scratch` | `Complex` elements | at least `wiener_scratch_len(ny)` | `Error::InvalidInput` for `scratch` |

The spec fixtures cover `ny` from 1 to 64 and `snr` from 0.01 to 1e8.

## Errors

The function returns `Result<usize, Error>`; the value is `y.len()`. `Error::InvalidInput { name, reason }` names the argument. `wiener_scratch_len` rejects a length that is not a power of two and reports length overflow as `Error::NoValue`. Use `?` to propagate errors.

## Accuracy

`docs/validation-report.json` lists `wiener_deconvolve` with worst error 0.1108 (f64) and 0.1958 (f32), in units of `eps * scale + tiny` before the row's tolerance factor. This is agreement with the reference formula, not recovery error of your data.

## Pitfalls

- The blur must be circular. For a linear blur, the result is wrong at the edges.
- Pass `snr` as a ratio, not decibels.
- A small `snr` smooths strongly; a large `snr` approaches the plain inverse and amplifies noise where the kernel spectrum is near zero.
- A zero kernel gives zero output.
- Non-finite samples are not rejected.
- Use `f64` when `f32` precision is insufficient; the report covers both types.

## Related

- [Convolve and correlate periodic signals](convolve-and-correlate-periodic-signals.md)
- [Convolve and correlate signals](convolve-and-correlate-signals.md)
- Functions: `wiener_scratch_len`; see the [README](../../README.md) index.

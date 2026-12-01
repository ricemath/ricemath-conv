# Convolve and correlate signals

Use `convolve` and `correlate` to compute the 1-D discrete convolution or cross-correlation of a signal with a kernel (a filter, impulse response or template) in `full`, `same` or `valid` mode.
`fftconvolve`, `oaconvolve` and `convolve_auto` give the same result with the zero-padded Cooley–Tukey radix-2 FFT, overlap-add, or an automatic choice.

## Compute a full convolution

The numbers are test values, not measurements. Put the body in a function returning `Result<(), Box<dyn std::error::Error>>`.

```rust
use ricemath_conv::{Complex, Mode, convolve, convolve_auto, correlate, fft_scratch_len};
let x = [1.0_f64, 2.0, 3.0];
let k = [0.0, 1.0, 0.5];
let mut out = [0.0; 5];
let n = convolve(&x, &k, Mode::Full, &mut out)?;
assert_eq!(n, 5);
assert_eq!(
    out.map(f64::to_bits),
    [0.0_f64, 1.0, 2.5, 4.0, 1.5].map(f64::to_bits)
);
println!("Convolution: {out:?} (signal unit times kernel unit)");
let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
let mut auto = [0.0; 5];
convolve_auto(&x, &k, Mode::Full, &mut auto, &mut scratch)?;
assert!(auto.iter().zip(out).all(|(a, b)| (a - b).abs() < 1e-12));
let mut lag = [0.0; 2];
correlate(&x, &[1.0, 1.0], Mode::Valid, &mut lag)?;
assert_eq!(lag.map(f64::to_bits), [3.0_f64, 5.0].map(f64::to_bits));
println!("Valid correlation: {lag:?}");
```

The result is `[0, 1, 2.5, 4, 1.5]`: five samples. The unit of each output is signal unit times kernel unit. There is no sample-spacing factor.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `x`, `k` | samples (`U`, `V`) | nonempty | `Error::InvalidInput` for `x` or `k` |
| `mode` | none | `Full`: `nx + nk - 1` samples; `Same`: `nx`; `Valid`: `nx - nk + 1` | `Valid` with `nk > nx` is an error for `k` |
| `out` | samples (`U·V`) | at least the output length (see `output_len`) | `Error::InvalidInput` for `out`; nothing is written |
| `scratch` | `Complex` elements | `fft_scratch_len(nx, nk)` for FFT and auto; `oa_scratch_len(nx, nk)` for overlap-add | `Error::InvalidInput` for `scratch` |

## Errors

Every function returns `Result<usize, Error>`. `Error::InvalidInput { name, reason }` names the bad argument. `Error::NoValue` reports a length that does not fit in `usize`. Checks come before any write to `out`. Handle both with `?` or a `match`.

## Accuracy

`docs/validation-report.json` lists the worst error, in units of `eps * scale + tiny` before the row's tolerance factor (not a percentage):

| Function | f64 | f32 |
|---|---|---|
| `convolve` | 3.007 | 4.050 |
| `correlate` | 1.009 | 1.197 |
| `fftconvolve` | 0.6112 | 0.6195 |
| `oaconvolve` | 0.2120 | 0.2385 |

Direct sums use per-output bounds; FFT methods use norm bounds. These figures cover the fixture rows only.

## Pitfalls

- Output unit is `U·V`; multiply by the sample spacing yourself for a continuous integral.
- Use one sample type (`f32`, `f64` or `Complex`) for `x`, `k` and `out`. `f32` has lower precision; extreme dynamic ranges can lose small FFT outputs (see [PLAN.md](../../PLAN.md)).
- `correlate` uses the reversed conjugate kernel.
- With a NaN or infinity in the input, direct sums keep the effect local; FFT and overlap-add write NaN to every output. `convolve_auto` chooses direct but still needs the `fft_scratch_len` scratch.
- `Same` starts at full index `(nk - 1) / 2`.

## Related

- [Convolve and correlate periodic signals](convolve-and-correlate-periodic-signals.md)
- [Stream convolution with overlap-save](stream-convolution-with-overlap-save.md)
- [Recover a signal with Wiener deconvolution](recover-signal-with-wiener-deconvolution.md)
- Functions: `output_len`, `fft_scratch_len`, `choose_method`, `method_cost`; see the [README](../../README.md) index.

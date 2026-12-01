# Convolve and correlate periodic signals

Use `circular_convolve` and `circular_correlate` for circular (periodic, cyclic) convolution and correlation of a signal with a kernel no longer than the signal. The kernel is zero-padded to the signal length and the output has the same length as the signal.

## Compute a circular convolution

The numbers are test values. Put the body in a function returning `Result<(), Box<dyn std::error::Error>>`.

```rust
use ricemath_conv::{circular_convolve, circular_correlate};
let x = [1.0_f64, 2.0, 3.0, 4.0];
let k = [1.0, 1.0];
let mut out = [0.0; 4];
let n = circular_convolve(&x, &k, &mut out)?;
assert_eq!(n, 4);
assert_eq!(
    out.map(f64::to_bits),
    [5.0_f64, 3.0, 5.0, 7.0].map(f64::to_bits)
);
println!("Circular convolution: {out:?} (signal unit times kernel unit)");
circular_correlate(&x, &k, &mut out)?;
assert_eq!(
    out.map(f64::to_bits),
    [3.0_f64, 5.0, 7.0, 5.0].map(f64::to_bits)
);
println!("Circular correlation: {out:?}");
assert!(circular_convolve(&x, &[1.0; 5], &mut out).is_err());
```

The first output wraps around: `5 = x[0] + x[3]`. Each output has unit `U·V`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `x` | samples (`U`) | nonempty | `Error::InvalidInput` for `x` |
| `k` | samples (`V`) | `1 <= nk <= nx` | `Error::InvalidInput` for `k` |
| `out` | samples (`U·V`) | at least `nx` | `Error::InvalidInput` for `out` |

No scratch is needed: both functions use direct sums.

## Errors

Both return `Result<usize, Error>`; the value is `x.len()`. `Error::InvalidInput { name, reason }` names the argument. Checks come before any write to `out`. Use `?` to propagate the error, as in the example.

## Accuracy

`docs/validation-report.json`, worst error in units of `eps * scale + tiny` before the row's tolerance factor:

| Function | f64 | f32 |
|---|---|---|
| `circular_convolve` | 0.9420 | 0.6480 |
| `circular_correlate` | 0.7211 | 0.7826 |

Direct sums use per-output bounds. The figures cover the fixture rows only.

## Pitfalls

- A kernel longer than the signal is rejected; it is not truncated.
- `circular_correlate` conjugates the kernel and uses circular lags.
- Use one sample type for `x`, `k` and `out`; `f32` has lower precision than `f64`.
- A NaN or infinity stays local to the outputs whose sums use it.
- For a non-periodic signal use [linear convolution](convolve-and-correlate-signals.md); the two differ at the edges.

## Related

- [Convolve and correlate signals](convolve-and-correlate-signals.md)
- [Recover a signal with Wiener deconvolution](recover-signal-with-wiener-deconvolution.md), which assumes a circular blur.
- See the [README](../../README.md) function index.

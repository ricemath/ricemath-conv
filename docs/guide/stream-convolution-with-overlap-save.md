# Stream convolution with overlap-save

Use `OverlapSave` for block-by-block FFT convolution (overlap-save, a streaming FIR filter) of a long or unbounded signal with a fixed kernel. You supply the scratch and history buffers; the library allocates nothing. `overlap_save` does the same in one call.

## Filter a signal in chunks

The numbers are test values. Put the body in a function returning `Result<(), Box<dyn std::error::Error>>`.

```rust
use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
let k = [1.0_f64, 1.0];
let block = 3;
let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), block)?];
let mut history = [0.0_f64; 1];
let mut stream = OverlapSave::new(&k, block, &mut scratch, &mut history)?;
let mut out = [0.0_f64; 3];
let mut all = Vec::new();
for chunk in [[1.0, 2.0, 3.0].as_slice(), [4.0, 5.0].as_slice()] {
    let n = stream.process(chunk, &mut out)?;
    all.extend_from_slice(&out[..n]);
}
let n = stream.flush(&mut out)?;
all.extend_from_slice(&out[..n]);
let expected = [1.0, 3.0, 5.0, 7.0, 9.0, 5.0];
assert_eq!(all.len(), expected.len());
assert!(all.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-12));
println!("Filtered signal: {all:?} (signal unit times kernel unit)");
println!("Filtered signal: {all:?} (signal unit times kernel unit)");
println!("Filtered signal: {all:?} (signal unit times kernel unit)");
println!("Filtered signal: {all:?} (signal unit times kernel unit)");
```

`process` writes one output per input sample. `flush` writes the last `nk - 1` samples and resets the history.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `k` | samples (`V`) | nonempty | `Error::InvalidInput` for `k` |
| `block` | samples | at least 1 | `Error::InvalidInput` for `block` |
| `scratch` | `Complex` elements | at least `stream_scratch_len(nk, block)` | `Error::InvalidInput` for `scratch` |
| `history` | samples | length exactly `nk - 1` | `Error::InvalidInput` for `history` |
| `process` input | samples | 1 to `block` | `Error::InvalidInput` |
| `process` output | samples (`U·V`) | at least the input chunk length | `Error::InvalidInput` |
| `flush` output | samples | at least `nk - 1` | `Error::InvalidInput` |

## Errors

`new`, `process`, `flush` and `overlap_save` return `Result`. `Error::InvalidInput { name, reason }` names the argument; `Error::NoValue` means a length does not fit in `usize`. Handle with `?`.

## Accuracy

`docs/validation-report.json` lists `overlap_save` with worst error 0.1948 (f64) and 0.3477 (f32), in units of `eps * scale + tiny` before the row's tolerance factor. FFT methods use norm bounds. The figures cover the fixture rows only.

## Pitfalls

- The history length is `nk - 1`, not `nk`.
- Scratch counts `Complex` elements, not bytes.
- Overlap-save does not reject NaN or infinity.
- Call `flush` once at the end or the tail is lost.
- Use one sample type for kernel, signal and output; `f32` has lower precision than `f64`.

## Related

- [Convolve and correlate signals](convolve-and-correlate-signals.md), including `oaconvolve` for whole signals.
- Functions: `overlap_save`, `stream_scratch_len`; see the [README](../../README.md) index.

# Choose a convolution method and size buffers

Use `choose_method` and `method_cost` to pick direct sums, FFT or overlap-add convolution from the lengths alone. Use `fft_len`, `fft_scratch_len`, `oa_block_len`, `oa_scratch_len`, `stream_scratch_len` and `output_len` to size the buffers (scratch, workspace, output length) before a call.

## Choose a method and allocate scratch

The numbers are test values. Put the body in a function returning `Result<(), Box<dyn std::error::Error>>`.

```rust
use ricemath_conv::{
    Method, Mode, choose_method, fft_len, fft_scratch_len, method_cost, output_len,
};
let (nx, nk) = (10, 7);
let method = choose_method(nx, nk, false, true)?;
assert_eq!(method, Method::Direct);
let direct = method_cost(Method::Direct, nx, nk, false)?;
let fft = method_cost(Method::Fft, nx, nk, false)?;
assert!(direct < fft);
assert_eq!(fft_len(nx, nk)?, 16);
assert_eq!(fft_scratch_len(nx, nk)?, 40);
assert_eq!(output_len(nx, nk, Mode::Full)?, 16);
println!("Method {method:?}: direct cost {direct}, FFT cost {fft} (real operations)");
assert!(choose_method(0, nk, false, true).is_err());
```

`fft_scratch_len` counts `Complex` elements, not bytes. The auto functions need that scratch even when they choose direct sums.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `nx`, `nk` | samples | at least 1 | `Error::InvalidInput` for `nx` or `nk` |
| `complex` | flag | `true` for complex samples | none |
| `finite` | flag | `false` if any input is NaN or infinite | selects direct |
| `block` | samples | at least 1 (`stream_scratch_len`) | `Error::InvalidInput` |

## Errors

All helpers return `Result<_, Error>`. `Error::NoValue` reports a length that does not fit in `usize`. `method_cost` saturates at `usize::MAX` instead of failing on overflow of the operation count. `choose_method` compares the same costs as 64-bit values on every system, so its choice is the same on 32-bit systems such as WebAssembly. In WebAssembly the largest cost that `method_cost` can show is 4294967295.

## Accuracy

The cost model is a stated count of real operations, not a timing. `docs/validation-report.json` lists these functions as exact: the result is an integer and equals the oracle. The choice takes the least cost; ties go to the first of direct, FFT, overlap-add.

## Pitfalls

- A cost is not a speed measurement; do not read it as seconds.
- The FFT length is the next power of two at or above `nx + nk - 1`.
- A non-finite input makes `choose_method` return direct, so the output stays local to the affected terms.
- Overlap-add cost can fall when the block length changes, as the `method_cost` rustdoc shows.

## Related

- [Convolve and correlate signals](convolve-and-correlate-signals.md)
- [Stream convolution with overlap-save](stream-convolution-with-overlap-save.md)
- See the [README](../../README.md) function index.

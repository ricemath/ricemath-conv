# Direct filtering timings

Direct convolution and correlation process 16 adjacent results together where the whole
kernel fits inside the signal. Each result keeps the scalar order of products and sums.
Inputs with NaN or infinity use scalar sums, including their original NaN payload bits.
No caller scratch buffer is needed. The functions allocate no memory and use 16 local
sample accumulators. Automatic method selection still uses its fixed arithmetic estimates;
it does not use these timings.

Measured on 2026-12-23, with Rust 1.100.1, LLVM 23.1.5, x86-64 Linux,
the default release profile and default target features. No native CPU flags were added.
Times are elapsed microseconds per call for real `f64` samples in `Full` mode.

| Signal × kernel | Operation | Before: scalar | After: 16 outputs | Speedup |
|---|---|---:|---:|---:|
| 10,000 × 64 | convolution | 518.879 µs | 167.954 µs | 3.089× |
| 10,000 × 64 | correlation | 522.678 µs | 154.477 µs | 3.384× |

The baseline is a copy of the original scalar sum and output loop in
`tests/direct_blocked.rs`. Both versions run in the same executable on the same input
and write the same number of outputs. Input samples are `(i % 97) / 97 - 0.5`;
kernel samples are `(i % 13) / 13 - 0.5`, with floating-point division.
Allocation and input creation happen before timing. Each version has five warmup calls,
then nine batches of 32 calls. The table reports the median batch time divided by 32.
`black_box` protects inputs and outputs from removal by the compiler.
The explicit benchmark checks a speedup of at least 3 for both operations:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --test direct_blocked benchmark_10000_by_64 -- --ignored --nocapture
```

Timings vary with the processor, compiler and system load. Measure your own lengths,
sample type and mode before choosing between direct, FFT and overlap-add filtering.
The timing test is opt-in so normal correctness tests do not depend on system load.

For example, convolving `[1, 2, 3]` with `[1, 1]` in `Full` mode gives
`[1, 3, 5, 3]`. The `direct_filtering_example` test checks this result and the
corresponding correlation result.

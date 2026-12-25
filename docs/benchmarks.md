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

# FFT twiddle layout timings

The FFT stores its twiddle factors in bit-reversed slot order. The values are the same as
before and the table keeps `n / 2` values, so the scratch length does not change. Every output
bit is equal to the previous code.

Method: `cargo test --release --offline --locked -p ricemath-conv --lib benchmark_65536_points -- --ignored --nocapture`.
Input is a fixed `f64` signal of 65,536 complex values. The old and new transforms run in the
same executable, 12 rounds each, and the reported time is the best of the rounds after the
first two. The line printed is the ratio old / new. The test asserts nothing.

| Points | Before: natural order | After: bit-reversed slots | Ratio before / after |
|---:|---:|---:|---:|
| 65,536 | 2723.1 µs | 3512.8 µs | 0.775 |

Three runs of the same program gave ratios of 0.695, 0.775 and 0.800 (the latest run used a loop with each block as the outer loop and the table read in bit-reversed slot order). All runs are slower than the previous code, so this layout does not meet the goal of a 1.15 times speedup at 65,536 points. The earlier layout (inner loop over the stage index) ran at ratio 0.467 and was replaced. The packed-twiddle goal is open.

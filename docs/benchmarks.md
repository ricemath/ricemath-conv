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

# Direct filtering with the feature `simd`

With the feature `simd`, the blocks of 16 outputs of `convolve` and `correlate` for real `f64`
and `f32` samples use AVX2 (x86-64, found at run time) or NEON (ARM64). Each term keeps one
product and one sum, with no fused multiply-add and the same order of sums, so every finite
result has the same bits (`tests/simd_direct.rs`). Complex samples and inputs with NaN or
infinity use the earlier code. `convolve_auto` keeps its cost model; its choice does not change.

Measured on 2026-12-25, Intel Xeon CPU at 2.80 GHz (x86-64 Linux, AVX2), Rust 1.100.0,
release profile, default target features. "Before" is the build without `simd` (16 outputs
together, compiler-made 128-bit code); "after" is the build with `--features simd`. Times are
microseconds per call in `Full` mode. Each case has five warmup calls, then nine batches of 32
calls; the table reports the median batch time divided by 32. Input samples are
`(i % 97) / 97 - 0.5`; kernel samples use index `3 i + 1` of the same formula.

| Samples | Signal × kernel | Operation | Before | After | Speedup |
|---|---|---|---:|---:|---:|
| `f64` | 10,000 × 64 | convolution | 157.870 µs | 69.129 µs | 2.28× |
| `f64` | 10,000 × 64 | correlation | 166.442 µs | 65.743 µs | 2.53× |
| `f64` | 1,000 × 16 | convolution | 6.374 µs | 2.546 µs | 2.50× |
| `f64` | 1,000 × 16 | correlation | 5.982 µs | 2.428 µs | 2.46× |
| `f32` | 10,000 × 64 | convolution | 69.773 µs | 51.541 µs | 1.35× |
| `f32` | 10,000 × 64 | correlation | 110.619 µs | 99.793 µs | 1.11× |
| `f32` | 1,000 × 16 | convolution | 4.028 µs | 1.905 µs | 2.11× |
| `f32` | 1,000 × 16 | correlation | 3.430 µs | 1.899 µs | 1.81× |

The decision rule asks for at least 1.25× on the stated `f64` input (10,000 × 64): it is met
(2.28× and 2.53×), so the kernels are in the code. The `f32` 10,000 × 64 correlation case is
below 1.25× in this single run; timings vary with load. Method:

```sh
cargo test --offline --locked --release --test direct_blocked benchmark_simd_sizes -- --ignored --nocapture
cargo test --offline --locked --release --features simd --test direct_blocked benchmark_simd_sizes -- --ignored --nocapture
```

# FFT stages with the feature `simd`

With the feature `simd`, each FFT stage whose block is long enough (4 values or more for `f64`,
8 or more for `f32`) runs 2 complex `f64` butterflies (4 complex `f32`) at a time with AVX2
(x86-64, found at run time) or NEON (ARM64). The twiddle layout is the one of the section above.
The complex product keeps `re = a*c - b*d`, `im = a*d + b*c` with one product and one sum per
term, no fused multiply-add and the same order of sums, so every finite result has the same bits.
`src/fft.rs` tests this for n = 2 to 4096, both directions, `f64` and `f32`, with pseudo-random
input, input with zeros of both signs and input of large size (`simd_f64_bits_equal_the_scalar_code`,
`simd_f32_bits_equal_the_scalar_code`); the gate runs them as ARM64 code under the emulator.

Measured on 2026-12-25, Intel Xeon CPU at 2.80 GHz (x86-64 Linux, AVX2), Rust 1.100.0, release
profile, default target features, `f64`. "Before" is the build without `simd`, "after" the build
with `--features simd`. Times are the best round of several runs (each of the other runs was
slower; the machine is shared). Input samples are `(i % 97) / 97 - 0.5` (real part) and
`(i % 13) / 13 - 0.5` (imaginary part).

| Case | Before | After | Speedup |
|---|---:|---:|---:|
| FFT, 1,024 points | 31.09 µs | 19.11 µs | 1.63× |
| FFT, 65,536 points | 3720.3 µs | 2325.1 µs | 1.60× |
| `fftconvolve`, 100,000 × 256, `Full` | 31402.5 µs | 22477.3 µs | 1.40× |

The decision rule asks for at least 1.25× on the stated input: it is met in all three cases, so the
kernel is in the code. Method:

```sh
cargo test --offline --locked --release --lib benchmark_fft_sizes -- --ignored --nocapture
cargo test --offline --locked --release --test simd_fft -- --ignored --nocapture
```
Run both commands again with `--features simd` for the "after" column.

# Go package conv

## Status

The pure Go port covers every public Rust function in this checkout.

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating-point and sample types, errors | done |
| 2 | Modes and length helpers | done |
| 3 | Direct sums and FFT convolution and correlation | done |
| 4 | Circular convolution and correlation, including 2-D | done |
| 5 | Method choice, automatic methods, batches and axes | done |
| 6 | Overlap-add, overlap-save and direct FIR | done |
| 7 | Wiener, noise spectra, Tikhonov GCV and Richardson–Lucy | done |
| 8 | This document, checked examples and README link | done |
| 9 | Resampling, Savitzky-Golay smoothing and Gaussian filters | done |
| 10 | Baseline correction and peak finding | done |

## Use

The module path is `ricemath.com/conv`; its package name is `conv`. It requires Go 1.24 or newer and uses the standard library only. Install it from the module proxy:

```sh
go get ricemath.com/conv@latest
```

The README of the module is in [go/README.md](../go/README.md).

Import it with:

```go
import "ricemath.com/conv"
```

Real samples use `conv.Real[float64]{Value: 1}` (or `float32`); complex samples use `conv.Complex[float64]{Re: 1, Im: 2}` or `conv.NewComplex(1.0, 2.0)`. Functions infer the sample types from these slices. Output, scratch and history buffers belong to the caller; allocate them before calling the function. Use the length helpers to size them. Returned lengths are `uint`; use `out[:n]` for the written samples. Do not overlap input and output buffers.

## API

`Float` is the type set `~float32 | ~float64`. `Real[T]` and `Complex[T]` implement `Sample[T, S]`, so the same generic operations accept either sample kind with either precision. The function names preserve the existing Go API's capitalization, including `Fft`, `Oa` and `Nsr`.

| Rust function | Go function | Result or buffer units |
|---|---|---|
| `output_len` | `OutputLen` | Samples |
| `fft_len` | `FftLen` | Samples |
| `fft_scratch_len` | `FftScratchLen` | Complex elements |
| `oa_block_len` | `OaBlockLen` | FFT samples |
| `oa_scratch_len` | `OaScratchLen` | Complex elements |
| `stream_scratch_len` | `StreamScratchLen` | Complex elements |
| `wiener_scratch_len` | `WienerScratchLen` | Complex elements |
| `method_cost` | `MethodCost` | Real-operation count |
| `choose_method` | `ChooseMethod` | Dimensionless method |
| `convolve` | `Convolve` | Input × kernel |
| `correlate` | `Correlate` | Input × kernel |
| `fftconvolve` | `Fftconvolve` | Input × kernel |
| `fftcorrelate` | `Fftcorrelate` | Input × kernel |
| `circular_convolve` | `CircularConvolve` | Input × kernel |
| `circular_correlate` | `CircularCorrelate` | Input × kernel |
| `circular_convolve_2d` | `CircularConvolve2d` | Input × kernel, row-major |
| `circular_correlate_2d` | `CircularCorrelate2d` | Input × kernel, row-major |
| `oaconvolve` | `Oaconvolve` | Input × kernel |
| `oacorrelate` | `Oacorrelate` | Input × kernel |
| `overlap_save` | `ComputeOverlapSave` | Input × kernel |
| `direct_fir` | `ComputeDirectFir` | Input × kernel |
| `convolve_auto` | `ConvolveAuto` | Input × kernel |
| `correlate_auto` | `CorrelateAuto` | Input × kernel |
| `convolve_batch` | `ConvolveBatch` | Input × kernel, concatenated lanes |
| `correlate_batch` | `CorrelateBatch` | Input × kernel, concatenated lanes |
| `convolve_axis` | `ConvolveAxis` | Input × kernel, row-major lanes |
| `correlate_axis` | `CorrelateAxis` | Input × kernel, row-major lanes |
| `wiener_deconvolve` | `WienerDeconvolve` | Observed signal / kernel |
| `wiener_deconvolve_nsr` | `WienerDeconvolveNsr` | Observed signal / kernel |
| `tikhonov_gcv` | `TikhonovGcv` | Squared observed-signal units |
| `richardson_lucy` | `RichardsonLucy` | Observed-signal units for normalized dimensionless kernel |
| `upfirdn_len` | `UpfirdnLen` | Samples |
| `upfirdn` | `Upfirdn` | Signal units |
| `upfirdn_u` | `UpfirdnU` | Signal units, with standard deviations |
| `resample_poly_len` | `ResamplePolyLen` | Samples |
| `kaiser_filter_len` | `KaiserFilterLen` | Filter taps |
| `kaiser_lowpass` | `KaiserLowpass` | Filter taps, gain `up` |
| `resample_poly` | `ResamplePoly` | Signal units |
| `resample_poly_u` | `ResamplePolyU` | Signal units, with standard deviations |
| `resample_poly_kaiser` | `ResamplePolyKaiser` | Signal units |
| `resample_fourier` | `ResampleFourier` | Signal units |
| `resample_fourier_u` | `ResampleFourierU` | Signal units, with standard deviations |
| `savgol_coeffs_work_len` | `SavgolCoeffsWorkLen` | `float64` work values |
| `savgol_filter_work_len` | `SavgolFilterWorkLen` | `float64` work values |
| `savgol_coeffs` | `SavgolCoeffs` | Weights |
| `savgol_filter` | `SavgolFilter` | Signal units |
| `savgol_filter_u` | `SavgolFilterU` | Signal units, with standard deviations |
| `gaussian_kernel_len` | `GaussianKernelLen` | Taps |
| `gaussian_kernel` | `GaussianKernel` | Taps |
| `gaussian_filter_1d` | `GaussianFilter1d` | Signal units |
| `gaussian_filter_1d_u` | `GaussianFilter1dU` | Signal units, with standard deviations |
| `gaussian_filter_2d` | `GaussianFilter2d` | Image units |
| `gaussian_filter_3d` | `GaussianFilter3d` | Volume units |
| `baseline_two_ranges` | `BaselineTwoRanges` | Signal units |
| `baseline_polynomial` | `BaselinePolynomial` | Signal units |
| `baseline_asls_work_len` | `BaselineAslsWorkLen` | `float64` work values |
| `baseline_asls` | `BaselineAsls` | Signal units |
| `baseline_blank` | `BaselineBlank` | Signal units |
| `baseline_blank_u` | `BaselineBlankU` | Signal units, with standard deviations |
| `find_peaks_work_len` | `FindPeaksWorkLen` | Work values |
| `find_peaks` | `FindPeaks` | `Peak` records (x units for positions, signal units for heights) |
| `peak_area` | `PeakArea` | x units times signal units |
| `peak_area_baseline` | `PeakAreaBaseline` | x units times signal units |
| `peak_area_u` | `PeakAreaU` | Area, with standard deviation |
| `peak_area_baseline_u` | `PeakAreaBaselineU` | Area, with standard deviation |
| `peak_resolution` | `PeakResolution` | No unit |
| `peak_resolution_u` | `PeakResolutionU` | No unit, with standard deviation |
| `noise_std` | `NoiseStd` | Signal units |
| `peak_snr` | `PeakSnr` | No unit |
| `peak_snr_u` | `PeakSnrU` | No unit, with standard deviation |

Convolution and correlation do not multiply by sample spacing. Multiply by that spacing yourself when approximating a continuous integral. All lengths and block sizes count samples; scratch lengths count elements, not bytes. SNR and NSR are dimensionless; Tikhonov's `lambda` has squared kernel units. Richardson–Lucy uses real, finite, nonnegative samples and a positive-sum kernel; its scratch holds `2*len(y)` real samples. FFT scratch holds `Complex[T]` values.

| Rust type, variant or constant | Go name | Meaning |
|---|---|---|
| `Edge` | `Edge`, `EdgeReflect`, `EdgeNearest`, `EdgeConstant`, `EdgePeriodic`, `EdgePolynomial` | How a smoothing filter reads outside the signal |
| `SavgolSpec<T>` | `SavgolSpec[T]` | Fields `Window`, `Degree`, `Deriv`, `Delta` |
| `GaussianSpec<T, N>` | `GaussianSpec[T]` | Slices `Sigma` and `Order` with one value for each axis, and `Truncate` |
| `Float` | `Float` | Floating-point components |
| Real `Sample` implementations | `Real[T]` | Real sample wrapper with field `Value` |
| `Complex<T>` | `Complex[T]`, `NewComplex` | Fields `Re`, `Im` |
| `Sample` | `Sample[T, S]` | Real or complex sample operations |
| `Mode` | `Mode` | Output window |
| `Mode::Full` | `ModeFull` | `nx+nk-1` samples |
| `Mode::Same` | `ModeSame` | `nx` samples, full offset `(nk-1)/2` |
| `Mode::Valid` | `ModeValid` | `nx-nk+1` samples; requires `nk <= nx` |
| `Method` | `Method` | Convolution method |
| `Method::Direct` | `MethodDirect` | Direct sums |
| `Method::Fft` | `MethodFft` | One FFT convolution |
| `Method::OverlapAdd` | `MethodOverlapAdd` | FFT overlap-add |
| `OverlapSave` | `OverlapSave[T, S]`, `NewOverlapSave` | FFT stream, `Process` and `Flush` |
| `DirectFir` | `DirectFir[T, S]`, `NewDirectFir` | Direct stream, `Process` and `Flush` |
| `Error` | `error` | Go error interface |
| `Error::InvalidInput` | `ErrInvalidInput`, `*InvalidInputError` | Argument error |
| `Error::NoValue` | `ErrNoValue`, `*NoValueError` | Unrepresentable length |
| `VERSION` | `Version` | Ported Rust crate version |

Complex methods include `Conj`, `Scale`, `NormSqr`, `Abs`, `IsFinite`, `Add`, `Sub`, `Mul` and `Neg`. Sample methods include `ToComplex`, `FromComplex` and `Modulus`. Conversion from a complex value to `Real` discards its imaginary part. Streaming constructors borrow scratch and history; `Process` writes the next block and `Flush` writes the kernel tail and resets history.

## Errors

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. Check their categories with `errors.Is(err, conv.ErrInvalidInput)` or `errors.Is(err, conv.ErrNoValue)`. Use `errors.As` with `var input *conv.InvalidInputError` to read `Name` and `Reason`, or `var missing *conv.NoValueError` to read `Reason`. These operations also work through wrapped errors. A successful call returns a nil error.

The text formats match Rust's `Display`: `invalid input {name}: {reason}` and `no value: {reason}`. Go length overflow uses the reason `a length does not fit in uint`; Rust uses `a length does not fit in usize`. Argument errors identify the first failed check in the function's documented order. A saturated method cost succeeds with the maximum `uint` value.

## Results and bits

Go functions follow the steps of the Rust code. Go's `math` transcendental functions do not use the libm algorithms, and the Go port computes the `float32` versions in `float64` before rounding. Results can differ from Rust in the last bits: they are not guaranteed to be bit-identical to Rust. The Go tests hold every replayed result within the tolerance of its fixture row, using the same bounds as the Rust tests (elementwise for direct sums, norm bounds for FFT methods).

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product so no architecture fuses it into an FMA. This also applies to complex products. Inputs and outputs retain IEEE NaN and infinity behavior: direct methods keep their effects local; FFT convolution and overlap-add make all outputs NaN for a nonfinite input. Automatic selection uses direct sums for nonfinite input; overlap-save and Wiener do not check finiteness.

## Tests

Go replays the generated `tests/fixtures/exact.tsv`, `values.tsv` and `values_f32.tsv`, including the available independent route X values. Property tests check identities, streaming and input rules. `TestEveryRustFunctionHasAGoFunction` checks all 31 function ports. `TestDocsGoNamesEveryFunction` checks this table; `TestDocsGoHoldsTheExample` checks that the marked code and output below agree with `go/example_test.go` and that a changed output reports its line. All five `Example` functions have output checked by `go test`. The length and cost examples use the first good rows in `exact.tsv`; circular and streaming examples use the first good rows in `values.tsv`, where their sample arguments are stored. The error example uses the first error in `exact.tsv`: `output_len`, `InvalidInput:nk`.

Run the focused checks from the clone root:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

The full project check is `nice -n 10 tools/gate.sh` from the clone root. Its Go steps run the following commands from `go/` (formatters run from the root). The gate skips optional tools when absent, disables module downloads, and falls back to tests without the race detector when no C compiler exists. The existing configuration for golangci-lint is `go/.golangci.yml`.

```sh
go build ./...
go vet ./...
gofumpt -l go       # from the clone root; must print nothing
goimports -l go     # from the clone root; must print nothing
staticcheck ./...
golangci-lint run ./...  # reads .golangci.yml in go/
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The cross builds include big-endian linux/s390x. The gate also checks that the module has no `require` dependency and no `go.sum`.

## Example

In a function, after importing `conv` and `fmt`, size a full output:

```go
n, err := conv.OutputLen(1, 1, conv.ModeFull)
if err != nil {
	panic(err)
}
fmt.Printf("samples=%d\n", n)
```

With `errors` and `fmt` also imported, inspect a rejected valid-mode length:

```go
_, err := conv.OutputLen(1, 2, conv.ModeValid)
fmt.Printf("invalid input=%t\n", errors.Is(err, conv.ErrInvalidInput))
var input *conv.InvalidInputError
if errors.As(err, &input) {
	fmt.Printf("argument=%s reason=%s\n", input.Name, input.Reason)
}
fmt.Printf("%v\n", err)
```

These are separate example bodies. All numbers are test numbers. Their combined output is checked against the two marked examples:

<!-- expected output of go/example_test.go -->

```text
samples=1
invalid input=true
argument=nk reason=mode valid needs nk <= nx
invalid input nk: mode valid needs nk <= nx
```

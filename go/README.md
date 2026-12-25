# conv

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/conv.svg)](https://pkg.go.dev/ricemath.com/conv)

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

This library is a Go port of the Rust crate of this repository. It helps a program work with a list of measurements.
It can smooth sudden changes in the list.
It can find where a known pattern best matches the measurements.
It can also estimate the original measurements after a known effect has spread them out.
For example, a program can smooth a room temperature record to make a daily trend easier to see.
People who write measurement, sound, and control programs can use it.

## Install

Run this command in your module:

```sh
go get ricemath.com/conv@latest
```

- Go version: 1.24 or newer.
- No cgo and no other module is needed. The package uses only the Go standard library. It is built and tested for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- Import it. The package name is `conv`:

```go
import "ricemath.com/conv"
```

More steps are in [INSTALL.md](INSTALL.md).

## Example

This program sizes a full output:

```go
package main

import (
	"fmt"

	conv "ricemath.com/conv"
)

func main() {
	n, err := conv.OutputLen(1, 1, conv.ModeFull)
	if err != nil {
		panic(err)
	}
	fmt.Printf("samples=%d\n", n)
}
```

Printed result:

```text
samples=1
```

## Quick start

The first program convolves a short signal with a short kernel. A **kernel** is a short list of weights. It prints the count of samples written and the samples.

```go
package main

import (
	"fmt"

	conv "ricemath.com/conv"
)

func main() {
	x := []conv.Real[float64]{{Value: 1}, {Value: 2}, {Value: 3}}
	k := []conv.Real[float64]{{Value: 0}, {Value: 1}, {Value: 0.5}}
	out := make([]conv.Real[float64], 5)
	n, err := conv.Convolve(x, k, conv.ModeFull, out)
	if err != nil {
		panic(err)
	}
	fmt.Println(n, out[:n])
}
```

Printed result:

```text
5 [{0} {1} {2.5} {4} {1.5}]
```

The second program shows an error. An empty signal is not allowed. The program tests the error with `errors.Is` and reads its fields with `errors.As`.

```go
package main

import (
	"errors"
	"fmt"

	conv "ricemath.com/conv"
)

func main() {
	var x []conv.Real[float64] // an empty signal is not allowed
	k := []conv.Real[float64]{{Value: 1}}
	out := make([]conv.Real[float64], 1)
	_, err := conv.Convolve(x, k, conv.ModeFull, out)
	fmt.Println(errors.Is(err, conv.ErrInvalidInput))
	var input *conv.InvalidInputError
	if errors.As(err, &input) {
		fmt.Println(input.Name, "|", input.Reason)
	}
	fmt.Println(err)
}
```

Printed result:

```text
true
x | must not be empty
invalid input x: must not be empty
```

The short examples in the function sections use these three helpers. They make a list of real samples, print a result, and stop on an error:

```go
func reals(v ...float64) []conv.Real[float64] {
	out := make([]conv.Real[float64], len(v))
	for i, x := range v {
		out[i] = conv.Real[float64]{Value: x}
	}
	return out
}

func show(n uint, out []conv.Real[float64]) {
	parts := make([]string, n)
	for i := range parts {
		parts[i] = fmt.Sprintf("%.6g", out[i].Value+0)
	}
	fmt.Printf("%d: %s\n", n, strings.Join(parts, " "))
}

func ok[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}
```

## Functions

`Convolve3d` and `CircularConvolve3d` filter row-major volumes with `[3]uint`
shapes, last axis fastest. `OutputLen3d` applies the mode on each axis.
`Convolve3dU` and `CircularConvolve3dU` also return uncertainties for independent
signal and kernel errors. Use `U3WorkLen` for linear workspace; circular workspace
uses `ModeSame`. `UWorkLen` sizes the one-dimensional uncertainty workspace.

`WienerDeconvolveU` and `WienerDeconvolveNsrU` propagate observation uncertainty
with fixed kernel and regularization. `TikhonovGcvU` returns the score and a
first-derivative standard uncertainty; this local approximation omits higher-order
noise effects. `TikhonovLcurve` chooses the strength at the L-curve corner.
`TikhonovLcurveU` preserves its values and treats the chosen strength as fixed:
it excludes changes of the selected corner with the observations. These recovery
uncertainty functions need `2*len(y)` real work samples and `WienerScratchLen`
complex samples. Standard deviations may be scalar or per sample, finite and
nonnegative. Invalid uncertainty errors name `std_dev` or `std_dev_k`.

All lengths count samples. A scratch length counts complex elements, not bytes. Let `U` be the unit of the signal and `V` the unit of the kernel. A convolution or correlation result has the unit `U·V`. The library does not multiply by the time between samples. Extra output elements after the returned count keep their values.

| Function | What it does |
|---|---|
| [`Convolve`](#convolve) | Combines nearby measurements with your chosen weights. |
| [`Correlate`](#correlate) | Shows where a known pattern matches your measurements. |
| [`Fftconvolve`](#fftconvolve) | Applies your filter to a whole signal with a fast transform. |
| [`Fftcorrelate`](#fftcorrelate) | Compares a pattern with a whole signal with a fast transform. |
| [`Oaconvolve`](#oaconvolve) | Filters a long record in smaller pieces. |
| [`Oacorrelate`](#oacorrelate) | Searches a long record for a short pattern in smaller pieces. |
| [`ConvolveAuto`](#convolveauto) | Applies your filter and chooses how to do the work. |
| [`CorrelateAuto`](#correlateauto) | Finds pattern matches and chooses how to do the work. |
| [`CircularConvolve`](#circularconvolve) | Filters a repeating record. |
| [`CircularCorrelate`](#circularcorrelate) | Finds pattern matches in a repeating record. |
| [`CircularConvolve2d`](#circularconvolve2d) | Filters a grid whose opposite edges join. |
| [`CircularCorrelate2d`](#circularcorrelate2d) | Finds where a small pattern matches a repeating grid. |
| [`ConvolveBatch`](#convolvebatch) | Filters several separate records with one set of weights. |
| [`CorrelateBatch`](#correlatebatch) | Finds pattern matches in several separate records with one set of weights. |
| [`ConvolveAxis`](#convolveaxis) | Filters each row or column of a grid separately. |
| [`CorrelateAxis`](#correlateaxis) | Finds pattern matches in each row or column of a grid separately. |
| [`NewOverlapSave`](#newoverlapsave) | Starts a filter that keeps earlier samples between calls. |
| [`OverlapSave.Process`](#overlapsaveprocess) | Filters the next group of measurements. |
| [`OverlapSave.Flush`](#overlapsaveflush) | Returns the filter results that remain after the last input. |
| [`NewDirectFir`](#newdirectfir) | Starts a filter that can return each new result at once. |
| [`DirectFir.Process`](#directfirprocess) | Filters the next group of measurements. |
| [`DirectFir.Flush`](#directfirflush) | Returns the filter results that remain after the last input. |
| [`ComputeOverlapSave`](#computeoverlapsave) | Filters a complete record with the stream filter. |
| [`ComputeDirectFir`](#computedirectfir) | Filters a complete record with the stream filter. |
| [`WienerDeconvolve`](#wienerdeconvolve) | Estimates a record before a known filter changed it. |
| [`WienerDeconvolveNsr`](#wienerdeconvolvensr) | Estimates a record before filtering with a different noise level for each frequency. |
| [`TikhonovGcv`](#tikhonovgcv) | Scores a smoothing setting for a blurred record. |
| [`RichardsonLucy`](#richardsonlucy) | Estimates a nonnegative record before a known filter spread it out. |
| [`MethodCost`](#methodcost) | Estimates how much arithmetic a filter method will need. |
| [`ChooseMethod`](#choosemethod) | Suggests a filter method from the record and filter sizes. |
| [`OutputLen`](#outputlen) | Tells you how much output space your chosen part of the result needs. |
| [`FftLen`](#fftlen) | Tells you how long a transform must be to filter the whole record. |
| [`FftScratchLen`](#fftscratchlen) | Tells you how much work space a whole-record transform needs. |
| [`OaBlockLen`](#oablocklen) | Tells you the transform size for filtering in smaller pieces. |
| [`OaScratchLen`](#oascratchlen) | Tells you how much work space piece-by-piece filtering needs. |
| [`StreamScratchLen`](#streamscratchlen) | Tells you how much work space a stream filter needs. |
| [`WienerScratchLen`](#wienerscratchlen) | Tells you how much work space transform-based signal recovery needs. |
| [`NewComplex`](#newcomplex) | Makes a number with two parts. |
| [`Complex.Conj`](#complexconj) | Changes the direction of the imaginary part. |
| [`Complex.Scale`](#complexscale) | Changes the size of a complex sample by a real factor. |
| [`Complex.NormSqr`](#complexnormsqr) | Tells you the squared size of a complex number. |
| [`Complex.Abs`](#complexabs) | Tells you the size of a complex number without its direction. |
| [`Complex.IsFinite`](#complexisfinite) | Checks whether both parts can describe finite measurements. |
| [`Sample.Conj`](#sampleconj) | Gets the conjugate of a sample without choosing a real or complex path. |
| [`Sample.ToComplex`](#sampletocomplex) | Gives any sample a complex form. |
| [`Sample.FromComplex`](#samplefromcomplex) | Gets a sample from a complex value. |
| [`Sample.Scale`](#samplescale) | Changes the size of a real or complex sample. |
| [`Sample.Modulus`](#samplemodulus) | Tells you the size of a sample of either kind. |
| [`Sample.IsFinite`](#sampleisfinite) | Checks all parts of a sample for finite values. |

Not in this language: Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite

Go names the functions `overlap_save` and `direct_fir` as `ComputeOverlapSave` and `ComputeDirectFir`. Their sections are below.

### `CircularConvolve3d`

**Inputs:** Nonempty row-major x and k, three positive dimensions each; k fits x on each axis; out has len(x) slots.

**Units:** x in U, k in V; shapes count samples.

**Result:** Writes len(x) periodic samples in U·V; returns the count or an error.

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Call:** `CircularConvolve3d[T Float, S Sample[T, S]](x []S, shape [3]uint, k []S, kShape [3]uint, out []S) (uint, error)`

See [volume.go](volume.go) for input limits, units, workspace requirements, and ordered errors.

### `Convolve3d`

**Inputs:** Nonempty row-major x and k with matching three-dimensional shapes; mode applies on every axis; out sized by OutputLen3d.

**Units:** x in U, k in V; shapes count samples.

**Result:** Writes the selected volume in U·V; returns the count or an error.

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Call:** `Convolve3d[T Float, S Sample[T, S]](x []S, shape [3]uint, k []S, kShape [3]uint, mode Mode, out []S) (uint, error)`

See [volume.go](volume.go) for input limits, units, workspace requirements, and ordered errors.

### `Convolve3dU`

**Inputs:** Convolve3d inputs plus StdDevs, outStd sized like out, and work sized by U3WorkLen.

**Units:** StdDev in U, StdDevK in V; out and outStd in U·V.

**Result:** Writes ordinary value bits and independent standard uncertainties; returns the count or an error.

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Call:** `Convolve3dU[T Float](x []Real[T], shape [3]uint, k []Real[T], kShape [3]uint, sd StdDevs[T], mode Mode, out, outStd, work []Real[T]) (uint, error)`

See [volume.go](volume.go) for input limits, units, workspace requirements, and ordered errors.

### `OutputLen3d`

**Inputs:** Two positive three-dimensional shapes and a mode; valid requires the kernel to fit every axis.

**Units:** Dimensions and output are sample counts.

**Result:** Returns the product of the three mode-selected output lengths or an error.

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Call:** `OutputLen3d(shape, kShape [3]uint, mode Mode) (uint, error)`

See [volume.go](volume.go) for input limits, units, workspace requirements, and ordered errors.

### `U3WorkLen`

**Inputs:** Positive signal and kernel shapes and a mode accepted by OutputLen3d.

**Units:** Work length counts real elements, not bytes.

**Result:** Returns 2*product(shape)+2*product(kShape)+OutputLen3d, or an overflow/input error.

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Call:** `U3WorkLen(shape, kShape [3]uint, mode Mode) (uint, error)`

See [volume.go](volume.go) for input limits, units, workspace requirements, and ordered errors.

### `UWorkLen`

**Inputs:** Positive nx, nk and a mode accepted by OutputLen.

**Units:** Lengths count real samples, not bytes.

**Result:** Returns 2*nx+2*nk+OutputLen(nx,nk,mode), or an input error.

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Call:** `UWorkLen(nx, nk uint, mode Mode) (uint, error)`

See [uncertainty.go](uncertainty.go) for input limits, units, workspace requirements, and ordered errors.

### `WienerDeconvolveU`

**Inputs:** Power-of-two y, nonempty k no longer than y, finite positive snr, scalar or per-sample stdDev; len(y) output buffers, 2*len(y) real work and WienerScratchLen complex scratch.

**Units:** With a dimensionless k, y, out and outStd share units U; snr is a dimensionless power ratio.

**Result:** Returns len(y), writes recovered values and exact linear standard uncertainties with fixed k and snr, or returns an error.

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `WienerDeconvolveU[T Float](y, k []Real[T], snr T, stdDev, out, outStd, work []Real[T], scratch []Complex[T]) (uint, error)`

See [advanced_u.go](advanced_u.go) for input limits, units, workspace requirements, and ordered errors.

### `WienerDeconvolveNsrU`

**Inputs:** WienerDeconvolveU inputs, replacing snr with len(y) finite positive per-frequency nsr values.

**Units:** nsr is dimensionless; observations, recovered values and uncertainties have units U for dimensionless k.

**Result:** Returns len(y), writes values and exact linear standard uncertainties with fixed k and nsr, or returns an error.

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `WienerDeconvolveNsrU[T Float](y, k []Real[T], nsr []T, stdDev, out, outStd, work []Real[T], scratch []Complex[T]) (uint, error)`

See [advanced_u.go](advanced_u.go) for input limits, units, workspace requirements, and ordered errors.

### `TikhonovGcvU`

**Inputs:** Power-of-two y, nonempty k no longer than y, finite positive lambda, scalar or per-sample stdDev, 2*len(y) real work and WienerScratchLen complex scratch.

**Units:** For dimensionless k and lambda, score and standard uncertainty have units U² when y has units U.

**Result:** Returns the ordinary GCV score bits, a first-derivative standard uncertainty and an error.

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `TikhonovGcvU[T Float](y, k []Real[T], lambda T, stdDev, work []Real[T], scratch []Complex[T]) (score, std T, err error)`

See [advanced_u.go](advanced_u.go) for input limits, units, workspace requirements, and ordered errors.

### `TikhonovLcurve`

**Inputs:** Power-of-two y, nonempty k no longer than y, len(y) output slots and WienerScratchLen complex scratch.

**Units:** For dimensionless k, recovered out has units U and the selected strength is dimensionless.

**Result:** Writes recovered samples and returns the selected positive strength, or an error if no corner is found.

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Call:** `TikhonovLcurve[T Float, S Sample[T, S]](y, k []S, out []S, scratch []Complex[T]) (T, error)`

See [lcurve.go](lcurve.go) for input limits, units, workspace requirements, and ordered errors.

### `TikhonovLcurveU`

**Inputs:** TikhonovLcurve inputs plus scalar or per-sample stdDev, len(y) outStd slots and 2*len(y) real work slots.

**Units:** For dimensionless k, out, stdDev and outStd have units U; strength is dimensionless.

**Result:** Returns the same strength and value bits as TikhonovLcurve and writes standard uncertainties conditional on that strength; an error can report no corner.

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Call:** `TikhonovLcurveU[T Float](y, k, stdDev, out, outStd, work []Real[T], scratch []Complex[T]) (T, error)`

See [lcurve.go](lcurve.go) for input limits, units, workspace requirements, and ordered errors.

### `CircularConvolve3dU`

**Inputs:** CircularConvolve3d inputs plus StdDevs, outStd with len(x) slots and U3WorkLen(shape, kShape, ModeSame) work slots.

**Units:** StdDev in U, StdDevK in V; outputs in U·V.

**Result:** Writes periodic values and standard uncertainties; returns len(x) or an error.

Adds independent sample uncertainties to `CircularConvolve3d`, preserving its value bits. Inputs and errors follow `Convolve3dU`; workspace uses `U3WorkLen(shape, kShape, ModeSame)`.

### `ConvolveU`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

Uncertainty assumes independent sample errors and independent signal and kernel errors.
`StdDevs.StdDev` and `StdDevs.StdDevK` each contain one scalar standard deviation
or a per-sample list of the matching length, in the corresponding sample units.
Negative, nonfinite and wrong-length errors name `std_dev` or `std_dev_k`.
Zero standard deviations give zero uncertainty for finite inputs. Values preserve
ordinary-output bits. With a fixed kernel, linear variance propagation is exact.
For two independently measured inputs it also includes the product-of-variances
term: var(x*k) = sx²*k² + x²*sk² + sx²*sk². Output samples can be correlated;
these APIs return marginal standard uncertainties, not a full covariance matrix.

Measured convolution APIs accept real samples. For a complex result, supply its
component variances and covariance to `ComplexVariance` and `AmplitudePhase`;
complex-component covariance is not inferred by the real measured API.
Amplitude/phase and GCV use first-derivative nonlinear propagation, reliable only
for sufficiently small errors. At zero amplitude phase uncertainty is undefined.
L-curve uncertainty treats the chosen strength as fixed and excludes selection
uncertainty. Wiener recovery treats the kernel and regularization as exact.

The following executable example uses test numbers and prints a value and its uncertainty:

**Example:**

```go
x, k := reals(2), reals(3)
sd := conv.StdDevs[float64]{StdDev: reals(0.5), StdDevK: reals(0)}
out, std := reals(0), reals(0)
work := make([]conv.Real[float64], ok(conv.UWorkLen(1, 1, conv.ModeFull)))
ok(conv.ConvolveU(x, k, sd, conv.ModeFull, out, std, work))
fmt.Printf("value=%.1f uncertainty=%.1f\n", out[0].Value, std[0].Value)
```

Printed result:

```text
value=6.0 uncertainty=1.5
```


**Inputs:** Nonempty real x and k, StdDevs with scalar or per-sample errors, and out and outStd buffers. Mode selects full, same or valid output; size buffers with OutputLen and real work with UWorkLen.

**Units:** x and StdDev in U; k and StdDevK in V; outputs in U·V.

**Result:** Returns the written count or an error. Writes the same value bits as `Convolve` and the standard uncertainty of each output, including both measured inputs.

### `CorrelateU`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** Nonempty real x and k, StdDevs with scalar or per-sample errors, and out and outStd buffers. Mode selects full, same or valid output; size buffers with OutputLen and real work with UWorkLen.

**Units:** x and StdDev in U; k and StdDevK in V; outputs in U·V.

**Result:** Returns the written count or an error. Writes the same value bits as `Correlate` and the standard uncertainty of each output, including both measured inputs.

### `FftconvolveU`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** Nonempty real x and k, StdDevs with scalar or per-sample errors, and out and outStd buffers. Mode selects full, same or valid output; size buffers with OutputLen and real work with UWorkLen. Complex scratch uses FftScratchLen.

**Units:** x and StdDev in U; k and StdDevK in V; outputs in U·V.

**Result:** Returns the written count or an error. Writes the same value bits as `Fftconvolve` and the standard uncertainty of each output, including both measured inputs.

### `FftcorrelateU`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** Nonempty real x and k, StdDevs with scalar or per-sample errors, and out and outStd buffers. Mode selects full, same or valid output; size buffers with OutputLen and real work with UWorkLen. Complex scratch uses FftScratchLen.

**Units:** x and StdDev in U; k and StdDevK in V; outputs in U·V.

**Result:** Returns the written count or an error. Writes the same value bits as `Fftcorrelate` and the standard uncertainty of each output, including both measured inputs.

### `OaconvolveU`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** Nonempty real x and k, StdDevs with scalar or per-sample errors, and out and outStd buffers. Mode selects full, same or valid output; size buffers with OutputLen and real work with UWorkLen. Complex scratch uses OaScratchLen.

**Units:** x and StdDev in U; k and StdDevK in V; outputs in U·V.

**Result:** Returns the written count or an error. Writes the same value bits as `Oaconvolve` and the standard uncertainty of each output, including both measured inputs.

### `OacorrelateU`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** Nonempty real x and k, StdDevs with scalar or per-sample errors, and out and outStd buffers. Mode selects full, same or valid output; size buffers with OutputLen and real work with UWorkLen. Complex scratch uses OaScratchLen.

**Units:** x and StdDev in U; k and StdDevK in V; outputs in U·V.

**Result:** Returns the written count or an error. Writes the same value bits as `Oacorrelate` and the standard uncertainty of each output, including both measured inputs.

### `CircularConvolveU`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** Nonempty real x and k, StdDevs with scalar or per-sample errors, and out and outStd buffers. k is no longer than x; each output needs len(x) slots; work uses UWorkLen(nx,nk,ModeSame).

**Units:** x and StdDev in U; k and StdDevK in V; outputs in U·V.

**Result:** Returns the written count or an error. Writes the same value bits as `CircularConvolve` and the standard uncertainty of each output, including both measured inputs.

### `CircularCorrelateU`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** Nonempty real x and k, StdDevs with scalar or per-sample errors, and out and outStd buffers. k is no longer than x; each output needs len(x) slots; work uses UWorkLen(nx,nk,ModeSame).

**Units:** x and StdDev in U; k and StdDevK in V; outputs in U·V.

**Result:** Returns the written count or an error. Writes the same value bits as `CircularCorrelate` and the standard uncertainty of each output, including both measured inputs.

### `ExactScratchLen`

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Inputs:** Positive signal and kernel lengths nx and nk, supported up to a transform length of 2²³.

**Units:** Counts uint64 words, not bytes.

**Result:** Returns zero for a shorter input of at most 32 taps, otherwise the required workspace, or an input/overflow error.

### `ConvolveExact`

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Inputs:** Nonempty int64 x and k, len(x)+len(k)-1 Int128 output slots, and ExactScratchLen uint64 scratch words.

**Units:** Integer sample products, with no floating conversion or sample-interval factor.

**Result:** Returns the full convolution length or an error on unsupported lengths or signed 128-bit overflow. Each Int128 is Hi*2⁶⁴+Lo; Big converts it to big.Int.

### `AmplitudePhase`

**Inputs:** Complex z and ComplexVariance containing VarRe, VarIm and Cov of its components. Variances must be finite and nonnegative; |Cov| must not exceed sqrt(VarRe*VarIm).

**Units:** Components and amplitude in U, variances and covariance in U²; phase and phase uncertainty in radians.

**Result:** Returns amplitude, phase, amplitude standard uncertainty, phase standard uncertainty and a flag. At zero amplitude, invalid covariance, nonfinite input or amplitude no larger than its uncertainty, the flag is true and both uncertainties are NaN. Amplitude and atan2 phase are still returned.

### `overlap_save`

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

Go calls this function `ComputeOverlapSave`; its inputs, units, result and executable example are in that section.

### `direct_fir`

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

Go calls this function `ComputeDirectFir`; its inputs, units, result and executable example are in that section.

### `Convolve`

- **In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

- **Call:** `conv.Convolve(x, k []S, mode Mode, out []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs `len(k) <= len(x)` |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `OutputLen(len(x), len(k), mode)` samples |

- **Result:** Go type `(uint, error)`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 5)
n := ok(conv.Convolve(x, k, conv.ModeFull, out))
show(n, out)
```

Printed result:

```text
5: 0 1 2.5 4 1.5
```

- **Method:** It sums weighted input samples in increasing kernel order.

### `Correlate`

- **In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

- **Call:** `conv.Correlate(x, k []S, mode Mode, out []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs `len(k) <= len(x)` |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `OutputLen(len(x), len(k), mode)` samples |

- **Result:** Go type `(uint, error)`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 5)
n := ok(conv.Correlate(x, k, conv.ModeFull, out))
show(n, out)
```

Printed result:

```text
5: 0.5 2 3.5 3 0
```

- **Method:** It uses direct sums with the reversed conjugate kernel.

### `Fftconvolve`

- **In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

- **Call:** `conv.Fftconvolve(x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs `len(k) <= len(x)` |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `OutputLen(len(x), len(k), mode)` samples |
| `scratch` | `[]Complex[T]` | none | temporary complex elements | at least `FftScratchLen(len(x), len(k))` |

- **Result:** Go type `(uint, error)`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 5)
scratch := make([]conv.Complex[float64], ok(conv.FftScratchLen(3, 3)))
n := ok(conv.Fftconvolve(x, k, conv.ModeFull, out, scratch))
show(n, out)
```

Printed result:

```text
5: 0 1 2.5 4 1.5
```

- **Method:** It pads both inputs with zeros and uses FFT multiplication.

### `Fftcorrelate`

- **In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

- **Call:** `conv.Fftcorrelate(x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs `len(k) <= len(x)` |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `OutputLen(len(x), len(k), mode)` samples |
| `scratch` | `[]Complex[T]` | none | temporary complex elements | at least `FftScratchLen(len(x), len(k))` |

- **Result:** Go type `(uint, error)`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 5)
scratch := make([]conv.Complex[float64], ok(conv.FftScratchLen(3, 3)))
n := ok(conv.Fftcorrelate(x, k, conv.ModeFull, out, scratch))
show(n, out)
```

Printed result:

```text
5: 0.5 2 3.5 3 0
```

- **Method:** It uses FFT multiplication with the reversed conjugate kernel.

### `Oaconvolve`

- **In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

- **Call:** `conv.Oaconvolve(x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs `len(k) <= len(x)` |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `OutputLen(len(x), len(k), mode)` samples |
| `scratch` | `[]Complex[T]` | none | temporary complex elements | at least `OaScratchLen(len(x), len(k))` |

- **Result:** Go type `(uint, error)`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 5)
scratch := make([]conv.Complex[float64], ok(conv.OaScratchLen(3, 3)))
n := ok(conv.Oaconvolve(x, k, conv.ModeFull, out, scratch))
show(n, out)
```

Printed result:

```text
5: 0 1 2.5 4 1.5
```

- **Method:** It transforms blocks and adds their shared output parts.

### `Oacorrelate`

- **In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

- **Call:** `conv.Oacorrelate(x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs `len(k) <= len(x)` |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `OutputLen(len(x), len(k), mode)` samples |
| `scratch` | `[]Complex[T]` | none | temporary complex elements | at least `OaScratchLen(len(x), len(k))` |

- **Result:** Go type `(uint, error)`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 5)
scratch := make([]conv.Complex[float64], ok(conv.OaScratchLen(3, 3)))
n := ok(conv.Oacorrelate(x, k, conv.ModeFull, out, scratch))
show(n, out)
```

Printed result:

```text
5: 0.5 2 3.5 3 0
```

- **Method:** It uses overlap-add with the reversed conjugate kernel.

### `ConvolveAuto`

- **In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

- **Call:** `conv.ConvolveAuto(x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs `len(k) <= len(x)` |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `OutputLen(len(x), len(k), mode)` samples |
| `scratch` | `[]Complex[T]` | none | temporary complex elements | at least `FftScratchLen(len(x), len(k))`; required even for a direct choice |

- **Result:** Go type `(uint, error)`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 5)
scratch := make([]conv.Complex[float64], ok(conv.FftScratchLen(3, 3)))
n := ok(conv.ConvolveAuto(x, k, conv.ModeFull, out, scratch))
show(n, out)
```

Printed result:

```text
5: 0 1 2.5 4 1.5
```

- **Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.

### `CorrelateAuto`

- **In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

- **Call:** `conv.CorrelateAuto(x, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs `len(k) <= len(x)` |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `OutputLen(len(x), len(k), mode)` samples |
| `scratch` | `[]Complex[T]` | none | temporary complex elements | at least `FftScratchLen(len(x), len(k))`; required even for a direct choice |

- **Result:** Go type `(uint, error)`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 5)
scratch := make([]conv.Complex[float64], ok(conv.FftScratchLen(3, 3)))
n := ok(conv.CorrelateAuto(x, k, conv.ModeFull, out, scratch))
show(n, out)
```

Printed result:

```text
5: 0.5 2 3.5 3 0
```

- **Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.

### `CircularConvolve`

- **In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

- **Call:** `conv.CircularConvolve(x, k, out []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | nonempty and no longer than `x` |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `len(x)` samples |

- **Result:** Go type `(uint, error)`. Writes and returns `len(x)` samples in `U·V`.

- **Errors:** An input is empty, the kernel is longer than the signal, or output space is too short. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3, 4), reals(1, 1, 0, 0)
out := make([]conv.Real[float64], 4)
n := ok(conv.CircularConvolve(x, k, out))
show(n, out)
```

Printed result:

```text
4: 5 3 5 7
```

- **Method:** It sums wrapped input positions in kernel order.

### `CircularCorrelate`

- **In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

- **Call:** `conv.CircularCorrelate(x, k, out []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | nonempty and no longer than `x` |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `len(x)` samples |

- **Result:** Go type `(uint, error)`. Writes and returns `len(x)` samples in `U·V`.

- **Errors:** An input is empty, the kernel is longer than the signal, or output space is too short. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3, 4), reals(1, 1, 0, 0)
out := make([]conv.Real[float64], 4)
n := ok(conv.CircularCorrelate(x, k, out))
show(n, out)
```

Printed result:

```text
4: 3 5 7 5
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `CircularConvolve2d`

- **In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

- **Call:** `conv.CircularConvolve2d(x []S, rows int, k []S, kRows int, out []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | nonempty row-major grid in `U` | sample values are not restricted |
| `k` | `[]S` | `V` | nonempty row-major weights in `V` | each grid dimension must fit inside the corresponding signal dimension |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `len(x)` samples |
| `rows` | `int` | none | signal row count | positive and divides `len(x)` exactly |
| `k_rows` | `int` | none | kernel row count | positive and divides `len(k)` exactly |

- **Result:** Go type `(uint, error)`. Writes and returns `len(x)` samples in `U·V`.

- **Errors:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3, 4), reals(1, 1, 0, 0)
out := make([]conv.Real[float64], 4)
n := ok(conv.CircularConvolve2d(x, 2, k, 2, out))
show(n, out)
```

Printed result:

```text
4: 3 3 7 7
```

- **Method:** It sums wrapped input positions in kernel order.

### `CircularCorrelate2d`

- **In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

- **Call:** `conv.CircularCorrelate2d(x []S, rows int, k []S, kRows int, out []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | nonempty row-major grid in `U` | sample values are not restricted |
| `k` | `[]S` | `V` | nonempty row-major weights in `V` | each grid dimension must fit inside the corresponding signal dimension |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `len(x)` samples |
| `rows` | `int` | none | signal row count | positive and divides `len(x)` exactly |
| `k_rows` | `int` | none | kernel row count | positive and divides `len(k)` exactly |

- **Result:** Go type `(uint, error)`. Writes and returns `len(x)` samples in `U·V`.

- **Errors:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3, 4), reals(1, 1, 0, 0)
out := make([]conv.Real[float64], 4)
n := ok(conv.CircularCorrelate2d(x, 2, k, 2, out))
show(n, out)
```

Printed result:

```text
4: 3 3 7 7
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `ConvolveBatch`

- **In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

- **Call:** `conv.ConvolveBatch(x []S, lens []int, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs the kernel to fit every record |
| `out` | `[]S` | `U·V` | samples in `U·V` | space for the sum of `OutputLen` over all records |
| `lens` | `[]int` | `x` | sample counts for consecutive records within `x` | nonempty, all positive, with a checked sum equal to `len(x)` |
| `scratch` | `[]Complex[T]` | none | complex work elements | at least `FftScratchLen(max(lens), len(k))` |

- **Result:** Go type `(uint, error)`. Writes each record result in record order and returns their total sample count.

- **Errors:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `len(x)` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3, 4, 5), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 9)
scratch := make([]conv.Complex[float64], ok(conv.FftScratchLen(3, 3)))
n := ok(conv.ConvolveBatch(x, []int{3, 2}, k, conv.ModeFull, out, scratch))
show(n, out)
```

Printed result:

```text
9: 0 1 2.5 4 1.5 0 4 7 2.5
```

- **Method:** It applies automatic convolution separately to each record or lane.

### `CorrelateBatch`

- **In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

- **Call:** `conv.CorrelateBatch(x []S, lens []int, k []S, mode Mode, out []S, scratch []Complex[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs the kernel to fit every record |
| `out` | `[]S` | `U·V` | samples in `U·V` | space for the sum of `OutputLen` over all records |
| `lens` | `[]int` | `x` | sample counts for consecutive records within `x` | nonempty, all positive, with a checked sum equal to `len(x)` |
| `scratch` | `[]Complex[T]` | none | complex work elements | at least `FftScratchLen(max(lens), len(k))` |

- **Result:** Go type `(uint, error)`. Writes each record result in record order and returns their total sample count.

- **Errors:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `len(x)` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3, 4, 5), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 9)
scratch := make([]conv.Complex[float64], ok(conv.FftScratchLen(3, 3)))
n := ok(conv.CorrelateBatch(x, []int{3, 2}, k, conv.ModeFull, out, scratch))
show(n, out)
```

Printed result:

```text
9: 0.5 2 3.5 3 0 2 6.5 5 0
```

- **Method:** It applies automatic correlation separately to each record or lane.

### `ConvolveAxis`

- **In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:** `conv.ConvolveAxis(x []S, shape [2]int, axis int, k []S, mode Mode, out []S, scratch []Complex[T], lane []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs the kernel to fit the selected axis |
| `out` | `[]S` | `U·V` | samples in `U·V` | at least the product of the unchanged dimension and `OutputLen(shape[axis], len(k), mode)` |
| `shape` | `[2]int` | none | `[rows, cols]`, in samples | both positive; their checked product equals `len(x)` |
| `axis` | `int` | none | `0` for columns or `1` for rows | none |
| `scratch` | `[]Complex[T]` | none | complex work elements | at least `FftScratchLen(shape[axis], len(k))` |
| `lane` | `[]S` | none | temporary samples | for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], len(k), mode)`; axis 1 accepts an empty buffer |

- **Result:** Go type `(uint, error)`. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

- **Errors:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `len(x)` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3, 4, 5, 6), reals(1, 1)
out := make([]conv.Real[float64], 6)
scratch := make([]conv.Complex[float64], ok(conv.FftScratchLen(3, 2)))
lane := make([]conv.Real[float64], 3)
n := ok(conv.ConvolveAxis(x, [2]int{2, 3}, 1, k, conv.ModeSame, out, scratch, lane))
show(n, out)
```

Printed result:

```text
6: 1 3 5 4 9 11
```

- **Method:** It applies automatic convolution separately to each record or lane.

### `CorrelateAxis`

- **In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:** `conv.CorrelateAxis(x []S, shape [2]int, axis int, k []S, mode Mode, out []S, scratch []Complex[T], lane []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` needs the kernel to fit the selected axis |
| `out` | `[]S` | `U·V` | samples in `U·V` | at least the product of the unchanged dimension and `OutputLen(shape[axis], len(k), mode)` |
| `shape` | `[2]int` | none | `[rows, cols]`, in samples | both positive; their checked product equals `len(x)` |
| `axis` | `int` | none | `0` for columns or `1` for rows | none |
| `scratch` | `[]Complex[T]` | none | complex work elements | at least `FftScratchLen(shape[axis], len(k))` |
| `lane` | `[]S` | none | temporary samples | for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], len(k), mode)`; axis 1 accepts an empty buffer |

- **Result:** Go type `(uint, error)`. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

- **Errors:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `len(x)` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3, 4, 5, 6), reals(1, 1)
out := make([]conv.Real[float64], 6)
scratch := make([]conv.Complex[float64], ok(conv.FftScratchLen(3, 2)))
lane := make([]conv.Real[float64], 3)
n := ok(conv.CorrelateAxis(x, [2]int{2, 3}, 1, k, conv.ModeSame, out, scratch, lane))
show(n, out)
```

Printed result:

```text
6: 1 3 5 4 9 11
```

- **Method:** It applies automatic correlation separately to each record or lane.

### `NewOverlapSave`

- **In plain words:** Starts a filter that keeps earlier samples between calls. Use it for measurements that arrive in groups.

- **Call:** `conv.NewOverlapSave(k []S, block uint, scratch []Complex[T], history []S) (*OverlapSave[T, S], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `[]S` | `V` | nonempty weights in `V` | sample values are not restricted |
| `history` | `[]S` | `U` | mutable samples in `U` | exactly `len(k) - 1` elements; cleared at construction |
| `block` | `uint` | none | maximum input group length in samples | at least 1 |
| `scratch` | `[]Complex[T]` | none | complex work elements | at least `StreamScratchLen(len(k), block)`; borrowed for the object lifetime |

- **Result:** Go type `(*OverlapSave[T, S], error)`. Returns a filter object that borrows the supplied buffers.

- **Errors:** The kernel is empty or history has the wrong length. The block size can be zero, scratch can be too short, or a work length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Example:**

```go
k := reals(0, 1, 0.5)
scratch := make([]conv.Complex[float64], ok(conv.StreamScratchLen(3, 4)))
history := make([]conv.Real[float64], 2)
s := ok(conv.NewOverlapSave(k, 4, scratch, history))
fmt.Println(s != nil)
```

Printed result:

```text
true
```

- **Method:** It clears history and transforms the kernel once.

### `OverlapSave.Process`

- **In plain words:** Filters the next group of measurements. Earlier groups still affect the result until the filter no longer needs them.

- **Call:** `(s *OverlapSave[T, S]) Process(input, output []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | none | the filter object and its retained history | no unit |
| `input` | `[]S` | `U` | new samples in `U` | 1 to the configured `block` length |
| `output` | `[]S` | `U·V` | space in `U·V` | at least `len(input)` samples |

- **Result:** Go type `(uint, error)`. Writes one output per input, returns `len(input)`, and retains the recent inputs.

- **Errors:** Input is empty or longer than `block`, or output space is too short. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Example:**

```go
k := reals(0, 1, 0.5)
scratch := make([]conv.Complex[float64], ok(conv.StreamScratchLen(3, 4)))
history := make([]conv.Real[float64], 2)
s := ok(conv.NewOverlapSave(k, 4, scratch, history))
out := make([]conv.Real[float64], 3)
n := ok(s.Process(reals(1, 2, 3), out))
show(n, out)
```

Printed result:

```text
3: 0 1 2.5
```

- **Method:** It uses overlap-save and updates history.

### `OverlapSave.Flush`

- **In plain words:** Returns the filter results that remain after the last input. Use it to finish a record before starting a new one.

- **Call:** `(s *OverlapSave[T, S]) Flush(output []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | none | the filter object | no unit |
| `output` | `[]S` | `U·V` | space in `U·V` | at least `len(k) - 1` samples |

- **Result:** Go type `(uint, error)`. Writes and returns `len(k) - 1` tail samples and resets history for a new record.

- **Errors:** Output space is too short. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Example:**

```go
k := reals(0, 1, 0.5)
scratch := make([]conv.Complex[float64], ok(conv.StreamScratchLen(3, 4)))
history := make([]conv.Real[float64], 2)
s := ok(conv.NewOverlapSave(k, 4, scratch, history))
out := make([]conv.Real[float64], 3)
ok(s.Process(reals(1, 2, 3), out))
n := ok(s.Flush(out))
show(n, out)
```

Printed result:

```text
2: 4 1.5
```

- **Method:** It feeds zeros through the overlap-save filter and clears history.

### `NewDirectFir`

- **In plain words:** Starts a filter that can return each new result at once. Use it when a transform would delay the next result.

- **Call:** `conv.NewDirectFir[T](k, history []S) (*DirectFir[T, S], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `[]S` | `V` | nonempty weights in `V` | sample values are not restricted |
| `history` | `[]S` | `U` | mutable samples in `U` | exactly `len(k) - 1` elements; cleared at construction |

- **Result:** Go type `(*DirectFir[T, S], error)`. Returns a filter object that borrows the supplied buffers and kernel.

- **Errors:** The kernel is empty or history has the wrong length. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Example:**

```go
k := reals(0, 1, 0.5)
history := make([]conv.Real[float64], 2)
s := ok(conv.NewDirectFir[float64](k, history))
fmt.Println(s != nil)
```

Printed result:

```text
true
```

- **Method:** It clears history and keeps a reference to the weights.

### `DirectFir.Process`

- **In plain words:** Filters the next group of measurements. Earlier groups still affect the result until the filter no longer needs them.

- **Call:** `(s *DirectFir[T, S]) Process(input, output []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | none | the filter object and its retained history | no unit |
| `input` | `[]S` | `U` | new samples in `U` | at least one sample; no upper block limit |
| `output` | `[]S` | `U·V` | space in `U·V` | at least `len(input)` samples |

- **Result:** Go type `(uint, error)`. Writes one output per input, returns `len(input)`, and retains the recent inputs.

- **Errors:** Input is empty, or output space is too short. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Example:**

```go
k := reals(0, 1, 0.5)
history := make([]conv.Real[float64], 2)
s := ok(conv.NewDirectFir[float64](k, history))
out := make([]conv.Real[float64], 3)
n := ok(s.Process(reals(1, 2, 3), out))
show(n, out)
```

Printed result:

```text
3: 0 1 2.5
```

- **Method:** It sums current and retained samples with the weights.

### `DirectFir.Flush`

- **In plain words:** Returns the filter results that remain after the last input. Use it to finish a record before starting a new one.

- **Call:** `(s *DirectFir[T, S]) Flush(output []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | none | the filter object | no unit |
| `output` | `[]S` | `U·V` | space in `U·V` | at least `len(k) - 1` samples |

- **Result:** Go type `(uint, error)`. Writes and returns `len(k) - 1` tail samples and resets history for a new record.

- **Errors:** Output space is too short. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Example:**

```go
k := reals(0, 1, 0.5)
history := make([]conv.Real[float64], 2)
s := ok(conv.NewDirectFir[float64](k, history))
out := make([]conv.Real[float64], 3)
ok(s.Process(reals(1, 2, 3), out))
n := ok(s.Flush(out))
show(n, out)
```

Printed result:

```text
2: 4 1.5
```

- **Method:** It sums the remaining weighted history and clears it.

### `ComputeOverlapSave`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:** `conv.ComputeOverlapSave(x, k []S, block uint, out []S, scratch []Complex[T], history []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `len(x) + len(k) - 1` samples |
| `history` | `[]S` | `U` | temporary samples in `U` | exactly `len(k) - 1` elements |
| `block` | `uint` | none | input group length in samples | at least 1 |
| `scratch` | `[]Complex[T]` | none | complex work elements | at least `StreamScratchLen(len(k), block)` |

- **Result:** Go type `(uint, error)`. Writes and returns `len(x) + len(k) - 1` samples and resets history.

- **Errors:** An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3, 4, 5), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 7)
scratch := make([]conv.Complex[float64], ok(conv.StreamScratchLen(3, 4)))
history := make([]conv.Real[float64], 2)
n := ok(conv.ComputeOverlapSave(x, k, 4, out, scratch, history))
show(n, out)
```

Printed result:

```text
7: 0 1 2.5 4 5.5 7 2.5
```

- **Method:** It constructs a transform stream filter, processes the input, and flushes the tail.

### `ComputeDirectFir`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:** `conv.ComputeDirectFir(x, k, out, history []S) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]S` | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | `[]S` | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `out` | `[]S` | `U·V` | output space in `U·V` | at least `len(x) + len(k) - 1` samples |
| `history` | `[]S` | `U` | temporary samples in `U` | exactly `len(k) - 1` elements |

- **Result:** Go type `(uint, error)`. Writes and returns `len(x) + len(k) - 1` samples and resets history.

- **Errors:** An input is empty, history has the wrong length, or output space is too short. A required length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
x, k := reals(1, 2, 3, 4, 5), reals(0, 1, 0.5)
out := make([]conv.Real[float64], 7)
history := make([]conv.Real[float64], 2)
n := ok(conv.ComputeDirectFir(x, k, out, history))
show(n, out)
```

Printed result:

```text
7: 0 1 2.5 4 5.5 7 2.5
```

- **Method:** It constructs a direct stream filter, processes the input, and flushes the tail.

### `WienerDeconvolve`

- **In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

- **Call:** `conv.WienerDeconvolve(y, k []S, snr T, out []S, scratch []Complex[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `[]S` | `U` | observations in `U` | length is a nonzero power of two; sample values are not restricted |
| `k` | `[]S` | none | weights with no unit | between 1 and `len(y)` elements; sample values are not restricted |
| `snr` | `T` | none | signal-to-noise power ratio | no unit; finite and greater than zero |
| `out` | `[]S` | `U` | space in `U` | at least `len(y)` samples |
| `scratch` | `[]Complex[T]` | none | complex work elements | at least `WienerScratchLen(len(y))` |

- **Result:** Go type `(uint, error)`. Writes and returns `len(y)` estimated samples in `U`; the model joins the end to the start.

- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
y, k := reals(1, 2, 3, 4), reals(1, 0.5, 0, 0)
out := make([]conv.Real[float64], 4)
scratch := make([]conv.Complex[float64], ok(conv.WienerScratchLen(4)))
n := ok(conv.WienerDeconvolve(y, k, 100.0, out, scratch))
show(n, out)
```

Printed result:

```text
4: -0.492723 2.22401 1.88823 3.01766
```

- **Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.

### `WienerDeconvolveNsr`

- **In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

- **Call:** `conv.WienerDeconvolveNsr(y, k []S, nsr []T, out []S, scratch []Complex[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `[]S` | `U` | observations in `U` | length is a nonzero power of two; sample values are not restricted |
| `k` | `[]S` | none | weights with no unit | between 1 and `len(y)` elements; sample values are not restricted |
| `nsr` | `[]T` | none | noise-to-signal power ratios | no unit; exactly `len(y)` finite positive values in FFT bin order |
| `out` | `[]S` | `U` | space in `U` | at least `len(y)` samples |
| `scratch` | `[]Complex[T]` | none | complex work elements | at least `WienerScratchLen(len(y))` |

- **Result:** Go type `(uint, error)`. Writes and returns `len(y)` estimated samples in `U`; the model joins the end to the start.

- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
y, k := reals(1, 2, 3, 4), reals(1, 0.5, 0, 0)
out := make([]conv.Real[float64], 4)
scratch := make([]conv.Complex[float64], ok(conv.WienerScratchLen(4)))
nsr := []float64{0.01, 0.01, 0.01, 0.01}
n := ok(conv.WienerDeconvolveNsr(y, k, nsr, out, scratch))
show(n, out)
```

Printed result:

```text
4: -0.492723 2.22401 1.88823 3.01766
```

- **Method:** It applies a Wiener filter with one noise strength per frequency bin.

### `TikhonovGcv`

- **In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

- **Call:** `conv.TikhonovGcv(y, k []S, lambda T, scratch []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `[]S` | `U` | observations in `U` | length is a nonzero power of two; sample values are not restricted |
| `k` | `[]S` | none | weights with no unit | between 1 and `len(y)` elements; sample values are not restricted |
| `lambda` | `T` | none | smoothing strength | no unit; finite and greater than zero |
| `scratch` | `[]Complex[T]` | none | complex work elements | at least `WienerScratchLen(len(y))` |

- **Result:** Go type `(T, error)`. Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule.

- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
y, k := reals(1, 2, 3, 4), reals(1, 0.5, 0, 0)
scratch := make([]conv.Complex[float64], ok(conv.WienerScratchLen(4)))
fmt.Printf("%.6g\n", ok(conv.TikhonovGcv(y, k, 0.1, scratch)))
```

Printed result:

```text
2.62323
```

- **Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.

### `RichardsonLucy`

- **In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

- **Call:** `conv.RichardsonLucy(y, k []Real[T], iterations uint, out, scratch []Real[T]) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `[]S` | `U` | real `f32` or `f64` samples in `U` | nonempty, finite, and nonnegative |
| `k` | `[]S` | none | real weights with no unit | nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero |
| `iterations` | `uint` | none | correction count | at least 1; no unit |
| `out` | `[]S` | `U` | space in `U` | at least `len(y)` samples |
| `scratch` | `[]Complex[T]` | none | real work elements | at least `2 * len(y)` samples |

- **Result:** Go type `(uint, error)`. Writes and returns `len(y)` estimated samples in `U` for a circular filter model.

- **Errors:** A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Work length can exceed `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
y, k := reals(1, 2, 3, 2, 1), reals(0.25, 0.5, 0.25)
out := make([]conv.Real[float64], 5)
scratch := make([]conv.Real[float64], 15)
n := ok(conv.RichardsonLucy(y, k, 5, out, scratch))
show(n, out)
```

Printed result:

```text
5: 1.8468 3.65245 2.07193 0.689602 0.739225
```

- **Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.

### `MethodCost`

- **In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

- **Call:** `conv.MethodCost(method Method, nx, nk uint, complexSamples bool) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `Method` | none | `Direct`, `Fft`, or `OverlapAdd` | no unit |
| `nx` | `uint` | none | signal length in samples | 1 to `uint::MAX` |
| `nk` | `uint` | none | kernel length in samples | 1 to `uint::MAX` |
| `complex` | `bool` | none | true for complex samples, false for real samples | no unit |

- **Result:** Go type `(uint, error)`. Returns an estimated real-operation count, capped at `uint::MAX`; it is not a time in seconds.

- **Errors:** Either input length is zero, or the selected transform method needs a transform length that exceeds `uint`. Direct counts saturate without failure. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(ok(conv.MethodCost(conv.MethodDirect, 3, 3, false)))
```

Printed result:

```text
18
```

- **Method:** It counts operations with a fixed cost model.

### `ChooseMethod`

- **In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

- **Call:** `conv.ChooseMethod(nx, nk uint, complexSamples, finite bool) (Method, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | `uint` | none | signal length in samples | 1 to `uint::MAX` |
| `nk` | `uint` | none | kernel length in samples | 1 to `uint::MAX` |
| `complex` | `bool` | none | true for complex samples, false for real samples | no unit |
| `finite` | `bool` | none | true only when all input samples are finite | no unit |

- **Result:** Go type `(Method, error)`. Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`.

- **Errors:** Either input length is zero; unavailable transform sizes are skipped. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
m := ok(conv.ChooseMethod(3, 3, false, true))
fmt.Println(m, int(m))
```

Printed result:

```text
direct 0
```

- **Method:** It compares fixed operation estimates and chooses the least cost.

### `OutputLen`

- **In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

- **Call:** `conv.OutputLen(nx, nk uint, mode Mode) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | `uint` | none | signal length in samples | 1 to `uint::MAX` |
| `nk` | `uint` | none | kernel length in samples | 1 to `uint::MAX` |
| `mode` | `Mode` | none | `ModeFull`, `ModeSame`, or `ModeValid` | `Valid` requires `nk <= nx` |

- **Result:** Go type `(uint, error)`. Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.

- **Errors:** Either length is zero, Valid has `nk > nx`, or the Full length exceeds `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(ok(conv.OutputLen(3, 3, conv.ModeFull)))
```

Printed result:

```text
5
```

- **Method:** It selects the requested output window with checked integer arithmetic.

### `FftLen`

- **In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

- **Call:** `conv.FftLen(nx, nk uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | `uint` | none | signal length in samples | 1 to `uint::MAX` |
| `nk` | `uint` | none | kernel length in samples | 1 to `uint::MAX` |

- **Result:** Go type `(uint, error)`. Returns the smallest power of two at least `nx + nk - 1`, in samples.

- **Errors:** Either length is zero or the full length or its next power of two exceeds `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(ok(conv.FftLen(3, 3)))
```

Printed result:

```text
8
```

- **Method:** It rounds the full output length up to a power of two.

### `FftScratchLen`

- **In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

- **Call:** `conv.FftScratchLen(nx, nk uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | `uint` | none | signal length in samples | 1 to `uint::MAX` |
| `nk` | `uint` | none | kernel length in samples | 1 to `uint::MAX` |

- **Result:** Go type `(uint, error)`. Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`.

- **Errors:** Either length is zero or the transform or work length exceeds `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(ok(conv.FftScratchLen(3, 3)))
```

Printed result:

```text
20
```

- **Method:** It counts two transform buffers and their shared rotation factors.

### `OaBlockLen`

- **In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

- **Call:** `conv.OaBlockLen(nx, nk uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | `uint` | none | signal length in samples | 1 to `uint::MAX` |
| `nk` | `uint` | none | kernel length in samples | 1 to `uint::MAX` |

- **Result:** Go type `(uint, error)`. Returns an FFT length `N` in samples. It is the smaller of `FftLen(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.

- **Errors:** Either length is zero or the full transform length exceeds `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(ok(conv.OaBlockLen(3, 3)))
```

Printed result:

```text
8
```

- **Method:** It chooses a power-of-two transform length from the kernel size and full length.

### `OaScratchLen`

- **In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

- **Call:** `conv.OaScratchLen(nx, nk uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | `uint` | none | signal length in samples | 1 to `uint::MAX` |
| `nk` | `uint` | none | kernel length in samples | 1 to `uint::MAX` |

- **Result:** Go type `(uint, error)`. Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`.

- **Errors:** Either length is zero or a required transform or work length exceeds `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(ok(conv.OaScratchLen(3, 3)))
```

Printed result:

```text
20
```

- **Method:** It counts the overlap-add transform buffers and rotation factors.

### `StreamScratchLen`

- **In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

- **Call:** `conv.StreamScratchLen(nk, block uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nk` | `uint` | none | kernel length in samples | at least 1 |
| `block` | `uint` | none | maximum group length in samples | at least 1 |

- **Result:** Go type `(uint, error)`. Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.

- **Errors:** Either input is zero or a required length exceeds `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(ok(conv.StreamScratchLen(3, 4)))
```

Printed result:

```text
20
```

- **Method:** It rounds the combined group and history length up and counts transform work space.

### `WienerScratchLen`

- **In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

- **Call:** `conv.WienerScratchLen(ny uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ny` | `uint` | none | observed signal length in samples | a nonzero power of two |

- **Result:** Go type `(uint, error)`. Returns `2 * ny + ny / 2` complex elements.

- **Errors:** The length is zero, is not a power of two, or the work length exceeds `uint`. The function returns an `error`. It is `*InvalidInputError` for a bad argument: read its fields `Name` and `Reason`, and test it with `errors.Is(err, conv.ErrInvalidInput)`. It is `*NoValueError` for a length that does not fit in `uint`: test it with `errors.Is(err, conv.ErrNoValue)`. To correct it, change the argument that `Name` gives.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(ok(conv.WienerScratchLen(4)))
```

Printed result:

```text
10
```

- **Method:** It counts two transform buffers and rotation factors.

### `NewComplex`

- **In plain words:** Makes a number with two parts. Use it to supply a complex sample.

- **Call:** `conv.NewComplex(re, im T) Complex[T]`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | real part | `f32` or `f64`; any value |
| `im` | `T` | none | imaginary part of the same type and unit | any value |

- **Result:** Go type `Complex[T]`. Returns a complex number with the supplied parts.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
z := conv.NewComplex(1.0, 2.0)
fmt.Println(z.Re, z.Im)
```

Printed result:

```text
1 2
```

- **Method:** It stores the two parts.

### `Complex.Conj`

- **In plain words:** Changes the direction of the imaginary part. Use it when a complex pattern needs its conjugate.

- **Call:** `(z Complex[T]) Conj() Complex[T]`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | none | complex number | any parts in the same unit |

- **Result:** Go type `Complex[T]`. Returns the conjugate, in the input unit.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(conv.NewComplex(1.0, 2.0).Conj())
```

Printed result:

```text
{1 -2}
```

- **Method:** It negates the imaginary part.

### `Complex.Scale`

- **In plain words:** Changes the size of a complex sample by a real factor. Use it to change the sample gain.

- **Call:** `(z Complex[T]) Scale(s T) Complex[T]`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | `U` | complex sample in `U` | any parts |
| `s` | `T` | `V` | real factor in `V` | any value |

- **Result:** Go type `Complex[T]`. Returns a complex product in `U·V`.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(conv.NewComplex(1.0, 2.0).Scale(3))
```

Printed result:

```text
{3 6}
```

- **Method:** It multiplies each part by the factor.

### `Complex.NormSqr`

- **In plain words:** Tells you the squared size of a complex number. Use it when you need a power-like value.

- **Call:** `(z Complex[T]) NormSqr() T`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | `U` | complex number in `U` | any parts |

- **Result:** Go type `T`. Returns the squared magnitude in `U²`; intermediate squares can overflow.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(conv.NewComplex(3.0, 4.0).NormSqr())
```

Printed result:

```text
25
```

- **Method:** It sums the squares of both parts.

### `Complex.Abs`

- **In plain words:** Tells you the size of a complex number without its direction. Use it to compare sample sizes.

- **Call:** `(z Complex[T]) Abs() T`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | `U` | complex number in `U` | any parts |

- **Result:** Go type `T`. Returns its magnitude in `U`.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(conv.NewComplex(3.0, 4.0).Abs())
```

Printed result:

```text
5
```

- **Method:** It uses `libm` through the real type hypot operation.

### `Complex.IsFinite`

- **In plain words:** Checks whether both parts can describe finite measurements. Use it before a calculation that must exclude invalid numbers.

- **Call:** `(z Complex[T]) IsFinite() bool`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | none | complex number | any parts and unit |

- **Result:** Go type `bool`. Returns true only when both parts are finite; no unit.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Single precision:** Use `float32` samples, for example `conv.Real[float32]`. The call is the same.

- **Example:**

```go
fmt.Println(conv.NewComplex(3.0, 4.0).IsFinite())
```

Printed result:

```text
true
```

- **Method:** It checks the finite flag of each part.

### `Sample.Conj`

- **In plain words:** Gets the conjugate of a sample without choosing a real or complex path. Use it in code that accepts either sample type.

- **Call:** `(r Real[T]) Conj() Real[T]`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | `U` | any supported sample in `U` | none |

- **Result:** Go type `Real[T]`. Returns the conjugate in `U`; a real value is unchanged.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```go
fmt.Println(conv.Real[float64]{Value: -2}.Conj())
```

Printed result:

```text
{-2}
```

- **Method:** It negates the imaginary part for complex samples.

### `Sample.ToComplex`

- **In plain words:** Gives any sample a complex form. Use it before work that needs two number parts.

- **Call:** `(r Real[T]) ToComplex() Complex[T]`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | `U` | any supported sample in `U` | none |

- **Result:** Go type `Complex[T]`. Returns a complex sample in `U`; a real input gets a zero imaginary part.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```go
fmt.Println(conv.Real[float64]{Value: -2}.ToComplex())
```

Printed result:

```text
{-2 0}
```

- **Method:** It copies existing parts or adds a zero part.

### `Sample.FromComplex`

- **In plain words:** Gets a sample from a complex value. Use it when transform work must return to the original sample type.

- **Call:** `(r Real[T]) FromComplex(c Complex[T]) Real[T]`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `see the call` | `U` | any complex value in `U` | target is a supported sample type |

- **Result:** Go type `Real[T]`. Returns the complex value or just its real part, in `U`, according to the target type.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```go
fmt.Println(conv.Real[float64]{}.FromComplex(conv.NewComplex(3.0, 4.0)))
```

Printed result:

```text
{3}
```

- **Method:** It copies both parts for a complex target and keeps only the real part for a real target.

### `Sample.Scale`

- **In plain words:** Changes the size of a real or complex sample. Use it in a filter that accepts either type.

- **Call:** `(r Real[T]) Scale(s T) Real[T]`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | `U` | any supported sample in `U` | none |
| `s` | `T` | `V` | any real factor in `V`, of the sample real type | none |

- **Result:** Go type `Real[T]`. Returns the product in `U·V`.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```go
fmt.Println(conv.Real[float64]{Value: 1.5}.Scale(2))
```

Printed result:

```text
{3}
```

- **Method:** It multiplies the sample parts by the real factor.

### `Sample.Modulus`

- **In plain words:** Tells you the size of a sample of either kind. Use it when the sign or complex direction does not matter.

- **Call:** `(r Real[T]) Modulus() T`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | `U` | any supported sample in `U` | none |

- **Result:** Go type `T`. Returns a real magnitude in `U`.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```go
fmt.Println(conv.Real[float64]{Value: -2}.Modulus())
```

Printed result:

```text
2
```

- **Method:** It uses absolute value for real samples and `libm` hypot for complex samples.

### `Sample.IsFinite`

- **In plain words:** Checks all parts of a sample for finite values. Use it in code that accepts real or complex measurements.

- **Call:** `(r Real[T]) IsFinite() bool`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `receiver` | none | any supported sample and unit | none |

- **Result:** Go type `bool`. Returns true only when every part is finite; no unit.

- **Errors:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```go
fmt.Println(conv.Real[float64]{Value: 1.5}.IsFinite())
```

Printed result:

```text
true
```

- **Method:** It checks the finite flag of each part.

---

### `UpfirdnLen`

- **In plain words:** Tells you how many samples `upfirdn` writes.

- **Call:** `conv.UpfirdnLen(nx, nh, up, down uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx, nh` | `uint` | samples | lengths of the signal and the filter | at least 1 |
| `up, down` | `uint` | none | integer factors | at least 1 |

- **Result:** Returns the number of output samples, `ceil(((nx-1)*up+nh)/down)`.

- **Errors:** The function returns an `error`: An argument is not valid (the error names it), or a length does not fit in `uint` (`ErrNoValue`). It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
fmt.Println(ok(conv.UpfirdnLen(4, 3, 2, 3)))
```

Printed result:

```text
3
```

### `Upfirdn`

- **In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

- **Call:** `conv.Upfirdn[T Float](x, h []T, up, down uint, out []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, h` | `[]T` | signal unit | signal and filter | not empty |
| `up, down` | `uint` | none | integer factors | at least 1 |
| `out` | `[]T` | signal unit | output | at least `UpfirdnLen` values |

- **Result:** Writes and returns the number of output samples.

- **Errors:** The function returns an `error`: An argument is not valid or `out` is too short; the error names the argument. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
out := make([]float64, 6)
n := ok(conv.Upfirdn([]float64{1, 2, 3}, []float64{1, 1}, 2, 1, out))
fmt.Printf("%d %.4f\n", n, out)
```

Printed result:

```text
6 [1.0000 1.0000 2.0000 2.0000 3.0000 3.0000]
```

### `UpfirdnU`

- **In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

- **Call:** `conv.UpfirdnU[T Float](x, h []T, up, down uint, stdDev, out, outStd []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, h` | `[]T` | signal unit | signal and filter | not empty |
| `up, down` | `uint` | none | integer factors | at least 1 |
| `stdDev` | `[]T` | signal unit | standard deviation of each sample of `x` | length 1 or `len(x)`, finite, not negative |
| `out, outStd` | `[]T` | signal unit | values and their standard deviations | at least `UpfirdnLen` values each |

- **Result:** Writes the values and their standard deviations; returns the number of output samples.

- **Errors:** The function returns an `error`: An argument of `Upfirdn` is not valid, or `stdDev` is negative, not finite or of the wrong length. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
out, std := make([]float64, 6), make([]float64, 6)
n := ok(conv.UpfirdnU([]float64{1, 2, 3}, []float64{1, 1}, 2, 1, []float64{0.5}, out, std))
fmt.Printf("%d %.4f\n", n, std)
```

Printed result:

```text
6 [0.5000 0.5000 0.5000 0.5000 0.5000 0.5000]
```

### `ResamplePolyLen`

- **In plain words:** Tells you how many samples the polyphase resampler writes.

- **Call:** `conv.ResamplePolyLen(nx, up, down uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | `uint` | samples | signal length | at least 1 |
| `up, down` | `uint` | none | integer factors | at least 1 |

- **Result:** Returns `ceil(nx*up/down)`.

- **Errors:** The function returns an `error`: An argument is not valid or the product does not fit in `uint`. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
fmt.Println(ok(conv.ResamplePolyLen(20, 2, 1)))
```

Printed result:

```text
40
```

### `KaiserFilterLen`

- **In plain words:** Tells you how many taps the designed low-pass filter has.

- **Call:** `conv.KaiserFilterLen(up, down, halfWidth uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `up, down` | `uint` | none | integer factors | at least 1 |
| `halfWidth` | `uint` | periods of the cut-off | half width of the filter | at least 1 |

- **Result:** Returns `2*halfWidth*max(up,down)+1` for the reduced ratio.

- **Errors:** The function returns an `error`: An argument is not valid or the length does not fit in `uint`. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
fmt.Println(ok(conv.KaiserFilterLen(2, 1, 4)))
```

Printed result:

```text
17
```

### `KaiserLowpass`

- **In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

- **Call:** `conv.KaiserLowpass[T Float](up, down, halfWidth uint, beta T, h []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `up, down` | `uint` | none | integer factors | at least 1 |
| `halfWidth` | `uint` | periods | half width | at least 1 |
| `beta` | `T` | none | window shape | finite, 0 to 100 |
| `h` | `[]T` | none | filter | at least `KaiserFilterLen` values |

- **Result:** Writes the filter and returns its length; its gain is `up`.

- **Errors:** The function returns an `error`: An argument is not valid (`beta` outside 0 to 100, for example) or `h` is too short. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
h := make([]float64, 9)
n := ok(conv.KaiserLowpass(2, 1, 2, 6.0, h))
fmt.Printf("%d %.4f\n", n, h)
```

Printed result:

```text
9 [0.0000 -0.0347 0.0000 0.5352 1.0000 0.5352 0.0000 -0.0347 0.0000]
```

### `ResamplePoly`

- **In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

- **Call:** `conv.ResamplePoly[T Float](x []T, up, down uint, h, out []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | signal unit | signal | not empty |
| `up, down` | `uint` | none | integer factors | at least 1 |
| `h` | `[]T` | none | filter | odd length |
| `out` | `[]T` | signal unit | output | at least `ResamplePolyLen` values |

- **Result:** Writes and returns `ceil(len(x)*up/down)` samples; the delay of `h` is removed.

- **Errors:** The function returns an `error`: An argument is not valid, `h` has an even length, or `out` is too short. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
out := make([]float64, 6)
n := ok(conv.ResamplePoly([]float64{1, 2, 3}, 2, 1, []float64{0.5, 1, 0.5}, out))
fmt.Printf("%d %.4f\n", n, out)
```

Printed result:

```text
6 [1.0000 1.5000 2.0000 2.5000 3.0000 1.5000]
```

### `ResamplePolyU`

- **In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

- **Call:** `conv.ResamplePolyU[T Float](x []T, up, down uint, h, stdDev, out, outStd []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, h` | `[]T` | signal unit | signal and odd-length filter | not empty |
| `up, down` | `uint` | none | integer factors | at least 1 |
| `stdDev` | `[]T` | signal unit | standard deviation of each sample | length 1 or `len(x)` |
| `out, outStd` | `[]T` | signal unit | values and standard deviations | at least `ResamplePolyLen` each |

- **Result:** Writes values and standard deviations; returns the sample count.

- **Errors:** The function returns an `error`: An argument of `ResamplePoly` is not valid, or `stdDev` is not valid. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
out, std := make([]float64, 6), make([]float64, 6)
n := ok(conv.ResamplePolyU([]float64{1, 2, 3}, 2, 1, []float64{0.5, 1, 0.5}, []float64{0.1}, out, std))
fmt.Printf("%d %.4f\n", n, std)
```

Printed result:

```text
6 [0.1000 0.0707 0.1000 0.0707 0.1000 0.0500]
```

### `ResamplePolyKaiser`

- **In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

- **Call:** `conv.ResamplePolyKaiser[T Float](x []T, up, down, halfWidth uint, beta T, out, filter []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | signal unit | signal | not empty |
| `up, down, halfWidth, beta` | `uint, T` | none | ratio and filter design | as `KaiserLowpass` |
| `out` | `[]T` | signal unit | output | at least `ResamplePolyLen` values |
| `filter` | `[]T` | none | space for the designed filter | at least `KaiserFilterLen` values |

- **Result:** Writes and returns the resampled samples; the designed filter stays in `filter`.

- **Errors:** The function returns an `error`: An argument is not valid; the error names it. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
out, filter := make([]float64, 4), make([]float64, 9)
n := ok(conv.ResamplePolyKaiser([]float64{1, 1, 1, 1}, 1, 1, 4, 6.0, out, filter))
fmt.Printf("%d %.4f\n", n, out)
```

Printed result:

```text
4 [1.0000 1.0000 1.0000 1.0000]
```

### `ResampleFourier`

- **In plain words:** Resamples a periodic signal to a new length.

- **Call:** `conv.ResampleFourier[T Float](x, out []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | signal unit | periodic signal | not empty |
| `out` | `[]T` | signal unit | output; its length is the new length | not empty |

- **Result:** Writes `len(out)` samples and returns that number.

- **Errors:** The function returns an `error`: `x` or `out` is empty. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
out := make([]float64, 8)
n := ok(conv.ResampleFourier([]float64{1, 0, -1, 0}, out))
fmt.Printf("%d %.4f\n", n, out)
```

Printed result:

```text
8 [1.0000 0.7071 0.0000 -0.7071 -1.0000 -0.7071 -0.0000 0.7071]
```

### `ResampleFourierU`

- **In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

- **Call:** `conv.ResampleFourierU[T Float](x, stdDev, out, outStd []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | signal unit | periodic signal | not empty |
| `stdDev` | `[]T` | signal unit | standard deviation of each sample | length 1 or `len(x)` |
| `out, outStd` | `[]T` | signal unit | values and standard deviations | same length, not empty |

- **Result:** Writes values and standard deviations; returns `len(out)`.

- **Errors:** The function returns an `error`: An argument is not valid; the error names it. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
out, std := make([]float64, 8), make([]float64, 8)
n := ok(conv.ResampleFourierU([]float64{1, 0, -1, 0}, []float64{0.1}, out, std))
fmt.Printf("%d %.4f\n", n, std)
```

Printed result:

```text
8 [0.1000 0.0866 0.1000 0.0866 0.1000 0.0866 0.1000 0.0866]
```

### `SavgolCoeffsWorkLen`

- **In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

- **Call:** `conv.SavgolCoeffsWorkLen(window, degree uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window` | `uint` | samples | filter window | odd, at least 1 |
| `degree` | `uint` | none | polynomial degree | less than `window` |

- **Result:** Returns `window + 6*(degree+1)` work values.

- **Errors:** The function returns an `error`: `window` or `degree` is not valid. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
fmt.Println(ok(conv.SavgolCoeffsWorkLen(5, 2)))
```

Printed result:

```text
23
```

### `SavgolFilterWorkLen`

- **In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

- **Call:** `conv.SavgolFilterWorkLen(window, degree uint) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window` | `uint` | samples | filter window | odd, at least 1 |
| `degree` | `uint` | none | polynomial degree | less than `window` |

- **Result:** Returns `2*window + 6*(degree+1)` work values.

- **Errors:** The function returns an `error`: `window` or `degree` is not valid. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
fmt.Println(ok(conv.SavgolFilterWorkLen(5, 2)))
```

Printed result:

```text
28
```

### `SavgolCoeffs`

- **In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

- **Call:** `conv.SavgolCoeffs[T Float](window, degree, deriv uint, delta T, coeffs []T, work []float64) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window, degree, deriv` | `uint` | none | window, polynomial degree, derivative order | odd window; degree < window; deriv <= degree |
| `delta` | `T` | sample spacing | spacing of the samples | finite, positive |
| `coeffs` | `[]T` | none | weights; `coeffs[t]` is for offset `t-window/2` | at least `window` values |
| `work` | `[]float64` | none | work space | at least `SavgolCoeffsWorkLen` values |

- **Result:** Writes the weights and returns `window`.

- **Errors:** The function returns an `error`: An argument is not valid; the error names it. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
c := make([]float64, 5)
n := ok(conv.SavgolCoeffs(5, 2, 0, 1.0, c, make([]float64, 23)))
fmt.Printf("%d %.4f\n", n, c)
```

Printed result:

```text
5 [-0.0857 0.3429 0.4857 0.3429 -0.0857]
```

### `SavgolFilter`

- **In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

- **Call:** `conv.SavgolFilter[T Float](x []T, spec SavgolSpec[T], edge Edge, cval T, out []T, work []float64) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | signal unit | signal | not empty |
| `spec` | `SavgolSpec[T]` | mixed | fields `Window`, `Degree`, `Deriv`, `Delta` | as `SavgolCoeffs` |
| `edge, cval` | `Edge, T` | signal unit | edge mode and constant | `EdgePolynomial` needs `len(x) >= Window` |
| `out` | `[]T` | signal unit | output | at least `len(x)` values |
| `work` | `[]float64` | none | work space | at least `SavgolFilterWorkLen` values |

- **Result:** Writes and returns `len(x)` samples.

- **Errors:** The function returns an `error`: An argument is not valid; the error names it. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
x := []float64{1, 4, 9, 16, 25, 36}
out := make([]float64, 6)
spec := conv.SavgolSpec[float64]{Window: 5, Degree: 2, Deriv: 0, Delta: 1}
n := ok(conv.SavgolFilter(x, spec, conv.EdgePolynomial, 0, out, make([]float64, 28)))
fmt.Printf("%d %.4f\n", n, out)
```

Printed result:

```text
6 [1.0000 4.0000 9.0000 16.0000 25.0000 36.0000]
```

### `SavgolFilterU`

- **In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

- **Call:** `conv.SavgolFilterU[T Float](x []T, spec SavgolSpec[T], edge Edge, cval T, stdDev, out, outStd []T, work []float64) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, spec, edge, cval` |  |  | as `SavgolFilter` |  |
| `stdDev` | `[]T` | signal unit | standard deviation of each sample | length 1 or `len(x)` |
| `out, outStd` | `[]T` | signal unit | values and standard deviations | at least `len(x)` each |

- **Result:** Writes values and standard deviations; returns `len(x)`.

- **Errors:** The function returns an `error`: An argument of `SavgolFilter` is not valid, or `stdDev` is not valid. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
x := []float64{1, 4, 9, 16, 25, 36}
out, std := make([]float64, 6), make([]float64, 6)
spec := conv.SavgolSpec[float64]{Window: 5, Degree: 2, Deriv: 0, Delta: 1}
n := ok(conv.SavgolFilterU(x, spec, conv.EdgePolynomial, 0, []float64{0.1}, out, std, make([]float64, 28)))
fmt.Printf("%d %.4f\n", n, std)
```

Printed result:

```text
6 [0.0941 0.0609 0.0697 0.0697 0.0609 0.0941]
```

### `GaussianKernelLen`

- **In plain words:** Tells you how many taps a Gaussian kernel has.

- **Call:** `conv.GaussianKernelLen[T Float](sigma, truncate T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | `T` | samples | width of the Gaussian | finite, positive |
| `truncate` | `T` | sigma | cut-off in widths | finite, positive |

- **Result:** Returns `2*ceil(truncate*sigma)+1`.

- **Errors:** The function returns an `error`: `sigma` or `truncate` is not valid. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
fmt.Println(ok(conv.GaussianKernelLen(1.0, 4.0)))
```

Printed result:

```text
9
```

### `GaussianKernel`

- **In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

- **Call:** `conv.GaussianKernel[T Float](sigma T, order uint, truncate T, kernel []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma, truncate` | `T` | samples, sigma | width and cut-off | finite, positive |
| `order` | `uint` | none | 0 for the Gaussian, 1 or 2 for its derivatives | 0, 1 or 2 |
| `kernel` | `[]T` | none | taps | at least `GaussianKernelLen` values |

- **Result:** Writes the taps and returns their number.

- **Errors:** The function returns an `error`: An argument is not valid; the error names it. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
k := make([]float64, 5)
n := ok(conv.GaussianKernel(1.0, 0, 2.0, k))
fmt.Printf("%d %.4f\n", n, k)
```

Printed result:

```text
5 [0.0545 0.2442 0.4026 0.2442 0.0545]
```

### `GaussianFilter1d`

- **In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

- **Call:** `conv.GaussianFilter1d[T Float](x []T, sigma T, order uint, truncate T, edge Edge, cval T, kernel, out []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | signal unit | signal | not empty |
| `sigma, order, truncate` | `T, uint, T` | as `GaussianKernel` | kernel design |  |
| `edge, cval` | `Edge, T` | signal unit | edge mode and constant | `EdgePolynomial` is not allowed |
| `kernel, out` | `[]T` |  | taps and output | `GaussianKernelLen` and `len(x)` values |

- **Result:** Writes and returns `len(x)` samples.

- **Errors:** The function returns an `error`: An argument is not valid; the error names it. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
x := []float64{0, 0, 4, 0, 0}
out := make([]float64, 5)
n := ok(conv.GaussianFilter1d(x, 1.0, 0, 2.0, conv.EdgeReflect, 0, make([]float64, 5), out))
fmt.Printf("%d %.4f\n", n, out)
```

Printed result:

```text
5 [0.2180 0.9768 1.6105 0.9768 0.2180]
```

### `GaussianFilter1dU`

- **In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

- **Call:** `conv.GaussianFilter1dU[T Float](x []T, spec GaussianSpec[T], edge Edge, cval T, stdDev, kernel, out, outStd []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, edge, cval` |  |  | as `GaussianFilter1d` |  |
| `spec` | `GaussianSpec[T]` |  | one `Sigma`, one `Order` and `Truncate` |  |
| `stdDev` | `[]T` | signal unit | standard deviation of each sample | length 1 or `len(x)` |
| `kernel, out, outStd` | `[]T` |  | taps, values, standard deviations |  |

- **Result:** Writes values and standard deviations; returns `len(x)`.

- **Errors:** The function returns an `error`: An argument of `GaussianFilter1d` is not valid, or `stdDev` is not valid. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
x := []float64{0, 0, 4, 0, 0}
out, std := make([]float64, 5), make([]float64, 5)
spec := conv.GaussianSpec[float64]{Sigma: []float64{1}, Order: []uint{0}, Truncate: 2}
n := ok(conv.GaussianFilter1dU(x, spec, conv.EdgeReflect, 0, []float64{0.1}, make([]float64, 5), out, std))
fmt.Printf("%d %.4f\n", n, std)
```

Printed result:

```text
5 [0.0715 0.0560 0.0536 0.0560 0.0715]
```

### `GaussianFilter2d`

- **In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

- **Call:** `conv.GaussianFilter2d[T Float](x []T, shape [2]int, spec GaussianSpec[T], edge Edge, cval T, kernel, work, out []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | signal unit | row-major image | at least `shape[0]*shape[1]` values |
| `shape` | `[2]int` | samples | rows and columns | each at least 1 |
| `spec` | `GaussianSpec[T]` |  | two `Sigma`, two `Order` and `Truncate` |  |
| `kernel, work, out` | `[]T` |  | taps and work and output | `work` and `out` hold `shape[0]*shape[1]` values |

- **Result:** Writes the image and returns its sample count.

- **Errors:** The function returns an `error`: An argument is not valid; the error names it. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
x := []float64{0, 0, 0, 0, 9, 0, 0, 0, 0}
out := make([]float64, 9)
spec := conv.GaussianSpec[float64]{Sigma: []float64{1, 1}, Order: []uint{0, 0}, Truncate: 1}
n := ok(conv.GaussianFilter2d(x, [2]int{3, 3}, spec, conv.EdgeConstant, 0, make([]float64, 3), make([]float64, 9), out))
fmt.Printf("%d %.3f\n", n, out)
```

Printed result:

```text
9 [0.676 1.115 0.676 1.115 1.838 1.115 0.676 1.115 0.676]
```

### `GaussianFilter3d`

- **In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

- **Call:** `conv.GaussianFilter3d[T Float](x []T, shape [3]int, spec GaussianSpec[T], edge Edge, cval T, kernel, work, out []T) (uint, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | signal unit | row-major volume | at least `shape[0]*shape[1]*shape[2]` values |
| `shape` | `[3]int` | samples | size on each axis | each at least 1 |
| `spec` | `GaussianSpec[T]` |  | three `Sigma`, three `Order` and `Truncate` |  |
| `kernel, work, out` | `[]T` |  | taps and work and output | `work` and `out` hold the whole volume |

- **Result:** Writes the volume and returns its sample count.

- **Errors:** The function returns an `error`: An argument is not valid; the error names it. It is `*InvalidInputError` for a bad argument (fields `Name` and `Reason`; `errors.Is(err, conv.ErrInvalidInput)`).

- **Single precision:** Use `[]float32` samples; the call is the same.

- **Example:**

```go
x := make([]float64, 8)
x[0] = 8
out := make([]float64, 8)
spec := conv.GaussianSpec[float64]{Sigma: []float64{1, 1, 1}, Order: []uint{0, 0, 0}, Truncate: 1}
n := ok(conv.GaussianFilter3d(x, [3]int{2, 2, 2}, spec, conv.EdgeReflect, 0, make([]float64, 3), make([]float64, 8), out))
fmt.Printf("%d %.3f\n", n, out)
```

Printed result:

```text
8 [3.060 1.155 1.155 0.436 1.155 0.436 0.436 0.165]
```

## Errors

Every function that can fail returns an `error` as its last result. The error is one of two types:

- `*InvalidInputError`: an argument is not valid. Its field `Name` gives the argument and its field `Reason` gives the cause. Its text is `invalid input {Name}: {Reason}`.
- `*NoValueError`: a required length does not fit in `uint`. Its field `Reason` gives the cause. Its text is `no value: {Reason}`.

Test the kind with `errors.Is(err, conv.ErrInvalidInput)` or `errors.Is(err, conv.ErrNoValue)`. Read the fields with `errors.As(err, &input)`, where `var input *conv.InvalidInputError`, or with `var missing *conv.NoValueError`. When more than one argument is wrong, the error names the first one that the function checks.

## Number types

- `Float` is `float32` or `float64`. Use the same one in all arguments of a call.
- `Real[T]` holds one real sample in its field `Value`. Build one with `conv.Real[float64]{Value: 1}`.
- `Complex[T]` holds a complex sample in the fields `Re` and `Im`. Build one with `conv.NewComplex(1.0, 2.0)`.
- Lengths and block sizes are `uint`. Indexes and counts of rows are `int`.
- `Mode` is `conv.ModeFull`, `conv.ModeSame` or `conv.ModeValid`. `Method` is `conv.MethodDirect`, `conv.MethodFft` or `conv.MethodOverlapAdd`.
- Output, scratch and history buffers belong to you. Make them before the call.

## Words to know

- A **sample** is one value in a list of measurements.
- A **signal** is an ordered list of samples.
- A **kernel** is a short list of weights that describes a filter or a pattern.
- A **filter** changes a signal with a chosen set of weights.
- **Convolution** applies the kernel at each position to combine nearby samples.
- **Correlation** measures how well a pattern matches a signal at each shift.
- **Deconvolution** estimates a signal before a known filter changed it.
- **Noise** is an unwanted change in a measurement.
- A **circular** signal repeats, so its end joins its start.
- A **buffer** is space that your program supplies to hold values.
- **Scratch** is a buffer used for temporary work; its final values have no specified meaning.
- **History** is a buffer that holds earlier input samples for the next call.
- A **block** is a group of samples processed in one step.
- A **complex number** has a real part and an imaginary part.
- A **conjugate** changes the sign of a complex number's imaginary part.
- A **magnitude** is a number's distance from zero.
- A **real number** has no imaginary part.
- A **floating-point number** stores an approximate real value with limited precision.
- **NaN** means that a floating-point value is not a number.
- A **finite** value is neither NaN nor positive or negative infinity.
- An **FFT**, or fast Fourier transform, separates a signal into frequency parts.
- **Frequency** says how often a change repeats.
- A **frequency bin** is one position in the transform's list of frequency parts.
- **Overlap-add** filters blocks with an FFT and adds their shared output parts.
- **Overlap-save** filters blocks with an FFT and discards their repeated output parts.
- A **FIR**, or finite impulse response filter, uses a fixed, finite list of weights.
- **Regularization** limits the effect of noise when a filter is undone.
- A **signal-to-noise power ratio** compares the wanted signal power with the unwanted noise power.
- A **noise-to-signal power ratio** compares the same powers in the opposite order.
- A **Wiener filter** undoes a circular filter with a supplied signal-to-noise estimate.
- **Tikhonov smoothing** limits unstable changes with a positive strength setting.
- **GCV**, or generalized cross-validation, gives a score to compare smoothing settings.
- **Richardson-Lucy** recovery repeatedly corrects a nonnegative signal estimate.
- A **row-major** grid stores each row's samples together, in row order.
- An **axis** selects rows or columns of a grid.
- A **sealed trait** permits only the implementations supplied by this library.
- A **power of two** is a whole number made by starting at 1 and repeatedly doubling it.
- A **rotation factor** is a complex weight used within a transform.
- A **residual** is the part left after an estimate is removed.
- A **gain** is a factor that changes a sample's size.
- **Overflow** occurs when a result is too large for its number type.

## Accuracy

The library was checked against independent answers. For the length and choice functions, the answers must match exactly. For functions that return samples, a computer compared the results with values from high-precision arithmetic and from other trusted tools. The checks cover 3395 cases in total, including cases that must give an error.

The largest error that was seen is 4.050e+00. It is for `convolve_auto` with `f32` samples. The unit is `eps * scale + tiny`, where `eps` is the smallest relative step of the number type. This is not a percentage. Every case stayed inside its set tolerance. The tolerance is a fixed multiple of that unit. The full report is [validation-report.json](https://github.com/ricemath/ricemath-conv/blob/main/docs/validation-report.json). These numbers come from the Rust library.

The Go package follows the steps of the Rust code, but it can differ from Rust in the last bits. Go computes `float32` results in `float64` and then rounds them. The Go tests replay the same cases and keep every result inside its tolerance.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.2`. The version is the version of the Rust crate that this module ports. Version 0 makes no stability promise: the API can change before version 1. The list of changes is in [CHANGELOG.md](CHANGELOG.md).

## Release notes

The Go package has these features of the library:

- The library filters a signal with direct sums, a fast Fourier transform (FFT), or overlap-add, which filters smaller blocks.
- It finds where a known pattern matches a signal with correlation.
- `Full` keeps all outputs, `Same` keeps the signal length, and `Valid` keeps only positions where the kernel fits.
- It filters or compares repeating signals with circular convolution and correlation.
- It estimates a signal before a known circular filter with a Wiener filter and a supplied signal-to-noise ratio.
- It has helper functions that tell you how much output and scratch space to supply.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-conv/issues).

## Documentation

- API reference: https://pkg.go.dev/ricemath.com/conv
- Guide: https://github.com/ricemath/ricemath-conv/blob/HEAD/docs/go.md
- How to contribute: [CONTRIBUTING.md](CONTRIBUTING.md)

## License

The licence is MIT OR Apache-2.0, at your option. The texts are in [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).



Reason: this language page does not wrap the exact-integer, three-dimensional and L-curve functions yet; they exist in the Rust library only.

## Technical notes

This part is for people who work on the package.

### Results and bits

Go functions follow the steps of the Rust code. Go's `math` transcendental functions do not use the libm algorithms, and the Go port computes the `float32` versions in `float64` before rounding. Results can differ from Rust in the last bits: they are not guaranteed to be bit-identical to Rust. The Go tests hold every replayed result within the tolerance of its fixture row, using the same bounds as the Rust tests (elementwise for direct sums, norm bounds for FFT methods).

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product so no architecture fuses it into an FMA. This also applies to complex products. Inputs and outputs retain IEEE NaN and infinity behavior: direct methods keep their effects local; FFT convolution and overlap-add make all outputs NaN for a nonfinite input. Automatic selection uses direct sums for nonfinite input; overlap-save and Wiener do not check finiteness.

### Tests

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

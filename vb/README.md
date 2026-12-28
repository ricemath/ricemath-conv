# Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conv/blob/main/vb/README.md)

This library smooths measurements, finds pattern matches, and estimates a signal before filtering.
It provides convolution, correlation, and regularized deconvolution of real samples.
This page is for Visual Basic .NET (VB.NET) on .NET 10 or newer. A Visual Basic program calls the
assembly `RiceMath.Conv`, which is written in C#. There is no second wrapper.

VBA in Office (Excel macros, for example) is not covered here. For Excel, read the page [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md).

## Install

The package is not on a package index. Build it from the source. Build the C library, then the assembly:

```sh
cargo build --release -p ricemath-conv-capi
dotnet build csharp/src/RiceMath.Conv.csproj -c Release
```

Add a project reference to `csharp/src/RiceMath.Conv.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Conv.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_CONV_LIB` to the built C library:

```sh
export RICEMATH_CONV_LIB="$PWD/target/release/libricemath_conv_capi.so"
```

Use a 64-bit runtime. On macOS the file is `libricemath_conv_capi.dylib`. On Windows it is `ricemath_conv_capi.dll`.

## Example

Save this complete program as `Program.vb` in a project that has the reference:

```vb
Imports System.Globalization
Imports RiceMath.Conv

Module Program
    Sub Main()
        Dim x As Double() = {1, 2, 3, 4}
        Dim k As Double() = {0.5, 0.25}
        Dim output(CInt(Conv.OutputLen(x.Length, k.Length, 0)) - 1) As Double
        Dim written As Long = Conv.Convolve(x, k, 0, output)
        Dim text As New List(Of String)
        For Each v As Double In output
            text.Add(v.ToString(CultureInfo.InvariantCulture))
        Next
        Console.WriteLine(written & " " & String.Join(" ", text))
        Try
            Conv.OutputLen(4, 2, 99)
        Catch ex As ConvException
            Console.WriteLine(ex.Kind.ToString() & " " & ex.Field)
            Console.WriteLine(ex.Reason)
        End Try
    End Sub
End Module
```

Run it with the library file in `RICEMATH_CONV_LIB`:

```sh
RICEMATH_CONV_LIB="$PWD/target/release/libricemath_conv_capi.so" dotnet run
```

Output:

```text
5 0.5 1.25 2 2.75 1
InvalidInput mode
must be 0, 1 or 2
```

Visual Basic passes an array to each parameter that the C# assembly types as a span. Use `Double()` for
f64 samples and `Single()` for f32 samples. Use `Option Strict On`.

## How to read an error

A rejected input throws `ConvException`. Catch it. The property `Kind` is an `ErrorKind`:
`InvalidInput`, `NoValue`, `NullPointer`, `Panic`, or `UnknownError`. The property `Field` names the
input that was rejected, and `Reason` says why. `ArgumentPosition` gives the one-based position of the
argument. The properties `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` are `Nothing` when
the library did not set them. The program does not stop on a rejected input.

## How to read a result with a standard deviation

A function with the suffix `U` gives a value and its standard deviation. A call such as `Conv.PeakAreaU`
returns a tuple with the members `Value` and `StdDev`:

```vb
Dim result As (Value As Double, StdDev As Double) = Conv.PeakAreaU(x, y, stdY, lo, hi)
Console.WriteLine(result.Value & " +/- " & result.StdDev)
```

The standard deviation has the same unit as the value. Each input standard deviation must be finite and
not negative. The errors of different samples are independent. A function that writes arrays (for
example `ConvolveU`) writes the standard deviations to an output array, one for each value.
Some calls also return a note, for example a count of samples written. Read it as the count of valid
values in the output array.

## Functions

Each function is a `Shared` member of `Conv`. Use mode 0 for full, 1 for same, and 2 for valid.
Use method 0 for direct, 1 for FFT, and 2 for overlap-add. Lengths use `Long`.
A function with an f32 form takes `Single()` arrays. A helper that has only numbers has a name with
`F32`, such as `FftLenF32`. The table has one line for each function. The sections after it give the
plain words of each function.

| Function | Call in Visual Basic |
| --- | --- |
| `Convolve` | `Conv.Convolve(x As Double(), k As Double(), mode As Integer, output As Double())` |
| `Correlate` | `Conv.Correlate(x As Double(), k As Double(), mode As Integer, output As Double())` |
| `Fftconvolve` | `Conv.Fftconvolve(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())` |
| `Fftcorrelate` | `Conv.Fftcorrelate(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())` |
| `Oaconvolve` | `Conv.Oaconvolve(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())` |
| `Oacorrelate` | `Conv.Oacorrelate(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())` |
| `ConvolveAuto` | `Conv.ConvolveAuto(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())` |
| `CorrelateAuto` | `Conv.CorrelateAuto(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())` |
| `CircularConvolve` | `Conv.CircularConvolve(x As Double(), k As Double(), output As Double())` |
| `CircularCorrelate` | `Conv.CircularCorrelate(x As Double(), k As Double(), output As Double())` |
| `CircularConvolve2d` | `Conv.CircularConvolve2d(x As Double(), rows As Long, k As Double(), k_rows As Long, output As Double())` |
| `CircularCorrelate2d` | `Conv.CircularCorrelate2d(x As Double(), rows As Long, k As Double(), k_rows As Long, output As Double())` |
| `ConvolveBatch` | `Conv.ConvolveBatch(x As Double(), lens As Long(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())` |
| `CorrelateBatch` | `Conv.CorrelateBatch(x As Double(), lens As Long(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())` |
| `ConvolveAxis` | `Conv.ConvolveAxis(x As Double(), shape As Long(), axis As Long, k As Double(), mode As Integer, scratch As ComplexF64(), lane As Double(), output As Double())` |
| `CorrelateAxis` | `Conv.CorrelateAxis(x As Double(), shape As Long(), axis As Long, k As Double(), mode As Integer, scratch As ComplexF64(), lane As Double(), output As Double())` |
| `OverlapSave` | `Conv.OverlapSave(x As Double(), k As Double(), block As Long, scratch As ComplexF64(), history As Double(), output As Double())` |
| `DirectFir` | `Conv.DirectFir(x As Double(), k As Double(), history As Double(), output As Double())` |
| `WienerDeconvolve` | `Conv.WienerDeconvolve(y As Double(), k As Double(), snr As Double, scratch As ComplexF64(), output As Double())` |
| `WienerDeconvolveNsr` | `Conv.WienerDeconvolveNsr(y As Double(), k As Double(), nsr As Double(), scratch As ComplexF64(), output As Double())` |
| `TikhonovGcv` | `Conv.TikhonovGcv(y As Double(), k As Double(), lambda As Double, scratch As ComplexF64())` |
| `RichardsonLucy` | `Conv.RichardsonLucy(y As Double(), k As Double(), iterations As Long, scratch As ComplexF64(), output As Double())` |
| `MethodCost` | `Conv.MethodCost(method As Integer, nx As Long, nk As Long, complex As Integer)` |
| `ChooseMethod` | `Conv.ChooseMethod(nx As Long, nk As Long, complex As Integer, finite As Integer)` |
| `OutputLen` | `Conv.OutputLen(nx As Long, nk As Long, mode As Integer)` |
| `FftLen` | `Conv.FftLen(nx As Long, nk As Long)` |
| `FftScratchLen` | `Conv.FftScratchLen(nx As Long, nk As Long)` |
| `OaBlockLen` | `Conv.OaBlockLen(nx As Long, nk As Long)` |
| `OaScratchLen` | `Conv.OaScratchLen(nx As Long, nk As Long)` |
| `StreamScratchLen` | `Conv.StreamScratchLen(nk As Long, block As Long)` |
| `WienerScratchLen` | `Conv.WienerScratchLen(ny As Long)` |
| `ConvolveU` | `Conv.ConvolveU`, with the arguments of the method with the same name without `U` |
| `CorrelateU` | `Conv.CorrelateU`, with the arguments of the method with the same name without `U` |
| `FftconvolveU` | `Conv.FftconvolveU`, with the arguments of the method with the same name without `U` |
| `FftcorrelateU` | `Conv.FftcorrelateU`, with the arguments of the method with the same name without `U` |
| `OaconvolveU` | `Conv.OaconvolveU`, with the arguments of the method with the same name without `U` |
| `OacorrelateU` | `Conv.OacorrelateU`, with the arguments of the method with the same name without `U` |
| `CircularConvolveU` | `Conv.CircularConvolveU`, with the arguments of the method with the same name without `U` |
| `CircularCorrelateU` | `Conv.CircularCorrelateU`, with the arguments of the method with the same name without `U` |
| `UWorkLen` | `Conv.UWorkLen`, with the arguments of the method with the same name without `U` |
| `WienerDeconvolveU` | `Conv.WienerDeconvolveU`, with the arguments of the method with the same name without `U` |
| `WienerDeconvolveNsrU` | `Conv.WienerDeconvolveNsrU`, with the arguments of the method with the same name without `U` |
| `TikhonovGcvU` | `Conv.TikhonovGcvU`, with the arguments of the method with the same name without `U` |
| `ConvolveExact` | `Conv.ConvolveExact`, with the arguments of the method with the same name without `U` |
| `ExactScratchLen` | `Conv.ExactScratchLen`, with the arguments of the method with the same name without `U` |
| `CircularConvolve3d` | `Conv.CircularConvolve3d`, with the arguments of the method with the same name without `U` |
| `Convolve3d` | `Conv.Convolve3d`, with the arguments of the method with the same name without `U` |
| `Convolve3dU` | `Conv.Convolve3dU`, with the arguments of the method with the same name without `U` |
| `OutputLen3d` | `Conv.OutputLen3d`, with the arguments of the method with the same name without `U` |
| `U3WorkLen` | `Conv.U3WorkLen`, with the arguments of the method with the same name without `U` |
| `TikhonovLcurve` | `Conv.TikhonovLcurve`, with the arguments of the method with the same name without `U` |
| `TikhonovLcurveU` | `Conv.TikhonovLcurveU`, with the arguments of the method with the same name without `U` |
| `UpfirdnLen` | `Conv.UpfirdnLen(nx As Long, nh As Long, up As Long, down As Long)` |
| `Upfirdn` | `Conv.Upfirdn(x As Double(), h As Double(), up As Long, down As Long, output As Double())` |
| `UpfirdnU` | `Conv.UpfirdnU(x As Double(), h As Double(), up As Long, down As Long, std_dev As Double(), output As Double(), out_std As Double())` |
| `ResamplePolyLen` | `Conv.ResamplePolyLen(nx As Long, up As Long, down As Long)` |
| `KaiserFilterLen` | `Conv.KaiserFilterLen(up As Long, down As Long, halfWidth As Long)` |
| `KaiserLowpass` | `Conv.KaiserLowpass(up As Long, down As Long, halfWidth As Long, beta As Double, h As Double())` |
| `ResamplePoly` | `Conv.ResamplePoly(x As Double(), up As Long, down As Long, h As Double(), output As Double())` |
| `ResamplePolyU` | `Conv.ResamplePolyU(x As Double(), up As Long, down As Long, h As Double(), std_dev As Double(), output As Double(), out_std As Double())` |
| `ResamplePolyKaiser` | `Conv.ResamplePolyKaiser(x As Double(), up As Long, down As Long, halfWidth As Long, beta As Double, output As Double(), filter As Double())` |
| `ResampleFourier` | `Conv.ResampleFourier(x As Double(), output As Double())` |
| `ResampleFourierU` | `Conv.ResampleFourierU(x As Double(), std_dev As Double(), output As Double(), out_std As Double())` |
| `SavgolCoeffsWorkLen` | `Conv.SavgolCoeffsWorkLen(window As Long, degree As Long)` |
| `SavgolFilterWorkLen` | `Conv.SavgolFilterWorkLen(window As Long, degree As Long)` |
| `SavgolCoeffs` | `Conv.SavgolCoeffs(window As Long, degree As Long, deriv As Long, delta As Double, coeffs As Double(), work As Double())` |
| `SavgolFilter` | `Conv.SavgolFilter(x As Double(), window As Long, degree As Long, deriv As Long, delta As Double, edge As Integer, cval As Double, output As Double(), work As Double())` |
| `SavgolFilterU` | `Conv.SavgolFilterU(x As Double(), window As Long, degree As Long, deriv As Long, delta As Double, edge As Integer, cval As Double, std_dev As Double(), output As Double(), out_std As Double(), work As Double())` |
| `GaussianKernelLen` | `Conv.GaussianKernelLen(sigma As Double, truncate As Double)` |
| `GaussianKernel` | `Conv.GaussianKernel(sigma As Double, order As Long, truncate As Double, kernel As Double())` |
| `GaussianFilter1d` | `Conv.GaussianFilter1d(x As Double(), sigma As Double, order As Long, truncate As Double, edge As Integer, cval As Double, kernel As Double(), output As Double())` |
| `GaussianFilter1dU` | `Conv.GaussianFilter1dU(x As Double(), sigma As Double, order As Long, truncate As Double, edge As Integer, cval As Double, std_dev As Double(), kernel As Double(), output As Double(), out_std As Double())` |
| `GaussianFilter2d` | `Conv.GaussianFilter2d(x As Double(), shape As Long(), sigma As Double(), order As Long(), truncate As Double, edge As Integer, cval As Double, kernel As Double(), work As Double(), output As Double())` |
| `GaussianFilter3d` | `Conv.GaussianFilter3d(x As Double(), shape As Long(), sigma As Double(), order As Long(), truncate As Double, edge As Integer, cval As Double, kernel As Double(), work As Double(), output As Double())` |
| `BaselineTwoRanges` | `Conv.BaselineTwoRanges(x As Double(), y As Double(), left As Double(), right As Double(), baseline As Double(), corrected As Double())` |
| `BaselinePolynomial` | `Conv.BaselinePolynomial(x As Double(), y As Double(), degree As Long, clips As Long, baseline As Double(), corrected As Double())` |
| `BaselineAslsWorkLen` | `Conv.BaselineAslsWorkLen(n As Long)` |
| `BaselineAsls` | `Conv.BaselineAsls(y As Double(), lambda As Double, p As Double, maxIter As Long, tol As Double, baseline As Double(), corrected As Double(), work As Double())` |
| `BaselineBlank` | `Conv.BaselineBlank(y As Double(), blank As Double(), scale As Double, baseline As Double(), corrected As Double())` |
| `BaselineBlankU` | `Conv.BaselineBlankU(y As Double(), blank As Double(), scale As Double, stdY As Double(), stdBlank As Double(), baseline As Double(), corrected As Double(), outStd As Double())` |
| `FindPeaksWorkLen` | `Conv.FindPeaksWorkLen(n As Long)` |
| `FindPeaks` | `Conv.FindPeaks(x As Double(), y As Double(), limits As Double(), peaks As Peak(), work As UIntPtr())` |
| `PeakArea` | `Conv.PeakArea(x As Double(), y As Double(), lo As Double, hi As Double)` |
| `PeakAreaBaseline` | `Conv.PeakAreaBaseline(x As Double(), y As Double(), lo As Double, hi As Double)` |
| `PeakAreaU` | `Conv.PeakAreaU(x As Double(), y As Double(), stdY As Double(), lo As Double, hi As Double)` |
| `PeakAreaBaselineU` | `Conv.PeakAreaBaselineU(x As Double(), y As Double(), stdY As Double(), lo As Double, hi As Double)` |
| `PeakResolution` | `Conv.PeakResolution(a As Peak, b As Peak)` |
| `PeakResolutionU` | `Conv.PeakResolutionU(a As Peak, b As Peak, stdPosition As Double(), stdWidth As Double())` |
| `NoiseStd` | `Conv.NoiseStd(y As Double())` |
| `PeakSnr` | `Conv.PeakSnr(peak As Peak, noise As Double)` |
| `PeakSnrU` | `Conv.PeakSnrU(peak As Peak, noise As Double, stdProminence As Double, stdNoise As Double)` |

### convolve

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Call:** `Conv.Convolve(x As Double(), k As Double(), mode As Integer, output As Double())`

### correlate

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Call:** `Conv.Correlate(x As Double(), k As Double(), mode As Integer, output As Double())`

### fftconvolve

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**Call:** `Conv.Fftconvolve(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())`

### fftcorrelate

**In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

**Call:** `Conv.Fftcorrelate(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())`

### oaconvolve

**In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

**Call:** `Conv.Oaconvolve(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())`

### oacorrelate

**In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

**Call:** `Conv.Oacorrelate(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())`

### convolveAuto

**In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

**Call:** `Conv.ConvolveAuto(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())`

### correlateAuto

**In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

**Call:** `Conv.CorrelateAuto(x As Double(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())`

### circularConvolve

**In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

**Call:** `Conv.CircularConvolve(x As Double(), k As Double(), output As Double())`

### circularCorrelate

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Call:** `Conv.CircularCorrelate(x As Double(), k As Double(), output As Double())`

### circularConvolve2d

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**Call:** `Conv.CircularConvolve2d(x As Double(), rows As Long, k As Double(), k_rows As Long, output As Double())`

### circularCorrelate2d

**In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

**Call:** `Conv.CircularCorrelate2d(x As Double(), rows As Long, k As Double(), k_rows As Long, output As Double())`

### convolveBatch

**In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `Conv.ConvolveBatch(x As Double(), lens As Long(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())`

### correlateBatch

**In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `Conv.CorrelateBatch(x As Double(), lens As Long(), k As Double(), mode As Integer, scratch As ComplexF64(), output As Double())`

### convolveAxis

**In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `Conv.ConvolveAxis(x As Double(), shape As Long(), axis As Long, k As Double(), mode As Integer, scratch As ComplexF64(), lane As Double(), output As Double())`

### correlateAxis

**In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `Conv.CorrelateAxis(x As Double(), shape As Long(), axis As Long, k As Double(), mode As Integer, scratch As ComplexF64(), lane As Double(), output As Double())`

### overlapSave

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `Conv.OverlapSave(x As Double(), k As Double(), block As Long, scratch As ComplexF64(), history As Double(), output As Double())`

### directFir

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `Conv.DirectFir(x As Double(), k As Double(), history As Double(), output As Double())`

### wienerDeconvolve

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**Call:** `Conv.WienerDeconvolve(y As Double(), k As Double(), snr As Double, scratch As ComplexF64(), output As Double())`

### wienerDeconvolveNsr

**In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

**Call:** `Conv.WienerDeconvolveNsr(y As Double(), k As Double(), nsr As Double(), scratch As ComplexF64(), output As Double())`

### tikhonovGcv

**In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

**Call:** `Conv.TikhonovGcv(y As Double(), k As Double(), lambda As Double, scratch As ComplexF64())`

### richardsonLucy

**In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

**Call:** `Conv.RichardsonLucy(y As Double(), k As Double(), iterations As Long, scratch As ComplexF64(), output As Double())`

### methodCost

**In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

**Call:** `Conv.MethodCost(method As Integer, nx As Long, nk As Long, complex As Integer)`

### chooseMethod

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**Call:** `Conv.ChooseMethod(nx As Long, nk As Long, complex As Integer, finite As Integer)`

### outputLen

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**Call:** `Conv.OutputLen(nx As Long, nk As Long, mode As Integer)`

### fftLen

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Call:** `Conv.FftLen(nx As Long, nk As Long)`

### fftScratchLen

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Call:** `Conv.FftScratchLen(nx As Long, nk As Long)`

### oaBlockLen

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Call:** `Conv.OaBlockLen(nx As Long, nk As Long)`

### oaScratchLen

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Call:** `Conv.OaScratchLen(nx As Long, nk As Long)`

### streamScratchLen

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Call:** `Conv.StreamScratchLen(nk As Long, block As Long)`

### wienerScratchLen

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Call:** `Conv.WienerScratchLen(ny As Long)`

### convolveU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.ConvolveU`, with the arguments of the method with the same name without `U`

### correlateU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.CorrelateU`, with the arguments of the method with the same name without `U`

### fftconvolveU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.FftconvolveU`, with the arguments of the method with the same name without `U`

### fftcorrelateU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.FftcorrelateU`, with the arguments of the method with the same name without `U`

### oaconvolveU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.OaconvolveU`, with the arguments of the method with the same name without `U`

### oacorrelateU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.OacorrelateU`, with the arguments of the method with the same name without `U`

### circularConvolveU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.CircularConvolveU`, with the arguments of the method with the same name without `U`

### circularCorrelateU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.CircularCorrelateU`, with the arguments of the method with the same name without `U`

### uWorkLen

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Call:** `Conv.UWorkLen`, with the arguments of the method with the same name without `U`

### wienerDeconvolveU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.WienerDeconvolveU`, with the arguments of the method with the same name without `U`

### wienerDeconvolveNsrU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.WienerDeconvolveNsrU`, with the arguments of the method with the same name without `U`

### tikhonovGcvU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `Conv.TikhonovGcvU`, with the arguments of the method with the same name without `U`

### convolveExact

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Call:** `Conv.ConvolveExact`, with the arguments of the method with the same name without `U`

### exactScratchLen

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Call:** `Conv.ExactScratchLen`, with the arguments of the method with the same name without `U`

### circularConvolve3d

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Call:** `Conv.CircularConvolve3d`, with the arguments of the method with the same name without `U`

### convolve3d

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Call:** `Conv.Convolve3d`, with the arguments of the method with the same name without `U`

### convolve3dU

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Call:** `Conv.Convolve3dU`, with the arguments of the method with the same name without `U`

### outputLen3d

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Call:** `Conv.OutputLen3d`, with the arguments of the method with the same name without `U`

### u3WorkLen

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Call:** `Conv.U3WorkLen`, with the arguments of the method with the same name without `U`

### tikhonovLcurve

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Call:** `Conv.TikhonovLcurve`, with the arguments of the method with the same name without `U`

### tikhonovLcurveU

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Call:** `Conv.TikhonovLcurveU`, with the arguments of the method with the same name without `U`

### UpfirdnLen

**In plain words:** Tells you how many samples `upfirdn` writes.

**Call:** `Conv.UpfirdnLen(nx As Long, nh As Long, up As Long, down As Long)`

### Upfirdn

**In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

**Call:** `Conv.Upfirdn(x As Double(), h As Double(), up As Long, down As Long, output As Double())`

### UpfirdnU

**In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

**Call:** `Conv.UpfirdnU(x As Double(), h As Double(), up As Long, down As Long, std_dev As Double(), output As Double(), out_std As Double())`

### ResamplePolyLen

**In plain words:** Tells you how many samples the polyphase resampler writes.

**Call:** `Conv.ResamplePolyLen(nx As Long, up As Long, down As Long)`

### KaiserFilterLen

**In plain words:** Tells you how many taps the designed low-pass filter has.

**Call:** `Conv.KaiserFilterLen(up As Long, down As Long, halfWidth As Long)`

### KaiserLowpass

**In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

**Call:** `Conv.KaiserLowpass(up As Long, down As Long, halfWidth As Long, beta As Double, h As Double())`

### ResamplePoly

**In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

**Call:** `Conv.ResamplePoly(x As Double(), up As Long, down As Long, h As Double(), output As Double())`

### ResamplePolyU

**In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

**Call:** `Conv.ResamplePolyU(x As Double(), up As Long, down As Long, h As Double(), std_dev As Double(), output As Double(), out_std As Double())`

### ResamplePolyKaiser

**In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

**Call:** `Conv.ResamplePolyKaiser(x As Double(), up As Long, down As Long, halfWidth As Long, beta As Double, output As Double(), filter As Double())`

### ResampleFourier

**In plain words:** Resamples a periodic signal to a new length.

**Call:** `Conv.ResampleFourier(x As Double(), output As Double())`

### ResampleFourierU

**In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

**Call:** `Conv.ResampleFourierU(x As Double(), std_dev As Double(), output As Double(), out_std As Double())`

### SavgolCoeffsWorkLen

**In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

**Call:** `Conv.SavgolCoeffsWorkLen(window As Long, degree As Long)`

### SavgolFilterWorkLen

**In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

**Call:** `Conv.SavgolFilterWorkLen(window As Long, degree As Long)`

### SavgolCoeffs

**In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

**Call:** `Conv.SavgolCoeffs(window As Long, degree As Long, deriv As Long, delta As Double, coeffs As Double(), work As Double())`

### SavgolFilter

**In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

**Call:** `Conv.SavgolFilter(x As Double(), window As Long, degree As Long, deriv As Long, delta As Double, edge As Integer, cval As Double, output As Double(), work As Double())`

### SavgolFilterU

**In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

**Call:** `Conv.SavgolFilterU(x As Double(), window As Long, degree As Long, deriv As Long, delta As Double, edge As Integer, cval As Double, std_dev As Double(), output As Double(), out_std As Double(), work As Double())`

### GaussianKernelLen

**In plain words:** Tells you how many taps a Gaussian kernel has.

**Call:** `Conv.GaussianKernelLen(sigma As Double, truncate As Double)`

### GaussianKernel

**In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

**Call:** `Conv.GaussianKernel(sigma As Double, order As Long, truncate As Double, kernel As Double())`

### GaussianFilter1d

**In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

**Call:** `Conv.GaussianFilter1d(x As Double(), sigma As Double, order As Long, truncate As Double, edge As Integer, cval As Double, kernel As Double(), output As Double())`

### GaussianFilter1dU

**In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

**Call:** `Conv.GaussianFilter1dU(x As Double(), sigma As Double, order As Long, truncate As Double, edge As Integer, cval As Double, std_dev As Double(), kernel As Double(), output As Double(), out_std As Double())`

### GaussianFilter2d

**In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

**Call:** `Conv.GaussianFilter2d(x As Double(), shape As Long(), sigma As Double(), order As Long(), truncate As Double, edge As Integer, cval As Double, kernel As Double(), work As Double(), output As Double())`

### GaussianFilter3d

**In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

**Call:** `Conv.GaussianFilter3d(x As Double(), shape As Long(), sigma As Double(), order As Long(), truncate As Double, edge As Integer, cval As Double, kernel As Double(), work As Double(), output As Double())`

### BaselineTwoRanges

**In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

**Call:** `Conv.BaselineTwoRanges(x As Double(), y As Double(), left As Double(), right As Double(), baseline As Double(), corrected As Double())`

### BaselinePolynomial

**In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

**Call:** `Conv.BaselinePolynomial(x As Double(), y As Double(), degree As Long, clips As Long, baseline As Double(), corrected As Double())`

### BaselineAslsWorkLen

**In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

**Call:** `Conv.BaselineAslsWorkLen(n As Long)`

### BaselineAsls

**In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

**Call:** `Conv.BaselineAsls(y As Double(), lambda As Double, p As Double, maxIter As Long, tol As Double, baseline As Double(), corrected As Double(), work As Double())`

### BaselineBlank

**In plain words:** Subtracts a curve measured without the sample, times a scale factor.

**Call:** `Conv.BaselineBlank(y As Double(), blank As Double(), scale As Double, baseline As Double(), corrected As Double())`

### BaselineBlankU

**In plain words:** Does the same as `baseline_blank` and also gives the uncertainty of each corrected value.

**Call:** `Conv.BaselineBlankU(y As Double(), blank As Double(), scale As Double, stdY As Double(), stdBlank As Double(), baseline As Double(), corrected As Double(), outStd As Double())`

### FindPeaksWorkLen

**In plain words:** Tells you how many `usize` work values `find_peaks` needs.

**Call:** `Conv.FindPeaksWorkLen(n As Long)`

### FindPeaks

**In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

**Call:** `Conv.FindPeaks(x As Double(), y As Double(), limits As Double(), peaks As Peak(), work As UIntPtr())`

### PeakArea

**In plain words:** Gives the area under the curve between two axis values.

**Call:** `Conv.PeakArea(x As Double(), y As Double(), lo As Double, hi As Double)`

### PeakAreaBaseline

**In plain words:** Gives the area of a peak above the straight line between its two limits.

**Call:** `Conv.PeakAreaBaseline(x As Double(), y As Double(), lo As Double, hi As Double)`

### PeakAreaU

**In plain words:** Does the same as `peak_area` and also gives the uncertainty of the area.

**Call:** `Conv.PeakAreaU(x As Double(), y As Double(), stdY As Double(), lo As Double, hi As Double)`

### PeakAreaBaselineU

**In plain words:** Does the same as `peak_area_baseline` and also gives the uncertainty of the area.

**Call:** `Conv.PeakAreaBaselineU(x As Double(), y As Double(), stdY As Double(), lo As Double, hi As Double)`

### PeakResolution

**In plain words:** Tells how well two neighbour peaks are separated.

**Call:** `Conv.PeakResolution(a As Peak, b As Peak)`

### PeakResolutionU

**In plain words:** Does the same as `peak_resolution` and also gives the uncertainty of `R`.

**Call:** `Conv.PeakResolutionU(a As Peak, b As Peak, stdPosition As Double(), stdWidth As Double())`

### NoiseStd

**In plain words:** Measures the noise of a stretch of the curve that holds no peak.

**Call:** `Conv.NoiseStd(y As Double())`

### PeakSnr

**In plain words:** Gives the signal-to-noise ratio of a peak.

**Call:** `Conv.PeakSnr(peak As Peak, noise As Double)`

### PeakSnrU

**In plain words:** Does the same as `peak_snr` and also gives the uncertainty of the ratio.

**Call:** `Conv.PeakSnrU(peak As Peak, noise As Double, stdProminence As Double, stdNoise As Double)`

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


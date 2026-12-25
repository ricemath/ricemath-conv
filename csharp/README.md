# C# and .NET: RiceMath.Conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

This library smooths measurements, finds pattern matches, and estimates a signal before filtering.
It provides convolution, correlation, and regularized deconvolution of real samples.
The assembly `RiceMath.Conv` for .NET 10 calls the native C library with source-generated P/Invoke.
No third-party package is needed. Use a 64-bit runtime.

## Install

The package is not on NuGet yet.

Until then, build it from the source. Build the native library, then the assembly:

```sh
cargo build --release -p ricemath-conv-capi
dotnet build csharp/src/RiceMath.Conv.csproj -c Release
```

Add a project reference to the assembly from your project, and name the native library in the environment variable `RICEMATH_CONV_LIB`:

```sh
dotnet add <your project>.csproj reference csharp/src/RiceMath.Conv.csproj
export RICEMATH_CONV_LIB="$PWD/target/release/libricemath_conv_capi.so"
```

When the package is on NuGet, this command installs it. The package holds the native C library for each platform, so no C library is installed:

```sh
dotnet add package RiceMath.Conv
```

The package has no package dependency. It carries `runtimes/<rid>/native/` for these platforms:
linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The platform win-arm64 is not built
(the release workflows `c-release.yml` and `release-ci.yml` build no Windows Arm target), so the
package has no library for it. On that platform set `RICEMATH_CONV_LIB` to a library that you built.

The loader tries the file named by the environment variable `RICEMATH_CONV_LIB` first,
then the library that ships next to the assembly, then the system search path.
If no file loads, the error names the variable `RICEMATH_CONV_LIB` and the expected file name:
`libricemath_conv_capi.so` on Linux, `libricemath_conv_capi.dylib` on macOS, and
`ricemath_conv_capi.dll` on Windows.

## Example

Save this complete program as `Program.cs` in a project that references the assembly:

```csharp
using System;
using System.Globalization;
using RiceMath.Conv;

double[] x = { 1, 2, 3, 4 };
double[] k = { 0.5, 0.25 };
double[] output = new double[Conv.OutputLen(x.Length, k.Length, 0)];
long written = Conv.Convolve(x, k, 0, output);
Console.WriteLine(written + " " + string.Join(" ", Array.ConvertAll(output, v => v.ToString(CultureInfo.InvariantCulture))));
try
{
    Conv.OutputLen(4, 2, 99);
}
catch (ConvException error)
{
    Console.WriteLine(error.Kind + " " + error.Field);
    Console.WriteLine(error.Reason);
}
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

### F#

```fsharp
open RiceMath.Conv

let output : double[] = Array.zeroCreate 5
let written = Conv.Convolve(System.ReadOnlySpan<double>([| 1.0; 2.0; 3.0; 4.0 |]), System.ReadOnlySpan<double>([| 0.5; 0.25 |]), 0, System.Span<double>(output))
printfn "%d %A" written output
```

### Visual Basic

Spans cannot be used directly in Visual Basic, so call the library from a C# or F# helper
and pass the result on, or use the `Conv.OutputLen` size helpers, which take only numbers:

```vb
Imports RiceMath.Conv

Module Program
    Sub Main()
        Console.WriteLine(Conv.OutputLen(4, 2, 0))
    End Sub
End Module
```

This prints `5`.

## Errors and memory

`ConvException` is the one exception class. Its `Kind` is an `ErrorKind`: `InvalidInput`,
`NoValue`, `NullPointer`, `Panic`, or `UnknownError`. `ArgumentPosition` gives the one-based C argument
position. The other properties are `Field`, `Reason`, `Expected`, `Found`, `Index`, `ExpectedValue`,
and `FoundValue`; a number that the library did not set is `null`. A status code of the C library never
reaches your code as a number.
Unsigned C integers are `ulong`. The process does not stop on a rejected input: catch `ConvException`.

Each call pins your spans for its duration only. No sample memory is kept. Separate calls may run on
different threads. Give concurrent calls separate output spans, and keep inputs stable during a call.

## Functions

Methods are static on `Conv`. `ReadOnlySpan<double>` holds f64 input samples; overloads with
`ReadOnlySpan<float>` hold f32 samples. Output, history, and scratch buffers are `Span<T>`.
Lengths and written counts use `long` and count samples, not bytes.
Use mode 0 for full, 1 for same, and 2 for valid.
Use method 0 for direct, 1 for FFT, and 2 for overlap-add. Flags are `bool`.
If a helper has only integer arguments, its f32 entry is named with `F32`, such as `FftLenF32`.
Complex scratch spans hold `ComplexF64` or `ComplexF32` elements; allocate the number the scratch
helper returns. Richardson-Lucy scratch holds real elements instead.
Signals have unit `U`, kernels unit `V`, and convolution and correlation outputs unit `U·V`.
No sample spacing factor is applied. Recovery uses a kernel without units and observations in `U`.
`ConvolveExact` and `TikhonovGcvU` return a `readonly record struct`.

Every function of the C header has a method, except these two. Each has a reason:

- `rm_conv_error_kind` and `rm_conv_error_kind_name` decode a status code into a category.
  They are not exposed because a status code never goes back to the caller as a number:
  a failed call throws `ConvException`, and its `Kind` is the category.
- Callbacks: the header has no function that takes a callback, so no method takes a delegate.

### convolve

**Call:** `long Convolve(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> output)`

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs `k.Length <= x.Length`.
- `output`: output space in `U·V`; at least `OutputLen(x.Length, k.Length, mode)` samples.

**Result:** Returns the number of samples written to `output`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `2` (valid), or output space is too short. A required length can exceed `64-bit size_t`.

**Method:** It sums weighted input samples in increasing kernel order.

### correlate

**Call:** `long Correlate(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> output)`

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs `k.Length <= x.Length`.
- `output`: output space in `U·V`; at least `OutputLen(x.Length, k.Length, mode)` samples.

**Result:** Returns the number of samples written to `output`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `2` (valid), or output space is too short. A required length can exceed `64-bit size_t`.

**Method:** It uses direct sums with the reversed conjugate kernel.

### fftconvolve

**Call:** `long Fftconvolve(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> output)`

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs `k.Length <= x.Length`.
- `output`: output space in `U·V`; at least `OutputLen(x.Length, k.Length, mode)` samples.
- `scratch`: temporary complex elements; at least `FftScratchLen(x.Length, k.Length)`.

**Result:** Returns the number of samples written to `output`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `2` (valid), or output space is too short. Scratch space can also be too short. A required length can exceed `64-bit size_t`.

**Method:** It pads both inputs with zeros and uses FFT multiplication.

### fftcorrelate

**Call:** `long Fftcorrelate(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> output)`

**In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs `k.Length <= x.Length`.
- `output`: output space in `U·V`; at least `OutputLen(x.Length, k.Length, mode)` samples.
- `scratch`: temporary complex elements; at least `FftScratchLen(x.Length, k.Length)`.

**Result:** Returns the number of samples written to `output`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `2` (valid), or output space is too short. Scratch space can also be too short. A required length can exceed `64-bit size_t`.

**Method:** It uses FFT multiplication with the reversed conjugate kernel.

### oaconvolve

**Call:** `long Oaconvolve(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> output)`

**In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs `k.Length <= x.Length`.
- `output`: output space in `U·V`; at least `OutputLen(x.Length, k.Length, mode)` samples.
- `scratch`: temporary complex elements; at least `OaScratchLen(x.Length, k.Length)`.

**Result:** Returns the number of samples written to `output`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `2` (valid), or output space is too short. Scratch space can also be too short. A required length can exceed `64-bit size_t`.

**Method:** It transforms blocks and adds their shared output parts.

### oacorrelate

**Call:** `long Oacorrelate(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> output)`

**In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs `k.Length <= x.Length`.
- `output`: output space in `U·V`; at least `OutputLen(x.Length, k.Length, mode)` samples.
- `scratch`: temporary complex elements; at least `OaScratchLen(x.Length, k.Length)`.

**Result:** Returns the number of samples written to `output`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `2` (valid), or output space is too short. Scratch space can also be too short. A required length can exceed `64-bit size_t`.

**Method:** It uses overlap-add with the reversed conjugate kernel.

### convolveAuto

**Call:** `long ConvolveAuto(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> output)`

**In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs `k.Length <= x.Length`.
- `output`: output space in `U·V`; at least `OutputLen(x.Length, k.Length, mode)` samples.
- `scratch`: temporary complex elements; at least `FftScratchLen(x.Length, k.Length)`; required even for a direct choice.

**Result:** Returns the number of samples written to `output`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `2` (valid), or output space is too short. Scratch space can also be too short. A required length can exceed `64-bit size_t`.

**Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.

### correlateAuto

**Call:** `long CorrelateAuto(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> output)`

**In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs `k.Length <= x.Length`.
- `output`: output space in `U·V`; at least `OutputLen(x.Length, k.Length, mode)` samples.
- `scratch`: temporary complex elements; at least `FftScratchLen(x.Length, k.Length)`; required even for a direct choice.

**Result:** Returns the number of samples written to `output`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `2` (valid), or output space is too short. Scratch space can also be too short. A required length can exceed `64-bit size_t`.

**Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.

### circularConvolve

**Call:** `long CircularConvolve(ReadOnlySpan<double> x, ReadOnlySpan<double> k, Span<double> output)`

**In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `output`: output space in `U·V`; at least `x.Length` samples.

**Result:** Writes and returns `x.Length` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

**Method:** It sums wrapped input positions in kernel order.

### circularCorrelate

**Call:** `long CircularCorrelate(ReadOnlySpan<double> x, ReadOnlySpan<double> k, Span<double> output)`

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `output`: output space in `U·V`; at least `x.Length` samples.

**Result:** Writes and returns `x.Length` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

### circularConvolve2d

**Call:** `long CircularConvolve2d(ReadOnlySpan<double> x, long rows, ReadOnlySpan<double> k, long k_rows, Span<double> output)`

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**Inputs:**

- `x`: nonempty row-major grid in `U`; sample values are not restricted.
- `k`: nonempty row-major weights in `V`; each grid dimension must fit inside the corresponding signal dimension.
- `output`: output space in `U·V`; at least `x.Length` samples.
- `rows`: signal row count; positive and divides `x.Length` exactly.
- `k_rows`: kernel row count; positive and divides `k.Length` exactly.

**Result:** Writes and returns `x.Length` samples in `U·V`.

**It fails when:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short.

**Method:** It sums wrapped input positions in kernel order.

### circularCorrelate2d

**Call:** `long CircularCorrelate2d(ReadOnlySpan<double> x, long rows, ReadOnlySpan<double> k, long k_rows, Span<double> output)`

**In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

**Inputs:**

- `x`: nonempty row-major grid in `U`; sample values are not restricted.
- `k`: nonempty row-major weights in `V`; each grid dimension must fit inside the corresponding signal dimension.
- `output`: output space in `U·V`; at least `x.Length` samples.
- `rows`: signal row count; positive and divides `x.Length` exactly.
- `k_rows`: kernel row count; positive and divides `k.Length` exactly.

**Result:** Writes and returns `x.Length` samples in `U·V`.

**It fails when:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short.

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

### convolveBatch

**Call:** `long ConvolveBatch(ReadOnlySpan<double> x, ReadOnlySpan<long> lens, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> output)`

**In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs the kernel to fit every record.
- `output`: samples in `U·V`; space for the sum of `outputLen` over all records.
- `lens`: sample counts for consecutive records within `x`; nonempty, all positive, with a checked sum equal to `x.Length`.
- `scratch`: complex work elements; at least `FftScratchLen(max(lens), k.Length)`.

**Result:** Writes each record result in record order and returns their total sample count.

**It fails when:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.Length` or overflows; the kernel is too long for any record in `2` (valid); or a buffer is too short. A required output or scratch length can exceed `64-bit size_t`.

**Method:** It applies automatic convolution separately to each record or lane.

### correlateBatch

**Call:** `long CorrelateBatch(ReadOnlySpan<double> x, ReadOnlySpan<long> lens, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> output)`

**In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs the kernel to fit every record.
- `output`: samples in `U·V`; space for the sum of `outputLen` over all records.
- `lens`: sample counts for consecutive records within `x`; nonempty, all positive, with a checked sum equal to `x.Length`.
- `scratch`: complex work elements; at least `FftScratchLen(max(lens), k.Length)`.

**Result:** Writes each record result in record order and returns their total sample count.

**It fails when:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.Length` or overflows; the kernel is too long for any record in `2` (valid); or a buffer is too short. A required output or scratch length can exceed `64-bit size_t`.

**Method:** It applies automatic correlation separately to each record or lane.

### convolveAxis

**Call:** `long ConvolveAxis(ReadOnlySpan<double> x, ReadOnlySpan<long> shape, long axis, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> lane, Span<double> output)`

**In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs the kernel to fit the selected axis.
- `output`: samples in `U·V`; at least the product of the unchanged dimension and `OutputLen(shape[axis], k.Length, mode)`.
- `shape`: `[rows, cols]`, in samples; both positive; their checked product equals `x.Length`.
- `axis`: `0` for columns or `1` for rows.
- `scratch`: complex work elements; at least `FftScratchLen(shape[axis], k.Length)`.
- `lane`: temporary samples; for axis 0, at least `shape[0] + m`, where `m = OutputLen(shape[0], k.Length, mode)`; axis 1 accepts an empty buffer.

**Result:** Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

**It fails when:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.Length` or overflows; axis is outside 0 to 1; the kernel is too long for `2` (valid); or a required buffer is too short. A required buffer length can exceed `64-bit size_t`.

**Method:** It applies automatic convolution separately to each record or lane.

### correlateAxis

**Call:** `long CorrelateAxis(ReadOnlySpan<double> x, ReadOnlySpan<long> shape, long axis, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> lane, Span<double> output)`

**In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) needs the kernel to fit the selected axis.
- `output`: samples in `U·V`; at least the product of the unchanged dimension and `OutputLen(shape[axis], k.Length, mode)`.
- `shape`: `[rows, cols]`, in samples; both positive; their checked product equals `x.Length`.
- `axis`: `0` for columns or `1` for rows.
- `scratch`: complex work elements; at least `FftScratchLen(shape[axis], k.Length)`.
- `lane`: temporary samples; for axis 0, at least `shape[0] + m`, where `m = OutputLen(shape[0], k.Length, mode)`; axis 1 accepts an empty buffer.

**Result:** Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

**It fails when:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.Length` or overflows; axis is outside 0 to 1; the kernel is too long for `2` (valid); or a required buffer is too short. A required buffer length can exceed `64-bit size_t`.

**Method:** It applies automatic correlation separately to each record or lane.

### overlapSave

**Call:** `long OverlapSave(ReadOnlySpan<double> x, ReadOnlySpan<double> k, long block, Span<double> scratch, Span<double> history, Span<double> output)`

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `output`: output space in `U·V`; at least `x.Length + k.Length - 1` samples.
- `history`: temporary samples in `U`; exactly `k.Length - 1` elements.
- `block`: input group length in samples; at least 1.
- `scratch`: complex work elements; at least `StreamScratchLen(k.Length, block)`.

**Result:** Writes and returns `x.Length + k.Length - 1` samples and resets history.

**It fails when:** An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed `64-bit size_t`.

**Method:** It constructs a transform stream filter, processes the input, and flushes the tail.

### directFir

**Call:** `long DirectFir(ReadOnlySpan<double> x, ReadOnlySpan<double> k, Span<double> history, Span<double> output)`

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `output`: output space in `U·V`; at least `x.Length + k.Length - 1` samples.
- `history`: temporary samples in `U`; exactly `k.Length - 1` elements.

**Result:** Writes and returns `x.Length + k.Length - 1` samples and resets history.

**It fails when:** An input is empty, history has the wrong length, or output space is too short. A required length can exceed `64-bit size_t`.

**Method:** It constructs a direct stream filter, processes the input, and flushes the tail.

### wienerDeconvolve

**Call:** `long WienerDeconvolve(ReadOnlySpan<double> y, ReadOnlySpan<double> k, double snr, Span<double> scratch, Span<double> output)`

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.Length` elements; sample values are not restricted.
- `snr`: signal-to-noise power ratio; no unit; finite and greater than zero.
- `output`: space in `U`; at least `y.Length` samples.
- `scratch`: complex work elements; at least `WienerScratchLen(y.Length)`.

**Result:** Writes and returns `y.Length` estimated samples in `U`; the model joins the end to the start.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `64-bit size_t`.

**Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.

### wienerDeconvolveNsr

**Call:** `long WienerDeconvolveNsr(ReadOnlySpan<double> y, ReadOnlySpan<double> k, ReadOnlySpan<double> nsr, Span<double> scratch, Span<double> output)`

**In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.Length` elements; sample values are not restricted.
- `nsr`: noise-to-signal power ratios; no unit; exactly `y.Length` finite positive values in FFT bin order.
- `output`: space in `U`; at least `y.Length` samples.
- `scratch`: complex work elements; at least `WienerScratchLen(y.Length)`.

**Result:** Writes and returns `y.Length` estimated samples in `U`; the model joins the end to the start.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed `64-bit size_t`.

**Method:** It applies a Wiener filter with one noise strength per frequency bin.

### tikhonovGcv

**Call:** `float TikhonovGcv(ReadOnlySpan<double> y, ReadOnlySpan<double> k, double lambda, Span<double> scratch)`

**In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.Length` elements; sample values are not restricted.
- `lambda`: smoothing strength; no unit; finite and greater than zero.
- `scratch`: complex work elements; at least `WienerScratchLen(y.Length)`.

**Result:** Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `64-bit size_t`.

**Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.

### richardsonLucy

**Call:** `long RichardsonLucy(ReadOnlySpan<double> y, ReadOnlySpan<double> k, long iterations, Span<double> scratch, Span<double> output)`

**In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

**Inputs:**

- `y`: real `f32` or `f64` samples in `U`; nonempty, finite, and nonnegative.
- `k`: real weights with no unit; nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero.
- `iterations`: correction count; at least 1; no unit.
- `output`: space in `U`; at least `y.Length` samples.
- `scratch`: real work elements; at least `2 * y.Length` samples.

**Result:** Writes and returns `y.Length` estimated samples in `U` for a circular filter model.

**It fails when:** A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Work length can exceed `64-bit size_t`.

**Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.

### methodCost

**Call:** `long MethodCost(int method, long nx, long nk, int complex)`

**In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

**Inputs:**

- `method`: `0`, `1`, or `2`; no unit.
- `nx`: signal length in samples; 1 to `64-bit size_t::MAX`.
- `nk`: kernel length in samples; 1 to `64-bit size_t::MAX`.
- `complex`: true for complex samples, false for real samples; no unit.

**Result:** Returns an estimated real-operation count, capped at `64-bit size_t::MAX`; it is not a time in seconds.

**It fails when:** Either input length is zero, or the selected transform method needs a transform length that exceeds `64-bit size_t`. Direct counts saturate without failure.

**Method:** It counts operations with a fixed cost model.

### chooseMethod

**Call:** `int ChooseMethod(long nx, long nk, int complex, int finite)`

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**Inputs:**

- `nx`: signal length in samples; 1 to `64-bit size_t::MAX`.
- `nk`: kernel length in samples; 1 to `64-bit size_t::MAX`.
- `complex`: true for complex samples, false for real samples; no unit.
- `finite`: true only when all input samples are finite; no unit.

**Result:** Returns `0`, `1`, or `2`; ties prefer them in that order. A false `finite` selects `0`.

**It fails when:** Either input length is zero; unavailable transform sizes are skipped.

**Method:** It compares fixed operation estimates and chooses the least cost.

### outputLen

**Call:** `long OutputLen(long nx, long nk, int mode)`

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**Inputs:**

- `nx`: signal length in samples; 1 to `64-bit size_t::MAX`.
- `nk`: kernel length in samples; 1 to `64-bit size_t::MAX`.
- `mode`: `0` (full), `1` (same), or `2` (valid); `2` (valid) requires `nk <= nx`.

**Result:** Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.

**It fails when:** Either length is zero, Valid has `nk > nx`, or the Full length exceeds `64-bit size_t`.

**Method:** It selects the requested output window with checked integer arithmetic.

### fftLen

**Call:** `long FftLen(long nx, long nk)`

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Inputs:**

- `nx`: signal length in samples; 1 to `64-bit size_t::MAX`.
- `nk`: kernel length in samples; 1 to `64-bit size_t::MAX`.

**Result:** Returns the smallest power of two at least `nx + nk - 1`, in samples.

**It fails when:** Either length is zero or the full length or its next power of two exceeds `64-bit size_t`.

**Method:** It rounds the full output length up to a power of two.

### fftScratchLen

**Call:** `long FftScratchLen(long nx, long nk)`

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Inputs:**

- `nx`: signal length in samples; 1 to `64-bit size_t::MAX`.
- `nk`: kernel length in samples; 1 to `64-bit size_t::MAX`.

**Result:** Returns `2 * L + L / 2` complex elements, where `L = FftLen(nx, nk)`.

**It fails when:** Either length is zero or the transform or work length exceeds `64-bit size_t`.

**Method:** It counts two transform buffers and their shared rotation factors.

### oaBlockLen

**Call:** `long OaBlockLen(long nx, long nk)`

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Inputs:**

- `nx`: signal length in samples; 1 to `64-bit size_t::MAX`.
- `nk`: kernel length in samples; 1 to `64-bit size_t::MAX`.

**Result:** Returns an FFT length `N` in samples. It is the smaller of `FftLen(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.

**It fails when:** Either length is zero or the full transform length exceeds `64-bit size_t`.

**Method:** It chooses a power-of-two transform length from the kernel size and full length.

### oaScratchLen

**Call:** `long OaScratchLen(long nx, long nk)`

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Inputs:**

- `nx`: signal length in samples; 1 to `64-bit size_t::MAX`.
- `nk`: kernel length in samples; 1 to `64-bit size_t::MAX`.

**Result:** Returns `2 * N + N / 2` complex elements, where `N = OaBlockLen(nx, nk)`.

**It fails when:** Either length is zero or a required transform or work length exceeds `64-bit size_t`.

**Method:** It counts the overlap-add transform buffers and rotation factors.

### streamScratchLen

**Call:** `long StreamScratchLen(long nk, long block)`

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Inputs:**

- `nk`: kernel length in samples; at least 1.
- `block`: maximum group length in samples; at least 1.

**Result:** Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.

**It fails when:** Either input is zero or a required length exceeds `64-bit size_t`.

**Method:** It rounds the combined group and history length up and counts transform work space.

### wienerScratchLen

**Call:** `long WienerScratchLen(long ny)`

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Inputs:**

- `ny`: observed signal length in samples; a nonzero power of two.

**Result:** Returns `2 * ny + ny / 2` complex elements.

**It fails when:** The length is zero, is not a power of two, or the work length exceeds `64-bit size_t`.

**Method:** It counts two transform buffers and rotation factors.

Rust-only types and their operations are absent from the real-valued C API.

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite

## Uncertainty support

The uncertainty methods accept real samples and return standard uncertainties.
Errors of different samples and the signal and kernel errors are independent.




## Measured samples, volume data and exact integers

Standard uncertainties have the same unit as their sample. Use one value for all samples or one per sample. Each must be finite and nonnegative. The errors of different samples are independent. Convolution includes both input uncertainties and their product term. Recovery holds the kernel fixed. L-curve recovery also holds the selected strength fixed. GCV uses the first derivative. These real-sample APIs return standard uncertainties; they do not accept complex samples.

### convolveU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### correlateU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### fftconvolveU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### fftcorrelateU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### oaconvolveU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### oacorrelateU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### circularConvolveU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### circularCorrelateU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### uWorkLen

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `nx` and `nk` count samples; `mode` selects full, same or valid. The result counts real workspace elements.

**Result:** The required element count, with no physical unit.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### wienerDeconvolveU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `y` holds observations in unit U; `k` holds dimensionless weights. The observation count must be a nonzero power of two. Use the Wiener scratch length helper. `work` holds at least four times the observation count for uncertainty calls.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### wienerDeconvolveNsrU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `y` holds observations in unit U; `k` holds dimensionless weights. The observation count must be a nonzero power of two. Use the Wiener scratch length helper. `work` holds at least four times the observation count for uncertainty calls.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### tikhonovGcvU

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `y` holds observations in unit U; `k` holds dimensionless weights. The observation count must be a nonzero power of two. Use the Wiener scratch length helper. `work` holds at least four times the observation count for uncertainty calls.

**Result:** The dimensionless GCV score and its standard uncertainty, in `score` and `score_std`.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### convolveExact

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** Inputs are signed 64-bit integers. The output has `nx + nk - 1` entries. The helper counts 64-bit workspace words, including space for aligned result staging; this count can exceed the Rust helper count.

**Result:** The written count. Each signed 128-bit result is `out_hi * 2^64 + out_lo`, with a signed high limb and unsigned low limb. No float conversion occurs.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### exactScratchLen

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** Inputs are signed 64-bit integers. The output has `nx + nk - 1` entries. The helper counts 64-bit workspace words, including space for aligned result staging; this count can exceed the Rust helper count.

**Result:** The required element count, with no physical unit.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### circularConvolve3d

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `shape` and `k_shape` have three positive dimensions in row-major order. Signal and kernel lengths must equal the products of their dimensions. Modes apply separately on each axis.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### convolve3d

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `shape` and `k_shape` have three positive dimensions in row-major order. Signal and kernel lengths must equal the products of their dimensions. Modes apply separately on each axis.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### convolve3dU

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `shape` and `k_shape` have three positive dimensions in row-major order. Signal and kernel lengths must equal the products of their dimensions. Modes apply separately on each axis.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### outputLen3d

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `shape` and `k_shape` have three positive dimensions in row-major order. Signal and kernel lengths must equal the products of their dimensions. Modes apply separately on each axis.

**Result:** The required element count, with no physical unit.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### u3WorkLen

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `shape` and `k_shape` have three positive dimensions in row-major order. Signal and kernel lengths must equal the products of their dimensions. Modes apply separately on each axis.

**Result:** The required element count, with no physical unit.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### tikhonovLcurve

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `y` holds observations in unit U; `k` holds dimensionless weights. The observation count must be a nonzero power of two. Use the Wiener scratch length helper. `work` holds at least four times the observation count for uncertainty calls.

**Result:** The selected strength in `lambda`; the recovered values and optional standard uncertainties use the supplied buffers, in U.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.


### tikhonovLcurveU

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Call:** Use the method above with the same name and a `U` suffix; spans carry their lengths and buffers are caller-owned.

**Inputs:** `y` holds observations in unit U; `k` holds dimensionless weights. The observation count must be a nonzero power of two. Use the Wiener scratch length helper. `work` holds at least four times the observation count for uncertainty calls.

**Result:** The selected strength in `lambda`; the recovered values and optional standard uncertainties use the supplied buffers, in U.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

## Measured-sample example

```csharp
double[] value = new double[1], uncertainty = new double[1];
Conv.ConvolveU(new double[] { 2 }, new double[] { 3 }, new double[] { 0.5 },
    new double[] { 0 }, 0, uncertainty, new double[5], value);
Console.WriteLine($"{value[0].ToString("0.0", CultureInfo.InvariantCulture)} +/- {uncertainty[0].ToString("0.0", CultureInfo.InvariantCulture)}");
```

```text
6.0 +/- 1.5
```

## Release notes

The C# binding provides all real f64 and f32 functions of the C interface.
It includes span buffers, full error details, and concurrent calls with separate buffers.
.NET 10 and a matching 64-bit native library are required.

Source: [https://github.com/ricemath/ricemath-conv/tree/main/csharp](https://github.com/ricemath/ricemath-conv/tree/main/csharp)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

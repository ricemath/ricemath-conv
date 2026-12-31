# C# and .NET: RiceMath.Conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | <<cut 1201 chars by kit>>

This library smooths measurements, finds pattern matches, and estimates a signal before filtering.
It provides convolution, correlation, and regularized deconvolution of real samples.
The assembly `RiceMath.Conv` for .NET 10 calls the native C library with source-generated P/Invoke.
No third-party package is needed. Use a 64-bit runtime.

## Install

```sh
dotnet add package RiceMath.Conv
```

If the registry does not have this version, build it from the source:

```sh
cargo build --release -p ricemath-conv-capi
dotnet build csharp/src/RiceMath.Conv.csproj -c Release
```

Add a project reference to the assembly from your project, and name the native library in the environment variable `RICEMATH_CONV_LIB`:

```sh
dotnet add <your project>.csproj reference csharp/src/RiceMath.Conv.csproj
export RICEMATH_CONV_LIB="$PWD/target/release/libricemath_conv_capi.so"
```

`csharp/pack.sh` builds the package `RiceMath.Conv` into `target/csharp/pkg`, checks it, and replays the reference test data against it. The package holds the native C library for each <<cut 40 chars by kit>>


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

**Call:** `long ConvolveAuto(ReadOnlySpan<double> x, ReadOnlySpan<double> k, int mode, Span<double> scratch, Span<double> ou
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 75357 bytes)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

---
---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

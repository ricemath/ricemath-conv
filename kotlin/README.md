# Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conv/blob/main/vb/README.md)

This library smooths measurements, finds pattern matches, and estimates a signal before filtering.
It provides convolution, correlation, and regularized deconvolution of real samples.
Kotlin calls the Java package of this library with named and default arguments.
The package is for the desktop and server JVM with Java 22 or later. It is not for Android.

## Install

The package is not on a package index yet. Build it from the source folder with `javac` and `kotlinc`:

```sh
cargo build --release -p ricemath-conv-capi
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -parameters -d target/kotlin/java java/src/main/java/com/ricemath/conv/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/conv/kotlin/*.kt
```

Put `target/kotlin/java`, `target/kotlin/classes` and the file `kotlin-stdlib.jar` of your Kotlin
install on the class path. Tell the program where the native library is with the system property
`ricemath.conv.lib` (for example `-Dricemath.conv.lib=$PWD/target/release/libricemath_conv_capi.so`).
Run Java with `--enable-native-access=ALL-UNNAMED`.

## Example

Save this complete program as `Example.kt`:

```kotlin
import com.ricemath.conv.kotlin.ConvException
import com.ricemath.conv.kotlin.convolve
import com.ricemath.conv.kotlin.outputLen

fun main() {
    val x = doubleArrayOf(1.0, 2.0, 3.0, 4.0)
    val k = doubleArrayOf(0.5, 0.25)
    val out = DoubleArray(outputLen(x.size.toLong(), k.size.toLong(), mode = 0).toInt())
    val written = convolve(x, k, out = out)
    println("$written ${out.toList()}")
    try {
        outputLen(4, 2, 99)
    } catch (error: ConvException) {
        println("${error.kind()} ${error.detail().field}")
        println(error.detail().reason)
    }
}
```

Build it as in the Install section, then compile and run it:

```sh
kotlinc -jvm-target 22 -cp target/kotlin/java:target/kotlin/classes -d target/kotlin/example Example.kt
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.conv.lib="$PWD/target/release/libricemath_conv_capi.so" \
  -cp target/kotlin/java:target/kotlin/classes:target/kotlin/example:path/to/kotlin-stdlib.jar ExampleKt
```

Output:

```text
5 [0.5, 1.25, 2.0, 2.75, 1.0]
INVALID_INPUT mode
must be 0, 1 or 2
```

## Errors

Every call throws `ConvException` when the library rejects an argument. It is not a checked error.
`error.kind()` is one of `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`error.position()` is the one-based place of the argument in the C call.
`error.detail()` has `field` (the name of the argument) and `reason` (the text of the fault).
A call that fails does not change your output arrays.

## Results with a standard deviation

A function with the ending `U` (for example `convolveU`) gives the same values as the function
without it, and also a standard uncertainty for each value. The standard uncertainty is a standard
deviation, in the unit of the value. You pass the standard deviation of each input in `stdDev`
(one value for all, or one for each sample) and read the result in two arrays: `out` holds the
values, and `outStd` holds the standard deviation of each value. Read `outStd[i]` as the
uncertainty of `out[i]`. Errors of different samples are independent. A value of `NaN` or a
negative value in `stdDev` is an error that names `std_dev`. The note of each function says how
its uncertainty is made.

## Functions

Every function is a top-level function of the package `com.ricemath.conv.kotlin`. `DoubleArray`
holds f64 samples; the `FloatArray` form of the same name holds f32 samples. Use mode 0 for
full, 1 for same, and 2 for valid; `mode` is 0 when you leave it out. A function that has only
integer inputs has an `F32` form with a different name, for example `fftLenF32`. Peaks come back
as `Peak` (or `PeakF32`) with the fields `index`, `position`, `height`, `fitHeight`,
`prominence`, `leftBase`, `rightBase`, `width`, `leftX` and `rightX`.
Signals have unit `U`, kernels unit `V`, and convolution and correlation outputs unit `U·V`.

<!-- functions:begin -->
<!-- functions:end -->

## Release notes

No release yet. The package builds from the source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

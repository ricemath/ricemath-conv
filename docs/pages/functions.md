# ricemath-conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conv/blob/main/vb/README.md)

The [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) and [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) pages are new. Each has a complete example with its real output, the units, and the way to read an error. Each page names the functions that its language cannot offer, with the reason. The [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md), [MATLAB](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) and [Excel add-in](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel-xll.md) pages now include the axis, baseline, peak and noise functions. The Excel add-in returns a peak as one range of 10 cells. Its `CONV.VERSION()` function returns the linked library version as text.

For the `_u` calls that return an uncertainty, read [Numbers with an uncertainty](https://github.com/ricemath/ricemath-conv/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## In plain words

This library works on lists of numbers, such as a day of temperature readings.
It smooths them, finds patterns in them, and undoes blurring.

**What you can do with it**

- Smooth a <abbr title="Noise is an unwanted change in a measurement.">noisy</abbr> record with [`convolve`](#convolve).
- Find where a known pattern best matches a record with [`correlate`](#correlate).
- <abbr title="A filter changes a signal with a chosen set of weights.">Filter</abbr> a long record with [`fftconvolve`](#fftconvolve) or [`oaconvolve`](#oaconvolve).
- Let the library pick a method with [`choose_method`](#choose_method).
- Filter live input piece by piece with [`OverlapSave::new`](#overlapsavenew).
- Sharpen a blurred record with [`wiener_deconvolve`](#wiener_deconvolve).
- Combine whole numbers with no <abbr title="Rounding replaces a number with a nearby value that fits the chosen number type.">rounding</abbr> using [`convolve_exact`](#convolve_exact).

**Who uses it**

- Audio engineers remove hiss from a recording.
- Lab scientists sharpen a blurred instrument reading.
- Control engineers filter a sensor <abbr title="A signal is an ordered list of samples.">signal</abbr> before they act on it.
- Radar and sonar programmers find an echo pattern in a received signal.

**Main topics**

- [<abbr title="Convolution combines nearby samples using a moving list of weights.">Convolution</abbr>](https://en.wikipedia.org/wiki/Convolution) mixes each value with its neighbours using chosen weights.
- [<abbr title="Correlation measures how well a pattern matches a signal at each shift.">Cross-correlation</abbr>](https://en.wikipedia.org/wiki/Cross-correlation) scores how well a pattern matches at each shift.
- [<abbr title="Deconvolution estimates a signal before a known filter changed it.">Deconvolution</abbr>](https://en.wikipedia.org/wiki/Deconvolution) estimates the record before a known blur.
- The [<abbr title="A fast Fourier transform separates a signal into frequency parts.">fast Fourier transform</abbr>](https://en.wikipedia.org/wiki/Fast_Fourier_transform) can reduce the work for long filters. Compare timings for your signal and kernel sizes.
- [<abbr title="Regularization limits the effect of noise when a filter is undone.">Regularization</abbr>](https://en.wikipedia.org/wiki/Regularization_(mathematics)) keeps an undone blur from magnifying <abbr title="Noise is an unwanted change in a measurement.">noise</abbr>.

**A short example**

Take the signal 1, 2, 3 and the <abbr title="A kernel is a short list of weights.">kernel</abbr> 1, 1.
Each output adds the <abbr title="A sample is one value in a list of measurements.">samples</abbr> that sit under the weights.
The outputs are 1, 1+2 = 3, 2+3 = 5, and 3.
So `convolve` with <abbr title="Mode::Full keeps every output position, including those where only part of the kernel overlaps the signal.">`Mode::Full`</abbr> returns 1, 3, 5, 3.

![Worked example: the signal 1, 2, 3 and the weights 1, 1 give the output 1, 3, 5, 3.](../images/conv-worked-example.svg)

*Figure: the sums of the worked example, in order.*

## Words to know

- A **[sample](https://en.wikipedia.org/wiki/Sampling_(signal_processing))** is one value in a list of measurements.
- A **[signal](https://en.wikipedia.org/wiki/Signal_(electrical_engineering))** is an ordered list of samples.
- A **[kernel](https://en.wikipedia.org/wiki/Kernel_(image_processing))** is a short list of weights that describes a filter or a pattern.
- A **[filter](https://en.wikipedia.org/wiki/Filter_(signal_processing))** changes a signal with a chosen set of weights.
- **[Convolution](https://en.wikipedia.org/wiki/Convolution)** applies the kernel at each position to combine nearby samples.
- **[Correlation](https://en.wikipedia.org/wiki/Cross-correlation)** measures how well a pattern matches a signal at each shift.
- **[Deconvolution](https://en.wikipedia.org/wiki/Deconvolution)** estimates a signal before a known filter changed it.
- **[Noise](https://en.wikipedia.org/wiki/Noise_(signal_processing))** is an unwanted change in a measurement.
- A **[circular](https://en.wikipedia.org/wiki/Circular_convolution)** signal repeats, so its end joins its start.
- A **[buffer](https://en.wikipedia.org/wiki/Data_buffer)** is space that your program supplies to hold values.
- **<abbr title="Scratch is a buffer used for temporary work.">Scratch</abbr>** is a buffer used for temporary work; its final values have no specified meaning.
- **<abbr title="History holds earlier input samples for the next call.">History</abbr>** is a buffer that holds earlier input samples for the next call.
- A **<abbr title="A block is a group of samples processed in one step.">block</abbr>** is a group of samples processed in one step.
- A **[complex number](https://en.wikipedia.org/wiki/Complex_number)** has a <abbr title="The real part is the component of a complex number without the imaginary unit.">real part</abbr> and an <abbr title="An imaginary part is the coefficient of the square root of minus one.">imaginary part</abbr>.
- A **[conjugate](https://en.wikipedia.org/wiki/Complex_conjugate)** changes the sign of a complex number's imaginary part.
- A **[magnitude](https://en.wikipedia.org/wiki/Magnitude_(mathematics))** is a number's distance from zero.
- A **[real number](https://en.wikipedia.org/wiki/Real_number)** has no imaginary part.
- A **[floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic)** stores an approximate real value with limited precision.
- **[NaN](https://en.wikipedia.org/wiki/NaN)** means that a floating-point value is not a number.
- A **<abbr title="A finite value is neither NaN nor positive or negative infinity.">finite</abbr>** value is neither NaN nor positive or negative infinity.
- An **[FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform)**, or fast Fourier transform, separates a signal into <abbr title="Frequency says how often a change repeats.">frequency</abbr> parts.
- **[Frequency](https://en.wikipedia.org/wiki/Frequency)** says how often a change repeats.
- A **<abbr title="A frequency bin is one position in the list of frequency parts.">frequency bin</abbr>** is one position in the transform's list of frequency parts.
- **[Overlap-add](https://en.wikipedia.org/wiki/Overlap%E2%80%93add_method)** filters blocks with an FFT and adds their shared output parts.
- **[Overlap-save](https://en.wikipedia.org/wiki/Overlap%E2%80%93save_method)** filters blocks with an FFT and discards their repeated output parts.
- A **[FIR](https://en.wikipedia.org/wiki/Finite_impulse_response)**, or finite impulse response filter, uses a fixed, finite list of weights.
- **[Regularization](https://en.wikipedia.org/wiki/Regularization_(mathematics))** limits the effect of noise when a filter is undone.
- A **[signal-to-noise power ratio](https://en.wikipedia.org/wiki/Signal-to-noise_ratio)** compares the wanted signal power with the unwanted noise power.
- A **[noise-to-signal power ratio](https://en.wikipedia.org/wiki/Signal-to-noise_ratio)** compares the same powers in the opposite order.
- A **[Wiener filter](https://en.wikipedia.org/wiki/Wiener_deconvolution)** undoes a circular filter with a supplied signal-to-noise estimate.
- **[Tikhonov smoothing](https://en.wikipedia.org/wiki/Tikhonov_regularization)** limits unstable changes with a positive strength setting.
- **[GCV](https://en.wikipedia.org/wiki/Cross-validation_(statistics))**, or generalized cross-validation, gives a score to compare smoothing settings.
- **[Richardson-Lucy](https://en.wikipedia.org/wiki/Richardson%E2%80%93Lucy_deconvolution)** recovery repeatedly corrects a nonnegative signal estimate.
- A **[row-major](https://en.wikipedia.org/wiki/Row-_and_column-major_order)** grid stores each row's samples together, in row order.
- An **<abbr title="An axis selects rows or columns of a grid.">axis</abbr>** selects rows or columns of a grid.
- A **[trait](https://en.wikipedia.org/wiki/Trait_(computer_programming))** is a Rust set of operations that a type must provide.
- A **<abbr title="A sealed trait permits only the implementations supplied by this library.">sealed trait</abbr>** permits only the implementations supplied by this library.
- A **[power of two](https://en.wikipedia.org/wiki/Power_of_two)** is a whole number made by starting at 1 and repeatedly doubling it.
- A **[rotation factor](https://en.wikipedia.org/wiki/Twiddle_factor)** is a complex weight used within a transform.
- A **[residual](https://en.wikipedia.org/wiki/Errors_and_residuals)** is the part left after an estimate is removed.
- A **[gain](https://en.wikipedia.org/wiki/Gain_(electronics))** is a factor that changes a sample's size.
- **[Overflow](https://en.wikipedia.org/wiki/Integer_overflow)** occurs when a result is too large for its number type.
- <abbr title="usize is Rust's unsigned integer type for buffer lengths.">`usize`</abbr> is Rust's unsigned integer type for buffer lengths.

- **[Rounding](https://en.wikipedia.org/wiki/Floating-point_arithmetic#Rounding_modes)** replaces a number with a nearby representable value.
- **[Precision](https://en.wikipedia.org/wiki/Significand)** describes how many significant digits a number type can retain.
- **[A bit](https://en.wikipedia.org/wiki/Bit)** is one binary digit, either zero or one.
- **[Infinity](https://en.wikipedia.org/wiki/IEEE_754)** is a floating-point value beyond the finite range.
- **[Underflow](https://en.wikipedia.org/wiki/Arithmetic_underflow)** occurs when a nonzero result is too small to retain its usual precision.
- **[IEEE arithmetic](https://en.wikipedia.org/wiki/IEEE_754)** follows the floating-point representation and operation rules of IEEE 754.
- **[A radix-2 transform](https://en.wikipedia.org/wiki/Radix)** splits its work into groups of two at each stage.
- **[A DFT](https://en.wikipedia.org/wiki/Discrete_Fourier_transform)** represents a finite list by its discrete frequency parts.
- **[Zero padding](https://en.wikipedia.org/wiki/Discrete_Fourier_transform)** extends a list with zeros before a transform.
- **[A norm bound](https://en.wikipedia.org/wiki/Norm_(mathematics))** limits the total size of an error across the output.
- **[Relative error](https://en.wikipedia.org/wiki/Approximation_error)** compares the size of an error with the size of the value being estimated.
- **[A linear map](https://en.wikipedia.org/wiki/Linear_map)** preserves sums and multiplication by a constant.
- **[Variance](https://en.wikipedia.org/wiki/Variance)** is the square of a <abbr title="A standard uncertainty describes the spread of a measurement error as a standard deviation.">standard uncertainty</abbr> for an error with zero <abbr title="The mean is the average value.">mean</abbr>.
- **[A standard uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty)** describes the spread of a measurement error as a [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
- **[Independent errors](https://en.wikipedia.org/wiki/Independence_(probability_theory))** have joint probabilities that factor into their separate probabilities.
- **[Bias](https://en.wikipedia.org/wiki/Bias_of_an_estimator)** is the difference between an estimate's average and the value it estimates.
- **[An L-curve](https://en.wikipedia.org/wiki/L-curve)** compares residual size with solution size as the smoothing strength changes.
- **[A logarithmic scale](https://en.wikipedia.org/wiki/Logarithmic_scale)** places equal ratios at equal distances.
- **[A parabola](https://en.wikipedia.org/wiki/Parabola)** is the curve of a quadratic expression used here to refine a nearby peak.
- **[A derivative](https://en.wikipedia.org/wiki/Derivative)** measures how fast an output changes as an input changes.
- **[A quadratic expression](https://en.wikipedia.org/wiki/Quadratic_function)** contains squared input terms and no higher powers.
- **<abbr title="A nonnegative value is zero or greater.">A nonnegative value</abbr>** is zero or greater.
- **[A number-theoretic transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring)** computes frequency-like parts with exact [remainder arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
- **[A prime](https://en.wikipedia.org/wiki/Prime_number)** is a whole number greater than one divisible only by itself and one.
- **[A remainder](https://en.wikipedia.org/wiki/Modulo)** is the part left after division into whole multiples.
- **[The Chinese remainder theorem](https://en.wikipedia.org/wiki/Chinese_remainder_theorem)** reconstructs an integer from its remainders under suitable <abbr title="Coprime moduli are divisors that share no common factor greater than one.">coprime moduli</abbr>.
- **[A cost model](https://en.wikipedia.org/wiki/Analysis_of_algorithms)** estimates arithmetic work using fixed weights for operations.
- **[Saturation](https://en.wikipedia.org/wiki/Saturation_arithmetic)** caps a result at the largest representable value instead of wrapping it.
- **<abbr title="A lane is one row or column processed as a separate signal.">A lane</abbr>** is one row or column processed as a separate signal.
- **<abbr title="A volume is a grid with three dimensions.">A volume</abbr>** is a grid with three dimensions.
- **[Scalar multiplication](https://en.wikipedia.org/wiki/Scalar_multiplication)** multiplies every component by the same single number.
- **[A projection](https://en.wikipedia.org/wiki/Projection_(linear_algebra))** keeps a selected part of a value.
- **[An exponent](https://en.wikipedia.org/wiki/Floating-point_arithmetic)** sets the scale of a floating-point value.
- **<abbr title="libm is the math library used here for square roots and hypotenuse calculations.">libm</abbr>** is the math library used here for square roots and hypotenuse calculations.

## How the parts fit together

- **Space helpers** tell you how much to reserve: `output_len`, `fft_len`, `fft_scratch_len`, `oa_block_len` and the other `*_scratch_len` functions. Call them first.
- **Method choice** compares costs: `method_cost` feeds `choose_method`. `convolve_auto` and `correlate_auto` make that choice for you.
- **Filter and match** functions take a signal, a kernel and a `Mode`, and write into your output buffer. The usual order is: size the output, optionally choose a method, then call the filter.
- **Alternatives** compute the same mathematical operation with different rounding: `convolve`, `fftconvolve` and `oaconvolve` all convolve. Compare `convolve` with `oaconvolve` for a short kernel on a long signal. The faster method depends on both lengths and the sample type. Correlation has the matching alternatives `correlate`, `fftcorrelate` and `oacorrelate`.
- **Repeating signals and grids** use the `circular_*` functions.
- **Batches and axes** run one filter over many signals or over one axis of a grid.
- **Buffers** carry results between calls: the length helpers give element counts for output and scratch buffers. A filter writes samples into its output buffer. Those samples can become the signal input of another filter.
- **Streams** use `OverlapSave` or `DirectFir`: call `new`, then `process` for each piece, then `flush` at the end. Reserve scratch and history buffers before `OverlapSave::new`; pass its returned object to `process` and `flush`.
- **Recovery** functions estimate a signal before filtering. `wiener_deconvolve` needs a noise estimate; `tikhonov_gcv` and `tikhonov_lcurve` pick a strength; `richardson_lucy` needs nonnegative input.
- **Exact integers and volumes** use `convolve_exact` and the `*_3d` functions, with their own length helpers.

![Map of the function groups: reserve space, choose a method, then filter, with repeating, batch, stream and recovery groups beside them.](../images/function-map.svg)

*Figure: illustration, not to scale. Arrows show the usual call order.*

## Input and output rules

Sample values can be `f32`, `f64`, `Complex<f32>`, or `Complex<f64>` unless stated otherwise.
<abbr title="f32 is a floating-point type stored in 32 bits.">`f32`</abbr> stores a real value in 32 bits; <abbr title="f64 is a floating-point type stored in 64 bits.">`f64`</abbr> uses 64 bits for more precision.
A bit is one binary digit.
Use the same sample type throughout a call.
Let `U` be the signal unit and `V` be the kernel unit.
A convolution or correlation output has unit `U·V`.
The library does not multiply by the time or distance between samples.
For recovery functions, use a kernel with no unit and observations in unit `U`.
Lengths count elements, not bytes.
A scratch length counts complex elements unless the function says otherwise. Direct `convolve` and `correlate` need no caller scratch and allocate no memory. They keep 16 sample accumulators for groups where the whole kernel fits. The FFT and automatic methods still need the scratch length returned by their helpers.
Flags and selection values have no unit.

`Mode::Full` keeps all `nx + nk - 1` outputs.
`Mode::Same` keeps `nx` outputs, starting at full output `(nk - 1) / 2`, rounded down.
`Mode::Valid` keeps `nx - nk + 1` outputs where the full kernel fits inside the signal.
`Valid` requires `nk <= nx`.

`Error::InvalidInput` names an input that fails a check.
`Error::NoValue` reports a required length that cannot fit in `usize`.
Extra output elements after the returned count keep their values.
Sample arithmetic can overflow without an error return.
Direct sums keep the effect of NaN or infinity in the outputs that use that sample.
The FFT and overlap-add functions fill the selected output with NaN if any input is not finite.
Automatic selection uses direct sums for such input.
Overlap-save and the FFT recovery functions do not check sample values for finiteness.

**Number types.** Each function `name` takes `f64` numbers. `name_f32` takes `f32` numbers and rounds its result one time to `f32`. `name_u` takes measured numbers, each with its uncertainty, and returns the uncertainty with the result. `name_ratio` takes integers and exact ratios, and rounds each ratio one time to `f64` before it gives the result of the plain form. The ratio result is exact when every input is an integer that `f64` holds and the plain result is a value that `f64` holds. An integer that `f64` cannot hold, such as `9007199254740993_i64`, is an error in `name_ratio`; it is not rounded. A denominator of 0 is also an error. The file `docs/number-forms.tsv` has the list of the forms of each function.

One example of each form, with its output: `noise_std(&[1.0, 3.0])` gives `1.4142135623730951`; `noise_std(&[1.0_f32, 3.0])` gives `1.4142135`; `noise_std_ratio(&[1_i64, 3], work)` gives `1.4142135623730951`, where `work` is a list of `f64` with a place for each input.

## Filter and match a signal

### convolve

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**More detail:** Each result adds the products of the weights and the input samples under them. This is direct [discrete convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution), with the weights visited in their stored order. Rounding affects each sum separately, so a very small output does not inherit the rounding of a nearby large output. Arithmetic can still overflow.

**How it fits:** Use [output_len](#output_len) first to reserve the result. For long inputs, compare [fftconvolve](#fftconvolve) or let [convolve_auto](#convolve_auto) choose.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`.

**Example:** `convolve([1, 2, 3], [1, 1], Full)` writes `[1, 3, 5, 3]`. These numbers have no unit. The `direct_filtering_example` test checks the output.

**Method:** It sums weighted input samples in increasing kernel order. It computes groups of 16 results together where the whole kernel fits, with the same rounding order for each result. Non-finite inputs use scalar sums to preserve NaN bits. See [direct filtering timings](../benchmarks.md).

### correlate

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**More detail:** Each result scores a different shift of the pattern against the record. Direct [cross-correlation](https://en.wikipedia.org/wiki/Cross-correlation) reverses the kernel and changes the sign of each imaginary part before forming convolution sums. Rounding affects each output separately. A NaN affects only sums that use it.

**How it fits:** Use [output_len](#output_len) to size the result. [fftcorrelate](#fftcorrelate) computes the same mathematical scores with different rounding.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`.

**Example:** `correlate([1, 2, 3], [1, 1], Full)` writes `[1, 3, 5, 3]`. These numbers have no unit. The `direct_filtering_example` test checks the output.

**Method:** It uses direct sums with the reversed conjugate kernel. It computes groups of 16 results together where the whole kernel fits. Each result keeps its term order. Non-finite inputs use scalar sums to preserve NaN bits.

### fftconvolve

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**More detail:** The output describes the same linear filter as direct convolution. A [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) separates both zero-padded inputs into frequency parts. The method multiplies matching parts and transforms back. Padding prevents the end from wrapping into the start. Accuracy is bounded for the output as a whole, so very small outputs beside large ones can have large relative errors.

**How it fits:** Reserve work space with [fft_scratch_len](#fft_scratch_len). Use [convolve](#convolve) when accuracy of small individual outputs matters.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.len(), k.len())`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

**Method:** It pads both inputs with zeros and uses FFT multiplication.

### fftcorrelate

**In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

**More detail:** The result gives pattern-match scores in the same order as direct correlation. The [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform) method reverses and conjugates the kernel before multiplying the transformed inputs. Zero padding prevents circular wrapping. Its rounding bound covers the output as a whole rather than each small score separately.

**How it fits:** Use [correlate](#correlate) for direct sums or [oacorrelate](#oacorrelate) for a long record and short pattern. Reserve work space with [fft_scratch_len](#fft_scratch_len).

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.len(), k.len())`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

**Method:** It uses FFT multiplication with the reversed conjugate kernel.

### oaconvolve

**In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

**More detail:** The result joins the filtered pieces into one linear convolution. The [overlap-add method](https://en.wikipedia.org/wiki/Overlap%E2%80%93add_method) transforms each piece and adds the output portions that share positions. The kernel transform is reused across pieces. Rounding is bounded for the output as a whole, and any non-finite input makes every selected output NaN.

**How it fits:** Use [oa_block_len](#oa_block_len) and [oa_scratch_len](#oa_scratch_len) to plan work space. [fftconvolve](#fftconvolve) instead transforms the whole record at once.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `oa_scratch_len(x.len(), k.len())`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

**Method:** It transforms blocks and adds their shared output parts.

### oacorrelate

**In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

**More detail:** The output scores every selected pattern shift across the whole record. The [overlap-add method](https://en.wikipedia.org/wiki/Overlap%E2%80%93add_method) filters pieces with a reversed conjugate kernel and adds their shared output parts. Its rounding bound covers the output as a whole. Any non-finite input makes every selected output NaN.

**How it fits:** Reserve work space with [oa_scratch_len](#oa_scratch_len). [correlate](#correlate) provides direct sums when small scores need individual accuracy.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `oa_scratch_len(x.len(), k.len())`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

**Method:** It uses overlap-add with the reversed conjugate kernel.

### convolve_auto

**In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

**More detail:** The result is the convolution from the selected implementation. A fixed [cost model](https://en.wikipedia.org/wiki/Analysis_of_algorithms) compares direct sums, a whole-record FFT, and overlap-add without timing them. Non-finite input forces direct sums. Accuracy follows the chosen method, and the cost estimate does not guarantee the fastest measured run.

**How it fits:** Use [choose_method](#choose_method) to inspect the choice. Reserve [fft_scratch_len](#fft_scratch_len) elements even when the choice is [convolve](#convolve).

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.len(), k.len())`; required even for a direct choice.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

**Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.

### correlate_auto

**In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

**More detail:** The result is the correlation from the selected implementation. A fixed [cost model](https://en.wikipedia.org/wiki/Analysis_of_algorithms) compares the arithmetic needed by the direct, FFT, and overlap-add methods. Non-finite input forces direct sums. Rounding follows the chosen method, and estimated cost is not a measured duration.

**How it fits:** Use [choose_method](#choose_method) to inspect the choice. [correlate](#correlate), [fftcorrelate](#fftcorrelate), and [oacorrelate](#oacorrelate) let you select a method explicitly.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.len(), k.len())`; required even for a direct choice.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

**Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.

## Filter repeating signals and grids

### circular_convolve

**In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

**More detail:** Each output combines weights with input positions counted around a repeating record. Direct [circular convolution](https://en.wikipedia.org/wiki/Circular_convolution) wraps positions past either end instead of supplying zeros. The output has the signal length, and the kernel must fit within it. Floating-point sums can round or overflow.

**How it fits:** Use [convolve](#convolve) for a record with separate ends. [circular_correlate](#circular_correlate) instead scores a repeating pattern.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `out`: output space in `U·V`; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

**Method:** It sums wrapped input positions in kernel order.

### circular_correlate

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**More detail:** Each output measures a pattern shift on a repeating record. Direct [circular correlation](https://en.wikipedia.org/wiki/Cross-correlation#Cross-correlation_of_periodic_signals) wraps input positions and conjugates the weights. There is one output for each signal position. Floating-point sums can round or overflow.

**How it fits:** Use [correlate](#correlate) when the ends must stay separate. [circular_convolve](#circular_convolve) applies weights as a circular filter.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `out`: output space in `U·V`; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

### circular_convolve_2d

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**More detail:** Each output combines a neighbourhood of the grid, including neighbours across joined edges. Direct [circular convolution](https://en.wikipedia.org/wiki/Circular_convolution) wraps the row and column positions separately. The output keeps the signal grid shape, and both kernel dimensions must fit. Floating-point sums can round or overflow.

**How it fits:** Use [circular_convolve](#circular_convolve) for one repeating direction. [convolve_axis](#convolve_axis) filters independent rows or columns instead of a whole neighbourhood.

**Inputs:**

- `x`: nonempty row-major grid in `U`; sample values are not restricted.
- `k`: nonempty row-major weights in `V`; each grid dimension must fit inside the corresponding signal dimension.
- `out`: output space in `U·V`; at least `x.len()` samples.
- `rows`: signal row count; positive and divides `x.len()` exactly.
- `k_rows`: kernel row count; positive and divides `k.len()` exactly.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short.

**Method:** It sums wrapped input positions in kernel order.

### circular_correlate_2d

**In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

**More detail:** Each output scores a pattern at one position on the repeating grid. Direct [cross-correlation](https://en.wikipedia.org/wiki/Cross-correlation) wraps both coordinates and conjugates each pattern weight. The output keeps the signal grid shape. Floating-point sums can round or overflow.

**How it fits:** Use [circular_convolve_2d](#circular_convolve_2d) to apply a grid filter. [correlate_axis](#correlate_axis) searches each row or column separately.

**Inputs:**

- `x`: nonempty row-major grid in `U`; sample values are not restricted.
- `k`: nonempty row-major weights in `V`; each grid dimension must fit inside the corresponding signal dimension.
- `out`: output space in `U·V`; at least `x.len()` samples.
- `rows`: signal row count; positive and divides `x.len()` exactly.
- `k_rows`: kernel row count; positive and divides `k.len()` exactly.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short.

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

## Process several signals or one grid axis

### convolve_batch

**In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

**More detail:** Each record produces its own result, and those results are placed consecutively. The [automatic convolution method](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) selects arithmetic separately for each record length. No weight combines samples from different records. Each record inherits its selected method's rounding and non-finite behaviour.

**How it fits:** Use [convolve_auto](#convolve_auto) for one record. [convolve_axis](#convolve_axis) applies the same idea to rows or columns of a grid.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit every record.
- `out`: samples in `U·V`; space for the sum of `output_len` over all records.
- `lens`: sample counts for consecutive records within `x`; nonempty, all positive, with a checked sum equal to `x.len()`.
- `scratch`: complex work elements; at least `fft_scratch_len(max(lens), k.len())`.

**Result:** Writes each record result in record order and returns their total sample count.

**It fails when:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.len()` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`.

**Method:** It applies automatic convolution separately to each record or lane.

### correlate_batch

**In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

**More detail:** Each record produces its own result, and those results are placed consecutively. The [automatic convolution method](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) selects arithmetic separately for each record length. No weight combines samples from different records. Each record inherits its selected method's rounding and non-finite behaviour.

**How it fits:** Use [correlate_auto](#correlate_auto) for one record. [correlate_axis](#correlate_axis) applies the same idea to rows or columns of a grid.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit every record.
- `out`: samples in `U·V`; space for the sum of `output_len` over all records.
- `lens`: sample counts for consecutive records within `x`; nonempty, all positive, with a checked sum equal to `x.len()`.
- `scratch`: complex work elements; at least `fft_scratch_len(max(lens), k.len())`.

**Result:** Writes each record result in record order and returns their total sample count.

**It fails when:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.len()` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`.

**Method:** It applies automatic correlation separately to each record or lane.

### convolve_axis

**In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

**More detail:** The output changes only the length of the selected grid dimension. [Discrete convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) or correlation runs independently along each row or column with automatic method choice. Columns are copied through the lane buffer because their samples are separated in row-major storage. Rounding follows the selected method for each lane.

**How it fits:** Use [convolve_batch](#convolve_batch) for consecutive records of different lengths. [output_len](#output_len) gives the new size along the selected axis.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit the selected axis.
- `out`: samples in `U·V`; at least the product of the unchanged dimension and `output_len(shape[axis], k.len(), mode)`.
- `shape`: `[rows, cols]`, in samples; both positive; their checked product equals `x.len()`.
- `axis`: `0` for columns or `1` for rows.
- `scratch`: complex work elements; at least `fft_scratch_len(shape[axis], k.len())`.
- `lane`: temporary samples; for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], k.len(), mode)`; axis 1 accepts an empty buffer.

**Result:** Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

**It fails when:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.len()` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `usize`.

**Method:** It applies automatic convolution separately to each record or lane.

### correlate_axis

**In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

**More detail:** The output changes only the length of the selected grid dimension. [Discrete convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) or correlation runs independently along each row or column with automatic method choice. Columns are copied through the lane buffer because their samples are separated in row-major storage. Rounding follows the selected method for each lane.

**How it fits:** Use [correlate_batch](#correlate_batch) for consecutive records of different lengths. [output_len](#output_len) gives the new size along the selected axis.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit the selected axis.
- `out`: samples in `U·V`; at least the product of the unchanged dimension and `output_len(shape[axis], k.len(), mode)`.
- `shape`: `[rows, cols]`, in samples; both positive; their checked product equals `x.len()`.
- `axis`: `0` for columns or `1` for rows.
- `scratch`: complex work elements; at least `fft_scratch_len(shape[axis], k.len())`.
- `lane`: temporary samples; for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], k.len(), mode)`; axis 1 accepts an empty buffer.

**Result:** Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

**It fails when:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.len()` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `usize`.

**Method:** It applies automatic correlation separately to each record or lane.

## Filter a stream

### OverlapSave::new

**In plain words:** Starts a filter that keeps earlier samples between calls. Use it for measurements that arrive in groups.

**More detail:** The returned object holds the prepared kernel and the buffers needed for later groups. The [overlap-save method](https://en.wikipedia.org/wiki/Overlap%E2%80%93save_method) transforms the kernel once and starts with zero earlier input. The configured block length limits each later input group. Kernel values are not checked for finiteness.

**How it fits:** Reserve work space with [stream_scratch_len](#stream_scratch_len), then call [OverlapSave::process](#overlapsaveprocess) for each group. Finish the record with [OverlapSave::flush](#overlapsaveflush).

**Inputs:**

- `k`: nonempty weights in `V`; sample values are not restricted.
- `history`: mutable samples in `U`; exactly `k.len() - 1` elements; cleared at construction.
- `block`: maximum input group length in samples; at least 1.
- `scratch`: complex work elements; at least `stream_scratch_len(k.len(), block)`; borrowed for the object lifetime.

**Result:** Returns a filter object that borrows the supplied buffers.

**It fails when:** The kernel is empty or history has the wrong length. The block size can be zero, scratch can be too short, or a work length can exceed `usize`.

**Method:** It clears history and transforms the kernel once.

### OverlapSave::process

**In plain words:** Filters the next group of measurements. Earlier groups still affect the result until the filter no longer needs them.

**More detail:** Each call writes the next outputs while retaining the recent input samples. The [overlap-save method](https://en.wikipedia.org/wiki/Overlap%E2%80%93save_method) transforms earlier samples together with new ones and discards the initial outputs affected by wrapping. Input must fit the configured block length. Transform rounding can affect small outputs, and sample finiteness is not checked.

**How it fits:** Create the object with [OverlapSave::new](#overlapsavenew). After the last group, call [OverlapSave::flush](#overlapsaveflush) to obtain the tail.

**Inputs:**

- `self`: the filter object and its retained history; no unit.
- `input`: new samples in `U`; 1 to the configured `block` length.
- `output`: space in `U·V`; at least `input.len()` samples.

**Result:** Writes one output per input, returns `input.len()`, and retains the recent inputs.

**It fails when:** Input is empty or longer than `block`, or output space is too short.

**Method:** It uses overlap-save and updates history.

### OverlapSave::flush

**In plain words:** Returns the filter results that remain after the last input. Use it to finish a record before starting a new one.

**More detail:** The returned tail completes the full convolution of the record received so far. The [overlap-save method](https://en.wikipedia.org/wiki/Overlap%E2%80%93save_method) feeds zero groups until all retained input contributions have been written. History is then cleared for another record. Transform rounding still applies to the tail.

**How it fits:** Call this after the final [OverlapSave::process](#overlapsaveprocess). [overlap_save](#overlap_save) handles construction, processing, and flushing in one call.

**Inputs:**

- `self`: the filter object; no unit.
- `output`: space in `U·V`; at least `k.len() - 1` samples.

**Result:** Writes and returns `k.len() - 1` tail samples and resets history for a new record.

**It fails when:** Output space is too short.

**Method:** It feeds zeros through the overlap-save filter and clears history.

### DirectFir::new

**In plain words:** Starts a filter that can return each new result at once. Use it when a transform would delay the next result.

**More detail:** The object remembers the weights and starts with no earlier signal. This prepares a direct [finite impulse response filter](https://en.wikipedia.org/wiki/Finite_impulse_response), which adds weighted current and earlier samples. It needs history but no transform scratch. The kernel must be nonempty.

**How it fits:** Call [DirectFir::process](#directfirprocess) after construction and [DirectFir::flush](#directfirflush) after the last group. [OverlapSave::new](#overlapsavenew) prepares the transform alternative.

**Inputs:**

- `k`: nonempty weights in `V`; sample values are not restricted.
- `history`: mutable samples in `U`; exactly `k.len() - 1` elements; cleared at construction.

**Result:** Returns a filter object that borrows the supplied buffers and kernel.

**It fails when:** The kernel is empty or history has the wrong length.

**Method:** It clears history and keeps a reference to the weights.

### DirectFir::process

**In plain words:** Filters the next group of measurements. Earlier groups still affect the result until the filter no longer needs them.

**More detail:** The output continues the filtered record from the previous call. A direct [finite impulse response filter](https://en.wikipedia.org/wiki/Finite_impulse_response) sums weights times current and retained samples for each new position. There is no configured maximum group length. Each sum can round or overflow.

**How it fits:** Create the object with [DirectFir::new](#directfirnew). Use [DirectFir::flush](#directfirflush) to recover the remaining outputs after the final input.

**Inputs:**

- `self`: the filter object and its retained history; no unit.
- `input`: new samples in `U`; at least one sample; no upper block limit.
- `output`: space in `U·V`; at least `input.len()` samples.

**Result:** Writes one output per input, returns `input.len()`, and retains the recent inputs.

**It fails when:** Input is empty, or output space is too short.

**Method:** It sums current and retained samples with the weights.

### DirectFir::flush

**In plain words:** Returns the filter results that remain after the last input. Use it to finish a record before starting a new one.

**More detail:** The tail contains the remaining contributions of earlier input samples. A direct [finite impulse response filter](https://en.wikipedia.org/wiki/Finite_impulse_response) sums those contributions as though the new input were zero. It then clears history. Direct floating-point rounding applies to each sum.

**How it fits:** Call this after [DirectFir::process](#directfirprocess). [direct_fir](#direct_fir) returns a whole record and its tail in one call.

**Inputs:**

- `self`: the filter object; no unit.
- `output`: space in `U·V`; at least `k.len() - 1` samples.

**Result:** Writes and returns `k.len() - 1` tail samples and resets history for a new record.

**It fails when:** Output space is too short.

**Method:** It sums the remaining weighted history and clears it.

### overlap_save

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**More detail:** The output includes both the filtered record and its final tail. The [overlap-save method](https://en.wikipedia.org/wiki/Overlap%E2%80%93save_method) processes groups with retained earlier samples and then feeds zeros to finish. It always returns the full linear convolution rather than a mode window. Transform rounding applies, and sample finiteness is not checked.

**How it fits:** Use [stream_scratch_len](#stream_scratch_len) to reserve work space. Use [OverlapSave::new](#overlapsavenew) when the groups arrive in separate calls.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `out`: output space in `U·V`; at least `x.len() + k.len() - 1` samples.
- `history`: temporary samples in `U`; exactly `k.len() - 1` elements.
- `block`: input group length in samples; at least 1.
- `scratch`: complex work elements; at least `stream_scratch_len(k.len(), block)`.

**Result:** Writes and returns `x.len() + k.len() - 1` samples and resets history.

**It fails when:** An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed `usize`.

**Method:** It constructs a transform stream filter, processes the input, and flushes the tail.

### direct_fir

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**More detail:** The output is the full convolution, including the tail after the last input. A direct [finite impulse response filter](https://en.wikipedia.org/wiki/Finite_impulse_response) processes the record and then sums the remaining history. No transform scratch or block setting is needed. Floating-point sums can round or overflow.

**How it fits:** Use [DirectFir::new](#directfirnew) for input arriving in separate calls. [overlap_save](#overlap_save) is the transform alternative for a complete record.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `out`: output space in `U·V`; at least `x.len() + k.len() - 1` samples.
- `history`: temporary samples in `U`; exactly `k.len() - 1` elements.

**Result:** Writes and returns `x.len() + k.len() - 1` samples and resets history.

**It fails when:** An input is empty, history has the wrong length, or output space is too short. A required length can exceed `usize`.

**Method:** It constructs a direct stream filter, processes the input, and flushes the tail.

## Estimate a signal before filtering

### wiener_deconvolve

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**More detail:** The estimate reduces blur while limiting the amplification of noise. [Wiener deconvolution](https://en.wikipedia.org/wiki/Wiener_deconvolution) scales each observed frequency part by a recovery weight. That weight is the conjugate kernel response divided by the sum of its squared magnitude and the reciprocal signal-to-noise ratio. The model is circular and requires a power-of-two record length. Regularization introduces bias, so the estimate need not recover the original exactly.

**How it fits:** Reserve work space with [wiener_scratch_len](#wiener_scratch_len). Use [wiener_deconvolve_nsr](#wiener_deconvolve_nsr) when the noise ratio varies across frequencies.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.len()` elements; sample values are not restricted.
- `snr`: signal-to-noise power ratio; no unit; finite and greater than zero.
- `out`: space in `U`; at least `y.len()` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Writes and returns `y.len()` estimated samples in `U`; the model joins the end to the start.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`.

**Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.

### wiener_deconvolve_nsr

**In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

**More detail:** The estimate can suppress noisy frequency ranges more strongly than quiet ones. [Wiener deconvolution](https://en.wikipedia.org/wiki/Wiener_deconvolution) adds the supplied noise-to-signal ratio to the squared kernel response separately in each frequency bin. Every ratio must be finite and positive. The circular estimate has transform rounding and regularization bias.

**How it fits:** Use [wiener_deconvolve](#wiener_deconvolve) for a single signal-to-noise ratio. Both calls use [wiener_scratch_len](#wiener_scratch_len) to size scratch.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.len()` elements; sample values are not restricted.
- `nsr`: noise-to-signal power ratios; no unit; exactly `y.len()` finite positive values in FFT bin order.
- `out`: space in `U`; at least `y.len()` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Writes and returns `y.len()` estimated samples in `U`; the model joins the end to the start.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed `usize`.

**Method:** It applies a Wiener filter with one noise strength per frequency bin.

### tikhonov_gcv

**In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

**More detail:** The result scores one proposed smoothing strength rather than returning a recovered signal. [Generalized cross-validation](https://en.wikipedia.org/wiki/Cross-validation_(statistics)) divides a sum of squared residual contributions by the square of their total weight. A smaller score favours a strength by this rule without proving it is best for the unknown signal. The FFT calculation uses the circular model and a positive finite strength.

**How it fits:** Compare scores across strengths, then use [wiener_deconvolve](#wiener_deconvolve) with the reciprocal strength as its signal-to-noise ratio. [tikhonov_lcurve](#tikhonov_lcurve) selects a strength by another rule.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.len()` elements; sample values are not restricted.
- `lambda`: smoothing strength; no unit; finite and greater than zero.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`.

**Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.

### tikhonov_lcurve

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**More detail:** The output balances a small mismatch to the observations against a small recovered signal. The [L-curve method](https://en.wikipedia.org/wiki/L-curve) compares their sizes on logarithmic scales and selects the strongest bend. It searches a finite grid and refines the best point with a parabola, so the selected strength is approximate. A curve with no usable corner gives an error.

**How it fits:** Use [tikhonov_gcv](#tikhonov_gcv) to compare strengths with a different score. [tikhonov_lcurve_u](#tikhonov_lcurve_u) also propagates observation uncertainties.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.len()` elements.
- `out`: space in `U`; at least `y.len()` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Writes `y.len()` estimated samples and returns the chosen strength, with no unit. The strength is at the corner of the L-curve, the point where the curve bends most.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. It also fails when the curve has no corner: a zero signal or kernel, a straight curve, or a bend at the end of the tested range.

**Method:** It tests 321 strengths, measures the bend of the curve of residual size against solution size, and refines the best one with a parabola.

### tikhonov_lcurve_u

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**More detail:** The estimated values and chosen strength match the value-only call exactly. After the [L-curve method](https://en.wikipedia.org/wiki/L-curve) chooses a strength, squared filter weights carry independent observation variances into output variances. The square roots give standard uncertainties. These uncertainties treat the strength as fixed and omit regularization bias.

**How it fits:** Use [tikhonov_lcurve](#tikhonov_lcurve) when uncertainties are not needed. [wiener_deconvolve_u](#wiener_deconvolve_u) propagates uncertainties for a supplied strength instead.

**Inputs:**

- `y`, `k`: as for `tikhonov_lcurve`.
- `std_dev`: uncertainty of each observation in `U`; one value for all or one for each; finite and not negative.
- `out`, `out_std`: space in `U`; at least `y.len()` samples each.
- `work`: real work elements; at least `2 * y.len()` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Writes the same estimate as `tikhonov_lcurve`, with the same bits, and one standard uncertainty for each sample. Returns the strength. Errors of two observations are independent, and the strength is treated as fixed.

**It fails when:** `tikhonov_lcurve` fails, or `std_dev` has a wrong length or a value that is negative or not finite (the error names `std_dev`), or a buffer is too short.

**Method:** It picks the strength as `tikhonov_lcurve` does, then adds the squared filter weights times the squared uncertainties.

### richardson_lucy

**In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

**More detail:** The estimate stays within a model of nonnegative measurements and weights. [Richardson-Lucy deconvolution](https://en.wikipedia.org/wiki/Richardson%E2%80%93Lucy_deconvolution) repeatedly compares the observed record with its predicted blur and multiplies the estimate by a back-projected correction. The implementation uses direct circular sums and the requested iteration count. More iterations do not guarantee a more accurate recovery in the presence of noise.

**How it fits:** Use [circular_convolve](#circular_convolve) to form a forward blur with the same boundary model. [wiener_deconvolve](#wiener_deconvolve) is an alternative that uses a supplied noise ratio.

**Inputs:**

- `y`: real `f32` or `f64` samples in `U`; nonempty, finite, and nonnegative.
- `k`: real weights with no unit; nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero.
- `iterations`: correction count; at least 1; no unit.
- `out`: space in `U`; at least `y.len()` samples.
- `scratch`: real work elements; at least `2 * y.len()` samples.

**Result:** Writes and returns `y.len()` estimated samples in `U` for a circular filter model.

**It fails when:** A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Work length can exceed `usize`.

**Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.

## Choose a method and reserve space

### method_cost

**In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

**More detail:** The count compares arithmetic work rather than elapsed time. This [algorithm analysis](https://en.wikipedia.org/wiki/Analysis_of_algorithms) assigns fixed weights to direct products, transform steps, and complex products. Counts stop at the largest representable integer instead of wrapping. Hardware speed and memory traffic are not measured.

**How it fits:** Use [choose_method](#choose_method) to select the smallest count. [convolve_auto](#convolve_auto) makes that choice during filtering.

**Inputs:**

- `method`: `Direct`, `Fft`, or `OverlapAdd`; no unit.
- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `complex`: true for complex samples, false for real samples; no unit.

**Result:** Returns an estimated real-operation count, capped at `usize::MAX`; it is not a time in seconds.

**It fails when:** Either input length is zero, or the selected transform method needs a transform length that exceeds `usize`. Direct counts saturate without failure.

**Method:** It counts operations with a fixed cost model.

### choose_method

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**More detail:** The returned method has the smallest available arithmetic estimate. This [cost model](https://en.wikipedia.org/wiki/Analysis_of_algorithms) keeps a fixed tie order and skips transform lengths that cannot be represented. A false finite flag forces direct sums after length checks. It gives a repeatable choice rather than a measured speed guarantee.

**How it fits:** Use [method_cost](#method_cost) to inspect individual estimates. [convolve_auto](#convolve_auto) and [correlate_auto](#correlate_auto) check sample finiteness and run the choice.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `complex`: true for complex samples, false for real samples; no unit.
- `finite`: true only when all input samples are finite; no unit.

**Result:** Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`.

**It fails when:** Either input length is zero; unavailable transform sizes are skipped.

**Method:** It compares fixed operation estimates and chooses the least cost.

### output_len

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**More detail:** The count describes the selected part of the full linear result. [Discrete convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) has a full length formed by adding the two input lengths and subtracting one. Same keeps the signal length, while Valid keeps only positions where all weights fit. Checked integer arithmetic avoids a wrapped length.

**How it fits:** Use the count to reserve output for [convolve](#convolve) or [correlate](#correlate). [fft_scratch_len](#fft_scratch_len) separately sizes transform work space.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` requires `nk <= nx`.

**Result:** Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.

**It fails when:** Either length is zero, Valid has `nk > nx`, or the Full length exceeds `usize`.

**Method:** It selects the requested output window with checked integer arithmetic.

### fft_len

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**More detail:** The returned length holds the full linear convolution without wrapping. The radix-2 [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform) needs a power of two, so the helper rounds the full length upward. This is an exact integer size calculation. An unrepresentable rounded length gives an error.

**How it fits:** Use [fft_scratch_len](#fft_scratch_len) to turn this transform size into work space. [fftconvolve](#fftconvolve) uses that work space for filtering.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns the smallest power of two at least `nx + nk - 1`, in samples.

**It fails when:** Either length is zero or the full length or its next power of two exceeds `usize`.

**Method:** It rounds the full output length up to a power of two.

### fft_scratch_len

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**More detail:** The count reserves two transform arrays and a shared array of rotation factors. The [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform) uses these factors to combine smaller transforms. The count is in complex elements rather than bytes. The helper checks that the lengths fit the integer type.

**How it fits:** Use this before [fftconvolve](#fftconvolve), [fftcorrelate](#fftcorrelate), or [convolve_auto](#convolve_auto). [output_len](#output_len) sizes their separate result buffer.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`.

**It fails when:** Either length is zero or the transform or work length exceeds `usize`.

**Method:** It counts two transform buffers and their shared rotation factors.

### oa_block_len

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**More detail:** The result is the transform length, not the number of new samples in a piece. The [overlap-add method](https://en.wikipedia.org/wiki/Overlap%E2%80%93add_method) leaves room for the kernel tail inside every transform. A fixed kernel-size rule caps the transform at the full-record size. This rule is deterministic and is not a timing measurement.

**How it fits:** Use [oa_scratch_len](#oa_scratch_len) to size the corresponding work space. [oaconvolve](#oaconvolve) uses the selected block transform length.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns an FFT length `N` in samples. It is the smaller of `fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.

**It fails when:** Either length is zero or the full transform length exceeds `usize`.

**Method:** It chooses a power-of-two transform length from the kernel size and full length.

### oa_scratch_len

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**More detail:** The count reserves two block-transform arrays and their shared rotation factors. The [overlap-add method](https://en.wikipedia.org/wiki/Overlap%E2%80%93add_method) reuses this work space for successive pieces. It counts complex elements rather than signal samples or bytes. Checked arithmetic rejects sizes that cannot fit.

**How it fits:** Use this before [oaconvolve](#oaconvolve) or [oacorrelate](#oacorrelate). [oa_block_len](#oa_block_len) reports their transform length.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`.

**It fails when:** Either length is zero or a required transform or work length exceeds `usize`.

**Method:** It counts the overlap-add transform buffers and rotation factors.

### stream_scratch_len

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**More detail:** The count includes space for a new group together with retained earlier samples. The [overlap-save method](https://en.wikipedia.org/wiki/Overlap%E2%80%93save_method) rounds that combined window to a power-of-two transform length. Two arrays and rotation factors share the work buffer. Zero input sizes and unrepresentable lengths are rejected.

**How it fits:** Use the count before [OverlapSave::new](#overlapsavenew) or [overlap_save](#overlap_save). Reserve the separate history buffer from the kernel length.

**Inputs:**

- `nk`: kernel length in samples; at least 1.
- `block`: maximum group length in samples; at least 1.

**Result:** Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.

**It fails when:** Either input is zero or a required length exceeds `usize`.

**Method:** It rounds the combined group and history length up and counts transform work space.

### wiener_scratch_len

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**More detail:** The count reserves observation and kernel transforms together with shared rotation factors. [Wiener deconvolution](https://en.wikipedia.org/wiki/Wiener_deconvolution) works directly at the circular record length. That length must already be a nonzero power of two. Checked arithmetic rejects an unrepresentable work size.

**How it fits:** Use this before [wiener_deconvolve](#wiener_deconvolve), [tikhonov_gcv](#tikhonov_gcv), or [tikhonov_lcurve](#tikhonov_lcurve). The returned count excludes their result buffers.

**Inputs:**

- `ny`: observed signal length in samples; a nonzero power of two.

**Result:** Returns `2 * ny + ny / 2` complex elements.

**It fails when:** The length is zero, is not a power of two, or the work length exceeds `usize`.

**Method:** It counts two transform buffers and rotation factors.

## Exact integers and volumes

### convolve_exact

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**More detail:** Each output is an exact integer sum rather than a rounded floating-point value. Short kernels use direct sums; longer ones use a [number-theoretic transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring) and the [Chinese remainder theorem](https://en.wikipedia.org/wiki/Chinese_remainder_theorem) to reconstruct signed sums. A conservative bound rejects some inputs even when their actual result would fit. The transform length has the stated upper limit.

**How it fits:** Use [exact_scratch_len](#exact_scratch_len) to reserve integer work space. [convolve](#convolve) instead accepts floating-point samples and supports mode windows.

**Inputs:**

- `x`: `i64` signal values; nonempty.
- `k`: `i64` weights; nonempty.
- `out`: `i128` space; at least `x.len() + k.len() - 1` elements.
- `scratch`: `u64` work elements; at least `exact_scratch_len(x.len(), k.len())`.

**Result:** Writes and returns `x.len() + k.len() - 1` exact sums as `i128`.

**It fails when:** An input is empty, a buffer is too short, or the result could pass the `i128` range (the bound is the shorter length times the largest absolute value of each input). It fails before any work. A transform longer than 2^23 also fails.

**Method:** Short inputs use direct sums. Long inputs use number-theoretic transforms modulo several primes and combine the parts with the Chinese remainder theorem.

### exact_scratch_len

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**More detail:** The count is zero when the integer convolution uses direct sums. Otherwise a [number-theoretic transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring) needs two transform arrays and space for prime remainders. The count is in integer elements rather than complex elements. Length overflow and transforms beyond the supported limit give errors.

**How it fits:** Use this before [convolve_exact](#convolve_exact). [fft_scratch_len](#fft_scratch_len) serves the separate floating-point transform path.

**Inputs:**

- `nx`: signal length in samples; at least 1.
- `nk`: kernel length in samples; at least 1.

**Result:** Returns 0 when direct sums are used, else `2 * L + 5 * (nx + nk - 1)` elements, where `L` is the smallest power of two at least `nx + nk - 1`.

**It fails when:** Either length is zero, a length exceeds `usize`, or the transform is longer than 2^23.

**Method:** It counts two transform buffers and the remainders of every prime.

### circular_convolve_3d

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**More detail:** Each output combines a volume neighbourhood across all three joined pairs of faces. Direct [circular convolution](https://en.wikipedia.org/wiki/Circular_convolution) wraps each coordinate separately. The last coordinate changes fastest in storage, and the output shape matches the signal. Sums can round or overflow.

**How it fits:** Use [convolve_3d](#convolve_3d) when opposite faces must remain separate. [circular_convolve_2d](#circular_convolve_2d) handles a repeating surface.

**Inputs:**

- `x`: signal samples in row-major order, with the last index fastest; nonempty.
- `shape`: three positive sizes whose product is `x.len()`.
- `k`: weights, nonempty; `k_shape`: three positive sizes whose product is `k.len()`, none larger than `shape`.
- `out`: space; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples with the shape of `x`.

**It fails when:** A size or product is wrong (the error names `shape` or `k_shape`), the kernel is larger on an axis, or `out` is too short.

**Method:** It sums wrapped input positions in kernel order.

### convolve_3d

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**More detail:** Each output adds weights times matching input values across three directions. Direct [discrete convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) treats positions outside the volume as zero and selects the mode on each axis. It uses the full kernel neighbourhood rather than three independent one-dimensional filters. Sums can round or overflow.

**How it fits:** Use [output_len_3d](#output_len_3d) to reserve the result. [convolve_3d_u](#convolve_3d_u) also returns its uncertainty.

**Inputs:**

- `x`, `shape`, `k`, `k_shape`: as for `circular_convolve_3d`.
- `mode`: `Full`, `Same` or `Valid`, applied on each axis as `convolve_axis` does.
- `out`: space; at least `output_len_3d(shape, k_shape, mode)` samples.

**Result:** Writes and returns the number of output samples in row-major order.

**It fails when:** A size or product is wrong, the mode is `Valid` and the kernel is longer than the signal on an axis (the error names `k`), or `out` is too short.

**Method:** It sums the products of weights and signal samples in kernel order.

### convolve_3d_u

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**More detail:** The value result matches the ordinary volume convolution exactly. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) adds products of squared values and squared standard uncertainties for independent errors. It includes uncertainty from both the signal and the kernel, including their product contribution. This form accepts real samples, and floating-point rounding still applies.

**How it fits:** Use [u3_work_len](#u3_work_len) to reserve work space. [convolve_3d](#convolve_3d) returns only the values.

**Inputs:**

- `x`, `shape`, `k`, `k_shape`, `mode`, `out`: as for `convolve_3d`.
- `sd`: `std_dev` for the signal and `std_dev_k` for the kernel; one value for all or one for each sample; finite and not negative.
- `out_std`: space for one uncertainty for each output.
- `work`: real work elements; at least `u3_work_len(shape, k_shape, mode)`.

**Result:** Writes the same values as `convolve_3d`, with the same bits, and the standard uncertainty of each output. Errors of two samples are independent.

**It fails when:** `convolve_3d` fails, a value of `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it), or a buffer is too short.

**Method:** It computes the exact variance of a linear map, the sum of squared weights times squared uncertainties, with the same sums.

### output_len_3d

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**More detail:** The count is the total number of elements in the selected output volume. [Discrete convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) supplies an output length for each axis, and the helper multiplies those lengths. The result is a count rather than a shape. Checked arithmetic rejects a product that cannot fit.

**How it fits:** Use this before [convolve_3d](#convolve_3d). [output_len](#output_len) provides the rule applied to each axis.

**Inputs:**

- `shape`: three signal sizes; `k_shape`: three kernel sizes; `mode`: `Full`, `Same` or `Valid`.

**Result:** Returns the product of the output sizes of the three axes.

**It fails when:** The size rules of `output_len` fail on an axis or the product exceeds `usize`.

**Method:** It applies `output_len` to each axis and multiplies with checked arithmetic.

### u3_work_len

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**More detail:** The count reserves squared signal values, squared kernel values, their uncertainties, and a temporary output. These arrays support [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) through the volume filter. The count is in real elements. Invalid dimensions or an unrepresentable total give an error.

**How it fits:** Use this before [convolve_3d_u](#convolve_3d_u). [output_len_3d](#output_len_3d) sizes the value and uncertainty outputs.

**Inputs:**

- `shape`: three signal sizes; `k_shape`: three kernel sizes; `mode`: `Full`, `Same` or `Valid`.

**Result:** Returns `2 * nx + 2 * nk + nout` elements, with `nx` and `nk` the sample counts of the signal and the kernel.

**It fails when:** `output_len_3d` fails or the sum exceeds `usize`.

**Method:** It counts the squared signal, the squared kernel and one output of squares.

## Work with individual numbers

### Complex::new

**In plain words:** Makes a number with two parts. Use it to supply a complex sample.

**More detail:** The result stores the supplied real and imaginary parts without arithmetic. This constructs a [complex number](https://en.wikipedia.org/wiki/Complex_number) without changing its precision. NaN and infinity remain allowed parts.

**How it fits:** Use [Sample::to_complex](#sampleto_complex) to convert an existing sample. [Complex::abs](#complexabs) then measures its magnitude.

**Inputs:**

- `re`: real part; `f32` or `f64`; any value.
- `im`: imaginary part of the same type and unit; any value.

**Result:** Returns a complex number with the supplied parts.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It stores the two parts.

### Complex::conj

**In plain words:** Changes the direction of the imaginary part. Use it when a complex pattern needs its conjugate.

**More detail:** The result keeps the real part and negates the imaginary part. This is [complex conjugation](https://en.wikipedia.org/wiki/Complex_conjugate). It adds no summation rounding and does not reject non-finite parts.

**How it fits:** Use [correlate](#correlate) when the library should conjugate pattern weights for you. [Sample::conj](#sampleconj) also accepts real samples.

**Inputs:**

- `self`: complex number; any parts in the same unit.

**Result:** Returns the conjugate, in the input unit.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It negates the imaginary part.

### Complex::scale

**In plain words:** Changes the size of a complex sample by a real factor. Use it to change the sample gain.

**More detail:** The result multiplies both parts by the same real factor. This is [scalar multiplication](https://en.wikipedia.org/wiki/Scalar_multiplication) of the two-part number. Each product can round or overflow.

**How it fits:** Use [Sample::scale](#samplescale) for either real or complex samples. [Complex::abs](#complexabs) measures the resulting size.

**Inputs:**

- `self`: complex sample in `U`; any parts.
- `s`: real factor in `V`; any value.

**Result:** Returns a complex product in `U·V`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It multiplies each part by the factor.

### Complex::norm_sqr

**In plain words:** Tells you the squared size of a complex number. Use it when you need a power-like value.

**More detail:** The result adds the square of the real part to the square of the imaginary part. This is the squared [complex magnitude](https://en.wikipedia.org/wiki/Absolute_value#Complex_numbers). Intermediate squares can overflow even when the magnitude itself would fit.

**How it fits:** Use [Complex::abs](#complexabs) when you need the magnitude with safer intermediate range. [Float::sqrt](#floatsqrt) converts a representable squared size to a size.

**Inputs:**

- `self`: complex number in `U`; any parts.

**Result:** Returns the squared magnitude in `U²`; intermediate squares can overflow.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It sums the squares of both parts.

### Complex::abs

**In plain words:** Tells you the size of a complex number without its direction. Use it to compare sample sizes.

**More detail:** The result is the distance of the complex value from zero. The [hypotenuse](https://en.wikipedia.org/wiki/Hypot) calculation combines both parts through libm without overflowing their intermediate squares. The returned magnitude can still exceed the representable range.

**How it fits:** Compare [Complex::norm_sqr](#complexnorm_sqr) when a squared magnitude is sufficient. [Sample::modulus](#samplemodulus) also handles real samples.

**Inputs:**

- `self`: complex number in `U`; any parts.

**Result:** Returns its magnitude in `U`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It uses `libm` through the real type hypot operation.

### Complex::is_finite

**In plain words:** Checks whether both parts can describe finite measurements. Use it before a calculation that must exclude invalid numbers.

**More detail:** The result is true only when neither part is NaN or infinite. This uses [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) finiteness checks on both stored parts. A finite input can still overflow in later arithmetic.

**How it fits:** Use [Float::is_finite](#floatis_finite) for one real value. [Sample::is_finite](#sampleis_finite) accepts either sample kind.

**Inputs:**

- `self`: complex number; any parts and unit.

**Result:** Returns true only when both parts are finite; no unit.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It checks the finite flag of each part.

### Float::from_f64

**In plain words:** Converts a value to the real number type you need. Use it when a constant starts as an f64.

**More detail:** The result represents the supplied value in the selected real type. [Floating-point rounding](https://en.wikipedia.org/wiki/Floating-point_arithmetic#Rounding_modes) selects the nearest value and resolves ties with an even last digit. Narrowing to f32 may lose precision or produce infinity.

**How it fits:** Use [Float::to_f64](#floatto_f64) for the reverse conversion. [Complex::new](#complexnew) combines two converted real values.

**Inputs:**

- `v`: any `f64` value in `U`; target type is `f32` or `f64`.

**Result:** Returns the nearest target value in `U`, with a halfway case rounded to the value whose last binary digit is even; conversion to `f32` can give infinity.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It converts the floating-point representation.

### Float::to_f64

**In plain words:** Converts a real sample to the wider real type. Use it when later work needs f64.

**More detail:** The result expresses the same value as an f64. This [floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) widens an f32 or leaves an f64 unchanged. Every finite supported input is represented exactly.

**How it fits:** Use [Float::from_f64](#floatfrom_f64) to select a target real type. [Sample::to_complex](#sampleto_complex) changes the number of parts rather than the precision.

**Inputs:**

- `self`: any `f32` or `f64` value in `U`.

**Result:** Returns the value as `f64` in `U`; finite values convert exactly.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It widens the floating-point representation.

### Float::abs

**In plain words:** Tells you the size of a real value without its sign. Use it to compare positive and negative changes.

**More detail:** The result removes the sign of the real value by clearing its sign bit. This computes the [absolute value](https://en.wikipedia.org/wiki/Absolute_value) without rounding a sum or product. Non-finite inputs remain non-finite.

**How it fits:** Use [Sample::modulus](#samplemodulus) for real or complex samples. [Float::hypot](#floathypot) combines the sizes of two perpendicular components.

**Inputs:**

- `self`: any real value in `U`.

**Result:** Returns the absolute value in `U`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It clears the sign bit.

### Float::sqrt

**In plain words:** Tells you which nonnegative size has a given square. Use it to turn a squared size into a size.

**More detail:** The result is the nonnegative value whose square matches the input, within floating-point rounding. The [square-root](https://en.wikipedia.org/wiki/Square_root) calculation calls libm for the selected real type. Negative inputs give NaN rather than an error return.

**How it fits:** Use [Complex::norm_sqr](#complexnorm_sqr) to form a squared magnitude. [Float::hypot](#floathypot) avoids separately squaring two components.

**Inputs:**

- `self`: any real value in `U²`; a negative value gives NaN.

**Result:** Returns the square root in `U`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It calls the matching `libm` square-root function.

### Float::hypot

**In plain words:** Tells you the distance from two perpendicular changes. Use it when squaring the changes separately could lose range.

**More detail:** The result combines two perpendicular components into one distance. The [hypotenuse](https://en.wikipedia.org/wiki/Hypot) calculation in libm avoids overflow or underflow of intermediate squares. Floating-point rounding still applies, and the final distance may exceed the type range.

**How it fits:** Use [Complex::abs](#complexabs) for a stored complex number. [Float::sqrt](#floatsqrt) instead takes an already formed squared distance.

**Inputs:**

- `self`: any real value in `U`.
- `other`: any real value in the same unit.

**Result:** Returns the combined magnitude in `U` without overflow or underflow of intermediate squares.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It calls the matching `libm` hypot function.

### Float::is_finite

**In plain words:** Checks whether a real value can describe a finite measurement. Use it to reject NaN and infinity.

**More detail:** The result distinguishes ordinary finite values from NaN and infinities. The [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) check tests the exponent representation without changing the input. It does not predict overflow in a later calculation.

**How it fits:** Use [Complex::is_finite](#complexis_finite) to check both complex parts. [choose_method](#choose_method) uses a finite flag to permit transform methods.

**Inputs:**

- `self`: any real value and unit.

**Result:** Returns true for finite values; no unit.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It tests the floating-point exponent bits.

### Sample::conj

**In plain words:** Gets the conjugate of a sample without choosing a real or complex path. Use it in code that accepts either sample type.

**More detail:** The result negates the imaginary part of a complex sample and leaves a real sample unchanged. This is [complex conjugation](https://en.wikipedia.org/wiki/Complex_conjugate) through the shared sample interface. It performs no magnitude calculation or finiteness check.

**How it fits:** Use [Complex::conj](#complexconj) for an explicitly complex value. [correlate](#correlate) conjugates its pattern internally.

**Inputs:**

- `self`: any supported sample in `U`.

**Result:** Returns the conjugate in `U`; a real value is unchanged.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It negates the imaginary part for complex samples.

### Sample::to_complex

**In plain words:** Gives any sample a complex form. Use it before work that needs two number parts.

**More detail:** The result preserves a complex sample or places a real sample beside a zero imaginary part. This embeds the sample in the [complex numbers](https://en.wikipedia.org/wiki/Complex_number). It keeps the real component type and adds no rounding arithmetic.

**How it fits:** Use [Sample::from_complex](#samplefrom_complex) to return to the sample type. [fftconvolve](#fftconvolve) uses complex work buffers for real and complex input.

**Inputs:**

- `self`: any supported sample in `U`.

**Result:** Returns a complex sample in `U`; a real input gets a zero imaginary part.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It copies existing parts or adds a zero part.

### Sample::from_complex

**In plain words:** Gets a sample from a complex value. Use it when transform work must return to the original sample type.

**More detail:** The result keeps both parts for a complex target and only the real part for a real target. This is a projection from a [complex number](https://en.wikipedia.org/wiki/Complex_number) to the requested sample representation. A real target discards the imaginary part even when it is nonzero.

**How it fits:** Use [Sample::to_complex](#sampleto_complex) before complex work. [Complex::new](#complexnew) constructs the two-part input directly.

**Inputs:**

- `c`: any complex value in `U`; target is a supported sample type.

**Result:** Returns the complex value or just its real part, in `U`, according to the target type.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It copies both parts for a complex target and keeps only the real part for a real target.

### Sample::scale

**In plain words:** Changes the size of a real or complex sample. Use it in a filter that accepts either type.

**More detail:** The result multiplies the sample by a real factor. This [scalar multiplication](https://en.wikipedia.org/wiki/Scalar_multiplication) changes both parts of a complex sample and the sole value of a real sample. Each product can round or overflow.

**How it fits:** Use [Complex::scale](#complexscale) for an explicitly complex sample. [Sample::modulus](#samplemodulus) measures the size after scaling.

**Inputs:**

- `self`: any supported sample in `U`.
- `s`: any real factor in `V`, of the sample real type.

**Result:** Returns the product in `U·V`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It multiplies the sample parts by the real factor.

### Sample::modulus

**In plain words:** Tells you the size of a sample of either kind. Use it when the sign or complex direction does not matter.

**More detail:** The result is a nonnegative real size for either sample kind. It uses [absolute value](https://en.wikipedia.org/wiki/Absolute_value) for real input and a libm hypotenuse calculation for complex input. The complex path avoids overflowing intermediate squares, though the final size can still overflow.

**How it fits:** Use [Complex::abs](#complexabs) for complex values or [Float::abs](#floatabs) for real values. [Sample::scale](#samplescale) changes the sample size.

**Inputs:**

- `self`: any supported sample in `U`.

**Result:** Returns a real magnitude in `U`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It uses absolute value for real samples and `libm` hypot for complex samples.

### Sample::is_finite

**In plain words:** Checks all parts of a sample for finite values. Use it in code that accepts real or complex measurements.

**More detail:** The result is true when every part is neither NaN nor infinite. The shared interface applies [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) finiteness checks to the supported sample kind. It does not prevent overflow after the check.

**How it fits:** Use [Float::is_finite](#floatis_finite) or [Complex::is_finite](#complexis_finite) for a specific kind. [convolve_auto](#convolve_auto) checks all input samples before choosing a method.

**Inputs:**

- `self`: any supported sample and unit.

**Result:** Returns true only when every part is finite; no unit.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It checks the finite flag of each part.

## Uncertainty of the output

The `_u` functions take `std_dev` (one standard uncertainty for each sample of the signal, or one value for all) and `std_dev_k` (the same for the kernel), each in the unit of the sample, finite and not negative. A zero is allowed. The errors of two samples are independent. They write the same values as the function without `_u` and, in `out_std`, the standard uncertainty of each output, from the exact variance `conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2)`; a small negative round-off value becomes zero. Only real samples (`f32`, `f64`) are supported; complex samples are not written yet. `richardson_lucy` has no `_u` form: it is not linear and has no simple rule. Run it again on copies of `y` with noise of size `std_dev` and a fixed seed, and take the standard deviation of the outputs.

### convolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The values match the corresponding value-only call bit for bit. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) adds contributions from uncertain signal values, uncertain kernel values, and their products before taking square roots. This uses the same direct method for the variance sums. Only real samples and independent errors are supported, and floating-point rounding still applies.

**How it fits:** Use [convolve](#convolve) when uncertainties are not needed. Reserve real work space with [u_work_len](#u_work_len).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### correlate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The values match the corresponding value-only call bit for bit. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) adds contributions from uncertain signal values, uncertain kernel values, and their products before taking square roots. This uses the same direct method for the variance sums. Only real samples and independent errors are supported, and floating-point rounding still applies.

**How it fits:** Use [correlate](#correlate) when uncertainties are not needed. Reserve real work space with [u_work_len](#u_work_len).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### fftconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The values match the corresponding value-only call bit for bit. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) adds contributions from uncertain signal values, uncertain kernel values, and their products before taking square roots. This uses the same transform method for the variance sums. Only real samples and independent errors are supported, and floating-point rounding still applies.

**How it fits:** Use [fftconvolve](#fftconvolve) when uncertainties are not needed. Reserve real work space with [u_work_len](#u_work_len).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### fftcorrelate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The values match the corresponding value-only call bit for bit. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) adds contributions from uncertain signal values, uncertain kernel values, and their products before taking square roots. This uses the same transform method for the variance sums. Only real samples and independent errors are supported, and floating-point rounding still applies.

**How it fits:** Use [fftcorrelate](#fftcorrelate) when uncertainties are not needed. Reserve real work space with [u_work_len](#u_work_len).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### oaconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The values match the corresponding value-only call bit for bit. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) adds contributions from uncertain signal values, uncertain kernel values, and their products before taking square roots. This uses the same transform method for the variance sums. Only real samples and independent errors are supported, and floating-point rounding still applies.

**How it fits:** Use [oaconvolve](#oaconvolve) when uncertainties are not needed. Reserve real work space with [u_work_len](#u_work_len).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### oacorrelate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The values match the corresponding value-only call bit for bit. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) adds contributions from uncertain signal values, uncertain kernel values, and their products before taking square roots. This uses the same transform method for the variance sums. Only real samples and independent errors are supported, and floating-point rounding still applies.

**How it fits:** Use [oacorrelate](#oacorrelate) when uncertainties are not needed. Reserve real work space with [u_work_len](#u_work_len).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### circular_convolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The values match the corresponding value-only call bit for bit. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) adds contributions from uncertain signal values, uncertain kernel values, and their products before taking square roots. This uses the same direct method for the variance sums. Only real samples and independent errors are supported, and floating-point rounding still applies.

**How it fits:** Use [circular_convolve](#circular_convolve) when uncertainties are not needed. Reserve the work count stated below for the circular form.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### circular_correlate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The values match the corresponding value-only call bit for bit. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) adds contributions from uncertain signal values, uncertain kernel values, and their products before taking square roots. This uses the same direct method for the variance sums. Only real samples and independent errors are supported, and floating-point rounding still applies.

**How it fits:** Use [circular_correlate](#circular_correlate) when uncertainties are not needed. Reserve the work count stated below for the circular form.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### u_work_len

**In plain words:** Gives the size of the work space that the `_u` functions need.

**More detail:** The count reserves four squared-input arrays and one temporary output. They support [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) through a linear filter or correlation. The output mode sets the temporary output length. This helper applies the output-length rules but does not check overflow in its final workspace sum.

**How it fits:** Use this before [convolve_u](#convolve_u) or [correlate_u](#correlate_u). Circular forms use the separate work count stated in their inputs.

**Inputs:**

- `nx`, `nk`: signal and kernel lengths.
- `mode`: `Full`, `Same`, or `Valid`.

**Result:** Returns `2 nx + 2 nk + nout` work samples.

**It fails when:** The mode rules of `output_len` fail.

**Method:** It adds the lengths of the four squared inputs and the output.

### wiener_deconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The values match the corresponding recovery call bit for bit. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) circularly filters squared observation uncertainties with the squared recovery response. This gives standard uncertainties for real observations with independent errors and a fixed kernel and strength. It omits regularization bias and uncertainty in the kernel or strength.

**How it fits:** Use [wiener_deconvolve](#wiener_deconvolve) for the value-only estimate. [wiener_scratch_len](#wiener_scratch_len) sizes the complex scratch in addition to the real work buffer.

**Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** With a fixed filter the output is linear in the signal: the variance is the circular convolution of the squared `std_dev` with the squared filter response. The kernel and the regularisation have no uncertainty here, and the bias of the regularisation is not in the number.

### wiener_deconvolve_nsr_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The values match the corresponding recovery call bit for bit. [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) circularly filters squared observation uncertainties with the squared recovery response. This gives standard uncertainties for real observations with independent errors and a fixed kernel and strength. It omits regularization bias and uncertainty in the kernel or strength.

**How it fits:** Use [wiener_deconvolve_nsr](#wiener_deconvolve_nsr) for the value-only estimate. [wiener_scratch_len](#wiener_scratch_len) sizes the complex scratch in addition to the real work buffer.

**Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** With a fixed filter the output is linear in the signal: the variance is the circular convolution of the squared `std_dev` with the squared filter response. The kernel and the regularisation have no uncertainty here, and the bias of the regularisation is not in the number.

### tikhonov_gcv_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**More detail:** The result pairs the GCV score with an approximate standard uncertainty. First-order [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the score derivative with respect to each observation. The score is quadratic, so this derivative rule is an approximation rather than an exact variance. The kernel and smoothing strength are treated as fixed, and only real independent observation errors are supported.

**How it fits:** Use [tikhonov_gcv](#tikhonov_gcv) for a score alone. [wiener_deconvolve_u](#wiener_deconvolve_u) instead returns recovered samples and their uncertainties.

**Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** The score is not linear: it uses the first derivative, so the number is approximate.

## Change the sampling rate

These functions use real samples (`f32`, `f64`) and allocate nothing. Use `resample_poly_kaiser` for a long signal and a ratio of two integers, `upfirdn` when you have your own filter and want the full result, and `resample_fourier` for a periodic signal. The edge region of the polyphase functions is `ceil(D / down)` samples at each end, `D` being the filter delay.

### upfirdn_len

**In plain words:** Tells you how many samples `upfirdn` writes.

**More detail:** The count is `ceil(((nx - 1) up + nh) / down)`. It is the length of the full convolution of the zero-stuffed signal, kept one in `down`. See [upsampling](https://en.wikipedia.org/wiki/Upsampling) for the idea.

**How it fits:** Call it before [upfirdn](#upfirdn). [resample_poly_len](#resample_poly_len) gives the length when the filter delay is removed.

**Inputs:**

- `nx`, `nh`: lengths of the signal and of the filter, at least 1.
- `up`, `down`: integer factors, at least 1.

**Result:** Returns the number of output samples.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`.

**Method:** Integer arithmetic with overflow checks.

**Example:** `upfirdn_len(4, 3, 2, 3)` is `3`. The `upfirdn_equals_the_long_way` test checks lengths against the generator.

### upfirdn

**In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

**More detail:** The result is the full convolution of the zero-stuffed signal with the filter, taken at positions `0, down, 2 down, ...`. The filter delay stays in the output. It is the plain form of [sample-rate conversion](https://en.wikipedia.org/wiki/Sample-rate_conversion). Use it when you need the transient too; use `resample_poly` when sample 0 must stay at time 0.

**How it fits:** Size `out` with [upfirdn_len](#upfirdn_len). [resample_poly](#resample_poly) removes the delay.

**Inputs:**

- `x`: signal, not empty (any unit).
- `h`: filter taps, not empty.
- `up`, `down`: integers, at least 1.
- `out`: at least `upfirdn_len(..)` elements.

**Result:** Writes `y[n] = sum_i x[i] h[n down - i up]` and returns the length. Valid for `f32` and `f64`; no allocation.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`.

**Method:** Each output is one ordered sum over the taps that overlap a sample of `x`, so zeros are never multiplied. Tests equal the zeros, full convolution and selection of exact arithmetic bit for bit.

**Example:** `upfirdn(&[1.0, 2.0], &[1.0, 1.0], 2, 1, &mut out)` writes `[1, 1, 2, 2]`. The `upfirdn` doc example checks it.

### upfirdn_u

**In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

**More detail:** The map is linear, so for independent errors the variance of an output is the exact sum `sum (h s_i)^2`. See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). The filter has no uncertainty. Zero `std_dev` gives zero.

**How it fits:** The values are those of [upfirdn](#upfirdn). [resample_poly_u](#resample_poly_u) is the polyphase form.

**Inputs:**

- `x`, `h`, `up`, `down`, `out`: as for the function without `_u`.
- `std_dev`: standard uncertainty of each sample of `x`, in the unit of `x`: one value or one for each sample, finite and not negative.
- `out_std`: output slice, at least the result length.

**Result:** Returns the output length; `out_std[n]` is the standard uncertainty of `out[n]`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `std_dev` has a wrong length or a value that is negative or not finite (`std_dev`); `out_std` is too short.

**Method:** Exact first-order rule for a linear map; zero `std_dev` gives zero.

**Example:** `upfirdn_u(&[1.0, 2.0], &[1.0, 1.0], 2, 1, &[0.5], ..)` gives `0.5` for every output.

### resample_poly_len

**In plain words:** Tells you how many samples the polyphase resampler writes.

**More detail:** The count is `ceil(nx up / down)`. It does not depend on the filter. See [sample-rate conversion](https://en.wikipedia.org/wiki/Sample-rate_conversion).

**How it fits:** Call it before [resample_poly](#resample_poly) or [resample_poly_kaiser](#resample_poly_kaiser). [upfirdn_len](#upfirdn_len) is the length with the delay kept.

**Inputs:**

- `nx`: signal length, at least 1.
- `up`, `down`: integers, at least 1.

**Result:** Returns the number of output samples.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`.

**Method:** Integer arithmetic with overflow checks.

**Example:** `resample_poly_len(10, 3, 2)` is `15`. The doc example checks it.

### kaiser_filter_len

**In plain words:** Tells you how many taps the designed low-pass filter has.

**More detail:** The ratio is first divided by its greatest common divisor, `m` is the larger of the two, and the length is `2 half_width m + 1`. The odd length gives a whole-sample delay. See the [Kaiser window](https://en.wikipedia.org/wiki/Kaiser_window).

**How it fits:** Call it before [kaiser_lowpass](#kaiser_lowpass) or [resample_poly_kaiser](#resample_poly_kaiser).

**Inputs:**

- `up`, `down`: integers, at least 1.
- `half_width`: filter half width in samples of the slower rate, at least 1.

**Result:** Returns `2 half_width m + 1`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `half_width` is 0.

**Method:** Integer arithmetic with overflow checks.

**Example:** `kaiser_filter_len(4, 6, 5)` is `31`. The doc example checks it.

### kaiser_lowpass

**In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

**More detail:** It is a windowed sinc with cut-off `1 / (2 m)` of the up-sampled rate and a [Kaiser window](https://en.wikipedia.org/wiki/Kaiser_window) of shape `beta`; the Bessel function is summed from its power series, so no fitted constant is used. A larger `beta` gives more stop-band attenuation and a wider transition. The filter is symmetric and has the pass-band gain `up`.

**How it fits:** Size `h` with [kaiser_filter_len](#kaiser_filter_len). [resample_poly](#resample_poly) takes the result.

**Inputs:**

- `up`, `down`, `half_width`: as for `kaiser_filter_len`.
- `beta`: window shape, finite, `0` to `100` (no unit).
- `h`: at least `kaiser_filter_len(..)` elements.

**Result:** Writes the taps and returns the length. The centre tap is at `(L - 1) / 2`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `beta` is NaN, negative or above 100 (`beta`); `h` is too short.

**Method:** `h[j] = (up / m) sinc((j - D) / m) I0(beta sqrt(1 - ((j - D) / D)^2)) / I0(beta)`. Taps at nonzero multiples of `m` from the centre are exactly 0. Tests compare with mpmath within 1e-14. A filter design has no `_u` form.

**Example:** `kaiser_lowpass(1, 1, 2, 5.0, &mut h)` writes a unit impulse `[0, 0, 1, 0, 0]`.

### resample_poly

**In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

**More detail:** The ratio is divided by its greatest common divisor, the signal is zero-stuffed, filtered, and the filter delay `(nh - 1) / 2` is removed. The ends see the zero padding: the first and last `ceil(D / down)` samples are the edge region. Use it for a long signal that does not repeat; see [sample-rate conversion](https://en.wikipedia.org/wiki/Sample-rate_conversion).

**How it fits:** [resample_poly_kaiser](#resample_poly_kaiser) designs the filter for you. [upfirdn](#upfirdn) keeps the delay.

**Inputs:**

- `x`: signal, not empty.
- `up`, `down`: integers, at least 1.
- `h`: odd number of taps, pass-band gain `up`, for the reduced ratio.
- `out`: at least `resample_poly_len(..)` elements.

**Result:** Writes `y[n] = sum_i x[i] h[n down + D - i up]` and returns `ceil(nx up / down)`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `h` is empty or has an even length.

**Method:** One ordered sum per output over the taps that overlap `x`. A sine well below both Nyquist limits keeps amplitude and phase inside the edge region (tested within 1e-3 with `beta = 8`, `half_width = 10`).

**Example:** `resample_poly(&[1.0, 2.0, 3.0], 2, 2, &[1.0], &mut out)` copies the signal. The doc example checks it.

### resample_poly_u

**In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

**More detail:** The map is linear, so the variance is the exact sum of squares, as in [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). The filter has no uncertainty.

**How it fits:** The values are those of [resample_poly](#resample_poly). [resample_fourier_u](#resample_fourier_u) is the Fourier form.

**Inputs:**

- `x`, `up`, `down`, `h`, `out`: as for the function without `_u`.
- `std_dev`: standard uncertainty of each sample of `x`, in the unit of `x`: one value or one for each sample, finite and not negative.
- `out_std`: output slice, at least the result length.

**Result:** Returns the output length with `out_std`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `std_dev` is not valid (`std_dev`); `out_std` is too short.

**Method:** Exact first-order rule for a linear map.

**Example:** `resample_poly_u(&[1.0, 2.0, 3.0], 1, 1, &[1.0], &[0.25], ..)` gives `0.25` for every output.

### resample_poly_kaiser

**In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

**More detail:** It designs the filter with [kaiser_lowpass](#kaiser_lowpass) in the caller's work slice and then resamples. Choose `half_width` for the sharpness of the transition and `beta` for the stop-band attenuation. See [sample-rate conversion](https://en.wikipedia.org/wiki/Sample-rate_conversion).

**How it fits:** [resample_poly](#resample_poly) takes a filter you give. [resample_fourier](#resample_fourier) suits periodic signals.

**Inputs:**

- `x`, `up`, `down`, `out`: as for `resample_poly`.
- `half_width`, `beta`: filter design.
- `filter`: work memory, at least `kaiser_filter_len(..)` elements.

**Result:** Returns `ceil(nx up / down)`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `half_width` is 0 or `beta` is outside `0..=100`.

**Method:** Design, then polyphase filtering; tests agree with mpmath within 1e-13 of `sum |x| sum |h|`.

**Example:** A signal of zeros gives zeros; see the doc example of `resample_poly_kaiser`.

### resample_fourier

**In plain words:** Resamples a periodic signal to a new length.

**More detail:** The bins of the [Fourier series](https://en.wikipedia.org/wiki/Fourier_series) below the Nyquist limit of the shorter length are kept, and the trigonometric polynomial is evaluated at `t n / m`. Amplitudes are kept and sample 0 does not move. Use it when the signal repeats; a jump at the ends rings everywhere.

**How it fits:** [resample_poly_kaiser](#resample_poly_kaiser) suits signals that do not repeat. [resample_fourier_u](#resample_fourier_u) adds uncertainties.

**Inputs:**

- `x`: one period, not empty.
- `out`: the new period, not empty; its length is the new length.

**Result:** Returns `out.len()`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`.

**Method:** Sums in `f64` with an exact integer reduction of the angles; cost `n m` operations, any length, no work memory. For an even `n` and `m > n` the Nyquist bin is split in two; for an even `m < n` the bins at `m / 2` are added, so up and back gives the input.

**Example:** `resample_fourier(&[2.0, 2.0, 2.0], &mut out)` with a 5-element `out` gives `2.0` everywhere (to 1e-14).

### resample_fourier_u

**In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

**More detail:** The map is linear, so the variance is the exact sum `sum (K s_j / n)^2`; see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). The errors of two samples are independent.

**How it fits:** The values are those of [resample_fourier](#resample_fourier).

**Inputs:**

- `x`, `out`: as for the function without `_u`.
- `std_dev`: standard uncertainty of each sample of `x`, in the unit of `x`: one value or one for each sample, finite and not negative.
- `out_std`: output slice, at least the result length.

**Result:** Returns `out.len()` with `out_std`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `std_dev` is not valid (`std_dev`); `out_std` is too short.

**Method:** Exact first-order rule for a linear map.

**Example:** With `std_dev = [0.0]` every `out_std` is `0.0` (doc example).

## Smooth a signal

These functions are in `ricemath_conv::smoothing`, use real samples (`f32`, `f64`) and allocate nothing. Start with the plain call, `savgol_filter` to keep peaks or `gaussian_filter_1d` for a plain blur, and add options after it: the edge mode `Edge` (`Reflect`, `Nearest`, `Constant` with `cval`, `Periodic`, and for Savitzky-Golay also `Polynomial`), the derivative order, and the `_u` forms. The work memory comes from the caller; each length helper gives its size.

### savgol_coeffs_work_len

**In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

**More detail:** The count is `window + 6 (degree + 1)`. It holds the weights and the tables of the orthogonal polynomials of the [Savitzky-Golay filter](https://en.wikipedia.org/wiki/Savitzky%E2%80%93Golay_filter).

**How it fits:** Call it before [savgol_coeffs](#savgol_coeffs). [savgol_filter_work_len](#savgol_filter_work_len) gives the size for the filter.

**Inputs:**

- `window`: odd, at least 1.
- `degree`: less than `window`.

**Result:** Returns the number of `f64` values.

**It fails when:** `window` is even or 0, or `degree` is not less than `window` (the error names it). A length that does not fit in `usize` gives `NoValue`.

**Method:** Integer arithmetic with overflow checks.

**Example:** `savgol_coeffs_work_len(5, 2)` is `23`. The doc example checks it.

### savgol_filter_work_len

**In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

**More detail:** The count is `2 window + 6 (degree + 1)`: the centre weights, the weights of an end sample and the tables. See the [Savitzky-Golay filter](https://en.wikipedia.org/wiki/Savitzky%E2%80%93Golay_filter).

**How it fits:** Call it before [savgol_filter](#savgol_filter) or [savgol_filter_u](#savgol_filter_u).

**Inputs:**

- `window`: odd, at least 1.
- `degree`: less than `window`.

**Result:** Returns the number of `f64` values.

**It fails when:** `window` is even or 0, or `degree` is not less than `window` (the error names it). A length that does not fit in `usize` gives `NoValue`.

**Method:** Integer arithmetic with overflow checks.

**Example:** `savgol_filter_work_len(5, 2)` is `28`. The doc example checks it.

### savgol_coeffs

**In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

**More detail:** The weights come from the least-squares polynomial through the window, written with discrete orthogonal polynomials; see the [Savitzky-Golay filter](https://en.wikipedia.org/wiki/Savitzky%E2%80%93Golay_filter). Exact rational weights agree within 1e-13. Output `n` is `sum_t coeffs[t] x[n + t - window / 2]`.

**How it fits:** [savgol_filter](#savgol_filter) applies the weights with edge handling. [savgol_coeffs_work_len](#savgol_coeffs_work_len) sizes `work`.

**Inputs:**

- `window`: odd, at least 1 (samples).
- `degree`: polynomial degree, less than `window`.
- `deriv`: derivative order, at most `degree`.
- `delta`: distance between samples, finite and positive; the weights then give the derivative per unit.
- `coeffs`: output, at least `window` long.
- `work`: at least `savgol_coeffs_work_len(window, degree)` values.

**Result:** Returns `window`.

**It fails when:** An argument is not valid: the error names it (`window`, `degree`, `deriv`, `delta`, `coeffs`, `work`).

**Method:** Orthogonal polynomials by a three-term recurrence; no matrix is solved.

**Example:** Window 5, degree 2, `deriv` 0 gives a centre weight of `17/35` (doc example).

### savgol_filter

**In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

**More detail:** Each output is the value (or derivative) of the least-squares polynomial through the window; see the [Savitzky-Golay filter](https://en.wikipedia.org/wiki/Savitzky%E2%80%93Golay_filter). A polynomial of the fit degree comes back unchanged, and its derivative is exact up to rounding. With `Edge::Polynomial` the ends use the polynomial fitted to the first or last window.

**How it fits:** [gaussian_filter_1d](#gaussian_filter_1d) smooths without a peak model. [savgol_filter_u](#savgol_filter_u) adds the uncertainty. [savgol_filter_work_len](#savgol_filter_work_len) sizes `work`.

**Inputs:**

- `x`: samples, not empty.
- `spec`: `SavgolSpec { window, degree, deriv, delta }` (see `savgol_coeffs`).
- `edge`: `Reflect`, `Nearest`, `Constant`, `Periodic` or `Polynomial` (needs `x.len() >= window`).
- `cval`: the value for `Constant`.
- `out`: at least `x.len()` long.
- `work`: at least `savgol_filter_work_len(window, degree)` `f64` values.

**Result:** Returns `x.len()`. The unit is the unit of `x` per unit of the axis to the power `deriv`.

**It fails when:** An argument is not valid: the error names it (`window`, `degree`, `deriv`, `delta`, `x`, `out`, `work`).

**Method:** Weights as in `savgol_coeffs`, summed in `f64`; the ends with `Polynomial` use weights for the offset of each end sample.

**Example:** A straight line `1, 2, ..., 7` with `deriv` 1 gives `1.0` everywhere (doc example).

### savgol_filter_u

**In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

**More detail:** The filter is linear, so the variance is exact for independent errors; see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A sample that an edge mode uses twice counts with the sum of its weights.

**How it fits:** The values are those of [savgol_filter](#savgol_filter).

**Inputs:**

- `x`, `spec`, `edge`, `cval`, `out`, `work`: as for the function without `_u`.
- `std_dev`: standard uncertainty of each sample, in the unit of `x`: one value or one for each sample, finite and not negative.
- `out_std`: output, at least `x.len()` long.

**Result:** Returns `x.len()` with `out_std`.

**It fails when:** An input of the plain function is not valid, or `std_dev` or `out_std` is not valid (the error names it).

**Method:** Exact first-order rule for a linear map; `cval` has no error.

**Example:** For `std_dev = [0.1]` every `out_std` is below `0.1` with a degree 2 smoothing window (doc example).

### gaussian_kernel_len

**In plain words:** Tells you how many taps a Gaussian kernel has.

**More detail:** The radius is `ceil(truncate sigma)` samples and the length is `2 radius + 1`. See the [Gaussian filter](https://en.wikipedia.org/wiki/Gaussian_filter).

**How it fits:** Call it before [gaussian_kernel](#gaussian_kernel) or [gaussian_filter_1d](#gaussian_filter_1d). For 2-D and 3-D use the largest value of the axes.

**Inputs:**

- `sigma`: standard deviation in samples, finite and positive.
- `truncate`: radius in standard deviations, finite and positive.

**Result:** Returns the number of taps.

**It fails when:** `sigma` or `truncate` is not valid (the error names it). A length above 10 million gives `NoValue`.

**Method:** One rounding up and integer arithmetic.

**Example:** `gaussian_kernel_len(2.0, 4.0)` is `17`. The doc example checks it.

### gaussian_kernel

**In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

**More detail:** The taps are the [Gaussian function](https://en.wikipedia.org/wiki/Gaussian_function) or its derivative at the whole offsets, divided by the sum of the plain Gaussian. The order 0 taps add up to 1; the sums of orders 1 and 2 are near 0 and not corrected. The output is `y[n] = sum_t kernel[t] x[n - i]` with `i = t - radius`.

**How it fits:** [gaussian_filter_1d](#gaussian_filter_1d) applies the kernel with edge handling.

**Inputs:**

- `sigma`: standard deviation in samples; `truncate`: radius in standard deviations.
- `order`: 0, 1 or 2.
- `kernel`: at least `gaussian_kernel_len(sigma, truncate)` long.

**Result:** Returns the number of taps.

**It fails when:** An argument is not valid: the error names it (`sigma`, `truncate`, `order`, `kernel`).

**Method:** `exp` through `libm`, sums in `f64`; tests agree with mpmath within 1e-14.

**Example:** `gaussian_kernel(1.0, 0, 1.5, &mut k)` fills 5 taps that add up to 1 (doc example).

### gaussian_filter_1d

**In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

**More detail:** The output is the sum of the kernel taps times the signal, with the signal extended by the edge mode; see the [Gaussian filter](https://en.wikipedia.org/wiki/Gaussian_filter). It does not ring and does not move peaks. A ramp inside the signal gives a slope near 1 for order 1 (the error is the truncation of the kernel).

**How it fits:** [savgol_filter](#savgol_filter) keeps peak height better. [gaussian_filter_2d](#gaussian_filter_2d) and [gaussian_filter_3d](#gaussian_filter_3d) do images and volumes. [gaussian_filter_1d_u](#gaussian_filter_1d_u) adds uncertainty.

**Inputs:**

- `x`: samples, not empty.
- `sigma`, `order`, `truncate`: as for `gaussian_kernel`.
- `edge`, `cval`: `Reflect`, `Nearest`, `Constant` (with `cval`) or `Periodic`; `Polynomial` is not allowed.
- `kernel`: work memory, at least `gaussian_kernel_len(sigma, truncate)` long.
- `out`: at least `x.len()` long.

**Result:** Returns `x.len()`.

**It fails when:** An argument is not valid: the error names it (`x`, `sigma`, `order`, `truncate`, `edge`, `kernel`, `out`).

**Method:** Direct sum in the type of the samples; tests agree with mpmath within 1e-13.

**Example:** A single peak of area 4 keeps an area near 4 after blurring (doc example).

### gaussian_filter_1d_u

**In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

**More detail:** The filter is linear, so the variance is exact for independent errors; see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A sample that an edge mode uses twice counts with the sum of its weights.

**How it fits:** The values are those of [gaussian_filter_1d](#gaussian_filter_1d). The 2-D and 3-D filters have no `_u` form: see `docs/expansion/smoothing-filters-rs.md`.

**Inputs:**

- `x`, `edge`, `cval`, `kernel`, `out`: as for the function without `_u`.
- `spec`: `GaussianSpec { sigma: [s], order: [o], truncate }`.
- `std_dev`: standard uncertainty of each sample, in the unit of `x`: one value or one for each sample, finite and not negative.
- `out_std`: output, at least `x.len()` long.

**Result:** Returns `x.len()` with `out_std`.

**It fails when:** An input of the plain function is not valid, or `std_dev` or `out_std` is not valid (the error names it).

**Method:** Exact first-order rule for a linear map; `cval` has no error.

**Example:** For `std_dev = [0.1]` every `out_std` is below `0.1` (doc example).

### gaussian_filter_2d

**In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

**More detail:** The filter runs along the columns and then along the rows. This equals the direct sum with the product of the two kernels; see [Gaussian blur](https://en.wikipedia.org/wiki/Gaussian_blur). Each axis has its own `sigma` and `order`.

**How it fits:** [gaussian_filter_1d](#gaussian_filter_1d) does one axis; [gaussian_filter_3d](#gaussian_filter_3d) does a volume.

**Inputs:**

- `x`: row-major image, at least `rows cols` samples; `shape`: `[rows, cols]`, each at least 1.
- `spec`: `GaussianSpec { sigma: [s0, s1], order: [o0, o1], truncate }`.
- `edge`, `cval`: as for `gaussian_filter_1d`; with `Constant` use `cval = 0` when the result must equal the direct 2-D sum.
- `kernel`: at least the larger `gaussian_kernel_len` of the axes.
- `work`, `out`: at least `rows cols` long.

**Result:** Returns `rows cols`.

**It fails when:** An argument is not valid: the error names it (`shape`, `x`, `sigma`, `order`, `truncate`, `edge`, `kernel`, `work`, `out`).

**Method:** One pass along each axis; tests agree with the direct 2-D sum and with mpmath.

**Example:** An image of ones stays ones with `Edge::Nearest` (doc example).

### gaussian_filter_3d

**In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

**More detail:** The filter runs along the last axis, then the middle one, then the first. This equals the direct sum with the product of the three kernels; see [Gaussian blur](https://en.wikipedia.org/wiki/Gaussian_blur). Each axis has its own `sigma` and `order`.

**How it fits:** [gaussian_filter_2d](#gaussian_filter_2d) does an image.

**Inputs:**

- `x`: row-major volume, element `(p, r, c)` at `(p rows + r) cols + c`; `shape`: `[planes, rows, cols]`, each at least 1.
- `spec`: `GaussianSpec { sigma: [s0, s1, s2], order: [o0, o1, o2], truncate }`.
- `edge`, `cval`, `kernel`: as for `gaussian_filter_2d`.
- `work`, `out`: at least `planes rows cols` long.

**Result:** Returns `planes rows cols`.

**It fails when:** An argument is not valid: the error names it (`shape`, `x`, `sigma`, `order`, `truncate`, `edge`, `kernel`, `work`, `out`).

**Method:** One pass along each axis; tests agree with the direct 3-D sum and with mpmath.

**Example:** A volume of twos stays twos with `Edge::Reflect` (doc example).

## Remove a baseline

These functions are in `ricemath_conv::baseline`, use real samples (`f32`, `f64`) and allocate nothing. Each gives the baseline and the corrected curve (`corrected = y - baseline`). You give every tuning value. **A baseline choice changes the peak area:** report the method and its values with the area, and compare areas only when the baseline was the same. Start with the plain call, `baseline_two_ranges` or `baseline_blank`, and add options after it.

### baseline_two_ranges

**In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

**More detail:** The line is the least-squares line through the points of both ranges; see [linear least squares](https://en.wikipedia.org/wiki/Linear_least_squares). A curve that is a straight line is corrected to zero, up to rounding.

**How it fits:** [baseline_polynomial](#baseline_polynomial) bends the baseline. [baseline_blank](#baseline_blank) uses a measured curve.

**Inputs:**

- `x`, `y`: axis and curve, same length, not empty, finite.
- `left`, `right`: `[low, high]` ranges of `x`, ends included, `low <= high`. Together they need at least 2 points with two different `x`.
- `baseline`, `corrected`: outputs, at least `x.len()` long.

**Result:** Returns `x.len()`. The unit of both outputs is the unit of `y`.

**It fails when:** An argument is not valid: the error names it (`x`, `y`, `left`, `right`, `baseline`, `corrected`).

**Method:** Normal equations of a line, `s = Sxy / Sxx`.

**Example:** `y = 1 + x` with a peak at `x = 2` and ranges `[0, 1]` and `[3, 5]` gives `corrected[2] = 6` (doc example).

### baseline_polynomial

**In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

**More detail:** The fit uses the Chebyshev basis of a [polynomial](https://en.wikipedia.org/wiki/Chebyshev_polynomials). After each fit the curve is clipped to the fit, so peaks pull less; the fit and the clip repeat `clips` times. A polynomial background of the same degree with no peak is returned up to rounding.

**How it fits:** [baseline_asls](#baseline_asls) suits a curved background of unknown shape.

**Inputs:**

- `x`, `y`: axis and curve, same length, not empty, finite.
- `degree`: 0 to 8 and less than `x.len()`.
- `clips`: number of clip rounds, 0 for a plain fit.
- `baseline`, `corrected`: outputs, at least `x.len()` long.

**Result:** Returns `x.len()`. The unit of both outputs is the unit of `y`.

**It fails when:** An argument is not valid (`x`, `y`, `degree`, `baseline`, `corrected`), or the fit has no value (`NoValue`).

**Method:** Normal equations in `f64`, solved in place.

**Example:** `y = 1 + 2 x + 0.5 x^2` with `degree = 2` and `clips = 3` gives a corrected curve of zero (tested).

### baseline_asls_work_len

**In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

**More detail:** The count is `6 n`. It holds the five-diagonal matrix, the weights and the solution; see [band matrix](https://en.wikipedia.org/wiki/Band_matrix).

**How it fits:** Call it before [baseline_asls](#baseline_asls).

**Inputs:**

- `n`: number of points.

**Result:** Returns the number of `f64` values.

**It fails when:** `6 n` does not fit in `usize` (`NoValue`).

**Method:** Integer arithmetic with an overflow check.

**Example:** `baseline_asls_work_len(10)` is `60` (doc example).

### baseline_asls

**In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

**More detail:** Minimizes the weighted squared distance to the curve plus `lambda` times the squared second differences of the baseline. Points above the baseline get the weight `p`, the others `1 - p`; the solve repeats until the baseline stops changing. See [Whittaker smoother](https://en.wikipedia.org/wiki/Whittaker%E2%80%93Henderson_smoothing).

**How it fits:** [baseline_polynomial](#baseline_polynomial) has a fixed shape. [baseline_asls_work_len](#baseline_asls_work_len) sizes `work`.

**Inputs:**

- `y`: curve, at least 3 points, finite.
- `lambda`: smoothness, positive; larger gives a straighter baseline.
- `p`: asymmetry, between 0 and 1 (not included); small values let peaks pull the baseline less.
- `max_iter`: most solves, at least 1.
- `tol`: stop when the largest change of the baseline is at most `tol` times the largest `|y|`; not negative.
- `baseline`, `corrected`: outputs, at least `y.len()` long.
- `work`: at least `baseline_asls_work_len(y.len())` `f64` values.

**Result:** Returns the number of solves done. The unit of both outputs is the unit of `y`.

**It fails when:** An argument is not valid (`y`, `lambda`, `p`, `max_iter`, `tol`, `baseline`, `corrected`, `work`). If the loop does not converge in `max_iter` solves, or the matrix is not positive definite, the call gives `NoValue`; after a missing convergence the last iterate is still in the outputs.

**Method:** `L D L^T` factorization of the symmetric five-diagonal matrix in `work`; tests agree with a dense mpmath solve.

**Example:** A straight line `2 + 0.1 i` with `lambda = 1e3` and `p = 0.01` gives a corrected curve of zero (doc example).

### baseline_blank

**In plain words:** Subtracts a curve measured without the sample, times a scale factor.

**More detail:** The baseline is `scale * blank`. See [background subtraction](https://en.wikipedia.org/wiki/Background_subtraction).

**How it fits:** [baseline_blank_u](#baseline_blank_u) adds the uncertainty.

**Inputs:**

- `y`, `blank`: curves of the same length, not empty, finite, same unit.
- `scale`: finite, no unit (for example the ratio of the measuring times).
- `baseline`, `corrected`: outputs, at least `y.len()` long.

**Result:** Returns `y.len()`.

**It fails when:** An argument is not valid (`y`, `blank`, `scale`, `baseline`, `corrected`).

**Method:** One multiplication and one subtraction for each point.

**Example:** `y = [5, 7, 6]`, `blank = [1, 2, 1]`, `scale = 2` gives `[3, 3, 4]` (doc example).

### baseline_blank_u

**In plain words:** Does the same as `baseline_blank` and also gives the uncertainty of each corrected value.

**More detail:** For independent errors `out_std = sqrt(std_y^2 + scale^2 std_blank^2)`. The map is linear, so the first-order rule is exact; see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** The values are those of [baseline_blank](#baseline_blank).

**Inputs:**

- `y`, `blank`, `scale`, `baseline`, `corrected`: as for the function without `_u`.
- `std_y`, `std_blank`: standard uncertainties in the unit of `y`: one value or one for each sample, finite and not negative.
- `out_std`: output, at least `y.len()` long.

**Result:** Returns `y.len()` with `out_std`.

**It fails when:** An input of the plain function is not valid, or `std_y`, `std_blank` or `out_std` is not valid (the error names it).

**Method:** Exact first-order rule; `scale` has no error.

**Example:** `std_y = 0`, `std_blank = 1`, `scale = 3` gives `out_std = 3` everywhere (doc example).

## Find peaks and measure them

These functions are in `ricemath_conv::peaks`, use real samples (`f32`, `f64`) and allocate nothing. The curve `y` is given at the strictly increasing axis `x` (even or uneven steps); between samples it is the straight line through the neighbours. A peak is a sample (or a flat top, taken as one peak) with a lower sample on each side; the first and the last sample are never peaks. `find_peaks` writes `Peak` values: `index`, `position` (parabola through three samples), `height`, `fit_height`, `prominence`, `left_base`, `right_base`, `width` at the chosen fraction of the prominence, `left_x` and `right_x`. `PeakLimits` holds the smallest height, prominence, width and distance; `PeakLimits::default()` sets no limit and the half height. Start with `find_peaks` and `peak_area`, and add options after them. Remove the background first with the functions of the baseline section: the baseline you choose changes the area.

### find_peaks_work_len

**In plain words:** Tells you how many `usize` work values `find_peaks` needs.

**More detail:** The count is `2 n`: one place for each candidate and one for its state. A curve of `n` samples has at most `n / 2` peaks, so the space is enough; see [peak detection](https://en.wikipedia.org/wiki/Peak_detection).

**How it fits:** Call it before [find_peaks](#find_peaks).

**Inputs:**

- `n`: number of samples.

**Result:** Returns `2 n`.

**It fails when:** `2 n` does not fit in `usize` (`NoValue`).

**Method:** Integer arithmetic with an overflow check.

**Example:** `find_peaks_work_len(10)` is `20` (doc example).

### find_peaks

**In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

**More detail:** The prominence is the height above the higher of the two lowest values reached before a higher sample; see [topographic prominence](https://en.wikipedia.org/wiki/Topographic_prominence). The width is measured at the level `height - fraction * prominence`, found by linear interpolation; the fraction `0.5` gives the full width at half height of a peak on a flat baseline. The position is the vertex of the parabola through three samples. A peak that is below a limit is dropped; of two peaks nearer than the smallest distance the lower is dropped.

**How it fits:** [peak_area](#peak_area) measures the area between `left_x` and `right_x` or between the bases. [peak_resolution](#peak_resolution) and [peak_snr](#peak_snr) take the found peaks.

**Inputs:**

- `x`, `y`: axis (strictly increasing) and curve, same length, not empty, finite. A curve with NaN is an error.
- `limits`: smallest height (any finite value), smallest prominence, distance and width (finite, not negative), and the width fraction in `(0, 1]`.
- `peaks`: output, at least as long as the number of peaks found.
- `work`: at least `find_peaks_work_len(x.len())` values.

**Result:** Returns the number of peaks, written in the order of the index. A flat curve gives 0. The `x` unit is the unit of the axis and the `y` unit the unit of the curve.

**It fails when:** An argument is not valid: the error names it (`x`, `y`, `min_height`, `min_prominence`, `min_distance`, `min_width`, `width_fraction`, `work`, `peaks`). Nothing is written then.

**Method:** Local maxima, then the prominence search on each side (time `O(n m)` for `m` peaks), then the filters.

**Example:** The curve `0, 1, 3, 1, 0` on `x = 0..4` gives one peak at index 2 with height 3, prominence 3 and width 1.5 (doc example).

### peak_area

**In plain words:** Gives the area under the curve between two axis values.

**More detail:** The trapezoid rule on the straight-line curve between samples; the curve is cut at `lo` and `hi` by interpolation, so they need not be samples. The unit is the unit of `y` times the unit of `x`; see [trapezoidal rule](https://en.wikipedia.org/wiki/Trapezoidal_rule).

**How it fits:** [peak_area_baseline](#peak_area_baseline) removes a straight baseline under the peak. [peak_area_u](#peak_area_u) adds the uncertainty.

**Inputs:**

- `x`, `y`: axis and curve as for `find_peaks`.
- `lo`, `hi`: limits, finite, `x[0] <= lo < hi <= last x`.

**Result:** Returns the area.

**It fails when:** An argument is not valid (`x`, `y`, `lo`, `hi`).

**Method:** Sum over the segments of `(t - s) (y(s) + y(t)) / 2`.

**Example:** The curve `0, 2, 0` on `x = 0, 1, 2` has the area 2 (doc example).

### peak_area_baseline

**In plain words:** Gives the area of a peak above the straight line between its two limits.

**More detail:** The line goes through the curve values at `lo` and `hi`; its area `(hi - lo) (y(lo) + y(hi)) / 2` is subtracted. Without this line a sloping background adds to the area. See [numerical integration](https://en.wikipedia.org/wiki/Numerical_integration).

**How it fits:** The same as [peak_area](#peak_area) with a local baseline. For a curved background use the baseline section first.

**Inputs:**

- `x`, `y`, `lo`, `hi`: as for `peak_area`.

**Result:** Returns the area above the line.

**It fails when:** As for `peak_area`.

**Method:** The area of `peak_area` minus the area of the line.

**Example:** The curve `1, 3, 1` on `x = 0, 1, 2` has the area 2 above the line (doc example).

### peak_area_u

**In plain words:** Does the same as `peak_area` and also gives the uncertainty of the area.

**More detail:** The area is linear in `y`, so for independent errors the first-order rule is exact: `std = sqrt(sum (w_k std_k)^2)` with the weights `w_k` of the samples; see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). The axis has no error.

**How it fits:** The area is that of [peak_area](#peak_area).

**Inputs:**

- `x`, `y`, `lo`, `hi`: as for `peak_area`.
- `std_y`: standard uncertainties in the unit of `y`: one value or one for each sample, finite and not negative.

**Result:** Returns `(area, std)`.

**It fails when:** An input of `peak_area` is not valid, or `std_y` is (the error names it).

**Method:** Weights of the trapezoid rule, including the cut at the limits.

**Example:** `std_y = 1` for `0, 2, 0` gives a standard deviation of `sqrt(1.5)` (doc example).

### peak_area_baseline_u

**In plain words:** Does the same as `peak_area_baseline` and also gives the uncertainty of the area.

**More detail:** As for `peak_area_u`. The two curve values that set the line are included in the rule. See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** The area is that of [peak_area_baseline](#peak_area_baseline).

**Inputs:**

- `x`, `y`, `lo`, `hi`, `std_y`: as for `peak_area_u`.

**Result:** Returns `(area, std)`.

**It fails when:** As for `peak_area_u`.

**Method:** Weights of the trapezoid rule minus the weights of the line.

**Example:** `std_y = 1` for `1, 3, 1` gives a standard deviation of `sqrt(1.5)` (doc example).

### peak_resolution

**In plain words:** Tells how well two neighbour peaks are separated.

**More detail:** `R = |x_b - x_a| / ((w_a + w_b) / 2)`: the distance of the positions in units of the mean width. Measure both widths at the same fraction. `R = 1` means one mean width apart; see [resolution in chromatography](https://en.wikipedia.org/wiki/Resolution_(chromatography)).

**How it fits:** Take `a` and `b` from [find_peaks](#find_peaks). [peak_resolution_u](#peak_resolution_u) adds the uncertainty.

**Inputs:**

- `a`, `b`: peaks with a finite position and a width above 0.

**Result:** Returns `R`, without unit.

**It fails when:** `a` or `b` has no valid width or position.

**Method:** One division.

**Example:** Positions 0 and 4 with widths 2 and 2 give `R = 2` (doc example).

### peak_resolution_u

**In plain words:** Does the same as `peak_resolution` and also gives the uncertainty of `R`.

**More detail:** For independent errors, `R = 2 d / W` with `d` the distance and `W` the sum of the widths. Each position changes `R` by `2 / W`, each width by `R / W`; see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** The value is that of [peak_resolution](#peak_resolution).

**Inputs:**

- `a`, `b`: as for `peak_resolution`.
- `std_position`, `std_width`: standard uncertainties of the two positions and of the two widths, finite and not negative.

**Result:** Returns `(R, std)`.

**It fails when:** An input of `peak_resolution` is not valid, or `std_position` or `std_width` is.

**Method:** First-order rule.

**Example:** All uncertainties 0 give `std = 0` (doc example).

### noise_std

**In plain words:** Measures the noise of a stretch of the curve that holds no peak.

**More detail:** The standard deviation with the divisor `n - 1`, in the unit of `y`; see [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation). A drift in the stretch makes the value too large, so correct the baseline first.

**How it fits:** Use the result as `noise` in [peak_snr](#peak_snr).

**Inputs:**

- `y`: at least 2 finite samples.

**Result:** Returns the standard deviation.

**It fails when:** `y` has fewer than 2 samples or is not finite.

**Method:** Two passes: the mean, then the sum of squares.

**Example:** `noise_std(&[1, 3])` is the square root of 2 (doc example).

### peak_snr

**In plain words:** Gives the signal-to-noise ratio of a peak.

**More detail:** `S/N = prominence / noise`, without unit. The noise is the standard deviation of a stretch with no peak; see [signal-to-noise ratio](https://en.wikipedia.org/wiki/Signal-to-noise_ratio).

**How it fits:** Take the peak from [find_peaks](#find_peaks) and the noise from [noise_std](#noise_std). [peak_snr_u](#peak_snr_u) adds the uncertainty.

**Inputs:**

- `peak`: a found peak.
- `noise`: standard deviation in the unit of `y`, finite and above 0.

**Result:** Returns the ratio.

**It fails when:** `noise` is not valid.

**Method:** One division.

**Example:** Prominence 10 and noise 2 give 5 (doc example).

### peak_snr_u

**In plain words:** Does the same as `peak_snr` and also gives the uncertainty of the ratio.

**More detail:** For independent errors, `std^2 = (std_p / noise)^2 + (S/N std_n / noise)^2`. The map is a quotient, so the rule is first order; see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** The value is that of [peak_snr](#peak_snr).

**Inputs:**

- `peak`, `noise`: as for `peak_snr`.
- `std_prominence`, `std_noise`: standard uncertainties, finite and not negative.

**Result:** Returns `(S/N, std)`.

**It fails when:** An input of `peak_snr` is not valid, or `std_prominence` or `std_noise` is.

**Method:** First-order rule.

**Example:** Prominence 10, noise 2, `std_prominence = 1`, `std_noise = 0` give `(5, 0.5)` (doc example).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

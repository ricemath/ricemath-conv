# ricemath-conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library works on lists of numbers, such as a day of temperature readings.
It smooths them, finds patterns in them, and undoes blurring.

**What you can do with it**

- Smooth a <abbr title="Noise is an unwanted change in a measurement.">noisy</abbr> record with [`convolve`](#convolve).
- Find where a known pattern best matches a record with [`correlate`](#correlate).
- <abbr title="A filter changes a signal with a chosen set of weights.">Filter</abbr> a long record faster with [`fftconvolve`](#fftconvolve) or [`oaconvolve`](#oaconvolve).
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
- The [<abbr title="A fast Fourier transform separates a signal into frequency parts.">fast Fourier transform</abbr>](https://en.wikipedia.org/wiki/Fast_Fourier_transform) makes long filters quicker.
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
- A **[complex number](https://en.wikipedia.org/wiki/Complex_number)** has a real part and an <abbr title="An imaginary part is the coefficient of the square root of minus one.">imaginary part</abbr>.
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

## How the parts fit together

- **Space helpers** tell you how much to reserve: `output_len`, `fft_len`, `fft_scratch_len`, `oa_block_len` and the other `*_scratch_len` functions. Call them first.
- **Method choice** compares costs: `method_cost` feeds `choose_method`. `convolve_auto` and `correlate_auto` make that choice for you.
- **Filter and match** functions take a signal, a kernel and a `Mode`, and write into your output buffer. The usual order is: size the output, optionally choose a method, then call the filter.
- **Alternatives** compute the same mathematical operation with different rounding: `convolve`, `fftconvolve` and `oaconvolve` all convolve. Use `convolve` for short inputs and `oaconvolve` for a short kernel on a long signal. Correlation has the matching alternatives `correlate`, `fftcorrelate` and `oacorrelate`.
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
`f32` stores a real value in 32 bits; `f64` uses 64 bits for more precision.
A bit is one binary digit.
Use the same sample type throughout a call.
Let `U` be the signal unit and `V` be the kernel unit.
A convolution or correlation output has unit `U·V`.
The library does not multiply by the time or distance between samples.
For recovery functions, use a kernel with no unit and observations in unit `U`.
Lengths count elements, not bytes.
A scratch length counts complex elements unless the function says otherwise.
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

## Filter and match a signal

### convolve

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`.

**Method:** It sums weighted input samples in increasing kernel order.

### correlate

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`.

**Method:** It uses direct sums with the reversed conjugate kernel.

### fftconvolve

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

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

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `out`: output space in `U·V`; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

**Method:** It sums wrapped input positions in kernel order.

### circular_correlate

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `out`: output space in `U·V`; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

### circular_convolve_2d

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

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

**Inputs:**

- `self`: the filter object and its retained history; no unit.
- `input`: new samples in `U`; 1 to the configured `block` length.
- `output`: space in `U·V`; at least `input.len()` samples.

**Result:** Writes one output per input, returns `input.len()`, and retains the recent inputs.

**It fails when:** Input is empty or longer than `block`, or output space is too short.

**Method:** It uses overlap-save and updates history.

### OverlapSave::flush

**In plain words:** Returns the filter results that remain after the last input. Use it to finish a record before starting a new one.

**Inputs:**

- `self`: the filter object; no unit.
- `output`: space in `U·V`; at least `k.len() - 1` samples.

**Result:** Writes and returns `k.len() - 1` tail samples and resets history for a new record.

**It fails when:** Output space is too short.

**Method:** It feeds zeros through the overlap-save filter and clears history.

### DirectFir::new

**In plain words:** Starts a filter that can return each new result at once. Use it when a transform would delay the next result.

**Inputs:**

- `k`: nonempty weights in `V`; sample values are not restricted.
- `history`: mutable samples in `U`; exactly `k.len() - 1` elements; cleared at construction.

**Result:** Returns a filter object that borrows the supplied buffers and kernel.

**It fails when:** The kernel is empty or history has the wrong length.

**Method:** It clears history and keeps a reference to the weights.

### DirectFir::process

**In plain words:** Filters the next group of measurements. Earlier groups still affect the result until the filter no longer needs them.

**Inputs:**

- `self`: the filter object and its retained history; no unit.
- `input`: new samples in `U`; at least one sample; no upper block limit.
- `output`: space in `U·V`; at least `input.len()` samples.

**Result:** Writes one output per input, returns `input.len()`, and retains the recent inputs.

**It fails when:** Input is empty, or output space is too short.

**Method:** It sums current and retained samples with the weights.

### DirectFir::flush

**In plain words:** Returns the filter results that remain after the last input. Use it to finish a record before starting a new one.

**Inputs:**

- `self`: the filter object; no unit.
- `output`: space in `U·V`; at least `k.len() - 1` samples.

**Result:** Writes and returns `k.len() - 1` tail samples and resets history for a new record.

**It fails when:** Output space is too short.

**Method:** It sums the remaining weighted history and clears it.

### overlap_save

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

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

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` requires `nk <= nx`.

**Result:** Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.

**It fails when:** Either length is zero, Valid has `nk > nx`, or the Full length exceeds `usize`.

**Method:** It selects the requested output window with checked integer arithmetic.

### fft_len

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns the smallest power of two at least `nx + nk - 1`, in samples.

**It fails when:** Either length is zero or the full length or its next power of two exceeds `usize`.

**Method:** It rounds the full output length up to a power of two.

### fft_scratch_len

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`.

**It fails when:** Either length is zero or the transform or work length exceeds `usize`.

**Method:** It counts two transform buffers and their shared rotation factors.

### oa_block_len

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns an FFT length `N` in samples. It is the smaller of `fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.

**It fails when:** Either length is zero or the full transform length exceeds `usize`.

**Method:** It chooses a power-of-two transform length from the kernel size and full length.

### oa_scratch_len

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`.

**It fails when:** Either length is zero or a required transform or work length exceeds `usize`.

**Method:** It counts the overlap-add transform buffers and rotation factors.

### stream_scratch_len

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Inputs:**

- `nk`: kernel length in samples; at least 1.
- `block`: maximum group length in samples; at least 1.

**Result:** Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.

**It fails when:** Either input is zero or a required length exceeds `usize`.

**Method:** It rounds the combined group and history length up and counts transform work space.

### wiener_scratch_len

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Inputs:**

- `ny`: observed signal length in samples; a nonzero power of two.

**Result:** Returns `2 * ny + ny / 2` complex elements.

**It fails when:** The length is zero, is not a power of two, or the work length exceeds `usize`.

**Method:** It counts two transform buffers and rotation factors.

## Exact integers and volumes

### convolve_exact

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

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

**Inputs:**

- `nx`: signal length in samples; at least 1.
- `nk`: kernel length in samples; at least 1.

**Result:** Returns 0 when direct sums are used, else `2 * L + 5 * (nx + nk - 1)` elements, where `L` is the smallest power of two at least `nx + nk - 1`.

**It fails when:** Either length is zero, a length exceeds `usize`, or the transform is longer than 2^23.

**Method:** It counts two transform buffers and the remainders of every prime.

### circular_convolve_3d

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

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

**Inputs:**

- `x`, `shape`, `k`, `k_shape`: as for `circular_convolve_3d`.
- `mode`: `Full`, `Same` or `Valid`, applied on each axis as `convolve_axis` does.
- `out`: space; at least `output_len_3d(shape, k_shape, mode)` samples.

**Result:** Writes and returns the number of output samples in row-major order.

**It fails when:** A size or product is wrong, the mode is `Valid` and the kernel is longer than the signal on an axis (the error names `k`), or `out` is too short.

**Method:** It sums the products of weights and signal samples in kernel order.

### convolve_3d_u

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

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

**Inputs:**

- `shape`: three signal sizes; `k_shape`: three kernel sizes; `mode`: `Full`, `Same` or `Valid`.

**Result:** Returns the product of the output sizes of the three axes.

**It fails when:** The size rules of `output_len` fail on an axis or the product exceeds `usize`.

**Method:** It applies `output_len` to each axis and multiplies with checked arithmetic.

### u3_work_len

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Inputs:**

- `shape`: three signal sizes; `k_shape`: three kernel sizes; `mode`: `Full`, `Same` or `Valid`.

**Result:** Returns `2 * nx + 2 * nk + nout` elements, with `nx` and `nk` the sample counts of the signal and the kernel.

**It fails when:** `output_len_3d` fails or the sum exceeds `usize`.

**Method:** It counts the squared signal, the squared kernel and one output of squares.

## Work with individual numbers

### Complex::new

**In plain words:** Makes a number with two parts. Use it to supply a complex sample.

**Inputs:**

- `re`: real part; `f32` or `f64`; any value.
- `im`: imaginary part of the same type and unit; any value.

**Result:** Returns a complex number with the supplied parts.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It stores the two parts.

### Complex::conj

**In plain words:** Changes the direction of the imaginary part. Use it when a complex pattern needs its conjugate.

**Inputs:**

- `self`: complex number; any parts in the same unit.

**Result:** Returns the conjugate, in the input unit.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It negates the imaginary part.

### Complex::scale

**In plain words:** Changes the size of a complex sample by a real factor. Use it to change the sample gain.

**Inputs:**

- `self`: complex sample in `U`; any parts.
- `s`: real factor in `V`; any value.

**Result:** Returns a complex product in `U·V`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It multiplies each part by the factor.

### Complex::norm_sqr

**In plain words:** Tells you the squared size of a complex number. Use it when you need a power-like value.

**Inputs:**

- `self`: complex number in `U`; any parts.

**Result:** Returns the squared magnitude in `U²`; intermediate squares can overflow.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It sums the squares of both parts.

### Complex::abs

**In plain words:** Tells you the size of a complex number without its direction. Use it to compare sample sizes.

**Inputs:**

- `self`: complex number in `U`; any parts.

**Result:** Returns its magnitude in `U`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It uses `libm` through the real type hypot operation.

### Complex::is_finite

**In plain words:** Checks whether both parts can describe finite measurements. Use it before a calculation that must exclude invalid numbers.

**Inputs:**

- `self`: complex number; any parts and unit.

**Result:** Returns true only when both parts are finite; no unit.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It checks the finite flag of each part.

### Float::from_f64

**In plain words:** Converts a value to the real number type you need. Use it when a constant starts as an f64.

**Inputs:**

- `v`: any `f64` value in `U`; target type is `f32` or `f64`.

**Result:** Returns the nearest target value in `U`, with a halfway case rounded to the value whose last binary digit is even; conversion to `f32` can give infinity.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It converts the floating-point representation.

### Float::to_f64

**In plain words:** Converts a real sample to the wider real type. Use it when later work needs f64.

**Inputs:**

- `self`: any `f32` or `f64` value in `U`.

**Result:** Returns the value as `f64` in `U`; finite values convert exactly.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It widens the floating-point representation.

### Float::abs

**In plain words:** Tells you the size of a real value without its sign. Use it to compare positive and negative changes.

**Inputs:**

- `self`: any real value in `U`.

**Result:** Returns the absolute value in `U`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It clears the sign bit.

### Float::sqrt

**In plain words:** Tells you which nonnegative size has a given square. Use it to turn a squared size into a size.

**Inputs:**

- `self`: any real value in `U²`; a negative value gives NaN.

**Result:** Returns the square root in `U`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It calls the matching `libm` square-root function.

### Float::hypot

**In plain words:** Tells you the distance from two perpendicular changes. Use it when squaring the changes separately could lose range.

**Inputs:**

- `self`: any real value in `U`.
- `other`: any real value in the same unit.

**Result:** Returns the combined magnitude in `U` without overflow or underflow of intermediate squares.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It calls the matching `libm` hypot function.

### Float::is_finite

**In plain words:** Checks whether a real value can describe a finite measurement. Use it to reject NaN and infinity.

**Inputs:**

- `self`: any real value and unit.

**Result:** Returns true for finite values; no unit.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It tests the floating-point exponent bits.

### Sample::conj

**In plain words:** Gets the conjugate of a sample without choosing a real or complex path. Use it in code that accepts either sample type.

**Inputs:**

- `self`: any supported sample in `U`.

**Result:** Returns the conjugate in `U`; a real value is unchanged.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It negates the imaginary part for complex samples.

### Sample::to_complex

**In plain words:** Gives any sample a complex form. Use it before work that needs two number parts.

**Inputs:**

- `self`: any supported sample in `U`.

**Result:** Returns a complex sample in `U`; a real input gets a zero imaginary part.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It copies existing parts or adds a zero part.

### Sample::from_complex

**In plain words:** Gets a sample from a complex value. Use it when transform work must return to the original sample type.

**Inputs:**

- `c`: any complex value in `U`; target is a supported sample type.

**Result:** Returns the complex value or just its real part, in `U`, according to the target type.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It copies both parts for a complex target and keeps only the real part for a real target.

### Sample::scale

**In plain words:** Changes the size of a real or complex sample. Use it in a filter that accepts either type.

**Inputs:**

- `self`: any supported sample in `U`.
- `s`: any real factor in `V`, of the sample real type.

**Result:** Returns the product in `U·V`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It multiplies the sample parts by the real factor.

### Sample::modulus

**In plain words:** Tells you the size of a sample of either kind. Use it when the sign or complex direction does not matter.

**Inputs:**

- `self`: any supported sample in `U`.

**Result:** Returns a real magnitude in `U`.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It uses absolute value for real samples and `libm` hypot for complex samples.

### Sample::is_finite

**In plain words:** Checks all parts of a sample for finite values. Use it in code that accepts real or complex measurements.

**Inputs:**

- `self`: any supported sample and unit.

**Result:** Returns true only when every part is finite; no unit.

**It fails when:** It has no error return; floating-point rules apply to NaN, infinity, and overflow.

**Method:** It checks the finite flag of each part.

## Uncertainty of the output

The `_u` functions take `std_dev` (one standard uncertainty for each sample of the signal, or one value for all) and `std_dev_k` (the same for the kernel), each in the unit of the sample, finite and not negative. A zero is allowed. The errors of two samples are independent. They write the same values as the function without `_u` and, in `out_std`, the standard uncertainty of each output, from the exact variance `conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2)`; a small negative round-off value becomes zero. Only real samples (`f32`, `f64`) are supported; complex samples are not written yet. `richardson_lucy` has no `_u` form: it is not linear and has no simple rule. Run it again on copies of `y` with noise of size `std_dev` and a fixed seed, and take the standard deviation of the outputs.

### convolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### correlate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### fftconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### fftcorrelate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### oaconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### oacorrelate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### circular_convolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### circular_correlate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### u_work_len

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Inputs:**

- `nx`, `nk`: signal and kernel lengths.
- `mode`: `Full`, `Same`, or `Valid`.

**Result:** Returns `2 nx + 2 nk + nout` work samples.

**It fails when:** The mode rules of `output_len` fail.

**Method:** It adds the lengths of the four squared inputs and the output.

### wiener_deconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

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

**Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

**Method:** The score is not linear: it uses the first derivative, so the number is approximate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

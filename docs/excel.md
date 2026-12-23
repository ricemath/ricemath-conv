# CONV, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

This library helps a program work with a list of measurements.
It can smooth sudden changes in the list.
It can find where a known pattern best matches the measurements.
It can also estimate the original measurements after a known effect has spread them out.
For example, a program can smooth a room temperature record to make a daily trend easier to see.
People who write measurement, sound, and control programs can use it.


An add-in adds functions to Excel. Choose one of these add-ins:

- The Office add-in uses a web page and WebAssembly, a compiled program that runs in the web runtime. Use it with Excel on the web, Mac, or Windows when the host supports custom functions and a shared runtime.
- The XLL is a native program loaded by Excel. Use it with 64-bit Excel for Windows desktop when you need a local add-in without a web server.
- Both use the name `CONV`. Load only one at a time. No measured speed comparison is available.

## Install

### Office add-in

Build from a checkout. This package has no registry release. Use an Excel host that supports custom
functions and shared runtime, and a trusted local HTTPS certificate.

1. Prepare the wasm module with the gate's wasm build step, or run
   `cargo build --offline --locked -j 2 -p ricemath-conv-wasm --release --target wasm32-unknown-unknown`
   and copy `target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm` to
   `target/wasm/ricemath_conv_wasm.wasm` (create the destination directory first).
2. With the TypeScript tools on PATH, run
   `node excel/tools/addin.mjs build target/excel/dist`.
   The build copies the manifest, runtime page, metadata, wrapper and built wasm,
   and emits JavaScript with relative imports preserved. Check that the wasm file
   is present under `target/excel/dist/excel/src/`.
3. Serve `target/excel/dist` as the HTTPS root at `https://localhost:3000` using
   an owner-managed server and certificate. The manifest URLs are placeholders;
   they are not a hosted service. Keep the declared URLs and served paths aligned.
4. In Excel, select **Insert > Add-ins > Upload My Add-in** and choose
   `target/excel/dist/manifest.xml`. Host-specific sideload availability can differ.
   After loading, enter the Quick start formulas below.
5. The online `office-addin-manifest validate target/excel/dist/manifest.xml`
   command is an owner check requiring the owner's tooling and network access.
   The gate performs the local manifest check only. No publication is part of the build.

The build needs Rust with the `wasm32-unknown-unknown` target, Node with TypeScript support, and TypeScript tools on PATH. There is no import statement in a worksheet. Load the add-in, then type a `CONV` formula.
The repository does not specify a minimum Excel version. Your Excel host must support both custom functions and shared runtime. The runtime URL must be reachable through trusted HTTPS.

### Windows XLL

Build from this checkout with mingw-w64 and the Rust `x86_64-pc-windows-gnu` target. The [XLL guide](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel-xll.md#build) gives the build command and Windows install steps.
It produces `target/xll/ricemath_conv.xll`. Copy it to a trusted folder. In 64-bit Excel for Windows, use **File > Options > Add-ins > Excel Add-ins > Go > Browse** to load it.
If Windows marks the file as downloaded, use **Properties > Unblock** first. The XLL is unsigned. Follow your organization's add-in policy.
No worksheet import is needed.

## Quick start

Type this formula in an empty cell. It filters four samples with two weights. The Office add-in spills the result down one column. The XLL spills it across one row. Keep those cells empty.

```excel
=CONV.CONVOLVE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

This formula shows an error because a signal length cannot be zero. Hover over the Office error cell to read the cause.

```excel
=CONV.FFT_LEN(0,2)
```

Printed:

```text
#NUM!	nx: expected integer 1..4294967295
```

Examples use comma separators and horizontal array constants. Adapt the separators to your Excel locale. Printed lists show spill values in order, rounded to 12 significant digits. Values come from replay through the Office binding.

## Functions

The namespace is `CONV`. Every call uses double precision (`f64`); there is no `f32`
selection. A numeric Excel range is flattened in row order. Sample results spill down
one column, including flattened matrices and concatenated batches. Keep the spill
area clear. Scalar results occupy one cell.

Lengths count samples; scratch lengths count complex values, not bytes. All integer
parameters must fit the stated wasm32 range. Modes are unitless: 0 full, 1 same,
2 valid. Full has `nx + nk - 1` samples, same has `nx` samples centred from full,
and valid requires `nk <= nx` (for axis calls, the selected lane length).
Methods are 0 direct, 1 FFT, 2 overlap-add; flags are 0 false or 1 true.
For sample unit U and kernel unit V, convolution and correlation return U·V,
without a sample-spacing factor. Deconvolution returns estimated signal units;
SNR and NSR are dimensionless. GCV returns squared observed-sample units.

The table lists every id in `excel/generated/functions.json`. Names in the last
column are Rust functions exported by the core crate. Arguments appear in Excel
call order; their ranges and units apply to every listed call.

| Excel name | Arguments (units and ranges) | Rust function |
| --- | --- | --- |
| `CONV.OUTPUT_LEN` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295; at most nx for valid; `mode`: Mode code: 0 full, 1 same, 2 valid (unitless integer). | [`output_len`](#output_len) |
| `CONV.FFT_LEN` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295. | [`fft_len`](#fft_len) |
| `CONV.FFT_SCRATCH_LEN` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295. | [`fft_scratch_len`](#fft_scratch_len) |
| `CONV.OA_BLOCK_LEN` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295. | [`oa_block_len`](#oa_block_len) |
| `CONV.OA_SCRATCH_LEN` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295. | [`oa_scratch_len`](#oa_scratch_len) |
| `CONV.STREAM_SCRATCH_LEN` | `nk`: Kernel length in samples, integer 1..4294967295; `block`: Block size in samples, integer 1..4294967295. | [`stream_scratch_len`](#stream_scratch_len) |
| `CONV.WIENER_SCRATCH_LEN` | `ny`: Signal length in samples, power of two in 1..4294967295. | [`wiener_scratch_len`](#wiener_scratch_len) |
| `CONV.CIRCULAR_CONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Kernel samples, length 1..x length. | [`circular_convolve`](#circular_convolve) |
| `CONV.CIRCULAR_CONVOLVE_2D` | `x`: Nonempty signal samples in row order, IEEE doubles; `rows`: Signal rows, integer 1..4294967295 dividing x length; `k`: Kernel samples; each dimension at most the signal dimension; `k_rows`: Kernel rows, integer 1..4294967295 dividing k length. | [`circular_convolve_2d`](#circular_convolve_2d) |
| `CONV.CIRCULAR_CORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Kernel samples, length 1..x length. | [`circular_correlate`](#circular_correlate) |
| `CONV.CIRCULAR_CORRELATE_2D` | `x`: Nonempty signal samples in row order, IEEE doubles; `rows`: Signal rows, integer 1..4294967295 dividing x length; `k`: Kernel samples; each dimension at most the signal dimension; `k_rows`: Kernel rows, integer 1..4294967295 dividing k length. | [`circular_correlate_2d`](#circular_correlate_2d) |
| `CONV.CONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`convolve`](#convolve) |
| `CONV.CORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`correlate`](#correlate) |
| `CONV.FFTCONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`fftconvolve`](#fftconvolve) |
| `CONV.FFTCORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`fftcorrelate`](#fftcorrelate) |
| `CONV.OACONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`oaconvolve`](#oaconvolve) |
| `CONV.OACORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`oacorrelate`](#oacorrelate) |
| `CONV.CONVOLVE_AUTO` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`convolve_auto`](#convolve_auto) |
| `CONV.CORRELATE_AUTO` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`correlate_auto`](#correlate_auto) |
| `CONV.METHOD_COST` | `method`: Unitless code: 0 direct, 1 FFT, 2 overlap-add; `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295; `complex`: Unitless flag: 0 real, 1 complex. | [`method_cost`](#method_cost) |
| `CONV.CHOOSE_METHOD` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295; `complex`: Unitless flag: 0 real, 1 complex; `finite`: Unitless flag: 0 non-finite (chooses direct), 1 finite. | [`choose_method`](#choose_method) |
| `CONV.CONVOLVE_BATCH` | `x`: Nonempty signal samples in row order, IEEE doubles; `lens`: Signal lengths in samples, positive wasm32 integers summing to x length; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`convolve_batch`](#convolve_batch) |
| `CONV.CONVOLVE_AXIS` | `x`: Nonempty signal samples in row order, IEEE doubles; `shape`: Two positive wasm32 dimensions in samples, product equal to x length; `axis`: Unitless axis code: 0 rows, 1 columns; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`convolve_axis`](#convolve_axis) |
| `CONV.CORRELATE_BATCH` | `x`: Nonempty signal samples in row order, IEEE doubles; `lens`: Signal lengths in samples, positive wasm32 integers summing to x length; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`correlate_batch`](#correlate_batch) |
| `CONV.CORRELATE_AXIS` | `x`: Nonempty signal samples in row order, IEEE doubles; `shape`: Two positive wasm32 dimensions in samples, product equal to x length; `axis`: Unitless axis code: 0 rows, 1 columns; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`correlate_axis`](#correlate_axis) |
| `CONV.OVERLAP_SAVE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `block`: Block size in samples, integer 1..4294967295. | [`overlap_save`](#overlap_save) |
| `CONV.DIRECT_FIR` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles. | [`direct_fir`](#direct_fir) |
| `CONV.WIENER_DECONVOLVE` | `y`: Observed samples, nonempty power-of-two length, in row order; `k`: Kernel samples, length 1..y length; `snr`: Signal-to-noise ratio, finite and positive, unitless. | [`wiener_deconvolve`](#wiener_deconvolve) |
| `CONV.WIENER_DECONVOLVE_NSR` | `y`: Observed samples, nonempty power-of-two length, in row order; `k`: Kernel samples, length 1..y length; `nsr`: Unitless finite positive ratios, exactly y length. | [`wiener_deconvolve_nsr`](#wiener_deconvolve_nsr) |
| `CONV.TIKHONOV_GCV` | `y`: Observed samples, nonempty power-of-two length, in row order; `k`: Kernel samples, length 1..y length; `lambda`: Regularization parameter, finite and positive, in squared kernel units. | [`tikhonov_gcv`](#tikhonov_gcv) |
| `CONV.RICHARDSON_LUCY` | `y`: Nonempty finite nonnegative observed samples in row order; `k`: Finite nonnegative kernel, positive sum, length 1..y length; `iterations`: Iteration count, unitless integer 1..4294967295. | [`richardson_lucy`](#richardson_lucy) |

Finite positive regularization parameters are required for Wiener and Tikhonov.
Wiener and GCV observations have power-of-two length. Richardson-Lucy requires
finite nonnegative observations and kernel coefficients, with a positive kernel sum.
Cost estimates count real operations; they are a deterministic model, not timings.
A saturated wasm32 cost cannot be represented as an ordinary estimate and returns
`#NUM!`. The module allocates its own working buffers; worksheet users supply no
scratch or history ranges.

### Words used below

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
- A **power of two** is a whole number made by starting at 1 and repeatedly doubling it.
- A **rotation factor** is a complex weight used within a transform.
- A **residual** is the part left after an estimate is removed.
- A **gain** is a factor that changes a sample's size.
- **Overflow** occurs when a result is too large for its number type.

### `output_len`

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**Call:** `=CONV.OUTPUT_LEN(nx,nk,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295; at most nx for valid. | Kernel length in samples, integer 1..4294967295; at most nx for valid. |
| `mode` | numeric cell or constant | none | Mode code: 0 full, 1 same, 2 valid (unitless integer). | Mode code: 0 full, 1 same, 2 valid (unitless integer). |

**Result:** One numeric cell, in samples. Output length in samples.

**Errors:** `#NUM!`: Either length is zero, Valid has `nk > nx`, or the Full length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OUTPUT_LEN(4,2,0)
```

Printed:

```text
5
```

**Method:** It selects the requested output window with checked integer arithmetic.

### `fft_len`

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Call:** `=CONV.FFT_LEN(nx,nk)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |

**Result:** One numeric cell, in samples. FFT length in samples, fitting wasm32 usize.

**Errors:** `#NUM!`: Either length is zero or the full length or its next power of two exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.FFT_LEN(4,2)
```

Printed:

```text
8
```

**Method:** It rounds the full output length up to a power of two.

### `fft_scratch_len`

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Call:** `=CONV.FFT_SCRATCH_LEN(nx,nk)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |

**Result:** One numeric cell, in complex values. Scratch length in complex values, fitting wasm32 usize.

**Errors:** `#NUM!`: Either length is zero or the transform or work length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.FFT_SCRATCH_LEN(4,2)
```

Printed:

```text
20
```

**Method:** It counts two transform buffers and their shared rotation factors.

### `oa_block_len`

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Call:** `=CONV.OA_BLOCK_LEN(nx,nk)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |

**Result:** One numeric cell, in samples. FFT length in samples; uses fft_len if 8 nk or its power of two overflows.

**Errors:** `#NUM!`: Either length is zero or the full transform length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OA_BLOCK_LEN(4,2)
```

Printed:

```text
8
```

**Method:** It chooses a power-of-two transform length from the kernel size and full length.

### `oa_scratch_len`

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Call:** `=CONV.OA_SCRATCH_LEN(nx,nk)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |

**Result:** One numeric cell, in complex values. Complex values, 2 N + N / 2.

**Errors:** `#NUM!`: Either length is zero or a required transform or work length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OA_SCRATCH_LEN(4,2)
```

Printed:

```text
20
```

**Method:** It counts the overlap-add transform buffers and rotation factors.

### `stream_scratch_len`

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Call:** `=CONV.STREAM_SCRATCH_LEN(nk,block)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |
| `block` | numeric cell or constant | samples | Block size in samples, integer 1..4294967295. | Block size in samples, integer 1..4294967295. |

**Result:** One numeric cell, in complex values. Complex values, 2 N + N / 2.

**Errors:** `#NUM!`: Either input is zero or a required length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.STREAM_SCRATCH_LEN(2,2)
```

Printed:

```text
10
```

**Method:** It rounds the combined group and history length up and counts transform work space.

### `wiener_scratch_len`

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Call:** `=CONV.WIENER_SCRATCH_LEN(ny)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ny` | numeric cell or constant | samples | Signal length in samples, power of two in 1..4294967295. | Signal length in samples, power of two in 1..4294967295. |

**Result:** One numeric cell, in complex values. Complex values, 2 ny + ny / 2.

**Errors:** `#NUM!`: The length is zero, is not a power of two, or the work length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.WIENER_SCRATCH_LEN(4)
```

Printed:

```text
10
```

**Method:** It counts two transform buffers and rotation factors.

### `circular_convolve`

**In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

**Call:** `=CONV.CIRCULAR_CONVOLVE(x,k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..x length. | Kernel samples, length 1..x length. Only numeric cells; omit blank and text cells. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column of x length, in sample product units.

**Errors:** `#NUM!`: A sample range is empty or the kernel exceeds the signal length. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CIRCULAR_CONVOLVE({1,2,3,4},{0.5,0.25})
```

Printed:

```text
1.5, 1.25, 2, 2.75
```

**Method:** It sums wrapped input positions in kernel order.

### `circular_convolve_2d`

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**Call:** `=CONV.CIRCULAR_CONVOLVE_2D(x,rows,k,k_rows)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `rows` | numeric cell or constant | none | Signal rows, integer 1..4294967295 dividing x length. | Signal rows, integer 1..4294967295 dividing x length. |
| `k` | numeric range or array constant | V | Kernel samples; each dimension at most the signal dimension. | Kernel samples; each dimension at most the signal dimension. Only numeric cells; omit blank and text cells. |
| `k_rows` | numeric cell or constant | none | Kernel rows, integer 1..4294967295 dividing k length. | Kernel rows, integer 1..4294967295 dividing k length. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in row order, in sample product units.

**Errors:** `#NUM!`: A sample range is empty, a row count is zero or does not divide its sample count, or the kernel exceeds a signal dimension. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CIRCULAR_CONVOLVE_2D({1,2,3,4},2,{0.5,0.25},1)
```

Printed:

```text
1, 1.25, 2.5, 2.75
```

**Method:** It sums wrapped input positions in kernel order.

### `circular_correlate`

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Call:** `=CONV.CIRCULAR_CORRELATE(x,k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..x length. | Kernel samples, length 1..x length. Only numeric cells; omit blank and text cells. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column of x length, in sample product units.

**Errors:** `#NUM!`: A sample range is empty or the kernel exceeds the signal length. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CIRCULAR_CORRELATE({1,2,3,4},{0.5,0.25})
```

Printed:

```text
1, 1.75, 2.5, 2.25
```

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `circular_correlate_2d`

**In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

**Call:** `=CONV.CIRCULAR_CORRELATE_2D(x,rows,k,k_rows)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `rows` | numeric cell or constant | none | Signal rows, integer 1..4294967295 dividing x length. | Signal rows, integer 1..4294967295 dividing x length. |
| `k` | numeric range or array constant | V | Kernel samples; each dimension at most the signal dimension. | Kernel samples; each dimension at most the signal dimension. Only numeric cells; omit blank and text cells. |
| `k_rows` | numeric cell or constant | none | Kernel rows, integer 1..4294967295 dividing k length. | Kernel rows, integer 1..4294967295 dividing k length. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in row order, in sample product units.

**Errors:** `#NUM!`: A sample range is empty, a row count is zero or does not divide its sample count, or the kernel exceeds a signal dimension. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CIRCULAR_CORRELATE_2D({1,2,3,4},2,{0.5,0.25},1)
```

Printed:

```text
1, 1.25, 2.5, 2.75
```

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `convolve`

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Call:** `=CONV.CONVOLVE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CONVOLVE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It sums weighted input samples in increasing kernel order.

### `correlate`

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Call:** `=CONV.CORRELATE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CORRELATE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1.75, 2.5, 2
```

**Method:** It uses direct sums with the reversed conjugate kernel.

### `fftconvolve`

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**Call:** `=CONV.FFTCONVOLVE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.FFTCONVOLVE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It pads both inputs with zeros and uses FFT multiplication.

### `fftcorrelate`

**In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

**Call:** `=CONV.FFTCORRELATE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.FFTCORRELATE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1.75, 2.5, 2
```

**Method:** It uses FFT multiplication with the reversed conjugate kernel.

### `oaconvolve`

**In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

**Call:** `=CONV.OACONVOLVE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OACONVOLVE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It transforms blocks and adds their shared output parts.

### `oacorrelate`

**In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

**Call:** `=CONV.OACORRELATE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OACORRELATE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1.75, 2.5, 2
```

**Method:** It uses overlap-add with the reversed conjugate kernel.

### `convolve_auto`

**In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

**Call:** `=CONV.CONVOLVE_AUTO(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CONVOLVE_AUTO({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.

### `correlate_auto`

**In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

**Call:** `=CONV.CORRELATE_AUTO(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CORRELATE_AUTO({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1.75, 2.5, 2
```

**Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.

### `method_cost`

**In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

**Call:** `=CONV.METHOD_COST(method,nx,nk,complex)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | numeric cell or constant | none | Unitless code: 0 direct, 1 FFT, 2 overlap-add. | Unitless code: 0 direct, 1 FFT, 2 overlap-add. |
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |
| `complex` | numeric cell or constant | none | Unitless flag: 0 real, 1 complex. | Unitless flag: 0 real, 1 complex. |

**Result:** One numeric cell, in none. Real operation count; counts above 4294967295 give a numeric error.

**Errors:** `#NUM!`: A length is zero, a code is outside its stated range, a required transform is too large, or the cost exceeds 4294967294. Use smaller lengths or a different method. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.METHOD_COST(0,4,2,0)
```

Printed:

```text
16
```

**Method:** It counts operations with a fixed cost model.

### `choose_method`

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**Call:** `=CONV.CHOOSE_METHOD(nx,nk,complex,finite)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |
| `complex` | numeric cell or constant | none | Unitless flag: 0 real, 1 complex. | Unitless flag: 0 real, 1 complex. |
| `finite` | numeric cell or constant | none | Unitless flag: 0 non-finite (chooses direct), 1 finite. | Unitless flag: 0 non-finite (chooses direct), 1 finite. |

**Result:** One numeric cell, in none. Unitless method code: 0 direct, 1 FFT, 2 overlap-add.

**Errors:** `#NUM!`: A length is zero or a flag is outside 0 to 1. Use positive lengths and valid flags. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CHOOSE_METHOD(4,2,0,1)
```

Printed:

```text
0
```

**Method:** It compares fixed operation estimates and chooses the least cost.

### `convolve_batch`

**In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `=CONV.CONVOLVE_BATCH(x,lens,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `lens` | numeric range or array constant | samples | Signal lengths in samples, positive 32-bit integers summing to x length. | Signal lengths in samples, positive 32-bit integers summing to x length. Each entry is a whole number from 1 to 4294967295. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Concatenated column in sample product units.

**Errors:** `#NUM!`: A sample range is empty, a record length is not positive, the record lengths do not sum to the sample count, or mode 2 has a kernel longer than a record. A required length can exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CONVOLVE_BATCH({1,2,3,4},{2,2},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 0.5, 1.5, 2.75, 1
```

**Method:** It applies automatic convolution separately to each record or lane.

### `convolve_axis`

**In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `=CONV.CONVOLVE_AXIS(x,shape,axis,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `shape` | numeric range or array constant | samples | Two positive 32-bit dimensions in samples, product equal to x length. | Two positive 32-bit dimensions in samples, product equal to x length. Each entry is a whole number from 1 to 4294967295. |
| `axis` | numeric cell or constant | none | Unitless axis code: 0 rows, 1 columns. | Unitless axis code: 0 rows, 1 columns. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in row order, in sample product units.

**Errors:** `#NUM!`: A sample range is empty, shape does not have two positive whole dimensions, their product differs from the sample count, axis is outside 0 to 1, or mode 2 has a kernel longer than a lane. A required length can exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CONVOLVE_AXIS({1,2,3,4},{2,2},1,{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 0.5, 1.5, 2.75, 1
```

**Method:** It applies automatic convolution separately to each record or lane.

### `correlate_batch`

**In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `=CONV.CORRELATE_BATCH(x,lens,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `lens` | numeric range or array constant | samples | Signal lengths in samples, positive 32-bit integers summing to x length. | Signal lengths in samples, positive 32-bit integers summing to x length. Each entry is a whole number from 1 to 4294967295. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Concatenated column in sample product units.

**Errors:** `#NUM!`: A sample range is empty, a record length is not positive, the record lengths do not sum to the sample count, or mode 2 has a kernel longer than a record. A required length can exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CORRELATE_BATCH({1,2,3,4},{2,2},{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1, 0.75, 2.5, 2
```

**Method:** It applies automatic correlation separately to each record or lane.

### `correlate_axis`

**In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `=CONV.CORRELATE_AXIS(x,shape,axis,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `shape` | numeric range or array constant | samples | Two positive 32-bit dimensions in samples, product equal to x length. | Two positive 32-bit dimensions in samples, product equal to x length. Each entry is a whole number from 1 to 4294967295. |
| `axis` | numeric cell or constant | none | Unitless axis code: 0 rows, 1 columns. | Unitless axis code: 0 rows, 1 columns. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in row order, in sample product units.

**Errors:** `#NUM!`: A sample range is empty, shape does not have two positive whole dimensions, their product differs from the sample count, axis is outside 0 to 1, or mode 2 has a kernel longer than a lane. A required length can exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CORRELATE_AXIS({1,2,3,4},{2,2},1,{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1, 0.75, 2.5, 2
```

**Method:** It applies automatic correlation separately to each record or lane.

### `overlap_save`

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `=CONV.OVERLAP_SAVE(x,k,block)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `block` | numeric cell or constant | samples | Block size in samples, integer 1..4294967295. | Block size in samples, integer 1..4294967295. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column of nx + nk - 1 samples, in sample product units.

**Errors:** `#NUM!`: A sample range is empty or a required length exceeds the supported limit. The block size must be a positive whole number. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OVERLAP_SAVE({1,2,3,4},{0.5,0.25},2)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It constructs a transform stream filter, processes the input, and flushes the tail.

### `direct_fir`

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `=CONV.DIRECT_FIR(x,k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column of nx + nk - 1 samples, in sample product units.

**Errors:** `#NUM!`: A sample range is empty or a required length exceeds the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.DIRECT_FIR({1,2,3,4},{0.5,0.25})
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It constructs a direct stream filter, processes the input, and flushes the tail.

### `wiener_deconvolve`

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**Call:** `=CONV.WIENER_DECONVOLVE(y,k,snr)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | none | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. Only numeric cells; omit blank and text cells. |
| `snr` | numeric cell or constant | none | Signal-to-noise ratio, finite and positive, unitless. | Signal-to-noise ratio, finite and positive, unitless. |

**Result:** A numeric spill column (a spill row with the XLL), in U. Estimated sample column.

**Errors:** `#NUM!`: The observations do not have a nonzero power-of-two length, the kernel is empty or longer than the observations, or a required length exceeds the supported limit. The ratio or strength must be finite and positive. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.WIENER_DECONVOLVE({1,2,3,4},{0.5,0.25},1)
```

Printed:

```text
0.510924369748, 1.12717086835, 1.65378151261, 1.5081232493
```

**Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.

### `wiener_deconvolve_nsr`

**In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

**Call:** `=CONV.WIENER_DECONVOLVE_NSR(y,k,nsr)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | none | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. Only numeric cells; omit blank and text cells. |
| `nsr` | numeric range or array constant | none | Unitless finite positive ratios, exactly y length. | Unitless finite positive ratios, exactly y length. |

**Result:** A numeric spill column (a spill row with the XLL), in U. Estimated sample column.

**Errors:** `#NUM!`: The observations do not have a nonzero power-of-two length, the kernel is empty or longer than the observations, or a required length exceeds the supported limit. The ratio or strength must be finite and positive. The ratio range must have one value per observation. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.WIENER_DECONVOLVE_NSR({1,2,3,4},{0.5,0.25},{1,1,1,1})
```

Printed:

```text
0.510924369748, 1.12717086835, 1.65378151261, 1.5081232493
```

**Method:** It applies a Wiener filter with one noise strength per frequency bin.

### `tikhonov_gcv`

**In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

**Call:** `=CONV.TIKHONOV_GCV(y,k,lambda)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | none | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. Only numeric cells; omit blank and text cells. |
| `lambda` | numeric cell or constant | squared kernel units (none for a unitless kernel) | Regularization parameter, finite and positive, in squared kernel units. | Regularization parameter, finite and positive, in squared kernel units. |

**Result:** One numeric cell, in squared observation units (U²). GCV score in squared observed sample units.

**Errors:** `#NUM!`: The observations do not have a nonzero power-of-two length, the kernel is empty or longer than the observations, or a required length exceeds the supported limit. The ratio or strength must be finite and positive. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.TIKHONOV_GCV({1,2,3,4},{0.5,0.25},1)
```

Printed:

```text
5.57946066169
```

**Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.

### `richardson_lucy`

**In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

**Call:** `=CONV.RICHARDSON_LUCY(y,k,iterations)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Nonempty finite nonnegative observed samples in row order. | Nonempty finite nonnegative observed samples in row order. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | none | Finite nonnegative kernel, positive sum, length 1..y length. | Finite nonnegative kernel, positive sum, length 1..y length. Only numeric cells; omit blank and text cells. |
| `iterations` | numeric cell or constant | none | Iteration count, unitless integer 1..4294967295. | Iteration count, unitless integer 1..4294967295. |

**Result:** A numeric spill column (a spill row with the XLL), in U. Estimated sample column.

**Errors:** `#NUM!`: A sample is negative or not finite, an input is empty, the kernel is longer than the observations, the kernel sum is not positive, or the iteration count is not a positive whole number. A work length can exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.RICHARDSON_LUCY({1,2,3,4},{0.5,0.25},2)
```

Printed:

```text
0.560804034922, 2.51063507893, 3.49307248015, 3.435488406
```

**Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite, convolve_u, correlate_u, fftconvolve_u, fftcorrelate_u, oaconvolve_u, oacorrelate_u, circular_convolve_u, circular_correlate_u, u_work_len, wiener_deconvolve_u, wiener_deconvolve_nsr_u, tikhonov_gcv_u

## Errors

| Failure | Excel cell | Hover message |
| --- | --- | --- |
| Core `invalid_input` (1), including domain checks | `#NUM!` | Argument name and reason |
| Core `no_value` (2), including a length overflow | `#NUM!` | `length` and reason |
| Wrapper `bad_call` (100), including a wrong numeric type | `#VALUE!` | Argument name (or `length`) and reason |

The runtime constructs `CustomFunctions.Error` with the mapped code and a message
of the form `input: reason`. Hover over an error cell to see that message.
For example, `CONV.FFT_LEN(0,2)` reports
`nx: expected integer 1..4294967295`. `#N/A` is reserved in the adapter and is
not emitted by the current status mapping. Exceptions unrelated to wrapper errors
propagate. An input outside a function's mathematical domain is an error, while
floating-point overflow in a numerical result can still yield infinity.

Clear blocked result cells if Excel shows `#SPILL!`. Fix the argument named in the hover message for `#NUM!` or `#VALUE!`. The XLL error differences are given in each function section and in its guide.

## Number types

All worksheet calls use real 64-bit floating-point numbers. There is no single-precision or complex sample option. Cost helpers can estimate work for complex data with the `complex` flag.
Lengths and counts are whole numbers stored in numeric cells. Office lengths must fit 1 to 4294967295. Derived lengths must also fit the 32-bit module. The 64-bit XLL uses its native length range, but Excel numbers cannot represent every whole number above 2^53 exactly.
For sample unit U and kernel unit V, filtering and matching give U·V. No time-spacing factor is applied. Recovery examples use a kernel with no unit.
Direct sums keep non-finite values local to outputs that use them. FFT and overlap-add fill the output with NaN for non-finite input. Automatic selection uses direct sums in that case. Arithmetic overflow can produce infinity without an error.

## Accuracy

The Node checks compare Office binding results with Rust core results for the same real double-precision test cases. The XLL harness compares exported functions with those results. These checks require identical output bits, including the supported NaN cases. The largest difference in these comparisons is zero.
These comparisons check that the binding preserves the core results. They do not give an error bound for every possible input.

## Release notes

The Excel add-ins have no registry release. Build them from this checkout.

Not in Excel yet: the JavaScript package has these members and Excel has no function for them. The Excel functions come in part 3 (CONV-FFT-BINDINGS-JAVASCRIPT-PYTHON-AND-EXCEL-3). The list `PENDING_EXCEL` in `excel/tests/lib/pending.ts` holds the same names, and a test fails when a listed name gets an Excel function.

- JavaScript members: `convolveExact`, `convolve3d`, `circularConvolve3d`, `tikhonovLcurve`, `outputLen3d`, `uWorkLen`, `u3WorkLen`, `exactScratchLen`.
- Raw operations: `convolve_exact`, `convolve_3d`, `circular_convolve_3d`, `tikhonov_lcurve`, `output_len_3d`, `u_work_len`, `u3_work_len`, `exact_scratch_len`.
- Raw uncertainty operations: `convolve_u`, `correlate_u`, `fftconvolve_u`, `fftcorrelate_u`, `oaconvolve_u`, `oacorrelate_u`, `circular_convolve_u`, `circular_correlate_u`, `wiener_deconvolve_u`, `wiener_deconvolve_nsr_u`, `tikhonov_gcv_u`, `tikhonov_lcurve_u`, `convolve_3d_u`.

Every function that Excel has today keeps its full replay of reference cases.

- Core 0.1.1 (2026-12-08): keeps the filtering, matching, streaming, and recovery API of 0.1.0.
- Core 0.1.0 (2026-12-07): adds direct, FFT, overlap-add, circular, automatic, and Wiener functions and length helpers. Excel uses real double precision.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-conv/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-conv/issues).

Not in this language: convolve_exact, exact_scratch_len, circular_convolve_3d, convolve_3d, convolve_3d_u, output_len_3d, u3_work_len, tikhonov_lcurve, tikhonov_lcurve_u

Reason: this language page does not wrap the exact-integer, three-dimensional and L-curve functions yet; they exist in the Rust library only.

## Technical notes

### How it works

`excel/manifest.xml` declares namespace `CONV` and a long-lived shared runtime
page, `excel/src/functions.html`. The page loads Office.js and `register.js`.
After Office is ready, registration fetches the wasm bytes, loads the JavaScript
wrapper, calls `setEngine`, installs the Office error adapter, and associates every
id with its TypeScript function.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the
`@customfunction` JSDoc in `excel/src/functions.ts`. The gate checks that the metadata
matches; never edit the generated file by hand. Excel uses it for names, parameter
help and scalar/matrix result shapes.

The TypeScript functions validate integer parameters, flatten ranges, call the
wrapper's `f64` methods and turn sample arrays into spill columns. The wrapper
calls `ricemath-conv-wasm`, which passes the work to the Rust core. See
[the wasm ABI and wrapper](https://github.com/ricemath/ricemath-conv/blob/main/docs/wasm.md) for the Rust bits and status record layout.
The core's caller-buffer implementation allocates nothing; the wasm boundary owns
its argument, result and working storage.

### Lint and tests

Host tools live outside the repository. Owner setup (not run by the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host prefix. The add-in has no runtime npm
dependency. Run `tools/gate.sh` from the repository root; its last line must be
`GATE GREEN`. Its Excel steps are:

- Check `functions.json` against the JSDoc with `functions-json --check`.
- Run `tsc --strict --noEmit` on the runtime and test files.
- Run typescript-eslint strict checks and Prettier on `excel/`.
- Validate the local manifest and its referenced resources with `check-manifest`.
- Run every `excel/tests/*.test.ts` under Node with the built wasm module and
  generated fixture results (`RICEMATH_CONV_WASM` and `RICEMATH_CONV_RESULTS`).
- Build the add-in with `node excel/tools/addin.mjs build target/excel/dist`.

The gate requires its listed build and lint tools. The gate never runs `npm install`
or the online manifest validation. Lint exceptions use only
`// eslint-disable-next-line <rule> -- <reason>`; the gate checks the syntax.
No exception is needed by the example or documentation tests.

The Node tests use `node:test` and need no Excel installation. `docs.test.ts`
compares the example output with the marked block below, reports the document line
for a difference, checks that the source block equals the example file, and checks
all metadata ids and required document sections. It also changes each output line
in memory to prove that differences fail without modifying this document.

### Checked example program

These are test numbers, not physical measurements. Formulas use comma argument
separators and horizontal array constants; adapt separators to the Excel locale.
The result column lists spilled values from top to bottom. Values are rounded to
12 significant digits with trailing zeros omitted. The hover column contains the
error message; successful cells have no hover entry.

Run from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_conv_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->

```text
formula	result	hover
=CONV.OUTPUT_LEN(5,3,2)	3
=CONV.CONVOLVE({1,2,3,4},{0.5,0.25},0)	0.5, 1.25, 2, 2.75, 1
=CONV.FFTCONVOLVE({1,2,3},{1,2},1)	1, 4, 7
=CONV.CIRCULAR_CONVOLVE({1,2,3,4},{1,1})	5, 3, 5, 7
=CONV.CHOOSE_METHOD(5,3,0,1)	0
=CONV.FFT_LEN(0,2)	#NUM!	nx: expected integer 1..4294967295
=CONV.WIENER_DECONVOLVE({1,2,3,4},{1},"x")	#VALUE!	call: expected number: snr
```

Source (`excel/examples/example.ts`):

```ts
// Example of docs/excel.md.
// Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/conv.js";
import { setEngine } from "../src/engine.ts";
import {
  choose_method,
  circular_convolve,
  convolve,
  fft_len,
  fftconvolve,
  output_len,
  wiener_deconvolve,
} from "../src/functions.ts";

/** Print one number with 12 significant digits, the same rule as printf %.12g. */
function digits(value: number): string {
  if (!Number.isFinite(value)) return String(value);
  const text = value.toPrecision(12);
  const marker = /e/i.exec(text);
  const trim = (body: string): string => body.replace(/(\.\d*?)0+$/u, "$1").replace(/\.$/u, "");
  if (!marker) return trim(text);
  return `${trim(text.slice(0, marker.index))}${text.slice(marker.index)}`;
}

function cells(value: number | number[][]): string {
  const flat = typeof value === "number" ? [value] : value.flat();
  return flat.map((item) => digits(item)).join(", ");
}

function line(formula: string, run: () => number | number[][]): void {
  try {
    process.stdout.write(`${formula}\t${cells(run())}\n`);
    return;
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    const found = /^(#[A-Z/]+!): (.*)$/u.exec(error.message);
    const code = found?.[1];
    const message = found?.[2];
    if (code === undefined || message === undefined) throw error;
    process.stdout.write(`${formula}\t${code}\t${message}\n`);
  }
}

const wasm = process.argv[2];
if (wasm === undefined) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(readFileSync(wasm)));
process.stdout.write("formula\tresult\thover\n");
line("=CONV.OUTPUT_LEN(5,3,2)", () => output_len(5, 3, 2));
line("=CONV.CONVOLVE({1,2,3,4},{0.5,0.25},0)", () => convolve([[1, 2, 3, 4]], [[0.5, 0.25]], 0));
line("=CONV.FFTCONVOLVE({1,2,3},{1,2},1)", () => fftconvolve([[1, 2, 3]], [[1, 2]], 1));
line("=CONV.CIRCULAR_CONVOLVE({1,2,3,4},{1,1})", () => circular_convolve([[1, 2, 3, 4]], [[1, 1]]));
line("=CONV.CHOOSE_METHOD(5,3,0,1)", () => choose_method(5, 3, 0, 1));
line("=CONV.FFT_LEN(0,2)", () => fft_len(0, 2));
// A text cell is not a number. The wrapper reports bad_call, which Excel shows as #VALUE!.
line('=CONV.WIENER_DECONVOLVE({1,2,3,4},{1},"x")', () =>
  wiener_deconvolve([[1, 2, 3, 4]], [[1]], "x" as unknown as number),
);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

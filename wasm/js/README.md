# @ricemath/conv, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conv/blob/main/vb/README.md)

This library helps a program work with a list of measurements.
It can smooth sudden changes in the list.
It can find where a known pattern best matches the measurements.
It can also estimate the original measurements after a known effect has spread them out.
For example, a program can smooth a room temperature record to make a daily trend easier to see.
People who write measurement, sound, and control programs can use it.

This package is the JavaScript and TypeScript way to use the library. It holds the calculation in a WebAssembly file (`conv.wasm`). The JavaScript code only moves numbers in and out. TypeScript types come with the package.

## Install

```sh
npm install @ricemath/conv
```

- Use Node 22 or later, or a browser that runs WebAssembly.
- The package is an ES module only. Use `import`, not `require`.
- Import line: `import { load, ConvError } from "@ricemath/conv";`

## Quick start

**Node, a result.** `load()` reads `conv.wasm` and gives you the module. The mode `0` is full: you get every output value.

```js
import { load } from "@ricemath/conv";

const m = await load();
console.log(JSON.stringify(m.f64.convolve([1, 2, 3], [1, 2], 0)));
console.log(m.f64.outputLen(5, 3, 2));
```

```text
[1,4,7,6]
3
```

**Node, an error.** A failed call throws a `ConvError`. Its `code` names the kind of error and its `input` names the argument.

```js
import { load, ConvError } from "@ricemath/conv";

const m = await load();
try {
  m.f64.fftLen(0, 2);
} catch (error) {
  if (!(error instanceof ConvError)) throw error;
  console.log(error.status, error.code, error.input, error.reason);
}
```

```text
1 invalid_input nx must not be 0
```

**Browser.** Call `load()` with no argument. It fetches the `conv.wasm` file that is next to `conv.js`. A bundler can move the file. Then fetch the file yourself and pass its bytes to `load`. You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from "@ricemath/conv";

const bytes = await (await fetch(new URL("./conv.wasm", import.meta.url))).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. The objects `f64` and `f32` have the same functions. Each function below is a member of `m.f64` and of `m.f32`. The module owns all work space, so you give only the inputs. The mode codes are `0` full, `1` same and `2` valid.

| Function | What it does |
| --- | --- |
| [`load`](#load) | Starts the module. |
| [`call`](#call) | Calls a function of the module by name. |
| [`convolve`](#convolve) | Combines nearby measurements with your chosen weights. |
| [`correlate`](#correlate) | Shows where a known pattern matches your measurements. |
| [`fftconvolve`](#fftconvolve) | Applies your filter to a whole signal with a fast transform. |
| [`fftcorrelate`](#fftcorrelate) | Compares a pattern with a whole signal with a fast transform. |
| [`oaconvolve`](#oaconvolve) | Filters a long record in smaller pieces. |
| [`oacorrelate`](#oacorrelate) | Searches a long record for a short pattern in smaller pieces. |
| [`convolveAuto`](#convolveauto) | Applies your filter and chooses how to do the work. |
| [`correlateAuto`](#correlateauto) | Finds pattern matches and chooses how to do the work. |
| [`circularConvolve`](#circularconvolve) | Filters a repeating record. |
| [`circularCorrelate`](#circularcorrelate) | Finds pattern matches in a repeating record. |
| [`circularConvolve2d`](#circularconvolve2d) | Filters a grid whose opposite edges join. |
| [`circularCorrelate2d`](#circularcorrelate2d) | Finds where a small pattern matches a repeating grid. |
| [`convolveBatch`](#convolvebatch) | Filters several separate records with one set of weights. |
| [`correlateBatch`](#correlatebatch) | Finds pattern matches in several separate records with one set of weights. |
| [`convolveAxis`](#convolveaxis) | Filters each row or column of a grid separately. |
| [`correlateAxis`](#correlateaxis) | Finds pattern matches in each row or column of a grid separately. |
| [`overlapSave`](#overlapsave) | Filters a complete record with the stream filter. |
| [`directFir`](#directfir) | Filters a complete record with the stream filter. |
| [`wienerDeconvolve`](#wienerdeconvolve) | Estimates a record before a known filter changed it. |
| [`wienerDeconvolveNsr`](#wienerdeconvolvensr) | Estimates a record before filtering with a different noise level for each frequency. |
| [`tikhonovGcv`](#tikhonovgcv) | Scores a smoothing setting for a blurred record. |
| [`richardsonLucy`](#richardsonlucy) | Estimates a nonnegative record before a known filter spread it out. |
| [`methodCost`](#methodcost) | Estimates how much arithmetic a filter method will need. |
| [`chooseMethod`](#choosemethod) | Suggests a filter method from the record and filter sizes. |
| [`outputLen`](#outputlen) | Tells you how much output space your chosen part of the result needs. |
| [`fftLen`](#fftlen) | Tells you how long a transform must be to filter the whole record. |
| [`fftScratchLen`](#fftscratchlen) | Tells you how much work space a whole-record transform needs. |
| [`oaBlockLen`](#oablocklen) | Tells you the transform size for filtering in smaller pieces. |
| [`oaScratchLen`](#oascratchlen) | Tells you how much work space piece-by-piece filtering needs. |
| [`streamScratchLen`](#streamscratchlen) | Tells you how much work space a stream filter needs. |
| [`wienerScratchLen`](#wienerscratchlen) | Tells you how much work space transform-based signal recovery needs. |
| [`tikhonovLcurve`](#tikhonovlcurve) | Picks the smoothing setting from the L-curve and recovers the record. |
| [`convolve3d`](#convolve3d) | Filters a three-dimensional block. |
| [`circularConvolve3d`](#circularconvolve3d) | Filters a three-dimensional block whose faces join. |
| [`outputLen3d`](#outputlen3d) | Tells you the output size of a three-dimensional filter. |
| [`uWorkLen`](#uworklen) | Tells you the work length of the uncertainty filters. |
| [`u3WorkLen`](#u3worklen) | Tells you the work length of the three-dimensional uncertainty filter. |
| [`exactScratchLen`](#exactscratchlen) | Tells you the work space of the exact integer convolution. |
| [`convolveExact`](#convolveexact) | Convolves whole numbers with no rounding. |
| [`upfirdnLen`](#upfirdnlen) | Tells you how many samples `upfirdn` gives. |
| [`upfirdn`](#upfirdn) | Up-samples, filters and down-samples a signal in one pass. |
| [`upfirdnU`](#upfirdnu) | Does `upfirdn` and also gives the uncertainty of each output. |
| [`resamplePolyLen`](#resamplepolylen) | Tells you how many samples `resamplePoly` gives. |
| [`kaiserFilterLen`](#kaiserfilterlen) | Tells you how many taps `kaiserLowpass` gives. |
| [`kaiserLowpass`](#kaiserlowpass) | Designs a low-pass filter with a Kaiser window for resampling. |
| [`resamplePoly`](#resamplepoly) | Changes the sample rate by the ratio `up / down` with your filter. |
| [`resamplePolyU`](#resamplepolyu) | Does `resamplePoly` and also gives the uncertainty of each output. |
| [`resamplePolyKaiser`](#resamplepolykaiser) | Changes the sample rate by `up / down` with a Kaiser filter that it designs. |
| [`resampleFourier`](#resamplefourier) | Changes a signal to `m` samples by cutting or padding its spectrum. |
| [`resampleFourierU`](#resamplefourieru) | Does `resampleFourier` and also gives the uncertainty of each output. |
| [`savgolCoeffsWorkLen`](#savgolcoeffsworklen) | Tells you the work length for `savgolCoeffs`. |
| [`savgolFilterWorkLen`](#savgolfilterworklen) | Tells you the work length for `savgolFilter`. |
| [`savgolCoeffs`](#savgolcoeffs) | Gives the Savitzky-Golay weights for smoothing or for a derivative. |
| [`savgolFilter`](#savgolfilter) | Smooths a signal, or takes its derivative, with a Savitzky-Golay filter. |
| [`savgolFilterU`](#savgolfilteru) | Does `savgolFilter` and also gives the uncertainty of each output. |
| [`gaussianKernelLen`](#gaussiankernellen) | Tells you how many taps `gaussianKernel` gives. |
| [`gaussianKernel`](#gaussiankernel) | Gives the weights of a Gaussian filter or of its first or second derivative. |
| [`gaussianFilter1d`](#gaussianfilter1d) | Smooths a signal with a Gaussian filter. |
| [`gaussianFilter1dU`](#gaussianfilter1du) | Does `gaussianFilter1d` and also gives the uncertainty of each output. |
| [`gaussianFilter2d`](#gaussianfilter2d) | Smooths a grid with a Gaussian filter along each axis. |
| [`gaussianFilter3d`](#gaussianfilter3d) | Smooths a block with a Gaussian filter along each axis. |

Uncertainty: read [Uncertainty](#uncertainty) below the function sections for `stdDev`, independence and propagation.

### `load`

- **In plain words:** Starts the module. Call it once, then use the result for all other calls.

- **Call:** `load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<ConvModule>`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `source` | `ArrayBuffer`, `ArrayBufferView` or `WebAssembly.Module` | none | The module bytes. With no value, `load` reads the `conv.wasm` file next to `conv.js`. | optional |
- **Result:** `Promise<ConvModule>`. The fields are `version` (`string`), `exports` (the raw `WebAssembly.Exports`), `functionNames` (`readonly string[]`), `f64` and `f32` (`Functions`).
- **Errors:** It rejects when the bytes are not a valid module. Check that the file is the `conv.wasm` of the same package version.
- **Example:**

```js
console.log(m.version);
```

```text
0.1.2
```

- **Method:** It compiles and starts the WebAssembly module and finds each function number by name.

### `call`

- **In plain words:** Calls a function of the module by its name. Use it only when you need the raw call; the named functions are easier to use.

- **Call:** `m.f64.call(name: string, args: ArrayLike<number>): number[]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `name` | `string` | none | A module function name with underscores, as in `m.functionNames`. | must be in `functionNames` |
  | `args` | `ArrayLike<number>` | none | The flat list of arguments of the module call. | the count must match the function |
- **Result:** `number[]`. The values that the module call returns.
- **Errors:** `bad_call` (status 100) for an unknown name or a wrong argument count. Use a name from `m.functionNames` and the right count.
- **Example:**

```js
console.log(JSON.stringify(m.f64.call("fft_len", [3, 2])));
```

```text
[4]
```

- **Method:** It maps the name to a function number and copies the arguments into the module.

### `convolve`

- **In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

- **Call:** `m.f64.convolve(x, k, mode)`. TypeScript: `convolve(x: Samples, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Gives the number of values in the result, for the chosen mode.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.convolve([1, 2, 3], [1, 2], 0)));
```

```text
[1,4,7,6]
```

- **Method:** It sums weighted input samples in increasing kernel order.
- **Single precision:** `m.f32.convolve` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `correlate`

- **In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

- **Call:** `m.f64.correlate(x, k, mode)`. TypeScript: `correlate(x: Samples, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Gives the number of values in the result, for the chosen mode.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.correlate([1, 2, 3], [0, 1], 1)));
```

```text
[1,2,3]
```

- **Method:** It uses direct sums with the reversed conjugate kernel.
- **Single precision:** `m.f32.correlate` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `fftconvolve`

- **In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

- **Call:** `m.f64.fftconvolve(x, k, mode)`. TypeScript: `fftconvolve(x: Samples, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Gives the number of values in the result, for the chosen mode.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.fftconvolve([1, 2, 3], [1, 2], 0)));
```

```text
[1,4,7,6]
```

- **Method:** It pads both inputs with zeros and uses FFT multiplication.
- **Single precision:** `m.f32.fftconvolve` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `fftcorrelate`

- **In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

- **Call:** `m.f64.fftcorrelate(x, k, mode)`. TypeScript: `fftcorrelate(x: Samples, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Gives the number of values in the result, for the chosen mode.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.fftcorrelate([1, 2, 3], [0, 1], 1)));
```

```text
[1,2,3]
```

- **Method:** It uses FFT multiplication with the reversed conjugate kernel.
- **Single precision:** `m.f32.fftcorrelate` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `oaconvolve`

- **In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

- **Call:** `m.f64.oaconvolve(x, k, mode)`. TypeScript: `oaconvolve(x: Samples, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Gives the number of values in the result, for the chosen mode.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.oaconvolve([1, 2, 3], [1, 2], 0)));
```

```text
[1,4,7,6]
```

- **Method:** It transforms blocks and adds their shared output parts.
- **Single precision:** `m.f32.oaconvolve` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `oacorrelate`

- **In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

- **Call:** `m.f64.oacorrelate(x, k, mode)`. TypeScript: `oacorrelate(x: Samples, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Gives the number of values in the result, for the chosen mode.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.oacorrelate([1, 2, 3], [0, 1], 1)));
```

```text
[1,2,3]
```

- **Method:** It uses overlap-add with the reversed conjugate kernel.
- **Single precision:** `m.f32.oacorrelate` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `convolveAuto`

- **In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

- **Call:** `m.f64.convolveAuto(x, k, mode)`. TypeScript: `convolveAuto(x: Samples, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Gives the number of values in the result, for the chosen mode.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.convolveAuto([1, 2, 3], [1, 2], 0)));
```

```text
[1,4,7,6]
```

- **Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.
- **Single precision:** `m.f32.convolveAuto` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `correlateAuto`

- **In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

- **Call:** `m.f64.correlateAuto(x, k, mode)`. TypeScript: `correlateAuto(x: Samples, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Gives the number of values in the result, for the chosen mode.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.correlateAuto([1, 2, 3], [0, 1], 1)));
```

```text
[1,2,3]
```

- **Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.
- **Single precision:** `m.f32.correlateAuto` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `circularConvolve`

- **In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

- **Call:** `m.f64.circularConvolve(x, k)`. TypeScript: `circularConvolve(x: Samples, k: Samples): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | nonempty and no longer than `x`; at most 16777216 values |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes and returns `x.length` samples in signal units times weight units.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, the kernel is longer than the signal, or output space is too short. Correct the argument that `error.input` names.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.circularConvolve([1, 2, 3, 4], [1, 1])));
```

```text
[5,3,5,7]
```

- **Method:** It sums wrapped input positions in kernel order.
- **Single precision:** `m.f32.circularConvolve` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `circularCorrelate`

- **In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

- **Call:** `m.f64.circularCorrelate(x, k)`. TypeScript: `circularCorrelate(x: Samples, k: Samples): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | nonempty and no longer than `x`; at most 16777216 values |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes and returns `x.length` samples in signal units times weight units.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, the kernel is longer than the signal, or output space is too short. Correct the argument that `error.input` names.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.circularCorrelate([1, 2, 3, 4], [1, 1])));
```

```text
[3,5,7,5]
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.
- **Single precision:** `m.f32.circularCorrelate` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `circularConvolve2d`

- **In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

- **Call:** `m.f64.circularConvolve2d(x, rows, k, k_rows)`. TypeScript: `circularConvolve2d(x: Samples, rows: number, k: Samples, k_rows: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | nonempty row-major grid in signal units | sample values are not restricted; at most 16777216 values |
  | `rows` | `number` | none | signal row count | positive and divides `x.length` exactly |
  | `k` | `ArrayLike<number>` | weight unit | nonempty row-major weights in weight units | each grid dimension must fit inside the corresponding signal dimension; at most 16777216 values |
  | `k_rows` | `number` | none | kernel row count | positive and divides `k.length` exactly |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes and returns `x.length` samples in signal units times weight units.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.circularConvolve2d([1, 2, 3, 4], 2, [1, 1], 1)));
```

```text
[3,3,7,7]
```

- **Method:** It sums wrapped input positions in kernel order.
- **Single precision:** `m.f32.circularConvolve2d` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `circularCorrelate2d`

- **In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

- **Call:** `m.f64.circularCorrelate2d(x, rows, k, k_rows)`. TypeScript: `circularCorrelate2d(x: Samples, rows: number, k: Samples, k_rows: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | nonempty row-major grid in signal units | sample values are not restricted; at most 16777216 values |
  | `rows` | `number` | none | signal row count | positive and divides `x.length` exactly |
  | `k` | `ArrayLike<number>` | weight unit | nonempty row-major weights in weight units | each grid dimension must fit inside the corresponding signal dimension; at most 16777216 values |
  | `k_rows` | `number` | none | kernel row count | positive and divides `k.length` exactly |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes and returns `x.length` samples in signal units times weight units.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.circularCorrelate2d([1, 2, 3, 4], 2, [1, 1], 1)));
```

```text
[3,3,7,7]
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.
- **Single precision:** `m.f32.circularCorrelate2d` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `convolveBatch`

- **In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

- **Call:** `m.f64.convolveBatch(x, lens, k, mode)`. TypeScript: `convolveBatch(x: Samples, lens: Samples, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `lens` | `ArrayLike<number>` | none | sample counts for consecutive records within `x` | nonempty, all positive, with a checked sum equal to `x.length`; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes each record result in record order and returns their total sample count.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.length` or overflows; the kernel is too long for any record in `Valid`. A required output or scratch length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.convolveBatch([1, 2, 3, 4, 5], [2, 3], [1, 1], 0)));
```

```text
[1,3,2,3,7,9,5]
```

- **Method:** It applies automatic convolution separately to each record or lane.
- **Single precision:** `m.f32.convolveBatch` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `correlateBatch`

- **In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

- **Call:** `m.f64.correlateBatch(x, lens, k, mode)`. TypeScript: `correlateBatch(x: Samples, lens: Samples, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `lens` | `ArrayLike<number>` | none | sample counts for consecutive records within `x` | nonempty, all positive, with a checked sum equal to `x.length`; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes each record result in record order and returns their total sample count.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.length` or overflows; the kernel is too long for any record in `Valid`. A required output or scratch length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.correlateBatch([1, 2, 3, 4, 5], [2, 3], [1, 1], 0)));
```

```text
[1,3,2,3,7,9,5]
```

- **Method:** It applies automatic correlation separately to each record or lane.
- **Single precision:** `m.f32.correlateBatch` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `convolveAxis`

- **In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:** `m.f64.convolveAxis(x, rows, cols, axis, k, mode)`. TypeScript: `convolveAxis(x: Samples, rows: number, cols: number, axis: number, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `rows` | `number` | none | number of rows of the 2-D array | a whole number, zero or more |
  | `cols` | `number` | none | number of columns of the 2-D array | a whole number, zero or more |
  | `axis` | `number` | none | `0` for columns or `1` for rows | none stated |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.length` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`. A required buffer length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.convolveAxis([1, 2, 3, 4, 5, 6], 2, 3, 1, [1, 1], 0)));
```

```text
[1,3,5,3,4,9,11,6]
```

- **Method:** It applies automatic convolution separately to each record or lane.
- **Single precision:** `m.f32.convolveAxis` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `correlateAxis`

- **In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:** `m.f64.correlateAxis(x, rows, cols, axis, k, mode)`. TypeScript: `correlateAxis(x: Samples, rows: number, cols: number, axis: number, k: Samples, mode: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `rows` | `number` | none | number of rows of the 2-D array | a whole number, zero or more |
  | `cols` | `number` | none | number of columns of the 2-D array | a whole number, zero or more |
  | `axis` | `number` | none | `0` for columns or `1` for rows | none stated |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `k.length <= x.length` |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.length` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`. A required buffer length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.correlateAxis([1, 2, 3, 4, 5, 6], 2, 3, 1, [1, 1], 0)));
```

```text
[1,3,5,3,4,9,11,6]
```

- **Method:** It applies automatic correlation separately to each record or lane.
- **Single precision:** `m.f32.correlateAxis` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `overlapSave`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:** `m.f64.overlapSave(x, k, block)`. TypeScript: `overlapSave(x: Samples, k: Samples, block: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
  | `block` | `number` | none | input group length in samples | at least 1 |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes and returns `x.length + k.length - 1` samples and resets history.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.overlapSave([1, 2, 3, 4, 5, 6], [1, 1], 4)));
```

```text
[1.0000000000000002,2.9999999999999996,4.999999999999999,7,9,11,6]
```

- **Method:** It constructs a transform stream filter, processes the input, and flushes the tail.
- **Single precision:** `m.f32.overlapSave` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `directFir`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:** `m.f64.directFir(x, k)`. TypeScript: `directFir(x: Samples, k: Samples): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples in signal units | at least one sample; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | weight unit | weights in weight units | at least one weight; sample values are not restricted; at most 16777216 values |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes and returns `x.length + k.length - 1` samples and resets history.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: An input is empty, history has the wrong length, or output space is too short. A required length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.directFir([1, 2, 3], [1, 1])));
```

```text
[1,3,5,3]
```

- **Method:** It constructs a direct stream filter, processes the input, and flushes the tail.
- **Single precision:** `m.f32.directFir` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `wienerDeconvolve`

- **In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

- **Call:** `m.f64.wienerDeconvolve(y, k, snr)`. TypeScript: `wienerDeconvolve(y: Samples, k: Samples, snr: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `ArrayLike<number>` | signal unit | observations in signal units | length is a nonzero power of two; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | none | weights with no unit | between 1 and `y.length` elements; sample values are not restricted; at most 16777216 values |
  | `snr` | `number` | none | signal-to-noise power ratio | no unit; finite and greater than zero |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes and returns `y.length` estimated samples in signal units; the model joins the end to the start.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations. The supplied strength or ratio must meet the stated range. Scratch length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.wienerDeconvolve([1, 2, 1, 0], [1, 0.5], 100)));
```

```text
[1.060542210984689,1.4573676078100857,0.26689141733389526,-0.12993397949150154]
```

- **Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.
- **Single precision:** `m.f32.wienerDeconvolve` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `wienerDeconvolveNsr`

- **In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

- **Call:** `m.f64.wienerDeconvolveNsr(y, k, nsr)`. TypeScript: `wienerDeconvolveNsr(y: Samples, k: Samples, nsr: Samples): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `ArrayLike<number>` | signal unit | observations in signal units | length is a nonzero power of two; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | none | weights with no unit | between 1 and `y.length` elements; sample values are not restricted; at most 16777216 values |
  | `nsr` | `ArrayLike<number>` | none | noise-to-signal power ratios | no unit; exactly `y.length` finite positive values in FFT bin order; at most 16777216 values |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes and returns `y.length` estimated samples in signal units; the model joins the end to the start.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.wienerDeconvolveNsr([1, 2, 1, 0], [1, 0.5], [0.01, 0.01, 0.01, 0.01])));
```

```text
[1.060542210984689,1.4573676078100857,0.26689141733389526,-0.12993397949150154]
```

- **Method:** It applies a Wiener filter with one noise strength per frequency bin.
- **Single precision:** `m.f32.wienerDeconvolveNsr` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `tikhonovGcv`

- **In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

- **Call:** `m.f64.tikhonovGcv(y, k, lambda)`. TypeScript: `tikhonovGcv(y: Samples, k: Samples, lambda: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `ArrayLike<number>` | signal unit | observations in signal units | length is a nonzero power of two; sample values are not restricted; at most 16777216 values |
  | `k` | `ArrayLike<number>` | none | weights with no unit | between 1 and `y.length` elements; sample values are not restricted; at most 16777216 values |
  | `lambda` | `number` | none | smoothing strength | no unit; finite and greater than zero |
- **Result:** `number`. Returns one GCV score in squared observation units (squared signal units); smaller scores indicate a better setting by this rule.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations. The supplied strength or ratio must meet the stated range. Scratch length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.tikhonovGcv([1, 2, 1, 0], [1, 0.5], 0.1)));
```

```text
0.32104480758716547
```

- **Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.
- **Single precision:** `m.f32.tikhonovGcv` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `richardsonLucy`

- **In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

- **Call:** `m.f64.richardsonLucy(y, k, iterations)`. TypeScript: `richardsonLucy(y: Samples, k: Samples, iterations: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `ArrayLike<number>` | signal unit | real `f32` or `f64` samples in signal units | nonempty, finite, and nonnegative; at most 16777216 values |
  | `k` | `ArrayLike<number>` | none | real weights with no unit | nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero; at most 16777216 values |
  | `iterations` | `number` | none | correction count | at least 1; no unit |
- **Result:** `number[]`. A new array of numbers that does not use module memory. Writes and returns `y.length` estimated samples in signal units for a circular filter model.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero. Work length can exceed `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.richardsonLucy([1, 2, 1, 0], [0.5, 0.5], 5)));
```

```text
[2.0147423772301374,1.9681580670523384,0.017099555717524115,0]
```

- **Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.
- **Single precision:** `m.f32.richardsonLucy` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `methodCost`

- **In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

- **Call:** `m.f64.methodCost(method, nx, nk, complex)`. TypeScript: `methodCost(method: number, nx: number, nk: number, complex: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `method` | `number` | none | `Direct`, `Fft`, or `OverlapAdd` | no unit |
  | `nx` | `number` | none | signal length in samples | 1 to `the largest safe integer::MAX` |
  | `nk` | `number` | none | kernel length in samples | 1 to `the largest safe integer::MAX` |
  | `complex` | `number` | none | true for complex samples, false for real samples | no unit |
- **Result:** `number`. Returns an estimated real-operation count, capped at `the largest safe integer::MAX`; it is not a time in seconds.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: Either input length is zero, or the selected transform method needs a transform length that exceeds `the largest safe integer`. Direct counts saturate without failure. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.methodCost(0, 100, 10, 0)));
```

```text
2000
```

- **Method:** It counts operations with a fixed cost model.
- **Single precision:** `m.f32.methodCost` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `chooseMethod`

- **In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

- **Call:** `m.f64.chooseMethod(nx, nk, complex, finite)`. TypeScript: `chooseMethod(nx: number, nk: number, complex: number, finite: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `number` | none | signal length in samples | 1 to `the largest safe integer::MAX` |
  | `nk` | `number` | none | kernel length in samples | 1 to `the largest safe integer::MAX` |
  | `complex` | `number` | none | true for complex samples, false for real samples | no unit |
  | `finite` | `number` | none | true only when all input samples are finite | no unit |
- **Result:** `number`. Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: Either input length is zero; unavailable transform sizes are skipped. Correct the argument that `error.input` names.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.chooseMethod(100, 10, 0, 1)));
```

```text
0
```

- **Method:** It compares fixed operation estimates and chooses the least cost.
- **Single precision:** `m.f32.chooseMethod` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `outputLen`

- **In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

- **Call:** `m.f64.outputLen(nx, nk, mode)`. TypeScript: `outputLen(nx: number, nk: number, mode: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `number` | none | signal length in samples | 1 to `the largest safe integer::MAX` |
  | `nk` | `number` | none | kernel length in samples | 1 to `the largest safe integer::MAX` |
  | `mode` | `number` | none | Mode code: `0` full, `1` same, `2` valid. | `0`, `1` or `2` |
- **Result:** `number`. Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: Either length is zero, Valid has `nk > nx`, or the Full length exceeds `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.outputLen(5, 3, 2)));
```

```text
3
```

- **Method:** It selects the requested output window with checked integer arithmetic.
- **Single precision:** `m.f32.outputLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `fftLen`

- **In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

- **Call:** `m.f64.fftLen(nx, nk)`. TypeScript: `fftLen(nx: number, nk: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `number` | none | signal length in samples | 1 to `the largest safe integer::MAX` |
  | `nk` | `number` | none | kernel length in samples | 1 to `the largest safe integer::MAX` |
- **Result:** `number`. Returns the smallest power of two at least `nx + nk - 1`, in samples.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: Either length is zero or the full length or its next power of two exceeds `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.fftLen(3, 2)));
```

```text
4
```

- **Method:** It rounds the full output length up to a power of two.
- **Single precision:** `m.f32.fftLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `fftScratchLen`

- **In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

- **Call:** `m.f64.fftScratchLen(nx, nk)`. TypeScript: `fftScratchLen(nx: number, nk: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `number` | none | signal length in samples | 1 to `the largest safe integer::MAX` |
  | `nk` | `number` | none | kernel length in samples | 1 to `the largest safe integer::MAX` |
- **Result:** `number`. Returns `2 * L + L / 2` complex elements, where `L = fftLen(nx, nk)`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: Either length is zero or the transform or work length exceeds `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.fftScratchLen(3, 2)));
```

```text
10
```

- **Method:** It counts two transform buffers and their shared rotation factors.
- **Single precision:** `m.f32.fftScratchLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `oaBlockLen`

- **In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

- **Call:** `m.f64.oaBlockLen(nx, nk)`. TypeScript: `oaBlockLen(nx: number, nk: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `number` | none | signal length in samples | 1 to `the largest safe integer::MAX` |
  | `nk` | `number` | none | kernel length in samples | 1 to `the largest safe integer::MAX` |
- **Result:** `number`. Returns an FFT length `N` in samples. It is the smaller of `fftLen(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: Either length is zero or the full transform length exceeds `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.oaBlockLen(100, 10)));
```

```text
128
```

- **Method:** It chooses a power-of-two transform length from the kernel size and full length.
- **Single precision:** `m.f32.oaBlockLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `oaScratchLen`

- **In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

- **Call:** `m.f64.oaScratchLen(nx, nk)`. TypeScript: `oaScratchLen(nx: number, nk: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `number` | none | signal length in samples | 1 to `the largest safe integer::MAX` |
  | `nk` | `number` | none | kernel length in samples | 1 to `the largest safe integer::MAX` |
- **Result:** `number`. Returns `2 * N + N / 2` complex elements, where `N = oaBlockLen(nx, nk)`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: Either length is zero or a required transform or work length exceeds `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.oaScratchLen(100, 10)));
```

```text
320
```

- **Method:** It counts the overlap-add transform buffers and rotation factors.
- **Single precision:** `m.f32.oaScratchLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `streamScratchLen`

- **In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

- **Call:** `m.f64.streamScratchLen(nk, block)`. TypeScript: `streamScratchLen(nk: number, block: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nk` | `number` | none | kernel length in samples | at least 1 |
  | `block` | `number` | none | maximum group length in samples | at least 1 |
- **Result:** `number`. Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: Either input is zero or a required length exceeds `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.streamScratchLen(3, 4)));
```

```text
20
```

- **Method:** It rounds the combined group and history length up and counts transform work space.
- **Single precision:** `m.f32.streamScratchLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `wienerScratchLen`

- **In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

- **Call:** `m.f64.wienerScratchLen(ny)`. TypeScript: `wienerScratchLen(ny: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ny` | `number` | none | observed signal length in samples | a nonzero power of two |
- **Result:** `number`. Returns `2 * ny + ny / 2` complex elements.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when: The length is zero, is not a power of two, or the work length exceeds `the largest safe integer`. Correct the argument that `error.input` names.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong, the mode, flag or index is not valid, or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(JSON.stringify(m.f64.wienerScratchLen(8)));
```

```text
20
```

- **Method:** It counts two transform buffers and rotation factors.
- **Single precision:** `m.f32.wienerScratchLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `tikhonovLcurve`

- **In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

- **Call:** `m.f64.tikhonovLcurve(y, k)` or `m.f64.tikhonovLcurve(y, k, { stdDev })`. TypeScript: `tikhonovLcurve(y: Samples, k: Samples, u?: StdDevOptions)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `number[]` | signal unit | observed signal | power-of-two length |
  | `k` | `number[]` | none | kernel | not longer than `y` |
  | `stdDev` | `number` or `number[]` | signal unit | optional standard uncertainty of each `y` sample | finite, not negative, one value or one per sample |
- **Result:** `{ lambda, value }`; with `stdDev` also `stdDev`, the standard uncertainty of each value (independent sample errors, first-derivative propagation; `lambda` is held fixed).
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an argument is not valid, the L-curve has no corner, or `std_dev` is negative, not finite or of the wrong length. Read `error.input`.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
const y = Array.from({ length: 64 }, (_, i) => Math.sin(i / 5) + 0.05 * Math.sin(i * 2.7));
const r = m.f64.tikhonovLcurve(y, [0.5, 0.25, 0.125], { stdDev: 0.1 });
console.log(r.value.length, r.lambda > 0, r.stdDev.length);
```

```text
64 true 64
```

- **Method:** It scans `lambda`, takes the corner of the L-curve, then runs the Wiener filter with `snr = 1 / lambda`.
- **Single precision:** `m.f32.tikhonovLcurve` takes the same arguments.

### `convolve3d`

- **In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

- **Call:** `m.f64.convolve3d(x, shape, k, kShape, mode)` or with `{ stdDev, stdDevK }` as a sixth argument. TypeScript: `convolve3d(x, shape, k, kShape, mode, u?)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x`, `k` | `number[]` | sample unit | row-major blocks | length equals the product of the shape |
  | `shape`, `kShape` | `number[3]` | samples | the three dimensions | each at least 1 |
  | `mode` | `number` | none | `0` full, `1` same, `2` valid | 0, 1 or 2 |
  | `stdDev`, `stdDevK` | `number` or `number[]` | sample unit | optional standard uncertainties of `x` and `k` | finite, not negative, one value or one per sample |
- **Result:** `number[]` in row-major order; with options `{ value, stdDev }`. The errors of the samples are independent; the product terms add in variance.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when a shape does not match the length, or `std_dev` or `std_dev_k` is not valid. Read `error.input`.
  - `no_value` (status 2) when a length is too large to calculate. Use smaller blocks.
  - `bad_call` (status 100) when the argument count is wrong or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
const r = m.f64.convolve3d([1, 2, 3, 4, 5, 6, 7, 8], [2, 2, 2], [1], [1, 1, 1], 0, { stdDev: 0.1 });
console.log(r.value.join(","), r.stdDev[0].toFixed(4));
```

```text
1,2,3,4,5,6,7,8 0.1000
```

- **Method:** It sums the products of every kernel position; the variance is the sum of `k² sx² + x² sk² + sx² sk²` over the same products.
- **Single precision:** `m.f32.convolve3d` takes the same arguments.

### `circularConvolve3d`

- **In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

- **Call:** `m.f64.circularConvolve3d(x, shape, k, kShape)`. TypeScript: `circularConvolve3d(x, shape, k, kShape): number[]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x`, `k` | `number[]` | sample unit | row-major blocks | length equals the product of the shape |
  | `shape`, `kShape` | `number[3]` | samples | the three dimensions | `kShape` not larger than `shape` |
- **Result:** `number[]` with the length of `x`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when a shape does not match the length. Read `error.input`.
  - `no_value` (status 2) when a length is too large to calculate. Use smaller blocks.
  - `bad_call` (status 100) when the argument count is wrong or a list has more than 16777216 values. Fix the call.
- **Example:**

```js
console.log(m.f64.circularConvolve3d([1, 2, 3, 4, 5, 6, 7, 8], [2, 2, 2], [1], [1, 1, 1]).join(","));
```

```text
1,2,3,4,5,6,7,8
```

- **Method:** It wraps each index around its axis.
- **Single precision:** `m.f32.circularConvolve3d` takes the same arguments.

### `outputLen3d`

- **In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

- **Call:** `m.f64.outputLen3d(shape, kShape, mode)`. TypeScript: `outputLen3d(shape, kShape, mode): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `shape`, `kShape` | `number[3]` | samples | the three dimensions | each at least 1 |
  | `mode` | `number` | none | `0` full, `1` same, `2` valid | 0, 1 or 2 |
- **Result:** `number`, the sample count.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when a shape is not valid. Read `error.input`.
  - `no_value` (status 2) when a length is too large to calculate. Use smaller blocks.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
console.log(m.f64.outputLen3d([2, 2, 2], [1, 1, 3], 0));
```

```text
16
```

- **Method:** It multiplies the output size of each axis.
- **Single precision:** `m.f32.outputLen3d` takes the same arguments.

### `uWorkLen`

- **In plain words:** Gives the size of the work space that the `_u` functions need.

- **Call:** `m.f64.uWorkLen(nx, nk, mode)`. TypeScript: `uWorkLen(nx, nk, mode): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx`, `nk` | `number` | samples | signal and kernel lengths | at least 1 |
  | `mode` | `number` | none | `0` full, `1` same, `2` valid | 0, 1 or 2 |
- **Result:** `number`, `2 * nx + 2 * nk + output length` values.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when a length is zero or the kernel is longer in valid mode. Read `error.input`.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong or the mode is not valid. Fix the call.
- **Example:**

```js
console.log(m.f64.uWorkLen(8, 3, 0));
```

```text
32
```

- **Method:** It adds the squared signal, the squared kernel and one output staging area.
- **Single precision:** `m.f32.uWorkLen` takes the same arguments.

### `u3WorkLen`

- **In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

- **Call:** `m.f64.u3WorkLen(shape, kShape, mode)`. TypeScript: `u3WorkLen(shape, kShape, mode): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `shape`, `kShape` | `number[3]` | samples | the three dimensions | each at least 1 |
  | `mode` | `number` | none | `0` full, `1` same, `2` valid | 0, 1 or 2 |
- **Result:** `number`, `2 * nx + 2 * nk + output length` values.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when a shape is not valid. Read `error.input`.
  - `no_value` (status 2) when a length is too large to calculate. Use smaller blocks.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
console.log(m.f64.u3WorkLen([2, 2, 2], [1, 1, 3], 0));
```

```text
38
```

- **Method:** It adds the squared block, the squared kernel and one output staging area.
- **Single precision:** `m.f32.u3WorkLen` takes the same arguments.

### `exactScratchLen`

- **In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

- **Call:** `m.f64.exactScratchLen(nx, nk)`. TypeScript: `exactScratchLen(nx, nk): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx`, `nk` | `number` | samples | signal and kernel lengths | at least 1 |
- **Result:** `number`, the word count (0 when the direct method is used).
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when a length is zero. Read `error.input`.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
console.log(m.f64.exactScratchLen(3, 2));
```

```text
0
```

- **Method:** It sizes the transform buffers of the exact method.
- **Single precision:** `m.f32.exactScratchLen` gives the same value.

### `convolveExact`

- **In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

- **Call:** `m.f64.convolveExact(x, k)`. TypeScript: `convolveExact(x, k): bigint[]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x`, `k` | `number[]` or `bigint[]` | whole numbers | signal and kernel | each value an integer of at most 2^53 in magnitude; not empty |
- **Result:** `bigint[]` of length `x.length + k.length - 1`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when a list is empty. Read `error.input`.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when a value is not an exact integer up to 2^53, or the argument count is wrong. Fix the call.
- **Example:**

```js
console.log(m.f64.convolveExact([1, 2, 3], [4, -5]).join(","));
```

```text
4,3,2,-15
```

- **Method:** It computes in whole numbers modulo `2^128`, with a size check first.
- **Single precision:** `m.f32.convolveExact` gives the same values.

### `upfirdnLen`

- **In plain words:** Tells you how many samples `upfirdn` writes.

- **Call:** `m.f64.upfirdnLen(nx, nh, up, down)`. TypeScript: `upfirdnLen(nx: number, nh: number, up: number, down: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `number` | samples | signal length | at least 1 |
  | `nh` | `number` | samples | filter length | at least 1 |
  | `up` | `number` | none | up-sampling factor | whole number, at least 1 |
  | `down` | `number` | none | down-sampling factor | whole number, at least 1 |
- **Result:** `number`. The number of output samples.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
console.log(m.f64.upfirdnLen(3, 3, 2, 3));
```

```text
3
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.upfirdnLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `upfirdn`

- **In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

- **Call:** `m.f64.upfirdn(x, h, up, down)`. TypeScript: `upfirdn(x: Samples, h: Samples, up: number, down: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `h` | `ArrayLike<number>` | weight unit | filter taps; odd length for the resampling filters | at least one tap |
  | `up` | `number` | none | up-sampling factor | whole number, at least 1 |
  | `down` | `number` | none | down-sampling factor | whole number, at least 1 |
- **Result:** `number[]`. The filtered, resampled samples.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.upfirdn([1,2,3], [1,1], 2, 1);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[1,1,2,2,3,3]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.upfirdn` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `upfirdnU`

- **In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

- **Call:** `m.f64.upfirdnU(x, h, sd, up, down)`. TypeScript: `upfirdnU(x: Samples, h: Samples, sd: Samples, up: number, down: number): WithStdDev`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `h` | `ArrayLike<number>` | weight unit | filter taps; odd length for the resampling filters | at least one tap |
  | `sd` | `ArrayLike<number>` | signal unit | standard uncertainty of each sample | same length as `x`; finite, not negative |
  | `up` | `number` | none | up-sampling factor | whole number, at least 1 |
  | `down` | `number` | none | down-sampling factor | whole number, at least 1 |
- **Result:** `WithStdDev`. `{ value, stdDev }`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.upfirdnU([1,2,3], [1,1], [0.1,0.1,0.1], 2, 1);
console.log(JSON.stringify(Array.from(r.stdDev, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[0.1,0.1,0.1,0.1,0.1,0.1]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.upfirdnU` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `resamplePolyLen`

- **In plain words:** Tells you how many samples the polyphase resampler writes.

- **Call:** `m.f64.resamplePolyLen(nx, up, down)`. TypeScript: `resamplePolyLen(nx: number, up: number, down: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `number` | samples | signal length | at least 1 |
  | `up` | `number` | none | up-sampling factor | whole number, at least 1 |
  | `down` | `number` | none | down-sampling factor | whole number, at least 1 |
- **Result:** `number`. The number of output samples.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
console.log(m.f64.resamplePolyLen(10, 3, 2));
```

```text
15
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.resamplePolyLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `kaiserFilterLen`

- **In plain words:** Tells you how many taps the designed low-pass filter has.

- **Call:** `m.f64.kaiserFilterLen(up, down, halfWidth)`. TypeScript: `kaiserFilterLen(up: number, down: number, halfWidth: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `up` | `number` | none | up-sampling factor | whole number, at least 1 |
  | `down` | `number` | none | down-sampling factor | whole number, at least 1 |
  | `halfWidth` | `number` | none | half width of the filter, in input samples at the lower rate | whole number, at least 1 |
- **Result:** `number`. The number of taps.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
console.log(m.f64.kaiserFilterLen(3, 2, 10));
```

```text
61
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.kaiserFilterLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `kaiserLowpass`

- **In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

- **Call:** `m.f64.kaiserLowpass(up, down, halfWidth, beta)`. TypeScript: `kaiserLowpass(up: number, down: number, halfWidth: number, beta: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `up` | `number` | none | up-sampling factor | whole number, at least 1 |
  | `down` | `number` | none | down-sampling factor | whole number, at least 1 |
  | `halfWidth` | `number` | none | half width of the filter | whole number, at least 1 |
  | `beta` | `number` | none | window shape | 0 to 100 |
- **Result:** `number[]`. The filter taps.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.kaiserLowpass(3, 2, 2, 8);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[0,-0.006315,-0.031428,0,0.269798,0.744865,1,0.744865,0.269798,0,-0.031428,-0.006315,0]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.kaiserLowpass` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `resamplePoly`

- **In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

- **Call:** `m.f64.resamplePoly(x, h, up, down)`. TypeScript: `resamplePoly(x: Samples, h: Samples, up: number, down: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `h` | `ArrayLike<number>` | weight unit | filter taps; odd length for the resampling filters | at least one tap |
  | `up` | `number` | none | up-sampling factor | whole number, at least 1 |
  | `down` | `number` | none | down-sampling factor | whole number, at least 1 |
- **Result:** `number[]`. The resampled signal.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.resamplePoly([1,2,3,4,5,6], [1], 2, 1);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[1,0,2,0,3,0,4,0,5,0,6,0]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.resamplePoly` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `resamplePolyU`

- **In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

- **Call:** `m.f64.resamplePolyU(x, h, sd, up, down)`. TypeScript: `resamplePolyU(x: Samples, h: Samples, sd: Samples, up: number, down: number): WithStdDev`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `h` | `ArrayLike<number>` | weight unit | filter taps; odd length for the resampling filters | at least one tap |
  | `sd` | `ArrayLike<number>` | signal unit | standard uncertainty of each sample | same length as `x`; finite, not negative |
  | `up` | `number` | none | up-sampling factor | whole number, at least 1 |
  | `down` | `number` | none | down-sampling factor | whole number, at least 1 |
- **Result:** `WithStdDev`. `{ value, stdDev }`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.resamplePolyU([1,2,3,4], [1], [0.1,0.1,0.1,0.1], 2, 1);
console.log(JSON.stringify(Array.from(r.stdDev, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[0.1,0,0.1,0,0.1,0,0.1,0]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.resamplePolyU` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `resamplePolyKaiser`

- **In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

- **Call:** `m.f64.resamplePolyKaiser(x, up, down, halfWidth, beta)`. TypeScript: `resamplePolyKaiser(x: Samples, up: number, down: number, halfWidth: number, beta: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `up` | `number` | none | up-sampling factor | whole number, at least 1 |
  | `down` | `number` | none | down-sampling factor | whole number, at least 1 |
  | `halfWidth` | `number` | none | half width of the filter | whole number, at least 1 |
  | `beta` | `number` | none | window shape | 0 to 100 |
- **Result:** `number[]`. The resampled signal.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.resamplePolyKaiser([1,2,3,4,5,6,7,8], 3, 2, 4, 8);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[1,1.680702,2.330585,3,3.667378,4.334116,5,5.696169,6.203146,7,8.623823,5.661811]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.resamplePolyKaiser` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `resampleFourier`

- **In plain words:** Resamples a periodic signal to a new length.

- **Call:** `m.f64.resampleFourier(x, m)`. TypeScript: `resampleFourier(x: Samples, m: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `m` | `number` | samples | output length | at least 1 |
- **Result:** `number[]`. `m` samples.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.resampleFourier([1,0,-1,0], 8);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[1,0.707107,0,-0.707107,-1,-0.707107,0,0.707107]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.resampleFourier` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `resampleFourierU`

- **In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

- **Call:** `m.f64.resampleFourierU(x, sd, m)`. TypeScript: `resampleFourierU(x: Samples, sd: Samples, m: number): WithStdDev`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `sd` | `ArrayLike<number>` | signal unit | standard uncertainty of each sample | same length as `x`; finite, not negative |
  | `m` | `number` | samples | output length | at least 1 |
- **Result:** `WithStdDev`. `{ value, stdDev }`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.resampleFourierU([1,0,-1,0], [0.1,0.1,0.1,0.1], 8);
console.log(JSON.stringify(Array.from(r.stdDev, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[0.1,0.086603,0.1,0.086603,0.1,0.086603,0.1,0.086603]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.resampleFourierU` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `savgolCoeffsWorkLen`

- **In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

- **Call:** `m.f64.savgolCoeffsWorkLen(window, degree)`. TypeScript: `savgolCoeffsWorkLen(window: number, degree: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `window` | `number` | samples | window length | odd, at least 1 |
  | `degree` | `number` | none | polynomial degree | less than `window` |
- **Result:** `number`. The work length.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
console.log(m.f64.savgolCoeffsWorkLen(5, 2));
```

```text
23
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.savgolCoeffsWorkLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `savgolFilterWorkLen`

- **In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

- **Call:** `m.f64.savgolFilterWorkLen(window, degree)`. TypeScript: `savgolFilterWorkLen(window: number, degree: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `window` | `number` | samples | window length | odd, at least 1 |
  | `degree` | `number` | none | polynomial degree | less than `window` |
- **Result:** `number`. The work length.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
console.log(m.f64.savgolFilterWorkLen(5, 2));
```

```text
28
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.savgolFilterWorkLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `savgolCoeffs`

- **In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

- **Call:** `m.f64.savgolCoeffs(window, degree, deriv, delta)`. TypeScript: `savgolCoeffs(window: number, degree: number, deriv: number, delta: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `window` | `number` | samples | window length | odd, at least 1 |
  | `degree` | `number` | none | polynomial degree | less than `window` |
  | `deriv` | `number` | none | derivative order | at most `degree` |
  | `delta` | `number` | sample spacing | spacing of the samples | finite, above 0 |
- **Result:** `number[]`. `window` weights; the weight at index `t` is for offset `t - floor(window / 2)`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.savgolCoeffs(5, 2, 0, 1);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[-0.085714,0.342857,0.485714,0.342857,-0.085714]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.savgolCoeffs` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `savgolFilter`

- **In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

- **Call:** `m.f64.savgolFilter(x, window, degree, deriv, delta, edge, cval)`. TypeScript: `savgolFilter(x: Samples, window: number, degree: number, deriv: number, delta: number, edge: number, cval: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `window` | `number` | samples | window length | odd, at least 1 |
  | `degree` | `number` | none | polynomial degree | less than `window` |
  | `deriv` | `number` | none | derivative order | at most `degree` |
  | `delta` | `number` | sample spacing | spacing of the samples | finite, above 0 |
  | `edge` | `number` | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
  | `cval` | `number` | signal unit | value read past the ends when `edge` is `2` | finite |
- **Result:** `number[]`. Samples of the same length as `x`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.savgolFilter([1,2,4,8,16,32,64], 5, 2, 0, 1, 0, 0);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[1,1.914286,3.914286,7.828571,15.657143,36.8,59.885714]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.savgolFilter` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `savgolFilterU`

- **In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

- **Call:** `m.f64.savgolFilterU(x, sd, window, degree, deriv, delta, edge, cval)`. TypeScript: `savgolFilterU(x: Samples, sd: Samples, window: number, degree: number, deriv: number, delta: number, edge: number, cval: number): WithStdDev`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `sd` | `ArrayLike<number>` | signal unit | standard uncertainty of each sample | same length as `x`; finite, not negative |
  | `window` | `number` | samples | window length | odd, at least 1 |
  | `degree` | `number` | none | polynomial degree | less than `window` |
  | `deriv` | `number` | none | derivative order | at most `degree` |
  | `delta` | `number` | sample spacing | spacing of the samples | finite, above 0 |
  | `edge` | `number` | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
  | `cval` | `number` | signal unit | value read past the ends when `edge` is `2` | finite |
- **Result:** `WithStdDev`. `{ value, stdDev }`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.savgolFilterU([1,2,4,8,16,32,64], [0.1,0.1,0.1,0.1,0.1,0.1,0.1], 5, 2, 0, 1, 0, 0);
console.log(JSON.stringify(Array.from(r.stdDev, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[0.087178,0.065341,0.069693,0.069693,0.069693,0.065341,0.087178]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.savgolFilterU` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `gaussianKernelLen`

- **In plain words:** Tells you how many taps a Gaussian kernel has.

- **Call:** `m.f64.gaussianKernelLen(sigma, truncate)`. TypeScript: `gaussianKernelLen(sigma: number, truncate: number): number`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sigma` | `number` | samples | standard deviation of the Gaussian | finite, above 0 |
  | `truncate` | `number` | none | cut-off in standard deviations | finite, above 0 |
- **Result:** `number`. The number of taps.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
console.log(m.f64.gaussianKernelLen(1, 4));
```

```text
9
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.gaussianKernelLen` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `gaussianKernel`

- **In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

- **Call:** `m.f64.gaussianKernel(sigma, order, truncate)`. TypeScript: `gaussianKernel(sigma: number, order: number, truncate: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sigma` | `number` | samples | standard deviation of the Gaussian | finite, above 0 |
  | `order` | `number` | none | derivative order | `0`, `1` or `2` |
  | `truncate` | `number` | none | cut-off in standard deviations | finite, above 0 |
- **Result:** `number[]`. The weights; they sum to 1 for order 0.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.gaussianKernel(1, 0, 2);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[0.054489,0.244201,0.40262,0.244201,0.054489]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.gaussianKernel` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `gaussianFilter1d`

- **In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

- **Call:** `m.f64.gaussianFilter1d(x, sigma, order, truncate, edge, cval)`. TypeScript: `gaussianFilter1d(x: Samples, sigma: number, order: number, truncate: number, edge: number, cval: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `sigma` | `number` | samples | standard deviation of the Gaussian | finite, above 0 |
  | `order` | `number` | none | derivative order | `0`, `1` or `2` |
  | `truncate` | `number` | none | cut-off in standard deviations | finite, above 0 |
  | `edge` | `number` | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
  | `cval` | `number` | signal unit | value read past the ends when `edge` is `2` | finite |
- **Result:** `number[]`. Samples of the same length as `x`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.gaussianFilter1d([0,0,1,0,0], 1, 0, 2, 0, 0);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[0.054489,0.244201,0.40262,0.244201,0.054489]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.gaussianFilter1d` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `gaussianFilter1dU`

- **In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

- **Call:** `m.f64.gaussianFilter1dU(x, sd, sigma, order, truncate, edge, cval)`. TypeScript: `gaussianFilter1dU(x: Samples, sd: Samples, sigma: number, order: number, truncate: number, edge: number, cval: number): WithStdDev`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | signal samples | at least one sample |
  | `sd` | `ArrayLike<number>` | signal unit | standard uncertainty of each sample | same length as `x`; finite, not negative |
  | `sigma` | `number` | samples | standard deviation of the Gaussian | finite, above 0 |
  | `order` | `number` | none | derivative order | `0`, `1` or `2` |
  | `truncate` | `number` | none | cut-off in standard deviations | finite, above 0 |
  | `edge` | `number` | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
  | `cval` | `number` | signal unit | value read past the ends when `edge` is `2` | finite |
- **Result:** `WithStdDev`. `{ value, stdDev }`.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.gaussianFilter1dU([0,0,1,0,0], [0.1,0.1,0.1,0.1,0.1], 1, 0, 2, 0, 0);
console.log(JSON.stringify(Array.from(r.stdDev, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[0.071454,0.056029,0.053601,0.056029,0.071454]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.gaussianFilter1dU` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `gaussianFilter2d`

- **In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

- **Call:** `m.f64.gaussianFilter2d(x, rows, cols, sigma0, sigma1, order0, order1, truncate, edge, cval)`. TypeScript: `gaussianFilter2d(x: Samples, rows: number, cols: number, sigma0: number, sigma1: number, order0: number, order1: number, truncate: number, edge: number, cval: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | grid values, row by row | `rows * cols` values |
  | `rows` | `number` | none | number of rows | at least 1 |
  | `cols` | `number` | none | number of columns | at least 1 |
  | `sigma0` | `number` | samples | sigma along rows | finite, above 0 |
  | `sigma1` | `number` | samples | sigma along columns | finite, above 0 |
  | `order0` | `number` | none | derivative order along rows | `0`, `1` or `2` |
  | `order1` | `number` | none | derivative order along columns | `0`, `1` or `2` |
  | `truncate` | `number` | none | cut-off in standard deviations | finite, above 0 |
  | `edge` | `number` | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
  | `cval` | `number` | signal unit | value read past the ends when `edge` is `2` | finite |
- **Result:** `number[]`. `rows * cols` values, row by row.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.gaussianFilter2d([0,0,0,0,1,0,0,0,0], 3, 3, 1, 1, 0, 0, 2, 0, 0);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[0.089216,0.120259,0.089216,0.120259,0.162103,0.120259,0.089216,0.120259,0.089216]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.gaussianFilter2d` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `gaussianFilter3d`

- **In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

- **Call:** `m.f64.gaussianFilter3d(x, d0, d1, d2, sigma0, sigma1, sigma2, order0, order1, order2, truncate, edge, cval)`. TypeScript: `gaussianFilter3d(x: Samples, d0: number, d1: number, d2: number, sigma0: number, sigma1: number, sigma2: number, order0: number, order1: number, order2: number, truncate: number, edge: number, cval: number): SampleResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `ArrayLike<number>` | signal unit | block values, last axis fastest | `d0 * d1 * d2` values |
  | `d0` | `number` | none | size of the first axis | at least 1 |
  | `d1` | `number` | none | size of the second axis | at least 1 |
  | `d2` | `number` | none | size of the third axis | at least 1 |
  | `sigma0` | `number` | samples | sigma along axis 0 | finite, above 0 |
  | `sigma1` | `number` | samples | sigma along axis 1 | finite, above 0 |
  | `sigma2` | `number` | samples | sigma along axis 2 | finite, above 0 |
  | `order0` | `number` | none | derivative order, axis 0 | `0`, `1` or `2` |
  | `order1` | `number` | none | derivative order, axis 1 | `0`, `1` or `2` |
  | `order2` | `number` | none | derivative order, axis 2 | `0`, `1` or `2` |
  | `truncate` | `number` | none | cut-off in standard deviations | finite, above 0 |
  | `edge` | `number` | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
  | `cval` | `number` | signal unit | value read past the ends when `edge` is `2` | finite |
- **Result:** `number[]`. `d0 * d1 * d2` values.
- **Errors:** A `ConvError` is thrown.
  - `invalid_input` (status 1) when an input is outside its limits. Read `error.input` for the name of the argument.
  - `no_value` (status 2) when a length is too large to calculate. Use shorter lists.
  - `bad_call` (status 100) when the argument count is wrong. Fix the call.
- **Example:**

```js
const r = m.f64.gaussianFilter3d([0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0], 3, 3, 3, 1, 1, 1, 0, 0, 0, 2, 0, 0);
console.log(JSON.stringify(Array.from(r, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[0.00192,0.010527,0.022797,0.010527,0.057707,0.124965,0.022797,0.124965,0.270616,0.000887,0.004861,0.010527,0.004861,0.026648,0.057707,0.010527,0.057707,0.124965,0.000162,0.000887,0.00192,0.000887,0.004861,0.010527,0.00192,0.010527,0.022797]
```

- **Method:** It follows the Rust function of the same name; see the notes on resampling and smoothing in the technical notes.
- **Single precision:** `m.f32.gaussianFilter3d` takes the same arguments. It rounds each input to `f32` and gives `f64` values that hold `f32` numbers.

### `convolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `convolve` overload with `{ stdDev, stdDevK }` appended to its arguments. Value-only signature: `m.f64.convolve(x, k, mode)`. TypeScript: `convolve(x: Samples, k: Samples, mode: number): SampleResult` Raw operation: `m.f64.call("convolve_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`convolve`](#convolve), plus `{ stdDev, stdDevK }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev, stdDevK }` with `stdDev: 0.1` to the `convolve` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** Independent input errors; variance propagation includes uncertain signal and kernel products. Both `m.f64` and `m.f32` support this overload.

### `correlate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `correlate` overload with `{ stdDev, stdDevK }` appended to its arguments. Value-only signature: `m.f64.correlate(x, k, mode)`. TypeScript: `correlate(x: Samples, k: Samples, mode: number): SampleResult` Raw operation: `m.f64.call("correlate_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`correlate`](#correlate), plus `{ stdDev, stdDevK }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev, stdDevK }` with `stdDev: 0.1` to the `correlate` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** Independent input errors; variance propagation includes uncertain signal and kernel products. Both `m.f64` and `m.f32` support this overload.

### `fftconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `fftconvolve` overload with `{ stdDev, stdDevK }` appended to its arguments. Value-only signature: `m.f64.fftconvolve(x, k, mode)`. TypeScript: `fftconvolve(x: Samples, k: Samples, mode: number): SampleResult` Raw operation: `m.f64.call("fftconvolve_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`fftconvolve`](#fftconvolve), plus `{ stdDev, stdDevK }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev, stdDevK }` with `stdDev: 0.1` to the `fftconvolve` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** Independent input errors; variance propagation includes uncertain signal and kernel products. Both `m.f64` and `m.f32` support this overload.

### `fftcorrelate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `fftcorrelate` overload with `{ stdDev, stdDevK }` appended to its arguments. Value-only signature: `m.f64.fftcorrelate(x, k, mode)`. TypeScript: `fftcorrelate(x: Samples, k: Samples, mode: number): SampleResult` Raw operation: `m.f64.call("fftcorrelate_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`fftcorrelate`](#fftcorrelate), plus `{ stdDev, stdDevK }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev, stdDevK }` with `stdDev: 0.1` to the `fftcorrelate` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** Independent input errors; variance propagation includes uncertain signal and kernel products. Both `m.f64` and `m.f32` support this overload.

### `oaconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `oaconvolve` overload with `{ stdDev, stdDevK }` appended to its arguments. Value-only signature: `m.f64.oaconvolve(x, k, mode)`. TypeScript: `oaconvolve(x: Samples, k: Samples, mode: number): SampleResult` Raw operation: `m.f64.call("oaconvolve_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`oaconvolve`](#oaconvolve), plus `{ stdDev, stdDevK }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev, stdDevK }` with `stdDev: 0.1` to the `oaconvolve` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** Independent input errors; variance propagation includes uncertain signal and kernel products. Both `m.f64` and `m.f32` support this overload.

### `oacorrelate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `oacorrelate` overload with `{ stdDev, stdDevK }` appended to its arguments. Value-only signature: `m.f64.oacorrelate(x, k, mode)`. TypeScript: `oacorrelate(x: Samples, k: Samples, mode: number): SampleResult` Raw operation: `m.f64.call("oacorrelate_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`oacorrelate`](#oacorrelate), plus `{ stdDev, stdDevK }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev, stdDevK }` with `stdDev: 0.1` to the `oacorrelate` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** Independent input errors; variance propagation includes uncertain signal and kernel products. Both `m.f64` and `m.f32` support this overload.

### `circular_convolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `circularConvolve` overload with `{ stdDev, stdDevK }` appended to its arguments. Value-only signature: `m.f64.circularConvolve(x, k)`. TypeScript: `circularConvolve(x: Samples, k: Samples): SampleResult` Raw operation: `m.f64.call("circular_convolve_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`circularConvolve`](#circularconvolve), plus `{ stdDev, stdDevK }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev, stdDevK }` with `stdDev: 0.1` to the `circularConvolve` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** Independent input errors; variance propagation includes uncertain signal and kernel products. Both `m.f64` and `m.f32` support this overload.

### `circular_correlate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `circularCorrelate` overload with `{ stdDev, stdDevK }` appended to its arguments. Value-only signature: `m.f64.circularCorrelate(x, k)`. TypeScript: `circularCorrelate(x: Samples, k: Samples): SampleResult` Raw operation: `m.f64.call("circular_correlate_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`circularCorrelate`](#circularcorrelate), plus `{ stdDev, stdDevK }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev, stdDevK }` with `stdDev: 0.1` to the `circularCorrelate` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** Independent input errors; variance propagation includes uncertain signal and kernel products. Both `m.f64` and `m.f32` support this overload.

### `wiener_deconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `wienerDeconvolve` overload with `{ stdDev }` appended to its arguments. Value-only signature: `m.f64.wienerDeconvolve(y, k, snr)`. TypeScript: `wienerDeconvolve(y: Samples, k: Samples, snr: number): SampleResult` Raw operation: `m.f64.call("wiener_deconvolve_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`wienerDeconvolve`](#wienerdeconvolve), plus `{ stdDev }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev }` with `stdDev: 0.1` to the `wienerDeconvolve` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** First-derivative propagation of independent observation errors; the kernel and regularization strength are fixed. Regularization bias is excluded. Both `m.f64` and `m.f32` support this overload.

### `wiener_deconvolve_nsr_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `wienerDeconvolveNsr` overload with `{ stdDev }` appended to its arguments. Value-only signature: `m.f64.wienerDeconvolveNsr(y, k, nsr)`. TypeScript: `wienerDeconvolveNsr(y: Samples, k: Samples, nsr: Samples): SampleResult` Raw operation: `m.f64.call("wiener_deconvolve_nsr_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`wienerDeconvolveNsr`](#wienerdeconvolvensr), plus `{ stdDev }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev }` with `stdDev: 0.1` to the `wienerDeconvolveNsr` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** First-derivative propagation of independent observation errors; the kernel and regularization strength are fixed. Regularization bias is excluded. Both `m.f64` and `m.f32` support this overload.

### `tikhonov_gcv_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Call:** Use the `tikhonovGcv` overload with `{ stdDev }` appended to its arguments. Value-only signature: `m.f64.tikhonovGcv(y, k, lambda)`. TypeScript: `tikhonovGcv(y: Samples, k: Samples, lambda: number): number` Raw operation: `m.f64.call("tikhonov_gcv_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`tikhonovGcv`](#tikhonovgcv), plus `{ stdDev }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`: the GCV score and its standard uncertainty, in score units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev }` with `stdDev: 0.1` to the `tikhonovGcv` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** First-derivative propagation of independent observation errors; the kernel and regularization strength are fixed. Regularization bias is excluded. Both `m.f64` and `m.f32` support this overload.

### `tikhonov_lcurve_u`

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

- **Call:** Use the `tikhonovLcurve` overload with `{ stdDev }` appended to its arguments. Value-only signature: `m.f64.tikhonovLcurve(y, k)` or `m.f64.tikhonovLcurve(y, k, { stdDev })`. TypeScript: `tikhonovLcurve(y: Samples, k: Samples, u?: StdDevOptions)` Raw operation: `m.f64.call("tikhonov_lcurve_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`tikhonovLcurve`](#tikhonovlcurve), plus `{ stdDev }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ lambda, value, stdDev }`: the chosen strength, recovered samples and their standard uncertainties. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev }` with `stdDev: 0.1` to the `tikhonovLcurve` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** First-derivative propagation of independent observation errors; the kernel and regularization strength are fixed. Regularization bias is excluded. Both `m.f64` and `m.f32` support this overload.

### `convolve_3d_u`

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

- **Call:** Use the `convolve3d` overload with `{ stdDev, stdDevK }` appended to its arguments. Value-only signature: `m.f64.convolve3d(x, shape, k, kShape, mode)` or with `{ stdDev, stdDevK }` as a sixth argument. TypeScript: `convolve3d(x, shape, k, kShape, mode, u?)` Raw operation: `m.f64.call("convolve_3d_u", packedArgs)`; the packed layout is in `docs/wasm.md`.
- **Inputs:** The same inputs and units as [`convolve3d`](#convolve3d), plus `{ stdDev, stdDevK }`. Each uncertainty is a finite, nonnegative standard deviation in the corresponding input's units, either a scalar for all samples or an array with the sample count. Omitted uncertainties are zero.
- **Result:** `{ value, stdDev }`, with both fields in output sample units. Values match the value-only call bit for bit.
- **Errors:** The value-only errors apply. Invalid uncertainties throw `ConvError` naming `std_dev` or `std_dev_k`.
- **Example:** Append `{ stdDev, stdDevK }` with `stdDev: 0.1` to the `convolve3d` example above; print `result.value` and `result.stdDev`. The executable uncertainty example below demonstrates this call.
- **Method:** Independent input errors; variance propagation includes uncertain signal and kernel products. Both `m.f64` and `m.f32` support this overload.

### `baselineTwoRanges`

**In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

- **Call:** `m.f64.baselineTwoRanges(x, y, left, right)`. TypeScript: `baselineTwoRanges(x: Samples, y: Samples, left: Samples, right: Samples): BaselineResult`
- **Inputs:** `x` and `y` are lists of equal length, finite, with `x` rising. `left` and `right` are `[from, to]` pairs in the unit of `x`; each must cover at least one sample.
- **Result:** `{ baseline, corrected }`, two lists with the length of `y` in the unit of `y`. `corrected` is `y` minus `baseline`.
- **Errors:** A `ConvError` is thrown. `invalid_input` (status 1) when an input is outside its limits; read `error.input` for the name. `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
const x = [0, 1, 2, 3, 4, 5, 6, 7, 8];
const y = [1, 1.2, 3, 5, 3, 1.2, 1, 1.1, 1];
const r = m.f64.baselineTwoRanges(x, y, [0, 2], [6, 8]);
console.log(JSON.stringify(Array.from(r.corrected, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[-0.679885,-0.405747,1.468391,3.542529,1.616667,-0.109195,-0.235057,-0.06092,-0.086782]
```

- **Method:** It follows the Rust function of the same name; see the notes on baseline correction and peaks in the technical notes.

### `baselinePolynomial`

**In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

- **Call:** `m.f64.baselinePolynomial(x, y, degree, clips)`. TypeScript: `baselinePolynomial(x: Samples, y: Samples, degree: number, clips: number): BaselineResult`
- **Inputs:** `x` and `y` as in `baselineTwoRanges`. `degree` is a whole number from 0 up (no unit). `clips` is the number of clipping passes, a whole number of 1 or more.
- **Result:** `{ baseline, corrected }` as in `baselineTwoRanges`.
- **Errors:** A `ConvError` is thrown. `invalid_input` (status 1) when an input is outside its limits; read `error.input`. `no_value` (status 2) when the fit has no solution. `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
const x = [0, 1, 2, 3, 4, 5, 6, 7, 8];
const y = [1, 1.2, 3, 5, 3, 1.2, 1, 1.1, 1];
const r = m.f64.baselinePolynomial(x, y, 1, 3);
console.log(JSON.stringify(Array.from(r.baseline, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[1.19409,1.17921,1.16433,1.14945,1.13457,1.11969,1.10481,1.08993,1.07505]
```

- **Method:** It follows the Rust function of the same name; see the notes on baseline correction and peaks in the technical notes.

### `baselineAslsWorkLen`

**In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

- **Call:** `m.f64.baselineAslsWorkLen(n)`. TypeScript: `baselineAslsWorkLen(n: number): number`
- **Inputs:** `n` is the number of samples, a whole number of 0 or more.
- **Result:** `number`. Six values for each sample.
- **Errors:** A `ConvError` is thrown. `no_value` (status 2) when `n` is too large. `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
console.log(m.f64.baselineAslsWorkLen(9));
```

```text
54
```

- **Method:** It follows the Rust function of the same name.

### `baselineAsls`

**In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

- **Call:** `m.f64.baselineAsls(y, lambda, p, maxIter, tol)`. TypeScript: `baselineAsls(y: Samples, lambda: number, p: number, maxIter: number, tol: number): BaselineResult & { iterations: number }`
- **Inputs:** `y` has at least 3 finite samples. `lambda` is the smoothness, finite and above 0. `p` is the weight of points above the baseline, between 0 and 1, ends not included. `maxIter` is at least 1. `tol` is finite and not negative.
- **Result:** `{ baseline, corrected, iterations }`; `iterations` is the number of passes used.
- **Errors:** A `ConvError` is thrown. `invalid_input` (status 1) when an input is outside its limits; read `error.input`. `no_value` (status 2) when the passes do not converge. `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
const y = [1, 1.2, 3, 5, 3, 1.2, 1, 1.1, 1];
const r = m.f64.baselineAsls(y, 100, 0.01, 50, 1e-6);
console.log(JSON.stringify(Array.from(r.baseline, (v) => Math.round(v * 1e6) / 1e6)), r.iterations);
```

```text
[1.045651,1.044156,1.04221,1.039375,1.035411,1.030474,1.024916,1.019105,1.013164] 4
```

- **Method:** It follows the Rust function of the same name; see the notes on baseline correction and peaks in the technical notes.

### `baselineBlank`

**In plain words:** Subtracts a curve measured without the sample, times a scale factor.

- **Call:** `m.f64.baselineBlank(y, blank, scale)`. TypeScript: `baselineBlank(y: Samples, blank: Samples, scale: number): BaselineResult`
- **Inputs:** `y` and `blank` are finite lists of the same length, not empty. `scale` is a finite factor without a unit.
- **Result:** `{ baseline, corrected }`; `baseline` is `scale` times `blank`.
- **Errors:** A `ConvError` is thrown. `invalid_input` (status 1) when an input is outside its limits; read `error.input`. `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
const r = m.f64.baselineBlank([5, 6, 7], [1, 1, 1], 2);
console.log(JSON.stringify(r.baseline), JSON.stringify(r.corrected));
```

```text
[2,2,2] [3,4,5]
```

- **Method:** It follows the Rust function of the same name.

### `baselineBlankU`

**In plain words:** Does the same as `baseline_blank` and also gives the uncertainty of each corrected value.

- **Call:** `m.f64.baselineBlankU(y, blank, scale, sdY, sdBlank)`. TypeScript: `baselineBlankU(y: Samples, blank: Samples, scale: number, sdY: Samples | number, sdBlank: Samples | number): BaselineResult & { stdDev: number[] }`
- **Inputs:** The inputs of `baselineBlank`, plus `sdY` and `sdBlank`: finite, not negative standard deviations in the unit of `y`, one value for all samples or one per sample.
- **Result:** `{ baseline, corrected, stdDev }`. The values match `baselineBlank` bit for bit.
- **Errors:** The errors of `baselineBlank`. An invalid uncertainty names `sd_y` or `sd_blank` in `error.input`.
- **Example:**

```js
const r = m.f64.baselineBlankU([5, 6, 7], [1, 1, 1], 2, 0.1, 0.05);
console.log(JSON.stringify(r.corrected), JSON.stringify(Array.from(r.stdDev, (v) => Math.round(v * 1e6) / 1e6)));
```

```text
[3,4,5] [0.141421,0.141421,0.141421]
```

- **Method:** Independent errors; the variance is the sum of the variance of `y` and of the scaled blank.

### `findPeaksWorkLen`

**In plain words:** Tells you how many `usize` work values `find_peaks` needs.

- **Call:** `m.f64.findPeaksWorkLen(n)`. TypeScript: `findPeaksWorkLen(n: number): number`
- **Inputs:** `n` is the number of samples, a whole number of 0 or more.
- **Result:** `number`. Two values for each sample.
- **Errors:** A `ConvError` is thrown. `no_value` (status 2) when `n` is too large. `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
console.log(m.f64.findPeaksWorkLen(9));
```

```text
18
```

- **Method:** It follows the Rust function of the same name.

### `findPeaks`

**In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

- **Call:** `m.f64.findPeaks(x, y)` or `m.f64.findPeaks(x, y, limits)`. TypeScript: `findPeaks(x: Samples, y: Samples, limits?: PeakLimits): Peak[]`
- **Inputs:** `x` and `y` are finite lists of equal length, at least 3 samples, with `x` rising. The plain call needs nothing else. `limits` is optional: `minHeight` (unit of `y`), `minProminence` (unit of `y`, not negative), `minDistance` (unit of `x`, not negative), `minWidth` (unit of `x`, not negative) and `widthFraction` (above 0, up to 1; the default is one half).
- **Result:** A list of peaks in the order of `x`. Each peak has `index`, `position`, `height`, `fitHeight`, `prominence`, `leftBase`, `rightBase`, `width`, `leftX` and `rightX`. Positions and widths are in the unit of `x`, heights in the unit of `y`.
- **Errors:** A `ConvError` is thrown. `invalid_input` (status 1) when an input is outside its limits; read `error.input`. `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
const x = [0, 1, 2, 3, 4, 5, 6, 7, 8];
const y = [1, 1.2, 3, 5, 3, 1.2, 1, 1.1, 1];
const peaks = m.f64.findPeaks(x, y, { minProminence: 1 });
console.log(peaks.length, peaks[0].position, peaks[0].height, peaks[0].prominence, peaks[0].width);
```

```text
1 3 5 4 2
```

- **Method:** It follows the Rust function of the same name; see the notes on baseline correction and peaks in the technical notes.

### `peakArea`

**In plain words:** Gives the area under the curve between two axis values.

- **Call:** `m.f64.peakArea(x, y, lo, hi)`. TypeScript: `peakArea(x: Samples, y: Samples, lo: number, hi: number): number`
- **Inputs:** `x` and `y` as in `findPeaks`. `lo` and `hi` are in the unit of `x`, with `x[0] <= lo < hi <= x[last]`.
- **Result:** `number`, in the unit of `x` times the unit of `y`.
- **Errors:** A `ConvError` is thrown. `invalid_input` (status 1) when an input is outside its limits; read `error.input` (`lo` or `hi` for the range). `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
const x = [0, 1, 2, 3, 4, 5, 6, 7, 8];
const y = [1, 1.2, 3, 5, 3, 1.2, 1, 1.1, 1];
console.log(m.f64.peakArea(x, y, 0, 8));
```

```text
16.5
```

- **Method:** It follows the Rust function of the same name.

### `peakAreaBaseline`

**In plain words:** Gives the area of a peak above the straight line between its two limits.

- **Call:** `m.f64.peakAreaBaseline(x, y, lo, hi)`. TypeScript: `peakAreaBaseline(x: Samples, y: Samples, lo: number, hi: number): number`
- **Inputs:** The same as `peakArea`.
- **Result:** `number`, in the unit of `x` times the unit of `y`.
- **Errors:** The errors of `peakArea`.
- **Example:**

```js
const x = [0, 1, 2, 3, 4, 5, 6, 7, 8];
const y = [1, 1.2, 3, 5, 3, 1.2, 1, 1.1, 1];
console.log(m.f64.peakAreaBaseline(x, y, 0, 8));
```

```text
8.5
```

- **Method:** It follows the Rust function of the same name.

### `peakAreaU`

**In plain words:** Does the same as `peak_area` and also gives the uncertainty of the area.

- **Call:** `m.f64.peakAreaU(x, y, sd, lo, hi)`. TypeScript: `peakAreaU(x: Samples, y: Samples, sd: Samples | number, lo: number, hi: number): ScalarWithStdDev`
- **Inputs:** The inputs of `peakArea`, plus `sd`: a finite, not negative standard deviation in the unit of `y`, one value for all samples or one per sample.
- **Result:** `{ value, stdDev }`. `value` matches `peakArea` bit for bit.
- **Errors:** The errors of `peakArea`. An invalid `sd` names `sd` in `error.input`.
- **Example:**

```js
const x = [0, 1, 2, 3, 4, 5, 6, 7, 8];
const y = [1, 1.2, 3, 5, 3, 1.2, 1, 1.1, 1];
const r = m.f64.peakAreaU(x, y, 0.1, 0, 8);
console.log(r.value, Math.round(r.stdDev * 1e6) / 1e6);
```

```text
16.5 0.273861
```

- **Method:** Independent errors of the samples, propagated through the trapezoid weights.

### `peakAreaBaselineU`

**In plain words:** Does the same as `peak_area_baseline` and also gives the uncertainty of the area.

- **Call:** `m.f64.peakAreaBaselineU(x, y, sd, lo, hi)`. TypeScript: `peakAreaBaselineU(x: Samples, y: Samples, sd: Samples | number, lo: number, hi: number): ScalarWithStdDev`
- **Inputs:** The same as `peakAreaU`.
- **Result:** `{ value, stdDev }`. `value` matches `peakAreaBaseline` bit for bit.
- **Errors:** The errors of `peakAreaU`.
- **Example:**

```js
const x = [0, 1, 2, 3, 4, 5, 6, 7, 8];
const y = [1, 1.2, 3, 5, 3, 1.2, 1, 1.1, 1];
const r = m.f64.peakAreaBaselineU(x, y, 0.1, 0, 8);
console.log(r.value, Math.round(r.stdDev * 1e6) / 1e6);
```

```text
8.5 0.561249
```

- **Method:** Independent errors of the samples, propagated through the weights of the area and of the line.

### `peakResolution`

**In plain words:** Tells how well two neighbour peaks are separated.

- **Call:** `m.f64.peakResolution(a, b)`. TypeScript: `peakResolution(a: PeakShape, b: PeakShape): number`
- **Inputs:** `a` and `b` are peaks with `position` and `width`, both in the unit of `x`, finite; the widths are above 0.
- **Result:** `number` without a unit.
- **Errors:** A `ConvError` is thrown. `invalid_input` (status 1) when an input is outside its limits. `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
console.log(m.f64.peakResolution({ position: 3, width: 1 }, { position: 5, width: 1 }));
```

```text
2
```

- **Method:** It follows the Rust function of the same name.

### `peakResolutionU`

**In plain words:** Does the same as `peak_resolution` and also gives the uncertainty of `R`.

- **Call:** `m.f64.peakResolutionU(a, b, stdPosition, stdWidth)`. TypeScript: `peakResolutionU(a: PeakShape, b: PeakShape, stdPosition: Samples, stdWidth: Samples): ScalarWithStdDev`
- **Inputs:** The inputs of `peakResolution`, plus `stdPosition` and `stdWidth`: lists of two finite, not negative standard deviations (peak `a`, then peak `b`) in the unit of `x`.
- **Result:** `{ value, stdDev }`. `value` matches `peakResolution` bit for bit.
- **Errors:** The errors of `peakResolution`.
- **Example:**

```js
const r = m.f64.peakResolutionU({ position: 3, width: 1 }, { position: 5, width: 1 }, [0.1, 0.1], [0.05, 0.05]);
console.log(r.value, Math.round(r.stdDev * 1e6) / 1e6);
```

```text
2 0.158114
```

- **Method:** Independent errors, first-derivative propagation.

### `noiseStd`

**In plain words:** Measures the noise of a stretch of the curve that holds no peak.

- **Call:** `m.f64.noiseStd(y)`. TypeScript: `noiseStd(y: Samples): number`
- **Inputs:** `y` is a finite list of at least 2 samples, taken where the curve has no peak.
- **Result:** `number`, in the unit of `y`.
- **Errors:** A `ConvError` is thrown. `invalid_input` (status 1) when an input is outside its limits. `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
console.log(Math.round(m.f64.noiseStd([1, 1.1, 0.9, 1.05, 0.95, 1]) * 1e6) / 1e6);
```

```text
0.070711
```

- **Method:** It follows the Rust function of the same name.

### `peakSnr`

**In plain words:** Gives the signal-to-noise ratio of a peak.

- **Call:** `m.f64.peakSnr(peak, noise)`. TypeScript: `peakSnr(peak: PeakShape, noise: number): number`
- **Inputs:** `peak` has `prominence` in the unit of `y`, finite. `noise` is finite and above 0, in the unit of `y`.
- **Result:** `number` without a unit.
- **Errors:** A `ConvError` is thrown. `invalid_input` (status 1) when an input is outside its limits. `bad_call` (status 100) when the argument count is wrong.
- **Example:**

```js
console.log(m.f64.peakSnr({ prominence: 4 }, 0.5));
```

```text
8
```

- **Method:** It follows the Rust function of the same name.

### `peakSnrU`

**In plain words:** Does the same as `peak_snr` and also gives the uncertainty of the ratio.

- **Call:** `m.f64.peakSnrU(peak, noise, stdProminence, stdNoise)`. TypeScript: `peakSnrU(peak: PeakShape, noise: number, stdProminence: number, stdNoise: number): ScalarWithStdDev`
- **Inputs:** The inputs of `peakSnr`, plus `stdProminence` and `stdNoise`: finite, not negative standard deviations in the unit of `y`.
- **Result:** `{ value, stdDev }`. `value` matches `peakSnr` bit for bit.
- **Errors:** The errors of `peakSnr`.
- **Example:**

```js
const r = m.f64.peakSnrU({ prominence: 4 }, 0.5, 0.2, 0.05);
console.log(r.value, Math.round(r.stdDev * 1e6) / 1e6);
```

```text
8 0.894427
```

- **Method:** Independent errors, first-derivative propagation.

### Uncertainty

Give `{ stdDev, stdDevK }` as the last argument of `convolve`, `correlate`, `fftconvolve`, `fftcorrelate`, `oaconvolve`, `oacorrelate`, `circularConvolve`, `circularCorrelate`, `convolve3d`, and `{ stdDev }` for `wienerDeconvolve`, `wienerDeconvolveNsr`, `tikhonovGcv` and `tikhonovLcurve`. The function then returns `{ value, stdDev }` (`tikhonovLcurve` adds `lambda`). Each is a standard uncertainty in the unit of the samples: one number for all samples, or one number for each sample; it is finite and not negative, or the call throws a `ConvError` whose `input` is `std_dev` or `std_dev_k`. The sample errors are independent. For the linear functions the variance is exact, `k² sx² + x² sk² + sx² sk²` summed over the products. For the Wiener and Tikhonov functions the result is a first-derivative propagation (the filter is fixed, `lambda` is not varied). The values equal the call without options, bit for bit. For a complex value use `amplitudePhase(re, im, sdRe, sdIm, cov)`, which gives the amplitude, the phase and their uncertainties from the two component uncertainties and their covariance, and throws a `ConvError` when the amplitude cannot be told from zero, because the phase is then undefined.

```js
import { load } from "@ricemath/conv";

const m = await load();
const r = m.f64.convolve([1, 2, 3], [1, 2], 0, { stdDev: 0.1 });
console.log(JSON.stringify(r.value), r.stdDev.map((s) => s.toFixed(4)).join(","));
```

```text
[1,4,7,6] 0.1000,0.2236,0.2236,0.2000
```

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite

The JavaScript functions `overlapSave` and `directFir` filter a whole record in one call. The streaming objects and the complex and number helpers of the Rust crate do not exist here.

## Errors

A failure of the library throws `ConvError`. It has four fields:

- `status`: a number.
- `code`: a string.
- `input`: the name of the argument at fault.
- `reason`: a short sentence.

| Status | Code | Meaning |
| --- | --- | --- |
| 1 | `invalid_input` | An argument is not valid. Read `input` and `reason`. |
| 2 | `no_value` | A length is too large to calculate. |
| 100 | `bad_call` | A wrong argument count, an unknown name, a bad mode, flag or index, or a list above 16777216 values. |

A panic inside the module is a `WebAssembly.RuntimeError`. Do not use the instance after a panic.

## Number types

- All numbers travel as `f64` (a JavaScript `number`).
- `m.f64` calculates in double precision.
- `m.f32` rounds each argument to single precision, calculates in single precision, and gives the results back as `f64` values of `f32` numbers.
- A list holds at most 16777216 values.
- An index or a length is an exact whole number up to 2^53.
- Use one module instance for each thread.

The named ending `F32` selects single precision even on `m.f64`. Real inputs
round with `Math.fround`; calculations use the existing single precision binding,
and real results round to single precision. Integer sizes and mode codes keep
their meaning. Arrays and peak objects keep their existing shape.

The ending `Ratio` accepts a `bigint` or `{ num, den }` with bigint parts for each
real input, including samples. You can mix both forms. The ending `I64` accepts
bigint integers for those inputs. Sizes and mode codes still use numbers.
Parts must fit signed 64-bit integers. Rounded forms reject parts above 2^53 in
magnitude before conversion; a denominator of zero is an error. Current ratio
forms return numbers because the inventory marks their results as rounded.
An exact ratio result, when listed, uses `{ num, den }`.

```js
import { load } from "@ricemath/conv";
const m = await load();
console.log(m.f64.gaussianKernelLen(2, 4));
console.log(m.f64.gaussianKernelLenF32(2, 4));
console.log(m.f64.gaussianKernelLenRatio({ num: 4n, den: 2n }, 4n));
console.log(m.f64.gaussianKernelLenI64(2n, 4n));
```

```text
17
17
17
17
```

Only forms present in the shared number-form inventory are generated. Functions
whose inventory entry is `-` have no corresponding named form. The following
listed forms cannot use the present structured binding:

<!-- number-form exceptions -->
- `find_peaks_ratio`: the present binding takes a peak or limits object whose real fields have no ratio representation.
- `find_peaks_i64`: the present binding takes a peak or limits object whose real fields have no ratio representation.
- `peak_snr_ratio`: the present binding takes a peak or limits object whose real fields have no ratio representation.
- `peak_snr_i64`: the present binding takes a peak or limits object whose real fields have no ratio representation.
<!-- end number-form exceptions -->

## Accuracy

The tests compare each function with a reference calculation that uses 50 digits. The tests also compare some results with SciPy and NumPy. The table gives the largest error found in the tests. The unit is `eps` times the size of the sum (`eps` is the rounding size of the number type). A limit in the tests is a small multiple of this unit.

| Function | Largest error, `f64` | Largest error, `f32` |
| --- | --- | --- |
| `convolve` | 3.01 | 4.05 |
| `correlate` | 1.01 | 1.20 |
| `fftconvolve` | 0.611 | 0.620 |
| `fftcorrelate` | 0.239 | 0.209 |
| `circularConvolve` | 0.942 | 0.648 |
| `circularCorrelate` | 0.721 | 0.783 |
| `oaconvolve` | 0.212 | 0.238 |
| `oacorrelate` | 0.239 | 0.217 |
| `overlapSave` | 0.195 | 0.348 |
| `convolveAuto` | 3.01 | 4.05 |
| `correlateAuto` | 1.01 | 1.20 |
| `wienerDeconvolve` | 0.111 | 0.196 |

The length and cost functions give exact whole numbers. The numbers are test results, not a speed measurement. The table comes from the Rust tests of the same library; the JavaScript module runs the same code.

## Release notes

### JavaScript 0.1.1, 2026-12-10

- Install `@ricemath/conv` from npm for JavaScript or TypeScript.
- Use the WebAssembly module through the JavaScript wrapper for signal filtering and recovery.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-conv/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-conv/issues).

## Technical notes

The module and the wrapper are described in [docs/wasm.md](https://github.com/ricemath/ricemath-conv/blob/main/docs/wasm.md). The wrapper source is `wasm/js/conv.js`; the types are `wasm/js/conv.d.ts`. The page tests in `wasm/tests/readme.mjs` run each example block of this page on the built module and compare the output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

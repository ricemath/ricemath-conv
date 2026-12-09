# @ricemath/conv

This package calculates discrete convolution, correlation, FFT-based convolution and Wiener deconvolution of number lists.
Every number comes from the packaged `conv.wasm` file.
The JavaScript wrapper only moves numbers in and out.

## Install

```sh
npm install @ricemath/conv
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load, ConvError } from "@ricemath/conv";

const m = await load();
console.log(JSON.stringify(m.f64.convolve([1, 2, 3], [1, 2], 0))); // [1,4,7,6]
console.log(m.f64.outputLen(5, 3, 2)); // 3
try {
  m.f64.fftLen(0, 2);
} catch (error) {
  if (error instanceof ConvError) console.log(error.code, error.input); // invalid_input nx
}
```

## Example (browser)

Call `load()` with no argument.
It fetches the `conv.wasm` file that is next to `conv.js`.
A bundler can move the file.
Then fetch the file yourself and pass the bytes to `load`.
You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from "@ricemath/conv";

const bytes = await (await fetch(new URL("./conv.wasm", import.meta.url))).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same members.
The mode codes are `0` full, `1` same and `2` valid.

| Function | Meaning |
| --- | --- |
| `convolve`, `correlate` | Direct linear convolution and correlation. |
| `fftconvolve`, `fftcorrelate` | Linear convolution and correlation with the FFT. |
| `oaconvolve`, `oacorrelate` | Overlap-add convolution and correlation. |
| `convolveAuto`, `correlateAuto` | The module chooses the method. |
| `convolveBatch`, `correlateBatch` | Many signals with one kernel. |
| `convolveAxis`, `correlateAxis` | Convolution and correlation along one axis of a 2-D array. |
| `circularConvolve`, `circularCorrelate` | Circular convolution and correlation. |
| `circularConvolve2d`, `circularCorrelate2d` | Circular convolution and correlation in 2-D. |
| `overlapSave`, `directFir` | Block filter and direct FIR filter. |
| `wienerDeconvolve`, `wienerDeconvolveNsr` | Wiener deconvolution. |
| `tikhonovGcv`, `richardsonLucy` | Regularised and iterative deconvolution. |
| `outputLen`, `methodCost`, `chooseMethod` | Output length and method choice. |
| `fftLen`, `fftScratchLen`, `oaBlockLen`, `oaScratchLen`, `streamScratchLen`, `wienerScratchLen` | Length helpers. |
| `call(name, args)` | Call a function of the module by name. |

## Errors

A failure of the core throws `ConvError`.
`ConvError` has `status`, `code`, `input` and `reason`.
The status `1` has the code `invalid_input`.
The status `2` has the code `no_value`.
The status `100` has the code `bad_call`.
`bad_call` means a wrong argument count, an unknown name, a bad mode, flag or index, or a list above 16777216 values.
A panic in the module is a `WebAssembly.RuntimeError`.
Do not use the instance after a panic.

## Numbers and accuracy

All numbers travel as `f64`.
The `f32` object rounds each argument to `f32`.
Its results come back as `f64` values of `f32` numbers.
A list holds at most 16777216 values.
An index or length is an exact integer up to 2^53.
Use one instance for each thread.

## Documentation

The full guide is at https://github.com/ricemath/ricemath-conv/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option.
See https://github.com/ricemath/ricemath-conv/blob/HEAD/LICENSE-MIT and https://github.com/ricemath/ricemath-conv/blob/HEAD/LICENSE-APACHE

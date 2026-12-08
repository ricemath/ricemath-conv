# @ricemath/conv

The ricemath-conv convolution, correlation and deconvolution functions as a WebAssembly module,
with a small JavaScript wrapper. The wrapper computes nothing: every value comes from the module.

```sh
npm install @ricemath/conv
```

## Use from Node (22 or later)

```js
import { load, ConvError } from "@ricemath/conv";

const m = await load(); // no argument: loads the conv.wasm file of the package
console.log(m.version);
console.log(m.f64.convolve([1, 2, 3], [1, 2], 0)); // mode 0 = full
try {
  m.f64.fftLen(0, 2);
} catch (error) {
  if (error instanceof ConvError) console.log(error.code, error.input);
}
```

`load(bytes)` still accepts your own `ArrayBuffer`, typed array or `WebAssembly.Module`.
In a browser, `load()` fetches `conv.wasm` next to `conv.js`.

The functions, modes and status codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-conv-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see LICENSE-MIT, LICENSE-APACHE and NOTICE.

# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module `wasm/`: plain C ABI, calls of 31 functions, this document | done |
| 2 | JavaScript wrapper | done |
| 3 | Gate step: types check and fixture replay | done |
| 4 | Document and example | done |
| 5 | Baseline correction and peak finding (calls 74 to 90) | done |

## Module ABI

The module `wasm/` (crate `ricemath-conv-wasm`, not published) has no import and no wasm-bindgen.
All numbers travel as `f64`. The `f32` call rounds each float argument to `f32`. An integer wider
than 53 bits travels as its bit pattern in an `f64` slot (`f64::from_bits`); the wrapper gives a
`BigInt` for it. An index or length must be an exact integer from 0 to 2^53.

### Exports

| Export | Meaning |
| --- | --- |
| `rm_conv_wasm_args(count) -> u32` | Size the argument list to `count` values; returns its address (0 above 16777216). |
| `rm_conv_wasm_call(function) -> i32` | Call with `f64`; returns the status. |
| `rm_conv_wasm_call_f32(function) -> i32` | Call with arguments rounded to `f32`; returns the status. |
| `rm_conv_wasm_result_ptr() -> u32` | Address of the result list (`f64` values). |
| `rm_conv_wasm_result_len() -> u32` | Number of result values. |
| `rm_conv_wasm_error_ptr() -> u32` | Address of the error record. |
| `rm_conv_wasm_function_count() -> u32` | 31. |
| `rm_conv_wasm_function_name(function) -> u32` | Address of a NUL-terminated name (0 if unknown). |
| `rm_conv_wasm_status_name(status) -> u32` | Address of a NUL-terminated status name. |
| `rm_conv_wasm_version() -> u32` | Address of the NUL-terminated version. |

### Call order

1. `rm_conv_wasm_args(count)`; write `count` `f64` values at the address (read the address again
   after any later call: the memory can move).
2. `rm_conv_wasm_call(function)` or `rm_conv_wasm_call_f32(function)`.
3. Read the status. On 0 read `rm_conv_wasm_result_len()` values at `rm_conv_wasm_result_ptr()`.
   On any other status the result list is empty and the error record is set.

### Record layout

The error record is `RmConvErrorDetail` of the C library `capi/` (see `docs/c-api.md`): `code`
(i32), `set` (u32), `expected`, `found`, `index` (u64), `expected_value`, `found_value` (f64),
`field` (32 bytes) and `reason` (128 bytes), both NUL-terminated.

### Status codes

0 success; 1 `invalid_input`; 2 `no_value` (the C code of the core error); 100 `bad_call`
(wrong argument count, unknown function number, bad mode, flag or index, or a list above
16777216 values).

### Functions

The buffers `out`, `scratch`, `lane` and `history` are made inside the module from the core length
helpers; the list holds inputs only. Order of an argument list: first the non-slice arguments in
the Rust order, then the length of every slice except the last, then the slices in order. `mode` is
0, 1, 2 (full, same, valid); `method` is 0, 1, 2 (direct, fft, overlap-add); `complex` and `finite`
are 0 or 1. The result of a convolution is the written part of `out`.

| No. | Function | Argument list | Result |
| --- | --- | --- | --- |
| 0 | `fft_len` | nx, nk | length |
| 1 | `fft_scratch_len` | nx, nk | length |
| 2 | `oa_block_len` | nx, nk | length |
| 3 | `oa_scratch_len` | nx, nk | length |
| 4 | `stream_scratch_len` | nk, block | length |
| 5 | `wiener_scratch_len` | ny | length |
| 6 | `circular_convolve` | nx, x, k | out |
| 7 | `circular_correlate` | nx, x, k | out |
| 8 | `circular_convolve_2d` | rows, k_rows, nx, x, k | out |
| 9 | `circular_correlate_2d` | rows, k_rows, nx, x, k | out |
| 10 | `convolve` | mode, nx, x, k | out |
| 11 | `correlate` | mode, nx, x, k | out |
| 12 | `fftconvolve` | mode, nx, x, k | out |
| 13 | `fftcorrelate` | mode, nx, x, k | out |
| 14 | `output_len` | nx, nk, mode | length |
| 15 | `method_cost` | method, nx, nk, complex | cost |
| 16 | `choose_method` | nx, nk, complex, finite | method |
| 17 | `oaconvolve` | mode, nx, x, k | out |
| 18 | `oacorrelate` | mode, nx, x, k | out |
| 19 | `convolve_auto` | mode, nx, x, k | out |
| 20 | `correlate_auto` | mode, nx, x, k | out |
| 21 | `convolve_batch` | mode, nx, nlens, x, lens, k | out |
| 22 | `correlate_batch` | mode, nx, nlens, x, lens, k | out |
| 23 | `convolve_axis` | rows, cols, axis, mode, nx, x, k | out |
| 24 | `correlate_axis` | rows, cols, axis, mode, nx, x, k | out |
| 25 | `overlap_save` | block, nx, x, k | out |
| 26 | `direct_fir` | nx, x, k | out |
| 27 | `wiener_deconvolve` | snr, ny, y, k | out |
| 28 | `wiener_deconvolve_nsr` | ny, nk, y, k, nsr | out |
| 29 | `tikhonov_gcv` | lambda, ny, y, k | one value |
| 30 | `richardson_lucy` | iterations, ny, y, k | out |

## JavaScript wrapper

`wasm/js/conv.js` is an ES module for Node 22 and browsers. Its exports are `STATUS`
(the frozen C status kinds, plus `BAD_CALL: 100`), `ConvError`, and `load(source)`.
`conv.d.ts` provides handwritten declarations and type-only exports `Samples`,
`SampleResult`, `CallResult`, `Functions`, and `ConvModule`. The private package has
no dependencies or scripts.

`await load(source)` accepts an `ArrayBuffer`, a typed array (including a subview),
a `DataView`, or a compiled `WebAssembly.Module`. It performs no I/O and returns
exactly `version`, `exports`, `functionNames`, `f64`, and `f32`. Supply bytes through
the application's own file or browser loading code. `exports` is the raw module
export object. Function numbers are discovered from `functionNames` at load time.

Both precision objects have the following members. Arguments use Rust input order;
output and scratch buffers are internal. Modes and flags use the ABI codes above.
All arguments are required. One table in the wrapper creates every named member.

| Member | Arguments | ABI function |
| --- | --- | --- |
| `fftLen` | nx, nk | `fft_len` |
| `fftScratchLen` | nx, nk | `fft_scratch_len` |
| `oaBlockLen` | nx, nk | `oa_block_len` |
| `oaScratchLen` | nx, nk | `oa_scratch_len` |
| `streamScratchLen` | nk, block | `stream_scratch_len` |
| `wienerScratchLen` | ny | `wiener_scratch_len` |
| `circularConvolve` | x, k | `circular_convolve` |
| `circularCorrelate` | x, k | `circular_correlate` |
| `circularConvolve2d` | x, rows, k, k_rows | `circular_convolve_2d` |
| `circularCorrelate2d` | x, rows, k, k_rows | `circular_correlate_2d` |
| `convolve` | x, k, mode | `convolve` |
| `correlate` | x, k, mode | `correlate` |
| `fftconvolve` | x, k, mode | `fftconvolve` |
| `fftcorrelate` | x, k, mode | `fftcorrelate` |
| `outputLen` | nx, nk, mode | `output_len` |
| `methodCost` | method, nx, nk, complex | `method_cost` |
| `chooseMethod` | nx, nk, complex, finite | `choose_method` |
| `oaconvolve` | x, k, mode | `oaconvolve` |
| `oacorrelate` | x, k, mode | `oacorrelate` |
| `convolveAuto` | x, k, mode | `convolve_auto` |
| `correlateAuto` | x, k, mode | `correlate_auto` |
| `convolveBatch` | x, lens, k, mode | `convolve_batch` |
| `correlateBatch` | x, lens, k, mode | `correlate_batch` |
| `convolveAxis` | x, rows, cols, axis, k, mode | `convolve_axis` |
| `correlateAxis` | x, rows, cols, axis, k, mode | `correlate_axis` |
| `overlapSave` | x, k, block | `overlap_save` |
| `directFir` | x, k | `direct_fir` |
| `wienerDeconvolve` | y, k, snr | `wiener_deconvolve` |
| `wienerDeconvolveNsr` | y, k, nsr | `wiener_deconvolve_nsr` |
| `tikhonovGcv` | y, k, lambda | `tikhonov_gcv` |
| `richardsonLucy` | y, k, iterations | `richardson_lucy` |

In WebAssembly (32-bit usize) the largest cost that `methodCost` can show is 4294967295. `chooseMethod` compares the same costs as 64-bit values, so its choice matches the other systems.


`call(name, args)` accepts a function name and its flat ABI argument list from the
module table above. It always returns a copied `number[]`. Named length and method
helpers and `tikhonovGcv` return a single number; other named members return copied
sample arrays. No current ABI function returns a Rust result struct. The wrapper
only marshals inputs and copies results; all numerical results come from the module.
Views are created after export calls, so memory growth does not leave stale views.
Returned arrays remain valid after later calls.

`ConvError extends Error` has `status` (numeric C kind), `code` (kind name),
`input` (the C detail record's `field`), and `reason`. An unknown name throws
`status === STATUS.BAD_CALL` and `code === "bad_call"` before any module call.
Core failures preserve their C status and detail text. Wrapper argument-shape
failures also throw `BAD_CALL`. Raw `exports` calls still follow the module ABI.

With `bytes` supplied by the application:

```js
import { load, ConvError } from "./wasm/js/conv.js";
const m = await load(bytes);
console.log(m.f64.fftLen(3, 2)); // 4
console.log(m.f32.convolve([1, 2, 3], [1, 2], 0)); // [1, 4, 7, 6]
try {
  m.f64.fftLen(0, 2);
} catch (error) {
  if (!(error instanceof ConvError)) throw error;
  console.log(error.status, error.code, error.input); // 1 invalid_input nx
}
```

Build from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-conv-wasm --target wasm32-unknown-unknown
```

The following Node checks prove the wrapper criteria. Each runs in under a minute.
The first checks core values; the second checks C errors and unknown names; the third
checks every `Functions` member against both precision objects.

```sh
node --input-type=module -e 'import {readFileSync} from "node:fs"; import {load} from "./wasm/js/conv.js"; const m=await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm")); console.log(m.f64.fftLen(3,2), JSON.stringify(m.f32.convolve([1,2,3],[1,2],0)));'
node --input-type=module -e 'import assert from "node:assert/strict"; import {readFileSync} from "node:fs"; import {load,ConvError} from "./wasm/js/conv.js"; const m=await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm")); for(const [name,args,status,code,input] of [["fft_len",[0,2],1,"invalid_input","nx"],["unknown",[],100,"bad_call","call"]]) assert.throws(()=>m.f64.call(name,args),e=>e instanceof ConvError && e.status===status && e.code===code && e.input===input && e.reason.length>0); console.log("errors PASS");'
node --input-type=module -e 'import assert from "node:assert/strict"; import {readFileSync} from "node:fs"; import {load} from "./wasm/js/conv.js"; const m=await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm")); const body=readFileSync("wasm/js/conv.d.ts","utf8").split("export interface Functions {")[1].split("\n}")[0]; const names=[...body.matchAll(/^  (\w+)\(/gm)].map(x=>x[1]).sort(); for(const p of [m.f64,m.f32]) assert.deepEqual(names,Object.keys(p).sort()); console.log("members PASS");'
nice -n 10 tools/gate.sh
```

## Install from npm

```sh
npm install @ricemath/conv
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/conv

## Build from source

Owner step, once per machine: `rustup target add wasm32-unknown-unknown`. Then, from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-conv-wasm --target wasm32-unknown-unknown
```

The module is `target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm`.

## Use from Node

Read the `.wasm` bytes with your own code, pass them to `load`, and call the members of `m.f64` or `m.f32`
as shown in "JavaScript wrapper". A failure of the core throws `ConvError` with `status`, `code`, `input`
and `reason`.

## Rules

1. One instance per thread. The module keeps its argument, result and error lists in its own memory.
2. The module has no import list: `WebAssembly.instantiate` needs an empty import object.
3. The `f32` object rounds each float argument to `f32`; results come back as `f64` values of `f32` numbers.
4. The value limit: a list holds at most 16777216 values, an index or length is an exact integer up to 2^53.
5. A panic in the module is a `WebAssembly.RuntimeError`, not a `ConvError`. The instance is not safe to use after it.
6. The package `wasm/js` is private. Nothing is published.

## Example

`wasm/js/example.mjs` prints the lines below. The gate runs it and compares its output with this block.

<!-- expected output of wasm/js/example.mjs -->
```text
version: "0.1.2"
f64.fftLen(3, 2): 4
f32.convolve([1, 2, 3], [1, 2], full): [1,4,7,6]
f64.correlate([1, 2, 3], [0, 1], same): [1,2,3]
f64.circularConvolve([1, 2, 3, 4], [1, 1]): [5,3,5,7]
f64.outputLen(5, 3, valid): 3
error: 1 invalid_input nx must not be 0
```

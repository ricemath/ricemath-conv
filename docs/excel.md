# Excel Office.js add-in

## Status

The add-in in `excel/` is private; nothing is published to AppSource or npm.
The Office.js chain provides the custom functions, generated metadata, shared runtime,
build and checked example. The native Excel XLL chain follows; see [Excel XLL](excel-xll.md).
This document covers the Office.js add-in over the [WebAssembly wrapper](wasm.md).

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
| `CONV.OUTPUT_LEN` | `nx`: Signal length in samples, integer 1..4294967295.; `nk`: Kernel length in samples, integer 1..4294967295; at most nx for valid.; `mode`: Mode code: 0 full, 1 same, 2 valid (unitless integer). | `output_len` |
| `CONV.FFT_LEN` | `nx`: Signal length in samples, integer 1..4294967295.; `nk`: Kernel length in samples, integer 1..4294967295. | `fft_len` |
| `CONV.FFT_SCRATCH_LEN` | `nx`: Signal length in samples, integer 1..4294967295.; `nk`: Kernel length in samples, integer 1..4294967295. | `fft_scratch_len` |
| `CONV.OA_BLOCK_LEN` | `nx`: Signal length in samples, integer 1..4294967295.; `nk`: Kernel length in samples, integer 1..4294967295. | `oa_block_len` |
| `CONV.OA_SCRATCH_LEN` | `nx`: Signal length in samples, integer 1..4294967295.; `nk`: Kernel length in samples, integer 1..4294967295. | `oa_scratch_len` |
| `CONV.STREAM_SCRATCH_LEN` | `nk`: Kernel length in samples, integer 1..4294967295.; `block`: Block size in samples, integer 1..4294967295. | `stream_scratch_len` |
| `CONV.WIENER_SCRATCH_LEN` | `ny`: Signal length in samples, power of two in 1..4294967295. | `wiener_scratch_len` |
| `CONV.CIRCULAR_CONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Kernel samples, length 1..x length. | `circular_convolve` |
| `CONV.CIRCULAR_CONVOLVE_2D` | `x`: Nonempty signal samples in row order, IEEE doubles.; `rows`: Signal rows, integer 1..4294967295 dividing x length.; `k`: Kernel samples; each dimension at most the signal dimension.; `k_rows`: Kernel rows, integer 1..4294967295 dividing k length. | `circular_convolve_2d` |
| `CONV.CIRCULAR_CORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Kernel samples, length 1..x length. | `circular_correlate` |
| `CONV.CIRCULAR_CORRELATE_2D` | `x`: Nonempty signal samples in row order, IEEE doubles.; `rows`: Signal rows, integer 1..4294967295 dividing x length.; `k`: Kernel samples; each dimension at most the signal dimension.; `k_rows`: Kernel rows, integer 1..4294967295 dividing k length. | `circular_correlate_2d` |
| `CONV.CONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `convolve` |
| `CONV.CORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `correlate` |
| `CONV.FFTCONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `fftconvolve` |
| `CONV.FFTCORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `fftcorrelate` |
| `CONV.OACONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `oaconvolve` |
| `CONV.OACORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `oacorrelate` |
| `CONV.CONVOLVE_AUTO` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `convolve_auto` |
| `CONV.CORRELATE_AUTO` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `correlate_auto` |
| `CONV.METHOD_COST` | `method`: Unitless code: 0 direct, 1 FFT, 2 overlap-add.; `nx`: Signal length in samples, integer 1..4294967295.; `nk`: Kernel length in samples, integer 1..4294967295.; `complex`: Unitless flag: 0 real, 1 complex. | `method_cost` |
| `CONV.CHOOSE_METHOD` | `nx`: Signal length in samples, integer 1..4294967295.; `nk`: Kernel length in samples, integer 1..4294967295.; `complex`: Unitless flag: 0 real, 1 complex.; `finite`: Unitless flag: 0 non-finite (chooses direct), 1 finite. | `choose_method` |
| `CONV.CONVOLVE_BATCH` | `x`: Nonempty signal samples in row order, IEEE doubles.; `lens`: Signal lengths in samples, positive wasm32 integers summing to x length.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `convolve_batch` |
| `CONV.CONVOLVE_AXIS` | `x`: Nonempty signal samples in row order, IEEE doubles.; `shape`: Two positive wasm32 dimensions in samples, product equal to x length.; `axis`: Unitless axis code: 0 rows, 1 columns.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `convolve_axis` |
| `CONV.CORRELATE_BATCH` | `x`: Nonempty signal samples in row order, IEEE doubles.; `lens`: Signal lengths in samples, positive wasm32 integers summing to x length.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `correlate_batch` |
| `CONV.CORRELATE_AXIS` | `x`: Nonempty signal samples in row order, IEEE doubles.; `shape`: Two positive wasm32 dimensions in samples, product equal to x length.; `axis`: Unitless axis code: 0 rows, 1 columns.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | `correlate_axis` |
| `CONV.OVERLAP_SAVE` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `block`: Block size in samples, integer 1..4294967295. | `overlap_save` |
| `CONV.DIRECT_FIR` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles. | `direct_fir` |
| `CONV.WIENER_DECONVOLVE` | `y`: Observed samples, nonempty power-of-two length, in row order.; `k`: Kernel samples, length 1..y length.; `snr`: Signal-to-noise ratio, finite and positive, unitless. | `wiener_deconvolve` |
| `CONV.WIENER_DECONVOLVE_NSR` | `y`: Observed samples, nonempty power-of-two length, in row order.; `k`: Kernel samples, length 1..y length.; `nsr`: Unitless finite positive ratios, exactly y length. | `wiener_deconvolve_nsr` |
| `CONV.TIKHONOV_GCV` | `y`: Observed samples, nonempty power-of-two length, in row order.; `k`: Kernel samples, length 1..y length.; `lambda`: Regularization parameter, finite and positive, in squared kernel units. | `tikhonov_gcv` |
| `CONV.RICHARDSON_LUCY` | `y`: Nonempty finite nonnegative observed samples in row order.; `k`: Finite nonnegative kernel, positive sum, length 1..y length.; `iterations`: Iteration count, unitless integer 1..4294967295. | `richardson_lucy` |

Finite positive regularization parameters are required for Wiener and Tikhonov.
Wiener and GCV observations have power-of-two length. Richardson-Lucy requires
finite nonnegative observations and kernel coefficients, with a positive kernel sum.
Cost estimates count real operations; they are a deterministic model, not timings.
A saturated wasm32 cost cannot be represented as an ordinary estimate and returns
`#NUM!`. The module allocates its own working buffers; worksheet users supply no
scratch or history ranges.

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

## How it works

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
[the wasm ABI and wrapper](wasm.md) for the Rust bits and status record layout.
The core's caller-buffer implementation allocates nothing; the wasm boundary owns
its argument, result and working storage.

## Build and sideload

Owner steps below are not run by the gate. Use an Excel host that supports custom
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
   After loading, enter `=CONV.FFT_LEN(3,2)`; the result is 4.
5. The online `office-addin-manifest validate target/excel/dist/manifest.xml`
   command is an owner check requiring the owner's tooling and network access.
   The gate performs the local manifest check only. No publication is part of the build.

## Lint and tests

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

Missing optional tools produce `SKIPPED` messages. The gate never runs `npm install`
or the online manifest validation. Lint exceptions use only
`// eslint-disable-next-line <rule> -- <reason>`; the gate checks the syntax.
No exception is needed by the example or documentation tests.

The Node tests use `node:test` and need no Excel installation. `docs.test.ts`
compares the example output with the marked block below, reports the document line
for a difference, checks that the source block equals the example file, and checks
all metadata ids and required document sections. It also changes each output line
in memory to prove that differences fail without modifying this document.

## Example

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

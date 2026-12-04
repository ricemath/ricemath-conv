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
line("=CONV.CONVOLVE({1,2,3,4},{0.5,0.25},0)", () =>
  convolve([[1, 2, 3, 4]], [[0.5, 0.25]], 0),
);
line("=CONV.FFTCONVOLVE({1,2,3},{1,2},1)", () => fftconvolve([[1, 2, 3]], [[1, 2]], 1));
line("=CONV.CIRCULAR_CONVOLVE({1,2,3,4},{1,1})", () =>
  circular_convolve([[1, 2, 3, 4]], [[1, 1]]),
);
line("=CONV.CHOOSE_METHOD(5,3,0,1)", () => choose_method(5, 3, 0, 1));
line("=CONV.FFT_LEN(0,2)", () => fft_len(0, 2));
// A text cell is not a number. The wrapper reports bad_call, which Excel shows as #VALUE!.
line('=CONV.WIENER_DECONVOLVE({1,2,3,4},{1},"x")', () =>
  wiener_deconvolve([[1, 2, 3, 4]], [[1]], "x" as unknown as number),
);

/** Caller-owned input samples; f32 calls round samples inside the module. */
export type Samples = ArrayLike<number>;
/** A copied sample array, independent of WebAssembly memory. */
export type SampleResult = number[];
export type CallResult = number[];
export const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3;
  PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100;
}>;
export class ConvError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
/** Modes and methods use the numeric codes in docs/wasm.md; flags are 0 or 1. */
export interface Functions {
  call(name: string, args: Samples): CallResult;
  fftLen(nx: number, nk: number): number;
  fftScratchLen(nx: number, nk: number): number;
  oaBlockLen(nx: number, nk: number): number;
  oaScratchLen(nx: number, nk: number): number;
  streamScratchLen(nk: number, block: number): number;
  wienerScratchLen(ny: number): number;
  circularConvolve(x: Samples, k: Samples): SampleResult;
  circularCorrelate(x: Samples, k: Samples): SampleResult;
  circularConvolve2d(x: Samples, rows: number, k: Samples, k_rows: number): SampleResult;
  circularCorrelate2d(x: Samples, rows: number, k: Samples, k_rows: number): SampleResult;
  convolve(x: Samples, k: Samples, mode: number): SampleResult;
  correlate(x: Samples, k: Samples, mode: number): SampleResult;
  fftconvolve(x: Samples, k: Samples, mode: number): SampleResult;
  fftcorrelate(x: Samples, k: Samples, mode: number): SampleResult;
  outputLen(nx: number, nk: number, mode: number): number;
  methodCost(method: number, nx: number, nk: number, complex: number): number;
  chooseMethod(nx: number, nk: number, complex: number, finite: number): number;
  oaconvolve(x: Samples, k: Samples, mode: number): SampleResult;
  oacorrelate(x: Samples, k: Samples, mode: number): SampleResult;
  convolveAuto(x: Samples, k: Samples, mode: number): SampleResult;
  correlateAuto(x: Samples, k: Samples, mode: number): SampleResult;
  convolveBatch(x: Samples, lens: Samples, k: Samples, mode: number): SampleResult;
  correlateBatch(x: Samples, lens: Samples, k: Samples, mode: number): SampleResult;
  convolveAxis(x: Samples, rows: number, cols: number, axis: number, k: Samples, mode: number): SampleResult;
  correlateAxis(x: Samples, rows: number, cols: number, axis: number, k: Samples, mode: number): SampleResult;
  overlapSave(x: Samples, k: Samples, block: number): SampleResult;
  directFir(x: Samples, k: Samples): SampleResult;
  wienerDeconvolve(y: Samples, k: Samples, snr: number): SampleResult;
  wienerDeconvolveNsr(y: Samples, k: Samples, nsr: Samples): SampleResult;
  tikhonovGcv(y: Samples, k: Samples, lambda: number): number;
  richardsonLucy(y: Samples, k: Samples, iterations: number): SampleResult;
}
export interface ConvModule {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, loads the conv.wasm file packaged next to conv.js. */
export function load(source?:ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<ConvModule>;

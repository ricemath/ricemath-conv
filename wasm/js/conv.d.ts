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
/**
 * Optional uncertainty inputs: standard uncertainties in sample units, one number for all samples or
 * one per sample; each finite and not negative; sample errors independent. Omitted means zero.
 */
export interface StdDevOptions {
  stdDev?: number | Samples;
  stdDevK?: number | Samples;
}
/** Values with their standard uncertainties (first-derivative propagation for nonlinear functions). */
export interface WithStdDev { value: SampleResult; stdDev: SampleResult }
export interface Amplitude { amplitude: number; phase: number; amplitudeStdDev: number; phaseStdDev: number }
/** Amplitude and phase from re, im, their standard uncertainties and covariance; throws for an amplitude indistinguishable from zero. */
export function amplitudePhase(re: number, im: number, sdRe: number, sdIm: number, cov?: number): Amplitude;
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
  convolve(x: Samples, k: Samples, mode: number, u: StdDevOptions): WithStdDev;
  correlate(x: Samples, k: Samples, mode: number, u: StdDevOptions): WithStdDev;
  fftconvolve(x: Samples, k: Samples, mode: number, u: StdDevOptions): WithStdDev;
  fftcorrelate(x: Samples, k: Samples, mode: number, u: StdDevOptions): WithStdDev;
  oaconvolve(x: Samples, k: Samples, mode: number, u: StdDevOptions): WithStdDev;
  oacorrelate(x: Samples, k: Samples, mode: number, u: StdDevOptions): WithStdDev;
  circularConvolve(x: Samples, k: Samples, u: StdDevOptions): WithStdDev;
  circularCorrelate(x: Samples, k: Samples, u: StdDevOptions): WithStdDev;
  wienerDeconvolve(y: Samples, k: Samples, snr: number, u: StdDevOptions): WithStdDev;
  wienerDeconvolveNsr(y: Samples, k: Samples, nsr: Samples, u: StdDevOptions): WithStdDev;
  /** With options: the GCV score and its standard uncertainty. */
  tikhonovGcv(y: Samples, k: Samples, lambda: number, u: StdDevOptions): { value: number; stdDev: number };
  /** L-curve lambda and the deconvolved values; stdDev only with options. */
  tikhonovLcurve(y: Samples, k: Samples): { lambda: number; value: SampleResult };
  tikhonovLcurve(y: Samples, k: Samples, u: StdDevOptions): { lambda: number } & WithStdDev;
  /** Row-major 3-D arrays; shape and kShape are [d0, d1, d2]. */
  convolve3d(x: Samples, shape: Samples, k: Samples, kShape: Samples, mode: number): SampleResult;
  convolve3d(x: Samples, shape: Samples, k: Samples, kShape: Samples, mode: number, u: StdDevOptions): WithStdDev;
  circularConvolve3d(x: Samples, shape: Samples, k: Samples, kShape: Samples): SampleResult;
  outputLen3d(shape: Samples, kShape: Samples, mode: number): number;
  uWorkLen(nx: number, nk: number, mode: number): number;
  u3WorkLen(shape: Samples, kShape: Samples, mode: number): number;
  exactScratchLen(nx: number, nk: number): number;
  /** Integers up to 2^53 in magnitude; the results are exact 128-bit bigint values. */
  convolveExact(x: ArrayLike<number | bigint>, k: ArrayLike<number | bigint>): bigint[];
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

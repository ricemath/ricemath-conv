import type { NumberForms } from "./number-forms.js";
export type { Ratio, RatioInput, RatioSamples } from "./number-forms.js";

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
export interface Functions extends NumberForms {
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
  /** Resampling and smoothing (calls 52 to 73). Arrays are signals, filters or standard uncertainties; `edge` is 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial (Savitzky-Golay only). */
  upfirdnLen(nx: number, nh: number, up: number, down: number): number;
  upfirdn(x: Samples, h: Samples, up: number, down: number): SampleResult;
  upfirdnU(x: Samples, h: Samples, sd: Samples, up: number, down: number): WithStdDev;
  resamplePolyLen(nx: number, up: number, down: number): number;
  kaiserFilterLen(up: number, down: number, halfWidth: number): number;
  kaiserLowpass(up: number, down: number, halfWidth: number, beta: number): SampleResult;
  resamplePoly(x: Samples, h: Samples, up: number, down: number): SampleResult;
  resamplePolyU(x: Samples, h: Samples, sd: Samples, up: number, down: number): WithStdDev;
  resamplePolyKaiser(x: Samples, up: number, down: number, halfWidth: number, beta: number): SampleResult;
  resampleFourier(x: Samples, m: number): SampleResult;
  resampleFourierU(x: Samples, sd: Samples, m: number): WithStdDev;
  savgolCoeffsWorkLen(window: number, degree: number): number;
  savgolFilterWorkLen(window: number, degree: number): number;
  savgolCoeffs(window: number, degree: number, deriv: number, delta: number): SampleResult;
  savgolFilter(x: Samples, window: number, degree: number, deriv: number, delta: number, edge: number, cval: number): SampleResult;
  savgolFilterU(x: Samples, sd: Samples, window: number, degree: number, deriv: number, delta: number, edge: number, cval: number): WithStdDev;
  gaussianKernelLen(sigma: number, truncate: number): number;
  gaussianKernel(sigma: number, order: number, truncate: number): SampleResult;
  gaussianFilter1d(x: Samples, sigma: number, order: number, truncate: number, edge: number, cval: number): SampleResult;
  gaussianFilter1dU(x: Samples, sd: Samples, sigma: number, order: number, truncate: number, edge: number, cval: number): WithStdDev;
  gaussianFilter2d(x: Samples, rows: number, cols: number, sigma0: number, sigma1: number, order0: number, order1: number, truncate: number, edge: number, cval: number): SampleResult;
  gaussianFilter3d(x: Samples, d0: number, d1: number, d2: number, sigma0: number, sigma1: number, sigma2: number, order0: number, order1: number, order2: number, truncate: number, edge: number, cval: number): SampleResult;
  /** Baseline correction and peaks (calls 74 to 90). The corrected curve is y minus the baseline. A peak has `position`, `width` and `prominence`. */
  baselineTwoRanges(x: Samples, y: Samples, left: Samples, right: Samples): BaselineResult;
  baselinePolynomial(x: Samples, y: Samples, degree: number, clips: number): BaselineResult;
  baselineAslsWorkLen(n: number): number;
  baselineAsls(y: Samples, lambda: number, p: number, maxIter: number, tol: number): BaselineResult & { iterations: number };
  baselineBlank(y: Samples, blank: Samples, scale: number): BaselineResult;
  baselineBlankU(y: Samples, blank: Samples, scale: number, sdY: Samples | number, sdBlank: Samples | number): BaselineResult & { stdDev: number[] };
  findPeaksWorkLen(n: number): number;
  findPeaks(x: Samples, y: Samples, limits?: PeakLimits): Peak[];
  peakArea(x: Samples, y: Samples, lo: number, hi: number): number;
  peakAreaBaseline(x: Samples, y: Samples, lo: number, hi: number): number;
  peakAreaU(x: Samples, y: Samples, sd: Samples | number, lo: number, hi: number): ScalarWithStdDev;
  peakAreaBaselineU(x: Samples, y: Samples, sd: Samples | number, lo: number, hi: number): ScalarWithStdDev;
  peakResolution(a: PeakShape, b: PeakShape): number;
  peakResolutionU(a: PeakShape, b: PeakShape, stdPosition: Samples, stdWidth: Samples): ScalarWithStdDev;
  noiseStd(y: Samples): number;
  peakSnr(peak: PeakShape, noise: number): number;
  peakSnrU(peak: PeakShape, noise: number, stdProminence: number, stdNoise: number): ScalarWithStdDev;
}
export interface BaselineResult { baseline: number[]; corrected: number[]; }
export interface ScalarWithStdDev { value: number; stdDev: number; }
export interface PeakShape { position?: number; width?: number; prominence?: number; }
export interface PeakLimits { minHeight?: number; minProminence?: number; minDistance?: number; minWidth?: number; widthFraction?: number; }
export interface Peak { index: number; position: number; height: number; fitHeight: number; prominence: number; leftBase: number; rightBase: number; width: number; leftX: number; rightX: number; }
export interface ConvModule {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, loads the conv.wasm file packaged next to conv.js. */
export function load(source?:ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<ConvModule>;

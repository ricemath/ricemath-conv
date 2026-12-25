import { ConvError, STATUS } from "../../wasm/js/conv.js";
import { call, engine, integer } from "./engine.ts";

/**
 * Return the output length for the selected convolution mode.
 * @customfunction OUTPUT_LEN
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295; at most nx for valid.
 * @param mode Mode code: 0 full, 1 same, 2 valid (unitless integer).
 * @returns Output length in samples.
 */
export function output_len(nx: number, nk: number, mode: number): number {
  return call(() =>
    engine().f64.outputLen(integer(nx, "nx"), integer(nk, "nk"), integer(mode, "mode", 0, 2)),
  );
}

/**
 * Return the smallest power of two at least nx + nk - 1.
 * @customfunction FFT_LEN
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @returns FFT length in samples, fitting wasm32 usize.
 */
export function fft_len(nx: number, nk: number): number {
  return call(() => engine().f64.fftLen(integer(nx, "nx"), integer(nk, "nk")));
}

/**
 * Return the FFT scratch length, 2 L + L / 2 for L = fft_len(nx, nk).
 * @customfunction FFT_SCRATCH_LEN
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @returns Scratch length in complex values, fitting wasm32 usize.
 */
export function fft_scratch_len(nx: number, nk: number): number {
  return call(() => engine().f64.fftScratchLen(integer(nx, "nx"), integer(nk, "nk")));
}

/**
 * Return the overlap-add FFT length, min(fft_len(nx, nk), next power of two of 8 nk).
 * @customfunction OA_BLOCK_LEN
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @returns FFT length in samples; uses fft_len if 8 nk or its power of two overflows.
 */
export function oa_block_len(nx: number, nk: number): number {
  return call(() => engine().f64.oaBlockLen(integer(nx, "nx"), integer(nk, "nk")));
}
// Excel ranges flatten in row order; sample results spill down a column.
type Range = number[][];
const f64 = (): ReturnType<typeof engine>["f64"] => engine().f64;
type Axis = (x: Range, shape: Range, axis: number, k: Range, mode: number) => Range;
const idx = integer;
const dimensions = (shape: Range): [number, number] => {
  const values = shape.flat();
  idx(values.length, "shape", 2, 2);
  return [idx(Number(values[0]), "shape"), idx(Number(values[1]), "shape")];
};
const lengths = (lens: Range): number[] => lens.flat().map((n) => idx(n, "lens"));
const samples = (fn: () => number[]): Range => call(() => fn().map((v) => [v]));
const modeCode = (mode: number): number => idx(mode, "mode", 0, 2);
type LinearMember =
  `${"" | "fft" | "oa"}${"convolve" | "correlate"}` | `${"convolve" | "correlate"}Auto`;
const linear =
  (member: LinearMember): ((x: Range, k: Range, mode: number) => Range) =>
  (x, k, mode) =>
    samples(() => f64()[member](x.flat(), k.flat(), modeCode(mode)));
const pair = (nx: number, nk: number): [number, number] => [idx(nx, "nx"), idx(nk, "nk")];
// Costs are even; the odd wasm32 maximum denotes saturation.
const count = (value: number): number => idx(value, "cost", 0, 4294967294);
const axisCode = (axis: number): number => idx(axis, "axis", 0, 1);
const flag = (value: number, name: string): number => idx(value, name, 0, 1);
const along =
  (member: "convolveAxis" | "correlateAxis"): Axis =>
  (x, shape, axis, k, mode) =>
    samples(() =>
      f64()[member](x.flat(), ...dimensions(shape), axisCode(axis), k.flat(), modeCode(mode)),
    );
/** Return overlap-add scratch length.
 * @customfunction OA_SCRATCH_LEN
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @returns Complex values, 2 N + N / 2. */
export const oa_scratch_len = (nx: number, nk: number): number =>
  call(() => f64().oaScratchLen(idx(nx, "nx"), idx(nk, "nk")));
/** Return overlap-save scratch length.
 * @customfunction STREAM_SCRATCH_LEN
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @param block Block size in samples, integer 1..4294967295.
 * @returns Complex values, 2 N + N / 2. */
export const stream_scratch_len = (nk: number, block: number): number =>
  call(() => f64().streamScratchLen(idx(nk, "nk"), idx(block, "block")));
/** Return Wiener scratch length.
 * @customfunction WIENER_SCRATCH_LEN
 * @param ny Signal length in samples, power of two in 1..4294967295.
 * @returns Complex values, 2 ny + ny / 2. */
export const wiener_scratch_len = (ny: number): number =>
  call(() => f64().wienerScratchLen(idx(ny, "ny")));
/** Compute circular convolution.
 * @customfunction CIRCULAR_CONVOLVE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Kernel samples, length 1..x length.
 * @returns Column of x length, in sample product units. */
export const circular_convolve = (x: Range, k: Range): Range =>
  samples(() => f64().circularConvolve(x.flat(), k.flat()));
/** Compute row-major circular 2-D convolution.
 * @customfunction CIRCULAR_CONVOLVE_2D
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param rows Signal rows, integer 1..4294967295 dividing x length.
 * @param k Kernel samples; each dimension at most the signal dimension.
 * @param k_rows Kernel rows, integer 1..4294967295 dividing k length.
 * @returns Column in row order, in sample product units. */
export const circular_convolve_2d = (x: Range, rows: number, k: Range, k_rows: number): Range =>
  samples(() =>
    f64().circularConvolve2d(x.flat(), idx(rows, "rows"), k.flat(), idx(k_rows, "k_rows")),
  );
/** Compute circular correlation.
 * @customfunction CIRCULAR_CORRELATE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Kernel samples, length 1..x length.
 * @returns Column of x length, in sample product units. */
export const circular_correlate = (x: Range, k: Range): Range =>
  samples(() => f64().circularCorrelate(x.flat(), k.flat()));
/** Compute row-major circular 2-D correlation.
 * @customfunction CIRCULAR_CORRELATE_2D
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param rows Signal rows, integer 1..4294967295 dividing x length.
 * @param k Kernel samples; each dimension at most the signal dimension.
 * @param k_rows Kernel rows, integer 1..4294967295 dividing k length.
 * @returns Column in row order, in sample product units. */
export const circular_correlate_2d = (x: Range, rows: number, k: Range, k_rows: number): Range =>
  samples(() =>
    f64().circularCorrelate2d(x.flat(), idx(rows, "rows"), k.flat(), idx(k_rows, "k_rows")),
  );
/** Compute direct linear convolution.
 * @customfunction CONVOLVE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export const convolve = linear("convolve");
/** Compute direct linear correlation.
 * @customfunction CORRELATE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export const correlate = linear("correlate");
/** Compute FFT linear convolution.
 * @customfunction FFTCONVOLVE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export const fftconvolve = linear("fftconvolve");
/** Compute FFT linear correlation.
 * @customfunction FFTCORRELATE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export const fftcorrelate = linear("fftcorrelate");
/** Compute overlap-add convolution.
 * @customfunction OACONVOLVE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export const oaconvolve = linear("oaconvolve");
/** Compute overlap-add correlation.
 * @customfunction OACORRELATE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export const oacorrelate = linear("oacorrelate");
/** Choose a method and convolve.
 * @customfunction CONVOLVE_AUTO
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export const convolve_auto = linear("convolveAuto");
/** Choose a method and correlate.
 * @customfunction CORRELATE_AUTO
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export const correlate_auto = linear("correlateAuto");
/** Return deterministic operation cost.
 * @customfunction METHOD_COST
 * @param method Unitless code: 0 direct, 1 FFT, 2 overlap-add.
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @param complex Unitless flag: 0 real, 1 complex.
 * @returns Real operation count; counts above 4294967295 give a numeric error. */
export const method_cost = (method: number, nx: number, nk: number, complex: number): number =>
  call(() =>
    count(f64().methodCost(idx(method, "method", 0, 2), ...pair(nx, nk), flag(complex, "complex"))),
  );
/** Choose the least-cost method; ties prefer direct, then FFT.
 * @customfunction CHOOSE_METHOD
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @param complex Unitless flag: 0 real, 1 complex.
 * @param finite Unitless flag: 0 non-finite (chooses direct), 1 finite.
 * @returns Unitless method code: 0 direct, 1 FFT, 2 overlap-add. */
export const choose_method = (nx: number, nk: number, complex: number, finite: number): number =>
  call(() => f64().chooseMethod(...pair(nx, nk), flag(complex, "complex"), flag(finite, "finite")));
/** Process concatenated jagged signals.
 * @customfunction CONVOLVE_BATCH
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param lens Signal lengths in samples, positive wasm32 integers summing to x length.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Concatenated column in sample product units. */
export const convolve_batch = (x: Range, lens: Range, k: Range, mode: number): Range =>
  samples(() => f64().convolveBatch(x.flat(), lengths(lens), k.flat(), modeCode(mode)));
/** Process lanes of a row-major matrix.
 * @customfunction CONVOLVE_AXIS
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param shape Two positive wasm32 dimensions in samples, product equal to x length.
 * @param axis Unitless axis code: 0 rows, 1 columns.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in row order, in sample product units. */
export const convolve_axis = along("convolveAxis");
/** Process concatenated jagged signals.
 * @customfunction CORRELATE_BATCH
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param lens Signal lengths in samples, positive wasm32 integers summing to x length.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Concatenated column in sample product units. */
export const correlate_batch = (x: Range, lens: Range, k: Range, mode: number): Range =>
  samples(() => f64().correlateBatch(x.flat(), lengths(lens), k.flat(), modeCode(mode)));
/** Process lanes of a row-major matrix.
 * @customfunction CORRELATE_AXIS
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param shape Two positive wasm32 dimensions in samples, product equal to x length.
 * @param axis Unitless axis code: 0 rows, 1 columns.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in row order, in sample product units. */
export const correlate_axis = along("correlateAxis");
/** Compute full one-shot overlap-save convolution.
 * @customfunction OVERLAP_SAVE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param block Block size in samples, integer 1..4294967295.
 * @returns Column of nx + nk - 1 samples, in sample product units. */
export const overlap_save = (x: Range, k: Range, block: number): Range =>
  samples(() => f64().overlapSave(x.flat(), k.flat(), idx(block, "block")));
/** Compute full direct FIR convolution.
 * @customfunction DIRECT_FIR
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @returns Column of nx + nk - 1 samples, in sample product units. */
export const direct_fir = (x: Range, k: Range): Range =>
  samples(() => f64().directFir(x.flat(), k.flat()));
/** Estimate a circularly blurred signal.
 * @customfunction WIENER_DECONVOLVE
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @param snr Signal-to-noise ratio, finite and positive, unitless.
 * @returns Estimated sample column. */
export const wiener_deconvolve = (y: Range, k: Range, snr: number): Range =>
  samples(() => f64().wienerDeconvolve(y.flat(), k.flat(), snr));
/** Estimate using noise-to-signal ratios at DFT indices.
 * @customfunction WIENER_DECONVOLVE_NSR
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @param nsr Unitless finite positive ratios, exactly y length.
 * @returns Estimated sample column. */
export const wiener_deconvolve_nsr = (y: Range, k: Range, nsr: Range): Range =>
  samples(() => f64().wienerDeconvolveNsr(y.flat(), k.flat(), nsr.flat()));
/** Return the circular Tikhonov GCV score.
 * @customfunction TIKHONOV_GCV
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @param lambda Regularization parameter, finite and positive, in squared kernel units.
 * @returns GCV score in squared observed sample units. */
export const tikhonov_gcv = (y: Range, k: Range, lambda: number): number =>
  call(() => f64().tikhonovGcv(y.flat(), k.flat(), lambda));
/** Estimate by circular Richardson-Lucy iterations.
 * @customfunction RICHARDSON_LUCY
 * @param y Nonempty finite nonnegative observed samples in row order.
 * @param k Finite nonnegative kernel, positive sum, length 1..y length.
 * @param iterations Iteration count, unitless integer 1..4294967295.
 * @returns Estimated sample column. */
export const richardson_lucy = (y: Range, k: Range, iterations: number): Range =>
  samples(() => f64().richardsonLucy(y.flat(), k.flat(), idx(iterations, "iterations")));
interface Pairs {
  value: number[];
  stdDev: number[];
}
const sdArg = (value: Range): number[] => value.flat();
const pairs = (r: Pairs): Range => r.value.map((v, i) => [v, r.stdDev[i] ?? 0]);
const linearU = (
  member: LinearMember,
  x: Range,
  k: Range,
  mode: number,
  sd: Range,
  sdk: Range,
): Range =>
  call(() =>
    pairs(
      f64()[member](x.flat(), k.flat(), modeCode(mode), {
        stdDev: sdArg(sd),
        stdDevK: sdArg(sdk),
      }) as Pairs,
    ),
  );
const circularU = (
  member: "circularConvolve" | "circularCorrelate",
  x: Range,
  k: Range,
  sd: Range,
  sdk: Range,
): Range =>
  call(() => pairs(f64()[member](x.flat(), k.flat(), { stdDev: sdArg(sd), stdDevK: sdArg(sdk) })));
/** Compute direct convolution with standard uncertainties.
 * @customfunction CONVOLVE_U
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @param std_dev Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @param std_dev_k Kernel standard uncertainty: one number or one per sample; use 0 for none.
 * @returns Two columns: value in sample product units, standard uncertainty. */
export const convolve_u = (
  x: Range,
  k: Range,
  mode: number,
  std_dev: Range,
  std_dev_k: Range,
): Range => linearU("convolve", x, k, mode, std_dev, std_dev_k);
/** Compute direct correlation with standard uncertainties.
 * @customfunction CORRELATE_U
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @param std_dev Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @param std_dev_k Kernel standard uncertainty: one number or one per sample; use 0 for none.
 * @returns Two columns: value in sample product units, standard uncertainty. */
export const correlate_u = (
  x: Range,
  k: Range,
  mode: number,
  std_dev: Range,
  std_dev_k: Range,
): Range => linearU("correlate", x, k, mode, std_dev, std_dev_k);
/** Compute FFT convolution with standard uncertainties.
 * @customfunction FFTCONVOLVE_U
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @param std_dev Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @param std_dev_k Kernel standard uncertainty: one number or one per sample; use 0 for none.
 * @returns Two columns: value in sample product units, standard uncertainty. */
export const fftconvolve_u = (
  x: Range,
  k: Range,
  mode: number,
  std_dev: Range,
  std_dev_k: Range,
): Range => linearU("fftconvolve", x, k, mode, std_dev, std_dev_k);
/** Compute FFT correlation with standard uncertainties.
 * @customfunction FFTCORRELATE_U
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @param std_dev Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @param std_dev_k Kernel standard uncertainty: one number or one per sample; use 0 for none.
 * @returns Two columns: value in sample product units, standard uncertainty. */
export const fftcorrelate_u = (
  x: Range,
  k: Range,
  mode: number,
  std_dev: Range,
  std_dev_k: Range,
): Range => linearU("fftcorrelate", x, k, mode, std_dev, std_dev_k);
/** Compute overlap-add convolution with standard uncertainties.
 * @customfunction OACONVOLVE_U
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @param std_dev Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @param std_dev_k Kernel standard uncertainty: one number or one per sample; use 0 for none.
 * @returns Two columns: value in sample product units, standard uncertainty. */
export const oaconvolve_u = (
  x: Range,
  k: Range,
  mode: number,
  std_dev: Range,
  std_dev_k: Range,
): Range => linearU("oaconvolve", x, k, mode, std_dev, std_dev_k);
/** Compute overlap-add correlation with standard uncertainties.
 * @customfunction OACORRELATE_U
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @param std_dev Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @param std_dev_k Kernel standard uncertainty: one number or one per sample; use 0 for none.
 * @returns Two columns: value in sample product units, standard uncertainty. */
export const oacorrelate_u = (
  x: Range,
  k: Range,
  mode: number,
  std_dev: Range,
  std_dev_k: Range,
): Range => linearU("oacorrelate", x, k, mode, std_dev, std_dev_k);
/** Compute circular convolution with standard uncertainties.
 * @customfunction CIRCULAR_CONVOLVE_U
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Kernel samples, length 1..x length.
 * @param std_dev Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @param std_dev_k Kernel standard uncertainty: one number or one per sample; use 0 for none.
 * @returns Two columns: value in sample product units, standard uncertainty. */
export const circular_convolve_u = (x: Range, k: Range, std_dev: Range, std_dev_k: Range): Range =>
  circularU("circularConvolve", x, k, std_dev, std_dev_k);
/** Compute circular correlation with standard uncertainties.
 * @customfunction CIRCULAR_CORRELATE_U
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Kernel samples, length 1..x length.
 * @param std_dev Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @param std_dev_k Kernel standard uncertainty: one number or one per sample; use 0 for none.
 * @returns Two columns: value in sample product units, standard uncertainty. */
export const circular_correlate_u = (x: Range, k: Range, std_dev: Range, std_dev_k: Range): Range =>
  circularU("circularCorrelate", x, k, std_dev, std_dev_k);
/** Estimate a circularly blurred signal with standard uncertainties.
 * @customfunction WIENER_DECONVOLVE_U
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @param snr Signal-to-noise ratio, finite and positive, unitless.
 * @param std_dev Observed standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @returns Two columns: estimated sample, standard uncertainty (first-derivative propagation). */
export const wiener_deconvolve_u = (y: Range, k: Range, snr: number, std_dev: Range): Range =>
  call(() => pairs(f64().wienerDeconvolve(y.flat(), k.flat(), snr, { stdDev: sdArg(std_dev) })));
/** Estimate with noise-to-signal ratios and standard uncertainties.
 * @customfunction WIENER_DECONVOLVE_NSR_U
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @param nsr Unitless finite positive ratios, exactly y length.
 * @param std_dev Observed standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @returns Two columns: estimated sample, standard uncertainty (first-derivative propagation). */
export const wiener_deconvolve_nsr_u = (y: Range, k: Range, nsr: Range, std_dev: Range): Range =>
  call(() =>
    pairs(f64().wienerDeconvolveNsr(y.flat(), k.flat(), nsr.flat(), { stdDev: sdArg(std_dev) })),
  );
/** Return the circular Tikhonov GCV score with its standard uncertainty.
 * @customfunction TIKHONOV_GCV_U
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @param lambda Regularization parameter, finite and positive, in squared kernel units.
 * @param std_dev Observed standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @returns One row of two cells: score and standard uncertainty, squared observed sample units. */
export const tikhonov_gcv_u = (y: Range, k: Range, lambda: number, std_dev: Range): Range =>
  call(() => {
    const r = f64().tikhonovGcv(y.flat(), k.flat(), lambda, { stdDev: sdArg(std_dev) });
    return [[r.value, r.stdDev]];
  });
/** Choose lambda by the L-curve and deconvolve.
 * @customfunction TIKHONOV_LCURVE
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @returns Column: the chosen lambda (squared kernel units) first, then the estimated samples. */
export const tikhonov_lcurve = (y: Range, k: Range): Range =>
  call(() => {
    const r = f64().tikhonovLcurve(y.flat(), k.flat());
    return [[r.lambda], ...r.value.map((v) => [v])];
  });
/** Choose lambda by the L-curve and deconvolve, with standard uncertainties.
 * @customfunction TIKHONOV_LCURVE_U
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @param std_dev Observed standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @returns Two columns: first row is lambda and 0 (lambda has no reported uncertainty); then estimate and standard uncertainty. */
export const tikhonov_lcurve_u = (y: Range, k: Range, std_dev: Range): Range =>
  call(() => {
    const r = f64().tikhonovLcurve(y.flat(), k.flat(), { stdDev: sdArg(std_dev) });
    return [[r.lambda, 0], ...pairs(r)];
  });
const triple = (shape: Range, name: string): number[] => {
  const values = shape.flat();
  idx(values.length, name, 3, 3);
  return values.map((n) => idx(n, name));
};
/** Compute row-major 3-D linear convolution.
 * @customfunction CONVOLVE_3D
 * @param x Nonempty signal samples in row-major order, IEEE doubles.
 * @param shape Three signal dimensions in samples, product equal to x length.
 * @param k Nonempty kernel samples in row-major order, IEEE doubles.
 * @param k_shape Three kernel dimensions in samples, product equal to k length.
 * @param mode Unitless code: 0 full, 1 same, 2 valid.
 * @returns Column in row-major order, in sample product units. */
export const convolve_3d = (
  x: Range,
  shape: Range,
  k: Range,
  k_shape: Range,
  mode: number,
): Range =>
  samples(() =>
    f64().convolve3d(
      x.flat(),
      triple(shape, "shape"),
      k.flat(),
      triple(k_shape, "k_shape"),
      modeCode(mode),
    ),
  );
/** Compute row-major 3-D linear convolution with standard uncertainties.
 * @customfunction CONVOLVE_3D_U
 * @param x Nonempty signal samples in row-major order, IEEE doubles.
 * @param shape Three signal dimensions in samples, product equal to x length.
 * @param k Nonempty kernel samples in row-major order, IEEE doubles.
 * @param k_shape Three kernel dimensions in samples, product equal to k length.
 * @param mode Unitless code: 0 full, 1 same, 2 valid.
 * @param std_dev Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.
 * @param std_dev_k Kernel standard uncertainty: one number or one per sample; use 0 for none.
 * @returns Two columns: value in sample product units, standard uncertainty. */
export const convolve_3d_u = (
  x: Range,
  shape: Range,
  k: Range,
  k_shape: Range,
  mode: number,
  std_dev: Range,
  std_dev_k: Range,
): Range =>
  call(() =>
    pairs(
      f64().convolve3d(
        x.flat(),
        triple(shape, "shape"),
        k.flat(),
        triple(k_shape, "k_shape"),
        modeCode(mode),
        {
          stdDev: sdArg(std_dev),
          stdDevK: sdArg(std_dev_k),
        },
      ),
    ),
  );
/** Compute row-major circular 3-D convolution.
 * @customfunction CIRCULAR_CONVOLVE_3D
 * @param x Nonempty signal samples in row-major order, IEEE doubles.
 * @param shape Three signal dimensions in samples, product equal to x length.
 * @param k Kernel samples in row-major order; each dimension at most the signal dimension.
 * @param k_shape Three kernel dimensions in samples, product equal to k length.
 * @returns Column in row-major order, in sample product units. */
export const circular_convolve_3d = (x: Range, shape: Range, k: Range, k_shape: Range): Range =>
  samples(() =>
    f64().circularConvolve3d(
      x.flat(),
      triple(shape, "shape"),
      k.flat(),
      triple(k_shape, "k_shape"),
    ),
  );
/** Convolve integers exactly.
 * @customfunction CONVOLVE_EXACT
 * @param x Nonempty integer samples in row order, magnitude at most 2^53.
 * @param k Nonempty integer kernel samples in row order, magnitude at most 2^53.
 * @returns Column of nx + nk - 1 exact sums; a sum beyond 2^53 gives a numeric error because a cell cannot hold it exactly. */
export const convolve_exact = (x: Range, k: Range): Range =>
  call(() =>
    f64()
      .convolveExact(x.flat(), k.flat())
      .map((v) => {
        if (v > 2n ** 53n || v < -(2n ** 53n)) {
          throw new ConvError(STATUS.INVALID_INPUT, "invalid_input", "result", "exceeds 2^53");
        }
        return [Number(v)];
      }),
  );
/** Return the output length of a 3-D convolution.
 * @customfunction OUTPUT_LEN_3D
 * @param shape Three signal dimensions in samples.
 * @param k_shape Three kernel dimensions in samples.
 * @param mode Unitless code: 0 full, 1 same, 2 valid.
 * @returns Output length in samples. */
export const output_len_3d = (shape: Range, k_shape: Range, mode: number): number =>
  call(() => f64().outputLen3d(triple(shape, "shape"), triple(k_shape, "k_shape"), modeCode(mode)));
/** Return the work length of the 3-D uncertainty convolution.
 * @customfunction U3_WORK_LEN
 * @param shape Three signal dimensions in samples.
 * @param k_shape Three kernel dimensions in samples.
 * @param mode Unitless code: 0 full, 1 same, 2 valid.
 * @returns Work length in doubles. */
export const u3_work_len = (shape: Range, k_shape: Range, mode: number): number =>
  call(() => f64().u3WorkLen(triple(shape, "shape"), triple(k_shape, "k_shape"), modeCode(mode)));
/** Return the work length of the uncertainty convolution.
 * @customfunction U_WORK_LEN
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @param mode Unitless code: 0 full, 1 same, 2 valid.
 * @returns Work length in doubles. */
export const u_work_len = (nx: number, nk: number, mode: number): number =>
  call(() => f64().uWorkLen(idx(nx, "nx"), idx(nk, "nk"), modeCode(mode)));
/** Return the scratch length of the exact convolution.
 * @customfunction EXACT_SCRATCH_LEN
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @returns Scratch length in values. */
export const exact_scratch_len = (nx: number, nk: number): number =>
  call(() => f64().exactScratchLen(idx(nx, "nx"), idx(nk, "nk")));
/** Tells you how many samples `upfirdn` gives.
 * @customfunction UPFIRDN_LEN
 * @param nx Signal length; at least 1.
 * @param nh Filter length; at least 1.
 * @param up Up-sampling factor; whole number, at least 1.
 * @param down Down-sampling factor; whole number, at least 1.
 * @returns One number. */
export const upfirdn_len = (nx: number, nh: number, up: number, down: number): number =>
  call(() => f64().upfirdnLen(idx(nx, "nx"), idx(nh, "nh"), idx(up, "up"), idx(down, "down")));
/** Up-samples, filters and down-samples a signal in one pass.
 * @customfunction UPFIRDN
 * @param x Signal samples; at least one sample.
 * @param h Filter taps; odd length for the resampling filters; at least one tap.
 * @param up Up-sampling factor; whole number, at least 1.
 * @param down Down-sampling factor; whole number, at least 1.
 * @returns Column of samples. */
export const upfirdn = (x: Range, h: Range, up: number, down: number): Range =>
  samples(() => f64().upfirdn(x.flat(), h.flat(), idx(up, "up"), idx(down, "down")));
/** Does `upfirdn` and also gives the uncertainty of each output.
 * @customfunction UPFIRDN_U
 * @param x Signal samples; at least one sample.
 * @param h Filter taps; odd length for the resampling filters; at least one tap.
 * @param std_dev Standard uncertainty of each sample; same length as `x`; finite, not negative.
 * @param up Up-sampling factor; whole number, at least 1.
 * @param down Down-sampling factor; whole number, at least 1.
 * @returns Two columns: value, standard uncertainty. */
export const upfirdn_u = (x: Range, h: Range, std_dev: Range, up: number, down: number): Range =>
  call(() =>
    pairs(f64().upfirdnU(x.flat(), h.flat(), sdArg(std_dev), idx(up, "up"), idx(down, "down"))),
  );
/** Tells you how many samples `resamplePoly` gives.
 * @customfunction RESAMPLE_POLY_LEN
 * @param nx Signal length; at least 1.
 * @param up Up-sampling factor; whole number, at least 1.
 * @param down Down-sampling factor; whole number, at least 1.
 * @returns One number. */
export const resample_poly_len = (nx: number, up: number, down: number): number =>
  call(() => f64().resamplePolyLen(idx(nx, "nx"), idx(up, "up"), idx(down, "down")));
/** Tells you how many taps `kaiserLowpass` gives.
 * @customfunction KAISER_FILTER_LEN
 * @param up Up-sampling factor; whole number, at least 1.
 * @param down Down-sampling factor; whole number, at least 1.
 * @param halfWidth Half width of the filter, in input samples at the lower rate; whole number, at least 1.
 * @returns One number. */
export const kaiser_filter_len = (up: number, down: number, halfWidth: number): number =>
  call(() => f64().kaiserFilterLen(idx(up, "up"), idx(down, "down"), idx(halfWidth, "halfWidth")));
/** Designs a low-pass filter with a Kaiser window for resampling.
 * @customfunction KAISER_LOWPASS
 * @param up Up-sampling factor; whole number, at least 1.
 * @param down Down-sampling factor; whole number, at least 1.
 * @param halfWidth Half width of the filter; whole number, at least 1.
 * @param beta Window shape; 0 to 100.
 * @returns Column of samples. */
export const kaiser_lowpass = (up: number, down: number, halfWidth: number, beta: number): Range =>
  samples(() =>
    f64().kaiserLowpass(idx(up, "up"), idx(down, "down"), idx(halfWidth, "halfWidth"), beta),
  );
/** Changes the sample rate by the ratio `up / down` with your filter.
 * @customfunction RESAMPLE_POLY
 * @param x Signal samples; at least one sample.
 * @param h Filter taps; odd length for the resampling filters; at least one tap.
 * @param up Up-sampling factor; whole number, at least 1.
 * @param down Down-sampling factor; whole number, at least 1.
 * @returns Column of samples. */
export const resample_poly = (x: Range, h: Range, up: number, down: number): Range =>
  samples(() => f64().resamplePoly(x.flat(), h.flat(), idx(up, "up"), idx(down, "down")));
/** Does `resamplePoly` and also gives the uncertainty of each output.
 * @customfunction RESAMPLE_POLY_U
 * @param x Signal samples; at least one sample.
 * @param h Filter taps; odd length for the resampling filters; at least one tap.
 * @param std_dev Standard uncertainty of each sample; same length as `x`; finite, not negative.
 * @param up Up-sampling factor; whole number, at least 1.
 * @param down Down-sampling factor; whole number, at least 1.
 * @returns Two columns: value, standard uncertainty. */
export const resample_poly_u = (
  x: Range,
  h: Range,
  std_dev: Range,
  up: number,
  down: number,
): Range =>
  call(() =>
    pairs(
      f64().resamplePolyU(x.flat(), h.flat(), sdArg(std_dev), idx(up, "up"), idx(down, "down")),
    ),
  );
/** Changes the sample rate by `up / down` with a Kaiser filter that it designs.
 * @customfunction RESAMPLE_POLY_KAISER
 * @param x Signal samples; at least one sample.
 * @param up Up-sampling factor; whole number, at least 1.
 * @param down Down-sampling factor; whole number, at least 1.
 * @param halfWidth Half width of the filter; whole number, at least 1.
 * @param beta Window shape; 0 to 100.
 * @returns Column of samples. */
export const resample_poly_kaiser = (
  x: Range,
  up: number,
  down: number,
  halfWidth: number,
  beta: number,
): Range =>
  samples(() =>
    f64().resamplePolyKaiser(
      x.flat(),
      idx(up, "up"),
      idx(down, "down"),
      idx(halfWidth, "halfWidth"),
      beta,
    ),
  );
/** Changes a signal to `m` samples by cutting or padding its spectrum.
 * @customfunction RESAMPLE_FOURIER
 * @param x Signal samples; at least one sample.
 * @param m Output length; at least 1.
 * @returns Column of samples. */
export const resample_fourier = (x: Range, m: number): Range =>
  samples(() => f64().resampleFourier(x.flat(), idx(m, "m")));
/** Does `resampleFourier` and also gives the uncertainty of each output.
 * @customfunction RESAMPLE_FOURIER_U
 * @param x Signal samples; at least one sample.
 * @param std_dev Standard uncertainty of each sample; same length as `x`; finite, not negative.
 * @param m Output length; at least 1.
 * @returns Two columns: value, standard uncertainty. */
export const resample_fourier_u = (x: Range, std_dev: Range, m: number): Range =>
  call(() => pairs(f64().resampleFourierU(x.flat(), sdArg(std_dev), idx(m, "m"))));
/** Tells you the work length for `savgolCoeffs`.
 * @customfunction SAVGOL_COEFFS_WORK_LEN
 * @param window Window length; odd, at least 1.
 * @param degree Polynomial degree; less than `window`.
 * @returns One number. */
export const savgol_coeffs_work_len = (window: number, degree: number): number =>
  call(() => f64().savgolCoeffsWorkLen(idx(window, "window"), idx(degree, "degree", 0)));
/** Tells you the work length for `savgolFilter`.
 * @customfunction SAVGOL_FILTER_WORK_LEN
 * @param window Window length; odd, at least 1.
 * @param degree Polynomial degree; less than `window`.
 * @returns One number. */
export const savgol_filter_work_len = (window: number, degree: number): number =>
  call(() => f64().savgolFilterWorkLen(idx(window, "window"), idx(degree, "degree", 0)));
/** Gives the Savitzky-Golay weights for smoothing or for a derivative.
 * @customfunction SAVGOL_COEFFS
 * @param window Window length; odd, at least 1.
 * @param degree Polynomial degree; less than `window`.
 * @param deriv Derivative order; at most `degree`.
 * @param delta Spacing of the samples; finite, above 0.
 * @returns Column of samples. */
export const savgol_coeffs = (
  window: number,
  degree: number,
  deriv: number,
  delta: number,
): Range =>
  samples(() =>
    f64().savgolCoeffs(
      idx(window, "window"),
      idx(degree, "degree", 0),
      idx(deriv, "deriv", 0),
      delta,
    ),
  );
/** Smooths a signal, or takes its derivative, with a Savitzky-Golay filter.
 * @customfunction SAVGOL_FILTER
 * @param x Signal samples; at least one sample.
 * @param window Window length; odd, at least 1.
 * @param degree Polynomial degree; less than `window`.
 * @param deriv Derivative order; at most `degree`.
 * @param delta Spacing of the samples; finite, above 0.
 * @param edge How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).
 * @param cval Value read past the ends when `edge` is `2`; finite.
 * @returns Column of samples. */
export const savgol_filter = (
  x: Range,
  window: number,
  degree: number,
  deriv: number,
  delta: number,
  edge: number,
  cval: number,
): Range =>
  samples(() =>
    f64().savgolFilter(
      x.flat(),
      idx(window, "window"),
      idx(degree, "degree", 0),
      idx(deriv, "deriv", 0),
      delta,
      idx(edge, "edge", 0),
      cval,
    ),
  );
/** Does `savgolFilter` and also gives the uncertainty of each output.
 * @customfunction SAVGOL_FILTER_U
 * @param x Signal samples; at least one sample.
 * @param std_dev Standard uncertainty of each sample; same length as `x`; finite, not negative.
 * @param window Window length; odd, at least 1.
 * @param degree Polynomial degree; less than `window`.
 * @param deriv Derivative order; at most `degree`.
 * @param delta Spacing of the samples; finite, above 0.
 * @param edge How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).
 * @param cval Value read past the ends when `edge` is `2`; finite.
 * @returns Two columns: value, standard uncertainty. */
export const savgol_filter_u = (
  x: Range,
  std_dev: Range,
  window: number,
  degree: number,
  deriv: number,
  delta: number,
  edge: number,
  cval: number,
): Range =>
  call(() =>
    pairs(
      f64().savgolFilterU(
        x.flat(),
        sdArg(std_dev),
        idx(window, "window"),
        idx(degree, "degree", 0),
        idx(deriv, "deriv", 0),
        delta,
        idx(edge, "edge", 0),
        cval,
      ),
    ),
  );
/** Tells you how many taps `gaussianKernel` gives.
 * @customfunction GAUSSIAN_KERNEL_LEN
 * @param sigma Standard deviation of the Gaussian; finite, above 0.
 * @param truncate Cut-off in standard deviations; finite, above 0.
 * @returns One number. */
export const gaussian_kernel_len = (sigma: number, truncate: number): number =>
  call(() => f64().gaussianKernelLen(sigma, truncate));
/** Gives the weights of a Gaussian filter or of its first or second derivative.
 * @customfunction GAUSSIAN_KERNEL
 * @param sigma Standard deviation of the Gaussian; finite, above 0.
 * @param order Derivative order; `0`, `1` or `2`.
 * @param truncate Cut-off in standard deviations; finite, above 0.
 * @returns Column of samples. */
export const gaussian_kernel = (sigma: number, order: number, truncate: number): Range =>
  samples(() => f64().gaussianKernel(sigma, idx(order, "order", 0), truncate));
/** Smooths a signal with a Gaussian filter.
 * @customfunction GAUSSIAN_FILTER_1D
 * @param x Signal samples; at least one sample.
 * @param sigma Standard deviation of the Gaussian; finite, above 0.
 * @param order Derivative order; `0`, `1` or `2`.
 * @param truncate Cut-off in standard deviations; finite, above 0.
 * @param edge How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).
 * @param cval Value read past the ends when `edge` is `2`; finite.
 * @returns Column of samples. */
export const gaussian_filter_1d = (
  x: Range,
  sigma: number,
  order: number,
  truncate: number,
  edge: number,
  cval: number,
): Range =>
  samples(() =>
    f64().gaussianFilter1d(
      x.flat(),
      sigma,
      idx(order, "order", 0),
      truncate,
      idx(edge, "edge", 0),
      cval,
    ),
  );
/** Does `gaussianFilter1d` and also gives the uncertainty of each output.
 * @customfunction GAUSSIAN_FILTER_1D_U
 * @param x Signal samples; at least one sample.
 * @param std_dev Standard uncertainty of each sample; same length as `x`; finite, not negative.
 * @param sigma Standard deviation of the Gaussian; finite, above 0.
 * @param order Derivative order; `0`, `1` or `2`.
 * @param truncate Cut-off in standard deviations; finite, above 0.
 * @param edge How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).
 * @param cval Value read past the ends when `edge` is `2`; finite.
 * @returns Two columns: value, standard uncertainty. */
export const gaussian_filter_1d_u = (
  x: Range,
  std_dev: Range,
  sigma: number,
  order: number,
  truncate: number,
  edge: number,
  cval: number,
): Range =>
  call(() =>
    pairs(
      f64().gaussianFilter1dU(
        x.flat(),
        sdArg(std_dev),
        sigma,
        idx(order, "order", 0),
        truncate,
        idx(edge, "edge", 0),
        cval,
      ),
    ),
  );
/** Smooths a grid with a Gaussian filter along each axis.
 * @customfunction GAUSSIAN_FILTER_2D
 * @param x Grid values, row by row; `rows * cols` values.
 * @param rows Number of rows; at least 1.
 * @param cols Number of columns; at least 1.
 * @param sigma0 Sigma along rows; finite, above 0.
 * @param sigma1 Sigma along columns; finite, above 0.
 * @param order0 Derivative order along rows; `0`, `1` or `2`.
 * @param order1 Derivative order along columns; `0`, `1` or `2`.
 * @param truncate Cut-off in standard deviations; finite, above 0.
 * @param edge How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).
 * @param cval Value read past the ends when `edge` is `2`; finite.
 * @returns Column of samples. */
export const gaussian_filter_2d = (
  x: Range,
  rows: number,
  cols: number,
  sigma0: number,
  sigma1: number,
  order0: number,
  order1: number,
  truncate: number,
  edge: number,
  cval: number,
): Range =>
  samples(() =>
    f64().gaussianFilter2d(
      x.flat(),
      idx(rows, "rows"),
      idx(cols, "cols"),
      sigma0,
      sigma1,
      idx(order0, "order0", 0),
      idx(order1, "order1", 0),
      truncate,
      idx(edge, "edge", 0),
      cval,
    ),
  );
/** Smooths a block with a Gaussian filter along each axis.
 * @customfunction GAUSSIAN_FILTER_3D
 * @param x Block values, last axis fastest; `d0 * d1 * d2` values.
 * @param d0 Size of the first axis; at least 1.
 * @param d1 Size of the second axis; at least 1.
 * @param d2 Size of the third axis; at least 1.
 * @param sigma0 Sigma along axis 0; finite, above 0.
 * @param sigma1 Sigma along axis 1; finite, above 0.
 * @param sigma2 Sigma along axis 2; finite, above 0.
 * @param order0 Derivative order, axis 0; `0`, `1` or `2`.
 * @param order1 Derivative order, axis 1; `0`, `1` or `2`.
 * @param order2 Derivative order, axis 2; `0`, `1` or `2`.
 * @param truncate Cut-off in standard deviations; finite, above 0.
 * @param edge How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).
 * @param cval Value read past the ends when `edge` is `2`; finite.
 * @returns Column of samples. */
export const gaussian_filter_3d = (
  x: Range,
  d0: number,
  d1: number,
  d2: number,
  sigma0: number,
  sigma1: number,
  sigma2: number,
  order0: number,
  order1: number,
  order2: number,
  truncate: number,
  edge: number,
  cval: number,
): Range =>
  samples(() =>
    f64().gaussianFilter3d(
      x.flat(),
      idx(d0, "d0"),
      idx(d1, "d1"),
      idx(d2, "d2"),
      sigma0,
      sigma1,
      sigma2,
      idx(order0, "order0", 0),
      idx(order1, "order1", 0),
      idx(order2, "order2", 0),
      truncate,
      idx(edge, "edge", 0),
      cval,
    ),
  );
interface Baseline {
  baseline: number[];
  corrected: number[];
  stdDev?: number[];
}
const cols = (r: Baseline): Range =>
  call(() =>
    r.baseline.map((b, i) => [b, r.corrected[i] ?? 0, ...(r.stdDev ? [r.stdDev[i] ?? 0] : [])]),
  );
const x2 = (r: Range, name: string): number[] => {
  const v = r.flat();
  if (v.length !== 2)
    throw new ConvError(STATUS.INVALID_INPUT, "invalid_input", name, "must hold 2 numbers");
  return v;
};
const opt = (v: unknown): number | undefined => (typeof v === "number" ? v : undefined);
const one = (r: { value: number; stdDev: number }): Range => [[r.value, r.stdDev]];
interface PeakRow {
  index: number;
  position: number;
  height: number;
  fitHeight: number;
  prominence: number;
  leftBase: number;
  rightBase: number;
  width: number;
  leftX: number;
  rightX: number;
}
const peakRows = (peaks: PeakRow[]): Range =>
  peaks.map((p) => [
    p.index,
    p.position,
    p.height,
    p.fitHeight,
    p.prominence,
    p.leftBase,
    p.rightBase,
    p.width,
    p.leftX,
    p.rightX,
  ]);
/** Subtracts the straight line fitted through two stretches that hold no peak.
 * @customfunction BASELINE_TWO_RANGES
 * @param x Axis values; finite; at least 2 points inside the two ranges.
 * @param y Curve values; same length as `x`; finite.
 * @param left Left range as two cells: low, high; ends included.
 * @param right Right range as two cells: low, high; ends included.
 * @returns Two columns: baseline, corrected curve. */
export const baseline_two_ranges = (x: Range, y: Range, left: Range, right: Range): Range =>
  cols(f64().baselineTwoRanges(x.flat(), y.flat(), x2(left, "left"), x2(right, "right")));
/** Subtracts a low-degree polynomial fitted with clipping of the peaks.
 * @customfunction BASELINE_POLYNOMIAL
 * @param x Axis values; finite; at least two different values.
 * @param y Curve values; same length as `x`; finite.
 * @param degree Polynomial degree; whole number, 0 to 8, less than the number of points.
 * @param clips Number of clipping rounds; whole number, 0 or more.
 * @returns Two columns: baseline, corrected curve. */
export const baseline_polynomial = (x: Range, y: Range, degree: number, clips: number): Range =>
  cols(f64().baselinePolynomial(x.flat(), y.flat(), idx(degree, "degree"), idx(clips, "clips")));
/** Tells you the work length that `baseline_asls` needs.
 * @customfunction BASELINE_ASLS_WORK_LEN
 * @param n Number of points; whole number.
 * @returns One number. */
export const baseline_asls_work_len = (n: number): number =>
  call(() => f64().baselineAslsWorkLen(idx(n, "n")));
/** Subtracts a smooth baseline fitted with asymmetric penalized least squares.
 * @customfunction BASELINE_ASLS
 * @param y Curve values; at least 3; finite.
 * @param lambda Smoothness; finite, above 0; larger is stiffer.
 * @param p Weight of points above the baseline; between 0 and 1, ends not included.
 * @param max_iter Largest number of solves; whole number, at least 1.
 * @param tol Stop value relative to the largest absolute `y`; finite, not negative.
 * @returns Two columns: baseline, corrected curve. An error when the weights do not settle. */
export const baseline_asls = (
  y: Range,
  lambda: number,
  p: number,
  max_iter: number,
  tol: number,
): Range => cols(f64().baselineAsls(y.flat(), lambda, p, idx(max_iter, "max_iter"), tol));
/** Subtracts a measured blank curve times a scale factor.
 * @customfunction BASELINE_BLANK
 * @param y Curve values; finite.
 * @param blank Blank curve; same length as `y`; finite.
 * @param scale Scale factor; finite.
 * @returns Two columns: baseline, corrected curve. */
export const baseline_blank = (y: Range, blank: Range, scale: number): Range =>
  cols(f64().baselineBlank(y.flat(), blank.flat(), scale));
/** Does `baseline_blank` and also gives the uncertainty of each corrected value.
 * @customfunction BASELINE_BLANK_U
 * @param y Curve values; finite.
 * @param blank Blank curve; same length as `y`; finite.
 * @param scale Scale factor; finite.
 * @param std_y Standard uncertainty of `y`; one cell or one for each sample; not negative.
 * @param std_blank Standard uncertainty of `blank`; one cell or one for each sample; not negative.
 * @returns Three columns: baseline, corrected curve, standard uncertainty. */
export const baseline_blank_u = (
  y: Range,
  blank: Range,
  scale: number,
  std_y: Range,
  std_blank: Range,
): Range =>
  cols(f64().baselineBlankU(y.flat(), blank.flat(), scale, sdArg(std_y), sdArg(std_blank)));
/** Tells you the work length that `find_peaks` needs.
 * @customfunction FIND_PEAKS_WORK_LEN
 * @param n Number of points; whole number.
 * @returns One number. */
export const find_peaks_work_len = (n: number): number =>
  call(() => f64().findPeaksWorkLen(idx(n, "n")));
/** Finds the peaks of a curve and gives the position, height, width and more of each.
 * @customfunction FIND_PEAKS
 * @param x Axis values; finite; strictly increasing.
 * @param y Curve values; same length as `x`; finite.
 * @param min_height Lowest height to keep; leave empty or give text for no limit.
 * @param min_prominence Lowest prominence to keep; not negative; empty or text for no limit.
 * @param min_distance Smallest distance between kept peaks; not negative; empty or text for no limit.
 * @param min_width Smallest width to keep; not negative; empty or text for no limit.
 * @param width_fraction Fraction of the prominence below the top where the width is taken; above 0, at most 1; 0.5 is the half height.
 * @returns One row for each peak: index, position, height, fit height, prominence, left base, right base, width, left x, right x. */
export const find_peaks = (
  x: Range,
  y: Range,
  min_height: number,
  min_prominence: number,
  min_distance: number,
  min_width: number,
  width_fraction: number,
): Range =>
  peakRows(
    f64().findPeaks(x.flat(), y.flat(), {
      minHeight: opt(min_height),
      minProminence: opt(min_prominence),
      minDistance: opt(min_distance),
      minWidth: opt(min_width),
      widthFraction: width_fraction,
    }),
  );
/** Gives the area under the curve from `lo` to `hi`.
 * @customfunction PEAK_AREA
 * @param x Axis values; finite; strictly increasing.
 * @param y Curve values; same length as `x`; finite.
 * @param lo Start of the area; at least the first `x`, below `hi`.
 * @param hi End of the area; at most the last `x`.
 * @returns One number: area in x unit times y unit. */
export const peak_area = (x: Range, y: Range, lo: number, hi: number): number =>
  call(() => f64().peakArea(x.flat(), y.flat(), lo, hi));
/** Gives the area from `lo` to `hi` above the chord between the curve values at both ends.
 * @customfunction PEAK_AREA_BASELINE
 * @param x Axis values; finite; strictly increasing.
 * @param y Curve values; same length as `x`; finite.
 * @param lo Start of the area; at least the first `x`, below `hi`.
 * @param hi End of the area; at most the last `x`.
 * @returns One number: area in x unit times y unit. */
export const peak_area_baseline = (x: Range, y: Range, lo: number, hi: number): number =>
  call(() => f64().peakAreaBaseline(x.flat(), y.flat(), lo, hi));
/** Does `peak_area` and also gives the standard uncertainty.
 * @customfunction PEAK_AREA_U
 * @param x Axis values; finite; strictly increasing.
 * @param y Curve values; same length as `x`; finite.
 * @param std_dev Standard uncertainty of `y`; one cell or one for each sample; not negative.
 * @param lo Start of the area.
 * @param hi End of the area.
 * @returns One row, two columns: area, standard uncertainty. */
export const peak_area_u = (x: Range, y: Range, std_dev: Range, lo: number, hi: number): Range =>
  one(f64().peakAreaU(x.flat(), y.flat(), sdArg(std_dev), lo, hi));
/** Does `peak_area_baseline` and also gives the standard uncertainty.
 * @customfunction PEAK_AREA_BASELINE_U
 * @param x Axis values; finite; strictly increasing.
 * @param y Curve values; same length as `x`; finite.
 * @param std_dev Standard uncertainty of `y`; one cell or one for each sample; not negative.
 * @param lo Start of the area.
 * @param hi End of the area.
 * @returns One row, two columns: area, standard uncertainty. */
export const peak_area_baseline_u = (
  x: Range,
  y: Range,
  std_dev: Range,
  lo: number,
  hi: number,
): Range => one(f64().peakAreaBaselineU(x.flat(), y.flat(), sdArg(std_dev), lo, hi));
/** Gives the resolution of two peaks from their positions and widths.
 * @customfunction PEAK_RESOLUTION
 * @param position_a Position of peak a.
 * @param width_a Width of peak a; above 0.
 * @param position_b Position of peak b.
 * @param width_b Width of peak b; above 0.
 * @returns One number without unit. */
export const peak_resolution = (
  position_a: number,
  width_a: number,
  position_b: number,
  width_b: number,
): number =>
  call(() =>
    f64().peakResolution(
      { position: position_a, width: width_a },
      { position: position_b, width: width_b },
    ),
  );
/** Does `peak_resolution` and also gives the standard uncertainty.
 * @customfunction PEAK_RESOLUTION_U
 * @param position_a Position of peak a.
 * @param width_a Width of peak a; above 0.
 * @param position_b Position of peak b.
 * @param width_b Width of peak b; above 0.
 * @param std_position Standard uncertainty of the two positions as two cells; not negative.
 * @param std_width Standard uncertainty of the two widths as two cells; not negative.
 * @returns One row, two columns: resolution, standard uncertainty. */
export const peak_resolution_u = (
  position_a: number,
  width_a: number,
  position_b: number,
  width_b: number,
  std_position: Range,
  std_width: Range,
): Range =>
  one(
    f64().peakResolutionU(
      { position: position_a, width: width_a },
      { position: position_b, width: width_b },
      x2(std_position, "std_position"),
      x2(std_width, "std_width"),
    ),
  );
/** Gives the standard deviation of a stretch of curve that holds no peak.
 * @customfunction NOISE_STD
 * @param y Curve values; at least 2; finite.
 * @returns One number in the unit of `y`. */
export const noise_std = (y: Range): number => call(() => f64().noiseStd(y.flat()));
/** Gives the signal-to-noise ratio of a peak: prominence divided by noise.
 * @customfunction PEAK_SNR
 * @param prominence Prominence of the peak.
 * @param noise Noise value; finite, above 0.
 * @returns One number without unit. */
export const peak_snr = (prominence: number, noise: number): number =>
  call(() => f64().peakSnr({ prominence }, noise));
/** Does `peak_snr` and also gives the standard uncertainty.
 * @customfunction PEAK_SNR_U
 * @param prominence Prominence of the peak.
 * @param noise Noise value; finite, above 0.
 * @param std_prominence Standard uncertainty of the prominence; not negative.
 * @param std_noise Standard uncertainty of the noise; not negative.
 * @returns One row, two columns: ratio, standard uncertainty. */
export const peak_snr_u = (
  prominence: number,
  noise: number,
  std_prominence: number,
  std_noise: number,
): Range => one(f64().peakSnrU({ prominence }, noise, std_prominence, std_noise));

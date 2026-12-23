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

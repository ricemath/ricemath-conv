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
const samples = (fn: () => number[]): Range => call(() => fn().map((v) => [v]));
const modeCode = (mode: number): number => integer(mode, "mode", 0, 2);

/** Return overlap-add scratch length.
 * @customfunction OA_SCRATCH_LEN
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @returns Complex values, 2 N + N / 2. */
export function oa_scratch_len(nx: number, nk: number): number {
  return call(() => engine().f64.oaScratchLen(integer(nx, "nx"), integer(nk, "nk")));
}

/** Return overlap-save scratch length.
 * @customfunction STREAM_SCRATCH_LEN
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @param block Block size in samples, integer 1..4294967295.
 * @returns Complex values, 2 N + N / 2. */
export function stream_scratch_len(nk: number, block: number): number {
  return call(() => engine().f64.streamScratchLen(integer(nk, "nk"), integer(block, "block")));
}

/** Return Wiener scratch length.
 * @customfunction WIENER_SCRATCH_LEN
 * @param ny Signal length in samples, power of two in 1..4294967295.
 * @returns Complex values, 2 ny + ny / 2. */
export function wiener_scratch_len(ny: number): number {
  return call(() => engine().f64.wienerScratchLen(integer(ny, "ny")));
}

/** Compute circular convolution.
 * @customfunction CIRCULAR_CONVOLVE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Kernel samples, length 1..x length.
 * @returns Column of x length, in sample product units. */
export function circular_convolve(x: Range, k: Range): Range {
  return samples(() => engine().f64.circularConvolve(x.flat(), k.flat()));
}

/** Compute row-major circular 2-D convolution.
 * @customfunction CIRCULAR_CONVOLVE_2D
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param rows Signal rows, integer 1..4294967295 dividing x length.
 * @param k Kernel samples; each dimension at most the signal dimension.
 * @param k_rows Kernel rows, integer 1..4294967295 dividing k length.
 * @returns Column in row order, in sample product units. */
export function circular_convolve_2d(x: Range, rows: number, k: Range, k_rows: number): Range {
  return samples(() =>
    engine().f64.circularConvolve2d(
      x.flat(),
      integer(rows, "rows"),
      k.flat(),
      integer(k_rows, "k_rows"),
    ),
  );
}

/** Compute circular correlation.
 * @customfunction CIRCULAR_CORRELATE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Kernel samples, length 1..x length.
 * @returns Column of x length, in sample product units. */
export function circular_correlate(x: Range, k: Range): Range {
  return samples(() => engine().f64.circularCorrelate(x.flat(), k.flat()));
}

/** Compute row-major circular 2-D correlation.
 * @customfunction CIRCULAR_CORRELATE_2D
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param rows Signal rows, integer 1..4294967295 dividing x length.
 * @param k Kernel samples; each dimension at most the signal dimension.
 * @param k_rows Kernel rows, integer 1..4294967295 dividing k length.
 * @returns Column in row order, in sample product units. */
export function circular_correlate_2d(x: Range, rows: number, k: Range, k_rows: number): Range {
  return samples(() =>
    engine().f64.circularCorrelate2d(
      x.flat(),
      integer(rows, "rows"),
      k.flat(),
      integer(k_rows, "k_rows"),
    ),
  );
}

/** Compute direct linear convolution.
 * @customfunction CONVOLVE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export function convolve(x: Range, k: Range, mode: number): Range {
  return samples(() => engine().f64.convolve(x.flat(), k.flat(), modeCode(mode)));
}

/** Compute direct linear correlation.
 * @customfunction CORRELATE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export function correlate(x: Range, k: Range, mode: number): Range {
  return samples(() => engine().f64.correlate(x.flat(), k.flat(), modeCode(mode)));
}

/** Compute FFT linear convolution.
 * @customfunction FFTCONVOLVE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export function fftconvolve(x: Range, k: Range, mode: number): Range {
  return samples(() => engine().f64.fftconvolve(x.flat(), k.flat(), modeCode(mode)));
}

/** Compute FFT linear correlation.
 * @customfunction FFTCORRELATE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export function fftcorrelate(x: Range, k: Range, mode: number): Range {
  return samples(() => engine().f64.fftcorrelate(x.flat(), k.flat(), modeCode(mode)));
}

/** Compute overlap-add convolution.
 * @customfunction OACONVOLVE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export function oaconvolve(x: Range, k: Range, mode: number): Range {
  return samples(() => engine().f64.oaconvolve(x.flat(), k.flat(), modeCode(mode)));
}

/** Compute overlap-add correlation.
 * @customfunction OACORRELATE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export function oacorrelate(x: Range, k: Range, mode: number): Range {
  return samples(() => engine().f64.oacorrelate(x.flat(), k.flat(), modeCode(mode)));
}

/** Choose a method and convolve.
 * @customfunction CONVOLVE_AUTO
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export function convolve_auto(x: Range, k: Range, mode: number): Range {
  return samples(() => engine().f64.convolveAuto(x.flat(), k.flat(), modeCode(mode)));
}

/** Choose a method and correlate.
 * @customfunction CORRELATE_AUTO
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in sample product units. */
export function correlate_auto(x: Range, k: Range, mode: number): Range {
  return samples(() => engine().f64.correlateAuto(x.flat(), k.flat(), modeCode(mode)));
}

/** Return deterministic operation cost.
 * @customfunction METHOD_COST
 * @param method Unitless code: 0 direct, 1 FFT, 2 overlap-add.
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @param complex Unitless flag: 0 real, 1 complex.
 * @returns Real operation count, saturating at wasm32 usize maximum. */
export function method_cost(method: number, nx: number, nk: number, complex: number): number {
  return call(() =>
    engine().f64.methodCost(
      integer(method, "method", 0, 2),
      integer(nx, "nx"),
      integer(nk, "nk"),
      integer(complex, "complex", 0, 1),
    ),
  );
}

/** Choose the least-cost method; ties prefer direct, then FFT.
 * @customfunction CHOOSE_METHOD
 * @param nx Signal length in samples, integer 1..4294967295.
 * @param nk Kernel length in samples, integer 1..4294967295.
 * @param complex Unitless flag: 0 real, 1 complex.
 * @param finite Unitless flag: 0 non-finite (chooses direct), 1 finite.
 * @returns Unitless method code: 0 direct, 1 FFT, 2 overlap-add. */
export function choose_method(nx: number, nk: number, complex: number, finite: number): number {
  return call(() =>
    engine().f64.chooseMethod(
      integer(nx, "nx"),
      integer(nk, "nk"),
      integer(complex, "complex", 0, 1),
      integer(finite, "finite", 0, 1),
    ),
  );
}

/** Process concatenated jagged signals.
 * @customfunction CONVOLVE_BATCH
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param lens Signal lengths in samples, positive wasm32 integers summing to x length.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Concatenated column in sample product units. */
export function convolve_batch(x: Range, lens: Range, k: Range, mode: number): Range {
  return samples(() =>
    engine().f64.convolveBatch(
      x.flat(),
      lens.flat().map((n) => integer(n, "lens")),
      k.flat(),
      modeCode(mode),
    ),
  );
}

/** Process lanes of a row-major matrix.
 * @customfunction CONVOLVE_AXIS
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param rows Signal rows, positive wasm32 integer; rows times cols equals x length.
 * @param cols Signal columns, positive wasm32 integer.
 * @param axis Unitless axis code: 0 rows, 1 columns.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in row order, in sample product units. */
export function convolve_axis(
  x: Range,
  rows: number,
  cols: number,
  axis: number,
  k: Range,
  mode: number,
): Range {
  return samples(() =>
    engine().f64.convolveAxis(
      x.flat(),
      integer(rows, "rows"),
      integer(cols, "cols"),
      integer(axis, "axis", 0, 1),
      k.flat(),
      modeCode(mode),
    ),
  );
}

/** Process concatenated jagged signals.
 * @customfunction CORRELATE_BATCH
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param lens Signal lengths in samples, positive wasm32 integers summing to x length.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Concatenated column in sample product units. */
export function correlate_batch(x: Range, lens: Range, k: Range, mode: number): Range {
  return samples(() =>
    engine().f64.correlateBatch(
      x.flat(),
      lens.flat().map((n) => integer(n, "lens")),
      k.flat(),
      modeCode(mode),
    ),
  );
}

/** Process lanes of a row-major matrix.
 * @customfunction CORRELATE_AXIS
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param rows Signal rows, positive wasm32 integer; rows times cols equals x length.
 * @param cols Signal columns, positive wasm32 integer.
 * @param axis Unitless axis code: 0 rows, 1 columns.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param mode Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.
 * @returns Column in row order, in sample product units. */
export function correlate_axis(
  x: Range,
  rows: number,
  cols: number,
  axis: number,
  k: Range,
  mode: number,
): Range {
  return samples(() =>
    engine().f64.correlateAxis(
      x.flat(),
      integer(rows, "rows"),
      integer(cols, "cols"),
      integer(axis, "axis", 0, 1),
      k.flat(),
      modeCode(mode),
    ),
  );
}

/** Compute full one-shot overlap-save convolution.
 * @customfunction OVERLAP_SAVE
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @param block Block size in samples, integer 1..4294967295.
 * @returns Column of nx + nk - 1 samples, in sample product units. */
export function overlap_save(x: Range, k: Range, block: number): Range {
  return samples(() => engine().f64.overlapSave(x.flat(), k.flat(), integer(block, "block")));
}

/** Compute full direct FIR convolution.
 * @customfunction DIRECT_FIR
 * @param x Nonempty signal samples in row order, IEEE doubles.
 * @param k Nonempty kernel samples in row order, IEEE doubles.
 * @returns Column of nx + nk - 1 samples, in sample product units. */
export function direct_fir(x: Range, k: Range): Range {
  return samples(() => engine().f64.directFir(x.flat(), k.flat()));
}

/** Estimate a circularly blurred signal.
 * @customfunction WIENER_DECONVOLVE
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @param snr Signal-to-noise ratio, finite and positive, unitless.
 * @returns Estimated sample column. */
export function wiener_deconvolve(y: Range, k: Range, snr: number): Range {
  return samples(() => engine().f64.wienerDeconvolve(y.flat(), k.flat(), snr));
}

/** Estimate using noise-to-signal ratios at DFT indices.
 * @customfunction WIENER_DECONVOLVE_NSR
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @param nsr Unitless finite positive ratios, exactly y length.
 * @returns Estimated sample column. */
export function wiener_deconvolve_nsr(y: Range, k: Range, nsr: Range): Range {
  return samples(() => engine().f64.wienerDeconvolveNsr(y.flat(), k.flat(), nsr.flat()));
}

/** Return the circular Tikhonov GCV score.
 * @customfunction TIKHONOV_GCV
 * @param y Observed samples, nonempty power-of-two length, in row order.
 * @param k Kernel samples, length 1..y length.
 * @param lambda Regularization parameter, finite and positive, in squared kernel units.
 * @returns GCV score in squared observed sample units. */
export function tikhonov_gcv(y: Range, k: Range, lambda: number): number {
  return call(() => engine().f64.tikhonovGcv(y.flat(), k.flat(), lambda));
}

/** Estimate by circular Richardson-Lucy iterations.
 * @customfunction RICHARDSON_LUCY
 * @param y Nonempty finite nonnegative observed samples in row order.
 * @param k Finite nonnegative kernel, positive sum, length 1..y length.
 * @param iterations Iteration count, unitless integer 1..4294967295.
 * @returns Estimated sample column. */
export function richardson_lucy(y: Range, k: Range, iterations: number): Range {
  return samples(() =>
    engine().f64.richardsonLucy(y.flat(), k.flat(), integer(iterations, "iterations")),
  );
}

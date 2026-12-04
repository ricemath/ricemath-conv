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

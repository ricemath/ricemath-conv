import { load } from "../../wasm/js/conv.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (typeof functions)[keyof typeof functions]): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const registrations = {
  OUTPUT_LEN: functions.output_len,
  FFT_LEN: functions.fft_len,
  FFT_SCRATCH_LEN: functions.fft_scratch_len,
  OA_BLOCK_LEN: functions.oa_block_len,
  OA_SCRATCH_LEN: functions.oa_scratch_len,
  STREAM_SCRATCH_LEN: functions.stream_scratch_len,
  WIENER_SCRATCH_LEN: functions.wiener_scratch_len,
  CIRCULAR_CONVOLVE: functions.circular_convolve,
  CIRCULAR_CONVOLVE_2D: functions.circular_convolve_2d,
  CIRCULAR_CORRELATE: functions.circular_correlate,
  CIRCULAR_CORRELATE_2D: functions.circular_correlate_2d,
  CONVOLVE: functions.convolve,
  CORRELATE: functions.correlate,
  FFTCONVOLVE: functions.fftconvolve,
  FFTCORRELATE: functions.fftcorrelate,
  OACONVOLVE: functions.oaconvolve,
  OACORRELATE: functions.oacorrelate,
  CONVOLVE_AUTO: functions.convolve_auto,
  CORRELATE_AUTO: functions.correlate_auto,
  METHOD_COST: functions.method_cost,
  CHOOSE_METHOD: functions.choose_method,
  CONVOLVE_BATCH: functions.convolve_batch,
  CONVOLVE_AXIS: functions.convolve_axis,
  CORRELATE_BATCH: functions.correlate_batch,
  CORRELATE_AXIS: functions.correlate_axis,
  OVERLAP_SAVE: functions.overlap_save,
  DIRECT_FIR: functions.direct_fir,
  WIENER_DECONVOLVE: functions.wiener_deconvolve,
  WIENER_DECONVOLVE_NSR: functions.wiener_deconvolve_nsr,
  TIKHONOV_GCV: functions.tikhonov_gcv,
  RICHARDSON_LUCY: functions.richardson_lucy,
  CONVOLVE_U: functions.convolve_u,
  CORRELATE_U: functions.correlate_u,
  FFTCONVOLVE_U: functions.fftconvolve_u,
  FFTCORRELATE_U: functions.fftcorrelate_u,
  OACONVOLVE_U: functions.oaconvolve_u,
  OACORRELATE_U: functions.oacorrelate_u,
  CIRCULAR_CONVOLVE_U: functions.circular_convolve_u,
  CIRCULAR_CORRELATE_U: functions.circular_correlate_u,
  WIENER_DECONVOLVE_U: functions.wiener_deconvolve_u,
  WIENER_DECONVOLVE_NSR_U: functions.wiener_deconvolve_nsr_u,
  TIKHONOV_GCV_U: functions.tikhonov_gcv_u,
  TIKHONOV_LCURVE: functions.tikhonov_lcurve,
  TIKHONOV_LCURVE_U: functions.tikhonov_lcurve_u,
  CONVOLVE_3D: functions.convolve_3d,
  CONVOLVE_3D_U: functions.convolve_3d_u,
  CIRCULAR_CONVOLVE_3D: functions.circular_convolve_3d,
  CONVOLVE_EXACT: functions.convolve_exact,
  OUTPUT_LEN_3D: functions.output_len_3d,
  U3_WORK_LEN: functions.u3_work_len,
  U_WORK_LEN: functions.u_work_len,
  EXACT_SCRATCH_LEN: functions.exact_scratch_len,
  UPFIRDN_LEN: functions.upfirdn_len,
  UPFIRDN: functions.upfirdn,
  UPFIRDN_U: functions.upfirdn_u,
  RESAMPLE_POLY_LEN: functions.resample_poly_len,
  KAISER_FILTER_LEN: functions.kaiser_filter_len,
  KAISER_LOWPASS: functions.kaiser_lowpass,
  RESAMPLE_POLY: functions.resample_poly,
  RESAMPLE_POLY_U: functions.resample_poly_u,
  RESAMPLE_POLY_KAISER: functions.resample_poly_kaiser,
  RESAMPLE_FOURIER: functions.resample_fourier,
  RESAMPLE_FOURIER_U: functions.resample_fourier_u,
  SAVGOL_COEFFS_WORK_LEN: functions.savgol_coeffs_work_len,
  SAVGOL_FILTER_WORK_LEN: functions.savgol_filter_work_len,
  SAVGOL_COEFFS: functions.savgol_coeffs,
  SAVGOL_FILTER: functions.savgol_filter,
  SAVGOL_FILTER_U: functions.savgol_filter_u,
  GAUSSIAN_KERNEL_LEN: functions.gaussian_kernel_len,
  GAUSSIAN_KERNEL: functions.gaussian_kernel,
  GAUSSIAN_FILTER_1D: functions.gaussian_filter_1d,
  GAUSSIAN_FILTER_1D_U: functions.gaussian_filter_1d_u,
  GAUSSIAN_FILTER_2D: functions.gaussian_filter_2d,
  GAUSSIAN_FILTER_3D: functions.gaussian_filter_3d,
  BASELINE_TWO_RANGES: functions.baseline_two_ranges,
  BASELINE_POLYNOMIAL: functions.baseline_polynomial,
  BASELINE_ASLS_WORK_LEN: functions.baseline_asls_work_len,
  BASELINE_ASLS: functions.baseline_asls,
  BASELINE_BLANK: functions.baseline_blank,
  BASELINE_BLANK_U: functions.baseline_blank_u,
  FIND_PEAKS_WORK_LEN: functions.find_peaks_work_len,
  FIND_PEAKS: functions.find_peaks,
  PEAK_AREA: functions.peak_area,
  PEAK_AREA_BASELINE: functions.peak_area_baseline,
  PEAK_AREA_U: functions.peak_area_u,
  PEAK_AREA_BASELINE_U: functions.peak_area_baseline_u,
  PEAK_RESOLUTION: functions.peak_resolution,
  PEAK_RESOLUTION_U: functions.peak_resolution_u,
  NOISE_STD: functions.noise_std,
  PEAK_SNR: functions.peak_snr,
  PEAK_SNR_U: functions.peak_snr_u,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_conv_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});

// Names that the JavaScript package has and Excel does not have yet.
// Part 3 (CONV-FFT-BINDINGS-JAVASCRIPT-PYTHON-AND-EXCEL-3) adds the Excel functions and empties this list.
// Exact names only: no pattern and no wildcard. A JavaScript member is camelCase; a raw operation is snake_case.
export const PENDING_EXCEL: readonly string[] = [
  // JavaScript members added with the uncertainty work
  "convolveExact",
  "convolve3d",
  "circularConvolve3d",
  "tikhonovLcurve",
  "outputLen3d",
  "uWorkLen",
  "u3WorkLen",
  "exactScratchLen",
  // raw operations of the wasm module
  "convolve_exact",
  "convolve_3d",
  "circular_convolve_3d",
  "tikhonov_lcurve",
  "output_len_3d",
  "u_work_len",
  "u3_work_len",
  "exact_scratch_len",
  // raw uncertainty operations
  "convolve_u",
  "correlate_u",
  "fftconvolve_u",
  "fftcorrelate_u",
  "oaconvolve_u",
  "oacorrelate_u",
  "circular_convolve_u",
  "circular_correlate_u",
  "wiener_deconvolve_u",
  "wiener_deconvolve_nsr_u",
  "tikhonov_gcv_u",
  "tikhonov_lcurve_u",
  "convolve_3d_u",
];

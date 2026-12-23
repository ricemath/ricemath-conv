// Members and raw operations that have no native fixture line; excel/tests/extended.test.ts covers them.
// Each row: JavaScript member, raw wasm operation. The Excel function has the raw name.
export const EXTENDED: readonly (readonly [string, string])[] = [
  ["convolve", "convolve_u"],
  ["correlate", "correlate_u"],
  ["fftconvolve", "fftconvolve_u"],
  ["fftcorrelate", "fftcorrelate_u"],
  ["oaconvolve", "oaconvolve_u"],
  ["oacorrelate", "oacorrelate_u"],
  ["circularConvolve", "circular_convolve_u"],
  ["circularCorrelate", "circular_correlate_u"],
  ["wienerDeconvolve", "wiener_deconvolve_u"],
  ["wienerDeconvolveNsr", "wiener_deconvolve_nsr_u"],
  ["tikhonovGcv", "tikhonov_gcv_u"],
  ["tikhonovLcurve", "tikhonov_lcurve"],
  ["tikhonovLcurve", "tikhonov_lcurve_u"],
  ["convolve3d", "convolve_3d"],
  ["convolve3d", "convolve_3d_u"],
  ["circularConvolve3d", "circular_convolve_3d"],
  ["convolveExact", "convolve_exact"],
  ["outputLen3d", "output_len_3d"],
  ["u3WorkLen", "u3_work_len"],
  ["uWorkLen", "u_work_len"],
  ["exactScratchLen", "exact_scratch_len"],
];
export const EXTENDED_MEMBERS: ReadonlySet<string> = new Set(
  EXTENDED.map(([m]) => m).filter(
    (m) =>
      ![
        "convolve",
        "correlate",
        "fftconvolve",
        "fftcorrelate",
        "oaconvolve",
        "oacorrelate",
        "circularConvolve",
        "circularCorrelate",
        "wienerDeconvolve",
        "wienerDeconvolveNsr",
        "tikhonovGcv",
      ].includes(m),
  ),
);
export const EXTENDED_RAW: ReadonlySet<string> = new Set(EXTENDED.map(([, raw]) => raw));

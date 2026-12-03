# Changelog

## Unreleased

- `capi/`: a C library of 65 functions (static and shared library, generated header, example), described in `docs/c-api.md`; not published.
- `wasm/`: a WebAssembly module of 31 functions with a JavaScript wrapper and a Node example, described in `docs/wasm.md`; not published.
- `python/`: a ctypes package over the C library with tests (fixture replay, threads) and an example, described in `docs/python.md`; not published.

## 0.1.0 (not yet published)

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm `sqrt`, `hypot`), `Complex`, the sealed `Sample`
  trait (f32, f64, `Complex<f32>`, `Complex<f64>`), `Error`, `Mode`, `Method`, the length helpers
  (`output_len`, `fft_len`, `fft_scratch_len`, `oa_block_len`, `oa_scratch_len`, `stream_scratch_len`,
  `wiener_scratch_len`) and a private iterative radix-2 FFT.
- `direct`: `convolve`, `correlate`; `fftconv`: `fftconvolve`, `fftcorrelate`; unit tests and the replay
  of every fixture row.
- Stub modules and specs for the other 10 functions; fixtures for all 21 functions from an mpmath and
  `Fraction` oracle with an independent second route; fixture and spec checks in the gate.
- Release 0.1 functions: `convolve`, `correlate`, `fftconvolve`, `fftcorrelate`, `circular_convolve`,
  `circular_correlate`, `oaconvolve`, `oacorrelate`, `OverlapSave` and `overlap_save`, `convolve_auto`,
  `correlate_auto`, `method_cost`, `choose_method`, `wiener_deconvolve`, and the length helpers; all
  at the crate root.
- Validation report `docs/validation-report.json` (made by `examples/validation_report.rs`, compared by
  the gate): the largest route O error of each function for f64 and f32.
- Version 0.1.0; `publish = false` stays until the owner publishes.

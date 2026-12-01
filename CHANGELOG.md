# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm `sqrt`, `hypot`), `Complex`, the sealed `Sample`
  trait (f32, f64, `Complex<f32>`, `Complex<f64>`), `Error`, `Mode`, `Method`, the length helpers
  (`output_len`, `fft_len`, `fft_scratch_len`, `oa_block_len`, `oa_scratch_len`, `stream_scratch_len`,
  `wiener_scratch_len`) and a private iterative radix-2 FFT.
- `direct`: `convolve`, `correlate`; `fftconv`: `fftconvolve`, `fftcorrelate`; unit tests and the replay
  of every fixture row.
- Stub modules and specs for the other 10 functions; fixtures for all 21 functions from an mpmath and
  `Fraction` oracle with an independent second route; fixture and spec checks in the gate.

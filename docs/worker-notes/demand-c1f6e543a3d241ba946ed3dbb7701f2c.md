Implement spectrum Wiener deconvolution and the Tikhonov GCV score within the assigned file set.
Read the plan, provenance, and existing Wiener implementation before changing code.
Add failing Rust tests, generate independent oracle data, then implement and validate both float types.
Run focused tests and the repository gate; record any blockers and final results here.
The existing FFT helpers support both additions; the initial property test fails on the two missing public functions as expected. Next implement argument checks and the specified operation order.
Added the independent 60-digit DFT generator, float-mirror calibration, numpy FFT spectrum check, and dense circulant GCV check. Rust replay now checks both precisions, complex samples, errors, output tails, and algebraic properties.
The dense float32 residual lost small regularizers through I-A subtraction; computing the equivalent lambda(CC*+lambda I)^-1 removes cancellation. Both oracle files now generate successfully. Checking lint and full gate next.
- 2026-12-02T03:10:40Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-c1f6e543a3d241ba946ed3dbb7701f2c.md, spec/wiener_nsr.yaml, src/wiener.rs, tests/data/wiener_nsr.tsv, tests/data/wiener_nsr_f32.tsv, tests/wiener_nsr.rs, tools/oracle/gen_wiener_nsr.py.
- 2026-12-02T03:11:40Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-c1f6e543a3d241ba946ed3dbb7701f2c.md, spec/wiener_nsr.yaml, src/wiener.rs, tests/data/wiener_nsr.tsv, tests/data/wiener_nsr_f32.tsv, tests/wiener_nsr.rs, tools/oracle/gen_wiener_nsr.py.
- 2026-12-02T03:12:41Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: docs/worker-notes/demand-c1f6e543a3d241ba946ed3dbb7701f2c.md, spec/wiener_nsr.yaml, src/wiener.rs, tests/data/wiener_nsr.tsv, tests/data/wiener_nsr_f32.tsv, tests/wiener_nsr.rs, tools/oracle/gen_wiener_nsr.py.

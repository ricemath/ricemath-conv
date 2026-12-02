Implement spectrum Wiener deconvolution and the Tikhonov GCV score within the assigned file set.
Read the plan, provenance, and existing Wiener implementation before changing code.
Add failing Rust tests, generate independent oracle data, then implement and validate both float types.
Run focused tests and the repository gate; record any blockers and final results here.
The existing FFT helpers support both additions; the initial property test fails on the two missing public functions as expected. Next implement argument checks and the specified operation order.
Added the independent 60-digit DFT generator, float-mirror calibration, numpy FFT spectrum check, and dense circulant GCV check. Rust replay now checks both precisions, complex samples, errors, output tails, and algebraic properties.

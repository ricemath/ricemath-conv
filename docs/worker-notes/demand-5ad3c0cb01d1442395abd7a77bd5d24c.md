Plan: add src/exact.rs (convolve_exact, NTT with 5 primes and Garner CRT), src/volume.rs (3D direct sums, `_u`), src/lcurve.rs (tikhonov_lcurve, `_u`). No new dependency; only own new modules plus lib.rs exports.
Tests: tests/exact.rs, tests/volume.rs, tests/lcurve.rs with route P sums written in the test files.
Turn budget is small (30), so the order is exact, volume, lcurve, then gate.

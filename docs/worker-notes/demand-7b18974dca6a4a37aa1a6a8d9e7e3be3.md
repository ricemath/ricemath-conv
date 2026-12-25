Plan: add butterfly stage hook (Float sealed trait) -> simd::stage_f64/f32 AVX2 kernels; measure vs scalar; keep only if >=1.25x else document no kernel.
Implemented AVX2 stage kernels + bit tests pass; fft 1024 ~1.08x, 65536 ~1.5x; measuring fftconv next
NEON kernel passes under qemu; remaining: gate step, clippy, docs/README/CHANGELOG
Done: docs, README, CHANGELOG; tests pass x86 + qemu arm64

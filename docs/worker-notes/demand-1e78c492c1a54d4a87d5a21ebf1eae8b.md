# Worker notes CONV-MUTANTS-6

Plan: read the 4 mutant sites (auto.rs axis_run, fft.rs fft, overlap_add.rs run, wiener.rs tikhonov_gcv), write killing tests in tests/mutants_6_fft_overlap_add.rs (or cfg(test) modules), document equivalents in docs/mutants/6-fft-overlap-add.md, run gate.
- Analysed the 4 sites: all 6 mutants look equivalent (same as row 5 doc). Running cargo mutants filtered to the 4 lines to confirm.

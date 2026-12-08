# Worker notes CONV-MUTANTS-6

Plan: read the 4 mutant sites (auto.rs axis_run, fft.rs fft, overlap_add.rs run, wiener.rs tikhonov_gcv), write killing tests in tests/mutants_6_fft_overlap_add.rs (or cfg(test) modules), document equivalents in docs/mutants/6-fft-overlap-add.md, run gate.
- Analysed the 4 sites: all 6 mutants look equivalent (same as row 5 doc). Running cargo mutants filtered to the 4 lines to confirm.
- 2026-12-08T09:49:10Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- First filtered run: auto.rs:250 and both fft.rs:58 MISSED, then interrupted; rerun in background. Wrote docs/mutants/6-fft-overlap-add.md (6 equivalent, 0 killed).
- 2026-12-08T09:50:41Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/mutants/6-fft-overlap-add.md, docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- Filtered rerun: 14 tested, 8 caught, the same 6 MISSED; all in the doc. Running tools/gate.sh.
- 2026-12-08T09:52:42Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/mutants/6-fft-overlap-add.md, docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- 2026-12-08T09:53:43Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/mutants/6-fft-overlap-add.md, docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- 2026-12-08T09:54:44Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/mutants/6-fft-overlap-add.md, docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- 2026-12-08T09:55:44Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: docs/mutants/6-fft-overlap-add.md, docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- 2026-12-08T09:56:45Z launcher: no commit for 60 s; 545 s elapsed. Files changed so far: docs/mutants/6-fft-overlap-add.md, docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- 2026-12-08T09:57:46Z launcher: no commit for 60 s; 606 s elapsed. Files changed so far: docs/mutants/6-fft-overlap-add.md, docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- 2026-12-08T09:58:47Z launcher: no commit for 60 s; 667 s elapsed. Files changed so far: docs/mutants/6-fft-overlap-add.md, docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- 2026-12-08T09:59:48Z launcher: no commit for 60 s; 727 s elapsed. Files changed so far: docs/mutants/6-fft-overlap-add.md, docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- 2026-12-08T10:00:48Z launcher: no commit for 60 s; 788 s elapsed. Files changed so far: docs/mutants/6-fft-overlap-add.md, docs/worker-notes/demand-1e78c492c1a54d4a87d5a21ebf1eae8b.md.
- Gate running (long); waiting for GATE line.
- tools/gate.sh: GATE GREEN. Done: 0 killed, 6 equivalent, no src change.

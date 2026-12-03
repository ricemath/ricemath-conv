I will inspect the specified functions and existing test helpers, then add tests for the eight reported mutations.
Production code, fixtures, tools, and specs will remain unchanged.
I will verify each mutation with cargo-mutants or temporary manual edits, restore production code, and run the project gate.
The initial mutation run is active (243 mutants); six of the eight listed changes appear equivalent, with two observable boundary gaps covered by new integration tests.
Both new tests pass in 0.00 seconds on the original code; manual one-at-a-time mutation checks are running, and the report records six equivalence proofs.
Manual mutation checks confirmed both targeted regressions fail with their respective changed operator; production sources were restored, and the full gate is now running.
The gate has passed fixture/spec checks, formatting, Clippy, and lint standard v1; no production source diff remains and the new tests plus report total 87 lines.
- 2026-12-03T23:24:20Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/mutants/2-auto-fft.md, docs/worker-notes/demand-cc149df6e3aa4be9ab18a8e07835ce3f.md, tests/mutants_2_auto_fft.rs.
Initial audit: 47 assessed, 2 missed, 0 timeouts; waiting for completion.
Initial audit: 58 assessed, 3 missed, 0 timeouts; waiting for completion.
Initial audit: 69 assessed, 3 missed, 0 timeouts; waiting for completion.
Initial audit: 85 assessed, 4 missed, 0 timeouts; waiting for completion.
Initial audit: 95 assessed, 5 missed, 0 timeouts; waiting for completion.
The first gate passed Rust checks but staticcheck could not write its default cache in the restricted environment; the final gate will use caches under target/ without changing repository configuration.
Initial audit: 109 assessed, 5 missed, 0 timeouts; waiting for completion.
Initial audit: 119 assessed, 7 missed, 1 timeouts; waiting for completion.
Initial audit: 130 assessed, 7 missed, 1 timeouts; waiting for completion.
Initial audit: 139 assessed, 7 missed, 1 timeouts; waiting for completion.
Initial audit: 152 assessed, 7 missed, 1 timeouts; waiting for completion.
Initial audit: 160 assessed, 7 missed, 1 timeouts; waiting for completion.
Initial audit: 166 assessed, 7 missed, 1 timeouts; waiting for completion.
Initial audit: 175 assessed, 7 missed, 1 timeouts; waiting for completion.
Initial audit: 182 assessed, 7 missed, 1 timeouts; waiting for completion.
Initial audit: 190 assessed, 7 missed, 1 timeouts; waiting for completion.
Initial audit: 197 assessed, 7 missed, 1 timeouts; waiting for completion.
The cache-adjusted gate completed with exit 0 and GATE GREEN, including Go race/cross-build checks and C/WebAssembly examples; optional unavailable Perl tooling was skipped by the gate.
Initial audit: 206 assessed, 7 missed, 1 timeouts; waiting for completion.
Initial audit: 215 assessed, 8 missed, 1 timeouts; waiting for completion.
Initial audit: 224 assessed, 8 missed, 1 timeouts; waiting for completion.
Initial audit: 235 assessed, 8 missed, 1 timeouts; waiting for completion.
Initial full audit finished: 243 assessed, 213 caught, 8 missed, 21 unviable, 1 timeout (overlap_add line 68 division); the second complete audit has started with the new tests.
Final audit: 16 assessed, 0 missed, 0 timeouts; waiting for completion.
Final audit: 39 assessed, 2 missed, 0 timeouts; waiting for completion.
Final audit: 50 assessed, 2 missed, 0 timeouts; waiting for completion.
Final audit: 67 assessed, 3 missed, 0 timeouts; waiting for completion.
Final audit: 90 assessed, 3 missed, 0 timeouts; waiting for completion.
Final audit: 104 assessed, 3 missed, 0 timeouts; waiting for completion.
Final audit: 118 assessed, 5 missed, 1 timeouts; waiting for completion.
Final audit: 132 assessed, 5 missed, 1 timeouts; waiting for completion.
Final audit: 149 assessed, 5 missed, 1 timeouts; waiting for completion.
Final audit: 160 assessed, 5 missed, 1 timeouts; waiting for completion.
Final audit: 171 assessed, 5 missed, 1 timeouts; waiting for completion.
Final audit: 183 assessed, 5 missed, 1 timeouts; waiting for completion.
Final audit: 194 assessed, 5 missed, 1 timeouts; waiting for completion.
Final audit: 206 assessed, 5 missed, 1 timeouts; waiting for completion.
Final audit: 218 assessed, 6 missed, 1 timeouts; waiting for completion.
Final audit: 227 assessed, 6 missed, 1 timeouts; waiting for completion.
Final audit: 233 assessed, 6 missed, 6 timeouts; waiting for completion.
Final audit: 243 mutations assessed; 209 caught, 6 missed, 21 unviable, and 7 timeouts. Final gate starts next.
About five minutes remain: both full mutation audits are complete, the report now lists all final timeouts separately, and the final gate is running on restored production sources.
Finished: two observable mutants killed and six equivalence proofs documented; both full audits completed, all seven final timeouts recorded, production sources unchanged, and the final gate exited 0 with GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-1-CORE-SKIPPED-STATEMENTS
TITLE: Conv SVERIF fix R2-1: tests for the core statements still SKIPPED (D1, D2.8, D2.9, D2.11, D3.x, D4.x)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B). No test is ignored now. Add tests to tests/sverif.rs for D1.1 to D1.11, D1.13 to D1.16, D2.8, D2.9, D2.11, D3.1, D3.10, D3.12, D3.13, D3.18, D4.5, D4.8 and D4.10 to D4.12, each proved with fresh oracle points from tools/sverif/fresh_points.py or a named command. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a statement of D1 or D3 listed in the text, when its test runs, then it passes and the report marks it yes with the test name.
2. Given a statement that no tool can check, when the report is read, then it says SKIPPED with the reason.
3. Given fresh oracle points, when the D2.8, D2.9 and D2.11 tests run, then each output is within the spec tolerance.

KEY_TAIL: SVERIF-FIX-R2-2-FAMILIES-AND-U-VARIANTS
TITLE: Conv SVERIF fix R2-2: fresh points for resample, smoothing, baseline, volume, circular_2d, batch, axis, direct_fir and the other _u functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D2.12, D2.13, grade B). Extend draw_families in tools/sverif/fresh_points.py and the tests of tests/sverif.rs for the families not yet checked. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_families.tsv. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh oracle points for each listed family, when the Rust function runs, then the output is within the spec tolerance.
2. Given each other `_u` function, when it runs on fresh points, then the std equals the first-order propagation of the oracle formula.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-REPLAY-GAPS
TITLE: Conv SVERIF fix R2-3: close the binding replay gaps of F1-2 (D5.1 to D5.10, D6, D7)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1-2 of docs/sverif/report.md (grade B). For the C API symbols and Python names that no test names (list in the report), check by a command or a test in tests/sverif.rs that the binding result equals the Rust result; record D6.2, D6.4 to D6.6, D7.1, D7.2, D7.4 to D7.6 with a command and its output. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a C symbol or Python name of the report list, when its check runs, then the result equals the Rust result and the report marks it yes.
2. Given D6 and D7 statements, when the report is read, then each has a command and its output or SKIPPED with the reason.

- Fresh points still missing (D2.12, D2.13): resample, smoothing, baseline (except baseline_blank_u, now checked), volume, batch, axis, and the `_u` functions savgol_filter_u, gaussian_filter_1d_u, convolve_3d_u, tikhonov_lcurve_u, wiener_*_u, tikhonov_gcv_u, upfirdn_u, resample_*_u, peak_*_u other than peak_area_u. Each needs its own oracle in draw_families.
- Done in R2-2 (second run): circular_convolve_2d, direct_fir and baseline_blank_u have fresh rows in draw_families and tests d2_13_circular_2d_direct_fir_and_baseline_blank_u_match_oracle_f64/_f32.

KEY_TAIL: SVERIF-FIX-R2-4-D1-11-D1-13-D1-15-D3-1-REST
TITLE: Conv SVERIF fix R2-4: finish D1.11, D1.13, D1.15 and D3.1
SIZE: m
DEPENDS_ON: none
TEXT: Left open by round 2 of F1 in docs/sverif/report.md. D1.11: compile probe for f32 of each float-only family. D1.13: add correlation_lags, convolve2d and correlate2d to the PLAN.md list "Later, not in 0.1" (owner decision) or give them a spec. D1.15: compare the signature text of each spec with the code. D3.1: read the range_note of each of the 22 specs and test each end with one step inside and outside. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs.
CRITERIA:
1. Given each float-only family, when the f32 probe compiles and runs, then D1.11 is yes.
2. Given the 22 spec files, when the range_note ends are tested, then D3.1 is yes.


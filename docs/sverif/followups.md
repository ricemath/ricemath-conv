KEY_TAIL: SVERIF-FIX-R4-1-FRESH-POINTS-REMAINING-FAMILIES
TITLE: Conv SVERIF fix R4-1: fresh points for baseline, resample_fourier, gaussian 2d/3d, circular_3d and the last _u functions
SIZE: m
DEPENDS_ON: none
TEXT: Findings D1.11, D1.15, D2.12 and D2.13. R3-1 proved upfirdn, resample_poly, convolve_3d, convolve_batch, convolve_axis, gaussian_filter_1d, savgol_filter and their _u forms. Still open: baseline_polynomial, baseline_asls, baseline_two_ranges, resample_fourier(_u), resample_poly_kaiser, gaussian_filter_2d, gaussian_filter_3d, circular_convolve_3d, correlate_batch, correlate_axis, wiener and tikhonov _u, peak_area_baseline_u, peak_resolution_u, peak_snr_u. No test is ignored now; add tests that fail on a wrong value and keep them ignored only if the code is wrong. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_families.tsv. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh oracle points for the listed functions, when the tests run, then each output is within the spec tolerance.
2. Given the listed _u functions, when the tests run, then std equals the first-order propagation of docs/methods/uncertainty.md.
3. Given the report, when it is read, then D1.11, D1.15, D2.12 and D2.13 read yes with the test names.

KEY_TAIL: SVERIF-FIX-R4-2-CAPI-VALUE-EQUALITY-REST
TITLE: Conv SVERIF fix R4-2: capi value equality for the C symbols not yet in capi/tests/value_equality.rs
SIZE: m
DEPENDS_ON: none
TEXT: Findings D5.3 to D5.9. R3-2 proved 7 base names in capi/tests/value_equality.rs. Add rows for the rest of the 117 symbols (the _u variants, peak_*, resample_fourier, baseline_blank, circular 3D, tikhonov_lcurve) and for the Python names. Files it may change: capi/tests/, docs/sverif/report.md, docs/sverif/followups.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each remaining C symbol, when its capi test runs, then its output equals the Rust result.
2. Given the Python names, when the test runs, then each value equals the Rust result or the row is SKIPPED with the reason.
3. Given the report, when it is read, then D5.3 to D5.9 read yes with test ids or SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R4-3-DOC-README-NAME-CHECKS
TITLE: Conv SVERIF fix R4-3: checks for D1.13, D6.2 and D6.5
SIZE: m
DEPENDS_ON: none
TEXT: Findings D1.13, D6.2 and D6.5. D6.5: README.md lacks 39 and go/README.md lacks 55 spec function names. D1.13: correlation_lags, convolve2d and correlate2d appear in neither PLAN.md nor spec. D6.2: a script for units, range, citation and the f32 rule of each public doc. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the spec function names, when the doc test runs, then each README names them or the row is SKIPPED with the reason.
2. Given the public functions, when the doc test runs, then each doc has units, range and citation or the row is SKIPPED with the reason.
3. Given the report, when it is read, then D1.13, D6.2 and D6.5 read yes or SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R4-4-REGEN-AND-TEST-LIST
TITLE: Conv SVERIF fix R4-4: checks for D7.1 regeneration and D7.4 test list per family
SIZE: m
DEPENDS_ON: none
TEXT: Findings D7.1 and D7.4. D7.1: regenerate the fixtures with tools/oracle and compare with the committed files. D7.4: read the test list per family and check each family has a test. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the oracle generators, when the fixtures are regenerated in a temporary folder, then each file equals the committed file.
2. Given the test list, when the test runs, then each family of the spec has at least one test.
3. Given the report, when it is read, then D7.1 and D7.4 read yes or SKIPPED with the reason.

R3-3 result: D3.1, D3.2, D6.4 and D7.2 closed with tests in tests/sverif.rs. Still SKIPPED with the reason in the report: D1.13 (names in neither PLAN.md nor spec), D6.2 (prose rule), D6.5 (README.md lacks 39 and go/README.md lacks 55 names), D7.1 (regeneration), D7.4 (read of the test list per family).

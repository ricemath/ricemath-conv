KEY_TAIL: SVERIF-FIX-R3-1-FAMILIES-AND-U-VARIANTS
TITLE: Conv SVERIF fix R3-1: fresh points for resample, smoothing, baseline, volume, circular_2d, batch, axis, direct_fir and the other _u functions
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (D2.12, D2.13, D1.11, D1.15). No test is ignored. Extend draw_families in tools/sverif/fresh_points.py and add tests to tests/sverif.rs for the families not yet proved with fresh oracle points. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_families.tsv. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh oracle points for resample, smoothing, baseline, volume, circular_2d, batch, axis and direct_fir, when the tests run, then each output is within the spec tolerance.
2. Given the remaining _u functions, when the tests run, then std equals the first-order propagation of docs/methods/uncertainty.md.
3. Given the report, when it is read, then D2.12 and D2.13 read yes with the test names.

KEY_TAIL: SVERIF-FIX-R3-2-BINDING-VALUE-EQUALITY
TITLE: Conv SVERIF fix R3-2: capi tests for the value equality of the C symbols and Python names (D5.3 to D5.9)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1-2 (D5.3 to D5.9, SKIPPED). The capi crate is not a dependency of the root crate, so the equality to the Rust result needs rows under capi/tests. Files it may change: capi/tests/, docs/sverif/report.md, docs/sverif/followups.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each C symbol listed in D5.3 to D5.9, when its capi test runs, then its output equals the Rust result for the same input.
2. Given the report, when it is read, then D5.3 to D5.9 read yes with the test ids or SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R3-3-DOC-SPEC-SCRIPTS
TITLE: Conv SVERIF fix R3-3: checks for D1.13, D3.1, D3.2, D6.2, D6.4, D6.5, D7.1, D7.2 and D7.4
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and F1-2 (statements SKIPPED for lack of a check). Add tests to tests/sverif.rs that read docs and spec files and compare them with the statement. Limits: tests only. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given spec/*.yaml, when the tolerance test runs, then each test tolerance is not looser than the spec tolerance (D7.2).
2. Given docs and spec, when the doc test runs, then D6.2, D6.4 and D6.5 pass or are marked SKIPPED with the reason.
3. Given the range_note of every spec, when the test runs, then each names the valid range (D3.1, D3.2).

KEY_TAIL: SVERIF-FIX-R3-1B-REMAINING-FAMILIES
TITLE: Conv SVERIF fix R3-1b: fresh points for baseline, resample_fourier, gaussian 2d/3d, circular_3d and the last _u functions
SIZE: m
DEPENDS_ON: SVERIF-FIX-R3-1-FAMILIES-AND-U-VARIANTS
TEXT: R3-1 proved upfirdn, resample_poly, convolve_3d, convolve_batch, convolve_axis, gaussian_filter_1d, savgol_filter and their _u forms with fresh mpmath points. Still open for D2.12 and D2.13: baseline_polynomial, baseline_asls, baseline_two_ranges, resample_fourier, resample_fourier_u, resample_poly_kaiser, gaussian_filter_2d, gaussian_filter_3d, circular_convolve_3d, correlate_batch, correlate_axis, wiener and tikhonov _u, peak_area_baseline_u, peak_resolution_u, peak_snr_u. Extend draw_families in tools/sverif/fresh_points.py and tests/sverif.rs. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_families.tsv. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh oracle points for the listed functions, when the tests run, then each output is within the spec tolerance.
2. Given the listed _u functions, when the tests run, then std equals the first-order propagation of docs/methods/uncertainty.md.
3. Given the report, when it is read, then D2.12 and D2.13 read yes with the test names.

KEY_TAIL: SVERIF-FIX-R4-1-CAPI-VALUE-EQUALITY-REST
TITLE: Conv SVERIF fix R4-1: capi value equality for the C symbols not yet in capi/tests/value_equality.rs
SIZE: m
DEPENDS_ON: none
TEXT: R3-2 proved 14 base names in capi/tests/value_equality.rs. Add rows there for the rest of the 117 symbols (the _u variants, peak_*, resample_fourier, baseline_blank, circular 3D, tikhonov_lcurve). Files it may change: capi/tests/, docs/sverif/report.md, docs/sverif/followups.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each remaining C symbol, when its capi test runs, then its output equals the Rust result.
2. Given the report, when it is read, then D5.3 to D5.9 read yes with test ids or SKIPPED with the reason.

R3-3 result: D3.1, D3.2, D6.4 and D7.2 closed with tests in tests/sverif.rs. Still SKIPPED with the reason in the report: D1.13 (names in neither PLAN.md nor spec), D6.2 (prose rule), D6.5 (README.md lacks 39 and go/README.md lacks 55 names), D7.1 (regeneration), D7.4 (read of the test list per family).

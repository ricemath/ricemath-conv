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

## Repair record (2026-12-31)

The task definitions above are retained as history. This record separates a repair
from a limit; it does not assign a grade. The command prefix for Rust evidence is
`nice -n 10 cargo test --offline --locked -j 2`.

| Finding | Disposition and proof or reason |
|---|---|
| F1 / D1.11 | repaired for the remaining float-family calls: `--test sverif open_findings::remaining_fresh_points_f64` and `_f32` call baseline fits, Fourier and Kaiser resampling, Gaussian 2D/3D, circular 3D and batch/axis correlation. Existing `d1_2_to_d1_9_d1_11_every_function_exists_for_the_four_sample_types` covers the core four sample types. This is executable type coverage, not a claim that every generated number form was independently checked. |
| F1 / D1.13 | repaired as a scope clarification: `correlation_lags`, `convolve2d` and `correlate2d` are absent from both the plan and specs. Adding these APIs would extend the planned mathematical surface, rather than repair a demonstrated incorrect result. Their absence cannot be certified as an implemented feature; the literal original statement remains unproved. |
| F1 / D1.15 | repaired in part: the new replay calls compile against the real public signatures in both precisions. `d1_10_d1_15_every_spec_function_is_a_pub_fn_of_its_module` still proves source presence only. Exact equivalence of every signature string, including associated methods and type aliases, is not proved by that name check. No signature defect was demonstrated that would justify an API change. The full statement remains unproved. |
| F1 / D2.12 | repaired for the remaining fresh value families by `open_findings::remaining_fresh_points_f64` and `_f32`: three new baseline sizes, four Fourier odd/even length changes, four Kaiser cases, three spatial shapes and both correlation axes. `remaining_fresh_families_are_present` prevents an absent family from passing vacuously. The new references come only from independent Python definitions, never from Rust. |
| F1 / D2.13 | repaired for `resample_fourier_u`, `wiener_deconvolve_u`, `wiener_deconvolve_nsr_u`, `tikhonov_gcv_u`, `peak_area_baseline_u`, `peak_resolution_u`, `peak_snr_u`, in both precisions, by the same two tests. The NSR cases include nonconstant symmetric spectra. Standard deviations use dense map columns or analytic derivatives at 60 digits. Limit: this does not independently verify differentiation through selection of the L-curve corner. `spec/lcurve.yaml` defines uncertainty for the selected *fixed* strength; it does not promise uncertainty of strength selection. That stronger interpretation cannot be closed by asserting the fixed-strength result. |
| F1-2 / D5.3 | repaired reporting: this is a WebAssembly exposure/error claim, not a C symbol-count claim. The new C tests are not proof of JavaScript exports or JS exception mapping. A Rust ABI test cannot establish JS behavior; retain SKIPPED for the full wasm statement rather than substitute C evidence. |
| F1-2 / D5.4 | repaired reporting: Go has its own API spellings and a stream object; an absent literal C name is not a missing Go export. A dedicated `DirectFIR` type is still absent. Adding a new Go API is a feature addition without a demonstrated wrong existing output, so this statement cannot be closed by the C equality tests. |
| F1-2 / D5.5 | repaired reporting: Go error mapping is a separate `errors.Is` contract. C error-code tests do not prove it. `nice -n 10 go test ./... -run 'Test.*(Error|Invalid|NoValue)' -count=1 -v` in `go/` passes `TestErrors` and six invalid-input tests. This is focused Go runtime evidence; the universal mapping claim for every exported operation is not established by those seven tests. |
| F1-2 / D5.6 | repaired reporting: Python ctypes exposure and exception classes require Python runtime checks; C value equality alone does not establish wrapper argument conversion or Python exception identity. The repair adds no unsupported Python exposure claim. |
| F1-2 / D5.7 | repaired reporting: pyo3 name/exception parity requires the compiled extension and its Python runtime. A Rust core or C ABI test cannot prove that extension surface. Keep this full claim SKIPPED instead of deriving it from C symbol names. |
| F1-2 / D5.8 | repaired in part: `-p ricemath-conv-capi --test open_findings` passes 12 tests (six groups in each precision): Fourier uncertainty, circular volume, blank uncertainty, baseline area uncertainty, resolution uncertainty, SNR uncertainty. The Fourier, volume and area calls use the independent fresh input rows. The core separately checks the same numerical families against independent values. This does not close the universal all-binding replay claim: the wrappers have distinct type/surface contracts and cannot be represented by one C replay. |
| F1-2 / D5.9 | repaired in part by the same 12 ABI tests: values and standard deviations equal Rust bit for bit; output counts are checked. Together with existing `value_equality`, `baseline_peaks`, `uncertainty`, `resample_smoothing`, 37 focused C tests pass. The original all-symbol/all-binding claim remains unproved. A literal-name audit now finds 77/183 C names in Rust test files, leaving 106 absent; names are not counted as value proof. No numerical code defect was found or hidden by an ignored test. |
| F1 / D6.2 | repaired reporting: successful rustdoc compilation and `tests/docs_rustdoc.rs` establish documentation existence/use explanations, not a semantic audit of units, range, citations and rounding for every function. Several specs explicitly have `read: none`, `locator: missing`; the offline repository cannot supply a directly read external citation. Do not fabricate one or replace a missing citation with a successful build. The full prose claim remains SKIPPED. |
| F1 / D6.5 | repaired counts and interpretation: the Python README still names all 79 spec functions (`d6_5_python_readme_names_every_spec_function`). Literal spelling checks currently find 38 missing names in the root README and 55 in the Go README. Go uses exported Go spellings, so literal Rust-name absence alone cannot establish API absence. The root README is outside the explicitly authorized root-file edits of this task. The original same-name README claim remains SKIPPED. |
| F1 / D7.1 | repaired with an actual regeneration attempt, not a hash-only assertion. Loaded `tools/oracle/gen_fixtures.py` with `runpy.run_path`, redirected its `FIX` global to `tempfile.TemporaryDirectory`, and ran `main` with `--date 2026-12-01`. All 1991 exact data rows match. Both float files have 702 rows but first differ at zero-based data line 237 (including the column header). Byte equality fails for all three files. The installed environment is mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3; the committed headers name mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1. Thus full byte regeneration is not proved in this environment. No fixture or tolerance was changed. `python3 -I tools/check_fixtures.py` still reports six matching files. Reproduction in the recorded oracle environment is needed before attributing the float differences to a particular cause. |
| F1 / D7.4 | repaired: `open_findings::every_family_has_an_independent_value_test` checks all 22 specs, their validation test files and generated data routes. The fixture-free `exact`, `volume` and `lcurve` families have independently written integer sums, coordinate sums and dense DFT/curvature definitions, respectively. `family_audit_rejects_missing_and_unreviewed_routes` rejects absent routes. This is a family-level route audit, not a claim that source-token checks prove numerical correctness of every test. |
| F1 / cargo public-api | repaired reporting: the original optional tool was unavailable. Existing root-export/spec presence tests and the new compiling calls provide narrower evidence; they are not a public-api compatibility diff. No installation or network access was attempted. |
| F1 / cargo llvm-cov | repaired reporting: coverage was not run. Coverage does not establish mathematical equality and cannot substitute for an independent oracle. The factory owns coverage runs in this session. |
| Ignored tests | repaired audit: the sverif target runs 80 tests, zero ignored. There is no verification ignore to remove. The separately ignored live-HTTPS documentation test retains its explicit network reason; an offline pass cannot be claimed for it. |

Regression sensitivity: before generation, the new coverage test failed with
`missing fresh rows for baseline_two_ranges`. After generation and replay it
passes. The independent-route audit has negative cases, and the original
`tests/replay_guard.rs` rejects corrupt expected values. Tolerances are explained
next to each new comparison; none of the committed spec or fixture tolerances
was widened. Dyadic circular and batch/axis points are checked exactly.

Focused verification: the sverif target passes 80 tests, with no ignored tests;
the five named C targets pass 37 tests. The `mw-test tests/sverif.rs` wrapper
failed before executing tests because it supplied `--collect-only` to Cargo;
the direct offline, locked Cargo commands above ran the tests successfully.
The full project gate was not run here, as required by the session rules; its
`GATE GREEN` result remains a factory check, not a local claim.

Additional focused family checks passed 73 tests across `axis`, `baseline`,
`batch`, `circular_2d`, `direct_fir`, `exact`, `lcurve`, `peaks`, `resample`,
`smoothing` and `volume`. The final sverif run passes 80 tests in 0.14 seconds.
Clippy for the changed Rust targets, rustfmt, ruff, fixture integrity, joined
parts, user-text and lint-standard checks pass. The added corruption rejection
and repair-disposition tests both pass.

Remaining work is the full binding parity matrix, exact signature equivalence
and the semantic documentation audit. The earlier follow-up definitions remain
open for those parts; this repair does not claim that their universal criteria
are proved merely because all newly added tests pass.

Post-check repairs: the remaining-point helpers now accept `random.Random`, the
concrete type supplied by the caller, and clipped fits use `itertools.starmap`.
`pyright tools/sverif/remaining_points.py` reports zero errors; `refurb
 tools/sverif/remaining_points.py` and Ruff with `tools/lint/ruff.toml` pass.
These checks reproduced the eleven attribute errors and FURB140 before repair.
Regenerating `draw_families()` at 60 digits into a temporary file reproduces all
160 committed family rows byte for byte. The focused sverif target still passes
80 tests with zero ignored tests. No tolerance or generated value changed.
